//! **A moved face's edges meet only at the corners they share**: the one
//! reading that every door which moves a face's edges asks of the body it
//! made, before the body is read any further.
//!
//! Every edge that moved is read against every other edge of each face it
//! bounds, of the same loop or another, on any carrier
//! ([`crate::census::meet_off_joints`]). A pair that meets anywhere but at a
//! corner the two share refuses, and so does one that is not read to an
//! answer.
//!
//! On a flat face the moved edge is read against itself too, by tier 3's
//! own reading of it ([`crate::loop_crossing::edge_meets_itself`]), so that
//! a door refuses every edge that tier 3 would refuse for meeting itself. It
//! says "meets" of some that tier 3 leaves undecided, and of one that a
//! record lets touch itself: tier 3 reads the sides at a meeting and the
//! record, and a door reads neither. An edge of a face that no plane carries,
//! a flat one on a spline surface with it, is not read so: tier 3 reads none
//! (`work/shell/an-edge-that-crosses-itself-is-served-off-a-plane.md`).
//!
//! **What rests on it.** A corner solve and an edge's section each read one
//! corner or edge alone, so neither sees two edges carried across each
//! other. The shell's reading of two walls against each other
//! (`shell::walls_cross`) cuts each by the line their planes share, which
//! is what the face covers only where no two of its edges cross.
//!
//! **What it does not read.** Which side of a loop another stands on: a hole
//! carried whole past its face's outline meets no edge of it. A draft reads that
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
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey};
use crate::live::proven;
use crate::loop_crossing::{ItselfRead, SelfMeetingUnread, edge_meets_itself};
use crate::separating::{Item, anchor, parted_by, ranges_apart, world_axes};
use crate::validate::AtRestRead;

/// Edges of `face`'s boundary that are not shown to meet at their corners
/// alone.
#[derive(Debug)]
pub(crate) struct EdgesMeet {
    /// The face.
    pub(crate) face: FaceKey,
    /// Which edges, and what the reading came to.
    pub(crate) how: HowEdgesMeet,
}

/// Edges decided to meet away from every corner they share.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Met {
    /// These two do, the first of them moved.
    Two([EdgeKey; 2]),
    /// This moved one meets itself.
    Itself(EdgeKey),
}

/// What the edges that refuse read as ([`EdgesMeet`]). Of two, the first
/// moved.
#[derive(Clone, Copy, Debug)]
pub(crate) enum HowEdgesMeet {
    /// They meet.
    Meet(Met),
    /// A decision of the reading of two fell in the band.
    Undecided(Indeterminate),
    /// The reading of the two did not run to an answer.
    Unread([EdgeKey; 2], MeetUnread),
    /// Whether the moved edge meets itself is left open.
    ItselfUnread(EdgeKey, SelfMeetingUnread),
}

impl HowEdgesMeet {
    /// Whether the edges are decided to meet.
    fn met(self) -> bool {
        matches!(self, Self::Meet(_))
    }

    /// Where a decision fell in the band, that decision.
    fn source_mut(&mut self) -> Option<&mut Indeterminate> {
        match self {
            Self::Undecided(source)
            | Self::ItselfUnread(_, SelfMeetingUnread::Escalated(source)) => Some(source),
            Self::Meet(_) | Self::Unread(..) | Self::ItselfUnread(..) => None,
        }
    }

    /// [`Self::source_mut`], read.
    fn source(mut self) -> Option<Indeterminate> {
        self.source_mut().copied()
    }

    /// **Whether this undecided reading is the refusal over `kept`**,
    /// whichever was read first: one that a margin left open says how far
    /// it was from deciding, and one that did not finish says no more than
    /// that.
    fn outranks(self, kept: Self) -> bool {
        self.has_margin() && !kept.has_margin()
    }

    /// Whether a margin that could be read left it open.
    fn has_margin(self) -> bool {
        self.source()
            .is_some_and(|source| !source.margin.is_invalid())
    }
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
    Clear,
    /// These of this face do.
    Meet(FaceKey, Met),
}

impl Answer for EdgesStand {
    fn says(self) -> Says {
        match self {
            Self::Clear => Sign::Negative,
            Self::Meet(..) => Sign::Positive,
        }
        .says()
    }
}

