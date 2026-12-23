//! The interval lane's rows for [`geom::Curve3::param_near`].
//!
//! The shipped body has no interval-specific block — the anchored
//! form's whole claim is that there is no fork — so this suite is the
//! only interval-specific artifact.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use geom_core::scalar_map::Included as _;

use geom::Curve3;
use geom_core::{Bounds, Point3, Real, Vec3, interval::Interval};
use geom_core::test_support::RawEnds as _;

/// The `f64` carrier and its componentwise lift — the SAME circle at
/// two scalars, which is what makes the enclosure comparison
/// meaningful.
fn pair() -> (Curve3<f64>, Curve3<Interval>) {
    let center = Point3::new(1.0, 2.0, 3.0);
    (
        Curve3::circle(
            center,
            Vec3::unit_z(),
            geom_core::Size::fixture(1.5),
            Vec3::unit_x(),
        ),
        Curve3::circle(
            center.map(Interval::from_f64),
            Vec3::unit_z().map(Interval::from_f64),
            geom_core::Size::fixture(Interval::from_f64(1.5)),
            Vec3::unit_x().map(Interval::from_f64),
        ),
    )
}

/// **The lane runs the same body, and the row can go red if it stops
/// doing so.** Three things are asserted, and each is a different way
/// the guarantee could degrade:
///
/// 1. **Enclosure** — the interval answer contains the `f64` one. A
///    mis-selected branch would put the `f64` value outside a narrow
///    enclosure a whole turn away, which is the failure the anchored
///    form exists to prevent.
/// 2. **Strictly inside the span** — the enclosure as a whole, not
///    just its centre. This is what a consumer's interiority trilean
///    will ask, so a widening that costs the split is caught here
///    rather than three layers down as an escalation.
/// 3. **A width BUDGET** — the enclosure is at most a few ulps of the
///    span. Without this the row passes on an answer of `[t₀, t₁]`,
///    which encloses everything and decides nothing; the budget is
///    what makes "no fork, no degradation" falsifiable instead of
///    merely true-by-containment.
///
/// The spans deliberately include a NEARLY-FULL period walked at
/// points near both ends — the seam-straddling regime the derivation
/// claims widens rather than mis-selects.
#[test]
fn the_interval_lane_holds_at_the_cut() {
    let (carrier64, carrier) = pair();
    for (t0, t1) in [(0.0, PI), (0.0, TAU * 0.999), (-5.0, -2.0)] {
        let span = t1 - t0;
        // A generous budget that is still far tighter than the span:
        // the derivation is three dot products and one `atan2`, so a
        // handful of ulps is the honest expectation, and 1e-9 of the
        // span catches any structural widening.
        let budget = span * 1e-9;
        let mid = (t0 + t1) * 0.5;
        for f in [0.001, 0.02, 0.5, 0.98, 0.999] {
            let t = t0 + span * f;
            let p = carrier64.eval(t);
            let got64 = carrier64.param_near(p, mid).unwrap();
            let got = carrier
                .param_near(p.map(Interval::from_f64), Interval::from_f64(mid))
                .unwrap();
            assert!(
                got.lo() <= got64 && got64 <= got.hi(),
                "span ({t0},{t1}) at {t}: f64 {got64} outside [{}, {}]",
                got.lo(),
                got.hi()
            );
            assert!(
                got.lo() > t0 && got.hi() < t1,
                "span ({t0},{t1}) at {t}: enclosure [{}, {}] not strictly inside",
                got.lo(),
                got.hi()
            );
            assert!(
                got.hi() - got.lo() <= budget,
                "span ({t0},{t1}) at {t}: enclosure width {:e} over budget {budget:e}",
                got.hi() - got.lo()
            );
        }
    }
}

