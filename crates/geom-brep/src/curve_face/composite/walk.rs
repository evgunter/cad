//! **The ring composite's walk at the scalar** ([`method`]): the module
//! docs' reading of `f ∘ C` (`super`), every quantity computed in the
//! scalar's own arithmetic and every verdict a [`Decide`] sign.
//!
//! The carrier's net is written in the surface's chart frame and cut to
//! its Bézier pieces by Boehm's insertion at the scalar
//! ([`crate::pcurve_cache::spline_incidence::refined`]), each held as
//! its parameter's ends and the composite's numerator and denominator
//! rows ([`geom_core::canonical_form::CanonicalSurface::piece_rows`],
//! `geom_core::spline::canonical_rows`). At `f64` the rows are real
//! numbers, with no rounding charged or padded (DESIGN
//! `[simple.conditioned]`); at an interval scalar they are enclosures.
//! Every cut is at a constant share of a piece (a halving, or one of
//! [`crate::half_angle::SPLITS`]), entered as a constant: a cut's parameter is computed
//! from the knots, never re-entered from an `f64` place. Each piece
//! carries an `f64` shadow of its parameter ends, which orders and
//! floors the walk and decides nothing.
//!
//! The verdicts, on a piece whose weight row is shown positive (so the
//! composite lies in the hull of its coefficient ratios `Nᵢ/Dᵢ`):
//!
//! - **clear** where every ratio, metered, is decided past the band on
//!   one side (`CompositeRead::PastTheBand`): the carrier is
//!   definitely apart from the surface over the piece;
//! - **monotone** where every coefficient of `N′D − ND′` is proved one
//!   side of zero (`CompositeRead::Slope`, [`prove`]): the cut's own
//!   inequality, which no tolerance governs;
//! - a crossing of a monotone piece whose ends read past the band on
//!   opposite sides is closed on the surface's metred residual at the
//!   carrier's point ([`closed`]). The form says the piece holds one
//!   crossing; the residual, which is posed where the root is decided,
//!   says where. The bracket's candidate must read ON
//!   (`CompositeRead::RootOn`);
//! - **turning once** where that row changes sign and every coefficient of
//!   its own derivative is proved one side of zero (`CompositeRead::Bend`,
//!   [`turn`]), however slight the bend: the piece has one extremum. Where
//!   it stands nearer the surface than the piece's ends, its distance is
//!   read once against the band (`CompositeRead::Turn`, [`Turn::reads`]):
//!   within the zero one touch, in the gap a window, past it on the ends'
//!   side nothing, and past it on the other the piece is cut and its two
//!   crossings found. The touch stands for every parameter about it within
//!   the band ([`Turn::run`]), and counts for no crossing in the parity
//!   guard. At a knot, or beside one, the two pieces are read together
//!   ([`touch`]).
//!
//! **The pose** ([`posed`]): the monotone verdict and each crossing's
//! place are read as real numbers (DESIGN `[simple.conditioned]`) only
//! where their lever is within the session box. An enclosure's proved sign
//! holds its own rounding, and is asked the pose all the same: a box takes
//! the road its members take, and leaves the record they leave. A piece
//! whose slope is not one-signed, or not posed at its
//! least coefficient, on its own rows or its knot span's ([`way`]), is cut
//! while its greatest coefficient is posed ([`slope_levers`]), and is a
//! window where that one is not either (`CompositeRead::Posed`); so is every
//! crossing where the numbers the residual is formed from pass the box themselves
//! ([`lever_length`]). A crossing whose place's lever (`L` over a lower
//! bound on its sine, [`root_lever`]) is within the box is **steep**: its
//! residual's sign proved at both ends (`CompositeRead::BracketSide`)
//! and the change halved to two adjacent scalars. Past it, it is
//! **shallow**: each side decided past the band
//! (`CompositeRead::BracketBand`), the bracket about twice the band
//! over the sine long, and where a span end reads within the band beside
//! it, joined to that end ([`Closing::Joined`]).
//!
//! **A span end within the band** is read once, here, on the monotone
//! stretch that holds it ([`near_end`]), by `f`'s sign there proved
//! against the piece's far side:
//!
//! - **opposite**: the crossing between is located, a crossing like any
//!   other, or the end's meeting where the end reads ON and the crossing
//!   is bracketed within the band's zero of it along the carrier. Where
//!   the residual, which closes the bracket, reads the far side's sign at
//!   the end too, or no proved sign there, it shows no change on the
//!   piece, and `f`'s parts from it by rounding alone: the end's point
//!   read ON is the end's meeting, read off no meeting, and in the gap a
//!   window over the end's run;
//! - **zero**: the end is `f`'s root and the meeting, standing for its
//!   run inward;
//! - **the same side**: the piece holds no crossing, so a meeting is
//!   where the surface comes within the band at the end itself
//!   ([`past_the_end`]). The end's point decided off the surface is no
//!   meeting, and in the band's gap a window over the end's run. Read
//!   ON, the end and the crossing past it are one meeting, the end's,
//!   whatever the distance between them along the carrier; the end
//!   piece's polynomial continued past the end only bounds how far out
//!   the crossing stands ([`outward`]). Where there is none and the
//!   carrier turns back there, inside the piece or past the end within
//!   the piece's own width, the end's meeting is a touch
//!   ([`turned_end`]); where neither is bounded the end is a window over
//!   its run;
//! - **unproved** (an interval scalar's straddle): the end's stretch, to
//!   where `f` is proved on the far side so every meeting lies on it,
//!   is a meeting at the end where its chord is within the band, and a
//!   window otherwise (a tangency past the band, a meeting in band
//!   within its gap).
//!
//! **An end's run passes knots** ([`EndRun`]). A piece within the band at
//! both ends says nothing alone, and one that starts or stops the span at
//! a knot's side can be a float step long. Where such pieces follow one
//! another from the end to one that leaves the band, and each goes the way
//! that one does ([`way`]), `f` is monotone over all of them and the end is
//! read on them as on one piece. The same holds at a knot inside the span,
//! between the piece that comes into the band and the one that leaves it.
//! Each piece's way is proved on its own rows, or, where an end of the span
//! cut it, on its whole knot span's; none is joined for being short, so a
//! carrier that turns back past the knot is a window as before.
//!
//! **The end's run** ([`end_run`]) is the end's monotone stretch from the
//! end to where `f` is decided past the band: every meeting an end's
//! reading stands for or refuses lies on it, the meeting the form's
//! rounding moves across the end among them, so it is the window of
//! every refusal at the end and the window an end's meeting is refused
//! over.
//!
//! Every root found, and every end meeting, is placed against the span's
//! ends by the table's own placement ([`super::super::cross::place`]),
//! so no end is decided twice; the crossings' count is held against the
//! sides of the span's ends read past the band (the parity guard), and
//! a count that disagrees is a kernel fault
//! ([`CompositeRefusal::Contradiction`]), which no reader lays on an
//! operand.

use crate::pcurve_cache::projected::Meters;
use std::sync::Arc;

use geom::{NurbsCurve3, Surface};
use geom_core::SizedPass;
use geom_core::bisect::{Budget, Step, bisect_within};
use geom_core::canonical_form::{ConeShape, cone_axial};
use geom_core::decision::Escalation;
use geom_core::k_stats::{OneSided, Wanting, decide, one_sided, prove, prove_one_sided};
use geom_core::work::{Allowed, Cap, Counted};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Sign};

use super::CompositeRefusal;
use crate::curve_face::cross::{Along, EveryCandidate, Held, Walked};
use crate::curve_pair::{MeetFault, Span, SpanEnd};
use crate::half_angle::Bisected;
use crate::pcurve_cache::spline_incidence::{Control, refined};
use crate::piece::{Ends, Side};
use crate::roots::{Unsettled, touch_or_tangency};
use crate::shares::Shares;
use geom_core::ladder::{Answering, Rung, climb};

/// What the walk of a span counts: [`Budget::past`] those it starts from
/// is its cap.
const RING_PIECES: Counted = Counted {
    name: "ring_pieces",
    unit: "pieces of a spline's span",
};

geom_core::decisions! {
    /// What a spline edge's crossings of an analytic face read of the
    /// composite form.
    pub enum CompositeRead {
        /// A coefficient, in metres, stands past the band.
        PastTheBand,
        /// The form's distance divisor is positive.
        Divisor,
        /// The form's slope keeps one sign.
        Slope,
        /// The form's side at a halving or an end.
        Side,
        /// A located crossing, or an end, is on the surface.
        RootOn,
        /// A crossing is at a crease's point.
        RootAtCrease,
        /// The stretch to a near end has a length.
        EndStretch,
        /// The residual's side at a bracket's end.
        BracketSide,
        /// The residual at a shallow bracket's end stands past the
        /// band.
        BracketBand,
        /// The pose's lever stays inside the session's box.
        Posed,
        /// The slope of a piece that turns once keeps one bend.
        Bend,
        /// The surface's distance where a piece turns.
        Turn,
    }
}

/// **The shortest piece cut**, as a share of the span: `2⁻⁴⁰`. A piece
/// is cut no finer, and one at the floor its readings do not settle
/// refuses ([`Unsettled::Floor`]). Forty halvings of a span's `f64`
/// shadow leave it twelve of its 52 bits, so the floor is met well
/// before the shadow closes on adjacent `f64`s, and the walk refuses on
/// its own floor rather than on the shadow's granularity; a piece that
/// narrow is far below any length the band reads on a curve of unit
/// speed, so nothing a coarser cut would settle is lost to it.
const FLOOR_SHARE: f64 = 1.0 / 1_099_511_627_776.0;

/// **The halvings that close on a near end's stretch or run, on a
/// continuation's bracket, on the part of a monotone piece within the
/// band a crossing's lever is read over ([`within_the_band`]), and on a
/// joined bracket's candidate ([`closed`])**: 64. A loop also ends where
/// its `f64` shadow closes on adjacent `f64`s, which on a piece of a unit
/// span is first; a piece whose ends stand near parameter zero is cut 64
/// times and no finer. Those loops bound a stretch, place an end's
/// meeting, or bound a lever from above, and a coarser one only leaves a
/// stretch longer, a window over an end's run, or a lever larger (posed shallow
/// the sooner). A crossing's own bracket is closed by the residual's
/// bisection ([`closed`]), which halves to adjacent scalars.
///
/// A joined bracket's candidate is the middle it reached, and the span's end
/// where none read on.
// work-bound: construction — the middle reached is a joined bracket's candidate, and the span's end where none reads on
const BISECTIONS: u32 = 64;

/// The most steps a shallow bracket's undecided end takes outward within
/// its monotone stretch ([`closed`]), each doubling the bracket: from a
/// float step, past the stretch's whole length.
// work-bound: unspendable — the doublings pass the stretch's whole length first
const WIDENINGS: usize = 1100;

/// One piece of the composite: its parameter's ends at the scalar, their
/// `f64` shadow, the numerator's and denominator's Bernstein rows, and
/// the carrier's own homogeneous rows in the chart frame (`w·x`, `w·y`,
/// `w·z`, `w`), which bound its speed over the piece ([`sup_speed`]).
#[derive(Clone)]
struct Piece<T> {
    a: T,
    b: T,
    shadow: (f64, f64),
    num: Vec<T>,
    den: Vec<T>,
    /// The numerator's term magnitude, from the piece its rows were
    /// composed on (`PieceRows::terms`): a part's rows are convex
    /// combinations of its parent's, so their rounding is the parent's.
    terms: T,
    carrier: [Vec<T>; 4],
    /// The whole knot span the piece is a part of, where an end of the
    /// span read cut it: what a piece too short for its own rows is read
    /// off ([`way`], [`top_speed`], [`outward`]).
    whole: Option<Arc<Self>>,
}

/// An end of a piece, read: definitely past the band on a side, or not,
/// with the band's escalation where the reading fell in its gap.
#[derive(Clone, Copy)]
enum Reading {
    Past(Sign),
    Near(Option<Indeterminate>),
}

impl Reading {
    /// The refusal of a reading the walk needed past the band.
    fn refused(self) -> CompositeRefusal {
        match self {
            Self::Near(gap) => touch_or_tangency(gap, CompositeRefusal::Escalated),
            Self::Past(_) => Unsettled::Tangency.into(),
        }
    }
}

impl<T> Piece<T> {
    /// The rows the piece is known by however short it is: the whole knot
    /// span it is a part of, where an end of the span read cut it, else its
    /// own.
    fn known(&self) -> &Self {
        self.whole.as_deref().unwrap_or(self)
    }
}

/// **A run within the band the walk has not left**: the piece before it,
/// past the band at its start on `side`, and the pieces after that one
/// that are within the band whole and go on the way it goes ([`way`]).
struct Open<T> {
    before: Piece<T>,
    past: Vec<Piece<T>>,
    side: Sign,
}

impl<T> Open<T> {
    /// The run's last piece.
    fn last(&self) -> &Piece<T> {
        self.past.last().unwrap_or(&self.before)
    }

    /// Where the run has come to, its shadow.
    fn end(&self) -> f64 {
        self.last().shadow.1
    }
}

/// Whether the last of `held` ends at the shadow `at`.
fn ends_at<T>(held: &[Piece<T>], at: f64) -> bool {
    held.last().is_some_and(|p| p.shadow.1 == at)
}

/// **A span end's stretch**: from the end, over the pieces `near` it that
/// are within the band whole, to the far end of `piece`, which reads past
/// the band. Every piece of it goes one way, each by its own reading
/// ([`way`]), so `f` is monotone over the whole of it and holds one meeting
/// at most, whatever knots it passes: a knot is where the carrier's rows
/// change and no place on the curve.
struct EndRun<'a, T> {
    piece: &'a Piece<T>,
    near: &'a [Piece<T>],
    at_start: bool,
}

impl<'a, T: Decide> EndRun<'a, T> {
    /// The stretch of one piece, the end's own.
    fn of(piece: &'a Piece<T>, at_start: bool) -> Self {
        Self {
            piece,
            near: &[],
            at_start,
        }
    }

    /// The piece the end is on.
    fn outer(&self) -> &Piece<T> {
        if self.at_start {
            self.near.first()
        } else {
            self.near.last()
        }
        .unwrap_or(self.piece)
    }

    /// Which of the span's ends it is: a span's parameters rise.
    fn which(&self) -> SpanEnd {
        if self.at_start {
            SpanEnd::Start
        } else {
            SpanEnd::Stop
        }
    }

    /// The end's parameter.
    fn end(&self) -> T {
        let outer = self.outer();
        if self.at_start { outer.a } else { outer.b }
    }

    /// The stretch's parameters, ascending.
    fn whole(&self) -> (T, T) {
        if self.at_start {
            (self.end(), self.piece.b)
        } else {
            (self.piece.a, self.end())
        }
    }

