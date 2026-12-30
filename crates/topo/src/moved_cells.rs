//! **What each cell of a moved body is of the body before it.**
//!
//! An offset door keeps the topology and the keys of what it moves, but
//! where the move carries a cut of a round wall past what it met
//! ([`crate::cuts`]) the wall is parted anew: some cells are new and some
//! are gone. [`MovedCells`] is the one map from the moved body's keys back,
//! and every reader of a moved body by the old one's keys reads it. Where a
//! wall uses a flat face up ([`crate::used_up`]), the walls beside it meet in
//! an edge that the old body did not have. A move
//! that changed no topology hands back the identity, read the same way.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::Real;

use crate::body::Body;
use crate::cell::Cell;
use crate::entity::{EdgeKey, FaceKey, VertexKey};
use crate::geometry::SurfaceKey;

/// What a moved body's face is of the faces before the move. Each list is
/// sorted and holds no key twice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FaceOrigin {
    /// It is this face, and this face is it alone.
    Face(FaceKey),
    /// It is several faces in one: what parted them is gone.
    Whole(Vec<FaceKey>),
    /// It is a part of this face, or of these run together: at least one of
    /// them has another part elsewhere.
    PartOf(Vec<FaceKey>),
}

impl FaceOrigin {
    /// The face it is, where it is one.
    #[must_use]
    pub fn face(&self) -> Option<FaceKey> {
        match *self {
            Self::Face(face) => Some(face),
            Self::Whole(_) | Self::PartOf(_) => None,
        }
    }

    /// Every face it is, or is part of: at least one.
    #[must_use]
    pub fn faces(&self) -> &[FaceKey] {
        match self {
            Self::Face(face) => core::slice::from_ref(face),
            Self::Whole(faces) | Self::PartOf(faces) => faces,
        }
    }
}

/// What a moved body's edge is of the edges before the move. Each list is
/// sorted and holds no key twice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EdgeOrigin {
    /// It is this edge: it runs between the same two corners, or is laid along
    /// this cut and no other is. It is between the same two walls. The face that
    /// it borders on each can be the wall's next one, where a cut that parts them
    /// slid past the whole of it.
    Edge(EdgeKey),
    /// It is several edges in one: what parted them is gone.
    Whole(Vec<EdgeKey>),
    /// It is a part of the run these edges made, which is parted otherwise.
    PartOf(Vec<EdgeKey>),
    /// It is no edge that was: these two of the old faces, in key order, meet
    /// in it, and did not there. A face between them is used up
    /// ([`crate::used_up`]).
    Met([FaceKey; 2]),
}

impl EdgeOrigin {
    /// The edge it is, where it is one.
    #[must_use]
    pub fn edge(&self) -> Option<EdgeKey> {
        match *self {
            Self::Edge(edge) => Some(edge),
            Self::Whole(_) | Self::PartOf(_) | Self::Met(_) => None,
        }
    }

    /// Every edge it is, or is part of: none for one where two faces meet anew.
    #[must_use]
    pub fn edges(&self) -> &[EdgeKey] {
        match self {
            Self::Edge(edge) => core::slice::from_ref(edge),
            Self::Whole(edges) | Self::PartOf(edges) => edges,
            Self::Met(_) => &[],
        }
    }
}

/// What a moved body's vertex is of the body before the move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VertexOrigin {
    /// It is this vertex. Where a cut comes to end at a corner that stood, the
    /// two corners are one: the result's is the one that stood, and the cut's
    /// old end is among the cells that are gone.
    Vertex(VertexKey),
    /// It is new: `edge`, a cut of a round wall, meets `face` there, which
    /// it did not meet before. That is the face across the edge it ends on: of
    /// another surface, or, where that edge is inside its own wall, as the
    /// circle that two lengths of one rod share is, the wall's next face.
    Crossing {
        /// The cut.
        edge: EdgeKey,
        /// The face it meets. Where several are one there, one of them.
        face: FaceKey,
        /// Whether the cut starts there, running its own way, or ends.
        starts: bool,
    },
    /// It is no corner that was: these of the old faces, in key order, meet
    /// there, where a face between them is used up ([`crate::used_up`]).
    Met(Vec<FaceKey>),
}

