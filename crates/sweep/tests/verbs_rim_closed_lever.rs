//! **Closed rims meter an honest lever arm** (#554's acceptance
//! rows). The battery's lever is the maximum pairwise chord over its
//! own per-link sample schedule, so a full revolve's latitude rim —
//! a CLOSED edge whose endpoint chord is structurally zero — meters
//! ~its diameter and its dihedral is decided honestly.
//!
//! The rows pin the change from both sides:
//! - the #554 pair: the same cone×cylinder corner, full and partial
//!   revolve, DECIDES its dihedral on both (the closed rim no longer
//!   misreports a zero wedge on a transverse corner) — and past
//!   that decision the closed rim's band is BUILT while the open arc
//!   ends at the revolve's cut faces, where an open chain's curved link
//!   has no built end (`UnsupportedChain`);
//! - the differential: a co-surface seam meridian — dihedral sine
//!   exactly zero — still reads Zero at a margin of exactly 0.0, a
//!   smooth seam the blend leaves as it is, at a lever that is now
//!   definitely nonzero (the fix removed the false positive, not the
//!   detector);
//! - convexity classification on closed rims: a dome's equator
//!   decides Convex, a boss's root rim decides Concave, each at a
//!   lever of ~the rim diameter.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::band;
use geom::SurfaceKind;
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::blend::battery::{BlendRequest, run_battery};
use sweep::blend::build::fillet_edges;
use sweep::blend::{BlendError, Convexity};
use sweep::test_support::dome_rims::EQUATOR;
use sweep::test_support::{
    CircleAt, RevolvedBody, Within, assert_circle_census, keyed, revolved_about_y,
};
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

/// [`neck_flare`]'s profile vertex `(1, 1)`, where the cylinder meets
/// the cone: a full revolve's closed rim, a partial one's open arc.
const CORNER: usize = 2;

/// A neck-and-flare ring: a cylinder wall meeting a cone wall at a
/// 30° dihedral on a latitude rim of radius 1. The profile stays OFF
/// the axis, the same authoring shape as a shell wall: an annular
/// profile mints the CLOSED rims these rows are about with no pole or
/// apex beside them.
fn neck_flare(rev: Revolution<f64>) -> RevolvedBody<f64> {
    let t30 = (30.0f64).to_radians().tan();
    keyed::revolved_about_y(
        vec![
            (Point2::new(0.2, 0.0), 0.0),
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(1.0, 1.0), 0.0),
            (Point2::new(1.0 - t30, 2.0), 0.0),
            (Point2::new(0.2, 2.0), 0.0),
        ],
        rev,
        tol(),
    )
}

/// **The #554 pair, pinned back to back.** The same cone×cylinder
/// corner at a 30° dihedral DECIDES its dihedral — no tangency
/// reported on a transverse corner — whether the rim is CLOSED (full
/// revolve) or open (partial). Before the lever fix the closed form
/// falsely refused `KnifeEdge` at a ~0 margin: its lever was the
/// endpoint chord, structurally zero on a closed rim.
///
/// Past that decision the two forms part company, and where they part
/// is the state of the verb: the closed rim is a one-edge band the
/// cylinder×cone arm BUILDS, and the open arc ends at the revolve's cut
/// faces, where an open chain's curved link has no built end
/// (`UnsupportedChain`, in the open-chain door's words).
#[test]
fn full_and_partial_revolve_decide_the_same_honest_dihedral() {
    let full = neck_flare(Revolution::Full);
    let rim = full.one_edge_rim(0, CORNER);
    let out = fillet_edges(
        &sweep::test_support::at_rest(&full.body, tol()),
        &[rim],
        0.05,
        tol(),
    );
    assert!(
        out.is_ok(),
        "closed rim: the cylinder×cone band is built once the dihedral has decided, \
         got {out:?}"
    );

    let part = neck_flare(Revolution::Partial(1.0));
    // The partial revolve's wedge arc is no rim, so the record's seed
    // is the selection; the census says it is the one edge the corner
    // left (the profile states the circle exactly, and `1e-9` is far
    // inside every other circle's distance from it).
    let arc = part.rim_seed(0, CORNER);
    assert_circle_census(
        &part,
        &[arc],
        CircleAt {
            centre: Point3::new(0.0, 1.0, 0.0),
            axis: Vec3::new(0.0, 1.0, 0.0),
            radius: 1.0,
        },
        Within {
            length: 1e-9,
            angle: 1e-9,
        },
        "the partial revolve's corner",
    );
    let open = fillet_edges(
        &sweep::test_support::at_rest(&part.body, tol()),
        &[arc],
        0.05,
        tol(),
    )
    .map_err(|r| r.error);
    assert!(
        !sweep::test_support::read_as_tangent(&part, &[arc], 0.05, &open, tol()),
        "open rim: a transverse 30° corner is not a tangency, got {open:?}"
    );
    assert!(
        matches!(open, Err(BlendError::UnsupportedChain { edge, .. }) if edge == arc),
        "open rim: the arc ends at the revolve's cut faces, where an open chain's curved \
         link has no built end, got {open:?}"
    );
}

