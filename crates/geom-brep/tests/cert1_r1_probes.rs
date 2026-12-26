//! **CERT-1 R1 adversarial probes** — reviewer-authored near-polar
//! bodies against the span-derived sphere extent and the
//! `(sin v, cos v)` rim lever (PR 1220, frozen head bc815c2c).
//!
//! Every row asserts a closed form or a typed refusal; each doc
//! comment says what the probe attacks. Generic over the scalar where
//! the interval lane matters.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf;
use crate::shared::tol::band;
use crate::shared::topo;
use geom::Surface;
use geom_brep::props::{LoopEdge, PropsError, curved_face, require_iso_rectangle};
use geom_core::Real;

const RS: f64 = 0.010;
const PI: f64 = core::f64::consts::PI;

fn sphere<T: Real>() -> Surface<T> {
    surf::sphere(RS)
}

/// Rim at latitude `v`, azimuth `u0 → u1`.
fn rim<T: Real>(v: f64, u0: f64, u1: f64, a: u32, b: u32) -> LoopEdge<T> {
    topo::sphere_rim(RS, v, u0, u1, a, b)
}

/// Meridian great circle at azimuth `u`; parameter = latitude on the
/// `u` side, `t = π/2` the north pole, `(π/2, 3π/2)` the far side.
fn great<T: Real>(u: f64, t0: f64, t1: f64, a: u32, b: u32) -> LoopEdge<T> {
    topo::sphere_great(RS, u, t0, t1, a, b)
}

fn assert_area(kind: &str, edges: &[LoopEdge<f64>], exact: f64) {
    match curved_face(&sphere(), edges, geom_brep::FaceSense::ALONG, band()) {
        Ok(fc) => {
            let rel = (fc.area - exact).abs() / exact;
            assert!(
                rel < 1e-12,
                "{kind}: area {:.15e} != exact {exact:.15e} (rel {rel:.3e})",
                fc.area
            );
        }
        Err(e) => panic!("{kind}: refused: {e:?}"),
    }
}

// ------------------------------------------------------------------
// Extent — pole-crossing arcs at varied anchors and windings
// ------------------------------------------------------------------

/// Half-cap with the split vertex at several latitudes, including
/// past the pole (t = 2.0 > π/2) and barely off the base (t = 0.6):
/// the folded extent must not depend on where the ordinary vertex
/// sits.
#[test]
fn probe_half_cap_split_anchor_sweep() {
    let b = 0.5;
    for split in [0.6, 1.2, core::f64::consts::FRAC_PI_2, 2.0, PI - 0.51] {
        let edges = vec![
            rim(b, 0.0, PI, 0, 1),
            great(0.0, PI - b, split, 1, 2),
            great(0.0, split, b, 2, 0),
        ];
        assert_area(
            &format!("half-cap split at t={split}"),
            &edges,
            RS * RS * PI * (1.0 - b.sin()),
        );
    }
}

/// Split vertex EXACTLY at the north pole: both meridian arcs are
/// anchored at a chart pole (one endpoint latitude is exactly 1), the
/// `geom_brep::MeridianRead::Pole` decision sits on its Zero. The half-cap area
/// must be unchanged.
#[test]
fn probe_half_cap_split_exactly_at_the_pole() {
    let b = 0.5;
    let edges = vec![
        rim(b, 0.0, PI, 0, 1),
        great(0.0, PI - b, core::f64::consts::FRAC_PI_2, 1, 2),
        great(0.0, core::f64::consts::FRAC_PI_2, b, 2, 0),
    ];
    assert_area(
        "half-cap split exactly at the pole",
        &edges,
        RS * RS * PI * (1.0 - b.sin()),
    );
}

/// Rimless hemisphere with an ASYMMETRIC split: one arc spans 3π/2
/// (contains BOTH poles), the other π/2 (contains neither). The
/// one-arc-two-poles case exercises both pushes of the span fold on a
/// single edge.
#[test]
fn probe_rimless_one_arc_carries_both_poles() {
    let a = 0.3;
    let edges = vec![
        great(0.0, a, a + 1.5 * PI, 0, 1),
        great(0.0, a + 1.5 * PI, a + 2.0 * PI, 1, 0),
    ];
    assert_area(
        "rimless hemisphere, both poles in one arc",
        &edges,
        2.0 * PI * RS * RS,
    );
}

/// Rimless hemisphere split exactly AT its poles — the loop the arm
/// was written for, with each arc ANCHORED at a pole (t0 = π/2 and
/// t0 = 3π/2): the pole containment decision is exactly Zero at both
/// ends of both arcs and the fold must still produce [−1, 1].
#[test]
fn probe_rimless_pole_split_anchored_at_poles() {
    let h = core::f64::consts::FRAC_PI_2;
    let edges = vec![
        great(0.0, h, 3.0 * h, 0, 1),
        great(0.0, 3.0 * h, 5.0 * h, 1, 0),
    ];
    assert_area(
        "rimless hemisphere anchored at its poles",
        &edges,
        2.0 * PI * RS * RS,
    );
}

