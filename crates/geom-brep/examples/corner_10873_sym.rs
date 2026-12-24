//! Review probe of PR 10873: a right corner, one edge's far end sliding.
#![allow(warnings, clippy::all)]
use geom::Curve3;
use geom_brep::curve_pair::{EdgePairPose, Span, pose};
use geom_core::k_stats::Bracket;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, UnitVec3, Vec3, Sym};
type Seg<T> = (Point3<T>, Point3<T>);
#[allow(dead_code)]
fn run<T: geom::StoresFoot>(a: Seg<T>, b: Seg<T>) -> String {
    let c = |(p, q): Seg<T>| { let r: Vec3<T> = q - p; (Curve3::line(p, UnitVec3::squared(r)), r.norm()) };
    let ((ca, la), (cb, lb)) = (c(a), c(b));
    let br = Bracket::open();
    let p = pose(&Span::new(&ca, (T::zero(), la)), &Span::new(&cb, (T::zero(), lb)), geom_core::Band::new(1e-9, 1e-8).unwrap());
    let log = br.finish();
    let v: Vec<_> = log.verdicts.iter().take(2).map(|v| format!("{:?}={:?}", v.predicate, v.sign)).collect();
    format!("{} open, {v:?} {}", log.escalations.len(), p.is_ok())
}
fn pt<T: geom_core::Real>(v: [f64; 3]) -> Point3<T> { Point3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2])) }

use geom_core::sym::{ParamSymbol, SymBudget, SymRules, SymRetry, with_session_retry};
type S = Sym<Interval>;
/// A corner (or a T, or one that stops short), its moving end first or last,
/// turned by `(c, s)`; the member answers beside the box's.
fn main() {
    let frames = [("axes", 1.0, 0.0), ("3-4-5", 0.8, 0.6), ("0.3 rad", f64::cos(0.3), f64::sin(0.3))];
    // the still edge, the still end of the moving one, its way out
    let shapes: [(&str, [f64; 2], [f64; 2], [f64; 2], [f64; 2]); 5] = [
        ("corner 90", [-1., 0.], [0., 0.], [0., 0.], [0., -1.]),
        ("corner 60", [-1., 0.], [0., 0.], [0., 0.], [-0.5, -0.8660254037844386]),
        ("corner 120", [-1., 0.], [0., 0.], [0., 0.], [0.5, -0.8660254037844386]),
        ("tee 90", [-1., 0.], [1., 0.], [0.2, 0.], [0., -1.]),
        ("in a row", [-1., 0.], [0., 0.], [0., 0.], [1., 0.]),
    ];
    for (fr, c, s) in frames { for (what, a0, a1, foot, out) in shapes { for half in [1e-3, 1e-5] {
        let turn = |v: [f64; 2]| [v[0] * c - v[1] * s, v[0] * s + v[1] * c];
        let (a0, a1, foot, out) = (turn(a0), turn(a1), turn(foot), turn(out));
        let mut line = format!("{fr:8} {what:10} {half:e}:");
        for starts in [true, false] { for swap in [false, true] {
            fn go<T: geom::StoresFoot>(t: T, (a0, a1, foot, out): ([f64; 2], [f64; 2], [f64; 2], [f64; 2]), starts: bool, swap: bool) -> String {
                let p = |v: [f64; 2]| Point3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::zero());
                let far = Point3::new(T::from_f64(foot[0]) + T::from_f64(out[0]) * (T::one() + t), T::from_f64(foot[1]) + T::from_f64(out[1]) * (T::one() + t), T::zero());
                let (a, b) = ((p(a0), p(a1)), if starts { (far, p(foot)) } else { (p(foot), far) });
                if swap { run(b, a) } else { run(a, b) }
            }
            let g = (a0, a1, foot, out);
            let (r, _) = with_session_retry(SymBudget { max_terms: 4096, max_degree: 128 }, SymRules::shipped(), SymRetry::kept_atom(), || go::<S>(Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-half, half), -half, half), g, starts, swap));
            let m: Vec<String> = [-half, 0.0, half].iter().map(|&t| go::<f64>(t, g, starts, swap)).collect();
            let plain = go::<Interval>(Interval::from_bounds(-half, half), g, starts, swap);
            line += &format!(" {}{}={}{}", if starts { "S" } else { "E" }, if swap { "'" } else { "" }, if r == m[1] { "ok".into() } else { r.split(',').next().unwrap().to_string() + if plain.starts_with('0') { "(plain quiet)" } else { "" } }, if m.iter().any(|x| x != &m[1]) { " MEMBERS SPLIT" } else { "" });
        } }
        println!("{line}");
    } } }
}