    /// An upper bound on the carrier's speed over it ([`top_speed`]).
    fn speed(&self) -> Result<T, CompositeRefusal> {
        self.near
            .iter()
            .map(top_speed)
            .try_fold(sup_speed(self.piece), |most, speed| {
                Some(most.zip(speed).map(|(a, b)| a.max(b)))
            })
            .flatten()
            .ok_or_else(|| Unsettled::Reach.into())
    }

    /// Whether a crossing on it is shallow on any piece of it.
    fn shallow(
        &self,
        left: Sign,
        shallow: &impl Fn(Sign, &Piece<T>) -> Result<bool, CompositeRefusal>,
    ) -> Result<bool, CompositeRefusal> {
        let mut any = shallow(left, self.piece)?;
        for part in self.near {
            any = any || shallow(left, part.known())?;
        }
        Ok(any)
    }

    /// From the end to where `f` is decided past the band ([`end_run`]).
    fn within(&self, read: &impl Fn(T) -> Reading) -> (T, T) {
        end_run(self.piece, (self.end(), self.at_start), read)
    }

    /// From the end, the parameter past which `f` is `proved` on the far
    /// side: on the first piece whose far end is.
    fn until(&self, proved: impl Fn(T) -> bool) -> T {
        let past = |p: &&Piece<T>| proved(end_value(p, !self.at_start));
        let first = if self.at_start {
            self.near.iter().find(past)
        } else {
            self.near.iter().rev().find(past)
        };
        stretched(first.unwrap_or(self.piece), self.at_start, proved)
    }

    /// How far past the end the crossing can stand ([`outward`]), read off
    /// the end's knot span where a piece within the band whole is too short
    /// to say ([`outward_on_span`]).
    fn outward(&self, far: Sign, past: &impl Fn(T, &Piece<T>, T) -> Option<Sign>) -> Option<T> {
        let outer = self.outer();
        outward(outer, self.at_start, far, past).or_else(|| {
            let span = outer.whole.as_deref().filter(|_| !self.near.is_empty())?;
            outward_on_span(span, (self.end(), self.at_start), far, past)
        })
    }
}

/// What the walk found, before it is placed.
enum Meeting<T> {
    /// A crossing located at the parameter, to be read ON, and the
    /// bracket the residual's sign change was closed on ([`closed`]).
    Crossing(T, Bracket<T>),
    /// A touch, where the carrier turns back from the surface, inside one
    /// piece or at a knot between two ([`touch`]): the parameter, the run
    /// that holds every point of the span within the band about it, and
    /// its bracket, or the refusal the reading there makes.
    Touch(T, (T, T), Result<Bracket<T>, CompositeRefusal>),
    /// A span end within the band: its meeting, where its point reads
    /// ON, the parameters from the end into the span that hold every
    /// crossing of the span its meeting stands for, the window it is
    /// refused over ([`end_run`]; joined with a located bracket, or the
    /// stretch an interval's chord was read over, where `near_end` says
    /// so), and the arc it stands for ([`end_meeting`]): an upper bound on
    /// the carrier's length over that window joined with how far past the
    /// end the crossing can stand, which a reader of where the crossing
    /// stands reads as its reach. The window holds the span's interior
    /// only; the arc covers both sides.
    /// The last is whether the carrier turns back there ([`turned_end`]).
    End((SpanEnd, T), (T, T), T, bool),
    /// A span end's run, from the end to where `f` reads past the band,
    /// that no reading places, and why. It holds every meeting at the
    /// end.
    Stretch((T, T), CompositeRefusal),
    /// A near end whose meeting lies past the end, beyond the band: no
    /// meeting of the span.
    Past,
}

/// **The ring composite's method** for the curve × face table: the
/// span's crossings of `surface`, each read ON it, and a root at each
/// end the band reads there. A piece the walk cannot settle, and a
/// meeting it cannot read, is a window over that piece or that meeting's
/// bracket, the walk reading on past it ([`read`]); a refusal of the
/// whole reading (a composite that does not form, the budget, a fault)
/// is one window over the span. Each is a
/// window by [`WindowOf`](crate::curve_face::cross::WindowOf)'s conversion
/// from [`CompositeRefusal`].
pub(in crate::curve_face) fn method<T: crate::ScalarLanes>(
    span: &Span<'_, T>,
    surface: &Surface<T>,
    band: Band,
) -> Walked<T> {
    let params = span.params();
    let geom::Curve3::Nurbs(net) = span.carrier() else {
        return Walked::whole(params, MeetFault::Desync);
    };
    read(
        (span.carrier(), net),
        crate::curve_face::ascending(params),
        surface,
        band,
    )
    .unwrap_or_else(|refusal| Walked::windowed(params, refusal.into()))
}

/// The walk over `[t0, t1]` (the module docs).
fn read<T: crate::ScalarLanes>(
    (carrier, net): (&geom::Curve3<T>, &NurbsCurve3<T>),
    (t0, t1): (T, T),
    surface: &Surface<T>,
    band: Band,
) -> Result<Walked<T>, CompositeRefusal> {
    let shadow = (t0.value_channel(), t1.value_channel());
    // `!(a < b)` is deliberate: a NaN end refuses.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(shadow.0 < shadow.1) {
        return Err(CompositeRefusal::Unread(
            "the span's ends do not read forward",
        ));
    }
    let (pieces, divisor, meters, origin) = pieces(net, (t0, t1), shadow, surface)?;
    let far = lever_length(carrier, (t0, t1), origin, meters);
    let ends = match (pieces.first(), pieces.last()) {
        (Some(first), Some(last)) => [end_value(first, true), end_value(last, false)],
        _ => return Err(CompositeRefusal::Unread("the span holds no piece")),
    };
    let floor = (shadow.1 - shadow.0) * FLOOR_SHARE;
    // The value `v` against the band: as a prune ([`clear`]), and on the
    // record.
    let test = |v: T| {
        one_sided(
            CompositeRead::PastTheBand,
            Margin::of(v / divisor),
            band,
            "a proof: a member's piece on one side has its parts there, and no root; one not shown \
             so is read by its slope, cut, or refused on what it was not shown",
        )
    };
    let read = |v: T| match test(v).rests().map(|decided| decided.sign) {
        Ok(s @ (Sign::Positive | Sign::Negative)) => Reading::Past(s),
        Ok(Sign::Zero) => Reading::Near(None),
        Err(diag) => Reading::Near(Some(diag)),
    };
    // A continuation's side ([`outward`]): the value `v` on the part
    // `beyond` of it, whose rounding is `growth` times a piece's, proved
    // where its lever is posed ([`continued_lever`]).
    let past = |v: T, beyond: &Piece<T>, growth: T| -> Option<Sign> {
        let metres = v / piece_divisor(meters, beyond).max(divisor);
        prove(CompositeRead::Side, Margin::sign_of(v))
            .ok()
            .filter(|s| *s != Sign::Zero && posed(continued_lever(far, growth, metres)))
    };
    let off = |t: T| -> (Point3<T>, Margin<T>) {
        let p = net.eval(t);
        (p, Margin::of(crate::implicit_residual(surface, p)))
    };
    // A piece that ended within the band at a knot, and those after it
    // within the band whole: read with the piece that leaves the band.
    let mut open: Option<Open<T>> = None;
    // The pieces from the span's start that are within the band whole, and
    // the one way they run: read with the piece that leaves the band.
    let mut lead: Option<(Vec<Piece<T>>, Sign)> = None;
    let mut meetings: Vec<Meeting<T>> = Vec::new();
    // The pieces the walk could not settle, each a window: every other
    // piece is settled on its own closed interval, so the meetings
    // outside the windows are exactly the ones found.
    let mut windows: Vec<((T, T), CompositeRefusal)> = Vec::new();
    let cap = Allowed::fixed(Cap::new(&RING_PIECES, Budget::past(pieces.len()).left()));
    let mut budget = Budget::new(cap.limit());
    let walked = bisect_within(pieces, &mut budget, |piece: Piece<T>| {
        // Whether the piece before is open at this piece's start. One this
        // piece does not read stays open, and is a window where the next
        // piece opens or the walk ends.
        let pending = open.as_ref().is_some_and(|o| o.end() == piece.shadow.0);
        // The window a refusal holds: the piece, or the stretch of the
        // pieces an arm read with it.
        let window = std::cell::Cell::new((piece.a, piece.b));
        let Err(wanting) = clear(&piece, &test) else {
            return Step::Settled;
        };
        let visit = || -> Result<Step<Piece<T>, CompositeRefusal>, CompositeRefusal> {
            let Some(slope) = slope_row(&piece.num, &piece.den) else {
                return cut(piece, floor, &read).map(Step::Halve);
            };
            // No cut brings a row back into the range: its degree is every
            // part's.
            if !finite(&slope) {
                return Err(CompositeRefusal::Unread(PAST_THE_RANGE));
            }
            // Which way the piece goes is read off its own rows, where they
            // are one-signed and posed at their least coefficient, or off the
            // knot span it is a part of, where it is too short for its own
            // ([`way`]). Otherwise it is cut while one coefficient is posed;
            // where none is, no part of it has a sign to read, and it
            // refuses, by the cut's own name where it lies within the band.
            // Which sign rounding gives a coefficient it swamps decides
            // nothing.
            let [_, most] = slope_levers(&piece, &slope);
            if !monotone(&piece) {
                // A piece whose slope changes sign once turns once, and what
                // it holds is read there and at its ends.
                if posed(far)
                    && let Some(turned) = turn(&piece, &slope, shown_sign)
                {
                    let narrow = turned.is_narrow(band);
                    let ends = [true, false].map(|at| read(end_value(&piece, at)));
                    match ends {
                        // Turned away: the piece stands past the band
                        // between its ends as at them.
                        [Reading::Past(l), Reading::Past(r)] if l == r && l != turned.toward => {
                            return Ok(Step::Settled);
                        }
                        // The part that holds the turn is too long to place it
                        // on the surface: the piece is cut.
                        _ if !narrow => {}
                        [Reading::Past(l), Reading::Past(r)] if l == r => {
                            let run = || turned.run(&piece, &read);
                            let stands = turned.reads(l, &off, &read, band);
                            match stands.inspect_err(|_| window.set(run()))? {
                                Turned::Clear => return Ok(Step::Settled),
                                Turned::Across => {}
                                Turned::On(t, bracket) => {
                                    let run = run();
                                    meetings.push(Meeting::Touch(t, run, Ok(bracket.over(run))));
                                    return Ok(Step::Settled);
                                }
                            }
                        }
                        // Turned beside the knot it ends at, or at it: read
                        // with the piece that starts there.
                        [Reading::Past(l), Reading::Near(_)]
                            if l == turned.toward
                                && piece.shadow.1 != shadow.1
                                && !turned.across(l, &read) =>
                        {
                            if let Some(run) = open.take() {
                                windows.push((
                                    (near_run(&run.before, false, &read), run.last().b),
                                    Unsettled::Tangency.into(),
                                ));
                            }
                            open = Some(Open {
                                before: piece,
                                past: Vec::new(),
                                side: l,
                            });
                            return Ok(Step::Settled);
                        }
                        [Reading::Near(_), Reading::Past(r)]
                            if r == turned.toward && pending && !turned.across(r, &read) =>
                        {
                            if let Some(run) = open.take() {
                                if run.side == r && run.past.is_empty() {
                                    window.set((run.before.a, piece.b));
                                    meetings.push(touch(
                                        &run.before,
                                        &piece,
                                        r,
                                        &off,
                                        &read,
                                        band,
                                    )?);
                                    return Ok(Step::Settled);
                                }
                                open = Some(run);
                            }
                        }
                        // Turned at the span's own end, or beside it.
                        [Reading::Near(_), Reading::Past(r)]
                            if r == turned.toward
                                && piece.shadow.0 == shadow.0
                                && !turned.across(r, &read) =>
                        {
                            meetings.push(turned_end(
                                &piece,
                                &turned,
                                true,
                                r,
                                (&off, &read),
                                band,
                            ));
                            return Ok(Step::Settled);
                        }
                        [Reading::Past(l), Reading::Near(_)]
                            if l == turned.toward
                                && piece.shadow.1 == shadow.1
                                && !turned.across(l, &read) =>
                        {
                            meetings.push(turned_end(
                                &piece,
                                &turned,
                                false,
                                l,
                                (&off, &read),
                                band,
                            ));
                            return Ok(Step::Settled);
                        }
                        _ => {}
                    }
                }
                let parts = cut(piece, floor, &read)?;
                if posed(most) {
                    return Ok(Step::Halve(parts));
                }
                return Err(Unsettled::Meter {
                    row: CompositeRead::Posed.erased(),
                }
                .into());
            }
            let is_shallow = |left: Sign, part: &Piece<T>| -> Result<bool, CompositeRefusal> {
                // Where `L` itself passes the box, a sign decided past the
                // band is read on numbers that round past the headroom,
                // and is not the model's: no pose reads there.
                if !posed(far) {
                    return Err(Unsettled::Meter {
                        row: CompositeRead::Posed.erased(),
                    }
                    .into());
                }
                Ok(!posed(far * root_lever(part, left, meters, &read)?))
            };
            let within_box = posed(far);
            // A monotone piece at the span's end whose surface is nearest
            // past that end, with no crossing there to stand for, turns
            // there: its end's touch, where its own bend says so.
            let at_end = |met: Meeting<T>, at_start: bool, far: Sign| {
                let tangent = matches!(
                    met,
                    Meeting::Stretch(_, CompositeRefusal::Unsettled(Unsettled::Tangency))
                );
                // The bend is asked only where its answer is the end's.
                if !(tangent && within_box) {
                    return met;
                }
                match turn(&piece, &slope, shown_sign) {
                    Some(turned) if turned.toward != far => met,
                    Some(turned) if turned.is_narrow(band) => {
                        turned_end(&piece, &turned, at_start, far, (&off, &read), band)
                    }
                    // The piece is not cut: the end refuses, and the search is
                    // asked again on the record, which holds open the sign
                    // that stopped it.
                    _ => {
                        let _ = turn(&piece, &slope, proved_sign);
                        met
                    }
                }
            };
            let (ra, rb) = (
                read(end_value(&piece, true)),
                read(end_value(&piece, false)),
            );
            match (ra, rb) {
                (Reading::Past(l), Reading::Past(r)) if l == r => {}
                (Reading::Past(l), Reading::Past(_)) => {
                    let speed = sup_speed(&piece).ok_or(Unsettled::Reach)?;
                    let shallow = is_shallow(l, &piece)?;
                    let whole = (piece.a, piece.b);
                    let (t, bracket) =
                        closed(net, surface, band, (whole, whole), (speed, shallow, None))?;
                    meetings.push(Meeting::Crossing(t, bracket));
                }
                (Reading::Near(_), Reading::Near(_)) => {
                    // Monotone and within the band at both ends, the piece
                    // is within it whole, and no cut of it reads past. It
                    // joins the run at an end of the span, or at a knot,
                    // that it carries on the way that run goes.
                    let (from_start, to_stop) =
                        (piece.shadow.0 == shadow.0, piece.shadow.1 == shadow.1);
                    let Some(goes) = way(&piece) else {
                        return cut(piece, floor, &read).map(Step::Halve);
                    };
                    // This check of the way, and `lead`'s below, part the
                    // run from a carrier that turns back at a corner: at a
                    // smooth knot both pieces' slopes are proved strictly
                    // on the one slope there, and cannot differ. A corner
                    // near the meeting is refused as a crease as well; one
                    // a shallow run away from it is refused here alone.
                    if pending && open.as_ref().is_some_and(|o| o.side == goes.flip()) {
                        let Some(mut run) = open.take() else {
                            unreachable!("a pending run is open")
                        };
                        run.past.push(piece);
                        if !to_stop {
                            open = Some(run);
                            return Ok(Step::Settled);
                        }
                        let held = EndRun {
                            piece: &run.before,
                            near: &run.past,
                            at_start: false,
                        };
                        window.set(held.whole());
                        meetings.push(near_end(
                            &held,
                            run.side,
                            (&off, &read),
                            (net, surface),
                            (band, &is_shallow, &past),
                        )?);
                        return Ok(Step::Settled);
                    }
                    if from_start && !to_stop {
                        lead = Some((vec![piece], goes));
                        return Ok(Step::Settled);
                    }
                    if !to_stop
                        && let Some((held, way)) = lead.as_mut()
                        && *way == goes
                        && ends_at(held, piece.shadow.0)
                    {
                        held.push(piece);
                        return Ok(Step::Settled);
                    }
                    return cut(piece, floor, &read).map(Step::Halve);
                }
                (Reading::Near(_), Reading::Past(far))
                    if lead.as_ref().is_some_and(|(held, way)| {
                        *way == far && ends_at(held, piece.shadow.0)
                    }) =>
                {
                    let Some((near, _)) = lead.take() else {
                        unreachable!("the run at the span's start is held")
                    };
                    let held = EndRun {
                        piece: &piece,
                        near: &near,
                        at_start: true,
                    };
                    window.set(held.whole());
                    meetings.push(near_end(
                        &held,
                        far,
                        (&off, &read),
                        (net, surface),
                        (band, &is_shallow, &past),
                    )?);
                }
                (Reading::Near(_), Reading::Past(far)) if piece.shadow.0 == shadow.0 => {
                    let met = near_end(
                        &EndRun::of(&piece, true),
                        far,
                        (&off, &read),
                        (net, surface),
                        (band, &is_shallow, &past),
                    )?;
                    meetings.push(at_end(met, true, far));
                }
                (Reading::Past(far), Reading::Near(_)) if piece.shadow.1 == shadow.1 => {
                    let met = near_end(
                        &EndRun::of(&piece, false),
                        far,
                        (&off, &read),
                        (net, surface),
                        (band, &is_shallow, &past),
                    )?;
                    meetings.push(at_end(met, false, far));
                }
                (Reading::Past(far), Reading::Near(_)) => {
                    // A piece still open was read by none: its run at its
                    // knot is a window. This one opens in its turn.
                    if let Some(run) = open.take() {
                        windows.push((
                            (near_run(&run.before, false, &read), run.last().b),
                            Unsettled::Tangency.into(),
                        ));
                    }
                    open = Some(Open {
                        before: piece,
                        past: Vec::new(),
                        side: far,
                    });
                }
                (Reading::Near(_), Reading::Past(far)) => {
                    let Some(Open {
                        before,
                        past: between,
                        side: l,
                    }) = (if pending { open.take() } else { None })
                    else {
                        // The piece before this knot read definitely
                        // past the band there, and this one not: they
                        // part only by their rows' rounding.
                        windows.push((
                            (piece.a, near_run(&piece, true, &read)),
                            Unsettled::Tangency.into(),
                        ));
                        return Ok(Step::Settled);
                    };
                    // Whatever the arm refuses, its window holds the run
                    // it read: both pieces.
                    window.set((before.a, piece.b));
                    // Every point of the two pieces within the band, and
                    // the pieces between them whole, lie between their runs
                    // at the knots.
                    let run = (
                        near_run(&before, false, &read),
                        near_run(&piece, true, &read),
                    );
                    meetings.push(if l == far {
                        if between.is_empty() {
                            touch(&before, &piece, l, &off, &read, band)?
                        } else {
                            // It ran on past a knot before it turned back:
                            // no reading places a touch over more than one.
                            Meeting::Touch(piece.a, run, Err(ra.refused()))
                        }
                    } else if !monotone(&before) {
                        // The piece before turned back short of the knot, or
                        // at it, and this one crosses: a touch and a crossing
                        // the band does not part, over their runs.
                        // The turn was found when the piece was read, and says
                        // here only how wide the window is.
                        if let Some(turned) = slope_row(&before.num, &before.den)
                            .and_then(|row| turn(&before, &row, shown_sign))
                        {
                            window.set((turned.run(&before, &read).0, run.1));
                        }
                        return Err(Unsettled::Tangency.into());
                    } else {
                        // The bracket spans the knots, so the largest of
                        // the pieces' bounds is one over all of it.
                        let (Some(first), Some(second)) = (sup_speed(&before), sup_speed(&piece))
                        else {
                            return Err(Unsettled::Reach.into());
                        };
                        let (mut speed, mut shallow) = (
                            first.max(second),
                            is_shallow(l, &before)? || is_shallow(l, &piece)?,
                        );
                        for part in &between {
                            speed = speed.max(top_speed(part).ok_or(Unsettled::Reach)?);
                            shallow = shallow || is_shallow(l, part.known())?;
                        }
                        let (t, bracket) = closed(
                            net,
                            surface,
                            band,
                            (run, (before.a, piece.b)),
                            (speed, shallow, None),
                        )?;
                        Meeting::Crossing(t, bracket)
                    });
                }
            }
            Ok(Step::Settled)
        };
        match visit() {
            Ok(Step::Halve(halves)) => Step::HalveWanting(halves, wanting),
            Ok(step) => step,
            // A fault is the reading's, never a stretch's.
            Err(refusal @ CompositeRefusal::Contradiction(_)) => Step::Stop(refusal),
            Err(refusal) => {
                // The piece's own readings are all it went without: its
                // coefficients are means of those of the pieces it was cut
                // from, so where one of its own is decided not past the
                // band no member shows any of those clear.
                let _ = wanting.rests();
                windows.push((window.get(), refusal));
                Step::Settled
            }
        }
    });
    match walked {
        Err(geom_core::bisect::Exhausted) => {
            return Err(Unsettled::Spent(cap.ran_out(cap.limit())).into());
        }
        Ok(Some(refusal)) => return Err(refusal),
        Ok(None) => {}
    }
    if let Some(run) = open {
        windows.push((
            (near_run(&run.before, false, &read), run.last().b),
            read(end_value(run.last(), false)).refused(),
        ));
    }
    // A run at the span's start that no piece carried past the band.
    if let Some((held, _)) = lead
        && let (Some(first), Some(last)) = (held.first(), held.last())
    {
        windows.push(((first.a, last.b), read(end_value(last, false)).refused()));
    }
    // Both ends past the band: the crossings' count has the parity of
    // the ends' sides, an even count where they agree. A count that does
    // not is a reading of this span that came out wrong, a kernel fault.
    // No input reaches it while the walk holds its own invariants: every
    // piece end it reads past the band is decided past it, so adjacent
    // pieces agree on the side at a shared end; a clear piece is one-sided
    // past the band and holds no crossing; a monotone piece holds a
    // crossing exactly where its ends are proved opposite; and every
    // other piece end within the band either locates its crossing or
    // is a window. The guard is the backstop for a
    // walk that breaks one of them, with no seam to inject one. With a
    // window open the count inside it is unknown, and the guard reads
    // nothing.
    if windows.is_empty()
        && let [Reading::Past(start), Reading::Past(stop)] = ends.map(read)
    {
        let crossings = meetings
            .iter()
            .filter(|m| matches!(m, Meeting::Crossing(..)))
            .count();
        if (crossings % 2 == 1) != (start != stop) {
            return Err(CompositeRefusal::Contradiction(
                "the crossings' count disagrees with the sides of the span's ends",
            ));
        }
    }
    // A piece within the band whole refuses on the first of its shares
    // read in the gap. Where it starts or ends at an end of the span that
    // is in the gap too, the refusal is of the reading that binds first
    // (`MarginDiag::binds_before`), each read on the form, and the end's on
    // a tie. The end's is quoted by its distance.
    let owned = |window: (T, T), refusal: CompositeRefusal| {
        let CompositeRefusal::Escalated(mut binds) = refusal else {
            return refusal;
        };
        let mut owned = refusal;
        for (end, t, value, at) in [
            (SpanEnd::Start, t0, ends[0], window.0),
            (SpanEnd::Stop, t1, ends[1], window.1),
        ] {
            if at.value_channel() == t.value_channel()
                && let Reading::Near(Some(form)) = read(value)
                && form.margin.binds_before(binds.margin)
                && let Err(diag) = decide(CompositeRead::RootOn, off(t).1, band)
            {
                binds = form;
                owned = CompositeRefusal::EndInGap(end, diag.erased());
            }
        }
        owned
    };
    let mut walked = settle(net, shadow, band, meetings, &off);
    for (window, refusal) in windows {
        walked.push_window((window, owned(window, refusal).into()));
    }
    Ok(walked)
}

