//! **A Boolean that acts on an assembly piece by piece**
//! ([`boolean_by_solid`]; `docs/DESIGN.md`, `[operations.operators]`):
//! `(p ⊔ q) − t` is `(p − t) ⊔ (q − t)`, the same for `∩` in either
//! operand, and a `∪` joins `t` to the pieces it fuses with and leaves the
//! others standing.
//!
//! The pair Boolean ([`super::boolean_op_with`]) reads both operands whole,
//! in one run, and a run holds each cell of an operand once. That is the
//! rule's answer where no two solids of an operand overlap. Where two do, a
//! wall of `t` inside both is in the result twice, once with each, so no one
//! run states it, and the runs here are one for each solid.
//!
//! **What is one run.** An operand none of whose solids may overlap is read
//! whole, with the records between them: that is the pair Boolean. Two
//! solids may overlap where no record of the operand is between them and
//! they are not certified apart ([`crate::SolidSeparation`]); the reading is
//! generous, since runs of single solids are right whether they do or not. A
//! cut's tool is read whole always: it is material
//! (`crates/topo/README.md`, `[topo.cut-material]`).
//!
//! **What a run carries.** Each run reads its solids in the operand's own
//! keys and numbers their records as the operand does, so its naming, its
//! rows and its holdings are about the operands as the caller holds them. A
//! record between two solids that are read by two runs is in neither. The
//! census of the assembly reads that meeting again, on what is left of the
//! two, as it reads every `⊔`'s.

use std::borrow::Cow;

use geom_core::{Band, Bounds, Decide, Tol};

use super::ops::boolean_op_given;
use super::{
    BooleanBody, BooleanError, BooleanInputs, BooleanOp, BooleanResult, Operand, OperandRecords,
    SweepStrategy,
};
use crate::SolidKey;
use crate::props::AtRestPolicy;

/// **What a Boolean made of each piece, and their `⊔`**
/// ([`boolean_by_solid`]).
#[derive(Debug)]
pub struct SolidRuns<T: AtRestPolicy> {
    /// Each run that left something, in the order of operand A's solids and
    /// then B's.
    pub runs: Vec<SolidRun<T>>,
    /// The runs' results assembled, with what the assembly's census decided
    /// and found: an overlap of two of them is a finding there. `None` where
    /// no run left anything.
    pub assembled: Option<crate::Censused<T>>,
}

/// One run of a Boolean by solid.
#[derive(Debug)]
pub struct SolidRun<T: AtRestPolicy> {
    /// The solids it read, operand A's and B's, in the operands' keys. Every
    /// solid it left is of these.
    pub solids: [Vec<SolidKey>; 2],
    /// What it left.
    pub left: RunLeft<T>,
    /// From the keys of the body it left to the assembly's.
    pub keys: crate::GraftKeys,
}

/// What a run left.
#[derive(Debug)]
pub enum RunLeft<T: AtRestPolicy> {
    /// The pair Boolean's result, about the operands as the caller holds
    /// them.
    Made(Box<BooleanBody<T>>),
    /// Solids of one operand that the other does not reach, as they stand:
    /// every key is the operand's.
    Stands(T::Finished),
}

impl<T: AtRestPolicy> RunLeft<T> {
    /// The body.
    pub fn body(&self) -> &T::Finished {
        match self {
            Self::Made(out) => &out.body,
            Self::Stands(body) => body,
        }
    }
}

impl<T: AtRestPolicy> SolidRuns<T> {
    /// The run that left `solid`, a solid of the assembly.
    pub fn run_of(&self, solid: SolidKey) -> Option<&SolidRun<T>> {
        self.runs
            .iter()
            .find(|run| run.keys.solids().contains(&solid))
    }
}

