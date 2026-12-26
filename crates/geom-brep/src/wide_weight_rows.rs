//! **Readers of a spline wall whose weights are intervals, each driven on
//! its own**: what one answers of the wall over a box of its weights holds
//! of every wall of numbers in the box. The wall is a quarter of a unit
//! cylinder, a unit tall, its one weight that is no unit an interval about
//! `cos 45°`, by far less than the band or by a hundredth. A reader may refuse the
//! wide wall, and answers the narrow one.
#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::interval::certification::Certification as _;
use geom_core::scalar_map::Included as _;
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

use crate::curve_face::spline_face::{ClosedIn, SpanCarrier, isolate, settle};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The half widths asked: far inside any band the suite runs at, and past
/// every one.
const HALVES: [f64; 2] = [NARROW, 1e-2];
const NARROW: f64 = 1e-13;

fn at(p: Point3<f64>) -> Point3<Interval> {
    p.map(Interval::point)
}

fn knots(degree: usize) -> Knots<Interval> {
    let ends = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
    Knots::from(KnotVector::clamped(ends, degree).unwrap())
        .map(Interval::point)
        .unwrap()
}

/// The wall at the weight `w`.
fn wall(w: Interval) -> NurbsSurface<Interval> {
    let control = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .into_iter()
        .flat_map(|(x, y)| [0.0, 1.0].map(|z| at(Point3::new(x, y, z))))
        .collect();
    let one = Interval::point(1.0);
    NurbsSurface::new(knots(2), knots(1), control, vec![one, one, w, w, one, one]).unwrap()
}

/// A box of weights, and its ends, the members that are asked.
fn boxes() -> impl Iterator<Item = (f64, Interval, [Interval; 2])> {
    HALVES.into_iter().map(|half| {
        let nominal = core::f64::consts::FRAC_1_SQRT_2;
        let (lo, hi) = (nominal - half, nominal + half);
        let members = [lo, hi].map(Interval::point);
        (half, Interval::from_bounds(lo, hi), members)
    })
}

/// Whether two enclosures of one number can both be right.
fn meet(a: Interval, b: Interval) -> bool {
    a.lo() <= b.hi() && b.lo() <= a.hi()
}

fn meet_at(a: Point3<Interval>, b: Point3<Interval>) -> bool {
    meet(a.x, b.x) && meet(a.y, b.y) && meet(a.z, b.z)
}

/// **A line through the wall meets it once, where each member's does.**
#[test]
fn a_line_through_a_wall_of_interval_weights_meets_it_as_its_members() {
    let line = Curve3::Line(geom::Line {
        origin: Point3::new(0.1, 0.2, 0.4),
        dir: geom_core::UnitVec3::squared(Vec3::new(0.8, 0.6, 0.0)),
    })
    .included();
    let span = (Interval::point(0.0), Interval::point(1.5));
    let carrier = SpanCarrier::of(&line);
    let read = |chart: &NurbsSurface<Interval>| {
        let isolated = isolate(&carrier, span, chart, ClosedIn::of(chart, band()), band())?;
        settle(&line, chart, &isolated, band())
    };
    for (half, wide, members) in boxes() {
        let got = match read(&wall(wide)) {
            Ok(got) => got,
            Err(why) => {
                assert!(half > NARROW, "half {half:e}: {why:?}");
                continue;
            }
        };
        assert_eq!(got.len(), 1, "half {half:e}: {got:?}");
        for w in members {
            let one = read(&wall(w)).unwrap();
            assert_eq!(one.len(), 1, "a member: {one:?}");
            // Each is stored as a place, on its wall within the band.
            let apart = got[0].point.distance(one[0].point);
            assert!(
                apart.lo() <= 4.0 * half + 2.0 * band().escalate(),
                "half {half:e}: {got:?} against {one:?}"
            );
        }
    }
}

