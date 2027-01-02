//! **A bound carried as a margin's allowance encloses what it stands
//! for, and decides wherever its lifted spelling did** (the crate README,
//! DL5.2; [`Allowance`]).
//!
//! Each door that takes an `f64` bound is driven against the spelling it
//! replaces, the bound lifted into the scalar (an unknown of its own at
//! `Sym`, a number that stands still at the dual) and the margin formed in
//! `T`, over margins placed on and either side of the
//! band's two edges, at `f64`, `Interval` (a point reading and a wide
//! one), `Sym<f64>` and `Dual<f64>`. There the verdict (the sign, or the
//! kind of refusal) is the one the lifted spelling gave. At `Interval`
//! the applied allowance must enclose the exact `r · scale − less` over
//! the reading's ends, read in exact rationals. At `Sym` the verdict
//! word includes whether the decision was proved, so a door proves
//! exactly what its lifted spelling proved: a form's zero through a
//! product with a bound, nothing through a subtracted one, nothing over a
//! bound alone, whatever its value.
//!
//! Two things differ. **At `Sym` over a box a bound decides more**: it is
//! read as its number, so a margin whose reading moves is read through its
//! expression with the bound in it, where the lifted unknown left it on
//! its interval. **And fewer refusals are terminal**: a margin in band at
//! its bound is a terminal sliver only where it is in band at every
//! smaller bound too.

#![allow(clippy::unwrap_used, clippy::panic, clippy::float_cmp)]

use super::*;
use crate::interval::Interval;
use crate::real::Real;
use crate::solved::Reach;
use crate::sym::{Sym, SymBudget, with_session};
use crate::test_support::RawEnds as _;
use crate::test_support::fixture_lever;
use crate::{Dual, k_stats};

use crate::spline::compose::exact_q::Q;

crate::decisions! {
    /// What this file's rows decide.
    enum AllowanceAsked {
        AllowanceRows,
    }
}

const ZERO: f64 = 1e-9;
const ESCALATE: f64 = 1e-8;

fn band() -> Band {
    Band::new(ZERO, ESCALATE).unwrap()
}

/// The margins each row places: on, and an ulp either side of, both
/// band edges on both sides, the origin, and two far from the band.
fn margins() -> Vec<f64> {
    let mut out = vec![0.0, -0.0, 1e-3, -1e-3, 0.5 * ZERO, 3.0 * ZERO];
    for edge in [ZERO, ESCALATE] {
        for m in [edge, edge.next_up(), edge.next_down()] {
            out.push(m);
            out.push(-m);
        }
    }
    out
}

/// The allowances a row is formed with: `(scale, less)`.
fn allowances() -> Vec<(f64, f64)> {
    vec![
        (1.0, 0.0),
        (1.0, 2.5e-9),
        (1.0, -4e-9),
        (0.5, 0.0),
        (3.0, 1e-9),
        (1e3, -7e-9),
        (1e-3, 0.0),
    ]
}

/// A verdict as a comparable word: the sign and whether the symbolic
/// tier proved it, or which refusal.
fn word(r: Result<Decided, Indeterminate>) -> String {
    match r {
        Ok(d) => format!("{:?} proven {}", d.sign, d.margin.marked_proven()),
        Err(e) if e.margin.is_invalid() => "invalid".into(),
        Err(e) => format!("undecided(terminal {})", e.terminal_sliver),
    }
}

fn verdict_of<T: Decide, A: MarginTerms>(m: Margin<T, A>) -> String {
    word(k_stats::decide_reported(AllowanceAsked::AllowanceRows, m, band()).map_err(|e| e.erased()))
}

/// `new`, a door's word, is `old`, its lifted spelling's, but that a
/// refusal the lifted spelling calls terminal need not be one at the door
/// ([`a_bounds_refusal_is_terminal_only_where_every_smaller_bound_is_in_band`]).
#[track_caller]
fn decides_as(new: &str, old: &str, what: &str) {
    let refinable = old == "undecided(terminal true)" && new == "undecided(terminal false)";
    assert!(refinable || new == old, "{what}: {new}, lifted {old}");
}

/// `ends`, the word of two ends at `at`, is `reading`'s, the word of that
/// one number, but that it is final exactly where the number is in a sliver
/// of the band: a point reading is never called final, having no box to
/// split.
#[track_caller]
fn ends_decide_as(at: f64, ends: &str, reading: &str, what: &str) {
    let sliver = ZERO < at.abs() && at.abs() < ESCALATE;
    let want = match reading {
        "undecided(terminal false)" | "undecided(terminal true)" => {
            format!("undecided(terminal {sliver})")
        }
        other => other.to_owned(),
    };
    assert_eq!(ends, want, "{what}: the reading is {reading}");
}

