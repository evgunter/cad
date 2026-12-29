//! Review of PR 12237's mesher part: bodies whose corners rest on straight edges, meshed with the new chord points and without.
#![allow(warnings)]
use core::f64::consts::{PI, TAU};
use core::sync::atomic::Ordering::Relaxed;
use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use std::collections::{BTreeMap, HashMap};
use sweep::test_support::{at_rest, brick, lofted_cylinder, prism_on, revolved_about_y, sketch_at};
use topo::{AtRestBody, BooleanResult, Isometry};
type B = AtRestBody<f64>;
fn tol() -> Tol { Tol::witness() }
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn n(&mut self, n: usize) -> usize { ((self.u() * n as f64) as usize).min(n - 1) }
    fn of<T: Copy>(&mut self, v: &[T]) -> T { v[self.n(v.len())] }
}
fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> B { at_rest(&brick::<f64>(x, y, z, tol()), tol()) }
fn prism(o: &[(f64, f64, f64)], z: (f64, f64)) -> B { let a: f64 = (0..o.len()).map(|i| { let (p, q) = (o[i], o[(i + 1) % o.len()]); p.0 * q.1 - q.0 * p.1 }).sum(); let mut o = o.to_vec(); if a < 0. { let n = o.len(); o = (0..n).map(|i| { let k = n - 1 - i; (o[k].0, o[k].1, -o[(k + n - 1) % n].2) }).collect() } at_rest(&prism_on(sketch_at(z.0), o.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect(), z.1 - z.0, tol()), tol()) }
fn iso(axis: (f64, f64, f64), t: f64, by: (f64, f64, f64)) -> Isometry<f64> { let a = UnitVec3::stated(Vec3::new(axis.0, axis.1, axis.2).normalize()).unwrap(); Isometry::Proper(RigidMotion::rotation(a, t).unwrap().translated(Vec3::new(by.0, by.1, by.2)).unwrap()) }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Op { Cut, Add }
/// A kite with its apex at `(x, y)`, opening toward `s`, some sides bulged.
fn kite(r: &mut R, x: f64, y: f64, s: f64, slope: f64) -> Vec<(f64, f64, f64)> { let a = r.r(0.2, 0.7); let (b, c) = (r.r(0.15, 0.6), r.r(0.15, 0.6)); let g = |r: &mut R| if r.u() < 0.4 { r.r(-0.12, 0.2) } else { 0. }; { let far = r.r(0.1, 0.6); vec![(x, y, g(r)), (x + s * a, y - s * b, g(r)), (x + s * (a + far), y, g(r)), (x + s * a, y + s * c, g(r))] } }
fn scene(r: &mut R) -> (String, B, Vec<(Op, B)>) {
    let e = tol().eps(); let hair = |r: &mut R| r.of(&[0., 0., 0., 0.3 * e, -0.3 * e, 0.8 * e, -0.8 * e]);
    match if r.u() < 0.75 { 6 } else { r.n(6) } {
        6 => ruling(r),
        0 | 1 => { // pockets whose corner lines lie in a block's walls, and boxes and pockets over parts of them
            let base = block((0., 4.), (0., 4.), (0., 3.)); let mut t = vec![]; let g = |r: &mut R| if r.u() < 0.4 { r.r(-0.1, 0.2) } else { 0. };
            let (y0, x0) = (r.r(1.2, 2.8), r.r(1.2, 2.8)); let one = r.u() < 0.5; let k = 1 + r.n(3); let mut z = r.r(0.2, 0.9); let o = |r: &mut R| -> Vec<(f64, f64, f64)> { if one { vec![(x0, 0., 0.), (4., y0, 0.), (x0, 4., 0.), (0., y0, 0.)] } else { vec![(0., y0, 0.), (1., y0 - 0.9, 0.), (1.8, y0, 0.), (0.9, y0 + 0.8, 0.)] } };
            let mut o = o(r); for v in &mut o { v.2 = g(r) } for i in 0..k { let z1 = if i + 1 == k { 4. } else { z + r.r(0.3, 0.8) }; t.push((Op::Cut, prism(&o, (z, z1)))); z = z1 - r.of(&[0., 0.2]) }
            for _ in 0..1 + r.n(2) { let (a, b) = { let a = r.r(0.3, 2.5); (a, a + r.r(0.1, 1.2)) }; let a = r.of(&[a, 1.75, 1.5]); let b = b.max(a + 0.1); t.push((Op::Cut, if r.u() < 0.6 { block((-1., 2.), (-1., y0), (a, b)) } else { block((-1., 0.7), (y0, 5.), (a, b)) })); }
            let i = r.n(t.len()); if r.u() < 0.3 { let l = t.len(); t.swap(i, l - 1) } ("pockets".into(), base, t) }
        2 | 3 | 4 => { // a wall with half a round or tapered bore in it, or half a post; corners on the edges where it meets the flat front
            let k = r.n(3); let (r0, r1) = if k == 0 { let q = r.r(0.4, 1.6); (q, q) } else { (r.r(0.4, 1.6), r.r(0.4, 1.6)) }; let convex = k < 2 && r.u() < 0.35; let name = ["cylinder", "cone", "spline"][k]; let (r0, r1) = if k == 2 { (1., 1.) } else { (r0, r1) };
            let round = if k == 2 { at_rest(&lofted_cylinder(6., tol()), tol()).moved_by(&iso((1., 0., 0.), -PI / 2., (0., -1., 0.)), tol()).unwrap() } else { at_rest(&revolved_about_y(vec![(Point2::new(0., -1.), 0.), (Point2::new(r0, -1.), 0.), (Point2::new(r1, 5.), 0.), (Point2::new(0., 5.), 0.)], sweep::Revolution::Full, tol()), tol()) };
            let base = block((-4., 4.), (0., 4.), (0., 3.)); let base = if convex { topo::intersect(&base, &round, tol()) } else { topo::subtract(&base, &round, tol()) }; let Ok(BooleanResult::Body(base)) = base else { return ("none".into(), block((0., 1.), (0., 1.), (0., 1.)), vec![]) }; let base = base.body;
            let rad = |y: f64| r0 + (r1 - r0) * (y + 1.) / 6.; let mut t = vec![]; let mut last = r.r(0.4, 3.6);
            for i in 0..1 + r.n(3) { let y = if i == 0 { last } else { match r.n(5) { 0 => last, 1 => { let h = r.of(&[3e-8, 1e-6, 1e-4, -1e-5]); last + h } 2 => r.of(&[2., 1., 3., 1.5]), _ => r.r(0.4, 3.6) } }; let y = if i == 0 && r.u() < 0.15 { r.of(&[2., 2. + 1e-10, 2. + 1e-7]) } else { y }; last = y; let side = r.of(&[1., 1., -1.]); let x = side * (rad(y) + hair(r)); let s = if convex { -side } else { side };
                let o = kite(r, x, y, s, 0.); let d = r.r(0.2, 1.); if convex || r.u() < 0.4 { t.push((Op::Add, prism(&o, (-d, 0.)))) } else { t.push((Op::Cut, prism(&o, (-1., d)))) } }
            (format!("{name}{}", if convex { " post" } else { " bore" }), base, t) }
        _ => { // a full bore, whose wall has a seam; a wedge's line runs down the seam from the top
            let k = r.n(2); let q = r.r(0.4, 1.4); let round = if k == 0 { at_rest(&revolved_about_y(vec![(Point2::new(0., -1.), 0.), (Point2::new(q, -1.), 0.), (Point2::new(q, 5.), 0.), (Point2::new(0., 5.), 0.)], sweep::Revolution::Full, tol()), tol()) } else { at_rest(&lofted_cylinder(6., tol()), tol()).moved_by(&iso((1., 0., 0.), -PI / 2., (0., -1., 0.)), tol()).unwrap() }; let q = if k == 0 { q } else { 1. };
            let base = topo::subtract(&block((-4., 4.), (0., 4.), (-3., 3.)), &round, tol()); let Ok(BooleanResult::Body(base)) = base else { return ("none".into(), block((0., 1.), (0., 1.), (0., 1.)), vec![]) }; let mut t = vec![];
            for _ in 0..1 + r.n(2) { let h = hair(r); let o = kite(r, q + h, 0., 1., 0.); let y = r.r(0.3, 3.5); let l = r.of(&[5., 5., 0.4]); // the prism's +z becomes -y
                t.push((Op::Cut, prism(&o, (0., l)).moved_by(&iso((1., 0., 0.), -PI / 2., (0., y, 0.)), tol()).unwrap())) }
            (format!("seam {k}"), base.body, t) }
    }
}
/// The motion that takes the axes to the right-handed frame `(u, v, u × v)` at `o`.
fn frame(u: Vec3<f64>, v: Vec3<f64>, o: Vec3<f64>) -> Isometry<f64> {
    let w = u.cross(v); let m = [[u.x, v.x, w.x], [u.y, v.y, w.y], [u.z, v.z, w.z]]; let c = ((m[0][0] + m[1][1] + m[2][2] - 1.) / 2.).clamp(-1., 1.); let a = (m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]); iso(a, c.acos(), (o.x, o.y, o.z))
}
/// Half a cylinder, cone or spline tube cut out of a block, the straight edge between its flat side and its round one lying in the block's wall, and boxes cut from outside over parts of that line, a side of each through it.
fn ruling(r: &mut R) -> (String, B, Vec<(Op, B)>) {
    let k = std::env::var("KIND").ok().and_then(|v| v.parse().ok()).unwrap_or(r.n(3)); let name = ["cylinder", "cone", "spline"][k]; let (r0, r1) = match k { 0 => { let q = r.r(0.4, 1.6); (q, q) } 1 => (r.r(0.4, 1.6), r.r(0.4, 1.6)), _ => (1., 1.) };
    let round = if k == 2 { at_rest(&lofted_cylinder(6., tol()), tol()).moved_by(&iso((1., 0., 0.), -PI / 2., (0., -1., 0.)), tol()).unwrap() } else { at_rest(&revolved_about_y(vec![(Point2::new(0., -1.), 0.), (Point2::new(r0, -1.), 0.), (Point2::new(r1, 5.), 0.), (Point2::new(0., 5.), 0.)], sweep::Revolution::Full, tol()), tol()) };
    let Ok(BooleanResult::Body(tool)) = topo::intersect(&round, &block((-9., 9.), (-9., 9.), (0., 9.)), tol()) else { return ("none".into(), block((0., 1.), (0., 1.), (0., 1.)), vec![]) };
    let d = Vec3::new(r1 - r0, 6., 0.).normalize(); let n = Vec3::new(d.y, -d.x, 0.); let lean = r.r(0.3, 1.2); let w = (n * lean.sin() - Vec3::new(0., 0., 1.) * lean.cos()).normalize(); let mid = Vec3::new((r0 + r1) / 2., 2., 0.); let at = frame(w, d, mid);
    let e = tol().eps(); let hair = r.of(&[0., 0., 0.5 * e, -0.8 * e]); let ends = r.of(&[(-1.5, 4.), (-4., 1.5), (-1.5, 1.5), (-4., 4.)]); let base = block((-5., 0.), ends, (-5., 5.)).moved_by(&at, tol()).unwrap();
    let mut t = vec![(Op::Cut, tool.body)]; let mut a = r.r(-1.3, 0.3); for _ in 0..1 + r.n(3) { let b = a + r.of(&[0.2, 0.5, 1.1]); let big = k > 0 || r.u() < 0.2; let wide = if big { 4. } else { 1. }; let z = if r.u() < 0.5 { (hair, wide) } else { (-wide, hair) }; let deep = if big { 4. } else { r.r(0.2, 0.9) }; let a_ = match r.n(5) { 0 => 0., 1 => ends.0 + r.of(&[1e2 * e, 1e3 * e, 1e-4]), _ => a }; t.push((Op::Cut, block((-deep, 1.), (a_, b.max(a_ + 0.1)), z).moved_by(&at, tol()).unwrap())); a = r.of(&[a, b, b + 0.1, a + 3e-8, a + 1e-5]); }
    (format!("{name} ruling"), base, t)
}
fn bits(p: Point3<f64>) -> [u64; 3] { [p.x + 0., p.y + 0., p.z + 0.].map(f64::to_bits) }
fn dump(m: &mesh::Mesh) -> Vec<u64> { let mut v: Vec<u64> = m.positions.iter().flat_map(|p| [p.x, p.y, p.z].map(f64::to_bits)).collect(); for p in &m.patches { v.push(u64::MAX); for t in &p.triangles { v.extend(t.iter().map(|&i| i as u64)) } } v }
/// Directed edges by place that no opposite one answers.
fn open(m: &mesh::Mesh) -> usize { let mut h = HashMap::<_, i64>::new(); for p in &m.patches { for t in &p.triangles { let q = t.map(|i| bits(m.positions[i as usize])); for i in 0..3 { let (a, b) = (q[i], q[(i + 1) % 3]); if a < b { *h.entry((a, b)).or_default() += 1 } else { *h.entry((b, a)).or_default() -= 1 } } } } h.values().filter(|&&n| n != 0).count() }
fn word<E: core::fmt::Debug>(e: &E) -> String { format!("{e:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string() }
/// Two boxes over a pocket's corner line from its two sides, their ends `g` apart: which of mesh and STL go, with the new points and without.
fn ladder() {
    std::panic::set_hook(Box::new(|_| {}));
    for far in [0., 30., 1000.] { for g in [2e-8, 5e-8, 1e-7, 2e-7, 5e-7, 1e-6, 1e-5, 1e-4, 1e-3] { for tilt in [false, true] { let mut row = vec![];
        for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let at = if tilt { iso((1., 2., -0.5), 1.1, (far, 0.4, 7.)) } else { iso((0., 0., 1.), 0., (far, 0., 0.)) };
            let t = [prism(&[(2., 0., 0.), (3., 1., 0.), (2., 2., 0.), (1., 1., 0.)], (0.5, 4.)), block((2., 5.), (-1., 0.6), (1., 2.)), block((-1., 2.), (-1., 0.6), (1. + g, 2. + g))];
            let made = std::panic::catch_unwind(|| { let mut b = block((0., 4.), (0., 4.), (0., 3.)).moved_by(&at, tol()).unwrap(); for i in order { match topo::subtract(&b, &t[i].moved_by(&at, tol()).unwrap(), tol()) { Ok(BooleanResult::Body(x)) => b = x.body, _ => return None } } Some(b) }); let Ok(Some(b)) = made else { row.push("no body".into()); continue };
            let n = topo::FinishedBody::records(&b).vertex_edge().count(); let one = |off: bool| -> String { mesh::RESTS_OFF.store(off, Relaxed); match std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| mesh::tessellate(&b, 0.05, tol()))) { Err(_) => "panic".into(), Ok(Err(_)) => "no mesh".into(), Ok(Ok(m)) => match mesh::read_bounds(&m) { Err(_) => "unbounded".into(), Ok(q) => match stl::write_binary(&q, &Default::default(), &mut Vec::new()) { Ok(()) => "STL".into(), Err(_) => "no STL".into() } } } };
            row.push(format!("{n}: {} -> {}", one(true), one(false))); }
        row.sort(); let mut c: Vec<(String, usize)> = vec![]; for x in row { match c.last_mut() { Some(l) if l.0 == x => l.1 += 1, _ => c.push((x, 1)) } } println!("far {far} gap {g:e} tilt {tilt}: {}", c.iter().map(|(x, n)| format!("{n} x [{x}]")).collect::<Vec<_>>().join("  ")); } } }
}
fn main() { if std::env::args().nth(1).as_deref() == Some("ladder") { return ladder() }

    let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d); let (from, count) = (get("FROM", 0), get("COUNT", 20)); let far = std::env::var("FAR").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.);
    let mut t = BTreeMap::<String, usize>::new(); std::panic::set_hook(Box::new(|_| {})); let t0 = std::time::Instant::now();
    for id in from..from + count {
        macro_rules! add { ($($s:tt)*) => { *t.entry(format!($($s)*)).or_default() += 1 } }
        let mut r = R(id as u64 * 32452843 + 12237); let made = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| { let (kind, base, tools) = scene(&mut r); let at = match r.n(4) { 0 | 1 => iso((0., 0., 1.), 0., (far, 0., 0.)), 2 => iso((0., 0., 1.), r.r(0., TAU), (r.r(-3., 3.) + far, 0.2, 0.3)), _ => iso((r.r(-1., 1.), r.r(-1., 1.), r.r(0.1, 1.)), r.r(0., 3.), (r.r(-3., 3.), 1., 2. - far)) };
            let mut body = base.moved_by(&at, tol()).unwrap(); let mut why = None;
            for (op, b) in &tools { let b = b.moved_by(&at, tol()).unwrap(); match if *op == Op::Cut { topo::subtract(&body, &b, tol()) } else { topo::union(&body, &b, tol()) } { Ok(BooleanResult::Body(b)) => body = b.body, Ok(_) => why = Some("no body".to_string()), Err(e) => why = Some(format!("{e:?}").chars().take(170).collect::<String>()) } }
            (kind, body, why) })); let Ok((kind, body, why)) = made else { add!("fixture panics"); continue };
        if let Some(w) = &why { add!("[{kind}] a step refuses"); if std::env::var("SAY").is_ok() { println!("WHY {id} {kind} {w}") } } else if std::env::var("SAY").is_ok() { let c = topo::FinishedBody::records(&body); println!("BODY {id} {kind} records {}", format!("{c:?}").chars().take(300).collect::<String>()) }
        let recs: Vec<_> = topo::FinishedBody::records(&body).vertex_edge().collect(); let line = recs.iter().filter(|(_, e)| body.get_edge(*e).and_then(|e| body.get_curve_geom(e.curve)).and_then(|c| c.certified()).is_some_and(|c| matches!(c.carrier(), geom::Curve3::Line(_)))).count();
        if recs.is_empty() { add!("[{kind}] no corner on an edge") } else { add!("[{kind}] corners on edges: {}", if line > 0 { "straight" } else { "curved only" }) }
        let one = std::env::var("DELTA").ok().and_then(|v| v.parse::<f64>().ok()); for d in match one { Some(d) => vec![d], None => vec![0.5, 0.05, 0.004, r.r(0.001, 0.1)] } { let what = format!("id {id} {kind} δ {d:.4} records {} straight {line}", recs.len());
            let go = |off: bool| { mesh::RESTS_OFF.store(off, Relaxed); std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| mesh::tessellate(&body, d, tol()))) };
            let (new, old) = (go(false), go(true)); let w = |x: &std::thread::Result<Result<mesh::Mesh, mesh::TessellateError>>| match x { Err(_) => "PANICS".to_string(), Ok(Ok(_)) => "meshes".into(), Ok(Err(e)) => word(e) }; let (wn, wo) = (w(&new), w(&old));
            add!("{} main {wo:22} here {wn}", if line > 0 { "resting " } else { "no point" }); if wo == "meshes" && wn != "meshes" { println!("LOST {what} {:?}", new.as_ref().map(|x| x.as_ref().err().map(|e| e.to_string())).ok()) }
            if wn == "PANICS" { println!("PANIC {what} main {wo}") }
            let Ok(Ok(m)) = new else { continue }; let old = old.ok().and_then(Result::ok);
            if line == 0 { if old.as_ref().map(dump) != Some(dump(&m)) { println!("DIFFERS {what}") } continue }
            if let Some(o) = &old { add!("  resting, mesh {}", if dump(o) == dump(&m) { "the same" } else { "changed" }) }
            if let Err(e) = mesh::validate::check_mesh(&m) { println!("OPEN {what} {e:?}"); add!("** check_mesh") }
            let bad = |m: &mesh::Mesh| mesh::validate::check_winding(m).err(); if let Some(e) = bad(&m) { let b = old.as_ref().map(|o| bad(o).is_some()); println!("WINDING {what} main {b:?} {e:?}"); add!("** winding, main {b:?}") }
            let n = open(&m); if n > 0 { let b = old.as_ref().map(open); println!("OPEN BY PLACE {what} {n} main {b:?}"); add!("** open by place, main {}", b.is_some_and(|b| b > 0)) }
            if let Ok(p) = topo::mass_properties(&body, tol(), topo::test_support::pinned_resolution(tol())) { use geom_core::test_support::RawEnds as _; let p = p.enclosure; let v = f64::midpoint(p.volume.lo(), p.volume.hi()); if let Err(e) = mesh::validate::check_volume(&m, v, p.surface_area.hi() + 1e-6, d) { println!("VOLUME {what} {e:?}"); add!("** volume") } } else { add!("  no mass properties") }
            if std::env::var("SHORT").is_ok() { for (n, m) in [("here", Some(&m)), ("main", old.as_ref())] { let Some(m) = m else { continue }; let mut w = vec![]; for (pi, p) in m.patches.iter().enumerate() { for t in &p.triangles { let q = t.map(|i| m.positions[i as usize]); let e = [(q[0] - q[1]).norm(), (q[1] - q[2]).norm(), (q[2] - q[0]).norm()]; let l = e.iter().cloned().fold(0., f64::max); let h = (q[1] - q[0]).cross(q[2] - q[0]).norm() / l; w.push((h, e, pi, t.clone(), q)) } } w.sort_by(|a, b| a.0.total_cmp(&b.0)); for x in w.iter().take(3) { println!("  {n}: height {:.2e} sides {:.2e} {:.2e} {:.2e} patch {} {:?} {:?}", x.0, x.1[0], x.1[1], x.1[2], x.2, x.3, x.4) } } }
            let stl = |m: &mesh::Mesh| -> String { match mesh::read_bounds(m) { Err(e) => format!("bounds {}", word(&e)), Ok(b) => { let mut v = vec![]; match stl::write_binary(&b, &stl::BinaryOptions::default(), &mut v) { Ok(()) => "written".into(), Err(e) => word(&e) } } } };
            let (a, b) = (stl(&m), old.as_ref().map(stl).unwrap_or("-".into())); add!("  STL main {b} here {a}"); if b == "written" && a != b { println!("STL LOST {what} {a}") } else if a != "written" { println!("STL {what} {a} main {b}") }
            let mut memo = mesh::PatchMemo::new(); mesh::RESTS_OFF.store(false, Relaxed); for k in 0..2 { match mesh::tessellate_with(&body, d, tol(), &mut memo) { Ok(x) => if dump(&x.mesh) != dump(&m) { println!("MEMO {what} pass {k}"); add!("** memo") }, Err(e) => println!("MEMO REFUSES {what} {e}") } }
            if old.is_some() { let mut memo = mesh::PatchMemo::new(); mesh::RESTS_OFF.store(true, Relaxed); let _ = mesh::tessellate_with(&body, d, tol(), &mut memo); mesh::RESTS_OFF.store(false, Relaxed); if let Ok(x) = mesh::tessellate_with(&body, d, tol(), &mut memo) { if dump(&x.mesh) != dump(&m) { println!("MEMO over an old picture {what}"); add!("** memo, old picture") } } }
        }
        if line > 0 { if let Err(e) = step_export::step_string(&body, &Default::default(), tol()) { add!("STEP {}", word(&e)) } else { add!("STEP written") } }
    }
    println!("{count} scenes in {:?}", t0.elapsed()); for (k, v) in t { println!("{v:6} {k}") }
}
