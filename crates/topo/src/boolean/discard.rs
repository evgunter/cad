//! **The discarded faces of a boolean** ([`DiscardRow`],
//! `BooleanNaming::discards`): every face an operand loses to the
//! result, with the kept faces it bordered, except a dropped coincident
//! face a containment fallback could not divide
//! (`BooleanNaming::uncut`).
//!
//! The naming layer names a face the result holds as several pieces by
//! the walls between them (N2's `Borders`), and those walls stand where
//! a part of the operand face was discarded. That part is gone from the
//! result, and the carve that drops it drops its edges' split lineage
//! with it, so the fact is recorded here, while the operand still holds
//! it. A row reads topology: which faces a discarded face meets across
//! which edges, a one-sided chord along a kept edge among them
//! ([`ChordsAcross`]). A cut whose tool's solids it unites first records
//! what that union lost beside its rows ([`LostRegions::fused`]).
//!
//! The region itself is kept beside the row ([`LostRegion`]), in the
//! operand's clone, where it still stands: how two lost regions meet, and
//! how far a stretch of one runs, is read there and not rebuilt from what
//! the later stages made of its edges.
//!
//! Both paths record them: the section path (`finish`), and the
//! containment fallback, which keeps or drops whole shells and records
//! every face of a dropped one, except those it leaves uncut, once it
//! has cut its dropped coincident faces (`ops::fallback_fates`). Such a
//! face borders no kept face of its own operand, so its stretches are
//! read through substituted fragments alone.

use std::collections::BTreeMap;
use std::sync::Arc;

use geom_core::Band;

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use crate::live::FaceView;

use super::holdings::{Held, Holdings};
use super::overlap::{CarrierRegion, HeldPart, RegionCell};
use super::{BooleanError, BooleanOp, LostParts, MemberFace, Operand};

/// **A region with the body it stands in.** A boolean's lost region is one, a
/// discard row's ([`LostRegions::of`]): the discarded face in its operand's clone
/// as the cuts left it, before any discard, zip, merge or join; or, where the
/// result parted a face along an edge lying in it, that edge as the parting left
/// it. A member's own face is one too, where the part of a lost region that it
/// holds is asked ([`super::HeldPart`]).
#[derive(Clone, Debug)]
pub struct LostRegion<T: geom_core::Real> {
    body: Arc<Body<T>>,
    cell: RegionCell,
    turned: bool,
}

impl<T: geom_core::Real> LostRegion<T> {
    /// The body it stands in, whose keys each stretch's own edge is in
    /// ([`LostStretch::edge`]).
    #[must_use]
    pub fn body(&self) -> &Body<T> {
        &self.body
    }

    /// The region, as the door that says how two meet reads it
    /// ([`super::region_meeting`]), in the sense the result holds its operand's
    /// faces in.
    #[must_use]
    pub fn region(&self) -> CarrierRegion<'_, T> {
        CarrierRegion::new(&self.body, self.cell, self.turned)
    }

    /// `cell` of `body`, read turned where `turned`: a region of its own, or a
    /// member's face that one is asked against ([`super::HeldPart::of`]).
    pub(super) const fn standing(body: Arc<Body<T>>, cell: RegionCell, turned: bool) -> Self {
        Self { body, cell, turned }
    }
}

/// **The regions a boolean lost** (`BooleanBody::lost`): the bodies they
/// stand in. A discard row names its own region there
/// ([`DiscardRow::region`]), so a region is read by its row
/// ([`Self::of`]) and by no place in a list.
#[derive(Clone, Debug)]
pub struct LostRegions<T: geom_core::Real> {
    /// Each operand's clone as the cuts left it, A's then B's, with whether
    /// the result holds its faces turned, where a row lost a face of it.
    operands: [Option<(Arc<Body<T>>, bool)>; 2],
    /// The result as the parting left it, where a row lost a line of it.
    parted: Option<Arc<Body<T>>>,
    /// The folds that fused a cut's tool ([`Self::fused`]).
    fused: Arc<[ToolFold<T>]>,
    /// Per discard row that several operand faces hold between them, the
    /// part each holds.
    held: BTreeMap<usize, LostParts<T>>,
}

