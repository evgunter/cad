//! **One edge of a loop as check 9 reads it** ([`LoopEdge`]): against the
//! edges of another loop of its face (`validate`'s ring arms) and against
//! those of its own ([`crate::loop_crossing`]).

use geom::cover::Cover;
use geom::{Curve3, CurveKind};
use geom_brep::curve_pair::{
    EdgeOnFace, Hit, MeetFault, MeetRefusal, Meeting, Meetings, PartsUnread, Span, SpanEnd,
};
use geom_core::k_stats::Wanting;
use geom_core::{Band, Decide, Point3};

use crate::body::Body;
use crate::cell::Cell;
use crate::census::{ApartAsked, MeetingAsked, Past};
use crate::entity::{EdgeKey, HalfEdgeKey, VertexKey};
use crate::geometry::PointKey;
use crate::separating::ranges_apart;

/// What two edges' reading against each other came to ([`LoopEdge::meeting`]).
pub(crate) type MeetingRead<T> = (Result<Meetings<T>, MeetRefusal<T>>, Option<MeetFault>);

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
    /// Of a part, its box ([`Part::extent`]).
    extent: Option<(Point3<T>, Point3<T>)>,
}

/// A part of an edge that runs on ([`LoopEdge::runs_on`]).
#[derive(Clone, Copy)]
pub(crate) struct Part<T: geom_core::Real> {
    /// Its parameters.
    run: (T, T),
    /// The box of its cover along the world axes, its low and high corners;
    /// `None` for the whole of an edge, which has its own
    /// ([`crate::boxes::edge_box`]).
    extent: Option<(Point3<T>, Point3<T>)>,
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

/// The cover of `carrier` over the run `(t0, t1)`.
fn covered<T: Decide>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
) -> Result<Cover<T>, crate::cover::EdgeUncovered> {
    let ends = (carrier.eval(t0), carrier.eval(t1));
    let window = geom::cover::ParamWindow::new(t0, t1);
    // cover-reader: prunes — two parts whose covers clear are never handed to the meeting reader: a bigger cover costs a pair the exact reading
    crate::cover::edge_cover_over(carrier, window, ends)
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
            extent: None,
        })
    }

    /// Whether it is less than its edge: a cut ends it.
    pub(crate) fn is_a_part(&self) -> bool {
        self.ends.iter().any(|end| end.vertex().is_none())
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
    pub(crate) fn boxed(&self, body: &Body<T>, pad: f64) -> bvh::Aabb
    where
        T: geom_core::Bounds,
    {
        if self.ends.iter().all(|end| end.vertex().is_some()) {
            // cover-reader: prunes — two edges of one loop whose padded boxes clear are never handed to the meeting reader: a bigger box costs a pair the exact reading
            return crate::boxes::edge_box(body, self.edge, pad);
        }
        // cover-reader: prunes — two edges of one loop whose padded boxes clear are never handed to the meeting reader: a bigger box costs a pair the exact reading
        match self.extent {
            Some(extent) => geom::cover::padded_box(extent, pad),
            None => {
                let span = &self.span;
                crate::boxes::cover_box(&covered(span.carrier(), span.params()), pad)
            }
        }
    }

    /// Whether this and `other` are two parts of one edge that a world axis
    /// parts, by their covers' boxes. The one prune of an edge read against itself,
    /// for every reader of it.
    fn parted_from(&self, other: &Self, band: Band) -> bool {
        self.edge == other.edge
            && Wanting::reading(
                "two parts whose covers are not shown apart are read against each other, and that reading answers",
                || {
                    let (Some(a), Some(b)) = (self.extent, other.extent) else {
                        return false;
                    };
                    let along = |(lo, hi): (Point3<T>, Point3<T>)| [(lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z)];
                    let axes = along(a).into_iter().zip(along(b));
                    axes.into_iter().any(|(a, b)| ranges_apart(a, b, 0.0, band))
                },
            )
            .0
    }

    /// The parts of the whole edge that run on
    /// ([`geom_brep::curve_pair::parts_that_run_on`]), each with its box
    /// where there is more than one: the edge's alone, and no face's.
    ///
    /// # Errors
    ///
    /// [`PartsUnread`] where it is not shown to be made of such.
    pub(crate) fn runs_on(&self, band: Band) -> Result<Vec<Part<T>>, PartsUnread>
    where
        T: geom::StoresFoot,
    {
        let runs = geom_brep::curve_pair::parts_that_run_on(&self.span, band)?;
        let cut = runs.len() > 1;
        let part = |run| {
            let covered = || covered(self.span.carrier(), run).ok();
            let axes = geom::cover::BoxAxes::World;
            let extent = (cut.then(covered).flatten()).map(|cover| cover.box_in(&axes));
            Part { run, extent }
        };
        Ok(runs.into_iter().map(part).collect())
    }

    /// It cut into its `parts` ([`Self::runs_on`]), its vertices' points
    /// `at`.
    pub(crate) fn parts(&self, parts: &[Part<T>], at: [Point3<T>; 2], band: Band) -> Vec<Self>
    where
        T: geom::StoresFoot,
    {
        let last = parts.len();
        let part = |(k, &Part { run, extent }): (usize, &Part<T>)| {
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
                extent,
                ..*self
            }
        };
        parts.iter().enumerate().map(part).collect()
    }

    /// The meeting of this and `other`, `on` the two as edges of one face,
    /// with the fault that leaves it open, where one does. Two parts of one
    /// edge that are parted ([`Self::parted_from`]) have none. `whole` says of
    /// parts of two edges whether the edges stand apart past the ends they
    /// share ([`Past::whole`]).
    pub(crate) fn meeting(
        &self,
        other: &Self,
        on: Option<[&EdgeOnFace<'_, T>; 2]>,
        whole: Option<&dyn Fn() -> bool>,
        asked: ApartAsked,
        band: Band,
    ) -> MeetingRead<T>
    where
        T: geom::StoresFoot,
    {
        if self.parted_from(other, band) {
            return (Ok(crate::census::no_meetings()), None);
        }
        let ends = &self.shared_ends(other);
        let past = Past {
            ends,
            on,
            whole,
            asked,
        };
        self.read(other, past, MeetingAsked::Whole, band)
    }

    /// Whether this and `other`, an edge of another loop of the face, meet,
    /// with the fault that leaves it open, where one does. A place that both
    /// end at is a meeting of the two loops, so no end is named as shared.
    pub(crate) fn across(
        &self,
        other: &Self,
        on: Option<[&EdgeOnFace<'_, T>; 2]>,
        asked: ApartAsked,
        band: Band,
    ) -> MeetingRead<T>
    where
        T: geom::StoresFoot,
    {
        // Two loops' edges are read whole, never as parts, so no cut of one
        // stands beside the other.
        let past = Past {
            ends: &[],
            on,
            whole: None,
            asked,
        };
        self.read(other, past, MeetingAsked::Whether, band)
    }

    /// The one reading of two edges of a face, of one loop
    /// ([`Self::meeting`]) or of two ([`Self::across`]).
    fn read(
        &self,
        other: &Self,
        past: Past<'_, '_, T>,
        asked: MeetingAsked,
        band: Band,
    ) -> MeetingRead<T>
    where
        T: geom::StoresFoot,
    {
        crate::census::meet_or_apart_unlogged(&self.span, &other.span, Some(past), asked, band)
    }

    /// Whether `m`, a meeting of this and `other`, is at an end of each that
    /// is one place: the loop's own corner, the corner arm's pinch, or the
    /// cut between two parts of one edge.
    pub(crate) fn joined_at(&self, other: &Self, m: &Meeting<T>) -> bool {
        self.one_place(other, [m.on_a, m.on_b])
    }

    /// Whether `hits`, a place on this and on `other`, are an end of each and
    /// one place.
    pub(crate) fn one_place(&self, other: &Self, hits: [Hit<T>; 2]) -> bool {
        matches!(hits, [Hit::End(x), Hit::End(y)]
            if self.end(x).same_place(other.end(y)))
    }

    /// The cell that `hit`, a place on this, lies on: the vertex at an end,
    /// with its point key, or the edge.
    pub(crate) fn cell(&self, hit: Hit<T>) -> (Cell, Option<PointKey>) {
        (self.vertex(hit)).map_or((Cell::Edge(self.edge), None), |(vertex, key)| {
            (Cell::Vertex(vertex), Some(key))
        })
    }

    pub(crate) fn shares_a_vertex(&self, other: &Self) -> bool {
        let vertices = |read: &Self| read.ends.map(|end| end.vertex().map(|(v, _)| v));
        let theirs = vertices(other);
        vertices(self)
            .iter()
            .any(|v| v.is_some() && theirs.contains(v))
    }
}
