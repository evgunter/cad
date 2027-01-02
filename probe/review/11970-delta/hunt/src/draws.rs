//! Drawn bodies split through their own vertices, against volumes by membership.
use crate::common::*;
use geom_core::{Point2, Point3, Vec3};
use sweep::test_support as st;
use topo::{AtRestBody, splitting::SplitPart};
use std::f64::consts::{PI, TAU};
use std::rc::Rc;
pub type In = Rc<dyn Fn([f64; 3]) -> bool>;
pub struct Drawn { pub what: String, pub body: AtRestBody<f64>, pub inside: In, pub lo: [f64; 3], pub hi: [f64; 3], pub tang: Vec<(Point3<f64>, Vec3<f64>)> }
/// (point, bulge) loop membership.
pub fn in_loop(l: &[((f64, f64), f64)], x: f64, y: f64) -> bool {
    let n = l.len(); let mut ins = false;
    let mut flips = false;
    for i in 0..n {
        let ((ax, ay), bu) = l[i]; let (bx, by) = l[(i + 1) % n].0;
        if (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * (bx - ax) { ins = !ins }
        if bu != 0.0 {
            // the segment between chord and arc
            let (dx, dy) = (bx - ax, by - ay); let c = (dx * dx + dy * dy).sqrt();
            let side = (dx * (y - ay) - dy * (x - ax)) / c; // left positive
            // bulge > 0: arc runs ccw, so it bows to the right of the chord
            let s = bu * c / 2.0; let r = (c * c / 4.0 + s * s) / (2.0 * s.abs());
            // centre: on the left at distance r - |s| for bu>0
            let nx = -dy / c; let ny = dx / c; let k = (r - s.abs()) * bu.signum();
            let (cx, cy) = ((ax + bx) / 2.0 + nx * k, (ay + by) / 2.0 + ny * k);
            let inc = (x - cx).powi(2) + (y - cy).powi(2) < r * r;
            if inc && side * bu.signum() < 0.0 { flips = !flips }
        }
    }
    ins != flips
}
pub fn profile(r: &mut Rng) -> Vec<((f64, f64), f64)> {
    let k = 3 + r.n(5);
    loop {
        let mut p: Vec<(f64, f64)> = (0..k).map(|i| { let t = (i as f64 + r.r(-0.3, 0.3)) * TAU / k as f64; let s = r.r(0.7, 3.0); ((2.0 * s * t.cos()).round() / 2.0, (2.0 * s * t.sin()).round() / 2.0) }).collect();
        p.dedup(); if p.len() < 3 || p[0] == p[p.len() - 1] { continue }
        let arcs = r.f() < 0.6;
        return p.into_iter().map(|q| (q, if arcs && r.f() < 0.4 { r.pick(&[-0.4, -0.2, 0.2, 0.4, 1.0, 0.3]) } else { 0.0 })).collect();
    }
}
fn at(l: &[((f64, f64), f64)]) -> Vec<(Point2<f64>, f64)> { l.iter().map(|&((x, y), b)| (Point2::new(x, y), b)).collect() }
fn bb(l: &[((f64, f64), f64)]) -> f64 { l.iter().map(|q| q.0.0.hypot(q.0.1)).fold(0.0, f64::max) * 1.8 }
fn prism(r: &mut Rng) -> Drawn {
    let l = profile(r); let (z0, h) = (r.pick(&[0.0, -1.0, -0.5]), r.pick(&[1.0, 2.0]));
    let mut tang = Vec::new();
    for i in 0..l.len() { let ((ax, ay), b) = l[i]; let (bx, by) = l[(i + 1) % l.len()].0; if b == 0.0 { continue }
        let (dx, dy, t) = (bx - ax, by - ay, 2.0 * b.atan());
        for z in [z0, z0 + h] { tang.push((Point3::new(ax, ay, z), Vec3::new(dx * t.cos() + dy * t.sin(), dy * t.cos() - dx * t.sin(), 0.0)));
            tang.push((Point3::new(bx, by, z), Vec3::new(dx * t.cos() - dy * t.sin(), dy * t.cos() + dx * t.sin(), 0.0))); } }
    let m = bb(&l); let what = format!("prism {l:?} z {z0} h {h}");
    let body = st::at_rest(&st::prism_at(at(&l), z0, h, tol()), tol());
    Drawn { what, body, inside: Rc::new(move |p| p[2] > z0 && p[2] < z0 + h && in_loop(&l, p[0], p[1])), lo: [-m, -m, z0], hi: [m, m, z0 + h], tang }
}
fn turned(r: &mut Rng) -> Drawn {
    // profile on the axis x = 0, a lattice chain
    let mut ys: Vec<f64> = (0..3 + r.n(3)).map(|_| r.n(9) as f64 / 2.0).collect(); ys.sort_by(f64::total_cmp); ys.dedup();
    if ys.len() < 2 { ys = vec![0.0, 2.0] }
    let mut l: Vec<((f64, f64), f64)> = Vec::new();
    let last = ys.len() - 1;
    let (tip0, tip1) = (r.f() < 0.5, r.f() < 0.6);
    let mut push = |x: f64, y: f64, b: f64| l.push(((x, y), b));
    push(0.0, ys[0], 0.0);
    for (i, &y) in ys.iter().enumerate() {
        if (i == 0 && tip0) || (i == last && tip1) { continue }
        let b = if r.f() < 0.0 { 0.3 } else { 0.0 };
        push(r.pick(&[0.5, 1.0, 1.5, 2.0, 3.0]), y, b);
    }
    push(0.0, ys[last], 0.0);
    let re = r.f() < 0.25 && l.len() > 3;
    if re { // a pit: the top end dips
        let k = l.len() - 1; let y = l[k].0.1; l[k].0.1 = (y - 0.5).max(ys[0] + 0.25);
    }
    let whole = r.f() < 0.55;
    let turn = if whole { TAU } else { r.pick(&[1.0, PI / 2.0, 2.5, PI, 4.0, 1.5 * PI, 5.5]) };
    let rev = if whole { sweep::Revolution::Full } else { sweep::Revolution::Partial(turn) };
    let what = format!("turned {:?} by {turn}", l.iter().map(|q| q.0).collect::<Vec<_>>());
    let body = st::at_rest(&st::revolved_about_y(at(&l), rev, tol()), tol());
    let mut tang = Vec::new();
    for (_, p) in points(&body) { if p.x.hypot(p.z) > 1e-9 { tang.push((p, Vec3::new(p.z, 0.0, -p.x))) } }
    let m = 3.2;
    Drawn { what, body, inside: Rc::new(move |p| {
        // turning about +y: x -> x cos - ..., z = -x sin
        let (rho, phi) = (p[0].hypot(p[2]), (-p[2]).atan2(p[0]).rem_euclid(TAU));
        phi < turn && in_loop(&l, rho, p[1]) }), lo: [-m, ys[0] - 0.6, -m], hi: [m, ys[last] + 0.1, m], tang }
}
fn loft(r: &mut Rng) -> Drawn {
    let h = r.pick(&[1.0, 2.0, 3.0]);
    let body = if r.f() < 0.5 { st::loft_prism_at(&[0.0, h / 2.0, h], tol()) } else { st::lofted_cylinder(h, tol()) };
    let body = st::at_rest(&body, tol());
    Drawn { what: format!("loft {h}"), body, inside: Rc::new(|_| false), lo: [0.0; 3], hi: [0.0; 3], tang: vec![] }
}
fn combined(r: &mut Rng) -> Drawn {
    // two prisms sharing a corner, an edge, or a face
    let (a, b) = (prism(r), prism(r));
    let op = r.n(3);
    let what = format!("{} op{op} {}", a.what, b.what);
    let res = match op { 0 => topo::union(&a.body, &b.body, tol()), 1 => topo::subtract(&a.body, &b.body, tol()), _ => topo::intersect(&a.body, &b.body, tol()) };
    let body = match res { Ok(topo::BooleanResult::Body(x)) => x.body, Ok(_) => panic!("NOBODY empty"), Err(_) => panic!("NOBODY refused") };
    let (i, j) = (a.inside, b.inside);
    let m = a.hi[0].max(b.hi[0]);
    Drawn { what, body, inside: Rc::new(move |p| match op { 0 => i(p) || j(p), 1 => i(p) && !j(p), _ => i(p) && j(p) }), lo: [-m, -m, -1.0], hi: [m, m, 2.0], tang: vec![] }
}
fn touching(r: &mut Rng) -> Drawn {
    // boxes and wedges on a lattice that touch at corners and edges
    let q = |r: &mut Rng| -> Vec<((f64, f64), f64)> { let (x, y) = (r.n(3) as f64 - 1.0, r.n(3) as f64 - 1.0); let (w, d) = (1.0 + r.n(2) as f64, 1.0 + r.n(2) as f64);
        let mut v = vec![((x, y), 0.0), ((x + w, y), 0.0), ((x + w, y + d), 0.0), ((x, y + d), 0.0)]; if r.f() < 0.3 { v.remove(r.n(4)); } v };
    let mut acc: Option<(AtRestBody<f64>, In, String)> = None;
    for _ in 0..2 + r.n(2) {
        let l = q(r); let (z0, h) = (r.n(3) as f64 - 1.0, 1.0 + r.n(2) as f64);
        let b = st::at_rest(&st::prism_at(at(&l), z0, h, tol()), tol());
        let w = format!("{:?}z{z0}h{h}", l.iter().map(|q| q.0).collect::<Vec<_>>());
        let i: In = Rc::new(move |p| p[2] > z0 && p[2] < z0 + h && in_loop(&l, p[0], p[1]));
        acc = Some(match acc { None => (b, i, w), Some((a, j, v)) => {
            let sub = r.f() < 0.4;
            let res = if sub { topo::subtract(&a, &b, tol()) } else { topo::union(&a, &b, tol()) };
            match res { Ok(topo::BooleanResult::Body(x)) => (x.body, Rc::new(move |p| if sub { j(p) && !i(p) } else { j(p) || i(p) }) as In, format!("{v} {} {w}", if sub { "-" } else { "+" })), _ => panic!("NOBODY") } } });
    }
    let (body, inside, what) = acc.unwrap();
    Drawn { what: format!("boxes {what}"), body, inside, lo: [-1.0; 3], hi: [3.0; 3], tang: vec![] }
}
pub fn draw(r: &mut Rng) -> Drawn {
    match r.n(12) { 0..=2 => prism(r), 3..=6 => turned(r), 7 => loft(r), 8..=9 => combined(r), _ => touching(r) }
}
fn halton(mut i: u64, b: u64) -> f64 { let (mut f, mut x) = (1.0, 0.0); while i > 0 { f /= b as f64; x += f * (i % b) as f64; i /= b } x }
pub fn points(b: &AtRestBody<f64>) -> Vec<(topo::VertexKey, Point3<f64>)> { b.vertices().map(|(k, v)| (k, *b.get_point(v.point).unwrap())).collect() }
fn dirs(r: &mut Rng, b: &AtRestBody<f64>, v: topo::VertexKey, tang: &[(Point3<f64>, Vec3<f64>)]) -> Vec3<f64> {
    // an edge's leaving direction, by its carrier's nearest samples; else a chord, else a lattice direction
    let p = points(b); let at = p.iter().find(|q| q.0 == v).unwrap().1;
    let near: Vec<_> = tang.iter().filter(|t| (t.0 - at).norm() < 1e-9).map(|t| t.1).collect();
    if !near.is_empty() && r.f() < 0.4 { return r.pick(&near) }
    if r.f() < 0.7 {
        let mut ds = Vec::new();
        for (_, e) in b.edges() { for he in [Some(e.he_plus), Some(e.he_minus)].into_iter().flatten() {
            if b.get_half_edge(he).map(|h| h.start) == Some(v) {
                let end = b.get_half_edge(b.mate(he).unwrap()).unwrap().start;
                let q = p.iter().find(|q| q.0 == end).unwrap().1; let d = q - at; if d.norm() > 1e-6 { ds.push(d) }
            } } }
        if !ds.is_empty() { return r.pick(&ds) }
    }
    if r.f() < 0.5 { let d = p[r.n(p.len())].1 - at; if d.norm() > 1e-6 { return d } }
    loop { let d = Vec3::new(r.n(5) as f64 - 2.0, r.n(5) as f64 - 2.0, r.n(5) as f64 - 2.0); if d.norm() > 0.0 { return d } }
}
pub fn normal(r: &mut Rng, b: &AtRestBody<f64>, v: topo::VertexKey, tang: &[(Point3<f64>, Vec3<f64>)]) -> Vec3<f64> {
    loop {
        let n = match r.n(4) { 0 => dirs(r, b, v, tang), 1 => { let t = r.f() * TAU; let z = r.r(-1.0, 1.0); let s = (1.0 - z * z).sqrt(); dirs(r, b, v, tang).cross(Vec3::new(s * t.cos(), s * t.sin(), z)) }, _ => dirs(r, b, v, tang).cross(dirs(r, b, v, tang)) };
        if n.norm() > 1e-3 { return n.normalize() }
    }
}
fn check(d: &Drawn, planes: &[(Point3<f64>, Vec3<f64>, bool)]) -> f64 {
    // volume of the body on the given sides
    if d.hi == [0.0; 3] { return f64::NAN }
    let n = 40000u64; let mut c = 0u64;
    for i in 1..=n { let u = [halton(i, 2), halton(i, 3), halton(i, 5)]; let p: Vec<f64> = (0..3).map(|k| d.lo[k] + u[k] * (d.hi[k] - d.lo[k])).collect();
        if planes.iter().all(|(o, m, up)| ((p[0] - o.x) * m.x + (p[1] - o.y) * m.y + (p[2] - o.z) * m.z > 0.0) == *up) && (d.inside)([p[0], p[1], p[2]]) { c += 1 } }
    c as f64 / n as f64 * (0..3).map(|k| d.hi[k] - d.lo[k]).product::<f64>()
}
pub fn run(from: u64, count: u64) {
    for seed in from..from + count {
        let mut r = Rng::new(seed);
        let d = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| draw(&mut r))) { Ok(d) => d, Err(_) => continue };
        let mut r = Rng::new(seed ^ 0x55AA55);
        let total = volume(&d.body);
        for j in 0..4 {
            let pts = points(&d.body); let (v, o) = pts[r.n(pts.len())];
            let n = normal(&mut r, &d.body, v, &d.tang);
            report(&format!("{seed}.{j}"), &d, &d.body, total, o, n, &[], &mut r, 1);
        }
    }
}
fn report(id: &str, d: &Drawn, b: &AtRestBody<f64>, total: f64, o: Point3<f64>, n: Vec3<f64>, before: &[(Point3<f64>, Vec3<f64>, bool)], r: &mut Rng, again: usize) {
    let out = split(b, o, n);
    let pose = format!("o ({}, {}, {}) n ({}, {}, {})", o.x, o.y, o.z, n.x, n.y, n.z);
    match out {
        Out::Err(e) => println!("{id} | err {e} | {} {pose}", d.what),
        Out::Panic(e) => println!("{id} | PANIC {e} | {} {pose}", d.what),
        Out::Ok(res) => {
            let (x, y) = (vol(&res.above), vol(&res.below));
            let with = |up| { let mut p = before.to_vec(); p.push((o, n, up)); p };
            let (wx, wy) = (check(d, &with(true)), check(d, &with(false)));
            let size: f64 = (0..3).map(|k| d.hi[k] - d.lo[k]).product();
            let slack = 0.012 * size.max(1.0);
            let bad = (x - wx).abs() > slack || (y - wy).abs() > slack || (x + y - total).abs() > 1e-6 * (1.0 + total);
            let names = { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); format!("{:?} {:?}", res.naming, res.coincidences).hash(&mut h); h.finish() };
            println!("{id} | ok {x:.6} {y:.6} {} {} names {names:x} | want {wx:.3} {wy:.3} | {} {pose}", if bad { "WRONG" } else { "right" }, valid(&res), d.what);
            if again > 0 { let mut k = Rng::new(r.u());
                for (up, part) in [(true, &res.above), (false, &res.below)] { if let SplitPart::Body(p) = part {
                    // a vertex and a plane named by position, so that both kernels take the same
                    let mut pts = points(p); pts.sort_by(|a, b| (a.1.x, a.1.y, a.1.z).partial_cmp(&(b.1.x, b.1.y, b.1.z)).unwrap());
                    let i = k.n(pts.len()); let (v, o2) = pts[i];
                    let t = Vec3::new(k.n(5) as f64 - 2.0, k.n(5) as f64 - 2.0, k.n(5) as f64 - 2.0);
                    let e = pts[k.n(pts.len())].1 - o2;
                    let mut n2 = if k.f() < 0.5 { t } else { t.cross(e) }; if n2.norm() < 1e-3 { n2 = n.cross(Vec3::new(0.3, 0.7, 0.2)) }
                    let _ = v;
                    report(&format!("{id}{}", if up { "a" } else { "b" }), d, p, vol(part), o2, n2.normalize(), &with(up), &mut k, again - 1);
                } } }
        }
    }
}
