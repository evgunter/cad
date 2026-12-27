//! **How two segments meet, read by `geom-brep`'s reader of two curves in
//! one plane** ([`InOnePlane`]): the segments' lowering onto it, and its
//! answer as this crate's. Which pairs come here is
//! [`crate::validate::meeting`]'s.

use geom::StoresFoot;
use geom_brep::SketchLine;
use geom_brep::curve_pair::{
    Hit, InOnePlane, MeetFault, MeetKind, MeetUnread, Meeting as Met, MeetingKind, SketchSpan,
    SketchSpanRefusal, SpanEnd,
};
use geom_core::{Band, Decide, UnitVec2};

use crate::seg::{ArcSpan, PairRefusal, Seg, SegKind, SharedEnds};
use crate::validate::Meeting;

/// **Why how two segments meet was not read**, and no margin says how far
/// it was: a limit of the reading, and no verdict on the profile.
#[derive(Clone, Debug, PartialEq)]
pub enum PairUnread {
    /// The reading did not run to an answer.
    Reading(Box<MeetUnread>),
    /// The two meet at a point, and whether they cross or touch there was
    /// not decided.
    Kind,
    /// A segment is no span of its plane, its carrier having no decided
    /// frame. A kernel fault: a segment is built only where its numbers
    /// land it on its vertices to ε and its sizes are past the band, which
    /// leaves no range of its direction that wide.
    Span(SketchSpanRefusal),
    /// Two readings of the pair contradict each other, which their
    /// definitions rule out but for rounding: a kernel fault.
    Fault {
        /// What faulted.
        what: &'static str,
    },
}