/// **Where a piece turns**: its slope `M = N′D − ND′` keeps one bend
/// (every coefficient of `M′` one side of zero, `CompositeRead::Bend`),
/// so `M` has one zero at most and `f` one extremum, held in `held`.
struct Turn<T> {
    /// The part of the piece that holds the extremum: the slope's one
    /// sign change bisected, or the end it stands nearest.
    held: Piece<T>,
    /// The side the piece's ends stand on where the extremum is the
    /// piece's nearest to the surface: positive for a least value.
    toward: Sign,
    /// The slope at the piece's start and at its end, and the least of its
    /// bend between them, each over the piece's own width.
    slopes: [T; 2],
    least: T,
}

/// What the extremum of a piece reads ([`Turn::reads`]).
enum Turned<T> {
    /// Past the band on the ends' side: the piece meets nothing.
    Clear,
    /// Past the band on the other side: the piece crosses twice.
    Across,
    /// On the surface: the touch and what holds it.
    On(T, TouchHeld<T>),
}

/// The bracket a touch's extremum was closed on, before the run it
/// stands for is read.
struct TouchHeld<T> {
    ends: (T, T),
    length: T,
}

impl<T: Decide> TouchHeld<T> {
    /// The touch's bracket, standing for `run`.
    fn over(self, run: (T, T)) -> Bracket<T> {
        Bracket::Touch {
            ends: self.ends,
            length: self.length,
            run,
        }
    }
}

/// The one side of zero that every coefficient of the slope's derivative
/// `bend` is on (`CompositeRead::Bend`), each sign read by `sign`.
fn bends<T: Decide>(bend: &[T], sign: impl Fn(CompositeRead, T) -> Option<Sign>) -> Option<Sign> {
    let side = |&v: &T| sign(CompositeRead::Bend, v).filter(|&s| s != Sign::Zero);
    let toward = side(bend.first()?)?;
    (bend[1..].iter().all(|v| side(v) == Some(toward))).then_some(toward)
}

/// **The turn of a piece whose slope row is `slope`**: `None` where the
/// slope's own derivative is not one-signed, or its sign is not posed
/// (its row's rounding is the slope's, [`slope_levers`], times twice the
/// slope's degree). Finding it decides nothing, so `sign` is read off the
/// record ([`shown_sign`]): a piece whose turn is not found, or not closely
/// enough ([`Turn::is_narrow`]), is cut. Where it is not cut, and that
/// refuses, the caller asks again on the record ([`proved_sign`]).
fn turn<T: crate::ScalarLanes>(
    piece: &Piece<T>,
    slope: &[T],
    sign: impl Fn(CompositeRead, T) -> Option<Sign>,
) -> Option<Turn<T>> {
    let bend = derivative(slope);
    let toward = bends(&bend, &sign)?;
    let greatest = slope.iter().map(|v| v.abs()).fold(T::zero(), T::max);
    let least = bend.iter().map(|v| v.abs()).fold(bend[0].abs(), T::min);
    let [_, over_greatest] = slope_levers(piece, slope);
    let growth = T::integer(2 * slope.len().saturating_sub(1));
    if !posed(over_greatest * greatest * growth / least) {
        return None;
    }
    let held = halved(piece, |p| {
        let Some(row) = slope_row(&p.num, &p.den) else {
            return Keep::Neither;
        };
        let at = split_row(&row, T::lit(HALF)).1[0];
        match sign(CompositeRead::Slope, at) {
            // Before a least value `f` falls: the slope is on the other
            // side from the bend. Zero is the extremum itself, which either
            // half ends at.
            Some(Sign::Zero) => Keep::Left,
            Some(s) if s == toward => Keep::Left,
            Some(_) => Keep::Right,
            None => Keep::Neither,
        }
    });
    Some(Turn {
        held,
        toward,
        slopes: [slope[0], slope[slope.len() - 1]],
        least,
    })
}

impl<T: Decide> Turn<T> {
    /// Whether the held part is short enough to place the extremum on the
    /// surface: its length is within the band's zero. The halving stops where
    /// the slope at a middle has no sign shown, which over a box is as far
    /// from the turn as the box is wide, and where the turn is at that middle
    /// is at once.
    fn is_narrow(&self, band: Band) -> bool {
        self.length().is_some_and(|length| {
            let read = one_sided(
                CompositeRead::Turn,
                Margin::of(length),
                band,
                "a proof: a piece whose turn is held too loosely to be placed is cut, and each part \
                 is read as any piece is",
            );
            read.prunes(SizedPass::Zero).is_some()
        })
    }

    /// The carrier's length over the held part, from above.
    fn length(&self) -> Option<T> {
        Some(sup_speed(&self.held)? * (self.held.b - self.held.a).abs())
    }

