//! **How two segments meet, read by `geom-brep`'s reader of two curves in
//! one plane** ([`InOnePlane`]): the segments' lowering onto it, and its
//! answer as this crate's. Which pairs come here is
//! [`crate::validate::meeting`]'s.

use geom::StoresFoot;
use geom_brep::SketchLine;
use geom_brep::curve_pair::{
    Hit, InOnePlane, MeetFault, MeetKind, MeetUnread, Meeting as Met, MeetingKind, SketchSpan,
    SketchSpanRefusal, SpanEnd, SpanRegion,
};
use geom_core::k_stats::{CandidateRead, SearchSite, mark_search, read_candidate};
use geom_core::{Band, Decide};

use crate::seg::{ArcSpan, Closed, PairRefusal, Seg, SegKind, SharedEnds, direction_of};
use crate::validate::{Meeting, ProfileError};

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
/// lowering, by the kind the segment was classified as, with what the segment's checks
/// showed of its own ends ([`crate::seg::Landed`]). A full turn has no
/// ends, its vertex joining the carrier to itself.
fn span<T: Decide>(seg: &Seg<T>) -> Result<SketchSpan<T>, PairRefusal> {
    let (a, b) = (seg.a, seg.b);
    let (span, whole) = match &seg.kind {
        // `Gate::VertexSeparation` decided the chord a length, so it has a
        // direction.
        SegKind::Line => {
            let (director, length) = direction_of(seg.chord);
            let line = SketchLine::along(a, director, length);
            (Ok(SketchSpan::line(&line, b)), false)
        }
        SegKind::Arc(g) => (
            SketchSpan::arc_seamed(a, b, g.arc, direction_of(a - g.arc.centre).0),
            matches!(g.span, ArcSpan::FullTurn),
        ),
        SegKind::Ellipse(g) => (SketchSpan::ellipse(a, b, g.ellipse), g.full_turn),
    };
    let span = span.map_err(|why| PairRefusal::Unread(PairUnread::Span(why)))?;
    if whole {
        return Ok(span.endless());
    }
    Ok(match seg.landed {
        Some(_) if geom_brep::curve_pair::g7_mut("untold") => span,
        Some(landed) => span.landing_within(landed.zeros()),
        None => span,
    })
}

/// **Where each segment of a profile can lie**, read once a segment, so that the
/// planar reader is not asked of two that stand apart.
///
/// Two past the escalation of each other have no meeting and nothing undecided
/// between them, so what is passed over is [`Meeting::Clear`], also where the reader would
/// leave it open for a touch of the two whole carriers.
///
/// **It is a search** ([`Self::ask`]): whether two boxes stand apart turns as two walls
/// draw level, with nothing meeting, so the record names the pairs not found clear, and
/// says nothing of one that is, by the boxes or by the reader. Once for each ellipse arc,
/// it also holds the readings that its frame rests on, which its box takes.
pub(crate) struct Regions(Vec<Vec<Place>>);

/// The pairs of a profile that come to the planar reader. A pair's places are the two
/// segments', counted through the loops in order.
const SEGMENT_PAIRS: SearchSite = SearchSite::new(
    "profile_segment_pairs",
    "the pairs of segments, an ellipse arc among them, whose boxes do not stand apart",
);

/// Where one segment can lie, `None` where it is no span, and whether it is an ellipse
/// arc, whose every pair comes to the planar reader.
struct Place {
    region: Option<SpanRegion>,
    ellipse: bool,
}

impl Regions {
    /// Of a profile's segments; of none where no pair comes to the planar reader.
    pub(crate) fn of<T: Decide>(loops: &[Vec<Seg<T>>]) -> Self {
        let ellipse = |s: &Seg<T>| Closed::of(s).is_none();
        if !loops.iter().flatten().any(ellipse) {
            return Self(Vec::new());
        }
        mark_search(SEGMENT_PAIRS);
        let place = |s: &Seg<T>| Place {
            region: span(s).ok().map(|s| s.region()),
            ellipse: ellipse(s),
        };
        Self(
            loops
                .iter()
                .map(|l| l.iter().map(place).collect())
                .collect(),
        )
    }

    /// **`judge`'s answer for a pair, or that it is clear where it is passed over.** A pair
    /// of lines and circular arcs is no candidate of this search, and is always judged.
    pub(crate) fn ask(
        &self,
        [one, two]: [(usize, usize); 2],
        band: Band,
        judge: impl FnOnce() -> Result<(), ProfileError>,
    ) -> Result<(), ProfileError> {
        if !self.candidate(one, two) {
            return judge();
        }
        if self.part(one, two, band) {
            return Ok(());
        }
        let place = |(l, s): (usize, usize)| self.0[..l].iter().map(Vec::len).sum::<usize>() + s;
        read_candidate(SEGMENT_PAIRS, [place(one), place(two)], || {
            let judged = judge();
            let came = match &judged {
                Ok(()) => CandidateRead::Clear,
                Err(ProfileError::NonSimple { .. } | ProfileError::TangentialContact { .. }) => {
                    CandidateRead::Stands
                }
                Err(_) => CandidateRead::Unread,
            };
            (came, judged)
        })
    }

