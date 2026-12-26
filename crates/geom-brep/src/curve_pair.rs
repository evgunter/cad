//! **The curve-pair meeting reader**: whether, and where, two carrier
//! spans meet (C5 in `crates/geom-brep/README.md`, D3's "One reading per
//! question").
//!
//! - **One point-on-span reading** ([`span`]): a candidate that names a
//!   point is settled by [`Span::contact`] on both spans, at its foot on
//!   each ([`geom::Curve3::foot`], seeded by the candidate's own
//!   parameter). It composes `geom`'s one-carrier reading with the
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
//! ([`Meetings::shared`]). Each span's ends are read against the other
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
//! **[`meet`] records its answer, and not how it read it** ([`MeetAnswer`]):
//! a box and its member read one pair by other readings and in another order,
//! and answer it alike. So a leaf is held by the answer alone, and **a box that
//! answers with nothing left open owes that each of its members answers, and
//! the same**. A reading that the box leaves undecided and goes on past owes one
//! of three things: another reading that decides the same question at every
//! member, an escalation on the log, or a refusal. The route's verdicts go;
//! every escalation of it stands, beside an answer too (ledger row F54,
//! `docs/predicate-dimension-audit.md`). topo's own door drops more, the answer
//! among it (the same row).
//!
//! *Not yet*: two conics that all but touch beside an arc's end. Where the walk
//! cut says whether that touch is on the arc, so a box can answer no meeting,
//! which is so, where a member refuses
//! (`work/attempts/a-refused-touch-is-on-or-off-the-arc-by-where-the-walk-cut.md`).
//!
//! **This is the one list of the readings that leave nothing.** Most are taken
//! on the log, where an undecided one leaves its escalation. The others are
//! found by their doors: `proved(`, `prove_one_sided(`, `first_road(`,
//! `detached(`, `sealed(`, `gone_past(`, `settled_past(`, `step(`,
//! `read_in_turn_with(`, `Wanting::reading(`, `steer(` and a `PlaceRead`'s
//! `place` in this module and under it.
//!
//! - **A proof that lets the pose stop, or take a shorter road** (the spans
//!   apart, the found meetings all there are, a root past an end answered, a
//!   ball clear of a span). What is read where it is not shown holds either
//!   way, and finds every meeting or refuses.
//! - **A gap past the zero**: the places read beside it are used by nothing.
//! - **A run of an end not certified** joins nothing. The two meetings then
//!   stand in one stretch, whose middle a member that certifies the run has
//!   on the other span, so `stretches` refuses.
//! - **An end's ring left open**: the end is read on the other span, and is
//!   held where it is on it.
//! - **The side of an end that a root lies on** (`Span::place_root`), read at
//!   the turn's middle first. Undecided, the chord to the end answers, or its
//!   escalation stands.
//! - **What two spans of one spline have in common** (`walk`'s `common`, which
//!   reads whether a middle is `inside` both). Undecided, the two are walked as
//!   any two are: over a run no piece is ever clear, and its many pairs in one
//!   stretch refuse.
//! - **Whether the speed at a parameter bounds the curvature about it**
//!   (`walk`'s `curvature_near`). Undecided, a wider bound stands, and what is
//!   proved on that holds. Where nothing is, a meeting's kind is left undecided,
//!   and the reading stands (`crosses`).
//! - **A foot, a seed, a polish step, the nearer end, which conic is read
//!   across**: a place to read at, which decides nothing.
//!
//! These stand where a member may read a yes, since nothing after them asks:
//!
//! - **Whether two spans that part, or lie end to end, are of one curve**, and
//!   **an overlap of two lines that may hold a run** (`pose`'s
//!   `one_curve_left_open` and `run_left_open`).
//! - **A ring open to a found crossing** by a second one, which would make it
//!   none (`Found::passes`).
//! - **Whether two conics run alike at their touch** (`Parting::read`): not
//!   shown, the kind is left undecided.
//!
//! **A search's output is a place, and no enclosure of its members'
//! outputs**: a box's foot, seed or polished pair need not hold the place that
//! a member's search ends at. So whatever is read at one has to hold at any
//! place, which is the condition on a pick off the record
//! ([`geom_core::k_stats::Pick`]) for a place found:
//!
//! - **Off a carrier** rests on a lower bound on the distance from the whole
//!   of it (`Curve3::clear_of`), and on no foot.
//! - **Past a span's end** rests on a closed form, on a line and a circle, and
//!   elsewhere on the span cleared piece by piece (`Span::past_by`).
//! - **No meeting in a window** rests on the floor there and on the curves'
//!   bounds over the window, which hold about any pair of it (`window_off`).
//! - **No second meeting at a polished pair in a found one's ring** rests on
//!   both its points being there (`Seat`), on how far from it a member's pair
//!   can lie (`Seat::against`), and in the walk on its pieces holding no
//!   other (`walk`'s `strayed`).
//! - **Two meetings that a run joins are one** rests on the run between places
//!   that enclose every member's (`over_members`), and so does the order that
//!   two stretches come in.
//! - **No run between two meetings** rests on some point between them off the
//!   other span, and any point there will do (`stretches`). So does **no way
//!   back into the band** (`walk`'s `leaves`), which refuses where it finds
//!   none.
//! - **Two spans apart along a direction** rests on the direction's own
//!   projections, whichever feet it was drawn through.
//! - **A touch's sides** rest on the way each conic runs at the touch's
//!   point, read there and at no foot of it (`pose`'s `run_beside`).
//! - **A place with no answer** (a root past an end not shown, a witness not
//!   found, a kind undecided) sends the pair to a longer reading, or says
//!   only that nothing was read.
//!
//! Both lists are argued and not proved whole. `answer_rows` draws boxes
//! beside the turns of an answer against the first, and polished places at
//! random against the second.
//!
//! **The walk is the closed forms' differential test oracle** (the rows),
//! never a runtime fallback.

