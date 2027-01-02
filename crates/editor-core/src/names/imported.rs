//! **An imported cell, said of its file** ([`ImportedCell`]): which file,
//! which solid of it as which placement of it, and which entities state the
//! cell. A name's path holds one ([`super::RoleSeg::Imported`]).
//!
//! # Why the types here repeat `step_import`'s
//!
//! [`FaceOrigin`], [`EdgeOrigin`], [`VertexOrigin`] and what they hold
//! mirror `step_import`'s types of the same names, whose docs say what each
//! answer means, and [`ImportedCell::face`] and its two fellows are the
//! match between them. This side is what a saved document remembers, so its
//! spelling is file data; the reader's side has no wire form and can be
//! re-spelled with the reader, a variant added there stopping the build
//! here until it is given a spelling. It is the seam [`super::RimSupport`]
//! keeps with the blend surgery.
//!
//! Every set in an answer is a [`BTreeSet`], so a cell has one spelling
//! whatever order the import found its parts in. **The order of the variants
//! and of the fields here is file data too**: it is the order of each set in
//! a document's canonical bytes, and so part of its pin.
//!
//! # What a name depends on that it does not say
//!
//! Which cells a file has is the import's reading of it: which faces it
//! merges, where it divides one, which face a shared seam is said of. A
//! reader that normalizes otherwise gives some cells another answer. An
//! answer that no cell has any more is refused where it is read, but
//! [`Division::KnotLine`]'s `crossing` counts the crossings found, so a
//! reader that finds one more would give the later ones each other's names,
//! and say nothing. No document says which reader named its cells.

use core::fmt;
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use step_import as step;

use crate::import::FileId;

/// Gives each type listed the derives a name's parts have.
macro_rules! name_part {
    ($($item:item)*) => {$(
        #[derive(
            Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(deny_unknown_fields)]
        $item
    )*};
}

