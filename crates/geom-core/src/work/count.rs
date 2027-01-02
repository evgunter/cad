//! **What a question's work comes to** (DESIGN `[failure]`, "Work is
//! counted where it is done, in one unit").
//!
//! *The unit, today*: one for an operation on intervals
//! ([`interval_transcendentals::operations`]), two for a test of a number
//! against the tolerance (`k_stats`' one classification), and one for each
//! round of a search ([`Search::round`]). Plain `f64` arithmetic, symbolic
//! arithmetic and allocations are not in it.
//!
//! # How a count is taken
//!
//! Each thread's work is one number that only grows. A **tally** is the
//! account of one stretch of work: the difference of two readings of that
//! number, and the kept results that the stretch read ([`Held`]), each
//! once. Three things open one:
//!
//! - **A question**: the outermost [`Search`] open where it begins. It is
//!   charged for a kept result when it first reads it, and for each that
//!   that one was worked out from.
//! - **A result being worked out to be kept.** It is counted as if nothing
//!   were open around it, so what it holds is the same whoever asked for
//!   it first, and its work is taken out of the stretch around it, which
//!   then reads it as it would read one that was there before.
//! - **A job of a parallel map** (`k_stats::Spawner`). Its work is taken
//!   out of whatever the thread it runs on was doing, and is given to the
//!   thread that asked for it, in the order of the jobs.
//!
//! So a question's count is its own work and the sum over a *set* of
//! entries. Neither turns on what was kept before, on which thread ran a
//! part, or on the order that the parts ended in.
//!
//! **It reports and refuses nothing**: no answer reads it.

use core::cell::{Cell, RefCell};
use core::hash::{BuildHasherDefault, Hasher};
use core::marker::PhantomData;
use core::panic::Location;
use core::sync::atomic::{AtomicU64, Ordering};
use std::collections::HashSet;
use std::sync::Arc;

use super::Content;

std::thread_local! {
    /// The work of this thread that is not interval arithmetic, less what
    /// was taken out of it for another account ([`tallied`]). Modulo
    /// 2^64, as [`done`] is.
    static REST: Cell<u64> = const { Cell::new(0) };
    /// How many searches are open in this thread's tally.
    static SEARCHES: Cell<u32> = const { Cell::new(0) };
    /// The tally that this thread's work goes to.
    // kept-result: free — the count itself
    static TALLY: RefCell<Tally> = const { RefCell::new(Tally::new(false, false)) };
}

/// The work that this thread's tally has been given, from some start:
/// only a difference of two readings says anything.
fn done() -> u64 {
    interval_transcendentals::operations().wrapping_add(REST.with(Cell::get))
}

/// Adds `n` to this thread's work.
#[inline]
fn add(n: u64) {
    REST.with(|r| r.set(r.get().wrapping_add(n)));
}

/// Counts one test of a number against the tolerance.
#[inline]
pub(crate) fn tested() {
    add(2);
}

/// A 128-bit digest is its own hash.
#[derive(Default)]
struct Digest(u64);

impl Hasher for Digest {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_u8(*b));
    }

    fn write_u8(&mut self, i: u8) {
        self.0 = self.0.rotate_left(8) ^ u64::from(i);
    }

    #[allow(clippy::cast_possible_truncation)]
    fn write_u128(&mut self, i: u128) {
        self.0 = i as u64;
    }
}

type Ids = HashSet<u128, BuildHasherDefault<Digest>>;

/// **What a kept result cost from nothing**: its own work, and the kept
/// results that it read.
#[derive(Debug)]
struct Entry {
    /// What it was worked out from ([`Content`]), or the cell that holds it.
    id: u128,
    /// Its own work, without what it read.
    work: u64,
    /// The entries that it read, each once.
    reads: Box<[Arc<Entry>]>,
    /// The questions that working it out opened.
    asked: Box<[Asked]>,
}

