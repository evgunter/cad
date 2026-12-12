//! **A face whose boundary bounds no region of its chart** refuses
//! typed, on each lane that can be handed one.
//!
//! * **planar** — a lamina: two faces on one plane, each bounded by the
//!   same two coincident edges. Their chord points coincide, so every
//!   side the triangulation realises is traversed twice, and the
//!   even-odd reading marks nothing inside. Without the refusal both
//!   faces emit no triangle and the cross-face census panics
//!   (`tessellate`'s `unpaired_chord_segment`); with assertions off the
//!   answer is `Ok` with two empty patches.
//! * **trimmed** — the spline twin of the rim-only sphere cap: a NURBS
//!   hemisphere closed in `u`, its top row collapsed to the pole, bounded
//!   by its rim alone. Its chart image is a segment, which the lane never
//!   triangulates: the rim winds the chart's period, and the face's
//!   domain door refuses the loop first. The lamina on a flat NURBS
//!   patch refuses as the planar one does, on the same parities.
//!
//! Every body comes through the Euler doors, and tier 3 refuses each
//! (asserted): `tessellate` does not re-validate, so the lanes answer
//! for themselves.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, TAU};
use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol, Vec3};
use mesh::TessellateError;
use std::sync::Arc;
use topo::Body;
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite};

fn z_axis() -> Vec3<f64> {
    Vec3::new(0.0, 0.0, 1.0)
}

fn arc(circle: &Curve3<f64>, t0: f64, t1: f64) -> EdgeCurveSpec<f64> {
    EdgeCurveSpec::arc_of_circle(circle.clone(), t0, t1).expect("a circle carrier has an arc spec")
}

/// The NURBS hemisphere of radius 1 about +Z: `u` the full circle as
/// four rational quarters, `v` the quarter meridian from the rim (`v =
/// 0`) to the pole (`v = 1`), where its whole control row is the pole.
fn spline_hemisphere() -> Surface<f64> {
    let w = FRAC_1_SQRT_2;
    let ring = [
        (1.0, 0.0, 1.0),
        (1.0, 1.0, w),
        (0.0, 1.0, 1.0),
        (-1.0, 1.0, w),
        (-1.0, 0.0, 1.0),
        (-1.0, -1.0, w),
        (0.0, -1.0, 1.0),
        (1.0, -1.0, w),
        (1.0, 0.0, 1.0),
    ];
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for (x, y, wu) in ring {
        for (p, wv) in [
            (Point3::new(x, y, 0.0), 1.0),
            (Point3::new(x, y, 1.0), w),
            (Point3::new(0.0, 0.0, 1.0), 1.0),
        ] {
            control.push(p);
            weights.push(wu * wv);
        }
    }
    let ku = KnotVector::clamped(
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
        2,
    )
    .unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(ku, kv, control, weights).unwrap(),
    ))
}

/// **The spline rim-only cap never reaches the triangulation**: one
/// closed rim edge, the dome below it and the floor disc closing it.
/// The rim winds the closed chart once, so the chart lane's domain
/// door refuses the face (`OuterOpen`, `u` deck 1) before its UV
/// segment is a polygon. Tier 3 refuses the body for its scaffold rim.
#[test]
fn a_spline_rim_only_cap_refuses_at_the_domain_door() {
    let tol = Tol::witness();
    let rim = Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        z_axis(),
        geom_core::Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(rim.eval(0.0), true).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: spline_hemisphere(),
            sense: true,
        },
    )
    .unwrap();
    body.mef(
        MefSite::Lone {
            r#loop: seed.r#loop,
        },
        arc(&rim, 0.0, TAU),
        FaceSurface::New {
            surface: Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    -z_axis(),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
            },
            sense: true,
        },
        tol,
    )
    .unwrap();
    topo::mint_pcurves(&mut body, tol).unwrap();
    assert!(topo::validate_geometric(&body, tol).is_err(), "tier 3");
    for delta in [1e-1, 1e-2] {
        let got = mesh::tessellate(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            delta,
            tol,
        )
        .map(|_| ());
        assert!(
            matches!(
                &got,
                Err(TessellateError::DomainUnread { face, cause })
                    if *face == seed.face
                    && matches!(**cause, topo::pcurves::RingPlacementError::OuterOpen { .. })
            ),
            "δ = {delta:e}: {got:?}"
        );
    }
}
