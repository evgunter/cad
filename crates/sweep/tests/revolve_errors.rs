//! Acceptance (e): revolve's typed refusals — half-plane crossings,
//! sliver radii (micro-radius revolve), degenerate/sliver/full-range/
//! poisoned angles, degenerate/poisoned axes, non-manifold axis
//! contact, an arc ending at a spindle sheet's apex, and arc-interior
//! half-plane violations. Every case is a
//! typed [`RevolveError`], never a panic or silent approximation.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common;

use core::f64::consts::PI;
use profile::RawLoop;

use geom_core::Vec2;
use geom_core::{Point2, Tol};
use profile::{ProfileLoop, test_support::bulge_loop};
use revolve_common::*;
use sweep::{Revolution, RevolveAxis, RevolveError, revolve};

fn washer() -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0),
    ])
}

#[test]
fn vertex_across_the_axis_is_typed() {
    let lp = ProfileLoop::polygon([
        Point2::new(-1.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(-1.0, 1.0),
    ]);
    let vp = validated(vec![lp]);
    let e = revolve(&vp, axis_y(), Revolution::Full, Tol::witness()).unwrap_err();
    assert!(matches!(e, RevolveError::VertexCrossesAxis { .. }), "{e:?}");
}

#[test]
fn sliver_radius_is_typed() {
    // Left edge a sliver away from the axis: r = 3ε sits inside the
    // (ε, Kε) band at every ε row — a micro-radius revolve.
    let r = 3.0 * eps();
    let lp = ProfileLoop::polygon([
        Point2::new(r, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(r, 1.0),
    ]);
    let vp = validated(vec![lp]);
    let e = revolve(&vp, axis_y(), Revolution::Full, Tol::witness()).unwrap_err();
    // The vertex's radius is the cylinder wall's, and this is its one
    // mint: under the revolve's own row, on the run's band.
    match e {
        RevolveError::SliverRadius { source, .. } => {
            assert_eq!(
                source.predicate,
                Some(geom::RadiusMint::RevolveVertex.erased())
            );
            assert_eq!(
                source.band,
                geom_core::Band::linear(Tol::witness()).unwrap()
            );
        }
        e => panic!("{e:?}"),
    }
}

/// The environment's K the wall-radius probe runs at: under 2, where a
/// band's escalation edge lies within twice its zero.
const NARROW_K: &str = "1.5";

/// **A cone wall whose angle to the axis rounds to a quarter turn is
/// refused typed, at the half-angle's mint.** The top edge rises `δ`
/// along the axis, which the band reads clear of zero, over a radial
/// run of `4e16·δ`: oblique on the band, and `atan` of the slope is the
/// `f64` nearest π/2, which is no half-angle. The refusal names the
/// wall and one recourse.
///
/// Mutant: `classify_segment` minting through a clamp to one ulp under
/// a quarter turn builds a cone here.
#[test]
fn a_cone_wall_a_quarter_turn_off_the_axis_has_no_half_angle() {
    let rise = 100.0 * eps();
    let run = 4e16 * rise;
    let lp = ProfileLoop::polygon([
        Point2::new(1.0, 0.0),
        Point2::new(1.0 + run, 0.0),
        Point2::new(1.0 + run, 1.0),
        Point2::new(1.0, 1.0 + rise),
    ]);
    let vp = validated(vec![lp]);
    let e = revolve(&vp, axis_y(), Revolution::Full, Tol::witness()).unwrap_err();
    match &e {
        RevolveError::WallHalfAngle {
            segment_index,
            refusal: geom::HalfAngleRefusal::Right { angle },
            ..
        } => {
            assert_eq!(*segment_index, 2);
            assert_eq!(angle.as_given(), None, "told as computed: {angle:?}");
        }
        other => panic!("a wall at a quarter turn has no half-angle: {other:?}"),
    }
    let text = e.to_string();
    assert_eq!(test_utils::refusal::recourse_markers(&text), 1, "{text}");
    assert!(
        text.starts_with("the cone swept by profile loop 0 segment 2 has no half-angle: "),
        "{text}"
    );
}

/// **A cylinder wall from a vertex the band reads on the axis has no
/// radius**, at a K under 2. The loop's left side runs from `0.9ε` to
/// `1.6ε` off the axis: at K = 1.5 the first reads on the axis and the
/// second past the band, while their difference `0.7ε` reads zero, so
/// the side is a line parallel to the axis whose start is pinned. Its
/// wall would be a cylinder of the radius the vertex's classification
/// read zero, and the revolve refuses it typed under that
/// classification's row, on the run's band. At K ≥ 2 no profile reaches
/// the arm, so the row runs in a child process at K = 1.5.
#[test]
fn a_wall_parallel_to_the_axis_from_a_pinned_vertex_has_no_radius() {
    let exe = std::env::current_exe().expect("test exe path");
    let probe = "child_a_wall_parallel_to_the_axis_from_a_pinned_vertex";
    let filter = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::{probe}"),
        None => probe.to_string(),
    };
    let out = std::process::Command::new(&exe)
        .args([filter.as_str(), "--ignored", "--exact", "--nocapture"])
        .env("CAD_AMBIGUITY_K", NARROW_K)
        .output()
        .expect("the probe process spawns");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && stdout.contains("1 passed"),
        "{probe} at K {NARROW_K}:\n{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// [`a_wall_parallel_to_the_axis_from_a_pinned_vertex_has_no_radius`]'s
/// body, at the K its parent sets.
#[test]
#[ignore = "run by its parent, at a K under 2"]
fn child_a_wall_parallel_to_the_axis_from_a_pinned_vertex() {
    let tol = Tol::witness();
    assert!(tol.k() < 2.0, "the parent sets K under 2: {}", tol.k());
    let e = eps();
    let side = [Point2::new(0.9 * e, 0.0), Point2::new(1.6 * e, 1.0)];
    let far = [Point2::new(1.0, 1.0), Point2::new(1.0, 0.0)];
    // Either winding: the canonical form orients the loop.
    for points in [
        [side[0], side[1], far[0], far[1]],
        [side[1], side[0], far[1], far[0]],
    ] {
        let vp = validated(vec![ProfileLoop::polygon(points)]);
        match revolve(&vp, axis_y(), Revolution::Full, tol) {
            Err(RevolveError::WallRadius {
                refusal: geom::RadiusRefusal::Band(source),
                ..
            }) => {
                assert_eq!(
                    source.predicate,
                    Some(geom::RadiusMint::RevolveVertex.erased())
                );
                assert_eq!(source.band, geom_core::Band::linear(tol).unwrap());
            }
            other => panic!("a pinned start's parallel wall: {other:?}"),
        }
    }
}

#[test]
fn degenerate_and_sliver_and_poisoned_angles_are_typed() {
    let vp = validated(vec![washer()]);
    let e = revolve(&vp, axis_y(), Revolution::Partial(0.0), Tol::witness()).unwrap_err();
    assert!(matches!(e, RevolveError::DegenerateAngle), "{e:?}");
    // Sliver: θ·r_max in the band (r_max = 2).
    let e = revolve(
        &vp,
        axis_y(),
        Revolution::Partial(1.5 * eps()),
        Tol::witness(),
    )
    .unwrap_err();
    assert!(matches!(e, RevolveError::AngleEscalated { .. }), "{e:?}");
    // Poisoned angle: decides nothing, escalates loudly.
    let e = revolve(&vp, axis_y(), Revolution::Partial(f64::NAN), Tol::witness()).unwrap_err();
    assert!(matches!(e, RevolveError::AngleEscalated { .. }), "{e:?}");
}

#[test]
fn full_range_partial_angles_are_typed() {
    let vp = validated(vec![washer()]);
    for theta in [2.0 * PI, -2.0 * PI, 3.0 * PI] {
        let e = revolve(&vp, axis_y(), Revolution::Partial(theta), Tol::witness()).unwrap_err();
        assert!(matches!(e, RevolveError::FullRangeAngle), "{theta}: {e:?}");
    }
}

#[test]
fn degenerate_and_poisoned_axes_are_typed() {
    let vp = validated(vec![washer()]);
    let zero = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 0.0),
    };
    let e = revolve(&vp, zero, Revolution::Full, Tol::witness()).unwrap_err();
    assert!(matches!(e, RevolveError::DegenerateAxis), "{e:?}");
    let poison = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(f64::NAN, f64::NAN),
    };
    // A poisoned axis is a length that is not a NUMBER, and that is
    // the question the door asks first — `NaN − NaN` is the scalar's
    // poison exactly as `∞ − ∞` is.
    let e = revolve(&vp, poison, Revolution::Full, Tol::witness()).unwrap_err();
    assert!(matches!(e, RevolveError::NonFiniteAxis), "{e:?}");
}