impl VertexOrigin {
    /// The vertex it is, where it is one.
    #[must_use]
    pub fn vertex(&self) -> Option<VertexKey> {
        match *self {
            Self::Vertex(vertex) => Some(vertex),
            Self::Crossing { .. } | Self::Met(_) => None,
        }
    }
}

/// **What each cell of a moved body is of the body before it** (module
/// docs). A cell with no row is the old body's own under the same key. **A key
/// that both bodies hold says nothing alone**: a part of a wall can be under
/// the key of a face that it is not of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MovedCells {
    faces: BTreeMap<FaceKey, FaceOrigin>,
    edges: BTreeMap<EdgeKey, EdgeOrigin>,
    vertices: BTreeMap<VertexKey, VertexOrigin>,
    /// The old body's cells whose keys the moved one does not hold, its faces
    /// that no face of the moved one is of, and those whose key an edge or a
    /// corner that was made anew has.
    gone: BTreeSet<Cell>,
    /// [`Self::remade`].
    remade: bool,
}

impl MovedCells {
    /// Whether the move kept every cell under its key.
    #[must_use]
    pub fn is_identity(&self) -> bool {
        self.faces.is_empty()
            && self.edges.is_empty()
            && self.vertices.is_empty()
            && self.gone.is_empty()
            && !self.remade
    }

    /// **Whether a round wall came out otherwise than its cuts slid along**: a
    /// face of it parted, one with another or used up, or a cut with nothing
    /// left where it ran.
    #[must_use]
    pub fn remade(&self) -> bool {
        self.remade
    }

    /// What `moved` is of the old faces.
    #[must_use]
    pub fn face(&self, moved: FaceKey) -> FaceOrigin {
        self.faces
            .get(&moved)
            .cloned()
            .unwrap_or(FaceOrigin::Face(moved))
    }

    /// What `moved` is of the old edges.
    #[must_use]
    pub fn edge(&self, moved: EdgeKey) -> EdgeOrigin {
        self.edges
            .get(&moved)
            .cloned()
            .unwrap_or(EdgeOrigin::Edge(moved))
    }

    /// What `moved` is of the old body.
    #[must_use]
    pub fn vertex(&self, moved: VertexKey) -> VertexOrigin {
        self.vertices
            .get(&moved)
            .cloned()
            .unwrap_or(VertexOrigin::Vertex(moved))
    }

    /// **The moved body's faces that `old` became**, in key order: none where
    /// the move used it up, and several where it parted it.
    #[must_use]
    pub fn became(&self, old: FaceKey) -> Vec<FaceKey> {
        let of = |origin: &FaceOrigin| origin.faces().contains(&old);
        let rows = self.faces.iter().filter(|(_, origin)| of(origin));
        let told: Vec<FaceKey> = rows.map(|(&moved, _)| moved).collect();
        if told.is_empty() && !self.gone.contains(&Cell::Face(old)) {
            return vec![old];
        }
        told
    }

    /// This map and `other`'s together, two moves of one body that touch
    /// different solids of it.
    pub(crate) fn and(mut self, other: Self) -> Self {
        self.faces.extend(other.faces);
        self.edges.extend(other.edges);
        self.vertices.extend(other.vertices);
        self.gone.extend(other.gone);
        self.remade |= other.remade;
        self
    }

    /// This map, of a move of what `dropped` left of the body: the old body's
    /// cells that came off are gone from it, and what was made where they were
    /// is as `dropped` says.
    pub(crate) fn after(mut self, dropped: Dropped) -> Self {
        let edges = dropped.edges.into_iter();
        self.edges
            .extend(edges.map(|(edge, met)| (edge, EdgeOrigin::Met(met))));
        let corners = dropped.corners.into_iter();
        self.vertices
            .extend(corners.map(|(vertex, met)| (vertex, VertexOrigin::Met(met))));
        self.gone.extend(dropped.gone);
        self
    }

