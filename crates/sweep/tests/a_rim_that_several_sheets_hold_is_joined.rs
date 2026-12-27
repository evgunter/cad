//! **A solid that stands on a circle which several sheets of the other hold is
//! joined to it in every operation.** A cylinder has a ring cut from under its
//! top, whose apex runs a circle in that top: the top is parted there and the
//! ring's two cones meet there. A half ball stands on that circle.
//!
//! **And one that is cut by the wall that two solids of the other share** reads
//! which side of the one solid's wall it is on, since both sides are in material.
//!
//! The ball's wall reads what the cylinder holds above the circle, and its
//! flat face what it holds beside it, off all four sheets.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{brick, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanOp, BooleanResult};

// Gated to the reader and to its two callers.
test_utils::gated_to![
    "crates/topo/src/boolean/join.rs",
    "crates/topo/src/boolean/shell_witness.rs",
    "crates/topo/src/link.rs",
];

fn tol() -> Tol {
    Tol::witness()
}

/// `profile`, its corners each with the bulge of the side that leaves it, a
/// full turn about the `y` axis.
fn turned(name: &str, profile: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let at = |&(x, y, bulge)| (Point2::new(x, y), bulge);
    let body = revolved_about_y(profile.iter().map(at).collect(), Revolution::Full, tol());
    finished(name, body, tol())
}

fn op(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<f64, BooleanError> {
    let out = topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol())?;
    let BooleanResult::Body(out) = out else {
        return Ok(0.0);
    };
    let valid = topo::validate_pseudomanifold(&out.body, out.contacts(), tol());
    assert!(valid.is_ok(), "{op:?}: {valid:?}");
    let mass = topo::mass_properties_structural(&out.body, tol()).unwrap();
    Ok(mass.volume)
}

/// The ring under `y = 0`, its apex on the unit circle there.
fn ring() -> AtRestBody<f64> {
    turned(
        "the ring",
        &[(1.0, 0.0, 0.0), (0.7, -0.5, 0.0), (1.3, -0.5, 0.0)],
    )
}

/// The ring's section, a triangle of area 0.15 about `x = 1`.
const RING: f64 = 0.3 * PI;

/// The half of the unit ball over `y = 0`, its pole on the axis.
fn dome() -> AtRestBody<f64> {
    let quarter = core::f64::consts::FRAC_PI_8.tan();
    turned(
        "the half ball",
        &[(0.0, 0.0, 0.0), (1.0, 0.0, quarter), (0.0, 1.0, 0.0)],
    )
}