/// **An axis direction past the ~1e154 overflow band.** `norm2`
/// overflows to ∞, an infinite margin is maximally definite, and
/// `normalize` then divides by ∞: before the finiteness question went
/// first, `AxisFrame::build` returned `Ok` with `dir_sk = (0, 0)` and
/// the revolve went on to report `NonManifoldAxisContact` — every
/// profile vertex reads as radius 0 against a zero axis, so the
/// refusal that eventually surfaced named a contact that does not
/// exist. The profile here is a washer sitting at x ∈ [1, 2]: it
/// touches nothing.
#[test]
fn an_axis_direction_with_no_finite_length_is_typed() {
    let vp = validated(vec![washer()]);
    for dir in [
        Vec2::new(1e200, 0.0),
        Vec2::new(0.0, 1e200),
        Vec2::new(1e200, 1e200),
    ] {
        let axis = RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir,
        };
        let e = revolve(&vp, axis, Revolution::Full, Tol::witness()).unwrap_err();
        assert!(matches!(e, RevolveError::NonFiniteAxis), "{dir:?}: {e:?}");
        // The sentence names the cause and a recourse that can work.
        let msg = e.render(geom_brep::recourse::Reading::Build);
        assert!(msg.contains("no finite length"), "{msg}");
        assert!(msg.contains(geom_core::RANGE_RECOURSE), "{msg}");
    }
}

