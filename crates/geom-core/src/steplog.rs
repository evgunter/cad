//! **Scratch, never merged: what a step of each cap costs.**
//!
//! `STEP_LOG=<dir>` has every thread write a file of the *questions* that it
//! asked, one line each: a question's name, its cap, what it spent, how it
//! ended, the time from its start to its end, the part of that inside other
//! questions, and what the leaf counters read over it. A *door* is a frame
//! with no cap of its own, for saying what a question lies inside.
//!
//! The time that the recorder itself takes is taken out of every frame.

#![allow(missing_docs, unsafe_code, unreachable_pub, clippy::all, clippy::pedantic)]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::Write as _;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

/// Margins decided.
pub const DECIDE: usize = 0;
/// Calls of a spline primitive (a basis row, a blossom, a hull of a window).
pub const SPLINE: usize = 1;
/// Coefficients that those calls combined.
pub const COEFF: usize = 2;
/// Interval operations (with `--cfg step_ops`).
pub const IVAL: usize = 3;
/// Symbolic operations.
pub const SYM: usize = 4;
/// Allocations (with `--cfg step_ops`).
pub const ALLOC: usize = 5;
/// Memo reads that a kept entry answered, and that none did.
pub const HIT: usize = 6;
pub const MISS: usize = 7;
/// Bytes allocated (with `--cfg step_ops`).
pub const BYTES: usize = 8;
/// Interval operations by kind (`--cfg step_ops`): sums, products, quotients
/// and roots, transcendentals. [`IVAL`] is their sum.
pub const KINDS: usize = 9;
pub const LEAVES: usize = 13;

thread_local! {
    static LEAF: [Cell<u64>; LEAVES] = const { [const { Cell::new(0) }; LEAVES] };
    static T: RefCell<Tracer> = RefCell::new(Tracer::new());
}

/// Adds `n` to a leaf counter.
#[inline]
pub fn leaf(k: usize, n: usize) {
    #[cfg(not(step_none))]
    let _ = LEAF.try_with(|c| c[k].set(c[k].get().wrapping_add(n as u64)));
}

fn leaves() -> [u64; LEAVES] {
    #[cfg(step_ops)]
    interval_transcendentals::steps::OPS.with(|ops| {
        LEAF.with(|c| {
            for (i, k) in ops.iter().enumerate() {
                c[KINDS + i].set(k.get());
            }
            c[IVAL].set(ops.iter().map(Cell::get).sum());
        });
    });
    LEAF.with(|c| std::array::from_fn(|i| c[i].get()))
}

/// Counts what is allocated.
#[cfg(step_ops)]
struct Counting;
#[cfg(step_ops)]
unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        leaf(ALLOC, 1);
        leaf(BYTES, l.size());
        unsafe { std::alloc::System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
        unsafe { std::alloc::System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: std::alloc::Layout, n: usize) -> *mut u8 {
        leaf(ALLOC, 1);
        leaf(BYTES, n);
        unsafe { std::alloc::System.realloc(p, l, n) }
    }
}
#[cfg(step_ops)]
#[global_allocator]
static COUNTING: Counting = Counting;

#[inline]
fn tsc() -> u64 {
    unsafe { core::arch::x86_64::_rdtsc() }
}

fn dir() -> Option<&'static str> {
    static D: OnceLock<Option<String>> = OnceLock::new();
    D.get_or_init(|| std::env::var("STEP_LOG").ok()).as_deref()
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Name {
    Is(&'static str),
    At(&'static str, u32, &'static str),
}
impl core::fmt::Display for Name {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Is(s) => f.write_str(s),
            Self::At(file, line, what) => {
                let file = file.rsplit_once("src/").map_or(*file, |x| x.1);
                write!(f, "{what}@{file}:{line}")
            }
        }
    }
}

const ATTRS: usize = 8;

