//! Review probes of PR 11007 (never merged): what a refusal under a reach
//! says, over boxes that shrink onto one member.
use super::*;
use crate::sym::{ParamSymbol, Sym, SymBudget, SymRules, with_session_rules};
use crate::{Interval, Real as _};

crate::decisions! { enum Probe11007 { Row } }

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}
const Z: f64 = 1e-9;

/// Finality of a sign read, `None` where decided.
fn fin<A: crate::predicate::MarginTerms>(m: Margin<Interval, A>) -> Option<bool> {
    crate::k_stats::decide_reported(Probe11007::Row, m, band())
        .err()
        .map(|d| d.erased().terminal_sliver)
}

/// `less_reach_in`: the room does not go with the box, so "the bound put
/// back" puts the room back too. Final here, and the same members decide
/// once the reach has shrunk.
#[test]
fn a_room_less_a_reach_is_called_final_where_a_smaller_reach_decides() {
    let moved = Margin::of(Interval::from_f64(-5.0 * Z));
    let at = |reach: f64| fin(moved.less_reach_in(5.5 * Z, Reach::metres(reach)));
    assert_eq!(at(0.1 * Z), None, "a smaller reach decides");
    assert_eq!(at(5.0 * Z), Some(false), "so the refusal is not final");
}

/// Claim 1 over a grid: every final refusal of the three readings stays a
/// refusal at every smaller value box and every smaller reach.
#[test]
fn a_final_refusal_is_never_decided_by_a_smaller_box() {
    let vals: Vec<f64> = (-60..=60).map(|k| f64::from(k) * 0.25 * Z).collect();
    let reaches: Vec<f64> = (0..=60).map(|k| f64::from(k) * 0.25 * Z).collect();
    let read = |lo: f64, hi: f64, a: f64| {
        let v = Interval::from_bounds(lo, hi);
        let r = Some(Reach::metres(a));
        let row = Probe11007::Row;
        let signed = decide_reaching_signed(row, v, r, band())
            .err()
            .map(|d| d.diag().terminal_sliver);
        if lo < 0.0 {
            return [None, None, signed].map(|x: Option<bool>| x);
        }
        [
            decide_reaching(row, Margin::of(v), r, band()).err().map(|d| d.terminal_sliver),
            decide_lengthened(row, Margin::of(v), r, band())
                .err()
                .map(|d| d.erased().terminal_sliver),
            signed,
        ]
    };
    let (mut finals, mut wrong) = (0, Vec::new());
    for (i, &lo) in vals.iter().enumerate() {
        for w in [0usize, 1, 5, 13] {
            let Some(&hi) = vals.get(i + w) else { continue };
            for &a in &reaches {
                for (door, got) in read(lo, hi, a).into_iter().enumerate() {
                    if got != Some(true) { continue }
                    finals += 1;
                    for j in i..=i + w {
                        for &s in reaches.iter().filter(|&&s| s <= a).step_by(3) {
                            if read(vals[j], vals[j], s)[door].is_none() {
                                wrong.push((door, lo, hi, a, vals[j], s));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(finals > 1000, "{finals}");
    assert!(wrong.is_empty(), "{} of {finals}: {:?}", wrong.len(), &wrong[..wrong.len().min(5)]);
}

/// The doc of `decide_reaching_signed`: "final exactly where `value` alone
/// lies wholly in one side of the band".
#[test]
fn a_signed_refusal_is_final_wherever_the_value_alone_is_in_the_band() {
    let not: Vec<(f64, f64)> = (5..40)
        .flat_map(|v| (0..60).map(move |a| (f64::from(v) * 0.25 * Z, f64::from(a) * 0.25 * Z)))
        .filter(|&(v, a)| {
            let got = decide_reaching_signed(
                Probe11007::Row, Interval::from_f64(v), Some(Reach::metres(a)), band());
            matches!(got, Err(e) if !e.diag().terminal_sliver)
        })
        .collect();
    assert!(not.is_empty(), "{} not final, first {:?}", not.len(), &not[..3]);
}

/// A reach that has a floor (a band bracket is twice the band over the
/// sine at every box width) refuses at every width and is final at none.
#[test]
fn a_reach_with_a_floor_refuses_final_at_some_width() {
    let read = |w: f64| {
        let v = Interval::from_bounds(13.1 * Z * (1.0 - w), 13.1 * Z * (1.0 + w));
        decide_reaching_signed(Probe11007::Row, v, Some(Reach::metres(10.0 * Z)), band())
            .err()
            .map(|d| d.diag().terminal_sliver)
    };
    let got: Vec<_> = [1e-1, 1e-3, 1e-6, 1e-9, 0.0].map(read).into();
    assert!(got.contains(&Some(true)), "never final though never decided: {got:?}");
}

/// The number comes out through public doors: `at_f64`, and equality.
#[test]
fn a_reach_hands_its_number_out() {
    let r = Reach::metres(3.25e-9);
    assert_eq!(Margin::of(0.0).plus_reach(r).at_f64(), 3.25e-9);
    assert!(r == Reach::metres(3.25e-9));
}

/// At `Sym` a value and a reach that share a parameter: the old form as a
/// value, and this one as a number.
#[test]
fn a_correlated_reach_at_sym() {
    let ((old, new), _) = with_session_rules(
        SymBudget { max_terms: 256, max_degree: 64 }, SymRules::shipped(), || {
        let (lo, hi) = (2.4e-8, 6e-8);
        let x = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
        let r = x * Sym::from_f64(0.5);
        let old = crate::k_stats::decide(Probe11007::Row, Margin::of(x - r), band());
        let new = decide_reaching_signed(Probe11007::Row, x, Some(Reach::of(r)), band());
        (old.ok(), new.map_err(|e| e.diag().terminal_sliver))
    });
    assert_eq!((old, new), (Some(Sign::Positive), Ok(Sign::Positive)));
}

/// `reach_over` bounds every member, and is no number where nothing does.
#[test]
fn reach_over_is_a_bound_or_no_number() {
    let none = |r: Reach| r.get().is_nan();
    assert!(none(Reach::of(Interval::from_bounds(0.0, f64::INFINITY))));
    assert!(none(Reach::of(Interval::from_bounds(-2.0, -1.0))));
    assert!(none(Reach::of(Interval::from_bounds(1.0, 2.0).acos())));
    assert!(none(Reach::of(-1e-300_f64)));
    assert_eq!(Reach::of(-0.0_f64).get(), 0.0);
    let mut seed = 0x9E37_79B9_u64;
    let mut unit = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64 };
    let budget = SymBudget { max_terms: 256, max_degree: 64 };
    for _ in 0..2000 {
        let (lo, w, k) = (unit() * 3.0, unit() * 2.0, unit() * 2.0);
        let hi = lo + w;
        let (free, num) = with_session_rules(budget, SymRules::shipped(), || {
            let x = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
            let f = |x: Sym<Interval>| (x * x - x * Sym::from_f64(k)).abs().sqrt() + x.sin().abs();
            // A bound of another real: the node's zero says nothing of it.
            let other = Sym::from_f64(2.5).free_identity(|m| m(x) - m(x));
            (Reach::of(other).get(), Reach::of(f(x)).get())
        }).0;
        assert_eq!(free, 2.5);
        for i in 0..=8 {
            let x = lo + w * f64::from(i) / 8.0;
            let v = (x * x - x * k).abs().sqrt() + x.sin().abs();
            assert!(v <= num + 1e-12, "{v} over {num} at {x} in [{lo},{hi}] k {k}");
        }
    }
}
