//! **One edge of a loop as check 9 reads it** ([`LoopEdge`]): against the
//! edges of another loop of its face (`validate`'s ring arms) and against
//! those of its own ([`crate::loop_crossing`]).

use geom::CurveKind;
use geom_brep::curve_pair::{EdgeOnFace, Hit, Span, SpanEnd};
use geom_core::{Band, Decide, Point3};

use crate::body::Body;
use crate::entity::{EdgeKey, HalfEdgeKey, VertexKey};
use crate::geometry::PointKey;

/// An edge of a loop, or a part of one that may meet itself
/// ([`geom_brep::curve_pair::parts_that_run_on`]).
pub(crate) struct LoopEdge<'a, T: Decide> {
    /// The loop's half-edge.
    pub(crate) he: HalfEdgeKey,
    pub(crate) edge: EdgeKey,
    /// Its run, each end that is a vertex at the vertex's point.
    pub(crate) span: Span<'a, T>,
    /// Whether the loop runs the edge from its start to its stop.
    pub(crate) forward: bool,
    /// Whether the face lies on both sides of the edge, which the loop then
    /// runs twice: a seam.
    pub(crate) within: bool,
    /// What stands at the span's start and stop.
    pub(crate) ends: [PartEnd; 2],
}

/// What stands at an end of a [`LoopEdge`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PartEnd {
    /// The edge's own vertex, with its point key.
    Vertex(VertexKey, PointKey),
    /// The cut between two parts of one edge, the `k`th from its start.
    Cut(EdgeKey, usize),
}

impl PartEnd {
    pub(crate) fn vertex(self) -> Option<(VertexKey, PointKey)> {
        match self {
            Self::Vertex(vertex, point) => Some((vertex, point)),
            Self::Cut(..) => None,
        }
    }

    /// Whether the two are one place: a point key, or a cut.
    pub(crate) fn same_place(self, other: Self) -> bool {
        match (self, other) {
            (Self::Vertex(_, p), Self::Vertex(_, q)) => p == q,
            (x, y) => x == y,
        }
    }
}

/// `span`, the edge under `he`, on the surface of the face that `he` bounds;
/// `None` where that face has no surface yet.
pub(crate) fn on_face<'a, T: geom_brep::ScalarLanes>(
    body: &'a Body<T>,
    he: HalfEdgeKey,
    span: &Span<'a, T>,
) -> Option<EdgeOnFace<'a, T>> {
    let face = body.face(body.face_of_half_edge(he)?)?;
    let image = body.pcurve(he).map(geom_brep::PcurveCache::pcurve);
    let edge = (span.carrier(), span.params());
    Some(EdgeOnFace::new(face.surface().ok()?, edge, image))
}

impl<'a, T: Decide> LoopEdge<'a, T> {
    /// The edge under `he`; `None` on scaffolding, which is check 2's.
    pub(crate) fn of(body: &'a Body<T>, he: HalfEdgeKey, band: Band) -> Option<Self> {
        let half = body.half_edges.get(he)?;
        let edge = half.edge;
        let curve = crate::validate::certified_carrier(body, edge)?;
        let (from, to) = body.edge_vertices(edge)?;
        let end = |v| Some(PartEnd::Vertex(v, body.vertices.get(v)?.point));
        let point = |v| crate::validate::vertex_point(body, v);
        let face = |he| body.face_of_half_edge(he);
        Some(Self {
            he,
            edge,
            span: Span::new(curve.carrier(), curve.params())
                .joined(SpanEnd::Start, point(from)?, band)
                .joined(SpanEnd::Stop, point(to)?, band),
            forward: body.edges.get(edge)?.he_plus == he,
            within: crate::validate::mate(body, he).and_then(face) == face(he),
            ends: [end(from)?, end(to)?],
        })
    }

    /// Whether it is a line.
    pub(crate) fn straight(&self) -> bool {
        self.span.carrier().kind() == CurveKind::Line
    }

    pub(crate) fn end(&self, end: SpanEnd) -> PartEnd {
        match end {
            SpanEnd::Start => self.ends[0],
            SpanEnd::Stop => self.ends[1],
        }
    }

    /// The vertex where `hit` is an end of the edge, with its point key.
    pub(crate) fn vertex(&self, hit: Hit<T>) -> Option<(VertexKey, PointKey)> {
        match hit {
            Hit::End(end) => self.end(end).vertex(),
            Hit::On { .. } => None,
        }
    }

    /// The edge on its face's surface, which says which way is across it;
    /// `None` where the face has no surface yet.
    pub(crate) fn on_face(&self, body: &'a Body<T>) -> Option<EdgeOnFace<'a, T>>
    where
        T: geom_brep::ScalarLanes,
    {
        on_face(body, self.he, &self.span)
    }

    /// The ends of each at which the two stand on one point key, or on the
    /// cut between them.
    pub(crate) fn shared_ends(&self, other: &Self) -> Vec<(SpanEnd, SpanEnd)> {
        const ENDS: [SpanEnd; 2] = [SpanEnd::Start, SpanEnd::Stop];
        ENDS.into_iter()
            .flat_map(|x| ENDS.map(|y| (x, y)))
            .filter(|&(x, y)| self.end(x).same_place(other.end(y)))
            .collect()
    }

    /// The box of what it runs over.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a box builder, its cover's
    // bracketed box
    pub(crate) fn boxed(&self, body: &Body<T>, pad: f64) -> bvh::Aabb
    where
        T: geom_core::Bounds,
    {
        if self.ends.iter().all(|end| end.vertex().is_some()) {
            // cover-reader: prunes — two edges of one loop whose padded boxes clear are never handed to the meeting reader: a bigger box costs a pair the exact reading
            return crate::boxes::edge_box(body, self.edge, pad);
        }
        let (carrier, (t0, t1)) = (self.span.carrier(), self.span.params());
        let ends = (carrier.eval(t0), carrier.eval(t1));
        let window = geom::cover::ParamWindow::new(t0, t1);
        // cover-reader: prunes — two edges of one loop whose padded boxes clear are never handed to the meeting reader: a bigger box costs a pair the exact reading
        crate::boxes::cover_box(&crate::cover::edge_cover_over(carrier, window, ends), pad)
    }

    /// It cut into `parts`, its vertices' points `at`.
    pub(crate) fn parts(&self, parts: &[(T, T)], at: [Point3<T>; 2], band: Band) -> Vec<Self> {
        let last = parts.len();
        let part = |(k, &run): (usize, &(T, T))| {
            let mut span = Span::new(self.span.carrier(), run);
            let mut ends = [k, k + 1].map(|cut| PartEnd::Cut(self.edge, cut));
            if k == 0 {
                span = span.joined(SpanEnd::Start, at[0], band);
                ends[0] = self.ends[0];
            }
            if k + 1 == last {
                span = span.joined(SpanEnd::Stop, at[1], band);
                ends[1] = self.ends[1];
            }
            Self {
                span,
                ends,
                ..*self
            }
        };
        parts.iter().enumerate().map(part).collect()
    }

    pub(crate) fn shares_a_vertex(&self, other: &Self) -> bool {
        let vertices = |read: &Self| read.ends.map(|end| end.vertex().map(|(v, _)| v));
        let theirs = vertices(other);
        vertices(self)
            .iter()
            .any(|v| v.is_some() && theirs.contains(v))
    }
}
