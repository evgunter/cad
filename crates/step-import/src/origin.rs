//! **What each cell of the finished body is, said of the file**
//! ([`CellOrigins`]): for every face, edge and vertex, the entity that
//! states it, the entities import merged or joined into it, the entity
//! import divided and which piece of it the cell is, or the cell it was
//! made for and as what.
//!
//! # Where an answer comes from
//!
//! The import works on the file's own entity ids: a shell
//! ([`crate::entities::SolidSpec`]) keys its faces, edges and vertices by
//! them, and a normalization that adds an edge or a vertex numbers it past
//! every id the file states. Each such mint is written down where it is
//! made ([`Made`]). The finished shell is then read off once
//! ([`shell_origins`]), and the answers follow the cells by key: through
//! the assembly, the closing merge and join, and each graft. Nothing is
//! matched by geometry.
//!
//! # What an answer holds
//!
//! Entity ids, chart directions, numbers the file states (a knot by its
//! place in the file's list of distinct knots) and other answers: no float
//! and no arena key. So one file read one way gives the same answers
//! whatever else is in the document. An id alone is a cell of one solid as
//! its record states it, so the scope of an answer is the instance it is
//! under ([`CellOrigin::instance`]).
//!
//! **An answer is what the cell is, and not what import did to it**, so
//! it has one form ([`Divided`]). Import divides an edge where another
//! face's seam ends on it, and its closing join can take that division back:
//! the edge is then the file's edge, as if it had not been divided. Pieces
//! of one edge that meet end to end are one piece, all of an edge is
//! [`EdgeSource::Whole`], and all the pieces of one face are
//! [`FaceSource::Stated`].
//!
//! **Where two causes make one cell, a fixed order says which it is
//! answered by**:
//!
//! - Of several faces that share it, the first in the shell's face list,
//!   which is the file's order. This decides [`VertexOrigin::Singular`],
//!   [`Division::Seam`] and, on an edge between two divided faces,
//!   [`Division::KnotLine`].
//! - A division at one of an edge's own knots comes before one at a knot
//!   line, and a line in `u` before one in `v`.
//!
//! [`Division::KnotLine`]'s `crossing` counts along the edge, which the
//! file's geometry fixes.

use std::collections::{BTreeMap, BTreeSet};

use topo::{Body, EdgeKey, FaceKey, VertexKey};

use crate::entities::{EdgeUse, SolidSpec};
use crate::error::StepImportError;

/// Which singular point of a face's surface a vertex is, on the surface as
/// import reads it: where a spline patch is read as a sphere
/// ([`crate::NormalizationKind::SurfacePromotion`]), that sphere's axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SingularPoint {
    /// The pole of a sphere that its axis points to.
    North,
    /// The pole of a sphere opposite its axis.
    South,
    /// A cone's apex.
    Apex,
}

/// A parameter of a spline surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KnotDirection {
    /// The surface's first parameter.
    U,
    /// Its second.
    V,
}

/// **An iso line that import divided a face along**
/// ([`crate::NormalizationKind::FaceSplitAtC0Knot`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KnotLine {
    /// The `ADVANCED_FACE` divided.
    pub face: u64,
    /// The direction the knot belongs to: the line holds this parameter
    /// at the knot's value.
    pub direction: KnotDirection,
    /// Which knot, as its place, from 0, in the surface's list of distinct
    /// knots in that direction.
    pub knot: usize,
}

/// The side of a [`KnotLine`] a piece of the face lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KnotSide {
    /// Below the knot's value.
    Below,
    /// Above it.
    Above,
}

/// A face of the body.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FaceOrigin {
    /// One face of the file, or a piece of one.
    Of(FaceSource),
    /// Several that import merged into it
    /// ([`crate::NormalizationKind::MergedFaces`]): two or more. A divided
    /// face that it holds every piece of is there whole. Where it holds
    /// some of the pieces, each is there as itself, though no edge parts
    /// them now: which side of each knot line the merged face lies on is
    /// what tells it from the rest of the divided one.
    Merged(BTreeSet<FaceSource>),
}

/// A face of the file, or what import divided one into.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FaceSource {
    /// The whole `ADVANCED_FACE`.
    Stated(u64),
    /// A piece of the `ADVANCED_FACE` `of`, told from the others by the
    /// lines that part it from them and by the stretches it keeps of the
    /// face's own boundary. Each such stretch bounds one piece, or two where
    /// the face lies on both sides of its edge.
    Piece {
        /// The face divided.
        of: u64,
        /// The knot lines on the piece's boundary, and the side of each it
        /// lies on.
        borders: BTreeSet<(KnotLine, KnotSide)>,
        /// The face's own edges, or the runs of them, on the piece's
        /// boundary, each as long as the piece has it.
        keeps: BTreeSet<EdgeSource>,
    },
}

/// An edge of the body.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EdgeOrigin {
    /// One edge, or a piece of one.
    Of(EdgeSource),
    /// Several that import joined end to end
    /// ([`crate::NormalizationKind::JoinedEdges`]): two or more edges, or
    /// runs of one that do not meet.
    Joined(BTreeSet<EdgeSource>),
}

/// An edge, or a run of one that import divided.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EdgeSource {
    /// All of it.
    Whole(WholeEdge),
    /// A part of it from one of its divisions to another, told by the
    /// vertices at its two ends, in the direction its curve runs. On a closed
    /// edge it can run through the vertex the edge starts at.
    Piece {
        /// The edge divided.
        of: WholeEdge,
        /// Where the piece starts and ends.
        ends: Box<[VertexOrigin; 2]>,
    },
}

