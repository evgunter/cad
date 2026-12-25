//! **A reading several readers share** ([`Kept`]).

use std::cell::OnceCell;

use geom_core::k_stats::{HeldReading, Replayable, leave_once, replay_or_derive, run_replayable};

/// **A reading held from its first ask, with the decisions it stands
/// on**: the decision frame an asker reads in holds them once, wherever
/// the reading was first taken ([`leave_once`], [`replay_or_derive`]). So
/// a search that drops what a clear pair decided
/// ([`geom_core::k_stats::read_candidate`]) drops it for that pair alone,
/// and the next pair to ask leaves it.
///
/// One thread asks. A reading that a pool's workers share leaves its record
/// with every asker instead (`solid_contain`'s side at infinity).
#[derive(Debug)]
pub(crate) struct Kept<V>(OnceCell<(V, Replayable, HeldReading)>);

/// A value held, or derived again to be checked against it.
#[derive(Debug)]
enum Either<'a, V> {
    Held(&'a V),
    Again(V),
}

impl<V> Either<'_, V> {
    const fn value(&self) -> &V {
        match self {
            Self::Held(v) => v,
            Self::Again(v) => v,
        }
    }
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
}

impl<V: core::fmt::Debug> Kept<V> {
    /// The reading, `derive`'s on the first ask. Every ask hands in the
    /// one derivation: what it reads is held beside the reading, and a test
    /// build derives it again and compares ([`replay_or_derive`]), by text,
    /// since a margin that is no number is not equal to itself.
    pub(crate) fn get(&self, derive: impl FnOnce() -> V) -> &V {
        if let Some((value, record, reading)) = self.0.get() {
            leave_once(*reading, || {
                let held = Some((Either::Held(value), record));
                let same = |a: &Either<'_, V>, b: &Either<'_, V>| {
                    format!("{:?}", a.value()) == format!("{:?}", b.value())
                };
                // Where the record does not stand for a derivation in this
                // scope, the reading is taken again for what it records.
                let _ = replay_or_derive(held, || Either::Again(derive()), same);
            });
            return value;
        }
        let reading = HeldReading::mint();
        leave_once(reading, || {
            let (value, record) = run_replayable(derive);
            let _ = self.0.set((value, record, reading));
        });
        let held = self.0.get().map(|(value, ..)| value);
        // unreachable-ok: the closure above ran, since no frame holds a reading just minted.
        held.unwrap_or_else(|| unreachable!("a reading just derived is held"))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use geom_core::k_stats::{
        Bracket, CandidateRead, Mark, Recorded, SearchSite, detached, read_candidate,
        screen_candidate, splice, splice_superseded,
    };
    use geom_core::{Band, Margin, Tol};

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
        screen_candidate(SEARCH, [0, 2], || (false, *kept.get(derive)));
        let record = bracket.finish();
        assert_eq!(record.escalations.len(), 1, "one copy");
        assert_eq!(names(&record), [CandidateRead::Undecided; 3]);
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::cast_possible_truncation)]
mod reviewer_rows {
    //! Drawn programs over held readings: the leaf's run has clear candidates
    //! that the witness's has not, and the two records are one.
    use std::cell::RefCell;

    use geom_core::k_stats::{
        Bracket, CandidateRead, Mark, Recorded, SearchSite, detached, read_candidate,
        screen_candidate, splice, splice_superseded,
    };
    use geom_core::{Band, Margin, Tol};

    use super::Kept;
    use crate::separating::SeparatingRead;
    use crate::validate::decide;

    const S: SearchSite = SearchSite::new("reviewer_search", "the test's search");
    const INNER: SearchSite = SearchSite::new("reviewer_inner", "the test's inner search");
    const K: usize = 6;

    #[derive(Clone, Debug)]
    enum Op {
        Ask(usize),
        Decide,
        /// The reading's answer, whether the leaf alone reads it, its body.
        Cand(CandidateRead, bool, usize, Vec<Op>),
        Frame(bool, Vec<Op>),
    }