    /// Whether a pair comes to the planar reader. Nothing of a profile with no ellipse
    /// arc does.
    fn candidate(&self, one: (usize, usize), two: (usize, usize)) -> bool {
        !self.0.is_empty() && [one, two].into_iter().any(|(l, s)| self.0[l][s].ellipse)
    }

    /// **Whether a pair is passed over**: one that comes to the planar reader and
    /// stands apart ([`SpanRegion::parts_from`]).
    pub(crate) fn part(&self, one: (usize, usize), two: (usize, usize), band: Band) -> bool {
        self.candidate(one, two)
            && self.0[one.0][one.1]
                .region
                .zip(self.0[two.0][two.1].region)
                .is_some_and(|(a, b)| a.parts_from(&b, band))
    }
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
/// Of what its stretch took in beside the vertex (`Meetings::took_in`), **a place
/// inside both segments that is a crossing, or whose kind did not settle, is the
/// corner's own, and an end or a touch refuses the profile.**
///
/// - **Why it is the corner's**: the reader puts a place in a stretch only where one
///   curve is certified within the zero of the other all the way from the vertex to
///   there. So the two close a lobe within the tolerance, however far along it is, and
///   how far a corner's two segments run together is not measured (DESIGN
///   `[topology.census]`). A corner that stands `d` off its arc has such a crossing
///   some `d/φ` from it, `φ` the angle between the two, and at a fine tolerance its
///   last digit is enough.
/// - **The lobe is measured against the arc as it is run**, which is the stored one
///   moved to pass through its start vertex (`geom::Curve3::ellipse_anchored_at`), and
///   is what is built. A corner at the arc's end stands off that arc by what it is
///   stored off. A corner at its start stands on it, so a lobe there can be up to ε
///   deeper against the stored arc, and a loop can validate one way round and be
///   refused the other.
/// - **An end is a leg folded back** until its far end is on the other. Where that is
///   their other shared vertex they lie along each other whole.
/// - *Not yet* the corner's own: a lobe between `ε/√2`, where the certificate stops,
///   and ε; one between two ellipse arcs, since it has no reading along an ellipse;
///   and a touch
///   ([row](../../../work/ovoid/a-corners-own-crossing-is-refused-by-the-plane-reader.md)).
///
/// **A pair found clear leaves nothing undecided on the record.** The reader clears a
/// pair only by proofs that hold at every member of a box. On the way it tries roads
/// that a wide box leaves open, and goes past them: a leg read whole before the half of
/// it beside the corner, the carriers before the spans. A subdivision takes what is open
/// on the record as its cue to split, and no split changes this answer: each member is
/// read clear too (`boxed_joint_fuzz`). A pair that
/// meets, or that is refused, keeps what it left open: a member may meet in another way,
/// and a refusal rests on it.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: a clear pair's proofs hold at every member, past the roads that a box left open; any other outcome is spliced whole"
)]
pub(crate) fn read<T: StoresFoot>(
    s1: &Seg<T>,
    s2: &Seg<T>,
    shared: &[SharedEnds],
    band: Band,
) -> Result<Meeting, PairRefusal> {
    geom_core::k_stats::sealed(|| read_whole(s1, s2, shared, band))
        .splice_where(|read| {
            use geom_brep::curve_pair::g7_mut as on;
            if on("splice") { return true; }
            if on("dropmeet") { return read.is_err(); }
            if on("droperr") { return matches!(read, Ok(m) if *m != Meeting::Clear); }
            !matches!(read, Ok(Meeting::Clear))
        })
}

/// [`read`], with every reading on the record.
fn read_whole<T: StoresFoot>(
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
        // It does not say what a stretch took in, and stands where no meeting
        // answers.
        Err(refusal) => {
            let fault = refusal.fault;
            (refusal.so_far(), Some(fault))
        }
    };
    if geom_brep::curve_pair::g7_mut("show") {
        println!("SHOW fault {fault:?} met {met:?}");
    }
    if met.shares_a_run() {
        return Ok(Meeting::Overlap);
    }
    let at_shared_vertex = |m: &Met<T>| match (m.on_a, m.on_b) {
        (Hit::End(a), Hit::End(b)) => vertices.contains(&(a, b)),
        _ => false,
    };
    // A place inside both where they cross, or where whether they cross or touch is
    // unsaid.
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
    let found: Vec<_> = (met.every())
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
