//! Review probes, PR 11084. argv[1] picks one.
use std::f64::consts::PI;
use geom_core::{Interval, Point2, Point3, Tol, Vec3, test_support::RawEnds as _};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::blend::{BlendError, Blended, UnbuiltEnd, chamfer_edges, fillet_edges};
use sweep::test_support::{at_rest, extruded, sketch_from_axes, assert_naming_totality};
use topo::{AtRestBody, EdgeKey, validate_geometric};
type P = (f64, f64);
type B = AtRestBody<f64>;
fn iv(x: f64) -> Interval { Interval::from_bounds(x, x) }
fn tol() -> Tol { Tol::witness() }

/// Region algebra over carriers; `m` = moved by the blend.
#[derive(Clone)]
enum R { H { n: P, d: f64, m: bool }, D { c: P, r: f64, m: bool }, X { c: P, r: f64, m: bool }, And(Vec<R>), Or(Vec<R>) }
type Iv = Vec<P>;
const BIG: f64 = 1e3;
fn and(a: &Iv, b: &Iv) -> Iv { let mut o = vec![]; for x in a { for y in b { let l = x.0.max(y.0); let h = x.1.min(y.1); if l < h { o.push((l, h)) } } } o }
fn or(a: &Iv, b: &Iv) -> Iv { let mut v: Iv = a.iter().chain(b).copied().collect(); v.sort_by(|p, q| p.0.total_cmp(&q.0)); let mut o: Iv = vec![]; for x in v { match o.last_mut() { Some(l) if x.0 <= l.1 => l.1 = l.1.max(x.1), _ => o.push(x) } } o }
impl R {
    /// The x-intervals at height y, the moved carriers pulled into the material by g.
    fn at(&self, y: f64, g: f64) -> Iv {
        let k = |m: &bool| if *m { g } else { 0.0 };
        match self {
            // n·p <= d
            R::H { n, d, m } => { let e = d - k(m) - n.1 * y; if n.0.abs() < 1e-15 { if e >= 0.0 { vec![(-BIG, BIG)] } else { vec![] } } else if n.0 > 0.0 { vec![(-BIG, e / n.0)] } else { vec![(e / n.0, BIG)] } }
            R::D { c, r, m } => { let r = r - k(m); let s = r * r - (y - c.1).powi(2); if r > 0.0 && s > 0.0 { vec![(c.0 - s.sqrt(), c.0 + s.sqrt())] } else { vec![] } }
            R::X { c, r, m } => { let r = r + k(m); let s = r * r - (y - c.1).powi(2); if s > 0.0 { vec![(-BIG, c.0 - s.sqrt()), (c.0 + s.sqrt(), BIG)] } else { vec![(-BIG, BIG)] } }
            R::And(v) => v.iter().fold(vec![(-BIG, BIG)], |a, r| and(&a, &r.at(y, g))),
            R::Or(v) => v.iter().fold(vec![], |a, r| or(&a, &r.at(y, g))),
        }
    }
    fn leaves(&self, g: f64, l: &mut Vec<(P, f64, bool)>) { match self {
        R::H { n, d, m } => l.push((*n, d - if *m { g } else { 0.0 }, true)),
        R::D { c, r, m } => l.push((*c, r - if *m { g } else { 0.0 }, false)),
        R::X { c, r, m } => l.push((*c, r + if *m { g } else { 0.0 }, false)),
        R::And(v) | R::Or(v) => v.iter().for_each(|r| r.leaves(g, l)) } }
    fn area(&self, g: f64) -> f64 {
        let mut l = vec![]; self.leaves(g, &mut l);
        let mut ys = vec![];
        for (i, a) in l.iter().enumerate() {
            if !a.2 { ys.push(a.0.1 - a.1); ys.push(a.0.1 + a.1); }
            for b in &l[..i] { match (a.2, b.2) {
                (true, true) => { let k = a.0.0 * b.0.1 - a.0.1 * b.0.0; if k.abs() > 1e-14 { ys.push((a.0.0 * b.1 - b.0.0 * a.1) / k) } }
                (true, false) | (false, true) => { let (h, c) = if a.2 { (a, b) } else { (b, a) }; let e = h.1 - h.0.0 * c.0.0 - h.0.1 * c.0.1; let s = c.1 * c.1 - e * e; if s > 0.0 { for q in [1.0, -1.0] { ys.push(c.0.1 + h.0.1 * e + q * h.0.0 * s.sqrt()) } } }
                (false, false) => { let v = (b.0.0 - a.0.0, b.0.1 - a.0.1); let d = v.0.hypot(v.1); if d > 0.0 { let t = (a.1 * a.1 - b.1 * b.1 + d * d) / (2.0 * d); let s = a.1 * a.1 - t * t; if s > 0.0 { for q in [1.0, -1.0] { ys.push(a.0.1 + v.1 / d * t + q * v.0 / d * s.sqrt()) } } } }
            } } }
        ys.retain(|y| y.abs() < 50.0); ys.sort_by(f64::total_cmp); ys.dedup_by(|a, b| (*a - *b).abs() < 1e-13);
        ys.windows(2).map(|w| tanh_sinh(w[0], w[1], |y| self.at(y, g).iter().map(|i| i.1 - i.0).sum())).sum()
    }
}
fn tanh_sinh(a: f64, b: f64, f: impl Fn(f64) -> f64) -> f64 {
    let (h, n) = (0.11, 32); let mut s = 0.0;
    for k in -n..=n { let t = f64::from(k) * h; let u = PI / 2.0 * t.sinh(); let q = 1.0 / (u.exp() * u.cosh()); // 1 - tanh u
        let w = PI / 2.0 * t.cosh() / u.cosh().powi(2);
        let x = if u > 0.0 { b - (b - a) / 2.0 * q } else { a + (b - a) / 2.0 * (2.0 - q) };
        if x > a && x < b && w > 1e-300 { s += w * f(x) } }
    s * h * (b - a) / 2.0
}
/// Volume the blend moves: the oracle.
fn moved(r: &R, fillet: bool, s: f64) -> f64 {
    let a0 = r.area(0.0);
    // substitute by depth: fillet offset at depth t is s - sqrt(s²-(s-t)²)
    if fillet { tanh_sinh(0.0, PI / 2.0, |th| (a0 - r.area(s * (1.0 - th.sin()))).abs() * s * th.sin()) }
    else { tanh_sinh(0.0, s, |t| (a0 - r.area(s - t)).abs()) }
}

