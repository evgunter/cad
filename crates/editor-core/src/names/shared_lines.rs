//! **Which edges of a finished body share the line that they lie along**
//! (names README, N2, "What a name cites bare"). A name cites a seam, or a set
//! of flush edges, bare only where one edge has all of it, so an edge that shares
//! its line says its stretch, alone under its name or not.
//!
//! The boolean and the union read it here, off the finished body and the member
//! entities, and never off a name: one name can cite a part of what another
//! cites whole.
//!
//! **What shares a line.**
//!
//! - *A seam* is the line of the two walls beside it. It shares it with every
//!   edge that has the same walls beside it, whatever that edge is named for
//!   ([`beside_the_same_walls`]). Two walls are the same where they hold a
//!   member face in common.
//! - *A member's edge, or a set of them,* is the line of those edges. It shares
//!   it with what lies along one of them ([`Listed`]). The walls do not enter:
//!   the two upright edges of a half disc have the same two walls beside them,
//!   and neither holds any part of the other.

use std::collections::{BTreeMap, BTreeSet};

use topo::{Body, EdgeKey, FaceKey};

use super::merged;
use super::role::{Qualifier, RoleSeg, StableName};
use super::table::{EntityKey, EntityRef, Entry, NameTable};

/// **The edges of `body` that have the same two walls beside them as another**:
/// each face beside the one holds a member face in common with a face beside the
/// other, the two sides matched one to one. `holds` is the member faces whose
/// area each face holds.
///
/// Member faces that the same faces hold are read as one, so a face that many
/// flush members share is as cheap as a face of one.
pub(super) fn beside_the_same_walls<'h, T: geom_core::Real, K: Ord + 'h>(
    body: &Body<T>,
    holds: impl Fn(FaceKey) -> Option<&'h BTreeSet<K>>,
) -> BTreeSet<EdgeKey> {
    let mut holders: BTreeMap<&K, BTreeSet<FaceKey>> = BTreeMap::new();
    for (f, _) in body.faces() {
        for m in holds(f).into_iter().flatten() {
            holders.entry(m).or_default().insert(f);
        }
    }
    // Face → the walls it is a part of, a wall for each set of faces that
    // share a member face.
    let walls: BTreeSet<BTreeSet<FaceKey>> = holders.into_values().collect();
    let mut parts: BTreeMap<FaceKey, Vec<usize>> = BTreeMap::new();
    for (wall, faces) in walls.iter().enumerate() {
        for &f in faces {
            parts.entry(f).or_default().push(wall);
        }
    }
    let mut along: BTreeMap<(usize, usize), BTreeSet<EdgeKey>> = BTreeMap::new();
    for (e, _) in body.edges() {
        let (f, g) =
            super::emit_topo::live_edge_sides(body, e, "the body it was listed from holds it");
        if f == g {
            continue;
        }
        for &p in parts.get(&f).into_iter().flatten() {
            for &q in parts.get(&g).into_iter().flatten() {
                along.entry((p.min(q), p.max(q))).or_default().insert(e);
            }
        }
    }
    along
        .into_values()
        .filter(|edges| edges.len() > 1)
        .flatten()
        .collect()
}

/// **How many groups of finished edges lie along each member edge**: a group is
/// the edges along one member's edge, or along one set of them.
pub(super) struct Listed<M>(BTreeMap<M, usize>);

impl<M: Ord + Clone> Listed<M> {
    /// Over every group's member edges.
    pub(super) fn of<'g>(groups: impl IntoIterator<Item = &'g [M]>) -> Self
    where
        M: 'g,
    {
        let mut by_edge = BTreeMap::new();
        for e in groups.into_iter().flatten() {
            *by_edge.entry(e.clone()).or_insert(0) += 1;
        }
        Self(by_edge)
    }

    /// Whether another group lies along one of the edges of `group`, itself one
    /// of those counted.
    pub(super) fn shares(&self, group: &[M]) -> bool {
        group
            .iter()
            .any(|e| self.0.get(e).is_some_and(|&groups| groups > 1))
    }
}

