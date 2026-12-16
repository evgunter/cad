//! R2 REVIEW PROBES for MATE-3 (PR 1423). Not part of the unit under
//! review; written on the reviewer's branch and since merged to main.
//!
//! The point of this module is that it does NOT call
//! the material pairing or `material_kappa_rel`. It re-derives
//! the cusp/slit question from an independent datum — the body's own
//! SIGNED VOLUME, and a point-membership test built from
//! `implicit_residual` and the face sense bits — and then asks whether
//! the validator's verdict agrees: a jet-determinate cusp and its
//! `revert` image, the slit, are both legal at rest (D1's second-order
//! arm), so the kissing edge earns no refusal either way.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Point3, Tol, Vec3};

use crate::validate::{ContactMark, ValidationError, validate_geometric};

/// The face's sense bit, read off the body.
fn sense_of(b: &crate::Body<f64>, f: crate::entity::FaceKey) -> bool {
    b.get_face(f).unwrap().sense.same_sense()
}

/// Whether `q` is on the material side of a face with implicit
/// residual `r` there: the residual is negative inside the surface's
/// chart, and the face's bit says whether inside is material.
fn material_side(sense: geom_brep::FaceSense, r: f64) -> bool {
    if sense.same_sense() { r < 0.0 } else { r > 0.0 }
}

/// **Oracle 1 — the volume says which region is material.**
///
/// The cusp prism's cross-section is the crescent between the circles
/// (centre (0,1), r 1) and (centre (0,2), r 2), cut at x = 0 and kept
/// on x ≥ 0. Areas: half of (π·2² − π·1²) = 3π/2. Extruded 1 in z, the
/// solid's volume must be +3π/2 ≈ 4.712389.
///
/// A POSITIVE volume of exactly that number is the independent fact
/// that the material really is the vanishing crescent between the two
/// kissing walls — i.e. that the kissing edge's material wedge is 0,
/// a CUSP — with no reference to the sign chain under review.
#[test]
fn r2_the_cusp_prisms_material_is_the_crescent_by_volume() {
    let tol = Tol::witness();
    let p = crate::tier3_tests::cusp_prism(tol);
    let props = crate::mass_properties(
        &crate::test_support::finished("the measured body", p.body.clone(), tol),
        tol,
        crate::test_support::pinned_resolution(tol),
    )
    .expect("volume meters");
    let expect = 1.5 * std::f64::consts::PI;
    assert!(
        (props.enclosure.volume - expect).abs() < 1e-9,
        "crescent lip volume: got {}, hand-derived {expect}",
        props.enclosure.volume
    );
    // And the validator, asked the same body, reads the kissing edge
    // as a jet-determinate tangency and passes it: a legal cusp.
    assert_eq!(validate_geometric(&p.body, tol), Ok(()));
    let marks = crate::validate::contact_marks(&p.body, tol).unwrap();
    assert_eq!(marks.get(p.ev[0]), Some(&ContactMark::Tangent));
}

/// **Oracle 2 — point membership at the kissing edge, from the sense
/// bits and the implicit residuals only.**
///
/// With the material region known from oracle 1 (the crescent), a
/// point strictly inside the crescent must satisfy `sense·F < 0` for
/// BOTH walls, and a point just on the other side of either wall must
/// not. That is the local picture "material is the vanishing crescent
/// between two tangent faces" — wedge 0 — checked against the actual
/// stored senses rather than asserted.
///
/// The same test run on the REVERTED body must invert every one of
/// those memberships, which is what makes `Cusp ↔ Slit` a fact about
/// the geometry rather than about the formula.
#[test]
fn r2_membership_near_the_kiss_is_the_crescent_and_reverts_to_its_complement() {
    let tol = Tol::witness();
    let p = crate::tier3_tests::cusp_prism(tol);
    let inner = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 1.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let outer = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 2.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
    };
    // Read the two walls' senses off the body rather than assuming.
    let s_inner = sense_of(&p.body, p.face_side[2]);
    let s_outer = sense_of(&p.body, p.face_side[0]);
    let material = |q: Point3<f64>, si: bool, so: bool| {
        material_side(
            geom_brep::FaceSense::of_same_sense(si),
            geom_brep::implicit_residual(&inner, q),
        ) && material_side(
            geom_brep::FaceSense::of_same_sense(so),
            geom_brep::implicit_residual(&outer, q),
        )
    };
    // x = 0.1 off the kiss: the crescent there is y ∈ (x²/4, x²/2) =
    // (0.0025, 0.005). Midpoint 0.00375 is material; 0.001 (below the
    // outer wall) and 0.01 (above the inner wall) are void.
    let x = 0.1;
    let inside = Point3::new(x, 0.00375, 0.5);
    let below = Point3::new(x, 0.001, 0.5);
    let above = Point3::new(x, 0.01, 0.5);
    assert!(
        material(inside, s_inner, s_outer),
        "the crescent is material"
    );
    assert!(
        !material(below, s_inner, s_outer),
        "below the outer wall is void"
    );
    assert!(
        !material(above, s_inner, s_outer),
        "inside the inner wall is void"
    );
    // Revert negates every outward normal, so every membership flips.
    let r = p.body.revert().unwrap();
    let r_inner = sense_of(&r, p.face_side[2]);
    let r_outer = sense_of(&r, p.face_side[0]);
    assert_eq!(r_inner, !s_inner);
    assert_eq!(r_outer, !s_outer);
    assert!(!material(inside, r_inner, r_outer));
    // The reverted body's kissing edge is the SLIT, and the geometry
    // agrees: the crescent is now void from both walls' point of view,
    // so the material is everything else — wedge 2π, legal on the
    // cusp's terms. What refuses is `revert`'s own ratified residue.
    let errs = validate_geometric(&r, tol).unwrap_err();
    assert_eq!(
        errs,
        vec![ValidationError::NegativeVolume {
            solid: r.solids().next().unwrap().0
        }]
    );
}

/// **Probe — the `LaminaWedge` message against the body it now fires
/// on.** The message asserts "a lamina: a zero-volume geometric
/// defect". This probe measures the volume of a body the arm calls a
/// lamina and reports it, so the claim is checkable rather than
/// asserted.
#[test]
fn r2_lamina_message_versus_the_measured_volume() {
    let tol = Tol::witness();
    // Two coplanar faces of one solid with one face's sense flipped is
    // the committed lamina row; a same-surface split on a CURVED wall
    // with one side flipped is the corpus shape (step-export's conic
    // trim, the rimless ball). Build the curved one here on a prism
    // whose two adjacent side faces share one cylinder.
    let p = crate::tier3_tests::cusp_prism(tol);
    let v_ok = crate::test_support::pinned_volume(
        "the measured body",
        &crate::test_support::finished("the measured body", p.body.clone(), tol),
        tol,
    )
    .volume;
    let flipped = p
        .body
        .flipped_face_sense_for_tests(p.face_side[1], geom_core::Tol::witness())
        .unwrap();
    let errs = validate_geometric(&flipped, tol).unwrap_err();
    // Raw door: the measured body is a body whose loop roles are inverted, which tier 3 refuses (LoopRoleInverted).
    let v_flipped = crate::test_support::measure_unvalidated(
        &flipped,
        tol,
        crate::test_support::pinned_resolution(tol),
    )
    .map(|m| m.enclosure.volume);
    println!("R2: cusp prism volume {v_ok}; flat-face-flipped volume {v_flipped:?}");
    println!("R2: flipped-flat verdict {errs:?}");
}