mod arcs_run;
mod beside;
mod kind;
pub mod on_surface;
pub mod plane;
mod polish;
pub mod pose;
pub mod span;
pub(crate) mod tangent;
mod walk;
mod whole;

pub use beside::{BesideRead, apart_past_ends};
pub use kind::{Flank, MeetingKind, Parting};
pub use on_surface::OnSurfaceRead;
pub use plane::{InOnePlane, PlanePairRefusal, SketchSpan, SketchSpanRefusal};
pub use polish::PolishRead;
pub use pose::EdgePairPose;
pub use pose::PairWindowRead;
pub use pose::{
    Candidate, Pose, PoseRefusal, Root, RunShown, Sense, WindowBound, WindowSpans, pose,
};
pub use span::SpanRead;
pub use span::{
    EndRun, GapMeter, Hit, Joins, PastBy, Place, Reading, RootGap, RootPlace, RootUnplaced, Span,
    SpanEnd, SpanRefusal, place_nearest,
};
pub use tangent::placed;
pub use walk::PairWalkRead;
pub use whole::{at_an_angle, carriers_meet};

use geom::CurveKind;
use geom_core::decision::Escalation;
use geom_core::k_stats::{Answered, AttemptEnd, Ended};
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
        of::<MeetAnswer>,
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
        /// Two conics across planes are read by one way or the other: the
        /// question of [`by_either_way`], whose answer [`MeetAnswer`] says.
        Meets,
    }
}

geom_core::decisions! {
    /// **What [`meet`] answered**, the one thing it records
    /// ([`said`]). Each is a question of the spans and none is
    /// decided on a margin: the readings that answered are the route's.
    pub enum MeetAnswer {
        /// The spans are one curve: Positive run alike, Negative run
        /// opposite ways, Zero not one curve.
        Shared,
        /// An end is left undecided beside their run
        /// ([`Meetings::undecided`]).
        OpenBeside,
        /// They have another meeting: Positive before each one, Zero after
        /// the last.
        Another,
        /// As [`Self::Another`], of the meetings beside a run.
        AnotherBeside,
        /// Where a meeting is on the first span: Negative its start,
        /// Positive its stop, Zero inside.
        OnFirst,
        /// Where it is on the second.
        OnSecond,
        /// Whether two curves cross at a meeting inside both: Positive they
        /// do, Zero they touch, Negative no reading decided.
        Crosses,
        /// Which side of the first a touch has the second on: Positive its
        /// left, Negative its right.
        SideOfFirst,
        /// Which side of the second it has the first on.
        SideOfSecond,
        /// Of a refusal: they also meet at a point that no reading places
        /// ([`MeetRefusal::unplaced`]), Positive and never said otherwise.
        Unplaced,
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
        // A periodic cubic walks as every carrier with no closed form
        // does, its pieces read by evaluation.
        (Line | Circle | Ellipse | Spiric | Nurbs | Periodic, Spiric | Nurbs | Periodic)
        | (Spiric | Nurbs | Periodic, Line | Circle | Ellipse) => Method::Walk,
    }
}

/// A meeting at a point, a crossing or a touch: a point of both spans,
/// and where it sits on each. A shared run, the other kind of meeting,
/// is [`Meetings::shared`].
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
    /// The point. **Over a box it can be the curve at the one parameter the
    /// search reached** (`polish`, "At an enclosing scalar"), and it holds no
    /// member's own meeting but that one: a crossing slides along the curve
    /// as the box's parameter moves. *Not yet* said is what it promises there
    /// and who decides at it:
    /// `work/boxfinish/a-meetings-point-over-a-box-is-not-where-each-member-meets.md`.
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
    /// `Some` where the spans are one curve: over both whole spans where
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
    pub shared: Option<Sense>,
    /// The meetings at a point, each read on both spans and each the one
    /// meeting of its stretch: a candidate nearer a found meeting than
    /// the band's escalation width is not read again, and a stretch
    /// holding two meetings escalates. In the order of what the record
    /// says of them ([`MeetAnswer`]).
    pub points: Vec<Meeting<T>>,
    /// The meetings beside a shared run: points where the one curve
    /// crosses or touches itself, one of the two parameters at least
    /// outside the run. Empty where `shared` is `None` (such meetings are
    /// `points`), and for a line and a conic, which never meet themselves.
    /// A reader of `shared` that reads meetings reads these too.
    pub beside: Box<[Meeting<T>]>,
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
    pub shared: Option<Sense>,
    /// As [`Meetings::beside`]: the meetings beside the run decided before
    /// the refusal.
    pub beside: Box<[Meeting<T>]>,
}