/// One scalar's rows: for each margin, allowance and door, the new
/// spelling's verdict against the lifted one's. `at` builds the reading
/// at the scalar; `lifted` enters a bound there, at `Sym` as an unknown
/// that nothing is proved over; `zero` is a reading that is zero as a form (at
/// `Sym`, `x − x`), so a product's proof is pinned too.
fn rows<T: Decide>(
    label: &str,
    at: impl Fn(f64) -> T,
    lifted: impl Fn(f64) -> T,
    zero: impl Fn() -> T,
) {
    for target in margins() {
        for (scale, less) in allowances() {
            // The reading whose margin lands at `target` (to rounding).
            let r = (target + less) / scale;
            let what = format!("{label}: target {target:e}, scale {scale:e}, less {less:e}");
            decides_as(
                &verdict_of(Margin::of(at(r)).less(less)),
                &verdict_of(Margin::of(at(r) - lifted(less))),
                &format!("less, {what}"),
            );
            let r = target / scale;
            decides_as(
                &verdict_of(Margin::levered_at(at(r), fixture_lever(scale))),
                &verdict_of(Margin::levered(at(r), fixture_lever(lifted(scale)))),
                &format!("levered_at, {what}"),
            );
            decides_as(
                &verdict_of(Margin::bound_levered(r, fixture_lever(at(scale)))),
                &verdict_of(Margin::levered(lifted(r), fixture_lever(at(scale)))),
                &format!("bound_levered, {what}"),
            );
            decides_as(
                &verdict_of(Margin::metered_bound(r, InfSpeed::new(at(scale)))),
                &verdict_of(Margin::metered(lifted(r), InfSpeed::new(at(scale)))),
                &format!("metered_bound, {what}"),
            );
            decides_as(
                &verdict_of(Margin::metered_sup_between(
                    at(r),
                    SupSpeed::new(scale).into(),
                )),
                &verdict_of(Margin::metered_sup(at(r), SupSpeed::new(lifted(scale)))),
                &format!("metered_sup_between, {what}"),
            );
        }
        ends_decide_as(
            target,
            &verdict_of(Margin::<T>::between(target, target)),
            &verdict_of(Margin::of(lifted(target))),
            &format!("{label}: between {target:e}"),
        );
    }
    // A reading that is zero as a form, through each door, the bound
    // exactly zero or one included: what the lifted spelling proved.
    for b in [0.0, -0.0, 1.0, 2.5] {
        let what = format!("{label}: a form-zero reading, bound {b:e}");
        decides_as(
            &verdict_of(Margin::of(zero()).less(b)),
            &verdict_of(Margin::of(zero() - lifted(b))),
            &format!("less, {what}"),
        );
        decides_as(
            &verdict_of(Margin::levered_at(zero(), fixture_lever(b))),
            &verdict_of(Margin::levered(zero(), fixture_lever(lifted(b)))),
            &format!("levered_at, {what}"),
        );
        decides_as(
            &verdict_of(Margin::bound_levered(b, fixture_lever(zero()))),
            &verdict_of(Margin::levered(lifted(b), fixture_lever(zero()))),
            &format!("bound_levered, {what}"),
        );
        decides_as(
            &verdict_of(Margin::metered_bound(b, InfSpeed::new(zero()))),
            &verdict_of(Margin::metered(lifted(b), InfSpeed::new(zero()))),
            &format!("metered_bound, {what}"),
        );
        decides_as(
            &verdict_of(Margin::metered_sup_between(zero(), SupSpeed::new(b).into())),
            &verdict_of(Margin::metered_sup(zero(), SupSpeed::new(lifted(b)))),
            &format!("metered_sup_between, {what}"),
        );
        decides_as(
            &verdict_of(Margin::<T>::between(b, b)),
            &verdict_of(Margin::of(lifted(b))),
            &format!("between, {what}"),
        );
    }
    // Poison stays poison.
    for m in [
        Margin::<T>::at_most(f64::NAN),
        Margin::at_least(f64::NAN),
        Margin::between(0.0, f64::NAN),
        Margin::of(at(1.0)).less_between(f64::NAN, 0.0),
        Margin::of(at(1.0)).less_between(0.0, f64::NAN),
    ] {
        assert_eq!(verdict_of(m), "invalid", "{label}: a NaN bound in {m:?}");
    }
    assert_eq!(
        verdict_of(Margin::of(at(1.0)).less(f64::NAN)),
        "invalid",
        "{label}: a NaN allowance"
    );
}

#[test]
fn an_allowance_decides_as_the_lifted_spelling_did_at_f64() {
    rows::<f64>("f64", |x| x, |x| x, || 0.0);
}

#[test]
fn an_allowance_decides_as_the_lifted_spelling_did_at_interval() {
    rows::<Interval>(
        "interval point",
        Interval::from_computed,
        Interval::from_computed,
        Interval::zero,
    );
    // A reading wide enough to straddle an edge: the allowance widens
    // it exactly as the lifted operand's interval arithmetic did.
    rows::<Interval>(
        "interval wide",
        |x| {
            let w = 0.25 * ZERO;
            Interval::from_bounds(x - w, x + w)
        },
        Interval::from_computed,
        Interval::zero,
    );
}

#[test]
fn an_allowance_decides_as_the_lifted_spelling_did_at_a_dual() {
    // A bound is one number for the whole run, so it stands still.
    rows::<Dual<f64>>(
        "dual",
        |x| Dual::new(x, 1.0),
        Dual::constant,
        || Dual::new(0.0, 1.0),
    );
}

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}

#[test]
fn an_allowance_decides_as_the_lifted_spelling_did_at_sym() {
    let ((), _) = with_session(budget(), || {
        rows::<Sym<f64>>(
            "sym",
            Sym::<f64>::from_computed,
            Sym::<f64>::from_computed,
            || {
                let x = Sym::<f64>::from_f64(0.3);
                x - x
            },
        );
    });
}

fn proven(m: Result<Decided, Indeterminate>) -> bool {
    m.unwrap().margin.marked_proven()
}

/// **A bound that is exactly zero is still a bound**: no `Zero` is
/// proved over it, through any door that takes one, as none was over the
/// lifted unknown.
#[test]
fn an_exact_zero_bound_proves_nothing_at_sym() {
    let ((bound, less, between), _) = with_session(budget(), || {
        let x = Sym::<f64>::from_f64(0.3);
        let zero = x - x;
        (
            proven(
                k_stats::decide_reported(
                    AllowanceAsked::AllowanceRows,
                    Margin::<Sym<f64>>::at_most(0.0),
                    band(),
                )
                .map_err(|e| e.erased()),
            ),
            proven(
                k_stats::decide_reported(
                    AllowanceAsked::AllowanceRows,
                    Margin::of(zero).less(0.0),
                    band(),
                )
                .map_err(|e| e.erased()),
            ),
            proven(
                k_stats::decide_reported(
                    AllowanceAsked::AllowanceRows,
                    Margin::of(zero).less_between(0.0, 0.0),
                    band(),
                )
                .map_err(|e| e.erased()),
            ),
        )
    });
    assert!(
        !bound && !less && !between,
        "at_most {bound}, less {less}, less_between {between}"
    );
}

/// **A form-zero reading levered at a bound arm is proved**, as the
/// lifted arm's product proved it.
#[test]
fn a_levered_form_zero_at_sym_is_proved_as_the_lifted_arm_was() {
    let ((lifted, levered), _) = with_session(budget(), || {
        let x = Sym::<f64>::from_f64(0.3);
        let zero = x - x;
        (
            proven(
                k_stats::decide_reported(
                    AllowanceAsked::AllowanceRows,
                    Margin::levered(zero, fixture_lever(Sym::<f64>::from_computed(2.5))),
                    band(),
                )
                .map_err(|e| e.erased()),
            ),
            proven(
                k_stats::decide_reported(
                    AllowanceAsked::AllowanceRows,
                    Margin::levered_at(zero, fixture_lever(2.5)),
                    band(),
                )
                .map_err(|e| e.erased()),
            ),
        )
    });
    assert!(lifted, "the lifted arm's product is proved zero");
    assert_eq!(
        levered, lifted,
        "levered_at proves what the lifted arm proved"
    );
}