/// An edge as it was first: the file's, or one that import made for a
/// face.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WholeEdge {
    /// The `EDGE_CURVE`.
    Stated(u64),
    /// The seam of a face that the file states without one
    /// ([`crate::NormalizationKind::SeamlessPeriodicBand`]).
    Seam {
        /// The `ADVANCED_FACE`.
        face: u64,
    },
    /// The edge from pole to pole of a whole sphere that the file states
    /// without edges ([`crate::NormalizationKind::EdgeFreeSphere`]).
    Meridian {
        /// The `ADVANCED_FACE`.
        face: u64,
    },
    /// The edge that ties a pole or an apex inside a face to its boundary
    /// ([`crate::NormalizationKind::ChartSingularityVertex`]).
    Wrap {
        /// The `ADVANCED_FACE`.
        face: u64,
        /// The point it runs to.
        to: SingularPoint,
    },
    /// A stretch of a line that import divided a face along, between two
    /// pieces of the face. One line can cross a face in several stretches,
    /// so the ends say which.
    KnotLine {
        /// The line.
        line: KnotLine,
        /// Where the stretch starts and ends, up the line's parameter.
        ends: Box<[VertexOrigin; 2]>,
    },
}

/// A vertex of the body. A `VERTEX_POINT` that no edge ends at (the one
/// bound of a whole sphere, a `VERTEX_LOOP`) is no cell of the body, so
/// no answer is it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VertexOrigin {
    /// The `VERTEX_POINT`.
    Stated(u64),
    /// A pole or an apex that import made a vertex
    /// ([`crate::NormalizationKind::ChartSingularityVertex`],
    /// [`crate::NormalizationKind::EdgeFreeSphere`]), said of the first face
    /// of the shell that holds it.
    Singular {
        /// The `ADVANCED_FACE`.
        face: u64,
        /// Which point of its surface.
        point: SingularPoint,
    },
    /// Where import divided an edge.
    Division {
        /// The edge.
        edge: WholeEdge,
        /// What divides it there.
        at: Division,
    },
}

/// Why import divided an edge at a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Division {
    /// Its own curve has no derivative there
    /// ([`crate::NormalizationKind::EdgeSplitAtC0Knot`]).
    CurveKnot {
        /// Which knot, as its place, from 0, in the curve's list of
        /// distinct knots.
        knot: usize,
    },
    /// A line that import divided a face along crosses it: the first line to
    /// divide it there, by the module's order (*Where two causes make one
    /// cell*).
    KnotLine {
        /// The line.
        line: KnotLine,
        /// Which of the edge's divisions by that line this is, from 0 in
        /// the direction the edge's curve runs.
        crossing: usize,
    },
    /// The seam that import gave a face ends on it: the first such face of
    /// the shell, where two seams end at one point.
    Seam {
        /// The `ADVANCED_FACE`.
        face: u64,
    },
    /// The edge that import ran to a face's pole or apex starts on it.
    Wrap {
        /// The `ADVANCED_FACE`.
        face: u64,
        /// The point that edge runs to.
        to: SingularPoint,
    },
}

/// One cell's answer, and the copy of a solid it is under.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CellOrigin<O> {
    /// Index into [`crate::StepImport::instances`]: the solid the cell is
    /// of, and the placements that put it there.
    pub instance: usize,
    /// What the cell is of that solid's record.
    pub origin: O,
}

/// **What each cell of an imported body is, said of the file** (module
/// docs). It answers for every face, edge and vertex of
/// [`crate::StepImport::Solid`]'s body and for no other key, and no two
/// cells of one kind in one instance have the same answer: the one door that
/// makes one ([`CellOrigins::of`]) refuses the import otherwise.
#[derive(Clone, Debug)]
pub struct CellOrigins {
    faces: BTreeMap<FaceKey, CellOrigin<FaceOrigin>>,
    edges: BTreeMap<EdgeKey, CellOrigin<EdgeOrigin>>,
    vertices: BTreeMap<VertexKey, CellOrigin<VertexOrigin>>,
}

impl CellOrigins {
    /// The table of `body`, from each instance's own in order. Refuses,
    /// naming `solid`, a solid record of the file, where the answers are not
    /// one for each live cell, or where two cells have the same.
    pub(crate) fn of(
        body: &Body<f64>,
        instances: Vec<SolidOrigins>,
        solid: u64,
    ) -> Result<Self, StepImportError> {
        let mut table = Self {
            faces: BTreeMap::new(),
            edges: BTreeMap::new(),
            vertices: BTreeMap::new(),
        };
        for (instance, cells) in instances.into_iter().enumerate() {
            let SolidOrigins {
                faces,
                edges,
                vertices,
            } = cells;
            fn under<K: Ord, O>(
                instance: usize,
                cells: BTreeMap<K, O>,
            ) -> impl Iterator<Item = (K, CellOrigin<O>)> {
                cells
                    .into_iter()
                    .map(move |(key, origin)| (key, CellOrigin { instance, origin }))
            }
            table.faces.extend(under(instance, faces));
            table.edges.extend(under(instance, edges));
            table.vertices.extend(under(instance, vertices));
        }
        let total = keys_are(body.faces().map(|(k, _)| k), &table.faces)
            && keys_are(body.edges().map(|(k, _)| k), &table.edges)
            && keys_are(body.vertices().map(|(k, _)| k), &table.vertices);
        if !total {
            return Err(StepImportError::Topology {
                id: solid,
                what: "internal: the finished body's cells are not the ones the import knows \
                       the file's entities of",
            });
        }
        let what = if !distinct(&table.faces) {
            "internal: two faces of the finished body are the same face of the file, or the same \
             piece of one, so a selection of either could not say which"
        } else if !distinct(&table.edges) {
            "internal: two edges of the finished body are the same edge of the file, or the same \
             piece of one, so a selection of either could not say which"
        } else if !distinct(&table.vertices) {
            "internal: two vertices of the finished body are the same vertex of the file, or the \
             same division of an edge, so a selection of either could not say which"
        } else {
            return Ok(table);
        };
        Err(StepImportError::Topology { id: solid, what })
    }

    /// What face `key` is; `None` for a key that is no face of the body.
    #[must_use]
    pub fn face(&self, key: FaceKey) -> Option<&CellOrigin<FaceOrigin>> {
        self.faces.get(&key)
    }

    /// What edge `key` is; `None` for a key that is no edge of the body.
    #[must_use]
    pub fn edge(&self, key: EdgeKey) -> Option<&CellOrigin<EdgeOrigin>> {
        self.edges.get(&key)
    }

    /// What vertex `key` is; `None` for a key that is no vertex of the
    /// body.
    #[must_use]
    pub fn vertex(&self, key: VertexKey) -> Option<&CellOrigin<VertexOrigin>> {
        self.vertices.get(&key)
    }

