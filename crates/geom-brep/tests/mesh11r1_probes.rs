//! **Reviewer probes for the arc-branch door** (independent review of
//! the MESH-11 head). Nothing here is a fix; every row either attacks
//! the door's band from the outside or records a measurement the unit's
//! own suite does not take.
//!
//! Offsets are expressed in the run's OWN `Band` (`zero`, `escalate`),
//! never as an eps literal, so the rows read the same at every ε row of
//! the matrix.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::surf;
use crate::shared::tol::band;
use crate::shared::topo;
use crate::shared::topo::edge;
use geom::Curve3;
use geom::Surface;
use geom_brep::props::{
    LoopEdge, PropsError, curved_face, require_iso_rectangle, require_one_chart_branch,
};
use geom_core::Tol;

const RS: f64 = 0.010;

fn sphere() -> Surface<f64> {
    surf::sphere(RS)
}

fn rim(v: f64, u0: f64, u1: f64, a: u32, b: u32) -> LoopEdge<f64> {
    topo::sphere_rim(RS, v, u0, u1, a, b)
}

/// The meridian great circle at azimuth `u`; its parameter IS the
/// latitude on the `u` side, so `π/2` is the north pole and `-π/2`
/// (equivalently `3π/2`) the south pole.
fn great(u: f64, t0: f64, t1: f64, a: u32, b: u32) -> LoopEdge<f64> {
    topo::sphere_great(RS, u, t0, t1, a, b)
}

/// The half-cap split by a vertex `d` radians BEYOND the north pole:
/// edge 1's span `[π/2 + d, π − b]` ends `d` past the pole going one
/// way, so the pole sits `d` INSIDE edge 2's span `[b, π/2 + d]`.
fn split_past_the_pole(d: f64) -> Vec<LoopEdge<f64>> {
    let b = 0.5;
    let split = core::f64::consts::FRAC_PI_2 + d;
    vec![
        rim(b, 0.0, core::f64::consts::PI, 0, 1),
        great(0.0, core::f64::consts::PI - b, split, 1, 2),
        great(0.0, split, b, 2, 0),
    ]
}

/// **The band attack.** An arc ending 0.25, 1 and 4 band-widths PAST a
/// pole, at whatever ε this run carries. The unit's own rows only
/// exercise `Zero` (0.5× and 0.125× the coincidence threshold) and a
/// decisive `Positive` (10× the escalation threshold); these are the
/// three rungs between, including the INDETERMINATE band, which no row
/// in the unit reaches.
#[test]
fn r1_arcs_ending_past_a_pole_across_the_whole_band() {
    let (zero, esc) = (band().zero(), band().escalate());
    println!(
        "R1 band: zero={zero:e} escalate={esc:e} eps={:e}",
        Tol::witness().get().eps
    );
    // Deviations in METRES, then converted to the arc's own angular
    // offset by the lever R — the door's own dimensional story.
    let rungs: [(&str, f64); 5] = [
        ("0.25 * zero", 0.25 * zero),
        ("1.00 * zero", zero),
        ("0.5*(zero+esc) [indeterminate]", 0.5 * (zero + esc)),
        ("1.00 * escalate", esc),
        ("4.00 * escalate", 4.0 * esc),
    ];
    for (name, dev) in rungs {
        let face = split_past_the_pole(dev / RS);
        let shape = require_iso_rectangle(&sphere(), &face, band());
        let branch = require_one_chart_branch(&sphere(), &face, band());
        println!("R1 rung {name}: dev={dev:e} m  shape={shape:?}  branch={branch:?}");
    }
    // The two ends of the ladder are the claims worth pinning: below
    // the coincidence threshold the door MUST admit (CERT-1's split
    // vertex row is the same shape), and decisively above the
    // escalation threshold it MUST refuse.
    assert_eq!(
        require_one_chart_branch(&sphere(), &split_past_the_pole(0.25 * zero / RS), band()),
        Ok(()),
        "a quarter of the coincidence threshold past the pole is an arc that ENDS at it"
    );
    assert!(
        matches!(
            require_one_chart_branch(&sphere(), &split_past_the_pole(4.0 * esc / RS), band()),
            Err(PropsError::NotOneChartBranch { edge: 2, .. })
        ),
        "four escalation widths past the pole is a definite crossing"
    );
    // The indeterminate rung: a margin between the two thresholds is a
    // pole the band cannot place, and the door says so with its cause
    // rather than answer one branch, so its `Ok` means decided.
    let indeterminate = require_one_chart_branch(
        &sphere(),
        &split_past_the_pole(0.5 * (zero + esc) / RS),
        band(),
    );
    assert!(
        matches!(
            &indeterminate,
            Err(PropsError::Escalated { cause, .. })
                if cause.predicate == Some(geom_brep::MeridianRead::Pole.erased())
        ),
        "an indeterminate membership margin escalates under the pole's name: \
         {indeterminate:?}"
    );
}

