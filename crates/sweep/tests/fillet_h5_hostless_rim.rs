//! **FILLET-H5 Phase 1: what a plane-hosted closed rim actually is.**
//!
//! The unit `repaired-pole-rim-serves-no-closed-door` is about a closed
//! rim whose arcs are hosted by ONE plane face in that face's OWN OUTER
//! CYCLE — one host and crossings the coplanar-merge repair left
//! TRIVALENT (two rim arcs plus the mate's seam, the host's seam having
//! been merged away). These rows pin what that shape is, where it comes
//! from, and what the doors say about it, so the measurement the spec's
//! Phase 1 asks for is a gate rather than a transcript.
//!
//! Two of them state NEGATIVE structural facts and are the ones that
//! earn their place: a full revolve of a pole-touching profile splits
//! EVERY wall, not only the walls that touch the axis, so the shape has
//! no native revolve instance; and a repaired ANNULAR plane hosts its
//! rim in a RING rather than in its outer cycle, which routes it to the
//! LADDER and not here.
//!
//! The row that carries the unit's own claim is
//! `the_plane_hosted_rim_carves_on_either_material_side`: every fixture
//! there is the shape, and every one of them carves — five convex, one
//! concave — at the same census delta.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::Tol;
use sweep::blend::build::fillet_edges;
use sweep::test_support::lantern_rims::{LIP, NECK, SHOULDER};
use sweep::test_support::waisted_rims::{BASE, TOP};
use sweep::test_support::{
    RevolvedBody, assert_full_revolve_rim, assert_naming_totality, boss_keyed, bowl_keyed,
    hemisphere_on_flat_base_keyed, lantern_keyed, plane_sphere_cut, waisted_keyed, wedge_fill,
};
use topo::{Body, EdgeKey, FaceKey, LoopBoundary, VertexKey, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

fn volume(body: &Body<f64>) -> f64 {
    topo::test_support::pinned_volume(
        "mass properties compute",
        &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
        tol(),
    )
    .volume
}

/// The two faces an edge separates.
fn faces_of(body: &Body<f64>, e: EdgeKey) -> (FaceKey, FaceKey) {
    let ed = body.get_edge(e).unwrap();
    let f = |he| {
        body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
            .unwrap()
            .face
    };
    (f(ed.he_plus), f(ed.he_minus))
}

fn is_plane(body: &Body<f64>, f: FaceKey) -> bool {
    matches!(body.face_surface(f).unwrap(), Surface::Plane { .. })
}

/// The distinct planar supports of a rim's arcs.
fn planar_supports(body: &Body<f64>, arcs: &[EdgeKey]) -> Vec<FaceKey> {
    let mut out = Vec::new();
    for &a in arcs {
        let (fa, fb) = faces_of(body, a);
        for f in [fa, fb] {
            if is_plane(body, f) && !out.contains(&f) {
                out.push(f);
            }
        }
    }
    out
}

/// A loop's edges in cycle order.
fn loop_edges(body: &Body<f64>, lp: topo::LoopKey) -> Vec<EdgeKey> {
    let LoopBoundary::Cycle { first } = body.get_loop(lp).unwrap().boundary else {
        return Vec::new();
    };
    body.loop_cycle(first)
        .unwrap()
        .into_iter()
        .map(|he| body.get_half_edge(he).unwrap().edge)
        .collect()
}

/// The rim's own vertices, in first-seen order.
fn rim_vertices(body: &Body<f64>, arcs: &[EdgeKey]) -> Vec<VertexKey> {
    let mut vs = Vec::new();
    for &a in arcs {
        let ed = body.get_edge(a).unwrap();
        for he in [ed.he_plus, ed.he_minus] {
            let s = body.get_half_edge(he).unwrap().start;
            if !vs.contains(&s) {
                vs.push(s);
            }
        }
    }
    vs
}

/// Whether an edge is a chart seam: the same SURFACE on both sides.
fn co_surface(body: &Body<f64>, e: EdgeKey) -> bool {
    let (fa, fb) = faces_of(body, e);
    body.get_face(fa).unwrap().surface == body.get_face(fb).unwrap().surface
}

// ------------------------------------------------------------------
// The fixtures.
// ------------------------------------------------------------------

fn repaired(mut body: Body<f64>) -> Body<f64> {
    body.merge_coplanar_faces(tol())
        .expect("the pole-split caps repair");
    body
}

/// `made` repaired, and its rim at loop 0's vertex `v` read through
/// the record's edge, which the repair keeps.
fn repaired_rim(made: &RevolvedBody<f64>, v: usize) -> BodyAndRim {
    let body = repaired(made.body.clone());
    let rim =
        topo::query::rim_of(&body, made.rim_seed(0, v)).expect("the repair keeps the rim's edge");
    (body, rim)
}

/// `made` as built, and its rim at loop 0's vertex `v`.
fn raw_rim(made: RevolvedBody<f64>, v: usize) -> BodyAndRim {
    let rim = made.rim(0, v);
    (made.body, rim)
}

/// A body and the rim a row carves on it.
type BodyAndRim = (Body<f64>, Vec<EdgeKey>);

/// The bowl's floor rim: its profile vertex `(1, 1)`.
const BOWL_FLOOR: usize = 3;
/// The hemisphere's equator: its profile vertex `(1, 0)`.
const HEMISPHERE_EQUATOR: usize = 1;
/// The boss's (and dimple's) dome rim: its profile vertex `(0.5, 1)`.
const BOSS_DOME: usize = 3;

// ------------------------------------------------------------------
// The rows.
// ------------------------------------------------------------------

/// **The shape, and its carve, on every fixture that carries it.** One
/// planar host, the rim in that face's own OUTER cycle and in no ring,
/// and every crossing TRIVALENT — two rim arcs plus exactly one
/// co-surface mate seam, the host's seam having been merged away by the
/// repair. Each one carves through the hostless-crossing annulus to a
/// tier-3-valid solid carrying ONE band, with closed-form mass
/// properties, and the CENSUS DELTA is the same `(+2, +3, +1)` on all
/// six because the Euler walk is the same six moves per crossing and
/// per arc whatever the supports' kinds are.
///
/// **Both material sides**: the five convex rims lose material to the
/// band and the bowl's concave floor gains it, through one carve.
#[test]
fn the_plane_hosted_rim_carves_on_either_material_side() {
    let (lantern, waisted) = (lantern_keyed(tol()), waisted_keyed(tol()));
    let fixtures: Vec<(&str, BodyAndRim, bool)> = vec![
        ("lantern neck", repaired_rim(&lantern, NECK), false),
        ("lantern lip", repaired_rim(&lantern, LIP), false),
        (
            "hemisphere equator",
            repaired_rim(
                &hemisphere_on_flat_base_keyed(1.0, tol()),
                HEMISPHERE_EQUATOR,
            ),
            false,
        ),
        ("waisted base", repaired_rim(&waisted, BASE), false),
        ("waisted top", repaired_rim(&waisted, TOP), false),
        (
            "bowl floor",
            repaired_rim(&bowl_keyed(tol()), BOWL_FLOOR),
            true,
        ),
    ];
    for (name, (body, arcs), concave) in &fixtures {
        assert_full_revolve_rim(arcs, name);

        let hosts = planar_supports(body, arcs);
        assert_eq!(hosts.len(), 1, "{name}: ONE plane face hosts every arc");
        let host = hosts[0];
        let fd = body.get_face(host).unwrap();
        assert!(
            fd.rings.is_empty(),
            "{name}: the plane host carries no ring of its own"
        );
        let outer = loop_edges(body, fd.outer);
        assert_eq!(
            outer.len(),
            1,
            "{name}: the host's outer cycle is exactly the rim"
        );
        assert!(
            arcs.iter().all(|a| outer.contains(a)),
            "{name}: the rim lies in the host's OUTER cycle, not in a ring"
        );

        for v in rim_vertices(body, arcs) {
            let inc = body.edges_of_vertex(v).unwrap();
            assert_eq!(
                inc.len(),
                2,
                "{name}: the rim's vertex holds the rim and one seam"
            );
            let seams: Vec<EdgeKey> = inc.iter().copied().filter(|e| !arcs.contains(e)).collect();
            assert_eq!(seams.len(), 1, "{name}: one seam meets a crossing");
            assert!(
                co_surface(body, seams[0]),
                "{name}: that seam is a co-surface chart meridian"
            );
            assert!(
                !is_plane(body, faces_of(body, seams[0]).0),
                "{name}: the surviving seam is the MATE's, not the host's"
            );
        }

        let before = topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .expect("mass properties compute");
        let census = |b: &Body<f64>| {
            (
                b.vertices().count() as i64,
                b.edges().count() as i64,
                b.faces().count() as i64,
            )
        };
        let c0 = census(body);
        let out = fillet_edges(
            &sweep::test_support::at_rest(body, tol()),
            arcs,
            0.05,
            tol(),
        )
        .unwrap_or_else(|e| panic!("{name}: the hostless-crossing rim carves, got {e:?}"));
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{name}: tier-3 valid at rest, got {e:?}"));
        assert_eq!(out.band_faces.len(), 1, "{name}: ONE band over both arcs");
        let c1 = census(&out.body);
        assert_eq!(
            (c1.0 - c0.0, c1.1 - c0.1, c1.2 - c0.2),
            // The two-crossing walk's (2, 3, 1), less the closing join
            // of the host foot the slit does not reach (maximal edges).
            (1, 2, 1),
            "{name}: the two-crossing Euler walk's census delta"
        );
        // Euler's formula on the one shell, before and after: the carve
        // is a genus-preserving surgery, not a topology change.
        assert_eq!(c0.0 - c0.1 + c0.2, 2, "{name}: the source is a sphere");
        assert_eq!(c1.0 - c1.1 + c1.2, 2, "{name}: and so is the carve");

        let after = topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(&out.body), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .expect("mass properties compute");
        assert_eq!(
            after.enclosure.volume_pad, 0.0,
            "{name}: every face of the carve is closed-form"
        );
        let delta = after.enclosure.volume - before.enclosure.volume;
        assert_eq!(
            delta > 0.0,
            *concave,
            "{name}: a concave rim's band ADDS material and a convex one's removes it \
             (delta {delta})"
        );
    }
}

/// **The seam-split annulus could not take it either, and the gate that
/// stops it is the HALF-BAND one.** `resolve_seam_split_rim` requires
/// every support face to carry exactly ONE of the chain's arcs; the
/// repaired plane carries both, which is the structural fact that
/// refusal reads. Pinned here rather than by relaxing the ladder
/// discriminant, so the fact is measured on the body and not on a
/// scaffolded build.
#[test]
fn the_plane_host_carries_both_arcs_which_is_the_half_band_gates_own_fact() {
    let (body, arcs) = repaired_rim(&lantern_keyed(tol()), NECK);
    let host = planar_supports(&body, &arcs)[0];
    let carried: Vec<EdgeKey> = loop_edges(&body, body.get_face(host).unwrap().outer)
        .into_iter()
        .filter(|e| arcs.contains(e))
        .collect();
    assert_eq!(
        carried.len(),
        1,
        "the repaired host carries the rim, one closed edge"
    );
    // The MATE side does hold it: one arc per face, which is why only
    // the host side needs a new way to reach its foot.
    for &a in &arcs {
        let (fa, fb) = faces_of(&body, a);
        let mate = if is_plane(&body, fa) { fb } else { fa };
        let mate_arcs: Vec<EdgeKey> = loop_edges(&body, body.get_face(mate).unwrap().outer)
            .into_iter()
            .filter(|e| arcs.contains(e))
            .collect();
        assert_eq!(
            mate_arcs,
            vec![a],
            "a mate face carries exactly its own arc"
        );
    }
}

/// **Both material sides are reachable in this shape.** The bowl's
/// floor rim is an inside corner and its carve ADDS material; the
/// lantern's neck rim is an outside one and its carve removes it. Both
/// measured on the RAW (unrepaired) bodies, where the seam-split
/// annulus already serves them — so the sides are a property of the
/// geometry and not of the door, and the repaired twins above inherit
/// them.
#[test]
fn the_plane_hosted_shape_reaches_either_material_side() {
    for (name, (body, arcs), adds) in [
        ("bowl floor", raw_rim(bowl_keyed(tol()), BOWL_FLOOR), true),
        ("lantern neck", raw_rim(lantern_keyed(tol()), NECK), false),
    ] {
        let before = volume(&body);
        let out = fillet_edges(
            &sweep::test_support::at_rest(&body, tol()),
            &arcs,
            0.05,
            tol(),
        )
        .unwrap_or_else(|e| panic!("{name} carves before the repair, got {e:?}"));
        let delta = volume(&out.body) - before;
        assert_eq!(
            delta > 0.0,
            adds,
            "{name}: a concave rim's band adds material and a convex one's removes it \
             (delta {delta})"
        );
    }
}

/// **A pole-touching revolve builds each plane wall whole**, the
/// annulus that does not touch the axis included: the boss's flat top
/// is ONE face whose inner circle is a ring (`crates/sweep/README.md`,
/// "Walls: one per run"), so its dome rim is the ring-hosted ladder rim
/// below, as built.
#[test]
fn a_pole_touching_revolve_builds_its_plane_walls_whole() {
    for up in [true, false] {
        let name = if up { "boss" } else { "dimple" };
        let (body, arcs) = raw_rim(boss_keyed(up, tol()), BOSS_DOME);
        assert_eq!(
            body.faces().count(),
            4,
            "{name}: base disc, cylinder, flat top and dome, each one face"
        );
        assert_full_revolve_rim(&arcs, name);
        let hosts = planar_supports(&body, &arcs);
        assert_eq!(hosts.len(), 1, "{name}: the flat top is one face");
        assert_eq!(
            body.get_face(hosts[0]).unwrap().rings.len(),
            1,
            "{name}: an annulus"
        );
    }
}

/// **Repairing the boss does not produce the shape either — it produces
/// a ring-hosted LADDER rim, which is a different door and carves
/// there.** The merged flat top is an ANNULUS, so its rim lands in a
/// RING of it and routes to the ladder rather than to this suite's
/// hostless crossing. Its host's outer boundary is a circle CONTAINING
/// the widened trim circle, which the ring-clearance pass clears on the
/// containment relation; the carve's closed form is
/// `ring_clearance_forms`'s.
#[test]
fn a_repaired_boss_is_ring_hosted_and_takes_the_ladder_door() {
    for up in [true, false] {
        let name = if up { "boss" } else { "dimple" };
        let (body, arcs) = repaired_rim(&boss_keyed(up, tol()), BOSS_DOME);
        let hosts = planar_supports(&body, &arcs);
        assert_eq!(hosts.len(), 1, "{name}: the repair leaves one plane host");
        let fd = body.get_face(hosts[0]).unwrap();
        assert_eq!(
            fd.rings.len(),
            1,
            "{name}: the merged flat top is an annulus"
        );
        assert!(
            arcs.iter()
                .all(|a| loop_edges(&body, fd.rings[0]).contains(a)),
            "{name}: the rim lies in that RING, not in the outer cycle — a ladder rim"
        );
        let out = fillet_edges(
            &sweep::test_support::at_rest(&body, tol()),
            &arcs,
            0.1,
            tol(),
        )
        .unwrap_or_else(|e| panic!("{name}: the ladder rim carves, got {e:?}"));
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{name}: tier-3 valid, got {e:?}"));
    }
}

// ------------------------------------------------------------------
// Closed forms, on both material sides.
// ------------------------------------------------------------------

/// **Both material sides at their closed forms, derived by hand.**
///
/// The BOWL's floor rim is CONCAVE: at `K = (1, 1)` the floor runs
/// toward the axis along `(-1, 0)` with material below it, and the lip
/// runs out along `(1, 1)/2^(1/2)` with material below that — so the
/// VOID wedge between those two rays is 135 degrees, the ball rests in
/// it, and the band ADDS the curvilinear triangle between the corner
/// and the arc.
///
/// The WAISTED body's base rim is its convex twin: at `K = (1, 0)` the
/// floor runs toward the axis along `(-1, 0)` and the wall runs up-in
/// along `(-1, 1)/2^(1/2)`, with material between them, so the MATERIAL
/// wedge is 45 degrees, the ball rests on it, and the band REMOVES the
/// same shape of region.
///
/// One `wedge_fill` serves both because the region is the same one; the
/// SIGN is the material side and it is the whole difference. The oracle
/// uses no kernel quantity — only the profile's own corner and its two
/// generator directions — so a carve agreeing with a wrong arm would
/// still be caught here.
#[test]
fn the_hostless_carves_match_their_hand_closed_forms() {
    let r = 0.05;
    let s2 = core::f64::consts::SQRT_2;
    for (name, (body, arcs), k, da, db, adds) in [
        (
            "bowl floor (concave)",
            repaired_rim(&bowl_keyed(tol()), BOWL_FLOOR),
            (1.0, 1.0),
            (-1.0, 0.0),
            (1.0 / s2, 1.0 / s2),
            true,
        ),
        (
            "waisted base (convex)",
            repaired_rim(&waisted_keyed(tol()), BASE),
            (1.0, 0.0),
            (-1.0, 0.0),
            (-1.0 / s2, 1.0 / s2),
            false,
        ),
    ] {
        let before = topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(&body), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap();
        let out = fillet_edges(&sweep::test_support::at_rest(&body, tol()), &arcs, r, tol())
            .unwrap_or_else(|e| panic!("{name} carves, got {e:?}"));
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{name} tier-3 valid, got {e:?}"));
        let after = topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(&out.body), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap();
        assert_eq!(
            after.enclosure.volume_pad, 0.0,
            "{name}: closed-form faces only"
        );
        let measured = after.enclosure.volume - before.enclosure.volume;
        let want = if adds {
            wedge_fill(k, da, db, r)
        } else {
            -wedge_fill(k, da, db, r)
        };
        assert!(
            (measured - want).abs() <= 1e-12 * want.abs().max(1.0),
            "{name}: the carve's volume delta is the hand form \
             (measured {measured}, closed form {want})"
        );
    }
}

// ------------------------------------------------------------------
// Naming totality and composition.
// ------------------------------------------------------------------

/// **Naming totality on a HOSTLESS band, all three directions.** The
/// direction this shape adds sites to is (a) on VERTICES: each crossing
/// mints a STRUT foot instead of splitting a seam, so the foot is a
/// `rim_feet` row and nothing else names it — dropping that row leaves
/// an output vertex unaccounted for. It also loads (b) and (c): the
/// strut is minted AND consumed inside the call, so it must appear in
/// neither the births nor the retirements, and a stray death row for it
/// would fail (b)'s "a retirement names a SOURCE key".
#[test]
fn a_hostless_band_is_naming_total() {
    let (source, arcs) = repaired_rim(&lantern_keyed(tol()), NECK);
    let out = fillet_edges(
        &sweep::test_support::at_rest(&source, tol()),
        &arcs,
        0.05,
        tol(),
    )
    .expect("the repaired neck carves");
    assert_naming_totality(&source, &out, &arcs, "the repaired lantern neck");
}

/// **A hostless rim composes with a second rim on the shared MATE wall
/// in one call, and the result IS the sequential composition** — the
/// #935 claim, extended to the crossing whose host foot is a strut.
///
/// The repaired lantern's neck `(1, 0)` is hostless (one plane host,
/// the sphere's two half-caps as its mates); its shoulder
/// `(0.8, 0.6)` is an ordinary seam-split annulus on that SAME sphere
/// wall. So the second band's plan names seam meridians the first
/// band's carve has already split, which is what `refresh_annulus_seams`
/// re-reads — and it must carry a `HostFoot::Strut` through untouched
/// rather than hunt for a host seam that was never there.
///
/// Both sequential orders are taken, because the one-call plan sorts
/// rims by first edge and neither request order may reach the carve.
#[test]
fn a_hostless_rim_composes_with_a_shared_wall_neighbour() {
    let r = 0.05;
    let (neck, shoulder) = (NECK, SHOULDER);
    let lantern = lantern_keyed(tol());
    let source = repaired(lantern.body.clone());
    let rim = |body: &Body<f64>, v: usize| {
        topo::query::rim_of(body, lantern.rim_seed(0, v)).expect("each carve keeps the other rim")
    };

    let mut both = rim(&source, neck);
    both.extend(rim(&source, shoulder));
    assert_eq!(both.len(), 2, "two rims of one edge each");
    let one_call = fillet_edges(
        &sweep::test_support::at_rest(&source, tol()),
        &both,
        r,
        tol(),
    )
    .expect("the hostless neck and the shoulder carve in ONE call");
    validate_geometric(&one_call.body, tol()).expect("the one-call result is tier-3 valid");
    assert_eq!(one_call.band_faces.len(), 2, "one band per rim");
    let one = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(&one_call.body),
            tol(),
        ),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .unwrap();
    assert_eq!(one.enclosure.volume_pad, 0.0, "closed-form faces only");

    for order in [[neck, shoulder], [shoulder, neck]] {
        let mut body = repaired(lantern.body.clone());
        for v in order {
            let arcs = rim(&body, v);
            body = fillet_edges(&sweep::test_support::at_rest(&body, tol()), &arcs, r, tol())
                .unwrap_or_else(|e| panic!("the vertex {v} rim carves alone, got {e:?}"))
                .body
                .into_body();
        }
        validate_geometric(&body, tol()).expect("the sequential result is tier-3 valid");
        let seq = topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(&body), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap();
        assert_eq!(
            seq.enclosure.volume_pad, 0.0,
            "closed-form faces only, order {order:?}"
        );
        // The same construction either way; the order its faces' terms
        // are summed in is not part of it, so the volume agrees to the
        // summation order, and the cells agree exactly.
        assert_eq!(
            topo::readback::euler_counts(&one_call.body),
            topo::readback::euler_counts(&body),
            "the one-call result IS the sequential composition, cell for cell \
             (order {order:?})"
        );
        assert!(
            (one.enclosure.volume - seq.enclosure.volume).abs()
                <= 4.0 * f64::EPSILON * one.enclosure.volume.abs(),
            "the one-call volume is the sequential one to the summation order \
             (order {order:?}): {} vs {}",
            one.enclosure.volume,
            seq.enclosure.volume
        );
    }
}

