//! **The crew: a run's steps, each started once every step it reads has
//! settled** ([`run`]).
//!
//! A step is a place in the serial order. It is ready when nothing it
//! reads is owed, and a seat that comes free takes the ready step that is
//! earliest in that order, so one seat alone is the serial walk, step for
//! step. The calling thread is the first seat. Another is hired when a
//! step is ready and no seat is free to take it, up to the number the
//! caller allows; where the system starts no more threads, the run goes
//! on with the seats it has.
//!
//! **No step waits inside another.** The first seat's steps run on the
//! calling thread, and the parallel work inside them in the pool that
//! thread was in; every other seat has a rayon pool to itself while it
//! runs steps, and runs them there. A run that others are beside has the
//! first seat's steps run so too ([`Seats::lent`]). Two steps on one pool
//! would share its queue: a step's inner map would then wait behind the
//! other step, and a worker waiting on a map could take the whole other
//! step onto its stack and finish it before returning.
//!
//! **The threads grow with the machine, and not with its square.** Each
//! pool is half as wide as the one before it, down to one thread
//! ([`width`]), and a step starts in the widest that is free. So where the
//! caller's pool has `n` threads, the pools of a run have fewer than `3n`
//! between them, and one long step beside many short ones has a full one.
//!
//! **What needs no work goes first** ([`run`]'s `looks`). A step that is due
//! is first asked for what is held of it, and every such look goes ahead of
//! every step that has to work ([`After::Works`]): so whatever nothing slow
//! is read by settles at once, wherever it is in the serial order and however
//! few the seats. A stopped run goes on through what is held, and works no
//! more.
//!
//! **A step that would have to wait gives its seat back**
//! ([`After::Aside`]): it leaves a [`Wake`] with whatever it waits for
//! ([`Seated::wake`]) and is ready again once that is called.
//!
//! The board (what is ready, what is running, what stands aside) is under
//! one lock, and so is each word to the caller's account of the run; no
//! step runs under it.

use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::ThreadId;

use geom_core::k_stats::Spawner;

use super::kept::Wake;

/// The seats of a run.
#[derive(Clone, Copy)]
pub(super) struct Seats {
    /// At most this many.
    pub(super) most: usize,
    /// Whether the first one's steps run in a pool lent to the run, and not
    /// in the pool that the calling thread is in: for a run that others are
    /// beside, since a long step of one would hold up the steps of all.
    pub(super) lent: bool,
}

impl Seats {
    /// As many as the pool that this thread is in has threads.
    pub(super) fn here() -> Self {
        Self {
            most: rayon::current_num_threads(),
            lent: false,
        }
    }

    pub(super) const ONE: Self = Self {
        most: 1,
        lent: false,
    };
}

/// How many threads the `nth` pool of a run has, whose caller's has
/// `threads`: as many, then half as many, and so on down to one.
fn width(threads: usize, nth: usize) -> usize {
    u32::try_from(nth)
        .ok()
        .and_then(|nth| threads.checked_shr(nth))
        .unwrap_or(0)
        .max(1)
}

/// **What reads what**, by step.
pub(super) struct Plan {
    /// How many steps each step reads.
    needs: Vec<usize>,
    /// The steps that read each step.
    readers: Vec<Vec<usize>>,
}

impl Plan {
    /// `reads` of each step, in the serial order. A step reads only steps
    /// before it, each once.
    pub(super) fn new(reads: impl IntoIterator<Item = Vec<usize>>) -> Self {
        let mut needs = Vec::new();
        let mut readers: Vec<Vec<usize>> = Vec::new();
        for (step, reads) in reads.into_iter().enumerate() {
            readers.push(Vec::new());
            needs.push(reads.len());
            for read in reads {
                assert!(
                    read < step,
                    "step {step} reads {read}, which is not before it"
                );
                readers[read].push(step);
            }
        }
        Self { needs, readers }
    }
}

/// **The caller's account of the run**, told of each step under the
/// board's lock, so one call at a time, on the seat that took the step and
/// in its pool.
pub(super) trait Account {
    /// What a step hands back.
    type Done;
    /// `step` starts, and is more than a look.
    fn started(&mut self, step: usize);
    /// `step` ran, to the end or not.
    fn ran(&mut self, step: usize, done: Self::Done) -> After;
    /// No further step works, with some that have not, but for those that
    /// follow what the run has ([`Self::follows`]).
    fn stopped(&mut self);
    /// Whether `step` works in a stopped run all the same, once what it reads
    /// has settled. Asked again as it starts.
    fn follows(&self, _step: usize) -> bool {
        false
    }
}

/// What became of a step that ran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum After {
    /// It is done, and what reads it may start.
    Settled,
    /// It was a look, and nothing is held of it: it is due to work.
    Works,
    /// It does not settle in this run, which goes on beside it.
    Dropped,
    /// It waits for something outside the run, and runs again once woken.
    Aside,
    /// It did not settle, its caller having stopped the run while it ran.
    Stopped,
}

/// How a free seat chooses among the ready steps.
#[derive(Debug, Clone, Copy)]
pub(super) enum Choice {
    /// The earliest in the serial order.
    Earliest,
    /// One drawn by a seed: a schedule no machine would give.
    #[cfg(any(test, feature = "test-support"))]
    Drawn(u64),
}

