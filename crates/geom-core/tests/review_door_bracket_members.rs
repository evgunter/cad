//! Review probes of PR 9639: `CertifiedEnclosure::door_bracket` at
//! `Sym<Interval>` holds every member of the box, by dense sampling.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{CertifiedEnclosure, Interval, ParamSymbol, Real, Sym, SymBudget};

type S = Sym<Interval>;

fn param(name: &str, lo: f64, hi: f64) -> S {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

fn lit(x: f64) -> S {
    S::from_f64(x)
}

fn session<R>(f: impl FnOnce() -> R) -> R {
    geom_core::sym::with_session(
        SymBudget {
            max_terms: 64,
            max_degree: 8,
        },
        f,
    )
    .0
}

const N: usize = 60;

/// Every member of `f` over the box lies in `sym`'s door bracket (where it
/// gives one), and the bracket is reported.
fn holds(
    name: &str,
    boxes: [(f64, f64); 2],
    sym: impl Fn(S, S) -> S,
    f: impl Fn(f64, f64) -> f64,
) -> Option<(f64, f64)> {
    let (got, value) = session(|| {
        let a = param(&format!("{name}_a"), boxes[0].0, boxes[0].1);
        let b = param(&format!("{name}_b"), boxes[1].0, boxes[1].1);
        let x = sym(a, b);
        (x.door_bracket(), x.certified_bracket())
    });
    println!("{name}: door {got:?} value {value:?}");
    let (lo, hi) = got?;
    let mut worst = 0.0f64;
    for i in 0..=N {
        for j in 0..=N {
            let p = boxes[0].0 + (boxes[0].1 - boxes[0].0) * (i as f64 / N as f64);
            let q = boxes[1].0 + (boxes[1].1 - boxes[1].0) * (j as f64 / N as f64);
            let y = f(p, q);
            let out = (lo - y).max(y - hi);
            worst = worst.max(out);
        }
    }
    // A sample's own f64 rounding is a few ulps of its magnitude.
    assert!(
        worst <= 1e-13,
        "{name}: a member lies {worst:e} outside the door bracket [{lo}, {hi}]"
    );
    Some((lo, hi))
}

#[test]
fn review_every_member_lies_in_the_door_bracket() {
    let wide = [(0.5, 1.5), (-0.5, 0.5)];
    let both = [(0.5, 1.5), (1.5, 2.5)];
    holds("product", both, |a, b| a * b, |a, b| a * b).expect("opens");
    holds("product_about_zero", wide, |a, b| a * b, |a, b| a * b).expect("opens");
    holds(
        "square_minus",
        wide,
        |a, b| a * a - b * b * a,
        |a, b| a * a - b * b * a,
    )
    .expect("opens");
    holds(
        "rotation_x",
        [(0.5, 1.5), (-0.5, 0.5)],
        |x, th| {
            let (s, c) = th.sin_cos();
            x * c - lit(0.75) * s
        },
        |x, th| x * th.cos() - 0.75 * th.sin(),
    )
    .expect("opens");
    holds(
        "rotation_wide",
        [(0.5, 1.5), (0.0, 3.0)],
        |x, th| {
            let (s, c) = th.sin_cos();
            x * c - x * s
        },
        |x, th| x * th.cos() - x * th.sin(),
    )
    .expect("opens");
    holds("quotient", both, |a, b| a / b, |a, b| a / b).expect("opens");
    holds(
        "quotient_near_pole",
        [(0.5, 1.5), (0.01, 1.0)],
        |a, b| a / b,
        |a, b| a / b,
    );
    holds(
        "norm",
        wide,
        |a, b| (a * a + b * b).sqrt(),
        |a, b| (a * a + b * b).sqrt(),
    )
    .expect("opens");
    holds(
        "root_at_zero",
        [(0.0, 1.0), (0.0, 1.0)],
        |a, b| (a * b).sqrt(),
        |a, b| (a * b).sqrt(),
    );
    holds(
        "abs_straddling",
        wide,
        |a, b| (b * a).abs() - a,
        |a, b| (b * a).abs() - a,
    )
    .expect("opens");
    holds(
        "min_max",
        wide,
        |a, b| Real::min(a * b, b * b) + Real::max(a, b * lit(3.0)),
        |a, b| (a * b).min(b * b) + a.max(b * 3.0),
    )
    .expect("opens");
    holds(
        "cube_curvature",
        [(-1.0, 1.0), (-1.0, 1.0)],
        |a, b| Real::powi(a, 3) * Real::powi(b, 2) - a,
        |a, b| a.powi(3) * b.powi(2) - a,
    )
    .expect("opens");
    holds(
        "atan2",
        [(0.5, 1.5), (-0.5, 0.5)],
        |a, b| Real::atan2(b, a) * a,
        |a, b| b.atan2(a) * a,
    )
    .expect("opens");
    // The chart coordinate's own shape: (p − o)·u with p and o both
    // carrying the box.
    let once = holds(
        "chart_coordinate",
        [(0.9, 1.1), (0.9, 1.1)],
        |h, _| (h * lit(0.5) + lit(0.25) - h * lit(0.5)) * lit(0.6) + (h - lit(0.3)) * lit(0.8),
        |h, _| (h * 0.5 + 0.25 - h * 0.5) * 0.6 + (h - 0.3) * 0.8,
    )
    .expect("opens");
    assert!(once.1 - once.0 < 0.17, "read once: {once:?}");
    // Large magnitudes and a thin box.
    holds(
        "large_thin",
        [(1e8, 1e8 + 1e-3), (1e8, 1e8 + 1e-3)],
        |a, b| a * b - a * a,
        |a, b| a * b - a * a,
    );
}

/// A node that does not move, and the point and plain-interval scalars,
/// read `None`.
#[test]
fn review_the_door_is_shut_off_a_moving_sym() {
    assert_eq!(1.5f64.door_bracket(), None);
    assert_eq!(Interval::from_bounds(0.9, 1.1).door_bracket(), None);
    let fixed = session(|| {
        let _h = param("fixed_h", 0.9, 1.1);
        (lit(2.0) * lit(3.0) + lit(1.0)).door_bracket()
    });
    assert_eq!(fixed, None);
    // No session: no door.
    let h = param("no_session_h", 0.9, 1.1);
    assert_eq!((h * h).door_bracket(), None);
    // A zero-width bracket: no door.
    let point = session(|| {
        let h = param("point_h", 1.0, 1.0);
        (h * h).door_bracket()
    });
    assert_eq!(point, None);
    // Sym<f64>: no box.
    let at_f64 = session(|| {
        let h = Sym::<f64>::param_over(
            ParamSymbol::new(test_utils::symbol_id("f64_h")),
            1.0,
            0.9,
            1.1,
        );
        (h * h).door_bracket()
    });
    assert_eq!(at_f64, None);
}

/// **A value made before its bracket moved.** The read door's own rule
/// (`sym::read::settled`): a meet across a moved bracket takes one end
/// from each box and encloses neither family. What does `door_bracket`
/// return for `2x`, made over `[0.9, 1.1]`, after `x` is re-bracketed
/// `[1.0, 1.2]`?
#[test]
fn review_a_door_bracket_across_a_moved_bracket() {
    let (before, after, value) = session(|| {
        let x = param("moved_x", 0.9, 1.1);
        let y = x * lit(2.0);
        let before = y.door_bracket();
        let _moved = param("moved_x", 1.0, 1.2);
        (before, y.door_bracket(), y.certified_bracket())
    });
    println!("before {before:?} after {after:?} value {value:?}");
    if let Some((lo, hi)) = after {
        // The value's own family is x in [0.9, 1.1]: 2x in [1.8, 2.2].
        let old_family_in = lo <= 1.8 + 1e-12 && hi >= 2.2 - 1e-12;
        // The new family is x in [1.0, 1.2]: 2x in [2.0, 2.4].
        let new_family_in = lo <= 2.0 + 1e-12 && hi >= 2.4 - 1e-12;
        assert!(
            old_family_in || new_family_in,
            "the bracket [{lo}, {hi}] holds neither the family the value was made over \
             ([1.8, 2.2]) nor the one its bracket now names ([2.0, 2.4])"
        );
    }
}
