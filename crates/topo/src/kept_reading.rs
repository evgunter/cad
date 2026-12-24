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
