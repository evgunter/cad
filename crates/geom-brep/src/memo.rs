//! **A bounded memo of a pure function**, the one shape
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
//! stale. One whose values outlive the thread that worked them out is a
//! static that every thread reads ([`read_shared`]): what a mesh reads
//! again at each edit, `patch_bound`'s sup tables and the speeds of a
//! projected net's image (`pcurve_cache::speed`).
//!
//! **One capacity rule**: a memo has a room, and it is cleared whole
//! before an entry that would take it past that. The room is a count of
//! [`CAPACITY`] entries ([`Memo::new`]), or of bytes where the entries are
//! large and of many sizes ([`Memo::weighing`]). Clearing whole rather
//! than evicting keeps the memo a map with no recency bookkeeping on the
//! hit path; a cleared memo only costs recomputes, never a different
//! value. Entries read in turn that are together past the room are
//! computed at each read.
//!
//! **What a hit is charged**: what the entry cost from nothing, once in a
//! question ([`geom_core::work::Held`]).
//!
//! **One spelling of a key made of records and lists** ([`Words`]).

use core::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher as _};
use std::sync::{Mutex, PoisonError};
use std::thread::LocalKey;

use geom_core::CertifiedBounds;
use geom_core::work::{Content, Held};

/// The entries a memo with no other room holds.
// work-bound: unspendable — no loop: the size of a memo, past which an entry is worked out again
pub(crate) const CAPACITY: usize = 4096;

/// **What a count of work tells a memo's entries apart by, beside their
/// keys** ([`Held::of`]).
#[derive(Clone, Copy)]
struct Whose {
    /// The function whose values it holds.
    what: &'static str,
    /// What that function reads beside the key ([`Memo::within`]).
    of: u128,
}

impl Whose {
    fn held<K: Hash, V>(self, key: &K, compute: impl FnOnce() -> V) -> Held<V> {
        let content = |to: &mut Content| {
            to.write_u128(self.of);
            key.hash(to);
        };
        Held::of(self.what, content, compute)
    }
}

/// A memo's entries, the room they are held to, and its hit and miss
/// counts.
pub(crate) struct Memo<K, V> {
    whose: Whose,
    map: HashMap<K, Held<V>>,
    /// What the entries weigh together, never past `room` but where one
    /// alone is.
    weight: usize,
    room: usize,
    weigh: fn(&K, &V) -> usize,
    counts: (u64, u64),
}

impl<K, V> Memo<K, V> {
    /// An empty memo of the function `what`, of at most [`CAPACITY`]
    /// entries.
    pub(crate) fn new(what: &'static str) -> Self {
        Self::weighing(what, CAPACITY, |_, _| 1)
    }

    /// An empty memo of the function `what`, held to `room`, an entry's
    /// share what `weigh` says.
    pub(crate) fn weighing(what: &'static str, room: usize, weigh: fn(&K, &V) -> usize) -> Self {
        Self {
            whose: Whose { what, of: 0 },
            map: HashMap::new(),
            weight: 0,
            room,
            weigh,
            counts: (0, 0),
        }
    }

    /// The memo as one table of many, whose function reads, beside a key,
    /// what `of` is the digest of ([`Content::digest`]): a net, where the
    /// keys are ranges of it.
    pub(crate) fn within(mut self, of: u128) -> Self {
        self.whose.of = of;
        self
    }
}

impl<K: Eq + Hash, V: Clone> Memo<K, V> {
    /// The value held at `key`, charged, and counted as a hit or a miss.
    fn hit(&mut self, key: &K) -> Option<V> {
        let hit = self.map.get(key).map(|held| held.read().clone());
        if hit.is_some() {
            self.counts.0 += 1;
        } else {
            self.counts.1 += 1;
        }
        hit
    }

