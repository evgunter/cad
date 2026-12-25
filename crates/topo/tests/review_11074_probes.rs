//! Reviewer probes for PR 11074: Booleans whose operands hold several
//! solids, drawn over bricks and held to the per-piece rule by a grid
//! oracle that also counts shells. Each case prints one line, so a run at
//! the merge base and one at the head are compared line by line.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use std::collections::BTreeSet;

use geom_core::Tol;
use test_utils::fuzz::Rng;
use topo::{AtRestBody, BooleanOp, BooleanResult, Built, SweepStrategy};

type Brick = [(f64, f64); 3];

fn tol() -> Tol {
    Tol::witness()
}

fn brick(b: &Brick) -> AtRestBody<f64> {
    let body = common::brick::<f64>(b[0], b[1], b[2], tol());
    topo::finish(Built::of(body), tol()).expect("a brick finishes")
}

/// `⊔` of bricks through the assembly door (touches recorded), or `None`
/// where the assembly does not finish.
fn assembled(of: &[Brick]) -> Option<AtRestBody<f64>> {
    let mut all = topo::Assembled::<f64>::new();
    for piece in of {
        all.graft_finished(&brick(piece), None, tol()).ok()?;
    }
    topo::finish_assembled(all, tol()).ok().map(|c| c.body)
}

/// The bricks as solids of one body built at once (no assembly door).
fn posed(of: &[Brick]) -> Option<AtRestBody<f64>> {
    let of = of.to_vec();
    std::panic::catch_unwind(move || {
        common::meeting::posed_boxes("posed", &of, &common::meeting::Pose::rest(), tol())
    })
    .ok()
}

fn holds(b: &Brick, p: [f64; 3]) -> bool {
    (0..3).all(|k| b[k].0 < p[k] && p[k] < b[k].1)
}

/// A grid over every brick's planes, padded by one cell all round.
struct Grid {
    planes: [Vec<f64>; 3],
}

impl Grid {
    fn of(all: &[Brick]) -> Self {
        Self {
            planes: [0, 1, 2].map(|k| {
                let mut v: Vec<f64> = all.iter().flat_map(|b| [b[k].0, b[k].1]).collect();
                v.sort_by(f64::total_cmp);
                v.dedup();
                let (lo, hi) = (v[0] - 1.0, v[v.len() - 1] + 1.0);
                v.insert(0, lo);
                v.push(hi);
                v
            }),
        }
    }

    fn cells(&self) -> Vec<[usize; 3]> {
        let n = [0, 1, 2].map(|k| self.planes[k].len() - 1);
        let mut out = Vec::new();
        for i in 0..n[0] {
            for j in 0..n[1] {
                for k in 0..n[2] {
                    out.push([i, j, k]);
                }
            }
        }
        out
    }

    fn mid(&self, at: [usize; 3]) -> [f64; 3] {
        [0, 1, 2].map(|a| 0.5 * (self.planes[a][at[a]] + self.planes[a][at[a] + 1]))
    }

    fn volume(&self, at: [usize; 3]) -> f64 {
        (0..3)
            .map(|a| self.planes[a][at[a] + 1] - self.planes[a][at[a]])
            .product()
    }

    /// Face-connected components of `set`.
    fn components(&self, set: &BTreeSet<[usize; 3]>) -> Vec<BTreeSet<[usize; 3]>> {
        let mut left = set.clone();
        let mut out = Vec::new();
        while let Some(at) = left.pop_first() {
            let mut part = BTreeSet::from([at]);
            let mut open = vec![at];
            while let Some(at) = open.pop() {
                for axis in 0..3 {
                    for step in [at[axis].wrapping_sub(1), at[axis] + 1] {
                        let mut next = at;
                        next[axis] = step;
                        if left.remove(&next) {
                            part.insert(next);
                            open.push(next);
                        }
                    }
                }
            }
            out.push(part);
        }
        out
    }