    /// **The extremum, read once.** The surface's distance at the held
    /// part's middle, widened by the carrier's length over that part (a
    /// distance grows no faster than the point moves), is within the
    /// band's zero: the carrier touches there. The form's own metred value,
    /// which bounds the distance from below, says where it is past the
    /// band. A reading that is neither refuses, and no sign is read in the
    /// band.
    ///
    /// # Errors
    ///
    /// The extremum in the band's gap, or on the surface by one reading and
    /// not the other.
    fn reads(
        &self,
        ends: Sign,
        off: &impl Fn(T) -> (Point3<T>, Margin<T>),
        read: &impl Fn(T) -> Reading,
        band: Band,
    ) -> Result<Turned<T>, CompositeRefusal> {
        let held = &self.held;
        let past = |v: T| matches!(read(v), Reading::Past(s) if s == ends);
        if (held.num.iter().zip(&held.den)).all(|(&n, &d)| past(n / d)) {
            return Ok(Turned::Clear);
        }
        if self.across(ends, read) {
            return Ok(Turned::Across);
        }
        let length = self.length().ok_or(Unsettled::Reach)?;
        let t = geom_core::mid_param(held.a, held.b);
        let at = off(t).1.value().abs();
        let distance = at + length;
        let sign = |v: T| {
            decide(CompositeRead::Turn, Margin::of(v), band)
                .map_err(|diag| CompositeRefusal::Escalated(diag.erased()))
        };
        if sign(distance)? == Sign::Zero {
            let ends = (held.a, held.b);
            return Ok(Turned::On(t, TouchHeld { ends, length }));
        }
        // Past the band by the held part's length alone: the point's own
        // margin is the one to name, where it is in the gap.
        sign(at)?;
        Err(Unsettled::Tangency.into())
    }

    /// **How far past an end of `piece` its slope's zero stands**, from
    /// above, along the carrier's own polynomial continued there
    /// ([`continued`]): zero where the piece has turned before that end.
    /// The continuation is taken long enough to hold the zero, by the least
    /// bend over the piece and over it: the slope there runs down at that
    /// rate at least. `None` where none within the piece's width keeps the
    /// bend.
    fn beyond(&self, piece: &Piece<T>, at_start: bool) -> Option<T> {
        let slope = self.slopes[if at_start { 0 } else { 1 }];
        // The slope runs from the side against the bend to the bend's own.
        match proved_sign(CompositeRead::Slope, slope) {
            Some(Sign::Zero) => return Some(T::zero()),
            Some(side) if (side == self.toward) != at_start => return Some(T::zero()),
            _ => {}
        }
        let speed = sup_speed(piece)?;
        let half = T::lit(HALF);
        (0..=CONTINUED).rev().find_map(|k| {
            let share = half.powi(k as i32);
            let on = continued(piece, at_start, share);
            let bend = derivative(&slope_row(&on.num, &on.den)?);
            (bends(&bend, proved_sign)? == self.toward).then_some(())?;
            let bent = bend.iter().map(|v| v.abs() / share.powi(2));
            let widths = slope.abs() / bent.fold(self.least, T::min);
            let held = proved_sign(CompositeRead::Bend, share - widths)?;
            (held != Sign::Negative).then_some(())?;
            Some(widths * (piece.b - piece.a).abs() * speed.max(sup_speed(&on)?))
        })
    }

    /// Whether the extremum is past the band on the side `ends` is not:
    /// the piece crosses the surface there, and is no touch.
    fn across(&self, ends: Sign, read: &impl Fn(T) -> Reading) -> bool {
        matches!(read(value_at(&self.held, T::lit(HALF))), Reading::Past(s) if s != ends)
    }

    /// The parameters of `piece`, both of whose ends are past the band,
    /// that hold every one of its points within it: `f` is monotone either
    /// side of the extremum.
    fn run(&self, piece: &Piece<T>, read: &impl Fn(T) -> Reading) -> (T, T) {
        let near = |part: &Piece<T>, before: bool| {
            // Whether the part's middle stands before the held part, and
            // whether it is past the band there.
            let middle = geom::bracket_mid(part.shadow);
            let outside = if before {
                middle < self.held.shadow.0
            } else {
                middle > self.held.shadow.1
            };
            outside && matches!(read(value_at(part, T::lit(HALF))), Reading::Past(_))
        };
        let before = halved(piece, |p| {
            if near(p, true) {
                Keep::Right
            } else {
                Keep::Left
            }
        });
        let after = halved(piece, |p| {
            if near(p, false) {
                Keep::Left
            } else {
                Keep::Right
            }
        });
        (before.a, after.b)
    }
}

/// **A span end within the band beside which the piece turns**: `piece`
/// starts (`at_start`) or ends at it, and its other end is past the band
/// on the side `ends`, towards which it turns. Where the extremum reads on
/// the surface and the end's own point does too, the two are one meeting,
/// the end's, a touch: the piece is monotone between them, so every point
/// of it there is within the band, and the run from the end holds every
/// one after. Where the slope's zero stands past the end, the arc covers
/// that ([`Turn::beyond`]). An end read off, with the
/// extremum on, does not decide which of them the meeting is, and is a
/// window over the run.
fn turned_end<T: Decide>(
    piece: &Piece<T>,
    turned: &Turn<T>,
    at_start: bool,
    ends: Sign,
    (off, read): (
        &impl Fn(T) -> (Point3<T>, Margin<T>),
        &impl Fn(T) -> Reading,
    ),
    band: Band,
) -> Meeting<T> {
    let whole = turned.run(piece, read);
    let (end, run) = if at_start {
        (piece.a, (piece.a, whole.1))
    } else {
        (piece.b, (whole.0, piece.b))
    };
    let touch = || {
        // The end reads within the band where nothing nearer does.
        let Turned::On(..) = turned.reads(ends, off, read, band)? else {
            return Err(Unsettled::Tangency.into());
        };
        let on = decide(CompositeRead::RootOn, off(end).1, band)
            .map_err(|diag| CompositeRefusal::Escalated(diag.erased()))?;
        if on == Sign::Zero
            && let Some(beyond) = turned.beyond(piece, at_start)
            && let Meeting::End(at, run, arc, _) =
                end_meeting(&EndRun::of(piece, at_start), run, beyond)?
        {
            return Ok(Meeting::End(at, run, arc, true));
        }
        Err(Unsettled::Tangency.into())
    };
    touch().unwrap_or_else(|why| Meeting::Stretch(run, why))
}

/// **A touch at a knot**, or beside it: the piece `before` it and the one
/// `after`, both within the band there and past it, on the side `ends`,
/// at their other ends, each monotone or turning once towards the
/// surface. The surface's nearest is where a piece turns, or the knot
/// itself where neither does. Where both turn, the knot stands between
/// two turns, and the three are one touch only where all read on. The
/// touch is placed at the knot wherever the knot reads on.
fn touch<T: crate::ScalarLanes>(
    before: &Piece<T>,
    after: &Piece<T>,
    ends: Sign,
    off: &impl Fn(T) -> (Point3<T>, Margin<T>),
    read: &impl Fn(T) -> Reading,
    band: Band,
) -> Result<Meeting<T>, CompositeRefusal> {
    let turned = |piece: &Piece<T>| {
        let slope = slope_row(&piece.num, &piece.den)?;
        // A monotone piece's nearest is the knot.
        if monotone(piece) {
            return None;
        }
        // One that turns is here for its turn, found and narrow: the walk
        // hands no other on to its knot.
        turn(piece, &slope, shown_sign).filter(|turned| turned.toward == ends)
    };
    let turns = [turned(before), turned(after)];
    let reach = |piece: &Piece<T>, turned: &Option<Turn<T>>, at_start: bool| match turned {
        Some(turned) => {
            let run = turned.run(piece, read);
            if at_start { run.1 } else { run.0 }
        }
        None => near_run(piece, at_start, read),
    };
    let run = (
        reach(before, &turns[0], false),
        reach(after, &turns[1], true),
    );
    let knot = after.a;
    let at_knot = || match decide(CompositeRead::Turn, off(knot).1, band) {
        Ok(Sign::Zero) => Ok(()),
        Ok(_) => Err(Unsettled::Tangency.into()),
        Err(diag) => Err(CompositeRefusal::Escalated(diag.erased())),
    };
    let stand: Vec<_> = (turns.iter().flatten())
        .map(|turned| turned.reads(ends, off, read, band))
        .collect();
    let mut refused = stand.iter().find_map(|stands| match stands {
        Ok(Turned::On(..)) => None,
        // The piece comes no nearer than past the band, and the knot is
        // within it: the two readings part by their rows' rounding.
        Ok(Turned::Clear | Turned::Across) => Some(Unsettled::Tangency.into()),
        Err(refusal) => Some(*refusal),
    });
    let nearest = stand.into_iter().find_map(|stands| match stands {
        Ok(Turned::On(t, held)) => Some((t, held)),
        _ => None,
    });
    let on = at_knot();
    let whole = TouchHeld {
        ends: (knot, knot),
        length: T::zero(),
    };
    let (t, held) = match (&on, nearest) {
        // The knot reads on, as the turn does: the touch is proposed there,
        // at the model's own parameter, and an edge split at it leaves no
        // sliver of a piece between the two.
        (Ok(()), _) | (Err(_), None) => (knot, whole),
        (Err(_), Some(turned)) => turned,
    };
    if turns.iter().flatten().count() != 1 {
        refused = refused.or(on.err());
    }
    Ok(Meeting::Touch(
        t,
        run,
        match refused {
            Some(refusal) => Err(refusal),
            None => Ok(held.over(run)),
        },
    ))
}

/// The pieces of a span ([`pieces`]) and the divisor over the net's
/// hull.
type Pieces<T> = (Vec<Piece<T>>, T, Meters<T>, Point3<T>);

/// The carrier's Bézier pieces over `[t0, t1]`, each with its composite
/// rows, and an upper bound on the form's distance divisor over the
/// net's hull (one on the plane).
fn pieces<T: Decide>(
    net: &NurbsCurve3<T>,
    (t0, t1): (T, T),
    (s0, s1): (f64, f64),
    surface: &Surface<T>,
) -> Result<Pieces<T>, CompositeRefusal> {
    let unread = CompositeRefusal::Unread;
    let super::Chart {
        origin,
        axes: e,
        form,
        meters,
    } = super::chart(surface, |v| v, |v: T| !v.is_poison())?;
    let divisor = divisor(
        meters,
        net.control().iter().map(|&p| {
            let g = p - origin;
            [g.dot(e[0]), g.dot(e[1]), g.dot(e[2])]
        }),
    );
    if !matches!(
        prove(CompositeRead::Divisor, Margin::sign_of(divisor)),
        Ok(Sign::Positive)
    ) {
        return Err(CompositeRefusal::FaceDegenerate(
            "the form's distance divisor is not shown positive",
        ));
    }
    let row: Vec<Control<T>> = net
        .control()
        .iter()
        .zip(net.held_weights())
        .map(|(&p, &w)| {
            let g = p - origin;
            [g.dot(e[0]) * w, g.dot(e[1]) * w, g.dot(e[2]) * w, w]
        })
        .collect();
    let knots = net.knot_values();
    let p = knots.degree();
    let runs: Vec<T> = knots.breakpoints().collect();
    let row = refined(knots, row)
        .filter(|row| p > 0 && runs.len() >= 2 && row.len() == (runs.len() - 1) * p + 1)
        .ok_or(unread("the carrier does not cut to its Bézier pieces"))?;
    let mut out = Vec::new();
    for (j, ends) in runs.windows(2).enumerate() {
        let (k0, k1) = (ends[0], ends[1]);
        let (v0, v1) = (k0.value_channel(), k1.value_channel());
        if !(v1 > s0 && v0 < s1) {
            continue;
        }
        let whole: [Vec<T>; 4] =
            core::array::from_fn(|c| row[j * p..=j * p + p].iter().map(|h| h[c]).collect());
        let mut rows = whole.clone();
        let (mut a, mut b, mut shadow) = (k0, k1, (v0, v1));
        if v0 < s0 {
            let s = (t0 - a) / (b - a);
            rows = rows.map(|r| split_row(&r, s).1);
            (a, shadow.0) = (t0, s0);
        }
        if v1 > s1 {
            let s = (t1 - a) / (b - a);
            rows = rows.map(|r| split_row(&r, s).0);
            (b, shadow.1) = (t1, s1);
        }
        if !positive(&rows[3]) {
            return Err(unread("a weight of the carrier is not shown positive"));
        }
        // `None` where a row passes the range ([`PAST_THE_RANGE`]).
        let composed = |a: T, b: T, shadow: (f64, f64), rows: [Vec<T>; 4]| {
            let shadows = rows
                .each_ref()
                .map(|r| r.iter().map(|v| v.value_channel()).collect::<Vec<f64>>());
            let pose = form.pose(
                [&shadows[0], &shadows[1], &shadows[2]],
                &shadows[3],
                |v: T| v.value_channel(),
            );
            let geom_core::spline::canonical_rows::PieceRows { num, den, terms } = form
                .piece_rows([&rows[0], &rows[1], &rows[2]], &rows[3], pose)
                .filter(|rows| finite(rows.num.iter().chain(&rows.den).chain([&rows.terms])))?;
            Some(Piece {
                a,
                b,
                shadow,
                num,
                den,
                terms,
                carrier: rows,
                whole: None,
            })
        };
        let mut piece = composed(a, b, shadow, rows).ok_or(unread(PAST_THE_RANGE))?;
        if v0 < s0 || v1 > s1 {
            piece.whole = composed(k0, k1, (v0, v1), whole).map(Arc::new);
        }
        out.push(piece);
    }
    if out.is_empty() {
        return Err(unread("the span holds no piece"));
    }
    Ok((out, divisor, meters, origin))
}

