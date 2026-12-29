//! **`−` and `∩` distribute over `⊔`** (D10 `[operations.operators]`):
//! a `⊔` value is its pieces, so a boolean reading one acts on each
//! piece and assembles what it made, `(p ⊔ q) − t = (p − t) ⊔ (q − t)`
//! and `(p ⊔ q) ∩ t = (p ∩ t) ⊔ (q ∩ t)`. A meeting inside the `⊔` is
//! its own decision and no boolean above it decides it again. The
//! kernel reads such a `⊔` whole too, where its pieces' seat is an area
//! record (`topo::boolean`'s declared wall), so this is a second
//! implementation of the rule, which
//! `work/bypiece/the-editors-distribution-over-a-seat-retires-for-the-kernels-whole-body-boolean.md`
//! retires.
//!
//! Each piece's result keeps that piece's records, and is named as the whole
//! is: every operand by the read the node took it in by, as its value spells
//! it, so a name of a piece's says the piece, and which copy it is on, by the
//! `⊔`'s own key and the instances' marks. What comes in from another operand
//! alone, a tool's wall that stands on several pieces, says the piece by the
//! way to it ([`Operand::ways`], [`names::on_pieces`]), put on once, at the
//! innermost piece. So a piece at any depth has the names that the result has
//! for it, and nothing keys them again on the way up. A
//! piece the boolean empties drops out, and a result with no piece left
//! is the typed empty result. The rows a piece's boolean decided name each
//! operand's cells as the operand spells them, through the read the
//! node took it in by, so the coincidence door reads them where the
//! operand stands. The rows of the census over the pieces name a cell that is
//! kept as its piece's read has it, and one that another operand brought in as
//! the result has it, since no read of a piece holds that one.
//!
//! A `⊔` read as the TOOL of a cut is cut by whole: the kernel reads it
//! as its material, its pieces fused on their seats' records
//! (`crates/topo/README.md`, `[topo.cut-material]`).

use std::collections::BTreeMap;
use std::sync::Arc;

use geom_core::{Decide, Tol};

use super::{BooleanValue, NodeErrorKind, OpOut, OpResult, ValuePayload};
use crate::eval::{Piece, Pieces};
use crate::names::{self, NameTable, PieceStep, PieceWay};
use crate::node::RecipeNodeId;

/// **A boolean's operand, as a distribution reads it**: a body read
/// through a seat, or one piece of one, with its names, records and
/// pieces.
pub(super) struct Operand<T: topo::AtRestPolicy + Decide> {
    /// The node it is read from (error context).
    pub node: RecipeNodeId,
    /// The read it is a body of: the seat's, or the one the `⊔` took the
    /// piece through. What the records of the boolean cite.
    pub read: crate::VarId,
    /// Its body, where the node reads it.
    pub body: crate::eval::Framed<T>,
    /// Its own names, total over `body`.
    pub table: Arc<NameTable>,
    /// What its body carries, as a reader reads it
    /// ([`crate::eval::Carry::kept`]): its records keyed in `body`'s
    /// arena, and the pieces it holds. A unit takes its piece's carry as
    /// the piece holds it.
    pub carry: crate::eval::Carry<T>,
    /// The read the node takes it in through: what its rows name it by, and
    /// what the names of what it brings in are keyed by.
    pub seat: crate::VarId,
    /// How a piece's names nest in the seat's table: each holder and the
    /// piece's read there, outermost first ([`Pieces::spelled`]).
    pub wraps: Vec<(Arc<Pieces<T>>, crate::VarId)>,
    /// The instance a part's piece entered through
    /// ([`crate::eval::Piece::through`]); `None` for a read of this
    /// document.
    pub through: Option<RecipeNodeId>,
    /// Which member of its family it is, where it was read by its index.
    pub member: Option<names::MemberAt>,
    /// The way from the operand to the value whose pieces it is among: its
    /// pieces' ways go on from it.
    pub held_at: PieceWay,
    /// **The ways to it, a piece, from the operand** ([`PieceWay`]): one, or
    /// one for each operand of the intersect that made the piece. None for
    /// the operand whole.
    pub ways: Vec<PieceWay>,
}

impl<T: Decide + topo::AtRestPolicy> Operand<T> {
    /// The body `node` defines, read through `read`.
    pub(super) fn read(
        results: &super::View<'_, T>,
        node: RecipeNodeId,
        read: crate::VarId,
        doc: &crate::doc::Doc<crate::program::ProfileProgram>,
        tol: Tol,
    ) -> Result<Self, NodeErrorKind> {
        let value = super::value_as(results, node, crate::eval::family::BODY)?;
        Ok(Self {
            node,
            read,
            body: super::read_body(results, node)?,
            table: super::read_table(value),
            carry: value.carry.kept(doc, tol),
            seat: read,
            wraps: Vec::new(),
            through: None,
            member: results.picked(node).cloned(),
            held_at: PieceWay::new(),
            ways: Vec::new(),
        })
    }

