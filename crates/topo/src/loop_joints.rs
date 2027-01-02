//! **A face's loop, joint by joint, read off the body**: at each vertex
//! of each loop of a face, the two loop edges that meet there and the
//! third edge, the one between their two walls, read a corner, a tangent
//! or a cusp ([`face_loop_joints`]).
//!
//! A joint is a fact of the body, so it is read where the body states
//! it, never decided off the two loop edges' directions, which meet at
//! a turn of about zero at a tangent joint and so cannot tell it from a
//! slight corner. Smoothness is stated per edge: the third edge's wedge
//! is what the joint is. It is read in this order: the two walls on one
//! surface record, a seam by identity (`edge_wedge`'s
//! `one_surface_seam`), no margin read; then the whole-edge fold
//! ([`crate::edge_wedge()`]), whose class must be a decided crease, seam or
//! end. A decided end is a cusp of the loop, whatever the edge stores: the
//! walls turn back on each other there. Only a stored tangency
//! (`TangentIntersection`) stands in for a class the fold leaves
//! undecided: it is a seam or an end, so the fold must have a reach to
//! read over ([`LoopJointRefusal::Unread`]). A stored `Intersection`
//! states where the edge lies and not how the walls meet along it, so it
//! answers nothing here.
//!
//! **Where no one edge lies between the two walls** (another edge ends at
//! the vertex too, as the one between two blends does), nothing there
//! states the joint, and the loop's own turn is read: the sine between the
//! two sides where they leave the vertex, about the face's normal, over the
//! part where both run. Decided past the band, it is a corner
//! ([`JointRead::Turn`]), whatever else ends there. It decides nothing else:
//! a turn of zero is a smooth joint or a cusp, and one in the band may be
//! either or a slight corner, so both refuse ([`LoopJointRefusal::Valence`]).

use geom_core::{Band, Indeterminate, MarginDiag, Sign};

use crate::{Body, EdgeKey, FaceKey, LoopKey, LoopRole, VertexKey};

geom_core::decisions! {
    /// Whether a loop turns at a vertex where no one edge lies between its
    /// two walls.
    pub enum JointTurnRead {
        /// The sine between the two sides, about the face's normal, levered
        /// at the lesser of their reaches from the vertex, metres.
        Turn,
        /// That turn's two readings disagree.
        TurnStraddle,
    }
}

/// **What a loop's joint is**: the two loop edges meet at a corner, run
/// on through it tangentially, or turn back on each other there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopJointKind {
    /// The walls meet at a crease: the loop turns there.
    Corner,
    /// The walls meet at a seam: the loop runs on smoothly.
    Tangent,
    /// The walls are tangent at an end: the loop turns back on itself.
    Cusp,
}

/// **Where a joint's kind was read**, so a reader can tell a fact the
/// body states from one a margin decided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JointRead {
    /// The two walls lie on one surface record with one sense: a seam by
    /// identity, no margin read.
    OneSurface,
    /// The third edge's stored `TangentIntersection` states it, a
    /// tangency which the fold read beside it does not refute (module
    /// docs): the kind is the store's, but the fold ran.
    Stored,
    /// The whole-edge fold decided it ([`crate::edge_wedge()`]), on a
    /// margin.
    Fold(geom_brep::WedgeClass),
    /// No one edge lies between the walls, and the turn between the loop's
    /// own two sides decided it, on a margin: a corner, always.
    Turn,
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
    /// `arriving` and across `leaving`. `None` where no one edge does, and
    /// the joint was read off the loop's own turn ([`JointRead::Turn`]).
    pub between: Option<EdgeKey>,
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
    /// The loop passes one edge twice, once each way (a slit, or a
    /// periodic face's wrap seam): the face across both passes is one,
    /// so no edge lies between two walls there.
    PassedTwice {
        /// The loop.
        r#loop: LoopKey,
        /// The vertex the loop's first pass of the edge leaves.
        vertex: VertexKey,
        /// The edge passed twice.
        edge: EdgeKey,
    },
    /// The vertex meets other than three edges, so no one edge lies
    /// between the two loop edges' walls (a fillet's edge ending at the
    /// corner, a cone's apex), and the turn between the two does not read
    /// as a corner.
    Valence {
        /// The vertex.
        vertex: VertexKey,
        /// The loop edge arriving.
        arriving: EdgeKey,
        /// The loop edge leaving.
        leaving: EdgeKey,
        /// How many half-edges leave the vertex (its orbit's length): an
        /// edge meeting it counts once per end there.
        valence: usize,
        /// What the turn between the two loop edges read.
        turn: NoTurn,
    },
    /// The fold's class of the edge between the walls is neither a
    /// decided crease nor a seam, where that edge states no tangency; or
    /// it is a lamina, where the edge states a
    /// tangency.
    Undecided {
        /// The vertex.
        vertex: VertexKey,
        /// The loop edge arriving.
        arriving: EdgeKey,
        /// The loop edge leaving.
        leaving: EdgeKey,
        /// The edge between their walls.
        between: EdgeKey,
        /// The fold's class.
        class: geom_brep::WedgeClass,
    },
    /// The edge between the walls has no wedge to read: it carries no
    /// certified curve, a face beside it has no surface yet, or the fold
    /// it needs has no reach to read over.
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

