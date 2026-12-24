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
//! runs steps, and runs them there. Two steps on one pool would share its
//! queue: a step's inner map would then wait behind the other step, and a
//! worker waiting on a map could take the whole other step onto its stack
//! and finish it before returning.
//!
//! **The threads grow with the machine, and not with its square.** Each
//! pool is half as wide as the one before it, down to one thread
//! ([`width`]), and a step starts in the widest that is free. So where the
//! caller's pool has `n` threads, the pools of a run have fewer than `3n`
//! between them, and one long step beside many short ones has a full one.
//!
//! The board (what is ready, what is running, and the caller's own
//! account of the run) is under one lock, which no step runs under.

use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use geom_core::k_stats::Spawner;

/// The seats a run on this thread may use: as many as the pool it is in
/// has threads.
pub(super) fn seats_here() -> usize {
    rayon::current_num_threads()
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
    /// `step` starts.
    fn started(&mut self, step: usize);
    /// `step` is done. `false` where it did not settle, its caller having
    /// stopped the run while it ran.
    fn settled(&mut self, step: usize, done: Self::Done) -> bool;
    /// No further step starts, with some not started.
    fn stopped(&mut self);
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

struct Board<A> {
    account: A,
    needs: Vec<usize>,
    ready: BTreeSet<usize>,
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
    /// The pools that no seat is in: one for each seat past the first, less
    /// those that such a seat runs its steps in.
    pools: Vec<Arc<Pool>>,
    stopped: bool,
    panicked: std::thread::Result<()>,
}

impl<A> Board<A> {
    /// The widest pool that is free. There is one for every hired seat, and
    /// a seat that asks is in none.
    fn widest(&mut self) -> Arc<Pool> {
        let Some((at, _)) = (self.pools.iter().enumerate()).max_by_key(|(_, pool)| pool.width())
        else {
            unreachable!("a pool for each hired seat")
        };
        self.pools.swap_remove(at)
    }

    /// Whether a step is ready that no seat is on its way to.
    fn wants(&self) -> bool {
        self.ready.len() > self.coming
    }

    fn take(&mut self) -> Option<usize> {
        let step = match &mut self.choice {
            Choice::Earliest => self.ready.first().copied()?,
            #[cfg(any(test, feature = "test-support"))]
            Choice::Drawn(seed) => {
                if self.ready.is_empty() {
                    return None;
                }
                // xorshift64*: any nonzero word gives a sequence.
                *seed ^= *seed >> 12;
                *seed ^= *seed << 25;
                *seed ^= *seed >> 27;
                let drawn = seed.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32;
                let at = usize::try_from(drawn).unwrap_or(0) % self.ready.len();
                self.ready.iter().nth(at).copied()?
            }
        };
        self.ready.remove(&step);
        Some(step)
    }
}

struct Crew<'p, A, W, S> {
    board: Mutex<Board<A>>,
    bell: Condvar,
    readers: &'p [Vec<usize>],
    seats: usize,
    /// How many threads the caller's pool has.
    threads: usize,
    work: W,
    stop: S,
    spawner: Spawner,
}

/// **`plan`'s steps, each run by `work` once every step it reads has
/// settled**, on up to `seats` threads, and the account they were told
/// to. `stop` is asked before each step starts; once it answers `true`,
/// or a step does not settle, the running steps finish and no other
/// starts.
///
/// # Panics
///
/// With the panic of a step that panicked, once the running steps have
/// finished.
pub(super) fn run<A>(
    plan: Plan,
    seats: usize,
    choice: Choice,
    account: A,
    work: impl Fn(usize) -> A::Done + Sync,
    stop: impl Fn() -> bool + Sync,
) -> A
where
    A: Account + Send,
    A::Done: Send,
{
    let ready = (plan.needs.iter().enumerate())
        .filter(|&(_, &needs)| needs == 0)
        .map(|(step, _)| step)
        .collect();
    #[cfg(any(test, feature = "test-support"))]
    let choice = match choice {
        Choice::Drawn(seed) => Choice::Drawn(seed.max(1)),
        choice @ Choice::Earliest => choice,
    };
    let crew = Crew {
        board: Mutex::new(Board {
            account,
            needs: plan.needs,
            ready,
            choice,
            running: 0,
            free: 0,
            coming: 0,
            seated: 1,
            pools: Vec::new(),
            stopped: false,
            panicked: Ok(()),
        }),
        bell: Condvar::new(),
        readers: &plan.readers,
        seats,
        threads: rayon::current_num_threads(),
        work,
        stop,
        spawner: Spawner::here(),
    };
    std::thread::scope(|scope| crew.sit(scope, Seat::Caller));
    let board = crew
        .board
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner);
    if let Err(panicked) = board.panicked {
        resume_unwind(panicked);
    }
    board.account
}

