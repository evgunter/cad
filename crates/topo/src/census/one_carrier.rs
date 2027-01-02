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
//! **Two faces on two carriers that touch along a curve** are asked by
//! another reading ([`stand_along`]), since the argument by the boundaries
//! needs one surface: what each face holds of the curve says whether they
//! meet on it, and how near each comes to it whether they come near each other
//! beside it.
//!
//! Each reading is the band's: a gap within its zero is a touch, and a gap
//! that no reading decides leaves the question undecided, and on the record
//! as undecided, whether it stopped on a margin or on a limit.

use geom_core::k_stats::{AttemptEnd, Earlier, Ended, read_in_turn_after, step};
use geom_core::{Band, Indeterminate, Margin, MarginDiag, Point3, Sign};

use crate::body::Body;
use crate::boxes::sweep_pad;
use crate::chart_region::RegionLaneOf;
use crate::contain::{CurvedPlacement, FaceContainment, placement_unheld};
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::line_runs::pieces_in_face;
use crate::live::{BoundaryMember, proven};
use crate::separating::{Item, apart};
use crate::validate::decide;

use super::curved::{EdgeSpan, MeetingAsked, edge_span, meet_unlogged};

geom_core::decisions! {
    /// How two faces on one carrier, or on two that touch along a curve,
    /// stand to each other.
    pub enum OneCarrierRead {
        /// The two faces are apart: Positive where they are, Zero where they
        /// meet.
        Apart,
        /// Some direction parts two spline faces' nets
        /// ([`super::spline_apart`]'s answer).
        NetsApart,
        /// The gap between two spline faces' nets along a direction, or how far
        /// a sheet is from having no true edge where that is less.
        NetGap,
        /// The same of two faces whose carriers touch along a curve.
        ApartAlong,
        /// How far a piece of that curve that one face holds stands along it
        /// from a piece that the other does, the least over the pairs.
        PiecesGap,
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

/// Whether a direction parts the two faces ([`super::faces_parted`]). A reading
/// that was refused on the way leaves the question undecided: it says nothing of
/// them, where directions that part nothing were all read.
fn parted_by_a_direction<T: geom_brep::ScalarLanes>(
    x: (&Body<T>, FaceKey),
    y: (&Body<T>, FaceKey),
    band: Band,
) -> Result<Sign, Ended<Report>> {
    match super::faces_parted(x, y, &[], sweep_pad(band), band) {
        Some(true) => Ok(Sign::Positive),
        Some(false) => Err(clear(Report::Nothing)),
        None => Err(open(Report::Nothing)),
    }
}

/// How the two faces stand, by what the door read of their being apart.
fn stood<E>(read: Result<Result<Sign, E>, core::convert::Infallible>) -> Stand {
    match read {
        Ok(Ok(Sign::Positive)) => Stand::Parted,
        Ok(Ok(Sign::Zero | Sign::Negative)) => Stand::Meet,
        Ok(Err(_)) => Stand::Unread,
        Err(never) => match never {},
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
    let spline = (sides.iter()).any(|&(body, face)| super::spline_apart::on_spline(body, face));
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
                    Ok(met) if met.meets() => Ok(Sign::Zero),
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
            Probe::Directions => parted_by_a_direction((a, fa), (b, fb), band),
            Probe::Limit => Err(stopped_on_a_limit(OneCarrierRead::Apart, &earlier, band)),
        })
    });
    stood(read)
}

/// **How far `ours` stand along the curve from `theirs`**, the least over the
/// pairs, each stretch also a `turn` either side; `None` where one of the two
/// is empty.
fn apart_along<T: geom_core::Real>(
    ours: &[(T, T)],
    theirs: &[(T, T)],
    turn: Option<T>,
) -> Option<T> {
    let copies = turn.map_or(0, |_| 1);
    let turn = turn.unwrap_or(T::zero());
    let pairs = ours
        .iter()
        .flat_map(|&x| theirs.iter().map(move |&y| (x, y)));
    pairs
        .flat_map(|(x, y)| (-copies..=copies).map(move |k| (x, y, T::integer(k) * turn)))
        .map(|((x0, x1), (y0, y1), by)| (x0 + by).max(y0) - (x1 + by).min(y1))
        .reduce(T::min)
}

