//! **A cut reads its tool as material** (`crates/topo/README.md`,
//! `[topo.cut-material]`): `t − (p ⊔ q)` is computed as
//! `t − (p ∪ q)`. Where the tool's solids rest on each other, the cut's
//! door unites them on the face–face records between them, each record's
//! meaning the union's given verdict, and the ordinary cut runs against
//! that material ([`super::nary::cut_by_material`]).
//!
//! The cut's result is then stated in the tool's own terms, as a cut by
//! the tool would state it: every operand-B cell its naming, rows,
//! holdings and records name is read back through the union to the
//! tool's cell it is ([`Through`]). A cell of the material that is one
//! cell of the tool is that cell's key; a face the union divided is a
//! piece of the tool's face it lies in, recorded as a division of the
//! cut's B clone before the cut's own; an edge the union split is a hop
//! to the edge it was split from. A record of the material cites the
//! tool's record it carried. Nothing of the tool's meetings reaches the
//! result: the union glued them, and the cut removes their material.

use std::collections::{BTreeMap, BTreeSet};

use super::holdings::{Held, Holdings};
use super::nary::ToolMaterial;
use super::ops::{BooleanBody, FusedEdge, FusedTool, KilledSplits, OperandKeys};
use super::{BooleanError, Cell, Operand, OperandRecords, ToolFold, ToolStep, ToolVertex};
use crate::body::Body;
use crate::coincidence::{Backing, RowCell};
use crate::entity::{EdgeKey, FaceKey, VertexKey};
use crate::props::AtRestPolicy;
use slotmap::Key;

/// **The material of a cut's tool, as one body**: each fused group's
/// material and every solid that stands as it is, its records, and its
/// read-back to the tool. One group and nothing standing is that group's
/// material itself; otherwise the standing solids are carved out of the
/// tool with their keys and each group's material grafted in beside them.
/// The material's records are each group's, the standing solids' own, and
/// `riding`, the tool's records between solids that stay apart, read onto
/// the material's keys. Beside them, each group's fold, whose edges are
/// given in the material's keys ([`fold_of`]).
///
/// # Errors
///
/// The carve's, the graft's and the finish's refusals; as
/// [`Through::onto_material`].
pub(super) fn assembled<T: geom_core::Decide + AtRestPolicy>(
    tool: &T::Finished,
    standing: &[crate::SolidKey],
    standing_records: &OperandRecords,
    mut folded: Vec<(ToolMaterial<T>, Through)>,
    riding: &OperandRecords,
    tol: geom_core::Tol,
) -> Result<Assembled<T>, BooleanError> {
    let unread = || BooleanError::JoinDesync { what: UNREAD };
    if standing.is_empty() && folded.len() == 1 {
        let (material, mut through) = folded.pop().ok_or_else(unread)?;
        let fused = material.body();
        let records = through.onto_material(riding, fused.contacts().carried(), &fused.body)?;
        return Ok(Assembled {
            body: fused.body.clone(),
            records,
            through,
            folds: vec![fold_of(material, Some, Some)],
        });
    }
    let mut body = crate::carve::solids_alone(tool, standing).map_err(|_| {
        BooleanError::ClassificationInvariant {
            what: "a finished tool's solids do not carve out of it",
        }
    })?;
    let (mut through, mut records) = Through::standing(&body, standing_records);
    let mut folds = Vec::with_capacity(folded.len());
    for (material, th) in folded {
        let fused: &Body<T> = &material.body().body;
        let keys = crate::graft_disjoint_all_keyed(&mut body, fused)?;
        through.absorb(
            th,
            &keys,
            &material.body().contacts().carried(),
            &mut records,
        )?;
        folds.push(fold_of(material, |e| keys.edge(e), |v| keys.vertex(v)));
    }
    let records = through.onto_material(riding, records, &body)?;
    let held = records
        .records(&body, 0)
        .map_err(|_| BooleanError::JoinDesync { what: UNREAD })?;
    let body = T::finish(crate::Built::of(body).recording(held), tol)
        .map_err(BooleanError::result_refused)?;
    // The material's records leave here twice: on the finished body,
    // and as `records` beside it, which is what the cut reads
    // (`work/onecopy/a-fold-and-a-scene-keep-a-working-copy-of-records-beside-the-body.md`).
    // The two name one set of touches: the list beside the body is read
    // back onto the finished body again here, after the gate, and the
    // pairs it names are held to the pairs the body holds, as sets (two
    // rows of the tool's that land on one pair are one record on the
    // body, and that is no fault).
    let beside = records
        .records(&body, 0)
        .map_err(|_| BooleanError::JoinDesync { what: UNREAD })?;
    if !same_pairs(
        crate::FinishedBody::records(&body).cell_pairs(),
        beside.cell_pairs(),
    ) {
        return Err(BooleanError::JoinDesync { what: UNHELD });
    }
    Ok(Assembled {
        body,
        records,
        through,
        folds,
    })
}

/// [`assembled`]'s answer.
pub(super) struct Assembled<T: AtRestPolicy> {
    /// The material.
    pub(super) body: T::Finished,
    /// Its records.
    pub(super) records: OperandRecords,
    /// Its read-back to the tool.
    pub(super) through: Through,
    /// The folds that made it.
    folds: Vec<ToolFold<T>>,
}

impl<T: AtRestPolicy> Assembled<T> {
    /// **`out`, the cut by the material, stated as the cut by `tool`**
    /// ([`Through::restate`]), with what the fusing lost
    /// ([`super::LostRegions::fused`]).
    ///
    /// # Errors
    ///
    /// As [`Through::restate`].
    pub(super) fn restate(
        self,
        out: &mut BooleanBody<T>,
        tool: &Body<T>,
    ) -> Result<(), BooleanError> {
        let Self {
            through, mut folds, ..
        } = self;
        through.restate(out, tool)?;
        for fold in &mut folds {
            for (_, e) in &mut fold.edges {
                *e = through.edge(*e);
            }
            for (_, v) in &mut fold.vertices {
                *v = through.tool_vertex(*v, tool)?;
            }
        }
        out.lost.fused_by(folds);
        Ok(())
    }
}

/// `material`'s fold, each edge and vertex it ended with given by its key
/// in the material. Which vertices are the tool's is [`Through::tool_vertex`]'s
/// to say.
fn fold_of<T: AtRestPolicy>(
    material: ToolMaterial<T>,
    edge: impl Fn(EdgeKey) -> Option<EdgeKey>,
    vertex: impl Fn(VertexKey) -> Option<VertexKey>,
) -> ToolFold<T> {
    let last: &Body<T> = &material.body().body;
    let edges = last
        .edges()
        .filter_map(|(e, _)| Some((e, edge(e)?)))
        .collect();
    let vertices = last
        .vertices()
        .filter_map(|(v, _)| Some((v, ToolVertex::Made(vertex(v)?))))
        .collect();
    let step = |step: super::NaryStep<T>| ToolStep {
        body: crate::FinishedBody::into_body(step.body.body),
        naming: step.body.naming,
        lost: step.body.lost.reversed(),
        holdings: step.holdings,
        parts: step.parts,
    };
    ToolFold {
        steps: material.steps.into_iter().map(step).collect(),
        edges,
        vertices,
    }
}

/// [`Through::images`]'s answer.
struct Images {
    /// The row a restated naming takes.
    row: (Cell, Option<Cell>, Vec<Cell>),
    /// Whether the cell is exactly the row's one cell of the tool.
    alone: bool,
}

impl Images {
    fn of(one: Cell, alone: bool) -> Self {
        Self {
            row: (one, None, Vec::new()),
            alone,
        }
    }
}

/// A refusal's key read back to the tool's where the material's cell is
/// exactly one cell of the tool ([`Through::images`]), and to the null
/// key, which names nothing in any body, where it is several or none.
impl super::site::ReadBack for Through {
    fn back_face(&self, f: FaceKey) -> FaceKey {
        match self.one(Cell::Face(f)) {
            Some(Cell::Face(t)) => t,
            _ => FaceKey::null(),
        }
    }

