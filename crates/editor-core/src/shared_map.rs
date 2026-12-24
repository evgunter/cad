//! **A map whose copies share what neither has written** ([`SharedMap`]).

use std::collections::BTreeMap;
use std::sync::Arc;

/// **A map, and what each copy of it wrote apart.** A copy shares the
/// entries that stood when it was made, and holds only those that it
/// writes after: so an environment copied for each member of a family
/// costs what the member binds again, and not the document's variables.
///
/// It reads as the one map it stands for, in key order. Which entries are
/// shared says nothing of what it holds, and shows only in what a copy
/// and a comparison cost.
#[derive(Clone)]
pub struct SharedMap<K, V> {
    /// The entries shared with the map's copies.
    shared: Arc<BTreeMap<K, V>>,
    /// What this map holds in place of `shared`'s entry: a value, or none
    /// where it was removed. Empty while `shared` has no other holder,
    /// which writes in place.
    apart: BTreeMap<K, Option<V>>,
}

impl<K, V> Default for SharedMap<K, V> {
    fn default() -> Self {
        Self::from(BTreeMap::new())
    }
}

impl<K, V> From<BTreeMap<K, V>> for SharedMap<K, V> {
    fn from(map: BTreeMap<K, V>) -> Self {
        Self {
            shared: Arc::new(map),
            apart: BTreeMap::new(),
        }
    }
}

impl<K: Ord, V> FromIterator<(K, V)> for SharedMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(entries: I) -> Self {
        Self::from(entries.into_iter().collect::<BTreeMap<K, V>>())
    }
}

impl<K: Ord, V> SharedMap<K, V> {
    /// The value at `key`.
    pub fn get(&self, key: &K) -> Option<&V> {
        match self.apart.get(key) {
            Some(own) => own.as_ref(),
            None => self.shared.get(key),
        }
    }

    /// Whether `key` has a value.
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// Every entry, in key order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        let mut shared = self.shared.iter().peekable();
        let mut apart = self.apart.iter().peekable();
        core::iter::from_fn(move || {
            loop {
                let next = match (shared.peek(), apart.peek()) {
                    (Some((s, _)), Some((a, _))) => s.cmp(a),
                    (Some(_), None) => core::cmp::Ordering::Less,
                    (None, _) => core::cmp::Ordering::Greater,
                };
                if next.is_lt() {
                    return shared.next();
                }
                if next.is_eq() {
                    shared.next();
                }
                let (key, own) = apart.next()?;
                if let Some(value) = own {
                    return Some((key, value));
                }
            }
        })
    }

    /// Every key, in order.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.iter().map(|(key, _)| key)
    }

    /// Whether it holds no entry.
    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }

    /// **Whether this map and `other` hold the same keys, each to values
    /// `same` calls one**, for a `same` that calls every value one with
    /// itself: what the two share is then passed over, so two copies of a
    /// map are compared by what each wrote.
    pub(crate) fn same_by(&self, other: &Self, same: impl Fn(&V, &V) -> bool) -> bool {
        let same = |a: Option<&V>, b: Option<&V>| match (a, b) {
            (Some(a), Some(b)) => same(a, b),
            (None, None) => true,
            (Some(_), None) | (None, Some(_)) => false,
        };
        if Arc::ptr_eq(&self.shared, &other.shared) {
            let mut written = self.apart.keys().chain(other.apart.keys());
            return written.all(|key| same(self.get(key), other.get(key)));
        }
        let (mut a, mut b) = (self.iter(), other.iter());
        loop {
            match (a.next(), b.next()) {
                (None, None) => return true,
                (Some((k, v)), Some((l, w))) if k == l && same(Some(v), Some(w)) => {}
                _ => return false,
            }
        }
    }
}

impl<K: Ord + Clone, V: Clone> SharedMap<K, V> {
    /// The entries, to write in place: this map's own from here on.
    fn own(&mut self) -> &mut BTreeMap<K, V> {
        let apart = core::mem::take(&mut self.apart);
        let own = Arc::make_mut(&mut self.shared);
        for (key, value) in apart {
            match value {
                Some(value) => own.insert(key, value),
                None => own.remove(&key),
            };
        }
        own
    }

    /// `key`'s entry written: `value`, or none.
    fn write(&mut self, key: K, value: Option<V>) {
        if self.apart.is_empty()
            && let Some(own) = Arc::get_mut(&mut self.shared)
        {
            match value {
                Some(value) => own.insert(key, value),
                None => own.remove(&key),
            };
        } else if value.is_some() || self.shared.contains_key(&key) {
            self.apart.insert(key, value);
        } else {
            self.apart.remove(&key);
        }
    }

    /// `value` at `key`, in place of what was there.
    pub fn insert(&mut self, key: K, value: V) {
        self.write(key, Some(value));
    }

