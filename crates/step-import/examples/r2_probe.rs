//! Review probes for an opened shell: every reference here is worked out
//! apart from the shell door (own polygon offset, own voxel erosion, own
//! winding number over the mesh).
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use std::collections::BTreeMap;
use geom_core::{Point2, Point3, Tol};
use step_export::{StepOptions, step_string};
use step_import::{StepImport, import_step};
use sweep::Revolution;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, FaceKey, FinishedBody};

const MM: f64 = 1e-3;
type B = AtRestBody<f64>;
type P3 = [f64; 3];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    fn i(&mut self, a: i32, b: i32) -> i32 { a + (self.next() % (b - a + 1) as u64) as i32 }
}

fn quiet<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| {
        let s = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        format!("PANIC {}", cut(&s, 300))
    })
}
fn cut(s: &str, n: usize) -> String { s.chars().take(n).collect::<String>().replace('\n', " ") }

fn prism(outline: &[(f64, f64, f64)], z: (f64, f64)) -> B {
    let v = outline.iter().map(|&(x, y, b)| (Point2::new(x * MM, y * MM), b)).collect();
    finished("prism", prism_at(v, z.0 * MM, (z.1 - z.0) * MM, Tol::witness()), Tol::witness())
}
fn poly(o: &[(f64, f64)], z: (f64, f64)) -> B {
    prism(&o.iter().map(|&(x, y)| (x, y, 0.)).collect::<Vec<_>>(), z)
}
fn blk(a: P3, b: P3) -> B {
    poly(&[(a[0], a[1]), (b[0], a[1]), (b[0], b[1]), (a[0], b[1])], (a[2], b[2]))
}
fn rod(x: f64, y: f64, r: f64, z: (f64, f64)) -> B { prism(&[(x - r, y, 1.), (x + r, y, 1.)], z) }
fn turned(o: &[(f64, f64)], way: Revolution<f64>) -> B {
    let v = o.iter().map(|&(x, y)| (Point2::new(x * MM, y * MM), 0.)).collect();
    finished("turned", revolved_about_y(v, way, Tol::witness()), Tol::witness())
}
fn one(r: topo::BooleanResult<f64>) -> Result<B, String> {
    let b = r.body().ok_or("no body")?;
    let b = Body::clone(&b.body);
    quiet(|| finished("part", b, Tol::witness()))
}
fn less(a: &B, b: &B) -> Result<B, String> { one(topo::subtract(a, b, Tol::witness()).map_err(|e| cut(&format!("{e:?}"), 200))?) }
fn with(a: &B, b: &B) -> Result<B, String> { one(topo::union(a, b, Tol::witness()).map_err(|e| cut(&format!("{e:?}"), 200))?) }

struct M { tri: Vec<(FaceKey, [P3; 3])> }
fn mesh_of(b: &B, chord: f64) -> Result<M, String> {
    let m = quiet(|| mesh::tessellate(b, chord, Tol::witness()))?.map_err(|e| format!("mesh: {}", cut(&format!("{e:?}"), 200)))?;
    mesh::validate::check_mesh(&m).map_err(|e| format!("check_mesh: {}", cut(&format!("{e:?}"), 200)))?;
    let p = |i: u32| { let p = m.positions[i as usize]; [p.x / MM, p.y / MM, p.z / MM] };
    let mut tri = Vec::new();
    for q in &m.patches { for t in &q.triangles { tri.push((q.face, [p(t[0] as u32), p(t[1] as u32), p(t[2] as u32)])); } }
    Ok(M { tri })
}
fn sub(a: P3, b: P3) -> P3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: P3, b: P3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P3, b: P3) -> P3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
impl M {
    fn wind(&self, x: P3) -> f64 {
        let mut s = 0.;
        for (_, t) in &self.tri {
            let (a, b, c) = (sub(t[0], x), sub(t[1], x), sub(t[2], x));
            let (la, lb, lc) = (dot(a, a).sqrt(), dot(b, b).sqrt(), dot(c, c).sqrt());
            let n = dot(a, cross(b, c));
            let d = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
            s += 2. * n.atan2(d);
        }
        s / (4. * core::f64::consts::PI)
    }
    fn vol(&self) -> f64 { self.tri.iter().map(|(_, t)| dot(t[0], cross(t[1], t[2])) / 6.).sum() }
}
/// The most faces of the mesh that cover one place of the plane `x[ax] = c`.
fn covers(m: &M, ax: usize, c: f64, lo: f64, hi: f64, step: f64) -> usize {
    let (u, w) = ((ax + 1) % 3, (ax + 2) % 3);
    let flat: Vec<_> = m.tri.iter().filter(|t| t.1.iter().all(|p| (p[ax] - c).abs() < 1e-7)).collect();
    let mut most = 0; let mut a = lo + step * 0.503;
    while a < hi { let mut b = lo + step * 0.497; while b < hi {
        let mut on: Vec<FaceKey> = flat.iter().filter(|t| inside(&[(t.1[0][u], t.1[0][w]), (t.1[1][u], t.1[1][w]), (t.1[2][u], t.1[2][w])], (a, b))).map(|t| t.0).collect();
        on.sort(); on.dedup(); most = most.max(on.len()); b += step; } a += step; }
    most
}
fn volume(b: &B) -> Result<(f64, f64), String> {
    let e = quiet(|| topo::mass_properties(b, Tol::witness(), topo::test_support::pinned_resolution(Tol::witness())))?.map_err(|e| format!("mass: {}", cut(&format!("{e:?}"), 200)))?.enclosure;
    Ok((e.volume * 1e9, e.volume_pad * 1e9))
}
fn census(b: &B) -> String {
    format!("s{} f{} e{} v{}", b.shells().count(), b.faces().count(), b.edges().count(), b.vertices().count())
}
fn step(b: &B) -> Result<B, String> {
    let t = quiet(|| step_string(b, &StepOptions::default(), Tol::witness()))?.map_err(|e| format!("export: {}", cut(&format!("{e:?}"), 200)))?;
    match quiet(|| import_step(&t, &step_import::ImportOptions::default(), Tol::witness()))? {
        Ok(StepImport::Solid { body, .. }) => Ok(body),
        Ok(_) => Err("import: not one solid".into()),
        Err(e) => Err(format!("import: {}", cut(&format!("{}", e.render()), 900))),
    }
}
fn open(b: &B, f: &[FaceKey], t: f64) -> Result<B, String> {
    quiet(|| topo::shell_open(b, t * MM, f, Tol::witness(), geom_core::WorkAllowance::ONE))?
        .map(|s| s.body).map_err(|e| { let v = format!("{e:?}"); let v = v.split(['{', '(']).next().unwrap().trim().to_string(); format!("{v}: {}", cut(&e.to_string(), 420)) })
}
/// The faces that hold a point near `at`: the mesh says it.
fn faces_at(b: &B, at: P3) -> Vec<FaceKey> {
    let m = mesh_of(b, 1e-5).expect("operand meshes");
    let mut out = Vec::new();
    for (f, t) in &m.tri {
        let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
        let l = dot(n, n).sqrt();
        if (dot(n, sub(at, t[0])) / l).abs() > 0.02 { continue; }
        let ok = (0..3).all(|i| dot(cross(sub(t[(i + 1) % 3], t[i]), sub(at, t[i])), n) > -1e-9 * l);
        if ok && !out.contains(f) { out.push(*f); }
    }
    out
}
type Mem<'a> = &'a dyn Fn(P3) -> bool;
/// Full judgement of a result against a reference.
fn judge(c: &B, want: Option<f64>, mem: Option<(Mem, [P3; 2])>, rng: &mut Rng, chord: f64, n: usize) -> String {
    let mut bad = Vec::new();
    if let Err(e) = topo::validate_geometric(c, Tol::witness()) { bad.push(format!("TIER3 {}", cut(&format!("{e:?}"), 160))); }
    let v = match volume(c) { Ok((v, p)) => { if let Some(w) = want { if (v - w).abs() > 1e-8 * w.abs() + p + 1e-6 { bad.push(format!("VOL {v} want {w}")); } } v } Err(e) => { bad.push(e); f64::NAN } };
    match mesh_of(c, chord) {
        Err(e) => bad.push(e),
        Ok(m) => {
            if let Some((mem, [a, b])) = mem {
                let mut wrong = 0; let mut first = None;
                for _ in 0..n {
                    let x = [rng.r(a[0], b[0]), rng.r(a[1], b[1]), rng.r(a[2], b[2])];
                    // away from the reference's boundary by a little more than the chord
                    let h = chord / MM * 3. + 1e-6;
                    let w = mem(x);
                    if (0..3).any(|i| [h, -h].iter().any(|d| { let mut y = x; y[i] += d; mem(y) != w })) { continue; }
                    let g = m.wind(x);
                    if (g - f64::from(u8::from(w))).abs() > 0.01 { wrong += 1; first.get_or_insert((x, g, w)); }
                }
                if wrong > 0 { bad.push(format!("MEMBERSHIP {wrong}/{n} first {first:?}")); }
            }
        }
    }
    if bad.is_empty() { format!("ok vol {v:.6} {}", census(c)) } else { format!("BAD vol {v:.6} {} {}", census(c), bad.join(" | ")) }
}