/// The recourse of a pair too near to read ([`PairUnread::recourse`]).
const PART_RECOURSE: &str = concat!(
    "Recourse: ",
    geom_core::coincidence_move_arm!(),
    " so the segments clearly part, or, if how near they are is intended, tighten the tolerance"
);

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

    /// Whether the kernel is at fault, and no drawing is.
    pub(crate) fn is_defect(&self) -> bool {
        matches!(self, Self::Span(_) | Self::Fault { .. })
    }

    /// How the refusal ends. A reading that did not settle is of two
    /// segments near each other for the tolerance, so parting them or a
    /// tighter tolerance settles it. A looser one puts them in the band.
    pub(crate) fn recourse(&self) -> std::borrow::Cow<'static, str> {
        use geom_core::ladder::Ending;
        match self {
            Self::Reading(why) => match why.recourse() {
                Ending::KernelLimit => PART_RECOURSE.into(),
                other => other.render(),
            },
            Self::Kind => PART_RECOURSE.into(),
            Self::Span(_) | Self::Fault { .. } => geom_core::KERNEL_DEFECT_ENDING.into(),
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

/// The end of the first segment and the end of the second that are one
/// vertex.
fn vertex(shared: &SharedEnds) -> (SpanEnd, SpanEnd) {
    match shared {
        SharedEnds::EndToStart => (SpanEnd::Stop, SpanEnd::Start),
        SharedEnds::StartToEnd => (SpanEnd::Start, SpanEnd::Stop),
    }
}

/// **How two segments meet away from a corner they share, by the planar
/// reader** ([`crate::validate::meeting`]). `shared` names the stored
/// vertices an adjacent pair shares.
///
/// **What the reader decided outranks what it refused.** A run the two
/// share, a crossing, a touch, or an end on the other segment is a fact
/// whatever else was left unread, and it refuses the profile. Of several,
/// the first in that order names the meeting.
///
/// **A meeting at a shared vertex is every loop's, and answers nothing.**
/// What its stretch took in beside the vertex (`Meetings::took_in`) is of two
/// kinds.
/// - **A crossing is the corner's own.** The reader names it with the vertex only
///   where one curve is certified within the zero of the other all the way from the
///   one to the other, so the two close a lobe within the tolerance, however far
///   along it is. How far a corner's two segments run together is not measured
///   (DESIGN `[topology.census]`). A corner off its arc by less than ε has such a
///   crossing at `ε/φ` from it, `φ` the angle between the two, and at a fine
///   tolerance its last digit is enough. So has a crossing or touch whose kind did
///   not settle. *Not yet* all of them: the certificate stops at `ε/√2`, and a lobe
///   between that and ε is refused; it has no reading along an ellipse, so two
///   ellipse arcs are; and a touch there is
///   ([row](../../../work/ovoid/a-corners-own-crossing-is-refused-by-the-plane-reader.md)).
/// - **An end is the loop's own fault**: a leg folded back until its far end is on
///   the other. Where that is their other shared vertex they lie along each other
///   whole.
pub(crate) fn read<T: StoresFoot>(
    s1: &Seg<T>,
    s2: &Seg<T>,
    shared: &[SharedEnds],
    band: Band,
) -> Result<Meeting, PairRefusal> {
    let vertices: Vec<_> = shared.iter().map(vertex).collect();
    let pair = InOnePlane::in_sketch(span(s1)?, span(s2)?).sharing(&vertices, band);
    let (met, fault) = match pair.meet(band) {
        // What it leaves undecided is beside a run, which answers.
        Ok(met) => (met, None),
        Err(refusal) => (
            geom_brep::curve_pair::Meetings {
                shared: refusal.shared,
                points: refusal.found,
                beside: refusal.beside,
                undecided: None,
                // A refusal does not say, and it stands where no meeting
                // answers.
                took_in: Box::default(),
            },
            Some(refusal.fault),
        ),
    };
    if met.shares_a_run() {
        return Ok(Meeting::Overlap);
    }
    let at_shared_vertex = |m: &Met<T>| match (m.on_a, m.on_b) {
        (Hit::End(a), Hit::End(b)) => vertices.contains(&(a, b)),
        _ => false,
    };
    // A place inside both where they cross, or where only that is unsaid.
    let passes = |m: &Met<T>| {
        matches!((m.on_a, m.on_b), (Hit::On { .. }, Hit::On { .. }))
            && matches!(m.kind, MeetingKind::Crossing | MeetingKind::Undecided)
    };
    let kind = |m: &Met<T>| match m.kind {
        MeetingKind::Crossing => Some(Meeting::Crossing),
        MeetingKind::Touch { .. } => Some(Meeting::Tangency),
        MeetingKind::AtEnd | MeetingKind::Along => Some(Meeting::Touch),
        MeetingKind::Undecided => None,
    };
    let points = met.points.iter().chain(&met.beside);
    let found: Vec<_> = points
        .filter(|m| !at_shared_vertex(m))
        .map(kind)
        .chain(met.took_in.iter().filter_map(|(at, m)| {
            if at_shared_vertex(m) {
                Some(Some(Meeting::Overlap))
            } else if at_shared_vertex(&met.points[*at]) && passes(m) {
                None
            } else {
                Some(kind(m))
            }
        }))
        .collect();
    let first = [
        Meeting::Overlap,
        Meeting::Crossing,
        Meeting::Tangency,
        Meeting::Touch,
    ]
    .into_iter()
    .find(|m| found.contains(&Some(*m)));
    match (first, fault) {
        (Some(meeting), _) => Ok(meeting),
        (None, Some(fault)) => Err(refused(fault)),
        (None, None) if found.contains(&None) => Err(PairRefusal::Unread(PairUnread::Kind)),
        (None, None) => Ok(Meeting::Clear),
    }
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
        MeetKind::Unread(why) => PairRefusal::Unread(PairUnread::Reading(Box::new(why))),
        MeetKind::Fault { what } => PairRefusal::Unread(PairUnread::Fault { what }),
    }
}

/// How the refusal of a pair whose reader escalated ends.
pub(crate) const MEET_ENDING: geom_core::EndingKind =
    geom_core::EndingKind::Sized(geom_core::COINCIDENCE_RECOURSE);