    fn back_edge(&self, e: EdgeKey) -> EdgeKey {
        match self.one(Cell::Edge(e)) {
            Some(Cell::Edge(t)) => t,
            _ => EdgeKey::null(),
        }
    }

    fn back_vertex(&self, v: VertexKey) -> VertexKey {
        match self.one(Cell::Vertex(v)) {
            Some(Cell::Vertex(t)) => t,
            _ => VertexKey::null(),
        }
    }

    fn back_solid(&self, s: crate::SolidKey) -> crate::SolidKey {
        if self.own.solids.contains(&s) {
            s
        } else {
            crate::SolidKey::null()
        }
    }

    fn back_shell(&self, s: crate::entity::ShellKey) -> crate::entity::ShellKey {
        if self.own.shells.contains(&s) {
            s
        } else {
            crate::entity::ShellKey::null()
        }
    }

    fn back_loop(&self, l: crate::entity::LoopKey) -> crate::entity::LoopKey {
        if self.own.loops.contains(&l) {
            l
        } else {
            crate::entity::LoopKey::null()
        }
    }

    fn back_half_edge(&self, h: crate::entity::HalfEdgeKey) -> crate::entity::HalfEdgeKey {
        if self.own.half_edges.contains(&h) {
            h
        } else {
            crate::entity::HalfEdgeKey::null()
        }
    }
}

/// Whether two lists of records name the same pairs of cells, whatever
/// their order and however often each names one.
fn same_pairs(
    a: impl Iterator<Item = (crate::Cell, crate::Cell)>,
    b: impl Iterator<Item = (crate::Cell, crate::Cell)>,
) -> bool {
    a.collect::<std::collections::BTreeSet<_>>() == b.collect::<std::collections::BTreeSet<_>>()
}

/// A material whose finished body does not hold the records read back
/// beside it, for [`BooleanError::JoinDesync`].
const UNHELD: &str = "a cut's material finished holding other records than the ones read back to \
                      its tool";

/// A vertex that the fusing made under a key of the tool's
/// ([`Through::tool_vertex`]), for [`BooleanError::JoinDesync`].
const SHARED_KEY: &str = "a vertex that uniting a cut's tool made has the key of one of the tool's \
                          own";

/// What a fold refused to read back, for [`BooleanError::JoinDesync`].
const UNREAD: &str = "a cell or record of a cut's material reads back to no cell or record of its \
                      tool";

/// **The material's cells and records, read back to the tool's**: each
/// key of the material that is one cell of the tool, mapped to that
/// cell's key; each face the union minted, to the tool's face it is a
/// piece of; each edge the union split, to the edge it was split from;
/// each record, to the tool's records it carries.
pub(super) struct Through {
    faces: BTreeMap<FaceKey, FaceKey>,
    edges: BTreeMap<EdgeKey, EdgeKey>,
    vertices: BTreeMap<VertexKey, VertexKey>,
    /// A face the union minted → the tool's face it is a piece of.
    pieces: BTreeMap<FaceKey, FaceKey>,
    /// Every edge of the material that is neither one of the tool's nor a
    /// seam ([`Self::seams`]).
    made: BTreeSet<EdgeKey>,
    /// An edge the union minted → the tool's edge it is a piece of, or,
    /// where its lineage reaches none, the edge it was split from.
    hops: BTreeMap<EdgeKey, Hop>,
    /// An edge the union minted → the edge its record says it was split
    /// from, one split up: a piece of a piece leads to the piece.
    parents: BTreeMap<EdgeKey, Hop>,
    /// Each face of the material → the tool's faces whose area it holds.
    held: BTreeMap<FaceKey, BTreeSet<FaceKey>>,
    /// The material's edges along which the union fused two of the
    /// tool's solids: between faces holding faces of two of them, which
    /// share no edge of the tool. With each, the tool's faces held on
    /// either side of it, its `he_plus` side first.
    seams: BTreeMap<EdgeKey, [BTreeSet<FaceKey>; 2]>,
    /// A seam of [`Self::seams`] the union split off one of the tool's
    /// edges → that edge: the seam lies along it.
    seam_edges: BTreeMap<EdgeKey, EdgeKey>,
    /// Every other seam → a face of the tool on each side of it: it lies
    /// where those two faces meet.
    seam_faces: BTreeMap<EdgeKey, [FaceKey; 2]>,
    /// A vertex the union minted where two of the tool's edges cross →
    /// every edge of the tool it lies on, sorted: the edges its own
    /// edges are pieces of.
    crossings: BTreeMap<VertexKey, Vec<EdgeKey>>,
    /// Each record of the material, by place → the tool's records it
    /// carries.
    records: Vec<Vec<u32>>,
    /// An edge a join made of two: it holds what both held.
    many_edges: BTreeSet<EdgeKey>,
    /// A vertex the zip fused out of vertices of two of the tool's cells.
    many_vertices: BTreeSet<VertexKey>,
    /// The cells of the solids that stand as they are, which no union
    /// touched: the only shells, solids, loops and half-edges of the
    /// material that are each one of the tool's.
    own: OwnCells,
}

/// The edge a minted edge of the material was split from, by the arena its
/// key is in: the material and the tool share key values, so a tool's key
/// is never looked up in a map the material's keys index.
#[derive(Clone, Copy)]
enum Hop {
    /// Another edge of the material that is none of the tool's.
    Material(EdgeKey),
    /// The tool's edge the parent stood for, and whether the parent was
    /// exactly that one edge. The parent itself may be gone from the
    /// material.
    Tool { edge: EdgeKey, alone: bool },
}

/// The shells, solids, loops and half-edges of a body's solids, by key.
#[derive(Default)]
struct OwnCells {
    solids: BTreeSet<crate::SolidKey>,
    shells: BTreeSet<crate::entity::ShellKey>,
    loops: BTreeSet<crate::entity::LoopKey>,
    half_edges: BTreeSet<crate::entity::HalfEdgeKey>,
}

