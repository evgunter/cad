//! Review probes of PR 11260: what the bare pose leaves open, main against
//! head, and arcs dumped for an exact oracle outside.


use geom::{Curve3, Surface};
use geom_core::sym::with_session;
use geom_core::{Band, Interval, ParamSymbol, Point3, Real, Sym, SymBudget, Vec3};

use geom_brep::curve_face::pose::{Pose, R11260_AS_MAIN};
use geom_brep::curve_face::{cross, pose};
use geom_brep::curve_pair::Span;

fn band(eps: f64) -> Band {
    Band::new(eps, 10.0 * eps).unwrap()
}

fn name<T: Real, E>(p: &Result<Pose<T>, E>) -> &'static str {
    match p {
        Ok(Pose::Apart) => "Apart",
        Ok(Pose::Lies(_)) => "Lies",
        Ok(Pose::Tangent(_)) => "Tangent",
        Ok(Pose::Through(_)) => "Through",
        Ok(Pose::Isolated(_)) => "Isolated",
        Err(_) => "refused",
    }
}

type Log = (String, Vec<String>, Vec<String>);

fn logged(f: impl FnOnce() -> String) -> Log {
    let bracket = geom_core::k_stats::Bracket::open();
    let said = f();
    let log = bracket.finish();
    (
        said,
        log.verdicts
            .iter()
            .map(|v| format!("{:?}:{:?}", v.predicate, v.sign))
            .collect(),
        log.escalations
            .iter()
            .map(|e| format!("{:?}", e.source.predicate))
            .collect(),
    )
}

fn both<T: geom_brep::ScalarLanes>(c: &Curve3<T>, run: (T, T), s: &Surface<T>, b: Band) -> [[Log; 2]; 2] {
    [true, false].map(|main| {
        R11260_AS_MAIN.with(|m| m.set(main));
        geom_brep::curve_face::pose::R11260_OLD_MEETS.with(|m| m.set(std::env::var("OLD_MEETS").is_ok()));
        let span = Span::new(c, run);
        let out = [
            logged(|| name(&pose(&span, s, b)).into()),
            logged(|| match cross(&span, s, b) {
                Ok(f) => format!("{} {}", name::<T, ()>(&Ok(f.pose)), f.meetings.len()),
                Err(r) => format!("refused, found {}", r.found.len()),
            }),
        ];
        R11260_AS_MAIN.with(|m| m.set(false));
        out
    })
}

/// A quarter of the unit circle centred at height `d`, from the plane `y = d + off` up.
fn quarter<T: geom_brep::ScalarLanes>(d: T, off: T) -> (Curve3<T>, Surface<T>) {
    let z = T::zero();
    (
        Curve3::circle(
            Point3::new(z, d, z),
            Vec3::unit_z(),
            geom_core::Size::fixture(T::one()),
            Vec3::unit_x(),
        ),
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(z, d + off, z),
                Vec3::unit_y(),
                Vec3::unit_x(),
            ),
        },
    )
}

pub fn run() {
    let b = band(1e-9);
    let q = core::f64::consts::FRAC_PI_2;
    for (what, off) in [("on", 0.0), ("0.5eps", 0.5e-9), ("-0.5eps", -0.5e-9), ("3eps", 3e-9), ("-3eps", -3e-9), ("crosses", 0.5)] {
        let (c, s) = quarter(0.7, off);
        println!("f64 {what}: {:#?}", both(&c, (0.0, q), &s, b));
        let (c, s) = quarter(Interval::from_bounds(0.7 - 1e-6, 0.7 + 1e-6), Interval::from_f64(off));
        println!("box {what}: {:#?}", both(&c, (Interval::zero(), Interval::from_f64(q)), &s, b));
        let (r, _) = with_session(SymBudget { max_terms: 4096, max_degree: 128 }, || {
            let p = ParamSymbol::new(test_utils::symbol_id("d"));
            let (lo, hi) = (0.7 - 1e-6, 0.7 + 1e-6);
            let d = Sym::param_over(p, Interval::from_bounds(lo, hi), lo, hi);
            let (c, s) = quarter(d, Sym::from_f64(off));
            both(&c, (Sym::zero(), Sym::from_f64(q)), &s, b)
        });
        println!("sym {what}: {r:#?}");
    }
}

/// An arc whose start is on the plane at every member, as an expression of the
/// parameter: which of the bare pose and the crossing reading a box closes, main | head.
pub fn sym() {
    type S = Sym<Interval>;
    let b = band(1e-9);
    let k = S::from_f64;
    for half in [1e-6, 1e-5, 3e-5, 1e-4, 3e-4] {
        for case in ["radius", "radius, both ends", "start turned", "end turned", "plane leans about start", "radius and start turned", "touch at the middle", "touch at the middle, radius and lean", "moved"] {
            for (a0, a1) in [(0.6, 1.4), (0.6, 2.9), (0.3, 1.5), (-0.4, 0.9), (1.0, 5.0)] {
                let (r, _) = with_session(SymBudget { max_terms: 4096, max_degree: 128 }, || {
                    let p = |n: &'static str, at: f64| S::param_over(ParamSymbol::new(test_utils::symbol_id(n)), Interval::from_bounds(at - half, at + half), at - half, at + half);
                    let (r, q) = (p("r", 1.3), p("q", 0.0));
                    let rad = if case.contains("radius") { r } else { k(1.3) };
                    let c = Point3::new(k(0.2), k(0.1) + if case == "moved" { q } else { k(0.0) }, k(0.4));
                    let circle = Curve3::circle(c, Vec3::unit_z(), geom_core::Size::fixture(rad), Vec3::unit_x());
                    let mut run = (k(a0), k(a1));
                    if case.contains("start turned") { run.0 = run.0 + q; }
                    if case == "end turned" { run.1 = run.1 + q; }
                    if case == "radius, both ends" { run.1 = S::pi() - run.0; }
                    let mut n = Vec3::unit_y();
                    if case.contains("lean") { n = Vec3::new(q.sin(), q.cos(), k(0.0)); }
                    let mut at = circle.eval(run.0);
                    if case.contains("touch") { let m = (run.0 + run.1) * k(0.5) + if case.contains("lean") { q } else { k(0.0) }; n = Vec3::new(m.cos(), m.sin(), k(0.0)); at = c + n * rad; }
                    let plane = Surface::Plane { frame: geom::Frame::new(at, n, Vec3::unit_z()) };
                    both(&circle, run, &plane, b)
                });
                let short = |l: &Log| format!("{} open {}", l.0, l.2.len());
                let flag = if (r[0][0].2.len(), r[0][1].2.len()) != (r[1][0].2.len(), r[1][1].2.len()) || r[0][1].0 != r[1][1].0 { "  <<<" } else { "" };
                println!("{half:e} {case} {a0}..{a1}: pose {} | {}; cross {} | {}{flag}", short(&r[0][0]), short(&r[1][0]), short(&r[0][1]), short(&r[1][1]));
            }
        }
    }
}