/// **At `Interval` the applied bound encloses the exact margin**:
/// `r · scale` and `r − less` for `r` at either end of the reading, in
/// exact rationals, lie in the enclosure the decision reads, over
/// readings, scales of either sign and magnitude and subtracted bounds.
#[test]
fn an_interval_allowance_encloses_the_exact_margin() {
    let readings = [
        (0.1, 0.1),
        (-0.3, 0.7),
        (1.0 / 3.0, 2.0 / 3.0),
        (1e-300, 1e-290),
        (-1e17, 1e17 + 2.0),
        (0.0, 0.0),
    ];
    let bounds = [1.0, 0.1, -0.7, 1.0 / 3.0, 1e-20, 3e15, 1e-30, 2.5e16];
    let encloses = |got: Interval, exact: &dyn Fn(f64) -> Q, (lo, hi): (f64, f64), what: &str| {
        let (glo, ghi) = (got.lo(), got.hi());
        for end in [exact(lo), exact(hi)] {
            assert!(
                end.cmp_f64(glo) != core::cmp::Ordering::Less
                    && end.cmp_f64(ghi) != core::cmp::Ordering::Greater,
                "{what} over [{lo:e}, {hi:e}]: [{glo:e}, {ghi:e}] misses {:e}",
                end.to_f64_report()
            );
        }
    };
    for (lo, hi) in readings {
        let reading = Interval::from_bounds(lo, hi);
        for b in bounds {
            let scaled = Margin::levered_at(reading, fixture_lever(b));
            encloses(
                scaled.terms.apply(scaled.reading),
                &|r| Q::from_f64(r).mul(&Q::from_f64(b)),
                (lo, hi),
                &format!("· {b:e}"),
            );
            let less = Margin::of(reading).less(b);
            encloses(
                less.terms.apply(less.reading),
                &|r| Q::from_f64(r).sub(&Q::from_f64(b)),
                (lo, hi),
                &format!("− {b:e}"),
            );
        }
    }
}

/// **A dual's scaled bound scales its tangent, and a subtracted one
/// leaves it**: the bound is not a function of the inputs.
#[test]
fn a_duals_tangent_is_scaled_by_a_bound_and_not_shifted() {
    let scaled = Margin::levered_at(Dual::new(0.25, 2.0), fixture_lever(4.0));
    let got = scaled.terms.apply(scaled.reading);
    assert_eq!((got.value, got.deriv), (1.0, 8.0), "scaled");
    let less = Margin::of(Dual::new(0.25, 2.0)).less(0.5);
    let got = less.terms.apply(less.reading);
    assert_eq!(
        (got.value, got.deriv),
        (-0.25, 2.0),
        "shifted value, tangent kept"
    );
}

/// A reading that is `c` at every member of a box `x ∈ [0, 1]`, and whose
/// interval is two wide.
fn settled(c: f64) -> Sym<Interval> {
    let x = Sym::param_over(
        crate::sym::ParamSymbol::new(test_utils::symbol_id("allowance_rows_box")),
        Interval::from_bounds(0.0, 1.0),
        0.0,
        1.0,
    );
    (x + Sym::from_f64(c)) - x
}

/// **Over a box each term reads its bound at its number**: a reading that
/// is one length at every member decides by it, under every term, in
/// each direction, and is proved zero under none. Red where a bound is an
/// unknown to the read door (every case but the bound alone escalates), or
/// a number to the identity test (a zero is proved).
#[test]
fn over_a_box_each_term_reads_its_bound_at_its_number() {
    let ((), _) = with_session(budget(), || {
        let less = |c, b| verdict_of(Margin::of(settled(c)).less(b));
        let scaled = |c, s| verdict_of(Margin::levered_at(settled(c), fixture_lever(s)));
        let by_bound = |b, c| verdict_of(Margin::bound_levered(b, fixture_lever(settled(c))));
        let bound = |b| verdict_of(Margin::<Sym<Interval>>::between(b, b));
        let (pos, neg, zero) = (
            "Positive proven false",
            "Negative proven false",
            "Zero proven false",
        );
        for (got, want, what) in [
            (less(0.25, 0.125), pos, "less: a reading past its bound"),
            (less(0.125, 0.25), neg, "less: a reading short of it"),
            (less(0.25, 0.25), zero, "less: a reading at it"),
            (less(0.25, -0.125), pos, "less: a bound added"),
            (scaled(0.25, 0.5), pos, "scale: a length"),
            (scaled(-0.25, 0.5), neg, "scale: a negative one"),
            (scaled(2f64.powi(-32), 0.5), zero, "scale: one in the zero"),
            (by_bound(0.5, 0.25), pos, "scale: a bound over a moving arm"),
            (by_bound(-0.5, 0.25), neg, "scale: a negative bound"),
            (bound(0.25), pos, "bound: positive"),
            (bound(-0.25), neg, "bound: negative"),
            (bound(0.0), zero, "bound: zero"),
        ] {
            assert_eq!(got, want, "{what}");
        }
        for got in [
            less(0.25, f64::NAN),
            scaled(0.25, f64::NAN),
            bound(f64::NAN),
        ] {
            assert_eq!(got, "invalid", "a NaN bound decides nothing");
        }
        // A value found by iteration is still an unknown: the read declines.
        assert_eq!(
            verdict_of(Margin::of(
                settled(0.25) - Sym::<Interval>::from_computed(0.125)
            )),
            "undecided(terminal false)",
            "an iterate subtracted"
        );
    });
}

/// **A margin that truly moves across its bound stays undecided**, and
/// one that clears it at every member decides: the read takes the bound at
/// its number and the reading at its whole range.
#[test]
fn a_margin_that_crosses_its_bound_over_the_box_is_undecided() {
    let ((), _) = with_session(budget(), || {
        let x = Sym::<Interval>::param_over(
            crate::sym::ParamSymbol::new(test_utils::symbol_id("allowance_rows_moving")),
            Interval::from_bounds(0.25, 0.75),
            0.25,
            0.75,
        );
        // `x` itself, its interval widened by the cancelled pair.
        let moving = (x + x) - x;
        let less = |b| verdict_of(Margin::of(moving).less(b));
        assert_eq!(less(0.5), "undecided(terminal false)", "inside the range");
        assert_eq!(less(0.125), "Positive proven false", "under it");
        assert_eq!(less(0.875), "Negative proven false", "over it");
    });
}