    /// Every face of the body, by key.
    pub fn faces(&self) -> impl Iterator<Item = (FaceKey, &CellOrigin<FaceOrigin>)> {
        self.faces.iter().map(|(&k, o)| (k, o))
    }

    /// Every edge of the body, by key.
    pub fn edges(&self) -> impl Iterator<Item = (EdgeKey, &CellOrigin<EdgeOrigin>)> {
        self.edges.iter().map(|(&k, o)| (k, o))
    }

    /// Every vertex of the body, by key.
    pub fn vertices(&self) -> impl Iterator<Item = (VertexKey, &CellOrigin<VertexOrigin>)> {
        self.vertices.iter().map(|(&k, o)| (k, o))
    }
}

/// Whether `cells` holds an answer for each of `keys` and for no other.
fn keys_are<K: Ord, O>(keys: impl Iterator<Item = K>, cells: &BTreeMap<K, O>) -> bool {
    keys.collect::<BTreeSet<K>>().iter().eq(cells.keys())
}

/// Whether no two of `cells` have one answer.
fn distinct<K, O: Ord>(cells: &BTreeMap<K, O>) -> bool {
    let mut seen = BTreeSet::new();
    cells.values().all(|answer| seen.insert(answer))
}

impl FaceSource {
    /// The `ADVANCED_FACE` it is of.
    #[must_use]
    pub fn record(&self) -> u64 {
        match *self {
            Self::Stated(id) | Self::Piece { of: id, .. } => id,
        }
    }
}

impl EdgeSource {
    /// The edge it is, or is a piece of.
    #[must_use]
    pub fn whole(&self) -> &WholeEdge {
        let (Self::Whole(of) | Self::Piece { of, .. }) = self;
        of
    }
}

impl FaceOrigin {
    /// The faces of the file it holds area of: one, or each that import
    /// merged.
    pub fn sources(&self) -> impl Iterator<Item = &FaceSource> {
        let (one, several) = match self {
            Self::Of(source) => (Some(source), None),
            Self::Merged(sources) => (None, Some(sources)),
        };
        one.into_iter().chain(several.into_iter().flatten())
    }

    /// `self` and `other` as one merged face, not yet in its one form
    /// ([`Divided::face`]).
    fn merged(self, other: Self) -> Self {
        let set = |o: Self| match o {
            Self::Of(source) => BTreeSet::from([source]),
            Self::Merged(sources) => sources,
        };
        let mut all = set(self);
        all.extend(set(other));
        Self::Merged(all)
    }
}

impl EdgeOrigin {
    /// The edges it runs along: one, or each that import joined.
    pub fn sources(&self) -> impl Iterator<Item = &EdgeSource> {
        let (one, several) = match self {
            Self::Of(source) => (Some(source), None),
            Self::Joined(sources) => (None, Some(sources)),
        };
        one.into_iter().chain(several.into_iter().flatten())
    }

    /// `self` and `other` as one joined edge, not yet in its one form
    /// ([`Divided::edge`]).
    fn joined(self, other: Self) -> Self {
        let set = |o: Self| match o {
            Self::Of(source) => BTreeSet::from([source]),
            Self::Joined(sources) => sources,
        };
        let mut all = set(self);
        all.extend(set(other));
        Self::Joined(all)
    }
}

/// The answers for one solid's own body, by its keys.
#[derive(Clone, Debug, Default)]
pub(crate) struct SolidOrigins {
    pub(crate) faces: BTreeMap<FaceKey, FaceOrigin>,
    pub(crate) edges: BTreeMap<EdgeKey, EdgeOrigin>,
    pub(crate) vertices: BTreeMap<VertexKey, VertexOrigin>,
}

impl SolidOrigins {
    /// The least `ADVANCED_FACE` that `faces` hold area of, which keys a
    /// ledger record about them.
    pub(crate) fn least_face(&self, faces: impl IntoIterator<Item = FaceKey>) -> Option<u64> {
        faces
            .into_iter()
            .filter_map(|f| self.faces.get(&f))
            .flat_map(FaceOrigin::sources)
            .map(FaceSource::record)
            .min()
    }

    /// Follows one merged run: the kept face holds what each absorbed one
    /// held, and the edges and vertices between them are gone. Refuses,
    /// naming the record `solid`, where one of the faces has no answer.
    pub(crate) fn merge(
        &mut self,
        solid: u64,
        group: &topo::MergedGroup,
    ) -> Result<(), StepImportError> {
        for &gone in &group.absorbed {
            unite(&mut self.faces, group.kept, gone, FaceOrigin::merged).ok_or(
                StepImportError::Topology {
                    id: solid,
                    what: "internal: the closing merge took a face into another, and the import \
                           does not know what one of them is of the file",
                },
            )?;
        }
        for edge in &group.killed_edges {
            self.edges.remove(edge);
        }
        for vertex in &group.killed_vertices {
            self.vertices.remove(vertex);
        }
        Ok(())
    }

    /// Follows one join: the kept edge runs along what the other did, and
    /// the vertex between them is gone. Refuses, naming the record `solid`,
    /// where either edge has no answer.
    pub(crate) fn join(
        &mut self,
        solid: u64,
        join: &topo::EdgeJoin,
    ) -> Result<(), StepImportError> {
        unite(&mut self.edges, join.kept, join.gone, EdgeOrigin::joined).ok_or(
            StepImportError::Topology {
                id: solid,
                what: "internal: the closing join ran an edge on along another, and the import \
                       does not know what one of them is of the file",
            },
        )?;
        self.vertices.remove(&join.vertex);
        Ok(())
    }

    /// Puts each answer that a merge or a join made in its one form, once
    /// all of them are followed.
    pub(crate) fn settle(&mut self, divided: &Divided) -> Result<(), StepImportError> {
        for origin in self.faces.values_mut() {
            if let FaceOrigin::Merged(sources) = origin {
                *origin = divided.face(std::mem::take(sources));
            }
        }
        for origin in self.edges.values_mut() {
            if let EdgeOrigin::Joined(sources) = origin {
                *origin = divided.edge(std::mem::take(sources))?;
            }
        }
        Ok(())
    }