/// An upper bound on the form's distance divisor
/// (`projected::Meters::divisor`) over the box of `points` in the chart
/// frame, each term read where it only grows over the box. On the torus
/// the two tube distances are `a² = (ρ − R)² + z²` and
/// `b² = (ρ + R)² + z²`, each at most its greatest over the box's range
/// of `ρ` and `|z|`, and `|x² − r²| ≤ x² + r²`, so the divisor is at most
/// `max((a + r)·(b² + r²), (b + r)·(a² + r²))`: about `8R²r` on a box
/// near the tube, and about `8R³` on one that reaches the axis. One on
/// the plane.
pub(super) fn divisor<T: Decide>(meters: Meters<T>, points: impl Iterator<Item = [T; 3]>) -> T {
    // Each coordinate's least and greatest over the points.
    let mut lo = [T::zero(); 3];
    let mut hi = [T::zero(); 3];
    for (i, q) in points.enumerate() {
        for k in 0..3 {
            (lo[k], hi[k]) = if i == 0 {
                (q[k], q[k])
            } else {
                (lo[k].min(q[k]), hi[k].max(q[k]))
            };
        }
    }
    let most = |k: usize| hi[k].abs().max(lo[k].abs());
    // The box's distance from the axis, least: zero on a box the axis
    // passes through.
    let least = |k: usize| T::zero().max(lo[k]).max(-hi[k]);
    let rho = (most(0).powi(2) + most(1).powi(2)).sqrt();
    let rho_lo = (least(0).powi(2) + least(1).powi(2)).sqrt();
    let norm = (rho.powi(2) + most(2).powi(2)).sqrt();
    match meters {
        Meters::Plane => T::one(),
        Meters::Cylinder { radius } => rho + radius,
        Meters::Elliptic {
            round,
            semi: [a, b],
        } => (rho + round) * (round / a.min(b)),
        Meters::Sphere { radius } => norm + radius,
        Meters::Spheroid { equatorial, polar } => {
            let squash = equatorial / polar;
            let s = (rho.powi(2) + (most(2) * squash).powi(2)).sqrt();
            (s + equatorial) * T::one().max(squash)
        }
        // The axial part is linear in the height.
        Meters::Cone {
            radius, sin, cos, ..
        } => {
            let axial = |z: T| cone_axial(ConeShape { radius, sin, cos }, z).abs();
            rho * cos + axial(lo[2]).max(axial(hi[2]))
        }
        Meters::Torus { major, minor } | Meters::Spindle { major, minor } => {
            let z2 = most(2).powi(2);
            let tube = |r: T| ((rho_lo - r).powi(2)).max((rho - r).powi(2)) + z2;
            let (a2, b2) = (tube(major), tube(-major));
            let r2 = minor.powi(2);
            let r = minor.abs();
            ((a2.sqrt() + r) * (b2 + r2)).max((b2.sqrt() + r) * (a2 + r2))
        }
    }
}

/// Why a composite is not read where a coefficient of its rows, or of its
/// slope's, is no finite number: a high degree's binomials, or their
/// products with the coefficients, pass the scalar's range.
const PAST_THE_RANGE: &str =
    "the composite's rows pass the range of the numbers at the carrier's degree";

/// Whether every value is finite. An overflowed coefficient is no bound on
/// its row at a point scalar: it reads as definitely past any band, on a
/// side its real value may not be on, so no verdict is read off one.
fn finite<'a, T: Decide + 'a>(values: impl IntoIterator<Item = &'a T>) -> bool {
    values.into_iter().all(|&v| geom_core::is_finite_length(v))
}

/// Whether every coefficient ratio of the piece is decided past the band
/// on one side. The rows are finite ([`pieces`]). Its readings are off the
/// record: which side a span that answers lies on is its ends', which the
/// table reads against the surface (`cross.rs`, `owed_ends`), and how many
/// pieces it was shown clear in is route. Where it is not clear, what was undecided is
/// handed back.
fn clear<T: Decide>(piece: &Piece<T>, test: &impl Fn(T) -> OneSided) -> Result<(), Wanting> {
    let mut wanting = Wanting::default();
    let mut side = None;
    for (&n, &d) in piece.num.iter().zip(&piece.den) {
        let read = test(n / d);
        wanting.note(&read);
        match read.prunes(SizedPass::NonZero) {
            Some(s) if side.is_none_or(|held| held == s) => side = Some(s),
            _ => return Err(wanting),
        }
    }
    side.map(|_| ()).ok_or(wanting)
}

/// The sign every coefficient of the slope row `row` (`N′D − ND′`) is
/// proved to hold (`CompositeRead::Slope`): `None` where one is not
/// proved strictly signed, or they differ, or there is none, or one is not
/// [`finite`].
fn one_signed<T: Decide>(row: &[T]) -> Option<Sign> {
    if !finite(row) {
        return None;
    }
    let mut sign = None;
    for &v in row {
        let s = slope_sign(v)?;
        if sign.is_some_and(|held| held != s) {
            return None;
        }
        sign = Some(s);
    }
    sign
}

/// The sign `v` is proved to have, asked as `read`: `None` where none is.
fn proved_sign<T: Decide>(read: CompositeRead, v: T) -> Option<Sign> {
    prove(read, Margin::sign_of(v)).ok()
}

/// The sign `v` is shown to have, off the record: what a search for a turn
/// asks at each step ([`turn`]).
fn shown_sign<T: Decide>(read: CompositeRead, v: T) -> Option<Sign> {
    let why = "a proof: a turn not found leaves the piece to be cut, and each part is read as any \
               piece is, or the end that asked refuses and asks it again on the record; one found \
               is read against the band on its own";
    prove_one_sided(read, Margin::sign_of(v), why).prunes(SizedPass::AnySign)
}

/// A slope coefficient `v`'s sign, proved strictly one side of zero
/// (`CompositeRead::Slope`).
fn slope_sign<T: Decide>(v: T) -> Option<Sign> {
    proved_sign(CompositeRead::Slope, v).filter(|&s| s != Sign::Zero)
}

/// **Which way `f` goes over the piece**: the sign its slope is proved to
/// keep, read off the knot span the piece is a part of ([`Piece::known`])
/// and cut to it. The slope row of a piece an ulp long, formed from its own
/// rows, is their rounding alone. `None` where no one sign is proved, or
/// the verdict's lever ([`slope_levers`]) is past the session box.
fn way<T: crate::ScalarLanes>(piece: &Piece<T>) -> Option<Sign> {
    let known = piece.known();
    let row = slope_row(&known.num, &known.den)?;
    let row = if piece.whole.is_some() {
        let width = known.b - known.a;
        part_of(
            &row,
            ((piece.a - known.a) / width, (piece.b - known.a) / width),
        )
    } else {
        row
    };
    one_signed(&row).filter(|_| posed(slope_levers(known, &row)[0]))
}

/// Whether the piece goes one way: by its own slope where that is
/// one-signed and posed, or by its knot span's ([`way`]).
fn monotone<T: crate::ScalarLanes>(piece: &Piece<T>) -> bool {
    slope_row(&piece.num, &piece.den)
        .is_some_and(|row| one_signed(&row).is_some() && posed(slope_levers(piece, &row)[0]))
        || way(piece).is_some()
}

/// A row over a piece, over the shares `(sa, sb)` of it.
fn part_of<T: Decide>(row: &[T], (sa, sb): (T, T)) -> Vec<T> {
    let left = split_row(row, sb).0;
    split_row(&left, sa / sb).1
}

/// [`sup_speed`] over a piece of any length: over the knot span it is a part
/// of, whose bound holds on it.
fn top_speed<T: Decide>(piece: &Piece<T>) -> Option<T> {
    sup_speed(piece.known())
}

/// `f` at the piece's start (`at_start`) or end: the ratio of the rows'
/// end coefficients, which a Bernstein row interpolates.
fn end_value<T: Decide>(piece: &Piece<T>, at_start: bool) -> T {
    let pick = |row: &[T]| {
        if at_start { row.first() } else { row.last() }
            .copied()
            .unwrap_or_else(|| unreachable!("a piece's row holds its degree's coefficients"))
    };
    pick(&piece.num) / pick(&piece.den)
}

/// The derivative's Bernstein row over the piece's own unit parameter
/// (whose positive scale changes no sign): `n·(c[i+1] − c[i])`.
fn derivative<T: Decide>(row: &[T]) -> Vec<T> {
    let n = T::integer(row.len().saturating_sub(1));
    row.windows(2).map(|w| n * (w[1] - w[0])).collect()
}

/// `N′D − ND′`, whose sign is `f′`'s (`D > 0`), as one Bernstein row:
/// `None` on an empty row, which no piece holds.
fn slope_row<T: Decide>(num: &[T], den: &[T]) -> Option<Vec<T>> {
    use geom_core::spline::derivative::row_product as product;
    let left = product(&derivative(num), den)?;
    let right = product(num, &derivative(den))?;
    Some(left.iter().zip(&right).map(|(l, r)| *l - *r).collect())
}

/// De Casteljau's split of `row` at the share `s` of its piece: the rows
/// over the two parts.
fn split_row<T: Decide>(row: &[T], s: T) -> (Vec<T>, Vec<T>) {
    let n = row.len();
    let mut work = row.to_vec();
    let mut left = Vec::with_capacity(n);
    let mut right = Vec::with_capacity(n);
    let one_minus = T::one() - s;
    for level in 0..n {
        left.push(work[0]);
        right.push(work[n - 1 - level]);
        for i in 0..n - 1 - level {
            work[i] = work[i] * one_minus + work[i + 1] * s;
        }
    }
    right.reverse();
    (left, right)
}

/// The piece split at the constant share `k`: its two parts, in order.
fn split<T: Decide>(piece: &Piece<T>, k: geom_core::Lit) -> [Piece<T>; 2] {
    let s = T::lit(k);
    let (num_l, num_r) = split_row(&piece.num, s);
    let (den_l, den_r) = split_row(&piece.den, s);
    let halves = piece.carrier.each_ref().map(|r| split_row(r, s));
    let c = at_share(piece, s);
    let (a, b) = piece.shadow;
    let m = a + (b - a) * k.get();
    [
        Piece {
            a: piece.a,
            b: c,
            shadow: (a, m),
            num: num_l,
            den: den_l,
            terms: piece.terms,
            carrier: halves.clone().map(|h| h.0),
            whole: piece.whole.clone(),
        },
        Piece {
            a: c,
            b: piece.b,
            shadow: (m, b),
            num: num_r,
            den: den_r,
            terms: piece.terms,
            carrier: halves.map(|h| h.1),
            whole: piece.whole.clone(),
        },
    ]
}

/// The piece's parameter at the share `s`, as the convex combination
/// `a·(1 − s) + b·s`: at an enclosure scalar each end enters once, so a
/// chain of cuts does not widen the ends it inherits.
fn at_share<T: Decide>(piece: &Piece<T>, s: T) -> T {
    piece.a * (T::one() - s) + piece.b * s
}

/// `f` at the share `s` of the piece, or of its continuation outside
/// `[0, 1]`.
fn value_at<T: Decide>(piece: &Piece<T>, s: T) -> T {
    let at = |row: &[T]| {
        split_row(row, s)
            .0
            .last()
            .copied()
            .unwrap_or_else(|| unreachable!("a piece's row holds its degree's coefficients"))
    };
    at(&piece.num) / at(&piece.den)
}

/// A piece not settled by its readings, cut at the first of [`Shares::cuts`]
/// where `f` is definitely past the band, its parts in walk order.
fn cut<T: Decide>(
    piece: Piece<T>,
    floor: f64,
    read: &impl Fn(T) -> Reading,
) -> Result<[Piece<T>; 2], CompositeRefusal> {
    let (from, to) = piece.shadow;
    let shares = Shares { from, to };
    let Some(cuts) = shares.cuts(shares.length() > floor) else {
        return Err(Unsettled::Floor.into());
    };
    // The ladder over the shares: the first share definitely past the
    // band answers, and which one answers is where the piece is cut. A
    // piece within the band at every share runs along the surface here,
    // or crosses it twice within the band.
    let cut_at = climb(Answering::First, cuts, |cut| {
        match read(value_at(&piece, T::lit(cut.share))) {
            Reading::Past(_) => Rung::Answers(cut.share),
            Reading::Near(Some(diag)) => Rung::kept(diag),
            Reading::Near(None) => Rung::Passes,
        }
    })
    .into_reading();
    match cut_at {
        Ok(Some(k)) => Ok(split(&piece, k)),
        Ok(None) => Err(touch_or_tangency(None, CompositeRefusal::Escalated)),
        Err(diag) => Err(touch_or_tangency(Some(diag), CompositeRefusal::Escalated)),
    }
}

