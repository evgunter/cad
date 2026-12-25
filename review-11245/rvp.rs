//! Review of PR 11245: enclosure and dual bodies whose weights are points.
#![allow(clippy::print_stdout, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::sym::with_session;
use geom_core::{Bounds, Dual64, Interval, Point2, Point3, Real, Sym, SymBudget, Tol};
use profile::{SketchPlane, test_support::bulge_loop};

macro_rules! held {
    ($t:ty, $name:expr, $b0:expr, $b1:expr, $deg:expr) => {{
        let tol = Tol::witness();
        let sec = |b: f64| {
            let p = |x: f64, y: f64| Point2::new(x, y);
            vec![bulge_loop::<f64>(vec![(p(-1.0, -1.0), 0.0), (p(1.0, -1.0), b), (p(1.0, 1.0), 0.0), (p(-1.0, 1.0), 0.0)])]
        };
        let at = |z: f64| SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
        let (mut s, mut p) = (vec![sec($b0), sec($b1)], vec![at(0.0), at(1.0)]);
        if $deg > 1 { s.push(sec($b0)); p.push(at(2.0)); }
        match sweep::test_support::f64_body_held_as_points::<$t>(&s, &p, $deg, tol) {
            Err(e) => println!("{} {} {} {}: REFUSED {}", $name, $b0, $b1, $deg, format!("{e}").chars().take(160).collect::<String>()),
            Ok(l) => match topo::finish(topo::Built::of(topo::Body::clone(&l.body)), tol) {
                Err(e) => println!("{} {} {} {}: finish {}", $name, $b0, $b1, $deg, format!("{e}").chars().take(160).collect::<String>()),
                Ok(b) => match topo::mass_properties(&b, tol, topo::test_support::pinned_resolution(tol)) {
                    Err(e) => println!("{}: volume {}", $name, format!("{e}").chars().take(160).collect::<String>()),
                    Ok(m) => {
                        let v = m.enclosure.volume_bracket().ends().unwrap();
                        println!("{} {} {} {}: {:?} {:?} {:?}", $name, $b0, $b1, $deg, v.lo(), v.hi(), m.enclosure.area_pad);
                    }
                },
            },
        }
    }};
}

fn dual(b0: f64, b1: f64) {
    let c = Dual64::constant;
    let sec = |b: Dual64| {
        let p = |x: f64, y: f64| Point2::new(c(x), c(y));
        vec![bulge_loop(vec![(p(-1.0, -1.0), c(0.0)), (p(1.0, -1.0), b), (p(1.0, 1.0), c(0.0)), (p(-1.0, 1.0), c(0.0))])]
    };
    let places = [SketchPlane::xy(), SketchPlane::xy_at(Point3::new(c(0.0), c(0.0), <Dual64 as Real>::one()))];
    let l = sweep::loft_body::<Dual64>(&[sec(Dual64::variable(b0)), sec(c(b1))], &places, &sweep::LoftMatch::InOrder, 1, Tol::witness());
    match l {
        Err(e) => println!("dual {b0} {b1}: REFUSED {}", format!("{e}").chars().take(200).collect::<String>()),
        Ok(l) => {
            // Every number the body holds, in its own rendering.
            let text = format!("{:?}", topo::Body::clone(&l.body));
            let h = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
            println!("dual {b0} {b1}: built, {} bytes, hash {h:x}", text.len());
        }
    }
}

fn main() {
    for (b0, b1, d) in [(0.4, 0.4, 1), (0.4, 0.3, 1), (1.0, 0.9, 1), (0.4, 0.5, 2)] {
        held!(Interval, "Interval", b0, b1, d);
        with_session(SymBudget { max_terms: 4096, max_degree: 128 }, || held!(Sym<Interval>, "Sym<Interval>", b0, b1, d));
    }
    for (a, b) in [(0.4, 0.4), (0.4, 0.3), (1.0, 0.9)] { dual(a, b); }
}
