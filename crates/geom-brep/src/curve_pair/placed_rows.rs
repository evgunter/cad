//! **A meeting read as a pair is held to where its closest pair is proved**
//! (`pose`'s module docs, "Where the closest pair is"): a meeting at no
//! proved angle and a touch of the other's plane are answered where the
//! bound puts every reading of them in the zero band. Elsewhere the pair
//! escalates or refuses, on `EdgePairPose::TouchSpread` where the bound is
//! past the band and on `PolishRead::Placed` where there is none, and the
//! meeting is one the refusal says is there and gives no place of
//! (`MeetRefusal::unplaced`).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Ellipse, Frame, NurbsCurve3};
use geom_core::lift::Stated;
use geom_core::spline::KnotVector;
use geom_core::{Interval, Point3, Real, Size, Vec3};

use super::polish::{Along, Turns};
use super::touch_spread_rows::{Expect, admitted, held};
use super::walk::placed;
use super::{Hit, MeetFault, Meeting, MeetingKind, PolishRead, Span, meet};
use crate::roots::Unsettled;

/// The cubic `y = s·x + k·x²/2 + c·x³`, `z = l·x²/2` over `x ∈ [from, to]`,
/// one Bézier segment, its control points by blossoming.
fn cubic(from: f64, to: f64, [s, k, c, l]: [f64; 4]) -> Curve3<f64> {
    let at = |a: f64, b: f64, d: f64| {
        let (one, two) = ((a + b + d) / 3.0, (a * b + b * d + a * d) / 3.0);
        Point3::new(one, s * one + 0.5 * k * two + c * a * b * d, 0.5 * l * two)
    };
    spline(
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        3,
        vec![
            at(from, from, from),
            at(from, from, to),
            at(from, to, to),
            at(to, to, to),
        ],
    )
}

fn spline(knots: Vec<f64>, degree: usize, points: Vec<Point3<f64>>) -> Curve3<f64> {
    let weights = vec![1.0; points.len()];
    let knots = KnotVector::clamped(knots, degree).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(knots, points, weights).unwrap(),
    ))
}

/// The whole of each curve against the other, in both operand orders: what
/// each reads, and the meetings it found. A refusal gives none a place, and
/// says that the two meet.
fn both(x: &Curve3<f64>, y: &Curve3<f64>, eps: f64, expect: Expect) -> [Vec<Meeting<f64>>; 2] {
    let (x, y) = (Span::new(x, (0.0, 1.0)), Span::new(y, (0.0, 1.0)));
    [(&x, &y), (&y, &x)].map(|(a, b)| {
        let got = meet(a, b, admitted(eps));
        if let Err(refusal) = &got {
            assert!(
                refusal.unplaced && refusal.found.is_empty(),
                "ε {eps:e}: a meeting at no place: {refusal:?}"
            );
        }
        let found = got
            .as_ref()
            .map_or_else(|_| Vec::new(), |m| m.points.clone());
        let got = got.map_err(|e| e.fault);
        assert!(held(&got, expect), "ε {eps:e}: {expect:?}, read {got:?}");
        found
    })
}

/// **The walk's shallow crossing keeps its answer where the bound places
/// it.** `y = 0.01x + x³` against the straight spline `y = 0` crosses at
/// the origin, and at ε = 1e-6 the angle is under what proves a crossing.
/// The walk's witness is the middle of the cubic's span. At the crossing,
/// and at `0.3ε` from it, the closest pair is proved within the zero band
/// and the meeting is answered, undecided in kind.
#[test]
fn an_undecided_meeting_beside_its_closest_pair_is_answered() {
    let eps = 1e-6;
    let y = cubic(-0.83, 0.9, [0.0; 4]);
    for off in [0.0, 0.3] {
        let x = cubic(-1.0 + 2.0 * off * eps, 1.0, [0.01, 0.0, 1.0, 0.0]);
        for found in both(&x, &y, eps, Expect::One) {
            assert!(
                matches!(found[0].kind, MeetingKind::Undecided)
                    && (found[0].point - Point3::origin()).norm() < eps,
                "{off} off: {found:?}"
            );
        }
    }
}