    /// The same answers under the keys a graft gave the cells. A cell the
    /// graft did not carry has no answer, which [`CellOrigins::of`] refuses.
    pub(crate) fn grafted(&self, keys: &topo::GraftKeys) -> Self {
        fn rekey<K: Ord + Copy, O: Clone>(
            cells: &BTreeMap<K, O>,
            to: impl Fn(K) -> Option<K>,
        ) -> BTreeMap<K, O> {
            cells
                .iter()
                .filter_map(|(&k, origin)| Some((to(k)?, origin.clone())))
                .collect()
        }
        Self {
            faces: rekey(&self.faces, |k| keys.face(k)),
            edges: rekey(&self.edges, |k| keys.edge(k)),
            vertices: rekey(&self.vertices, |k| keys.vertex(k)),
        }
    }

    /// Takes over `other`'s answers, which are of other cells of the same
    /// body.
    pub(crate) fn absorb(&mut self, other: Self) {
        self.faces.extend(other.faces);
        self.edges.extend(other.edges);
        self.vertices.extend(other.vertices);
    }
}

/// Makes `kept` hold what it and `gone` do, as `one` says it; `None` where
/// either has no answer.
fn unite<K: Ord, O>(
    cells: &mut BTreeMap<K, O>,
    kept: K,
    gone: K,
    one: impl FnOnce(O, O) -> O,
) -> Option<()> {
    let gone = cells.remove(&gone)?;
    let held = cells.remove(&kept)?;
    cells.insert(kept, one(held, gone));
    Some(())
}

/// **What import divided one shell's edges and faces into**, which says
/// when pieces of one are all of it, or one longer piece.
pub(crate) struct Divided {
    /// The shell's record.
    solid: u64,
    /// The two ends of each piece of each divided edge, from the edge's
    /// start to its end.
    edges: BTreeMap<WholeEdge, Vec<[VertexOrigin; 2]>>,
    /// How many pieces each divided face is in.
    faces: BTreeMap<u64, usize>,
}

impl Divided {
    /// A face that holds `sources`, in its one form.
    fn face(&self, sources: BTreeSet<FaceSource>) -> FaceOrigin {
        let mut held: BTreeMap<u64, usize> = BTreeMap::new();
        for source in &sources {
            *held.entry(source.record()).or_default() += 1;
        }
        let mut sources: BTreeSet<FaceSource> = sources
            .into_iter()
            .map(|source| {
                let id = source.record();
                if self.faces.get(&id) == Some(&held[&id]) {
                    FaceSource::Stated(id)
                } else {
                    source
                }
            })
            .collect();
        match (sources.len(), sources.pop_first()) {
            (1, Some(one)) => FaceOrigin::Of(one),
            (_, first) => FaceOrigin::Merged(first.into_iter().chain(sources).collect()),
        }
    }

    /// An edge that runs along `sources`, in its one form.
    fn edge(&self, sources: BTreeSet<EdgeSource>) -> Result<EdgeOrigin, StepImportError> {
        let mut runs = self.runs(sources)?;
        Ok(match (runs.len(), runs.pop_first()) {
            (1, Some(one)) => EdgeOrigin::Of(one),
            (_, first) => EdgeOrigin::Joined(first.into_iter().chain(runs).collect()),
        })
    }

    /// `sources` with the pieces of each edge that follow one another along
    /// it as one: all of the edge, or a piece from the start of the first to
    /// the end of the last. A closed edge's first piece follows its last.
    fn runs(&self, sources: BTreeSet<EdgeSource>) -> Result<BTreeSet<EdgeSource>, StepImportError> {
        let mut runs = BTreeSet::new();
        let mut held: BTreeMap<WholeEdge, BTreeSet<usize>> = BTreeMap::new();
        for source in sources {
            let EdgeSource::Piece { of, ends } = source else {
                runs.insert(source);
                continue;
            };
            let at = self
                .edges
                .get(&of)
                .and_then(|pieces| pieces.iter().position(|piece| *piece == *ends))
                .ok_or(StepImportError::Topology {
                    id: self.solid,
                    what: "internal: a piece of an edge is none of those the import divided the \
                           edge into",
                })?;
            held.entry(of).or_default().insert(at);
        }
        for (of, held) in held {
            let pieces = &self.edges[&of];
            if held.len() == pieces.len() {
                runs.insert(EdgeSource::Whole(of));
                continue;
            }
            let last = pieces.len() - 1;
            let closed = pieces[0][0] == pieces[last][1];
            let after = |at: usize| {
                if at < last {
                    Some(at + 1)
                } else {
                    closed.then_some(0)
                }
            };
            let followed: BTreeSet<usize> = held.iter().filter_map(|&at| after(at)).collect();
            for &first in held.difference(&followed) {
                let mut end = first;
                while let Some(next) = after(end).filter(|next| held.contains(next)) {
                    end = next;
                }
                runs.insert(EdgeSource::Piece {
                    of: of.clone(),
                    ends: Box::new([pieces[first][0].clone(), pieces[end][1].clone()]),
                });
            }
        }
        Ok(runs)
    }
}

/// What a mint made a whole edge for.
#[derive(Clone, Copy, Debug)]
pub(crate) enum MadeEdge {
    /// [`WholeEdge::Seam`].
    Seam { face: u64 },
    /// [`WholeEdge::Meridian`].
    Meridian { face: u64 },
    /// [`WholeEdge::Wrap`].
    Wrap { face: u64, to: SingularPoint },
    /// [`WholeEdge::KnotLine`], with the vertices it was minted between.
    KnotLine { line: KnotLine, ends: [u64; 2] },
}

/// What a vertex inside an edge was made for.
#[derive(Clone, Copy, Debug)]
pub(crate) enum MadeAt {
    /// [`Division::CurveKnot`].
    CurveKnot { knot: usize },
    /// [`Division::KnotLine`]: which crossing it is follows from where the
    /// edge's other divisions stand, so it is read when the shell is
    /// finished.
    KnotLine(KnotLine),
    /// [`Division::Seam`].
    Seam { face: u64 },
    /// [`Division::Wrap`].
    Wrap { face: u64, to: SingularPoint },
    /// [`VertexOrigin::Singular`]: the point lies on the edge, and is the
    /// face's.
    Singular { face: u64, point: SingularPoint },
}

