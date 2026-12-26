//! Acceptance (d): the partial wedge — an axis-touching unit square
//! revolved by θ = ±π/2. The on-axis segment is an ordinary boundary
//! edge shared by the start and end wedge caps (no wall, no struts at
//! its endpoints); it upgrades to `Intersection { start cap, end cap }`
//! (the caps are definitely transverse for θ ≠ π).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common;

use core::f64::consts::{FRAC_PI_2, PI};
use profile::RawLoop;

use geom_brep::EdgeDescription;
use geom_core::{Point2, Tol};
use profile::ProfileLoop;
use revolve_common::*;
use sweep::{Revolution, RevolvedKind, revolve};

/// The unit square with its left edge ON the axis. Canonical segments:
/// 0 bottom (⊥ axis, plane), 1 right (∥ axis, cylinder), 2 top
/// (⊥ axis, plane), 3 left (ON axis, shared by the caps).
fn square() -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(0.0, 1.0),
    ])
}

fn check_wedge(theta: f64) {
    let vp = validated(vec![square()]);
    let t = revolve(&vp, axis_y(), Revolution::Partial(theta), Tol::witness()).unwrap();
    assert_all_tiers(&t.body);
    // V6 E9 F5 R0 (2 shared axis vertices + 2 × 2 swept corners;
    // 4 chain + 3 copied chain + 2 latitude struts; 2 caps + 3 walls):
    // v − e + f − r = 2 ⇒ genus 0.
    assert_eq!(counts(&t.body), (6, 9, 5, 0));
    let RevolvedKind::Partial {
        start_cap,
        end_cap,
        start_meridians,
        end_meridians,
        closing_merge,
        ..
    } = &t.kind
    else {
        panic!("partial revolve");
    };
    assert_ne!(start_cap, end_cap);
    // A quarter turn's caps are two carriers: two records, no row.
    let key = |f: &topo::FaceKey| t.body.get_face(*f).unwrap().surface;
    assert_ne!(
        key(start_cap),
        key(end_cap),
        "the wedge's caps are two surfaces"
    );
    assert_eq!(*closing_merge, None, "no coincidence is decided");
    // The axis segment (canonical 3) has no wall and ONE shared edge.
    assert_eq!(t.walls()[0][3], None);
    assert_eq!(start_meridians[0][3], end_meridians[0][3]);
    let axis_edge = start_meridians[0][3].expect("the axis edge");
    assert!(matches!(
        description(&t.body, axis_edge),
        EdgeDescription::Intersection { .. }
    ));
    // Walled segments have distinct start/end meridians, upgraded to
    // cap–wall Intersections.
    for j in 0..3 {
        assert!(t.walls()[0][j].is_some());
        assert_ne!(start_meridians[0][j], end_meridians[0][j]);
        for e in [start_meridians[0][j], end_meridians[0][j]].map(Option::unwrap) {
            assert!(matches!(
                description(&t.body, e),
                EdgeDescription::Intersection { .. }
            ));
        }
    }
    // Latitude struts exist exactly at the off-axis corners (canonical
    // vertices 1, 2) and are wall–wall Intersections (plane × cylinder).
    assert_eq!(t.rims[0][0], None);
    assert_eq!(t.rims[0][3], None);
    for v in [1, 2] {
        let e = t.rims[0][v].expect("off-axis strut");
        assert!(matches!(
            description(&t.body, e),
            EdgeDescription::Intersection { .. }
        ));
    }
    // Orientation oracle holds for BOTH sweep directions.
    assert!(signed_volume(&t.body) > 0.0, "theta = {theta}");
}

#[test]
fn wedge_positive_angle() {
    check_wedge(FRAC_PI_2);
}

#[test]
fn wedge_negative_angle() {
    check_wedge(-FRAC_PI_2);
}

/// **A half turn emits one cap** (`docs/DESIGN.md`, maximal faces): at
/// θ = π the two cap planes are one plane facing one way across the axis
/// edge, so the revolve ends with the merge. The caps are one face on the
/// start cap's record, the axis edge is inside it and no meridian, the
/// bottom and top meridians are each joined across their pole to their
/// twin, the poles are gone, and the body passes tier 3 and is an operand:
/// a union with a far brick builds.
#[test]
fn a_half_revolve_emits_one_cap() {
    let tol = Tol::witness();
    let vp = validated(vec![square()]);
    let t = revolve(&vp, axis_y(), Revolution::Partial(PI), tol).unwrap();
    assert_all_tiers(&t.body);
    // V4 E6 F4 R0: one cap, three walls; the axis edge and both poles
    // gone, each pole's two meridians joined.
    assert_eq!(counts(&t.body), (4, 6, 4, 0));
    let RevolvedKind::Partial {
        start_meridians,
        end_meridians,
        closing_merge,
        ..
    } = &t.kind
    else {
        panic!("partial revolve");
    };
    let quarter = revolve(&vp, axis_y(), Revolution::Partial(FRAC_PI_2), tol).unwrap();
    assert_half_turn_caps(&t, &start_cap_record(&quarter));
    let merge = &closing_merge
        .as_ref()
        .expect("the half turn reports its closing merge")
        .merge;
    assert_eq!(merge.joins.len(), 2, "one join at each pole: {merge:?}");
    assert_eq!(
        (start_meridians[0][3], end_meridians[0][3]),
        (None, None),
        "the axis edge is inside the one cap"
    );
    for j in [0, 2] {
        let joined = start_meridians[0][j].expect("a joined meridian");
        assert_eq!(end_meridians[0][j], Some(joined), "segment {j}: one edge");
        assert!(
            t.body.get_edge(joined).is_some(),
            "segment {j}: a live edge"
        );
    }
    assert!(t.poles[0].iter().all(Option::is_none), "{:?}", t.poles);
    for rim in t.rims[0].iter().flatten() {
        assert!(t.body.get_edge(*rim).is_some(), "rim {rim:?} is live");
    }
    for wall in t.walls()[0].iter().flatten() {
        assert!(t.body.get_face(*wall).is_some(), "wall {wall:?} is live");
    }
    assert!(signed_volume(&t.body) > 0.0);
    let brick = sweep::test_support::finished(
        "the brick",
        sweep::test_support::brick::<f64>((5.0, 6.0), (0.0, 1.0), (-1.0, 1.0), tol),
        tol,
    );
    topo::union(&t.body, &brick, tol).expect("the half turn is an operand");
}

