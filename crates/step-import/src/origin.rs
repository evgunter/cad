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
//! place in the file's list of distinct knots) and other answers: no
//! float, no arena key, and no order in which import happened to work,
//! with one exception that a file's geometry fixes, [`Division::KnotLine`]'s
//! `crossing`. So one file read one way gives the same answers whatever
//! else is in the document. An id alone is a cell of one solid as its
//! record states it, so the scope of an answer is the instance it is under
//! ([`Placed::instance`]).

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
    /// ([`crate::NormalizationKind::MergedFaces`]): two or more.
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
        /// The face's own edges, or pieces of them, on the piece's
        /// boundary, before any join.
        keeps: BTreeSet<EdgeSource>,
    },
}

/// An edge of the body.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EdgeOrigin {
    /// One edge, or a piece of one.
    Of(EdgeSource),
    /// Several that import joined end to end
    /// ([`crate::NormalizationKind::JoinedEdges`]): two or more.
    Joined(BTreeSet<EdgeSource>),
}

/// An edge before any join: whole, or what import divided one into.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EdgeSource {
    /// All of it.
    Whole(WholeEdge),
    /// A piece, told by the vertices at its two ends, in the direction its
    /// curve runs.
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

/// A vertex of the body.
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
    /// A line that import divided a face along crosses it.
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed<O> {
    /// Index into [`crate::StepImport::instances`]: the solid the cell is
    /// of, and the placements that put it there.
    pub instance: usize,
    /// What the cell is of that solid's record.
    pub origin: O,
}

/// **What each cell of an imported body is, said of the file** (module
/// docs). It answers for every face, edge and vertex of
/// [`crate::StepImport::Solid`]'s body and for no other key: the one door
/// that makes one ([`CellOrigins::of`]) refuses the import where a cell
/// has no answer.
#[derive(Clone, Debug)]
pub struct CellOrigins {
    faces: BTreeMap<FaceKey, Placed<FaceOrigin>>,
    edges: BTreeMap<EdgeKey, Placed<EdgeOrigin>>,
    vertices: BTreeMap<VertexKey, Placed<VertexOrigin>>,
}

impl CellOrigins {
    /// The table of `body`, from each instance's own in order. Refuses
    /// where the answers are not one for each live cell, naming `solid`, a
    /// solid record of the file.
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
            ) -> impl Iterator<Item = (K, Placed<O>)> {
                cells
                    .into_iter()
                    .map(move |(key, origin)| (key, Placed { instance, origin }))
            }
            table.faces.extend(under(instance, faces));
            table.edges.extend(under(instance, edges));
            table.vertices.extend(under(instance, vertices));
        }
        let total = body.faces().map(|(k, _)| k).eq_set(table.faces.keys())
            && body.edges().map(|(k, _)| k).eq_set(table.edges.keys())
            && body
                .vertices()
                .map(|(k, _)| k)
                .eq_set(table.vertices.keys());
        if total {
            Ok(table)
        } else {
            Err(StepImportError::Topology {
                id: solid,
                what: "internal: the finished body's cells are not the ones the import knows \
                       the file's entities of",
            })
        }
    }

    /// What face `key` is; `None` for a key that is no face of the body.
    #[must_use]
    pub fn face(&self, key: FaceKey) -> Option<&Placed<FaceOrigin>> {
        self.faces.get(&key)
    }

    /// What edge `key` is; `None` for a key that is no edge of the body.
    #[must_use]
    pub fn edge(&self, key: EdgeKey) -> Option<&Placed<EdgeOrigin>> {
        self.edges.get(&key)
    }

    /// What vertex `key` is; `None` for a key that is no vertex of the
    /// body.
    #[must_use]
    pub fn vertex(&self, key: VertexKey) -> Option<&Placed<VertexOrigin>> {
        self.vertices.get(&key)
    }

    /// Every face of the body, by key.
    pub fn faces(&self) -> impl Iterator<Item = (FaceKey, &Placed<FaceOrigin>)> {
        self.faces.iter().map(|(&k, o)| (k, o))
    }

    /// Every edge of the body, by key.
    pub fn edges(&self) -> impl Iterator<Item = (EdgeKey, &Placed<EdgeOrigin>)> {
        self.edges.iter().map(|(&k, o)| (k, o))
    }

    /// Every vertex of the body, by key.
    pub fn vertices(&self) -> impl Iterator<Item = (VertexKey, &Placed<VertexOrigin>)> {
        self.vertices.iter().map(|(&k, o)| (k, o))
    }
}