/// **It escalates where two readings could lie apart in the band's gap.**
/// The witness `ε` along the cubic from the crossing is still within the
/// zero band of the line, and the bound puts two readings `2.8ε` apart.
///
/// Red where the walk's meetings are not held: one meeting is answered, `ε`
/// from the crossing. A coverage witness: polishing the witness onto the
/// crossing would answer it, and re-pins the row.
#[test]
fn an_undecided_meeting_off_its_closest_pair_escalates() {
    let eps = 1e-6;
    let x = cubic(-1.0 + 2.0 * eps, 1.0, [0.01, 0.0, 1.0, 0.0]);
    both(&x, &cubic(-0.83, 0.9, [0.0; 4]), eps, Expect::Spread);
}

/// Two splines that touch at the origin across planes: `y = x²/2r` and
/// `z = x²/2r`, over runs whose middles differ. They part as `x²/√2r`.
pub(super) fn touching(r: f64) -> [Curve3<f64>; 2] {
    [
        cubic(-r, r, [0.0, 1.0 / r, 0.0, 0.0]),
        cubic(-0.83 * r, 0.9 * r, [0.0, 0.0, 0.0, 1.0 / r]),
    ]
}

/// **A touch of two splines across planes refuses, since its readings do
/// lie apart.** At radius `100ε` the two lie within the zero band of each
/// other for `12ε` either side of the touch, the two operand orders find it
/// `3.5ε` apart, each at its own first span's middle, and no closest pair is
/// proved near either.
///
/// Red where the walk's meetings are not held: each order answers one
/// meeting.
#[test]
fn a_spline_touch_across_planes_refuses_on_its_spread() {
    for eps in [1e-6, test_utils::least_eps()] {
        let [x, y] = touching(100.0 * eps);
        both(&x, &y, eps, Expect::Unplaced);
    }
}

/// **The walk's budget gives a touch no place either.** `y = 10x³` runs
/// along the axis at the origin, within the band of it for 2 cm at
/// ε = 1e-6, and its span's bend cuts that stretch into more pieces than
/// the budget. A witness is found on it first. The refusal is the budget's,
/// and it says that the two meet.
///
/// Red where only a finished walk is held: `found` holds the witness.
#[test]
fn a_touch_the_walks_budget_ends_at_has_no_place() {
    let eps = 1e-6;
    let x = cubic(-1.0, 1.0, [0.0, 0.0, 10.0, 0.0]);
    let y = cubic(-0.83, 0.9, [0.0; 4]);
    let (x, y) = (Span::new(&x, (0.0, 1.0)), Span::new(&y, (0.0, 1.0)));
    for (a, b) in [(&x, &y), (&y, &x)] {
        let refusal = meet(a, b, admitted(eps)).unwrap_err();
        assert!(
            matches!(refusal.fault, MeetFault::Unsettled(Unsettled::Exhausted))
                && refusal.unplaced
                && refusal.found.is_empty(),
            "{refusal:?}"
        );
    }
}

/// **A crossing away from a cusp is proved, by the speed at it.** The cubic
/// stops at its middle, so its net proves no least speed, and the whole
/// carrier bounds no curvature. The speed at `t = 0.2` bounds it there
/// (`PairWalkRead::SpeedNear`), and a straight spline that crosses at a wide
/// angle is a crossing.
///
/// Red without that reading: no angle is proved, and the pair refuses on the
/// spread.
#[test]
fn a_crossing_away_from_a_cusp_is_proved_by_the_speed_at_it() {
    let floor = crossed_at_a_fifth(0.0, 1e-9);
    assert!(floor <= 0.0, "the net proves no least speed: {floor}");
}

/// **And away from a place where it all but stops**, though the net proves a
/// least speed there: one so small that the curvature it bounds is no bound
/// to use. The smaller of the two bounds is read.
///
/// Red where the speed at the parameter is read only with no least speed
/// proved: both refuse on the spread.
#[test]
fn a_crossing_away_from_a_slow_place_is_proved_by_the_speed_at_it() {
    for (eta, eps) in [(3e-3, 1e-6), (3e-4, 1e-9)] {
        let floor = crossed_at_a_fifth(eta, eps);
        assert!(
            floor > 0.0,
            "η {eta:e}: the net proves a least speed: {floor}"
        );
    }
}

