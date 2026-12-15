//! **Fusing two coincident vertices of one face**: the boolean's zips
//! and partings and the split's pinch cones
//! ([`crate::splitting`]'s `section_cones`) collapse two vertices into
//! one by a move onto one stored point, then a null joint between them
//! and its kill.

use geom_core::{Decide, Tol};

use crate::body::Body;
use crate::entity::{EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::euler::{EulerOpError, FaceSurface, MefSite, NewCurve};
use crate::euler_ring::MekrSite;
use crate::unresolved::Unresolved;

/// Where a null joint runs between two vertices of one face: from the
/// first half-edge's start to the second's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joint {
    /// Across two of its loops (`mekr`, which joins them): `target`'s
    /// loop absorbs `ring`'s.
    Loops {
        /// A half-edge of the absorbing loop, leaving the joint's start.
        target: HalfEdgeKey,
        /// A half-edge of the absorbed loop, leaving the joint's end.
        ring: HalfEdgeKey,
    },
    /// Across one loop (`mef`, which divides the face).
    Chord {
        /// The half-edge leaving the joint's start.
        he1: HalfEdgeKey,
        /// The half-edge leaving the joint's end.
        he2: HalfEdgeKey,
    },
}

impl Joint {
    /// **The joint from `he1`'s start to `he2`'s**, two half-edges of one
    /// face: across their one loop, or across their two, the face's
    /// outline absorbing the other where `he2` lies on it (`mekr`
    /// absorbs a ring into the other loop; the joint reads the same
    /// either way round). `None` where a half-edge resolves no loop or
    /// face.
    pub fn between<T: geom_core::Real>(
        body: &Body<T>,
        he1: HalfEdgeKey,
        he2: HalfEdgeKey,
    ) -> Option<Self> {
        let loop_of = |h: HalfEdgeKey| body.get_half_edge(h).map(|d| d.parent_loop);
        let (l1, l2) = (loop_of(he1)?, loop_of(he2)?);
        if l1 == l2 {
            return Some(Self::Chord { he1, he2 });
        }
        let outer = body.get_face(body.face_of_half_edge(he2)?)?.outer;
        Some(if outer == l2 {
            Self::Loops {
                target: he2,
                ring: he1,
            }
        } else {
            Self::Loops {
                target: he1,
                ring: he2,
            }
        })
    }
}

/// One fusion: `dead` collapsed onto `kept`, and the face a chord
/// divided off (a joint across two loops divides none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fused {
    /// The vertex the fusion killed.
    pub dead: VertexKey,
    /// The vertex it kept.
    pub kept: VertexKey,
    /// The face a chord's `mef` divided off, where the joint ran across
    /// one loop.
    pub divided: Option<FaceKey>,
}

/// **Fuses two coincident vertices** at the ends of `joint` onto
/// `keep`, one of them, in three steps:
///
/// 1. the other is moved onto `keep`'s stored point
///    ([`Body::join_vertices_onto`]): their distance decided in the
///    band, and every edge ending at it certified again there;
/// 2. a null joint between the two, now on one stored point, with no
///    carrier ([`crate::null`]);
/// 3. its kill onto `keep`, which moves nothing.
///
/// A chord's `mef` divides the face, and each of the two corners the
/// vertices had in it then runs from one's leaving side to the other's
/// arriving side; a joint across two loops joins them into one.
///
/// # Errors
///
/// The move's, `mef`'s, `mekr`'s or `kev`'s refusal; `desync` of the
/// key where a half-edge of the joint, or its end, no longer resolves.
pub(crate) fn fuse<T: Decide + crate::props::AtRestPolicy, E: From<EulerOpError>>(
    body: &mut Body<T>,
    joint: Joint,
    keep: VertexKey,
    desync: impl Fn(Unresolved) -> E,
    tol: Tol,
) -> Result<Fused, E> {
    let start = |body: &Body<T>, he: HalfEdgeKey| {
        body.get_half_edge(he)
            .map(|h| h.start)
            .ok_or_else(|| desync(Unresolved::Record(EntityId::HalfEdge(he))))
    };
    let ends = match joint {
        Joint::Loops { target, ring } => [target, ring],
        Joint::Chord { he1, he2 } => [he1, he2],
    };
    let [a, b] = [start(body, ends[0])?, start(body, ends[1])?];
    let dead = if a == keep { b } else { a };
    body.join_vertices_onto(&[dead], keep, tol)?;
    let (plus, minus, divided) = match joint {
        Joint::Loops { target, ring } => {
            let made = body.mekr(MekrSite::Cycles { target, ring }, NewCurve::Joint, tol)?;
            (made.he_plus, made.he_minus, None)
        }
        Joint::Chord { he1, he2 } => {
            let made = body.mef(
                MefSite::Chords { he1, he2 },
                NewCurve::Joint,
                FaceSurface::Inherit,
                tol,
            )?;
            (made.he_plus, made.he_minus, Some(made.face))
        }
    };
    let he = if start(body, plus)? == keep {
        plus
    } else {
        minus
    };
    body.kev_describing(he, &[], tol)?;
    Ok(Fused {
        dead,
        kept: keep,
        divided,
    })
}

impl<T: Decide> Body<T> {
    /// The door [`Construct::fuse`](crate::construction::Construct::fuse) forwards to; documented
    /// there.
    pub(crate) fn fuse_door(
        &mut self,
        joint: Joint,
        keep: VertexKey,
        tol: Tol,
    ) -> Result<Fused, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        fuse(
            self,
            joint,
            keep,
            |unresolved| {
                EulerOpError::Argument(crate::BadArgument::Stale {
                    role: "joint",
                    key: unresolved.entity(),
                })
            },
            tol,
        )
    }
}
