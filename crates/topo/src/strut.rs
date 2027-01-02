//! **Deleting a strut from the face it lies in.** A strut here is an
//! edge whose two halves bound one face and one of whose ends is free
//! (a valence-one vertex). It encloses no area: deleting it with its free
//! end leaves the face's region as it was, whatever the edge's direction.
//! An edge whose other end is free too is a ring holding nothing but
//! itself; the first delete leaves that ring a lone vertex, which goes
//! with the ring ([`Body::delete_lone_ring`]).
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
//! what it proved between the two. A strut goes from a face on any
//! surface, since no step of the delete mints an edge, but for two cases:
//!
//! - an end that goes is where the face's chart is singular (a sphere's
//!   pole, a cone's apex, a spline net's collapsed side): a face over such
//!   a point holds it at a vertex, and the strut is what puts one there;
//! - the strut, both its ends free, is the whole of its face's outline.

use geom_brep::chart_singularity::{singular_points, vertex_at_singular_point};
use geom_core::{Band, Point3};

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopBoundary, LoopKey, VertexKey};
#[cfg(debug_assertions)]
use crate::euler::ArenaDelta;
use crate::euler::EulerOpError;
use crate::live::{linked, proven};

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
}

/// Why [`Body::plan_strut_prune`] does not delete a strut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StrutRefusal {
    /// The face is curved, and an end that would go is on a singular point
    /// of its chart, or not decided off one; or both ends are free and the
    /// strut is the face's outline, so that what is left is a closed
    /// surface with no edge on it. Or the face's surface is not described,
    /// and neither is read.
    Curved,
    /// The face is a plane, both ends are free and the strut is its
    /// outline: the face would be left with a lone vertex for its outline,
    /// which bounds no area.
    LoneOutline,
}