struct Shape { name: String, o: Vec<(f64, f64, f64)>, r: R, pick: Vec<P>, vertex: P, max: f64 }
fn bulge(deg: f64) -> f64 { (deg.to_radians() / 4.0).tan() }
fn rot(p: P, a: f64) -> P { (p.0 * a.cos() - p.1 * a.sin(), p.0 * a.sin() + p.1 * a.cos()) }
impl R { fn turn(&self, a: f64) -> R { match self { R::H { n, d, m } => R::H { n: rot(*n, a), d: *d, m: *m }, R::D { c, r, m } => R::D { c: rot(*c, a), r: *r, m: *m }, R::X { c, r, m } => R::X { c: rot(*c, a), r: *r, m: *m }, R::And(v) => R::And(v.iter().map(|r| r.turn(a)).collect()), R::Or(v) => R::Or(v.iter().map(|r| r.turn(a)).collect()) } } }
impl Shape { fn turn(mut self, a: f64) -> Self { for v in &mut self.o { let p = rot((v.0, v.1), a); v.0 = p.0; v.1 = p.1 } self.r = self.r.turn(a); for p in &mut self.pick { *p = rot(*p, a) } self.vertex = rot(self.vertex, a); self } }
/// A disc's segment: the arc turns `deg`, radius 1, chord requested too.
fn segment(deg: f64) -> Shape {
    let h = (deg / 2.0).to_radians(); let (s, c) = (h.sin(), h.cos());
    // chord at y=c, the material above it
    Shape { name: format!("segment{deg}"), o: vec![(-s, c, 0.0), (s, c, bulge(deg))], r: R::And(vec![R::H { n: (0.0, -1.0), d: -c, m: true }, R::D { c: (0.0, 0.0), r: 1.0, m: true }]), pick: vec![(-s, c), (s, c)], vertex: (s, c), max: (1.0 - c) / 2.0 }
}
/// Two arcs that bulge out (both discs), or the second biting in.
fn lens(r1: f64, r2: f64, d: f64, bite: bool) -> Shape {
    let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d); let h = (r1 * r1 - a * a).sqrt();
    // disc 1 at 0, disc 2 at (d,0); corners (a, ±h). lens boundary: right arc is disc 1's, left arc disc 2's.
    let t1 = 2.0 * h.atan2(a); let t2 = 2.0 * h.atan2(d - a);
    if !bite { Shape { name: format!("lens{r1}/{r2}/{d}"), o: vec![(a, -h, (t1 / 4.0).tan()), (a, h, (t2 / 4.0).tan())], r: R::And(vec![R::D { c: (0.0, 0.0), r: r1, m: true }, R::D { c: (d, 0.0), r: r2, m: true }]), pick: vec![(a, h), (a, -h)], vertex: (a, h), max: (r1 + r2 - d) / 2.0 } }
    else { Shape { name: format!("crescent{r1}/{r2}/{d}"), o: vec![(a, h, ((2.0 * PI - t1) / 4.0).tan()), (a, -h, -(t2 / 4.0).tan())], r: R::And(vec![R::D { c: (0.0, 0.0), r: r1, m: true }, R::X { c: (d, 0.0), r: r2, m: true }]), pick: vec![(a, h), (a, -h)], vertex: (a, h), max: (d + r1 - r2) / 2.0 } }
}
/// A block's top side with a disc over it (inward corners) or bitten (outward), the disc's centre `c` over the side.
fn block(r: f64, c: f64, bite: bool) -> Shape {
    let w = (r * r - c * c).sqrt(); let up = 2.0 * w.atan2(-c); // the turn of the part over y=0
    let h = |n: P, d: f64, m: bool| R::H { n, d, m };
    let top = h((0.0, 1.0), 0.0, true);
    let core = if bite { R::And(vec![top, R::X { c: (0.0, c), r, m: true }]) } else { R::Or(vec![top, R::D { c: (0.0, c), r, m: true }]) };
    let q = if bite { -((2.0 * PI - up) / 4.0).tan() } else { (up / 4.0).tan() };
    Shape { name: format!("{}{r}/{c}", if bite { "bite" } else { "bump" }), o: vec![(-2.0, -2.5, 0.0), (2.0, -2.5, 0.0), (2.0, 0.0, 0.0), (w, 0.0, q), (-w, 0.0, 0.0), (-2.0, 0.0, 0.0)],
        r: R::And(vec![core, h((1.0, 0.0), 2.0, false), h((-1.0, 0.0), 2.0, false), h((0.0, -1.0), 2.5, false)]), pick: vec![(-2.0, 0.0), (-w, 0.0), (w, 0.0), (2.0, 0.0)], vertex: (w, 0.0), max: 0.6 }
}
/// Two discs in a row over a block: an inward corner of two arcs.
fn twin(r1: f64, r2: f64, d: f64) -> Shape {
    let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d); let h = (r1 * r1 - a * a).sqrt();
    let t1 = 2.0 * PI - 2.0 * h.atan2(a); let t2 = 2.0 * PI - 2.0 * h.atan2(d - a);
    Shape { name: format!("twin{r1}/{r2}/{d}"), o: vec![(a, h, (t1 / 4.0).tan()), (a, -h, (t2 / 4.0).tan())], r: R::Or(vec![R::D { c: (0.0, 0.0), r: r1, m: true }, R::D { c: (d, 0.0), r: r2, m: true }]), pick: vec![(a, h), (a, -h)], vertex: (a, h), max: 0.6 * r1.min(r2) }
}
fn pie(deg: f64) -> Shape {
    let a = deg.to_radians(); let e = (a.cos(), a.sin());
    let l1 = R::H { n: (0.0, -1.0), d: 0.0, m: true }; let l2 = R::H { n: (-a.sin(), a.cos()), d: 0.0, m: true };
    let w = if deg < 180.0 { R::And(vec![l1, l2]) } else { R::Or(vec![l1, l2]) };
    let s = (a / 2.0).sin();
    Shape { name: format!("pie{deg}"), o: vec![(0.0, 0.0, 0.0), (1.0, 0.0, bulge(deg)), (e.0, e.1, 0.0)], r: R::And(vec![w, R::D { c: (0.0, 0.0), r: 1.0, m: true }]), pick: vec![(0.0, 0.0), (1.0, 0.0), e], vertex: (1.0, 0.0), max: if deg < 180.0 { s / (1.0 + s) } else { 0.45 } }
}
fn plane(tilt: bool) -> SketchPlane<f64> {
    if tilt { sketch_from_axes(Point3::new(0.37, -1.21, 0.83), Vec3::new(0.6, 0.5, 0.33), Vec3::new(-0.2, 0.7, 0.41), tol()) } else { SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.0)) }
}
fn build(o: &[(f64, f64, f64)], h: f64) -> B { at_rest(&extruded(plane(false), vec![bulge_loop(o.iter().map(|v| (Point2::new(v.0, v.1), v.2)).collect())], h, tol()), tol()) }
fn boxat(c: P, a: f64, z: P) -> B { let v = [(-a, -a), (a, -a), (a, a), (-a, a)]; at_rest(&extruded(SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0)), vec![bulge_loop(v.iter().map(|p| (Point2::new(c.0 + p.0, c.1 + p.1), 0.0)).collect())], z.1 - z.0, tol()), tol()) }
fn pt(b: &B, v: topo::VertexKey) -> Point3<f64> { *b.get_point(b.get_vertex(v).unwrap().point).unwrap() }
fn rim(b: &B, h: f64, pick: &[P]) -> Vec<EdgeKey> {
    let mut all = topo::query::all_edges(b); all.sort_unstable();
    let on = |p: Point3<f64>| (p.z - h).abs() < 1e-9 && pick.iter().any(|q| (p.x - q.0).hypot(p.y - q.1) < 1e-9);
    all.retain(|&e| { let (s, t) = b.edge_vertices(e).unwrap(); on(pt(b, s)) && on(pt(b, t)) }); all
}
fn vol(b: &B) -> Result<(f64, f64), String> { let p = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).map_err(|e| format!("volume: {e:?}"))?.enclosure; Ok((0.5 * (p.volume.lo() + p.volume.hi()), 0.5 * (p.volume.hi() - p.volume.lo()) + p.volume_pad)) }
fn blend(b: &B, e: &[EdgeKey], fillet: bool, s: f64) -> Result<Blended<f64>, BlendError> { if fillet { fillet_edges(b, e, s, tol()) } else { chamfer_edges(b, e, s, tol()) }.map_err(|e| e.error) }
/// valid, watertight at two chordals, exports.
fn sound(b: &B) -> Result<(), String> {
    validate_geometric(b, tol()).map_err(|e| format!("INVALID {e:?}"))?;
    for c in [1e-2, 1e-3] { let m = mesh::tessellate(b, c, tol()).map_err(|e| format!("mesh {c}: {e:?}"))?; mesh::validate::check_mesh(&m).map_err(|e| format!("LEAK {c}: {e:?}"))?; }
    step_export::step_string(b, &Default::default(), tol()).map_err(|e| format!("step: {e:?}"))?; Ok(())
}
/// [`sound`] with an export refusal told and not counted.
fn soundm(b: &B) -> Result<(), String> { match sound(b) { Err(e) if e.starts_with("step") => { println!("    export: {}", e.chars().take(110).collect::<String>()); Ok(()) } r => r } }
fn guard<T>(f: impl FnOnce() -> T) -> Result<T, String> { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|p| format!("PANIC {}", p.downcast_ref::<String>().cloned().or(p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())) }
fn tag(e: &BlendError) -> String { let d = format!("{e:?}"); d.chars().take(70).collect() }
fn shapes() -> Vec<Shape> { vec![
    segment(180.0).turn(0.3), segment(100.0).turn(1.1), segment(60.0).turn(2.0), segment(34.0), segment(280.0).turn(0.7), segment(310.0), segment(326.0).turn(0.2),
    lens(1.0, 1.0, 1.0, false).turn(0.4), lens(1.0, 0.6, 0.9, false).turn(0.9), lens(1.0, 1.7, 2.3, false), lens(1.0, 0.7, 1.1, true).turn(0.5), lens(1.0, 1.0, 0.8, true),
    block(0.6, 0.1, false).turn(0.6), block(0.7, -0.3, false), block(0.7, 0.4, true).turn(0.2), block(0.7, -0.2, true), twin(1.0, 1.0, 1.4).turn(0.3), twin(1.0, 0.6, 1.2),
    pie(90.0).turn(0.8), pie(35.0), pie(250.0).turn(0.1), block(1.0, 0.94, true), block(1.0, -0.94, false), block(1.0, -0.88, false).turn(0.3)] }

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect();
    println!("eps {}", tol().eps());
    match a[1].as_str() { "wrong" => wrong(), "second" => second(), "sample" => sample(), "recourse" => recourse(), "inward" => inward(), "interval" => interval(), "grade" => grade(), "names" => names(), "angles" => angles(), "straight" => straight(), "hole" => hole(), "tri" => tri(), "past" => past(), x => panic!("{x}") }
}
/// 1: every shape, sizes by share of the largest, both verbs.
fn wrong() {
    let (mut n, mut bad) = (0, 0); let mut refused = std::collections::BTreeMap::<String, u32>::new();
    for s in shapes() { let h = 1.0; let body = build(&s.o, h); let e = rim(&body, h, &s.pick);
        // the oracle's own check: the area is the prism's volume
        let v0 = vol(&body).unwrap(); assert!((v0.0 - s.r.area(0.0)).abs() < 1e-9 + v0.1, "{} oracle {} {}", s.name, v0.0, s.r.area(0.0));
        for fillet in [true, false] { for k in [0.01, 0.1, 0.35, 0.7, 0.95, 0.995, 1.02, 1.2] { let size = k * s.max; if size > 0.9 { continue }
            n += 1; let what = format!("{} {} {size:.5} ({k})", s.name, if fillet { "fillet" } else { "chamfer" });
            match guard(|| blend(&body, &e, fillet, size)) {
                Err(p) => { bad += 1; println!("{what}: {p}") }
                Ok(Err(r)) => { *refused.entry(tag(&r)).or_default() += 1; println!("{what}: refuses {}", tag(&r)) }
                Ok(Ok(out)) => { let r = guard(|| { let v = vol(&out.body)?; let (got, want) = ((v.0 - v0.0).abs(), moved(&s.r, fillet, size)); if (got - want).abs() > v.1 + v0.1 + 1e-9 { return Err(format!("WRONG got {got} want {want} ±{}", v.1 + v0.1)) } sound(&out.body)?; Ok((got - want).abs()) }).and_then(|r| r);
                    match r { Err(x) => { bad += 1; println!("{what}: {}", &x[..x.len().min(300)]) } Ok(d) => println!("{what}: ok {d:.1e}") } }
            } } } }
    println!("TOTAL {n} bad {bad} refused {refused:#?}");
}
/// 1b: a cut through the new corner and a union over it.
fn second() {
    let mut bad = 0; let mut n = 0;
    // control: a whole disc's rim, which main builds, cut and joined off its middle
    { let b = build(&[(-1.0, 0.0, 1.0), (1.0, 0.0, 1.0)], 1.0); let e = rim(&b, 1.0, &[(-1.0, 0.0), (1.0, 0.0)]); for f in [true, false] { let o = blend(&b, &e, f, 0.15).unwrap(); for (c, a) in [((0.7, 0.7), 0.1), ((0.7, 0.7), 0.24)] { let t = boxat(c, a, (0.6, 1.4)); println!("CONTROL disc fillet={f}: cut {:?} union {:?}", guard(|| topo::boolean::subtract(&o.body, &t, tol()).map(|x| soundm(&at_rest(&x.body().unwrap().body, tol()))).map_err(|e| format!("{e:?}").chars().take(120).collect::<String>())), guard(|| topo::boolean::union(&o.body, &t, tol()).map(|x| soundm(&at_rest(&x.body().unwrap().body, tol()))).map_err(|e| format!("{e:?}").chars().take(120).collect::<String>()))); } } }
    for s in shapes() { let body = build(&s.o, 1.0); let e = rim(&body, 1.0, &s.pick);
        for fillet in [true, false] { let size = 0.3 * s.max; let Ok(Ok(out)) = guard(|| blend(&body, &e, fillet, size)) else { println!("{} {fillet}: no blend", s.name); continue };
            let v = vol(&out.body).unwrap();
            // control: the same tool on the unblended plate
            for (c, a, z) in [(s.vertex, 0.7 * size, (0.6, 1.4)), ((s.vertex.0 + 0.11 * size, s.vertex.1 - 0.07 * size), 1.6 * size, (1.0 - 0.45 * size, 1.5))] {
                n += 1; let t = boxat(c, a, z); let vt = vol(&t).unwrap().0;
                let run = |b: &B| guard(|| -> Result<_, String> { let cut = at_rest(&topo::boolean::subtract(b, &t, tol()).map_err(|e| format!("cut {e:?}"))?.body().unwrap().body, tol()); let add = at_rest(&topo::boolean::union(b, &t, tol()).map_err(|e| format!("union {e:?}"))?.body().unwrap().body, tol()); soundm(&cut).map_err(|e| format!("cut {e}"))?; soundm(&add).map_err(|e| format!("union {e}"))?; Ok((vol(&cut)?, vol(&add)?)) }).and_then(|r| r);
                let ctl = run(&body).is_ok();
                match run(&out.body) { Err(x) => { bad += 1; println!("{} fillet={fillet} tool {a:.3}: control {ctl}: {}", s.name, &x[..x.len().min(260)]) }
                    // (A−T) + ((A∪T)) = ... : vol(A∪T) = vol(A−T) + vol T
                    Ok((p, q)) => { let d = q.0 - p.0 - vt; let ok = d.abs() < p.1 + q.1 + 1e-9 && p.0 < v.0; if !ok { bad += 1 } println!("{} fillet={fillet} tool {a:.3}: {} {d:.1e}", s.name, if ok { "ok" } else { "WRONG" }) } } } } }
    println!("TOTAL {n} bad {bad}");
}
/// 2: bodies off the lane's plates; a line per request, to diff against main.
fn sample() {
    use std::hash::{Hash, Hasher};
    let cyl = |c: P, r: f64, z: P| at_rest(&extruded(SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0)), vec![bulge_loop(vec![(Point2::new(c.0 - r, c.1), 1.0), (Point2::new(c.0 + r, c.1), 1.0)])], z.1 - z.0, tol()), tol());
    let sub = |a: &B, b: &B| at_rest(&topo::boolean::subtract(a, b, tol()).expect("sub").body().unwrap().body, tol()); let add = |a: &B, b: &B| at_rest(&topo::boolean::union(a, b, tol()).expect("add").body().unwrap().body, tol());
    let plate = boxat((0.0, 0.0), 1.0, (0.0, 0.5));
    let list: Vec<(&str, B)> = vec![
        ("pocket with island", { let ring = sub(&cyl((0.0, 0.0), 0.7, (0.2, 0.8)), &cyl((0.1, 0.0), 0.25, (0.1, 0.9))); sub(&plate, &ring) }),
        ("square pocket, round island", { let t = sub(&boxat((0.0, 0.0), 0.6, (0.2, 0.8)), &cyl((0.0, 0.1), 0.2, (0.1, 0.9))); sub(&plate, &t) }),
        ("rim after a cut", sub(&cyl((0.0, 0.0), 1.0, (0.0, 0.6)), &boxat((1.0, 0.0), 0.4, (-0.5, 1.0)))),
        ("rim after a corner cut", sub(&cyl((0.0, 0.0), 1.0, (0.0, 0.6)), &boxat((1.0, 1.0), 1.0, (0.3, 1.0)))),
        ("boss on a plate's edge", add(&plate, &cyl((0.9, 0.0), 0.4, (0.1, 0.9)))),
        ("bore through an edge", sub(&plate, &cyl((1.0, 0.2), 0.35, (-0.5, 1.0)))),
        ("boss and bore", sub(&add(&plate, &cyl((0.0, 0.0), 0.5, (0.2, 1.0))), &cyl((0.0, 0.0), 0.2, (-0.5, 1.5)))),
        ("slot", build(&[(-0.6, -0.3, 0.0), (0.6, -0.3, 1.0), (0.6, 0.3, 0.0), (-0.6, 0.3, 1.0)], 0.5)),
        ("stepped", add(&plate, &boxat((0.5, 0.5), 0.5, (0.2, 1.0)))),
    ];
    for (name, b) in list { let mut es = topo::query::all_edges(&b); es.sort_unstable();
        let mut reqs: Vec<Vec<EdgeKey>> = es.iter().map(|&e| vec![e]).collect();
        for (i, &e) in es.iter().enumerate() { for &f in &es[i + 1..] { let (a, c) = (b.edge_vertices(e).unwrap(), b.edge_vertices(f).unwrap()); if a.0 == c.0 || a.0 == c.1 || a.1 == c.0 || a.1 == c.1 { reqs.push(vec![e, f]) } } }
        for q in reqs { for fillet in [true, false] { for size in [0.04, 0.11] {
            let r = match guard(|| blend(&b, &q, fillet, size)) { Err(p) => p, Ok(Err(e)) => format!("refuses {}", format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_owned() + &format!("{e:?}").chars().filter(|c| c.is_alphabetic()).take(60).collect::<String>()), Ok(Ok(o)) => { let d = format!("{:?}{:?}", o.body, o.naming); let mut h = std::collections::hash_map::DefaultHasher::new(); d.hash(&mut h); let v = vol(&o.body).map_or(0.0, |v| v.0); format!("built {:x} len {} vol {:x} {}", h.finish(), d.len(), v.to_bits(), if std::env::var("SOUND").is_ok() { format!("{:?}", sound(&o.body)) } else { String::new() }) } };
            println!("{name}|{:?}|{fillet}|{size}|{r}", q) } } } }
}
/// 3: what a person reads, and whether it works.
fn recourse() {
    // the named size: just under it builds or says SeamUnread, over refuses
    for s in shapes() { let body = build(&s.o, 1.0); let e = rim(&body, 1.0, &s.pick);
        for fillet in [true, false] { let mut size = s.max * 1.3;
            match guard(|| blend(&body, &e, fillet, size)) { Ok(Err(BlendError::UnbuiltEnd(UnbuiltEnd::BandsApart { below, .. }))) => { let text = blend(&body, &e, fillet, size).err().unwrap().to_string();
                    size = below; let mut t = vec![]; for k in [1.0001, 0.9999, 0.999, 0.99, 0.9] { t.push(match guard(|| blend(&body, &e, fillet, size * k)) { Ok(Ok(_)) => format!("{k} builds"), Ok(Err(x)) => format!("{k} {}", tag(&x)), Err(p) => p }) }
                    println!("{} fillet={fillet} below {below} (mine {}): {t:?}\n   {text}", s.name, s.max) }
                Ok(Err(x)) => println!("{} fillet={fillet} at {size}: {x}", s.name), Ok(Ok(_)) => println!("{} fillet={fillet} at {size}: builds", s.name), Err(p) => println!("{} {p}", s.name) } } }
    // near tangent, one arc
    for deg in [359.0, 357.0, 355.0, 350.0, 0.2, 0.5, 2.0, 359.9, 359.99] { let s = segment(deg); let Ok(body) = guard(|| build(&s.o, 1.0)) else { println!("{deg}: no plate"); continue }; let e = rim(&body, 1.0, &s.pick); for fillet in [true, false] { let r = guard(|| blend(&body, &e, fillet, 0.1 * s.max)); println!("{deg} fillet={fillet}: {}", match r { Ok(Ok(_)) => "builds".into(), Ok(Err(x)) => x.to_string(), Err(p) => p }) } }
    // a bevel of a bevelled half disc's rim: walls lean alike; follow "smaller" too
    let s = segment(180.0); let b = build(&s.o, 1.0); let one = blend(&b, &rim(&b, 1.0, &s.pick), false, 0.2).unwrap().body;
    let mut es = topo::query::all_edges(&one); es.sort_unstable(); es.retain(|&e| { let (p, q) = one.edge_vertices(e).unwrap(); (pt(&one, p).z - 1.0).abs() < 1e-9 && (pt(&one, q).z - 1.0).abs() < 1e-9 });
    for fillet in [true, false] { for sz in [0.05, 0.005] { println!("bevelled rim fillet={fillet} {sz}: {}", match guard(|| blend(&one, &es, fillet, sz)) { Ok(Ok(_)) => "builds".into(), Ok(Err(x)) => x.to_string(), Err(p) => p }) } }
}
/// 1c: voids and holes past an inward corner; the third edge short.
fn inward() {
    for (r, c) in [(0.6, 0.1), (0.7, -0.3)] { let s = block(r, c, false); let body = build(&s.o, 1.0); let e = rim(&body, 1.0, &s.pick);
        for k in [0.05, 0.12, 0.2, 0.3] { for ang in [200.0_f64, 225.0, 250.0, 270.0, 300.0] { for size in [0.15, 0.3] {
            let u = ang.to_radians(); let p = (s.vertex.0 + k * u.cos(), s.vertex.1 + k * u.sin()); let t = boxat(p, 0.02, (0.95, 1.2)); let Ok(Ok(h)) = guard(|| topo::boolean::subtract(&body, &t, tol()).map(|x| at_rest(&x.body().unwrap().body, tol()))) else { continue };
            let e2 = rim(&h, 1.0, &s.pick); assert_eq!(e2.len(), e.len());
            // does the hole's footprint meet what the bands take? by the oracle's region
            let mut hits = false; for i in 0..=20 { for j in 0..=20 { let q = (p.0 - 0.02 + 0.002 * f64::from(i), p.1 - 0.02 + 0.002 * f64::from(j)); let inside = |g: f64| s.r.at(q.1, g).iter().any(|w| w.0 <= q.0 && q.0 <= w.1); if inside(0.0) && !inside(size) { hits = true } } }
            for fillet in [true, false] { let r = guard(|| blend(&h, &e2, fillet, size)); let got = match &r { Ok(Ok(o)) => match sound(&o.body) { Ok(()) => { let v = vol(&h).unwrap().0 - vol(&o.body).unwrap().0; if (v - moved(&s.r, fillet, size)).abs() < 1e-7 { "ok".into() } else { "WRONG".to_string() } } Err(x) => x }, Ok(Err(x)) => tag(x), Err(p) => p.clone() };
                let odd = hits == matches!(r, Ok(Ok(_))) || got == "WRONG" || got.starts_with("PANIC"); if odd || hits { println!("{} hole {k} {ang} size {size} fillet={fillet} hits={hits}: {}{got}", s.name, if odd { "ODD " } else { "" }) } } } } } }
}
fn interval() {
    for s in shapes() { let o: Vec<_> = s.o.iter().map(|v| (Point2::new(iv(v.0), iv(v.1)), iv(v.2))).collect();
        let b = at_rest(&extruded(SketchPlane::xy_at(Point3::new(iv(0.0), iv(0.0), iv(0.0))), vec![bulge_loop(o)], iv(1.0), tol()), tol());
        let f = build(&s.o, 1.0); let e = rim(&f, 1.0, &s.pick);
        for fillet in [true, false] { let z = iv(0.3 * s.max); let r = guard(|| if fillet { fillet_edges(&b, &e, z, tol()) } else { chamfer_edges(&b, &e, z, tol()) }.map(|_| ()).map_err(|e| e.error)); println!("{} fillet={fillet}: {}", s.name, match r { Ok(Ok(())) => "builds".into(), Ok(Err(x)) => tag(&x), Err(p) => p }) } }
}
/// 5: a grid of corners of my own, 17° or more off tangent: how many fillets refuse, and are chamfers built there.
fn grade() {
    let (mut n, mut no, mut chno) = (0, 0, 0); let mut each = vec![];
    for deg in [34.0, 45.0, 60.0, 75.0, 90.0, 120.0, 150.0, 180.0, 210.0, 240.0, 270.0, 300.0, 320.0] { let s = segment(deg).turn(0.4); let b = build(&s.o, 1.0); let e = rim(&b, 1.0, &s.pick);
        for k in [0.003, 0.01, 0.03, 0.08, 0.15, 0.3, 0.5, 0.8] { let size = k * s.max; n += 1; if guard(|| blend(&b, &e, true, size).is_ok()) != Ok(true) { no += 1; each.push(format!("{deg}/{k}")); let half = [0.9, 1.1, 0.5].map(|j| guard(|| blend(&b, &e, true, size * j).is_ok()) == Ok(true)); each.push(format!("{half:?}")); if guard(|| blend(&b, &e, false, size).is_ok()) != Ok(true) { chno += 1 } } } }
    println!("grade: {no} of {n} fillets refuse, chamfer refuses at {chno} of those: {each:?}");
}
fn names() {
    for (i, s) in shapes().into_iter().enumerate() { let b = build(&s.o, 1.0); let e = rim(&b, 1.0, &s.pick); let mut rev = e.clone(); rev.reverse();
        for fillet in [true, false] { let (Ok(Ok(a)), Ok(Ok(c))) = (guard(|| blend(&b, &e, fillet, 0.3 * s.max)), guard(|| blend(&b, &rev, fillet, 0.3 * s.max))) else { continue };
            assert_naming_totality(&b, &a, &e, "p"); let f = |o: &Blended<f64>| { let mut m: Vec<_> = o.naming.mitres.iter().map(|r| r.1).collect(); m.sort_unstable(); let mut t: Vec<_> = o.naming.turn_feet.iter().map(|r| r.1).collect(); t.sort_unstable(); (m, t) };
            let (m, t) = f(&a); let mut d = m.clone(); d.dedup(); assert_eq!(d.len(), m.len()); assert_eq!((m.clone(), t.clone()), f(&c));
            // each named foot stands under its own vertex
            for (v, src) in &a.naming.turn_feet { let (p, q) = (pt(&a.body, *v), pt(&b, *src)); assert!((p.x - q.x).hypot(p.y - q.y) < 1e-8 && (q.z - p.z - 0.3 * s.max).abs() < 1e-8, "foot {i}") } } }
    println!("names ok");
}

