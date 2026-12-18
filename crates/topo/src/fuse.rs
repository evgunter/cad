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
    // pcurve-posture: Neither — the move rebinds keys and certifies again, then `mef`/`mekr` and
    // `kev_describing`, every one of them already sorted; it attaches no pcurve of its own
    // tier1: survives — a pipeline of asserting operators: the move writes only point keys of
    // vertices it decided coincident, then `mef`/`mekr` and `kev_describing`, each asserting
    pub(crate) fn fuse(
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use geom_brep::EdgeCurveSpec;
    use geom_core::{Point3, Tol, Vec3};

    use crate::body::Body;
    use crate::entity::{HalfEdgeKey, VertexKey};
    use crate::euler::{EulerOpError, FaceSurface, MefSite, MevSite, NewCurve};
    use crate::fixtures::deep_snapshot;

    /// The witness band's zero edge, ε.
    fn eps() -> f64 {
        geom_core::Band::linear(Tol::witness()).unwrap().zero()
    }

    /// A body holding a lone vertex `a` at the origin and three struts
    /// from it, to `b` at `x̂`, to `c` at `b` displaced by `dc` along `x̂`,
    /// and to `d` at `ŷ`; the strut to `b` lies on the line from `a`
    /// to `b` displaced by `db` along `x̂`, so its carrier ends `|db|`
    /// from `b`. Returns the body and `[a, b, c, d]`, with the half-edge
    /// leaving `b` along its strut.
    fn three_struts(db: f64, dc: f64) -> (Body<f64>, [VertexKey; 4], HalfEdgeKey) {
        let tol = Tol::witness();
        let a = Point3::new(0.0, 0.0, 0.0);
        let b = Point3::new(1.0, 0.0, 0.0);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
        let to_b = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                b,
                EdgeCurveSpec::line_between(a, b + Vec3::new(db, 0.0, 0.0)),
                tol,
            )
            .unwrap();
        let at_a = MevSite::Fan {
            he1: to_b.he_plus,
            he2: to_b.he_plus,
        };
        let to_c = body
            .mev_line(at_a, b + Vec3::new(dc, 0.0, 0.0), tol)
            .unwrap();
        let at_a = MevSite::Fan {
            he1: to_c.he_plus,
            he2: to_c.he_plus,
        };
        let to_d = body
            .mev_line(at_a, Point3::new(0.0, 1.0, 0.0), tol)
            .unwrap();
        (
            body,
            [seed.vertex, to_b.vertex, to_c.vertex, to_d.vertex],
            to_b.he_minus,
        )
    }

    fn key(body: &Body<f64>, v: VertexKey) -> crate::geometry::PointKey {
        body.get_vertex(v).unwrap().point
    }

    /// **Two stored points within the band of each other are one point**:
    /// the move decides their distance, whatever their bits, and rebinds
    /// the vertex onto the other's key, freeing its own.
    #[test]
    fn a_move_joins_two_stored_points_a_fraction_of_the_band_apart() {
        let (mut body, [_, b, c, _], _) = three_struts(0.0, 0.3 * eps());
        let freed = key(&body, b);
        body.join_vertices_onto(&[b], c, Tol::witness()).unwrap();
        assert_eq!(key(&body, b), key(&body, c), "b sits on c's stored point");
        assert!(body.get_point(freed).is_none(), "b's old point is freed");
    }

    /// **Two stored points apart are two points, and two in the band are
    /// not decided**: the move refuses each typed and leaves the body as
    /// it was.
    #[test]
    fn a_move_refuses_two_points_apart_and_escalates_two_in_the_band() {
        for (dc, apart) in [(20.0 * eps(), true), (3.0 * eps(), false)] {
            let (mut body, [_, b, c, _], _) = three_struts(0.0, dc);
            let before = deep_snapshot(&body);
            let got = body.join_vertices_onto(&[b], c, Tol::witness());
            match (apart, &got) {
                (true, Err(EulerOpError::PointsApart { vertex, onto, .. }))
                | (false, Err(EulerOpError::PointsUndecided { vertex, onto, .. })) => {
                    assert_eq!((*vertex, *onto), (b, c));
                }
                _ => panic!("c {dc:e} m from b: want apart = {apart}, got {got:?}"),
            }
            assert_eq!(
                deep_snapshot(&body),
                before,
                "the refused move wrote nothing"
            );
        }
    }

    /// **The move certifies again every edge ending at the moved vertex**:
    /// `b`'s strut ends 0.6 ε short of `b`, and `c` lies 0.6 ε past it,
    /// so the two points read Zero and the strut, ending at `c`, would
    /// miss its end by 1.2 ε, inside the band. The move refuses it,
    /// naming the strut, and writes nothing.
    #[test]
    fn a_move_refuses_an_edge_its_moved_end_would_leave() {
        let (mut body, [_, b, c, _], from_b) = three_struts(-0.6 * eps(), 0.6 * eps());
        let strut = body.get_half_edge(from_b).unwrap().edge;
        let before = deep_snapshot(&body);
        let got = body.join_vertices_onto(&[b], c, Tol::witness());
        assert!(
            matches!(got, Err(EulerOpError::RebasedCarrier { edge, .. }) if edge == strut),
            "the strut's end is certified again at c: {got:?}"
        );
        assert_eq!(
            deep_snapshot(&body),
            before,
            "the refused move wrote nothing"
        );
    }

    /// **A null joint decides nothing, so it sits on one stored point**:
    /// across two it is refused typed, before anything is written.
    #[test]
    fn a_null_joint_is_refused_across_two_stored_points() {
        let tol = Tol::witness();
        let (mut body, [_, b, _, d], _) = three_struts(0.0, 0.3 * eps());
        let from = |body: &Body<f64>, v: VertexKey| body.get_vertex(v).unwrap().emanating.unwrap();
        let (hb, hd) = (from(&body, b), from(&body, d));
        let before = deep_snapshot(&body);
        let got = body.mef(
            MefSite::Chords { he1: hb, he2: hd },
            NewCurve::Joint,
            FaceSurface::Inherit,
            tol,
        );
        assert!(
            matches!(got, Err(EulerOpError::JointAcrossPoints { from, to }) if (from, to) == (b, d)),
            "a joint from b to d: {got:?}"
        );
        assert_eq!(
            deep_snapshot(&body),
            before,
            "the refused joint wrote nothing"
        );
    }

    /// **A fusion of two vertices on two stored points**: the move puts
    /// the dying vertex on the kept one's point, and the joint and its
    /// kill leave one vertex there.
    #[test]
    fn a_fusion_moves_first_then_joins_and_kills_at_one_point() {
        let tol = Tol::witness();
        let (mut body, [_, b, c, _], _) = three_struts(0.0, 0.3 * eps());
        let from = |body: &Body<f64>, v: VertexKey| body.get_vertex(v).unwrap().emanating.unwrap();
        let (hb, hc) = (from(&body, b), from(&body, c));
        let kept_point = key(&body, c);
        let joint = super::Joint::between(&body, hc, hb).unwrap();
        let fused = body.fuse(joint, c, tol).unwrap();
        assert_eq!((fused.dead, fused.kept), (b, c));
        assert!(body.get_vertex(b).is_none(), "b is killed");
        assert_eq!(key(&body, c), kept_point, "c keeps its stored point");
        assert_eq!(crate::validate::validate(&body), Ok(()));
    }
}
