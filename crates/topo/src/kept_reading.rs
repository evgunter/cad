//! **A reading several readers share** ([`Kept`]).

use std::cell::OnceCell;

use geom_core::k_stats::{Replayable, replay_or_derive, run_replayable};

/// **A reading held from its first ask, with the decisions it stands
/// on**: every ask leaves in its own decision frame what taking the
/// reading there would ([`replay_or_derive`]), so which reader asks first
/// shows in no record, and a search that drops what a
/// clear pair decided ([`geom_core::k_stats::read_candidate`]) drops it
/// for that pair alone.
#[derive(Debug)]
pub(crate) struct Kept<V>(OnceCell<(V, Replayable)>);

impl<V> Kept<V> {
    pub(crate) const fn new() -> Self {
        Self(OnceCell::new())
    }

    /// The reading, `derive`'s on the first ask. Every ask hands in the
    /// one derivation: what it reads is held beside the reading.
    pub(crate) fn get(&self, derive: impl FnOnce() -> V) -> &V {
        if let Some((value, record)) = self.0.get() {
            // Where the record does not stand for a derivation in this
            // scope, the reading is taken again for what it records.
            let _ = replay_or_derive(Some(((), record)), || drop(derive()), |(), ()| true);
            return value;
        }
        let (value, record) = run_replayable(derive);
        &self.0.get_or_init(|| (value, record)).0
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
}
