//! **What each cell of a moved body is of the body before it.**
//!
//! An offset door keeps the topology and the keys of what it moves, but
//! where the move carries a cut of a round wall past what it met
//! ([`crate::cuts`]) the wall is parted anew: some cells are new and some
//! are gone. [`MovedCells`] is the one map from the moved body's keys back,
//! and every reader of a moved body by the old one's keys reads it. A move
//! that changed no topology hands back the identity, read the same way.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::Real;

use crate::body::Body;
use crate::cell::Cell;
use crate::entity::{EdgeKey, FaceKey, VertexKey};
use crate::geometry::SurfaceKey;

/// What a moved body's edge is of the edges before the move. Each list is
/// sorted and holds no key twice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EdgeOrigin {
    /// It is this edge.
    Edge(EdgeKey),
    /// It is several edges in one: what parted them is gone.
    Whole(Vec<EdgeKey>),
    /// It is a part of the run these edges made, which is parted otherwise.
    PartOf(Vec<EdgeKey>),
}

impl EdgeOrigin {
    /// The edge it is, where it is one.
    #[must_use]
    pub fn edge(&self) -> Option<EdgeKey> {
        match *self {
            Self::Edge(edge) => Some(edge),
            Self::Whole(_) | Self::PartOf(_) => None,
        }
    }

    /// Every edge it is, or is part of.
    #[must_use]
    pub fn edges(&self) -> &[EdgeKey] {
        match self {
            Self::Edge(edge) => core::slice::from_ref(edge),
            Self::Whole(edges) | Self::PartOf(edges) => edges,
        }
    }
}

/// What a moved body's vertex is of the body before the move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertexOrigin {
    /// It is this vertex.
    Vertex(VertexKey),
    /// It is new: `edge`, a cut of a round wall, meets `face` there, which
    /// it did not meet before.
    Crossing {
        /// The cut.
        edge: EdgeKey,
        /// The face it meets.
        face: FaceKey,
        /// Whether the cut starts there, running its own way, or ends.
        starts: bool,
    },
}

impl VertexOrigin {
    /// The vertex it is, where it is one.
    #[must_use]
    pub fn vertex(&self) -> Option<VertexKey> {
        match *self {
            Self::Vertex(vertex) => Some(vertex),
            Self::Crossing { .. } => None,
        }
    }
}

/// **What each cell of a moved body is of the body before it** (module
/// docs). A cell with no row is the old body's own under the same key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MovedCells {
    faces: BTreeMap<FaceKey, FaceKey>,
    edges: BTreeMap<EdgeKey, EdgeOrigin>,
    vertices: BTreeMap<VertexKey, VertexOrigin>,
    /// The old body's cells that the moved one does not hold.
    gone: BTreeSet<Cell>,
}

impl MovedCells {
    /// Whether the move kept every cell under its key.
    #[must_use]
    pub fn is_identity(&self) -> bool {
        self.faces.is_empty()
            && self.edges.is_empty()
            && self.vertices.is_empty()
            && self.gone.is_empty()
    }

    /// The face that `moved` is.
    #[must_use]
    pub fn face(&self, moved: FaceKey) -> FaceKey {
        self.faces.get(&moved).copied().unwrap_or(moved)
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
            .copied()
            .unwrap_or(VertexOrigin::Vertex(moved))
    }

    /// The moved body's face that `old` became. A move parts a wall into the
    /// faces it had, so there is always one.
    #[must_use]
    pub fn moved_face(&self, old: FaceKey) -> FaceKey {
        self.faces
            .iter()
            .find(|&(_, &o)| o == old)
            .map_or(old, |(&moved, _)| moved)
    }

    /// This map and `other`'s together, two moves of one body that touch
    /// different solids of it.
    pub(crate) fn and(mut self, other: Self) -> Self {
        self.faces.extend(other.faces);
        self.edges.extend(other.edges);
        self.vertices.extend(other.vertices);
        self.gone.extend(other.gone);
        self
    }