/// **An axis direction below the ~1e-162 underflow band.** The
/// components square to zero, so `norm2` is EXACTLY zero and the
/// classifier answers `Zero` definitely: before the underflow question
/// was asked, `AxisFrame::build` refused as `DegenerateAxis` — "no
/// definite length (zero or sliver)" with the coincidence recourse.
/// Both halves of that were false. The axis is not zero and it is not a
/// sliver: `(0, 1e-200)` names +Y exactly, and no tolerance recovers a
/// norm the format lost, because the squared norm is zero at every eps.
#[test]
fn an_axis_direction_whose_length_underflowed_is_typed() {
    let vp = validated(vec![washer()]);
    for dir in [
        Vec2::new(0.0, 1e-200),
        Vec2::new(1e-200, 0.0),
        Vec2::new(1e-200, 1e-200),
    ] {
        // The premise: the norm flushed, and the direction survives in
        // the witness the underflow question is asked against.
        assert_eq!(dir.norm(), 0.0, "{dir:?}");
        let axis = RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir,
        };
        let e = revolve(&vp, axis, Revolution::Full, Tol::witness()).unwrap_err();
        assert!(matches!(e, RevolveError::UnderflowedAxis), "{dir:?}: {e:?}");
        // The sentence names the end of the format it is, and the one
        // recourse that can work — not a coincidence band.
        let msg = e.render(geom_brep::recourse::Reading::Build);
        assert!(msg.contains("underflowed out of the format"), "{msg}");
        assert!(msg.contains(geom_core::RANGE_RECOURSE), "{msg}");
        assert_eq!(
            msg.matches(geom_core::COINCIDENCE_RECOURSE).count(),
            0,
            "{msg}"
        );
    }
}

#[test]
fn isolated_axis_vertex_in_full_revolve_is_non_manifold() {
    // Triangle touching the axis at exactly one vertex: revolving
    // fully would pinch the boundary at that point.
    let lp = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(1.0, 1.0),
    ]);
    let vp = validated(vec![lp]);
    let e = revolve(&vp, axis_y(), Revolution::Full, Tol::witness()).unwrap_err();
    assert!(
        matches!(e, RevolveError::NonManifoldAxisContact { .. }),
        "{e:?}"
    );
    // The same profile revolves fine PARTIALLY (axis vertex ordinary).
    let t = revolve(&vp, axis_y(), Revolution::Partial(1.0), Tol::witness()).unwrap();
    assert_all_tiers(&t.body);
}

// A full revolve of a holed profile, or of one meeting the axis in two
// or more runs, builds its cavities through the void-insertion door —
// `revolve_ring.rs` and `revolve_axis_gaps.rs` are the acceptance
// suites.

#[test]
fn arc_interior_across_the_axis_is_typed() {
    // A clockwise semicircle from (0, −1) to (0, 1) bulging through
    // (−1, 0), closed by a box out to x = 2: endpoints on the axis,
    // apex definitely across it from the box.
    let lp = bulge_loop(vec![
        (Point2::new(0.0, -1.0), -1.0),
        (Point2::new(0.0, 1.0), 0.0),
        (Point2::new(2.0, 1.0), 0.0),
        (Point2::new(2.0, -1.0), 0.0),
    ]);
    let vp = validated(vec![lp]);
    let e = revolve(&vp, axis_y(), Revolution::Partial(1.0), Tol::witness()).unwrap_err();
    assert!(matches!(e, RevolveError::ArcCrossesAxis { .. }), "{e:?}");
}

