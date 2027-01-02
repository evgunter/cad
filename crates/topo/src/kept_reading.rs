//! **A reading several readers share** ([`Kept`]).

use std::cell::{Cell, OnceCell};

use geom_core::k_stats::{Got, HeldReading, Replayable, leave_once, relog, replay_or_derive};

/// **A reading held from its first ask, with the decisions it stands
/// on**: the decision frame an asker reads in holds them once, wherever
/// the reading was first taken ([`leave_once`], [`replay_or_derive`]). So
/// a search that drops what a clear pair decided
/// ([`geom_core::k_stats::read_candidate`]) drops it for that pair alone,
/// and the next pair to ask leaves it.
///
/// It is held for one operation, inside one symbolic session. Held longer, a
/// margin whose proof the session defers would read as unproven, and never as
/// proven by another's entry ([`geom_core::sym::deferred`]).
///
/// One thread asks. A reading that a pool's workers share leaves its record
/// with every asker instead (`solid_contain`'s side at infinity). Directions
/// only proposed to every pair, on which no pair's answer rests, are held with
/// no record ([`crate::separating::OperandAxes`]).
#[derive(Debug)]
pub(crate) struct Kept<V>(OnceCell<Held<V>>);

/// The reading, once taken.
#[derive(Debug)]
struct Held<V> {
    value: V,
    /// What taking it decided.
    record: Replayable,
    /// Which reading it is, to a frame that asks whether it holds it.
    reading: HeldReading,
    /// Whether a replay has stood for a derivation of it, which a test build
    /// checks: every later one replays the same record of the same value.
    checked: Cell<bool>,
}

impl<V> Default for Kept<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V> Kept<V> {
    pub(crate) const fn new() -> Self {
        Self(OnceCell::new())
    }

    /// Whether the reading has been taken.
    #[cfg(test)]
    pub(crate) fn is_taken(&self) -> bool {
        self.0.get().is_some()
    }
}

impl<V: core::fmt::Debug> Kept<V> {
    /// The reading, `derive`'s on the first ask. Every ask hands in the
    /// one derivation: what it reads is held beside the reading. A test build
    /// derives it again at the first ask that the record stands for, and
    /// checks the two against each other ([`replay_or_derive`]).
    ///
    /// **Once for each reading held, and not at each ask**: a Boolean asks for
    /// one section in hundreds of frames, and a march at each costs a slow row
    /// an hour. What once passes over is a derivation that gives the held value
    /// at that ask and another later. Each reading has one site that derives
    /// it, from what is held or borrowed beside it, so nothing it reads can
    /// change between.
    pub(crate) fn get(&self, derive: impl Fn() -> V) -> &V {
        if let Some(held) = self.0.get() {
            leave_once(held.reading, || held.leave(derive));
            // A frame holds once what the reading decided, and a question is
            // charged once for what it cost: they are two stretches of work.
            held.record.charge();
            return &held.value;
        }
        let reading = HeldReading::mint();
        leave_once(reading, || {
            let Got::Derived(value, record) = replay_or_derive(None::<((), _)>, derive) else {
                unreachable!("nothing is held yet")
            };
            let _ = self.0.set(Held {
                value,
                record,
                reading,
                checked: Cell::new(false),
            });
        });
        let held = self.0.get().map(|held| &held.value);
        // unreachable-ok: the closure above ran, since no frame holds a reading just minted.
        held.unwrap_or_else(|| unreachable!("a reading just derived is held"))
    }
}