fn cross2(a: (f64, f64), b: (f64, f64)) -> f64 { a.0 * b.1 - a.1 * b.0 }
/// Each side of a ccw polygon moved in by its own distance.
fn moved(o: &[(f64, f64)], d: &[f64]) -> Vec<(f64, f64)> {
    let n = o.len();
    let line = |i: usize| {
        let (a, b) = (o[i], o[(i + 1) % n]);
        let u = (b.0 - a.0, b.1 - a.1); let l = u.0.hypot(u.1); let u = (u.0 / l, u.1 / l);
        ((a.0 - u.1 * d[i], a.1 + u.0 * d[i]), u)
    };
    (0..n).map(|i| {
        let ((p, u), (q, w)) = (line((i + n - 1) % n), line(i));
        let c = cross2(u, w);
        if c.abs() < 1e-12 { return q; }
        let s = cross2((q.0 - p.0, q.1 - p.1), w) / c;
        (p.0 + s * u.0, p.1 + s * u.1)
    }).collect()
}
fn area(o: &[(f64, f64)]) -> f64 { (0..o.len()).map(|i| cross2(o[i], o[(i + 1) % o.len()])).sum::<f64>() / 2. }
fn inside(o: &[(f64, f64)], p: (f64, f64)) -> bool {
    let mut c = false; let n = o.len();
    for i in 0..n { let (a, b) = (o[i], o[(i + 1) % n]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 { c = !c; } }
    c
}
fn segs_cross(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool {
    let s = |p: (f64, f64), q: (f64, f64), r: (f64, f64)| cross2((q.0 - p.0, q.1 - p.1), (r.0 - p.0, r.1 - p.1));
    s(a, b, c) * s(a, b, d) <= 0. && s(c, d, a) * s(c, d, b) <= 0.
}
fn simple(o: &[(f64, f64)]) -> bool {
    let n = o.len();
    for i in 0..n { for j in i + 1..n { if j == i + 1 || (i == 0 && j == n - 1) { continue; }
        if segs_cross(o[i], o[(i + 1) % n], o[j], o[(j + 1) % n]) { return false; } } }
    area(o) > 0.
}
/// The reference hollow kept its sides: same directions, simple.
fn hollow_ok(o: &[(f64, f64)], h: &[(f64, f64)]) -> bool {
    let n = o.len();
    simple(h) && (0..n).all(|i| { let (a, b, c, d) = (o[i], o[(i + 1) % n], h[i], h[(i + 1) % n]);
        (b.0 - a.0) * (d.0 - c.0) + (b.1 - a.1) * (d.1 - c.1) > 0. })
}
fn side_mid(o: &[(f64, f64)], i: usize) -> (f64, f64) { let (a, b) = (o[i], o[(i + 1) % o.len()]); ((a.0 + b.0) / 2., (a.1 + b.1) / 2.) }

struct Tab(BTreeMap<String, (usize, String)>);
impl Tab {
    fn add(&mut self, k: &str, ex: &str) { if std::env::var("R2_LINES").is_ok() { println!("LINE {} => {k}", ex.split(" :: ").next().unwrap()); } let e = self.0.entry(k.to_string()).or_insert((0, ex.to_string())); e.0 += 1; }
    fn show(&self) { for (k, (n, ex)) in &self.0 { println!("{n:6}  {k}\n          e.g. {ex}"); } }
}
fn short(e: &str) -> String { let mut s = cut(e, 260); for d in '0'..='9' { s = s.replace(d, "#"); } while s.contains("##") { s = s.replace("##", "#"); } s }

/// One prism opened at some of its sides, against the polygon reference.
fn prism_case(name: &str, o: &[(f64, f64)], open_at: &[usize], t: f64, hgt: f64, via_step: bool, rng: &mut Rng) -> String {
    let b = match quiet(|| poly(o, (0., hgt))) { Ok(b) => b, Err(e) => return format!("{name}: operand {e}") };
    let b = if via_step { match step(&b) { Ok(b) => b, Err(e) => return format!("{name}: operand step {e}") } } else { b };
    let mut f = Vec::new();
    for &i in open_at { let m = side_mid(o, i); let g = faces_at(&b, [m.0, m.1, hgt * 0.37]); if g.len() != 1 { return format!("{name}: {} faces at side {i}", g.len()); } f.push(g[0]); }
    let d: Vec<f64> = (0..o.len()).map(|i| if open_at.contains(&i) { 0. } else { t }).collect();
    let h = moved(o, &d);
    let ok = hollow_ok(o, &h);
    let c = match open(&b, &f, t) { Ok(c) => c, Err(e) => return format!("{name}: REFUSED (ref {}) {e}", if ok { "fine" } else { "degenerate" }) };
    if !ok { return format!("{name}: OPENED-DEGENERATE {} ", judge(&c, None, None, rng, 1e-5, 0)); }
    let want = area(o) * hgt - area(&h) * (hgt - 2. * t);
    let mem = |p: P3| p[2] > 0. && p[2] < hgt && inside(o, (p[0], p[1])) && !(p[2] > t && p[2] < hgt - t && inside(&h, (p[0], p[1])));
    let (lo, hi) = o.iter().fold(((1e9f64, 1e9f64), (-1e9f64, -1e9f64)), |(l, h), p| ((l.0.min(p.0), l.1.min(p.1)), (h.0.max(p.0), h.1.max(p.1))));
    let r = judge(&c, Some(want), Some((&mem, [[lo.0 - 1., lo.1 - 1., -1.], [hi.0 + 1., hi.1 + 1., hgt + 1.]])), rng, 1e-5, 1500);
    let s = match step(&c) { Ok(k) => { let j = judge(&k, Some(want), None, rng, 1e-5, 0); if j.starts_with("ok") { "step ok".to_string() } else { format!("STEPBACK {j}") } } Err(e) => format!("STEP-FAIL {e}") };
    format!("{name}: {r}; {s}")
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    match a.get(1).map(String::as_str) {
        Some("fixed") => fixed(),
        Some("poly") => polys(num(2, 1), num(3, 200) as usize, num(4, 0) != 0),
        Some("more") => more(),
        Some("near") => near(),
        Some("survey") => survey(num(2, 1), num(3, 200) as usize),
        Some("bosses") => bosses(num(2, 1), num(3, 200) as usize, num(4, 0)),
        Some("wedges") => wedges(num(2, 1), num(3, 200) as usize, num(4, 0)),
        Some("use") => usable(),
        Some("time") => timed(),
        Some("vox") => vox(num(2, 1), num(3, 100) as usize, num(4, 0)),
        _ => println!("fixed | poly seed n step | vox seed n mode"),
    }
}

fn fixed() {
    let rng = &mut Rng(7);
    // Split sides: two faces on one plane, designated together, either first.
    for (t, k) in [(1., 0), (2., 0), (1., 1), (2., 1)] {
        for x in [5., 20., 35.] {
            let o = [(0., 0.), (x, 0.), (40., 0.), (40., 30.), (0., 30.)];
            let at: &[usize] = if k == 0 { &[0, 1] } else { &[1, 0] };
            println!("{}", prism_case(&format!("split side at {x}, order {at:?}, t {t}"), &o, at, t, 20., false, rng));
        }
        let o = [(0., 0.), (40., 0.), (40., 15.), (30., 15.), (15., 15.), (15., 40.), (0., 40.)];
        let at: &[usize] = if k == 0 { &[2, 3] } else { &[3, 2] };
        println!("{}", prism_case(&format!("L, split inner side, order {at:?}, t {t}"), &o, at, t, 20., false, rng));
        let o = [(0., 0.), (60., 0.), (60., 40.), (45., 40.), (45., 15.), (30., 15.), (15., 15.), (15., 40.), (0., 40.)];
        let at: &[usize] = if k == 0 { &[4, 5] } else { &[5, 4] };
        println!("{}", prism_case(&format!("channel, split floor, order {at:?}, t {t}"), &o, at, t, 20., false, rng));
    }
    // A narrow step: the hollow's outline stands beside the opened face, clear of it.
    for w in [0.5, 1., 1.5, 1.99, 2., 2.01, 3., 4., 5.] {
        let o = [(0., 0.), (15. + w, 0.), (15. + w, 15.), (15., 15.), (15., 40.), (0., 40.)];
        println!("{}", prism_case(&format!("narrow step {w}, t 2"), &o, &[2], 2., 20., false, rng));
    }
    // An arm that comes back to the plate's side, its foot nearer to the plate's
    // edge than the wall is thick: the hollow's outer outline runs over the hole.
    for d in [5., 2.5, 2.01, 1.99, 1.5, 1., 0.5] {
        for t in [1., 2.] {
            let plate = blk([0., 0., 0.], [60., 40., 10.]);
            let arm = [([40., d, 5.], [50., 30., 30.]), ([40., d, 20.], [80., 30., 30.]), ([70., d, 2.], [80., 30., 30.]), ([55., d, 2.], [80., 30., 8.])];
            let mut b = Ok(plate);
            for (p, q) in arm { b = b.and_then(|b| with(&b, &blk(p, q))); }
            let b = match b { Ok(b) => b, Err(e) => { println!("arm {d}: operand {e}"); continue } };
            let f = faces_at(&b, [5., 5., 10.]);
            let dep = 30. - d;
            let inn = 10. - 2. * t;
            let armh = inn * (10. + t) + (40. - 2. * t) * inn + inn * 18. + (10. + 2. * t) * (6. - 2. * t);
            let hol = (60. - 2. * t) * (40. - 2. * t) * (10. - t) + armh * (dep - 2. * t);
            let want = 24_000. + 740. * dep - hol;
            for via in [false, true] {
                let (b, f) = if via { match step(&b) { Ok(k) => { let f = faces_at(&k, [5., 5., 10.]); (k, f) } Err(e) => { println!("step {e}"); continue } } } else { (b.clone(), f.clone()) };
                match open(&b, &f, t) {
                    Err(e) => println!("arm foot {d} from the edge, t {t}, step {via}: REFUSED {e}"),
                    Ok(k) => { let ov = mesh_of(&k, 1e-5).map(|m| covers(&m, 2, 10., 0., 60., 0.25));
                        println!("arm foot {d} from the edge, t {t}, step {via}: faces over one place {ov:?} {}", judge(&k, Some(want), None, rng, 1e-5, 0)); }
                }
            }
        }
    }
    // A Z: one side falls, the other rises; and a step between two rises of unlike height.
    for r in [0.5, 1., 1.5, 2., 2.5, 5.] {
        let o = [(0., 0.), (40., 0.), (40., 15. + r), (30., 15. + r), (30., 15.), (15., 15.), (15., 40.), (0., 40.)];
        println!("{}", prism_case(&format!("low far wall {r}, t 2"), &o, &[4], 2., 20., false, rng));
    }
}

fn polys(seed: u64, n: usize, via: bool) {
    let mut rng = Rng(seed); let mut chk = Rng(99);
    let mut tab = Tab(BTreeMap::new());
    let mut done = 0;
    while done < n {
        // A star-shaped or a staircase polygon with uneven corners.
        let k = rng.i(5, 9) as usize;
        let mut o: Vec<(f64, f64)> = Vec::new();
        if rng.f() < 0.5 {
            let mut an: Vec<f64> = (0..k).map(|_| rng.r(0., 6.283)).collect(); an.sort_by(f64::total_cmp);
            for a in an { let r = rng.r(12., 40.); o.push((r * a.cos(), r * a.sin())); }
        } else {
            // up and down profile over a floor
            let m = rng.i(3, 5); let mut x = 0.;
            o.push((0., 0.)); let mut top = Vec::new();
            let mut y = rng.r(10., 40.);
            for _ in 0..m { top.push((x + rng.r(-2., 2.), y)); x += rng.r(9., 20.); top.push((x + rng.r(-2., 2.), y + if rng.f() < 0.5 { 0. } else { rng.r(-3., 3.) })); y = rng.r(10., 40.); }
            top[0].0 = 0.; let l = top.len() - 1; top[l].0 = x;
            o.push((x, 0.)); top.reverse(); o.extend(top);
        }
        if !simple(&o) { continue; }
        let t = [0.5, 1., 2., rng.r(0.3, 2.5)][rng.i(0, 3) as usize];
        // Prefer sides beside an inside corner.
        let m = o.len();
        let reflex = |i: usize| { let (a, b, c) = (o[(i + m - 1) % m], o[i], o[(i + 1) % m]); cross2((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1)) < 0. };
        let c: Vec<usize> = (0..m).filter(|&i| reflex(i) || reflex((i + 1) % m)).collect();
        if c.is_empty() { continue; }
        let s = c[rng.i(0, c.len() as i32 - 1) as usize];
        done += 1;
        let r = prism_case("", &o, &[s], t, 25., via, &mut chk);
        let ex = format!("open {s} t {t} {o:?} :: {}", cut(&r, 500));
        let key = if r.contains(": ok") && r.contains("step ok") { "OK".into() } else if r.contains("REFUSED") { short(&r) } else { let mut s = short(&r); s.truncate(s.char_indices().nth(150).map_or(s.len(), |x| x.0)); s };
        tab.add(&key, &ex);
    }
    tab.show();
}

const G: usize = 30;
#[derive(Clone)]
struct V(Vec<bool>);
impl V {
    fn new() -> Self { V(vec![false; G * G * G]) }
    fn at(&self, p: [i32; 3]) -> bool { p.iter().all(|&c| c >= 0 && (c as usize) < G) && self.0[(p[0] as usize * G + p[1] as usize) * G + p[2] as usize] }
    fn put(&mut self, p: [i32; 3], v: bool) { if p.iter().all(|&c| c >= 0 && (c as usize) < G) { self.0[(p[0] as usize * G + p[1] as usize) * G + p[2] as usize] = v; } }
    fn bx(&mut self, a: [i32; 3], b: [i32; 3], v: bool) { for x in a[0]..b[0] { for y in a[1]..b[1] { for z in a[2]..b[2] { self.put([x, y, z], v); } } } }
    fn all() -> impl Iterator<Item = [i32; 3]> { (0..G as i32).flat_map(|x| (0..G as i32).flat_map(move |y| (0..G as i32).map(move |z| [x, y, z]))) }
    fn comps(&self) -> usize {
        let mut seen = V::new(); let mut n = 0;
        for p in V::all() { if self.at(p) && !seen.at(p) { n += 1; let mut st = vec![p]; seen.put(p, true);
            while let Some(q) = st.pop() { for i in 0..3 { for d in [-1, 1] { let mut r = q; r[i] += d; if self.at(r) && !seen.at(r) { seen.put(r, true); st.push(r); } } } } } }
        n
    }
}

/// Random boxes joined and cut on a unit grid, one face opened, thickness 1;
/// the reference is an erosion of the grid.
fn vox(seed: u64, n: usize, mode: u64) {
    let mut rng = Rng(seed); let mut chk = Rng(99);
    let mut tab = Tab(BTreeMap::new());
    let mut done = 0;
    while done < n {
        let mut s = V::new(); let mut how = Vec::new();
        let base = ([2, 2, 2], [rng.i(12, 26), rng.i(12, 26), rng.i(8, 26)]);
        s.bx(base.0, base.1, true);
        let f = |a: [i32; 3]| a.map(f64::from);
        let mut b = blk(f(base.0), f(base.1)); how.push(format!("+{base:?}"));
        let mut bad = false;
        for _ in 0..rng.i(1, 3) {
            let mut p = [0; 3]; let mut q = [0; 3];
            for i in 0..3 { p[i] = rng.i(0, 20); q[i] = p[i] + rng.i(4, 14); }
            let add = rng.f() < 0.45;
            if add { for i in 0..3 { p[i] = p[i].max(1); q[i] = q[i].min(28); } }
            if (0..3).any(|i| q[i] - p[i] < 3) { continue; }
            let c = blk(f(p), f(q));
            match if add { with(&b, &c) } else { less(&b, &c) } { Ok(x) => b = x, Err(_) => { bad = true; break; } }
            s.bx(p, q, add); how.push(format!("{}{:?}", if add { '+' } else { '-' }, (p, q)));
        }
        if bad || how.len() < 2 || b.shells().count() != 1 || s.comps() != 1 { continue; }
        let b = if mode & 1 == 1 { match step(&b) { Ok(x) => x, Err(e) => { tab.add(&format!("operand {}", short(&e)), &how.join(" ")); continue; } } } else { b };
        let Ok(m) = mesh_of(&b, 1e-5) else { continue };
        let faces: Vec<FaceKey> = b.faces().map(|(f, _)| f).collect();
        for &fk in &faces {
            // squares of the face, by the operand's mesh
            let tris: Vec<[P3; 3]> = m.tri.iter().filter(|t| t.0 == fk).map(|t| t.1).collect();
            let nn = cross(sub(tris[0][1], tris[0][0]), sub(tris[0][2], tris[0][0]));
            let ax = (0..3).max_by(|&i, &j| nn[i].abs().total_cmp(&nn[j].abs())).unwrap();
            let out = if nn[ax] > 0. { 1 } else { -1 }; let c = tris[0][0][ax].round() as i32;
            let (u, w) = ((ax + 1) % 3, (ax + 2) % 3);
            let mut sq = Vec::new();
            for i in 0..G as i32 { for j in 0..G as i32 { let q = (f64::from(i) + 0.51371, f64::from(j) + 0.47193);
                if tris.iter().any(|t| inside(&[(t[0][u], t[0][w]), (t[1][u], t[1][w]), (t[2][u], t[2][w])], q)) { sq.push((i, j)); } } }
            // risen?
            let cell = |i: i32, j: i32, k: i32| { let mut p = [0; 3]; p[ax] = k; p[u] = i; p[w] = j; p };
            let (ink, outk) = if out > 0 { (c - 1, c) } else { (c, c - 1) };
            let risen = sq.iter().any(|&(i, j)| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| s.at(cell(i + d.0, j + d.1, outk))));
            if !risen && mode & 2 == 0 { continue; }
            let mut sl = s.clone(); let mut gap = false;
            for &(i, j) in &sq { if s.at(cell(i, j, outk)) || !s.at(cell(i, j, ink)) { gap = true; } sl.put(cell(i, j, outk), true); if s.at(cell(i, j, outk + out)) { gap = true; } }
            if gap { continue; }
            let mut hol = V::new(); let mut stray = false;
            for p in V::all() { if !sl.at(p) { continue; } let mut all = true;
                'o: for x in -1..=1 { for y in -1..=1 { for z in -1..=1 { if !sl.at([p[0] + x, p[1] + y, p[2] + z]) { all = false; break 'o; } } } }
                if all { if !s.at(p) { stray = true; } hol.put(p, true); } }
            if stray { tab.add("stray reference", &how.join(" ")); continue; }
            let mut want = s.clone(); for p in V::all() { if hol.at(p) { want.put(p, false); } }
            let touches = sq.iter().filter(|&&(i, j)| hol.at(cell(i, j, ink))).count();
            let vol = want.0.iter().filter(|x| **x).count() as f64;
            done += 1;
            let ex = format!("{} | face axis {ax} at {c} dir {out} square {:?}", how.join(" "), sq[sq.len() / 2]);
            let refr = format!("touch{} wantcomps{} holcomps{}", u8::from(touches > 0), want.comps(), hol.comps());
            let r = match open(&b, &[fk], 1.) {
                Err(e) => format!("REFUSED risen{} {refr} {}", u8::from(risen), short(&e)),
                Ok(k) => {
                    let mut bads = Vec::new();
                    match volume(&k) { Ok((v, _)) if (v - vol).abs() < 1e-5 => {} o => bads.push(format!("VOL {o:?} want {vol}")) }
                    if let Err(e) = topo::validate_geometric(&k, Tol::witness()) { bads.push(format!("TIER3 {}", cut(&format!("{e:?}"), 100))); }
                    match mesh_of(&k, 1e-5) { Err(e) => bads.push(e), Ok(mm) => {
                        let mut wr = 0;
                        for _ in 0..800 { let p = [chk.i(0, 29), chk.i(0, 29), chk.i(0, 29)]; let x = [f64::from(p[0]) + 0.51, f64::from(p[1]) + 0.47, f64::from(p[2]) + 0.53]; if (mm.wind(x) - f64::from(u8::from(want.at(p)))).abs() > 0.01 { wr += 1; } }
                        if wr > 0 { bads.push(format!("MEMBERSHIP {wr}")); }
                        let ov = covers(&mm, ax, f64::from(c), 0., f64::from(G as i32), 0.5);
                        if ov > 1 { bads.push(format!("OVERLAP {ov} faces cover one place of the opened plane")); } } }
                    if mode & 4 == 4 { match step(&k) { Err(e) => bads.push(format!("STEP {e}")), Ok(z) => match volume(&z) { Ok((v, _)) if (v - vol).abs() < 1e-5 => {} o => bads.push(format!("STEPVOL {o:?}")) } } }
                    if bads.is_empty() { format!("OK risen{} {refr}", u8::from(risen)) } else { format!("BAD {refr} {}", short(&bads.join(" | "))) }
                }
            };
            tab.add(&r, &ex);
        }
    }
    tab.show();
}

