//! VERBS-RING acceptance: the one-call hollow ring — a full revolve of
//! a holed profile, DEFINED as `revolve(outer) − revolve(hole-as-outer)`
//! (OFFSET-DESIGN O4) and executed as the degenerate no-crossing arm:
//! each hole revolves as its own solid of revolution and its reversed
//! boundary is inserted as a cavity through the shared void-insertion
//! door (`topo::insert_void`), with containment carried from the
//! profile's own validated 2-D margins.
//!
//! The suite pins:
//! - the two-shell result (outer + one cavity per hole), tier-3 valid,
//!   with the census and shell count stated;
//! - mass properties against independently derived closed forms
//!   (Pappus for the polygon fixtures, the torus forms for the
//!   annulus) — outer minus hole, which is also the orientation
//!   oracle for the reversed cavity boundary;
//! - **the degenerate-arm claim, structurally**: the construction
//!   fires not one `bool_`-named predicate (every crossing-pipeline
//!   decision — reduction sweep, sector classification, containment
//!   probes — reports under that prefix), pinned through the verdict
//!   log. Rerouting the ring through the boolean pipeline turns this
//!   RED: the probes would log `bool_point_in_solid_*`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common;

use geom_core::{Point2, Tol};
use profile::{ProfileLoop, RawLoop};
use revolve_common::*;
use sweep::{Revolution, RevolvedKind, revolve};

fn washer() -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0),
    ])
}

/// The square-holed washer, fully revolved: a rectangular-section ring
/// with a rectangular-section toroidal cavity.
#[test]
fn one_call_hollow_ring() {
    let hole = ProfileLoop::polygon([
        Point2::new(1.25, 0.25),
        Point2::new(1.75, 0.25),
        Point2::new(1.75, 0.75),
        Point2::new(1.25, 0.75),
    ]);
    let vp = validated(vec![washer(), hole]);
    let t = revolve(&vp, axis_y(), Revolution::Full, Tol::witness()).unwrap();
    assert_all_tiers(&t.body);

    // Shell census: exactly two shells in one solid — the outer
    // boundary and the cavity, and the handle bundle names both.
    assert_eq!(t.body.shells().count(), 2);
    assert_eq!(t.cavities.len(), 1);
    assert_eq!(
        t.cavities[0].origin,
        sweep::CavityOrigin::Hole { loop_index: 1 },
        "the cavity is keyed by the hole loop it revolves"
    );
    assert_ne!(t.cavities[0].shell, t.regions[0].shell);
    let cavity = t.body.get_shell(t.cavities[0].shell).unwrap();
    let outer = t.body.get_shell(t.regions[0].shell).unwrap();
    assert_eq!(cavity.solid, t.regions[0].solid);
    assert_eq!(outer.solid, t.regions[0].solid);
    assert_eq!(cavity.faces.len(), 4);
    assert_eq!(outer.faces.len(), 4);

    // Entity census: each shell is a 4-segment lamina ring — 4 walls,
    // 2 meridians (the cylinders'), 4 full-period rim self-loops, 4
    // vertices, and a ring per plane annulus.
    assert_eq!(counts(&t.body), (8, 12, 8, 4));

    // The handle bundle covers the hole loop with result-body keys.
    assert!(t.walls()[1].iter().all(Option::is_some));
    assert!(t.rims[1].iter().all(Option::is_some));
    assert!(t.poles[1].iter().all(Option::is_none));
    let RevolvedKind::Full { meridians, .. } = &t.kind else {
        panic!("full revolve")
    };
    assert_eq!(meridians.len(), 2);
    assert_eq!(
        meridians[1].iter().filter(|m| m.is_some()).count(),
        2,
        "the cavity's cylinders keep a meridian, its plane annuli none"
    );
    // The revolve's seam conventions hold inside the cavity exactly as
    // on the outer shell: the meridians of periodic walls (the two
    // cylinders) re-describe as the wall chart's own seam, derived.
    let hole_seams = meridians[1]
        .iter()
        .flatten()
        .filter(|m| chart_image(&t.body, **m).wrap && !authority(&t.body, **m).is_declared())
        .count();
    assert_eq!(hole_seams, 2);

    // Mass properties = outer minus hole, both derived independently
    // by Pappus (2π·r̄·A for volumes, 2π·r̄·L per wall for areas):
    //   outer: A = 1·1 at r̄ = 1.5           → V₊ = 2π·1.5
    //   hole:  A = 0.5·0.5 at r̄ = 1.5       → V₋ = 2π·0.375
    //   outer walls: 2π(1.5 + 2 + 1.5 + 1)  = 2π·6
    //   hole walls:  2π·0.5·(1.5+1.75+1.5+1.25) = 2π·3
    let pi = core::f64::consts::PI;
    let props = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(&t.body),
            Tol::witness(),
        ),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap();
    let v_expect = 2.0 * pi * (1.5 - 0.375);
    let a_expect = 2.0 * pi * 9.0;
    assert!(((props.enclosure.volume - v_expect) / v_expect).abs() < 1e-12);
    assert!(((props.enclosure.surface_area - a_expect) / a_expect).abs() < 1e-12);
    assert_eq!(props.enclosure.volume_pad, 0.0);
    assert_eq!(props.enclosure.area_pad, 0.0);
}

