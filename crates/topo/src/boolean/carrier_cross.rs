//! **Where an edge meets a curved face's boundary in its own interior**:
//! an edge lying on the face's carrier, or one covered against it.
//!
//! The declared-cover arms of [`super::reduce::curved_face_arm`] place an
//! on-carrier edge's two ENDPOINTS against the face. What happens between
//! them is a question about curves, not points: on the shared carrier the
//! edge and each boundary edge of the face are two curves of one surface,
//! and wherever they meet, the edge passes into or out of the face. A
//! shaft's seam ruling running through a full-turn bore crosses the bore's
//! two rim circles that way, with both of its ends past the bore and
//! neither rim's vertex anywhere near it.
//!
//! [`boundary_crossing`] finds such a meeting, and the sweep splits both
//! edges there as it splits a wall pierce landing on a boundary edge.
//! Where either crossing edge has a face transverse to the other (a
//! bore's rim and the flat cap beyond it, which a shaft ruling crosses)
//! the planar lane records the crossing as well. Where both edges have
//! the shared carrier on both sides, this is the only recorder: measured
//! on a bore split by a circle on its own carrier and crossed by a
//! shaft's seam rulings
//! (`full_turn_bore_mate::a_bore_split_on_its_own_carrier_unions_at_the_seam_azimuth`).
//! Its other job is the certificate behind
//! [`super::reduce`]'s all-`Elsewhere` reading: a span whose interior
//! meets the boundary nowhere, with both ends outside, lies outside.
//! A covered edge OFF the carrier is read as well, for its meetings
//! alone, and split at one only where its covered parent and the face
//! leave the meeting to opposite sides (`super::reduce`'s
//! `sheets_part`): a rim whose wall is tangent to the face's carrier and
//! runs the other way from the face, meeting the face's own rim on the
//! ruling the two carriers share, touches the face only at that rim, and
//! both are split there. The two rims may be tangent in one plane
//! (`a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose`)
//! or cross there in two planes, a circle or an ellipse either side
//! (`sheets_part_on_slanted_rims`). Its `Clear` says nothing of such an
//! edge.
//!
//! **It reads, it does not solve.** Whether and where the edge meets the
//! face's boundary is the curve × face table's boundary pass
//! ([`geom_brep::curve_face::boundary`]), which reads each boundary
//! vertex on the edge and each boundary edge against it through the
//! curve-pair table. A meeting it places on the edge's interior is a
//! crossing; one at the edge's end is the endpoint arms' question. Each
//! crossing is then placed on the boundary entity it lands on by the
//! face's boundary pre-pass, which names that entity; a crossing the
//! pre-pass puts off every boundary entity is two readings that
//! disagree, and answers [`BoundaryCrossing::Unread`]. So does every
//! refusal the pass types past the band's own escalation, and a crossing
//! on a face holding a lone vertex (a pierce ring), which has no boundary
//! pre-pass: the caller keeps its frontier door.
//!
//! The rows cited here (`full_turn_bore_mate`, `a_closed_conic_in_the_partners_face`,
//! `sheets_part_on_slanted_rims`, `face_face_touch`) live in
//! `crates/sweep/tests`.

use geom_brep::curve_face::{
    self, Boundary, BoundaryRefusal, OnBoundary, StoreRefusal, StoresCrossing, TrimMember,
    stored_beside,
};
use geom_brep::curve_pair::{Hit, MeetKind, Span};
use geom_core::{Band, Decide, Point3};

use super::refusal_routes::AskedReading;
use super::{BooleanError, Operand};
use crate::body::Body;
use crate::contain::FaceContainment;
use crate::entity::{EdgeKey, FaceKey};
use crate::face_boundary::{FaceBoundary, face_boundary};

/// What [`boundary_crossing`] found along an edge.
#[derive(Debug, Clone, Copy)]
pub(super) enum BoundaryCrossing<T: geom_core::Real> {
    /// The edge meets the face's boundary at parameter `t`, strictly
    /// inside its span, at `p`; `at` is the boundary entity there. `t` and
    /// the held parameter carry the meeting's tangents, a touch's included
    /// ([`geom_brep::curve_pair::Meeting`]), and are stored as they come.
    At {
        t: T,
        p: Point3<T>,
        at: FaceContainment,
        /// The margin that decided `p` on that boundary entity.
        margin: geom_core::MarginDiag,
        /// The meeting's parameter on the boundary edge `at` names
        /// ([`Held`]).
        on_edge: Option<Held<T>>,
    },
    /// Certified: no boundary vertex or crossing lies strictly inside the
    /// edge. Its interior meets the boundary nowhere, or runs along one
    /// boundary edge over the whole span ([`Boundary::Along`]), whose
    /// ends are the edge's own.
    Clear,
    /// No reading answers: nothing is known about the interior (module
    /// docs).
    Unread,
    /// The edge and a boundary curve read in the band's gap where they
    /// can meet ([`MeetKind::Touch`]): the caller places the
    /// escalation where its frontier door stands.
    Touch(AskedReading),
}

