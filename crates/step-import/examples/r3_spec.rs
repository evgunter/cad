//! Review probe: bodies written as lines of text, opened, and held to a second
//! text for the hollow by winding numbers, with a check for two sheets of the
//! boundary lying on each other. Lines on stdin:
//! `name ; t ; x,y,z [x,y,z ..] ; op ; op .. = hollow op ; ..`   (millimetres)
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::f64::consts::PI;
use sweep::Revolution;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, FaceKey};

type P = [f64; 3];
#[derive(Clone, Debug)]
enum Shape { Bx([f64; 6]), Cyl(usize, P, f64, f64, f64, f64), Prism(f64, f64, Vec<(f64, f64, f64)>), Turn(f64, Vec<(f64, f64)>), Ball(P, f64), Moved(usize, f64, P, Box<Shape>) }
type Op = (char, Shape);
fn nums(s: &str) -> Vec<f64> { s.split_whitespace().map(|v| v.parse().unwrap()).collect() }
fn op(s: &str) -> Op {
    let s = s.trim();
    let sign = s.chars().next().unwrap();
    let (kind, rest) = s[1..].split_once(' ').unwrap();
    if let Some((k, at)) = kind.split_once('@') {
        let (ax, n) = at.split_once(',').unwrap(); let n: Vec<f64> = n.split(',').map(|v| v.parse().unwrap()).collect();
        let (_, inner) = op(&format!("+{k} {rest}"));
        return (sign, Shape::Moved("xyz".find(ax).unwrap(), n[0], [n[1], n[2], n[3]], Box::new(inner)));
    }
    let shape = match kind {
        "box" => Shape::Bx(nums(rest).try_into().unwrap()),
        "cylx" | "cyly" | "cylz" => { let n = nums(rest); Shape::Cyl("xyz".find(&kind[3..]).unwrap(), [n[0], n[1], n[2]], n[3], n[4], n[5], n.get(6).copied().unwrap_or(0.0)) }
        "prism" => { let mut w = rest.split_whitespace(); let z0 = w.next().unwrap().parse().unwrap(); let z1 = w.next().unwrap().parse().unwrap();
            Shape::Prism(z0, z1, w.map(|v| { let n: Vec<f64> = v.split(',').map(|x| x.parse().unwrap()).collect(); (n[0], n[1], n.get(2).copied().unwrap_or(0.0)) }).collect()) }
        "ball" => { let n = nums(rest); Shape::Ball([n[0], n[1], n[2]], n[3]) }
        "turn" => { let mut w = rest.split_whitespace(); let a = w.next().unwrap().parse().unwrap();
            Shape::Turn(a, w.map(|v| { let (x, y) = v.split_once(',').unwrap(); (x.parse().unwrap(), y.parse().unwrap()) }).collect()) }
        k => panic!("{k}"),
    };
    (sign, shape)
}
fn body_of(s: &Shape) -> AtRestBody<f64> {
    let tol = Tol::witness(); let m = 1e-3;
    let unit = |a: usize| match a { 0 => Vec3::unit_x(), 1 => Vec3::unit_y(), _ => Vec3::unit_z() };
    let b = match s {
        Shape::Bx(b) => prism_at(vec![(Point2::new(b[0] * m, b[2] * m), 0.0), (Point2::new(b[1] * m, b[2] * m), 0.0), (Point2::new(b[1] * m, b[3] * m), 0.0), (Point2::new(b[0] * m, b[3] * m), 0.0)], b[4] * m, (b[5] - b[4]) * m, tol),
        Shape::Cyl(a, c, r, h0, h1, spin) => {
            let half = vec![(Point2::new(-r * m, 0.0), 1.0), (Point2::new(r * m, 0.0), 1.0)];
            let b = prism_at(half, h0 * m, (h1 - h0) * m, tol);
            let o = Point3::origin();
            let spin = Affine3::rotation_about_axis(o, Vec3::unit_z(), spin.to_radians());
            let turn = match a { 0 => Affine3::rotation_about_axis(o, Vec3::unit_y(), PI / 2.0), 1 => Affine3::rotation_about_axis(o, Vec3::unit_x(), -PI / 2.0), _ => Affine3::rotation_about_axis(o, Vec3::unit_z(), 0.0) };
            let mv = Affine3::translation(Vec3::new(c[0] * m, c[1] * m, c[2] * m)) * turn * spin;
            topo::transform_rigid(&b, &geom_core::test_support::rigid(&mv, tol)).unwrap()
        }
        Shape::Prism(z0, z1, v) => prism_at(v.iter().map(|&(x, y, b)| (Point2::new(x * m, y * m), b)).collect(), z0 * m, (z1 - z0) * m, tol),
        Shape::Moved(a, deg, p, s) => {
            let b = body_of(s);
            let mv = Affine3::rotation_about_axis(Point3::new(p[0] * m, p[1] * m, p[2] * m), unit(*a), deg.to_radians());
            topo::transform_rigid(&b, &geom_core::test_support::rigid(&mv, tol)).unwrap()
        }
        Shape::Ball(c, r) => {
            let b = revolved_about_y(vec![(Point2::new(0.0, -r * m), 1.0), (Point2::new(0.0, r * m), 0.0)], Revolution::Full, tol);
            topo::transform_rigid(&b, &geom_core::test_support::rigid(&Affine3::translation(Vec3::new(c[0] * m, c[1] * m, c[2] * m)), tol)).unwrap()
        }
        Shape::Turn(a, v) => revolved_about_y(v.iter().map(|&(x, y)| (Point2::new(x * m, y * m), 0.0)).collect(), if *a >= 360.0 { Revolution::Full } else { Revolution::Partial(a.to_radians()) }, tol),
    };
    finished("a shape", b, tol)
}
fn poly(v: &[(f64, f64, f64)], x: f64, y: f64) -> bool {
    // winding angle of the outline, each arc as 256 chords
    let mut w = 0.0; let mut pts = Vec::new();
    for i in 0..v.len() {
        let (a, b) = (v[i], v[(i + 1) % v.len()]);
        pts.push((a.0, a.1));
        if a.2 != 0.0 {
            let th = 4.0 * a.2.atan(); let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let k = (1.0 - a.2 * a.2) / (4.0 * a.2);
            let c = ((a.0 + b.0) / 2.0 - dy * k, (a.1 + b.1) / 2.0 + dx * k);
            let (r0x, r0y) = (a.0 - c.0, a.1 - c.1);
            for j in 1..256 { let (s, co) = (th * j as f64 / 256.0).sin_cos(); pts.push((c.0 + r0x * co - r0y * s, c.1 + r0x * s + r0y * co)); }
        }
    }
    for i in 0..pts.len() { let (a, b) = (pts[i], pts[(i + 1) % pts.len()]); let (ax, ay, bx, by) = (a.0 - x, a.1 - y, b.0 - x, b.1 - y); w += (ax * by - ay * bx).atan2(ax * bx + ay * by); }
    w.abs() > PI
}
fn within(s: &Shape, p: P) -> bool {
    match s {
        Shape::Bx(b) => (0..3).all(|i| b[2 * i] < p[i] && p[i] < b[2 * i + 1]),
        Shape::Cyl(a, c, r, h0, h1, _) => { let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]]; let (u, v) = ((a + 1) % 3, (a + 2) % 3); d[u].hypot(d[v]) < *r && *h0 < d[*a] && d[*a] < *h1 }
        Shape::Prism(z0, z1, v) => *z0 < p[2] && p[2] < *z1 && poly(v, p[0], p[1]),
        Shape::Ball(c, r) => norm(sub(p, *c)) < *r,
        Shape::Moved(a, deg, c, s) => {
            let d = sub(p, *c); let (u, v) = ((a + 1) % 3, (a + 2) % 3); let (sn, cs) = (-deg.to_radians()).sin_cos();
            let mut q = d; q[u] = cs * d[u] - sn * d[v]; q[v] = sn * d[u] + cs * d[v];
            within(s, [q[0] + c[0], q[1] + c[1], q[2] + c[2]])
        }
        Shape::Turn(a, v) => { let f: Vec<_> = v.iter().map(|&(x, y)| (x, y, 0.0)).collect(); let mut th = (-p[2]).atan2(p[0]).to_degrees(); if th < 0.0 { th += 360.0 } (*a >= 360.0 || th < *a) && poly(&f, p[0].hypot(p[2]), p[1]) }
    }
}
fn inside(ops: &[Op], p: P) -> bool { let mut i = false; for (s, sh) in ops { let w = within(sh, p); i = match s { '+' => i || w, '-' => i && !w, _ => i && w }; } i }
fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P, b: P) -> P { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn norm(a: P) -> f64 { dot(a, a).sqrt() }
type Tris = Vec<([P; 3], FaceKey)>;
fn tris(m: &mesh::Mesh) -> Tris { m.patches.iter().flat_map(|f| f.triangles.iter().map(|t| (t.map(|i| { let q = m.positions[i as usize]; [q.x * 1e3, q.y * 1e3, q.z * 1e3] }), f.face))).collect() }
fn winding(t: &Tris, p: P) -> f64 { let mut w = 0.0; for (q, _) in t { let (a, b, c) = (sub(q[0], p), sub(q[1], p), sub(q[2], p)); let (la, lb, lc) = (norm(a), norm(b), norm(c)); w += 2.0 * dot(a, cross(b, c)).atan2(la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb); } w / (4.0 * PI) }
/// A chart's nearest point to `p` and its normal there (unsigned), millimetres.
fn foot(s: &geom::Surface<f64>, p: P) -> Option<(P, P)> {
    let v = |x: Vec3<f64>| [x.x, x.y, x.z]; let o = |x: Point3<f64>| [x.x * 1e3, x.y * 1e3, x.z * 1e3];
    let add = |a: P, k: f64, b: P| [a[0] + k * b[0], a[1] + k * b[1], a[2] + k * b[2]];
    let (n, d) = match s {
        geom::Surface::Plane { frame } => { let n = v(frame.axis()); (n, dot(sub(p, o(frame.origin())), n)) }
        geom::Surface::Cylinder { frame, radius } => { let a = v(frame.axis()); let r = sub(p, o(frame.origin())); let r = add(r, -dot(r, a), a); let l = norm(r); (r.map(|c| c / l), l - radius.get() * 1e3) }
        geom::Surface::Cone(cone) => { let a = v(cone.axis()); let apex = o(cone.apex()); let r = sub(p, apex); let h = dot(r, a); let q = add(r, -h, a); let l = norm(q); let q = q.map(|c| c / l); let (sn, cs) = cone.slope().sin_cos(); let h_s = h.signum(); let n = add(q.map(|c| c * cs), -sn * h_s, a); (n, dot(r, n)) }
        geom::Surface::Sphere { frame, radius } => { let r = sub(p, o(frame.origin())); let l = norm(r); (r.map(|c| c / l), l - radius.get() * 1e3) }
        _ => return None,
    };
    Some((add(p, -d, n), n))
}
/// How many of `t` lie within 0.02 mm of `p` along `n`, by side.
fn along(t: &Tris, faces: &[FaceKey], p: P, n: P) -> (usize, usize) {
    let (mut same, mut rev) = (0, 0); let o = [0, 1, 2].map(|i| p[i] - 0.02 * n[i]);
    let mut hit: Vec<(FaceKey, bool)> = Vec::new();
    for (s, g) in t { if !faces.contains(g) { continue; }
        let (e1, e2) = (sub(s[1], s[0]), sub(s[2], s[0])); let m = cross(e1, e2); let c = dot(m, n) / norm(m); if !(c.abs() > 0.9) { continue; }
        let h = cross(n, e2); let d = dot(e1, h); let s0 = sub(o, s[0]); let u = dot(s0, h) / d; let q = cross(s0, e1); let v = dot(n, q) / d; let tt = dot(e2, q) / d;
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=0.04).contains(&tt) && !hit.contains(&(*g, c > 0.0)) { hit.push((*g, c > 0.0)); if c > 0.0 { same += 1 } else { rev += 1 } } }
    (same, rev)
}
struct Rng(u64);
impl Rng { fn f(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 } }
/// Area-weighted points of the boundary where another sheet lies within 0.02 mm, of `n`, and one.
fn sheets(t: &Tris, r: &mut Rng, n: usize) -> (usize, Option<P>) {
    let mut acc = 0.0; let cum: Vec<f64> = t.iter().map(|(q, _)| { acc += norm(cross(sub(q[1], q[0]), sub(q[2], q[0]))); acc }).collect();
    let mut hit = 0; let mut at = None;
    for _ in 0..n {
        let x = r.f() * acc; let k = cum.partition_point(|&c| c < x).min(t.len() - 1);
        let (q, f) = &t[k]; let nn = cross(sub(q[1], q[0]), sub(q[2], q[0])); let l = norm(nn); let nn = nn.map(|c| c / l);
        let (mut a, mut b) = (r.f(), r.f()); if a + b > 1.0 { a = 1.0 - a; b = 1.0 - b; }
        let p = [0, 1, 2].map(|i| q[0][i] + a * (q[1][i] - q[0][i]) + b * (q[2][i] - q[0][i]));
        let o = [0, 1, 2].map(|i| p[i] - 0.02 * nn[i]);
        let found = t.iter().any(|(s, g)| { if g == f { return false; }
            let (e1, e2) = (sub(s[1], s[0]), sub(s[2], s[0])); let h = cross(nn, e2); let d = dot(e1, h); if d.abs() < 1e-9 { return false; }
            // only a sheet that lies along this one
            let m = cross(e1, e2); if (dot(m, nn) / norm(m)).abs() < 0.95 { return false; }
            let s0 = sub(o, s[0]); let u = dot(s0, h) / d; let qq = cross(s0, e1); let v = dot(nn, qq) / d; let tt = dot(e2, qq) / d; u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=0.04).contains(&tt) });
        if found { hit += 1; at = Some(p.map(|c| (c * 100.0).round() / 100.0)); }
    }
    (hit, at)
}
fn volume(b: &AtRestBody<f64>) -> f64 { let tol = Tol::witness(); topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).map_or(f64::NAN, |m| m.enclosure.volume * 1e9) }
fn back(b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    let tol = Tol::witness();
    let text = step_export::step_string(b, &step_export::StepOptions::default(), tol).map_err(|e| format!("export {e:?}"))?;
    match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) { Ok(step_import::StepImport::Solid { body, .. }) => Ok(body), Ok(_) => Err("import: not a solid".into()), Err(e) => Err(format!("import {}", e.render())) }
}
fn short(e: &str) -> String { e.chars().take(std::env::var("LONG").map_or(260, |v| v.parse().unwrap())).collect::<String>().replace('\n', " ") }
fn nearest(t: &Tris, p: P) -> FaceKey {
    // the face whose triangle holds p, by the least of its corner areas' excess and its height
    let mut best = (f64::MAX, t[0].1);
    for (q, f) in t { let n = cross(sub(q[1], q[0]), sub(q[2], q[0])); let l = norm(n);
        let a: f64 = (0..3).map(|k| norm(cross(sub(q[(k + 1) % 3], p), sub(q[(k + 2) % 3], p)))).sum::<f64>() - l;
        let d = a / l.sqrt(); if d < best.0 { best = (d, *f) } }
    best.1
}
fn line(l: &str, step: bool, time: bool, uses: bool) {
    let tol = Tol::witness();
    let (l, hollow) = l.split_once('=').unwrap_or((l, ""));
    let mut parts = l.split(';').map(str::trim);
    let name = parts.next().unwrap(); let t: f64 = parts.next().unwrap().parse().unwrap();
    let at: Vec<P> = parts.next().unwrap().split_whitespace().map(|w| { let n: Vec<f64> = w.split(',').map(|v| v.parse().unwrap()).collect(); [n[0], n[1], n[2]] }).collect();
    let ops: Vec<Op> = parts.filter(|s| !s.is_empty()).map(op).collect();
    let hol: Vec<Op> = hollow.split(';').map(str::trim).filter(|s| !s.is_empty()).map(op).collect();
    let mut body: Option<AtRestBody<f64>> = None;
    for (s, sh) in &ops {
        let tool = body_of(sh);
        body = Some(match body { None => tool, Some(old) => {
            let made = match s { '+' => topo::union(&old, &tool, tol), '-' => topo::subtract(&old, &tool, tol), _ => topo::intersect(&old, &tool, tol) };
            match made { Ok(m) => match m.body() { Some(b) => finished("part", Body::clone(&b.body), tol), None => { println!("{name}: SKIP empty"); return } }, Err(e) => { println!("{name}: SKIP boolean {}", short(&e.to_string())); return } }
        } });
    }
    let mut body = body.unwrap();
    if step { body = match back(&body) { Ok(b) => b, Err(e) => { println!("{name}: SKIP step {}", short(&e)); return } }; }
    let fine = 2e-6;
    let m = match mesh::tessellate(&body, fine, tol) { Ok(m) => m, Err(e) => { println!("{name}: SKIP mesh {e:?}"); return } };
    let tr = tris(&m);
    let mut open: Vec<FaceKey> = at.iter().map(|&p| nearest(&tr, p)).collect(); open.dedup();
    let call = |b: &AtRestBody<f64>, open: &[FaceKey], t: f64| topo::shell_open(b, t * 1e-3, open, tol, geom_core::WorkAllowance::ONE);
    if time {
        let mut best = f64::MAX; let mut all = Vec::new();
        for _ in 0..60 { let s = std::time::Instant::now(); let r = call(&body, &open, t); let d = s.elapsed().as_secs_f64() * 1e3; std::hint::black_box(&r.is_ok()); best = best.min(d); all.push(d); }
        all.sort_by(f64::total_cmp); println!("{name}: min {best:.3} ms median {:.3} ms ok={}", all[30], call(&body, &open, t).is_ok()); return;
    }
    let charts: Vec<geom::Surface<f64>> = open.iter().map(|&f| body.face_surface(f).unwrap().clone()).collect();
    let made = match call(&body, &open, t) { Ok(m) => m, Err(e) => { println!("{name} t={t}: REFUSED {} | {}", short(&format!("{e:?}")).chars().take(40).collect::<String>(), short(&e.to_string())); return } };
    let cup = &made.body; let tier3 = topo::validate_geometric(cup, tol); let vol = volume(cup);
    print!("{name} t={t}: vol={vol:.4} cells={}/{}/{} shells={} {}", cup.faces().count(), cup.edges().count(), cup.vertices().count(), cup.shells().count(), if tier3.is_ok() { "tier3" } else { "TIER3-RED" });
    for r in &made.naming.rims { let mut k: Vec<String> = r.parts.iter().map(|p| format!("{:?}{:?}", p.of, p.place)).collect(); k.sort(); print!(" rim[{} x{}]", k.join(","), r.crossings.len()); } //HEAD
    match mesh::tessellate(cup, fine, tol) {
        Err(e) => print!(" NOMESH {}", short(&format!("{e:?}"))),
        Ok(m) => {
            let tr = tris(&m); let mut r = Rng(7);
            let mv: f64 = tr.iter().map(|(q, _)| dot(q[0], cross(q[1], q[2])) / 6.0).sum();
            print!(" meshvol={mv:.3} check={} ", mesh::validate::check_mesh(&m).is_ok());
            let (h, w) = sheets(&tr, &mut r, 1500); print!("sheets={h}/1500{} ", w.map_or(String::new(), |w| format!("@{w:?}")));
            { // the rim against the two texts, point by point
                let faces: Vec<FaceKey> = cup.faces().map(|(k, _)| k).collect();
                let optr = tris(&mesh::tessellate(&body, fine, tol).unwrap());
                let (mut n, mut bad, mut on, mut off, mut wit) = (0, 0, 0, 0, None);
                for (chart, &src) in charts.iter().zip(&open) {
                    let patch: Tris = optr.iter().filter(|(_, f)| *f == src).cloned().collect();
                    let mut acc = 0.0; let cum: Vec<f64> = patch.iter().map(|(q, _)| { acc += norm(cross(sub(q[1], q[0]), sub(q[2], q[0]))); acc }).collect();
                    for k in 0..1200 {
                        if hol.is_empty() { break; }
                        let x = r.f() * acc; let q = &patch[cum.partition_point(|&c| c < x).min(patch.len() - 1)].0;
                        let (a, b) = (r.f(), r.f()); let (a, b) = if a + b > 1.0 { (1.0 - a, 1.0 - b) } else { (a, b) };
                        let j = if k % 3 == 0 { 0.0 } else { 3.0 * t };
                        let p = [0, 1, 2].map(|i| q[0][i] + a * (q[1][i] - q[0][i]) + b * (q[2][i] - q[0][i]) + (r.f() * 2.0 - 1.0) * j);
                        let Some((p, nn)) = foot(chart, p) else { continue };
                        // which way is out, off the patch
                        let m = cross(sub(q[1], q[0]), sub(q[2], q[0])); let Some((_, n0)) = foot(chart, q[0]) else { continue }; let nn = if dot(m, n0) > 0.0 { nn } else { nn.map(|c| -c) };
                        let read = |p: P| -> Option<(bool, bool, bool)> { let (p, _) = foot(chart, p)?; let at = |k: f64| [0, 1, 2].map(|i| p[i] + k * nn[i]); let made = |k: f64| inside(&ops, at(k)) && !inside(&hol, at(k)); Some((made(-0.03), made(0.03), inside(&ops, at(-0.03)))) };
                        let Some(want) = read(p) else { continue };
                        let u = { let c = cross(nn, if nn[0].abs() < 0.8 { [1., 0., 0.] } else { [0., 1., 0.] }); let l = norm(c); c.map(|x| x / l) }; let v = cross(nn, u);
                        if [(1., 0.), (-1., 0.), (0., 1.), (0., -1.), (0.7, 0.7), (-0.7, 0.7), (0.7, -0.7), (-0.7, -0.7)].iter().any(|(a, b)| read([0, 1, 2].map(|i| p[i] + 0.06 * (a * u[i] + b * v[i]))) != Some(want)) { continue; }
                        let (low, up, _) = want;
                        let ends = (usize::from(low && !up), usize::from(up && !low));
                        n += 1; on += ends.0; off += ends.1;
                        if along(&tr, &faces, p, nn) != ends { bad += 1; wit = Some((p, ends, along(&tr, &faces, p, nn))); }
                    }
                }
                print!("rimpts: bad={bad}{} of {n} on={on} end={off} ", wit.map_or(String::new(), |w| format!("@{w:.2?}")));
            }
            let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]); for (q, _) in &tr { for p in q { for i in 0..3 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); } } }
            let (mut bad, mut odd, mut n) = (0, 0, 0); let mut wit = None;
            for k in 0..1500 {
                let p = if k % 2 == 0 { [0, 1, 2].map(|i| lo[i] - 0.5 + r.f() * (hi[i] - lo[i] + 1.0)) } else { let a = at[k % at.len()]; let _ = a; let (q, _) = &tr[(r.f() * tr.len() as f64) as usize]; [0, 1, 2].map(|i| q[0][i] + (r.f() - 0.5) * 2.0 * t) };
                let w = winding(&tr, p); n += 1;
                if (w - w.round()).abs() > 1e-3 || !(0.0..=1.0).contains(&w.round().abs()) { odd += 1; }
                if hol.is_empty() { continue; }
                let refin = |p: P| inside(&ops, p) && !inside(&hol, p);
                let want = refin(p); if (0..3).any(|i| [-0.02, 0.02].iter().any(|d| { let mut q = p; q[i] += d; refin(q) != want })) { continue; }
                if want != (w > 0.5) { bad += 1; wit = Some(p); }
            }
            print!("points: bad={bad}{} odd={odd} of {n}", wit.map_or(String::new(), |w| format!("@{w:.2?}")));
        }
    }
    match back(cup) { Ok(b) => print!(" step: dvol={:.1e}", volume(&b) - vol), Err(e) => print!(" STEP {}", short(&e)) }
    println!();
    if uses {
        let word = |r: Result<f64, String>| r.map_or_else(|e| format!("refused {}", short(&e)), |v| format!("{v:.4}"));
        let bool_ = |r: Result<topo::BooleanResult<f64>, _>| -> Result<f64, String> { let r: Result<topo::BooleanResult<f64>, topo::BooleanError> = r; r.map_err(|e| e.to_string()).map(|r| r.body().map_or(0.0, |b| volume(&b.body))) };
        // a cutter through the whole body at each opened point, and the halves' sum
        let a = at[0];
        for (what, b) in [("cut across x", [a[0], a[0] + 200., -200., 200., -200., 200.]), ("cut across y", [-200., 200., a[1] - 200., a[1] - 0.37, -200., 200.]), ("cut across z", [-200., 200., -200., 200., a[2], a[2] + 200.])] {
            let tool = body_of(&Shape::Bx(b));
            let (x, y) = (bool_(topo::subtract(cup, &tool, tol)), bool_(topo::intersect(cup, &tool, tol)));
            let sum = match (&x, &y) { (Ok(x), Ok(y)) => format!("{:+.2e}", x + y - vol), _ => "-".into() };
            println!("   {what}: {} and {} sum {sum}", word(x), word(y));
        }
        let far = Affine3::translation(Vec3::new(10.0, 3.0, -2.0)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.6, 0.0, 0.8), 0.7);
        let mv = topo::transform_rigid(cup, &geom_core::test_support::rigid(&far, tol)).map(|b| { let b = finished("moved", b, tol); (volume(&b), mesh::tessellate(&b, fine, tol).is_ok()) });
        println!("   moved: {}", short(&format!("{mv:?}")));
        let b = finished("moved", topo::transform_rigid(&body, &geom_core::test_support::rigid(&far, tol)).unwrap(), tol);
        { println!("   operand moved, then opened: {}", word(call(&b, &open, t).map(|m| volume(&m.body)).map_err(|e| e.to_string()))); }
        println!("   closed again at t/4: {}", word(topo::shell(cup, t * 0.25e-3, tol, geom_core::WorkAllowance::ONE).map(|m| volume(&m.body)).map_err(|e| e.to_string())));
        let faces: Vec<FaceKey> = made.naming.rims.iter().flat_map(|r| r.parts.iter().map(|p| p.face)).collect(); //HEAD
        for f in faces {
            println!("   opened again at a rim face, t/4: {}", word(call(cup, &[f], t * 0.25).map(|m| volume(&m.body)).map_err(|e| e.to_string())));
            let edges: Vec<_> = cup.edges().filter(|(_, e)| [e.he_plus, e.he_minus].iter().any(|&h| cup.face_of_half_edge(h) == Some(f))).map(|(k, _)| k).collect();
            let mut out = Vec::new();
            for e in edges { out.push(match sweep::blend::fillet_edges(cup, &[e], t * 0.2e-3, tol) { Ok(b) => { let b = finished("rounded", Body::clone(&b.body), tol); format!("{:+.4}", volume(&b) - vol) } Err(e) => short(&e.to_string()) }); }
            out.sort(); out.dedup(); println!("   one rim edge rounded at t/5: {out:?}");
        }
    }
}
fn main() {
    std::panic::set_hook(Box::new(|i| println!("  panic: {}", short(&i.to_string()))));
    let has = |w: &str| std::env::args().any(|a| a == w);
    let mut s = String::new(); std::io::Read::read_to_string(&mut std::io::stdin(), &mut s).unwrap();
    for l in s.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| line(l, has("step"), has("time"), has("use")))).is_err() { println!("{}: PANIC", l.split(';').next().unwrap()); }
    }
}