/// An operand, read solid by solid.
struct Side<'b, T: AtRestPolicy> {
    operand: Operand,
    body: &'b T::Finished,
    solids: Vec<SolidKey>,
    /// Each solid's box; `None` for one that has none.
    hulls: Vec<Option<bvh::Aabb>>,
    records: OperandRecords,
    /// The pairs of solids that may overlap (module docs).
    loose: Vec<[usize; 2]>,
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the solids' certified boxes pick
// which pairs a run is made of, and a pair they cannot part is run; no bracket decides
impl<'b, T: Decide + Bounds + AtRestPolicy> Side<'b, T> {
    fn of(operand: Operand, body: &'b T::Finished, tol: Tol) -> Result<Self, BooleanError> {
        let solids: Vec<SolidKey> = body.solids().map(|(solid, _)| solid).collect();
        let records = crate::FinishedBody::records(body).carried();
        super::validate_carried(body, &records, operand)?;
        let separation = crate::SolidSeparation::of(body, tol)?;
        let hulls = solids.iter().map(|&s| separation.hull(s)).collect();
        let held: std::collections::BTreeSet<[SolidKey; 2]> = records
            .rows()
            .iter()
            .filter_map(|row| {
                let [x, y] = row
                    .contact
                    .cells()
                    .map(|cell| crate::census_cell_solid(body, cell));
                let (x, y) = (x?, y?);
                Some([x.min(y), x.max(y)])
            })
            .collect();
        let mut loose = Vec::new();
        for (j, &q) in solids.iter().enumerate() {
            for (i, &p) in solids[..j].iter().enumerate() {
                if !held.contains(&[p.min(q), p.max(q)]) && separation.certify(p, q).is_err() {
                    loose.push([i, j]);
                }
            }
        }
        Ok(Self {
            operand,
            body,
            solids,
            hulls,
            records,
            loose,
        })
    }

    /// The solids as `−` and `∩` read them: all in one run, or each in its
    /// own.
    fn units(&self) -> Vec<Vec<usize>> {
        let all = 0..self.solids.len();
        if self.loose.is_empty() {
            vec![all.collect()]
        } else {
            all.map(|k| vec![k]).collect()
        }
    }

    fn keys(&self, at: &[usize]) -> Vec<SolidKey> {
        at.iter().map(|&k| self.solids[k]).collect()
    }

    /// The solids at `at` alone, in the operand's keys, with the records
    /// between and within them, numbered as the operand's.
    fn part(
        &self,
        at: &[usize],
        tol: Tol,
    ) -> Result<(Cow<'b, T::Finished>, OperandRecords), BooleanError> {
        if at.len() == self.solids.len() {
            return Ok((Cow::Borrowed(self.body), self.records.clone()));
        }
        let keep = self.keys(at);
        let records: OperandRecords = self
            .records
            .rows()
            .iter()
            .filter(|row| {
                row.contact.cells().iter().all(|&cell| {
                    crate::census_cell_solid(self.body, cell).is_some_and(|s| keep.contains(&s))
                })
            })
            .copied()
            .collect();
        let uncarved = || BooleanError::ClassificationInvariant {
            what: "a finished operand's solids do not carve out of it",
        };
        let body = crate::carve::solids_alone(self.body, &keep).map_err(|_| uncarved())?;
        let held = records
            .records(&body, self.operand.input())
            .map_err(|_| uncarved())?;
        let body = T::finish(crate::Built::of(body).recording(held), tol)
            .map_err(BooleanError::result_refused)?;
        Ok((Cow::Owned(body), records))
    }

    /// Whether a solid at `at` can meet one of `other`'s at `theirs`, by
    /// their boxes.
    fn reaches(&self, at: &[usize], other: &Self, theirs: &[usize]) -> bool {
        at.iter().any(|&i| {
            theirs
                .iter()
                .any(|&j| match (&self.hulls[i], &other.hulls[j]) {
                    (Some(x), Some(y)) => x.overlaps(y),
                    _ => true,
                })
        })
    }
}

/// The runs of one call, collected.
struct Runs<'s, 'b, T: AtRestPolicy> {
    sides: &'s [Side<'b, T>; 2],
    strategy: SweepStrategy,
    tol: Tol,
    graft: crate::Assembled<T>,
    runs: Vec<SolidRun<T>>,
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: pair runs through the boolean door
// (boolean_op_given); reads no bracket of its own
impl<T: Decide + Bounds + AtRestPolicy> Runs<'_, '_, T> {
    /// `op` of the solids at `at` of each operand.
    fn run(&self, op: BooleanOp, at: [&[usize]; 2]) -> Result<BooleanResult<T>, BooleanError> {
        let [a, b] = self.sides;
        run_of(op, [a, b], at, (self.strategy, self.tol))
    }

