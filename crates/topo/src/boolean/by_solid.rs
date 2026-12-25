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
//! **What is one run.** A solid of an operand that overlaps another of it, or
//! that no reading at rest shows to hold nothing in common with another
//! ([`SolidPairs::at_rest`]), is a run of its own. Every other solid of the
//! operand is read in one run, with the records between them. A solid run by
//! itself is right whether it overlaps another or not, so a pair that no
//! reading decides needs no decision. A cut's tool is read whole always: it is
//! material (`crates/topo/README.md`, `[topo.cut-material]`).
//!
//! **What a run carries.** Each run reads its solids in the operand's own
//! keys and numbers their records as the operand does, so its naming, its
//! rows and its holdings are about the operands as the caller holds them.
//!
//! **A record between solids of two runs** is in neither run. It is carried
//! here, by the one carry of records ([`super::records::landings`]), through
//! what each run made of the record's two cells, and cites the operand's
//! record: the operand decided that touch, and it is not decided again.
//!
//! **What the runs' results do to each other where a run made the cells** is
//! read once, by the gate that every door has for it
//! ([`crate::AtRestPolicy::finish_made`]). An overlap there is the operand's
//! own, since no run adds material to a solid but the union that joins the
//! other operand's, and says nothing new.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Band, Bounds, Decide, Tol};

use super::material::Own;
use super::solid_pairs::{Links, PairStands, SolidPairs};
use super::{
    BooleanBody, BooleanError, BooleanInputs, BooleanOp, BooleanResult, CarryRefusal, Cell, Cited,
    Cites, Contact, ContactRecords, Held, Operand, OperandRecords, SweepStrategy,
};
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use crate::lineage::{Division, Fate, Holders};
use crate::made::MadeCells;
use crate::props::AtRestPolicy;
use crate::{Backing, SolidKey};

