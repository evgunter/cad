//! **The curve-pair meeting reader**: whether, and where, two carrier
//! spans meet (C5 in `crates/geom-brep/README.md`, D3's "One reading per
//! question").
//!
//! - **One point-on-span reading** ([`span`]): a candidate that names a
//!   point is settled by [`Span::contact`] on both spans, at its foot on
//!   each ([`geom::Curve3::foot`], seeded by the candidate's own
//!   parameter); a closed form's end of one span, on the other span alone
//!   ([`Found::read_end`]). It composes `geom`'s one-carrier reading with the
//!   span's reading of its ends ([`Span::read`]), and decides nothing of
//!   its own. A candidate that names a parameter on each span (the walk's
//!   polished pair, and the pose's closest pair, each polish held to the
//!   two spans) is read as that pair instead: its own gap and each
//!   parameter's place on its span, with no foot ([`Pair`];
//!   [`Found::read_pair`], [`Found::read_posed`], and
//!   [`Found::read_placed`] for a root of two curves given in one plane).
//! - **One total table** ([`method`]): one exhaustive match over the two
//!   carriers' [`CurveKind`]s, with no wildcard arm, fixing each pair's
//!   method at write time. Line, circle and ellipse pairs are closed
//!   forms in one carrier's own parameter, measured in metres; a pair
//!   with a spiric or spline side is the certified walk ([`walk`]). No
//!   method is reached because another declined: the second way of reading
//!   two conics (`by_either_way`) is one method with the two curves' roles
//!   changed, by the same readings at the same band, and it proves the same
//!   rule (DESIGN `[one-way.readings]`).
//! - **One pose** ([`pose()`]): a closed-form pair's classification,
//!   decided once; the outcome takes it as input and decides no pose of
//!   its own.
//! - **Two entry points**: [`meet`], for two spans in space, and
//!   [`InOnePlane::meet`], for two that their type holds in one plane
//!   ([`plane`]), whose tilt and offset it does not read. Each takes the
//!   spans and the band and gives the meetings or a typed refusal, by the
//!   one table and the one composition (`closed`).
//!
//! **The band.** A candidate generator's in-band decision escalates and
//! never prunes, and a candidate admitted under a `Zero` reading is
//! placed by the exactly degenerate formula ([`mod@pose`]'s docs). A
//! candidate read in the band on one span and decided off the other is
//! not a meeting; read in the band on both, or on one and on the other,
//! it escalates, carrying every meeting already decided.
//!
//! **Stretches** (C5). A *stretch* is a longest interval of one span
//! nowhere definitely off the other, and a *meeting* a longest interval
//! everywhere definitely on it: a point for a crossing or a touch
//! ([`Meeting`]), a longer interval for a shared run
//! ([`Meetings::as_one`]). Each span's ends are read against the other
//! first. A candidate nearer a found meeting than the band's escalation
//! width cannot be decided distinct from it, so it is not read again,
//! and a refusal held at such a point is no refusal of the answer
//! (`ring`). A polished pair is two points, and has to have both there
//! (`Seat`). Over a box that ring can be open, a point in it at one
//! member and out of it at another: the point is then read, and refuses
//! the answer unless it is off a span. A stretch holding one meeting is
//! reported as that meeting; two meetings in one stretch escalate
//! (`stretches`). A closed form whose equation is the meeting's own divides the roots of
//! the meetings its ends found out of it; one across a plane, whose roots
//! are crossings of the plane and not meetings, divides nothing out
//! ([`mod@pose`]'s docs, "deflation"). The reader is given
//! no topology: two edges joined at a vertex meet there because their
//! ends meet.
//!
//! # What the record holds
//!
//! **[`meet`] and [`InOnePlane::meet`] record their answer, and not how they
//! read it** (`said`): a box and its member read one pair by other readings and
//! in another order, and answer it alike. So a leaf is held by the answer alone,
//! and **a box that answers with nothing left open owes that each of its members
//! answers, and the same**. A reading that the box leaves undecided and goes on
//! past owes one of three things: another reading that decides the same question
//! at every member, an escalation on the record, or a refusal. Each reading that
//! leaves nothing says at its own door why it may (`geom_core::k_stats`).
//!
//! These stand beside an answer where a member may read otherwise, since nothing
//! after them asks:
//!
//! - **whether two spans that part, or lie end to end, are of one curve**
//!   (`pose`'s `one_curve_left_open` and `Laid::one_line_left_open`, and of two
//!   spirics `one_spiric::OneCurve::members`). Two splines are one only along a
//!   run that they share, which the walk finds or refuses;
//! - **a ring open to a found crossing** by a second one, which would make it
//!   none (`Found::passes`);
//! - **which way round two conics run at their touch** (`pose`'s `same_way`):
//!   not shown, the kind is left undecided.
//!
//! *Not yet*: a box can answer where a member of it refuses, of these pairs.
//!
//! - Two conics, or a line and a conic, that nearly touch
//!   (`work/attempts/a-refused-touch-is-on-or-off-the-arc-by-where-the-walk-cut.md`).
//! - Two lines, one of them short
//!   (`work/attempts/a-short-edge-beside-a-leaning-line-is-refused-where-its-box-answers.md`).
//! - A sketch's span whose end is stored off its carrier (`MeetRead::EndOff`,
//!   `work/attempts/a-segment-end-off-its-line-is-refused-at-a-member-of-a-box-that-stands.md`).
//!
//! **A search's output is a place, and no enclosure of its members' outputs**: a
//! box's foot, seed or polished pair need not hold the place that a member's
//! search ends at. So whatever is read at one has to hold about it, by a bound
//! on where a member's can be (`over_members`, `Seat::members`) or by one that
//! no place enters ([`geom::Curve3::clear_of`], `Span::past_by`).
//!
//! **The walk is the closed forms' differential test oracle** (the rows),
//! never a runtime fallback.

pub mod apart;
mod beside;
mod kind;
pub mod on_surface;
mod one_spiric;
mod parted;
pub mod plane;
mod polish;
pub mod pose;
mod runs_along;
pub mod span;
pub(crate) mod tangent;
mod walk;
mod whole;

pub use apart::PartsUnread;
pub use beside::{BesideRead, apart_past_ends, least_run, parts_that_run_on};
pub use kind::{Flank, MeetingKind, Parting};
pub use on_surface::OnSurfaceRead;
pub use plane::{InOnePlane, PlanePairRefusal, SketchSpan, SketchSpanRefusal, SpanRegion};
pub use polish::PolishRead;
pub use pose::EdgePairPose;
pub use pose::PairWindowRead;
pub use pose::{Candidate, Pose, PoseRefusal, Root, Sense, WindowBound, WindowSpans, pose};
pub use span::SpanRead;
pub use span::{
    EndRun, GapMeter, Hit, Joins, Members, PastBy, Place, Reading, RootGap, RootPlace,
    RootUnplaced, Span, SpanEnd, SpanRefusal, place_nearest,
};
pub use tangent::{beside_a_touch, placed};
pub use walk::PairWalkRead;
pub use whole::{at_an_angle, carriers_meet};

use geom::CurveKind;
use geom_core::decision::Escalation;
use geom_core::k_stats::{Answer, Answered, AttemptEnd, Ended, Says, Unanswered};
use geom_core::{Band, Decide, Indeterminate, Point3};

use crate::roots::{RootRefusal, Unsettled};
use pose::{Coplanarity, Way};

/// Whether `predicate` is decided by the curve-pair reader: a name of a
/// family declared in this module or under it.
#[must_use]
pub fn decided_by_curve_pair(predicate: geom_core::Predicate) -> bool {
    fn of<D: geom_core::decision::Decision>(predicate: geom_core::Predicate) -> bool {
        D::of(predicate).is_some()
    }
    [
        of::<MeetRead>,
        of::<SpanRead>,
        of::<EdgePairPose>,
        of::<PairWindowRead>,
        of::<PolishRead>,
        of::<PairWalkRead>,
        of::<OnSurfaceRead>,
        of::<BesideRead>,
    ]
    .iter()
    .any(|decided| decided(predicate))
}

geom_core::decisions! {
    /// How two edges' meetings stand to each other and to the edges'
    /// spans.
    pub enum MeetRead {
        /// The points that a pair of parameters names, one on each span,
        /// are one.
        PairGap,
        /// A span's end, as its holder has it, stands past the band of its
        /// carrier's own.
        EndOff,
        /// Two meetings are one.
        Same,
        /// A point is in the ring of a meeting already found, asked of
        /// every such meeting together.
        Ringed,
        /// The gap where a window was opened is zero.
        Window,
        /// A window at a contact holds it.
        WindowContact,
        /// The stretch between two meetings has a length.
        Stretch,
        /// The other span's halfway point is nearer the run's than the two
        /// meetings are to each other.
        OverGap,
        /// One parameter comes before another.
        Order,
        /// Whether two spans meet along one curve, at points or nowhere: the
        /// one question of [`meet`] ([`said`]).
        Meets,
        /// The two run the same way along their one curve.
        Alike,
        /// What is listed is known to be the whole of their meeting: of a run,
        /// and of a refusal whether every meeting found has its place.
        Whole,
        /// A meeting is inside the first span, at its start or at its stop.
        OnFirst,
        /// The same of the second span.
        OnSecond,
        /// A meeting inside both is a crossing, a touch or neither decided.
        Crosses,
        /// The side of the first curve that the second runs on at a touch.
        FirstFlank,
        /// The side of the second that the first runs on.
        SecondFlank,
        /// The meeting said next is beside their run ([`Meetings::beside`]).
        /// Positive, and never said otherwise.
        BesideRun,
        /// The place said next is one that the meeting before it took in
        /// ([`Meetings::took_in`]). Positive, and never said otherwise.
        TookIn,
    }
}

/// How the table reads a pair of kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// A closed form in one carrier's parameter, through [`pose()`].
    Closed(Arm),
    /// The certified walk.
    Walk,
}

/// A closed-form arm of the table: which carrier is which, fixed by the
/// kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    /// Two lines.
    LineLine,
    /// A line, then a circle or an ellipse.
    LineConic,
    /// A circle or an ellipse, then a line.
    ConicLine,
    /// Two circles.
    CircleCircle,
    /// An ellipse, then a circle.
    EllipseCircle,
    /// A circle, then an ellipse.
    CircleEllipse,
    /// Two ellipses.
    EllipseEllipse,
}

/// **The table**: the method every pair of kinds is read by. Exhaustive,
/// with no wildcard arm: a new [`CurveKind`] is a compile error here until
/// it has a method.
#[must_use]
pub fn method(a: CurveKind, b: CurveKind) -> Method {
    use CurveKind::{Circle, Ellipse, Line, Nurbs, Periodic, Spiric};
    match (a, b) {
        (Line, Line) => Method::Closed(Arm::LineLine),
        (Line, Circle | Ellipse) => Method::Closed(Arm::LineConic),
        (Circle | Ellipse, Line) => Method::Closed(Arm::ConicLine),
        (Circle, Circle) => Method::Closed(Arm::CircleCircle),
        (Ellipse, Circle) => Method::Closed(Arm::EllipseCircle),
        (Circle, Ellipse) => Method::Closed(Arm::CircleEllipse),
        (Ellipse, Ellipse) => Method::Closed(Arm::EllipseEllipse),
        // A periodic spline walks as every carrier with no closed form
        // does, its pieces read by evaluation.
        (Line | Circle | Ellipse | Spiric | Nurbs | Periodic, Spiric | Nurbs | Periodic)
        | (Spiric | Nurbs | Periodic, Line | Circle | Ellipse) => Method::Walk,
    }
}

/// Whether [`meet`] reads `a` and `b` by the walk ([`Method::Walk`]).
pub fn walked<T: Decide>(a: &Span<'_, T>, b: &Span<'_, T>) -> bool {
    let [a, b] = [a, b].map(|span| span.carrier().kind());
    matches!(method(a, b), Method::Walk)
}

/// A meeting at a point, a crossing or a touch: a point of both spans
/// within the band, and where it sits on each. A shared run, the other kind of
/// meeting, is [`Meetings::as_one`].
///
/// **At a scalar that carries a tangent, the point and both parameters
/// carry the model's**, read from the equations the meeting solves and not
/// from how it was found. At a touch it is the tangent with the touch held,
/// and where the equations have none it is not real; nothing refuses for it
/// (`tangent`'s module docs). An end met names no parameter: where one end
/// meets the other's the point is that end's, and moves with it. The point
/// named in a shared run solves nothing, and its place moves as the spans' ends it
/// was taken between do.
#[derive(Clone, Copy, Debug)]
pub struct Meeting<T: geom_core::Real> {
    /// The point: **at every member of a box, within the band's zero of both
    /// curves.** The proof is the reading that kept the meeting: it decided
    /// the point on each span, over the box, or on one where it is the
    /// other's own end.
    ///
    /// **Which curve it is a point of is not promised.** At an end of either
    /// span it is that end, so at the second's it can stand off the first by
    /// up to the zero, and a touch can be placed on either. A reader that
    /// needs a point of one curve asks that curve at its own parameter
    /// ([`Self::on_a`], [`Self::on_b`]).
    ///
    /// **It is not where each member's own meeting is.** Over a box it can be
    /// the curve at the one parameter the search reached (`polish`, "At an
    /// enclosing scalar"), and a member's own crossing slides along the curve
    /// as the box's parameter moves, by the zero over the sine between the
    /// two. The two places lie in one stretch: every point of the first curve
    /// from its parameter here to the member's own is within the zero of the
    /// second too.
    ///
    /// **So a reader may ask which side of a third thing the point is on only
    /// where that thing is decided clear of the second curve over the box**: it
    /// then lies nowhere in the stretch, and every member's own meeting is on
    /// the point's side of it. Of anything else it asks the stretch in which a
    /// member's own meeting can lie ([`own_meeting`]).
    pub point: Point3<T>,
    /// Where it sits on the first span.
    pub on_a: Hit<T>,
    /// Where it sits on the second span.
    pub on_b: Hit<T>,
    /// Whether the curves cross there or touch, decided with the meeting.
    /// A touch's point is one of its arc and arbitrary within it, so a
    /// reader that asks for a side reads this and never the tangents at
    /// [`Self::point`].
    pub kind: MeetingKind<T>,
}

impl<T: geom_core::Real> Meeting<T> {
    /// Whether it lies strictly inside both spans, at neither's end.
    #[must_use]
    pub(crate) fn inside_both(&self) -> bool {
        matches!((self.on_a, self.on_b), (Hit::On { .. }, Hit::On { .. }))
    }

    /// The meeting with the two spans' roles swapped.
    #[must_use]
    pub fn swapped(self) -> Self {
        Self {
            point: self.point,
            on_a: self.on_b,
            on_b: self.on_a,
            kind: self.kind.swapped(),
        }
    }
}

