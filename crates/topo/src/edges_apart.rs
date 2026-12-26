//! **Two edges of a moved face meet only at a corner they share**: the one
//! reading that every door which moves a face's edges asks of the body it
//! made, before the body is read any further.
//!
//! Every edge that moved is read against every other edge of each face it
//! bounds, of the same loop or another, on any carrier
//! ([`crate::census::meet_off_joints`]). A pair that meets anywhere but at a
//! corner the two share refuses, and so does one that is not read to an
//! answer.
//!
//! **What rests on it.** A corner solve and an edge's section each read one
//! corner or edge alone, so neither sees two edges carried across each
//! other. The shell's reading of two walls against each other
//! (`shell::walls_cross`) cuts each by the line their planes share, which
//! is what the face covers only where no two of its edges cross.
//!
//! **What it does not read.** An edge that crosses itself, which a spline
//! can, meets no other
//! (`work/shell/an-edge-that-crosses-itself-is-served-by-the-shell-and-the-offset.md`).
//! Nor is which side of a loop another stands on read here: a hole carried
//! whole past its face's outline meets no edge of it. A draft reads that
//! (`draft::rings_nest`), and a shell refuses it where it finishes its body
//! (tier 3's check 9). [`crate::replace_face_offset`] finishes none: it
//! returns such a body, and whoever finishes it is refused
//! (`replace_face`'s module docs, "Discipline").

use std::collections::BTreeSet;

use geom::cover::Cover;
use geom_brep::curve_pair::MeetUnread;
use geom_core::k_stats::{Answer, Answered, AttemptEnd, Says, Wanting, ask_of_several};
use geom_core::{Band, Indeterminate, Point3, Real, Sign};

use crate::body::Body;
use crate::census::{OffJoints, meet_off_joints};
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::live::proven;
use crate::separating::{Item, anchor, parted_by, ranges_apart, world_axes};
use crate::validate::AtRestRead;

/// Two edges of `face`'s boundary that are not shown to meet at their
/// corners alone.
pub(crate) struct EdgesMeet {
    /// The face.
    pub(crate) face: FaceKey,
    /// The two edges, one that moved first.
    pub(crate) edges: [EdgeKey; 2],
    /// What the reading came to.
    pub(crate) how: HowEdgesMeet,
}

/// What a pair of edges that refuses reads as ([`EdgesMeet`]).
#[derive(Debug)]
pub(crate) enum HowEdgesMeet {
    /// They meet away from every corner they share.
    Meet,
    /// A decision of the reading fell in the band.
    Undecided(Indeterminate),
    /// The reading did not run to an answer.
    Unread(MeetUnread),
}

/// How far an edge can reach.
struct Reach<T: Real> {
    edge: EdgeKey,
    cover: Option<Cover<T>>,
    /// The cover's range along each world axis, from one point of the face.
    ranges: Option<[(T, T); 3]>,
}

impl<T: geom_brep::ScalarLanes> Reach<T> {
    fn of(body: &Body<T>, edge: EdgeKey, from: Point3<T>) -> Self {
        // cover-reader: prunes — two edges of one face whose covers clear are never handed to the meeting reader: a bigger cover costs a pair the exact reading
        let cover = crate::cover::edge_cover(body, edge).ok();
        let ranges = cover
            .as_ref()
            .map(|cover| world_axes().map(|axis| cover.range_along(from, axis.get())));
        Self {
            edge,
            cover,
            ranges,
        }
    }

    /// Whether the two edges are certainly apart: along a world axis, whose
    /// ranges are read once for each edge, or along the way from one to the
    /// other.
    fn apart(&self, other: &Self, body: &Body<T>, band: Band) -> bool {
        let boxes = self.ranges.iter().zip(&other.ranges);
        boxes
            .flat_map(|(a, b)| a.iter().zip(b))
            .any(|(&a, &b)| ranges_apart(a, b, 0.0, band))
            || parted_by(
                (body, Item::Edge(self.edge)),
                (body, Item::Edge(other.edge)),
                &[],
                0.0,
                band,
                (&|_| self.cover.clone(), &|_| other.cover.clone()),
            ) == Some(true)
    }
}

/// **What the question answers.** The record says whether two edges meet and
/// not which: every reader takes one meeting for another but to name it in a
/// refusal, and nothing is built on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EdgesStand {
    /// No two meet but at a corner they share.
    Apart,
    /// These two of this face do.
    Meet(FaceKey, [EdgeKey; 2]),
}

impl Answer for EdgesStand {
    fn says(self) -> Says {
        match self {
            Self::Apart => Sign::Negative,
            Self::Meet(..) => Sign::Positive,
        }
        .says()
    }
}

