//! **Whether two faces on one carrier meet** ([`stand`]): their closures,
//! boundary included, on a plane or a curved carrier alike. A touch along an
//! edge or at a corner is a meeting, as an overlap is.
//!
//! **Each answer is shown, and neither is what is left when the other
//! fails**, so a box that some member parts and another does not gets
//! neither.
//!
//! - *They meet* where one point is read on both: a vertex of either placed
//!   in the other or on its boundary ([`placement_unheld`]), or a meeting of
//!   an edge of each ([`geom_brep::curve_pair::meet`]). A vertex is placed by
//!   its projection to the other's carrier, so this is loose by how far the
//!   two carriers lie apart, which is within the band's zero.
//! - *They are apart* where a direction parts them
//!   ([`crate::separating::apart`], [`super::faces_apart`]), or, on a carrier
//!   that does not cross itself, where no edge of one meets an edge of the
//!   other and each loop of either has a vertex placed outside the other.
//!   Then no point is common to the two. Each loop is connected and misses
//!   the other face's boundary, so it lies wholly outside the other face.
//!   Were the common part not empty, it would be closed, and it would have a
//!   boundary point on the carrier, since each face has a boundary; that
//!   point is on one face's boundary and in the other face, which no loop
//!   is. (`super::in_plane` parts two faces on one plane by this argument
//!   too. It reads each edge pair by directions, and all of them in one
//!   reading; here each pair is an attempt of its own, which can also answer
//!   that the two meet.)
//!
//! **A spline carrier may cross itself**, and there a loop of one face can
//! run through the inside of the other and meet no edge of it, so the
//! boundaries part no two spline faces ([`may_cross_itself`]). *Not yet*: two
//! of them that no direction parts are left undecided.
//!
//! **Two faces on two carriers that touch along a curve** are asked by
//! another reading ([`stand_along`]), since the argument by the boundaries
//! needs one surface: a point of the curve that both faces hold shows that
//! they meet, and a direction that parts them that they do not.
//!
//! Each reading is the band's: a gap within its zero is a touch, and a gap
//! that no reading decides leaves the question undecided, and on the record
//! as undecided, whether it stopped on a margin or on a limit.

use core::iter::once;

use geom_core::k_stats::{AttemptEnd, Earlier, Ended, read_in_turn_after, rests_undecided, step};
use geom_core::{Band, Indeterminate, MarginDiag, Point3, Sign};

use crate::body::Body;
use crate::boxes::sweep_pad;
use crate::contain::{CurvedPlacement, FaceContainment, placement_unheld};
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::live::{BoundaryMember, proven};
use crate::separating::{Item, apart};

use super::curved::{EdgeSpan, MeetingAsked, edge_span, meet_unlogged};

geom_core::decisions! {
    /// How two faces on one carrier, or on two that touch along a curve,
    /// stand to each other.
    pub enum OneCarrierRead {
        /// The two faces are apart: Positive where they are, Zero where they
        /// meet.
        Apart,
        /// The same of two faces whose carriers touch along a curve.
        ApartAlong,
    }
}

/// How two faces on one carrier, or on two that touch along a curve, stand to
/// each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stand {
    /// They share a point.
    Meet,
    /// They share none.
    Parted,
    /// No reading says.
    Unread,
}

/// One loop of a face: its vertices' points and its edges, none of them
/// where it is a lone vertex.
struct Loop<T: geom_core::Real> {
    points: Vec<Point3<T>>,
    edges: Vec<EdgeKey>,
}

/// A face's edges, each with its span where that reads.
type Spans<T> = Vec<(EdgeKey, Option<EdgeSpan<T>>)>;

fn cycles<T: geom_brep::ScalarLanes>(body: &Body<T>, face: FaceKey) -> Vec<Loop<T>> {
    (body.proven_face(face).boundary_by_loop())
        .map(|(_, members, _)| Loop {
            points: (members.iter())
                .map(|member| {
                    let v = member.vertex();
                    body.point_of(v, proven(&body.vertices, v, EntityId::Vertex))
                })
                .collect(),
            edges: (members.iter())
                .filter_map(|member| match member {
                    BoundaryMember::Edge { edge, .. } => Some(edge.key()),
                    BoundaryMember::Isolated { .. } => None,
                })
                .collect(),
        })
        .collect()
}