/// What [`meet`] found (C5's stretch rule, `crates/geom-brep/README.md`).
#[derive(Clone, Debug)]
pub struct Meetings<T: geom_core::Real> {
    /// `Some` where the spans are one curve, which does not say that they meet
    /// ([`Self::meets`]): over both whole spans where
    /// the pose read the carriers so ([`Pose::Coincident`]), or over the
    /// run and no farther, where two lines are within the zero of each
    /// other all along their overlap ([`Pose::Run`]) or the walk read two
    /// spans of one spline sharing parameters. The spans' meeting is then
    /// the shared run of that curve. `points` are the ends that meet, where
    /// the whole spans are one curve, and then one point of the run, inside
    /// both spans: a place the reader picked, which says that there is a
    /// run and not where. Over a box each of its parameters can be boxed as
    /// wide as a turn, which holds every member's and places none. Two arcs
    /// that together pass a full turn share two runs, and one is named.
    /// Where the spans share no run of the curve
    /// ([`Self::shares_a_run`]) they are the ends that meet, or none.
    ///
    /// Another crate reads it by [`Self::as_one`], with what is beside the run.
    pub(crate) shared: Option<Sense>,
    /// The meetings at a point, each read on both spans and each the one
    /// meeting of its stretch: a candidate nearer a found meeting than
    /// the band's escalation width is not read again, and a stretch
    /// holding two meetings escalates.
    pub points: Vec<Meeting<T>>,
    /// The meetings beside a shared run: points where the one span meets
    /// the other away from the run, one of the two parameters at least
    /// outside it. One curve crosses or touches itself there, or a spline that
    /// ran along the other span comes back over it. So two lines, a line and a
    /// conic, or two conics have none, and a line and a spline can. Empty where
    /// no run is shared (such meetings are `points`).
    ///
    /// Another crate reads it by [`Self::as_one`] or [`Self::every`].
    pub(crate) beside: Box<[Meeting<T>]>,
    /// **Why the run is not known to be all of their meeting**: the first
    /// of the spans' ends left undecided beside a shared run, where no
    /// meeting listed answers for it. They share the run whichever way
    /// that end is read. Whether they also meet at it is a second question,
    /// and open: a reader that answers for the whole of their meeting
    /// refuses on this. Two lines meet nowhere but on their run, and there
    /// it says only that one of the run's two ends is open. `None` where
    /// all four ends are decided, and where there is no run, which such an
    /// end refuses ([`MeetRefusal`]).
    pub undecided: Option<MeetFault>,
    /// **What the stretch of a meeting took in beside it** (C5: a stretch
    /// with one meeting is that meeting): each other place that a run joins
    /// to one of `points`, beside its index there. It is a span's other end,
    /// where the stretch runs over a whole span; or a root of the two curves
    /// or their touch, where they pass each other or come nearest in it. The
    /// spans are within the band of each other from the one to the other.
    ///
    /// **What is not told from the meeting is not named.** A place within the
    /// escalation of its point is the meeting, so the far end of a span shorter than
    /// that is not here, nor a root that near. (A corner a few zeros off its own
    /// root is sound, and would be named with them.) Nor is a crossing of two curves
    /// that only touch, or that pass each other by no more than they are stored to
    /// (`pose`, "A root at a found meeting").
    ///
    /// The index is into this answer's `points`: whoever drops one of them drops or
    /// moves its places here. The place is not a field of [`Meeting`], which is a
    /// point that readers copy and build one by one.
    ///
    /// **A reader that excuses a meeting, as the vertex that two edges share,
    /// excuses these too, and reads them first.** Empty for a meeting that is
    /// no more than its point, so a pair at a shared vertex is that vertex alone
    /// only where this is. It is filled by [`meet`] and [`InOnePlane::meet`], along a
    /// shared run excepted, and is empty in an answer that is put together from a
    /// refusal. The census and the other readers in space do not read it: each takes
    /// a meeting as a point. A reader that moves onto [`InOnePlane`] reads it.
    pub took_in: Box<[(usize, Meeting<T>)]>,
}

/// **Whether two spans are one curve, and what else they meet at if so**
/// ([`Meetings::as_one`]).
///
/// The two come together because a run is not all of a meeting: a reader
/// that stops at the run drops the crossings beside it, and nothing refuses.
/// So the arm hands out both, and a reader that has no use for the second
/// says so where it takes the first.
#[derive(Clone, Copy, Debug)]
pub enum AsOne<'m, T: geom_core::Real> {
    /// They are two curves.
    Two,
    /// They are one curve ([`Meetings::shares_a_run`] says whether they share
    /// a run of it).
    One {
        /// Which way the one runs along the other.
        sense: Sense,
        /// Their meetings beside the run.
        beside: &'m [Meeting<T>],
    },
}

impl<'m, T: geom_core::Real> AsOne<'m, T> {
    fn of(shared: Option<Sense>, beside: &'m [Meeting<T>]) -> Self {
        shared.map_or(Self::Two, |sense| Self::One { sense, beside })
    }
}

/// Why [`meet`] gave no answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MeetFault {
    /// A decision fell in the band's gap. Ranked by its margin.
    Escalated(Indeterminate),
    /// A root finder read the pair in the band's gap where they can meet
    /// ([`RootRefusal::Touch`]): a meeting in band, which escalates where
    /// the spans are the model's and is the probe's where the caller
    /// chose one. Ranked by its margin.
    Touch(Indeterminate),
    /// A root finder, a meter or the walk's budget reached its limit
    /// before it could certify the candidates. Unsettled: no margin, and
    /// a coarser band may settle it.
    Unsettled(Unsettled),
    /// A spline's piece walk could not run, reading a point on a span. As
    /// the walk's refusal stands ([`geom::PieceWalkRefusal::refusal`]).
    Unwalked(geom::PieceWalkRefusal),
    /// A pose the pair's arm has no closed form for. A limit.
    Unsupported {
        /// The pose.
        pose: &'static str,
    },
    /// The surface's own datum does not read: it describes no frame, or no
    /// positive meter. The input's, never the reading's, and a limit here:
    /// tier 3 refuses such a surface, so no body at rest holds one.
    SurfaceUnread {
        /// What does not read.
        datum: &'static str,
    },
    /// A carrier is not of the kind its arm reads. An abort: a kernel
    /// fault.
    Desync,
    /// Two readings of the pose contradict each other, which their
    /// definitions rule out but for rounding: a kernel fault, never a
    /// pose. An abort.
    Contradiction {
        /// The readings.
        readings: &'static str,
    },
}

impl MeetFault {
    /// How an attempt that refuses with it ended, to the question it was an
    /// attempt at: undecided on its margin where it has one.
    fn ending(&self) -> AttemptEnd {
        match self {
            Self::Escalated(diag) | Self::Touch(diag) => AttemptEnd::Undecided(*diag),
            _ => AttemptEnd::Unsettled,
        }
    }

    /// What this refusal is to a ladder over the readings that meet it
    /// ([`geom_core::ladder::Refusal`]): its group's ([`MeetKind::refusal`]).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a carrier the arm misread or two
    /// readings that contradict: a kernel fault, never a pose.
    pub fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        self.kind().refusal()
    }
}

/// **What a [`MeetFault`] is to a consumer that does not tell its
/// limits apart** ([`MeetFault::kind`]): the one grouping of its arms,
/// so no consumer spells the group by hand.
#[derive(Clone, Copy, Debug)]
pub enum MeetKind {
    /// A decision fell in the band's gap ([`MeetFault::Escalated`]).
    Escalated(Indeterminate),
    /// A meeting in band ([`MeetFault::Touch`]).
    Touch(Indeterminate),
    /// The reading did not run to an answer, and no margin says how far
    /// it was ([`MeetUnread`]).
    Unread(MeetUnread),
    /// A kernel fault, never a pose: the carrier misread, or the readings
    /// that contradict.
    Fault {
        /// What faulted.
        what: &'static str,
    },
}

impl MeetKind {
    /// What this group is to a ladder ([`geom_core::ladder::Refusal`]): an
    /// escalation or a touch ranked by its margin, an unread reading as
    /// it stands ([`MeetUnread::refusal`]), a kernel fault an abort. The
    /// one table of a meeting refusal's standing.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a kernel fault.
    pub fn refusal(self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::{Aborts, Refusal};
        match self {
            Self::Escalated(diag) | Self::Touch(diag) => Ok(Refusal::Margin(diag)),
            Self::Unread(why) => why.refusal(),
            Self::Fault { .. } => Err(Aborts),
        }
    }
}

/// **A meeting reading that did not run to an answer**, with no margin
/// to say how far it was ([`MeetKind::Unread`]): the fault itself,
/// narrowed to [`MeetFault::Unsettled`], [`MeetFault::Unwalked`],
/// [`MeetFault::Unsupported`] or [`MeetFault::SurfaceUnread`] by its one
/// constructor ([`Self::of`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeetUnread(MeetFault);

impl MeetUnread {
    /// `fault` where it is a reading that did not run to an answer.
    #[must_use]
    pub const fn of(fault: MeetFault) -> Option<Self> {
        match fault {
            MeetFault::Unsettled(_)
            | MeetFault::Unwalked(_)
            | MeetFault::Unsupported { .. }
            | MeetFault::SurfaceUnread { .. } => Some(Self(fault)),
            MeetFault::Escalated(_)
            | MeetFault::Touch(_)
            | MeetFault::Desync
            | MeetFault::Contradiction { .. } => None,
        }
    }

    /// The fault it is.
    #[must_use]
    pub const fn fault(self) -> MeetFault {
        self.0
    }

    /// Its standing: the finder's ([`Unsettled::refusal`]), the walk's
    /// ([`geom::PieceWalkRefusal::refusal`]), or a limit for a pose with
    /// no closed form and for a surface that does not read.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] where the finder's does
    /// ([`Unsettled::refusal`]).
    pub fn refusal(self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        match self.0 {
            MeetFault::Unsettled(why) => why.refusal(),
            MeetFault::Unwalked(why) => Ok(why.refusal()),
            MeetFault::Unsupported { .. } | MeetFault::SurfaceUnread { .. } => {
                Ok(geom_core::ladder::Refusal::Limit)
            }
            MeetFault::Escalated(_)
            | MeetFault::Touch(_)
            | MeetFault::Desync
            | MeetFault::Contradiction { .. } => {
                unreachable!("a MeetUnread holds an unread arm (MeetUnread::of)")
            }
        }
    }

    /// The one sentence it is rendered by: what the finder met
    /// ([`Unsettled::sentence`]), the walk's
    /// ([`geom::PieceWalkRefusal::sentence`]), the pose, or the datum.
    #[must_use]
    pub fn sentence(self) -> &'static str {
        match self.0 {
            MeetFault::Unsettled(why) => why.sentence(),
            MeetFault::Unwalked(why) => why.sentence(),
            MeetFault::Unsupported { pose } => pose,
            MeetFault::SurfaceUnread { datum } => datum,
            MeetFault::Escalated(_)
            | MeetFault::Touch(_)
            | MeetFault::Desync
            | MeetFault::Contradiction { .. } => {
                unreachable!("a MeetUnread holds an unread arm (MeetUnread::of)")
            }
        }
    }

    /// The pose the arm has no closed form for, where that is why.
    #[must_use]
    pub const fn pose(self) -> Option<&'static str> {
        match self.0 {
            MeetFault::Unsupported { pose } => Some(pose),
            _ => None,
        }
    }

    /// The recourse its rendering ends with: its standing's
    /// ([`geom_core::ladder::Refusal::recourse`]). A reason that aborts is a
    /// payload that mixes classes and aborts until it is split (a meeting
    /// at a spline's crease): its ending is the unbuilt split's, no way
    /// through yet, not a kernel defect.
    #[must_use]
    pub fn recourse(self) -> geom_core::ladder::Ending {
        match self.refusal() {
            Ok(standing) => standing.recourse(),
            Err(geom_core::ladder::Aborts) => geom_core::ladder::Ending::NotYet,
        }
    }
}

impl MeetFault {
    /// This refusal's group ([`MeetKind`]).
    #[must_use]
    pub const fn kind(&self) -> MeetKind {
        match self {
            Self::Escalated(diag) => MeetKind::Escalated(*diag),
            Self::Touch(diag) => MeetKind::Touch(*diag),
            Self::Unsettled(_)
            | Self::Unwalked(_)
            | Self::Unsupported { .. }
            | Self::SurfaceUnread { .. } => MeetKind::Unread(MeetUnread(*self)),
            Self::Desync => MeetKind::Fault {
                what: "a carrier the meeting table misread",
            },
            Self::Contradiction { readings } => MeetKind::Fault { what: readings },
        }
    }
}

impl From<RootRefusal> for MeetFault {
    fn from(refusal: RootRefusal) -> Self {
        match refusal {
            RootRefusal::Escalated(diag) => Self::Escalated(diag),
            RootRefusal::Touch(diag) => Self::Touch(diag),
            RootRefusal::Unsettled(why) => Self::Unsettled(why),
            RootRefusal::Fault(fault) => Self::Contradiction {
                readings: fault.readings(),
            },
        }
    }
}

impl From<geom::PieceWalkRefusal> for MeetFault {
    fn from(why: geom::PieceWalkRefusal) -> Self {
        Self::Unwalked(why)
    }
}

impl From<Indeterminate> for MeetFault {
    fn from(diag: Indeterminate) -> Self {
        Self::Escalated(diag)
    }
}

/// [`meet`]'s refusal, with every meeting it had decided before it: a
/// consumer may read those, never the refusal, as an answer (D4).
#[derive(Clone, Debug)]
pub struct MeetRefusal<T: geom_core::Real> {
    /// Why.
    pub fault: MeetFault,
    /// Meetings decided before the refusal: a subset of the spans'
    /// meetings, never the complete set. Each is where it says it is
    /// (`Found::placed`).
    pub found: Vec<Meeting<T>>,
    /// **Whether the spans also meet at a point no reading places**: a
    /// meeting inside both of them, there whatever the refusal, whose point
    /// another reading could put past the band (`Found::placed`). It is in
    /// no list, so that nothing reads a place of it. A reader that asks
    /// only whether the spans meet reads this beside [`Self::found`].
    pub unplaced: bool,
    /// As [`Meetings::shared`]: `Some` where the pose read one curve over
    /// both spans, or the walk two spans of one spline, whose run's
    /// points `found` then holds. A run of a closed form that is found
    /// never refuses.
    pub(crate) shared: Option<Sense>,
    /// As [`Meetings::beside`]: the meetings beside the run decided before
    /// the refusal.
    pub(crate) beside: Box<[Meeting<T>]>,
}

