//! **A length asked whether it lies past the band** (`k_stats::decide_past`,
//! DESIGN `[verdicts]`): the rule written out over a length's ends, held at
//! `f64`, `Interval`, the dual over it and the symbolic scalar, and what one
//! reading leaves on the record.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{BandSide, Bracket, decide, decide_past, decide_past_between};
use geom_core::sym::{ParamSymbol, with_session};
use geom_core::{Band, Dual, Held, Interval, Margin, MarginDiag, Real, Sign, Sym, Tol};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
        Length,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance has a linear band")
}

/// The lengths that matter: zero, each band edge and its neighbours, the
/// sliver band's middle, lengths far past it, and one an enclosure rounds
/// below zero.
fn ends(band: Band) -> Vec<f64> {
    let (z, k) = (band.zero(), band.escalate());
    let mut out = vec![-3.0 * z, 0.0, 0.5 * z, 3.0 * z, 4.0 * k, 1.0, f64::INFINITY];
    for edge in [z, k] {
        out.extend([edge.next_down(), edge, edge.next_up()]);
    }
    out.sort_by(f64::total_cmp);
    out
}

/// `Some(true)` past the band, `Some(false)` within it, `None` undecided.
fn says<E>(read: Result<BandSide, E>) -> Option<bool> {
    read.ok().map(|placed| placed == BandSide::Past)
}

fn rule((lo, hi): (f64, f64), band: Band) -> Option<bool> {
    match (lo >= band.escalate(), hi < band.escalate()) {
        (true, _) => Some(true),
        (_, true) => Some(false),
        _ => None,
    }
}

/// **The one undecided length is one across the band's escalation**, and a
/// split may decide it: at every end that matters, at every scalar.
#[test]
fn only_a_length_across_the_bands_edge_is_undecided() {
    let band = band();
    let budget = crate::m10_10_r2_probes::shipped_budget();
    for &lo in &ends(band) {
        for &hi in &ends(band) {
            if lo > hi || (lo.is_infinite() && lo == hi) {
                continue;
            }
            let at = format!("[{lo:e}, {hi:e}]");
            let boxed = Interval::from_bounds(lo, hi);
            let one = decide_past(Asked::Length, Margin::of(boxed), band);
            assert!(
                one.as_ref().is_ok() || !one.as_ref().unwrap_err().source().terminal_sliver,
                "{at}: a split may decide it"
            );
            let want = rule((lo, hi), band);
            assert_eq!(says(one), want, "{at}");
            let dual = decide_past(Asked::Length, Margin::of(Dual::variable(boxed)), band);
            assert_eq!(says(dual), want, "{at}: its dual");
            if lo == hi {
                let point = decide_past(Asked::Length, Margin::of(lo), band);
                assert_eq!(says(point), want, "{at}: at f64");
            }
            if hi.is_finite() && lo < hi {
                let (sym, _) = with_session(budget, || {
                    decide_past(Asked::Length, Margin::of(over(lo, hi)), band)
                });
                assert_eq!(says(sym), want, "{at}: at the symbolic scalar");
            }
        }
    }
    let poisoned = decide_past(Asked::Length, Margin::of(f64::NAN), band);
    assert_eq!(says(poisoned), None, "a poisoned length");
}

fn over(lo: f64, hi: f64) -> Sym<Interval> {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id("w")),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

/// **The length is read on its expression too**: `2w − w` over
/// `w ∈ [0, 9ε]` has a value that reaches 18 ε, across the band's edge,
/// and an expression that stops at 9 ε, within it.
#[test]
fn a_length_is_read_on_its_expression() {
    let band = band();
    let budget = crate::m10_10_r2_probes::shipped_budget();
    let read = |reach: f64| {
        with_session(budget, || {
            let w = over(0.0, reach * band.escalate());
            decide_past(Asked::Length, Margin::of(w * Sym::from_f64(2.0) - w), band)
        })
        .0
    };
    assert_eq!(says(read(0.9)), Some(false));
    assert_eq!(says(read(1.1)), None);
}

