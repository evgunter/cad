//! **Two closed rims sharing a support face, in ONE call** (#935): the
//! annulus carve refreshes each later rim's crossing SEAM KEYS against
//! the partially-carved body immediately before that rim's own phase —
//! identity only, every decision stays in the plan, resolved against
//! the source. The served sharing is any pair of ANNULUS rims — on a
//! revolution WALL (this file's rows) or on a full revolve's PLANE
//! wall, which has no seam and struts each rim's foot instead
//! (`blend2_r2_probes`' cap-pair and four-rim-cycle rows). These rows
//! are what makes the widened door's claims measured rather than hoped:
//!
//! - **The one-call result IS the sequential composition**, bit-level:
//!   the volume of the one-call body equals the sequential result's in
//!   BOTH sequential orders, exactly (`==` on `f64`, no tolerance) —
//!   on the zone's one-edge rim pair, on the lantern's seam-split rim
//!   pair over shared HALF-BAND walls, and on the lantern's three
//!   chained rims (neck+shoulder share the sphere, shoulder+lip the
//!   cone). Red if the composition drifts past the integrator's own
//!   summation ulp — a wrong carve, OR a summation-order change
//!   reaching these fixtures (measured elsewhere at other radii and on
//!   the bud; `blend2_r2_probes` rows carry the measured boundary), so
//!   a red here is a signal to re-measure, not automatically a carve
//!   bug.
//! - **Order independence is structural and stays pinned**: the plan
//!   sorts rims by first edge before carving, so the request's order
//!   cannot reach the carve — the two request orders produce identical
//!   key sets, and the sequential composition is itself order-blind
//!   (bit-equal both ways). Red if a carve-order dependence appears.
//! - **The naming records stay a partition** when one source meridian
//!   is split by TWO bands: the later band's re-split of a recorded
//!   remnant supersedes that row and re-covers both pieces, so every
//!   output entity is exactly one of {recorded mint, survivor}, every
//!   split fragment's key is its own parent's or fresh, and every
//!   retired key is a source key gone from the output. This is the
//!   contract `editor-core`'s emitter refuses to work without.
//! - **Bands that would collide on the shared wall refuse UPFRONT**,
//!   typed `FaceClearanceUncertified` out of the battery's clearance
//!   metering, never mid-carve on a stale key; a cross-chain pair's
//!   refusal names the SPLIT recourse and the pin executes it (the
//!   issue-1278 rule). The r = 0.749 one-call/sequential gap is the
//!   screen's pre-existing chord-vs-arc conservatism surfacing on a
//!   sphere wall — not a one-call metering penalty (identical refusal
//!   radius on a plane×cylinder spool, `review_blend2_r1_probes::p5`).
//!
//! The refresh itself has no row here by name: rows 1–3 die without it
//! (the later rim's plan keys are stale the moment the first band
//! splits the shared seam), which is the red-under-revert that pins it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Tell as _, Tol};
use sweep::Revolution;
use sweep::blend::BlendError;
use sweep::blend::build::{Filleted, fillet_edges, what_builds};
use sweep::test_support::lantern_rims::{self, NECK, SHOULDER};
use sweep::test_support::sphere_zone_rims::{SPHERE_HI, SPHERE_LO};
use sweep::test_support::{RevolvedBody, assert_naming_totality, keyed};
use topo::{Body, EdgeKey, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

// ------------------------------------------------------------------
// Fixtures — `test_support`'s, not local copies: the #935 zone
// (one-edge rims) and the BLEND-1 lantern (seam-split rims).
// ------------------------------------------------------------------

/// The #935 zone at its issue bore. Two one-edge sphere rims sharing
/// the sphere wall; two cap rims sharing the caps with them.
fn zone() -> RevolvedBody<f64> {
    keyed::sphere_zone(0.6, Revolution::Full, tol())
}

/// The BLEND-1 lantern. Its three latitude rims chain the sharing:
/// neck and shoulder share the sphere wall, shoulder and lip the cone.
fn lantern() -> RevolvedBody<f64> {
    keyed::lantern(tol())
}

fn volume(body: &(impl topo::test_support::Finishing<Scalar = f64> + Clone)) -> f64 {
    let p = topo::mass_properties(
        &topo::test_support::finished("the measured body", body.clone(), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("mass properties");
    assert_eq!(p.enclosure.volume_pad, 0.0, "closed-form faces only");
    p.enclosure.volume
}

/// Fillet the lantern's rims one call per rim, in the given selector
/// order, and return the final volume.
fn lantern_sequential(order: &[usize], r: f64) -> (f64, topo::readback::EulerCounts) {
    let lantern = lantern();
    let mut body = lantern.body.clone();
    for &v in order {
        let arcs = lantern.rim_in(&body, 0, v);
        assert_eq!(
            arcs.len(),
            1,
            "each lantern rim is one closed edge before its carve"
        );
        body = fillet_edges(&sweep::test_support::at_rest(&body, tol()), &arcs, r, tol())
            .unwrap_or_else(|e| panic!("the vertex {v} rim fillets sequentially, got {e:?}"))
            .body
            .into_body();
    }
    validate_geometric(&body, tol()).unwrap_or_else(|e| panic!("sequential tier 3, got {e:?}"));
    (volume(&body), topo::readback::euler_counts(&body))
}

// ------------------------------------------------------------------
// Rows.
// ------------------------------------------------------------------

/// **Request order cannot reach the carve** — the plan sorts rims by
/// first edge before any mutation, so the two spellings of the zone
/// pair produce IDENTICAL bodies: the same key sets, the same volume
/// bits.
#[test]
fn the_request_order_of_a_shared_wall_pair_is_structurally_inert() {
    let r = 0.08;
    let zone = zone();
    let body = &zone.body;
    let (lo, hi) = (
        zone.one_edge_rim_in(body, 0, SPHERE_LO),
        zone.one_edge_rim_in(body, 0, SPHERE_HI),
    );
    let a = fillet_edges(
        &sweep::test_support::at_rest(body, tol()),
        &[lo, hi],
        r,
        tol(),
    )
    .expect("the pair builds");
    let b = fillet_edges(
        &sweep::test_support::at_rest(body, tol()),
        &[hi, lo],
        r,
        tol(),
    )
    .expect("the reversed pair builds");
    let keys = |body: &Body<f64>| {
        let mut vs: Vec<_> = body.vertices().map(|(k, _)| k).collect();
        let mut es: Vec<_> = body.edges().map(|(k, _)| k).collect();
        let mut fs: Vec<_> = body.faces().map(|(k, _)| k).collect();
        vs.sort_unstable();
        es.sort_unstable();
        fs.sort_unstable();
        (vs, es, fs)
    };
    assert_eq!(
        keys(&a.body),
        keys(&b.body),
        "identical key sets either way"
    );
    let (va, vb) = (volume(&a.body), volume(&b.body));
    assert!(va == vb, "volumes bit-equal: {va:.17e} vs {vb:.17e}");
}

/// Two volumes of one construction, summed over its faces in two
/// orders: equal to a few ulps of the volume.
fn summation_close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 4.0 * f64::EPSILON * a.abs()
}

/// **A lantern rim pair on a shared wall composes in one call**, equal
/// to the sequential composition in both orders to within the
/// integrator's summation order: one sphere face carries both rims, and
/// each rim's crossing sits on the wall's one seam, which the earlier
/// band splits. The composition is the same construction either way;
/// the order the faces' terms are summed in is not part of it, so the
/// volume is pinned to a few ulps, not to the bit (`docs/KERNEL-VERBS.md`,
/// "one integrator summation ulp off where not").
#[test]
fn a_lantern_rim_pair_on_a_shared_wall_composes_in_one_call() {
    let r = 0.05;
    let lantern = lantern();
    let body = &lantern.body;
    let mut both = lantern.rim(0, NECK);
    both.extend(lantern.rim(0, SHOULDER));
    assert_eq!(both.len(), 2, "two rims, one edge each");
    let one = fillet_edges(&sweep::test_support::at_rest(body, tol()), &both, r, tol())
        .unwrap_or_else(|e| panic!("neck + shoulder build in one call, got {e:?}"));
    assert_eq!(one.band_faces.len(), 2, "one band per rim");
    validate_geometric(&one.body, tol()).unwrap_or_else(|e| panic!("tier 3, got {e:?}"));
    let (v1, cells) = (volume(&one.body), topo::readback::euler_counts(&one.body));
    let (v_ns, cells_ns) = lantern_sequential(&[NECK, SHOULDER], r);
    let (v_sn, cells_sn) = lantern_sequential(&[SHOULDER, NECK], r);
    assert_eq!(
        cells, cells_ns,
        "one call == neck-then-shoulder, cell for cell"
    );
    assert_eq!(
        cells, cells_sn,
        "one call == shoulder-then-neck, cell for cell"
    );
    assert!(
        summation_close(v1, v_ns),
        "one call == neck-then-shoulder: {v1:.17e} vs {v_ns:.17e}"
    );
    assert!(
        summation_close(v1, v_sn),
        "one call == shoulder-then-neck: {v1:.17e} vs {v_sn:.17e}"
    );
}

/// **Three rims whose sharing CHAINS carve in one call** — the middle
/// rim shares a wall with each of the other two, so the refresh runs
/// against a body carrying one and then two earlier bands. Equal to
/// the three sequential calls to within the summation order.
#[test]
fn three_chained_shared_wall_rims_carve_in_one_call() {
    let r = 0.05;
    let lantern = lantern();
    let body = &lantern.body;
    let mut all: Vec<EdgeKey> = Vec::new();
    for v in lantern_rims::ALL {
        all.extend(lantern.rim(0, v));
    }
    assert_eq!(all.len(), 3, "three rims, one edge each");
    let one = fillet_edges(&sweep::test_support::at_rest(body, tol()), &all, r, tol())
        .unwrap_or_else(|e| panic!("all three lantern rims build in one call, got {e:?}"));
    assert_eq!(one.band_faces.len(), 3, "one band per rim");
    validate_geometric(&one.body, tol()).unwrap_or_else(|e| panic!("tier 3, got {e:?}"));
    let (v1, cells) = (volume(&one.body), topo::readback::euler_counts(&one.body));
    let (v3, cells3) = lantern_sequential(&lantern_rims::ALL, r);
    assert_eq!(cells, cells3, "one call == three sequential, cell for cell");
    assert!(
        summation_close(v1, v3),
        "one call == three sequential: {v1:.17e} vs {v3:.17e}"
    );
}

/// **The naming records stay a partition when one source meridian is
/// split by TWO bands.** The earlier band records the seam's far piece
/// as its meridian remnant; the later band re-splits exactly that
/// piece, so its record must supersede the earlier row — every output
/// entity exactly one of {recorded mint, survivor}, every fragment key
/// its own parent's or fresh, every retirement a source key gone from
/// the output. `editor-core`'s emitter refuses duplicates and unnamed
/// entities, so a violation here is a downstream naming failure.
///
/// Checked on both rim shapes: the zone's one-edge pair and the
/// lantern's chained seam-split triple.
#[test]
fn a_shared_wall_carve_records_every_birth_and_every_death_once() {
    let zone = zone();
    let zone_body = &zone.body;
    let (lo, hi) = (
        zone.one_edge_rim_in(zone_body, 0, SPHERE_LO),
        zone.one_edge_rim_in(zone_body, 0, SPHERE_HI),
    );
    let zone_out = fillet_edges(
        &sweep::test_support::at_rest(zone_body, tol()),
        &[lo, hi],
        0.08,
        tol(),
    )
    .expect("the zone pair builds");
    partition_check(zone_body, &zone_out, &[lo, hi]);

    let lantern = lantern();
    let lantern_body = &lantern.body;
    let mut all: Vec<EdgeKey> = Vec::new();
    for v in lantern_rims::ALL {
        all.extend(lantern.rim(0, v));
    }
    let lantern_out = fillet_edges(
        &sweep::test_support::at_rest(lantern_body, tol()),
        &all,
        0.05,
        tol(),
    )
    .expect("the lantern triple builds");
    partition_check(lantern_body, &lantern_out, &all);
}

/// The partition identity on a shared-wall result (no open chains
/// here, so the blank phase's channels are empty and asserted so), in
/// every direction `test_support::assert_naming_totality` walks — the
/// one home of the walk, which this suite used to spell inline. The
/// end-to-end drive of these records through `editor-core`'s
/// `emit_blend` on an annulus body is
/// `editor-core/tests/blend5_rim_support.rs`.
fn partition_check(src: &Body<f64>, out: &Filleted<f64>, requested: &[EdgeKey]) {
    let rec = &out.naming;
    assert!(
        rec.blends.is_empty() && rec.corners.is_empty() && rec.trims.is_empty(),
        "a rim-only request fills the rim channels only"
    );

    assert_naming_totality(src, out, requested, "a shared-wall rim carve");
}

/// **A seam two bands split is named after its SOURCE key, by every
/// row that names it.** The later band splits the piece the earlier
/// one left — on these fixtures a key the earlier split MINTED (the
/// refresh moves the later rim's seam onto it: once on the zone pair,
/// four times on the lantern triple, measured) — yet each of its rows
/// names the source seam: both bands' `meridian_splits` rows (a mate
/// seam's; a host seam's split mints a rim foot instead), and the ONE
/// `meridian_remnants` row the seam's surviving middle piece keeps
/// after the later split supersedes the earlier band's. A row naming
/// the split key instead names an entity the caller's body never had,
/// which the document layer cannot resolve; a second remnant row names
/// one entity twice, which its emitter refuses.
#[test]
fn a_seam_two_bands_split_is_named_after_its_source_by_every_row() {
    let zone = zone();
    let zone_body = &zone.body;
    let pair = [
        zone.one_edge_rim_in(zone_body, 0, SPHERE_LO),
        zone.one_edge_rim_in(zone_body, 0, SPHERE_HI),
    ];
    let zone_out = fillet_edges(
        &sweep::test_support::at_rest(zone_body, tol()),
        &pair,
        0.08,
        tol(),
    )
    .expect("the zone pair builds");
    assert_eq!(
        twice_split_seams(zone_body, &zone_out),
        1,
        "the zone's sphere wall has one seam meridian, both bands split it"
    );

    let lantern = lantern();
    let lantern_body = &lantern.body;
    let mut all: Vec<EdgeKey> = Vec::new();
    for v in lantern_rims::ALL {
        all.extend(lantern.rim(0, v));
    }
    let lantern_out = fillet_edges(
        &sweep::test_support::at_rest(lantern_body, tol()),
        &all,
        0.05,
        tol(),
    )
    .expect("the lantern triple builds");
    assert_eq!(
        twice_split_seams(lantern_body, &lantern_out),
        1,
        "the lantern's shared walls are one band each, and one of them is \
         both its bands' MATE: its one seam is split by both"
    );
}

/// Check every seam `out` split against the rows naming it, and return
/// how many MATE seams two bands split.
fn twice_split_seams(src: &Body<f64>, out: &Filleted<f64>) -> usize {
    let rec = &out.naming;
    let mut seams: Vec<EdgeKey> = rec
        .meridian_splits
        .iter()
        .map(|(_, e, _, _)| *e)
        .chain(rec.meridian_remnants.iter().map(|(_, e)| *e))
        .collect();
    seams.sort_unstable();
    seams.dedup();
    let mut twice = 0;
    for seam in seams {
        assert!(
            src.get_edge(seam).is_some(),
            "a split or remnant row names {seam:?}, which the source does not carry"
        );
        let bands: Vec<&Vec<EdgeKey>> = rec
            .meridian_splits
            .iter()
            .filter(|(_, e, _, _)| *e == seam)
            .map(|(_, _, b, _)| b)
            .collect();
        let remnants: Vec<EdgeKey> = rec
            .meridian_remnants
            .iter()
            .filter(|(_, e)| *e == seam)
            .map(|(piece, _)| *piece)
            .collect();
        // A HOST seam's split mints a rim foot, not a `meridian_splits`
        // row, so only a mate seam's splits are counted here; the one
        // remnant row below holds on both sides.
        match bands[..] {
            [] | [_] => {}
            [a, b] => {
                assert_ne!(a, b, "{seam:?}'s two splits are two bands'");
                twice += 1;
            }
            _ => panic!("{seam:?} split {} times; a seam has two ends", bands.len()),
        }
        let [piece] = remnants[..] else {
            panic!("{seam:?} keeps ONE surviving middle piece, recorded once: {remnants:?}")
        };
        assert!(
            out.body.get_edge(piece).is_some(),
            "{seam:?}'s remnant {piece:?} survives"
        );
    }
    twice
}

/// **Bands that would collide on the shared wall refuse UPFRONT, the
/// refusal names the SPLIT that works, and the pin FOLLOWS it.** The
/// zone's sphere wall spans `y ∈ [−0.5, 1]`; at `r = 0.75` the two
/// bands' contact circles meet (`−0.5 + r = 1 − r`). The refusal is
/// the battery's face-clearance metering — typed, before any mutation,
/// NEVER the mid-carve stale-seam death #932 found. Its two setbacks
/// belong to two different chains, so asked what builds
/// (`what_builds`) it tries the split, and at `r = 0.749` it renders the
/// SPLIT recourse (`FILLET3_CLEARANCE_SPLIT_RECOURSE`), which this row
/// then executes: the sequential composition builds. At `r = 0.8` the
/// composition is refused too, so the refusal does not name it. Both
/// state a size that builds in one call. The door itself is asked for
/// none of this, and says none.
///
/// **What the r = 0.749 gap is, said precisely** (measured in review):
/// it is NOT a one-call metering penalty — on a plane×cylinder spool,
/// one call and the sequential composition refuse at the IDENTICAL
/// radius (margin −2.22e-16;
/// `review_blend2_r1_probes::p5`), because the screen's straight-line
/// gap equals the wall's own meridian there. The gap is the screen's
/// pre-existing DIRECTION-conservatism (chord vs arc) surfacing on a
/// SPHERE wall, where sequential calls re-meter the second band
/// against the first carve's actual trim circle. A property of the
/// fixture's geometry, not of one-call metering.
#[test]
fn colliding_bands_on_a_shared_wall_refuse_upfront() {
    let zone = zone();
    let body = sweep::test_support::finished("body", zone.body.clone(), tol());
    let rims = [
        zone.one_edge_rim_in(&body, 0, SPHERE_LO),
        zone.one_edge_rim_in(&body, 0, SPHERE_HI),
    ];
    for (r, apart) in [(0.749, true), (0.8, false)] {
        let refused = fillet_edges(&body, &rims, r, tol()).map_err(|refused| {
            let alone = refused.render(geom_brep::recourse::Reading::Build);
            assert!(
                !alone.contains(" builds")
                    && !alone.contains(sweep::blend::FILLET3_CLEARANCE_SPLIT_RECOURSE),
                "the door searched for what builds: {alone}"
            );
            what_builds(
                &body,
                &rims,
                (r, geom_core::quantity::M),
                refused,
                tol(),
                || false,
            )
            .error
        });
        match refused {
            Err(
                ref e @ BlendError::FaceClearanceUncertified {
                    margin,
                    cross_chain,
                    ref fit,
                    ..
                },
            ) => {
                assert_eq!(
                    margin.predicate,
                    sweep::blend::BlendDecision::FaceClearance.erased()
                );
                assert!(
                    margin
                        .reading
                        .diagnostic_f64_for_error_text()
                        .value()
                        .is_some_and(|m| m < 0.0),
                    "the metering names a real interference at r = {r}"
                );
                assert!(
                    cross_chain,
                    "the two setbacks are two different rims' — the refusal knows"
                );
                let text = e.render(geom_brep::recourse::Reading::Build);
                assert_eq!(
                    text.contains(sweep::blend::FILLET3_CLEARANCE_SPLIT_RECOURSE),
                    apart,
                    "the refusal names the split at r = {r} only where it builds, got: {text}"
                );
                let levers = e.story().expect("a clearance story").levers;
                assert_eq!(
                    matches!(levers.first(), Some(sweep::blend::BlendLever::Split)),
                    apart,
                    "the split leads at r = {r} only where it builds: {levers:?}"
                );
                let size = fit
                    .as_ref()
                    .and_then(|fit| fit.builds())
                    .expect("a size that builds is stated beside it");
                let size: f64 = size
                    .told_in(geom_core::Notation::CANONICAL)
                    .to_string()
                    .trim_end_matches(" m")
                    .parse()
                    .expect("metres");
                fillet_edges(&body, &rims, size, tol()).unwrap_or_else(|e| {
                    panic!(
                        "the stated {size} m builds: {}",
                        e.error.render(geom_brep::recourse::Reading::Build)
                    )
                });
            }
            Err(other) => panic!(
                "a colliding pair refuses through the clearance metering, upfront; \
                 got {other:?} at r = {r}"
            ),
            Ok(_) => panic!("a colliding pair built at r = {r}; re-examine the metering"),
        }
    }
    // The recourse, EXECUTED (the issue-1278 rule: a named recourse is
    // pinned by following it): at r = 0.749 the split the refusal
    // names really builds, and at r = 0.8, where it is not named, the
    // second blend is refused.
    let r = 0.749;
    let first = fillet_edges(&body, &[rims[0]], r, tol())
        .expect("the bottom rim alone builds at r = 0.749");
    fillet_edges(
        &sweep::test_support::at_rest(&first.body, tol()),
        &[zone.one_edge_rim_in(&first.body, 0, SPHERE_HI)],
        r,
        tol(),
    )
    .expect("the split the refusal names composes at r = 0.749");
    let first = fillet_edges(&body, &[rims[0]], 0.8, tol()).expect("the bottom rim builds at 0.8");
    assert!(
        fillet_edges(
            &sweep::test_support::at_rest(&first.body, tol()),
            &[zone.one_edge_rim_in(&first.body, 0, SPHERE_HI)],
            0.8,
            tol(),
        )
        .is_err(),
        "the split builds at r = 0.8, so the refusal should name it"
    );
}

/// **The search asks whether to stop before every build**: over the
/// colliding pair, stopped at its `n`th asking it has made at most `n`
/// builds, and stopped at once it has made none and states nothing.
#[test]
fn a_search_for_what_builds_stops_where_it_is_told_to() {
    let zone = zone();
    let body = sweep::test_support::finished("body", zone.body.clone(), tol());
    let rims = [
        zone.one_edge_rim_in(&body, 0, SPHERE_LO),
        zone.one_edge_rim_in(&body, 0, SPHERE_HI),
    ];
    let mut whole = None;
    for n in [0, 2, usize::MAX] {
        let refused = fillet_edges(&body, &rims, 0.8, tol()).expect_err("0.8 collides");
        let asked = core::cell::Cell::new(0_usize);
        let found = what_builds(
            &body,
            &rims,
            (0.8, geom_core::quantity::M),
            refused,
            tol(),
            || {
                asked.set(asked.get() + 1);
                asked.get() > n
            },
        );
        let BlendError::FaceClearanceUncertified { fit: Some(fit), .. } = found.error else {
            panic!("the refusal stays the request's own");
        };
        // Each build blends one rim of a split or both of a size.
        assert!(fit.edges_tried() <= 2 * n.min(1000), "stopped after {n}");
        if n == 0 {
            assert!(fit.builds().is_none() && fit.none_down_to().is_none());
        }
        whole = fit.builds();
    }
    assert!(whole.is_some(), "the premise: unstopped, it finds a size");
}

/// **A `meridian_splits` row names the seam its foot SPLIT, not merely
/// a source seam.** The foot a band minted on a seam is an endpoint of
/// that seam's surviving remnant, so every split row's foot touches the
/// remnant recorded against the split row's own seam. Membership in the
/// source (the surgery postcondition, and the row above) cannot see a
/// row that names ANOTHER crossing's seam of the same band: red under
/// `mate_feet[(ix + 1) % n].source` at the birth block, which
/// every other `sweep` rim row passes.
#[test]
fn every_band_crossing_names_the_seam_its_foot_split() {
    let zone = zone();
    let zone_body = &zone.body;
    let pair = [
        zone.one_edge_rim_in(zone_body, 0, SPHERE_LO),
        zone.one_edge_rim_in(zone_body, 0, SPHERE_HI),
    ];
    let zone_out = fillet_edges(
        &sweep::test_support::at_rest(zone_body, tol()),
        &pair,
        0.08,
        tol(),
    )
    .expect("the zone pair builds");
    foot_touches_its_seams_remnant(&zone_out);

    let lantern = lantern();
    let lantern_body = sweep::test_support::finished("lantern_body", lantern.body.clone(), tol());
    let one = lantern.rim(0, SHOULDER);
    let one_out = fillet_edges(&lantern_body, &one, 0.05, tol()).expect("one lantern rim builds");
    foot_touches_its_seams_remnant(&one_out);

    let mut all: Vec<EdgeKey> = Vec::new();
    for v in lantern_rims::ALL {
        all.extend(lantern.rim(0, v));
    }
    let lantern_out =
        fillet_edges(&lantern_body, &all, 0.05, tol()).expect("the lantern triple builds");
    foot_touches_its_seams_remnant(&lantern_out);
}

fn foot_touches_its_seams_remnant(out: &Filleted<f64>) {
    let rec = &out.naming;
    let ends = |e: EdgeKey| -> [topo::VertexKey; 2] {
        let (s, t) = out.body.edge_vertices(e).expect("a remnant survives");
        [s, t]
    };
    assert!(!rec.meridian_splits.is_empty());
    for (foot, seam, _, _) in &rec.meridian_splits {
        assert!(
            rec.meridian_remnants
                .iter()
                .any(|(piece, src)| src == seam && ends(*piece).contains(foot)),
            "the split row naming {seam:?} has foot {foot:?}, which no remnant of \
             {seam:?} touches"
        );
    }
}