name_part! {
    /// **One cell of an imported body**: the file by the id its edit minted,
    /// the solid by its record and by what places it, and the cell by the
    /// entities of the file that state it. An entity number alone would be
    /// one name for two cells, where two files share a number or one file
    /// places a solid twice. The solid and what places it are
    /// [`step_import::SolidCopy`]'s fields.
    pub struct ImportedCell {
        /// Which file.
        pub file: FileId,
        /// The solid's record.
        pub solid: u64,
        /// The relationships that place it, the nearest first: its
        /// component's, then each assembly's that the component stands in.
        /// Empty for a solid under no assembly.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub placed_by: Vec<u64>,
        /// What the cell is of that solid's record.
        pub of: ImportedOrigin,
    }

    /// A cell by its kind.
    ///
    /// **Not carried to the façade's curated list, by decision**
    /// (`scripts/payload-rung-sweep.py`'s disposition table cites this). The
    /// falsifier is a façade caller that must branch on which entity states
    /// a cell.
    pub enum ImportedOrigin {
        /// A face.
        Face(FaceOrigin),
        /// An edge.
        Edge(EdgeOrigin),
        /// A vertex.
        Vertex(VertexOrigin),
    }

    /// [`step_import::FaceOrigin`].
    pub enum FaceOrigin {
        /// One face of the file, or a piece of one.
        Of(FaceSource),
        /// Several that import merged into it.
        Merged(BTreeSet<FaceSource>),
    }

    /// [`step_import::FaceSource`].
    pub enum FaceSource {
        /// The whole `ADVANCED_FACE`.
        Stated(u64),
        /// A piece of one.
        Piece {
            /// The face divided.
            of: u64,
            /// The knot lines on the piece's boundary, and the side of each
            /// it lies on.
            borders: BTreeSet<(KnotLine, KnotSide)>,
            /// The face's own edges, or runs of them, on its boundary.
            keeps: BTreeSet<EdgeSource>,
        },
    }

    /// [`step_import::EdgeOrigin`].
    pub enum EdgeOrigin {
        /// One edge, or a piece of one.
        Of(EdgeSource),
        /// Several that import joined end to end.
        Joined(BTreeSet<EdgeSource>),
    }

    /// [`step_import::EdgeSource`].
    pub enum EdgeSource {
        /// All of it.
        Whole(WholeEdge),
        /// A piece, told by its ends.
        Piece {
            /// The edge divided.
            of: WholeEdge,
            /// Where the piece starts and ends.
            ends: Box<[VertexOrigin; 2]>,
        },
    }

    /// [`step_import::WholeEdge`].
    pub enum WholeEdge {
        /// The `EDGE_CURVE`.
        Stated(u64),
        /// The seam import gave a face.
        Seam {
            /// The `ADVANCED_FACE`.
            face: u64,
        },
        /// The edge from pole to pole import gave a whole sphere.
        Meridian {
            /// The `ADVANCED_FACE`.
            face: u64,
        },
        /// The edge import ran to a pole or an apex inside a face.
        Wrap {
            /// The `ADVANCED_FACE`.
            face: u64,
            /// The point it runs to.
            to: SingularPoint,
        },
        /// A stretch of a line import divided a face along.
        KnotLine {
            /// The line.
            line: KnotLine,
            /// Where the stretch starts and ends.
            ends: Box<[VertexOrigin; 2]>,
        },
    }

    /// [`step_import::VertexOrigin`].
    pub enum VertexOrigin {
        /// The `VERTEX_POINT`.
        Stated(u64),
        /// A pole or an apex import made a vertex.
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

    /// [`step_import::Division`].
    pub enum Division {
        /// A knot of the edge's own curve.
        CurveKnot {
            /// Which, from 0.
            knot: usize,
        },
        /// A line import divided a face along crosses the edge.
        KnotLine {
            /// The line.
            line: KnotLine,
            /// Which of its crossings, from 0.
            crossing: usize,
        },
        /// The seam import gave a face ends there.
        Seam {
            /// The `ADVANCED_FACE`.
            face: u64,
        },
        /// The edge import ran to a face's pole or apex starts there.
        Wrap {
            /// The `ADVANCED_FACE`.
            face: u64,
            /// The point that edge runs to.
            to: SingularPoint,
        },
    }

    /// [`step_import::KnotLine`].
    pub struct KnotLine {
        /// The `ADVANCED_FACE` divided.
        pub face: u64,
        /// The direction the knot belongs to.
        pub direction: KnotDirection,
        /// Which knot, from 0.
        pub knot: usize,
    }

    /// [`step_import::KnotDirection`].
    pub enum KnotDirection {
        /// The surface's first parameter.
        U,
        /// Its second.
        V,
    }

    /// [`step_import::KnotSide`].
    pub enum KnotSide {
        /// Below the knot's value.
        Below,
        /// Above it.
        Above,
    }

    /// [`step_import::SingularPoint`].
    pub enum SingularPoint {
        /// The pole a sphere's axis points to.
        North,
        /// The pole opposite.
        South,
        /// A cone's apex.
        Apex,
    }
}

impl ImportedCell {
    /// The face `origin` of `file`, under the placed solid `under`.
    pub(crate) fn face(
        file: FileId,
        under: &step::PlacedInstance,
        origin: &step::FaceOrigin,
    ) -> Self {
        Self::of(file, under, ImportedOrigin::Face(origin.into()))
    }

    /// The edge `origin`, as [`Self::face`].
    pub(crate) fn edge(
        file: FileId,
        under: &step::PlacedInstance,
        origin: &step::EdgeOrigin,
    ) -> Self {
        Self::of(file, under, ImportedOrigin::Edge(origin.into()))
    }

    /// The vertex `origin`, as [`Self::face`].
    pub(crate) fn vertex(
        file: FileId,
        under: &step::PlacedInstance,
        origin: &step::VertexOrigin,
    ) -> Self {
        Self::of(file, under, ImportedOrigin::Vertex(origin.into()))
    }

    fn of(file: FileId, under: &step::PlacedInstance, of: ImportedOrigin) -> Self {
        let step::SolidCopy { solid, placed_by } = under.copy();
        Self {
            file,
            solid,
            placed_by,
            of,
        }
    }
}

/// Each of `set` in this module's spelling.
fn each<'a, A: 'a, B: From<&'a A> + Ord>(set: &'a BTreeSet<A>) -> BTreeSet<B> {
    set.iter().map(B::from).collect()
}