    /// The solids of the material `keep`: each a (volume, shells).
    fn solids(&self, keep: impl Fn([f64; 3]) -> bool) -> Vec<(f64, usize)> {
        let all: BTreeSet<[usize; 3]> = self.cells().into_iter().collect();
        let held: BTreeSet<[usize; 3]> =
            all.iter().copied().filter(|&c| keep(self.mid(c))).collect();
        self.components(&held)
            .into_iter()
            .map(|part| {
                let rest: BTreeSet<[usize; 3]> = all.difference(&part).copied().collect();
                let shells = self.components(&rest).len();
                (part.iter().map(|&c| self.volume(c)).sum(), shells)
            })
            .collect()
    }
}

/// The rule's answer: (solids, shells, volume).
fn by_the_rule(op: BooleanOp, a: &[Brick], b: &[Brick]) -> (usize, usize, f64) {
    let all: Vec<Brick> = a.iter().chain(b).copied().collect();
    let grid = Grid::of(&all);
    let mut out: Vec<(f64, usize)> = Vec::new();
    match op {
        BooleanOp::Subtract => {
            for p in a {
                out.extend(grid.solids(|x| holds(p, x) && !b.iter().any(|q| holds(q, x))));
            }
        }
        BooleanOp::Intersect => {
            for p in a {
                for q in b {
                    out.extend(grid.solids(|x| holds(p, x) && holds(q, x)));
                }
            }
        }
        BooleanOp::Union => {
            // Each a-piece and b-piece that share material are fused;
            // pieces of one operand stay apart unless the other bridges.
            let n = all.len();
            let mut root: Vec<usize> = (0..n).collect();
            let find = |root: &Vec<usize>, mut k: usize| {
                while root[k] != k {
                    k = root[k];
                }
                k
            };
            for i in 0..a.len() {
                for j in 0..b.len() {
                    let meet = !grid
                        .solids(|x| holds(&a[i], x) && holds(&b[j], x))
                        .is_empty();
                    if meet {
                        let (ri, rj) = (find(&root, i), find(&root, a.len() + j));
                        root[ri.max(rj)] = ri.min(rj);
                    }
                }
            }
            for r in 0..n {
                if find(&root, r) != r {
                    continue;
                }
                let members: Vec<Brick> = (0..n)
                    .filter(|&k| find(&root, k) == r)
                    .map(|k| all[k])
                    .collect();
                out.extend(grid.solids(|x| members.iter().any(|m| holds(m, x))));
            }
        }
    }
    (
        out.len(),
        out.iter().map(|s| s.1).sum(),
        out.iter().map(|s| s.0).sum(),
    )
}

/// What a run built: (solids, shells, volume), or the refusal's kind.
fn outcome(
    op: BooleanOp,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
) -> Result<(usize, usize, f64), String> {
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        topo::boolean_op_with(op, a, b, SweepStrategy::Realized, tol())
    }));
    match run {
        Err(_) => Err("PANIC".into()),
        Ok(Err(e)) => Err(format!("{:?}", e.kind())),
        Ok(Ok(BooleanResult::Empty)) => Ok((0, 0, 0.0)),
        Ok(Ok(BooleanResult::Body(out))) => {
            let solids = out.body.solids().count();
            let shells = out.body.solids().map(|(_, s)| s.shells.len()).sum();
            let volume = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                common::pinned_volume("a result", &out.body, tol()).volume
            }))
            .map_err(|_| "VOLUME-PANIC".to_string())?;
            Ok((solids, shells, volume))
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Draw {
    Loose,
    Deep,
    Lattice,
    Sized,
    /// Lattice corners with some faces a hair off, so that touches and
    /// thin overlaps mix.
    Half,
}

impl Draw {
    fn brick(self, rng: &mut Rng) -> Brick {
        let size = rng.log_uniform(0.2, 3.0);
        [(); 3].map(|()| match self {
            Self::Sized => {
                let half = size * rng.range(0.8, 1.2);
                let mid = rng.range(-0.6, 0.6);
                (mid - half, mid + half)
            }
            Self::Loose => {
                let (a, b) = (rng.range(0.0, 4.0), rng.range(0.0, 4.0));
                (a.min(b), a.max(b).max(a.min(b) + 0.3))
            }
            Self::Deep => (rng.range(0.0, 1.8), rng.range(2.2, 4.0)),
            Self::Lattice => {
                let a = rng.below(4);
                (a as f64, (a + 1 + rng.below(4 - a)) as f64)
            }
            Self::Half => {
                let a = rng.below(6);
                (0.5 * a as f64, 0.5 * (a + 1 + rng.below(6 - a)) as f64)
            }
        })
    }
}