impl<A, W, S> Crew<'_, A, W, S>
where
    A: Account + Send,
    A::Done: Send,
    W: Fn(usize) -> A::Done + Sync,
    S: Fn() -> bool + Sync,
{
    /// The board. A panic under the lock is the account's own; it ends
    /// the run ([`Self::sit`]), so nothing is read of a torn account.
    fn board(&self) -> MutexGuard<'_, Board<A>> {
        self.board.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// One seat, until nothing is left for it to do. A panic, a step's or
    /// the account's, is the run's, and ends it.
    fn sit<'scope, 'env>(&'env self, scope: &'scope std::thread::Scope<'scope, 'env>, seat: Seat) {
        let served = catch_unwind(AssertUnwindSafe(|| self.serve(scope, seat)));
        let mut board = self.board();
        if board.panicked.is_ok() {
            board.panicked = served;
        }
        drop(board);
        self.bell.notify_all();
    }

    fn serve<'scope, 'env>(
        &'env self,
        scope: &'scope std::thread::Scope<'scope, 'env>,
        seat: Seat,
    ) {
        let mut board = self.board();
        loop {
            if board.stopped || board.panicked.is_err() {
                return;
            }
            if !board.wants() {
                if board.ready.is_empty() && board.running == 0 {
                    return;
                }
                board.free += 1;
                board = self
                    .bell
                    .wait(board)
                    .unwrap_or_else(PoisonError::into_inner);
                board.free -= 1;
                continue;
            }
            let pool = match seat {
                Seat::Caller => None,
                Seat::Hired => Some(board.widest()),
            };
            board.coming += 1;
            drop(board);
            match &pool {
                None => self.steps(scope, None),
                Some(pool) => {
                    pool.install(|| self.spawner.run(|| self.steps(scope, Some(pool))));
                }
            }
            board = self.board();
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
        let mut board = self.board();
        board.coming -= 1;
        loop {
            let wider = |mine: &Arc<Pool>| board.pools.iter().any(|p| p.width() > mine.width());
            if board.stopped || board.panicked.is_err() || !board.wants() || pool.is_some_and(wider)
            {
                break;
            }
            if (self.stop)() {
                board.stopped = true;
                board.account.stopped();
                break;
            }
            let Some(step) = board.take() else {
                unreachable!("a step is ready")
            };
            board.running += 1;
            board.account.started(step);
            let hire = (board.wants() && board.free == 0 && board.seated < self.seats)
                .then_some(board.seated);
            board.seated += usize::from(hire.is_some());
            drop(board);
            if let Some(hired) = hire {
                self.hire(scope, hired - 1);
            }
            let done = (self.work)(step);
            board = self.board();
            board.running -= 1;
            if board.account.settled(step, done) {
                for &reader in &self.readers[step] {
                    board.needs[reader] -= 1;
                    if board.needs[reader] == 0 {
                        board.ready.insert(reader);
                    }
                }
            } else {
                board.stopped = true;
                board.account.stopped();
            }
            if board.free > 0 {
                self.bell.notify_all();
            }
        }
        board.pools.extend(pool.cloned());
    }

    /// One more seat, the `nth` past the first: a thread, and a pool more
    /// for the steps to run in. Where the system gives neither, the seats
    /// there are carry on, and the ready step waits for one of them.
    fn hire<'scope, 'env>(&'env self, scope: &'scope std::thread::Scope<'scope, 'env>, nth: usize) {
        let Some(pool) = Pool::lent(width(self.threads, nth)) else {
            return;
        };
        self.board().pools.push(Arc::new(pool));
        let _unstarted = std::thread::Builder::new()
            .name("evaluator".to_owned())
            .spawn_scoped(scope, move || self.sit(scope, Seat::Hired));
    }
}

/// Whose thread a seat is.
#[derive(Clone, Copy)]
enum Seat {
    /// The thread that called [`run`]: its steps run on it.
    Caller,
    /// One the run started: its steps run in a pool of the board's.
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
        fn settled(&mut self, step: usize, done: bool) -> bool {
            self.said.push((step, false));
            done
        }
        fn stopped(&mut self) {
            self.stopped = true;
        }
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
        let log = run(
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
        let log = run(chains(), 2, Choice::Earliest, Log::default(), work, || {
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
            let log = run(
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
        let log = run(chains(), 1, Choice::Earliest, Log::default(), work, || {
            stop.load(Ordering::Relaxed)
        });
        assert_eq!(log.said, [(0, true), (0, false), (1, true), (1, false)]);
        assert!(log.stopped);

        let ran = AtomicUsize::new(0);
        let count = |_| ran.fetch_add(1, Ordering::Relaxed) < 7;
        let log = run(chains(), 1, Choice::Earliest, Log::default(), count, || {
            ran.load(Ordering::Relaxed) == 7
        });
        assert!(!log.stopped);
    }

    /// A step that does not settle ends the run, and nothing that reads
    /// it starts.
    #[test]
    fn a_step_that_does_not_settle_stops_the_run() {
        let log = run(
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
                run(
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
            let log = run(chains(), 2, Choice::Earliest, Log::default(), work, || {
                false
            });
            log.said.len() == 14
        };
        let log = pool.install(|| {
            run(chains(), 2, Choice::Earliest, Log::default(), inner, || {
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
        let log = run(plan, 2, Choice::Earliest, Log::default(), work, || false);
        assert_eq!(log.said.len(), 8);
    }

    /// **A draw leaves the serial order**, on one seat too. Red if it takes
    /// the earliest step whatever its seed.
    #[test]
    fn some_draw_on_one_seat_is_not_the_serial_order() {
        let unlike = (0..20).filter(|&seed| {
            let draw = Choice::Drawn(seed);
            let log = run(chains(), 1, draw, Log::default(), |_| true, || false);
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
            pool.install(|| run(plan, 4, Choice::Earliest, Log::default(), work, || false));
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
            run(chains(), 2, Choice::Earliest, Log::default(), work, || {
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
}