impl<T: geom_core::Real> MeetRefusal<T> {
    /// Whether a meeting `is` names was found before the refusal, or one
    /// inside both spans whose place is not held ([`Self::unplaced`]), which
    /// is a meeting at neither span's end.
    pub fn meets(&self, is: impl Fn(&Meeting<T>) -> bool) -> bool {
        self.unplaced || self.found.iter().any(is)
    }

    /// **What was found before the refusal, as an answer is read**: the
    /// meetings, the run and what is beside it, with the refusal's fault as
    /// what is left [undecided](Meetings::undecided). What a stretch took in is
    /// not said ([`Meetings::took_in`]), nor a meeting with no place
    /// ([`Self::unplaced`]).
    #[must_use]
    pub fn so_far(self) -> Meetings<T> {
        Meetings {
            shared: self.shared,
            points: self.found,
            beside: self.beside,
            undecided: Some(self.fault),
            took_in: Box::default(),
        }
    }

    /// A refusal with a run read before it, and `beside` that run, for a
    /// reader's own tests.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn along_a_run_for_tests(fault: MeetFault, sense: Sense, beside: Vec<Meeting<T>>) -> Self {
        Self {
            shared: Some(sense),
            beside: beside.into(),
            ..Self::from(fault)
        }
    }
}

impl<T: geom_core::Real> From<MeetFault> for MeetRefusal<T> {
    fn from(fault: MeetFault) -> Self {
        Self {
            fault,
            found: Vec::new(),
            unplaced: false,
            shared: None,
            beside: Box::default(),
        }
    }
}

/// **Where each member's own meeting is, of the crossing `m` of `a` and `b`**:
/// its parameter on `a` and `a`'s point there, which over a box enclose every
/// member's to within the band's zero. At a point scalar they are `m`'s own
/// parameter and `a`'s point at it, nothing read.
///
/// The closest pair beside a pair is proved to lie within a length of it, and
/// one step of its two equations closes on it to second order in that length
/// (`walk::own_meeting`).
///
/// **It leaves no verdict on the record** (audit row F102). A box reads where
/// to ask, and a member asks at the place it found, so these verdicts are a
/// box's alone. What a reader builds from is its own answer at the place, which
/// is on the record in both. What stays open here does reach the record.
///
/// # Errors
///
/// No such place is proved, as on a touch's arc, or it may stand past the zero
/// from a member's: an open reading, which a smaller box may settle.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F102): where a box asks is read off a proof that no member needs, so its verdicts are off the log; what the reader answers there is on it, and what is left open is handed on"
)]
pub fn own_meeting<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    m: &Meeting<T>,
    band: Band,
) -> Result<(T, Point3<T>), Indeterminate> {
    let at = (a.at(m.on_a), b.at(m.on_b));
    let place = || walk::own_meeting((a, b), at, band);
    geom_core::k_stats::unlogged_but_escalations("F102", place, Result::is_err)
}

/// **Whether, and where, `a` and `b` meet**: the pair's method from the
/// table, then, for a closed form, each span's ends read against the
/// other, the pose given the meetings so found, and the pose's
/// candidates read on both spans; for the walk, the walk.
///
/// # Errors
///
/// [`MeetRefusal`], as [`MeetFault`] says.
pub fn meet<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    said(|| meet_by_route(a, b, band))
}

/// [`meet`], and **what it was read by beside it**, off the record: for a reader
/// that asks what the pair's own readings left open, where the answer does not
/// say it. What it takes from there it owes the record itself.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: the run is spliced whole into the question that `said` asks, and a copy of what it recorded goes to the caller"
)]
pub fn meet_with_route<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> (
    Result<Meetings<T>, MeetRefusal<T>>,
    geom_core::k_stats::Recorded,
) {
    let mut route = geom_core::k_stats::Recorded::default();
    let met = said(|| {
        let read = geom_core::k_stats::sealed(|| meet_by_route(a, b, band));
        route = read.recorded().clone();
        read.splice()
    });
    (met, route)
}

/// [`meet`], its route on the record and its answer on none.
pub(crate) fn meet_by_route<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    match method(a.carrier().kind(), b.carrier().kind()) {
        Method::Closed(arm) => closed(arm, (a, b), Coplanarity::Read, &[], band),
        Method::Walk => walk::meet(a, b, band),
    }
}

/// **How two spans meet, as one question** (`MeetRead::Meets`; module docs,
/// "What the record holds"): the record holds what `read` answers and none of
/// the readings it answers by, and each one that it leaves undecided stands
/// beside the answer. The meetings are handed on in the order that the record
/// says them ([`Meetings::in_said_order`]).
///
/// A refusal is one escalation, or says that the question ended on no margin
/// (`geom_core::k_stats::ask`), and then what was found before it, which a
/// reader may ask for ([`MeetRefusal::meets`]).
///
/// **What it hands out is the answer's.** The [`Meetings`] leave through a
/// capture, since a list of them is no `Copy` answer. Every choice in them is
/// on the record by [`Met`] and [`Meetings::says`], and the rest are values:
/// points, parameters, margins and where a touch parts.
///
/// # Errors
///
/// `read`'s refusal.
fn said<T: geom_core::Real>(
    read: impl FnOnce() -> Result<Meetings<T>, MeetRefusal<T>>,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    let mut met = None;
    let answered = geom_core::k_stats::ask(
        MeetRead::Meets,
        || {
            read().map(|read| {
                let answer = Met::of(&read);
                met = Some(read.in_said_order());
                Answered::<Met, ()>::bare(answer)
            })
        },
        |refusal| refusal.fault.ending(),
    );
    match (answered, met) {
        (Ok(_), Some(met)) => {
            met.says();
            Ok(met)
        }
        (Ok(_), None) => unreachable!("an answer is of the meetings it was read from"),
        (Err(refusal), _) => {
            let refusal = refusal.in_said_order();
            refusal.says();
            Err(refusal)
        }
    }
}

/// [`meet`] for a closed-form arm: each span's ends read against the other,
/// and then the pose given what they met ([`posed_meetings`]). Two conics
/// that say nothing of their planes can be read two ways from there, and are
/// one question ([`by_either_way`]).
///
/// **An end of each that is one vertex, in `vertices`, is a meeting with no
/// reading** ([`InOnePlane::sharing`]), found before the rest: neither end
/// is measured, against the other or against the other's span.
fn closed<T: geom::StoresFoot>(
    arm: Arm,
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    planes: Coplanarity,
    vertices: &[(SpanEnd, SpanEnd)],
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    let mut found = Found::default();
    for &(on_a, on_b) in vertices {
        let at = (a.end(on_a).1, Hit::End(on_a), Hit::End(on_b));
        found
            .points
            .push(tangent::meeting((a, b), Root::Own, at, band));
    }
    let ends = pose::end_candidates(a, b, vertices, band);
    for end in &ends {
        found.read_end(a, b, end, band);
    }
    let ends = pose::feet(&ends);
    let conics = matches!(
        arm,
        Arm::CircleCircle | Arm::EllipseCircle | Arm::CircleEllipse | Arm::EllipseEllipse
    );
    if conics && planes == Coplanarity::Read {
        return by_either_way(arm, (a, b), [false, true], (&found, &ends), band);
    }
    posed_meetings(
        arm,
        (a, b),
        (planes, &Way::new(false)),
        (found, &ends),
        band,
    )
}

/// **Two conics that no one plane is said of, read across the other's
/// plane by whichever way answers**: one question (`MeetRead::Meets`), whose
/// record holds neither way's readings. What they meet at is for [`said`] to
/// say, through which every reading of a pair is handed out.
///
/// Where each crosses the other's plane, either can be the one read across
/// (`pose`, "Two conics"), and a pick that decides nothing puts one first.
/// Both ways state the same meetings in one order, and each reads its own
/// margins to them. So a box and a member of it can be read one each way,
/// and what they share is the meetings. Where the
/// first way refuses, the other is read, and it answers alone or the first
/// way's refusal stands. A way that finds the kernel at fault
/// ([`MeetFault::Contradiction`], [`MeetFault::Desync`]) ends the question,
/// whatever the first left open. `others` says of each way in turn whether it is the
/// one the pick passes: [`meet`]'s is the pick's own first.
///
/// **An answer rests on what its own way left open**, and that stays on the
/// record beside it ([`geom_core::k_stats::read_in_turn_with`]). That holds
/// too for a test that could only have answered sooner, the planes'
/// (`EdgePairPose::PlaneApart`) or a window's (`PairWindowRead`). Past it a
/// member polishes to a place of its own, up to the zero over the sine from
/// the box's, and what the box decided at its place the member may refuse at
/// that one.
///
/// **What it hands out is the answer's**, as [`said`] has it, and no choice in
/// it is taken before that has put it on the record.
///
/// # Errors
///
/// The first way's refusal, with the meetings found before it.
fn by_either_way<T: geom::StoresFoot>(
    arm: Arm,
    spans: (&Span<'_, T>, &Span<'_, T>),
    others: [bool; 2],
    (found, ends): (&Found<T>, &[Candidate<T>]),
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    // The second way is there to be read only where the first came to the
    // pick: before it the two read one thing. The door draws the attempts one
    // by one, so the filter is asked of the second when the first was read.
    let picked = core::cell::Cell::new(false);
    let ways = others.into_iter().enumerate();
    let ways = ways.filter(|&(nth, _)| nth == 0 || picked.get());
    let mut met = None;
    let read = geom_core::k_stats::read_in_turn_with(MeetRead::Meets, ways, |(_, other), _| {
        let way = Way::new(other);
        let on = (Coplanarity::Read, &way);
        let read = posed_meetings(arm, spans, on, (found.clone(), ends), band);
        picked.set(way.reached());
        match read {
            Ok(meetings) => {
                let answer = Met::of(&meetings);
                met = Some(meetings);
                Ok(Ok(Answered::<Met, ()>::bare(answer)))
            }
            // A kernel fault is no reading that another way answers past.
            Err(why)
                if matches!(
                    why.fault,
                    MeetFault::Desync | MeetFault::Contradiction { .. }
                ) =>
            {
                Err(why)
            }
            Err(report) => Ok(Err(Ended {
                ending: report.fault.ending(),
                report,
            })),
        }
    })?;
    let ended = match (read, met) {
        (Ok(_), Some(meetings)) => return Ok(meetings),
        (Ok(_), None) => unreachable!("an answer is of the meetings it was read from"),
        (Err(ended), _) => ended,
    };
    // reader_door: refusal — neither way answered, on no margin: the record says that the question was refused
    if matches!(ended, Unanswered::Unrecorded { .. }) {
        geom_core::k_stats::unanswered();
    }
    // reader_door: refusal — the first way's refusal is the pair's, handed on as it stands
    let Some((_, refusal)) = ended.into_attempts().into_iter().next() else {
        unreachable!("the first way was read")
    };
    Err(refusal)
}

/// **How two spans meet**, as the question [`said`] records it: the meetings
/// themselves follow it ([`Meetings::says`]), so two answers that say one thing
/// here and differ in those are told apart there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Met {
    /// They are one curve, which they run along so. `whole` where nothing
    /// left undecided says there may be more to their meeting
    /// ([`Meetings::undecided`]).
    OneCurve { sense: Sense, whole: bool },
    /// At points.
    AtPoints,
    /// Nowhere.
    Nowhere,
}

impl Met {
    fn of<T: geom_core::Real>(meetings: &Meetings<T>) -> Self {
        match meetings.shared {
            Some(sense) => Self::OneCurve {
                sense,
                whole: meetings.undecided.is_none(),
            },
            None if meetings.points.is_empty() => Self::Nowhere,
            None => Self::AtPoints,
        }
    }
}

impl Answer for Met {
    fn says(self) -> Says {
        use geom_core::Sign;
        let yes = |name: MeetRead, yes| {
            let sign = if yes { Sign::Positive } else { Sign::Negative };
            Some((name.erased(), sign))
        };
        let (sign, beside) = match self {
            Self::OneCurve { sense, whole } => (
                Sign::Positive,
                [
                    yes(MeetRead::Alike, sense == Sense::Same),
                    yes(MeetRead::Whole, whole),
                ],
            ),
            Self::AtPoints => (Sign::Zero, [None, None]),
            Self::Nowhere => (Sign::Negative, [None, None]),
        };
        Says { sign, beside }
    }
}

impl<T: geom_core::Real> Meetings<T> {
    /// **Each meeting on the record, in the answer's order** ([`Meeting::says`]),
    /// after what [`Met`] says of them together: each of [`Self::points`] and
    /// what its stretch took in, and then the ones beside the run.
    ///
    /// Left out are values: a point, a parameter, a margin, where a touch's arc
    /// ends. So is [`Self::shares_a_run`], which is read off the places.
    fn says(&self) {
        // Every field is named, so that a new one is said or left out by choice.
        let Self {
            shared: _,
            points,
            beside,
            undecided: _,
            took_in,
        } = self;
        for (at, m) in points.iter().enumerate() {
            m.says();
            for (_, place) in took_in.iter().filter(|(of, _)| *of == at) {
                geom_core::k_stats::answered(MeetRead::TookIn, geom_core::Sign::Positive);
                place.says();
            }
        }
        says_beside(beside);
    }

    /// **The meetings in an order of what is said of them**
    /// ([`Meeting::said_key`]): a box and its member find them by other readings
    /// and in another order, and a reader may take the first.
    ///
    /// Two of which the same is said keep the order they were found in. They
    /// differ in where they are alone, which is a value: a reader that turns on
    /// a place decides on it.
    fn in_said_order(mut self) -> Self {
        let mut order: Vec<usize> = (0..self.points.len()).collect();
        order.sort_by_key(|&k| self.points[k].said_key());
        let now = |k: usize| order.iter().position(|&was| was == k);
        for (of, _) in &mut self.took_in {
            let Some(at) = now(*of) else {
                unreachable!("a place is taken in by a meeting that is listed")
            };
            *of = at;
        }
        self.took_in.sort_by_key(|(of, m)| (*of, m.said_key()));
        self.points = order.iter().map(|&k| self.points[k]).collect();
        self.beside.sort_by_key(Meeting::said_key);
        self
    }
}

impl<T: geom_core::Real> MeetRefusal<T> {
    /// As [`Meetings::in_said_order`], of what was found.
    fn in_said_order(mut self) -> Self {
        self.found.sort_by_key(Meeting::said_key);
        self.beside.sort_by_key(Meeting::said_key);
        self
    }

    /// **What was found before the refusal, on the record.** `Whole` is there
    /// where one found has no place ([`Self::unplaced`]). Which fault it is, the
    /// record does not say.
    fn says(&self) {
        // Every field is named, as in [`Meetings::says`].
        let Self {
            fault: _,
            found,
            unplaced,
            shared,
            beside,
        } = self;
        if let Some(sense) = shared {
            geom_core::k_stats::answered(MeetRead::Alike, sign_of(*sense == Sense::Same));
        }
        found.iter().for_each(Meeting::says);
        says_beside(beside);
        if *unplaced {
            geom_core::k_stats::answered(MeetRead::Whole, geom_core::Sign::Negative);
        }
    }
}

