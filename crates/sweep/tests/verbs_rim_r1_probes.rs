//! **Review probes for the closed-rim lever arm** — an independent
//! derivation of what the VERBS-RIM unit claims, written against the
//! public battery/build API rather than against the diff.
//!
//! The rows, and what makes each go RED:
//! - **Straight edges meter bit-identically to the endpoint chord**:
//!   the reduction property is asserted at the bit level on randomized
//!   boxes — red the moment the lever functional moves a plane–plane
//!   path at all.
//! - **Closed circular rims meter their diameter, and never more than
//!   arc length**: the honesty and soundness halves of the ruling, on
//!   randomized radii — red if the lever collapses again OR if it ever
//!   over-reports.
//! - **The #554 pair at randomized geometry**: full and partial
//!   revolves of one profile DECIDE the same dihedral — red if the
//!   closed form regresses to a zero wedge. Past that decision the
//!   closed rim's band is built and the open arc reaches its unbuilt
//!   end, an open chain's curved link (`UnsupportedChain`).
//! - **The detector differential**: a co-surface seam meridian still
//!   reads Zero at margin exactly 0.0 — red if the fix removed the
//!   detector rather than the false positive.
//! - **A closed one-edge chain has no junctions**: the structural fact
//!   the explicit wrap-around G1 site rests on — red if the walk
//!   starts minting junctions for self-closed links.
//! - **The newly reachable frontier builds**: a convex plane–sphere
//!   closed rim PASSES the battery (it used to decide a zero wedge
//!   before any construction) and `fillet_edges` mints its annulus
//!   band — red if a one-edge rim stops reaching, or stops building
//!   at, the surgery's closed-chain door.
//! - **An open arc just under a full period decides at an honest
//!   lever**: sweep 2π − 0.0032 leaves an endpoint chord of ~0.003·r
//!   (the old lever) while the max pairwise chord meters ~2r; a
//!   near-tangent corner (kink ~1e-6 rad) then sits IN the ambiguity
//!   band at the old lever and decides definitely at the new one —
//!   red (an `Escalated`, or a tangency, instead of the decided corner
//!   refusal) if the lever regresses to the endpoint chord on open
//!   arcs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/sweep/src/blend/",
    // The vertex doors every blend corner reads its incident edges and
    // faces through.
    "crates/topo/src/body.rs",
    "crates/sweep/src/revolve/",
    "crates/sweep/src/extrude.rs",
    "crates/sweep/src/test_support.rs",
    "crates/geom-core/src/predicate.rs",
    // The fixtures this suite builds its bodies from: a change there is a
    // change to what every row here asserts on.
    "crates/sweep/tests/common/",
];

use crate::common::approx::band;
use geom::SurfaceKind;
use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::blend::battery::{BlendRequest, run_battery};
use sweep::blend::build::fillet_edges;
use sweep::blend::{BlendError, ChainClosure, Convexity};
use sweep::test_support::dome_rims::EQUATOR;
use sweep::test_support::{RevolvedBody, cube, keyed, revolved_about_y};
use test_utils::fuzz;
use topo::query::{self, SurfaceKindSet};
use topo::{Body, EdgeKey};

fn tol() -> Tol {
    Tol::witness()
}

/// Revolve a closed sketch loop about the sketch y-axis.
fn revolved(verts: Vec<(Point2<f64>, f64)>, rev: Revolution<f64>) -> Body<f64> {
    revolved_about_y(verts, rev, tol())
}

/// Whether an edge is closed: its `he_plus` returns to its own start.
fn closed_edge(body: &Body<f64>, edge: EdgeKey) -> bool {
    let (start, end) = body.edge_vertices(edge).unwrap();
    start == end
}