/// The cubic on `(0, 0)`, `(1, 1)`, `(η, 1)`, `(1, 0)`, which stops at its
/// middle where `η` is zero, crossed at a wide angle at `t = 1/5` by a
/// straight spline: a crossing there in both orders. The cubic's least speed
/// as its net proves it.
fn crossed_at_a_fifth(eta: f64, eps: f64) -> f64 {
    let net = [(0.0, 0.0), (1.0, 1.0), (eta, 1.0), (1.0, 0.0)];
    let net = net.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
    let slow = spline(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3, net);
    let at = slow.eval(0.2);
    let run = Vec3::new(1.0, -0.4, 0.0);
    let straight = spline(
        vec![0.0, 0.0, 1.0, 1.0],
        1,
        vec![at - run * 0.8, at + run * 0.1],
    );
    for found in both(&slow, &straight, eps, Expect::One) {
        assert!(
            matches!(found[0].kind, MeetingKind::Crossing) && (found[0].point - at).norm() < eps,
            "η {eta:e}: {found:?}"
        );
    }
    geom::carrier_speed::speed_range(&slow).0.get()
}

/// **A crossing at a spline's crease refuses where the crease bends by more than
/// the angle bears, though it is one point**: the tangent's jump leaves the bound no
/// divisor, so no closest pair is proved
/// (`work/onecopy/a-crossing-at-a-splines-crease-refuses-on-its-spread.md`).
/// The crease of a quadratic at `(0, −0.3)`, and a straight spline through it
/// at a wide angle to both sides. A coverage witness of that row: answering
/// it is right.
#[test]
fn a_crossing_at_a_crease_refuses_on_its_spread() {
    let points = [
        (-1.0, 0.3),
        (-0.5, 0.0),
        (0.0, -0.3),
        (0.5, 0.4),
        (1.0, 1.0),
    ];
    let creased = spline(
        vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
        2,
        points.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
    );
    let straight = spline(
        vec![0.0, 0.0, 1.0, 1.0],
        1,
        vec![Point3::new(0.5, -1.3, 0.0), Point3::new(-1.0, 1.7, 0.0)],
    );
    both(&creased, &straight, 1e-9, Expect::Unplaced);
}

/// **A touch of the other's plane is held.** A circle of radius `1e-4`
/// stands on the plane of the ellipse `(1, 0.01)`, its foot at the ellipse's
/// major vertex and its tangent there `s` from the ellipse's. It touches the
/// plane and crosses the curve at the angle `s`, so its closest pair moves
/// `1/s` of what the inputs do. Every input widened by `w`, at the least ε,
/// `s = 5·10⁻³`:
/// - at `w = 10⁻¹⁷`, one meeting;
/// - at `w = 3·10⁻¹⁶` it escalates on the spread;
/// - `s = 8·10⁻³` at that `w` is one meeting.
///
/// Red where the plane's touch is not held: every one of them is one
/// meeting.
#[test]
fn a_touch_of_the_others_plane_is_held_to_its_spread() {
    let eps = test_utils::least_eps();
    let r = 1e-4;
    for (s, w, expect) in [
        (5e-3, 1e-17, Expect::One),
        (5e-3, 3e-16, Expect::Spread),
        (8e-3, 3e-16, Expect::One),
    ] {
        let s: f64 = s;
        let stands = Curve3::circle(
            Point3::new(1.0, 0.0, r - 0.3 * eps),
            Vec3::new(s.cos(), -s.sin(), 0.0),
            Size::fixture(r),
            -Vec3::unit_z(),
        );
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let thin = Curve3::Ellipse(Ellipse::new(frame, Size::fixture(1.0), Size::fixture(0.01)));
        let widen = |x: f64| Interval::from_bounds(x - w, x + w);
        let (x, y) = (
            stands.fixture_at(Stated(widen)),
            thin.fixture_at(Stated(widen)),
        );
        let t = (Interval::from_f64(-1.0), Interval::from_f64(1.1));
        let (x, y) = (Span::new(&x, t), Span::new(&y, t));
        let pose = super::pose(&x, &y, admitted(eps));
        assert!(
            matches!(pose, Ok(super::Pose::Tangent(_))),
            "s {s:e}, w {w:e}: the pose is the plane's touch: {pose:?}"
        );
        for (a, b) in [(&x, &y), (&y, &x)] {
            let got = meet(a, b, admitted(eps)).map_err(|e| e.fault);
            assert!(
                held(&got, expect),
                "s {s:e}, w {w:e}: {expect:?}, read {got:?}"
            );
        }
    }
}

