//! Reviewer probes of PR 11130: `boolean_by_solid` against the per-piece rule
//! worked out over a grid of cells, with descent and records.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};

use geom_core::Tol;
use topo::test_support as common;
use topo::{AtRestBody, BooleanError, BooleanOp, BooleanResult, Built, SolidKey, SweepStrategy};

pub type Brick = [(f64, f64); 3];
type CellAt = [usize; 3];

pub struct Lcg(pub u64);
impl Lcg {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let mut x = self.0;
        x ^= x >> 33;
        x = x.wrapping_mul(0xff51afd7ed558ccd);
        x ^= x >> 33;
        x
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

pub fn brick(b: &Brick) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let body = common::brick::<f64>(b[0], b[1], b[2], tol);
    topo::finish(Built::of(body), tol).expect("a brick finishes")
}

pub fn assembled(of: &[Brick]) -> Result<AtRestBody<f64>, String> {
    let tol = Tol::witness();
    let mut all = topo::Assembled::<f64>::new();
    for piece in of {
        all.graft_finished(&brick(piece), None, tol).map_err(|e| format!("graft: {e:?}"))?;
    }
    topo::finish_assembled(all, tol).map(|f| f.body).map_err(|e| format!("finish: {:?}", e.as_slice()))
}

pub fn by_solid(verb: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<topo::SolidRuns<f64>, BooleanError> {
    topo::boolean_by_solid(verb, a, b, SweepStrategy::Realized, Tol::witness())
}

fn holds(b: &Brick, p: [f64; 3]) -> bool {
    (0..3).all(|k| b[k].0 < p[k] && p[k] < b[k].1)
}

/// The grid of every plane of the scene.
pub struct Grid {
    planes: [Vec<f64>; 3],
}

impl Grid {
    fn of(all: &[Brick]) -> Self {
        let planes = [0, 1, 2].map(|k| {
            let mut v: Vec<f64> = all.iter().flat_map(|b| [b[k].0, b[k].1]).collect();
            v.sort_by(f64::total_cmp);
            v.dedup();
            v.insert(0, v[0] - 1.0);
            v.push(v[v.len() - 1] + 1.0);
            v
        });
        Self { planes }
    }
    fn cells(&self) -> Vec<CellAt> {
        let mut out = Vec::new();
        for i in 0..self.planes[0].len() - 1 {
            for j in 0..self.planes[1].len() - 1 {
                for k in 0..self.planes[2].len() - 1 {
                    out.push([i, j, k]);
                }
            }
        }
        out
    }
    fn mid(&self, at: &CellAt) -> [f64; 3] {
        [0, 1, 2].map(|k| 0.5 * (self.planes[k][at[k]] + self.planes[k][at[k] + 1]))
    }
    fn size(&self, at: &CellAt) -> f64 {
        (0..3).map(|k| self.planes[k][at[k] + 1] - self.planes[k][at[k]]).product()
    }
    fn within(&self, b: &Brick, at: &CellAt) -> bool {
        holds(b, self.mid(at))
    }
}

fn neighbours(at: &CellAt) -> Vec<CellAt> {
    let mut out = Vec::new();
    for axis in 0..3 {
        for step in [at[axis].wrapping_sub(1), at[axis] + 1] {
            let mut next = *at;
            next[axis] = step;
            out.push(next);
        }
    }
    out
}

fn connected(mut left: BTreeSet<CellAt>) -> Vec<BTreeSet<CellAt>> {
    let mut out = Vec::new();
    while let Some(at) = left.pop_first() {
        let (mut part, mut open) = (BTreeSet::from([at]), vec![at]);
        while let Some(at) = open.pop() {
            for next in neighbours(&at) {
                if left.remove(&next) {
                    part.insert(next);
                    open.push(next);
                }
            }
        }
        out.push(part);
    }
    out
}

/// One solid that the rule gives.
#[derive(Clone, Debug)]
pub struct Want {
    cells: BTreeSet<CellAt>,
    volume: f64,
    shells: usize,
    lo: [f64; 3],
    hi: [f64; 3],
    /// For each operand: the bricks it may descend from, and for each boundary
    /// face with some, the candidates (one of which it must).
    may: [BTreeSet<usize>; 2],
    must: [Vec<BTreeSet<usize>>; 2],
}

fn want_of(grid: &Grid, every: &BTreeSet<CellAt>, cells: BTreeSet<CellAt>, run: [&[(usize, Brick)]; 2]) -> Want {
    let volume = cells.iter().map(|c| grid.size(c)).sum();
    let shells = connected(every.difference(&cells).copied().collect()).len();
    let mut lo = [f64::MAX; 3];
    let mut hi = [f64::MIN; 3];
    for c in &cells {
        for k in 0..3 {
            lo[k] = lo[k].min(grid.planes[k][c[k]]);
            hi[k] = hi[k].max(grid.planes[k][c[k] + 1]);
        }
    }
    let mut may: [BTreeSet<usize>; 2] = Default::default();
    let mut must: [Vec<BTreeSet<usize>>; 2] = Default::default();
    for c in &cells {
        for n in neighbours(c) {
            if cells.contains(&n) {
                continue;
            }
            for s in 0..2 {
                let cand: BTreeSet<usize> = run[s]
                    .iter()
                    .filter(|(_, b)| grid.within(b, c) != grid.within(b, &n))
                    .map(|(k, _)| *k)
                    .collect();
                if !cand.is_empty() {
                    may[s].extend(cand.iter().copied());
                    must[s].push(cand);
                }
            }
        }
    }
    Want { cells, volume, shells, lo, hi, may, must }
}

/// The rule's answer; `None` for a union that fuses two overlapping bricks of
/// one operand.
pub fn by_the_rule(verb: BooleanOp, a: &[Brick], b: &[Brick]) -> Option<Vec<Want>> {
    let all: Vec<Brick> = a.iter().chain(b).copied().collect();
    let grid = Grid::of(&all);
    let every: BTreeSet<CellAt> = grid.cells().into_iter().collect();
    let ia: Vec<(usize, Brick)> = a.iter().copied().enumerate().collect();
    let ib: Vec<(usize, Brick)> = b.iter().copied().enumerate().collect();
    let keep = |f: &dyn Fn(&CellAt) -> bool| -> BTreeSet<CellAt> { every.iter().filter(|c| f(c)).copied().collect() };
    let mut out = Vec::new();
    match verb {
        BooleanOp::Subtract => {
            for p in &ia {
                let held = keep(&|c| grid.within(&p.1, c) && !b.iter().any(|q| grid.within(q, c)));
                for part in connected(held) {
                    out.push(want_of(&grid, &every, part, [std::slice::from_ref(p), &ib]));
                }
            }
        }
        BooleanOp::Intersect => {
            for p in &ia {
                for q in &ib {
                    let held = keep(&|c| grid.within(&p.1, c) && grid.within(&q.1, c));
                    for part in connected(held) {
                        out.push(want_of(&grid, &every, part, [std::slice::from_ref(p), std::slice::from_ref(q)]));
                    }
                }
            }
        }
        BooleanOp::Union => {
            let n = all.len();
            let mut group: Vec<usize> = (0..n).collect();
            for i in 0..a.len() {
                for j in a.len()..n {
                    let held = keep(&|c| grid.within(&all[i], c) || grid.within(&all[j], c));
                    if connected(held).len() == 1 {
                        let (x, y) = (group[i], group[j]);
                        group.iter_mut().filter(|g| **g == y).for_each(|g| *g = x);
                    }
                }
            }
            let shared = |i: usize, j: usize| (0..3).all(|k| all[i][k].0.max(all[j][k].0) < all[i][k].1.min(all[j][k].1));
            for i in 0..n {
                for j in 0..i {
                    if (i < a.len()) == (j < a.len()) && group[i] == group[j] && shared(i, j) {
                        return None;
                    }
                }
            }
            for root in 0..n {
                let of: Vec<usize> = (0..n).filter(|&k| group[k] == root).collect();
                if of.is_empty() {
                    continue;
                }
                let ga: Vec<(usize, Brick)> = of.iter().filter(|&&k| k < a.len()).map(|&k| (k, all[k])).collect();
                let gb: Vec<(usize, Brick)> = of.iter().filter(|&&k| k >= a.len()).map(|&k| (k - a.len(), all[k])).collect();
                let held = keep(&|c| of.iter().any(|&k| grid.within(&all[k], c)));
                for part in connected(held) {
                    out.push(want_of(&grid, &every, part, [&ga, &gb]));
                }
            }
        }
    }
    Some(out)
}

fn solid_volume(body: &topo::Body<f64>, solid: SolidKey) -> (f64, [f64; 3], [f64; 3]) {
    let at = |he| {
        let start = body.get_half_edge(he).expect("a half-edge").start;
        let p = topo::readback::vertex_point(body, start).expect("a vertex");
        [p.x, p.y, p.z]
    };
    let mut six = 0.0;
    let mut lo = [f64::MAX; 3];
    let mut hi = [f64::MIN; 3];
    for face in body.faces_of_solid(solid).expect("a solid") {
        for (_, l, _) in body.face(face).expect("a face").loops() {
            let topo::LoopBoundary::Cycle { first } = l.boundary else { continue };
            let ring: Vec<_> = body.loop_cycle(first).expect("a loop").into_iter().map(at).collect();
            for p in &ring {
                for k in 0..3 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
            for w in ring[1..].windows(2) {
                let ([ax, ay, az], [bx, by, bz], [cx, cy, cz]) = (ring[0], w[0], w[1]);
                six += ax * (by * cz - bz * cy) - ay * (bx * cz - bz * cx) + az * (bx * cy - by * cx);
            }
        }
    }
    (six / 6.0, lo, hi)
}

/// The solid of each cell of `body` (a vertex or an edge by a face round it).
fn solid_of_cells(body: &topo::Body<f64>) -> BTreeMap<topo::Cell, BTreeSet<SolidKey>> {
    let mut out: BTreeMap<topo::Cell, BTreeSet<SolidKey>> = BTreeMap::new();
    for (f, _) in body.faces() {
        if let Some(s) = body.solid_of_face(f) {
            out.entry(topo::Cell::Face(f)).or_default().insert(s);
        }
    }
    for (e, edge) in body.edges() {
        for h in [edge.he_plus, edge.he_minus] {
            let Some(f) = body.face_of_half_edge(h) else { continue };
            let Some(s) = body.solid_of_face(f) else { continue };
            out.entry(topo::Cell::Edge(e)).or_default().insert(s);
            if let Some(half) = body.get_half_edge(h) {
                out.entry(topo::Cell::Vertex(half.start)).or_default().insert(s);
            }
        }
    }
    out
}

fn close(x: f64, y: f64) -> bool {
    (x - y).abs() < 1e-7
}

/// Checks `runs` against the rule. Returns the faults found.
pub fn check(verb: BooleanOp, a: &[Brick], b: &[Brick], bodies: [&AtRestBody<f64>; 2], runs: &topo::SolidRuns<f64>, want: &[Want]) -> Vec<String> {
    let mut faults = Vec::new();
    let keys: [Vec<SolidKey>; 2] = bodies.map(|body| body.solids().map(|(s, _)| s).collect());
    let empty = topo::Body::<f64>::new();
    let all: &topo::Body<f64> = match &runs.assembled {
        Some(all) => all,
        None => &empty,
    };
    let got: Vec<(SolidKey, f64, [f64; 3], [f64; 3], usize)> = all
        .solids()
        .map(|(k, s)| {
            let (v, lo, hi) = solid_volume(all, k);
            (k, v, lo, hi, s.shells.len())
        })
        .collect();
    if got.len() != want.len() {
        faults.push(format!("SOLIDS: {} solids, the rule gives {}", got.len(), want.len()));
    }
    // Match each solid to a wanted one.
    let mut free: Vec<bool> = vec![true; want.len()];
    let mut matched: BTreeMap<SolidKey, usize> = BTreeMap::new();
    for (k, v, lo, hi, shells) in &got {
        let from: [BTreeSet<usize>; 2] = [0, 1].map(|s| {
            runs.from[s]
                .get(k)
                .map(|set| set.solids.iter().filter_map(|x| keys[s].iter().position(|y| y == x)).collect())
                .unwrap_or_default()
        });
        let geometric = |w: &Want| close(w.volume, *v) && (0..3).all(|i| close(w.lo[i], lo[i]) && close(w.hi[i], hi[i])) && w.shells == *shells;
        let descends = |w: &Want| (0..2).all(|s| from[s].is_subset(&w.may[s]) && w.must[s].iter().all(|c| !c.is_disjoint(&from[s])));
        let at = (0..want.len()).find(|&i| free[i] && geometric(&want[i]) && descends(&want[i]));
        match at {
            Some(i) => {
                free[i] = false;
                matched.insert(*k, i);
            }
            None => {
                let geo = (0..want.len()).find(|&i| free[i] && geometric(&want[i]));
                match geo {
                    Some(i) => {
                        free[i] = false;
                        matched.insert(*k, i);
                        faults.push(format!("FROM: solid {k:?} vol {v} says from {from:?}; the rule may {:?} must {:?}", want[i].may, want[i].must));
                    }
                    None => faults.push(format!("BODY: solid {k:?} vol {v} box {lo:?}..{hi:?} shells {shells} is none of the rule's: {:?}", want.iter().map(|w| (w.volume, w.lo, w.hi, w.shells)).collect::<Vec<_>>())),
                }
            }
        }
        if runs.from[0].get(k).is_none() || runs.from[1].get(k).is_none() {
            faults.push(format!("FROM: solid {k:?} has no entry"));
        }
        match runs.run_of(*k) {
            None => faults.push(format!("RUN: solid {k:?} is of no run")),
            Some(run) => {
                for s in 0..2 {
                    if let Some(set) = runs.from[s].get(k) {
                        if !set.undecided.is_empty() { faults.push(format!("UNDECIDED: {k:?}")); }
                        if !set.solids.iter().all(|x| run.solids[s].contains(x)) {
                            faults.push(format!("FROM: solid {k:?} descends from a solid its run did not read"));
                        }
                    }
                }
            }
        }
    }
    // Records.
    let Some(finished) = &runs.assembled else { return faults };
    let records = topo::FinishedBody::records(finished);
    let of = solid_of_cells(all);
    let mut between: BTreeMap<[SolidKey; 2], usize> = BTreeMap::new();
    let mut seen: BTreeMap<[topo::Cell; 2], usize> = BTreeMap::new();
    let decided: usize = runs.runs.iter().map(|r| r.rows().len()).sum::<usize>() + runs.rows.len();
    let held = bodies.map(|body| topo::FinishedBody::records(body).rows().len());
    for row in records.rows() {
        let mut cells = row.record.cells();
        cells.sort();
        *seen.entry(cells).or_default() += 1;
        let [x, y] = cells.map(|c| of.get(&c).cloned().unwrap_or_default());
        if x.is_empty() || y.is_empty() {
            faults.push(format!("RECORD: {cells:?} names a cell of no solid"));
        }
        for sx in &x {
            for sy in &y {
                if sx != sy {
                    let mut pair = [*sx, *sy];
                    pair.sort();
                    *between.entry(pair).or_default() += 1;
                }
            }
        }
        for backing in row.cites.iter() {
            match backing {
                topo::Backing::Decided(k) => {
                    if (k as usize) >= decided {
                        faults.push(format!("CITE: row {k} of {decided}"));
                    }
                }
                topo::Backing::Carried { input, record } => {
                    if (record as usize) >= held[input as usize] {
                        faults.push(format!("CITE: operand {input}'s record {record}"));
                    }
                }
            }
        }
    }
    for (cells, n) in &seen {
        if *n > 1 {
            faults.push(format!("TWICE: {cells:?} is on record {n} times"));
        }
    }
    let _ = (a, b, verb);
    let solids: Vec<SolidKey> = got.iter().map(|g| g.0).collect();
    for (i, x) in solids.iter().enumerate() {
        for y in &solids[..i] {
            let (Some(&wx), Some(&wy)) = (matched.get(x), matched.get(y)) else { continue };
            let (cx, cy) = (&want[wx].cells, &want[wy].cells);
            let overlap = !cx.is_disjoint(cy);
            let touch = cx.iter().any(|c| cy.iter().any(|d| (0..3).all(|k| c[k].abs_diff(d[k]) <= 1)));
            let mut pair = [*x, *y];
            pair.sort();
            let n = between.get(&pair).copied().unwrap_or(0);
            if !touch && n > 0 {
                faults.push(format!("GHOST: {n} records between {pair:?}, which stand clear"));
            }
            if touch && !overlap && n == 0 && runs.unread.is_empty() {
                faults.push(format!("SILENT: no record between {pair:?} (vol {} and {}), which touch", want[wx].volume, want[wy].volume));
            }
        }
    }
    faults
}

/// One scene through the door, each verb; tallies outcomes.
pub fn scene(a: &[Brick], b: &[Brick], tally: &mut BTreeMap<String, usize>, verbs: &[BooleanOp]) -> Vec<String> {
    let mut out = Vec::new();
    let (body_a, body_b) = match (assembled(a), assembled(b)) {
        (Ok(x), Ok(y)) => (x, y),
        (x, y) => {
            let why = x.err().or(y.err()).unwrap();
            *tally.entry(format!("operand refused: {}", &why[..why.len().min(60)])).or_default() += 1;
            return out;
        }
    };
    for &verb in verbs {
        let want = by_the_rule(verb, a, b);
        let got = catch_unwind(AssertUnwindSafe(|| by_solid(verb, &body_a, &body_b)));
        let what = format!("{verb:?} of A={a:?} B={b:?}");
        match (got, want) {
            (Err(_), _) => {
                *tally.entry(format!("{verb:?} PANIC")).or_default() += 1;
                out.push(format!("PANIC: {what}"));
            }
            (Ok(Ok(runs)), Some(want)) => {
                let faults = check(verb, a, b, [&body_a, &body_b], &runs, &want);
                *tally.entry(format!("{verb:?} built {}", if faults.is_empty() { "right" } else { "WRONG" })).or_default() += 1;
                *tally.entry(format!("{verb:?} runs={}", runs.runs.len().min(9))).or_default() += 1;
                if !runs.unread.is_empty() {
                    *tally.entry(format!("{verb:?} unread")).or_default() += 1;
                }
                for f in faults {
                    out.push(format!("{f} :: {what}"));
                }
            }
            (Ok(Ok(_)), None) => {
                *tally.entry(format!("{verb:?} BUILT where the rule refuses")).or_default() += 1;
                out.push(format!("FUSED: {what}"));
            }
            (Ok(Err(e)), want) => {
                let kind = format!("{:?}", e.kind());
                let expected = want.is_none() && matches!(e, BooleanError::SolidsOverlap { unread: None, .. });
                *tally.entry(format!("{verb:?} refused {kind}{}", if expected { " (the rule's)" } else { "" })).or_default() += 1;
                if !expected {
                    let text = format!("{e:?}");
                    out.push(format!("REFUSED {kind}: {} :: {what}", &text[..text.len().min(300)]));
                }
            }
        }
    }
    out
}

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// A brick with corners from `pool`.
fn drawn(rng: &mut Lcg, pool: &[f64]) -> Brick {
    [(); 3].map(|()| {
        let i = rng.below(pool.len() - 1);
        let j = i + 1 + rng.below((pool.len() - 1 - i).min(3));
        (pool[i], pool[j])
    })
}

const VERBS: [BooleanOp; 3] = [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union];

/// Operand A on whole numbers, B on numbers between them: pieces of one
/// operand overlap, rest on each other and share edges; the two operands meet
/// in general position.
#[test]
fn flush_within_general_between() {
    let seed = env("R_SEED", 1);
    let count = env("R_COUNT", 30);
    let (max_a, max_b) = (env("R_A", 3) as usize, env("R_B", 2) as usize);
    let pool_a: Vec<f64> = (0..5).map(|k| k as f64).collect();
    let pool_b: Vec<f64> = (0..5).map(|k| k as f64 + 0.37 + 0.011 * k as f64).collect();
    let mut tally = BTreeMap::new();
    let mut faults = Vec::new();
    for n in 0..count {
        let mut rng = Lcg(seed.wrapping_mul(1_000_003).wrapping_add(n));
        let m = 1 + rng.below(max_a);
        let k = 1 + rng.below(max_b);
        let swap = rng.below(2) == 1;
        let a: Vec<Brick> = (0..m).map(|_| drawn(&mut rng, &pool_a)).collect();
        let b: Vec<Brick> = (0..k).map(|_| drawn(&mut rng, &pool_b)).collect();
        let (a, b) = if swap { (b, a) } else { (a, b) };
        for f in scene(&a, &b, &mut tally, &VERBS) {
            println!("[{seed}/{n}] {f}");
            faults.push(f);
        }
    }
    println!("TALLY {tally:#?}");
    println!("FAULTS {}", faults.len());
}

/// Every plane of the scene its own: nothing flush anywhere.
#[test]
fn general_everywhere() {
    let seed = env("R_SEED", 1);
    let count = env("R_COUNT", 30);
    let (max_a, max_b) = (env("R_A", 3) as usize, env("R_B", 3) as usize);
    let mut tally = BTreeMap::new();
    let mut faults = Vec::new();
    for n in 0..count {
        let mut rng = Lcg(seed.wrapping_mul(7_000_003).wrapping_add(n));
        let m = 1 + rng.below(max_a);
        let k = 1 + rng.below(max_b);
        // 3 axes, each brick two planes: distinct numbers per axis.
        let mut draw = |rng: &mut Lcg, at: usize| -> Brick {
            [0, 1, 2].map(|axis| {
                let i = rng.below(6);
                let j = i + 1 + rng.below(3);
                let off = |k: usize| k as f64 + 0.013 * (at * 2 + axis) as f64 + 0.0007 * (at * at) as f64;
                (off(i), off(j) + 0.0051)
            })
        };
        let a: Vec<Brick> = (0..m).map(|i| draw(&mut rng, i)).collect();
        let b: Vec<Brick> = (0..k).map(|i| draw(&mut rng, m + i)).collect();
        for f in scene(&a, &b, &mut tally, &VERBS) {
            println!("[{seed}/{n}] {f}");
            faults.push(f);
        }
    }
    println!("TALLY {tally:#?}");
    println!("FAULTS {}", faults.len());
}

/// The records of `runs`' assembly between two different solids, as cell pairs.
fn records_between(runs: &topo::SolidRuns<f64>) -> Vec<[topo::Cell; 2]> {
    let Some(finished) = &runs.assembled else { return Vec::new() };
    let all: &topo::Body<f64> = finished;
    let of = solid_of_cells(all);
    topo::FinishedBody::records(finished)
        .rows()
        .iter()
        .map(|row| row.record.cells())
        .filter(|cells| {
            let [x, y] = cells.map(|c| of.get(&c).cloned().unwrap_or_default());
            x.is_disjoint(&y)
        })
        .collect()
}

fn report(what: &str, verb: BooleanOp, a: &[Brick], b: &[Brick]) -> Option<usize> {
    let (body_a, body_b) = (assembled(a).expect("A"), assembled(b).expect("B"));
    match by_solid(verb, &body_a, &body_b) {
        Ok(runs) => {
            let between = records_between(&runs);
            let solids = runs.assembled.as_ref().map_or(0, |all| all.solids().count());
            println!(
                "{what}: {verb:?} built {} runs, {solids} solids, {} records between solids {:?}, rows {}, unread {}",
                runs.runs.len(),
                between.len(),
                between,
                runs.rows.len(),
                runs.unread.len()
            );
            if let Some(want) = by_the_rule(verb, a, b) {
                for f in check(verb, a, b, [&body_a, &body_b], &runs, &want) {
                    println!("{what}: FAULT {f}");
                }
            }
            Some(between.len())
        }
        Err(e) => {
            let text = format!("{e:?}");
            println!("{what}: {verb:?} refused {}", &text[..text.len().min(400)]);
            None
        }
    }
}

/// A union's tool that touches a piece along an edge, with and without an
/// unrelated overlapping piece beside: the touch is the union's to record.
#[test]
fn a_touch_between_operands_beside_an_overlap() {
    let p: Brick = [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)];
    // Overlaps p, clear of t.
    let q: Brick = [(-0.5, 0.5), (0.2, 0.8), (-0.5, 0.5)];
    // Far from everything.
    let far: Brick = [(10.0, 11.0), (10.0, 11.0), (10.0, 11.0)];
    let far2: Brick = [(10.5, 11.5), (10.2, 10.8), (10.3, 10.7)];
    // Shares the edge x = 1, z = 1 with p.
    let t_edge: Brick = [(1.0, 2.0), (0.1, 0.9), (1.0, 2.0)];
    // Shares the corner (1, 1, 1) with p.
    let t_corner: Brick = [(1.0, 2.0), (1.0, 2.0), (1.0, 2.0)];
    for (what, t) in [("edge", t_edge), ("corner", t_corner)] {
        let alone = report(&format!("{what}: p alone"), BooleanOp::Union, &[p], &[t]);
        let beside = report(&format!("{what}: p beside q that overlaps it"), BooleanOp::Union, &[p, q], &[t]);
        let unrelated = report(&format!("{what}: p beside two far overlapping"), BooleanOp::Union, &[p, far, far2], &[t]);
        let flipped = report(&format!("{what}: flipped, beside q"), BooleanOp::Union, &[t], &[p, q]);
        println!("{what}: SUMMARY alone {alone:?} beside {beside:?} unrelated {unrelated:?} flipped {flipped:?}");
    }
}

/// A meet of two overlapping pairs, where a face of a piece of A rests on a
/// face of a piece of B inside the other two: `p ∩ s` and `q ∩ t` touch there.
#[test]
fn a_meet_of_two_pairs_whose_pieces_rest_across() {
    let p: Brick = [(0.0, 2.0), (0.0, 2.0), (0.0, 2.0)];
    let q: Brick = [(1.2, 3.2), (0.6, 1.6), (0.6, 1.6)];
    let s: Brick = [(1.0, 3.0), (0.5, 1.5), (0.5, 1.5)];
    let t: Brick = [(2.0, 4.0), (0.1, 2.1), (0.1, 2.1)];
    report("two pairs", BooleanOp::Intersect, &[p, q], &[s, t]);
    report("two pairs, flipped", BooleanOp::Intersect, &[s, t], &[p, q]);
    // The same touch where one run reads it: p ∩ s against q ∩ t as bodies.
    report("one pair each (p, s)", BooleanOp::Intersect, &[p], &[s]);
}

macro_rules! outcome_at {
    ($name:ident, $t:ty) => {
        /// What the door answers at one scalar, in no key.
        fn $name(verb: BooleanOp, a: &[Brick], b: &[Brick]) -> String {
            let tol = Tol::witness();
            let side = |of: &[Brick]| {
                let mut all = topo::Assembled::<$t>::new();
                for piece in of {
                    let body = common::brick::<$t>(piece[0], piece[1], piece[2], tol);
                    let body = topo::finish(Built::of(body), tol).expect("a brick finishes");
                    all.graft_finished(&body, None, tol).map_err(|e| format!("graft {e:?}"))?;
                }
                topo::finish_assembled(all, tol).map(|f| f.body).map_err(|e| format!("operand refused {}", e.as_slice().len()))
            };
            let (x, y) = match (side(a), side(b)) {
                (Ok(x), Ok(y)) => (x, y),
                (x, y) => return x.err().or(y.err()).unwrap(),
            };
            let got = catch_unwind(AssertUnwindSafe(|| topo::boolean_by_solid(verb, &x, &y, SweepStrategy::Realized, tol)));
            match got {
                Err(_) => "PANIC".to_string(),
                Ok(Err(e)) => format!("refused {:?}", e.kind()),
                Ok(Ok(runs)) => {
                    let mut shells: Vec<usize> = runs.assembled.iter().flat_map(|all| all.solids().map(|(_, s)| s.shells.len())).collect();
                    shells.sort();
                    let records = runs.assembled.as_ref().map_or(0, |all| topo::FinishedBody::records(all).rows().len());
                    format!("built runs {} shells {:?} records {} rows {} unread {}", runs.runs.len(), shells, records, runs.rows.len(), runs.unread.len())
                }
            }
        }
    };
}
outcome_at!(outcome_f64, f64);
outcome_at!(outcome_interval, geom_core::Interval);

/// The flush-within scenes at f64 and at Interval: the same answer, or said.
#[test]
fn f64_and_interval_agree() {
    let seed = env("R_SEED", 1);
    let count = env("R_COUNT", 15);
    let pool_a: Vec<f64> = (0..5).map(|k| k as f64).collect();
    let pool_b: Vec<f64> = (0..5).map(|k| k as f64 + 0.37 + 0.011 * k as f64).collect();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for n in 0..count {
        let mut rng = Lcg(seed.wrapping_mul(1_000_003).wrapping_add(n));
        let m = 1 + rng.below(3);
        let k = 1 + rng.below(2);
        let swap = rng.below(2) == 1;
        let a: Vec<Brick> = (0..m).map(|_| drawn(&mut rng, &pool_a)).collect();
        let b: Vec<Brick> = (0..k).map(|_| drawn(&mut rng, &pool_b)).collect();
        let (a, b) = if swap { (b, a) } else { (a, b) };
        for verb in VERBS {
            let (x, y) = (outcome_f64(verb, &a, &b), outcome_interval(verb, &a, &b));
            let same = x == y;
            *tally.entry(format!("{verb:?} {}", if same { "alike" } else { "DIFFER" })).or_default() += 1;
            if !same {
                println!("[{seed}/{n}] DIFFER {verb:?}: f64 {x} | interval {y} :: A={a:?} B={b:?}");
            }
        }
    }
    println!("TALLY {tally:#?}");
}

/// The cost of the door against the pair Boolean, and over many pieces.
#[test]
fn what_the_door_costs() {
    use std::time::Instant;
    let n = env("R_N", 50) as usize;
    // A row of bricks apart, along x, and a rail through all of them.
    let row = |overlapping: usize| -> Vec<Brick> {
        (0..n)
            .map(|k| {
                let x = 3.0 * k as f64;
                // The first `overlapping` pairs of neighbours overlap.
                let wide = if k % 2 == 0 && k / 2 < overlapping { 3.5 } else { 1.0 };
                [(x, x + wide + 0.001 * k as f64), (0.0, 1.0 + 0.001 * k as f64), (0.0, 1.0)]
            })
            .collect()
    };
    let rail: [Brick; 1] = [[(-1.0, 3.0 * n as f64 + 1.0), (0.31, 0.62), (0.29, 0.71)]];
    let studs: Vec<Brick> = (0..n).map(|k| [(3.0 * k as f64 + 0.3, 3.0 * k as f64 + 0.6), (0.31, 0.62), (-1.0 - 0.01 * k as f64, 2.0)]).collect();
    for overlapping in [0, 1, n / 2] {
        let a = row(overlapping);
        let t0 = Instant::now();
        let body_a = assembled(&a).expect("the row");
        let t_assemble = t0.elapsed();
        for (tool_name, tool) in [("rail", rail.to_vec()), ("studs", studs.clone())] {
            let body_t = assembled(&tool).expect("the tool");
            for verb in VERBS {
                let t0 = Instant::now();
                let pair = topo::boolean_op_with(verb, &body_a, &body_t, SweepStrategy::Realized, Tol::witness());
                let t_pair = t0.elapsed();
                let t0 = Instant::now();
                let by = by_solid(verb, &body_a, &body_t);
                let t_by = t0.elapsed();
                println!(
                    "COST n={n} overlapping={overlapping} tool={tool_name} {verb:?}: assemble {:.2?}; pair {:.2?} ({}); by solid {:.2?} ({})",
                    t_assemble,
                    t_pair,
                    pair.as_ref().map(|_| "built".to_string()).unwrap_or_else(|e| format!("{:?}", e.kind())),
                    t_by,
                    by.as_ref().map(|r| format!("built {} runs", r.runs.len())).unwrap_or_else(|e| format!("{:?}", e.kind())),
                );
            }
        }
    }
}

/// Shapes the brief names: equal pieces in one place, a chain of overlaps, a
/// piece inside another, on both sides.
#[test]
fn named_shapes() {
    let p: Brick = [(0.0, 2.0), (0.0, 2.0), (0.0, 2.0)];
    let chain: [Brick; 4] = [
        [(0.0, 2.0), (0.0, 1.0), (0.0, 1.0)],
        [(1.5, 3.5), (0.1, 0.9), (0.1, 0.9)],
        [(3.0, 5.0), (0.0, 1.0), (0.0, 1.0)],
        [(4.5, 6.5), (0.1, 0.9), (0.1, 0.9)],
    ];
    let inner: Brick = [(0.5, 1.5), (0.5, 1.5), (0.5, 1.5)];
    let post: Brick = [(0.7, 1.1), (0.6, 0.8), (-1.0, 3.0)];
    let rail: Brick = [(-1.0, 7.0), (0.3, 0.6), (0.3, 0.6)];
    let small: Brick = [(0.8, 1.2), (0.9, 1.3), (0.7, 1.4)];
    let mut tally = BTreeMap::new();
    let scenes: Vec<(&str, Vec<Brick>, Vec<Brick>)> = vec![
        ("two equal in one place, a post", vec![p, p], vec![post]),
        ("three equal in one place, a post", vec![p, p, p], vec![post]),
        ("a post, two equal in one place", vec![post], vec![p, p]),
        ("a chain of four, a rail", chain.to_vec(), vec![rail]),
        ("a rail, a chain of four", vec![rail], chain.to_vec()),
        ("a piece inside another, a post", vec![p, inner], vec![post]),
        ("a piece inside another, one inside both", vec![p, inner], vec![[(0.8, 1.2), (0.8, 1.2), (0.8, 1.2)]]),
        ("a piece inside another, a small one across the inner's face", vec![p, inner], vec![small]),
        ("both nested", vec![p, inner], vec![[(0.2, 1.8), (0.2, 1.8), (0.2, 3.0)], [(0.6, 1.4), (0.6, 1.4), (0.6, 2.5)]]),
        ("chains on both sides", chain.to_vec(), vec![[(0.5, 6.0), (0.3, 0.6), (0.3, 0.6)], [(1.0, 5.5), (0.2, 0.7), (0.4, 0.5)]]),
    ];
    for (what, a, b) in scenes {
        for f in scene(&a, &b, &mut tally, &VERBS) {
            println!("[{what}] {f}");
        }
    }
    println!("TALLY {tally:#?}");
}

/// Both operands on whole numbers: everything may be flush.
#[test]
fn lattice_everywhere() {
    let seed = env("R_SEED", 1);
    let count = env("R_COUNT", 30);
    let (max_a, max_b) = (env("R_A", 3) as usize, env("R_B", 2) as usize);
    let pool: Vec<f64> = (0..5).map(|k| k as f64).collect();
    let mut tally = BTreeMap::new();
    let mut faults = 0;
    for n in 0..count {
        let mut rng = Lcg(seed.wrapping_mul(9_000_011).wrapping_add(n));
        let m = 1 + rng.below(max_a);
        let k = 1 + rng.below(max_b);
        let a: Vec<Brick> = (0..m).map(|_| drawn(&mut rng, &pool)).collect();
        let b: Vec<Brick> = (0..k).map(|_| drawn(&mut rng, &pool)).collect();
        for f in scene(&a, &b, &mut tally, &VERBS) {
            println!("[{seed}/{n}] {f}");
            faults += 1;
        }
    }
    println!("TALLY {tally:#?}");
    println!("FAULTS {faults}");
}

/// A union's operands that touch along edges and at corners and nowhere
/// overlap across, with pieces of A that overlap: the touches are the union's
/// to record.
#[test]
fn a_union_whose_operands_only_touch() {
    let seed = env("R_SEED", 1);
    let count = env("R_COUNT", 30);
    let mut tally = BTreeMap::new();
    let mut faults = 0;
    for n in 0..count {
        let mut rng = Lcg(seed.wrapping_mul(5_000_011).wrapping_add(n));
        // A: a unit cube at the origin and pieces that overlap it, drawn
        // inside x < 1; B: cubes on the lattice with x >= 1, off A's faces.
        let p: Brick = [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)];
        let mut a = vec![p];
        for _ in 0..rng.below(3) {
            let f = |rng: &mut Lcg| 0.1 + 0.1 * rng.below(4) as f64;
            let (x, y, z) = (f(&mut rng), f(&mut rng), f(&mut rng));
            a.push([(x - 0.7, x + 0.013), (y, y + 0.31), (z - 0.5, z + 0.017)]);
        }
        let mut b = Vec::new();
        for _ in 0..1 + rng.below(2) {
            let at = |rng: &mut Lcg| [-1.0, 1.0][rng.below(2)];
            let (y, z) = (at(&mut rng), at(&mut rng));
            let edge_only = rng.below(2) == 0;
            let y = if edge_only { 0.1 } else { y };
            b.push([(1.0, 2.0), (y, y + if edge_only { 0.8 } else { 1.0 }), (z, z + 1.0)]);
        }
        let (a, b) = if rng.below(2) == 0 { (a, b) } else { (b, a) };
        for f in scene(&a, &b, &mut tally, &[BooleanOp::Union]) {
            println!("[{seed}/{n}] {f}");
            faults += 1;
        }
    }
    println!("TALLY {tally:#?}");
    println!("FAULTS {faults}");
}