/// A chain of entries is let go one after another: each holds the last
/// share of the next, and dropping them by the fields' own glue would take
/// a stack frame a link.
impl Drop for Entry {
    fn drop(&mut self) {
        let mut due: Vec<Arc<Self>> = core::mem::take(&mut self.reads).into_vec();
        while let Some(next) = due.pop() {
            if let Some(mut last) = Arc::into_inner(next) {
                due.extend(core::mem::take(&mut last.reads));
            }
        }
    }
}

/// **A question that was asked, and what it cost.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The search that opened it, by where it is opened.
    pub at: &'static Location<'static>,
    /// Its work, in the one unit (module docs).
    pub work: u64,
}

/// The account of one stretch of work.
struct Tally {
    /// Whether it is a part of a question that is open elsewhere, so that
    /// no search in it opens one.
    inside: bool,
    /// Whether it is read once it ends, by who holds what it read.
    settles: bool,
    /// The question open in it.
    question: Option<Question>,
    /// The entries that it read, each once, where it settles.
    reads: Vec<Arc<Entry>>,
    read: Ids,
    /// The questions that it asked, where it settles.
    asked: Vec<Asked>,
}

/// An open question.
#[derive(Debug)]
struct Question {
    at: &'static Location<'static>,
    /// [`done`] when it opened.
    from: u64,
    /// What it has been charged for kept results.
    kept: u64,
    /// The entries that it was charged for.
    charged: Ids,
}

impl Question {
    /// Charges `entry` and all that it was worked out from, each once.
    fn charge(&mut self, entry: &Arc<Entry>) {
        if !self.charged.insert(entry.id) {
            return;
        }
        self.kept = self.kept.saturating_add(entry.work);
        let mut due: Vec<&Arc<Entry>> = entry.reads.iter().collect();
        while let Some(next) = due.pop() {
            if self.charged.insert(next.id) {
                self.kept = self.kept.saturating_add(next.work);
                due.extend(&next.reads);
            }
        }
    }
}

impl Tally {
    const fn new(inside: bool, settles: bool) -> Self {
        Self {
            inside,
            settles,
            question: None,
            reads: Vec::new(),
            read: Ids::with_hasher(BuildHasherDefault::new()),
            asked: Vec::new(),
        }
    }

    /// Takes a read of `entry`, and says whether it is the first here.
    fn take(&mut self, entry: &Arc<Entry>) -> bool {
        if let Some(question) = &mut self.question {
            question.charge(entry);
        }
        let first = self.settles && self.read.insert(entry.id);
        if first {
            self.reads.push(Arc::clone(entry));
        }
        first
    }

    /// Whether a search opened now would belong to a question.
    const fn within(&self) -> bool {
        self.inside || self.question.is_some()
    }

    /// A read of a kept result by what this tally is of. The questions
    /// that working it out opened are its reader's too, unless they were
    /// asked inside one of its own.
    fn read(&mut self, entry: &Arc<Entry>) {
        if self.take(entry) && !self.within() {
            self.asked.extend_from_slice(&entry.asked);
        }
    }
}

/// What a tally comes to once its work has ended.
struct Told {
    work: u64,
    reads: Vec<Arc<Entry>>,
    asked: Vec<Asked>,
}

/// **`f` on a tally of its own**, whose work is taken out of the one
/// around it. On an unwind that one is put back, and nothing is told.
fn tallied<R>(inside: bool, f: impl FnOnce() -> R) -> (R, Told) {
    struct Around {
        tally: Option<Tally>,
        searches: u32,
        from: u64,
    }
    impl Around {
        /// Puts the outer tally back, and gives the inner one and its work.
        fn back(&mut self) -> Option<(Tally, u64)> {
            let outer = self.tally.take()?;
            let work = done().wrapping_sub(self.from);
            SEARCHES.with(|s| s.set(self.searches));
            add(work.wrapping_neg());
            Some((TALLY.with(|t| t.replace(outer)), work))
        }
    }
    impl Drop for Around {
        fn drop(&mut self) {
            let _ = self.back();
        }
    }
    let mut around = Around {
        tally: Some(TALLY.with(|t| t.replace(Tally::new(inside, true)))),
        searches: SEARCHES.with(|s| s.replace(0)),
        from: done(),
    };
    let out = f();
    let (inner, work) = around
        .back()
        .unwrap_or_else(|| unreachable!("the outer tally is taken back once"));
    let told = Told {
        work,
        reads: inner.reads,
        asked: inner.asked,
    };
    (out, told)
}