impl<T: geom_core::Real> MeetRefusal<T> {
    /// Whether a meeting `is` names was found before the refusal, or one
    /// inside both spans whose place is not held ([`Self::unplaced`]), which
    /// is a meeting at neither span's end.
    pub fn meets(&self, is: impl Fn(&Meeting<T>) -> bool) -> bool {
        self.unplaced || self.found.iter().any(is)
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

/// **`read`'s answer on the record in place of its route** ([`MeetAnswer`]):
/// how two spans meet, or, of a refusal on no margin, that it was refused and
/// what was found before it, which a reader may ask for
/// ([`MeetRefusal::meets`]). A refusal on a margin has its escalation there to
/// say so. Every escalation of the route stands beside either.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, door (ledger row F54): the meeting is one question, whose answer is recorded in place of its route; every escalation of the route stands"
)]
fn said<T: geom_core::Real>(
    read: impl FnOnce() -> Result<Meetings<T>, MeetRefusal<T>>,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    let met = geom_core::k_stats::unlogged_but_escalations("F54", read, |_| true)
        .map(Meetings::in_said_order)
        .map_err(MeetRefusal::in_said_order);
    match &met {
        Ok(met) => met.says(),
        Err(refusal) => match refusal.fault.ending() {
            AttemptEnd::Undecided(_) => {}
            _ => refusal.says(),
        },
    }
    met
}

/// [`meet`], its route on the log.
pub(crate) fn meet_by_route<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    match method(a.carrier().kind(), b.carrier().kind()) {
        Method::Closed(arm) => closed(arm, (a, b), Coplanarity::Read, band),
        Method::Walk => walk::meet(a, b, band),
    }
}

impl<T: geom_core::Real> Meetings<T> {
    /// **Records the answer** ([`MeetAnswer`]): all of it that a reader can
    /// turn on, its lists in their own order ([`Self::in_said_order`]). What is
    /// left out is no choice: a meeting's point and parameters, a margin and
    /// where a touch's arc ends are values, and [`Self::shares_a_run`] is read
    /// off the places.
    fn says(&self) {
        use geom_core::Sign;
        use geom_core::k_stats::answered;
        // Every field is named, so that a new one is said or left out by choice.
        let Self {
            shared,
            points,
            beside,
            undecided,
        } = self;
        says_shared(*shared);
        if shared.is_some() {
            let open = if undecided.is_some() {
                Sign::Positive
            } else {
                Sign::Zero
            };
            answered(MeetAnswer::OpenBeside, open);
        }
        says_meetings(*shared, points, beside);
    }

    /// **The meetings in an order of what is said of them** ([`Meeting::says`]):
    /// a box and its member find them by other readings, in another order, and a
    /// reader may take the first. Of those inside both spans the crossings come
    /// before the touches, and those of no decided kind last, so that a reader
    /// that takes the first for a crossing finds one where there is one.
    ///
    /// Two of which the same is said keep the order they were found in. They
    /// differ in where they are alone, which is a value: a reader that turns on
    /// a place decides on it.
    fn in_said_order(mut self) -> Self {
        self.points.sort_by_key(Meeting::said_key);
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

    /// **Records a refusal on no margin**: that the question was refused, and
    /// what was found before it.
    fn says(&self) {
        // Every field is named, as in [`Meetings::says`]. Which fault it is,
        // the record does not say.
        let Self {
            fault: _,
            found,
            unplaced,
            shared,
            beside,
        } = self;
        geom_core::k_stats::unanswered();
        says_shared(*shared);
        says_meetings(*shared, found, beside);
        if *unplaced {
            geom_core::k_stats::answered(MeetAnswer::Unplaced, geom_core::Sign::Positive);
        }
    }
}

/// Whether the spans are one curve, on the record.
fn says_shared(shared: Option<Sense>) {
    let sign = match shared {
        None => geom_core::Sign::Zero,
        Some(Sense::Same) => geom_core::Sign::Positive,
        Some(Sense::Opposite) => geom_core::Sign::Negative,
    };
    geom_core::k_stats::answered(MeetAnswer::Shared, sign);
}

/// Each meeting on the record, and those beside a run where there is one.
fn says_meetings<T: geom_core::Real>(
    shared: Option<Sense>,
    points: &[Meeting<T>],
    beside: &[Meeting<T>],
) {
    use geom_core::Sign;
    use geom_core::k_stats::answered;
    let mut lists = vec![(MeetAnswer::Another, points)];
    if shared.is_some() {
        lists.push((MeetAnswer::AnotherBeside, beside));
    }
    for (another, list) in lists {
        for meeting in list {
            answered(another, Sign::Positive);
            for (row, sign) in SAID_OF_A_MEETING.into_iter().zip(meeting.says()) {
                if let Some(sign) = sign {
                    answered(row, sign);
                }
            }
        }
        answered(another, Sign::Zero);
    }
}

/// What is said of each meeting, in order ([`Meeting::says`]).
const SAID_OF_A_MEETING: [MeetAnswer; 5] = [
    MeetAnswer::OnFirst,
    MeetAnswer::OnSecond,
    MeetAnswer::Crosses,
    MeetAnswer::SideOfFirst,
    MeetAnswer::SideOfSecond,
];

impl<T: geom_core::Real> Meeting<T> {
    /// What [`Meetings::in_said_order`] sorts by.
    fn said_key(&self) -> impl Ord + use<T> {
        let [on_a, on_b, crosses, of_first, of_second] = self.says();
        (on_a, on_b, core::cmp::Reverse(crosses), of_first, of_second)
    }