/// 5b: corners `off` degrees off tangent, by shape and size: which fillets refuse.
fn angles() {
    for (what, f) in [("bite", Box::new(|a: f64| block(1.0, a.cos(), true)) as Box<dyn Fn(f64) -> Shape>), ("bump", Box::new(|a: f64| block(1.0, -a.cos(), false))), ("segment", Box::new(|a: f64| segment(360.0 - 2.0 * a.to_degrees())))] {
        for off in [3.0_f64, 5.0, 8.0, 12.0, 17.0, 20.0, 25.0, 30.0, 45.0, 60.0, 90.0] { let s = f(off.to_radians()).turn(0.17); let Ok(b) = guard(|| build(&s.o, 1.0)) else { continue }; let e = rim(&b, 1.0, &s.pick);
            let mut row = String::new(); for size in [0.0005, 0.001, 0.002, 0.003, 0.006, 0.01, 0.02, 0.04, 0.07, 0.12, 0.2] { let t = |fl| match guard(|| blend(&b, &e, fl, size)) { Ok(Ok(_)) => '.', Ok(Err(BlendError::UnbuiltEnd(UnbuiltEnd::SeamUnread { .. }))) => 'U', Ok(Err(_)) => 'x', Err(_) => 'P' }; row.push(t(true)); row.push(t(false)); row.push(' '); }
            println!("{what} off {off}: {row}"); } }
}
/// 3b: straight-sided controls past the inradius, and the quarter disc.
fn straight() {
    for (n, o, picks) in [("right triangle", vec![(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)], [0.25, 0.29, 0.3, 0.32, 0.4]), ("quarter disc", vec![(0.0, 0.0, 0.0), (1.0, 0.0, bulge(90.0)), (0.0, 1.0, 0.0)], [0.4, 0.414, 0.4145, 0.43, 0.49]), ("half disc two edges", vec![(-1.0, 0.0, 0.0), (1.0, 0.0, bulge(180.0))], [0.4, 0.49, 0.499, 0.51, 0.6]), ("quarter annulus", vec![(1.0, 0.0, 0.0), (2.0, 0.0, bulge(90.0)), (0.0, 2.0, 0.0), (0.0, 1.0, -bulge(90.0))], [0.3, 0.45, 0.49, 0.51, 0.55]), ("D plate", vec![(0.0, -1.0, 0.0), (1.5, -1.0, bulge(100.0)), (1.5, 1.0, 0.0), (0.0, 1.0, 0.0)], [0.3, 0.7, 0.9, 0.99, 1.01])] {
        let b = build(&o, 1.5); let p: Vec<P> = o.iter().map(|v| (v.0, v.1)).collect(); let e = rim(&b, 1.5, &p);
        for f in [true, false] { for s in picks { println!("{n} fillet={f} {s}: {}", match guard(|| blend(&b, &e, f, s)) { Ok(Ok(o)) => format!("builds {:?}", sound(&o.body).map_err(|e| e.chars().take(200).collect::<String>())), Ok(Err(x)) => x.to_string().chars().take(260).collect(), Err(p) => p }) } } }
}