    struct Rng(u64);
    impl Rng {
        fn n(&mut self, k: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 20) % k
        }
    }

    /// Reading `k`: 0..2 decided, 2 escalates, 3 leaves an inner candidate
    /// unread, 4 asks reading 0 and 1, 5 asks 2.
    fn undecided(k: usize) -> bool {
        matches!(k, 2 | 3 | 5)
    }

    fn body(r: &mut Rng, depth: u64, clear: bool, n: &mut usize) -> Vec<Op> {
        (0..1 + r.n(4))
            .map(|_| loop {
                match r.n(6) {
                    0..=2 => {
                        let k = r.n(K as u64) as usize;
                        // A leaf-only candidate is decided clear.
                        if clear && undecided(k) {
                            continue;
                        }
                        break Op::Ask(k);
                    }
                    3 => break Op::Decide,
                    4 if depth > 0 => {
                        let only = r.n(2) == 0;
                        let read = match r.n(3) {
                            _ if only => CandidateRead::Clear,
                            0 => CandidateRead::Stands,
                            1 if !clear => CandidateRead::Unread,
                            _ => CandidateRead::Clear,
                        };
                        *n += 1;
                        let place = *n;
                        break Op::Cand(read, only, place, body(r, depth - 1, clear || only, n));
                    }
                    5 if depth > 0 => {
                        break Op::Frame(r.n(3) == 0, body(r, depth - 1, clear, n));
                    }
                    _ => {}
                }
            })
            .collect()
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn ask(kept: &[Kept<bool>; K], k: usize) {
        let gap = |m: f64| decide(SeparatingRead::Gap, Margin::of(m), band()).is_err();
        kept[k].get(|| match k {
            2 => gap(0.5 * (band().zero() + band().escalate())),
            3 => read_candidate(INNER, [k, k], || (CandidateRead::Unread, true)),
            4 => {
                ask(kept, 0);
                ask(kept, 1);
                gap(4.0)
            }
            5 => {
                ask(kept, 2);
                gap(5.0)
            }
            _ => gap(1.0 + k as f64),
        });
    }

    /// Runs `ops`; whether they rest on something undecided, by an oracle that
    /// reads the program alone.
    fn run(
        ops: &[Op],
        kept: &[Kept<bool>; K],
        leaf: bool,
        want: &RefCell<Vec<(usize, bool, CandidateRead)>>,
    ) -> bool {
        let mut open = false;
        for op in ops {
            match op {
                Op::Ask(k) => {
                    ask(kept, *k);
                    open |= undecided(*k);
                }
                Op::Decide => {
                    let _ = decide(SeparatingRead::Gap, Margin::of(9.0), band());
                }
                Op::Cand(_, true, ..) if !leaf => {}
                Op::Cand(read, _, place, body) => {
                    let rests = read_candidate(S, [0, *place], || {
                        let rests = run(body, kept, leaf, want);
                        (*read, rests)
                    });
                    want.borrow_mut().push((*place, rests, *read));
                    open |= *read == CandidateRead::Unread
                        || (*read == CandidateRead::Clear && rests)
                        || (*read == CandidateRead::Stands && rests);
                }
                Op::Frame(superseded, body) => {
                    let (rests, frame) = detached(|| run(body, kept, leaf, want));
                    if *superseded {
                        // Its marks travel; its escalations do not.
                        splice_superseded(frame);
                        let _ = rests;
                    } else {
                        splice(frame);
                        open |= rests;
                    }
                }
            }
        }
        open
    }

    fn superseding(ops: &[Op]) -> bool {
        ops.iter().any(|op| match op {
            Op::Frame(s, b) => *s || superseding(b),
            Op::Cand(_, _, _, b) => superseding(b),
            _ => false,
        })
    }

    fn record(ops: &[Op], leaf: bool) -> (Recorded, Vec<(usize, bool, CandidateRead)>) {
        let kept: [Kept<bool>; K] = std::array::from_fn(|_| Kept::new());
        let want = RefCell::new(Vec::new());
        let bracket = Bracket::open();
        run(ops, &kept, leaf, &want);
        (bracket.finish(), want.into_inner())
    }

    #[test]
    fn a_leafs_clear_candidates_move_no_shared_reading() {
        let mut bad = 0;
        let (mut with_clear, mut standing) = (0, 0);
        for seed in 1..60_000u64 {
            let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            for _ in 0..8 {
                r.n(2);
            }
            let mut n = 0;
            let ops: Vec<Op> = (0..3).flat_map(|_| body(&mut r, 3, false, &mut n)).collect();
            let ((witness, _), (leaf, want)) = (record(&ops, false), record(&ops, true));
            with_clear += usize::from(want.len() > 1);
            if witness != leaf {
                bad += 1;
                if bad < 4 {
                    println!("RECORDS PART seed {seed}: {ops:?}");
                }
            }
            if superseding(&ops) {
                continue;
            }
            for (place, rests, read) in want {
                if !rests {
                    continue;
                }
                standing += 1;
                let named = leaf
                    .marks
                    .iter()
                    .filter(|m| m.site.name == "reviewer_search")
                    .filter_map(Mark::candidate)
                    .find(|(_, pair)| pair[1] as usize == place);
                let answered = named.is_none_or(|(r, _)| r.answered());
                if read != CandidateRead::Stands && answered {
                    bad += 1;
                    println!("AN OPEN CANDIDATE READS ANSWERED seed {seed} {place}: {ops:?}");
                }
            }
        }
        println!("{with_clear} programs with candidates, {standing} open candidates");
        assert_eq!(bad, 0);
    }

    /// Claim 3 at the screen's door: a screen that is not clear over an inner
    /// search that left a candidate unread.
    #[test]
    fn a_screen_over_an_unread_inner_candidate_is_unread() {
        let bracket = Bracket::open();
        screen_candidate(S, [0, 0], || {
            read_candidate(INNER, [0, 0], || (CandidateRead::Unread, ()));
            (false, ())
        });
        let outer = bracket.finish().marks.iter().find_map(Mark::candidate);
        assert!(!outer.unwrap().0.answered(), "{outer:?}");
    }
}
