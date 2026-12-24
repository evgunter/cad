//! The split's carrier gate, one row per kind the split has no arm
//! for: the unit cube with its top face's surface swapped for a small
//! sphere, torus, spline or approximated spline whose box straddles
//! the level `z = 1.008`, just above the top face. A plane through the
//! cube's mid-height clears that box and reduces. A level plane just
//! above the top face meets the box and none of the cube's edges or
//! vertices, so nothing but the gate can refuse it: each kind's refusal
//! is read through the gate and the vertex sweep alone.
//!
//! The swapped face strands the top face's edge descriptions, so the
//! body does not finish and no split door takes it (`cube_topped` pins
//! that): these rows read the gate past the door
//! (`topo::test_support::split_carrier_gate`, `split_reduce_unfinished`)
//! and never a whole split; a whole split of a body carrying each kind
//! is `sweep`'s `reach_split_gate_per_face`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;
use topo::construction::Construct;

use crate::common;
use geom::{NurbsSurface, Surface, SurfaceKind};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};
use topo::construction::FaceSurface;
use topo::test_support::{split_carrier_gate, split_reduce_unfinished};
use topo::{Body, FaceKey, SplitPlane, SplitReduceError};

/// A gently bowed biquadratic patch over the cube's top face, its
/// control net spanning `z ∈ [1, 1.015]` (the bowed patch
/// `rigid_map_near_eps_approx` offsets, lifted to the top face).
fn bowed_patch() -> NurbsSurface<f64> {
    const BOW: f64 = 1.5e-2;
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let mut control = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            let (u, v) = (f64::from(i) * 0.5, f64::from(j) * 0.5);
            let z = 1.0 + BOW * u * (1.0 - u) + (BOW * 2.0 / 3.0) * v * v;
            control.push(Point3::new(u, v, z));
        }
    }
    NurbsSurface::new(kv.clone(), kv, control, vec![1.0; 9]).unwrap()
}

/// Every surface the split has no arm for, each boxed across
/// `z = 1.008`: the offset lies 5 mm off the bowed patch on either side.
fn unarmed_tops() -> Vec<Surface<f64>> {
    let approx = geom_brep::approx_offset_surface(Arc::new(bowed_patch()), 0.005, Tol::witness())
        .expect("the bowed patch's offset mints");
    vec![
        Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.5, 0.5, 1.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(0.1, geom_core::Tol::witness()),
        },
        Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.5, 0.5, 1.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(0.2, 0.05, geom_core::Tol::witness()),
        },
        Surface::Approx(Arc::clone(approx.surface())),
    ]
}

/// The described unit cube with its top face on `surface`, which the
/// at-rest gate refuses for the edges the swap strands.
fn cube_topped(surface: Surface<f64>) -> (Body<f64>, FaceKey) {
    let cube = common::geometric_cube::<f64>(Tol::witness());
    let mut body = cube.body;
    common::describe_as_intersections(&mut body, Tol::witness());
    // An approximating top goes on with the certificate its fit derives.
    let spec = match &surface {
        Surface::Approx(approx) => FaceSurface::Slot {
            slot: topo::SurfaceSlot::certify(
                approx.spec(),
                geom_brep::OffsetFitLane::fit(),
                Tol::witness(),
            )
            .expect("the bowed patch's offset certifies"),
            sense: geom_brep::FaceSense::ALONG,
        },
        _ => FaceSurface::New {
            surface,
            sense: geom_brep::FaceSense::ALONG,
        },
    };
    body.set_face_surface_unvouched_for_tests(cube.seed.face, spec)
        .unwrap();
    assert!(
        topo::finish(topo::Built::of(body.clone()), Tol::witness()).is_err(),
        "the swapped top is not a finished body"
    );
    (body, cube.seed.face)
}

/// The level plane `z = h`.
fn level(h: f64) -> SplitPlane<f64> {
    topo::test_support::split_plane(
        Point3::new(0.5, 0.5, h),
        Vec3::new(0.0, 0.0, 1.0),
        Tol::witness(),
    )
}

#[test]
fn an_unarmed_face_refuses_only_where_the_plane_may_meet_it() {
    for surface in unarmed_tops() {
        let kind = surface.kind();
        let (body, top) = cube_topped(surface);
        let reduced =
            split_reduce_unfinished(&body, &level(0.5), Tol::witness()).unwrap_or_else(|e| {
                panic!(
                    "{kind:?}: a plane clear of the face reduces: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            });
        assert_eq!(
            reduced.on_vertices.len(),
            4,
            "{kind:?}: the mid-height plane crosses the four struts"
        );
        match split_carrier_gate(&body, &level(1.008), Tol::witness()) {
            Err(e @ SplitReduceError::CurvedBooleanUnsupported { face, kind: k }) => {
                assert_eq!(
                    (face, k),
                    (top, kind),
                    "{kind:?}: the refusal names the face"
                );
                let msg = e.render(geom_brep::recourse::Reading::Build);
                assert!(
                    msg.contains("may meet")
                        && msg.contains(
                            "Recourse: move the split plane clear of that face's bounding box"
                        ),
                    "{kind:?}: {msg}"
                );
            }
            other => panic!("{kind:?}: a plane through the face's box refuses, got {other:?}"),
        }
    }
}

/// **A section that runs inside a spline wall and meets none of its edges
/// refuses at the reduce.** The cube's top on the bowed patch, whose own
/// edges stay at `z = 1`: the plane `z = 1.008` passes the gate, cuts the
/// patch across, and has no crossing to start a cut at, so carrying the
/// wall whole to one side would leave material across the plane.
#[test]
fn a_section_no_edge_crosses_refuses_inside_the_wall() {
    let (body, top) = cube_topped(Surface::Nurbs(Arc::new(bowed_patch())));
    let plane = level(1.008);
    split_carrier_gate(&body, &plane, Tol::witness()).expect("the split cuts a spline wall");
    match split_reduce_unfinished(&body, &plane, Tol::witness()) {
        Err(SplitReduceError::WallSection {
            face,
            why: topo::splitting::WallSectionFault::InnerLoop,
        }) => assert_eq!(face, top, "the refusal names the wall"),
        other => panic!("the section inside the wall refuses, got {:?}", other.err()),
    }
}

/// The box is padded by the boolean sweep's pad, `escalate + 2·zero`. A
/// plane `escalate + 1.5·zero` below the ball is a definite distance
/// from the bare box and inside the padded one, so it refuses only
/// through the pad. One a whole pad further down reduces.
#[test]
fn the_box_is_read_with_its_pad() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (escalate, zero) = (band.escalate(), band.zero());
    let ball = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.5, 0.5, 1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(0.1, geom_core::Tol::witness()),
    };
    let (body, _) = cube_topped(ball);
    assert!(
        matches!(
            split_carrier_gate(&body, &level(0.9 - (escalate + 1.5 * zero)), Tol::witness()),
            Err(SplitReduceError::CurvedBooleanUnsupported {
                kind: SurfaceKind::Sphere,
                ..
            })
        ),
        "a plane inside the pad and definitely clear of the bare box refuses"
    );
    split_carrier_gate(
        &body,
        &level(0.9 - 2.0 * (escalate + 2.0 * zero)),
        Tol::witness(),
    )
    .expect("a plane clear of the padded ball passes the gate");
}
