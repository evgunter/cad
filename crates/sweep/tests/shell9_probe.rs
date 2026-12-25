//! **The void door's `Transfers` posture, stage by stage**, on the
//! two operands whose one surface carries a same-surface LATITUDE
//! seam: a drum whose top cap carries a latitude ring (one plane in
//! three faces, the ring between them) and a sphere
//! authored as two cocircular arcs (one sphere in four faces, a seam
//! at `v = π/4`). Each row pins the stage at which the pipeline's
//! output first goes wrong. The drum used to go wrong INSIDE
//! `Body::revert` — a plane's normal was negated and its `Chart`
//! images were not mirrored with it; the reversal now re-states every
//! plane image under the frame reflection, and the drum rows pin that
//! the reverted cavity re-certifies edge for edge and the void door
//! takes it (the reversal's own rows: `revert_plane_charts`). The
//! sphere used to go wrong inside `Body::revert` too — the one-period
//! wrap the forward loop walk parks at a loop's closure sat mid-chain
//! once the loop ran the other way; the reversal now moves each curved
//! loop's anchor with the direction (its own rows:
//! `revert_periodic_wrap`), so the stored rows travel verbatim through
//! the graft and stay continuous on the twins, and the last row reads
//! the verb's rows against a hand re-mint of the same graft.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::Surface;

use super::common::latitude_seam::{
    but_check_12, collinear_cap_drum, graft_recertify_failures, plane_images, split_cavity,
    two_arc_sphere, void_evidence,
};
use super::shell7_common::*;

/// **Drum, stage by stage.** The door's cavity re-certifies edge for
/// edge, and so does its `revert()`: the latitude ring — the only
/// `Chart` image on the PLANE, its `v` channel non-zero, the edge that
/// refused `ChartResidual` at sample 1 while the reversal left it
/// unmirrored — carries the mirrored image now, and the void door, which
/// carries each certificate through the graft verbatim, takes the
/// cavity. A full revolve's plane wall is one face with no radial seam,
/// so the ring is the plane's one image.
#[test]
fn drum_reverted_cavity_re_certifies_and_the_void_door_takes_it() {
    let t = 0.05;
    let body = collinear_cap_drum();
    let cavity = split_cavity(&body, t);
    assert!(
        graft_recertify_failures(&cavity).is_empty(),
        "the cavity re-certifies edge for edge"
    );
    let reverted = cavity.revert().unwrap();
    let failures = graft_recertify_failures(&reverted);
    assert!(
        failures.is_empty(),
        "the reverted cavity re-certifies edge for edge: {failures:?}"
    );
    let on_plane = plane_images(&reverted);
    let circles = on_plane
        .iter()
        .filter(|(k, _)| {
            let e = reverted.get_edge(*k).unwrap();
            let c = reverted
                .get_curve_geom(e.curve)
                .and_then(|g| g.certified())
                .unwrap();
            matches!(c.carrier(), geom::Curve3::Circle(..))
        })
        .count();
    assert_eq!(circles, 1, "the latitude ring's one circle");
    assert_eq!(on_plane.len(), 1, "the ring is the plane's one image");
    // The same insertion `shell` runs, by hand: taken.
    let mut out = body.clone();
    let solids: Vec<_> = body.solids().map(|(k, _)| k).collect();
    topo::insert_voids(&mut out, &solids, cavity, &void_evidence(&reverted))
        .expect("insert_voids takes the reverted cavity");
    assert_eq!(out.shells().count(), 2, "outer + cavity");
}

/// **Sphere, stage by stage.** Every edge re-certifies on the reverted
/// body (the sphere carries its reversal on `Face::sense`, so its
/// images stay right), and the reversal alone reports exactly the
/// complement: the stored rows are key for key the cavity's, and the
/// one-period azimuth wrap the forward walk parked at each lune's
/// closure sits at the reversed closure because the loop's anchor
/// moved with the direction. The graft is taken, copies the rows
/// verbatim onto the twins and carries each loop's anchor through its
/// key map, so the grafted body is tier-3 valid on the carried rows
/// alone, but for check 12 on its hand-cut latitudes: the sphere, its
/// cavity and the graft are construction state, which `revert` and the
/// void door take.
#[test]
fn sphere_reverted_cavity_re_certifies_and_the_grafted_loop_is_continuous() {
    let t = 0.05;
    let body = two_arc_sphere();
    let cavity = split_cavity(&body, t);
    let reverted = cavity.revert().unwrap();
    assert_eq!(
        but_check_12(&reverted, topo::validate_geometric(&reverted, tol())),
        [topo::ValidationError::NegativeVolume {
            solid: reverted.solids().next().expect("one solid").0
        }],
        "revert() alone leaves every stored loop continuous, beside the hand-cut latitude"
    );
    assert!(
        graft_recertify_failures(&reverted).is_empty(),
        "every sphere edge re-certifies on the reverted body"
    );
    let mut out = body.clone();
    let solids: Vec<_> = body.solids().map(|(k, _)| k).collect();
    topo::insert_voids(&mut out, &solids, cavity, &void_evidence(&reverted))
        .expect("the sphere's graft is taken");
    assert!(
        but_check_12(&out, topo::validate_geometric(&out, tol())).is_empty(),
        "the grafted body is tier-3 valid on the carried rows but for its hand-cut latitudes"
    );
}

