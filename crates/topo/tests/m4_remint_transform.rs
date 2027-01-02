//! Re-mint-at-transform pins (ruled with Ev, PR #83, 2026-07-24):
//! `transform_rigid` re-mints Intersection witnesses construction-
//! fresh from the MAPPED carrier at the pinned mid parameter, instead
//! of mapping the stored witness. These tests pin the mechanism on
//! the real code path.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{brick, finished};
use geom_brep::{CERT_SAMPLES, EdgeDescription};
use geom_core::Tol;
use geom_core::{Affine3, Mat3, Vec3};
use topo::transform_rigid;

fn rot_trans() -> Affine3<f64> {
    // A rounding-hostile map: rotation by 1 radian about a skew axis
    // plus a non-dyadic translation.
    let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
    Affine3::from_parts(Mat3::rotation_about(axis, 1.0), Vec3::new(0.1, 0.2, 0.3))
}

/// The two bricks whose union is an L-shaped prism, finished.
fn l_operands() -> (topo::AtRestBody<f64>, topo::AtRestBody<f64>) {
    let tol = Tol::witness();
    (
        finished(
            "a",
            brick::<f64>((0.0, 2.0), (0.0, 1.0), (0.0, 1.0), tol),
            tol,
        ),
        finished(
            "b",
            brick::<f64>((1.0, 3.0), (0.5, 1.5), (0.25, 0.75), tol),
            tol,
        ),
    )
}

/// The edges of `body` that a witness selects, each of whose witnesses is
/// bit for bit its carrier's point at the pinned middle parameter.
fn fresh_witnesses(body: &topo::Body<f64>) -> usize {
    let mid = (CERT_SAMPLES - 1) / 2;
    let mut checked = 0;
    for (_, e) in body.edges() {
        let Some(topo::CurveGeom::Certified(ec)) = body.get_curve_geom(e.curve) else {
            continue;
        };
        if let EdgeDescription::Intersection {
            selector: geom_brep::CurveSelector::Witness(witness),
            ..
        } = ec.description()
        {
            let fresh = ec.carrier().eval(ec.sample_param(mid));
            assert!(
                witness.same_bits(fresh),
                "the witness is the mapped carrier's middle, not a mapped point"
            );
            checked += 1;
        }
    }
    checked
}

/// A drum, whose two rims are the circles that a point selects.
fn drum() -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        "the drum",
        topo::test_support::seamless_drum::<f64>(1.0, 2.0, tol),
        tol,
    )
}

/// **After a transform, a witness is bit-equal to the mapped carrier at the
/// pinned middle parameter.** Mapping the stored point instead agrees only
/// to float noise.
#[test]
fn witnesses_are_construction_fresh_bits() {
    let map = geom_core::test_support::rigid(&rot_trans(), Tol::witness());
    let out = transform_rigid(&drum(), &map).unwrap();
    assert_eq!(fresh_witnesses(&out), 2, "one on each rim");
}

/// **A line in two planes moves with them**: its image in each is read in a
/// frame that the map carries, so the moved edge states its source's images,
/// number for number, through five successive maps.
#[test]
fn a_moved_lines_images_are_its_sources() {
    let (a, b) = l_operands();
    let topo::BooleanResult::Body(bb) = topo::union(&a, &b, Tol::witness()).unwrap() else {
        panic!("overlapping union is a body")
    };
    let stated = |body: &topo::Body<f64>| -> Vec<String> {
        body.edges()
            .filter_map(|(k, _)| {
                let (_, row) = body.edge(k)?.certified()?.description().shared_row()?;
                Some(format!("{:?}", row.images()))
            })
            .collect()
    };
    let map = geom_core::test_support::rigid(&rot_trans(), Tol::witness());
    let mut moved = bb.body.clone().into_body();
    for _ in 0..5 {
        moved = transform_rigid(&moved, &map).unwrap();
    }
    assert_eq!(stated(&moved), stated(&bb.body));
    assert_eq!(stated(&moved).len(), moved.edges().count());
}

/// Chains don't ratchet: five successive transforms all succeed and
/// the final body's witnesses are still construction-fresh bits.
#[test]
fn transform_chain_stays_fresh() {
    let map = geom_core::test_support::rigid(&rot_trans(), Tol::witness());
    let mut cur = drum().into_body();
    for i in 1..=5 {
        cur =
            transform_rigid(&cur, &map).unwrap_or_else(|e| panic!("chain step {i} refused: {e:?}"));
    }
    assert_eq!(fresh_witnesses(&cur), 2, "one on each rim");
}

/// Determinism unchanged: the same transform twice gives bit-identical
/// bodies (re-mint is a pure function of the mapped carrier).
#[test]
fn remint_is_deterministic() {
    let (a, b) = l_operands();
    let topo::BooleanResult::Body(bb) = topo::union(&a, &b, Tol::witness()).unwrap() else {
        panic!("overlapping union is a body")
    };
    let o1 = transform_rigid(
        &bb.body,
        &geom_core::test_support::rigid(&rot_trans(), Tol::witness()),
    )
    .unwrap();
    let o2 = transform_rigid(
        &bb.body,
        &geom_core::test_support::rigid(&rot_trans(), Tol::witness()),
    )
    .unwrap();
    assert_eq!(format!("{o1:?}"), format!("{o2:?}"));
}
