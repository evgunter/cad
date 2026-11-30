//! **The rim door on the bodies consumers actually hold**
//! ([`topo::query::rim_of`]): a revolve's seam-split rims, the repaired
//! pole body, a one-edge rim, a partial revolve's open rim, and the
//! end-to-end row the unit was filed for — the door's answer fed
//! straight to `fillet_edges`, which carves.
//!
//! The door's own contracts (order, rotation, the co-surface and
//! not-an-arc refusals on a hand-assembled body) are rowed in
//! `topo/tests/rim_of.rs`. What is HERE is what only these producers
//! can state: the arcs of one rim minted one per chart, each with its
//! own seam, and two rims on one surface pair.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::common::bead::bead;
use geom_core::{Point3, Tol, Vec3};
use profile::SketchPlane;
use sweep::Revolution;
use sweep::blend::build::fillet_edges;
use sweep::test_support::keyed::{dome, lantern, sphere_zone, waisted};
use sweep::test_support::sphere_zone_rims::BORE_LO;
use sweep::test_support::{
    CircleAt, Within, assert_circle_census, dome_rims, lantern_rims, sphere_zone_rims, waisted_rims,
};
use topo::query::rim_of;
use topo::{Body, EdgeKey, RimBreak, RimError, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

/// The latitude circle a profile vertex `(x, y)` revolves to about
/// the y axis.
fn latitude(x: f64, y: f64) -> CircleAt {
    CircleAt {
        centre: Point3::new(0.0, y, 0.0),
        axis: Vec3::new(0.0, 1.0, 0.0),
        radius: x,
    }
}

/// How far a revolve may put a rim from the circle its profile states:
/// the fixtures state their vertices analytically, and every other
/// circle of these bodies stands orders of magnitude further off.
const ANALYTIC: Within = Within {
    length: 1e-9,
    angle: 1e-9,
};

fn volume(body: &Body<f64>) -> f64 {
    topo::test_support::pinned_volume(
        "mass properties",
        &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
        tol(),
    )
    .volume
}

/// Is `b` a rotation of `a`? (Same length, same cycle, same direction.)
fn is_rotation(a: &[EdgeKey], b: &[EdgeKey]) -> bool {
    a.len() == b.len() && (0..a.len()).any(|k| (0..a.len()).all(|i| a[(i + k) % a.len()] == b[i]))
}

/// **Every rim of every seam-split fixture, from every one of its own
/// arcs, is one rim and one rotation.**
///
/// The corpus half of the door's order claim (`rim_of(b)` is a rotation
/// of `rim_of(a)`), swept rather than sampled: for each rim of each
/// body, seed the door with each of the rim's arcs in turn and require
/// the same cycle every time, starting at the seed.
#[test]
fn every_arc_of_every_rim_names_the_same_cycle_from_wherever_it_starts() {
    let a45 = core::f64::consts::FRAC_1_SQRT_2;
    let mut rims = 0;
    for (name, body, at) in [
        (
            "the lantern",
            lantern(tol()),
            vec![
                (lantern_rims::NECK, 1.0, 0.0),
                (lantern_rims::SHOULDER, 0.8, 0.6),
                (lantern_rims::LIP, 0.2, 1.2),
            ],
        ),
        (
            "the waisted revolve",
            waisted(tol()),
            vec![
                (waisted_rims::BASE, 1.0, 0.0),
                (waisted_rims::WAIST, 0.5, 0.5),
                (waisted_rims::TOP, 1.0, 1.0),
            ],
        ),
        (
            "the dome",
            dome(1.0, tol()),
            vec![
                (dome_rims::BORE_FOOT, 0.5, 0.0),
                (dome_rims::EQUATOR, 1.0, 0.0),
                (dome_rims::SHOULDER, a45, a45),
                (dome_rims::BORE_MOUTH, 0.5, a45),
            ],
        ),
        (
            "the #935 zone",
            sphere_zone(0.5, Revolution::Full, tol()),
            vec![
                (sphere_zone_rims::BORE_LO, 0.5, -0.5),
                (sphere_zone_rims::SPHERE_LO, 3.75f64.sqrt(), -0.5),
                (sphere_zone_rims::SPHERE_HI, 3.0f64.sqrt(), 1.0),
                (sphere_zone_rims::BORE_HI, 0.5, 1.0),
            ],
        ),
    ] {
        for (v, r, y) in at {
            rims += 1;
            let first = rim_of(&body.body, body.rim_seed(0, v))
                .unwrap_or_else(|e| panic!("{name}: the rim at vertex {v} is one rim, got {e}"));
            assert_circle_census(
                &body,
                &first,
                latitude(r, y),
                ANALYTIC,
                &format!("{name}: the rim at vertex {v} is every arc on its circle"),
            );
            for seed in &first {
                let from_seed = rim_of(&body.body, *seed).expect("every arc of a rim names it");
                assert_eq!(from_seed[0], *seed, "{name}: the seed comes first");
                assert!(
                    is_rotation(&first, &from_seed),
                    "{name}: the rim at vertex {v} from {seed:?} is a rotation, \
                     got {from_seed:?} against {first:?}"
                );
            }
        }
    }
    assert_eq!(
        rims, 14,
        "every authored rim of the four bodies is measured"
    );
}

/// **The repaired pole body's plane-hosted rim is still its one edge.**
/// The door reads SURFACE keys, not face keys, so the repair a boolean
/// consumer runs first leaves the rim exactly where it was.
#[test]
fn the_repaired_pole_bodys_rim_is_one_edge_on_one_plane_face() {
    let mut source = lantern(tol());
    source.merge_coplanar_faces(tol()).expect("the repair runs");
    let seed = source.rim_seed(0, lantern_rims::NECK);
    assert_circle_census(
        &source,
        &[seed],
        latitude(1.0, 0.0),
        ANALYTIC,
        "the neck rim is one closed edge",
    );
    assert_eq!(
        rim_of(&source.body, seed).expect("the repaired rim is one rim"),
        [seed],
        "and the door hands back that edge"
    );
}

/// **A one-edge rim is `[edge]`.** The annular revolve's rims are
/// self-closed, so the door's chain walk closes on the first step; the
/// answer is the seed and nothing else.
#[test]
fn a_one_edge_rim_is_the_seed_alone() {
    let body = dome(1.0, tol());
    let equator = body.rim_seed(0, dome_rims::EQUATOR);
    assert_circle_census(
        &body,
        &[equator],
        latitude(1.0, 0.0),
        ANALYTIC,
        "the dome's equator is one closed edge",
    );
    assert_eq!(rim_of(&body.body, equator).unwrap(), [equator]);
}

/// **A partial revolve's rim refuses `NotOneRim`, naming a wedge end.**
/// The honest open-rim instance: the arc is real and it does not close.
/// The refusal names the vertex the walk stopped at — the wedge's end on
/// the seam plane, which is where the lower surface's half-edge runs —
/// instead of handing back a partial set a fillet request would then
/// stall on.
#[test]
fn a_partial_revolves_open_rim_refuses_naming_a_wedge_end() {
    let quarter = sphere_zone(
        0.5,
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        tol(),
    );
    let arc = quarter.rim_seed(0, BORE_LO);
    assert_circle_census(
        &quarter,
        &[arc],
        latitude(0.5, -0.5),
        ANALYTIC,
        "the wedge's bore rim is one open arc",
    );
    // It is OPEN, structurally: its two ends are two vertices.
    let (start, end) = quarter.edge_vertices(arc).unwrap();
    assert_ne!(start, end, "a wedge's rim does not close on itself");
    match rim_of(&quarter.body, arc) {
        Err(RimError::NotOneRim { walked, at, how }) => {
            assert_eq!(walked, [arc], "the walk got no further than the seed");
            assert_eq!(how, RimBreak::Dangles, "the chain ends there");
            assert!(
                at == start || at == end,
                "it stops at one of the arc's ends"
            );
            let p = topo::readback::vertex_point(&quarter.body, at).unwrap();
            assert!(
                p.z.atan2(p.x).abs() < 1e-9,
                "the chain dangles at the wedge's end on the seam plane, at {p:?}"
            );
        }
        other => panic!("an open rim is not one rim, got {other:?}"),
    }

    // The CONTROL, which is what makes the row falsifiable: the same
    // profile revolved FULLY has the same one-arc rim at the same
    // radius and station, and it closes. So the refusal above is about
    // the wedge, not about a door that refuses one-arc rims.
    let full = sphere_zone(0.5, Revolution::Full, tol());
    let closed = full.rim_seed(0, BORE_LO);
    assert_circle_census(
        &full,
        &[closed],
        latitude(0.5, -0.5),
        ANALYTIC,
        "and the full revolve's is one arc too",
    );
    assert_eq!(
        rim_of(&full.body, closed).expect("the full revolve's rim closes"),
        [closed],
        "the same shape of rim, answered rather than refused"
    );
}

/// **The end-to-end row the unit was filed for.** A caller holding a
/// solid of revolution names ONE arc of the rim it wants — the only
/// thing it can name without knowing how the charts split — asks the
/// door, and hands the answer straight to `fillet_edges`, which carves.
/// No scan, no co-surface filter to remember, no partial set.
///
/// Both material sides, because the door is indifferent to them and the
/// recourse that names it promises both: the waisted revolve's waist is
/// concave and its base and top are convex.
#[test]
fn the_doors_answer_feeds_fillet_edges_and_carves_on_either_side() {
    let record = waisted(tol());
    let source = sweep::test_support::finished("source", record.body.clone(), tol());
    let before = volume(&source);
    for (name, v, convex) in [
        ("the concave waist", waisted_rims::WAIST, false),
        ("the convex base", waisted_rims::BASE, true),
        ("the convex top", waisted_rims::TOP, true),
    ] {
        let seed = record.rim_seed(0, v);
        let rim = rim_of(&source, seed).unwrap_or_else(|e| panic!("{name}: one rim, got {e}"));
        assert_eq!(rim.len(), 1, "{name} is one closed edge");
        let out = fillet_edges(&source, &rim, 0.05, tol())
            .unwrap_or_else(|e| panic!("{name}: the door's answer carves, got {e:?}"));
        assert_eq!(out.band_faces.len(), 1, "{name}: one annulus band");
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{name}: tier-3 valid, got {e:?}"));
        let after = volume(&out.body);
        if convex {
            assert!(after < before, "{name}: a convex band removes material");
        } else {
            assert!(after > before, "{name}: a concave band adds material");
        }
    }
}

/// **Two rims on one surface pair: each seed answers its own.** The
/// drilled bead's two faces are one bore cylinder and one sphere zone,
/// and both of its rims lie between those two surface keys. The door
/// walks the chain through the seed, so each rim is answered alone and
/// the other is not a refusal.
#[test]
fn the_drilled_beads_two_rims_on_one_surface_pair_answer_separately() {
    let body = bead(SketchPlane::xy(), 1.0, 0.5, Revolution::Full);
    let sides = |k: EdgeKey| {
        let (a, b) = topo::readback::edge_sides(&body, k).unwrap().surfaces();
        (a.min(b), a.max(b))
    };
    let rim_edges: Vec<EdgeKey> = body
        .edges()
        .map(|(k, _)| k)
        .filter(|&k| {
            let (a, b) = sides(k);
            a != b
        })
        .collect();
    let pairs: BTreeSet<_> = rim_edges.iter().map(|&k| sides(k)).collect();
    assert_eq!(pairs.len(), 1, "every rim edge lies on one surface pair");

    let mut rims: BTreeSet<Vec<EdgeKey>> = BTreeSet::new();
    for &seed in &rim_edges {
        let rim = rim_of(&body, seed).unwrap_or_else(|e| panic!("{seed:?}: one rim, got {e}"));
        assert_eq!(rim[0], seed, "the seed comes first");
        let mut key = rim;
        key.sort();
        rims.insert(key);
    }
    assert_eq!(rims.len(), 2, "two rims on the one pair: {rims:?}");
    let covered: BTreeSet<EdgeKey> = rims.iter().flatten().copied().collect();
    assert_eq!(
        covered.len(),
        rim_edges.len(),
        "the two rims are disjoint and cover every rim edge"
    );
}
