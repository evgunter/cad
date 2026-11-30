//! **How an edge leaves a vertex**: the one record of it
//! ([`Departure`]), read off the body by one door ([`Departure::of`]),
//! which the star's walk, the cut's corners and tier 3's pinch corners
//! all read.

use geom_brep::{ConicBend, EdgeReach};
use geom_core::{Decide, Lever, Point3, Real, UnitVec3, Vec3};

use crate::body::Body;
use crate::bound_side::{BoundSupport, ConicArc};
use crate::entity::{EntityId, HalfEdgeKey, VertexKey};
use crate::live::{Proven, proven};

use super::StarFault;

/// **How an edge leaves a vertex**: the unit direction it leaves along,
/// how far it reaches from the vertex ([`EdgeReach`], read once off the
/// edge's cover from the vertex: a line's chord and a circle arc's
/// exact, an ellipse's, a spiric's or a spline's from below and from
/// above), and what stands behind the direction ([`Behind`]). No vector
/// scaled by a lever is made from it: a corner's lever is the lesser of
/// two reaches ([`geom_brep::sector_shape::CornerArm::of`]), and a point
/// it places is a vertex or a point of the edge.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Departure<T: Real> {
    dir: UnitVec3<T>,
    reach: EdgeReach<T>,
    behind: Behind<T>,
}

/// What stands behind a departure's direction.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Behind<T: Real> {
    /// A line edge: its two vertices.
    Chord {
        /// The vertex the edge leaves.
        base: Point3<T>,
        /// The edge's other end.
        far: Point3<T>,
    },
    /// A curved edge: how it bends off its tangent, and, for a circle or
    /// an ellipse, its arc out of the vertex.
    Curve {
        /// The edge's bend at the vertex.
        bend: ConicBend<T>,
        /// The edge's arc out of the vertex; `None` for a spiric or a
        /// spline.
        arc: Option<ConicArc<T>>,
        /// The edge's extent from below ([`geom_brep::edge_extent_inf`]),
        /// which the bound-side reading and its witness read until they
        /// take the reach ([`Departure::support`]).
        extent: Lever<T>,
    },
}

impl<T: Decide> Departure<T> {
    /// **The one door**: how orbit half-edge `he` leaves `vertex`, its
    /// start. A line by its chord to its far vertex; a curved edge by its
    /// walk tangent there, its bend and its arc, its reach read off its
    /// cover from the vertex ([`crate::cover::edge_reach`]).
    ///
    /// # Errors
    ///
    /// [`StarFault::NullEdge`]: the edge has no certified curve.
    pub(crate) fn of(
        body: &Body<T>,
        vertex: VertexKey,
        he: HalfEdgeKey,
    ) -> Result<Self, StarFault> {
        let far = body.proven_half_edge_end(he);
        let base = body.resolve_vertex_point(vertex, Proven);
        let p_far = body.resolve_vertex_point(far, Proven);
        let he_data = proven(&body.half_edges, he, EntityId::HalfEdge);
        let edge = body.linked_edge(he_data.edge, EntityId::HalfEdge(he), "edge");
        let curve = edge.certified().ok_or(StarFault::NullEdge(he_data.edge))?;
        Ok(match curve.carrier() {
            geom::Curve3::Line(_) => Self {
                dir: UnitVec3::chord(p_far - base).0,
                reach: EdgeReach::of_chord(base, p_far),
                behind: Behind::Chord { base, far: p_far },
            },
            geom::Curve3::Circle(..)
            | geom::Curve3::Ellipse(..)
            | geom::Curve3::Spiric { .. }
            | geom::Curve3::Nurbs(_)
            | geom::Curve3::Periodic(_) => {
                let he_plus = he == edge.record().he_plus;
                let geom_brep::ConicDeparture {
                    tangent,
                    extent,
                    bend,
                } = geom_brep::ConicDeparture::of(curve, he_plus);
                let reach = crate::cover::edge_reach(body, edge, base).unwrap_or_else(|| {
                    unreachable!("{he:?}'s edge is certified, so its reach is read")
                });
                Self {
                    dir: tangent,
                    reach,
                    behind: Behind::Curve {
                        bend,
                        arc: ConicArc::of(curve, he_plus),
                        extent,
                    },
                }
            }
        })
    }
}

impl<T: Real> Departure<T> {
    /// The unit direction the edge leaves along.
    pub(crate) fn dir(&self) -> UnitVec3<T> {
        self.dir
    }

    /// How far the edge reaches from the vertex.
    pub(crate) fn reach(&self) -> EdgeReach<T> {
        self.reach
    }

    /// What stands behind the direction.
    pub(crate) fn behind(&self) -> Behind<T> {
        self.behind
    }

    /// The edge's curvature vector where its departure is its tangent:
    /// a line's zero, a circle's or an ellipse's; `None` for a spiric or a
    /// spline, whose bend carries no bound
    /// ([`geom_brep::BendBounds::Unbounded`]).
    pub(crate) fn bend(&self) -> Option<Vec3<T>> {
        match self.behind {
            Behind::Chord { .. } => Some(Vec3::zero()),
            Behind::Curve { bend, .. } => match bend.bounds {
                geom_brep::BendBounds::Planar { .. } => Some(bend.curvature),
                geom_brep::BendBounds::Unbounded => None,
            },
        }
    }

    /// **The seam to the bound-side reading and the boolean's sector
    /// passes**, which read a bound as a [`BoundSupport`] until their own
    /// unit gives them this record
    /// (`work/oneround/the-bound-side-reading-takes-the-departure-record.md`):
    /// a line's chord, a curved edge's extent from below with its bend
    /// and its arc, as they read it before the record.
    pub(crate) fn support(&self) -> BoundSupport<T> {
        match self.behind {
            Behind::Chord { base, far } => BoundSupport::Chord { base, far },
            Behind::Curve { bend, arc, extent } => BoundSupport::Conic { extent, bend, arc },
        }
    }
}
