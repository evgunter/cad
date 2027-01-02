//! **Fusing two coincident vertices of one face**: the boolean's zips
//! and partings and the split's pinch cones
//! ([`crate::splitting`]'s `section_cones`) collapse two vertices into
//! one by a move onto one stored point, then a null joint between them
//! and its kill.

use geom_core::{Decide, NonzeroSign, Tol};

use crate::body::Body;
use crate::entity::{EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::euler::{EulerOpError, FaceSurface, MefSite, NewCurve};
use crate::euler_ring::MekrSite;
use crate::loop_winding::{LoopWinding, RunClosing};
use crate::unresolved::Unresolved;

/// The order the loopglue zip fuses a seam's `n` vertex pairs in:
/// pair 0 first (its `mekr` joins the two loops), then `n − 1` down to
/// 1 (each a `mef` and the `kef` of the strip behind it).
pub(crate) fn fusion_order(n: usize) -> impl Iterator<Item = usize> {
    core::iter::once(0).chain((1..n).rev())
}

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

impl Joint {
    /// **This joint, turned so that the face a chord across a hole's rim
    /// divides off is the island**: the two pieces of the rim are the hole
    /// and the island in it, and only the island's is the outline of a face.
    /// The run from the first half-edge becomes the new face's outline
    /// ([`fuse`]), and about the face's outward `normal` the island's turns
    /// counter-clockwise. `None` where that turn does not read. A joint
    /// across two loops divides nothing, and is itself.
    ///
    /// # Errors
    ///
    /// The half-edge that the run from the first never reaches.
    pub(crate) fn dividing_off_the_island<T: Decide + crate::props::AtRestPolicy>(
        self,
        body: &Body<T>,
        normal: geom_core::Vec3<T>,
        band: geom_core::Band,
    ) -> Result<Option<Self>, Unresolved> {
        let Self::Chord { he1, he2 } = self else {
            return Ok(Some(self));
        };
        let last = crate::live::proven(&body.half_edges, he2, EntityId::HalfEdge).prev;
        let turn = body
            .planar_run_winding((he1, last), RunClosing::Straight, normal, band)
            .map_err(|_| Unresolved::Walk(EntityId::HalfEdge(he2)))?;
        Ok(match turn {
            LoopWinding::Wound(Ok(NonzeroSign::Positive)) => Some(self),
            LoopWinding::Wound(Ok(NonzeroSign::Negative)) => {
                Some(Self::Chord { he1: he2, he2: he1 })
            }
            LoopWinding::Wound(Err(_))
            | LoopWinding::EnclosesNothing
            | LoopWinding::Unsupported(_) => None,
        })
    }
}

/// **One fusion, and the face a chord divided off**, where the joint ran
/// across one loop (a joint across two divides none).
///
/// The divided face's rings stay on the piece that keeps its key, whichever
/// piece they lie in, and the fusion does not read where that is. So the two
/// vertices are read through one of two exits, each of which says whose the
/// pieces are: [`Self::homing`], where the caller keeps them, and
/// [`Self::consuming`], where it does not.
#[must_use = "a fusion's divided face has rings to home: `homing` or `consuming`"]
#[derive(Debug, PartialEq, Eq)]
pub struct Fused {
    /// The vertex the fusion killed.
    dead: VertexKey,
    /// The vertex it kept.
    kept: VertexKey,
    /// The face a chord's `mef` divided off.
    divided: Option<FaceKey>,
}

impl Fused {
    /// **The fusion `(dead, kept)` of a caller that keeps the divided face**:
    /// `home` is handed the piece divided off, where there is one, to give it
    /// the rings that lie in it.
    ///
    /// # Errors
    ///
    /// `home`'s.
    pub fn homing<E>(
        self,
        home: impl FnOnce(FaceKey) -> Result<(), E>,
    ) -> Result<(VertexKey, VertexKey), E> {
        self.divided.map_or(Ok(()), home)?;
        Ok((self.dead, self.kept))
    }

    /// **The fusion `(dead, kept)` of a caller that divides no face, or
    /// keeps no piece of the one it divides**, so that which piece holds a
    /// ring says nothing of its result.
    #[must_use]
    pub const fn consuming(self) -> (VertexKey, VertexKey) {
        (self.dead, self.kept)
    }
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
/// Every refusal of the joint's site, and `keep` not one of its ends,
/// is decided before the move writes; past the move the joint's two ends
/// sit on one stored point, which its gate admits.
///
/// # Errors
///
/// [`crate::BadArgument::NotAJointEnd`]; the joint's site refusals
/// (`mef`'s or `mekr`'s); the move's; `kev`'s; `desync` of the key where
/// a half-edge of the joint, or its end, no longer resolves.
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
    let dead = match keep {
        k if k == a => b,
        k if k == b => a,
        _ => {
            return Err(EulerOpError::Argument(crate::BadArgument::NotAJointEnd {
                keep,
                ends: [a, b],
            })
            .into());
        }
    };
    // The joint's refusals of its site come before the move writes; past
    // the move its two ends sit on one stored point, so its gate admits it.
    match joint {
        Joint::Loops { target, ring } => body.cycles_site(target, ring).map(drop)?,
        Joint::Chord { he1, he2 } => body.chords_site(he1, he2).map(drop)?,
    }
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

    use super::Joint;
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
        let (hb, hc) = (from(&body, b), from(&body, c));
        let kept_point = key(&body, c);
        let joint = super::Joint::between(&body, hc, hb).unwrap();
        let fused = body.fuse(joint, c, tol).unwrap();
        assert_eq!((fused.dead, fused.kept), (b, c));
        assert!(body.get_vertex(b).is_none(), "b is killed");
        assert_eq!(key(&body, c), kept_point, "c keeps its stored point");
        assert_eq!(crate::validate::validate(&body), Ok(()));
    }

    /// The half-edge leaving `v`.
    fn from(body: &Body<f64>, v: VertexKey) -> HalfEdgeKey {
        body.get_vertex(v).unwrap().emanating.unwrap()
    }

    /// A strut from the vertex `at` leaves to `to`, on the line from
    /// `at`'s point displaced by `d` along `x̂`; returns its edge.
    fn strut_from(
        body: &mut Body<f64>,
        at: HalfEdgeKey,
        to: Point3<f64>,
        d: f64,
    ) -> crate::entity::EdgeKey {
        let start = body.get_half_edge(at).unwrap().start;
        let p = *body.get_point(key(body, start)).unwrap();
        let made = body
            .mev(
                MevSite::Fan { he1: at, he2: at },
                to,
                EdgeCurveSpec::line_between(p + Vec3::new(d, 0.0, 0.0), to),
                Tol::witness(),
            )
            .unwrap();
        body.get_half_edge(made.he_plus).unwrap().edge
    }

    /// **A fusion whose `keep` is neither end of its joint leaves the
    /// body as it found it**: refused before the move writes.
    #[test]
    fn a_fusion_keeping_neither_end_leaves_the_body_untouched() {
        let (mut body, [_, b, c, d], _) = three_struts(0.0, 0.3 * eps());
        let (hb, hd) = (from(&body, b), from(&body, d));
        let before = deep_snapshot(&body);
        let got = body.fuse(Joint::Chord { he1: hb, he2: hd }, c, Tol::witness());
        assert_eq!(
            got,
            Err(EulerOpError::Argument(crate::BadArgument::NotAJointEnd {
                keep: c,
                ends: [b, d],
            }))
        );
        assert_eq!(deep_snapshot(&body), before, "nothing moved");
    }

    /// **A fusion whose joint's site is refused leaves the body as it
    /// found it**: a joint across two loops named on one is refused
    /// before the move writes.
    #[test]
    fn a_fusion_across_two_loops_named_on_one_leaves_the_body_untouched() {
        let (mut body, [_, b, c, _], _) = three_struts(0.0, 0.3 * eps());
        let (hb, hc) = (from(&body, b), from(&body, c));
        let before = deep_snapshot(&body);
        let got = body.fuse(
            Joint::Loops {
                target: hc,
                ring: hb,
            },
            c,
            Tol::witness(),
        );
        assert!(
            matches!(got, Err(EulerOpError::SameLoop { .. })),
            "two loops named on one: {got:?}"
        );
        assert_eq!(deep_snapshot(&body), before, "nothing moved");
    }

    /// **Every edge at the moved vertex is certified again, not only
    /// the first its fan reaches**: `b` holds two struts, one of them
    /// ending 0.6 ε short of `b`, and `c` lies 0.6 ε past `b`. Whichever
    /// of the two is the short one, the move refuses it and writes
    /// nothing.
    #[test]
    fn a_move_refuses_either_of_two_struts_its_moved_end_would_leave() {
        for short_first in [true, false] {
            let (d_first, d_second) = if short_first {
                (-0.6 * eps(), 0.0)
            } else {
                (0.0, -0.6 * eps())
            };
            let (mut body, [_, b, c, _], from_b) = three_struts(d_first, 0.6 * eps());
            let first = body.get_half_edge(from_b).unwrap().edge;
            let second = strut_from(&mut body, from_b, Point3::new(1.0, 1.0, 0.0), d_second);
            let short = if short_first { first } else { second };
            let before = deep_snapshot(&body);
            let got = body.join_vertices_onto(&[b], c, Tol::witness());
            assert!(
                matches!(got, Err(EulerOpError::RebasedCarrier { edge, .. }) if edge == short),
                "short first = {short_first}: {got:?}"
            );
            assert_eq!(deep_snapshot(&body), before, "short first = {short_first}");
        }
    }

    /// **Every moved vertex's edges are certified again, not only the
    /// first's**: `b` and `x` move onto `c`; `b`'s strut meets `c`, and
    /// `x`'s ends 0.6 ε short of `x`, which lies 0.6 ε short of `c`. The
    /// move refuses `x`'s strut and writes nothing.
    #[test]
    fn a_move_of_two_vertices_refuses_the_second_ones_strut() {
        let (mut body, [_, b, c, d], _) = three_struts(0.0, 0.3 * eps());
        let x_at = Point3::new(1.0 - 0.3 * eps(), 0.0, 0.0);
        let to_x = body
            .mev(
                MevSite::Fan {
                    he1: from(&body, d),
                    he2: from(&body, d),
                },
                x_at,
                EdgeCurveSpec::line_between(
                    Point3::new(0.0, 1.0, 0.0),
                    x_at - Vec3::new(0.6 * eps(), 0.0, 0.0),
                ),
                Tol::witness(),
            )
            .unwrap();
        let x_strut = body.get_half_edge(to_x.he_plus).unwrap().edge;
        let before = deep_snapshot(&body);
        let got = body.join_vertices_onto(&[b, to_x.vertex], c, Tol::witness());
        assert!(
            matches!(got, Err(EulerOpError::RebasedCarrier { edge, .. }) if edge == x_strut),
            "x's strut is certified again at c: {got:?}"
        );
        assert_eq!(
            deep_snapshot(&body),
            before,
            "the refused move wrote nothing"
        );
    }

    /// **A self-loop at the moved vertex is certified again, both ends
    /// at the new point**: a whole-turn circle from `b`'s point 0.6 ε
    /// short of `b`, with `c` 0.6 ε past `b`, would miss by 1.2 ε; the
    /// move refuses it and writes nothing.
    #[test]
    fn a_move_refuses_a_self_loop_its_moved_vertex_would_leave() {
        let tol = Tol::witness();
        let (mut body, [_, b, c, _], from_b) = three_struts(0.0, 0.6 * eps());
        let at = Point3::new(1.0 - 0.6 * eps(), 0.0, 0.0);
        let made = crate::test_support_fixtures::mef_unit_circle(
            &mut body,
            MefSite::Chords {
                he1: from_b,
                he2: from_b,
            },
            at,
            tol,
        );
        let circle = body.get_half_edge(made.he_plus).unwrap().edge;
        let before = deep_snapshot(&body);
        let got = body.join_vertices_onto(&[b], c, tol);
        assert!(
            matches!(got, Err(EulerOpError::RebasedCarrier { edge, .. }) if edge == circle),
            "the self-loop is certified again at c: {got:?}"
        );
        assert_eq!(
            deep_snapshot(&body),
            before,
            "the refused move wrote nothing"
        );
    }

    /// **A null joint's rule is one stored point, not two equal ones**:
    /// `c` sits at `b`'s very bits on a key of its own, and the joint
    /// between them is refused.
    #[test]
    fn a_null_joint_is_refused_across_two_keys_holding_equal_points() {
        let (mut body, [_, b, c, _], _) = three_struts(0.0, 0.0);
        assert_ne!(key(&body, b), key(&body, c));
        let (hb, hc) = (from(&body, b), from(&body, c));
        let before = deep_snapshot(&body);
        let got = body.mef(
            MefSite::Chords { he1: hb, he2: hc },
            NewCurve::Joint,
            FaceSurface::Inherit,
            Tol::witness(),
        );
        assert!(
            matches!(got, Err(EulerOpError::JointAcrossPoints { from, to }) if (from, to) == (b, c)),
            "a joint from b to c: {got:?}"
        );
        assert_eq!(
            deep_snapshot(&body),
            before,
            "the refused joint wrote nothing"
        );
    }

    /// **A copy sits on its original's stored point**: `mev_copy` at a
    /// lone vertex and at a fan binds the new vertex to the old one's
    /// key, minting none.
    #[test]
    fn a_copy_sits_on_its_originals_stored_point() {
        let tol = Tol::witness();
        let (mut body, [_, b, _, _], from_b) = three_struts(0.0, 0.3 * eps());
        let at_b = *body.get_point(key(&body, b)).unwrap();
        let copy = body
            .mev_copy(
                MevSite::Fan {
                    he1: from_b,
                    he2: from_b,
                },
                crate::test_support_fixtures::unit_circle_from(at_b),
                tol,
            )
            .unwrap();
        assert_eq!(key(&body, copy.vertex), key(&body, b), "the fan's copy");
        let mut body = Body::<f64>::new();
        let origin = Point3::new(0.0, 0.0, 0.0);
        let seed = body.mvfs(origin, geom_brep::FaceSense::ALONG).unwrap();
        let copy = body
            .mev_copy(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                crate::test_support_fixtures::unit_circle_from(origin),
                tol,
            )
            .unwrap();
        assert_eq!(
            key(&body, copy.vertex),
            key(&body, seed.vertex),
            "the lone vertex's copy"
        );
    }
}