/// **A point is on the wall only where it is on every member's, and off it
/// only where it is off every one's.** The points stand on the nominal
/// wall and a tenth off it on either side.
#[test]
fn a_point_against_a_wall_of_interval_weights_reads_as_its_members() {
    let nominal = wall(Interval::point(core::f64::consts::FRAC_1_SQRT_2));
    let read = |w: Interval, p| {
        let got = crate::pcurve_cache::read_point_incidence(
            p,
            &Surface::Nurbs(std::sync::Arc::new(wall(w))),
            band(),
        );
        match got {
            Ok(()) => Some(true),
            Err(e) => match crate::pcurve_cache::IncidenceRead::of(&e) {
                Some(crate::pcurve_cache::IncidenceRead::Off(_)) => Some(false),
                _ => None,
            },
        }
    };
    let foot = nominal.point_eval(0.4, 0.3);
    let out = Vec3::new(foot.x, foot.y, Interval::point(0.0));
    for (half, wide, members) in boxes() {
        for off in [0.0, 0.1, -0.1] {
            // A point the wide wall reaches is left unread after the walk's
            // whole work: it is asked of the narrow one.
            if half > NARROW && off == 0.0 {
                continue;
            }
            let p = foot + out * Interval::point(off);
            let got = read(wide, p);
            if half <= NARROW {
                assert_eq!(got, Some(off == 0.0), "half {half:e}, off {off:e}");
            }
            if got.is_some() {
                for w in members {
                    assert_eq!(read(w, p), got, "half {half:e}, off {off:e} at {w:?}");
                }
            }
        }
    }
}

/// **A foot on the wall is as far as its members' are**, asked of the
/// narrow wall: one wider than the search's floor spends the search's work
/// and refuses by its budget.
#[test]
fn a_foot_on_a_wall_of_interval_weights_holds_its_members() {
    let p = at(Point3::new(0.75, 0.7, 0.35));
    let feet = |w: Interval| {
        let row = crate::carrier_image::WallFoot::Image;
        wall(w)
            .invert_within(p, 0.2, crate::carrier_image::wall_foot(band(), row))
            .unwrap()
    };
    for (_, wide, members) in boxes().filter(|b| b.0 <= NARROW) {
        let got = feet(wide);
        assert!(got.feet.len() == 1 && got.unsettled.is_empty(), "{got:?}");
        for w in members {
            let one = feet(w);
            assert_eq!(one.feet.len(), 1, "a member: {one:?}");
            // The foot's place is its own, so what is compared is the two
            // least distances, each off by no more than the band.
            let near = |f: &geom::SurfaceProjection<Interval>| {
                f.distance.lo() <= one.feet[0].distance.hi() + band().escalate()
                    && one.feet[0].distance.lo() <= f.distance.hi() + band().escalate()
            };
            assert!(
                got.feet.iter().any(near),
                "at {w:?}: {got:?} against {one:?}"
            );
        }
    }
}

/// **A section carrier of interval weights states no larger a crossing
/// angle than its members do**: the ellipse a tilted plane cuts from the
/// cylinder.
#[test]
fn a_section_carrier_of_interval_weights_bounds_its_members() {
    let slope = 0.7;
    let frame = |axis| geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, Vec3::new(0.0, 1.0, 0.0));
    let size = (1.0_f64 + slope * slope).sqrt();
    let cut = Surface::Plane {
        frame: frame(Vec3::new(-slope / size, 0.0, 1.0 / size)),
    }
    .included();
    let cylinder = Surface::Cylinder {
        frame: frame(Vec3::unit_z()),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    }
    .included();
    let read = |w: Interval| {
        let control = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .map(|(x, y)| at(Point3::new(x, y, slope * x)))
            .to_vec();
        let one = Interval::point(1.0);
        let carrier = NurbsCurve3::new(knots(2), control, vec![one, w, one]).unwrap();
        crate::intersect::tube_bounds(
            &carrier,
            (Interval::point(0.0), one),
            &cut,
            &cylinder,
            band(),
        )
    };
    for (half, wide, members) in boxes() {
        let got = match read(wide) {
            Ok(got) => got,
            Err(why) => {
                assert!(half > NARROW, "half {half:e}: {why:?}");
                continue;
            }
        };
        for w in members {
            let one = read(w).unwrap();
            assert!(
                got.sin_floor <= one.sin_floor,
                "half {half:e} at {w:?}: {got:?} against {one:?}"
            );
        }
    }
}

/// **A wall's points hold its members'** wherever it is evaluated.
#[test]
fn a_wall_of_interval_weights_holds_its_members_points() {
    for (_, wide, members) in boxes() {
        for k in 0..=8 {
            let u = f64::from(k) / 8.0;
            let got = wall(wide).point_eval(u, 0.5);
            for w in members {
                assert!(meet_at(got, wall(w).point_eval(u, 0.5)), "at {u}");
            }
        }
    }
}