/// What a minted vertex is.
#[derive(Clone, Copy, Debug)]
enum MadeVertex {
    /// A pole or an apex on no edge that was there.
    Singular { face: u64, point: SingularPoint },
    /// A division of the edge `edge` (itself perhaps a piece).
    On { edge: u64, at: MadeAt },
}

/// **What the import added to one shell**: every edge and vertex numbered
/// past the file's own, and every edge it divided.
#[derive(Debug, Default)]
pub(crate) struct Made {
    /// The least id a mint takes: every smaller one is the file's.
    first: u64,
    edges: BTreeMap<u64, MadeEdge>,
    vertices: BTreeMap<u64, MadeVertex>,
    /// Each divided edge's pieces, from its start to its end.
    pieces: BTreeMap<u64, Vec<u64>>,
    /// The edge each piece was cut from.
    cut_from: BTreeMap<u64, u64>,
}

impl Made {
    /// Nothing made yet, in a file whose ids all lie below `first`.
    pub(crate) fn past(first: u64) -> Self {
        Self {
            first,
            ..Self::default()
        }
    }

    /// The edge `id` was made as `what`.
    pub(crate) fn edge(&mut self, id: u64, what: MadeEdge) {
        self.edges.insert(id, what);
    }

    /// The vertex `id` was made as the singular point `point` of `face`.
    pub(crate) fn singular(&mut self, id: u64, face: u64, point: SingularPoint) {
        self.vertices
            .insert(id, MadeVertex::Singular { face, point });
    }

    /// The edge `edge` was divided into `pieces`, from its start to its
    /// end, at `vertices`, each with what divides it there.
    pub(crate) fn divided(
        &mut self,
        edge: u64,
        pieces: &[u64],
        vertices: impl IntoIterator<Item = (u64, MadeAt)>,
    ) {
        for &piece in pieces {
            self.cut_from.insert(piece, edge);
        }
        self.pieces.insert(edge, pieces.to_vec());
        for (vertex, at) in vertices {
            self.vertices.insert(vertex, MadeVertex::On { edge, at });
        }
    }

    /// The edges that were divided and are no piece themselves.
    fn divided_edges(&self) -> impl Iterator<Item = u64> {
        let whole = |id: &u64| !self.cut_from.contains_key(id);
        self.pieces.keys().copied().filter(whole)
    }

    /// The whole edge `edge` is, or is a piece of.
    fn whole_of(&self, edge: u64) -> u64 {
        let mut at = edge;
        while let Some(&from) = self.cut_from.get(&at) {
            at = from;
        }
        at
    }

    /// The pieces the whole edge `edge` is in now, from its start to its
    /// end.
    fn pieces_of(&self, edge: u64) -> Vec<u64> {
        match self.pieces.get(&edge) {
            None => vec![edge],
            Some(pieces) => pieces.iter().flat_map(|&p| self.pieces_of(p)).collect(),
        }
    }
}

/// The answers of one finished shell, by the ids it is keyed by.
pub(crate) struct ShellOrigins {
    /// One for each of the shell's faces, in its order.
    pub(crate) faces: Vec<FaceSource>,
    pub(crate) edges: BTreeMap<u64, EdgeSource>,
    pub(crate) vertices: BTreeMap<u64, VertexOrigin>,
    pub(crate) divided: Divided,
}

/// Reads the finished shell `solid` off. A mint that wrote nothing down
/// refuses, naming the shell.
pub(crate) fn shell_origins(solid: &SolidSpec) -> Result<ShellOrigins, StepImportError> {
    let reader = Reader { solid };
    let mut stated: BTreeMap<u64, usize> = BTreeMap::new();
    for face in &solid.faces {
        *stated.entry(face.id).or_default() += 1;
    }
    stated.retain(|_, pieces| *pieces > 1);
    let divided = Divided {
        solid: solid.id,
        edges: solid
            .made
            .divided_edges()
            .map(|e| Ok((reader.whole(e)?, reader.divisions(e)?)))
            .collect::<Result<_, StepImportError>>()?,
        faces: stated,
    };
    Ok(ShellOrigins {
        faces: solid
            .faces
            .iter()
            .map(|face| match divided.faces.get(&face.id) {
                None => Ok(FaceSource::Stated(face.id)),
                Some(_) => reader.piece(face, &divided),
            })
            .collect::<Result<_, _>>()?,
        edges: solid
            .edges
            .keys()
            .map(|&e| Ok((e, reader.edge(e)?)))
            .collect::<Result<_, StepImportError>>()?,
        vertices: solid
            .vertices
            .keys()
            .map(|&v| Ok((v, reader.vertex(v)?)))
            .collect::<Result<_, StepImportError>>()?,
        divided,
    })
}

/// Whether a use that walks an iso line up its parameter bounds the piece
/// below the line, on a face whose boundary runs as `drawn` in its chart,
/// where the line lies along `v` = constant exactly when `along_v`: the left
/// of a use that runs in `+u` is above it, and of one in `+v` below it.
pub(crate) fn up_is_below(drawn: geom_brep::PolygonOrientation, along_v: bool) -> bool {
    drawn.interior_is_on(!along_v)
}

/// Reads ids of a finished shell as answers. Each answer cites only ids
/// minted before it, so the reading ends.
struct Reader<'a> {
    solid: &'a SolidSpec,
}