/// **Whether an edge of the first set of `moved` meets another edge of one of
/// `faces` it bounds, or itself on a flat one,** anywhere but at a corner the
/// two share (module docs). The edges of the second set are read against none. Edges decided to meet refuse ahead of any left undecided,
/// and of those left undecided one that a margin did refuses ahead of the
/// rest, whatever order they are read in. The flat faces are read ahead of
/// the others.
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
    moved: (&BTreeSet<EdgeKey>, &BTreeSet<EdgeKey>),
    band: Band,
) -> Result<(), EdgesMeet> {
    let answer = ask_of_several(
        AtRestRead::LoopsMeet,
        || match whether_two_meet(body, faces, moved, band) {
            Ok(()) => Ok(Answered::<_, ()>::bare(EdgesStand::Clear)),
            Err(EdgesMeet {
                face,
                how: HowEdgesMeet::Meet(met),
            }) => Ok(Answered::bare(EdgesStand::Meet(face, met))),
            Err(open) => Err(open),
        },
        |open| match open.how.source() {
            Some(source) => AttemptEnd::Undecided(source),
            // No margin to record.
            None => AttemptEnd::Unsettled,
        },
        |mut open| {
            if let Some(source) = open.how.source_mut() {
                *source = source.a_split_may_decide();
            }
            open
        },
    );
    match answer?.answer {
        EdgesStand::Clear => Ok(()),
        EdgesStand::Meet(face, met) => Err(EdgesMeet {
            face,
            how: HowEdgesMeet::Meet(met),
        }),
    }
}

/// [`edges_stand_apart`], with what its pairs leave undecided on the record
/// where it answers no meeting.
fn whether_two_meet<T: geom_brep::ScalarLanes + geom::StoresFoot>(
    body: &Body<T>,
    faces: impl IntoIterator<Item = FaceKey>,
    moved: (&BTreeSet<EdgeKey>, &BTreeSet<EdgeKey>),
    band: Band,
) -> Result<(), EdgesMeet> {
    let (found, left) = Wanting::reading(
        "a meeting is definite at every member, and answers whatever another pair does",
        || pairs_stand_apart(body, faces, moved, band),
    );
    if !found.as_ref().is_err_and(|found| found.how.met()) {
        left.rests();
    }
    found
}

/// The edges and the pairs of [`edges_stand_apart`], in turn.
///
/// # Errors
///
/// The pair.
fn pairs_stand_apart<T: geom_brep::ScalarLanes + geom::StoresFoot>(
    body: &Body<T>,
    faces: impl IntoIterator<Item = FaceKey>,
    (moved, unread): (&BTreeSet<EdgeKey>, &BTreeSet<EdgeKey>),
    band: Band,
) -> Result<(), EdgesMeet> {
    let mut undecided: Option<EdgesMeet> = None;
    let mut keep = |found: EdgesMeet| {
        let over = |kept: &EdgesMeet| found.how.outranks(kept.how);
        if undecided.as_ref().is_none_or(over) {
            undecided = Some(found);
        }
    };
    // Two faces may share both edges of a pair, which is read once, on a
    // flat one where one is.
    let mut read = BTreeSet::new();
    let mut alone = BTreeSet::new();
    let faces = faces
        .into_iter()
        .map(|face| (face, crate::face_normal::face_plane(body, face)));
    let (flat, curved): (Vec<_>, Vec<_>) = faces.partition(|(_, plane)| plane.is_some());
    for (face, plane) in flat.into_iter().chain(curved) {
        let normal = plane.map(|plane| plane.normal);
        let from = anchor(body, Item::Face(face)).unwrap_or_else(Point3::origin);
        // Each edge once, a wrap edge's two sides being one.
        let mut seen = BTreeSet::new();
        let bounds: Vec<(HalfEdgeKey, EdgeKey)> = body
            .proven_face(face)
            .half_edges()
            .into_iter()
            .map(|he| (he, proven(&body.half_edges, he, EntityId::HalfEdge).edge))
            .filter(|&(_, edge)| !unread.contains(&edge) && seen.insert(edge))
            .collect();
        for &(he, edge) in &bounds {
            let Some(normal) = normal else { break };
            if !moved.contains(&edge) {
                continue;
            }
            // One edge bounds two flat faces at most, and is read on the first.
            if !alone.insert(edge) {
                continue;
            }
            let how = match edge_meets_itself(body, he, normal, band) {
                // Neither unread one is a door's to refuse: the one is no
                // boundary, and the other is passed over among its pairs too.
                ItselfRead::Clear | ItselfRead::OnBothSides | ItselfRead::Uncertified => continue,
                ItselfRead::Meets => HowEdgesMeet::Meet(Met::Itself(edge)),
                ItselfRead::Open(why) => HowEdgesMeet::ItselfUnread(edge, why),
            };
            let found = EdgesMeet { face, how };
            if found.how.met() {
                return Err(found);
            }
            keep(found);
        }
        let edges: Vec<Reach<T>> = bounds
            .into_iter()
            .map(|(_, edge)| Reach::of(body, edge, from))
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
                    OffJoints::Meet => HowEdgesMeet::Meet(Met::Two([edge, other])),
                    OffJoints::Undecided(source) => HowEdgesMeet::Undecided(source),
                    OffJoints::Unread(why) => HowEdgesMeet::Unread([edge, other], why),
                };
                let found = EdgesMeet { face, how };
                if found.how.met() {
                    return Err(found);
                }
                keep(found);
            }
        }
    }
    undecided.map_or(Ok(()), Err)
}