/// **What a Boolean made of each piece, and their `⊔`**
/// ([`boolean_by_solid`]).
#[derive(Debug)]
pub struct SolidRuns<T: AtRestPolicy> {
    /// Each run that left something, in the order of operand A's solids and
    /// then B's.
    pub runs: Vec<SolidRun<T>>,
    /// The runs' results assembled; `None` where no run left anything.
    ///
    /// A record of it that cites a decision ([`crate::Backing::Decided`])
    /// numbers the coincidences of every run, one run after another
    /// ([`SolidRun::rows`]), and then [`Self::rows`].
    pub assembled: Option<T::Finished>,
    /// The touches between two runs' results that the assembly decided, where
    /// a run made a cell of one.
    pub rows: Vec<crate::OwnRow>,
    /// The pairs of such cells that it could not read. None refuses.
    pub unread: Vec<crate::ValidationError>,
    /// **The solids of each operand, A's and B's, that each solid of the
    /// assembly descends from**: those whose faces it holds a piece of. A cut
    /// leaves a wall of its tool, so a solid descends from the tool's too where
    /// it holds one.
    pub from: [crate::SolidDescent; 2],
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

impl<T: AtRestPolicy> SolidRun<T> {
    /// The coincidences it decided, which its records cite.
    pub fn rows(&self) -> &[crate::Coincidence] {
        match &self.left {
            RunLeft::Made(out) => &out.coincidences,
            RunLeft::Stands(_) => &[],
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
    pairs: SolidPairs<'b, T>,
    /// The pairs of solids that no reading at rest shows to hold nothing in
    /// common (module docs).
    loose: Vec<[usize; 2]>,
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the solids' certified boxes pick
// which pairs a run is made of, and a pair they cannot part is run; no bracket decides
impl<'b, T: Decide + Bounds + AtRestPolicy> Side<'b, T> {
    fn of(
        operand: Operand,
        body: &'b T::Finished,
        (strategy, tol): (SweepStrategy, Tol),
    ) -> Result<Self, BooleanError> {
        let records = crate::FinishedBody::records(body).carried();
        super::validate_carried(body, &records, operand)?;
        let pairs = SolidPairs::of(body, &records, strategy, tol)?;
        let every = (0..pairs.solids.len()).flat_map(|j| (0..j).map(move |i| [i, j]));
        let clear = |&pair: &[usize; 2]| {
            matches!(
                pairs.at_rest(pair),
                Some(PairStands::Apart | PairStands::Touching)
            )
        };
        let loose = every.filter(|pair| !clear(pair)).collect();
        Ok(Self {
            operand,
            pairs,
            loose,
        })
    }

    /// How many solids it has.
    fn len(&self) -> usize {
        self.pairs.solids.len()
    }

    /// The solids as `−` and `∩` read them: each of a loose pair in a run of
    /// its own, and the rest in one, in the order of each run's least.
    fn units(&self) -> Vec<Vec<usize>> {
        let alone: BTreeSet<usize> = self.loose.iter().flatten().copied().collect();
        let rest: Vec<usize> = (0..self.len()).filter(|k| !alone.contains(k)).collect();
        let mut units: Vec<Vec<usize>> = alone.into_iter().map(|k| vec![k]).collect();
        units.extend((!rest.is_empty()).then_some(rest));
        units.sort();
        units
    }

    fn keys(&self, at: &[usize]) -> Vec<SolidKey> {
        at.iter().map(|&k| self.pairs.solids[k]).collect()
    }

    /// The solids at `at` alone, in the operand's keys, with the records
    /// between and within them, numbered as the operand's.
    fn part(&self, at: &[usize]) -> Result<(Cow<'b, T::Finished>, OperandRecords), BooleanError> {
        if at.len() == self.len() {
            return Ok((Cow::Borrowed(self.pairs.body), self.pairs.records_of(at)));
        }
        let (body, records) = self.pairs.part(at)?;
        Ok((Cow::Owned(body), records))
    }

    /// Whether a solid at `at` can meet one of `other`'s at `theirs`, by
    /// their boxes.
    fn reaches(&self, at: &[usize], other: &Self, theirs: &[usize]) -> bool {
        at.iter().any(|&i| {
            theirs
                .iter()
                .any(|&j| match (self.pairs.hull(i), other.pairs.hull(j)) {
                    (Some(x), Some(y)) => x.overlaps(&y),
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
    body: crate::Body<T>,
    runs: Vec<SolidRun<T>>,
    /// The solids each run read of each operand, by place.
    read: Vec<[Vec<usize>; 2]>,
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
        let keys = crate::graft_disjoint_all_keyed(&mut self.body, left.body()).map_err(|_| {
            BooleanError::ClassificationInvariant {
                what: "a run's result does not graft beside the other runs'",
            }
        })?;
        self.runs.push(SolidRun {
            solids: [self.sides[0].keys(at[0]), self.sides[1].keys(at[1])],
            left,
            keys,
        });
        self.read.push(at.map(<[usize]>::to_vec));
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
        let (body, _) = self.sides[side].part(at)?;
        let mut read: [&[usize]; 2] = [&[], &[]];
        read[side] = at;
        self.keep(read, RunLeft::Stands(body.into_owned()))
    }

    /// The records within each run's result, about the assembly: a decision
    /// numbered after every run's before it, and a record of solids that stand
    /// the operand's own.
    fn records_within(&self) -> Result<ContactRecords, BooleanError> {
        let mut all = ContactRecords::default();
        let mut before = 0;
        for (run, read) in self.runs.iter().zip(&self.read) {
            let unheld = || BooleanError::JoinDesync {
                what: "a record of a run's result names no two cells of the assembly",
            };
            let standing;
            let records = match &run.left {
                RunLeft::Made(out) => out.contacts(),
                RunLeft::Stands(body) => {
                    let side = usize::from(read[0].is_empty());
                    let side = &self.sides[side];
                    let own = side
                        .pairs
                        .records_of(&read[usize::from(read[0].is_empty())]);
                    standing = own
                        .records(body, side.operand.input())
                        .map_err(|_| unheld())?;
                    &standing
                }
            };
            for row in records.rows() {
                let [x, y] = row.record.cells().map(|cell| in_assembly(&run.keys, cell));
                let pair = x.zip(y).ok_or_else(unheld)?;
                let contact = Contact::new(&self.body, pair.0, pair.1).map_err(|_| unheld())?;
                let cites = row.cites.try_map(|b| {
                    Ok::<_, core::convert::Infallible>(match b {
                        Backing::Decided(k) => [Backing::Decided(before + k)],
                        carried @ Backing::Carried { .. } => [carried],
                    })
                });
                let cites = cites.unwrap_or_else(|never| match never {});
                all.push(Cited::new(contact, cites.ok_or_else(unheld)?));
            }
            before += super::reduce::index(run.rows().len());
        }
        Ok(all)
    }

    /// **The records of an operand between solids of two runs, landed on what
    /// the runs made of them** (module docs).
    ///
    /// A record that lands nowhere, every pair of its cells' images read, went
    /// with the material a run removed: a run moves nothing, so what the two
    /// cells still share lies on their images.
    ///
    /// # Errors
    ///
    /// [`BooleanError::CarryRefused`] for one the carry cannot read.
    fn carry_between(
        &self,
        made: &[[BTreeMap<Cell, Fate>; 2]],
        records: &mut ContactRecords,
    ) -> Result<(), BooleanError> {
        let band = Band::linear(self.tol)?;
        let mut confirms = super::records::Confirms::new(1);
        for (s, side) in self.sides.iter().enumerate() {
            for row in side.pairs.records.rows() {
                let cells = row.contact.cells();
                let of = |cell| {
                    let solid = crate::census_cell_solid(side.pairs.body, cell);
                    side.pairs.solids.iter().position(|&k| Some(k) == solid)
                };
                let [Some(x), Some(y)] = cells.map(of) else {
                    continue;
                };
                let reading =
                    |k: usize| (0..self.runs.len()).filter(move |&r| self.read[r][s].contains(&k));
                let runs = reading(x).flat_map(|p| reading(y).map(move |q| [p, q]));
                for at in runs.filter(|[p, q]| p != q) {
                    let fate = |i: usize| {
                        let keys = &self.runs[at[i]].keys;
                        let fate = made[at[i]][s].get(&cells[i]);
                        fate.map_or(Fate::Removed, |fate| moved_to(fate, keys))
                    };
                    let lineage = crate::Lineage::new()
                        .with(cells[0], fate(0))
                        .and_then(|lineage| lineage.with(cells[1], fate(1)))
                        .unwrap_or_else(|e| unreachable!("two cells, each stated once: {e:?}"));
                    let landed = super::records::landings(
                        &[cells],
                        &lineage,
                        (&[&self.body], None),
                        &mut confirms,
                        band,
                        T::region_lane(),
                    );
                    let landed = match landed {
                        Ok(landed) => landed,
                        Err(CarryRefusal::Stale { .. }) => continue,
                        Err(refusal) => {
                            return Err(BooleanError::CarryRefused {
                                row: super::RefusedRow::Carried(side.operand),
                                refusal: refusal.renumbered(row.record),
                            });
                        }
                    };
                    for landing in landed {
                        records.push(Cited::new(
                            landing.pair,
                            Cites::one(Backing::Carried {
                                input: side.operand.input(),
                                record: row.record,
                            }),
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    fn assembled(mut self) -> Result<SolidRuns<T>, BooleanError> {
        if self.runs.is_empty() {
            return Ok(SolidRuns {
                runs: Vec::new(),
                assembled: None,
                rows: Vec::new(),
                unread: Vec::new(),
                from: Default::default(),
            });
        }
        let made: Vec<[BTreeMap<Cell, Fate>; 2]> = self
            .runs
            .iter()
            .map(|run| [0, 1].map(|s| fates(run, s, self.sides[s].pairs.body)))
            .collect();
        let mut records = self.records_within()?;
        self.carry_between(&made, &mut records)?;
        let mut from: [crate::SolidDescent; 2] = Default::default();
        let mut carried = BTreeSet::new();
        for (run, read) in self.runs.iter().zip(&self.read) {
            for s in [0, 1] {
                let operand: &crate::Body<T> = self.sides[s].pairs.body;
                let descent = descent(run, s, operand);
                for (solid, own) in run
                    .left
                    .body()
                    .solids()
                    .map(|(k, _)| k)
                    .zip(run.keys.solids())
                {
                    let of = descent.get(&solid).cloned().unwrap_or_default();
                    from[s].insert(*own, of);
                }
                if !read[s].is_empty() {
                    let (part, _) = self.sides[s].part(&read[s])?;
                    let lineage = unmerged(run, s, &part);
                    let made = MadeCells::of(&part, &lineage, run.left.body());
                    carried.extend(made.carried().filter_map(|c| in_assembly(&run.keys, c)));
                }
            }
        }
        let rows_before = self.runs.iter().map(|run| run.rows().len()).sum();
        let several = self.runs.len() > 1;
        let solids = self.runs.iter().map(|run| run.keys.solids().to_vec());
        let made = crate::Made {
            cells: several.then(|| MadeCells::of_runs(carried, solids)),
            rows_before: super::reduce::index(rows_before),
        };
        let body = core::mem::take(&mut self.body);
        let finished = T::finish_made(crate::Built::of(body).recording(records), &made, self.tol)
            .map_err(BooleanError::result_refused)?;
        Ok(SolidRuns {
            runs: self.runs,
            assembled: Some(finished.body),
            rows: finished.read.rows,
            unread: finished.read.unread,
            from,
        })
    }
}

/// `cell` of a run's result in the assembly.
fn in_assembly(keys: &crate::GraftKeys, cell: Cell) -> Option<Cell> {
    match cell {
        Cell::Vertex(v) => keys.vertex(v).map(Cell::Vertex),
        Cell::Edge(e) => keys.edge(e).map(Cell::Edge),
        Cell::Face(f) => keys.face(f).map(Cell::Face),
    }
}

/// `fate` with each cell of the run's result in the assembly.
fn moved_to(fate: &Fate, keys: &crate::GraftKeys) -> Fate {
    let all = |cells: &[Cell]| -> Vec<Cell> {
        cells.iter().filter_map(|&c| in_assembly(keys, c)).collect()
    };
    match fate {
        Fate::Held(by) => Holders::of(all(by.cells())).map_or(Fate::Removed, Fate::Held),
        Fate::Divided(d) => Fate::Divided(Division {
            pieces: all(&d.pieces),
            minted: all(&d.minted),
            removed: Vec::new(),
        }),
        Fate::Removed => Fate::Removed,
    }
}

/// The faces of operand `s` whose area `face` of a run's result holds.
fn held<T: AtRestPolicy>(run: &SolidRun<T>, s: usize, face: FaceKey) -> BTreeSet<FaceKey> {
    match &run.left {
        RunLeft::Made(out) => match out.holdings.of(face) {
            Some(Held::Faces(faces)) => {
                let own = faces.iter().filter(|&&(place, _)| place == s);
                own.map(|&(_, f)| f).collect()
            }
            _ => BTreeSet::new(),
        },
        RunLeft::Stands(_) => {
            let own = run.solids[s].is_empty();
            (!own).then_some(face).into_iter().collect()
        }
    }
}

/// The solids of operand `s`, `operand`, that each solid of a run's result
/// descends from ([`SolidRuns::from`]).
fn descent<T: AtRestPolicy>(
    run: &SolidRun<T>,
    s: usize,
    operand: &crate::Body<T>,
) -> crate::SolidDescent {
    let body: &crate::Body<T> = run.left.body();
    let of = |solid| {
        let faces = body.faces_of_solid(solid).unwrap_or_default();
        let held = faces.into_iter().flat_map(|f| held(run, s, f));
        held.filter_map(|f| operand.solid_of_face(f)).collect()
    };
    body.solids().map(|(solid, _)| (solid, of(solid))).collect()
}

/// The cells of a run's result that are each one of operand `s`'s.
fn own<T: AtRestPolicy>(run: &SolidRun<T>, s: usize, operand: &crate::Body<T>) -> Own {
    match &run.left {
        RunLeft::Stands(body) if !run.solids[s].is_empty() => Own::of::<T>(body),
        RunLeft::Stands(_) => Own::default(),
        RunLeft::Made(out) => {
            let result: &crate::Body<T> = &out.body;
            let (own, _) = if s == 0 {
                Own::of(operand).through(&out.naming, result, None)
            } else {
                Own::default().through(&out.naming, result, Some(operand))
            };
            own
        }
    }
}

/// **What a run made of each cell of operand `s`**, in the keys of its
/// result; a cell it states nothing of is gone.
///
/// An edge of the result that is no piece of the operand's lies in the faces
/// it borders, and a vertex in the edges it ends, or where none is the
/// operand's in the faces round it: those the run minted there.
fn fates<T: AtRestPolicy>(
    run: &SolidRun<T>,
    s: usize,
    operand: &crate::Body<T>,
) -> BTreeMap<Cell, Fate> {
    let body: &crate::Body<T> = run.left.body();
    let own = own(run, s, operand);
    let mut made: BTreeMap<Cell, (Vec<Cell>, Vec<Cell>)> = BTreeMap::new();
    for (f, _) in body.faces() {
        for of in held(run, s, f) {
            made.entry(Cell::Face(of))
                .or_default()
                .0
                .push(Cell::Face(f));
        }
    }
    let round = |cells: &[HalfEdgeKey]| -> BTreeSet<FaceKey> {
        let faces = cells.iter().filter_map(|&h| body.face_of_half_edge(h));
        faces.flat_map(|f| held(run, s, f)).collect()
    };
    let mut at: BTreeMap<VertexKey, (BTreeSet<EdgeKey>, Vec<HalfEdgeKey>)> = BTreeMap::new();
    for (e, edge) in body.edges() {
        let sides = [edge.he_plus, edge.he_minus];
        let of = own.edge(body, e);
        match of {
            Some(of) => made
                .entry(Cell::Edge(of))
                .or_default()
                .0
                .push(Cell::Edge(e)),
            None => {
                for f in round(&sides) {
                    made.entry(Cell::Face(f)).or_default().1.push(Cell::Edge(e));
                }
            }
        }
        for h in sides {
            if let Some(half) = body.get_half_edge(h) {
                let at = at.entry(half.start).or_default();
                at.0.extend(of);
                at.1.extend(sides);
            }
        }
    }
    for (v, _) in body.vertices() {
        if let Some(&of) = own.vertices.get(&v) {
            made.entry(Cell::Vertex(of))
                .or_default()
                .0
                .push(Cell::Vertex(v));
            continue;
        }
        let Some((edges, sides)) = at.get(&v) else {
            continue;
        };
        let within: Vec<Cell> = if edges.is_empty() {
            round(sides).into_iter().map(Cell::Face).collect()
        } else {
            edges.iter().copied().map(Cell::Edge).collect()
        };
        for of in within {
            made.entry(of).or_default().1.push(Cell::Vertex(v));
        }
    }
    let fate = |(cell, (pieces, minted)): (Cell, (Vec<Cell>, Vec<Cell>))| {
        let whole = minted.is_empty() && (pieces.len() == 1 || matches!(cell, Cell::Vertex(_)));
        let held = whole.then(|| Holders::of(pieces.clone())).flatten();
        let divided = Fate::Divided(Division {
            pieces,
            minted,
            removed: Vec::new(),
        });
        (cell, held.map_or(divided, Fate::Held))
    };
    made.into_iter().map(fate).collect()
}

/// [`fates`] as the made-cell reader takes them, stated of every cell of
/// `part`, the operand's solids the run read: a face of the result that holds
/// another face's area beside is no image of one, since it grew.
fn unmerged<T: AtRestPolicy>(run: &SolidRun<T>, s: usize, part: &crate::Body<T>) -> crate::Lineage {
    let mut fates = fates(run, s, part);
    let alone = |cell: &Cell| match cell {
        Cell::Face(f) => held(run, 0, *f).len() + held(run, 1, *f).len() == 1,
        Cell::Edge(_) | Cell::Vertex(_) => true,
    };
    let cells = part.faces().map(|(f, _)| Cell::Face(f));
    let cells = cells.chain(part.edges().map(|(e, _)| Cell::Edge(e)));
    let cells = cells.chain(part.vertices().map(|(v, _)| Cell::Vertex(v)));
    cells.fold(crate::Lineage::new(), |lineage, cell| {
        let fate = match fates.remove(&cell) {
            Some(Fate::Held(by)) => {
                let by = by.cells().iter().copied().filter(alone);
                Holders::of(by).map_or(Fate::Removed, Fate::Held)
            }
            Some(Fate::Divided(mut d)) => {
                d.pieces.retain(alone);
                Fate::Divided(d)
            }
            Some(Fate::Removed) | None => Fate::Removed,
        };
        lineage
            .with(cell, fate)
            .unwrap_or_else(|e| unreachable!("each cell is stated once: {e:?}"))
    })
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
    let (a, records_a) = sides[0].part(at[0])?;
    let (b, records_b) = sides[1].part(at[1])?;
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
            n += side.len();
        }
        let mut link = Links::new(n);
        let mut unions = Vec::new();
        for (y, b) in sides.iter().enumerate() {
            for (x, a) in sides[..y].iter().enumerate() {
                for i in 0..a.len() {
                    for j in (0..b.len()).filter(|&j| a.reaches(&[i], b, &[j])) {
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
                side.overlap(pair).map_err(|error| {
                    // Two solids of one operand are one group through a solid
                    // of another.
                    let through = (0..n).find(|&k| {
                        link.root(k) == root && !(bases[x]..bases[x] + side.len()).contains(&k)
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
        let n = self.link.len();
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

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: reads solid pairs through SolidPairs,
// no bracket of its own
impl<T: Decide + Bounds + AtRestPolicy> Side<'_, T> {
    /// Refuses the solids at `pair` where they hold material in common.
    ///
    /// # Errors
    ///
    /// [`BooleanError::SolidsOverlap`], holding the refusal of the reading
    /// where it has none.
    fn overlap(&self, pair: [usize; 2]) -> Result<(), BooleanError> {
        let unread = match self.pairs.read(pair)? {
            PairStands::Apart | PairStands::Touching => return Ok(()),
            PairStands::Overlapping => None,
            PairStands::Undecided(why) => Some(why),
        };
        Err(BooleanError::SolidsOverlap {
            operand: self.operand,
            solids: pair.map(|k| self.pairs.solids[k]),
            unread,
        })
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
            Side::<T>::of(operand, body, (strategy, tol)).map_err(|error| Ungrouped {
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
        Side::<F::Scalar>::of(Operand::A, a, (strategy, tol))?,
        Side::<F::Scalar>::of(Operand::B, b, (strategy, tol))?,
    ];
    let mut runs = Runs {
        sides: &sides,
        strategy,
        tol,
        body: crate::Body::new(),
        runs: Vec::new(),
        read: Vec::new(),
    };
    let [side_a, side_b] = &sides;
    let every: Vec<usize> = (0..side_b.len()).collect();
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
            let all: Vec<usize> = (0..side_a.len()).collect();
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
