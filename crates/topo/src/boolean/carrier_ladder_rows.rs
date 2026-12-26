//! **The carrier ladder read through the Boolean's doors**: the rows of
//! `geom_brep::carrier_eq` and `geom_brep::plane_eq` that need a `Body`
//! or one of the Boolean's own types, beside the face-pair door
//! ([`carrier_pair`](super::carrier_pair)) that reads the ladder over
//! two faces.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::carrier_eq::fixtures::{OrientationPose, orientation_in_zero_band};
use geom_brep::{CarrierEqError, CarrierRelation, PlaneRung, oriented_plane_eq};
use geom_core::{Indeterminate, MarginDiag, Point3, Tol, Vec3};

use super::carrier_pair::{carrier_pair_decided, carrier_pair_relation};
use super::{BooleanDecision, BooleanError};

fn band() -> geom_core::Band {
    geom_core::Band::linear(Tol::witness()).unwrap()
}

/// **Two torus faces are one carrier exactly where their pair's pose
/// decides them one surface** ([`geom_brep::tori_coincide`]), whatever
/// extent the faces span, read at the face-pair door
/// ([`carrier_pair_decided`]). The poses are the ring
/// of `R = 2`, `r = 0.5` tilted so its far side swings `0.3ε`, slid
/// `0.6ε` along and across its axis, its tube in the band, and its
/// tube a thousand escalation widths wider, whose faces' corners
/// witness it. Each pair is two opposed patches of one chart window,
/// a quarter turn and a smaller one.
#[test]
fn the_ladder_reads_two_tori_as_their_pose_does() {
    use crate::boxes::tests::torus_wall;
    let b = band();
    let e = b.zero();
    let surface = |(center, axis, major, minor): (Point3<f64>, Vec3<f64>, f64, f64)| {
        let axis = axis.normalize();
        geom::Surface::Torus {
            frame: geom::Frame::new(center, axis, axis.orthonormal_basis().0),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
        }
    };
    let ring = (Point3::origin(), Vec3::unit_z(), 2.0, 0.5);
    for (what, other, one) in [
        (
            "tilted",
            (Point3::origin(), Vec3::new(0.148 * e, 0.0, 1.0), 2.0, 0.5),
            Some(true),
        ),
        (
            "slid",
            (Point3::new(0.6 * e, 0.0, 0.6 * e), Vec3::unit_z(), 2.0, 0.5),
            Some(true),
        ),
        (
            "in band",
            (
                Point3::origin(),
                Vec3::unit_z(),
                2.0,
                0.5 + 0.5 * (e + b.escalate()),
            ),
            None,
        ),
        (
            "apart",
            (
                Point3::origin(),
                Vec3::unit_z(),
                2.0,
                0.5 + 1000.0 * b.escalate(),
            ),
            Some(false),
        ),
    ] {
        let pose = match geom_brep::TorusTorusPose::decide(&surface(ring), &surface(other), b)
            .expect("two tori")
        {
            Err(geom_brep::TorusPoseRefusal::Coincident) => Some(true),
            Err(
                geom_brep::TorusPoseRefusal::Undecided { .. }
                | geom_brep::TorusPoseRefusal::CoreDistance { .. }
                | geom_brep::TorusPoseRefusal::Spent(_),
            ) => None,
            Ok(_) => Some(false),
        };
        assert_eq!(pose, one, "{what}: the pose");
        for us in [(0.3, 1.9), (0.3, 0.9)] {
            let wall = |(center, axis, major, minor): (Point3<f64>, Vec3<f64>, f64, f64)| {
                let axis = axis.normalize();
                let u_ref = axis.orthonormal_basis().0;
                torus_wall(center, axis, u_ref, major, minor, us, (-0.7, 0.8))
            };
            let (a, fa) = wall(ring);
            let (mut o, fo) = wall(other);
            let sense = a.get_face(fa).unwrap().sense;
            o.set_face_sense(fo, !sense).unwrap();
            let read = match carrier_pair_decided(&a, fa, &o, fo, b) {
                Ok(Ok(super::PairVerdict::One(verdict))) if !verdict.aligned() => Some(true),
                Ok(Ok(super::PairVerdict::Apart(_))) => Some(false),
                Ok(Err(CarrierEqError::Undecided { .. })) => None,
                other => panic!("{what}: the door read {other:?}"),
            };
            assert_eq!(read, pose, "{what}: the door over {us:?}");
        }
    }
}

/// **The curved ladder's material side is the faces' `outward`
/// bits.** One cylinder face against itself, against its reverted
/// body, and against a twin with its sense flipped, each pair both
/// ways: the reverted and the flipped pair read opposed.
#[test]
fn the_curved_ladder_reads_a_reverted_face_as_opposed() {
    use CarrierRelation::{SameOpposite, SameOriented};
    let mut body = crate::Body::<f64>::new();
    let (face, _) = crate::test_support_fixtures::unit_cyl_sheet(
        &mut body,
        None,
        (0.0, 1.0),
        (0.0, 1.0),
        geom_brep::FaceSense::ALONG,
        Tol::witness(),
    );
    let reverted = body.revert().unwrap();
    let mut flipped = body.clone();
    flipped
        .set_face_sense(face, geom_brep::FaceSense::AGAINST)
        .unwrap();
    for (name, other, rung) in [
        ("itself", &body, SameOriented),
        ("its reverted body", &reverted, SameOpposite),
        ("its sense flipped", &flipped, SameOpposite),
    ] {
        for (x, y) in [(&body, other), (other, &body)] {
            assert_eq!(
                carrier_pair_relation(x, face, y, face, band())
                    .unwrap()
                    .unwrap(),
                Some(rung),
                "the curved ladder, a face against {name}"
            );
        }
    }
}

/// **An orientation decided zero ends as its untagged margin does.**
/// Over the zero-band poses `geom_brep::plane_eq`'s own row pins (the
/// gate's rejection, tagged Zero, on the log), the tag is the gate's
/// alone: the Boolean's ending renders the same as on the untagged
/// margin.
#[test]
fn an_orientation_decided_zero_ends_as_its_untagged_margin() {
    let band = band();
    for OrientationPose {
        what,
        up,
        other,
        extent,
        cos_arm,
    } in orientation_in_zero_band(band)
    {
        let Err(CarrierEqError::Escalated {
            rung: PlaneRung::Orientation,
            diag,
        }) = oriented_plane_eq(&up, &other, &extent, band)
        else {
            panic!("{what}: the orientation reads zero");
        };
        let untagged = Indeterminate {
            margin: MarginDiag::value(cos_arm),
            ..diag
        };
        let text = |d| {
            BooleanError::escalated_on(BooleanDecision::of_plane_rung(PlaneRung::Orientation), d)
        };
        assert_eq!(
            text(diag).render(geom_brep::recourse::Reading::Build),
            text(untagged).render(geom_brep::recourse::Reading::Build),
            "{what}: the ending reads the margin, not the gate's tag"
        );
    }
}