impl Through {
    /// The read-back of `material`'s last body, through its steps.
    pub(super) fn of<T: AtRestPolicy>(material: &ToolMaterial<T>) -> Result<Self, BooleanError> {
        let unread = || BooleanError::JoinDesync { what: UNREAD };
        let first: &Body<T> = &material.members[0];
        let mut faces: BTreeMap<FaceKey, FaceKey> = first.faces().map(|(f, _)| (f, f)).collect();
        let mut edges: BTreeMap<EdgeKey, EdgeKey> = first.edges().map(|(e, _)| (e, e)).collect();
        let mut vertices: BTreeMap<VertexKey, VertexKey> =
            first.vertices().map(|(v, _)| (v, v)).collect();
        // The records of the accumulation each step joined to, by place,
        // as the tool's: the first member's cite the tool's own.
        let mut acc_records: Option<Vec<Vec<u32>>> = None;
        let (mut many_edges, mut many_vertices) = (BTreeSet::new(), BTreeSet::new());
        // An edge of the accumulation that is none of the tool's → the
        // tool's edge it is a piece of, and whether the edge it was split
        // from was exactly that one.
        let mut split_of: BTreeMap<EdgeKey, (EdgeKey, bool)> = BTreeMap::new();
        for step in &material.steps {
            let member: &Body<T> = &material.members[step.member];
            let naming = &step.body.naming;
            let result: &Body<T> = &step.body.body;
            let (mut f2, mut e2, mut v2) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
            // The joining member's cells: grafted, or the result arena.
            match naming.b_keys {
                OperandKeys::Grafted => {
                    for &(s, d) in &naming.graft_faces {
                        if member.get_face(s).is_some() {
                            f2.insert(d, s);
                        }
                    }
                    for &(s, d) in naming.graft_edges.iter().chain(&naming.graft_dead_edges) {
                        if member.get_edge(s).is_some() {
                            e2.insert(d, s);
                        }
                    }
                    for &(s, d) in &naming.graft_vertices {
                        if member.get_vertex(s).is_some() {
                            v2.insert(d, s);
                        }
                    }
                }
                OperandKeys::Direct => {
                    f2.extend(
                        result
                            .faces()
                            .map(|(f, _)| f)
                            .filter(|&f| member.get_face(f).is_some())
                            .map(|f| (f, f)),
                    );
                    e2.extend(
                        result
                            .edges()
                            .map(|(e, _)| e)
                            .filter(|&e| member.get_edge(e).is_some())
                            .map(|e| (e, e)),
                    );
                    v2.extend(
                        result
                            .vertices()
                            .map(|(v, _)| v)
                            .filter(|&v| member.get_vertex(v).is_some())
                            .map(|v| (v, v)),
                    );
                }
                OperandKeys::Absent => {}
            }
            // The accumulation's cells, where its clone is the result
            // arena.
            if naming.a_keys == OperandKeys::Direct {
                for (f, _) in result.faces() {
                    if let Some(&t) = faces.get(&f) {
                        f2.entry(f).or_insert(t);
                    }
                }
                for (e, _) in result.edges() {
                    if let Some(&t) = edges.get(&e) {
                        e2.entry(e).or_insert(t);
                    }
                }
                for (v, _) in result.vertices() {
                    if let Some(&t) = vertices.get(&v) {
                        v2.entry(v).or_insert(t);
                    }
                }
            }
            // The pieces are read through each step, since a step's kills
            // can take an edge between a piece and the tool's edge.
            let killed = KilledSplits::of(naming);
            let grafted_from: BTreeMap<EdgeKey, EdgeKey> = naming
                .graft_edges
                .iter()
                .chain(&naming.graft_dead_edges)
                .map(|&(s, d)| (d, s))
                .collect();
            let up = |k| {
                result
                    .split_parent(k)
                    .or_else(|| killed.arena.get(&k).copied())
            };
            let member_edge = |k| member.get_edge(k).is_some().then_some((k, true));
            let joined = |k| {
                edges
                    .get(&k)
                    .map(|&t| (t, !many_edges.contains(&k)))
                    .or_else(|| split_of.get(&k).copied())
            };
            let pieces = result
                .edges()
                .map(|(e, _)| e)
                .filter(|e| !e2.contains_key(e))
                .filter_map(|e| {
                    let at = if grafted_from.contains_key(&e) {
                        // Read in the result to the graft's last key, and
                        // on from there in the member's own.
                        let last = |k| {
                            let from = *grafted_from.get(&k)?;
                            (member.get_edge(from).is_some()
                                || up(k).is_none_or(|k| !grafted_from.contains_key(&k)))
                            .then_some(from)
                        };
                        let hop = |k| killed.graft_b.get(&k).copied();
                        tool_edge_of(tool_edge_of(e, up, last)?, hop, member_edge)
                    } else if naming.a_keys == OperandKeys::Direct {
                        tool_edge_of(e, up, joined)
                    } else {
                        tool_edge_of(e, up, member_edge)
                    };
                    Some((e, at?))
                })
                .collect();
            split_of = pieces;
            // A vertex the zip kept for two it fused is the tool's vertex
            // either stood for.
            // The accumulation's cells that hold several of the tool's,
            // where its clone is the result arena.
            if naming.a_keys == OperandKeys::Direct {
                many_edges.retain(|&e| result.get_edge(e).is_some());
                many_vertices.retain(|&v| result.get_vertex(v).is_some());
            } else {
                many_edges.clear();
                many_vertices.clear();
            }
            for &(dead, by) in naming.vertex_merges.rows() {
                let kept = naming.vertex_merges.survivor(by);
                let dead_is = v2.get(&dead).or_else(|| vertices.get(&dead)).copied();
                match (v2.get(&kept).copied(), dead_is) {
                    (Some(k), Some(d)) if k != d => {
                        many_vertices.insert(kept);
                    }
                    (None, Some(d)) => {
                        v2.insert(kept, d);
                    }
                    _ => {}
                }
                if many_vertices.contains(&dead) {
                    many_vertices.insert(kept);
                }
            }
            many_edges.extend(naming.edge_joins.iter().map(|j| j.kept));
            // A copy a null edge made of a vertex is that vertex, where the
            // zip kept the copy: the accumulation's copies in its clone's
            // keys, the result's, the member's in its clone's.
            let grafted: BTreeMap<VertexKey, VertexKey> =
                naming.graft_vertices.iter().copied().collect();
            for &(operand, below, above) in &naming.null_copies {
                let (tool, at) = match (operand, naming.a_keys, naming.b_keys) {
                    (Operand::A, OperandKeys::Direct, _) => {
                        (vertices.get(&below).copied(), Some(above))
                    }
                    (Operand::B, _, OperandKeys::Grafted) => (
                        member.get_vertex(below).is_some().then_some(below),
                        grafted.get(&above).copied(),
                    ),
                    _ => (None, None),
                };
                if let (Some(t), Some(at)) = (tool, at) {
                    let kept = naming.vertex_merges.survivor(at);
                    if result.get_vertex(kept).is_some() {
                        v2.entry(kept).or_insert(t);
                    }
                }
            }
            (faces, edges, vertices) = (f2, e2, v2);
            // Each record of the step's result, as the tool's: input 0 is
            // the accumulation (the first member's records cite the tool's
            // own), input 1 the joining member, whose records cite the
            // tool's.
            let of_backing = |b: Backing| -> Result<Vec<u32>, BooleanError> {
                let Backing::Carried { input, record } = b else {
                    return Err(unread());
                };
                match (Operand::of_input(input), &acc_records) {
                    (Some(Operand::B), _) | (Some(Operand::A), None) => Ok(vec![record]),
                    (Some(Operand::A), Some(acc)) => {
                        acc.get(record as usize).cloned().ok_or_else(unread)
                    }
                    (None, _) => Err(unread()),
                }
            };
            let mut next = Vec::with_capacity(step.body.contacts().len());
            for cites in step.body.contacts().cites() {
                let mut tool: BTreeSet<u32> = BTreeSet::new();
                for b in cites.iter() {
                    tool.extend(of_backing(b)?);
                }
                next.push(tool.into_iter().collect());
            }
            acc_records = Some(next);
        }
        let last = material.body();
        let fused: &Body<T> = &last.body;
        // A face the union minted is a piece of the first tool face it
        // holds, and a face that is a tool face's holds that face: a face
        // holding several is the merge of flush faces of two pieces,
        // which the holdings state whole.
        let mut pieces = BTreeMap::new();
        let mut held_by = BTreeMap::new();
        for (f, _) in fused.faces() {
            let held = match last_holdings(material).of(f) {
                Some(Held::Faces(held)) => held.iter().map(|&(_, t)| t).collect::<BTreeSet<_>>(),
                Some(Held::Refused(refusal)) => {
                    return Err(BooleanError::ToolFuseRefused {
                        why: Box::new(super::ToolFuseRefusal::Holding {
                            face: f,
                            refusal: refusal.clone(),
                        }),
                    });
                }
                None => return Err(unread()),
            };
            // A face merged at one step and divided at the next can keep
            // the key of a tool face it holds none of: it is a piece of
            // what it holds, as a minted one is.
            if faces.get(&f).is_none_or(|t| !held.contains(t)) {
                let Some(&t) = held.first() else {
                    return Err(unread());
                };
                faces.remove(&f);
                pieces.insert(f, t);
            }
            held_by.insert(f, held);
        }
        // An edge between faces of two members is the union's seam,
        // which no edge of the tool is, whatever key it kept.
        let member_of = |f: FaceKey| -> BTreeSet<usize> {
            match last_holdings(material).of(f) {
                Some(Held::Faces(held)) => held.iter().map(|&(m, _)| m).collect(),
                _ => BTreeSet::new(),
            }
        };
        let mut seams = BTreeMap::new();
        for (e, _) in fused.edges() {
            let [x, y] = crate::wedge_reach::edge_faces(fused, e);
            if member_of(x).is_disjoint(&member_of(y)) {
                let side = |f| held_by.get(&f).cloned().ok_or_else(unread);
                seams.insert(e, [side(x)?, side(y)?]);
                edges.remove(&e);
            }
        }
        let (mut hops, mut parents) = (BTreeMap::new(), BTreeMap::new());
        let mut made = BTreeSet::new();
        for (e, _) in fused.edges() {
            if seams.contains_key(&e) || edges.contains_key(&e) {
                continue;
            }
            made.insert(e);
            let parent = fused.split_parent(e).map(|up| match edges.get(&up) {
                Some(&edge) => Hop::Tool {
                    edge,
                    alone: !many_edges.contains(&up),
                },
                None => Hop::Material(up),
            });
            let tools = split_of.get(&e);
            let hop = tools.map(|&(edge, alone)| Hop::Tool { edge, alone });
            hops.extend(hop.or(parent).map(|hop| (e, hop)));
            parents.extend(parent.map(|up| (e, up)));
        }
        // Each seam the union split off an edge lies along it; each
        // vertex it minted lies on every edge of the tool its own edges
        // are pieces of.
        let split_edge = |e: EdgeKey| split_of.get(&e).map(|&(t, _)| t);
        let seam_edges: BTreeMap<EdgeKey, EdgeKey> = seams
            .keys()
            .filter_map(|&e| Some((e, split_edge(e)?)))
            .collect();
        let first_held = |f: FaceKey| {
            held_by
                .get(&f)
                .and_then(|h: &BTreeSet<FaceKey>| h.first().copied())
        };
        let seam_faces: BTreeMap<EdgeKey, [FaceKey; 2]> = seams
            .keys()
            .filter(|e| !seam_edges.contains_key(e))
            .filter_map(|&e| {
                let [x, y] = crate::wedge_reach::edge_faces(fused, e);
                Some((e, [first_held(x)?, first_held(y)?]))
            })
            .collect();
        let mut crossings: BTreeMap<VertexKey, Vec<EdgeKey>> = BTreeMap::new();
        for (e, edge) in fused.edges() {
            let Some(t) = edges.get(&e).copied().or_else(|| split_edge(e)) else {
                continue;
            };
            let he = |h| fused.get_half_edge(h).map(|d| d.start);
            for v in [he(edge.he_plus), he(edge.he_minus)].into_iter().flatten() {
                if !vertices.contains_key(&v) {
                    let at = crossings.entry(v).or_default();
                    if !at.contains(&t) {
                        at.push(t);
                    }
                }
            }
        }
        for at in crossings.values_mut() {
            at.sort_unstable();
        }
        Ok(Self {
            faces,
            edges,
            vertices,
            pieces,
            made,
            hops,
            parents,
            held: held_by,
            seams,
            seam_edges,
            seam_faces,
            crossings,
            records: acc_records.unwrap_or_default(),
            many_edges,
            many_vertices,
            own: OwnCells::default(),
        })
    }