fn posed(b: &B) -> Result<B, String> {
    use geom_core::{RigidMotion, UnitVec3, Vec3};
    let turn = |b: &B, u, a: f64| b.moved_by(&topo::Isometry::Proper(RigidMotion::rotation(u, a).unwrap()), Tol::witness()).map_err(|e| cut(&format!("{e:?}"), 200));
    let b = turn(b, UnitVec3::exact_z(), 0.7)?;
    let b = turn(&b, UnitVec3::exact_x(), 1.1)?;
    b.moved_by(&topo::Isometry::Proper(RigidMotion::translation(Vec3::new(10., -10., 10.)).unwrap()), Tol::witness()).map_err(|e| cut(&format!("{e:?}"), 200))
}

fn more() {
    let rng = &mut Rng(11);
    use core::f64::consts::PI;
    // Counterbores whose shoulder is narrower than the wall is thick.
    for (w, t) in [(5., 2.), (3., 2.), (2.01, 2.), (2., 2.), (1.99, 2.), (1.5, 2.), (1., 2.), (0.5, 2.), (0.5, 1.), (1.5, 1.)] {
        for via in [false, true] {
            let r = 5.; let rr = r + w;
            let b = less(&blk([0., 0., 0.], [60., 40., 30.]), &rod(30., 20., r, (-5., 35.))).and_then(|b| less(&b, &rod(30., 20., rr, (20., 40.))));
            let b = if via { b.and_then(|b| step(&b)) } else { b };
            let b = match b { Ok(b) => b, Err(e) => { println!("counterbore {w}: operand {e}"); continue } };
            let f = faces_at(&b, [30. + r + w / 2., 20., 20.]);
            let hol = (60. - 2. * t) * (40. - 2. * t) * (30. - 2. * t) - PI * (rr + t).powi(2) * (10. - t) - PI * (r + t).powi(2) * (20. - t);
            let want = 72_000. - PI * r * r * 20. - PI * rr * rr * 10. - hol;
            match open(&b, &f, t) { Err(e) => println!("counterbore shoulder {w}, t {t}, step {via}: REFUSED {e}"),
                Ok(k) => { let c = mesh_of(&k, 1e-5).map(|m| covers(&m, 2, 20., 0., 60., 0.25));
                    println!("counterbore shoulder {w}, t {t}, step {via}: faces over one place {c:?} {}", judge(&k, Some(want), None, rng, 1e-5, 0)); } }
        }
    }
    // Several designated faces on one plane: a turned part's caps and steps, each order.
    let cup = [(0., 0.), (20., 0.), (20., 30.), (0., 30.)];
    let tube = [(8., 0.), (20., 0.), (20., 30.), (8., 30.)];
    let step_ = [(0., 0.), (20., 0.), (20., 10.), (10., 10.), (10., 30.), (0., 30.)];
    let flange = [(5., 0.), (20., 0.), (20., 10.), (10., 10.), (10., 30.), (5., 30.)];
    for (what, o, y) in [("cup", &cup[..], 30.), ("tube", &tube[..], 30.), ("shaft step", &step_[..], 10.), ("flange step", &flange[..], 10.)] {
        for via in [false, true] {
            let b = turned(o, Revolution::Full);
            let b = if via { match step(&b) { Ok(b) => b, Err(e) => { println!("{what}: {e}"); continue } } } else { b };
            let f: Vec<FaceKey> = b.faces().map(|(f, _)| f).filter(|&f| matches!(b.face_surface(f), Ok(geom::Surface::Plane { frame }) if (frame.origin().y / MM - y).abs() < 1e-6 && frame.axis().y.abs() > 0.9)).collect();
            let mut back = f.clone(); back.reverse();
            for g in [f, back] { for t in [1., 2.] {
                println!("{what}, {} faces, step {via}, t {t}: {}", g.len(), match open(&b, &g, t) { Ok(k) => judge(&k, None, None, rng, 1e-5, 0), Err(e) => format!("REFUSED {e}") });
            } }
        }
    }
    // Both undersides of a T, natively and read back.
    let tee = [(20., -30.), (40., -30.), (40., 0.), (60., 0.), (60., 15.), (0., 15.), (0., 0.), (20., 0.)];
    let cross_ = [(20., 0.), (40., 0.), (40., 20.), (60., 20.), (60., 40.), (40., 40.), (40., 60.), (20., 60.), (20., 40.), (0., 40.), (0., 20.), (20., 20.)];
    for via in [false, true] { for t in [1., 2.] {
        println!("{}", prism_case(&format!("T both, step {via}, t {t}"), &tee, &[2, 6], t, 20., via, rng));
        println!("{}", prism_case(&format!("T one, step {via}, t {t}"), &tee, &[2], t, 20., via, rng));
        println!("{}", prism_case(&format!("cross, two arms, step {via}, t {t}"), &cross_, &[4, 10], t, 20., via, rng));
        println!("{}", prism_case(&format!("cross, one side twice, step {via}, t {t}"), &cross_, &[4, 8], t, 20., via, rng));
    } }
    // A plate with a hole through it and a wall that rises at its edge.
    for d in [12., 5., 3.9, 3., 2.5] { for via in [false, true] { for t in [1., 2.] {
        let b = with(&blk([0., 0., 0.], [60., 40., 10.]), &blk([0., 0., 0.], [15., 40., 30.])).and_then(|b| less(&b, &rod(15. + d + 4., 20., 4., (-5., 15.))));
        let b = if via { b.and_then(|b| step(&b)) } else { b };
        let b = match b { Ok(b) => b, Err(e) => { println!("operand {e}"); continue } };
        let f = faces_at(&b, [55., 5., 10.]);
        let hol = (60. - 2. * t) * (40. - 2. * t) * (10. - t) + (15. - 2. * t) * (40. - 2. * t) * (20. - t) - PI * f64::powi(4. + t, 2) * (10. - t);
        let want = 24_000. + 12_000. - PI * 160. - hol;
        println!("plate, hole {d} from the wall, step {via}, t {t}: {}", match open(&b, &f, t) { Ok(k) => { let c = mesh_of(&k, 1e-5).map(|m| covers(&m, 2, 10., 0., 60., 0.25)); format!("over one place {c:?} {}", judge(&k, Some(want), None, rng, 1e-5, 0)) } Err(e) => format!("REFUSED {e}") });
    } } }
}