/// The meetings beside a run on the record, each under a name that says so.
fn says_beside<T: geom_core::Real>(beside: &[Meeting<T>]) {
    for m in beside {
        geom_core::k_stats::answered(MeetRead::BesideRun, geom_core::Sign::Positive);
        m.says();
    }
}

/// A yes or a no, as the record has it.
fn sign_of(yes: bool) -> geom_core::Sign {
    if yes {
        geom_core::Sign::Positive
    } else {
        geom_core::Sign::Negative
    }
}

impl<T: geom_core::Real> Meeting<T> {
    /// **The meeting on the record**: its place on each span, and inside both
    /// what the two curves do there. At an end of either, and along a run, the
    /// kind is the place's and is not said again.
    fn says(&self) {
        let names = [
            MeetRead::OnFirst,
            MeetRead::OnSecond,
            MeetRead::Crosses,
            MeetRead::FirstFlank,
            MeetRead::SecondFlank,
        ];
        for (name, sign) in names.into_iter().zip(self.signs()) {
            if let Some(sign) = sign {
                geom_core::k_stats::answered(name, sign);
            }
        }
    }

    /// What [`Self::says`], by its names in turn.
    fn signs(&self) -> [Option<geom_core::Sign>; 5] {
        use geom_core::Sign;
        // Every field is named, as in [`Meetings::says`].
        let Self {
            point: _,
            on_a,
            on_b,
            kind,
        } = self;
        let place = |hit: &Hit<T>| match hit {
            Hit::On { .. } => Sign::Positive,
            Hit::End(SpanEnd::Start) => Sign::Negative,
            Hit::End(SpanEnd::Stop) => Sign::Zero,
        };
        let left = |flank| sign_of(flank == Flank::Left);
        let (crosses, flanks) = match kind {
            MeetingKind::Crossing => (Some(Sign::Positive), None),
            MeetingKind::Undecided => (Some(Sign::Zero), None),
            MeetingKind::Touch { parting } => (
                Some(Sign::Negative),
                Some((left(parting.of_first), left(parting.of_second))),
            ),
            MeetingKind::AtEnd | MeetingKind::Along => (None, None),
        };
        [
            Some(place(on_a)),
            Some(place(on_b)),
            crosses,
            flanks.map(|f| f.0),
            flanks.map(|f| f.1),
        ]
    }

    /// What [`Meetings::in_said_order`] sorts by: what is said of the meeting.
    /// The ends come before the places inside, and of those inside both spans
    /// the crossings come first, so that a reader that takes the first there for
    /// a crossing finds one where there is one.
    fn said_key(&self) -> impl Ord + use<T> {
        let [on_a, on_b, crosses, first, second] = self.signs();
        (on_a, on_b, core::cmp::Reverse(crosses), first, second)
    }
}

/// **The meetings of a pair whose ends are read, from its pose.** The ends
/// come first, so the pose divides the roots they found out of its equation
/// ([`pose::closed`]); a pair read as one curve meets along its shared run,
/// which takes the ends' meetings with it. **With no run, spans of one curve
/// share only their ends' meetings.** With one, the middle of it is added,
/// read off its length ([`runs_along`]). The ends are read first: a point that
/// reads as an overlap's end may stand inside it, where the end's own meeting
/// does not. The seam of a closed span is an end that does stand inside, so
/// the order alone does not keep one meeting from standing for both ends of
/// an overlap, and [`one_meeting_holds_one_end`] asks.
///
/// Where the pair's one plane is `Given` ([`plane`]), each root is settled
/// by its place on each span ([`Found::read_placed`]), but for two lines'
/// crossing. An end and a run's point are roots of nothing, and are read as
/// points either way.
fn posed_meetings<T: geom::StoresFoot>(
    arm: Arm,
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    (planes, way): (Coplanarity, &Way),
    (mut found, ends): (Found<T>, &[Candidate<T>]),
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    let known: Vec<_> = found.points.iter().map(|m| candidate(a, b, m)).collect();
    let read = (&known[..], ends);
    let pose = match pose::closed(arm, (a, b), (planes, way), read, band) {
        Ok(pose) => pose,
        Err(fault) => return Err(found.refused((a, b), fault, band)),
    };
    let root = |found: &mut Found<T>, c| match (arm, planes) {
        // Two lines need no plane to rest on: how far apart they pass is read.
        (Arm::LineLine, _) => found.read_crossing(a, b, c, band),
        (_, Coplanarity::Read) => posed(found, a, b, c, band),
        (_, Coplanarity::Given) => found.read_placed(a, b, c, band),
    };
    match pose {
        Pose::Run { sense, at, margin } => {
            let middle = inside((a, b), at, margin, band);
            found.points.push(middle);
            Ok(Meetings {
                shared: Some(sense),
                points: vec![middle],
                beside: Box::default(),
                undecided: first_unanswered(&found.held, &found.points, band),
                took_in: Box::default(),
            })
        }
        Pose::Coincident { sense, overlap } => of_one_curve(found, (a, b), sense, overlap, band),
        Pose::Tangent(c) => {
            // A tangent pose whose root is a crossing is a touch of the
            // other's plane ([`pose`], "What the touch of a plane is"). Two
            // given in one plane pose none: neither is read against the
            // other's.
            if matches!(c.root, Root::Crossing) {
                found.holds = Holds::PlaneTouch;
            }
            root(&mut found, c);
            found.finish(a, b, None, band)
        }
        Pose::Generic(cs) => {
            for c in cs {
                root(&mut found, c);
            }
            found.finish(a, b, None, band)
        }
        Pose::Apart => found.finish(a, b, None, band),
    }
}

/// **The meetings of two spans read as one curve** ([`posed_meetings`]), from
/// what their ends met: along the run they share, or where they share none
/// at the ends alone.
///
/// # Errors
///
/// A run whose length does not decide, and [`Found::finish`]'s.
fn of_one_curve<T: geom::StoresFoot>(
    mut found: Found<T>,
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    sense: Sense,
    overlap: Option<pose::Overlap<T>>,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    // An end left undecided refuses where no run is found, and is
    // said beside one ([`Meetings::undecided`]).
    let ends = core::mem::take(&mut found.held);
    let along = |found: Found<T>| Meetings {
        shared: Some(sense),
        undecided: first_unanswered(&ends, &found.points, band),
        points: found.points,
        beside: Box::default(),
        took_in: Box::default(),
    };
    match runs_along::read((a, b), sense, overlap, &found.points, band) {
        Ok(Some((at, length))) => {
            found.points.push(inside((a, b), at, length, band));
            return Ok(along(found));
        }
        Ok(None) => {}
        Err(fault) => {
            return Err(MeetRefusal {
                shared: Some(sense),
                ..found.refused((a, b), fault, band)
            });
        }
    }
    found.held.extend(ends);
    found.finish(a, b, Some(sense), band)
}

/// **A point inside both spans by a run's `length`**, which is decided, so
/// its place is not read again. Each parameter is on its span's own turn
/// already: naming it anew could take a box as wide as the turn off it.
fn inside<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    at: Candidate<T>,
    length: geom_core::MarginDiag,
    band: Band,
) -> Meeting<T> {
    let on = |t: T, members| Hit::On {
        t,
        margin: length,
        members,
    };
    let [ma, mb] = at.members;
    let sides = (at.point, on(at.ta, ma), on(at.tb, mb));
    tangent::meeting((a, b), at.root, sides, band)
}

/// **A posed candidate read**: the pose's closest pair, its window on the
/// spans, as that pair ([`Found::read_posed`]); a slanted pair in one
/// plane, whose stretch may reach past a span, as the walk's pair is
/// ([`Found::read_pair`], [`WindowSpans`]); any other at its
/// point ([`Found::read`]).
fn posed<T: geom::StoresFoot>(
    found: &mut Found<T>,
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    c: pose::Candidate<T>,
    band: Band,
) {
    let Some(bound) = c.bound else {
        found.read(a, b, c, band);
        return;
    };
    match bound.spans {
        WindowSpans::Held => found.read_posed(a, b, c, band),
        WindowSpans::MayPass => {
            let places = (PlaceRead::of(a, c.ta, band), PlaceRead::of(b, c.tb, band));
            found.read_pair(a, b, c, places, band);
        }
    }
}

/// A meeting as a candidate: its point and its parameter on each carrier.
fn candidate<T: Decide>(a: &Span<'_, T>, b: &Span<'_, T>, m: &Meeting<T>) -> Candidate<T> {
    Candidate {
        point: m.point,
        ta: a.at(m.on_a),
        tb: b.at(m.on_b),
        bound: None,
        root: Root::Own,
        members: [m.on_a, m.on_b].map(|hit| match hit {
            Hit::On { members, .. } => members,
            Hit::End(_) => Members::Enclosed,
        }),
    }
}

/// **Where a point stands to the ring of the meetings already found**
/// (`MeetRead::Same`): nearer one than the band's escalation width
/// it cannot be decided distinct from that meeting, so it is not read
/// again (C5). Over a box the ring can be open, and that is neither
/// answer: each caller says what it does with it.
#[derive(Debug)]
enum Ring {
    /// Decided past the band of every one.
    Out,
    /// Within the escalation width of one, at every member of a box: the
    /// first such, by its place in the list. A point reading in the band's
    /// gap is within it.
    In(usize),
    /// Neither: some member may stand past the band and another within it.
    /// A decided or in-band point reading is never open, since the gap
    /// itself is within the escalation. A poisoned reading is, the side that
    /// claims nothing.
    Open(OpenDistance),
}

/// **A distance read against the band's far edge** ([`far_edge`]), the
/// escalation, short of which no two points read apart.
#[derive(Debug)]
enum FarEdge {
    /// Decided past the band, with its reading.
    Past(geom_core::Decided),
    /// Short of the edge, at every member of a box: decided within the band's
    /// zero, or in its gap. The reading, which says which.
    Short(Result<geom_core::Decided, Indeterminate>),
    /// Past it at some member, as far as the reading tells, and short of it
    /// at another. A point reading is never open but a poisoned one.
    Open(OpenDistance),
}

/// **Distances left open at the band's far edge, off the log until their
/// reader settles them**: they stand ([`Self::stands`]) where its answer or
/// refusal rests on them, and are superseded ([`Self::passed`]) where a later
/// reading answers without them.
#[must_use = "an open distance dropped stands: its reader says whether it does or is passed"]
#[derive(Debug)]
struct OpenDistance {
    first: Indeterminate,
    open: geom_core::k_stats::OpenRuns,
}

impl OpenDistance {
    /// The distances on the log, and the first.
    fn stands(self) -> Indeterminate {
        self.open.stands();
        self.first
    }

    /// The distances superseded, and `why`: what the answer rests on.
    fn passed(self, why: &'static str) {
        self.open.passed(why);
    }
}

/// **An edge of the band, asked which side of it a reading stands on**: the
/// one reading of it, for a distance ([`far_edge`]) and for the pose's
/// questions (`pose::stands`). The two record differently: a distance keeps
/// its verdict on the log, and a question's readings leave none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BandEdge {
    /// The zero's: past it is off the zero, on either side.
    Zero,
    /// The escalation: past it is definitely positive.
    Far,
}

impl BandEdge {
    /// **Whether the reading stands past the edge**, at every member of a box
    /// or at none.
    ///
    /// # Errors
    ///
    /// The reading, where some member may stand on each side, a poisoned one
    /// among them.
    fn parts(self, read: Result<geom_core::Sign, Indeterminate>) -> Result<bool, Indeterminate> {
        use geom_core::Sign;
        match (self, read) {
            (Self::Zero, Ok(sign)) => Ok(sign != Sign::Zero),
            (Self::Far, Ok(sign)) => Ok(sign == Sign::Positive),
            (Self::Zero, Err(open)) if open.may_be_zero() => Err(open),
            (Self::Zero, Err(_)) => Ok(true),
            (Self::Far, Err(open)) if open.edge_reach().above => Err(open),
            (Self::Far, Err(_)) => Ok(false),
        }
    }
}

/// **Where a distance stands to the band's far edge**, on `row`. One in the
/// gap answers [`FarEdge::Short`] and stays on the log as undecided
/// (`work/cpair/a-ring-answered-from-the-gap-leaves-its-escalation-on-the-log.md`).
fn far_edge<N: geom_core::Names, T: Decide>(
    row: N,
    distance: geom_core::Margin<T>,
    band: Band,
) -> FarEdge {
    let parts = |read: &Result<geom_core::Decided, Indeterminate>| {
        BandEdge::Far.parts(read.map(|read| read.sign))
    };
    let mut open = geom_core::k_stats::OpenRuns::default();
    let read = open.hold_where(
        || geom_core::k_stats::decide_reported(row, distance, band).map_err(N::erase),
        |read| parts(read).is_err(),
    );
    match (parts(&read), read) {
        (Err(first), _) => FarEdge::Open(OpenDistance { first, open }),
        (Ok(true), Ok(past)) => FarEdge::Past(past),
        (Ok(_), near) => FarEdge::Short(near),
    }
}

/// **Whether every value of the scalar is one number**, so that a search's place
/// is its one member's own: where it has no hull of two. A dual's is, over such
/// a value. A search runs on the value channel (`polish`'s module docs), so its
/// pair there is the one the value alone would give.
///
/// Asked of the scalar and not of a distance: over a box a distance can come to
/// one number, and its members' places still lie apart.
fn one_member<T: Decide>() -> bool {
    !geom_core::is_finite_length(T::zero().enclosure_hull(T::one()))
}

/// **Where a candidate stands**: a point read on both spans, or a polished
/// pair's two, one on each span with a gap between.
///
/// A meeting's ring holds it where it holds every point of it, at every member.
/// A pair with one point at a meeting and the other a gap away is another place
/// on the second curve, and may be all that is read of a second meeting there.
/// And a box's search ends at one place, and its member's at another as far off
/// as the gap over the sine, `members` ([`WindowBound::members`]).
#[derive(Clone, Copy, Debug)]
struct Seat<T: geom_core::Real> {
    point: Point3<T>,
    /// A polished pair's second point, and how far from the pair a member's can
    /// lie.
    pair: Option<(Point3<T>, T)>,
}

impl<T: geom_core::Real> From<Point3<T>> for Seat<T> {
    fn from(point: Point3<T>) -> Self {
        Self { point, pair: None }
    }
}

impl<T: Decide> Seat<T> {
    /// Its own farthest point's distance from the meeting `m`.
    fn own(self, m: Point3<T>) -> T {
        let own = (m - self.point).norm();
        self.pair.map_or(own, |(q, _)| own.max((m - q).norm()))
    }

