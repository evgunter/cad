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
//!   ([`SharedLines::beside`]). Two walls are the same where they hold a
//!   member face in common.
//! - *A member's edge, or a set of them,* is the line of those edges. It shares
//!   it with what lies along one of them ([`SharedLines::along`]). The walls do
//!   not enter: the two upright edges of a half disc have the same two walls
//!   beside them, and neither holds any part of the other.
//! - *An edge that an earlier operation named as a seam or a set* is asked what
//!   that is asked, since its name cites the two walls or the set's edges still.
//!   But of the edges beside those walls only one that this operation made counts:
//!   an edge that ran along both of two that were there before would be named for
//!   the two, and not by the earlier name.

use std::collections::{BTreeMap, BTreeSet};

use topo::{Body, EdgeKey, FaceKey};

use super::role::{
    EntityKind, NameRef, RoleSeg, StableName, edge_line, wrapped_edge, wrapped_edge_mut,
};
use super::table::{EntityKey, EntityRef, Entry, NameTable};
use super::{merged, seam_pair};

/// Why an edge read here is live.
const LISTED: &str = "the body it was listed from holds it";

/// An operand's or a member's edge, as a name cites it.
pub(super) struct Cited<O> {
    /// Whose table names it.
    pub(super) of: O,
    /// Its name there.
    pub(super) name: NameRef,
    /// Whether the name is a tie's, so that it says no one edge.
    pub(super) tied: bool,
}

/// What a name takes from the edge that it cites, for the question whether
/// another edge has a part of that.
enum Line<O> {
    /// The edge itself: only what lies along it has a part of it.
    Edge,
    /// The line of two walls.
    Seam,
    /// The edges that a set lists.
    Set(Vec<(O, NameRef)>),
    /// A stretch, which the name says already.
    Stretch,
}

/// **What shares a line in one finished body**: read once over its groups of
/// edges, each the edges along one operand's or member's edge `M`, or along a
/// set of them.
pub(super) struct SharedLines<M, O> {
    /// By an edge, the others with the same two walls beside them.
    same_walls: BTreeMap<EdgeKey, BTreeSet<EdgeKey>>,
    /// The edges along one that an operand or a member has.
    carried: BTreeSet<EdgeKey>,
    /// Those of them between two planes, which meet in one line alone.
    one_line: BTreeSet<EdgeKey>,
    lines: BTreeMap<M, Line<O>>,
    /// How many groups lie along each edge.
    along: BTreeMap<M, usize>,
    /// How many lie along each edge that an operand's own names cite.
    along_cited: BTreeMap<(O, NameRef), usize>,
}