#[derive(Clone)]
enum S { Disc((f64, f64), f64), Poly(Vec<(f64, f64)>) }
impl S {
    fn moved(&self, t: f64) -> S { match self { S::Disc(c, r) => S::Disc(*c, r - t), S::Poly(o) => S::Poly(moved(o, &vec![t; o.len()])) } }
    /// The span at height `y`.
    fn at(&self, y: f64) -> Option<(f64, f64)> { match self {
        S::Disc(c, r) => { let h = r * r - (y - c.1).powi(2); (h > 0. && *r > 0.).then(|| (c.0 - h.sqrt(), c.0 + h.sqrt())) }
        S::Poly(o) => { let n = o.len(); let mut x: Vec<f64> = (0..n).filter_map(|i| { let (a, b) = (o[i], o[(i + 1) % n]); ((a.1 > y) != (b.1 > y)).then(|| (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0) }).collect(); x.sort_by(f64::total_cmp); (x.len() == 2).then(|| (x[0], x[1])) } } }
    fn has(&self, p: (f64, f64)) -> bool { self.at(p.1).is_some_and(|(a, b)| a < p.0 && p.0 < b) }
    fn body(&self, z: (f64, f64)) -> B { match self { S::Disc(c, r) => rod(c.0, c.1, *r, z), S::Poly(o) => poly(o, z) } }
}
fn union_area(s: &[S]) -> f64 {
    let n = 400_000; let (lo, hi) = (-60., 120.); let h = (hi - lo) / n as f64; let mut a = 0.;
    for i in 0..n { let y = lo + (i as f64 + 0.5) * h; let mut v: Vec<_> = s.iter().filter_map(|s| s.at(y)).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut e = f64::MIN; for (p, q) in v { a += (q - p.max(e)).max(0.) * h; e = e.max(q); } }
    a
}
/// A plate with convex bosses through its rim or on it, the plate opened at its top.
fn bosses(seed: u64, n: usize, mode: u64) {
    let mut rng = Rng(seed); let mut chk = Rng(99); let mut tab = Tab(BTreeMap::new()); let mut done = 0;
    while done < n {
        let plate = if rng.f() < 0.5 { S::Poly(vec![(0., 0.), (60., 0.), (60., 40.), (0., 40.)]) } else { S::Disc((30., 20.), rng.r(18., 28.)) };
        let k = rng.i(1, 3); let mut f = Vec::new();
        for _ in 0..k { let c = (rng.r(0., 60.), rng.r(-3., 43.));
            f.push(if rng.f() < 0.6 { S::Disc(c, rng.r(6., 14.)) } else { let (a, w, h) = (rng.r(0., 1.57), rng.r(5., 14.), rng.r(5., 14.)); let (s, q) = a.sin_cos();
                S::Poly([(-w, -h), (w, -h), (w, h), (-w, h)].iter().map(|&(x, y)| (c.0 + x * q - y * s, c.1 + x * s + y * q)).collect()) }); }
        let t = [0.5, 1., 2., rng.r(0.3, 3.)][rng.i(0, 3) as usize];
        let (h, top) = (12., 30.);
        let mut b = plate.body((0., h)); let mut bad = false;
        for x in &f { match with(&b, &x.body((0., top))) { Ok(c) => b = c, Err(_) => { bad = true; break } } }
        if bad { continue; }
        // a place on the plate's top clear of the bosses
        let mut at = None; for _ in 0..200 { let p = (rng.r(0., 60.), rng.r(0., 40.)); if plate.has(p) && !f.iter().any(|x| x.has(p)) { at = Some(p); break; } }
        let Some(at) = at else { continue };
        let b = if mode & 1 == 1 { match step(&b) { Ok(b) => b, Err(e) => { tab.add(&format!("operand {}", short(&e)), ""); continue } } } else { b };
        let Ok(m) = mesh_of(&b, 1e-5) else { tab.add("operand does not mesh", ""); continue };
        let tops: Vec<FaceKey> = { let mut v: Vec<_> = m.tri.iter().filter(|t| t.1.iter().all(|p| (p[2] - h).abs() < 1e-7)).map(|t| t.0).collect(); v.sort(); v.dedup(); v };
        if tops.len() != 1 { tab.add("the top is more than one face", ""); continue; }
        done += 1;
        let ex = format!("t {t} plate {} bosses {}", show(&plate), f.iter().map(show).collect::<Vec<_>>().join(" "));
        let _ = at;
        match open(&b, &tops, t) {
            Err(e) => tab.add(&format!("REFUSED {}", short(&e)), &ex),
            Ok(c) => {
                let pt = plate.moved(t); let ft: Vec<S> = f.iter().map(|x| x.moved(t)).collect();
                let mut all = vec![plate.clone()]; all.extend(f.iter().cloned()); let mut low = vec![pt.clone()]; low.extend(ft.iter().cloned());
                let want = union_area(&all) * h + union_area(&f) * (top - h) - union_area(&low) * (h - t) - union_area(&ft) * (top - t - h);
                let mem = |p: P3| { let q = (p[0], p[1]); let z = p[2];
                    let inn = if z < h { z > 0. && all.iter().any(|x| x.has(q)) } else { z < top && f.iter().any(|x| x.has(q)) };
                    let hol = if z < h { z > t && low.iter().any(|x| x.has(q)) } else { z < top - t && ft.iter().any(|x| x.has(q)) };
                    inn && !hol };
                let mut r = judge(&c, None, Some((&mem, [[-15., -20., -1.], [75., 60., 31.]])), &mut chk, 2e-5, 1500);
                if let Ok((v, _)) = volume(&c) { if (v - want).abs() > 2e-5 * want { r = format!("BAD VOL {v} want {want} {r}"); } }
                if let Ok(m) = mesh_of(&c, 2e-5) { let k = covers(&m, 2, h, -20., 80., 0.4); if k > 1 { r = format!("BAD OVERLAP {k} faces over one place {r}"); } }
                if mode & 2 == 2 { match step(&c) { Err(e) => r = format!("BAD STEP operand {:?} {} {r}", step(&b).map(|_| ()), &e[e.len().saturating_sub(120)..]), Ok(z) => if let (Ok((a, _)), Ok((b, _))) = (volume(&z), volume(&c)) { if (a - b).abs() > 1e-5 * b { r = format!("BAD STEPVOL {a} {b}"); } } } }
                tab.add(&if r.starts_with("ok") { "OK".to_string() } else { cut(&short(&r), 200) }, &format!("{ex} :: {}", cut(&r, 400)));
            }
        }
    }
    tab.show();
}
fn show(s: &S) -> String { match s { S::Disc(c, r) => format!("disc({:.4},{:.4};{:.4})", c.0, c.1, r), S::Poly(o) => format!("poly{:?}", o.iter().map(|p| ((p.0 * 1e4).round() / 1e4, (p.1 * 1e4).round() / 1e4)).collect::<Vec<_>>()) } }

/// Part turns of a stepped outline, opened at a round wall or a step.
fn wedges(seed: u64, n: usize, mode: u64) {
    let mut rng = Rng(seed); let mut chk = Rng(99); let mut tab = Tab(BTreeMap::new()); let mut done = 0;
    while done < n {
        let k = rng.i(2, 4) as usize; let bore = if rng.f() < 0.5 { 0. } else { rng.r(3., 8.) };
        let mut o = vec![(bore, 0.)]; let mut y = 0.; let mut last = 0.;
        for _ in 0..k { let mut r = rng.r(bore + 8., 30.); while (r - last).abs() < 1. { r = rng.r(bore + 8., 30.); } o.push((r, y)); y += if mode & 4 == 4 { rng.r(0.5, 6.) } else { rng.r(6., 14.) }; o.push((r, y)); last = r; }
        o.push((bore, y)); let nn = o.len();
        let t = [0.5, 1., 2., rng.r(0.3, 2.5)][rng.i(0, 3) as usize]; let th = rng.r(0.8, 3.14);
        let s = rng.i(1, nn as i32 - 3) as usize;
        let d: Vec<f64> = (0..nn).map(|i| if i == s || (i == nn - 1 && bore == 0.) { 0. } else { t }).collect();
        let hh = moved(&o, &d); if !hollow_ok(&o, &hh) { continue; }
        let b = match quiet(|| turned(&o, Revolution::Partial(th))) { Ok(b) => b, Err(e) => { tab.add(&format!("operand {}", short(&e)), ""); continue } };
        let b = if mode & 1 == 1 { match step(&b) { Ok(b) => b, Err(e) => { tab.add(&format!("operand {}", short(&e)), ""); continue } } } else { b };
        done += 1;
        let ex = format!("{o:?} turn {th} side {s} t {t}");
        let want_face = side_mid(&o, s); let flat = (o[s].1 - o[(s + 1) % nn].1).abs() < 1e-9;
        let f: Vec<FaceKey> = b.faces().map(|(f, _)| f).filter(|&f| match b.face_surface(f) {
            Ok(geom::Surface::Cylinder { radius, .. }) if !flat => (radius.get() / MM - want_face.0).abs() < 1e-7,
            Ok(geom::Surface::Plane { frame }) if flat => frame.axis().y.abs() > 0.9 && (frame.origin().y / MM - want_face.1).abs() < 1e-7,
            _ => false }).collect();
        if f.is_empty() { tab.add("no face", &ex); continue; }
        match open(&b, &f, t) {
            Err(e) => tab.add(&format!("REFUSED flat{} {}", u8::from(flat), short(&e)), &ex),
            Ok(c) => {
                // which way the turn goes is read off the operand's own mesh
                let m = mesh_of(&b, 1e-5).unwrap(); let (mut lo, mut hi) = (0f64, 0f64);
                for q in &m.tri { for p in q.1 { if p[0].hypot(p[2]) > 1e-3 { let a = p[2].atan2(p[0]); lo = lo.min(a); hi = hi.max(a); } } }
                let sg = if hi > -lo { 1. } else { -1. };
                let hol = |p: P3| { let r = p[0].hypot(p[2]); let z = p[2] * sg; inside(&hh, (r, p[1])) && z > t && p[0] * th.sin() - z * th.cos() > t };
                let mem = |p: P3| { let r = p[0].hypot(p[2]); let a = (p[2] * sg).atan2(p[0]); inside(&o, (r, p[1])) && a > 0. && a < th && !hol(p) };
                let mut r = judge(&c, None, Some((&mem, [[-31., -1., -31.], [31., y + 1., 31.]])), &mut chk, 2e-5, 2500);
                let high = |o: &[(f64, f64)], r: f64| { let nn = o.len(); let mut y: Vec<f64> = (0..nn).filter_map(|i| { let (a, b) = (o[i], o[(i + 1) % nn]); ((a.0 > r) != (b.0 > r)).then(|| (b.1 - a.1) * (r - a.0) / (b.0 - a.0) + a.1) }).collect(); y.sort_by(f64::total_cmp); y.chunks(2).map(|c| c[1] - c[0]).sum::<f64>() };
                let nn2 = 300_000; let h = 31. / nn2 as f64; let mut want = 0.;
                for i in 0..nn2 { let r = (i as f64 + 0.5) * h; want += th * r * high(&o, r) * h; let g = th - 2. * (t / r).min(1.).asin(); if r > t && g > 0. { want -= g * r * high(&hh, r) * h; } }
                if let Ok((v, _)) = volume(&c) { if (v - want).abs() > 1e-4 * want { r = format!("BAD VOL {v} want {want} {r}"); } }
                if mode & 2 == 2 { match step(&c) { Err(e) => r = format!("BAD STEP {e} {r}"), Ok(z) => if let (Ok((a, _)), Ok((b, _))) = (volume(&z), volume(&c)) { if (a - b).abs() > 1e-5 * b { r = format!("BAD STEPVOL {a} {b}"); } } } }
                tab.add(&if r.starts_with("ok") { format!("OK flat{}", u8::from(flat)) } else { cut(&short(&r), 200) }, &format!("{ex} :: {}", cut(&r, 400)));
            }
        }
    }
    tab.show();
}

/// What a user does next with an opened part.
fn usable() {
    let rng = &mut Rng(5);
    let ell = [(0., 0.), (40., 0.), (40., 15.), (15., 15.), (15., 40.), (0., 40.)];
    let chan = [(0., 0.), (60., 0.), (60., 40.), (45., 40.), (45., 15.), (15., 15.), (15., 40.), (0., 40.)];
    let pocket = less(&blk([0., 0., 0.], [60., 40., 30.]), &blk([20., 10., 10.], [40., 30., 40.])).unwrap();
    let mut arm = Ok(blk([0., 0., 0.], [60., 40., 10.])); let d = 1.;
    for (p, q) in [([40., d, 5.], [50., 30., 30.]), ([40., d, 20.], [80., 30., 30.]), ([70., d, 2.], [80., 30., 30.]), ([55., d, 2.], [80., 30., 8.])] { arm = arm.and_then(|b| with(&b, &blk(p, q))); }
    let cases = [("L", poly(&ell, (0., 20.)), [30., 15., 10.]), ("channel", poly(&chan, (0., 20.)), [30., 15., 10.]), ("pocket", pocket, [30., 20., 10.]), ("near arm", arm.unwrap(), [5., 5., 10.])];
    for (what, b, at) in &cases {
        for t in [1., 2.] {
            let f = faces_at(b, *at);
            let k = match open(b, &f, t) { Ok(k) => k, Err(e) => { println!("{what} t {t}: REFUSED {e}"); continue } };
            let v = volume(&k).unwrap().0;
            println!("{what} t {t}: {}", judge(&k, None, None, rng, 1e-5, 0));
            // posed first, then opened; and opened, then posed
            match posed(&k) { Ok(p) => println!("   moved after: {} (was {v})", judge(&p, None, None, rng, 1e-5, 0)), Err(e) => println!("   moved after: {e}") }
            match posed(b) { Ok(p) => { let ks: Vec<FaceKey> = b.faces().map(|(f, _)| f).zip(p.faces().map(|(f, _)| f)).filter(|(a, _)| f.contains(a)).map(|(_, c)| c).collect();
                match open(&p, &ks, t) { Ok(c) => println!("   moved before: {} (was {v})", judge(&c, None, None, rng, 1e-5, 0)), Err(e) => println!("   moved before: REFUSED {e}") } } Err(e) => println!("   {e}") }
            // a box through the rim, near the crossing
            let near = match *what { "L" => [15., 15., 2.], "channel" => [15., 15., 2.], "pocket" => [20., 10., 10.], _ => [45., 1., 10.] };
            let tool = blk([near[0] - 3.3, near[1] - 3.1, near[2] - 3.7], [near[0] + 3.9, near[1] + 3.7, near[2] + 4.1]);
            let (cutb, both, join) = (less(&k, &tool), topo::intersect(&k, &tool, Tol::witness()).map_err(|e| cut(&format!("{e:?}"), 160)), with(&k, &tool));
            let vv = |r: &Result<B, String>| r.as_ref().map_err(Clone::clone).and_then(|b| volume(b).map(|v| v.0));
            let iv = both.and_then(|r| r.body().map(|b| Body::clone(&b.body)).ok_or_else(|| "none".to_string())).and_then(|b| quiet(|| finished("i", b, Tol::witness()))).and_then(|b| volume(&b).map(|v| v.0));
            let tv = volume(&tool).unwrap().0;
            println!("   cut {:?} meet {:?} sum-off {:?} join-off {:?}", vv(&cutb), iv, vv(&cutb).ok().zip(iv.clone().ok()).map(|(a, c)| a + c - v), vv(&join).map(|j| iv.clone().map(|c| j - (v + tv - c))));
            if let Ok(c) = &cutb { println!("   cut body: {}", judge(c, None, None, rng, 1e-5, 0)); }
            // round each edge that ends the rim
            let mut ok = 0; let mut no: BTreeMap<String, usize> = BTreeMap::new();
            for (e, _) in k.edges() { match quiet(|| sweep::blend::fillet_edges(&k, &[e], 0.3 * MM, Tol::witness())) {
                Ok(Ok(r)) => match quiet(|| finished("r", Body::clone(&r.body), Tol::witness())) { Ok(r) if mesh_of(&r, 1e-5).is_ok() => ok += 1, Ok(_) => *no.entry("no mesh".into()).or_default() += 1, Err(e) => *no.entry(short(&e)).or_default() += 1 },
                Ok(Err(e)) => *no.entry(cut(&short(&format!("{e:?}")), 90)).or_default() += 1, Err(e) => *no.entry(short(&e)).or_default() += 1 } }
            println!("   rounds: {ok} edges round, not: {no:?}");
            println!("   shelled again at 0.2: {}", match open(&k, &[], 0.2) { Ok(c) => judge(&c, None, None, rng, 1e-5, 0), Err(e) => format!("REFUSED {e}") });
        }
    }
}

fn timed() {
    let ell = poly(&[(0., 0.), (40., 0.), (40., 15.), (15., 15.), (15., 40.), (0., 40.)], (0., 20.));
    let bx = blk([0., 0., 0.], [40., 30., 20.]);
    let holed = less(&blk([0., 0., 0.], [60., 40., 20.]), &rod(30., 20., 6., (-5., 25.))).unwrap();
    for (what, b, at) in [("box", &bx, [20., 15., 20.]), ("holed top", &holed, [5., 5., 20.]), ("L at its foot's end", &ell, [40., 7., 10.]), ("L inner", &ell, [30., 15., 10.])] {
        let f = faces_at(b, at); let mut v = Vec::new(); let mut r = String::new();
        for _ in 0..60 { let s = std::time::Instant::now(); let k = open(b, &f, 2.); v.push(s.elapsed().as_secs_f64() * 1e3); r = match k { Ok(_) => "ok".into(), Err(e) => cut(&e, 60) }; }
        v.sort_by(f64::total_cmp); println!("{what}: median {:.3} ms, least {:.3} ms ({r})", v[30], v[0]);
    }
}

/// Holes and pads close to a wall that rises, closer than the wall is thick,
/// and a T that is one plane twice.
fn near() {
    let rng = &mut Rng(3); use core::f64::consts::PI;
    for d in [2.5, 2., 1.99, 1.5, 1., 0.5, 0.1] { for via in [false, true] { for t in [1., 2.] {
        let b = with(&blk([0., 0., 0.], [60., 40., 10.]), &blk([0., 0., 0.], [15., 40., 30.])).and_then(|b| less(&b, &rod(15. + d + 4., 20., 4., (-5., 15.))));
        let b = if via { b.and_then(|b| step(&b)) } else { b };
        let b = match b { Ok(b) => b, Err(e) => { println!("operand {e}"); continue } };
        let f = faces_at(&b, [55., 5., 10.]);
        // the hollow's own hole, less what of it lies under the wall past the wall's inner side, at the leg above
        let hol = (60. - 2. * t) * (40. - 2. * t) * (10. - t) + (15. - 2. * t) * (40. - 2. * t) * (20. - t) - PI * f64::powi(4. + t, 2) * (10. - t);
        let want = 24_000. + 12_000. - PI * 160. - hol;
        println!("hole {d} from a rising wall, step {via}, t {t}: {}", match open(&b, &f, t) { Ok(k) => { let c = mesh_of(&k, 1e-5).map(|m| covers(&m, 2, 10., 0., 60., 0.25)); format!("over one place {c:?} {}", judge(&k, Some(want), None, rng, 1e-5, 0)) } Err(e) => format!("REFUSED {e}") });
    } } }
    // the same T: drawn, joined from two bars, read back
    let bar = blk([0., 0., 0.], [60., 15., 20.]); let stem = blk([20., -30., 0.], [40., 5., 20.]);
    if let Ok(b) = with(&bar, &stem) { for (what, b) in [("joined", Ok(b.clone())), ("joined and read back", step(&b))] { let Ok(b) = b else { println!("{what}: no operand"); continue };
        let (l, r) = (faces_at(&b, [10., 0., 9.]), faces_at(&b, [50., 0., 9.])); let both = [l.clone(), r.clone()].concat();
        for (w, f) in [("left", l), ("right", r), ("both", both)] { println!("T {what}, {w}: {}", match open(&b, &f, 2.) { Ok(k) => judge(&k, None, None, rng, 1e-5, 0), Err(e) => format!("REFUSED {e}") }); } } }
}

/// One line a case, the same on both sides unless something moved: census,
/// the volume's bits, and the record's rows that both sides have.
fn survey(seed: u64, n: usize) {
    let mut rng = Rng(seed);
    let mut done = 0;
    while done < n {
        let kind = rng.i(0, 5);
        let b = quiet(|| match kind {
            0 | 1 => { let (w, d, h) = (rng.r(30., 60.), rng.r(30., 50.), rng.r(15., 30.)); let mut b = blk([0., 0., 0.], [w, d, h]);
                for _ in 0..rng.i(0, 2) { let r = rng.r(2., 6.); let (x, y) = (rng.r(10., w - 10.), rng.r(10., d - 10.)); let c = match rng.i(0, 2) { 0 => rod(x, y, r, (-5., h + 5.)), 1 => rod(x, y, r, (h * 0.5, h + 5.)), _ => blk([x - r, y - r, -5.], [x + r, y + r, h + 5.]) }; if let Ok(c) = less(&b, &c) { b = c; } }
                b }
            2 => { let b = blk([0., 0., 0.], [rng.r(30., 60.), rng.r(30., 50.), rng.r(15., 30.)]); let es: Vec<_> = b.edges().map(|(e, _)| e).collect(); let k = rng.i(1, 3) as usize; let pick: Vec<_> = (0..k).map(|_| es[rng.i(0, 11) as usize]).collect(); let r = rng.r(2., 6.);
                match sweep::blend::fillet_edges(&b, &pick, r * MM, Tol::witness()) { Ok(f) => finished("r", Body::clone(&f.body), Tol::witness()), Err(_) => b } }
            3 => { let a = if rng.f() < 0.5 { 0. } else { rng.r(5., 10.) }; let (r, s, h) = (rng.r(16., 30.), rng.r(16., 30.), rng.r(10., 30.)); turned(&[(a, 0.), (r, 0.), (s, h), (a, h)], if rng.f() < 0.5 { Revolution::Full } else { Revolution::Partial(rng.r(0.7, 6.)) }) }
            4 => { let b = rng.r(-0.6, 0.9); prism(&[(0., 0., 0.), (50., 0., b), (50., 35., 0.), (0., 30., rng.r(-0.5, 0.8))], (0., rng.r(10., 30.))) }
            _ => { let r = rng.r(10., 20.); let v = vec![(Point2::new(0., -r * MM), 1.0), (Point2::new(0., r * MM), 0.)]; let s = finished("ball", revolved_about_y(v, Revolution::Full, Tol::witness()), Tol::witness()); less(&s, &blk([-30., rng.r(-5., 10.), -30.], [30., 40., 30.])).unwrap() }
        });
        let Ok(b) = b else { rng.next(); continue };
        done += 1;
        let fs: Vec<FaceKey> = b.faces().map(|(f, _)| f).collect(); let k = rng.i(1, 2) as usize;
        let mut f: Vec<FaceKey> = (0..k).map(|_| fs[rng.i(0, fs.len() as i32 - 1) as usize]).collect(); f.dedup();
        // a wall in two halves opens as one
        let key = |f: FaceKey| b.get_face(f).unwrap().surface; let ks: Vec<_> = f.iter().map(|&x| key(x)).collect();
        for &g in &fs { if ks.contains(&key(g)) && !f.contains(&g) { f.push(g); } }
        let t = [0.5, 1., 2.][rng.i(0, 2) as usize];
        let line = match quiet(|| topo::shell_open(&b, t * MM, &f, Tol::witness(), geom_core::WorkAllowance::ONE)) {
            Err(e) => e, Ok(Err(e)) => format!("REFUSED {}", cut(&e.to_string(), 200)),
            Ok(Ok(s)) => { let v = volume(&s.body); let mut rec = String::new();
                for r in &s.naming.rims { rec += &format!("{:?}{:?}{:?}{:?}{:?}{:?}{:?}", r.sources, r.side, r.rim, r.ring, r.ring_edges, r.ring_vertices, r.seam_pieces); for h in &r.holes { rec += &format!("{:?}{:?}{:?}{:?}", h.face, h.ring, h.ring_edges, h.ring_vertices); } }
                let inner = format!("{:?}{:?}{:?}", s.naming.inner, s.naming.inner_edges, s.naming.inner_vertices); let dead = format!("{:?}", s.naming.dead); let cells = format!("{:?}{:?}{:?}", s.body.faces().map(|f| f.0).collect::<Vec<_>>(), s.body.edges().map(|f| f.0).collect::<Vec<_>>(), s.body.vertices().map(|f| f.0).collect::<Vec<_>>());
                let h = |s: &str| { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); s.hash(&mut h); h.finish() & 0xffff_ffff };
                format!("{} vol {:?} rims {:08x} inner {:08x} dead {:08x} cells {:08x} holes {}", census(&s.body), v.map(|v| (v.0 * 1e6).round() / 1e6), h(&rec), h(&inner), h(&dead), h(&cells), s.naming.rims.iter().map(|r| r.holes.len()).sum::<usize>()) } };
        println!("{done} kind{kind} open {} t {t}: {line}", f.len());
    }
}