/// The annulus ring (klein wall 6's shape): two concentric circles
/// fully revolved — a torus with a toroidal cavity — pinned as the
/// degenerate no-crossing arm THROUGH THE VERDICT LOG: not one
/// `bool_`-named predicate fires. This fixture doubles the structural
/// claim: its walls are tori, which the boolean operand gate refuses
/// outright, so no reroute through the crossing pipeline could even
/// start.
#[test]
fn hollow_torus_runs_no_crossing_machinery() {
    let tol = Tol::witness();
    let (rc, ro, ri) = (5.0, 0.5, 0.35);
    let outer = profile::circle(Point2::new(rc, 0.0), ro, tol).unwrap();
    let inner = profile::circle(Point2::new(rc, 0.0), ri, tol).unwrap();
    let vp = validated(vec![outer.into(), inner.into()]);

    // The construction alone is bracketed: the door's finish reads the
    // shells' roles through the shared side reader, whose predicates
    // are the Boolean's.
    let bracket = geom_core::k_stats::Bracket::open();
    sweep::test_support::revolve_construction(&vp, axis_y(), Revolution::Full, tol).unwrap();
    let verdicts = bracket.finish().verdicts;
    let t = revolve(&vp, axis_y(), Revolution::Full, tol).unwrap();
    assert!(
        !verdicts.is_empty(),
        "the construction decides through the funnel"
    );
    let crossing: Vec<_> = verdicts
        .iter()
        .filter(|v| crate::common::crossing::decided_by_crossing(v.predicate))
        .collect();
    assert!(
        crossing.is_empty(),
        "the ring is the degenerate no-crossing arm: no crossing-pipeline \
         predicate may fire, got {crossing:?}"
    );

    assert_all_tiers(&t.body);
    assert_eq!(t.body.shells().count(), 2);
    assert_eq!(t.cavities.len(), 1);

    // Torus closed forms (independent): V = 2π²·Rc·(ro² − ri²),
    // A = 4π²·Rc·(ro + ri).
    let pi = core::f64::consts::PI;
    let props = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(&t.body), tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .unwrap();
    let v_expect = 2.0 * pi * pi * rc * (ro * ro - ri * ri);
    let a_expect = 4.0 * pi * pi * rc * (ro + ri);
    assert!(((props.enclosure.volume - v_expect) / v_expect).abs() < 1e-12);
    assert!(((props.enclosure.surface_area - a_expect) / a_expect).abs() < 1e-12);
}

