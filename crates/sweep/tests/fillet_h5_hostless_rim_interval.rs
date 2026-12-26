//! The HOSTLESS-crossing closed rim at the CERTIFIED scalar — the
//! interval twin of `fillet_h5_r1_probes`'s carve and
//! closed-form rows.
//!
//! **What this lane is here to show, and what it is not.** The unit's
//! new decision is STRUCTURAL: which of the two moves lands a crossing's
//! host foot, read off where the rim sits in its host face's loop
//! structure. That is key equality and cycle walking, and no interval
//! arithmetic touches it — routing cannot go one way at `f64` and
//! another at `Interval`. What the arithmetic DOES carry is the foot's
//! own position, `scaled(host carrier).eval(t)` at the crossing's own
//! parameter, and everything the trim arcs and the band's torus are
//! then described against. So the claim here is that the strut foot's
//! arithmetic brackets: the same rims carve through the same doors, the
//! result is tier-3 valid (which re-derives every trimline's tangential
//! contact and the slit's seam description at rest), and the volume
//! enclosure BRACKETS the hand closed form narrowly enough to be a
//! claim rather than a shrug.
//!
//! Both material sides run, because the foot's arithmetic is the same
//! on both and a bracket that held only on the convex side would be
//! evidence about the fixture rather than the lane. Every profile
//! coordinate is dyadic, so the fixtures' own enclosures are points and
//! the widths below are this lane's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::interval::iv;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Real, Tol};
use sweep::blend::build::fillet_edges;
use sweep::test_support::{
    RevolvedBody, assert_full_revolve_rim, bowl_rims, hemisphere_on_flat_base_rims, keyed,
    plane_sphere_cut, waisted_rims, wedge_fill,
};
use topo::{Body, EdgeKey, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

/// `made` repaired, and its rim at loop 0's vertex `v` read through
/// the record's edge, which the repair keeps.
fn repaired(mut made: RevolvedBody<Interval>, v: usize) -> (Body<Interval>, Vec<EdgeKey>) {
    made.merge_coplanar_faces(tol())
        .expect("the pole-split caps repair, at the certified scalar");
    let rim = made.rim(0, v);
    (made.into_body(), rim)
}

/// An enclosure must contain its truth AND be a claim: under a
/// nanometre-cubed wide on bodies of volume of order one.
fn assert_brackets(got: Interval, truth: f64, what: &str) {
    assert!(
        got.lo() <= truth && truth <= got.hi(),
        "{what}: the enclosure must contain the truth: {got:?} vs {truth}"
    );
    assert!(
        got.hi() - got.lo() < 1e-9,
        "{what}: the enclosure must be a claim, not a shrug: width {}",
        got.hi() - got.lo()
    );
}

#[test]
fn the_hostless_rim_carves_at_the_certified_scalar_on_both_material_sides() {
    let r = 0.05;
    let s2 = core::f64::consts::SQRT_2;
    for (name, (source, arcs), k, da, db, adds) in [
        (
            "the bowl's concave floor",
            repaired(keyed::bowl_at::<Interval>(tol()), bowl_rims::FLOOR),
            (1.0, 1.0),
            (-1.0, 0.0),
            (1.0 / s2, 1.0 / s2),
            true,
        ),
        (
            "the waisted body's convex base",
            repaired(keyed::waisted_at::<Interval>(tol()), waisted_rims::BASE),
            (1.0, 0.0),
            (-1.0, 0.0),
            (-1.0 / s2, 1.0 / s2),
            false,
        ),
    ] {
        assert_full_revolve_rim(&arcs, name);
        let p0 = topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(&source), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .expect("interval props");

        let out = fillet_edges(
            &sweep::test_support::at_rest(&source, tol()),
            &arcs,
            iv(r),
            tol(),
        )
        .unwrap_or_else(|e| panic!("{name} carves at Interval, got {e:?}"));
        assert_eq!(out.band_faces.len(), 1, "{name}: one annulus band");
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{name}: tier-3 valid at Interval, got {e:?}"));
        let p1 = topo::mass_properties(
            &out.body,
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .expect("interval props");
        assert_eq!(
            p1.enclosure.volume_pad, 0.0,
            "{name}: every face of the carve is closed-form"
        );

        // The truth: the source volume's own midpoint moved by the hand
        // fill, signed by the material side. The source enclosure is a
        // point on these dyadic fixtures, which is what lets the sum be
        // a truth rather than a second enclosure.
        let fill = wedge_fill(k, da, db, r);
        let delta = if adds { fill } else { -fill };
        assert!(
            p0.enclosure.volume_bracket().hi() - p0.enclosure.volume_bracket().lo() < 1e-12,
            "{name}: the source's own enclosure is a point"
        );
        assert_brackets(
            p1.enclosure.volume_bracket(),
            p0.enclosure.volume_bracket().lo() + delta,
            name,
        );
        // And the SIGN is DEFINITE on whichever side this fixture is —
        // the two directions need different comparisons, and asserting
        // only the adding one would let a straddle pass on the removing
        // side (the enclosures must not overlap either way).
        if adds {
            assert!(
                p1.enclosure.volume_bracket().lo() - p0.enclosure.volume_bracket().hi() > 0.0,
                "{name}: the concave band definitely ADDS material \
                 ({:?} vs {:?})",
                p1.enclosure.volume,
                p0.enclosure.volume
            );
        } else {
            assert!(
                p0.enclosure.volume_bracket().lo() - p1.enclosure.volume_bracket().hi() > 0.0,
                "{name}: the convex band definitely REMOVES material \
                 ({:?} vs {:?})",
                p1.enclosure.volume,
                p0.enclosure.volume
            );
        }
    }
}

/// **The plane×sphere hostless carve at the certified scalar** — the
/// flagship pair, the shape `p4` is about and the one the tour's lily
/// reaches, bracketed against the same hand closed form the `f64` row
/// reads (`test_support::plane_sphere_cut`, one home).
///
/// The hemisphere is the minimal instance: one profile segment per
/// support, so nothing but the rim's own geometry is in the answer.
#[test]
fn the_plane_sphere_hostless_carve_brackets_its_closed_form_at_the_certified_scalar() {
    let r = 0.05;
    let (source, arcs) = repaired(
        keyed::hemisphere_on_flat_base_at::<Interval>(Interval::from_f64(1.0), tol()),
        hemisphere_on_flat_base_rims::EQUATOR,
    );
    let source = topo::test_support::finished("source", source, tol());
    assert_full_revolve_rim(&arcs, "the repaired equator");
    let p0 = topo::mass_properties(&source, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("interval props");
    assert!(
        p0.enclosure.volume_bracket().hi() - p0.enclosure.volume_bracket().lo() < 1e-12,
        "the source's own enclosure is a point"
    );

    let out = fillet_edges(
        &sweep::test_support::at_rest(&source, tol()),
        &arcs,
        iv(r),
        tol(),
    )
    .unwrap_or_else(|e| panic!("the repaired equator carves at Interval, got {e:?}"));
    assert_eq!(out.band_faces.len(), 1, "one annulus band");
    validate_geometric(&out.body, tol()).expect("tier-3 valid at Interval");
    let p1 = topo::mass_properties(
        &out.body,
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("interval props");
    assert_eq!(p1.enclosure.volume_pad, 0.0, "closed-form faces only");

    let removed = plane_sphere_cut(1.0, r);
    assert_brackets(
        p1.enclosure.volume_bracket(),
        p0.enclosure.volume_bracket().lo() - removed,
        "the plane-sphere hostless carve",
    );
    assert!(
        p0.enclosure.volume_bracket().lo() - p1.enclosure.volume_bracket().hi() > 0.0,
        "the convex band definitely REMOVES material ({:?} below {:?})",
        p1.enclosure.volume,
        p0.enclosure.volume
    );
}