/// Whether a face on `surface` needs its vertex at `at`: whether `at` is,
/// or may be at `band`, a singular point of the surface's chart.
pub(crate) fn chart_needs_vertex<T: geom_core::Decide>(
    surface: &geom::Surface<T>,
    at: Point3<T>,
    band: Band,
) -> bool {
    singular_points(surface)
        .into_iter()
        .any(|(_, point)| vertex_at_singular_point(at, point, band) != Ok(false))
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
    /// [`StrutRefusal::Curved`] where an end that would go is not decided
    /// off every singular point of `face`'s chart at `band`, where both ends
    /// are free and the strut is the outline of a curved face, and where
    /// `face`'s surface is not described. [`StrutRefusal::LoneOutline`]
    /// where both ends are free and the strut is the outline of a plane
    /// face.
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
        let holder = EntityId::HalfEdge(toward_free);
        let stays = core::iter::once((free, "end"))
            .chain(lone.map(|(other, _)| (other, "start")))
            .map(|(end, field)| self.linked_vertex_point(end, holder, field))
            .any(|at| chart_needs_vertex(surface, at, band));
        if stays {
            return Err(StrutRefusal::Curved);
        }
        if lone.is_some() && ring == view.record().outer {
            return Err(if matches!(surface, geom::Surface::Plane { .. }) {
                StrutRefusal::LoneOutline
            } else {
                StrutRefusal::Curved
            });
        }
        Ok(StrutPrune {
            toward_free,
            free,
            lone,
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
            let gone = self.delete_lone_ring(ring);
            debug_assert_eq!(gone, lone, "the ring is left lone at the strut's other end");
            deleted.push(gone);
        }
        Ok(deleted)
    }

    /// **Deletes the lone-vertex ring `ring` with its vertex**, and returns
    /// the vertex. It is `mekr` of the ring to its face's outline and `kev`
    /// of that bridge, as one step in which the bridge is never made. The
    /// two undo each other's edge, so what is left of the pair is one loop
    /// and one vertex fewer (`v −1, r −1`, which keeps the Euler–Poincaré
    /// count), and no question about a curve arises: not whether one lies in
    /// the face, nor whether the vertex stands clear of the outline's.
    ///
    /// The face's other loops are not touched, and an empty loop holds no
    /// half-edge, so no pcurve row is owed.
    ///
    /// # Panics
    ///
    /// Before any write: where `ring` does not resolve, holds an edge, or is
    /// its face's outline, which bounds the face's area. Every caller proves
    /// the three. And where another record names the ring or its vertex,
    /// which none does on a tier-1-valid body.
    #[track_caller]
    pub(crate) fn delete_lone_ring(&mut self, ring: LoopKey) -> VertexKey {
        #[cfg(debug_assertions)]
        let before = self.arena_counts();
        // ---- The proofs: no write until every one holds. ----
        let record = proven(&self.loops, ring, EntityId::Loop);
        let face = record.face;
        let vertex = match record.boundary {
            LoopBoundary::Empty { vertex } => vertex,
            LoopBoundary::Cycle { first } => {
                unreachable!("ring {ring:?} is no lone vertex: it holds {first:?}")
            }
        };
        assert_ne!(
            ring,
            self.proven_face(face).record().outer,
            "a lone vertex is no hole of {face:?} but its outline, which bounds its area"
        );
        self.require_ring_unnamed(ring, [], face);
        self.require_vertex_unnamed(vertex, &[], &[ring]);
        let point = linked(
            &self.vertices,
            vertex,
            EntityId::Vertex,
            EntityId::Loop(ring),
            "boundary",
        )
        .point;
        if !matches!(
            self.proven_face(face).surface(),
            Ok(geom::Surface::Plane { .. })
        ) {
            eprintln!("INSTRUMENT lone ring of a curved face goes");
        }
        // ---- Mutation (infallible from here on). ----
        let Some(record) = self.get_face_mut(face) else {
            unreachable!("delete_lone_ring: the face resolved above")
        };
        record.rings.retain(|&l| l != ring);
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
        vertex
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::fixtures::{describe_pending_as, ops_segment, ops_strutted};
    use geom::Surface;
    use geom_core::{Tol, Vec3};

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

    /// **A lone strut that is its face's whole outline stays, and why is by
    /// the face's kind**: a sphere would be left whole with no edge on it,
    /// which its readers record as a case not built, and a plane's outline a
    /// lone vertex, which no reader's face comes to. Red where the two are
    /// one refusal.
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

    /// **A ring of one edge goes with both its vertices from any surface,
    /// unless the chart needs one of them**, by whichever half it is asked.
    /// The sphere has a pole at one end of the edge, in the band of it, and
    /// past it. What goes is the edge, its ends and its ring, and nothing
    /// else changes.
    ///
    /// Red where the end that the ring is left lone at is not asked, and
    /// where a curved face keeps the ring.
    #[test]
    fn a_ring_of_one_edge_goes_unless_the_chart_needs_an_end() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let ringed = || {
            let (mut body, _, _, strut) = ops_strutted(tol);
            let ring = body.kemr(strut.he_plus, strut.he_minus).unwrap().ring;
            let lone = crate::euler::MevSite::Lone { r#loop: ring };
            let edge = body
                .mev_line(lone, Point3::new(3.0, 0.0, 0.0), tol)
                .unwrap();
            (body, ring, edge)
        };
        let cells = |b: &Body<f64>| {
            [
                b.loops.len(),
                b.edges.len(),
                b.vertices.len(),
                b.points.len(),
            ]
        };
        for (off, stays) in [(0.0, true), (5.0, true), (11.0, false)] {
            let (mut body, ring, edge) = ringed();
            describe_pending_as(&mut body, &poled(off * band.zero()));
            let face = body.get_loop(ring).unwrap().face;
            for toward in [edge.he_plus, edge.he_minus] {
                let mut body = body.clone();
                let was = cells(&body);
                let plan = body.plan_strut_prune(face, toward, band);
                if stays {
                    assert_eq!(
                        plan.map(|p| p.free),
                        Err(StrutRefusal::Curved),
                        "{off} ε off"
                    );
                    continue;
                }
                let outline = body.get_face(face).unwrap().outer;
                let kept = body.get_loop(outline).unwrap().boundary;
                let gone = body.prune_strut(&plan.unwrap()).unwrap();
                assert_eq!(gone.len(), 2, "both its ends");
                assert_eq!(
                    cells(&body),
                    [was[0] - 1, was[1] - 1, was[2] - 2, was[3] - 2]
                );
                assert_eq!(body.get_loop(outline).unwrap().boundary, kept);
                assert_eq!(crate::validate(&body), Ok(()));
            }
        }
    }

    /// **The one step leaves what `mekr` and `kev` of the bridge leave**, in
    /// every row of the body: a cube's cap with a hole and two lone rings,
    /// each deleted either way. Only the keys that the bridge used up tell
    /// the two apart.
    ///
    /// *Breaks if* the step leaves a record that the pair takes out, or
    /// writes to the face's other loops.
    #[test]
    fn the_one_step_is_the_bridge_made_and_deleted() {
        use crate::construction::MekrSite;
        use crate::fixtures::{deep_rows, ops_holed_box};
        let tol = Tol::witness();
        let base = ops_holed_box(tol);
        let mut body = base.body;
        let face = base.seed.face;
        let outer = body.get_face(face).unwrap().outer;
        let first = |body: &Body<f64>| match body.get_loop(outer).unwrap().boundary {
            LoopBoundary::Cycle { first } => first,
            LoopBoundary::Empty { .. } => panic!("the cap has an outline"),
        };
        let anchor = first(&body);
        let z = {
            let v = body.get_half_edge(anchor).unwrap().start;
            body.get_point(body.get_vertex(v).unwrap().point).unwrap().z
        };
        let rings = [(0.1, 0.1), (0.9, 0.85)].map(|(x, y)| {
            body.ring_vertex(anchor, Point3::new(x, y, z), tol)
                .unwrap()
                .1
        });
        assert_eq!(body.get_face(face).unwrap().rings.len(), 3);
        for ring in rings {
            let mut one = body.clone();
            one.delete_lone_ring(ring);
            let mut pair = body.clone();
            let target = first(&pair);
            let bridge = pair
                .mekr_chord(MekrSite::EmptyRing { target, ring }, tol)
                .unwrap();
            pair.kev(bridge.he_plus).unwrap();
            assert_eq!(deep_rows(&one), deep_rows(&pair));
            assert_eq!(crate::validate(&one), Ok(()));
        }
    }

    /// **What is no lone ring panics before a write**: a face's outline that
    /// is a lone vertex, and a ring that holds an edge.
    #[test]
    fn what_is_no_lone_ring_panics_with_the_body_untouched() {
        use crate::fixtures::{deep_snapshot, mvfs_state, ops_holed_box};
        let tol = Tol::witness();
        let outline = mvfs_state();
        let holed = ops_holed_box(tol);
        let ring = holed.body.get_face(holed.seed.face).unwrap().rings[0];
        for (what, body, ring) in [
            ("an outline", outline.body, outline.lone_loop),
            ("a cycle", holed.body, ring),
        ] {
            let mut body = body;
            let was = deep_snapshot(&body);
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                body.delete_lone_ring(ring)
            }));
            assert!(outcome.is_err(), "{what}");
            assert_eq!(deep_snapshot(&body), was, "{what}");
        }
    }
}