/// A multi-hole profile: one cavity per hole, each with its own
/// closed-form contribution.
#[test]
fn two_holes_two_cavities() {
    let outer = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(3.0, 0.0),
        Point2::new(3.0, 3.0),
        Point2::new(1.0, 3.0),
    ]);
    let h1 = ProfileLoop::polygon([
        Point2::new(1.5, 0.5),
        Point2::new(2.5, 0.5),
        Point2::new(2.5, 1.0),
        Point2::new(1.5, 1.0),
    ]);
    let h2 = ProfileLoop::polygon([
        Point2::new(1.5, 1.5),
        Point2::new(2.0, 1.5),
        Point2::new(2.0, 2.5),
        Point2::new(1.5, 2.5),
    ]);
    let vp = validated(vec![outer, h1, h2]);
    let t = revolve(&vp, axis_y(), Revolution::Full, Tol::witness()).unwrap();
    assert_all_tiers(&t.body);
    assert_eq!(t.body.shells().count(), 3);
    assert_eq!(t.cavities.len(), 2);
    assert_ne!(t.cavities[0].shell, t.cavities[1].shell);
    assert_eq!(
        t.cavities.iter().map(|c| c.origin).collect::<Vec<_>>(),
        [1, 2].map(|loop_index| sweep::CavityOrigin::Hole { loop_index }),
        "one cavity per hole loop, in canonical order"
    );
    assert_eq!(t.walls().len(), 3);

    // Pappus, hole by hole: outer 2·3 at r̄ 2; h1 1·0.5 at r̄ 2;
    // h2 0.5·1 at r̄ 1.75.
    let pi = core::f64::consts::PI;
    let props = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(&t.body),
            Tol::witness(),
        ),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap();
    let v_expect = 2.0 * pi * (6.0 * 2.0 - 0.5 * 2.0 - 0.5 * 1.75);
    assert!(((props.enclosure.volume - v_expect) / v_expect).abs() < 1e-12);
}

/// An axis-touching OUTER with a hole: the outer builds as the
/// one-band wire (poles at the run's ends), the hole still inserts
/// as a lamina cavity — the case split composes.
#[test]
fn wire_outer_with_hole_cavity() {
    let outer = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 3.0),
        Point2::new(0.0, 3.0),
    ]);
    let hole = ProfileLoop::polygon([
        Point2::new(0.5, 1.0),
        Point2::new(1.5, 1.0),
        Point2::new(1.5, 2.0),
        Point2::new(0.5, 2.0),
    ]);
    let vp = validated(vec![outer, hole]);
    let t = revolve(&vp, axis_y(), Revolution::Full, Tol::witness()).unwrap();
    assert_all_tiers(&t.body);
    assert_eq!(t.body.shells().count(), 2);
    assert_eq!(t.cavities.len(), 1);
    let RevolvedKind::Full {
        wire, meridians, ..
    } = &t.kind
    else {
        panic!("full revolve")
    };
    // The outer is the wire case (its cylinder's one meridian, none on
    // its plane discs); the hole is lamina (a meridian per curved wall,
    // none on its plane annuli).
    assert_eq!(wire[..], [true]);
    assert_eq!(meridians[0].iter().filter(|m| m.is_some()).count(), 1);
    assert_eq!(meridians[1].iter().filter(|m| m.is_some()).count(), 2);

    // Pappus: outer cylinder solid 2·3 at r̄ 1 minus hole 1·1 at r̄ 1.
    let pi = core::f64::consts::PI;
    let props = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(&t.body),
            Tol::witness(),
        ),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap();
    let v_expect = 2.0 * pi * (6.0 * 1.0 - 1.0 * 1.0);
    assert!(((props.enclosure.volume - v_expect) / v_expect).abs() < 1e-12);
}

/// D9 determinism: the holed full revolve replays byte-identically
/// (two builds of the same input agree entity-for-entity on counts
/// and mass properties bit-for-bit).
#[test]
fn holed_full_revolve_replays() {
    let hole = ProfileLoop::polygon([
        Point2::new(1.25, 0.25),
        Point2::new(1.75, 0.25),
        Point2::new(1.75, 0.75),
        Point2::new(1.25, 0.75),
    ]);
    let build = || {
        let vp = validated(vec![washer(), hole.clone()]);
        revolve(&vp, axis_y(), Revolution::Full, Tol::witness()).unwrap()
    };
    let (a, b) = (build(), build());
    assert_eq!(counts(&a.body), counts(&b.body));
    let pa = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(&a.body),
            Tol::witness(),
        ),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap();
    let pb = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(&b.body),
            Tol::witness(),
        ),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap();
    assert_eq!(pa.enclosure.volume.to_bits(), pb.enclosure.volume.to_bits());
    assert_eq!(
        pa.enclosure.surface_area.to_bits(),
        pb.enclosure.surface_area.to_bits()
    );
}
