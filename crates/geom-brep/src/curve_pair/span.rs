//! **A carrier span, its reading of a point against its ends, and the
//! point-on-span reading that composes it with the carrier's.**
//!
//! A [`Span`] is a carrier curve and a parameter interval on it, with no
//! topology attached: the part of the carrier an edge covers.
//!
//! **Two readings, one composition.** Whether a point is on a span is two
//! questions, each read at the point's foot over the span ([`Span::foot`],
//! [`geom::Curve3::foot_within`], found from the point and a seed as a step
//! of the question, so a foot is never another point's). Whether the point
//! lies on the carrier is the carrier's own reading
//! ([`geom::Foot::on_carrier`]): on by the foot's gap, or on a line and a
//! circle by the exact distance, off only by a lower bound on the distance
//! from the whole carrier. Where the foot sits against the span's ends is
//! this module's reading, [`Span::place`], which asks nothing of the whole
//! carrier. [`Span::read`] composes the two, once, and decides nothing of its
//! own; [`Span::contact`] is its answer as a side of a meeting (C5,
//! `crates/geom-brep/README.md`).
//!
//! **Two namings.** On a closed carrier (a circle, an ellipse, a spiric
//! oval) a parameter is named one of two ways, by what its reader forms
//! off it:
//! - a parameter read against the ends ([`Span::place_param`],
//!   [`Span::place_root`], and a foot's in [`Span::read`] and
//!   [`place_nearest`]) is named on the turn from the start
//!   ([`Span::on_turn`]), so no choice between two copies says which end a
//!   point is past, and no run passes the other end ("The root's run").
//!   That window's one tie is at the start, and no answer rests on it. A
//!   parameter or a root there is a point of the carrier, and the start's
//!   chord answers or refuses before a side is read. A foot's point can lie
//!   off the carrier, its chord past the band: there a side refuses, in
//!   every lane, whichever copy it is read on;
//! - a parameter that is read against no end is named within half a turn of
//!   the span's middle ([`Span::turn_about_middle`]), the copy nearest the span: one
//!   already decided inside it ([`Hit::On`], [`Span::witness_params`]), and
//!   one a polish starts from (`curve_pair::pose`). That window ties at the
//!   middle's antipode, past the span.
//!
//! **The place.** The foot's parameter is first named on the turn from the
//! start. Each end is read by the point's raw chord to the end's own point
//! (`SpanRead::EndChord`): zero puts the point at that end
//! ([`Place::End`]), whatever the foot. Past the band,
//! the side of each end is the sign of the foot's parameter distance `m`
//! from it, inside the span positive, metered by the carrier's greatest
//! speed (`SpanRead::EndSide`). A side that reads zero beside a
//! chord past the band escalates as their straddle
//! (`SpanRead::EndStraddle`).
//!
//! **The end rule** ([`Span::place_root`], C5's curve × face clause,
//! `crates/geom-brep/README.md`), the one statement of what an end owns,
//! which every reading of a point or a root against an end reads
//! (`end_rule`). A reader that also holds the end's vertex reads what
//! the vertex stands on by its own rows, and checks the two against each
//! other ([`crate::curve_face::ends_agree`]); neither decides the other:
//!
//! - a point whose chord to an end's point decides zero is at that end;
//! - a root joined to an end by a run of the carrier everywhere decided
//!   on the other object is that end's meeting, whatever its chord to the
//!   end and whichever side of the end it lies on. A root inside the span
//!   so joined to both ends is joined to neither: the span is then on the
//!   object from end to end, no end owns the root over the other, and it
//!   stands where its chords put it. A root in a closed span's gap joined
//!   to both is the meeting of each;
//! - any other point whose chord to an end is in the band's gap
//!   escalates on that chord.
//!
//! The run is the reader's to certify against its own object, since the
//! span holds none: the curve × face lane reads the surface's distance
//! over it ([`crate::curve_face::carrier_distance::run_reading`]), on, off
//! or neither ([`RunReading`]); a root whose place turns on a run read
//! neither way escalates over it ([`Span::place_root`]). A reader
//! with no object ([`Span::place_param`]: a bare parameter) or whose
//! object is the point itself ([`Span::place`]) has no run longer than
//! the chord, and reads the chords alone. Without the run's premise an
//! end would own its chord's whole ball, and a root `9.5ε` along from an
//! end the object stands `10.5ε` off would be lost to an end that holds
//! no meeting.
//!
//! **The root's run** ([`Span::place_root`]). A root's run to an end is
//! the arc of the carrier between them that passes no other end, the
//! same arc however the root's parameter is named. The root is read on
//! the turn from the start ([`Span::on_turn`]), a window cut at an end,
//! and its sides decide its region:
//! - inside the span, its runs are the span's two parts;
//! - past one end of an open carrier's span, it has one run, to that end;
//! - in a closed span's gap (past both ends, its start copy a turn back),
//!   its runs are the gap's two halves.
//!
//! A span of a whole turn leaves no gap: a root at its seam is inside,
//! beside its two ends, one point. Whether a closed span is a whole turn
//! is the turn rule's (`Period::whole_turn`, `SpanRead::WholeTurn`),
//! asked only where an undecided side would open a gap region.
//!
//! Where a side is undecided, the root is read in each region that side
//! allows (on a closed carrier at the start, on both copies, unless the
//! span is a whole turn), and the place is answered only where the
//! readings agree; otherwise it escalates on the side. A whole turn the
//! rule cannot settle escalates on the rule, the undecided sides on the
//! log beside it. Each certified run ([`EndRun`]) is the one door
//! a reader takes a joined root's extent from, so no extent rests on
//! which copy names the root.
//!
//! **A parameter a turn away.** At an enclosure scalar a parameter's copy
//! on the turn from the start is one name for the whole box, so part of a
//! box astride the start is named before it, and where the span leaves a
//! gap narrower than the box, some of that part is inside the span on the
//! copy a turn on. So on a closed carrier each end's side is the greater
//! of the parameter's own and its copy's a turn away against the other
//! end: the side of a parameter past the stop is also its copy a turn back
//! against the start. In the gap a closed span leaves, the stop's side is
//! then the distance to the nearer end, and it alone reads past, wherever
//! in the gap the parameter is.
//!
//! **Whether a point is on the span** ([`Span::place`]) is asked of its
//! distance from the span, and of no parameter: a searched foot's says
//! which stationary point the search landed on, over a box another than a
//! member's, and a line's or a circle's says where along the carrier the
//! point is, near the span or not. Of a point at no end:
//! - inside where the span is proved not past the band's escalation `Kε`
//!   from it (`SpanRead::Near`, DESIGN `[verdicts]`, the band);
//! - past where the whole span is decided past the band from it, past an
//!   end along the carrier or beside the span alike;
//! - undecided otherwise.
//!
//! On a line and a circle both read the point's distance from the span in
//! closed form ([`geom::Curve3::distance_within`]). On the other kinds the
//! proof is the gap at a foot over the span, a point of it, searched from
//! the seed or from the piece the walk keeps; and past is the piece walk
//! over the span ([`geom::Curve3::clear_of`]).
//!
//! **No box read inside holds a member read past.** A box read inside puts
//! each member within `Kε` of the span: its distance from the span, or
//! from a point of the span, is enclosed under `Kε`. A member read past is
//! more than `Kε` from every point of it. A piece the walk only keeps puts
//! a member within `(K + 1)ε`, and decides nothing.
//!
//! **A side needs a nearest foot.** Where a parameter lies against the
//! ends says where the point lies only where the parameter is the point's
//! own: the nearest point of a line or a circle
//! ([`geom::Foot::nearest`]), which [`place_nearest`] and an
//! undecided carrier read, or one the carrier reads the point on at
//! ([`Span::read`]). A joined end ([`Span::joined`])
//! is a vertex within the band's zero `ε` of the carrier's end, so a chord
//! to it past the band (`Kε`) puts the point past `(K − 1)ε` from the
//! carrier's end too: still past the zero, at every admitted `K`.
//!
//! A span whose ends are no vertex — a closed edge whose start is not a
//! vertex of its own, [`Span::endless`] — has no end to be near: every
//! foot is inside it, the whole carrier's.
//!
//! **The composition** ([`Span::read`]). The end rule is read first, and
//! where it answers nothing else is: a point at an end is
//! [`Reading::End`] whatever its carrier reads, so the carrier is not
//! asked, at any scalar. (Its gap at the foot can read zero at a point
//! scalar and be undecided at an enclosure, and the answer rests on
//! neither.) Of a point at no end, one the carrier reads off is
//! off the span ([`Reading::Off`]) wherever its foot sits, so no side of
//! an end is read. No end can be within the band of a point the whole
//! carrier is past the band from: the chord to an end is at least the
//! distance to the carrier, less the end's own distance off it, which is
//! zero for the carrier's own end and at most the band's zero `ε` for a
//! joined one ([`Span::joined`]). A point more than `Kε` off the carrier
//! is then more than `(K − 1)ε` from any end, past the zero at every
//! admitted `K`. That holds exactly, and certified at an enclosing
//! scalar; at a point scalar it holds where rounding stays
//! inside the band's gap, which is the session's admissible box (D4 ¶4)
//! and not beyond it (a circle of radius 1e8 read at ε = 1e-9 can read
//! an end point off). And a foot need not be defined to say so: on a
//! circle's axis every parameter is a foot, and the one found is the
//! seed turned by the signs of two zeros ([`geom::Curve3::foot`]), so a
//! place read there would decide sides of a half turn the point does not
//! have. Where the carrier reads the point on, its parameter is certified
//! and places it: a searched foot over the span is a point of the span,
//! so the point is on it ([`Reading::On`]), and any other parameter reads
//! its own sides. Where the carrier is undecided the point is off the span
//! where its nearest point is past an end, or on a searched kind where the
//! walk over the span clears it: past, the point is off the span whatever
//! the carrier read, since no answer to it puts the point on the span.
//! Otherwise the reading refuses on the carrier. Whether a point past the span
//! lies on the carrier is the whole carrier's question
//! ([`geom::Curve3::on_carrier`]), asked by a reader that needs it. A place
//! the band cannot read is a refusal, the place's, with the carrier's
//! beside it where that refused too ([`SpanRefusal`]).
//!
//! **The record** ([`Span::read`], [`Span::place`]). Each is one question
//! read by several readings, and which of them answers differs between a
//! box and its witness: a gap that reads zero at a point is undecided
//! over a box a little wider than the zero, and the point is past the
//! span in both. So each records its answer once, through the reader door
//! (ERROR-DESIGN E6), and no reading of it: on or off
//! (`SpanRead::On`), within the ends or past them
//! (`SpanRead::Within`), and where on it (`SpanRead::At`).
//! The parameter and the margin handed back beside it are values: the
//! foot is the search's, the same whichever reading answers, and a
//! parameter that is a restart's instead (`geom`'s `Foot::on_carrier`) is said to be
//! (`SpanRead::Restarted`).

use geom::cover::Cover;
use geom::{CarrierEscalation, CarrierRefusal, Clearance, Curve3, Foot, FootParam, OnCarrier};
use geom_core::SizedPass;
use geom_core::decision::Escalation;
use geom_core::k_stats::{
    self, Answer, Answered, AttemptEnd, Says, Value, decide_reported, straddle,
};
use geom_core::solved::Reach;
use geom_core::{Band, Decide, Indeterminate, InfSpeed, Margin, MarginDiag, Point3, Real, Sign};
use geom_core::{Decided, SupSpeed};

use crate::curve_face::carrier_distance::{Run, RunReading};