    fn keep(&mut self, at: [&[usize]; 2], left: RunLeft<T>) -> Result<(), BooleanError> {
        let keys = self
            .graft
            .graft_finished(left.body(), None, self.tol)
            .map_err(|_| BooleanError::ClassificationInvariant {
                what: "a run's result does not graft beside the other runs'",
            })?;
        self.runs.push(SolidRun {
            solids: [self.sides[0].keys(at[0]), self.sides[1].keys(at[1])],
            left,
            keys,
        });
        Ok(())
    }

    fn keep_made(&mut self, at: [&[usize]; 2], made: BooleanResult<T>) -> Result<(), BooleanError> {
        match made {
            BooleanResult::Empty => Ok(()),
            BooleanResult::Body(out) => self.keep(at, RunLeft::Made(Box::new(out))),
        }
    }

    /// The solids of operand `side` at `at`, which no solid of the other
    /// reaches.
    fn keep_standing(&mut self, side: usize, at: &[usize]) -> Result<(), BooleanError> {
        let (body, _) = self.sides[side].part(at, self.tol)?;
        let mut read: [&[usize]; 2] = [&[], &[]];
        read[side] = at;
        self.keep(read, RunLeft::Stands(body.into_owned()))
    }

    fn assembled(self) -> Result<SolidRuns<T>, BooleanError> {
        let assembled = if self.runs.is_empty() {
            None
        } else {
            let done = crate::finish_assembled(self.graft, self.tol);
            Some(done.map_err(BooleanError::result_refused)?)
        };
        Ok(SolidRuns {
            runs: self.runs,
            assembled,
        })
    }
}

