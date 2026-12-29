//! The door's own rows: what it admits and refuses at the scalars that
//! certify, on a residual written out by hand.

#![allow(clippy::expect_used)]

use super::{
    Checked, Reach, Room, Unadmitted, decide_admit, decide_lengthened, decide_reaching,
    decide_reaching_signed,
};
use crate::k_stats::{Kept, decide_bound_reaching};
use crate::real::Real as _;
use crate::test_support::RawEnds as _;
use crate::test_support::{Stated, enclosure};
use crate::{Band, Decide, ErrorTextReading, Indeterminate, Interval, Margin, Sign, Tol};

crate::decisions! {
    /// What this file's rows decide.
    enum SolvedAsked {
        SolvedRow,
    }
}

fn budget() -> crate::sym::SymBudget {
    crate::sym::SymBudget {
        max_terms: 512,
        max_degree: 32,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

/// An enclosure about `0.25` of length `along`.
fn held(along: f64) -> Stated {
    enclosure((0.2, 0.3), along)
}

/// The residual of `t` against the root `root`, widened by `spread`
/// on each side: the gap a family of carriers reads at one parameter
/// (`f64` holds no hull, so its rows pass no spread).
fn residual_about<T: crate::SpanLocate>(root: f64, spread: f64) -> impl FnOnce(T) -> Checked<T, T> {
    move |t: T| {
        let off = t - T::from_f64(root);
        let widened = if spread == 0.0 {
            off
        } else {
            off + T::from_f64(-spread).enclosure_hull(T::from_f64(spread))
        };
        Checked {
            residual: Margin::of(widened),
            witness: off,
        }
    }
}

#[test]
fn a_candidate_on_its_root_is_admitted_with_what_its_residual_read() {
    let (admitted, witness) = decide_admit::<f64, f64>(
        SolvedAsked::SolvedRow,
        0.25,
        &held(3e-7),
        band(),
        residual_about(0.25, 0.0),
    )
    .expect("a candidate on its root");
    let (value, bound) = admitted.into_parts();
    assert_eq!(
        (value, witness),
        (0.25, 0.0),
        "the candidate is the admitted value and the residual's witness rides with it"
    );
    assert_eq!(
        (bound.across(), bound.along()),
        (band().zero(), Some(Reach::metres(3e-7))),
        "the bound is the band's zero across and the enclosure's length along"
    );
}

/// An enclosure that bounds nothing admits nothing, whatever the
/// residual reads: a value with no bound has no reader that decides for
/// every candidate.
#[test]
fn an_enclosure_that_bounds_nothing_admits_nothing() {
    let unbounded = [
        enclosure((0.2, 0.3), f64::NAN),
        enclosure((0.2, 0.3), f64::INFINITY),
        enclosure((0.2, 0.3), -1.0),
        enclosure((f64::NAN, 0.3), 0.1),
        enclosure((0.3, 0.2), 0.1),
    ];
    for held in unbounded {
        let refused = decide_admit::<f64, f64>(
            SolvedAsked::SolvedRow,
            0.25,
            &held,
            band(),
            residual_about(0.25, 0.0),
        );
        assert!(
            matches!(
                refused,
                Err(Unadmitted::Unbounded { row, .. }) if row == SolvedAsked::SolvedRow.erased()
            ),
            "{held:?}: {refused:?}"
        );
    }
}

/// **No candidate outside the enclosure is admitted, however its
/// residual reads**, and one at either end of it is. The residual here
/// reads zero everywhere, so only the enclosure refuses.
///
/// Mutants: the door widening the enclosure by the band's zero, or
/// skipping its containment test, admit the parameters beside it.
#[test]
fn a_candidate_outside_the_enclosure_is_refused_and_its_ends_are_admitted() {
    let (lo, hi) = (0.25, 0.25 + 1e-12);
    let held = enclosure((lo, hi), 1e-12);
    let anywhere = |t: f64| Checked {
        residual: Margin::of(0.0 * t),
        witness: (),
    };
    for t in [lo, hi] {
        let got = decide_admit::<f64, ()>(SolvedAsked::SolvedRow, t, &held, band(), anywhere);
        assert!(got.is_ok(), "{t}, an end of the enclosure: {got:?}");
    }
    let zero = band().zero();
    for t in [lo.next_down(), hi.next_up(), lo - zero, hi + zero] {
        let got = decide_admit::<f64, ()>(SolvedAsked::SolvedRow, t, &held, band(), anywhere);
        assert_eq!(
            got,
            Err(Unadmitted::Outside {
                row: SolvedAsked::SolvedRow.erased(),
                candidate: t,
                over: (lo, hi),
            }),
            "{t}, outside [{lo}, {hi}], is no candidate"
        );
    }
}

/// A distance decided with a reach is the answer at every point within
/// the reach of the one it was read at: past the band only where the
/// nearest such point is, zero only where the farthest is, and the
/// band's escalation between, a straddle where each end decided.
#[test]
fn a_distance_is_decided_for_every_candidate_within_the_reach() {
    let (zero, escalate) = (band().zero(), band().escalate());
    let read = |length: f64, reach: f64| {
        let reach = Some(Reach::metres(reach));
        decide_reaching(SolvedAsked::SolvedRow, Margin::of(length), reach, band())
    };
    assert_eq!(read(3.0 * escalate, escalate).ok(), Some(Sign::Positive));
    assert_eq!(read(0.25 * zero, 0.5 * zero).ok(), Some(Sign::Zero));
    let straddle = read(0.25 * zero, 2.0 * escalate);
    assert!(
        matches!(straddle, Err(d) if d.predicate == SolvedAsked::SolvedRow.erased()),
        "on at the point, past the band at the reach: {straddle:?}"
    );
    let near = read(1.5 * escalate, escalate);
    assert!(
        matches!(near, Err(d) if d.predicate == SolvedAsked::SolvedRow.erased()),
        "past the band at the point, in its gap at the nearest candidate: {near:?}"
    );
}

/// **A distance lengthened by a reach is past the band only where the
/// nearest candidate is**, with one record for the one question: a reading
/// whose far end alone is past is undecided, and with no reach it is read
/// at its point. Red where the far end's sign is the answer.
#[test]
fn a_lengthened_distance_is_past_only_at_the_nearest_candidate() {
    let (zero, escalate) = (band().zero(), band().escalate());
    let read = |length: f64, reach: Option<f64>| {
        let reach = reach.map(Reach::metres);
        let (got, run) = crate::k_stats::detached(|| {
            decide_lengthened(SolvedAsked::SolvedRow, Margin::of(length), reach, band())
                .map(|d| d.sign)
                .map_err(|e| e.erased())
        });
        let r = run.recorded();
        assert_eq!(r.verdicts.len() + r.escalations.len(), 1, "one record");
        got
    };
    assert_eq!(read(0.25 * zero, Some(0.5 * zero)), Ok(Sign::Zero));
    assert_eq!(read(3.0 * escalate, Some(escalate)), Ok(Sign::Positive));
    assert!(read(0.25 * zero, Some(2.0 * escalate)).is_err());
    assert!(read(1.5 * escalate, Some(escalate)).is_err());
    assert_eq!(read(1.5 * escalate, None), Ok(Sign::Positive));
}

/// **An undecided distance is said from zero up**, however far its reach
/// passes it: no candidate stands at a negative distance. Red where the
/// nearer end is the length less the reach unfloored.
#[test]
fn an_undecided_distance_is_never_said_to_be_negative() {
    fn rows<T: Decide>(at: impl Fn(f64) -> T) {
        let escalate = band().escalate();
        for (length, reach, nearest) in [
            (0.25 * escalate, 3.0 * escalate, 0.0),
            (0.0, 3.0 * escalate, 0.0),
            (1.5 * escalate, escalate, 0.5 * escalate),
        ] {
            let refused = decide_lengthened(
                SolvedAsked::SolvedRow,
                Margin::of(at(length)),
                Some(Reach::metres(reach)),
                band(),
            )
            .map(|d| d.sign)
            .map_err(|e| e.erased())
            .expect_err("the candidates do not agree");
            println!("{refused}");
            let ErrorTextReading::Enclosure { lo, hi } =
                refused.margin.diagnostic_f64_for_error_text()
            else {
                unreachable!("two ends: {refused:?}");
            };
            assert!(
                (lo - nearest).abs() <= 1e-6 * escalate && lo >= 0.0,
                "{length:e} within {reach:e}: said from {lo:e}"
            );
            assert!((hi - (length + reach)).abs() <= 1e-6 * escalate, "{hi:e}");
        }
    }
    rows::<f64>(|x| x);
    rows::<Interval>(Interval::from_f64);
}

/// **A signed length is decided where both bounds agree**: a sign at
/// both, `Zero` at both, and a straddle for a `Zero` against a sign or
/// for opposite signs, at `f64` and at `Interval`; with no reach it is
/// read once, as a plain decision.
#[test]
fn a_signed_length_is_decided_where_both_bounds_agree() {
    let (zero, escalate) = (band().zero(), band().escalate());
    let at = |value: f64, reach: Option<f64>| {
        let reach = reach.map(Reach::metres);
        let f = decide_reaching_signed(SolvedAsked::SolvedRow, value, reach, band());
        let i = decide_reaching_signed(
            SolvedAsked::SolvedRow,
            Interval::from_bounds(value, value),
            reach,
            band(),
        );
        (f, i)
    };
    let both = |label: &str, value: f64, reach: Option<f64>, want: Result<Sign, bool>| {
        let (f, i) = at(value, reach);
        for (lane, got) in [("f64", f), ("Interval", i)] {
            let read = match got {
                Ok(sign) => Ok(sign),
                Err(d) => {
                    assert_eq!(
                        d.predicate,
                        SolvedAsked::SolvedRow.erased(),
                        "{label}, {lane}"
                    );
                    Err(d.encloses_a_zero())
                }
            };
            assert_eq!(read, want, "{label}, {lane}: {got:?}");
        }
    };
    both(
        "clear ahead",
        3.0 * escalate,
        Some(escalate),
        Ok(Sign::Positive),
    );
    both(
        "clear behind",
        -3.0 * escalate,
        Some(escalate),
        Ok(Sign::Negative),
    );
    both(
        "zero at both",
        0.25 * zero,
        Some(0.5 * zero),
        Ok(Sign::Zero),
    );
    both(
        "zero against a sign",
        2.0 * escalate + 0.5 * zero,
        Some(2.0 * escalate),
        Err(true),
    );
    both(
        "opposite signs",
        0.5 * escalate,
        Some(5.0 * escalate),
        Err(true),
    );
    both(
        "a bound in band",
        1.5 * escalate,
        Some(escalate),
        Err(false),
    );
    both(
        "no reach, read once",
        -3.0 * escalate,
        None,
        Ok(Sign::Negative),
    );
}

/// **A bound in band beside a sign across zero is the straddle**, at
/// two bands: a value `2e-5 − 5e-9` with a reach of `2e-5` reads its
/// lower bound `−5e-9`, in the gap of `(1e-9, 1e-8)` and decided at
/// `(1e-12, 1e-11)`, and its upper `4e-5`; no tighter tolerance decides
/// the two alike, so both bands refuse over ends that hold a zero
/// ([`Indeterminate::encloses_a_zero`]: the band's zero, and not the
/// number 0 alone). A bound in band beside one on its
/// own side of zero holds none. Red where the first bound in band is the
/// refusal.
#[test]
fn a_bound_in_band_across_zero_from_the_other_is_the_straddle() {
    let wide = Band::new(1e-9, 1e-8).expect("a band");
    for band in [wide, Band::new(1e-12, 1e-11).expect("a band")] {
        let reach = Some(Reach::metres(2e-5));
        let got = decide_reaching_signed(SolvedAsked::SolvedRow, 2e-5 - 5e-9, reach, band);
        assert!(
            matches!(got, Err(d) if d.encloses_a_zero() && d.predicate == SolvedAsked::SolvedRow.erased()),
            "band {band:?}: {got:?}"
        );
    }
    let reach = Some(Reach::metres(4e-9));
    let near = decide_reaching_signed(SolvedAsked::SolvedRow, 1e-8, reach, wide);
    assert!(matches!(near, Err(d) if !d.encloses_a_zero()), "{near:?}");
}

#[test]
fn a_candidate_off_its_root_is_refused_off_by_its_row() {
    let refused = decide_admit::<f64, f64>(
        SolvedAsked::SolvedRow,
        0.25,
        &held(0.0),
        band(),
        residual_about(0.5, 0.0),
    );
    assert_eq!(
        refused,
        Err(Unadmitted::Off {
            row: SolvedAsked::SolvedRow.erased(),
            candidate: 0.25,
        }),
        "a residual definitely past the band refuses, naming the check and the candidate"
    );
}

#[test]
fn at_interval_one_point_is_admitted_only_where_every_member_reads_on() {
    let zero = band().zero();
    let narrow = decide_admit::<Interval, Interval>(
        SolvedAsked::SolvedRow,
        0.25,
        &held(0.0),
        band(),
        residual_about(0.25, 0.25 * zero),
    );
    assert!(
        matches!(narrow.map(|(a, _)| a.into_parts().0), Ok(t) if t.lo() == 0.25 && t.hi() == 0.25),
        "a family whose members all read on at the candidate admits the candidate as one point: {narrow:?}"
    );
    let wide = decide_admit::<Interval, Interval>(
        SolvedAsked::SolvedRow,
        0.25,
        &held(0.0),
        band(),
        residual_about(0.25, 1.0),
    );
    assert!(
        matches!(wide, Err(Unadmitted::Undecided(_))),
        "a family whose residual at the candidate reaches past the band refuses at the door: {wide:?}"
    );
}

/// The band is the one the door decides against, not a looser one: a
/// family spread three times the band's zero about the candidate reads
/// in the escalation and refuses, where a band ten times wider would
/// admit it.
#[test]
fn at_interval_a_family_spread_past_the_bands_zero_refuses_by_its_row() {
    let zero = band().zero();
    assert!(
        3.0 * zero < band().escalate(),
        "the spread sits inside the escalation"
    );
    let spread = decide_admit::<Interval, Interval>(
        SolvedAsked::SolvedRow,
        0.25,
        &held(0.0),
        band(),
        residual_about(0.25, 3.0 * zero),
    );
    assert!(
        matches!(spread, Err(Unadmitted::Undecided(d)) if d.predicate == SolvedAsked::SolvedRow.erased()),
        "a family spread 3·zero about the candidate refuses at the door, named: {spread:?}"
    );
}

/// Whether each reading of `length` under `reach` refuses, and as final:
/// `None` where it decides.
fn finality(length: f64, reach: Option<f64>, band: Band) -> [Option<bool>; 3] {
    let reach = reach.map(Reach::metres);
    let at = Interval::from_bounds(length, length);
    let row = SolvedAsked::SolvedRow;
    [
        decide_reaching(row, Margin::of(at), reach, band)
            .err()
            .map(|d| d.terminal_sliver),
        decide_lengthened(row, Margin::of(at), reach, band)
            .err()
            .map(|d| d.erased().terminal_sliver),
        decide_reaching_signed(row, at, reach, band)
            .err()
            .map(|d| d.terminal_sliver),
    ]
}

/// **A refusal under a reach is final only where every length within it is in
/// the band** (ERROR-DESIGN E6): a smaller box has a smaller reach, down to
/// none, and draws its length anew, up to the reach from this one. At
/// ε = 1 nm and `K·ε` = 10 nm:
///
/// - 13.1 nm under a reach of 10 nm reads 3.1 nm at its nearest, and is
///   past the band alone: not final;
/// - 0.5 nm under a reach of 4 nm reads 4.5 nm at its farthest, and is zero
///   alone: not final;
/// - 9.8 nm under a reach of 1.9 nm is in the band alone, and a smaller box
///   may draw it past: not final;
/// - 5 nm under a reach of 1 nm, or under none, is in the band wherever it
///   is drawn: final.
///
/// Red where a reach is entered as a value and the margin closes on their
/// difference (the first two read final), where a reach's refusal is never
/// final (the fourth), and where the place is taken to stay (the third).
#[test]
fn a_refusal_under_a_reach_is_final_only_where_every_length_in_it_is_in_the_band() {
    let band = Band::new(1e-9, 1e-8).expect("a band");
    assert_eq!(finality(1.31e-8, Some(1e-8), band), [Some(false); 3]);
    assert_eq!(finality(5e-10, Some(4e-9), band), [Some(false); 3]);
    assert_eq!(finality(5e-9, Some(1e-9), band), [Some(true); 3]);
    assert_eq!(finality(5e-9, None, band), [Some(true); 3]);
    assert_eq!(finality(9.8e-9, Some(1.9e-9), band), [Some(false); 3]);
    assert_eq!(finality(2e-9, Some(5e-9), band), [Some(false); 3]);
    // Below zero, the signed reading's mirror.
    assert_eq!(finality(-1.31e-8, Some(1e-8), band)[2], Some(false));
    assert_eq!(finality(-5e-9, Some(1e-9), band)[2], Some(true));
}

/// **A place with no other candidate is not one with a reach of zero**: at
/// `Sym` a length that is zero as a form is proved zero with none, and
/// under a reach of zero it only measures zero. Red where an absent reach is
/// read as a bound of zero.
#[test]
fn an_absent_reach_proves_a_zero_and_a_reach_of_zero_does_not() {
    use crate::sym::{Sym, with_session};
    let ((none, zero), _) = with_session(budget(), || {
        let x = Sym::<f64>::param(crate::sym::ParamSymbol::new(1), 0.75);
        let read = |reach| {
            decide_lengthened(SolvedAsked::SolvedRow, Margin::of(x - x), reach, band())
                .map(|d| (d.sign, d.margin.marked_proven()))
                .ok()
        };
        (read(None), read(Some(Reach::metres(0.0))))
    });
    assert_eq!(none, Some((Sign::Zero, true)));
    assert_eq!(zero, Some((Sign::Zero, false)));
}

/// **A zero that only a retry's form shows is no answer under a reach**: over
/// a box, `|X|·|X|·|X|·|X|` spelled two ways, `X` a product of six factors
/// `1 − wᵢ`, is zero where the rule that opens `|X|²` is shut
/// ([`SymRetry`](crate::sym::SymRetry)). Read alone it is proved zero. A reach
/// of zero is a bound, so no identity is asked and no retry made, and the
/// forms that the read door encloses are as wide as the box: undecided. Red
/// where an absent reach is read as a reach of zero. The two agree on a
/// length that the first attempt's forms show zero
/// ([`an_absent_reach_proves_a_zero_and_a_reach_of_zero_does_not`]), but for
/// the proof.
#[test]
fn a_zero_that_only_a_retry_shows_is_no_answer_under_a_reach() {
    use crate::sym::{ParamSymbol, Sym, SymRetry, SymRules, with_session_retry};
    type Boxed = Sym<Interval>;
    // The square of `X` fits, and its fourth power does not.
    let budget = crate::sym::SymBudget {
        max_terms: 1024,
        max_degree: 32,
    };
    let read = |retry: SymRetry, reach: Option<Reach>| {
        with_session_retry(budget, SymRules::shipped(), retry, || {
            let over = |i: u64, mid: f64, half: f64| {
                let (lo, hi) = (mid - half, mid + half);
                Boxed::param_over(ParamSymbol::new(i), Interval::from_bounds(lo, hi), lo, hi)
            };
            // One factor holds zero, so no rule reads the product's sign.
            let factor = |i| Boxed::one() - over(i, if i == 1 { 1.0 } else { -1.0 }, 0.25);
            let x = (1..=6).fold(Boxed::one(), |x, i| x * factor(i));
            let z = over(7, 0.3, 0.05).powi(2) + Boxed::one();
            let a = || x.abs();
            let off = z.abs() * ((a() * a()) * (a() * a())) - z * (((a() * a()) * a()) * a());
            decide_lengthened(SolvedAsked::SolvedRow, Margin::of(off.abs()), reach, band())
                .map(|d| (d.sign, d.margin.marked_proven()))
                .ok()
        })
        .0
    };
    let retried = SymRetry::kept_atom();
    assert_eq!(read(retried, None), Some((Sign::Zero, true)));
    assert_eq!(read(retried, Some(Reach::metres(0.0))), None);
    assert_eq!(read(SymRetry::none(), None), None, "no first form shows it");
}

/// **A reach combines from above, and one that bounds nothing stays so**:
/// a sum is no less than the real one, and one that is no bound (negative,
/// infinite, no number) reads no sign, alone or combined. Red with the sum
/// rounded to nearest, a reach's with a reach or with a room.
#[test]
fn a_reach_combines_from_above_and_no_bound_stays_none() {
    let reach = Reach::metres;
    // `1 + 2⁻⁵⁴` rounds to 1, under the real sum.
    let tiny = 2.0_f64.powi(-54);
    assert_eq!(reach(1.0).plus(reach(tiny)), reach(1.0_f64.next_up()));
    let left = Margin::of(0.0).less_reach_in(Room::at_every_box(1.0), Some(reach(tiny)));
    assert_eq!(left.at_f64(), 1.0_f64.next_down());
    assert_eq!(Reach::both(None, Some(reach(1.0))), Some(reach(1.0)));
    assert_eq!(Reach::both(None, None), None);
    for none in [-1.0, f64::INFINITY, f64::NAN] {
        let combined = [reach(none), reach(none).plus(reach(1.0))];
        for held in combined {
            let read = decide_reaching(SolvedAsked::SolvedRow, Margin::of(1.0), Some(held), band());
            assert!(
                matches!(read, Err(d) if d.margin.is_invalid()),
                "{none:e}: {read:?}"
            );
        }
    }
}

/// **A reach read off a value is its upper end over the box, at every
/// scalar**: the number at `f64`, the certified end at `Interval`, the
/// value's at a dual whatever its tangent, and at `Sym` over a box its
/// expression's (`x − x/2` over `[1, 3]` is at most 3/2, where its own
/// interval ends at 5/2). One that does not certify bounds nothing. Red
/// with a lower end, a tangent, or the value's own interval at `Sym`.
#[test]
fn a_reach_read_off_a_value_is_its_upper_end_over_the_box() {
    use crate::sym::{ParamSymbol, Sym, SymRules, with_session_rules};
    assert_eq!(Reach::of(2.5), Reach::metres(2.5));
    assert_eq!(
        Reach::of(Interval::from_bounds(1.0, 2.5)),
        Reach::metres(2.5)
    );
    assert_eq!(Reach::of(crate::Dual64::new(2.5, 9.0)), Reach::metres(2.5));
    let ((own, door), _) = with_session_rules(budget(), SymRules::shipped(), || {
        let over = Interval::from_bounds(1.0, 3.0);
        let x = Sym::param_over(ParamSymbol::new(1), over, 1.0, 3.0);
        let y = x - x * Sym::from_f64(0.5);
        (y.value().hi(), Reach::of(y).get())
    });
    assert_eq!(own, 2.5, "the value's own interval");
    assert!((1.5..1.5 + 1e-12).contains(&door), "the door's: {door}");
    let refused = Interval::from_bounds(-2.0, -1.0).sqrt();
    let read = decide_reaching(
        SolvedAsked::SolvedRow,
        Margin::of(1.0),
        Some(Reach::of(refused)),
        band(),
    );
    assert!(matches!(read, Err(d) if d.margin.is_invalid()), "{read:?}");
}

/// **A room is not put back with the reach that is spent out of it**: 5 nm
/// moved in a room of 5.5 nm. Less a reach of 5 nm it reads −4.5 nm, in the
/// band, and less one of 0.1 nm it reads zero, so the first is not final,
/// though the 5 nm alone are in the band. In a room of 0.5 nm and a reach of
/// 1 nm it is in the band at every candidate, which is final, and so it is
/// past the room the other way. Red where the room goes to zero with the
/// reach. (PR 11007's review.)
#[test]
fn a_room_is_not_put_back_with_the_reach() {
    let band = Band::new(1e-9, 1e-8).expect("a band");
    let read = |room: f64, reach: f64| {
        let reach = Some(Reach::metres(reach));
        let at = |x: f64| Margin::of(Interval::from_f64(x));
        [
            at(-5e-9).less_reach_in(Room::at_every_box(room), reach),
            at(5e-9).plus_reach_in(Room::at_every_box(-room), reach.map(|_| Reach::metres(0.0))),
        ]
        .map(|m| {
            crate::k_stats::decide_reported(SolvedAsked::SolvedRow, m, band)
                .err()
                .map(|d| d.erased().terminal_sliver)
        })
    };
    assert_eq!(read(5.5e-9, 1e-10)[0], None, "a smaller reach decides");
    assert_eq!(read(5.5e-9, 5e-9)[0], Some(false));
    assert_eq!(read(5e-10, 1e-9), [Some(true); 2]);
}

/// What each question asked of a signed length under a reach refuses: its
/// sign, the claim that it is not negative, the claim that it is not
/// positive, and whether it shows two things apart as a lower bound.
fn refusals<T: Decide>(value: T, reach: Option<Reach>, band: Band) -> [Option<Indeterminate>; 4] {
    let row = SolvedAsked::SolvedRow;
    let claim = |within: T| {
        decide_bound_reaching(row, Margin::of(within), reach, band)
            .err()
            .map(|e| e.erased())
    };
    [
        decide_reaching_signed(row, value, reach, band).err(),
        claim(value),
        claim(-value),
        Margin::of(value)
            .either_way(reach)
            .sign_within(crate::predicate::Against::apart(band))
            .err()
            .map(|e| e.named(row.erased())),
    ]
}

/// **No final refusal is decided by a smaller box, wherever it draws its
/// place within the reach and however short its own reach**, at each reading
/// over both ends, the signed one for each question, and at the nearest
/// candidate and the farthest by itself, over a grid of boxes about the band
/// and of reaches. Red where a refusal under a reach is final for the band
/// the moved margin lies in (PR 11007's review), where the place is taken to
/// stay (PR 11677's), where the reach is not taken off the far candidate
/// again, and where the side of the band that a question does not ask for
/// ends it: whether 5 nm is negative is open under 30 nm, and it is not
/// negative under 5 nm.
#[test]
fn a_final_refusal_is_never_decided_by_a_smaller_box() {
    // A power of two, so that each sum of the grid is one number.
    const Z: f64 = 1.0 / 1_073_741_824.0;
    let band = Band::new(Z, 10.0 * Z).expect("a band");
    let row = SolvedAsked::SolvedRow;
    let read = |(lo, hi): (f64, f64), reach_m: f64| {
        let value = Interval::from_bounds(lo, hi);
        let reach = Some(Reach::metres(reach_m));
        let [sign, negative, positive, apart] =
            refusals(value, reach, band).map(|refused| refused.map(|d| d.terminal_sliver));
        let one_end = |margin| {
            let refused = crate::k_stats::decide(row, margin, band).err();
            refused.map(|e| e.erased().terminal_sliver)
        };
        let of = Reach::metres(reach_m);
        let near = one_end(Margin::of(value).less_reach(of));
        let far = one_end(Margin::of(value).plus_reach(of));
        if lo < 0.0 {
            return [None, None, sign, negative, positive, near, far, apart];
        }
        let nearest = decide_reaching(row, Margin::of(value), reach, band).err();
        let farthest = decide_lengthened(row, Margin::of(value), reach, band).err();
        [
            nearest.map(|d| d.terminal_sliver),
            farthest.map(|d| d.erased().terminal_sliver),
            sign,
            negative,
            positive,
            near,
            far,
            apart,
        ]
    };
    let at = |k: i32| f64::from(k) * 0.5 * Z;
    let mut finals = [0; 8];
    for lo in -30..=30 {
        for width in [0, 1, 3] {
            for reach in (0..=30).chain((32..=60).step_by(4)) {
                let refused = read((at(lo), at(lo + width)), at(reach));
                for (door, _) in (0..).zip(refused).filter(|(_, d)| *d == Some(true)) {
                    finals[door] += 1;
                    for x in lo - reach..=lo + width + reach {
                        // No distance is drawn below zero.
                        if door < 2 && x < 0 {
                            continue;
                        }
                        for smaller in 0..=reach {
                            let member = read((at(x), at(x)), at(smaller))[door];
                            assert!(
                                member.is_some(),
                                "door {door}: [{lo}, {}] under {reach} is final, and {x} \
                                 under {smaller} decides",
                                lo + width
                            );
                        }
                    }
                }
            }
        }
    }
    // Whether two things are apart is open across the band's edge alone.
    let apart = finals[7];
    assert_eq!(apart, 0);
    assert!(finals[..7].iter().all(|&n| n > 50), "{finals:?}");
}

/// **Whether a refusal at both ends of a reach is final is whether both lie
/// in one side of the band that parts two answers** ([`Margin::either_way`]),
/// over a grid of value boxes and reaches, for each question. Red where the
/// value alone is asked, where one is never final, and where a side between
/// two signs that answer alike ends it.
#[test]
fn a_refusal_at_both_ends_is_final_exactly_where_both_are_in_one_side_of_the_band() {
    // A power of two, so that each sum of the grid is one number.
    const Z: f64 = 1.0 / 1_073_741_824.0;
    let band = Band::new(Z, 10.0 * Z).expect("a band");
    let row = SolvedAsked::SolvedRow;
    let at = |k: i32| f64::from(k) * 0.5 * Z;
    let (mut finals, mut opens, mut alone_in) = (0, 0, 0);
    for lo in -30..=30 {
        for width in [0, 1, 7, 30] {
            let value = Interval::from_bounds(at(lo), at(lo + width));
            for reach in 0..=60 {
                // In half zeros, so that a sum at an edge is at it.
                let above = |r: i32| 2 < lo - r && lo + width + r < 20;
                let below = |r: i32| -20 < lo - r && lo + width + r < -2;
                let either = above(reach) || below(reach);
                let parted = !either && (above(0) || below(0));
                let (above, below) = (above(reach), below(reach));
                let reach = Some(Reach::metres(at(reach)));
                let mut held = |diag: Indeterminate, last: bool| {
                    assert_eq!(
                        diag.terminal_sliver,
                        last,
                        "[{lo}, {}] half zeros under {reach:?}: {diag:?}",
                        lo + width
                    );
                    finals += usize::from(last);
                    opens += usize::from(!last);
                    alone_in += usize::from(parted);
                };
                let refused = refusals(value, reach, band);
                for (why, last) in refused.into_iter().zip([either, below, above, false]) {
                    if let Some(why) = why {
                        held(why, last);
                    }
                }
                if lo >= 0
                    && let Err(diag) = decide_reaching(row, Margin::of(value), reach, band)
                {
                    held(diag, above);
                }
            }
        }
    }
    assert!(
        finals > 500 && opens > 1000 && alone_in > 500,
        "{finals} {opens} {alone_in}"
    );
}

/// **A value past the band that its reach brings back is decided by part of
/// the leaf; one in the band ends the leaf once its reach is short of the
/// band's edges.** Over `y ∈ [0, 1]`, 25 nm with a reach of `40·y·(1 − y)` nm,
/// read box by box: its ends part over the whole, which is not final, and over
/// `[0, 1/16]` it is past the band. 5 nm with the same reach is split over the
/// whole, and is final over `[0, 1/16]`, within 2.5 nm.
#[test]
fn a_leaf_is_split_until_its_reach_is_short_of_the_bands_edges() {
    let band = Band::new(1e-9, 1e-8).expect("a band");
    let read = |value: f64, lo: f64, hi: f64| {
        let y = Interval::from_bounds(lo, hi);
        let reach = Interval::from_f64(4e-8) * y * (Interval::from_f64(1.0) - y);
        decide_reaching_signed(
            SolvedAsked::SolvedRow,
            Interval::from_f64(value),
            Some(Reach::of(reach)),
            band,
        )
        .map_err(|why| (why.encloses_a_zero(), why.terminal_sliver))
    };
    assert_eq!(read(2.5e-8, 0.0, 1.0), Err((true, false)));
    assert_eq!(read(2.5e-8, 0.0, 0.0625), Ok(Sign::Positive));
    assert_eq!(read(5e-9, 0.0, 1.0), Err((true, false)));
    assert_eq!(read(5e-9, 0.0, 0.0625), Err((false, true)));
}

/// **A claim leaves its answer, at every candidate, and no other sign**: over
/// a box from the zero to far on the allowed side, as at each of its members,
/// one in the band among them, it holds, and the record says `Zero`. The sign
/// itself is refused there. Red where the record is the sign of the end that
/// was read, where a member in the band on the allowed side is refused, and
/// where a claim tells a zero from a positive.
#[test]
fn a_claim_over_a_reach_leaves_its_answer_and_no_other_sign() {
    let band = Band::new(1e-9, 1e-8).expect("a band");
    let row = SolvedAsked::SolvedRow;
    let left = |within: Interval, reach: Option<f64>| {
        let (got, log) = crate::k_stats::detached(|| {
            decide_bound_reaching(row, Margin::of(within), reach.map(Reach::metres), band)
                .map_err(|e| e.erased().terminal_sliver)
        });
        let log = log.recorded();
        assert_eq!(log.verdicts.len() + log.escalations.len(), 1, "one record");
        (got, log.verdicts.first().map(|v| v.sign))
    };
    let at = Interval::from_f64;
    let whole = Interval::from_bounds(2e-10, 3e-8);
    assert!(decide_reaching_signed(row, whole, None, band).is_err());
    let holds = (Ok(Kept::Holds), Some(Sign::Zero));
    for reach in [None, Some(1e-10)] {
        assert_eq!(left(whole, reach), holds);
        for member in [2e-10, 5e-9, 3e-8] {
            assert_eq!(left(at(member), reach), holds, "{member:e}");
        }
    }
    // Its two ends read `Zero` and `Positive`, which it holds at alike.
    assert_eq!(left(at(1e-8), Some(9.5e-9)), holds);
    let fails = (Ok(Kept::Fails), Some(Sign::Negative));
    assert_eq!(left(at(-3e-8), Some(1e-8)), fails);
    assert_eq!(left(at(-5e-9), Some(3e-9)), (Err(true), None));
    assert_eq!(left(at(-5e-9), Some(3e-8)), (Err(false), None));
}

/// **The larger of two reaches holds either's place, and the shorter of two
/// bounds is a bound**: one that bounds nothing takes the first with it, and
/// leaves the second to the other. Red where either takes the wrong one.
#[test]
fn a_reach_over_two_places_is_the_larger_and_over_two_ways_the_shorter() {
    let (near, far, none) = (
        Reach::metres(1e-9),
        Reach::metres(2e-3),
        Reach::metres(f64::INFINITY),
    );
    for (a, b) in [(near, far), (far, near)] {
        assert_eq!(a.larger(b), far);
        assert_eq!(a.either(b), near);
    }
    for (a, b) in [(near, none), (none, near)] {
        assert!(a.larger(b).get().is_nan());
        assert_eq!(a.either(b), near);
    }
}

/// **A lower bound over a reach shows nothing where neither end does**: ends
/// that read zero and negative are one answer, not shown apart, and only a
/// reach across the band's far edge leaves it open, never for good. Red where a
/// zero and a negative are told apart, and where the band's sliver ends it.
#[test]
fn a_floor_over_a_reach_is_open_across_the_far_edge_alone() {
    let band = Band::new(1e-9, 1e-8).expect("a band");
    let read = |x: f64, reach: f64| {
        Margin::of(Interval::from_f64(x))
            .either_way(Some(Reach::metres(reach)))
            .sign_within(crate::predicate::Against::apart(band))
            .map(|d| d.sign == Sign::Positive)
            .map_err(|e| e.terminal_sliver)
    };
    assert_eq!(read(-1.1e-8, 1.05e-8), Ok(false));
    assert_eq!(read(5e-9, 3e-9), Ok(false));
    assert_eq!(read(3e-8, 1e-9), Ok(true));
    assert_eq!(read(9.5e-9, 1e-9), Err(false));
}

/// **Every parameter whose place lies within a reach is held** ([`Reach::along`]):
/// along a curve that runs at `1 + 4·s` metres per parameter past where `t` is,
/// and at one that all but stops there, where none is bounded. Nor is one by a
/// reach that bounds nothing. Red where the speed at `t` is taken for the speed all
/// the way, or a window that the reach leaves is taken for one that holds it.
#[test]
fn a_reach_along_a_curve_holds_every_parameter_within_it() {
    let k = Interval::from_f64;
    let places = |metres: f64, slope: f64| {
        let held = Reach::metres(metres).along(k(0.0), |s| k(1.0) + k(slope) * s);
        (held.lo(), held.hi())
    };
    // `s + slope·s²/2` metres from the place at 0: the way down is the longer.
    let back = |metres: f64, slope: f64| ((1.0 - 2.0 * slope * metres).sqrt() - 1.0) / slope;
    for (metres, slope) in [(1e-3, 4.0), (0.02, 4.0), (1e-9, 1e3)] {
        let (lo, hi) = places(metres, slope);
        let least = back(metres, slope);
        assert!(lo <= least && metres <= hi.max(-lo), "{lo:e} {least:e}");
        assert!(
            lo > 3.0 * least,
            "{metres:e}: no wider than it has to be: {lo:e}"
        );
    }
    let bounded = |(lo, hi): (f64, f64)| lo.is_finite() && hi.is_finite();
    assert!(bounded(places(0.02, 4.0)));
    assert!(!bounded(places(0.2, 4.0)), "it can stop on the way");
    assert!(!bounded(places(0.15, 2.5)), "it can leave the window");
    assert!(!bounded(places(f64::NAN, 0.0)), "it bounds nothing");
    assert_eq!(places(0.0, 4.0), (0.0, 0.0), "it reaches nowhere");
}

/// **Two reaches that a place may lack hold together as far as their sum**
/// ([`Reach::both`]), and one alone is itself. Red where the larger is taken.
#[test]
fn both_of_two_reaches_are_their_sum() {
    let [a, b] = [1e-9, 2e-9].map(|m| Some(Reach::metres(m)));
    let both = Reach::both(a, b).expect("a reach").get();
    assert!((3e-9..3.000_001e-9).contains(&both), "{both:e}");
    assert_eq!((Reach::both(a, None), Reach::both(None, b)), (a, b));
    assert_eq!(Reach::both(None, None), None);
}