/// **Why the turn between a loop's two sides is no decided corner**
/// ([`LoopJointRefusal::Valence`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoTurn {
    /// The sides leave the vertex along one line: they run on smoothly, or
    /// turn straight back on each other.
    Straight(MarginDiag),
    /// The turn is in the band: a slight corner and a smooth joint look
    /// alike there.
    InBand(Indeterminate),
    /// There is no turn to read: a side has no certified curve, or lies on a
    /// spline, whose certificate bounds where it lies and not which way it
    /// heads; or the face has no one normal at the vertex.
    Unread,
}

impl LoopJointRefusal {
    /// **The two loop edges the joint is between**, the arriving first: one
    /// edge twice where the loop passes it twice, and `None` where the face
    /// does not resolve. By them a caller that names its edges says which
    /// corner refused.
    #[must_use]
    pub fn between(&self) -> Option<(EdgeKey, EdgeKey)> {
        match *self {
            Self::NoFace { .. } => None,
            Self::PassedTwice { edge, .. } => Some((edge, edge)),
            Self::Valence {
                arriving, leaving, ..
            }
            | Self::Undecided {
                arriving, leaving, ..
            }
            | Self::Unread {
                arriving, leaving, ..
            } => Some((arriving, leaving)),
        }
    }
}

impl core::fmt::Display for LoopJointRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match *self {
            Self::NoFace { face } => write!(f, "{face} is not a face of the body"),
            Self::PassedTwice {
                r#loop: lk,
                vertex,
                edge,
            } => write!(
                f,
                "{lk} passes {edge} twice (a slit or a wrap seam) as it leaves {vertex}, so one \
                 face lies across both passes"
            ),
            Self::Valence {
                vertex,
                arriving,
                leaving,
                valence,
                turn,
            } => {
                write!(
                    f,
                    "{vertex}, where {arriving} meets {leaving}, meets {valence} edges, not 3: \
                     no one edge lies between their walls, and "
                )?;
                match turn {
                    NoTurn::Straight(_) | NoTurn::InBand(_) => {
                        write!(f, "the two do not clearly turn there")
                    }
                    NoTurn::Unread => write!(f, "how the two turn there has no reading"),
                }
            }
            Self::Undecided {
                vertex,
                arriving,
                leaving,
                between,
                class,
            } => {
                write!(
                    f,
                    "{vertex}, where {arriving} meets {leaving}: the edge between their walls, \
                     {between}, "
                )?;
                match class {
                    geom_brep::WedgeClass::Crease => write!(f, "reads a crease"),
                    geom_brep::WedgeClass::Seam { .. } => write!(f, "reads a seam"),
                    geom_brep::WedgeClass::End { .. } => write!(
                        f,
                        "closes a cusp or a slit, where the loop turns back on itself: no \
                         tangent joint"
                    ),
                    geom_brep::WedgeClass::Lamina => write!(
                        f,
                        "holds its walls in contact along it, a lamina: neither a crease nor a seam"
                    ),
                    geom_brep::WedgeClass::Mixed(stations) => write!(f, "reads mixed: {stations}"),
                    geom_brep::WedgeClass::InBand(_) => {
                        write!(f, "reads in band, neither a decided crease nor a seam")
                    }
                }
            }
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
        .map(|(cycle, role)| joints_of(body, (face, cycle, role), band))
        .collect()
}