    /// `lineage` with the fate of every cell that did not keep its key: held
    /// by the cell it is, or divided into those that are part of it.
    pub(crate) fn state(&self, mut lineage: crate::Lineage) -> crate::Lineage {
        use crate::lineage::{Division, Fate, Holders};
        let mut held: BTreeMap<Cell, Cell> = BTreeMap::new();
        let mut parts: BTreeMap<Cell, Division> = BTreeMap::new();
        let mut part_of = |old: Cell, piece: Cell| {
            let part = parts.entry(old).or_insert_with(|| Division {
                pieces: Vec::new(),
                minted: Vec::new(),
                removed: Vec::new(),
            });
            part.pieces.push(piece);
        };
        for (&moved, origin) in &self.faces {
            for &old in origin.faces() {
                if matches!(origin, FaceOrigin::PartOf(_)) {
                    part_of(Cell::Face(old), Cell::Face(moved));
                } else {
                    held.insert(Cell::Face(old), Cell::Face(moved));
                }
            }
        }
        for (&moved, origin) in &self.edges {
            match origin {
                EdgeOrigin::Edge(old) => {
                    held.insert(Cell::Edge(*old), Cell::Edge(moved));
                }
                EdgeOrigin::Whole(old) => {
                    held.extend(old.iter().map(|&old| (Cell::Edge(old), Cell::Edge(moved))));
                }
                EdgeOrigin::PartOf(old) => {
                    for &old in old {
                        part_of(Cell::Edge(old), Cell::Edge(moved));
                    }
                }
                EdgeOrigin::Met(_) => {}
            }
        }
        for (&moved, origin) in &self.vertices {
            match origin {
                VertexOrigin::Vertex(old) => {
                    held.insert(Cell::Vertex(*old), Cell::Vertex(moved));
                }
                VertexOrigin::Crossing { edge, .. } => {
                    if let Some(part) = parts.get_mut(&Cell::Edge(*edge)) {
                        part.minted.push(Cell::Vertex(moved));
                    }
                }
                VertexOrigin::Met(_) => {}
            }
        }
        let cells: BTreeSet<Cell> = self
            .gone
            .iter()
            .chain(held.keys())
            .chain(parts.keys())
            .copied()
            .collect();
        for cell in cells {
            let fate = match (held.get(&cell), parts.remove(&cell)) {
                (Some(&by), None) => Fate::Held(Holders::one(by)),
                (None, Some(division)) => Fate::Divided(division),
                (Some(&by), Some(mut division)) => {
                    division.pieces.push(by);
                    Fate::Divided(division)
                }
                (None, None) => Fate::Removed,
            };
            lineage = lineage
                .with(cell, fate)
                .unwrap_or_else(|e| unreachable!("each cell is stated once: {e:?}"));
        }
        lineage
    }
}

/// **What taking a used-up face off a body made and took**
/// ([`crate::used_up`]). What is made keeps the key of a cell that is gone.
#[derive(Clone, Debug, Default)]
pub(crate) struct Dropped {
    /// Each edge made, and the two faces that meet in it, in key order.
    pub(crate) edges: BTreeMap<EdgeKey, [FaceKey; 2]>,
    /// Each corner made, and the faces that meet there, in key order.
    pub(crate) corners: BTreeMap<VertexKey, Vec<FaceKey>>,
    /// The cells that came off.
    pub(crate) gone: BTreeSet<Cell>,
}

impl Dropped {
    /// This, and then `next`, of the body that this left.
    pub(crate) fn then(mut self, next: Self) -> Self {
        self.edges
            .retain(|&edge, _| !next.gone.contains(&Cell::Edge(edge)));
        self.corners
            .retain(|&vertex, _| !next.gone.contains(&Cell::Vertex(vertex)));
        self.edges.extend(next.edges);
        self.corners.extend(next.corners);
        self.gone.extend(next.gone);
        self
    }
}

/// A corner that a line of cuts was laid to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NewCorner {
    /// The corner that the line had there. It is this one, unless it still
    /// stands: where two lines ended at one corner and part, one keeps it.
    pub(crate) was: Option<VertexKey>,
    /// The old cut that ends there, and its wall.
    pub(crate) edge: EdgeKey,
    pub(crate) chart: SurfaceKey,
    /// Whether the cut starts there, running its own way.
    pub(crate) starts: bool,
}