/// Every edge matching a two-sided support predicate and a closedness
/// requirement.
/// Every edge of the requested closedness whose two supports have kinds
/// drawn one from each set — the kernel's own unordered adjacency
/// predicate, asked at the fixture seat.
fn find_edges(
    body: &Body<f64>,
    closed: bool,
    a: SurfaceKindSet,
    b: SurfaceKindSet,
) -> Vec<EdgeKey> {
    query::all_edges(body)
        .into_iter()
        .filter(|k| closed_edge(body, *k) == closed && query::edge_adjacent_matches(body, *k, a, b))
        .collect()
}

/// The endpoint chord of an edge's carrier — the OLD lever functional,
/// restated as this suite's oracle for the reduction claim only (on a
/// straight edge the ruling requires the new lever to equal it at the
/// bit level).
fn endpoint_chord(body: &Body<f64>, edge: EdgeKey) -> f64 {
    let e = body.get_edge(edge).unwrap();
    let c = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
    let (t0, t1) = c.params();
    (c.carrier().eval(t1) - c.carrier().eval(t0)).norm()
}

/// A neck-and-flare ring at neck radius `a`: cylinder wall meeting a
/// cone wall at a 30° dihedral on a latitude rim of radius `a`. The
/// profile is annular (off the axis) so the full revolve mints CLOSED
/// latitude rims.
fn neck_flare(a: f64, rev: Revolution<f64>) -> Body<f64> {
    let t30 = (30.0f64).to_radians().tan();
    revolved(
        vec![
            (Point2::new(0.2 * a, 0.0), 0.0),
            (Point2::new(a, 0.0), 0.0),
            (Point2::new(a, 1.0), 0.0),
            (Point2::new(a - t30, 2.0), 0.0),
            (Point2::new(0.2 * a, 2.0), 0.0),
        ],
        rev,
    )
}

/// A dome ring at sphere radius `r`: a sphere zone from the equator up
/// 45°, on a flat base annulus, bored through so the profile stays
/// annular. Its equator rim is ONE closed plane–sphere edge of radius
/// `r`, and the battery PASSES it (Convex) — the fixture that reads
/// `Link::arm_len` back out of a verdict.
fn dome(r: f64) -> RevolvedBody<f64> {
    keyed::dome(r, tol())
}

/// A spherical boss of radius `r` rising out of a plate's top face —
/// the concave closed-rim fixture (plate top y = r/2 cuts the sphere
/// at rim radius r·√3/2; bored on-axis so the profile stays annular).
/// Its root ring is [`BOSS_ROOT`]'s rim.
fn boss(r: f64) -> RevolvedBody<f64> {
    let c = 0.5 * r;
    let rim_r = r * (3.0f64).sqrt() / 2.0;
    let b = 0.2 * r;
    let bore_y = (r * r - b * b).sqrt();
    let sweep = (0.2f64).acos() - core::f64::consts::FRAC_PI_6;
    let bulge = (sweep / 4.0).tan();
    keyed::revolved_about_y(
        vec![
            (Point2::new(b, 0.0), 0.0),
            (Point2::new(2.0 * r, 0.0), 0.0),
            (Point2::new(2.0 * r, c), 0.0),
            (Point2::new(rim_r, c), bulge),
            (Point2::new(b, bore_y), 0.0),
        ],
        Revolution::Full,
        tol(),
    )
}

/// [`boss`]'s profile vertex `(r·√3/2, r/2)`, where the plate meets
/// the sphere.
const BOSS_ROOT: usize = 3;

fn just(kind: SurfaceKind) -> SurfaceKindSet {
    SurfaceKindSet::just(kind)
}