/// A point strictly inside `carrier`'s span `(t0, t1)` where it meets
/// `face`'s boundary. A meeting is read curve against curve, so it holds
/// of any span; [`BoundaryCrossing::Clear`] says the span's interior
/// lies wholly inside or wholly outside the face only of a span lying on
/// `face`'s carrier — the caller's certificate, which this function does
/// not re-ask.
///
/// `known` is [`read_boundary`]'s.
///
/// # Errors
///
/// [`BooleanError::Escalated`] when a decision falls in band: where a
/// boundary vertex sits against the span, or the boundary pre-pass's
/// own rows. [`BooleanError::CurvedPierceEscalated`] at `edge` (an edge
/// of `y_is`'s other operand) where a decision of the meeting reading
/// does, its story [`AskedReading::of_boundary_meeting`]'s for an edge
/// `on_carrier` or not.
/// [`BooleanError::ClassificationInvariant`] where `face`, a key the
/// caller passed, does not resolve.
///
/// # Panics
///
/// Where a record past `face` does not resolve or a loop walk does not
/// close (D2 row 4): its loops, a lone vertex's point, their members, a
/// member's start point, edge and curve. `y` is the reduction's working copy, whose links
/// hold mid-operation by [`crate::live::OPERATORS_KEEP_LINKS`].
pub(super) fn boundary_crossing<T: geom_brep::ScalarLanes>(
    y: &Body<T>,
    (y_is, edge, on_carrier): (Operand, EdgeKey, bool),
    face: FaceKey,
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    known: &Known<'_, T>,
    band: Band,
) -> Result<BoundaryCrossing<T>, BooleanError> {
    let swept = Span::new(carrier, (t0, t1));
    let (t, held) = match read_boundary(y, face, &swept, known, band)? {
        Some(Ok(HeldBoundary::Meets { t, held })) => (t, held),
        Some(Ok(HeldBoundary::Along | HeldBoundary::Clear)) => {
            return Ok(BoundaryCrossing::Clear);
        }
        Some(Err(BoundaryRefusal::Met(kind @ MeetKind::Touch(_))))
            if let Some(asked) = AskedReading::of_boundary_touch(kind) =>
        {
            return Ok(BoundaryCrossing::Touch(asked));
        }
        Some(Err(refusal)) => {
            return boundary_refusal(refusal, (y_is.other(), face, edge), on_carrier)
                .map(|()| BoundaryCrossing::Unread);
        }
        None => return Ok(BoundaryCrossing::Unread),
    };
    let p = carrier.eval(t);
    Ok(
        match crate::contain::curved_boundary_containment(y, face, p, band)
            .map_err(|e| super::reduce::esc(e, y_is, face))?
        {
            Some((at, margin)) => BoundaryCrossing::At {
                t,
                p,
                at,
                margin,
                on_edge: held_on(at, held),
            },
            None => BoundaryCrossing::Unread,
        },
    )
}

/// **The boundary pass over `face`'s boundary** ([`curve_face::boundary`]),
/// read against `swept`: its answer with the place its meeting holds
/// ([`HeldBoundary`]), or its refusal; or `None` in two cases. A face
/// with an edge that holds no certified curve, which the pass cannot
/// read, answers `None` before any of the pass's decisions, so it never
/// escalates. A meeting on a face holding a lone vertex (a pierce ring)
/// answers `None` as well: the pre-pass that places a meeting cannot
/// read such a face ([`crate::contain::curved_boundary_containment`]).
/// Its clear, its run along an edge and its refusals stand as they are.
///
/// An edge that is `known` is left out of the pass, and met at the points
/// that it is known at alone ([`Known`]). Where one of them is not read
/// against the two edges the answer is `None`.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where `face` does not
/// resolve; a `known` point's own place on the two edges in band.
///
/// # Panics
///
/// As [`boundary_crossing`]'s.
pub(super) fn read_boundary<T: geom::StoresFoot>(
    y: &Body<T>,
    face: FaceKey,
    swept: &Span<'_, T>,
    known: &Known<'_, T>,
    band: Band,
) -> Result<Option<Result<HeldBoundary<T>, BoundaryRefusal>>, BooleanError> {
    let Some(mut b) = face_boundary(y, face)? else {
        return Ok(None);
    };
    let mut told = Vec::new();
    b.edges.retain(|edge| match known(edge.key) {
        Some(points) => {
            told.push((edge.key, points));
            false
        }
        None => true,
    });
    let read = {
        let held = |boundary: Boundary<T>| match boundary {
            Boundary::Meets { t, at, .. } => HeldBoundary::Meets {
                t,
                held: Held::of(&b, at),
            },
            Boundary::Along { .. } => HeldBoundary::Along,
            Boundary::Clear => HeldBoundary::Clear,
        };
        match curve_face::boundary(swept, &b.stored_spans(), &b.lone_points(), band) {
            Ok(Boundary::Meets { .. }) if !b.lone.is_empty() => None,
            answer => Some(answer.map(held)),
        }
    };
    match read {
        Some(Ok(HeldBoundary::Clear)) => known_meeting(y, swept, &told, band),
        read => Ok(read),
    }
}