/// **The fold that fused solids of a cut's tool into one**
/// (`crates/topo/README.md`, `[topo.cut-material]`), as the cut's result
/// states it: what each step of it lost, and which of the tool's edges, as
/// the cut's naming spells them, each edge it ended with is.
#[derive(Debug)]
pub struct ToolFold<T: geom_core::Real> {
    /// Its steps, in order; at least one.
    pub steps: Vec<ToolStep<T>>,
    /// Each edge of the last step's body, with its key as operand B of the
    /// cut's naming: the source column of
    /// `BooleanNaming::graft_edges`, and what `BooleanNaming::operand_edge`
    /// reads.
    pub edges: Vec<(EdgeKey, EdgeKey)>,
    /// Each vertex of the last step's body, with what it is of the tool.
    pub vertices: Vec<(VertexKey, ToolVertex)>,
}

/// What a vertex of the material a cut read its tool as is of the tool, by
/// its key as operand B of the cut's naming. A key of that naming does not
/// say which of the two it is, so it is read here first and only then of
/// the tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ToolVertex {
    /// This vertex of the tool.
    Own(VertexKey),
    /// None of the tool's: the fusing made it. The tool holds no vertex of
    /// this key.
    Made(VertexKey),
}

/// One step of a [`ToolFold`]. The member faces are the tool's own, by key;
/// the place beside each is its solid's in the fold.
#[derive(Debug)]
pub struct ToolStep<T: geom_core::Real> {
    /// The step's result, whose arena its naming is stated in.
    pub body: Body<T>,
    /// The step's naming.
    pub naming: super::BooleanNaming,
    /// The regions the step lost, each in the sense that the cut holds its
    /// tool's faces in: turned.
    pub lost: LostRegions<T>,
    /// The member faces each face and each lost region of the step holds
    /// (`NaryStep::holdings`).
    pub holdings: super::Holdings,
    /// The part of each lost region that each member face holds
    /// (`NaryStep::parts`).
    pub parts: Vec<super::LostParts<T>>,
}

impl<T: geom_core::Real> LostRegions<T> {
    /// No region: of an operation that discarded nothing, or whose rows'
    /// regions nobody reads.
    #[must_use]
    pub fn none() -> Self {
        Self {
            operands: [None, None],
            parted: None,
            fused: Arc::from([]),
            held: BTreeMap::new(),
        }
    }

    /// **What was lost in fusing a cut's tool**: one fold for each group of
    /// the tool's solids that the cut read as one. Such a region is no part
    /// of any operand's face that the cut itself discarded, so no discard
    /// row of the cut's naming names it. Empty for every other boolean.
    #[must_use]
    pub fn fused(&self) -> &[ToolFold<T>] {
        &self.fused
    }

    /// Says that `folds` fused the tool of the cut these are of.
    pub(super) fn fused_by(&mut self, folds: Vec<ToolFold<T>>) {
        self.fused = folds.into();
    }

    /// These, the regions that fusing the tool lost left out and its edges
    /// kept: the record of a kernel that lost the regions, which a test plants
    /// to see its reader refuse.
    ///
    /// # Panics
    ///
    /// Where a clone of these is held.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn without_fused_regions(mut self) -> Self {
        let Some(folds) = Arc::get_mut(&mut self.fused) else {
            unreachable!("a test plants a record that it alone holds")
        };
        for step in folds.iter_mut().flat_map(|fold| &mut fold.steps) {
            step.naming.discards.clear();
        }
        self
    }

    /// These, each region held the other way round: a cut holds its tool's
    /// faces turned.
    pub(super) fn reversed(self) -> Self {
        let turn = |held: Option<(Arc<Body<T>>, bool)>| held.map(|(body, turned)| (body, !turned));
        Self {
            operands: self.operands.map(turn),
            ..self
        }
    }

    /// The regions of `discards`, which `op` lost: `clone_of` gives an
    /// operand's clone, asked once of each operand that lost a face, and
    /// `parted` is the body the lines stand in, where there are any.
    pub(super) fn new(
        op: BooleanOp,
        discards: &[DiscardRow],
        mut clone_of: impl FnMut(Operand) -> Body<T>,
        parted: Option<Arc<Body<T>>>,
    ) -> Self {
        let operands = [Operand::A, Operand::B].map(|operand| {
            discards
                .iter()
                .any(|d| d.operand == operand && matches!(d.region, RegionCell::Face(_)))
                .then(|| (Arc::new(clone_of(operand)), op.holds_turned(operand)))
        });
        Self {
            operands,
            parted,
            fused: Arc::from([]),
            held: BTreeMap::new(),
        }
    }

    /// Reads the parts of each region that several operand faces hold, as
    /// `holdings` gives them ([`Self::parts`]).
    pub(super) fn read_parts(
        &mut self,
        op: BooleanOp,
        discards: &[DiscardRow],
        holdings: &Holdings,
        operands: [&Body<T>; 2],
        band: Band,
    ) where
        T: geom_brep::ScalarLanes,
    {
        let mut stand: [Option<Arc<Body<T>>>; 2] = [None, None];
        let member = |(place, f): MemberFace| {
            let body = stand[place].get_or_insert_with(|| Arc::new(operands[place].clone()));
            let turned = op.holds_turned(Operand::BOTH[place]);
            LostRegion::standing(Arc::clone(body), RegionCell::Face(f), turned)
        };
        let parts = lost_parts(self, discards, holdings, member, band);
        self.held = (0..).zip(parts).filter(|(_, p)| !p.is_empty()).collect();
    }

    /// **The part of the region of discard row `row` that each operand face
    /// holds**, where several hold it between them; empty where one holds it
    /// whole.
    #[must_use]
    pub fn parts(&self, row: usize) -> LostParts<T> {
        self.held.get(&row).cloned().unwrap_or_default()
    }

    /// The region that `row`, a discard row of the same boolean, lost.
    ///
    /// # Panics
    ///
    /// Where these are not the regions of `row`'s boolean, or it kept none
    /// (an n-ary run's pairwise judgement).
    #[must_use]
    pub fn of(&self, row: &DiscardRow) -> LostRegion<T> {
        let stands_in = match row.region {
            RegionCell::Face(_) => self.operands[row.operand.index()].clone(),
            RegionCell::Line(_) => self.parted.clone().map(|body| (body, false)),
        };
        let Some((body, turned)) = stands_in else {
            unreachable!("no body was kept for the region of {row:?}")
        };
        LostRegion {
            body,
            cell: row.region,
            turned,
        }
    }
}