/// The same pole-anchored loop through the INTERVAL scalar: the
/// stored spans put every `geom_brep::MeridianRead::Pole` decision exactly on
/// its Zero with the sign enclosure straddling — the shipped chord
/// margin must stay tight (±chord hull) and certify without
/// escalating. The first draft's `atan2`/`floor` margin is expected
/// to blow up here (branch cut at the south-pole anchor, integer
/// step at the north's).
#[test]
fn probe_interval_pole_anchored_hemisphere_certifies() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let h = core::f64::consts::FRAC_PI_2;
    let edges: Vec<LoopEdge<Interval>> = vec![
        great(0.0, h, 3.0 * h, 0, 1),
        great(0.0, 3.0 * h, 5.0 * h, 1, 0),
    ];
    let fc = curved_face(
        &sphere::<Interval>(),
        &edges,
        geom_brep::FaceSense::ALONG,
        band(),
    )
    .expect("pole-anchored hemisphere must certify at interval");
    let exact = 2.0 * PI * RS * RS;
    let (lo, hi) = (fc.area.lo(), fc.area.hi());
    assert!(
        lo <= exact && exact <= hi && (hi - lo) < 1e-9,
        "interval area [{lo:e}, {hi:e}] must tightly enclose {exact:e}"
    );
}

/// The half-cap through the interval scalar, split at an ordinary
/// vertex: the accepting path of `geom_brep::MeridianRead::Pole` (sign
/// decisively positive) must also hold at interval.
#[test]
fn probe_interval_half_cap_certifies() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let b = 0.5;
    let edges: Vec<LoopEdge<Interval>> = vec![
        rim(b, 0.0, PI, 0, 1),
        great(0.0, PI - b, 1.0, 1, 2),
        great(0.0, 1.0, b, 2, 0),
    ];
    let fc = curved_face(
        &sphere::<Interval>(),
        &edges,
        geom_brep::FaceSense::ALONG,
        band(),
    )
    .expect("split half-cap must certify at interval");
    let exact = RS * RS * PI * (1.0 - 0.5_f64.sin());
    let (lo, hi) = (fc.area.lo(), fc.area.hi());
    assert!(
        lo <= exact && exact <= hi && (hi - lo) < 1e-9,
        "interval area [{lo:e}, {hi:e}] must tightly enclose {exact:e}"
    );
}

// ------------------------------------------------------------------
// The rim lever — separations spanning the band
// ------------------------------------------------------------------

/// The 893 step at rim separations spanning the band, at the shape
/// door (`require_iso_rectangle`), whose parse still reads
/// rim levels: chords of `0.25·zero` and `0.5·zero` accept (one level
/// by this ε); `10·escalate` and `1000·escalate` refuse by the named
/// predicate; the seam between `zero` and `escalate` may go either way
/// but must REFUSE typed, never accept the step. Each rung is stated
/// the way the certified world can state it: above the band the step
/// is a meridian edge (the staircase); at and below the escalation band
/// that edge's span is one certification refuses or escalates as not
/// forward, so the two rims meet at a junction instead and the rung
/// asks `geom_brep::RimRead::Level` alone. The flux lane reads no level: the
/// staircase measures its own area exactly.
#[test]
fn probe_near_polar_separation_ladder() {
    let b = band();
    let d0 = 0.002;
    let v2 = core::f64::consts::FRAC_PI_2 - d0;
    let ladder: [(f64, &str); 5] = [
        (0.25 * b.zero(), "accept"),
        (0.5 * b.zero(), "accept"),
        (3.0 * b.zero().max(0.3 * b.escalate()), "refuse-any"),
        (10.0 * b.escalate(), "refuse-iso"),
        (1000.0 * b.escalate(), "refuse-iso"),
    ];
    for (sep, want) in ladder {
        let dv = sep / RS;
        let edges = if want == "refuse-iso" {
            vec![
                rim(0.2, -1.0, 1.0, 0, 1),
                great(1.0, 0.2, v2, 1, 2),
                rim(v2, 1.0, 0.0, 2, 3),
                great(0.0, v2, v2 - dv, 3, 4),
                rim(v2 - dv, 0.0, -1.0, 4, 5),
                great(-1.0, v2 - dv, 0.2, 5, 0),
            ]
        } else {
            vec![
                rim(0.2, -1.0, 1.0, 0, 1),
                great(1.0, 0.2, v2, 1, 2),
                rim(v2, 1.0, 0.0, 2, 3),
                rim(v2 - dv, 0.0, -1.0, 3, 4),
                great(-1.0, v2 - dv, 0.2, 4, 0),
            ]
        };
        let got = require_iso_rectangle(&sphere::<f64>(), &edges, b);
        match want {
            "accept" => {
                got.unwrap_or_else(|e| panic!("sep {sep:e}: sub-band step refused: {e:?}"));
            }
            "refuse-iso" => {
                assert!(
                    matches!(
                        got,
                        Err(PropsError::NotIsoRectangle {
                            what
                        }) if what == geom_brep::RimRead::Level.key()),
                    "sep {sep:e}: staircase must refuse by geom_brep::RimRead::Level: {got:?}"
                );
                let exact = RS * RS * ((v2 - dv).sin() + v2.sin() - 2.0 * 0.2_f64.sin());
                assert_area(&format!("sep {sep:e}: the staircase"), &edges, exact);
            }
            "refuse-any" => assert!(
                got.is_err(),
                "sep {sep:e} (ambiguity seam): must refuse typed, got {got:?}"
            ),
            _ => unreachable!(),
        }
    }
}