    /// **Its body, taken** as a door that takes finished bodies takes it
    /// ([`crate::eval::Held::finished`]), in its own frame.
    pub(super) fn taken(&self, tol: Tol) -> Result<Arc<T::Finished>, NodeErrorKind> {
        self.body
            .holding()
            .finished(tol)
            .map_err(NodeErrorKind::unfinished(self.node))
    }

    /// **Its body placed in `into`'s frame** ([`topo::Placed`]): `own`,
    /// its body already taken in its own frame ([`Self::taken`]), under
    /// the motion into `into`, or alone where the two are one frame. The
    /// door it is handed to moves it.
    pub(super) fn placed_in<'a>(
        &self,
        into: &crate::eval::Frame<T>,
        own: &'a Arc<T::Finished>,
    ) -> Result<topo::Placed<'a, T::Finished>, NodeErrorKind> {
        self.body
            .placed_in(into, own)
            .map_err(NodeErrorKind::Motion)
    }

    /// Its names as the seat's table spells them: each holder's
    /// keying, innermost first.
    pub(super) fn spelled(&self) -> Result<Arc<NameTable>, NodeErrorKind> {
        let mut view = Arc::clone(&self.table);
        for (holder, read) in self.wraps.iter().rev() {
            view = holder
                .spelled(*read, &view)
                .map_err(NodeErrorKind::Naming)?;
        }
        Ok(view)
    }

    /// Its pieces, each an operand where it stands: a family piece is
    /// one per member, each its member's names and none of the
    /// family's records (as a union reads a family's members).
    pub(super) fn units(&self) -> Result<Vec<Self>, NodeErrorKind> {
        let Some(pieces) = &self.carry.pieces else {
            return Ok(Vec::new());
        };
        // A piece of what a boolean made says the ways to it from the whole of
        // that, and one of a `⊔`'s is one read on. Either came in through the
        // instances that have marked it since.
        let through = pieces.marks.iter().rev().copied();
        let mut held_at = self.held_at.clone();
        held_at.extend(through.map(PieceStep::Through));
        let on = |way: &[PieceStep]| -> PieceWay { [&held_at, way].concat() };
        let mut units = Vec::with_capacity(pieces.pieces.len());
        for piece in &pieces.pieces {
            let bodies = piece.bodies.clone();
            let mut wraps = self.wraps.clone();
            wraps.push((Arc::clone(pieces), piece.read));
            // Of a family, which member it is, read whole or by its index.
            let ways = |at: Option<&names::MemberAt>| match pieces.by {
                Some(_) => {
                    let member = at.cloned().map(PieceStep::Member);
                    let steps = core::iter::once(PieceStep::Of(piece.read)).chain(member);
                    let way = on(&steps.collect::<PieceWay>());
                    (way.clone(), vec![way])
                }
                None => (
                    held_at.clone(),
                    piece.ways.iter().map(|way| on(way)).collect(),
                ),
            };
            let unit = |body: crate::eval::Framed<T>,
                        table,
                        carry: &crate::eval::Carry<T>,
                        (held_at, ways): (PieceWay, Vec<PieceWay>)| Self {
                node: self.node,
                read: piece.read,
                body,
                table,
                carry: carry.clone(),
                seat: self.seat,
                wraps: wraps.clone(),
                through: piece.through,
                member: self.member.clone(),
                held_at,
                ways,
            };
            // A piece at a place that is ∅ is ∅ under `−` and `∩` alike,
            // so it makes nothing and is no unit.
            if piece.family {
                for (j, body) in bodies.into_iter().enumerate() {
                    let Some(body) = body else { continue };
                    let index = names::narrow(j, names::Numbered::OutputBody)
                        .map_err(NodeErrorKind::Naming)?;
                    let table = piece
                        .table
                        .project(index)
                        .map_err(|dup| NodeErrorKind::Naming(names::NamingError::from(dup)))?;
                    let ways = ways(piece.members.get(j));
                    units.push(unit(body, Arc::new(table), piece.carry.member(j), ways));
                }
            } else {
                let [body] = &bodies[..] else {
                    unreachable!("a piece that is a body holds one place")
                };
                if let Some(body) = body {
                    let table = Arc::clone(&piece.table);
                    let ways = ways(piece.members.first());
                    units.push(unit(body.clone(), table, &piece.carry, ways));
                }
            }
        }
        Ok(units)
    }
}

/// **What a boolean made of one piece of an operand**
/// ([`assembled`]).
pub(super) struct Made<T: topo::AtRestPolicy + Decide> {
    /// The read the piece came through ([`Operand::read`]).
    pub read: crate::VarId,
    /// The instance it came through ([`Operand::through`]).
    pub through: Option<RecipeNodeId>,
    /// The ways to it, from the boolean's value ([`Piece::ways`]).
    pub ways: Vec<PieceWay>,
    /// What the boolean made of it.
    pub out: OpOut<T>,
}