/// The same loss where one of the two is no standing piece but a group's
/// union, and the touch is on cells that the run carried.
#[test]
fn a_touch_between_a_joined_group_and_a_standing_piece() {
    let p: Brick = [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)];
    let q: Brick = [(-0.5, 0.5), (0.2, 0.8), (-0.5, 0.5)];
    // Overlaps p at its far low corner region, clear of q: joins p.
    let s: Brick = [(0.6, 0.9), (-0.5, 0.15), (0.55, 0.9)];
    // Touches p along the edge x = 1, z = 1.
    let t: Brick = [(1.0, 2.0), (0.3, 0.9), (1.0, 2.0)];
    let one = report("p alone, s joins it, t touches it", BooleanOp::Union, &[p], &[s, t]);
    let beside = report("p beside q, s joins p, t touches p", BooleanOp::Union, &[p, q], &[s, t]);
    println!("SUMMARY joined: alone {one:?} beside {beside:?}");
    // The tool's own pieces: t1 overlaps t2 (B's own), p touches t1 along an edge.
    let t2: Brick = [(1.5, 2.5), (0.4, 0.8), (1.5, 2.5)];
    let one = report("p, and t alone", BooleanOp::Union, &[p], &[t]);
    let beside = report("p, and t with t2 that overlaps t", BooleanOp::Union, &[p], &[t, t2]);
    println!("SUMMARY tool's overlap: alone {one:?} beside {beside:?}");
}

