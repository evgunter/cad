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
        Err(e) => Err(format!("import: {}", cut(&format!("{}", e.render()), 300))),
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
    fn add(&mut self, k: &str, ex: &str) { let e = self.0.entry(k.to_string()).or_insert((0, ex.to_string())); e.0 += 1; }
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
    // A Z: one side falls, the other rises; and a step between two rises of unlike height.
    for r in [0.5, 1., 1.5, 2., 2.5, 5.] {
        let o = [(0., 0.), (40., 0.), (40., 15. + r), (30., 15. + r), (30., 15.), (15., 15.), (15., 40.), (0., 40.)];
        println!("{}", prism_case(&format!("low far wall {r}, t 2"), &o, &[4], 2., 20., false, rng));
    }
}

fn polys(seed: u64, n: usize, via: bool) {
    let mut rng = Rng(seed);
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
        let r = prism_case("", &o, &[s], t, 25., via, &mut rng);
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
    let mut rng = Rng(seed);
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
            for i in 0..G as i32 { for j in 0..G as i32 { let q = (f64::from(i) + 0.503, f64::from(j) + 0.497);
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
                        for _ in 0..800 { let p = [rng.i(0, 29), rng.i(0, 29), rng.i(0, 29)]; let x = [f64::from(p[0]) + 0.51, f64::from(p[1]) + 0.47, f64::from(p[2]) + 0.53]; if (mm.wind(x) - f64::from(u8::from(want.at(p)))).abs() > 0.01 { wr += 1; } }
                        if wr > 0 { bads.push(format!("MEMBERSHIP {wr}")); } } }
                    if mode & 4 == 4 { match step(&k) { Err(e) => bads.push(format!("STEP {e}")), Ok(z) => match volume(&z) { Ok((v, _)) if (v - vol).abs() < 1e-5 => {} o => bads.push(format!("STEPVOL {o:?}")) } } }
                    if bads.is_empty() { format!("OK risen{} {refr}", u8::from(risen)) } else { format!("BAD {refr} {}", short(&bads.join(" | "))) }
                }
            };
            tab.add(&r, &ex);
        }
    }
    tab.show();
}