/// **What a move does to the cells it parts anew**, written as it does it.
/// [`Trace::cells`] reads [`MovedCells`] off it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Trace {
    /// Each part of a wall that was laid anew, and the old faces it is of.
    pub(crate) faces: BTreeMap<FaceKey, BTreeSet<FaceKey>>,
    /// Each old face beside a cut that came off, and the face that stood for
    /// all of its wall meanwhile.
    pub(crate) walls: BTreeMap<FaceKey, FaceKey>,
    /// Each corner a cut was laid to that is under no old key.
    pub(crate) corners: BTreeMap<VertexKey, NewCorner>,
    /// The old corners, each pair in order, that passed each other along
    /// their edge.
    pub(crate) passed: BTreeSet<[VertexKey; 2]>,
    /// Each edge split or joined, and the old edges it lies along.
    runs: BTreeMap<EdgeKey, BTreeSet<EdgeKey>>,
    /// Each edge that a split made, and the edge it was split from.
    stems: BTreeMap<EdgeKey, EdgeKey>,
    /// Each edge laid, and the old cuts that ran along it.
    laid: BTreeMap<EdgeKey, BTreeSet<EdgeKey>>,
    /// Whether some cut has nothing laid where it ran.
    pub(crate) lost: bool,
}

impl Trace {
    fn run(&self, edge: EdgeKey) -> BTreeSet<EdgeKey> {
        self.runs
            .get(&edge)
            .cloned()
            .unwrap_or_else(|| [edge].into())
    }

    /// An old edge that `edge` lies along.
    pub(crate) fn edge(&self, edge: EdgeKey) -> EdgeKey {
        self.run(edge).first().copied().unwrap_or(edge)
    }

    /// The edge that `edge` was before anything was split. On the body
    /// before the move, the edge that `edge` was joined into.
    pub(crate) fn stem(&self, edge: EdgeKey) -> EdgeKey {
        if let Some(&stem) = self.stems.get(&edge) {
            return stem;
        }
        let into = self.runs.iter().find(|(_, run)| run.contains(&edge));
        match into {
            Some((&kept, _)) if !self.runs.contains_key(&edge) => self.stem(kept),
            _ => edge,
        }
    }

    /// `edge` was split, its second part `second`.
    pub(crate) fn split(&mut self, edge: EdgeKey, second: EdgeKey) {
        let run = self.run(edge);
        self.stems.insert(second, self.stem(edge));
        self.runs.insert(second, run.clone());
        self.runs.insert(edge, run);
    }

    /// The edge `gone` went into `kept`.
    pub(crate) fn joined(&mut self, (kept, gone): (EdgeKey, EdgeKey)) {
        let mut run = self.run(kept);
        run.extend(self.run(gone));
        self.runs.remove(&gone);
        self.runs.insert(kept, run);
    }

    /// `edge` was laid along the old `cuts`.
    pub(crate) fn lay(&mut self, edge: EdgeKey, cuts: BTreeSet<EdgeKey>) {
        self.laid.insert(edge, cuts);
    }

    /// The map from `after`, the moved body, to `before`.
    ///
    /// # Errors
    ///
    /// A cut of which no face lies across where it ends now.
    pub(crate) fn cells<T: Real>(
        &self,
        before: &Body<T>,
        after: &Body<T>,
    ) -> Result<MovedCells, EdgeKey> {
        let vertices = self.vertices(before, after)?;
        let mut edges = self.arcs(before, after, &vertices);
        edges.extend(self.cuts());
        edges.retain(|&moved, origin| *origin != EdgeOrigin::Edge(moved));
        let faces: BTreeMap<FaceKey, FaceOrigin> = (self.faces.iter())
            .map(|(&part, of)| (part, self.origin(of)))
            .filter(|(part, origin)| *origin != FaceOrigin::Face(*part))
            .collect();
        let gone = |cell: Cell, there: bool| (!there).then_some(cell);
        // A wall's old face is there where a part is of it, whoever has its
        // key.
        let is_there = |k: &FaceKey| match self.walls.contains_key(k) {
            true => self.faces.values().any(|of| of.contains(k)),
            false => after.get_face(*k).is_some(),
        };
        let gone: BTreeSet<Cell> = (before.faces())
            .filter_map(|(k, _)| gone(Cell::Face(k), is_there(&k)))
            .chain(
                before
                    .edges()
                    .filter_map(|(k, _)| gone(Cell::Edge(k), after.get_edge(k).is_some())),
            )
            .chain(
                before
                    .vertices()
                    .filter_map(|(k, _)| gone(Cell::Vertex(k), after.get_vertex(k).is_some())),
            )
            .collect();
        let used_up = |f: &FaceKey| gone.contains(&Cell::Face(*f));
        let one = |origin: &FaceOrigin| origin.face().is_some();
        let remade = self.lost || self.walls.keys().any(used_up) || !faces.values().all(one);
        Ok(MovedCells {
            faces,
            edges,
            vertices,
            gone,
            remade,
        })
    }