/// Both of `ends` in this module's spelling.
fn both(ends: &[step::VertexOrigin; 2]) -> Box<[VertexOrigin; 2]> {
    let [start, end] = ends;
    Box::new([start.into(), end.into()])
}

impl From<&step::FaceOrigin> for FaceOrigin {
    fn from(origin: &step::FaceOrigin) -> Self {
        match origin {
            step::FaceOrigin::Of(source) => Self::Of(source.into()),
            step::FaceOrigin::Merged(sources) => Self::Merged(each(sources)),
        }
    }
}

impl From<&step::FaceSource> for FaceSource {
    fn from(source: &step::FaceSource) -> Self {
        match source {
            step::FaceSource::Stated(id) => Self::Stated(*id),
            step::FaceSource::Piece { of, borders, keeps } => Self::Piece {
                of: *of,
                borders: (borders.iter())
                    .map(|(line, side)| {
                        let side = match side {
                            step::KnotSide::Below => KnotSide::Below,
                            step::KnotSide::Above => KnotSide::Above,
                        };
                        (line.into(), side)
                    })
                    .collect(),
                keeps: each(keeps),
            },
        }
    }
}

impl From<&step::EdgeOrigin> for EdgeOrigin {
    fn from(origin: &step::EdgeOrigin) -> Self {
        match origin {
            step::EdgeOrigin::Of(source) => Self::Of(source.into()),
            step::EdgeOrigin::Joined(sources) => Self::Joined(each(sources)),
        }
    }
}

impl From<&step::EdgeSource> for EdgeSource {
    fn from(source: &step::EdgeSource) -> Self {
        match source {
            step::EdgeSource::Whole(edge) => Self::Whole(edge.into()),
            step::EdgeSource::Piece { of, ends } => Self::Piece {
                of: of.into(),
                ends: both(ends),
            },
        }
    }
}

impl From<&step::WholeEdge> for WholeEdge {
    fn from(edge: &step::WholeEdge) -> Self {
        match edge {
            step::WholeEdge::Stated(id) => Self::Stated(*id),
            step::WholeEdge::Seam { face } => Self::Seam { face: *face },
            step::WholeEdge::Meridian { face } => Self::Meridian { face: *face },
            step::WholeEdge::Wrap { face, to } => Self::Wrap {
                face: *face,
                to: to.into(),
            },
            step::WholeEdge::KnotLine { line, ends } => Self::KnotLine {
                line: line.into(),
                ends: both(ends),
            },
        }
    }
}

impl From<&step::VertexOrigin> for VertexOrigin {
    fn from(origin: &step::VertexOrigin) -> Self {
        match origin {
            step::VertexOrigin::Stated(id) => Self::Stated(*id),
            step::VertexOrigin::Singular { face, point } => Self::Singular {
                face: *face,
                point: point.into(),
            },
            step::VertexOrigin::Division { edge, at } => Self::Division {
                edge: edge.into(),
                at: at.into(),
            },
        }
    }
}

impl From<&step::Division> for Division {
    fn from(at: &step::Division) -> Self {
        match at {
            step::Division::CurveKnot { knot } => Self::CurveKnot { knot: *knot },
            step::Division::KnotLine { line, crossing } => Self::KnotLine {
                line: line.into(),
                crossing: *crossing,
            },
            step::Division::Seam { face } => Self::Seam { face: *face },
            step::Division::Wrap { face, to } => Self::Wrap {
                face: *face,
                to: to.into(),
            },
        }
    }
}

impl From<&step::KnotLine> for KnotLine {
    fn from(line: &step::KnotLine) -> Self {
        Self {
            face: line.face,
            direction: match line.direction {
                step::KnotDirection::U => KnotDirection::U,
                step::KnotDirection::V => KnotDirection::V,
            },
            knot: line.knot,
        }
    }
}

impl From<&step::SingularPoint> for SingularPoint {
    fn from(point: &step::SingularPoint) -> Self {
        match point {
            step::SingularPoint::North => Self::North,
            step::SingularPoint::South => Self::South,
            step::SingularPoint::Apex => Self::Apex,
        }
    }
}