    /// **The solids of `body` that stand as they are, read as the tool's**:
    /// each cell its own, each face holding itself, and their records
    /// `own` in the tool's keys, each in its place.
    fn standing<T: geom_core::Real>(
        body: &Body<T>,
        own: &OperandRecords,
    ) -> (Self, OperandRecords) {
        let mut through = Self {
            faces: body.faces().map(|(f, _)| (f, f)).collect(),
            edges: body.edges().map(|(e, _)| (e, e)).collect(),
            vertices: body.vertices().map(|(v, _)| (v, v)).collect(),
            pieces: BTreeMap::new(),
            made: BTreeSet::new(),
            hops: BTreeMap::new(),
            parents: BTreeMap::new(),
            held: body
                .faces()
                .map(|(f, _)| (f, BTreeSet::from([f])))
                .collect(),
            seams: BTreeMap::new(),
            seam_edges: BTreeMap::new(),
            seam_faces: BTreeMap::new(),
            crossings: BTreeMap::new(),
            records: Vec::new(),
            many_edges: BTreeSet::new(),
            many_vertices: BTreeSet::new(),
            own: OwnCells {
                solids: body.solids().map(|(k, _)| k).collect(),
                shells: body.shells().map(|(k, _)| k).collect(),
                loops: body.loops().map(|(k, _)| k).collect(),
                half_edges: body.half_edges().map(|(k, _)| k).collect(),
            },
        };
        let mut places = Vec::new();
        let records = own
            .rows()
            .iter()
            .map(|c| {
                places.push(vec![c.record]);
                super::CarriedRecord {
                    contact: c.contact,
                    record: super::reduce::index(places.len() - 1),
                }
            })
            .collect();
        through.records = places;
        (through, records)
    }

    /// **`group`, one fused group's read-back, grafted into this
    /// material by `keys`**: its cells at their grafted keys, and its
    /// material's records `carried` read onto them, each citing what it
    /// carried of the tool's, appended to `records`.
    ///
    /// # Errors
    ///
    /// [`BooleanError::JoinDesync`] where a record names a cell the graft
    /// does not map, which it maps whole.
    fn absorb(
        &mut self,
        group: Through,
        keys: &crate::GraftKeys,
        carried: &OperandRecords,
        records: &mut OperandRecords,
    ) -> Result<(), BooleanError> {
        let unread = || BooleanError::JoinDesync { what: UNREAD };
        let Through {
            faces,
            edges,
            vertices,
            pieces,
            made,
            hops,
            parents,
            held,
            seams,
            seam_edges,
            seam_faces,
            crossings,
            records: tool_records,
            many_edges,
            many_vertices,
            own: _,
        } = group;
        self.faces.extend(
            faces
                .into_iter()
                .filter_map(|(u, t)| Some((keys.face(u)?, t))),
        );
        self.edges.extend(
            edges
                .into_iter()
                .filter_map(|(u, t)| Some((keys.edge(u)?, t))),
        );
        self.vertices.extend(
            vertices
                .into_iter()
                .filter_map(|(u, t)| Some((keys.vertex(u)?, t))),
        );
        self.pieces.extend(
            pieces
                .into_iter()
                .filter_map(|(u, t)| Some((keys.face(u)?, t))),
        );
        self.held.extend(
            held.into_iter()
                .filter_map(|(u, t)| Some((keys.face(u)?, t))),
        );
        self.seams.extend(
            seams
                .into_iter()
                .filter_map(|(u, sides)| Some((keys.edge(u)?, sides))),
        );
        self.seam_faces.extend(
            seam_faces
                .into_iter()
                .filter_map(|(u, t)| Some((keys.edge(u)?, t))),
        );
        self.seam_edges.extend(
            seam_edges
                .into_iter()
                .filter_map(|(u, t)| Some((keys.edge(u)?, t))),
        );
        self.crossings.extend(
            crossings
                .into_iter()
                .filter_map(|(u, t)| Some((keys.vertex(u)?, t))),
        );
        self.made
            .extend(made.into_iter().filter_map(|e| keys.edge(e)));
        let rekeyed = |(u, hop)| {
            let hop = match hop {
                Hop::Material(up) => Hop::Material(keys.edge(up)?),
                Hop::Tool { .. } => hop,
            };
            Some((keys.edge(u)?, hop))
        };
        self.hops.extend(hops.into_iter().filter_map(rekeyed));
        self.parents.extend(parents.into_iter().filter_map(rekeyed));
        self.many_edges
            .extend(many_edges.into_iter().filter_map(|e| keys.edge(e)));
        self.many_vertices
            .extend(many_vertices.into_iter().filter_map(|v| keys.vertex(v)));
        let base = self.records.len();
        self.records.extend(tool_records);
        let at = |r: u32| super::reduce::index(base + r as usize);
        let face = |f| keys.face(f).ok_or_else(unread);
        let edge = |e| keys.edge(e).ok_or_else(unread);
        let vertex = |v| keys.vertex(v).ok_or_else(unread);
        let cell = |c| match c {
            Cell::Vertex(v) => vertex(v).map(Cell::Vertex),
            Cell::Edge(e) => edge(e).map(Cell::Edge),
            Cell::Face(f) => face(f).map(Cell::Face),
        };
        for c in carried.rows() {
            let [x, y] = c.contact.cells();
            records.push(super::CarriedRecord {
                contact: super::Contact::of(cell(x)?, cell(y)?).map_err(|_| unread())?,
                record: at(c.record),
            });
        }
        Ok(())
    }