geom_core::decisions! {
    /// Where a point of an edge's carrier stands on the edge's span.
    pub enum SpanRead {
        /// A piece is the wider half, and is split.
        WindowHalve,
        /// The carrier's speed is bounded.
        WindowSpeed,
        /// A piece stands off the point.
        WindowClear,
        /// A point lies on the span, whichever reading answers.
        On,
        /// A point stands within the span's ends or past them, whichever
        /// reading answers.
        Within,
        /// Where on the span the point stands: at its start, inside or at
        /// its end.
        At,
        /// The parameter a point is read on at is a restart's.
        Restarted,
        /// The span is proved near a point.
        Near,
        /// The whole span stands off a point.
        Clear,
        /// A point's nearest point of a circle stands on an arc of it,
        /// whichever reading answers.
        ArcNearest,
        /// A point stands off a circle's axis, where every parameter is
        /// as near.
        ArcNoAngle,
        /// Which side of the span's end a parameter lies.
        EndSide,
        /// A parameter's side of the end and its chord to it
        /// disagree.
        EndStraddle,
        /// A point stands off the span's end, the span's other end among
        /// them ([`Span::own_end`]).
        EndChord,
        /// A point past the end stands within the band of the span.
        PastStraddle,
        /// A run past the end stands off it.
        PastReach,
        /// A run's end lies past the span's.
        RunEnd,
        /// A run's reach past the end and its chord to it disagree.
        PastReachStraddle,
        /// The span is a whole turn.
        WholeTurn,
        /// The span's two bounds decide its turn apart.
        WholeTurnStraddle,
    }
}

/// **Whether [`Span::window_near`]'s walk halves a piece it did not
/// clear**: its reach chosen past `reach`, the member's ball's radius
/// and the escalation. Off the log ([`k_stats::steer`], ledger row F37),
/// and not a `<`: a kept piece only widens the window, which holds every
/// member's either way. **At a tie the piece is kept**.
pub(super) fn halves<T: Decide>(piece: T, reach: T) -> bool {
    match k_stats::steer(SpanRead::WindowHalve, Margin::of(piece - reach), "F37") {
        k_stats::Pick::Positive => true,
        k_stats::Pick::Negative | k_stats::Pick::Tie => false,
    }
}

/// A carrier and a parameter interval on it (module docs).
#[derive(Clone, Copy)]
pub struct Span<'a, T: Real> {
    carrier: &'a Curve3<T>,
    t0: T,
    t1: T,
    /// The points of the ends at `t0` and `t1`: the carrier's, evaluated
    /// once, or the vertex a caller names ([`Span::joined`]).
    ends: (Point3<T>, Point3<T>),
    ended: bool,
    /// The carrier's greatest speed.
    hi: SupSpeed<T>,
}

/// **Where the point of a whole circle nearest `q` lies against its arc
/// over `params`** (module docs, "A side needs a nearest foot"): at an end
/// where `q` is, inside, or past an end, however far `q` stands off the
/// circle. It is not whether `q` is on the arc ([`Span::place`]).
///
/// # Errors
///
/// A chord or a side in the band's gap; and where `q`'s direction about the
/// axis has no angle to read, `q`'s distance from the circle, which is
/// every point's (`SpanRead::ArcNoAngle`).
pub fn place_nearest<T: Decide>(
    circle: geom::Circle<T>,
    params: (T, T),
    q: Point3<T>,
    band: Band,
) -> Result<Place, Indeterminate> {
    let carrier = Curve3::Circle(circle);
    let span = Span::new(&carrier, params);
    let steps = || {
        let chords = match span.end_rule(q, band) {
            EndRule::At(which, _) => return Ok(Place::End(which)),
            EndRule::Apart(chords) => chords,
        };
        match carrier.nearest(q, geom::mid_param(params.0, params.1)) {
            geom::Nearest::At(t) => Ok(span.param_place(t, chords, band)?.into()),
            geom::Nearest::Every { clearance } => {
                let row = SpanRead::ArcNoAngle;
                let off = decide_reported(row, Margin::of(clearance), band)
                    .map_err(Escalation::erased)?;
                let passes = geom_core::SizedPass::Negative;
                Err(k_stats::gate_rejection(row, off, band, passes).erased())
            }
            geom::Nearest::Unread => unreachable!("a circle's nearest point is in closed form"),
        }
    };
    Span::<T>::asked(
        SpanRead::ArcNearest,
        || steps().map(Answered::<_, ()>::bare),
        |why: &Indeterminate| CarrierRefusal::from(*why),
    )
    .map(|read| read.answer)
}

/// One end of a span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanEnd {
    /// The end at the span's first parameter.
    Start,
    /// The end at its last.
    Stop,
}

/// **Which speed bound [`Span::end_gap`] meters a gap at**: the one whose
/// reading the caller will act on is sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GapMeter {
    /// The inf over the gap: a decided `Positive` or `Negative` is sound,
    /// its `Zero` is not "at the end": it reaches up to the band times the
    /// ratio of the sup to the inf over the gap's window, which is the
    /// window's ratio, not the whole carrier's.
    Clear,
    /// The sup over the gap: a decided `Zero` is within the band of the
    /// end, in arc and in chord.
    Within,
}

/// Where [`Span::place`] puts a point's foot against the span's ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Inside the span, clear of both its ends.
    Inside,
    /// The point within the band of this end's point.
    End(SpanEnd),
    /// Off the span, clear of it, past an end or beside it
    /// ([`Span::place`]); or, of a parameter, past an end.
    Past,
}

/// Whether a run of the carrier about a point lies past the span
/// ([`Span::past_by`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PastBy {
    /// The point is not read past the span, or the span has no ends.
    Not,
    /// Past the span, and the whole run clear of both ends.
    Clear,
    /// Past the span, the run's reach to an end in the band's gap of the
    /// chord to it (`SpanRead::PastReachStraddle`), or that reach
    /// itself undecided.
    Near(Indeterminate),
}

/// **Where a member's own place lies beside the one that a box names**: every
/// place on a curve says which, so that one a search found cannot pass for one
/// that holds them all.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(any(test, feature = "test-support"), derive(PartialEq))]
pub enum Members {
    /// In the parameter, which encloses each member's own: a closed form's, a
    /// root solved over the box, a span's own end.
    Enclosed,
    /// As far from it along the curve as this, in metres: a search's reach, a
    /// touch's spread, a polished pair's window. One that bounds nothing says that
    /// nothing is known of a member's.
    Within(Reach),
}

/// It hides no choice: what is read by it is decided, or bounds more.
impl Value for Members {}

impl Members {
    /// Of a foot's search, whose reach is `None` where no other place is a
    /// candidate for it ([`geom::Sought`], [`OnCarrier::On`]).
    pub(super) fn of_search(reach: Option<Reach>) -> Self {
        reach.map_or(Self::Enclosed, Self::Within)
    }

    /// The two together, for a place read beside another.
    #[must_use]
    pub(super) fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Within(a), Self::Within(b)) => Self::Within(a.plus(b)),
            (one, Self::Enclosed) | (Self::Enclosed, one) => one,
        }
    }

    /// The closer of two that both hold.
    #[must_use]
    pub(super) fn closer(self, other: Self) -> Self {
        match (self, other) {
            (Self::Within(a), Self::Within(b)) => Self::Within(a.either(b)),
            (Self::Enclosed, _) | (_, Self::Enclosed) => Self::Enclosed,
        }
    }
}

/// A point on a span, as [`Span::contact`] reads it: what a meeting holds
/// on each side.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(any(test, feature = "test-support"), derive(PartialEq))]
pub enum Hit<T> {
    /// On the carrier and inside the span.
    On {
        /// The parameter, on the turn about the span's middle.
        t: T,
        /// The on-carrier reading's margin.
        margin: MarginDiag,
        /// Where a member's own lies, over a box.
        members: Members,
    },
    /// Within the band of this end's point.
    End(SpanEnd),
}

impl<T> Hit<T> {
    /// The same place, its parameter carrying what `t` does.
    pub(super) fn moved_to(self, t: T) -> Self {
        match self {
            Self::On {
                margin, members, ..
            } => Self::On { t, margin, members },
            Self::End(end) => Self::End(end),
        }
    }

    /// The same place, a member's as much as `more` farther from it.
    #[must_use]
    pub(super) fn reaching(self, more: Members) -> Self {
        match self {
            Self::On { t, margin, members } => Self::On {
                t,
                margin,
                members: members.and(more),
            },
            Self::End(end) => Self::End(end),
        }
    }
}

/// What [`Span::read`] makes of a point: the two readings composed.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(any(test, feature = "test-support"), derive(PartialEq))]
pub enum Reading<T> {
    /// On the carrier and inside the span.
    On {
        /// The parameter, on the turn about the span's middle.
        t: T,
        /// The on-carrier reading's margin.
        margin: MarginDiag,
        /// As [`Hit::On`]'s.
        members: Members,
    },
    /// Within the band of this end's point.
    End(SpanEnd),
    /// Off the span. Whether the point lies on the carrier is the whole
    /// carrier's own question ([`Curve3::on_carrier`]), not the span's: a
    /// box and its witness can prove a point off by different readings.
    Off,
}

/// **What [`Span::read`] answers**: [`Reading`] without the values it
/// hands back, since an answer holds nothing the record does not
/// ([`Answer`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Spot {
    /// Where on the span the point is; [`Place::Past`] is off it.
    place: Place,
    /// The carrier's ([`OnCarrier::On`]): the parameter handed back is the
    /// walk's kept piece's foot and not the span's own.
    restarted: bool,
}

impl Spot {
    const fn at(place: Place) -> Self {
        Self {
            place,
            restarted: false,
        }
    }
}

/// A point's place on a span: `Zero` on it, `Positive` off it.
const SPAN_ON: SpanRead = SpanRead::On;
/// A foot's place against a span's ends: `Zero` within them, `Positive`
/// past them.
const SPAN_WITHIN: SpanRead = SpanRead::Within;

/// Where on a span a point stands (`SpanRead::At`): `Negative` at
/// its start, `Zero` inside it (`None`), `Positive` at its stop.
const fn at_verdict(end: Option<SpanEnd>) -> Option<(geom_core::Predicate, Sign)> {
    let at = match end {
        Some(SpanEnd::Start) => Sign::Negative,
        None => Sign::Zero,
        Some(SpanEnd::Stop) => Sign::Positive,
    };
    Some((SpanRead::At.erased(), at))
}

impl Answer for Place {
    /// Within the span's ends or past them, and within them where
    /// ([`at_verdict`]).
    fn says(self) -> Says {
        let (sign, at) = match self {
            Self::Past => (Sign::Positive, None),
            Self::Inside => (Sign::Zero, at_verdict(None)),
            Self::End(end) => (Sign::Zero, at_verdict(Some(end))),
        };
        Says {
            sign,
            beside: [at, None],
        }
    }
}

impl Answer for Spot {
    /// The place's verdicts, and whether the parameter is a restart's
    /// (`SpanRead::Restarted`).
    fn says(self) -> Says {
        let Says {
            sign,
            beside: [at, _],
        } = self.place.says();
        let restarted = self
            .restarted
            .then_some((SpanRead::Restarted.erased(), Sign::Positive));
        Says {
            sign,
            beside: [at, restarted],
        }
    }

    fn carries(self) -> bool {
        self.place == Place::Inside
    }
}

/// **The walk over a span, read at most once per reading** (module docs,
/// "The composition"): the piece walk over the span
/// ([`Curve3::clear_of`]), run the first time a step of the reading asks
/// for it and carried to the next, so the span's early clearance in
/// [`Span::read`] and a restart's `Past` share one walk. Its record is spliced by a step whose answer rests on it
/// ([`Self::rests`]) and superseded otherwise ([`Self::done`]).
struct Walk {
    read: Option<Result<Clearance, CarrierRefusal>>,
    open: k_stats::OpenRuns,
}

