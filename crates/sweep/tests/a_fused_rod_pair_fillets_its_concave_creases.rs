//! **Two rods fused along a common chord fillet their concave creases**
//! — the `CylinderCylinderCylinder` arm's body row.
//!
//! The profile is two circles of radius `R` whose centres are `D`
//! apart, each cut at the common chord `x = D/2`; the loop is their two
//! major arcs. Extruded, its two straight creases are cylinder–cylinder
//! rulings ending in the two caps, and the material is OUTSIDE the
//! rolling ball, so the band adds the region under the waist. The
//! union of two extruded rods builds the same body, and carves the
//! same.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Tol};
use profile::{ArcSweep, Center, Open, Profile, ProfileLoop, SketchPlane, Start};
use sweep::blend::BlendArm;
use sweep::blend::battery::{BlendRequest, ChainClosure, Convexity, run_battery};
use sweep::blend::fillet_edges;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::query::{self, CurveKind, CurveKindSet, SurfaceKindSet};
use topo::{AtRestBody, Body, EdgeKey, validate_geometric};

/// Rod radius.
const BIG_R: f64 = 0.5;
/// Centre spacing: the chord sits at `D/2 = 0.3`, the 3-4-5 point.
const D: f64 = 0.6;
/// Extrude length.
const L: f64 = 2.0;
/// Fillet radius.
const R: f64 = 0.1;

fn tol() -> Tol {
    Tol::witness()
}

fn census(body: &Body<f64>) -> (usize, usize, usize) {
    (
        body.vertices().count(),
        body.edges().count(),
        body.faces().count(),
    )
}

fn volume(body: &Body<f64>) -> f64 {
    let p = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("closed-form props");
    assert_eq!(p.enclosure.volume_pad, 0.0, "the inventory is closed-form");
    p.enclosure.volume
}

/// The crease height: the circles cross at `(D/2, ±h)`.
fn crease_h() -> f64 {
    (BIG_R * BIG_R - 0.25 * D * D).sqrt()
}

/// The waist authored by centre: round the left circle from the upper
/// crossing to the lower, round the right circle back.
fn waist() -> ProfileLoop<f64> {
    let t = tol();
    let h = crease_h();
    Open.at(Point2::new(0.5 * D, h))
        .arc_to(
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(0.5 * D, -h),
            },
            t,
        )
        .expect("the left major arc authors")
        .arc_to(
            Center {
                c: Point2::new(D, 0.0),
                winding: ArcSweep::Ccw,
                p: Start,
            },
            t,
        )
        .expect("the right major arc closes the loop")
        .into()
}

