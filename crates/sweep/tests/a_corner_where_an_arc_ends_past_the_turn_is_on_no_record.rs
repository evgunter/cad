//! **A corner where two arcs end, undecided over a leaf and past where the
//! ray's count turns, is on no record** (ERROR-DESIGN E6): the curved
//! edges' form of `topo`'s
//! `a_vertex_undecided_past_the_counts_turn_leaves_the_witness_record`,
//! through the extrude door.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point2, Point3, Sym, SymBudget, SymRules, Tol, Vec3,
};
use profile::Profile;
use profile::test_support::bulge_loop;
use sweep::test_support::sketch_from_axes;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{Body, LeafBody, SolidContainment};

type Boxed = Sym<Interval>;

/// The lens of two arcs between `(-1, 0)` and `(1, 0)`, drawn on the plane of `u` and `v`
/// and extruded by `depth`.
fn lens<T: Decide + topo::AtRestPolicy>(depth: T, [u, v]: [Vec3<f64>; 2], tol: Tol) -> Body<T> {
    let c = T::from_f64;
    let plane = sketch_from_axes(Point3::origin(), u.map(c), v.map(c), tol);
    let verts = vec![
        (Point2::new(c(-1.0), c(0.0)), c(0.5)),
        (Point2::new(c(1.0), c(0.0)), c(0.5)),
    ];
    let profile = Profile::new(plane, vec![bulge_loop(verts)])
        .validate(tol)
        .unwrap();
    let extrusion = Extrusion::straight(depth, ExtrudeSide::Along);
    extrude(&profile, extrusion, tol).unwrap().body.into_body()
}

fn asked<T: Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    q: Point3<f64>,
    band: Band,
) -> (Result<SolidContainment, String>, Recorded) {
    let frame = Bracket::open();
    let side = topo::point_in_solid(body, q.map(T::from_f64), band, Tol::witness());
    (side.map_err(|e| format!("{e:?}")), frame.finish())
}

/// The questions `record` leaves undecided, by name.
fn undecided(record: &Recorded) -> Vec<&'static str> {
    record
        .escalations
        .iter()
        .map(|e| e.source.predicate.map_or("", |p| p.name()))
        .collect()
}

/// A ray from below the lens crosses its base, which turns the count, and
/// then passes 12ε beside a corner of its top. Over a leaf that moves the
/// top by ± 5ε the corner is undecided, and no answer rests on it.
///
/// What the leaf's record still holds is an arc's end, read for the whole
/// ray
/// (`work/attempts/a-face-or-edge-a-ray-meets-past-its-counts-turn-still-sets-the-ray-aside.md`):
/// when that row closes, the leaf's record is the witness's. Red where the
/// ray reads the corner before the count reaches it.
#[test]
fn a_corner_of_two_arcs_undecided_past_the_counts_turn_is_on_no_record() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    // The ray in the prism's own frame, slanted alike to the corner's three
    // faces, and the frame that lays it along `x`.
    let k = Vec3::new(1.25, 0.05, 1.0).normalize();
    let a = Vec3::new(1.0, 0.0, 0.0).cross(k).normalize();
    let b = k.cross(a);
    let world = |p: Vec3<f64>| Vec3::new(k.dot(p), a.dot(p), b.dot(p));
    let axes = [
        world(Vec3::new(1.0, 0.0, 0.0)),
        world(Vec3::new(0.0, 1.0, 0.0)),
    ];
    let near = world(Vec3::new(1.0, 0.0, 1.0) + b * (12.0 * eps) - k * 2.5);
    let q = Point3::new(near.x, near.y, near.z);

    let (side, record) = asked(&lens(1.0, axes, tol), q, band);
    assert_eq!(side, Ok(SolidContainment::Out));
    assert_eq!(undecided(&record), [""; 0]);

    let (lo, hi) = (1.0 - 5.0 * eps, 1.0 + 5.0 * eps);
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let top = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("lens_depth")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        let (side, record) = asked(&lens::<Boxed>(top, axes, tol), q, band);
        assert_eq!(side, Ok(SolidContainment::Out));
        // Pinned red at every ε row while
        // `work/attempts/the-corner-past-the-counts-turn-keeps-a-carrier-read-since-pr-11234.md`
        // stays open: since ATTEMPTS PR 11234 kept on the record what a
        // one-sided test's answer rests on, the carrier's clearing stays
        // beside the span read.
        test_utils::pinned_red::row(
            tol.eps(),
            &test_utils::pinned_red::every_row(),
            "the corner past the count's turn",
            &[r#"left: ["geom::CarrierRead::Clear", "geom_brep::SpanRead::On"]"#],
            || assert_eq!(undecided(&record), ["geom_brep::SpanRead::On"]),
        );
    });
}
