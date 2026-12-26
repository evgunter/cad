//! **The touch of a tangent carrier over a box is one question that either
//! of two bounds of the pair's separation may answer** (C7,
//! `edge_nurbs::TouchMargin::decide`): the enclosure of the separation, or
//! the sum of the carrier's two distances in closed form. One fixture: a
//! rod of radius `r + a` and a torus about its axis, whose hole's rim has
//! radius `r + b`, along the circle of radius `r` between them. The circle
//! stands `|a|` and `|b|` off the two, and they part by `b − a`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::CertifyRead::TangentGapHullSup;
use geom_brep::TouchMargin;
use geom_core::k_stats::decide;
use geom_core::{
    Decide, Interval, Margin, ParamSymbol, Point3, Sign, Sym, SymBudget, SymRules, Tol, Vec3,
};

/// The fixture (module docs) at `r`, the rod's radius off by `a` and the
/// hole's by `b`.
fn rim<T: Decide>(r: T, a: f64, b: f64) -> (Curve3<T>, Surface<T>, Surface<T>) {
    let k = T::from_f64;
    let (z, x) = (
        Vec3::new(k(0.0), k(0.0), k(1.0)),
        Vec3::new(k(1.0), k(0.0), k(0.0)),
    );
    let frame = || geom::Frame::new(Point3::origin(), z, x);
    let rod = Surface::Cylinder {
        frame: frame(),
        radius: geom::Radius::fixture(r + k(a), Tol::witness()),
    };
    let torus = Surface::Torus {
        frame: frame(),
        ring: geom::RingTorus::fixture(r + k(0.5) + k(b), k(0.5), Tol::witness()),
    };
    let circle = Curve3::circle(Point3::origin(), z, geom_core::Size::fixture(r), x);
    (circle, rod, torus)
}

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

fn touch<T: Decide + geom_core::CertifiedBounds>(r: T, a: f64, b: f64) -> Read {
    let (circle, rod, torus) = rim(r, a, b);
    let touch = geom_brep::NurbsLane::<T>::certified()
        .tangent_touch(
            &circle,
            (T::from_f64(0.0), T::from_f64(0.05)),
            [(&rod, true), (&torus, true)],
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
fn over_a_box(half: f64, a: f64, b: f64) -> Read {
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
        touch::<Sym<Interval>>(r, a, b)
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
    let point = touch::<f64>(1.0, 0.0, 0.0);
    assert_eq!(point, one_zero(Some(Sign::Zero)), "at a point");
    for bands in [1e2, 1e3] {
        let half = bands * band().zero();
        let boxed = over_a_box(half, 0.0, 0.0);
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
        for (off, want) in [(0.6 * eps, None), (0.45 * eps, Some(Sign::Zero))] {
            let Read { sign, open, .. } = over_a_box(half, -off, off);
            assert_eq!(sign, want, "{off:e} each way, over ±{half:e}");
            assert_eq!(open > 0, want.is_none(), "{off:e}, over ±{half:e}");
        }
    }
}

/// **A box never answers a touch that its members do not have**, over rims
/// drawn off their two surfaces by `0` to `5Kε`. Where the box is decided,
/// each member at `f64` reads the same sign, or is itself left open at the
/// band's edge; a decided touch parts by no more than `ε`; and two distances
/// that sum within `ε` do decide one. What the enclosure decides alone is
/// the answer, over a box and at a point.
#[test]
fn a_drawn_rim_reads_no_touch_that_its_members_do_not_have() {
    let (eps, kay) = (band().zero(), band().escalate());
    let mut rng = test_utils::fuzz::start("a_touch_is_shown::rims");
    let mut touched = 0;
    let mut refused = 0;
    let draws = test_utils::fuzz::scaled(24);
    for _ in 0..draws {
        let mut off = || {
            let reach = [0.0, eps, 2.0 * eps, 5.0 * kay][rng.below(4)];
            rng.range(-1.0, 1.0) * reach
        };
        let (a, b) = (off(), off());
        let half = [0.0, eps, 1e2 * eps, 1e3 * eps][rng.below(4)];
        let at = format!(
            "a {a:e} b {b:e} over ±{half:e} ({})",
            test_utils::fuzz::replay()
        );
        let read = over_a_box(half, a, b);
        let boxed = read.sign;
        assert!(read.verdicts.len() <= 1, "{at}: {read:?}");
        assert!(
            read.alone.is_none() || read.alone == boxed,
            "{at}: {read:?}"
        );
        let gap = (b - a).abs();
        match boxed {
            Some(Sign::Zero) => {
                touched += 1;
                assert!(gap <= eps * (1.0 + 1e-2), "{at}: decided a touch");
            }
            _ => {
                refused += 1;
                assert!(a.abs() + b.abs() >= eps * (1.0 - 1e-2), "{at}: {boxed:?}");
            }
        }
        for r in [1.0 - half, 1.0, 1.0 + half] {
            let read = touch::<f64>(r, a, b);
            assert_eq!(read.alone, read.sign, "{at}, at {r}");
            let point = read.sign;
            assert!(
                boxed.is_none()
                    || point == boxed
                    || point.is_none() && (gap - eps).abs() < eps * 1e-2,
                "{at}: the box reads {boxed:?}, the member {r} {point:?}"
            );
        }
    }
    assert!(
        touched > draws / 8 && refused > draws / 8,
        "{touched} touch, {refused} do not"
    );
}