#[derive(Clone, Copy)]
struct Frame {
    seq: u64,
    parent: u64,
    name: Name,
    cap: u64,
    scalar: &'static str,
    t0: u64,
    child: u64,
    counted: u64,
    spent: u64,
    end: &'static str,
    attrs: [(&'static str, u64); ATTRS],
    n_attrs: usize,
    door: bool,
    leaf: [u64; LEAVES],
}

struct Rec {
    f: Frame,
    depth: u32,
    ticks: u64,
    weight: u64,
}

#[derive(Default, Clone, Copy)]
struct Sum {
    n: u64,
    ticks: u64,
    child: u64,
    spent: u64,
}

struct Tracer {
    stack: Vec<Frame>,
    recs: Vec<Rec>,
    sums: HashMap<(Name, &'static str), Sum>,
    seq: u64,
    paused: u64,
    wrote: u64,
    out: Option<std::fs::File>,
    born: (u64, std::time::Instant),
}

impl Tracer {
    fn new() -> Self {
        Self {
            stack: Vec::new(),
            recs: Vec::new(),
            sums: HashMap::new(),
            seq: 0,
            paused: 0,
            wrote: 0,
            out: None,
            born: (tsc(), std::time::Instant::now()),
        }
    }

    fn flush(&mut self) {
        let Some(dir) = dir() else { return };
        static THREAD: AtomicU32 = AtomicU32::new(0);
        let out = self.out.get_or_insert_with(|| {
            let n = THREAD.fetch_add(1, Ordering::Relaxed);
            let mut f = std::fs::File::create(format!("{dir}/{}-{n}.tsv", std::process::id()))
                .expect("the log's directory");
            let args: Vec<String> = std::env::args().collect();
            let test = args.iter().skip(1).find(|a| !a.starts_with('-'));
            let label = std::env::var("STEP_LABEL").unwrap_or_default();
            let _ = writeln!(
                f,
                "T\t{label}\t{}\t{}",
                args.first().map_or("?", |s| s.rsplit('/').next().unwrap_or("?")),
                test.map_or("?", |s| s)
            );
            f
        });
        let mut s = String::with_capacity(self.recs.len() * 160);
        use core::fmt::Write as _;
        for r in self.recs.drain(..) {
            let f = &r.f;
            let _ = write!(
                s,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                if f.door { 'D' } else { 'Q' }, f.seq, f.parent, r.depth, f.name, f.scalar, f.cap, f.spent, f.end, r.ticks,
                f.child, f.counted, r.weight
            );
            for l in f.leaf {
                let _ = write!(s, "\t{l}");
            }
            s.push('\t');
            for (k, v) in &f.attrs[..f.n_attrs] {
                let _ = write!(s, "{k}={v};");
            }
            s.push('\n');
        }
        let _ = out.write_all(s.as_bytes());
    }
}

impl Drop for Tracer {
    fn drop(&mut self) {
        if dir().is_none() || (self.seq == 0) {
            return;
        }
        self.flush();
        self.close();
    }
}

impl Tracer {
    /// Writes the sums so far.
    fn close(&mut self) {
        let (t, at) = self.born;
        let mut s = String::new();
        use core::fmt::Write as _;
        for ((name, scalar), x) in &self.sums {
            let _ = writeln!(
                s,
                "S\t{name}\t{scalar}\t{}\t{}\t{}\t{}",
                x.n, x.ticks, x.child, x.spent
            );
        }
        let _ = writeln!(
            s,
            "Z\t{}\t{}\t{}",
            tsc().wrapping_sub(t),
            at.elapsed().as_nanos(),
            self.paused
        );
        if let Some(out) = &mut self.out {
            let _ = out.write_all(s.as_bytes());
        }
    }
}

/// An open frame, closed when it is dropped. The number is its place on the
/// thread's stack, `u32::MAX` where nothing records.
#[derive(Debug)]
pub struct Q(u32, u64);

fn open(name: Name, cap: u64, scalar: &'static str, door: bool) -> Q {
    if dir().is_none() {
        return Q(u32::MAX, 0);
    }
    let into = tsc();
    T.try_with(|t| {
        let mut t = t.borrow_mut();
        t.seq += 1;
        let (seq, parent) = (t.seq, t.stack.last().map_or(0, |f| f.seq));
        let at = t.stack.len() as u32;
        t.stack.push(Frame {
            seq,
            parent,
            name,
            cap,
            scalar,
            t0: 0,
            child: 0,
            counted: 0,
            spent: 0,
            end: "",
            attrs: [("", 0); ATTRS],
            n_attrs: 0,
            door,
            leaf: leaves(),
        });
        let now = tsc();
        t.paused += now - into;
        let paused = t.paused;
        if let Some(f) = t.stack.last_mut() {
            f.t0 = now - paused;
        }
        Q(at, seq)
    })
    .unwrap_or(Q(u32::MAX, 0))
}

/// Opens a question of `cap`, at `scalar` (a type's name).
pub fn q(name: &'static str, cap: usize, scalar: &'static str) -> Q {
    open(Name::Is(name), cap as u64, scalar, false)
}

/// Opens a question named by the place that asks it.
#[track_caller]
pub fn q_at(what: &'static str, cap: usize, scalar: &'static str) -> Q {
    let at = core::panic::Location::caller();
    open(Name::At(at.file(), at.line(), what), cap as u64, scalar, false)
}

/// Opens a door: a frame with no cap.
pub fn d(name: &'static str, scalar: &'static str) -> Q {
    open(Name::Is(name), 0, scalar, true)
}

/// Opens a door of a name made at run time.
pub fn scene(name: &str) -> Q {
    d(Box::leak(name.to_owned().into_boxed_str()), "")
}

impl Q {
    fn on(&self, f: impl FnOnce(&mut Frame)) {
        if self.0 != u32::MAX {
            let _ = T.try_with(|t| {
                if let Some(frame) = t.borrow_mut().stack.get_mut(self.0 as usize)
                    && frame.seq == self.1
                {
                    f(frame);
                }
            });
        }
    }
    pub fn spent(&self, n: usize) {
        self.on(|f| f.spent = n as u64);
    }
    pub fn add(&self, n: usize) {
        self.on(|f| f.spent += n as u64);
    }
    pub fn end(&self, how: &'static str) {
        self.on(|f| f.end = how);
    }
    pub fn at(&self, k: &'static str, v: usize) {
        self.on(|f| {
            if f.n_attrs < ATTRS {
                f.attrs[f.n_attrs] = (k, v as u64);
                f.n_attrs += 1;
            }
        });
    }
}

impl Drop for Q {
    fn drop(&mut self) {
        if self.0 == u32::MAX {
            return;
        }
        let into = tsc();
        let _ = T.try_with(|t| {
            let mut t = t.borrow_mut();
            let now = into - t.paused;
            if t.stack.get(self.0 as usize).is_none_or(|f| f.seq != self.1) {
                return;
            }
            while t.stack.len() > self.0 as usize {
                let Some(mut f) = t.stack.pop() else { break };
                let ticks = now.saturating_sub(f.t0);
                let l = leaves();
                for (a, b) in f.leaf.iter_mut().zip(l) {
                    *a = b.wrapping_sub(*a);
                }
                let own = if f.door { f.counted } else { ticks };
                if let Some(up) = t.stack.last_mut() {
                    up.child += ticks;
                    up.counted += own;
                }
                let sum = t.sums.entry((f.name, f.scalar)).or_default();
                sum.n += 1;
                sum.ticks += ticks;
                sum.child += f.child;
                sum.spent += f.spent;
                // All of a name's first records, and then ever fewer, each
                // weighing for those it stands for.
                let every = (sum.n / 20_000).max(1).next_power_of_two();
                if sum.n % every == 0 {
                    let depth = t.stack.len() as u32;
                    t.recs.push(Rec {
                        f,
                        depth,
                        ticks,
                        weight: every,
                    });
                }
            }
            // A worker of a pool never drops what it holds, so whenever its
            // stack is empty it writes all: the last `S` lines stand.
            if t.recs.len() > 50_000 || (t.stack.is_empty() && into - t.wrote > 200_000_000) {
                t.flush();
                if t.stack.is_empty() {
                    t.close();
                    t.wrote = tsc();
                }
            }
            t.paused += tsc() - into;
        });
    }
}

/// `items` one after another on this thread, whatever map asked.
pub fn serially<P, R>(items: P, run: impl Fn(P::Item) -> R) -> Vec<R>
where
    P: rayon::iter::IntoParallelIterator,
{
    use rayon::iter::ParallelIterator as _;
    let items: Vec<P::Item> = items.into_par_iter().collect();
    items.into_iter().map(run).collect()
}
