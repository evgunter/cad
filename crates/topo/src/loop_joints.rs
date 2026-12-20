//! **A face's loop, joint by joint, read off the body**: at each vertex
//! of each loop of a face, the two loop edges that meet there and the
//! third edge, the one between their two walls, read a corner or a
//! tangent ([`face_loop_joints`]).
//!
//! A joint is a fact of the body, so it is read where the body states
//! it, never decided off the two loop edges' directions, which meet at
//! a turn of about zero at a tangent joint and so cannot tell it from a
//! slight corner. Smoothness is stated per edge: the third edge's wedge
//! is what the joint is. It is read margin-free wherever the body
//! states it, in this order: the two walls on one surface record, a seam
//! by identity (`edge_wedge`'s `one_surface_seam`); the third edge's
//! stored description, a transverse `Intersection` (a crease) or a
//! `TangentIntersection` (a tangency); and only then the whole-edge
//! fold ([`crate::edge_wedge`]), whose verdict must be a decided crease
//! or seam.

use geom_core::Band;

use crate::{Body, EdgeKey, FaceKey, LoopKey, LoopRole, VertexKey};

/// **What a loop's joint is**: the two loop edges meet at a corner, or
/// run on through it tangentially.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopJointKind {
    /// The walls meet at a crease: the loop turns there.
    Corner,
    /// The walls meet at a seam: the loop runs on smoothly.
    Tangent,
}

/// **Where a joint's kind was read**, so a reader can tell a fact the
/// body states from one a margin decided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JointRead {
    /// The two walls lie on one surface record with one sense: a seam by
    /// identity, no margin read.
    OneSurface,
    /// The third edge's stored description states it: `Intersection` a
    /// crease, `TangentIntersection` a tangency. No margin read.
    Stored,
    /// The whole-edge fold decided it ([`crate::edge_wedge`]), on a
    /// margin.
    Fold(geom_brep::WedgeVerdict),
}

/// **One joint of a face's loop** ([`face_loop_joints`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopJoint {
    /// The vertex the joint is at.
    pub vertex: VertexKey,
    /// The loop edge that arrives at the vertex, walking the loop.
    pub arriving: EdgeKey,
    /// The loop edge that leaves it.
    pub leaving: EdgeKey,
    /// The edge between the two loop edges' walls: the faces across
    /// `arriving` and across `leaving`.
    pub between: EdgeKey,
    /// What the joint is.
    pub kind: LoopJointKind,
    /// Where `kind` was read.
    pub read: JointRead,
}

/// **One loop of a face, joint by joint**, in its walk's order: the
/// joint at the start of each of its half-edges.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopJoints {
    /// The loop.
    pub r#loop: LoopKey,
    /// Its place on the face.
    pub role: LoopRole,
    /// Its joints.
    pub joints: Vec<LoopJoint>,
}

/// **Why a face's loop has no joint read** ([`face_loop_joints`]), each
/// naming the vertex and the edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LoopJointRefusal {
    /// The face does not resolve.
    NoFace {
        /// The face asked for.
        face: FaceKey,
    },
    /// The loop passes one edge twice, once each way: a slit, whose two
    /// sides are one wall and have no edge between them.
    Slit {
        /// The loop.
        r#loop: LoopKey,
        /// The vertex the loop's first pass of the edge leaves.
        vertex: VertexKey,
        /// The edge passed twice.
        edge: EdgeKey,
    },
    /// The vertex meets other than three edges, so no one edge lies
    /// between the two loop edges' walls (a slot ending on the face's
    /// rim, a cone's apex).
    Valence {
        /// The vertex.
        vertex: VertexKey,
        /// The loop edge arriving.
        arriving: EdgeKey,
        /// The loop edge leaving.
        leaving: EdgeKey,
        /// How many edges meet there.
        valence: usize,
    },
    /// The edge between the walls states neither a crease nor a
    /// tangency, and the fold's verdict on it is neither a decided
    /// crease nor a seam.
    Undecided {
        /// The vertex.
        vertex: VertexKey,
        /// The loop edge arriving.
        arriving: EdgeKey,
        /// The loop edge leaving.
        leaving: EdgeKey,
        /// The edge between their walls.
        between: EdgeKey,
        /// The fold's verdict.
        verdict: geom_brep::WedgeVerdict,
    },
    /// The edge between the walls has no wedge to read: it carries no
    /// certified curve, or a face beside it has no surface yet.
    Unread {
        /// The vertex.
        vertex: VertexKey,
        /// The loop edge arriving.
        arriving: EdgeKey,
        /// The loop edge leaving.
        leaving: EdgeKey,
        /// The edge between their walls.
        between: EdgeKey,
    },
}