    /// What the record says of the meeting, by [`SAID_OF_A_MEETING`]: its
    /// place on each span, and how the curves meet inside both. A meeting at
    /// an end, or a point of a run, says that by its places alone.
    fn says(&self) -> [Option<geom_core::Sign>; 5] {
        use geom_core::Sign::{Negative, Positive, Zero};
        // Every field is named, as in [`Meetings::says`].
        let Self {
            point: _,
            on_a,
            on_b,
            kind,
        } = self;
        let place = |hit: &Hit<T>| match hit {
            Hit::On { .. } => Zero,
            Hit::End(SpanEnd::Start) => Negative,
            Hit::End(SpanEnd::Stop) => Positive,
        };
        let side = |flank| match flank {
            Flank::Left => Positive,
            Flank::Right => Negative,
        };
        let (crosses, sides) = match kind {
            MeetingKind::Crossing => (Some(Positive), None),
            MeetingKind::Undecided => (Some(Negative), None),
            MeetingKind::Touch { parting } => (
                Some(Zero),
                Some((side(parting.of_first), side(parting.of_second))),
            ),
            MeetingKind::AtEnd | MeetingKind::Along => (None, None),
        };
        [
            Some(place(on_a)),
            Some(place(on_b)),
            crosses,
            sides.map(|s| s.0),
            sides.map(|s| s.1),
        ]
    }
}

/// [`meet`] for a closed-form arm: each span's ends read against the other,
/// and then the pose given what they met ([`posed_meetings`]). Two conics
/// that say nothing of their planes can be read two ways from there, and are
/// one question ([`by_either_way`]).
fn closed<T: geom::StoresFoot>(
    arm: Arm,
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    planes: Coplanarity,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    let mut found = Found::default();
    let ends = pose::end_candidates(a, b, band);
    for &c in &ends {
        found.read(a, b, c, band);
    }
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
/// record holds neither way's readings, and that it was answered. What they
/// meet at is for [`said`] to say, which every reading of a pair comes through.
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
/// **What it hands out is the answer's.** The [`Meetings`] leave through a
/// capture, since a list of them is no `Copy` answer, and no choice in them is
/// taken before [`said`] has put it on the record.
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
                met = Some(meetings);
                Ok(Ok(Answered::<geom_core::Sign, ()>::bare(
                    geom_core::Sign::Positive,
                )))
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
    // reader_door: refusal — the first way's refusal is the pair's, handed on as it stands
    let Some((_, refusal)) = ended.into_attempts().into_iter().next() else {
        unreachable!("the first way was read")
    };
    Err(refusal)
}

/// **The meetings of a pair whose ends are read, from its pose.** The ends
/// come first, so the pose divides the roots they found out of its equation
/// ([`pose::closed`]); a pair read as one curve meets along its shared run,
/// which takes the ends' meetings with it. **With no run, spans of one curve
/// share only points**: two conics' ends alone, and two lines' ends and then
/// their witnesses. With one, a conic pair adds the middle of it, read off
/// its length ([`arcs_run`]), and a line pair's witnesses are read as far as
/// the first that finds it. The ends are read first: a witness that reads as
/// an overlap's end may stand inside it, where the end's own meeting does
/// not. The seam of a closed span is an end that does stand inside, so the
/// order alone does not keep one meeting from standing for both ends of an
/// overlap, and [`one_meeting_holds_one_end`] asks.
///
/// Where the pair's one plane is `Given` ([`plane`]), each root is settled
/// by its place on each span ([`Found::read_placed`]). An end and a run's
/// point are roots of nothing, and are read as points either way.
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
    let root = |found: &mut Found<T>, c| match planes {
        Coplanarity::Read => posed(found, a, b, c, band),
        Coplanarity::Given => found.read_placed(a, b, c, band),
    };
    match pose {
        Pose::Run { sense, at, margin } => {
            let middle = inside((a, b), at, margin, band);
            found.list(middle, T::zero());
            Ok(Meetings {
                shared: Some(sense),
                points: vec![middle],
                beside: Box::default(),
                undecided: first_unanswered(&found.held, &found.points, band),
            })
        }
        Pose::Coincident { sense, shown } => {
            // An end left undecided refuses where no run is found, and is
            // said beside one ([`Meetings::undecided`]).
            let ends = core::mem::take(&mut found.held);
            let along = |found: Found<T>| Meetings {
                shared: Some(sense),
                undecided: first_unanswered(&ends, &found.points, band),
                points: found.points,
                beside: Box::default(),
            };
            match shown {
                RunShown::ByLength => match arcs_run::read((a, b), sense, &found.points, band) {
                    Ok(Some((at, length))) => {
                        found.list(inside((a, b), at, length, band), T::zero());
                        return Ok(along(found));
                    }
                    Ok(None) => {}
                    Err(fault) => {
                        return Err(MeetRefusal {
                            shared: Some(sense),
                            ..found.refused((a, b), fault, band)
                        });
                    }
                },
                // A witness left undecided before the one that finds the run
                // refuses nothing, and its reading stays on the log.
                RunShown::ByWitness(witnesses) => {
                    for c in witnesses {
                        found.read(a, b, c, band);
                        if a_run(Some(sense), &found.points) {
                            return Ok(along(found));
                        }
                    }
                }
            }
            found.held.extend(ends);
            found.finish(a, b, Some(sense), band)
        }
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

/// **A point inside both spans by a run's `length`**, which is decided, so
/// its place is not read again. Each parameter is on its span's own turn
/// already: naming it anew could take a box as wide as the turn off it.
fn inside<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    at: Candidate<T>,
    length: geom_core::MarginDiag,
    band: Band,
) -> Meeting<T> {
    let on = |t: T| Hit::On { t, margin: length };
    let sides = (at.point, on(at.ta), on(at.tb));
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
#[must_use = "an open distance is on no log until it stands or is passed"]
#[derive(Debug)]
struct OpenDistance {
    first: Indeterminate,
    records: Vec<geom_core::k_stats::Detached>,
}

impl OpenDistance {
    /// The distances on the log, and the first.
    fn stands(self) -> Indeterminate {
        self.records
            .into_iter()
            .for_each(geom_core::k_stats::splice);
        self.first
    }

    /// The distances superseded: a later reading decided past them.
    fn passed(self) {
        self.records
            .into_iter()
            .for_each(geom_core::k_stats::splice_superseded);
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
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a distance left open, held until its reader settles it"
)]
fn far_edge<N: geom_core::Names, T: Decide>(
    row: N,
    distance: geom_core::Margin<T>,
    band: Band,
) -> FarEdge {
    let (read, record) = geom_core::k_stats::detached(|| {
        geom_core::k_stats::decide_reported(row, distance, band).map_err(N::erase)
    });
    let edge = match (BandEdge::Far.parts(read.map(|read| read.sign)), read) {
        (Err(first), _) => {
            let records = vec![record];
            return FarEdge::Open(OpenDistance { first, records });
        }
        (Ok(true), Ok(past)) => FarEdge::Past(past),
        (Ok(_), near) => FarEdge::Short(near),
    };
    geom_core::k_stats::splice(record);
    edge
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

    /// **How far every member's lies from the meeting `m`**, where its own is
    /// short of the far edge: `None` where that says it. **A point scalar is its
    /// own one member** ([`one_member`]), whose pair this is, however far off the
    /// curves' free crossing lies: past an end that the pair is held at, it is no
    /// pair of the spans.
    fn members(self, m: Point3<T>, band: Band) -> Option<FarEdge> {
        let (_, members) = self.pair.filter(|_| !one_member::<T>())?;
        let own = self.own(m);
        Some(geom_core::k_stats::step(
            "the ring's own reading is on the record, and one left open is held apart",
            || Self::near(own.enclosure_hull(own + members), band),
            |_| true,
        ))
    }

    /// It and every member's, against the ring of the meeting `m`.
    fn against(self, m: Point3<T>, band: Band) -> FarEdge {
        match Self::near(self.own(m), band) {
            FarEdge::Short(near) => self.members(m, band).unwrap_or(FarEdge::Short(near)),
            read => read,
        }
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
    let (ring, passed) = ring_past(found, seat, band);
    if let Some(open) = passed {
        open.passed();
    }
    ring
}

/// [`ring`], with the distances left open to meetings before the one whose
/// ring holds the point: for a reader that turns on which meeting that is.
fn ring_past<T: Decide>(
    found: impl IntoIterator<Item = Point3<T>>,
    seat: impl Into<Seat<T>>,
    band: Band,
) -> (Ring, Option<OpenDistance>) {
    let seat = seat.into();
    ring_by(found, |m| seat.against(m, band))
}

/// [`ring_past`], each meeting's distance as `read` reads it.
fn ring_by<T: Decide>(
    found: impl IntoIterator<Item = Point3<T>>,
    read: impl Fn(Point3<T>) -> FarEdge,
) -> (Ring, Option<OpenDistance>) {
    let mut open: Option<OpenDistance> = None;
    for (at, m) in found.into_iter().enumerate() {
        match (read(m), &mut open) {
            (FarEdge::Past(_), _) => {}
            (FarEdge::Open(more), Some(open)) => open.records.extend(more.records),
            (FarEdge::Open(first), None) => open = Some(first),
            (FarEdge::Short(_), _) => return (Ring::In(at), open),
        }
    }
    (open.map_or(Ring::Out, Ring::Open), None)
}

/// **Whether a point is ringed by a found meeting** ([`ringed_by`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ringed {
    /// Whether it is, an open ring taken for a closed one.
    pub(crate) ringed: bool,
    /// Whether the ring was open: some member's point may stand past every
    /// meeting found. A caller that says so to nobody leaves the distances on
    /// the record as the one trace of it.
    pub(crate) open: bool,
}

/// **Whether `point` is ringed by a meeting at `found`** ([`Ring`]): an
/// open ring is taken for a closed one, its distances standing on the record
/// and [`Ringed::open`] saying so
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
        Ok(ringed) => Ringed {
            ringed: ringed.answer,
            open: left_open,
        },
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
        let (ring, passed) = ring_by(points_of(points), own);
        if let Some(open) = passed {
            open.passed();
        }
        match ring {
            Ring::Out => false,
            Ring::Open(open) => {
                open.stands();
                false
            }
            Ring::In(at) => {
                if let Some(FarEdge::Open(member)) = seat.members(points[at].point, band) {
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
    /// **Whether the spans share a run of positive length**: they are read
    /// as one curve, and a meeting lies inside both. Spans of one curve that
    /// share only points (the rest of a rim's circle) meet at ends alone.
    #[must_use]
    pub fn shares_a_run(&self) -> bool {
        a_run(self.shared, &self.points)
    }
}

/// A meeting's two sides: where its point sits on each span.
type Sides<T> = (Hit<T>, Hit<T>);

/// A point read on both spans: a meeting's two sides, `None` off either,
/// or the first refusal.
type Both<T> = Result<Option<Sides<T>>, geom::CarrierRefusal>;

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
    pub(super) record: geom_core::k_stats::Detached,
}

impl PlaceRead {
    /// `u`'s place on `span`, read with its record held apart.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a parameter's place on a span, held until the pair read knows whether it answers from it; spliced where it does, superseded where it does not"
    )]
    pub(super) fn of<T: Decide>(span: &Span<'_, T>, u: T, band: Band) -> Self {
        let (place, record) = geom_core::k_stats::detached(|| span.place_param(u, band));
        Self { place, record }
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
    /// nothing: their verdicts and samples stay in the log as superseded,
    /// no escalation of theirs left that no answer rests on.
    fn supersede(self) {
        let (Self::Pair(places) | Self::Posed(places)) = self;
        let (on_a, on_b) = *places;
        geom_core::k_stats::splice_superseded(on_a.record);
        geom_core::k_stats::splice_superseded(on_b.record);
    }
}

/// **A pair read on both spans**: the gap between its two points
/// ([`Pair::gap`], `MeetRead::PairGap`), and each parameter's place on its span,
/// read once at the stop (`places`, [`PlaceRead`]). A gap in the band is
/// a meeting, its side on each span the parameter's place: inside, on the
/// branch about the span's middle with the gap's margin, or at an end; a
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
    let gap = pair.gap(band);
    let Ok(geom_core::Decided {
        sign: geom_core::Sign::Zero,
        margin,
    }) = gap
    else {
        geom_core::k_stats::splice_superseded(on_a.record);
        geom_core::k_stats::splice_superseded(on_b.record);
        let read = match gap {
            Ok(_) => Ok(None),
            Err(diag) => Err(diag.erased().into()),
        };
        return (read, gap.map_err(Escalation::erased));
    };
    geom_core::k_stats::splice(on_a.record);
    geom_core::k_stats::splice(on_b.record);
    let side = |span: &Span<'_, T>, t: T, place: Result<Place, Indeterminate>| {
        Ok(match place? {
            Place::Inside => Some(Hit::On {
                t: span.branch(t),
                margin,
            }),
            Place::End(which) => Some(Hit::End(which)),
            Place::Past => None,
        })
    };
    (
        both(side(a, pair.ta, on_a.place), side(b, pair.tb, on_b.place)),
        gap.map_err(Escalation::erased),
    )
}