    /// What a part of a wall that is of the old faces `of` is.
    ///
    /// A face that no other part is of is whole there.
    fn origin(&self, of: &BTreeSet<FaceKey>) -> FaceOrigin {
        let parts = |f: &FaceKey| self.faces.values().filter(|of| of.contains(f)).count();
        let whole = of.iter().all(|f| parts(f) == 1);
        match (of.first(), of.len()) {
            (Some(&face), 1) if whole => FaceOrigin::Face(face),
            _ if whole => FaceOrigin::Whole(of.iter().copied().collect()),
            _ => FaceOrigin::PartOf(of.iter().copied().collect()),
        }
    }

    /// The old faces that `face` is of.
    fn faces(&self, face: FaceKey) -> BTreeSet<FaceKey> {
        self.faces
            .get(&face)
            .cloned()
            .unwrap_or_else(|| [face].into())
    }

    /// The first of the old faces that `face` is of.
    fn a_face(&self, face: FaceKey) -> FaceKey {
        self.faces
            .get(&face)
            .and_then(|of| of.first().copied())
            .unwrap_or(face)
    }

    /// The old face that stands for the side of an edge that `old` is on: the
    /// same one for every face of a wall that the cuts alone part.
    fn side(&self, old: FaceKey) -> FaceKey {
        self.walls.get(&old).copied().unwrap_or(old)
    }

    /// What each corner is that a cut was laid to.
    fn vertices<T: Real>(
        &self,
        before: &Body<T>,
        after: &Body<T>,
    ) -> Result<BTreeMap<VertexKey, VertexOrigin>, EdgeKey> {
        let live = |v: &VertexKey| after.get_vertex(*v).is_some();
        self.corners
            .iter()
            .filter(|(v, _)| live(v))
            .map(|(&v, corner)| {
                let NewCorner {
                    was,
                    edge,
                    chart,
                    starts,
                } = *corner;
                let origin = match was.filter(|old| !live(old)) {
                    Some(old) => VertexOrigin::Vertex(old),
                    None => {
                        let there: BTreeSet<FaceKey> = after
                            .faces_of_vertex_linked(v)
                            .into_iter()
                            .flat_map(|f| self.faces(f))
                            .collect();
                        let off_the_wall =
                            |f: &FaceKey| before.get_face(*f).is_some_and(|f| f.surface != chart);
                        let own = self.beside(after, v, edge);
                        let mut across = there.iter().copied();
                        let face = across
                            .clone()
                            .find(off_the_wall)
                            .or_else(|| across.find(|f| !own.contains(f)))
                            .ok_or(edge)?;
                        VertexOrigin::Crossing { edge, face, starts }
                    }
                };
                Ok((v, origin))
            })
            .collect()
    }

    /// The old faces beside what was laid along `cut` and ends at `v`.
    fn beside<T: Real>(&self, after: &Body<T>, v: VertexKey, cut: EdgeKey) -> BTreeSet<FaceKey> {
        let ends = |edge| {
            after
                .edge_vertices(edge)
                .is_some_and(|(a, b)| a == v || b == v)
        };
        self.laid
            .iter()
            .filter(|&(&edge, cuts)| cuts.contains(&cut) && ends(edge))
            .flat_map(|(&edge, _)| crate::wedge_reach::edge_faces(after, edge))
            .flat_map(|f| self.faces(f))
            .collect()
    }

    /// What each edge that was laid is of the cuts before.
    ///
    /// A cut that one laid edge alone runs along, and that runs along no
    /// other, is that edge, wherever it ends now.
    fn cuts(&self) -> impl Iterator<Item = (EdgeKey, EdgeOrigin)> {
        self.laid.iter().map(|(&edge, cuts)| {
            let alone = |cut: &EdgeKey| self.laid.values().filter(|c| c.contains(cut)).count() == 1;
            let whole = cuts.iter().all(alone);
            let origin = match (cuts.first(), cuts.len()) {
                (Some(&cut), 1) if whole => EdgeOrigin::Edge(cut),
                _ if whole => EdgeOrigin::Whole(cuts.iter().copied().collect()),
                _ => EdgeOrigin::PartOf(cuts.iter().copied().collect()),
            };
            (edge, origin)
        })
    }