    /// **The tool's records `riding` as records of the material**, each
    /// between two of its solids the fold keeps apart: its cells read
    /// forward to the material's keys, the record cited as the tool's.
    /// The material's records are `carried`, its own list carried in;
    /// these follow them, and [`Self::records`] learns their places.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ToolSeatUnread`] for a record a cell of which is
    /// no one cell of the material: the fold divided or consumed it.
    pub(super) fn onto_material<T: geom_core::Real>(
        &mut self,
        riding: &OperandRecords,
        carried: OperandRecords,
        fused: &Body<T>,
    ) -> Result<OperandRecords, BooleanError> {
        fn forward<K: Copy + Ord>(
            map: &BTreeMap<K, K>,
            live: impl Fn(K) -> bool,
        ) -> BTreeMap<K, K> {
            map.iter()
                .filter(|&(&u, _)| live(u))
                .map(|(&u, &t)| (t, u))
                .collect()
        }
        let faces = forward(&self.faces, |f| fused.get_face(f).is_some());
        let edges = forward(&self.edges, |e| fused.get_edge(e).is_some());
        let vertices = forward(&self.vertices, |v| fused.get_vertex(v).is_some());
        let unread = |record, cells| BooleanError::ToolSeatUnread { record, cells };
        let face = |f| faces.get(&f).copied();
        let edge = |e| edges.get(&e).copied();
        let vertex = |v| vertices.get(&v).copied();
        let mut out = carried;
        let mut place = |record: u32| {
            self.records.push(vec![record]);
            u32::try_from(self.records.len() - 1)
                .unwrap_or_else(|_| unreachable!("a record list's place fits its index"))
        };
        let cell = |c| match c {
            Cell::Vertex(v) => vertex(v).map(Cell::Vertex),
            Cell::Edge(e) => edge(e).map(Cell::Edge),
            Cell::Face(f) => face(f).map(Cell::Face),
        };
        for c in riding.lower() {
            let [x, y] = c.contact.cells();
            let Some(contact) = cell(x)
                .zip(cell(y))
                .and_then(|(a, b)| super::Contact::of(a, b).ok())
            else {
                return Err(unread(c.record, [x, y]));
            };
            out.push(super::CarriedRecord {
                contact,
                record: place(c.record),
            });
        }
        if let Some((c, ..)) = riding.face_face().next() {
            unreachable!(
                "face–face record {} rides between two solids the fold keeps apart, though a \
                 face–face record between two solids is a verdict or refuses",
                c.record
            );
        }
        Ok(out)
    }

    /// The tool's key of a B-clone face of the cut that the fold kept
    /// from one of the tool's; any other key comes back as it is: a face
    /// the union or the cut minted, whose lineage is a division row
    /// ([`Self::pieces`], the cut's own).
    fn face(&self, f: FaceKey) -> FaceKey {
        self.faces.get(&f).copied().unwrap_or(f)
    }

    /// As [`Self::face`], for an edge: a minted one's lineage is a hop
    /// ([`Self::hops`], the cut's own) or a seam ([`Self::seams`]),
    /// which the restated naming tells apart (`BooleanNaming::operand_edge`).
    fn edge(&self, e: EdgeKey) -> EdgeKey {
        self.edges.get(&e).copied().unwrap_or(e)
    }

    /// As [`Self::face`], for a vertex: a minted one is a crossing
    /// ([`Self::crossings`]) or the cut's own.
    fn vertex(&self, v: VertexKey) -> VertexKey {
        self.vertices.get(&v).copied().unwrap_or(v)
    }

    /// What `v`, a vertex of the material, is of `tool`. The material is
    /// grown in a copy of the tool's own arena, whose keys it never uses
    /// again, so a vertex that the union made has a key that no vertex of the
    /// tool has.
    ///
    /// # Errors
    ///
    /// [`BooleanError::JoinDesync`] where the tool has a vertex of that key:
    /// the cut's naming would read the one as the other.
    fn tool_vertex<T: geom_core::Real>(
        &self,
        v: ToolVertex,
        tool: &Body<T>,
    ) -> Result<ToolVertex, BooleanError> {
        let (ToolVertex::Own(v) | ToolVertex::Made(v)) = v;
        match self.vertices.get(&v) {
            Some(&own) => Ok(ToolVertex::Own(own)),
            None if tool.get_vertex(v).is_none() => Ok(ToolVertex::Made(v)),
            None => Err(BooleanError::JoinDesync { what: SHARED_KEY }),
        }
    }

    /// The last edge of the material that [`Self::hops`] leads `e` to.
    ///
    /// # Panics
    ///
    /// Where the hops cycle, which the records they copy never do.
    fn hop_root(&self, e: EdgeKey) -> EdgeKey {
        let up = |k| match self.hops.get(&k) {
            Some(&Hop::Material(up)) => Some(up),
            Some(Hop::Tool { .. }) | None => None,
        };
        crate::split_lineage_root(e, up, |_| false).unwrap_or_else(|cycle| {
            unreachable!(
                "{cycle}: the read-back's hops are the material's SplitEdge records, which \
                 never cycle (`Provenance::SplitEdge`)"
            )
        })
    }

    /// The tool's edge that `e`, an edge the union minted, is a piece of.
    /// `None` where its lineage reaches none.
    fn piece_of(&self, e: EdgeKey) -> Option<EdgeKey> {
        let at = self.hop_root(e);
        match self.hops.get(&at) {
            Some(&Hop::Tool { edge, .. }) => Some(edge),
            _ => self.seam_edges.get(&at).or(self.edges.get(&at)).copied(),
        }
    }

    /// The tool's cell an operand-B cell of the cut stands for, as a row
    /// names it ([`Self::images`]'s row).
    fn read(&self, cell: Cell) -> Option<(Cell, Option<Cell>, Vec<Cell>)> {
        self.images(cell).map(|i| i.row)
    }

    /// **What a cell of the material stands for in the tool**: the row a
    /// restated naming takes for it, and whether the cell is exactly one
    /// of the tool's. In the row a face the union minted is the tool's
    /// face it is a piece of, an edge it split the edge it was split
    /// from, a seam it split off an edge that edge, and any other seam
    /// the face of the tool on one side of it, `.1` the face on the
    /// other; a vertex it minted where two of the tool's edges cross,
    /// the first of them, `.1` the second and `.2` the rest. `None` for a
    /// cell of the material none of these reads.
    ///
    /// A cell is one of the tool's only where the holdings say so: a face
    /// holding one face of the tool, an edge the union neither fused as a
    /// seam nor made of two by a join, a vertex it neither minted at a
    /// crossing nor fused out of two. A cell the read-back does not know,
    /// one the cut minted, is none.
    fn images(&self, cell: Cell) -> Option<Images> {
        Some(match cell {
            Cell::Face(f) => {
                let at = self.pieces.get(&f).copied().unwrap_or_else(|| self.face(f));
                let alone = self
                    .held
                    .get(&f)
                    .is_some_and(|h| h.len() == 1 && h.contains(&at));
                Images::of(Cell::Face(at), alone)
            }
            Cell::Edge(e) => {
                let at = self.hop_root(e);
                if let Some(&Hop::Tool { edge, alone }) = self.hops.get(&at) {
                    return Some(Images::of(
                        Cell::Edge(edge),
                        alone && !self.many_edges.contains(&e),
                    ));
                }
                if let Some(&[x, y]) = self.seam_faces.get(&at) {
                    return Some(Images {
                        row: (Cell::Face(x), Some(Cell::Face(y)), Vec::new()),
                        alone: false,
                    });
                }
                let (t, alone) = match self.seam_edges.get(&at) {
                    Some(&t) => (t, false),
                    None => (
                        self.edge(at),
                        self.edges.contains_key(&at)
                            && !self.many_edges.contains(&e)
                            && !self.many_edges.contains(&at),
                    ),
                };
                Images::of(Cell::Edge(t), alone)
            }
            Cell::Vertex(v) => match self.crossings.get(&v).map(Vec::as_slice) {
                Some([first, second, rest @ ..]) => Images {
                    row: (
                        Cell::Edge(*first),
                        Some(Cell::Edge(*second)),
                        rest.iter().map(|&e| Cell::Edge(e)).collect(),
                    ),
                    alone: false,
                },
                Some(_) => return None,
                None => Images::of(
                    Cell::Vertex(self.vertex(v)),
                    self.vertices.contains_key(&v) && !self.many_vertices.contains(&v),
                ),
            },
        })
    }

