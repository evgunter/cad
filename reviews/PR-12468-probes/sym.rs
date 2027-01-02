//! What loops with swept arcs decide at Sym<Interval>, and how long it takes.
use geom_core::sym::with_session;
use geom_core::{Band, Decide, Dual, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, Tol};
use profile::*;
use std::time::Instant;
type Lane = Sym<Interval>;
fn t() -> Tol { Tol::witness() }
fn short(s: String) -> String { let s = s.replace('\n', " "); s.chars().take(150).collect() }
type Lp<T> = Result<ClosedLoop<T>, PathError<T>>;
fn sw<T: Real>(r: T, a: T, side: ArcSide) -> Sweep<T> { Sweep { r, side, angle: a } }
fn o<T: Real>(x: f64, y: f64) -> Point2<T> { Point2::new(T::from_f64(x), T::from_f64(y)) }
use ArcSide::{Left, Right};
use core::f64::consts::PI;
/// slot drawn by lengths and half turns, closed along its entry
fn slot<T: ArcCarrierScalar>(l: T, r: T, a: T) -> Lp<T> {
    let _ = a;
    start(o(0., 0.)).angle(T::from_f64(0.0), t())?.line(l, t())?.tangent().arc_to(sw(r, T::from_f64(PI), Left), t())?
        .tangent().line(l, t())?.tangent().arc_to(End { p: Start.arrives_tangent() }, t())
}
/// slot closed by a leg along its entry ray
fn slot2<T: ArcCarrierScalar>(l: T, r: T, _a: T) -> Lp<T> {
    let pi = T::from_f64(PI);
    start(Point2::new(l, T::from_f64(0.))).angle(T::from_f64(0.0), t())?.line(l, t())?.tangent().arc_to(sw(r, pi, Left), t())?
        .tangent().line(l + l, t())?.tangent().arc_to(sw(r, pi, Left), t())?.tangent().line_to(Start.arrives_tangent(), t())
}
/// rounded rectangle by quarter turns
fn rrect<T: ArcCarrierScalar>(l: T, r: T, _a: T) -> Lp<T> {
    let q = sw(r, T::from_f64(PI / 2.), Left);
    let two = l + l;
    start(o(0., 0.)).angle(T::from_f64(0.0), t())?.line(l, t())?.tangent().arc_to(q, t())?.tangent().line(two, t())?.tangent().arc_to(q, t())?
        .tangent().line(two, t())?.tangent().arc_to(q, t())?.tangent().line(two, t())?.tangent().arc_to(q, t())?.tangent().line_to(Start.arrives_tangent(), t())
}
/// an S: out by one arc, back by its mirror, closed by lines
fn ess<T: ArcCarrierScalar>(l: T, r: T, a: T) -> Lp<T> {
    start(o(0., 0.)).angle(T::from_f64(0.0), t())?.arc_to(sw(r, a, Left), t())?.tangent().arc_to(sw(r, a, Right), t())?
        .tangent().line(l, t())?.angle(T::from_f64(PI / 2.), t())?.line(l, t())?.line_to(Start, t())
}
/// the swept arc in two halves, back along the same circle by centre
fn back<T: ArcCarrierScalar>(l: T, r: T, a: T) -> Lp<T> {
    let h = T::from_f64(0.5) * a;
    start(o(0., 0.)).angle(T::from_f64(0.0), t())?.arc_to(sw(r, h, Left), t())?.tangent().arc_to(sw(r, h, Left), t())?
        .turn(T::from_f64(PI / 2.), t())?.line(l * T::from_f64(0.25), t())?.line_to(Start, t())
}
/// n swept arcs of a scalloped edge
fn scallop<T: ArcCarrierScalar>(l: T, r: T, a: T) -> Lp<T> {
    let mut p = start(o(0., 0.)).angle(T::from_f64(0.0), t())?.arc_to(sw(r, a, Left), t())?;
    for _ in 0..7 { p = p.turn(-a, t())?.arc_to(sw(r, a, Left), t())?; }
    p.angle(T::from_f64(PI / 2.), t())?.line(l + l, t())?.line_to(Start, t())
}
/// arc until a height written for its end: a leg until the arc end's own height
fn until<T: ArcCarrierScalar>(l: T, r: T, a: T) -> Lp<T> {
    let _ = l;
    start(o(0., 0.)).angle(T::from_f64(0.0), t())?.arc_to(sw(r, a, Left), t())?.tangent().line_to(AtY(T::from_f64(3.0)), t())?
        .line_to(Start, t())
}
/// centre arc back onto the swept arc's circle
fn lens<T: ArcCarrierScalar>(_l: T, r: T, a: T) -> Lp<T> {
    start(o(0., 0.)).angle(T::from_f64(0.0), t())?.arc_to(sw(r, a, Left), t())?
        .arc_to(Center { c: Point2::new(T::from_f64(0.), r), winding: ArcSweep::Ccw, p: Start }, t())
}
/// a wedge: the leg back to the centre is a radius
fn pie<T: ArcCarrierScalar>(_l: T, r: T, a: T) -> Lp<T> {
    start(o(0., 0.)).angle(T::from_f64(0.0), t())?.arc_to(sw(r, a, Left), t())?
        .turn(T::from_f64(PI / 2.), t())?.line(r, t())?.line_to(Start, t())
}
fn judge<T: ArcCarrierScalar + Decide>(name: &str, lp: Lp<T>) -> String where ConstructedProfile<T>: Judge {
    match lp { Err(e) => format!("{name}: refused {}", short(format!("{e}"))), Ok(c) => format!("{name}: built, {}", ConstructedProfile::new(SketchPlane::xy(), vec![c.loop_]).judge()) }
}
trait Judge { fn judge(self) -> String; }
impl Judge for ConstructedProfile<f64> { fn judge(self) -> String { match self.validate(t()) { Ok(_) => "valid".into(), Err(e) => short(format!("{e:?}")) } } }
impl Judge for ConstructedProfile<Interval> { fn judge(self) -> String { match self.validate(t()) { Ok(_) => "valid".into(), Err(e) => short(format!("{e:?}")) } } }
impl Judge for ConstructedProfile<Lane> { fn judge(self) -> String { match self.validate(t()) { Ok(_) => "valid".into(), Err(e) => short(format!("{e:?}")) } } }
fn p(k: u64, c: f64, h: f64) -> Lane { Sym::param(ParamSymbol::new(k), Interval::from_bounds(c - h, c + h)) }
fn steps<T: ArcCarrierScalar>(l: T, r: T, m: usize) -> Lp<T> {
    let q = |s| sw(r, T::from_f64(PI / 2.), s);
    let mut p = start(o(0., 0.)).angle(T::from_f64(0.0), t())?.line(l, t())?;
    for k in 0..m { p = p.tangent().arc_to(q(if k % 2 == 0 { Left } else { Right }), t())?.tangent().line(l, t())?; }
    p.turn(-T::from_f64(PI / 2.), t())?.line(l * T::from_f64(m as f64 + 1.0), t())?.line_to(Start, t())
}
fn main() {
    if std::env::args().nth(1).is_some() {
        for h in [0.0, 1e-7] { for m in [2, 4, 6, 8] {
            let b = SymBudget { max_terms: 4096, max_degree: 128 };
            with_session(b, || {
                let at = Instant::now();
                let lp = steps::<Lane>(p(1, 2.0, h), p(2, 1.0, h), m);
                let built = at.elapsed().as_secs_f64() * 1e3;
                let s = judge("steps", lp);
                println!("h {h:e} quarter turns {m}: drawn in {built:.0} ms, with validation {:.0} ms; {}", at.elapsed().as_secs_f64() * 1e3, &s[..s.len().min(60)]);
            });
        } }
        return;
    }
    let budget = || SymBudget { max_terms: 4096, max_degree: 128 };
    macro_rules! each { ($($f:ident),*) => {$(
        println!("f64 {}", judge(stringify!($f), $f::<f64>(2.0, 1.0, 1.1)));
        for h in [0.0, 1e-7, 1e-4, 1e-2] {
            let b = |c: f64| Interval::from_bounds(c - h, c + h);
            println!("iv {h:e} {}", judge(stringify!($f), $f::<Interval>(b(2.0), b(1.0), b(1.1))));
            let at = Instant::now();
            let (s, _) = with_session(budget(), || judge(stringify!($f), $f::<Lane>(p(1, 2.0, h), p(2, 1.0, h), p(3, 1.1, h))));
            println!("sym {h:e} {s}");
            eprintln!("sym {h:e} {} {:.1} ms", stringify!($f), at.elapsed().as_secs_f64() * 1e3);
        }
        // d/dr, d/da at Dual
        for (w, (dl, dr, da)) in [("dr", (0., 1., 0.)), ("da", (0., 0., 1.))] {
            if let (Ok(d), Ok(v)) = ($f::<Dual<f64>>(Dual::new(2.0, dl), Dual::new(1.0, dr), Dual::new(1.1, da)), $f::<f64>(2.0, 1.0, 1.1)) {
                let s: Vec<String> = d.loop_.vertices().iter().zip(v.loop_.vertices()).map(|(q, u)| { assert_eq!((q.x.value.to_bits(), q.y.value.to_bits()), (u.x.to_bits(), u.y.to_bits())); format!("{:.12},{:.12}", q.x.deriv + 0.0, q.y.deriv + 0.0) }).collect();
                println!("dual {w} {} {}", stringify!($f), s.join(" ").replace("-0.000000000000", "0.000000000000"));
            }
        }
    )*}}
    each!(slot, slot2, rrect, ess, back, scallop, until, lens, pie);
    // identities of the end, as the tier decides them
    let band = Band::linear(t()).unwrap();
    for h in [1e-4, 1e-2] {
        let (_, _) = with_session(budget(), || {
            let (r, a, z) = (p(2, 1.0, h), p(3, 1.1, h), Lane::from_f64(0.0));
            let end = |parts: &[(Lane, ArcSide)], h0: f64| {
                let mut q = start(Point2::new(z, z)).angle(Lane::from_f64(h0), t()).unwrap().arc_to(sw(r, parts[0].0, parts[0].1), t()).unwrap();
                for x in &parts[1..] { q = q.tangent().arc_to(sw(r, x.0, x.1), t()).unwrap(); }
                profile::path::program::pen(q.recorded(), None, t()).unwrap().unwrap().at
            };
            let half = a * Lane::from_f64(0.5);
            for h0 in [0.0, 0.3] {
                let one = end(&[(a, Left)], h0);
                let u = geom_core::UnitVec2::of_angle(Lane::from_f64(h0)).get();
                let n = geom_core::Vec2::new(-u.y, u.x);
                let (s, c) = a.sin_cos();
                let exact = Point2::new(z, z) + u * (r * s) + n * (r * (Lane::from_f64(1.0) - c));
                let two = end(&[(half, Left), (half, Left)], h0);
                let m = end(&[(a, Right)], -h0);
                let c0 = Point2::new(z, z) + n * r;
                for (w, d) in [("end = r sin, r(1-cos)", one - exact), ("two halves = one", two - one), ("mirror", geom_core::Vec2::new(one.x - m.x, one.y + m.y)),
                    ("on circle", geom_core::Vec2::new((one - c0).norm_squared() - r * r, z))] {
                    println!("identity {h:e} h0 {h0} {w}: {:?} {:?}", d.x.sign_within(band).map(|d| d.sign).ok(), d.y.sign_within(band).map(|d| d.sign).ok());
                }
            }
        });
    }
}