/// **A crossing's bracket, closed on the metred residual** (`geom-core`
/// README, DL5.2): `lo` and `hi`, which the form shows hold one crossing
/// (one monotone piece, or two that meet at a knot with the same sense),
/// are each read one side of the surface's residual at the carrier's
/// point, on opposite sides, and the residual's sign change between them
/// is bisected ([`crate::half_angle::Bisected::closed`]). The residual is
/// the surface's own distance, posed where its root is decided (DESIGN
/// `[simple.conditioned]`): the form's sign change is a search step and
/// is not the bracket. `speed` bounds the carrier's speed over `outer`,
/// the monotone stretch (one piece, or the two at a knot) that holds
/// `[lo, hi]` and no other crossing. With the bracket, its middle: the
/// candidate proposed.
///
/// How the bracket is read is the crossing's pose ([`posed`]):
///
/// - **steep** (`shallow` false): each side proved
///   (`CompositeRead::BracketSide`), the change closed on adjacent
///   scalars ([`Closing::Proved`]);
/// - **shallow** (its place's lever passes the box): each side decided
///   past the band (`CompositeRead::BracketBand`), the ordinary `f64`
///   verdict, and the bracket's ends moved out to where it is
///   ([`Closing::Band`]): about two zero bands over the crossing's sine
///   long, the root's reach. An end of `[lo, hi]` the residual reads
///   within the band, or in its gap, steps outward within `outer`, each
///   step doubling the bracket, until its side is decided past the band
///   (the form and the residual read the band apart by their rounding, so
///   where the form first reads past the band the residual can still read
///   inside it). The piece's slope is posed one-signed across `outer`
///   ([`slope_levers`]), so the bracket holds one meeting.
/// - **joined** (shallow, `joined` naming the end of `[lo, hi]` that is a
///   span end): that end read within the band, its side not decided, and
///   the other decided past it. Band-decided sides cannot show that the
///   end's zero holds the residual's change, so the bracket keeps the
///   span end as its end ([`Closing::Joined`]), and the meeting is the
///   end's by its run where the end rule joins it, read with its bracket
///   (`cross::place`).
///
/// # Errors
///
/// Where an end's side is not read, [`CompositeRefusal::EndInGap`] of the
/// span end a shallow bracket keeps, whatever the other end reads, and
/// [`CompositeRefusal::Escalated`] of any other; and [`Unsettled::Meter`] where the two ends read on one side (the residual
/// parts from the form there by its rounding).
fn closed<T: Decide>(
    net: &NurbsCurve3<T>,
    surface: &Surface<T>,
    band: Band,
    ((lo, hi), outer): ((T, T), (T, T)),
    (speed, shallow, joined): (T, bool, Option<SpanEnd>),
) -> Result<(T, Bracket<T>), CompositeRefusal> {
    let residual = |t: T| crate::implicit_residual(surface, net.eval(t));
    let side = |t: T| {
        if shallow {
            match decide(CompositeRead::BracketBand, Margin::of(residual(t)), band) {
                Ok(Sign::Zero) => Ok(None),
                Ok(s) => Ok(Some(s)),
                Err(diag) => Err(diag),
            }
        } else {
            prove(CompositeRead::BracketSide, Margin::sign_of(residual(t))).map(Some)
        }
    };
    let decided =
        |read: &Result<Option<Sign>, Escalation<CompositeRead>>| matches!(read, Ok(Some(_)));
    let (mut lo, mut hi) = (lo, hi);
    let (mut l, mut r) = (side(lo), side(hi));
    if shallow {
        // Each end not decided past the band steps outward within
        // `outer`, the bracket doubling, a joined end excepted.
        for _ in 0..WIDENINGS {
            let lo_out = !decided(&l)
                && joined != Some(SpanEnd::Start)
                && lo.value_channel() > outer.0.value_channel();
            let hi_out = !decided(&r)
                && joined != Some(SpanEnd::Stop)
                && hi.value_channel() < outer.1.value_channel();
            if !lo_out && !hi_out {
                break;
            }
            let width = hi - lo;
            if lo_out {
                lo = (lo - width).max(outer.0);
                l = side(lo);
            }
            if hi_out {
                hi = (hi + width).min(outer.1);
                r = side(hi);
            }
        }
    }
    let row = if shallow {
        CompositeRead::BracketBand.erased()
    } else {
        CompositeRead::BracketSide.erased()
    };
    // The sign at `lo`, and the end a joined bracket keeps.
    let (start, kept) = match (&l, &r) {
        (Ok(Some(a @ Sign::Positive)), Ok(Some(Sign::Negative)))
        | (Ok(Some(a @ Sign::Negative)), Ok(Some(Sign::Positive))) => (*a, None),
        // The span end within the band, the other end decided.
        (Ok(None), Ok(Some(b @ (Sign::Positive | Sign::Negative))))
            if joined == Some(SpanEnd::Start) =>
        {
            (b.flip(), Some(true))
        }
        (Ok(Some(a @ (Sign::Positive | Sign::Negative))), Ok(None))
            if joined == Some(SpanEnd::Stop) =>
        {
            (*a, Some(false))
        }
        (Err(diag), _) if shallow && joined == Some(SpanEnd::Start) => {
            return Err(CompositeRefusal::EndInGap(SpanEnd::Start, diag.erased()));
        }
        (_, Err(diag)) if shallow && joined == Some(SpanEnd::Stop) => {
            return Err(CompositeRefusal::EndInGap(SpanEnd::Stop, diag.erased()));
        }
        (Err(diag), _) | (_, Err(diag)) => return Err(CompositeRefusal::Escalated(diag.erased())),
        _ => return Err(Unsettled::Meter { row }.into()),
    };
    let read = |t: T| match side(t) {
        // A side within the band is no side: the bracket's ends move
        // out to where one is decided.
        Ok(None) | Err(_) if shallow => Side::Unproved,
        Ok(None) => Side::Zero,
        Ok(Some(s)) => Side::of(Ok(s), start),
        Err(diag) => Side::of(Err(diag.erased()), start),
    };
    let bisected = Bisected::closed(&read, (lo, hi), crate::half_angle::x3::ends(4, Ends::Closed, Ends::Near), speed);
    let (a, b) = bisected.ends();
    let closing = match kept {
        // The bracket kept the span end where no point beside it read
        // decided: its other ends are decided past the band.
        Some(true) if a.value_channel() == lo.value_channel() => Closing::Joined { at_start: true },
        Some(false) if b.value_channel() == hi.value_channel() => {
            Closing::Joined { at_start: false }
        }
        _ if shallow => Closing::Band,
        _ => Closing::Proved,
    };
    // A joined bracket's middle reads between the band's zero and its
    // escalation: its candidate is a point the residual reads ON, halved
    // from the decided end toward the span end, which reads ON.
    let t = match closing {
        Closing::Joined { at_start } => {
            let on = |t: T| {
                matches!(
                    decide(CompositeRead::RootOn, Margin::of(residual(t)), band),
                    Ok(Sign::Zero)
                )
            };
            let (mut kept, mut far) = if at_start { (a, b) } else { (b, a) };
            for _ in 0..BISECTIONS {
                let m = geom_core::mid_param(kept, far);
                if on(m) {
                    kept = m;
                    break;
                }
                far = m;
            }
            kept
        }
        _ => geom_core::mid_param(a, b),
    };
    Ok((t, Bracket::Crossing(bisected, closing)))
}

/// **How a crossing's bracket was read** ([`closed`]), so the storing
/// door reads its ends again the same way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Closing {
    /// Each end's side proved; at `f64` two adjacent scalars.
    Proved,
    /// Each end's side decided past the band.
    Band,
    /// One end a span end read within the band, at the start or the
    /// stop, and the other decided past it: the crossing's change lies
    /// in the bracket or at the end, which band-decided sides do not
    /// tell apart.
    Joined {
        /// Whether the span end is the bracket's start.
        at_start: bool,
    },
}

/// How a bracket was read holds no number.
impl geom_core::scalar_map::HoldsNoScalar for Closing {}

/// **The run's admission read as a length** (`geom-core` README, "Float
/// rounding", the re-posing paragraph): a quotient's lever is posed,
/// and what it decides is read as real numbers (DESIGN
/// `[simple.conditioned]`), where the lever is within the session box.
/// The box stands for the run's rounding reach `R`, which every admitted
/// run has at least the box of; `R` replaces the box here once a `Tol`
/// reaches the walk. The one comparison the walk's poses read: a
/// crossing's place ([`root_lever`]) and its slope's verdict
/// ([`slope_levers`]).
fn posed<T: crate::ScalarLanes>(lever: T) -> bool {
    let room = T::lit(geom_core::lit!(geom_core::tolerance::SESSION_BOX_EXTENT)) - lever;
    matches!(
        prove(CompositeRead::Posed, Margin::sign_of(room)),
        Ok(Sign::Positive | Sign::Zero)
    )
}

/// **The length `L` a crossing's lever is read over**, from above: the
/// largest magnitude the residual's chain carries, per coordinate, as
/// the session box bounds a point (each coordinate within it) and as
/// rounding falls on each coordinate. The chain carries the carrier's
/// world coordinate `Pᵢ`, the chart frame's `origin` `Oᵢ`, and their
/// difference `Pᵢ − Oᵢ`, at whose size every later product of the form
/// rounds; each operation rounds at its operands' size and its own, never
/// their sum. So `Lᵢ = max(|loᵢ|, |hiᵢ|, |Oᵢ|, |loᵢ − Oᵢ|, |hiᵢ − Oᵢ|)`,
/// `[lo, hi]` the span's cover over `[t0, t1]` as a world box
/// ([`geom::Curve3::cover_over`], [`geom::cover::Cover::box_in`]): the
/// difference is largest at a corner of the box. The form's own
/// constants are terms of their own size: the radius on a cylinder or a
/// sphere, the larger of the two radii on a torus (`meters`, the
/// chart's). `L` is the largest of these. A carrier with no cover has no
/// bound: infinite, and it is read past the box.
pub(super) fn lever_length<T: Decide>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    origin: Point3<T>,
    meters: Meters<T>,
) -> T {
    let Ok(covered) = carrier.cover_over(geom::cover::ParamWindow::new(t0, t1)) else {
        return T::lit(geom_core::lit!(f64::INFINITY));
    };
    let (least, most) = covered.box_in(&geom::cover::BoxAxes::World);
    let coordinate = |lo: T, hi: T, o: T| {
        lo.abs()
            .max(hi.abs())
            .max(o.abs())
            .max((lo - o).abs())
            .max((hi - o).abs())
    };
    let written = coordinate(least.x, most.x, origin.x)
        .max(coordinate(least.y, most.y, origin.y))
        .max(coordinate(least.z, most.z, origin.z));
    let constants = match meters {
        Meters::Plane => T::zero(),
        Meters::Cylinder { radius }
        | Meters::Sphere { radius }
        | Meters::Cone { radius, .. }
        | Meters::Elliptic { round: radius, .. } => radius.abs(),
        Meters::Spheroid {
            equatorial: one,
            polar: other,
        }
        | Meters::Torus {
            major: one,
            minor: other,
        }
        | Meters::Spindle {
            major: one,
            minor: other,
        } => one.abs().max(other.abs()),
    };
    written.max(constants)
}

/// **A crossing's place's lever, per metre of `L`** ([`lever_length`]):
/// the reciprocal of a lower bound on the crossing's sine over the part
/// of its monotone `piece` within the band ([`within_the_band`]), `left`
/// the piece's side at its start. A point that reads ON has
/// `|f| ≤ zero · divisor`, `f` grows at `slope` or faster (the least
/// coefficient of the slope row over the square of the greatest of the
/// denominator's), and the carrier is at most `speed` fast: so the
/// distance grows at least `slope ÷ (divisor · most² · speed)` per metre
/// of arc, the sine's lower bound. `L` times this is the quotient's
/// lever the re-posing paragraph reads.
///
/// # Errors
///
/// [`Unsettled::Reach`] where the carrier's speed over the part has no
/// bound.
fn root_lever<T: Decide>(
    piece: &Piece<T>,
    left: Sign,
    meters: Meters<T>,
    read: &impl Fn(T) -> Reading,
) -> Result<T, CompositeRefusal> {
    let held = within_the_band(piece, left, read);
    let speed = sup_speed(&held).ok_or(Unsettled::Reach)?;
    let Some(slope) = slope_row(&held.num, &held.den).filter(|row| one_signed(row).is_some())
    else {
        return Ok(T::lit(geom_core::lit!(f64::INFINITY)));
    };
    let least = slope.iter().map(|v| v.abs()).fold(slope[0].abs(), T::min);
    let most = held.den.iter().map(|v| v.abs()).fold(T::zero(), T::max);
    let length = speed * (held.b - held.a).abs();
    Ok(piece_divisor(meters, &held) * most.powi(2) * length / least)
}

/// **The slope verdict's lever** ([`one_signed`]), as a length: the
/// magnitude the slope row's rounding scales with over the slope's least
/// coefficient, read against the run's admission (the posed reading's
/// rounding budget, `geom_core::tolerance::ADMISSION_FLOOR` per metre of
/// the box's diagonal, read at the box). The slope row `N′D − ND′` is
/// formed from the numerator's rows, whose coefficients each stand within
/// a few units of rounding of the terms they are summed from
/// (`PieceRows::terms`, `M`); the derivative's `n·(c[i+1] − c[i])`
/// carries that `2n` times, and the product with `D` by `D`'s greatest
/// coefficient. So the row's rounding scales with `2n · M · max|D|`, and
/// the verdict is read only where the budget's units of it stay under
/// the slope's least coefficient `m`: the lever
/// `(ADMISSION_FLOOR ÷ diagonal) · box · 2n · M · max|D| ÷ m` within the
/// box ([`posed`]). The lever does not read ε: no band enters a sign.
///
/// The second is the same lever over the row's **greatest** coefficient:
/// within the box, the row's rounding leaves that one its sign, and a cut
/// parts it from the ones it swamps.
fn slope_levers<T: Decide>(piece: &Piece<T>, slope: &[T]) -> [T; 2] {
    let first = slope[0].abs();
    let least = slope.iter().map(|v| v.abs()).fold(first, T::min);
    let greatest = slope.iter().map(|v| v.abs()).fold(first, T::max);
    let most = piece.den.iter().map(|v| v.abs()).fold(T::zero(), T::max);
    let n = T::integer(piece.num.len().saturating_sub(1));
    let rounding = budget_at_the_box::<T>() * T::integer(2_usize) * n * piece.terms * most;
    [rounding / least, rounding / greatest]
}

/// **The posed reading's rounding budget on a number of the box's size**:
/// `geom_core::tolerance::ADMISSION_FLOOR` per metre of the box's
/// diagonal, read at the box. A lever in this unit stands within the box
/// exactly where the budget of what it multiplies stays under what it
/// divides by.
fn budget_at_the_box<T: Decide>() -> T {
    T::lit(geom_core::lit!(
        geom_core::tolerance::ADMISSION_FLOOR / geom_core::tolerance::SESSION_BOX_DIAGONAL
            * geom_core::tolerance::SESSION_BOX_EXTENT
    ))
}

/// **A continuation's side's lever**, as a length: the length `L` the
/// walk's numbers round at ([`lever_length`]) times the `growth` of that
/// rounding on the continuation ([`outward`]), over the distance `metres`
/// the side is read at. The side is read only where the budget of the
/// grown rounding stays under that distance: `(ADMISSION_FLOOR ÷
/// diagonal) · box · L · growth ÷ |metres|` within the box ([`posed`],
/// [`budget_at_the_box`]). As the slope's
/// ([`slope_levers`]), it does not read ε.
fn continued_lever<T: Decide>(length: T, growth: T, metres: T) -> T {
    budget_at_the_box::<T>() * length * growth / metres.abs()
}

/// **The part of a monotone piece that holds every point of it within
/// the band**, `left` the piece's side at its start: halved while `f` at
/// the halving reads past the band ([`Reading::Past`]), the half that
/// holds the sign change kept.
fn within_the_band<T: Decide>(
    piece: &Piece<T>,
    left: Sign,
    read: &impl Fn(T) -> Reading,
) -> Piece<T> {
    let (held, _) = Wanting::reading(
        "a halving not shown past the band ends the search on the part it halves, \
         which holds the band's",
        || {
            halved(piece, |p| match read(value_at(p, T::lit(HALF))) {
                Reading::Past(s) if s == left => Keep::Right,
                Reading::Past(_) => Keep::Left,
                Reading::Near(_) => Keep::Neither,
            })
        },
    );
    held
}

/// [`divisor`] over a piece's own box: its carrier's control ratios,
/// which hold every point of it.
fn piece_divisor<T: Decide>(meters: Meters<T>, piece: &Piece<T>) -> T {
    let [x, y, z, w] = &piece.carrier;
    divisor(
        meters,
        (0..w.len()).map(|i| [x[i] / w[i], y[i] / w[i], z[i] / w[i]]),
    )
}

/// **The bracket the ring composite's walk proved holds a meeting**: a
/// crossing's [`Bisected`] bracket ([`closed`]), or a span end the walk
/// reads as the meeting, whose parameter is the model's own. An end is
/// its own case and not a bracket of one parameter because it holds no
/// sign change for the door to read again.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) enum Bracket<T> {
    /// A crossing's bracket about the residual's sign change, and how its
    /// ends were read.
    Crossing(Bisected<T>, Closing),
    /// A span end, the meeting. Its bracket is the end alone
    /// (no [`Self::length`], as the span's end rule and the storing door
    /// read it).
    End {
        /// The end's parameter.
        at: T,
        /// The parameters from the end into the span the meeting stands
        /// for, ascending: past them the span is clear of it.
        run: (T, T),
        /// An upper bound on the carrier's length from the end over which
        /// the crossing could stand, inward and past the end
        /// ([`Self::reach`]).
        arc: T,
        /// Whether the carrier turns back from the surface there
        /// ([`turned_end`]), and does not cross it.
        touch: bool,
    },
    /// A touch: the carrier turns back from the surface here
    /// ([`touch`]).
    Touch {
        /// The parameters the turn was closed on, ascending.
        ends: (T, T),
        /// An upper bound on the carrier's length between them.
        length: T,
        /// The parameters that hold every point of the span within the
        /// band about it, ascending.
        run: (T, T),
    },
}