impl<M: Ord + Clone, O: Ord + Copy> SharedLines<M, O> {
    /// Over `body`, whose face holds the member faces that `holds` gives, and
    /// every group's edges, each as `cited` gives it.
    ///
    /// # Errors
    ///
    /// `cited`'s.
    pub(super) fn read<'h, 'g, T: geom_core::Real, K: Ord + 'h, E>(
        body: &Body<T>,
        holds: impl Fn(FaceKey) -> &'h BTreeSet<K>,
        groups: impl IntoIterator<Item = (&'g [M], &'g [EdgeKey])>,
        mut cited: impl FnMut(&M) -> Result<Cited<O>, E>,
    ) -> Result<Self, E>
    where
        M: 'g,
    {
        let same_walls = beside_the_same_walls(body, holds);
        let planar = |e: &EdgeKey| beside(body, *e).is_some_and(|(_, planar)| planar);
        let mut out = Self {
            one_line: same_walls.keys().copied().filter(planar).collect(),
            same_walls,
            carried: BTreeSet::new(),
            lines: BTreeMap::new(),
            along: BTreeMap::new(),
            along_cited: BTreeMap::new(),
        };
        for (group, edges) in groups {
            out.carried.extend(edges);
            let mut sources = BTreeSet::new();
            for m in group {
                *out.along.entry(m.clone()).or_insert(0) += 1;
                let Cited { of, name, tied } = cited(m)?;
                let line = edge_line(&name);
                let set = merged::constituents_through_wrappers(&line).map(|set| {
                    let edges = set.into_iter().map(|e| (of, edge_line(&NameRef::new(e))));
                    edges.collect::<Vec<_>>()
                });
                if !tied {
                    sources.extend(set.clone().unwrap_or_else(|| vec![(of, line.clone())]));
                }
                let cites = match set {
                    _ if line != name => Line::Stretch,
                    Some(set) => Line::Set(set),
                    None if seam_pair::seam_edge_sides(&name).is_some() => Line::Seam,
                    None => Line::Edge,
                };
                out.lines.insert(m.clone(), cites);
            }
            for source in sources {
                *out.along_cited.entry(source).or_insert(0) += 1;
            }
        }
        Ok(out)
    }

    /// The edges that have the same two walls beside them as another.
    pub(super) fn same_walls(&self) -> BTreeSet<EdgeKey> {
        self.same_walls.keys().copied().collect()
    }

    /// Whether another edge has the same two walls beside it as one of `edges`,
    /// the edges of a seam.
    pub(super) fn beside(&self, edges: &[EdgeKey]) -> bool {
        edges.iter().any(|e| self.same_walls.contains_key(e))
    }

    /// Whether another edge has a part of what the name of the group `edges`,
    /// along `group`, cites: another group lies along one of its edges, or has a
    /// part of the line that the edge's own name cites, a seam of an earlier
    /// operation or a set.
    ///
    /// Another edge can lie along an edge that such a set lists and no name say
    /// so: what a body hid of it from the first, and a later cut shows, is an
    /// edge between the set's two walls. Between two planes that is the set's
    /// line. *Not yet* where a wall is curved, since two walls can then meet in
    /// several lines
    /// (`work/borders/a-set-along-a-curved-wall-does-not-see-a-part-that-a-later-cut-shows.md`).
    pub(super) fn along(&self, group: &[M], edges: &[EdgeKey]) -> bool {
        let many = |n: Option<&usize>| n.is_some_and(|&groups| groups > 1);
        let made_beside = |e: &EdgeKey| {
            let others = self.same_walls.get(e).into_iter().flatten();
            others.into_iter().any(|f| !self.carried.contains(f))
        };
        group.iter().any(|m| {
            many(self.along.get(m))
                || match &self.lines[m] {
                    Line::Edge | Line::Stretch => false,
                    Line::Seam => edges.iter().any(made_beside),
                    Line::Set(set) => {
                        set.iter().any(|e| many(self.along_cited.get(e)))
                            || edges
                                .iter()
                                .any(|e| self.one_line.contains(e) && made_beside(e))
                    }
                }
        })
    }
}