/// **The SOUTH pole is the second margin, and nothing in the unit's
/// suite crosses it.** Every refusing sphere row in
/// `mesh11_arc_branch.rs` crosses the north pole, i.e. entry 0 of
/// `sphere_meridian_pole_margins`' pair. This crosses the south pole
/// only.
#[test]
fn r1_a_south_pole_crossing_arc_is_refused_too() {
    let b = -0.5;
    let face = vec![
        rim(b, 0.0, core::f64::consts::PI, 0, 1),
        great(0.0, b, -core::f64::consts::PI - b, 1, 0),
    ];
    let branch = require_one_chart_branch(&sphere(), &face, band());
    println!(
        "R1 south-pole face: shape={:?} branch={branch:?}",
        require_iso_rectangle(&sphere(), &face, band())
    );
    assert!(
        matches!(branch, Err(PropsError::NotOneChartBranch { .. })),
        "a span containing the SOUTH pole leaves the branch too; got {branch:?}"
    );
}

/// **CERT-1's multi-wrap face: both doors and the flux lane refuse it,
/// on one bound.**
/// As reviewed, `cert1_sphere_polar` asserted the closed form on a 3π
/// span and the claim was that the branch door refused exactly there —
/// two doors, two answers on one face. A 3π span is not an arc
/// certification produces, and the parse now refuses it by
/// certification's own bound (issue 1601) before either door's own
/// question is asked: the shape door through the parse and the branch
/// door by repeating the same decide ahead of its pole test, both as
/// `geom_brep::MeridianRead::SpanWinding`; the flux lane on every arc of the
/// loop, as `geom_brep::SphereFaceRead::ArcSpanWinding`. Re-aimed accordingly — the
/// row that would redden if either door answered the span again.
#[test]
fn r1_the_multi_wrap_span_splits_the_two_doors() {
    let pi = core::f64::consts::PI;
    let pair = vec![
        great(0.0, 0.0, 3.0 * pi, 0, 1),
        great(0.0, 3.0 * pi, 4.0 * pi, 1, 0),
    ];
    let winding = |r: &Result<(), PropsError>| {
        matches!(
            r,
            Err(PropsError::SpanUncertified {
                what
            }) if *what == geom_brep::MeridianRead::SpanWinding.key())
    };
    let shape = require_iso_rectangle(&sphere(), &pair, band());
    let fc = curved_face(&sphere(), &pair, geom_brep::FaceSense::ALONG, band()).map(|_| ());
    let branch = require_one_chart_branch(&sphere(), &pair, band());
    println!("R1 multi-wrap: shape={shape:?} flux={fc:?} branch={branch:?}");
    assert!(winding(&shape), "the shape door: {shape:?}");
    assert!(
        matches!(
            fc,
            Err(PropsError::SphereLoop {
                what
            }) if what == geom_brep::SphereFaceRead::ArcSpanWinding.key()),
        "the flux lane: {fc:?}"
    );
    assert!(winding(&branch), "the branch door: {branch:?}");
}

/// **The cone arm's rim/meridian guard — the defect this probe found,
/// and its fix, on one row.** As written for the review the cone arm
/// had no guard of its own: the sphere arm filtered on
/// `geom_brep::FaceRead::CircleAxisClass` before measuring a pole against a circle,
/// while the cone arm read EVERY `Line` carrier as a generator, so a
/// line lying on no cone at all answered `NotOneChartBranch` — a
/// sentence about an apex it never approaches — where the SHAPE door
/// answers `geom_brep::MeridianRead::Generator`. What kept it honest was
/// entirely the layering claim (the shape door ran first), which a
/// public door may not rest on.
///
/// **Re-aimed by the union fix pass**: the arm now filters lines on
/// `geom_brep::MeridianRead::Apex`, the parse's own incidence margin and the
/// cone's mirror of the sphere's filter, so the assertion below is
/// inverted from what this probe recorded. The construction is the
/// probe's, unchanged — a line nowhere near the cone whose foot-point
/// parameter falls inside its stored span — and it is the row that
/// would redden if the guard were removed again.
#[test]
fn r1_the_cone_arm_does_not_read_a_stray_line_as_a_generator() {
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    ));
    // A line NOWHERE near the cone, whose foot-point parameter happens
    // to fall inside its stored span.
    let stray = vec![edge(
        Curve3::line(p3(5.0, 5.0, 5.0), geom_core::UnitVec3::exact_x()),
        -10.0,
        10.0,
        0,
        1,
    )];
    let shape = require_iso_rectangle(&cone, &stray, band());
    let branch = require_one_chart_branch(&cone, &stray, band());
    println!("R1 stray line on a cone: shape={shape:?} branch={branch:?}");
    assert!(
        shape.is_err(),
        "the SHAPE door is what refuses a line that is no generator; got {shape:?}"
    );
    assert_eq!(
        branch,
        Ok(()),
        "the branch door must SKIP a line that is no generator of this cone, not answer \
         about an apex it never approaches; got {branch:?}"
    );
}