/// **Whether the faces `fa` and `fb` meet, whose carriers touch along
/// `locus`**, over the stretch of it that both faces' extents hold: of a line,
/// where they meet along it, and of a circle its whole turn. One question, read
/// in turn and recorded once.
///
/// - *They are apart* where a direction parts them ([`super::faces_parted`]).
/// - *They meet* where a piece of the curve that one holds meets a piece that
///   the other does ([`pieces_in_face`]).
/// - *They are apart* where no such pieces meet **and** the two come near the
///   curve at no one place of it. The carriers meet on the curve alone, but
///   beside it they part by the square of the way: within the strip about it
///   ([`second_order_strip`]) they are not told apart. A face holds a point of
///   the strip only where it holds the curve or an edge of it comes within the
///   strip. So each face's pieces are taken with the extents along the curve of
///   its edges that are not shown past the strip, and those must stand apart.
///
/// Between the two the pair is unread, and stays glued: the sheets are within
/// the band of each other somewhere, and share no point of the curve.
///
/// *Not yet*: an edge that comes within the strip anywhere is taken to be in it
/// all along the edge, and along a circle all round it. So a face whose corner
/// alone comes near a line is left unread against one that holds the line
/// beside the corner, and so are two that cross a circle at two parts of its
/// turn, where no direction parts them.
///
/// [`second_order_strip`]: crate::touch_at_rest::second_order_strip
pub(crate) fn stand_along<T: geom_brep::ScalarLanes>(
    (a, fa): (&Body<T>, FaceKey),
    (b, fb): (&Body<T>, FaceKey),
    locus: crate::rim_wedge::Locus<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Stand {
    enum Along {
        Directions,
        Pieces,
        Limit,
    }
    let asked = OneCarrierRead::ApartAlong;
    let readings = [Along::Directions, Along::Pieces, Along::Limit];
    let read = read_in_turn_after(asked, readings, |reading, earlier| {
        Ok::<_, core::convert::Infallible>(match reading {
            Along::Directions => parted_by_a_direction((a, fa), (b, fb), band),
            Along::Pieces => by_the_pieces([(a, fa), (b, fb)], locus, (t0, t1), band),
            Along::Limit => Err(stopped_on_a_limit(asked, &earlier, band)),
        })
    });
    stood(read)
}

/// [`stand_along`] by what each face holds of the curve and how near it comes.
fn by_the_pieces<T: geom_brep::ScalarLanes>(
    sides: [(&Body<T>, FaceKey); 2],
    locus: crate::rim_wedge::Locus<T>,
    stretch: (T, T),
    band: Band,
) -> Result<Sign, Ended<Report>> {
    use crate::rim_wedge::Locus;
    let curve = locus.curve();
    let turn = matches!(locus, Locus::Rim(_)).then(T::tau);
    let speed = geom::carrier_speed::speed_inf_between(&curve, stretch.0, stretch.1);
    let gap = |ours: &[(T, T)], theirs: &[(T, T)]| {
        apart_along(ours, theirs, turn)
            .map(|gap| decide(OneCarrierRead::PiecesGap, Margin::metered(gap, speed), band))
    };
    let [ours, theirs] = sides.map(|side| pieces_in_face(side, &curve, stretch, band));
    match gap(&ours.held, &theirs.held) {
        Some(Ok(Sign::Zero | Sign::Negative)) => return Ok(Sign::Zero),
        Some(Err(_)) => return Err(open(Report::Nothing)),
        Some(Ok(Sign::Positive)) | None => {}
    }
    if !(ours.whole && theirs.whole) {
        return Err(open(Report::Nothing));
    }
    let Some(strip) = strip_beside(sides, &curve, stretch.0, band) else {
        return Err(open(Report::Nothing));
    };
    let [near_a, near_b] = sides.map(|side| edges_beside(side, locus, stretch, strip));
    let (Some(near_a), Some(near_b)) = (near_a, near_b) else {
        return Err(open(Report::Nothing));
    };
    let ours = [ours.held, near_a.extents].concat();
    let theirs = [theirs.held, near_b.extents].concat();
    match gap(&ours, &theirs) {
        None | Some(Ok(Sign::Positive)) => Ok(Sign::Positive),
        Some(Ok(_)) if near_a.sure && near_b.sure => Err(clear(Report::Nothing)),
        Some(Ok(_) | Err(_)) => Err(open(Report::Nothing)),
    }
}

/// The strip about the curve that the two faces' carriers touch along
/// ([`crate::touch_at_rest::second_order_strip`]), by how fast they part across it
/// where it starts; `None` where a carrier does not read.
fn strip_beside<T: geom_brep::ScalarLanes>(
    sides: [(&Body<T>, FaceKey); 2],
    curve: &geom::Curve3<T>,
    at: T,
    band: Band,
) -> Option<T> {
    let [sa, sb] = sides.map(|(body, face)| body.proven_face(face).surface().ok());
    let (p, along) = curve.ders1(at);
    let jet = geom_brep::tangent_jet(sa?, sb?, p, along);
    Some(crate::touch_at_rest::second_order_strip(
        T::one() / jet.kappa_rel.abs(),
        band,
    ))
}

/// Where along the curve a face's edges come near it ([`edges_beside`]).
struct Beside<T> {
    extents: Vec<(T, T)>,
    /// Whether each edge was shown past the strip or within it.
    sure: bool,
}

/// **The extents along the curve of the edges of a face that are not shown
/// past `strip` from it**; `None` where an edge has no cover. A skip, read on
/// the cover, which holds the edge: an edge left in widens what the face may
/// come near, and can only leave the pair unread. So the pick is off the
/// record, and one that a box does not settle is said to the caller.
fn edges_beside<T: geom_brep::ScalarLanes>(
    (body, face): (&Body<T>, FaceKey),
    locus: crate::rim_wedge::Locus<T>,
    whole: (T, T),
    strip: T,
) -> Option<Beside<T>> {
    use crate::rim_wedge::Locus;
    let around = match locus {
        Locus::Line(line) => geom::cover::Around::Line(line),
        Locus::Rim(rim) => rim.around(),
    };
    let mut out = Beside {
        extents: Vec::new(),
        sure: true,
    };
    for Loop { points, edges } in cycles(body, face) {
        let lone = edges.is_empty().then(|| geom::cover::Cover::points(points));
        // cover-reader: refuses — an edge's distance from the curve that two faces' carriers touch along, against the strip about it, and its extent along the curve: a looser cover reads it nearer and longer, and leaves the pair unread and glued
        let covers = (edges.iter()).map(|&e| crate::cover::edge_cover(body, e).ok());
        for cover in covers.chain(lone) {
            let cover = cover?;
            let past = cover.nearest_about(&around) - strip;
            if past.structure_positive() {
                continue;
            }
            out.sure &= (T::zero() - past).structure_positive();
            out.extents.push(match locus {
                Locus::Line(line) => {
                    let dir = line.dir.get();
                    cover.range_along(line.origin, dir / dir.norm_squared())
                }
                Locus::Rim(_) => whole,
            });
        }
    }
    Some(out)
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

    /// **Two parts of one spline wall are shown apart by the parts alone**,
    /// whose nets a direction parts though they are one carrier's: past the
    /// band's escalation width and an ε for each, and at no gap within it.
    /// Those that touch meet.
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
            (11.5, false),
            (12.5, true),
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
    /// underside over the part's top. The wall's error is ε and the flat
    /// face's 2ε, and more or less taken off the gap moves where the two part.
    #[test]
    fn a_part_of_a_spline_wall_is_parted_from_a_flat_face_past_the_band() {
        let chart = crossing_itself();
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let (a, wall) = over(&chart, (0.25, 0.75), (0.2, 0.5));
        let square = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
        for (gap, parted) in [
            (0.0, false),
            (9.0, false),
            (11.5, false),
            (12.5, false),
            (13.5, true),
            (30.0, true),
        ] {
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

    /// **Which side of a flat face the part is on is no matter**, nor which of
    /// the two is asked first: a block's near side, whose normal looks at the
    /// part, and one whose far side looks away from it.
    #[test]
    fn a_flat_face_on_either_side_of_a_part_is_parted_from_it() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let chart = crate::spline_region::rows::twisted(0.0);
        let (a, wall) = over(&chart, (0.2, 0.5), (0.2, 0.5));
        for (x0, x1) in [(0.6, 2.0), (-2.0, 0.1)] {
            let square = [(x0, -2.0), (x1, -2.0), (x1, 2.0), (x0, 2.0)];
            let block =
                crate::test_support::prism_z::<f64>(&square, -1.0, 1.0, geom_core::Tol::witness());
            for side in [1, 3] {
                let (b, flat) = (&block.body, block.side_faces[side]);
                assert!(crate::census::spline_faces_apart(&a, wall, b, flat, band));
                assert!(crate::census::spline_faces_apart(b, flat, &a, wall, band));
            }
        }
    }

    /// **A wall closed both ways is not read by its loops**: with no true side,
    /// a loop may bound what is outside it. The same face on the wall cut open
    /// is, and stands clear.
    #[test]
    fn a_wall_with_no_true_side_is_not_parted() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        // A ring of four flats each way, `n` of them round.
        let ring = |n: u32| {
            let turn = |i: u32| (0.5 * f64::from(i % 4) * core::f64::consts::PI).sin_cos();
            let at = |i, j| {
                let ((s, c), (t, d)) = (turn(i), turn(j));
                let r = 2.0 + 0.5 * d;
                geom_core::Point3::new(r * c, r * s, 0.5 * t)
            };
            let knots = |n: u32| {
                let inner = (0..=n).map(f64::from);
                let ends = core::iter::once(0.0).chain(inner).chain([f64::from(n)]);
                geom_core::spline::KnotVector::clamped(ends.collect(), 1).unwrap()
            };
            let control: Vec<_> = (0..=n).flat_map(|i| (0..=4).map(move |j| (i, j))).collect();
            let control: Vec<_> = control.into_iter().map(|(i, j)| at(i, j)).collect();
            let weights = vec![1.0; control.len()];
            geom::NurbsSurface::new(knots(n), knots(4), control, weights).unwrap()
        };
        let square = [(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)];
        let block =
            crate::test_support::prism_z::<f64>(&square, 3.0, 4.0, geom_core::Tol::witness());
        for (n, parted) in [(3, true), (4, false)] {
            let (a, wall) = over(&ring(n), (0.25, 0.75), (0.25, 0.75));
            let under = (&block.body, block.bottom_face);
            let apart = crate::census::spline_faces_apart(&a, wall, under.0, under.1, band);
            assert_eq!(apart, parted, "{n} flats round");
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

    /// A wall of the unit cylinder over azimuth `us` and height `vs`, and a
    /// block standing off x = 1 whose face there is `outline`, in (y, z).
    fn wall_and_flat<T: geom_core::Decide + crate::props::AtRestPolicy>(
        (us, vs): ((f64, f64), (f64, f64)),
        outline: &[(f64, f64)],
        by: (T, T),
    ) -> [(crate::Body<T>, crate::FaceKey); 2] {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, prism_z, set_sheet_sense};
        let tol = geom_core::Tol::witness();
        let mut wall = crate::Body::<T>::new();
        let face = cyl_wall_sheet(&mut wall, CylFrame::canonical(1.0), us, vs, tol);
        set_sheet_sense(&mut wall, face, geom_brep::FaceSense::ALONG, tol);
        let flat = prism_z::<T>(outline, 1.0, 2.0, tol);
        let at = geom_core::Point3::new(T::zero(), by.0, by.1);
        let laid = geom_core::RigidMotion::axes_yz(at);
        let block = crate::transform_rigid(&flat.body, &laid).unwrap();
        [(wall, face), (block, flat.bottom_face)]
    }

    /// **Whether a wall and a flat that touch along x = 1, y = 0 meet, a box
    /// against its members**, the flat's end moved about the band's edges across
    /// the line and along it. Each answer at a member is held to the shape's own.
    #[test]
    fn a_wall_and_a_flat_stand_alike_over_a_box_and_at_its_members() {
        use geom_core::test_support::members::{Draw, Tally, band as of, off, trial};
        use geom_core::{Interval, Point3, Real as _, Tol, Vec3};
        let tol = Tol::witness();
        let eps = tol.eps();
        let mut draw = Draw(11907);
        let mut tally = Tally::default();
        let bad = core::cell::RefCell::new(Vec::new());
        for _ in 0..80 {
            let us = draw.pick(&[
                (0.0, 1.5),
                (-1.5, 0.0),
                (-0.8, 0.9),
                (0.4, 1.5),
                (0.01, 1.0),
            ]);
            let vs = draw.pick(&[(0.0, 1.0), (0.0, 1.0), (0.4, 0.45)]);
            // Each ends at y = 0 or at z = 1 or runs past it.
            let outline: &[(f64, f64)] = match draw.pick(&[0, 1, 2, 3, 4, 5, 6]) {
                0 => &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
                1 => &[(-1.0, 1.0), (1.0, 1.0), (1.0, 2.0), (-1.0, 2.0)],
                2 => &[(0.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)],
                // A wedge with a corner on the line, between two stations.
                3 => &[(0.0, 0.35), (1.0, 0.0), (1.0, 1.0)],
                // A tab over the line between two stations.
                4 => &[
                    (0.5, 0.0),
                    (1.0, 0.0),
                    (1.0, 1.0),
                    (0.5, 1.0),
                    (0.5, 0.4),
                    (-0.5, 0.4),
                    (-0.5, 0.3),
                    (0.5, 0.3),
                ],
                // The line runs in a slot, off both arms.
                5 => &[
                    (-1.0, 0.0),
                    (1.0, 0.0),
                    (1.0, 1.0),
                    (0.3, 1.0),
                    (0.3, 0.01),
                    (-0.3, 0.01),
                    (-0.3, 1.0),
                    (-1.0, 1.0),
                ],
                _ => &[(-0.5, 0.0), (0.0, 0.5), (-0.5, 1.0)],
            };
            let by = [draw.moved(0.0, tol), draw.moved(0.0, tol)];
            let half = draw.half(tol).min(1e-3);
            macro_rules! read {
                ($p:expr, $t:ty) => {{
                    let k = <$t>::from_f64;
                    let (dy, dz) = (off($p, by[0]), off($p, by[1]));
                    let [a, b] = wall_and_flat::<$t>((us, vs), outline, (dy, dz));
                    let lo = outline.iter().map(|q| q.1).fold(f64::MAX, f64::min);
                    let hi = outline.iter().map(|q| q.1).fold(f64::MIN, f64::max);
                    let stretch = ((k(lo) + dz).max(k(vs.0)), (k(hi) + dz).min(k(vs.1)));
                    let locus = crate::rim_wedge::Locus::Line(geom::Line {
                        origin: Point3::new(k(1.0), k(0.0), k(0.0)),
                        dir: geom_core::UnitVec3::along(Vec3::unit_z()),
                    });
                    Some(super::stand_along(
                        (&a.0, a.1),
                        (&b.0, b.1),
                        locus,
                        stretch,
                        of(tol),
                    ))
                }};
            }
            // How near the line's part in the wall comes to the outline, sampled.
            let truth = |p: f64| {
                let (dy, dz) = (off(p, by[0]), off(p, by[1]));
                let out = (us.0.max(0.0)).max(-us.1.min(0.0)) > 0.0;
                let holds = |y: f64, z: f64| {
                    let mut n = false;
                    for (k, a) in outline.iter().enumerate() {
                        let b = outline[(k + 1) % outline.len()];
                        if (a.1 > z) != (b.1 > z) && y < a.0 + (z - a.1) / (b.1 - a.1) * (b.0 - a.0)
                        {
                            n = !n;
                        }
                    }
                    n
                };
                let (mut deep, mut near) = (false, false);
                for i in 0..=2000 {
                    let z = vs.0 + (vs.1 - vs.0) * f64::from(i) / 2000.0 - dz;
                    let g = 40.0 * eps;
                    let at = [(0.0, 0.0), (g, 0.0), (-g, 0.0), (0.0, g), (0.0, -g)]
                        .map(|(a, b)| holds(a - dy, z + b));
                    deep |= !out && at.iter().all(|&x| x) && i > 0 && i < 2000;
                    near |= !out && at.iter().any(|&x| x);
                }
                (deep, near)
            };
            let seen = |p: f64| {
                let got = read!(p, f64);
                let (deep, near) = truth(p);
                let wrong = match got {
                    Some(super::Stand::Parted) => deep,
                    // A meeting beside the line, within the band of it, is none here.
                    Some(super::Stand::Meet) => !near,
                    _ => false,
                };
                if wrong {
                    bad.borrow_mut()
                        .push(format!("{us:?} {vs:?} {outline:?} {by:?} {p:e} {got:?}"));
                }
                got
            };
            let what = || format!("{us:?} {vs:?} {outline:?} {by:?} ±{half:e}");
            trial(&mut tally, (half, tol), |p| read!(p, Interval), seen, what);
        }
        let bad = bad.into_inner();
        assert!(bad.is_empty(), "against the shape: {bad:#?}");
        tally.holds("stand_along", 55);
    }

    /// **A flat that holds a little of the line meets the wall there**, wherever
    /// it does: a tab across the line that no station of it would find, and one
    /// whose corner comes to the line and no farther.
    #[test]
    fn a_flat_that_holds_a_little_of_the_line_meets_the_wall() {
        let tab = |tips: &[(f64, f64)]| {
            let corners = [(0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0), (0.5, 0.4)];
            let back = [(0.5, 0.3)];
            [&corners[..], tips, &back[..]].concat()
        };
        for (what, outline) in [
            ("across", tab(&[(-0.5, 0.4), (-0.5, 0.3)])),
            ("to the line", tab(&[(0.0, 0.4), (0.0, 0.3)])),
            ("by a corner", tab(&[(0.0, 0.35)])),
        ] {
            let stand = wall_beside(&outline, (0.0, 1.0));
            assert_eq!(stand, super::Stand::Meet, "{what}");
        }
    }

    /// **Two faces whose extents along the line meet at one point of it are
    /// read there**: a flat that starts where the wall ends. Red where that
    /// point is read as a stretch, which has no run to place.
    #[test]
    fn a_flat_that_starts_where_the_wall_ends_meets_it() {
        let above = [(-1.0, 1.0), (1.0, 1.0), (1.0, 2.0), (-1.0, 2.0)];
        assert_eq!(wall_beside(&above, (1.0, 1.0)), super::Stand::Meet);
    }

    /// **A flat whose slot holds the line is apart from a wall that fills
    /// it**, though no direction parts the two; within the strip about the
    /// line it is unread. Red where the faces are parted by what they hold of
    /// the line alone.
    #[test]
    fn a_flat_with_a_slot_about_the_line_is_apart_past_the_strip() {
        let slot = |half: f64| {
            let outline = [
                (-1.0, -0.5),
                (1.0, -0.5),
                (1.0, 1.0),
                (half, 1.0),
                (half, -0.2),
                (-half, -0.2),
                (-half, 1.0),
                (-1.0, 1.0),
            ];
            wall_beside(&outline, (0.0, 1.0))
        };
        let strip = crate::touch_at_rest::second_order_strip(1.0, band());
        assert_eq!(slot(3.0 * strip), super::Stand::Parted);
        for near in [0.9, 0.5, 0.1] {
            assert_eq!(
                slot(near * strip),
                super::Stand::Unread,
                "{near} of the strip"
            );
        }
    }

    /// How a wall `u` in `[-0.8, 0.9]`, `z` in `[0, 1]`, stands to a flat of
    /// this outline on the plane that it is tangent to, over a stretch of the line.
    fn wall_beside(outline: &[(f64, f64)], stretch: (f64, f64)) -> super::Stand {
        let [a, b] = wall_and_flat::<f64>(((-0.8, 0.9), (0.0, 1.0)), outline, (0.0, 0.0));
        let line = crate::rim_wedge::Locus::Line(geom::Line {
            origin: geom_core::Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::along(geom_core::Vec3::unit_z()),
        });
        super::stand_along((&a.0, a.1), (&b.0, b.1), line, stretch, band())
    }
}