/// One operand of a boolean of an innermost piece, as [`said`] tells it.
pub(super) struct Said {
    /// What the boolean keyed its names by.
    pub key: crate::VarId,
    /// The read it came in through.
    pub read: crate::VarId,
    /// The ways to the piece that it is; none where it is no piece.
    pub ways: Vec<PieceWay>,
}

/// `out`, what the boolean `id` made of one innermost piece, with the names
/// of what each operand brings in alone saying the pieces that the others are
/// ([`names::on_pieces`]).
pub(super) fn said<T: Decide + topo::AtRestPolicy>(
    id: RecipeNodeId,
    operands: &[Said],
    out: OpOut<T>,
) -> OpResult<T> {
    if operands.iter().all(|of| of.ways.is_empty()) {
        return Ok(out);
    }
    let mut on: BTreeMap<crate::VarId, (crate::VarId, Vec<PieceWay>)> = BTreeMap::new();
    for (i, Said { key, read, .. }) in operands.iter().enumerate() {
        let others = operands.iter().enumerate().filter(|&(j, _)| j != i);
        let ways: Vec<_> = others.flat_map(|(_, of)| &of.ways).cloned().collect();
        if !ways.is_empty() || key != read {
            on.entry(*key).or_insert((*read, Vec::new())).1.extend(ways);
        }
    }
    // An empty result has no table.
    let Some(names) = out.outputs.first() else {
        return Ok(out);
    };
    let table = names::on_pieces(id, &on, &names.shared_table()).map_err(NodeErrorKind::Naming)?;
    // The groups are of the table before it, and no assembly keeps them.
    Ok(out.renamed(Arc::new(table)))
}

