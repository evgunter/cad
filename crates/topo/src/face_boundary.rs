//! **A face's boundary as the curve × face table's boundary pass reads
//! it** ([`geom_brep::curve_face::boundary`]): the face's edges in walk
//! order, each with its certified curve, its start vertex and its two
//! ends, and the lone vertices of its pierce rings. Every reader that asks
//! where a curve meets a face's boundary walks the face through
//! [`face_boundary`]: the boolean's crossing and overlap lanes, and the
//! at-rest tangent-line reading.
//!
//! It takes a body and a face and names no operation's state, so it is a
//! root reading (`[topo.homes]`, `crates/topo/README.md`), and it refuses
//! in its own type ([`FaceBoundaryError`]): each caller says what a lost
//! face is in its own words.

use geom_brep::curve_face::{self, BoundaryRefusal};
use geom_brep::curve_pair::Span;
use geom_core::{Band, Decide, Point3, Vec3};

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, VertexKey};
use crate::live::BoundaryMember;
use crate::null::CurveGeom;

/// **Why [`face_boundary`] read no boundary.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaceBoundaryError {
    /// The face does not resolve in the body.
    FaceLost,
}

impl FaceBoundaryError {
    /// The kernel invariant the refusal names, in the words its callers
    /// raise it with.
    pub(crate) const fn what(self) -> &'static str {
        match self {
            Self::FaceLost => "boundary pass: face lost",
        }
    }
}

/// A boundary edge as the pass reads it.
pub(crate) struct BoundaryEdge<'a, T: geom_core::Real> {
    /// The edge.
    pub(crate) key: EdgeKey,
    /// Its half-edge's start vertex, and that vertex's point.
    pub(crate) start: (VertexKey, Point3<T>),
    /// Its certified curve.
    pub(crate) curve: &'a geom_brep::EdgeCurve<T>,
    /// The edge's course ([`crate::straight_edge::carrier_read`]). Its
    /// parameter is not the stored one, so a place that an operation keeps is
    /// read on `curve`.
    course: crate::straight_edge::CarrierRead<T>,
    /// The edge's two vertices, its span's start first.
    pub(crate) ends: [VertexKey; 2],
}

/// `face`'s boundary as the pass reads it: its edges in walk order and
/// its lone vertices. Of an edge read as a boundary of its own
/// ([`edge_boundary`]), the edge, and the vertex it ends at.
pub(crate) struct FaceBoundary<'a, T: geom_core::Real> {
    pub(crate) edges: Vec<BoundaryEdge<'a, T>>,
    pub(crate) lone: Vec<(VertexKey, Point3<T>)>,
}

impl<T: geom::StoresFoot> BoundaryEdge<'_, T> {
    /// The part of the edge beside `swept` ([`Span::part_beside`]), by its
    /// course's parameters.
    pub(crate) fn part_beside(&self, swept: &Span<'_, T>, band: Band) -> Option<(T, T)> {
        swept.part_beside(&self.course.span(), band)
    }

    /// Whether the edge meets `swept`; `None` where the pass does not read it.
    pub(crate) fn meets(&self, swept: &Span<'_, T>, band: Band) -> Option<bool> {
        let met = geom_brep::curve_pair::meet(swept, &self.course.span(), band).ok()?;
        if met.undecided.is_some() {
            return None;
        }
        Some(!met.points.is_empty() || !met.beside.is_empty() || met.shared.is_some())
    }

    /// The edge's chord, as a point and a unit direction, and how far the edge
    /// can stand from it, at most: an eighth of its second derivative over its
    /// span squared, and nothing for a line.
    pub(crate) fn chord(&self) -> (Point3<T>, Vec3<T>, T) {
        let (carrier, (t0, t1)) = (&self.course.curve, self.course.params);
        if let geom::Curve3::Line(line) = carrier {
            return (line.origin, line.dir.get(), T::zero());
        }
        let bend = geom::carrier_speed::accel_hi_over(carrier, curve_face::ascending((t0, t1)));
        let sag = bend * (t1 - t0).powi(2) * T::lit(geom_core::lit!(0.125));
        let from = carrier.eval(t0);
        (from, (carrier.eval(t1) - from).normalize(), sag)
    }

    /// Whether `point` is on the edge; `None` where that is in band.
    pub(crate) fn contact(&self, point: Point3<T>, band: Band) -> Option<bool> {
        let near = geom::mid_param(self.course.params.0, self.course.params.1);
        self.course
            .span()
            .contact(point, near, band)
            .ok()
            .map(|hit| hit.is_some())
    }
}