impl<T: geom_core::Real> Bracket<T> {
    /// The parameters that hold every candidate, ascending.
    pub(crate) fn ends(&self) -> (T, T) {
        match self {
            Self::Crossing(bisected, _) => bisected.ends(),
            Self::End { at, .. } => (*at, *at),
            Self::Touch { ends, .. } => *ends,
        }
    }

    /// An upper bound on the carrier's length between them; `None` for an
    /// end, one parameter with no other candidate.
    pub(crate) fn length(&self) -> Option<T> {
        match self {
            Self::Crossing(bisected, _) => Some(bisected.length()),
            Self::End { .. } => None,
            Self::Touch { length, .. } => Some(*length),
        }
    }

    /// How far along the carrier the crossing could stand from the
    /// bracket's parameter: its length, or an end's arc.
    pub(crate) fn reach(&self) -> T {
        match self {
            Self::Crossing(bisected, _) => bisected.length(),
            Self::End { arc, .. } => *arc,
            Self::Touch { length, .. } => *length,
        }
    }

    /// A crossing's bracket a row states, as the walk would have closed
    /// it on a carrier of top speed `speed_hi`.
    #[cfg(test)]
    pub(crate) const fn stated(lo: T, hi: T, speed_hi: T) -> Self {
        Self::Crossing(Bisected::stated(lo, hi, speed_hi), Closing::Proved)
    }
}

/// Which half of a piece a halving keeps, or neither (the halving ends
/// there) ([`halved`]).
enum Keep {
    Left,
    Right,
    Neither,
}

/// **The one halving loop**: `piece` cut at its middle, and the half
/// `keep` names kept, until `keep` names neither or the shadow closes on
/// adjacent `f64`s, at most [`BISECTIONS`] times. A near end's stretch ([`stretched`]) and
/// the part of a monotone piece within the band ([`within_the_band`])
/// each say what a halving keeps; the loop is theirs alike.
fn halved<T: Decide>(piece: &Piece<T>, keep: impl Fn(&Piece<T>) -> Keep) -> Piece<T> {
    let mut piece = piece.clone();
    for _ in 0..BISECTIONS {
        let (a, b) = piece.shadow;
        let m = geom::bracket_mid((a, b));
        if !(a < m && m < b) {
            break;
        }
        let kept = keep(&piece);
        let [l, r] = split(&piece, HALF);
        piece = match kept {
            Keep::Left => l,
            Keep::Right => r,
            Keep::Neither => break,
        };
    }
    piece
}

/// **An end's meeting with the window and the arc it stands for**
/// ([`Meeting::End`]), both read off one run: `window`, from the end into
/// the span, holding every crossing the end stands for there, and the
/// arc, the carrier's length over that window at the `stretch`'s top speed
/// joined with `outward`, how far past the end along the carrier the
/// crossing can stand. The one site an end meeting is made with an arc,
/// so its window and its reach cannot part.
///
/// # Errors
///
/// [`Unsettled::Reach`] where the stretch's speed has no bound.
fn end_meeting<T: Decide>(
    stretch: &EndRun<'_, T>,
    window: (T, T),
    outward: T,
) -> Result<Meeting<T>, CompositeRefusal> {
    let (end, speed) = (stretch.end(), stretch.speed()?);
    let inward = speed * (window.1 - window.0).abs();
    Ok(Meeting::End(
        (stretch.which(), end),
        window,
        inward + outward,
        false,
    ))
}

/// Whether a steep bracket was refused for its ends' proved sides
/// ([`closed`]): both on one side, or one of no proved sign.
fn side_unshown(refusal: &CompositeRefusal) -> bool {
    let row = CompositeRead::BracketSide.erased();
    match refusal {
        CompositeRefusal::Unsettled(Unsettled::Meter { row: read }) => *read == row,
        CompositeRefusal::Escalated(diag) => diag.predicate == row,
        _ => false,
    }
}

/// **A span end within the band**, read on the monotone `stretch` that
/// starts (`at_start`) or ends at it, its far end past the band on the
/// side `far` (the module docs). A stretch that passes knots is read as one
/// piece is: the arm's `piece` is the whole of it.
fn near_end<T: Decide>(
    stretch: &EndRun<'_, T>,
    far: Sign,
    (off, read): (
        &impl Fn(T) -> (Point3<T>, Margin<T>),
        &impl Fn(T) -> Reading,
    ),
    (net, surface): (&NurbsCurve3<T>, &Surface<T>),
    (band, shallow, past): (
        Band,
        &impl Fn(Sign, &Piece<T>) -> Result<bool, CompositeRefusal>,
        &impl Fn(T, &Piece<T>, T) -> Option<Sign>,
    ),
) -> Result<Meeting<T>, CompositeRefusal> {
    let (end, at_start) = (stretch.end(), stretch.at_start);
    let run = || stretch.within(read);
    match prove(
        CompositeRead::Side,
        Margin::sign_of(end_value(stretch.outer(), at_start)),
    ) {
        Ok(s @ (Sign::Positive | Sign::Negative)) if s != far => {
            let speed = stretch.speed()?;
            let shallow = stretch.shallow(if at_start { s } else { far }, shallow)?;
            let whole = stretch.whole();
            let (t, bracket) = match closed(
                net,
                surface,
                band,
                (whole, whole),
                (speed, shallow, Some(stretch.which())),
            ) {
                Ok(closed) => closed,
                // Steep, the residual at the end, within the band, proved
                // the far side's sign: the piece holds none of the
                // residual's change apart from the end, and `f`'s parts
                // from it by rounding alone. The crossing is the end's own,
                // where the end reads ON, and may stand anywhere on the run
                // from the end over which `f` reads within the band
                // ([`near_run`]); an end read off is no meeting. A residual
                // there of no proved sign says no more: `f`'s own signs
                // hold the crossing to the run either way.
                Err(refusal) if side_unshown(&refusal) => {
                    // Reached, at any scalar, by a steep crossing within the
                    // band of the piece's end whose residual at the end
                    // itself rounds to the far side's sign (above), and at
                    // an enclosure by one whose residual there straddles
                    // zero.
                    return past_the_end(stretch, far, (off, &run), (band, past));
                }
                // Shallow, both ends decided past the band on one side: no
                // change of the residual, no meeting. Anything else is the
                // piece's window: band-decided sides cannot show that the
                // end's own zero holds a change (a joined bracket is
                // `closed`'s answer where they show one beside it).
                Err(refusal @ CompositeRefusal::Unsettled(Unsettled::Meter { row }))
                    if row == CompositeRead::BracketBand.erased() =>
                {
                    return match decide(CompositeRead::RootOn, off(end).1, band) {
                        Ok(Sign::Positive | Sign::Negative) => Ok(Meeting::Past),
                        _ => Err(refusal),
                    };
                }
                Err(refusal) => return Err(refusal),
            };
            // A crossing bracketed within the band's zero of the end, by
            // its arc, where the end's own point reads ON, is the end's
            // meeting: read of the end, whichever parameter of the bracket
            // stands for the crossing.
            let (lo, hi) = bracket.ends();
            let reach_to_end = if at_start { hi - end } else { end - lo };
            // Each reading answers only where it is decided zero. One past
            // the band, or in its gap, is not propagated: this arm only
            // adds the end's answer, and without it the crossing is
            // located like any other below and placed against the end
            // for every candidate within its reach (`cross::place`),
            // which is where a reading of the end in the gap refuses.
            let is_zero = |read: Result<Sign, Indeterminate>| match read {
                Ok(Sign::Zero) => true,
                Ok(Sign::Positive | Sign::Negative) | Err(_) => false,
            };
            if is_zero(decide(CompositeRead::RootOn, off(end).1, band).map_err(Escalation::erased))
                && is_zero(
                    decide(
                        CompositeRead::EndStretch,
                        Margin::of(reach_to_end * speed),
                        band,
                    )
                    .map_err(Escalation::erased),
                )
            {
                // The bracket is closed on the surface's residual, the run
                // on the form's rows: the end's run holds both. The bracket
                // holds the sign change inward, so nothing stands past.
                let (a, b) = run();
                return end_meeting(stretch, (a.min(lo), b.max(hi)), T::zero());
            }
            Ok(Meeting::Crossing(t, bracket))
        }
        // The end is `f`'s root, so nothing stands past it. At `f64` the
        // zero may be rounding, which a shallow crossing's sine carries
        // along the curve (DL5.2), so the meeting stands for its run.
        Ok(Sign::Zero) => end_meeting(stretch, run(), T::zero()),
        Ok(_) => past_the_end(stretch, far, (off, &run), (band, past)),
        Err(_) => {
            let proved =
                |v: T| matches!(prove(CompositeRead::Side, Margin::sign_of(v)), Ok(s) if s == far);
            let until = stretch.until(proved);
            let window = if at_start { (end, until) } else { (until, end) };
            match decide(
                CompositeRead::EndStretch,
                Margin::norm3(net.eval(until) - net.eval(end)),
                band,
            ) {
                // The stretch the chord was read over: every crossing of
                // the piece lies on it, `f` proved on the far side past it,
                // and a straddling member's root may stand past the end,
                // so the arc covers outward too.
                // Reached where the end's sign is not proved, which
                // `prove` leaves only where an enclosure straddles zero: an
                // `Interval` piece within the band of its end over a
                // stretch the band's zero long.
                Ok(Sign::Zero) => end_or_window(stretch, window, stretch.outward(far, past)),
                Ok(_) => Ok(Meeting::Stretch(window, Unsettled::Tangency.into())),
                // A stretch is no band's reach about one root: its meeting
                // may lie anywhere on it, a meeting in band.
                Err(diag) => Ok(Meeting::Stretch(
                    window,
                    CompositeRefusal::Escalated(diag.erased()),
                )),
            }
        }
    }
}

/// The doublings [`outward`] takes to its longest continuation, the
/// piece's whole width, from its shortest, and the halvings that then
/// bring its reach in: a bound needs no closer a stop.
// work-bound: unspendable — every start is tried until one reads across, and every halving runs: how near a stop bounds the reach turns on it
const DOUBLINGS: u32 = 20;

/// The halving's share.
const HALF: geom_core::Lit = geom_core::lit!(0.5);

/// The doublings [`Turn::beyond`] takes to the piece's whole width, from a
/// continuation short enough to keep the piece's bend and long enough that
/// its rows read one.
// work-bound: cap — no continuation keeps the bend, and the end is left a window (`Unsettled::Tangency`)
const CONTINUED: u32 = 8;

/// **A near end whose `f` is on the side `far` of the piece's far end**:
/// the piece holds no crossing (`f` is monotone over it and one-signed),
/// so the end's meeting, if there is one, is where the surface comes
/// within the band at the end. Where the end stands against the crossing
/// is asked of the model (DL5.2, `crates/geom-core/README.md`): whether
/// the end's point lies within the band of the surface
/// (`CompositeRead::RootOn`).
///
/// - Decided definitely off: no meeting of the span, the piece being
///   one-signed and the end past the band.
/// - In the band's gap: a window over the end's run, the end's own
///   reading undecided.
/// - Within the band's zero: the end and the crossing are one meeting,
///   the end's ([`end_meeting`]). Its window is the end's run
///   ([`end_run`]), which holds the crossing the form's rounding may have
///   moved inside the span, the piece being monotone, so one root at
///   most. Its arc covers the run inward and, past the end, the crossing
///   by [`outward`]'s bound; where that has none, the end is a window
///   over its run ([`end_or_window`]).
fn past_the_end<T: Decide>(
    stretch: &EndRun<'_, T>,
    far: Sign,
    (off, run): (&impl Fn(T) -> (Point3<T>, Margin<T>), &impl Fn() -> (T, T)),
    (band, past): (Band, &impl Fn(T, &Piece<T>, T) -> Option<Sign>),
) -> Result<Meeting<T>, CompositeRefusal> {
    match decide(CompositeRead::RootOn, off(stretch.end()).1, band) {
        Ok(Sign::Positive | Sign::Negative) => return Ok(Meeting::Past),
        Ok(Sign::Zero) => {}
        Err(diag) => {
            let in_gap = CompositeRefusal::EndInGap(stretch.which(), diag.erased());
            return Ok(Meeting::Stretch(run(), in_gap));
        }
    }
    end_or_window(stretch, run(), stretch.outward(far, past))
}

/// [`end_meeting`] where the crossing's reach past the end is bounded
/// ([`outward`]); else no arc is known to hold it, and the end is a
/// window over its run, a tangency.
///
/// # Errors
///
/// [`end_meeting`]'s.
fn end_or_window<T: Decide>(
    stretch: &EndRun<'_, T>,
    run: (T, T),
    outward: Option<T>,
) -> Result<Meeting<T>, CompositeRefusal> {
    match outward {
        Some(reach) => end_meeting(stretch, run, reach),
        None => Ok(Meeting::Stretch(run, Unsettled::Tangency.into())),
    }
}

/// **An upper bound on the length past an end to where the end piece's
/// own polynomial crosses zero**, the piece's far end on the side `far`.
/// The polynomial is continued past the end ([`continued`]); at a knot
/// that is not the carrier's next piece, which holds no point of the span.
///
/// Where the continuation's weight row is positive it is continuous, so a
/// point of it on the other side has a crossing between it and the piece's
/// far end: on the continuation, or on the end's run. `past` reads the
/// point's side, the model's and not its rounded value's. A row of degree
/// `n` read `x` widths past its end is a combination of its coefficients
/// whose shares sum to `(1 + 2x)ⁿ` in magnitude, so it carries that many
/// times a piece's rounding: the growth `past` is handed.
///
/// The nearest such point is taken: continuations are doubled up to the
/// piece's width until one's far end reads there, and the reach is then
/// halved while it still does. The length is that reach times the
/// continuation's top speed ([`sup_speed`]). `None` where none reads: the
/// crossing stands further out than is shown, or there is none.
fn outward<T: Decide>(
    piece: &Piece<T>,
    at_start: bool,
    far: Sign,
    past: &impl Fn(T, &Piece<T>, T) -> Option<Sign>,
) -> Option<T> {
    let width = (piece.b - piece.a).abs();
    let half = T::lit(HALF);
    let value = |x: T| value_at(piece, if at_start { -x } else { T::one() + x });
    let across = |side: Option<Sign>| side.is_some_and(|side| side != far);
    let crossed = |beyond: &Piece<T>, x: T| {
        let growth = (T::one() + x + x).powi(piece.num.len().saturating_sub(1) as i32);
        across(past(value(x), beyond, growth))
    };
    (0..=DOUBLINGS).rev().find_map(|k| {
        let whole = half.powi(k as i32);
        // The computed side first: no continuation is formed for one that
        // is not across.
        if !across(prove(CompositeRead::Side, Margin::sign_of(value(whole))).ok()) {
            return None;
        }
        let beyond = continued(piece, at_start, whole);
        let speed = sup_speed(&beyond).filter(|_| crossed(&beyond, whole))?;
        let (mut near, mut out) = (T::zero(), whole);
        for _ in 0..DOUBLINGS {
            let mid = (near + out) * half;
            if crossed(&beyond, mid) {
                out = mid;
            } else {
                near = mid;
            }
        }
        Some(out * width * speed)
    })
}