/// **What a boolean made of each piece, assembled** (`id`'s output):
/// each non-empty result grafted beside the others as a piece keyed by
/// the read its piece came through, with that result's names, rows and
/// records. A record a piece's result holds cites, at this value, what
/// it cited there: its rows renumbered onto the assembled rows and its
/// inputs onto the assembled inputs ([`crate::eval::Citing::Each`]). A
/// touch the door's census records between two pieces cites the
/// census's row, which the value lists after every piece's rows. A
/// piece that is itself an assembly of pieces this door cut lists its
/// own census's rows among its rows, so they are renumbered with them.
/// Nothing left is the typed empty result.
pub(super) fn assembled<T: Decide + topo::AtRestPolicy>(
    id: RecipeNodeId,
    outs: Vec<Made<T>>,
    tol: Tol,
) -> OpResult<T> {
    let mut fused = topo::Assembling::new();
    // Computed in its first result's frame
    // ([`crate::eval::Framed::computing_among`]), each grafted into it
    // through its own placement ([`crate::eval::Framed::graft_into`]).
    let frame = crate::eval::Framed::computing_among(
        outs.iter()
            .filter_map(|made| made.out.payload.one_body().flatten()),
    )
    .map_or(crate::eval::Frame::Own, |first| first.frame().clone());
    let mut named: Vec<crate::names::AssembledMember> = Vec::new();
    let mut pieces: Vec<Piece<T>> = Vec::new();
    let mut coincidences: Vec<crate::coincide::NamedCoincidence> = Vec::new();
    let mut citing: Vec<crate::coincide::CitedInput> = Vec::new();
    // The read each piece, one arrival of the graft, came by.
    let mut arrived: Vec<crate::coincide::CitedInput> = Vec::new();
    // What each record the pieces carry in cites, in the graft's order.
    let mut cites: Vec<topo::Cites> = Vec::new();
    let mut kinds = Vec::new();
    let mut parts = 0;
    let outs: Vec<_> = outs
        .into_iter()
        .filter(|made| !matches!(made.out.payload, ValuePayload::Boolean(BooleanValue::Empty)))
        .collect();
    for made in outs {
        let Made {
            read,
            through,
            ways,
            out,
        } = made;
        let (body, kind) = match &out.payload {
            ValuePayload::Boolean(BooleanValue::Body { body, kind }) => (body.clone(), *kind),
            ValuePayload::Body(body) => (body.clone(), topo::BooleanResultKind::OperandA),
            _ => unreachable!("a boolean of one piece makes a body or nothing"),
        };
        // The piece is a body this node built, which no operand names.
        let keys = crate::eval::Framed::graft_into(&frame, &mut fused, &body, tol)
            .map_err(|e| e.refused(crate::eval::site::Side::<T>::Built))?;
        // What each of the piece's records cites, in this value's terms:
        // its own inputs at their places in the assembled list, its own
        // rows after the rows of the pieces before it.
        let base = coincidences.len();
        let inputs: Vec<u32> = out
            .carry
            .cited_inputs
            .iter()
            .map(|input| {
                let at = citing.iter().position(|c| c == input).unwrap_or_else(|| {
                    citing.push(input.clone());
                    citing.len() - 1
                });
                names::narrow(at, names::Numbered::InputPosition).map_err(NodeErrorKind::Naming)
            })
            .collect::<Result<_, _>>()?;
        let rows = (base..base + out.coincidences.len())
            .map(|row| names::narrow(row, names::Numbered::Row))
            .collect::<Result<Vec<u32>, _>>()
            .map_err(NodeErrorKind::Naming)?;
        let recited = out
            .carry
            .contacts(body.holding().records())
            .into_owned()
            .recited(|b| match b {
                topo::Backing::Decided(k) => vec![topo::Backing::Decided(
                    rows.get(k as usize).copied().unwrap_or_else(|| {
                        unreachable!(
                            "a piece's record cites its row {k}, though it lists {}",
                            rows.len()
                        )
                    }),
                )],
                topo::Backing::Carried { input, record } => vec![topo::Backing::Carried {
                    input: inputs.get(input as usize).copied().unwrap_or_else(|| {
                        unreachable!(
                            "a piece's record cites its input {input}, which its boolean does \
                             not publish"
                        )
                    }),
                    record,
                }],
            })
            .unwrap_or_else(|k| unreachable!("record {k} cites nothing once renumbered"));
        cites.extend(recited.cites().cloned());
        coincidences.extend(out.coincidences.iter().cloned());
        let table = out
            .outputs
            .first()
            .map_or_else(names::empty, super::super::OutputNames::shared_table);
        parts += out.carry.parts;
        kinds.push(kind);
        pieces.push(Piece {
            read,
            through,
            ways: ways.into(),
            bodies: vec![Some(body)],
            family: false,
            members: Vec::new(),
            table: Arc::clone(&table),
            carry: out.carry.clone(),
        });
        arrived.push(crate::coincide::CitedInput::Read(read));
        named.push((read, table, vec![Some(keys)]));
    }
    let kind = match kinds.as_slice() {
        [] => return Ok(OpOut::empty()),
        [one] => *one,
        _ => topo::BooleanResultKind::Assembly,
    };
    let fused = fused.close();
    let table =
        names::name_assemble(id, false, &named, fused.body()).map_err(NodeErrorKind::Naming)?;
    let arrivals = super::Arrivals::of(&fused, &arrived);
    let fused = T::finish_assembled(fused, tol)
        .map_err(|findings| NodeErrorKind::NotFinished { findings })?;
    let topo::Censused {
        body: fused,
        rows,
        findings,
    } = fused;
    // The records the census minted follow the carried ones on the
    // body, each citing its census row, which the value lists after
    // every piece's.
    let first = coincidences.len();
    for minted in topo::FinishedBody::records(&fused)
        .cites()
        .skip(cites.len())
    {
        let recited = minted.try_map(|b| match b {
            topo::Backing::Decided(k) if (k as usize) < rows.len() => {
                names::narrow(first + k as usize, names::Numbered::Row)
                    .map(|k| [topo::Backing::Decided(k)])
                    .map_err(NodeErrorKind::Naming)
            }
            topo::Backing::Decided(k) => unreachable!(
                "a record this door's census minted cites its row {k}, though the census \
                 returns {}",
                rows.len()
            ),
            topo::Backing::Carried { .. } => {
                unreachable!("a record the census minted cites its own row")
            }
        })?;
        cites.push(recited.unwrap_or_else(|| unreachable!("a renumbered citation names a row")));
    }
    let (census_rows, reads) = arrivals.named(&fused, &table, rows);
    coincidences.extend(census_rows.iter().map(|row| row.row.clone()));
    let fused = Arc::new(fused);
    let pieces = Arc::new(Pieces {
        by: None,
        marks: Vec::new(),
        pieces,
    });
    // What it made is the `⊔` of what each piece's boolean made, so the
    // census of that `⊔` runs at this door, over the pieces made here
    // ([`crate::product::Census`]).
    let census = Some(Arc::new(crate::product::Census::new(
        id,
        Arc::clone(&pieces),
        Some(crate::product::Decided::new(
            Arc::clone(&fused),
            (census_rows, reads),
            findings,
        )),
    )));
    Ok(OpOut::plain(
        ValuePayload::Boolean(BooleanValue::Body {
            body: crate::eval::Framed::in_frame(fused, frame),
            kind,
        }),
        table,
    )
    .carrying(crate::eval::Carry {
        parts,
        pieces: Some(pieces),
        census,
        censused: true,
        citing: crate::eval::Citing::Each(cites.into()),
        cited_inputs: citing.into(),
        findings: Arc::default(),
        members: None,
    })
    .with_coincidences(coincidences))
}