/// A seat between two pieces that a cut divides: carried in one run, refused
/// between two runs (lattice seed 1, draw 40).
#[test]
fn a_seat_between_two_runs_is_refused_where_one_run_carries_it() {
    let b1: Brick = [(3.0, 4.0), (2.0, 4.0), (2.0, 3.0)];
    let b2: Brick = [(1.0, 3.0), (2.0, 3.0), (1.0, 3.0)];
    let b3: Brick = [(2.0, 4.0), (2.0, 4.0), (1.0, 3.0)];
    let tool: [Brick; 2] = [[(1.0, 3.0), (1.0, 4.0), (2.0, 3.0)], [(3.0, 4.0), (3.0, 4.0), (2.0, 3.0)]];
    for verb in [BooleanOp::Subtract, BooleanOp::Intersect] {
        report("the two that rest, one run", verb, &[b1, b2], &tool);
        report("with the third that overlaps both", verb, &[b1, b2, b3], &tool);
        // The same in general position between the operands.
        let off: [Brick; 2] = [[(1.1, 3.2), (1.3, 4.4), (2.15, 3.3)], [(3.25, 4.5), (3.05, 4.6), (2.07, 3.7)]];
        report("general tool: the two that rest", verb, &[b1, b2], &off);
        report("general tool: with the third", verb, &[b1, b2, b3], &off);
        // A third that overlaps only one of them, off every plane.
        let b4: Brick = [(3.3, 4.7), (2.2, 3.6), (2.4, 5.0)];
        report("general tool: with a third in general position", verb, &[b1, b2, b4], &off);
    }
}

