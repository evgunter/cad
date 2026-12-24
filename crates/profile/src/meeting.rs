//! **How two segments meet, read by `geom-brep`'s reader of two curves in
//! one plane** ([`InOnePlane`]): the segments' lowering onto it, and its
//! answer as this crate's contacts. Which pairs come here is
//! [`crate::seg::on_the_planar_reader`]'s.

use geom::StoresFoot;
use geom_brep::curve_pair::{
    Hit, InOnePlane, MeetFault, MeetKind, MeetUnread, Meeting, MeetingKind, SketchSpan,
    SketchSpanRefusal, SpanEnd,
};
use geom_brep::{SketchLine, SketchSegment};
use geom_core::{Band, Decide, Point2, UnitVec2};

use crate::seg::{ArcSpan, CKind, Contact, PairOutcome, PairRefusal, Seg, SegKind, SharedEnds};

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

/// **`seg` as `geom-brep` writes a segment**, its vertices verbatim: the
/// one lowering, by the kind the segment was classified as.
pub(crate) fn sketched<T: Decide>(seg: &Seg<T>) -> SketchSegment<T> {
    let (a, b) = (seg.a, seg.b);
    match &seg.kind {
        // `Gate::VertexSeparation` decided the chord a length, so it has a
        // direction.
        SegKind::Line => {
            let (director, length) = UnitVec2::chord(seg.chord);
            SketchSegment::Line(SketchLine::along(a, director, length))
        }
        SegKind::Arc(g) => SketchSegment::Arc { a, b, arc: g.arc },
        SegKind::Ellipse(g) => SketchSegment::Ellipse {
            a,
            b,
            ellipse: g.ellipse,
        },
    }
}

/// `seg` as a span: a full turn has no ends, its vertex joining the
/// carrier to itself.
fn span<T: Decide>(seg: &Seg<T>) -> Result<SketchSpan<T>, PairRefusal> {
    let whole = match &seg.kind {
        SegKind::Line => false,
        SegKind::Arc(g) => matches!(g.span, ArcSpan::FullTurn),
        SegKind::Ellipse(g) => g.full_turn,
    };
    let span = SketchSpan::of(&sketched(seg), seg.b)
        .map_err(|why| PairRefusal::Unread(PairUnread::Span(why)))?;
    Ok(if whole { span.endless() } else { span })
}

/// Which shared vertex a meeting is, where it stands at the two ends that
/// are one.
fn shared_at<T: Decide>(m: &Meeting<T>, shared: &[SharedEnds]) -> Option<SharedEnds> {
    let (Hit::End(a), Hit::End(b)) = (m.on_a, m.on_b) else {
        return None;
    };
    let at = match (a, b) {
        (SpanEnd::Stop, SpanEnd::Start) => SharedEnds::EndToStart,
        (SpanEnd::Start, SpanEnd::Stop) => SharedEnds::StartToEnd,
        _ => return None,
    };
    shared.contains(&at).then_some(at)
}

/// Whether a meeting stands at an end that is a shared vertex, on one span
/// at least: its place tells it from that vertex only to the band.
fn beside_shared<T: Decide>(m: &Meeting<T>, shared: &[SharedEnds]) -> bool {
    shared.iter().any(|at| {
        let (a, b) = match at {
            SharedEnds::EndToStart => (SpanEnd::Stop, SpanEnd::Start),
            SharedEnds::StartToEnd => (SpanEnd::Start, SpanEnd::Stop),
        };
        matches!(m.on_a, Hit::End(e) if e == a) || matches!(m.on_b, Hit::End(e) if e == b)
    })
}

/// **The contacts of two segments, by the planar reader.** `shared` names
/// the stored vertices an adjacent pair shares; a meeting at one is
/// [`CKind::SharedVertex`], read off the ends' names and not off a
/// distance.
///
/// **What the reader decided outranks what it refused.** A run the two
/// share, a crossing, a touch, or an end on the other segment is a fact
/// whatever else was left unread, and it refuses the profile. A meeting at
/// a shared vertex is every loop's, so it answers nothing: with only those
/// found, a refusal stands.
pub(crate) fn contacts<T: StoresFoot>(
    s1: &Seg<T>,
    s2: &Seg<T>,
    shared: &[SharedEnds],
    band: Band,
) -> Result<PairOutcome<T>, PairRefusal> {
    let (met, fault) = match InOnePlane::in_sketch(span(s1)?, span(s2)?).meet(band) {
        Ok(met) => (met, None),
        Err(refusal) => (
            geom_brep::curve_pair::Meetings {
                shared: refusal.shared,
                points: refusal.found,
                beside: refusal.beside,
            },
            Some(refusal.fault),
        ),
    };
    if met.shares_a_run() {
        return Ok(PairOutcome::Overlap);
    }
    let mut read = Vec::new();
    let mut unread = fault.map(refused);
    for m in met.points.iter().chain(&met.beside) {
        let (kind, point) = match (shared_at(m, shared), m.kind) {
            (Some(at), _) => (CKind::SharedVertex, at.point(s1)),
            (None, kind) => {
                let kind = match kind {
                    MeetingKind::Crossing => CKind::Crossing,
                    MeetingKind::Touch { .. } => CKind::Tangency,
                    MeetingKind::AtEnd | MeetingKind::Along => CKind::Touch,
                    MeetingKind::Undecided => {
                        unread.get_or_insert(PairRefusal::Unread(PairUnread::Kind));
                        continue;
                    }
                };
                (kind, Point2::new(m.point.x, m.point.y))
            }
        };
        let decides = match kind {
            CKind::Crossing | CKind::Tangency => true,
            CKind::Touch => !beside_shared(m, shared),
            CKind::SharedVertex => false,
        };
        if decides {
            return Ok(PairOutcome::Contacts(vec![Contact { point, kind }]));
        }
        read.push(Contact { point, kind });
    }
    match unread {
        Some(refusal) => Err(refusal),
        None => Ok(PairOutcome::Contacts(read)),
    }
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

#[cfg(test)]
impl PairRefusal {
    /// The predicate that escalated; `None` where no margin was in band.
    pub(crate) fn predicate(&self) -> Option<geom_core::Predicate> {
        let source: &geom_core::Indeterminate = match self {
            Self::Escalated(source) => source.source(),
            Self::Undecided(source) => source,
            Self::Unread(_) => return None,
        };
        source.predicate
    }
}
