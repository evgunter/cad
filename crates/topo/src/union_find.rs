//! **Classes of keys joined two at a time**: which keys a run of ties
//! makes one. The Boolean joins point keys, records and vertices through it.

use std::collections::BTreeMap;

/// A union-find over keys, as a parent map: a key with no entry is its
/// own root, and a class is rooted at its smallest key.
pub(crate) struct Roots<K>(BTreeMap<K, K>);

impl<K: Ord + Copy> Roots<K> {
    pub(crate) fn new() -> Self {
        Self(BTreeMap::new())
    }

    pub(crate) fn find(&self, mut k: K) -> K {
        while let Some(&up) = self.0.get(&k) {
            k = up;
        }
        k
    }

    /// The keys joined under another: every member of a class but its root.
    pub(crate) fn joined(&self) -> impl Iterator<Item = K> + '_ {
        self.0.keys().copied()
    }

    /// Joins the classes of `a` and `b`; `false` where they were one.
    pub(crate) fn union(&mut self, a: K, b: K) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            self.0.insert(ra.max(rb), ra.min(rb));
        }
        ra != rb
    }
}