impl Walk {
    fn new() -> Self {
        Self {
            read: None,
            open: k_stats::OpenRuns::default(),
        }
    }

    /// The walk over `span` from `q`, run on the first ask.
    fn of<T: Decide>(
        &mut self,
        span: &Span<'_, T>,
        q: Point3<T>,
        band: Band,
    ) -> Result<Clearance, CarrierRefusal> {
        let Self { read, open } = self;
        *read
            .get_or_insert_with(|| open.hold(|| span.carrier.clear_of(q, (span.t0, span.t1), band)))
    }

    /// Whether the walk clears `q`: a walk that cannot run clears nothing.
    fn clears<T: Decide>(&mut self, span: &Span<'_, T>, q: Point3<T>, band: Band) -> bool {
        matches!(self.of(span, q, band), Ok(Clearance::Clear))
    }

    /// The answer rests on the walk: its record is spliced.
    fn rests(&mut self) {
        core::mem::take(&mut self.open).stands();
    }

    /// The reading is done: where it answered past the walk, `why` the
    /// answer does not rest on what the walk left undecided.
    fn done(self, why: &'static str) {
        self.open.passed(why);
    }
}

/// **Why [`Span::read`] refused**: which of its two readings refused,
/// each refusal its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpanRefusal {
    /// The place read the foot inside the span, and the carrier's
    /// reading refused.
    Carrier(CarrierRefusal),
    /// The place against the span's ends refused, and the carrier read.
    Place(CarrierRefusal),
    /// The place against the span's ends refused, and so did the
    /// carrier's reading: the carrier's refusal, which the answer is
    /// ranked by ([`Self::refused`]).
    Both(CarrierRefusal),
}

impl SpanRefusal {
    /// **The refusal the answer is ranked by**: the one reading's that
    /// refused, and the carrier's where both did. A place presupposes the
    /// point on the carrier, so where the carrier is undecided the
    /// place's refusal is a question about a point the carrier may not
    /// hold.
    #[must_use]
    pub const fn refused(&self) -> CarrierRefusal {
        match self {
            Self::Carrier(refused) | Self::Place(refused) | Self::Both(refused) => *refused,
        }
    }

    /// The band's escalation this refusal is ranked by
    /// ([`Self::refused`], [`CarrierRefusal::escalation`]).
    ///
    /// # Errors
    ///
    /// [`geom::PieceWalkRefusal`]: the refusal is no escalation.
    pub fn escalation(&self) -> Result<Indeterminate, geom::PieceWalkRefusal> {
        self.refused().escalation()
    }
}

impl<T> Reading<T> {
    /// The reading as a side of a meeting, or `None` off the span.
    pub fn hit(self) -> Option<Hit<T>> {
        match self {
            Self::On { t, margin, members } => Some(Hit::On { t, margin, members }),
            Self::End(which) => Some(Hit::End(which)),
            Self::Off => None,
        }
    }
}

/// What the ends say of a point ([`Span::ends_place`]): inside, at an
/// end with its chord ([`EndRule::At`]), or past an end with
/// that end's chord and its side decided negative, for the caller to
/// stand on.
enum EndsPlace {
    Inside,
    End(SpanEnd, Decided),
    Past(Decided),
}

/// Which side of the span's ends a point at neither lies.
#[derive(Clone, Copy, PartialEq)]
enum ApartPlace {
    /// Inside the span.
    Inside,
    /// Past an end of it.
    Past,
}

impl From<ApartPlace> for Place {
    fn from(at: ApartPlace) -> Self {
        match at {
            ApartPlace::Inside => Self::Inside,
            ApartPlace::Past => Self::Past,
        }
    }
}

/// Neither end near the point, both `chords` decided past the band: inside
/// as far as the ends say.
fn clear_of_ends(chords: [Result<Decided, Indeterminate>; 2]) -> Result<ApartPlace, Indeterminate> {
    let [start, stop] = chords;
    start?;
    stop?;
    Ok(ApartPlace::Inside)
}

/// The chords' answer (module docs, "The end rule").
enum EndRule {
    /// At this end, by its chord, decided zero.
    At(SpanEnd, Decided),
    /// At no end: each end's chord as it read, start then stop, past the
    /// band or in its gap. Which gap chord escalates is the reader's.
    Apart([Result<Decided, Indeterminate>; 2]),
}

/// **Where the end rule puts a root of the carrier**
/// ([`Span::place_root`]; module docs, "The end rule").
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RootPlace<T> {
    /// Inside the span, clear of both its ends.
    Inside,
    /// Within the band of this end's point, by its chord.
    End(SpanEnd),
    /// The meeting of each end a run of the carrier everywhere decided on
    /// the reader's object joins it to, whatever the root's chord to the
    /// end: one end, or both for a root in a closed span's gap. The run
    /// is read on the object the reader's certificate reads and on
    /// nothing else: a reader whose object is a carrier owes its own
    /// reading of a face's trim over the run.
    Joined(Joins<T>),
    /// Past the span, clear of both its ends.
    Past,
}

/// **Why [`Span::place_root`] could not place a root.**
#[derive(Clone, Copy, Debug)]
pub enum RootUnplaced<T> {
    /// An end's chord, or a side, in the band's gap, or the turn rule
    /// undecided (the chords' and sides' reading).
    Band(RootGap),
    /// The place turns on a run read neither on nor off
    /// ([`RunReading::Uncertified`], [`RunReading::EndInGap`]): that
    /// reading's diagnosis, or `None` where its certificate ran out, and
    /// the hull of every such run, ascending (its parameters on the copy
    /// each was read on).
    Run(Option<RootGap>, (T, T)),
}

/// **The reading in the band's gap a root's place is refused on**, and
/// whose it is.
#[derive(Clone, Copy, Debug)]
pub enum RootGap {
    /// The root's: its chord to an end, its side, its turn, or a run's
    /// point that is not the run's end.
    Root(Indeterminate),
    /// The span's end's own point, in the gap of what the runs are read
    /// against ([`RunReading::EndInGap`]): no run joins a root to that end
    /// until the end is decided, wherever the root is moved to.
    End(SpanEnd, Indeterminate),
}

impl RootGap {
    /// The reading.
    #[must_use]
    pub const fn diag(self) -> Indeterminate {
        match self {
            Self::Root(diag) | Self::End(_, diag) => diag,
        }
    }
}

/// **What a root's place says**, compared between readings of its runs
/// ([`Span::place_root`]): joined to which ends, inside, past, or at an
/// end by its chord; `None` where the place is undecided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RootShape {
    Joined { start: bool, stop: bool },
    Inside,
    Past,
    End(SpanEnd),
}

impl RootShape {
    /// What `place` says.
    fn of_place<T: Copy>(place: &RootPlace<T>) -> Self {
        match place {
            RootPlace::Joined(joins) => Self::Joined {
                start: joins.start.is_some(),
                stop: joins.stop.is_some(),
            },
            RootPlace::Inside => Self::Inside,
            RootPlace::Past => Self::Past,
            RootPlace::End(end) => Self::End(*end),
        }
    }

    /// What a reading says, or `None` where it is undecided.
    fn of<T: Copy>(place: &Result<RootPlace<T>, Indeterminate>) -> Option<Self> {
        place.as_ref().ok().map(Self::of_place)
    }
}

/// **A root's certified run to one end** ([`RootPlace::Joined`]): the
/// root's parameter on the copy the run is read from, and the run, the
/// parameters from it to the end's, ascending. The one door every reader
/// takes a joined root's extent from (module docs, "The root's run").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EndRun<T> {
    /// The root's parameter, named on the copy the run to this end (the
    /// end it is held under in [`Joins`]) is read from.
    pub at: T,
    /// The run, ascending.
    pub run: (T, T),
}

/// The ends a root is joined to, each with its run: at least one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joins<T> {
    start: Option<EndRun<T>>,
    stop: Option<EndRun<T>>,
}

impl<T: Copy> Joins<T> {
    /// The run to `end`, where the root is joined to it.
    #[must_use]
    pub fn get(&self, end: SpanEnd) -> Option<EndRun<T>> {
        match end {
            SpanEnd::Start => self.start,
            SpanEnd::Stop => self.stop,
        }
    }

    /// Each joined end with its run, start first.
    pub fn ends(&self) -> impl Iterator<Item = (SpanEnd, EndRun<T>)> + '_ {
        [SpanEnd::Start, SpanEnd::Stop]
            .into_iter()
            .filter_map(|end| self.get(end).map(|run| (end, run)))
    }
}

/// A run [`Span::place_root`] read three ways: by its end and its copy's
/// turn, its parameters, and what it read.
type ThreeWayRun<T> = ((SpanEnd, i32), Run<T>, RunReading);

/// The runs `Span::place_root_by` has asked joined or not, by end and
/// copy turn, each its certified run where joined.
type RunsJoined<T> = Vec<((SpanEnd, i32), Option<EndRun<T>>)>;

/// **The copies a region reads a root's runs from**: the turns from the
/// root's naming on the turn from the start (`Span::on_turn`) its run to
/// each end is read at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Copies {
    /// The turns the run to the start is read at.
    start: i32,
    /// The turns the run to the stop is read at.
    stop: i32,
}

impl Copies {
    /// Both runs from the root's own naming.
    const OWN: Self = Self { start: 0, stop: 0 };
    /// In the gap: the start's copy a turn back.
    const GAP: Self = Self { start: -1, stop: 0 };
    /// In the gap a turn up, the root within the band of the start.
    const GAP_UP: Self = Self { start: 0, stop: 1 };
    /// Inside a turn back, the root within the band of the start from the
    /// gap.
    const INSIDE_BACK: Self = Self {
        start: -1,
        stop: -1,
    };
}

/// Where a root's sides put it ([`Span::place_root`]; module docs, "The
/// root's run"), and so which runs it has.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Region {
    /// Inside the span: a run to each end, the span's two parts.
    Inside,
    /// Past the start only (an open carrier): one run, to the start.
    PastStart,
    /// Past the stop only (an open carrier): one run, to the stop.
    PastStop,
    /// In a closed span's gap: a run to each end, the gap's two halves.
    Gap,
}

/// **A parameter named on its span's turn from the start**
/// ([`Span::on_turn`]), as [`Span::past_side`] reads one against the ends.
/// Named once: on the turn's upper half the naming moves it by a rounding.
#[derive(Clone, Copy)]
struct OnTurn<T>(T);

/// The side of one end a foot lies on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    /// Inside the span, clear of this end.
    Clear,
    /// Outside the span past this end, clear of it.
    Past,
}

impl<'a, T: Decide> Span<'a, T> {
    /// The span of `carrier` over `(t0, t1)`, its greatest speed
    /// ([`geom::carrier_speed::speed_sup`]) and its end points read
    /// once.
    pub fn new(carrier: &'a Curve3<T>, (t0, t1): (T, T)) -> Self {
        Self {
            carrier,
            t0,
            t1,
            ends: (carrier.eval(t0), carrier.eval(t1)),
            ended: true,
            hi: geom::carrier_speed::speed_sup(carrier),
        }
    }