/// 1d: a round hole near an inward corner, clear of the bands: a straight corner beside a round one.
fn hole() {
    let ell = vec![(0.0, 0.0, 0.0), (3.0, 0.0, 0.0), (3.0, 1.5, 0.0), (1.5, 1.5, 0.0), (1.5, 3.0, 0.0), (0.0, 3.0, 0.0)];
    // the same L, one side of the inward corner an arc of radius 2 that leaves it at a right angle
    let k = 4.0 * (1.5_f64 / 4.0).asin(); let bent = |q: f64| { let mut o = ell.clone(); o[2].2 = q; o };
    let _ = k; let q = (0.5_f64 * (1.5_f64 / 4.0).asin()).tan();
    for (what, o) in [("straight", ell.clone()), ("arc in", bent(-q)), ("arc out", bent(q))] { let b = build(&o, 1.0); let v = (1.5, 1.5);
        for size in [0.1, 0.2] { for far in [1.3, 1.6, 2.0, 2.4, 2.8, 3.2, 4.0] { let hr = 0.3 * size; let c = (v.0 - far * size * 0.5_f64.sqrt() - 0.7 * hr * 1.0, v.1 - far * size * 0.5_f64.sqrt() - 0.7 * hr);
            for (depth, z) in [("through", (-0.5, 1.5)), ("blind", (0.6, 1.5))] {
            let t = at_rest(&extruded(SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0)), vec![bulge_loop(vec![(Point2::new(c.0 - hr, c.1), 1.0), (Point2::new(c.0 + hr, c.1), 1.0)])], z.1 - z.0, tol()), tol());
            let h = at_rest(&topo::boolean::subtract(&b, &t, tol()).unwrap().body().unwrap().body, tol()); let e = rim(&h, 1.0, &o.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>()); assert_eq!(e.len(), 6);
            for f in [true, false] { println!("{what} size {size} hole's near side at {far} sizes, {depth}, fillet={f}: {}", match guard(|| blend(&h, &e, f, size)) { Ok(Ok(o)) => format!("builds {:?}", sound(&o.body).is_ok()), Ok(Err(x)) => x.to_string(), Err(p) => p }) } } } } }
}