/// Whether two key sequences hold the same keys.
trait EqSet<K> {
    fn eq_set<'a>(self, other: impl Iterator<Item = &'a K>) -> bool
    where
        K: 'a;
}

impl<K: Ord, I: Iterator<Item = K>> EqSet<K> for I {
    fn eq_set<'a>(self, other: impl Iterator<Item = &'a K>) -> bool
    where
        K: 'a,
    {
        let mine: BTreeSet<K> = self.collect();
        mine.iter().eq(other)
    }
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

    /// `self` and `other` as one merged face.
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

    /// `self` and `other` as one joined edge.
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
    /// held, and the edges and vertices between them are gone.
    pub(crate) fn merge(&mut self, group: &topo::MergedGroup) {
        for gone in &group.absorbed {
            if let (Some(kept), Some(gone)) =
                (self.faces.remove(&group.kept), self.faces.remove(gone))
            {
                self.faces.insert(group.kept, kept.merged(gone));
            }
        }
        for edge in &group.killed_edges {
            self.edges.remove(edge);
        }
        for vertex in &group.killed_vertices {
            self.vertices.remove(vertex);
        }
    }

    /// Follows one join: the kept edge runs along what the other did, and
    /// the vertex between them is gone.
    pub(crate) fn join(&mut self, join: &topo::EdgeJoin) {
        if let (Some(kept), Some(gone)) =
            (self.edges.remove(&join.kept), self.edges.remove(&join.gone))
        {
            self.edges.insert(join.kept, kept.joined(gone));
        }
        self.vertices.remove(&join.vertex);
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
}

/// Reads the finished shell `solid` off. A mint that wrote nothing down
/// refuses, naming the shell.
pub(crate) fn shell_origins(solid: &SolidSpec) -> Result<ShellOrigins, StepImportError> {
    let reader = Reader { solid };
    let mut stated: BTreeMap<u64, usize> = BTreeMap::new();
    for face in &solid.faces {
        *stated.entry(face.id).or_default() += 1;
    }
    Ok(ShellOrigins {
        faces: solid
            .faces
            .iter()
            .map(|face| match stated[&face.id] {
                1 => Ok(FaceSource::Stated(face.id)),
                _ => reader.piece(face),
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
    })
}

/// Whether a use that walks an iso line up its parameter bounds the piece
/// below the line, on a face of sense `sense`, where the line lies along
/// `v` = constant exactly when `along_v`: a use keeps its face on its
/// left, counter-clockwise in the chart where the face's sense agrees with
/// `S_u × S_v`.
pub(crate) fn up_is_below(sense: bool, along_v: bool) -> bool {
    sense != along_v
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
    fn piece(&self, face: &crate::entities::FaceSpec) -> Result<FaceSource, StepImportError> {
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
                    let side = if forward == up_is_below(face.sense, along_v) {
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
            keeps,
        })
    }

    fn edge(&self, id: u64) -> Result<EdgeSource, StepImportError> {
        let whole = self.solid.made.whole_of(id);
        let of = self.whole(whole)?;
        if whole == id {
            return Ok(EdgeSource::Whole(of));
        }
        let spec = &self.solid.edges[&id];
        Ok(EdgeSource::Piece {
            of,
            ends: Box::new([self.vertex(spec.start)?, self.vertex(spec.end)?]),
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
    /// order along the edge, whichever import made first and whatever else
    /// divides the edge between them; and every piece, of a piece too, is a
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
        let (between, pieces) = cut(&mut solid, pieces[0], 0.5, MadeAt::Seam { face: 4 });
        let (early, pieces) = cut(&mut solid, pieces[0], 0.25, MadeAt::KnotLine(LINE));

        let of = shell_origins(&solid).unwrap();
        let on = |at| VertexOrigin::Division {
            edge: WholeEdge::Stated(10),
            at,
        };
        let crossing = |crossing| {
            on(Division::KnotLine {
                line: LINE,
                crossing,
            })
        };
        assert_eq!(of.vertices[&early], crossing(0));
        assert_eq!(of.vertices[&between], on(Division::Seam { face: 4 }));
        assert_eq!(of.vertices[&late], crossing(1));
        assert_eq!(
            of.edges[&pieces[1]],
            EdgeSource::Piece {
                of: WholeEdge::Stated(10),
                ends: Box::new([crossing(0), on(Division::Seam { face: 4 })]),
            }
        );
        assert_eq!(of.edges.len(), 4);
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