    /// The ring's reading of `distance` from a meeting, against the band's far
    /// edge.
    fn near(distance: T, band: Band) -> FarEdge {
        far_edge(MeetRead::Same, geom_core::Margin::of(distance), band)
    }

    /// **How far every member's lies from the meeting `m`**, as much nearer than
    /// its own as farther: `None` where its own says it. **A point scalar is its
    /// own one member** ([`one_member`]), whose pair this is, however far off the
    /// curves' free crossing lies: past an end that the pair is held at, it is no
    /// pair of the spans.
    fn members(self, m: Point3<T>, band: Band) -> Option<FarEdge> {
        let (_, members) = self.pair.filter(|_| !one_member::<T>())?;
        let own = self.own(m);
        let every = (own - members).enclosure_hull(own + members);
        Some(Self::near(every, band))
    }

    /// It and every member's, against the ring of the meeting `m`.
    fn against(self, m: Point3<T>, band: Band) -> FarEdge {
        self.members(m, band)
            .unwrap_or_else(|| Self::near(self.own(m), band))
    }
}

/// [`Ring`] about the meetings at `found`: in it, short of the far edge
/// ([`far_edge`]) from one at every point of `seat`. A distance left open is no
/// part of the answer where a later one puts the seat in a ring, so its record
/// waits for the rest.
fn ring<T: Decide>(
    found: impl IntoIterator<Item = Point3<T>>,
    seat: impl Into<Seat<T>>,
    band: Band,
) -> Ring {
    let seat = seat.into();
    ring_by(found, |m| seat.against(m, band))
}

/// [`ring`], each meeting's distance as `read` reads it.
fn ring_by<T: Decide>(
    found: impl IntoIterator<Item = Point3<T>>,
    read: impl Fn(Point3<T>) -> FarEdge,
) -> Ring {
    let (ring, past) = ring_past(found, read);
    if let Some(open) = past {
        open.passed("a later meeting's ring holds the point");
    }
    ring
}

/// [`ring_by`], and beside a ring that holds the point the distances left open
/// to the meetings before it.
fn ring_past<T: Decide>(
    found: impl IntoIterator<Item = Point3<T>>,
    read: impl Fn(Point3<T>) -> FarEdge,
) -> (Ring, Option<OpenDistance>) {
    let mut open: Option<OpenDistance> = None;
    for (at, m) in found.into_iter().enumerate() {
        match (read(m), &mut open) {
            (FarEdge::Past(_), _) => {}
            (FarEdge::Open(more), Some(open)) => open.open.append(more.open),
            (FarEdge::Open(first), None) => open = Some(first),
            (FarEdge::Short(_), _) => {
                return (Ring::In(at), open);
            }
        }
    }
    (open.map_or(Ring::Out, Ring::Open), None)
}

/// **Whether a point is ringed by a found meeting** ([`ringed_by`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ringed {
    /// Past the band of every one, at every member.
    Out,
    /// In the ring of one, at every member.
    In,
    /// Neither: some member's point may stand past every meeting found. A caller
    /// that says so to nobody leaves the distances on the record as the one trace
    /// of it.
    Open,
}

/// **Whether `point` is ringed by a meeting at `found`** ([`Ring`]). An open
/// ring's distances stand on the record, which answers it as a closed one, and
/// [`Ringed::Open`] says so
/// (`work/cpair/two-circles-boxed-from-a-tangent-to-a-crossing-read-one-meeting-with-the-ring-undecided.md`).
pub(crate) fn ringed_by<T: Decide>(
    found: impl IntoIterator<Item = Point3<T>>,
    point: Point3<T>,
    band: Band,
) -> Ringed {
    let mut left_open = false;
    // `ask`, since the meetings are used up as they are read.
    let read = geom_core::k_stats::ask(
        MeetRead::Ringed,
        || {
            Ok::<_, core::convert::Infallible>(geom_core::k_stats::Answered::<bool, ()>::bare(
                match ring(found, point, band) {
                    Ring::Out => false,
                    Ring::In(_) => true,
                    // Its distances stand beside the answer. A reader that
                    // supersedes this record owes them another ([`Ringed`]).
                    Ring::Open(open) => {
                        let _ = open.stands();
                        left_open = true;
                        true
                    }
                },
            ))
        },
        |never| match *never {},
    );
    match read {
        Ok(_) if left_open => Ringed::Open,
        Ok(ringed) if ringed.answer => Ringed::In,
        Ok(_) => Ringed::Out,
        Err(never) => match never {},
    }
}

/// The points of `found`.
fn points_of<T: geom_core::Real>(found: &[Meeting<T>]) -> impl Iterator<Item = Point3<T>> + '_ {
    found.iter().map(|m| m.point)
}

/// The first refusal of `held` that no meeting of `points` answers for: one
/// that no meeting's ring holds ([`Seat`]), or one left open, which stands.
///
/// **A box's refusal is answered by its own pair's place, and said open where a
/// member's can lie past the ring** ([`Seat::members`]). A refusal on a meter has
/// no reading of its own on the log, so the box would answer in silence what that
/// member refuses.
fn first_unanswered<T: Decide>(
    held: &[(Seat<T>, MeetFault)],
    points: &[Meeting<T>],
    band: Band,
) -> Option<MeetFault> {
    let answers = |seat: &Seat<T>| {
        let own = |m| Seat::near(seat.own(m), band);
        match ring_by(points_of(points), own) {
            Ring::Out => false,
            Ring::Open(open) => {
                open.stands();
                false
            }
            Ring::In(at) => {
                let members = geom_core::k_stats::step(
                    "its own reading is on the record, and one left open is held apart",
                    || seat.members(points[at].point, band),
                    |_| true,
                );
                if let Some(FarEdge::Open(member)) = members {
                    member.stands();
                }
                true
            }
        }
    };
    held.iter()
        .find(|(seat, _)| !answers(seat))
        .map(|&(_, fault)| fault)
}

/// **Whether a pair read as one curve shares a run of positive length**: a
/// meeting among `points` lies inside both spans, by its place against all
/// four ends or by the run's own length ([`Pose::Run`]).
fn a_run<T: geom_core::Real>(shared: Option<Sense>, points: &[Meeting<T>]) -> bool {
    shared.is_some() && points.iter().any(Meeting::inside_both)
}

impl<T: geom_core::Real> Meetings<T> {
    /// The answer of two spans that have no meeting.
    #[must_use]
    pub fn none() -> Self {
        Self {
            shared: None,
            points: Vec::new(),
            beside: Box::default(),
            undecided: None,
            took_in: Box::default(),
        }
    }

    /// Whether the spans are one curve, with what they meet at beside it.
    #[must_use]
    pub fn as_one(&self) -> AsOne<'_, T> {
        AsOne::of(self.shared, &self.beside)
    }

    /// **Every meeting at a point**: [`Self::points`], and those beside a
    /// shared run after them.
    pub fn every(&self) -> impl Iterator<Item = &Meeting<T>> {
        self.points.iter().chain(&self.beside)
    }

    /// **Whether the spans share a run of positive length**: they are read
    /// as one curve, and a meeting lies inside both. Spans of one curve that
    /// share only points (the rest of a rim's circle) meet at ends alone.
    ///
    /// Where this is false nothing is beside a run, and [`Self::points`] are
    /// all. Where it is true they are not: a reader that goes on past it reads
    /// [`Self::as_one`].
    #[must_use]
    pub fn shares_a_run(&self) -> bool {
        a_run(self.shared, &self.points)
    }

    /// **Whether the spans have a point in common**, as far as is decided: an
    /// end left open beside a run ([`Self::undecided`]) can be another. That
    /// they are one curve does not say so ([`Self::as_one`]): two arcs of one
    /// circle can stand apart. A run has a point of it listed.
    #[must_use]
    pub fn meets(&self) -> bool {
        !self.points.is_empty() || !self.beside.is_empty()
    }
}

/// A meeting's two sides: where its point sits on each span.
type Sides<T> = (Hit<T>, Hit<T>);

/// A point read on both spans: a meeting's two sides, `None` off either,
/// or the first refusal.
type Both<T> = Result<Option<Sides<T>>, geom::CarrierRefusal>;

/// A meeting's two sides, a member's as much as `more` farther from each.
fn sides_reaching<T>(sides: Option<Sides<T>>, more: [Members; 2]) -> Option<Sides<T>> {
    sides.map(|(on_a, on_b)| (on_a.reaching(more[0]), on_b.reaching(more[1])))
}

/// Two point-on-span readings as one [`Both`].
fn both<T>(
    on_a: Result<Option<Hit<T>>, geom::CarrierRefusal>,
    on_b: Result<Option<Hit<T>>, geom::CarrierRefusal>,
) -> Both<T> {
    match (on_a, on_b) {
        (Ok(None), _) | (_, Ok(None)) => Ok(None),
        (Ok(Some(on_a)), Ok(Some(on_b))) => Ok(Some((on_a, on_b))),
        (Err(diag), _) | (_, Err(diag)) => Err(diag),
    }
}

/// **A parameter's place on its span, read once**, at the walk's stop
/// (`walk::at_end`) and at the pose's polished pair
/// ([`Found::read_posed`]): the place [`Span::place_param`] reads, and the
/// record of reading it, held apart until the pair read knows whether its
/// outcome rests on it ([`pair_both`]).
pub(super) struct PlaceRead {
    pub(super) place: Result<Place, Indeterminate>,
    pub(super) open: geom_core::k_stats::OpenRuns,
}

impl PlaceRead {
    /// `u`'s place on `span`, read with its record held apart.
    pub(super) fn of<T: Decide>(span: &Span<'_, T>, u: T, band: Band) -> Self {
        let mut open = geom_core::k_stats::OpenRuns::default();
        let place = open.hold(|| span.place_param(u, band));
        Self { place, open }
    }
}

/// **A parameter on each span, read as a pair**: the point each names on its
/// own carrier, both evaluated here. A candidate's one `point` is on
/// whichever carrier its arm had in hand, so a gap read from it can be a
/// point's distance from itself; a pair's is always the distance between
/// its two places. It stands at the first span's.
#[derive(Clone, Copy)]
struct Pair<T: geom_core::Real> {
    on_a: Point3<T>,
    on_b: Point3<T>,
    ta: T,
    tb: T,
}

impl<T: Decide> Pair<T> {
    fn of(a: &Span<'_, T>, b: &Span<'_, T>, (ta, tb): (T, T)) -> Self {
        let (on_a, on_b) = (a.carrier().eval(ta), b.carrier().eval(tb));
        Self { on_a, on_b, ta, tb }
    }

    /// Where it stands, by both its points, and by how far from it a member's
    /// pair can lie.
    fn seat(&self, members: T) -> Seat<T> {
        Seat {
            point: self.on_a,
            pair: Some((self.on_b, members)),
        }
    }

    /// The distance between the two places, against the band.
    fn gap(&self, band: Band) -> Result<geom_core::Decided, Escalation<MeetRead>> {
        let gap = geom_core::Margin::norm3(self.on_b - self.on_a);
        geom_core::k_stats::decide_reported(MeetRead::PairGap, gap, band)
    }
}

/// A decided gap at a polished pair, handed from the pair read to the
/// window it composes with ([`window_off`]), which reads no gap again.
type GapRead = Result<geom_core::Decided, Indeterminate>;

/// **How [`Found::read_with`] reads a polished pair on both spans**, with
/// each parameter's place read once.
enum CandidateRead {
    /// As the pair `(c.ta, c.tb)` ([`Found::read_pair`], [`pair_both`]),
    /// boxed: two place records are much larger than a point.
    Pair(Box<(PlaceRead, PlaceRead)>),
    /// As the pose's closest pair, its polish held to the spans
    /// ([`Found::read_posed`]): [`Self::Pair`], with a window that holds
    /// no pair past either span, so nothing is read past one.
    Posed(Box<(PlaceRead, PlaceRead)>),
}

impl CandidateRead {
    /// A pair's place records superseded, where the candidate reads
    /// nothing, and `why` it does not: their verdicts and samples stay in the
    /// log as superseded, no escalation of theirs left that no answer rests on.
    fn passed(self, why: &'static str) {
        let (Self::Pair(places) | Self::Posed(places)) = self;
        let (on_a, on_b) = *places;
        on_a.open.passed(why);
        on_b.open.passed(why);
    }
}

/// **A pair read on both spans**: the gap between its two points
/// ([`Pair::gap`], `MeetRead::PairGap`), and each parameter's place on its span,
/// read once at the stop (`places`, [`PlaceRead`]). A gap in the band is
/// a meeting, its side on each span the parameter's place: inside, on the
/// turn about the span's middle with the gap's margin, or at an end; a
/// parameter past its span is off it. A gap decided positive is no meeting
/// at the pair. The places' records are spliced where the outcome rests on
/// them (a gap in the band) and superseded where it does not, so no
/// escalation of theirs is left that the answer does not rest on. No foot
/// is read: the parameters are the pair's own. The decided gap is
/// returned with the reading, for the window to compose with.
fn pair_both<T: Decide>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    pair: &Pair<T>,
    (on_a, on_b): (PlaceRead, PlaceRead),
    band: Band,
) -> (Both<T>, GapRead) {
    pair_with(a, b, (pair.ta, pair.tb), (on_a, on_b), pair.gap(band))
}

/// [`pair_both`] of the two parameters, their `gap` read by the caller.
fn pair_with<T: Decide>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    (ta, tb): (T, T),
    (on_a, on_b): (PlaceRead, PlaceRead),
    gap: Result<geom_core::Decided, Escalation<MeetRead>>,
) -> (Both<T>, GapRead) {
    let Ok(geom_core::Decided {
        sign: geom_core::Sign::Zero,
        margin,
        ..
    }) = gap
    else {
        let why = "the gap is no zero, so the pair is no meeting wherever it lies";
        on_a.open.passed(why);
        on_b.open.passed(why);
        let read = match gap {
            Ok(_) => Ok(None),
            Err(diag) => Err(diag.erased().into()),
        };
        return (read, gap.map_err(Escalation::erased));
    };
    on_a.open.stands();
    on_b.open.stands();
    let side = |span: &Span<'_, T>, t: T, place: Result<Place, Indeterminate>| {
        Ok(match place? {
            Place::Inside => Some(Hit::On {
                t: span.turn_about_middle(t),
                margin,
                members: Members::Enclosed,
            }),
            Place::End(which) => Some(Hit::End(which)),
            Place::Past => None,
        })
    };
    (
        both(side(a, ta, on_a.place), side(b, tb, on_b.place)),
        gap.map_err(Escalation::erased),
    )
}