/// **The reduction property, at the bit level.** On a straight edge
/// the ruled lever (max pairwise chord over `{t0, mid, t1}`) must
/// equal the endpoint chord exactly — not approximately: the
/// output-stability rule is what licensed swapping the functional
/// under every already-certified plane–plane path. Randomized box
/// sizes; all twelve edges resolve through `run_battery` and each
/// link's `arm_len` is compared to the chord bit-for-bit.
#[test]
fn straight_edges_meter_bit_identically_to_the_endpoint_chord() {
    let mut rng = fuzz::start("rim-r1 straight-edge bit identity");
    for _ in 0..fuzz::scaled(4) {
        let l = rng.range(0.4, 3.0);
        let body = cube(l, tol());
        let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
        assert_eq!(edges.len(), 12, "a box has twelve edges");
        let req = BlendRequest {
            body: &body,
            records: &topo::ContactRecords::default(),
            meets: sweep::blend::Meet::edges(edges.clone()),
            size: geom_core::Size::fixture(0.1 * l),
        };
        let verdict = run_battery(&req, band())
            .unwrap_or_else(|e| panic!("a box passes the battery, got {e:?}; {}", fuzz::replay()));
        for chain in &verdict.chains {
            for link in chain.links() {
                let chord = endpoint_chord(&body, link.edge());
                assert_eq!(
                    link.arm_len.length().to_bits(),
                    chord.to_bits(),
                    "straight edge {:?} at l = {l}: arm {} != endpoint chord {} at the bit \
                     level; {}",
                    link.edge(),
                    link.arm_len.length(),
                    chord,
                    fuzz::replay()
                );
            }
        }
    }
}

/// **Honesty and soundness on closed circular rims**, at randomized
/// radii. The dome's equator (Convex) and the boss's root ring
/// (Concave) each carry ONE closed plane–sphere rim whose carrier is
/// a circle of analytically known radius: `arm_len` must be the
/// diameter to 1e-9 (honest — the old lever read ~0 here) and must
/// never exceed the rim's arc length (sound: a chord lower-bounds
/// arc length).
#[test]
fn closed_rims_meter_their_diameter_and_never_exceed_arc_length() {
    let mut rng = fuzz::start("rim-r1 closed-rim honesty");
    for _ in 0..fuzz::scaled(4) {
        let r = rng.range(0.7, 1.6);
        for (body, expect_convexity, rim_v, rim_r) in [
            (dome(r), Convexity::Convex, EQUATOR, r),
            (
                boss(r),
                Convexity::Concave,
                BOSS_ROOT,
                r * (3.0f64).sqrt() / 2.0,
            ),
        ] {
            let rim = body.one_edge_rim(0, rim_v);
            let req = BlendRequest {
                body: &body,
                records: &topo::ContactRecords::default(),
                meets: sweep::blend::Meet::edges(vec![rim]),
                size: geom_core::Size::fixture(0.05 * r),
            };
            let verdict = run_battery(&req, band()).unwrap_or_else(|e| {
                panic!(
                    "a plane–sphere closed rim resolves, got {e:?}; {}",
                    fuzz::replay()
                )
            });
            let link = verdict.chains[0].first();
            assert_eq!(link.convexity, expect_convexity, "{}", fuzz::replay());
            assert!(
                (link.arm_len.length() - 2.0 * rim_r).abs() < 1e-9,
                "closed rim of radius {rim_r}: arm {} is not the diameter; {}",
                link.arm_len.length(),
                fuzz::replay()
            );
            assert!(
                link.arm_len.length() <= core::f64::consts::TAU * rim_r,
                "arm {} exceeds the rim's arc length; {}",
                link.arm_len.length(),
                fuzz::replay()
            );
        }
    }
}