/// **The bound holds the closest pair, and is of the size of the
/// move.** A circle of curvature `k` and a line `h` above its plane, whose
/// closest pair is at the origin and `h` apart, at the angle `φ`. From a pair
/// `(α, β)` along them, inside the span the bound reads, the bound is at
/// least `√(α² + β²)`, how far the closest pair lies along the two; between
/// two lines there is one, and near square and off along one alone, it is at
/// most twice that.
#[test]
fn the_bound_beside_a_pair_holds_its_closest_pair() {
    let span = 1e-3;
    for phi in [1.5, 0.4, 0.05, 0.01] {
        for k in [0.0, 0.1, 1.0, 5.0, 50.0] {
            for h in [0.0, 1e-6, 1e-4] {
                for (alpha, beta) in [
                    (3e-4, 0.0),
                    (0.0, -3e-4),
                    (3e-4, 3e-4),
                    (-9e-4, 9e-4),
                    (9e-4, 7e-4),
                ] {
                    let turned: f64 = k * alpha;
                    let along = if k == 0.0 {
                        (alpha, 0.0)
                    } else {
                        (turned.sin() / k, (1.0 - turned.cos()) / k)
                    };
                    let p = Point3::new(along.0, along.1, 0.0);
                    let u = Vec3::new(turned.cos(), turned.sin(), 0.0);
                    let v = Vec3::new(f64::cos(phi), -f64::sin(phi), 0.0);
                    let q = Point3::new(0.0, 0.0, h) + v * beta;
                    let pair = Along::two_sided((p, u), (q, v));
                    let what = format!("φ {phi}, k {k}, h {h:e}, ({alpha:e}, {beta:e})");
                    let Some(bound) = pair.beside((q - p).norm(), Turns::smooth(k), span).unwrap()
                    else {
                        assert!(k > 5.0 || phi < 0.1 && k > 0.0, "{what}: no bound");
                        continue;
                    };
                    let off = alpha.hypot(beta);
                    assert!(bound >= off * (1.0 - 1e-9), "{what}: {bound:e} < {off:e}");
                    if k == 0.0 && beta == 0.0 && phi > 1.0 {
                        assert!(bound <= 2.0 * off, "{what}: {bound:e} past twice {off:e}");
                    }
                }
            }
        }
    }
}

/// **Each term of the divisor is needed**: a pair with no slack, which
/// without the term reads itself the closest pair of its box, where another
/// as near or nearer stands in the box.
/// - **The gap's.** Two curves pass `0.9` apart along `z` at `2·10⁻²` to each
///   other, each bending toward the other by half of `K = 5.5·10⁻⁴`. Twenty
///   along both, they are nearer.
/// - **The turn's.** A circle and its chord cross at both ends of the chord,
///   which is shorter than the box.
#[test]
fn a_closest_pair_elsewhere_in_the_box_leaves_no_bound() {
    let (gap, k, span): (f64, f64, f64) = (0.9, 5.5e-4, 20.0);
    let (u, v) = (Vec3::new(1.0, 0.02, 0.0), Vec3::unit_x());
    let up = Vec3::unit_z();
    let far = (up * (gap - k * span.powi(2) / 2.0) + (v - u) * span).norm();
    assert!(far < gap, "nearer at the box's corner: {far}");
    let pair = Along::two_sided((Point3::origin(), u), (Point3::origin() + up * gap, v));
    assert_eq!(
        pair.beside(gap, Turns::smooth(k), span).unwrap(),
        None,
        "the gap's term"
    );

    // The unit circle at (1, 0), and the chord from there a radian on.
    let chord = Vec3::new(f64::cos(1.0) - 1.0, f64::sin(1.0), 0.0);
    let at = Point3::new(1.0, 0.0, 0.0);
    let pair = Along::two_sided((at, Vec3::unit_y()), (at, chord));
    assert_eq!(
        pair.beside(0.0, Turns::smooth(1.0), 1.1).unwrap(),
        None,
        "the turn's term"
    );
}

/// **At an exact touch the bound is decided not to be there**, and nothing
/// divides by the angle of zero.
///
/// Red where the divisor is read over the angle: `0/0` escalates.
#[test]
fn an_exact_touch_has_no_bound_and_no_escalation() {
    let at = Point3::origin();
    for k in [0.0, 1.0] {
        let pair = Along::two_sided((at, Vec3::unit_x()), (at, Vec3::unit_x()));
        assert_eq!(
            pair.beside(0.0, Turns::smooth(k), 1e-3).unwrap(),
            None,
            "curvature {k}"
        );
    }
}