/// **A search**: a loop that refines, or goes on trying, until something
/// settles, so that its input does not tell its length. The outermost one
/// open is a question, and every search inside it is a part of that.
///
/// It is open until it is dropped. One dropped by an unwind is no question
/// that was asked.
#[derive(Debug)]
#[must_use = "the search is over once this is dropped"]
pub struct Search {
    /// Its tally is this thread's.
    _here: PhantomData<*const ()>,
}

impl Search {
    /// Opens a search, which the place that calls this names: a loop that
    /// others hand their work to (`crate::bisect`) hands on its caller's.
    #[track_caller]
    pub fn open() -> Self {
        let at = Location::caller();
        let around = SEARCHES.with(|s| s.replace(s.get() + 1));
        if around == 0 {
            TALLY.with(|t| {
                let mut t = t.borrow_mut();
                if !t.inside {
                    t.question = Some(Question {
                        at,
                        from: done(),
                        kept: 0,
                        charged: Ids::default(),
                    });
                }
            });
        }
        Self { _here: PhantomData }
    }

    /// Counts one round of it: at least one, whatever the round does, so
    /// that a round of plain `f64` arithmetic is not free.
    #[inline]
    pub fn round(&self) {
        add(1);
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        let left = SEARCHES.with(|s| {
            s.set(s.get().saturating_sub(1));
            s.get()
        });
        if left > 0 {
            return;
        }
        TALLY.with(|t| {
            let mut t = t.borrow_mut();
            let Some(q) = t.question.take() else { return };
            if t.settles && !std::thread::panicking() {
                let work = done().wrapping_sub(q.from).saturating_add(q.kept);
                t.asked.push(Asked { at: q.at, work });
            }
        });
    }
}

/// **What a kept result cost from nothing**, held beside it: `None` where
/// working it out counted nothing.
///
/// It says nothing of the result, so two are always equal and a text does
/// not show it: kept results are compared by both.
#[derive(Clone)]
pub(crate) struct Cost(Option<Arc<Entry>>);

impl PartialEq for Cost {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl core::fmt::Debug for Cost {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("_")
    }
}

impl Default for Cost {
    fn default() -> Self {
        Self::NOTHING
    }
}

impl Cost {
    pub(crate) const NOTHING: Self = Self(None);

    /// `work()`, and its cost, not charged yet: the entry is `id`'s, which
    /// is asked only where the work counted something.
    pub(crate) fn of<V>(work: impl FnOnce() -> V, id: impl FnOnce() -> u128) -> (V, Self) {
        let (value, told) = tallied(false, work);
        let nothing = told.work == 0 && told.reads.is_empty() && told.asked.is_empty();
        let entry = (!nothing).then(|| {
            // Only a miss writes its input, so that is no part of what the
            // question costs.
            let id = uncounted(id);
            Arc::new(Entry {
                id,
                work: told.work,
                reads: told.reads.into_boxed_slice(),
                asked: told.asked.into_boxed_slice(),
            })
        });
        (value, Self(entry))
    }

    /// The entry's identity.
    pub(crate) fn id(&self) -> Option<u128> {
        self.0.as_ref().map(|entry| entry.id)
    }

    /// Charges it to the question open here, where that has not been
    /// charged for it.
    pub(crate) fn charge(&self) {
        if let Some(entry) = &self.0 {
            TALLY.with(|t| t.borrow_mut().read(entry));
        }
    }
}

/// An identity that no other entry has: a cell's, or a table's whose entries
/// may be let go and read again inside one operation, which writes it into
/// each one's content ([`Held::of`]).
pub fn fresh_id() -> u128 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let mut cell = Content::of("a cell");
    cell.word(NEXT.fetch_add(1, Ordering::Relaxed));
    cell.bits()
}

