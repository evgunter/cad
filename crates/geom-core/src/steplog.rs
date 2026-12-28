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

/// A place in this thread's block, to measure others' from.
pub fn anchor() -> usize {
    LEAF.with(|l| l.as_ptr() as usize)
}

/// Adds `n` to a leaf counter.
#[inline]
pub fn leaf(k: usize, n: usize) {
    #[cfg(step_ops)]
    if k == DECIDE {
        interval_transcendentals::steps::tick(2 * n as i64);
    }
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


/// **Cold runs**, by `STEP_MEMO`: `cold` has every memo read as empty by each
/// question that no other holds, `coldop` by each operation that no other holds.
fn mode() -> (bool, bool) {
    static M: OnceLock<(bool, bool)> = OnceLock::new();
    *M.get_or_init(|| {
        let s = std::env::var("STEP_MEMO").unwrap_or_default();
        (s == "cold", s == "coldop")
    })
}
static EPOCH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
/// The scope that memos are read as empty by, by number; 0 where none is.
pub fn epoch() -> u64 {
    if mode().0 || mode().1 { EPOCH.load(Ordering::Relaxed) } else { 0 }
}

/// The weight counted so far on this thread: interval operations, and two a margin.
#[inline]
fn raw() -> u64 {
    let d = LEAF.with(|l| l[DECIDE].get());
    #[cfg(step_ops)]
    let i = interval_transcendentals::steps::OPS.with(|ops| ops.iter().map(Cell::get).fold(0u64, u64::wrapping_add));
    #[cfg(not(step_ops))]
    let i = 0u64;
    i.wrapping_add(2 * d)
}

/// One entry of a store: what its computation counted itself, the entries that
/// it read and how often, and its whole count by the two rules that keep one
/// number.
#[derive(Clone, Default)]
struct Ent {
    what: &'static str,
    own: u64,
    kids: Vec<(u32, u32)>,
    /// Each entry it reads charged once in it, at that entry's own whole count.
    once: u64,
    /// Each read charged.
    each: u64,
    mark: [u64; 3],
    list: [u64; 3],
    known: bool,
    epoch: u64,
    by: (&'static str, &'static str),
}
struct Doing {
    id: u32,
    from: u64,
    inner: u64,
    kids: Vec<(u32, u32)>,
}
/// Every way of counting, kept side by side: one thread at a time.
#[derive(Default)]
struct Reg {
    ents: Vec<Ent>,
    keys: HashMap<(usize, u64, u64), u32>,
    doing: Vec<Doing>,
    /// What was counted inside entries' computations.
    inside: u64,
    /// Beside the base: each hit charged; then a scope's first read charged by
    /// one number, and by the list, for a question, a named question, an operation.
    extra: [u64; 7],
    scope: [u64; 3],
    open: [u32; 3],
    told: u32,
}
static REG: std::sync::LazyLock<std::sync::Mutex<Reg>> = std::sync::LazyLock::new(Default::default);
fn reg<R>(f: impl FnOnce(&mut Reg) -> R) -> R {
    f(&mut REG.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
}
fn side(name: &str, line: &str) {
    static F: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);
    let Some(d) = dir() else { return };
    let mut f = F.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let f = f.get_or_insert_with(|| {
        std::fs::File::create(format!("{d}/{}.side", std::process::id())).expect("the log's directory")
    });
    let who = std::thread::current();
    let _ = writeln!(f, "{name}\t{}\t{line}", who.name().unwrap_or("?"));
}
fn tracing() -> bool {
    static T: OnceLock<Option<String>> = OnceLock::new();
    T.get_or_init(|| std::env::var("STEP_TRACE").ok())
        .as_deref()
        .is_some_and(|t| std::thread::current().name().is_some_and(|n| n.contains(t)))
}

/// The entry of `key` in the store at `store`, whether or not it is held.
pub fn entry<K: std::hash::Hash>(store: usize, what: &'static str, key: &K) -> u32 {
    use std::hash::Hasher as _;
    let hash = |salt: u64| {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        h.write_u64(salt);
        key.hash(&mut h);
        h.finish()
    };
    let k = (store, hash(1), hash(2));
    reg(|r| {
        if let Some(&id) = r.keys.get(&k) {
            return id;
        }
        let id = r.new_ent(what);
        r.keys.insert(k, id);
        id
    })
}
/// A read of a table that the process keeps: `held` or not, and `build`, which
/// is run where it is not, and where a cold run reads it as empty.
pub fn tabled<K: std::hash::Hash>(what: &'static str, key: &K, held: bool, build: impl FnOnce()) {
    let id = entry(what.as_ptr() as usize, what, key);
    let now = epoch();
    let hit = held && reg(|r| core::mem::replace(&mut r.ents[id as usize].epoch, now) == now);
    if !hit {
        let c = computing_by(id, &build);
        build();
        drop(c);
        reg(|r| r.ents[id as usize].epoch = now);
    }
    read(id, hit);
}
/// A new entry, of a store that holds one value. Never 0.
pub fn held(what: &'static str) -> u32 {
    reg(|r| r.new_ent(what))
}
/// A new entry with the counts of `from`: a clone's.
pub fn held_like(from: u32) -> u32 {
    reg(|r| {
        let mut e = r.ents[from as usize].clone();
        (e.mark, e.list) = ([0; 3], [0; 3]);
        r.ents.push(e);
        r.ents.len() as u32 - 1
    })
}
/// An entry's value being computed.
pub struct Computing(usize);
/// [`computing`], by which computation (its type's name).
pub fn computing_by<F>(id: u32, _: &F) -> Computing {
    reg(|r| r.ents[id as usize].by = (r.ents[id as usize].by.1, core::any::type_name::<F>()));
    computing(id)
}
pub fn computing(id: u32) -> Computing {
    let from = raw();
    reg(|r| {
        r.doing.push(Doing { id, from, inner: 0, kids: Vec::new() });
        Computing(r.doing.len() - 1)
    })
}
impl Drop for Computing {
    fn drop(&mut self) {
        let now = raw();
        let mut tell = None;
        reg(|r| {
            while r.doing.len() > self.0 {
                let Some(mut d) = r.doing.pop() else { break };
                let all = now.wrapping_sub(d.from);
                match r.doing.last_mut() {
                    Some(up) => up.inner += all,
                    None => r.inside += all,
                }
                if std::thread::panicking() {
                    continue;
                }
                d.kids.sort_unstable();
                d.kids.dedup_by(|b, a| {
                    let same = a.0 == b.0;
                    if same {
                        a.1 = a.1.saturating_add(b.1);
                    }
                    same
                });
                let own = all - d.inner;
                let (mut once, mut each) = (own, own);
                for &(k, n) in &d.kids {
                    let k = &r.ents[k as usize];
                    once = once.saturating_add(k.once);
                    each = each.saturating_add(k.each.saturating_mul(u64::from(n)));
                }
                let e = &mut r.ents[d.id as usize];
                if e.known && (e.own != own || e.once != once) && r.told < 3000 {
                    r.told += 1;
                    tell = Some(format!(
                        "{}\t{}\town {} -> {own}\tonce {} -> {once}\tkids {} -> {}\t{}\t-> {}",
                        d.id, e.what, e.own, e.once, e.kids.len(), d.kids.len(), e.by.0, e.by.1
                    ));
                }
                (e.own, e.once, e.each, e.kids, e.known) = (own, once, each, d.kids, true);
            }
        });
        if let Some(t) = tell {
            side("differs", &t);
        }
    }
}
impl Reg {
    fn new_ent(&mut self, what: &'static str) -> u32 {
        if self.ents.is_empty() {
            self.ents.push(Ent::default());
        }
        self.ents.push(Ent { what, ..Ent::default() });
        self.ents.len() as u32 - 1
    }
    fn scoped(&mut self, s: usize, opens: bool) {
        if opens {
            if self.open[s] == 0 {
                self.scope[s] += 1;
            }
            self.open[s] += 1;
        } else {
            self.open[s] = self.open[s].saturating_sub(1);
        }
    }
    fn read(&mut self, id: u32) {
        if let Some(d) = self.doing.last_mut() {
            match d.kids.last_mut() {
                Some(k) if k.0 == id => k.1 = k.1.saturating_add(1),
                _ => d.kids.push((id, 1)),
            }
            return;
        }
        let e = &self.ents[id as usize];
        let (once, each) = (e.once, e.each);
        self.extra[0] = self.extra[0].wrapping_add(each);
        for s in 0..3 {
            let now = if self.open[s] == 0 {
                // Outside every scope each read stands alone.
                self.scope[s] += 1;
                self.scope[s]
            } else {
                self.scope[s]
            };
            if self.ents[id as usize].mark[s] != now {
                self.ents[id as usize].mark[s] = now;
                self.extra[1 + 2 * s] = self.extra[1 + 2 * s].wrapping_add(once);
            }
            let mut due = vec![id];
            while let Some(k) = due.pop() {
                let e = &mut self.ents[k as usize];
                if e.list[s] != now {
                    e.list[s] = now;
                    self.extra[2 + 2 * s] = self.extra[2 + 2 * s].wrapping_add(e.own);
                    due.extend(e.kids.iter().map(|k| k.0));
                }
            }
        }
    }
    fn ways(&self) -> [u64; WAYS] {
        let now = raw();
        let base = now.wrapping_sub(self.inside);
        std::array::from_fn(|i| if i == 0 { now } else { base.wrapping_add(self.extra[i - 1]) })
    }
}
/// `id`'s value was read, computed for it or held.
pub fn read(id: u32, hit: bool) {
    let now = raw();
    let t = reg(|r| {
        r.read(id);
        tracing().then(|| {
            let e = &r.ents[id as usize];
            format!("{id}\t{}\t{hit}\town {}\tonce {}\tat {}\tdepth {}", e.what, e.own, e.once, now.wrapping_sub(r.inside), r.doing.len())
        })
    });
    if let Some(t) = t {
        side("read", &t);
    }
}
/// The raw count; each hit charged; and a scope's first read charged, by one
/// number and by the list: a question, a named question, an operation.
pub const WAYS: usize = 8;

fn dir() -> Option<&'static str> {
    static D: OnceLock<Option<String>> = OnceLock::new();
    D.get_or_init(|| {
        #[cfg(step_ops)]
        stacks::arm();
        std::env::var("STEP_LOG").ok()
    })
    .as_deref()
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
    kind: char,
    /// No other question, named question or operation of its kind holds it.
    outer: bool,
    inside: bool,
    leaf: [u64; LEAVES],
    ways: [u64; WAYS],
    tally: Tally,
    /// The raw count at its first charge.
    first: Option<u64>,
}