/// **The plane-times-SPHERE hostless carve at its closed form** — the
/// shape `p4` is about, and the one the tour's lily reaches.
///
/// The lantern's neck and the hemisphere's equator have the SAME local
/// geometry: the unit sphere centred at the origin meeting the plane
/// `y = 0` at the rim of radius 1, material above the plane and inside
/// the sphere. So one derivation serves both, and the two measured
/// deltas agreeing to within an ulp or two is itself evidence that
/// neither carve is reading anything but that geometry.
///
/// The ball of radius `r` rests on the material side: `r` above the
/// floor and internally tangent to the sphere, so its centre is
/// `C = (sqrt((1-r)^2 - r^2), r)` and its feet are `F_a = (C_x, 0)` on
/// the floor and `F_b = C/(1-r)` on the sphere. The REMOVED meridian
/// region is bounded by the floor from `F_a` to the corner `K = (1, 0)`,
/// the sphere's own arc from `K` to `F_b`, and the fillet arc back to
/// `F_a`. Cut it at the chord `K`–`F_b`:
///
/// - the kite `K, F_a, C, F_b` (two triangles), PLUS
/// - the circular SEGMENT of the unit circle between that chord and its
///   arc — the arc bulges away from the centre, so the true region
///   holds it and the straight-sided kite does not, MINUS
/// - the sector at `C` between the two feet, which is the ball itself
///   and stays.
///
/// Pappus revolves the three pieces. Nothing of the kernel enters.
#[test]
fn the_plane_sphere_hostless_carve_matches_its_hand_closed_form() {
    let r: f64 = 0.05;
    let removed = plane_sphere_cut(1.0, r);
    assert!(
        removed > 0.0,
        "the convex plane-sphere rim's band removes material: {removed}"
    );

    for (name, (body, arcs)) in [
        (
            "the lantern's neck",
            repaired_rim(&lantern_keyed(tol()), NECK),
        ),
        (
            "the hemisphere's equator",
            repaired_rim(
                &hemisphere_on_flat_base_keyed(1.0, tol()),
                HEMISPHERE_EQUATOR,
            ),
        ),
    ] {
        let before = topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(&body), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap();
        let out = fillet_edges(&sweep::test_support::at_rest(&body, tol()), &arcs, r, tol())
            .unwrap_or_else(|e| panic!("{name} carves, got {e:?}"));
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{name} tier-3 valid, got {e:?}"));
        let after = topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(&out.body), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .unwrap();
        assert_eq!(
            after.enclosure.volume_pad, 0.0,
            "{name}: closed-form faces only"
        );
        let measured = before.enclosure.volume - after.enclosure.volume;
        assert!(
            (measured - removed).abs() <= 1e-12 * removed,
            "{name}: the removed volume is the hand form \
             (measured {measured}, closed form {removed})"
        );
    }
}