/// **The #554 pair, at randomized neck radii and sweep angles.** The
/// same cone×cylinder corner DECIDES its dihedral — never reporting
/// tangency on a transverse corner — whether its rim is CLOSED (full
/// revolve) or open (partial at any sweep). Red if the closed form
/// regresses to the false `KnifeEdge`.
///
/// Past that decision the forms part: the closed rim's band is built by
/// the cylinder×cone arm, the open arc ends at the revolve's cut faces,
/// where an open chain's curved link has no built end (`UnsupportedChain`).
#[test]
fn the_554_pair_decides_its_dihedral_at_any_neck_radius() {
    let mut rng = fuzz::start("rim-r1 #554 pair");
    for _ in 0..fuzz::scaled(4) {
        // Keep `a − tan 30°` clear of the 0.2a bore: below a ≈ 0.72
        // the flare wall crosses the bore and profile validation
        // refuses `NonSimple` before any revolve exists.
        let a = rng.range(0.75, 1.5);
        let sweep = rng.range(0.5, 6.0);
        for (rev, closed) in [
            (Revolution::Full, true),
            (Revolution::Partial(sweep), false),
        ] {
            let body = neck_flare(a, rev);
            let rims = find_edges(
                &body,
                closed,
                just(SurfaceKind::Cone),
                just(SurfaceKind::Cylinder),
            );
            assert!(
                !rims.is_empty(),
                "a cone×cylinder corner exists at a = {a}; {}",
                fuzz::replay()
            );
            let v = fillet_edges(
                &sweep::test_support::at_rest(&body, tol()),
                &rims[..1],
                0.05 * a,
                tol(),
            )
            .map_err(|r| r.error);
            assert!(
                !sweep::test_support::read_as_tangent(&body, &rims[..1], 0.05 * a, &v, tol()),
                "neck {a}, closed = {closed}: a transverse corner is not a tangency, \
                 got {v:?}; {}",
                fuzz::replay()
            );
            let expected = if closed {
                v.is_ok()
            } else {
                matches!(v, Err(BlendError::UnsupportedChain { edge, .. }) if edge == rims[0])
            };
            assert!(
                expected,
                "neck {a}, closed = {closed}: a closed rim builds its band and an open \
                 arc reaches its unbuilt end, got {v:?}; {}",
                fuzz::replay()
            );
        }
    }
}

/// **The detector differential**: a full ball's seam meridian is a
/// co-surface edge (one sphere on both sides, dihedral sine exactly
/// zero) and still reads Zero at margin exactly 0.0, a smooth seam the
/// blend leaves as it is — the fix removed the collapsed lever, not the
/// tangency detector.
#[test]
fn a_co_surface_seam_reads_smooth_at_exactly_zero_margin() {
    let mut rng = fuzz::start("rim-r1 seam differential");
    for _ in 0..fuzz::scaled(4) {
        let r = rng.range(0.5, 2.0);
        let ball = revolved(
            vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)],
            Revolution::Full,
        );
        let seams = find_edges(
            &ball,
            false,
            just(SurfaceKind::Sphere),
            just(SurfaceKind::Sphere),
        );
        assert!(!seams.is_empty(), "a full ball carries a seam meridian");
        let margin = sweep::test_support::smooth_reading(&ball, seams[0], 0.05 * r, tol());
        assert_eq!(
            margin,
            None,
            "a co-surface seam is read by identity, no margin read; {}",
            fuzz::replay()
        );
    }
}

/// **A closed one-edge chain mints no junctions** — the structural
/// fact the wrap-around G1 check rests on: a self-closed link's one
/// vertex holds only its own two ends, so the walk finds no unused
/// link there, the junction loop has nothing to walk, and predicate 4
/// reaches that chain only through the
/// explicit wrap-around site on the link's own carrier endpoints. Red
/// if the walk starts recording a wrap-around junction for a
/// self-closed single link, which would meter it twice.
#[test]
fn a_closed_one_edge_chain_has_no_junctions_to_fold_the_arm_at() {
    let body = dome(1.0);
    let rim = body.one_edge_rim(0, EQUATOR);
    let req = BlendRequest {
        body: &body,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(vec![rim]),
        size: geom_core::Size::fixture(0.05),
    };
    let verdict = run_battery(&req, band()).expect("the dome rim resolves");
    assert_eq!(verdict.chains.len(), 1);
    let chain = &verdict.chains[0];
    assert_eq!(
        chain.link_count(),
        1,
        "one closed edge seeds one one-link chain"
    );
    assert!(matches!(chain.closure, ChainClosure::Closed));
    assert!(
        chain.junctions.is_empty(),
        "a self-closed single link has no junction for predicate 4 to fold at"
    );
}

