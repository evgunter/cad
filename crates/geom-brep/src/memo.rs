//! **A bounded thread-local memo of a pure function**, the one shape
//! the certification arithmetic's structural memos share (`carrier_net`'s
//! span bases, `pcurve_cache`'s rounds, first-reading spans and twin
//! span hulls, `offset_meters`' span cells cut at a resolution, which
//! the wedge walk's normal-turn bound reads beside each edge of a chart).
//!
//! A memo here holds a pure function's values under a key that is the
//! function's whole input, compared whole (no hash stands for it, so no
//! collision returns another input's value: D9, a hit returns exactly
//! what a miss computes). It lives in a thread-local, so it needs no
//! owner threaded through the doors that read it, and an entry left
//! from another body or document is still that key's value, never
//! stale.
//!
//! **One capacity rule**: a memo holds at most [`CAPACITY`] entries and
//! is cleared whole on reaching it. Clearing whole rather than evicting
//! keeps the memo a map with no recency bookkeeping on the hit path; a
//! cleared memo only costs recomputes, never a different value. A memo
//! whose values are large and of many sizes is held to a weight instead
//! ([`read_weighed`]), cleared the same way.
//!
//! **One spelling of a key made of records and lists** ([`Words`]).

use core::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;
use std::thread::LocalKey;

use geom_core::CertifiedBounds;

/// The most entries any memo holds before it is cleared.
pub(crate) const CAPACITY: usize = 4096;

/// A memo's entries and its hit and miss counts.
pub(crate) struct Memo<K, V> {
    map: HashMap<K, V>,
    /// The entries' weight together ([`read_weighed`]).
    weight: usize,
    counts: (u64, u64),
}

impl<K, V> Memo<K, V> {
    /// An empty memo.
    pub(crate) fn new() -> Self {
        Self {
            map: HashMap::new(),
            weight: 0,
            counts: (0, 0),
        }
    }
}

/// **A key in words**: a pure function's whole input written out, each
/// list behind its length and each variant behind its tag, so the words
/// are read back one way and two inputs that differ write two keys. A
/// number is its bits, never a rounding or a hash of them: `0.0` and
/// `-0.0` are two words.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Words(Vec<u64>);

impl Words {
    /// The key of nothing yet.
    pub(crate) fn new() -> Self {
        Self(Vec::new())
    }

    /// A word that states itself: a tag, or a rule's own key.
    pub(crate) fn word(&mut self, word: u64) {
        self.0.push(word);
    }

    /// A count: a degree, a multiplicity, a list's length.
    pub(crate) fn count(&mut self, n: usize) {
        self.word(u64::try_from(n).unwrap_or(u64::MAX));
    }

    /// A list of counts.
    pub(crate) fn counts(&mut self, ns: &[usize]) {
        self.count(ns.len());
        ns.iter().for_each(|&n| self.count(n));
    }

    /// A list of `f64`s.
    pub(crate) fn floats(&mut self, xs: &[f64]) {
        self.count(xs.len());
        self.0.extend(xs.iter().map(|x| x.to_bits()));
    }

    /// A list of scalars, each its certified bracket's two ends; one
    /// that does not certify is a NaN, which no certified bracket has for
    /// an end, and then its raw ends. A certified scalar's decoration is
    /// not in it (`work/pcert/limb-2s-round-memo-keys-an-uncertified-scalar-as-nan-and-drops-decoration.md`).
    pub(crate) fn scalars<T: CertifiedBounds>(&mut self, xs: &[T]) {
        self.count(xs.len());
        for &x in xs {
            if let Some(x) = x.certified_bracket() {
                self.0.extend([x.lo().to_bits(), x.hi().to_bits()]);
            } else {
                #[expect(
                    clippy::disallowed_methods,
                    reason = "carried: a key, whose NaN beside the ends says they do not certify"
                )]
                let ends = x.unasked_ends();
                let (lo, hi) = ends.unwrap_or((f64::NAN, f64::NAN));
                self.0.extend([f64::NAN, lo, hi].map(f64::to_bits));
            }
        }
    }

    /// A variant behind its tag, with the scalars it holds.
    pub(crate) fn variant<T: CertifiedBounds>(&mut self, tag: u64, holds: &[T]) {
        self.word(tag);
        self.scalars(holds);
    }
}

/// The memo's value at `key`, or `compute`'s, which is then kept
/// (clearing the memo first where it holds [`CAPACITY`] entries).
pub(crate) fn read<K: Eq + Hash, V: Clone>(
    memo: &'static LocalKey<RefCell<Memo<K, V>>>,
    key: K,
    compute: impl FnOnce() -> V,
) -> V {
    read_weighed(memo, key, (CAPACITY, |_| 1), compute)
}