fn fused_pair() -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![waist()])
        .validate(tol())
        .expect("the waist validates");
    extrude(
        &profile,
        Extrusion::Distance {
            depth: L,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .expect("the waist extrudes")
    .body
}

/// The straight edges between two cylinders.
fn creases(body: &Body<f64>) -> Vec<EdgeKey> {
    let cyl = SurfaceKindSet::just(geom::SurfaceKind::Cylinder);
    query::all_edges(body)
        .into_iter()
        .filter(|&e| {
            query::edge_carrier_matches(body, e, CurveKindSet::just(CurveKind::Line))
                && query::edge_adjacent_matches(body, e, cyl, cyl)
        })
        .collect()
}

/// **The section one concave crease adds**, by the centres. The ball
/// touches both circles from outside, so its centre is `c = (D/2, k)`
/// with `k = √((R+r)² − (D/2)²)`. The dart `O₁ → V → O₂ → c` (centres,
/// crease, ball centre) has area `½·D·(k − h)`; the added region is the
/// dart less the two circle sectors at `O₁`, `O₂` between the rays to
/// `V` and to `c` (each of angle `ψ = atan2(k, D/2) − atan2(h, D/2)`)
/// and less the ball's sector between its rays to `O₁` and `O₂` (angle
/// `2β`, `sin β = (D/2)/(R+r)`):
///
/// ```text
/// A = ½·D·(k − h) − R²·ψ − r²·β
/// ```
fn added_section(big_r: f64, d: f64, r: f64) -> f64 {
    let half = 0.5 * d;
    let h = (big_r * big_r - half * half).sqrt();
    let k = ((big_r + r).powi(2) - half * half).sqrt();
    let psi = k.atan2(half) - h.atan2(half);
    let beta = (half / (big_r + r)).asin();
    0.5 * d * (k - h) - big_r * big_r * psi - r * r * beta
}

/// Two discs less the lens between their arcs, over the length: the
/// lens is twice the circular segment beyond the chord,
/// `R²(φ − sin φ cos φ)` with `cos φ = (D/2)/R`.
fn pair_volume() -> f64 {
    let phi = (0.5 * D / BIG_R).acos();
    L * (2.0 * core::f64::consts::PI * BIG_R * BIG_R
        - 2.0 * BIG_R * BIG_R * (phi - phi.sin() * phi.cos()))
}

/// **Every claim on a fused pair, whichever door built it**: the
/// source's census and closed-form volume, the battery's arm on both
/// creases, the carve's census, tier 3, and `ΔV = +2·A·L`.
///
/// Both volumes are read off a closed-form inventory (no quadrature
/// pad) of an O(1) body, and the band is the arm's exact cylinder at any
/// eps, so `1e-12` is rounding headroom, not a modelling allowance.
fn carve_and_check(source: &AtRestBody<f64>, what: &str) {
    assert_eq!(census(source), (4, 6, 4), "{what}: the pair's census");
    validate_geometric(source, tol()).unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
    let vol0 = volume(source);
    assert!(
        (vol0 - pair_volume()).abs() < 1e-12,
        "{what}: the pair's volume {vol0} vs {}",
        pair_volume()
    );

    let edges = creases(source);
    assert_eq!(edges.len(), 2, "{what}: two cylinder–cylinder creases");
    let verdict = run_battery(
        &BlendRequest {
            body: source,
            edges: edges.clone(),
            size: R,
        },
        Band::linear(tol()).unwrap(),
    )
    .unwrap_or_else(|e| panic!("{what}: the battery admits both creases: {e}"));
    assert_eq!(verdict.chains.len(), 2, "{what}: one chain per crease");
    for chain in &verdict.chains {
        assert_eq!(chain.link_count(), 1, "{what}: one crease per chain");
        let link = chain.first();
        let ChainClosure::Open { head, tail } = chain.closure else {
            panic!("{what}: the chain is open, got {:?}", chain.closure);
        };
        assert!(
            (head, tail) == (link.start, link.end) || (head, tail) == (link.end, link.start),
            "{what}: the chain ends at the crease's two cap vertices"
        );
        assert_eq!(
            link.arm,
            BlendArm::CylinderCylinderCylinder,
            "{what}: edge {:?}'s arm",
            link.edge
        );
        assert_eq!(
            link.convexity,
            Convexity::Concave,
            "{what}: edge {:?} is concave",
            link.edge
        );
    }
    assert_eq!(
        verdict.end_faces.len(),
        4,
        "{what}: each crease is cut off at both caps"
    );

    let out = fillet_edges(source, &edges, R, tol()).unwrap_or_else(|e| {
        panic!(
            "{what}: both creases carve, got {}",
            e.render(geom_brep::recourse::Reading::Build)
        )
    });
    assert_eq!(out.blend_faces.len(), 2, "{what}: one band per crease");
    assert_eq!(
        census(&out.body),
        (8, 12, 6),
        "{what}: two cut-off bands' census"
    );
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));

    let dv = volume(&out.body) - vol0;
    let want = 2.0 * added_section(BIG_R, D, R) * L;
    assert!(
        (dv - want).abs() < 1e-12,
        "{what}: ΔV = +2·A·L: measured {dv} vs the closed form {want}"
    );
}

#[test]
fn the_extruded_waist_fillets_both_creases_at_the_closed_form() {
    carve_and_check(&fused_pair(), "the extruded waist");
}

/// The same body spelled as a user who has two rods would: the union
/// of two extruded circles.
#[test]
fn the_union_of_two_rods_fillets_both_creases_at_the_closed_form() {
    let rod = |cx: f64| {
        let disc = profile::circle(Point2::new(cx, 0.0), BIG_R, tol()).expect("a disc");
        let p = Profile::new(SketchPlane::xy(), vec![disc.into()])
            .validate(tol())
            .expect("the disc validates");
        extrude(
            &p,
            Extrusion::Distance {
                depth: L,
                side: ExtrudeSide::Along,
            },
            tol(),
        )
        .expect("the disc extrudes")
        .body
    };
    let built = topo::union(&rod(0.0), &rod(D), tol());
    let Ok(topo::BooleanResult::Body(bb)) = built else {
        panic!("the parallel pair unions: {built:?}");
    };
    carve_and_check(&bb.body, "the union");
}