/// A one-segment loop: the full circle centred at `(cx, cy)` with radius
/// `r`, starting at carrier angle `phase`.
fn full_circle(cx: f64, cy: f64, r: f64, phase: f64) -> ProfileLoop<f64> {
    RawLoop::new([(
        Point2::new(cx + r * phase.cos(), cy + r * phase.sin()),
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(cx, cy),
            radius: r,
            sweep: core::f64::consts::TAU,
        }),
    )])
}

/// **The arc rule reads the interior before the ends**: an arc that
/// passes its circle's point of least radius crosses the axis, whether
/// or not an end of it is on the axis, so each of these refuses
/// `ArcCrossesAxis`.
///
/// - A full lemon circle (`R = −0.5, r = 1`) whose vertex is an apex.
/// - The lemon's long arc between its two apexes, through `x < 0`,
///   closed by a box out to `x = 2`.
#[test]
fn an_arc_through_its_least_radius_crosses_the_axis_whatever_its_ends() {
    let h = 0.75_f64.sqrt();
    for (what, lp) in [
        (
            "a full lemon circle from its apex",
            full_circle(-0.5, 0.0, 1.0, PI / 3.0),
        ),
        (
            "the lemon's long arc between its apexes",
            bulge_loop(vec![
                (Point2::new(0.0, -h), -(PI / 3.0).tan()),
                (Point2::new(0.0, h), 0.0),
                (Point2::new(2.0, h), 0.0),
                (Point2::new(2.0, -h), 0.0),
            ]),
        ),
    ] {
        let got = revolve(
            &validated(vec![lp]),
            axis_y(),
            Revolution::Partial(1.0),
            Tol::witness(),
        );
        assert!(
            matches!(got, Err(RevolveError::ArcCrossesAxis { .. })),
            "{what}: {:?}",
            got.map(|_| "built")
        );
    }
}

/// **An arc on a sheet's circle that dips across the axis crosses it**,
/// its ends clear of the axis: on an apple (`R = 0.5`) and a lemon
/// (`R = −0.5`), the arc from `(ρ, z)` the long way round through
/// `v = π` to `(ρ, −z)`, closed by a box out to `x = 3`.
#[test]
fn a_sheet_arc_dipping_across_the_axis_crosses_it() {
    for (what, big, v) in [("apple", 0.5, 1.5), ("lemon", -0.5, 0.5)] {
        let r = 1.0_f64;
        let (rho, z) = (big + r * f64::cos(v), r * f64::sin(v));
        let turn = 2.0 * PI - 2.0 * v;
        let lp = bulge_loop(vec![
            (Point2::new(rho, z), (turn / 4.0).tan()),
            (Point2::new(rho, -z), 0.0),
            (Point2::new(3.0, -z), 0.0),
            (Point2::new(3.0, z), 0.0),
        ]);
        let got = revolve(
            &validated(vec![lp]),
            axis_y(),
            Revolution::Full,
            Tol::witness(),
        );
        assert!(
            matches!(got, Err(RevolveError::ArcCrossesAxis { .. })),
            "{what}: {:?}",
            got.map(|_| "built")
        );
    }
}

/// **A revolved cylinder's radius is decided once, where its vertex is
/// classified**: a washer's two walls are cylinders whose radii are
/// their vertices' radial coordinates, each decided positive under
/// `geom::RadiusMint::RevolveVertex`, and that decision is the wall's radius witness.
/// The revolve's log holds no second reading of a radius.
///
/// Mutant: `classify_segment` minting the cylinder's radius afresh
/// (`geom::Radius::new(va.r, band)`) logs `geom::RadiusMint::Convention`.
#[test]
fn a_revolved_cylinders_radius_is_decided_once_at_its_vertex() {
    let vp = validated(vec![washer()]);
    let log = geom_core::k_stats::Bracket::open();
    let built = revolve(&vp, axis_y(), Revolution::Full, Tol::witness());
    let recorded = log.finish();
    let body = built.expect("the washer revolves").body;
    let radii: Vec<f64> = body
        .faces()
        .filter_map(|(f, _)| match body.face_surface(f) {
            Ok(geom::Surface::Cylinder { radius, .. }) => Some(radius.get()),
            _ => None,
        })
        .collect();
    assert_eq!(
        radii.len(),
        2,
        "the washer has two cylinder walls: {radii:?}"
    );
    let rows: Vec<geom_core::Predicate> = recorded.verdicts.iter().map(|v| v.predicate).collect();
    assert!(
        rows.contains(&geom::RadiusMint::RevolveVertex.erased()),
        "the vertices' radii are decided: {rows:?}"
    );
    assert!(
        !rows.contains(&geom::RadiusMint::Convention.erased()),
        "no wall's radius is decided a second time: {rows:?}"
    );
}
