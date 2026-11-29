//! **BLEND-2 (#935) — independent review probes, lane r2.** These rows
//! re-derive the PR's equality claims off the PR's own fixture radii,
//! and push the served door onto shapes the unit's suite did not touch:
//! a pair of annulus rims whose SHARED support is a PLANE CAP (not a
//! revolution wall), a four-rim request whose sharing closes a CYCLE
//! through two caps and two walls, and a pip sunk into a revolve's cap
//! through the public boolean door.
//!
//! Probe rows, not unit rows: they pin what the review MEASURED, and a
//! future door that widens or narrows any of it should flip them
//! deliberately, with the same disclosure discipline the unit's own
//! flipped pins carry.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec3};
use sweep::Revolution;
use sweep::blend::build::{Filleted, fillet_edges};
use sweep::test_support::lantern_rims::{LIP, NECK, SHOULDER};
use sweep::test_support::sphere_zone_rims::{BORE_HI, BORE_LO, SPHERE_HI, SPHERE_LO};
use sweep::test_support::{RevolvedBody, finished, revolved_about_y};
use topo::{Body, EdgeKey, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

fn v(x: f64, y: f64, bulge: f64) -> (Point2<f64>, f64) {
    (Point2::new(x, y), bulge)
}

/// The #935 zone at the issue bore — `test_support`'s fixture (homed
/// there in the fix pass; this suite's independent authoring moved
/// with it).
fn zone() -> RevolvedBody<f64> {
    sweep::test_support::sphere_zone_keyed(0.6, Revolution::Full, tol())
}

/// The BLEND-1 lantern — `test_support`'s fixture.
fn lantern() -> RevolvedBody<f64> {
    sweep::test_support::lantern_keyed(tol())
}

/// The zone's four closed rims by the profile vertex each revolves
/// from: the two sphere rims and the two bore rims.
const ZONE_SPHERE_LO: usize = SPHERE_LO;
const ZONE_SPHERE_HI: usize = SPHERE_HI;
const ZONE_BORE_LO: usize = BORE_LO;
const ZONE_BORE_HI: usize = BORE_HI;

fn volume(body: &Body<f64>) -> f64 {
    let p = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("mass properties");
    assert_eq!(p.enclosure.volume_pad, 0.0, "closed-form faces only");
    p.enclosure.volume
}

/// Fillet `rec`'s rims at the vertices `order` one call per rim, in
/// order, on the running result from `src` — each rim read through its
/// recorded edge, which every earlier carve keeps.
fn sequential(src: &Body<f64>, rec: &RevolvedBody<f64>, order: &[usize], r: f64) -> f64 {
    let mut body = src.clone();
    for &sel in order {
        let arcs = topo::query::rim_of(&body, rec.rim_seed(0, sel))
            .unwrap_or_else(|e| panic!("rim {sel:?} still selectable, got {e}"));
        assert!(!arcs.is_empty(), "rim {sel:?} still selectable");
        body = fillet_edges(&sweep::test_support::at_rest(&body, tol()), &arcs, r, tol())
            .unwrap_or_else(|e| panic!("rim {sel:?} fillets sequentially at r = {r}, got {e:?}"))
            .body
            .into_body();
    }
    validate_geometric(&body, tol()).unwrap_or_else(|e| panic!("sequential tier 3, got {e:?}"));
    volume(&body)
}

/// **P1 — the zone-pair equality, OFF the unit's fixture radius.** The
/// unit pins bit-equality at r = 0.08. MEASURED here: at r = 0.11 and at
/// r = 0.3 the lo-then-hi sequential order lands ONE ULP away
/// (1.59492284689684940e1 vs …922e1 at 0.11) while hi-then-lo stays
/// bit-equal — the summation-order mechanism the PR discloses on the
/// bud demo reaches the kernel's own fixture. So the bit-level claim is
/// a per-fixture measurement, not a door property, exactly as the PR
/// body's "not universally" hedge states; this row pins the measured
/// boundary: within 2 ε_machine relative at both radii, one call ON one
/// sequential order.
#[test]
fn r2_p1_zone_pair_equality_off_the_fixture_radius() {
    let z = zone();
    let body = sweep::test_support::finished("body", z.body.clone(), tol());
    let (lo, hi) = (
        z.one_edge_rim(0, ZONE_SPHERE_LO),
        z.one_edge_rim(0, ZONE_SPHERE_HI),
    );
    for (r, exact) in [(0.11, false), (0.3, false)] {
        let one = fillet_edges(&body, &[lo, hi], r, tol())
            .unwrap_or_else(|e| panic!("the pair builds at r = {r}, got {e:?}"));
        validate_geometric(&one.body, tol()).unwrap_or_else(|e| panic!("tier 3, got {e:?}"));
        let v1 = volume(&one.body);
        let v_ab = sequential(&body, &z, &[ZONE_SPHERE_LO, ZONE_SPHERE_HI], r);
        let v_ba = sequential(&body, &z, &[ZONE_SPHERE_HI, ZONE_SPHERE_LO], r);
        if exact {
            assert!(
                v1 == v_ab && v1 == v_ba,
                "bit-equal both orders at r = {r}: {v1:.17e} vs {v_ab:.17e} / {v_ba:.17e}"
            );
        } else {
            let ulp = 2.0 * f64::EPSILON * v1;
            assert!(
                (v1 - v_ab).abs() <= ulp && (v1 - v_ba).abs() <= ulp,
                "within a summation ulp at r = {r}: {v1:.17e} vs {v_ab:.17e} / {v_ba:.17e}"
            );
            assert!(
                v1 == v_ab || v1 == v_ba,
                "one call still lands ON one sequential order at r = {r}"
            );
        }
    }
}

/// **P2 — the lantern triple's equality holds off the fixture radius.**
#[test]
fn r2_p2_lantern_triple_equality_off_the_fixture_radius() {
    let rims = [NECK, SHOULDER, LIP];
    let z = lantern();
    let body = z.body.clone();
    let r = 0.04;
    let mut all: Vec<EdgeKey> = Vec::new();
    for sel in rims {
        all.extend(z.rim(0, sel));
    }
    let one = fillet_edges(&sweep::test_support::at_rest(&body, tol()), &all, r, tol())
        .unwrap_or_else(|e| panic!("the triple builds at r = {r}, got {e:?}"));
    validate_geometric(&one.body, tol()).unwrap_or_else(|e| panic!("tier 3, got {e:?}"));
    let v1 = volume(&one.body);
    let v3 = sequential(&body, &z, &rims, r);
    assert!(v1 == v3, "bit-equal at r = {r}: {v1:.17e} vs {v3:.17e}");
}

/// **P3 — two annulus rims sharing a PLANE CAP compose in one call.**
/// The unit's fixtures all share revolution walls (sphere, cone); the
/// zone's top cap, a plane annulus, is shared by the top sphere rim (its
/// outer cycle) and the bore's top rim (its ring). The composition lands bit-equal on the bore-first
/// sequential order and one summation ulp off the sphere-first order
/// (1.59657466438555087e1 vs …051e1), the same integrator mechanism as
/// P1's off-radius point.
#[test]
fn r2_p3_two_rims_sharing_a_plane_cap_compose_in_one_call() {
    let z = zone();
    let body = z.body.clone();
    let r = 0.08;
    let (sph, bore) = (
        z.one_edge_rim(0, ZONE_SPHERE_HI),
        z.one_edge_rim(0, ZONE_BORE_HI),
    );
    let one = fillet_edges(
        &sweep::test_support::at_rest(&body, tol()),
        &[sph, bore],
        r,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the cap-sharing pair builds in one call, got {e:?}"));
    assert_eq!(one.band_faces.len(), 2, "one band per rim");
    validate_geometric(&one.body, tol()).unwrap_or_else(|e| panic!("tier 3, got {e:?}"));
    let v1 = volume(&one.body);
    let v_ab = sequential(&body, &z, &[ZONE_SPHERE_HI, ZONE_BORE_HI], r);
    let v_ba = sequential(&body, &z, &[ZONE_BORE_HI, ZONE_SPHERE_HI], r);
    let ulp = 2.0 * f64::EPSILON * v1;
    assert!(
        (v1 - v_ab).abs() <= ulp && (v1 - v_ba).abs() <= ulp,
        "within a summation ulp both orders: {v1:.17e} vs {v_ab:.17e} / {v_ba:.17e}"
    );
    assert!(
        v1 == v_ab || v1 == v_ba,
        "one call lands ON one sequential order"
    );
}

/// **P4 — a four-rim request whose sharing closes a CYCLE.** All four
/// zone rims in one call: sphere-lo shares the sphere wall with
/// sphere-hi and the bottom cap with bore-lo; sphere-hi shares the top
/// cap with bore-hi; the two bore rims share the bore cylinder. Every
/// later rim's refresh runs against a body carrying up to three earlier
/// bands, on caps and walls both.
#[test]
fn r2_p4_four_rims_in_a_sharing_cycle_compose_in_one_call() {
    let z = zone();
    let body = z.body.clone();
    let r = 0.08;
    let all: Vec<EdgeKey> = [ZONE_SPHERE_LO, ZONE_SPHERE_HI, ZONE_BORE_LO, ZONE_BORE_HI]
        .into_iter()
        .map(|sel| z.one_edge_rim(0, sel))
        .collect();
    let one = fillet_edges(&sweep::test_support::at_rest(&body, tol()), &all, r, tol())
        .unwrap_or_else(|e| panic!("the four-rim cycle builds in one call, got {e:?}"));
    assert_eq!(one.band_faces.len(), 4, "one band per rim");
    validate_geometric(&one.body, tol()).unwrap_or_else(|e| panic!("tier 3, got {e:?}"));
    let v1 = volume(&one.body);
    let v_a = sequential(
        &body,
        &z,
        &[ZONE_SPHERE_LO, ZONE_SPHERE_HI, ZONE_BORE_LO, ZONE_BORE_HI],
        r,
    );
    let v_b = sequential(
        &body,
        &z,
        &[ZONE_BORE_HI, ZONE_SPHERE_LO, ZONE_BORE_LO, ZONE_SPHERE_HI],
        r,
    );
    // Bit-equal to both orders while every face was read about the world
    // origin. Each face is now read about a vertex of its shell, the
    // first loop point in the shell's stored face order, and the two
    // orders store the result's faces differently: the call lands ON
    // the first order and one summation ulp off the second
    // (1.59509590458337787e1 vs …769e1), P3's shape.
    let ulp = 2.0 * f64::EPSILON * v1;
    assert!(
        (v1 - v_a).abs() <= ulp && (v1 - v_b).abs() <= ulp,
        "within a summation ulp both orders: {v1:.17e} vs {v_a:.17e} / {v_b:.17e}"
    );
    assert!(
        v1 == v_a || v1 == v_b,
        "one call lands ON one sequential order"
    );
}

/// The partition identity of `blend_tworims::partition_check`, carried
/// here (a review-probe copy of that suite's private helper, declared)
/// so the CAP-seam retire path — which the unit's own partition rows
/// never reach — is held to the same records-are-a-partition contract.
fn partition_check(src: &Body<f64>, out: &Filleted<f64>) {
    let rec = out.naming.as_ref().expect("the surgery keeps its records");
    let mut minted_e: Vec<EdgeKey> = rec
        .rim_trims
        .iter()
        .map(|(e, _, _)| *e)
        .chain(rec.meridian_remnants.iter().map(|(e, _)| *e))
        .chain(rec.slits.iter().map(|(e, _, _)| *e))
        .collect();
    let n = minted_e.len();
    minted_e.sort_unstable();
    minted_e.dedup();
    assert_eq!(n, minted_e.len(), "a mint was recorded twice");
    let fragments: Vec<(EdgeKey, EdgeKey)> = rec
        .meridian_remnants
        .iter()
        .copied()
        .chain(rec.slits.iter().map(|(e, m, _)| (*e, *m)))
        .collect();
    for e in &minted_e {
        match fragments.iter().find(|(k, _)| k == e) {
            Some((_, parent)) => assert!(
                e == parent || src.get_edge(*e).is_none(),
                "a split fragment carries a key that is neither its parent's nor fresh"
            ),
            None => assert!(src.get_edge(*e).is_none(), "a minted edge reused a key"),
        }
    }
    for (e, _) in out.body.edges() {
        assert!(
            minted_e.contains(&e) || src.get_edge(e).is_some(),
            "an output edge is neither minted nor a survivor"
        );
    }
    for e in &rec.dead.edges {
        assert!(
            src.get_edge(*e).is_some(),
            "a retired edge is not a source key"
        );
        assert!(out.body.get_edge(*e).is_none(), "a retired edge survived");
    }
}

/// **P3b/P4b — the naming records stay a partition on the cap-sharing
/// pair and the four-rim cycle**, where the retire/re-cover path runs
/// on a plane cap shared by two rims and on up to three earlier bands.
#[test]
fn r2_p34_cap_and_cycle_carves_keep_the_records_a_partition() {
    let z = zone();
    let body = sweep::test_support::finished("body", z.body.clone(), tol());
    let pair: Vec<EdgeKey> = [ZONE_SPHERE_HI, ZONE_BORE_HI]
        .into_iter()
        .map(|sel| z.one_edge_rim(0, sel))
        .collect();
    let out = fillet_edges(&body, &pair, 0.08, tol()).expect("the cap pair builds");
    partition_check(&body, &out);

    let all: Vec<EdgeKey> = [ZONE_SPHERE_LO, ZONE_SPHERE_HI, ZONE_BORE_LO, ZONE_BORE_HI]
        .into_iter()
        .map(|sel| z.one_edge_rim(0, sel))
        .collect();
    let out = fillet_edges(&body, &all, 0.08, tol()).expect("the four-rim cycle builds");
    partition_check(&body, &out);
}

/// **P5 — the pip-on-a-revolve-cap fixture builds.** A die-style pip
/// ball sunk into the zone's top cap through the public `subtract`
/// door: the review measured it refusing at the curved pierce door, and
/// the crossing layer's circle × sphere lane now decides the ball's
/// meridians against the zone's sphere face (wholly inside it — no
/// crossing), so the subtract builds a cap face carrying a pip ring
/// inside its revolution-wall outer cycle. A face carrying both a ring
/// rim and an outer-cycle rim is rowed by
/// `ring_clearance_forms::the_bosss_two_rims_carve_together_and_compose_sequentially`.
#[test]
fn r2_p5_the_pip_on_a_revolve_cap_builds() {
    use topo::boolean::subtract;
    let zone_body = finished("the zone", zone().body, tol());
    // A pole-touching ball of radius 0.12, revolved at the origin then
    // translated onto the cap: center (1.15, 1.07, 0), so it dips
    // 0.05 below the cap plane y = 1 — a die pip's shape.
    let (rb, dip) = (0.12f64, 0.05f64);
    let ball = revolved_about_y(
        vec![v(0.0, -rb, 1.0), v(0.0, rb, 0.0)],
        Revolution::Full,
        tol(),
    );
    let map = geom_core::Affine3::translation(Vec3::new(1.15, 1.0 + rb - dip, 0.0));
    let placed = topo::transform_rigid(&ball, &geom_core::test_support::rigid(&map, tol()))
        .expect("a rigid translate");
    let placed = finished("the placed ball", placed, tol());
    let out = subtract(&zone_body, &placed, tol())
        .unwrap_or_else(|e| panic!("the pip-on-a-revolve-cap subtract builds, got {e:?}"));
    let body = &out.body().expect("material remains").body;
    validate_geometric(body, tol()).unwrap_or_else(|e| panic!("tier-3 valid, got {e:?}"));
    let pip = core::f64::consts::PI * dip.powi(2) * (3.0 * rb - dip) / 3.0;
    let want = volume(&zone_body) - pip;
    let got = volume(body);
    assert!(
        (got - want).abs() <= 1e-9 * want,
        "the zone less one spherical cap of height {dip}: {want}, got {got}"
    );
}