/// **The crossing of two lines read from one of them**: its point there and that
/// point's foot on the `other` ([`pose::crossing_on_the_first`]), by each one's
/// place on its span and by how far the point stands off the other line. From
/// either line the three are read in the pair's order, so the record does not
/// say which it was.
///
/// Two edges come closest at the crossing where it lies on both, and at an end
/// of one otherwise, and each end is a candidate of its own. So past an end of
/// either edge, or past the band, it is no meeting.
///
/// The distance is read to the line and not between the two places: they are one
/// place, so the two are one number, and over a box the foot is wider than the
/// distance.
fn crossing_from<T: Decide>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    (c, other): (Candidate<T>, &Span<'_, T>),
    band: Band,
) -> Result<Option<Sides<T>>, MeetFault> {
    let line = pose::line_of(other.carrier())?;
    let places = (PlaceRead::of(a, c.ta, band), PlaceRead::of(b, c.tb, band));
    if off_a_span(&places) {
        places.0.open.stands();
        places.1.open.stands();
        return Ok(None);
    }
    let gap = geom_core::Margin::of(line.distance(c.point));
    let gap = geom_core::k_stats::decide_reported(MeetRead::PairGap, gap, band);
    pair_with(a, b, (c.ta, c.tb), places, gap)
        .0
        .map_err(MeetFault::from)
}

/// Whether a place is decided past an end of its span.
fn off_a_span((on_a, on_b): &(PlaceRead, PlaceRead)) -> bool {
    [on_a, on_b].map(|p| p.place).contains(&Ok(Place::Past))
}

/// **The meetings a reader has found, and the refusals it holds**, read
/// candidate by candidate under C5's stretch rule.
///
/// **Two readings here join a place to a meeting found.** [`Self::ring`] asks
/// of a point whether the band can tell it from the meeting's, as it is read.
/// [`joined_to_ends`] asks once all are found, of two that both were, whether
/// one end's run holds both. [`Self::placed`] joins nothing: it asks of one
/// meeting whether another reading of it could have named a place past the
/// band from it.
#[derive(Clone)]
struct Found<T: geom_core::Real> {
    points: Vec<Meeting<T>>,
    held: Vec<(Seat<T>, MeetFault)>,
    /// A polished pair that is not shown to stand for what its pieces hold
    /// (`walk`'s `strayed`): no ring answers it, so the pair of spans refuses.
    strayed: Option<MeetFault>,
    /// Which of the meetings are held to their places.
    holds: Holds,
}

/// **Which meetings are held to their places** ([`Found::placed`]), by what
/// read them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holds {
    /// A closed form's: none here. A coplanar touch was held as it was posed
    /// (`pose`, "A touch's spread"), and a crossing is one point. A slanted
    /// pair's meeting at no proved angle is not held, nor one that stands for
    /// two crossings ([`Found::stands_for`])
    /// (`work/onecopy/a-slanted-pairs-meeting-at-no-proved-angle-is-not-held.md`).
    Posed,
    /// The walk's: each at no proved angle ([`MeetingKind::Undecided`]),
    /// which may be any point of a touch's arc.
    Undecided,
    /// A touch of the other's plane: a polished pair at an angle that can be
    /// shallow, though the curves cross.
    PlaneTouch,
}

impl<T: geom_core::Real> Default for Found<T> {
    fn default() -> Self {
        Self {
            points: Vec::new(),
            held: Vec::new(),
            strayed: None,
            holds: Holds::Posed,
        }
    }
}

impl<T: Decide> Found<T> {
    /// **`c` read on both spans at its own point**, unless it is ringed:
    /// a candidate whose point speaks for itself (a witness, an exact root),
    /// read by [`Span::contact`] on each span. A candidate
    /// with a window is a polished pair, read as that pair
    /// ([`Self::read_pair`], [`Self::read_posed`]); handed here it is a
    /// desync, held at its point.
    fn read(&mut self, a: &Span<'_, T>, b: &Span<'_, T>, c: Candidate<T>, band: Band)
    where
        T: geom::StoresFoot,
    {
        if c.bound.is_some() {
            self.held.push((c.point.into(), MeetFault::Desync));
            return;
        }
        self.offer(
            (a, b),
            (c.point, c.root),
            || {
                let read = both(
                    a.contact(c.point, c.ta, band).map_err(|r| r.refused()),
                    b.contact(c.point, c.tb, band).map_err(|r| r.refused()),
                );
                // Each foot is searched again here, and says its own.
                read.map(|sides| sides_reaching(sides, [c.spread(); 2]))
            },
            band,
        );
    }

    /// **An end of one span read on the other**, unless it is ringed. On its
    /// own span it is that end, with no distance read ([`Span::own_end`]),
    /// and which end is asked only where the other span holds it: off that
    /// one it is no meeting to name.
    fn read_end(
        &mut self,
        a: &Span<'_, T>,
        b: &Span<'_, T>,
        &pose::EndCandidate { of_second, end, at }: &pose::EndCandidate<T>,
        band: Band,
    ) where
        T: geom::StoresFoot,
    {
        let (own, other, near) = if of_second {
            (b, a, at.ta)
        } else {
            (a, b, at.tb)
        };
        let read = || {
            let on_other = other.contact(at.point, near, band);
            on_other.map_err(|r| r.refused()).map(|on_other| {
                on_other.map(|on_other| match (own.own_end(end, band), of_second) {
                    (on_own, true) => (on_other, on_own),
                    (on_own, false) => (on_own, on_other),
                })
            })
        };
        self.offer((a, b), (at.point, at.root), read, band);
    }

    /// **A root of two curves given in one plane, settled by its place on
    /// each span** ([`plane`]; C5, "Two curves"): `c.ta` on `a` and `c.tb`
    /// on `b` ([`Span::place_param`]), with no foot searched again.
    ///
    /// It is read as that pair ([`pair_both`]), and the gap between its two
    /// places, which a meeting reports ([`Hit::On`]), also backs the arm's
    /// root: in the band's gap it escalates, and past the band the root is
    /// no point of both curves, which refuses and is never read as no
    /// meeting. A place decided off a span needs no gap.
    fn read_placed(&mut self, a: &Span<'_, T>, b: &Span<'_, T>, c: Candidate<T>, band: Band)
    where
        T: geom::StoresFoot,
    {
        // The gap is between the places a meeting reports, on each span's
        // own turn: moving a parameter by a turn rounds, at a carrier's size.
        // A place against the ends is the arm's own parameter's, whose turn
        // is read there ([`Span::turn_about_middle`]).
        let pair = Pair::of(a, b, (a.turn_about_middle(c.ta), b.turn_about_middle(c.tb)));
        let read = || {
            let places = (PlaceRead::of(a, c.ta, band), PlaceRead::of(b, c.tb, band));
            if off_a_span(&places) {
                places.0.open.stands();
                places.1.open.stands();
                return Ok(None);
            }
            match pair_both(a, b, &pair, places, band) {
                (Ok(None), _) => Err(MeetFault::Unsettled(Unsettled::Meter {
                    row: MeetRead::PairGap.erased(),
                })),
                (read, _) => read
                    .map(|sides| sides_reaching(sides, c.members))
                    .map_err(MeetFault::from),
            }
        };
        self.offer((a, b), (pair.on_a, c.root), read, band);
    }

    /// **The crossing of two lines read on both spans**, `c` its point on the
    /// first ([`crossing_from`]). Where that leaves something open, the point on
    /// the second is read the same way, and an answer of either speaks for the
    /// pair: each is the closest pair of the lines at every member of a box, one
    /// of them placed more narrowly than the other.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: one crossing read from either of its two lines; the record of the one that answers is kept, and what the other left open is of the same crossing"
    )]
    fn read_crossing(&mut self, a: &Span<'_, T>, b: &Span<'_, T>, c: Candidate<T>, band: Band)
    where
        T: geom::StoresFoot,
    {
        let from = |c: Candidate<T>, other: &Span<'_, T>| {
            geom_core::k_stats::detached(|| crossing_from((a, b), (c, other), band))
        };
        let (mut read, mut record) = from(c, b);
        let mut point = c.point;
        if read.is_err()
            && let Ok(own) = pose::crossing_on_the_first(b, a)
        {
            let (ta, tb) = (own.tb, own.ta);
            let (second, other) = from(Candidate { ta, tb, ..own }, a);
            if second.is_ok() {
                (read, point, record) = (second, own.point, other);
            }
        }
        let read = || {
            geom_core::k_stats::splice(record);
            read
        };
        self.offer((a, b), (point, c.root), read, band);
    }

    /// **A polished pair read as that pair** (the curve-pair rule in
    /// `crates/geom-brep/README.md`): `c` names a parameter on each span,
    /// `c.ta` on `a` and `c.tb` on `b` ([`Pair`]), and is
    /// read by [`pair_both`], with no foot, under its window: no meeting
    /// where its floor reads past the band (`EdgePairPose::Closest`);
    /// otherwise a gap in the band is a meeting, and an Off prunes only
    /// where the window's run lies past a span ([`Span::past_by`], by the
    /// reach and the run arm). Any other Off is a straddle of the floor
    /// and the gap at the pair (`MeetRead::Window`), and escalates.
    fn read_pair(
        &mut self,
        a: &Span<'_, T>,
        b: &Span<'_, T>,
        c: Candidate<T>,
        places: (PlaceRead, PlaceRead),
        band: Band,
    ) where
        T: geom::StoresFoot,
    {
        self.read_with(a, b, c, CandidateRead::Pair(Box::new(places)), band);
    }

    /// **The pose's closest pair read as that pair** (`pose`'s module
    /// docs, "Held to the spans"): [`Self::read_pair`], each parameter's
    /// place read once here, where the polish held it to its span. Its
    /// window holds no pair past either span, so an Off is not read past
    /// one ([`Span::past_by`]): it is no meeting where the floor clears,
    /// and otherwise escalates.
    ///
    /// **No end snap**, unlike the walk's stop (`walk::at_end`). A pair
    /// the span stops is clamped exactly to the end, so the hold, the
    /// one-sided window and the place all read that end. A pair within
    /// rounding of an end but not clamped to it reads two-sided, a window
    /// bounding the larger set, and the side it is reported at is its
    /// place's, whichever end that names. The walk snaps because its
    /// pieces' polish lands within rounding of a joint it must read as
    /// held.
    fn read_posed(&mut self, a: &Span<'_, T>, b: &Span<'_, T>, c: Candidate<T>, band: Band)
    where
        T: geom::StoresFoot,
    {
        let places = (PlaceRead::of(a, c.ta, band), PlaceRead::of(b, c.tb, band));
        self.read_with(a, b, c, CandidateRead::Posed(Box::new(places)), band);
    }

    /// [`Self::read_pair`] and [`Self::read_posed`]'s one composition: the
    /// pair read on both spans ([`pair_both`]), which also hands the gap
    /// it decided to the window, which composes with it and does not read
    /// it again.
    /// A ringed candidate, and one whose floor reads past the band, reads
    /// nothing; a pair's place records are then superseded, since no
    /// answer rests on them (a ring and a floor read the pair's own point,
    /// which the snap they steered placed).
    fn read_with(
        &mut self,
        a: &Span<'_, T>,
        b: &Span<'_, T>,
        c: Candidate<T>,
        how: CandidateRead,
        band: Band,
    ) where
        T: geom::StoresFoot,
    {
        let posed = matches!(how, CandidateRead::Posed(_));
        let pair = Pair::of(a, b, (c.ta, c.tb));
        let on_both = |how: CandidateRead| -> (Both<T>, GapRead) {
            let (CandidateRead::Pair(places) | CandidateRead::Posed(places)) = how;
            pair_both(a, b, &pair, *places, band)
        };
        let held = |sides| sides_reaching(sides, c.members);
        // With no window there is no bound on where a member's pair lies: such a
        // pair is asked about by its first point.
        let seat = (c.bound.as_ref()).map_or_else(|| pair.on_a.into(), |b| pair.seat(b.members));
        let open = match self.ring(seat, c.root, band) {
            Ring::Out => None,
            Ring::Open(open) => Some(open),
            Ring::In(at) => {
                how.passed("a found meeting's ring holds the pair");
                self.stands_for(at, c.root);
                return;
            }
        };
        let Some(bound) = c.bound else {
            let read = on_both(how).0.map(held).map_err(MeetFault::from);
            self.keep((a, b), (seat, c.root), (open, read), band);
            return;
        };
        // Its zero and its negative sign are one answer, that the window may
        // hold a meeting, so no proof of a zero is asked. An undecided floor
        // is asked in full: a refusal quotes it ([`window_off`]).
        let floor = geom_core::k_stats::decide_reported(
            EdgePairPose::Closest,
            geom_core::Margin::of(bound.floor).zero_as_read(),
            band,
        );
        if matches!(
            floor,
            Ok(geom_core::Decided {
                sign: geom_core::Sign::Positive,
                ..
            })
        ) {
            let why = "the window's floor is past the band, so it holds no meeting";
            how.passed(why);
            if let Some(open) = open {
                self.passes(open, c.root, why);
            }
            return;
        }
        let read = match on_both(how) {
            (Ok(None), gap) => window_off(
                a,
                b,
                &pair,
                bound,
                (floor.map_err(Escalation::erased), gap),
                posed,
                band,
            ),
            (read, _) => read.map(held).map_err(MeetFault::from),
        };
        self.keep((a, b), (seat, c.root), (open, read), band);
    }

    /// Where `seat`, a candidate of `root`, stands to the ring of the
    /// meetings found. In one's ring past a distance left open to an earlier
    /// one, it stands for that one at some member ([`Self::passes`]).
    fn ring(&self, seat: impl Into<Seat<T>>, root: Root<T>, band: Band) -> Ring {
        let seat = seat.into();
        let (ring, past) = ring_past(points_of(&self.points), |m| seat.against(m, band));
        if let Some(open) = past {
            self.passes(open, root, "a later meeting's ring holds the point");
        }
        ring
    }

    /// **A ring left `open` that the list of meetings does not turn on**, as
    /// `why` says of the candidate of `root`. What a found crossing is said to be
    /// can turn on it still: at a member in its ring a second crossing makes it
    /// none ([`Self::stands_for`]). So there it stands, and otherwise it is
    /// passed.
    fn passes(&self, open: OpenDistance, root: Root<T>, why: &'static str) {
        let crossing = |m: &Meeting<T>| matches!(m.kind, MeetingKind::Crossing);
        if matches!(root, Root::Crossing) && self.points.iter().any(crossing) {
            open.stands();
        } else {
            open.passed(why);
        }
    }

    /// **The found meeting `at` stands for a candidate of `root` in its
    /// ring too.** Where both are crossings the curves pass each other
    /// twice within the band, which one meeting cannot say: it is no
    /// crossing and no touch ([`MeetingKind::Undecided`]).
    fn stands_for(&mut self, at: usize, root: Root<T>) {
        if let (Root::Crossing, Some(found)) = (root, self.points.get_mut(at))
            && matches!(found.kind, MeetingKind::Crossing)
        {
            found.kind = MeetingKind::Undecided;
        }
    }

    /// **`point` read on both spans by `read`**, unless it is a meeting
    /// already found ([`Self::ring`]): a meeting with the tangents of what
    /// `root` says it solves ([`tangent`]).
    fn offer<E: Into<MeetFault>>(
        &mut self,
        (a, b): (&Span<'_, T>, &Span<'_, T>),
        (point, root): (Point3<T>, Root<T>),
        read: impl FnOnce() -> Result<Option<Sides<T>>, E>,
        band: Band,
    ) where
        T: geom::StoresFoot,
    {
        match self.ring(point, root, band) {
            Ring::In(at) => self.stands_for(at, root),
            Ring::Out => {
                let read = read().map_err(Into::into);
                self.keep((a, b), (point.into(), root), (None, read), band);
            }
            Ring::Open(open) => {
                let read = read().map_err(Into::into);
                self.keep((a, b), (point.into(), root), (Some(open), read), band);
            }
        }
    }

    /// `seat`, in no found meeting's ring, kept as it was `read`. Where its
    /// ring is `open`, read on both spans it is held as undecided: it is a
    /// found meeting at one member and may be another at the next. One decided
    /// off a span is no meeting at any, so its ring is passed.
    fn keep(
        &mut self,
        (a, b): (&Span<'_, T>, &Span<'_, T>),
        (seat, root): (Seat<T>, Root<T>),
        (open, read): (Option<OpenDistance>, Result<Option<Sides<T>>, MeetFault>),
        band: Band,
    ) where
        T: geom::StoresFoot,
    {
        match (read, open) {
            (Ok(None), None) => {}
            (Ok(None), Some(open)) => {
                self.passes(open, root, "the point is off a span, so no meeting");
            }
            (Ok(Some((on_a, on_b))), None) => {
                let at = (seat.point, on_a, on_b);
                self.points.push(tangent::meeting((a, b), root, at, band));
            }
            (Ok(Some(_)), Some(open)) => {
                self.held.push((seat, MeetFault::Escalated(open.stands())));
            }
            (Err(why), None) => self.held.push((seat, why)),
            (Err(why), Some(open)) => {
                open.stands();
                self.held.push((seat, why));
            }
        }
    }

    /// **The meetings of `points` whose place is held**, and the first
    /// refusal of the others' ([`walk::placed`]). The one hold, which every
    /// way out of [`meet`] passes, of the meetings `holds` names. One not
    /// held is there all the same ([`MeetRefusal::unplaced`]).
    fn placed(
        (a, b): (&Span<'_, T>, &Span<'_, T>),
        holds: Holds,
        points: Vec<Meeting<T>>,
        band: Band,
    ) -> (Vec<Meeting<T>>, Option<MeetFault>) {
        let mut off = None;
        let held = points
            .into_iter()
            .filter(|m| {
                match holds {
                    Holds::Posed => return true,
                    Holds::Undecided if !matches!(m.kind, MeetingKind::Undecided) => return true,
                    Holds::Undecided | Holds::PlaneTouch => {}
                }
                match walk::placed((a, b), m, band) {
                    Ok(()) => true,
                    Err(fault) => {
                        off = off.or(Some(fault));
                        false
                    }
                }
            })
            .collect();
        (held, off)
    }

    /// `fault`, with the meetings found before it ([`Self::placed`]): a
    /// refusal that no meeting's reading reached.
    fn refused(
        self,
        spans: (&Span<'_, T>, &Span<'_, T>),
        fault: MeetFault,
        band: Band,
    ) -> MeetRefusal<T> {
        let (found, off) = Self::placed(spans, self.holds, self.points, band);
        MeetRefusal {
            fault,
            found,
            unplaced: off.is_some(),
            shared: None,
            beside: Box::default(),
        }
    }

    /// **The answer**: a refusal held at a point in no meeting's ring, or
    /// in one left open, refuses, carrying the meetings; and, but along a
    /// shared run, two meetings in one stretch escalate (`stretches`); and
    /// a meeting whose place is not held refuses ([`Self::placed`]). An end
    /// left undecided beside a run is not held here: [`posed_meetings`]
    /// says it on the answer.
    ///
    /// Two lines and two conics are read by the length of their overlap
    /// ([`Pose::Run`], [`runs_along`]).
    ///
    /// **On one spline the meetings are what reads a short overlap** (C5), by
    /// that one stretch's rule. No longer than the escalation, its two ends are
    /// one meeting. Where its middle reads inside both spans, which takes about
    /// twice that, it is a run. Between, it is two meetings, the point halfway
    /// in the gap of both. A touch's point can stand up to the zero from the
    /// overlap's end, so about each edge one order of the spans can refuse where
    /// the other answers. And no one meeting stands for two ends apart
    /// (`one_meeting_holds_one_end`).
    fn finish(
        self,
        a: &Span<'_, T>,
        b: &Span<'_, T>,
        shared: Option<Sense>,
        band: Band,
    ) -> Result<Meetings<T>, MeetRefusal<T>>
    where
        T: geom::StoresFoot,
    {
        let Self {
            points: all,
            held,
            strayed,
            holds,
        } = self;
        // Of one meeting nothing is joined and nothing parted, so where it
        // stands is not asked.
        let several = all.len() > 1;
        let on = if several {
            stands_on((a, b), &all)
        } else {
            Vec::new()
        };
        let on_b: Vec<_> = on.iter().map(|&[a, b]| [b, a]).collect();
        let of = if shared.is_none() && several {
            joined_to_ends((a, &on), (b, &on_b), band)
        } else {
            (0..all.len()).collect()
        };
        let stands = all.iter().zip(&of).enumerate();
        let points: Vec<_> = stands
            .filter(|&(k, (_, &of))| k == of)
            .map(|(_, (m, _))| *m)
            .collect();
        let nth = |one: usize| {
            of[..one]
                .iter()
                .zip(0..)
                .filter(|&(&of, k)| k == of)
                .count()
        };
        let took_in = all.iter().zip(&of).enumerate();
        let took_in = took_in
            .filter(|&(k, (_, &of))| k != of)
            .map(|(_, (m, &of))| (nth(of), *m))
            .collect();
        let fault = match first_unanswered(&held, &points, band) {
            Some(fault) => Some(fault),
            None if a_run(shared, &points) => None,
            None => shared
                .map_or(Ok(()), |_| one_meeting_holds_one_end(a, b, &points, band))
                .and_then(|()| {
                    if !several {
                        return Ok(());
                    }
                    stretches((a, &on), b, (&all, &of), band)?;
                    stretches((b, &on_b), a, (&all, &of), band)
                })
                .err(),
        };
        let (points, off) = Self::placed((a, b), holds, points, band);
        match fault.or(off).or(strayed) {
            None => Ok(Meetings {
                shared,
                points,
                beside: Box::default(),
                undecided: None,
                took_in,
            }),
            Some(fault) => Err(MeetRefusal {
                fault,
                found: points,
                unplaced: off.is_some(),
                shared,
                beside: Box::default(),
            }),
        }
    }
}