/// `op` of the solids at `at` of two operands.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: pair runs through the boolean door
// (boolean_op_given); reads no bracket of its own
fn run_of<T: Decide + Bounds + AtRestPolicy>(
    op: BooleanOp,
    sides: [&Side<'_, T>; 2],
    at: [&[usize]; 2],
    (strategy, tol): (SweepStrategy, Tol),
) -> Result<BooleanResult<T>, BooleanError> {
    let (a, records_a) = sides[0].part(at[0], tol)?;
    let (b, records_b) = sides[1].part(at[1], tol)?;
    let inputs = BooleanInputs {
        records_a,
        records_b,
    };
    super::ops::pair_run(op, &*a, &*b, &inputs, strategy, tol)
}

/// **The solids that a `∪` makes one of**: two solids of two operands are of
/// one group where their own union is one solid.
struct Groups<T: AtRestPolicy> {
    /// Each solid's place in the list of every operand's, each operand's
    /// from its base.
    bases: Vec<usize>,
    link: Links,
    /// The unions that joined two solids, each by its two places.
    unions: Vec<([usize; 2], BooleanResult<T>)>,
}

/// Why no `∪` of some operands makes one solid of each group.
pub(super) struct Ungrouped {
    /// The two operands read, by place: where the refusal is of two solids of
    /// one, that one and another that both are fused with; one place twice
    /// where the reading was of one alone.
    pub(super) operands: [usize; 2],
    pub(super) error: Box<BooleanError>,
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: pair runs through the boolean door
// (boolean_op_given); reads no bracket of its own
impl<T: Decide + Bounds + AtRestPolicy> Groups<T> {
    /// # Errors
    ///
    /// A pair's union's; [`BooleanError::SolidsOverlap`] where a group holds
    /// two solids of one operand that overlap: the rule
    /// fuses no two pieces of an assembly that hold material in common, since
    /// what they share is a finding of the assembly's that no operator above
    /// it decides away.
    fn of(sides: &[Side<'_, T>], how: (SweepStrategy, Tol)) -> Result<Self, Ungrouped> {
        let mut bases = Vec::with_capacity(sides.len());
        let mut n = 0;
        for side in sides {
            bases.push(n);
            n += side.solids.len();
        }
        let mut link = Links::new(n);
        let mut unions = Vec::new();
        for (y, b) in sides.iter().enumerate() {
            for (x, a) in sides[..y].iter().enumerate() {
                for i in 0..a.solids.len() {
                    for j in (0..b.solids.len()).filter(|&j| a.reaches(&[i], b, &[j])) {
                        let united = run_of(BooleanOp::Union, [a, b], [&[i], &[j]], how).map_err(
                            |error| Ungrouped {
                                operands: [x, y],
                                error: Box::new(error),
                            },
                        )?;
                        let one = |out: &BooleanBody<T>| out.body.solids().nth(1).is_none();
                        if united.body().is_some_and(one) {
                            let at = [bases[x] + i, bases[y] + j];
                            link.join(at[0], at[1]);
                            unions.push((at, united));
                        }
                    }
                }
            }
        }
        for (x, side) in sides.iter().enumerate() {
            for &pair in &side.loose {
                let [root, other] = pair.map(|k| link.root(bases[x] + k));
                if root != other {
                    continue;
                }
                side.overlap(pair, how).map_err(|error| {
                    // Two solids of one operand are one group through a solid
                    // of another.
                    let through = (0..n).find(|&k| {
                        link.root(k) == root
                            && !(bases[x]..bases[x] + side.solids.len()).contains(&k)
                    });
                    let through = through.map_or(x, |k| bases.partition_point(|&b| b <= k) - 1);
                    Ungrouped {
                        operands: [x, through],
                        error: Box::new(error),
                    }
                })?;
            }
        }
        Ok(Self {
            bases,
            link,
            unions,
        })
    }

    /// Each group's places in each of two operands, in the order of its first.
    fn pairs(&self) -> Vec<[Vec<usize>; 2]> {
        let n = self.link.0.len();
        let m = self.bases[1];
        (0..n)
            .filter(|&k| self.link.root(k) == k)
            .map(|root| {
                let of = |base: usize, end: usize| {
                    (base..end)
                        .filter(|&k| self.link.root(k) == root)
                        .map(|k| k - base)
                        .collect()
                };
                [of(0, m), of(m, n)]
            })
            .collect()
    }
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: pair runs through the boolean door
// (boolean_op_given); reads no bracket of its own
impl<T: Decide + Bounds + AtRestPolicy> Side<'_, T> {
    /// Refuses the solids at `pair` where they hold material in common.
    ///
    /// # Errors
    ///
    /// [`BooleanError::SolidsOverlap`], holding the refusal of the reading
    /// where it has none.
    fn overlap(
        &self,
        pair: [usize; 2],
        (strategy, tol): (SweepStrategy, Tol),
    ) -> Result<(), BooleanError> {
        let (p, records_a) = self.part(&[pair[0]], tol)?;
        let (q, records_b) = self.part(&[pair[1]], tol)?;
        let inputs = BooleanInputs {
            records_a,
            records_b,
        };
        let refused = |unread| BooleanError::SolidsOverlap {
            operand: self.operand,
            solids: pair.map(|k| self.solids[k]),
            unread,
        };
        match boolean_op_given::<T>(BooleanOp::Intersect, &*p, &*q, &inputs, None, strategy, tol) {
            Ok(BooleanResult::Empty) => Ok(()),
            Ok(BooleanResult::Body(_)) => Err(refused(None)),
            Err(why) => Err(refused(Some(Box::new(why)))),
        }
    }
}

/// Places joined into groups, each known by its least.
struct Links(Vec<usize>);

impl Links {
    fn new(n: usize) -> Self {
        Self((0..n).collect())
    }

    fn root(&self, mut k: usize) -> usize {
        while self.0[k] != k {
            k = self.0[k];
        }
        k
    }

    fn join(&mut self, x: usize, y: usize) {
        let (x, y) = (self.root(x), self.root(y));
        self.0[x.max(y)] = x.min(y);
    }
}

/// **A `∪` of `operands` fuses no two overlapping solids of one of them**,
/// for the doors that read each operand whole: the pair Boolean's and the
/// n-ary fold's. Each comes with the operand a refusal names its solids as.
///
/// # Errors
///
/// [`BooleanError::SolidsOverlap`] where the first operand it names holds two
/// that overlap and are fused; where an operand has two solids that may
/// overlap, the refusal of a union of one solid of each.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: pair runs through the boolean door
// (boolean_op_given); reads no bracket of its own
pub(super) fn fuses_no_overlap<T: Decide + Bounds + AtRestPolicy>(
    operands: &[(Operand, &T::Finished)],
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<(), Ungrouped> {
    if operands
        .iter()
        .all(|(_, body)| body.solids().nth(1).is_none())
    {
        return Ok(());
    }
    let sides = operands
        .iter()
        .enumerate()
        .map(|(x, &(operand, body))| {
            Side::<T>::of(operand, body, tol).map_err(|error| Ungrouped {
                operands: [x, x],
                error: Box::new(error),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if sides.iter().all(|side| side.loose.is_empty()) {
        return Ok(());
    }
    Groups::of(&sides, (strategy, tol)).map(|_| ())
}

/// **`a op b`, piece by piece** (module docs): the rule's answer whether or
/// not solids of an operand overlap, each run published with the solids it
/// read.
///
/// # Errors
///
/// A run's refusal, as [`super::boolean_op_with`]'s, about the operands as
/// they are handed in. [`BooleanError::SolidsOverlap`]: a `∪` that would fuse
/// two solids of one operand that overlap. [`BooleanError::ResultInvalid`]:
/// the assembly's findings that refuse; an overlap is none of them.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: pair runs through the boolean door
// (boolean_op_given); reads no bracket of its own
pub fn boolean_by_solid<F: crate::FinishedBody>(
    op: BooleanOp,
    a: &F,
    b: &F,
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<SolidRuns<F::Scalar>, BooleanError>
where
    F::Scalar: Decide + Bounds,
{
    Band::linear(tol)?;
    let sides = [
        Side::<F::Scalar>::of(Operand::A, a, tol)?,
        Side::<F::Scalar>::of(Operand::B, b, tol)?,
    ];
    let mut runs = Runs {
        sides: &sides,
        strategy,
        tol,
        graft: crate::Assembled::new(),
        runs: Vec::new(),
    };
    let [side_a, side_b] = &sides;
    let every: Vec<usize> = (0..side_b.solids.len()).collect();
    match op {
        BooleanOp::Subtract => {
            for unit in side_a.units() {
                if side_a.reaches(&unit, side_b, &every) {
                    let made = runs.run(op, [&unit, &every])?;
                    runs.keep_made([&unit, &every], made)?;
                } else {
                    runs.keep_standing(0, &unit)?;
                }
            }
        }
        BooleanOp::Intersect => {
            for unit_a in side_a.units() {
                for unit_b in side_b.units() {
                    if side_a.reaches(&unit_a, side_b, &unit_b) {
                        let made = runs.run(op, [&unit_a, &unit_b])?;
                        runs.keep_made([&unit_a, &unit_b], made)?;
                    }
                }
            }
        }
        BooleanOp::Union if sides.iter().all(|side| side.loose.is_empty()) => {
            let all: Vec<usize> = (0..side_a.solids.len()).collect();
            let made = runs.run(op, [&all, &every])?;
            runs.keep_made([&all, &every], made)?;
        }
        BooleanOp::Union => {
            let mut groups =
                Groups::of(&sides, (strategy, tol)).map_err(|refused| *refused.error)?;
            let base = groups.bases[1];
            for [in_a, in_b] in groups.pairs() {
                match (&in_a[..], &in_b[..]) {
                    (standing, []) => runs.keep_standing(0, standing)?,
                    ([], standing) => runs.keep_standing(1, standing)?,
                    (&[i], &[j]) => {
                        let at = groups
                            .unions
                            .iter()
                            .position(|(pair, _)| *pair == [i, base + j])
                            .unwrap_or_else(|| {
                                unreachable!("two solids are one group by their own union alone")
                            });
                        let (_, made) = groups.unions.swap_remove(at);
                        runs.keep_made([&in_a, &in_b], made)?;
                    }
                    _ => {
                        let made = runs.run(op, [&in_a, &in_b])?;
                        runs.keep_made([&in_a, &in_b], made)?;
                    }
                }
            }
        }
    }
    runs.assembled()
}
