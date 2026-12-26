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
//!   ([`crate::separating::apart`], [`super::faces_apart`], and between two
//!   spline faces [`super::spline_faces_apart`]), or, on a carrier that does
//!   not cross itself, where no edge of one meets an edge of the other and
//!   each loop of either has a vertex placed outside the other.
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
//! Each reading is the band's: a gap within its zero is a touch, and a gap
//! that no reading decides leaves the question undecided, and on the record
//! as undecided, whether it stopped on a margin or on a limit.

use geom_core::k_stats::{AttemptEnd, Earlier, Ended, read_in_turn_after, step};
use geom_core::{Band, Indeterminate, MarginDiag, Point3, Sign};

use crate::body::Body;
use crate::boxes::sweep_pad;
use crate::chart_region::RegionLaneOf;
use crate::contain::{CurvedPlacement, FaceContainment, placement_unheld};
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::live::{BoundaryMember, proven};
use crate::separating::{Item, apart};

use super::curved::{EdgeSpan, MeetingAsked, edge_span, meet_unlogged};

geom_core::decisions! {
    /// How two faces on one carrier stand to each other.
    pub enum OneCarrierRead {
        /// The two faces are apart: Positive where they are, Zero where they
        /// meet.
        Apart,
        /// Some direction parts two spline faces' nets
        /// ([`super::spline_apart`]'s answer).
        NetsApart,
        /// The gap between two spline faces' nets along a direction.
        NetGap,
        /// A side of a spline sheet is a true edge.
        SheetEdge,
    }
}

/// How two faces on one carrier stand to each other.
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
    /// The parts of its wall each of two spline faces covers.
    Nets,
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
fn stopped_on_a_limit(earlier: &Earlier<'_, Report>, band: Band) -> Ended<Report> {
    let stopped = earlier.any(|end, _| *end == AttemptEnd::Unsettled);
    if !stopped || earlier.any(|end, _| matches!(end, AttemptEnd::Undecided(_))) {
        return clear(Report::Nothing);
    }
    Ended {
        ending: AttemptEnd::Undecided(Indeterminate {
            margin: MarginDiag::INVALID,
            band,
            predicate: Some(OneCarrierRead::Apart.erased()),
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
        Approx, Cone, Cylinder, Nurbs, Plane, Sphere, Spheroid, Spindle, Torus,
    };
    match kind {
        Plane | Cylinder | Cone | Sphere | Spheroid | Torus | Spindle => false,
        Nurbs | Approx => true,
    }
}

/// **Whether the faces `fa` and `fb`, decided on one carrier, meet**
/// (module docs). One question, read in turn and recorded once.
pub(crate) fn stand<T: crate::props::AtRestPolicy>(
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
    // Two faces on one carrier are both spline faces or neither.
    let spline = (sides.iter()).any(|&(body, face)| {
        (body.proven_face(face).surface()).is_ok_and(|s| s.spline_chart().is_some())
    });
    // A face whose carrier does not read is taken for one that may.
    let embedded = (sides.iter()).all(|&(body, face)| {
        crate::readback::face_carrier_kind(body, face).is_ok_and(|kind| !may_cross_itself(kind))
    });
    let readings = core::iter::once(Probe::Axis)
        .chain(spline.then_some(Probe::Nets))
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
            Probe::Nets => {
                let parted =
                    T::region_lane().is_some_and(|lane| lane.spline_apart(a, fa, b, fb, band));
                if parted {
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
            Probe::Limit => Err(stopped_on_a_limit(&earlier, band)),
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
        let limit = |earlier: &super::Earlier<'_, Report>| Err(stopped_on_a_limit(earlier, band()));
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

    /// **Two parts of one spline wall are shown apart by the parts alone**,
    /// whose nets a direction parts though they are one carrier's: past the
    /// band's escalation width, and at no gap within it. Those that touch
    /// meet.
    #[test]
    fn two_parts_of_one_spline_wall_are_parted_past_the_band() {
        let chart = crossing_itself();
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let (a, fa) = over(&chart, (0.25, 0.75), (0.2, 0.5));
        for (gap, parted) in [
            (0.0, false),
            (0.5, false),
            (3.0, false),
            (9.0, false),
            (11.0, true),
            (30.0, true),
        ] {
            let (b, fb) = over(&chart, (0.25, 0.75), (0.5 + gap * band.zero(), 0.8));
            for (x, y) in [((&a, fa), (&b, fb)), ((&b, fb), (&a, fa))] {
                let read = super::stand(x, y, band);
                assert_eq!(read == super::Stand::Parted, parted, "{gap} ε: {read:?}");
                assert!(gap >= 1.0 || read == super::Stand::Meet, "{gap} ε");
            }
        }
    }

    /// **A part of a spline wall is parted from a flat face past the band**,
    /// though the wall's whole net runs through that face: a block's
    /// underside over the part's top. Red where the wall is read by its
    /// whole net, or a gap within the band's escalation width parts the two.
    #[test]
    fn a_part_of_a_spline_wall_is_parted_from_a_flat_face_past_the_band() {
        let chart = crossing_itself();
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let (a, wall) = over(&chart, (0.25, 0.75), (0.2, 0.5));
        let square = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
        for (gap, parted) in [(0.0, false), (9.0, false), (30.0, true)] {
            let foot = 0.5 + gap * band.zero();
            let block =
                crate::test_support::prism_z::<f64>(&square, foot, 1.0, geom_core::Tol::witness());
            let (b, under) = (&block.body, block.bottom_face);
            for ((x, fx), (y, fy)) in [((&a, wall), (b, under)), ((b, under), (&a, wall))] {
                assert_eq!(
                    crate::census::spline_faces_apart(x, fx, y, fy, band),
                    parted,
                    "{gap} ε"
                );
            }
        }
    }

    /// **Two faces that no plane parts are left undecided on a spline
    /// carrier**: a face in the notch of another, clear of it all round.
    #[test]
    fn a_face_in_the_notch_of_another_is_not_parted_on_a_spline_carrier() {
        let chart = crossing_itself();
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let notched = [
            (0.1, 0.1),
            (0.9, 0.1),
            (0.9, 0.9),
            (0.7, 0.9),
            (0.7, 0.3),
            (0.3, 0.3),
            (0.3, 0.9),
            (0.1, 0.9),
        ];
        let (a, fa) = crate::spline_region::rows::sheet(&chart, &notched);
        let (b, fb) = over(&chart, (0.4, 0.6), (0.4, 0.8));
        for (x, y) in [((&a, fa), (&b, fb)), ((&b, fb), (&a, fa))] {
            assert_eq!(super::stand(x, y, band), super::Stand::Unread);
        }
    }
}