/// The parts of each region of `lost`, in the order of its rows `discards`,
/// that several of the faces `holdings` gives hold between them; `member` is
/// such a face as the result holds it.
pub(super) fn lost_parts<T: geom_brep::ScalarLanes>(
    lost: &LostRegions<T>,
    discards: &[DiscardRow],
    holdings: &Holdings,
    mut member: impl FnMut(MemberFace) -> LostRegion<T>,
    band: Band,
) -> Vec<LostParts<T>> {
    let parts = |(row, held): (&DiscardRow, &Held)| {
        let several = held.faces().filter(|faces| faces.len() > 1);
        let Some(faces) = several else {
            return BTreeMap::new();
        };
        let region = lost.of(row);
        let part = |&m: &MemberFace| (m, HeldPart::of(&region, &member(m), band));
        faces.iter().map(part).collect()
    };
    discards
        .iter()
        .zip(holdings.lost_rows())
        .map(parts)
        .collect()
}

/// One stretch of a lost region's boundary along which it bordered a face
/// the result kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LostStretch {
    /// The region's own edge there, in the keys of the body it stands in
    /// ([`LostRegion::body`]).
    pub edge: EdgeKey,
    /// The kept side's two end vertices, in result keys
    /// ([`DiscardRow::bordered`]).
    pub ends: (VertexKey, VertexKey),
    /// Whether [`Self::edge`] runs to each of [`Self::ends`]. Where it does not,
    /// the region bordered the kept face along a part of that edge alone, which
    /// `edge` is: a fate cut broke the edge on the lost side, or laid a chord
    /// along a part of the kept one.
    pub reaches: (bool, bool),
}

impl LostStretch {
    /// Whether [`Self::edge`] runs all the way between [`Self::ends`].
    #[must_use]
    pub const fn whole(&self) -> bool {
        self.reaches.0 && self.reaches.1
    }
}