struct Board {
    needs: Vec<usize>,
    /// Whether a step is looked at before it works, those that are due a
    /// look, and those that are due to work.
    looks: bool,
    looked: BTreeSet<usize>,
    ready: BTreeSet<usize>,
    /// The steps to be woken, and those woken before they stood aside.
    aside: BTreeSet<usize>,
    woken: BTreeSet<usize>,
    choice: Choice,
    running: usize,
    /// Seats waiting for a step to become ready.
    free: usize,
    /// Seats on their way to a ready step, each in the widest pool that was
    /// free: a step that is as good as taken, which a seat in a narrower one
    /// is not to have.
    coming: usize,
    /// Seats at the board, the calling thread's included.
    seated: usize,
    /// The pools that no seat is in: one for each seat that runs its steps in
    /// one, less those that such a seat is in. None once the run is stopped.
    pools: Vec<Arc<Pool>>,
    stopped: bool,
    panicked: std::thread::Result<()>,
}

impl Board {
    /// The widest pool that is free. There is one for every hired seat, and
    /// a seat that asks is in none.
    fn widest(&mut self) -> Option<Arc<Pool>> {
        let at = (self.pools.iter().enumerate()).max_by_key(|(_, pool)| pool.width())?;
        let at = at.0;
        Some(self.pools.swap_remove(at))
    }

    /// Whether a step is ready that no seat is on its way to.
    fn wants(&self) -> bool {
        self.looked.len() + self.ready.len() > self.coming
    }

    /// `step` has what it reads.
    fn due(&mut self, step: usize) {
        if self.looks {
            self.looked.insert(step);
        } else {
            self.ready.insert(step);
        }
    }

    /// The next step, and whether it is only to be looked at.
    fn take(&mut self) -> Option<(usize, bool)> {
        let looks = !self.looked.is_empty();
        let from = if looks {
            &mut self.looked
        } else {
            &mut self.ready
        };
        let step = match &mut self.choice {
            Choice::Earliest => from.first().copied()?,
            #[cfg(any(test, feature = "test-support"))]
            Choice::Drawn(seed) => {
                if from.is_empty() {
                    return None;
                }
                // xorshift64*: any nonzero word gives a sequence.
                *seed ^= *seed >> 12;
                *seed ^= *seed << 25;
                *seed ^= *seed >> 27;
                let drawn = seed.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32;
                let at = usize::try_from(drawn).unwrap_or(0) % from.len();
                from.iter().nth(at).copied()?
            }
        };
        from.remove(&step);
        Some((step, looks))
    }
}

/// The board, and the bell that is rung as it changes. It outlives the run
/// where something that a step waited for still holds a [`Wake`].
struct Desk {
    board: Mutex<Board>,
    bell: Condvar,
    /// The thread that is telling the account of a step, which has the board:
    /// what it is telling may [wake](Wake) this desk, by a cancel.
    telling: Mutex<Option<ThreadId>>,
}

impl Desk {
    /// The board. A panic under the lock is the account's own; it ends
    /// the run ([`Crew::sit`]), so nothing is read of a torn board.
    fn board(&self) -> MutexGuard<'_, Board> {
        self.board.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn telling(&self) -> MutexGuard<'_, Option<ThreadId>> {
        self.telling.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A seat that waits asks again whether the run is stopped. The board is
/// taken first, so that no seat is between asking and waiting; a wake from
/// inside what is being told has it already.
impl Wake for Desk {
    fn wake(&self) {
        let mine = *self.telling() == Some(std::thread::current().id());
        if !mine {
            drop(self.board());
        }
        self.bell.notify_all();
    }
}

/// The wake of one step. Where the run may have a seat more, one is there to
/// take the step ([`Crew::steps`]).
struct Call {
    desk: Arc<Desk>,
    step: usize,
}

impl Wake for Call {
    fn wake(&self) {
        let mut board = self.desk.board();
        if board.stopped {
            return;
        }
        if board.aside.remove(&self.step) {
            board.due(self.step);
        } else {
            board.woken.insert(self.step);
        }
        drop(board);
        self.desk.bell.notify_all();
    }
}

/// A step as its work is handed it.
pub(super) struct Seated<'d> {
    pub(super) step: usize,
    /// Whether it is to settle without working or to say that it
    /// [works](After::Works).
    pub(super) looks: bool,
    /// Whether the run was stopped before it ([`Account::follows`]).
    pub(super) follows: bool,
    desk: &'d Arc<Desk>,
}

impl Seated<'_> {
    /// What has the step run again, once it stands aside
    /// ([`After::Aside`]).
    pub(super) fn wake(&self) -> Arc<dyn Wake> {
        Arc::new(Call {
            desk: Arc::clone(self.desk),
            step: self.step,
        })
    }
}

/// The account, while this thread tells it ([`Desk::telling`]).
struct Telling<'c, A> {
    account: MutexGuard<'c, A>,
    desk: &'c Desk,
}

impl<A> Drop for Telling<'_, A> {
    fn drop(&mut self) {
        *self.desk.telling() = None;
    }
}

impl<A> std::ops::Deref for Telling<'_, A> {
    type Target = A;

    fn deref(&self) -> &A {
        &self.account
    }
}