/// **An upper bound on the length past an end inside a knot span to a
/// crossing**, as [`outward`]'s and read on the carrier itself: past such
/// an end the carrier goes on along the rest of its `span`. The nearest
/// point of the rest, in doublings out from the end, that reads on the
/// other side than `far` has a crossing between it and the stretch's far
/// end, one at the end or past it. `None` where none reads.
fn outward_on_span<T: Decide>(
    span: &Piece<T>,
    (end, at_start): (T, bool),
    far: Sign,
    past: &impl Fn(T, &Piece<T>, T) -> Option<Sign>,
) -> Option<T> {
    let share = (end - span.a) / (span.b - span.a);
    let shares = if at_start {
        (T::zero(), share)
    } else {
        (share, T::one())
    };
    // The shares' ends are the span's own, or the end's.
    let whole = |s: T| span.a * (T::one() - s) + span.b * s;
    let ends = (whole(shares.0), whole(shares.1));
    // No rest where the end is the span's own.
    let (from, to) = (ends.0.value_channel(), ends.1.value_channel());
    if from.partial_cmp(&to) != Some(core::cmp::Ordering::Less) {
        return None;
    }
    let part = |row: &[T]| {
        if at_start {
            split_row(row, share).0
        } else {
            split_row(row, share).1
        }
    };
    let rest = Piece {
        a: ends.0,
        b: ends.1,
        shadow: (ends.0.value_channel(), ends.1.value_channel()),
        num: part(&span.num),
        den: part(&span.den),
        terms: span.terms,
        carrier: span.carrier.each_ref().map(|r| part(r)),
        whole: None,
    };
    let length = sup_speed(span)? * (rest.b - rest.a);
    let half = T::lit(HALF);
    (0..=BISECTIONS).rev().find_map(|k| {
        let out = half.powi(k as i32);
        let value = value_at(&rest, if at_start { T::one() - out } else { out });
        past(value, &rest, T::one())
            .filter(|side| *side != far)
            .map(|_| out * length)
    })
}

/// **The piece's polynomial continued past its start (`at_start`) or its
/// end** by the share `k` of its width: every row over
/// `[a − k·(b − a), a]` or `[b, b + k·(b − a)]`, by de Casteljau's split
/// at a share outside `[0, 1]`, which the polynomial identity holds at
/// every share.
fn continued<T: Decide>(piece: &Piece<T>, at_start: bool, kk: T) -> Piece<T> {
    let (sa, sb) = piece.shadow;
    let w = sb - sa;
    let width = piece.b - piece.a;
    let k = kk.value_channel();
    let rows = |row: &[T]| -> Vec<T> {
        if at_start {
            // Over `[a − k·w, b]`, then its part before `a`.
            let (_, right) = split_row(row, -kk);
            let share = kk / (T::one() + kk);
            split_row(&right, share).0
        } else {
            // Over `[a, b + k·w]`, then its part past `b`.
            let (left, _) = split_row(row, T::one() + kk);
            let share = T::one() / (T::one() + kk);
            split_row(&left, share).1
        }
    };
    let (a, b, shadow) = if at_start {
        (piece.a - width * kk, piece.a, (sa - w * k, sa))
    } else {
        (piece.b, piece.b + width * kk, (sb, sb + w * k))
    };
    Piece {
        a,
        b,
        shadow,
        num: rows(&piece.num),
        den: rows(&piece.den),
        terms: piece.terms,
        carrier: piece.carrier.each_ref().map(|r| rows(r)),
        whole: None,
    }
}

/// **An upper bound on the carrier's speed over the piece**, per unit of
/// its parameter: with `C = P/w`, `C′ = (P′w − Pw′)/w²`, each numerator
/// row's coefficient hull bounds its coordinate (the convex-hull
/// property), and the least weight coefficient bounds `w` from below
/// (`w` lies in the hull of its own coefficients). Over the piece's own
/// unit share, divided by the piece's width. `None` where a weight
/// coefficient is not proved positive.
fn sup_speed<T: Decide>(piece: &Piece<T>) -> Option<T> {
    use geom_core::spline::derivative::row_product as product;
    let w = &piece.carrier[3];
    if !positive(w) {
        return None;
    }
    let dw = derivative(w);
    let mut sum = T::zero();
    for coordinate in &piece.carrier[..3] {
        let left = product(&derivative(coordinate), w)?;
        let right = product(coordinate, &dw)?;
        let most = left
            .iter()
            .zip(&right)
            .map(|(l, r)| (*l - *r).abs())
            .fold(T::zero(), T::max);
        sum = sum + most.powi(2);
    }
    let least = w.iter().copied().fold(w[0], T::min);
    Some(sum.sqrt() / least.powi(2) / (piece.b - piece.a).abs())
}

/// Whether every weight of `row`, a piece's, is above zero for every value
/// it stands for ([`geom_core::SpanLocate::structure_positive`]). It decides nothing:
/// the carrier's own weights were certified positive where it was built
/// ([`geom_core::spline::Weights`]), and a piece's are blends of them. What
/// can still answer `false` is an enclosure that the cuts widened.
fn positive<T: Decide>(row: &[T]) -> bool {
    !row.is_empty() && row.iter().all(|w| w.structure_positive())
}

/// **How far a near end's stretch runs** along the monotone `piece`
/// that starts (`at_start`) or ends at it: the parameter, found by
/// halving, past which `f` is proved on its far side (`proved`). `f` is
/// monotone over the piece, so every meeting of it lies on the stretch.
fn stretched<T: Decide>(piece: &Piece<T>, at_start: bool, proved: impl Fn(T) -> bool) -> T {
    let run = halved(piece, |p| {
        if proved(value_at(p, T::lit(HALF))) == at_start {
            Keep::Left
        } else {
            Keep::Right
        }
    });
    if at_start { run.b } else { run.a }
}

/// **A monotone piece's run within the band at its start (`at_start`) or
/// its end**, whose other end reads past the band: the parameter, found
/// by halving ([`stretched`]), from which on towards that other end `f` is
/// decided past the band. `f` is monotone over the piece, so every point
/// of it within the band, and every meeting, lies on the run.
fn near_run<T: Decide>(piece: &Piece<T>, at_start: bool, read: &impl Fn(T) -> Reading) -> T {
    let (until, _) = Wanting::reading(
        "a halving not shown past the band leaves the run the longer half",
        || stretched(piece, at_start, |v| matches!(read(v), Reading::Past(_))),
    );
    until
}

/// **A span end's run** on the stretch whose `piece` leaves the band
/// ([`EndRun`]): from the `end` to where `f` is decided past the band
/// ([`near_run`]), ascending. Every crossing inside the span the end's
/// reading stands for or refuses lies on it, so it is the window of
/// every such refusal. It is about K÷sine bands long, and never within
/// the band of the end: `f` passes the band's escalation on it.
fn end_run<T: Decide>(
    piece: &Piece<T>,
    (end, at_start): (T, bool),
    read: &impl Fn(T) -> Reading,
) -> (T, T) {
    if POINT_WINDOW {
        return (end, end);
    }
    let until = near_run(piece, at_start, read);
    if at_start { (end, until) } else { (until, end) }
}

/// The mutant that reads an end's run as the end alone, named at compile
/// time (`COMPOSITE_END_WINDOW_MUTANT`; `option_env!` because
/// `scripts/gates/no-ambient-env.sh` forbids a runtime read). Its rows
/// are `end_window_rows` here and topo's `splitting::classify`
/// `end_window_rows`.
const POINT_WINDOW: bool = option_env!("COMPOSITE_END_WINDOW_MUTANT").is_some();

/// **The meetings found, each read**: against the creases (where the
/// carrier has no tangent), then ON the surface. A crossing must read
/// ON; an end reads ON (a root at the end), off (no meeting), or in the
/// band's gap (a window over the end's run). A crossing or a touch that
/// does not read is a window over its bracket, which holds it. Each root is the
/// walk's proposal, with its bracket (an end's is the end itself); they
/// are placed against the span's ends and each other by the table
/// ([`Walked`]'s reader).
fn settle<T: Decide>(
    net: &NurbsCurve3<T>,
    (s0, s1): (f64, f64),
    band: Band,
    meetings: Vec<Meeting<T>>,
    off: &impl Fn(T) -> (Point3<T>, Margin<T>),
) -> Walked<T> {
    let creases: Vec<Point3<T>> = net
        .knot_values()
        .crease_values()
        .into_iter()
        .filter(|u| {
            let v = u.value_channel();
            s0 < v && v < s1
        })
        .map(|u| net.eval(u))
        .collect();
    let mut walked = Walked::searched();
    'meetings: for meeting in meetings {
        // A crossing with its bracket, or a span end, the model's own
        // parameter, refused over its bracket or the end's run; a touch,
        // proposed where it reads on, and refused over the run that holds
        // it at a crease or by its own reading.
        let (t, held, proposal) = match meeting {
            Meeting::Crossing(t, bracket) => (t, bracket.ends(), Ok((bracket, None))),
            Meeting::End((end, at), run, arc, touch) => (
                at,
                run,
                Ok((
                    Bracket::End {
                        at,
                        run,
                        arc,
                        touch,
                    },
                    Some(end),
                )),
            ),
            Meeting::Touch(t, run, touch) => (t, run, touch.map(|bracket| (bracket, None))),
            Meeting::Stretch(window, refusal) => {
                walked.push_window((window, refusal.into()));
                continue;
            }
            Meeting::Past => continue,
        };
        // A refused touch is so over its run whichever way the crease
        // reads, so its point read alone only chooses which refusal that
        // window carries.
        let along = match proposal {
            Ok((bracket, _)) => Held::Composite(bracket).along(),
            Err(_) => Along::whole(None, (t, t)),
        };
        let (p, on) = off(t);
        for &crease in &creases {
            let refusal: CompositeRefusal =
                match decide(CompositeRead::RootAtCrease, Margin::norm3(p - crease), band) {
                    Ok(Sign::Zero) => Unsettled::Crease.into(),
                    // Apart from the crease at every parameter that reads ON,
                    // or its place against the crease is not read.
                    Ok(_) => {
                        match along.decide_every(CompositeRead::RootAtCrease, p - crease, band) {
                            Ok(EveryCandidate::Apart) => continue,
                            Ok(EveryCandidate::Within | EveryCandidate::Neither) => {
                                Unsettled::Reach.into()
                            }
                            Err(diag) => CompositeRefusal::Escalated(diag.erased()),
                        }
                    }
                    Err(diag) => CompositeRefusal::Escalated(diag.erased()),
                };
            // An end's meeting at a crease is refused over its run; no row
            // reaches that case, which review PR 9249's census never did.
            walked.push_window((held, refusal.into()));
            continue 'meetings;
        }
        let (bracket, end) = match proposal {
            Ok(found) => found,
            Err(refusal) => {
                walked.push_window((held, refusal.into()));
                continue;
            }
        };
        match (decide(CompositeRead::RootOn, on, band), end) {
            (Ok(Sign::Zero), _) => walked.propose(t, bracket),
            (Ok(_), Some(_)) => {}
            (Ok(_), None) => {
                let refusal = CompositeRefusal::from(Unsettled::Meter {
                    row: CompositeRead::RootOn.erased(),
                });
                walked.push_window((held, refusal.into()));
            }
            // An end's point in the gap: the end's own meeting is
            // undecided, over the run that holds it.
            (Err(diag), Some(end)) => {
                let refusal = CompositeRefusal::EndInGap(end, diag.erased());
                walked.push_window((held, refusal.into()));
            }
            (Err(diag), None) => {
                let refusal = CompositeRefusal::Escalated(diag.erased());
                walked.push_window((held, refusal.into()));
            }
        }
    }
    walked
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod divisor_rows {
    use super::{Meters, divisor};
    use geom_core::{Point3, Tol, Vec3};

    /// **The walk's rate on an elliptic wall is over the form's own a metre**:
    /// off the wall by a hundredth of its shorter semi-axis, inward and
    /// outward all round, the round image's form is no more than the rate over
    /// the box of the point and its foot times that length, and at the end of
    /// the shorter axis it is near it.
    ///
    /// Mutant: the round wall's own rate, which the stretch across the flat
    /// side passes.
    #[test]
    fn an_elliptic_walls_rate_is_over_its_forms() {
        for semi in [[2.0, 0.2], [0.2, 2.0], [1.0, 1.0]] {
            let wall = geom::Surface::EllipticCylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                section: geom::SectionAxes::fixture(semi[0], semi[1], Tol::witness()),
            };
            let round = crate::RoundWall::of(&wall).unwrap();
            let radius: f64 = semi[0].max(semi[1]);
            let off = 0.01 * semi[0].min(semi[1]);
            let mut most = 0.0_f64;
            for k in 0..64 {
                let u = core::f64::consts::TAU * f64::from(k) / 64.0;
                for d in [off, -off] {
                    let on = wall.eval(u, 0.0);
                    let ends = [on, on + wall.normal(u, 0.0) * d].map(|p| round.point(p));
                    let rate = divisor(
                        Meters::Elliptic {
                            round: radius,
                            semi,
                        },
                        ends.iter().map(|p| [p.x, p.y, p.z]),
                    );
                    let form = (ends[1].x.powi(2) + ends[1].y.powi(2) - radius.powi(2)).abs();
                    assert!(form <= rate * off * (1.0 + 1e-9), "{semi:?} at {u}, {d}");
                    most = most.max(form / (rate * off));
                }
            }
            assert!(most > 0.9, "{semi:?}: the rate is nowhere near, {most}");
        }
    }
}