/// **A polished pair read off a span** ([`Found::read_pair`],
/// [`Found::read_posed`]): no meeting where the window's run lies past
/// either span ([`Span::past_by`], by the reach and the run arm; the
/// walk's pair alone, `posed` false); otherwise the escalation, the
/// straddle of the floor against the gap the pair read decided where both
/// decide, and else whichever reading did not. Where every reading
/// decided and none cleared, the gap at the pair reads zero while a
/// parameter's place read it past its span and no end read near: the two
/// readings disagree at rounding, and that refuses typed,
/// `Meter { row }` with `MeetRead::WindowContact`.
fn window_off<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    pair: &Pair<T>,
    bound: pose::WindowBound<T>,
    (floor, gap): (Result<geom_core::Decided, Indeterminate>, GapRead),
    posed: bool,
    band: Band,
) -> Result<Option<Sides<T>>, MeetFault> {
    // The pose's pair is held to the spans, and so is its window: no
    // pair of it lies past either span, and nothing is read past one.
    let sides = if posed {
        [PastBy::Not, PastBy::Not]
    } else {
        // The run arm's premise (`walk`'s module docs, "The reach and the
        // run, past a span"): the polished pair is itself a pair of the
        // run, its gap in the zero band, read on the gap the pair read
        // decided.
        let in_run = gap.is_ok_and(|g| g.sign == geom_core::Sign::Zero);
        let (run_a, run_b) = (
            in_run.then(|| (b.carrier(), bound.bend)),
            in_run.then(|| (a.carrier(), bound.bend)),
        );
        [
            a.past_by(pair.on_a, pair.ta, (bound.reach, run_a), band),
            b.past_by(pair.on_b, pair.tb, (bound.reach, run_b), band),
        ]
    };
    if sides.contains(&PastBy::Clear) {
        return Ok(None);
    }
    let near = sides.iter().find_map(|side| match side {
        PastBy::Near(diag) => Some(*diag),
        PastBy::Not | PastBy::Clear => None,
    });
    Err(MeetFault::Escalated(match (floor, gap, near) {
        (Ok(lower), Ok(upper), _) if upper.sign == geom_core::Sign::Positive => {
            geom_core::k_stats::straddle(MeetRead::Window, lower, upper, band).erased()
        }
        (_, _, Some(diag)) | (Err(diag), _, None) | (Ok(_), Err(diag), None) => diag,
        (Ok(_), Ok(_), None) => {
            return Err(MeetFault::Unsettled(Unsettled::Meter {
                row: MeetRead::WindowContact.erased(),
            }));
        }
    }))
}

/// **What one end's run joins on a pair of spans** (C5's stretch rule: a
/// stretch with one meeting is that meeting): a meeting on one span, inside it
/// or at its other end, that a run of that span joins to an end holding a
/// meeting is no second one ([`run_joins`]). Read from each end of each span,
/// nearest meeting first, until a run is not certified.
///
/// The curve × face lane's end rule ([`Span::place_root`]) is another answer to
/// the same question. It places one root against the two ends of one span, whose
/// own places on the face its readers have read, and a root joined to both ends
/// belongs to neither. Here the list is the whole answer, the ends' meetings on
/// it and the vertices of both edges read off it alone. So one of the joined
/// stands for all, an end where there is one.
///
/// Answers, for each of the meetings, the index of the one that stands for it.
/// Each end's run is read over all the meetings found, whichever another
/// end's has joined, and the joins are combined after: meetings joined to one
/// another are one. **The first span's end stands for them if they hold one,
/// else the second's**, a start before a stop.
fn joined_to_ends<T: Decide>(
    (a, on_a): (&Span<'_, T>, &[[Stand<T>; 2]]),
    (b, on_b): (&Span<'_, T>, &[[Stand<T>; 2]]),
    band: Band,
) -> Vec<usize> {
    let mut of: Vec<usize> = (0..on_a.len()).collect();
    for (own, other, on) in [(a, b, on_a), (b, a, on_b)] {
        for end in [SpanEnd::Start, SpanEnd::Stop] {
            for (to_end, joined) in run_from(own, end, other, on, band) {
                let (one, was) = (of[to_end], of[joined]);
                of.iter_mut()
                    .filter(|of| **of == was)
                    .for_each(|of| *of = one);
            }
        }
    }
    let rank = |&k: &usize| match on_a[k].map(|stand| stand.hit) {
        [Hit::End(SpanEnd::Start), _] => 0,
        [Hit::End(SpanEnd::Stop), _] => 1,
        [_, Hit::End(SpanEnd::Start)] => 2,
        [_, Hit::End(SpanEnd::Stop)] => 3,
        [Hit::On { .. }, Hit::On { .. }] => 4,
    };
    let stands = |one: usize| (0..of.len()).filter(|&k| of[k] == one).min_by_key(rank);
    of.iter().map(|&one| stands(one).unwrap_or(one)).collect()
}

/// The meetings that `own`'s run from `end` joins to the meeting there, each
/// with that one, of `on`, where the meetings stand on `own` and on `other`.
fn run_from<T: Decide>(
    own: &Span<'_, T>,
    end: SpanEnd,
    other: &Span<'_, T>,
    on: &[[Stand<T>; 2]],
    band: Band,
) -> Vec<(usize, usize)> {
    let mut joins = Vec::new();
    let at_the_end = |[on, _]: &[Stand<T>; 2]| matches!(on.hit, Hit::End(e) if e == end);
    let Some(to_end) = on.iter().position(at_the_end) else {
        return joins;
    };
    let places = |k: usize| (on[k][0].over, on[k][1].over);
    let mut along: Vec<usize> = Vec::new();
    for k in (0..on.len()).filter(|&k| k != to_end) {
        let t = places(k).0;
        let nearer = |&s: &usize| match end {
            SpanEnd::Start => before(t, places(s).0),
            SpanEnd::Stop => before(places(s).0, t),
        };
        let at = along.iter().position(nearer).unwrap_or(along.len());
        along.insert(at, k);
    }
    for k in along {
        if !run_joins(own, other, [places(to_end), places(k)], band) {
            break;
        }
        joins.push((to_end, k));
    }
    joins
}

/// Where a meeting stands on one span.
#[derive(Clone, Copy, Debug)]
struct Stand<T> {
    hit: Hit<T>,
    /// Its parameter at every member ([`every_members_place`]).
    over: T,
}

/// Where each of `points` stands on both spans.
fn stands_on<T: Decide>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    points: &[Meeting<T>],
) -> Vec<[Stand<T>; 2]> {
    let stand = |span: &Span<'_, T>, hit| Stand {
        hit,
        over: every_members_place(span, hit),
    };
    let of = |m: &Meeting<T>| [stand(a, m.on_a), stand(b, m.on_b)];
    points.iter().map(of).collect()
}

/// **Where on `span` a meeting listed at `hit` stands at every member**: what
/// joins two meetings ([`run_joins`]) or parts them ([`stretches`]) is read
/// between the places that this encloses, so that it holds of each member's own
/// two.
///
/// An end is one parameter. Inside, a hit says how far from its own a member's
/// can lie ([`Hit::On`]), which what listed it has proved, and that is taken to
/// the parameter by the speed ([`geom_core::solved::Reach::along`]). Where it
/// bounds none, nothing is decided by it.
///
/// *Not yet*: a foot beside a very sharp end of an ellipse, one that bends within
/// half a zero, where a member's search can end on the other flank. The reach is
/// of the root that the box's search found, and does not hold that one
/// (`work/leafrecord/a-search-over-a-box-starts-at-one-place-and-a-members-can-lead-to-another-branch.md`).
fn every_members_place<T: Decide>(span: &Span<'_, T>, hit: Hit<T>) -> T {
    match hit {
        Hit::On {
            t,
            members: Members::Within(reach),
            ..
        } if !one_member::<T>() => reach.along(t, |t| span.carrier().deriv(t).norm()),
        Hit::On { .. } | Hit::End(_) => span.at(hit),
    }
}

