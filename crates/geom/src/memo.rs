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

/// A spline's memoised reading: `compute` afresh inside a symbolic
/// session, `cell`'s value outside one (filled on first read). A
/// session's table holds the nodes built under it, and a node minted
/// under no session is in it an unknown of its own
/// (`geom_core::sym`, "No session, no tier"), so a memo served across
/// that boundary would change what the session decides; inside one
/// nothing the reading mints is kept.
pub(crate) fn session_memo<V: Clone>(cell: &Held<V>, compute: impl FnOnce() -> V) -> V {
    if geom_core::sym::session_installed() {
        return compute();
    }
    cell.get_or_init(compute).clone()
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

/// Scratch: a cell whose value is an entry of the recorder's ([`steplog`]): a
/// clone's is another, of the same counts.
pub(crate) struct Held<V> {
    of: OnceLock<V>,
    epoch: AtomicU64,
    id: AtomicU32,
    like: AtomicU32,
}
use geom_core::steplog;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
impl<V: Clone> Clone for Held<V> {
    fn clone(&self) -> Self {
        let id = self.id.load(Relaxed);
        Self {
            of: self.of.clone(),
            epoch: self.epoch.load(Relaxed).into(),
            id: 0.into(),
            like: (if id == 0 { self.like.load(Relaxed) } else { id }).into(),
        }
    }
}
impl<V> Held<V> {
    pub(crate) const fn new() -> Self {
        Self { of: OnceLock::new(), epoch: AtomicU64::new(0), id: AtomicU32::new(0), like: AtomicU32::new(0) }
    }
    #[allow(dead_code)]
    pub(crate) fn get(&self) -> Option<&V> {
        self.of.get()
    }
    #[allow(dead_code)]
    pub(crate) fn set(&self, v: V) -> Result<(), V> {
        self.of.set(v)
    }
    fn id(&self) -> u32 {
        let id = self.id.load(Relaxed);
        if id != 0 {
            return id;
        }
        let id = match self.like.load(Relaxed) {
            0 => steplog::held(core::any::type_name::<V>()),
            like => steplog::held_like(like),
        };
        self.id.store(id, Relaxed);
        id
    }
    pub(crate) fn get_or_init(&self, compute: impl FnOnce() -> V) -> &V {
        let id = self.id();
        let now = steplog::epoch();
        let before = self.epoch.swap(now, Relaxed);
        if let Some(v) = self.of.get() {
            let again = before != now;
            if again {
                // The scope's first read of it, as if nothing had been held.
                let computing = steplog::computing(id);
                drop(compute());
                drop(computing);
            }
            steplog::read(id, !again);
            return v;
        }
        let v = self.of.get_or_init(|| {
            let computing = steplog::computing(id);
            let v = compute();
            drop(computing);
            v
        });
        steplog::read(id, false);
        v
    }
}
impl<V> Default for Held<V> {
    fn default() -> Self {
        Self::new()
    }
}
