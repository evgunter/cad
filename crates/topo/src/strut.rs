//! **Deleting a strut from the face it lies in.** A strut here is an
//! edge whose two halves bound one face and one of whose ends is free
//! (a valence-one vertex). It encloses no area: deleting it with its free
//! end leaves the face's region as it was, whatever the edge's direction.
//! An edge whose other end is free too is a ring holding nothing but
//! itself; the first delete leaves that ring a lone vertex, and the second
//! takes the vertex with its ring ([`Body::delete_lone_ring`]).
//!
//! Two doors leave struts and delete them here:
//!
//! - the coplanar merge, whose absorption leaves the dangling legs of a
//!   seam on its survivor (`Body::merge_coplanar_faces`);
//! - the Boolean, whose zip glues a slit's face to itself where the
//!   result keeps that face on both sides of the slit's line
//!   (`boolean::slit::close_struts`), and whose sphere cut-ins leave
//!   pieces of a chart cut (`boolean::slit::close_cuts`).
//!
//! An edge whose two halves bound one face and neither of whose ends is
//! free is no strut: it closes the face across a stretch of a slit the
//! slit runs on past, and deleting it parts the slit's loop, which the
//! Boolean does with `kemr` (`boolean::slit::part_mid_slit`).
//!
//! A delete is planned, then run ([`Body::plan_strut_prune`],
//! [`Body::prune_strut`]): the plan only reads, so a door can re-check
//! what it proved between the two. A strut goes from any face, since neither
//! delete mints anything, unless a vertex that goes with it is where the
//! face's chart is singular (a sphere's pole, a cone's apex, a spline net's
//! collapsed side): a face over such a point holds it at a vertex, and the
//! strut is what puts one there. A strut that is its face's whole outline
//! stays too.

use geom_brep::chart_singularity::{singular_points, vertex_at_singular_point};
use geom_core::Band;

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopBoundary, LoopKey, VertexKey};
#[cfg(debug_assertions)]
use crate::euler::ArenaDelta;
use crate::euler::{Clearing, EulerOpError, RunExtent};
use crate::live::proven;

/// A strut delete, as [`Body::plan_strut_prune`] read it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StrutPrune {
    /// Its half running toward its free end, which `kev` takes.
    pub(crate) toward_free: HalfEdgeKey,
    /// The free end.
    pub(crate) free: VertexKey,
    /// Where the other end is free too: that end, and the loop the
    /// strut alone makes, which the first delete leaves a lone vertex.
    pub(crate) lone: Option<(VertexKey, LoopKey)>,
    /// The face the strut lies in.
    pub(crate) face: FaceKey,
}

/// Why [`Body::plan_strut_prune`] does not delete a strut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StrutRefusal {
    /// The face is curved, and a free end of the strut is on a singular
    /// point of its chart, or not decided off one; or it is curved and the
    /// strut is its whole outline, the cut that opens a face closed on
    /// itself. Or the face's surface is not described, and neither is read.
    Curved,
    /// Both ends are free and the strut is a plane face's outline: the face
    /// would be left with a lone vertex for its outline, which bounds no
    /// area.
    LoneOutline,
}

impl<T: geom_core::Real> Body<T> {
    /// **Does `toward` dangle alone at its start vertex**: is that vertex
    /// the free end of a strut? The orbit of one is the vertex
    /// [`crate::surface_boundary::tips`] reads off a loop; a wrap edge's
    /// such end is a wrap tip, any other a construction spur's.
    ///
    /// # Panics
    ///
    /// Where `toward`'s start vertex's orbit does not close: on a
    /// tier-1-valid body every orbit does.
    #[track_caller]
    pub(crate) fn strut_tip(&self, toward: HalfEdgeKey) -> bool {
        self.orbit_walk(toward).closed("orbit", toward).len() == 1
    }

    /// The half of `edge` running toward a free end of it, the plus
    /// half's end asked first; `None` where neither end is free.
    ///
    /// # Panics
    ///
    /// Where `edge` does not resolve, or an orbit does not close
    /// ([`Body::strut_tip`]).
    #[track_caller]
    pub(crate) fn toward_free_end(&self, edge: EdgeKey) -> Option<HalfEdgeKey> {
        let e = proven(&self.edges, edge, EntityId::Edge);
        [(e.he_plus, e.he_minus), (e.he_minus, e.he_plus)]
            .into_iter()
            .find(|&(_, from_free)| self.strut_tip(from_free))
            .map(|(toward, _)| toward)
    }
}