/// Red where a circle that more than one sheet holds is left unread.
#[test]
fn a_dome_on_a_rings_apex_circle_builds_in_every_operation() {
    let cylinder = turned(
        "the cylinder",
        &[
            (0.0, -1.0, 0.0),
            (2.0, -1.0, 0.0),
            (2.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
        ],
    );
    let block = brick::<f64>((-2.0, 2.0), (-1.0, 0.0), (-2.0, 2.0), tol());
    let block = finished("the block", block, tol());
    let dome = dome();
    let half = 2.0 * PI / 3.0;
    for (name, whole, base) in [("cylinder", 4.0 * PI, &cylinder), ("block", 16.0, &block)] {
        let cut = topo::subtract(base, &ring(), tol()).unwrap();
        let grooved = &cut.body().unwrap().body;
        let v = whole - RING;
        for (what, a, b, verb, want) in [
            ("union", grooved, &dome, BooleanOp::Union, v + half),
            ("union turned", &dome, grooved, BooleanOp::Union, v + half),
            ("meet", grooved, &dome, BooleanOp::Intersect, 0.0),
            ("meet turned", &dome, grooved, BooleanOp::Intersect, 0.0),
            ("less the dome", grooved, &dome, BooleanOp::Subtract, v),
            (
                "the dome less it",
                &dome,
                grooved,
                BooleanOp::Subtract,
                half,
            ),
        ] {
            let got = op(verb, a, b).unwrap_or_else(|e| panic!("{name}, {what}: {e:?}"));
            assert!(
                (got - want).abs() < 1e-6,
                "{name}, {what}: {got} for {want}"
            );
        }
    }
}

/// **A ring inserted as a void under a face that is not parted at its apex**,
/// by a caller who claims that it is strictly inside. The body says nothing of
/// the touch, and what meets it there refuses, typed: no side is read of it.
#[test]
fn a_dome_on_a_ring_void_that_touches_a_whole_face_refuses_typed() {
    let cylinder = turned(
        "the cylinder",
        &[
            (0.0, -1.0, 0.0),
            (2.0, -1.0, 0.0),
            (2.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
        ],
    );
    let cavity = topo::Body::clone(&ring());
    let evidence = topo::VoidEvidence {
        shells: cavity
            .shells()
            .map(|(shell, _)| {
                let sign = geom_core::Sign::Positive;
                (shell, topo::VoidContainment::Carried { sign })
            })
            .collect(),
    };
    let mut body = topo::Body::clone(&cylinder);
    let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
    topo::insert_voids(&mut body, &solids, cavity, &evidence).unwrap();
    let hollow = topo::finish(topo::Built::of(body), tol()).unwrap();
    for verb in [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract] {
        for (a, b) in [(&hollow, &dome()), (&dome(), &hollow)] {
            let out = op(verb, a, b);
            assert!(
                matches!(
                    out,
                    Err(BooleanError::VertexReadTwice { .. }
                        | BooleanError::PartnerAlongFace { .. })
                ),
                "{verb:?}: {out:?}"
            );
        }
    }
}

/// **Two cubes flush along a wall, and a prism that lies in the one and bows
/// through the wall into the other.** The prism is cut at the wall, and both of
/// its pieces are in material, one in each cube. Red where the seam's side is
/// read off the two cubes at once: both pieces read inside, in no order.
#[test]
fn a_prism_through_the_wall_of_two_flush_cubes_builds_in_every_operation() {
    let cube = |y: (f64, f64)| {
        let body = brick::<f64>((2.0, 3.0), y, (0.0, 1.0), tol());
        finished("a cube", body, tol())
    };
    let bulge = 0.1_f64;
    let corners = [(2.0, 1.0, bulge), (3.0, 1.0, 0.0), (2.0, 2.0, 0.0)];
    let at = |(x, y, bulge)| (Point2::new(x, y), bulge);
    let prism = prism_at(corners.map(at).to_vec(), 0.0, 1.0, tol());
    let prism = finished("the prism", prism, tol());
    // Half a square, and the segment that the bulged side cuts off.
    let turn = 4.0 * bulge.atan();
    let r = (1.0 + bulge * bulge) / (4.0 * bulge);
    let v = 0.5 + 0.5 * r * r * (turn - turn.sin());
    let [low, high] = [(0.0, 1.0), (1.0, 2.0)];
    for order in [[low, high], [high, low]] {
        let mut both = topo::Assembled::<f64>::new();
        for y in order {
            both.graft_finished(&cube(y), None, tol()).unwrap();
        }
        let both = topo::finish_assembled(both, tol()).unwrap().body;
        for (what, a, b, verb, want) in [
            ("union", &both, &prism, BooleanOp::Union, 2.0),
            ("union turned", &prism, &both, BooleanOp::Union, 2.0),
            ("meet", &both, &prism, BooleanOp::Intersect, v),
            ("meet turned", &prism, &both, BooleanOp::Intersect, v),
            (
                "less the prism",
                &both,
                &prism,
                BooleanOp::Subtract,
                2.0 - v,
            ),
            (
                "the prism less them",
                &prism,
                &both,
                BooleanOp::Subtract,
                0.0,
            ),
        ] {
            let got = op(verb, a, b).unwrap_or_else(|e| panic!("{order:?}, {what}: {e:?}"));
            assert!(
                (got - want).abs() < 1e-9,
                "{order:?}, {what}: {got} for {want}"
            );
        }
    }
}
