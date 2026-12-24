//! **What a spline span's unread crossing blames** ([`super::spline_verdict`]):
//! a reading the kernel does not have is the typed frontier, and a face whose
//! own datum does not read is the operand's invalid input.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3};

use crate::Body;
use crate::boolean::{BooleanError, EdgeCarrierSite, Operand};
use crate::entity::{EdgeKey, FaceKey};
use crate::test_support_fixtures::{CylFrame, brick, cyl_wall_sheet, face_facing, set_sheet_sense};

/// The straight Bézier of degree `degree` from `a` to `b`.
fn straight(a: Point3<f64>, b: Point3<f64>, degree: u32) -> geom::NurbsCurve3<f64> {
    let order = degree as usize + 1;
    let knots = [vec![0.0; order], vec![1.0; order]].concat();
    let knots = geom_core::spline::KnotVector::clamped(knots, degree as usize).unwrap();
    let net = (0..=degree)
        .map(|i| a + (b - a) * (f64::from(i) / f64::from(degree)))
        .collect();
    geom::NurbsCurve3::new(knots, net, vec![1.0; order]).unwrap()
}

/// What `spline_verdict` says of an edge of `A` on `net` against `face` of
/// `B`, read on `surface`: its error, or the refusal it hands the lane.
fn refusal(
    net: geom::NurbsCurve3<f64>,
    (y, face, surface): (&Body<f64>, FaceKey, &geom::Surface<f64>),
) -> Option<BooleanError> {
    let band = Band::linear(Tol::witness()).unwrap();
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let x = Body::<f64>::new();
    let edge = (&x, Operand::A, EdgeKey::default());
    let answer = super::spline_cross(
        edge,
        (face, surface),
        (&carrier, Some(&net), net.domain()),
        EdgeCarrierSite::PlanarCrossing,
        band,
    )
    .unwrap();
    let escalated = |_, diag| panic!("no reading in band: {diag:?}");
    match super::spline_verdict(
        edge,
        (y, face, surface),
        (&carrier, net.domain(), super::EdgeEnds::unnamed()),
        answer,
        band,
        (&escalated, crate::boolean::BooleanDecision::ConeRoots),
    ) {
        Ok(read) => read.refusal,
        Err(e) => Some(e),
    }
}

/// **A sound spline of a degree the composite does not form is the
/// frontier's**, not the other operand's fault: a straight line through a
/// brick's top face, stated at degree 29. At degree 3 it is read.
///
/// Mutant: `MeetFault::Unsupported` mapped to `InvalidInput`, red (`B` is
/// blamed).
#[test]
fn a_straight_spline_of_high_degree_through_a_sound_face_blames_no_operand() {
    let y = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
    let top = face_facing(&y, 1.0);
    let plane = y.face(top).unwrap().surface().unwrap().clone();
    let read = |degree| {
        let (a, b) = (Point3::new(0.4, 0.5, 0.7), Point3::new(0.6, 0.5, 1.2));
        refusal(straight(a, b, degree), (&y, top, &plane))
    };
    assert!(read(3).is_none(), "{:?}", read(3));
    let high = read(29);
    assert!(
        matches!(
            high,
            Some(BooleanError::CurvedPierceUnsupported {
                operand: Operand::A,
                trim: None,
                ..
            })
        ),
        "{high:?}"
    );
}

/// **A face whose frame does not read is still its operand's invalid
/// input**: a cylinder whose reference direction runs along its axis has no
/// radial plane, and a cubic crosses its wall.
///
/// Mutant: `MeetFault::SurfaceUnread` read as the frontier, red.
#[test]
fn a_face_whose_frame_does_not_read_is_its_operands_invalid_input() {
    let mut y = Body::<f64>::new();
    let face = cyl_wall_sheet(
        &mut y,
        CylFrame::canonical(1.0),
        (-0.5, 0.5),
        (0.0, 2.0),
        Tol::witness(),
    );
    set_sheet_sense(&mut y, face, geom_brep::FaceSense::ALONG, Tol::witness());
    let degenerate = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_z()),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    };
    let (a, b) = (Point3::new(0.6, 0.0, 1.0), Point3::new(1.3, 0.1, 1.1));
    let got = refusal(straight(a, b, 3), (&y, face, &degenerate));
    assert!(
        matches!(
            got,
            Some(BooleanError::InvalidInput {
                operand: Operand::B,
                ..
            })
        ),
        "{got:?}"
    );
}
