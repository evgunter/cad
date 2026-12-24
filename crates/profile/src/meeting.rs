//! **How two segments meet, read by `geom-brep`'s reader of two curves in
//! one plane** ([`InOnePlane`]): the segments' lowering onto it, and its
//! answer as this crate's fault. Which pairs come here is
//! [`crate::seg::pair_fault`]'s.

use geom::StoresFoot;
use geom_brep::SketchLine;
use geom_brep::curve_pair::{
    Hit, InOnePlane, MeetFault, MeetKind, MeetUnread, Meeting, MeetingKind, SketchSpan,
    SketchSpanRefusal, SpanEnd,
};
use geom_core::{Band, Decide, Point2, UnitVec2};

use crate::seg::{ArcSpan, PairFault, PairRefusal, Seg, SegKind, SharedEnds};

/// **Why how two segments meet was not read**, and no margin says how far
/// it was: a limit of the reading, and no verdict on the profile.
#[derive(Clone, Debug, PartialEq)]
pub enum PairUnread {
    /// The reading did not run to an answer.
    Reading(MeetUnread),
    /// The two meet at a point, and whether they cross or touch there was
    /// not decided.
    Kind,
    /// A segment is no span of its plane: over a wide enough range of its
    /// numbers, its carrier has no decided frame.
    Span(SketchSpanRefusal),
    /// Two readings of the pair contradict each other, which their
    /// definitions rule out but for rounding: a kernel fault.
    Fault {
        /// What faulted.
        what: &'static str,
    },
}

impl PairUnread {
    /// What stopped the reading, as a clause.
    pub(crate) fn sentence(&self) -> String {
        match self {
            Self::Reading(why) => match why.pose() {
                Some(pose) => format!("there is no closed form for {pose}"),
                None => why.sentence().to_owned(),
            },
            Self::Kind => {
                "they meet at a point, and whether they cross or touch there did not settle"
                    .to_owned()
            }
            Self::Span(why) => why.sentence().to_owned(),
            Self::Fault { what } => {
                format!("the kernel's own readings contradict each other ({what})")
            }
        }
    }

    /// How the refusal ends.
    pub(crate) fn recourse(&self) -> std::borrow::Cow<'static, str> {
        use geom_core::ladder::Ending;
        match self {
            Self::Reading(why) => why.recourse().render(),
            Self::Kind | Self::Span(_) => Ending::KernelLimit.render(),
            Self::Fault { .. } => geom_core::KERNEL_DEFECT_ENDING.into(),
        }
    }
}

/// **`seg` as a span of its plane**, its vertices verbatim: the one
/// lowering, by the kind the segment was classified as. A full turn has no
/// ends, its vertex joining the carrier to itself.
fn span<T: Decide>(seg: &Seg<T>) -> Result<SketchSpan<T>, PairRefusal> {
    let (a, b) = (seg.a, seg.b);
    let (span, whole) = match &seg.kind {
        // `Gate::VertexSeparation` decided the chord a length, so it has a
        // direction.
        SegKind::Line => {
            let (director, length) = UnitVec2::chord(seg.chord);
            let line = SketchLine::along(a, director, length);
            (Ok(SketchSpan::line(&line, b)), false)
        }
        SegKind::Arc(g) => (
            SketchSpan::arc(a, b, g.arc),
            matches!(g.span, ArcSpan::FullTurn),
        ),
        SegKind::Ellipse(g) => (SketchSpan::ellipse(a, b, g.ellipse), g.full_turn),
    };
    let span = span.map_err(|why| PairRefusal::Unread(PairUnread::Span(why)))?;
    Ok(if whole { span.endless() } else { span })
}

/// Whether a meeting is a vertex the two share: it stands at the two ends
/// that are one, by their names, and the reader says no more of it than
/// that ([`MeetingKind::AtEnd`]).
fn at_shared_vertex<T: Decide>(m: &Meeting<T>, shared: &[SharedEnds]) -> bool {
    let at = match (m.on_a, m.on_b) {
        (Hit::End(SpanEnd::Stop), Hit::End(SpanEnd::Start)) => SharedEnds::EndToStart,
        (Hit::End(SpanEnd::Start), Hit::End(SpanEnd::Stop)) => SharedEnds::StartToEnd,
        _ => return false,
    };
    shared.contains(&at) && matches!(m.kind, MeetingKind::AtEnd)
}

/// **How two segments break the profile's simplicity, by the planar
/// reader** ([`crate::seg::pair_fault`]). `shared` names the stored vertices
/// an adjacent pair shares.
///
/// **What the reader decided outranks what it refused.** A run the two
/// share, a crossing, a touch, or an end on the other segment is a fact
/// whatever else was left unread, and it refuses the profile. A meeting at
/// a shared vertex is every loop's, and answers nothing: with only those
/// found, a refusal stands.
pub(crate) fn fault<T: StoresFoot>(
    s1: &Seg<T>,
    s2: &Seg<T>,
    shared: &[SharedEnds],
    band: Band,
) -> Result<Option<PairFault>, PairRefusal> {
    let (met, fault) = match InOnePlane::in_sketch(span(s1)?, span(s2)?).meet(band) {
        // What it leaves undecided is beside a run, which answers.
        Ok(met) => (met, None),
        Err(refusal) => (
            geom_brep::curve_pair::Meetings {
                shared: refusal.shared,
                points: refusal.found,
                beside: refusal.beside,
                undecided: None,
            },
            Some(refusal.fault),
        ),
    };
    if met.shares_a_run() {
        return Ok(Some(PairFault::Overlap));
    }
    let mut unread = fault.map(refused);
    for m in met.points.iter().chain(&met.beside) {
        if at_shared_vertex(m, shared) {
            continue;
        }
        return Ok(Some(match m.kind {
            MeetingKind::Crossing => PairFault::Crossing,
            MeetingKind::Touch { .. } => PairFault::Tangency,
            MeetingKind::AtEnd | MeetingKind::Along => PairFault::Touch,
            MeetingKind::Undecided => {
                unread.get_or_insert(PairRefusal::Unread(PairUnread::Kind));
                continue;
            }
        }));
    }
    unread.map_or(Ok(None), Err)
}

/// **Whether a point is on a segment**, by the planar reader.
pub(crate) fn holds<T: StoresFoot>(
    seg: &Seg<T>,
    p: Point2<T>,
    band: Band,
) -> Result<bool, PairRefusal> {
    span(seg)?.holds(p, band).map_err(refused)
}

/// How far two ellipse arcs' carriers are from one, where both are
/// ellipses with a decided frame ([`SketchSpan::carriers_gap`]).
pub(crate) fn carriers_gap<T: Decide>(s1: &Seg<T>, s2: &Seg<T>) -> Option<T> {
    span(s1).ok()?.carriers_gap(&span(s2).ok()?)
}

/// **A refusal of the reader as this crate's**: a reading in band is an
/// escalation, and one that did not run to an answer is unread. Neither
/// says how the two meet.
fn refused(fault: MeetFault) -> PairRefusal {
    match fault.kind() {
        MeetKind::Escalated(source) | MeetKind::Touch(source) => PairRefusal::Undecided(source),
        MeetKind::Unread(why) => PairRefusal::Unread(PairUnread::Reading(why)),
        MeetKind::Fault { what } => PairRefusal::Unread(PairUnread::Fault { what }),
    }
}

/// How the refusal of a pair whose reader escalated ends.
pub(crate) const MEET_ENDING: geom_core::EndingKind =
    geom_core::EndingKind::Sized(geom_core::COINCIDENCE_RECOURSE);