/// **The points at which another reading placed an edge of the boundary and
/// the swept curve**, and there are no others: the two meet there, and not
/// where their curves say, since two readings of one place are two points.
/// None at all for an edge that the caller reads itself. `None` for one that
/// the pass is to read.
pub(super) type Known<'a, T> = dyn Fn(EdgeKey) -> Option<Vec<Point3<T>>> + 'a;

/// The first of the points `told`, each with the edge of `y` that it is on,
/// that is strictly inside `swept` and on that edge, with the place it holds
/// there; [`HeldBoundary::Clear`] where there is none, and `None` where one
/// is not read against the two.
///
/// # Errors
///
/// A point's place on either in band.
#[allow(clippy::type_complexity)]
fn known_meeting<T: geom::StoresFoot>(
    y: &Body<T>,
    swept: &Span<'_, T>,
    told: &[(EdgeKey, Vec<Point3<T>>)],
    band: Band,
) -> Result<Option<Result<HeldBoundary<T>, BoundaryRefusal>>, BooleanError> {
    for (edge, points) in told {
        let of = edge_span(y, *edge)?;
        for &point in points {
            let mut hits = [None, None];
            for (hit, span) in hits.iter_mut().zip([swept, &of]) {
                *hit = match span.contact(point, span.params().0, band) {
                    Ok(hit) => hit,
                    Err(refusal) => {
                        let asked = AskedReading::of_division_point(&refusal);
                        return asked.map_or(Ok(None), |asked| Err(asked.raise()));
                    }
                };
            }
            let [Some(Hit::On { t, .. }), Some(at)] = hits else {
                continue;
            };
            let held = match at {
                Hit::On { t, .. } => Some(Held { edge: *edge, t }),
                Hit::End(_) => None,
            };
            return Ok(Some(Ok(HeldBoundary::Meets { t, held })));
        }
    }
    Ok(Some(Ok(HeldBoundary::Clear)))
}

/// **A split parameter a meeting holds**: the parameter on a boundary
/// edge's span where the meeting reading put the point strictly inside
/// that edge ([`Boundary::Meets`]' `at`), and the edge it was read
/// on. It is minted only by [`Self::of`] and kept only by
/// [`held_on`], and it answers its parameter only for its own edge
/// ([`Self::on`]), so no split can take it for another.
///
/// A split at it rather than at the carrier's read-back of the point
/// (`reduce::split_other_at_point`) is the reading that placed the point
/// on the edge, certified on the carrier and on the branch inside the
/// span; a spline has no read-back at all.
#[derive(Debug, Clone, Copy)]
pub(super) struct Held<T> {
    edge: EdgeKey,
    t: T,
}

impl<T: Decide> Held<T> {
    /// The place a meeting of the boundary pass with `boundary` holds, `at`
    /// where the pass found it: one inside an edge, and none at a vertex.
    fn of(boundary: &FaceBoundary<'_, T>, at: OnBoundary<T>) -> Option<Self> {
        match at {
            OnBoundary::Edge(i, Hit::On { t, .. }) => Some(Self {
                edge: boundary.edges[i].key,
                t,
            }),
            OnBoundary::Edge(_, Hit::End(_)) | OnBoundary::Vertex(_) | OnBoundary::Lone(_) => None,
        }
    }
}

impl<T: Copy> Held<T> {
    /// The parameter, where `edge` is the edge it was read on.
    pub(super) fn on(self, edge: EdgeKey) -> Option<T> {
        (self.edge == edge).then_some(self.t)
    }
}

/// The boundary pass's answer ([`Boundary`]), a meeting with the place it
/// holds inside an edge, if it is inside one.
#[derive(Debug, Clone, Copy)]
pub(super) enum HeldBoundary<T: geom_core::Real> {
    Meets { t: T, held: Option<Held<T>> },
    Along,
    Clear,
}

/// **The held parameter for the boundary entity the pre-pass placed the
/// meeting's point on**: kept where the pre-pass names the edge the
/// meeting lies inside, else dropped, and the split reads the point on
/// the edge's carrier itself. A meeting at a vertex holds none, and
/// splits no boundary edge.
pub(super) fn held_on<T: geom_core::Real>(
    at: FaceContainment,
    held: Option<Held<T>>,
) -> Option<Held<T>> {
    held.filter(|h| at == FaceContainment::OnEdge(h.edge))
}