/// One face a boolean discarded (`BooleanNaming::discards`), or a face
/// it parted along an edge lying in it, whose lost region is that line
/// (`boolean::slit`), whether or not the line divided it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscardRow {
    /// The operand the face belonged to.
    pub operand: Operand,
    /// The face, in its operand's CLONE keys: chase
    /// `face_fragments_a`/`face_fragments_b` for the operand face it is
    /// a fragment of.
    pub face: FaceKey,
    /// The region it lost, as a cell of the body the region stands in
    /// ([`LostRegions::of`]): the face, or the line it was parted along.
    pub region: RegionCell,
    /// Each stretch along which it bordered a face the result KEPT:
    /// the kept side's two end vertices, in result keys before the
    /// zip's splits per cone, its fusions, the output stage's join and
    /// merge, and the partings' joined ends (settle them through
    /// `BooleanNaming::settler`; an end
    /// the zip split per cone lies at one of its copies,
    /// `Settler::settle_cones`). The result edge between the two
    /// settled ends, or the joined edge holding one of them
    /// (`BooleanNaming::stretch_through_joins`), is where the kept face
    /// meets the region this face held; a stretch whose ends fuse, or
    /// lie inside a merged face, or that no live edge joins, merged away
    /// with the faces beside it.
    pub bordered: Vec<LostStretch>,
    /// Each stretch along which it bordered a kept face THROUGH a
    /// substituted fragment ([`super::SubstitutedFace`]): across a
    /// one-sided chord the boolean cut it along, or across its own edge
    /// where the fragment beside it is substituted. The kept face holding
    /// the fragment meets this face's region there, along its own edge,
    /// which is no seam: the stretch is the kept edge's two ends, or this
    /// face's edge's, in result keys, read as [`Self::bordered`]'s are.
    pub bordered_through: Vec<LostStretch>,
    /// Each other boundary edge with its split ancestry (the edge,
    /// then each edge it was split from), in the same clone keys as
    /// `face`. The discard deletes these edges' lineage from the
    /// result, so a later reader that meets an ancestor here can still
    /// tell that the edge bounded this face.
    ///
    /// Each chain is a copy of the clone's `SplitEdge` records read up
    /// to its root, so two discards that share an ancestor each carry
    /// its hop, with the one parent the record names
    /// ([`crate::provenance::Provenance::SplitEdge`] says why a copy is
    /// as sound as the records).
    pub boundary_chains: Vec<Vec<EdgeKey>>,
}

/// The substituted fragments a dropped coincident face was cut into
/// ([`super::fate`]): where a discarded face meets one across a one-sided
/// chord, it borders the kept face holding that fragment along the kept
/// edge the chord runs on; where it meets one across its own edge, it
/// borders that kept face along the edge.
pub(super) struct ChordsAcross<'a> {
    /// The cuts.
    pub cuts: &'a super::fate::FateCuts,
    /// The kept operand's vertex in result keys.
    pub to_result: &'a dyn Fn(VertexKey) -> Option<VertexKey>,
    /// The discarded face's operand's vertex in result keys: its own
    /// kept copy, else the kept operand's vertex it meets.
    pub own_to_result: &'a dyn Fn(VertexKey) -> Option<VertexKey>,
}

impl ChordsAcross<'_> {
    /// The stretch where `edge` of `operand`'s clone is a chord with a
    /// substituted fragment across it: the kept edge's ends in result keys, in
    /// the order of `edge`'s start and end.
    fn bordered(
        &self,
        operand: Operand,
        edge: EdgeKey,
        start: VertexKey,
        across: FaceKey,
    ) -> Result<Option<LostStretch>, BooleanError> {
        let Some(c) = self.cuts.chord(operand, edge) else {
            return Ok(None);
        };
        if !self.cuts.is_substituted(operand, across) {
            return Ok(None);
        }
        let end = |v| {
            (self.to_result)(v).ok_or(BooleanError::JoinDesync {
                what: "a chord's kept edge end is missing from the result",
            })
        };
        let [k0, k1] = c.kept_ends;
        let [r0, r1] = c.reaches;
        let (ends, reaches) = if c.ends[0] == start {
            ((end(k0)?, end(k1)?), (r0, r1))
        } else {
            ((end(k1)?, end(k0)?), (r1, r0))
        };
        Ok(Some(LostStretch {
            edge,
            ends,
            reaches,
        }))
    }

    /// The edge's own ends `(start, end)` in result keys where `across`,
    /// the face beside it, is a substituted fragment of `operand`'s
    /// clone; `None` where it is not, or where an end meets no vertex of
    /// the result (it lies inside the kept face, which holds no vertex
    /// there to border along).
    fn substituted(
        &self,
        operand: Operand,
        (start, end): (VertexKey, VertexKey),
        across: FaceKey,
    ) -> Option<(VertexKey, VertexKey)> {
        if !self.cuts.is_substituted(operand, across) {
            return None;
        }
        (self.own_to_result)(start).zip((self.own_to_result)(end))
    }
}

/// An operand's vertex in result keys, where the result holds one.
pub(super) type InResult<'a> = &'a dyn Fn(VertexKey) -> Option<VertexKey>;

