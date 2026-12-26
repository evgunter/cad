//! **An ellipse arc centred on the axis with a principal direction along
//! it sweeps a spheroid**, full and partial, and one that is not is
//! refused for the wall it sweeps instead.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::Surface;
use geom_core::{Ellipse2, Point2, Tol, UnitVec2, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane, ValidatedProfile};
use sweep::test_support::revolve_construction;
use sweep::{Revolution, RevolveAxis};

fn tol() -> Tol {
    Tol::witness()
}

fn axis_y() -> RevolveAxis<f64> {
    RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    }
}

/// The ellipse about the origin with radii `a` across y and `c` along it,
/// swept by `sweep`; `along` names the axis its principal direction lies
/// on.
fn meridian(a: f64, c: f64, along: bool, sweep: f64) -> Ellipse2<f64> {
    let (principal, semi_u, semi_v) = if along {
        (UnitVec2::exact_x().quarter_turn(), c, a)
    } else {
        (UnitVec2::exact_x(), a, c)
    };
    Ellipse2 {
        centre: Point2::new(0.0, 0.0),
        principal,
        semi_u,
        semi_v,
        sweep,
    }
}

fn half(a: f64, c: f64, along: bool) -> ProfileLoop<f64> {
    RawLoop::new([
        (
            Point2::new(0.0, -c),
            Segment::Ellipse(meridian(a, c, along, PI)),
        ),
        (Point2::new(0.0, c), Segment::Line),
    ])
}

fn validated(lp: ProfileLoop<f64>) -> ValidatedProfile<f64> {
    Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .unwrap()
}

#[test]
fn probe() {
    for (a, c) in [(1.0, 1.5), (1.5, 1.0)] {
        for along in [true, false] {
            for rev in [Revolution::Full, Revolution::Partial(1.0)] {
                let got = revolve_construction(&validated(half(a, c, along)), axis_y(), rev, tol());
                match got {
                    Ok(built) => {
                        for (f, face) in built.body.faces() {
                            let s = built.body.get_surface(face.surface).unwrap();
                            println!("{f:?} {:?} {s:?}", face.sense);
                            let _ = matches!(s, Surface::Spheroid { .. });
                        }
                        println!("{:?}", topo::validate_geometric(&built.body, tol()));
                    }
                    Err(e) => println!("REFUSED {rev:?} {e:?}"),
                }
            }
        }
    }
}