    /// **The same span on its carrier run back**: `back` is a carrier whose
    /// point at `t` is this one's at `−t`. A span's parameters rise, so its
    /// start there is this span's stop, and its stop this span's start; the
    /// greatest speed is this span's own.
    pub(super) fn run_back<'c>(&self, back: &'c Curve3<T>) -> Span<'c, T> {
        Span {
            carrier: back,
            t0: T::zero() - self.t1,
            t1: T::zero() - self.t0,
            ends: (self.ends.1, self.ends.0),
            ended: self.ended,
            hi: self.hi,
        }
    }

    /// The same span with no ends: a closed edge whose start is no vertex
    /// of its own, so its end point is its interior too.
    #[must_use]
    pub fn endless(self) -> Self {
        Self {
            ended: false,
            ..self
        }
    }

    /// **The same span with `which` end's point named `point`**: the
    /// stored point of the vertex the caller's topology ends it at. Two
    /// spans so named at one vertex meet there because their ends are one
    /// point (C5's premise, `crates/geom-brep/README.md`): each carrier's
    /// own end lies within `band`'s zero of a vertex its endpoint
    /// certificate reads Zero, so two carriers' ends there can lie up to
    /// twice that apart, in the band of each other. The span itself
    /// reads no topology; the caller holds it.
    ///
    /// In debug builds, panics where `point` is not within `band` of the
    /// carrier's own `which` end: a caller naming the ends in the wrong
    /// order, or a point that is no vertex of the edge.
    #[must_use]
    pub fn joined(self, which: SpanEnd, point: Point3<T>, band: Band) -> Self {
        debug_assert!(
            (point - self.end(which).1)
                .norm()
                .point_value()
                .is_none_or(|off| off <= band.escalate()),
            "{which:?} end named off its carrier's end"
        );
        let ends = match which {
            SpanEnd::Start => (point, self.ends.1),
            SpanEnd::Stop => (self.ends.0, point),
        };
        Self { ends, ..self }
    }

    /// **The part of the span from its `keep` end to its parameter `at`**:
    /// the kept end's point as the span names it, the cut's the carrier's
    /// own, the rate bounds the span's.
    pub(super) fn cut(&self, keep: SpanEnd, at: T) -> Self {
        let p = self.carrier.eval(at);
        match keep {
            SpanEnd::Start => Self {
                t1: at,
                ends: (self.ends.0, p),
                ..*self
            },
            SpanEnd::Stop => Self {
                t0: at,
                ends: (p, self.ends.1),
                ..*self
            },
        }
    }

    /// The points at the span's first and last parameters, as the span
    /// names them ([`Self::joined`]); an endless span's are its seam.
    pub(super) fn end_points(&self) -> (Point3<T>, Point3<T>) {
        self.ends
    }

    /// Whether the span has ends: `false` for [`Self::endless`].
    pub fn ended(&self) -> bool {
        self.ended
    }

    /// The carrier.
    pub fn carrier(&self) -> &'a Curve3<T> {
        self.carrier
    }

    /// **The parameter interval**: the span's one door to its first and
    /// last parameters, which on an endless span are its seam and no end.
    pub fn params(&self) -> (T, T) {
        (self.t0, self.t1)
    }

    /// **The span's ends**, each its parameter and its point, the start
    /// first: both ends of an ended span, and none of an endless one,
    /// whose first and last parameters are a seam in its interior. The
    /// span's one door to its end points.
    pub fn ends(&self) -> impl Iterator<Item = (T, Point3<T>)> {
        let n = if self.ended { 2 } else { 0 };
        [(self.t0, self.ends.0), (self.t1, self.ends.1)]
            .into_iter()
            .take(n)
    }

    /// `which` end's parameter and point, as [`Self::ends`] holds them,
    /// read only where the span is known to have ends.
    pub(super) fn end(&self, which: SpanEnd) -> (T, Point3<T>) {
        match which {
            SpanEnd::Start => (self.t0, self.ends.0),
            SpanEnd::Stop => (self.t1, self.ends.1),
        }
    }

    /// Where `hit` sits on the span's carrier: its parameter, or its
    /// end's.
    pub fn at(&self, hit: Hit<T>) -> T {
        match hit {
            Hit::On { t, .. } => t,
            Hit::End(which) => self.end(which).0,
        }
    }

    /// **How far `t` stands inside the span from one of its ends, in
    /// metres**: the one door for a parameter's gap from a span's end.
    ///
    /// The gap is `t − t0` from the start and `t1 − t` from the stop, so it
    /// is positive inside the span and negative past that end. It is
    /// metered at a bound on the carrier's speed over the gap itself
    /// ([`geom::carrier_speed::speed_inf_between`] and its twin above), never at the speed at `t`
    /// alone, which bounds no arc over the gap. Which bound is the reader's
    /// to name:
    /// - [`GapMeter::Clear`] meters at the inf: it under-reads the arc, so
    ///   a decided `Positive` ("clear inside") or `Negative` ("clear past")
    ///   is sound, and its `Zero` reaches up to the band times the window's
    ///   sup-to-inf ratio in arc, so no reader may take it as "at the end".
    /// - [`GapMeter::Within`] meters at the sup: it over-reads the arc, so
    ///   a decided `Zero` is within the band in arc, and so in chord, of the
    ///   end.
    ///
    /// Whether `t` is AT an end is [`Self::place_param`]'s question, read
    /// by the chord to the end's point; this door is for a reader that
    /// needs the gap's size against the band.
    ///
    /// **Its premise is the caller's naming**: `t` at or past the span's start,
    /// a turn on at most (`Period::at_or_above(t, t0)`), not about the span's
    /// middle. A box named so can still run past `t0 + P`, and its members there
    /// stand on the copy a turn back. Where a closed carrier's `t` is not shown
    /// short of `t0 + P` the gap is that of both copies (`Period::copies_from`),
    /// so neither side of an end is decided over a member there. A point is
    /// always short of it. **A box astride the start itself is the caller's to
    /// read there first**: its members before the start are named a turn on, past
    /// the stop, which the stop's gap alone does not say. A caller that names `t`
    /// otherwise owes the copy reading ([`Self::place_param`] holds it).
    #[must_use]
    pub fn end_gap(&self, t: T, end: SpanEnd, meter: GapMeter) -> Margin<T> {
        let t = (self.carrier.period()).map_or(t, |turn| turn.copies_from(t, self.t0));
        self.end_gap_widened(t, end, T::zero(), meter)
    }

    /// [`Self::end_gap`] from the end moved outward by `by`, a parameter
    /// step: `t − (t0 − by)` or `(t1 + by) − t`, metered over the window
    /// from `t` to that widened end. A reader that grants a candidate a
    /// reach past the span's ends (a graze's root within `δ` of its
    /// extremum) asks it.
    #[must_use]
    pub fn end_gap_widened(&self, t: T, end: SpanEnd, by: T, meter: GapMeter) -> Margin<T> {
        let (at, gap) = match end {
            SpanEnd::Start => {
                let at = self.t0 - by;
                (at, t - at)
            }
            SpanEnd::Stop => {
                let at = self.t1 + by;
                (at, at - t)
            }
        };
        use geom::carrier_speed::{speed_inf_between, speed_sup_between};
        match meter {
            GapMeter::Clear => Margin::metered(gap, speed_inf_between(self.carrier, t, at)),
            GapMeter::Within => Margin::metered_sup(gap, speed_sup_between(self.carrier, t, at)),
        }
    }

    /// The carrier's least speed, read when asked: few readers of a span
    /// ask it. On a spline it is read off the cuts that [`Self::speed_sup`]
    /// took ([`geom::carrier_speed::speed_range`]).
    pub fn speed_inf(&self) -> InfSpeed<T> {
        geom::carrier_speed::speed_inf(self.carrier)
    }

    /// The carrier's greatest speed.
    pub fn speed_sup(&self) -> SupSpeed<T> {
        self.hi
    }

    /// **Where on the span a meeting with a member can lie**: an
    /// interval of the span's parameters outside which no point of the
    /// span stands within the band's escalation of `member`, the
    /// member's cover. On a line, the cover's range along it
    /// ([`Cover::range_along`]) widened by the escalation either way,
    /// within the span. On any other carrier, the hull of the pieces of
    /// the carrier's piece walk not decided farther than the escalation
    /// from the cover's ball ([`Cover::ball`]); the whole span where the
    /// walk cannot run, or for a member with no cover (`None`).
    pub fn window_near(&self, member: Option<&Cover<T>>, band: Band) -> (T, T) {
        let Some(cover) = member else {
            return self.rising();
        };
        let Curve3::Line(geom::Line { origin, dir }) = self.carrier else {
            return self.pieces_near(cover, self.rising(), band);
        };
        let (near, far) = cover.range_along(*origin, dir.get());
        let reach = band.escalate_width().at::<T>() * dir.get().norm();
        let per = dir.get().norm_squared();
        (
            self.hold((near - reach) / per),
            self.hold((far + reach) / per),
        )
    }

    /// **The part of `edge` where a meeting with this span can lie**, as an
    /// interval of the edge's parameters outside which no point of the edge
    /// is both within the band's escalation of the span's line and beside the
    /// span. An edge as long as the span may come near it at one place only,
    /// and is no reason to leave the rest of the span unread. `None` where no
    /// point of the edge is, so that no part of it can. Against a span on any
    /// other carrier, the whole edge.
    ///
    /// From each end of `edge`, pieces are cleared where they are proved
    /// past the escalation from the line, or past an end of the span (a proof's
    /// inequality, on the piece's own cover), and halved down to a fraction of
    /// the zero band. A piece kept wider only widens the part.
    pub fn part_beside(&self, edge: &Span<'_, T>, band: Band) -> Option<(T, T)> {
        let Curve3::Line(line) = self.carrier else {
            return Some(edge.rising());
        };
        let near = |from| edge.nearest_part((line, self.rising()), from, band);
        let (first, last) = near(SpanEnd::Start).zip(near(SpanEnd::Stop))?;
        Some((first.0, last.1))
    }

    /// The first piece of the span from its end `from` that is not proved past
    /// the escalation from `line`, or past an end of the stretch `over` of it
    /// ([`Self::part_beside`]); `None` where every piece is.
    fn nearest_part(
        &self,
        (line, over): (&geom::Line<T>, (T, T)),
        from: SpanEnd,
        band: Band,
    ) -> Option<(T, T)> {
        // Each halving leaves one piece more to read, so this many reads
        // carry a span of the session's box down to its band.
        // work-bound: cap — the piece in hand is kept whole, so the part is wider and a run beside it may be left unread
        const MOST: usize = 256;
        let reach = band.escalate_width().at::<T>();
        let fine = band.zero_width().at::<T>() * T::lit(geom_core::lit!(0.25));
        let (origin, dir) = (line.origin, line.dir.get());
        let clears = |m: T| {
            let read = k_stats::prove(SpanRead::WindowClear, Margin::of(m));
            matches!(read, Ok(Sign::Positive))
        };
        let mut left = vec![self.rising()];
        let mut reads = 0;
        while let Some((lo, hi)) = left.pop() {
            reads += 1;
            let mid = geom::mid_param(lo, hi);
            let cover = self
                .carrier
                .cover_over(geom::cover::ParamWindow::new(lo, hi));
            let Ok(cover) = cover else {
                return Some((lo, hi));
            };
            // Across the line, towards the piece's middle.
            let to = self.carrier.eval(mid) - origin;
            let across = to - dir * (to.dot(dir) / dir.norm_squared());
            let (near, _) = cover.range_along(origin, across.normalize());
            let (first, last) = cover.range_along(origin, dir);
            if clears(near - reach) || clears(first - over.1) || clears(over.0 - last) {
                continue;
            }
            if reads >= MOST || !halves(cover.ball().1, fine) {
                return Some((lo, hi));
            }
            left.extend(match from {
                SpanEnd::Start => [(mid, hi), (lo, mid)],
                SpanEnd::Stop => [(lo, mid), (mid, hi)],
            });
        }
        None
    }

    /// [`Self::window_near`] off a line, by the carrier's piece walk
    /// ([`Curve3::point_walk`]) about the cover's ball's centre: a piece is
    /// cleared where its floor on that distance, less the ball's radius,
    /// is proved past the escalation (a proof's inequality); halved while its
    /// reach is chosen past the ball's radius and the escalation (a
    /// resolution: a piece kept wider only widens the window, ledger row
    /// F37); and kept once
    /// its reach is within them, so the window's ends are resolved to the
    /// member's own size, or the escalation for a point. The whole span
    /// where the carrier has no finite speed bound or the walk runs past
    /// its budget.
    fn pieces_near(&self, cover: &Cover<T>, (lo, hi): (T, T), band: Band) -> (T, T) {
        let (centre, radius) = cover.ball();
        let reach = radius + band.escalate_width().at::<T>();
        let positive = |row, m: T| matches!(k_stats::prove(row, Margin::of(m)), Ok(Sign::Positive));
        if !geom_core::is_finite_length(self.hi.get())
            || !positive(SpanRead::WindowSpeed, self.hi.get())
        {
            return (lo, hi);
        }
        let mut kept: Option<(T, T)> = None;
        let walked = self.carrier.point_walk(centre, (lo, hi), self.hi, |p| {
            if positive(SpanRead::WindowClear, p.gap - p.reach - reach) {
                return geom::PieceStep::Settled;
            }
            if halves(p.reach, reach) {
                return geom::PieceStep::Halve;
            }
            kept = Some(kept.map_or(p.span, |(from, _)| (from, p.span.1)));
            geom::PieceStep::<()>::Settled
        });
        match walked {
            Ok(_) => kept.unwrap_or((lo, lo)),
            Err(geom_core::bisect::Exhausted) => (lo, hi),
        }
    }

    /// `t` within half a turn of the span's middle on a closed carrier,
    /// `t` itself on an open one ([`Curve3::turn_near`]): the naming of
    /// a parameter decided inside the span, or a polish's start (module docs,
    /// "Two namings"). One read against the ends is named by
    /// [`Self::on_turn`]: at the middle's antipode this one is a choice of
    /// rounding's, and the choice says which end is past.
    pub fn turn_about_middle(&self, t: T) -> T {
        self.carrier.turn_near(t, geom::mid_param(self.t0, self.t1))
    }

    /// **Whether the span is a whole turn of its closed carrier**: the
    /// turn rule ([`geom_core::period::Period::whole_turn`]), the one rule
    /// a span's turn is read by, on its extent at its carrier's speed
    /// bounds over the turn's defect (`geom::carrier_speed::
    /// turn_defect_rate`; a circle's radius both ways), the rate `certify`
    /// reads an ellipse's or a spiric's turn at. Decided at the band, it
    /// reads a span minted `t1 = t0 + P` whole in either lane and at any
    /// rounding of its period, and a span short of a turn by a gap the
    /// model holds short. That holds while the period's rounding at the
    /// carrier's rate, about `ulp(τ)·r`, is under the band's zero: on a
    /// circle of radius `3·10⁶` and more, an `Interval` replay leaves a
    /// span of exactly `τ` undecided where `f64` reads it whole
    /// (`work/heldrecords/a-whole-turn-is-undecided-at-interval-on-a-circle-past-a-few-megametres.md`).
    ///
    /// # Errors
    ///
    /// The rule's undecided reading: whether the span leaves a gap is not
    /// settled.
    fn whole_turn(
        &self,
        period: geom_core::period::Period<T>,
        band: Band,
    ) -> Result<bool, Indeterminate> {
        let extent = geom_core::period::Extent::between(self.t0, self.t1);
        let read = period.whole_turn(
            crate::rows::CURVE_PAIR_SPAN_WHOLE_TURN,
            extent,
            geom::carrier_speed::turn_defect_rate(self.carrier, self.t0, extent),
            band,
        );
        read.map_err(|undecided| undecided.diag)
            .map_err(Escalation::erased)
    }

    /// **Whether the span is a whole turn of its closed carrier, its two
    /// ends one point** ([`Self::whole_turn`], on the record): `false` on an
    /// open carrier and for an endless span.
    ///
    /// # Errors
    ///
    /// The turn rule's undecided reading.
    pub fn is_whole_turn(&self, band: Band) -> Result<bool, Indeterminate> {
        match self.carrier.period() {
            Some(period) if self.ended => self.whole_turn(period, band),
            _ => Ok(false),
        }
    }

    /// **The run a search for a place on this span is held to**, `None` where
    /// nothing holds it: the span's ends, but of an endless span, and of one
    /// that is a whole turn ([`Self::whole_turn`]). Past either end such a span
    /// goes on at its other, so an end stops no search: a place found past one
    /// is a place of the span, named by [`Self::turn_about_middle`] ([`Self::found_at`]).
    ///
    /// It says where to look and decides nothing, so it is off the record. A
    /// turn left undecided holds the search as an end does.
    pub(super) fn search_run(&self, band: Band) -> Option<(T, T)> {
        let whole = self.carrier.period().is_some_and(|period| {
            k_stats::step(
                "a place is read wherever the search ends, and no answer rests on what held it",
                || self.whole_turn(period, band) == Ok(true),
                |_| true,
            )
        });
        (self.ended && !whole).then_some((self.t0, self.t1))
    }

    /// **The name of `t`, where a search held to `run` ended**
    /// ([`Self::search_run`]): `t` itself where the span's ends held it, and
    /// on a whole turn the copy on the span ([`Self::turn_about_middle`]).
    pub(super) fn found_at(&self, t: T, run: Option<(T, T)>) -> T {
        if self.ended && run.is_none() {
            self.turn_about_middle(t)
        } else {
            t
        }
    }

    /// **`t` on the turn from the start**, `[t0, t0 + P)` on a closed
    /// carrier, `t` itself on an open one: the one naming a parameter is
    /// read against the ends on (module docs, "Two namings"). Its window is
    /// cut at the start, where the start's chord and side decide, never at
    /// a point the model has no feature at.
    pub fn on_turn(&self, t: T) -> T {
        self.carrier
            .period()
            .filter(|_| self.ended)
            .map_or(t, |p| p.at_or_above(t, self.t0))
    }

    /// The span's first and last parameters, the lesser first.
    fn rising(&self) -> (T, T) {
        (self.t0.min(self.t1), self.t0.max(self.t1))
    }

    /// `t` held to the span: itself inside it, and otherwise the end it is
    /// past. A place to read at, never a decision.
    fn hold(&self, t: T) -> T {
        let (lo, hi) = self.rising();
        t.max(lo).min(hi)
    }

    /// **The parameters a shared run of this span and another is read
    /// at**, where the two are of one spline: this span's middle, and halfway
    /// from each of its ends to each of `feet`, the feet on this carrier of the
    /// other span's ends, that lies inside it ([`Self::place_param`]). A foot at
    /// an end or past one gives none: the pair has read both spans' ends
    /// already.
    ///
    /// **A foot's place is a choice of which points to read**, so its
    /// verdicts are off the record. The list rests on it: one left
    /// undecided, or poisoned, gives none, and hands its escalation on.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F67): which points a shared run is read at, no verdict a reading; an undecided place hands on its escalation"
    )]
    pub fn witness_params(&self, feet: impl IntoIterator<Item = T>, band: Band) -> Vec<T> {
        let mut ts = vec![geom::mid_param(self.t0, self.t1)];
        for t in feet {
            let place = k_stats::unlogged_but_escalations(
                "F67",
                || self.place_param(t, band),
                Result::is_err,
            );
            if place == Ok(Place::Inside) {
                let t = self.held_param(t);
                ts.extend([geom::mid_param(self.t0, t), geom::mid_param(t, self.t1)]);
            }
        }
        ts
    }

    /// The parameter of the span nearest `t`, named on the span's own turn.
    pub(super) fn held_param(&self, t: T) -> T {
        self.hold(self.turn_about_middle(t))
    }

    /// **Whether `q` is on the span, within the band** (module docs,
    /// "Whether a point is on the span"): at an end, inside, or past it,
    /// `near` a seed. It is one question on every kind: a point beside the
    /// span and clear of it is past. It says nothing of which reading of a
    /// neighbourhood will settle, nor where along the carrier a point off
    /// it lies ([`place_nearest`]).
    ///
    /// # Errors
    ///
    /// The band's escalation where a chord to an end or the distance from
    /// the span falls in its gap, or the walk's own refusal.
    pub fn place(&self, q: Point3<T>, near: T, band: Band) -> Result<Place, CarrierRefusal>
    where
        T: geom::StoresFoot,
    {
        Self::asked(
            SPAN_WITHIN,
            || self.place_steps(q, near, band).map(Answered::<_, ()>::bare),
            |refused| *refused,
        )
        .map(|read| read.answer)
    }

    /// [`Self::place`]'s readings, one after the other.
    fn place_steps(&self, q: Point3<T>, near: T, band: Band) -> Result<Place, CarrierRefusal>
    where
        T: geom::StoresFoot,
    {
        match self.ends_read(q, band) {
            None => {}
            Some(EndRule::At(which, _)) => return Ok(Place::End(which)),
            Some(EndRule::Apart(chords)) => {
                clear_of_ends(chords)?;
            }
        }
        let ends = (self.t0, self.t1);
        // A member within the band is cleared by no lower bound of the box's, so
        // each road past this ends inside as well, or refuses.
        let within = |distance: T, why| {
            let spare = band.escalate_width().at::<T>() - distance;
            k_stats::prove_one_sided(SpanRead::Near, Margin::of(spare), why)
                .prunes(SizedPass::Positive)
                .is_some()
        };
        if let Some(distance) = self.carrier.distance_within(q, ends) {
            if within(
                distance,
                "a proof: the distance is then decided, and holds the member's",
            ) {
                return Ok(Place::Inside);
            }
            let clear = decide_reported(SpanRead::Clear, Margin::of(distance), band)
                .map_err(Escalation::erased)?;
            return Ok(match clear.sign {
                Sign::Positive => Place::Past,
                // An identity is decided over a box that the proof above
                // cannot settle: `spare` is none, and is only as narrow as
                // the box.
                Sign::Zero | Sign::Negative => Place::Inside,
            });
        }
        let foot = self.carrier.foot_within(q, ends, near, band);
        if within(
            foot.gap(),
            "a proof: the walk clears no box with a member that near",
        ) {
            return Ok(Place::Inside);
        }
        let (walked, kept) = self.carrier.clear_of_or(q, ends, band, |mid| {
            let foot = self.carrier.foot_within(q, ends, mid, band);
            within(
                foot.gap(),
                "a proof: a foot not proved near leaves the place refused",
            )
        })?;
        match (walked, kept) {
            (Clearance::Clear, _) => Ok(Place::Past),
            (Clearance::Near(_), Some(true)) => Ok(Place::Inside),
            (Clearance::Near(Err(diag)), _) => Err(diag.into()),
            // The piece is within the zero, and no foot by it is proved so.
            (Clearance::Near(Ok(kept)), _) => Err(k_stats::gate_rejection(
                SpanRead::Near,
                kept,
                band,
                geom_core::SizedPass::Positive,
            )
            .erased()
            .into()),
        }
    }

    /// **One question about a point against this span** ([`k_stats::ask`]):
    /// the record holds the answer under `name` and none of the readings,
    /// so a box that proves it by another reading than its witness records
    /// alike. A refusal is the one `readings` gives, ranked by `refused`,
    /// and the record holds one escalation, `name`'s, on its margin, or
    /// says that a walk could not run ([`k_stats::unanswered`]).
    pub(super) fn asked<A: Answer, V: k_stats::Value, E>(
        name: SpanRead,
        readings: impl FnOnce() -> Result<Answered<A, V>, E>,
        refused: impl Fn(&E) -> CarrierRefusal,
    ) -> Result<Answered<A, V>, E> {
        k_stats::ask(name, readings, |refusal| {
            refused(refusal)
                .escalation()
                .map_or(AttemptEnd::Unsettled, AttemptEnd::Undecided)
        })
    }

    /// **`q`'s foot over the span** (module docs), found from `near`
    /// ([`Curve3::foot_within`]): the one foot every point-on-span reading
    /// reads. An endless span has no ends to hold it to, so its foot is
    /// the whole carrier's ([`Curve3::foot`]).
    pub fn foot(&self, q: Point3<T>, near: T, band: Band) -> Foot<'a, T>
    where
        T: geom::StoresFoot,
    {
        if self.ended {
            self.carrier.foot_within(q, (self.t0, self.t1), near, band)
        } else {
            self.carrier.foot(q, near, band)
        }
    }

    /// **A parameter of this span where it comes close to `other`, and
    /// `other`'s there**, searched from `near`: the closest pair's polish
    /// ([`super::polish`]), held to the two spans ([`Self::search_run`]). It is a place to read,
    /// never a decision: a reader that finds the span's point there on
    /// `other` holds a point of both, and one that does not has learnt
    /// nothing. So it is a selection, on the value channel, and a reader that
    /// stores one gives it the tangent of what it solves there
    /// ([`crate::curve_face::stored_beside`]).
    pub fn beside(&self, other: &Span<'_, T>, near: T, band: Band) -> [T::Value; 2]
    where
        T: geom::StoresFoot,
    {
        #[expect(
            clippy::disallowed_methods,
            reason = "a foot's seed: the closest pair's polish starts at it"
        )]
        let from = other
            .foot(
                self.carrier.eval(near),
                geom::mid_param(other.t0, other.t1),
                band,
            )
            .seed();
        let runs = (self.search_run(band), other.search_run(band));
        let [s, t] = super::tangent::closest_pair((self, other), (near, from), |_| true, runs);
        // Named on the value channel, where the search is.
        let named = |span: &Span<'_, T>, t: T::Value, run: Option<(T, T)>| {
            let middle = geom::mid_param(span.t0, span.t1).without_tangent();
            match run {
                None if span.ended => span.carrier.value_view().turn_near(t, middle),
                _ => t,
            }
        };
        [named(self, s, runs.0), named(other, t, runs.1)]
    }

    /// **The place of a point at no end by the parameter `t` of its
    /// nearest point** ([`geom::Foot::nearest`]): `chords` as the end rule
    /// read them, and `t`'s side of each end.
    fn param_place(
        &self,
        t: T,
        chords: [Result<Decided, Indeterminate>; 2],
        band: Band,
    ) -> Result<ApartPlace, Indeterminate> {
        Ok(
            match self.past_side(OnTurn(self.on_turn(t)), chords, band)? {
                None => ApartPlace::Inside,
                Some(_) => ApartPlace::Past,
            },
        )
    }

    /// **The place of a point at no end that the carrier reads on at `t`**
    /// ([`OnCarrier::On`]). A foot that was searched is a point of the
    /// span, and `q` is within the zero of it: inside. A restart's `t` is
    /// a point of the whole carrier, and its own sides place `q`: past,
    /// `q` is off the span where the walk clears it, since the carrier may
    /// pass by it again inside the span.
    ///
    /// `t`'s reach moves no side. `On` holds the reach within the zero `ε`
    /// ([`OnCarrier::On`]'s `reach`, by which the gap is lengthened), and
    /// `q` within `ε` of the carrier there. Were an end between `t` and
    /// another candidate, or another lane's restart (within `3ε` of
    /// `t`, [`geom::Curve3`]'s restart), its point would lie within `1.5ε`
    /// of one of them and so within `2.5ε` of `q`, or `3.5ε` for a joined
    /// end, where `chords` has decided it past `Kε` (`K` is 10).
    ///
    /// # Errors
    ///
    /// An end's chord, the sides' escalation, or the walk's reading of the
    /// piece it kept.
    fn place_on(
        &self,
        foot: &Foot<'_, T>,
        t: FootParam<T>,
        chords: [Result<Decided, Indeterminate>; 2],
        band: Band,
        walk: &mut Walk,
    ) -> Result<ApartPlace, CarrierRefusal> {
        match (t, foot.nearest()) {
            (FootParam::Restarted(t), _) => {
                match self.past_side(OnTurn(self.on_turn(t)), chords, band)? {
                    None => Ok(ApartPlace::Inside),
                    Some((chord, _)) => self.past_by_walk(foot.point(), chord, band, walk),
                }
            }
            (FootParam::Own(_), Some(t)) => Ok(self.param_place(t, chords, band)?),
            (FootParam::Own(_), None) => Ok(clear_of_ends(chords)?),
        }
    }

    /// **A parameter of the carrier against the span's ends**, read as
    /// [`Self::place`] reads a foot (module docs, "The place"): the
    /// carrier's point at `t` within the band of an end's point is that
    /// end, by its raw chord (`SpanRead::EndChord`); otherwise the
    /// parameter's side of each end decides (`SpanRead::EndSide`).
    /// The point is the carrier's own at `t`, so past the span is off it,
    /// with no nearest foot to stand on. An endless span holds every
    /// parameter. It is the end rule with no object to join a run on
    /// (module docs, "The end rule"); a root of the carrier against an
    /// object is [`Self::place_root`]'s.
    ///
    /// # Errors
    ///
    /// An end's chord or side in the band's gap, or their straddle.
    pub fn place_param(&self, t: T, band: Band) -> Result<Place, Indeterminate> {
        self.place_param_read(t, band).map(|(place, _)| place)
    }

    /// **A root of the carrier against the span's ends, by the end rule**
    /// (module docs, "The end rule" and "The root's run"). Its chords
    /// first: one decided zero puts it at that end. Then its sides, read
    /// on its parameter on the turn from the start (a turn back in a
    /// closed span's gap), which put it inside, past one end, or in the
    /// gap; and then its runs, the arcs from it to each end that pass no
    /// other end. `read(end, run)` reads the carrier over `run`, from the
    /// root to `end`'s parameter, against the object the root is a root
    /// against ([`RunReading`]), each run once. A run on the object joins
    /// the root to its end and makes it that end's meeting
    /// ([`RootPlace::Joined`]), and in the gap both ends' where both join
    /// it. Inside the span a root joined to both is neither end's and
    /// reads by its chords. Where a side is undecided, the root is read in
    /// each region the side allows, and answered only where they agree.
    ///
    /// A run read neither on nor off ([`RunReading::Uncertified`],
    /// [`RunReading::EndInGap`]) is read both ways: not joined, and joined, each such end alone and all
    /// together. Where every reading puts the root in one place, that is
    /// its place; where they differ, the place turns on a run the band
    /// does not read, and the root escalates over it
    /// ([`RootUnplaced::Run`]); where its chord is in the gap too, it
    /// escalates on the chord as it would alone ([`RootUnplaced::Band`]).
    /// Either quotes, of the readings it turns on (the uncertain runs',
    /// and the chord's where that is in the gap), the one that binds first
    /// (`MarginDiag::binds_before`), and says whose it is ([`RootGap`]): a
    /// tolerance that decides that one decides them all, so a refusal
    /// that offers one offers one for all, and what the refusal names is
    /// what the last of them to be decided asks. A run [`RunReading::Unread`] joins
    /// nothing, and the root is placed by its chords.
    ///
    /// # Errors
    ///
    /// [`RootUnplaced::Band`]: the undecided side's straddle where the
    /// regions disagree; the turn rule's undecided reading
    /// (`SpanRead::WholeTurn`) where an undecided side asks whether
    /// a closed span leaves a gap; an end's chord in the band's gap where
    /// the root is not that end's. [`RootUnplaced::Run`] as above.
    pub fn place_root(
        &self,
        t: T,
        mut read: impl FnMut(SpanEnd, Run<T>) -> RunReading,
        band: Band,
    ) -> Result<RootPlace<T>, RootUnplaced<T>> {
        // Each run read once, by its end and its copy's turn: the rule
        // reads the same runs whatever they answer, so every reading
        // below asks for the runs the first one read.
        let mut runs: Vec<ThreeWayRun<T>> = Vec::new();
        let first = self.place_root_by(
            t,
            |key, run| {
                let reading = read(key.0, run);
                runs.push((key, run, reading));
                reading == RunReading::On
            },
            band,
        );
        let uncertain: Vec<(SpanEnd, Run<T>, Option<RootGap>)> = runs
            .iter()
            .filter_map(|&((end, _), run, reading)| match reading {
                RunReading::EndInGap(diag) => Some((end, run, Some(RootGap::End(end, diag)))),
                RunReading::Uncertified(diag) => Some((end, run, diag.map(RootGap::Root))),
                RunReading::On | RunReading::Off | RunReading::Unread => None,
            })
            .collect();
        if uncertain.is_empty() {
            return first.map_err(|chord| RootUnplaced::Band(RootGap::Root(chord)));
        }
        let joining = |joins: &[SpanEnd]| {
            self.place_root_by(
                t,
                |key, _| match runs.iter().find(|(k, ..)| *k == key).map(|r| r.2) {
                    Some(RunReading::On) => true,
                    Some(RunReading::Uncertified(_) | RunReading::EndInGap(_)) => {
                        joins.contains(&key.0)
                    }
                    Some(RunReading::Off | RunReading::Unread) | None => false,
                },
                band,
            )
        };
        let ends: Vec<SpanEnd> = [SpanEnd::Start, SpanEnd::Stop]
            .into_iter()
            .filter(|end| uncertain.iter().any(|&(e, ..)| e == *end))
            .collect();
        let mut readings = vec![joining(&ends)];
        if ends.len() > 1 {
            readings.extend(ends.iter().map(|&end| joining(&[end])));
        }
        let shape = RootShape::of(&first);
        if readings.iter().all(|place| RootShape::of(place) == shape) {
            return first.map_err(|chord| RootUnplaced::Band(RootGap::Root(chord)));
        }
        // The uncertain runs' reading that binds first.
        let gap = uncertain
            .iter()
            .filter_map(|&(.., gap)| gap)
            .reduce(|a, b| {
                if a.diag().margin.binds_before(b.diag().margin) {
                    a
                } else {
                    b
                }
            });
        let run = uncertain
            .iter()
            .map(|&(_, Run { root, end }, _)| (root.min(end), root.max(end)))
            .reduce(|(a0, a1), (b0, b1)| (a0.min(b0), a1.max(b1)))
            .unwrap_or_else(|| unreachable!("an uncertain run was read"));
        match (first, gap) {
            // The place turns on a chord in the gap and on a run too: the
            // root escalates on its chord, as it would alone, and the
            // refusal quotes the reading that binds: no tolerance decides
            // it and leaves the other open.
            (Err(chord), Some(gap)) if gap.diag().margin.binds_before(chord.margin) => {
                Err(RootUnplaced::Band(gap))
            }
            (Err(chord), _) => Err(RootUnplaced::Band(RootGap::Root(chord))),
            (Ok(_), gap) => Err(RootUnplaced::Run(gap, run)),
        }
    }

    /// [`Self::place_root`] with each run read as joined or not:
    /// `joined((end, turn), run)` for the run to `end` read on the copy
    /// `turn` turns from the root's naming. It reads the same runs, in the
    /// same order, whatever they answer.
    ///
    /// # Errors
    ///
    /// [`RootUnplaced::Band`]'s.
    fn place_root_by(
        &self,
        t: T,
        mut joined: impl FnMut((SpanEnd, i32), Run<T>) -> bool,
        band: Band,
    ) -> Result<RootPlace<T>, Indeterminate> {
        if !self.ended {
            return Ok(RootPlace::Inside);
        }
        let period = self.carrier.period();
        let a = self.on_turn(t);
        let chords = match self.end_rule(self.carrier.eval(a), band) {
            EndRule::At(which, _) => return Ok(RootPlace::End(which)),
            EndRule::Apart(chords) => chords,
        };
        // A side read in its own frame, so an undecided one's escalation
        // reaches the log only where the answer rests on it.
        let mut undecided = k_stats::OpenRuns::default();
        let mut side = |m: T, chord: &Result<Decided, Indeterminate>| {
            let read = || {
                let side =
                    decide_reported(SpanRead::EndSide, Margin::metered_sup(m, self.hi), band)
                        .map_err(Escalation::erased)?;
                match (side.sign, chord) {
                    (Sign::Positive, _) => Ok(Side::Clear),
                    (Sign::Negative, _) => Ok(Side::Past),
                    (Sign::Zero, Ok(chord)) => {
                        Err(straddle(SpanRead::EndStraddle, side, *chord, band).erased())
                    }
                    (Sign::Zero, Err(why)) => Err(*why),
                }
            };
            undecided
                .hold_on(read, |read: &Result<Side, Indeterminate>| read.err())
                .ok()
        };
        let [start_chord, stop_chord] = &chords;
        // The regions the sides allow, each with the turns from `a` its
        // start and stop copies are named at.
        let mut regions: Vec<(Region, Copies)> = Vec::new();
        // The regions the sides allow; an undecided whole turn escalates,
        // its undecided sides' records spliced as on every refusing path.
        let built = (|| -> Result<(), Indeterminate> {
            match period {
                None => {
                    let (s, e) = (
                        side(a - self.t0, start_chord),
                        side(self.t1 - a, stop_chord),
                    );
                    for s in s.map_or(vec![Side::Clear, Side::Past], |s| vec![s]) {
                        for e in e.map_or(vec![Side::Clear, Side::Past], |e| vec![e]) {
                            // Past both ends is no place on an open carrier.
                            if let Some(region) = match (s, e) {
                                (Side::Clear, Side::Clear) => Some(Region::Inside),
                                (Side::Past, Side::Clear) => Some(Region::PastStart),
                                (Side::Clear, Side::Past) => Some(Region::PastStop),
                                (Side::Past, Side::Past) => None,
                            } {
                                regions.push((region, Copies::OWN));
                            }
                        }
                    }
                }
                Some(p) => {
                    // A span of a whole turn leaves no gap: a root at its seam
                    // is inside, beside its two ends, one point. Asked only
                    // where an undecided side would open a gap region.
                    let mut whole = None;
                    let mut whole_turn = || -> Result<bool, Indeterminate> {
                        if whole.is_none() {
                            whole = Some(self.whole_turn(p, band)?);
                        }
                        Ok(whole == Some(true))
                    };
                    let stop = side(self.t1 - a, stop_chord);
                    if stop != Some(Side::Past) {
                        // Inside on `a`; or, on `a` within the band of the
                        // start, in the gap a turn up.
                        match side(a - self.t0, start_chord) {
                            Some(Side::Clear) => regions.push((Region::Inside, Copies::OWN)),
                            _ => {
                                regions.push((Region::Inside, Copies::OWN));
                                if !whole_turn()? {
                                    regions.push((Region::Gap, Copies::GAP_UP));
                                }
                            }
                        }
                    }
                    if stop == Some(Side::Past) || (stop.is_none() && !whole_turn()?) {
                        // In the gap on `a`, its start copy a turn back; or,
                        // within the band of the start from the gap, inside a
                        // turn back.
                        match side(a - p.length() - self.t0, start_chord) {
                            Some(Side::Past) => regions.push((Region::Gap, Copies::GAP)),
                            _ => {
                                regions.push((Region::Gap, Copies::GAP));
                                regions.push((Region::Inside, Copies::INSIDE_BACK));
                            }
                        }
                    }
                }
            }
            Ok(())
        })();
        if let Err(why) = built {
            undecided.stands();
            return Err(why);
        }
        if regions.is_empty() {
            // Past both ends of an open carrier's span: no run to either.
            return match chords.iter().find_map(|c| c.as_ref().err()) {
                Some(why) => Err(*why),
                None => Ok(RootPlace::Past),
            };
        }
        // Each run read once, by its end and its copy's turn.
        let mut runs: RunsJoined<T> = Vec::new();
        let mut run = |end: SpanEnd, k: i32| -> Option<EndRun<T>> {
            if let Some((_, got)) = runs.iter().find(|(key, _)| *key == (end, k)) {
                return *got;
            }
            let at = match (period, k) {
                (Some(p), k) if k != 0 => a + p.times(k),
                _ => a,
            };
            let to = self.end(end).0;
            let got = joined((end, k), Run { root: at, end: to }).then(|| EndRun {
                at,
                run: (at.min(to), at.max(to)),
            });
            runs.push(((end, k), got));
            got
        };
        let mut answers = Vec::new();
        for (region, copies) in regions {
            let (start, stop) = match region {
                Region::Inside | Region::Gap => (
                    run(SpanEnd::Start, copies.start),
                    run(SpanEnd::Stop, copies.stop),
                ),
                Region::PastStart => (run(SpanEnd::Start, copies.start), None),
                Region::PastStop => (None, run(SpanEnd::Stop, copies.stop)),
            };
            let joins = match (region, start, stop) {
                (_, None, None) | (Region::Inside, Some(_), Some(_)) => None,
                (_, start, stop) => Some(Joins { start, stop }),
            };
            answers.push(match joins {
                Some(joins) => Ok(RootPlace::Joined(joins)),
                None => match chords.iter().find_map(|c| c.as_ref().err()) {
                    Some(why) => Err(*why),
                    None if region == Region::Inside => Ok(RootPlace::Inside),
                    None => Ok(RootPlace::Past),
                },
            });
        }
        // What an answer says, for agreement: its shape, or the escalation
        // itself, in full (the same chord read at the same margin).
        let says = |place: &Result<RootPlace<T>, Indeterminate>| {
            place.as_ref().map(RootShape::of_place).map_err(|why| *why)
        };
        let agree = answers.windows(2).all(|w| says(&w[0]) == says(&w[1]));
        // Agreeing readings join the same ends, perhaps by different
        // certified runs (an undecided stop: the span from the root or the
        // gap to it). The first region's is handed on, in the fixed order
        // the regions are listed (inside before the gap), so the run
        // depends on which sides are undecided and on no rounding, alike
        // in both lanes. Either run is certified on the object, and a
        // reader holds a joined end's meeting at the end itself.
        // An undecided side's record reaches the log as read where the
        // answer is its straddle, and superseded where the regions agree.
        let why = if agree {
            undecided.passed("the regions the sides allow agree");
            None
        } else {
            undecided.stands()
        };
        match why {
            Some(why) => Err(why),
            None => answers.swap_remove(0),
        }
    }

    /// [`Self::place_param`], with the decision a place other than
    /// [`Place::Inside`] rests on: an end's chord, decided zero, or the
    /// side of the end it lies past, decided negative. A gate that refuses
    /// a parameter not inside the span states that reading's margin.
    ///
    /// # Errors
    ///
    /// As [`Self::place_param`].
    pub fn place_param_read(
        &self,
        t: T,
        band: Band,
    ) -> Result<(Place, Option<Decided>), Indeterminate> {
        let t = OnTurn(self.on_turn(t));
        Ok(match self.ends_place(self.carrier.eval(t.0), t, band)? {
            EndsPlace::Inside => (Place::Inside, None),
            EndsPlace::End(which, chord) => (Place::End(which), Some(chord)),
            EndsPlace::Past(side) => (Place::Past, Some(side)),
        })
    }

    /// The one reading of a point `q` of the carrier at parameter `t`
    /// against the span's ends ([`Self::place_param`]):
    /// at an end by its chord ([`Self::end_rule`]), else inside, else past by the
    /// parameter's side, with the chord of the end it lies past. Each
    /// end's chord and then its side are read start first, and the first
    /// in the band's gap escalates.
    fn ends_place(
        &self,
        q: Point3<T>,
        t: OnTurn<T>,
        band: Band,
    ) -> Result<EndsPlace, Indeterminate> {
        // An end at the point first, by the end rule: no side matters
        // beside it.
        match self.ends_read(q, band) {
            None => Ok(EndsPlace::Inside),
            Some(EndRule::At(which, chord)) => Ok(EndsPlace::End(which, chord)),
            Some(EndRule::Apart(chords)) => Ok(self
                .past_side(t, chords, band)?
                .map_or(EndsPlace::Inside, |(_, side)| EndsPlace::Past(side))),
        }
    }

    /// [`Self::end_rule`], `None` on a span with no ends to be at.
    fn ends_read(&self, q: Point3<T>, band: Band) -> Option<EndRule> {
        self.ended.then(|| self.end_rule(q, band))
    }

    /// **Whether a point at no end lies past the span**, by the sides of
    /// its parameter `t`: the first side decided past, with the chord to
    /// the end that side was read against; `None` inside both ends.
    /// `chords` are as the end rule read them.
    fn past_side(
        &self,
        OnTurn(t): OnTurn<T>,
        chords: [Result<Decided, Indeterminate>; 2],
        band: Band,
    ) -> Result<Option<(Decided, Decided)>, Indeterminate> {
        let ends = (self.t0, self.t1);
        let period = self.carrier.period();
        // On a closed carrier each end's side is also read on the copy a
        // period away, against the other end (`Period::span_margins`;
        // module docs, "A parameter a turn away"). Each side is metered at
        // the carrier's sup speed ([`Self::side`]).
        let (start, stop) = period.map_or((t - self.t0, self.t1 - t), |p| p.span_margins(t, ends));
        let [start_chord, stop_chord] = chords;
        let start_chord = start_chord?;
        let past_start = self.side(start, || start_chord, band)?;
        let stop_chord = stop_chord?;
        // Just before the start the stop's side is the distance to the
        // start, and a straddle bounds one quantity, so its chord is the
        // start's too. Where a box can't say which end is nearer the stop's
        // stands: a side reads zero there only where the two ends are as
        // near each other as the band, and either chord bounds it.
        let past_stop = self.side(
            stop,
            || match period {
                Some(p) if p.start_is_nearer(t, ends) => start_chord,
                _ => stop_chord,
            },
            band,
        )?;
        Ok(past_start.or(past_stop))
    }

    /// **The end rule's chords** (module docs), of a point `q` against the
    /// span's two ends: `q`'s raw chord to each end's point
    /// (`SpanRead::EndChord`), start then stop, and the first that
    /// decides zero is the end `q` is at. Otherwise the chords as they
    /// read: which gap chord escalates is the reader's, by the end its
    /// answer stands on. A root's runs are [`Self::place_root`]'s.
    ///
    /// **A point within the zero of both ends reads the start**, at a point
    /// scalar. Over a box the start's chord can be undecided where the
    /// stop's decides zero, and the box then reads the stop, where a member
    /// reads the start. No answer turns on which:
    /// - the start's undecided chord stays on the log beside the box's
    ///   answer, so no leaf certifies on that end, but where a reader drops
    ///   it because either end answers it alike (`topo`'s check 9, `window`:
    ///   both read inside). Where the start's chord is decided, every member
    ///   decides it alike;
    /// - a reader that holds a decided meeting's record off the log
    ///   (`topo`'s `meet_unlogged`, ledger row F54) reads the end as a cut
    ///   or as its vertex. A whole turn's two ends are one vertex, and two
    ///   vertices within the zero of each other are a contact the census's
    ///   vertex pass reads for itself.
    fn end_rule(&self, q: Point3<T>, band: Band) -> EndRule {
        const ENDS: [SpanEnd; 2] = [SpanEnd::Start, SpanEnd::Stop];
        let mut chords = [None, None];
        for (which, chord) in ENDS.into_iter().zip(&mut chords) {
            let read = decide_reported(
                SpanRead::EndChord,
                Margin::norm3(q - self.end(which).1),
                band,
            );
            if let Ok(
                at @ Decided {
                    sign: Sign::Zero, ..
                },
            ) = read
            {
                return EndRule::At(which, at);
            }
            *chord = Some(read);
        }
        let [Some(start), Some(stop)] = chords else {
            unreachable!("both chords are read above")
        };
        EndRule::Apart([
            start.map_err(Escalation::erased),
            stop.map_err(Escalation::erased),
        ])
    }

    /// **Past the span on the walk's certificate**: `q` clear of the span itself, `chord` its
    /// chord to the end it is read past.
    fn past_by_walk(
        &self,
        q: Point3<T>,
        chord: Decided,
        band: Band,
        walk: &mut Walk,
    ) -> Result<ApartPlace, CarrierRefusal> {
        let cleared = walk.of(self, q, band);
        walk.rests();
        match cleared? {
            Clearance::Clear => Ok(ApartPlace::Past),
            // A kept piece reading zero is no `On`: its reading is the
            // lower bound `|C(m) − q| − ℓ` on `q`'s distance from the
            // piece, so zero puts `q` within `z + 2ℓ` of it, past the
            // zero band `z` the composition's `On` claims, and the place
            // decides no carrier membership of its own (module docs).
            Clearance::Near(Ok(near)) => {
                Err(CarrierRefusal::Escalated(CarrierEscalation::Straddle(
                    straddle(SpanRead::PastStraddle, near, chord, band).erased(),
                )))
            }
            Clearance::Near(Err(diag)) => Err(diag.into()),
        }
    }

    /// The side of one end the foot lies on, `m` its parameter's distance
    /// inside the span from the end and `chord` the point's chord to the
    /// end `m` was read against, decided past the band (module docs):
    /// `None` clear of the end, and past it the chord and the side.
    fn side(
        &self,
        m: T,
        chord: impl FnOnce() -> Decided,
        band: Band,
    ) -> Result<Option<(Decided, Decided)>, Indeterminate> {
        let side = decide_reported(SpanRead::EndSide, Margin::metered_sup(m, self.hi), band)
            .map_err(Escalation::erased)?;
        match side.sign {
            Sign::Positive => Ok(None),
            Sign::Negative => Ok(Some((chord(), side))),
            Sign::Zero => Err(straddle(SpanRead::EndStraddle, side, chord(), band).erased()),
        }
    }

    /// **Whether the ball of `radius` metres about `q` is clear of the
    /// span**, in metres: the span's own piece walk
    /// ([`Curve3::clear_by`]), its record kept where it clears, and nothing
    /// of it where it does not: `false` is "not shown", and what the caller
    /// reads then holds of a ball that is clear too. An
    /// endless span is its whole carrier, which no ball about a point of
    /// it is clear of, and is not walked.
    pub fn clear_by(&self, q: Point3<T>, radius: T, band: Band) -> bool {
        if !self.ended {
            return false;
        }
        k_stats::step(
            "a ball not shown clear is read as one that is not, which holds either way",
            || {
                let read = self.carrier.clear_by(q, (self.t0, self.t1), radius, band);
                matches!(read, Ok(Clearance::Clear))
            },
            |clear| !clear,
        )
    }

    /// **Whether the window's run lies past the span**
    /// (`curve_pair::pose`'s module docs, "The gap's lower bound", and
    /// `curve_pair::walk`'s, "The reach and the run, past a span"), `q` a
    /// point of the carrier at about `near`, the polished pair's, and every pair of the window within the band's escalation
    /// within `reach` metres of `q` along it. The span's own place reading
    /// says `q` is past it ([`Self::place`]); then each end is one the run
    /// cannot reach or cannot cross:
    ///
    /// - **out of reach**: its chord to `q` less `reach` reads positive
    ///   (`SpanRead::PastReach`). A chord is at most the arc it
    ///   spans, so the arc from `q` to the end is longer than `reach`;
    /// - **the run arm**, where `run` names the other carrier and the
    ///   window's bend, given only where the polished pair is itself in
    ///   the run: the end's closed-form clearance from the other carrier
    ///   less twice the bend reads past the band
    ///   (`SpanRead::RunEnd`). Any pair of the run beyond the end
    ///   would put the end within the escalation plus twice the bend of
    ///   the other carrier.
    pub fn past_by(
        &self,
        q: Point3<T>,
        near: T,
        (reach, run): (T, Option<(&Curve3<T>, T)>),
        band: Band,
    ) -> PastBy
    where
        T: geom::StoresFoot,
    {
        if !self.ended || self.place(q, near, band) != Ok(Place::Past) {
            return PastBy::Not;
        }
        for (_, end) in self.ends() {
            let chord = q - end;
            let lower =
                decide_reported(SpanRead::PastReach, Margin::of(chord.norm() - reach), band);
            if matches!(
                lower,
                Ok(Decided {
                    sign: Sign::Positive,
                    ..
                })
            ) {
                continue;
            }
            if let Some((other, bend)) = run
                && let Some(clear) = other.clearance(end)
                && k_stats::decide(SpanRead::RunEnd, Margin::of(clear - bend - bend), band)
                    == Ok(Sign::Positive)
            {
                continue;
            }
            return match lower {
                Ok(lower) => {
                    // `place` read `q`'s chord to each end from `q`'s foot
                    // on this carrier, this chord from `q` itself: where
                    // the two disagree on the band's side no straddle is
                    // claimed, and the reach clears nothing.
                    match decide_reported(SpanRead::EndChord, Margin::norm3(chord), band) {
                        Ok(upper) if lower.sign < upper.sign => PastBy::Near(
                            straddle(SpanRead::PastReachStraddle, lower, upper, band).erased(),
                        ),
                        Ok(_) => PastBy::Not,
                        Err(diag) => PastBy::Near(diag.erased()),
                    }
                }
                Err(diag) => PastBy::Near(diag.erased()),
            };
        }
        PastBy::Clear
    }

    /// **What `q` is against the span**: the end rule, then the two
    /// readings at its foot over the span found from `near`
    /// ([`Self::foot`]), composed (module docs), deciding nothing of its
    /// own, and recorded once ([`Self::asked`], `SpanRead::On`).
    ///
    /// # Errors
    ///
    /// Whichever reading the answer rests on refused (module docs), with
    /// which ([`SpanRefusal`]).
    pub fn read(&self, q: Point3<T>, near: T, band: Band) -> Result<Reading<T>, SpanRefusal>
    where
        T: geom::StoresFoot,
    {
        let Answered { answer, value } = Self::asked(
            SPAN_ON,
            || self.read_steps(q, near, band),
            SpanRefusal::refused,
        )?;
        Ok(match (answer.place, value) {
            (Place::End(which), _) => Reading::End(which),
            (Place::Past, _) => Reading::Off,
            (Place::Inside, Some((t, margin, members))) => Reading::On { t, margin, members },
            (Place::Inside, None) => {
                unreachable!("the door holds an answer to the value it carries")
            }
        })
    }

    /// **[`Self::read`]'s readings.** A point at an end is answered by the
    /// end alone. Otherwise the carrier is read, and a point it reads off
    /// is off the span with no side read; the chords' escalations are
    /// superseded there, since the answer rests on none. Past the span the
    /// carrier's escalation is superseded, since that answer does not rest
    /// on it.
    fn read_steps(
        &self,
        q: Point3<T>,
        near: T,
        band: Band,
    ) -> Result<Answered<Spot, (T, MarginDiag, Members)>, SpanRefusal>
    where
        T: geom::StoresFoot,
    {
        let mut on_chords = k_stats::OpenRuns::default();
        let ends = on_chords.hold(|| self.ends_read(q, band));
        let chords = match ends {
            // A chord to the other end that did not decide stays: the
            // point may be at that end too.
            Some(EndRule::At(which, _)) => {
                on_chords.stands();
                return Ok(Answered::bare(Spot::at(Place::End(which))));
            }
            Some(EndRule::Apart(chords)) => Some(chords),
            None => None,
        };
        let foot = self.foot(q, near, band);
        let mut on_carrier = k_stats::OpenRuns::default();
        let on = on_carrier.hold(|| foot.on_carrier(band));
        let on = match on {
            Ok(OnCarrier::Off) => {
                on_chords.passed("off the carrier no end is within the band");
                on_carrier.stands();
                return Ok(Answered::bare(Spot::at(Place::Past)));
            }
            Ok(OnCarrier::On { t, margin, reach }) => Ok((t, margin, Members::of_search(reach))),
            Err(refused) => Err(refused),
        };
        // Neither on nor off the carrier: the point may be on it past the
        // span, which the span's own clearance reads.
        let mut walk = Walk::new();
        if on.is_err() && self.ended && foot.nearest().is_none() && walk.clears(self, q, band) {
            walk.rests();
            on_chords.passed("clear of the span, clear of its ends");
            on_carrier.passed("clear of the span, on its carrier or not");
            return Ok(Answered::bare(Spot::at(Place::Past)));
        }
        on_chords.stands();
        let place = match (chords, on) {
            (None, _) => Ok(ApartPlace::Inside),
            (Some(chords), Ok((t, ..))) => self.place_on(&foot, t, chords, band, &mut walk),
            // On a searched kind the walk has not cleared the span, so
            // nothing puts the point past it, and the refusal is the
            // carrier's.
            (Some(chords), Err(_)) => match foot.nearest() {
                Some(t) => self.param_place(t, chords, band),
                None => clear_of_ends(chords),
            }
            .map_err(CarrierRefusal::from),
        };
        walk.done("a step that answered from the walk, or was refused on it, said so");
        if matches!(place, Ok(ApartPlace::Past)) {
            on_carrier.passed("past the span, on its carrier or not");
        } else {
            on_carrier.stands();
        }
        match (place, on) {
            (Ok(ApartPlace::Inside), Ok((t, margin, reach))) => {
                let (t, restarted) = match t {
                    FootParam::Own(t) => (t, false),
                    FootParam::Restarted(t) => (t, true),
                };
                let place = Place::Inside;
                Ok(Answered::with(
                    Spot { place, restarted },
                    (self.turn_about_middle(t), margin, reach),
                ))
            }
            (Ok(ApartPlace::Inside), Err(carrier)) => Err(SpanRefusal::Carrier(carrier)),
            (Ok(ApartPlace::Past), _) => Ok(Answered::bare(Spot::at(Place::Past))),
            (Err(place), Ok(_)) => Err(SpanRefusal::Place(place)),
            (Err(_), Err(carrier)) => Err(SpanRefusal::Both(carrier)),
        }
    }

    /// **An end of the span as its side of a meeting**: that end, with no
    /// distance from it read. An arc that all but closes has its other end
    /// there too, and a point at both is the start, as [`Self::read`] has it:
    /// the stop is the start where the chord between them reads zero. A chord
    /// left undecided stays on the record, and the name is then the stop's: a
    /// member may give the start, and a caller that drops an answer's record
    /// does not see that. An endless span has no end to ask of.
    pub(super) fn own_end(&self, which: SpanEnd, band: Band) -> Hit<T> {
        if which == SpanEnd::Stop {
            let chord = Margin::norm3(self.ends.1 - self.ends.0);
            let read = decide_reported(SpanRead::EndChord, chord, band);
            if read.is_ok_and(|read| read.sign == Sign::Zero) {
                return Hit::End(SpanEnd::Start);
            }
        }
        Hit::End(which)
    }

    /// **Whether `q` is on the span**, as a side of a meeting: [`Self::read`]
    /// as a [`Hit`], `None` off the span.
    ///
    /// # Errors
    ///
    /// [`Self::read`]'s.
    pub fn contact(&self, q: Point3<T>, near: T, band: Band) -> Result<Option<Hit<T>>, SpanRefusal>
    where
        T: geom::StoresFoot,
    {
        self.read(q, near, band).map(Reading::hit)
    }
}