/// Past the incircle of a straight-sided plate: volume against the oracle, validity, mesh, a second operation.
fn tri() {
    for (n, o) in [("right triangle", vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]), ("3-4-5", vec![(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)]), ("equilateral", vec![(0.0, 0.0), (1.0, 0.0), (0.5, 0.75_f64.sqrt())]), ("trapezoid", vec![(0.0, 0.0), (3.0, 0.0), (2.0, 1.0), (0.5, 1.0)]), ("square", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), ("rectangle", vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)])] {
        let v: Vec<_> = o.iter().map(|p: &P| (p.0, p.1, 0.0)).collect(); let b = build(&v, 2.0); let e = rim(&b, 2.0, &o);
        let r = R::And((0..o.len()).map(|i| { let (p, q) = (o[i], o[(i + 1) % o.len()]); let l = (q.0 - p.0).hypot(q.1 - p.1); let m = ((q.1 - p.1) / l, -(q.0 - p.0) / l); R::H { n: m, d: m.0 * p.0 + m.1 * p.1, m: true } }).collect());
        let mut lo = 0.0; let mut hi = 1.5; for _ in 0..50 { let m = 0.5 * (lo + hi); if r.area(m) > 1e-12 { lo = m } else { hi = m } }
        for k in [0.98, 1.001, 1.02, 1.1, 1.3] { let s = k * lo; for f in [true, false] { println!("{n} inradius {lo:.4} size {s:.4} fillet={f}: {}", match guard(|| blend(&b, &e, f, s)) { Err(p) => p, Ok(Err(x)) => format!("refuses {}", x.to_string().chars().take(110).collect::<String>()), Ok(Ok(o)) => format!("BUILDS validate {} volume moved {:?} oracle {:.6} mesh {:?}", validate_geometric(&o.body, tol()).is_ok(), vol(&b).unwrap().0 - vol(&o.body).unwrap().0, moved(&r, f, s), sound(&o.body).map_err(|e| e.chars().take(90).collect::<String>())) }) } } }
}

