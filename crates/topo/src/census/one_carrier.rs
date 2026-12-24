//! **Whether two faces on one carrier meet** ([`stand`]): their closures,
//! boundary included, on a plane or a curved carrier alike. A touch along an
//! edge or at a corner is a meeting, as an overlap is.
//!
//! **Both answers are proofs**, so a box that some member parts and another
//! does not gets neither.
//!
//! - *They meet* where one point is read on both: a vertex of either placed
//!   in the other or on its boundary ([`placement_unheld`]), or a meeting of
//!   an edge of each ([`geom_brep::curve_pair::meet`]).
//! - *They are apart* where a direction parts them
//!   ([`crate::separating::apart`], [`super::faces_apart`]), or where no edge
//!   of one meets an edge of the other and each loop of either has a vertex
//!   placed outside the other. Then no point is common to the two. Each loop
//!   is connected and misses the other face's boundary, so it lies wholly
//!   outside the other face. Were the common part not empty, it would be
//!   closed, and it would have a boundary point on the carrier, since each
//!   face has a boundary; that point is on one face's boundary and in the
//!   other face, which no loop is.
//!
//! Each reading is the band's: a gap within its zero is a touch, and a gap
//! that no reading decides leaves the question undecided, and on the record
//! as undecided, whether it stopped on a margin or on a limit.

use geom_core::k_stats::{AttemptEnd, Ended, read_in_turn_after};
use geom_core::{Band, Indeterminate, MarginDiag, Point3, Sign};

use crate::body::Body;
use crate::boxes::sweep_pad;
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
    /// No edge pair meets, and every loop has a vertex outside.
    Boundaries,
    /// Every direction the census reads a face pair along.
    Directions,
    /// No reading is left: where one stopped on no margin, that is said.
    Limit,
}

/// What a reading that does not answer says to the one after them.
enum Report {
    /// This loop of this side has a vertex outside the other face.
    Outside(usize, usize),
    /// An edge pair may meet.
    EdgesOpen,
    Nothing,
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
    // Read only where no vertex answers.
    let spans = std::cell::OnceCell::new();
    let spans = || -> &[Vec<Option<EdgeSpan<T>>>; 2] {
        spans.get_or_init(|| {
            [(a, &bounds[0]), (b, &bounds[1])].map(|(body, loops)| {
                let edges = loops.iter().flat_map(|l| &l.edges);
                edges.map(|&e| edge_span(body, e, band)).collect()
            })
        })
    };
    let count = |side: usize| bounds[side].iter().map(|l| l.edges.len()).sum::<usize>();
    let (of_a, of_b) = (count(0), count(1));
    let edges = (0..of_a).flat_map(|i| (0..of_b).map(move |j| Probe::Edges(i, j)));
    let readings = core::iter::once(Probe::Axis)
        .chain(vertices)
        .chain(edges)
        .chain([Probe::Boundaries, Probe::Directions, Probe::Limit]);
    let pad = sweep_pad(band);
    let clear = |report| {
        Err(Ended {
            ending: AttemptEnd::Unread,
            report,
        })
    };
    let open = |report| {
        Err(Ended {
            ending: AttemptEnd::Unsettled,
            report,
        })
    };
    let read = read_in_turn_after(OneCarrierRead::Apart, readings, |reading, earlier| {
        Ok::<_, core::convert::Infallible>(match reading {
            Probe::Axis => {
                let (x, y) = ((a, Item::Face(fa)), (b, Item::Face(fb)));
                if apart(x, y, &[], pad, band) {
                    Ok(Sign::Positive)
                } else {
                    clear(Report::Nothing)
                }
            }
            Probe::Vertex { of, r#loop, at } => {
                let (body, face) = sides[1 - of];
                match placement_unheld(body, face, bounds[of][r#loop].points[at], band) {
                    Ok((CurvedPlacement::Trim(Some(FaceContainment::Out)), ..)) => {
                        clear(Report::Outside(of, r#loop))
                    }
                    Ok((CurvedPlacement::Trim(Some(_)), ..)) => Ok(Sign::Zero),
                    Ok((CurvedPlacement::Trim(None) | CurvedPlacement::OffCarrier, ..))
                    | Err(_) => open(Report::Nothing),
                }
            }
            Probe::Edges(i, j) => {
                let [of_a, of_b] = spans();
                let (Some(x), Some(y)) = (&of_a[i], &of_b[j]) else {
                    return Ok(open(Report::EdgesOpen));
                };
                // Unjoined ([`EdgeSpan::joined_with`]): the two edges are of
                // two bodies, whose point keys are not one body's.
                match meet_unlogged(&x.span(), &y.span(), MeetingAsked::Whether, band) {
                    Ok(met) if !met.points.is_empty() || !met.beside.is_empty() => Ok(Sign::Zero),
                    Ok(met) if met.undecided.is_none() => clear(Report::Nothing),
                    Err(refusal) if !refusal.found.is_empty() => Ok(Sign::Zero),
                    Ok(_) | Err(_) => open(Report::EdgesOpen),
                }
            }
            Probe::Boundaries => {
                let outside = |of: usize, r#loop: usize| {
                    earlier
                        .any(|_, r| matches!(*r, Report::Outside(s, l) if (s, l) == (of, r#loop)))
                };
                let clear_edges = !earlier.any(|_, r| matches!(r, Report::EdgesOpen));
                let every_loop = (0..2).all(|of| (0..bounds[of].len()).all(|l| outside(of, l)));
                if clear_edges && every_loop {
                    Ok(Sign::Positive)
                } else {
                    clear(Report::Nothing)
                }
            }
            Probe::Directions => {
                if super::faces_apart((a, fa), (b, fb), &[], pad, band) {
                    Ok(Sign::Positive)
                } else {
                    clear(Report::Nothing)
                }
            }
            // A spline edge whose meetings are not read, say. Nothing is
            // shown then, and a leaf that certified would claim that every
            // member is glued.
            Probe::Limit => {
                let stopped = earlier.any(|end, _| matches!(end, AttemptEnd::Unsettled));
                if stopped && !earlier.any(|end, _| matches!(end, AttemptEnd::Undecided(_))) {
                    Err(Ended {
                        ending: AttemptEnd::Undecided(Indeterminate {
                            margin: MarginDiag::INVALID,
                            band,
                            predicate: None,
                            terminal_sliver: false,
                        }),
                        report: Report::Nothing,
                    })
                } else {
                    clear(Report::Nothing)
                }
            }
        })
    });
    match read {
        Ok(Ok(Sign::Positive)) => Stand::Parted,
        Ok(Ok(Sign::Zero | Sign::Negative)) => Stand::Meet,
        Ok(Err(_)) => Stand::Unread,
        Err(never) => match never {},
    }
}