/// `the file's face #12`: the cell as a sentence reads it, before the
/// feature it is of. The solid and its placement are left out, since a
/// body is of one solid; so is the file, which the feature holds.
impl fmt::Display for ImportedCell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.of {
            ImportedOrigin::Face(FaceOrigin::Of(face)) => write!(f, "{face}"),
            ImportedOrigin::Face(FaceOrigin::Merged(faces)) => {
                write!(f, "the merged face of {}", List(faces))
            }
            ImportedOrigin::Edge(EdgeOrigin::Of(edge)) => write!(f, "{edge}"),
            ImportedOrigin::Edge(EdgeOrigin::Joined(edges)) => {
                write!(f, "the joined edge of {}", List(edges))
            }
            ImportedOrigin::Vertex(vertex) => write!(f, "{vertex}"),
        }
    }
}

/// A set as `a, b and c`.
struct List<'a, T>(&'a BTreeSet<T>);

impl<T: fmt::Display> fmt::Display for List<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, item) in self.0.iter().enumerate() {
            match i {
                0 => {}
                _ if i + 1 == self.0.len() => f.write_str(" and ")?,
                _ => f.write_str(", ")?,
            }
            write!(f, "{item}")?;
        }
        Ok(())
    }
}

impl fmt::Display for FaceSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stated(id) => write!(f, "the file's face #{id}"),
            Self::Piece { of, borders, keeps } => {
                write!(f, "the part of the file's face #{of}")?;
                for (i, (line, side)) in borders.iter().enumerate() {
                    let side = match side {
                        KnotSide::Below => "below",
                        KnotSide::Above => "above",
                    };
                    let and = if i == 0 { "" } else { " and" };
                    write!(f, "{and} {side} {}", line.within_face())?;
                }
                if !keeps.is_empty() {
                    write!(f, " along {}", List(keeps))?;
                }
                Ok(())
            }
        }
    }
}

impl fmt::Display for EdgeSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Whole(edge) => write!(f, "{edge}"),
            Self::Piece { of, ends } => {
                let [start, end] = &**ends;
                write!(f, "the part of {of} from {start} to {end}")
            }
        }
    }
}

impl fmt::Display for WholeEdge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stated(id) => write!(f, "the file's edge #{id}"),
            Self::Seam { face } => write!(f, "the seam of the file's face #{face}"),
            Self::Meridian { face } => write!(f, "the meridian of the file's face #{face}"),
            Self::Wrap { face, to } => {
                write!(f, "the edge to the {to} of the file's face #{face}")
            }
            Self::KnotLine { line, ends } => {
                let [start, end] = &**ends;
                write!(f, "the edge along {line} from {start} to {end}")
            }
        }
    }
}

impl fmt::Display for VertexOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stated(id) => write!(f, "the file's vertex #{id}"),
            Self::Singular { face, point } => {
                write!(f, "the {point} of the file's face #{face}")
            }
            Self::Division { edge, at } => {
                write!(f, "the vertex on {edge} ")?;
                match at {
                    Division::CurveKnot { knot } => write!(f, "at its knot {}", knot + 1),
                    Division::KnotLine { line, crossing } => {
                        write!(f, "at crossing {} of {line}", crossing + 1)
                    }
                    Division::Seam { face } => {
                        write!(f, "where the seam of the file's face #{face} ends")
                    }
                    Division::Wrap { face, to } => write!(
                        f,
                        "where the edge to the {to} of the file's face #{face} starts"
                    ),
                }
            }
        }
    }
}

impl KnotLine {
    /// `the line at knot 2 in u`: the line, its face said beside it.
    fn within_face(&self) -> String {
        let direction = match self.direction {
            KnotDirection::U => "u",
            KnotDirection::V => "v",
        };
        format!("the line at knot {} in {direction}", self.knot + 1)
    }
}

impl fmt::Display for KnotLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} of the file's face #{}",
            self.within_face(),
            self.face
        )
    }
}

impl fmt::Display for SingularPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::North => "north pole",
            Self::South => "south pole",
            Self::Apex => "apex",
        })
    }
}