/// **One loop of `face`, joint by joint** (module docs), whatever the
/// face's others refuse: `None` where `of` is no loop of the face, or is
/// a lone vertex, which has no joint.
///
/// # Errors
///
/// [`LoopJointRefusal`], at the loop's first joint that has no read.
///
/// # Panics
///
/// As [`face_loop_joints`].
pub fn one_loop_joints<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    of: LoopKey,
    band: Band,
) -> Result<Option<LoopJoints>, LoopJointRefusal> {
    let view = body.face(face).ok_or(LoopJointRefusal::NoFace { face })?;
    view.cycle_loops()
        .find(|(cycle, _)| cycle.key() == of)
        .map(|(cycle, role)| joints_of(body, (face, cycle, role), band))
        .transpose()
}

/// The joints of one loop of `face`, at the start of each of its half-edges.
fn joints_of<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (face, cycle, role): (FaceKey, crate::live::CycleLoop<'_, T>, LoopRole),
    band: Band,
) -> Result<LoopJoints, LoopJointRefusal> {
    let walk = cycle.edges();
    let edges: Vec<EdgeKey> = walk.iter().map(|m| m.edge.key()).collect();
    if let Some((i, &edge)) = edges
        .iter()
        .enumerate()
        .find(|&(i, e)| edges[i + 1..].contains(e))
    {
        return Err(LoopJointRefusal::PassedTwice {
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
            joint(body, face, (arriving, leaving), band)
        })
        .collect::<Result<_, _>>()?;
    Ok(LoopJoints {
        r#loop: cycle.key(),
        role,
        joints,
    })
}

/// The joint where `face`'s loop member `arriving` hands on to `leaving`.
fn joint<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    (arriving, leaving): (
        &crate::live::EdgeMember<'_, T>,
        &crate::live::EdgeMember<'_, T>,
    ),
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
        return match turns(body, (face, vertex), (leaving.he, back), band) {
            Ok(()) => Ok(LoopJoint {
                vertex,
                arriving: arriving_edge,
                leaving: leaving_edge,
                between: None,
                kind: LoopJointKind::Corner,
                read: JointRead::Turn,
            }),
            Err(turn) => Err(LoopJointRefusal::Valence {
                vertex,
                arriving: arriving_edge,
                leaving: leaving_edge,
                valence: orbit.len(),
                turn,
            }),
        };
    };
    let between = crate::live::proven(&body.half_edges, third, crate::EntityId::HalfEdge).edge;
    let (kind, read) = wedge_of(body, between, band).map_err(|no| match no {
        NoJoint::Undecided(class) => LoopJointRefusal::Undecided {
            vertex,
            arriving: arriving_edge,
            leaving: leaving_edge,
            between,
            class,
        },
        NoJoint::Unread => LoopJointRefusal::Unread {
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
        between: Some(between),
        kind,
        read,
    })
}

