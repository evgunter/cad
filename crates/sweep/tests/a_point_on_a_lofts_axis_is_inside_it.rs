//! **A point inside a loft reads inside it, wherever its rays meet the
//! walls.** From the axis of a loft, a ray in one of its symmetry planes
//! meets two walls on the edge they share, and the reading of a line
//! against a wall's own side leaves that crossing unread there
//! (`geom_brep::curve_face`). `point_in_solid` passes over an unread
//! stretch only where it proves that the face is nowhere near it, so what
//! it is told of where the stretch stands is part of its answer. Read
//! wrong, the point is outside, and a ball inside the loft is added to it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use sweep::test_support::{ball_poled_z, finished, lofted_cylinder, stacked_at};
use topo::{AtRestBody, Body, BooleanResult, SolidContainment};

/// Squares of half-width 1, 1.2 and 1 at `z` 0, 1 and 2, lofted at
/// degree 2.
fn barrel(t: Tol) -> Body<f64> {
    let sections: Vec<_> = [1.0, 1.2, 1.0]
        .iter()
        .map(|w| {
            let corner = |x: f64, y: f64| (Point2::new(w * x, w * y), 0.0);
            vec![profile::test_support::bulge_loop(vec![
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ])]
        })
        .collect();
    sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        t,
    )
    .unwrap()
    .body
    .into_body()
}

/// Whether the closed form holds `p`, `None` within a hundredth of a
/// boundary.
type Holds = fn([f64; 3]) -> Option<bool>;

fn past(depth: f64) -> Option<bool> {
    (depth.abs() > 0.01).then_some(depth > 0.0)
}

fn cylinder_holds([x, y, z]: [f64; 3]) -> Option<bool> {
    past((1.0 - x.hypot(y)).min(z).min(2.0 - z))
}

fn barrel_holds([x, y, z]: [f64; 3]) -> Option<bool> {
    let w = 1.2 - 0.2 * (z - 1.0).powi(2);
    past((w - x.abs()).min(w - y.abs()).min(z).min(2.0 - z))
}

/// Every point of `points`, against the closed form: the lofted cylinder
/// and the square barrel, as built and turned and moved.
fn agree(points: &[[f64; 3]]) {
    let t = Tol::witness();
    let band = Band::linear(t).unwrap();
    let axis = UnitVec3::new(
        Vec3::new(0.3, -0.5, 0.8),
        geom_core::test_support::StandIn::Reading,
        band,
    )
    .unwrap();
    let turn = RigidMotion::rotation(axis, 0.7).unwrap();
    let shift = RigidMotion::translation(Vec3::new(3.1, -2.7, 5.3)).unwrap();
    let lofts: [(&str, Body<f64>, Holds); 2] = [
        ("cylinder", lofted_cylinder(2.0, t), cylinder_holds),
        ("barrel", barrel(t), barrel_holds),
    ];
    for (name, built, holds) in lofts {
        let turned = topo::transform_rigid(&built, &turn).unwrap();
        let moved = topo::transform_rigid(&turned, &shift).unwrap();
        for (pose, body) in [("as built", built), ("moved", moved)] {
            let body = finished(name, body, t);
            let mut asked = 0;
            for &p in points {
                let Some(inside) = holds(p) else { continue };
                let mut q = Point3::new(p[0], p[1], p[2]);
                if pose == "moved" {
                    q = shift.transform_point(turn.transform_point(q));
                }
                let want = if inside {
                    SolidContainment::In
                } else {
                    SolidContainment::Out
                };
                match topo::point_in_solid(&body, q, band, t) {
                    Ok(got) => assert_eq!(got, want, "{name} {pose}: {p:?}"),
                    Err(e) => panic!("{name} {pose}: {p:?}: {e:?}"),
                }
                asked += 1;
            }
            assert!(asked * 2 > points.len(), "{name}: {asked} points asked");
        }
    }
}

/// The lofted cylinder's middle alone: the one row here in the fast set.
#[test]
fn the_middle_of_a_lofted_cylinder_reads_inside() {
    let t = Tol::witness();
    let band = Band::linear(t).unwrap();
    let body = lofted_cylinder(2.0, t);
    let got = topo::point_in_solid(&body, Point3::new(0.0, 0.0, 1.0), band, t);
    assert!(matches!(got, Ok(SolidContainment::In)), "{got:?}");
}