impl<T: Decide> FaceBoundary<'_, T> {
    /// The edges on the carriers they store, for a pass whose caller keeps
    /// the parameter of a meeting on one and splits the edge there
    /// (`work/boxfinish/three-readers-take-a-straight-edges-stored-line-beside-its-course.md`).
    pub(crate) fn stored_spans(&self) -> Vec<(Point3<T>, Span<'_, T>)> {
        self.edges
            .iter()
            .map(|e| (e.start.1, Span::new(e.curve.carrier(), e.curve.params())))
            .collect()
    }

    /// The edges on their courses ([`crate::straight_edge`]), for a pass that
    /// asks where the boundary runs and keeps no place on it.
    pub(crate) fn courses(&self) -> Vec<(Point3<T>, Span<'_, T>)> {
        self.edges
            .iter()
            .map(|e| (e.start.1, e.course.span()))
            .collect()
    }

    /// The lone vertices' points, as the pass takes them.
    pub(crate) fn lone_points(&self) -> Vec<Point3<T>> {
        self.lone.iter().map(|&(_, p)| p).collect()
    }

    /// **Every meeting of `swept` with the boundary** ([`curve_face::read`]).
    pub(crate) fn read(
        &self,
        swept: &Span<'_, T>,
        band: Band,
    ) -> Result<curve_face::BoundaryReading<T>, BoundaryRefusal>
    where
        T: geom::StoresFoot,
    {
        curve_face::read(swept, &self.courses(), &self.lone_points(), band)
    }

    /// **Every meeting of `swept` with the boundary, read past each
    /// member's refusal** ([`curve_face::located`]).
    pub(crate) fn located(&self, swept: &Span<'_, T>, band: Band) -> curve_face::Located<T>
    where
        T: geom::StoresFoot,
    {
        curve_face::located(swept, &self.courses(), &self.lone_points(), band)
    }

    /// [`Self::located`], each edge it leaves undecided over no more of
    /// `swept` than the edge comes near ([`curve_face::located_closely`]).
    pub(crate) fn located_closely(&self, swept: &Span<'_, T>, band: Band) -> curve_face::Located<T>
    where
        T: geom::StoresFoot,
    {
        curve_face::located_closely(swept, &self.courses(), &self.lone_points(), band)
    }

    /// [`Self::located`] of the members but `vertex` and the edges `but`
    /// names, whose other vertices are read all the same.
    pub(crate) fn located_but(
        &self,
        but: impl Fn(&BoundaryEdge<'_, T>) -> bool,
        vertex: Option<VertexKey>,
        swept: &Span<'_, T>,
        band: Band,
    ) -> curve_face::Located<T>
    where
        T: geom::StoresFoot,
    {
        // A kept edge's start is read with it, so `vertex` is left out only
        // with every edge from it.
        let (left_out, kept): (Vec<_>, Vec<_>) = self.edges.iter().partition(|&e| but(e));
        let kept: Vec<_> = kept.iter().map(|e| (e.start.1, e.course.span())).collect();
        let starts = left_out.iter().map(|e| e.start);
        let lone: Vec<_> = starts
            .chain(self.lone.iter().copied())
            .filter(|&(v, _)| Some(v) != vertex)
            .map(|(_, p)| p)
            .collect();
        curve_face::located(swept, &kept, &lone, band)
    }
}

/// `face`'s boundary in its walk order; `None` where an edge has no
/// certified curve.
///
/// # Errors
///
/// [`FaceBoundaryError::FaceLost`] where `face` does not resolve.
///
/// # Panics
///
/// Where a record past `face` does not resolve or a loop walk does not
/// close (D2 row 4): its loops, a lone vertex's point, their members, a
/// member's start point, edge and curve. Every hop from the face is a
/// link ([`crate::live::FaceView::boundary`]).
pub(crate) fn face_boundary<T: Decide>(
    y: &Body<T>,
    face: FaceKey,
) -> Result<Option<FaceBoundary<'_, T>>, FaceBoundaryError> {
    let face_data = y.face(face).ok_or(FaceBoundaryError::FaceLost)?;
    let mut boundary = FaceBoundary {
        edges: Vec::new(),
        lone: Vec::new(),
    };
    for member in face_data.boundary() {
        match member {
            BoundaryMember::Isolated { vertex, point } => boundary.lone.push((vertex, point)),
            BoundaryMember::Edge { he, half, edge } => {
                let ek = edge.key();
                let start = y.linked_vertex_point(half.start, EntityId::HalfEdge(he), "start");
                let CurveGeom::Certified(curve) = edge.curve() else {
                    return Ok(None);
                };
                boundary
                    .edges
                    .push(boundary_edge(y, ek, (half.start, start), curve));
            }
        }
    }
    Ok(Some(boundary))
}

/// Edge `key` of `y`, walked from `start`, on `curve`.
fn boundary_edge<'a, T: Decide>(
    y: &'a Body<T>,
    key: EdgeKey,
    start: (VertexKey, Point3<T>),
    curve: &'a geom_brep::EdgeCurve<T>,
) -> BoundaryEdge<'a, T> {
    // A span runs forward from its `he_plus`'s start.
    let (from, to) = crate::query::edge_ends(y, key);
    BoundaryEdge {
        key,
        start,
        curve,
        course: crate::straight_edge::carrier_read(y, key, curve),
        ends: [from, to],
    }
}

