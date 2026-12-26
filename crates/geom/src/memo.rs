//! **What a spline remembers of its own readings.** Two kinds, both
//! functions of fields nothing mutates after construction, so neither can
//! go stale:
//!
//! - a reading of the whole spline taken once per value: a meter, its
//!   rounding scale, or its image at another scalar, which is its
//!   projection or its brackets ([`session_memo`]);
//! - an opt-in table of readings keyed by a parameter range's exact bits
//!   ([`Table`], [`kept`]): a net's restrictions, and a curve's cover over
//!   a window. Switched on only for a chart or an edge that lives as long
//!   as one question.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Mutex, OnceLock, PoisonError};

/// **One reading, and the table it was made under**: that of the
/// symbolic session it was read in ([`geom_core::sym::table`]), `None`
/// outside one.
#[derive(Clone, Debug)]
pub(crate) struct Kept<V>(OnceLock<(Option<u64>, V)>);

impl<V> Default for Kept<V> {
    fn default() -> Self {
        Self(OnceLock::new())
    }
}

impl<V> Kept<V> {
    /// The reading held, whatever it was made under.
    #[cfg(test)]
    pub(crate) fn get(&self) -> Option<&V> {
        self.0.get().map(|(_, v)| v)
    }
}

/// A spline's memoised reading: `cell`'s where it was made under the
/// table that is installed now, and `compute` afresh where it was not.
/// The first reading is the one held.
pub(crate) fn session_memo<V: Clone>(cell: &Kept<V>, compute: impl FnOnce() -> V) -> V {
    let table = geom_core::sym::table();
    // EXPERIMENT switch.
    if table.is_some() && std::env::var_os("ZZMEMO").is_none() {
        return compute();
    }
    match cell.0.get() {
        Some((made, held)) if *made == table => return held.clone(),
        Some(_) => return compute(),
        None => {}
    }
    let made = compute();
    let _ = cell.0.set((table, made.clone()));
    made
}

/// Readings keyed by their arguments' exact bits: two keys are one
/// entry only when every bound is the same `f64`.
pub(crate) struct Table<K, V>(Mutex<HashMap<K, V>>);

impl<K, V> Default for Table<K, V> {
    fn default() -> Self {
        Self(Mutex::new(HashMap::new()))
    }
}

impl<K: Eq + Hash, V: Clone> Table<K, V> {
    /// `self[key]`, computed on its first read and served after. The
    /// lock is not held while `compute` runs, so a race computes twice
    /// and keeps one of two equal answers.
    fn get_or(&self, key: K, compute: impl FnOnce() -> V) -> V {
        let lock = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(hit) = lock().get(&key) {
            return hit.clone();
        }
        let value = compute();
        lock().entry(key).or_insert(value).clone()
    }

    pub(crate) fn len(&self) -> usize {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).len()
    }
}

/// `read()` through `memo`'s table for `key` where a memo is kept, and
/// afresh where none is.
pub(crate) fn kept<M, K: Eq + Hash, V: Clone>(
    memo: Option<&M>,
    table: impl FnOnce(&M) -> &Table<K, V>,
    key: K,
    read: impl FnOnce() -> V,
) -> V {
    match memo {
        Some(m) => table(m).get_or(key, read),
        None => read(),
    }
}