    /// Keeps `held` at `key`, clearing the memo first where it has no
    /// room for it, and answers what the memo then holds there: a key held
    /// already is left as it is.
    fn keep(&mut self, key: K, held: Held<V>) -> V {
        if let Some(held) = self.map.get(&key) {
            return held.read().clone();
        }
        let value = held.read().clone();
        let weight = (self.weigh)(&key, &value);
        if self.weight.saturating_add(weight) > self.room {
            self.map.clear();
            self.weight = 0;
        }
        self.weight = self.weight.saturating_add(weight);
        self.map.insert(key, held);
        value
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

    /// What the key holds in memory.
    pub(crate) const fn bytes(&self) -> usize {
        size_of::<Self>() + self.0.capacity() * size_of::<u64>()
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

/// A bracket in a key that is no [`Words`]: its two ends' bits, NaN at both
/// where it does not certify, whatever its ends.
pub(crate) fn ends_bits(x: geom_core::Interval) -> [u64; 2] {
    let (lo, hi) = geom_core::Bounds::ends(x).map_or((f64::NAN, f64::NAN), geom_core::Ends::pair);
    [lo.to_bits(), hi.to_bits()]
}

/// The memo's value at `key`, or `compute`'s, which is then kept, the
/// memo cleared first where it has no room for it.
pub(crate) fn read<K: Eq + Hash, V: Clone>(
    memo: &'static LocalKey<RefCell<Memo<K, V>>>,
    key: K,
    compute: impl FnOnce() -> V,
) -> V {
    if let Some(hit) = memo.with(|m| m.borrow_mut().hit(&key)) {
        return hit;
    }
    let whose = memo.with(|m| m.borrow().whose);
    let held = whose.held(&key, compute);
    memo.with(|m| m.borrow_mut().keep(key, held))
}

/// [`read`] of a memo that every thread shares. The lock is not held
/// while `compute` runs, so two threads that miss one key at once each
/// compute its value; the first to finish is kept, and both read it.
pub(crate) fn read_shared<K: Eq + Hash, V: Clone>(
    memo: &Mutex<Memo<K, V>>,
    key: K,
    compute: impl FnOnce() -> V,
) -> V {
    // A panic elsewhere leaves no half-written entry: `compute` runs with
    // the lock open.
    let lock = || memo.lock().unwrap_or_else(PoisonError::into_inner);
    let (hit, whose) = {
        let mut held = lock();
        (held.hit(&key), held.whose)
    };
    if let Some(hit) = hit {
        return hit;
    }
    let held = whose.held(&key, compute);
    lock().keep(key, held)
}

/// This thread's hits and misses of `memo` so far.
#[cfg(test)]
pub(crate) fn counts<K, V>(memo: &'static LocalKey<RefCell<Memo<K, V>>>) -> (u64, u64) {
    memo.with(|m| m.borrow().counts)
}

/// What `memo` weighs on this thread.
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
    use std::panic::catch_unwind;
    use std::sync::{LazyLock, Mutex};

    use super::{Memo, Words, counts, read, read_shared};

    /// **A memo holds no more than its room**: values of weight 4
    /// in a room of 10 are held two at a time, the third clearing them,
    /// and one heavier than the room is held alone. Red where the weight is
    /// not counted, or not started again when the memo is cleared.
    #[test]
    fn a_memo_is_cleared_where_it_has_no_room() {
        std::thread_local! {
            static MEMO: core::cell::RefCell<Memo<u8, usize>> =
                core::cell::RefCell::new(Memo::weighing("a test", 10, |_, &w| w));
        }
        let misses = |keys: &[(u8, usize)]| {
            let before = counts(&MEMO).1;
            for &(key, weight) in keys {
                assert_eq!(read(&MEMO, key, || weight), weight);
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

    /// **Two that miss one key together read one value**: the first to
    /// finish is held, and the other is handed it in place of its own. Red
    /// where a reader keeps what it computed.
    #[test]
    fn two_that_miss_a_key_together_read_the_first_value() {
        static MEMO: LazyLock<Mutex<Memo<u8, u8>>> =
            LazyLock::new(|| Mutex::new(Memo::new("a test")));
        let second = read_shared(&MEMO, 1, || {
            assert_eq!(read_shared(&MEMO, 1, || 5), 5, "the first to finish");
            6
        });
        assert_eq!(second, 5);
    }

    /// **A panic leaves a shared memo readable**: one in `compute` finds
    /// the lock open and poisons nothing, and one under the lock poisons it
    /// and the next read still forms and holds its value. Red where the lock
    /// is held over `compute`, or where a poisoned one is refused.
    #[test]
    #[allow(clippy::panic)]
    fn a_panic_leaves_a_shared_memo_readable() {
        static MEMO: LazyLock<Mutex<Memo<u8, u8>>> =
            LazyLock::new(|| Mutex::new(Memo::new("a test")));
        assert!(catch_unwind(|| read_shared(&MEMO, 1, || panic!("forming"))).is_err());
        assert!(!MEMO.is_poisoned(), "the lock is open while it forms");
        let held = catch_unwind(|| {
            let _held = MEMO.lock();
            panic!("holding");
        });
        assert!(held.is_err() && MEMO.is_poisoned());
        assert_eq!(read_shared(&MEMO, 1, || 5), 5, "formed");
        assert_eq!(read_shared(&MEMO, 1, || 6), 5, "and held");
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