/// **Drum, the cause isolated — and gone.** On the reverted body the
/// latitude circle's carrier and endpoints are right, and so is the
/// plane chart IMAGE: the reverted plane's `v_ref = normal × u_ref`
/// flipped, and the reversal mirrored the image with it. The stored
/// image certifies verbatim against the reverted plane, and it is the
/// image a fresh derivation from the carrier against that plane
/// produces, sample for sample. (Before the reversal mirrored, the
/// verbatim image refused and the re-derived one was its `v`
/// negation — the measurement that located the defect.)
#[test]
fn drum_reverted_plane_circle_image_is_the_one_a_fresh_derivation_gives() {
    let body = collinear_cap_drum();
    let cavity = split_cavity(&body, 0.05);
    let reverted = cavity.revert().unwrap();
    let band = geom_core::Band::linear(tol()).expect("band");
    let mut circles = 0;
    for (ek, e) in reverted.edges() {
        let curve = reverted
            .get_curve_geom(e.curve)
            .and_then(|g| g.certified())
            .unwrap();
        let geom_brep::EdgeDescription::Chart(c) = curve.description() else {
            continue;
        };
        if !matches!(reverted.get_surface(c.surface), Ok(Surface::Plane { .. }))
            || !matches!(curve.carrier(), geom::Curve3::Circle(..))
        {
            continue;
        }
        circles += 1;
        let (start_v, end_v) = reverted.edge_vertices(ek).unwrap();
        let spec_with = |image: Option<geom_brep::Pcurve<f64>>| geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Chart {
                surface: c.surface,
                image: image.map(Box::new),
                wrap: c.wrap,
                declared: None,
            },
            carrier: geom_brep::StatedCurve::new(curve.carrier().clone()),
            param_start: curve.params().0,
            param_end: curve.params().1,
        };
        let certify = |spec| {
            geom_brep::EdgeCurve::certify(
                spec,
                point(&reverted, start_v),
                point(&reverted, end_v),
                |sk| reverted.get_surface(sk).cloned(),
                geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band,
                geom_brep::NurbsLane::certified(),
            )
        };
        let verbatim = certify(spec_with(Some((*c.pcurve).clone())));
        let rederived = certify(spec_with(None));
        assert!(
            verbatim.is_ok(),
            "{ek:?}: the stored image certifies verbatim on the reverted plane"
        );
        let re = rederived.expect("the re-derived image certifies on the reverted plane");
        let geom_brep::EdgeDescription::Chart(rc) = re.description() else {
            panic!("a chart image")
        };
        for i in 0..9u32 {
            let t = curve.params().0 + (curve.params().1 - curve.params().0) * f64::from(i) / 8.0;
            let (a, b) = (c.pcurve.eval(t), rc.pcurve.eval(t));
            assert!(
                (a.x - b.x).abs() <= 1e-12 && (a.y - b.y).abs() <= 1e-12,
                "{ek:?} sample {i}: stored {a:?} vs re-derived {b:?}"
            );
        }
    }
    assert_eq!(circles, 1, "the latitude ring's one circle");
}

/// **Sphere, the carried rows against a hand re-mint.** The grafted
/// body is tier-3 valid on the rows the graft carried, and a
/// `mint_pcurves` pass over it clears and re-derives them, leaving the
/// body tier-3 valid at the thin solid's closed form (measured with its
/// hand-cut latitudes merged), in each case but for check 12 on those
/// latitudes: construction state, which the void door and the re-mint
/// take. The comparison with `shell`'s own result is gone: `shell` takes
/// a finished operand, which the hand-cut sphere is not.
#[test]
fn sphere_grafted_body_is_tier_3_valid_before_and_after_the_closing_mint() {
    let (r, t) = (1.0, 0.05);
    let body = two_arc_sphere();
    let cavity = split_cavity(&body, t);
    let mut out = body.clone();
    let solids: Vec<_> = body.solids().map(|(k, _)| k).collect();
    let evidence = void_evidence(&cavity);
    topo::insert_voids(&mut out, &solids, cavity, &evidence).expect("the graft is taken");
    assert!(
        but_check_12(&out, topo::validate_geometric(&out, tol())).is_empty(),
        "the grafted body is tier-3 valid on the carried rows, but for check 12"
    );
    topo::mint_pcurves(&mut out, tol()).expect("the re-mint takes the grafted body");
    assert!(
        but_check_12(&out, topo::validate_geometric(&out, tol())).is_empty(),
        "the re-mint restores tier 3, but for check 12"
    );
    let mut merged = out.clone();
    merged
        .merge_coplanar_faces(tol())
        .expect("the hand-cut latitudes merge");
    let props = topo::mass_properties(
        &topo::test_support::finished("the measured body", merged, tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("props");
    let want = 4.0 / 3.0 * PI * (r * r * r - (r - t) * (r - t) * (r - t));
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
        "shell volume {} (pad {}), want {want}",
        props.enclosure.volume,
        props.enclosure.volume_pad
    );
}
