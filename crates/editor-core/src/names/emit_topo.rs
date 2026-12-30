//! Split/boolean name emission (spec D2/D3): descent-driven — every
//! result entity is chased to its operand parent through the kernels'
//! mint-time rows (`SplitNaming`, `BooleanNaming`, D5 `SplitEdge`
//! provenance), then named as pass-through, `From` (keyed by the seat's read),
//! fragment (with N2 qualifiers), seam, section, or merged. Nothing
//! is matched; unresolvable descent is a typed error.

use std::collections::btree_map::Entry as MapEntry;
use std::collections::{BTreeMap, BTreeSet};

use geom_core::k_stats::decide;
use geom_core::{Decide, Margin, Point3, Sign, Vec3};
use topo::PlaneSide;
use topo::splitting::SplitNaming;
use topo::{Body, EdgeKey, FaceKey, Provenance, VertexKey};

use super::borders::Obstacles;
use super::canonical;
use super::defer::{Lineage, TieRows, Upstream, mint_candidates, mint_rows, put, upstream_name};
use super::discriminate::{NameRead, band};
use super::emit::{
    CrossingSensesShape, DisagreeShape, Incidence, NamingError, Rim, RimShare, SeamSidesShape,
    SeamVertexShape, WayShape, edge_ends, ent, face_half_edges, lost_held, name1, read_held,
    rim_between, rims_between, vertex_point,
};
use super::groups::{Emitted, GroupRecord, Parent};
use super::merged::{self, NESTED_MERGED};
use super::plane_pieces;
use super::role::{
    EntityKind, NameRef, Qualifier, RoleSeg, RunLine, Sense, SplitHalf, StableName, edge_line,
};
use super::seam_pair;
use super::shared_lines::{Cited, SharedLines};
use super::split_crossings::{HalfEdges, SplitCrossings};
use super::table::{EdgeDescent, EntityKey, EntityRef, Entry, NameTable, Stretch};
use super::tool_edges::{Kept, Lain, Lies, Meeting, ToolEdges, ToolPoint};
use crate::node::RecipeNodeId;
use geom_core::Tol;

/// One split-side body under naming.
struct Side<'a, T: Decide> {
    body: &'a Body<T>,
    ix: u32,
    half: SplitHalf,
}

impl<T: Decide> Side<'_, T> {
    /// The half's place among [`HalfNames`]: its output's port.
    fn slot(&self) -> usize {
        self.ix as usize
    }
}

/// **One half's names in the making** (NAMES N1, the scope): its own
/// table, the ties it defers and the groups it formed. A name is scoped
/// by the variable that holds its body, so each half is named apart and
/// no name says which half it is in; every entity is body 0 of its
/// half's table.
#[derive(Default)]
struct HalfNames {
    t: NameTable,
    tie: TieRows,
    rec: GroupRecord,
}

/// Chases an edge through `SplitEdge` birth records
/// (`topo::split_lineage_root`), STOPPING at the first key `stop` holds of:
/// one the operand's table names, or that the fusing of a cut's tool made
/// (`topo::BooleanNaming::made_by_fusing`). The table is the identity
/// boundary: records deeper than the operand's own entities belong to
/// earlier ops (a union's rim fragment must not chase past its own
/// union-level name into its grand-parent).
///
/// Where a key carries no split record (none, or a record of another
/// kind) and a kill took it ([`topo::KilledSplits`]), the walk steps to that
/// key's parent and goes on: the boolean's kills drop birth records,
/// and `killed` holds the hops they dropped.
///
/// # Panics
///
/// Where the lineage cycles through the records or the kills' hops.
/// The records point only to older keys, and `killed` copies records
/// the boolean dropped, so the walk cycles only where the records do,
/// which they never do (`topo::Provenance::SplitEdge`); the boolean that
/// wrote them is the only source of the rows this emitter reads.
fn chase_edge_until<T: geom_core::Real>(
    body: &Body<T>,
    killed: &BTreeMap<EdgeKey, EdgeKey>,
    stop: impl Fn(EdgeKey) -> bool,
    e: EdgeKey,
) -> EdgeKey {
    topo::split_lineage_root(
        e,
        |k| body.split_parent(k).or_else(|| killed.get(&k).copied()),
        stop,
    )
    .unwrap_or_else(|cycle| unreachable!("{cycle}: see `emit_topo::chase_edge_until`'s Panics"))
}

/// [`chase_edge_until`] the first key `table` names.
#[cfg(test)]
fn chase_edge_to_table<T: Decide>(
    body: &Body<T>,
    table: &NameTable,
    killed: &BTreeMap<EdgeKey, EdgeKey>,
    e: EdgeKey,
) -> EdgeKey {
    let named = |k| table.name_of(&ent(0, EntityKey::Edge(k))).is_some();
    chase_edge_until(body, killed, named, e)
}

/// [`chase_edge_until`] over a split's two halves, to the first key `table`
/// names. The halves are carved from one scratch arena, so a key resolves
/// in whichever half kept the entity and only there (`SplitNaming`), and
/// so does its `SplitEdge` record: each hop reads the record from the half
/// holding that key. An operand edge the plane crosses twice has its middle
/// piece on one side and the outer two on the other, so an outer
/// piece's lineage can run through a key its own half does not hold.
///
/// It can run through a key that no half holds too: a join or a merge
/// of the split's own kills an edge and its birth record with it, and
/// `lineage` holds the edge each was split from
/// (`SplitNaming::joined_lineage`).
///
/// # Panics
///
/// Where the lineage cycles: the halves' records are restrictions of one
/// body's records, and `lineage` copies records its joins killed, so the
/// walk cycles only where the records do, which they never do
/// (`topo::Provenance::SplitEdge`).
fn chase_split_lineage<T: Decide>(
    sides: &[Side<'_, T>],
    table: &NameTable,
    lineage: &BTreeMap<EdgeKey, EdgeKey>,
    e: EdgeKey,
) -> EdgeKey {
    topo::split_lineage_root(
        e,
        |k| {
            let mut held = sides.iter().filter_map(|s| s.body.edge_provenance_of(k));
            let record = held.next();
            debug_assert!(
                held.all(|other| Some(other) == record),
                "split halves disagree on edge {k:?}'s birth record"
            );
            match (record, lineage.get(&k)) {
                (Some(Provenance::SplitEdge { edge }), _) | (None, Some(edge)) => Some(*edge),
                _ => None,
            }
        },
        |k| table.name_of(&ent(0, EntityKey::Edge(k))).is_some(),
    )
    .unwrap_or_else(|cycle| unreachable!("{cycle}: see `emit_topo::chase_split_lineage`'s Panics"))
}

/// Names both sides of a split (spec D2's split vocabulary + N2), each
/// in its own table, in port order (`SplitHalf::output_body`): a half
/// with no material has an empty one.
#[allow(clippy::too_many_arguments)]
pub(crate) fn name_split<T: Decide>(
    node: RecipeNodeId,
    above: Option<&Body<T>>,
    below: Option<&Body<T>>,
    naming: &SplitNaming,
    target_node: RecipeNodeId,
    target_table: &NameTable,
    target_body: &Body<T>,
) -> Result<[Emitted; 2], NamingError> {
    let mut halves: [HalfNames; 2] = Default::default();
    let frag_rows = &naming.face_fragments;
    let section_keys: BTreeSet<FaceKey> = naming.sections.iter().map(|&(f, _)| f).collect();
    let mut sides: Vec<Side<'_, T>> = Vec::new();
    for (half, body) in [(SplitHalf::Above, above), (SplitHalf::Below, below)] {
        if let Some(body) = body {
            sides.push(Side {
                body,
                ix: half.output_body(),
                half,
            });
        }
    }
    for s in &sides {
        halves[s.slot()].t.insert(
            name1(EntityKind::Body, node, RoleSeg::SplitBody),
            ent(0, EntityKey::Body),
        )?;
    }

    for &(f, side) in &naming.sections {
        let half = half_of(side, "section row", &f);
        let absorbed = naming
            .merge_groups
            .iter()
            .any(|(gs, g)| *gs == side && g.absorbed.contains(&f));
        if !sides
            .iter()
            .any(|s| s.half == half && (absorbed || s.body.get_face(f).is_some()))
        {
            unreachable!(
                "section face {f:?} is live in no {half:?} half and absorbed by no merge there: \
                 `SplitNaming::sections` lists the faces each side keeps, with the side its body \
                 was made on, and a merge that absorbs one keeps its row"
            );
        }
    }
    // Keys are unique across the two halves (restrictions of one
    // arena), and each side's joins keep their order, so one chase
    // over both sides' rows is each side's.
    let joins: Vec<topo::EdgeJoin> = naming.edge_joins.iter().map(|&(_, j)| j).collect();
    let covers = topo::join_covers(&joins);
    let keeps = KeepsReading {
        sides: &sides,
        target_node,
        target_table,
        naming,
        target_body,
        covers: &covers,
    };
    let mut merged = name_split_merges(node, &mut halves, &sides, naming, &keeps, target_body)?;
    name_split_planes(&mut halves, &sides, naming, &mut merged, &keeps)?;
    name_split_faces(
        node,
        &mut halves,
        &sides,
        frag_rows,
        &section_keys,
        &merged,
        &keeps,
        target_body,
    )?;
    for h in &mut halves {
        h.tie.flush(&mut h.t)?;
    }
    name_split_edges_vertices(
        node,
        &mut halves,
        &sides,
        naming,
        &merged,
        &joins,
        &covers,
        &keeps,
        target_body,
    )?;
    for h in &mut halves {
        h.tie.flush(&mut h.t)?;
    }

    for s in &sides {
        let h = &mut halves[s.slot()];
        h.t = super::emit::finish(std::mem::take(&mut h.t), s.body, 0)?;
    }
    let [mut above, mut below] = halves;
    above.t.keep_left_of_half(target_table, &below.t);
    below.t.keep_left_of_half(target_table, &above.t);
    Ok([above, below].map(|h| Emitted::new(h.t, h.rec, EdgeDescent::default())))
}

/// The half a split's record names by its side; `row` is the record's
/// entry, for the panic.
///
/// # Panics
///
/// Where `record` names the side `On`: `topo::splitting` writes each
/// section, join and merge row with the side whose body it was made
/// on, `Above` or `Below`.
#[track_caller]
fn half_of(side: PlaneSide, record: &'static str, row: &dyn core::fmt::Debug) -> SplitHalf {
    match side {
        PlaneSide::Above => SplitHalf::Above,
        PlaneSide::Below => SplitHalf::Below,
        PlaneSide::On => unreachable!(
            "{record} {row:?} names the side On: a split records each section, join and merge \
             with the side whose body it was made on, Above or Below"
        ),
    }
}

/// The parent of faces a split's merge linked ([`SplitNaming::merge_groups`]),
/// or of the plane's pieces: its `Merged` name, whether it descends from
/// a tie, and the operand faces among its constituents.
struct MergedFace {
    name: NameRef,
    tied: bool,
    operand_faces: BTreeSet<FaceKey>,
}

/// What [`name_split_merges`] named: each face a merge kept, by its
/// parent (`kept`), and every face of a merged parent, kept or a piece
/// that never merged (`held`); and in each half, the parent that holds
/// the plane (`plane`), whose faces [`name_split_planes`] names.
#[derive(Default)]
struct SplitMerges {
    kept: BTreeMap<FaceKey, MergedFace>,
    held: BTreeMap<FaceKey, MergedFace>,
    plane: [Option<PlaneParent>; 2],
}

/// A half's parent that holds the tool plane: its name, whether it
/// descends from a tie, and its faces in the half.
struct PlaneParent {
    name: StableName,
    tied: bool,
    members: Vec<FaceKey>,
}

impl SplitMerges {
    /// The parent `face` is cited by, as a seam cites the face beside it
    /// (N3): a merged parent's `Merged` set, else the operand face it
    /// descends from; and whether that descends from a tie.
    fn parent_of(
        &self,
        face: FaceKey,
        naming: &SplitNaming,
        target_node: RecipeNodeId,
        target_table: &NameTable,
    ) -> Result<(NameRef, bool), NamingError> {
        if let Some(held) = self.held.get(&face) {
            return Ok((held.name.clone(), held.tied));
        }
        let root = naming.face_fragments.root(face);
        let up = upstream_name(target_table, target_node, ent(0, EntityKey::Face(root)))?;
        Ok((up.name, up.tied))
    }

    /// The operand faces the parent [`Self::parent_of`] names is: the
    /// one `face` descends from, or a merged parent's set.
    fn parent_faces(&self, face: FaceKey, naming: &SplitNaming) -> BTreeSet<EntityKey> {
        match self.held.get(&face) {
            Some(held) => held
                .operand_faces
                .iter()
                .map(|&f| EntityKey::Face(f))
                .collect(),
            None => BTreeSet::from([EntityKey::Face(naming.face_fragments.root(face))]),
        }
    }
}

/// **The parents a group of pieces descends from, each as the operand
/// entities it is** (N2: a parent is a set of entities, never a name).
/// Every pass that groups pieces by the name they are spelled from keys
/// the group by these beside the name: tied parents spelled alike stay
/// apart, so each candidate's pieces are named among themselves and an
/// undivided one keeps the bare name (N4). A merged parent is the set of
/// its operand entities, which no candidate number spells.
pub(super) type ParentEntities<K> = BTreeSet<BTreeSet<K>>;

/// The tool plane, as a split `node` names it: the bare `SectionFace`.
fn plane_name(node: RecipeNodeId) -> StableName {
    name1(EntityKind::Face, node, RoleSeg::SectionFace)
}

/// The kernel's side for a half.
fn plane_side(half: SplitHalf) -> PlaneSide {
    match half {
        SplitHalf::Above => PlaneSide::Above,
        SplitHalf::Below => PlaneSide::Below,
    }
}

/// `Merged` of `names`' constituents, flat and in name order, and
/// whether any descends from a tie.
///
/// # Errors
///
/// The upstream table's refusals.
///
/// # Panics
///
/// Where a constituent would nest: an upstream table holds merged
/// names flat, since every emitter mints them flat and panics here on
/// any other, and the loop reads each operand face's set through its
/// wrappers.
fn merged_of(
    node: RecipeNodeId,
    mut constituents: Vec<StableName>,
    ops: &BTreeSet<FaceKey>,
    target_node: RecipeNodeId,
    target_table: &NameTable,
) -> Result<(StableName, bool, Vec<NameRef>), NamingError> {
    let mut tied = false;
    let mut op_names = Vec::with_capacity(ops.len());
    for &op in ops {
        let up = upstream_name(target_table, target_node, ent(0, EntityKey::Face(op)))?;
        tied |= up.tied;
        match merged::constituents_through_wrappers(&up.name) {
            Some(cs) => constituents.extend(cs),
            None => constituents.push((*up.name).clone()),
        }
        op_names.push(up.name);
    }
    if let Some(nested) = constituents
        .iter()
        .find(|c| merged::constituents_through_wrappers(c).is_some())
    {
        unreachable!(
            "{NESTED_MERGED} ({nested:?}, in split {node:?}'s merge of {ops:?}): an upstream \
             table holds merged names flat, as every emitter mints them, and this merge read \
             each operand face's set through its wrappers"
        );
    }
    let name = canonical::form(name1(EntityKind::Face, node, RoleSeg::Merged(constituents)));
    Ok((name, tied, op_names))
}

/// Names the faces of each split half's merged parents as a boolean
/// names its merged faces (N3). In each half, the faces one merge group
/// holds are linked, transitively through the operand faces they
/// descend from; a linked set is one parent, `Merged` of its operand
/// faces' names, flat and in name order. Every face of that half
/// descending from the parent, a merge's kept face or a piece of one of
/// its operand faces, is a face of it: one is the parent's bare name,
/// several are qualified by `Keeps` over the boundary edges of the
/// parent's operand faces (N2).
///
/// A group whose pieces descend from one operand face merges no several:
/// [`name_split_faces`] names it as any piece of that face.
///
/// The plane links the groups that hold a section as an operand face
/// links its pieces (`SplitNaming::plane_pieces`): that parent is
/// `Merged` of the plane, by the bare `SectionFace` once, and the
/// operand faces it absorbed, or the bare plane where it absorbed none.
/// Its faces are every face of the half holding part of the plane, and
/// [`name_split_planes`] names them.
///
/// # Errors
///
/// The upstream table's and the name table's refusals.
///
/// # Panics
///
/// Where a merged name would nest ([`merged_of`]), or a merge's kept
/// face is live in no half its record names.
fn name_split_merges<T: Decide>(
    node: RecipeNodeId,
    halves: &mut [HalfNames; 2],
    sides: &[Side<'_, T>],
    naming: &SplitNaming,
    keeps: &KeepsReading<'_, '_, T>,
    target_body: &Body<T>,
) -> Result<SplitMerges, NamingError> {
    let (target_node, target_table) = (keeps.target_node, keeps.target_table);
    // A linked set: its operand faces, its kept faces.
    type Linked = (BTreeSet<FaceKey>, Vec<FaceKey>);
    // A named parent: its name, whether it descends from a tie, its
    // operand faces, its kept faces and its faces in the half.
    type Named = (
        StableName,
        bool,
        BTreeSet<FaceKey>,
        Vec<FaceKey>,
        Vec<FaceKey>,
    );
    let frag_rows = &naming.face_fragments;
    let mut out = SplitMerges::default();
    for s in sides {
        let plane = naming.plane_pieces(plane_side(s.half), s.body);
        let mut linked: Vec<Linked> = Vec::new();
        for (side, g) in &naming.merge_groups {
            if half_of(*side, "split merge row", g) != s.half {
                continue;
            }
            if s.body.get_face(g.kept).is_none() {
                unreachable!(
                    "a split merge's kept face {:?} is not live in the {:?} half its row names: \
                     `SplitNaming::merge_groups` records each group with the side whose body the \
                     merge ran on, and the kept face holds the group there",
                    g.kept, s.half
                );
            }
            if plane.kept.contains(&g.kept) {
                continue;
            }
            let mut set: Linked = (BTreeSet::new(), vec![g.kept]);
            for &c in core::iter::once(&g.kept).chain(&g.absorbed) {
                set.0.insert(frag_rows.root(c));
            }
            let (meets, rest): (Vec<Linked>, Vec<Linked>) =
                linked.into_iter().partition(|l| !l.0.is_disjoint(&set.0));
            for (ops, kept) in meets {
                set.0.extend(ops);
                set.1.extend(kept);
            }
            linked = rest;
            linked.push(set);
        }
        let mut parents: Vec<Named> = Vec::new();
        for (ops, kept) in linked {
            // Pieces of one operand face, glued: a set of one is that one
            // (N3), so the face is a piece of it ([`name_split_faces`]).
            if ops.len() == 1 {
                continue;
            }
            let (name, tied, op_names) =
                merged_of(node, Vec::new(), &ops, target_node, target_table)?;
            let held_by = |f: FaceKey| {
                kept.contains(&f)
                    || (!naming.holds_section(f)
                        && !naming.merge_groups.iter().any(|(_, g)| g.kept == f)
                        && ops.contains(&frag_rows.root(f)))
            };
            let members: Vec<FaceKey> = s
                .body
                .faces()
                .map(|(f, _)| f)
                .filter(|&f| held_by(f))
                .collect();
            let h = &mut halves[s.slot()];
            let ents: Vec<_> = members
                .iter()
                .map(|&f| ent(0, EntityKey::Face(f)))
                .collect();
            h.rec.record(&name, ents.clone(), Parent::Elsewhere);
            for op_name in &op_names {
                h.rec.record(
                    &split_base(node, op_name.clone()),
                    ents.clone(),
                    Parent::Elsewhere,
                );
            }
            if let [f] = members.as_slice() {
                put(
                    &mut h.t,
                    &mut h.tie,
                    tied,
                    name.clone(),
                    ent(0, EntityKey::Face(*f)),
                )?;
            } else {
                let boundary = operand_boundary(target_body, ops.iter().copied());
                let mut pieces = Vec::with_capacity(members.len());
                for &f in &members {
                    let edges = face_edges(s.body, f);
                    pieces.push((
                        keeps.of(s.body, edges, &boundary)?,
                        ent(0, EntityKey::Face(f)),
                    ));
                }
                mint_qualified(&mut h.t, &mut h.tie, tied, &name, pieces)?;
            }
            parents.push((name, tied, ops, kept, members));
        }
        if !plane.faces.is_empty() {
            let (name, tied, op_names) = if plane.roots.is_empty() {
                (plane_name(node), false, Vec::new())
            } else {
                merged_of(
                    node,
                    vec![plane_name(node)],
                    &plane.roots,
                    target_node,
                    target_table,
                )?
            };
            let h = &mut halves[s.slot()];
            let ents: Vec<_> = plane
                .faces
                .iter()
                .map(|&f| ent(0, EntityKey::Face(f)))
                .collect();
            h.rec
                .record(&plane_name(node), ents.clone(), Parent::Elsewhere);
            if !plane.roots.is_empty() {
                h.rec.record(&name, ents.clone(), Parent::Elsewhere);
            }
            for op_name in &op_names {
                h.rec.record(
                    &split_base(node, op_name.clone()),
                    ents.clone(),
                    Parent::Elsewhere,
                );
            }
            if !plane.kept.is_empty() {
                parents.push((
                    name.clone(),
                    tied,
                    plane.roots.clone(),
                    plane.kept.iter().copied().collect(),
                    plane.faces.clone(),
                ));
            }
            out.plane[s.slot()] = Some(PlaneParent {
                name,
                tied,
                members: plane.faces,
            });
        }
        for (name, tied, ops, kept, members) in parents {
            let name = NameRef::new(name);
            for &f in &members {
                out.held.insert(
                    f,
                    MergedFace {
                        name: name.clone(),
                        tied,
                        operand_faces: ops.clone(),
                    },
                );
            }
            for f in kept {
                out.kept.insert(
                    f,
                    MergedFace {
                        name: name.clone(),
                        tied,
                        operand_faces: ops.clone(),
                    },
                );
            }
        }
    }
    Ok(out)
}

/// Names each split half's pieces of the tool plane (N2, a Split's
/// section faces), the faces of the parent [`name_split_merges`] left in
/// `merged.plane`. One piece is the parent's bare name; several are each
/// qualified by `Borders` over their walls
/// ([`plane_pieces::plane_walls`]), each wall cited by its parent as a
/// section chord cites the face it crosses, and a piece descends from a
/// tie where its parent or one of its walls does.
///
/// # Errors
///
/// The walls' parents' reading, and the table's refusals.
fn name_split_planes<T: Decide>(
    halves: &mut [HalfNames; 2],
    sides: &[Side<'_, T>],
    naming: &SplitNaming,
    merged: &mut SplitMerges,
    keeps: &KeepsReading<'_, '_, T>,
) -> Result<(), NamingError> {
    let (target_node, target_table) = (keeps.target_node, keeps.target_table);
    for s in sides {
        let slot = s.slot();
        let Some(parent) = merged.plane[slot].take() else {
            continue;
        };
        let h = &mut halves[slot];
        match parent.members.as_slice() {
            [] => {}
            [one] => put(
                &mut h.t,
                &mut h.tie,
                parent.tied,
                parent.name,
                ent(0, EntityKey::Face(*one)),
            )?,
            pieces => {
                let mut tied_walls: BTreeSet<StableName> = BTreeSet::new();
                let walls = plane_pieces::plane_walls(s.body, pieces, &naming.islands, |across| {
                    let (name, t) = merged.parent_of(across, naming, target_node, target_table)?;
                    let name = (*name).clone();
                    if t {
                        tied_walls.insert(name.clone());
                    }
                    Ok(name)
                })?;
                let mut by_walls: BTreeMap<Vec<StableName>, Vec<FaceKey>> = BTreeMap::new();
                for (set, &f) in walls.into_iter().zip(pieces) {
                    by_walls
                        .entry(set.into_iter().collect())
                        .or_default()
                        .push(f);
                }
                for (walls, faces) in by_walls {
                    let tied = parent.tied || walls.iter().any(|w| tied_walls.contains(w));
                    let mut name = parent.name.clone();
                    name.path.push(RoleSeg::Fragment(Qualifier::Borders(walls)));
                    let ents = faces.iter().map(|&f| ent(0, EntityKey::Face(f))).collect();
                    mint_candidates(&mut h.t, &mut h.tie, tied, canonical::form(name), ents)?;
                }
            }
        }
    }
    Ok(())
}

/// Chord edges: every boundary edge of `body`'s section faces, with the
/// operand face across it. Every face of `sections` is a live face of
/// `body`: its one caller, [`split_chords`], reads them off
/// `body.faces()` in the same call.
///
/// The walk is half-edge → mate → mate's loop → face, by hand, because
/// each hop panics in its own words; `Body::face_of_half_edge` answers
/// the last two hops as one `None`. `walk_tests` in [`super::emit`]
/// drives each hop's panic through a body with that hop's entity
/// removed.
///
/// # Panics
///
/// Where a hop does not resolve: the face is live (above), and each hop
/// reads a record of a body every
/// door keeps tier-1-valid, which mates every half-edge with a live one
/// in a live loop.
pub(super) fn chord_faces<T: geom_core::Real>(
    body: &Body<T>,
    sections: &[(FaceKey, PlaneSide)],
    section_keys: &BTreeSet<FaceKey>,
) -> BTreeMap<EdgeKey, FaceKey> {
    const TIER1: &str =
        "a tier-1-valid body mates every half-edge with a live half-edge in a live loop";
    let mut chord_faces: BTreeMap<EdgeKey, FaceKey> = BTreeMap::new();
    for &(sf, _) in sections {
        if !section_keys.contains(&sf) {
            continue;
        }
        for he in face_half_edges(body, sf) {
            let Some(mate) = body.mate(he) else {
                unreachable!("chord mate missing: half-edge {he:?} of section face {sf:?}; {TIER1}")
            };
            let Some(mate_he) = body.get_half_edge(mate) else {
                unreachable!(
                    "chord mate dangling: mate {mate:?} of half-edge {he:?} of section face \
                     {sf:?}; {TIER1}"
                )
            };
            let Some(other) = body.get_loop(mate_he.parent_loop) else {
                unreachable!(
                    "chord loop dangling: loop {:?} of mate {mate:?} of section face {sf:?}; \
                     {TIER1}",
                    mate_he.parent_loop
                )
            };
            chord_faces.insert(mate_he.edge, other.face);
        }
    }
    chord_faces
}

/// Why no edge lies between two faces the cut drew: each split half
/// ends with maximal faces (`topo::splitting`'s `end_maximal`, which
/// merges every coplanar pair across an edge, and two faces in the
/// plane are one), so none survives.
const BETWEEN_SECTIONS: &str = "each split half ends with maximal faces, and two faces in the tool \
                                plane across one edge are merged into one";

/// Whether edge `e` of a split half `body`, whose stretch along `root`
/// this asks of, is that operand edge there, or a piece of it. In the plane
/// it is only where both its faces descend from the operand edge's two faces
/// (N2): otherwise the cut drew that stretch, and it is a chord of the face
/// it crosses, though it lies along an operand edge. Off the plane the cut
/// draws nothing, so it always is. A face the merge kept descends
/// from the operand faces it holds, and one that holds the plane alone from
/// none.
///
/// # Panics
///
/// Where `e` is not live in `body`, or the target table names `root` and
/// the target body does not hold it.
fn lies_as_operand_edge<T: Decide>(
    body: &Body<T>,
    e: EdgeKey,
    root: EdgeKey,
    naming: &SplitNaming,
    target_table: &NameTable,
    target_body: &Body<T>,
) -> bool {
    let (g0, g1) = live_edge_sides(body, e, "the half's own edge walk read it");
    if !naming.holds_section(g0) && !naming.holds_section(g1) {
        return true;
    }
    if target_table
        .name_of(&ent(0, EntityKey::Edge(root)))
        .is_none()
    {
        return false;
    }
    let section = |f: FaceKey| naming.sections.iter().any(|&(s, _)| s == f);
    let descends = |g: FaceKey, from: FaceKey| {
        let held = naming.merge_groups.iter().filter(|(_, m)| m.kept == g);
        let absorbed = held.flat_map(|(_, m)| m.absorbed.iter().copied());
        core::iter::once(g)
            .chain(absorbed)
            .any(|f| !section(f) && naming.face_fragments.root(f) == from)
    };
    let (fa, fb) = live_edge_sides(
        target_body,
        root,
        "the target table names it, and a table names its own body's live entities",
    );
    (descends(g0, fa) && descends(g1, fb)) || (descends(g0, fb) && descends(g1, fa))
}

/// A split half's section chords: each edge of `body` bounding a face
/// the cut drew (`SplitNaming::holds_section`), with the operand face
/// across it, but for one that is an operand edge lying in the plane, for
/// all of it or for part. `joined` says which a joined edge is, and
/// [`lies_as_operand_edge`] any other.
///
/// # Panics
///
/// Where an edge lies between two faces the cut drew
/// ([`BETWEEN_SECTIONS`]), or a live edge's two faces do not read.
fn split_chords<T: Decide>(
    body: &Body<T>,
    naming: &SplitNaming,
    joined: &BTreeMap<EdgeKey, Joined>,
    root_of: &BTreeMap<EdgeKey, EdgeKey>,
    target_table: &NameTable,
    target_body: &Body<T>,
) -> BTreeMap<EdgeKey, FaceKey> {
    let holders: Vec<(FaceKey, PlaneSide)> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| naming.holds_section(f))
        .map(|f| (f, PlaneSide::On))
        .collect();
    let keys: BTreeSet<FaceKey> = holders.iter().map(|&(f, _)| f).collect();
    let mut out = BTreeMap::new();
    for (e, other) in chord_faces(body, &holders, &keys) {
        if keys.contains(&other) {
            unreachable!(
                "section chord {e:?} lies between two faces the cut drew: {BETWEEN_SECTIONS}"
            );
        }
        let chord = match joined.get(&e) {
            Some(joined) => matches!(joined, Joined::Chord),
            None => {
                let root = root_of[&e];
                !lies_as_operand_edge(body, e, root, naming, target_table, target_body)
            }
        };
        if chord {
            out.insert(e, other);
        }
    }
    out
}

/// What an edge that a split's closing join made is, read off the join
/// records (`SplitNaming::edge_joins`) by the input cells its cover lies
/// along (`topo::join_covers`, each covered edge chased to its operand
/// root through `SplitNaming::joined_lineage`). Every stretch of a cover is
/// an operand edge's or one that the cut drew ([`lies_as_operand_edge`]),
/// and each variant but the first states what the operand edges come to.
#[derive(Clone)]
enum Joined {
    /// The cut drew it all: a chord of the face across from the section.
    Chord,
    /// The cover lies along part of one operand edge whose other pieces
    /// live on: a piece of that edge.
    Piece,
    /// The cover lies along exactly one operand edge, and no other live
    /// edge of either side descends from it: the edge IS that operand
    /// edge, cut and joined back whole, and takes its own name.
    Whole { up: Upstream },
    /// The cover lies along several whole operand edges: the `Merged`
    /// set of their names.
    Set { name: StableName, tied: bool },
    /// The cover lies along several operand edges, part of one or more
    /// of them: a piece of their `Merged` set, qualified by its ends
    /// where the half holds several.
    SetPiece {
        name: StableName,
        tied: bool,
        roots: Vec<EdgeKey>,
    },
    /// The cover lies along operand edges for part, and the cut drew the
    /// rest: named from its two faces, as a seam is.
    Seam {
        name: StableName,
        tied: bool,
        parents: ParentEntities<EntityKey>,
    },
}

/// What each joined edge of both sides is ([`Joined`]), a row for every
/// edge that a join left.
#[allow(clippy::too_many_arguments)]
fn split_joined_readings<T: Decide>(
    node: RecipeNodeId,
    sides: &[Side<'_, T>],
    naming: &SplitNaming,
    merged: &SplitMerges,
    root_of: &BTreeMap<EdgeKey, EdgeKey>,
    (joins, covers): (&[topo::EdgeJoin], &BTreeMap<EdgeKey, Vec<EdgeKey>>),
    target_node: RecipeNodeId,
    target_table: &NameTable,
    target_body: &Body<T>,
) -> Result<BTreeMap<EdgeKey, Joined>, NamingError> {
    let lineage = &naming.joined_lineage;
    // Each record states the half it was made on: the edge it leaves
    // lives there.
    for &(side, j) in &naming.edge_joins {
        let half = half_of(side, "split join row", &j);
        let left = topo::joined_edge(joins, j.kept);
        if !sides
            .iter()
            .any(|sb| sb.half == half && sb.body.get_edge(left).is_some())
        {
            unreachable!(
                "the edge {left:?} a split's join {j:?} left is not live in the {half:?} half its \
                 row names: `SplitNaming::edge_joins` records each join with the side whose body \
                 it was made on, and the joins after it on that side keep or rejoin its edge there"
            );
        }
    }
    let mut out = BTreeMap::new();
    for (&kept, cover) in covers {
        if !sides.iter().any(|sb| sb.body.get_edge(kept).is_some()) {
            unreachable!(
                "a split join's cover {kept:?} is live in neither half: `topo::join_covers` keys \
                 each cover by the edge its joins left, and each join's row was just found to \
                 leave that edge live in its half"
            );
        }
        let body = half_holding(sides, kept);
        let mut roots = BTreeSet::new();
        let mut drawn = false;
        for &c in cover {
            let root = chase_split_lineage(sides, target_table, lineage, c);
            if lies_as_operand_edge(body, kept, root, naming, target_table, target_body) {
                roots.insert(root);
            } else {
                drawn = true;
            }
        }
        if roots.is_empty() {
            out.insert(kept, Joined::Chord);
            continue;
        }
        if drawn {
            let (f0, f1) = live_edge_sides(body, kept, "the half it was found in holds it");
            let mut sides = Vec::with_capacity(2);
            for f in [f0, f1] {
                sides.push(merged.parent_of(f, naming, target_node, target_table)?);
            }
            sides.sort_by(|a, b| a.0.cmp(&b.0));
            let tied = sides.iter().any(|&(_, tied)| tied);
            let [a, b] = [0, 1].map(|i: usize| sides[i].0.clone());
            let seam = Joined::Seam {
                name: canonical::form(name1(EntityKind::Edge, node, RoleSeg::Seam { a, b })),
                tied,
                parents: [f0, f1]
                    .map(|f| merged.parent_faces(f, naming))
                    .into_iter()
                    .collect(),
            };
            out.insert(kept, seam);
            continue;
        }
        // Whole: no other live edge of either side descends from the root.
        let whole = |r: EdgeKey| root_of.iter().all(|(&e, &er)| er != r || e == kept);
        match roots.into_iter().collect::<Vec<_>>().as_slice() {
            [r] if whole(*r) => {
                let up = upstream_name(target_table, target_node, ent(0, EntityKey::Edge(*r)))?;
                out.insert(kept, Joined::Whole { up });
            }
            [_] => {
                out.insert(kept, Joined::Piece);
            }
            several => {
                let mut names = Vec::with_capacity(several.len());
                for &r in several {
                    let up = upstream_name(target_table, target_node, ent(0, EntityKey::Edge(r)))?;
                    names.push(((*up.name).clone(), up.tied));
                }
                let (name, tied) = super::join_names::joined_name(node, names);
                // Along part of an operand edge whose other parts live
                // on: a piece of the set, told from its siblings by its
                // ends, as a union's flush rim is.
                let joined = if several.iter().all(|&r| whole(r)) {
                    Joined::Set { name, tied }
                } else {
                    Joined::SetPiece {
                        name,
                        tied,
                        roots: several.to_vec(),
                    }
                };
                out.insert(kept, joined);
            }
        }
    }
    Ok(out)
}

/// The half that holds `kept`, an edge a split's join left.
///
/// # Panics
///
/// Where neither does: [`split_joined_readings`] finds each live before it
/// asks.
fn half_holding<'a, T: Decide>(sides: &[Side<'a, T>], kept: EdgeKey) -> &'a Body<T> {
    let mut halves = sides.iter().map(|s| s.body);
    halves
        .find(|b| b.get_edge(kept).is_some())
        .unwrap_or_else(|| {
            unreachable!(
                "a split join's cover {kept:?} is live in neither half: `split_joined_readings` \
                 found it live before reading it"
            )
        })
}

/// Split edges + vertices: pass-through, `SectionEdge` (chords),
/// `SplitFragment` (crossing-cut operand edges), `CrossingVertex`,
/// `OnToolVertex`. The edges are grouped by their parent first, the
/// vertices named from those parents, and then several pieces of one
/// parent qualified by their ends ([`name_edge_pieces`]).
#[allow(clippy::too_many_arguments)]
fn name_split_edges_vertices<T: Decide>(
    node: RecipeNodeId,
    halves: &mut [HalfNames; 2],
    sides: &[Side<'_, T>],
    naming: &SplitNaming,
    merged: &SplitMerges,
    joins: &[topo::EdgeJoin],
    covers: &BTreeMap<EdgeKey, Vec<EdgeKey>>,
    keeps: &KeepsReading<'_, '_, T>,
    target_body: &Body<T>,
) -> Result<(), NamingError> {
    let (target_node, target_table) = (keeps.target_node, keeps.target_table);
    let copy_to_original: BTreeMap<VertexKey, VertexKey> =
        naming.vertex_copies.rows().iter().copied().collect();
    // (side, base, parents) → (from a tie, the side's edges under it).
    type GroupKey = (usize, StableName, ParentEntities<EntityKey>);
    let mut edge_groups: BTreeMap<GroupKey, (bool, Vec<EdgeKey>)> = BTreeMap::new();
    // Every live edge's operand root, once, on both sides.
    let mut root_of: BTreeMap<EdgeKey, EdgeKey> = BTreeMap::new();
    for sb in sides {
        for (e, _) in sb.body.edges() {
            root_of.insert(
                e,
                chase_split_lineage(sides, target_table, &naming.joined_lineage, e),
            );
        }
    }
    // A divided parent is collected across BOTH sides first: a
    // kept-key first child looks like an intact operand edge in ITS
    // side alone. FRESH children only: an edge the target table already
    // names is the target's own entity, not a product of THIS split. A
    // child that a half's merge or join killed divided it as well.
    let fresh = |e: EdgeKey| target_table.name_of(&ent(0, EntityKey::Edge(e))).is_none();
    let divided_edges: BTreeSet<EdgeKey> = sides
        .iter()
        .flat_map(|sb| sb.body.edges().map(|(e, _)| e))
        .filter(|&e| {
            fresh(e)
                && sides.iter().any(|sb| {
                    matches!(
                        sb.body.edge_provenance_of(e),
                        Some(Provenance::SplitEdge { .. })
                    )
                })
        })
        .map(|e| root_of[&e])
        .chain(
            (naming.joined_lineage.keys().copied())
                .filter(|&gone| fresh(gone))
                .map(|gone| chase_split_lineage(sides, target_table, &naming.joined_lineage, gone)),
        )
        .collect();
    let joined = split_joined_readings(
        node,
        sides,
        naming,
        merged,
        &root_of,
        (joins, covers),
        target_node,
        target_table,
        target_body,
    )?;
    // Each vertex a fusion kept → the vertices fused into it.
    let mut fused_into: BTreeMap<VertexKey, Vec<VertexKey>> = BTreeMap::new();
    for &(dead, _) in naming.vertex_fusions.rows() {
        fused_into
            .entry(naming.vertex_fusions.survivor(dead))
            .or_default()
            .push(dead);
    }
    // The vertex `v` stands for: itself, or the original its null-pair copy
    // rows end at. A vertex a fusion of a pinch's cones kept stands for each
    // vertex fused into it too (`SplitNaming::vertex_fusions`), and takes
    // the one of those the target names least, whichever key survived.
    let stands_for = |v: VertexKey| {
        fused_into
            .get(&v)
            .map_or(Ok(naming.vertex_copies.root(v)), |dead| {
                least_named(
                    core::iter::once(v)
                        .chain(dead.iter().copied())
                        .map(|k| naming.vertex_copies.root(k)),
                    target_table,
                    target_node,
                )
            })
    };
    let crossings = split_crossings(sides, naming, target_body, &stands_for)?;
    for s in sides {
        let slot = s.slot();
        let body = s.body;
        let HalfNames { t, tie, .. } = &mut halves[slot];
        let chord_faces = split_chords(body, naming, &joined, &root_of, target_table, target_body);
        // Chord edges named by the operand face their section boundary
        // runs across. A section line that re-enters ONE operand face
        // (an inner loop, or any non-convex face) cuts several chords
        // `SectionEdge{side, face}` spells alike: pieces of one parent,
        // told apart by their ends like any other (N2).
        for (&e, &other) in &chord_faces {
            let (parent, tied) = merged.parent_of(other, naming, target_node, target_table)?;
            let name = name1(
                EntityKind::Edge,
                node,
                RoleSeg::SectionEdge { face: parent },
            );
            let parents = BTreeSet::from([merged.parent_faces(other, naming)]);
            let group = edge_groups.entry((slot, name, parents)).or_default();
            group.0 |= tied;
            group.1.push(e);
        }
        // Remaining edges: pass-through or crossing-cut fragments.
        for (e, _) in body.edges() {
            match joined.get(&e) {
                // A joined edge whose cover lies along whole operand
                // edges: the one's own name, or the set of them.
                Some(Joined::Whole { up, .. }) => {
                    tie.carry(up.clone(), ent(0, EntityKey::Edge(e)))?;
                    continue;
                }
                Some(Joined::Set { name, tied, .. }) => {
                    put(t, tie, *tied, name.clone(), ent(0, EntityKey::Edge(e)))?;
                    continue;
                }
                // Several seams of one pair of faces in the half are
                // told apart by their ends, as a boolean's seam pieces
                // are.
                Some(Joined::Seam {
                    name,
                    tied,
                    parents,
                }) => {
                    let group = edge_groups
                        .entry((slot, name.clone(), parents.clone()))
                        .or_default();
                    group.0 |= *tied;
                    group.1.push(e);
                    continue;
                }
                Some(Joined::SetPiece { name, tied, roots }) => {
                    let parents =
                        BTreeSet::from([roots.iter().map(|&r| EntityKey::Edge(r)).collect()]);
                    let group = edge_groups
                        .entry((slot, name.clone(), parents))
                        .or_default();
                    group.0 |= *tied;
                    group.1.push(e);
                    continue;
                }
                Some(Joined::Chord | Joined::Piece) | None => {}
            }
            if chord_faces.contains_key(&e) {
                continue;
            }
            let root = root_of[&e];
            if target_table.name_of(&ent(0, EntityKey::Edge(e))).is_some()
                && !divided_edges.contains(&root)
            {
                // Intact operand edge: pass-through.
                let up = upstream_name(target_table, target_node, ent(0, EntityKey::Edge(e)))?;
                tie.carry(up, ent(0, EntityKey::Edge(e)))?;
                continue;
            }
            if target_table
                .name_of(&ent(0, EntityKey::Edge(root)))
                .is_none()
            {
                unreachable!(
                    "split edge {e:?} is no chord, no join and no intact operand edge, yet its \
                     lineage stops at {root:?}, which the target table does not name: a split \
                     mints chords of the faces it draws and pieces of the operand edges it \
                     crosses, each piece with its `SplitEdge` record"
                );
            }
            let parent = upstream_name(target_table, target_node, ent(0, EntityKey::Edge(root)))?;
            let name = name1(
                EntityKind::Edge,
                node,
                RoleSeg::SplitFragment {
                    parent: parent.name,
                },
            );
            let parents = BTreeSet::from([BTreeSet::from([EntityKey::Edge(root)])]);
            let group = edge_groups.entry((slot, name, parents)).or_default();
            group.0 |= parent.tied;
            group.1.push(e);
        }
        // Vertices. Pair membership FIRST: a vertex the tool plane
        // passed through exists as a coincident copy in BOTH halves
        // (vertex copy rows), so even an operand-named original takes
        // `OnToolVertex`, never the bare pass-through (the bare name
        // would alias across the two halves).
        let pair_originals: BTreeSet<VertexKey> = naming
            .vertex_copies
            .rows()
            .iter()
            .map(|&(_, o)| o)
            .collect();
        // Each crossing carries its sense against this half; a plane
        // crosses a straight edge at most once, and an arc it crosses
        // twice leaves crossings of both senses on each side. Several
        // of one sense on one line tie (N4).
        let mut by_line: BTreeMap<(NameRef, Sense), (bool, Vec<super::table::EntityRef>)> =
            BTreeMap::new();
        // Each crossed edge's name, and how its sense is read along it.
        let mut crossed: BTreeMap<EdgeKey, (Upstream, EdgeReading)> = BTreeMap::new();
        // Copies of an operand vertex the plane passed through, by that
        // vertex.
        let mut on_tool: BTreeMap<VertexKey, (Upstream, Vec<VertexKey>)> = BTreeMap::new();
        for (v, _) in body.vertices() {
            let is_pair_member = copy_to_original.contains_key(&v) || pair_originals.contains(&v);
            if !is_pair_member
                && target_table
                    .name_of(&ent(0, EntityKey::Vertex(v)))
                    .is_some()
            {
                let up = upstream_name(target_table, target_node, ent(0, EntityKey::Vertex(v)))?;
                tie.carry(up, ent(0, EntityKey::Vertex(v)))?;
                continue;
            }
            let src = stands_for(v)?;
            let src_name = target_table.name_of(&ent(0, EntityKey::Vertex(src)));
            // The plane through the target's conventional vertex crosses
            // its closed edge's interior there, as a plane a hair away
            // would: the vertex has no identity of its own.
            let through_conventional =
                super::emit::cut_through_conventional(target_body, src, src_name, body, v);
            if src_name.is_some() && through_conventional.is_none() {
                // The plane passed THROUGH an operand vertex: its
                // copies in this half, named below. Its own birth
                // record, if any, is the operation that made the
                // operand, never a crossing of this plane.
                match on_tool.get_mut(&src) {
                    Some((_, vs)) => vs.push(v),
                    None => {
                        let of = upstream_name(
                            target_table,
                            target_node,
                            ent(0, EntityKey::Vertex(src)),
                        )?;
                        on_tool.insert(src, (of, vec![v]));
                    }
                }
                continue;
            }
            // A vertex the split minted: the original's record lives in
            // whichever side kept it.
            // Where neither did, its kill recorded it.
            let parent_edge = through_conventional.or_else(|| {
                sides
                    .iter()
                    .find_map(|sb| match sb.body.vertex_provenance_of(src) {
                        Some(Provenance::SplitEdge { edge }) => Some(*edge),
                        _ => None,
                    })
                    .or_else(|| naming.killed_crossings.get(&src).copied())
                    .map(|e| chase_split_lineage(sides, target_table, &naming.joined_lineage, e))
            });
            let Some(parent_edge) = parent_edge else {
                unreachable!(
                    "split vertex {v:?} (standing for {src:?}) has neither a `SplitEdge` record \
                     nor an operand identity: a split mints a vertex only where the plane crosses \
                     an operand edge, recording the edge, or as a copy of an operand vertex in the \
                     plane, recorded in `SplitNaming::vertex_copies`"
                );
            };
            // Crossing vertex: minted where the plane crossed an operand
            // edge's interior.
            let (parent, reading) = match crossed.entry(parent_edge) {
                MapEntry::Occupied(at) => at.into_mut(),
                MapEntry::Vacant(at) => {
                    let parent = upstream_name(
                        target_table,
                        target_node,
                        ent(0, EntityKey::Edge(parent_edge)),
                    )?;
                    let reading =
                        edge_reading(target_body, target_table, parent_edge, &parent.name);
                    at.insert((parent, reading))
                }
            };
            let sense = crossings.sense(slot, v, (parent_edge, src))?;
            let sense = reading.read(sense, |side| NameRef::new(side.clone()))?;
            let on = by_line.entry((edge_line(&parent.name), sense)).or_default();
            on.0 |= parent.tied;
            on.1.push(ent(0, EntityKey::Vertex(v)));
        }
        for (corner, (of, copies)) in on_tool {
            let base = name1(
                EntityKind::Vertex,
                node,
                RoleSeg::OnToolVertex { of: of.name },
            );
            if let [v] = copies.as_slice() {
                put(t, tie, of.tied, base, ent(0, EntityKey::Vertex(*v)))?;
                continue;
            }
            // Several copies in this half: each by the corner's own
            // edges it is an end of a piece of here (N2's `Keeps`).
            let own: BTreeSet<EdgeKey> = live_vertex_edges(
                target_body,
                corner,
                "the target table names it, and a table names its own body's live entities",
            )
            .into_iter()
            .collect();
            let mut pieces = Vec::with_capacity(copies.len());
            for v in copies {
                let at = live_vertex_edges(body, v, "the half's own vertex walk read it");
                pieces.push((keeps.of(body, at, &own)?, ent(0, EntityKey::Vertex(v))));
            }
            mint_qualified(t, tie, of.tied, &base, pieces)?;
        }
        for ((line, sense), (tied, on)) in by_line {
            let base = name1(
                EntityKind::Vertex,
                node,
                RoleSeg::CrossingVertex { edge: line, sense },
            );
            mint_candidates(t, tie, tied, base, on)?;
        }
    }
    let mut pieces: [EdgePieces; 2] = Default::default();
    for h in halves.iter_mut() {
        h.tie.flush(&mut h.t)?;
    }
    // Each group is keyed by the slot of the side whose edges it holds.
    for s in sides {
        let slot = s.slot();
        for ((_, base, _), (from_tie, edges)) in
            edge_groups.iter().filter(|((at, ..), _)| *at == slot)
        {
            // A lone section chord is the whole of the section line
            // across its face; an operand edge's fragment is always a
            // piece of it.
            let lone = match base.path.first() {
                Some(RoleSeg::SectionEdge { .. } | RoleSeg::Merged(_) | RoleSeg::Seam { .. }) => {
                    Lone::Whole
                }
                _ => Lone::Piece,
            };
            name_edge_pieces(
                &mut pieces[slot],
                &halves[slot].t,
                *from_tie,
                &NameRef::new(base.clone()),
                (s.body, 0),
                edges,
                lone,
            );
        }
    }
    for (h, pieces) in halves.iter_mut().zip(pieces) {
        pieces.mint(&mut h.t, &mut h.tie)?;
    }
    Ok(())
}

/// The vertex of `candidates` whose name in `table` is least, or the
/// first where the table names none of them.
///
/// # Errors
///
/// [`upstream_name`]'s, where the table names a candidate it cannot
/// resolve.
fn least_named(
    mut candidates: impl Iterator<Item = VertexKey>,
    table: &NameTable,
    node: RecipeNodeId,
) -> Result<VertexKey, NamingError> {
    let Some(first) = candidates.next() else {
        unreachable!("a fused vertex stands for itself at least")
    };
    let mut least: Option<(NameRef, VertexKey)> = None;
    for k in core::iter::once(first).chain(candidates) {
        if table.name_of(&ent(0, EntityKey::Vertex(k))).is_none() {
            continue;
        }
        let name = upstream_name(table, node, ent(0, EntityKey::Vertex(k)))?.name;
        if least.as_ref().is_none_or(|(n, _)| name < *n) {
            least = Some((name, k));
        }
    }
    Ok(least.map_or(first, |(_, k)| k))
}

/// The records the senses of a split's crossings are read off
/// ([`SplitCrossings`]), each vertex by the one it `stands_for`.
///
/// # Errors
///
/// `stands_for`'s.
fn split_crossings<T: Decide>(
    sides: &[Side<'_, T>],
    naming: &SplitNaming,
    target_body: &Body<T>,
    stands_for: &impl Fn(VertexKey) -> Result<VertexKey, NamingError>,
) -> Result<SplitCrossings, NamingError> {
    let mut halves: [HalfEdges; 2] = Default::default();
    for s in sides {
        let half = &mut halves[s.slot()];
        for (e, _) in s.body.edges() {
            let (start, end) = edge_ends(s.body, e);
            let ends = [(start, stands_for(start)?), (end, stands_for(end)?)];
            half.live.insert(e, ends);
        }
        for &(side, join) in &naming.edge_joins {
            if half_of(side, "split join row", &join) == s.half {
                half.joins.push((join, stands_for(join.vertex)?));
            }
        }
    }
    let operand = target_body.edges().map(|(e, _)| {
        let (start, end) = edge_ends(target_body, e);
        (e, [start, end])
    });
    let splits = naming.edge_pieces.splits();
    Ok(SplitCrossings::of(operand, splits, halves))
}

/// **How an operand's names stand in what the operation makes** (N1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Seat {
    /// The body the operation continues, a cut's `from`: its names pass
    /// on as they are.
    Continued,
    /// A body it gathers, a cut's tool or a union fold step's side: its
    /// names are carried in under [`RoleSeg::From`], keyed by the read.
    ///
    /// The seat is asked, and never the read: `xs[1] − xs[0]` reads one
    /// variable in both.
    From(crate::VarId),
}

/// One boolean operand under naming.
pub(crate) struct OperandCtx<'a, T: Decide> {
    /// The operand's node (error context).
    pub node: RecipeNodeId,
    /// How its entities' names stand in the result.
    pub seat: Seat,
    /// Its name table (total over its body).
    pub table: &'a NameTable,
    /// Its body (the edges and faces its crossings are read on).
    pub body: &'a Body<T>,
}

/// Which operand a boolean result's key belongs to, carrying the key in
/// that operand's space — the one side type the face, edge and vertex
/// passes all speak. The side picks the table and body a key is read
/// against ([`OpSide::of`]); nothing downstream re-derives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum OpSide<K> {
    A(K),
    B(K),
}

impl<K: Copy> OpSide<K> {
    /// Operand `side`'s key `k`.
    fn on(side: topo::Operand, k: K) -> Self {
        match side {
            topo::Operand::A => OpSide::A(k),
            topo::Operand::B => OpSide::B(k),
        }
    }

    /// The operand this key is read against, and the key in its space.
    fn of<'o, 'a, T: Decide>(
        self,
        a: &'o OperandCtx<'a, T>,
        b: &'o OperandCtx<'a, T>,
    ) -> (&'o OperandCtx<'a, T>, K) {
        match self {
            OpSide::A(k) => (a, k),
            OpSide::B(k) => (b, k),
        }
    }

    /// The same side, its key mapped through `f`.
    fn map<J>(self, f: impl FnOnce(K) -> J) -> OpSide<J> {
        match self {
            OpSide::A(k) => OpSide::A(f(k)),
            OpSide::B(k) => OpSide::B(f(k)),
        }
    }

    /// The same side, carrying another key.
    fn with<J>(self, j: J) -> OpSide<J> {
        match self {
            OpSide::A(_) => OpSide::A(j),
            OpSide::B(_) => OpSide::B(j),
        }
    }

    /// The operand and the key.
    fn of_operand(self) -> (topo::Operand, K) {
        match self {
            OpSide::A(k) => (topo::Operand::A, k),
            OpSide::B(k) => (topo::Operand::B, k),
        }
    }

    /// Which operand this is, without the key — the kernel's own
    /// dataless side ([`topo::Operand`]).
    fn operand(self) -> topo::Operand {
        match self {
            OpSide::A(_) => topo::Operand::A,
            OpSide::B(_) => topo::Operand::B,
        }
    }

    /// The operand's name `inner` as the result, minted at `node`, cites
    /// it ([`Seat`]): the operand's own handle where its names pass on.
    fn cite<T: Decide>(
        self,
        node: RecipeNodeId,
        a: &OperandCtx<'_, T>,
        b: &OperandCtx<'_, T>,
        inner: &NameRef,
    ) -> NameRef {
        match self.of(a, b).0.seat {
            Seat::Continued => inner.clone(),
            Seat::From(read) => NameRef::new(name1(
                inner.kind,
                node,
                RoleSeg::From {
                    read,
                    of: inner.clone(),
                },
            )),
        }
    }

    /// [`Self::cite`] of an entity the result holds whole, with how its
    /// row is written.
    fn cite_whole<T: Decide>(
        self,
        node: RecipeNodeId,
        a: &OperandCtx<'_, T>,
        b: &OperandCtx<'_, T>,
        up: &Upstream,
    ) -> (NameRef, Lineage) {
        let lineage = match self.of(a, b).0.seat {
            Seat::Continued => up.passed(),
            Seat::From(_) => Lineage::minted(up.tied),
        };
        (self.cite(node, a, b, &up.name), lineage)
    }
}

impl OpSide<EntityKey> {
    /// Where a group whose members descend from this operand entity
    /// comes from, for the group record (`names::groups`): the A
    /// operand's entity, which a union's next fold step carries by key,
    /// or the B operand's, which no later step carries.
    fn parent(self) -> Parent {
        match self {
            OpSide::A(k) => Parent::AOperand(vec![ent(0, k)]),
            OpSide::B(_) => Parent::Elsewhere,
        }
    }
}

/// Where an operand-space key returned by [`operand_key`] lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeySpace {
    /// The operand's clone IS the result arena: the key is an arena
    /// key, and its lineage is the arena's own provenance.
    Arena,
    /// The operand was grafted in: the key is the graft's SOURCE key,
    /// read back through the graft rows.
    Graft,
}

/// **A result key read back to its operand**
/// ([`topo::BooleanNaming::operand_of`]): which operand a result-arena
/// key belongs to, its key in that operand's space, and where that key
/// lives. Every pass that reads a result key back reads it through
/// here.
///
/// # Panics
///
/// As [`topo::BooleanNaming::operand_of`].
#[track_caller]
fn operand_key<K: Copy + Ord>(
    naming: &topo::BooleanNaming,
    inv: &BTreeMap<K, K>,
    k: K,
) -> (OpSide<K>, KeySpace) {
    let (operand, key, grafted) = naming.operand_of(inv, k);
    let space = if grafted {
        KeySpace::Graft
    } else {
        KeySpace::Arena
    };
    (OpSide::on(operand, key), space)
}

/// **A boolean's graft rows read backwards**, result key → B key.
pub(crate) struct GraftInverse {
    /// Every edge key a grafted record can name: the grafted edges, and
    /// the dead-on-arrival keys standing for B edges that died before the
    /// graft. A lineage can lead to either, and a dead key looked up among
    /// the grafted ones alone would read as A's.
    pub(crate) edges: BTreeMap<EdgeKey, EdgeKey>,
    /// The grafted vertices.
    pub(crate) vertices: BTreeMap<VertexKey, VertexKey>,
}

impl GraftInverse {
    /// `naming`'s graft rows, read backwards.
    pub(crate) fn of(naming: &topo::BooleanNaming) -> Self {
        let back = |&(s, d): &(EdgeKey, EdgeKey)| (d, s);
        Self {
            edges: naming
                .graft_edges
                .iter()
                .chain(&naming.graft_dead_edges)
                .map(back)
                .collect(),
            vertices: naming.graft_vertices.iter().map(|&(s, d)| (d, s)).collect(),
        }
    }
}

/// Names a boolean result (spec D2's boolean vocabulary; N2/N3), read off
/// the kernel's record of it: its `naming`, its `holdings`, and the region
/// each discard row `lost` (`topo::BooleanBody`).
#[allow(clippy::too_many_arguments)] // the pair emitter's signature (`PairEmitter`)
pub(crate) fn name_boolean<T: geom_brep::ScalarLanes>(
    node: RecipeNodeId,
    op: topo::BooleanOp,
    body: &Body<T>,
    naming: &topo::BooleanNaming,
    holdings: &topo::Holdings,
    lost: &topo::LostRegions<T>,
    a: &OperandCtx<'_, T>,
    b: &OperandCtx<'_, T>,
    tol: Tol,
) -> Result<Emitted, NamingError> {
    let bnd = band(tol)?;
    let mut t = NameTable::new();
    let mut rec = GroupRecord::new();
    t.insert(
        name1(EntityKind::Body, node, RoleSeg::OutputBody),
        ent(0, EntityKey::Body),
    )?;

    let inv = GraftInverse::of(naming);
    let inv_vertices = &inv.vertices;
    let seam_set: BTreeSet<EdgeKey> = naming.seam_edges.iter().copied().collect();
    let inc = Incidence::of(body);

    let operand_face_name = |d: OpSide<FaceKey>| -> Result<Upstream, NamingError> {
        let (op, f) = d.of(a, b);
        upstream_name(op.table, op.node, ent(0, EntityKey::Face(f)))
    };

    // ---- Faces: each named for exactly the operand faces whose area it
    // holds (N2, N3), read off the kernel's holdings. ----
    let mut tie = TieRows::default();
    let side = |(place, f): topo::MemberFace| match place {
        0 => OpSide::A(f),
        _ => OpSide::B(f),
    };
    // Finished face → its base name, whether an operand ties it, and
    // the operand faces it holds. A face holding several is `Merged`:
    // its base is the name a `Borders` wall and a seam cite (N3), and
    // its operand faces are those a chord beside it may lie along a rim
    // of.
    let mut held_faces: BTreeMap<FaceKey, HeldFace<OpSide<FaceKey>>> = BTreeMap::new();
    // Operand face → every finished face holding its area.
    let mut held_by_face: BTreeMap<OpSide<FaceKey>, Vec<FaceKey>> = BTreeMap::new();
    for (f, _) in body.faces() {
        let holds: BTreeSet<OpSide<FaceKey>> = match read_held(holdings.of(f), Some(f))? {
            Some(fs) if !fs.is_empty() => fs.iter().map(|&m| side(m)).collect(),
            held => unreachable!(
                "finished face {f:?} has holdings {held:?}: the pair door reads every face of \
                 its result as holding at least the operand face it is a piece of \
                 (`topo::Holdings::of_records`)"
            ),
        };
        for &d in &holds {
            held_by_face.entry(d).or_default().push(f);
        }
        let mut cited = Vec::new();
        for &d in &holds {
            cited.push(d.cite_whole(node, a, b, &operand_face_name(d)?));
        }
        held_faces.insert(f, HeldFace::of(node, cited, holds));
    }
    // The operand face of a finished face that holds one.
    let descend_face = |f: FaceKey| -> Result<OpSide<FaceKey>, NamingError> {
        let holds = held_faces.get(&f).map(|h| &h.holds);
        match holds.and_then(|h| h.first()) {
            Some(&one) if holds.is_some_and(|h| h.len() == 1) => Ok(one),
            _ => unreachable!(
                "face {f:?} is read for its one operand face, and holds {holds:?}: a face that \
                 holds several is read as merged"
            ),
        }
    };
    let mut obstacles = Obstacles::new();
    obstacles.record_tool(lost.fused(), naming, |(_, f)| OpSide::B(f))?;
    obstacles.record(naming, lost, body, |row| {
        let fs = lost_held(holdings, row)?;
        let parts = lost.parts(row).into_iter();
        Ok((
            fs.iter().map(|&m| side(m)).collect(),
            parts.map(|(m, part)| (side(m), part)).collect(),
        ))
    })?;
    // A wall is cited by the base name of the face across it, as a seam
    // side is (N3).
    let wall =
        |g: FaceKey| -> Result<StableName, NamingError> { Ok((*held_faces[&g].base).clone()) };
    let held_by =
        |d: &OpSide<FaceKey>| -> Vec<FaceKey> { held_by_face.get(d).cloned().unwrap_or_default() };
    // The groups the diagnosis ladder counts: an operand face's group is
    // every face holding its area; a face holding several is its base's.
    for (d, faces) in &held_by_face {
        let root_name = operand_face_name(*d)?;
        rec.record(
            &d.cite(node, a, b, &root_name.name),
            faces.iter().map(|&f| ent(0, EntityKey::Face(f))).collect(),
            d.map(EntityKey::Face).parent(),
        );
    }
    let mut by_merged: BTreeMap<&StableName, Vec<FaceKey>> = BTreeMap::new();
    for (&f, held) in &held_faces {
        if held.holds.len() >= 2 {
            by_merged.entry(&held.base).or_default().push(f);
        }
    }
    for (name, faces) in by_merged {
        rec.record(
            name,
            faces.iter().map(|&f| ent(0, EntityKey::Face(f))).collect(),
            Parent::Elsewhere,
        );
    }
    // An operand corner the result holds as several vertices: each
    // copy's divider walls (N2), read through the faces' obstacles. The
    // corner's faces are its parent, and its pieces are the faces that
    // hold part of them (`held_by`).
    let tool_edges = ToolEdges::of(lost.fused(), naming, b.body, bnd)?;
    let corner_faces = |side: OpSide<VertexKey>| {
        let (op, k) = side.of(a, b);
        let made = match side {
            OpSide::A(_) => None,
            OpSide::B(k) => tool_edges.made_faces(k),
        };
        let faces = made.unwrap_or_else(|| {
            let at = live_vertex_faces(
                op.body,
                k,
                "its operand's table names the corner, and a table names its own body's live \
                 entities",
            );
            at.into_iter().collect()
        });
        faces.into_iter().map(move |f| side.with(f))
    };
    // Whether a face of the corner has a part at result vertex `v`.
    let corner_at = |side: OpSide<VertexKey>, v: VertexKey| {
        let there = live_vertex_faces(body, v, "it is a vertex of the result being named");
        corner_faces(side).any(|d| held_by(&d).iter().any(|f| there.contains(f)))
    };
    let corner_walls = |sides: &BTreeSet<OpSide<VertexKey>>, copies: &[VertexKey]| {
        let parent: BTreeSet<OpSide<FaceKey>> =
            sides.iter().copied().flat_map(corner_faces).collect();
        let pieces: BTreeSet<FaceKey> = parent.iter().flat_map(&held_by).collect();
        obstacles.split_corner(body, &parent, copies, &pieces, &wall)
    };

    let (edge_groups, side_holds, descent) = name_boolean_edges(
        node,
        op,
        &mut rec,
        body,
        naming,
        a,
        b,
        &inv,
        &seam_set,
        &inc,
        &descend_face,
        &operand_face_name,
        &held_faces,
        &tool_edges,
        bnd,
    )?;
    name_boolean_vertices(
        node,
        &mut t,
        &mut tie,
        &mut rec,
        body,
        naming,
        inv_vertices,
        a,
        b,
        &inc,
        &edge_groups,
        &side_holds,
        &tool_edges,
        (&corner_walls, &corner_at),
        bnd,
    )?;
    tie.flush(&mut t)?;
    let mut pieces = EdgePieces::default();
    for g in &edge_groups {
        name_edge_pieces(
            &mut pieces,
            &t,
            g.lineage,
            &g.base,
            (body, 0),
            &g.edges,
            g.lone,
        );
    }
    pieces.mint(&mut t, &mut tie)?;
    tie.flush(&mut t)?;
    // The faces come last. A vertex or an edge cites a face's base name, and
    // never what tells its pieces apart, so nothing above reads them.
    name_held_faces(&mut t, &mut tie, body, &held_faces, &obstacles, bnd)?;
    tie.flush(&mut t)?;

    if a.seat == Seat::Continued {
        t.keep_left(a.table, &descent);
    }
    let t = super::emit::finish(t, body, 0)?;
    Ok(Emitted::new(t, rec, descent))
}

/// One finished face as the per-face rule reads it (N2): its base
/// name, the one member face it holds or `Merged` of all of them, flat;
/// how a row under that name stands to a tie; and the member faces it
/// holds.
pub(super) struct HeldFace<K> {
    pub(super) base: NameRef,
    pub(super) lineage: Lineage,
    pub(super) holds: BTreeSet<K>,
}

impl<K> HeldFace<K> {
    /// A face holding the member faces `holds`, each cited as `cited`
    /// ([`held_base`]).
    fn of(node: RecipeNodeId, cited: Vec<(NameRef, Lineage)>, holds: BTreeSet<K>) -> Self {
        let (base, lineage) = match <[_; 1]>::try_from(cited) {
            Ok([one]) => one,
            Err(cited) => {
                let lineage = Lineage::minted(cited.iter().any(|(_, l)| l.tied()));
                let cited = cited.into_iter().map(|(n, _)| (*n).clone()).collect();
                (NameRef::new(held_base(node, cited)), lineage)
            }
        };
        Self {
            base,
            lineage,
            holds,
        }
    }
}

/// **The base name of a face holding the member faces `cited`**, each
/// as this boolean cites it (N2, N3): one is that name, several `Merged`
/// of them all, flat and in name order. A cited name that is itself a
/// merged face, through its wrappers, stands for its constituents, each
/// re-wrapped by that chain. The pair boolean and the union both name a
/// held face here.
pub(super) fn held_base(node: RecipeNodeId, cited: Vec<StableName>) -> StableName {
    let [one] = &cited[..] else {
        let constituents: Vec<StableName> = cited
            .into_iter()
            .flat_map(|n| merged::constituents_through_wrappers(&n).unwrap_or_else(|| vec![n]))
            .collect();
        // A member table holds merged names flat, as every emitter mints
        // them, so a constituent read through its wrappers is no merge.
        if let Some(nested) = constituents
            .iter()
            .find(|c| merged::constituents_through_wrappers(c).is_some())
        {
            unreachable!(
                "{NESTED_MERGED} ({nested:?}): a member table holds merged names flat, as every \
                 emitter mints them, and each constituent's set was read through its wrappers"
            );
        }
        return canonical::form(name1(EntityKind::Face, node, RoleSeg::Merged(constituents)));
    };
    one.clone()
}

/// **A boolean's faces, each named for exactly the member faces whose
/// area it holds** (N2, N3), the one rule of the pair boolean and the
/// union's end pass.
///
/// A face is its base name, unless another face also holds area of a
/// member face it holds: then it takes one `Fragment(Borders)` over its
/// divider walls. The walls are read over the member faces the finished
/// faces join (two are joined where one face holds both, and so on
/// through every face holding either): their lost region's obstacles
/// that border two or more of the faces holding them divide
/// ([`Obstacles::held_walls`]), and a face's walls are the faces across
/// its own edges along which it meets one. A wall is cited by the base
/// name of the face across it. A holder that meets no divider takes no
/// wall: it meets the others along edges inside the held region, where
/// what they hold differs and its base tells it apart. One that meets
/// no divider beside a holder of exactly what it holds refuses: the
/// member faces they share are connected, so what lies between them is
/// region they lost, which the kernel did not record. So do two faces
/// one name does not tell apart where one met no divider; otherwise
/// such faces are the tie.
pub(super) fn name_held_faces<T: geom_brep::ScalarLanes, K: Ord + Clone>(
    t: &mut NameTable,
    tie: &mut TieRows,
    body: &Body<T>,
    faces: &BTreeMap<FaceKey, HeldFace<K>>,
    obstacles: &Obstacles<K, T>,
    bnd: geom_core::Band,
) -> Result<(), NamingError> {
    // Member face → its place, and each place's holders.
    let mut place: BTreeMap<&K, usize> = BTreeMap::new();
    let mut holders: Vec<Vec<FaceKey>> = Vec::new();
    let mut join = super::least_root::LeastRoot::new();
    for (&f, held) in faces {
        let mut first = None;
        for m in &held.holds {
            let i = *place.entry(m).or_insert_with(|| {
                holders.push(Vec::new());
                holders.len() - 1
            });
            holders[i].push(f);
            join.insert(i);
            if let Some(j) = first {
                join.join(i, j);
            }
            first.get_or_insert(i);
        }
    }
    // The joined member faces, by root, and the faces holding them.
    let mut joined: BTreeMap<usize, (BTreeSet<K>, BTreeSet<FaceKey>)> = BTreeMap::new();
    for (&m, &i) in &place {
        let slot = joined.entry(join.root(i)).or_default();
        slot.0.insert(m.clone());
        slot.1.extend(holders[i].iter().copied());
    }
    let wall = |g: FaceKey| -> Result<StableName, NamingError> {
        Ok(faces
            .get(&g)
            .unwrap_or_else(|| {
                unreachable!(
                    "wall {g:?} is no face of the boolean's body: a wall is a face across a \
                     piece's boundary edge"
                )
            })
            .base
            .name()
            .clone())
    };
    // A face shares a member face with another exactly where its joined
    // member faces have two or more holders.
    let mut walls: BTreeMap<FaceKey, BTreeSet<StableName>> = BTreeMap::new();
    let mut undivided: BTreeSet<FaceKey> = BTreeSet::new();
    for (held, pieces) in joined.values() {
        if pieces.len() < 2 {
            continue;
        }
        let pieces: Vec<FaceKey> = pieces.iter().copied().collect();
        let read = obstacles.held_walls(body, held, &pieces, bnd, &wall)?;
        for (ws, &f) in read.into_iter().zip(&pieces) {
            if !ws.is_empty() {
                walls.insert(f, ws);
                continue;
            }
            // A holder meeting no divider is told apart by its base, so
            // another holding exactly what it holds leaves region between
            // them the kernel lost without recording it.
            if pieces
                .iter()
                .any(|&g| g != f && faces[&g].holds == faces[&f].holds)
            {
                return Err(NamingError::Emission {
                    what: "a piece of a face held as several borders no recorded discard \
                           between them",
                });
            }
            undivided.insert(f);
        }
    }
    let mut named: BTreeMap<NameRef, Vec<(Lineage, EntityRef)>> = BTreeMap::new();
    for (&f, held) in faces {
        let (name, lineage) = match walls.remove(&f) {
            None => (held.base.clone(), held.lineage),
            Some(ws) => {
                let mut name = (*held.base).clone();
                name.path.push(RoleSeg::Fragment(Qualifier::Borders(
                    ws.into_iter().collect(),
                )));
                (
                    NameRef::new(canonical::form(name)),
                    Lineage::minted(held.lineage.tied()),
                )
            }
        };
        let row = (lineage, ent(0, EntityKey::Face(f)));
        named.entry(name).or_default().push(row);
    }
    for (name, rows) in named {
        if rows.len() >= 2
            && rows
                .iter()
                .any(|(_, e)| matches!(e.key, EntityKey::Face(f) if undivided.contains(&f)))
        {
            return Err(NamingError::Emission {
                what: "a piece of a face held as several borders no recorded discard between them",
            });
        }
        mint_rows(t, tie, name, rows)?;
    }
    Ok(())
}

/// The vertices one operand corner is held as: its name, how a row under
/// it stands to a tie, and each copy with its row's entity.
pub(super) struct CornerCopies {
    pub(super) name: NameRef,
    pub(super) lineage: Lineage,
    pub(super) copies: Vec<(VertexKey, EntityRef)>,
}

/// **Operand corners, each by the vertices it is held as** (N2, N4). A
/// corner is keyed by `K`, what tells it from every other corner: at
/// the pair boolean the operand keys of one candidate of its name, at
/// the union the member corners it sits at. One held as one
/// vertex is its name, a tied one joining its name's tie with the other
/// undivided candidates. One held as several is fragments of it: each
/// copy is `Fragment(Borders)` over the divider walls `split` finds for
/// it (`Obstacles::split_corner`), so only a divided candidate's copies
/// take `Borders`, and pieces with one name, of one candidate or
/// several, tie. The pair boolean's vertex pass and the union's end pass
/// both name their corners here.
pub(super) fn name_corner_copies<K>(
    t: &mut NameTable,
    tie: &mut TieRows,
    corners: impl IntoIterator<Item = (K, CornerCopies)>,
    mut split: impl FnMut(
        &K,
        &[VertexKey],
    ) -> Result<BTreeMap<Vec<StableName>, Vec<VertexKey>>, NamingError>,
) -> Result<(), NamingError> {
    let mut pieces: BTreeMap<StableName, (bool, Vec<EntityRef>)> = BTreeMap::new();
    for (at, held) in corners {
        if let [(_, one)] = held.copies[..] {
            put(t, tie, held.lineage, held.name, one)?;
            continue;
        }
        let keys: Vec<VertexKey> = held.copies.iter().map(|&(v, _)| v).collect();
        for (walls, vs) in split(&at, &keys)? {
            let mut piece = (*held.name).clone();
            piece
                .path
                .push(RoleSeg::Fragment(Qualifier::Borders(walls)));
            let slot = pieces
                .entry(canonical::form(piece))
                .or_insert((false, Vec::new()));
            slot.0 |= held.lineage.tied();
            slot.1.extend(
                held.copies
                    .iter()
                    .filter(|(v, _)| vs.contains(v))
                    .map(|&(_, e)| e),
            );
        }
    }
    for (name, (from_tie, ents)) in pieces {
        mint_candidates(t, tie, from_tie, name, ents)?;
    }
    Ok(())
}

/// Boolean edges, grouped by parent: `Seam` for zip-minted edges,
/// `From` for operand-descended ones, and `Merged` for an edge
/// the output stage joined across several operand edges
/// ([`joined_cover`]). A group's pieces are qualified once the vertices
/// are named ([`EdgeGroup`]). Each seam side's held operand faces come
/// back with them ([`SideHolds`]), for the vertex pass, and what each
/// edge of the A operand came to.
#[allow(clippy::too_many_arguments)]
fn name_boolean_edges<T: Decide>(
    node: RecipeNodeId,
    op: topo::BooleanOp,
    rec: &mut GroupRecord,
    body: &Body<T>,
    naming: &topo::BooleanNaming,
    a: &OperandCtx<'_, T>,
    b: &OperandCtx<'_, T>,
    inv: &GraftInverse,
    seam_set: &BTreeSet<EdgeKey>,
    inc: &Incidence,
    descend_face: &impl Fn(FaceKey) -> Result<OpSide<FaceKey>, NamingError>,
    operand_face_name: &impl Fn(OpSide<FaceKey>) -> Result<Upstream, NamingError>,
    held_faces: &BTreeMap<FaceKey, HeldFace<OpSide<FaceKey>>>,
    tool_edges: &ToolEdges<'_, T>,
    bnd: geom_core::Band,
) -> Result<(Vec<EdgeGroup>, SideHolds, EdgeDescent), NamingError> {
    let bug = |what| NamingError::Emission { what };
    let (inv_edges, inv_vertices) = (&inv.edges, &inv.vertices);
    let fused = Fused::of(naming);

    // ---- Seam edges (zip-listed AND derived — see below), grouped
    // by the two parents they lie between. A derived chord between two
    // SAME-operand faces (the collinear channel-cut lane re-mints a
    // sub-edge of an operand edge as a chord) descends instead to an
    // operand edge its two parent faces share — combinatorial adjacency
    // of emitted anchors, not matching, while the pair shares one edge.
    // When it shares SEVERAL — pieces of one rim an earlier step cut, or
    // separate curves such as a half-cylinder's two lines between its
    // flat and curved faces — the chord's geometry picks the one it lies
    // within (`rim_holding`). One that lies along no edge they share is
    // their seam ([`one_operand_chord`]). ----
    /// One side of a seam: the parent of the face beside it as this
    /// node's table names it (N3) — a merged face's `Merged` set, an
    /// unmerged face's `From` its operand's read came in through —
    /// whether that descends from a tie, and the operand faces it holds.
    struct SeamSide {
        name: NameRef,
        tied: bool,
        holds: Vec<OpSide<FaceKey>>,
    }
    enum ChordKind {
        /// A seam: its two sides in name order, and the one operand both
        /// faces descend from where they do.
        Cross(SeamSide, SeamSide, Option<topo::Operand>),
        SameA(EdgeKey),
        SameB(EdgeKey),
    }
    // A seam's two sides are in name order (N3): the order spells a
    // set, and which operand a side came from is in its own name.
    let seam = |s0: SeamSide, s1: SeamSide, one: Option<topo::Operand>| {
        if s1.name < s0.name {
            ChordKind::Cross(s1, s0, one)
        } else {
            ChordKind::Cross(s0, s1, one)
        }
    };
    let plain = |d: OpSide<FaceKey>| -> Result<SeamSide, NamingError> {
        let up = operand_face_name(d)?;
        Ok(SeamSide {
            name: d.cite(node, a, b, &up.name),
            tied: up.tied,
            holds: vec![d],
        })
    };
    // A face holding several operand faces.
    let merged = |f: FaceKey| held_faces.get(&f).filter(|h| h.holds.len() >= 2);
    // A merged face's seam side is its parent, the `Merged` set, never a
    // constituent (N3). Called only for a face `merged` reads.
    let merged_side = |f: FaceKey| -> SeamSide {
        let Some(h) = merged(f) else {
            unreachable!(
                "face {f:?} holds one operand face: a chord's face is read as merged only where \
                 it holds several"
            )
        };
        SeamSide {
            name: h.base.clone(),
            tied: h.lineage.tied(),
            holds: h.holds.iter().copied().collect(),
        }
    };
    // The faces of operand `side` a merged face holds, in key order.
    let constituents_on = |f: FaceKey, side: topo::Operand| -> Vec<FaceKey> {
        let mut on: Vec<FaceKey> = merged(f)
            .into_iter()
            .flat_map(|h| &h.holds)
            .filter(|d| d.operand() == side)
            .map(|d| d.of_operand().1)
            .collect();
        on.sort_unstable();
        on.dedup();
        on
    };
    // The one operand every face a merged face holds is of, if one is.
    let only_operand = |f: FaceKey| -> Option<topo::Operand> {
        let mut ops = merged(f)
            .into_iter()
            .flat_map(|h| &h.holds)
            .map(|d| d.operand());
        let first = ops.next()?;
        ops.all(|o| o == first).then_some(first)
    };
    let same = |side: topo::Operand, rim: EdgeKey| match side {
        topo::Operand::A => ChordKind::SameA(rim),
        topo::Operand::B => ChordKind::SameB(rim),
    };

    // **The operand edge `e` was split off, or the fused seam it is a
    // piece of** ([`EdgeRoot`]), a join's kills read through the record
    // they left. The chase is decided by where the side's keys live, not
    // by which side it is: an operand whose clone IS the arena has its
    // lineage in the arena's own provenance, so its edge chases there: A
    // in an A-clone or grafted result, B in a B-clone one. A GRAFTED B
    // side chases in the result body too, since the graft forwards every
    // record into result keys, and reads the key it stops at back to B. A
    // B ancestor that died before the graft is a dead result key with a
    // `graft_dead_edges` row, so the walk still reaches it; where the
    // chain breaks at a fragment killed PRE-graft (the middle of a
    // doubly-pierced edge), the walk goes on in B's keys through the hops
    // the kill dropped (`topo::KilledSplits`). A walk that leaves the graft rows
    // is a record the graft did not forward, and refuses.
    //
    // The walk stops at the first edge of a cut's fused tool too, whose
    // key says nothing of what it is of the tool ([`ToolEdges::lies`]).
    let killed = topo::KilledSplits::of(naming);
    let root_of = |e: EdgeKey| -> Result<EdgeRoot, NamingError> {
        let mut at = e;
        while body.get_edge(at).is_none()
            && let Some(&from) = naming.killed_lineage.get(&at)
        {
            at = from;
        }
        let (side, space) = operand_key(naming, inv_edges, at);
        let (op, k) = side.of(a, b);
        let named = |k: EdgeKey| op.table.name_of(&ent(0, EntityKey::Edge(k))).is_some();
        let fused = |k: EdgeKey| side.operand() == topo::Operand::B && tool_edges.holds(k);
        let stop = |k: EdgeKey| fused(k) || named(k);
        let root = match space {
            KeySpace::Arena => chase_edge_until(body, &killed.arena, stop, k),
            KeySpace::Graft => {
                let at = body.split_root(at, |r| inv_edges.get(&r).is_none_or(|&kb| stop(kb)))?;
                let kb = inv_edges
                    .get(&at)
                    .copied()
                    .ok_or(bug("a grafted edge's split lineage left the graft rows"))?;
                chase_edge_until(b.body, &killed.graft_b, stop, kb)
            }
        };
        let lies = match side.operand() {
            topo::Operand::A => None,
            topo::Operand::B => tool_edges.lies(root)?,
        };
        Ok(match lies {
            Some(Lies::Within(l)) => EdgeRoot::Operand(OpSide::B(l.edge)),
            Some(Lies::Along { edges, .. }) => EdgeRoot::Fused(edges),
            Some(Lies::Untold) => EdgeRoot::Untold,
            None if named(root) => EdgeRoot::Operand(side.with(root)),
            None => EdgeRoot::Unnamed,
        })
    };

    // **One rule for a chord between faces of ONE operand**, merged or
    // not: the chord's rim is the one rim of that operand, between a face
    // on one side of it and a face on the other, it lies within
    // ([`rim_among`]); a merged face offers every face of that operand
    // it holds. What a reading that holds no rim means is
    // [`one_operand_chord`]'s.
    let chord_kind = |e: EdgeKey| -> Result<ChordKind, NamingError> {
        let Some(faces) = inc.edge_faces.get(&e) else {
            unreachable!(
                "seam edge {e:?} bounds no face: the incidence read every half-edge of the \
                 result, and in a tier-1-valid body each live edge has two half-edges, each in \
                 a face's loop"
            )
        };
        if faces.len() != 2 {
            return Err(NamingError::UnsupportedSeamSides {
                edge: e,
                shape: SeamSidesShape::NotTwoFaces,
            });
        }
        // An edge of a cut's fused tool that nothing tells of the tool: it
        // can run along one of the tool's edges for a part, which its two
        // faces do not say.
        let untold = op != topo::BooleanOp::Union
            && naming.fused_tool.is_some()
            && matches!(root_of(e)?, EdgeRoot::Untold);
        // A merged face beside an unmerged one. Where the merged face
        // holds a face of the other operand, the chord is a seam between
        // the merged face's parent and the unmerged face's. Where it
        // holds faces of the unmerged face's operand only, the two are
        // faces of one operand, read as two unmerged faces are.
        let kept = |side: topo::Operand| (side == topo::Operand::B).then_some(tool_edges);
        let beside = |m: FaceKey, f: FaceKey| -> Result<ChordKind, NamingError> {
            let d = descend_face(f)?;
            let side = d.operand();
            if !constituents_on(m, side.other()).is_empty() {
                return Ok(seam(plain(d)?, merged_side(m), None));
            }
            let (ctx, fd) = d.of(a, b);
            let held = constituents_on(m, side);
            let pairs: Vec<(FaceKey, FaceKey)> = held.iter().map(|&c| (c, fd)).collect();
            let shared = held.contains(&fd).then_some(fd);
            let pick = rim_among(body, e, ctx, &pairs, kept(side), bnd)?;
            Ok(match one_operand_chord(pick, e, ctx, shared, untold)? {
                OneOperand::Rim(rim) => same(side, rim),
                OneOperand::Seam => seam(merged_side(m), plain(d)?, Some(side)),
            })
        };
        // Two merged faces. Each holding faces of the same one operand,
        // the chord is read against that operand's rims as two unmerged
        // faces' is. Otherwise it is read against every rim of BOTH
        // operands between the faces they hold: one holding is a piece of
        // that rim, and none is the seam of the two parents, as a
        // crossing between them is.
        let merged_chord = |m0: FaceKey, m1: FaceKey| -> Result<ChordKind, NamingError> {
            if let (Some(x), Some(y)) = (only_operand(m0), only_operand(m1))
                && x == y
            {
                let (c0, c1) = (constituents_on(m0, x), constituents_on(m1, x));
                let pairs: Vec<(FaceKey, FaceKey)> = c0
                    .iter()
                    .flat_map(|&f0| c1.iter().map(move |&f1| (f0, f1)))
                    .collect();
                let shared = c0.iter().find(|f| c1.contains(f)).copied();
                let ctx = OpSide::on(x, ()).of(a, b).0;
                let pick = rim_among(body, e, ctx, &pairs, kept(x), bnd)?;
                return Ok(match one_operand_chord(pick, e, ctx, shared, untold)? {
                    OneOperand::Rim(rim) => same(x, rim),
                    OneOperand::Seam => seam(merged_side(m0), merged_side(m1), Some(x)),
                });
            }
            let (ca0, ca1) = (
                constituents_on(m0, topo::Operand::A),
                constituents_on(m1, topo::Operand::A),
            );
            let (cb0, cb1) = (
                constituents_on(m0, topo::Operand::B),
                constituents_on(m1, topo::Operand::B),
            );
            let sides = [
                (topo::Operand::A, a, ca0.as_slice(), ca1.as_slice()),
                (topo::Operand::B, b, cb0.as_slice(), cb1.as_slice()),
            ];
            Ok(match merged_chord_rim(body, e, sides, tool_edges, bnd)? {
                Some((side, rim)) => same(side, rim),
                None => seam(merged_side(m0), merged_side(m1), None),
            })
        };
        let merged0 = merged(faces[0]).is_some();
        let merged1 = merged(faces[1]).is_some();
        let (d0, d1) = match (merged0, merged1) {
            (false, false) => (descend_face(faces[0])?, descend_face(faces[1])?),
            (true, false) => return beside(faces[0], faces[1]),
            (false, true) => return beside(faces[1], faces[0]),
            (true, true) => return merged_chord(faces[0], faces[1]),
        };
        let ((OpSide::A(f0), OpSide::A(f1)) | (OpSide::B(f0), OpSide::B(f1))) = (d0, d1) else {
            return Ok(seam(plain(d0)?, plain(d1)?, None));
        };
        let side = d0.operand();
        let ctx = d0.of(a, b).0;
        let pick = rim_among(body, e, ctx, &[(f0, f1)], kept(side), bnd)?;
        Ok(
            match one_operand_chord(pick, e, ctx, (f0 == f1).then_some(f0), untold)? {
                OneOperand::Rim(rim) => same(side, rim),
                OneOperand::Seam => seam(plain(d0)?, plain(d1)?, Some(side)),
            },
        )
    };
    // (the two sides' names, their parents) → (descends from a tie, the
    // one operand both faces descend from, edges).
    type SeamGroup = (bool, Option<topo::Operand>, Vec<EdgeKey>);
    type SeamKey = (NameRef, NameRef, ParentEntities<OpSide<FaceKey>>);
    let mut seam_groups: BTreeMap<SeamKey, SeamGroup> = BTreeMap::new();
    // Each side's name → the operand faces it holds, which the vertex
    // pass reads a side's operand off.
    let mut side_holds: SideHolds = BTreeMap::new();
    // One pair of parents is one seam, so its edges agree on whether
    // both faces are one operand's; a pair that disagrees is two seams
    // spelled alike, which the group cannot hold.
    let mut add_seam = |fa: SeamSide,
                        fb: SeamSide,
                        one: Option<topo::Operand>,
                        e: EdgeKey|
     -> Result<(), NamingError> {
        let from_tie = fa.tied || fb.tied;
        for s in [&fa, &fb] {
            let held = side_holds.entry(s.name.clone()).or_default();
            held.extend(s.holds.iter().copied());
            held.sort_unstable();
            held.dedup();
        }
        let parents = BTreeSet::from([
            fa.holds.iter().copied().collect(),
            fb.holds.iter().copied().collect(),
        ]);
        let slot =
            seam_groups
                .entry((fa.name, fb.name, parents))
                .or_insert((false, one, Vec::new()));
        if slot.1 != one {
            return Err(NamingError::UnsupportedSeamSides {
                edge: e,
                shape: SeamSidesShape::NameSpellsTwoSeams,
            });
        }
        slot.0 |= from_tie;
        slot.2.push(e);
        Ok(())
    };
    // ---- Edges the output stage's joins made, named for the operand
    // edges they lie along (`joined_cover`): read off this body and the
    // operands, since a join leaves no piece of the lineage the rows
    // below chase. ----
    let mut joined_one: BTreeMap<EdgeKey, OpSide<EdgeKey>> = BTreeMap::new();
    let mut joined_faces: BTreeSet<EdgeKey> = BTreeSet::new();
    let mut descent = EdgeDescent::default();
    let mut joined_sets: BTreeMap<Vec<OpSide<EdgeKey>>, Vec<EdgeKey>> = BTreeMap::new();
    let joined: BTreeSet<EdgeKey> = naming
        .edge_joins
        .iter()
        .map(|j| naming.joined_edge(j.kept))
        .filter(|&e| body.get_edge(e).is_some())
        .collect();
    let covers = topo::join_covers(&naming.edge_joins);
    // An edge split off one of a fused tool's that no one edge of the tool
    // holds is read by where it lies itself, as a joined edge is.
    let mut off_fused: BTreeMap<EdgeKey, Vec<Lain>> = BTreeMap::new();
    if naming.fused_tool.is_some() {
        for (e, _) in body.edges() {
            if !joined.contains(&e)
                && !seam_set.contains(&e)
                && let EdgeRoot::Fused(lain) = root_of(e)?
                && !lain.is_empty()
            {
                off_fused.insert(e, lain);
            }
        }
    }
    for (&e, lain) in &off_fused {
        let cover = tool_edges.cover((body, e), lain)?;
        match cover.within[..] {
            [r] => {
                joined_one.insert(e, OpSide::B(r));
            }
            [] if !cover.covered => {}
            [] => joined_sets
                .entry(cover.along.into_iter().map(OpSide::B).collect())
                .or_default()
                .push(e),
            _ => joined_sets
                .entry(cover.within.into_iter().map(OpSide::B).collect())
                .or_default()
                .push(e),
        }
    }
    for &e in &joined {
        // A spline places no point to read the operand edges along: what the
        // join covers is read off its record.
        let cover = if let EdgeCarrier::Unread = EdgeCarrier::of_edge(body, e)? {
            let pieces = covers.get(&e).map_or(&[][..], Vec::as_slice);
            let mut roots = BTreeSet::new();
            let mut whole = true;
            let mut along = Vec::new();
            for &p in pieces {
                match root_of(p)? {
                    EdgeRoot::Operand(root) if !seam_set.contains(&p) => {
                        roots.insert(root);
                        along.push(root);
                    }
                    _ => whole = false,
                }
            }
            match (whole, roots.len()) {
                (true, 1) => JoinedCover::One(
                    roots
                        .into_iter()
                        .next()
                        .ok_or(bug("one operand edge covers a joined edge and is none"))?,
                ),
                (true, 2..) => JoinedCover::Set(roots.into_iter().collect()),
                _ => JoinedCover::Faces { along },
            }
        } else {
            joined_cover(
                e,
                body,
                a,
                b,
                inc,
                descend_face,
                held_faces,
                tool_edges,
                bnd,
            )?
        };
        match cover {
            JoinedCover::Faces { along } => {
                for r in along {
                    if let OpSide::A(k) = r {
                        descent.push(k, Stretch::Merged(e));
                    }
                }
                joined_faces.insert(e);
            }
            JoinedCover::One(r) => {
                joined_one.insert(e, r);
            }
            JoinedCover::Set(set) => joined_sets.entry(set).or_default().push(e),
        }
    }
    let joined_named =
        |e: &EdgeKey| joined_one.contains_key(e) || joined_sets.values().any(|es| es.contains(e));

    // A zip-listed edge between two merged faces that lies within an
    // operand rim is a piece of it, as a derived chord is; one between
    // faces of one operand that are not both merged is the join's own
    // seam, so it has no rim to be.
    let mut zip_rims: Vec<(OpSide<EdgeKey>, EdgeKey)> = Vec::new();
    for &e in &naming.seam_edges {
        if body.get_edge(e).is_none() || joined_named(&e) {
            continue; // consumed by the merge stage, or named above
        }
        let both_merged = inc
            .edge_faces
            .get(&e)
            .is_some_and(|fs| fs.iter().all(|&f| merged(f).is_some()));
        match chord_kind(e)? {
            ChordKind::Cross(fa, fb, one) => add_seam(fa, fb, one, e)?,
            ChordKind::SameA(k) if both_merged => zip_rims.push((OpSide::A(k), e)),
            ChordKind::SameB(k) if both_merged => zip_rims.push((OpSide::B(k), e)),
            ChordKind::SameA(_) | ChordKind::SameB(_) => {
                return Err(NamingError::UnsupportedSeamSides {
                    edge: e,
                    shape: SeamSidesShape::WithinOneOperand,
                });
            }
        }
    }

    // ---- Operand-descended edges, grouped by (side, root). ----
    let mut groups: BTreeMap<OpSide<EdgeKey>, Vec<EdgeKey>> = BTreeMap::new();
    for (e, _) in body.edges() {
        if seam_set.contains(&e) || joined_named(&e) {
            continue;
        }
        let root = root_of(e)?;
        // The chase reads every split the reduction made, a killed
        // piece's included, so a root no operand table names was not
        // split off an operand edge: a join-minted crossing chord that
        // survived OUTSIDE the zip's list (channel cuts: chords on the
        // operand's own faces) — a DERIVED seam edge, named by its
        // adjacent faces' descent like any seam. So is an edge a join
        // made that its operand edges do not cover (`joined_cover`), and
        // so is a fused seam.
        if let EdgeRoot::Operand(root) = root
            && !joined_faces.contains(&e)
        {
            groups.entry(root).or_default().push(e);
        } else {
            match chord_kind(e)? {
                ChordKind::Cross(fa, fb, one) => {
                    add_seam(fa, fb, one, e)?;
                }
                ChordKind::SameA(k) => {
                    groups.entry(OpSide::A(k)).or_default().push(e);
                }
                ChordKind::SameB(k) => {
                    groups.entry(OpSide::B(k)).or_default().push(e);
                }
            }
        }
    }
    for (r, e) in zip_rims {
        groups.entry(r).or_default().push(e);
    }
    for (e, r) in joined_one {
        groups.entry(r).or_default().push(e);
    }
    let along = joined_sets
        .keys()
        .map(Vec::as_slice)
        .chain(groups.keys().map(core::slice::from_ref));
    let shared = SharedLines::read(
        body,
        |f| &held_faces[&f].holds,
        along,
        |root: &OpSide<EdgeKey>| {
            let (op, k) = root.of(a, b);
            let up = upstream_name(op.table, op.node, ent(0, EntityKey::Edge(k)))?;
            Ok::<_, NamingError>(Cited {
                of: root.operand(),
                name: up.name,
                tied: up.tied,
            })
        },
    )?;
    let mut out = Vec::with_capacity(seam_groups.len() + groups.len() + joined_sets.len());
    for (set, edges) in joined_sets {
        for r in &set {
            if let OpSide::A(k) = *r {
                for &e in &edges {
                    descent.push(k, Stretch::Merged(e));
                }
            }
        }
        let (base, tied) = set_name(node, &set, a, b)?;
        // Keyed by the operand edges themselves, so a tied set's group
        // is one candidate's.
        rec.record(
            &base,
            edges.iter().map(|&e| ent(0, EntityKey::Edge(e))).collect(),
            Parent::Elsewhere,
        );
        out.push(EdgeGroup {
            base: NameRef::new(base),
            lineage: Lineage::minted(tied),
            lone: Lone::unless(shared.along(&set, &edges)),
            edges,
            of: EdgeParent::Set(set),
        });
    }
    for ((fa, fb, _), (from_tie, one, edges)) in seam_groups {
        let base = name1(EntityKind::Edge, node, RoleSeg::Seam { a: fa, b: fb });
        rec.record(
            &base,
            edges.iter().map(|&e| ent(0, EntityKey::Edge(e))).collect(),
            Parent::Elsewhere,
        );
        out.push(EdgeGroup {
            base: NameRef::new(base),
            lineage: Lineage::minted(from_tie),
            lone: Lone::unless(shared.beside(&edges)),
            edges,
            of: EdgeParent::Seam {
                one_operand: one.is_some(),
            },
        });
    }
    for (root, edges) in groups {
        let (op, root_key) = root.of(a, b);
        let inner = upstream_name(op.table, op.node, ent(0, EntityKey::Edge(root_key)))?;
        let (base, lineage) = root.cite_whole(node, a, b, &inner);
        // Undivided: the one edge runs between the operand edge's own two
        // ends, as the operand's keys read the result's vertices there.
        let whole = match edges.as_slice() {
            [one] => {
                let (r0, r1) = edge_ends(op.body, root_key);
                let (e0, e1) = edge_ends(body, *one);
                let at = |v| {
                    let mut keys = operand_vertex_keys(naming, inv_vertices, &fused, v)?;
                    // A corner that parts of a cut's tool share has the key
                    // of one of them, and is each.
                    let shared = keys.iter().filter(|(of, _)| *of == topo::Operand::B);
                    let shared: Vec<VertexKey> = shared.map(|&(_, k)| k).collect();
                    for k in shared {
                        let corners = tool_edges.corners_at(k, b.table)?;
                        keys.extend(corners.into_iter().map(|w| (topo::Operand::B, w)));
                    }
                    Ok::<_, NamingError>(keys)
                };
                let (k0, k1) = (at(e0)?, at(e1)?);
                let side = root.operand();
                (k0.contains(&(side, r0)) && k1.contains(&(side, r1)))
                    || (k0.contains(&(side, r1)) && k1.contains(&(side, r0)))
            }
            _ => false,
        };
        let along = shared.along(&[root], &edges);
        let lone = Lone::unless(!whole || along);
        // An edge left whole has no entry where the names pass on: the
        // result holds it under its name. A fold's step keeps one, since
        // the step after it reads the edge by key.
        if let OpSide::A(k) = root
            && (lone == Lone::Piece || edges.len() > 1 || a.seat != Seat::Continued)
        {
            for &e in &edges {
                let to = match lone {
                    Lone::Whole => Stretch::Whole(e),
                    Lone::Piece if along => Stretch::Shared(e),
                    Lone::Piece => Stretch::Part(e),
                };
                descent.push(k, to);
            }
        }
        // The group is the line's: every edge on it the node holds from
        // an operand edge, whichever parent on the line it descends
        // from. Tied parents share one name and so one line, and stay
        // each its own group.
        let line = edge_line(&base);
        let members = edges.iter().map(|&e| ent(0, EntityKey::Edge(e))).collect();
        let parent = root.map(EntityKey::Edge).parent();
        if inner.tied {
            rec.record(&line, members, parent);
        } else {
            rec.record_on_line(&line, members, parent);
        }
        out.push(EdgeGroup {
            base,
            lineage,
            edges,
            of: EdgeParent::Carried {
                edge: root,
                name: inner.name,
            },
            lone,
        });
    }
    Ok((out, side_holds, descent))
}

/// What a boolean's edge was split off.
enum EdgeRoot {
    /// This edge, which its operand's table names.
    Operand(OpSide<EdgeKey>),
    /// An edge of a cut's fused tool that lies within no one edge of the
    /// tool ([`Lies::Along`]): along these for part of it or all, or a seam
    /// along which the tool's solids were fused.
    Fused(Vec<Lain>),
    /// An edge of a cut's fused tool that nothing tells of the tool
    /// ([`Lies::Untold`]).
    Untold,
    /// No edge of an operand: one the boolean minted.
    Unnamed,
}

/// A seam side's name → the operand faces the parent it names holds:
/// one for an unmerged face's parent, a merged face's every constituent.
type SideHolds = BTreeMap<NameRef, Vec<OpSide<FaceKey>>>;

/// What an edge the output stage's joins made lies along.
enum JoinedCover {
    /// Along no operand edges that cover it: named from its two faces,
    /// as a seam is (`ChordKind`). `along` are those that it runs along
    /// for a part.
    Faces { along: Vec<OpSide<EdgeKey>> },
    /// Within one operand edge, a piece of it.
    One(OpSide<EdgeKey>),
    /// Along several operand edges that together cover it and none of
    /// which holds it whole: named for the set.
    Set(Vec<OpSide<EdgeKey>>),
}

/// The operand faces that each of the two faces beside edge `e` of a
/// boolean's result holds, by operand.
///
/// # Errors
///
/// [`NamingError::UnsupportedSeamSides`] where `e` lies between two faces
/// that are one, or more than two.
fn held_of_operands(
    e: EdgeKey,
    inc: &Incidence,
    descend_face: &impl Fn(FaceKey) -> Result<OpSide<FaceKey>, NamingError>,
    held_faces: &BTreeMap<FaceKey, HeldFace<OpSide<FaceKey>>>,
) -> Result<[Vec<(topo::Operand, FaceKey)>; 2], NamingError> {
    let Some(faces) = inc.edge_faces.get(&e) else {
        unreachable!(
            "edge {e:?} bounds no face: the incidence read every half-edge of the result, \
             and in a tier-1-valid body each live edge has two half-edges, each in a face's loop"
        )
    };
    let [f0, f1] = faces.as_slice() else {
        return Err(NamingError::UnsupportedSeamSides {
            edge: e,
            shape: SeamSidesShape::NotTwoFaces,
        });
    };
    let descents = |f: FaceKey| -> Result<Vec<OpSide<FaceKey>>, NamingError> {
        Ok(match held_faces.get(&f).filter(|h| h.holds.len() >= 2) {
            Some(h) => h.holds.iter().copied().collect(),
            None => vec![descend_face(f)?],
        })
    };
    let operand = |ds: Vec<OpSide<FaceKey>>| -> Vec<(topo::Operand, FaceKey)> {
        ds.into_iter().map(OpSide::of_operand).collect()
    };
    Ok([operand(descents(*f0)?), operand(descents(*f1)?)])
}

/// **The operand edges joined edge `e` lies along** (`names/README.md`,
/// "Flush edges"): the edges of either operand between two faces that
/// `e`'s two faces descend from ([`joined_candidates`]) that lie on
/// `e`'s carrier and overlap it over a length ([`joined_along`]). One
/// that holds `e` whole makes
/// `e` a piece of it, the least such in key order with A's before B's;
/// otherwise several that overlap it and together cover it name it as a
/// set, since a set name says the edge lies on its constituents.
/// Anything else — one that runs along a seam for part of its length —
/// is named from its two faces, never from the lineage of the key the
/// join kept, which holds only part of it. A closed `e`, two pieces the
/// join made one, lies within a closed rim only and is covered over its
/// whole period, so where its vertex sits says nothing.
#[allow(clippy::too_many_arguments)]
fn joined_cover<T: Decide>(
    e: EdgeKey,
    body: &Body<T>,
    a: &OperandCtx<'_, T>,
    b: &OperandCtx<'_, T>,
    inc: &Incidence,
    descend_face: &impl Fn(FaceKey) -> Result<OpSide<FaceKey>, NamingError>,
    held_faces: &BTreeMap<FaceKey, HeldFace<OpSide<FaceKey>>>,
    tool_edges: &ToolEdges<'_, T>,
    bnd: geom_core::Band,
) -> Result<JoinedCover, NamingError> {
    let [d0, d1] = held_of_operands(e, inc, descend_face, held_faces)?;
    let candidates = joined_candidates(
        &d0,
        &d1,
        |side| Ok(OpSide::on(side, ()).of(a, b).0.body),
        is_straight(body, e),
    )?;
    let mut candidates: Vec<(OpSide<EdgeKey>, CarrierArc<T>)> = candidates
        .into_iter()
        .map(|((side, r), arc)| (OpSide::on(side, r), arc))
        .collect();
    // Of a rim whose solid the cut fused, only the stretches that the
    // material still has: `e` is covered where they and the other rims
    // cover it, and lies along the rims that one of them beside `e` does.
    let is_fused = |r: &OpSide<EdgeKey>| matches!(r, OpSide::B(k) if tool_edges.is_fused(*k));
    let fused: Vec<(EdgeKey, CarrierArc<T>)> = candidates
        .iter()
        .filter(|(r, _)| is_fused(r))
        .map(|(r, arc)| (r.of_operand().1, arc.clone()))
        .collect();
    if !fused.is_empty() {
        let whole = candidates.iter().filter(|(r, _)| !is_fused(r));
        let stretches = whole.map(|(r, arc)| (vec![*r], arc.clone())).chain(
            tool_edges
                .kept_of(&fused)?
                .into_iter()
                .map(|Kept { rims, stretch }| (rims.into_iter().map(OpSide::B).collect(), stretch)),
        );
        let Cover {
            within,
            along,
            covered,
        } = joined_along(body, e, stretches, bnd)?;
        let still: BTreeSet<OpSide<EdgeKey>> = within.into_iter().chain(along).flatten().collect();
        candidates.retain(|(r, _)| still.contains(r));
        if !covered {
            let Cover {
                mut within, along, ..
            } = joined_along(body, e, candidates, bnd)?;
            within.extend(along);
            return Ok(JoinedCover::Faces { along: within });
        }
    }
    let cover = joined_along(body, e, candidates, bnd)?;
    match cover.within[..] {
        [] => {}
        // Rims of a fused tool's solids, none of them over another.
        [r, _, ..] if is_fused(&r) => return Ok(JoinedCover::Set(cover.within)),
        [r, ..] => return Ok(JoinedCover::One(r)),
    }
    Ok(if cover.covered {
        JoinedCover::Set(cover.along)
    } else {
        JoinedCover::Faces { along: cover.along }
    })
}

/// The name of a joined edge that lies along the operand edges `set`
/// (several, `joined_one` holding the single ones): `Merged` of their
/// names, each wrapped by its side, and flat — an operand edge that is
/// itself a set stands for its constituents (N3). Whether any of them
/// is tied comes with it (`join_names::joined_name`): a tied name the set
/// holds every candidate of names this one edge, and is a tie no more.
fn set_name<T: Decide>(
    node: RecipeNodeId,
    set: &[OpSide<EdgeKey>],
    a: &OperandCtx<'_, T>,
    b: &OperandCtx<'_, T>,
) -> Result<(StableName, bool), NamingError> {
    let mut names = Vec::with_capacity(set.len());
    for &r in set {
        let (op, k) = r.of(a, b);
        let up = upstream_name(op.table, op.node, ent(0, EntityKey::Edge(k)))?;
        names.push((
            (*r.cite(node, a, b, &up.name)).clone(),
            up.tied && !holds_every_candidate(op.table, &up.name, |k| set.contains(&r.with(k))),
        ));
    }
    Ok(super::join_names::joined_name(node, names))
}

/// Whether every edge that the tied `name` stands for in `table` is one
/// `held` says a joined edge covers.
fn holds_every_candidate(
    table: &NameTable,
    name: &StableName,
    held: impl Fn(EdgeKey) -> bool,
) -> bool {
    table.lookup(name).is_some_and(|entry| {
        entry
            .entities()
            .iter()
            .all(|e| matches!(e.key, EntityKey::Edge(k) if held(k)))
    })
}

/// The edges of a pair boolean's result that share one parent: its
/// name, whether that descends from a tie, and the edges. Their
/// vertices are named from `base` (a vertex cites an edge by its head),
/// and the edges then by their ends ([`name_edge_pieces`]).
struct EdgeGroup {
    base: NameRef,
    lineage: Lineage,
    edges: Vec<EdgeKey>,
    of: EdgeParent,
    /// What a lone piece of the parent is named for.
    lone: Lone,
}

/// What the edges of an [`EdgeGroup`] descend from. It is asked here and
/// never read off the group's name: a continued body's edge is passed on
/// under its own, which can be a seam's or a set's of an earlier cut.
enum EdgeParent {
    /// The operand edges a joined edge lies along, which its set name
    /// lists.
    Set(Vec<OpSide<EdgeKey>>),
    /// A seam this operation made, and whether both its faces descend
    /// from one operand.
    Seam { one_operand: bool },
    /// An operand's edge, and its name in that operand's table.
    Carried {
        edge: OpSide<EdgeKey>,
        name: NameRef,
    },
}

/// Boolean vertices: operand pass-downs (`From`, + `Fragment(Borders)`
/// at each of several vertices one corner is held as: null copies and
/// the zip's copies per cone, [`Fused`]), and seam
/// (crossing/fused) vertices named by the operand entities whose
/// crossing minted them — derived from the already-named incident edges
/// (combinatorial wiring facts) — and, where an edge crosses, by its
/// sense ([`senses_at`]): `Crossing`, `EdgeCrossing`, or `Seam` for
/// every other meeting.
#[allow(clippy::too_many_arguments)]
fn name_boolean_vertices<T: Decide>(
    node: RecipeNodeId,
    t: &mut NameTable,
    tie: &mut TieRows,
    rec: &mut GroupRecord,
    body: &Body<T>,
    naming: &topo::BooleanNaming,
    inv_vertices: &BTreeMap<VertexKey, VertexKey>,
    a: &OperandCtx<'_, T>,
    b: &OperandCtx<'_, T>,
    inc: &Incidence,
    edge_groups: &[EdgeGroup],
    side_holds: &SideHolds,
    tool_edges: &ToolEdges<'_, T>,
    (corner_walls, corner_at): (
        &impl Fn(
            &BTreeSet<OpSide<VertexKey>>,
            &[VertexKey],
        ) -> Result<BTreeMap<Vec<StableName>, Vec<VertexKey>>, NamingError>,
        &impl Fn(OpSide<VertexKey>, VertexKey) -> bool,
    ),
    bnd: geom_core::Band,
) -> Result<(), NamingError> {
    // Each edge's group: the head a vertex cites it by.
    let edge_base: BTreeMap<EdgeKey, &EdgeGroup> = edge_groups
        .iter()
        .flat_map(|g| g.edges.iter().map(move |&e| (e, g)))
        .collect();
    // The operand edges of a joined edge's set that hold vertex `v`, each
    // with its name in its operand's table: A's where any does, else
    // B's. A vertex cites an edge it lies on, never the whole set (N2).
    // On a spline, which places no point, it is the one edge of the set
    // that the boolean classified at the vertex (`keys`, the vertex's
    // operand keys), and where it classified none or several, the one the
    // joined edge `e` ends on there ([`end_holder`]).
    let set_holding = |(v, keys): (VertexKey, &BTreeSet<(topo::Operand, VertexKey)>),
                       e: EdgeKey,
                       set: &[OpSide<EdgeKey>]|
     -> Result<Vec<(OpSide<EdgeKey>, NameRef)>, NamingError> {
        let sources = set.iter().map(|&r| {
            let (op, k) = r.of(a, b);
            (r, op.body, k)
        });
        let held = match EdgeCarrier::of_edge(body, e)? {
            EdgeCarrier::Unread => {
                let classed: Vec<OpSide<EdgeKey>> = set
                    .iter()
                    .copied()
                    .filter(|r| {
                        naming.edge_classes.iter().any(|row| {
                            let (operand, edge) = r.of_operand();
                            row.operand == operand
                                && row.edge(naming) == topo::OperandEdge::Of(edge)
                                && keys.contains(&(row.operand, row.vertex))
                        })
                    })
                    .collect();
                match classed[..] {
                    [one] => vec![one],
                    _ => vec![end_holder(body, (v, e), sources, bnd)?],
                }
            }
            EdgeCarrier::Straight(_) | EdgeCarrier::Curved(_) => {
                edges_holding(vertex_point(body, v), sources, bnd)?
            }
        };
        let a_holds = held.iter().any(|r| matches!(r, OpSide::A(_)));
        let mut out = Vec::with_capacity(held.len());
        for r in held {
            if a_holds && matches!(r, OpSide::B(_)) {
                continue;
            }
            let (op, k) = r.of(a, b);
            let up = upstream_name(op.table, op.node, ent(0, EntityKey::Edge(k)))?;
            out.push((r, up.name));
        }
        Ok(out)
    };
    // An operand edge as this node's table cites it, on the line it lies
    // on.
    let carried = |side: topo::Operand, e: &NameRef| -> NameRef {
        edge_line(&OpSide::on(side, ()).cite(node, a, b, e))
    };
    // The zips' and the partings' fusions and copies (a fused vertex may
    // owe its operand identity to a DEAD partner's key — e.g. a B corner
    // vertex fused into an A-side crossing key on a shared plane).
    let fused = Fused::of(naming);
    // An operand vertex's upstream name, if that operand's table names
    // it, for result vertex `v`. A key the table does not name (a vertex
    // the reduction minted) yields nothing; a table that names a key and
    // then fails to resolve it is corrupt, and says so. An operand's
    // conventional vertex yields nothing at a result vertex that is no
    // longer one: it has no identity of its own, so the vertex a cut
    // leaves at its point is named as a point of its edge's interior, as
    // one a hair away would be. Where the result vertex is still one, its
    // edge names it (`emit::finish`).
    let upstream_at =
        |v: VertexKey, side: OpSide<VertexKey>| -> Result<Option<Upstream>, NamingError> {
            let (op, k) = side.of(a, b);
            let name = op.table.name_of(&ent(0, EntityKey::Vertex(k)));
            if name.is_none()
                || super::emit::cut_through_conventional(op.body, k, name, body, v).is_some()
            {
                return Ok(None);
            }
            upstream_name(op.table, op.node, ent(0, EntityKey::Vertex(k))).map(Some)
        };
    // The corners of the operands that `side` is at result vertex `v`, each
    // with its name as this node cites it. The key of a vertex of a cut's
    // fused tool is none or one of the corners that it is
    // ([`ToolEdges::at_vertex`]), and one that is no corner of the tool is
    // the point that its parts make, named for the tool's lines alone
    // ([`tool_point`]), whatever of the other operand meets it.
    let named_in_at = |v: VertexKey, side: OpSide<VertexKey>| -> Result<Vec<Corner>, NamingError> {
        let at = match side {
            OpSide::A(_) => None,
            OpSide::B(k) => tool_edges.at_vertex(k, b.table)?,
        };
        let corners = match at {
            None => vec![side],
            Some(ToolPoint::Corners(ks)) => ks.into_iter().map(OpSide::B).collect(),
            Some(ToolPoint::Made(lines)) => {
                let point = tool_point(node, v, &lines, a, b, bnd)?;
                let named = point.map(|(name, tied)| Corner {
                    side,
                    name,
                    lineage: Lineage::minted(tied),
                });
                return Ok(named.into_iter().collect());
            }
            Some(ToolPoint::Untold) => Vec::new(),
        };
        let mut out = Vec::with_capacity(corners.len());
        for corner in corners {
            if let Some(u) = upstream_at(v, corner)? {
                let (name, lineage) = corner.cite_whole(node, a, b, &u);
                out.push(Corner {
                    side: corner,
                    name,
                    lineage,
                });
            }
        }
        Ok(out)
    };
    // Candidate seam-vertex names, grouped for multiplicity: each name →
    // (descends-from-a-tie, vertices).
    let mut groups: BTreeMap<StableName, (bool, Vec<VertexKey>)> = BTreeMap::new();
    // Operand corners, each a candidate of its name → where it descends
    // from, the operand keys read there, and the result vertices that
    // are it: several where the boolean leaves several at one corner
    // (null copies, and the zip's copies per cone,
    // `BooleanNaming::cone_splits`). Keyed by the operand vertex it is
    // as well as its name, so a tied name's candidates are corners
    // apart, wherever they lie.
    struct Held {
        parent: Parent,
        held: CornerCopies,
    }
    let mut corners: BTreeMap<(NameRef, ParentEntities<OpSide<VertexKey>>), Held> = BTreeMap::new();
    for (v, _) in body.vertices() {
        // A vertex that is one of an operand's own vertices is that
        // vertex (N2), read at every operand key the boolean leaves at
        // the point: those it stands for, the kept key first
        // (`StandsFor::own`; A's where both operands fused here,
        // as `zip_seam` keeps the outer cycle's vertex), then the rest
        // A's first (`keys_at`), then the vertex the
        // reduction's contact rows pair one of them with
        // (`contact_identity`).
        let keys = operand_vertex_keys(naming, inv_vertices, &fused, v)?;
        // What the vertex is of its own comes first, and what it shares with
        // the vertex it copies only where that names nothing: at a corner of
        // both operands each copy is the corner it leads to itself, since
        // which operand names it is not settled (`work/borders/` row
        // `which-operand-names-a-vertex-vertex-pinch-vertex-follows-the-cone-split`).
        // A shared corner none of whose faces reaches this copy went to
        // the other copies whole.
        let StandsFor { own, shared } = fused.stands_for(v);
        let own_keys = keys_at(naming, inv_vertices, &fused, &own)?;
        let [own, shared] = [own, shared].map(|stand| {
            stand
                .into_iter()
                .map(|k| operand_key(naming, inv_vertices, k).0)
                .collect::<Vec<_>>()
        });
        let held = corners_held(
            v,
            [(&own, &own_keys), (&shared, &keys)],
            &naming.reduction_contacts,
            |side| named_in_at(v, side),
            |side| corner_at(side, v),
        )?;
        if held.is_empty() {
            for &(of, k) in &own_keys {
                if of == topo::Operand::B
                    && let Some(ToolPoint::Untold) = tool_edges.at_vertex(k, b.table)?
                {
                    return Err(fused_tool_point(v));
                }
            }
        }
        if !held.is_empty() {
            let sides: BTreeSet<_> = held.iter().map(|corner| corner.side).collect();
            let mut said: Vec<_> = held
                .into_iter()
                .map(
                    |Corner {
                         side,
                         name,
                         lineage,
                     }| {
                        (name, lineage, side.map(EntityKey::Vertex).parent())
                    },
                )
                .collect();
            // **Several corners of that operand that fused into one vertex are
            // one set** (N2), as several members' are at a union: no one of
            // them is chosen by which the join kept, here or where a cut's
            // tool was united.
            let one = if said.len() == 1 { said.pop() } else { None };
            let (name, lineage, parent) = one.unwrap_or_else(|| {
                let tied = said.iter().any(|(_, lineage, _)| lineage.tied());
                let names = said.iter().map(|(name, ..)| (**name).clone());
                let set = merged::entity_set(EntityKind::Vertex, node, names);
                let of_a: Vec<_> = sides
                    .iter()
                    .filter_map(|side| match side {
                        OpSide::A(k) => Some(ent(0, EntityKey::Vertex(*k))),
                        OpSide::B(_) => None,
                    })
                    .collect();
                let parent = if of_a.is_empty() {
                    Parent::Elsewhere
                } else {
                    Parent::AOperand(of_a)
                };
                (NameRef::new(set), Lineage::minted(tied), parent)
            });
            let at = corners
                .entry((name.clone(), BTreeSet::from([sides])))
                .or_insert_with(|| Held {
                    parent,
                    held: CornerCopies {
                        name,
                        lineage,
                        copies: Vec::new(),
                    },
                });
            at.held.copies.push((v, ent(0, EntityKey::Vertex(v))));
            continue;
        }
        // Seam vertex: parents from incident edges' names.
        let Some(edges) = inc.vertex_edges.get(&v) else {
            unreachable!(
                "seam vertex {v:?} starts no half-edge: the incidence read every half-edge of the \
                 result, and a boolean's result is a closed body, whose every vertex bounds edges"
            )
        };
        // What the boolean classified here: the senses a crossing is named
        // by, at the vertex's own keys. At those it shares, what was
        // classified can be of another copy, so they are read only where an
        // operand's edge that it ends has no class at its own, or where it
        // ends a seam of one operand, whose edges are known by their classes.
        let classed = |r: OpSide<EdgeKey>| {
            let (operand, edge) = r.of_operand();
            naming.edge_classes.iter().any(|row| {
                row.operand == operand
                    && own_keys.contains(&(row.operand, row.vertex))
                    && row.edge(naming) == topo::OperandEdge::Of(edge)
            })
        };
        let own_alone = edges
            .iter()
            .filter_map(|e| edge_base.get(e))
            .all(|g| match &g.of {
                EdgeParent::Carried { edge, .. } => classed(*edge),
                EdgeParent::Set(set) => set.iter().any(|&r| classed(r)),
                EdgeParent::Seam { one_operand } => !one_operand,
            });
        let keys = if own_alone { own_keys } else { keys };
        let at = vertex_point(body, v);
        let (at_v, fused_at_v) = senses_at(node, naming, (v, at), &keys, a, b, tool_edges)?;
        // The parentage a seam vertex is named from is read off the
        // incident edges' HEADS (N2: never a piece's qualifier, which is
        // named from its ends): each operand's edges by their names in
        // its own table, which the senses are read against,
        // and the seam lines by their two sides.
        let mut a_edges: Vec<NameRef> = Vec::new();
        let mut b_edges: Vec<NameRef> = Vec::new();
        // The operand edges at the vertex, in their operands' keys: what
        // a side holding faces of both operands is read against.
        let mut edge_keys: BTreeSet<OpSide<EdgeKey>> = BTreeSet::new();
        // The distinct seam LINES through this vertex: a set, because
        // several incident seam edges lie on one line. The junction's
        // name is these lines, and `names::canonical` orders them.
        let mut seam_lines: BTreeSet<(NameRef, NameRef)> = BTreeSet::new();
        // The seams through this vertex between two faces of one operand,
        // by their names and sides.
        let mut one_operand: BTreeMap<&StableName, (&NameRef, &NameRef)> = BTreeMap::new();
        // B1: a seam vertex reads its parentage off the incident edges'
        // parents, so a parent descended from a tie makes the vertex
        // name tie-descended too.
        let mut from_tie = false;
        for &e in edges {
            let Some(&group) = edge_base.get(&e) else {
                unreachable!(
                    "seam vertex {v:?} meets edge {e:?}, which no edge group holds: the edge pass \
                     puts every live edge of the result in a group or refuses"
                )
            };
            from_tie |= group.lineage.tied();
            match &group.of {
                // A joined set, whose name can be one edge's where one tied
                // name covers all of it.
                EdgeParent::Set(set) => {
                    let held = set_holding((v, &keys), e, set)?;
                    if held.is_empty() {
                        return Err(NamingError::BandVerdictsDisagree {
                            vertex: v,
                            shape: DisagreeShape::VertexOffJoinedSet,
                        });
                    }
                    for (r, x) in held {
                        edge_keys.insert(r);
                        match r {
                            OpSide::A(_) => a_edges.push(x),
                            OpSide::B(_) => b_edges.push(x),
                        }
                    }
                }
                EdgeParent::Carried { edge, name } => {
                    edge_keys.insert(*edge);
                    match edge.operand() {
                        topo::Operand::A => a_edges.push(name.clone()),
                        topo::Operand::B => b_edges.push(name.clone()),
                    }
                }
                // Zip-listed AND derived seams both qualify (M4 PR 5:
                // declared merges reroute channel-cut chords into the
                // derived-seam lane, so a seam vertex may lean on a
                // Seam-named edge outside `naming.seam_edges`) — the
                // NAME is the evidence either way.
                EdgeParent::Seam { one_operand: one } => {
                    let [RoleSeg::Seam { a: s0, b: s1 }] = group.base.path.as_slice() else {
                        unreachable!(
                            "seam group {:?} is not based on its `Seam`, though the edge pass \
                             names it by its two sides",
                            group.base
                        )
                    };
                    if *one {
                        one_operand.insert(&group.base, (s0, s1));
                    } else {
                        seam_lines.insert((s0.clone(), s1.clone()));
                    }
                }
            }
        }
        // **A seam along which a cut fused its tool is a line where its
        // faces bound none of the tool's edges here** (N2, as at a union):
        // crossed as any edge is, with its sense read off its two sides.
        // **Any other seam of one operand stands for the edges it runs
        // along**: those that its faces bound and the boolean classified
        // here. That such an edge lies on the seam's line is not asked: a
        // face's other edges meet the inside of that line nowhere, unless a
        // curved one touches it. A seam of whose edges none was classified
        // is no crossed line. At a union it lies along the other
        // operand's edge that filled the gap between its faces, so it ends
        // at operand vertices; at a cut the fusing made the point.
        let mut fused_lines: Vec<RunLine> = Vec::new();
        if !one_operand.is_empty() {
            let bounded = bounded_by(edge_keys.iter().copied(), a, b);
            for (&name, &(s0, s1)) in &one_operand {
                let point = |shape| NamingError::UnsupportedSeamVertex { vertex: v, shape };
                let sense = match fused_sense(v, &fused_at_v, [s0, s1], side_holds)? {
                    FusedLine::Runs(sense) => sense,
                    FusedLine::Ends => return Err(point(SeamVertexShape::FusedToolPoint)),
                    FusedLine::Unclassed => {
                        let mut along = false;
                        for r in at_v.iter().map(|s| s.edge) {
                            let ends = bounded_by([r], a, b);
                            if [s0, s1].iter().all(|s| {
                                let held = held_by_side(side_holds, s);
                                !held.iter().any(|d| ends.contains(d))
                            }) {
                                continue;
                            }
                            along = true;
                            let (op, k) = r.of(a, b);
                            let up = upstream_name(op.table, op.node, ent(0, EntityKey::Edge(k)))?;
                            from_tie |= up.tied;
                            edge_keys.insert(r);
                            match r.operand() {
                                topo::Operand::A => a_edges.push(up.name),
                                topo::Operand::B => b_edges.push(up.name),
                            }
                        }
                        if along {
                            continue;
                        }
                        return Err(point(if naming.fused_tool.is_none() {
                            SeamVertexShape::OneOperandSeam
                        } else {
                            SeamVertexShape::FusedToolPoint
                        }));
                    }
                };
                let bounds = |s: &NameRef| {
                    held_by_side(side_holds, s)
                        .iter()
                        .any(|d| bounded.contains(d))
                };
                if !bounds(s0) && !bounds(s1) {
                    let line = edge_line(&NameRef::new(name.clone()));
                    fused_lines.push(RunLine { line, sense });
                }
            }
        }
        for list in [&mut a_edges, &mut b_edges] {
            list.sort_unstable();
            list.dedup();
        }
        // The sides across operand `o`'s edges here: of each seam line,
        // the side not on those edges' side, read off the sides' names.
        // A side holding faces of `o` only is on it and one holding none
        // of `o`'s is not, so a line with such a side has the other
        // across. Between two sides each holding faces of both operands,
        // the one on it is the one holding a face those edges bound.
        // `None` where a line has no one side across.
        let across = |o: topo::Operand| -> Result<Option<Vec<NameRef>>, NamingError> {
            let mut bounded =
                bounded_by(edge_keys.iter().copied().filter(|r| r.operand() == o), a, b);
            for s in one_operand.values().flat_map(|&(s0, s1)| [s0, s1]) {
                bounded.extend(
                    held_by_side(side_holds, s)
                        .iter()
                        .filter(|d| d.operand() == o),
                );
            }
            // Whether a side holds faces of `o`, and of the other operand.
            let holds = |s: &NameRef| -> Result<(bool, bool, bool), NamingError> {
                let held = held_by_side(side_holds, s);
                Ok((
                    held.iter().any(|d| d.operand() == o),
                    held.iter().any(|d| d.operand() != o),
                    held.iter().any(|d| bounded.contains(d)),
                ))
            };
            let mut out = BTreeSet::new();
            for (s0, s1) in &seam_lines {
                let far = match (holds(s0)?, holds(s1)?) {
                    ((true, false, _), (true, false, _)) | ((false, _, _), (false, _, _)) => {
                        return Ok(None);
                    }
                    ((true, false, _), _) | (_, (false, _, _)) => s1,
                    (_, (true, false, _)) | ((false, _, _), _) => s0,
                    ((true, true, on0), (true, true, on1)) => match (on0, on1) {
                        (true, false) => s1,
                        (false, true) => s0,
                        (true, true) | (false, false) => return Ok(None),
                    },
                };
                out.insert(far.clone());
            }
            Ok(Some(out.into_iter().collect()))
        };
        // The one side across operand `o`'s edges, where there is one.
        let one_across = |o: topo::Operand| -> Result<Option<NameRef>, NamingError> {
            Ok(match across(o)?.as_deref() {
                Some([one]) => Some(one.clone()),
                _ => None,
            })
        };
        let sense = |side, edge: &NameRef| sense_of(v, &at_v, side, edge);
        // The line of operand `o`'s edges `on`, flush on one line, with
        // its sense: one edge's line, or `Merged` of the several, read
        // along each of them.
        let line = |o: topo::Operand, on: &[NameRef]| -> Result<(NameRef, Sense), NamingError> {
            let mut read = Vec::with_capacity(on.len());
            for e in on {
                read.push((carried(o, e), sense(o, e)?));
            }
            let name = line_name(node, read.iter().map(|(l, _)| l.clone()));
            Ok((name, sense_along_line(v, read)?))
        };
        // A crossing of operand `o`'s line `on` by the face across it.
        let crossing = |o: topo::Operand, on: &[NameRef], face: NameRef| {
            let (edge, sense) = line(o, on)?;
            Ok::<_, NamingError>(RoleSeg::Crossing { edge, sense, face })
        };
        // Several operand lines meeting: their run, in name order.
        let run = |lines: &[(topo::Operand, &[NameRef])]| -> Result<RoleSeg, NamingError> {
            let mut run = Vec::with_capacity(lines.len());
            for &(o, on) in lines {
                let (line, sense) = line(o, on)?;
                run.push(RunLine { line, sense });
            }
            run.sort();
            Ok(RoleSeg::EdgeCrossing(run))
        };
        let a_across = if a_edges.is_empty() {
            None
        } else {
            one_across(topo::Operand::A)?
        };
        let b_across = if b_edges.is_empty() {
            None
        } else {
            one_across(topo::Operand::B)?
        };
        // The vertex's head: an edge meeting a face is a crossing with
        // the edge's sense, two edges meeting a crossing with both
        // senses, and a point on one seam line a seam of its two faces.
        let only_line = match seam_lines.len() {
            1 => seam_lines.first(),
            _ => None,
        };
        let seg = match (
            a_edges.as_slice(),
            b_edges.as_slice(),
            only_line,
            &a_across,
            &b_across,
        ) {
            // A fused seam alone meets the other operand's face, and with
            // any other line it is one of their run.
            _ if !fused_lines.is_empty() => {
                let mut lines = fused_lines;
                for (o, op, on) in [
                    (topo::Operand::A, a, a_edges.as_slice()),
                    (topo::Operand::B, b, b_edges.as_slice()),
                ] {
                    for on in flush_lines(on, op, bnd)? {
                        let (line, sense) = line(o, &on)?;
                        lines.push(RunLine { line, sense });
                    }
                }
                if lines.len() >= 2 {
                    lines.sort();
                    RoleSeg::EdgeCrossing(lines)
                } else if let Some(face) = one_across(topo::Operand::B)?
                    && let Some(RunLine { line: edge, sense }) = lines.pop()
                {
                    RoleSeg::Crossing { edge, sense, face }
                } else {
                    return Err(NamingError::UnsupportedSeamVertex {
                        vertex: v,
                        shape: SeamVertexShape::LineAcrossSeveralFaces,
                    });
                }
            }
            ([ae], [be], ..) => run(&[
                (topo::Operand::A, core::slice::from_ref(ae)),
                (topo::Operand::B, core::slice::from_ref(be)),
            ])?,
            // A pure seam-junction vertex (M4 PR 5: declared merges
            // can consume every operand-descended edge at a crossing
            // vertex): the incident seam edges' sides determine it when
            // they lie on ONE line.
            ([], [], Some((s0, s1)), ..) => RoleSeg::Seam {
                a: s0.clone(),
                b: s1.clone(),
            },
            ([ae], [], _, Some(face), _) => {
                crossing(topo::Operand::A, core::slice::from_ref(ae), face.clone())?
            }
            ([], [be], _, _, Some(face)) => {
                crossing(topo::Operand::B, core::slice::from_ref(be), face.clone())?
            }
            // A seam JUNCTION (M4 PR 5: declared merges can consume
            // every operand-descended edge at a crossing): the vertex
            // where k ≥ 2 seam LINES of the two operands' faces meet and
            // no operand edge or fused seam does. N2 counts such a seam as
            // a line of a vertex's name only at a union, so here no line
            // is an edge and the name is the path of the lines' Seam
            // segments, in the canonical form's order.
            ([], [], ..) if seam_lines.len() >= 2 => {
                let name = canonical::form(StableName {
                    kind: EntityKind::Vertex,
                    node,
                    path: seam_lines
                        .iter()
                        .map(|(s0, s1)| RoleSeg::Seam {
                            a: s0.clone(),
                            b: s1.clone(),
                        })
                        .collect(),
                });
                // Vertices where the same seams meet tie, as any that share a
                // name do (N4).
                let slot = groups.entry(name).or_insert((false, Vec::new()));
                slot.0 |= from_tie;
                slot.1.push(v);
                continue;
            }
            // Operand edges, no one edge pair being the parentage: a
            // pinch where seam lines meet, several edges of one operand
            // piercing a face of the other, or a point edges of both
            // operands run through, one of them on one side, where the
            // other's can lie flush along one line. N2 names it
            // by its lines: each side's edges, those flush on one line as
            // the set of them ([`flush_lines`]). One line and one face
            // of the other operand is that line's `Crossing`; two or more
            // lines are their run.
            (aes, bes, ..)
                if (seam_lines.len() >= 2 || !aes.is_empty() && !bes.is_empty())
                    && match (aes.len(), bes.len()) {
                        (n, 0) | (0, n) => n >= 1,
                        (1, _) | (_, 1) => true,
                        _ => false,
                    } =>
            {
                let a_lines = flush_lines(aes, a, bnd)?;
                let b_lines = flush_lines(bes, b, bnd)?;
                match (a_lines.as_slice(), b_lines.as_slice(), &a_across, &b_across) {
                    ([ae], [], Some(face), _) => crossing(topo::Operand::A, ae, face.clone())?,
                    ([], [be], _, Some(face)) => crossing(topo::Operand::B, be, face.clone())?,
                    (al, bl, ..) if al.len() + bl.len() >= 2 => {
                        let lines: Vec<(topo::Operand, &[NameRef])> = al
                            .iter()
                            .map(|on| (topo::Operand::A, on.as_slice()))
                            .chain(bl.iter().map(|on| (topo::Operand::B, on.as_slice())))
                            .collect();
                        run(&lines)?
                    }
                    // One line meeting several faces of the other
                    // operand and no edge of it. Several faces of one
                    // operand meet at a point only along that operand's
                    // edges, and with planar faces the region a pair
                    // keeps about the line either keeps a piece of such
                    // an edge at the point, holds one of its faces
                    // there, or pinches into two vertices, each one
                    // line meeting one face. Curved faces are outside
                    // that argument, and so are two parts of one operand
                    // that touch along the line, so no rule names this
                    // vertex.
                    ([_], [], ..) | ([], [_], ..) => {
                        return Err(NamingError::UnsupportedSeamVertex {
                            vertex: v,
                            shape: SeamVertexShape::LineAcrossSeveralFaces,
                        });
                    }
                    (al, bl, ..) => unreachable!(
                        "seam vertex {v:?}'s operand edges hold no line ({al:?}, {bl:?}): the arm \
                         reads a side's edges only where it has one or more, and one line per \
                         run of flush edges always remains"
                    ),
                }
            }
            // Every other vertex is one no rule names: one operand
            // edge with no single face of the other operand across it
            // and fewer than two seam lines (an ordinary declared union
            // reached this on the A side before maximal edges joined its
            // vertex away,
            // `a-merged-face-with-several-same-side-constituents-has-no-chord-rule` (closed with WIRE: `docs/doc-ledger/wire-leaves-the-tracker.md`)),
            // its mirror, several edges of each operand, or a vertex on
            // a seam between two faces of one operand. The body is sound
            // and nothing proves these shapes unreachable, so what is
            // missing is a rule.
            _ => {
                return Err(NamingError::UnsupportedSeamVertex {
                    vertex: v,
                    shape: SeamVertexShape::NoEdgePair,
                });
            }
        };
        // Vertices that share a name tie (N4).
        let name = name1(EntityKind::Vertex, node, seg);
        let slot = groups.entry(name).or_insert((false, Vec::new()));
        slot.0 |= from_tie;
        slot.1.push(v);
    }
    // Two points at which the same lines of a cut's tool meet in the same
    // senses tie (N4), as they do in the table of a union of its parts.
    let mut points: BTreeMap<NameRef, usize> = BTreeMap::new();
    for (name, sides) in corners.keys() {
        let made = |s: &OpSide<VertexKey>| match s {
            OpSide::A(_) => false,
            OpSide::B(k) => tool_edges.made_faces(*k).is_some(),
        };
        if sides.iter().flatten().any(made) {
            *points.entry(name.clone()).or_default() += 1;
        }
    }
    for ((name, _), c) in &mut corners {
        if points.get(name).is_some_and(|&n| n > 1) {
            c.held.lineage = Lineage::minted(true);
        }
    }
    let mut held = Vec::with_capacity(corners.len());
    for ((_, sides), c) in corners {
        let members = c.held.copies.iter().map(|&(_, e)| e).collect();
        rec.record(&c.held.name, members, c.parent);
        held.push((sides.into_iter().flatten().collect(), c.held));
    }
    name_corner_copies(t, tie, held, corner_walls)?;
    // A seam vertex is never qualified, so it forms no fragment group.
    for (base, (from_tie, verts)) in groups {
        let ents: Vec<_> = verts
            .iter()
            .map(|&v| ent(0, EntityKey::Vertex(v)))
            .collect();
        mint_candidates(t, tie, from_tie, base, ents)?;
    }
    Ok(())
}

/// **The lines of one operand's edges at a seam vertex** (N2), each the
/// set of its flush edges ([`sets_per_line`]). An edge whose table does
/// not name it once is a line of its own.
fn flush_lines<T: Decide>(
    edges: &[NameRef],
    op: &OperandCtx<'_, T>,
    bnd: geom_core::Band,
) -> Result<Vec<Vec<NameRef>>, NamingError> {
    sets_per_line(
        edges.iter().cloned(),
        |e| match crossed_edge(e, op.table) {
            Some(k) => EdgeCarrier::of_edge(op.body, k).map(Some),
            None => Ok(None),
        },
        bnd,
    )
}

/// **Edges grouped by the line they lie on** (N2's lines at a vertex),
/// each line the set of its edges in order, the lines in the order of
/// their least edges: an edge lies on a line where it runs along the
/// carrier of the line's least edge through [`NameRead::OnMemberEdge`], a
/// straight edge on its straight line, a curved one on its certified
/// carrier ([`EdgeCarrier::runs_with_as`]). `line` reads an edge's carrier;
/// an edge it answers `None` for (the pair's edge its operand's table
/// does not name once, `flush_lines`), and an [`EdgeCarrier::Unread`]
/// one, is a line of its own. No edge on a line is chosen over another:
/// the pair boolean (`flush_lines`) and the union
/// (`emit_union::Flush::meeting`) cite each line as the set of them.
pub(super) fn sets_per_line<E: Ord, T: Decide>(
    edges: impl IntoIterator<Item = E>,
    mut line: impl FnMut(&E) -> Result<Option<EdgeCarrier<T>>, NamingError>,
    bnd: geom_core::Band,
) -> Result<Vec<Vec<E>>, NamingError> {
    let mut sorted: Vec<E> = edges.into_iter().collect();
    sorted.sort();
    let mut lines: Vec<(Vec<E>, Option<EdgeCarrier<T>>)> = Vec::with_capacity(sorted.len());
    for e in sorted {
        let on_line = line(&e)?;
        let mut on = None;
        if let Some(carrier) = &on_line {
            for (i, (_, of)) in lines.iter().enumerate() {
                let Some(of) = of else { continue };
                if of
                    .runs_with_as(carrier, NameRead::OnMemberEdge, bnd)?
                    .is_some()
                {
                    on = Some(i);
                    break;
                }
            }
        }
        match on {
            Some(i) => lines[i].0.push(e),
            None => lines.push((vec![e], on_line)),
        }
    }
    Ok(lines.into_iter().map(|(line, _)| line).collect())
}

/// **The name of a line of things flush on it** (N2): the one thing's
/// line, or `Merged` of the several, flat and in name order
/// ([`merged::edge_set`]). The pair boolean's lines of operand edges
/// and the union's of member edges are both named here. A line holds
/// one thing or more ([`sets_per_line`]).
pub(super) fn line_name(node: RecipeNodeId, on: impl IntoIterator<Item = NameRef>) -> NameRef {
    let mut on = on.into_iter();
    match (on.next(), on.next()) {
        (Some(one), None) => one,
        (first, second) => NameRef::new(merged::edge_set(
            node,
            first
                .into_iter()
                .chain(second)
                .chain(on)
                .map(|l| (*l).clone()),
        )),
    }
}

/// **The sense of a line at vertex `v`** (N2), from each thing on it,
/// by its line name, with its sense as [`EdgeReading::read`] reads it:
/// a flush edge's as its body stores the edge, a seam edge's crossing
/// as `Through` the side it enters along. A line of one thing reads as
/// that thing. A transversal crossing of several is `Through` every
/// thing whose direction runs into the body, in name order, and a touch
/// of several is their one touch.
///
/// # Errors
///
/// [`NamingError::BandVerdictsDisagree`] where one thing crosses and
/// another touches, or two touch from opposite sides. Each thing's
/// sense is its own band judgement, and the things are flush with each
/// other only within [`NameRead::OnMemberEdge`]. Exactly flush, they cannot
/// disagree: an operand edge's sense is the classes of its pieces on
/// either side of `v` ([`senses_at`]), and the boolean classes a piece
/// by where its points lie against the other operand's closed body (an
/// edge lying on the crossing face is `On`, so in it, whichever faces
/// the edge bounds). Two exactly coincident pieces beside `v` hold the
/// same points, so they read the same touch, or cross the same way up
/// to their stored directions, which a `Through` reads apart. A
/// union's member edge is read from pairwise judgements of the same
/// kind (`emit_union`'s `Flush::sense_against`). Only the band, which
/// can decide two nearly coincident pieces differently, splits them.
///
/// # Panics
///
/// Where `read` is empty: a line holds an edge or more
/// ([`sets_per_line`]).
pub(super) fn sense_along_line(
    v: VertexKey,
    read: impl IntoIterator<Item = (NameRef, Sense)>,
) -> Result<Sense, NamingError> {
    let disagree = || NamingError::BandVerdictsDisagree {
        vertex: v,
        shape: DisagreeShape::FlushSensesDisagree,
    };
    let mut read = read.into_iter();
    let Some(first) = read.next() else {
        unreachable!(
            "a line at vertex {v:?} holds nothing: `sets_per_line` makes each line of one edge or \
             more"
        )
    };
    let Some(second) = read.next() else {
        return Ok(first.1);
    };
    let mut touch: Option<Sense> = None;
    let mut crosses = false;
    let mut entering = Vec::new();
    for (line, sense) in [first, second].into_iter().chain(read) {
        match sense {
            t @ (Sense::Outside | Sense::Inside) => {
                if touch.as_ref().is_some_and(|was| *was != t) {
                    return Err(disagree());
                }
                touch = Some(t);
            }
            Sense::Enters => {
                crosses = true;
                entering.push(line);
            }
            Sense::Leaves => crosses = true,
            Sense::Through { entering: sides } => {
                crosses = true;
                entering.extend(sides);
            }
        }
    }
    // Each thing either touches or crosses, so a line with no touch
    // crosses.
    match touch {
        Some(t) if !crosses => Ok(t),
        Some(_) => Err(disagree()),
        None => {
            entering.sort();
            entering.dedup();
            Ok(Sense::Through { entering })
        }
    }
}

/// What a boolean fused, read once per boolean: which result vertices are
/// one operand vertex ([`Fused::stands_for`]), and every pair of operand
/// keys a null edge (`BooleanNaming::null_copies`) leaves at one point,
/// both ways round. A null copy and a copy per cone
/// (`BooleanNaming::cone_splits`) both leave several result vertices at one
/// operand point: the first is read through `one_point`, the second through
/// [`Fused::stands_for`].
struct Fused {
    /// Each vertex another fused into (`vertex_merges`) → each that did,
    /// with its row, in the order they died.
    into: BTreeMap<VertexKey, Vec<(usize, VertexKey)>>,
    one_point: Vec<((topo::Operand, VertexKey), (topo::Operand, VertexKey))>,
    /// The copies per cone (`BooleanNaming::cone_splits`).
    cones: topo::ConeCopies,
    /// `BooleanNaming::restood`.
    restood: BTreeMap<VertexKey, Vec<VertexKey>>,
}

impl Fused {
    fn of(naming: &topo::BooleanNaming) -> Self {
        let mut fused = Self::from_rows(
            naming.vertex_merges.rows(),
            naming.cone_splits.clone(),
            &naming.null_copies,
        );
        fused.restood = naming.restood.clone();
        fused
    }

    /// From the zips' and the partings' fusions `(dead, kept)`
    /// (`vertex_merges`), the copies per cone and the null copies, each
    /// in the order made, with no vertex made where others had stood
    /// ([`Fused::of`] adds those).
    fn from_rows(
        merges: &[(VertexKey, VertexKey)],
        cones: topo::ConeCopies,
        null_copies: &[(topo::Operand, VertexKey, VertexKey)],
    ) -> Self {
        let mut into: BTreeMap<VertexKey, Vec<(usize, VertexKey)>> = BTreeMap::new();
        for (row, &(dead, kept)) in merges.iter().enumerate() {
            into.entry(kept).or_default().push((row, dead));
        }
        Self {
            into,
            one_point: null_copies
                .iter()
                .copied()
                .flat_map(|(side, x, y)| [((side, x), (side, y)), ((side, y), (side, x))])
                .collect(),
            cones,
            restood: BTreeMap::new(),
        }
    }

    /// **The vertices of the operands that result vertex `v` is**, by the
    /// keys the result had them under. A copy is minted on the result, so it
    /// is no key of either operand, and stands here as the vertex it copies,
    /// through every split. So is a vertex that a parting made where others
    /// had stood, and those stand here after it, one hop on: its own, and
    /// shared by each copy of it, which may have a face of only some.
    fn stands_for(&self, v: VertexKey) -> StandsFor {
        let mut own = Vec::new();
        let mut shared = Vec::new();
        let mut todo = std::collections::VecDeque::from([(v, usize::MAX)]);
        let mut first = true;
        // Total: a copy is new to the splits as it is made, so the walk
        // from a copy to the vertex it copies ends, and a fusion's dead
        // vertex fuses into no other.
        while let Some((at, before)) = todo.pop_front() {
            let mut hop = vec![at];
            while !hop.is_empty() {
                for &k in &hop {
                    let root = self.cones.root(k);
                    if first {
                        own.push(root);
                    } else if !own.contains(&root) && !shared.contains(&root) {
                        shared.push(root);
                    }
                    if let Some(copied) = self.cones.copied(k) {
                        todo.push_back(copied);
                    }
                }
                hop = hop
                    .iter()
                    .flat_map(|&k| {
                        let stood = self.restood.get(&k).into_iter().flatten();
                        let fused = self.into.get(&k).into_iter().flatten();
                        let fused = fused.filter(|&&(row, _)| row < before);
                        stood.copied().chain(fused.map(|&(_, dead)| dead))
                    })
                    .collect();
            }
            first = false;
        }
        StandsFor { own, shared }
    }
}

/// The vertices of the operands that one result vertex is
/// ([`Fused::stands_for`]).
struct StandsFor {
    /// The vertex itself and every vertex fused into it, nearest first:
    /// those fused straight into it, then those fused into one of them, each
    /// hop in the order they died. So a key one fusion from the survivor
    /// comes before a key it absorbed earlier, as when no chain formed.
    own: Vec<VertexKey>,
    /// What else each of `own` that is a copy per cone is: all that the
    /// vertex it copies was when it was copied, in the same order. A fusion
    /// made before the copy is of both, and one made after it is of the
    /// other cone alone.
    shared: Vec<VertexKey>,
}

/// **Every operand vertex result vertex `v` is**, `(operand, key)` in
/// that operand's clone keys: each it stands for ([`Fused::stands_for`]),
/// as [`keys_at`] reads them.
fn operand_vertex_keys(
    naming: &topo::BooleanNaming,
    inv_vertices: &BTreeMap<VertexKey, VertexKey>,
    fused: &Fused,
    v: VertexKey,
) -> Result<BTreeSet<(topo::Operand, VertexKey)>, NamingError> {
    let StandsFor { mut own, shared } = fused.stands_for(v);
    own.extend(shared);
    keys_at(naming, inv_vertices, fused, &own)
}

/// The operand keys at the point of the vertices `stand`
/// ([`Fused::stands_for`]): each read through the layout ([`operand_key`]),
/// and, transitively, every key a null edge (`BooleanNaming::null_copies`)
/// joins to any of those: it leaves two keys of one point.
fn keys_at(
    naming: &topo::BooleanNaming,
    inv_vertices: &BTreeMap<VertexKey, VertexKey>,
    fused: &Fused,
    stand: &[VertexKey],
) -> Result<BTreeSet<(topo::Operand, VertexKey)>, NamingError> {
    let mut keys = BTreeSet::new();
    for &k in stand {
        keys.insert(operand_key(naming, inv_vertices, k).0.of_operand());
    }
    loop {
        let new: Vec<_> = fused
            .one_point
            .iter()
            .filter(|(from, to)| keys.contains(from) && !keys.contains(to))
            .map(|&(_, to)| to)
            .collect();
        if new.is_empty() {
            return Ok(keys);
        }
        keys.extend(new);
    }
}

/// One operand edge with a piece the boolean classified at a result
/// vertex ([`senses_at`]).
struct EdgeSense {
    edge: OpSide<EdgeKey>,
    name: StableName,
    /// The sense; `None` for a transversal crossing of a seam edge no
    /// side of which the names settle ([`EdgeReading::read`]).
    sense: Option<Sense>,
}

/// One edge of a cut's fused tool that no one edge of the tool holds
/// whole, with pieces the boolean classified at a result vertex ([`senses_at`]).
struct FusedSense<'n> {
    /// The tool's faces on each side of it ([`Lies::Along`]).
    faces: &'n [Vec<FaceKey>; 2],
    /// Whether its pieces before the vertex and after it lie in the
    /// body's closed material.
    of: [BTreeSet<bool>; 2],
}

/// **The senses at the result vertex whose operand keys are `keys`**
/// (N2, [`operand_vertex_keys`]): each operand edge with a piece the
/// kernel classified beside the vertex ([`topo::EdgePieceClass`]), with
/// its sense against the other operand's closed body along the edge as
/// its operand stores it, read as [`edge_reading`] says: a seam edge's
/// as the side it enters along, cited as this node cites the operand's
/// faces. A piece `In` or `On` lies in the closed body. A piece of a cut's
/// fused tool is of the edges of the tool that it lies along at the vertex,
/// which stands at `p` ([`ToolEdges::lies`]). Where no one edge of the tool
/// holds it whole its classes come back beside them too, read where a
/// vertex cites it as a seam ([`fused_sense`]).
///
/// # Errors
///
/// [`NamingError::PartnerUnread`] where a key is one the boolean read no
/// partner of ([`topo::UnreadPartner`]), whose edges hold no class to
/// read a sense from; [`NamingError::UnsupportedCrossingSenses`] where one side of
/// the vertex holds pieces of one edge on both sides of the other
/// operand; [`NamingError::Emission`] where it holds no classified piece
/// ([`UNCLASSIFIED_SIDE`]); [`NamingError::UnsupportedSeamVertex`] where a
/// classified edge of a fused tool is one that nothing tells of the tool
/// ([`Lies::Untold`]), or ends at the vertex.
///
/// # Panics
///
/// Where a classified edge is one its operand's table does not name.
fn senses_at<'n, T: Decide>(
    node: RecipeNodeId,
    naming: &topo::BooleanNaming,
    (v, p): (VertexKey, Point3<T>),
    keys: &BTreeSet<(topo::Operand, VertexKey)>,
    a: &OperandCtx<'_, T>,
    b: &OperandCtx<'_, T>,
    tool_edges: &'n ToolEdges<'_, T>,
) -> Result<(Vec<EdgeSense>, Vec<FusedSense<'n>>), NamingError> {
    // A key the boolean read no partner of holds no class, by the
    // boolean's own account: its edges would drop out of the senses
    // unseen, so the crossing refuses naming why instead. A listed key
    // is an operand's own vertex, which the identity pass names first
    // (`name_boolean_vertices`), so this is reached only where its
    // operand's table names no vertex at any key the result vertex
    // holds.
    if let Some(u) = naming
        .unread_partners
        .iter()
        .find(|u| keys.contains(&(u.operand, u.vertex)))
    {
        return Err(NamingError::PartnerUnread {
            vertex: v,
            partner: u.partner,
            unread: *u,
        });
    }
    // (side, edge) → (the sides of the vertex in the closed body,
    // before it and after it).
    let mut sides: BTreeMap<(topo::Operand, EdgeKey), [BTreeSet<bool>; 2]> = BTreeMap::new();
    let mut fused: BTreeMap<EdgeKey, FusedSense<'n>> = BTreeMap::new();
    for row in &naming.edge_classes {
        if !keys.contains(&(row.operand, row.vertex)) {
            continue;
        }
        let (edge, in_body) = (row.clone_edge(), row.class != topo::SideCode::Out);
        let lies = match row.operand {
            topo::Operand::A => None,
            topo::Operand::B => tool_edges.lies(edge)?,
        };
        // Each edge the piece is of here, and whether it runs the piece's
        // way.
        let of = match lies {
            None => vec![(edge, true)],
            Some(Lies::Within(l)) => vec![(l.edge, l.same_way)],
            Some(Lies::Along {
                edges,
                sides: faces,
            }) => {
                let of = [BTreeSet::new(), BTreeSet::new()];
                let seam = fused.entry(edge).or_insert(FusedSense { faces, of });
                seam.of[usize::from(row.starts)].insert(in_body);
                let here = tool_edges.at(&edges, p)?.into_iter();
                here.map(|l| (l.edge, l.same_way)).collect()
            }
            // Its line would drop out of the crossing unseen, so the point
            // is not named.
            Some(Lies::Untold) => return Err(fused_tool_point(v)),
        };
        for (edge, same_way) in of {
            let at = sides.entry((row.operand, edge)).or_default();
            at[usize::from(row.starts == same_way)].insert(in_body);
        }
    }
    let mut out = Vec::with_capacity(sides.len());
    for ((side, edge), [before, after]) in sides {
        let op = match side {
            topo::Operand::A => a,
            topo::Operand::B => b,
        };
        let Some(name) = op.table.name_of(&ent(0, EntityKey::Edge(edge))) else {
            unreachable!(
                "operand edge {edge:?} of {side:?}, classified at result vertex {v:?}, is not \
                 named: `topo::EdgePieceClass::edge` reads an operand's own edge, and an \
                 operand's table is total over its body"
            )
        };
        // An edge of a fused tool that the boolean classed on one side only
        // ends here, at a point the fusing made.
        if side == topo::Operand::B
            && naming.fused_tool.is_some()
            && (before.is_empty() || after.is_empty())
        {
            return Err(fused_tool_point(v));
        }
        let name = name.clone();
        let sense = stored_sense(v, &before, &after)?;
        let sense = edge_reading(op.body, op.table, edge, &name)
            .read(sense, |s| {
                OpSide::on(side, ()).cite(node, a, b, &NameRef::new(s.clone()))
            })
            .ok();
        out.push(EdgeSense {
            edge: OpSide::on(side, edge),
            name,
            sense,
        });
    }
    Ok((out, fused.into_values().collect()))
}

/// **The name of a point that uniting a cut's tool made**, `v` in the cut's
/// result, where the tool's `lines` meet (N2, `names/README.md`), as a union
/// of the tool's parts names it, with whether it descends from a tie: the
/// `Crossing` of one line and the face across it, or the `EdgeCrossing` of
/// several. A line lies in the closed body of the tool's other solids on just
/// the sides of the point on which the material has it no more
/// ([`Meeting::rims`]). `None` where no line meets anything there.
///
/// # Errors
///
/// [`NamingError::UnsupportedSeamVertex`] where one line meets several faces;
/// or as [`sense_of`] and [`sense_along_line`].
fn tool_point<T: Decide>(
    node: RecipeNodeId,
    v: VertexKey,
    lines: &Meeting,
    a: &OperandCtx<'_, T>,
    b: &OperandCtx<'_, T>,
    bnd: geom_core::Band,
) -> Result<Option<(NameRef, bool)>, NamingError> {
    let (side, mut tied) = (topo::Operand::B, false);
    let cite = |n: &NameRef| OpSide::on(side, ()).cite(node, a, b, n);
    let (mut edges, mut senses) = (BTreeSet::new(), Vec::with_capacity(lines.rims.len()));
    for (&edge, has) in &lines.rims {
        let up = upstream_name(b.table, b.node, ent(0, EntityKey::Edge(edge)))?;
        tied |= up.tied;
        let [before, after] = has.map(|has| BTreeSet::from([!has]));
        let sense = edge_reading(b.body, b.table, edge, &up.name)
            .read(stored_sense(v, &before, &after)?, |s| {
                cite(&NameRef::new(s.clone()))
            })
            .ok();
        senses.push(EdgeSense {
            edge: OpSide::B(edge),
            name: (*up.name).clone(),
            sense,
        });
        edges.insert(up.name);
    }
    let edges: Vec<NameRef> = edges.into_iter().collect();
    let mut run = Vec::new();
    for on in flush_lines(&edges, b, bnd)? {
        let mut read = Vec::with_capacity(on.len());
        for e in &on {
            read.push((edge_line(&cite(e)), sense_of(v, &senses, side, e)?));
        }
        run.push(RunLine {
            line: line_name(node, read.iter().map(|(l, _)| l.clone())),
            sense: sense_along_line(v, read)?,
        });
    }
    // A face of the material by the tool's faces that it holds.
    let mut face = |held: &[FaceKey]| -> Result<NameRef, NamingError> {
        let mut cited = Vec::with_capacity(held.len());
        for &f in held {
            let up = upstream_name(b.table, b.node, ent(0, EntityKey::Face(f)))?;
            cited.push(OpSide::B(f).cite_whole(node, a, b, &up));
        }
        let of = HeldFace::of(node, cited, held.iter().copied().collect());
        tied |= of.lineage.tied();
        Ok(of.base)
    };
    // Seams between the same two names are one line, as their edges are one
    // group.
    let mut seams: BTreeMap<[NameRef; 2], [bool; 2]> = BTreeMap::new();
    for ([x, y], &[before, after]) in &lines.seams {
        let (x, y) = (face(x)?, face(y)?);
        let (line, has) = if y < x {
            ([y, x], [after, before])
        } else {
            ([x, y], [before, after])
        };
        let on = seams.entry(line).or_default();
        *on = [on[0] | has[0], on[1] | has[1]];
    }
    for ([x, y], has) in seams {
        // It runs in along the side whose loop runs it into the others.
        let sense = match has {
            [true, true] => Sense::Outside,
            [true, false] => Sense::Through {
                entering: vec![x.clone()],
            },
            _ => Sense::Through {
                entering: vec![y.clone()],
            },
        };
        let seam = name1(EntityKind::Edge, node, RoleSeg::Seam { a: x, b: y });
        run.push(RunLine {
            line: edge_line(&NameRef::new(seam)),
            sense,
        });
    }
    let seg = if run.len() >= 2 {
        run.sort();
        RoleSeg::EdgeCrossing(run)
    } else {
        let Some(RunLine { line: edge, sense }) = run.pop() else {
            return Ok(None);
        };
        let across: Result<BTreeSet<NameRef>, _> =
            lines.across.iter().map(|held| face(held)).collect();
        let mut across = across?.into_iter();
        match (across.next(), across.next()) {
            (None, _) => return Ok(None),
            (Some(face), None) => RoleSeg::Crossing { edge, sense, face },
            (Some(_), Some(_)) => {
                return Err(NamingError::UnsupportedSeamVertex {
                    vertex: v,
                    shape: SeamVertexShape::LineAcrossSeveralFaces,
                });
            }
        }
    };
    let name = canonical::form(name1(EntityKind::Vertex, node, seg));
    Ok(Some((NameRef::new(name), tied)))
}

/// The refusal of a point where the parts of a cut's fused tool meet.
fn fused_tool_point(vertex: VertexKey) -> NamingError {
    NamingError::UnsupportedSeamVertex {
        vertex,
        shape: SeamVertexShape::FusedToolPoint,
    }
}

/// The sense at `vertex` of an edge as it is stored, from the classes of
/// its pieces before the vertex and after it.
///
/// # Errors
///
/// As [`side_in_body`].
fn stored_sense(
    vertex: VertexKey,
    before: &BTreeSet<bool>,
    after: &BTreeSet<bool>,
) -> Result<Sense, NamingError> {
    Ok(
        match (side_in_body(vertex, before)?, side_in_body(vertex, after)?) {
            (false, true) => Sense::Enters,
            (true, false) => Sense::Leaves,
            (false, false) => Sense::Outside,
            (true, true) => Sense::Inside,
        },
    )
}

/// What a fused seam does at a vertex ([`fused_sense`]).
enum FusedLine {
    /// It runs through, with this sense.
    Runs(Sense),
    /// It ends there: a point that the fusing made.
    Ends,
    /// None that lies between the two sides was classified there.
    Unclassed,
}

/// **The sense at `vertex` of the seam between `sides`**, along which a
/// cut fused its tool, among the vertex's [`senses_at`]: which of the
/// sides each fused seam classified there has its loop run along, read by
/// the tool's faces they hold, as [`EdgeReading::Sides`] reads it.
///
/// # Errors
///
/// As [`stored_sense`]; [`NamingError::UnsupportedCrossingSenses`] where
/// two such seams read different senses; [`NamingError::Emission`] where
/// each side holds faces of both sides of one ([`UNSIDED`]).
fn fused_sense(
    vertex: VertexKey,
    senses: &[FusedSense<'_>],
    sides: [&NameRef; 2],
    side_holds: &SideHolds,
) -> Result<FusedLine, NamingError> {
    let mut found: Option<Sense> = None;
    for FusedSense { faces, of } in senses {
        let holds = |s: usize, f: usize| {
            held_by_side(side_holds, sides[s])
                .iter()
                .any(|d| matches!(d, OpSide::B(k) if faces[f].contains(k)))
        };
        let (with, against) = match (holds(0, 0) && holds(1, 1), holds(1, 0) && holds(0, 1)) {
            (false, false) => continue,
            (true, false) => (sides[0], sides[1]),
            (false, true) => (sides[1], sides[0]),
            (true, true) => return Err(NamingError::Emission { what: UNSIDED }),
        };
        if of.iter().any(BTreeSet::is_empty) {
            return Ok(FusedLine::Ends);
        }
        let reading = EdgeReading::Sides {
            with: with.name().clone(),
            against: against.name().clone(),
        };
        let sense = reading.read(stored_sense(vertex, &of[0], &of[1])?, |s| {
            NameRef::new(s.clone())
        })?;
        if found.as_ref().is_some_and(|was| *was != sense) {
            return Err(NamingError::UnsupportedCrossingSenses {
                vertex,
                shape: CrossingSensesShape::NameReadsTwoSenses,
            });
        }
        found = Some(sense);
    }
    Ok(found.map_or(FusedLine::Unclassed, FusedLine::Runs))
}

/// The operand faces seam side `side` holds.
///
/// # Panics
///
/// Where the edge pass recorded no such side: it records both sides of
/// each seam it groups as it groups it.
#[track_caller]
fn held_by_side<'h>(side_holds: &'h SideHolds, side: &NameRef) -> &'h [OpSide<FaceKey>] {
    let Some(held) = side_holds.get(side) else {
        unreachable!(
            "seam side {side:?} holds no operand face: the edge pass records both sides of each \
             seam it groups as it groups it"
        )
    };
    held
}

/// The operand faces that operand edges `edges` bound.
fn bounded_by<T: Decide>(
    edges: impl IntoIterator<Item = OpSide<EdgeKey>>,
    a: &OperandCtx<'_, T>,
    b: &OperandCtx<'_, T>,
) -> BTreeSet<OpSide<FaceKey>> {
    let mut bounded = BTreeSet::new();
    for r in edges {
        let (op, k) = r.of(a, b);
        let (f0, f1) = live_edge_sides(
            op.body,
            k,
            "its operand's table names it, and a table names its own body's live entities",
        );
        bounded.extend([r.with(f0), r.with(f1)]);
    }
    bounded
}

/// **Whether one side of a vertex lies in the other operand's closed
/// body** along a crossed edge, from the classes of the edge's pieces
/// there (`true` for `In` or `On`).
///
/// # Errors
///
/// [`NamingError::UnsupportedCrossingSenses`] at `vertex` where its pieces there
/// read both ways; [`NamingError::Emission`] where no piece there was
/// classified ([`UNCLASSIFIED_SIDE`]).
fn side_in_body(vertex: VertexKey, classes: &BTreeSet<bool>) -> Result<bool, NamingError> {
    match classes.len() {
        0 => Err(NamingError::Emission {
            what: UNCLASSIFIED_SIDE,
        }),
        1 => Ok(classes.contains(&true)),
        _ => Err(NamingError::UnsupportedCrossingSenses {
            vertex,
            shape: CrossingSensesShape::PiecesBothSides,
        }),
    }
}

/// A crossed edge has a side at the crossing with no piece classified.
/// [`senses_at`] reads only a vertex no operand names, which lies inside
/// each edge it is on and so holds a piece of it on both sides, and the
/// boolean classes every piece at a vertex whose partner it read
/// ([`NamingError::PartnerUnread`] is the one it did not), so this is a
/// row the boolean owed. It stays typed rather than a panic: a legal
/// document reached its union twin (`work/borders/` row
/// `a-whole-ball-cut-by-a-tilted-brick-refuses-an-unclassified-member-edge-side`),
/// and the crossing's "no piece the boolean classified" is reached too,
/// so no one has shown a correct kernel never reaches it.
const UNCLASSIFIED_SIDE: &str = "a crossing's edge has a side the boolean classified no piece of: \
                                 a vertex no operand names lies inside each edge it is on, and the \
                                 boolean classes the pieces on both sides of it";

#[cfg(test)]
mod side_tests {
    #![allow(clippy::unwrap_used)]

    use std::collections::BTreeSet;

    use super::{VertexKey, side_in_body};

    /// **A side of a crossing with no classified piece refuses typed**
    /// (N2): a vertex that is not an operand's own holds the edge on
    /// both sides, so a missing class is a row the boolean owed.
    #[test]
    fn a_side_with_no_classified_piece_refuses() {
        assert!(matches!(
            side_in_body(VertexKey::default(), &BTreeSet::new()),
            Err(super::NamingError::Emission { what }) if what == super::UNCLASSIFIED_SIDE
        ));
    }

    /// One class reads its side; two are a crossing no rule reads, at
    /// the vertex asked about.
    #[test]
    fn a_side_reads_its_one_class() {
        let v = VertexKey::default();
        assert!(side_in_body(v, &BTreeSet::from([true])).unwrap());
        assert!(!side_in_body(v, &BTreeSet::from([false])).unwrap());
        assert!(matches!(
            side_in_body(v, &BTreeSet::from([true, false])),
            Err(super::NamingError::UnsupportedCrossingSenses {
                vertex,
                shape: super::CrossingSensesShape::PiecesBothSides,
            }) if vertex == v
        ));
    }
}

#[cfg(test)]
mod fused_tests {
    #![allow(clippy::unwrap_used)]

    use super::{BTreeMap, Fused, StandsFor, VertexKey, operand_vertex_keys};
    use topo::ConeCopies;
    use topo::Operand::B;

    fn vk(i: u64) -> VertexKey {
        VertexKey::from(slotmap::KeyData::from_ffi((1 << 32) | i))
    }

    /// The copies per cone of `rows`, each with how many fusions came
    /// before it.
    fn copies<const N: usize>(rows: [(VertexKey, VertexKey, usize); N]) -> ConeCopies {
        ConeCopies::from_copies(rows).unwrap()
    }

    /// **A survivor stands for every key fused into it, nearest
    /// first**: `b` died into `a1` before `a1` died
    /// into `a2`, so `b` reaches `a2` only through a chain, and comes
    /// after both keys `a2` absorbed directly, which keep the order
    /// they died in.
    #[test]
    fn a_chain_of_fusions_reaches_the_survivor_nearest_first() {
        let (b, c, a1, a2) = (vk(1), vk(2), vk(3), vk(4));
        let fused = Fused::from_rows(&[(b, a1), (c, a2), (a1, a2)], copies([]), &[]);
        assert_eq!(
            fused.stands_for(a2).own,
            [a2, c, a1, b],
            "itself, then what fused into it, nearest first"
        );
    }

    /// **A copy a parting made is what the vertex it copies was then**: `b`
    /// had fused into `a` when the copy was made, so both cones hold it,
    /// and `late` fused into `a` afterwards, on `a`'s cone alone. A copy of
    /// that copy is what the first was.
    #[test]
    fn a_partings_copy_is_what_its_vertex_was_when_it_was_made() {
        let (a, b, late, copy, again) = (vk(1), vk(2), vk(3), vk(4), vk(5));
        let fused = Fused::from_rows(
            &[(b, a), (late, a)],
            copies([(copy, a, 1), (again, copy, 2)]),
            &[],
        );
        let read = |v| {
            let StandsFor { own, shared } = fused.stands_for(v);
            (own, shared)
        };
        assert_eq!(read(a), (vec![a, b, late], vec![]), "the vertex copied");
        assert_eq!(read(copy), (vec![a], vec![b]), "the copy");
        assert_eq!(read(again), (vec![a], vec![b]), "a copy of the copy");
    }

    /// **A copy the zip made is the vertex it copies and what fused into
    /// the copy itself**: the zip splits before it fuses, so `x`, which
    /// fused into the other cone's vertex, is none of this one's.
    #[test]
    fn a_zips_copy_holds_none_of_the_other_cones_fusions() {
        let (a, x, y, copy) = (vk(1), vk(2), vk(3), vk(4));
        let fused = Fused::from_rows(&[(x, a), (y, copy)], copies([(copy, a, 0)]), &[]);
        let read = |v| {
            let StandsFor { own, shared } = fused.stands_for(v);
            (own, shared)
        };
        assert_eq!(read(a), (vec![a, x], vec![]), "the vertex copied");
        assert_eq!(read(copy), (vec![a, y], vec![]), "the copy");
    }

    /// **A copy of a vertex that a parting made where others had stood is
    /// those too**: `made` stands where `x` and `y` did, and its copy shares
    /// them. One of them can have gone whole to the other cone, so the copy is
    /// named by either only where a face of it is there ([`corners_held`]).
    #[test]
    fn a_copy_of_a_vertex_made_where_others_stood_is_those_too() {
        let (x, y, made, copy) = (vk(1), vk(2), vk(3), vk(4));
        let mut fused = Fused::from_rows(&[], copies([(copy, made, 0)]), &[]);
        fused.restood = BTreeMap::from([(made, vec![x, y])]);
        for (v, want) in [
            (made, (vec![made, x, y], vec![])),
            (copy, (vec![made], vec![x, y])),
        ] {
            let StandsFor { own, shared } = fused.stands_for(v);
            assert_eq!((own, shared), want, "{v:?}");
        }
    }

    /// The operand keys of result vertex `r`, the graft of B's `kb`,
    /// under `fused`.
    fn b_keys_of(fused: &Fused, r: VertexKey, kb: VertexKey) -> Vec<VertexKey> {
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Grafted,
            ..topo::BooleanNaming::default()
        };
        let inv = BTreeMap::from([(r, kb)]);
        operand_vertex_keys(&naming, &inv, fused, r)
            .unwrap()
            .into_iter()
            .map(|(side, k)| {
                assert_eq!(side, B, "a B vertex's keys are B's");
                k
            })
            .collect()
    }

    /// **A copy of a null copy of the vertex is the vertex too**: one
    /// null edge leaves `kb` a copy `kc`, and another leaves `kc` a
    /// copy `w`, as a ring's struts hang from one another.
    #[test]
    fn a_chain_of_null_copies_is_the_vertex() {
        let (r, kb, kc, w) = (vk(10), vk(1), vk(2), vk(3));
        let fused = Fused::from_rows(&[], copies([]), &[(B, kb, kc), (B, kc, w)]);
        let mut want = vec![kb, kc, w];
        want.sort_unstable();
        assert_eq!(b_keys_of(&fused, r, kb), want, "the copies");
    }
}

/// **The sense at a vertex of `side`'s edge `edge`**, among the
/// vertex's [`senses_at`].
///
/// # Errors
///
/// [`NamingError::UnsupportedCrossingSenses`] at `vertex` where edges sharing its
/// name read different senses; [`NamingError::Emission`] where no piece
/// of the edge is classified at the vertex, or where the edge is a seam
/// it crosses whose side it enters along the names do not settle
/// ([`UNSIDED`]).
fn sense_of(
    vertex: VertexKey,
    senses: &[EdgeSense],
    side: topo::Operand,
    edge: &StableName,
) -> Result<Sense, NamingError> {
    let bug = |what| NamingError::Emission { what };
    let mut read = senses
        .iter()
        .filter(|s| s.edge.operand() == side && s.name == *edge);
    let first = read.next().ok_or(bug(
        "a crossing's edge has no piece the boolean classified at the crossing",
    ))?;
    if read.any(|s| s.sense != first.sense) {
        return Err(NamingError::UnsupportedCrossingSenses {
            vertex,
            shape: CrossingSensesShape::NameReadsTwoSenses,
        });
    }
    first.sense.clone().ok_or(bug(UNSIDED))
}

/// A corner of an operand that a result vertex is, as the result cites it.
#[derive(Clone)]
struct Corner {
    side: OpSide<VertexKey>,
    name: NameRef,
    lineage: Lineage,
}

/// The operand vertices that a result vertex stands for, and the operand keys
/// there.
type CornersRead<'a> = (
    &'a [OpSide<VertexKey>],
    &'a BTreeSet<(topo::Operand, VertexKey)>,
);

/// **The corners of one operand that result vertex `vertex` is**, each with
/// its name: none where no operand names it. `named_in` gives the named
/// corners that one operand vertex is, which is several where a cut's tool was
/// united at a corner of several parts. Each of `read` is the
/// operand vertices that it stands for and the operand keys there, those of
/// its own and then those it shares with the vertex it copies
/// ([`StandsFor`]); the second is read only where the first names nothing, and
/// only for the named corners that `reaches` says have a part of a face at `vertex`:
/// the record it is read from is of vertices, and a corner in it can have gone
/// whole to another copy.
///
/// Of each, the vertices it stands for come first, then the keys, then the
/// vertex that a contact row pairs one of them with ([`contact_identity`]).
/// The first corner that an operand names says which operand, and every other
/// of that operand's is held with it. The other operand's corner there is
/// not said.
///
/// # Errors
///
/// What `named_in` and [`contact_identity`] refuse.
fn corners_held(
    vertex: VertexKey,
    read: [CornersRead<'_>; 2],
    contacts: &topo::ReductionContacts,
    named_in: impl Fn(OpSide<VertexKey>) -> Result<Vec<Corner>, NamingError>,
    reaches: impl Fn(OpSide<VertexKey>) -> bool,
) -> Result<Vec<Corner>, NamingError> {
    let [own, shared] = read;
    let own = corners_read(vertex, own, contacts, &named_in)?;
    if !own.is_empty() {
        return Ok(own);
    }
    corners_read(vertex, shared, contacts, |side| {
        let mut named = named_in(side)?;
        named.retain(|corner| reaches(corner.side));
        Ok(named)
    })
}

/// One reading of [`corners_held`].
fn corners_read(
    vertex: VertexKey,
    (stand, keys): CornersRead<'_>,
    contacts: &topo::ReductionContacts,
    named_in: impl Fn(OpSide<VertexKey>) -> Result<Vec<Corner>, NamingError>,
) -> Result<Vec<Corner>, NamingError> {
    let corners_among = |among: &[OpSide<VertexKey>]| {
        let mut found: Vec<Corner> = Vec::new();
        for &side in among {
            let first = found.first().map(|first| first.side.operand());
            if first.is_some_and(|o| o != side.operand()) {
                continue;
            }
            for corner in named_in(side)? {
                if !found.iter().any(|held| held.side == corner.side) {
                    found.push(corner);
                }
            }
        }
        Ok::<_, NamingError>(found)
    };
    let mut held = corners_among(stand)?;
    if held.is_empty() {
        let joined: Vec<_> = keys.iter().map(|&(o, k)| OpSide::on(o, k)).collect();
        held = corners_among(&joined)?;
    }
    if held.is_empty() {
        held.extend(contact_identity(vertex, keys, contacts, &named_in)?);
    }
    Ok(held)
}

/// **The operand vertex the reduction's contact rows pair result
/// vertex `vertex` with**, where no operand names any of its own keys
/// `keys` ([`operand_vertex_keys`]): the other operand's vertex in
/// every vertex-pair row (`ReductionContacts::vv`) that holds one of
/// them. A vertex-on-face row (`ReductionContacts::on`) is not read: it
/// holds the resting vertex's own key and a face, no second vertex key
/// at the point to pair with, so it can name a result vertex only
/// through that key, which `keys` already reads.
fn contact_identity(
    vertex: VertexKey,
    keys: &BTreeSet<(topo::Operand, VertexKey)>,
    contacts: &topo::ReductionContacts,
    named_in: impl Fn(OpSide<VertexKey>) -> Result<Vec<Corner>, NamingError>,
) -> Result<Vec<Corner>, NamingError> {
    let mut named = Vec::new();
    for row in contacts.vv() {
        let partner = if keys.contains(&(topo::Operand::A, row.a)) {
            OpSide::B(row.b)
        } else if keys.contains(&(topo::Operand::B, row.b)) {
            OpSide::A(row.a)
        } else {
            continue;
        };
        let corners = named_in(partner)?;
        if !corners.is_empty() {
            named.push(corners);
        }
    }
    one_partner(vertex, named)
}

/// The one contact-record partner a vertex is named by, from the
/// named partners of EVERY row that pairs it: none is no partner, one
/// by its operand and its names, however many rows carry it, is that partner
/// (tie-descended if any row's is), and several distinct ones refuse
/// ([`NamingError::SeamVertexPartners`]) rather than choose.
fn one_partner(vertex: VertexKey, named: Vec<Vec<Corner>>) -> Result<Vec<Corner>, NamingError> {
    let called = |of: &[Corner]| -> BTreeSet<(topo::Operand, NameRef)> {
        let each = of.iter().map(|c| (c.side.operand(), c.name.clone()));
        each.collect()
    };
    let mut distinct: Vec<Vec<Corner>> = Vec::new();
    for row in named {
        match distinct.iter_mut().find(|d| called(d) == called(&row)) {
            Some(d) => {
                if row.iter().any(|c| c.lineage.tied()) {
                    *d = row;
                }
            }
            None => distinct.push(row),
        }
    }
    if distinct.len() > 1 {
        let mut candidates: Vec<StableName> = distinct
            .iter()
            .flatten()
            .map(|c| (*c.name).clone())
            .collect();
        candidates.sort();
        return Err(NamingError::SeamVertexPartners { vertex, candidates });
    }
    Ok(distinct.pop().unwrap_or_default())
}

/// The operand edge a seam vertex's parent name denotes, if it is a
/// uniquely named edge of that operand's table.
fn crossed_edge(parent: &StableName, table: &NameTable) -> Option<EdgeKey> {
    if parent.kind != EntityKind::Edge {
        return None;
    }
    match table.lookup(parent) {
        Some(Entry::Unique(e)) => match e.key {
            EntityKey::Edge(k) => Some(k),
            _ => None,
        },
        _ => None,
    }
}

/// Where a point lies against a [`Segment`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OnSegment {
    /// Off the segment's line, or on it past one of its ends.
    Off,
    /// At its start.
    AtStart,
    /// At its end.
    AtEnd,
    /// On the line, strictly between the ends.
    Inside,
}

/// **An edge's closed segment, start to end** — the one place a point's
/// position against an edge is read: [`Segment::place_as`] says whether it
/// lies on the segment.
pub(super) struct Segment<T: Decide> {
    edge: EdgeKey,
    q0: Point3<T>,
    q1: Point3<T>,
    d: Vec3<T>,
    len: T,
}

impl<T: Decide> Segment<T> {
    /// Edge `e` of `body`, from its `he_plus` start to its end.
    #[track_caller]
    pub(super) fn of_edge(body: &Body<T>, e: EdgeKey) -> Self {
        let (v0, v1) = edge_ends(body, e);
        let (q0, q1) = (vertex_point(body, v0), vertex_point(body, v1));
        let d = q1 - q0;
        Segment {
            edge: e,
            q0,
            q1,
            d,
            len: d.norm(),
        }
    }

    /// Whether segment `other` runs the same way as this one along
    /// this one's line (`Some(true)`), the other way (`Some(false)`), or
    /// does not lie on it (`None`): its two ends on the line, then the
    /// sign of the two directions' dot, each as `read`.
    ///
    /// # Errors
    ///
    /// [`NamingError::Escalated`] where a verdict falls in the band;
    /// [`NamingError::WayInZeroBand`] where the dot decides zero. A
    /// certified edge spans at least the escalate band, K zero bands, but
    /// its ends may each lie up to a zero band off this line, so at
    /// K ≤ √5 its projection on the line can fall in the zero band.
    pub(super) fn runs_with_as(
        &self,
        other: &Self,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<Option<bool>, NamingError> {
        if !(self.on_line_as(other.q0, read, bnd)? && self.on_line_as(other.q1, read, bnd)?) {
            return Ok(None);
        }
        let way = decide(read, Margin::over_lever(self.d.dot(other.d), self.len), bnd)
            .map_err(NamingError::escalated)?;
        match way {
            Sign::Positive => Ok(Some(true)),
            Sign::Negative => Ok(Some(false)),
            Sign::Zero => Err(NamingError::WayInZeroBand {
                edge: other.edge,
                shape: WayShape::Line,
            }),
        }
    }

    /// Whether `p` lies on the segment's LINE, decided through
    /// `predicate` over its distance off it: the first verdict
    /// [`Segment::place_as`] takes.
    pub(super) fn on_line_as(
        &self,
        p: Point3<T>,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<bool, NamingError> {
        let off = decide(
            read,
            Margin::over_lever((p - self.q0).cross(self.d).norm(), self.len),
            bnd,
        )
        .map_err(NamingError::escalated)?;
        Ok(off == Sign::Zero)
    }

    /// Where `p` lies, decided as `read` over lengths: first
    /// its distance off the line, and only for a point ON it the
    /// distances past each end (a `Negative` one is off the segment, a
    /// `Zero` one at that end). A point off the line costs one verdict.
    /// An in-band margin escalates typed.
    pub(super) fn place_as(
        &self,
        p: Point3<T>,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<OnSegment, NamingError> {
        if !self.on_line_as(p, read, bnd)? {
            return Ok(OnSegment::Off);
        }
        let sign = |m: Margin<T>| decide(read, m, bnd).map_err(NamingError::escalated);
        let past0 = sign(Margin::over_lever((p - self.q0).dot(self.d), self.len))?;
        let past1 = sign(Margin::over_lever((self.q1 - p).dot(self.d), self.len))?;
        Ok(match (past0, past1) {
            (Sign::Zero, Sign::Zero | Sign::Positive) => OnSegment::AtStart,
            (Sign::Positive, Sign::Zero) => OnSegment::AtEnd,
            (Sign::Positive, Sign::Positive) => OnSegment::Inside,
            _ => OnSegment::Off,
        })
    }

    /// The sign of `p − q` along the segment's direction, decided
    /// as `read` over the length between them.
    fn ahead_as(
        &self,
        p: Point3<T>,
        q: Point3<T>,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<Sign, NamingError> {
        decide(read, Margin::over_lever((p - q).dot(self.d), self.len), bnd)
            .map_err(NamingError::escalated)
    }

    /// Whether `stretch` overlaps this segment over a length, both read as
    /// offsets along it: how far off its line the stretch stands is not
    /// asked.
    pub(super) fn runs_beside_as(
        &self,
        stretch: &CarrierArc<T>,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<bool, NamingError> {
        let ahead = |p, q| Ok::<_, NamingError>(self.ahead_as(p, q, read, bnd)? == Sign::Positive);
        let (lo, hi) = if ahead(stretch.p0, stretch.p1)? {
            (stretch.p1, stretch.p0)
        } else {
            (stretch.p0, stretch.p1)
        };
        Ok(ahead(hi, self.q0)? && ahead(self.q1, lo)?)
    }

    /// **How this segment lies along `candidates`**, each a key and its
    /// two end points: the candidates on its line that overlap it over
    /// a length, those of them it lies within, and whether together
    /// they cover it end to end ([`walk_cover`]). Every verdict goes
    /// as `read`.
    pub(super) fn cover_as<K>(
        &self,
        candidates: impl IntoIterator<Item = (K, Point3<T>, Point3<T>)>,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<Cover<K>, NamingError> {
        let mut runs = Vec::new();
        for (k, p0, p1) in candidates {
            let stretch = if self.on_line_as(p0, read, bnd)? && self.on_line_as(p1, read, bnd)? {
                match self.ahead_as(p0, p1, read, bnd)? {
                    Sign::Positive => vec![(p1, p0)],
                    _ => vec![(p0, p1)],
                }
            } else {
                Vec::new()
            };
            runs.push((k, stretch, true));
        }
        walk_cover(runs, (self.q0, self.q1), |p, q| {
            Ok(self.ahead_as(p, q, read, bnd)? == Sign::Positive)
        })
    }
}

/// **The flush rule's walk** (`names/README.md`, "Flush edges"), one
/// for a straight edge ([`Segment::cover_as`]) and a curved one
/// ([`Track::cover_as`]): over an edge's span from `start` to `end`, where
/// `ahead(p, q)` says `p` lies strictly past `q` along the edge. Each
/// candidate comes as the stretches of the span's parameter it holds
/// (a segment's one; an arc's, and that arc a period back) and whether
/// it may hold the edge whole. A candidate one of whose stretches
/// overlaps the span over a length runs along it; one that also holds
/// it end to end, the edge lies within; and the walk from the start,
/// each step to the farthest end of a stretch that starts at or before
/// the cursor and reaches past it, says whether they cover it.
fn walk_cover<K, S: Copy>(
    candidates: impl IntoIterator<Item = (K, Vec<(S, S)>, bool)>,
    (start, end): (S, S),
    ahead: impl Fn(S, S) -> Result<bool, NamingError>,
) -> Result<Cover<K>, NamingError> {
    let mut out = Cover {
        within: Vec::new(),
        along: Vec::new(),
        covered: false,
    };
    let mut spans: Vec<(S, S)> = Vec::new();
    for (k, stretches, may_hold) in candidates {
        let (mut overlaps, mut within) = (false, false);
        for (lo, hi) in stretches {
            if !ahead(hi, start)? || !ahead(end, lo)? {
                continue;
            }
            overlaps = true;
            within |= may_hold && !ahead(lo, start)? && !ahead(end, hi)?;
            spans.push((lo, hi));
        }
        if within {
            out.within.push(k);
        } else if overlaps {
            out.along.push(k);
        }
    }
    let mut at = start;
    loop {
        if !ahead(end, at)? {
            out.covered = true;
            break;
        }
        let mut next: Option<S> = None;
        for &(lo, hi) in &spans {
            if !ahead(lo, at)?
                && ahead(hi, at)?
                && match next {
                    None => true,
                    Some(n) => ahead(hi, n)?,
                }
            {
                next = Some(hi);
            }
        }
        match next {
            Some(n) => at = n,
            None => break,
        }
    }
    Ok(out)
}

/// What [`Segment::cover_as`] found: the candidates the segment lies
/// within, those it only overlaps, and whether all of them together
/// cover it.
pub(super) struct Cover<K> {
    pub(super) within: Vec<K>,
    pub(super) along: Vec<K>,
    pub(super) covered: bool,
}

/// A candidate for [`Track::cover_as`]: an edge's two end points, the
/// point halfway along it, and whether it is closed (one vertex at
/// both ends, structurally).
#[derive(Clone, Debug)]
pub(super) struct CarrierArc<T: Decide> {
    pub(super) p0: Point3<T>,
    pub(super) mid: Point3<T>,
    pub(super) p1: Point3<T>,
    pub(super) closed: bool,
}

/// **An edge's span along its certified carrier** — [`Segment`]'s twin
/// for a curved edge, the reading the flush rule takes on a curved
/// carrier (`names/README.md`, "Flush edges"). Positions are carrier
/// parameters, as offsets from the edge's start in its direction;
/// lengths between them are metered in metres through the carrier's
/// greatest speed over every parameter
/// ([`geom::carrier_speed::speed_range`]), so no verdict depends on
/// which edge of the carrier reads it, and a stretch decided zero is
/// within the zero band in metres. A closed edge is its carrier's whole
/// period: nothing [`Track::cover_as`] says of it depends on where its
/// vertex sits, which has no identity of its own (`docs/DESIGN.md`,
/// maximal edges).
pub(super) struct Track<T: Decide> {
    edge: EdgeKey,
    carrier: geom::Curve3<T>,
    t0: T,
    mid: T,
    len: T,
    period: Option<T>,
    closed: bool,
    rate: geom_core::SupSpeed<T>,
}

impl<T: Decide> Track<T> {
    /// Edge `e` of `body` along its certified carrier, from its
    /// `he_plus` start to its end.
    pub(super) fn of_edge(body: &Body<T>, e: EdgeKey) -> Result<Self, NamingError> {
        let curve = certified_curve(body, e);
        let (v0, v1) = edge_ends(body, e);
        Self::on(e, curve.carrier().clone(), curve.params(), v0 == v1)
    }

    /// Edge `e` on `carrier` over `(t0, t1)`, `closed` when one vertex
    /// ends it at both ends.
    fn on(
        e: EdgeKey,
        carrier: geom::Curve3<T>,
        (t0, t1): (T, T),
        closed: bool,
    ) -> Result<Self, NamingError> {
        let period = match carrier {
            geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..) | geom::Curve3::Spiric { .. } => {
                // period: owed — should read its carrier's or chart's period; filed in
                // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
                Some(T::from_f64(std::f64::consts::TAU))
            }
            // A clamped spline closes where its one span ends.
            geom::Curve3::Line(..) | geom::Curve3::Nurbs(..) => None,
            geom::Curve3::Periodic(..) => carrier.period().map(|p| p.length()),
        };
        let len = match (closed, period) {
            (true, Some(p)) => p,
            (true, None) | (false, _) => t1 - t0,
        };
        let mid = geom::mid_param(t0, t1);
        let rate = geom::carrier_speed::speed_sup(&carrier);
        Ok(Track {
            edge: e,
            carrier,
            t0,
            mid,
            len,
            period,
            closed,
            rate,
        })
    }

    /// The sign of the stretch `x` along the carrier, metered by its
    /// greatest speed.
    fn sign_as(&self, x: T, read: NameRead, bnd: geom_core::Band) -> Result<Sign, NamingError> {
        decide(read, Margin::metered_sup(x, self.rate), bnd).map_err(NamingError::escalated)
    }

    /// `p`'s offset from the start along the carrier, where `p` lies on
    /// the carrier (its distance from the carrier's point at its
    /// recovered parameter decided zero as `read`); `None` off
    /// it. On a periodic carrier the offset lies in `[0, period)`: zero
    /// at the start, decided first, and otherwise read from the point
    /// half a period on ([`geom::Curve3::param_near`] anchored there)
    /// and reduced into one period ([`Track::forward`]), so the one
    /// point whose reading the anchor cuts, and where the reduction
    /// jumps, is the start.
    /// A closed arc's whole turn is `arc.closed`, which
    /// [`Self::stretches_as`] answers from whatever its offsets read.
    ///
    /// # Errors
    ///
    /// [`NamingError::CarrierUnplaced`] on a carrier that recovers no
    /// parameter for a point (a spline), where "off it" would be a
    /// guess.
    fn offset_as(
        &self,
        p: Point3<T>,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<Option<T>, NamingError> {
        let gap = |q: Point3<T>| {
            decide(read, Margin::of((p - q).norm()), bnd).map_err(NamingError::escalated)
        };
        let anchor = match self.period {
            Some(per) => {
                if gap(self.carrier.eval(self.t0))? == Sign::Zero {
                    return Ok(Some(T::zero()));
                }
                self.t0 + per * T::from_f64(0.5)
            }
            None => self.mid,
        };
        let u = self.place(p, anchor)?;
        if gap(self.carrier.eval(u))? != Sign::Zero {
            return Ok(None);
        }
        // `param_near` answers within half a period of its anchor, so
        // `u − t0` lies in `(0, period]`, and the reduction moves only
        // the start's own reading, which is decided above.
        Ok(Some(self.forward(u - self.t0)))
    }

    /// **Where `p` lies along the carrier**: its parameter within half
    /// a period of `anchor` ([`geom::Curve3::param_near`]), the one
    /// placement every reading along a curved edge takes.
    ///
    /// # Errors
    ///
    /// [`NamingError::CarrierUnplaced`] on a carrier that recovers no
    /// parameter for a point (a spline).
    fn place(&self, p: Point3<T>, anchor: T) -> Result<T, NamingError> {
        self.carrier
            .param_near(p, anchor)
            .ok_or(NamingError::CarrierUnplaced {
                edge: self.edge,
                carrier: self.carrier.kind(),
            })
    }

    /// `x` reduced into `[0, period)` on a periodic carrier, unchanged
    /// on another: a forward stretch along the carrier.
    fn forward(&self, x: T) -> T {
        match self.period {
            Some(per) => x - per * (x / per).floor(),
            None => x,
        }
    }

    /// **Where `arc` lies along the carrier**: the offsets of the end
    /// it starts at and of its other end, in the carrier's direction
    /// and the second past the first, and whether it starts at
    /// `arc.p1`. On a periodic carrier the arc runs from the end it
    /// starts at through its middle. `None` where the arc is off the
    /// carrier.
    fn span_as(
        &self,
        arc: &CarrierArc<T>,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<Option<(T, T, bool)>, NamingError> {
        let (Some(a0), Some(am), Some(a1)) = (
            self.offset_as(arc.p0, read, bnd)?,
            self.offset_as(arc.mid, read, bnd)?,
            self.offset_as(arc.p1, read, bnd)?,
        ) else {
            return Ok(None);
        };
        self.span_of([a0, am, a1], read, bnd).map(Some)
    }

    /// [`Track::span_as`] of an arc whose first end, middle and last end
    /// are at the offsets `at`.
    fn span_of(
        &self,
        [a0, am, a1]: [T; 3],
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<(T, T, bool), NamingError> {
        let Some(per) = self.period else {
            return Ok(match self.sign_as(a1 - a0, read, bnd)? {
                Sign::Negative => (a1, a0, true),
                _ => (a0, a1, false),
            });
        };
        let (d1, dm) = (self.forward(a1 - a0), self.forward(am - a0));
        // The middle is half the arc from either end, so this verdict
        // is never near its band.
        Ok(match self.sign_as(d1 - dm, read, bnd)? {
            Sign::Positive => (a0, a0 + d1, false),
            _ => (a1, a1 + per - d1, true),
        })
    }

    /// Whether `stretch` overlaps this edge over a length, both read as
    /// offsets along its carrier: how far off the carrier the stretch
    /// stands is not asked.
    pub(super) fn runs_beside_as(
        &self,
        stretch: &CarrierArc<T>,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<bool, NamingError> {
        // A closed edge or stretch is the whole carrier.
        if self.closed || stretch.closed {
            return Ok(true);
        }
        let anchor = match self.period {
            Some(per) => self.t0 + per * T::from_f64(0.5),
            None => self.mid,
        };
        let at = |p| Ok::<_, NamingError>(self.forward(self.place(p, anchor)? - self.t0));
        let (lo, hi, _) = self.span_of(
            [at(stretch.p0)?, at(stretch.mid)?, at(stretch.p1)?],
            read,
            bnd,
        )?;
        for (lo, hi) in self.each_turn((lo, hi)) {
            if self.sign_as(hi, read, bnd)? == Sign::Positive
                && self.sign_as(self.len - lo, read, bnd)? == Sign::Positive
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The stretch `(lo, hi)` of offsets, and on a periodic carrier that
    /// stretch a period back too, so one through the start reads whole in
    /// one of them.
    fn each_turn(&self, (lo, hi): (T, T)) -> Vec<(T, T)> {
        match self.period {
            None => vec![(lo, hi)],
            Some(per) => vec![(lo, hi), (lo - per, hi - per)],
        }
    }

    /// The stretches of offsets `arc` holds ([`Track::span_as`]): one on
    /// an open carrier; on a periodic one the arc and that arc a period
    /// back, so a stretch through the start reads whole on one side or
    /// the other. A closed arc on the carrier holds its whole period,
    /// whichever way it runs, so its way is not read: its two ends are one
    /// point, and over a box the turn between them is none or a whole one.
    /// `None` where the arc is off the carrier.
    fn stretches_as(
        &self,
        arc: &CarrierArc<T>,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<Option<Vec<(T, T)>>, NamingError> {
        if let Some(per) = self.period.filter(|_| arc.closed) {
            for p in [arc.p0, arc.mid, arc.p1] {
                if self.offset_as(p, read, bnd)?.is_none() {
                    return Ok(None);
                }
            }
            return Ok(Some(self.each_turn((T::zero(), per))));
        }
        let span = self.span_as(arc, read, bnd)?;
        Ok(span.map(|(lo, hi, _)| self.each_turn((lo, hi))))
    }

    /// Whether `p` lies on this edge: on its carrier at an offset within
    /// its span, the ends included. A closed edge holds every point of
    /// its carrier, and a point just short of a periodic edge's start
    /// reads a period on, at the start.
    fn holds_as(
        &self,
        p: Point3<T>,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<bool, NamingError> {
        let Some(u) = self.offset_as(p, read, bnd)? else {
            return Ok(false);
        };
        if self.closed {
            return Ok(true);
        }
        if let Some(per) = self.period
            && self.sign_as(per - u, read, bnd)? == Sign::Zero
        {
            return Ok(true);
        }
        Ok(self.sign_as(u, read, bnd)? != Sign::Negative
            && self.sign_as(self.len - u, read, bnd)? != Sign::Negative)
    }

    /// **How this edge lies along `candidates`** — [`Segment::cover_as`]
    /// over the carrier's parameter ([`walk_cover`]): the candidates on
    /// the carrier that overlap the edge over a length, those it lies
    /// within, and whether together they cover it end to end. A closed
    /// edge lies within a closed candidate only, and is covered over
    /// its whole period.
    pub(super) fn cover_as<K>(
        &self,
        candidates: impl IntoIterator<Item = (K, CarrierArc<T>)>,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<Cover<K>, NamingError> {
        let mut runs = Vec::new();
        for (k, arc) in candidates {
            let stretches = self.stretches_as(&arc, read, bnd)?.unwrap_or_default();
            runs.push((k, stretches, arc.closed || !self.closed));
        }
        walk_cover(runs, (T::zero(), self.len), |p, q| {
            Ok(self.sign_as(p - q, read, bnd)? == Sign::Positive)
        })
    }
}

/// **An edge's line for the flush readings**: its [`Segment`] where it
/// is straight ([`is_straight`]), its [`Track`] along its certified
/// carrier where it is curved, and [`EdgeCarrier::Unread`] where that
/// carrier places no point.
pub(super) enum EdgeCarrier<T: Decide> {
    Straight(Segment<T>),
    Curved(Track<T>),
    /// A curved edge whose carrier recovers no parameter for a point
    /// (a spline: [`geom::Curve3::param_near`] answers `None`), so no
    /// reading along it can say whether a point lies on it. It is a
    /// line of its own and runs with nothing, and a union's joined edge
    /// on it covers nothing (`emit_union::Flush::edge_cover`): the
    /// readings refuse nothing they would not refuse on a straight
    /// edge, at the cost of not counting such edges flush
    /// (`work/splice/a-unions-flush-reading-cannot-follow-a-nurbs-carrier.md`).
    Unread,
}

impl<T: Decide> EdgeCarrier<T> {
    /// Edge `e` of `body`, from its `he_plus` start to its end.
    pub(super) fn of_edge(body: &Body<T>, e: EdgeKey) -> Result<Self, NamingError> {
        if is_straight(body, e) {
            return Ok(EdgeCarrier::Straight(Segment::of_edge(body, e)));
        }
        if !places_points(certified_curve(body, e).carrier()) {
            return Ok(EdgeCarrier::Unread);
        }
        Ok(EdgeCarrier::Curved(Track::of_edge(body, e)?))
    }

    /// Whether `other` lies on this edge's line, and if so whether the
    /// two run the same way along it: [`Segment::runs_with_as`] for two
    /// straight edges, [`Track::runs_with_as`] for two curved ones. A
    /// straight edge lies on no curved one's carrier, nor a curved one
    /// on a straight one's line, and an [`EdgeCarrier::Unread`] edge
    /// lies on no other's line, nor another on its.
    pub(super) fn runs_with_as(
        &self,
        other: &Self,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<Option<bool>, NamingError> {
        match (self, other) {
            (EdgeCarrier::Straight(a), EdgeCarrier::Straight(b)) => a.runs_with_as(b, read, bnd),
            (EdgeCarrier::Curved(a), EdgeCarrier::Curved(b)) => a.runs_with_as(b, read, bnd),
            (EdgeCarrier::Unread, _) | (_, EdgeCarrier::Unread) => Ok(None),
            (EdgeCarrier::Straight(_), EdgeCarrier::Curved(_))
            | (EdgeCarrier::Curved(_), EdgeCarrier::Straight(_)) => Ok(None),
        }
    }
}

/// Whether `carrier` recovers a parameter for a point
/// ([`geom::Curve3::param_near`]): every kind but a spline.
fn places_points<T: Decide>(carrier: &geom::Curve3<T>) -> bool {
    let origin = Point3::new(T::zero(), T::zero(), T::zero());
    carrier.param_near(origin, T::zero()).is_some()
}

/// Edge `e`'s certified curve in `body` ([`Body::edge`]).
///
/// # Panics
///
/// Where `e` is stale or a null edge: every caller reads an edge it
/// holds live, off `body` or a table total over it, and tier 2 refuses
/// a null edge at rest (`topo::validate`'s `ScaffoldAtRest`).
#[track_caller]
fn certified_curve<T: Decide>(body: &Body<T>, e: EdgeKey) -> &geom_brep::EdgeCurve<T> {
    let Some(edge) = body.edge(e) else {
        unreachable!("edge {e:?} is stale: its caller holds it live in a body at rest")
    };
    let Some(curve) = edge.certified() else {
        unreachable!(
            "edge {e:?} is null scaffolding: its caller holds it in a body at rest, where tier 2 \
             refuses a null edge"
        )
    };
    curve
}

impl<T: Decide> Track<T> {
    /// Whether edge `other` lies on this edge's carrier, and if so
    /// whether the two run the same way along it, read off `other`'s
    /// points a quarter, half and three quarters of the way along it:
    /// it lies on the carrier when all three do ([`Track::offset_as`]),
    /// and runs this edge's way when, going forward along the carrier
    /// from the first, the second comes before the third. The two
    /// stretches compared differ by a quarter of `other`'s length in
    /// metres. Certification refuses an edge whose span is under the
    /// escalate band (`geom_brep::IntervalSpan::Forward`), so that quarter is at
    /// least a quarter of the escalate band, K/4 zero bands: for an edge
    /// under four escalate bands long the verdict may escalate, and at an
    /// ambiguity factor K ≤ 4, which a run may set
    /// ([`geom_core::tolerance::K_FLOOR`]), it may decide zero.
    ///
    /// # Errors
    ///
    /// As [`Track::offset_as`]; [`NamingError::Escalated`] where the band
    /// cannot decide the two stretches; [`NamingError::WayInZeroBand`]
    /// where it decides them equal.
    pub(super) fn runs_with_as(
        &self,
        other: &Self,
        read: NameRead,
        bnd: geom_core::Band,
    ) -> Result<Option<bool>, NamingError> {
        if self.carrier.kind() != other.carrier.kind() {
            return Ok(None);
        }
        let mut at = Vec::with_capacity(3);
        for f in [T::from_f64(0.25), T::from_f64(0.5), T::from_f64(0.75)] {
            let t = other.t0 + other.len * f;
            match self.offset_as(other.carrier.eval(t), read, bnd)? {
                Some(o) => at.push(o),
                None => return Ok(None),
            }
        }
        let ahead = self.forward(at[2] - at[0]) - self.forward(at[1] - at[0]);
        match self.sign_as(ahead, read, bnd)? {
            Sign::Positive => Ok(Some(true)),
            Sign::Negative => Ok(Some(false)),
            Sign::Zero => Err(NamingError::WayInZeroBand {
                edge: other.edge,
                shape: WayShape::Carrier,
            }),
        }
    }
}

/// Whether result edge `chord` lies on operand edge `rim` of
/// `op_body`: both of its ends on the rim's closed [`Segment`], through
/// [`NameRead::ChordOnRim`].
fn chord_on_rim<T: Decide>(
    body: &Body<T>,
    chord: EdgeKey,
    op_body: &Body<T>,
    rim: EdgeKey,
    bnd: geom_core::Band,
) -> Result<bool, NamingError> {
    let seg = Segment::of_edge(op_body, rim);
    let (c0, c1) = edge_ends(body, chord);
    for v in [c0, c1] {
        if seg.place_as(vertex_point(body, v), NameRead::ChordOnRim, bnd)? == OnSegment::Off {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether result edge `chord` lies within operand edge `rim` of
/// `op_body`, read along their common carrier: a straight chord within
/// a straight rim when both its ends lie on the rim's segment
/// ([`chord_on_rim`]); a curved one within a curved rim when it lies
/// within the rim along the chord's carrier ([`Track::cover_as`]), the
/// reading a pair boolean's joined edge takes on a curved carrier
/// (`names/README.md`, "Flush edges"). A straight chord lies within no
/// curved rim, nor a curved chord within a straight one.
pub(super) fn chord_within<T: Decide>(
    body: &Body<T>,
    chord: EdgeKey,
    op_body: &Body<T>,
    rim: EdgeKey,
    bnd: geom_core::Band,
) -> Result<bool, NamingError> {
    match (is_straight(body, chord), is_straight(op_body, rim)) {
        (true, true) => chord_on_rim(body, chord, op_body, rim, bnd),
        (false, false) => Ok(!Track::of_edge(body, chord)?
            .cover_as(
                [(rim, carrier_arc(op_body, rim))],
                NameRead::ChordOnRim,
                bnd,
            )?
            .within
            .is_empty()),
        _ => Ok(false),
    }
}

/// One operand's reading of a chord between two merged faces: the
/// operand, and the faces of it each merged face holds.
type MergedSides<'o, 'a, T> = (
    topo::Operand,
    &'o OperandCtx<'a, T>,
    &'o [FaceKey],
    &'o [FaceKey],
);

/// **The rim a chord between two merged faces lies within**, read
/// against every rim of each operand between a face one merged face
/// holds and a face the other does ([`rim_among`]), for `sides`: each
/// operand with the faces of it the two hold. One rim holding it is the
/// answer; `None` where none does. Neither depends on the order of the
/// faces or of their keys.
///
/// # Errors
///
/// As [`rim_among`] refuses, and a pair whose reading escalated where
/// no rim holds the chord, that pair's escalation.
///
/// # Panics
///
/// Where a rim of each operand holds the chord, a kernel bug.
fn merged_chord_rim<T: Decide>(
    body: &Body<T>,
    chord: EdgeKey,
    sides: [MergedSides<'_, '_, T>; 2],
    tool_edges: &ToolEdges<'_, T>,
    bnd: geom_core::Band,
) -> Result<Option<(topo::Operand, EdgeKey)>, NamingError> {
    let mut held = Vec::new();
    let mut escalated = None;
    for (side, op, c0, c1) in sides {
        let pairs: Vec<(FaceKey, FaceKey)> = c0
            .iter()
            .flat_map(|&f0| c1.iter().map(move |&f1| (f0, f1)))
            .collect();
        if pairs.is_empty() {
            continue;
        }
        let kept = (side == topo::Operand::B).then_some(tool_edges);
        match rim_among(body, chord, op, &pairs, kept, bnd)? {
            RimPick::Holds(rim) => held.push((side, rim)),
            RimPick::Several(err) => return Err(err),
            RimPick::Escalated(err) => {
                escalated.get_or_insert(err);
            }
            // Each merged face holds faces of both operands, so the chord
            // may lie within neither's rims: it may cross between the
            // parents. A side whose pairs it lies off, or whose pairs
            // share no one rim, says only that it is not that side's rim.
            RimPick::Off | RimPick::NoRim(_) => {}
        }
    }
    match (held.as_slice(), escalated) {
        ([one], _) => Ok(Some(*one)),
        ([], Some(err)) => Err(err),
        ([], None) => Ok(None),
        _ => unreachable!(
            "chord {chord:?} between two merged faces lies within a rim of each operand \
             ({held:?}): two operand edges flush along one line are carried as a piece of one \
             of them, and an edge the join made over them is named by `joined_cover` before \
             any chord is read, so no zip-listed or derived chord lies along both"
        ),
    }
}

/// What a chord between faces of one operand is ([`one_operand_chord`]).
enum OneOperand {
    /// A piece of that operand's rim.
    Rim(EdgeKey),
    /// The seam of the two faces' parents.
    Seam,
}

/// **What a chord between faces of one operand reads as**, from its
/// [`RimPick`] over the pairs it may lie between, `shared` the operand face
/// on both sides of it if one is, `untold` whether it lies along an edge of a
/// cut's fused tool that nothing tells of the tool ([`Lies::Untold`]).
///
/// - One rim holding it is a piece of that rim; an escalation refuses.
/// - **Between DISTINCT faces and along no edge that they share, it is their
///   seam** ([`OneOperand::Seam`]), whatever the operation. A union's other
///   operand filled the gap between the two and was consumed. A cut's tool, or
///   its material, holds two edges along one line and no edge of both, and
///   the walls left on either side of the line meet there. Two rims that both
///   hold the chord are two such edges, between faces that merged ones hold,
///   and neither is chosen: it is the seam of the merged faces.
/// - One `untold` refuses there ([`SeamSidesShape::FusedToolEdge`]), whether
///   or not the faces share an edge elsewhere.
/// - Pieces of one face (`shared`) lying off its rims are pieces the
///   output stage's merge left apart (a group it skipped,
///   `topo`'s `finish_output`), which a correct result holds and no rule
///   names: [`NamingError::ChordOffRim`].
///
/// A rim's reading is certified against the operand's edge: the chord lies on
/// its carrier and between its ends. **No check here catches a chord that a
/// faulty body holds off its rim along that rim's line**: it reads as a seam.
///
/// # Errors
///
/// The pick's own refusal, an escalation, [`NamingError::ChordOffRim`], or
/// [`NamingError::UnsupportedSeamSides`].
fn one_operand_chord<T: Decide>(
    pick: RimPick,
    chord: EdgeKey,
    op: &OperandCtx<'_, T>,
    shared: Option<FaceKey>,
    untold: bool,
) -> Result<OneOperand, NamingError> {
    match (pick, shared) {
        (RimPick::Holds(rim), _) => Ok(OneOperand::Rim(rim)),
        (RimPick::Escalated(err), _) => Err(err),
        (RimPick::Off | RimPick::NoRim(_) | RimPick::Several(_), None) => {
            if untold {
                Err(NamingError::UnsupportedSeamSides {
                    edge: chord,
                    shape: SeamSidesShape::FusedToolEdge,
                })
            } else {
                Ok(OneOperand::Seam)
            }
        }
        (RimPick::Off, Some(face)) => Err(NamingError::ChordOffRim {
            edge: chord,
            node: op.node,
            face,
        }),
        (RimPick::NoRim(err) | RimPick::Several(err), Some(_)) => Err(err),
    }
}

/// What a chord reads as against the pairs of one operand's faces it
/// may lie between ([`rim_among`]).
#[derive(Debug)]
enum RimPick {
    /// The one rim the chord lies within.
    Holds(EdgeKey),
    /// A pair's one rim, which the chord lies off; no pair holds it.
    Off,
    /// No rim holds the chord and no pair offers one rim to lie off:
    /// [`NamingError::SharedRim`].
    NoRim(NamingError),
    /// Two distinct rims hold the chord: [`NamingError::SharedRim`]
    /// with `found: Several`.
    Several(NamingError),
    /// No rim holds the chord, and a pair's reading escalated, so it
    /// may hold it there: that pair's [`NamingError::Escalated`].
    Escalated(NamingError),
}

/// **Where chord `chord` of `body` lies among the rims of `op`'s body
/// between the faces of each of `pairs`**, decided after every pair is
/// read and by names, never by the order of the pairs or of their keys.
///
/// One shared edge is a pair's rim when the chord lies within it along
/// their carrier ([`chord_within`]); of several shared edges, the chord
/// picks the one it lies within ([`rim_holding`]). A pair with no rim,
/// or shared edges the chord picks none of, refutes the pairing, not
/// the body. A pair's rims are disjoint but for their ends, and so are
/// the rims of one body, so a chord lies within one rim at most:
///
/// 1. One rim holding it is the answer, whatever any other pair read,
///    an escalated one included: had that pair held it too, the body
///    would hold two rims overlapping along the chord. Two distinct
///    rims holding it are [`RimPick::Several`]: as [`rim_holding`]'s
///    several do, [`NamingError::SharedRim`] with `found: Several`, at
///    the least pair by name.
/// 2. Else a pair whose reading escalated may hold it: the least such
///    pair by name refuses with its escalation.
/// 3. Else, where a pair's one rim lies off the chord, [`RimPick::Off`].
/// 4. Else [`RimPick::NoRim`]: `SharedRim` at the least pair by what it
///    found (`Several` before `NotAdjacent`), then by name.
///
/// `tool_edges` are given where `op` is the tool of a cut, which may have
/// fused its solids: the chord then lies within a rim only where the
/// material still has it ([`ToolEdges::keeps`]), and off it elsewhere.
///
/// A pair's name is its two faces' names in `op`'s table, in name
/// order. Tied names compare equal, and the least
/// of equals is any of them: they spell one refusal.
///
/// # Errors
///
/// A pair's rim reading's refusal, other than
/// [`NamingError::Escalated`], which ranks among the picks.
///
/// # Panics
///
/// Where `pairs` is empty, which no caller passes.
fn rim_among<T: Decide>(
    body: &Body<T>,
    chord: EdgeKey,
    op: &OperandCtx<'_, T>,
    pairs: &[(FaceKey, FaceKey)],
    tool_edges: Option<&ToolEdges<'_, T>>,
    bnd: geom_core::Band,
) -> Result<RimPick, NamingError> {
    let name = |k: EntityKey| -> Option<NameRef> {
        upstream_name(op.table, op.node, ent(0, k))
            .ok()
            .map(|u| u.name)
    };
    let pair_name = |f0: FaceKey, f1: FaceKey| {
        let (n0, n1) = (name(EntityKey::Face(f0)), name(EntityKey::Face(f1)));
        if n1 < n0 { (n1, n0) } else { (n0, n1) }
    };
    let shared = |f0: FaceKey, f1: FaceKey, found: RimShare| NamingError::SharedRim {
        node: op.node,
        face: f0,
        other: f1,
        found,
    };
    let mut holds: BTreeMap<EdgeKey, (FaceKey, FaceKey)> = BTreeMap::new();
    let mut escalated = Vec::new();
    let mut off = false;
    let mut none = Vec::new();
    for &(f0, f1) in pairs {
        let read = match rim_between(op.body, f0, f1) {
            Rim::One(rim) => chord_within(body, chord, op.body, rim, bnd)
                .map(|within| if within { Ok(rim) } else { Err(Some(rim)) }),
            Rim::NotOne(RimShare::Several) => {
                rim_holding(body, chord, op.body, f0, f1, bnd).map(|held| held.ok_or(None))
            }
            Rim::NotOne(found) => {
                none.push((found != RimShare::Several, pair_name(f0, f1), f0, f1, found));
                continue;
            }
        };
        // A rim that fusing the operand's solids took is no rim to lie on.
        let read = read.and_then(|held| match (held, tool_edges) {
            (Ok(rim), Some(tool)) if !tool.keeps(body, chord, rim)? => Ok(Err(Some(rim))),
            (held, _) => Ok(held),
        });
        match read {
            Ok(Ok(rim)) => {
                holds.entry(rim).or_insert((f0, f1));
            }
            Ok(Err(Some(_))) => off = true,
            Ok(Err(None)) => none.push((false, pair_name(f0, f1), f0, f1, RimShare::Several)),
            Err(err @ NamingError::Escalated { .. }) => {
                escalated.push((pair_name(f0, f1), err));
            }
            Err(err) => return Err(err),
        }
    }
    if let [(rim, _)] = holds.iter().collect::<Vec<_>>()[..] {
        return Ok(RimPick::Holds(*rim));
    }
    if let Some(&(f0, f1)) = holds.values().min_by_key(|&&(f0, f1)| pair_name(f0, f1)) {
        return Ok(RimPick::Several(shared(f0, f1, RimShare::Several)));
    }
    if let Some((_, err)) = escalated.into_iter().min_by(|x, y| x.0.cmp(&y.0)) {
        return Ok(RimPick::Escalated(err));
    }
    if off {
        return Ok(RimPick::Off);
    }
    let Some((_, _, f0, f1, found)) = none
        .into_iter()
        .min_by(|x, y| (x.0, &x.1).cmp(&(y.0, &y.1)))
    else {
        unreachable!(
            "chord {chord:?}'s rim was sought among no pair of faces: each caller pairs the \
             faces of the operand on one side of it with those on the other, and each side holds \
             one or more"
        )
    };
    Ok(RimPick::NoRim(shared(f0, f1, found)))
}

/// Of the SEVERAL edges operand faces `f0` and `f1` share in
/// `op_body`, the one result edge `chord` lies within
/// ([`chord_within`]) — `None` unless exactly one does.
///
/// Two faces of one operand share several edges where what they meet
/// along is cut into pieces — a union step before this one met the
/// pair along one rim and left it in pieces, or a cut through the rim
/// did — or where they meet along several curves at all, as a
/// half-cylinder's flat and curved faces meet along two parallel
/// lines. "The rim they share" is then not one edge, and adjacency
/// cannot say which one a chord derived on them belongs to; its
/// geometry can. The shared edges are disjoint but for their shared
/// ends, so a chord strictly inside one lies within no other, and the
/// answer is one edge or none. None, or more than one, and the chord picks
/// no edge of the pair's; what it is then is [`one_operand_chord`]'s to say.
fn rim_holding<T: Decide>(
    body: &Body<T>,
    chord: EdgeKey,
    op_body: &Body<T>,
    f0: FaceKey,
    f1: FaceKey,
    bnd: geom_core::Band,
) -> Result<Option<EdgeKey>, NamingError> {
    let mut within = Vec::new();
    for rim in rims_between(op_body, f0, f1) {
        if chord_within(body, chord, op_body, rim, bnd)? {
            within.push(rim);
        }
    }
    Ok(match within.as_slice() {
        [one] => Some(*one),
        _ => None,
    })
}

/// Whether edge `e` of `body` is carried by a line
/// ([`geom::Curve3::is_curved`]), the one straightness test the flush
/// readings share. The flush tests are straight-segment tests, and a curved
/// edge's chord is not its locus (the two meridians between a sphere's
/// lunes share both ends and both faces).
pub(super) fn is_straight<T: Decide>(body: &Body<T>, e: EdgeKey) -> bool {
    body.edge(e)
        .and_then(topo::EdgeView::certified)
        .is_some_and(|c| !c.carrier().is_curved())
}

/// Whether edge `e` of `body` holds point `p`, its ends included,
/// as `read`: on its closed [`Segment`] where it is straight,
/// and within its span along its certified carrier where it is curved
/// ([`Track`]), never by a curved edge's chord.
pub(super) fn edge_holds_as<T: Decide>(
    body: &Body<T>,
    e: EdgeKey,
    p: Point3<T>,
    read: NameRead,
    bnd: geom_core::Band,
) -> Result<bool, NamingError> {
    if is_straight(body, e) {
        Ok(Segment::of_edge(body, e).place_as(p, read, bnd)? != OnSegment::Off)
    } else {
        Track::of_edge(body, e)?.holds_as(p, read, bnd)
    }
}

/// **The edges a joined edge may lie along** (`names/README.md`,
/// "Flush edges"), for a pair boolean's operands and a union's members
/// alike, each a source `S` with its own body (`body_of`): the edges
/// between two faces of one source that the joined edge's two faces
/// descend from (`d0` and `d1`, a merged face listing each of its
/// constituents), straight where `line` is and curved where it is not,
/// each with its [`CarrierArc`]. Where both faces descend from one, its
/// wrap edges are such edges: a cut that opens a closed face leaves the
/// wrap edge between two pieces of it.
pub(super) fn joined_candidates<'b, T: Decide + 'b, S: Copy + Ord>(
    d0: &[(S, FaceKey)],
    d1: &[(S, FaceKey)],
    body_of: impl Fn(S) -> Result<&'b Body<T>, NamingError>,
    line: bool,
) -> Result<BTreeMap<(S, EdgeKey), CarrierArc<T>>, NamingError> {
    let mut out = BTreeMap::new();
    for &(s, g0) in d0 {
        let body = body_of(s)?;
        for &(_, g1) in d1.iter().filter(|(s1, _)| *s1 == s) {
            for r in rims_between(body, g0, g1) {
                if is_straight(body, r) == line
                    && let std::collections::btree_map::Entry::Vacant(slot) = out.entry((s, r))
                {
                    slot.insert(carrier_arc(body, r));
                }
            }
        }
    }
    Ok(out)
}

/// **How joined edge `e` lies along `candidates`**: along its line
/// ([`Segment::cover_as`]) where it is straight, along its certified
/// carrier ([`Track::cover_as`]) where it is curved, through
/// [`NameRead::OnMemberEdge`].
pub(super) fn joined_along<T: Decide, K>(
    body: &Body<T>,
    e: EdgeKey,
    candidates: impl IntoIterator<Item = (K, CarrierArc<T>)>,
    bnd: geom_core::Band,
) -> Result<Cover<K>, NamingError> {
    if is_straight(body, e) {
        Segment::of_edge(body, e).cover_as(
            candidates.into_iter().map(|(k, arc)| (k, arc.p0, arc.p1)),
            NameRead::OnMemberEdge,
            bnd,
        )
    } else {
        Track::of_edge(body, e)?.cover_as(candidates, NameRead::OnMemberEdge, bnd)
    }
}

/// **Which of `set`, the operand edges a joined spline edge `e` lies
/// along, holds its end `v`**: the one that ends there, else the one `e`
/// ends inside, which is the one whose own ends are neither an end of `e`
/// nor both joints with others of the set.
///
/// # Errors
///
/// [`NamingError::CarrierUnplaced`] where `e` ends inside two of them: a
/// spline places no point, so which end is in which is not read.
fn end_holder<'b, T: Decide + 'b, K: Copy>(
    body: &Body<T>,
    (v, e): (VertexKey, EdgeKey),
    set: impl IntoIterator<Item = (K, &'b Body<T>, EdgeKey)>,
    bnd: geom_core::Band,
) -> Result<K, NamingError> {
    let one = |p: Point3<T>, q: Point3<T>| {
        decide(NameRead::OnMemberEdge, Margin::of((p - q).norm()), bnd)
            .map(|s| s == Sign::Zero)
            .map_err(NamingError::escalated)
    };
    let (e0, e1) = edge_ends(body, e);
    let ends = [vertex_point(body, e0), vertex_point(body, e1)];
    let at = vertex_point(body, v);
    let set: Vec<(K, [Point3<T>; 2])> = set
        .into_iter()
        .map(|(k, source, r)| {
            let (r0, r1) = edge_ends(source, r);
            (k, [vertex_point(source, r0), vertex_point(source, r1)])
        })
        .collect();
    let mut inside = Vec::new();
    for (i, (k, [p0, p1])) in set.iter().enumerate() {
        if one(*p0, at)? || one(*p1, at)? {
            return Ok(*k);
        }
        let mut free = 2;
        for p in [p0, p1] {
            let mut met = one(*p, ends[0])? || one(*p, ends[1])?;
            for (j, (_, qs)) in set.iter().enumerate() {
                met |= i != j && (one(*p, qs[0])? || one(*p, qs[1])?);
            }
            free -= usize::from(met);
        }
        if free > 0 {
            inside.push(*k);
        }
    }
    match inside[..] {
        [k] => Ok(k),
        _ => Err(NamingError::CarrierUnplaced {
            edge: e,
            carrier: certified_curve(body, e).carrier().kind(),
        }),
    }
}

/// The edges of `set`, each with its source's body, that hold point
/// `p` ([`edge_holds_as`] through [`NameRead::OnMemberEdge`]), in `set`'s order: a
/// vertex of a joined edge cites the edges of its set it lies on, never
/// the whole set (N2).
pub(super) fn edges_holding<'b, T: Decide + 'b, K>(
    p: Point3<T>,
    set: impl IntoIterator<Item = (K, &'b Body<T>, EdgeKey)>,
    bnd: geom_core::Band,
) -> Result<Vec<K>, NamingError> {
    let mut held = Vec::new();
    for (k, body, e) in set {
        if edge_holds_as(body, e, p, NameRead::OnMemberEdge, bnd)? {
            held.push(k);
        }
    }
    Ok(held)
}

/// Edge `e` of `body` as a cover candidate: its ends and, on a curved
/// edge, the point halfway along its certified carrier. A segment is
/// read by its ends alone, so its middle is its start.
#[track_caller]
pub(super) fn carrier_arc<T: Decide>(body: &Body<T>, e: EdgeKey) -> CarrierArc<T> {
    let (v0, v1) = edge_ends(body, e);
    let mid = if is_straight(body, e) {
        vertex_point(body, v0)
    } else {
        let c = certified_curve(body, e);
        let (r0, r1) = c.params();
        c.carrier().mid_point(r0, r1)
    };
    CarrierArc {
        p0: vertex_point(body, v0),
        mid,
        p1: vertex_point(body, v1),
        closed: v0 == v1,
    }
}

/// **Names the pieces of one parent edge** (N2) into `out`: a lone
/// piece is `base` when it is the whole parent ([`Lone::Whole`]), and
/// otherwise, as each of several is, the parent's line
/// ([`edge_line`]) + `Fragment(Ends)`, the sorted pair of its two end
/// vertices' names as `t` publishes them, read off body `ix`: a lone
/// piece of a divided edge is named by its ends, so no piece's name
/// says how many siblings it has, and a piece of an earlier piece is a
/// piece of its line. Every end vertex is named before this runs, so
/// `t` holds its name.
///
/// # Panics
///
/// Where a piece ends at a vertex `t` does not name. Every caller names
/// its body's vertices first: the split and boolean emitters run their
/// vertex passes before their edge pieces; `emit_shell` writes a row for
/// every vertex of its body (each minted, or carried `From` its input's
/// name, or the emission refuses) and flushes them before naming pieces;
/// and `emit_union` names pieces off the table `cite_member_edges`
/// returns, which writes back every vertex row of the collapsed fold
/// table, itself total over the body, as each fold step's boolean table
/// is (`check_total`).
#[track_caller]
pub(super) fn name_edge_pieces<T: geom_core::Real>(
    out: &mut EdgePieces,
    t: &NameTable,
    lineage: impl Into<Lineage>,
    base: &NameRef,
    (body, ix): (&Body<T>, u32),
    edges: &[EdgeKey],
    lone: Lone,
) {
    let lineage = lineage.into();
    if let ([one], Lone::Whole) = (edges, lone) {
        out.push(base.clone(), lineage, ent(ix, EntityKey::Edge(*one)));
        return;
    }
    let lineage = Lineage::minted(lineage.tied());
    let line = edge_line(base);
    for &e in edges {
        let (v0, v1) = edge_ends(body, e);
        let mut ends = Vec::with_capacity(2);
        for v in [v0, v1] {
            let end = t.name_of(&ent(ix, EntityKey::Vertex(v)));
            // A closed edge's conventional vertex is named for the edge,
            // so the edge's name cites none of it.
            if super::emit::conventional_edge(body, v, end).is_some() {
                continue;
            }
            let Some(end) = end else {
                unreachable!(
                    "edge piece {e:?} under {base:?} ends at vertex {v:?}, which the table does \
                     not name: every caller (split, boolean, shell, union) names each vertex of \
                     its body before its edge pieces"
                )
            };
            ends.push(end.clone());
        }
        ends.sort();
        let mut name = (*line).clone();
        name.path.push(RoleSeg::Fragment(Qualifier::Ends(ends)));
        out.push(NameRef::new(name), lineage, ent(ix, EntityKey::Edge(e)));
    }
}

/// **The edge pieces of one emission**, gathered over every parent edge
/// ([`name_edge_pieces`]) and minted together: two parents on one line
/// whose pieces have one pair of ends are N4's tie, as two pieces of
/// one parent are.
#[derive(Default)]
pub(super) struct EdgePieces(BTreeMap<NameRef, Vec<(Lineage, EntityRef)>>);

impl EdgePieces {
    fn push(&mut self, name: NameRef, lineage: Lineage, e: EntityRef) {
        self.0.entry(name).or_default().push((lineage, e));
    }

    /// Mints every gathered name: strict for one piece, tied for
    /// several.
    ///
    /// # Errors
    ///
    /// The insert doors' own refusals.
    pub(super) fn mint(self, t: &mut NameTable, tie: &mut TieRows) -> Result<(), NamingError> {
        for (name, rows) in self.0 {
            mint_rows(t, tie, name, rows)?;
        }
        Ok(())
    }
}

/// What a lone piece of a parent edge is named for: the parent whole,
/// or, where another edge lies along part of it ([`super::shared_lines`])
/// or some of it is gone, a piece of it by its ends (N2, N3).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Lone {
    Whole,
    Piece,
}

impl Lone {
    /// A piece where `parted`, and else the parent whole.
    pub(super) fn unless(parted: bool) -> Self {
        if parted { Self::Piece } else { Self::Whole }
    }
}

/// Mints each piece as `base` + `Fragment(q)` over its qualifier, the
/// pieces that share one qualifier as N4's tie.
fn mint_qualified(
    t: &mut NameTable,
    tie: &mut TieRows,
    from_tie: bool,
    base: &StableName,
    pieces: impl IntoIterator<Item = (Qualifier, super::table::EntityRef)>,
) -> Result<(), NamingError> {
    let mut by_qualifier: BTreeMap<Qualifier, Vec<super::table::EntityRef>> = BTreeMap::new();
    for (q, e) in pieces {
        by_qualifier.entry(q).or_default().push(e);
    }
    for (q, ents) in by_qualifier {
        let mut name = base.clone();
        name.path.push(RoleSeg::Fragment(q));
        mint_candidates(t, tie, from_tie, name, ents)?;
    }
    Ok(())
}

/// **How a crossing of edge `e` of `body`, named `name` in its own
/// table `table`, reads its sense** (N2): an orientation is read, never
/// chosen.
///
/// An edge on a seam line is a line of two things, the seam's sides,
/// whose loops run along it opposite ways; each side is found by name
/// among the edge's two faces (`seam_pair::a_side_is_first`), and the
/// one whose loop runs the edge as stored is `with`. A pair whose two
/// sides carry one name is read alike either way. Any other edge is
/// read as stored.
///
/// # Errors
///
/// None; a seam edge whose faces the names do not match to its sides
/// one way reads [`EdgeReading::Unsided`], which refuses a crossing
/// ([`EdgeReading::read`]).
///
/// # Panics
///
/// Where `e` is not live in `body`, or a face beside it is one `table`
/// does not name: every caller reads `e` live, and `table` is total over
/// `body`.
#[track_caller]
pub(super) fn edge_reading<T: geom_core::Real>(
    body: &Body<T>,
    table: &NameTable,
    e: EdgeKey,
    name: &StableName,
) -> EdgeReading {
    let (Some((a, b)), Some((carried_a, carried_b))) = (
        seam_pair::seam_edge_sides(name),
        seam_pair::seam_edge_sides_carried(name),
    ) else {
        return EdgeReading::Stored;
    };
    let sided = |with: &StableName, against: &StableName| EdgeReading::Sides {
        with: with.clone(),
        against: against.clone(),
    };
    if a == b {
        return sided(&carried_a, &carried_b);
    }
    let (plus, minus) = live_edge_sides(body, e, "its caller read it off `table`, which names it");
    let mut names = Vec::with_capacity(2);
    for face in [plus, minus] {
        let Some(n) = table.name_of(&ent(0, EntityKey::Face(face))) else {
            unreachable!(
                "face {face:?} beside crossed seam edge {e:?} is unnamed: `table` is total over \
                 the body it names"
            )
        };
        names.push(n);
    }
    match seam_pair::a_side_is_first(names[0], names[1], a, b) {
        Some(true) => sided(&carried_a, &carried_b),
        Some(false) => sided(&carried_b, &carried_a),
        None => EdgeReading::Unsided,
    }
}

/// How a crossing of one edge reads its sense ([`edge_reading`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum EdgeReading {
    /// As the body stores the edge.
    Stored,
    /// By a seam's sides: `with`'s loop runs the edge as stored, and
    /// `against`'s the other way. Each is the side's name in the edge
    /// name's own space (`seam_pair::seam_edge_sides_carried`).
    Sides {
        with: StableName,
        against: StableName,
    },
    /// A seam edge whose two faces the names match to neither, or to
    /// both, assignments of its sides.
    Unsided,
}

impl EdgeReading {
    /// The sense of a crossing whose sense along the edge as stored is
    /// `stored`: `stored` itself on an edge read as stored, and on a
    /// seam's a touch as it is and a transversal crossing as the side
    /// whose direction runs in, cited through `cite` in the vertex's
    /// own space.
    ///
    /// # Errors
    ///
    /// [`NamingError::Emission`] for a transversal crossing of an
    /// [`EdgeReading::Unsided`] seam edge: which side it enters along is
    /// no fact of the names.
    pub(super) fn read(
        &self,
        stored: Sense,
        cite: impl Fn(&StableName) -> NameRef,
    ) -> Result<Sense, NamingError> {
        Ok(match (self, stored) {
            (Self::Stored, stored) => stored,
            (_, touch @ (Sense::Outside | Sense::Inside)) => touch,
            (Self::Sides { with, .. }, Sense::Enters) => Sense::Through {
                entering: vec![cite(with)],
            },
            (Self::Sides { against, .. }, Sense::Leaves) => Sense::Through {
                entering: vec![cite(against)],
            },
            (Self::Sides { .. }, through @ Sense::Through { .. }) => through,
            (Self::Unsided, _) => return Err(NamingError::Emission { what: UNSIDED }),
        })
    }
}

/// A transversal crossing of a seam edge whose two faces the names do
/// not match to its sides one way: which side it enters along is no
/// fact of the names, so neither is its sense.
pub(super) const UNSIDED: &str = "a crossed seam edge's two faces match its sides neither way, or \
                                  both ways, so no side is the one the crossing enters along";

/// The edges at vertex `v` of `body` ([`Body::edges_of_vertex`]).
///
/// # Panics
///
/// Where `v` does not read (that door refuses only a stale key or a
/// broken orbit): `held` says why the caller holds it live, in a body
/// every door keeps tier-1-valid.
#[track_caller]
pub(super) fn live_vertex_edges<T: geom_core::Real>(
    body: &Body<T>,
    v: VertexKey,
    held: &'static str,
) -> Vec<EdgeKey> {
    match body.edges_of_vertex(v) {
        Some(edges) => edges,
        None => unreachable!("vertex {v:?}'s edges do not read, yet {held}"),
    }
}

/// The faces at vertex `v` of `body` ([`Body::faces_of_vertex`]).
///
/// # Panics
///
/// Where `v` does not read (that door refuses only a stale key or a
/// broken orbit): `held` says why the caller holds it live, in a body
/// every door keeps tier-1-valid.
#[track_caller]
pub(super) fn live_vertex_faces<T: geom_core::Real>(
    body: &Body<T>,
    v: VertexKey,
    held: &'static str,
) -> Vec<FaceKey> {
    match body.faces_of_vertex(v) {
        Some(faces) => faces,
        None => unreachable!("vertex {v:?}'s faces do not read, yet {held}"),
    }
}

/// The two faces edge `e` of `body` bounds, its `he_plus` side first.
///
/// # Panics
///
/// Where `e` is not live in `body` (`topo::readback::edge_sides`
/// refuses only a stale key): `held` says why the caller holds it live.
#[track_caller]
pub(super) fn live_edge_sides<T: geom_core::Real>(
    body: &Body<T>,
    e: EdgeKey,
    held: &'static str,
) -> (FaceKey, FaceKey) {
    match topo::readback::edge_sides(body, e) {
        Ok(sides) => sides.faces(),
        Err(err) => unreachable!("edge {e:?} is not live in its body ({err:?}), yet {held}"),
    }
}

/// The boundary edges of operand faces `faces`: the parent edges a
/// split piece's `Keeps` cites from (N2).
fn operand_boundary<T: Decide>(
    target_body: &Body<T>,
    faces: impl IntoIterator<Item = FaceKey>,
) -> BTreeSet<EdgeKey> {
    let mut boundary = BTreeSet::new();
    for f in faces {
        boundary.extend(face_edges(target_body, f));
    }
    boundary
}

/// The edges of face `f`'s loops in `body`, one per half-edge
/// ([`face_half_edges`]).
///
/// # Panics
///
/// Where [`face_half_edges`] panics, or a half-edge that walk returned does not resolve: it read each
/// one off `f`'s loops a moment before, in a body every door keeps
/// tier-1-valid.
#[track_caller]
fn face_edges<T: geom_core::Real>(body: &Body<T>, f: FaceKey) -> Vec<EdgeKey> {
    let hes = face_half_edges(body, f);
    let mut out = Vec::with_capacity(hes.len());
    for he in hes {
        let Some(h) = body.get_half_edge(he) else {
            unreachable!(
                "half-edge {he:?} of face {f:?}'s loops does not resolve: the face walk read it \
                 off those loops, and a tier-1-valid body holds every half-edge they cycle through"
            )
        };
        out.push(h.edge);
    }
    out
}

/// N2's `Keeps`, one reading for a split's face pieces and corner
/// copies: the parent's edges an entity holds a stretch of, by descent
/// alone. An edge of the half holds a stretch of the operand edge it
/// descends from, through the split's `SplitEdge` records and, for an
/// edge a join made, through each edge its cover lies along
/// (`SplitNaming::joined_lineage`). A stretch that the cut drew holds none,
/// though it lies along an operand edge in the plane
/// ([`lies_as_operand_edge`]).
struct KeepsReading<'r, 's, T: Decide> {
    sides: &'r [Side<'s, T>],
    target_node: RecipeNodeId,
    target_table: &'r NameTable,
    naming: &'r SplitNaming,
    target_body: &'r Body<T>,
    covers: &'r BTreeMap<EdgeKey, Vec<EdgeKey>>,
}

impl<T: Decide> KeepsReading<'_, '_, T> {
    /// `Keeps` over the lines of the `parents` that `edges` of the half
    /// `body` hold a stretch of, in name order.
    fn of(
        &self,
        body: &Body<T>,
        edges: impl IntoIterator<Item = EdgeKey>,
        parents: &BTreeSet<EdgeKey>,
    ) -> Result<Qualifier, NamingError> {
        let mut lines = BTreeSet::new();
        for e in edges {
            for c in self.covers.get(&e).cloned().unwrap_or_else(|| vec![e]) {
                let root = chase_split_lineage(
                    self.sides,
                    self.target_table,
                    &self.naming.joined_lineage,
                    c,
                );
                let holds = || {
                    let (table, target) = (self.target_table, self.target_body);
                    lies_as_operand_edge(body, e, root, self.naming, table, target)
                };
                if parents.contains(&root) && holds() {
                    let up = upstream_name(
                        self.target_table,
                        self.target_node,
                        ent(0, EntityKey::Edge(root)),
                    )?;
                    lines.insert((*edge_line(&up.name)).clone());
                }
            }
        }
        Ok(Qualifier::Keeps(lines.into_iter().collect()))
    }
}

/// Split faces: pass-through for uncut operand faces; `SplitFragment`
/// (side-discriminated, same-side multiplicity by `Keeps`) for cut
/// ones.
#[allow(clippy::too_many_arguments)]
fn name_split_faces<T: Decide>(
    node: RecipeNodeId,
    halves: &mut [HalfNames; 2],
    sides: &[Side<'_, T>],
    frag_rows: &topo::FaceDivisions,
    section_keys: &BTreeSet<FaceKey>,
    merged: &SplitMerges,
    keeps: &KeepsReading<'_, '_, T>,
    target_body: &Body<T>,
) -> Result<(), NamingError> {
    let (target_node, target_table) = (keeps.target_node, keeps.target_table);
    // Every root that was ever divided: fragments cover it.
    let divided: BTreeSet<FaceKey> = frag_rows
        .rows()
        .iter()
        .map(|&(_, p)| frag_rows.root(p))
        .collect();
    // (root, side) → the side's body and the members.
    type Group<'b, T> = (&'b Body<T>, Vec<FaceKey>);
    let mut groups: BTreeMap<(FaceKey, usize), Group<'_, T>> = BTreeMap::new();
    for s in sides {
        for (f, _) in s.body.faces() {
            if section_keys.contains(&f) || merged.held.contains_key(&f) {
                continue;
            }
            let root = frag_rows.root(f);
            if root == f && !divided.contains(&root) {
                // Uncut operand face: pass-through (N1: the split
                // contributes no segment to survivors). It is still
                // its (face, side) group's one member, spelled by its
                // upstream name rather than the group's base.
                let up = upstream_name(target_table, target_node, ent(0, EntityKey::Face(f)))?;
                let h = &mut halves[s.slot()];
                h.rec.record(
                    &split_base(node, up.name.clone()),
                    vec![ent(0, EntityKey::Face(f))],
                    Parent::Elsewhere,
                );
                h.tie.carry(up, ent(0, EntityKey::Face(f)))?;
            } else {
                groups
                    .entry((root, s.slot()))
                    .or_insert_with(|| (s.body, Vec::new()))
                    .1
                    .push(f);
            }
        }
    }
    for ((root, slot), (body, members)) in groups {
        let parent = upstream_name(target_table, target_node, ent(0, EntityKey::Face(root)))?;
        let from_tie = parent.tied;
        let base_name = split_base(node, parent.name);

        let h = &mut halves[slot];
        h.rec.record(
            &base_name,
            members
                .iter()
                .map(|&f| ent(0, EntityKey::Face(f)))
                .collect(),
            Parent::Elsewhere,
        );
        if let [f] = members.as_slice() {
            put(
                &mut h.t,
                &mut h.tie,
                from_tie,
                base_name,
                ent(0, EntityKey::Face(*f)),
            )?;
            continue;
        }
        // Same-side multiplicity: each piece by the parent's boundary
        // edges it holds a stretch of (N2's `Keeps`).
        let boundary = operand_boundary(target_body, [root]);
        let mut pieces = Vec::with_capacity(members.len());
        for &f in &members {
            let edges = face_edges(body, f);

            pieces.push((
                keeps.of(body, edges, &boundary)?,
                ent(0, EntityKey::Face(f)),
            ));
        }
        mint_qualified(&mut h.t, &mut h.tie, from_tie, &base_name, pieces)?;
    }
    Ok(())
}

/// The base of a split's (face, side) group: the face `parent` in the
/// half whose table holds it. One spelling for the group the split
/// divides and for the face it passes through whole.
fn split_base(node: RecipeNodeId, parent: NameRef) -> StableName {
    name1(EntityKind::Face, node, RoleSeg::SplitFragment { parent })
}

#[cfg(test)]
mod tests {
    //! Kernel-level exercise of the N3 `Merged` lane (review R4; the
    //! eval-level end-to-end fixture landed with M4 PR 5's declare
    //! threading — see `m4_pr3_names_bool`'s declared-union Merged
    //! pins). The synthetic `merge_groups` rows here keep the
    //! emission-unit coverage: sorted-constituents dedup, and the R8
    //! same-set collision refusing loudly.
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable
    )]

    use super::*;
    use topo::construction::Construct;

    use crate::names::emit_sweep::name_extrude;
    use crate::node::RecipeNodeId;
    use geom_core::Tol;
    use profile::RawLoop;

    /// **An edge between two pieces of one face may lie along that face's
    /// wrap edge**: a ring's band is one face round it, its seam on both
    /// its sides, and the seam is a candidate where both sides of the edge
    /// descend from that band. Between the two bands the candidates are the
    /// edges they share, and no seam.
    #[test]
    fn a_faces_wrap_edge_is_a_candidate_between_two_pieces_of_it() {
        let ring = sweep::tube_along_arc(
            geom_core::RigidMotion::<f64>::identity(),
            1.0,
            sweep::TubeWindow::Full,
            0.25,
            Tol::witness(),
        )
        .unwrap()
        .body;
        let body: &Body<f64> = &ring;
        let bands: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
        let [f, g] = bands[..] else {
            panic!("a full tube is two bands: {bands:?}")
        };
        let between = |a: FaceKey, b: FaceKey| -> Vec<EdgeKey> {
            joined_candidates(&[((), a)], &[((), b)], |()| Ok(body), false)
                .unwrap()
                .into_keys()
                .map(|((), e)| e)
                .collect()
        };
        let sides = |e: EdgeKey| {
            let edge = body.get_edge(e).unwrap();
            [edge.he_plus, edge.he_minus].map(|h| body.face_of_half_edge(h).unwrap())
        };
        let seam = between(f, f);
        assert_eq!(seam.len(), 1, "one seam: {seam:?}");
        assert_eq!(sides(seam[0]), [f, f]);
        let shared = between(f, g);
        assert_eq!(shared.len(), 2, "the two bands share two edges: {shared:?}");
        assert!(!shared.contains(&seam[0]));
    }

    fn upstream(node: u64, tied: bool) -> Upstream {
        Upstream {
            name: NameRef::new(name1(
                EntityKind::Vertex,
                RecipeNodeId::new(0, node),
                RoleSeg::CapVertex(
                    super::super::role::CapEnd::End,
                    super::super::role::ProfileVertexRef::Piece {
                        step: crate::node::StepId::new(0, 0),
                        role: crate::names::PieceRole::Leg,
                        member: Vec::new(),
                    },
                ),
            )),
            tied,
            candidate: if tied {
                super::super::table::Candidate::Of(0)
            } else {
                super::super::table::Candidate::Only
            },
        }
    }

    /// The corner at `side` that the result cites as `up`.
    fn corner(side: OpSide<VertexKey>, up: Upstream) -> Corner {
        Corner {
            side,
            lineage: Lineage::minted(up.tied),
            name: up.name,
        }
    }

    #[test]
    fn one_partner_takes_one_name_however_many_rows_carry_it() {
        let v = VertexKey::default();
        assert!(one_partner(v, Vec::new()).unwrap().is_empty());
        let b = OpSide::B(v);
        let rows = [false, true].map(|tied| vec![corner(b, upstream(3, tied))]);
        let got = one_partner(v, rows.into()).unwrap();
        let [got] = &got[..] else {
            panic!("two rows naming one partner decide it")
        };
        assert_eq!(got.name, upstream(3, false).name);
        assert!(got.lineage.tied(), "tie-descended if any row's partner is");
    }

    /// **A vertex parted from another is its own corners, and the set that
    /// the other holds only where it has none.** `b2` fused into `b1` after
    /// the copy was made: the copy is `b1` alone, its original the set of
    /// both, and a copy with no corner of its own is that set too.
    ///
    /// Of the set, a corner none of whose faces reaches the copy is not said.
    ///
    /// Red where what a copy shares is read first, or beside its own.
    #[test]
    fn a_copy_is_its_own_corner_before_the_set_it_shares() {
        let [b1, b2, a1] =
            [1, 2, 3].map(|i| VertexKey::from(slotmap::KeyData::from_ffi((1 << 32) | i)));
        let contacts = topo::ReductionContacts::default();
        let none = BTreeSet::new();
        // A's `a1` has no name.
        let named_in = |side: OpSide<VertexKey>| {
            Ok(match side {
                OpSide::B(k) if k == b1 => vec![corner(side, upstream(3, false))],
                OpSide::B(k) if k == b2 => vec![corner(side, upstream(4, false))],
                _ => Vec::new(),
            })
        };
        let read_at = |own: &[OpSide<VertexKey>],
                       shared: &[OpSide<VertexKey>],
                       here: &[OpSide<VertexKey>]| {
            let read = [(own, &none), (shared, &none)];
            let held =
                corners_held(a1, read, &contacts, named_in, |side| here.contains(&side)).unwrap();
            held.into_iter().map(|c| c.side).collect::<Vec<_>>()
        };
        let set = [OpSide::B(b2), OpSide::B(b1)];
        let read =
            |own: &[OpSide<VertexKey>], shared: &[OpSide<VertexKey>]| read_at(own, shared, &set);
        assert_eq!(read(&[OpSide::B(b1)], &set), [OpSide::B(b1)], "the copy");
        assert_eq!(read(&set, &[]), set, "its original");
        assert_eq!(read(&[OpSide::A(a1)], &set), set, "no corner of its own");
        let left = |here: &[OpSide<VertexKey>]| read_at(&[OpSide::A(a1)], &set, here);
        assert_eq!(left(&set[..1]), set[..1], "one of the set reaches the copy");
        assert!(left(&[]).is_empty(), "none of it does");
    }

    #[test]
    fn one_partner_refuses_two_distinct_partners() {
        let v = VertexKey::default();
        let Err(NamingError::SeamVertexPartners { vertex, candidates }) = one_partner(
            v,
            vec![
                vec![corner(OpSide::B(v), upstream(3, false))],
                vec![corner(OpSide::B(v), upstream(4, false))],
            ],
        ) else {
            panic!("two distinct partners must refuse as SeamVertexPartners")
        };
        assert_eq!(vertex, v);
        assert_eq!(candidates.len(), 2);
    }

    /// A body holding one straight edge from `p` to `q`, and that edge.
    fn segment(p: [f64; 3], q: [f64; 3]) -> (Body<f64>, EdgeKey) {
        let mut body = Body::<f64>::new();
        let born = body
            .mvfs(Point3::from_array(p), geom_brep::FaceSense::ALONG)
            .expect("mvfs births a lone vertex");
        let edge = body
            .mev_line(
                topo::construction::MevSite::Lone {
                    r#loop: born.r#loop,
                },
                Point3::from_array(q),
                Tol::witness(),
            )
            .expect("mev on an empty loop grows it by one edge")
            .edge;
        (body, edge)
    }

    /// **A B edge that died before the graft is read back to B**, as one
    /// that crossed is. *Breaks if* the dead key is on no row: it then reads
    /// as A's, and a rim joined from pieces of B's is no edge of B's.
    #[test]
    fn a_key_dead_on_arrival_is_the_grafted_operands() {
        let [cut, crossed, dead, live, a] =
            [1, 2, 3, 4, 5].map(|i| EdgeKey::from(slotmap::KeyData::from_ffi((1 << 32) | i)));
        let naming = topo::BooleanNaming {
            b_keys: topo::OperandKeys::Grafted,
            graft_edges: vec![(crossed, live)],
            graft_dead_edges: vec![(cut, dead)],
            ..topo::BooleanNaming::default()
        };
        let inv = super::GraftInverse::of(&naming);
        let side = |k| super::operand_key(&naming, &inv.edges, k).0;
        assert_eq!(side(live), super::OpSide::B(crossed));
        assert_eq!(side(dead), super::OpSide::B(cut));
        assert_eq!(side(a), super::OpSide::A(a));
    }

    /// `chord_on_rim` for a chord `p`–`q` against the rim (0,0,0)–(1,0,0).
    fn on_unit_rim(p: [f64; 3], q: [f64; 3]) -> bool {
        let (rim_body, rim) = segment([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let (chord_body, chord) = segment(p, q);
        chord_on_rim(
            &chord_body,
            chord,
            &rim_body,
            rim,
            band(Tol::witness()).unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn a_chord_within_its_rim_is_on_it_ends_included() {
        assert!(on_unit_rim([0.2, 0.0, 0.0], [0.6, 0.0, 0.0]));
        assert!(on_unit_rim([0.0, 0.0, 0.0], [0.5, 0.0, 0.0]));
        assert!(on_unit_rim([0.5, 0.0, 0.0], [1.0, 0.0, 0.0]));
        assert!(on_unit_rim([1.0, 0.0, 0.0], [0.0, 0.0, 0.0]));
    }

    #[test]
    fn a_chord_off_its_rims_line_is_not_on_it() {
        // Within the rim's span along it, so only the off-line margin
        // can refuse.
        assert!(!on_unit_rim([0.2, 0.1, 0.0], [0.6, 0.1, 0.0]));
        assert!(!on_unit_rim([0.2, 0.0, 0.0], [0.6, 0.0, 0.1]));
    }

    #[test]
    fn a_chord_past_either_end_of_its_rim_is_not_on_it() {
        // On the rim's line, so only the past-an-end margins can refuse.
        assert!(!on_unit_rim([-0.2, 0.0, 0.0], [0.5, 0.0, 0.0]));
        assert!(!on_unit_rim([0.5, 0.0, 0.0], [1.3, 0.0, 0.0]));
    }

    /// **The result-body stand-in every row here descends from**: a
    /// unit-cube extrusion, whose table names a top, a bottom and four
    /// laterals. Written once — the rows below differ in the synthetic
    /// `BooleanNaming` they hand the emitter, and a row that merges
    /// faces hands it the body [`absorbed_into`] leaves.
    fn unit_cube() -> sweep::Extruded<f64> {
        let plane = profile::SketchPlane::from_frame(geom_core::RigidMotion::axes_xy(
            geom_core::Point3::new(0.0, 0.0, 0.0),
        ));
        let square = profile::ProfileLoop::polygon(
            [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                .into_iter()
                .map(|(x, y)| geom_core::Point2::new(x, y)),
        );
        let profile = profile::Profile::new(plane, vec![square])
            .validate(geom_core::Tol::witness())
            .unwrap();
        sweep::extrude(
            &profile,
            sweep::Extrusion::straight(1.0_f64, sweep::ExtrudeSide::Along),
            Tol::witness(),
        )
        .unwrap()
    }

    /// `body` with `absorbed` killed into `kept` across the edge they
    /// share: topologically what a merge of the two leaves, one face
    /// where there were two, though the faces are not coplanar.
    fn absorbed_into(body: &Body<f64>, kept: FaceKey, absorbed: FaceKey) -> Body<f64> {
        let mut out = body.clone();
        let he = face_half_edges(body, absorbed)
            .into_iter()
            .find(|&he| body.mate(he).and_then(|m| body.face_of_half_edge(m)) == Some(kept))
            .unwrap();
        assert_eq!(
            out.kef_minting(he, Tol::witness()).unwrap().killed_face,
            absorbed
        );
        out
    }

    /// The pair door's holdings of a hand-built union record over
    /// `body`, its operands `a`'s and `b`'s bodies.
    fn records(
        naming: &topo::BooleanNaming,
        body: &Body<f64>,
        a: &OperandCtx<'_, f64>,
        b: &OperandCtx<'_, f64>,
    ) -> topo::Holdings {
        topo::Holdings::read_records(
            topo::BooleanOp::Union,
            naming,
            body,
            [a.body, b.body],
            band(Tol::witness()).unwrap(),
        )
    }

    #[test]
    fn merged_lane_names_kept_face_with_sorted_deduped_constituents() {
        // A unit-cube extrusion: the "result body" stand-in.
        let built = unit_cube();
        let ext_node = RecipeNodeId::new(0, 1);
        let a_table = name_extrude(
            ext_node,
            &built,
            &crate::eval::ProfilePieces::numbered(
                &built.side_faces().iter().map(Vec::len).collect::<Vec<_>>(),
            ),
        )
        .unwrap();

        // Synthetic merge: the end cap absorbed one lateral — listed
        // TWICE to exercise the dedup.
        let lateral = *a_table
            .iter()
            .find_map(|(n, e)| match (n.path.first(), e) {
                (Some(RoleSeg::Lateral(_)), Entry::Unique(r)) => match r.key {
                    EntityKey::Face(f) => Some(e).map(|_| f),
                    _ => None,
                },
                _ => None,
            })
            .as_ref()
            .unwrap();
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Absent,
            merge_groups: vec![(built.top, vec![lateral, lateral])],
            ..topo::BooleanNaming::default()
        };
        let result = absorbed_into(&built.body, built.top, lateral);
        let empty = NameTable::new();
        let bool_node = RecipeNodeId::new(0, 9);
        let a = OperandCtx {
            node: ext_node,
            seat: crate::names::Seat::From(crate::names::FOLD_A),
            table: &a_table,
            body: &built.body,
        };
        let b = OperandCtx {
            node: RecipeNodeId::new(0, 2),
            seat: crate::names::Seat::From(crate::names::FOLD_B),
            table: &empty,
            body: &built.body,
        };
        let t = name_boolean(
            bool_node,
            topo::BooleanOp::Union,
            &result,
            &naming,
            &records(&naming, &result, &a, &b),
            &topo::LostRegions::none(),
            &a,
            &b,
            Tol::witness(),
        )
        .unwrap()
        .table;

        // Exactly one Merged name, on the kept (top) face, with the
        // TWO deduped constituents in sorted order.
        let merged: Vec<_> = t
            .iter()
            .filter(|(n, _)| matches!(n.path.first(), Some(RoleSeg::Merged(_))))
            .collect();
        assert_eq!(merged.len(), 1);
        let (name, entry) = merged[0];
        let Some(RoleSeg::Merged(cs)) = name.path.first() else {
            unreachable!()
        };
        assert_eq!(cs.len(), 2, "constituents must dedup");
        assert!(cs.windows(2).all(|w| w[0] < w[1]), "constituents sorted");
        match entry {
            Entry::Unique(r) => assert_eq!(r.key, EntityKey::Face(built.top)),
            other => panic!("merged entry not unique: {other:?}"),
        }
        // Both constituents retired into the merge (N3).
        assert!(
            cs.iter().all(|c| t.lookup(c).is_none()),
            "a constituent is published: {cs:?}"
        );
    }

    /// **A crossing at a vertex the boolean read no partner of refuses
    /// why** (`topo::UnreadPartner`): its edges hold no class, so their
    /// senses would drop out of the name unseen. A crossing whose keys
    /// the list does not hold reads its rows as before (here, none).
    /// Constructed, since a crossing is not reached at a listed vertex
    /// in a model (`a_mate_on_a_full_turn_bore_names` lists partners and
    /// names cleanly): a listed key is an operand's own vertex, and
    /// `name_boolean_vertices` names a result vertex by that identity
    /// before it reads senses, so `senses_at` meets a listed key only
    /// where the operand's table names no vertex at it.
    #[test]
    fn a_crossing_at_an_unread_partner_refuses_why() {
        let built = unit_cube();
        let mut corners = built.body.vertices().map(|(v, _)| v);
        let (listed, partner, other) = (
            corners.next().unwrap(),
            corners.next().unwrap(),
            corners.next().unwrap(),
        );
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Direct,
            unread_partners: vec![topo::UnreadPartner {
                operand: topo::Operand::A,
                vertex: listed,
                partner,
                in_band: topo::EdgeInBand {
                    edge: topo::HalfEdgeKey::default(),
                    face: None,
                    predicate: None,
                },
            }],
            ..topo::BooleanNaming::default()
        };
        let table = NameTable::new();
        let ctx = |read| OperandCtx {
            node: RecipeNodeId::new(0, 1),
            seat: crate::names::Seat::From(read),
            table: &table,
            body: &built.body,
        };
        let (a, b) = (ctx(crate::names::FOLD_A), ctx(crate::names::FOLD_B));
        let bnd = band(Tol::witness()).unwrap();
        let tool = ToolEdges::of(&[], &naming, &built.body, bnd).unwrap();
        let (node, at) = (
            RecipeNodeId::new(0, 9),
            (other, vertex_point(&built.body, other)),
        );
        let keys = BTreeSet::from([(topo::Operand::B, partner), (topo::Operand::A, listed)]);
        assert!(matches!(
            senses_at(node, &naming, at, &keys, &a, &b, &tool),
            Err(NamingError::PartnerUnread { vertex: at, partner: met, unread })
                if at == other && met == partner && unread == naming.unread_partners[0]
        ));
        // The same vertex key read from the other operand is not listed.
        let keys = BTreeSet::from([(topo::Operand::B, listed)]);
        assert!(
            senses_at(node, &naming, at, &keys, &a, &b, &tool)
                .unwrap()
                .0
                .is_empty()
        );
    }

    /// **Two faces holding one face, with no recorded discard between
    /// them, refuse.** The face they hold is connected, so what lies
    /// between them is region it lost, which no discard records:
    /// `name_held_faces` refuses rather than mint `Borders([])` or a tie.
    #[test]
    fn two_faces_holding_one_face_with_no_discard_between_them_refuse() {
        let built = unit_cube();
        let ext_node = RecipeNodeId::new(0, 1);
        let a_table = name_extrude(
            ext_node,
            &built,
            &crate::eval::ProfilePieces::numbered(
                &built.side_faces().iter().map(Vec::len).collect::<Vec<_>>(),
            ),
        )
        .unwrap();
        let lateral = a_table
            .iter()
            .find_map(|(n, e)| match (n.path.first(), e) {
                (Some(RoleSeg::Lateral(_)), Entry::Unique(r)) => match r.key {
                    EntityKey::Face(f) => Some(f),
                    _ => None,
                },
                _ => None,
            })
            .unwrap();
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Absent,
            ..topo::BooleanNaming::default()
        };
        let holdings = topo::Holdings::fixture(
            built
                .body
                .faces()
                .map(|(f, _)| {
                    let held = if f == built.top { lateral } else { f };
                    (f, topo::Held::Faces(BTreeSet::from([(0, held)])))
                })
                .collect(),
            Vec::new(),
            Vec::new(),
        );
        let empty = NameTable::new();
        let a = OperandCtx {
            node: ext_node,
            seat: crate::names::Seat::From(crate::names::FOLD_A),
            table: &a_table,
            body: &built.body,
        };
        let b = OperandCtx {
            node: RecipeNodeId::new(0, 2),
            seat: crate::names::Seat::From(crate::names::FOLD_B),
            table: &empty,
            body: &built.body,
        };
        let err = name_boolean(
            RecipeNodeId::new(0, 9),
            topo::BooleanOp::Union,
            &built.body,
            &naming,
            &holdings,
            &topo::LostRegions::none(),
            &a,
            &b,
            Tol::witness(),
        )
        .expect_err("two faces holding one face with nothing between them must refuse");
        assert!(
            matches!(
                err,
                NamingError::Emission {
                    what: "a piece of a face held as several borders no recorded discard between them"
                }
            ),
            "{err:?}"
        );
    }

    /// **A lineage a kill broke reads on through the discard rows.**
    /// `split_edge` twice off one lateral gives `e2 → e1 → e0`; killing
    /// the middle piece `e1` drops its birth record, so the walk from
    /// `e2` stops at the dead `e1`. A discard row whose chain is
    /// `[e1, e0]` — what the boolean records for an edge that died with
    /// a discarded face — carries the walk on to the named `e0`.
    #[test]
    fn a_lineage_through_a_killed_piece_reaches_the_table() {
        let built = unit_cube();
        let table = name_extrude(
            RecipeNodeId::new(0, 1),
            &built,
            &crate::eval::ProfilePieces::numbered(
                &built.side_faces().iter().map(Vec::len).collect::<Vec<_>>(),
            ),
        )
        .unwrap();
        let mut body = built.body.clone().into_body();
        let e0 = body.edges().next().map(|(k, _)| k).unwrap();
        let e1 = body
            .split_edge(e0, 0.25, Tol::witness())
            .expect("an edge splits at an interior parameter")
            .new_edge;
        let e2 = body
            .split_edge(e1, 0.5, Tol::witness())
            .expect("the second child splits again")
            .new_edge;
        // Collapse e1 onto its start: e2 then runs from there to the
        // lateral's far end, along the same line.
        let point = |b: &Body<f64>, he| {
            let v = b.get_half_edge(he).unwrap().start;
            *b.get_point(b.get_vertex(v).unwrap().point).unwrap()
        };
        let d1 = body.get_edge(e1).unwrap();
        let (m, he) = (point(&body, d1.he_plus), d1.he_plus);
        let d2 = body.get_edge(e2).unwrap();
        let q = point(&body, d2.he_minus);
        body.kev_describing(
            he,
            &[(e2, topo::EdgeCurveSpec::line_between(m, q))],
            Tol::witness(),
        )
        .expect("the middle piece collapses");
        assert!(
            body.edge_provenance_of(e1).is_none() && body.get_edge(e2).is_some(),
            "the kill takes e1's record and leaves e2"
        );
        let face = body.faces().next().map(|(f, _)| f).unwrap();
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Absent,
            discards: vec![topo::DiscardRow {
                operand: topo::Operand::A,
                face,
                region: topo::RegionCell::Face(face),
                bordered: Vec::new(),
                bordered_through: Vec::new(),
                boundary_chains: vec![vec![e1, e0]],
            }],
            ..topo::BooleanNaming::default()
        };
        let killed = topo::KilledSplits::of(&naming);
        let none = std::collections::BTreeMap::new();
        assert_eq!(
            chase_edge_to_table(&body, &table, &none, e2),
            e1,
            "without the discard rows the walk stops at the killed piece"
        );
        assert_eq!(
            chase_edge_to_table(&body, &table, &killed.arena, e2),
            e0,
            "the discard rows carry the walk to the named lateral"
        );
        assert!(
            killed.graft_b.is_empty(),
            "an A row in an A-clone result is in arena keys"
        );
    }

    /// **A lineage that cycles through the kills' hops panics.** Two
    /// edges of a cube carry no split record, so the walk reads each
    /// one's parent from the hand-built hops, which name each other.
    #[test]
    #[should_panic(expected = "cycles")]
    fn a_lineage_cycling_through_the_kills_hops_panics() {
        let body = unit_cube().body.clone().into_body();
        let mut edges = body.edges().map(|(k, _)| k);
        let (x, y) = (edges.next().unwrap(), edges.next().unwrap());
        let killed = std::collections::BTreeMap::from([(x, y), (y, x)]);
        let _ = chase_edge_to_table(&body, &NameTable::default(), &killed, x);
    }

    /// **A split's lineage that cycles through its joins' copies
    /// panics.** With no halves to hold a record, every hop is read
    /// from the hand-built `joined_lineage`, whose two keys name each
    /// other.
    #[test]
    #[should_panic(expected = "cycles")]
    fn a_split_lineage_cycling_through_the_joined_copies_panics() {
        let body = unit_cube().body.clone().into_body();
        let mut edges = body.edges().map(|(k, _)| k);
        let (x, y) = (edges.next().unwrap(), edges.next().unwrap());
        let lineage = std::collections::BTreeMap::from([(x, y), (y, x)]);
        let _ = chase_split_lineage::<f64>(&[], &NameTable::default(), &lineage, x);
    }

    /// **A B-lane lineage that leaves the graft rows refuses.** A
    /// grafted edge's records are forwarded into result keys, each
    /// with a graft row back to B (a live edge's, or a dead ancestor's
    /// `graft_dead_edges` row), so the walk never reaches a key with no
    /// B preimage unless a record was not forwarded — which it refuses
    /// rather than reading as an A key or a root.
    ///
    /// The chain is honest: `split_edge` twice off one lateral gives
    /// `e2 → e1 → e0` as genuine birth records; the one graft row makes
    /// e2 a grafted edge whose parent e1 has no row.
    #[test]
    fn a_b_lineage_leaving_the_graft_rows_refuses() {
        let built = unit_cube();
        let ext_node = RecipeNodeId::new(0, 1);
        let b_table = name_extrude(
            ext_node,
            &built,
            &crate::eval::ProfilePieces::numbered(
                &built.side_faces().iter().map(Vec::len).collect::<Vec<_>>(),
            ),
        )
        .unwrap();
        let mut body = built.body.clone().into_body();
        let e0 = body.edges().next().map(|(k, _)| k).unwrap();
        let e1 = body
            .split_edge(e0, 0.25, Tol::witness())
            .expect("an edge splits at an interior parameter")
            .new_edge;
        let e2 = body
            .split_edge(e1, 0.5, Tol::witness())
            .expect("the second child splits again")
            .new_edge;
        assert!(
            b_table.name_of(&ent(0, EntityKey::Edge(e0))).is_some()
                && b_table.name_of(&ent(0, EntityKey::Edge(e1))).is_none(),
            "the parent is named and the children are not, or the walk stops early"
        );
        // The grafted layout — the one the walk reads back to B in. Result
        // edge e2 reads as B's e1, and its birth record names result
        // edge e1, which no graft row covers. A is the same named cube,
        // so every other key resolves on the A side and the walk
        // reaches e2.
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Grafted,
            graft_edges: vec![(e1, e2)],
            ..topo::BooleanNaming::default()
        };
        let a = OperandCtx {
            node: RecipeNodeId::new(0, 2),
            seat: crate::names::Seat::From(crate::names::FOLD_A),
            table: &b_table,
            body: &body,
        };
        let b = OperandCtx {
            node: ext_node,
            seat: crate::names::Seat::From(crate::names::FOLD_B),
            table: &b_table,
            body: &body,
        };
        let err = name_boolean(
            RecipeNodeId::new(0, 9),
            topo::BooleanOp::Union,
            &body,
            &naming,
            &records(&naming, &body, &a, &b),
            &topo::LostRegions::none(),
            &a,
            &b,
            Tol::witness(),
        )
        .expect_err("a lineage that leaves the graft rows must refuse");
        assert!(
            matches!(
                err,
                NamingError::Emission {
                    what: "a grafted edge's split lineage left the graft rows"
                }
            ),
            "the refusal is the B lane's own: {err:?}"
        );
    }

    /// Two merge groups listing the same operand faces — kept faces
    /// that are fragments of one operand face, each absorbing a
    /// fragment of one partner — hold one parent, and with no recorded
    /// discard between them nothing tells the two apart: the Borders
    /// rule refuses, never a silent alias.
    #[test]
    fn two_holders_of_one_merged_parent_with_nothing_between_them_refuse() {
        let built = unit_cube();
        let ext_node = RecipeNodeId::new(0, 1);
        let a_table = name_extrude(
            ext_node,
            &built,
            &crate::eval::ProfilePieces::numbered(
                &built.side_faces().iter().map(Vec::len).collect::<Vec<_>>(),
            ),
        )
        .unwrap();
        let laterals: Vec<_> = a_table
            .iter()
            .filter_map(|(n, e)| match (n.path.first(), e) {
                (Some(RoleSeg::Lateral(_)), Entry::Unique(r)) => match r.key {
                    EntityKey::Face(f) => Some(f),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert!(laterals.len() >= 2);
        // Synthetic descent: `top` reads as a fragment of `bottom`,
        // `laterals[1]` as a fragment of `laterals[0]` — the two
        // groups then share the constituent set
        // {From(bottom), From(laterals[0])}.
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Absent,
            face_fragments_a: topo::FaceDivisions::from_rows([
                (built.top, built.bottom),
                (laterals[1], laterals[0]),
            ])
            .unwrap(),
            merge_groups: vec![
                (built.top, vec![laterals[0]]),
                (built.bottom, vec![laterals[1]]),
            ],
            ..topo::BooleanNaming::default()
        };
        let empty = NameTable::new();
        let a = OperandCtx {
            node: ext_node,
            seat: crate::names::Seat::From(crate::names::FOLD_A),
            table: &a_table,
            body: &built.body,
        };
        let b = OperandCtx {
            node: RecipeNodeId::new(0, 2),
            seat: crate::names::Seat::From(crate::names::FOLD_B),
            table: &empty,
            body: &built.body,
        };
        let err = name_boolean(
            RecipeNodeId::new(0, 9),
            topo::BooleanOp::Union,
            &built.body,
            &naming,
            &records(&naming, &built.body, &a, &b),
            &topo::LostRegions::none(),
            &a,
            &b,
            Tol::witness(),
        )
        .expect_err("two faces of one merged parent with no divider between them refuse");
        assert!(
            matches!(
                err,
                NamingError::Emission {
                    what: "a piece of a face held as several borders no recorded discard between them"
                }
            ),
            "the Borders rule reads the two merges as one parent: {err:?}"
        );
    }

    /// **Tied parents spelled alike stay two parents.** The operand's
    /// top and bottom are one tied name, and each is its own
    /// single-face merge: the two merges are spelled alike but list
    /// different entities, so each is a parent held as one face and the
    /// row is the tie of both, candidates in merge order.
    #[test]
    fn two_merges_of_tied_faces_publish_one_tied_row() {
        let built = unit_cube();
        let ext_node = RecipeNodeId::new(0, 1);
        let own = name_extrude(
            ext_node,
            &built,
            &crate::eval::ProfilePieces::numbered(
                &built.side_faces().iter().map(Vec::len).collect::<Vec<_>>(),
            ),
        )
        .unwrap();
        let caps = [built.top, built.bottom];
        let is_cap = |e: &Entry| matches!(e, Entry::Unique(r) if matches!(r.key, EntityKey::Face(f) if caps.contains(&f)));
        let tied_name = own
            .iter()
            .find(|(_, e)| is_cap(e))
            .map(|(n, _)| n.clone())
            .unwrap();
        let mut a_table = NameTable::new();
        for (name, entry) in own.iter().filter(|(_, e)| !is_cap(e)) {
            match entry {
                Entry::Unique(e) => a_table.insert(name.clone(), *e).unwrap(),
                Entry::Tied(es) => a_table.insert_tied(name.clone(), es.clone()).unwrap(),
            }
        }
        a_table
            .insert_tied(
                tied_name,
                caps.iter().map(|&f| ent(0, EntityKey::Face(f))).collect(),
            )
            .unwrap();
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Absent,
            merge_groups: vec![(built.top, vec![]), (built.bottom, vec![])],
            ..topo::BooleanNaming::default()
        };
        let empty = NameTable::new();
        let a = OperandCtx {
            node: ext_node,
            seat: crate::names::Seat::From(crate::names::FOLD_A),
            table: &a_table,
            body: &built.body,
        };
        let b = OperandCtx {
            node: RecipeNodeId::new(0, 2),
            seat: crate::names::Seat::From(crate::names::FOLD_B),
            table: &empty,
            body: &built.body,
        };
        let out = name_boolean(
            RecipeNodeId::new(0, 9),
            topo::BooleanOp::Union,
            &built.body,
            &naming,
            &records(&naming, &built.body, &a, &b),
            &topo::LostRegions::none(),
            &a,
            &b,
            Tol::witness(),
        )
        .expect("two tied single-face merges name as one tied row");
        // A single-face merge is a `Merged` of one, which is that face
        // (N3), so the row is the tied face's own name.
        let merged: Vec<_> = out
            .table
            .iter()
            .filter(|(_, e)| matches!(e, Entry::Tied(_)))
            .collect();
        assert_eq!(merged.len(), 1, "one tied row: {merged:?}");
        let (name, entry) = merged[0];
        assert!(
            matches!(name.path.as_slice(), [RoleSeg::From { .. }]),
            "the row is the face carried in, with no qualifier: {name:?}"
        );
        let Entry::Tied(es) = entry else {
            panic!("the merged row is not the tie: {entry:?}");
        };
        assert_eq!(
            es.iter().map(|e| e.key).collect::<Vec<_>>(),
            caps.iter().map(|&f| EntityKey::Face(f)).collect::<Vec<_>>(),
            "the tie's candidates are the two caps, in merge order"
        );
    }

    /// The flat mint: an operand face that is itself a merged face
    /// contributes its CONSTITUENTS to a merge over it, each wrapped
    /// by the descent side, and never its `Merged` name.
    #[test]
    fn a_merge_over_a_merged_face_lists_its_constituents_flat() {
        let built = unit_cube();
        let ext_node = RecipeNodeId::new(0, 1);
        let ext_table = name_extrude(
            ext_node,
            &built,
            &crate::eval::ProfilePieces::numbered(
                &built.side_faces().iter().map(Vec::len).collect::<Vec<_>>(),
            ),
        )
        .unwrap();
        // Three laterals: one the merge absorbs, two standing as the
        // constituents the operand's top cap already merged.
        let mut laterals: Vec<(StableName, FaceKey)> = ext_table
            .iter()
            .filter_map(|(n, e)| match (n.path.first(), e) {
                (Some(RoleSeg::Lateral(_)), Entry::Unique(r)) => match r.key {
                    EntityKey::Face(f) => Some((n.clone(), f)),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        laterals.sort();
        let (absorbed_name, absorbed) = laterals[0].clone();
        let mut inner_set = vec![laterals[1].0.clone(), laterals[2].0.clone()];
        inner_set.sort();
        // The operand's table, its top cap named as a merged face.
        let top = ent(0, EntityKey::Face(built.top));
        let top_name = ext_table.name_of(&top).unwrap().clone();
        let mut a_table = NameTable::new();
        for (n, e) in ext_table.iter() {
            let name = if *n == top_name {
                name1(
                    EntityKind::Face,
                    ext_node,
                    RoleSeg::Merged(inner_set.clone()),
                )
            } else {
                n.clone()
            };
            match e {
                Entry::Unique(r) => a_table.insert(name, *r).unwrap(),
                Entry::Tied(es) => a_table.insert_tied(name, es.clone()).unwrap(),
            }
        }
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Absent,
            merge_groups: vec![(built.top, vec![absorbed])],
            ..topo::BooleanNaming::default()
        };
        let result = absorbed_into(&built.body, built.top, absorbed);
        let empty = NameTable::new();
        let bool_node = RecipeNodeId::new(0, 9);
        let a = OperandCtx {
            node: ext_node,
            seat: crate::names::Seat::From(crate::names::FOLD_A),
            table: &a_table,
            body: &built.body,
        };
        let b = OperandCtx {
            node: RecipeNodeId::new(0, 2),
            seat: crate::names::Seat::From(crate::names::FOLD_B),
            table: &empty,
            body: &built.body,
        };
        let t = name_boolean(
            bool_node,
            topo::BooleanOp::Union,
            &result,
            &naming,
            &records(&naming, &result, &a, &b),
            &topo::LostRegions::none(),
            &a,
            &b,
            Tol::witness(),
        )
        .unwrap()
        .table;
        let wrap = |inner: &StableName| {
            name1(
                EntityKind::Face,
                bool_node,
                RoleSeg::From {
                    read: crate::names::FOLD_A,
                    of: inner.clone().into(),
                },
            )
        };
        let mut want = vec![
            wrap(&inner_set[0]),
            wrap(&inner_set[1]),
            wrap(&absorbed_name),
        ];
        want.sort();
        let row = name1(EntityKind::Face, bool_node, RoleSeg::Merged(want));
        match t.lookup(&row) {
            Some(Entry::Unique(r)) => assert_eq!(r.key, EntityKey::Face(built.top)),
            other => panic!("the flat merged row is not published: {other:?}"),
        }
        // And no row carries the operand's merged name inside a merge.
        let nested = t.iter().any(|(n, _)| {
            n.path.iter().any(|seg| match seg {
                RoleSeg::Merged(cs) => cs.iter().any(|c| match c.path.first() {
                    Some(RoleSeg::From {
                        read: crate::names::FOLD_A,
                        of: inner,
                    }) => {
                        matches!(inner.path.first(), Some(RoleSeg::Merged(_)))
                    }
                    _ => false,
                }),
                _ => false,
            })
        });
        assert!(!nested, "a merge over a merged face nested the merged name");
    }

    /// The mint's own guarantee: an operand whose merged face lists a
    /// merged face — a table no emitter of this crate produces — panics
    /// at the merge-group loop, not published nested. The pair boolean
    /// has no `collapse` after it, so this is the one door that holds N3
    /// for it.
    #[test]
    #[should_panic(
        expected = "a boolean table carries a merged face whose constituent is itself a merged face"
    )]
    fn a_merge_over_a_nested_merged_face_panics_at_the_mint() {
        let built = unit_cube();
        let ext_node = RecipeNodeId::new(0, 1);
        let ext_table = name_extrude(
            ext_node,
            &built,
            &crate::eval::ProfilePieces::numbered(
                &built.side_faces().iter().map(Vec::len).collect::<Vec<_>>(),
            ),
        )
        .unwrap();
        let mut laterals: Vec<(StableName, FaceKey)> = ext_table
            .iter()
            .filter_map(|(n, e)| match (n.path.first(), e) {
                (Some(RoleSeg::Lateral(_)), Entry::Unique(r)) => match r.key {
                    EntityKey::Face(f) => Some((n.clone(), f)),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        laterals.sort();
        let absorbed = laterals[0].1;
        // The top cap named as a merged face whose ONE constituent is
        // itself a merged face — the nested shape.
        let inner = name1(
            EntityKind::Face,
            ext_node,
            RoleSeg::Merged(vec![laterals[1].0.clone(), laterals[2].0.clone()]),
        );
        let nested = name1(EntityKind::Face, ext_node, RoleSeg::Merged(vec![inner]));
        let top = ent(0, EntityKey::Face(built.top));
        let top_name = ext_table.name_of(&top).unwrap().clone();
        let mut a_table = NameTable::new();
        for (n, e) in ext_table.iter() {
            let name = if *n == top_name {
                nested.clone()
            } else {
                n.clone()
            };
            match e {
                Entry::Unique(r) => a_table.insert(name, *r).unwrap(),
                Entry::Tied(es) => a_table.insert_tied(name, es.clone()).unwrap(),
            }
        }
        let naming = topo::BooleanNaming {
            a_keys: topo::OperandKeys::Direct,
            b_keys: topo::OperandKeys::Absent,
            merge_groups: vec![(built.top, vec![absorbed])],
            ..topo::BooleanNaming::default()
        };
        let empty = NameTable::new();
        let a = OperandCtx {
            node: ext_node,
            seat: crate::names::Seat::From(crate::names::FOLD_A),
            table: &a_table,
            body: &built.body,
        };
        let b = OperandCtx {
            node: RecipeNodeId::new(0, 2),
            seat: crate::names::Seat::From(crate::names::FOLD_B),
            table: &empty,
            body: &built.body,
        };
        let _ = name_boolean(
            RecipeNodeId::new(0, 9),
            topo::BooleanOp::Union,
            &built.body,
            &naming,
            &records(&naming, &built.body, &a, &b),
            &topo::LostRegions::none(),
            &a,
            &b,
            Tol::witness(),
        );
    }

    /// The unit cube's table, as an operand reads it, with its top, its
    /// bottom and its laterals at y = 0 and y = 1.
    struct CubeOperand {
        built: sweep::Extruded<f64>,
        table: std::sync::Arc<NameTable>,
        front: FaceKey,
        back: FaceKey,
    }

    impl CubeOperand {
        fn new() -> Self {
            let built = unit_cube();
            let table = name_extrude(
                RecipeNodeId::new(0, 1),
                &built,
                &crate::eval::ProfilePieces::numbered(
                    &built.side_faces().iter().map(Vec::len).collect::<Vec<_>>(),
                ),
            )
            .unwrap();
            let at_y = |y: f64| {
                *built.side_faces()[0]
                    .iter()
                    .find(|&&l| {
                        let Rim::One(rim) = rim_between(&built.body, built.top, l) else {
                            panic!("the top meets each lateral along one rim")
                        };
                        let (v0, v1) = edge_ends(&built.body, rim);
                        [v0, v1]
                            .into_iter()
                            .all(|v| (vertex_point(&built.body, v).y - y).abs() < 1e-12)
                    })
                    .unwrap()
            };
            let (front, back) = (at_y(0.0), at_y(1.0));
            Self {
                built,
                table,
                front,
                back,
            }
        }

        fn ctx(&self) -> OperandCtx<'_, f64> {
            OperandCtx {
                node: RecipeNodeId::new(0, 1),
                seat: crate::names::Seat::From(crate::names::FOLD_A),
                table: &self.table,
                body: &self.built.body,
            }
        }

        fn rim(&self, f: FaceKey, g: FaceKey) -> EdgeKey {
            let Rim::One(rim) = rim_between(&self.built.body, f, g) else {
                panic!("{f:?} and {g:?} meet along one rim")
            };
            rim
        }
    }

    /// Every order of `xs`.
    fn orders(xs: &[FaceKey]) -> Vec<Vec<FaceKey>> {
        if xs.len() <= 1 {
            return vec![xs.to_vec()];
        }
        let mut out = Vec::new();
        for i in 0..xs.len() {
            let mut rest = xs.to_vec();
            let first = rest.remove(i);
            for mut o in orders(&rest) {
                o.insert(0, first);
                out.push(o);
            }
        }
        out
    }

    /// `merged_chord_rim` over the two merged faces' faces `c0s` and
    /// `c1s` of the cube read as operand A, and `d0s` and `d1s` of it
    /// read as operand B, in every order of each and with the two faces
    /// swapped.
    fn every_order(
        cube: &CubeOperand,
        chord: [[f64; 3]; 2],
        (c0s, c1s): (&[FaceKey], &[FaceKey]),
        (d0s, d1s): (&[FaceKey], &[FaceKey]),
    ) -> Vec<Result<Option<(topo::Operand, EdgeKey)>, NamingError>> {
        let (chord_body, e) = segment(chord[0], chord[1]);
        let bnd = band(Tol::witness()).unwrap();
        let ctx = cube.ctx();
        let naming = topo::BooleanNaming::default();
        let tool = ToolEdges::of(&[], &naming, ctx.body, bnd).unwrap();
        let mut out = Vec::new();
        for o0 in orders(c0s) {
            for o1 in orders(c1s) {
                for (x, y) in [(&o0, &o1), (&o1, &o0)] {
                    let (d0, d1) = if x == &o0 { (d0s, d1s) } else { (d1s, d0s) };
                    let (d0, d1) = (d0.to_vec(), d1.to_vec());
                    let sides = [
                        (topo::Operand::A, &ctx, x.as_slice(), y.as_slice()),
                        (topo::Operand::B, &ctx, d0.as_slice(), d1.as_slice()),
                    ];
                    out.push(merged_chord_rim(&chord_body, e, sides, &tool, bnd));
                }
            }
        }
        out
    }

    /// **A chord between two merged faces is the one rim between a face
    /// of each that it lies within**, whatever the order of their faces
    /// or of the two merged faces. One merged face holds the cube's top
    /// and bottom, the other its laterals at y = 0 and y = 1; the chord
    /// lies within the top's rim with the front, and the three other
    /// pairs each share a rim it lies off. Neither merged face holds a
    /// face of the other operand.
    #[test]
    fn a_chord_between_two_merged_faces_is_the_rim_it_lies_within() {
        let cube = CubeOperand::new();
        let (top, bottom) = (cube.built.top, cube.built.bottom);
        let want = cube.rim(top, cube.front);
        for got in every_order(
            &cube,
            [[0.2, 0.0, 1.0], [0.6, 0.0, 1.0]],
            (&[top, bottom], &[cube.front, cube.back]),
            (&[], &[]),
        ) {
            assert_eq!(
                got.unwrap(),
                Some((topo::Operand::A, want)),
                "the top's rim with the front holds the chord"
            );
        }
    }

    /// **A chord between two merged faces within none of their rims is
    /// no rim's**, whatever the order: its emitter names it the seam of
    /// the two parents. The chord crosses the top's interior, off the
    /// four rims the top and bottom share with the front and back
    /// laterals; and the top against the bottom share no rim at all.
    #[test]
    fn a_chord_within_no_rim_of_two_merged_faces_is_no_rims_in_every_order() {
        let cube = CubeOperand::new();
        let (top, bottom) = (cube.built.top, cube.built.bottom);
        let interior = [[0.2, 0.5, 1.0], [0.6, 0.5, 1.0]];
        for (faces, what) in [
            (
                (&[top, bottom][..], &[cube.front, cube.back][..]),
                "off every rim",
            ),
            ((&[top][..], &[bottom][..]), "no shared rim"),
        ] {
            for got in every_order(&cube, interior, faces, (&[], &[])) {
                assert_eq!(got.unwrap(), None, "{what}");
            }
        }
    }

    /// **A chord within a rim of each operand is a kernel bug**: two
    /// operand edges flush along it are carried or joined before any
    /// chord is read. The cube read as both operands, the merged faces
    /// holding its top and front on each side.
    #[test]
    #[should_panic(expected = "lies within a rim of each operand")]
    fn a_chord_within_a_rim_of_each_operand_is_a_kernel_bug() {
        let cube = CubeOperand::new();
        let top = cube.built.top;
        let _ = every_order(
            &cube,
            [[0.2, 0.0, 1.0], [0.6, 0.0, 1.0]],
            (&[top], &[cube.front]),
            (&[top], &[cube.front]),
        );
    }

    /// **The rim may be either operand's**: the same chord, the merged
    /// faces' faces read as operand B and holding none of A's.
    #[test]
    fn a_chord_between_two_merged_faces_may_lie_within_the_b_operands_rim() {
        let cube = CubeOperand::new();
        let top = cube.built.top;
        let want = cube.rim(top, cube.front);
        for got in every_order(
            &cube,
            [[0.2, 0.0, 1.0], [0.6, 0.0, 1.0]],
            (&[], &[]),
            (&[top], &[cube.front, cube.back]),
        ) {
            assert_eq!(got.unwrap(), Some((topo::Operand::B, want)));
        }
    }
}

#[cfg(test)]
mod a_fused_tools_losses {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{Lies, NamingError, OperandCtx, Seat, ToolEdges, name_boolean};
    use crate::ProfileDoc;
    use crate::edit::DocEdit;
    use crate::eval::{BooleanValue, CancelToken, EvalOptions, ValuePayload};
    use crate::ident::DocumentId;
    use crate::names::{FOLD_A, FOLD_B};
    use crate::node::{Node, RecipeNodeId};
    use crate::program::{LoopProgram, ProfileProgram};
    use crate::test_support::{against, axes_at, evaluate, len};
    use geom_core::Tol;

    fn ins(doc: ProfileDoc, node: crate::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
        let edit = DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        };
        let a = crate::apply(&doc, &edit, Tol::witness()).expect("inserts");
        (a.doc, a.record.minted.expect("a node"))
    }

    fn oblong(doc: ProfileDoc, (x, y): (f64, f64), dz: f64) -> (ProfileDoc, RecipeNodeId) {
        let corners = [(-x, -y), (x, -y), (x, y), (-x, y)];
        let (doc, profile) = ins(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::polygon(corners).expect("finite").into()],
                ids: Vec::new(),
                on: None,
            }),
        );
        let extrude = Node::Extrude {
            profile: profile.into(),
            distance: len(dz),
            slide: crate::straight(),
        };
        ins(doc, extrude)
    }

    /// **A region lost in the fusing that the record leaves out refuses.** A bar
    /// lies along a plate from end to end, and a block that holds the plate's
    /// length is cut by the two. The plate's top is left in two pieces with
    /// nothing but what the fusing took between them, so the names stand on
    /// that record alone.
    #[test]
    fn left_out_of_the_record_refuse() {
        let tol = Tol::witness();
        let doc = ProfileDoc::empty(DocumentId::derive("a-fused-tools-losses"), tol);
        let (doc, plate) = oblong(doc, (1.0, 0.5), 0.2);
        let (doc, bar) = oblong(doc, (1.0, 0.2), 0.2);
        let on_top = axes_at([0.0, 0.0, 0.2], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let (doc, bar) = against(doc, plate, bar, &on_top, tol);
        // Drawn where it stands: a placed body's value is in its own frame.
        let (doc, block) = oblong(doc, (1.5, 0.4), 0.3);
        let (doc, seat) = ins(
            doc,
            Node::Assemble {
                members: crate::Bodies::spelled(vec![plate.into(), bar.into()]),
            },
        );
        let ev = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        );
        let finished = |id| match &ev.value(id).expect("evaluates").payload {
            ValuePayload::Body(b) | ValuePayload::Boolean(BooleanValue::Body { body: b, .. }) => {
                b.holding().finished(tol).expect("finished")
            }
            other => panic!("a body, got {}", other.kind_name()),
        };
        let (a, b) = (finished(block), finished(seat));
        let cut = || match topo::subtract(&*a, &*b, tol) {
            Ok(topo::BooleanResult::Body(cut)) => cut,
            other => panic!("the cut builds: {:?}", other.map(|_| ())),
        };
        let operand = |node, read, body| OperandCtx {
            node,
            seat: Seat::From(read),
            table: ev.table_at(node).expect("named"),
            body,
        };
        let named = |cut: &topo::BooleanBody<f64>, lost: &topo::LostRegions<f64>| {
            name_boolean(
                RecipeNodeId::new(0, 99),
                topo::BooleanOp::Subtract,
                &cut.body,
                &cut.naming,
                &cut.holdings,
                lost,
                &operand(block, FOLD_A, &a),
                &operand(seat, FOLD_B, &b),
                tol,
            )
            .map(|_| ())
        };
        let whole = cut();
        named(&whole, &whole.lost).expect("the whole record names the cut");
        let mut short = cut();
        let lost = std::mem::replace(&mut short.lost, topo::LostRegions::none());
        let refused =
            named(&short, &lost.without_fused_regions()).expect_err("a record is missing");
        assert!(
            matches!(refused, NamingError::Emission { what } if what.contains("no recorded discard")),
            "{refused:?}"
        );

        // Of an edge that the folds do not list, nothing is told, where
        // the fusing made it.
        let bnd = super::band(tol).expect("a band");
        let told = |folds| {
            let read = ToolEdges::of(folds, &whole.naming, &b, bnd).expect("reads");
            let listed = whole.lost.fused().iter().flat_map(|f| &f.edges);
            let untold = listed.filter(|&&(_, k)| {
                let lies = read.lies(k).expect("reads");
                matches!(lies, Some(Lies::Untold))
            });
            untold.count()
        };
        assert_eq!(told(whole.lost.fused()), 0);
        assert!(told(&[]) > 0, "an edge that the fusing made");
    }
}

#[cfg(test)]
mod split_carries_candidates {
    //! **A split's intact pass-through carries each tie candidate's
    //! number** (N4, "A tie's candidates keep their identity"), whether
    //! the tie survives the split `Tied` or narrows. Over the U-cutter
    //! subtract — a block less a U whose prongs leave two cap fragments
    //! under one tied name — every row the split carries verbatim must
    //! answer, for each entity, the candidate the subtract gave that
    //! entity. Renumbering at the split would pass whenever its fresh
    //! order happened to match; the two plane normals below swap which
    //! half is output body 0, so one of the two orders disagrees with
    //! any fresh numbering.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use crate::ProfileDoc;
    use crate::edit::DocEdit;
    use crate::eval::{CancelToken, EvalOptions, Evaluation};
    use crate::ident::DocumentId;
    use crate::names::table::{EntityRef, Entry, NameTable};
    use crate::node::{Node, RecipeNodeId};
    use crate::program::{LoopProgram, ProfileProgram};
    use crate::test_support::evaluate;
    use crate::test_support::{against, axes_at, len, plane_on};
    use geom_core::Tol;

    fn ins(doc: ProfileDoc, node: crate::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
        let a = crate::apply(
            &doc,
            &DocEdit::InsertNode {
                node: Box::new(node),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("inserts");
        (a.doc, a.record.minted.expect("a node"))
    }

    fn prism(doc: ProfileDoc, dz: f64, pts: &[(f64, f64)]) -> (ProfileDoc, RecipeNodeId) {
        let (doc, profile) = ins(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::polygon(pts.iter().copied())
                        .expect("finite")
                        .into(),
                ],
                ids: Vec::new(),
                on: None,
            }),
        );
        ins(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(dz),
                slide: crate::straight(),
            },
        )
    }

    /// The U-cutter subtract, split by the plane y = `y` with normal
    /// (0, `ny`, 0): the subtract's id and the split's.
    fn split_u_cutter(y: f64, ny: f64) -> (Evaluation<f64>, RecipeNodeId, RecipeNodeId) {
        let doc = ProfileDoc::empty(
            DocumentId::derive("split-carries-candidates"),
            Tol::witness(),
        );
        let (doc, a) = prism(doc, 4.0, &[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]);
        let (doc, b) = prism(
            doc,
            2.0,
            &[
                (2.0, 1.0),
                (6.0, 1.0),
                (6.0, 3.0),
                (2.0, 3.0),
                (2.0, 2.5),
                (5.0, 2.5),
                (5.0, 1.5),
                (2.0, 1.5),
            ],
        );
        // The cutter stands one unit up the block's own z.
        let (doc, cutter) = against(
            doc,
            a,
            b,
            &axes_at([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            Tol::witness(),
        );
        let (doc, sub) = ins(
            doc,
            Node::Subtract {
                from: a.into(),
                tool: crate::BodyRead::plain(crate::Operand::output(cutter, 0)).into(),
            },
        );
        let tool = plane_on(&doc, a, [0.0, y, 0.0], [0.0, ny, 0.0], Tol::witness());
        let (doc, split) = ins(
            doc,
            Node::Split {
                target: sub.into(),
                tool,
            },
        );
        let ev = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        (ev, sub, split)
    }

    fn table(ev: &Evaluation<f64>, id: RecipeNodeId) -> &NameTable {
        ev.table_at(id)
            .unwrap_or_else(|| panic!("node {id:?} evaluates: {:?}", ev.stand(id)))
    }

    /// Every tied row of the subtract each half's table carries, as
    /// (entry shape in that half, whether each candidate kept its
    /// number). Keys are kept through the split, so an entity of a half
    /// names the same key in the subtract's one body.
    fn carried_ties(y: f64, ny: f64) -> Vec<(bool, Vec<bool>)> {
        let (ev, sub, split) = split_u_cutter(y, ny);
        let sub = table(&ev, sub);
        let mut out = Vec::new();
        for port in 0..2 {
            let var = ev.output_var(split, port).expect("a read per half");
            let half = ev.table(var).expect("each half evaluates");
            for (name, entry) in sub.iter_refs() {
                if !matches!(entry, Entry::Tied(_)) {
                    continue;
                }
                let Some(row) = half.rows().find(|(n, _)| *n == name).map(|(_, r)| r) else {
                    continue;
                };
                let kept = row
                    .pairs()
                    .map(|(c, e)| {
                        let upstream = EntityRef {
                            body: 0,
                            key: e.key,
                        };
                        sub.candidate_of(name, &upstream) == Some(c)
                    })
                    .collect();
                let tied = matches!(half.entry_of(name), Some(Entry::Tied(_)));
                out.push((tied, kept));
            }
        }
        out
    }

    #[test]
    fn a_split_carries_each_tie_candidates_number_tied_or_narrowed() {
        // Planes between the prongs separate the candidates, one per
        // half, and each half's table narrows the tie to the candidate
        // it holds, under its number; a plane clear of both keeps both
        // in one half, `Tied`.
        for (what, y, ny, together) in [
            ("between the prongs, +y", 2.0, 1.0, false),
            ("between the prongs, -y", 2.0, -1.0, false),
            ("clear of both prongs, +y", 3.5, 1.0, true),
            ("clear of both prongs, -y", 3.5, -1.0, true),
        ] {
            let rows = carried_ties(y, ny);
            if together {
                assert!(
                    rows.iter().any(|(tied, kept)| *tied && kept.len() == 2),
                    "{what}: the premise, a subtract tie one half keeps Tied: {rows:?}"
                );
            } else {
                assert!(
                    rows.iter().filter(|(_, kept)| kept.len() == 1).count() >= 2,
                    "{what}: the premise, a subtract tie each half narrows: {rows:?}"
                );
            }
            assert!(
                rows.iter().all(|(_, kept)| kept.iter().all(|k| *k)),
                "{what}: a carried candidate lost its number: {rows:?}"
            );
        }
    }
}

#[cfg(test)]
mod end_holder_rows {
    //! **Which of a joined edge's parts holds its end** ([`end_holder`]),
    //! on straight edges, whose ends are read as a spline's are.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{edge_ends, end_holder, vertex_point};
    use crate::names::emit::NamingError;
    use geom_core::{Band, Tol};
    use topo::{Body, EdgeKey, VertexKey};

    /// A brick from `lo` to `hi` along x, its edge on the x axis, and that
    /// edge's ends, the one at `lo` first.
    fn along_x(lo: f64, hi: f64) -> (Body<f64>, EdgeKey, [VertexKey; 2]) {
        let body =
            topo::test_support::brick::<f64>((lo, hi), (0.0, 1.0), (0.0, 1.0), Tol::witness());
        let on_axis = |v| {
            let p = vertex_point(&body, v);
            p.y.abs() < 1e-12 && p.z.abs() < 1e-12
        };
        let (edge, mut ends) = body
            .edges()
            .find_map(|(e, _)| {
                let (p, q) = edge_ends(&body, e);
                (on_axis(p) && on_axis(q)).then_some((e, [p, q]))
            })
            .expect("a brick has an edge on the axis");
        if vertex_point(&body, ends[0]).x > vertex_point(&body, ends[1]).x {
            ends.reverse();
        }
        (body, edge, ends)
    }

    /// The parts, by place, that hold the low and the high end of the edge
    /// from `whole.0` to `whole.1`.
    fn holders(whole: (f64, f64), parts: &[(f64, f64)]) -> [Result<usize, NamingError>; 2] {
        let (body, e, ends) = along_x(whole.0, whole.1);
        let parts: Vec<_> = parts.iter().map(|&(lo, hi)| along_x(lo, hi)).collect();
        let band = Band::linear(Tol::witness()).unwrap();
        ends.map(|v| {
            let set = parts.iter().enumerate().map(|(i, (b, r, _))| (i, b, *r));
            end_holder(&body, (v, e), set, band)
        })
    }

    #[test]
    fn an_end_is_held_by_the_part_that_ends_there_or_that_it_is_inside() {
        // Each part ends where the edge does.
        let [lo, hi] = holders((0.0, 5.0), &[(2.0, 5.0), (0.0, 2.0)]);
        assert_eq!((lo.unwrap(), hi.unwrap()), (1, 0));
        // The first part runs past the low end, which is inside it.
        let [lo, hi] = holders((1.0, 5.0), &[(0.0, 2.0), (2.0, 5.0)]);
        assert_eq!((lo.unwrap(), hi.unwrap()), (0, 1));
        // The middle part ends at joints alone, so it holds neither end.
        let [lo, hi] = holders((1.0, 9.0), &[(2.0, 5.0), (0.0, 2.0), (5.0, 9.0)]);
        assert_eq!((lo.unwrap(), hi.unwrap()), (1, 2));
    }

    #[test]
    fn an_edge_that_ends_inside_two_parts_is_refused() {
        for end in holders((1.0, 4.0), &[(0.0, 2.0), (2.0, 5.0)]) {
            assert!(
                matches!(end, Err(NamingError::CarrierUnplaced { .. })),
                "{end:?}"
            );
        }
    }
}

#[cfg(test)]
mod split_edge_lineage {
    //! **A split's edge chase crosses halves.** The clipped cylinder
    //! (`test_support::clipped_cylinder`) crosses its start rim arc
    //! twice: the arc's middle piece lies Above and its outer two
    //! Below, and one Below piece's `SplitEdge` record names the middle
    //! piece's key, which only the Above half holds.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{Side, chase_edge_to_table, chase_split_lineage};
    use crate::eval::{CancelToken, EvalOptions, PoseValue, ValuePayload};
    use crate::names::role::SplitHalf;
    use crate::names::table::{EntityKey, EntityRef};
    use crate::test_support::clipped_cylinder;
    use crate::test_support::evaluate;
    use geom_core::Tol;
    use topo::{Provenance, SplitPlane};

    #[test]
    fn a_twice_crossed_rim_arcs_pieces_chase_to_the_rim_across_halves() {
        let (doc, [ext, split]) = clipped_cylinder(Tol::witness());
        let ev = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        let value = ev.value(ext).expect("the extrude evaluates");
        let ValuePayload::Body(body) = &value.payload else {
            panic!("the extrude is one body");
        };
        // The plane the split verb reads, as the split binds it.
        let Some(crate::Node::Split { tool, .. }) = doc.node(split) else {
            panic!("the split is a split");
        };
        let Ok(PoseValue::Plane { normal, offset }) =
            crate::eval::bound_pose(&doc, &ev, crate::OperandSlot::Tool, *tool, Tol::witness())
        else {
            panic!("the tool is a plane");
        };
        let table = ev.table_at(ext).expect("the extrude's table");
        let out = topo::split(
            &topo::test_support::finished("the extrude", body.body().clone(), Tol::witness()),
            &SplitPlane {
                origin: PoseValue::plane_foot(normal, offset),
                normal,
            },
            Tol::witness(),
        )
        .expect("the plane splits the cylinder");
        let sides: Vec<Side<'_, f64>> = [
            (SplitHalf::Above, out.above.body()),
            (SplitHalf::Below, out.below.body()),
        ]
        .into_iter()
        .map(|(half, body)| Side {
            body: body.expect("material on both sides"),
            ix: half.output_body(),
            half,
        })
        .collect();
        let named = |k| {
            table
                .name_of(&EntityRef {
                    body: 0,
                    key: EntityKey::Edge(k),
                })
                .is_some()
        };
        let mut fresh = 0;
        let mut lost_within_its_half = 0;
        for s in &sides {
            for (e, _) in s.body.edges() {
                if named(e)
                    || !matches!(
                        s.body.edge_provenance_of(e),
                        Some(Provenance::SplitEdge { .. })
                    )
                {
                    continue;
                }
                fresh += 1;
                let root = chase_split_lineage(&sides, table, &out.naming.joined_lineage, e);
                assert!(
                    named(root),
                    "{:?} edge {e:?} chases to {root:?}, which the extrude never named",
                    s.half
                );
                let within =
                    chase_edge_to_table(s.body, table, &std::collections::BTreeMap::new(), e);
                if !named(within) {
                    lost_within_its_half += 1;
                }
            }
        }
        assert!(fresh >= 2, "the premise, fresh split pieces: {fresh}");
        assert!(
            lost_within_its_half >= 1,
            "the premise, a piece whose lineage leaves its own half"
        );
    }
}

#[cfg(test)]
mod wavy_loft {
    //! A loft through four squares whose x offsets alternate: its corner
    //! edges are NURBS curves, which a plane across them meets three
    //! times, the first and third crossings with one sense.
    //!
    //! A union puts a box's face across two such edges and names every
    //! crossing by its edge, its face and its sense, so those two tie
    //! ([`a_union_across_a_nurbs_edge_names_its_crossings_and_ties_two_of_one_sense`]).
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use crate::edit::DocEdit;
    use crate::eval::{BooleanValue, CancelToken, EvalOptions, ValuePayload};
    use crate::ident::DocumentId;
    use crate::names::emit::{edge_ends, ent, vertex_point};
    use crate::names::role::{RoleSeg, Sense};
    use crate::names::table::{EntityKey, Entry, NameTable};
    use crate::node::{Node, RecipeNodeId};
    use crate::program::{LoopProgram, ProfileProgram};
    use crate::test_support::evaluate;
    use crate::{Formula, ProfileDoc};
    use geom_core::Tol;
    use std::collections::BTreeSet;
    use topo::{Body, EdgeKey, FaceKey, VertexKey};

    fn ins(doc: ProfileDoc, node: crate::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
        let a = crate::apply(
            &doc,
            &DocEdit::InsertNode {
                node: Box::new(node),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("inserts");
        (a.doc, a.record.minted.expect("a node"))
    }

    /// The loft through 2 × 2 squares at z = 0, 1, 2, 3 whose x offsets
    /// alternate `−a, a, −a, a`, skinned at v-degree 2: its value.
    pub(super) fn wavy(a: f64) -> (RecipeNodeId, crate::eval::NodeValue<f64>, NameTable) {
        let (doc, loft) = wavy_doc(a);
        let ev = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        let value = ev.value(loft).expect("the loft evaluates").clone();
        let table = ev.table_at(loft).expect("the loft's table").clone();
        (loft, value, table)
    }

    /// [`wavy`]'s document and its loft node.
    fn wavy_doc(a: f64) -> (ProfileDoc, RecipeNodeId) {
        let mut doc = ProfileDoc::empty(DocumentId::derive("nurbs-crossings"), Tol::witness());
        let mut profiles = Vec::new();
        for dx in [-a, a, -a, a] {
            let square = [
                (dx - 1.0, -1.0),
                (dx + 1.0, -1.0),
                (dx + 1.0, 1.0),
                (dx - 1.0, 1.0),
            ];
            let (d, profile) = ins(
                doc,
                Node::Profile(ProfileProgram {
                    loops: vec![LoopProgram::polygon(square).expect("finite").into()],
                    ids: Vec::new(),
                    on: None,
                }),
            );
            doc = d;
            profiles.push(profile);
        }
        // Each later section stands `k` up the first's own z.
        let mut sections = profiles.into_iter();
        let first = sections.next().expect("four sections");
        let then = (1u32..)
            .zip(sections)
            .map(|(k, profile)| crate::node::LoftSection {
                id: None,
                profile: profile.into(),
                station: vec![crate::node::StationMove::Slide {
                    along: crate::node::Axis3::Z,
                    by: crate::test_support::len(f64::from(k)),
                }],
            })
            .collect();
        ins(
            doc,
            Node::Loft {
                first: first.into(),
                then,
                matching: crate::LoftMatch::InOrder,
                v_degree: Formula::count(2),
                first_id: None,
            },
        )
    }

    fn body_of(value: &crate::eval::NodeValue<f64>) -> &Body<f64> {
        let ValuePayload::Body(body) = &value.payload else {
            panic!("a body");
        };
        body.body()
    }

    fn carrier(body: &Body<f64>, e: EdgeKey) -> &geom::Curve3<f64> {
        super::certified_curve(body, e).carrier()
    }

    /// The parameters at which `e`'s carrier crosses the plane `x = c`
    /// its two ends straddle evenly, with the sign of `x − c` after each:
    /// test-side root finding.
    fn crossings_of(body: &Body<f64>, e: EdgeKey) -> Vec<(f64, bool)> {
        let carrier = carrier(body, e);
        let (t0, t1) = super::certified_curve(body, e).params();
        let c = (carrier.eval(t0).x + carrier.eval(t1).x) / 2.0;
        let f = |t: f64| carrier.eval(t).x - c;
        let n = 4096;
        let at = |k: usize| t0 + (t1 - t0) * k as f64 / n as f64;
        let mut roots = Vec::new();
        for k in 0..n {
            let (mut lo, mut hi) = (at(k), at(k + 1));
            if (f(lo) < 0.0) == (f(hi) < 0.0) {
                continue;
            }
            let rising = f(hi) > 0.0;
            for _ in 0..80 {
                let mid = (lo + hi) / 2.0;
                if (f(mid) > 0.0) == rising {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            roots.push(((lo + hi) / 2.0, rising));
        }
        roots
    }

    /// The one vertex of `body` at `p`.
    fn vertex_at(body: &Body<f64>, p: [f64; 3]) -> VertexKey {
        let p = geom_core::Point3::new(p[0], p[1], p[2]);
        let at: Vec<VertexKey> = body
            .vertices()
            .map(|(v, _)| v)
            .filter(|&v| (vertex_point(body, v) - p).norm() < 1e-6)
            .collect();
        let [v] = at.as_slice() else {
            panic!("one vertex at {p:?}: {at:?}");
        };
        *v
    }

    /// The one edge of `body` between `ends`.
    fn edge_between(body: &Body<f64>, ends: [VertexKey; 2]) -> EdgeKey {
        let on: Vec<EdgeKey> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| BTreeSet::from(<[_; 2]>::from(edge_ends(body, e))) == ends.into())
            .collect();
        let [e] = on.as_slice() else {
            panic!("one edge between {ends:?}: {on:?}");
        };
        *e
    }

    /// The two faces across `e`.
    fn sides(body: &Body<f64>, e: EdgeKey) -> BTreeSet<FaceKey> {
        let (f0, f1) = super::live_edge_sides(body, e, "a live edge of a body at rest");
        BTreeSet::from([f0, f1])
    }

    /// **Every crossing of a NURBS edge is named by its edge, its face and
    /// its sense, and two of one sense tie**: the wavy loft (`a = 0.3`)
    /// united through the recipe with a box over `x ∈ [1, 3]`,
    /// `z ∈ [−½, 3½]`, whose face `x = 1` crosses each of the loft's two
    /// corner edges at `x = dx + 1` three times.
    ///
    /// The truth is worked by hand. The degree-2 interpolant of
    /// `−a, a, −a, a` at even stations has its one inner knot at the
    /// middle, so with `z = 3(1 + s)/2` it is `dx = a(6s|s| − 5s)`, zero
    /// at `s = 0, ±5/6`: the crossings stand at `z = ¼, 1½, 2¾`. The loft
    /// holds 12, the box 48, and their common part, two metres across in
    /// `y` and `max(0, dx)` in `x`, holds `71a/36 = 71/120`.
    ///
    /// The first and third crossings of a corner tie, and with them what
    /// they alone tell apart: the two seam edges that join them across the
    /// wall, and the wall's two pieces left outside the box, each beside
    /// the box's one face. Nothing else ties.
    #[test]
    fn a_union_across_a_nurbs_edge_names_its_crossings_and_ties_two_of_one_sense() {
        let t = Tol::witness();
        let (doc, loft) = wavy_doc(0.3);
        let (doc, profile) = ins(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::polygon([(1.0, -3.0), (3.0, -3.0), (3.0, 3.0), (1.0, 3.0)])
                        .expect("finite")
                        .into(),
                ],
                ids: Vec::new(),
                on: None,
            }),
        );
        let (doc, block) = ins(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: crate::test_support::len(4.0),
                slide: crate::straight(),
            },
        );
        let (doc, copy) = crate::test_support::against(
            doc,
            loft,
            block,
            &crate::test_support::axes_at([0.0, 0.0, -0.5], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            Tol::witness(),
        );
        let (doc, union) = ins(
            doc,
            Node::Union {
                members: crate::Bodies::spelled(vec![
                    crate::BodyRead::plain(loft),
                    crate::BodyRead::plain(crate::Operand::output(copy, 0)),
                ]),
            },
        );
        let ev = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        let body = body_of(ev.value(loft).expect("the loft evaluates"));
        let near: Vec<EdgeKey> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (t0, t1) = super::certified_curve(body, e).params();
                let c = carrier(body, e);
                matches!(c, geom::Curve3::Nurbs(_))
                    && ((c.eval(t0).x + c.eval(t1).x) / 2.0 - 1.0).abs() < 1e-9
            })
            .collect();
        assert_eq!(near.len(), 2, "two corner edges straddle x = 1: {near:?}");
        for &e in &near {
            let senses: Vec<bool> = crossings_of(body, e).iter().map(|&(_, s)| s).collect();
            assert!(
                senses.len() == 3 && senses[0] == senses[2] && senses[0] != senses[1],
                "x = 1 crosses corner {e:?} three times, the first and third with one sense: \
                 {senses:?}"
            );
        }
        let value = ev
            .value(union)
            .unwrap_or_else(|| panic!("the union builds: {:?}", ev.node_error(union)));
        let ValuePayload::Boolean(BooleanValue::Body { body: held, .. }) = &value.payload else {
            panic!("the union is a body");
        };
        let read = topo::mass_properties(
            &*held.holding().finished(t).expect("a finished body"),
            t,
            topo::test_support::pinned_resolution(t),
        )
        .expect("the union measures");
        let measured = read.enclosure;
        println!(
            "the union: V = {} ± {:e}, {:?}",
            measured.volume, measured.volume_pad, read.stop
        );
        // At the least ε the kernel's fixed work ends before the resolution.
        let (guard, stop) = match t.eps() {
            1e-6 => (1.7e-2, topo::Stop::Met),
            1e-9 => (7.9e-5, topo::Stop::Met),
            _ => (3.4e-7, topo::Stop::Wall),
        };
        assert_eq!(read.stop, stop, "why the measure stopped");
        topo::test_support::assert_volume_near(
            "the union",
            measured.volume,
            measured.volume_pad,
            12.0 + 48.0 - 71.0 / 120.0,
            1e-9,
        );
        // Four times the half-width measured at each ε.
        assert!(
            measured.volume_pad <= guard,
            "the volume's half-width {:e} is past its guard {guard:e}",
            measured.volume_pad
        );

        let table = ev.table_at(union).expect("the union's table");
        let loft_table = ev.table_at(loft).expect("the loft's table");
        let joined = held.body();
        // The box's face `x = 1`, by the extrude's own name for it.
        let block_body = body_of(ev.value(block).expect("the extrude evaluates"));
        let face = block_body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (a, b) = edge_ends(block_body, e);
                [a, b]
                    .iter()
                    .all(|&v| (vertex_point(block_body, v).x - 1.0).abs() < 1e-9)
            })
            .map(|e| sides(block_body, e))
            .reduce(|a, b| &a & &b)
            .expect("the box has edges on x = 1");
        assert_eq!(face.len(), 1, "one face holds every edge on x = 1");
        let face = ev
            .table_at(block)
            .expect("the extrude's table")
            .name_of(&ent(0, EntityKey::Face(*face.first().unwrap())))
            .expect("the box's face is named");

        let mut ties = BTreeSet::new();
        let mut outer = Vec::new();
        for &e in &near {
            let corner = loft_table
                .name_of(&ent(0, EntityKey::Edge(e)))
                .expect("the corner is named");
            let start = vertex_point(body, edge_ends(body, e).0);
            let c = carrier(body, e);
            let (t0, t1) = super::certified_curve(body, e).params();
            let along = (start - c.eval(t0)).norm() < (start - c.eval(t1)).norm();
            let mut at: Vec<(f64, bool)> = crossings_of(body, e)
                .into_iter()
                .map(|(t, rising)| (c.eval(t).z, rising))
                .collect();
            at.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut named = Vec::new();
            for ((z, rising), want_z) in at.into_iter().zip([0.25, 1.5, 2.75]) {
                assert!(
                    (z - want_z).abs() < 1e-9,
                    "the corner's carrier crosses x = 1 at z = {want_z}: {z}"
                );
                let v = vertex_at(joined, [1.0, start.y, want_z]);
                let name = table
                    .name_of(&ent(0, EntityKey::Vertex(v)))
                    .expect("the crossing is named");
                let sense = if rising == along {
                    Sense::Enters
                } else {
                    Sense::Leaves
                };
                let [
                    RoleSeg::Crossing {
                        edge,
                        face: across,
                        sense: read,
                    },
                ] = name.path.as_slice()
                else {
                    panic!("the vertex at z = {want_z} is a crossing: {name:?}");
                };
                assert!(
                    matches!(edge.path.as_slice(), [RoleSeg::From { of, .. }] if **of == *corner),
                    "the crossing at z = {want_z} cites the loft's corner {corner:?}: {edge:?}"
                );
                assert!(
                    matches!(across.path.as_slice(), [RoleSeg::From { of, .. }] if **of == *face),
                    "the crossing at z = {want_z} cites the box's face {face:?}: {across:?}"
                );
                assert_eq!(*read, sense, "the corner's sense at z = {want_z}");
                named.push((v, name));
            }
            let [(first, a), (mid, m), (third, b)] = named.as_slice() else {
                panic!("three crossings: {named:?}");
            };
            assert_eq!(a, b, "the crossings of one sense have one name");
            assert_eq!(
                table.lookup(m),
                Some(&Entry::Unique(ent(0, EntityKey::Vertex(*mid)))),
                "the middle crossing is alone in its sense"
            );
            ties.insert(BTreeSet::from(
                [first, third].map(|&v| EntityKey::Vertex(v)),
            ));
            outer.push([*first, *third]);
        }
        let [[a1, a3], [b1, b3]] = outer.as_slice() else {
            panic!("two corners: {outer:?}");
        };
        let seams = [[*a1, *b1], [*a3, *b3]].map(|ends| edge_between(joined, ends));
        ties.insert(seams.map(EntityKey::Edge).into());
        ties.insert(
            (&sides(joined, seams[0]) ^ &sides(joined, seams[1]))
                .into_iter()
                .map(EntityKey::Face)
                .collect(),
        );
        let tied: BTreeSet<BTreeSet<EntityKey>> = table
            .iter()
            .filter(|(_, entry)| matches!(entry, Entry::Tied(_)))
            .map(|(_, entry)| entry.entities().iter().map(|e| e.key).collect())
            .collect();
        assert_eq!(tied, ties, "what ties, and nothing else");
    }
}

#[cfg(test)]
mod edge_pieces_of_one_line_tie {
    //! **Pieces of two parents on one line with one pair of ends are
    //! N4's tie** (N2, *Edge pieces*), as two pieces of one parent are:
    //! both are spelled on the line, so their names are one name. A rod
    //! cut flat leaves its top rim two half circles between the same two
    //! vertices; named as pieces of two parent edges that lie on one
    //! line, they mint one tied row rather than a duplicate.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{EdgePieces, Lone, name_edge_pieces};
    use crate::ProfileDoc;
    use crate::edit::DocEdit;
    use crate::eval::{BooleanValue, CancelToken, EvalOptions, ValuePayload};
    use crate::ident::DocumentId;
    use crate::names::defer::TieRows;
    use crate::names::role::{EntityKind, NameRef, Qualifier, RoleSeg, StableName};
    use crate::names::table::{Entry, NameTable};
    use crate::node::{Node, RecipeNodeId};
    use crate::program::{LoopProgram, ProfileProgram};
    use crate::test_support::evaluate;
    use crate::test_support::len;
    use geom_core::Tol;

    fn ins(doc: ProfileDoc, node: crate::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
        let a = crate::apply(
            &doc,
            &DocEdit::InsertNode {
                node: Box::new(node),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("inserts");
        (a.doc, a.record.minted.expect("a node"))
    }

    fn extrude(
        doc: ProfileDoc,
        dz: f64,
        loop_: LoopProgram<crate::Formula>,
    ) -> (ProfileDoc, RecipeNodeId) {
        let (doc, profile) = ins(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![loop_.into()],
                ids: Vec::new(),
                on: None,
            }),
        );
        ins(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(dz),
                slide: crate::straight(),
            },
        )
    }

    /// `tool` cut from `from`, standing `z0` up `from`'s own z.
    fn cut(
        doc: ProfileDoc,
        from: RecipeNodeId,
        tool: RecipeNodeId,
        z0: f64,
    ) -> (ProfileDoc, RecipeNodeId) {
        let (doc, copy) = crate::test_support::against(
            doc,
            from,
            tool,
            &crate::test_support::axes_at([0.0, 0.0, z0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            Tol::witness(),
        );
        ins(
            doc,
            Node::Subtract {
                from: from.into(),
                tool: crate::BodyRead::plain(crate::Operand::output(copy, 0)).into(),
            },
        )
    }

    #[test]
    fn pieces_of_two_parents_with_one_pair_of_ends_tie() {
        let doc = ProfileDoc::empty(DocumentId::derive("edge-pieces-one-line"), Tol::witness());
        let (doc, rod) = extrude(
            doc,
            1.5,
            LoopProgram::circle_split(0.0, 0.0, 1.0, 2, 0.0).unwrap(),
        );
        let (doc, top) = extrude(
            doc,
            1.0,
            LoopProgram::polygon([(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)])
                .expect("finite"),
        );
        let (doc, cut) = cut(doc, rod, top, 1.0);
        let ev = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        let value = ev.value(cut).expect("the cut evaluates");
        let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &value.payload else {
            panic!("a body");
        };
        // The two half circles of the top rim, and a table holding only
        // the vertex rows, where their pieces are minted.
        let top_rim: Vec<topo::EdgeKey> = body
            .body()
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (v0, v1) = super::edge_ends(body.body(), e);
                let z = |v| super::vertex_point(body.body(), v).z;
                v0 != v1 && (z(v0) - 1.0).abs() < 1e-9 && (z(v1) - 1.0).abs() < 1e-9
            })
            .collect();
        assert_eq!(top_rim.len(), 2, "the rim is two half circles: {top_rim:?}");
        let ends = |e| {
            let (v0, v1) = super::edge_ends(body.body(), e);
            let mut vs = [v0, v1];
            vs.sort();
            vs
        };
        assert_eq!(
            ends(top_rim[0]),
            ends(top_rim[1]),
            "between the same two vertices"
        );
        let mut t = NameTable::new();
        for (name, entry) in ev.table_at(cut).expect("the cut's table").iter() {
            if let (EntityKind::Vertex, Entry::Unique(e)) = (name.kind, entry) {
                t.insert(name.clone(), *e).unwrap();
            }
        }
        // Two parent edges on one line `X`: `X` with two different
        // piece qualifiers, each wrapped as an operand's edge.
        let x = StableName {
            kind: EntityKind::Edge,
            node: rod,
            path: vec![RoleSeg::OutputBody],
        };
        let parent = |marker: StableName| {
            let mut p = x.clone();
            p.path
                .push(RoleSeg::Fragment(Qualifier::Ends(vec![marker])));
            StableName {
                kind: EntityKind::Edge,
                node: cut,
                path: vec![RoleSeg::From {
                    read: crate::names::FOLD_A,
                    of: NameRef::new(p),
                }],
            }
        };
        let (p1, p2) = (
            parent(x.clone()),
            parent(StableName {
                kind: EntityKind::Vertex,
                node: rod,
                path: vec![RoleSeg::OutputBody],
            }),
        );
        let mut pieces = EdgePieces::default();
        let mut tie = TieRows::default();
        for (base, e) in [(&p1, top_rim[0]), (&p2, top_rim[1])] {
            name_edge_pieces(
                &mut pieces,
                &t,
                false,
                &NameRef::new(base.clone()),
                (body.body(), 0),
                &[e],
                Lone::Piece,
            );
        }
        pieces.mint(&mut t, &mut tie).unwrap();
        tie.flush(&mut t).unwrap();
        let rows: Vec<&Entry> = t
            .iter()
            .filter(|(n, _)| n.kind == EntityKind::Edge)
            .map(|(_, e)| e)
            .collect();
        assert!(
            matches!(rows.as_slice(), [Entry::Tied(es)] if es.len() == 2),
            "one tied row of the two pieces: {rows:?}"
        );
    }
}

#[cfg(test)]
mod track_cover {
    //! **The flush rule along a curved carrier** ([`Track::cover_as`]).
    //! A closed edge's vertex is conventional and has no identity of
    //! its own (`docs/DESIGN.md`, maximal edges), so the same circle
    //! with its vertex anywhere, its candidates in either order, reads
    //! the same cover.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use topo::construction::Construct;

    use std::f64::consts::TAU;

    use geom_core::{Band, Point3, Tol, Vec3};
    use topo::Body;

    use super::{CarrierArc, Cover, Track};
    use crate::names::discriminate::NameRead;

    fn circle() -> geom::Curve3<f64> {
        geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )
    }

    /// A body whose one edge is `circle()` from `t0` to `t1`: closed
    /// (`t1 = t0 + τ`, one vertex at `t0`) or an arc between two.
    fn track(t0: f64, t1: f64) -> Track<f64> {
        let tol = Tol::witness();
        let c = circle();
        let mut body = Body::<f64>::new();
        let born = body.mvfs(c.eval(t0), geom_brep::FaceSense::ALONG).unwrap();
        let spec =
            geom_brep::EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(c.clone()), t0, t1)
                .unwrap();
        let e = if (t1 - t0 - TAU).abs() < 1e-12 {
            let made = body
                .mef(
                    topo::construction::MefSite::Lone {
                        r#loop: born.r#loop,
                    },
                    spec,
                    topo::construction::FaceSurface::Inherit,
                    tol,
                )
                .unwrap();
            made.edge
        } else {
            body.mev(
                topo::construction::MevSite::Lone {
                    r#loop: born.r#loop,
                },
                c.eval(t1),
                spec,
                tol,
            )
            .unwrap()
            .edge
        };
        Track::of_edge(&body, e).unwrap()
    }

    fn arc(t0: f64, t1: f64) -> CarrierArc<f64> {
        let c = circle();
        CarrierArc {
            p0: c.eval(t0),
            mid: c.eval(0.5 * (t0 + t1)),
            p1: c.eval(t1),
            closed: (t1 - t0 - TAU).abs() < 1e-12,
        }
    }

    fn read(t: &Track<f64>, arcs: Vec<(u8, CarrierArc<f64>)>) -> (Vec<u8>, Vec<u8>, bool) {
        let band = Band::linear(Tol::witness()).unwrap();
        let Cover {
            mut within,
            mut along,
            covered,
        } = t.cover_as(arcs, NameRead::OnMemberEdge, band).unwrap();
        within.sort_unstable();
        along.sort_unstable();
        (within, along, covered)
    }

    /// Two arcs meeting at 1 and 4 that close the circle, one arc off
    /// it on a larger one, and the closed circle itself: read from
    /// three vertex positions (inside each arc, and at their joint),
    /// both orders.
    #[test]
    fn a_closed_edge_reads_alike_wherever_its_vertex_sits() {
        let off = CarrierArc {
            p0: Point3::new(2.0, 0.0, 0.0),
            mid: Point3::new(0.0, 2.0, 0.0),
            p1: Point3::new(-2.0, 0.0, 0.0),
            closed: false,
        };
        for vertex in [2.0, 5.5, 1.0, 4.0] {
            let t = track(vertex, vertex + TAU);
            let forward = vec![
                (0, arc(1.0, 4.0)),
                (1, arc(4.0, 1.0 + TAU)),
                (2, off.clone()),
            ];
            let backward = vec![
                (2, off.clone()),
                (1, arc(4.0, 1.0 + TAU)),
                (0, arc(1.0, 4.0)),
            ];
            for arcs in [forward, backward] {
                assert_eq!(
                    read(&t, arcs),
                    (vec![], vec![0, 1], true),
                    "vertex at {vertex}"
                );
            }
            assert_eq!(read(&t, vec![(0, arc(1.0, 4.0))]), (vec![], vec![0], false));
            assert_eq!(
                read(&t, vec![(0, arc(1.0, 4.0)), (3, arc(0.0, TAU))]),
                (vec![3], vec![0], true),
                "a closed edge lies within the closed rim alone"
            );
        }
    }

    /// An open arc lies within an arc that holds it, whichever way that
    /// arc runs, also across the carrier's parameter seam.
    #[test]
    fn an_open_arc_lies_within_the_arc_that_holds_it() {
        let t = track(5.0, 7.0);
        assert_eq!(read(&t, vec![(0, arc(4.0, 7.5))]), (vec![0], vec![], true));
        assert_eq!(read(&t, vec![(0, arc(7.5, 4.0))]), (vec![0], vec![], true));
        assert_eq!(
            read(&t, vec![(0, arc(4.0, 6.0)), (1, arc(6.0, 8.0))]),
            (vec![], vec![0, 1], true)
        );
        assert_eq!(read(&t, vec![(0, arc(2.0, 3.0))]), (vec![], vec![], false));
    }

    /// `arcs` along the unit circle from `t0` to `t1`, at `Interval`, each
    /// point known to within `half`: the cover, and the readings left open.
    fn read_over_a_box(
        (t0, t1): (f64, f64),
        arcs: Vec<(u8, CarrierArc<f64>)>,
        half: f64,
    ) -> (Vec<u8>, Vec<u8>, bool, usize) {
        use geom_core::Interval;
        let k = |x: f64| Interval::from_bounds(x, x);
        let wide = |p: Point3<f64>| {
            let w = |x: f64| Interval::from_bounds(x - half, x + half);
            Point3::new(w(p.x), w(p.y), w(p.z))
        };
        let carrier = geom::Curve3::circle(
            Point3::new(k(0.0), k(0.0), k(0.0)),
            Vec3::unit_z(),
            geom_core::Size::fixture(k(1.0)),
            Vec3::unit_x(),
        );
        let t = Track {
            edge: topo::EdgeKey::default(),
            rate: geom::carrier_speed::speed_sup(&carrier),
            carrier,
            t0: k(t0),
            mid: k(0.5 * (t0 + t1)),
            len: k(t1 - t0),
            period: Some(k(TAU)),
            closed: false,
        };
        let arcs = arcs.into_iter().map(|(name, a)| {
            let arc = CarrierArc {
                p0: wide(a.p0),
                mid: wide(a.mid),
                p1: wide(a.p1),
                closed: a.closed,
            };
            (name, arc)
        });
        let band = Band::linear(Tol::witness()).unwrap();
        let record = geom_core::k_stats::Bracket::open();
        let got = t.cover_as(arcs, NameRead::OnMemberEdge, band);
        let open = record.finish().escalations.len();
        let cover = got.expect("every reading decides");
        (cover.within, cover.along, cover.covered, open)
    }

    /// **A closed edge's way is not read over a box**: an arc lies within
    /// the whole circle it is on, with nothing left open, wherever the
    /// circle's vertex sits. A whole circle that is not the arc's own holds
    /// none of it, and an open arc is read as before.
    #[test]
    fn a_closed_edge_over_a_box_leaves_its_way_unasked() {
        let half = 0.1 * Tol::witness().eps();
        for vertex in [2.0, 0.3, 5.5] {
            assert_eq!(
                read_over_a_box((1.0, 2.5), vec![(0, arc(vertex, vertex + TAU))], half),
                (vec![0], vec![], true, 0),
                "vertex at {vertex}"
            );
        }
        let off = CarrierArc {
            p0: Point3::new(2.0, 0.0, 0.0),
            mid: Point3::new(-2.0, 0.0, 0.0),
            p1: Point3::new(2.0, 0.0, 0.0),
            closed: true,
        };
        let open = vec![
            (0, off),
            (1, arc(0.5, 3.0)),
            (2, arc(3.5, 2.0)),
            (3, arc(4.0, 5.0)),
        ];
        assert_eq!(
            read_over_a_box((1.0, 2.5), open, half),
            (vec![1], vec![2], true, 0)
        );
    }
}

/// **The boolean's rows at a vertex read twice name the result**: a
/// pyramid standing on its apex at a point of a plate's top that another
/// body's own contact holds, beside pyramids standing there, voids
/// hanging from it, islands in the voids and voids in the pyramids, or
/// two pyramids united at their apexes there, in every op and both
/// orders at every pose, name through [`name_boolean`] with no
/// refusal. `crates/topo/tests/a_vertex_read_again_classes_every_edge.rs`
/// reads the same scenes' rows against their germs.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod touch_reread_rows {
    use super::{OperandCtx, name_boolean};
    use crate::names::emit::{ent, name1};
    use crate::names::role::{CapEnd, EntityKind, RoleSeg};
    use crate::names::table::{EntityKey, EntityRef, Entry, NameTable};
    use crate::names::{PieceRole, PieceRun, ProfileEdgeRef, ProfileVertexRef};
    use crate::node::{RecipeNodeId, StepId};
    use geom_core::Tol;
    use topo::test_support::meeting::{
        PLATE, Pose, along_lying_ray, apex_pyramid, bearing, corners, lying, mix, near_flat, nest,
        nest_polygon, posed_box, poses,
    };
    use topo::{AtRestBody, BooleanResult, VertexKey, intersect, subtract, union};

    fn t() -> Tol {
        Tol::witness()
    }

    fn built(r: Result<BooleanResult<f64>, topo::BooleanError>) -> AtRestBody<f64> {
        match r {
            Ok(BooleanResult::Body(r)) => r.body,
            other => panic!("{:?}", other.map(|_| ())),
        }
    }

    /// A name for every entity of `body`, each its own: the rows read
    /// operand edges by name, not by role.
    fn table(body: &AtRestBody<f64>, node: RecipeNodeId) -> NameTable {
        let piece = |k: usize| ProfileEdgeRef::Piece {
            step: StepId::new(0, k as u64),
            role: PieceRole::Leg,
            member: Vec::new(),
        };
        let at = |k: usize| ProfileVertexRef::Piece {
            step: StepId::new(0, k as u64),
            role: PieceRole::Leg,
            member: Vec::new(),
        };
        let mut t = NameTable::new();
        t.insert(
            name1(EntityKind::Body, node, RoleSeg::OutputBody),
            ent(0, EntityKey::Body),
        )
        .unwrap();
        for (k, (f, _)) in body.faces().enumerate() {
            let name = name1(
                EntityKind::Face,
                node,
                RoleSeg::Lateral(PieceRun::one(piece(k))),
            );
            t.insert(name, ent(0, EntityKey::Face(f))).unwrap();
        }
        for (k, (e, _)) in body.edges().enumerate() {
            let name = name1(EntityKind::Edge, node, RoleSeg::LateralEdge(at(k)));
            t.insert(name, ent(0, EntityKey::Edge(e))).unwrap();
        }
        for (k, (v, _)) in body.vertices().enumerate() {
            let name = name1(
                EntityKind::Vertex,
                node,
                RoleSeg::CapVertex(CapEnd::End, at(k)),
            );
            t.insert(name, ent(0, EntityKey::Vertex(v))).unwrap();
        }
        t
    }

    /// What naming the ops of one scene found.
    #[derive(Default)]
    struct Named {
        /// Ops that built.
        built: usize,
        /// Operand corners named as fragments (several result vertices).
        fragmented: usize,
        /// Result vertices named as a set of one operand's corners.
        sets: usize,
        /// Corner names, bare or fragment, that tie.
        tied_corners: usize,
    }

    /// Names every op on `(x, y)` in both orders.
    fn names(label: &str, x: &AtRestBody<f64>, y: &AtRestBody<f64>, pose: &Pose) -> Named {
        use crate::names::role::Qualifier;
        use crate::names::table::Entry;
        use std::collections::BTreeSet;
        let (xn, yn) = (RecipeNodeId::new(0, 1), RecipeNodeId::new(0, 2));
        let (xt, yt) = (table(x, xn), table(y, yn));
        let mut named = Named::default();
        use topo::BooleanOp::{Intersect, Subtract, Union};
        for (what, (a, an, at), (b, bn, bt), r, op) in [
            (
                "x − y",
                (x, xn, &xt),
                (y, yn, &yt),
                subtract(x, y, t()),
                Subtract,
            ),
            (
                "y − x",
                (y, yn, &yt),
                (x, xn, &xt),
                subtract(y, x, t()),
                Subtract,
            ),
            ("x ∪ y", (x, xn, &xt), (y, yn, &yt), union(x, y, t()), Union),
            ("y ∪ x", (y, yn, &yt), (x, xn, &xt), union(y, x, t()), Union),
            (
                "x ∩ y",
                (x, xn, &xt),
                (y, yn, &yt),
                intersect(x, y, t()),
                Intersect,
            ),
            (
                "y ∩ x",
                (y, yn, &yt),
                (x, xn, &xt),
                intersect(y, x, t()),
                Intersect,
            ),
        ] {
            let Ok(BooleanResult::Body(r)) = r else {
                continue;
            };
            let a = OperandCtx {
                node: an,
                seat: crate::names::Seat::From(crate::names::FOLD_A),
                table: at,
                body: a,
            };
            let b = OperandCtx {
                node: bn,
                seat: crate::names::Seat::From(crate::names::FOLD_B),
                table: bt,
                body: b,
            };
            let table = match name_boolean(
                RecipeNodeId::new(0, 9),
                op,
                &r.body,
                &r.naming,
                &r.holdings,
                &r.lost,
                &a,
                &b,
                t(),
            ) {
                Ok(e) => e.table,
                Err(e) => panic!("{label}, {}, {what}: names, got {e:?}", pose.label),
            };
            named.built += 1;
            let mut fragmented = BTreeSet::new();
            for (n, e) in table.iter().filter(|(n, _)| n.kind == EntityKind::Vertex) {
                let corner = match n.path.as_slice() {
                    [c @ RoleSeg::From { .. }] => c,
                    [c @ RoleSeg::Merged(_)] => {
                        named.sets += 1;
                        c
                    }
                    [
                        c @ (RoleSeg::From { .. } | RoleSeg::Merged(_)),
                        RoleSeg::Fragment(Qualifier::Borders(_)),
                    ] => {
                        fragmented.insert(c.clone());
                        c
                    }
                    _ => continue,
                };
                if matches!(e, Entry::Tied(_)) {
                    eprintln!("{label}, {}, {what}: {corner:?} ties", pose.label);
                    named.tied_corners += 1;
                }
            }
            named.fragmented += fragmented.len();
        }
        named
    }

    /// **A corner the result holds as several vertices is a fragment
    /// of it at each** (N2): "over a void in the bare arch", `x − y` at
    /// rest, leaves `x`'s apex at the plate's top as two result
    /// vertices, each a null copy of it, and each is `x`'s corner +
    /// `Fragment(Borders)` over the walls of `y` that divide the corner
    /// there, the two sets apart.
    #[test]
    fn a_corner_held_as_several_result_vertices_is_a_fragment_at_each() {
        use crate::names::role::Qualifier;
        use crate::names::table::Entry;
        let pose = &poses()[0];
        let p = |b: [[f64; 3]; 3]| apex_pyramid(&b, pose, t());
        let arch_base = corners(60.0, 0.5, 0.4);
        let bare_hollow = built(subtract(&p(arch_base), &p(nest(arch_base, 0.7)), t()));
        let over = p(corners(50.0, 0.7, 0.5));
        let (xn, yn) = (RecipeNodeId::new(0, 1), RecipeNodeId::new(0, 2));
        let (xt, yt) = (table(&over, xn), table(&bare_hollow, yn));
        let Ok(BooleanResult::Body(r)) = subtract(&over, &bare_hollow, t()) else {
            panic!("x − y builds");
        };
        let a = OperandCtx {
            node: xn,
            seat: crate::names::Seat::From(crate::names::FOLD_A),
            table: &xt,
            body: &over,
        };
        let b = OperandCtx {
            node: yn,
            seat: crate::names::Seat::From(crate::names::FOLD_B),
            table: &yt,
            body: &bare_hollow,
        };
        let named = name_boolean(
            RecipeNodeId::new(0, 9),
            topo::BooleanOp::Subtract,
            &r.body,
            &r.naming,
            &r.holdings,
            &r.lost,
            &a,
            &b,
            t(),
        )
        .expect("x − y names");
        let ties: Vec<&crate::names::StableName> = named
            .table
            .iter()
            .filter(|(n, e)| n.kind == EntityKind::Vertex && matches!(e, Entry::Tied(_)))
            .map(|(n, _)| n)
            .collect();
        assert!(ties.is_empty(), "no vertex name ties: {ties:?}");
        let corner_of_x = |seg: &RoleSeg| {
            matches!(seg, RoleSeg::From { read, of }
                if *read == crate::names::FOLD_A
                    && matches!(of.path.as_slice(), [RoleSeg::CapVertex(..)]))
        };
        let fragments: Vec<(&RoleSeg, &Vec<crate::names::StableName>)> = named
            .table
            .iter()
            .filter(|(n, _)| n.kind == EntityKind::Vertex)
            .filter_map(|(n, _)| match n.path.as_slice() {
                [corner, RoleSeg::Fragment(Qualifier::Borders(walls))] if corner_of_x(corner) => {
                    Some((corner, walls))
                }
                _ => None,
            })
            .collect();
        let [(corner, one), (also, other)] = fragments.as_slice() else {
            panic!("two fragments of x's corner: {fragments:?}");
        };
        assert_eq!(corner, also, "both fragments are of one corner");
        assert_ne!(one, other, "the two copies' walls tell them apart");
        for walls in [one, other] {
            assert!(
                !walls.is_empty()
                    && walls.iter().all(|w| w.kind == EntityKind::Face
                        && matches!(w.path.as_slice(), [RoleSeg::From { read, of }]
                            if *read == crate::names::FOLD_B && of.node == yn)),
                "each copy's walls are y's faces as the boolean carries them in: {walls:?}"
            );
        }
        let bare = named
            .table
            .iter()
            .any(|(n, _)| n.kind == EntityKind::Vertex && n.path == [(*corner).clone()]);
        assert!(!bare, "a corner held as several vertices has no bare name");
    }

    /// [`table`], with the vertices `tied` one tied row, under the
    /// first one's name.
    fn table_tying(body: &AtRestBody<f64>, node: RecipeNodeId, tied: [VertexKey; 2]) -> NameTable {
        let plain = table(body, node);
        let at = tied.map(|v| ent(0, EntityKey::Vertex(v)));
        let name = plain
            .name_of(&at[0])
            .expect("a tied vertex is named")
            .clone();
        let mut t = NameTable::new();
        for (n, e) in plain.iter() {
            let Entry::Unique(r) = e else {
                unreachable!("`table` names every entity apart")
            };
            if !at.contains(r) {
                t.insert(n.clone(), *r).unwrap();
            }
        }
        t.insert_tied(name, at.to_vec()).unwrap();
        t
    }

    /// The scene of
    /// [`a_corner_held_as_several_result_vertices_is_a_fragment_at_each`]:
    /// `x`, `y`, and `x − y`.
    fn over_a_void() -> (AtRestBody<f64>, AtRestBody<f64>, topo::BooleanBody<f64>) {
        let pose = &poses()[0];
        let p = |b: [[f64; 3]; 3]| apex_pyramid(&b, pose, t());
        let arch_base = corners(60.0, 0.5, 0.4);
        let bare_hollow = built(subtract(&p(arch_base), &p(nest(arch_base, 0.7)), t()));
        let over = p(corners(50.0, 0.7, 0.5));
        let Ok(BooleanResult::Body(r)) = subtract(&over, &bare_hollow, t()) else {
            panic!("x − y builds");
        };
        (over, bare_hollow, r)
    }

    /// `x − y` of [`over_a_void`] named with `xt` as `x`'s table.
    fn name_over_a_void(
        (x, y, r): &(AtRestBody<f64>, AtRestBody<f64>, topo::BooleanBody<f64>),
        xt: &NameTable,
    ) -> Result<std::sync::Arc<NameTable>, crate::names::NamingError> {
        let yt = table(y, RecipeNodeId::new(0, 2));
        let a = OperandCtx {
            node: RecipeNodeId::new(0, 1),
            seat: crate::names::Seat::From(crate::names::FOLD_A),
            table: xt,
            body: x,
        };
        let b = OperandCtx {
            node: RecipeNodeId::new(0, 2),
            seat: crate::names::Seat::From(crate::names::FOLD_B),
            table: &yt,
            body: y,
        };
        let op = topo::BooleanOp::Subtract;
        Ok(name_boolean(
            RecipeNodeId::new(0, 9),
            op,
            &r.body,
            &r.naming,
            &r.holdings,
            &r.lost,
            &a,
            &b,
            t(),
        )?
        .table)
    }

    /// **Each candidate of a tied corner is a corner of its own** (N4,
    /// "A tie's candidates keep their identity"): in `x − y` of
    /// [`over_a_void`], `x`'s apex is held as two vertices and other
    /// corners of `x` as one each. With two whole corners tied in `x`'s
    /// table, at two points, the result ties them under the bare name.
    /// With the apex tied to a whole corner, the apex's copies are the
    /// fragments they are untied, each `Fragment(Borders)`, and the whole
    /// corner stays under the bare name, narrowed to it.
    #[test]
    fn a_tied_corners_candidates_are_named_apart_wherever_they_lie() {
        use crate::names::role::Qualifier;
        let scene = over_a_void();
        let x = &scene.0;
        let xn = RecipeNodeId::new(0, 1);
        let plain = name_over_a_void(&scene, &table(x, xn)).expect("x − y names");
        let xt = table(x, xn);
        // `x`'s vertex under the name `of`, and the corners of `x` the
        // plain naming holds whole (one result vertex) or as fragments.
        let vertex_of = |of: &crate::names::StableName| match xt.lookup(of) {
            Some(Entry::Unique(r)) => match r.key {
                EntityKey::Vertex(v) => v,
                other => panic!("{of:?} names {other:?}"),
            },
            other => panic!("{of:?}: {other:?}"),
        };
        let mut whole = Vec::new();
        let mut apex_copies: Vec<(Vec<crate::names::StableName>, Entry)> = Vec::new();
        let mut apex = None;
        for (n, e) in plain.iter().filter(|(n, _)| n.kind == EntityKind::Vertex) {
            match n.path.as_slice() {
                [RoleSeg::From { read, of }] if *read == crate::names::FOLD_A => {
                    whole.push((vertex_of(of), e.clone()));
                }
                [
                    RoleSeg::From { read, of },
                    RoleSeg::Fragment(Qualifier::Borders(walls)),
                ] if *read == crate::names::FOLD_A => {
                    apex = Some(vertex_of(of));
                    apex_copies.push((walls.clone(), e.clone()));
                }
                _ => {}
            }
        }
        let apex = apex.expect("x's apex is held as several vertices");
        assert_eq!(apex_copies.len(), 2, "the apex's copies: {apex_copies:?}");
        let [(w0, e0), (w1, _), ..] = whole.as_slice() else {
            panic!("two of x's corners are held whole: {whole:?}");
        };
        let at = |v: VertexKey| {
            let p = crate::names::emit::vertex_point(x, v);
            [p.x, p.y, p.z]
        };
        assert_ne!(at(*w0), at(*w1), "the whole corners lie apart");
        // The tied name, as the result carries it in.
        let carried = |t: &NameTable| {
            let of = t.name_of(&ent(0, EntityKey::Vertex(*w0))).unwrap().clone();
            name1(
                EntityKind::Vertex,
                RecipeNodeId::new(0, 9),
                RoleSeg::From {
                    read: crate::names::FOLD_A,
                    of: of.into(),
                },
            )
        };
        let rows_under = |t: &NameTable, base: &crate::names::StableName| {
            t.iter()
                .filter(|(n, _)| {
                    n.kind == EntityKind::Vertex && n.path.first() == base.path.first()
                })
                .map(|(n, e)| (n.clone(), e.clone()))
                .collect::<Vec<_>>()
        };

        // Both candidates whole: one tied row, the two whole vertices.
        let both = table_tying(x, xn, [*w0, *w1]);
        let named = name_over_a_void(&scene, &both).expect("two whole candidates name");
        let base = carried(&both);
        let rows = rows_under(&named, &base);
        let [(n, Entry::Tied(es))] = rows.as_slice() else {
            panic!("the whole candidates tie under the bare name: {rows:?}");
        };
        assert_eq!(*n, base, "the bare name");
        let held: Vec<EntityRef> = [w0, w1]
            .iter()
            .map(
                |&&w| match &whole.iter().find(|(v, _)| *v == w).unwrap().1 {
                    Entry::Unique(r) => *r,
                    other => panic!("{other:?}"),
                },
            )
            .collect();
        let mut es = es.clone();
        es.sort();
        let mut held_sorted = held.clone();
        held_sorted.sort();
        assert_eq!(es, held_sorted, "the tie holds the two whole vertices");

        // One candidate divided: its copies take `Borders`, as untied,
        // and the whole one keeps the bare name.
        let divided = table_tying(x, xn, [*w0, apex]);
        let named = name_over_a_void(&scene, &divided).expect("a divided candidate names");
        let base = carried(&divided);
        let rows = rows_under(&named, &base);
        let mut bare = Vec::new();
        let mut fragments = Vec::new();
        for (n, e) in rows {
            match n.path.as_slice() {
                [_] => bare.push(e),
                [_, RoleSeg::Fragment(Qualifier::Borders(walls))] => {
                    fragments.push((walls.clone(), e));
                }
                other => panic!("a row of the tied corner: {other:?}"),
            }
        }
        assert_eq!(
            bare,
            vec![e0.clone()],
            "the whole candidate keeps the bare name"
        );
        fragments.sort_by(|p, q| p.0.cmp(&q.0));
        apex_copies.sort_by(|p, q| p.0.cmp(&q.0));
        assert_eq!(
            fragments, apex_copies,
            "the divided candidate's copies, as untied"
        );
    }

    /// At rest, every scene: five operand corners are held as several
    /// result vertices, and each copy's walls tell it apart. They are
    /// `x`'s apex, where `y`'s void meets it, in `x − y` over a void in
    /// the arch, the bare arch, the quad arch and the bare quad arch and
    /// over the void with the island in it. In `y − x` of each of the five, one
    /// vertex holds `y`'s apex and its void's and is named as the set of the
    /// two, and so does one of `y ∪ x` over the flattest quad void with an
    /// island in it. Which operand's corner names a result vertex at a pinch
    /// follows the vertex the cone split moves, so it follows the pairing (`topo`'s
    /// `boolean::insert`); the count holds with the vertex pairs reversed
    /// ([`a_vertex_read_twice_names_alike_with_its_vertex_pairs_reversed`]).
    #[test]
    fn a_vertex_read_twice_names_its_result_in_every_op() {
        let named = every_scene(&poses()[..1]);
        assert!(named.built > 0, "cells built");
        assert_eq!(named.fragmented, 5, "corners held as several vertices");
        assert_eq!(named.sets, 6, "vertices that hold two corners");
        assert_eq!(named.tied_corners, 0, "corner names that tie");
    }

    /// **The names do not read the vertex pairs' order**: at rest, every
    /// scene again with every reduction taking its vertex pairs and their
    /// records in reverse (`topo::test_support::with_vertex_pairs_reversed`),
    /// the same corners held as several vertices and none tied.
    /// With [`a_vertex_read_twice_names_its_result_in_every_op`] it pins
    /// the names free of the records' order: a two-crossing pair whose
    /// run followed its records' order counted one more as read than
    /// reversed, which the row as read refuses.
    #[test]
    fn a_vertex_read_twice_names_alike_with_its_vertex_pairs_reversed() {
        let (named, _) =
            topo::test_support::with_vertex_pairs_reversed(|| every_scene(&poses()[..1]));
        assert!(named.built > 0, "cells built");
        assert_eq!(named.fragmented, 5, "corners held as several vertices");
        assert_eq!(named.sets, 6, "vertices that hold two corners");
        assert_eq!(named.tied_corners, 0, "corner names that tie");
    }

    /// The other poses, every scene: the same corners at each, as
    /// a pose moves no scene's topology.
    #[test]
    fn a_vertex_read_twice_names_its_result_in_every_op_at_every_pose() {
        let rest = &poses()[1..];
        let named = every_scene(rest);
        assert!(named.built > 0, "cells built");
        assert_eq!(
            [named.fragmented, named.sets],
            [5, 6].map(|n| n * rest.len()),
            "corners held as several vertices, and vertices that hold two"
        );
        assert_eq!(named.tied_corners, 0, "corner names that tie");
    }

    fn every_scene(poses: &[Pose]) -> Named {
        let mut named = Named::default();
        for pose in poses {
            let p = |b: [[f64; 3]; 3]| apex_pyramid(&b, pose, t());
            let plate = posed_box("the plate", PLATE, pose, t());
            let arch_base = corners(60.0, 0.5, 0.4);
            let void = corners(120.0, -0.5, 0.4);
            let arch = p(arch_base);
            let one = built(union(&plate, &arch, t()));
            let both = built(subtract(&one, &p(void), t()));
            let cavity = built(subtract(&plate, &p(void), t()));
            let isle = nest(void, 0.7);
            let island = built(union(&cavity, &p(isle), t()));
            let hvoid = nest(arch_base, 0.7);
            let hollow = built(subtract(&one, &p(hvoid), t()));
            let bare_hollow = built(subtract(&arch, &p(hvoid), t()));
            let deep = built(union(&hollow, &p(nest(hvoid, 0.7)), t()));
            let arches = built(union(
                &plate,
                &[180.0, 300.0].iter().fold(arch.clone(), |u, &b| {
                    built(union(&u, &p(corners(b, 0.5, 0.4)), t()))
                }),
                t(),
            ));
            let block = posed_box("a block", [(1.0, 2.0), (0.5, 1.5), (0.3, 1.5)], pose, t());
            let pentagon: Vec<[f64; 3]> = (0..5)
                .map(|k| bearing(120.0 + 72.0 * f64::from(k), 0.3, -0.45))
                .collect();
            let pentagonal = built(subtract(&block, &apex_pyramid(&pentagon, pose, t()), t()));
            let quad = [
                bearing(40.0, 0.45, 0.5),
                bearing(80.0, 0.45, 0.5),
                bearing(80.0, 0.25, 0.5),
                bearing(40.0, 0.25, 0.5),
            ];
            let quad_void = nest_polygon(&quad, 0.7);
            let quad_arch = apex_pyramid(&quad, pose, t());
            let quad_hollow = built(subtract(
                &built(union(&plate, &quad_arch, t())),
                &apex_pyramid(&quad_void, pose, t()),
                t(),
            ));
            let bare_quad_hollow = built(subtract(
                &quad_arch,
                &apex_pyramid(&quad_void, pose, t()),
                t(),
            ));
            // A dart, whose apex is a reflex edge: on the plate, bare,
            // and apart from the arch in one body, a pyramid in its cone.
            let dart = |b: f64| {
                apex_pyramid(
                    &[
                        bearing(b - 30.0, 0.45, 0.5),
                        bearing(b, 0.6, 0.5),
                        bearing(b + 30.0, 0.45, 0.5),
                        bearing(b, 0.5, 0.5),
                    ],
                    pose,
                    t(),
                )
            };
            let dart_one = built(union(&plate, &dart(60.0), t()));
            let arch_dart = built(union(&arch, &dart(230.0), t()));
            let in_dart = p([
                bearing(222.0, 0.4, 0.4),
                bearing(238.0, 0.4, 0.4),
                bearing(230.0, 0.448, 0.4),
            ]);
            // A near-flat quadrilateral void buried in the block, its
            // apex a reflex edge, and an island in it.
            let q = near_flat(-1e-3);
            let flat_island = built(union(
                &built(subtract(&block, &apex_pyramid(&q, pose, t()), t())),
                &apex_pyramid(&nest_polygon(&q, 0.6), pose, t()),
                t(),
            ));
            let cone = p(corners(240.0, 0.7, 0.5));
            let over = p(corners(50.0, 0.7, 0.5));
            let over_180 = p(corners(170.0, 0.7, 0.5));
            let over_300 = p(corners(290.0, 0.7, 0.5));
            let hang = p(corners(240.0, -0.6, 0.5));
            let hang_over = p(corners(130.0, -0.6, 0.5));
            let in_void = p(nest(void, 1.4));
            let in_island = p(nest(isle, 0.7));
            let in_hollow = p(nest(hvoid, 0.7));
            let pair = |x, y| built(union(&p(x), &p(y), t()));
            let two_up = pair(corners(40.0, 0.6, 0.5), corners(280.0, 0.6, 0.5));
            let two_down = pair(corners(200.0, -0.6, 0.5), corners(110.0, -0.6, 0.5));
            let third = 1.0 / 3.0;
            let cross3 = p(mix(
                arch_base,
                [[third, third, third], [0.75, 0.15, 0.1], [0.45, 0.22, 0.33]],
                0.6,
            ));
            let on2 = p(mix(
                arch_base,
                [[0.4, 0.4, 0.2], [0.45, 0.45, 0.1], [0.7, 0.25, 0.05]],
                0.6,
            ));
            let cross_in = p(mix(
                void,
                [[third, third, third], [0.7, 0.2, 0.1], [1.2, -0.3, 0.1]],
                0.6,
            ));
            for (label, x, y) in [
                ("the arches", &cone, &arches),
                ("one standing pyramid", &cone, &one),
                ("over the arch", &over, &one),
                ("over the arches", &over, &arches),
                ("over the second arch", &over_180, &arches),
                ("over the third arch", &over_300, &arches),
                ("over the arch and void", &over, &both),
                ("hanging below the cavity", &hang, &cavity),
                ("hanging across the cavity", &hang_over, &cavity),
                ("hanging into the void", &in_void, &cavity),
                ("hanging across the arch and void", &hang_over, &both),
                ("two up, one over the arch", &two_up, &one),
                ("two up over the arch and void", &two_up, &both),
                ("two down beside the void", &two_down, &both),
                ("two up over the bare arch", &two_up, &arch),
                ("in the island in the void", &in_island, &island),
                ("in the void in the arch", &in_hollow, &hollow),
                ("over a void in the bare arch", &over, &bare_hollow),
                ("two up over a void in the bare arch", &two_up, &bare_hollow),
                ("over the void in the arch", &over, &hollow),
                ("crossing the void in the arch", &cross3, &hollow),
                ("on the void's face in the arch", &on2, &hollow),
                ("crossing the island in the void", &cross_in, &island),
                ("beside the void in the arch", &cone, &hollow),
                ("crossing three levels", &cross3, &deep),
                ("over the void, the island in it", &over, &deep),
                ("hanging into a pentagonal void", &hang, &pentagonal),
                ("hanging across a pentagonal void", &hang_over, &pentagonal),
                ("over a quad void in a quad arch", &over, &quad_hollow),
                (
                    "over a quad void in a bare quad arch",
                    &over,
                    &bare_quad_hollow,
                ),
                ("beside a dart", &cone, &dart_one),
                ("over a dart", &over, &dart_one),
                (
                    "inside a bare dart beside a bare arch",
                    &in_dart,
                    &arch_dart,
                ),
                (
                    "near-flat quad void -1e-3 buried, island, hang",
                    &hang,
                    &flat_island,
                ),
                (
                    "near-flat quad void -1e-3 buried, island, hang_over",
                    &hang_over,
                    &flat_island,
                ),
            ] {
                let n = names(label, x, y, pose);
                named.built += n.built;
                named.fragmented += n.fragmented;
                named.sets += n.sets;
                named.tied_corners += n.tied_corners;
            }
            // A pyramid lying on the top, its ray along it, and the
            // pyramids beside it and beside that ray.
            let lying = built(union(&plate, &p(lying(0.0)), t()));
            for (label, x) in [
                ("standing beside a lying pyramid", cone.clone()),
                ("over a lying pyramid", over.clone()),
                ("hanging below a lying pyramid", hang.clone()),
            ]
            .into_iter()
            .chain(along_lying_ray().map(|(label, base)| (label, p(base))))
            {
                let n = names(label, &x, &lying, pose);
                named.built += n.built;
                named.fragmented += n.fragmented;
                named.sets += n.sets;
                named.tied_corners += n.tied_corners;
            }
        }
        named
    }
}

/// **Which piece of a shared curved rim a chord lies within**
/// ([`rim_holding`]), on a real body: the 270° arc prism — the unit arc
/// from azimuth −90° counter-clockwise to 180°, closed through the
/// origin, extruded from z = 0 — with its bottom rim split at 45° and
/// 120° into three pieces the bottom cap and the arc wall share. The
/// chords are arcs of the same circle in a body of their own, carried
/// from their own start, so a chord that starts before 0° wraps its
/// carrier's period.
#[cfg(test)]
mod rim_holding_rows {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use geom_core::{Point2, Point3, Tol, Vec3};
    use topo::construction::Construct;
    use topo::{Body, EdgeKey, FaceKey};

    use super::{chord_within, rim_holding, rims_between};
    use crate::names::discriminate::band;

    const DEG: f64 = std::f64::consts::PI / 180.0;

    fn circle() -> geom::Curve3<f64> {
        geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )
    }

    fn at(deg: f64) -> Point3<f64> {
        circle().eval(deg * DEG)
    }

    /// The prism unsplit: its bottom cap and arc wall, and the one rim
    /// arc they share.
    fn prism() -> (Body<f64>, FaceKey, FaceKey, EdgeKey) {
        let tol = Tol::witness();
        let body = sweep::test_support::prism_at(
            vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(0.0, -1.0), (270.0 * DEG / 4.0).tan()),
                (Point2::new(-1.0, 0.0), 0.0),
            ],
            0.0,
            1.0,
            tol,
        );
        let rim = body
            .edges()
            .map(|(k, _)| k)
            .find(|&k| {
                let (v0, v1) = super::edge_ends(&body, k);
                let z = |v| super::vertex_point(&body, v).z;
                topo::query::edge_carrier_kind(&body, k) == Some(topo::query::CurveKind::Circle)
                    && z(v0).abs() < 1e-12
                    && z(v1).abs() < 1e-12
            })
            .expect("the prism has a bottom rim arc");
        let faces: Vec<FaceKey> = {
            let e = body.get_edge(rim).unwrap();
            [e.he_plus, e.he_minus]
                .into_iter()
                .map(|he| body.face_of_half_edge(he).unwrap())
                .collect()
        };
        (body.clone(), faces[0], faces[1], rim)
    }

    /// The prism, its bottom cap and arc wall, and the three pieces of
    /// the rim they share, in azimuth order.
    fn split_prism() -> (Body<f64>, FaceKey, FaceKey, [EdgeKey; 3]) {
        let tol = Tol::witness();
        let (mut body, f0, f1, rim) = prism();
        let faces = [f0, f1];
        let param_at = |body: &Body<f64>, k: EdgeKey, deg: f64| {
            let c = body
                .get_edge(k)
                .and_then(|d| body.get_curve_geom(d.curve))
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            let (t0, t1) = c.params();
            c.carrier()
                .param_near(at(deg), geom::mid_param(t0, t1))
                .unwrap()
        };
        let t = param_at(&body, rim, 45.0);
        let second = body.split_edge(rim, t, tol).unwrap().new_edge;
        let (first, rest) = if within_deg(&body, rim, 0.0) {
            (rim, second)
        } else {
            (second, rim)
        };
        let t = param_at(&body, rest, 120.0);
        let third_new = body.split_edge(rest, t, tol).unwrap().new_edge;
        let (middle, last) = if within_deg(&body, rest, 90.0) {
            (rest, third_new)
        } else {
            (third_new, rest)
        };
        let mut shared = rims_between(&body, faces[0], faces[1]);
        shared.sort_unstable();
        let mut pieces = vec![first, middle, last];
        pieces.sort_unstable();
        assert_eq!(
            shared, pieces,
            "the cap and the wall share the three pieces"
        );
        (body, faces[0], faces[1], [first, middle, last])
    }

    /// Whether `deg` lies strictly inside arc edge `k`'s span.
    fn within_deg(body: &Body<f64>, k: EdgeKey, deg: f64) -> bool {
        let (v0, v1) = super::edge_ends(body, k);
        let az = |v| {
            let p = super::vertex_point(body, v);
            p.y.atan2(p.x) / DEG
        };
        let (a, b) = (az(v0).min(az(v1)), az(v0).max(az(v1)));
        // Every piece's span lies within (−90°, 180°].
        a < deg && deg < b
    }

    /// A body whose one edge is the arc of circle `c` from its own
    /// parameter `t0` to `t1`, and that edge.
    fn arc_on(c: &geom::Curve3<f64>, t0: f64, t1: f64) -> (Body<f64>, EdgeKey) {
        let mut body = Body::<f64>::new();
        let born = body.mvfs(c.eval(t0), geom_brep::FaceSense::ALONG).unwrap();
        let spec =
            geom_brep::EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(c.clone()), t0, t1)
                .unwrap();
        let e = body
            .mev(
                topo::construction::MevSite::Lone {
                    r#loop: born.r#loop,
                },
                c.eval(t1),
                spec,
                Tol::witness(),
            )
            .unwrap()
            .edge;
        (body, e)
    }

    /// A body whose one edge is the unit circle's arc from `d0` to `d1`
    /// degrees, counter-clockwise, at z = 0, and that edge.
    fn chord_arc(d0: f64, d1: f64) -> (Body<f64>, EdgeKey) {
        arc_on(&circle(), d0 * DEG, d1 * DEG)
    }

    /// A body whose one edge is the segment from `p` to `q`.
    fn chord_line(p: Point3<f64>, q: Point3<f64>) -> (Body<f64>, EdgeKey) {
        let mut body = Body::<f64>::new();
        let born = body.mvfs(p, geom_brep::FaceSense::ALONG).unwrap();
        let e = body
            .mev_line(
                topo::construction::MevSite::Lone {
                    r#loop: born.r#loop,
                },
                q,
                Tol::witness(),
            )
            .unwrap()
            .edge;
        (body, e)
    }

    fn holding(chord: (Body<f64>, EdgeKey)) -> Option<EdgeKey> {
        let (op, f0, f1, _) = split_prism();
        let bnd = band(Tol::witness()).unwrap();
        rim_holding(&chord.0, chord.1, &op, f0, f1, bnd).unwrap()
    }

    /// A chord inside the middle piece is held by it.
    #[test]
    fn a_curved_chord_is_held_by_the_piece_it_lies_within() {
        let pieces = split_prism().3;
        assert_eq!(holding(chord_arc(60.0, 100.0)), Some(pieces[1]));
    }

    /// A chord across the split at 45° lies within neither piece: no
    /// piece holds it, and the caller refuses `SharedRim`.
    #[test]
    fn a_chord_across_a_split_is_held_by_no_piece() {
        assert_eq!(holding(chord_arc(30.0, 60.0)), None);
    }

    /// **A point on a curved edge is placed along its carrier, never by
    /// its chord**: of the rim's three pieces (−90°–45°, 45°–120°,
    /// 120°–180°), a point on the arc inside the middle one is held by
    /// it alone, the midpoint of that piece's chord (inside the circle,
    /// on no piece) by none, a split point by the two pieces it ends,
    /// and the rim's own ends by the piece each ends.
    #[test]
    fn a_point_on_a_curved_piece_is_held_along_its_carrier() {
        let (body, _, _, pieces) = split_prism();
        let bnd = band(Tol::witness()).unwrap();
        let held = |p: Point3<f64>| {
            super::edges_holding(p, pieces.iter().map(|&k| (k, &body, k)), bnd).unwrap()
        };
        let chord_mid = at(45.0) + (at(120.0) - at(45.0)) * 0.5;
        assert_eq!(
            held(at(80.0)),
            vec![pieces[1]],
            "on the arc, inside the middle piece"
        );
        assert_eq!(
            held(chord_mid),
            Vec::<EdgeKey>::new(),
            "the middle piece's chord"
        );
        let mut split = held(at(45.0));
        split.sort_unstable();
        let mut ends = vec![pieces[0], pieces[1]];
        ends.sort_unstable();
        assert_eq!(split, ends, "the split at 45°");
        assert_eq!(held(at(-90.0)), vec![pieces[0]], "the rim's start");
        assert_eq!(held(at(180.0)), vec![pieces[2]], "the rim's end");
    }

    /// A chord ending exactly at the split at 45° is held by the piece
    /// it lies along, not by the piece that only meets it there.
    #[test]
    fn a_chord_ending_at_a_piece_end_is_held_by_that_piece() {
        let pieces = split_prism().3;
        assert_eq!(holding(chord_arc(45.0, 90.0)), Some(pieces[1]));
        assert_eq!(holding(chord_arc(10.0, 45.0)), Some(pieces[0]));
    }

    /// A chord through 0° lies within the first piece, which starts at
    /// −90°: read from the chord's start, the piece's stretch is the one
    /// a period back.
    #[test]
    fn a_chord_through_zero_is_held_through_the_stretch_a_period_back() {
        let pieces = split_prism().3;
        assert_eq!(holding(chord_arc(-20.0, 20.0)), Some(pieces[0]));
    }

    /// The one rim the cap and the wall share holds a chord within it,
    /// and not one that runs past its end at 180°: the lone curved rim
    /// is read along its carrier as each of several is.
    #[test]
    fn a_lone_curved_rim_holds_only_a_chord_within_it() {
        let (op, _, _, rim) = prism();
        let bnd = band(Tol::witness()).unwrap();
        let on = |(b, e): (Body<f64>, EdgeKey)| chord_within(&b, e, &op, rim, bnd).unwrap();
        assert!(on(chord_arc(60.0, 100.0)), "a chord inside the rim");
        assert!(on(chord_arc(-20.0, 20.0)), "a chord through 0°");
        assert!(!on(chord_arc(170.0, 200.0)), "a chord past the rim's end");
        assert!(
            !on(chord_line(at(-90.0), at(180.0))),
            "a straight chord between the rim's ends"
        );
    }

    /// A straight chord between the middle piece's own ends lies within
    /// no curved piece, though both its ends lie on that piece's chord.
    #[test]
    fn a_straight_chord_is_held_by_no_curved_piece() {
        assert_eq!(holding(chord_line(at(45.0), at(120.0))), None);
    }

    /// The circle of `radius` about `center` in the plane z = 0, about
    /// `axis` (±z), its parameter zero toward +x.
    fn circle_of(center: [f64; 2], radius: f64, axis: Vec3<f64>) -> geom::Curve3<f64> {
        geom::Curve3::circle(
            Point3::new(center[0], center[1], 0.0),
            axis,
            geom_core::Size::fixture(radius),
            Vec3::unit_x(),
        )
    }

    /// **Two arcs lie on one line when they lie on one circle, and run
    /// the way their tangents agree** (`EdgeCarrier::runs_with`), so the
    /// lines at a vertex count coincident arcs once (`sets_per_line`):
    /// an arc of the unit circle runs with a disjoint arc of it the
    /// same way, and with a clockwise one (carried by the circle about
    /// −z) the other way; an arc of another circle through both ends of
    /// the base arc, a straight edge, and an arc of a wider circle are
    /// not on its line.
    #[test]
    fn arcs_of_one_circle_are_one_line_either_way_along_it() {
        use super::{EdgeCarrier, sets_per_line};
        use crate::names::discriminate::NameRead;
        let bnd = band(Tol::witness()).unwrap();
        let line = |(b, e): (Body<f64>, EdgeKey)| EdgeCarrier::of_edge(&b, e).unwrap();
        let base = line(chord_arc(0.0, 90.0));
        let runs = |other: (Body<f64>, EdgeKey)| {
            base.runs_with_as(&line(other), NameRead::OnMemberEdge, bnd)
                .unwrap()
        };
        let clockwise = circle_of([0.0, 0.0], 1.0, -Vec3::unit_z());
        assert_eq!(
            runs(chord_arc(120.0, 200.0)),
            Some(true),
            "a disjoint arc, counter-clockwise"
        );
        assert_eq!(
            runs(arc_on(&clockwise, -60.0 * DEG, -10.0 * DEG)),
            Some(false),
            "an overlapping arc, clockwise"
        );
        // The unit circle about (1, 1) passes through (0, 1) at 180°
        // and (1, 0) at 270°, the base arc's two ends.
        let through_ends = circle_of([1.0, 1.0], 1.0, Vec3::unit_z());
        assert_eq!(
            runs(arc_on(&through_ends, 180.0 * DEG, 270.0 * DEG)),
            None,
            "an arc of another circle through the base arc's ends"
        );
        assert_eq!(
            runs(chord_line(at(0.0), at(90.0))),
            None,
            "the straight chord"
        );
        let wider = circle_of([0.0, 0.0], 2.0, Vec3::unit_z());
        assert_eq!(
            runs(arc_on(&wider, 0.0, 90.0 * DEG)),
            None,
            "an arc of a wider circle"
        );
        let edges = [
            chord_arc(0.0, 90.0),
            arc_on(&clockwise, -60.0 * DEG, -10.0 * DEG),
            chord_arc(200.0, 250.0),
        ];
        let lines = sets_per_line(
            0..edges.len(),
            |&i| EdgeCarrier::of_edge(&edges[i].0, edges[i].1).map(Some),
            bnd,
        )
        .unwrap();
        assert_eq!(
            lines,
            vec![vec![0, 1, 2]],
            "three arcs of one circle are one line, the set of them"
        );
    }

    /// **An arc a few tolerances long escalates rather than guess its
    /// way** (`Track::runs_with`): an arc two escalate bands long on the
    /// base arc's circle lies on it, and the two stretches it compares
    /// differ by a quarter of its length, half an escalate band, inside
    /// the band at every admitted K. A shorter arc at K ≤ 4 can compare
    /// two stretches inside the zero band instead, which
    /// [`an_arc_a_few_tolerances_long_at_a_small_k_refuses_typed`] holds.
    #[test]
    fn an_arc_a_few_tolerances_long_escalates_its_way() {
        use super::EdgeCarrier;
        use crate::names::discriminate::NameRead;
        use crate::names::emit::NamingError;
        let bnd = band(Tol::witness()).unwrap();
        let line = |(b, e): (Body<f64>, EdgeKey)| EdgeCarrier::of_edge(&b, e).unwrap();
        let base = line(chord_arc(0.0, 90.0));
        let t = 30.0 * DEG;
        let short = line(arc_on(&circle(), t, t + 2.0 * bnd.escalate()));
        let way = base.runs_with_as(&short, NameRead::OnMemberEdge, bnd);
        assert!(
            matches!(way, Err(NamingError::Escalated { .. })),
            "an arc two escalate bands long escalates its way, got {way:?}"
        );
    }

    /// **At a small ambiguity factor the way an arc runs is a precision
    /// limit, refused typed, not a panic** (`Track::runs_with`): under
    /// K = 2.5, which `Tolerance` accepts, an arc 1.2 escalate bands long
    /// compares two stretches 0.75 zero bands apart, inside the zero band.
    #[test]
    fn an_arc_a_few_tolerances_long_at_a_small_k_refuses_typed() {
        use super::EdgeCarrier;
        use crate::names::discriminate::NameRead;
        use crate::names::emit::NamingError;
        // A wide band, so the arc spans the witness tolerance's escalate
        // band too and the body that holds it builds.
        let zero = 1e-3;
        let bnd = geom_core::Band::new(zero, 2.5 * zero).unwrap();
        let line = |(b, e): (Body<f64>, EdgeKey)| EdgeCarrier::of_edge(&b, e).unwrap();
        let base = line(chord_arc(0.0, 90.0));
        let t = 30.0 * DEG;
        let short = line(arc_on(&circle(), t, t + 1.2 * bnd.escalate()));
        let way = base.runs_with_as(&short, NameRead::OnMemberEdge, bnd);
        assert!(
            matches!(
                way,
                Err(NamingError::WayInZeroBand {
                    shape: crate::names::WayShape::Carrier,
                    ..
                })
            ),
            "at K = 2.5 the arc's way decides zero and refuses typed, got {way:?}"
        );
        let shown = way.unwrap_err().to_string();
        assert!(
            shown.contains("ambiguity factor K"),
            "the refusal names its lever: {shown}"
        );
    }

    /// **At a small ambiguity factor a segment across a line can lie on
    /// it and run neither way, refused typed** (`Segment::runs_with`):
    /// under K = 2.1 a segment across the base line, each end 0.99 zero
    /// bands off it and the two 0.8 apart along it, spans the escalate
    /// band, lies on the line at both ends, and projects inside the zero
    /// band.
    #[test]
    fn a_segment_across_a_line_at_a_small_k_refuses_typed() {
        use super::EdgeCarrier;
        use crate::names::discriminate::NameRead;
        use crate::names::emit::NamingError;
        let zero = 1e-3;
        let bnd = geom_core::Band::new(zero, 2.1 * zero).unwrap();
        let line = |(b, e): (Body<f64>, EdgeKey)| EdgeCarrier::of_edge(&b, e).unwrap();
        let base = line(chord_line(
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
        ));
        let across = line(chord_line(
            Point3::new(0.5 - 0.4 * zero, 0.99 * zero, 0.0),
            Point3::new(0.5 + 0.4 * zero, -0.99 * zero, 0.0),
        ));
        let way = base.runs_with_as(&across, NameRead::OnMemberEdge, bnd);
        assert!(
            matches!(
                way,
                Err(NamingError::WayInZeroBand {
                    shape: crate::names::WayShape::Line,
                    ..
                })
            ),
            "the segment across the line refuses typed, got {way:?}"
        );
    }

    /// **A spline edge is a line of its own** (`EdgeCarrier::Unread`):
    /// the wavy loft's corner edges are NURBS curves, whose carrier
    /// places no point, so an edge runs with neither itself nor another,
    /// and two of them are two lines at a vertex, as before the curved
    /// reading.
    #[test]
    fn a_spline_edge_is_a_line_of_its_own() {
        use super::{EdgeCarrier, sets_per_line};
        use crate::names::discriminate::NameRead;
        let bnd = band(Tol::witness()).unwrap();
        let (_, value, _) = super::wavy_loft::wavy(0.3);
        let crate::eval::ValuePayload::Body(body) = &value.payload else {
            panic!("the loft is a body");
        };
        let splines: Vec<EdgeKey> = body
            .body()
            .edges()
            .map(|(k, _)| k)
            .filter(|&k| {
                topo::query::edge_carrier_kind(body.body(), k)
                    == Some(topo::query::CurveKind::Nurbs)
            })
            .collect();
        assert!(splines.len() >= 2, "the loft has spline edges: {splines:?}");
        let lines: Vec<EdgeCarrier<f64>> = splines
            .iter()
            .map(|&k| EdgeCarrier::of_edge(body.body(), k).unwrap())
            .collect();
        assert!(
            lines.iter().all(|l| matches!(l, EdgeCarrier::Unread)),
            "every spline edge reads as Unread"
        );
        assert_eq!(
            lines[0]
                .runs_with_as(&lines[0], NameRead::OnMemberEdge, bnd)
                .unwrap(),
            None,
            "a spline edge runs with nothing, itself included"
        );
        let kept = sets_per_line(
            0..splines.len(),
            |&i| EdgeCarrier::of_edge(body.body(), splines[i]).map(Some),
            bnd,
        )
        .unwrap();
        assert_eq!(
            kept,
            (0..splines.len()).map(|i| vec![i]).collect::<Vec<_>>(),
            "each spline edge is a line of its own"
        );
    }
}

#[cfg(test)]
mod a_pairs_flush_line {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::collections::BTreeSet;

    use super::{OperandCtx, name_boolean};
    use crate::names::emit::{edge_ends, ent, name1, vertex_point};
    use crate::names::role::{CapEnd, EntityKind, RoleSeg, Sense, StableName};
    use crate::names::table::{EntityKey, Entry, NameTable};
    use crate::names::{PieceRole, PieceRun, ProfileEdgeRef, ProfileVertexRef};
    use crate::node::{RecipeNodeId, StepId};
    use geom_core::Tol;
    use topo::test_support::meeting::{Pose, posed_box};
    use topo::{AtRestBody, BooleanResult, EdgeKey, union};

    fn t() -> Tol {
        Tol::witness()
    }

    /// A name for every entity of `body`, the `k`th of its kind by key
    /// named for piece `k`, except that `swap`'s two edges trade names.
    fn table(body: &AtRestBody<f64>, node: RecipeNodeId, swap: [EdgeKey; 2]) -> NameTable {
        let at = |k: usize| ProfileVertexRef::Piece {
            step: StepId::new(0, k as u64),
            role: PieceRole::Leg,
            member: Vec::new(),
        };
        let name = |k: usize| name1(EntityKind::Edge, node, RoleSeg::LateralEdge(at(k)));
        let keys: Vec<EdgeKey> = body.edges().map(|(e, _)| e).collect();
        let index = |e: EdgeKey| keys.iter().position(|&k| k == e).unwrap();
        let mut t = NameTable::new();
        t.insert(
            name1(EntityKind::Body, node, RoleSeg::OutputBody),
            ent(0, EntityKey::Body),
        )
        .unwrap();
        for &e in &keys {
            let k = match swap {
                [x, y] if e == x => index(y),
                [x, y] if e == y => index(x),
                _ => index(e),
            };
            t.insert(name(k), ent(0, EntityKey::Edge(e))).unwrap();
        }
        for (k, (f, _)) in body.faces().enumerate() {
            let lateral = RoleSeg::Lateral(PieceRun::one(ProfileEdgeRef::Piece {
                step: StepId::new(0, k as u64),
                role: PieceRole::Leg,
                member: Vec::new(),
            }));
            t.insert(
                name1(EntityKind::Face, node, lateral),
                ent(0, EntityKey::Face(f)),
            )
            .unwrap();
        }
        for (k, (v, _)) in body.vertices().enumerate() {
            let corner = RoleSeg::CapVertex(CapEnd::End, at(k));
            t.insert(
                name1(EntityKind::Vertex, node, corner),
                ent(0, EntityKey::Vertex(v)),
            )
            .unwrap();
        }
        t
    }

    /// The operand edges a carried line name cites, by key: the one edge
    /// or each of a `Merged` set.
    fn cited(line: &StableName, twins: &NameTable) -> BTreeSet<EdgeKey> {
        let one = |n: &StableName| {
            let [RoleSeg::From { of, .. }] = n.path.as_slice() else {
                panic!("a carried operand edge: {n:?}");
            };
            match twins.lookup(of) {
                Some(Entry::Unique(r)) => match r.key {
                    EntityKey::Edge(e) => e,
                    other => panic!("{of:?} names {other:?}"),
                },
                other => panic!("{of:?} is no one edge of the twins: {other:?}"),
            }
        };
        match line.path.as_slice() {
            [RoleSeg::Merged(set)] => set.iter().map(one).collect(),
            _ => BTreeSet::from([one(line)]),
        }
    }

    /// **A pair boolean reads a line of several flush operand edges
    /// along each of them, whichever is least** (N2): two blocks kissing
    /// along the line x = 1.5, y = 1, one turned over so their edges on
    /// it run opposite ways, united with a lid whose floor crosses the
    /// line at z = 1.25. The crossing cites both edges and is `Through`
    /// the one running up into the lid, whichever of the two holds the
    /// lesser name, so trading their names changes nothing by key.
    #[test]
    fn a_crossing_of_two_flush_edges_running_opposite_ways_reads_each() {
        let rest = Pose::rest();
        let flip = Pose::turn("flipped", [1.0, 0.0, 0.0], core::f64::consts::PI, [0.0; 3]);
        let left = posed_box("left", [(1.0, 1.5), (0.5, 1.0), (0.5, 2.0)], &rest, t());
        let right = posed_box(
            "right",
            [(1.5, 2.0), (-1.5, -1.0), (-2.0, -0.5)],
            &flip,
            t(),
        );
        let Ok(BooleanResult::Body(twins)) = union(&left, &right, t()) else {
            panic!("the twins unite");
        };
        let twins = twins.body;
        let lid = posed_box("lid", [(0.5, 2.5), (0.0, 2.0), (1.25, 2.75)], &rest, t());
        let on_line =
            |p: geom_core::Point3<f64>| (p.x - 1.5).abs() < 1e-9 && (p.y - 1.0).abs() < 1e-9;
        let line: Vec<(EdgeKey, bool)> = twins
            .edges()
            .filter_map(|(e, _)| {
                let (s, f) = edge_ends(&twins, e);
                let (s, f) = (vertex_point(&twins, s), vertex_point(&twins, f));
                (on_line(s) && on_line(f)).then_some((e, f.z > s.z))
            })
            .collect();
        let [(x, x_up), (y, y_up)] = line.as_slice() else {
            panic!("the twins hold two edges on their shared line: {line:?}");
        };
        assert_ne!(x_up, y_up, "the twins' edges on the line run opposite ways");
        let up = if *x_up { *x } else { *y };
        let Ok(BooleanResult::Body(r)) = union(&lid, &twins, t()) else {
            panic!("the lid and the twins unite");
        };
        let (an, bn) = (RecipeNodeId::new(0, 1), RecipeNodeId::new(0, 2));
        let lid_table = table(&lid, an, [EdgeKey::default(); 2]);
        let mut runs = Vec::new();
        for swap in [false, true] {
            let twins_table = table(&twins, bn, if swap { [*x, *y] } else { [*x; 2] });
            let a = OperandCtx {
                node: an,
                seat: crate::names::Seat::From(crate::names::FOLD_A),
                table: &lid_table,
                body: &lid,
            };
            let b = OperandCtx {
                node: bn,
                seat: crate::names::Seat::From(crate::names::FOLD_B),
                table: &twins_table,
                body: &twins,
            };
            let named = name_boolean(
                RecipeNodeId::new(0, 9),
                topo::BooleanOp::Union,
                &r.body,
                &r.naming,
                &r.holdings,
                &r.lost,
                &a,
                &b,
                t(),
            )
            .expect("the union names");
            let mut at = Vec::new();
            for (n, e) in named.table.iter() {
                let Entry::Unique(row) = e else { continue };
                let EntityKey::Vertex(v) = row.key else {
                    continue;
                };
                let p = vertex_point(&r.body, v);
                if !on_line(p) || (p.z - 1.25).abs() > 1e-9 {
                    continue;
                }
                let [RoleSeg::Crossing { edge, sense, .. }] = n.path.as_slice() else {
                    panic!("swap {swap}: the crossing of the lid's floor: {n:?}");
                };
                let edges = cited(edge, &twins_table);
                let entering = match sense {
                    Sense::Enters => edges.clone(),
                    Sense::Leaves => BTreeSet::new(),
                    Sense::Through { entering } => entering
                        .iter()
                        .flat_map(|n| cited(n, &twins_table))
                        .collect(),
                    other => panic!("swap {swap}: a crossing reads {other:?}"),
                };
                at.push((edges, entering));
            }
            let [one] = at.as_slice() else {
                panic!("swap {swap}: one vertex at the crossing: {at:?}");
            };
            runs.push(one.clone());
        }
        assert_eq!(
            runs[0], runs[1],
            "trading the edges' names moves the crossing's reading"
        );
        assert_eq!(
            runs[0],
            (BTreeSet::from([*x, *y]), BTreeSet::from([up])),
            "the crossing cites both edges and enters along the one running up"
        );
    }
}