/// **The parameter `t` of `swept` as a body stores it, where `swept` comes
/// close to `y`'s boundary at `at`**: with the tangent of the equation it
/// solves ([`stored_beside`]). One the pre-pass places on a vertex solves
/// that vertex's, and any other the equation of the edge a search found it
/// beside, `u` that edge's parameter there. A meeting of the boundary pass
/// has its tangent already (`geom_brep::curve_pair::Meeting`); this is for a
/// place a search ended at ([`Span::beside`]).
///
/// At a touch the door refuses at a dual. No crossing on a trim brings it
/// one: the member lies in the face's surface, so a curve along the member
/// is along the surface, and that crossing's own door has refused it.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where `at` is no boundary
/// cell, or a cell with no curve or point; inside, [`stored_beside`]'s.
pub(super) fn stored_at<T: StoresCrossing + geom::StoresFoot>(
    y: &Body<T>,
    swept: &Span<'_, T>,
    (t, at): (T::Value, FaceContainment),
    (edge, u): (EdgeKey, T::Value),
) -> Result<Result<T, StoreRefusal>, BooleanError> {
    let held;
    let member = match at {
        FaceContainment::OnVertex(v) => {
            TrimMember::Vertex(super::ops::vertex_point(y, v).ok_or_else(super::reduce::disagree)?)
        }
        FaceContainment::OnEdge(_) => {
            held = edge_span(y, edge)?;
            TrimMember::Edge(&held, u)
        }
        FaceContainment::In | FaceContainment::Out => return Err(super::reduce::disagree()),
    };
    Ok(stored_beside(t, swept, member))
}

/// The span of `y`'s edge `edge`.
fn edge_span<T: Decide>(y: &Body<T>, edge: EdgeKey) -> Result<Span<'_, T>, BooleanError> {
    let curve = super::reduce::certified(y.proven_edge(edge))?;
    Ok(Span::new(curve.carrier(), curve.params()))
}

/// A boundary pass's refusal: an escalation is this module's, a meeting
/// in band the meeting's ([`AskedReading::of_boundary_meeting`], as the edge is `on_carrier` or
/// not), located at the edge the triple names (its operand, the curved
/// face, the edge), a reading that could not run is `Ok` (nothing is
/// known), and a misread is a kernel fault, the readings that contradict
/// named.
pub(super) fn boundary_refusal(
    refusal: BoundaryRefusal,
    (operand, face, edge): (Operand, FaceKey, EdgeKey),
    on_carrier: bool,
) -> Result<(), BooleanError> {
    match refusal {
        BoundaryRefusal::Escalated(_) => Err(AskedReading::held(AskedReading::of_boundary_vertex(
            &refusal,
        ))),
        BoundaryRefusal::Met(MeetKind::Fault { what }) => {
            Err(BooleanError::ClassificationInvariant { what })
        }
        BoundaryRefusal::Met(kind) => AskedReading::of_boundary_meeting(kind, on_carrier)
            .map_or(Ok(()), |asked| Err(asked.at(operand, face, edge))),
    }
}

/// A boundary walk that lost its face is a kernel fault of the
/// boolean's classification, named as the walk names it.
impl From<crate::face_boundary::FaceBoundaryError> for BooleanError {
    fn from(e: crate::face_boundary::FaceBoundaryError) -> Self {
        Self::ClassificationInvariant { what: e.what() }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod crossing_rows {
    //! [`super::boundary_crossing`] against a face whose boundary vertices
    //! cannot name the meeting: a tilted circle through the interior of a
    //! wall sheet's rim, which no vertex projects onto. (Coaxial
    //! iso-curves are found by either kind of candidate; this is the row
    //! that needs the meeting reading.)
    use super::{BoundaryCrossing, boundary_crossing};
    use crate::boolean::{BooleanDecision, BooleanError, Operand};
    use crate::contain::FaceContainment;
    use crate::entity::EdgeKey;
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
    use geom::Curve3;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// **A pierce ring answers what needs no placing.** The wall sheet
    /// with a lone vertex at azimuth 0.8, height 0.5 (a strut killed by
    /// `kemr`): a ruling past it, inside the sheet, is clear, and the
    /// ruling through it meets the boundary at the lone vertex, which the
    /// boundary pre-pass cannot place, so it is unread. Red when a lone
    /// vertex is left out of the pass (the ruling through it clear) or
    /// a face holding one answers nothing.
    #[test]
    fn a_pierce_ring_answers_a_clear_span_and_leaves_a_meeting_at_it_unread() {
        use crate::euler::MevSite;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::body::Body::<f64>::new();
        let frame = CylFrame::canonical(1.0);
        let face = cyl_wall_sheet(&mut body, frame, (0.2, 1.4), (0.0, 1.0), tol);
        let outer = body.get_face(face).unwrap().outer;
        let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
        else {
            panic!("the sheet's outer loop is a cycle");
        };
        let at = |u: f64, v: f64| Point3::new(u.cos(), u.sin(), v);
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: first,
                    he2: first,
                },
                at(0.8, 0.5),
                tol,
            )
            .unwrap();
        body.kemr(strut.he_plus, strut.he_minus).unwrap();
        let ruling = |u: f64| Curve3::line(at(u, 0.0), geom_core::UnitVec3::exact_z());
        let read = |u: f64| {
            boundary_crossing(
                &body,
                (Operand::B, EdgeKey::default(), true),
                face,
                &ruling(u),
                (0.2, 0.8),
                &|_| None,
                band,
            )
            .unwrap()
        };
        let past = read(0.5);
        assert!(
            matches!(past, BoundaryCrossing::Clear),
            "past the ring: {past:?}"
        );
        let through = read(0.8);
        assert!(
            matches!(through, BoundaryCrossing::Unread),
            "through it: {through:?}"
        );
    }