/// [`read`] of a memo held to the weight `most`, each value's what
/// `weigh` says: the memo is cleared before a value that would take it
/// past `most`, so it holds that much, or one heavier value alone.
pub(crate) fn read_weighed<K: Eq + Hash, V: Clone>(
    memo: &'static LocalKey<RefCell<Memo<K, V>>>,
    key: K,
    (most, weigh): (usize, impl FnOnce(&V) -> usize),
    compute: impl FnOnce() -> V,
) -> V {
    let hit = memo.with(|m| {
        let mut m = m.borrow_mut();
        let hit = m.map.get(&key).cloned();
        if hit.is_some() {
            m.counts.0 += 1;
        } else {
            m.counts.1 += 1;
        }
        hit
    });
    if let Some(hit) = hit {
        return hit;
    }
    let value = compute();
    let weight = weigh(&value);
    memo.with(|m| {
        let mut m = m.borrow_mut();
        if m.weight.saturating_add(weight) > most {
            m.map.clear();
            m.weight = 0;
        }
        m.weight = m.weight.saturating_add(weight);
        m.map.insert(key, value.clone());
    });
    value
}

/// This thread's hits and misses of `memo` so far.
#[cfg(test)]
pub(crate) fn counts<K, V>(memo: &'static LocalKey<RefCell<Memo<K, V>>>) -> (u64, u64) {
    memo.with(|m| m.borrow().counts)
}

/// What `memo` holds on this thread, weighed ([`read_weighed`]).
#[cfg(test)]
pub(crate) fn weight<K, V>(memo: &'static LocalKey<RefCell<Memo<K, V>>>) -> usize {
    memo.with(|m| m.borrow().weight)
}

/// Empties this thread's `memo`, so the next read of every key
/// computes.
#[cfg(test)]
pub(crate) fn clear<K, V>(memo: &'static LocalKey<RefCell<Memo<K, V>>>) {
    memo.with(|m| {
        let mut m = m.borrow_mut();
        m.map.clear();
        m.weight = 0;
    });
}

#[cfg(test)]
mod tests {
    use super::{Memo, Words, counts, read_weighed};

    /// **A weighed memo holds no more than its weight**: values of weight 4
    /// under a most of 10 are held two at a time, the third clearing them,
    /// and one heavier than the most is held alone. Red where the weight is
    /// not counted, or not started again when the memo is cleared.
    #[test]
    fn a_weighed_memo_is_cleared_at_its_weight() {
        std::thread_local! {
            static MEMO: core::cell::RefCell<Memo<u8, usize>> =
                core::cell::RefCell::new(Memo::new());
        }
        let misses = |keys: &[(u8, usize)]| {
            let before = counts(&MEMO).1;
            for &(key, weight) in keys {
                assert_eq!(read_weighed(&MEMO, key, (10, |&w| w), || weight), weight);
            }
            counts(&MEMO).1 - before
        };
        assert_eq!(misses(&[(0, 4), (1, 4), (0, 4), (1, 4)]), 2, "two are held");
        assert_eq!(
            misses(&[(2, 4), (2, 4), (0, 4)]),
            2,
            "the third clears them"
        );
        assert_eq!(misses(&[(2, 4), (0, 4)]), 0, "and two are held again");
        assert_eq!(misses(&[(3, 11), (3, 11)]), 1, "a heavy one is held alone");
        assert_eq!(misses(&[(0, 4), (3, 11)]), 2, "until the next");
    }

    /// **A list's end is in its key**: one run of numbers cut into two
    /// lists at every place, an empty list among them, writes a key per
    /// cut, for each kind of list. Red under a list written without its
    /// length.
    #[test]
    fn a_number_moved_across_a_list_boundary_is_another_key() {
        let two = |write: &dyn Fn(&mut Words, core::ops::Range<usize>)| -> Vec<Words> {
            (0..=3)
                .map(|cut| {
                    let mut k = Words::new();
                    write(&mut k, 0..cut);
                    write(&mut k, cut..3);
                    k
                })
                .collect()
        };
        for (list, keys) in [
            ("floats", two(&|k, r| k.floats(&[0.5; 3][r]))),
            ("counts", two(&|k, r| k.counts(&[2; 3][r]))),
            ("scalars", two(&|k, r| k.scalars(&[0.5; 3][r]))),
            ("variants", two(&|k, r| k.variant(7, &[0.5; 3][r]))),
        ] {
            for (i, a) in keys.iter().enumerate() {
                for b in &keys[..i] {
                    assert_ne!(a, b, "{list} cut at two places");
                }
            }
        }
    }

    /// **A variant's tag is in its key.** Red under a variant written
    /// without it.
    #[test]
    fn a_variants_tag_is_in_its_key() {
        let of = |tag| {
            let mut k = Words::new();
            k.variant(tag, &[0.5]);
            k
        };
        assert_ne!(of(1), of(2));
    }
}
