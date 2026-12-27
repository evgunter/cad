//! **A cell of a body**: a vertex, an edge or a face, by key.

use geom_core::Real;

use crate::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, VertexKey};
use crate::live::linked;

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
    Edge(EdgeKey),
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

/// Whether the lesser cell of `cells` bounds the greater in `body`: a
/// vertex ends the edge or lies on one of the face's loops, or the edge
/// bounds the face. A cell `body` does not hold bounds nothing; a live
/// cell's links are read as links ([`crate::live`]), so a torn one
/// panics rather than read as non-incident.
pub(crate) fn incident<T: Real>(body: &Body<T>, cells: [Cell; 2]) -> bool {
    let half_edges = |e: EdgeKey| {
        body.get_edge(e).map(|edge| {
            [(edge.he_plus, "he_plus"), (edge.he_minus, "he_minus")].map(|(h, field)| {
                (
                    h,
                    linked(
                        &body.half_edges,
                        h,
                        EntityId::HalfEdge,
                        EntityId::Edge(e),
                        field,
                    ),
                )
            })
        })
    };
    match cells {
        [Cell::Vertex(v), Cell::Edge(e)] => {
            half_edges(e).is_some_and(|hs| hs.iter().any(|(_, h)| h.start == v))
        }
        [Cell::Vertex(v), Cell::Face(f)] => body
            .face(f)
            .is_some_and(|face| face.boundary().any(|m| m.vertex() == v)),
        [Cell::Edge(e), Cell::Face(f)] => {
            body.get_face(f).is_some()
                && half_edges(e)
                    .is_some_and(|hs| hs.iter().any(|&(h, _)| body.face_of_linked(h) == f))
        }
        _ => false,
    }
}

/// Whether `v` is a **conventional vertex**: its only edge is one
/// closed edge, at both its ends. Defined by structure, so the tier-2
/// check and every reader that skips such a vertex read the same set.
/// A sweep's closed rim meets its seam strut there and stays outside.
pub fn is_conventional_vertex<T: Real>(body: &Body<T>, v: VertexKey) -> bool {
    let Some(vertex) = body.get_vertex(v) else {
        return false;
    };
    let Some(first) = vertex.emanating else {
        return false;
    };
    let Some(he) = body.get_half_edge(first) else {
        return false;
    };
    body.edge_vertices(he.edge) == Some((v, v))
        && body.vertex_orbit(first).is_some_and(|orbit| {
            orbit
                .iter()
                .all(|&h| body.get_half_edge(h).is_some_and(|d| d.edge == he.edge))
        })
}

#[cfg(test)]
mod conventional {
    //! **[`is_conventional_vertex`] is structural**: a vertex whose
    //! only edge is one closed edge, at both its ends. A self-loop's
    //! lone vertex is conventional; an open edge's end is not, and nor
    //! is a self-loop's vertex once another edge leaves it (a seam
    //! strut on the rim it closes, as `pi_seam`'s puck keeps).
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use geom_core::{Point3, Tol};

    use super::is_conventional_vertex;
    use crate::Body;
    use crate::construction::{MefSite, MevSite};

    #[test]
    fn only_a_lone_self_loops_vertex_is_conventional() {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let born = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        assert!(!is_conventional_vertex(&body, born.vertex), "a lone vertex");
        let closed = body
            .mef_chord(
                MefSite::Lone {
                    r#loop: born.r#loop,
                },
                tol,
            )
            .unwrap();
        assert!(is_conventional_vertex(&body, born.vertex), "a self-loop's");
        let he = body.get_edge(closed.edge).unwrap().he_plus;
        let strut = body
            .mev_line(
                MevSite::Fan { he1: he, he2: he },
                Point3::new(0.0, 0.0, 1.0),
                tol,
            )
            .unwrap();
        // Whichever half-edge the vertex records as its first, the
        // strut leaving it is read: the closed edge's two halves, and
        // the strut's own.
        let e = body.get_edge(closed.edge).unwrap();
        let s = body.get_edge(strut.edge).unwrap();
        let out = [s.he_plus, s.he_minus]
            .into_iter()
            .find(|&h| body.get_half_edge(h).unwrap().start == born.vertex)
            .unwrap();
        let firsts = [e.he_plus, e.he_minus, out];
        for first in firsts {
            body.vertices.get_mut(born.vertex).unwrap().emanating = Some(first);
            assert!(
                !is_conventional_vertex(&body, born.vertex),
                "a self-loop's vertex another edge leaves, first {first:?}"
            );
        }
        let (_, far) = crate::query::edge_ends(&body, strut.edge);
        assert!(!is_conventional_vertex(&body, far), "an open edge's end");
    }
}