/// **Whether an edge of `moved` meets another edge of one of `faces` it
/// bounds** anywhere but at a corner the two share (module docs). A pair
/// decided to meet refuses ahead of one left undecided, and the flat faces
/// are read ahead of the others.
///
/// It is one question ([`AtRestRead::LoopsMeet`]), and the record holds its
/// answer and not the pairs that gave it: which pairs a cover clears turns
/// with the box.
///
/// # Errors
///
/// The pair.
pub(crate) fn edges_stand_apart<T: geom_brep::ScalarLanes + geom::StoresFoot>(
    body: &Body<T>,
    faces: impl IntoIterator<Item = FaceKey>,
    moved: &BTreeSet<EdgeKey>,
    band: Band,
) -> Result<(), EdgesMeet> {
    let mut faces = Some(faces);
    let answer = ask_of_several(
        AtRestRead::LoopsMeet,
        || match faces
            .take()
            .map_or(Ok(()), |faces| first_pair(body, faces, moved, band))
        {
            Ok(()) => Ok(Answered::<_, ()>::bare(EdgesStand::Apart)),
            Err(EdgesMeet {
                face,
                edges,
                how: HowEdgesMeet::Meet,
            }) => Ok(Answered::bare(EdgesStand::Meet(face, edges))),
            Err(open) => Err(open),
        },
        |open| match open.how {
            HowEdgesMeet::Undecided(source) => AttemptEnd::Undecided(source),
            // No margin to record.
            HowEdgesMeet::Meet | HowEdgesMeet::Unread(_) => AttemptEnd::Unsettled,
        },
        |open| match open.how {
            HowEdgesMeet::Undecided(source) => EdgesMeet {
                how: HowEdgesMeet::Undecided(source.a_split_may_decide()),
                ..open
            },
            HowEdgesMeet::Meet | HowEdgesMeet::Unread(_) => open,
        },
    );
    match answer?.answer {
        EdgesStand::Apart => Ok(()),
        EdgesStand::Meet(face, edges) => Err(EdgesMeet {
            face,
            edges,
            how: HowEdgesMeet::Meet,
        }),
    }
}

/// [`edges_stand_apart`], with what its pairs leave undecided on the record
/// where it answers no meeting.
fn first_pair<T: geom_brep::ScalarLanes + geom::StoresFoot>(
    body: &Body<T>,
    faces: impl IntoIterator<Item = FaceKey>,
    moved: &BTreeSet<EdgeKey>,
    band: Band,
) -> Result<(), EdgesMeet> {
    let (found, left) = Wanting::reading(
        "a meeting is definite at every member, and answers whatever another pair does",
        || pairs_stand_apart(body, faces, moved, band),
    );
    let met = |found: &EdgesMeet| matches!(found.how, HowEdgesMeet::Meet);
    if !found.as_ref().is_err_and(met) {
        left.rests();
    }
    found
}

/// The pairs of [`edges_stand_apart`], in turn.
///
/// # Errors
///
/// The pair.
fn pairs_stand_apart<T: geom_brep::ScalarLanes + geom::StoresFoot>(
    body: &Body<T>,
    faces: impl IntoIterator<Item = FaceKey>,
    moved: &BTreeSet<EdgeKey>,
    band: Band,
) -> Result<(), EdgesMeet> {
    let mut undecided = None;
    // Two faces may share both edges of a pair, which is read once, on a
    // flat one where one is.
    let mut read = BTreeSet::new();
    let faces = faces
        .into_iter()
        .map(|face| (face, crate::face_normal::face_plane(body, face)));
    let (flat, curved): (Vec<_>, Vec<_>) = faces.partition(|(_, plane)| plane.is_some());
    for (face, plane) in flat.into_iter().chain(curved) {
        let normal = plane.map(|plane| plane.normal);
        let from = anchor(body, Item::Face(face)).unwrap_or_else(Point3::origin);
        // Each edge once, a wrap edge's two sides being one.
        let mut seen = BTreeSet::new();
        let edges: Vec<Reach<T>> = body
            .proven_face(face)
            .half_edges()
            .into_iter()
            .map(|he| proven(&body.half_edges, he, EntityId::HalfEdge).edge)
            .filter(|&edge| seen.insert(edge))
            .map(|edge| Reach::of(body, edge, from))
            .collect();
        for (i, a) in edges.iter().enumerate() {
            for b in &edges[i + 1..] {
                let (edge, other) = if moved.contains(&a.edge) {
                    (a.edge, b.edge)
                } else {
                    (b.edge, a.edge)
                };
                if !moved.contains(&edge) {
                    continue;
                }
                let (apart, _) = Wanting::reading(
                    "two edges whose covers are not shown apart are read against each other, and that reading answers",
                    || a.apart(b, body, band),
                );
                if apart || !read.insert((edge.min(other), edge.max(other))) {
                    continue;
                }
                let how = match meet_off_joints(body, edge, other, normal, band) {
                    OffJoints::OnlyJoined => continue,
                    OffJoints::Meet => HowEdgesMeet::Meet,
                    OffJoints::Undecided(source) => HowEdgesMeet::Undecided(source),
                    OffJoints::Unread(why) => HowEdgesMeet::Unread(why),
                };
                let met = matches!(how, HowEdgesMeet::Meet);
                let found = EdgesMeet {
                    face,
                    edges: [edge, other],
                    how,
                };
                if met {
                    return Err(found);
                }
                undecided.get_or_insert(found);
            }
        }
    }
    undecided.map_or(Ok(()), Err)
}