impl Reader<'_> {
    fn unknown(&self) -> StepImportError {
        StepImportError::Topology {
            id: self.solid.id,
            what: "internal: the import added a cell to this shell and did not say what for",
        }
    }

    /// The piece of a divided face that `face` is.
    fn piece(
        &self,
        face: &crate::entities::FaceSpec,
        divided: &Divided,
    ) -> Result<FaceSource, StepImportError> {
        let mut borders = BTreeSet::new();
        let mut keeps = BTreeSet::new();
        for &EdgeUse { edge, forward } in face.loops.iter().flat_map(|l| &l.uses) {
            match self.edge(edge)? {
                EdgeSource::Whole(WholeEdge::KnotLine { line, .. })
                | EdgeSource::Piece {
                    of: WholeEdge::KnotLine { line, .. },
                    ..
                } => {
                    // A stretch runs up its line, and so does each piece.
                    let along_v = line.direction == KnotDirection::V;
                    let side = if forward == up_is_below(face.drawn(), along_v) {
                        KnotSide::Below
                    } else {
                        KnotSide::Above
                    };
                    borders.insert((line, side));
                }
                kept => {
                    keeps.insert(kept);
                }
            }
        }
        Ok(FaceSource::Piece {
            of: face.id,
            borders,
            keeps: divided.runs(keeps)?,
        })
    }

    /// The two ends of each piece of the whole edge `id`, along it.
    fn divisions(&self, id: u64) -> Result<Vec<[VertexOrigin; 2]>, StepImportError> {
        let pieces = self.solid.made.pieces_of(id).into_iter();
        pieces.map(|piece| self.ends(piece)).collect()
    }

    /// What the edge `id` starts and ends at.
    fn ends(&self, id: u64) -> Result<[VertexOrigin; 2], StepImportError> {
        let spec = self.solid.edges.get(&id).ok_or_else(|| self.unknown())?;
        Ok([self.vertex(spec.start)?, self.vertex(spec.end)?])
    }

    fn edge(&self, id: u64) -> Result<EdgeSource, StepImportError> {
        let whole = self.solid.made.whole_of(id);
        let of = self.whole(whole)?;
        if whole == id {
            return Ok(EdgeSource::Whole(of));
        }
        Ok(EdgeSource::Piece {
            of,
            ends: Box::new(self.ends(id)?),
        })
    }

    /// The undivided edge `id`.
    fn whole(&self, id: u64) -> Result<WholeEdge, StepImportError> {
        Ok(match self.solid.made.edges.get(&id) {
            None if id < self.solid.made.first => WholeEdge::Stated(id),
            None => return Err(self.unknown()),
            Some(&MadeEdge::Seam { face }) => WholeEdge::Seam { face },
            Some(&MadeEdge::Meridian { face }) => WholeEdge::Meridian { face },
            Some(&MadeEdge::Wrap { face, to }) => WholeEdge::Wrap { face, to },
            Some(&MadeEdge::KnotLine { line, ends: [a, b] }) => WholeEdge::KnotLine {
                line,
                ends: Box::new([self.vertex(a)?, self.vertex(b)?]),
            },
        })
    }

    fn vertex(&self, id: u64) -> Result<VertexOrigin, StepImportError> {
        let made = &self.solid.made;
        let (edge, at) = match made.vertices.get(&id) {
            None if id < made.first => return Ok(VertexOrigin::Stated(id)),
            None => return Err(self.unknown()),
            Some(&MadeVertex::Singular { face, point }) => {
                return Ok(VertexOrigin::Singular { face, point });
            }
            Some(&MadeVertex::On { edge, at }) => (made.whole_of(edge), at),
        };
        let at = match at {
            MadeAt::Singular { face, point } => {
                return Ok(VertexOrigin::Singular { face, point });
            }
            MadeAt::CurveKnot { knot } => Division::CurveKnot { knot },
            MadeAt::Seam { face } => Division::Seam { face },
            MadeAt::Wrap { face, to } => Division::Wrap { face, to },
            MadeAt::KnotLine(line) => Division::KnotLine {
                line,
                crossing: self.crossing(edge, line, id),
            },
        };
        Ok(VertexOrigin::Division {
            edge: self.whole(edge)?,
            at,
        })
    }

    /// How many of the divisions of the whole edge `edge` by `line` come
    /// before the vertex `id` along it.
    fn crossing(&self, edge: u64, line: KnotLine, id: u64) -> usize {
        let made = &self.solid.made;
        made.pieces_of(edge)
            .iter()
            .map(|piece| self.solid.edges[piece].end)
            .take_while(|&end| end != id)
            .filter(|end| {
                matches!(
                    made.vertices.get(end),
                    Some(&MadeVertex::On { at: MadeAt::KnotLine(l), .. }) if l == line
                )
            })
            .count()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::entities::EdgeSpec;
    use crate::normalize::surgery::{Place, Split, split_edge};
    use geom_core::Point3;

    const LINE: KnotLine = KnotLine {
        face: 3,
        direction: KnotDirection::U,
        knot: 2,
    };

    /// The edge `10` from `1` to `2` along x, in a file whose ids lie below
    /// 100.
    fn one_edge() -> SolidSpec {
        let at = |x| Point3::new(x, 0.0, 0.0);
        let edge = EdgeSpec {
            start: 1,
            end: 2,
            carrier: geom::Curve3::Line(geom::Line {
                origin: at(0.0),
                dir: geom_core::UnitVec3::exact_x(),
            }),
            t0: 0.0,
            t1: 1.0,
            reversed: false,
            curve: None,
        };
        SolidSpec {
            id: 1,
            faces: Vec::new(),
            edges: BTreeMap::from([(10, edge)]),
            vertices: BTreeMap::from([(1, at(0.0)), (2, at(1.0))]),
            surfaces: BTreeMap::new(),
            made: Made::past(100),
        }
    }

    /// Where one line crosses an edge twice, the crossings are told by their
    /// order along the edge, whichever import made first and whatever other
    /// line divides the edge between them; and every piece, of a piece too, is a
    /// piece of the file's edge.
    #[test]
    fn a_line_that_crosses_an_edge_twice_is_counted_along_the_edge() {
        let mut solid = one_edge();
        let mut next = 100;
        let mut mint = || {
            next += 1;
            next
        };
        let mut cut = |solid: &mut SolidSpec, edge, t: f64, why| {
            let at = Place::At(Point3::new(t, 0.0, 0.0));
            let Split { vertices, pieces } =
                split_edge(solid, edge, &[(t, at, why)], &mut mint).unwrap();
            (vertices[0], pieces)
        };
        let (late, pieces) = cut(&mut solid, 10, 0.75, MadeAt::KnotLine(LINE));
        let other = KnotLine { knot: 3, ..LINE };
        let (between, pieces) = cut(&mut solid, pieces[0], 0.5, MadeAt::KnotLine(other));
        let (early, pieces) = cut(&mut solid, pieces[0], 0.25, MadeAt::KnotLine(LINE));

        let of = shell_origins(&solid).unwrap();
        let on = |at| VertexOrigin::Division {
            edge: WholeEdge::Stated(10),
            at,
        };
        let crossing = |line, crossing| on(Division::KnotLine { line, crossing });
        assert_eq!(of.vertices[&early], crossing(LINE, 0));
        assert_eq!(of.vertices[&between], crossing(other, 0));
        assert_eq!(of.vertices[&late], crossing(LINE, 1));
        assert_eq!(
            of.edges[&pieces[1]],
            EdgeSource::Piece {
                of: WholeEdge::Stated(10),
                ends: Box::new([crossing(LINE, 0), crossing(other, 0)]),
            }
        );
        assert_eq!(of.edges.len(), 4);
    }

    /// A piece of a divided face is told by every line on its boundary and by
    /// every edge that it keeps.
    #[test]
    fn a_piece_says_every_line_and_every_edge_round_it() {
        use crate::entities::{BoundRole, FaceSpec, LoopSpec};
        let mut solid = one_edge();
        let edge = solid.edges[&10].clone();
        let other = KnotLine {
            direction: KnotDirection::V,
            ..LINE
        };
        for (id, line) in [(101, LINE), (102, other)] {
            solid.edges.insert(id, edge.clone());
            let ends = [1, 2];
            solid.made.edge(id, MadeEdge::KnotLine { line, ends });
        }
        solid.edges.insert(11, edge);
        let face = |edges: &[u64]| FaceSpec {
            id: 3,
            record: 40,
            sense: true,
            loops: vec![LoopSpec {
                role: BoundRole::Outer,
                uses: edges
                    .iter()
                    .map(|&edge| EdgeUse {
                        edge,
                        forward: true,
                    })
                    .collect(),
            }],
        };
        solid.faces = vec![face(&[10, 101, 11, 102]), face(&[101])];
        let whole = |id| EdgeSource::Whole(WholeEdge::Stated(id));
        // A use up a line of constant `u` keeps its face, on its left,
        // below the line; up one of constant `v`, above it.
        assert_eq!(
            shell_origins(&solid).unwrap().faces[0],
            FaceSource::Piece {
                of: 3,
                borders: [(LINE, KnotSide::Below), (other, KnotSide::Above)].into(),
                keeps: [whole(10), whole(11)].into(),
            }
        );
    }

    /// The vertex at `edge`'s own knot `knot`.
    fn at_knot(edge: u64, knot: usize) -> VertexOrigin {
        VertexOrigin::Division {
            edge: WholeEdge::Stated(edge),
            at: Division::CurveKnot { knot },
        }
    }

    /// The piece of `edge` from `start` to `end`.
    fn piece(edge: u64, start: &VertexOrigin, end: &VertexOrigin) -> EdgeSource {
        EdgeSource::Piece {
            of: WholeEdge::Stated(edge),
            ends: Box::new([start.clone(), end.clone()]),
        }
    }

    /// The piece of face `3` on `side` of the line at `knot`.
    fn strip(knot: usize, side: KnotSide) -> FaceSource {
        FaceSource::Piece {
            of: 3,
            borders: BTreeSet::from([(KnotLine { knot, ..LINE }, side)]),
            keeps: BTreeSet::new(),
        }
    }

    /// The edge `10` open and `20` closed, each in four pieces, and the face
    /// `3` in three.
    fn divided() -> (Divided, [Vec<EdgeSource>; 2]) {
        let round = |edge: u64, start: u64, end: u64| {
            let mut at = vec![VertexOrigin::Stated(start)];
            at.extend((1..4).map(|knot| at_knot(edge, knot)));
            at.push(VertexOrigin::Stated(end));
            at
        };
        let (open, closed) = (round(10, 1, 2), round(20, 5, 5));
        let ends = |at: &[VertexOrigin]| -> Vec<[VertexOrigin; 2]> {
            at.windows(2)
                .map(|w| [w[0].clone(), w[1].clone()])
                .collect()
        };
        let pieces = |edge: u64, at: &[VertexOrigin]| -> Vec<EdgeSource> {
            at.windows(2).map(|w| piece(edge, &w[0], &w[1])).collect()
        };
        let of = Divided {
            solid: 1,
            edges: BTreeMap::from([
                (WholeEdge::Stated(10), ends(&open)),
                (WholeEdge::Stated(20), ends(&closed)),
            ]),
            faces: BTreeMap::from([(3, 3)]),
        };
        (of, [pieces(10, &open), pieces(20, &closed)])
    }

    /// Pieces of one edge that follow one another are one piece, whichever
    /// were joined first; all of them are the edge; and round a closed edge
    /// the first follows the last.
    #[test]
    fn pieces_that_meet_are_one_and_all_of_them_are_the_edge() {
        let (of, [open, closed]) = divided();
        let joined = |sources: &[&EdgeSource]| {
            let set = sources.iter().map(|&s| s.clone()).collect();
            of.edge(set).unwrap()
        };
        let one = |source| EdgeOrigin::Of(source);
        let several =
            |sources: &[EdgeSource]| EdgeOrigin::Joined(sources.iter().cloned().collect());
        let (first, last) = (VertexOrigin::Stated(1), VertexOrigin::Stated(2));
        let other = EdgeSource::Whole(WholeEdge::Stated(30));

        // The open edge.
        let all: Vec<&EdgeSource> = open.iter().collect();
        assert_eq!(joined(&all), one(EdgeSource::Whole(WholeEdge::Stated(10))));
        assert_eq!(
            joined(&[&open[2], &open[1]]),
            one(piece(10, &at_knot(10, 1), &at_knot(10, 3)))
        );
        assert_eq!(
            joined(&[&open[3], &open[1], &open[2]]),
            one(piece(10, &at_knot(10, 1), &last))
        );
        // Its two outer pieces do not meet, though each ends the edge.
        assert_eq!(
            joined(&[&open[0], &open[3], &other]),
            several(&[
                piece(10, &first, &at_knot(10, 1)),
                piece(10, &at_knot(10, 3), &last),
                other.clone(),
            ])
        );
        // The closed one's do, through the vertex it starts at.
        assert_eq!(
            joined(&[&closed[0], &closed[3]]),
            one(piece(20, &at_knot(20, 3), &at_knot(20, 1)))
        );
        let mut all: Vec<&EdgeSource> = closed.iter().collect();
        all.push(&other);
        assert_eq!(
            joined(&all),
            several(&[EdgeSource::Whole(WholeEdge::Stated(20)), other.clone()])
        );
        // A piece that is none of the edge's.
        let stray = piece(10, &first, &last);
        assert!(matches!(
            of.edge(BTreeSet::from([stray, other])),
            Err(StepImportError::Topology { id: 1, .. })
        ));
    }

    /// A merged face that holds every piece of a divided one holds it whole;
    /// one that holds some of them holds each as itself.
    #[test]
    fn all_the_pieces_of_a_face_are_the_face() {
        let (of, _) = divided();
        let pieces = [
            strip(1, KnotSide::Below),
            strip(1, KnotSide::Above),
            strip(2, KnotSide::Above),
        ];
        let merged = |sources: &[FaceSource]| of.face(sources.iter().cloned().collect());
        assert_eq!(merged(&pieces), FaceOrigin::Of(FaceSource::Stated(3)));
        let mut more = pieces.to_vec();
        more.push(FaceSource::Stated(4));
        assert_eq!(
            merged(&more),
            FaceOrigin::Merged([3, 4].map(FaceSource::Stated).into())
        );
        let some = [pieces[0].clone(), pieces[1].clone()];
        assert_eq!(merged(&some), FaceOrigin::Merged(some.into()));
        // And so in a body whose merges are all followed.
        cube(|cells| {
            let first = *cells.faces.keys().next().unwrap();
            cells
                .faces
                .insert(first, FaceOrigin::Merged(pieces.clone().into()));
            cells.settle(&of).unwrap();
            assert_eq!(cells.faces[&first], FaceOrigin::Of(FaceSource::Stated(3)));
        })
        .unwrap();
    }

    /// The table of a cube's body, one instance, as `change` leaves the
    /// answers.
    fn cube(change: impl FnOnce(&mut SolidOrigins)) -> Result<CellOrigins, StepImportError> {
        let text = include_str!("../../step-export/tests/fixtures/cube.step");
        let read = crate::import_step(
            text,
            &crate::ImportOptions::default(),
            geom_core::Tol::witness(),
        );
        let crate::StepImport::Solid { body, origins, .. } = read.unwrap() else {
            panic!("a solid")
        };
        let mut cells = SolidOrigins {
            faces: origins
                .faces()
                .map(|(k, o)| (k, o.origin.clone()))
                .collect(),
            edges: origins
                .edges()
                .map(|(k, o)| (k, o.origin.clone()))
                .collect(),
            vertices: origins
                .vertices()
                .map(|(k, o)| (k, o.origin.clone()))
                .collect(),
        };
        change(&mut cells);
        CellOrigins::of(&body, vec![cells], 7)
    }

    /// Makes the second of `cells` answer as the first does.
    fn tie<K: Ord + Copy, O: Clone>(cells: &mut BTreeMap<K, O>) {
        let first = cells.values().next().unwrap().clone();
        *cells.values_mut().nth(1).unwrap() = first;
    }

    /// Two cells that answer alike refuse the import, for each kind of cell,
    /// as a cell with no answer does.
    #[test]
    fn two_cells_with_one_answer_refuse() {
        let refusal = |change: fn(&mut SolidOrigins)| match cube(change) {
            Err(StepImportError::Topology { id: 7, what }) => what,
            other => panic!("{other:?}"),
        };
        assert!(cube(|_| {}).is_ok());
        assert!(refusal(|c| tie(&mut c.faces)).contains("two faces"));
        assert!(refusal(|c| tie(&mut c.edges)).contains("two edges"));
        assert!(refusal(|c| tie(&mut c.vertices)).contains("two vertices"));
        assert!(refusal(|c| drop(c.vertices.pop_first())).contains("the import knows"));
    }

    /// A merge or a join of a cell with no answer refuses, and names itself.
    #[test]
    fn a_merge_or_a_join_of_an_unanswered_cell_refuses() {
        let refused = |done: Result<(), StepImportError>, act: &str| match done {
            Err(StepImportError::Topology { id: 7, what }) => assert!(what.contains(act), "{what}"),
            other => panic!("{other:?}"),
        };
        cube(|cells| {
            let mut cells = cells.clone();
            let keys: Vec<FaceKey> = cells.faces.keys().copied().collect();
            let group = topo::MergedGroup {
                kept: keys[0],
                absorbed: vec![keys[1]],
                killed_edges: Vec::new(),
                rings_made: Vec::new(),
                killed_vertices: Vec::new(),
            };
            assert!(cells.clone().merge(7, &group).is_ok());
            cells.faces.remove(&keys[1]);
            refused(cells.merge(7, &group), "closing merge");

            let edges: Vec<EdgeKey> = cells.edges.keys().copied().collect();
            let join = topo::EdgeJoin {
                vertex: *cells.vertices.keys().next().unwrap(),
                gone: edges[1],
                kept: edges[0],
                conventional: None,
            };
            assert!(cells.clone().join(7, &join).is_ok());
            cells.edges.remove(&edges[0]);
            refused(cells.join(7, &join), "closing join");
        })
        .unwrap();
    }

    /// An edge or a vertex past the file's ids that no mint wrote down has
    /// no answer, and the shell refuses.
    #[test]
    fn a_mint_that_says_nothing_refuses() {
        let whole = |solid: &SolidSpec| shell_origins(solid).map(|_| ());
        assert!(whole(&one_edge()).is_ok());
        let mut solid = one_edge();
        let at = solid.vertices[&1];
        solid.vertices.insert(101, at);
        assert!(matches!(
            whole(&solid),
            Err(StepImportError::Topology { id: 1, .. })
        ));
        let mut solid = one_edge();
        let edge = solid.edges[&10].clone();
        solid.edges.insert(101, edge);
        assert!(matches!(
            whole(&solid),
            Err(StepImportError::Topology { id: 1, .. })
        ));
    }
}