/// One reading of the question.
enum Probe {
    /// The axis between the two faces' anchors.
    Axis,
    /// A vertex of the loop `r#loop` of side `of`, placed in the other face.
    Vertex { of: usize, r#loop: usize, at: usize },
    /// An edge of each, by their places in each side's spans.
    Edges(usize, usize),
    /// No edge pair meets, and every loop has a vertex outside, on a carrier
    /// that does not cross itself.
    Boundaries,
    /// Every reading the census parts a face pair by. It reads the loops
    /// again, with each edge pair parted by the two edges' covers, so it can
    /// answer where the edge-pair table does not read one of the edges.
    Directions,
    /// No reading is left: where one stopped on no margin, that is said.
    Limit,
}

/// What a reading that does not answer says to the ones after them.
#[derive(Debug)]
enum Report {
    /// This loop of this side has a vertex outside the other face.
    Outside(usize, usize),
    /// An edge pair was read.
    Edges,
    Nothing,
}

/// A reading's ending where it decided and does not answer the question.
fn clear(report: Report) -> Ended<Report> {
    Ended {
        ending: AttemptEnd::Unread,
        report,
    }
}

/// A reading's ending where it did not decide.
fn open(report: Report) -> Ended<Report> {
    Ended {
        ending: AttemptEnd::Unsettled,
        report,
    }
}

/// **Whether the readings before show the two faces apart by their
/// boundaries** (module docs): no edge pair meets, and each of the `loops` of
/// either side has a vertex outside the other face.
///
/// **An answer built from abandoned attempts**, which the reader door allows
/// only where the record misses nothing by it. It counts none but those that
/// ended [`AttemptEnd::Unread`]. The door leaves that ending to an attempt
/// whose frame holds no escalation, and turns every other into
/// [`AttemptEnd::Undecided`]. So each finding counted here was decided, over
/// every member of a box, and the answer rests on nothing undecided that the
/// record does not say.
fn parted_by_boundaries(loops: [usize; 2], earlier: &Earlier<'_, Report>) -> bool {
    let decided = |end: &AttemptEnd| *end == AttemptEnd::Unread;
    let outside = |of: usize, at: usize| {
        earlier.any(|end, report| {
            decided(end) && matches!(*report, Report::Outside(s, l) if (s, l) == (of, at))
        })
    };
    !earlier.any(|end, report| matches!(report, Report::Edges) && !decided(end))
        && (0..2).all(|of| (0..loops[of]).all(|at| outside(of, at)))
}

/// **The ending of a question that no reading is left for**: undecided on no
/// margin, where some reading stopped on a limit and none on a margin (a
/// spline edge whose meetings are not read, say). Nothing is shown then, and
/// a leaf that certified would claim that every member is glued.
///
/// An escalation, and not [`geom_core::k_stats::unanswered`]'s verdict. That
/// one is for a question whose caller then refuses. Here the pair is glued
/// all the same, so a witness and a leaf that both said "unanswered" would
/// hold one record, and the leaf would certify over a member whose boxes miss.
fn stopped_on_a_limit(
    asked: OneCarrierRead,
    earlier: &Earlier<'_, Report>,
    band: Band,
) -> Ended<Report> {
    let stopped = earlier.any(|end, _| *end == AttemptEnd::Unsettled);
    if !stopped || earlier.any(|end, _| matches!(end, AttemptEnd::Undecided(_))) {
        return clear(Report::Nothing);
    }
    Ended {
        ending: AttemptEnd::Undecided(Indeterminate {
            margin: MarginDiag::INVALID,
            band,
            predicate: asked.erased(),
            terminal_sliver: false,
        }),
        report: Report::Nothing,
    }
}

/// **Whether a carrier of this kind may pass through one point of space at
/// two of its chart's.** A spline may. Each other kind is stored so that it
/// does not: a torus is a ring ([`geom::Surface::Torus`]), and a spindle one
/// sheet, cut where the torus would cross itself
/// ([`geom::Surface::Spindle`]). A cone's two nappes, and a horn's two ends,
/// meet at the apex alone. A face that holds it has it as a vertex
/// ([`crate::ValidationError::ChartSingularityNotAVertex`]), so the readings
/// of vertices and edges reach it.
fn may_cross_itself(kind: geom::SurfaceKind) -> bool {
    use geom::SurfaceKind::{
        Approx, Cone, Cylinder, EllipticCylinder, Nurbs, Plane, Sphere, Spheroid, Spindle, Torus,
    };
    match kind {
        Plane | Cylinder | EllipticCylinder | Cone | Sphere | Spheroid | Torus | Spindle => false,
        Nurbs | Approx => true,
    }
}

/// **Whether the faces `fa` and `fb`, decided on one carrier, meet**
/// (module docs). One question, read in turn and recorded once.
pub(crate) fn stand<T: geom_brep::ScalarLanes>(
    (a, fa): (&Body<T>, FaceKey),
    (b, fb): (&Body<T>, FaceKey),
    band: Band,
) -> Stand {
    let sides = [(a, fa), (b, fb)];
    let bounds = sides.map(|(body, face)| cycles(body, face));
    let vertices = bounds.iter().enumerate().flat_map(|(of, loops)| {
        loops.iter().enumerate().flat_map(move |(r#loop, l)| {
            (0..l.points.len()).map(move |at| Probe::Vertex { of, r#loop, at })
        })
    });
    // Each edge's span, read once, where no vertex answers. Its readings are
    // left on no attempt: a span that reads rests on decided ones alone, and
    // one that does not is read again by the attempt that wants it.
    let spans = std::cell::OnceCell::new();
    let spans = || -> &[Spans<T>; 2] {
        spans.get_or_init(|| {
            step(
                "a span that does not read is read again by each attempt that wants it",
                || {
                    [(a, &bounds[0]), (b, &bounds[1])].map(|(body, loops)| {
                        let edges = loops.iter().flat_map(|l| &l.edges);
                        edges.map(|&e| (e, edge_span(body, e, band))).collect()
                    })
                },
                |_| true,
            )
        })
    };
    let count = |side: usize| bounds[side].iter().map(|l| l.edges.len()).sum::<usize>();
    let (of_a, of_b) = (count(0), count(1));
    let edges = (0..of_a).flat_map(|i| (0..of_b).map(move |j| Probe::Edges(i, j)));
    // A face whose carrier does not read is taken for one that may.
    let embedded = (sides.iter()).all(|&(body, face)| {
        crate::readback::face_carrier_kind(body, face).is_ok_and(|kind| !may_cross_itself(kind))
    });
    let readings = core::iter::once(Probe::Axis)
        .chain(vertices)
        .chain(edges)
        .chain(embedded.then_some(Probe::Boundaries))
        .chain([Probe::Directions, Probe::Limit]);
    let pad = sweep_pad(band);
    let read = read_in_turn_after(OneCarrierRead::Apart, readings, |reading, earlier| {
        Ok::<_, core::convert::Infallible>(match reading {
            Probe::Axis => {
                let (x, y) = ((a, Item::Face(fa)), (b, Item::Face(fb)));
                if apart(x, y, &[], pad, band) {
                    Ok(Sign::Positive)
                } else {
                    Err(clear(Report::Nothing))
                }
            }
            Probe::Vertex { of, r#loop, at } => {
                let (body, face) = sides[1 - of];
                match placement_unheld(body, face, bounds[of][r#loop].points[at], band) {
                    Ok((CurvedPlacement::Trim(Some(FaceContainment::Out)), ..)) => {
                        Err(clear(Report::Outside(of, r#loop)))
                    }
                    Ok((CurvedPlacement::Trim(Some(_)), ..)) => Ok(Sign::Zero),
                    Ok((CurvedPlacement::Trim(None) | CurvedPlacement::OffCarrier, ..))
                    | Err(_) => Err(open(Report::Nothing)),
                }
            }
            Probe::Edges(i, j) => {
                let [of_a, of_b] = spans();
                let ((ea, x), (eb, y)) = (&of_a[i], &of_b[j]);
                let (Some(x), Some(y)) = (x, y) else {
                    for (body, e, span) in [(a, *ea, x), (b, *eb, y)] {
                        if span.is_none() {
                            let _ = edge_span(body, e, band);
                        }
                    }
                    return Ok(Err(open(Report::Edges)));
                };
                // Unjoined ([`EdgeSpan::joined_with`]): the two edges are of
                // two bodies, whose point keys are not one body's.
                match meet_unlogged(&x.span(), &y.span(), MeetingAsked::Whether, band) {
                    Ok(met) if !met.points.is_empty() || !met.beside.is_empty() => Ok(Sign::Zero),
                    Ok(met) if met.undecided.is_none() => Err(clear(Report::Edges)),
                    Err(refusal) if !refusal.found.is_empty() => Ok(Sign::Zero),
                    Ok(_) | Err(_) => Err(open(Report::Edges)),
                }
            }
            Probe::Boundaries => {
                if parted_by_boundaries([bounds[0].len(), bounds[1].len()], &earlier) {
                    Ok(Sign::Positive)
                } else {
                    Err(clear(Report::Nothing))
                }
            }
            Probe::Directions => {
                if super::faces_apart((a, fa), (b, fb), &[], pad, band) {
                    Ok(Sign::Positive)
                } else {
                    Err(clear(Report::Nothing))
                }
            }
            Probe::Limit => Err(stopped_on_a_limit(OneCarrierRead::Apart, &earlier, band)),
        })
    });
    match read {
        Ok(Ok(Sign::Positive)) => Stand::Parted,
        Ok(Ok(Sign::Zero | Sign::Negative)) => Stand::Meet,
        Ok(Err(_)) => Stand::Unread,
        Err(never) => match never {},
    }
}

/// The points of a curve's stretch that [`stand_along`] places in both faces,
/// in quarters of it: its middle, and then its ends and halfway to each.
// work-bound: unspendable — one point of a stretch, by its place
const MIDDLE: u32 = 2;
// work-bound: cap — no point asked is in both and no direction parts the faces, so the pair is unread and stays glued
const OTHER_POINTS: [u32; 4] = [0, 4, 1, 3];

/// **Whether the faces `fa` and `fb` meet, whose carriers touch along
/// `curve`**, over the stretch `(t0, t1)` of it that both faces' extents along
/// it hold. One question, read in turn and recorded once.
///
/// - *They meet* where a point of the stretch is placed in both, or on the
///   boundary of either ([`placement_unheld`]), with nothing left undecided on
///   the way.
/// - *They are apart* where a direction parts them ([`super::faces_apart`]).
///
/// The middle of the stretch is asked first, which most faces that meet both
/// hold, then the directions, then the other points: a point costs several
/// times what the directions do, and where the two extents meet at one point
/// all five are that point.
///
/// The extents say nothing across the curve, so a stretch can be there and lie
/// on neither face. *Not yet*: two faces that no direction parts, and that hold
/// none of the points asked, are left unread, though the whole stretch may lie
/// off one of them.
pub(crate) fn stand_along<T: geom_brep::ScalarLanes>(
    (a, fa): (&Body<T>, FaceKey),
    (b, fb): (&Body<T>, FaceKey),
    curve: &geom::Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Stand {
    enum Along {
        Station(u32),
        Directions,
        Limit,
    }
    let asked = OneCarrierRead::ApartAlong;
    let readings = once(Along::Station(MIDDLE))
        .chain(once(Along::Directions))
        .chain(OTHER_POINTS.map(Along::Station))
        .chain(once(Along::Limit));
    let read = read_in_turn_after(asked, readings, |reading, earlier| {
        Ok::<_, core::convert::Infallible>(match reading {
            Along::Station(quarter) => {
                let p = curve.eval(T::station(t0, t1, quarter, 4_u32));
                let placed = || {
                    [(a, fa), (b, fb)].map(|(body, face)| {
                        match placement_unheld(body, face, p, band) {
                            Ok((CurvedPlacement::Trim(held), ..)) => held,
                            Ok((CurvedPlacement::OffCarrier, ..)) | Err(_) => None,
                        }
                    })
                };
                // A placement can answer and leave a reading of its own open.
                // The next point may answer with none.
                match rests_undecided(placed) {
                    (at, false) if at.contains(&Some(FaceContainment::Out)) => {
                        Err(clear(Report::Nothing))
                    }
                    ([Some(_), Some(_)], false) => Ok(Sign::Zero),
                    _ => Err(open(Report::Nothing)),
                }
            }
            Along::Directions => {
                if super::faces_apart((a, fa), (b, fb), &[], sweep_pad(band), band) {
                    Ok(Sign::Positive)
                } else {
                    Err(clear(Report::Nothing))
                }
            }
            Along::Limit => Err(stopped_on_a_limit(asked, &earlier, band)),
        })
    });
    match read {
        Ok(Ok(Sign::Positive)) => Stand::Parted,
        Ok(Ok(Sign::Zero | Sign::Negative)) => Stand::Meet,
        Ok(Err(_)) => Stand::Unread,
        Err(never) => match never {},
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use geom_core::k_stats::{AttemptEnd, Bracket, Ended, Unanswered, read_in_turn_after};
    use geom_core::{Band, Margin, Sign};

    use super::{OneCarrierRead, Report, clear, open, parted_by_boundaries, stopped_on_a_limit};
    use crate::separating::SeparatingRead;

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// Reads `endings`, each after deciding a margin in band where its flag
    /// says so, and then `last`; the answer, and how many escalations the
    /// record holds.
    fn asked(
        endings: impl IntoIterator<Item = (Ended<Report>, bool)>,
        last: impl Fn(&super::Earlier<'_, Report>) -> Result<Sign, Ended<Report>>,
    ) -> (Result<Sign, Unanswered<Report>>, usize) {
        let endings = endings.into_iter().map(Some).chain([None]);
        let frame = Bracket::open();
        let read = read_in_turn_after(OneCarrierRead::Apart, endings, |ending, earlier| {
            Ok::<_, core::convert::Infallible>(match ending {
                Some((ending, caught)) => {
                    if caught {
                        let margin = Margin::of(5e-9);
                        let _ = crate::validate::decide(SeparatingRead::Gap, margin, band());
                    }
                    Err(ending)
                }
                None => last(&earlier),
            })
        });
        let escalations = frame.finish().escalations.len();
        match read {
            Ok(read) => (read, escalations),
            Err(never) => match never {},
        }
    }

    fn by_boundaries(earlier: &super::Earlier<'_, Report>) -> Result<Sign, Ended<Report>> {
        if parted_by_boundaries([1, 1], earlier) {
            Ok(Sign::Positive)
        } else {
            Err(clear(Report::Nothing))
        }
    }

    /// **The boundaries part two faces only by readings that decided.** Each
    /// face has one loop with a vertex outside the other, and the one edge
    /// pair is clear. Where any of the three caught a reading in band and
    /// said that it decided, the question is undecided and on the record.
    /// Red where the ending of an earlier attempt is not asked.
    #[test]
    fn a_boundary_reading_that_caught_a_margin_in_band_parts_nothing() {
        let endings = |caught: Option<usize>| {
            [Report::Outside(0, 0), Report::Outside(1, 0), Report::Edges]
                .into_iter()
                .enumerate()
                .map(move |(k, report)| (clear(report), caught == Some(k)))
        };
        let (read, escalations) = asked(endings(None), by_boundaries);
        assert_eq!((read.unwrap(), escalations), (Sign::Positive, 0));
        for k in 0..3 {
            let (read, escalations) = asked(endings(Some(k)), by_boundaries);
            assert!(matches!(read, Err(Unanswered::Escalated { .. })), "{k}");
            assert_eq!(escalations, 1, "{k}");
        }
    }

    /// An edge pair that no reading settled, and a loop with no vertex shown
    /// outside, part nothing either.
    #[test]
    fn an_open_edge_pair_or_an_unplaced_loop_parts_nothing() {
        let outside = |of| (clear(Report::Outside(of, 0)), false);
        for last in [(open(Report::Edges), false), (clear(Report::Edges), false)] {
            let settled = last.0.ending == AttemptEnd::Unread;
            let (read, _) = asked([outside(0), outside(1), last], by_boundaries);
            assert_eq!(read.is_ok(), settled);
        }
        let (read, _) = asked([outside(0), (clear(Report::Edges), false)], by_boundaries);
        assert!(read.is_err());
    }

    /// **A question that ends on a limit alone is undecided on the record**,
    /// so no leaf certifies on it. One that ends on a margin says that margin,
    /// and one whose readings all decided says nothing.
    #[test]
    fn a_question_that_stops_on_a_limit_is_undecided_on_the_record() {
        let limit = |earlier: &super::Earlier<'_, Report>| {
            Err(stopped_on_a_limit(OneCarrierRead::Apart, earlier, band()))
        };
        let (read, escalations) = asked([(open(Report::Edges), false)], limit);
        let Err(Unanswered::Escalated { escalation, .. }) = read else {
            panic!("a limit is undecided: {escalations} escalations");
        };
        assert!(escalation.margin.is_invalid());
        assert_eq!(escalations, 1);
        let both = [(open(Report::Edges), false), (open(Report::Edges), true)];
        let (read, escalations) = asked(both, limit);
        let Err(Unanswered::Escalated { escalation, .. }) = read else {
            panic!("a margin is undecided: {escalations} escalations");
        };
        assert!(!escalation.margin.is_invalid(), "the margin speaks");
        let (read, escalations) = asked([(clear(Report::Nothing), false)], limit);
        assert!(matches!(read, Err(Unanswered::Unrecorded { .. })));
        assert_eq!(escalations, 0);
    }

    /// The sheet over the polyline (−1, −1), (1, 1), (1, −1), (−1, 1), the
    /// unit of height along `v`: its first and last sides cross each other
    /// along the line over the origin.
    fn crossing_itself() -> geom::NurbsSurface<f64> {
        use geom_core::{Point3, spline::KnotVector};
        let control = [(-1.0, -1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, 1.0)]
            .into_iter()
            .flat_map(|(x, y)| [Point3::new(x, y, 0.0), Point3::new(x, y, 1.0)])
            .collect();
        geom::NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0], 1).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            control,
            vec![1.0; 8],
        )
        .unwrap()
    }

    /// The face of `chart` over the rectangle `u` by `v`.
    fn over(
        chart: &geom::NurbsSurface<f64>,
        (u0, u1): (f64, f64),
        (v0, v1): (f64, f64),
    ) -> (crate::Body<f64>, crate::FaceKey) {
        let corners = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)];
        crate::spline_region::rows::sheet(chart, &corners)
    }

    /// **Two faces far apart in the chart of a carrier that crosses itself
    /// are not shown apart by their boundaries.** They cross in the open
    /// inside of each: no edge of one meets an edge of the other, and every
    /// vertex of either is placed outside the other.
    #[test]
    fn a_carrier_that_crosses_itself_parts_no_two_faces_that_cross() {
        let chart = crossing_itself();
        let (a, fa) = over(&chart, (0.25, 0.75), (0.25, 0.6));
        let (b, fb) = over(&chart, (2.25, 2.75), (0.4, 0.75));
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        for (x, y) in [((&a, fa), (&b, fb)), ((&b, fb), (&a, fa))] {
            assert_eq!(super::stand(x, y, band), super::Stand::Unread);
        }
    }

    /// **A flat beside a wall that its plane is tangent to stands alike at a box
    /// and at its members, on one record.** The unit wall over azimuth
    /// `[-0.5, 0.5]` and height `[0, 1]`, and a flat on `x = 1`, whole or with a
    /// notch over the middle of its height, moved along the line and across it,
    /// so that they meet at its middle, at another point of it alone, at an end,
    /// or not at all. Red where a point past one that a box leaves open keeps
    /// what it left.
    #[test]
    fn a_flat_and_a_wall_stand_alike_over_a_box_and_at_its_members() {
        use super::{Stand, stand_along};
        use crate::props::AtRestPolicy;
        use crate::test_support_fixtures::{
            CylFrame, FaceGeometry, cyl_wall_sheet, prism_ops, set_sheet_sense,
        };
        use crate::{Body, FaceKey};
        use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
        use geom_core::{Decide, Interval, Point3, Tol, UnitVec3, Vec3};

        fn wall<T: Decide + AtRestPolicy>() -> (Body<T>, FaceKey) {
            let tol = Tol::witness();
            let mut body = Body::<T>::new();
            let frame = CylFrame::canonical(1.0);
            let face = cyl_wall_sheet(&mut body, frame, (-0.5, 0.5), (0.0, 1.0), tol);
            set_sheet_sense(&mut body, face, geom_brep::FaceSense::ALONG, tol);
            (body, face)
        }
        fn stands<T: Decide + AtRestPolicy + geom_core::Bounds>(
            (body, face): &(Body<T>, FaceKey),
            p: T,
            sides: &[(f64, f64)],
            moved: [Off; 2],
        ) -> Option<Stand> {
            let (tol, k) = (Tol::witness(), T::from_f64);
            let [dy, dz] = moved.map(|at| off(p, at));
            let mut flat = Body::<T>::new();
            let at = |y: f64, z: f64, x: f64| Point3::new(k(x), k(y) + dy, k(z) + dz);
            prism_ops(&mut flat, sides, (1.0, 2.0), at, FaceGeometry::Certified, tol);
            let on_the_plane = |f: FaceKey| {
                let loops = crate::census::one_carrier::cycles(&flat, f);
                let mut points = loops.iter().flat_map(|l| &l.points);
                points.all(|p| p.x.structure_ends().is_some_and(|x| x.hi() < 1.5))
            };
            let near = flat.faces().map(|(f, _)| f).find(|&f| on_the_plane(f))?;
            let line = geom::Curve3::line(
                Point3::new(k(1.0), k(0.0), k(0.0)),
                UnitVec3::along(Vec3::unit_z()),
            );
            let stretch = (dz.max(k(0.0)), (dz + k(1.0)).min(k(1.0)));
            let stand = stand_along((body, *face), (&flat, near), &line, stretch, members::band(tol));
            (stand != Stand::Unread).then_some(stand)
        }
        let tol = Tol::witness();
        let (f, i) = (wall::<f64>(), wall::<Interval>());
        let whole = [(0.0, 0.0), (0.4, 0.0), (0.4, 1.0), (0.0, 1.0)];
        let notched = [
            (0.0, 0.0), (0.4, 0.0), (0.4, 1.0), (0.0, 1.0),
            (0.0, 0.7), (0.3, 0.7), (0.3, 0.3), (0.0, 0.3),
        ];
        let mut draw = Draw(0x1190_7227);
        let mut tally = Tally::default();
        let mut said = [0; 2];
        for _ in 0..60 {
            let sides: &[(f64, f64)] = draw.pick(&[&whole[..], &notched[..]]);
            let across = draw.pick(&[-0.1, -0.1, 0.0, 0.2]);
            let along = draw.pick(&[0.0, 0.0, 0.4, -0.5, 1.0]);
            let moved = [across, along].map(|at| draw.moved(at, tol));
            let half = draw.half(tol).min(1e-4);
            trial(
                &mut tally,
                (half, tol),
                |p| {
                    let stand = stands(&i, p, sides, moved);
                    said[0] += usize::from(stand == Some(Stand::Meet));
                    said[1] += usize::from(stand == Some(Stand::Parted));
                    stand
                },
                |p| stands(&f, p, sides, moved),
                || format!("{sides:?} {moved:?} ±{half:e}"),
            );
        }
        eprintln!("stand: {said:?} {tally:?}");
        assert!(said[0] >= 10 && said[1] >= 10, "{said:?}");
        tally.holds("stand_along", 30);
    }
}