/// **Whether `face`'s two sides out of `vertex` cross there**, `out` the one
/// that leaves it and `back` the one that arrives, walked backwards: `Ok`
/// where their turn about the face's normal is decided, whichever way.
///
/// The arm is the lesser of the two sides' reaches, and a sign is definite
/// only where it is at both of the arm's bounds
/// ([`geom_brep::sector_shape::CornerArm`]).
fn turns<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (face, vertex): (FaceKey, VertexKey),
    (out, back): (crate::HalfEdgeKey, crate::HalfEdgeKey),
    band: Band,
) -> Result<(), NoTurn> {
    use crate::face_normal::{NormalAtError, face_outward_normal_at};
    let leaves = |he| {
        let edge = crate::live::proven(&body.half_edges, he, crate::EntityId::HalfEdge).edge;
        let curve = body.edge(edge).and_then(|e| e.certified());
        match curve.ok_or(NoTurn::Unread)?.carrier() {
            geom::Curve3::Line(_)
            | geom::Curve3::Circle(_)
            | geom::Curve3::Ellipse(_)
            | geom::Curve3::Spiric { .. } => {}
            geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => return Err(NoTurn::Unread),
        }
        crate::star::Departure::of(body, vertex, he).map_err(|_| NoTurn::Unread)
    };
    let (out, back) = (leaves(out)?, leaves(back)?);
    let at = body.resolve_vertex_point(vertex, crate::live::Proven);
    let normal = match face_outward_normal_at(body, face, at, band) {
        Ok(Some(normal)) => normal.vec(),
        Err(NormalAtError::Escalated { diag, .. }) => return Err(NoTurn::InBand(diag)),
        Ok(None) | Err(_) => return Err(NoTurn::Unread),
    };
    let sine = normal.dot(out.dir().get().cross(back.dir().get()));
    let read = geom_brep::sector_shape::CornerArm::of(out.reach(), back.reach())
        .decide_levered_reading(
            (JointTurnRead::Turn, JointTurnRead::TurnStraddle),
            sine,
            band,
        )
        .map_err(|e| NoTurn::InBand(e.erased()))?;
    match read.sign {
        Sign::Positive | Sign::Negative => Ok(()),
        Sign::Zero => Err(NoTurn::Straight(read.margin)),
    }
}

/// Why an edge between two walls makes no joint ([`wedge_of`]).
enum NoJoint {
    Undecided(geom_brep::WedgeClass),
    Unread,
}

