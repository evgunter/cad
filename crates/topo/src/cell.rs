//! **A cell of a body**: a vertex, an edge or a face, by key.

use crate::entity::{EntityId, FaceKey, VertexKey};

/// One cell of a body: what a contact record names, two at a time
/// ([`crate::Contact`]).
///
/// The order is vertex < edge < face, then key: a record's canonical
/// order, so its kind reads off its two cells' dimensions
/// ([`crate::ContactKind`]).
///
/// It is also the live cell a point lies inside: where a Boolean's
/// result settles a vertex a later stage deleted without moving its
/// point ([`crate::boolean::Settler::settle`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cell {
    /// A vertex.
    Vertex(VertexKey),
    /// An edge.
    Edge(crate::entity::EdgeKey),
    /// A face.
    Face(FaceKey),
}

/// The cell as a sentence names it: its kind and its key, `face 3v1`.
impl core::fmt::Display for Cell {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Vertex(v) => write!(f, "vertex {v}"),
            Self::Edge(e) => write!(f, "edge {e}"),
            Self::Face(k) => write!(f, "face {k}"),
        }
    }
}

impl Cell {
    /// The cell as the entity it is.
    pub(crate) fn entity(self) -> EntityId {
        match self {
            Self::Vertex(v) => EntityId::Vertex(v),
            Self::Edge(e) => EntityId::Edge(e),
            Self::Face(f) => EntityId::Face(f),
        }
    }

    /// Whether `body` holds this cell.
    pub(crate) fn held_by<T: geom_core::Real>(self, body: &crate::Body<T>) -> bool {
        match self {
            Self::Vertex(v) => body.get_vertex(v).is_some(),
            Self::Edge(e) => body.get_edge(e).is_some(),
            Self::Face(f) => body.get_face(f).is_some(),
        }
    }
}