/// **A turn a hair short of a half keeps its two caps** (DESIGN
/// `[topology.conventions]`). The caps meet at a long axis edge, so the
/// wedge there is decided, while each cap's far side stands 3ε off the
/// other's plane, in the band between one plane and two. They are two caps
/// on two records, as those of any other turn are, and every key the
/// revolve names is one a quarter turn has. The body is an operand, and
/// each result holds its volume.
///
/// Red if the closing merge, or the finished body, asks that the two be
/// decided.
#[test]
fn a_turn_a_hair_short_of_a_half_keeps_two_caps() {
    let tol = Tol::witness();
    let long = 40.0;
    let theta = PI - 3.0 * tol.eps();
    let vp = validated(vec![ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, long),
        Point2::new(0.0, long),
    ])]);
    for theta in [theta, -theta] {
        let t = revolve(&vp, axis_y(), Revolution::Partial(theta), tol).unwrap();
        assert_all_tiers(&t.body);
        assert_eq!(counts(&t.body), (6, 9, 5, 0), "a quarter turn's cells");
        let RevolvedKind::Partial {
            start_cap,
            end_cap,
            start_meridians,
            end_meridians,
            closing_merge,
            ..
        } = &t.kind
        else {
            panic!("partial revolve");
        };
        let record = |f: &topo::FaceKey| t.body.get_face(*f).unwrap().surface;
        assert_ne!(start_cap, end_cap);
        assert_ne!(record(start_cap), record(end_cap));
        assert_eq!(*closing_merge, None);
        assert!(start_meridians[0][3].is_some(), "the axis edge stands");
        assert_eq!(start_meridians[0][3], end_meridians[0][3]);

        let band = geom_core::Band::linear(tol).unwrap();
        let read = topo::test_support::neighbours_by_value(&t.body, band);
        assert!(read.one.is_empty(), "{read:?}");
        assert_eq!(read.undecided.len(), 1, "the caps are the row: {read:?}");

        let whole = theta.abs() / 2.0 * long;
        let volume = |body: &topo::AtRestBody<f64>, want: f64| {
            let off = measured_volume(body) / want - 1.0;
            assert!(off.abs() < 1e-9, "{off:e} off its volume");
        };
        volume(&t.body, whole);
        // A slab across the middle, clear of the wall all round. Every
        // piece of the axis edge is long enough to decide its wedge.
        let slab = sweep::test_support::finished(
            "the slab",
            sweep::test_support::brick::<f64>((-2.0, 2.0), (10.0, 20.0), (-2.0, 2.0), tol),
            tol,
        );
        let body_of = |result: Result<topo::BooleanResult<f64>, topo::BooleanError>| {
            let topo::BooleanResult::Body(b) = result.unwrap() else {
                panic!("a body")
            };
            b.body
        };
        let inside = theta.abs() / 2.0 * 10.0;
        volume(
            &body_of(topo::union(&t.body, &slab, tol)),
            whole + 160.0 - inside,
        );
        volume(
            &body_of(topo::subtract(&t.body, &slab, tol)),
            whole - inside,
        );
        volume(&body_of(topo::intersect(&t.body, &slab, tol)), inside);
    }
}

#[test]
fn off_axis_wedge_with_hole_is_extrude_shaped() {
    // A profile away from the axis with a hole: full extrude-shaped
    // machinery (hole planted through kemr + kfmrh in the start cap).
    // Square x ∈ [1, 3], y ∈ [0, 2]; square hole x ∈ [1.5, 2.5],
    // y ∈ [0.5, 1.5] (holes are canonicalized clockwise by validation).
    let outer = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(3.0, 0.0),
        Point2::new(3.0, 2.0),
        Point2::new(1.0, 2.0),
    ]);
    let hole = ProfileLoop::polygon([
        Point2::new(1.5, 0.5),
        Point2::new(2.5, 0.5),
        Point2::new(2.5, 1.5),
        Point2::new(1.5, 1.5),
    ]);
    let vp = validated(vec![outer, hole]);
    let t = revolve(
        &vp,
        axis_y(),
        Revolution::Partial(FRAC_PI_2),
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&t.body);
    // Wedge with a through-tunnel: genus 1 (v − e + f − r = 0 with
    // r = 2 cap rings): V16 E24 F10 R2.
    assert_eq!(counts(&t.body), (16, 24, 10, 2));
    assert!(signed_volume(&t.body) > 0.0);
}
