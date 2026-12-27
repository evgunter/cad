//! **The touch of a tangent carrier over a box is one question that either
//! of two bounds of the pair's separation may answer** (C7,
//! `edge_nurbs::TouchMargin::decide`): the enclosure of the separation, or
//! the sum of the carrier's two distances in closed form. One fixture: a
//! rod of radius `r + a`, or a ball of it, and a torus about its axis, whose
//! hole's rim has radius `r + b`, along the circle of radius `r` between
//! them. The circle stands `|a|` and `|b|` off the two, and they part by
//! `b − a`; a drawn one leans too, and stands off the axis.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::CertifyRead::TangentGapHullSup;
use geom_brep::TouchMargin;
use geom_core::k_stats::decide;
use geom_core::{
    Decide, Interval, Margin, ParamSymbol, Point3, Sign, Sym, SymBudget, SymRules, Tol, Vec3,
};

/// How far off the fixture (module docs) stands from a rim that touches.
#[derive(Clone, Copy, Debug, Default)]
struct Off {
    /// A ball in the rod's place.
    ball: bool,
    /// The rod's radius, or the ball's, over the circle's.
    a: f64,
    /// The hole's over the circle's.
    b: f64,
    /// The angle the circle leans by.
    lean: f64,
    /// Where its centre stands.
    centre: [f64; 3],
}

/// The rim whose rod is off by `a` and whose hole by `b`.
fn off(a: f64, b: f64) -> Off {
    Off {
        a,
        b,
        ..Off::default()
    }
}

impl Off {
    /// The circle at `r`, and the two surfaces.
    fn rim<T: Decide>(self, r: T) -> (Curve3<T>, Surface<T>, Surface<T>) {
        let k = T::from_f64;
        let v = |x, y, z| Vec3::new(k(x), k(y), k(z));
        let frame = geom::Frame::new(Point3::origin(), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0));
        let radius = geom::Radius::fixture(r + k(self.a), Tol::witness());
        let first = if self.ball {
            Surface::Sphere { frame, radius }
        } else {
            Surface::Cylinder { frame, radius }
        };
        let torus = Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(r + k(MINOR) + k(self.b), k(MINOR), Tol::witness()),
        };
        let (sin, cos) = self.lean.sin_cos();
        let circle = Curve3::circle(
            Point3::from_array(self.centre.map(k)),
            v(sin, 0.0, cos),
            geom_core::Size::fixture(r),
            v(cos, 0.0, -sin),
        );
        (circle, first, torus)
    }

    /// The most the two part by along the circle at `r`, over the touch's
    /// span: the distances by their definitions, at 33 points of it.
    fn parts_by(self, r: f64) -> f64 {
        let (circle, ..) = self.rim::<f64>(r);
        (0..=32)
            .map(|i| {
                let p = circle.eval(SPAN * f64::from(i) / 32.0);
                let rho = p.x.hypot(p.y);
                let from_axis = if self.ball { rho.hypot(p.z) } else { rho };
                let first = from_axis - (r + self.a);
                let second = (rho - (r + MINOR + self.b)).hypot(p.z) - MINOR;
                (first + second).abs()
            })
            .fold(0.0, f64::max)
    }

    /// The closed bound of the two distances' sum at `r = 1`
    /// (`circle_distance::upper`), but for what is of second order.
    fn sums_to(self) -> f64 {
        let [x, y, _] = self.centre;
        let across = x.hypot(y);
        let turned = across + core::f64::consts::SQRT_2 * self.lean.sin().abs();
        // A ball is read about the circle's own axis, so nothing turns.
        let first = if self.ball { across } else { turned };
        self.a.abs() + self.b.abs() + first + turned
    }
}

/// The tube's radius.
const MINOR: f64 = 0.5;

/// The touch's span, in radians.
const SPAN: f64 = 0.05;

/// What the touch reads on the fixture.
#[derive(Debug, PartialEq)]
struct Read {
    /// Its sign, `None` where it is left open.
    sign: Option<Sign>,
    /// The verdicts it leaves on the record.
    verdicts: Vec<Sign>,
    /// How many readings it leaves there undecided.
    open: usize,
    /// What the separation's enclosure decides with nothing beside it.
    alone: Option<Sign>,
}

fn touch<T: Decide + geom_core::CertifiedBounds>(r: T, off: Off) -> Read {
    let (circle, first, torus) = off.rim(r);
    let touch = geom_brep::NurbsLane::<T>::certified()
        .tangent_touch(
            &circle,
            (T::from_f64(0.0), T::from_f64(SPAN)),
            [(&first, true), (&torus, true)],
            band(),
        )
        .unwrap_or_else(|e| panic!("the touch reads: {e:?}"));
    let alone = match touch {
        TouchMargin::Enclosure(i) => decide(TangentGapHullSup, Margin::of(i), band()),
        TouchMargin::Scalar { enclosure, .. } => decide(TangentGapHullSup, enclosure, band()),
    };
    let frame = geom_core::k_stats::Bracket::open();
    let read = touch.decide(TangentGapHullSup, band());
    let recorded = frame.finish();
    Read {
        sign: read.ok().map(|d| d.sign),
        verdicts: recorded.verdicts.iter().map(|v| v.sign).collect(),
        open: recorded.escalations.len(),
        alone: alone.ok(),
    }
}