/// **The FULL period, at the cut and the seam.** The two points nearest
/// the seam are half a turn from the middle, where a floor of the gap
/// would read a whole turn: the enclosure comes back narrow and on the
/// right copy, to the rounding of the `f64` point it is read at.
#[test]
fn a_full_period_reads_narrow_at_the_seam_without_mis_selecting() {
    let (carrier64, carrier) = pair();
    let (t0, t1) = (0.0, TAU);
    let mid = Interval::from_f64((t0 + t1) * 0.5);
    for t in [1e-6, 0.5, PI, TAU - 0.5, TAU - 1e-6] {
        let p = carrier64.eval(t);
        let got = carrier.param_near(p.map(Interval::from_f64), mid).unwrap();
        assert!(
            got.lo() - 1e-12 <= t && t <= got.hi() + 1e-12,
            "at {t}: truth outside [{}, {}]",
            got.lo(),
            got.hi()
        );
        assert!(
            got.hi() - got.lo() < 1e-12,
            "at {t}: width {:e}",
            got.hi() - got.lo()
        );
    }
}

/// **The endpoint-anchored entry point.** The offset door anchors at
/// the moving endpoint's own old parameter, not at a span midpoint, so
/// its interval posture is a separate claim: the enclosure of the
/// answer contains the truth for an anchor anywhere on the line, to the
/// rounding of the `f64` point it is read at, and stays narrow.
///
/// **The grid runs all the way to `±π`.** Strictly inside the half
/// turn, `near + δ` is the unique branch within half a turn and the
/// enclosure contains that number. At `|δ| = π` the point has two such
/// branches, `near ± π`, and which one the point's own rounding puts
/// nearer names the copy, so the boundary asserts that the enclosure
/// holds one of them within half a turn of the anchor.
#[test]
fn an_endpoint_anchor_encloses_the_truth_at_every_offset() {
    let (carrier64, carrier) = pair();
    for near in [-9.0, -PI, 0.0, 0.7, 7.0] {
        for delta in [-PI, -3.0, -0.5, 0.0, 0.5, 3.0, PI] {
            let t = near + delta;
            let p = carrier64.eval(t);
            let got = carrier
                .param_near(p.map(Interval::from_f64), Interval::from_f64(near))
                .unwrap();
            if delta.abs() == PI {
                // The two legitimate answers, a turn apart. Either may
                // be the one enclosed; neither may be missed by both.
                let encloses = |x: f64| got.lo() - 1e-12 <= x && x <= got.hi() + 1e-12;
                assert!(
                    encloses(near + PI) || encloses(near - PI),
                    "near={near} delta={delta}: [{}, {}] holds neither half-turn branch",
                    got.lo(),
                    got.hi()
                );
                // …and whichever it is, it is still within half a turn
                // of the anchor, which is the guarantee a consumer
                // reads. A whole-turn mis-selection would break this.
                assert!(
                    (got.lo() - near).abs() <= PI + 1e-9 && (got.hi() - near).abs() <= PI + 1e-9,
                    "near={near} delta={delta}: [{}, {}] leaves the half turn",
                    got.lo(),
                    got.hi()
                );
                continue;
            }
            assert!(
                got.lo() - 1e-12 <= t && t <= got.hi() + 1e-12,
                "near={near} delta={delta}: truth {t} outside [{}, {}]",
                got.lo(),
                got.hi()
            );
            assert!(
                got.hi() - got.lo() < 1e-9,
                "near={near} delta={delta}: enclosure width {:e}",
                got.hi() - got.lo()
            );
        }
    }
}

/// The LINE arm carries no `atan2` and so no cut: the enclosure is the
/// projection's own, and it does not move with the anchor.
#[test]
fn the_line_arm_has_no_cut_to_widen_at() {
    let line = Curve3::line(
        Point3::new(0.5, -1.0, 2.0).map(Interval::from_f64),
        geom::stated_direction(Vec3::new(2.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0))
            .included::<geom_core::Interval>(),
    );
    let p = line.eval(Interval::from_f64(3.25));
    let first = line.param_near(p, Interval::from_f64(0.0)).unwrap();
    for near in [-100.0, 0.0, 1e6] {
        let got = line.param_near(p, Interval::from_f64(near)).unwrap();
        assert!(
            got.lo() == first.lo() && got.hi() == first.hi(),
            "near={near}: the line arm's enclosure moved with its anchor"
        );
    }
    assert!(first.lo() <= 3.25 && 3.25 <= first.hi());
}