/// The SAME separation at the equator and near the pole must decide
/// the same way at the shape door now that the chord is direction-true:
/// 10·escalate of true separation refuses in both regimes (the old
/// axial lever refused at the equator and accepted near the pole). The
/// flux lane measures the staircase at every latitude.
#[test]
fn probe_lever_is_latitude_uniform() {
    let b = band();
    let dv = 10.0 * b.escalate() / RS;
    for base in [0.1, 1.2, core::f64::consts::FRAC_PI_2 - 0.002] {
        let (v1, v2) = (base - dv, base);
        let edges = vec![
            rim(0.05, -1.0, 1.0, 0, 1),
            great(1.0, 0.05, v2, 1, 2),
            rim(v2, 1.0, 0.0, 2, 3),
            great(0.0, v2, v1, 3, 4),
            rim(v1, 0.0, -1.0, 4, 5),
            great(-1.0, v1, 0.05, 5, 0),
        ];
        assert!(
            matches!(
                require_iso_rectangle(&sphere::<f64>(), &edges, b),
                Err(PropsError::NotIsoRectangle {
                    what
                }) if what == geom_brep::RimRead::Level.key()),
            "staircase at base latitude {base} must refuse at the door"
        );
        let exact = RS * RS * (v1.sin() + v2.sin() - 2.0 * 0.05_f64.sin());
        assert_area(&format!("staircase at base latitude {base}"), &edges, exact);
    }
}

// ------------------------------------------------------------------
// The boundary of the served lane
// ------------------------------------------------------------------

/// A polar CAP — one full rim at latitude `b`, no meridians: the pole
/// is in the face INTERIOR. This probe recorded the refusal that became
/// issue 1250. The rim has a pole on each side, so its loop encodes no
/// side and the face measures under its bit by Gauss–Bonnet: the cap
/// `2πR²(1 − sin b)` traversed `+u`, and the ball minus that cap
/// traversed the other way. Validity, not props, owes the refusal the
/// pole-in-the-interior rule calls for.
#[test]
fn probe_full_polar_cap_disposition() {
    let b: f64 = 0.5;
    for (u0, u1, exact) in [
        (0.0, 2.0 * PI, 2.0 * PI * RS * RS * (1.0 - b.sin())),
        (2.0 * PI, 0.0, 2.0 * PI * RS * RS * (1.0 + b.sin())),
    ] {
        let edges = vec![rim(b, u0, u1, 0, 0)];
        let got = curved_face(
            &sphere::<f64>(),
            &edges,
            geom_brep::FaceSense::ALONG,
            band(),
        )
        .unwrap_or_else(|e| panic!("the cap disposition changed: {e:?}"));
        let rel = (got.area - exact).abs() / exact;
        assert!(rel < 1e-12, "cap {u0}->{u1}: area {} vs {exact}", got.area);
    }
}

/// A GENUINE near-polar rectangular band (both rims at the extremes,
/// domain honestly [0,1] × [v1, v2]) whose rims are 10·escalate of
/// TRUE separation apart measures its own area, `R²·(sin v2 − sin v1)`,
/// though both rims' sines round to within a few ulps of each other: the
/// face is read about its anchor, and its area premise as the region's
/// width, not as its solid angle levered by the radius, which is
/// `cos v̄` of that width and in band.
#[test]
fn probe_near_polar_true_rectangle_disposition() {
    let b = band();
    let d0 = 0.002;
    let v2 = core::f64::consts::FRAC_PI_2 - d0;
    let dv = 10.0 * b.escalate() / RS;
    let v1 = v2 - dv;
    let edges = vec![
        rim(v1, 0.0, 1.0, 0, 1),
        great(1.0, v1, v2, 1, 2),
        rim(v2, 1.0, 0.0, 2, 3),
        great(0.0, v2, v1, 3, 0),
    ];
    let got = curved_face(&sphere::<f64>(), &edges, geom_brep::FaceSense::ALONG, b);
    let area = 2.0 * RS * RS * (0.5 * (v1 + v2)).cos() * (0.5 * (v2 - v1)).sin();
    let got = got.expect("the near-polar rectangle measures").area;
    // Its corners round at `ε` of the radius, `ε/(v2 − v1)` of its width.
    assert!(
        (got - area).abs() <= 8.0 * f64::EPSILON / (v2 - v1) * area,
        "near-polar true rectangle: {got:e} against {area:e}"
    );
}