/// **A least speed left undecided escalates.** The cubic of
/// [`crossed_at_a_fifth`] at `η = 10⁻⁴` at its slowest, passed at half a
/// zero by a straight spline, with its control points widened by `10⁻⁷`.
/// Its speed there does not hold over the band, and its net's least speed
/// straddles zero, so it bounds no curvature and a narrower box could prove
/// that it does. With nothing widened, the bound is decided not to be there.
///
/// Red where a curvature with no top is read as no bound: the widened pair
/// refuses on the meter too.
#[test]
fn a_least_speed_left_undecided_escalates() {
    let eps = 1e-6;
    let net = [(0.0, 0.0), (1.0, 1.0), (1e-4, 1.0), (1.0, 0.0)];
    let slow = spline(
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        3,
        net.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
    );
    let at = slow.eval(0.5) + Vec3::unit_z() * (0.5 * eps);
    let run = Vec3::new(0.3, 1.0, 0.0);
    let straight = spline(vec![0.0, 0.0, 1.0, 1.0], 1, vec![at - run, at + run]);
    let straight = straight.fixture_at(Stated(Interval::from_f64));
    let whole = (Interval::from_f64(0.0), Interval::from_f64(1.0));
    let half = Interval::from_f64(0.5);
    let margin = geom_core::MarginDiag::value(0.0);
    let on = Hit::On {
        t: half,
        margin,
        members: crate::curve_pair::Members::Enclosed,
    };
    let meeting = Meeting {
        point: straight.eval(half),
        on_a: on,
        on_b: on,
        kind: MeetingKind::Undecided,
    };
    let read = |w: f64| {
        let slow = slow.fixture_at(Stated(|x: f64| Interval::from_bounds(x - w, x + w)));
        let spans = (&Span::new(&slow, whole), &Span::new(&straight, whole));
        placed(spans, &meeting, admitted(eps)).unwrap_err()
    };
    let widened = read(1e-7);
    assert!(
        matches!(widened, MeetFault::Escalated(gap)
            if gap.predicate == PolishRead::Placed.erased()),
        "{widened:?}"
    );
    let decided = read(0.0);
    assert!(
        matches!(decided, MeetFault::Unsettled(Unsettled::Meter { row })
            if row == PolishRead::Placed.erased()),
        "{decided:?}"
    );
}

/// **The jump and the ends' distance are in every bound that they move**
/// ([`Turns`]), read off two lines at the sine `g`: by hand, with the slack `σ` and
/// no curvature, a pair within `e` lies within `(σ + e + δ)/(g − 2J)`, the floor is
/// down by `J` times that and `δ`, and the closest pair lies within
/// `(√2·g·(σ + δ) + 2·G·J)/(g² − √2·J·g)`. Red where either is left out of any.
#[test]
fn a_jump_and_the_ends_distance_widen_every_bound() {
    let (g, up, e): (f64, f64, f64) = (0.6, 1e-6, 1e-8);
    let (j, apart) = (0.05, 3e-9);
    let turns = Turns {
        jump: j,
        apart,
        ..Turns::smooth(0.0)
    };
    let slack = 4e-9;
    let v = Vec3::new((1.0 - g * g).sqrt(), g, 0.0);
    let q = Point3::new(slack, 0.0, up);
    let pair = Along::two_sided((Point3::origin(), Vec3::unit_x()), (q, v));
    let near = |x: f64, want: f64| (x - want).abs() < 1e-9 * want.abs();
    let row = (super::EdgePairPose::Basin, None);
    let window = super::polish::bound(row, pair, turns, (e, 1e-3)).unwrap();
    let reach = (slack + e + apart) / (g - 2.0 * j);
    assert!(near(window.reach, reach), "{window:?}, {reach:e}");
    let bend = j * reach + apart;
    assert!(near(window.bend, bend), "{window:?}, {bend:e}");
    assert!(near(window.floor, up - bend), "{window:?}");
    let gap = up.hypot(slack);
    let root = 2.0_f64.sqrt();
    let off = (root * g * (slack + apart) + 2.0 * gap * j) / (g * g - root * j * g);
    let read = pair.beside(gap, turns, 1e-3).unwrap().unwrap();
    assert!(near(read, off), "{read:e}, {off:e}");
}
