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
//! **No step waits inside another.** Every seat but the first is a
//! thread with a rayon pool of its own, and the parallel work inside its
//! step runs there; the first seat's runs in the pool the caller was in.
//! Two seats on one pool would share its queue: a step's inner map would
//! then wait behind another step's, and a worker waiting on a map could
//! take a whole step onto its stack and finish it before returning.
//!
//! The board (what is ready, what is running, and the caller's own
//! account of the run) is under one lock, which no step runs under.

use std::any::Any;
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use geom_core::k_stats::Spawner;

/// **The most seats a run is given**, whatever the machine: each seat
/// past the first brings a pool as wide as the machine for the maps
/// inside its step, so seats and pools together grow with its square.
const MOST_SEATS: usize = 8;

/// The seats a run on this thread may use: as many as the pool it is in
/// has threads, up to [`MOST_SEATS`].
pub(super) fn seats_here() -> usize {
    rayon::current_num_threads().min(MOST_SEATS)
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
/// board's lock, so one call at a time.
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
    /// Seats at the board, the calling thread's included.
    seated: usize,
    stopped: bool,
    panicked: Option<Box<dyn Any + Send>>,
}

impl<A> Board<A> {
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
            seated: 1,
            stopped: false,
            panicked: None,
        }),
        bell: Condvar::new(),
        readers: &plan.readers,
        seats,
        work,
        stop,
        spawner: Spawner::here(),
    };
    std::thread::scope(|scope| crew.sit(scope));
    let board = crew
        .board
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner);
    if let Some(panicked) = board.panicked {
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
    fn sit<'scope, 'env>(&'env self, scope: &'scope std::thread::Scope<'scope, 'env>) {
        if let Err(panicked) = catch_unwind(AssertUnwindSafe(|| self.serve(scope))) {
            self.board().panicked.get_or_insert(panicked);
        }
        self.bell.notify_all();
    }

    fn serve<'scope, 'env>(&'env self, scope: &'scope std::thread::Scope<'scope, 'env>) {
        let mut board = self.board();
        loop {
            if board.stopped || board.panicked.is_some() {
                return;
            }
            if board.ready.is_empty() {
                if board.running == 0 {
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
            if (self.stop)() {
                board.stopped = true;
                board.account.stopped();
                return;
            }
            let Some(step) = board.take() else {
                unreachable!("a step is ready")
            };
            board.running += 1;
            board.account.started(step);
            let hire = !board.ready.is_empty() && board.free == 0 && board.seated < self.seats;
            board.seated += usize::from(hire);
            drop(board);
            if hire {
                self.hire(scope);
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
            self.bell.notify_all();
        }
    }

    /// One more seat: a thread, and a pool of its own for the maps inside
    /// its steps. Where the system gives neither, the seats there are
    /// carry on, and the ready step waits for one of them.
    fn hire<'scope, 'env>(&'env self, scope: &'scope std::thread::Scope<'scope, 'env>) {
        let Some(pool) = Pool::lent() else {
            return;
        };
        let seat = move || pool.install(|| self.spawner.run(|| self.sit(scope)));
        let _unstarted = std::thread::Builder::new()
            .name("evaluator".to_owned())
            .spawn_scoped(scope, seat);
    }
}

/// **A seat's rayon pool, lent for one run and handed back**: a pool
/// takes longer to start than most steps take to run.
struct Pool(Option<rayon::ThreadPool>);

/// The pools no seat holds.
static UNLENT: Mutex<Vec<rayon::ThreadPool>> = Mutex::new(Vec::new());

impl Pool {
    /// A pool as wide as the calling thread's, `None` where the system
    /// starts none.
    fn lent() -> Option<Self> {
        let threads = rayon::current_num_threads();
        let held = {
            let mut unlent = UNLENT.lock().unwrap_or_else(PoisonError::into_inner);
            (unlent.iter())
                .position(|pool| pool.current_num_threads() == threads)
                .map(|at| unlent.swap_remove(at))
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

    fn install<R: Send>(&self, work: impl FnOnce() -> R + Send) -> R {
        match &self.0 {
            Some(pool) => pool.install(work),
            None => unreachable!("a pool is handed back only when it is dropped"),
        }
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        UNLENT
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(self.0.take());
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

    /// A step's panic is the run's, with its own words, on any seat.
    #[test]
    fn a_steps_panic_is_the_runs() {
        for seats in [1, 3] {
            let met = Barrier::new(seats.min(2));
            let work = |step: usize| {
                if step < 2 {
                    met.wait();
                }
                assert!(step != 1, "step one gave way");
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
            assert_eq!(said.downcast_ref::<&str>(), Some(&"step one gave way"));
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