impl core::fmt::Display for LoopJointRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match *self {
            Self::NoFace { face } => write!(f, "{face} is not a face of the body"),
            Self::Slit {
                r#loop: lk,
                vertex,
                edge,
            } => write!(f, "{lk} passes {edge} twice, a slit, leaving {vertex}"),
            Self::Valence {
                vertex,
                arriving,
                leaving,
                valence,
            } => write!(
                f,
                "{vertex}, where {arriving} meets {leaving}, meets {valence} edges, not 3: no \
                 one edge lies between their walls"
            ),
            Self::Undecided {
                vertex,
                arriving,
                leaving,
                between,
                verdict,
            } => write!(
                f,
                "{vertex}, where {arriving} meets {leaving}: the edge between their walls, \
                 {between}, reads {verdict:?}, neither a decided crease nor a seam"
            ),
            Self::Unread {
                vertex,
                arriving,
                leaving,
                between,
            } => write!(
                f,
                "{vertex}, where {arriving} meets {leaving}: the edge between their walls, \
                 {between}, has no wedge to read"
            ),
        }
    }
}

impl std::error::Error for LoopJointRefusal {}

/// **Each loop of `face`, joint by joint** (module docs): the outer loop
/// ([`crate::Face::outer`]), then each ring ([`crate::Face::rings`]), in
/// order. A lone-vertex loop has no joint and is not yielded.
///
/// # Errors
///
/// [`LoopJointRefusal`], at the first joint that has no read.
///
/// # Panics
///
/// Where a loop or a vertex's orbit does not walk: a torn link (D2 row
/// 4).
pub fn face_loop_joints<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<Vec<LoopJoints>, LoopJointRefusal> {
    let view = body.face(face).ok_or(LoopJointRefusal::NoFace { face })?;
    view.cycle_loops()
        .map(|(cycle, role)| {
            let walk = cycle.edges();
            let edges: Vec<EdgeKey> = walk.iter().map(|m| m.edge.key()).collect();
            if let Some((i, &edge)) = edges
                .iter()
                .enumerate()
                .find(|&(i, e)| edges[i + 1..].contains(e))
            {
                return Err(LoopJointRefusal::Slit {
                    r#loop: cycle.key(),
                    vertex: walk[i].half.start,
                    edge,
                });
            }
            let joints = walk
                .iter()
                .enumerate()
                .map(|(i, leaving)| {
                    let arriving = &walk[(i + walk.len() - 1) % walk.len()];
                    joint(body, arriving, leaving, band)
                })
                .collect::<Result<_, _>>()?;
            Ok(LoopJoints {
                r#loop: cycle.key(),
                role,
                joints,
            })
        })
        .collect()
}

/// The joint where loop member `arriving` hands on to `leaving`.
fn joint<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    arriving: &crate::live::EdgeMember<'_, T>,
    leaving: &crate::live::EdgeMember<'_, T>,
    band: Band,
) -> Result<LoopJoint, LoopJointRefusal> {
    let vertex = leaving.half.start;
    let (arriving_edge, leaving_edge) = (arriving.edge.key(), leaving.edge.key());
    let back = crate::live::claimed(arriving.he, arriving_edge, arriving.edge.record()).mate;
    let orbit = body.vertex_orbit_linked(vertex);
    let others: Vec<crate::HalfEdgeKey> = orbit
        .iter()
        .copied()
        .filter(|&he| he != leaving.he && he != back)
        .collect();
    let (&[third], 3) = (others.as_slice(), orbit.len()) else {
        return Err(LoopJointRefusal::Valence {
            vertex,
            arriving: arriving_edge,
            leaving: leaving_edge,
            valence: orbit.len(),
        });
    };
    let between = crate::live::proven(&body.half_edges, third, crate::EntityId::HalfEdge).edge;
    let (kind, read) = wedge_of(body, between, band).map_err(|verdict| match verdict {
        Some(verdict) => LoopJointRefusal::Undecided {
            vertex,
            arriving: arriving_edge,
            leaving: leaving_edge,
            between,
            verdict,
        },
        None => LoopJointRefusal::Unread {
            vertex,
            arriving: arriving_edge,
            leaving: leaving_edge,
            between,
        },
    })?;
    Ok(LoopJoint {
        vertex,
        arriving: arriving_edge,
        leaving: leaving_edge,
        between,
        kind,
        read,
    })
}