/// `f`, which no tally counts: an instrument's own work, or a check's.
pub(crate) fn uncounted<R>(f: impl FnOnce() -> R) -> R {
    tallied(true, f).0
}

/// **A kept result, with what it cost**: the one door between a store and
/// whoever reads from it. The value is reached by [`Self::read`] alone,
/// which charges it, so a store of these cannot hand one out for nothing.
/// (A derivation kept with its decisions is charged where they are
/// replayed: `k_stats::Replayable`.)
///
/// `scripts/gates/kept-results-are-charged.sh` finds a store that holds
/// something else.
#[derive(Clone, Debug)]
pub struct Held<V> {
    value: V,
    cost: Cost,
}

impl<V> Held<V> {
    /// **`work()`, known by its content**: the function `what`, whose whole
    /// input `content` writes ([`Content`]). Two results of one function
    /// from one input are one entry, wherever each is kept. `content` is
    /// asked only where the work counted something.
    pub fn of(
        what: &'static str,
        content: impl FnOnce(&mut Content),
        work: impl FnOnce() -> V,
    ) -> Self {
        let (value, cost) = Cost::of(work, || Content::digest(what, content));
        Self { value, cost }
    }

    /// **`work()`, known by the cell that keeps it**: for one that lives
    /// and dies inside one operation, so that no history decides whether
    /// two readers share it, and whose input would be dear to write out (a
    /// body). A result that outlives its operation is [`Self::of`]'s.
    pub fn here(work: impl FnOnce() -> V) -> Self {
        let (value, cost) = Cost::of(work, fresh_id);
        Self { value, cost }
    }

    /// The value, charged to the question open here where it has not been
    /// charged for it.
    pub fn read(&self) -> &V {
        self.cost.charge();
        &self.value
    }
}

/// **A question whose work is done in turns**, others' between them: the
/// second way to open one, beside [`Search::open`].
///
/// *When it may be used*: for a walk that refines several subjects a round
/// of each at a time, until its own answer settles on them all, where the
/// caller asks one question of each subject. A [`Search`] is open for as
/// long as it lives, so one of each would charge the first for the rounds
/// of all. Where a question's work can be done in one stretch, it is a
/// [`Search`].
///
/// *What holds it*: between two turns it is paused, and its count is a
/// value of its own that only [`Self::turn`] reaches, so nothing is charged
/// to it then. It ends at [`Self::end`]. One dropped while it is paused is
/// a walk that forgot a question, and one that takes a turn inside another
/// question than it was opened in would be charged twice: both are errors
/// that a debug build panics on.
///
/// Inside a question that is open already it is none of its own: its work is
/// that one's.
#[derive(Debug)]
#[must_use = "a question in turns is ended"]
pub struct InTurns {
    /// Its count so far; `None` where it is a part of the question around it.
    counted: Option<Question>,
    ended: bool,
    /// Its tally is this thread's.
    _here: PhantomData<*const ()>,
}

impl InTurns {
    /// Opens it, named by the place that calls this ([`Search::open`]).
    #[track_caller]
    pub fn open() -> Self {
        let at = Location::caller();
        let inside = TALLY.with(|t| t.borrow().within());
        Self {
            counted: (!inside).then(|| Question {
                at,
                from: 0,
                kept: 0,
                charged: Ids::default(),
            }),
            ended: false,
            _here: PhantomData,
        }
    }

    /// `f`, one turn of it.
    pub fn turn<R>(&mut self, f: impl FnOnce() -> R) -> R {
        debug_assert_eq!(
            TALLY.with(|t| t.borrow().within()),
            self.counted.is_none(),
            "a question takes its turns where it was opened"
        );
        let Some(question) = &mut self.counted else {
            return f();
        };
        let (out, told) = tallied(true, f);
        question.kept = question.kept.saturating_add(told.work);
        told.reads.iter().for_each(|entry| question.charge(entry));
        Job(told).settle();
        out
    }