/// The joint an edge between two walls makes (module docs).
fn wedge_of<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    band: Band,
) -> Result<(LoopJointKind, JointRead), NoJoint> {
    use geom_brep::{EdgeDescription as D, WedgeClass as C};
    if crate::edge_wedge::one_surface_seam_of(body, edge).is_some() {
        return Ok((LoopJointKind::Tangent, JointRead::OneSurface));
    }
    let curve = body
        .edge(edge)
        .and_then(|e| e.certified())
        .ok_or(NoJoint::Unread)?;
    let stored = match curve.description() {
        D::TangentIntersection { .. } => true,
        // A branch or a row states no class. A band's row has its own from
        // the band's description, where the fold reads it.
        D::Intersection { .. } | D::OnPair { .. } | D::Chart(_) | D::Scaffold(_) => false,
    };
    let class =
        crate::edge_wedge::edge_wedge_fold_class(body, edge, band).ok_or(NoJoint::Unread)?;
    match (stored, class) {
        // A stored tangency, and a row or a crossing of the two walls, which
        // tells where the edge lies and not how they meet there: the walls of
        // a drawn cusp are described by any of the three.
        (true, C::End { .. }) => Ok((LoopJointKind::Cusp, JointRead::Stored)),
        (false, C::End { .. }) => Ok((LoopJointKind::Cusp, JointRead::Fold(class))),
        (true, C::Lamina) => Err(NoJoint::Undecided(class)),
        (true, _) => Ok((LoopJointKind::Tangent, JointRead::Stored)),
        (false, C::Crease) => Ok((LoopJointKind::Corner, JointRead::Fold(class))),
        (false, C::Seam { .. }) => Ok((LoopJointKind::Tangent, JointRead::Fold(class))),
        (false, C::Lamina | C::Mixed(_) | C::InBand(_)) => Err(NoJoint::Undecided(class)),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Band, Interval, Point3, Tol};

    use super::{JointRead, LoopJointKind, LoopJointRefusal, NoTurn, face_loop_joints};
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
                assert_eq!(
                    joint.read,
                    JointRead::Fold(geom_brep::WedgeClass::Crease),
                    "{face}: {joint:?}"
                );
                let between = joint.between.expect("three edges meet at a corner");
                let (a, b) = body.edge_vertices(between).unwrap();
                assert!(
                    joint.vertex == a || joint.vertex == b,
                    "{face}: the edge between the walls meets the joint's vertex: {joint:?}"
                );
                assert!(
                    between != joint.arriving && between != joint.leaving,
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

    /// **A strut planted at a cube's corner** is a slit on the face whose
    /// loop it lies in, which passes it twice. Each other face at the corner
    /// meets four edges there, and turns as it did.
    #[test]
    fn a_strut_at_a_corner_is_a_slit_on_its_face_and_leaves_the_others_their_corner() {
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
            Err(LoopJointRefusal::PassedTwice { edge, .. }) => {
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
            let loops = face_loop_joints(body, face, band()).expect("every joint reads");
            for joint in &loops[0].joints {
                let by_turn = joint.vertex == base;
                assert_eq!(joint.kind, LoopJointKind::Corner, "{face}: {joint:?}");
                assert_eq!(joint.read == JointRead::Turn, by_turn, "{face}: {joint:?}");
                assert_eq!(joint.between.is_none(), by_turn, "{face}: {joint:?}");
            }
        }
        assert_eq!(others, 2, "two other faces meet the strut's corner");
    }

    /// How the cap of a prism on `profile` reads at the profile's second
    /// corner, where a strut hanging in the wall beside it is a fourth edge:
    /// the joint's kind and read, or why its turn is none.
    fn beside_a_strut<T: geom_core::Decide + crate::props::AtRestPolicy>(
        profile: &[(f64, f64)],
    ) -> Result<(LoopJointKind, JointRead), NoTurn> {
        let tol = Tol::witness();
        let mut body = crate::Body::<T>::new();
        let ops = prism_ops(
            &mut body,
            profile,
            (0.0, 1.0),
            identity_map,
            FaceGeometry::Certified,
            tol,
        );
        let (x, y) = profile[1];
        let at = ops.struts[1].vertex;
        let wall = (body
            .face(ops.sides[0].face)
            .unwrap()
            .half_edges()
            .into_iter())
        .find(|&he| body.get_half_edge(he).unwrap().start == at)
        .expect("the wall before the corner ends at it");
        let end = Point3::new(
            T::from_f64(0.5 * (profile[0].0 + x)),
            T::from_f64(0.5 * (profile[0].1 + y)),
            T::from_f64(0.5),
        );
        body.mev_line(
            MevSite::Fan {
                he1: wall,
                he2: wall,
            },
            end,
            tol,
        )
        .unwrap();
        match face_loop_joints(&body, ops.seed.face, band()) {
            Ok(loops) => {
                let joint = (loops[0].joints.iter())
                    .find(|j| j.vertex == at)
                    .expect("a joint at the strut");
                assert_eq!(joint.between, None, "{joint:?}");
                Ok((joint.kind, joint.read))
            }
            Err(LoopJointRefusal::Valence {
                vertex,
                valence,
                turn,
                ..
            }) => {
                assert_eq!((vertex, valence), (at, 4));
                Err(turn)
            }
            Err(other) => panic!("the strut's vertex meets four edges: {other}"),
        }
    }

    /// **Where another edge ends at the joint, only a decided turn is a
    /// corner**, convex or reflex. Two sides that run on along one line, or
    /// turn straight back along it, have no turn, and one a few ε off
    /// straight is in band: none of them is read as a corner.
    fn a_turn_beside_a_fourth_edge_is_a_corner_only_where_decided<
        T: geom_core::Decide + crate::props::AtRestPolicy,
    >() {
        let corner = Ok((LoopJointKind::Corner, JointRead::Turn));
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        assert_eq!(beside_a_strut::<T>(&square), corner, "square");
        let reflex = [(0.0, 0.0), (1.0, 0.0), (2.0, -1.0), (2.0, 1.0), (0.0, 1.0)];
        assert_eq!(beside_a_strut::<T>(&reflex), corner, "reflex");
        let eps = Tol::witness().eps();
        let bent = |off: f64| [(0.0, 0.0), (1.0, 0.0), (2.0, off), (2.0, 1.0), (0.0, 1.0)];
        for side in [1.0, -1.0] {
            let slight = beside_a_strut::<T>(&bent(100.0 * side * eps));
            assert_eq!(slight, corner, "past the band");
            let within = beside_a_strut::<T>(&bent(4.0 * side * eps));
            assert!(matches!(within, Err(NoTurn::InBand(_))), "{within:?}");
        }
        let on = beside_a_strut::<T>(&bent(0.0));
        assert!(matches!(on, Err(NoTurn::Straight(_))), "on: {on:?}");
        let back = [(0.0, 0.0), (2.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let back = beside_a_strut::<T>(&back);
        assert!(matches!(back, Err(NoTurn::Straight(_))), "back: {back:?}");
    }

    #[test]
    fn a_turn_beside_a_fourth_edge_is_a_corner_only_where_decided_at_f64() {
        a_turn_beside_a_fourth_edge_is_a_corner_only_where_decided::<f64>();
    }

    #[test]
    fn a_turn_beside_a_fourth_edge_is_a_corner_only_where_decided_at_interval() {
        a_turn_beside_a_fourth_edge_is_a_corner_only_where_decided::<Interval>();
    }

    /// **A pillow's vertex meets two edges**: no edge lies between the
    /// two walls, and a face with no surface has no turn, so the read
    /// refuses at the first joint.
    #[test]
    fn a_pillows_vertex_of_two_edges_is_refused() {
        let pillow = crate::fixtures::ngon_pillow(3, Tol::witness());
        match face_loop_joints(&pillow.body, pillow.face_a, band()) {
            Err(LoopJointRefusal::Valence { valence, turn, .. }) => {
                assert_eq!((valence, turn), (2, NoTurn::Unread));
            }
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
        let refusal = face_loop_joints(&body, ops.seed.face, band());
        if let Err(e) = &refusal {
            let said = e.to_string();
            assert!(
                said.contains(&ops.struts[1].edge.to_string()) && said.contains("in band"),
                "the refusal names the edge and its reading: {said}"
            );
        }
        match refusal {
            Err(LoopJointRefusal::Undecided { between, class, .. }) => {
                assert_eq!(between, ops.struts[1].edge, "the strut at the flat corner");
                assert!(
                    matches!(class, geom_brep::WedgeClass::InBand(_)),
                    "{class:?}"
                );
            }
            other => panic!("the flat corner refuses: {other:?}"),
        }
    }

    /// **A straight run through a vertex reads a tangent off the fold**:
    /// the prism's strut there stores no wedge, and its two walls are
    /// two records of one plane, so the fold decides a seam.
    fn a_straight_run_reads_a_seam_off_the_fold<
        T: geom_core::Decide + crate::props::AtRestPolicy,
    >() {
        let tol = Tol::witness();
        let mut body = crate::Body::<T>::new();
        let ops = prism_ops(
            &mut body,
            &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
            (0.0, 1.0),
            identity_map,
            FaceGeometry::Certified,
            tol,
        );
        let loops = face_loop_joints(&body, ops.seed.face, band()).expect("every joint reads");
        let straight = loops[0]
            .joints
            .iter()
            .find(|j| j.between == Some(ops.struts[1].edge))
            .expect("a joint at the straight run's strut");
        assert_eq!(straight.kind, LoopJointKind::Tangent, "{straight:?}");
        assert!(
            matches!(
                straight.read,
                JointRead::Fold(geom_brep::WedgeClass::Seam { .. })
            ),
            "{straight:?}"
        );
        let corners = loops[0]
            .joints
            .iter()
            .filter(|j| j.kind == LoopJointKind::Corner)
            .count();
        assert_eq!(corners, 4, "the prism's four corners: {loops:?}");
    }

    #[test]
    fn a_straight_run_reads_a_seam_off_the_fold_at_f64() {
        a_straight_run_reads_a_seam_off_the_fold::<f64>();
    }

    #[test]
    fn a_straight_run_reads_a_seam_off_the_fold_at_interval() {
        a_straight_run_reads_a_seam_off_the_fold::<Interval>();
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
