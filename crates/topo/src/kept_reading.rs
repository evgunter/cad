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
    use geom_core::k_stats::{Bracket, CandidateRead, SearchSite, read_candidate};
    use geom_core::{Band, Margin, Tol};

    use super::Kept;
    use crate::separating::SeparatingRead;
    use crate::validate::decide;

    /// **A reading first asked for by a clear candidate still leaves its
    /// decisions with the next to ask**: the clear one takes its own copy
    /// off the record, and the later ask leaves what taking the reading
    /// there would. Red where only the first ask records it.
    #[test]
    fn a_reading_a_clear_candidate_took_first_is_on_the_next_ones_record() {
        const SEARCH: SearchSite = SearchSite::new("kept_reading_search", "the test's search");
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
        const SEARCH: SearchSite = SearchSite::new("kept_reading_search", "the test's search");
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
}