/// **A bound that is itself an enclosure's end loosens with the box, so
/// a margin in the band at it is not refused for good**: `c` at every
/// member, less the upper end of `s·y·(1 − y)` over `y`'s box, reads in the
/// band over `[0, 1]` and past it over every sixteenth. Red where the first
/// reading is a terminal sliver, which the driver refuses and never
/// bisects.
#[test]
fn a_bound_that_loosens_with_the_box_is_refined_where_every_sixteenth_decides() {
    let s = 1e-8;
    let read = |lo: f64, hi: f64| {
        with_session(budget(), || {
            let y = Interval::from_bounds(lo, hi);
            let past = (Interval::from_f64(s) * y * (Interval::from_f64(1.0) - y)).hi();
            verdict_of(Margin::of(settled(1.31e-8)).less_reach(Reach::metres(past)))
        })
        .0
    };
    assert_eq!(read(0.0, 1.0), "undecided(terminal false)", "the whole box");
    let unknown = with_session(budget(), || {
        let past = 1e-8;
        verdict_of(Margin::of(
            settled(1.31e-8) - Sym::<Interval>::from_computed(past),
        ))
    })
    .0;
    assert_eq!(unknown, "undecided(terminal false)", "the bound an unknown");
    for k in 0..16 {
        let lo = f64::from(k) / 16.0;
        assert_eq!(
            read(lo, lo + 0.0625),
            "Positive proven false",
            "the sixteenth at {lo}"
        );
    }
}