/// **A length within the band leaves one verdict and no escalation, and
/// its sign's escalation only where the reader stops on it**: then the one
/// [`decide`] gives, its flag for a final sliver included. A zero has none
/// to leave.
#[test]
fn a_length_within_the_band_leaves_its_signs_escalation_only_where_a_reader_rests_on_it() {
    let band = band();
    let z = band.zero();
    for (lo, hi) in [(0.0, 0.5), (0.5, 5.0), (2.0, 5.0), (3.0, 3.0)] {
        let at = format!("{lo} ε to {hi} ε");
        let length = Interval::from_bounds(lo * z, hi * z);
        let frame = Bracket::open();
        let Ok(BandSide::Within(within)) = decide_past(Asked::Length, Margin::of(length), band)
        else {
            panic!("{at}: within the band");
        };
        let read = frame.finish();
        let signs: Vec<_> = read
            .verdicts
            .iter()
            .map(|v| (v.predicate, v.sign))
            .collect();
        assert_eq!(signs, [(Asked::Length.erased(), Sign::Zero)], "{at}");
        assert!(read.escalations.is_empty(), "{at}");

        let sign = decide(Asked::Length, Margin::of(length), band);
        assert_eq!(within.is_zero(), sign.is_ok(), "{at}");
        let frame = Bracket::open();
        let left = within.escalate();
        let logged: Vec<_> = frame
            .finish()
            .escalations
            .iter()
            .map(|e| e.source)
            .collect();
        assert_eq!(left, sign.err().map(geom_core::Escalation::erased), "{at}");
        assert_eq!(logged, Vec::from_iter(left), "{at}");
    }
    let point = decide_past(Asked::Length, Margin::of(3.0 * z), band);
    let Ok(BandSide::Within(within)) = point else {
        panic!("3 ε at f64 is within the band");
    };
    let sign = decide(Asked::Length, Margin::of(3.0 * z), band).unwrap_err();
    assert_eq!(within.escalate(), Some(sign.erased()));
}

/// **A length between a floor and an upper bound is within the band by the
/// upper one, past it by the floor, and else undecided over the two**
/// (`k_stats::decide_past_between`), each bound over a box of its own, and
/// one record of it either way. Red where a loose floor leaves an escalation
/// beside a length the upper bound places, and where either bound is read
/// for what it cannot show.
#[test]
fn a_length_between_two_bounds_is_placed_by_the_one_that_shows_it() {
    let band = band();
    let (z, k) = (band.zero(), band.escalate());
    let ends = [0.0, 0.5 * z, 3.0 * z, k.next_down(), k, 2.0 * k, 1.0];
    for &lo in &ends {
        for &loose in &ends {
            for &least in &ends {
                for &hi in &ends {
                    // The floor's box is `[lo, loose]`, the upper bound's
                    // `[least, hi]`, and some member has them in order.
                    if lo > loose || least > hi || lo > hi {
                        continue;
                    }
                    let want = if hi < k {
                        Some(false)
                    } else {
                        (lo >= k).then_some(true)
                    };
                    let at = format!("[{lo:e}, {loose:e}] to [{least:e}, {hi:e}]");
                    let frame = Bracket::open();
                    let read = decide_past_between(
                        Asked::Length,
                        Interval::from_bounds(lo, loose),
                        Margin::held(Held::bound_read(Interval::from_bounds(least, hi)))
                            .upper_bound(),
                        band,
                    );
                    let left = frame.finish();
                    assert_eq!(says(read), want, "{at}");
                    let open = usize::from(want.is_none());
                    assert_eq!(left.verdicts.len(), 1 - open, "{at}");
                    assert_eq!(left.escalations.len(), open, "{at}");
                    if let Some(e) = left.escalations.first() {
                        assert_eq!(e.source.margin, MarginDiag::enclosure(lo, hi), "{at}");
                        assert!(!e.source.terminal_sliver, "{at}: a split may decide it");
                    }
                }
            }
            if lo <= loose {
                let upper = Margin::held(Held::bound_read(loose)).upper_bound();
                let point = decide_past_between(Asked::Length, lo, upper, band);
                let want = if loose < k {
                    Some(false)
                } else {
                    (lo >= k).then_some(true)
                };
                assert_eq!(says(point), want, "{lo:e} to {loose:e}");
            }
        }
    }
    let upper = |x: f64| Margin::held(Held::bound_read(x)).upper_bound();
    let poisoned = decide_past_between(Asked::Length, f64::NAN, upper(0.5 * z), band);
    assert_eq!(says(poisoned), Some(false), "a floor that says nothing");
    let poisoned = decide_past_between(Asked::Length, 2.0 * k, upper(f64::NAN), band);
    assert_eq!(
        says(poisoned),
        Some(true),
        "an upper bound that says nothing"
    );
}