fn verdict(
    label: &str,
    op: BooleanOp,
    a: &[Brick],
    b: &[Brick],
    built: &Result<(usize, usize, f64), String>,
) -> bool {
    let want = by_the_rule(op, a, b);
    let (tag, wrong) = match built {
        Ok(got) => {
            let right = got.0 == want.0 && got.1 == want.1 && (got.2 - want.2).abs() < 1e-7;
            (
                if right {
                    "RIGHT".to_string()
                } else {
                    format!("WRONG got {got:?} want {want:?}")
                },
                !right,
            )
        }
        Err(kind) => (format!("REFUSED {kind}"), false),
    };
    println!("CASE {label} {op:?} :: {tag} :: a={a:?} b={b:?}");
    wrong
}

/// The drawn sweep. `REV_SEEDS` rounds (default 2); prints a line a case.
#[test]
#[ignore = "reviewer sweep: run by hand, compared across commits"]
fn review_sweep_over_drawn_bricks() {
    let rounds: u64 = std::env::var("REV_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2);
    let first: u64 = std::env::var("REV_FIRST")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let mut wrong = 0;
    for seed in first..first + rounds {
        let mut rng = Rng::from_seed(0x11074 * 1_000_003 + seed);
        for draw in [
            Draw::Loose,
            Draw::Deep,
            Draw::Lattice,
            Draw::Sized,
            Draw::Half,
        ] {
            for (m, n) in [(1, 2), (2, 1), (2, 2), (1, 3), (3, 1), (1, 4)] {
                let a: Vec<Brick> = (0..m).map(|_| draw.brick(&mut rng)).collect();
                let b: Vec<Brick> = (0..n).map(|_| draw.brick(&mut rng)).collect();
                for (door, make) in [
                    ("asm", assembled as fn(&[Brick]) -> Option<AtRestBody<f64>>),
                    ("posed", posed),
                ] {
                    let (Some(body_a), Some(body_b)) = (make(&a), make(&b)) else {
                        println!("CASE s{seed} {draw:?} {m}x{n} {door} :: UNBUILT");
                        continue;
                    };
                    for op in [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union] {
                        let label = format!("s{seed} {draw:?} {m}x{n} {door}");
                        let built = outcome(op, &body_a, &body_b);
                        wrong += usize::from(verdict(&label, op, &a, &b, &built));
                    }
                }
            }
        }
    }
    println!("WRONG TOTAL {wrong}");
}

/// Timing of a cut by a tool of `n` solids: far apart, and a chain where
/// each overlaps the next.
#[test]
#[ignore = "reviewer timing: run by hand, compared across commits"]
fn review_timing_of_many_solid_tools() {
    let target: Brick = [(-1.0, 100.0), (-1.0, 3.0), (0.2, 0.8)];
    for n in [1usize, 2, 4, 8, 16] {
        for (what, pitch) in [("apart", 3.0), ("chain", 0.7)] {
            let tool: Vec<Brick> = (0..n)
                .map(|i| {
                    let x = pitch * i as f64;
                    let y = 0.1 * (i % 3) as f64;
                    [(x, x + 1.0), (y, y + 1.0), (0.0, 1.0)]
                })
                .collect();
            let (a, Some(b)) = (brick(&target), assembled(&tool)) else {
                println!("TIME {what} n={n} UNBUILT");
                continue;
            };
            let start = std::time::Instant::now();
            let built = outcome(BooleanOp::Subtract, &a, &b);
            let took = start.elapsed().as_secs_f64();
            let want = by_the_rule(BooleanOp::Subtract, &[target], &tool);
            println!("TIME {what} n={n} {took:.3}s :: {built:?} want {want:?}");
        }
    }
}

/// A piece: a brick, less a hole inside it where one is given.
#[derive(Clone, Copy, Debug)]
struct Piece {
    outer: Brick,
    hole: Option<Brick>,
}

impl Piece {
    fn solid(outer: Brick) -> Self {
        Self { outer, hole: None }
    }

    fn holds(&self, p: [f64; 3]) -> bool {
        holds(&self.outer, p) && !self.hole.is_some_and(|h| holds(&h, p))
    }

    fn body(&self) -> Option<AtRestBody<f64>> {
        let outer = brick(&self.outer);
        let Some(hole) = self.hole else {
            return Some(outer);
        };
        match topo::boolean_op_with(
            BooleanOp::Subtract,
            &outer,
            &brick(&hole),
            SweepStrategy::Realized,
            tol(),
        ) {
            Ok(BooleanResult::Body(out)) => Some(out.body),
            _ => None,
        }
    }
}

fn assembled_pieces(of: &[Piece]) -> Option<AtRestBody<f64>> {
    let mut all = topo::Assembled::<f64>::new();
    for piece in of {
        all.graft_finished(&piece.body()?, None, tol()).ok()?;
    }
    topo::finish_assembled(all, tol()).ok().map(|c| c.body)
}

/// The rule over pieces with holes (`−` and `∩` only).
fn rule_of_pieces(op: BooleanOp, a: &[Piece], b: &[Piece]) -> (usize, usize, f64) {
    let all: Vec<Brick> = a
        .iter()
        .chain(b)
        .flat_map(|p| [Some(p.outer), p.hole])
        .flatten()
        .collect();
    let grid = Grid::of(&all);
    let mut out: Vec<(f64, usize)> = Vec::new();
    for p in a {
        match op {
            BooleanOp::Subtract => {
                out.extend(grid.solids(|x| p.holds(x) && !b.iter().any(|q| q.holds(x))));
            }
            BooleanOp::Intersect => {
                for q in b {
                    out.extend(grid.solids(|x| p.holds(x) && q.holds(x)));
                }
            }
            BooleanOp::Union => unreachable!("not asked"),
        }
    }
    (
        out.len(),
        out.iter().map(|s| s.1).sum(),
        out.iter().map(|s| s.0).sum(),
    )
}

fn piece_verdict(label: &str, op: BooleanOp, a: &[Piece], b: &[Piece]) -> bool {
    let (Some(body_a), Some(body_b)) = (assembled_pieces(a), assembled_pieces(b)) else {
        println!("PCASE {label} {op:?} :: UNBUILT :: a={a:?} b={b:?}");
        return false;
    };
    let want = rule_of_pieces(op, a, b);
    let built = outcome(op, &body_a, &body_b);
    let (tag, wrong) = match &built {
        Ok(got) => {
            let right = got.0 == want.0 && got.1 == want.1 && (got.2 - want.2).abs() < 1e-7;
            (
                if right {
                    "RIGHT".to_string()
                } else {
                    format!("WRONG got {got:?} want {want:?}")
                },
                !right,
            )
        }
        Err(kind) => (format!("REFUSED {kind} (want {want:?})"), false),
    };
    println!("PCASE {label} {op:?} :: {tag} :: a={a:?} b={b:?}");
    wrong
}

/// Named poses: nesting, cavities, a solid in another's cavity, a target
/// in the overlap, touches.
#[test]
#[ignore = "reviewer poses: run by hand, compared across commits"]
fn review_named_poses() {
    let s = Piece::solid;
    let cube = |lo: f64, hi: f64| [(lo, hi), (lo, hi), (lo, hi)];
    let big = s(cube(0.0, 10.0));
    let shell = Piece {
        outer: cube(0.0, 10.0),
        hole: Some(cube(2.0, 8.0)),
    };
    let nested = s(cube(3.0, 7.0));
    let inner = s(cube(4.0, 6.0));
    let crossing = s([(5.0, 15.0), (1.0, 9.0), (1.0, 9.0)]);
    let in_overlap = s([(6.0, 9.0), (3.0, 6.0), (3.0, 6.0)]);
    let through_wall = s([(7.0, 9.0), (4.0, 6.0), (4.0, 6.0)]);
    let around = s(cube(-1.0, 16.0));
    let slab = s([(-1.0, 16.0), (-1.0, 11.0), (4.5, 5.5)]);
    let rows: Vec<(&str, Vec<Piece>, Vec<Piece>)> = vec![
        (
            "target in the overlap of two crossing",
            vec![big, crossing],
            vec![in_overlap],
        ),
        (
            "target in a piece nested in another",
            vec![big, nested],
            vec![inner],
        ),
        (
            "target across a nested piece's skin",
            vec![big, nested],
            vec![s([(6.0, 9.0), (4.0, 6.0), (4.0, 6.0)])],
        ),
        (
            "a piece in another's cavity, target round both",
            vec![shell, nested],
            vec![around],
        ),
        (
            "a piece in another's cavity, target a slab",
            vec![shell, nested],
            vec![slab],
        ),
        (
            "a piece in another's cavity, target inside it",
            vec![shell, nested],
            vec![inner],
        ),
        (
            "a piece through another's cavity wall, slab",
            vec![shell, through_wall],
            vec![slab],
        ),
        (
            "a piece through another's cavity wall, target in the cavity",
            vec![shell, through_wall],
            vec![s([(3.0, 4.0), (3.0, 4.0), (3.0, 4.0)])],
        ),
        (
            "a piece through another's cavity wall, target in the wall and it",
            vec![shell, through_wall],
            vec![s([(8.2, 8.8), (4.5, 5.5), (4.5, 5.5)])],
        ),
        (
            "a piece through another's cavity wall, target in it in the cavity",
            vec![shell, through_wall],
            vec![s([(7.2, 7.8), (4.5, 5.5), (4.5, 5.5)])],
        ),
        (
            "a shell and a block filling its cavity past the walls",
            vec![shell, s(cube(1.0, 9.0))],
            vec![slab],
        ),
        (
            "two shells crossed",
            vec![
                shell,
                Piece {
                    outer: [(5.0, 15.0), (1.0, 9.0), (1.0, 9.0)],
                    hole: Some([(7.0, 13.0), (3.0, 7.0), (3.0, 7.0)]),
                },
            ],
            vec![slab],
        ),
        (
            "target in one, flush on the other's face from outside",
            vec![big, crossing],
            vec![s([(4.0, 5.0), (3.0, 6.0), (3.0, 6.0)])],
        ),
        (
            "target in one, on the other's edge from outside",
            vec![big, crossing],
            vec![s([(4.0, 5.0), (0.2, 1.0), (3.0, 6.0)])],
        ),
        (
            "target in one, on the other's corner from outside",
            vec![big, crossing],
            vec![s([(4.0, 5.0), (0.2, 1.0), (0.2, 1.0)])],
        ),
        (
            "target in both, flush inside a face of one",
            vec![big, crossing],
            vec![s([(5.0, 6.0), (3.0, 6.0), (3.0, 6.0)])],
        ),
        ("three nested", vec![big, nested, inner], vec![slab]),
        (
            "three crossing at one cell",
            vec![
                s([(1.0, 8.0), (3.0, 5.0), (3.0, 5.0)]),
                s([(3.1, 5.1), (1.0, 8.0), (3.1, 5.1)]),
                s([(3.2, 5.2), (3.2, 5.2), (1.0, 8.0)]),
            ],
            vec![s(cube(2.0, 6.0))],
        ),
        (
            "four in a chain",
            vec![
                s([(0.0, 2.0), (0.0, 1.0), (0.0, 1.0)]),
                s([(1.5, 3.5), (0.1, 1.1), (0.1, 0.9)]),
                s([(3.0, 5.0), (0.0, 1.0), (0.0, 1.0)]),
                s([(4.5, 6.5), (0.1, 1.1), (0.1, 0.9)]),
            ],
            vec![s([(-1.0, 7.0), (0.3, 0.7), (-1.0, 2.0)])],
        ),
    ];
    let mut wrong = 0;
    for (what, a, b) in &rows {
        for op in [BooleanOp::Subtract, BooleanOp::Intersect] {
            wrong += usize::from(piece_verdict(&format!("[{what}] a·b"), op, a, b));
            wrong += usize::from(piece_verdict(&format!("[{what}] b·a"), op, b, a));
        }
    }
    println!("PWRONG TOTAL {wrong}");
}

/// The `Interval` lane's outcome over assembled bricks: (solids, shells).
fn interval_outcome(op: BooleanOp, a: &[Brick], b: &[Brick]) -> Result<(usize, usize), String> {
    use geom_core::Interval;
    let make = |of: &[Brick]| -> Option<AtRestBody<Interval>> {
        let mut all = topo::Assembled::<Interval>::new();
        for p in of {
            let body = common::brick::<Interval>(p[0], p[1], p[2], tol());
            let piece = topo::finish(Built::of(body), tol()).ok()?;
            all.graft_finished(&piece, None, tol()).ok()?;
        }
        topo::finish_assembled(all, tol()).ok().map(|c| c.body)
    };
    let (Some(a), Some(b)) = (make(a), make(b)) else {
        return Err("UNBUILT".into());
    };
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        topo::boolean_op_with(op, &a, &b, SweepStrategy::Realized, tol())
    }));
    match run {
        Err(_) => Err("PANIC".into()),
        Ok(Err(e)) => Err(format!("{:?}", e.kind())),
        Ok(Ok(BooleanResult::Empty)) => Ok((0, 0)),
        Ok(Ok(BooleanResult::Body(out))) => Ok((
            out.body.solids().count(),
            out.body.solids().map(|(_, s)| s.shells.len()).sum(),
        )),
    }
}