/// **Entering a bound at its number decides what the lifted unknown
/// decided, alike**: random readings over two moving parameters, straight,
/// cancelling and bent, under every term and bounds of every size, an
/// infinite, a NaN and a signed zero among them. Where the unknown's
/// spelling decided, the door decides the same sign; where the door
/// decides and the spelling did not, every sampled member lies on the side
/// it says. At `f64` and a bare `Interval` the two are one word.
#[test]
fn a_bound_at_its_number_decides_as_its_unknown_did_or_where_it_did_not() {
    fn mix(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn reading<T: Real>(shape: u64, x: T, y: T, c: T) -> T {
        match shape {
            0 => (x + c) - x,
            1 => (x * y + c) - x * y,
            2 => x * T::from_f64(1e-8) + c,
            3 => ((x + c).powi(2) - x.powi(2) - x * c * T::from_f64(2.0)).sqrt(),
            4 => x * (T::one() - x) * c + y - y,
            _ => (x - y).abs() * c,
        }
    }
    fn combine<T: Real>(term: u64, r: T, b: T) -> T {
        match term {
            0 => r - b,
            1 => r * b,
            _ => b,
        }
    }
    fn door<T: Decide>(term: u64, r: T, b: f64) -> String {
        match term {
            0 => verdict_of(Margin::of(r).less(b)),
            1 => verdict_of(Margin::levered_at(r, fixture_lever(b))),
            _ => verdict_of(Margin::<T>::between(b, b)),
        }
    }
    let mut state = 0x5eed_u64;
    let (mut newly, mut both, mut wrong) = (0, 0, Vec::new());
    let mut in_band = 0;
    for case in 0..6000 {
        let u = |s: &mut u64| (mix(s) >> 11) as f64 / (1u64 << 53) as f64;
        let size = |s: &mut u64| {
            let m = 10f64.powi((mix(s) % 11) as i32 - 10) * (0.5 + u(s));
            if mix(s).is_multiple_of(2) { m } else { -m }
        };
        let (shape, term) = (mix(&mut state) % 6, mix(&mut state) % 3);
        let c = size(&mut state);
        let b = match mix(&mut state) % 16 {
            0 => 0.0,
            1 => -0.0,
            2 => f64::NAN,
            3 => f64::INFINITY,
            4 => f64::NEG_INFINITY,
            5 => c,
            6 => c.next_up(),
            7 => f64::MAX,
            _ => size(&mut state),
        };
        let (x0, y0) = (u(&mut state), u(&mut state));
        let (wx, wy) = (size(&mut state).abs(), size(&mut state).abs());
        // At f64 and a bare interval: one word.
        let same = |new: &str, old: &str, what: &str| {
            if term == 2 {
                ends_decide_as(b, new, old, what);
            } else {
                decides_as(new, old, what);
            }
        };
        let f = |x: f64, y: f64| reading(shape, x, y, c);
        same(
            &door(term, f(x0, y0), b),
            &verdict_of(Margin::of(combine(term, f(x0, y0), b))),
            &format!("f64, case {case}"),
        );
        let iv = |lo, w: f64| Interval::from_bounds(lo, lo + w);
        let i = reading(shape, iv(x0, wx), iv(y0, wy), Interval::from_f64(c));
        same(
            &door(term, i, b),
            &verdict_of(Margin::of(combine(term, i, Interval::from_f64(b)))),
            &format!("Interval, case {case}"),
        );
        let (was, now) = with_session(budget(), || {
            let p = |name: &str, lo: f64, w: f64| {
                Sym::param_over(
                    crate::sym::ParamSymbol::new(test_utils::symbol_id(name)),
                    Interval::from_bounds(lo, lo + w),
                    lo,
                    lo + w,
                )
            };
            let (x, y) = (p("mix_x", x0, wx), p("mix_y", y0, wy));
            let r = reading(shape, x, y, Sym::from_f64(c));
            (
                verdict_of(Margin::of(combine(
                    term,
                    r,
                    Sym::<Interval>::from_computed(b),
                ))),
                door(term, r, b),
            )
        })
        .0;
        let decided = |w: &str| w.contains("proven");
        if decided(&was) {
            both += 1;
            assert_eq!(
                now, was,
                "decided before, case {case}: {shape} {term} {c:e} {b:e}"
            );
        } else if decided(&now) {
            newly += 1;
            // Members, well inside the box, against the side claimed.
            for k in 1..8 {
                let t = f64::from(k) / 8.0;
                let m = combine(term, f(x0 + wx * t, y0 + wy * t), b);
                let slack = 1e-13 * (1.0 + b.abs().min(1e3));
                let ok = match &now[..4] {
                    "Posi" => m > ZERO - slack,
                    "Nega" => m < -ZERO + slack,
                    _ => m.abs() < ESCALATE + slack,
                };
                if !ok {
                    wrong.push((case, shape, term, c, b, m, now.clone()));
                }
            }
        } else if was != now {
            in_band += 1;
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
    assert!(
        both > 500 && newly > 50,
        "vacuous: {both} {newly} {in_band}"
    );
}

/// **A refusal under a bound is terminal only where no smaller box can
/// answer** (E6): a bound of zero takes a scaled margin and a floor alone to
/// zero, so neither is ever terminal, and a length under a reach is where
/// every length within the reach of it, less any part of the reach, is in one
/// side of the band. Red where the reach is moved one way alone, and where it
/// is not taken off again at the far candidate.
#[test]
fn a_bounds_refusal_is_terminal_only_where_no_smaller_box_answers() {
    let at = Interval::from_f64;
    let refused = |terminal: bool| format!("undecided(terminal {terminal})");
    for (got, terminal, what) in [
        (verdict_of(Margin::of(at(5e-9))), true, "no bound"),
        (
            verdict_of(Margin::of(at(5e-9)).less_reach(Reach::metres(1e-9))),
            true,
            "a reach: in band at every candidate",
        ),
        (
            verdict_of(Margin::of(at(-3e-9)).less_reach(Reach::metres(1e-9))),
            true,
            "a reach: the same, below",
        ),
        (
            verdict_of(Margin::of(at(9.5e-9)).less_reach(Reach::metres(1e-9))),
            false,
            "a reach: past the band at the far candidate",
        ),
        (
            verdict_of(Margin::of(at(2.5e-9)).less_reach(Reach::metres(1e-9))),
            false,
            "a reach: in the zero at the near candidate, less its own",
        ),
        (
            verdict_of(Margin::of(at(5e-9)).plus_reach(Reach::metres(1e-9))),
            true,
            "a reach added: in band at every candidate",
        ),
        (
            verdict_of(Margin::of(at(8.5e-9)).plus_reach(Reach::metres(1e-9))),
            false,
            "a reach added: past the band at the far candidate, and its own",
        ),
        (
            verdict_of(Margin::of(at(1.5e-9)).plus_reach(Reach::metres(1e-9))),
            false,
            "a reach added: in the zero at the near candidate",
        ),
        (
            verdict_of(Margin::of(at(5e-8)).less_reach(Reach::metres(4.5e-8))),
            false,
            "a reach: past the band at zero",
        ),
        (
            verdict_of(Margin::of(at(0.0)).plus_reach(Reach::metres(5e-9))),
            false,
            "a reach: in the zero at zero",
        ),
        (
            verdict_of(Margin::of(at(-5e-9)).plus_reach(Reach::metres(1e-8))),
            false,
            "a reach: across the zero from it",
        ),
        (
            verdict_of(Margin::of(at(5e-9)).less(1e-9)),
            false,
            "a bare bound: final were it a reach, and past the band at a larger one",
        ),
        (
            verdict_of(Margin::of(at(5e-9)).less_reach_floored(Reach::metres(1e-9))),
            true,
            "floored: in band at every candidate",
        ),
        (
            verdict_of(Margin::of(at(5e-9)).either_way(Some(Reach::metres(2e-9)))),
            true,
            "either way: in band at both ends",
        ),
        (
            verdict_of(Margin::of(at(-5e-9)).either_way(Some(Reach::metres(2e-9)))),
            true,
            "either way: the same, below",
        ),
        (
            verdict_of(Margin::of(at(5e-9)).either_way(Some(Reach::metres(2e-8)))),
            false,
            "either way: in band alone, and past it at a candidate",
        ),
        (
            verdict_of(Margin::of(at(1.2e-8)).either_way(Some(Reach::metres(5e-9)))),
            false,
            "either way: past the band alone",
        ),
        (
            verdict_of(Margin::of(at(1.2e-8)).within(Some(Reach::metres(5e-9)))),
            false,
            "within: the same of a distance",
        ),
        (
            verdict_of(Margin::levered_at(at(5e-9), fixture_lever(1.0))),
            false,
            "scale: a bound arm",
        ),
        (
            verdict_of(Margin::<Interval>::between(2e-9, 5e-9)),
            true,
            "a quantity between two bounds in one sliver",
        ),
        (
            verdict_of(Margin::<Interval>::between(-5e-9, 5e-9)),
            false,
            "between two bounds in two",
        ),
        (
            verdict_of(Margin::of(at(7e-9)).less_between(1e-9, 5e-9)),
            true,
            "less two bounds, in one sliver less either",
        ),
        (
            verdict_of(Margin::<Interval>::at_most(5e-9)),
            false,
            "at most: zero at its far end",
        ),
        (
            verdict_of(Margin::<Interval>::at_least(5e-9)),
            false,
            "at least: no far end",
        ),
    ] {
        assert_eq!(got, refused(terminal), "{what}");
    }
}

/// **A reach never calls final what its reading alone would
/// not be**: a reading at each edge of the band and an ulp either side,
/// under bounds whose difference rounds. Red where a sum that reaches an
/// edge reads inside it.
#[test]
fn a_reading_at_the_bands_edge_is_final_under_no_bound() {
    let mut finals = 0;
    for r in margins() {
        let alone = verdict_of(Margin::of(Interval::from_f64(r)));
        for b in (0..200).map(|i| f64::from(i) * 4.9e-11) {
            let under = verdict_of(Margin::of(Interval::from_f64(r)).less_reach(Reach::metres(b)));
            if under == "undecided(terminal true)" {
                assert_eq!(alone, under, "{r:e} less {b:e}");
                finals += 1;
            }
        }
    }
    assert!(finals > 20, "vacuous: {finals}");
}

/// **A reading in the band is in the band whatever a split does**
/// ([`Indeterminate::in_band`]): a ladder keeps a margin under a bound over
/// a box as it does at `f64`, though the refusal is not final. One that
/// straddles the band's edge, or was poisoned, is kept by neither.
#[test]
fn a_ladder_keeps_a_margin_in_band_under_a_bound_at_every_scalar() {
    fn read<T: Decide, A: MarginTerms>(m: Margin<T, A>) -> Indeterminate {
        k_stats::decide_reported(crate::test_support::StandIn::Reading, m, band())
            .unwrap_err()
            .erased()
    }
    let kept = |e: &Indeterminate| crate::ladder::in_band(e);
    assert!(
        kept(&read(Margin::of(5e-8).less_reach(Reach::metres(4.5e-8)))),
        "f64"
    );
    let at = Interval::from_f64;
    let boxed = read(Margin::of(at(5e-8)).less_reach(Reach::metres(4.5e-8)));
    assert!(
        kept(&boxed) && !boxed.terminal_sliver,
        "over a box: {boxed:?}"
    );
    let plain = read(Margin::of(at(5e-9)));
    assert!(kept(&plain) && plain.terminal_sliver, "no bound: {plain:?}");
    let straddle =
        read(Margin::of(Interval::from_bounds(4.6e-8, 6e-8)).less_reach(Reach::metres(4.5e-8)));
    assert!(!kept(&straddle), "{straddle:?}");
    assert!(!kept(&boxed.beside_unsettled()), "beside one unsettled");
}

/// **A question whose attempts end in the band ends in it**, final only
/// where each attempt's end is ([`k_stats::read_in_turn`]); one attempt
/// that straddles takes it out.
#[test]
fn a_question_is_in_band_where_each_of_its_attempts_is() {
    let bounded = || (Interval::from_f64(5e-8), 4.5e-8);
    let plain = || (Interval::from_f64(5e-9), 0.0);
    let straddle = || (Interval::from_bounds(5e-9, 5e-8), 0.0);
    for (attempts, last, inside) in [
        (vec![plain(), plain()], true, true),
        (vec![plain(), bounded()], false, true),
        (vec![bounded(), plain()], false, true),
        (vec![bounded(), straddle()], false, false),
        (vec![plain(), straddle()], false, false),
    ] {
        let what = format!("{attempts:?}");
        let read =
            k_stats::read_in_turn(crate::test_support::StandIn::Reading, attempts, |(r, b)| {
                Ok::<_, core::convert::Infallible>(
                    k_stats::decide(
                        crate::test_support::StandIn::Reading,
                        Margin::of(r).less_reach(Reach::metres(b)),
                        band(),
                    )
                    .map_err(|e| k_stats::Ended {
                        ending: k_stats::AttemptEnd::Undecided(e.erased()),
                        report: (),
                    }),
                )
            });
        let Ok(Err(k_stats::Unanswered::Escalated { escalation, .. })) = read else {
            panic!("{what}: an attempt decided")
        };
        assert_eq!(
            (escalation.terminal_sliver, escalation.in_band()),
            (last, inside),
            "{what}"
        );
    }
}

/// **The rule reads the door's enclosure at `Sym`**: a reading that is one
/// length at every member and wide as an interval is final where it is in
/// the band at every candidate, on each side and for one added.
#[test]
fn the_rule_reads_the_doors_enclosure_at_sym() {
    let read = |c: f64, b: f64| {
        let reach = Reach::metres(b.abs());
        let under = || {
            let at = Margin::of(settled(c));
            verdict_of(if b < 0.0 {
                at.plus_reach(reach)
            } else {
                at.less_reach(reach)
            })
        };
        with_session(budget(), under).0
    };
    for (c, b, last, what) in [
        (5e-9, 1e-9, true, "a reach less"),
        (3e-9, -1e-9, true, "a reach added"),
        (-3e-9, 1e-9, true, "below"),
        (9.5e-9, 1e-9, false, "past at a candidate"),
        (5e-8, 4.5e-8, false, "past at zero"),
        (5e-10, -4e-9, false, "zero at zero"),
    ] {
        assert_eq!(read(c, b), format!("undecided(terminal {last})"), "{what}");
    }
}

/// The word of the two-ended margin the door builds, one word at every
/// scalar.
macro_rules! ends_word {
    ($door:ident($($end:expr),*)) => {{
        let word = verdict_of(Margin::<f64>::$door($($end),*));
        let (sym, _) = with_session(budget(), || {
            verdict_of(Margin::<Sym<f64>>::$door($($end),*))
        });
        let (boxed, _) = with_session(budget(), || {
            verdict_of(Margin::<Sym<Interval>>::$door($($end),*))
        });
        for (scalar, at) in [
            ("Interval", verdict_of(Margin::<Interval>::$door($($end),*))),
            ("Dual", verdict_of(Margin::<Dual<f64>>::$door($($end),*))),
            ("Sym", sym),
            ("Sym<Interval>", boxed),
        ] {
            assert_eq!(at, word, "{} at {scalar}, against f64", stringify!($door));
        }
        word
    }};
}

const UNDECIDED: &str = "undecided(terminal false)";
const IS_ZERO: &str = "Zero proven false";
const IS_POSITIVE: &str = "Positive proven false";
const IS_NEGATIVE: &str = "Negative proven false";

/// **A bound answers only on the side that it bounds**, at every scalar:
/// an upper bound on a magnitude says `Zero` or nothing, a lower one
/// `Positive` or nothing, and two ends the sign they share. Red where a
/// bound past the band is told as its own sign.
#[test]
fn a_bound_answers_only_the_side_that_it_bounds() {
    for (x, most, least) in [
        (0.0, IS_ZERO, UNDECIDED),
        (-0.0, IS_ZERO, UNDECIDED),
        (ZERO, IS_ZERO, UNDECIDED),
        (ZERO.next_up(), UNDECIDED, UNDECIDED),
        (5e-9, UNDECIDED, UNDECIDED),
        (ESCALATE.next_down(), UNDECIDED, UNDECIDED),
        (ESCALATE, UNDECIDED, IS_POSITIVE),
        (1.0, UNDECIDED, IS_POSITIVE),
        (f64::MAX, UNDECIDED, IS_POSITIVE),
        // A magnitude bounded by a rounding error under zero is zero, and
        // one bounded far under it is no magnitude.
        (-1e-12, IS_ZERO, UNDECIDED),
        (-1.0, "invalid", UNDECIDED),
    ] {
        assert_eq!(ends_word!(at_most(x)), most, "at most {x:e}");
        assert_eq!(ends_word!(at_least(x)), least, "at least {x:e}");
    }
    assert_eq!(ends_word!(at_most(f64::INFINITY)), UNDECIDED);
    for ((lo, hi), want) in [
        ((-1e-10, 1e-10), IS_ZERO),
        ((0.5, 2.0), IS_POSITIVE),
        ((-2.0, -0.5), IS_NEGATIVE),
        ((0.0, 0.5), UNDECIDED),
        ((-0.5, 0.0), UNDECIDED),
        ((-0.5, 0.5), UNDECIDED),
        ((2e-9, 3e-9), "undecided(terminal true)"),
        ((-3e-9, -2e-9), "undecided(terminal true)"),
        ((2e-9, 0.5), UNDECIDED),
        ((f64::NEG_INFINITY, f64::INFINITY), UNDECIDED),
        ((0.5, -0.5), "invalid"),
    ] {
        let word = ends_word!(between(lo, hi));
        assert_eq!(word, want, "between {lo:e} and {hi:e}");
    }
}

/// **A two-ended decision leaves one record, and no sign that it did not
/// answer**: one verdict where it decides, and where it does not one
/// escalation over the ends as they stand. Red where each end is decided
/// through the funnel by itself.
#[test]
fn two_ends_leave_one_record_and_no_stray_sign() {
    fn read<T: Decide>(m: Margin<T, TwoEnds>) -> (Vec<Sign>, Vec<Indeterminate>) {
        let (_, frame) =
            k_stats::detached(|| k_stats::decide(AllowanceAsked::AllowanceRows, m, band()).is_ok());
        let r = frame.recorded();
        (
            r.verdicts.iter().map(|v| v.sign).collect(),
            r.escalations.iter().map(|e| e.source).collect(),
        )
    }
    fn rows<T: Decide>() {
        for (m, sign) in [
            (Margin::<T>::at_most(1e-10), Sign::Zero),
            (Margin::at_least(1.0), Sign::Positive),
            (Margin::between(-2.0, -1.0), Sign::Negative),
            (Margin::of(T::one()).less_between(0.25, 0.5), Sign::Positive),
            (Margin::of(T::one()).less_between(2.0, 3.0), Sign::Negative),
        ] {
            let (signs, undecided) = read(m);
            assert_eq!(signs, [sign], "{m:?}");
            assert!(undecided.is_empty(), "{m:?}: {undecided:?}");
        }
        for (m, lo, hi) in [
            (Margin::<T>::at_most(1.0), 0.0, 1.0),
            (Margin::at_most(f64::INFINITY), 0.0, f64::INFINITY),
            (Margin::at_least(-1.0), -1.0, f64::INFINITY),
            (Margin::between(-1.0, 5e-9), -1.0, 5e-9),
            (Margin::of(T::one()).less_between(0.5, 1.5), -0.5, 0.5),
        ] {
            let (signs, undecided) = read(m);
            assert!(signs.is_empty(), "{m:?}: a stray {signs:?}");
            let [one] = undecided.as_slice() else {
                panic!("{m:?}: one escalation, not {undecided:?}")
            };
            assert_eq!(one.margin.ends(), Some((lo, hi)), "{m:?}");
            let boxed = T::WITNESS == crate::Witness::Exact;
            assert_eq!(one.margin.over_a_box(), boxed, "{m:?}: a box to split");
            assert!(!one.terminal_sliver && !one.in_band(), "{m:?}");
        }
    }
    rows::<f64>();
    rows::<Interval>();
    let ((), _) = with_session(budget(), rows::<Sym<Interval>>);
}

/// **A reading less two ends decides where the reading clears both**, and
/// a reading in band against either is undecided.
#[test]
fn a_reading_less_two_ends_decides_only_past_both() {
    fn rows<T: Decide>(at: impl Fn(f64) -> T) {
        for (r, (lo, hi), want) in [
            (1.0, (0.25, 0.5), IS_POSITIVE),
            (0.375, (0.25, 0.5), UNDECIDED),
            (0.0, (0.25, 0.5), IS_NEGATIVE),
            (0.25, (0.25, 0.25), IS_ZERO),
            (0.25, (0.25, 0.5), UNDECIDED),
            (0.5 + 5e-9, (0.25, 0.5), UNDECIDED),
            (0.375, (0.5, 0.25), "invalid"),
        ] {
            let word = verdict_of(Margin::of(at(r)).less_between(lo, hi));
            assert_eq!(word, want, "{r:e} less [{lo:e}, {hi:e}]");
        }
    }
    rows::<f64>(|x| x);
    rows::<Interval>(Interval::from_f64);
    let ((), _) = with_session(budget(), || rows::<Sym<Interval>>(Sym::from_f64));
}

/// **An upper bound that was computed keeps a proof of its zero, and shows
/// nothing past the band**: undecided from zero to its own upper end, and
/// never final. A negative one bounds no magnitude.
#[test]
fn a_computed_upper_bound_keeps_its_zero_and_shows_no_miss() {
    fn read<T: Decide>(x: T) -> Result<Decided, Indeterminate> {
        k_stats::decide_reported(
            AllowanceAsked::AllowanceRows,
            Margin::held(Held::read(x)).upper_bound(),
            band(),
        )
        .map_err(|e| e.erased())
    }
    for x in [2e-9, 1.0] {
        let want = Some((0.0, x));
        assert_eq!(read(x).unwrap_err().margin.ends(), want, "f64 at {x:e}");
        let e = read(Interval::from_bounds(x, x)).unwrap_err();
        assert_eq!(e.margin.ends(), want, "Interval at {x:e}");
        assert!(!e.terminal_sliver && !e.in_band(), "{e:?}");
    }
    assert_eq!(word(read(1e-10)), IS_ZERO);
    assert_eq!(word(read(-1.0)), "invalid");
    assert_eq!(word(read(f64::NAN)), "invalid");
    let ((), _) = with_session(budget(), || {
        let x = Sym::<f64>::from_f64(0.3);
        assert_eq!(word(read(x - x)), "Zero proven true");
    });
}

/// **A `Zero` over two ends rests on the farther from zero**, whichever it
/// is, so the margin it reports is the most the quantity can be. Red where
/// it reports the nearer.
#[test]
fn a_zero_over_two_ends_reports_the_farther() {
    for (reading, want) in [(3e-10, 5e-10), (-3e-10, -5e-10)] {
        let read = k_stats::decide_reported(
            AllowanceAsked::AllowanceRows,
            Margin::of(reading).less_between(-2e-10, 2e-10),
            band(),
        )
        .map_err(|e| e.erased())
        .unwrap();
        assert_eq!(read.sign, Sign::Zero);
        let got = read.margin.diagnostic_f64_for_error_text().value().unwrap();
        assert!((got - want).abs() < 1e-24, "{got:e}, not {want:e}");
    }
}

/// **A lower bound that was computed is positive or open**: one past the
/// band is `Positive`, and any other is undecided over ends that reach up
/// without end, and never final. A reading that no bound went into keeps
/// every answer.
#[test]
fn a_computed_lower_bound_is_positive_or_open() {
    fn read<T: Decide>(x: Held<T>) -> Result<Decided, Indeterminate> {
        k_stats::decide_reported(
            AllowanceAsked::AllowanceRows,
            Margin::held(x).lower_bound(),
            band(),
        )
        .map_err(|e| e.erased())
    }
    fn rows<T: Decide>(at: impl Fn(f64) -> T) {
        assert_eq!(read(Held::<T>::bound(1.0)).unwrap().sign, Sign::Positive);
        for x in [5e-9, 0.0, -5e-9, -1.0] {
            let e = read(Held::<T>::bound(x)).unwrap_err();
            assert_eq!(e.margin.ends(), Some((x, f64::INFINITY)), "{x:e}");
            assert!(!e.terminal_sliver && !e.in_band(), "{e:?}");
        }
        assert!(
            read(Held::<T>::bound(f64::NAN))
                .unwrap_err()
                .margin
                .is_invalid()
        );
        for (x, want) in [
            (1.0, Sign::Positive),
            (0.0, Sign::Zero),
            (-1.0, Sign::Negative),
        ] {
            assert_eq!(read(Held::read(at(x))).unwrap().sign, want, "a reading {x}");
        }
        assert!(read(Held::read(at(5e-9))).is_err());
    }
    rows::<f64>(|x| x);
    rows::<Interval>(Interval::from_f64);
}

/// **A lower bound shows two things apart past the band, and nothing short of
/// it**: in the band, at zero and below it is one answer and no refusal, and
/// the record holds one verdict for all of them. A bound that is no number is
/// refused.
#[test]
fn a_floor_shows_apart_or_does_not() {
    fn rows<T: Decide>(at: impl Fn(f64) -> T) {
        let left = |x: f64, less: Option<f64>| {
            let bracket = k_stats::Bracket::open();
            let name = AllowanceAsked::AllowanceRows;
            let read = match less {
                None => k_stats::decide_apart(name, DistanceFloor::<T, _>::bound(x), band()),
                Some(e) => {
                    k_stats::decide_apart(name, DistanceFloor::of(at(x)).less(at(e)), band())
                }
            };
            let signs: Vec<Sign> = bracket.finish().verdicts.iter().map(|v| v.sign).collect();
            (read.map_err(|e| e.erased()), signs)
        };
        for (x, less, shown) in [
            (1.0, None, true),
            (5e-9, None, false),
            (0.0, None, false),
            (-5e-9, None, false),
            (-1.0, None, false),
            (3e-8, Some(1e-8), true),
            (1.5e-8, Some(1e-8), false),
            (1e-8, Some(1.0), false),
        ] {
            let (read, signs) = left(x, less);
            let read = read.unwrap();
            assert_eq!(
                matches!(read, k_stats::Apart::Shown(_)),
                shown,
                "{x} less {less:?}"
            );
            let said = if shown { Sign::Positive } else { Sign::Zero };
            assert_eq!(signs, [said], "{x} less {less:?}");
        }
        for less in [None, Some(0.0)] {
            let (read, signs) = left(f64::NAN, less);
            assert!(read.unwrap_err().margin.is_invalid());
            assert_eq!(signs, []);
        }
    }
    rows::<f64>(|x| x);
    rows::<Interval>(Interval::from_f64);
}

/// **A floor that shows nothing escalates for a reader that needs the distance
/// within ε, where it lies past ε and nowhere else**: the escalation is the
/// floor's own, on the record, in band, and final only where a certifying
/// scalar holds the floor.
#[test]
fn a_short_floor_past_zero_escalates_on_itself() {
    fn rows<T: Decide>() {
        for (x, open) in [(5e-9, true), (1e-9, false), (0.0, false), (-5e-9, false)] {
            let bracket = k_stats::Bracket::open();
            let floor = DistanceFloor::<T, _>::bound(x);
            let read = k_stats::decide_apart(AllowanceAsked::AllowanceRows, floor, band());
            let Ok(k_stats::Apart::NotShown(short)) = read else {
                panic!("{x}: {read:?}");
            };
            let cause = short.escalate_past_zero();
            let recorded = bracket.finish().escalations.len();
            assert_eq!(
                (cause.is_some(), recorded),
                (open, usize::from(open)),
                "{x}"
            );
            assert!(
                cause.is_none_or(|c| c.in_band() && !c.terminal_sliver),
                "{x}"
            );
        }
        let held = DistanceFloor::of(T::from_f64(5e-9));
        let read = k_stats::decide_apart(AllowanceAsked::AllowanceRows, held, band());
        let Ok(k_stats::Apart::NotShown(short)) = read else {
            panic!("{read:?}");
        };
        let cause = short.escalate_past_zero().unwrap();
        assert!(cause.in_band());
        let certifies = T::WITNESS == crate::real::Witness::Exact;
        assert_eq!(cause.terminal_sliver, certifies);
    }
    rows::<f64>();
    rows::<Interval>();
}

/// **Over a box, a lower bound is undecided only across the band's far
/// edge**: a smaller box may decide it, so the refusal is not final. Short of
/// that edge at every member it is not shown, however far below zero it runs,
/// where a length that runs so far below is no answer of
/// [`k_stats::decide_past`]'s.
#[test]
fn a_floor_over_a_box_is_undecided_only_across_the_far_edge() {
    let read = |lo: f64, hi: f64| {
        let floor = DistanceFloor::of(Interval::from_bounds(lo, hi));
        k_stats::decide_apart(AllowanceAsked::AllowanceRows, floor, band()).map_err(|e| e.erased())
    };
    for (lo, hi) in [(2e-9, 9e-9), (-1e-9, 9e-9), (-1.0, 9e-9), (-1.0, -0.5)] {
        assert!(
            matches!(read(lo, hi), Ok(k_stats::Apart::NotShown(_))),
            "[{lo}, {hi}]"
        );
    }
    assert!(matches!(read(1e-7, 1.0), Ok(k_stats::Apart::Shown(_))));
    for (lo, hi) in [(5e-9, 1e-7), (-1.0, 1.0)] {
        let open = read(lo, hi).unwrap_err();
        assert!(
            !open.terminal_sliver && !open.margin.is_invalid(),
            "[{lo}, {hi}]"
        );
    }
}

/// **A distance held from above and measured below is one decision**: the
/// bound shows zero and the measurement is not taken; or the measurement
/// shows the miss, with no escalation of the bound beside it; or the two
/// ends are told, final where they lie in one sliver. Red where the bound
/// is decided by itself first.
#[test]
fn a_measured_distance_answers_where_its_bound_does_not() {
    fn rows<T: Decide>(at: impl Fn(f64) -> T) {
        for (bound, point, want, taken) in [
            (1e-10, 1.0, IS_ZERO, false),
            (1.0, 0.5, IS_POSITIVE, true),
            (1.0, 0.0, UNDECIDED, true),
            (1.0, 5e-9, UNDECIDED, true),
            (6e-9, 5e-9, "undecided(terminal true)", true),
            (1.0, f64::NAN, UNDECIDED, true),
            (f64::NAN, 0.5, IS_POSITIVE, true),
            (f64::NAN, 0.0, "invalid", true),
        ] {
            let mut asked = false;
            let (read, run) = k_stats::detached(|| {
                k_stats::decide_measured(
                    AllowanceAsked::AllowanceRows,
                    Margin::held(Held::read(at(bound))).upper_bound(),
                    || {
                        asked = true;
                        at(point).without_tangent()
                    },
                    band(),
                )
                .map_err(|e| e.erased())
            });
            let what = format!("at most {bound:e}, {point:e} measured");
            assert_eq!(word(read), want, "{what}");
            assert_eq!(asked, taken, "{what}");
            let r = run.recorded();
            let left = (r.verdicts.len(), r.escalations.len());
            let one = if read.is_ok() { (1, 0) } else { (0, 1) };
            assert_eq!(left, one, "{what}: one record");
            if let Err(e) = read
                && let Some((lo, hi)) = e.margin.ends()
            {
                let least = if point.is_nan() { 0.0 } else { point };
                assert_eq!((lo, hi), (least, bound), "{what}: its two ends");
            }
        }
    }
    rows::<f64>(|x| x);
    rows::<Interval>(Interval::from_f64);
}
