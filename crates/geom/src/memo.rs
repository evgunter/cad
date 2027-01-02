//! **What a spline, or a cover's chain, remembers of its own readings.**
//! Two kinds, both functions of the fields beside them, so neither can go
//! stale: nothing mutates a spline's after construction, and a chain drops
//! its reading where an operand joins (`cover::Chain::joined`, the one
//! place that changes what a kept reading was read from).
//!
//! - a reading of the whole taken once per value: a spline's meter, its
//!   rounding scale, or its image at another scalar, which is its
//!   projection or its brackets, and a chain's extent ([`session_memo`]);
//! - an opt-in table of readings keyed by a parameter range's exact bits
//!   ([`Table`], [`kept`]): a net's restrictions, and a curve's cover over
//!   a window. Switched on only for a chart or an edge that lives as long
//!   as one question.
//!
//! **What is read again is charged what it cost** ([`Held`]), and it is
//! known by the numbers it was read from, so two equal splines built apart
//! are charged once in a question.

use std::collections::HashMap;
use std::hash::{Hash, Hasher as _};
use std::sync::{Mutex, OnceLock, PoisonError};

use geom_core::work::{Content, Held, OnceShared};

/// A memoised reading: `compute` afresh inside a symbolic
/// session, `cell`'s value outside one (filled on first read). A
/// session's table holds the nodes built under it, and a node minted
/// under no session is in it an unknown of its own
/// (`geom_core::sym`, "No session, no tier"), so a memo served across
/// that boundary would change what the session decides; inside one
/// nothing the reading mints is kept.
///
/// `what` names the reading, and `content` writes all that it is read from.
pub(crate) fn session_memo<V: Clone>(
    cell: &OnceLock<Held<V>>,
    what: &'static str,
    content: impl FnOnce(&mut Content),
    compute: impl FnOnce() -> V,
) -> V {
    if geom_core::sym::session_installed() {
        return compute();
    }
    cell.get_or_init(|| Held::of(what, content, compute))
        .read()
        .clone()
}

/// [`session_memo`] of a reading that is known by its cell.
pub(crate) fn session_memo_here<V: Clone>(cell: &OnceShared<V>, compute: impl FnOnce() -> V) -> V {
    if geom_core::sym::session_installed() {
        return compute();
    }
    cell.get_or_init(compute).clone()
}

/// Writes a spline by its own digest ([`crate::NurbsCurve3`]'s and the
/// surface's `content`), worked out once for each value.
pub(crate) fn by_digest(digest: impl FnOnce() -> u128) -> impl FnOnce(&mut Content) {
    |to| to.write_u128(digest())
}

/// Readings keyed by their arguments' exact bits: two keys are one
/// entry only when every bound is the same `f64`.
pub(crate) struct Table<K, V>(Mutex<HashMap<K, Held<V>>>);

impl<K, V> Default for Table<K, V> {
    fn default() -> Self {
        Self(Mutex::new(HashMap::new()))
    }
}

impl<K: Eq + Hash, V: Clone> Table<K, V> {
    /// `self[key]`, computed on its first read and served after. The
    /// lock is not held while `compute` runs, so a race computes twice
    /// and keeps one of two equal answers.
    fn get_or(
        &self,
        (what, of): (&'static str, impl FnOnce() -> u128),
        key: K,
        compute: impl FnOnce() -> V,
    ) -> V {
        let lock = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(hit) = lock().get(&key) {
            return hit.read().clone();
        }
        let content = |to: &mut Content| {
            to.write_u128(of());
            key.hash(to);
        };
        let held = Held::of(what, content, compute);
        lock().entry(key).or_insert(held).read().clone()
    }

    pub(crate) fn len(&self) -> usize {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).len()
    }
}

/// `read()` through `memo`'s table for `key` where a memo is kept, and
/// afresh where none is. `of` names the reading, and digests the spline
/// that it is of.
pub(crate) fn kept<M, K: Eq + Hash, V: Clone>(
    memo: Option<&M>,
    table: impl FnOnce(&M) -> &Table<K, V>,
    of: (&'static str, impl FnOnce() -> u128),
    key: K,
    read: impl FnOnce() -> V,
) -> V {
    match memo {
        Some(m) => table(m).get_or(of, key, read),
        None => read(),
    }
}