    /// The tool's cell `cell` is, where it is exactly one; else `None`.
    fn one(&self, cell: Cell) -> Option<Cell> {
        self.images(cell).filter(|i| i.alone).map(|i| i.row.0)
    }

    /// **`out`, the cut by the material, stated as the cut by the tool**
    /// (module docs).
    ///
    /// # Errors
    ///
    /// [`BooleanError::JoinDesync`] where a row or a holding names a cell
    /// of the material that is no cell of `tool`, or a record cites one of
    /// the material's records that carries none of the tool's.
    fn restate<T: AtRestPolicy>(
        &self,
        out: &mut BooleanBody<T>,
        tool: &Body<T>,
    ) -> Result<(), BooleanError> {
        let unread = || BooleanError::JoinDesync { what: UNREAD };
        let b = Operand::B;
        // Every field of the naming, by the key space it is in: a field in
        // result keys, or in A's clone keys, reads nothing of the tool and
        // is left as it is; every field in B's clone keys is read back
        // below, or refused where it holds a row.
        let super::BooleanNaming {
            a_keys: _,
            b_keys: _,
            graft_vertices: _,
            graft_edges: _,
            graft_dead_edges: _,
            graft_faces: _,
            seam_edges: _,
            vertex_merges: _,
            merge_groups: _,
            substitutions: _,
            merge_skipped: _,
            face_fragments_a: _,
            face_fragments_b: _,
            reduction_contacts: _,
            discards: _,
            substituted: _,
            uncut: _,
            edge_classes: _,
            shared_rims: _,
            rim_chords: _,
            zipped_edges: _,
            unread_partners: _,
            null_copies: _,
            cone_splits: _,
            edge_joins: _,
            killed_lineage: _,
            carved_lineage: _,
            fused_tool: _,
        } = &out.naming;
        let n = &mut out.naming;
        for (s, _) in &mut n.graft_faces {
            *s = self.face(*s);
        }
        for (s, _) in n.graft_edges.iter_mut().chain(&mut n.graft_dead_edges) {
            *s = self.edge(*s);
        }
        for (s, _) in &mut n.graft_vertices {
            *s = self.vertex(*s);
        }
        // The union's divisions come before the cut's.
        n.face_fragments_b = crate::lineage::FaceDivisions::from_rows(
            self.pieces.iter().map(|(&f, &t)| (f, t)).chain(
                n.face_fragments_b
                    .rows()
                    .iter()
                    .map(|&(new, from)| (new, self.face(from))),
            ),
        )?;
        for row in &mut n.discards {
            if row.operand == b {
                // The row's region, and its stretches' own edges, are cells
                // of the material's clone, where the region stands.
                row.face = self.face(row.face);
                for chain in &mut row.boundary_chains {
                    for e in chain {
                        *e = self.edge(*e);
                    }
                }
            }
        }
        for row in &mut n.substituted {
            if row.operand == b {
                row.face = self.face(row.face);
            }
        }
        for row in &mut n.uncut {
            if row.operand == b {
                row.face = self.face(row.face);
            }
        }
        for row in &mut n.edge_classes {
            if row.operand == b {
                row.vertex = self.vertex(row.vertex);
                row.edge = self.edge(row.edge);
            }
        }
        for row in &mut n.shared_rims {
            row.b = self.edge(row.b);
        }
        for row in &mut n.rim_chords {
            if row.operand == b {
                row.edge = self.edge(row.edge);
                row.chord = self.edge(row.chord);
            }
        }
        for row in &mut n.unread_partners {
            if row.operand == b {
                row.vertex = self.vertex(row.vertex);
                row.partner = self.vertex(row.partner);
            }
        }
        for (operand, x, y) in &mut n.null_copies {
            if *operand == b {
                *x = self.vertex(*x);
                *y = self.vertex(*y);
            }
        }
        let made = self.made.iter().map(|&e| {
            let of = self.piece_of(e);
            (e, of.map_or(FusedEdge::Unread, FusedEdge::Piece))
        });
        let seams = self.seams.iter().map(|(&e, sides)| {
            let sides = sides.each_ref().map(|s| s.iter().copied().collect());
            (e, FusedEdge::Seam(sides))
        });
        let edges = made.chain(seams).collect();
        n.fused_tool = Some(FusedTool { edges });
        // One split up each, as the clone's own records and the discard
        // rows' chains say it: every reader asks for one parent of an edge.
        let carved = core::mem::take(&mut n.carved_lineage[1]);
        n.carved_lineage[1] = self
            .parents
            .iter()
            .map(|(&e, &up)| match up {
                Hop::Material(up) => (e, self.edge(up)),
                Hop::Tool { edge, .. } => (e, edge),
            })
            .chain(
                carved
                    .into_iter()
                    .map(|(e, up)| (self.edge(e), self.edge(up))),
            )
            .collect();
        let rc = &mut n.reduction_contacts;
        rc.rekey(Operand::B, |c| match c {
            Cell::Vertex(v) => Cell::Vertex(self.vertex(v)),
            Cell::Edge(e) => Cell::Edge(self.edge(e)),
            Cell::Face(f) => Cell::Face(self.face(f)),
        });
        for v in &mut out.verdicts {
            v.b = match self.read(Cell::Face(v.b)) {
                Some((Cell::Face(f), None, _)) => f,
                _ => return Err(unread()),
            };
        }
        for row in &mut out.coincidences {
            self.respell(row, tool)?;
        }
        out.holdings = self.holdings(&out.holdings);
        if out
            .holdings
            .named()
            .iter()
            .any(|&(place, f)| place == 1 && tool.get_face(f).is_none())
        {
            return Err(unread());
        }
        let records = &self.records;
        crate::FinishedBody::try_recite(
            &mut out.body,
            crate::finish::KernelOnly(()),
            |backing| match backing {
                Backing::Carried { input, record }
                    if Operand::of_input(input) == Some(Operand::B) =>
                {
                    records
                        .get(record as usize)
                        .map(|tool| {
                            tool.iter()
                                .map(|&record| Backing::Carried {
                                    input: Operand::B.input(),
                                    record,
                                })
                                .collect()
                        })
                        .ok_or_else(unread)
                }
                other => Ok(vec![other]),
            },
            |_| unread(),
        )?;
        Ok(())
    }