    /// Ends it: it is asked, and takes no turn more.
    pub fn end(mut self) {
        self.ended = true;
        if let Some(q) = self.counted.take() {
            TALLY.with(|t| {
                let mut t = t.borrow_mut();
                if t.settles {
                    t.asked.push(Asked {
                        at: q.at,
                        work: q.kept,
                    });
                }
            });
        }
    }
}

impl Drop for InTurns {
    fn drop(&mut self) {
        debug_assert!(
            self.ended || std::thread::panicking(),
            "a question left paused: {:?}",
            self.counted.as_ref().map(|q| q.at)
        );
    }
}

/// The two cells of this module, over the standard library's one-thread and
/// shared ones.
macro_rules! once {
    ($(#[$doc:meta])* $Once:ident, $Cell:ty) => {
        $(#[$doc])*
        #[derive(Clone, Debug)]
        pub struct $Once<V>($Cell);

        impl<V> Default for $Once<V> {
            fn default() -> Self {
                Self::new()
            }
        }

        impl<V> $Once<V> {
            /// Nothing read yet.
            #[must_use]
            pub const fn new() -> Self {
                Self(<$Cell>::new())
            }

            /// What it holds, `read()` at the first ask, charged at each.
            pub fn get_or_init(&self, read: impl FnOnce() -> V) -> &V {
                self.0.get_or_init(|| Held::here(read)).read()
            }

            /// What it holds, charged, or `None` where nothing asked yet.
            pub fn get(&self) -> Option<&V> {
                self.0.get().map(Held::read)
            }

            /// What it holds, charged, the cell let go: who keeps the value
            /// past the operation keeps its cost with it.
            pub fn into_inner(self) -> Option<V> {
                self.0.into_inner().map(|held| {
                    held.cost.charge();
                    held.value
                })
            }

            /// [`Self::get_or_init`] of a reading that may refuse: a refusal
            /// is handed back and not kept, and its work is the question's.
            ///
            /// # Errors
            ///
            /// `read`'s.
            pub fn get_or_try_init<E>(
                &self,
                read: impl FnOnce() -> Result<V, E>,
            ) -> Result<&V, E> {
                if self.0.get().is_none() {
                    let held = Held::here(read);
                    held.cost.charge();
                    let held = Held {
                        value: held.value?,
                        cost: held.cost,
                    };
                    // Another thread may have set the same reading meanwhile.
                    let _ = self.0.set(held);
                }
                Ok(self
                    .get()
                    .unwrap_or_else(|| unreachable!("the cell was set above")))
            }
        }
    };
}

once! {
    /// **A reading taken at its first ask and kept**, for a cell that lives
    /// and dies inside one operation ([`Held::here`]): each question that
    /// asks is charged once for what taking it cost. It stands where a
    /// [`core::cell::OnceCell`] would.
    ///
    /// **The operation makes it, and is never handed it from outside**: a
    /// cell that outlived one would be two entries or one by what was asked
    /// before, so its reading is [`Held::of`]'s.
    OnceHere, core::cell::OnceCell<Held<V>>
}

once! {
    /// [`OnceHere`], where threads share it: which of them took the reading
    /// is then on no question's count.
    OnceShared, std::sync::OnceLock<Held<V>>
}

/// **What the jobs of a parallel map take from the thread that asks for
/// them, and what it takes back** (`k_stats::Spawner`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Asker {
    inside: bool,
}

/// What one job's work comes to, for [`Job::settle`].
#[must_use = "a job's work is its asker's, who settles it"]
pub(crate) struct Job(Told);

impl Asker {
    /// This thread's tally.
    pub(crate) fn here() -> Self {
        Self {
            inside: TALLY.with(|t| t.borrow().within()),
        }
    }

    /// `f`, on an account of its own.
    pub(crate) fn job<R>(self, f: impl FnOnce() -> R) -> (R, Job) {
        let (out, told) = tallied(self.inside, f);
        (out, Job(told))
    }
}

impl Job {
    /// Gives the job's work to this thread's tally.
    pub(crate) fn settle(self) {
        let Self(told) = self;
        add(told.work);
        TALLY.with(|t| {
            let mut t = t.borrow_mut();
            for entry in &told.reads {
                t.take(entry);
            }
            if t.settles && !t.within() {
                t.asked.extend(told.asked);
            }
        });
    }
}

/// **`f`, and the questions that it asked**, in the order in which they
/// ended, the jobs of a parallel map in the order of its items. A question
/// that working out a kept result opened is among them wherever the result
/// is first read, whether or not it was there before.
///
/// `f` is asked as if nothing were open around it; what is open around it
/// is charged for it all the same.
pub fn questions_in<R>(f: impl FnOnce() -> R) -> (R, Vec<Asked>) {
    let (out, told) = tallied(false, f);
    let asked = told.asked.clone();
    Job(told).settle();
    (out, asked)
}

/// **`f`, and what it cost in all**, in the one unit: what a question that
/// did just this would be charged.
#[track_caller]
pub fn work_of<R>(f: impl FnOnce() -> R) -> (R, u64) {
    let (out, told) = tallied(false, f);
    let mut all = Question {
        at: Location::caller(),
        from: 0,
        kept: told.work,
        charged: Ids::default(),
    };
    told.reads.iter().for_each(|entry| all.charge(entry));
    let work = all.kept;
    Job(told).settle();
    (out, work)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{Asked, Held, Search, questions_in, work_of};
    use crate::{Band, Interval, Margin, Real, Tol};
    use std::hash::Hasher as _;
    use std::sync::OnceLock;

    crate::decisions! {
        /// What this file's rows decide.
        enum CountAsked {
            OneTest,
        }
    }

    /// `n` interval operations.
    fn sums(n: u64) {
        for _ in 0..n {
            let _ = std::hint::black_box(Interval::one() + Interval::one());
        }
    }

    fn test_once() {
        let band = Band::linear(Tol::witness()).unwrap();
        let _ = crate::k_stats::decide(CountAsked::OneTest, Margin::of(1.0_f64), band);
    }

    /// A store of one kept result a key, `cost(key)` operations each, a
    /// result reading the ones that `reads` names.
    struct Store {
        cells: Vec<OnceLock<Held<usize>>>,
        reads: fn(usize) -> Vec<usize>,
    }

    impl Store {
        fn new(reads: fn(usize) -> Vec<usize>) -> Self {
            Self {
                cells: (0..8).map(|_| OnceLock::new()).collect(),
                reads,
            }
        }

        fn get(&self, key: usize) -> usize {
            let make = || {
                Held::of(
                    "a store",
                    |to| to.write_usize(key),
                    || {
                        sums(1 << key);
                        (self.reads)(key).into_iter().for_each(|k| {
                            self.get(k);
                        });
                        key
                    },
                )
            };
            *self.cells[key].get_or_init(make).read()
        }
    }

    /// Four results that share what they were worked out from: 3 reads 1
    /// and 2, which both read 0.
    fn diamond(key: usize) -> Vec<usize> {
        [vec![], vec![0], vec![0], vec![1, 2, 1]][key.min(3)].clone()
    }

    /// What each question that `f` asked cost.
    fn asked(f: impl FnOnce()) -> Vec<u64> {
        questions_in(f).1.iter().map(|q: &Asked| q.work).collect()
    }

    /// **The unit, and what a question holds**: one an interval operation,
    /// two a test, one a round, all of what the searches inside do, and
    /// nothing from before it or after.
    #[test]
    fn a_question_holds_all_that_it_asks_on_the_way() {
        let told = asked(|| {
            sums(7);
            {
                let outer = Search::open();
                outer.round();
                sums(3);
                {
                    let inner = Search::open();
                    inner.round();
                    inner.round();
                    test_once();
                }
                sums(5);
            }
            sums(11);
        });
        assert_eq!(told, [1 + 3 + 2 + 2 + 5]);
    }

    /// **A kept result is charged once, at what it costs from nothing**,
    /// and one that two others were made from is charged once too. The
    /// second question finds all of it kept and is charged alike. Red where
    /// a hit is free (the second is 0), where each hit is charged, and
    /// where an entry holds one number for itself and all below it.
    #[test]
    fn a_kept_result_is_charged_once_and_the_same_full_and_empty() {
        let store = Store::new(diamond);
        let ask = || {
            asked(|| {
                let _q = Search::open();
                [3, 3, 1].into_iter().for_each(|k| {
                    store.get(k);
                });
            })
        };
        assert_eq!([ask(), ask()], [[1 + 2 + 4 + 8], [15]]);
        // One of them kept by an earlier question, and not the others.
        let part = Store::new(diamond);
        part.get(1);
        let ((), work) = work_of(|| {
            part.get(3);
        });
        assert_eq!(work, 15);
    }

    /// **An entry is known by its content**: two stores that hold one
    /// result apart are charged once for it, and a cell known by itself is
    /// charged for each cell.
    #[test]
    fn two_stores_of_one_result_are_one_entry() {
        let (a, b) = (Store::new(diamond), Store::new(diamond));
        let ((), work) = work_of(|| {
            a.get(3);
            b.get(3);
        });
        assert_eq!(work, 15);
        let cells = [Held::here(|| sums(4)), Held::here(|| sums(4))];
        let ((), work) = work_of(|| cells.iter().chain(&cells).for_each(|c| *c.read()));
        assert_eq!(work, 8);
    }

    /// **A question that working out a kept result opens is asked wherever
    /// the result is first read**, full or empty, and is a part of a
    /// question that reads it.
    #[test]
    fn a_kept_results_own_question_is_told_at_a_hit() {
        let cell: OnceLock<Held<()>> = OnceLock::new();
        let get = || {
            cell.get_or_init(|| {
                Held::here(|| {
                    let _q = Search::open();
                    sums(6);
                })
            })
            .read();
        };
        for _ in 0..2 {
            assert_eq!(asked(get), [6]);
            let told = asked(|| {
                let _q = Search::open();
                sums(1);
                get();
            });
            assert_eq!(told, [7]);
        }
    }

    /// **A derivation kept with its decisions is charged where they are
    /// replayed**, and one taken again, because its record does not stand in
    /// the reader's scope, is the entry that was held: a question that reads
    /// both is charged for one. A test build's own check of the held value is
    /// no part of the count.
    #[test]
    fn a_replayed_derivation_is_charged_as_a_derived_one() {
        use crate::k_stats::{Got, checking, replay_or_derive, run_replayable};
        let derive = || {
            sums(10);
            test_once();
            7
        };
        let (value, record) = run_replayable(derive);
        let held = || Some((value, &record));
        let ((), work) = work_of(|| {
            let got = replay_or_derive(held(), derive);
            assert!(matches!(got, Got::Held(7)));
        });
        assert_eq!(work, 12);
        let (_, taken_as_check) = checking(|| run_replayable(derive));
        let ((), work) = work_of(|| {
            let again = || replay_or_derive(Some((value, &taken_as_check)), derive);
            assert!(matches!(again(), Got::Derived(7, _)));
            assert!(matches!(again(), Got::Derived(7, _)));
            checking(|| assert!(matches!(again(), Got::Held(7))));
        });
        assert_eq!(work, 12);
    }

    /// A cell's refusal is handed back, not kept, and its work is counted
    /// at each ask that it refuses; what it answers is charged once.
    #[test]
    fn a_cell_that_refuses_is_asked_again() {
        let cell = super::OnceHere::<u8>::new();
        let refuse = || {
            sums(3);
            Err::<u8, &str>("no")
        };
        let ((), work) = work_of(|| {
            assert_eq!(cell.get_or_try_init(refuse), Err("no"));
            assert_eq!(cell.get_or_try_init(refuse), Err("no"));
            for _ in 0..2 {
                let answer = cell.get_or_try_init(|| {
                    sums(5);
                    Ok::<u8, &str>(1)
                });
                assert_eq!(answer, Ok(&1));
            }
        });
        assert_eq!(work, 3 + 3 + 5);
    }

    /// **Two questions taken in turns are each charged for their own**, a
    /// kept result that both read among it, and inside another question
    /// they are parts of that.
    #[test]
    fn questions_in_turns_are_counted_apart() {
        let store = Store::new(diamond);
        let turns = || {
            let mut both = [super::InTurns::open(), super::InTurns::open()];
            for round in 0..3 {
                for (k, one) in both.iter_mut().enumerate() {
                    one.turn(|| {
                        let _part = Search::open();
                        sums(1 + 10 * k as u64);
                        store.get(round.min(k));
                    });
                }
                // Between its turns nothing is a question's in turns.
                sums(100);
            }
            both.into_iter().for_each(super::InTurns::end);
        };
        assert_eq!(asked(turns), [3 + 1, 33 + 1 + 2]);
        let told = asked(|| {
            let _q = Search::open();
            turns();
        });
        assert_eq!(told, [36 + 300 + 1 + 2]);
    }

    /// One left paused is an error, inside another question too.
    #[test]
    #[cfg(debug_assertions)]
    fn a_question_left_paused_is_seen() {
        let seen = |f: fn()| std::panic::catch_unwind(f).is_err();
        let leave = || {
            super::InTurns::open().turn(|| sums(3));
        };
        assert!(seen(leave));
        assert!(seen(|| {
            let _q = Search::open();
            let _paused = super::InTurns::open();
        }));
        // Nor is one opened outside a question given a turn inside it.
        assert!(seen(|| {
            let mut one = super::InTurns::open();
            let _q = Search::open();
            one.turn(|| sums(3));
        }));
        assert!(!seen(|| {
            let mut one = super::InTurns::open();
            one.turn(|| sums(3));
            one.end();
        }));
    }

    /// **Parallel parts count to one number in any schedule**: a map whose
    /// jobs share kept results, inside a question and outside one, on one
    /// thread and on four. Red where a job's work stays on the thread that
    /// ran it, and where each job's reads are summed.
    #[test]
    fn a_parallel_map_counts_alike_on_any_threads() {
        let run = |threads: usize, store: &Store| {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap();
            pool.install(|| {
                asked(|| {
                    let map = |own: u64| {
                        let _: Vec<()> = crate::k_stats::par_map(0..64_usize, |i| {
                            let _part = Search::open();
                            sums(own);
                            store.get(i % 4);
                        });
                    };
                    {
                        let _q = Search::open();
                        map(3);
                    }
                    map(5);
                })
            })
        };
        let alone = run(1, &Store::new(diamond));
        assert_eq!(alone[0], 64 * 3 + 15);
        let parts: Vec<u64> = alone[1..].iter().map(|a| a - 5).collect();
        let once: Vec<u64> = (0..64).map(|i| [1, 3, 5, 15][i % 4]).collect();
        assert_eq!(parts, once);
        let store = Store::new(diamond);
        for _ in 0..8 {
            assert_eq!(run(4, &store), alone);
            assert_eq!(run(4, &Store::new(diamond)), alone);
        }
    }

    /// **A panic leaves the count around it as it was**: the question that
    /// it ends is not told, and the next one is counted from its own start.
    #[test]
    fn an_unwind_puts_the_tally_back() {
        let told = asked(|| {
            let caught = std::panic::catch_unwind(|| {
                let _q = Search::open();
                let _ = Held::here(|| {
                    let _inner = Search::open();
                    sums(9);
                    panic!("a panic inside a kept result")
                });
            });
            assert!(caught.is_err());
            let _q = Search::open();
            sums(2);
        });
        assert_eq!(told, [2]);
    }

    /// A chain of results, each made from the one before, is let go without
    /// a stack frame for each.
    #[test]
    fn a_long_chain_of_entries_is_let_go() {
        let mut last = Held::here(|| sums(1));
        for _ in 0..200_000 {
            let before = last;
            last = Held::here(|| {
                sums(1);
                before.read();
            });
        }
        let ((), work) = work_of(|| *last.read());
        assert_eq!(work, 200_001);
    }
}