/// **A point within ε of a wall is on it or refused, never on a side**: on
/// a wall's middle line, off it, and on the joint of two walls, so the
/// unread stretch a ray has at its own start is no crossing lost. Past the
/// band it reads the side it is on, and in the band's gap never the other.
#[test]
fn a_point_beside_a_lofted_wall_is_never_on_the_wrong_side() {
    let t = Tol::witness();
    let e = t.eps();
    let band = Band::linear(t).unwrap();
    let body = finished("the lofted cylinder", lofted_cylinder(2.0, t), t);
    for turn in [0.0, 0.3, FRAC_PI_4, FRAC_PI_2, 2.0, PI, 1.5 * PI] {
        let (s, c) = turn.sin_cos();
        for z in [0.25, 1.0, 1.7] {
            for off in [
                0.0, 0.3, -0.3, 0.9, -0.9, 2.0, -2.0, 6.0, -6.0, 20.0, -20.0, 200.0, -200.0,
            ] {
                let r = 1.0 + off * e;
                let got = topo::point_in_solid(&body, Point3::new(r * c, r * s, z), band, t);
                let side = if off < 0.0 {
                    SolidContainment::In
                } else {
                    SolidContainment::Out
                };
                let said = format!("{off} ε off the wall at {turn} rad, z {z}: {got:?}");
                match got {
                    Ok(SolidContainment::OnBoundary) => assert!(off.abs() < 10.0, "{said}"),
                    Ok(got) => assert!(off.abs() > 1.0 && got == side, "{said}"),
                    Err(_) => assert!(off.abs() < 20.0, "{said}"),
                }
            }
        }
    }
}

/// Points about the axis in the planes of the joints, in the planes of the
/// walls' middle lines and between them, on each plane and to both sides of
/// it, inside the walls and outside; and the axis more finely.
#[test]
fn points_about_a_lofts_axis_read_by_the_closed_form() {
    let e = Tol::witness().eps();
    let mut points = Vec::new();
    for z in [0.1, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.9] {
        for kx in [-30.0, -3.0, -2.0, -1.0, -0.5, 0.0, 0.5, 1.0, 2.0, 3.0, 30.0] {
            for ky in [0.0, 0.5, 1.0, 2.0, 3.0, 30.0] {
                points.push([kx * e, ky * e, z]);
            }
        }
    }
    for k in [-30.0, -3.0, -1.0, 1.0, 3.0, 30.0] {
        points.push([0.0, 0.0, 1.0 + k * e]);
    }
    for turn in 0..16 {
        let (s, c) = (f64::from(turn) * PI / 8.0).sin_cos();
        for r in [0.2, 0.5, 0.9, 0.98, 1.02, 1.15, 1.5, 3.0] {
            for z in [0.25, 1.0, 1.4] {
                for off in [0.0, 1.0, -30.0].map(|k| k * e) {
                    points.push([r * c - off * s, r * s + off * c, z]);
                }
            }
        }
    }
    agree(&points);
}

fn cylinder_and_ball(r: f64, z: f64) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let t = Tol::witness();
    (
        finished("the lofted cylinder", lofted_cylinder(2.0, t), t),
        finished("the ball", ball_poled_z(r, Vec3::new(0.0, 0.0, z), t), t),
    )
}

/// The solids, shells and faces of a result; none of an empty one.
fn counts(r: Result<BooleanResult<f64>, topo::BooleanError>) -> [usize; 3] {
    match r.unwrap() {
        BooleanResult::Empty => [0; 3],
        BooleanResult::Body(b) => [
            b.body.solids().count(),
            b.body.shells().count(),
            b.body.faces().count(),
        ],
    }
}

/// **A ball inside a lofted cylinder, on its axis**: absorbed by the union,
/// kept by the meet, a cavity in the cylinder, and nothing left of the ball
/// less the cylinder, in both orders.
#[test]
fn a_ball_on_a_lofted_cylinders_axis_is_absorbed() {
    let t = Tol::witness();
    let (o, b) = cylinder_and_ball(0.25, 1.0);
    let walls = o.faces().count();
    let ball = b.faces().count();
    for (x, y) in [(&o, &b), (&b, &o)] {
        assert_eq!(counts(topo::union(x, y, t)), [1, 1, walls], "the union");
        assert_eq!(counts(topo::intersect(x, y, t)), [1, 1, ball], "the meet");
    }
    assert_eq!(counts(topo::subtract(&o, &b, t)), [1, 2, walls + ball]);
    assert_eq!(counts(topo::subtract(&b, &o, t)), [0; 3]);
}

/// **A ball about the centre of a lofted cylinder's cap cuts it through
/// every wall**: one solid of one shell, its base, its four walls and the
/// ball's. Its volume is
/// `a_lofted_cylinder_less_a_ball_holds_its_volume`'s.
#[test]
fn a_ball_about_a_lofted_cylinders_cap_cuts_it() {
    let (o, b) = cylinder_and_ball(1.5, 2.0);
    assert_eq!(counts(topo::subtract(&o, &b, Tol::witness())), [1, 1, 6]);
}
