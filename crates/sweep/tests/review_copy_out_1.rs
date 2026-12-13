//! **A copy-out read against itself, at the enclosure dual, and over an
//! approximated face** (`topo::copy_out`): what the copy is past the
//! three `Dual64` bodies of `a_dual_body_copies_out_to_its_plain_build`.
//!
//! - A copy copied out again is itself: every certificate a copy holds
//!   was earned for the record as it stands, so earning it again moves
//!   nothing.
//! - The three bodies built at `Dual<Interval>` copy out to their
//!   `Interval` builds.
//! - An approximated face's certificate in the copy, read against the
//!   source's, and whether the two bodies' comparison reads it. RED on
//!   the reviewed head (`1bf887b6e0`): the copy's round count reads 0
//!   against the build's 7 and `stored_differences` names no surface.
//! - A box at the symbolic scalar copies out and finishes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Dual64, DualInterval, Interval, Tol};
use topo::Body;
use topo::copy_out::{copied_out, stored_differences};

use crate::a_dual_body_copies_out_to_its_plain_build::{boxed, filleted, unioned};
use crate::common::approx::box_with_approx_cap;

/// **A copy copied out again is the copy**, certificates included. Red
/// where a copy's certificate is earned on anything the copy does not
/// itself hold (a reach or an image read off the source).
#[test]
fn a_copy_copies_out_to_itself() {
    let tol = Tol::witness();
    let again = |name: &str, source: &Body<Dual64>| {
        let once = copied_out(source, tol).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let twice = copied_out(&once, tol).unwrap_or_else(|e| panic!("{name}, again: {e:?}"));
        let differ = stored_differences(&twice, &once);
        assert!(differ.is_empty(), "{name}: a second copy moved {differ:?}");
    };
    again("a box", &boxed::<Dual64>());
    again("a union", &unioned::<Dual64>());
    again("a filleted box", &filleted::<Dual64>());
}

/// **The three bodies at `Dual<Interval>` copy out to their `Interval`
/// builds**: the copy and the plain build's own copy store the same
/// numbers, certificates included, and the plain build differs from its
/// copy in certificate-kind fields alone.
#[test]
fn three_dual_interval_bodies_copy_out_to_their_interval_builds() {
    let tol = Tol::witness();
    let held = |name: &str, dual: &Body<DualInterval>, plain: &Body<Interval>| {
        let copy = copied_out(dual, tol).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let own = copied_out(plain, tol).unwrap_or_else(|e| panic!("{name}, plain: {e:?}"));
        let differ = stored_differences(&copy, &own);
        assert!(
            differ.is_empty(),
            "{name}: against the plain copy {differ:?}"
        );
        let carried: Vec<_> = stored_differences(&own, plain)
            .into_iter()
            .filter(|d| {
                ![": certificate", ": locus", ": support"]
                    .iter()
                    .any(|kind| d.ends_with(kind))
            })
            .collect();
        assert!(carried.is_empty(), "{name}: past certificates {carried:?}");
        topo::finish(topo::Built::of(copy), tol)
            .unwrap_or_else(|e| panic!("{name}: the copy finishes at Interval: {e:?}"));
    };
    held("a box", &boxed::<DualInterval>(), &boxed::<Interval>());
    held(
        "a union",
        &unioned::<DualInterval>(),
        &unioned::<Interval>(),
    );
    held(
        "a filleted box",
        &filleted::<DualInterval>(),
        &filleted::<Interval>(),
    );
}

/// **An approximated cap's copy earns its certificate on its own slot,
/// and the comparison reads it.** The copy holds a certificate its
/// base's fit derived on the copied surface, limb for limb the build's
/// (the limbs are measurements of one triple), and `stored_differences`
/// names the certificate exactly where the two were classified apart. *Breaks if* the copy carries the build's
/// certificate instead of earning one (the slot's support would be the
/// build's surface, so the copy's finish would derive), or the
/// comparison stops reading a slot's certificate.
#[test]
fn an_approximated_caps_copy_earns_its_certificate() {
    let tol = Tol::witness();
    let (body, cap) = box_with_approx_cap(0.05, 1e-9);
    let copy = copied_out(&body, tol).expect("the capped box copies out");
    let slot = |b: &Body<f64>| {
        let record = b.get_face(cap).unwrap().surface;
        b.surface_slot(record).unwrap().clone()
    };
    let (theirs, ours) = (slot(&body), slot(&copy));
    let (t, o) = (
        theirs.certificate().expect("the build's cap holds one"),
        ours.certificate().expect("the copy's cap earns one"),
    );
    assert_eq!(
        (
            o.hull_sup,
            o.on_locus_max,
            o.normal_floor,
            o.curvature_reach,
            o.cells
        ),
        (
            t.hull_sup,
            t.on_locus_max,
            t.normal_floor,
            t.curvature_reach,
            t.cells
        ),
        "the copy's certificate measures the same triple"
    );
    assert!(
        matches!(ours.offset(), Some(topo::ApproxRead::Read(..))),
        "the copy's certificate was derived on the copy's own surface"
    );
    // The build's cap was classified at its fit's chosen target, the
    // copy's at the run's ε: the comparison names the certificate exactly
    // when those differ (off the default row).
    let differ = stored_differences(&copy, &body);
    assert_eq!(
        differ.iter().any(|d| d.contains("certificate")),
        o.classified != t.classified,
        "the comparison reads the certificate whole: {differ:?}"
    );
}

/// **A box at the symbolic scalar copies out to itself**: `Sym<f64>` is
/// its own value channel, so the copy is the box with every certificate
/// earned again, and it finishes.
#[test]
fn a_symbolic_box_copies_out() {
    let tol = Tol::witness();
    let plain = boxed::<geom_core::Sym<f64>>();
    let copy = copied_out(&plain, tol).expect("the symbolic box copies out");
    let differ: Vec<_> = stored_differences(&copy, &plain)
        .into_iter()
        .filter(|d| {
            ![": certificate", ": locus", ": support"]
                .iter()
                .any(|kind| d.ends_with(kind))
        })
        .collect();
    assert!(differ.is_empty(), "past certificates {differ:?}");
    topo::finish(topo::Built::of(copy), tol).expect("the copy finishes at Sym");
}