impl<A> std::ops::DerefMut for Telling<'_, A> {
    fn deref_mut(&mut self) -> &mut A {
        &mut self.account
    }
}

struct Crew<'p, A, W, S> {
    desk: Arc<Desk>,
    /// Locked only with the board.
    account: Mutex<A>,
    readers: &'p [Vec<usize>],
    seats: usize,
    /// How many threads the caller's pool has.
    threads: usize,
    work: W,
    stop: S,
    spawner: Spawner,
}

/// **`plan`'s steps, each run by `work` once every step it reads has
/// settled**, on up to as many threads as there are `seats`, and the account
/// they were told to. Where the run `looks`, each step is looked at before it
/// works. `stop` is asked before each step starts, and by whoever waits for a
/// step that stands aside, each time the wake that `stops` is handed is
/// called; once it answers `true`, or a step is [stopped](After::Stopped), the
/// running steps finish, what is held still settles, and nothing else works but
/// what [follows](Account::follows).
///
/// # Panics
///
/// With the panic of a step that panicked, once the running steps have
/// finished.
pub(super) fn run<A>(
    plan: Plan,
    seats: Seats,
    (looks, choice): (bool, Choice),
    account: A,
    work: impl Fn(Seated<'_>) -> A::Done + Sync,
    (stops, stop): (impl FnOnce(Arc<dyn Wake>), impl Fn() -> bool + Sync),
) -> A
where
    A: Account + Send,
    A::Done: Send,
{
    let first = (plan.needs.iter().enumerate())
        .filter(|&(_, &needs)| needs == 0)
        .map(|(step, _)| step)
        .collect();
    let (looked, ready) = if looks {
        (first, BTreeSet::new())
    } else {
        (BTreeSet::new(), first)
    };
    #[cfg(any(test, feature = "test-support"))]
    let choice = match choice {
        Choice::Drawn(seed) => Choice::Drawn(seed.max(1)),
        choice @ Choice::Earliest => choice,
    };
    let threads = rayon::current_num_threads();
    // Where the system starts no pool, the steps run as they would here.
    let lent = seats.lent.then(|| Pool::lent(threads)).flatten();
    let first = lent.as_ref().map_or(Seat::Caller, |_| Seat::Hired);
    let desk = Arc::new(Desk {
        board: Mutex::new(Board {
            needs: plan.needs,
            looks,
            looked,
            ready,
            aside: BTreeSet::new(),
            woken: BTreeSet::new(),
            choice,
            running: 0,
            free: 0,
            coming: 0,
            seated: 1,
            pools: lent.into_iter().map(Arc::new).collect(),
            stopped: false,
            panicked: Ok(()),
        }),
        bell: Condvar::new(),
        telling: Mutex::new(None),
    });
    stops(Arc::clone(&desk) as Arc<dyn Wake>);
    let crew = Crew {
        desk,
        account: Mutex::new(account),
        readers: &plan.readers,
        seats: seats.most,
        threads,
        work,
        stop,
        spawner: Spawner::here(),
    };
    std::thread::scope(|scope| crew.sit(scope, first));
    let mut board = crew.desk.board();
    board.pools.clear();
    let panicked = std::mem::replace(&mut board.panicked, Ok(()));
    drop(board);
    if let Err(panicked) = panicked {
        resume_unwind(panicked);
    }
    (crew.account.into_inner()).unwrap_or_else(PoisonError::into_inner)
}

impl<A, W, S> Crew<'_, A, W, S>
where
    A: Account + Send,
    A::Done: Send,
    W: Fn(Seated<'_>) -> A::Done + Sync,
    S: Fn() -> bool + Sync,
{
    /// The account, under the board's lock.
    fn account(&self, _: &mut MutexGuard<'_, Board>) -> Telling<'_, A> {
        let account = self.account.lock().unwrap_or_else(PoisonError::into_inner);
        *self.desk.telling() = Some(std::thread::current().id());
        Telling {
            account,
            desk: &self.desk,
        }
    }

    /// No further step works but what follows: the pools that nothing runs in
    /// are handed back at once, since what runs may run for long.
    fn stopped(&self, board: &mut MutexGuard<'_, Board>) {
        board.pools.clear();
        if !board.stopped {
            board.stopped = true;
            board.aside.clear();
            let mut account = self.account(board);
            account.stopped();
            board.ready.retain(|&step| account.follows(step));
        }
    }

    /// One seat, until nothing is left for it to do. A panic, a step's or
    /// the account's, is the run's, and ends it.
    fn sit<'scope, 'env>(&'env self, scope: &'scope std::thread::Scope<'scope, 'env>, seat: Seat) {
        let served = catch_unwind(AssertUnwindSafe(|| self.serve(scope, seat)));
        let mut board = self.desk.board();
        if board.panicked.is_ok() {
            board.panicked = served;
        }
        drop(board);
        self.desk.bell.notify_all();
    }

    fn serve<'scope, 'env>(
        &'env self,
        scope: &'scope std::thread::Scope<'scope, 'env>,
        seat: Seat,
    ) {
        let mut board = self.desk.board();
        loop {
            if board.panicked.is_err() {
                return;
            }
            if board.stopped && !board.wants() {
                board.pools.clear();
                return;
            }
            if !board.wants() {
                if board.looked.is_empty()
                    && board.ready.is_empty()
                    && board.running == 0
                    && board.aside.is_empty()
                {
                    return;
                }
                if !board.aside.is_empty() && (self.stop)() {
                    self.stopped(&mut board);
                    self.desk.bell.notify_all();
                    return;
                }
                board.free += 1;
                board = (self.desk)
                    .bell
                    .wait(board)
                    .unwrap_or_else(PoisonError::into_inner);
                board.free -= 1;
                continue;
            }
            let pool = match seat {
                Seat::Caller => None,
                Seat::Hired => match board.widest() {
                    Some(pool) => Some(pool),
                    // The run is stopped, and its pools are handed back. The
                    // seat that ran a step runs what follows it.
                    None => return,
                },
            };
            board.coming += 1;
            drop(board);
            match &pool {
                None => self.steps(scope, None),
                Some(pool) => {
                    pool.install(|| self.spawner.run(|| self.steps(scope, Some(pool))));
                }
            }
            board = self.desk.board();
        }
    }

    /// Step after step, all in `pool`, which the seat hands back as it leaves:
    /// when the run is over, when no step is ready but those that other seats
    /// are on their way to, or when a wider pool is free for the next step. To
    /// enter a pool costs as much as a short step.
    fn steps<'scope, 'env>(
        &'env self,
        scope: &'scope std::thread::Scope<'scope, 'env>,
        pool: Option<&Arc<Pool>>,
    ) {
        let mut board = self.desk.board();
        board.coming -= 1;
        loop {
            let wider = |mine: &Arc<Pool>| board.pools.iter().any(|p| p.width() > mine.width());
            if board.panicked.is_err() || !board.wants() || pool.is_some_and(wider) {
                break;
            }
            if !board.stopped && (self.stop)() {
                self.stopped(&mut board);
                self.desk.bell.notify_all();
                continue;
            }
            let follows = board.stopped;
            let Some((step, looks)) = board.take() else {
                unreachable!("a step is ready")
            };
            if !looks {
                if follows && !self.account(&mut board).follows(step) {
                    continue;
                }
                self.account(&mut board).started(step);
            }
            board.running += 1;
            // A step that stands aside may be woken while every seat here is
            // in a long one, and a wake can start no thread of the run's: so
            // one seat waits for it.
            let more = board.wants() || !board.aside.is_empty();
            let hire = (!follows && more && board.free == 0 && board.seated < self.seats)
                .then_some(board.seated);
            board.seated += usize::from(hire.is_some());
            drop(board);
            if let Some(hired) = hire {
                self.hire(scope, hired - 1);
            }
            let done = (self.work)(Seated {
                step,
                looks,
                follows,
                desk: &self.desk,
            });
            board = self.desk.board();
            board.running -= 1;
            let after = self.account(&mut board).ran(step, done);
            // Asked before what reads the step is ready, which a stopped run
            // does not start. After a step that nothing reads, whoever takes
            // the next one asks.
            let asks = !self.readers[step].is_empty();
            if !board.stopped && (after == After::Stopped || asks && (self.stop)()) {
                self.stopped(&mut board);
            }
            match after {
                After::Settled => {
                    for &reader in &self.readers[step] {
                        board.needs[reader] -= 1;
                        if board.needs[reader] == 0
                            && (board.looks
                                || !board.stopped
                                || self.account(&mut board).follows(reader))
                        {
                            board.due(reader);
                        }
                    }
                }
                After::Works => {
                    if !board.stopped || self.account(&mut board).follows(step) {
                        board.ready.insert(step);
                    }
                }
                After::Dropped => {}
                After::Aside if board.stopped => {}
                After::Aside if board.woken.remove(&step) => {
                    board.due(step);
                }
                After::Aside => {
                    board.aside.insert(step);
                }
                After::Stopped => {}
            }
            if board.free > 0 {
                self.desk.bell.notify_all();
            }
        }
        if !board.stopped {
            board.pools.extend(pool.cloned());
        }
    }

    /// One more seat, the `nth` past the first: a thread, and a pool more
    /// for the steps to run in. Where the system gives neither, the seats
    /// there are carry on, and the ready step waits for one of them.
    fn hire<'scope, 'env>(&'env self, scope: &'scope std::thread::Scope<'scope, 'env>, nth: usize) {
        let Some(pool) = Pool::lent(width(self.threads, nth)) else {
            return;
        };
        self.desk.board().pools.push(Arc::new(pool));
        let _unstarted = std::thread::Builder::new()
            .name("evaluator".to_owned())
            .spawn_scoped(scope, move || self.sit(scope, Seat::Hired));
    }
}

/// Where a seat's steps run.
#[derive(Clone, Copy)]
enum Seat {
    /// On the thread that called [`run`].
    Caller,
    /// In a pool of the board's.
    Hired,
}

/// **A rayon pool, lent for one run and handed back**: a pool takes
/// longer to start than most steps take to run.
struct Pool(Option<rayon::ThreadPool>);

/// The pools no seat holds ([`keep`]).
static UNLENT: Mutex<Vec<rayon::ThreadPool>> = Mutex::new(Vec::new());

/// **`pool` joins the pools kept for later runs, and those kept longest go
/// until they hold fewer than `most` threads**: runs at once, or in pools of
/// many sizes, leave no more behind than one run in a pool as wide as the
/// machine, and a size that nothing asks for any more makes room. One that
/// has as many alone is not kept.
fn keep(kept: &mut Vec<rayon::ThreadPool>, pool: rayon::ThreadPool, most: usize) {
    if pool.current_num_threads() >= most {
        return;
    }
    kept.push(pool);
    let threads = |pools: &[rayon::ThreadPool]| -> usize {
        (pools.iter())
            .map(rayon::ThreadPool::current_num_threads)
            .sum()
    };
    while threads(kept) >= most {
        kept.remove(0);
    }
}

/// One past the most threads that idle pools hold: `3n`, for the `n`
/// threads the machine runs at once.
fn most_kept() -> usize {
    3 * std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}

impl Pool {
    /// A pool of `threads` threads, `None` where the system starts none.
    fn lent(threads: usize) -> Option<Self> {
        let held = {
            let mut unlent = UNLENT.lock().unwrap_or_else(PoisonError::into_inner);
            (unlent.iter())
                .position(|pool| pool.current_num_threads() == threads)
                .map(|at| unlent.remove(at))
        };
        held.or_else(|| {
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .thread_name(|k| format!("evaluator-{k}"))
                .build()
                .ok()
        })
        .map(|pool| Self(Some(pool)))
    }

    fn width(&self) -> usize {
        self.0
            .as_ref()
            .map_or(0, rayon::ThreadPool::current_num_threads)
    }

    fn install<R: Send>(&self, work: impl FnOnce() -> R + Send) -> R {
        match &self.0 {
            Some(pool) => pool.install(work),
            None => unreachable!("a pool is handed back only when it is dropped"),
        }
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        let mut unlent = UNLENT.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(pool) = self.0.take() {
            keep(&mut unlent, pool, most_kept());
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    /// What the board said, in order: `(step, true)` at its start and
    /// `(step, false)` as it settled.
    #[derive(Default)]
    struct Log {
        said: Vec<(usize, bool)>,
        stopped: bool,
    }

    impl Account for Log {
        type Done = bool;
        fn started(&mut self, step: usize) {
            self.said.push((step, true));
        }
        fn ran(&mut self, step: usize, done: bool) -> After {
            self.said.push((step, false));
            if done { After::Settled } else { After::Stopped }
        }
        fn stopped(&mut self) {
            self.stopped = true;
        }
    }

    /// [`run`], with work that is told its step alone and a stop that rings
    /// nobody.
    fn go(
        plan: Plan,
        seats: usize,
        choice: Choice,
        log: Log,
        work: impl Fn(usize) -> bool + Sync,
        stop: impl Fn() -> bool + Sync,
    ) -> Log {
        run(
            plan,
            Seats {
                most: seats,
                lent: false,
            },
            (false, choice),
            log,
            |at| work(at.step),
            (drop, stop),
        )
    }

    impl Log {
        fn at(&self, step: usize, start: bool) -> usize {
            (self.said.iter())
                .position(|&said| said == (step, start))
                .unwrap_or_else(|| panic!("step {step} is not in {:?}", self.said))
        }
    }

    /// Two chains, 0 → 2 → 4 and 1 → 3 → 5, and 6 over both ends.
    fn chains() -> Plan {
        Plan::new([
            vec![],
            vec![],
            vec![0],
            vec![1],
            vec![2],
            vec![3],
            vec![4, 5],
        ])
    }

    /// One seat is the serial walk: each step in order, one at a time.
    #[test]
    fn one_seat_walks_the_steps_in_order() {
        let log = go(
            chains(),
            1,
            Choice::Earliest,
            Log::default(),
            |_| true,
            || false,
        );
        let serial: Vec<_> = (0..7).flat_map(|k| [(k, true), (k, false)]).collect();
        assert_eq!(log.said, serial);
        assert!(!log.stopped);
    }

    /// [`Log`], of steps of which some are held: `None` is a look that found
    /// nothing.
    #[derive(Default)]
    struct Looked(Log);

    impl Account for Looked {
        type Done = Option<()>;
        fn started(&mut self, step: usize) {
            self.0.started(step);
        }
        fn ran(&mut self, step: usize, done: Option<()>) -> After {
            done.map_or(After::Works, |()| self.0.ran(step, true))
        }
        fn stopped(&mut self) {
            self.0.stopped();
        }
    }

    /// **What is held goes ahead of all that works, and through a stop**:
    /// with 0 and 2 to be worked out and the rest held, 1, 3 and 5 settle
    /// first at one seat, and they alone where the run is stopped before it
    /// begins. Red if a step waits for one before it that it does not read.
    #[test]
    fn what_is_held_settles_before_anything_works() {
        for stopped in [false, true] {
            let log = run(
                chains(),
                Seats::ONE,
                (true, Choice::Earliest),
                Looked::default(),
                |at| (!at.looks || ![0, 2].contains(&at.step)).then_some(()),
                (drop, || stopped),
            );
            let settled: Vec<_> = (log.0.said.iter())
                .filter(|(_, start)| !start)
                .map(|&(step, _)| step)
                .collect();
            let all: &[usize] = if stopped {
                &[1, 3, 5]
            } else {
                &[1, 3, 5, 0, 2, 4, 6]
            };
            assert_eq!(settled, all);
            assert_eq!(log.0.stopped, stopped);
        }
    }

    /// **A step waits only for what it reads**: with step 0 held until
    /// the whole other chain has settled, the run still ends. Red (it
    /// never ends) if a step waits for its level, whose first is 0.
    #[test]
    fn a_held_step_holds_only_what_reads_it() {
        let other_chain = Barrier::new(2);
        let work = |step: usize| {
            if step == 0 || step == 5 {
                other_chain.wait();
            }
            true
        };
        let log = go(chains(), 2, Choice::Earliest, Log::default(), work, || {
            false
        });
        assert!(log.at(5, true) < log.at(0, false), "{:?}", log.said);
        assert!(log.at(2, true) > log.at(0, false), "{:?}", log.said);
        assert_eq!(log.said.len(), 14);
    }

    /// Whatever the seats and the draw, no step starts before what it
    /// reads has settled, and every step runs once.
    #[test]
    fn a_drawn_schedule_starts_no_step_early() {
        for seed in 0..200 {
            let seats = 1 + usize::try_from(seed % 4).unwrap();
            let log = go(
                chains(),
                seats,
                Choice::Drawn(seed),
                Log::default(),
                |_| true,
                || false,
            );
            assert_eq!(log.said.len(), 14, "seed {seed}");
            for (step, reads) in [(2, 0), (4, 2), (3, 1), (5, 3), (6, 4), (6, 5)] {
                assert!(
                    log.at(reads, false) < log.at(step, true),
                    "seed {seed}: {:?}",
                    log.said
                );
            }
        }
    }

    /// A run stopped while a step runs finishes that step and starts no
    /// other; a run stopped after its last step was not stopped.
    #[test]
    fn a_stopped_run_finishes_what_runs_and_starts_nothing() {
        let stop = AtomicBool::new(false);
        let work = |step| {
            stop.store(step == 1, Ordering::Relaxed);
            true
        };
        let log = go(chains(), 1, Choice::Earliest, Log::default(), work, || {
            stop.load(Ordering::Relaxed)
        });
        assert_eq!(log.said, [(0, true), (0, false), (1, true), (1, false)]);
        assert!(log.stopped);

        let ran = AtomicUsize::new(0);
        let count = |_| ran.fetch_add(1, Ordering::Relaxed) < 7;
        let log = go(chains(), 1, Choice::Earliest, Log::default(), count, || {
            ran.load(Ordering::Relaxed) == 7
        });
        assert!(!log.stopped);
    }

    /// A step that does not settle ends the run, and nothing that reads
    /// it starts.
    #[test]
    fn a_step_that_does_not_settle_stops_the_run() {
        let log = go(
            chains(),
            1,
            Choice::Earliest,
            Log::default(),
            |step| step != 1,
            || false,
        );
        assert_eq!(log.said, [(0, true), (0, false), (1, true), (1, false)]);
        assert!(log.stopped);
    }

    /// A step's panic is the run's, handed on as the step made it, on any
    /// seat; of two at once, one is. What each panics with is a clone of
    /// `word`, so its count says how many the run handed on.
    #[test]
    fn a_steps_panic_is_the_runs() {
        for (seats, panicking) in [(1, 1..2), (3, 1..2), (3, 0..2)] {
            let word = Arc::new(());
            let met = Barrier::new(seats.min(2));
            let work = |step: usize| {
                if step < 2 {
                    met.wait();
                }
                if panicking.contains(&step) {
                    std::panic::panic_any(Arc::clone(&word));
                }
                true
            };
            let caught = catch_unwind(AssertUnwindSafe(|| {
                go(
                    chains(),
                    seats,
                    Choice::Earliest,
                    Log::default(),
                    work,
                    || false,
                )
            }));
            let said = caught.err().expect("the run panics");
            assert_eq!(Arc::strong_count(&word), 2, "{seats} seats, {panicking:?}");
            drop(said);
            assert_eq!(Arc::strong_count(&word), 1, "it is the step's own");
        }
    }

    /// **A step may make a run of its own**, on the caller's pool or a hired
    /// one, in a pool with no thread to spare: neither waits for the other's
    /// threads. Red (it never ends) if a run's steps go to the pool its
    /// caller is a worker of.
    #[test]
    fn a_run_inside_a_step_ends() {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .unwrap();
        let inner = |_| {
            let met = Barrier::new(2);
            let work = |step: usize| {
                if step < 2 {
                    met.wait();
                }
                true
            };
            let log = go(chains(), 2, Choice::Earliest, Log::default(), work, || {
                false
            });
            log.said.len() == 14
        };
        let log = pool.install(|| {
            go(chains(), 2, Choice::Earliest, Log::default(), inner, || {
                false
            })
        });
        assert_eq!(log.said.len(), 14);
        assert!(!log.stopped);
    }

    /// **The pools of a run are fewer than `3n` threads between them**,
    /// where the caller's pool has `n`, and the first is as wide as it.
    /// Red if every pool is as wide as the caller's.
    #[test]
    fn the_pools_of_a_run_do_not_grow_with_the_square() {
        for n in 1..200 {
            let all: usize = (0..n - 1).map(|nth| width(n, nth)).sum();
            assert!(all < 3 * n, "{n}: {all}");
            assert_eq!(width(n, 0), n);
        }
    }

    /// **The pools kept for later runs hold fewer than so many threads**,
    /// however many are handed back, and are the last handed back. Red if
    /// every pool is kept, or the first.
    #[test]
    fn idle_pools_are_kept_up_to_a_bound() {
        let mut kept = Vec::new();
        for threads in [2, 1, 2, 1, 1, 1, 6] {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap();
            keep(&mut kept, pool, 6);
        }
        let widths: Vec<usize> = (kept.iter())
            .map(rayon::ThreadPool::current_num_threads)
            .collect();
        assert_eq!(widths, [2, 1, 1, 1]);
    }

    /// **A seat that waits is woken for a step that becomes ready**: with 0
    /// done, 1 and 2 run at once. Red (it never ends) if a step settles and
    /// rings no bell.
    #[test]
    fn a_waiting_seat_takes_what_becomes_ready() {
        let both = Barrier::new(2);
        let waiting = Barrier::new(2);
        let work = |step: usize| {
            match step {
                // Held until the other seat has done its own, and then for
                // it to have found nothing ready.
                0 => {
                    waiting.wait();
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                1 => {
                    waiting.wait();
                }
                _ => {
                    both.wait();
                }
            }
            true
        };
        let plan = Plan::new([vec![], vec![], vec![0], vec![0]]);
        let log = go(plan, 2, Choice::Earliest, Log::default(), work, || false);
        assert_eq!(log.said.len(), 8);
    }

    /// **A draw leaves the serial order**, on one seat too. Red if it takes
    /// the earliest step whatever its seed.
    #[test]
    fn some_draw_on_one_seat_is_not_the_serial_order() {
        let unlike = (0..20).filter(|&seed| {
            let draw = Choice::Drawn(seed);
            let log = go(chains(), 1, draw, Log::default(), |_| true, || false);
            log.said.iter().step_by(2).map(|said| said.0).ne(0..7)
        });
        assert!(unlike.count() > 0);
    }

    /// **A step on a hired seat has the widest pool that is free**: once
    /// every other step has settled, the last has one as wide as the
    /// caller's. Red if a seat stays in its pool while a wider one is free, or
    /// takes the step that a seat in a wider one is on its way to.
    #[test]
    fn the_last_step_running_is_in_a_full_pool() {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(4)
            .build()
            .unwrap();
        // Four at once, then a second on every seat, one after another. In
        // the first round the seat in the narrowest pool settles last, and
        // is the next to choose; in the others whichever does.
        for round in 0..300 {
            let plan = Plan::new([vec![], vec![], vec![], vec![], vec![0, 1, 2, 3], vec![4]]);
            let met = Barrier::new(4);
            let widths = Mutex::new(Vec::new());
            let work = |step: usize| {
                let width = rayon::current_num_threads();
                if step < 4 {
                    met.wait();
                    if round == 0 && width == 1 {
                        std::thread::sleep(std::time::Duration::from_millis(20));
                    }
                }
                widths.lock().unwrap().push((step, width));
                true
            };
            pool.install(|| go(plan, 4, Choice::Earliest, Log::default(), work, || false));
            let mut widths = widths.into_inner().unwrap();
            widths.sort_unstable();
            let mut first: Vec<usize> = widths[..4].iter().map(|&(_, width)| width).collect();
            first.sort_unstable();
            assert_eq!(first, [1, 2, 4, 4], "the caller's, and three pools");
            assert_eq!(widths[4..], [(4, 4), (5, 4)], "alone, a full one");
        }
    }

    /// **The seats past the first run their maps in pools of their own**:
    /// two steps running at once are never on one pool.
    #[test]
    fn two_steps_at_once_share_no_pool() {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(2)
            .build()
            .unwrap();
        let met = Barrier::new(2);
        let names = Mutex::new(BTreeSet::new());
        let work = |step: usize| {
            if step < 2 {
                let name = std::thread::current().name().map(str::to_owned);
                names.lock().unwrap().insert(name);
                met.wait();
            }
            true
        };
        pool.install(|| {
            go(chains(), 2, Choice::Earliest, Log::default(), work, || {
                false
            })
        });
        let names = names.into_inner().unwrap();
        assert_eq!(names.len(), 2, "{names:?}");
        assert!(
            names
                .iter()
                .flatten()
                .any(|name| name.starts_with("evaluator-")),
            "{names:?}"
        );
    }

    /// An account of steps that stand aside where they say so.
    #[derive(Default)]
    struct Asides {
        ran: Vec<(usize, After)>,
        stopped: bool,
    }

    impl Account for Asides {
        type Done = After;
        fn started(&mut self, _: usize) {}
        fn ran(&mut self, step: usize, done: After) -> After {
            self.ran.push((step, done));
            done
        }
        fn stopped(&mut self) {
            self.stopped = true;
        }
    }

    /// **A step that stands aside gives its seat to the next**, on one
    /// seat, and runs again once woken: step 0 waits for what step 3 of
    /// the other chain does. Red (it never ends) if a step that waits keeps
    /// its seat.
    #[test]
    fn a_step_that_waits_gives_its_seat_back() {
        let waits: Mutex<Option<Arc<dyn Wake>>> = Mutex::new(None);
        let come = AtomicBool::new(false);
        let work = |at: Seated<'_>| match at.step {
            0 if !come.load(Ordering::Relaxed) => {
                *waits.lock().unwrap() = Some(at.wake());
                After::Aside
            }
            3 => {
                come.store(true, Ordering::Relaxed);
                waits.lock().unwrap().take().unwrap().wake();
                After::Settled
            }
            _ => After::Settled,
        };
        let ran = run(
            chains(),
            Seats::ONE,
            (false, Choice::Earliest),
            Asides::default(),
            work,
            (drop, || false),
        );
        let steps: Vec<usize> = ran.ran.iter().map(|&(step, _)| step).collect();
        assert_eq!(steps, [0, 1, 3, 0, 2, 4, 5, 6]);
        assert!(!ran.stopped);
    }

    /// A wake that comes before the step has given its seat back is not
    /// lost: here it is called from inside the step. Red (it never ends) if
    /// only a step that already stands aside is woken.
    #[test]
    fn a_wake_before_the_step_stands_aside_is_kept() {
        let times = AtomicUsize::new(0);
        let work = |at: Seated<'_>| {
            if at.step == 1 && times.fetch_add(1, Ordering::Relaxed) == 0 {
                at.wake().wake();
                return After::Aside;
            }
            After::Settled
        };
        let ran = run(
            chains(),
            Seats::ONE,
            (false, Choice::Earliest),
            Asides::default(),
            work,
            (drop, || false),
        );
        assert_eq!(times.load(Ordering::Relaxed), 2);
        assert_eq!(ran.ran.len(), 8);
    }

    /// **A run whose steps all stand aside ends when it is stopped**, on
    /// every seat, and not when what they wait for ends. Red (it never
    /// ends) if a stop is asked for only as a step starts.
    #[test]
    fn a_run_that_only_waits_can_be_stopped() {
        for seats in [1, 3] {
            let stop = AtomicBool::new(false);
            let bell: Mutex<Option<Arc<dyn Wake>>> = Mutex::new(None);
            let (aside, all) = std::sync::mpsc::channel();
            std::thread::scope(|scope| {
                let (stop, bell) = (&stop, &bell);
                let run = scope.spawn(move || {
                    run(
                        chains(),
                        Seats {
                            most: seats,
                            lent: true,
                        },
                        (false, Choice::Earliest),
                        Asides::default(),
                        |at| {
                            aside.send(at.step).unwrap();
                            After::Aside
                        },
                        (
                            |wake| *bell.lock().unwrap() = Some(wake),
                            || stop.load(Ordering::Relaxed),
                        ),
                    )
                });
                assert_eq!(all.iter().take(2).count(), 2);
                stop.store(true, Ordering::Relaxed);
                bell.lock().unwrap().as_ref().unwrap().wake();
                assert!(run.join().unwrap().stopped, "{seats} seats");
            });
        }
    }

    /// **A step that is woken starts, where the run may have a seat more**:
    /// step 0 stands aside; 1 makes 2 and 3 ready, which hold both seats
    /// hired so far; 0 is woken, with a third seat allowed. Red if it waits
    /// for 2 or 3.
    #[test]
    fn a_woken_step_does_not_wait_for_a_long_one() {
        struct Waits(Log);
        impl Account for Waits {
            type Done = After;
            fn started(&mut self, step: usize) {
                self.0.started(step);
            }
            fn ran(&mut self, _: usize, done: After) -> After {
                done
            }
            fn stopped(&mut self) {}
        }
        let plan = Plan::new([vec![], vec![], vec![1], vec![1]]);
        let wake: Mutex<Option<Arc<dyn Wake>>> = Mutex::new(None);
        let (long, again) = (AtomicUsize::new(0), AtomicBool::new(false));
        let late = AtomicBool::new(false);
        let pool = rayon::ThreadPoolBuilder::new().num_threads(3).build();
        pool.unwrap().install(|| {
            run(
                plan,
                Seats {
                    most: 3,
                    lent: true,
                },
                (false, Choice::Earliest),
                Waits(Log::default()),
                |at: Seated<'_>| {
                    match at.step {
                        0 if wake.lock().unwrap().is_none() => {
                            *wake.lock().unwrap() = Some(at.wake());
                            return After::Aside;
                        }
                        0 => again.store(true, Ordering::SeqCst),
                        1 => std::thread::sleep(std::time::Duration::from_millis(30)),
                        _ => {
                            if long.fetch_add(1, Ordering::SeqCst) == 1 {
                                let wake = wake.lock().unwrap().clone();
                                wake.unwrap().wake();
                            }
                            let from = std::time::Instant::now();
                            while !again.load(Ordering::SeqCst) {
                                if from.elapsed().as_secs() >= 3 {
                                    late.store(true, Ordering::SeqCst);
                                    break;
                                }
                                std::thread::sleep(std::time::Duration::from_millis(1));
                            }
                        }
                    }
                    After::Settled
                },
                (drop, || false),
            )
        });
        assert!(!late.load(Ordering::SeqCst), "it waited for a long step");
    }
}
