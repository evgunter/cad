//! **An elliptic cylinder and a sphere or a torus on the section value**: the
//! pair is marched whole over the bounded side's ball, and every meeting that
//! the wall's rulings have with a sphere lies on a carried loop.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::Surface;
use geom_brep::{CarriedSection, ComponentShape, SectionRead, SsiLane};
use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A post of semi-axes 0.5 and 0.3, leaning.
fn post() -> Surface<f64> {
    Surface::EllipticCylinder {
        frame: geom::Frame::new(
            Point3::new(0.05, -0.02, 0.1),
            Vec3::new(0.3, 0.1, 1.0),
            Vec3::new(1.0, 0.4, 0.0),
        ),
        section: geom::SectionAxes::fixture(0.5, 0.3, Tol::witness()),
    }
}

fn ball(at: Point3<f64>, r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(at, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, Tol::witness()),
    }
}

fn carried(a: &Surface<f64>, b: &Surface<f64>, what: &str) -> CarriedSection<f64> {
    let section = match geom_brep::pair_section(a, b, None, None::<geom_core::NoLane>, band()) {
        Ok(SectionRead::Built(section)) => section,
        other => panic!("{what}: {other:?}"),
    };
    section
        .carry(Some(SsiLane::marched()), band())
        .unwrap_or_else(|e| panic!("{what}: carries: {e:?}"))
}

/// The points of the carried loops, `n` of each, checked on both walls to
/// their pads.
fn traced(
    section: &CarriedSection<f64>,
    walls: [&Surface<f64>; 2],
    what: &str,
) -> Vec<Point3<f64>> {
    let mut points = Vec::new();
    for c in section.components() {
        assert_eq!(c.shape, ComponentShape::Loop, "{what}");
        let (from, to) = c.span();
        for k in 0..2000 {
            let p = c.carrier().eval(from + (to - from) * f64::from(k) / 2000.0);
            for s in walls {
                let off = geom_brep::implicit_residual(s, p).abs();
                assert!(off <= c.pad, "{what}: {p:?} is {off:e} off {s:?}");
            }
            points.push(p);
        }
    }
    points
}

/// **Every meeting of a ruling with a ball is on a carried loop**: a ball the
/// post passes through, in two loops; one let into its flat side and one into
/// its sharp end, in one; and one wider than the post is thin, set across its
/// middle, which the flat sides cut and the sharp ends clear, in two.
///
/// Mutants, each red: the wall's enclosure less its other semi-axis, its path
/// series' two slopes exchanged, and a ball short of the sphere marched over.
#[test]
fn a_ball_across_an_elliptic_wall_is_carried_whole() {
    let post = post();
    let Surface::EllipticCylinder { frame, .. } = post else {
        panic!("elliptic")
    };
    let at = |x: f64, y: f64| frame.origin() + frame.u_ref() * x + frame.v_ref() * y;
    for (what, centre, r, loops) in [
        ("a ball round the post", at(0.05, 0.1), 0.9, 2),
        ("a ball in the flat side", at(0.1, 0.35), 0.2, 1),
        ("a ball in the sharp end", at(0.55, 0.02), 0.15, 1),
        ("a ball across the middle", at(0.0, 0.0), 0.4, 2),
    ] {
        let ball = ball(centre, r);
        for (a, b) in [(&post, &ball), (&ball, &post)] {
            let carried = carried(a, b, what);
            assert_eq!(carried.components().len(), loops, "{what}");
            let points = traced(&carried, [a, b], what);
            let mut met = 0;
            for k in 0..720 {
                let u = TAU * f64::from(k) / 720.0;
                let on = post.eval(u, 0.0);
                let along = (centre - on).dot(frame.axis());
                let off = (centre - on - frame.axis() * along).norm();
                if off > r * 0.999 {
                    continue;
                }
                met += 1;
                for side in [1.0, -1.0] {
                    let p = on + frame.axis() * (along + side * (r * r - off * off).sqrt());
                    let near = points
                        .iter()
                        .map(|q| q.distance(p))
                        .fold(f64::INFINITY, f64::min);
                    assert!(near < 5e-3, "{what}: {p:?} is {near} off every loop");
                }
            }
            assert!(met > 20, "{what}: {met} rulings meet it");
        }
    }
}

/// **An angle on a slender wall is levered at its lesser semi-axis**, however
/// wide the wall is, where that is less than the ball's radius or the tube's.
///
/// Mutant, red: the arm of the greater semi-axis.
#[test]
fn a_slender_walls_arm_against_a_ball() {
    let Surface::EllipticCylinder { frame, .. } = post() else {
        panic!("elliptic")
    };
    let slender = Surface::EllipticCylinder {
        frame,
        section: geom::SectionAxes::fixture(1.0, 0.05, Tol::witness()),
    };
    for (r, arm) in [(0.4, 0.05), (0.02, 0.02)] {
        let ball = ball(frame.origin() + frame.u_ref() * 0.3, r);
        for (a, b) in [(&slender, &ball), (&ball, &slender)] {
            let read = geom_brep::pair_section(a, b, None, None::<geom_core::NoLane>, band());
            let Ok(SectionRead::Built(section)) = read else {
                panic!("{r}: built")
            };
            assert_eq!(section.lever().length(), arm, "{r}");
        }
    }
}

/// **A ring whose tube runs through the post** meets it where the tube goes in
/// and where it comes out, in one loop each.
#[test]
fn a_ring_through_an_elliptic_wall_is_carried() {
    let post = post();
    let ring = Surface::Torus {
        frame: geom::Frame::new(
            Point3::new(1.2, 0.0, 0.1),
            Vec3::new(0.1, 0.2, 1.0),
            Vec3::unit_x(),
        ),
        ring: geom::RingTorus::fixture(1.2, 0.1, Tol::witness()),
    };
    let carried = carried(&post, &ring, "a ring");
    assert_eq!(carried.components().len(), 2);
    let _ = traced(&carried, [&post, &ring], "a ring");
}

/// **A ball that touches the wall is not told a section it has not**: from
/// outside at the flat side and at the sharp end, and from inside. A tenth of a
/// millimetre clear it has none, as deep in it has one loop, and touching it
/// refuses.
#[test]
fn a_ball_that_touches_an_elliptic_wall_refuses() {
    let post = post();
    let Surface::EllipticCylinder { frame, section } = post else {
        panic!("elliptic")
    };
    let (r, u, v) = (0.1, frame.u_ref(), frame.v_ref());
    for (what, way, off, out) in [
        ("flat", v, section.semi_v() + r, 1.0),
        ("sharp", u, section.semi_u() + r, 1.0),
        ("inside", v, section.semi_v() - r, -1.0),
    ] {
        let read = |gap: f64| {
            let ball = ball(frame.origin() + way * (off + out * gap), r);
            let read =
                geom_brep::pair_section(&post, &ball, None, None::<geom_core::NoLane>, band());
            let Ok(SectionRead::Built(section)) = read else {
                panic!("{what}: built")
            };
            let carried = section.carry(Some(SsiLane::marched()), band());
            carried.map(|c| c.components().len()).ok()
        };
        assert_eq!(read(1e-4), Some(0), "{what}: clear");
        assert_eq!(read(-1e-4), Some(1), "{what}: let in");
        assert_eq!(read(0.0), None, "{what}: touching");
    }
}