fn where_is(body: &topo::Body<f64>, cell: topo::Cell) -> String {
    let at = |v| {
        let p = topo::readback::vertex_point(body, v).expect("a vertex");
        format!("({:.3},{:.3},{:.3})", p.x, p.y, p.z)
    };
    let ends = |e: topo::EdgeKey| {
        let edge = body.get_edge(e).expect("an edge");
        let a = body.get_half_edge(edge.he_plus).expect("he").start;
        let b = body.get_half_edge(edge.he_minus).expect("he").start;
        format!("{}-{}", at(a), at(b))
    };
    match cell {
        topo::Cell::Vertex(v) => format!("V{}", at(v)),
        topo::Cell::Edge(e) => format!("E[{}]", ends(e)),
        topo::Cell::Face(f) => {
            let mut lo = [f64::MAX; 3];
            let mut hi = [f64::MIN; 3];
            for (_, l, _) in body.face(f).expect("a face").loops() {
                let topo::LoopBoundary::Cycle { first } = l.boundary else { continue };
                for he in body.loop_cycle(first).expect("a loop") {
                    let p = topo::readback::vertex_point(body, body.get_half_edge(he).expect("he").start).expect("v");
                    for (k, x) in [p.x, p.y, p.z].into_iter().enumerate() {
                        lo[k] = lo[k].min(x);
                        hi[k] = hi[k].max(x);
                    }
                }
            }
            format!("F[{lo:.3?}..{hi:.3?}]")
        }
    }
}