/// **The newly reachable frontier BUILDS.** Before the lever fix, every
/// closed edge refused `KnifeEdge` inside the battery, so the
/// surgery's closed-chain door had never seen a one-link closed chain;
/// the fix made it live and this row pinned the typed refusal that met
/// it. The annulus band is the construction that door now reaches: a
/// convex plane–sphere closed rim of a full solid of revolution fillets
/// end to end, minting exactly one band face.
#[test]
fn a_passing_closed_rim_reaches_the_surgery_and_builds_its_annulus_band() {
    let body = dome(1.0);
    let rims = [body.one_edge_rim(0, EQUATOR)];
    let out = fillet_edges(
        &sweep::test_support::at_rest(&body.body, tol()),
        &rims[..1],
        0.05,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the dome's one-edge rim fillets, got {e:?}"));
    assert_eq!(out.band_faces.len(), 1, "one closed rim mints one band");
    assert!(
        out.blend_faces.is_empty() && out.corner_faces.is_empty(),
        "a lone closed rim mints no open blend and no corner patch"
    );
}

/// **An open arc just under a full period decides at an honest
/// lever.** The 30° neck-and-flare corner revolved 2π − 0.0032 rad
/// leaves the corner rim an OPEN arc whose endpoint chord is
/// ~0.0032·a — the collapsed old lever — while the honest lever
/// meters ~the rim's diameter; the dihedral decides, and the refusal
/// that follows is the OPEN arc's own — an open chain's curved link,
/// which has no built end (`UnsupportedChain`) — on an
/// arc the endpoint chord would have starved before either door.
///
/// The fixture's kink is the same healthy 30° as the #554 pair, ON
/// PURPOSE: this row first tried a ~1e-6..1e-4 rad kink so the
/// dihedral itself would sit in-band at the collapsed lever, and
/// that fixture cannot exist across the ε matrix — small kinks land
/// the profile validator's `profile::Gate::ChordSide` margin (~kink·a) in the
/// ε = 1e-6 band, while every kink small enough for that
/// counterfactual makes the wall a near-degenerate cone (apex
/// ~a/kink away) whose revolve chart residuals
/// (`geom_brep::EnvelopeRead::MapResidual`, `topo::PcurveJointRead::Continuity`) land in the
/// ε = 1e-12 band. The endpoint-chord regression tripwire this row
/// carried lives instead in the R2 suite's
/// `open_arcs_approaching_a_full_turn_do_not_collapse`, which pins
/// `Link::arm_len` floors on this same class directly and goes red
/// under a collapsed lever at every ε row.
#[test]
fn a_near_full_period_open_arc_decides_its_sign_at_the_honest_lever() {
    let a = 1.0;
    let body = neck_flare(a, Revolution::Partial(core::f64::consts::TAU - 3.2e-3));
    let corner = find_edges(
        &body,
        false,
        just(SurfaceKind::Cone),
        just(SurfaceKind::Cylinder),
    );
    assert!(!corner.is_empty(), "the near-full-period corner rim exists");
    // The collapsing-regime witness: the requested rim really is the
    // arc whose endpoint chord has collapsed.
    let chord = endpoint_chord(&body, corner[0]);
    assert!(
        chord < 0.01 * a,
        "the fixture must be in the collapsing regime (endpoint chord {chord})"
    );
    let v = fillet_edges(
        &sweep::test_support::at_rest(&body, tol()),
        &corner[..1],
        0.05,
        tol(),
    )
    .map_err(|r| r.error);
    assert!(
        !sweep::test_support::read_as_tangent(&body, &corner[..1], 0.05, &v, tol()),
        "the dihedral must decide at the honest lever, not starve: {v:?}"
    );
    assert!(
        matches!(v, Err(BlendError::UnsupportedChain { edge, .. }) if edge == corner[0]),
        "expected the open arc's end refused once its sign decided, got {v:?}"
    );
}
