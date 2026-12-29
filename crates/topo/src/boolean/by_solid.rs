//! **A Boolean that acts on an assembly piece by piece**
//! ([`boolean_by_solid`]; `docs/DESIGN.md`, `[operations.operators]`):
//! `(p ⊔ q) − t` is `(p − t) ⊔ (q − t)`, the same for `∩` in either
//! operand, and a `∪` joins `t` to the pieces it fuses with and leaves the
//! others standing.
//!
//! `crates/topo/README.md`, `[topo.by-solid]`, is the rule: what is one run,
//! what each carries, and who reads a touch between two. Here is how each is
//! met:
//!
//! - **A run** is the pair Boolean ([`super::ops::pair_run`]) over solids
//!   carved out of the operands under their own keys, with their records
//!   numbered as the operand numbers them. So its naming, its rows and its
//!   holdings are about the operands as the caller holds them.
//! - **Which solids run alone** is read at rest ([`SolidPairs::at_rest`]). A
//!   solid that runs alone is right whether it overlaps another or not, so a
//!   pair that no reading decides needs no decision.
//! - **A record between solids of two runs** is carried by the one carry of
//!   records ([`crate::contact_records::landings`]), through what each run made
//!   of the record's two cells ([`BooleanBody::lineage`]).
//! - **A pair of cells that no one operand holds**, of two runs, is read by the
//!   gate that every door has for what it made
//!   ([`crate::AtRestPolicy::finish_made`]). An overlap there is the operand's
//!   own and says nothing new: a run adds material to a solid only where a
//!   union joins the other operand's to it.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Band, Bounds, Decide, Tol};

use super::lineage::{every_cell, stated};
use super::solid_pairs::{Links, PairStands, SolidPairs};
use super::{
    BooleanBody, BooleanError, BooleanInputs, BooleanOp, BooleanResult, Cell, Cited, Cites,
    Contact, ContactRecords, Operand, OperandRecords, SweepStrategy,
};
use crate::lineage::{Division, Fate, Holders};
use crate::made::MadeCells;
use crate::props::AtRestPolicy;
use crate::{Backing, CarryRefusal, Lineage, SolidKey};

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
    /// The touches between two runs' results that the assembly decided: of two
    /// cells that no one operand holds as they stand.
    pub rows: Vec<crate::OwnRow>,
    /// The pairs of such cells that it could not read. None refuses.
    pub unread: Vec<crate::ValidationError>,
    /// **Of each operand, A's and B's, which solids each solid of the assembly
    /// comes from** ([`SolidFrom`]).
    pub from: [BTreeMap<SolidKey, SolidFrom>; 2],
}

/// **The solids of an operand that a solid of the assembly comes from.**
///
/// - A solid that a cut left is a part of one solid of the target, and comes
///   from those solids of the tool that left it a wall.
/// - One that a meet left is a part of one solid of each operand.
/// - One of a union comes from every solid that it joins, one that it holds
///   inside it too, or is a solid of one operand that stands.
///
/// So both sets are empty only of a tool that left no wall, or of the operand
/// that a standing solid is not of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SolidFrom {
    /// Those it comes from.
    pub solids: BTreeSet<SolidKey>,
    /// Those it may come from: no face tells, and no point that was asked was
    /// decided. Of a cut or a meet it is one of these.
    pub undecided: BTreeSet<SolidKey>,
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
    Stands {
        /// The operand.
        operand: Operand,
        /// The solids.
        body: T::Finished,
    },
}

impl<T: AtRestPolicy> RunLeft<T> {
    /// The body.
    pub fn body(&self) -> &T::Finished {
        match self {
            Self::Made(out) => &out.body,
            Self::Stands { body, .. } => body,
        }
    }
}