/// **The differential row: genuine tangency is still detected.** A
/// full revolve's seam meridian is a co-surface edge — the same
/// sphere on both sides, dihedral sine exactly 0 — and it still reads
/// Zero, a smooth seam, at a margin of exactly 0.0 even though its
/// lever is now definitely nonzero. The zero comes from the sine, not
/// from a collapsed arm.
#[test]
fn a_co_surface_seam_meridian_reads_smooth_at_exactly_zero() {
    let ball = revolved(
        vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)],
        Revolution::Full,
    );
    let sphere = SurfaceKindSet::just(SurfaceKind::Sphere);
    let seams: Vec<EdgeKey> = query::all_edges(&ball)
        .into_iter()
        .filter(|&k| {
            !closed_edge(&ball, k) && query::edge_adjacent_matches(&ball, k, sphere, sphere)
        })
        .collect();
    assert!(!seams.is_empty(), "a full ball carries a seam meridian");
    let seam = seams[0];
    // The fixture-side witness that the edge is nowhere near
    // degenerate: its two poles sit the ball's diameter apart (plain
    // geometry — the kernel's lever is never restated here).
    let (start, end) = ball.edge_vertices(seam).unwrap();
    let vp = |v| {
        let vx = ball.get_vertex(v).unwrap();
        *ball.get_point(vx.point).unwrap()
    };
    let p0 = vp(start);
    let p1 = vp(end);
    assert!(
        (p1 - p0).norm() > 1.9,
        "the seam meridian's endpoints span ~the ball's diameter"
    );
    let margin = sweep::test_support::smooth_reading(&ball, seam, 0.05, tol());
    assert_eq!(
        margin, None,
        "a co-surface seam is read by identity, no margin read"
    );
}

/// **Convex classification on a closed rim.** A dome ring — a
/// unit-sphere zone rising off a flat base annulus, bored through so
/// the profile stays off-axis — has a plane–sphere equator rim: ONE
/// closed edge of radius 1, decided Convex at a lever of ~its
/// diameter.
#[test]
fn a_dome_equator_rim_decides_convex_at_an_honest_lever() {
    // Sphere zone from the equator (1, 0) up 45° along the unit
    // circle; the top annulus and inner cylinder close the ring.
    let dome = keyed::dome(1.0, tol());
    let rim = dome.one_edge_rim(0, EQUATOR);
    let req = BlendRequest {
        body: &dome,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(vec![rim]),
        size: geom_core::Size::fixture(0.05),
    };
    let verdict = run_battery(&req, band()).expect("a plane–sphere closed rim resolves");
    let link = verdict.chains[0].first();
    assert_eq!(link.convexity, Convexity::Convex);
    assert!(
        (link.arm_len.length() - 2.0).abs() < 1e-9,
        "the closed radius-1 rim levers its diameter, got {}",
        link.arm_len.length()
    );
}

/// **Concave classification on a closed rim.** A spherical boss
/// rising out of a plate's top face meets it in a crevice: the
/// plane–sphere rim is decided Concave. Bored through on-axis so the
/// profile stays annular. (The minimal concave closed-rim fixture
/// #644 notes the corpus lacks; it is a fixture here, not corner
/// work.)
#[test]
fn a_boss_root_rim_decides_concave_at_an_honest_lever() {
    // Unit sphere centred at the sketch origin; the plate's top plane
    // y = 0.5 cuts it at rim radius √3/2, and the bore x = 0.2 cuts
    // it at height √(1 − 0.04).
    let rim_r = (3.0f64).sqrt() / 2.0;
    let bore_y = (1.0f64 - 0.04).sqrt();
    let bulge = (((0.2f64).acos() - core::f64::consts::FRAC_PI_6) / 4.0).tan();
    let boss = keyed::revolved_about_y(
        vec![
            (Point2::new(0.2, 0.0), 0.0),
            (Point2::new(2.0, 0.0), 0.0),
            (Point2::new(2.0, 0.5), 0.0),
            (Point2::new(rim_r, 0.5), bulge),
            (Point2::new(0.2, bore_y), 0.0),
        ],
        Revolution::Full,
        tol(),
    );
    // The root rim: profile vertex `(√3/2, 0.5)`.
    let rim = boss.one_edge_rim(0, 3);
    let req = BlendRequest {
        body: &boss,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(vec![rim]),
        size: geom_core::Size::fixture(0.05),
    };
    let verdict = run_battery(&req, band()).expect("a plane–sphere closed rim resolves");
    let link = verdict.chains[0].first();
    assert_eq!(link.convexity, Convexity::Concave);
    assert!(
        (link.arm_len.length() - 2.0 * rim_r).abs() < 1e-9,
        "the closed radius-(√3/2) rim levers its diameter, got {}",
        link.arm_len.length()
    );
}