/// **The rows of `table` that share the line `line`**, for an offer where it
/// denotes no one edge: the pieces on it, whatever each of them is named for.
///
/// Of a set, or an edge in one, they are the rows on each of its edges' lines,
/// and on each set that lists one. Of a seam, they are the edges whose two faces
/// share a source with its two sides, `faces` giving the faces beside an edge of
/// the body of an index. A table's edges are named after its faces' parents, so here the parents
/// are read off the names: an offer binds nothing.
pub(crate) fn rows_sharing<'t>(
    table: &'t NameTable,
    faces: impl Fn(u32, EdgeKey) -> Option<(FaceKey, FaceKey)>,
    line: &StableName,
) -> Vec<&'t StableName> {
    let mut out: Vec<&StableName> = Vec::new();
    for edge in &sources(line) {
        let sets = table
            .sets_listing(edge)
            .iter()
            .flat_map(|set| table.on_line(set));
        out.extend(table.on_line(edge).iter().chain(sets).map(|row| &**row));
    }
    let Some((a, b)) = super::seam_pair::seam_edge_sides_carried(line) else {
        return out;
    };
    let sides = [sources(&a), sources(&b)];
    let shares = |one: &[StableName], other: &[StableName]| one.iter().any(|n| other.contains(n));
    for (row, entry) in table.iter() {
        let Entry::Unique(EntityRef {
            body: ix,
            key: EntityKey::Edge(e),
        }) = *entry
        else {
            continue;
        };
        let Some((f, g)) = faces(ix, e) else {
            continue;
        };
        let of = |f| {
            let name = table.name_of(&EntityRef {
                body: ix,
                key: EntityKey::Face(f),
            });
            name.map(|name| sources(&parent(name)))
        };
        let (Some(f), Some(g)) = (of(f), of(g)) else {
            continue;
        };
        let along = |f, g| shares(&sides[0], f) && shares(&sides[1], g);
        if along(&f, &g) || along(&g, &f) {
            out.push(row);
        }
    }
    out
}

/// **The rows of `table` that are pieces of the face that `piece` is a piece of**
/// and share a wall with it, for an offer where `piece` denotes none. Empty where
/// it is no piece told by its walls.
pub(crate) fn pieces_sharing<'t>(table: &'t NameTable, piece: &StableName) -> Vec<&'t StableName> {
    let Some((base, was)) = told_by_walls(piece) else {
        return Vec::new();
    };
    let was: Vec<StableName> = was.iter().flat_map(|w| sources(&wall_of(w))).collect();
    let shares = |walls: &[StableName]| {
        let mut all = walls.iter().flat_map(|w| sources(&wall_of(w)));
        all.any(|w| was.contains(&w))
    };
    let rows = table.iter().map(|(row, _)| row);
    rows.filter(|row| {
        row.kind == piece.kind
            && row.node == piece.node
            && told_by_walls(row).is_some_and(|(b, walls)| b == base && shares(walls))
    })
    .collect()
}

/// The path of the face that `name` is a piece of, and the walls that tell it.
fn told_by_walls(name: &StableName) -> Option<(&[RoleSeg], &[StableName])> {
    match name.path.as_slice() {
        [base @ .., RoleSeg::Fragment(Qualifier::Borders(walls))] => Some((base, walls)),
        _ => None,
    }
}

/// A wall that `Borders` cites, without the stretch of it that the piece has.
pub(crate) fn wall_of(cited: &StableName) -> StableName {
    let mut wall = cited.clone();
    if matches!(
        wall.path.last(),
        Some(RoleSeg::Fragment(Qualifier::Ends(_)))
    ) {
        wall.path.pop();
    }
    wall
}

/// The names that `name` is `Merged` of, or itself.
fn sources(name: &StableName) -> Vec<StableName> {
    merged::constituents_through_wrappers(name).unwrap_or_else(|| vec![name.clone()])
}

/// A face's name without the qualifiers that say which piece of it one is.
fn parent(name: &StableName) -> StableName {
    let mut name = name.clone();
    while name.path.len() > 1 && matches!(name.path.last(), Some(RoleSeg::Fragment(_))) {
        name.path.pop();
    }
    name
}