impl<T: AtRestPolicy> SolidRun<T> {
    /// The coincidences it decided, which its records cite.
    pub fn rows(&self) -> &[crate::Coincidence] {
        match &self.left {
            RunLeft::Made(out) => &out.coincidences,
            RunLeft::Stands { .. } => &[],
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
    /// common; none of an operand that is read as one material.
    loose: Vec<[usize; 2]>,
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the solids' certified boxes pick
// which pairs a run is made of, and a pair they cannot part is run; no bracket decides
impl<'b, T: Decide + Bounds + AtRestPolicy> Side<'b, T> {
    fn of(
        operand: Operand,
        (body, one_material): (&'b T::Finished, bool),
        (strategy, tol): (SweepStrategy, Tol),
    ) -> Result<Self, BooleanError> {
        let records = crate::FinishedBody::records(body).carried();
        super::validate_carried(body, &records, operand)?;
        let pairs = SolidPairs::of(body, &records, strategy, tol)?;
        let pieces = if one_material { 0 } else { pairs.solids.len() };
        let every = (0..pieces).flat_map(|j| (0..j).map(move |i| [i, j]));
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

    /// The operand.
    fn body(&self) -> &'b crate::Body<T> {
        self.pairs.body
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

    /// Refuses the solids at `pair` where they hold material in common.
    ///
    /// # Errors
    ///
    /// [`BooleanError::SolidsOverlap`], holding the refusal of the reading
    /// where it has none.
    fn refuse_overlap(&self, pair: [usize; 2]) -> Result<(), BooleanError> {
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

/// The runs of one call, collected.
struct Runs<'s, 'b, T: AtRestPolicy> {
    sides: &'s [Side<'b, T>; 2],
    strategy: SweepStrategy,
    tol: Tol,
    body: crate::Body<T>,
    runs: Vec<Kept<T>>,
}

/// A run that left something, with the solids it read by their places.
struct Kept<T: AtRestPolicy> {
    run: SolidRun<T>,
    at: [Vec<usize>; 2],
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
        self.runs.push(Kept {
            run: SolidRun {
                solids: [self.sides[0].keys(at[0]), self.sides[1].keys(at[1])],
                left,
                keys,
            },
            at: at.map(<[usize]>::to_vec),
        });
        Ok(())
    }

    fn keep_made(&mut self, at: [&[usize]; 2], made: BooleanResult<T>) -> Result<(), BooleanError> {
        match made {
            BooleanResult::Empty => Ok(()),
            BooleanResult::Body(out) => self.keep(at, RunLeft::Made(Box::new(out))),
        }
    }

    /// The solids of `operand` at `at`, which no solid of the other reaches.
    fn keep_standing(&mut self, operand: Operand, at: &[usize]) -> Result<(), BooleanError> {
        let (body, _) = self.sides[operand.index()].part(at)?;
        let body = body.into_owned();
        let mut read: [&[usize]; 2] = [&[], &[]];
        read[operand.index()] = at;
        self.keep(read, RunLeft::Stands { operand, body })
    }

    /// The records within each run's result, about the assembly: a decision
    /// numbered after every run's before it, and a record of solids that stand
    /// the operand's own.
    fn records_within(&self) -> Result<ContactRecords, BooleanError> {
        let mut all = ContactRecords::default();
        let mut before = 0;
        for Kept { run, at } in &self.runs {
            let unheld = || BooleanError::JoinDesync {
                what: "a record of a run's result names no two cells of the assembly",
            };
            let standing;
            let records = match &run.left {
                RunLeft::Made(out) => out.contacts(),
                RunLeft::Stands { operand, body } => {
                    let pairs = &self.sides[operand.index()].pairs;
                    let own = pairs.records_of(&at[operand.index()]);
                    standing = own.records(body, operand.input()).map_err(|_| unheld())?;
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
            before += crate::coincidence::index(run.rows().len());
        }
        Ok(all)
    }

    /// The operands that `op` reads piece by piece: both, but for a cut's tool.
    fn pieces(&self, op: BooleanOp) -> impl Iterator<Item = usize> + use<T> {
        0..if op == BooleanOp::Subtract { 1 } else { 2 }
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
        op: BooleanOp,
        made: &[[Lineage; 2]],
        records: &mut ContactRecords,
    ) -> Result<(), BooleanError> {
        let band = Band::linear(self.tol)?;
        let mut confirms = crate::contact_records::Confirms::new(1);
        for (s, side) in self.pieces(op).map(|s| (s, &self.sides[s])) {
            for row in side.pairs.records.rows() {
                let cells = row.contact.cells();
                let of = |cell| {
                    let solid = crate::census_cell_solid(side.pairs.body, cell);
                    side.pairs.solids.iter().position(|&k| Some(k) == solid)
                };
                let [Some(x), Some(y)] = cells.map(of) else {
                    continue;
                };
                let reading = |k: usize| {
                    (0..self.runs.len()).filter(move |&r| self.runs[r].at[s].contains(&k))
                };
                let runs = reading(x).flat_map(|p| reading(y).map(move |q| [p, q]));
                for at in runs.filter(|[p, q]| p != q) {
                    let lineage = [0, 1].into_iter().fold(Lineage::new(), |lineage, i| {
                        let (made, keys) = (&made[at[i]][s], &self.runs[at[i]].run.keys);
                        let grown = made.grown().filter_map(|c| in_assembly(keys, c));
                        let fate = moved_to(&made.fate(cells[i]), keys);
                        stated(lineage.with_grown(grown), cells[i], fate)
                    });
                    let landed = crate::contact_records::landings(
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

    /// Reviewer's probe: what the records of an operand land on by the stated
    /// lineage, against what the run's own ledger carried.
    fn review_diff(&self, op: BooleanOp, made: &[[Lineage; 2]]) {
        let Ok(band) = Band::linear(self.tol) else { return };
        for (Kept { run, at }, made) in self.runs.iter().zip(made) {
            let RunLeft::Made(out) = &run.left else { continue };
            for s in self.pieces(op) {
                let side = &self.sides[s];
                for row in side.pairs.records.rows() {
                    let cells = row.contact.cells();
                    let inside = cells.iter().all(|&c| {
                        let of = crate::census_cell_solid(side.pairs.body, c);
                        at[s].iter().any(|&k| Some(side.pairs.solids[k]) == of)
                    });
                    if !inside {
                        continue;
                    }
                    let lineage = made[s].clone().glued();
                    let mut confirms = crate::contact_records::Confirms::new(1);
                    let result: &crate::Body<T> = &out.body;
                    let landed = crate::contact_records::landings(
                        &[cells], &lineage, (&[result], None), &mut confirms, band, T::region_lane(),
                    );
                    let sorted = |c: Contact| { let mut c = c.cells(); c.sort(); c };
                    let mine: Result<BTreeSet<[Cell; 2]>, _> =
                        landed.map(|l| l.into_iter().map(|l| sorted(l.pair)).collect());
                    let of_it = Backing::Carried { input: side.operand.input(), record: row.record };
                    let theirs: BTreeSet<[Cell; 2]> = out.contacts().rows().iter()
                        .filter(|r| r.cites.iter().any(|b| b == of_it))
                        .map(|r| sorted(r.record)).collect();
                    match mine {
                        Ok(mine) if mine == theirs => println!("DIFF same {}", mine.len()),
                        Err(CarryRefusal::Stale { .. }) if theirs.is_empty() => println!("DIFF same stale"),
                        Ok(mine) if mine.is_superset(&theirs) => {
                            let more = mine.difference(&theirs).map(|c| {
                                let row = out.contacts().rows().iter().find(|r| sorted(r.record) == *c);
                                let say = |c: Cell| match c {
                                    Cell::Vertex(v) => format!("{:?}", result.get_vertex(v).and_then(|v| result.get_point(v.point))),
                                    Cell::Edge(e) => format!("{:?}", result.edge_vertices(e).map(|(x, y)| [x, y].map(|v| result.get_vertex(v).and_then(|v| result.get_point(v.point)).copied()))),
                                    Cell::Face(_) => String::new(),
                                };
                                (c.map(say), row.map(|r| r.cites.iter().collect::<Vec<_>>()))
                            });
                            let more: Vec<_> = more.collect();
                            println!("DIFF more of {} than {}: {more:?}", mine.len(), theirs.len());
                        }
                        mine => println!("DIFF {op:?} {:?} of {cells:?}: by lineage {mine:?}, by ledger {theirs:?}; fates {:?} {:?}",
                            side.operand, lineage.fate(cells[0]), lineage.fate(cells[1])),
                    }
                }
            }
        }
    }

    /// The runs of `op`, assembled.
    fn assembled(mut self, op: BooleanOp) -> Result<SolidRuns<T>, BooleanError> {
        if self.runs.is_empty() {
            return Ok(SolidRuns {
                runs: Vec::new(),
                assembled: None,
                rows: Vec::new(),
                unread: Vec::new(),
                from: Default::default(),
            });
        }
        let made: Vec<[Lineage; 2]> = (self.runs.iter())
            .map(|Kept { run, .. }| Operand::BOTH.map(|x| self.lineage(run, x)))
            .collect();
        if std::env::var_os("C_DIFF").is_some() {
            self.review_diff(op, &made);
        }
        let mut records = self.records_within()?;
        self.carry_between(op, &made, &mut records)?;
        let mut from: [BTreeMap<SolidKey, SolidFrom>; 2] = Default::default();
        let mut carried: BTreeMap<Cell, crate::made::CarriedFrom> = BTreeMap::new();
        for (Kept { run, .. }, made) in self.runs.iter().zip(&made) {
            for operand in Operand::BOTH {
                let s = operand.index();
                from[s].extend(self.from(op, run, operand)?);
                if run.solids[s].is_empty()
                    || !(self.pieces(op).any(|of| of == s) || crate::review_fault(4))
                {
                    continue;
                }
                let made = MadeCells::of(self.sides[s].body(), &made[s], run.left.body());
                for cell in made.carried().filter_map(|c| in_assembly(&run.keys, c)) {
                    carried.entry(cell).or_default()[s] = true;
                }
            }
        }
        let rows_before = self.runs.iter().map(|of| of.run.rows().len()).sum();
        let several = self.runs.len() > 1;
        let solids = self.runs.iter().map(|of| of.run.keys.solids().to_vec());
        let made = crate::Made {
            cells: several.then(|| MadeCells::of_runs(carried, solids)),
            rows_before: crate::coincidence::index(rows_before),
            added: match op {
                BooleanOp::Subtract | BooleanOp::Intersect => crate::AddedMaterial::Nothing,
                // A solid that the other operand's overlaps is one with it, so
                // what a union adds to a solid reaches no other that stands.
                BooleanOp::Union => crate::AddedMaterial::Reaching {
                    overlaps: Vec::new(),
                    undecided: Vec::new(),
                },
            },
        };
        let body = core::mem::take(&mut self.body);
        let finished = T::finish_made(crate::Built::of(body).recording(records), &made, self.tol)
            .map_err(BooleanError::result_refused)?;
        Ok(SolidRuns {
            runs: self.runs.into_iter().map(|of| of.run).collect(),
            assembled: Some(finished.body),
            rows: finished.read.rows,
            unread: if crate::review_fault(8) { Vec::new() } else { finished.read.unread },
            from,
        })
    }

    /// What `run` made of each cell of `operand`, in the keys of its result.
    fn lineage(&self, run: &SolidRun<T>, operand: Operand) -> Lineage {
        let body = self.sides[operand.index()].body();
        match &run.left {
            RunLeft::Made(out) => out.lineage(operand, body),
            RunLeft::Stands {
                operand: of,
                body: left,
            } => every_cell(body)
                .filter(|cell| *of != operand || !cell.held_by(left))
                .fold(Lineage::new(), |all, cell| stated(all, cell, Fate::Removed)),
        }
    }

    /// Which solids of `operand` each solid of `run`'s result comes from, by
    /// the assembly's key for it ([`SolidRuns::from`]).
    fn from(
        &self,
        op: BooleanOp,
        run: &SolidRun<T>,
        operand: Operand,
    ) -> Result<BTreeMap<SolidKey, SolidFrom>, BooleanError> {
        let side = &self.sides[operand.index()];
        let result: &crate::Body<T> = run.left.body();
        let read = &run.solids[operand.index()];
        let mut from: Vec<(SolidKey, SolidFrom)> = Vec::new();
        for (solid, _) in result.solids() {
            let faces = result.faces_of_solid(solid).unwrap_or_default();
            let held = |f| match &run.left {
                RunLeft::Made(out) => out.held(operand, f),
                RunLeft::Stands { operand: of, .. } => {
                    (*of == operand).then_some(f).into_iter().collect()
                }
            };
            let solids = faces.into_iter().flat_map(held);
            let solids = solids.filter_map(|f| side.body().solid_of_face(f));
            let told = SolidFrom {
                solids: solids.collect(),
                undecided: BTreeSet::new(),
            };
            from.push((solid, told));
        }
        let band = Band::linear(self.tol)?;
        match op {
            BooleanOp::Subtract if operand == Operand::B => {}
            // Each is a part of one solid that the run read, and one no face
            // tells of lies inside it.
            BooleanOp::Subtract | BooleanOp::Intersect => {
                for (solid, from) in from.iter_mut().filter(|(_, from)| from.solids.is_empty()) {
                    match holder((result, *solid), (side.body(), read), (band, self.tol)) {
                        Some(k) => from.solids.extend([k]),
                        None if crate::review_fault(11) => {}
                        None => from.undecided.extend(read),
                    }
                }
            }
            // One that the run read and no face tells of lies inside what the
            // run left.
            BooleanOp::Union => {
                let told: BTreeSet<SolidKey> = from
                    .iter()
                    .flat_map(|(_, from)| &from.solids)
                    .copied()
                    .collect();
                let left: Vec<SolidKey> = from.iter().map(|(solid, _)| *solid).collect();
                for &k in read.iter().filter(|k| !told.contains(k)) {
                    match holder((side.body(), k), (result, &left), (band, self.tol)) {
                        Some(within) => (from.iter_mut())
                            .filter(|(solid, _)| *solid == within)
                            .for_each(|(_, from)| from.solids.extend([k])),
                        None => from
                            .iter_mut()
                            .for_each(|(_, from)| from.undecided.extend([k])),
                    }
                }
            }
        }
        let keys = run.keys.solids().iter().copied();
        Ok(keys.zip(from.into_iter().map(|(_, from)| from)).collect())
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
            minted: if crate::review_fault(7) { Vec::new() } else { all(&d.minted) },
            removed: Vec::new(),
        }),
        Fate::Removed => Fate::Removed,
    }
}

/// **Which of `among`, solids of one body, holds the `solid` of another**, one
/// of them known to: the only one there is, or the one whose material a vertex
/// of `solid` is in. `None` where no vertex of it is decided to be in one.
fn holder<T: Decide + AtRestPolicy>(
    (body, solid): (&crate::Body<T>, SolidKey),
    (of, among): (&crate::Body<T>, &[SolidKey]),
    (band, tol): (Band, Tol),
) -> Option<SolidKey> {
    if let [only, ..] = among && (among.len() == 1 || crate::review_fault(1)) {
        return Some(*only);
    }
    let of_it = |v| crate::census_cell_solid(body, Cell::Vertex(v)) == Some(solid);
    let mut vertices = body.vertices().filter(|&(v, _)| of_it(v));
    let holders: Vec<_> = (among.iter())
        .filter_map(|&k| Some((k, crate::SolidFaces::of(of, k).ok()?)))
        .collect();
    vertices.find_map(|(_, vertex)| {
        let q = *body.get_point(vertex.point)?;
        holders.iter().find_map(|(k, faces)| {
            let read = crate::point_in_solid_faces(faces, q, band, tol);
            matches!(read, Ok(crate::SolidContainment::In)).then_some(*k)
        })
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
///
/// A solid that lies inside every solid it is so joined to, of two or more,
/// adds nothing to any, and makes no two of them one: it is of the group of
/// each ([`Self::within`]).
struct Groups<T: AtRestPolicy> {
    /// How many solids operand A has: B's come after them in the list of both.
    base: usize,
    link: Links,
    /// The solids that lie inside several, each with those.
    within: BTreeMap<usize, Vec<usize>>,
    /// The unions that joined two solids, by their two places.
    unions: BTreeMap<[usize; 2], BooleanResult<T>>,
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
    fn of(
        sides @ [a, b]: &[Side<'_, T>; 2],
        how: (SweepStrategy, Tol),
    ) -> Result<Self, BooleanError> {
        let base = a.len();
        let mut unions = BTreeMap::new();
        // Each solid with those it is joined to, and whether it adds nothing
        // to that one.
        let mut joined: BTreeMap<usize, Vec<(usize, bool)>> = BTreeMap::new();
        for i in 0..a.len() {
            for j in (0..b.len()).filter(|&j| a.reaches(&[i], b, &[j])) {
                let united = run_of(BooleanOp::Union, [a, b], [&[i], &[j]], how)?;
                let BooleanResult::Body(out) = &united else {
                    continue;
                };
                if out.body.solids().nth(1).is_some() {
                    continue;
                }
                let is = |side: &Side<'_, T>, k: usize| {
                    out.is_all_of(side.operand, side.body(), side.pairs.solids[k])
                };
                joined.entry(i).or_default().push((base + j, is(b, j)));
                joined.entry(base + j).or_default().push((i, is(a, i)));
                unions.insert([i, base + j], united);
            }
        }
        let mut within: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (&k, to) in &joined {
            // One that another lies inside takes no part in that other's group
            // if it is itself told by its own.
            let others = to.iter().filter(|(of, _)| !within.contains_key(of));
            let others: Vec<_> = others.copied().collect();
            if others.len() > 1 && others.iter().all(|&(_, inside)| inside) {
                within.insert(k, others.into_iter().map(|(of, _)| of).collect());
            }
        }
        let mut link = Links::new(base + b.len());
        for (&k, to) in &joined {
            for &(of, _) in to {
                if !within.contains_key(&k) && (!within.contains_key(&of) || crate::review_fault(5)) {
                    link.join(k, of);
                }
            }
        }
        let groups = Self {
            base,
            link,
            within,
            unions,
        };
        for (side, from) in sides.iter().zip([0, base]) {
            for &pair in &side.loose {
                let [x, y] = pair.map(|k| groups.of_solid(from + k));
                if x.iter().any(|root| y.contains(root)) {
                    side.refuse_overlap(pair)?;
                }
            }
        }
        Ok(groups)
    }

    /// The groups that the solid at `k` is of, each by its root.
    fn of_solid(&self, k: usize) -> Vec<usize> {
        let of = self
            .within
            .get(&k)
            .map_or(core::slice::from_ref(&k), |of| of);
        of.iter().map(|&k| self.link.root(k)).collect()
    }

    /// Each group's places in each operand, in the order of its first.
    fn pairs(&self) -> Vec<[Vec<usize>; 2]> {
        let n = self.link.len();
        let m = self.base;
        (0..n)
            .filter(|&k| self.link.root(k) == k && !self.within.contains_key(&k))
            .map(|root| {
                let of = |base: usize, end: usize| {
                    let of = (base..end).filter(|&k| self.of_solid(k).contains(&root));
                    of.map(|k| k - base).collect()
                };
                [of(0, m), of(m, n)]
            })
            .collect()
    }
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
    let how = (strategy, tol);
    let material = op == BooleanOp::Subtract;
    let sides = [
        Side::<F::Scalar>::of(Operand::A, (a, false), how)?,
        Side::<F::Scalar>::of(Operand::B, (b, material), how)?,
    ];
    let mut runs = Runs {
        sides: &sides,
        strategy,
        tol,
        body: crate::Body::new(),
        runs: Vec::new(),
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
                    runs.keep_standing(Operand::A, &unit)?;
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
            let mut groups = Groups::of(&sides, (strategy, tol))?;
            let base = groups.base;
            for [in_a, in_b] in groups.pairs() {
                match (&in_a[..], &in_b[..]) {
                    (standing, []) => runs.keep_standing(Operand::A, standing)?,
                    ([], standing) => runs.keep_standing(Operand::B, standing)?,
                    (&[i], &[j]) => {
                        let made = groups.unions.remove(&[i, base + j]);
                        let made = made.unwrap_or_else(|| {
                            unreachable!("two solids are one group by their own union alone")
                        });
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
    runs.assembled(op)
}