/// **The meetings a reader has found, and the refusals it holds**, read
/// candidate by candidate under C5's stretch rule.
#[derive(Clone)]
struct Found<T: geom_core::Real> {
    points: Vec<Meeting<T>>,
    /// Of each of `points`, how far from it a member's can lie: a polished
    /// pair's ([`Seat::pair`]), and zero of a point read on both spans.
    members: Vec<T>,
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
            members: Vec::new(),
            held: Vec::new(),
            strayed: None,
            holds: Holds::Posed,
        }
    }
}

impl<T: Decide> Found<T> {
    /// **`c` read on both spans at its own point**, unless it is ringed:
    /// a candidate whose point speaks for itself (an end, a witness, an
    /// exact root), read by [`Span::contact`] on each span. A candidate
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
                both(
                    a.contact(c.point, c.ta, band).map_err(|r| r.refused()),
                    b.contact(c.point, c.tb, band).map_err(|r| r.refused()),
                )
            },
            band,
        );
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
        // branch: moving a parameter by a turn rounds, at a carrier's size.
        // A place against the ends is the arm's own parameter's, whose turn
        // is read there ([`Span::branch`]).
        let pair = Pair::of(a, b, (a.branch(c.ta), b.branch(c.tb)));
        let read = || {
            let places = (PlaceRead::of(a, c.ta, band), PlaceRead::of(b, c.tb, band));
            if [&places.0, &places.1]
                .map(|p| p.place)
                .contains(&Ok(Place::Past))
            {
                geom_core::k_stats::splice(places.0.record);
                geom_core::k_stats::splice(places.1.record);
                return Ok(None);
            }
            match pair_both(a, b, &pair, places, band) {
                (Ok(None), _) => Err(MeetFault::Unsettled(Unsettled::Meter {
                    row: MeetRead::PairGap.erased(),
                })),
                (read, _) => read.map_err(MeetFault::from),
            }
        };
        self.offer((a, b), (pair.on_a, c.root), read, band);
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
        let Some(bound) = c.bound else {
            self.offer((a, b), (pair.on_a, c.root), || on_both(how).0, band);
            return;
        };
        let seat = pair.seat(bound.members);
        let open = match self.ring(seat, c.root, band) {
            Ring::Out => None,
            Ring::Open(open) => Some(open),
            Ring::In(at) => {
                how.supersede();
                self.stands_for(at, c.root);
                return;
            }
        };
        let floor = geom_core::k_stats::decide_reported(
            EdgePairPose::Closest,
            geom_core::Margin::of(bound.floor),
            band,
        );
        if matches!(
            floor,
            Ok(geom_core::Decided {
                sign: geom_core::Sign::Positive,
                ..
            })
        ) {
            how.supersede();
            if let Some(open) = open {
                self.passes(open, c.root);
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
            (read, _) => read.map_err(MeetFault::from),
        };
        self.keep((a, b), (seat, c.root), (open, read), band);
    }

    /// Where `seat`, a candidate of `root`, stands to the ring of the
    /// meetings found. In one's ring past a distance left open to an earlier
    /// one, it stands for that one at some member ([`Self::passes`]).
    fn ring(&self, seat: impl Into<Seat<T>>, root: Root<T>, band: Band) -> Ring {
        let (ring, open) = ring_past(points_of(&self.points), seat, band);
        if let Some(open) = open {
            self.passes(open, root);
        }
        ring
    }

    /// **A ring left `open` that the list of meetings does not turn on**, the
    /// candidate of `root` being in another's or off a span. What a found
    /// crossing is said to be can turn on it still: at a member in its ring a
    /// second crossing makes it none ([`Self::stands_for`]). So there it
    /// stands, and otherwise it is passed.
    fn passes(&self, open: OpenDistance, root: Root<T>) {
        let crossing = |m: &Meeting<T>| matches!(m.kind, MeetingKind::Crossing);
        if matches!(root, Root::Crossing) && self.points.iter().any(crossing) {
            open.stands();
        } else {
            open.passed();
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

    /// `meeting` found, a member's as far from it as `members`.
    fn list(&mut self, meeting: Meeting<T>, members: T) {
        self.points.push(meeting);
        self.members.push(members);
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
            (Ok(None), Some(open)) => self.passes(open, root),
            (Ok(Some((on_a, on_b))), None) => {
                let at = (seat.point, on_a, on_b);
                let members = seat.pair.map_or(T::zero(), |(_, members)| members);
                self.list(tangent::meeting((a, b), root, at, band), members);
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
    /// **On one spline that is what reads a short overlap** (C5), and on one
    /// line whose pose left the overlap's length undecided. Two lines
    /// ([`Pose::Run`]) and two conics ([`arcs_run`]) are else read by that
    /// length. No longer
    /// than the escalation, its two ends are one meeting. Where its middle
    /// reads inside both spans, which takes about twice that, it is a run.
    /// Between, it is two meetings, the point halfway in the gap of both. A
    /// touch's point can stand up to the zero from the overlap's end, so
    /// about each edge one order of the spans can refuse where the other
    /// answers. And no one meeting stands for two ends apart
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
            members,
            held,
            strayed,
            holds,
        } = self;
        // Of one meeting nothing is joined and nothing parted.
        let on = if all.len() > 1 {
            stands_on((a, b), &all, &members)
        } else {
            Vec::new()
        };
        let on_b: Vec<_> = on.iter().map(|&[a, b]| [b, a]).collect();
        let of = if shared.is_none() && all.len() > 1 {
            joined_to_ends((a, &on), (b, &on_b), band)
        } else {
            (0..all.len()).collect()
        };
        let stands = all.iter().zip(&of).enumerate();
        let points: Vec<_> = stands
            .filter(|&(k, (_, &of))| k == of)
            .map(|(_, (m, _))| *m)
            .collect();
        let fault = match first_unanswered(&held, &points, band) {
            Some(fault) => Some(fault),
            None if a_run(shared, &points) => None,
            None => shared
                .map_or(Ok(()), |_| one_meeting_holds_one_end(a, b, &points, band))
                .and_then(|()| stretches((a, &on), b, (&all, &of), band))
                .and_then(|()| stretches((b, &on_b), a, (&all, &of), band))
                .err(),
        };
        let (points, off) = Self::placed((a, b), holds, points, band);
        match fault.or(off).or(strayed) {
            None => Ok(Meetings {
                shared,
                points,
                beside: Box::default(),
                undecided: None,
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
    /// Its parameter at every member ([`over_members`]).
    over: T,
}

/// Where each of `points` stands on both spans, a member's as far from it as its
/// one of `members`.
fn stands_on<T: Decide>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    points: &[Meeting<T>],
    members: &[T],
) -> Vec<[Stand<T>; 2]> {
    let stand = |span: &Span<'_, T>, hit, (point, members)| Stand {
        hit,
        over: over_members(span, hit, (point, members)),
    };
    let of = |(m, &members): (&Meeting<T>, &T)| {
        [
            stand(a, m.on_a, (m.point, members)),
            stand(b, m.on_b, (m.point, members)),
        ]
    };
    points.iter().zip(members).map(of).collect()
}

/// **Where on `span` a meeting listed at `hit` stands at every member**, `point`
/// its point and `members` how far from it a member's can lie: what joins two
/// meetings ([`run_joins`]) or parts them ([`stretches`]) is read between the
/// places that this encloses, so that it holds of each member's own two.
///
/// An end is one parameter. On a line and on a circle a point's foot is a closed
/// form, whose enclosure holds every member's, and a polished pair is `members`
/// from it, over the speed. On any other carrier the foot is a search's on the
/// value channel: one place for a whole box, where a member's search ends at its
/// own. Each is where `C'·(p - C)` is zero, so they differ by what that comes to
/// at the place held, over its slope `|C'|² - |C''|·|p - C|`. Both are read twice
/// over, for how speed and slope move on the way. A slope that the box does not
/// hold off zero bounds no place, and then nothing is decided by it.
fn over_members<T: Decide>(span: &Span<'_, T>, hit: Hit<T>, (point, members): (Point3<T>, T)) -> T {
    let Hit::On { t, .. } = hit else {
        return span.at(hit);
    };
    if one_member::<T>() {
        return t;
    }
    let carrier = span.carrier();
    let d = carrier.deriv(t);
    let from_pair = members / d.norm();
    let by = if carrier.as_line().is_some() || carrier.as_circle().is_some() {
        from_pair
    } else {
        let off = point - carrier.eval(t);
        let slope = d.norm_squared() - carrier.deriv2(t).norm() * off.norm();
        from_pair + d.dot(off).abs() / slope
    } * T::from_f64(2.0);
    // Added to `t` and not a hull about it, so that what `t` is of the
    // parameter stays known.
    t + (-by).enclosure_hull(by)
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
/// An end whose own ring is open is passed: read on the other span it is
/// held already, and off it, it is in no overlap.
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
                    open.passed();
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
/// at every member, with the one that stands for it ([`joined_to_ends`]). Two that one stands for are in one stretch, and the
/// halfway point is asked between the stretches' own edges.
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
    if points.len() < 2 {
        return Ok(());
    }
    let decided = |s: T, t: T| {
        geom_core::k_stats::param_order(MeetRead::Order, s, t)
            .map_err(|open| MeetFault::Escalated(open.erased()))
    };
    // Each by its place in the list, along `a`.
    let mut order: Vec<usize> = Vec::with_capacity(points.len());
    let (on_a, on_b) = (|k: usize| on[k][0].over, |k: usize| on[k][1].over);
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
        let half = ((t1 - on_a(*last)) + (on_a(*first) - t0)) * T::from_f64(0.5);
        let past = on_a(*last) + half - t1;
        let ta = past.select_le_zero(on_a(*last) + half, t0 + past);
        between.push((*last, *first, ta, on_b(*first)));
    }
    for (m, n, ta, tb) in between {
        let q = a.carrier().eval(ta);
        let on = match b.contact(q, tb, band) {
            Ok(None) => continue,
            Ok(Some(Hit::On { margin, .. })) => geom_core::Decided {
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
                    Ok(chord) => chord,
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

/// [`geom_core::k_stats::param_order`], `None` where an enclosure
/// straddles.
pub fn compare<N: geom_core::decision::Names, T: Decide>(
    name: N,
    s: T,
    t: T,
) -> Option<geom_core::Sign> {
    geom_core::k_stats::param_order(name, s, t).ok()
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
mod arc_held_rows;
#[cfg(test)]
mod either_way_rows;
#[cfg(test)]
mod end_rule_rows;
#[cfg(test)]
pub(crate) mod far_graze_rows;
#[cfg(test)]
mod far_pass_rows;
#[cfg(test)]
mod found_meeting_rows;
#[cfg(test)]
mod in_one_plane_rows;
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
mod one_curve_rows;
#[cfg(test)]
mod one_spline_fuzz;
#[cfg(test)]
mod one_spline_rows;
#[cfg(test)]
mod order_rows;
#[cfg(test)]
mod parallel_margin_rows;
#[cfg(test)]
mod placed_rows;
#[cfg(test)]
mod plane_rows;
#[cfg(test)]
mod ringed_question_rows;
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
mod two_projections_rows;