impl<T: crate::props::AtRestPolicy> Body<T> {
    /// **Plans the delete of a strut of `face`** by `toward_free`, its
    /// half running toward a free end ([`Body::toward_free_end`]). Reads
    /// only.
    ///
    /// # Errors
    ///
    /// [`StrutRefusal::Curved`] where a free end is not decided off every
    /// singular point of `face`'s chart at `band`, where the strut is the
    /// outline of a `face` that is not a plane, and where `face`'s surface
    /// is not described. [`StrutRefusal::LoneOutline`] where both ends are free and
    /// the strut is the outline of a plane face.
    ///
    /// # Panics
    ///
    /// Where `face`, `toward_free` or its mate does not resolve, or an
    /// orbit does not close.
    #[track_caller]
    pub(crate) fn plan_strut_prune(
        &self,
        face: FaceKey,
        toward_free: HalfEdgeKey,
        band: Band,
    ) -> Result<StrutPrune, StrutRefusal> {
        let view = self.proven_face(face);
        let toward = proven(&self.half_edges, toward_free, EntityId::HalfEdge);
        let (other_end, ring) = (toward.start, toward.parent_loop);
        let free = self.half_edge_end(toward_free).unwrap_or_else(|| {
            unreachable!("strut half {toward_free:?} resolved above, and a live half has an end")
        });
        let lone = self.strut_tip(toward_free).then_some((other_end, ring));
        let Ok(surface) = view.surface() else {
            return Err(StrutRefusal::Curved);
        };
        let off = core::iter::once((free, "end"))
            .chain(lone.map(|(other, _)| (other, "start")))
            .all(|(gone, link)| {
                let tip = self.linked_vertex_point(gone, EntityId::HalfEdge(toward_free), link);
                singular_points(surface)
                    .into_iter()
                    .all(|(_, point)| vertex_at_singular_point(tip, point, band) == Ok(false))
            });
        if !off {
            return Err(StrutRefusal::Curved);
        }
        if lone.is_some() && ring == view.record().outer {
            return Err(match surface {
                geom::Surface::Plane { .. } => StrutRefusal::LoneOutline,
                _ => StrutRefusal::Curved,
            });
        }
        Ok(StrutPrune {
            toward_free,
            free,
            lone,
            face,
        })
    }

    /// **Runs a planned strut delete**: `kev` deletes the strut with its
    /// free end, and where the other end was free too, the lone vertex
    /// left goes with its ring ([`Body::delete_lone_ring`]). Returns the
    /// deleted vertices, the free end first.
    ///
    /// # Errors
    ///
    /// `kev`'s refusals.
    pub(crate) fn prune_strut(
        &mut self,
        plan: &StrutPrune,
    ) -> Result<Vec<VertexKey>, EulerOpError> {
        self.kev(plan.toward_free)?;
        let mut deleted = vec![plan.free];
        if let Some((lone, ring)) = plan.lone {
            self.delete_lone_ring(plan.face, ring);
            deleted.push(lone);
        }
        Ok(deleted)
    }