pub fn dump_records(what: &str, body: &AtRestBody<f64>) {
    let of = solid_of_cells(body);
    for row in topo::FinishedBody::records(body).rows() {
        let cells = row.record.cells();
        let [x, y] = cells.map(|c| of.get(&c).cloned().unwrap_or_default());
        let cites: Vec<_> = row.cites.iter().collect();
        println!("{what}: {} | {} solids {:?}/{:?} cites {:?}", where_is(body, cells[0]), where_is(body, cells[1]), x, y, cites);
    }
}

/// What one run and three say of the same two resting pieces after the same cut.
#[test]
fn the_records_of_two_resting_pieces_in_one_run_and_in_three() {
    let b1: Brick = [(3.0, 4.0), (2.0, 4.0), (2.0, 3.0)];
    let b2: Brick = [(1.0, 3.0), (2.0, 3.0), (1.0, 3.0)];
    let b4: Brick = [(3.3, 4.7), (2.2, 3.6), (2.4, 5.0)];
    let off: [Brick; 2] = [[(1.1, 3.2), (1.3, 4.4), (2.15, 3.3)], [(3.25, 4.5), (3.05, 4.6), (2.07, 3.7)]];
    let tool = assembled(&off).unwrap();
    for (what, a) in [("two", vec![b1, b2]), ("three", vec![b1, b2, b4])] {
        let body = assembled(&a).unwrap();
        dump_records(&format!("{what} OPERAND"), &body);
        for verb in [BooleanOp::Subtract, BooleanOp::Intersect] {
            let runs = by_solid(verb, &body, &tool).unwrap();
            println!("{what} {verb:?}: runs {} rows {} unread {}", runs.runs.len(), runs.rows.len(), runs.unread.len());
            dump_records(&format!("{what} {verb:?} RESULT"), runs.assembled.as_ref().unwrap());
        }
    }
}