/// **The edges of `body` that have the same two walls beside them as another**,
/// each with those others:
/// each face beside the one holds a member face in common with a face beside the
/// other, the two sides matched one to one. `holds` is the member faces whose
/// area each face holds.
///
/// Member faces that the same faces hold are read as one, so a face that many
/// flush members share is as cheap as a face of one.
fn beside_the_same_walls<'h, T: geom_core::Real, K: Ord + 'h>(
    body: &Body<T>,
    holds: impl Fn(FaceKey) -> &'h BTreeSet<K>,
) -> BTreeMap<EdgeKey, BTreeSet<EdgeKey>> {
    let mut holders: BTreeMap<&K, BTreeSet<FaceKey>> = BTreeMap::new();
    for (f, _) in body.faces() {
        for m in holds(f) {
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
        let (f, g) = super::emit_topo::live_edge_sides(body, e, LISTED);
        if f == g {
            continue;
        }
        for &p in parts.get(&f).into_iter().flatten() {
            for &q in parts.get(&g).into_iter().flatten() {
                along.entry((p.min(q), p.max(q))).or_default().insert(e);
            }
        }
    }
    let mut others: BTreeMap<EdgeKey, BTreeSet<EdgeKey>> = BTreeMap::new();
    for edges in along.values().filter(|edges| edges.len() > 1) {
        for e in edges {
            let rest = edges.iter().filter(|f| *f != e);
            others.entry(*e).or_default().extend(rest);
        }
    }
    others
}

/// The two faces beside an edge, and whether both are planes, so that they meet
/// in one line alone.
pub(crate) type Beside = ([FaceKey; 2], bool);

/// [`Beside`] of edge `e` of `body`; `None` where it is not live there.
pub(crate) fn beside<T: geom_core::Real>(body: &Body<T>, e: EdgeKey) -> Option<Beside> {
    let (f, g) = topo::readback::edge_sides(body, e).ok()?.faces();
    let plane = |f| matches!(body.face_surface(f), Ok(topo::Surface::Plane { .. }));
    Some(([f, g], plane(f) && plane(g)))
}

/// **The rows of `table` that share what the edge name `name` cites**, for an
/// offer where it denotes no one edge: the pieces there, whatever each of them is
/// named for.
///
/// They are the rows that lie along an edge that it cites; where it cites a seam,
/// the edges whose two faces share a source with that seam's two sides; and the
/// edges between the same two planes as one of the first, which no name need say
/// ([`SharedLines::along`]). `faces` gives [`Beside`] of an edge of the body of an
/// index. Later operations wrap a name, so each is read through its wrappers. A
/// table's edges are named after its faces' parents, so here the parents are read
/// off the names: an offer binds nothing.
pub(crate) fn rows_sharing<'t>(
    table: &'t NameTable,
    faces: impl Fn(u32, EdgeKey) -> Option<Beside>,
    name: &StableName,
) -> Vec<&'t StableName> {
    let cited = sources(&edge_line(&NameRef::new(name.clone())));
    let mut sides: Vec<[Vec<StableName>; 2]> = cited
        .iter()
        .filter_map(seam_pair::seam_edge_sides_carried)
        .map(|(a, b)| [sources(&a), sources(&b)])
        .collect();
    let shares = |one: &[StableName], other: &[StableName]| one.iter().any(|n| other.contains(n));
    let sides_of = |entry: &Entry| {
        let Entry::Unique(EntityRef {
            body,
            key: EntityKey::Edge(e),
        }) = *entry
        else {
            return None;
        };
        let of = |f| {
            let key = EntityKey::Face(f);
            table.name_of(&EntityRef { body, key }).map(sources)
        };
        let ([f, g], planar) = faces(body, e)?;
        Some(([of(f)?, of(g)?], planar))
    };
    let rows = || table.iter().filter(|(row, _)| row.kind == EntityKind::Edge);
    let mut out = Vec::new();
    for (row, entry) in rows() {
        let line = edge_line(&NameRef::new(row.clone()));
        if shares(&cited, &sources(&line)) {
            out.push(row);
            sides.extend(sides_of(entry).and_then(|(of, planar)| planar.then_some(of)));
        }
    }
    if sides.is_empty() {
        return out;
    }
    let beside = rows().filter(|(_, entry)| {
        sides_of(entry).is_some_and(|([f, g], _)| {
            sides
                .iter()
                .any(|[a, b]| (shares(a, &f) && shares(b, &g)) || (shares(a, &g) && shares(b, &f)))
        })
    });
    out.extend(beside.map(|(row, _)| row));
    out
}

/// The names that `name` is `Merged` of, or itself, each without the qualifiers
/// that say which piece of a thing one is.
fn sources(name: &StableName) -> Vec<StableName> {
    let whole = parent(name);
    let set = merged::constituents_through_wrappers(&whole);
    set.map_or_else(|| vec![whole], |set| set.iter().map(parent).collect())
}

/// A name without the qualifiers that say which piece of a thing one is, at
/// every depth of wrapping. A loop, since a name nests with no bound.
fn parent(name: &StableName) -> StableName {
    let mut wrappers = Vec::new();
    let mut at = name.clone();
    loop {
        while at.path.len() > 1 && matches!(at.path.last(), Some(RoleSeg::Fragment(_))) {
            at.path.pop();
        }
        let inner = match at.path.as_slice() {
            [seg] => wrapped_edge(seg).map(|inner| inner.name().clone()),
            _ => None,
        };
        let Some(inner) = inner else {
            break;
        };
        wrappers.push(core::mem::replace(&mut at, inner));
    }
    while let Some(mut wrapper) = wrappers.pop() {
        if let Some(slot) = wrapper.path.first_mut().and_then(wrapped_edge_mut) {
            *slot = NameRef::new(at);
        }
        at = wrapper;
    }
    at
}