/// **Whether `own`'s run from the meeting at its end joins the one it goes
/// to**, each its parameters on `own` and on `other`: the run lies everywhere
/// on `other`'s carrier ([`run_on_curve`]), and `other` itself goes from the
/// one meeting to the other along it, or leaves a gap there that is one meeting
/// wide.
///
/// The carrier alone does not say so. An arc's circle goes on past its stop to
/// its start, over the gap that the arc leaves. So the point of `other`
/// halfway between the two meetings is asked for (`MeetRead::OverGap`):
/// along the run it lies between them, nearer the run's own halfway point than
/// they are to each other, and where `other` goes round the other way it is
/// across the curve. A carrier with no period, and a span with no ends, leave
/// no gap; nor does an arc whose two ends are one meeting ([`far_edge`]):
/// the run then crosses a gap narrower than the escalation, where it may stand
/// off `other` itself by up to half of that.
///
/// The two are lengths, compared with no band ([`compare`]). Along the run
/// they differ by about the run's whole length, which on a short one a band
/// would leave undecided. One that an enclosure straddles joins nothing.
///
/// [`run_on_curve`]: crate::curve_face::carrier_distance::run_on_curve
fn run_joins<T: Decide>(
    own: &Span<'_, T>,
    other: &Span<'_, T>,
    [end, to]: [(T, T); 2],
    band: Band,
) -> bool {
    use crate::curve_face::carrier_distance::{Run, run_on_curve};
    if !run_on_curve(
        own.carrier(),
        Run {
            root: to.0,
            end: end.0,
        },
        other.carrier(),
        band,
    ) {
        return false;
    }
    if other.carrier().period().is_none() || !other.ended() {
        return true;
    }
    let halfway = own.carrier().eval(geom::mid_param(end.0, to.0));
    let on_other = other.carrier().eval(geom::mid_param(end.1, to.1));
    let run = (own.carrier().eval(end.0) - own.carrier().eval(to.0)).norm();
    let off = (on_other - halfway).norm();
    if compare(MeetRead::OverGap, off, run) == Some(geom_core::Sign::Negative) {
        return true;
    }
    let (t0, t1) = other.params();
    let gap = geom_core::Margin::norm3(other.carrier().eval(t0) - other.carrier().eval(t1));
    match far_edge(MeetRead::Same, gap, band) {
        FarEdge::Short(_) => true,
        FarEdge::Past(_) => false,
        FarEdge::Open(open) => {
            open.stands();
            false
        }
    }
}

/// **Whether the ends of two spans of one curve that a meeting's ring holds
/// are one point**: each pair of them in the ring of the other. Two apart are
/// ends of an overlap longer than one meeting may be, or of two overlaps
/// parted by a gap in the zero, and the meeting stands between them: at the
/// seam of a closed span, which ends nothing on the curve, or at an end up to
/// the zero from another. The ring then hides both, listed or left
/// undecided, so every end is asked and not the list alone.
///
/// An end whose own ring is open is passed: it was read on the other span
/// before this, so on that one it is held already, and off it, it is in no
/// overlap.
///
/// # Errors
///
/// The reading that leaves a pair undecided. For two ends apart, that is the
/// distance in the gap of one of them from the meeting. Both can read in its
/// zero, twice the zero from each other, where the band's escalation is under
/// that: then the straddle of the two readings.
fn one_meeting_holds_one_end<T: Decide>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    points: &[Meeting<T>],
    band: Band,
) -> Result<(), MeetFault> {
    let row = MeetRead::Same;
    let read = |p: Point3<T>, q: Point3<T>| far_edge(row, geom_core::Margin::norm3(p - q), band);
    for m in points {
        let mut inside: Vec<(Point3<T>, Result<geom_core::Decided, Indeterminate>)> = Vec::new();
        for (_, end) in a.ends().chain(b.ends()) {
            let near = match read(m.point, end) {
                FarEdge::Short(near) => near,
                FarEdge::Past(_) => continue,
                FarEdge::Open(open) => {
                    open.passed("the end is held already, or in no overlap");
                    continue;
                }
            };
            for &(other, other_near) in &inside {
                let why = match read(other, end) {
                    FarEdge::Short(_) => continue,
                    FarEdge::Open(open) => open.stands(),
                    FarEdge::Past(apart) => match (near, other_near) {
                        (Err(gap), _) | (_, Err(gap)) => gap,
                        (Ok(on), Ok(_)) => {
                            geom_core::k_stats::straddle(row, on, apart, band).erased()
                        }
                    },
                };
                return Err(MeetFault::Escalated(why));
            }
            inside.push((end, near));
        }
    }
    Ok(())
}

/// **Whether each meeting is the one meeting of its stretch** (C5): two
/// meetings next along `a` lie in two stretches where the point of `a`
/// halfway between them, read on `b`, is definitely off it. A point
/// there on `b` too, or one the band cannot read, leaves the spans
/// nowhere definitely apart between the two as far as the reading can
/// say, so whether they are two crossings or one run is undecided: it
/// escalates (`MeetRead::Stretch`). On a span with no ends the last
/// meeting is next to the first, across the carrier's seam. A stretch is
/// one span's, so the answer reads them along each span in turn.
///
/// `points` are all that were found, `on` where each stands on `a` and on `b`,
/// at every member, with the one that stands for it ([`joined_to_ends`]). Two that
/// one stands for are in one stretch, and the halfway point is asked between the
/// stretches' own edges.
///
/// Only neighbours are asked, so every two meetings of different stretches
/// are put in a decided order: one that a box leaves open escalates
/// (`MeetRead::Order`). Two of one stretch may stay in an open order, but not
/// listed against a meeting of another that is decided to lie between them.
fn stretches<T: geom::StoresFoot>(
    (a, on): (&Span<'_, T>, &[[Stand<T>; 2]]),
    b: &Span<'_, T>,
    (points, of): (&[Meeting<T>], &[usize]),
    band: Band,
) -> Result<(), MeetFault> {
    let decided = |s: T, t: T| {
        geom_core::k_stats::param_order(MeetRead::Order, s, t)
            .map_err(|open| MeetFault::Escalated(open.erased()))
    };
    // Each by its place in the list, along `a`.
    let mut order: Vec<usize> = Vec::with_capacity(points.len());
    let on_a = |k: usize| on[k][0].over;
    // On `b` a place is where its foot's search starts, which decides nothing.
    let on_b = |k: usize| b.at(on[k][1].hit);
    for (this, &stands) in of.iter().enumerate() {
        let t = on_a(this);
        let mut at = order.len();
        for (k, &other) in order.iter().enumerate() {
            let s = on_a(other);
            let read = if stands == of[other] {
                compare(MeetRead::Order, t, s)
            } else {
                // question-mark: not-a-search — a sort: every order is owed before any neighbours
                // are asked.
                Some(decided(t, s)?)
            };
            match read {
                Some(geom_core::Sign::Negative) => at = at.min(k),
                // `t` lies past this one and before the one at `at`, which is
                // listed first.
                Some(_) if at < k => {
                    // question-mark: not-a-search — a sort: the open order that two were listed in.
                    decided(on_a(order[at]), s)?;
                    return Err(MeetFault::Contradiction {
                        readings: "three meetings read in no one order",
                    });
                }
                // An open order is of two of one stretch.
                Some(_) | None => {}
            }
        }
        order.insert(at, this);
    }
    let mut between: Vec<_> = order
        .windows(2)
        .map(|pair| (pair[0], pair[1]))
        .filter(|&(m, n)| of[m] != of[n])
        .map(|(m, n)| {
            let ta = geom::mid_param(on_a(m), on_a(n));
            (m, n, ta, geom::mid_param(on_b(m), on_b(n)))
        })
        .collect();
    if let (false, [first, .., last]) = (a.ended(), &order[..])
        && of[*first] != of[*last]
    {
        // Halfway along the arc from the last over the seam to the first.
        let (t0, t1) = a.params();
        // `order` runs up the parameter, whichever way the span does.
        let (t0, t1) = (t0.min(t1), t0.max(t1));
        let half = ((t1 - on_a(*last)) + (on_a(*first) - t0)) * T::from_f64(0.5);
        let past = on_a(*last) + half - t1;
        let ta = past.select_le_zero(on_a(*last) + half, t0 + past);
        between.push((*last, *first, ta, on_b(*first)));
    }
    for (m, n, ta, tb) in between {
        let q = a.carrier().eval(ta);
        let on = match b.contact(q, tb, band) {
            Ok(None) => continue,
            Ok(Some(Hit::On { margin, .. })) => geom_core::SettledSign {
                sign: geom_core::Sign::Zero,
                margin,
            },
            Ok(Some(Hit::End(which))) => {
                // Only an ended span reads a point at an end, so the end
                // is one of its two.
                let nth = usize::from(which == SpanEnd::Stop);
                let Some((_, end)) = b.ends().nth(nth) else {
                    return Err(MeetFault::Contradiction {
                        readings: "a point read at an end of a span with no ends",
                    });
                };
                match geom_core::k_stats::decide_reported(
                    SpanRead::EndChord,
                    geom_core::Margin::norm3(q - end),
                    band,
                ) {
                    Ok(chord) => chord.into(),
                    Err(diag) => return Err(MeetFault::Escalated(diag.erased())),
                }
            }
            Err(refusal) => return Err(refusal.into()),
        };
        let apart = geom_core::k_stats::decide_reported(
            MeetRead::Same,
            geom_core::Margin::norm3(points[m].point - points[n].point),
            band,
        )
        .map_err(Escalation::erased)?;
        // Two meetings both stand only apart past the band, and a point
        // read on a span is read in its zero band.
        if on.sign != geom_core::Sign::Zero || apart.sign != geom_core::Sign::Positive {
            return Err(MeetFault::Contradiction {
                readings: "two meetings of one stretch read apart and a point between them read on",
            });
        }
        return Err(MeetFault::Escalated(
            geom_core::k_stats::straddle(MeetRead::Stretch, on, apart, band).erased(),
        ));
    }
    Ok(())
}

/// Whether the parameter `s` definitely precedes `t`
/// ([`compare`]).
fn before<T: Decide>(s: T, t: T) -> bool {
    compare(MeetRead::Order, s, t) == Some(geom_core::Sign::Negative)
}

/// [`geom_core::k_stats::param_order`]'s question, `None` where an
/// enclosure straddles ([`told`]).
pub fn compare<N: geom_core::decision::Names, T: Decide>(
    name: N,
    s: T,
    t: T,
) -> Option<geom_core::Sign> {
    told(name, geom_core::Margin::of(s - t))
}

/// A margin's sign read exactly ([`geom_core::k_stats::prove`]), `None`
/// where it is not decided: its readers have a longer way for that.
fn told<N: geom_core::decision::Names, T: Decide, A: geom_core::MarginTerms>(
    name: N,
    margin: geom_core::Margin<T, A>,
) -> Option<geom_core::Sign> {
    geom_core::k_stats::prove(name, margin).ok()
}

impl From<geom::CarrierRefusal> for MeetFault {
    /// A point-on-span refusal as the meeting's: an escalation as itself,
    /// a walk that could not run as its own [`From`].
    fn from(refusal: geom::CarrierRefusal) -> Self {
        refusal
            .escalation()
            .map_or_else(Self::from, Self::Escalated)
    }
}

impl From<SpanRefusal> for MeetFault {
    /// A point-on-span refusal as the meeting's: the refusal it is
    /// ranked by ([`SpanRefusal::refused`]) as its own
    /// ([`From<geom::CarrierRefusal>`]).
    fn from(refusal: SpanRefusal) -> Self {
        refusal.refused().into()
    }
}

#[cfg(test)]
mod answer_rows;
#[cfg(test)]
mod answered_rows;
#[cfg(test)]
mod arc_held_rows;
#[cfg(test)]
mod beside_box_rows;
#[cfg(test)]
mod review_j7_rows;

/// REVIEW PROBE (j7): which mutant of the sides' question runs, by `CAD_J7_MUTANT`; none
/// by default. Read in every build, since `profile`'s tests link this crate as a library.
pub(crate) fn j7_mutant() -> u8 {
    static MUTANT: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *MUTANT.get_or_init(|| {
        std::env::var("CAD_J7_MUTANT")
            .ok()
            .and_then(|m| m.parse().ok())
            .unwrap_or(0)
    })
}
#[cfg(test)]
mod either_way_rows;
#[cfg(test)]
mod end_rule_rows;
#[cfg(test)]
mod end_run_rows;
#[cfg(test)]
pub(crate) mod far_graze_rows;
#[cfg(test)]
mod far_pass_rows;
#[cfg(test)]
mod fold_rows;
#[cfg(test)]
mod found_meeting_rows;
#[cfg(test)]
mod in_one_plane_rows;
#[cfg(test)]
mod in_step_rows;
#[cfg(test)]
mod joint_rows;
#[cfg(test)]
mod kind_rows;
#[cfg(test)]
mod ladder_rows;
#[cfg(test)]
mod leaning_pair_rows;
#[cfg(test)]
mod lever_rows;
#[cfg(test)]
mod lines_beside_rows;
#[cfg(test)]
mod meet_oracle;
#[cfg(test)]
mod meet_rows;
#[cfg(test)]
mod member_join_rows;
#[cfg(test)]
mod meridian_rows;
#[cfg(test)]
mod no_run_over_a_box_rows;
#[cfg(test)]
mod one_curve_rows;
#[cfg(test)]
mod one_spiric_rows;
#[cfg(test)]
mod one_spline_fuzz;
#[cfg(test)]
mod one_spline_rows;
#[cfg(test)]
mod order_rows;
#[cfg(test)]
mod own_meeting_rows;
#[cfg(test)]
mod parallel_margin_rows;
#[cfg(test)]
mod parted_fuzz;
#[cfg(test)]
mod placed_rows;
#[cfg(test)]
mod plane_rows;
#[cfg(test)]
mod ringed_question_rows;
#[cfg(test)]
mod roots_owed_rows;
#[cfg(test)]
mod router_question_rows;
#[cfg(test)]
mod seam_rows;
#[cfg(test)]
mod section_side_oracle_rows;
#[cfg(test)]
mod section_side_rows;
#[cfg(test)]
mod span_rows;
#[cfg(test)]
mod spans_apart_rows;
#[cfg(test)]
mod stand_rows;
#[cfg(test)]
mod thin_far_rows;
#[cfg(test)]
mod touch_spread_rows;
#[cfg(test)]
mod two_arc_rows;
#[cfg(test)]
mod two_line_rows;
#[cfg(test)]
mod two_projections_rows;