/// RED at 5a97b30c60: a union's tool touches a piece along an edge. Alone,
/// the union records the touch; beside any pair of pieces that overlap, even
/// far off, the same union leaves the two touching with no record, no row and
/// nothing unread.
#[test]
fn red_a_unions_touch_is_lost_beside_an_overlap() {
    let p: Brick = [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)];
    let t: Brick = [(1.0, 2.0), (0.1, 0.9), (1.0, 2.0)];
    let far: Brick = [(10.0, 11.0), (10.0, 11.0), (10.0, 11.0)];
    let far2: Brick = [(10.5, 11.5), (10.2, 10.8), (10.3, 10.7)];
    let alone = report("alone", BooleanOp::Union, &[p], &[t]).expect("it builds");
    let beside = report("beside", BooleanOp::Union, &[p, far, far2], &[t]).expect("it builds");
    assert!(alone > 0, "the premise: one run records the touch");
    assert_eq!(alone, beside, "the touch between p and t is on record in both");
}

/// RED at 5a97b30c60: two resting pieces cut by one tool. One run decides the
/// vertex-on-vertex and vertex-on-edge touches at the cut's wall; three runs
/// (a third piece overlapping one of them, clear of the seat) leave them out.
#[test]
fn red_two_runs_say_less_of_a_divided_seat_than_one() {
    let b1: Brick = [(3.0, 4.0), (2.0, 4.0), (2.0, 3.0)];
    let b2: Brick = [(1.0, 3.0), (2.0, 3.0), (1.0, 3.0)];
    let b4: Brick = [(3.3, 4.7), (2.2, 3.6), (2.4, 5.0)];
    let off: [Brick; 2] = [[(1.1, 3.2), (1.3, 4.4), (2.15, 3.3)], [(3.25, 4.5), (3.05, 4.6), (2.07, 3.7)]];
    let one = report("one run", BooleanOp::Subtract, &[b1, b2], &off).expect("it builds");
    let three = report("three runs", BooleanOp::Subtract, &[b1, b2, b4], &off).expect("it builds");
    assert_eq!(one, three, "the records between the two resting pieces");
}