/// Vertex `v` of `operand`'s clone in result keys: the one copy of it
/// the result keeps (`kept`, read on each of its null-edge copies), or
/// where it keeps none, the one vertex of the other operand it meets
/// there (a vertex–vertex contact, read through `theirs`).
pub(super) fn own_in_result<T: crate::props::AtRestPolicy>(
    red: &super::BooleanReduction<T>,
    operand: Operand,
    (kept, theirs): (InResult<'_>, InResult<'_>),
    v: VertexKey,
) -> Option<VertexKey> {
    let one = |mut rs: Vec<VertexKey>| {
        rs.sort();
        rs.dedup();
        match rs.as_slice() {
            [r] => Some(*r),
            _ => None,
        }
    };
    let copies = super::NullCopies::of_operand(&red.null_edges, operand).of(v);
    let own: Vec<VertexKey> = copies.iter().filter_map(|&k| kept(k)).collect();
    if !own.is_empty() {
        return one(own);
    }
    let other = super::NullCopies::of_operand(&red.null_edges, operand.other());
    one(red
        .contacts
        .vv()
        .filter_map(|c| {
            let (mine, o) = match operand {
                Operand::A => (c.a, c.b),
                Operand::B => (c.b, c.a),
            };
            copies.contains(&mine).then_some(o)
        })
        .flat_map(|o| other.of(o))
        .filter_map(theirs)
        .collect())
}

/// The row for discarded face `face` of `body`, an operand clone.
///
/// `kept_across(mate)` says whether the face across an edge is one the
/// result keeps beside it; `bordered(edge, mate)` is the stretch then
/// ([`DiscardRow::bordered`]), read off the half-edge across it. `chords` borders
/// the row along the kept edges its one-sided chords run on; a path
/// that cuts none passes `None`.
///
/// `face` is resolved by the caller: out of the face arena, or as a link
/// of the shell that lists it.
///
/// # Panics
///
/// As [`crate::live::FaceView::edges`].
pub(super) fn discard_row<T: geom_core::Real>(
    body: &Body<T>,
    face: FaceView<'_, T>,
    operand: Operand,
    kept_across: &dyn Fn(FaceKey) -> bool,
    bordered: &dyn Fn(EdgeKey, HalfEdgeKey) -> Result<LostStretch, BooleanError>,
    chords: Option<&ChordsAcross<'_>>,
) -> Result<DiscardRow, BooleanError> {
    let mut row = DiscardRow {
        operand,
        face: face.key(),
        region: RegionCell::Face(face.key()),
        bordered: Vec::new(),
        bordered_through: Vec::new(),
        boundary_chains: Vec::new(),
    };
    for edge in face.edges() {
        let (ek, [start, end], mate, mate_face) = (edge.edge, edge.ends, edge.mate, edge.across);
        let through = match chords {
            Some(c) => match c.bordered(operand, ek, start, mate_face)? {
                Some(stretch) => Some(stretch),
                None => c
                    .substituted(operand, (start, end), mate_face)
                    .map(|ends| LostStretch {
                        edge: ek,
                        ends,
                        reaches: (true, true),
                    }),
            },
            None => None,
        };
        if let Some(stretch) = through {
            row.bordered_through.push(stretch);
        } else if kept_across(mate_face) {
            row.bordered.push(bordered(ek, mate)?);
        } else {
            let mut chain = Vec::new();
            body.split_root(ek, |k| {
                chain.push(k);
                false
            })
            .map_err(BooleanError::SplitLineage)?;
            row.boundary_chains.push(chain);
        }
    }
    Ok(row)
}

/// **The split records an operand's carve takes with it**: each edge of
/// `src`, the operand clone, that `carved` no longer holds and that held
/// a `SplitEdge` record, with the edge it was split from, in the clone's
/// keys (`BooleanNaming::carved_lineage`). The carve removes a dropped
/// edge's birth record with the edge, so a kept piece split off it
/// leads to its parent only through this copy. A row's
/// [`DiscardRow::boundary_chains`] hold the edges of a discarded face
/// whose face across is dropped too; an edge the carve kills beside a
/// face the row counts as kept is in no chain, and is here.
pub(super) fn carved_lineage<T: geom_core::Real>(
    src: &Body<T>,
    carved: &Body<T>,
) -> std::collections::BTreeMap<EdgeKey, EdgeKey> {
    let mut lineage = std::collections::BTreeMap::new();
    crate::lineage::record_killed_lineage(
        &mut lineage,
        &crate::lineage::split_records(src),
        src.edges()
            .map(|(e, _)| e)
            .filter(|&e| carved.get_edge(e).is_none()),
    );
    lineage
}
