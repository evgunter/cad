//! **An approximating face's certificate sits on its slot and the finish
//! reads it by its support** (DESIGN `[surfaces]`, OFFSET-DESIGN O5):
//! one row per door that puts an approximating surface on a slot or
//! copies one into a new body, each reading how the finish had the
//! certificate ([`topo::test_support::offset_reads`]: reads, then
//! derivations).
//!
//! The subject is the unit box whose cap is a planar NURBS patch,
//! offset through the production door: the cap's slot is certified by
//! the mint, on the surface it holds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::Surface;
use geom_core::{RigidMotion, Tol, Vec3};
use topo::construction::{Construct, FaceSurface};
use topo::{ApproxRead, Body, FaceKey};

use crate::common::approx::{box_with_approx_cap, planar_patch};

fn tol() -> Tol {
    Tol::witness()
}

/// The box whose cap the offset door minted on: a certified slot.
fn minted() -> (Body<f64>, FaceKey) {
    let (mut body, cap) = box_with_approx_cap(0.05, 1e-9);
    // Lifts RechartStrandsDescriptions: the cap's chart is what the door moves; its edges are not.
    body.set_face_surface_unvouched_for_tests(
        cap,
        FaceSurface::New {
            surface: Surface::Nurbs(Arc::new(planar_patch(1.0))),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .expect("the cap takes a NURBS surface");
    topo::replace_faces_offset(
        &mut body,
        &[cap],
        0.05,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the offset mints");
    topo::mint_pcurves(&mut body, tol()).expect("the cap's rows derive on its chart");
    (body, cap)
}

fn slot(body: &Body<f64>, face: FaceKey) -> &topo::SurfaceSlot<f64> {
    let record = body.get_face(face).expect("the face resolves").surface;
    body.surface_slot(record).expect("its slot resolves")
}

/// The finish on `body`, and how it had each approximating certificate.
fn finished(body: &Body<f64>, what: &str) -> (usize, usize) {
    let _ = topo::test_support::offset_reads();
    topo::validate_geometric(body, tol()).unwrap_or_else(|e| panic!("{what} finishes: {e:?}"));
    topo::test_support::offset_reads()
}

/// **The mint certifies, and the finish reads.** The offset door puts
/// the cap on a slot its certifier ran on, so the support is the slot's
/// surface: the finish reads the certificate and derives nothing.
/// *Breaks if* the finish re-derives where the support is bit-identical
/// (the retired rule), or the mint stops certifying on the slot.
#[test]
fn the_offset_mint_certifies_and_the_finish_reads() {
    let (body, cap) = minted();
    assert!(
        matches!(slot(&body, cap).offset(), Some(ApproxRead::Read(..))),
        "the minted slot's support is its surface"
    );
    assert_eq!(
        finished(&body, "the minted box"),
        (1, 0),
        "one read, no derivation"
    );
}

/// **The carry keeps the certificate, and the finish derives.** A rigid
/// motion carries the cap's slot with the support its certificate was
/// derived on, which the motion moved off: the finish derives on the
/// image. *Breaks if* the finish reads a certificate whose support moved
/// (a forged read), or the carry drops the certificate.
#[test]
fn a_moved_cap_carries_its_certificate_and_the_finish_derives() {
    let (body, cap) = minted();
    let motion = RigidMotion::translation(Vec3::new(3.0, -1.5, 0.25)).expect("a finite move");
    let moved = topo::transform_rigid(&body, &motion).expect("the box moves");
    assert_eq!(
        format!("{:?}", slot(&moved, cap).certificate()),
        format!("{:?}", slot(&body, cap).certificate()),
        "the carry keeps the certificate"
    );
    assert!(
        matches!(slot(&moved, cap).offset(), Some(ApproxRead::Derive(_))),
        "the moved slot's support is not its surface"
    );
    assert_eq!(
        finished(&moved, "the moved box"),
        (0, 1),
        "no read, one derivation"
    );
}

/// **A copy-out earns the certificate at its base, and the finish reads
/// it.** At `f64` the copy is its own value channel: the cap crosses as
/// geometry, its slot certified by the base's fit on the copy's surface.
/// *Breaks if* the copy carries the source's certificate in place of
/// earning one, or the finish derives on an earned slot.
#[test]
fn a_copy_out_earns_its_certificate_and_the_finish_reads() {
    let (body, cap) = minted();
    let copy = topo::copy_out::copied_out(&body, tol()).expect("the box copies out");
    assert!(
        matches!(slot(&copy, cap).offset(), Some(ApproxRead::Read(..))),
        "the copy's certificate was derived on its own surface"
    );
    assert_eq!(
        finished(&copy, "the copy"),
        (1, 0),
        "one read, no derivation"
    );
}

/// **A graft carries each member's slot, and the finish reads each.**
/// Two minted boxes, the second moved clear and grafted into the first:
/// the graft copies the operand's slot as it is (a carry under the
/// identity), so each member's certificate is read on its own support,
/// and the moved one is derived. *Breaks if* the graft re-mints or
/// drops a slot, or the finish reads one member's certificate for
/// another's surface.
#[test]
fn a_graft_carries_each_members_slot() {
    let (mut host, cap) = minted();
    let (other, _) = minted();
    let clear = RigidMotion::translation(Vec3::new(5.0, 0.0, 0.0)).expect("a finite move");
    let other = topo::transform_rigid(&other, &clear).expect("the box moves");
    topo::graft_disjoint(&mut host, &other).expect("two boxes apart graft");
    let mut approximating: Vec<bool> = host
        .surface_slots()
        .filter_map(|(_, s)| s.offset().map(|r| matches!(r, ApproxRead::Read(..))))
        .collect();
    approximating.sort_unstable();
    assert_eq!(
        approximating,
        [false, true],
        "both caps keep their slots: the moved member's derives, the host's reads"
    );
    assert!(
        matches!(slot(&host, cap).offset(), Some(ApproxRead::Read(..))),
        "the host's cap reads"
    );
    assert_eq!(
        finished(&host, "the graft"),
        (1, 1),
        "the host's cap read, the moved member's derived"
    );
}

/// **A clone and a revert copy the slot, and the finish reads.** Every
/// copy-on-write door clones the body; revert keeps an approximating
/// chart and turns the face's side. *Breaks if* either re-mints the
/// slot or loses its certificate.
#[test]
fn a_clone_and_a_revert_keep_the_slot() {
    let (body, cap) = minted();
    let cloned = body.clone();
    assert_eq!(finished(&cloned, "the clone"), (1, 0), "the clone reads");
    let reverted = body.revert().expect("the box reverts");
    assert!(
        matches!(slot(&reverted, cap).offset(), Some(ApproxRead::Read(..))),
        "revert keeps the approximating chart and its support"
    );
}

/// **The plain doors refuse an approximating surface.** A slot is a
/// certified or a carried one, or plain: `SurfaceSlot::plain` refuses
/// the approximating kind, and an Euler door handed one as a
/// `FaceSurface::New` refuses it in its plan phase, the body untouched.
/// *Breaks if* a plain door puts an approximating surface on a slot
/// without a certificate.
#[test]
fn the_plain_doors_refuse_an_approximating_surface() {
    let (body, cap) = minted();
    let surface = slot(&body, cap).described().expect("described").clone();
    assert!(
        matches!(surface, Surface::Approx(_)),
        "the minted cap approximates"
    );
    assert_eq!(
        topo::SurfaceSlot::plain(surface.clone()).map(|_| ()),
        Err(topo::UncertifiedApprox),
        "the plain door refuses"
    );
    let mut work = body.clone();
    let refused = work.set_face_surface(
        cap,
        FaceSurface::New {
            surface,
            sense: geom_brep::FaceSense::ALONG,
        },
    );
    assert!(
        matches!(refused, Err(topo::EulerOpError::ApproxUncertified)),
        "the Euler door refuses: {refused:?}"
    );
    assert_eq!(
        format!("{:?}", slot(&work, cap).certificate()),
        format!("{:?}", slot(&body, cap).certificate()),
        "the refusal leaves the body untouched"
    );
}