/// **What the anchored form costs the interval lane, measured.** The
/// retired spellings read the seam frame directly — `atan2(w·v_ref,
/// w·u_ref)` on the stored vectors — and then SELECTED a turn, by
/// `floor` in one copy and by a five-candidate `.lo()` scan in the
/// other. This form re-frames at the anchor instead, so its `atan2`
/// arguments carry the enclosure of one `sin_cos`, and the row pins
/// what that is worth: both forms land within a handful of ulps of a
/// radian — measured across this grid, the anchored one runs from
/// narrower than the bare seam read to about four times its width, and
/// never leaves the ulp scale.
///
/// That is the whole price, and it buys the removal of the selection
/// step — where `floor` across an integer widens to a WHOLE TURN and a
/// fixed `k` window cannot reach a span more than two turns out. A few
/// ulps against an unbounded widening mode is the trade this
/// consolidation makes, stated as a number so a future change that
/// makes it structural goes red here.
#[test]
fn the_anchored_form_costs_the_lane_a_few_ulps_and_no_selection() {
    let (carrier64, carrier) = pair();
    let Curve3::Circle(the_circle @ geom::Circle { .. }) = carrier else {
        panic!("a circle fixture")
    };
    let carrier_frame = the_circle.frame();
    let (center, axis, u_ref) = (
        carrier_frame.origin(),
        carrier_frame.axis(),
        carrier_frame.u_ref(),
    );
    let v_ref = axis.cross(u_ref);
    for near in [0.0_f64, 0.3, 1.0, 2.031_350_318_476_219_4, 3.0] {
        for delta in [-1.0_f64, -0.1, 0.0, 0.1, 1.0] {
            let p = carrier64.eval(near + delta).map(Interval::from_f64);
            let anchored = carrier.param_near(p, Interval::from_f64(near)).unwrap();
            let w = p - center;
            let seam = w.dot(v_ref).atan2(w.dot(u_ref));
            let (wa, ws) = (anchored.hi() - anchored.lo(), seam.hi() - seam.lo());
            // A few ulps of a radian, both of them. The absolute cap is
            // what catches a STRUCTURAL widening; the ratio would only
            // catch a change in the constant.
            assert!(
                wa < 1e-14 && ws < 1e-14,
                "near={near} delta={delta}: anchored {wa:e}, seam {ws:e}"
            );
            // No RATIO is asserted. At an anchor whose own frame makes
            // the seam read's arguments exact, that read has zero
            // width, and a ratio against zero is a claim about the
            // fixture rather than about the two forms. The cap above is
            // the claim; the prose carries the comparison.
        }
    }
}

/// **A box reaching the centre decides no angle.** On a circle of radius
/// `1e-3`, a box about the point at angle `0.3` that reaches the centre
/// holds directions of every angle; the read must enclose the true angle
/// (here the whole window about the anchor) or refuse, never answer the
/// anchor narrow as if it were decided.
#[test]
fn a_box_reaching_the_centre_encloses_the_angle_or_refuses() {
    use geom_core::spline::SpanLocate;
    let ex = Interval::from_f64;
    let center = Point3::new(1.0, 2.0, 3.0);
    let r = 1e-3;
    let carrier = Curve3::circle(
        center.map(ex),
        Vec3::unit_z().map(ex),
        geom_core::Size::fixture(ex(r)),
        Vec3::unit_x().map(ex),
    );
    let on = Point3::new(
        center.x + r * 0.3_f64.cos(),
        center.y + r * 0.3_f64.sin(),
        center.z,
    );
    let hull = |a: f64, b: f64| ex(a).enclosure_hull(ex(b));
    let p = Point3::new(hull(center.x, on.x), hull(center.y, on.y), ex(center.z));
    let got = carrier.param_near(p, ex(2.0)).unwrap();
    assert!(
        got.lo().is_nan() || (got.lo() <= 0.3 && 0.3 <= got.hi()),
        "the read [{}, {}] neither encloses 0.3 nor refuses",
        got.lo(),
        got.hi()
    );
}