    /// What each edge that was split or joined is.
    ///
    /// The old edges and the new ones that lie along each other make runs.
    /// In a run:
    ///
    /// - a new edge between two corners that one old edge ran between, the
    ///   same way, is that edge, unless the two passed each other;
    /// - of those left, one alone is all the old ones left, and one of
    ///   several is a part of them.
    fn arcs<T: Real>(
        &self,
        before: &Body<T>,
        after: &Body<T>,
        vertices: &BTreeMap<VertexKey, VertexOrigin>,
    ) -> BTreeMap<EdgeKey, EdgeOrigin> {
        let mut along: Vec<(BTreeSet<EdgeKey>, Vec<EdgeKey>)> = Vec::new();
        for (&edge, old) in &self.runs {
            if after.get_edge(edge).is_none() {
                continue;
            }
            let (mut run, mut new) = (old.clone(), vec![edge]);
            along.retain(|(r, n)| {
                let apart = r.is_disjoint(&run);
                if !apart {
                    run.extend(r);
                    new.extend(n);
                }
                apart
            });
            along.push((run, new));
        }
        let was = |v: VertexKey| match vertices.get(&v) {
            Some(origin) => origin.vertex(),
            None => Some(v),
        };
        let mut out = BTreeMap::new();
        for (run, new) in along {
            let mut old: Vec<(EdgeKey, Arc)> = run
                .into_iter()
                .map(|e| (e, Arc::of(before, before, e, |f| self.side(f), Some)))
                .collect();
            let mut new: Vec<(EdgeKey, Arc)> = new
                .into_iter()
                .map(|e| {
                    (
                        e,
                        Arc::of(before, after, e, |f| self.side(self.a_face(f)), was),
                    )
                })
                .collect();
            let stands = |arc: &Arc| {
                let ends = arc.ends.map(|mut ends| {
                    ends.sort();
                    ends
                });
                ends.is_some_and(|ends| !self.passed.contains(&ends))
            };
            let one = |of: &[(EdgeKey, Arc)], arc: &Arc| {
                let mut found = of
                    .iter()
                    .filter(|(_, a)| a.ends == arc.ends)
                    .map(|(e, _)| *e);
                found.next().filter(|_| found.next().is_none())
            };
            let told: Vec<(EdgeKey, EdgeKey)> = new
                .iter()
                .filter(|(edge, arc)| stands(arc) && one(&new, arc) == Some(*edge))
                .filter_map(|(edge, arc)| Some((*edge, one(&old, arc)?)))
                .collect();
            for (edge, is) in told {
                out.insert(edge, EdgeOrigin::Edge(is));
                new.retain(|(e, _)| *e != edge);
                old.retain(|(e, _)| *e != is);
            }
            let left: Vec<EdgeKey> = old.iter().map(|(e, _)| *e).collect();
            for (edge, _) in &new {
                let origin = match (&left[..], new.len()) {
                    ([one], 1) => EdgeOrigin::Edge(*one),
                    (_, 1) => EdgeOrigin::Whole(left.clone()),
                    _ => EdgeOrigin::PartOf(left.clone()),
                };
                out.insert(*edge, origin);
            }
        }
        out
    }
}

/// An edge of a wall's rim as the body before the move has it.
#[derive(Clone, Copy, Debug)]
struct Arc {
    /// Its corners there, from the one that its half on the first of its two
    /// charts leaves, where both were there.
    ends: Option<[VertexKey; 2]>,
}

impl Arc {
    /// `edge` of `body`, whose faces and corners `face` and `vertex` name on
    /// `before`.
    fn of<T: Real>(
        before: &Body<T>,
        body: &Body<T>,
        edge: EdgeKey,
        face: impl Fn(FaceKey) -> FaceKey,
        vertex: impl Fn(VertexKey) -> Option<VertexKey>,
    ) -> Self {
        let faces = crate::wedge_reach::edge_faces(body, edge).map(face);
        let (a, b) = crate::query::edge_ends(body, edge);
        let mut ends = [a, b];
        let [plus, minus] = faces.map(|f| (before.get_face(f).map(|f| f.surface), f));
        if minus < plus {
            ends.reverse();
        }
        let [a, b] = ends.map(vertex);
        Self {
            ends: a.zip(b).map(|(a, b)| [a, b]),
        }
    }
}