/// Live edge `key` of `y` read as a boundary of its own; `None` where it has
/// no certified curve. The pass reads the vertex each edge starts at, and no
/// next edge starts at the one this ends at, so that one is lone, unless the
/// edge closes on its start.
pub(crate) fn edge_boundary<T: Decide>(y: &Body<T>, key: EdgeKey) -> Option<FaceBoundary<'_, T>> {
    let CurveGeom::Certified(curve) = y.edge(key)?.curve() else {
        return None;
    };
    let (from, to) = crate::query::edge_ends(y, key);
    let start = y.linked_vertex_point(from, EntityId::Edge(key), "start");
    let end = y.linked_vertex_point(to, EntityId::Edge(key), "end");
    Some(FaceBoundary {
        edges: vec![boundary_edge(y, key, (from, start), curve)],
        lone: (to != from).then_some((to, end)).into_iter().collect(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Tol;

    /// **A face that does not resolve is the walk's own refusal**, named
    /// in the words its callers raise it with; a live face reads its
    /// boundary in walk order. (The boolean's raising of it:
    /// `boolean::standing_rows::a_lost_boundary_face_is_the_classification_invariant`.)
    #[test]
    fn a_lost_face_refuses_in_the_walks_type_and_a_live_face_reads() {
        let mut body = crate::test_support_fixtures::brick::<f64>(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            Tol::witness(),
        );
        let face = body.faces().map(|(k, _)| k).next().unwrap();
        let read = face_boundary(&body, face)
            .unwrap()
            .expect("a brick's edges are certified");
        assert_eq!(read.edges.len(), 4, "a brick face's four edges");
        assert!(read.lone.is_empty());
        body.faces.remove(face);
        let lost = face_boundary(&body, face).map(|_| ()).unwrap_err();
        assert_eq!(lost, FaceBoundaryError::FaceLost);
        assert_eq!(lost.what(), "boundary pass: face lost");
    }
}