/// [`touch`] over `r = 1 ± half` at `Sym<Interval>`.
fn over_a_box(half: f64, off: Off) -> Read {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (read, _) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let (lo, hi) = (1.0 - half, 1.0 + half);
        let r = Sym::param_over(
            ParamSymbol::new(0xf1),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        touch::<Sym<Interval>>(r, off)
    });
    read
}

/// **The rim of a boxed radius touches**: the enclosure is as wide as the
/// box, and its identity reads the circle's radius as the root `|r|`, so it
/// is left open, and the two distances, each zero at every member, answer.
/// The record holds that answer and nothing of what was left open, as at a
/// point. Red where the first bound left open refuses.
#[test]
fn a_rim_of_a_boxed_radius_touches_by_its_two_distances() {
    let one_zero = |alone| Read {
        sign: Some(Sign::Zero),
        verdicts: vec![Sign::Zero],
        open: 0,
        alone,
    };
    let point = touch::<f64>(1.0, Off::default());
    assert_eq!(point, one_zero(Some(Sign::Zero)), "at a point");
    for bands in [1e2, 1e3] {
        let half = bands * band().zero();
        let boxed = over_a_box(half, Off::default());
        assert_eq!(boxed, one_zero(None), "over ±{half:e}");
    }
}

/// **The two distances are summed**: a circle `0.6ε` off each of two
/// surfaces that part by `1.2ε` shows no touch, and one `0.45ε` off each,
/// which part by `0.9ε`, does. Red where each is read against `ε` alone.
#[test]
fn two_distances_within_eps_whose_sum_is_past_it_show_no_touch() {
    let eps = band().zero();
    for half in [0.0, 1e3 * eps] {
        for (each, want) in [(0.6 * eps, None), (0.45 * eps, Some(Sign::Zero))] {
            let Read { sign, open, .. } = over_a_box(half, off(-each, each));
            assert_eq!(sign, want, "{each:e} each way, over ±{half:e}");
            assert_eq!(open > 0, want.is_none(), "{each:e}, over ±{half:e}");
        }
    }
}

/// **A box never answers a touch that its members do not have**, over rims
/// drawn off a rod or a ball and the torus by `0` to `5Kε`, leaning and off
/// the axis by `0` to `2ε`. A decided touch parts by no more than `ε` at each
/// member; two distances whose closed bounds sum within `ε` do decide one;
/// and where the box is decided, each member at `f64` reads the same sign, or
/// is itself left open at the band's edge. What the enclosure decides alone
/// is the answer, over a box and at a point.
///
/// `ROUNDING` is the slack, that of lengths near 1 at `f64`. Red where the
/// sum is short by half a hundredth, at the default `ε`.
#[test]
fn a_drawn_rim_reads_no_touch_that_its_members_do_not_have() {
    const ROUNDING: f64 = 1e-14;
    let (eps, kay) = (band().zero(), band().escalate());
    let mut rng = test_utils::fuzz::start("a_touch_is_shown::rims");
    for case in 0..test_utils::fuzz::scaled(24) {
        let mut draw = |reaches: [f64; 4]| {
            let reach = reaches[rng.below(4)];
            rng.range(-1.0, 1.0) * reach
        };
        let radii = [0.0, eps, 2.0 * eps, 5.0 * kay];
        let placed = [0.0, 0.0, 0.3 * eps, 2.0 * eps];
        let mut off = Off {
            ball: case % 2 == 1,
            a: draw(radii),
            b: draw(radii),
            lean: draw(placed),
            centre: [draw(placed), draw(placed), draw(placed)],
        };
        // A third of them upright and at the band's edge, a thousandth of it
        // either way.
        if case % 3 == 0 {
            let gap = eps * [1.0 - 1e-3, 1.0 + 1e-3][rng.below(2)];
            let share = rng.range(0.0, 1.0);
            off = Off {
                ball: off.ball,
                a: -share * gap,
                b: (1.0 - share) * gap,
                ..Off::default()
            };
        }
        let half = [0.0, eps, 1e2 * eps, 1e3 * eps][rng.below(4)];
        let at = format!("{off:?} over ±{half:e} ({})", test_utils::fuzz::replay());
        let read = over_a_box(half, off);
        let boxed = read.sign;
        assert!(read.verdicts.len() <= 1, "{at}: {read:?}");
        assert!(
            read.alone.is_none() || read.alone == boxed,
            "{at}: {read:?}"
        );
        if boxed != Some(Sign::Zero) {
            // Over a box a bound is wide by a part of itself of the box's size,
            // and a ball's that is off by anything by twice its square besides
            // (`geom_core::radius_gap`'s product of the difference and the sum).
            let square = if off.ball { 3.0 * half * half } else { 0.0 };
            let least = eps * (1.0 - 2.0 * half) - square - ROUNDING;
            assert!(off.sums_to() >= least, "{at}: {boxed:?}");
        }
        for r in [1.0 - half, 1.0, 1.0 + half] {
            let gap = off.parts_by(r);
            if boxed == Some(Sign::Zero) {
                assert!(gap <= eps + ROUNDING, "{at}, at {r}: parts by {gap:e}");
            }
            let read = touch::<f64>(r, off);
            assert_eq!(read.alone, read.sign, "{at}, at {r}");
            let point = read.sign;
            assert!(
                boxed.is_none()
                    || point == boxed
                    || point.is_none() && (gap - eps).abs() < ROUNDING,
                "{at}: the box reads {boxed:?}, the member {r} {point:?}, parting by {gap:e}"
            );
        }
    }
}