    /// **`row`, a row of the cut by the material, spelled in the tool's
    /// cells** ([`Self::read`]) through the one door a decision's cells
    /// pass to become a row's ([`super::ops::spell`]): a point decided on
    /// a vertex the union minted where two of the tool's edges cross is
    /// stated as the meeting of those edges.
    ///
    /// # Errors
    ///
    /// [`BooleanError::JoinDesync`] for a cell of the material no reading
    /// takes to a cell of `tool`; `spell`'s.
    fn respell<T: geom_core::Real>(
        &self,
        row: &mut crate::Coincidence,
        tool: &Body<T>,
    ) -> Result<(), BooleanError> {
        let unread = || BooleanError::JoinDesync { what: UNREAD };
        let end = |cell: RowCell| match cell {
            RowCell::Input { input, cell } => Some((input, cell)),
            RowCell::Tool => None,
        };
        let names_b = row.every_cell().any(|c| {
            matches!(
                c,
                RowCell::Input {
                    input: Operand::B,
                    ..
                }
            )
        });
        if !names_b {
            return Ok(());
        }
        let [Some(x), Some(y)] = row.cells.map(end) else {
            return Err(unread());
        };
        let mut through: Vec<super::ops::End> = row
            .more
            .into_iter()
            .flatten()
            .map(|c| end(c).ok_or_else(unread))
            .collect::<Result<_, _>>()?;
        // Each B cell's reading, every cell it names held by the tool.
        let mut reads: BTreeMap<super::ops::End, super::ops::Read> = BTreeMap::new();
        for e in [x, y].into_iter().chain(through.clone()) {
            let (input, cell) = e;
            if input != Operand::B {
                continue;
            }
            let (at, by, rest) = self.read(cell).ok_or_else(unread)?;
            if [at]
                .into_iter()
                .chain(by)
                .chain(rest.iter().copied())
                .any(|c| !c.held_by(tool))
            {
                return Err(unread());
            }
            through.extend(rest.into_iter().map(|c| (Operand::B, c)));
            reads.insert(e, ((Operand::B, at), by.map(|c| (Operand::B, c))));
        }
        let read = |e: super::ops::End| reads.get(&e).copied().unwrap_or((e, None));
        (row.cells, row.more, row.relation) =
            super::ops::spell([x, y], &through, row.relation, read)?;
        Ok(())
    }

    /// `held`, each operand-B face the tool's faces the material's face
    /// holds.
    fn holdings(&self, held: &Holdings) -> Holdings {
        let one = |h: &Held| match h {
            Held::Faces(faces) => Held::Faces(
                faces
                    .iter()
                    .flat_map(|&(place, f)| match (place, self.held.get(&f)) {
                        (1, Some(tool)) => tool.iter().map(|&t| (1, t)).collect::<Vec<_>>(),
                        _ => vec![(place, f)],
                    })
                    .collect(),
            ),
            refused @ Held::Refused(_) => refused.clone(),
        };
        Holdings::from_parts(
            held.faces().map(|(f, h)| (f, one(h))).collect(),
            held.lost_rows().iter().map(one).collect(),
            held.uncut_rows().iter().map(one).collect(),
        )
    }
}

/// The last step's holdings, in member faces: each member face is the
/// tool's face.
fn last_holdings<T: AtRestPolicy>(material: &ToolMaterial<T>) -> &Holdings {
    &material
        .steps
        .last()
        .unwrap_or_else(|| unreachable!("a tool of two or more solids folds at least once"))
        .holdings
}

