//! **Review rows for PR 9951, never to merge as they stand**: what the
//! found meeting's two readings (`pose`'s module docs, "A found meeting
//! that is all of them") answer where a second end stands beside the
//! found one, on an ellipse, and at their constants.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::{Circle, Curve3, Ellipse, Frame, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Interval, ParamSymbol, Point3, Real, Sign, Size, Sym, SymBudget, SymRules, UnitVec3, Vec3,
};

use super::{Span, meet};

type Boxed = Sym<Interval>;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn v<T: Real>([x, y, z]: [f64; 3]) -> Vec3<T> {
    Vec3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z))
}

fn frame<T: Real>() -> Frame<T> {
    let o = Point3::new(T::zero(), T::zero(), T::zero());
    Frame::new(o, v([0.0, 0.0, 1.0]), v([1.0, 0.0, 0.0]))
}

fn ellipse<T: Real>(a: f64, b: f64) -> Curve3<T> {
    let size = |x| Size::fixture(T::from_f64(x));
    Curve3::Ellipse(Ellipse::new(frame(), size(a), size(b)))
}

fn circle<T: Real>(r: f64) -> Curve3<T> {
    Curve3::Circle(Circle::new(frame(), Size::fixture(T::from_f64(r))))
}

/// The meetings of `conic` run from its end `(at, 0)` nearly a turn, short
/// of it by `gap`, with the line through that end in the tangent there,
/// `tilt` out of the plane. `None` where it refuses.
fn beside<T: StoresFoot>(conic: &Curve3<T>, at: f64, gap: T, tilt: f64) -> Option<usize> {
    let k = T::from_f64;
    let from = Point3::new(k(at), T::zero(), T::zero());
    let l = Curve3::line(from, UnitVec3::squared(v([0.0, tilt.cos(), tilt.sin()])));
    let arc = Span::new(conic, (T::zero(), k(TAU) - gap));
    meet(&arc, &Span::new(&l, (k(-0.08), k(0.08))), band())
        .ok()
        .map(|m| m.points.len())
}

/// `f` with the gap over `[lo, hi]`.
fn over_a_box<R>((lo, hi): (f64, f64), f: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let p = Interval::from_bounds(lo, hi);
        f(Sym::param_over(ParamSymbol::new(1), p, lo, hi))
    })
    .0
}

/// **RED at the reviewed head, green on its base.** An ellipse's arc comes
/// round to within a boxed gap of its start, the line crossing at the
/// start at a degree and a half: at the gap's narrow end the arc's two
/// ends are one meeting, at its wide end two. The second end's ring is
/// undecided over the box, so it is dropped, and the crossing's reading
/// then answers one, where the polish refused on its basin.
#[test]
fn an_ellipse_come_round_to_a_boxed_gap_is_not_one_meeting() {
    let (a, b, tilt) = (27.78576550413983, 0.2882194814065944, 0.0256);
    let mid = TAU - 6.283185231764024;
    let (lo, hi) = (mid - 5.29e-8, mid + 5.29e-8);
    let member = |gap: f64| beside::<f64>(&ellipse(a, b), a, gap, tilt);
    assert_eq!((member(lo), member(hi)), (Some(1), Some(2)), "the members");
    let boxed = over_a_box((lo, hi), |gap| beside(&ellipse(a, b), a, gap, tilt));
    assert_eq!(boxed, None, "a box whose members part is refused");
}

/// **RED at the reviewed head and on its base**: the same on a circle, in
/// the tangent and across, where the undecided ring is dropped with or
/// without the found meeting's readings
/// (`work/cpair/two-circles-boxed-from-a-tangent-to-a-crossing-read-one-meeting-with-the-ring-undecided.md`,
/// which says a line and a circle refuse).
#[test]
fn a_circle_come_round_to_a_boxed_gap_is_not_one_meeting() {
    for (tilt, lo, hi) in [(0.0, 1e-8, 1e-7), (0.02, 1e-8, 9e-8)] {
        let member = |gap: f64| beside::<f64>(&circle(0.5), 0.5, gap, tilt);
        assert_eq!((member(lo), member(hi)), (Some(1), Some(2)), "{tilt}");
        let boxed = over_a_box((lo, hi), |gap| beside(&circle(0.5), 0.5, gap, tilt));
        assert_eq!(boxed, None, "tilt {tilt}: the members part");
    }
}

/// Whether `row` answered `sign` for the line through the conic's vertex
/// `(at, 0)`, `turn` in the plane off the tangent and `tilt` out of it.
fn answered(conic: &Curve3<f64>, at: f64, [turn, tilt]: [f64; 2], row: &str, sign: Sign) -> bool {
    let (st, ct) = turn.sin_cos();
    let (sl, cl) = tilt.sin_cos();
    let dir = UnitVec3::squared(v([-st * cl, ct * cl, sl]));
    let l = Curve3::line(Point3::new(at, 0.0, 0.0), dir);
    let bracket = Bracket::open();
    let _ = meet(
        &Span::new(conic, (0.0, 1.5)),
        &Span::new(&l, (0.0, 1.0)),
        band(),
    );
    let log = bracket.finish();
    log.verdicts
        .iter()
        .any(|v| v.predicate == row && v.sign == sign)
}

/// **The crossing reads an ellipse by its tightest bend**, `b²/a`, at
/// either side of `ν²·ρ/2 = e + 2e/ν`. Red where `ρ` is read by the
/// greatest speed or as a semi-axis, or either side is loosened by two.
#[test]
fn a_crossing_is_steep_enough_by_the_ellipses_tightest_bend() {
    let (a, b) = (2.0_f64, 0.1_f64);
    let rho = b * b / a;
    // ν³ = 4e/ρ, but for the term `e` beside `2e/ν`.
    let edge = (4e-8 / rho).cbrt();
    let one = |nu: f64| {
        let at = [0.0, nu.asin()];
        answered(
            &ellipse(a, b),
            a,
            at,
            "curve_pair_pose_found_one",
            Sign::Positive,
        )
    };
    assert!(one(1.1 * edge), "steeper");
    assert!(!one(0.9 * edge), "shallower");
}

/// **The run in the plane counts `π` and the conic's speed**: through a
/// vertex at a turn `δ` off the tangent the run is `π·|C′|max·sin δ`, held
/// within the zero. Red where either factor is dropped or loosened.
#[test]
fn a_found_run_counts_its_arc_in_metres() {
    let zero = |conic: &Curve3<f64>, r: f64, run: f64| {
        let turn = run / (core::f64::consts::PI * r);
        answered(
            conic,
            r,
            [turn, 0.0],
            "curve_pair_pose_found_run",
            Sign::Zero,
        )
    };
    for r in [0.01, 0.5, 20.0] {
        assert!(zero(&circle(r), r, 0.7e-9), "{r}: inside the zero");
        assert!(!zero(&circle(r), r, 1.4e-9), "{r}: past it");
    }
}