/// The largest size: where the inset outline vanishes, or a side of it does.
fn inradius(r: &R) -> f64 { let (mut lo, mut hi) = (0.0, 3.0); for _ in 0..50 { let m = 0.5 * (lo + hi); if r.area(m) > 1e-12 { lo = m } else { hi = m } } lo }
/// 1e: this PR's shapes asked past their inscribed circle, the whole rim and every pair of its edges, every body meshed.
fn past() {
    let mut v = vec![]; for d in [20.0, 60.0, 120.0, 180.0, 240.0, 300.0, 340.0] { v.push(segment(d)); } for d in [15.0, 35.0, 60.0, 90.0, 120.0, 150.0, 170.0, 200.0, 250.0, 300.0] { v.push(pie(d)); }
    v.extend([lens(1.0, 1.0, 1.0, false), lens(1.0, 0.6, 0.9, false), lens(1.0, 1.7, 2.3, false), lens(1.0, 0.3, 1.2, false), lens(1.0, 0.7, 1.1, true), lens(1.0, 1.0, 0.8, true), lens(1.0, 1.4, 0.6, true)]);
    let (mut n, mut built, mut bad) = (0, 0, 0); let mut why = std::collections::BTreeMap::<String, u32>::new();
    for s in v { let a = 0.23; let s = s.turn(a); let h = 4.0; let b = build(&s.o, h); let e = rim(&b, h, &s.pick); let v0 = vol(&b).unwrap().0; let m = inradius(&s.r);
        let mut reqs = vec![e.clone()]; if e.len() == 3 { for i in 0..3 { let mut q = e.clone(); q.remove(i); reqs.push(q) } }
        for (i, q) in reqs.iter().enumerate() { for k in [0.97, 0.9999, 1.0001, 1.001, 1.005, 1.02, 1.05, 1.1, 1.2, 1.35, 1.6, 2.0] { for f in [true, false] { let size = k * m; n += 1;
            match guard(|| blend(&b, q, f, size)) { Err(p) => { bad += 1; println!("{} req {i} {k} fillet={f}: {p}", s.name) }
                Ok(Err(x)) => { let t = x.to_string(); *why.entry(format!("{} {}", if k > 1.0 { "past" } else { "under" }, t.chars().take(75).collect::<String>())).or_default() += 1; if t.starts_with("assembly") || t.starts_with("the blended body") { println!("{} req {i} {k} fillet={f} size {size:.4}: {}", s.name, t.chars().take(150).collect::<String>()) } }
                Ok(Ok(o)) => { built += 1; let g = v0 - vol(&o.body).unwrap().0; let w = if i == 0 { moved(&s.r, f, size) } else { g }; let r = guard(|| sound(&o.body)).and_then(|r| r); if r.is_err() || (g - w).abs() > 1e-6 { bad += 1; println!("BAD {} req {i} {k} fillet={f} size {size:.4}: moved {g} oracle {w} {:?}", s.name, r.map_err(|e| e.chars().take(120).collect::<String>())) } else if k > 1.0 && i == 0 { println!("{} past at {k} fillet={f} BUILT, sound", s.name) } } } } } } }
    println!("TOTAL {n} built {built} bad {bad} {why:#?}");
}