    /// **A held parameter is kept only for the edge it was read on**
    /// ([`super::held_on`]): the pre-pass placing the point on that edge
    /// keeps it, and one placing it on another edge or at a vertex drops
    /// it, so the split reads the point on the edge the pre-pass named.
    #[test]
    fn a_held_parameter_is_kept_only_for_its_own_edge() {
        use super::{FaceContainment, Held, held_on};
        let tol = Tol::witness();
        let mut body = crate::body::Body::<f64>::new();
        cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            tol,
        );
        let mut edges = body.edges().map(|(k, _)| k);
        let (read_on, other) = (edges.next().unwrap(), edges.next().unwrap());
        let vertex = body.vertices().map(|(k, _)| k).next().unwrap();
        let held = Some(Held {
            edge: read_on,
            t: 0.25,
        });
        let kept = held_on(FaceContainment::OnEdge(read_on), held);
        assert_eq!(kept.and_then(|h| h.on(read_on)), Some(0.25), "its own edge");
        assert_eq!(kept.and_then(|h| h.on(other)), None, "and only its own");
        assert!(
            held_on(FaceContainment::OnEdge(other), held).is_none(),
            "another edge"
        );
        assert!(
            held_on(FaceContainment::OnVertex(vertex), held).is_none(),
            "a vertex"
        );
        assert!(held_on(FaceContainment::In, held).is_none(), "the interior");
    }

    #[test]
    fn a_tilted_circle_meets_a_rim_no_vertex_projects_onto() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::body::Body::<f64>::new();
        let face = cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            tol,
        );
        // The rim point at azimuth 0.8, and a circle of radius 0.3 through
        // it whose plane holds the radial there and is tilted off both
        // the rim's plane and the rulings' direction.
        let a: f64 = 0.8;
        let radial = Vec3::new(a.cos(), a.sin(), 0.0);
        let normal = (Vec3::new(-a.sin(), a.cos(), 0.0) + Vec3::unit_z() * 0.4).normalize();
        let p = Point3::origin() + radial;
        let out = radial * 0.6 + normal.cross(radial) * 0.8;
        let tilted = Curve3::circle(p + out * 0.3, normal, geom_core::Size::fixture(0.3), -out);
        match boundary_crossing(
            &body,
            (Operand::B, EdgeKey::default(), true),
            face,
            &tilted,
            (-0.5, 0.5),
            &|_| None,
            band,
        )
        .unwrap()
        {
            BoundaryCrossing::At { t, p: q, at, .. } => {
                assert!(t.abs() < 1e-12, "the meeting is at the span's middle: {t}");
                assert!(q.distance(p) < 1e-12, "at the rim point: {q:?}");
                assert!(
                    matches!(at, FaceContainment::OnEdge(_)),
                    "on the rim edge: {at:?}"
                );
            }
            other => panic!("the rim meeting must be found: {other:?}"),
        }
    }

    /// **A swept ellipse finds the ruling and the rim it crosses.** The
    /// section of the wall sheet's cylinder by `z = 0.5 + 0.8·x`, whose
    /// parameter is the azimuth: from `1.0` to `1.6` it leaves the sheet
    /// across the ruling at azimuth `1.4`, from `0.5` to `1.2` it enters
    /// across the top rim where `cos θ = 0.625`, and from `1.0` to `1.3`
    /// it stays inside.
    #[test]
    fn a_swept_ellipse_meets_the_ruling_and_the_rim_it_crosses() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::body::Body::<f64>::new();
        let face = cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            tol,
        );
        let k = 1.64f64.sqrt();
        let section = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.5),
                Vec3::new(-0.8, 0.0, 1.0) * (1.0 / k),
                Vec3::new(1.0, 0.0, 0.8) * (1.0 / k),
            ),
            geom_core::Size::fixture(k),
            geom_core::Size::fixture(1.0),
        ));
        let crossing = |span| match boundary_crossing(
            &body,
            (Operand::B, EdgeKey::default(), true),
            face,
            &section,
            span,
            &|_| None,
            band,
        )
        .unwrap()
        {
            BoundaryCrossing::At { t, p, at, .. } => {
                assert!(
                    p.distance(section.eval(t)) < 1e-12,
                    "{span:?}: on the ellipse"
                );
                assert!(
                    matches!(at, FaceContainment::OnEdge(_)),
                    "{span:?}: on an edge: {at:?}"
                );
                Some(t)
            }
            BoundaryCrossing::Clear => None,
            BoundaryCrossing::Unread | BoundaryCrossing::Touch(_) => {
                panic!("{span:?}: every carrier here is read")
            }
        };
        let at_ruling = crossing((1.0, 1.6)).expect("the ruling is crossed");
        assert!(
            (at_ruling - 1.4).abs() < 1e-12,
            "at the ruling: {at_ruling}"
        );
        let at_rim = crossing((0.5, 1.2)).expect("the rim is crossed");
        assert!(
            (at_rim - 0.625f64.acos()).abs() < 1e-12,
            "at the rim: {at_rim}"
        );
        assert_eq!(crossing((1.0, 1.3)), None, "inside the sheet");
    }

    /// **A meeting left in band is told by whether the edge is on the wall.** A
    /// circle in the plane of a wall's rim comes within half the escalation of
    /// it from inside, at one point, and does not lie on the wall: the refusal
    /// is the meeting's ([`BooleanDecision::BoundaryMeeting`]), and says of no
    /// edge that it is on the face's carrier. The same reading of an edge that
    /// is on it says so. Red where the two are told alike.
    #[test]
    fn a_meeting_in_band_says_whether_the_edge_is_on_the_wall() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::body::Body::<f64>::new();
        let frame = CylFrame::canonical(1.0);
        let face = cyl_wall_sheet(&mut body, frame, (0.2, 1.4), (0.0, 1.0), tol);
        // Toward the rim's middle, `(cos 0.8, sin 0.8, 0)`.
        let out = Vec3::new(0.8_f64.cos(), 0.8_f64.sin(), 0.0);
        let centre = Point3::origin() + out * (0.5 - 0.5 * band.escalate());
        let size = geom_core::Size::fixture(0.5);
        let near = Curve3::circle(centre, Vec3::unit_z(), size, out);
        let told = |on_wall: bool| {
            let edge = (Operand::B, EdgeKey::default(), on_wall);
            match boundary_crossing(&body, edge, face, &near, (-0.3, 0.3), &|_| None, band) {
                Err(e @ BooleanError::CurvedPierceEscalated { asked, .. }) => {
                    let text = e.render(geom_brep::recourse::Reading::Build);
                    (
                        asked.decision(),
                        text.contains("an edge on a curved face's carrier"),
                    )
                }
                _ => panic!("half the escalation off the rim is in band"),
            }
        };
        assert_eq!(told(false), (BooleanDecision::BoundaryMeeting, false));
        assert_eq!(told(true), (BooleanDecision::CurveMeeting, true));
    }

    /// **A swept span's end is read by its chord to the meeting.** The
    /// unit cylinder's section by a plane of slope `m = 400` through
    /// `(cos θ*, sin θ*, 0.5)`, `θ* = 0.05`, whose parameter is the
    /// azimuth: its speed runs from `1` (the minor semi-axis) to about
    /// `400` (the major), and is about `20` at `θ*`, where it crosses the
    /// wall sheet's ruling, which its tangent leaves at `1/20`. With `z`
    /// the band's zero, a span starting `20·z` of parameter before `θ*`
    /// carries the meeting a chord of `400·z` inside it, its end `20·z`
    /// off the ruling, past the band, and finds it. A span starting
    /// `0.04·z` before `θ*` carries it a chord of `0.8·z` in, at its end,
    /// and is clear; read by the parameter at the major semi-axis, it
    /// would carry it `16·z` in. A span starting `0.8·z` before carries
    /// it `16·z` in, but its end lies `0.8·z` off the ruling, within the
    /// zero band: the end, read first, is a meeting, and the crossing
    /// `16·z` in, past the escalation from it, is a second in the same
    /// stretch, so whether the two are two crossings or one run is
    /// undecided and it escalates (`geom_brep::MeetRead::Stretch`).
    #[test]
    fn a_swept_spans_end_is_read_by_its_chord_to_the_meeting() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let z = band.zero();
        let theta: f64 = 0.05;
        let mut body = crate::body::Body::<f64>::new();
        let face = cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (theta, 1.0),
            (0.0, 1.0),
            tol,
        );
        let m = 400.0f64;
        let k = m.hypot(1.0);
        let section = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.5 - m * theta.cos()),
                Vec3::new(-m, 0.0, 1.0) * (1.0 / k),
                Vec3::new(1.0, 0.0, m) * (1.0 / k),
            ),
            geom_core::Size::fixture(k),
            geom_core::Size::fixture(1.0),
        ));
        let attempt = |gap: f64| {
            boundary_crossing(
                &body,
                (Operand::B, EdgeKey::default(), true),
                face,
                &section,
                (theta - gap * z, theta + 0.01),
                &|_| None,
                band,
            )
        };
        let read = |gap: f64| attempt(gap).unwrap();
        match read(20.0) {
            BoundaryCrossing::At { t, at, .. } => {
                assert!((t - theta).abs() < 1e-12, "at the ruling: {t}");
                assert!(matches!(at, FaceContainment::OnEdge(_)), "on it: {at:?}");
            }
            other => panic!("400·z inside the span, the meeting is found: {other:?}"),
        }
        assert!(
            matches!(
                attempt(0.8),
                Err(BooleanError::CurvedPierceEscalated { asked: diag, .. }) if matches!(diag.decision(), BooleanDecision::CurveMeeting) && diag.predicate == Some(geom_brep::MeetRead::Stretch.erased())
            ),
            "the end 0.8·z off the ruling and the crossing 16·z in, one stretch: {:?}",
            attempt(0.8)
        );
        assert!(
            matches!(read(0.04), BoundaryCrossing::Clear),
            "0.8·z from the span's start, the meeting is its end: {:?}",
            read(0.04)
        );
    }

    /// **A swept span crossing a rim at a shallow angle at its own end
    /// crosses nothing inside.** The section of the unit cylinder by
    /// `z = c + ½·cos(θ − 0.8)`, its top `δ = ½(1 − cos 0.05)` above the
    /// sheet's top rim, crosses the rim at its own parameters `±t_c`,
    /// `t_c ≈ 0.05`, at about `0.025` rad. A span from `t_c` inward meets
    /// the rim at its end, which the endpoint arms place. The run of its
    /// points within the band of the rim, some `10⁻⁸` long at
    /// `ε = 10⁻⁹`, is no crossing of its own, so the interior is clear. A
    /// span through both crossings is crossed at one of them. The angle
    /// holds at `ε = 10⁻⁶` too, where `0.005` rad is the basin meter's
    /// refusal (the note below), and the row is red without the run
    /// filter at every ε.
    ///
    /// (A section tangent to the rim reads `Unread`: across planes the
    /// basin meter refuses a crossing angle of zero,
    /// `work/cpair/curve-pair-polish-meters-refuse-shallow-meetings.md`.)
    #[test]
    fn a_shallow_crossing_at_the_swept_spans_end_crosses_nothing_inside() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::body::Body::<f64>::new();
        let face = cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            tol,
        );
        let (m, a) = (0.5f64, 0.8f64);
        let c = 1.0 + m * (1.0 - 0.05f64.cos()) - m;
        let k = m.hypot(1.0);
        let section = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, c),
                Vec3::new(-m * a.cos(), -m * a.sin(), 1.0) * (1.0 / k),
                Vec3::new(a.cos(), a.sin(), m) * (1.0 / k),
            ),
            geom_core::Size::fixture(k),
            geom_core::Size::fixture(1.0),
        ));
        let tc = ((1.0 - c) / m).acos();
        assert!(
            (section.eval(tc).z - 1.0).abs() < 1e-12,
            "t_c is on the top rim"
        );
        let read = |span| {
            boundary_crossing(
                &body,
                (Operand::B, EdgeKey::default(), true),
                face,
                &section,
                span,
                &|_| None,
                band,
            )
            .unwrap()
        };
        for span in [(tc, tc + 0.3), (-tc - 0.3, -tc)] {
            assert!(
                matches!(read(span), BoundaryCrossing::Clear),
                "{span:?}: starts at the crossing: {:?}",
                read(span)
            );
        }
        match read((-0.3, 0.3)) {
            BoundaryCrossing::At { t, at, .. } => {
                assert!((t.abs() - tc).abs() < 1e-6, "at a crossing: {t}");
                assert!(matches!(at, FaceContainment::OnEdge(_)), "{at:?}");
            }
            other => panic!("through both crossings: {other:?}"),
        }
    }

    /// A line along a boundary ruling that a vertex divides: parallel to
    /// the ruling, it has no closed-form meeting with it, and its span
    /// stops short of the rims, so only the vertex names the meeting.
    #[test]
    fn a_line_along_a_divided_ruling_meets_its_vertex() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::body::Body::<f64>::new();
        let face = cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            tol,
        );
        let a: f64 = 0.2;
        let foot = Point3::new(a.cos(), a.sin(), 0.0);
        let (ruling, origin) = body
            .edges()
            .find_map(|(k, e)| {
                let c = body.get_curve_geom(e.curve)?.certified()?;
                match *c.carrier() {
                    Curve3::Line(geom::Line { origin, dir })
                        if dir.get().z.abs() > 0.9
                            && Point3::new(origin.x, origin.y, 0.0).distance(foot) < 1e-12 =>
                    {
                        Some((k, origin))
                    }
                    _ => None,
                }
            })
            .expect("the ruling at azimuth 0.2");
        let dir = match *body
            .get_curve_geom(body.get_edge(ruling).unwrap().curve)
            .unwrap()
            .certified()
            .unwrap()
            .carrier()
        {
            Curve3::Line(geom::Line { dir, .. }) => dir,
            _ => panic!("a ruling is a line"),
        };
        let mid = body
            .split_edge(ruling, (0.5 - origin.z) / dir.get().z, tol)
            .unwrap()
            .vertex;
        let along = Curve3::line(foot, geom_core::UnitVec3::exact_z());
        match boundary_crossing(
            &body,
            (Operand::B, EdgeKey::default(), true),
            face,
            &along,
            (0.25, 0.75),
            &|_| None,
            band,
        )
        .unwrap()
        {
            BoundaryCrossing::At { t, at, .. } => {
                assert!((t - 0.5).abs() < 1e-12, "at the dividing vertex: {t}");
                assert_eq!(at, FaceContainment::OnVertex(mid), "the vertex itself");
            }
            other => panic!("the dividing vertex must be found: {other:?}"),
        }
    }

    /// **A torn hop past the face panics; the face itself stays the
    /// caller's.** The tilted-circle row with one boundary edge's curve
    /// dropped panics naming that curve, where a read of the miss as an
    /// unread pair would answer `Unread`; a face that
    /// does not resolve refuses typed.
    #[test]
    fn a_torn_boundary_curve_panics_and_a_stale_face_refuses_typed() {
        use crate::entity::{EntityId, GeomRef};
        use crate::live::OPERATORS_KEEP_LINKS;
        use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::body::Body::<f64>::new();
        let face = cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            tol,
        );
        let a: f64 = 0.8;
        let radial = Vec3::new(a.cos(), a.sin(), 0.0);
        let normal = (Vec3::new(-a.sin(), a.cos(), 0.0) + Vec3::unit_z() * 0.4).normalize();
        let out = radial * 0.6 + normal.cross(radial) * 0.8;
        let tilted = Curve3::circle(
            Point3::origin() + radial + out * 0.3,
            normal,
            geom_core::Size::fixture(0.3),
            -out,
        );
        assert!(
            matches!(
                boundary_crossing(
                    &body,
                    (Operand::B, EdgeKey::default(), true),
                    face,
                    &tilted,
                    (-0.5, 0.5),
                    &|_| None,
                    band
                ),
                Ok(BoundaryCrossing::At { .. })
            ),
            "the sound face meets the circle"
        );
        let mut stale = body.clone();
        stale.faces.remove(face);
        assert!(
            matches!(
                boundary_crossing(
                    &stale,
                    (Operand::B, EdgeKey::default(), true),
                    face,
                    &tilted,
                    (-0.5, 0.5),
                    &|_| None,
                    band
                ),
                Err(crate::boolean::BooleanError::ClassificationInvariant { .. })
            ),
            "a face the caller passed that does not resolve refuses typed"
        );
        let mut torn = body.clone();
        let named = crate::review_d18::tear_ring(&mut torn, face);
        assert_torn_op_panics(
            "boundary_crossing (ring)",
            &mut torn,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| {
                boundary_crossing(
                    b,
                    (Operand::B, EdgeKey::default(), true),
                    face,
                    &tilted,
                    (-0.5, 0.5),
                    &|_| None,
                    band,
                )
            },
        );
        // A member's start, on a span no candidate falls strictly inside:
        // no containment read follows, so the start is the only read that
        // passes through it.
        let clear = (0.4, 0.401);
        assert!(
            matches!(
                boundary_crossing(
                    &body,
                    (Operand::B, EdgeKey::default(), true),
                    face,
                    &tilted,
                    clear,
                    &|_| None,
                    band
                ),
                Ok(BoundaryCrossing::Clear)
            ),
            "the sound face is clear of the circle there"
        );
        let mut torn = body.clone();
        let (vertex, _) = torn.vertices().next().expect("the sheet has vertices");
        torn.vertices.remove(vertex);
        let named = format!("'s start names {}", EntityId::Vertex(vertex));
        assert_torn_op_panics(
            "boundary_crossing (start)",
            &mut torn,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| {
                boundary_crossing(
                    b,
                    (Operand::B, EdgeKey::default(), true),
                    face,
                    &tilted,
                    clear,
                    &|_| None,
                    band,
                )
            },
        );
        let (edge, curve) = body
            .edges()
            .map(|(k, e)| (k, e.curve))
            .next()
            .expect("the sheet has edges");
        body.curves.remove(curve);
        let named = format!(
            "{}'s curve names {}",
            EntityId::Edge(edge),
            GeomRef::Curve(curve)
        );
        assert_torn_op_panics(
            "boundary_crossing",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| {
                boundary_crossing(
                    b,
                    (Operand::B, EdgeKey::default(), true),
                    face,
                    &tilted,
                    (-0.5, 0.5),
                    &|_| None,
                    band,
                )
            },
        );
    }
}