impl<V: core::fmt::Debug> Held<V> {
    /// Leaves what deriving the reading here would.
    fn leave(&self, derive: impl Fn() -> V) {
        let Some(here) = self.record.here() else {
            // The record does not stand for a derivation in this scope: the
            // reading is taken again for what it records, and nothing is checked.
            replay_or_derive(Some((&self.value, &self.record)), derive);
            return;
        };
        if self.checked.get() {
            relog(&here);
            return;
        }
        replay_or_derive(Some((&self.value, &self.record)), derive);
        self.checked.set(true);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use geom_core::k_stats::decide_reported;
    use geom_core::k_stats::{
        Bracket, CandidateRead, Ended, Mark, Recorded, SearchSite, detached, read_candidate,
        read_in_turn, screen_candidate, splice, splice_superseded,
    };
    use geom_core::ladder::{Refusal, climb_every};
    use geom_core::sym::deferred::with_deferred_session;
    use geom_core::{
        Band, Margin, MarginDiag, ParamSymbol, Real as _, Sym, SymBudget, SymRetry, SymRules, Tol,
    };

    use super::Kept;
    use crate::separating::SeparatingRead;
    use crate::validate::decide;

    const SEARCH: SearchSite = SearchSite::new("kept_reading_search", "the test's search");

    /// **A reading first asked for by a clear candidate still leaves its
    /// decisions with the next to ask**: the clear one takes its own copy
    /// off the record, and the later ask leaves what taking the reading
    /// there would. Red where only the first ask records it.
    #[test]
    fn a_reading_a_clear_candidate_took_first_is_on_the_next_ones_record() {
        let band = Band::linear(Tol::witness()).unwrap();
        let derive = || decide(SeparatingRead::Gap, Margin::of(1.0), band).unwrap();
        let kept = Kept::new();
        let bracket = Bracket::open();
        let first = read_candidate(SEARCH, [0, 0], || (CandidateRead::Clear, *kept.get(derive)));
        let clear = bracket.finish();
        assert!(clear.verdicts.is_empty(), "the clear one leaves nothing");
        let bracket = Bracket::open();
        assert_eq!(*kept.get(derive), first);
        let next = bracket.finish();
        let bracket = Bracket::open();
        derive();
        assert_eq!(
            next,
            bracket.finish(),
            "the next ask leaves the derivation's"
        );
    }

    /// **A frame holds a shared reading once**: of a clear candidate and two
    /// that stand, all asking, the first that stands leaves it. Red where
    /// every ask leaves it, or where the clear one's copy counts as left.
    #[test]
    fn a_frame_holds_a_shared_reading_once() {
        let band = Band::linear(Tol::witness()).unwrap();
        let derive = || decide(SeparatingRead::Gap, Margin::of(1.0), band).unwrap();
        let kept = Kept::new();
        let bracket = Bracket::open();
        for (at, read) in [
            CandidateRead::Clear,
            CandidateRead::Stands,
            CandidateRead::Stands,
        ]
        .into_iter()
        .enumerate()
        {
            read_candidate(SEARCH, [0, at], || (read, *kept.get(derive)));
        }
        let record = bracket.finish();
        assert_eq!(record.verdicts.len(), 1, "one copy");
        let named: Vec<_> = record.marks.iter().map(|m| (m.before, m.item)).collect();
        assert_eq!(named[0].0, 0, "before the first that stands: {named:?}");
        assert_eq!(named[1].0, 1, "and inside it: {named:?}");
    }

    /// **A held reading is checked once, however many ask**, each in a frame of
    /// its own, and every one of them leaves what the first left. Another
    /// reading, of the same derivation, is checked anew. Two derivations each,
    /// the reading and the check, since no session is open. Red where each ask
    /// derives it again, or none does.
    #[test]
    fn a_held_reading_is_checked_once_however_many_ask() {
        let band = Band::linear(Tol::witness()).unwrap();
        let derived = std::cell::Cell::new(0);
        let derive = || {
            derived.set(derived.get() + 1);
            decide(SeparatingRead::Gap, Margin::of(1.0), band).unwrap()
        };
        for held in [1, 2] {
            let kept = Kept::new();
            let ask = || {
                let bracket = Bracket::open();
                kept.get(derive);
                bracket.finish()
            };
            let first = ask();
            assert_eq!(first.verdicts.len(), 1, "the premise");
            for later in 0..5 {
                assert_eq!(ask(), first, "ask {later}");
                assert_eq!(derived.get(), 2 * held, "ask {later}");
            }
        }
    }

    /// **A reading that its first later ask derives otherwise is refused.**
    /// Red where that ask is not checked.
    #[test]
    #[should_panic(expected = "a held value differs from the one derived again")]
    fn a_held_reading_derived_otherwise_is_refused() {
        let kept = Kept::new();
        for value in [1, 2] {
            kept.get(|| value);
        }
    }

    /// **An ask that the record does not stand for is no check**: one inside
    /// an attempt takes the reading again for its record, and compares nothing,
    /// so the next that is served by a replay is the one checked. Red where any
    /// later ask counts.
    #[test]
    #[should_panic(expected = "a held value differs from the one derived again")]
    fn an_ask_that_derives_for_its_record_checks_nothing() {
        let kept = Kept::new();
        kept.get(|| 1);
        let _ = read_in_turn(SeparatingRead::Gap, [()], |()| {
            kept.get(|| 1);
            Ok::<_, ()>(Ok::<_, Ended<()>>(geom_core::Sign::Positive))
        });
        kept.get(|| 2);
    }

    /// The margin of a Zero that a deferring session keeps, `x - y`'s, and of
    /// two together.
    fn deferred(ys: &[Sym<f64>], x: Sym<f64>) -> MarginDiag {
        let band = Band::linear(Tol::witness()).unwrap();
        let zero = |y: &Sym<f64>| {
            let read = decide_reported(SeparatingRead::Gap, Margin::of(x - *y), band).unwrap();
            assert_eq!(read.sign, geom_core::Sign::Zero, "the premise");
            read.margin
        };
        let zeros: Vec<_> = ys.iter().map(zero).collect();
        zeros
            .into_iter()
            .reduce(MarginDiag::jointly)
            .expect("a pose has a Zero")
    }

    /// `row` in a deferring session, handed `x`, `y` and `z`, three
    /// parameters of one value.
    fn in_a_deferring_session(row: impl FnOnce([Sym<f64>; 3])) {
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let run = || {
            row(["x", "y", "z"]
                .map(|name| Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), 1.0)));
        };
        let _ = with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), run);
    }

    /// **A held margin that defers its proof is the one derived again**,
    /// though another Zero was deferred between the two and each derivation
    /// numbers its own: alone, and of two Zeros together. Red where the check
    /// compares the numbers.
    #[test]
    fn a_held_zero_whose_proof_is_deferred_is_the_one_derived_again() {
        in_a_deferring_session(|[x, y, z]| {
            for ys in [vec![y], vec![y, z]] {
                let kept = Kept::new();
                let held = *kept.get(|| deferred(&ys, x));
                deferred(&[z], x);
                let bracket = Bracket::open();
                assert_eq!(*kept.get(|| deferred(&ys, x)), held);
                assert_eq!(bracket.finish().verdicts.len(), ys.len());
                // The numbers do differ.
                assert_ne!(deferred(&ys, x), held);
            }
        });
    }

    /// **A held margin that defers another Zero is refused**, though the two
    /// read one number: what each defers is compared, and not that each does.
    /// Red where the check passes over the deferred word.
    #[test]
    #[should_panic(expected = "a held value differs from the one derived again")]
    fn a_held_zero_that_defers_another_is_refused() {
        in_a_deferring_session(|[x, y, z]| {
            let kept = Kept::new();
            kept.get(|| deferred(&[y], x));
            kept.get(|| deferred(&[z], x));
        });
    }

    /// The same of the second of two Zeros together.
    #[test]
    #[should_panic(expected = "a held value differs from the one derived again")]
    fn a_held_zero_that_defers_another_beside_one_is_refused() {
        in_a_deferring_session(|[x, y, z]| {
            let kept = Kept::new();
            kept.get(|| deferred(&[y, z], x));
            kept.get(|| deferred(&[y, y], x));
        });
    }

    /// Whether a reading that is `first` when it is taken, and `later` when it
    /// is asked for again, passes the check. Between the two, an unknown is
    /// minted, and the later ask stands in another mint scope.
    fn agree(
        first: impl Fn(&[Sym<f64>; 2]) -> Vec<Sym<f64>>,
        later: impl Fn(&[Sym<f64>; 2]) -> Vec<Sym<f64>>,
    ) -> bool {
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let run = || {
            // A parameter, and an unknown older than the reading.
            let old = [
                Sym::param(ParamSymbol::new(test_utils::symbol_id("x")), 1.0),
                Sym::opaque(1.0),
            ];
            let kept = Kept::new();
            kept.get(|| first(&old));
            let _ = Sym::<f64>::opaque(1.0);
            let _elsewhere = geom_core::sym::MintScope::current().child(&[7]).enter();
            let ask = || {
                kept.get(|| later(&old));
            };
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(ask)).is_ok()
        };
        geom_core::sym::with_session(budget, run).0
    }

    /// **A held reading with an unknown minted in it is the one derived again**:
    /// an unknown, an expression over two of them and a parameter, a place, and
    /// one minted in a scope that the derivation opens. Red where the two
    /// derivations name their unknowns apart.
    #[test]
    fn a_held_reading_with_a_minted_unknown_is_the_one_derived_again() {
        let derive = |[x, _]: &[Sym<f64>; 2]| {
            let (a, b) = (Sym::opaque(2.0), Sym::opaque(3.0));
            let named = geom_core::sym::MintScope::current().child(&[3]).enter();
            let inner = Sym::opaque(4.0);
            drop(named);
            vec![a, (a - b).sqrt() * *x, Sym::from_place(0.5), inner]
        };
        assert!(agree(derive, derive));
    }

    /// **What a derivation gives otherwise is refused, by its numbers or by its
    /// expressions**: every pair below but the first reads the same numbers.
    /// Red where the check leaves the expressions out.
    #[test]
    fn a_held_reading_whose_unknowns_stand_otherwise_is_refused() {
        type Derive = fn(&[Sym<f64>; 2]) -> Vec<Sym<f64>>;
        let pairs: [(&str, Derive, Derive); 7] = [
            (
                "another number",
                |_| vec![Sym::opaque(1.0)],
                |_| vec![Sym::opaque(2.0)],
            ),
            (
                "one unknown for two",
                |_| vec![Sym::opaque(1.0), Sym::opaque(1.0)],
                |_| vec![Sym::opaque(1.0); 2],
            ),
            (
                "two unknowns, the other way round",
                |_| {
                    let (a, b) = (Sym::opaque(1.0), Sym::opaque(1.0));
                    vec![a, b]
                },
                |_| {
                    let (a, b) = (Sym::opaque(1.0), Sym::opaque(1.0));
                    vec![b, a]
                },
            ),
            (
                "two places at one number, the other way round",
                |_| {
                    let (a, b) = (Sym::from_place(1.0), Sym::from_place(1.0));
                    vec![a, b]
                },
                |_| {
                    let (a, b) = (Sym::from_place(1.0), Sym::from_place(1.0));
                    vec![b, a]
                },
            ),
            (
                "an expression over another place",
                |[x, _]| {
                    let (a, _) = (Sym::from_place(1.0), Sym::<f64>::from_place(1.0));
                    vec![a * *x]
                },
                |[x, _]| {
                    let (_, b) = (Sym::<f64>::from_place(1.0), Sym::from_place(1.0));
                    vec![b * *x]
                },
            ),
            (
                "a new unknown for an older one",
                |[_, old]| vec![*old],
                |_| vec![Sym::opaque(1.0)],
            ),
            (
                "another expression",
                |[x, _]| vec![*x * *x],
                |[x, _]| vec![*x],
            ),
        ];
        for (what, first, later) in pairs {
            assert!(agree(first, first), "{what}: the premise");
            assert!(!agree(first, later), "{what}");
        }
    }

    /// The names the candidates on `record` have, in order.
    fn names(record: &Recorded) -> Vec<CandidateRead> {
        (record.marks.iter().filter_map(Mark::candidate))
            .map(|(read, _)| read)
            .collect()
    }

    /// **A held reading that escalated is undecided for every candidate that
    /// rests on it**, though its escalation is on the record once. Red where
    /// only what a candidate itself records says it rests on one: the second
    /// is then dropped as clear, and the third read as standing.
    #[test]
    fn a_later_asker_rests_on_the_escalation_the_first_one_holds() {
        let band = Band::linear(Tol::witness()).unwrap();
        let in_band = 0.5 * (band.zero() + band.escalate());
        let derive = || decide(SeparatingRead::Gap, Margin::of(in_band), band).is_err();
        let kept = Kept::new();
        let bracket = Bracket::open();
        for at in 0..2 {
            read_candidate(SEARCH, [0, at], || {
                (CandidateRead::Clear, *kept.get(derive))
            });
        }
        screen_candidate(SEARCH, [0, 2], || (Some(false), *kept.get(derive)));
        let record = bracket.finish();
        assert_eq!(record.escalations.len(), 1, "one copy");
        assert_eq!(names(&record), [CandidateRead::Undecided; 3]);
    }

    /// **A screen that does not say clear stands only where nothing under it
    /// was left open**: over an inner search that left a candidate unread, as
    /// over an escalation, and at a reading that refused with no margin
    /// (`None`), it is unread. Red where a screen asks only whether a margin
    /// escalated, or folds a refusal into "not clear".
    #[test]
    fn a_screen_over_something_unread_is_unread() {
        let inner = |read| read_candidate(SEARCH, [1, 0], || (read, ()));
        let screened = |clear, under: &dyn Fn()| {
            let bracket = Bracket::open();
            screen_candidate(SEARCH, [0, 0], || {
                under();
                (clear, ())
            });
            names(&bracket.finish()).first().copied()
        };
        let unread = || inner(CandidateRead::Unread);
        let stands = || inner(CandidateRead::Stands);
        assert_eq!(screened(Some(false), &unread), Some(CandidateRead::Unread));
        assert_eq!(screened(Some(true), &unread), Some(CandidateRead::Unread));
        assert_eq!(screened(None, &|| ()), Some(CandidateRead::Unread));
        assert_eq!(screened(Some(false), &stands), Some(CandidateRead::Stands));
        assert_eq!(screened(Some(false), &|| ()), Some(CandidateRead::Stands));
        assert_eq!(screened(Some(true), &|| ()), None, "clear leaves nothing");
    }

    /// **A candidate left unread with no margin stands beside the answer of
    /// every question around it**, and one in band that a later item answers
    /// past does not: `climb_every`'s record holds its answer and no item's
    /// reading, so without the name an unread item is a decided no. Red where
    /// a question drops the name, at one level or at two.
    #[test]
    fn an_unread_candidate_stands_past_the_questions_around_it() {
        let band = Band::linear(Tol::witness()).unwrap();
        let in_band = 0.5 * (band.zero() + band.escalate());
        let every = |reads: &[Option<bool>]| {
            climb_every(
                SeparatingRead::Gap,
                reads.iter().enumerate(),
                |(at, &clear)| {
                    screen_candidate(SEARCH, [0, at], || (clear, Ok(clear == Some(true))))
                },
                |e: &geom_core::Indeterminate| Ok(Refusal::Margin(*e)),
            )
            .unwrap()
        };
        let left = |work: &dyn Fn() -> bool| {
            let bracket = Bracket::open();
            let answer = work();
            let record = bracket.finish();
            assert_eq!(record.verdicts.len(), 1, "the answer, and no route");
            (answer, names(&record), record.escalations.len())
        };
        let unread = vec![CandidateRead::Unread];
        let one = || every(&[Some(true), None]);
        assert_eq!(left(&one), (false, unread.clone(), 0), "one question");
        let nested = || {
            climb_every(
                SeparatingRead::Gap,
                [()],
                |()| Ok::<_, geom_core::Indeterminate>(one()),
                |e| Ok(Refusal::Margin(*e)),
            )
            .unwrap()
        };
        assert_eq!(left(&nested), (false, unread, 0), "one inside another");
        assert_eq!(
            left(&|| every(&[Some(true), Some(false)])),
            (false, vec![], 0)
        );
        assert_eq!(left(&|| every(&[Some(true)])), (true, vec![], 0));
        let past = || {
            climb_every(
                SeparatingRead::Gap,
                [in_band, -1.0],
                |gap| {
                    screen_candidate(SEARCH, [0, 0], || {
                        let read = decide(SeparatingRead::Gap, Margin::of(gap), band);
                        let clear = read.map(|sign| sign == geom_core::Sign::Positive);
                        (clear.ok(), clear)
                    })
                },
                |e| Ok(Refusal::Margin(e.erased())),
            )
            .unwrap()
        };
        assert_eq!(left(&past), (false, vec![], 0), "answered past one in band");
    }

    /// **An escalation superseded with its first asker is left again for the
    /// next**: the first asked in a run of its own, whose escalations are not
    /// spliced. Red where the frame around it takes the reading as left.
    #[test]
    fn an_escalation_superseded_with_its_first_asker_is_the_next_ones() {
        let band = Band::linear(Tol::witness()).unwrap();
        let in_band = 0.5 * (band.zero() + band.escalate());
        let derive = || decide(SeparatingRead::Gap, Margin::of(in_band), band).is_err();
        let kept = Kept::new();
        let bracket = Bracket::open();
        let ask = |at| {
            read_candidate(SEARCH, [0, at], || {
                (CandidateRead::Clear, *kept.get(derive))
            })
        };
        let (_, attempt) = detached(|| ask(0));
        splice_superseded(attempt);
        ask(1);
        let record = bracket.finish();
        assert_eq!(record.escalations.len(), 1, "the later asker's");
        assert_eq!(names(&record), [CandidateRead::Undecided; 2]);
    }

    /// **A reading asked for in an inner frame and then in its outer one is
    /// on the record twice, with or without a clear candidate between**: what
    /// a leaf's wider boxes hand on does not move which asks leave it. Red
    /// where the clear one's copy counts as left in either frame.
    #[test]
    fn an_inner_and_an_outer_ask_leave_the_same_with_a_clear_candidate_between() {
        let band = Band::linear(Tol::witness()).unwrap();
        let derive = || decide(SeparatingRead::Gap, Margin::of(1.0), band).unwrap();
        let run = |handed_on: bool| {
            let kept = Kept::new();
            let clear = |at| {
                if handed_on {
                    read_candidate(SEARCH, [0, at], || {
                        (CandidateRead::Clear, *kept.get(derive))
                    });
                }
            };
            let bracket = Bracket::open();
            clear(0);
            let ((), inner) = detached(|| {
                clear(0);
                kept.get(derive);
                clear(1);
            });
            splice(inner);
            clear(1);
            kept.get(derive);
            clear(2);
            kept.get(derive);
            bracket.finish()
        };
        let witness = run(false);
        assert_eq!(witness.verdicts.len(), 2, "one a frame");
        assert_eq!(run(true), witness);
    }
}