/// The edge `e` is a piece of: `e`'s split lineage, read through
/// `parent`, walked up to the first key `stands` reads, and what it reads
/// it as; `None` where the lineage reaches none. The walk passes seams and
/// every other key with a record alike, however many.
///
/// # Panics
///
/// Where the lineage cycles: `parent` reads `SplitEdge` records, or copies
/// of them, which never cycle (`Provenance::SplitEdge`).
fn tool_edge_of<V>(
    e: EdgeKey,
    parent: impl FnMut(EdgeKey) -> Option<EdgeKey>,
    stands: impl Fn(EdgeKey) -> Option<V>,
) -> Option<V> {
    let root = crate::split_lineage_root(e, parent, |k| stands(k).is_some())
        .unwrap_or_else(|cycle| unreachable!("{cycle}: see `material::tool_edge_of`'s Panics"));
    stands(root)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::collections::BTreeMap;

    use geom_core::{Point3, Tol};
    use slotmap::Key;

    use super::{Hop, OperandRecords, Through};
    use crate::body::Body;
    use crate::boolean::site::ReadBack;
    use crate::boolean::{BooleanError, Operand, SweepStrategy};
    use crate::entity::{EdgeKey, FaceKey, VertexKey};
    use crate::readback::{face_pose, vertex_point};
    use crate::test_support::meeting::{Pose, posed_boxes};
    use crate::{AtRestBody, Cell, ContactRecords};

    fn tol() -> Tol {
        Tol::witness()
    }

    /// `boxes` as one tool, every contact between two of them recorded,
    /// and the tool read as its material.
    fn material(boxes: &[[(f64, f64); 3]]) -> (AtRestBody<f64>, AtRestBody<f64>, Through) {
        let tool = posed_boxes("a tool", boxes, &Pose::rest(), tol());
        let groups: BTreeMap<_, u32> = tool.solids().map(|(s, _)| s).zip(0..).collect();
        let records = crate::record_at_rest(
            &tool,
            &ContactRecords::default(),
            |records| {
                crate::validate_pseudomanifold(&tool, records, tol())
                    .err()
                    .unwrap_or_default()
            },
            &|s| groups.get(&s).copied(),
            geom_core::Band::linear(geom_core::Tol::witness()).expect("the witness band"),
        )
        .records;
        let material = crate::boolean::nary::tool_material::<f64>(
            &tool,
            &records.carried(),
            SweepStrategy::Realized,
            tol(),
        )
        .expect("the tool reads as its material")
        .expect("its solids rest on each other");
        (tool, material.body, material.through)
    }

    /// **A hop onto a tool's edge ends the walk there**, whatever hop the
    /// material's edge of the same key value holds. `e` was split off a
    /// piece of the tool's `t`, and the material's own edge at `t`'s key
    /// was split off another: read on through that one, `e` names `other`.
    #[test]
    fn a_hop_onto_a_tool_edge_reads_no_material_edge_of_the_same_key() {
        let body = posed_boxes("a tool", &[[(0.0, 1.0); 3]], &Pose::rest(), tol());
        let [e, piece, t, other] = body.edges().map(|(e, _)| e).take(4).collect::<Vec<_>>()[..]
        else {
            panic!("a box has twelve edges")
        };
        let (mut through, _) = Through::standing(&body, &OperandRecords::default());
        for minted in [e, piece, t] {
            through.edges.remove(&minted);
        }
        let onto = |edge| Hop::Tool { edge, alone: true };
        through.hops.extend([
            (e, Hop::Material(piece)),
            (piece, onto(t)),
            (t, onto(other)),
        ]);
        assert_eq!(through.one(Cell::Edge(e)), Some(Cell::Edge(t)));
        assert_eq!(through.one(Cell::Edge(piece)), Some(Cell::Edge(t)));
        assert_eq!(through.one(Cell::Edge(t)), Some(Cell::Edge(other)));
    }

    fn near(p: Point3<f64>, q: [f64; 3]) -> bool {
        (p.x - q[0]).abs() < 1e-9 && (p.y - q[1]).abs() < 1e-9 && (p.z - q[2]).abs() < 1e-9
    }

    /// The faces of `body` on the plane `axis = at` whose outward normal
    /// points along `+axis` where `up`.
    fn faces_on(body: &Body<f64>, axis: usize, at: f64, up: bool) -> Vec<FaceKey> {
        body.faces()
            .map(|(f, _)| f)
            .filter(|&f| {
                let p = face_pose(body, f).expect("a planar face");
                let n = p.sense.signed(p.axis);
                let (o, n) = ([p.origin.x, p.origin.y, p.origin.z], [n.x, n.y, n.z]);
                (o[axis] - at).abs() < 1e-9 && (n[axis] > 0.5) == up && n[axis].abs() > 0.5
            })
            .collect()
    }

    fn vertex_at(body: &Body<f64>, q: [f64; 3]) -> Option<VertexKey> {
        body.vertices()
            .map(|(v, _)| v)
            .find(|&v| near(vertex_point(body, v).unwrap(), q))
    }

    /// The edges of `body` from `p` toward `q` along the segment, or
    /// either way.
    fn edge_between(body: &Body<f64>, p: [f64; 3], q: [f64; 3]) -> Option<EdgeKey> {
        body.edges().map(|(e, _)| e).find(|&e| {
            let (u, w) = body.edge_vertices(e).unwrap();
            let (u, w) = (
                vertex_point(body, u).unwrap(),
                vertex_point(body, w).unwrap(),
            );
            (near(u, p) && near(w, q)) || (near(u, q) && near(w, p))
        })
    }

    /// **A cell of the material that is several of the tool's names
    /// none**: two equal blocks stacked fuse into one box, whose side
    /// faces each hold a face of both blocks, whose vertical edges are
    /// each a join of both blocks' edges, and whose one shell and solid
    /// are both blocks fused (the fold's body is the material whole). Each
    /// reads back to the null key; the top face, a top corner and the top
    /// edges, each one cell of the upper block, read back to it. A
    /// refusal citing a fused shell on `B` cites the null key, and one
    /// citing its `A` side keeps it.
    #[test]
    fn a_cell_holding_several_of_the_tools_reads_back_to_no_key() {
        let (tool, fused, through) = material(&[
            [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
            [(0.0, 1.0), (0.0, 1.0), (1.0, 2.0)],
        ]);
        let [side] = faces_on(&fused, 0, 0.0, false)[..] else {
            panic!("one fused side face on x = 0");
        };
        assert!(
            through.back_face(side).is_null(),
            "the side face holds both blocks' faces"
        );
        let [top] = faces_on(&fused, 2, 2.0, true)[..] else {
            panic!("one top face");
        };
        let [tool_top] = faces_on(&tool, 2, 2.0, true)[..] else {
            panic!("the upper block's top");
        };
        assert_eq!(
            through.back_face(top),
            tool_top,
            "the top is the upper block's"
        );
        let vertical = edge_between(&fused, [0.0, 0.0, 0.0], [0.0, 0.0, 2.0])
            .expect("a vertical edge the length of both blocks");
        assert!(
            through.back_edge(vertical).is_null(),
            "the vertical edge is a join of both blocks' edges"
        );
        let top_edge = edge_between(&fused, [0.0, 0.0, 2.0], [1.0, 0.0, 2.0]).unwrap();
        assert_eq!(
            through.back_edge(top_edge),
            edge_between(&tool, [0.0, 0.0, 2.0], [1.0, 0.0, 2.0]).unwrap(),
            "a top edge is the upper block's"
        );
        let corner = vertex_at(&fused, [0.0, 0.0, 2.0]).unwrap();
        assert_eq!(
            through.back_vertex(corner),
            vertex_at(&tool, [0.0, 0.0, 2.0]).unwrap(),
            "a top corner is the upper block's"
        );
        let (solid, _) = fused.solids().next().unwrap();
        let (shell, _) = fused.shells().next().unwrap();
        assert!(
            through.back_solid(solid).is_null() && through.back_shell(shell).is_null(),
            "the one solid and shell are both blocks fused"
        );
        let mut refused = BooleanError::TornComponent {
            operand: Operand::B,
            shell,
        };
        refused.read_back_b(&through);
        assert!(
            matches!(refused, BooleanError::TornComponent { shell, .. } if shell.is_null()),
            "a refusal on B cites the null shell: {refused:?}"
        );
        let mut on_a = BooleanError::TornComponent {
            operand: Operand::A,
            shell,
        };
        on_a.read_back_b(&through);
        assert!(
            matches!(on_a, BooleanError::TornComponent { shell: s, .. } if s == shell),
            "a refusal on A keeps its key: {on_a:?}"
        );
    }

    /// **A piece, a split edge and a crossing read back by their
    /// holdings**: a bar resting across a plate's top divides it in two,
    /// splits its front top edge at the bar's sides, and mints a vertex
    /// where each bar edge crosses it. Each piece of the top reads back
    /// to the plate's top, the far piece of the split edge (a hop) to the
    /// plate's edge, a crossing to the null key, and the plate's corner to
    /// the plate's.
    #[test]
    fn a_piece_a_split_edge_and_a_crossing_read_back_by_their_holdings() {
        let (tool, fused, through) = material(&[
            [(0.0, 3.0), (0.0, 2.0), (0.0, 1.0)],
            [(1.0, 2.0), (-1.0, 3.0), (1.0, 2.0)],
        ]);
        let [plate_top] = faces_on(&tool, 2, 1.0, true)[..] else {
            panic!("the plate's top");
        };
        let pieces = faces_on(&fused, 2, 1.0, true);
        assert_eq!(pieces.len(), 2, "the bar divides the plate's top in two");
        assert!(
            pieces.iter().any(|&f| f != plate_top),
            "the union minted one of the pieces"
        );
        for f in pieces {
            assert_eq!(
                through.back_face(f),
                plate_top,
                "a piece of the plate's top"
            );
        }
        let far = edge_between(&fused, [2.0, 0.0, 1.0], [3.0, 0.0, 1.0])
            .expect("the split edge's far piece");
        let plate_edge = edge_between(&tool, [0.0, 0.0, 1.0], [3.0, 0.0, 1.0]).unwrap();
        let near_piece = edge_between(&fused, [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]).unwrap();
        assert!(
            far != plate_edge || near_piece != plate_edge,
            "the union minted a piece of the plate's edge"
        );
        for piece in [far, near_piece] {
            assert_eq!(
                through.back_edge(piece),
                plate_edge,
                "a piece of the plate's front top edge"
            );
        }
        let crossing = vertex_at(&fused, [2.0, 0.0, 1.0]).expect("a crossing vertex");
        assert!(
            through.back_vertex(crossing).is_null(),
            "a vertex minted where the bar's edge crosses the plate's"
        );
        assert_eq!(
            through.back_vertex(vertex_at(&fused, [0.0, 0.0, 1.0]).unwrap()),
            vertex_at(&tool, [0.0, 0.0, 1.0]).unwrap(),
            "the plate's corner"
        );
    }
}

#[cfg(test)]
mod tool_edge_rows {
    #![allow(clippy::unwrap_used)]

    use std::collections::BTreeMap;

    use slotmap::SlotMap;

    use super::tool_edge_of;
    use crate::entity::EdgeKey;

    fn edges<const N: usize>() -> [EdgeKey; N] {
        let mut arena = SlotMap::<EdgeKey, ()>::with_key();
        [(); N].map(|()| arena.insert(()))
    }

    /// **A lineage through seams reaches its tool edge, however long.**
    /// Seam `e` was split off seam `p`, which was split off `q`, an edge
    /// the tool's `t` stands for; no other key has a record, so the
    /// material's hops are empty and no count of them bounds the walk.
    #[test]
    fn a_seam_split_off_a_seam_reaches_the_tool_edge() {
        let [e, p, q, t] = edges();
        let parents = BTreeMap::from([(e, p), (p, q)]);
        let stands = |k| (k == q).then_some(t);
        let up = |k| parents.get(&k).copied();
        assert_eq!(tool_edge_of(e, up, stands), Some(t));
        assert_eq!(tool_edge_of(p, up, stands), Some(t));
        assert_eq!(tool_edge_of(e, up, |_| None::<EdgeKey>), None);
    }

    /// **A lineage that cycles panics**, naming the edge asked about.
    #[test]
    #[should_panic(expected = "cycles")]
    fn a_cycling_lineage_panics() {
        let [e, p, q, t] = edges();
        let cycle = BTreeMap::from([(e, p), (p, e)]);
        let _ = tool_edge_of(e, |k| cycle.get(&k).copied(), |k| (k == q).then_some(t));
    }
}

#[cfg(test)]
mod same_pairs_tests {
    use super::same_pairs;
    use crate::Cell;

    /// Two of a tool's rows landing on one pair are one record on the
    /// material's body: the body and the list beside it agree, and the
    /// cut builds. A body holding no record beside a list that names
    /// one does not.
    #[test]
    fn two_rows_on_one_pair_are_the_pair_and_a_dropped_record_is_not() {
        let face = |n: u64| Cell::Face(slotmap::KeyData::from_ffi(n).into());
        let (p, q) = ((face(1), face(2)), (face(1), face(3)));
        assert!(same_pairs([p, q].into_iter(), [q, p, p].into_iter()));
        assert!(!same_pairs(std::iter::empty(), [p].into_iter()));
        assert!(!same_pairs([p].into_iter(), [p, q].into_iter()));
    }
}