    /// **Deletes the lone-vertex ring `ring` of `face` with its vertex**:
    /// one vertex and one ring fewer, and nothing minted. The ring encloses
    /// nothing and no edge meets its vertex, so the face's region, its
    /// other loops and the rows they store are left as they are, whatever
    /// surface it is on.
    ///
    /// # Panics
    ///
    /// Where `face` or `ring` does not resolve, where `ring` is no
    /// lone-vertex ring of `face`, and where a record it leaves names the
    /// ring or the vertex: every caller has just read or made the ring.
    // pcurve-posture: Neither — kill op: the loop it removes has no half-edge, so no row
    #[track_caller]
    pub(crate) fn delete_lone_ring(&mut self, face: FaceKey, ring: LoopKey) {
        #[cfg(debug_assertions)]
        let before = self.arena_counts();
        let data = proven(&self.loops, ring, EntityId::Loop);
        assert!(
            data.face == face
                && proven(&self.faces, face, EntityId::Face)
                    .rings
                    .contains(&ring),
            "{ring:?} is no ring of {face:?}"
        );
        // loop-discard: audited — a precondition, not a discard: a cycle panics here by name
        let LoopBoundary::Empty { vertex } = data.boundary else {
            unreachable!("ring {ring:?} of {face:?} is no lone vertex: it still has an edge")
        };
        let point = proven(&self.vertices, vertex, EntityId::Vertex).point;
        self.require_run_of([], ring, RunExtent::Whole, &[]);
        self.require_vertex_unnamed(vertex, &[], &[ring]);

        // ---- Mutation (infallible from here on). ----
        let Some(survivor) = self.get_face_mut(face) else {
            unreachable!("delete_lone_ring: `face` resolved above")
        };
        survivor.rings.retain(|&r| r != ring);
        self.require_loop_unlisted(ring, Clearing::default());
        self.loops.remove(ring);
        self.loop_provenance.remove(ring);
        self.drop_null_face_records_naming(ring);
        self.vertices.remove(vertex);
        self.vertex_provenance.remove(vertex);
        self.remove_point_if_orphaned(point);
        #[cfg(debug_assertions)]
        self.assert_euler_postcondition(
            before,
            ArenaDelta {
                loops: -1,
                vertices: -1,
                ..ArenaDelta::ZERO
            },
            "delete_lone_ring",
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::fixtures::{describe_pending_as, ops_segment, ops_strutted};
    use geom::Surface;
    use geom_core::{Point3, Tol, Vec3};

    /// The sphere of radius 3 whose north pole is `off` metres past
    /// `(2, 0, 0)` along `+x`, its other pole 6 m behind it.
    fn poled(off: f64) -> Surface<f64> {
        let centre = Point3::new(2.0 + off - 3.0, 0.0, 0.0);
        Surface::Sphere {
            frame: geom::Frame::new(centre, Vec3::unit_x(), Vec3::unit_y()),
            radius: geom::Radius::fixture(3.0, Tol::witness()),
        }
    }

    /// **A strut goes only where its free end is decided off the chart's
    /// poles.** A chain of two edges on a sphere, the last one's free end a
    /// multiple of ε from a pole: 5 ε is in the band and stays, 11 ε is past
    /// it and goes. The face's surface undescribed, it stays.
    #[test]
    fn a_strut_whose_tip_is_in_the_band_of_a_pole_is_not_pruned() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        for (off, stays) in [(0.0, true), (5.0, true), (11.0, false)] {
            let (mut body, seed, _, strut) = ops_strutted(tol);
            describe_pending_as(&mut body, &poled(off * band.zero()));
            let plan = body.plan_strut_prune(seed.face, strut.he_plus, band);
            let want = if stays {
                Err(StrutRefusal::Curved)
            } else {
                Ok(strut.vertex)
            };
            assert_eq!(plan.map(|plan| plan.free), want, "{off} ε off");
        }
        let (body, seed, _, strut) = ops_strutted(tol);
        let plan = body.plan_strut_prune(seed.face, strut.he_plus, band);
        assert_eq!(plan.map(|plan| plan.free), Err(StrutRefusal::Curved));
    }

    /// **A lone strut that is its face's whole outline refuses by the face's
    /// kind**: on a sphere it may be the cut that opens the face, which its
    /// readers record as a case not built; on a plane the outline would be
    /// left a lone vertex. Red where both read alike.
    #[test]
    fn a_lone_outline_on_a_curved_face_refuses_as_curved() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        for (surface, want) in [
            (poled(1.0), StrutRefusal::Curved),
            (Surface::Plane { frame }, StrutRefusal::LoneOutline),
        ] {
            let (mut body, seed, lone) = ops_segment(tol);
            describe_pending_as(&mut body, &surface);
            let plan = body.plan_strut_prune(seed.face, lone.he_plus, band);
            assert_eq!(plan.map(|plan| plan.free), Err(want));
        }
    }

    /// **A lone strut in a curved face goes unless either of its ends holds
    /// the chart's pole.** The segment from `(1, 0, 0)` to `(2, 0, 0)` is a
    /// ring of a sphere's face, whose pole stands on its far end, on its near
    /// one, or 1 m past the far one. With no pole there, the face loses the
    /// ring with its edge and both ends, and has its lone outline again.
    ///
    /// Red where only the end `kev` takes is asked for.
    #[test]
    fn a_lone_strut_stays_where_either_end_is_a_pole() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        for (off, goes) in [(0.0, false), (-1.0, false), (1.0, true)] {
            let (mut body, seed, stem, strut) = ops_strutted(tol);
            describe_pending_as(&mut body, &poled(off));
            let ring = body.kemr(stem.he_plus, stem.he_minus).unwrap().ring;
            for toward in [strut.he_plus, strut.he_minus] {
                let mut body = body.clone();
                match body.plan_strut_prune(seed.face, toward, band) {
                    Ok(plan) => {
                        assert!(goes, "a pole {off} m past the far end");
                        let mut gone = body.prune_strut(&plan).unwrap();
                        gone.sort_unstable();
                        let mut ends = vec![stem.vertex, strut.vertex];
                        ends.sort_unstable();
                        assert_eq!(gone, ends);
                        assert!(body.get_loop(ring).is_none());
                        let face = body.get_face(seed.face).unwrap();
                        assert_eq!((face.outer, face.rings.len()), (seed.r#loop, 0));
                        assert_eq!((body.edges().count(), body.vertices().count()), (0, 1));
                    }
                    Err(refusal) => {
                        assert!(!goes, "a pole {off} m past the far end");
                        assert_eq!(refusal, StrutRefusal::Curved);
                    }
                }
            }
        }
    }
}
