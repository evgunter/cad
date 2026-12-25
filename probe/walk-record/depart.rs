use geom::{Curve3, Surface};
use geom_brep::curve_face::carrier_distance::{departure, Leaves};
use geom_brep::curve_pair::{Span, SpanEnd};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::{with_session_retry, ParamSymbol, SymBudget, SymRetry, SymRules};
use geom_core::{Band, Interval, Point3, Size, Sym, Tol, Vec3};

fn band() -> Band { Band::linear(Tol::witness()).unwrap() }

#[derive(Clone, Copy, Debug)]
enum Kind { Wall, Tilt }

/// A circle of radius 0.5 about (1,0,0) in the plane x = 1, touching the wall of
/// radius 1 about z at its parameter 0 (the point (1,0,0.5)) and half a turn on.
/// `Wall`: the wall's radius is 1+d. `Tilt`: the circle's plane turns by d about
/// its diameter along z, so its point at 0 stays on the wall.
fn draw<T: geom_brep::ScalarLanes + geom::StoresFoot>(kind: Kind, d: T) -> (Curve3<T>, Surface<T>) {
    let k = T::from_f64;
    let z = T::zero();
    let (tilt, r) = match kind { Kind::Wall => (z, k(1.0) + d), Kind::Tilt => (d, k(1.0)) };
    let (st, ct) = tilt.sin_cos();
    (
        Curve3::circle(Point3::new(k(1.0), z, z), Vec3::new(-ct, st, z), Size::fixture(k(0.5)), Vec3::new(z, z, k(1.0))),
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::new(z, z, k(1.0)), Vec3::new(k(1.0), z, z)),
            radius: geom::Radius::fixture(r, Tol::witness()),
        },
    )
}
type Said = (String, Vec<String>, Vec<String>);
fn read<T: geom_brep::ScalarLanes + geom::StoresFoot>(kind: Kind, d: T, stop: f64) -> Said {
    let (arc, wall) = draw(kind, d);
    let span = Span::new(&arc, (T::from_f64(0.0), T::from_f64(stop)));
    let log = Bracket::open();
    let got = departure(geom_brep::curve_face::CrossRead::Apart, &span, SpanEnd::Start, &wall, band());
    let log: Recorded = log.finish();
    let said = match got {
        Ok(Leaves::Above) => "Above".into(),
        Ok(Leaves::Below) => "Below".into(),
        Ok(Leaves::On) => "On".into(),
        Err(e) => format!("Err {}", format!("{e:?}").chars().take(90).collect::<String>()),
    };
    (said,
     log.verdicts.iter().map(|v| format!("{}={:?}", v.predicate, v.sign)).collect(),
     log.escalations.iter().map(|e| e.predicate().to_string()).collect())
}
fn main() {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    for kind in [Kind::Wall, Kind::Tilt] {
        for h in [1e-8, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2] {
            let iv = read(kind, Interval::from_bounds(-h, h), 1.0);
            let (sy, _) = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
                read(kind, Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-h, h), -h, h), 1.0)
            });
            let nom = read(kind, 0.0, 1.0);
            for (lane, b) in [("Interval", &iv), ("Sym<Interval>", &sy)] {
                println!("{kind:?} h={h:e} {lane}: box {} open={:?} record==nominal's {}", b.0, b.2, b.1 == nom.1);
                if h == 1e-3 { println!("    verdicts {:?}", b.1); }
            }
            if h == 1e-3 { println!("  nominal {:?}", nom); }
            print!("   members:");
            for f in [-1.0, -0.5, 0.0, 0.5, 1.0] { let m = read(kind, f * h, 1.0); print!(" {f:+}:{} {:?};", m.0, m.2); }
            println!();
        }
    }
}