/// What a frame's outermost questions came to: raw, and by the operation's list.
#[derive(Clone, Copy, Default)]
struct Tally {
    n: u64,
    sum: [u64; 2],
    most: ([u64; 2], Option<Name>),
    named: u64,
    most_named: ([u64; 2], Option<Name>),
    reading: [u64; 2],
    refine: [u64; 2],
    cap: Option<(Name, u64)>,
    /// What the input fixes: volumes' first readings, faces read once more,
    /// the structural checks, and a counter's work before its first charge.
    fixed: [u64; 4],
    /// Outermost questions outside those, and the ones inside the checks.
    search: u64,
    checked: u64,
    faces: u64,
}
fn fixed(name: Name) -> Option<usize> {
    let Name::Is(n) = name else { return None };
    ["volume.reading", "volume.rederive", "structural_via"].iter().position(|x| *x == n)
}
fn mix(a: [u64; 2], b: [u64; 2]) -> [u64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

struct Rec {
    why: Option<String>,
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
            // Many tests of one process: each has its thread, by its name.
            let here = std::thread::current();
            let test = if args.iter().filter(|a| a.contains("::")).count() > 1 {
                here.name().map(String::from)
            } else {
                test.cloned()
            };
            let label = std::env::var("STEP_LABEL").unwrap_or_default();
            let _ = writeln!(
                f,
                "T\t{label}\t{}\t{}",
                args.first().map_or("?", |s| s.rsplit('/').next().unwrap_or("?")),
                test.as_deref().unwrap_or("?")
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
                f.kind, f.seq, f.parent, r.depth, f.name, f.scalar, f.cap, f.spent, f.end, r.ticks,
                f.child, f.counted, r.weight
            );
            for l in f.leaf {
                let _ = write!(s, "\t{l}");
            }
            for w in f.ways {
                let _ = write!(s, "\t{w}");
            }
            s.push('\t');
            let x = &f.tally;
            let _ = write!(s, "outer={};inside={};", u8::from(f.outer), u8::from(f.inside));
            if f.kind == 'O' || f.kind == 'U' {
                let _ = write!(
                    s,
                    "reading={};again={};checks={};first={};search={};checked={};most_faces={};",
                    x.fixed[0], x.fixed[1], x.fixed[2], x.fixed[3], x.search, x.checked, x.faces
                );
            }
            if x.n + x.named > 0 && f.kind != 'Q' {
                let _ = write!(
                    s,
                    "n={};sum={};sumb={};read={};readb={};refine={};refineb={};named={};",
                    x.n, x.sum[0], x.sum[1], x.reading[0], x.reading[1], x.refine[0], x.refine[1], x.named
                );
                for (tag, (w, name)) in [("most", x.most), ("mostb", (x.most.0, x.most.1)), ("usual", x.most_named), ("usualb", x.most_named)] {
                    if let Some(name) = name {
                        let _ = write!(s, "{tag}!{name}={};", w[usize::from(tag.ends_with('b'))]);
                    }
                }
            }
            if let Some((name, cap)) = x.cap {
                let _ = write!(s, "cap!{name}={cap};");
            }
            for (k, v) in &f.attrs[..f.n_attrs] {
                let _ = write!(s, "{k}={v};");
            }
            if let Some(why) = &r.why {
                let _ = write!(s, "\t{why}");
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

fn open(name: Name, cap: u64, scalar: &'static str, kind: char) -> Q {
    let door = kind != 'Q';
    if dir().is_none() {
        return Q(u32::MAX, 0);
    }
    let into = tsc();
    T.try_with(|t| {
        let mut t = t.borrow_mut();
        t.seq += 1;
        let outer = t.stack.iter().all(|f| f.kind != kind);
        if outer && ((kind == 'Q' && mode().0) || (kind == 'O' && mode().1)) {
            EPOCH.fetch_add(1, Ordering::Relaxed);
        }
        let (ways, inside) = reg(|r| {
            if let Some(s) = "QUO".find(kind) {
                r.scoped(s, true);
            }
            (r.ways(), !r.doing.is_empty())
        });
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
            kind,
            outer,
            inside,
            leaf: leaves(),
            ways,
            tally: Tally::default(),
            first: None,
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
    open(Name::Is(name), cap as u64, scalar, 'Q')
}

/// Opens a question named by the place that asks it.
#[track_caller]
pub fn q_at(what: &'static str, cap: usize, scalar: &'static str) -> Q {
    let at = core::panic::Location::caller();
    open(Name::At(at.file(), at.line(), what), cap as u64, scalar, 'Q')
}

/// Opens a door: a frame with no cap.
pub fn d(name: &'static str, scalar: &'static str) -> Q {
    open(Name::Is(name), 0, scalar, 'D')
}

/// `f` as an operation (`O`) or a question that a user would name (`U`), and
/// why it refused, as `why` reads it.
pub fn within<R>(kind: char, name: &'static str, scalar: &'static str, f: impl FnOnce() -> R, why: impl FnOnce(&R) -> Option<String>) -> R {
    let q = open(Name::Is(name), 0, scalar, kind);
    let r = f();
    if q.0 != u32::MAX && let Some(why) = why(&r) {
        q.end("refused");
        WHY.with(|w| *w.borrow_mut() = Some(why));
    }
    drop(q);
    r
}
thread_local! {
    static WHY: RefCell<Option<String>> = const { RefCell::new(None) };
}
/// [`within`], a refusal said by its `Debug` text's head.
pub fn within_res<R, E: core::fmt::Debug>(kind: char, name: &'static str, scalar: &'static str, f: impl FnOnce() -> Result<R, E>) -> Result<R, E> {
    within(kind, name, scalar, f, |r| r.as_ref().err().map(head))
}
/// The first characters of `x`'s `Debug` text.
pub fn head(x: &impl core::fmt::Debug) -> String {
    struct W(String);
    impl core::fmt::Write for W {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            self.0.extend(s.chars().map(|c| if c == '\t' || c == '\n' || c == ';' { ' ' } else { c }));
            if self.0.len() > 240 { Err(core::fmt::Error) } else { Ok(()) }
        }
    }
    let mut w = W(String::new());
    let _ = core::fmt::write(&mut w, format_args!("{x:?}"));
    w.0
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
        self.on(|f| {
            f.spent += n as u64;
            f.first.get_or_insert_with(raw);
        });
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
                let ways = reg(|r| {
                    let w = r.ways();
                    if let Some(s) = "QUO".find(f.kind) {
                        r.scoped(s, false);
                    }
                    w
                });
                let before = f.first.map_or(ways[0], |x| x).wrapping_sub(f.ways[0]);
                for (a, b) in f.ways.iter_mut().zip(ways) {
                    *a = b.wrapping_sub(*a);
                }
                let two = [f.ways[0], f.ways[7]];
                let read = matches!(f.name, Name::Is("volume.reading"));
                let refined = matches!(f.name, Name::Is("volume.refine"));
                let held = t.stack.iter().find_map(|f| fixed(f.name));
                let kind = fixed(f.name);
                let faces = f.attrs[..f.n_attrs].iter().find(|a| a.0 == "faces").map_or(0, |a| a.1);
                let counter = matches!(f.name, Name::At(_, _, "counter"));
                for up in &mut t.stack {
                    let x = &mut up.tally;
                    if kind == Some(0) {
                        x.faces = x.faces.max(faces);
                    }
                    if let (Some(k), None) = (kind, held) {
                        x.fixed[k] += two[0];
                    }
                    if f.kind == 'Q' && f.outer && kind.is_none() {
                        match held {
                            None => {
                                let first = if counter { before } else { 0 };
                                x.fixed[3] += first;
                                x.search += two[0] - first;
                            }
                            Some(2) => x.checked += two[0],
                            Some(_) => {}
                        }
                    }
                    if f.kind == 'Q' && f.outer {
                        x.n += 1;
                        x.sum = mix(x.sum, two);
                        if two[0] >= x.most.0[0] {
                            x.most = (two, Some(f.name));
                        }
                    }
                    if f.kind == 'U' && f.outer {
                        x.named += 1;
                        if two[0] >= x.most_named.0[0] {
                            x.most_named = (two, Some(f.name));
                        }
                    }
                    if read {
                        x.reading = mix(x.reading, two);
                    }
                    if refined {
                        x.refine = mix(x.refine, two);
                    }
                    if f.kind == 'Q' && f.end == "cap" {
                        x.cap = Some((f.name, f.cap));
                    }
                }
                let why = if f.end == "refused" { WHY.with(|w| w.borrow_mut().take()) } else { None };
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
                // One that weighs much, or is an operation or a named question, is
                // always kept, and stands for itself.
                let great = matches!(f.kind, 'O' | 'U') || (f.kind == 'Q' && f.outer && f.ways[2].max(f.ways[0]) >= 20_000);
                let every = if great { 1 } else { (sum.n / 2_000).max(1).next_power_of_two() };
                if sum.n % every == 0 {
                    let depth = t.stack.len() as u32;
                    t.recs.push(Rec {
                        why,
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

/// **Samples of the stack, one in so many units** (`STEP_STACK=<units>`): the
/// return addresses, by the outermost question and the innermost one.
#[cfg(step_ops)]
mod stacks {
    use super::*;
    thread_local! {
        static S: RefCell<Seen> = RefCell::new(Seen(HashMap::new()));
    }
    type Key = (Option<Name>, Option<Name>, Option<Name>, Vec<usize>);
    struct Seen(HashMap<Key, u64>);
    impl Drop for Seen {
        fn drop(&mut self) {
            write(&self.0);
        }
    }
    fn write(seen: &HashMap<Key, u64>) {
        static N: AtomicU32 = AtomicU32::new(0);
        let Some(d) = dir() else { return };
        if seen.is_empty() {
            return;
        }
        let n = N.fetch_add(1, Ordering::Relaxed);
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
        let base = maps.split('-').next().and_then(|x| usize::from_str_radix(x, 16).ok()).unwrap_or(0);
        let mut s = String::new();
        use core::fmt::Write as _;
        let show = |n: &Option<Name>| n.map_or("-".to_owned(), |n| n.to_string());
        for ((op, outer, inner, at), n) in seen {
            let _ = write!(s, "{n}\t{}\t{}\t{}\t", show(op), show(outer), show(inner));
            for a in at {
                let _ = write!(s, "{:x} ", a.wrapping_sub(base));
            }
            s.push('\n');
        }
        let _ = std::fs::write(format!("{d}/{}-{n}.stk", std::process::id()), s);
    }
    fn sample() {
        let mut fp: usize;
        // SAFETY: reads a register.
        unsafe { core::arch::asm!("mov {}, rbp", out(reg) fp) };
        let mut at = Vec::with_capacity(64);
        while at.len() < 160 && fp != 0 && fp % 8 == 0 {
            // SAFETY: a frame pointer of this build's own frames.
            let (up, ret) = unsafe { (*(fp as *const usize), *((fp + 8) as *const usize)) };
            if ret == 0 { break }
            at.push(ret - 1);
            if up <= fp || up - fp > 1 << 22 { break }
            fp = up;
        }
        let (mut op, mut outer, mut inner) = (None, None, None);
        let _ = T.try_with(|t| {
            if let Ok(t) = t.try_borrow() {
                op = t.stack.iter().find(|f| f.kind == 'O').map(|f| f.name);
                outer = t.stack.iter().find(|f| f.kind == 'Q').map(|f| f.name);
                inner = t.stack.iter().rev().find(|f| f.kind == 'Q').map(|f| f.name);
            }
        });
        let _ = S.try_with(|s| {
            if let Ok(mut s) = s.try_borrow_mut() {
                *s.0.entry((op, outer, inner, at)).or_default() += 1;
            }
        });
    }
    pub(super) fn arm() {
        if let Some(n) = std::env::var("STEP_STACK").ok().and_then(|n| n.parse().ok()) {
            let _ = interval_transcendentals::steps::HOOK.set((sample, n));
        }
    }
}
