//! **An elliptic edge grazing a round wall**: a round post cut aslant carries an
//! ellipse round its slanted cap, and a round bar square to the cap comes up to
//! that ellipse's flat end, from inside the post or from outside it. Past the
//! band the bodies join, meet and cut, and their volumes add up. At the touch
//! every operation refuses at the edge's pierce of the bar's wall.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{corners, extruded, finished};
use topo::{AtRestBody, BooleanError};

const LEAN: f64 = 0.5;
const BAR: f64 = 0.3;

fn plane(at: Point3<f64>, up: Vec3<f64>, x: Vec3<f64>) -> profile::SketchPlane<f64> {
    profile::SketchPlane::from_frame(
        RigidMotion::from_aim_and_reference(
            at,
            UnitVec3::along(up),
            x,
            geom_core::test_support::StandIn::Reading,
            Band::linear(Tol::witness()).unwrap(),
        )
        .unwrap(),
    )
}

fn rod(at: Point3<f64>, up: Vec3<f64>, x: Vec3<f64>, r: f64, long: f64) -> AtRestBody<f64> {
    let halves = corners(&[(r, 0.0), (-r, 0.0)]).into_iter();
    let ring = bulge_loop(halves.map(|(p, _)| (p, 1.0)).collect());
    let tol = Tol::witness();
    finished(
        "rod",
        extruded(plane(at, up, x), vec![ring], long, tol),
        tol,
    )
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume
}

/// The post cut aslant, and the bar whose wall stands `off` ε past the cap's
/// ellipse at the end of its long axis: at its high end, or at its low one.
fn post_and_bar(high: bool, off: f64) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let tol = Tol::witness();
    let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
    let up = z * LEAN.cos() - x * LEAN.sin();
    let along = x * LEAN.cos() + z * LEAN.sin();
    let middle = Point3::new(0.0, 0.0, 1.5);
    let square = corners(&[(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)]);
    let over = extruded(plane(middle, up, along), vec![bulge_loop(square)], 5.0, tol);
    let post = topo::subtract(
        &rod(Point3::origin(), z, x, 1.0, 3.0),
        &finished("the post's upper part", over, tol),
        tol,
    );
    let post = post.unwrap().body().unwrap().body.clone();
    let side = if high { 1.0 } else { -1.0 };
    let axis = middle + along * (side * (1.0 / LEAN.cos() - BAR + off * tol.eps()));
    (post, rod(axis - up * 0.6, up, along, BAR, 1.2))
}

#[test]
fn a_bar_clear_of_the_touch_combines_and_the_volumes_add_up() {
    let tol = Tol::witness();
    for high in [true, false] {
        for off in [20.0, -20.0] {
            let (post, bar) = post_and_bar(high, off);
            let read = [
                topo::union(&post, &bar, tol),
                topo::intersect(&post, &bar, tol),
                topo::subtract(&post, &bar, tol),
            ]
            .map(|made| {
                let made = made.unwrap_or_else(|e| panic!("high {high}, {off} ε: {e}"));
                let body = &made.body().unwrap().body;
                topo::validate_geometric(body, tol).unwrap();
                volume(body)
            });
            let [joined, met, cut] = read;
            let close = |a: f64, b: f64| (a - b).abs() < 1e-8;
            assert!(close(joined + met, volume(&post) + volume(&bar)), "{off}");
            assert!(close(cut + met, volume(&post)), "high {high}, {off} ε");
        }
    }
}

#[test]
fn a_bar_at_the_touch_refuses_at_the_edges_pierce() {
    let tol = Tol::witness();
    for high in [true, false] {
        for off in [0.0, 0.5, -0.5, 0.9] {
            let (post, bar) = post_and_bar(high, off);
            for made in [
                topo::union(&post, &bar, tol),
                topo::intersect(&post, &bar, tol),
                topo::subtract(&post, &bar, tol),
            ] {
                let Err(refused) = made else {
                    panic!("high {high}, {off} ε: built");
                };
                assert!(
                    matches!(refused, BooleanError::CurvedPierceUnsupported { .. }),
                    "high {high}, {off} ε: {refused}"
                );
            }
        }
    }
}