    /// No value at `key`.
    pub fn remove(&mut self, key: &K) {
        self.write(key.clone(), None);
    }

    /// The value at `key`, to write.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        if !self.apart.contains_key(key) && Arc::get_mut(&mut self.shared).is_none() {
            let held = self.shared.get(key)?.clone();
            self.apart.insert(key.clone(), Some(held));
        }
        match self.apart.get_mut(key) {
            Some(own) => own.as_mut(),
            None => Arc::get_mut(&mut self.shared)?.get_mut(key),
        }
    }

    /// Every value, to write, in key order.
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.own().values_mut()
    }
}

impl<K: Ord + Clone, V: Clone> Extend<(K, V)> for SharedMap<K, V> {
    fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, entries: I) {
        for (key, value) in entries {
            self.insert(key, value);
        }
    }
}

impl<K: Ord, V> core::ops::Index<&K> for SharedMap<K, V> {
    type Output = V;

    /// The value at `key`.
    ///
    /// # Panics
    ///
    /// Where it holds none, as an ordered map's own index does.
    #[track_caller]
    fn index(&self, key: &K) -> &V {
        match self.get(key) {
            Some(value) => value,
            None => panic!("no entry found for key"),
        }
    }
}

impl<K: Ord, V: PartialEq> PartialEq for SharedMap<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl<K: Ord + core::fmt::Debug, V: core::fmt::Debug> core::fmt::Debug for SharedMap<K, V> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(map: &SharedMap<u8, u8>) -> Vec<(u8, u8)> {
        map.iter().map(|(&k, &v)| (k, v)).collect()
    }

    /// **A copy reads as a map copied whole**, and so does the map it was
    /// made from, whichever of them is written: every write over every
    /// key, against two plain maps written alike. Red for a removal that
    /// leaves the shared entry standing, for a write that reaches the
    /// other copy, and for entries out of order.
    #[test]
    fn a_copy_reads_as_a_map_copied_whole() {
        type Write = fn(&mut SharedMap<u8, u8>, &mut BTreeMap<u8, u8>, u8);
        let writes: [Write; 3] = [
            |shared, plain, k| {
                shared.insert(k, 100 + k);
                plain.insert(k, 100 + k);
            },
            |shared, plain, k| {
                shared.remove(&k);
                plain.remove(&k);
            },
            |shared, plain, k| {
                let (a, b) = (shared.get_mut(&k), plain.get_mut(&k));
                assert_eq!(a, b, "the value at {k}, to write");
                for held in [a, b].into_iter().flatten() {
                    *held += 1;
                }
            },
        ];
        let start: BTreeMap<u8, u8> = [(1, 1), (3, 3), (5, 5)].into();
        for first in writes {
            for second in writes {
                for (k, l) in (0..7).flat_map(|k| (0..7).map(move |l| (k, l))) {
                    let (mut one, mut plain_one) = (SharedMap::from(start.clone()), start.clone());
                    let (mut two, mut plain_two) = (one.clone(), start.clone());
                    first(&mut one, &mut plain_one, k);
                    second(&mut two, &mut plain_two, l);
                    first(&mut two, &mut plain_two, k);
                    for (map, plain) in [(&one, &plain_one), (&two, &plain_two)] {
                        assert!(held(map).into_iter().eq(plain.clone()), "{k} {l}: {map:?}");
                        assert_eq!(map.is_empty(), plain.is_empty());
                        assert_eq!(map, &SharedMap::from(plain.clone()));
                    }
                    let same = one.same_by(&two, |a, b| a == b);
                    assert_eq!(same, plain_one == plain_two, "{k} {l}: {one:?} {two:?}");
                    two.values_mut().for_each(|v| *v += 1);
                    plain_two.values_mut().for_each(|v| *v += 1);
                    assert!(held(&two).into_iter().eq(plain_two), "{k} {l}: {two:?}");
                    assert!(held(&one).into_iter().eq(plain_one), "{k} {l}: {one:?}");
                }
            }
        }
    }

    /// **A copy holds what it wrote, and no more**, and two copies are
    /// compared by it: `same` is asked of the one key written, whatever
    /// the map's size. Red for a copy that takes its own of the entries
    /// at a write, and for a comparison that reads them.
    #[test]
    fn a_copy_costs_what_it_writes() {
        for n in [10u32, 20] {
            let map: SharedMap<u32, u32> = (0..n).map(|k| (k, k)).collect();
            let (mut a, mut b) = (map.clone(), map.clone());
            for copy in [&mut a, &mut b] {
                copy.insert(3, 7);
                assert_eq!(copy.apart.len(), 1, "of {n}");
            }
            let asked = core::cell::Cell::new(0);
            assert!(a.same_by(&b, |a, b| {
                asked.set(asked.get() + 1);
                a == b
            }));
            assert_eq!(asked.get(), 2, "of {n}: the one key, off each copy");
        }
    }
}