    /// `lineage` with the fate of every cell that did not keep its key: held
    /// by the cell it is, or divided into those that are part of it.
    pub(crate) fn state(&self, mut lineage: crate::Lineage) -> crate::Lineage {
        use crate::lineage::{Division, Fate, Holders};
        let mut held: BTreeMap<Cell, Cell> = BTreeMap::new();
        let mut parts: BTreeMap<Cell, Division> = BTreeMap::new();
        for (&moved, &old) in &self.faces {
            held.insert(Cell::Face(old), Cell::Face(moved));
        }
        for (&moved, origin) in &self.edges {
            match origin {
                EdgeOrigin::Edge(old) => {
                    held.insert(Cell::Edge(*old), Cell::Edge(moved));
                }
                EdgeOrigin::Whole(old) | EdgeOrigin::PartOf(old) => {
                    for &old in old {
                        let part = parts.entry(Cell::Edge(old)).or_insert_with(|| Division {
                            pieces: Vec::new(),
                            minted: Vec::new(),
                            removed: Vec::new(),
                        });
                        part.pieces.push(Cell::Edge(moved));
                    }
                }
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

/// One edge laid on a line, in the line's order.
#[derive(Clone, Debug)]
pub(crate) struct Laid {
    pub(crate) edge: EdgeKey,
    /// The cuts that ran along it, and whether each runs the line's way.
    pub(crate) pieces: Vec<(EdgeKey, bool)>,
    /// Where it starts and ends, along the line.
    pub(crate) ends: [VertexKey; 2],
}

/// A line of cuts that was taken off and laid again.
#[derive(Clone, Debug)]
pub(crate) struct LineTrace {
    pub(crate) chart: SurfaceKey,
    /// The corners the cuts ended at, along the line.
    pub(crate) ended: Vec<VertexKey>,
    pub(crate) laid: Vec<Laid>,
}

/// **What a move does to the cells it parts anew**, written as it does it.
/// [`Trace::cells`] reads [`MovedCells`] off it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Trace {
    /// Each new face, and the old one it is.
    pub(crate) faces: BTreeMap<FaceKey, FaceKey>,
    /// Each edge split or joined, and the old edges it lies along.
    runs: BTreeMap<EdgeKey, BTreeSet<EdgeKey>>,
    pub(crate) lines: Vec<LineTrace>,
}

impl Trace {
    fn run(&self, edge: EdgeKey) -> BTreeSet<EdgeKey> {
        self.runs
            .get(&edge)
            .cloned()
            .unwrap_or_else(|| [edge].into())
    }

    /// The old face that `face` is.
    pub(crate) fn face(&self, face: FaceKey) -> FaceKey {
        self.faces.get(&face).copied().unwrap_or(face)
    }

    /// An old edge that `edge` lies along.
    pub(crate) fn edge(&self, edge: EdgeKey) -> EdgeKey {
        let laid = self.lines.iter().flat_map(|l| &l.laid);
        let cut = laid
            .filter(|l| l.edge == edge)
            .find_map(|l| l.pieces.first());
        cut.map(|p| p.0)
            .or_else(|| self.run(edge).first().copied())
            .unwrap_or(edge)
    }

    /// `edge` was split, its second part `second`.
    pub(crate) fn split(&mut self, edge: EdgeKey, second: EdgeKey) {
        let run = self.run(edge);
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

    /// `joins` were made on the body before everything written so far.
    pub(crate) fn joined_before(&mut self, joins: &[(EdgeKey, EdgeKey)]) {
        let mut before = Self::default();
        for &join in joins {
            before.joined(join);
        }
        for run in self.runs.values_mut() {
            *run = run.iter().flat_map(|&e| before.run(e)).collect();
        }
        for (edge, run) in before.runs {
            self.runs.entry(edge).or_insert(run);
        }
    }

    /// The map from `after`, the moved body, to `before`.
    pub(crate) fn cells<T: Real>(&self, before: &Body<T>, after: &Body<T>) -> MovedCells {
        if self.lines.is_empty() {
            return MovedCells::default();
        }
        let mut out = MovedCells {
            faces: self.faces.clone(),
            edges: self.edges(before, after),
            vertices: self.vertices(before, after),
            gone: BTreeSet::new(),
        };
        out.faces.retain(|moved, old| moved != old);
        out.edges
            .retain(|&moved, origin| *origin != EdgeOrigin::Edge(moved));
        out.vertices
            .retain(|&moved, origin| *origin != VertexOrigin::Vertex(moved));
        let gone = |cell: Cell, there: bool| (!there).then_some(cell);
        out.gone = before
            .faces()
            .filter_map(|(k, _)| gone(Cell::Face(k), after.get_face(k).is_some()))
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
        out
    }

    /// The old faces beside `edge`, sorted.
    fn beside<T: Real>(&self, body: &Body<T>, edge: EdgeKey, moved: bool) -> Vec<FaceKey> {
        let mut faces: Vec<FaceKey> = crate::wedge_reach::edge_faces(body, edge)
            .into_iter()
            .map(|f| if moved { self.face(f) } else { f })
            .collect();
        faces.sort_unstable();
        faces
    }

    /// What each edge that was laid, split or joined is.
    ///
    /// The old edges and the new ones that lie along each other make runs.
    /// In a run that is in no more parts than it was, a new edge between two
    /// faces that one old edge of it alone was between is that edge. Any
    /// other is all of the run's edges, or a part of them.
    fn edges<T: Real>(&self, before: &Body<T>, after: &Body<T>) -> BTreeMap<EdgeKey, EdgeOrigin> {
        let laid = self.lines.iter().flat_map(|l| &l.laid);
        let mut along: Vec<(BTreeSet<EdgeKey>, Vec<EdgeKey>)> = Vec::new();
        for (edge, old) in laid
            .map(|l| (l.edge, l.pieces.iter().map(|p| p.0).collect()))
            .chain(self.runs.iter().map(|(&e, run)| (e, run.clone())))
            .filter(|(e, _)| after.get_edge(*e).is_some())
        {
            let (mut run, mut new): (BTreeSet<EdgeKey>, _) = (old, vec![edge]);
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
        let mut out = BTreeMap::new();
        for (run, new) in along {
            let old: Vec<EdgeKey> = run.into_iter().collect();
            if let ([one], [edge]) = (&old[..], &new[..]) {
                out.insert(*edge, EdgeOrigin::Edge(*one));
                continue;
            }
            let was: Vec<_> = old.iter().map(|&e| self.beside(before, e, false)).collect();
            let is: Vec<_> = new.iter().map(|&e| self.beside(after, e, true)).collect();
            for (&edge, faces) in new.iter().zip(&is) {
                let mut same = old.iter().zip(&was).filter(|(_, f)| *f == faces);
                let alone = crate::cuts::mutant(8) || is.iter().filter(|f| *f == faces).count() == 1;
                let origin = match (same.next(), same.next()) {
                    (Some((&one, _)), None) if alone && (new.len() <= old.len() || crate::cuts::mutant(18)) => {
                        EdgeOrigin::Edge(one)
                    }
                    _ if new.len() == 1 => EdgeOrigin::Whole(old.clone()),
                    _ => EdgeOrigin::PartOf(old.clone()),
                };
                out.insert(edge, origin);
            }
        }
        out
    }

    /// What each corner of the laid lines is.
    ///
    /// A line that meets a wall as many times as it did ends at the corners
    /// it ended at, in their order. One that meets it another number of times
    /// ends at new ones.
    fn vertices<T: Real>(
        &self,
        before: &Body<T>,
        after: &Body<T>,
    ) -> BTreeMap<VertexKey, VertexOrigin> {
        let mut out = BTreeMap::new();
        let chart_of = |face: FaceKey| before.get_face(face).map(|f| f.surface);
        for line in &self.lines {
            // Every wall across at a corner, and one face of it there.
            let across = |body: &Body<T>, v: VertexKey, moved: bool| {
                let mut walls: BTreeMap<SurfaceKey, FaceKey> = BTreeMap::new();
                for face in body.faces_of_vertex_linked(v) {
                    let face = if moved { self.face(face) } else { face };
                    if let Some(chart) = chart_of(face).filter(|&c| c != line.chart) {
                        let held = walls.entry(chart).or_insert(face);
                        *held = (*held).min(face);
                    }
                }
                walls
            };
            let mut were: BTreeMap<SurfaceKey, Vec<VertexKey>> = BTreeMap::new();
            for &v in &line.ended {
                for chart in across(before, v, false).into_keys() {
                    were.entry(chart).or_default().push(v);
                }
            }
            let mut are: BTreeMap<SurfaceKey, Vec<(VertexKey, VertexOrigin)>> = BTreeMap::new();
            let mut met = BTreeSet::new();
            for laid in &line.laid {
                let Some(&(edge, forward)) = laid.pieces.first() else {
                    continue;
                };
                for (v, first) in laid.ends.into_iter().zip([true, false]) {
                    if !met.insert(v) {
                        continue;
                    }
                    for (chart, face) in across(after, v, true) {
                        let new = VertexOrigin::Crossing {
                            edge,
                            face,
                            starts: (first == forward) != crate::cuts::mutant(24),
                        };
                        are.entry(chart).or_default().push((v, new));
                    }
                }
            }
            for (chart, now) in are {
                let then = were.get(&chart).map_or(&[][..], |v| &v[..]);
                for (k, &(v, new)) in now.iter().enumerate() {
                    let origin = if before.get_vertex(v).is_some() {
                        VertexOrigin::Vertex(v)
                    } else if then.len() == now.len() && !crate::cuts::mutant(7) {
                        VertexOrigin::Vertex(then[k])
                    } else {
                        new
                    };
                    out.entry(v).or_insert(origin);
                }
            }
        }
        out
    }
}