/// The sweep's draws at `Interval`, held to the rule's counts and set
/// beside the f64 lane's outcome.
#[test]
#[ignore = "reviewer sweep: run by hand, compared across commits"]
fn review_sweep_at_interval() {
    let rounds: u64 = std::env::var("REV_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let mut wrong = 0;
    for seed in 1..=rounds {
        let mut rng = Rng::from_seed(0x11074 * 1_000_003 + seed);
        for draw in [
            Draw::Loose,
            Draw::Deep,
            Draw::Lattice,
            Draw::Sized,
            Draw::Half,
        ] {
            for (m, n) in [(1, 2), (2, 1), (2, 2), (1, 3), (3, 1), (1, 4)] {
                let a: Vec<Brick> = (0..m).map(|_| draw.brick(&mut rng)).collect();
                let b: Vec<Brick> = (0..n).map(|_| draw.brick(&mut rng)).collect();
                for op in [BooleanOp::Subtract, BooleanOp::Intersect] {
                    let want = by_the_rule(op, &a, &b);
                    let got = interval_outcome(op, &a, &b);
                    let f = match (assembled(&a), assembled(&b)) {
                        (Some(x), Some(y)) => outcome(op, &x, &y).map(|g| (g.0, g.1)),
                        _ => Err("UNBUILT".into()),
                    };
                    let tag = match &got {
                        Ok(g) if *g == (want.0, want.1) => "RIGHT".to_string(),
                        Ok(g) => {
                            wrong += 1;
                            format!("WRONG got {g:?} want {want:?}")
                        }
                        Err(kind) => format!("REFUSED {kind}"),
                    };
                    println!(
                        "ICASE s{seed} {draw:?} {m}x{n} {op:?} :: {tag} :: f64 {f:?} :: a={a:?} b={b:?}"
                    );
                }
            }
        }
    }
    println!("IWRONG TOTAL {wrong}");
}

/// The sweep's one cut that the merge base builds and the head refuses: a
/// target that only touches a tool of two overlapping bricks and a third
/// that touches both along one edge. Prints what the door says.
#[test]
#[ignore = "reviewer probe: run by hand, compared across commits"]
fn review_a_cut_touching_a_tool_of_two_overlapping_and_one_beside() {
    let a: [Brick; 1] = [[(2.0, 4.0), (1.0, 4.0), (1.0, 3.0)]];
    let rows: [(&str, Vec<Brick>); 4] = [
        (
            "the drawn pose",
            vec![
                [(2.0, 4.0), (3.0, 4.0), (3.0, 4.0)],
                [(1.0, 2.0), (2.0, 3.0), (2.0, 4.0)],
                [(1.0, 2.0), (1.0, 3.0), (3.0, 4.0)],
            ],
        ),
        (
            "the target cut by the overlapping two",
            vec![
                [(2.0, 4.0), (3.0, 4.0), (3.0, 4.0)],
                [(1.0, 2.5), (2.0, 3.0), (2.0, 4.0)],
                [(1.0, 2.5), (1.0, 3.0), (2.5, 4.0)],
            ],
        ),
        (
            "the third resting on a face of one, clear of the target",
            vec![
                [(-1.0, 1.0), (2.0, 3.0), (5.0, 6.0)],
                [(1.0, 2.5), (2.0, 3.0), (2.0, 6.0)],
                [(1.0, 2.5), (1.0, 3.0), (2.5, 4.0)],
            ],
        ),
        (
            "the third on an edge the union divides, clear of the target",
            vec![
                [(0.0, 1.0), (0.0, 1.0), (3.0, 6.0)],
                [(1.0, 2.5), (2.0, 3.0), (2.0, 4.0)],
                [(1.0, 2.5), (1.0, 3.0), (2.5, 6.0)],
            ],
        ),
    ];
    for (what, b) in rows {
        let (Some(body_a), Some(body_b)) = (assembled(&a), assembled(&b)) else {
            println!("RCASE {what} :: UNBUILT");
            continue;
        };
        let want = by_the_rule(BooleanOp::Subtract, &a, &b);
        let run = topo::boolean_op_with(
            BooleanOp::Subtract,
            &body_a,
            &body_b,
            SweepStrategy::Realized,
            tol(),
        );
        match run {
            Err(e) => println!(
                "RCASE {what} :: REFUSED {:?} :: {e:?} :: want {want:?}",
                e.kind()
            ),
            Ok(_) => println!(
                "RCASE {what} :: {:?} want {want:?}",
                outcome(BooleanOp::Subtract, &body_a, &body_b)
            ),
        }
    }
}

/// What the PR's row `a_section_of_overlapping_pieces_is_right_or_refuses`
/// asserts on: whether either verb builds at all.
#[test]
#[ignore = "reviewer probe: run by hand, compared across commits"]
fn review_what_the_section_row_reaches() {
    let a = [
        [(1.47, 3.37), (0.40, 3.82), (1.12, 3.89)],
        [(0.26, 2.75), (0.32, 3.93), (0.96, 3.21)],
    ];
    let t = [[(1.09, 2.69), (1.41, 3.62), (1.13, 3.13)]];
    for op in [BooleanOp::Subtract, BooleanOp::Intersect] {
        let built = outcome(op, &assembled(&a).unwrap(), &assembled(&t).unwrap());
        verdict("the section row", op, &a, &t, &built);
    }
}

/// What a Boolean leaves on the decision log, for operands of one solid
/// and for tools of solids far apart: counts, and a digest of the verdicts.
#[test]
#[ignore = "reviewer probe: run by hand, compared across commits"]
fn review_the_log_of_cuts_by_solids_apart() {
    use std::hash::{Hash, Hasher};
    let target: Brick = [(-1.0, 20.0), (-1.0, 3.0), (0.2, 0.8)];
    let far: Brick = [(40.0, 41.0), (40.0, 41.0), (40.0, 41.0)];
    let rows: [(&str, Vec<Brick>); 5] = [
        ("one solid", vec![[(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)]]),
        (
            "two apart, both through the target",
            vec![
                [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
                [(3.0, 4.0), (0.0, 1.0), (0.0, 1.0)],
            ],
        ),
        (
            "two apart, one far off",
            vec![[(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)], far],
        ),
        (
            "four apart",
            vec![
                [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
                [(3.0, 4.0), (0.0, 1.0), (0.0, 1.0)],
                [(6.0, 7.0), (0.0, 1.0), (0.0, 1.0)],
                [(9.0, 10.0), (0.0, 1.0), (0.0, 1.0)],
            ],
        ),
        (
            "two resting on each other",
            vec![
                [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
                [(1.0, 2.0), (0.0, 1.0), (0.0, 1.0)],
            ],
        ),
    ];
    for (what, tool) in rows {
        let (a, b) = (brick(&target), assembled(&tool).unwrap());
        for op in [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union] {
            for (order, x, y) in [("t·tool", &a, &b), ("tool·t", &b, &a)] {
                let bracket = geom_core::k_stats::Bracket::open();
                let built = topo::boolean_op_with(op, x, y, SweepStrategy::Realized, tol());
                let log = bracket.finish();
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                format!("{:?}", log.verdicts).hash(&mut hasher);
                println!(
                    "LOG [{what}] {op:?} {order} :: {} :: verdicts {} marks {} escalations {} digest {:016x}",
                    if built.is_ok() { "built" } else { "refused" },
                    log.verdicts.len(),
                    log.marks.len(),
                    log.escalations.len(),
                    hasher.finish()
                );
            }
        }
    }
}

/// **A cut of two overlapping pieces by a target inside their overlap
/// holds the target's cavity in each piece, or refuses** (DESIGN
/// `[operations.operators]`: `(p ⊔ q) − t = (p − t) ⊔ (q − t)`). The
/// pieces' outers do not cross here (one pokes through the other's cavity
/// wall), so the piece sort does not refuse, and the run keeps the cavity
/// once: a wrong body, at the merge base and at the head.
#[test]
#[ignore = "red at PR 11074's head: finding MAJOR-1 of its review"]
fn a_cut_of_overlapping_pieces_by_a_target_in_their_overlap_is_by_the_rule_or_refuses() {
    let s = Piece::solid;
    let cube = |lo: f64, hi: f64| [(lo, hi), (lo, hi), (lo, hi)];
    let shell = Piece {
        outer: cube(0.0, 10.0),
        hole: Some(cube(2.0, 8.0)),
    };
    let through_wall = s([(7.0, 9.0), (4.0, 6.0), (4.0, 6.0)]);
    let inner_shell = Piece {
        outer: cube(1.0, 9.0),
        hole: Some(cube(3.0, 7.0)),
    };
    let rows: Vec<(&str, Vec<Piece>, Piece)> = vec![
        (
            "a block through a cavity wall",
            vec![shell, through_wall],
            s([(8.2, 8.8), (4.5, 5.5), (4.5, 5.5)]),
        ),
        (
            "the same, listed the other way",
            vec![through_wall, shell],
            s([(8.2, 8.8), (4.5, 5.5), (4.5, 5.5)]),
        ),
        (
            "a shell about another's cavity",
            vec![shell, inner_shell],
            s([(1.2, 1.8), (4.0, 6.0), (4.0, 6.0)]),
        ),
        (
            "a block in the wall alone",
            vec![shell, s([(8.2, 9.8), (4.0, 6.0), (4.0, 6.0)])],
            s([(8.5, 9.5), (4.5, 5.5), (4.5, 5.5)]),
        ),
        (
            "the target across the block's end in the wall",
            vec![shell, through_wall],
            s([(8.5, 9.5), (4.5, 5.5), (4.5, 5.5)]),
        ),
        (
            "the target across the cavity wall in the block",
            vec![shell, through_wall],
            s([(7.5, 8.5), (4.5, 5.5), (4.5, 5.5)]),
        ),
    ];
    let mut wrong = Vec::new();
    for (what, a, t) in &rows {
        for op in [BooleanOp::Subtract, BooleanOp::Intersect] {
            if piece_verdict(&format!("[{what}] a·t"), op, a, &[*t]) {
                wrong.push(format!("{what} {op:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "wrong bodies: {wrong:?}");
}