/// The joint an edge between two walls makes (module docs): `Err` with
/// the fold's verdict where it is neither a decided crease nor a seam,
/// with `None` where the edge has no wedge to read.
fn wedge_of<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Result<(LoopJointKind, JointRead), Option<geom_brep::WedgeVerdict>> {
    if crate::edge_wedge::one_surface_seam_of(body, edge).is_some() {
        return Ok((LoopJointKind::Tangent, JointRead::OneSurface));
    }
    let curve = body.edge(edge).and_then(|e| e.certified()).ok_or(None)?;
    match curve.description() {
        geom_brep::EdgeDescription::Intersection { .. } => {
            return Ok((LoopJointKind::Corner, JointRead::Stored));
        }
        geom_brep::EdgeDescription::TangentIntersection { .. } => {
            // A stored tangency is a seam or an end; an end is a cusp of
            // the loop, no tangent joint, so a fold that decides one
            // refuses. Any other verdict leaves the store's word.
            return match crate::edge_wedge(body, edge, band) {
                Some(
                    verdict @ (geom_brep::WedgeVerdict::End { .. }
                    | geom_brep::WedgeVerdict::Lamina),
                ) => Err(Some(verdict)),
                _ => Ok((LoopJointKind::Tangent, JointRead::Stored)),
            };
        }
        geom_brep::EdgeDescription::OnPair { .. }
        | geom_brep::EdgeDescription::Chart(_)
        | geom_brep::EdgeDescription::Scaffold(_) => {}
    }
    let verdict = crate::edge_wedge(body, edge, band).ok_or(None)?;
    match verdict {
        geom_brep::WedgeVerdict::Crease { .. } => {
            Ok((LoopJointKind::Corner, JointRead::Fold(verdict)))
        }
        geom_brep::WedgeVerdict::Seam { .. } => {
            Ok((LoopJointKind::Tangent, JointRead::Fold(verdict)))
        }
        geom_brep::WedgeVerdict::End { .. }
        | geom_brep::WedgeVerdict::Lamina
        | geom_brep::WedgeVerdict::Mixed(_)
        | geom_brep::WedgeVerdict::InBand(_) => Err(Some(verdict)),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Band, Interval, Point3, Tol};

    use super::{JointRead, LoopJointKind, LoopJointRefusal, face_loop_joints};
    use crate::euler::MevSite;
    use crate::test_support_fixtures::{FaceGeometry, geometric_cube, identity_map, prism_ops};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **A cube whose chords are still scaffolds reads each corner off
    /// the fold**, at `f64` and at `Interval`: no chord states its
    /// wedge, so every joint of every face is a decided crease, and each
    /// joint names the strut or rim edge between its two walls.
    fn a_scaffolded_cube_reads_its_corners_off_the_fold<
        T: geom_core::Decide + crate::props::AtRestPolicy,
    >() {
        let cube = geometric_cube::<T>(Tol::witness());
        let body = &cube.body;
        for (face, _) in body.faces() {
            let loops = face_loop_joints(body, face, band()).expect("every joint reads");
            assert_eq!(loops.len(), 1, "{face}: one loop");
            let joints = &loops[0].joints;
            assert_eq!(joints.len(), 4, "{face}: four joints");
            for joint in joints {
                assert_eq!(joint.kind, LoopJointKind::Corner, "{face}: {joint:?}");
                assert!(
                    matches!(
                        joint.read,
                        JointRead::Fold(geom_brep::WedgeVerdict::Crease { .. })
                    ),
                    "{face}: {joint:?}"
                );
                let (a, b) = body.edge_vertices(joint.between).unwrap();
                assert!(
                    joint.vertex == a || joint.vertex == b,
                    "{face}: the edge between the walls meets the joint's vertex: {joint:?}"
                );
                assert!(
                    joint.between != joint.arriving && joint.between != joint.leaving,
                    "{face}: the edge between the walls is no loop edge: {joint:?}"
                );
            }
        }
    }

    #[test]
    fn a_scaffolded_cube_reads_its_corners_off_the_fold_at_f64() {
        a_scaffolded_cube_reads_its_corners_off_the_fold::<f64>();
    }

    #[test]
    fn a_scaffolded_cube_reads_its_corners_off_the_fold_at_interval() {
        a_scaffolded_cube_reads_its_corners_off_the_fold::<Interval>();
    }

    /// **A strut planted at a cube's corner** makes two refusals: the
    /// face whose loop it lies in passes it twice, a slit; each other
    /// face at the corner meets four edges there.
    #[test]
    fn a_strut_at_a_corner_is_a_slit_on_its_face_and_a_fourth_edge_on_the_others() {
        let tol = Tol::witness();
        let mut cube = geometric_cube::<f64>(tol);
        let he = cube.mefs[1].he_plus;
        let base = cube.body.get_half_edge(he).unwrap().start;
        let strut = cube
            .body
            .mev_line(
                MevSite::Fan { he1: he, he2: he },
                Point3::new(0.25, 0.25, 1.0),
                tol,
            )
            .unwrap();
        let body = &cube.body;
        let slit_face = body
            .get_loop(body.get_half_edge(strut.he_plus).unwrap().parent_loop)
            .unwrap()
            .face;
        match face_loop_joints(body, slit_face, band()) {
            Err(LoopJointRefusal::Slit { edge, .. }) => {
                assert_eq!(edge, strut.edge, "the slit names the strut");
            }
            other => panic!("the strut's face refuses as a slit: {other:?}"),
        }
        let mut others = 0;
        for (face, _) in body.faces() {
            let at_base = face != slit_face
                && body
                    .face(face)
                    .unwrap()
                    .half_edges()
                    .iter()
                    .any(|&h| body.get_half_edge(h).unwrap().start == base);
            if !at_base {
                continue;
            }
            others += 1;
            match face_loop_joints(body, face, band()) {
                Err(LoopJointRefusal::Valence {
                    vertex, valence, ..
                }) => {
                    assert_eq!((vertex, valence), (base, 4), "{face}");
                }
                other => panic!("{face} refuses the strut's corner: {other:?}"),
            }
        }
        assert_eq!(others, 2, "two other faces meet the strut's corner");
    }

    /// **A pillow's vertex meets two edges**: no edge lies between the
    /// two walls, so the read refuses at the first joint.
    #[test]
    fn a_pillows_vertex_of_two_edges_is_refused() {
        let pillow = crate::fixtures::ngon_pillow(3, Tol::witness());
        match face_loop_joints(&pillow.body, pillow.face_a, band()) {
            Err(LoopJointRefusal::Valence { valence, .. }) => assert_eq!(valence, 2),
            other => panic!("the pillow's face refuses: {other:?}"),
        }
    }

    /// **A corner a few ε off straight reads in band**: the prism's
    /// strut there stores no wedge, and the fold's verdict on it is
    /// neither a decided crease nor a seam.
    #[test]
    fn a_corner_in_band_is_refused_naming_its_edges() {
        let tol = Tol::witness();
        let off = 4.0 * tol.eps();
        let mut body = crate::Body::<f64>::new();
        let ops = prism_ops(
            &mut body,
            &[(0.0, 0.0), (1.0, 0.0), (2.0, off), (2.0, 1.0), (0.0, 1.0)],
            (0.0, 1.0),
            identity_map,
            FaceGeometry::Certified,
            tol,
        );
        match face_loop_joints(&body, ops.seed.face, band()) {
            Err(LoopJointRefusal::Undecided {
                between, verdict, ..
            }) => {
                assert_eq!(between, ops.struts[1].edge, "the strut at the flat corner");
                assert!(
                    matches!(verdict, geom_brep::WedgeVerdict::InBand(_)),
                    "{verdict:?}"
                );
            }
            other => panic!("the flat corner refuses: {other:?}"),
        }
    }

    #[test]
    fn a_stale_face_is_refused() {
        let cube = geometric_cube::<f64>(Tol::witness());
        let face = crate::FaceKey::default();
        assert_eq!(
            face_loop_joints(&cube.body, face, band()),
            Err(LoopJointRefusal::NoFace { face })
        );
    }
}
