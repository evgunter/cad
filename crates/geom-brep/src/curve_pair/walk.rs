//! **The certified walk**: the meetings of two spans whose pair has a
//! spiric or spline side, and the closed forms' differential test oracle
//! on the rest. It reads any two carriers through their rate bounds
//! alone ([`geom::carrier_speed`]).
//!
//! **One spline, first.** Two splines on one basis whose control points agree
//! within the band are one curve over the parameters their spans have in
//! common ([`one_spline_over`]), and share a run there ([`one_spline_run`]):
//! the walk's reading of C5's shared run, as the pose's one-curve reading is
//! the conics'. No piece about the run clears, so the bisection would spend
//! its budget; what is left of the spans beside it is walked. Spans with no
//! parameters in common are walked whole.
//!
//! **One curve on two nets, before the bisection.** A line is a spline of
//! degree one. Two edges run one path from one of their ends to another where
//! one affine map between the parameters there keeps the two in step within
//! the band's zero ([`in_step_run`]), read on the nets brought to one basis:
//! cut, raised, and given each other's knots. In the band, what the walk does
//! not settle escalates; past it nothing is claimed, since one path can be run
//! unevenly. So a straight spline that runs unevenly along a line is not read
//! so, nor two copies of one periodic spline, a closed spline read from two
//! starts, or a closed spline with no ends against a span of it with ends.
//! Where a few pieces show the one on the other all along a run that is not
//! read, the walk stops before the bisection with the refusal its budget would
//! give ([`runs_on`]); a run whose two parameters do not keep step spends the
//! budget.
//!
//! **One spiric, before that.** Two spirics whose data agree within the band
//! are one closed curve, and are read as two arcs of one conic are
//! ([`super::one_spiric`]), with no piece walked.
//!
//! **Ends first, then candidates.** Each span's ends are read against the
//! other span at each of their feet there. Then each span's middle, and the
//! points halfway from one span's ends to the feet of the other's that lie
//! inside it ([`Span::witness_params`]), are read on both spans: on
//! the span each was read from at its own parameter there, and on the other
//! at each of its feet. A foot is the carrier's closed-form parameter where
//! it inverts (a line, a circle), and otherwise the middle of the first of
//! each run of pieces the point may rest on, polished to the point's foot
//! ([`Curve3::foot`]). A point a closed-form carrier reads off is not read on
//! a spline. A witness halfway to an unpolished piece middle lies within the
//! band's gap of a joint, not at it. An endless span ([`Span::endless`]) has
//! no ends ([`Span::ends`]): none is read, and none anchors a witness.
//!
//! **The walk** is [`geom_core::bisect`]'s, over pairs of pieces. A piece
//! reaches at most `ℓ` metres from its middle point, `ℓ` its half-span times
//! the carrier's greatest speed over the piece (`Read::hi_over`). Two pieces
//! are cleared when the distance between their middle points less both
//! reaches decides positive (`PairWalkRead::Clear`), or the distance's
//! component along a unit `n` less each piece's run along `n` and its bend
//! (`|n·C′|·h + |C″|·h²/2`, [`geom::carrier_speed::accel_hi_over`]), read along
//! the gap and across each piece's tangent. The bend needs each carrier `C¹`
//! across its piece, and its bound is finite only where it is: a piece that holds
//! a crease clears on the first reading alone, and **is cut at the crease**
//! (`Piece::halves`, `PairWalkRead::CreaseInside`), so that no piece the walk
//! stops at has to hold one. Pieces stop at
//! [`geom_core::bisect::tangency_floor`] of `1/κ`, `κ` the two pieces'
//! summed curvature bound, or once their reach is not proved past the band
//! (`PairWalkRead::Piece`, [`stops`]). Where the curvature bound is not
//! finite (a spline with a crease, or whose speed floor certifies nothing)
//! the floor is zero, poison, or at `Interval` an enclosure reaching zero,
//! and the band alone stops a piece. A pair that
//! stops is polished toward the meeting by Gauss–Newton held to the two spans
//! (`polish::pair_held`; an endless span holds nothing, but where a polish is
//! held to a leg), and the polished
//! pair is read as that pair (`Found::read_pair`): its own gap and each
//! parameter's place on its span, with no foot, under the window the pieces
//! make: the pair's gap bound and reach (`pose`'s module docs, "The gap's
//! lower bound"), every pair of the pieces within the pieces' reach and the
//! polish's run of it, and the curvature at most the carriers' bounds. An Off
//! at the polished pair prunes only where that bound says the pieces hold no
//! meeting of the spans. That Off reads a foot: the window's reach is placed
//! on each span through `Span::past_by`, which reads `Span::place` and so
//! [`Curve3::foot`]. Where the two-sided reading bounds no reach (its basin,
//! `PairWalkRead::Basin`, or its move not proved), a pair held at an end of
//! each span reads the one-sided window (`PairWalkRead::BasinHeld`,
//! [`window`]); where neither bounds a reach the window is undecided and the
//! Off escalates. There the pair is first asked whether it can stand for its
//! pieces at all ([`strayed`], `PairWalkRead::OneStretch`): a polish can leave
//! them for another meeting, and the pair says nothing of theirs then. The pair
//! is asked as it was snapped to a span's end, and where it does not stand for
//! them, as it was polished. Where neither does the pieces are cut finer, down to
//! the band's own size, and there the pair of spans refuses. **Where a full knot is
//! near, what the pieces hold is one question with several attempts**
//! ([`read_stop`]): the pair that the polish ends at, across the knot if the way there
//! is one stretch, and the pair of a polish held to the pieces' own legs (`Leg`),
//! whose nearest place can be a corner.
//! Every piece the walk does not clear ends at such a pair, or is answered for
//! by a meeting already found (below), so no meeting is left unread; an
//! escalated clearing keeps its piece. Every
//! point read is read under the reader's stretch rule (the parent module's
//! docs). A walk past [`geom_core::bisect::PIECE_BUDGET`] and its share for
//! each knot span of the two ([`PIECES_PER_KNOT_SPAN`]) refuses typed
//! ([`Unsettled::Exhausted`]).
//!
//! **What is answered is held.** A meeting at no proved angle
//! ([`crosses`]) may be any point of a touch's arc, so it is answered only
//! where its closest pair is proved within the band of it ([`placed`]), on
//! every way out of the meeting (`Found::placed`).
//!
//! # A meeting stands at its root
//!
//! A witness is a point of both spans, within the zero of each, and can stand
//! as far along the stretch from the crossing as the zero over the sine. So it
//! says that a meeting is there and not where. Where the two curves are proved
//! to cross beside it ([`crossed_beside`]) it is polished to that crossing,
//! held to the spans, and the pair it ends at is read in its place
//! ([`witnessed`]). A witness that a meeting already found answers for lists
//! nothing. One with no crossing proved beside it is listed where it stands, as
//! a touch's is.
//!
//! # A found meeting answers for its stretch
//!
//! A piece pair is settled by a meeting already found where that meeting's
//! window over the two pieces bounds a reach ([`Answers`]): every pair of the
//! pieces within the band's escalation `e` is then in one stretch with the
//! meeting, and a stretch with one meeting is that meeting (C5). Nothing is
//! polished, so nothing rests on where a parameter as wide as a box puts a
//! point.
//!
//! **Which meetings answer** ([`Answers::of`]): one at a span's end, which
//! owns what is joined to it, or at its proved root ([`at_its_root`]), and of
//! those only one whose two points are proved within `e/2` of each other
//! ([`at_one_place`]). Any other could be handed out for a root it stands far
//! from, or for one past a place where the curves are apart.
//!
//! Let `(s, t)` be the meeting's parameters, `w` the gap there, `|w| ≤ e/2`, and
//! `(α, β)` the arcs from them to a pair of the pieces within `e`, `m =
//! max(|α|, |β|)`. The window (`pose`'s module docs, "The gap's lower bound")
//! holds every pair of the pieces and every pair between them and the meeting.
//! Its basin says that `g > 2K·span + 2J`, `J` the jump of the tangents at a full
//! knot, and zero where the way passes none. At any other knot the tangent runs on
//! and its curvature alone may jump, which `K` holds, as the greatest over every
//! knot span that the way meets. Let `D(τ)` be the difference of the
//! two points at `(τα, τβ)`, `τ ∈ [0, 1]`.
//!
//! - **The way runs one way.** `D′` is `uα − vβ`, at least `g·m` long, and what
//!   the tangents' turn adds, at most `(K·m + J)·m`. That is under half of it, so
//!   `D′` stays within 30° of `uα − vβ`.
//! - **The way there is a stretch.** Let `P` be `D(τ)`. `P − D(0)` and `D(1) − P`
//!   each lie within 30° of one direction, so from `P` the two ends stand at least
//!   120° apart. Were `|P| > e`, then `|D(1)| ≤ e` puts the one end less than 90°
//!   off the way from `P` to the origin, and `|D(0)| ≤ e/2` puts the other at most
//!   30° off it, which is less than 120° in all. So `|P| ≤ e`: the pair is joined to
//!   the meeting within `e`, and one within the zero is the meeting again. With the
//!   meeting's own points as far as `e` apart it would not follow: the way could
//!   leave `e` by a seventh. Over a seam whose two ends lie `δ` apart,
//!   `|P| ≤ e + 2δ`: `δ` is rounding on a loop that a fit closed, and at most two
//!   zeros at all (`pose`'s module docs, "Across a full knot").
//! - **It leaves neither span.** The meeting's parameters and the pieces' are
//!   the spans' own, and a span is an interval, so it holds every parameter
//!   between them, and one with no ends holds the way over its seam. On a closed
//!   carrier the meeting is named on the span's own turn
//!   ([`Span::turn_about_middle`]).
//! - **A meeting named outside its span answers for nothing in it.** One can be
//!   named at another foot of its point
//!   (`work/cpair/a-point-inside-a-span-is-reported-at-a-parameter-outside-it.md`).
//!   A curve that comes back to a point turns by half a turn at least on the
//!   way, so `K·span + J` is past `g/2` and no basin is proved.
//!
//! One held at an end of each span reads one-sided where the two-sided window
//! bounds no reach, as a polished pair does ([`window`]), and the argument is
//! the same with `g` its own and `|w|` for `σ_w`.
//!
//! **The record.** The question and its proof leave nothing on it. What they
//! settle does change it: a piece that no meeting answers for is cut, polished
//! and read there. So a leaf and its nominal may walk different pieces, as
//! they do wherever a piece clears at one and not at the other.
//!
//! # The reach and the run, past a span
//!
//! The walk's pair reads its window's reach and run past a span
//! ([`Span::past_by`]), on the bound `pose`'s module docs derive ("The
//! gap's lower bound"); the pose's pair is held to the spans and reads
//! neither.
//!
//! **The reach.** Where `p` reads past a span and its chord to each of
//! the span's ends exceeds `m₋` past the band
//! (`SpanRead::PastReach`), the arc of `m₋` either side of `p`
//! reaches neither end (a chord is at most its arc), so no pair of the
//! window lies on that span; `q` on the second span alike.
//!
//! **The run.** The *run* is the pairs of the window within `e` of each
//! other. Where the polished pair is itself one of them (its gap `|w|`
//! in the zero band, `MeetRead::PairGap`), an end of a span the
//! run would cross can be read off the other carrier:
//!
//! - Every pair of the run lies within `m₋` of `(p, q)` along both
//!   carriers (`pose`'s module docs, "The move").
//! - Take a pair of the run at arc parameters `(α, β)` from `(p, q)`, and
//!   the pairs `(tα, tβ)`, `t ∈ [0, 1]`, between it and the polished
//!   pair. Their difference is `L(t) + r(t)`, with
//!   `L(t) = −w + t(uα − vβ)` affine in `t` and `|r(t)| ≤ K·m₋²/2`, the
//!   *bend*, since `t·m ≤ m₋`.
//! - A norm is convex, so `|L(t)| ≤ max(|L(0)|, |L(1)|)`. Here
//!   `|L(0)| = |w| ≤ e` and `|L(1)| < e + bend`, since the pair at
//!   `t = 1` is within `e` and its remainder is at most the bend.
//! - So every point of the first carrier between `p` and the run's pair,
//!   an end of the span among them, lies within `e + 2·bend` of the
//!   second carrier.
//!
//! So where `p` is past a span and each of the span's ends is either out
//! of the reach (its chord to `p` past `m₋`, `SpanRead::PastReach`)
//! or has a closed-form clearance from the other carrier
//! ([`geom::Curve3::clearance`]) past `e + 2·bend`
//! (`SpanRead::RunEnd`), no pair of the run lies on the span, and
//! the Off prunes ([`Span::past_by`]). `q` on the second span alike. This
//! is main's argument, that the closest pair's run is read through the
//! spans' ends: its premise, that the polish converged, is replaced by a
//! decided one, the polished pair's own gap. It needs no premise past the
//! basin's: no monotonicity of the gap along a carrier, only the move's
//! bound and the bend. A spline end has no closed-form clearance, so its
//! run arm does not read.

use core::num::NonZeroUsize;

use crate::curve_pair::span::SpanRead;
use geom::{Curve3, CurveKind, NurbsCurve3, OnCarrier, ParamSide, PieceStep};
use geom_core::bisect::{Budget, Step, bisect_within};
use geom_core::k_stats::{
    Answer, Answered, AttemptEnd, Ended, Pick, Says, Unanswered, Wanting, decide, decide_reported,
    prove_one_sided, proved, read_in_turn_with, steer, straddle,
};
use geom_core::spline::Knots;
use geom_core::{Band, Decide, Margin, MarginDiag, Point3, Sign, SizedPass, SupSpeed, Vec3};

use super::span::{Members, Span};
use super::{Both, CandidateRead, Found, MeetFault, MeetRead, MeetRefusal, Meeting, Meetings};
use crate::roots::Unsettled;

geom_core::decisions! {
    /// What the walk of two edges reads, piece against piece.
    pub enum PairWalkRead {
        /// A polishing step brings the two closer.
        PolishStep,
        /// A piece stands off the point.
        FootClear,
        /// A piece is wider than the walk stops at.
        FootPiece,
        /// Two parameters are one.
        SameFoot,
        /// The distance about a meeting has one least point.
        Basin,
        /// The least point stays where the span holds it.
        BasinHeld,
        /// The speed about a parameter stays past half what it is there.
        SpeedNear,
        /// Two curves leave the band before they could turn parallel.
        Crosses,
        /// A pair stands at the closest pair beside it.
        AtRoot,
        /// A meeting's two points are at one place.
        OnePlace,
        /// Which of a span's ends is nearer.
        NearerEnd,
        /// A meeting is at a span's end.
        HeldEnd,
        /// Which way a span runs from its end.
        SpanOrder,
        /// Two pieces stand apart.
        Clear,
        /// A run of one span lies on the other.
        Run,
        /// A run is longer than the meetings at its ends are wide.
        RunLength,
        /// Two splines are one over an interval.
        OneSpline,
        /// Two edges run in step from one end of a stretch to the other.
        InStep,
        /// Two spirics are one curve.
        OneSpiric,
        /// A basis function's support meets the interval.
        SplineSupport,
        /// Two spans share an interval.
        Common,
        /// A part of a span leaves the point it was cut at.
        Part,
        /// A run's return lies outside the run.
        ReturnRun,
        /// Whether a run comes back to the point it was cut at, the one
        /// question of a run.
        Return,
        /// Beside it: which of the part's ends that is at, or neither.
        ReturnEnd,
        /// A run's return stands off its meeting.
        ReturnApart,
        /// A piece is wider than the walk stops at.
        Piece,
        /// How far apart the two ends of an endless spline's seam are.
        SeamGap,
        /// What a stop's pieces hold, a full knot in their window.
        Stop,
        /// Two curves cannot part between a polished pair and its pieces.
        OneStretch,
        /// A crease lies inside a piece, or between it and a parameter.
        CreaseInside,
    }
}

impl PairWalkRead {
    /// **Whether this reading shows two whole edges to be one curve where it
    /// comes out zero.** A reader that asks which members of a box may show so
    /// finds them by it, off the record of the meeting's route.
    ///
    /// Every reading is named, so that a new one is put on one side by choice.
    /// `Run` is on the other: zero along a stretch, it says that the walk will
    /// not part the two, and answers nothing.
    #[must_use]
    pub const fn shows_one_curve(self) -> bool {
        match self {
            Self::OneSpline | Self::InStep | Self::OneSpiric => true,
            Self::PolishStep
            | Self::FootClear
            | Self::FootPiece
            | Self::SameFoot
            | Self::Basin
            | Self::BasinHeld
            | Self::SpeedNear
            | Self::Crosses
            | Self::AtRoot
            | Self::OnePlace
            | Self::NearerEnd
            | Self::HeldEnd
            | Self::SpanOrder
            | Self::Clear
            | Self::Run
            | Self::RunLength
            | Self::SplineSupport
            | Self::Common
            | Self::Part
            | Self::ReturnRun
            | Self::Return
            | Self::ReturnEnd
            | Self::ReturnApart
            | Self::Piece
            | Self::SeamGap
            | Self::Stop
            | Self::OneStretch
            | Self::CreaseInside => false,
        }
    }
}

/// A span as the walk reads it: with its bound on the curvature over the
/// whole carrier, and what bounds a piece of it read by the piece
/// (`Read::hi_over`, `Read::accel_over`, `Read::curvature_over`).
struct Read<'r, 's, T: Decide> {
    span: &'r Span<'s, T>,
    curvature: T,
    /// A spline's speed bound over each of its knot spans
    /// ([`geom::NurbsCurve3::speeds_by_span`]); none on every other
    /// carrier, whose bound is the span's.
    speeds: Option<geom::SpeedsBySpan<T>>,
    /// Where a spline's direction may turn at once, in order: its creases
    /// ([`geom_core::spline::Knots::crease_values`]), and where `seam` is one
    /// its two parameters, outermost. None on every other carrier.
    creases: Vec<T>,
    /// **The seam of an endless clamped spline**, its two parameters: a knot of
    /// full multiplicity, and so a crease as any inside is. The carrier does not
    /// run on across it: past either parameter it is the polynomial of its last
    /// knot span, and no point of the loop. A closed spline that does run on is a
    /// carrier of its own ([`Curve3::whole_net`] gives one's net).
    seam: Option<(T, T)>,
}

impl<'r, 's, T: Decide> Read<'r, 's, T> {
    fn of(span: &'r Span<'s, T>) -> Self {
        let (t0, t1) = span.params();
        let clamped = matches!(span.carrier(), Curve3::Nurbs(_));
        let seam = (clamped && !span.ended()).then(|| (t0.min(t1), t0.max(t1)));
        let mut creases = (span.carrier().whole_net())
            .map_or_else(Vec::new, |net| net.knot_values().crease_values());
        if let Some((lo, hi)) = seam {
            creases.insert(0, lo);
            creases.push(hi);
        }
        Self {
            span,
            curvature: geom::carrier_speed::curvature_hi(span.carrier()),
            speeds: match (span.carrier().kind(), span.carrier().whole_net()) {
                (CurveKind::Nurbs, Some(net)) => Some(net.speeds_by_span()),
                _ => None,
            },
            creases,
            seam,
        }
    }

    fn curve(&self) -> &'s Curve3<T> {
        self.span.carrier()
    }

    fn hi(&self) -> SupSpeed<T> {
        self.span.speed_sup()
    }

    /// `bound` of the parameters `run`, and no bound where they are not shown to
    /// lie on one side of the seam: the loop may turn there at once.
    fn but_at_the_seam(&self, run: (T, T), bound: impl FnOnce((T, T)) -> T) -> T {
        let (a, b) = (run.0.min(run.1), run.0.max(run.1));
        match self.seam {
            Some((lo, hi)) if !(in_order(lo, a) && in_order(b, hi)) => T::from_f64(f64::INFINITY),
            _ => bound(run),
        }
    }

    /// **The leg that the piece `p` lies on** ([`Leg`]). No crease is inside a
    /// piece that the walk stops at ([`Piece::halves`]), but in one that is no
    /// longer than the band.
    fn leg(&self, p: Piece<T>) -> Leg<T> {
        let (lo, hi) = p.run();
        let creases = || self.creases.iter().copied();
        Leg {
            from: creases().filter(|&c| !shown_before(lo, c)).last(),
            to: creases().find(|&c| !shown_before(c, hi)),
        }
    }

    /// **A bound on the speed over the piece `p`**: on a spline the
    /// greatest over the knot spans the piece meets, and over a box whose
    /// members meet different ones an enclosure of theirs, whose upper end is
    /// the bound ([`geom::SpeedsBySpan::over`]). A slow stretch is then not charged
    /// for a fast one elsewhere, which leaves the pieces about a meeting
    /// several times too long to clear. The whole carrier's bound where the
    /// net gives none, and on every other carrier.
    fn hi_over(&self, p: Piece<T>) -> SupSpeed<T> {
        (self.speeds.as_ref())
            .and_then(|speeds| speeds.over(p.run()))
            .map_or_else(|| self.hi(), SupSpeed::new)
    }

    /// The most metres that the carrier runs from `u` to `v`.
    fn along(&self, u: T, v: T) -> T {
        let speed = self.hi_over(Piece::whole((u, v)));
        Margin::metered_sup(u - v, speed).value().abs()
    }

    /// `u` where it is on the spline, and a turn on where it is shown past the seam:
    /// held to the end that it left by where it is farther past than a turn. A polish
    /// starts there, and any place of the spline serves for that.
    fn round(&self, u: T) -> T {
        match self.seam {
            Some((lo, hi)) if shown_before(u, lo) => (u + (hi - lo)).max(lo),
            Some((lo, hi)) if shown_before(hi, u) => (u - (hi - lo)).min(hi),
            _ => u,
        }
    }

    /// **Whether the seam is shown open**, its two ends farther apart than the two
    /// zeros that an edge's certificate leaves them (each end is within the zero of the
    /// one vertex): the span is then no loop, and has two ends.
    fn seam_is_open(&self, band: Band) -> bool {
        self.seam.is_some_and(|(lo, hi)| {
            let gap = (self.curve().eval(hi) - self.curve().eval(lo)).norm();
            proved(
                PairWalkRead::SeamGap,
                Margin::of(gap - band.zero_width().at::<T>() * T::from_f64(2.0)),
                "a seam not shown open is charged for its ends' distance (`Turns::apart`)",
            )
        })
    }

    /// The knot spans of a spline that the span runs over, none on any
    /// other carrier.
    fn knot_spans(&self) -> usize {
        (self.speeds.as_ref()).map_or(0, |speeds| speeds.met(self.span.params()))
    }

    /// A bound on `|C″|` over the piece `p`
    /// ([`geom::carrier_speed::accel_hi_over`]).
    fn accel_over(&self, p: Piece<T>) -> T {
        geom::carrier_speed::accel_hi_over(self.curve(), p.run())
    }

    /// A bound on the curvature over the piece `p`
    /// ([`geom::carrier_speed::curvature_hi_over`]).
    fn curvature_over(&self, p: Piece<T>) -> T {
        geom::carrier_speed::curvature_hi_over(self.curve(), p.run())
    }

    /// The most metres a point of the piece `p` lies from its middle
    /// point.
    fn reach(&self, p: Piece<T>) -> T {
        p.reach(self.hi_over(p))
    }

    /// A bound on the curvature over every arc within `reach` metres of
    /// `u` along the carrier, on both sides of it ([`Arcs::Around`]) or on
    /// one ([`Arcs::Toward`]): over the
    /// parameters `reach` at the carrier's least speed covers
    /// ([`geom::carrier_speed::param_reach`], the whole carrier's, since
    /// `u` need not lie on the span), read by
    /// [`geom::carrier_speed::curvature_hi_over`], so a spline's crease
    /// costs only the windows that may hold it. One side is the arcs of a
    /// window held at a span end, which all lie on the span's side of the
    /// end; a crease exactly at `u` is clear of that run
    /// ([`geom::NurbsCurve3::accel_upper_bound_over`]), so a window held at
    /// a creased end reads the curvature of its own side.
    ///
    /// A least speed is the whole carrier's, so one place where a spline all
    /// but stops leaves none proved above zero, or one so small that the
    /// bound is no use anywhere. So the arcs are read from the speed at `u`,
    /// `v`, as well, from the arcs' own side: over the parameters
    /// `W = 2·reach/v` the speed changes by at most `A·W`, `A` the bound on
    /// `|C″|` over them, since `C′` is continuous across every knot that is
    /// no crease and `A` is not finite over one that is. Where `A·W` is under
    /// `v/2` (`PairWalkRead::SpeedNear`, read without the division as
    /// `A·reach < (v/2)²`) the speed is past `v/2` over all of `W`, so `W`
    /// covers `reach` metres, and the curvature is at most `A/(v/2)²` there.
    /// Both bound the same arcs, so the smaller stands. Where neither speed
    /// is proved, it reads the whole carrier's bound.
    fn curvature_near(&self, u: T, reach: T, arcs: Arcs) -> T {
        let floor = geom::carrier_speed::param_reach(self.curve(), reach).map(|width| {
            self.but_at_the_seam(arcs.run(u, width), |run| {
                geom::carrier_speed::curvature_hi_over(self.curve(), run)
            })
        });
        let near = self.near(u, reach, arcs);
        let near = proved(
            PairWalkRead::SpeedNear,
            Margin::of(near.spare),
            "another bound stands, and what reads the curvature decides on it",
        )
        .then(|| near.bend / near.half.powi(2));
        match (floor, near) {
            (Some(floor), Some(near)) => floor.min(near),
            (Some(one), None) | (None, Some(one)) => one,
            (None, None) if self.seam.is_some() => T::from_f64(f64::INFINITY),
            (None, None) => self.curvature,
        }
    }

    /// **How the tangent turns within `reach` metres of `u`**, on both sides of it.
    /// Where a crease may lie in there no curvature bounds it
    /// ([`Self::curvature_near`]), and the crease's jump and the greater bound of the
    /// arcs on its two sides do (`pose`'s module docs, "Across a full knot"). Across the
    /// seam of an endless clamped spline the two sides are the spline's two ends.
    ///
    /// No bound is the answer where two creases may lie in there: the arcs about
    /// either then hold the other. The crease comes with it ([`Knot`]).
    fn turns_near(&self, u: T, reach: T) -> (super::polish::Turns<T>, Option<Knot<T>>) {
        let smooth = super::polish::Turns::smooth(self.curvature_near(u, reach, Arcs::Around));
        if geom_core::is_finite_length(smooth.curvature) {
            return (smooth, None);
        }
        // The parameters that a crease ends the arcs below it at, and starts those above.
        let inside = self.creases.iter().map(|&c| (c, c));
        let seam = self.seam.map(|(lo, hi)| (hi, lo));
        let across = |(below, above): (T, T)| {
            let way = self.along(u, below).min(self.along(u, above));
            let reach = reach + way;
            let side = |k: T, side| {
                let (p, d) = self.curve().ders1_from(k, side);
                (
                    p,
                    d.normalize(),
                    self.curvature_near(k, reach, Arcs::Toward(side)),
                )
            };
            let (p, d, one) = side(below, ParamSide::Below);
            let (q, e, other) = side(above, ParamSide::Above);
            let turns = super::polish::Turns {
                curvature: one.max(other),
                jump: (e - d).norm(),
                apart: (q - p).norm(),
            };
            let tangents = [d, e];
            (turns, Some(Knot { tangents, way }))
        };
        (seam.into_iter().chain(inside).map(across))
            .find(|(turns, _)| geom_core::is_finite_length(turns.curvature))
            .unwrap_or((smooth, None))
    }

    /// **How far the carrier stands from the even run along its chord**, from `u` to
    /// any place on the piece `p`: `A·w²/8` over `w` of the parameter, `A` a bound on
    /// `|C″|` over just those, and half the arc, however it turns. Over a full knot, or
    /// round over the seam, the far side's parameter is run as much faster or slower as
    /// makes the speed there the near side's, so a knot where the speed alone jumps adds
    /// nothing: `A` is the greater of the two sides', and what is left of the jump of
    /// `C′`, its turn, adds a quarter of itself times `w`.
    fn off_chord(&self, p: Piece<T>, u: T) -> T {
        let arc = p.out_to(u);
        let half = self.reach(arc);
        let bend = self.accel_over(arc) * arc.half().powi(2) * T::from_f64(0.5);
        let over = |(below, above): (T, T), up: bool| {
            let sides = (ParamSide::Below, ParamSide::Above);
            let ((from, near), (to, far)) = if up {
                ((below, sides.0), (above, sides.1))
            } else {
                ((above, sides.1), (below, sides.0))
            };
            let (one, other) = (Piece::whole((u, from)), p.out_to(to));
            let ((q, d), (r, e)) = (
                self.curve().ders1_from(from, near),
                self.curve().ders1_from(to, far),
            );
            // The far side's parameter runs `over` as fast, and so at the near speed.
            let over = d.norm() / e.norm();
            let w = (one.half() + other.half() / over) * T::from_f64(2.0);
            let accel = (self.accel_over(one)).max(self.accel_over(other) * over.powi(2));
            accel * w.powi(2) * T::from_f64(0.125)
                + (e * over - d).norm() * w * T::from_f64(0.25)
                + (r - q).norm()
        };
        // No knot inside is on a run that the direct bound is finite over.
        let direct = geom_core::is_finite_length(bend);
        let inside = self.creases.iter().copied().filter(|_| !direct);
        // Only the way that starts on the knot's own side of `u` is one.
        let inside = inside.flat_map(|c| {
            let ways = [(in_order(u, c), true), (in_order(c, u), false)];
            (ways.into_iter().filter(|way| way.0)).map(move |(_, up)| ((c, c), up))
        });
        // Round over the seam a loop runs either way.
        let round = self.seam.into_iter();
        let round = round.flat_map(|(lo, hi)| [((hi, lo), true), ((hi, lo), false)]);
        (round.chain(inside).map(|(at, up)| over(at, up)))
            .chain([bend])
            .filter(|&bend| geom_core::is_finite_length(bend))
            .fold(half, |least, bend| least.min(bend))
    }

    /// The speed at `u` against its change over `reach` metres of the arcs
    /// ([`Self::curvature_near`]).
    fn near(&self, u: T, reach: T, arcs: Arcs) -> NearSpeed<T> {
        // From the arcs' own side: a crease at `u` turns the speed there.
        let speed = match arcs {
            Arcs::Around => geom::carrier_speed::speed_at_any(self.curve(), u),
            Arcs::Toward(side) => self.curve().ders1_from(u, side).1.norm(),
        };
        let half = speed * T::from_f64(0.5);
        let bend = self.but_at_the_seam(arcs.run(u, reach / half), |run| {
            geom::carrier_speed::accel_hi_over(self.curve(), run)
        });
        NearSpeed {
            half,
            bend,
            spare: half.powi(2) - bend * reach,
        }
    }
}

/// The speed at a parameter against its change about it (`Read::near`).
struct NearSpeed<T> {
    /// Half the speed at the parameter.
    half: T,
    /// The bound on `|C″|` over the arcs' parameters at that speed.
    bend: T,
    /// The half's square less the bend over the reach, positive where the
    /// speed stays past the half.
    spare: T,
}

/// A knot of full multiplicity that lies near a parameter ([`Read::turns_near`]).
#[derive(Clone, Copy)]
struct Knot<T: Decide> {
    /// Its unit tangents, from below and from above.
    tangents: [Vec3<T>; 2],
    /// The most metres to it along the carrier.
    way: T,
}

/// **Two carriers at a pair of their parameters**, with the point and
/// derivative of each there: what every reading of a pair's angle starts
/// from.
struct PairAt<'p, 'r, 's, T: Decide> {
    a: (&'p Read<'r, 's, T>, T, (Point3<T>, Vec3<T>)),
    b: (&'p Read<'r, 's, T>, T, (Point3<T>, Vec3<T>)),
}

impl<'p, 'r, 's, T: Decide> PairAt<'p, 'r, 's, T> {
    fn of((ra, s): (&'p Read<'r, 's, T>, T), (rb, t): (&'p Read<'r, 's, T>, T)) -> Self {
        Self {
            a: (ra, s, ra.curve().ders1(s)),
            b: (rb, t, rb.curve().ders1(t)),
        }
    }

    /// The angle and the gap, read from both sides of each parameter.
    fn along(&self) -> super::polish::Along<T> {
        super::polish::Along::two_sided(self.a.2, self.b.2)
    }

    /// The carriers' summed curvature within `reach` metres of the pair, on
    /// both sides (`Read::curvature_near`).
    fn curvature(&self, reach: T) -> T {
        let ((ra, s, _), (rb, t, _)) = (self.a, self.b);
        ra.curvature_near(s, reach, Arcs::Around) + rb.curvature_near(t, reach, Arcs::Around)
    }

    /// **The angle and the gap, and how the tangents turn from it within `reach`
    /// metres** (`Read::turns_near`).
    ///
    /// Beside a full knot the angle is read from the pair's own tangents or from the
    /// knot's on either side, whichever bears more (`pose`'s module docs, "The angle is
    /// either side's"). Whether there is a knot comes third.
    fn met(&self, reach: T) -> (super::polish::Along<T>, super::polish::Turns<T>, bool) {
        let ((ra, s, (p, da)), (rb, t, (q, db))) = (self.a, self.b);
        let ((ta, ka), (tb, kb)) = (ra.turns_near(s, reach), rb.turns_near(t, reach));
        let from = |own: Vec3<T>, turns: super::polish::Turns<T>, knot: Option<Knot<T>>| {
            let at = knot.into_iter().flat_map(move |knot| {
                let off = turns.curvature * knot.way;
                knot.tangents.map(|d| (d, turns.read_from_off(off)))
            });
            core::iter::once((own, turns)).chain(at)
        };
        let of = |(u, ta): (_, super::polish::Turns<T>), (v, tb)| {
            let along = super::polish::Along::two_sided((p, u), (q, v));
            (along, ta.and(tb))
        };
        let more = from(da, ta, ka)
            .flat_map(|u| from(db, tb, kb).map(move |v| (u, v)))
            .skip(1);
        let (along, turns) = more.fold(of((da, ta), (db, tb)), |best, (u, v)| {
            super::polish::Along::or(best, of(u, v))
        });
        (along, turns, ka.is_some() || kb.is_some())
    }

    /// The two points' distance.
    fn gap(&self) -> T {
        (self.b.2.0 - self.a.2.0).norm()
    }

    /// How far the closest pair within `span` metres can lie from this one
    /// ([`super::polish::Along::beside`]).
    fn beside(
        &self,
        span: T,
    ) -> Result<Option<T>, geom_core::decision::Escalation<super::PolishRead>> {
        let (along, turns, _) = self.met(span);
        along.beside(self.gap(), turns, span)
    }
}

/// **Which arcs about a parameter a curvature bound reads**
/// (`Read::curvature_near`).
#[derive(Clone, Copy)]
enum Arcs {
    /// Both sides of it: a two-sided window.
    Around,
    /// One side only: a window held at a span's end, whose arcs all lie
    /// on its span's side.
    Toward(ParamSide),
}

impl Arcs {
    /// The parameters within `width` of `u` on these arcs.
    fn run<T: Decide>(self, u: T, width: T) -> (T, T) {
        match self {
            Self::Around => (u - width, u + width),
            Self::Toward(ParamSide::Above) => (u, u + width),
            Self::Toward(ParamSide::Below) => (u - width, u),
        }
    }
}

/// A run `(a, b)` of a span, cut `depth` times.
#[derive(Clone, Copy)]
struct Piece<T> {
    a: T,
    b: T,
    depth: u32,
}

impl<T: Decide> Piece<T> {
    fn whole((a, b): (T, T)) -> Self {
        Self { a, b, depth: 0 }
    }

    /// The one parameter `u`.
    fn point(u: T) -> Self {
        Self::whole((u, u))
    }

    fn mid(self) -> T {
        geom::mid_param(self.a, self.b)
    }

    /// The piece's parameters, ascending.
    fn run(self) -> (T, T) {
        (self.a.min(self.b), self.a.max(self.b))
    }

    /// The piece run on to reach the parameter `u`.
    fn out_to(self, u: T) -> Self {
        let (lo, hi) = self.run();
        Self {
            a: u.min(lo),
            b: u.max(hi),
            depth: self.depth,
        }
    }

    /// Half the piece's parameter run.
    fn half(self) -> T {
        (self.b - self.a).abs() * T::from_f64(0.5)
    }

    /// The most metres a point of the piece lies from its middle point.
    fn reach(self, hi: SupSpeed<T>) -> T {
        geom_core::bisect::reach(hi, (self.a, self.b))
    }

    /// The piece in two, **cut at a crease of `creases` that it holds**, the
    /// middle one, and else at its middle. Nothing bounds the turn of a piece
    /// that holds a crease, however small it is, and a cut at the middle lands on
    /// one by chance alone. The two cover the piece wherever the crease lies, so
    /// no meeting falls between them. Which is taken does say what the walk stops
    /// at: a straight leg stops whole, and what is read of it is its polished pair
    /// ([`strayed`]).
    fn halves(self, creases: &[T]) -> [Self; 2] {
        let (lo, hi) = self.run();
        let inside = |&&c: &&T| shown_before(lo, c) && shown_before(c, hi);
        let inside: Vec<_> = creases.iter().filter(inside).collect();
        let m = inside
            .get(inside.len() / 2)
            .map_or_else(|| self.mid(), |c| **c);
        let depth = self.depth + 1;
        [
            Self {
                a: self.a,
                b: m,
                depth,
            },
            Self {
                a: m,
                b: self.b,
                depth,
            },
        ]
    }
}

/// **The stretch of a carrier between the creases next to a piece**, at the
/// piece's own ends or past them; `None` on a side that has none.
#[derive(Clone, Copy, Debug)]
struct Leg<T> {
    from: Option<T>,
    to: Option<T>,
}

impl<T: Decide> Leg<T> {
    /// Whether `u` is shown on it.
    fn holds(self, u: T) -> bool {
        self.from.is_none_or(|c| in_order(c, u)) && self.to.is_none_or(|c| in_order(u, c))
    }

    /// The run that a polish on `span` is held to on this leg: the leg's own
    /// ends, and the span's where no crease is shown inside of them. `None`
    /// where neither has an end.
    ///
    /// An endless span has no end to hold it on a side with no crease. It runs on
    /// round there, as a conic and a closed spline do, and a turn past it is far
    /// enough. A clamped spline does not, and its seam is a crease (`Read::seam`).
    fn run(self, span: &Span<'_, T>) -> super::polish::Hold<T> {
        let (t0, t1) = span.params();
        let (lo, hi) = (t0.min(t1), t0.max(t1));
        if span.ended() {
            let from = self.from.filter(|&c| shown_before(lo, c));
            let to = self.to.filter(|&c| shown_before(c, hi));
            return Some((from.unwrap_or(lo), to.unwrap_or(hi)));
        }
        if self.from.is_none() && self.to.is_none() {
            return None;
        }
        let turn = hi - lo;
        Some((self.from.unwrap_or(lo - turn), self.to.unwrap_or(hi + turn)))
    }
}

/// Whether the parameter `s` is shown at `t` or before it, one of them a crease's.
fn in_order<T: Decide>(s: T, t: T) -> bool {
    let order = super::compare(PairWalkRead::CreaseInside, s, t);
    matches!(order, Some(Sign::Negative | Sign::Zero))
}

/// Whether the parameter `s` is shown before `t`, one of them a crease's.
fn shown_before<T: Decide>(s: T, t: T) -> bool {
    super::compare(PairWalkRead::CreaseInside, s, t) == Some(Sign::Negative)
}

/// Whether a walk decision definitely came out positive; an escalation
/// keeps the piece open, and so does a zero.
fn surely<N: geom_core::decision::Names, T: Decide>(name: N, margin: T, band: Band) -> bool {
    came_out(name, margin, Sign::Positive, band)
}

/// Whether a walk decision definitely came out `sign`: an escalation is no
/// sign. No reader of it tells a proven zero from one read, so at `Sym` no
/// proof of one is asked ([`Margin::zero_as_read`]).
fn came_out<N: geom_core::decision::Names, T: Decide>(
    name: N,
    margin: T,
    sign: Sign,
    band: Band,
) -> bool {
    let margin = Margin::of(margin).zero_as_read();
    matches!(decide(name, margin, band), Ok(read) if read == sign)
}

/// Whether a polish step that moves its point `moved` metres is taken:
/// while it reads less than `16·slack`, sixteen times the most the
/// polished point can lie from where it started, and past that the polish
/// tries its other step (`polish::pair_held`). It keeps most polishes near
/// their pieces and promises nothing of any: a step is metered at the speed
/// where it starts, and several add up. Whether a pair left its pieces is
/// read where it ends ([`strayed`]).
///
/// A choice of the search ([`geom_core::k_stats::steer`], ledger row F35),
/// not a `<`, because an enclosure that straddles it is neither taken nor
/// dropped by a `<`. **At a tie the step is dropped**, which moves the
/// place no further. A point both steps are dropped at is left where it
/// stands, and the window read at it (module docs) prunes only where its
/// premise is proved, so an unproved premise escalates the Off rather than
/// losing a meeting.
fn step_taken<T: Decide>(moved: T, slack: T) -> bool {
    match steer(
        PairWalkRead::PolishStep,
        Margin::of(slack * T::from_f64(16.0) - moved),
        "F35",
    ) {
        Pick::Positive => true,
        Pick::Negative | Pick::Tie => false,
    }
}

/// Whether `margin` is read within the band or under it, on `row`.
fn within<N: geom_core::decision::Names, T: Decide>(row: N, margin: T, band: Band) -> bool {
    matches!(
        decide(row, Margin::of(margin), band),
        Ok(Sign::Negative | Sign::Zero)
    )
}

/// **Whether a piece of a pair, of reach `reach`, is small enough to stop
/// at** (`PairWalkRead::Piece`): within the tangency floor `floor`, or not
/// proved past the band.
///
/// The band is a size to stop at of its own. No bound clears two pieces
/// that come within its escalation of each other, so cutting them finer
/// than that only multiplies them. A floor in the band's gap cannot say so:
/// the margin tends to the floor's own size, which never decides.
///
/// A stopped piece claims nothing by its size. Its pair is polished and
/// read under a window that proves its own basin and move ([`window`]), and
/// the walk refuses where that is not proved. So a piece stopped too early
/// can cost an answer. It makes a wrong one only by a pair whose polish
/// strays into another meeting's ring, and [`strayed`] asks of each whether it
/// did: a longer piece allows the polish a longer step ([`step_taken`]).
fn stops<T: Decide>(reach: T, floor: T, band: Band) -> bool {
    (geom_core::is_finite_length(floor) && within(PairWalkRead::Piece, reach - floor, band))
        || !surely(PairWalkRead::Piece, reach, band)
}

/// The middle of the first piece of each run `q` may rest on
/// ([`near_runs`]).
fn near_pieces<T: Decide>(
    span: &Span<'_, T>,
    q: Point3<T>,
    band: Band,
) -> Result<Vec<T>, geom_core::bisect::Exhausted> {
    let runs = near_runs(span, q, band)?;
    Ok(runs.into_iter().map(|run| run.first).collect())
}

/// A longest run of kept pieces, adjacent end to end ([`near_runs`]).
struct NearRun<T> {
    /// The middle of its first piece.
    first: T,
    /// Its two ends.
    ends: (T, T),
    /// The least of the floors on its pieces' distances from the point.
    floor: T,
    /// The greatest of the ceilings on them.
    ceiling: T,
    /// Whether it begins at the span's start, and ends at its stop.
    at_end: [bool; 2],
}

/// The pieces of `span` that `q` may rest on, on the carrier's point walk
/// ([`Curve3::point_walk`]), halved until each is decided clear of `q` or its
/// reach stops at the band, in runs. Every point of the span within the band
/// of `q` lies in a kept piece, and a run is one stretch of them, so its
/// pieces seed one foot. A foot the one seed does not reach costs no false
/// Off: that is read by the carrier's own walk over all of it
/// ([`geom::curves::Foot::on_carrier`]), whatever the seed. It reads only the
/// carrier's greatest speed, so it never refuses for want of a least one.
fn near_runs<T: Decide>(
    span: &Span<'_, T>,
    q: Point3<T>,
    band: Band,
) -> Result<Vec<NearRun<T>>, geom_core::bisect::Exhausted> {
    let mut out: Vec<NearRun<T>> = Vec::new();
    // The walk hands its pieces on in parameter order, and one is settled
    // either cleared or kept: two kept ones are adjacent where none was
    // cleared between them. No parameter is compared, so an enclosure's
    // width parts no run.
    let (mut first, mut in_a_run) = (true, false);
    span.carrier().point_walk(
        q,
        span.params(),
        span.speed_sup(),
        |p| -> PieceStep<core::convert::Infallible> {
            let (floor, ceiling) = (p.gap - p.reach, p.gap + p.reach);
            let clear = surely(PairWalkRead::FootClear, floor, band);
            if !clear && !within(PairWalkRead::FootPiece, p.reach, band) {
                return PieceStep::Halve;
            }
            match out.last_mut() {
                _ if clear => {}
                Some(run) if in_a_run => {
                    run.ends.1 = p.span.1;
                    run.floor = run.floor.min(floor);
                    run.ceiling = run.ceiling.max(ceiling);
                }
                _ => out.push(NearRun {
                    first: p.mid,
                    ends: p.span,
                    floor,
                    ceiling,
                    at_end: [first, false],
                }),
            }
            (first, in_a_run) = (false, !clear);
            PieceStep::Settled
        },
    )?;
    if let (Some(last), true) = (out.last_mut(), in_a_run) {
        last.at_end[1] = true;
    }
    Ok(out)
}

/// The seeds of `q`'s feet on `r`'s carrier where it may lie on it within the
/// band (module docs): [`Curve3::param_near`]'s parameter where the kind
/// inverts, else one seed for each run of pieces of the span `q` may rest on
/// ([`near_pieces`]). Each is a seed, read at its foot ([`Curve3::foot`]).
fn feet<T: Decide>(
    r: &Read<'_, '_, T>,
    q: Point3<T>,
    band: Band,
) -> Result<Vec<T>, geom_core::bisect::Exhausted> {
    let (t0, t1) = r.span.params();
    if let Some(t) = r.curve().param_near(q, geom::mid_param(t0, t1)) {
        return Ok(vec![t]);
    }
    near_pieces(r.span, q, band)
}

/// `q` read on `a` at each of `ta` and on `b` at each of `tb`: on a span
/// where one parameter puts it there; off it where every one decides it
/// off; held otherwise. An Off on either span is the answer
/// ([`super::both`]), so the span whose carrier has a closed form is read
/// first and the other only where the first is no Off.
fn read_both<T: geom::StoresFoot>(
    (a, ta): (&Span<'_, T>, &[T]),
    (b, tb): (&Span<'_, T>, &[T]),
    q: Point3<T>,
    band: Band,
) -> Both<T> {
    let side = |s: &Span<'_, T>, ts: &[T]| {
        let mut held = None;
        for &t in ts {
            match s.contact(q, t, band) {
                Ok(Some(hit)) => return Ok(Some(hit)),
                Ok(None) => {}
                Err(refusal) => held = held.or(Some(refusal.refused())),
            }
        }
        held.map_or(Ok(None), Err)
    };
    // A spline alone has no closed form to read a point by.
    let closed = |s: &Span<'_, T>| s.carrier().whole_net().is_none();
    let b_first = closed(b) && !closed(a);
    let first = if b_first { side(b, tb) } else { side(a, ta) };
    if matches!(first, Ok(None)) {
        return Ok(None);
    }
    if b_first {
        super::both(side(a, ta), first)
    } else {
        super::both(first, side(b, tb))
    }
}

/// The feet of `q` on `r`'s carrier ([`feet`]'s seeds, each polished to
/// its foot by [`Curve3::foot`]), one each.
fn polished_feet<T: geom::StoresFoot>(
    r: &Read<'_, '_, T>,
    q: Point3<T>,
    band: Band,
) -> Result<Vec<T>, geom_core::bisect::Exhausted> {
    let mut out: Vec<T> = Vec::new();
    for seed in feet(r, q, band)? {
        #[expect(
            clippy::disallowed_methods,
            reason = "a foot's seed: where a place lies along the carrier, past the span too; `read_both` starts there and reads the span's certificate"
        )]
        let t = r.curve().foot(q, seed, band).seed();
        if !out.iter().any(|&u| same(u, t)) {
            out.push(t);
        }
    }
    Ok(out)
}

/// Whether two parameters are one, read exactly.
fn same<T: Decide>(s: T, t: T) -> bool {
    super::compare(PairWalkRead::SameFoot, s, t) == Some(Sign::Zero)
}

/// The most metres, along its own carrier, at which a point of either piece
/// lies from the polished parameter on it: its run to the piece's middle and
/// the piece's own reach.
fn window_span<T: Decide>(
    (ra, pa, s): (&Read<'_, '_, T>, Piece<T>, T),
    (rb, pb, t): (&Read<'_, '_, T>, Piece<T>, T),
) -> T {
    let run = |r: &Read<'_, '_, T>, p: Piece<T>, u: T| {
        let (m, direct) = (p.mid(), r.along(u, p.mid()));
        let round = |(lo, hi)| {
            let over = |one: T, other: T| r.along(u, one) + r.along(other, m);
            over(lo, hi).min(over(hi, lo))
        };
        r.seam.map_or(direct, |seam| direct.min(round(seam))) + r.reach(p)
    };
    run(ra, pa, s).max(run(rb, pb, t))
}

/// **The window of a polished piece pair** (`pose`'s module docs, "The
/// gap's lower bound"): every pair of the pieces lies within `span`
/// metres, along its carrier, of the polished parameter on it (its run
/// to the piece's middle and the piece's own reach), and the carriers'
/// curvature is at most their bounds over the arcs within `span` of the
/// pair (`Read::curvature_near`), the premise (P2) states. Where the
/// sine at the pair, less the turn over `span` twice, is not proved
/// positive (`PairWalkRead::Basin`), or whose move is not proved, the
/// two-sided reading bounds no reach. There, a pair held at an end of
/// each span ([`held`]) reads the one-sided window (`pose`'s module
/// docs, "The one-sided window"): every piece lies inside its span, so
/// every pair of the window lies on the side of each end its span runs
/// to. Each end reads its own span's half-tangent, the one-sided
/// derivative from inside the span ([`geom::Curve3::ders1_from`]), so a
/// crease at the end turns no tangent, and the curvature over that side
/// alone (`Read::curvature_near` on that side), whose run a crease at the end is clear
/// of (`PairWalkRead::BasinHeld`). Otherwise the window is undecided.
fn window<T: Decide>(
    (ra, pa, s): (&Read<'_, '_, T>, Piece<T>, T),
    (rb, pb, t): (&Read<'_, '_, T>, Piece<T>, T),
    band: Band,
) -> super::WindowBound<T> {
    let span = window_span((ra, pa, s), (rb, pb, t));
    window_over(&PairAt::of((ra, s), (rb, t)), span, band)
}

/// The window about `pair` of every pair of the spans within `span` metres of
/// it ([`window`]).
fn window_over<T: Decide>(
    pair: &PairAt<'_, '_, '_, T>,
    span: T,
    band: Band,
) -> super::WindowBound<T> {
    let ((ra, s, _), (rb, t, _)) = (pair.a, pair.b);
    let e = band.escalate_width().at::<T>();
    let (along, turns, _) = pair.met(span);
    let two = super::polish::bound((PairWalkRead::Basin, None), along, turns, (e, span));
    // A two-sided reading that bounds its reach stands; one whose basin
    // or move is not proved gives way to the one-sided reading where the
    // pair is held at an end of each span (`polish::two_or_one_sided`, the
    // pose's too, which differs in three ways: it reads its carriers' own
    // derivatives, conics' and lines' with no crease; their curvature
    // over both sides of the end; and its two-sided reading carries a
    // held side's floor). Where neither bounds a reach the window is
    // undecided, where the pose refuses.
    let one = || {
        let (side_a, side_b) = (held(ra.span, s)?, held(rb.span, t)?);
        // Each end reads its span's side: its half-tangent is the
        // one-sided derivative from that side, turned to point into the
        // span, and the curvature is read over that side alone.
        let into = |r: &Read<'_, '_, T>, u: T, side: ParamSide| {
            let (p, d) = r.curve().ders1_from(u, side);
            (p, super::polish::into_span(d, side))
        };
        let curvature = ra.curvature_near(s, span, Arcs::Toward(side_a))
            + rb.curvature_near(t, span, Arcs::Toward(side_b));
        super::polish::bound(
            (PairWalkRead::BasinHeld, None),
            super::polish::Along::one_sided(into(ra, s, side_a), into(rb, t, side_b)),
            super::polish::Turns::smooth(curvature),
            (e, span),
        )
    };
    let bound = super::polish::two_or_one_sided(two, one).unwrap_or_else(super::polish::undecided);
    bound.with_members(along.members(pair.gap(), turns, span))
}

/// **A found meeting that answers for its stretch** (module docs), and how
/// far it has been shown to. Only a meeting at a span's end or at its own root
/// makes one ([`Self::of`]).
///
/// What is asked of its window turns on the pieces through one length, how far
/// they run from it. A window proved over a run holds every pair within it, so
/// it holds those of a shorter one, and a run no longer than one proved is
/// answered. One no shorter than a run that was not proved is not asked: it
/// is hardly ever proved, and unasked its pieces are cut as they were. The
/// runs are kept by their brackets' upper ends, since a proof over an enclosure
/// holds at its greatest value.
struct Answers<'p, 'r, 's, T: Decide> {
    at: PairAt<'p, 'r, 's, T>,
    /// The middles of its two parameters.
    middle: [f64; 2],
    /// The longest run proved.
    proved: Option<f64>,
    /// The shortest run not proved.
    failed: Option<f64>,
}

impl<'p, 'r, 's, T: Decide> Answers<'p, 'r, 's, T> {
    /// `m` as one that answers: at an end of a span, or proved to stand at its
    /// root ([`at_its_root`]). Any other can stand far along its stretch from
    /// the root, which is then found where the walk polishes to it.
    fn of(
        (a, ra): (&Span<'_, T>, &'p Read<'r, 's, T>),
        (b, rb): (&Span<'_, T>, &'p Read<'r, 's, T>),
        m: &Meeting<T>,
        band: Band,
    ) -> Option<Self> {
        let at = PairAt::of((ra, a.at(m.on_a)), (rb, b.at(m.on_b)));
        let inside = matches!(
            (m.on_a, m.on_b),
            (super::Hit::On { .. }, super::Hit::On { .. })
        );
        let answers = || at_one_place(&at, band) && (!inside || at_its_root(&at, band));
        let middle = [at.a.1.middle()?, at.b.1.middle()?];
        off_the_record(answers).then_some(Self {
            at,
            middle,
            proved: None,
            failed: None,
        })
    }

    /// Roughly how far the pieces' middles, `at`, lie from it, in metres at
    /// the carriers' greatest `speeds`.
    fn off(&self, at: [f64; 2], speeds: [f64; 2]) -> f64 {
        (0..2)
            .map(|k| (at[k] - self.middle[k]).abs() * speeds[k])
            .fold(0.0, f64::max)
    }

    /// Whether it answers for the pieces: its window over them bounds a reach.
    /// `false` where that is not proved, which says nothing.
    fn answer(&mut self, pieces: (Piece<T>, Piece<T>), band: Band) -> bool {
        let ((ra, s, _), (rb, t, _)) = (self.at.a, self.at.b);
        let span = window_span((ra, pieces.0, s), (rb, pieces.1, t));
        let Some((_, run)) = span.structure_ends().map(geom_core::Ends::pair) else {
            return false;
        };
        if self.proved.is_some_and(|most| run <= most) {
            return true;
        }
        if self.failed.is_some_and(|least| run >= least) {
            return false;
        }
        let shown =
            off_the_record(|| geom_core::is_finite_length(window_over(&self.at, span, band).reach));
        *(if shown {
            &mut self.proved
        } else {
            &mut self.failed
        }) = Some(run);
        shown
    }
}

/// A test of which pieces a meeting found already settles: the search's
/// route, which leaves nothing on the record.
fn off_the_record(test: impl FnOnce() -> bool) -> bool {
    geom_core::k_stats::step(
        "what it settles is the stretch of a meeting already on the answer, and where it \
         settles nothing the walk reads on",
        test,
        |_| true,
    )
}

/// **The meetings found, with those of them that answer for their stretch**:
/// a module, so that nothing lists one but through [`Listed::list`], which
/// asks each as it is listed whether it answers.
mod listed {
    use super::{Answers, Band, Decide, Found, Piece, Read};
    use crate::curve_pair::Span;

    /// A span, and how the walk reads it.
    type Side<'p, 'r, 's, T> = (&'p Span<'s, T>, &'p Read<'r, 's, T>);

    pub(super) struct Listed<'p, 'r, 's, T: Decide> {
        found: Found<T>,
        /// Those of the found that answer, each made as it was listed.
        answers: Vec<Answers<'p, 'r, 's, T>>,
        /// The carriers' greatest speeds, or 1 where one has no middle: a
        /// weight on which is asked, and no reading.
        speeds: [f64; 2],
        pub(super) a: Side<'p, 'r, 's, T>,
        pub(super) b: Side<'p, 'r, 's, T>,
        pub(super) band: Band,
    }

    impl<'p, 'r, 's, T: Decide> Listed<'p, 'r, 's, T> {
        pub(super) fn new(a: Side<'p, 'r, 's, T>, b: Side<'p, 'r, 's, T>, band: Band) -> Self {
            Self {
                found: Found {
                    holds: crate::curve_pair::Holds::Undecided,
                    ..Found::default()
                },
                answers: Vec::new(),
                speeds: [a.1, b.1].map(|r| r.hi().get().middle().unwrap_or(1.0)),
                a,
                b,
                band,
            }
        }

        /// Whatever `read` lists, listed, and what it says.
        pub(super) fn list<R>(&mut self, read: impl FnOnce(&mut Found<T>) -> R) -> R {
            let known = self.found.points.len();
            let said = read(&mut self.found);
            let (a, b, band) = (self.a, self.b, self.band);
            let new = self.found.points.iter().skip(known);
            self.answers
                .extend(new.filter_map(|m| Answers::of(a, b, m, band)));
            said
        }

        /// Whether a meeting found answers for the pieces. The nearest is
        /// asked alone: a window that held the pieces and a nearer meeting
        /// beside them would hold that one as its own.
        pub(super) fn answer(&mut self, pieces: (Piece<T>, Piece<T>)) -> bool {
            let (Some(s), Some(t)) = (pieces.0.mid().middle(), pieces.1.mid().middle()) else {
                return false;
            };
            let (band, speeds) = (self.band, self.speeds);
            let off = |m: &Answers<'_, '_, '_, T>| m.off([s, t], speeds);
            (self.answers.iter_mut())
                .min_by(|m, n| off(m).total_cmp(&off(n)))
                .is_some_and(|meeting| meeting.answer(pieces, band))
        }

        pub(super) fn into_found(self) -> Found<T> {
            self.found
        }
    }
}
use listed::Listed;

/// **How far past their own turning two curves stand at an angle at the
/// pair `(s, t)`**: the sine there, less the turn both can make within the
/// band's escalation of the pair either way, on the carriers' curvature
/// there. What a meeting whose reading decided no angle selects its tangent
/// on (`super::tangent`). It is selected on and never decided, so nothing
/// about a tangent is logged as a question of the body.
pub(super) fn angle_past_turning<T: Decide>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    (s, t): (T, T),
    band: Band,
) -> T {
    let e = band.escalate_width().at::<T>();
    let (ra, rb) = (Read::of(a), Read::of(b));
    let pair = PairAt::of((&ra, s), (&rb, t));
    let (along, turns, _) = pair.met(e);
    along.sine() - T::from_f64(2.0) * (turns.curvature * e + turns.jump)
}

/// **Whether two curves cross at the in-band pair `(s, t)`**, for a pair
/// whose reading decided no angle (`super::kind`): `false` where that is not
/// proved, which says nothing.
///
/// The proof is a polished pair's window ([`super::polish::bound`]) over
/// `r = 4(σ + e)/g`: `g` the sine at the pair, `σ` the gap's part along the
/// two tangents and `e` the band's escalation. The basin over `r`
/// (`PairWalkRead::Crosses`) keeps the sine past `g/2`, so the curves leave
/// the band within `2(σ + e)/(g/2) = r`. They are nowhere parallel in the band, and
/// pass each other once. A touch's arc holds a parallel pair, so
/// no point of it reads so, though its sine at the arc's ends is past the
/// turn within `e` ([`angle_past_turning`]).
///
/// Where a full knot lies in there, `r` is `4(σ + e + δ)/(g − 2J)`, as the basin reads
/// it ([`super::polish::Turns`]). Over so far there may be a knot of the other curve
/// as well, which adds to the jump, so there the window's reach is asked to be within
/// `r`.
pub(super) fn crosses<T: Decide>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    (s, t): (T, T),
    band: Band,
) -> bool {
    let (ra, rb) = (Read::of(a), Read::of(b));
    crossed_beside(&PairAt::of((&ra, s), (&rb, t)), band)
}

/// [`crosses`], of a pair read already.
fn crossed_beside<T: Decide>(pair: &PairAt<'_, '_, '_, T>, band: Band) -> bool {
    let (e, own) = (band.escalate_width().at::<T>(), pair.along());
    let mut r = T::from_f64(4.0) * own.excess(e) / own.sine();
    let mut met = pair.met(r);
    if met.2 {
        let left = met.0.sine() - T::from_f64(2.0) * met.1.jump;
        r = T::from_f64(4.0) * (met.0.excess(e) + met.1.apart) / left;
        r = left.select_le_zero(T::from_f64(f64::INFINITY), r);
        met = pair.met(r);
    }
    let window = super::polish::bound((PairWalkRead::Crosses, None), met.0, met.1, (e, r));
    window.is_some_and(|window| {
        geom_core::is_finite_length(window.reach)
            && (!met.2
                || proved(
                    PairWalkRead::Crosses,
                    Margin::of(r - window.reach),
                    "a crossing not shown over all the way is not said to be one",
                ))
    })
}

/// **Whether the pair `(s, t)` stands at the closest pair beside it**: the
/// closest pair within twice the band's escalation of it, along both
/// carriers, is proved within the band's zero of it ([`PairAt::beside`]).
/// `false` where that is not proved, which says nothing.
///
/// [`placed`] reads the same distance and asks for more, twice it within the
/// zero: it holds a meeting that is answered, and two readings of one may
/// stand on either side of the closest pair. This one is of a single meeting
/// and its own root.
fn at_its_root<T: Decide>(pair: &PairAt<'_, '_, '_, T>, band: Band) -> bool {
    root_within(pair, band.zero_width().at::<T>(), band)
}

/// Whether [`placed`] is shown to hold the pair, which a place read in passing asks.
fn is_placed<T: Decide>(pair: &PairAt<'_, '_, '_, T>, band: Band) -> bool {
    root_within(pair, band.zero_width().at::<T>() * T::from_f64(0.5), band)
}

/// Whether the closest pair beside `pair` is proved within `most` of it.
fn root_within<T: Decide>(pair: &PairAt<'_, '_, '_, T>, most: T, band: Band) -> bool {
    let span = band.escalate_width().at::<T>() * T::from_f64(2.0);
    pair.beside(span).ok().flatten().is_some_and(|off| {
        proved(
            PairWalkRead::AtRoot,
            Margin::of(most - off),
            "a pair not shown to stand at its root answers for nothing",
        )
    })
}

/// **Whether the two points of the pair are proved within half the band's
/// escalation of each other**, from which the way to a pair within the escalation
/// stays within it (module docs, "A found meeting answers for its stretch"). Two
/// ends named to meet ([`Span::joined`]) may each stand off the place they are
/// named at, and the curves then be apart where they are said to meet.
fn at_one_place<T: Decide>(pair: &PairAt<'_, '_, '_, T>, band: Band) -> bool {
    proved(
        PairWalkRead::OnePlace,
        Margin::of(band.escalate_width().at::<T>() * T::from_f64(0.5) - pair.gap()),
        "a meeting not shown to be at one place answers for nothing",
    )
}

/// **What a witness has found** ([`witnessed`]).
enum Witnessed<T> {
    /// A meeting already found, which answers for the witness.
    Known,
    /// The crossing that this pair was polished to.
    Root([T; 2]),
    /// Whatever it reads as where it stands.
    Itself,
}

/// **What the witness `(s, t)`, a point of both spans, has found** (module
/// docs, "A meeting stands at its root"): a meeting already found where one
/// answers for it, and otherwise the crossing beside it, where the two curves
/// are proved to cross there ([`crossed_beside`]). That proof is what makes the
/// polished pair the witness's own: the steps converge to that crossing and to
/// no other. How far they got is not asked: the pair is read where it ends, and
/// answers for its stretch only if it is shown to stand at its root
/// ([`Answers::of`]).
fn witnessed<T: geom::StoresFoot>(
    listed: &mut Listed<'_, '_, '_, T>,
    (s, t): (T, T),
) -> Witnessed<T> {
    if listed.answer((Piece::point(s), Piece::point(t))) {
        return Witnessed::Known;
    }
    let ((a, ra), (b, rb)) = (listed.a, listed.b);
    if !crossed_beside(&PairAt::of((ra, s), (rb, t)), listed.band) {
        return Witnessed::Itself;
    }
    Witnessed::Root(polished_from(
        (a, b),
        (s, t),
        |_| true,
        (held_to(a), held_to(b)),
    ))
}

/// The closest pair of the two carriers from `from`, held to `holds`, a step
/// taken where `keep` accepts the metres.
///
/// A whole turn's two ends hold it as any others do, and lose nothing
/// ([`Span::search_run`] says where they would). A stop's pair past the seam is
/// in the piece at the other end, which stops there on its own. A witness and
/// its crossing with the seam between them are both one stretch with it, so it
/// is an end already found, and the two are its meeting.
fn polished_from<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    from: (T, T),
    keep: impl Fn(T::Value) -> bool,
    holds: (super::polish::Hold<T>, super::polish::Hold<T>),
) -> [T; 2] {
    super::tangent::placed(super::tangent::closest_pair((a, b), from, keep, holds))
}

/// The run that `span`'s ends hold a polish to.
fn held_to<T: Decide>(span: &Span<'_, T>) -> super::polish::Hold<T> {
    span.ended().then(|| span.params())
}

/// **Whether the meeting `m` is placed within the band of every other
/// reading of it** (`pose`'s module docs, "Where the closest pair is"): the
/// closest pair of the spans within twice the band's escalation of it, along
/// both carriers, is proved to lie so near that two readings are one point
/// (`EdgePairPose::TouchSpread`). A meeting at an end of a span is that end,
/// and is not asked. Whether it stands at that pair is [`at_its_root`]'s.
///
/// # Errors
///
/// [`MeetFault::Escalated`] where the two could lie apart in the band's gap,
/// or whether a closest pair is proved is undecided, as it is where a
/// spline's least speed is (its curvature is then an enclosure with no top,
/// and so is the reading). [`Unsettled::Meter`] on
/// the spread's row where they could lie apart past the band, and on
/// `PolishRead::Placed` where no closest pair is proved: a touch, whose arc
/// is one meeting and no one point of it nearer than the next, or a crease that bends
/// by more than the angle bears.
pub(super) fn placed<T: Decide>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    m: &Meeting<T>,
    band: Band,
) -> Result<(), MeetFault> {
    let (super::Hit::On { t: s, .. }, super::Hit::On { t, .. }) = (m.on_a, m.on_b) else {
        return Ok(());
    };
    let two = T::from_f64(2.0);
    let span = band.escalate_width().at::<T>() * two;
    let (ra, rb) = (Read::of(a), Read::of(b));
    let pair = PairAt::of((&ra, s), (&rb, t));
    let off = pair
        .beside(span)
        .map_err(|gap| MeetFault::Escalated(gap.erased()))?;
    let Some(off) = off else {
        return Err(MeetFault::Unsettled(Unsettled::Meter {
            row: super::PolishRead::Placed.erased(),
        }));
    };
    super::pose::spread_held(two * off, band)
}

/// **Each member's own meeting, of the pair `(s, t)`** ([`super::own_meeting`]).
///
/// The region is [`crosses`]'s `r = 4(σ + e)/g`, which every pair in the
/// band beside this one lies within. In it the closest pair is within `off`
/// of this one ([`PairAt::beside`]), and the step of its two equations from
/// here leaves at most `K·off²/μ`, decided within the band's zero on
/// `PolishRead::Closed`. `μ = g/√2` is the least stretch of the equations.
/// `K` sums over the carriers a bound on `|C″|/|C′|²` within the region
/// (`Read::curvature_near`), and not on the curvature alone: the step is
/// taken in the parameters, so a speed that varies along a carrier counts.
///
/// # Errors
///
/// How far the place may stand from a member's closest pair, open: none is
/// proved, so that one may lie anywhere in the region, or `K·off²/μ` is past
/// the band's zero. A bound past the zero says nothing of the distance itself, so
/// it straddles with nothing at all ([`geom_core::k_stats::straddle`]), and a
/// smaller box may settle it.
pub(super) fn own_meeting<T: Decide>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    (s, t): (T, T),
    band: Band,
) -> Result<(T, Point3<T>), geom_core::Indeterminate> {
    // Asked of the scalar and never of the pair: over a box two curves can turn
    // about points that stand still, a gap apart, and cross at a moving place.
    if matches!(T::WITNESS, geom_core::Witness::Inexact) {
        return Ok((s, a.carrier().eval(s)));
    }
    let (ra, rb) = (Read::of(a), Read::of(b));
    let pair = PairAt::of((&ra, s), (&rb, t));
    let (along, two) = (pair.along(), T::from_f64(2.0));
    let e = band.escalate_width().at::<T>();
    let span = T::from_f64(4.0) * along.excess(e) / along.sine();
    let curvature = pair.curvature(span);
    let turns = super::polish::Turns::smooth(curvature);
    let within = along
        .beside(pair.gap(), turns, span)
        .map_err(geom_core::decision::Escalation::erased)?
        .map_or(span, |off| {
            curvature * off.powi(2) * two.sqrt() / along.sine()
        });
    let row = super::PolishRead::Closed;
    let settled = |distance: T| {
        geom_core::k_stats::decide_reported(row, Margin::of(distance), band)
            .map_err(geom_core::decision::Escalation::erased)
    };
    let most = settled(within)?;
    if most.sign != Sign::Zero {
        let least = settled(T::from_f64(0.0))?;
        return Err(geom_core::k_stats::straddle(row, least, most, band).erased());
    }
    let ([ds, _], _) = super::tangent::crossing(a, b, (s, t));
    let own = s + ds;
    Ok((own, a.carrier().eval(own)))
}

/// **A polished parameter at its span's end is that end**: where the
/// carrier's point at `u` is within the band of an end's point
/// ([`Span::place_param`]), `u` is that end's own parameter, so the pair
/// names the end the pair read finds and the window reads one-sided from
/// it ([`held`]). Of the two ends it takes the one whose parameter is
/// nearer `u` (`PairWalkRead::NearerEnd`, ledger row F46): on a span
/// closed on itself the place reads either end, and the far one would put
/// the pair a whole span from its pieces. The snapped parameter's place
/// is that end's ([`super::Place::End`] of the end taken), so the
/// parameter and the end the pair read reports are one: the place read at
/// `u` names the first end whose chord it found zero, which on a carrier
/// that comes back through an end's point mid-span need not be the end
/// taken. Elsewhere, and where the place is not decided, `u` as polished.
/// The place is read once, held apart with its record
/// ([`super::PlaceRead`]), for the pair read to use.
fn at_end<T: Decide>(span: &Span<'_, T>, u: T, band: Band) -> (T, super::PlaceRead) {
    let read = super::PlaceRead::of(span, u, band);
    let at_an_end = matches!(read.place, Ok(super::Place::End(_)));
    if !at_an_end {
        return (u, read);
    }
    let (t0, t1) = span.params();
    // Which end anchors the window (ledger row F46). The pair's own
    // readings decide what holds about it, at every member, and the ring and
    // the window refuse what a far anchor leaves undecided.
    let nearer_first = steer(
        PairWalkRead::NearerEnd,
        Margin::of((u - t1).abs() - (u - t0).abs()),
        "F46",
    );
    let (end, which) = match nearer_first {
        Pick::Positive | Pick::Tie => (t0, super::SpanEnd::Start),
        Pick::Negative => (t1, super::SpanEnd::Stop),
    };
    // The snapped parameter and the place name one end: the place read
    // at `u` may name the other, whose chord it tested first.
    (
        end,
        super::PlaceRead {
            place: Ok(super::Place::End(which)),
            open: read.open,
        },
    )
}

/// **What a stop's pieces hold, where their polish ran over a full knot**
/// ([`read_stop`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// A meeting that was not found before.
    Meets,
    /// None but one found before, if any.
    Nothing,
    /// Not said at this size: pieces half of it are read in their place.
    Finer,
}

impl Answer for Stop {
    fn says(self) -> Says {
        let sign = match self {
            Self::Meets => Sign::Positive,
            Self::Nothing => Sign::Negative,
            Self::Finer => Sign::Zero,
        };
        Says {
            sign,
            beside: [None, None],
        }
    }
}

/// **The stop's reading of the pieces `pa` and `pb`**, by the pair that `polish`
/// ends at from their middles, held to what it is given ([`read_polished`]). Whether
/// the pieces are settled.
///
/// **Where a full knot lies in the window about that pair, or on the polish's way,
/// what the pieces hold is one question** (`PairWalkRead::Stop`). Its attempts are the
/// pair that the polish ends at, where the way there is shown to be one stretch
/// ([`runs_over`]) if it left the pieces' own leg, and then the pair of a polish held
/// to that leg, whose nearest place can be the knot. Either answers alone, and the
/// record holds the answer and not which it was, so a box and a member of it may be
/// read one each way. The held polish may stop at the leg's end, short of a crossing on
/// the other leg by less than the band's zero: it answers a meeting only where that
/// place is held ([`placed`]). Where neither does the pieces are cut finer, whose
/// windows hold less of the jump, and at the `last` size the refusal is the leg's and
/// the record holds what the attempts left open.
fn read_stop<T: geom::StoresFoot>(
    found: &mut Found<T>,
    (ra, pa): (&Read<'_, '_, T>, Piece<T>),
    (rb, pb): (&Read<'_, '_, T>, Piece<T>),
    polish: impl Fn((T, T), (super::polish::Hold<T>, super::polish::Hold<T>)) -> [T; 2],
    (last, band): (bool, Band),
) -> bool {
    let from = (pa.mid(), pb.mid());
    let legs = |pa, pb| (ra.leg(pa), rb.leg(pb));
    let held = |(on_a, on_b): (Leg<T>, Leg<T>)| (on_a.run(ra.span), on_b.run(rb.span));
    let first = polish(from, (held_to(ra.span), held_to(rb.span)));
    let on = legs(pa, pb);
    let stayed = on.0.holds(first[0]) && on.1.holds(first[1]);
    let beside_a_knot = || {
        let pair = PairAt::of((ra, first[0]), (rb, first[1]));
        pair.met(window_span((ra, pa, first[0]), (rb, pb, first[1])))
            .2
    };
    let why = "whether a knot is near says which readings are tried, and no answer";
    if stayed && !geom_core::k_stats::step(why, beside_a_knot, |_| true) {
        #[cfg(test)]
        stop_log::record(pa, pb, first);
        return read_polished(found, (ra, pa), (rb, pb), first, (last, band));
    }
    let across = || {
        let [s, t] = [ra.round(first[0]), rb.round(first[1])];
        // On the leg that it ends on: past a seam it ran on the last knot span's
        // polynomial.
        polish((s, t), held(legs(Piece::point(s), Piece::point(t))))
    };
    let (points, refusals) = (found.points.len(), found.held.len());
    let mut kept = None;
    let ways = [Some(true), (!stayed).then_some(false), None];
    let ways = ways.into_iter().take(if last && stayed { 1 } else { 3 });
    let read = read_in_turn_with(PairWalkRead::Stop, ways, |way, _| {
        let unread = |report: Option<Found<T>>| {
            let ending = AttemptEnd::Unread;
            Ok::<_, core::convert::Infallible>(Err(Ended { ending, report }))
        };
        let Some(over) = way else {
            return if last {
                unread(None)
            } else {
                Ok(Ok(Answered::<_, ()>::bare(Stop::Finer)))
            };
        };
        let at = if stayed {
            first
        } else if over {
            across()
        } else {
            polish(from, held(on))
        };
        if over && !stayed && !runs_over((ra, pa, at[0]), (rb, pb, at[1]), band) {
            return unread(None);
        }
        let mut read = found.clone();
        if !read_polished(&mut read, (ra, pa), (rb, pb), at, (last, band)) {
            return unread(None);
        }
        let meets = read.points.len() > points;
        // A leg's end is where the hold stopped the polish, and no root of itself.
        if meets && !over && !last && !is_placed(&PairAt::of((ra, at[0]), (rb, at[1])), band) {
            return unread(None);
        }
        let strayed = read.strayed.filter(|_| found.strayed.is_none());
        let refused = read.held.get(refusals).map(|&(_, fault)| fault);
        if let Some(fault) = refused.or(strayed) {
            let (ending, report) = (fault.ending(), Some(read));
            return Ok(Err(Ended { ending, report }));
        }
        #[cfg(test)]
        stop_log::record(pa, pb, at);
        kept = Some(read);
        let answer = if meets { Stop::Meets } else { Stop::Nothing };
        Ok(Ok(Answered::bare(answer)))
    });
    let read = match read {
        Ok(read) => read,
        Err(never) => match never {},
    };
    let ended = match (read, kept) {
        (Ok(_), Some(read)) => {
            read.points[points..].iter().for_each(super::Meeting::says);
            *found = read;
            return true;
        }
        (Ok(_), None) => return false,
        (Err(ended), _) => ended,
    };
    // reader_door: refusal — neither pair answered, on no margin: the record says that the question was refused
    if matches!(ended, Unanswered::Unrecorded { .. }) {
        geom_core::k_stats::unanswered();
    }
    // reader_door: refusal — the leg's refusal is the pieces', and where its pair refused nothing the other's
    let refused = ended.into_attempts().into_iter().rev();
    if let Some(read) = refused.filter_map(|(_, refused)| refused).next() {
        *found = read;
    }
    true
}

/// **Whether the way from the pieces to the pair `(s, t)`, across a full knot, is
/// one stretch**: its window over them bounds a reach, or the two carriers part by too
/// little on the way ([`parts`]). That the pieces hold no meeting is not enough, as it
/// is for [`strayed`]: they may pass within the band's gap at the knot, which the
/// polish held to their leg reads.
fn runs_over<T: geom::StoresFoot>(
    (ra, pa, s): (&Read<'_, '_, T>, Piece<T>, T),
    (rb, pb, t): (&Read<'_, '_, T>, Piece<T>, T),
    band: Band,
) -> bool {
    let [zero, far] = [band.zero_width(), band.escalate_width()].map(|w| w.at::<T>());
    let short = || far - zero - parts((ra, pa, s), (rb, pb, t));
    geom_core::is_finite_length(window((ra, pa, s), (rb, pb, t), band).reach)
        || proved(
            PairWalkRead::OneStretch,
            Margin::of(short()),
            "the polish held to its leg is read",
        )
}

/// **The stop's reading of its polished pair `(s, t)`** of the pieces
/// `pa` and `pb` (module docs): each parameter at its span's end snapped
/// to that end with its place ([`at_end`]), the window about the pair
/// ([`window`]), and the pair read as a pair ([`Found::read_pair`]).
///
/// **The end that is snapped to can be another point than the one polished
/// to**: on a span that comes back through its own end, the nearer end by
/// parameter may be the other. Where the snapped pair strays from its pieces
/// the one that was polished to is read.
///
/// **Where neither is shown to stand for its pieces** ([`strayed`]), whatever ring
/// the pair is in, nothing is read of it, and whether anything was is the answer:
/// pieces half the size may be shown for. At the `last` size the walk cuts to, the
/// pair of spans refuses (`Found::strayed`), and the pair is read all the same: a
/// meeting that it stands on is one, though not its pieces', and a reader that
/// asks only whether the spans meet takes it from the refusal.
fn read_polished<T: geom::StoresFoot>(
    found: &mut Found<T>,
    (ra, pa): (&Read<'_, '_, T>, Piece<T>),
    (rb, pb): (&Read<'_, '_, T>, Piece<T>),
    [s, t]: [T; 2],
    (last, band): (bool, Band),
) -> bool {
    let at = |((s, on_a), (t, on_b))| {
        let bound = window((ra, pa, s), (rb, pb, t), band);
        let more = if geom_core::is_finite_length(bound.reach) {
            None
        } else {
            strayed((ra, pa, s), (rb, pb, t), band)
        };
        let candidate = super::Candidate {
            point: ra.curve().eval(s),
            ta: s,
            tb: t,
            bound: Some(bound),
            root: super::Root::Unread,
            members: bound.of_both(),
        };
        (candidate, (on_a, on_b), more)
    };
    let passed = |places, why| CandidateRead::Pair(Box::new(places)).passed(why);
    let (mut pair, mut places, mut more) = at((at_end(ra.span, s, band), at_end(rb.span, t, band)));
    if let Some(left) = more
        && !(same(pair.ta, s) && same(pair.tb, t))
    {
        let of = super::PlaceRead::of;
        let polished = at(((s, of(ra.span, s, band)), (t, of(rb.span, t, band))));
        if let Some(own) = polished.2 {
            passed(
                polished.1,
                "the snapped pair is the one that a refusal reads",
            );
            more = Some(left.then(own));
        } else {
            let snapped = core::mem::replace(&mut places, polished.1);
            passed(snapped, "the pair as polished is the one that is read");
            (pair, more) = (polished.0, None);
        }
    }
    if more.is_some() && !last {
        passed(places, "pieces half the size are read in its place");
        return false;
    }
    found.read_pair(ra.span, rb.span, pair, places, band);
    if let (Some(more), None) = (more, &found.strayed) {
        found.strayed = Some(more.rests().map_or(
            MeetFault::Unsettled(Unsettled::Meter {
                row: PairWalkRead::OneStretch.erased(),
            }),
            MeetFault::Escalated,
        ));
    }
    true
}

/// **Whether the polished pair `(s, t)` may stand for another meeting than its
/// pieces'** (`PairWalkRead::OneStretch`), where its window bounds no reach:
/// what the proofs left undecided, and `None` where it stands for its own.
///
/// A polished pair is a place that a search found. In a found meeting's ring
/// it is taken for that meeting, and nothing is read of its pieces; and a
/// refusal at it goes where a found meeting's ring holds it. No definite
/// meeting is lost so, at any member of a box, by either of two proofs:
///
/// - **The pieces hold no meeting**: no two points of them are within the zero.
///   This does not say that they pass within the band's gap, where the pair's own
///   reading says it if the polish ends at that place, as at a leg's corner
///   ([`Leg`])
///   (`work/attempts/a-piece-that-passes-in-the-bands-gap-is-settled-unread.md`).
/// - **What they hold is one stretch with the pair.** Run both parameters
///   evenly from the pair to a meeting of the pieces. The two points then part
///   by no more than the greater of the pair's own gap `g` and the meeting's
///   `z`, and how far each carrier stands from the even run along its own chord.
///   Over `w` of its parameter, to the far end of its piece at most, that is
///   `A·w²/8`, `A` a bound on `|C″|` over just those; and half the arc's length,
///   however it turns. That is short of the band's far edge.
///
/// Where the window bounds a reach its basin is proved, which holds one stretch
/// at most.
fn strayed<T: geom::StoresFoot>(
    (ra, pa, s): (&Read<'_, '_, T>, Piece<T>, T),
    (rb, pb, t): (&Read<'_, '_, T>, Piece<T>, T),
    band: Band,
) -> Option<Wanting> {
    let [zero, far] = [band.zero_width(), band.escalate_width()].map(|w| w.at::<T>());
    let why = "another proof is tried, and past the last the pieces are cut finer, or refuse";
    let mut wanting = Wanting::default();
    let mut shown = |margin: T| {
        let read = prove_one_sided(PairWalkRead::OneStretch, Margin::of(margin), why);
        wanting.note(&read);
        read.prunes(SizedPass::Positive).is_some()
    };
    let (own, route) = Wanting::reading(why, || {
        shown(far - zero - parts((ra, pa, s), (rb, pb, t)))
            || any_apart_by((ra, pa), (rb, pb), |bound| shown(bound - zero))
    });
    (!own).then(|| wanting.then(route))
}

/// The most metres that the two points part by, short of what a meeting of the
/// pieces does, on the even run from the pair `(s, t)` to it ([`strayed`]).
fn parts<T: Decide>(
    (ra, pa, s): (&Read<'_, '_, T>, Piece<T>, T),
    (rb, pb, t): (&Read<'_, '_, T>, Piece<T>, T),
) -> T {
    let gap = (ra.curve().eval(s) - rb.curve().eval(t)).norm();
    gap + ra.off_chord(pa, s) + rb.off_chord(pb, t)
}

/// **The stops' polished pairs, logged for the guard row**
/// (`tests::every_stop_polishes_to_its_pieces_least_distance`): on a test
/// thread that opens the log, each stop's two pieces and its polished
/// pair, as `f64`. `cfg(test)` compiles it out of
/// every other build.
#[cfg(test)]
mod stop_log {
    use core::cell::RefCell;

    use geom_core::Decide;

    use super::Piece;

    /// A stop: its pieces' bounds on each carrier and its polished pair.
    pub(super) type Stop = ((f64, f64), (f64, f64), (f64, f64));

    std::thread_local! {
        static STOPS: RefCell<Option<Vec<Stop>>> = const { RefCell::new(None) };
        static WALKS: RefCell<Vec<Walk>> = const { RefCell::new(Vec::new()) };
    }

    /// A walk: the knot spans its two spans run over, and the pairs of
    /// pieces it read.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) struct Walk {
        pub(super) knot_spans: usize,
        pub(super) read: usize,
    }

    pub(super) fn walked(walk: Walk) {
        WALKS.with(|log| log.borrow_mut().push(walk));
    }

    /// The walks this thread made since it was last asked.
    pub(super) fn walks() -> Vec<Walk> {
        WALKS.with(core::cell::RefCell::take)
    }

    /// The stops `f` makes on this thread.
    pub(super) fn during(f: impl FnOnce()) -> Vec<Stop> {
        STOPS.with(|log| *log.borrow_mut() = Some(Vec::new()));
        f();
        STOPS
            .with(|log| log.borrow_mut().take())
            .unwrap_or_default()
    }

    pub(super) fn record<T: Decide>(pa: Piece<T>, pb: Piece<T>, [s, t]: [T; 2]) {
        // The rows run at `f64`, whose value its `Debug` spells; another
        // scalar logs its enclosure's middle, or NaN.
        let mid = |x: T| {
            x.enclosure_probe().map_or_else(
                || format!("{x:?}").parse().unwrap_or(f64::NAN),
                |(l, h)| 0.5 * (l + h),
            )
        };
        STOPS.with(|log| {
            if let Some(stops) = log.borrow_mut().as_mut() {
                stops.push((
                    (mid(pa.a), mid(pa.b)),
                    (mid(pb.a), mid(pb.b)),
                    (mid(s), mid(t)),
                ));
            }
        });
    }
}

/// **Whether `u` is held at an end of `span`**: `u` is exactly one of
/// the span's end parameters (`PairWalkRead::HeldEnd`), and the span
/// has ends. Read as which side of `u` the span lies on, from the order
/// of the span's two ends
/// (`PairWalkRead::SpanOrder`, asked only at an end); `None` at no
/// end, on an endless span, and where the order is not decided.
pub(super) fn held<T: Decide>(span: &Span<'_, T>, u: T) -> Option<ParamSide> {
    if !span.ended() {
        return None;
    }
    let at = |end: T| super::compare(PairWalkRead::HeldEnd, u, end) == Some(Sign::Zero);
    let (t0, t1) = span.params();
    let first = if at(t0) {
        true
    } else if at(t1) {
        false
    } else {
        return None;
    };
    let rising = match super::compare(PairWalkRead::SpanOrder, t0, t1)? {
        Sign::Negative => true,
        Sign::Positive => false,
        Sign::Zero => return None,
    };
    Some(if first == rising {
        ParamSide::Above
    } else {
        ParamSide::Below
    })
}

/// Whether the pieces `pa` of `a` and `pb` of `b` are definitely apart
/// (module docs).
fn pieces_apart<T: Decide>(
    a: (&Read<'_, '_, T>, Piece<T>),
    b: (&Read<'_, '_, T>, Piece<T>),
    band: Band,
) -> bool {
    any_apart_by(a, b, |bound| surely(PairWalkRead::Clear, bound, band))
}

/// Whether `clear` holds of a lower bound on the distance between the pieces
/// `pa` of `a` and `pb` of `b` (module docs), each read in turn until one does.
fn any_apart_by<T: Decide>(
    (a, pa): (&Read<'_, '_, T>, Piece<T>),
    (b, pb): (&Read<'_, '_, T>, Piece<T>),
    mut clear: impl FnMut(T) -> bool,
) -> bool {
    let ((qa, da), (qb, db)) = (a.curve().ders1(pa.mid()), b.curve().ders1(pb.mid()));
    let gap = qa - qb;
    let dist = gap.norm();
    if clear(dist - a.reach(pa) - b.reach(pb)) {
        return true;
    }
    let (ha, hb) = (pa.half(), pb.half());
    let bend = (a.accel_over(pa) * ha.powi(2) + b.accel_over(pb) * hb.powi(2)) * T::from_f64(0.5);
    // `|D| ≥ |n·D|` for every unit `n`: along the gap, and across each
    // piece's tangent, where two near-parallel pieces read their
    // separation rather than their offset along it.
    let across = |d: Vec3<T>| gap - d * (gap.dot(d) / d.dot(d));
    [gap, across(da), across(db)].into_iter().any(|n| {
        let n = n.normalize();
        clear(n.dot(gap).abs() - n.dot(da).abs() * ha - n.dot(db).abs() * hb - bend)
    })
}

/// A witness point, whether the first span is the one it was read on, and
/// its parameter there.
type Witness<T> = (Point3<T>, bool, T);

/// **The witness points** (module docs): each span's middle, and the
/// points halfway from each of its ends to the feet on it of the other
/// span's ends that lie inside it ([`Span::witness_params`]), each with its
/// span (`true` the first) and its parameter there.
fn witnesses<T: geom::StoresFoot>(
    ra: &Read<'_, '_, T>,
    rb: &Read<'_, '_, T>,
    band: Band,
) -> Result<Vec<Witness<T>>, geom_core::bisect::Exhausted> {
    let mut points = Vec::new();
    for (r, other, first) in [(ra, rb, true), (rb, ra, false)] {
        let mut ends = Vec::new();
        for (_, q) in other.span.ends() {
            ends.extend(polished_feet(r, q, band)?);
        }
        points.extend(
            r.span
                .witness_params(ends, band)
                .into_iter()
                .map(|t| (r.curve().eval(t), first, t)),
        );
    }
    Ok(points)
}

/// The tangency floor of the piece `pa` of `a` against `pb` of `b` in
/// metres, on the curvature each has there: two curves that turn sharply
/// elsewhere and run side by side here part as slowly as their flat
/// stretches do, and a floor read off the sharpest turn would cut them
/// past the size any bound clears. Not finite where a piece bounds no
/// finite curvature.
fn floor<T: Decide>(
    (a, pa): (&Read<'_, '_, T>, Piece<T>),
    (b, pb): (&Read<'_, '_, T>, Piece<T>),
    band: Band,
) -> T {
    geom_core::bisect::tangency_floor(
        T::one() / (a.curvature_over(pa) + b.curvature_over(pb)),
        band.escalate_width(),
    )
}

/// **Whether two splines are one curve over the parameters `(lo, hi)`**,
/// read on their nets: one knot vector, equal weights, and every pair of
/// control points whose basis function lives over the interval within the
/// band's zero (`PairWalkRead::OneSpline`).
///
/// The bound is [`crate::one_net`]'s: over the interval the two curves stay
/// within the farthest pair of each other, at one parameter. `Nᵢ` lives on
/// `[uᵢ, uᵢ₊ₚ₊₁]`, so a control point whose support is not decided clear of
/// the interval is read. The converse does not hold (one curve has many
/// nets), so a `false` claims nothing and the walk reads the pair.
///
/// # Errors
///
/// The band's escalation, where the farthest pair does not decide.
fn one_spline_over<T: Decide>(
    (a, b): (&Curve3<T>, &Curve3<T>),
    (lo, hi): (T, T),
    band: Band,
) -> Result<bool, MeetFault> {
    let (Some(p), Some(q)) = (a.whole_net(), b.whole_net()) else {
        return Ok(false);
    };
    let knots = p.knot_values().values();
    let degree = p.knot_values().degree();
    let meets_the_interval = |i: usize| {
        let ends_before = super::compare(PairWalkRead::SplineSupport, knots[i + degree + 1], lo);
        let starts_after = super::compare(PairWalkRead::SplineSupport, knots[i], hi);
        !(matches!(ends_before, Some(Sign::Negative | Sign::Zero))
            || matches!(starts_after, Some(Sign::Positive | Sign::Zero)))
    };
    let far = crate::one_net::farthest_pair(
        (p.control().iter().zip(q.control()).enumerate())
            .filter(|&(i, _)| meets_the_interval(i))
            .map(|(_, (&u, &v))| (u, v)),
    );
    let read = decide(PairWalkRead::OneSpline, Margin::of(far), band)
        .map_err(geom_core::decision::Escalation::erased)?;
    Ok(read == Sign::Zero)
}

/// Whether two carriers are splines on one basis: one degree, equal knots
/// and equal weights, read exactly.
fn one_basis<T: Decide>(a: &Curve3<T>, b: &Curve3<T>) -> bool {
    if (a.kind(), b.kind()) != (CurveKind::Nurbs, CurveKind::Nurbs) {
        return false;
    }
    let (Some(p), Some(q)) = (a.whole_net(), b.whole_net()) else {
        return false;
    };
    p.same_basis(q, same)
}

/// **The parameters two spans of one basis have in common**, `(lo, hi)`
/// rising: an interval whose middle lies inside both spans, clear of all
/// four ends. `None` where they share none, or where that is not decided:
/// the spans are then read as any two are, and nothing escalates from
/// asking.
fn common<T: Decide>(a: &Span<'_, T>, b: &Span<'_, T>, band: Band) -> Option<(T, T)> {
    if a.ended() != b.ended() || !one_basis(a.carrier(), b.carrier()) {
        return None;
    }
    let below = |s: T, t: T| super::compare(PairWalkRead::Common, s, t);
    let rising = |s: &Span<'_, T>| {
        let (t0, t1) = s.params();
        match below(t0, t1)? {
            Sign::Negative => Some((t0, t1)),
            Sign::Positive => Some((t1, t0)),
            Sign::Zero => None,
        }
    };
    let ((a0, a1), (b0, b1)) = (rising(a)?, rising(b)?);
    let lo = if below(a0, b0)? == Sign::Negative {
        b0
    } else {
        a0
    };
    let hi = if below(a1, b1)? == Sign::Positive {
        b1
    } else {
        a1
    };
    let mid = geom::mid_param(lo, hi);
    // Two spans with no ends are each a closed curve from its start round to
    // its start: one interval, or a turn cut at two places, which the walk
    // reads.
    let whole = below(a0, b0)? == Sign::Zero && below(a1, b1)? == Sign::Zero;
    let shared = (a.ended() || whole)
        && below(lo, hi)? == Sign::Negative
        && inside(a, mid, band) == Some(true)
        && inside(b, mid, band) == Some(true);
    shared.then_some((lo, hi))
}

/// Whether the parameter `t` lies inside `span`, clear of its ends: `None`
/// where its place is not decided.
fn inside<T: Decide>(span: &Span<'_, T>, t: T, band: Band) -> Option<bool> {
    let place = place_choosing(span, t, band).ok()?;
    Some(place == super::Place::Inside)
}

/// **A parameter's place, read to choose a road**: off the record, since the
/// road taken reads its own (ledger row F84). A shared run's witness reads its
/// two places again, and a part of one is read by its leaving or its returns.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the road that the place chooses reads by its own record (ledger row F84)"
)]
fn place_choosing<T: Decide>(
    span: &Span<'_, T>,
    t: T,
    band: Band,
) -> Result<super::Place, geom_core::Indeterminate> {
    geom_core::k_stats::sealed(|| span.place_param(t, band)).dropped_under("F84")
}

/// **Two spans of one spline that share parameters** ([`common`],
/// [`one_spline_over`]): C5's shared run, and every meeting beside it.
///
/// The run is one meeting on each span: the common interval, everywhere on
/// the other. What is left of either span lies outside it, and a spline may
/// cross itself there, which no conic does; so each part of each span
/// outside the interval is walked against the whole other span. A meeting
/// with both parameters inside the interval is on the run on both spans, and
/// is the run's. A part meets the run where it was cut, and that meeting is
/// the run's too, but not the crossing of a part that comes back to the
/// cut's point ([`beside_the_run`]); one in a stretch with it escalates, as
/// two meetings in any stretch do.
///
/// The witness is the interval's middle, the pair `(t, t)` read as that pair
/// ([`Found::read_pair`]) with no foot: at an enclosure a foot is a number a
/// search found, and the two copies' difference there is no identity.
///
/// `None`, and the walk reads the pair, where the spans share no parameters
/// or are not one curve over them. **Not shown leaves nothing beside the walk's
/// answer**, unlike two conics or two spirics: only two that share a run are said
/// to be one spline, so a member that says so meets the other along it, and the
/// walk over the box finds that or refuses. A net that does not decide refuses.
///
/// # Errors
///
/// The net's in-band reading, or a part's refusal, with what was decided.
fn one_spline_run<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> Result<Option<Meetings<T>>, MeetRefusal<T>> {
    let Some(over) = common(a, b, band) else {
        return Ok(None);
    };
    if !one_spline_over((a.carrier(), b.carrier()), over, band)? {
        return Ok(None);
    }
    let run = SharedRun {
        on_a: over,
        on_b: over,
        sense: super::Sense::Same,
    };
    run_and_beside((a, b), run, band).map(Some)
}

/// **Where two spans are one curve**: the parameters of each, `(lo, hi)`
/// rising, that the run lies over, and whether the two parameters rise
/// together. One affine map takes the one interval onto the other.
#[derive(Clone, Copy)]
struct SharedRun<T> {
    on_a: (T, T),
    on_b: (T, T),
    sense: super::Sense,
}

/// **C5's shared run, and every meeting beside it**: what
/// [`one_spline_run`] says of its interval, of a run read in step
/// ([`in_step_run`]) too. The witness is the pair of the two intervals'
/// middles, which the map between them pairs.
///
/// # Errors
///
/// A part's refusal, with what was decided.
fn run_and_beside<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    run: SharedRun<T>,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    let SharedRun { on_a, on_b, sense } = run;
    let ta = geom::mid_param(on_a.0, on_a.1);
    let tb = geom::mid_param(on_b.0, on_b.1);
    let witness = super::Candidate {
        point: a.carrier().eval(ta),
        ta,
        tb,
        bound: None,
        root: super::Root::Own,
        members: [Members::Enclosed; 2],
    };
    let places = (
        super::PlaceRead::of(a, ta, band),
        super::PlaceRead::of(b, tb, band),
    );
    let mut run = Found::default();
    run.read_pair(a, b, witness, places, band);
    let mut met = run.finish(a, b, Some(sense), band)?;
    let (mut beside, mut fault, mut unplaced) = (Vec::new(), None, false);
    for (own, other, over, first) in [(a, b, on_a, true), (b, a, on_b, false)] {
        let (points, refused, off) = beside_the_run((own, other), (over, sense), band);
        fault = fault.or(refused);
        unplaced |= off;
        for m in points {
            let m = if first { m } else { m.swapped() };
            match super::ring(super::points_of(&beside), m.point, band) {
                super::Ring::In(_) => {}
                super::Ring::Out => beside.push(m),
                super::Ring::Open(open) => {
                    fault = fault.or(Some(MeetFault::Escalated(open.stands())));
                }
            }
        }
    }
    met.beside = beside.into();
    match fault {
        None => Ok(met),
        Some(fault) => Err(MeetRefusal {
            fault,
            found: met.points,
            unplaced,
            shared: met.shared,
            beside: met.beside,
        }),
    }
}

/// The meetings of `other` with the parts of `own` outside `(lo, hi)`, its
/// parameters that the two share a run over, `sense` as the run's
/// ([`SharedRun`]); the first refusal a part met, and
/// whether a part met `other` at a point no reading places
/// ([`MeetRefusal::unplaced`]).
///
/// A part meets the run at its cut, and that meeting is the run's. The walk
/// reads one meeting at a point, so a part that comes back to the cut's
/// point at another parameter has its crossing there read as the cut's:
/// those are read apart ([`returns`]), and the walk's at the cut dropped.
fn beside_the_run<T: geom::StoresFoot>(
    (own, other): (&Span<'_, T>, &Span<'_, T>),
    ((lo, hi), sense): ((T, T), super::Sense),
    band: Band,
) -> (Vec<Meeting<T>>, Option<MeetFault>, bool) {
    use super::SpanEnd::{Start, Stop};
    // A closed curve shares all of itself ([`common`]).
    if !own.ended() {
        return (Vec::new(), None, false);
    }
    let falls = |s: &Span<'_, T>| {
        let (t0, t1) = s.params();
        super::compare(PairWalkRead::Common, t0, t1) == Some(Sign::Positive)
    };
    // Each part's cut, the end of the interval nearer the end it keeps. The
    // interval ends there because the other span does ([`common`]), at the
    // end this names.
    let (near_start, near_stop) = if falls(own) { (hi, lo) } else { (lo, hi) };
    let together = sense == super::Sense::Same;
    let (at_start, at_stop) = if (falls(own) == falls(other)) == together {
        (Start, Stop)
    } else {
        (Stop, Start)
    };
    let (mut out, mut refused, mut unplaced) = (Vec::new(), None, false);
    for (keep, at, cut, on_other) in [
        (Start, near_start, Stop, at_start),
        (Stop, near_stop, Start, at_stop),
    ] {
        let part = own.cut(keep, at);
        // The run reaches this end: no part is left past it. The end's
        // point alone does not say so, since a part that closes on itself
        // starts at the point it was cut at.
        if place_choosing(own, at, band) == Ok(super::Place::End(keep)) {
            match leaves(&part, at, band) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(fault) => {
                    refused = refused.or(Some(fault));
                    continue;
                }
            }
        }
        for back in returns(&part, (keep, at), on_other, band) {
            match back {
                Ok(m) => out.push(m),
                Err(fault) => refused = refused.or(Some(fault)),
            }
        }
        let points = match walked(&part, other, Runs::Refused, band) {
            Ok(met) => met.points,
            Err(refusal) => {
                refused = refused.or(Some(refusal.fault));
                unplaced |= refusal.unplaced;
                refusal.found
            }
        };
        out.extend(
            points
                .into_iter()
                .filter(|m| !matches!(m.on_a, super::Hit::End(end) if end == cut)),
        );
    }
    (out, refused, unplaced)
}

/// **Whether `part` leaves the point it was cut at**, the parameter `at`:
/// asked of a part whose kept end lies at that point too, which is a loop,
/// or no part at all.
///
/// It leaves where its middle, or else some piece of it ([`near_runs`]), is
/// decided clear of the point. It stays where every piece lies short of the
/// band's far edge: nothing there reads apart from the cut. Neither is
/// decided where the middle, or with no piece clear some piece, may lie past
/// that edge and may not (`PairWalkRead::Part`): over a box, a loop at some
/// members and no part at others. The middle is asked first, since a middle
/// that straddles leaves the pieces nothing to decide cheaply.
///
/// [`returns`] walks the pieces of a part that leaves again: the middle
/// mostly answers with none walked, so there is mostly none to hand on.
///
/// # Errors
///
/// That straddle, and the piece walk's budget.
pub(super) fn leaves<T: Decide>(part: &Span<'_, T>, at: T, band: Band) -> Result<bool, MeetFault> {
    use super::FarEdge::{Open, Past, Short};
    let (q, (t0, t1)) = (part.carrier().eval(at), part.params());
    let middle = part.carrier().eval(geom::mid_param(t0, t1));
    let row = PairWalkRead::Part;
    match super::far_edge(row, Margin::norm3(middle - q), band) {
        Past(_) => return Ok(true),
        Open(open) => return Err(MeetFault::Escalated(open.stands())),
        Short(_) => {}
    }
    let Ok(runs) = near_runs(part, q, band) else {
        return Err(MeetFault::Unsettled(Unsettled::Exhausted));
    };
    let [run] = runs.as_slice() else {
        return Ok(true);
    };
    if run.at_end != [true, true] {
        return Ok(true);
    }
    match super::far_edge(row, Margin::of(run.ceiling), band) {
        Short(_) => Ok(false),
        Open(open) => Err(MeetFault::Escalated(open.stands())),
        // A piece may reach past the edge, and none is clear of the point.
        Past(ceiling) => {
            let floor = decide_reported(PairWalkRead::FootClear, Margin::of(run.floor), band)
                .map_err(geom_core::decision::Escalation::erased)?;
            Err(MeetFault::Escalated(
                straddle(row, floor, ceiling, band).erased(),
            ))
        }
    }
}

/// **Where a part comes back to the point it was cut at**: `part` runs from
/// its `keep` end to its cut, the parameter `at`, which is the end `other`
/// begins to share the curve at. A parameter of the part other than the cut
/// whose point is the cut's is a crossing of the curve with itself there,
/// one of its parameters outside the run: a meeting of the part with
/// `other`'s end.
///
/// Every such parameter lies in a run of pieces the cut's point may rest on
/// ([`near_runs`]). The run that ends at the cut is the cut's own; each
/// other is read by [`return_in`], one answer for each, so one that refuses
/// hides none of the rest. The piece walk's budget is the one refusal.
fn returns<T: geom::StoresFoot>(
    part: &Span<'_, T>,
    (keep, at): (super::SpanEnd, T),
    on_other: super::SpanEnd,
    band: Band,
) -> Vec<Result<Meeting<T>, MeetFault>> {
    // A run's ends as the part's: the kept one, and the cut.
    let (kept, cut) = match keep {
        super::SpanEnd::Start => (0, 1),
        super::SpanEnd::Stop => (1, 0),
    };
    match near_runs(part, part.carrier().eval(at), band) {
        Ok(runs) => runs
            .into_iter()
            .filter(|run| !run.at_end[cut])
            .map(|run| {
                let keep = run.at_end[kept].then_some(keep);
                return_in(part, (at, on_other), &run, keep, band)
            })
            .collect(),
        Err(geom_core::bisect::Exhausted) => {
            vec![Err(MeetFault::Unsettled(Unsettled::Exhausted))]
        }
    }
}

/// The return of `part` to its cut's point in one run of pieces
/// ([`returns`]), `on_other` the cut on the other span and `keep` the kept
/// end where the run begins there: that end where its point is the cut's,
/// and otherwise the point's foot held to the run, on the carrier by its own
/// certificate ([`geom::curves::Foot::on_carrier`]).
///
/// **A run is never read as no return.** A kept piece is one no reading
/// cleared of the point, and a foot off it decides nothing of the rest of
/// the run: over a box no search may have proved it a foot, and it can lie
/// anywhere in the run. So a foot decided off the point leaves the run's
/// distance between its pieces' floor and that gap, and escalates: on the
/// floor's own reading where that lies in the band's gap
/// (`PairWalkRead::FootClear`), as a near miss just past the band does at
/// `f64`, and otherwise as the two bounds' straddle
/// (`PairWalkRead::ReturnApart`), as over a box.
///
/// The run is one question, `PairWalkRead::Return`, asked once, with the
/// search for the foot inside it: the record holds where the point comes
/// back ([`Back`]) and none of the readings.
///
/// # Errors
///
/// That straddle; the kept end's chord, the foot's gap or the pieces' floor
/// in the band's gap; and a foot on the point that nothing certifies.
fn return_in<T: geom::StoresFoot>(
    part: &Span<'_, T>,
    (at, on_other): (T, super::SpanEnd),
    run: &NearRun<T>,
    keep: Option<super::SpanEnd>,
    band: Band,
) -> Result<Meeting<T>, MeetFault> {
    let carrier = part.carrier();
    let on_b = super::Hit::End(on_other);
    let back = geom_core::k_stats::ask(
        PairWalkRead::Return,
        || return_steps(part, carrier.eval(at), run, keep, band),
        MeetFault::ending,
    )?;
    Ok(match (back.answer, back.value) {
        (Back::Kept(end), _) => {
            let kept = super::Hit::End(end);
            Meeting {
                point: carrier.eval(part.at(kept)),
                on_a: kept,
                on_b,
                kind: super::MeetingKind::AtEnd,
            }
        }
        (Back::On { .. }, Some((t, margin, members))) => Meeting {
            point: carrier.eval(t),
            on_a: super::Hit::On { t, margin, members },
            on_b,
            kind: super::MeetingKind::AtEnd,
        },
        (Back::On { .. }, None) => {
            unreachable!("the door holds an answer to the value it carries")
        }
    })
}

/// Each run of the part `(cut, stop)` of `carrier` that comes back to its
/// cut's point ([`returns`]), as its return and the verdicts its question
/// recorded, in order.
#[cfg(test)]
#[allow(clippy::panic, clippy::type_complexity)]
pub(super) fn return_records<T: geom::StoresFoot>(
    carrier: &Curve3<T>,
    (cut, stop): (T, T),
) -> Vec<(
    Result<Meeting<T>, MeetFault>,
    Vec<(geom_core::Predicate, Sign)>,
)> {
    let band = Band::linear(geom_core::Tol::witness()).unwrap_or_else(|e| panic!("{e:?}"));
    let part = Span::new(carrier, (cut, stop));
    let runs = near_runs(&part, carrier.eval(cut), band).unwrap_or_else(|_| panic!("in budget"));
    runs.into_iter()
        .filter(|run| !run.at_end[0])
        .map(|run| {
            let on_other = super::SpanEnd::Start;
            let frame = geom_core::k_stats::Bracket::open();
            let met = return_in(&part, (cut, on_other), &run, None, band);
            let log = frame.finish().verdicts;
            let log = log.iter().map(|v| (v.predicate, v.sign)).collect();
            (met, log)
        })
        .collect()
}

/// Where a run comes back to its cut's point ([`return_in`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Back {
    /// At the part's kept end.
    Kept(super::SpanEnd),
    /// Inside the run, at a parameter the carrier's reading certifies, and
    /// whether that is a restart's ([`geom::OnCarrier::On`]).
    On { restarted: bool },
}

impl Answer for Back {
    fn says(self) -> Says {
        let beside = match self {
            Self::Kept(super::SpanEnd::Start) => {
                Some((PairWalkRead::ReturnEnd.erased(), Sign::Negative))
            }
            Self::Kept(super::SpanEnd::Stop) => {
                Some((PairWalkRead::ReturnEnd.erased(), Sign::Positive))
            }
            Self::On { .. } => Some((PairWalkRead::ReturnEnd.erased(), Sign::Zero)),
        };
        let restarted = matches!(self, Self::On { restarted: true });
        Says {
            sign: Sign::Zero,
            beside: [
                beside,
                restarted.then_some((geom::CarrierRead::OnRestarted.erased(), Sign::Positive)),
            ],
        }
    }

    fn carries(self) -> bool {
        matches!(self, Self::On { .. })
    }
}

/// [`return_in`]'s readings, one after the other, of the cut's point `q`.
fn return_steps<T: geom::StoresFoot>(
    part: &Span<'_, T>,
    q: Point3<T>,
    run: &NearRun<T>,
    keep: Option<super::SpanEnd>,
    band: Band,
) -> Result<Answered<Back, (T, MarginDiag, Members)>, MeetFault> {
    let carrier = part.carrier();
    if let Some(keep) = keep {
        let point = carrier.eval(part.at(super::Hit::End(keep)));
        let chord = Margin::norm3(point - q);
        if decide(SpanRead::EndChord, chord, band)
            .map_err(geom_core::decision::Escalation::erased)?
            == Sign::Zero
        {
            return Ok(Answered::bare(Back::Kept(keep)));
        }
    }
    let foot = carrier.foot_within(q, run.ends, run.first, band);
    let gap = decide_reported(MeetRead::PairGap, Margin::of(foot.gap()), band)
        .map_err(geom_core::decision::Escalation::erased)?;
    if gap.sign == Sign::Zero {
        // The carrier's own certificate names the parameter: this foot where
        // it was admitted, and where not a foot it found from another place,
        // which is a return of this run only inside it.
        //
        // Its reach decides nothing here, and goes with the place. `On` holds
        // it, with the gap, in the zero along the carrier, so another
        // candidate's point is within the zero of `q` too, on a piece that no
        // reading cleared: it is in this run, and the meeting named here is that
        // one to the zero. Round a clamped loop the way can cross the seam,
        // whose two sides are two runs: a foot of this run is held to it, and
        // the other side's is the other run's.
        let beyond =
            |s: T, t: T| super::compare(PairWalkRead::ReturnRun, s, t) == Some(Sign::Negative);
        let (lo, hi) = (run.ends.0.min(run.ends.1), run.ends.0.max(run.ends.1));
        if let OnCarrier::On { t, margin, reach } = foot.on_carrier(band)? {
            let restarted = matches!(t, geom::FootParam::Restarted(_));
            let t = t.recorded();
            if !beyond(t, lo) && !beyond(hi, t) {
                let at = (t, margin, Members::of_search(reach));
                return Ok(Answered::with(Back::On { restarted }, at));
            }
        }
        return Err(MeetFault::Unsettled(Unsettled::Meter {
            row: PairWalkRead::Return.erased(),
        }));
    }
    let floor = decide_reported(PairWalkRead::FootClear, Margin::of(run.floor), band)
        .map_err(geom_core::decision::Escalation::erased)?;
    Err(MeetFault::Escalated(
        straddle(PairWalkRead::ReturnApart, floor, gap, band).erased(),
    ))
}

/// **The meetings of `a` and `b` by the walk** (module docs).
///
/// # Errors
///
/// [`MeetRefusal`] carrying the meetings found: [`MeetFault::Escalated`]
/// where a point read stayed in the band, [`Unsettled::Exhausted`] past
/// the piece budget.
pub(super) fn meet<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    let one = super::one_spiric::one_curve(a.carrier(), b.carrier(), band);
    if let Some(sense) = one.sense {
        return super::one_spiric::meet(a, b, sense, band);
    }
    if let Some(met) = one_spline_run(a, b, band)? {
        return Ok(met);
    }
    if let Some(met) = one_spline_run_back(a, b, band)? {
        return Ok(met);
    }
    let met = walked(a, b, Runs::Read, band);
    // What the reading above left open: the walk refuses for want of it, and
    // where it answers, the two are said to be two curves and a member may read
    // them one.
    let _left = match &met {
        Err(_) => one.wanting.rests(),
        Ok(met) if met.shared.is_none() => one.members.rests(),
        Ok(_) => None,
    };
    met
}

/// **[`one_spline_run`] of `a` and `b` run back** ([`Span::run_back`]): two
/// halves of one cut hold its edge on one net, each running its own way.
/// The net read backwards on its negated knots is exact
/// ([`Curve3::reversed`]), so the reading is the one the two spans get on
/// one basis. Each parameter on `b` is negated back, and each end of `b` is
/// the other one.
///
/// # Errors
///
/// As [`one_spline_run`].
fn one_spline_run_back<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> Result<Option<Meetings<T>>, MeetRefusal<T>> {
    if !matches!(b.carrier(), Curve3::Nurbs(_)) {
        return Ok(None);
    }
    let back = b.carrier().reversed();
    let forward = |m: Meeting<T>| Meeting {
        on_b: match m.on_b {
            super::Hit::On { t, margin, members } => super::Hit::On {
                t: T::zero() - t,
                margin,
                members,
            },
            super::Hit::End(super::SpanEnd::Start) => super::Hit::End(super::SpanEnd::Stop),
            super::Hit::End(super::SpanEnd::Stop) => super::Hit::End(super::SpanEnd::Start),
        },
        ..m
    };
    let all = |points: Vec<Meeting<T>>| points.into_iter().map(forward).collect::<Vec<_>>();
    // The run was read `Same` against `b` run back.
    let turned = |shared: Option<super::Sense>| shared.map(|_| super::Sense::Opposite);
    match one_spline_run(a, &b.run_back(&back), band) {
        Ok(met) => Ok(met.map(|met| Meetings {
            shared: turned(met.shared),
            points: all(met.points),
            beside: all(met.beside.into()).into(),
            took_in: (met.took_in.iter())
                .map(|&(k, m)| (k, forward(m)))
                .collect(),
            undecided: met.undecided,
        })),
        Err(refusal) => Err(MeetRefusal {
            fault: refusal.fault,
            found: all(refusal.found),
            unplaced: refusal.unplaced,
            shared: turned(refusal.shared),
            beside: all(refusal.beside.into()).into(),
        }),
    }
}

/// The pieces [`runs_on`] reads of a run: enough for two spans whose
/// parameters keep step, which one piece shows, and for a run some tens of
/// touches long.
// work-bound: construction — the run is not shown, and the walk reads the pair by its own bisection
const RUN_PIECES: usize = 64;

/// **Whether `a` runs on `b` for a length**, every point of the run shown
/// within the band's zero of `b`, between two of `ends`: a parameter on each
/// span for each end of either and its feet on the other, held to it, since a
/// run starts and stops at an end.
///
/// **Such a pair is refused where [`in_step_run`] does not read the run**,
/// whatever else its spans do: the bisection has nothing to add. The run's two
/// ends are meetings, farther apart than a ring joins. However many more are
/// found between them, some two next along `a` have the point halfway between
/// them within the zero band of `b`, and two meetings that no point parts are
/// one stretch's (`stretches`).
///
/// **What shows it.** `u ∈ [0, 1]` runs both spans' parameters in step from
/// one end of the run to the other. `D(u)`, the way from the one point to
/// the other, falls off its chord over a piece by at most the two
/// accelerations' `|C″|·h²/8`, so it is no longer than at the piece's ends
/// and that. A middle off the zero band answers `false`, as does a run past
/// [`RUN_PIECES`]: `false` claims nothing, and the walk reads the pair.
fn runs_on<T: Decide>(
    a: &Read<'_, '_, T>,
    b: &Read<'_, '_, T>,
    ends: &[(T, T)],
    band: Band,
) -> bool {
    let zero = |gap: T| came_out(PairWalkRead::Run, gap, Sign::Zero, band);
    let runs = |(s0, t0): (T, T), (s1, t1): (T, T)| {
        let (ds, dt) = (s1 - s0, t1 - t0);
        let on_a = |u: T| a.curve().eval(s0 + ds * u);
        let long = (on_a(T::one()) - on_a(T::zero())).norm()
            - band.escalate_width().at::<T>() * T::from_f64(4.0);
        if !surely(PairWalkRead::RunLength, long, band) {
            return false;
        }
        let gap = |u: T| (on_a(u) - b.curve().eval(t0 + dt * u)).norm();
        let over = |a: T, b: T| Piece { a, b, depth: 0 };
        let (accel_a, accel_b) = (a.accel_over(over(s0, s1)), b.accel_over(over(t0, t1)));
        let bend = (accel_a * ds.powi(2) + accel_b * dt.powi(2)) * T::from_f64(0.125);
        let mut budget = Budget::new(RUN_PIECES);
        let walk = bisect_within([(T::zero(), T::one())], &mut budget, |(l, r)| {
            let m = geom::mid_param(l, r);
            if zero(gap(l).max(gap(r)) + bend * (r - l).powi(2)) {
                Step::Settled
            } else if zero(gap(m)) {
                Step::Halve([(l, m), (m, r)])
            } else {
                Step::Stop(())
            }
        });
        matches!(walk, Ok(None))
    };
    (ends.iter().enumerate()).any(|(k, &x)| ends[k + 1..].iter().any(|&y| runs(x, y)))
}

/// What [`walked`] does with a run that it finds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Runs {
    /// Reads it ([`in_step_run`]): the two whole spans.
    Read,
    /// Refuses it: a part beside a run already read, whose answer has no
    /// place for a second.
    Refused,
}

/// The control points that [`in_step`] may bring two nets to.
// work-bound: cap — the reading claims nothing, and the walk goes on to its own refusal
const STEP_POINTS: usize = 4096;

/// **The stretch over which `a` and `b` are one curve on two nets**, a line
/// being a spline of degree one: from one of `ends` to another, a parameter on
/// each span for each end of either and its feet on the other, the two run in
/// step within the band's zero ([`in_step`]). `None` where none is shown,
/// which claims nothing.
///
/// Each of the two is a line or a clamped spline with ends. A run ends where
/// either edge does, or where two splines part at a knot, and one of those is
/// not found.
///
/// **A run has a length**: its chord is past the band by the two meetings at
/// its ends (`PairWalkRead::RunLength`), so two edges that cross beside an end
/// are none. A run that closes on itself has no chord, and is not found. A
/// stretch taken onto a point of the other edge, or onto one the wrong way
/// round, needs no rule: an end of its chord is then half the chord or more
/// from its partner, and [`in_step`]'s bound is no less.
///
/// # Errors
///
/// The gap in the band, over the first stretch where it is. The walk may still
/// settle the pair, and it is the refusal only where that does not.
fn in_step_run<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    ends: &[(T, T)],
    band: Band,
) -> Result<Option<SharedRun<T>>, MeetFault> {
    let nets = |s: &Span<'_, T>| {
        s.ended() && matches!(s.carrier().kind(), CurveKind::Line | CurveKind::Nurbs)
    };
    if !(nets(a) && nets(b)) {
        return Ok(None);
    }
    for (k, &x) in ends.iter().enumerate() {
        for &y in &ends[k + 1..] {
            let ((s0, t0), (s1, t1)) = if shown_before(x.0, y.0) {
                (x, y)
            } else if shown_before(y.0, x.0) {
                (y, x)
            } else {
                continue;
            };
            let (on_b, sense) = if shown_before(t1, t0) {
                ((t1, t0), super::Sense::Opposite)
            } else {
                ((t0, t1), super::Sense::Same)
            };
            let on_a = (s0, s1);
            let chord = (a.carrier().eval(s1) - a.carrier().eval(s0)).norm();
            let long = chord - band.escalate_width().at::<T>() * T::from_f64(4.0);
            if !surely(PairWalkRead::RunLength, long, band) {
                continue;
            }
            // The two middles are a pair of the map, and cost no net.
            let mid = |s: &Span<'_, T>, (l, r)| s.carrier().eval(geom::mid_param(l, r));
            let gap = (mid(a, on_a) - mid(b, on_b)).norm();
            if surely(PairWalkRead::Run, gap, band) {
                continue;
            }
            let Some(far) = in_step((a, on_a), (b, on_b), sense) else {
                continue;
            };
            // Returning at the first stretch in the band, unread the ones
            // after it, can only cost a refusal: no run is claimed of any.
            // question-mark: which — the answer names the stretch, and one in the band may be the run
            let gap = decide(PairWalkRead::InStep, Margin::of(far), band)
                .map_err(|gap| MeetFault::Escalated(gap.erased()))?;
            if gap == Sign::Zero {
                return Ok(Some(SharedRun { on_a, on_b, sense }));
            }
        }
    }
    Ok(None)
}

/// **How far `a` over one interval and `b` over another stand apart at most,
/// their parameters in step** from end to end, together or against each other
/// as `sense` says. `None` where the two are not brought to one net.
///
/// Each interval is mapped onto `[0, 1]`, and the two nets cut to it, raised to
/// one degree and given each other's knots. The curves are then
/// `A = Σ Rᵢ·Pᵢ` and `B = Σ Sᵢ·Qᵢ` over one set of basis functions, `R` by the
/// weights `w` and `S` by `v`, and
///
/// `|A − B| ≤ maxᵢ |Pᵢ − Qᵢ| + (max ρ/min ρ − 1)·maxᵢ |Qᵢ − Q₀|`, `ρᵢ = vᵢ/wᵢ`,
///
/// at every parameter. The first term is [`crate::one_net::farthest_pair`]'s.
/// The second is what the weights move: `Sᵢ/Rᵢ` lies between `min ρ/max ρ` and
/// its inverse, so `Σ |Sᵢ − Rᵢ|` is at most `max ρ/min ρ − 1`, and it is zero
/// where the weights differ by one factor. So a line, whose weights are one,
/// is in step with a rational net only where that net's weights are one too.
///
/// **The map is no assumption.** It is read off the ends' feet, and what a
/// foot is off by moves `B` along itself, which is in the gap it bounds. The
/// map takes the one interval onto the other, so a gap within the zero puts
/// every point of either within the zero of the other.
fn in_step<T: Decide>(
    (a, on_a): (&Span<'_, T>, (T, T)),
    (b, on_b): (&Span<'_, T>, (T, T)),
    sense: super::Sense,
) -> Option<T> {
    let net = |s: &Span<'_, T>, (lo, hi): (T, T)| -> Option<NurbsCurve3<T>> {
        let cut = match s.carrier() {
            Curve3::Nurbs(net) => {
                let (d0, d1) = net.knot_values().domain();
                if same(lo, d0) && same(hi, d1) {
                    NurbsCurve3::clone(net)
                } else {
                    net.cut_to((lo, hi))?.0
                }
            }
            Curve3::Line(_) => {
                let two = NonZeroUsize::new(2)?;
                let chord = Knots::new(vec![(T::zero(), two), (T::one(), two)], 1).ok()?;
                let ends = [lo, hi].map(|t| s.carrier().eval(t));
                NurbsCurve3::new(chord, ends.to_vec(), vec![T::one(); 2]).ok()?
            }
            _ => return None,
        };
        cut.on_domain(0.0, 1.0).ok()
    };
    let p = net(a, on_a)?;
    let q = match sense {
        super::Sense::Same => net(b, on_b)?,
        super::Sense::Opposite => net(b, on_b)?.reversed().on_domain(0.0, 1.0).ok()?,
    };
    let degree = p.degree().max(q.degree());
    if (p.control().len() + q.control().len()) * (degree + 1) > STEP_POINTS {
        return None;
    }
    let raised = |n: NurbsCurve3<T>| match degree - n.degree() {
        0 => Some(n),
        raise => n.elevate_degree(raise).ok(),
    };
    let one = NurbsCurve3::refine_to_union([&raised(p)?, &raised(q)?]).ok()?;
    let [p, q] = one.as_slice() else {
        return None;
    };
    let far = crate::one_net::farthest_pair(
        (p.control().iter().copied()).zip(q.control().iter().copied()),
    );
    let ratios = || (q.held_weights().iter().zip(p.held_weights())).map(|(&v, &w)| v / w);
    let weights = ratios().reduce(T::max)? / ratios().reduce(T::min)? - T::one();
    let from = *q.control().first()?;
    let reach = crate::one_net::farthest_pair(q.control().iter().map(|&x| (x, from)));
    Some(far + weights * reach)
}

/// The pairs of pieces [`walked`] may read for each knot span that its two
/// spans run over ([`Read::knot_spans`]), past [`geom_core::bisect::PIECE_BUDGET`]. Two splines that run
/// side by side are cleared a stretch at a time, so what the walk reads of
/// them grows with their length, which is its input and no sign that it
/// does not settle: a wall of one size for every length refuses two threads
/// of ten turns that it clears at five. Measured on the edges of a threaded
/// rod and of a square spring, 1 mm and 2 mm a turn, 2 to 20 turns at 1e-9:
/// at most 13 pairs a knot span. Two coils a twentieth of their radius apart
/// read 19, and are held under a third of this
/// (`tests::long_coils_side_by_side_are_read_apart_well_within_the_budget`).
// work-bound: cap — the walk ends `Exhausted`, and its caller refuses
const PIECES_PER_KNOT_SPAN: usize = 64;

/// [`meet`] for two spans that share no run of one spline: the ends, the
/// witnesses and the bisection (module docs).
///
/// # Errors
///
/// As [`meet`]; and a polished pair not shown to stand for its pieces'
/// meeting ([`strayed`], `PairWalkRead::OneStretch`).
fn walked<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    runs: Runs,
    band: Band,
) -> Result<Meetings<T>, MeetRefusal<T>> {
    let (ra, rb) = (Read::of(a), Read::of(b));
    let mut listed = Listed::new((a, &ra), (b, &rb), band);
    let mut ends = Vec::new();
    let exhausted =
        |found: Found<T>| found.refused((a, b), MeetFault::Unsettled(Unsettled::Exhausted), band);
    if ra.seam_is_open(band) || rb.seam_is_open(band) {
        let row = MeetRead::EndOff.erased();
        let fault = MeetFault::Unsettled(Unsettled::Meter { row });
        return Err(listed.into_found().refused((a, b), fault, band));
    }
    // Each span's ends against the other, first: none of an endless one.
    for (r, other, first) in [(&ra, &rb, true), (&rb, &ra, false)] {
        for (t, q) in r.span.ends() {
            let Ok(feet) = polished_feet(other, q, band) else {
                return Err(exhausted(listed.into_found()));
            };
            let read = || {
                if first {
                    read_both((a, &[t]), (b, &feet), q, band)
                } else {
                    read_both((a, &feet), (b, &[t]), q, band)
                }
            };
            listed.list(|found| found.offer((a, b), (q, super::Root::Own), read, band));
            ends.extend((feet.iter()).map(|&foot| {
                let foot = other.span.held_param(foot);
                if first { (t, foot) } else { (foot, t) }
            }));
        }
    }
    let Ok(points) = witnesses(&ra, &rb, band) else {
        return Err(exhausted(listed.into_found()));
    };
    for (q, first, t) in points {
        // A witness names its parameter on its own span.
        let Ok(feet) = feet(if first { &rb } else { &ra }, q, band) else {
            return Err(exhausted(listed.into_found()));
        };
        let own = vec![t];
        let (ta, tb) = if first { (own, feet) } else { (feet, own) };
        let read = || read_both((a, &ta), (b, &tb), q, band);
        let seen = geom_core::k_stats::step(
            "a witness finds a meeting, and the meeting is read where it stands",
            || match read() {
                Ok(Some((super::Hit::On { t: s, .. }, super::Hit::On { t, .. }))) => {
                    witnessed(&mut listed, (s, t))
                }
                _ => Witnessed::Itself,
            },
            |_| true,
        );
        listed.list(|found| match seen {
            Witnessed::Known => {}
            Witnessed::Root([s, t]) => {
                let (pa, pb) = (Piece::point(s), Piece::point(t));
                // A pair not shown to be its own says nothing, and the witness
                // is read where it stands, as one with no crossing proved.
                if !read_polished(found, (&ra, pa), (&rb, pb), [s, t], (false, band)) {
                    found.offer((a, b), (q, super::Root::Unread), read, band);
                }
            }
            Witnessed::Itself => found.offer((a, b), (q, super::Root::Unread), read, band),
        });
    }
    let shown = runs_on(&ra, &rb, &ends, band);
    let in_step = || match runs {
        Runs::Read => in_step_run((a, b), &ends, band),
        Runs::Refused => Ok(None),
    };
    let run = geom_core::k_stats::step(
        "a run not shown claims nothing, and the walk reads the pair",
        in_step,
        |run| !matches!(run, Ok(Some(_))),
    );
    if let Ok(Some(run)) = run {
        return run_and_beside((a, b), run, band);
    }
    // What the walk does not settle is a run left in the band, where it is one.
    let unsettled = |found: Found<T>| match in_step() {
        Err(open) => found.refused((a, b), open, band),
        Ok(_) => exhausted(found),
    };
    if shown {
        return Err(unsettled(listed.into_found()));
    }
    // The walk starts from the two whole spans, so it halves down to their
    // knot spans first, which are its input.
    let knot_spans = ra.knot_spans() + rb.knot_spans();
    let mut budget = Budget::past(PIECES_PER_KNOT_SPAN * knot_spans);
    #[cfg(test)]
    let whole = budget.left();
    let walk = bisect_within(
        [(Piece::whole(a.params()), Piece::whole(b.params()))],
        &mut budget,
        |(pa, pb)| -> Step<(Piece<T>, Piece<T>), core::convert::Infallible> {
            if pieces_apart((&ra, pa), (&rb, pb), band) {
                return Step::Settled;
            }
            if listed.answer((pa, pb)) {
                return Step::Settled;
            }
            // A piece's size and the size to stop at are both the piece's
            // own, and the longer of the two is halved first: so the two
            // stop at one size however unevenly either carrier runs, and
            // neither's halving multiplies the other's.
            let (reach_a, reach_b) = (ra.reach(pa), rb.reach(pb));
            let floor = floor((&ra, pa), (&rb, pb), band);
            let stop_a = stops(reach_a, floor, band);
            let stop_b = stops(reach_b, floor, band);
            if stop_a && stop_b {
                let middles = ra.curve().eval(pa.mid()) - rb.curve().eval(pb.mid());
                let slack = middles.norm() + reach_a + reach_b;
                let slack = slack.without_tangent();
                let polish =
                    |from, holds| polished_from((a, b), from, |m| step_taken(m, slack), holds);
                // Down to the band's own size ([`stops`]).
                let past = |reach| surely(PairWalkRead::Piece, reach, band);
                let last = !past(reach_a) && !past(reach_b);
                let at = ((&ra, pa), (&rb, pb));
                if listed.list(|found| read_stop(found, at.0, at.1, polish, (last, band))) {
                    return Step::Settled;
                }
            }
            let shorter = super::compare(PairWalkRead::Piece, reach_a, reach_b);
            let both = stop_a == stop_b;
            if (!stop_a && stop_b) || (both && shorter != Some(Sign::Negative)) {
                Step::Halve(pa.halves(&ra.creases).map(|h| (h, pb)))
            } else {
                Step::Halve(pb.halves(&rb.creases).map(|h| (pa, h)))
            }
        },
    );
    #[cfg(test)]
    stop_log::walked(stop_log::Walk {
        knot_spans,
        read: whole - budget.left(),
    });
    if walk.is_err() {
        return Err(unsettled(listed.into_found()));
    }
    listed.into_found().finish(a, b, None, band)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use geom::Curve3;
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Vec3};

    use super::{
        Arcs, ParamSide, Piece, Read, at_end, read_polished, step_taken, stop_log, strayed, window,
        witnesses,
    };
    use crate::curve_pair::Span;

    /// A coil of `n` control points, twenty a turn, of radius 1 and rising a
    /// quarter a turn, `lift` above the first: quadratic, `n - 2` knot spans.
    fn coil(n: u32, lift: f64) -> Curve3<f64> {
        let points = (0..n)
            .map(|k| {
                let a = f64::from(k) / 20.0 * core::f64::consts::TAU;
                Point3::new(a.cos(), a.sin(), lift + 0.04 * a)
            })
            .collect::<Vec<_>>();
        let inner = (1..n - 2).map(f64::from);
        let ends = |x: f64| core::iter::repeat_n(x, 3);
        let knots = ends(0.0).chain(inner).chain(ends(f64::from(n - 2)));
        let knots = KnotVector::clamped(knots.collect(), 2).unwrap();
        let net = geom::NurbsCurve3::new(knots, points, vec![1.0; n as usize]).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(net))
    }

    /// The one walk of `meet` over two spans, and whether it was read out.
    fn walk_of(
        (a, over_a): (&Curve3<f64>, (f64, f64)),
        (b, over_b): (&Curve3<f64>, (f64, f64)),
    ) -> (super::stop_log::Walk, bool) {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        super::stop_log::walks();
        let met = super::meet(&Span::new(a, over_a), &Span::new(b, over_b), band);
        let walks = super::stop_log::walks();
        let [walk] = walks[..] else {
            panic!("one walk: {walks:?}")
        };
        if let Ok(met) = &met {
            assert!(met.points.is_empty() && met.shared.is_none(), "{met:?}");
        }
        (walk, met.is_ok())
    }

    /// **Two long threads that run side by side are read to their ends**, at
    /// a number of pairs of pieces that goes by their knot spans: coils a
    /// twentieth of their radius apart, of 2, 5 and 10 turns. The longest
    /// reads more pairs than [`geom_core::bisect::PIECE_BUDGET`] allows, and
    /// none a third of what [`super::PIECES_PER_KNOT_SPAN`] does, which is
    /// the room that the constant states. Red where the knot spans of either
    /// coil are not in the budget.
    #[test]
    fn long_coils_side_by_side_are_read_apart_well_within_the_budget() {
        for turns in [2, 5, 10] {
            let n = 20 * turns;
            let whole = (0.0, f64::from(n - 2));
            let (low, high) = (coil(n, 0.0), coil(n, 0.05));
            let (walk, apart) = walk_of((&low, whole), (&high, whole));
            assert!(apart, "{turns} turns: {walk:?}");
            assert_eq!(walk.knot_spans, 2 * (n as usize - 2), "{turns} turns");
            assert!(
                3 * walk.read <= super::PIECES_PER_KNOT_SPAN * walk.knot_spans,
                "{turns} turns: {walk:?}"
            );
            assert_eq!(
                walk.read > geom_core::bisect::PIECE_BUDGET,
                turns == 10,
                "{walk:?}"
            );
        }
    }

    /// **A short edge on a long carrier has the budget of its own knot
    /// spans.** Two coils of five turns, of two lengths and three
    /// tolerances apart, each over one knot span, where the walk settles
    /// nothing: it stops at what two knot spans allow it.
    #[test]
    fn a_short_edge_on_a_long_coil_is_walked_by_its_own_knot_spans() {
        let n = 100;
        let gap = 3.0 * Band::linear(geom_core::Tol::witness()).unwrap().zero();
        let (low, high) = (coil(n, 0.0), coil(n + 7, gap));
        let (walk, read_out) = walk_of((&low, (50.0, 51.0)), (&high, (50.0, 51.0)));
        assert!(!read_out, "{walk:?}");
        assert_eq!(walk.knot_spans, 2);
        assert_eq!(
            walk.read,
            geom_core::bisect::PIECE_BUDGET + 2 * super::PIECES_PER_KNOT_SPAN
        );
    }

    /// **Where neither the least speed nor the speed at the parameter covers
    /// a length, the whole carrier's curvature is read**, which nothing
    /// bounds: a hairpin with no least speed, and a line that runs evenly to
    /// a corner and then turns back, each read where it all but stops. Red
    /// where such a length is read as no width, which reads no turning there
    /// over no speed. Clear of that place the speed at the parameter covers
    /// it, and bounds the curvature.
    #[test]
    fn a_curvature_with_no_least_speed_is_unbounded() {
        use geom::NurbsCurve3;
        use geom_core::spline::{KnotVector, Knots};
        let spline = |knots: Vec<f64>, degree, points: &[[f64; 3]]| {
            let knots = Knots::from(KnotVector::clamped(knots, degree).unwrap());
            let net = points.iter().map(|&[x, y, z]| Point3::new(x, y, z));
            let net = NurbsCurve3::new(knots, net.collect(), vec![1.0; points.len()]);
            Curve3::Nurbs(std::sync::Arc::new(net.unwrap()))
        };
        let hairpin = spline(
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
            &[[-0.27, 0.0, 0.09], [0.63, 5e-4, -0.21], [-1.47, 1e-3, 0.49]],
        );
        let turning = spline(
            vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
            2,
            &[
                [0.0; 3],
                [0.5, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0; 3],
                [1.0, 0.0, 0.0],
            ],
        );
        for (label, c, slow) in [("hairpin", hairpin, 0.3), ("turning", turning, 0.75)] {
            let floor = geom::carrier_speed::speed_inf(&c).get();
            assert!(floor <= 0.0, "{label}: a least speed of {floor}");
            let span = Span::new(&c, (0.0, 1.0));
            let arcs = [
                Arcs::Around,
                Arcs::Toward(ParamSide::Above),
                Arcs::Toward(ParamSide::Below),
            ];
            for arcs in arcs {
                let bound = Read::of(&span).curvature_near(slow, 1e-3, arcs);
                assert!(bound == f64::INFINITY, "{label}: {bound}");
                let clear = Read::of(&span).curvature_near(0.2, 1e-3, arcs);
                assert!(clear.is_finite(), "{label}, clear of it: {clear}");
            }
        }
    }

    /// **The one-sided window's reach, checked against its pairs**: the
    /// window of the pieces `pa` of `a` and `pb` of `b`, held at `s` and
    /// `t` (each an end of its span and of its piece), and every sampled
    /// pair of the pieces within the band's escalation of each other, by
    /// its arc length from the held ends (summed chords over `n` samples
    /// of each piece, widened past a chord's shortfall). Every such pair
    /// lies within the reach where the window bounds one: the bound's
    /// consequence, not its verdict log.
    /// The reach is returned, `+∞` where unbounded.
    fn reach_covers_its_pairs(
        (a, pa, s): (&Span<'_, f64>, (f64, f64), f64),
        (b, pb, t): (&Span<'_, f64>, (f64, f64), f64),
        band: Band,
        n: usize,
    ) -> f64 {
        let (ra, rb) = (Read::of(a), Read::of(b));
        let piece = |(x, y): (f64, f64)| Piece {
            a: x,
            b: y,
            depth: 0,
        };
        let bound = window((&ra, piece(pa), s), (&rb, piece(pb), t), band);
        // Samples of a piece from its held end outward, each with its arc
        // length from that end: the summed chords, widened by `10⁻⁶`. A
        // chord under-reads its arc by a relative `(κh)²/24` at most, `κ`
        // the curvature over the step and `h` its arc, so the widened sum
        // is never less than the arc wherever `κh ≤ 4.8·10⁻³`; each piece
        // asserts that premise, from its curvature bound
        // (`curvature_hi_over`) and its longest step.
        let walk = |c: &Curve3<f64>, (x, y): (f64, f64), from: f64| {
            let to = if from == x { y } else { x };
            let mut out = Vec::with_capacity(n + 1);
            let (mut arc, mut step) = (0.0, 0.0f64);
            let mut last = c.eval(from);
            #[allow(clippy::cast_precision_loss)]
            for i in 0..=n {
                let p = c.eval(from + (to - from) * i as f64 / n as f64);
                let chord = (p - last).norm();
                arc += chord;
                step = step.max(chord * (1.0 + 1e-6));
                last = p;
                out.push((p, arc * (1.0 + 1e-6)));
            }
            let kappa = geom::carrier_speed::curvature_hi_over(c, (x.min(y), x.max(y)));
            assert!(
                kappa * step <= 4.8e-3,
                "the chords' margin holds only for κh ≤ 4.8e-3: κ {kappa:e}, h {step:e}"
            );
            out
        };
        let (sa, sb) = (walk(a.carrier(), pa, s), walk(b.carrier(), pb, t));
        let e = band.escalate();
        let mut far = 0.0f64;
        for &(p, arc_a) in &sa {
            for &(q, arc_b) in &sb {
                if (p - q).norm() <= e {
                    far = far.max(arc_a.max(arc_b));
                }
            }
        }
        if bound.reach.is_finite() {
            assert!(
                far <= bound.reach,
                "a pair within the band lies {far:e} from the held ends, past the reach {:e}",
                bound.reach
            );
        }
        bound.reach
    }

    /// **A window held at a crease reads its own side's speed**: three
    /// quadratic arcs, the first turning back on itself, so that the whole
    /// carrier has no least speed, and a crease at `t = 2/3` from a slow arc
    /// that bends to a fast one. The bound below it holds the slow arc's
    /// curvature there, and is a bound. Red where the speed is the plain
    /// derivative's, which is the fast arc's.
    #[test]
    fn a_window_held_at_a_crease_reads_its_own_sides_speed() {
        let third = 1.0 / 3.0;
        let (one, two) = (third, 2.0 * third);
        let knots = vec![0.0, 0.0, 0.0, one, one, two, two, 1.0, 1.0, 1.0];
        let net = [
            (0.0, 0.0),
            (1.0, 0.0),
            (0.0, 0.0),
            (0.1, 0.0),
            (0.2, 0.1),
            (5.0, 0.1),
            (10.0, 0.0),
        ];
        let net = net.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
        let knots = geom_core::spline::KnotVector::clamped(knots, 2).unwrap();
        let c = geom::NurbsCurve3::new(knots, net, vec![1.0; 7]).unwrap();
        let c = Curve3::Nurbs(std::sync::Arc::new(c));
        let span = Span::new(&c, (0.4, two));
        let below = super::Arcs::Toward(geom::ParamSide::Below);
        let bound = Read::of(&span).curvature_near(two, 1e-6, below);
        // `C′ = (0.6, 0.6)` and `C″ = (0, 1.8)` at the slow arc's end.
        let true_there = 0.6 * 1.8 / (0.6 * 2.0_f64.sqrt()).powi(3);
        assert!(
            bound >= true_there && bound.is_finite(),
            "{bound} against {true_there}"
        );
    }

    /// **A polished parameter within the band of its span's end is that
    /// end.** On the segment `x ∈ [0, 1]` of the `x` axis, read at the
    /// band `(10⁻⁹, 10⁻⁸)`: a parameter `10⁻¹²` short of an end is
    /// that end's own parameter, bit for bit, the `End` the pair read
    /// reads; one `10⁻³` short, or in the middle, is itself. Red where
    /// the polish's place is kept short of the end.
    #[test]
    fn a_polished_parameter_at_its_end_is_the_end() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let x = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let span = Span::new(&x, (0.0, 1.0));
        assert_eq!(
            at_end(&span, 1.0 - 1e-12, band).0.to_bits(),
            1.0f64.to_bits()
        );
        assert_eq!(at_end(&span, 1e-12, band).0.to_bits(), 0.0f64.to_bits());
        assert_eq!(at_end(&span, 1.0 - 1e-3, band).0, 1.0 - 1e-3);
        assert_eq!(at_end(&span, 0.5, band).0, 0.5);
    }

    /// **On a span closed on itself, a polished parameter is the end on its
    /// own side.** The unit circle's whole turn, `(0, 2π)`, whose two ends
    /// are one point: a parameter `10⁻¹²` short of `2π` is `2π`, and one
    /// `10⁻¹²` past `0` is `0`. Red where the place's first end is taken,
    /// which puts `2π − 10⁻¹²` at `0`, a whole turn from the pieces it was
    /// polished in.
    #[test]
    fn a_polished_parameter_on_a_closed_span_is_the_end_on_its_side() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let circle = super::super::meet_rows::circle([0.0; 3], [0.0, 0.0, 1.0], 1.0);
        let turn = std::f64::consts::TAU;
        let span = Span::new(&circle, (0.0, turn));
        assert_eq!(
            at_end(&span, turn - 1e-12, band).0.to_bits(),
            turn.to_bits()
        );
        assert_eq!(at_end(&span, 1e-12, band).0.to_bits(), 0.0f64.to_bits());
    }

    /// A degree-2 spline creased at `0.5` whose own leg below the crease
    /// curves strongly (`y = 5x²` from the crease at the origin, leaving
    /// along `+x`) and whose other leg runs straight down `−y`, square to
    /// it; and a line from the crease at `20°` above `+x`. Read held at
    /// the spline's last end (its span `(0, 0.5)` falls into the crease)
    /// and the line's first (it rises), the two ends' sides differ, the
    /// two sides of the crease differ in direction and in curvature, and
    /// only the span's own side is the window's.
    fn crease_and_line() -> (Curve3<f64>, Curve3<f64>) {
        use geom_core::spline::{KnotVector, Knots};
        let crease = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                Knots::from(
                    KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
                ),
                vec![
                    Point3::new(0.2, 0.2, 0.0),
                    Point3::new(0.1, 0.0, 0.0),
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(0.0, -0.1, 0.0),
                    Point3::new(0.0, -0.2, 0.0),
                ],
                vec![1.0; 5],
            )
            .unwrap(),
        ));
        let (s, c) = 20f64.to_radians().sin_cos();
        (
            crease,
            Curve3::line(
                Point3::origin(),
                geom::stated_direction(Vec3::new(c, s, 0.0)),
            ),
        )
    }

    /// **Two corners in the reach leave no bound**, wherever the parameter stands
    /// between them. Red where the reach past the one is not widened by the way to it:
    /// the other's jump is then left out.
    #[test]
    fn a_reach_that_holds_two_corners_has_no_bound() {
        use geom_core::spline::{KnotVector, Knots};
        let net = [[0.0, 0.0], [1.0, 0.0], [2.0, 0.1], [3.0, 0.4]];
        let net = net.map(|[x, y]| Point3::new(x, y, 0.0)).to_vec();
        let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0], 1).unwrap();
        let bent = geom::NurbsCurve3::new(Knots::from(knots), net, vec![1.0; 4]).unwrap();
        let bent = Curve3::Nurbs(std::sync::Arc::new(bent));
        let span = Span::new(&bent, (0.0, 3.0));
        let read = Read::of(&span);
        // The middle leg is 1.005 long.
        for (u, reach, bounded) in [(1.5, 0.55, false), (1.1, 0.95, false), (1.1, 0.3, true)] {
            let (turns, knot) = read.turns_near(u, reach);
            assert_eq!(
                turns.curvature.is_finite(),
                bounded,
                "{u}, {reach}: {turns:?}"
            );
            assert_eq!(knot.is_some(), bounded, "{u}, {reach}");
        }
    }

    /// **No point of the way to a piece stands farther off the chord than
    /// [`Read::off_chord`] says**, over a full knot where the speed alone jumps, from
    /// either side of it: a straight leg at speeds of a tenth to ten, and one that
    /// bends at the speed 1. Red where the knot is read from both sides, the least
    /// standing: from the side that the way does not take it, the two legs' speeds are
    /// told the wrong way round.
    #[test]
    fn a_way_over_a_knot_is_within_its_chords_bound() {
        use geom_core::spline::{KnotVector, Knots};
        for speed in [0.1, 0.5, 2.0, 10.0] {
            let net = [0.0, 0.5 * speed, speed, speed + 0.5, speed + 1.0];
            let up = [0.0, 0.0, 0.0, 0.0, 0.5];
            let net = core::iter::zip(net, up).map(|(x, y)| Point3::new(x, y, 0.0));
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0], 2);
            let knots = Knots::from(knots.unwrap());
            let bent = geom::NurbsCurve3::new(knots, net.collect(), vec![1.0; 5]).unwrap();
            let bent = Curve3::Nurbs(std::sync::Arc::new(bent));
            let span = Span::new(&bent, (0.0, 2.0));
            let read = Read::of(&span);
            for (u, far) in [(0.0, 2.0), (0.5, 1.5), (2.0, 0.0), (1.5, 0.5), (1.9, 0.1)] {
                let (from, to) = (bent.eval(u), bent.eval(far));
                let chord = (to - from).normalize();
                let off = |k: u32| {
                    let r = bent.eval(u + (far - u) * f64::from(k) / 64.0) - from;
                    (r - chord * r.dot(chord)).norm()
                };
                let most = (0..=64).map(off).fold(0.0, f64::max);
                let piece = Piece::whole((far.min(1.0), far.max(1.0)));
                let bound = read.off_chord(piece, u);
                assert!(bound >= most, "{speed}, {u} to {far}: {bound} < {most}");
            }
        }
    }

    /// **A held window reads each end on its own span's side.** The
    /// spline of [`crease_and_line`], held falling at its crease, against
    /// the line held rising at the same point, over short pieces of each
    /// (about `4·10⁻³` m), at `e = 10⁻⁴`. The legs part from the line by
    /// `20°` on the span's own side and `110°` on the other, so the
    /// half-tangents read from the wrong side, or turned the wrong way,
    /// give `g ≈ 0.94` where the window's is `sin 20°`, and its reach
    /// falls short of the pairs within the band, which reach about
    /// `e/sin 20°` and further as the own leg bends toward the line. The
    /// window bounds a reach covering them. Red where `ders1_from` reads
    /// the other side, where `held` names the other side, and where the
    /// curvature is read over the other side (straight, so `K = 0`).
    #[test]
    fn a_held_window_reads_each_end_on_its_own_spans_side() {
        let band = Band::new(1e-5, 1e-4).unwrap();
        let (crease, line) = crease_and_line();
        let (a, b) = (Span::new(&crease, (0.0, 0.5)), Span::new(&line, (0.0, 1.0)));
        let reach =
            reach_covers_its_pairs((&a, (0.49, 0.5), 0.5), (&b, (0.0, 4e-3), 0.0), band, 4000);
        assert!(reach.is_finite(), "the one-sided window bounds its reach");
    }

    /// **A held window reads the curvature of its own side.** The pair of
    /// [`a_held_window_reads_each_end_on_its_own_spans_side`] over the
    /// spline's whole own leg and `0.4` m of the line: the own leg bends
    /// back across the line at `x ≈ 0.073`, about `0.08` m from the held
    /// ends. Its curvature (about `10` at the crease) over the window
    /// takes the basin past proving, so no reach is bounded, and none is
    /// claimed short of the far crossing. Read over the other, straight
    /// side, `K` is zero, the basin proves, and the reach claimed is
    /// about `e/sin 20°`, short of the crossing: the row is red there.
    #[test]
    fn a_held_window_reads_the_curvature_of_its_own_side() {
        let band = Band::new(1e-5, 1e-4).unwrap();
        let (crease, line) = crease_and_line();
        let (a, b) = (Span::new(&crease, (0.0, 0.5)), Span::new(&line, (0.0, 1.0)));
        let reach =
            reach_covers_its_pairs((&a, (0.0, 0.5), 0.5), (&b, (0.0, 0.4), 0.0), band, 4000);
        assert!(!reach.is_finite(), "no reach is bounded: {reach:e}");
    }

    /// **A two-sided basin whose move fails gives way to the one-sided
    /// window.** Two unit circles in one plane, the first's arc ending at
    /// its angle `0` and the second's starting `0.1` m along `+x` from that
    /// end at its angle `30°`: their half-tangents into the arcs part by
    /// `150°`, so the two-sided sine is `½` and the one-sided `g` is `1`.
    /// Over arcs `0.05` m long (`K·span ≈ 0.1`), the two-sided basin
    /// proves (`½ − 2·0.1 > 0`) but its move does not
    /// (`0.4² < 2·2·0.1`); the one-sided move does (`0.9² > 0.4`), and
    /// the window bounds a reach. Red where a proved two-sided basin
    /// stands whatever its move.
    #[test]
    fn a_two_sided_basin_whose_move_fails_gives_way_to_the_one_sided_window() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let first = super::super::meet_rows::circle([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0);
        let (s30, c30) = 30f64.to_radians().sin_cos();
        let second = super::super::meet_rows::circle([0.1 - c30, -s30, 0.0], [0.0, 0.0, 1.0], 1.0);
        let start = 30f64.to_radians();
        let (a, b) = (
            Span::new(&first, (-0.05, 0.0)),
            Span::new(&second, (start, start + 0.05)),
        );
        let reach = reach_covers_its_pairs(
            (&a, (-0.05, 0.0), 0.0),
            (&b, (start, start + 0.05), start),
            band,
            1000,
        );
        assert!(
            reach.is_finite(),
            "the one-sided window bounds its reach: {reach:e}"
        );
    }

    /// **Two splines joined end to end read their joint's window one-sided**,
    /// and meet there alone. Two straight degree-2 splines run along `y = 0`,
    /// the first from `(−0.3, 0, 0)` to the joint at the origin and the second
    /// on from there to `(0.3, 0, 0)`, each with its middle control point off
    /// the chord's middle so that its parameter is not arc length. At the
    /// joint the tangents are parallel, so the two-sided sine is zero and its
    /// basin (`PairWalkRead::Basin`) cannot prove. The half-tangents pointing
    /// into the spans part by `180°`, so the one-sided sine is `1`, and the
    /// window bounds a reach. Red where nothing reads one-sided.
    #[test]
    fn two_splines_joined_end_to_end_read_their_joint_one_sided() {
        use geom_core::spline::{KnotVector, Knots};
        let straight = |from: f64, to: f64| {
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            let net = [from, from + (to - from) * 0.3, to].map(|x| Point3::new(x, 0.0, 0.0));
            let net = geom::NurbsCurve3::new(Knots::from(knots), net.to_vec(), vec![1.0; 3]);
            Curve3::Nurbs(std::sync::Arc::new(net.unwrap()))
        };
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (a, b) = (straight(-0.3, 0.0), straight(0.0, 0.3));
        let (a, b) = (Span::new(&a, (0.0, 1.0)), Span::new(&b, (0.0, 1.0)));
        let reach =
            reach_covers_its_pairs((&a, (0.99, 1.0), 1.0), (&b, (0.0, 0.01), 0.0), band, 1000);
        assert!(reach.is_finite(), "the one-sided window bounds its reach");
        let met = super::meet(&a, &b, band).unwrap();
        assert!(met.points.len() == 1, "one meeting, the joint: {met:?}");
    }

    /// **Which meetings may answer for their stretch** ([`Answers::of`]): the
    /// crossing at its root does, and an end; the same crossing named at a
    /// witness 90 zeros along from it does not, nor one named off its root by
    /// two; and an end does only where its two points are within half the
    /// escalation. Red where a meeting answers from where it was found.
    #[test]
    fn only_an_end_or_a_meeting_at_its_root_answers() {
        use crate::curve_pair::{Hit, SpanEnd};
        use geom_core::spline::{KnotVector, Knots};
        let (band, slope) = (Band::new(1e-9, 1e-8).unwrap(), 1e-2);
        let root = 0.9e-9 / slope;
        let line = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let net = [-0.2, 0.02, 0.31].map(|x| Point3::new(x, slope * (x - root), 0.0));
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let net = geom::NurbsCurve3::new(Knots::from(knots), net.to_vec(), vec![1.0; 3]);
        let spline = Curve3::Nurbs(std::sync::Arc::new(net.unwrap()));
        let (a, b) = (
            Span::new(&line, (-0.3, 0.4)),
            Span::new(&spline, (0.0, 1.0)),
        );
        let (ra, rb) = (Read::of(&a), Read::of(&b));
        let found = super::meet(&a, &b, band).unwrap().points[0];
        let (Hit::On { margin, .. }, Hit::On { t, .. }) = (found.on_a, found.on_b) else {
            panic!("inside both: {found:?}")
        };
        let speed = spline.ders1(t).1.norm();
        let named = |off: f64| crate::curve_pair::Meeting {
            on_a: Hit::On {
                t: root + off,
                margin,
                members: crate::curve_pair::Members::Enclosed,
            },
            on_b: Hit::On {
                t: t + off / speed,
                margin,
                members: crate::curve_pair::Members::Enclosed,
            },
            ..found
        };
        let answers = |m: &crate::curve_pair::Meeting<f64>| {
            super::Answers::of((&a, &ra), (&b, &rb), m, band).is_some()
        };
        assert!(answers(&named(0.0)), "at its root");
        assert!(!answers(&named(-root)), "at a witness");
        for off in [2e-9, 1e-8] {
            assert!(!answers(&named(off)), "past the zero by {off:e}");
        }
        let apart = crate::curve_pair::Meeting {
            on_a: Hit::On {
                t: -0.2,
                margin,
                members: crate::curve_pair::Members::Enclosed,
            },
            on_b: Hit::End(SpanEnd::Start),
            ..found
        };
        assert!(!answers(&apart), "an end two millimetres off the line");
        // The spline's own start, named to meet a line that stands off it.
        let start = spline.eval(0.0);
        for (off, stands) in [(4.9e-9, true), (5.1e-9, false)] {
            let at = start + Vec3::new(0.0, off, 0.0);
            let beside = Curve3::line(at, geom_core::UnitVec3::exact_x());
            let beside = Span::new(&beside, (0.0, 0.4));
            let named = crate::curve_pair::Meeting {
                on_a: Hit::End(SpanEnd::Start),
                on_b: Hit::End(SpanEnd::Start),
                ..found
            };
            let rd = Read::of(&beside);
            let read = super::Answers::of((&beside, &rd), (&b, &rb), &named, band);
            assert_eq!(
                read.is_some(),
                stands,
                "ends {off:e} apart, half the escalation 5e-9"
            );
        }
        let cut = Span::new(&line, (0.0, 0.25));
        let end = super::meet(&cut, &b, band).unwrap().points[0];
        assert!(matches!(end.on_a, Hit::End(SpanEnd::Start)), "{end:?}");
        let rc = Read::of(&cut);
        let owns = super::Answers::of((&cut, &rc), (&b, &rb), &end, band);
        assert!(owns.is_some(), "an end as far from the root as the witness");
    }

    /// **What a corner is shown to answer for over a box holds at each member.**
    /// A line and a parabola part at a corner and meet again 0.2 m on. The corner
    /// answers for a centimetre of each, and then not for pieces that at one
    /// member are shorter than that and at another reach past the second
    /// meeting. Red where a run is kept, or asked of, by its bracket's lower end.
    #[test]
    fn a_run_shown_over_a_box_is_kept_by_its_upper_end() {
        use geom_core::spline::{KnotVector, Knots};
        use geom_core::{Interval, Real};
        let f = Interval::from_f64;
        let band = Band::new(1e-9, 1e-8).unwrap();
        // `y = x·(0.2 − x)` over 0.3 m.
        let net = [(0.0, 0.0), (0.15, 0.03), (0.3, -0.03)];
        let net = net.map(|(x, y)| Point3::new(f(x), f(y), f(0.0))).to_vec();
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let knots = Knots::from(knots).fixture_at(f);
        let net = geom::NurbsCurve3::new(knots, net, vec![f(1.0); 3]).unwrap();
        let bent = Curve3::Nurbs(std::sync::Arc::new(net));
        let origin = Point3::new(f(0.0), f(0.0), f(0.0));
        let line = Curve3::line(origin, geom_core::UnitVec3::exact_x());
        let (a, b) = (
            Span::new(&line, (f(0.0), f(0.1))),
            Span::new(&bent, (f(0.0), f(0.3))),
        );
        let (ra, rb) = (Read::of(&a), Read::of(&b));
        let corner = super::meet(&a, &b, band).unwrap().points[0];
        let mut answers = super::Answers::of((&a, &ra), (&b, &rb), &corner, band).unwrap();
        let to = |x: Interval| {
            let piece = |b| Piece {
                a: f(0.0),
                b,
                depth: 0,
            };
            (piece(x), piece(x / f(0.3)))
        };
        assert!(answers.answer(to(f(0.01)), band), "a centimetre");
        assert!(!answers.answer(to(Interval::from_bounds(0.005, 0.25)), band));
        assert!(answers.answer(to(f(0.005)), band), "and what is shorter");
    }

    /// **A stop decides its polished pair no angle**: the lowest point of
    /// `y = x²` against a line half the band's zero under it, read through
    /// the stop's own composition ([`read_polished`]), is one meeting whose
    /// tangent is not real. Red where the pair is marked a crossing: the gap
    /// holds a crossing's divisor positive, and the slope is then a number.
    #[test]
    fn a_stops_pair_at_no_angle_has_no_tangent() {
        use crate::curve_pair::{Found, Hit};
        use geom_core::{Dual, Real, TangentSlot};
        let c = |x: f64| Dual::<f64>::from_f64(x);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let knots = geom_core::spline::Knots::from(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        )
        .fixture_at(c);
        let points = [(-1.0, 1.0), (0.0, -1.0), (1.0, 1.0)]
            .map(|(x, y)| Point3::new(c(x), c(y), c(0.0)))
            .to_vec();
        let bow = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, points, vec![c(1.0); 3]).unwrap(),
        ));
        let under = Curve3::Line(geom::Line {
            origin: Point3::new(Dual::variable(0.0), c(-5e-10), c(0.0)),
            dir: geom_core::UnitVec3::along(Vec3::unit_x()),
        });
        let (a, b) = (
            Span::new(&bow, (c(0.0), c(1.0))),
            Span::new(&under, (c(-1.0), c(1.0))),
        );
        let (ra, rb) = (Read::of(&a), Read::of(&b));
        let mut found = Found::default();
        let piece = |mid: f64| Piece {
            a: c(mid - 1e-6),
            b: c(mid + 1e-6),
            depth: 0,
        };
        let (pa, pb) = (piece(0.5), piece(0.0));
        read_polished(
            &mut found,
            (&ra, pa),
            (&rb, pb),
            [c(0.5), c(0.0)],
            (true, band),
        );
        assert!(found.strayed.is_none());
        let [m] = found.points.as_slice() else {
            panic!("one meeting: {:?}", found.points)
        };
        for hit in [m.on_a, m.on_b] {
            let Hit::On { t, .. } = hit else {
                panic!("inside both spans: {m:?}")
            };
            assert!(!t.slot(TangentSlot(0)).unwrap().is_finite(), "{t:?}");
        }
    }

    /// **A snap to an end at another point is not read**: a polyline that comes
    /// back through its start at `0.75`, crossed there by a line. The place
    /// reads an end at that parameter, and the nearer end by parameter is the
    /// stop, a metre off. The meeting is at the point that the polish found.
    /// Red where the snapped pair is read alone: it stands a metre from the
    /// pieces, and nothing is read of them.
    #[test]
    fn a_pair_snapped_to_an_end_elsewhere_is_read_where_it_was_polished() {
        use geom_core::spline::{KnotVector, Knots};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let knots = vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0];
        let net = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 0.0], [0.0, -1.0]];
        let back = geom::NurbsCurve3::new(
            Knots::from(KnotVector::clamped(knots, 1).unwrap()),
            net.map(|[x, y]| Point3::new(x, y, 0.0)).to_vec(),
            vec![1.0; 5],
        );
        let back = Curve3::Nurbs(std::sync::Arc::new(back.unwrap()));
        let across = Curve3::line(
            Point3::new(0.0, 0.0, 0.0),
            geom_core::UnitVec3::along(Vec3::new(1.0, -1.0, 0.0)),
        );
        let (a, b) = (
            Span::new(&back, (0.0, 1.0)),
            Span::new(&across, (-1.0, 1.0)),
        );
        assert_eq!(at_end(&a, 0.75, band).0.to_bits(), 1.0f64.to_bits());
        let (ra, rb) = (Read::of(&a), Read::of(&b));
        let piece = |mid: f64| Piece {
            a: mid - 1e-10,
            b: mid + 1e-10,
            depth: 0,
        };
        let mut found = crate::curve_pair::Found::default();
        read_polished(
            &mut found,
            (&ra, piece(0.75)),
            (&rb, piece(0.0)),
            [0.75, 0.0],
            (true, band),
        );
        assert!(found.strayed.is_none(), "the pieces are answered");
        let [m] = found.points.as_slice() else {
            panic!("one meeting: {:?}", found.points)
        };
        assert!((m.point - Point3::origin()).norm() < 1e-12, "{m:?}");
    }

    /// **A found meeting stands for no pair that has one point at it**
    /// (`Seat`): a line met at its start, and a second line
    /// across it `9e-3` on. A polish of the pieces about that crossing which
    /// ends at the first's start and the second's stop is a gap of `9e-3`, with
    /// its first point in the found meeting's ring; the window bounds a reach,
    /// so the pair strays by no reading of [`strayed`]. The crossing is met or
    /// the pair refuses. Red on a ring asked about the first point alone, which
    /// answers one meeting.
    #[test]
    fn a_found_meeting_stands_for_no_pair_with_one_point_at_it() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let line = |x: f64, d: [f64; 2]| {
            let u = geom_core::UnitVec3::along(Vec3::new(d[0], d[1], 0.0));
            Curve3::line(Point3::new(x, 0.0, 0.0), u)
        };
        let (along, at_start) = (line(0.0, [1.0, 0.0]), line(0.0, [0.0, 1.0]));
        let across = line(9e-3, [0.1, 1.0]);
        let a = Span::new(&along, (0.0, 1.0));
        let first = Span::new(&at_start, (0.0, 1.0));
        let b = Span::new(&across, (-1.0, 1e-3));
        let piece = |mid: f64| Piece {
            a: mid - 1e-7,
            b: mid + 1e-7,
            depth: 0,
        };
        let ra = Read::of(&a);
        for (polished, meets) in [([9e-3, 0.0], true), ([0.0, 1e-3], false)] {
            let mut found = crate::curve_pair::Found::default();
            let start = Piece {
                a: 0.0,
                b: 1e-7,
                depth: 0,
            };
            let met = (&Read::of(&first), start);
            read_polished(&mut found, (&ra, start), met, [0.0, 0.0], (true, band));
            assert!(found.strayed.is_none());
            assert_eq!(found.points.len(), 1);
            let pieces = ((&ra, piece(9e-3)), (&Read::of(&b), piece(0.0)));
            read_polished(&mut found, pieces.0, pieces.1, polished, (true, band));
            assert!(found.strayed.is_none());
            let said = found.finish(&a, &b, None, band).map(|m| m.points.len());
            assert_eq!(said.ok(), meets.then_some(2), "polished to {polished:?}");
        }
    }

    /// **A pair counts its own gap against what its pieces may hold**
    /// ([`strayed`]): two lines that cross, and a pair `9.5e-9` apart along them.
    /// The pieces hold the crossing, and the lines part nowhere else, but the pair
    /// itself is past the band's far edge less the zero. One `5e-9` apart is not.
    /// Red where the gap is left out of the bound.
    #[test]
    fn a_pair_too_far_apart_is_in_no_stretch_with_its_pieces() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let line = |y: f64| {
            let u = geom_core::UnitVec3::along(Vec3::new(1.0, y, 0.0));
            Curve3::line(Point3::new(0.0, 0.0, 0.0), u)
        };
        let (along, across) = (line(0.0), line(1.0));
        let (a, b) = (
            Span::new(&along, (-1.0, 1.0)),
            Span::new(&across, (-1.0, 1.0)),
        );
        let (ra, rb) = (Read::of(&a), Read::of(&b));
        let piece = Piece {
            a: -1e-9,
            b: 1e-9,
            depth: 0,
        };
        let strays = |s: f64| strayed((&ra, piece, s), (&rb, piece, 0.0), band).is_some();
        assert!(!strays(5e-9) && strays(9.5e-9));
    }

    /// **A polish held to a leg is held to the span too** ([`Leg::run`]): of a
    /// polyline with corners at 1 and 2, trimmed between its knots, a piece's
    /// leg runs from the nearer of a corner and the span's end, on either side.
    /// Red where a corner past a trimmed end stands for that end.
    #[test]
    fn a_leg_ends_no_farther_than_its_span() {
        let corners = [[0.0, 0.0], [1.0, 1.0], [2.0, 0.0], [3.0, 1.0]];
        let bent = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0], 1).unwrap(),
            corners.map(|[x, y]| Point3::new(x, y, 0.0)).to_vec(),
            vec![1.0; 4],
        );
        let bent = Curve3::Nurbs(std::sync::Arc::new(bent.unwrap()));
        let run = |(t0, t1): (f64, f64), (a, b): (f64, f64)| {
            let span = Span::new(&bent, (t0, t1));
            Read::of(&span).leg(Piece { a, b, depth: 0 }).run(&span)
        };
        // Between the corners: past both ends of the span.
        assert_eq!(run((1.2, 1.8), (1.4, 1.5)), Some((1.2, 1.8)));
        // A corner inside the span, and one past its end.
        assert_eq!(run((0.5, 1.8), (1.4, 1.5)), Some((1.0, 1.8)));
        assert_eq!(run((1.2, 2.5), (1.4, 1.5)), Some((1.2, 2.0)));
        // Both inside, and none on one side.
        assert_eq!(run((0.5, 2.5), (1.0, 2.0)), Some((1.0, 2.0)));
        assert_eq!(run((0.5, 2.5), (0.5, 1.0)), Some((0.5, 1.0)));
    }

    /// **What the pieces may hold is charged for how far each curve stands from
    /// its chord** ([`strayed`]): `w²/8` for an arc of the unit circle that leaves
    /// a line at the pair, `w` long, and half its length for a polyline that turns
    /// a corner there, which nothing bounds the turn of. Each piece is a tenth
    /// longer than the room that the band leaves (nine zeros), or a tenth shorter.
    /// Red where either is counted at a part of that.
    #[test]
    fn a_pair_is_charged_for_the_bend_of_its_pieces_and_no_more() {
        use geom_core::spline::{KnotVector, Knots};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let room: f64 = 9e-9;
        let along = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let round = super::super::meet_rows::circle([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], 1.0);
        let start = -core::f64::consts::FRAC_PI_2;
        let bent = geom::NurbsCurve3::new(
            Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 2.0], 1).unwrap()),
            [[-1.0, 0.0], [0.0, 0.0], [0.0, 1.0]]
                .map(|[x, y]| Point3::new(x, y, 0.0))
                .to_vec(),
            vec![1.0; 3],
        );
        let bent = Curve3::Nurbs(std::sync::Arc::new(bent.unwrap()));
        let arc = |w: f64| (Span::new(&round, (start, start + 1.0)), (start, start + w));
        let corner = |w: f64| (Span::new(&bent, (0.0, 2.0)), (1.0 - 0.3 * w, 1.0 + 0.7 * w));
        let line = Span::new(&along, (-1.0, 1.0));
        let strays = |(span, (a, b)): (Span<'_, f64>, (f64, f64))| {
            let piece = |a, b| Piece { a, b, depth: 0 };
            let (own, other) = (Read::of(&span), Read::of(&line));
            // The line's point under the pair, so that the two stand no way apart.
            let under = span.carrier().eval(a).x;
            let on_line = (&other, piece(under, under), under);
            strayed((&own, piece(a, b), a), on_line, band).is_some()
        };
        for (long, over) in [(true, 1.1), (false, 0.9)] {
            assert_eq!(strays(arc((8.0 * room * over).sqrt())), long, "an arc");
            assert_eq!(strays(corner(2.0 * room * over)), long, "a corner");
        }
    }

    /// **A pair that strayed refuses, and is a meeting all the same where it
    /// stands on one** ([`read_polished`]): a polyline that crosses a line twice,
    /// a corner between, and pieces about the second crossing whose polish ended
    /// at the first. The first is found, and the pair of spans refuses. Red where
    /// the refusal is dropped, which answers the first crossing alone, and where
    /// the pair is not read, which finds none.
    #[test]
    fn a_pair_that_strayed_onto_a_meeting_finds_it_and_refuses() {
        use geom_core::spline::{KnotVector, Knots};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let twice = geom::NurbsCurve3::new(
            Knots::from(KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap()),
            [[-1.0, -1.0], [1.0, 1.0], [3.0, -1.0]]
                .map(|[x, y]| Point3::new(x, y, 0.0))
                .to_vec(),
            vec![1.0; 3],
        );
        let twice = Curve3::Nurbs(std::sync::Arc::new(twice.unwrap()));
        let along = Curve3::line(
            Point3::new(0.0, 0.0, 0.0),
            geom_core::UnitVec3::along(Vec3::new(1.0, 0.0, 0.0)),
        );
        let (a, b) = (
            Span::new(&along, (-1.0, 3.0)),
            Span::new(&twice, (0.0, 1.0)),
        );
        let piece = |mid: f64| Piece {
            a: mid - 1e-9,
            b: mid + 1e-9,
            depth: 0,
        };
        let mut found = crate::curve_pair::Found::default();
        let pieces = ((&Read::of(&a), piece(2.0)), (&Read::of(&b), piece(0.75)));
        read_polished(&mut found, pieces.0, pieces.1, [0.0, 0.25], (true, band));
        let refusal = found.finish(&a, &b, None, band).unwrap_err();
        assert_eq!(refusal.found.len(), 1, "{refusal:?}");
        assert!(refusal.found[0].point.x.abs() < 1e-12, "{refusal:?}");
    }

    /// **A pair stands for its pieces whatever its curves do on its other
    /// side** ([`strayed`]): a polyline that turns a corner `2e-6` past the
    /// pair, and a line that leaves it at a sine of `2e-5`. The pieces lie
    /// `1.8e-5` back from the pair, where the two are `3.6e-10` apart, so what
    /// they hold is one stretch with it. Pieces past the corner are not. Red on
    /// a bound that reads the curvature either side of the pair, which the
    /// corner leaves without any.
    #[test]
    fn a_corner_past_a_polished_pair_does_not_part_it_from_its_pieces() {
        use geom_core::spline::{KnotVector, Knots};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let bent = geom::NurbsCurve3::new(
            Knots::from(KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap()),
            [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]
                .map(|[x, y]| Point3::new(x, y, 0.0))
                .to_vec(),
            vec![1.0; 3],
        );
        let bent = Curve3::Nurbs(std::sync::Arc::new(bent.unwrap()));
        let along = Curve3::line(
            Point3::new(1.0 - 2e-6, 0.0, 0.0),
            geom_core::UnitVec3::along(Vec3::new(1.0, 2e-5, 0.0)),
        );
        let (a, b) = (Span::new(&bent, (0.0, 1.0)), Span::new(&along, (-1.0, 1.0)));
        let (ra, rb) = (Read::of(&a), Read::of(&b));
        let piece = |mid: f64| Piece {
            a: mid - 1e-7,
            b: mid + 1e-7,
            depth: 0,
        };
        let strays = |at_a, at_b| {
            let (pa, pb) = (piece(at_a), piece(at_b));
            strayed((&ra, pa, 0.5 - 1e-6), (&rb, pb, 0.0), band).is_some()
        };
        assert!(!strays(0.5 - 1e-5, -1.8e-5), "back from the corner");
        assert!(strays(0.5 + 1e-7, 2e-6), "round the corner");
    }

    /// **A mid-span parameter whose point is an end's is snapped by
    /// parameter, and its place is the end it snaps to.** A degree-1
    /// polyline through `(0, 0)`, `(1, 0)`, `(1, 1)`, back through `(0, 0)`
    /// and on to `(0, −1)`, over the uniform knots, so its parameter
    /// `0.75` is the start's point mid-span. The place reads `0.75` at an
    /// end (its chord to the start is zero), and the snap takes the end
    /// whose parameter is nearer, `1`, whose point is `(0, −1)`. Read
    /// through the stop's own composition ([`read_polished`]) against a
    /// line through `(0, −1)`: the meeting is at `(0, −1)` and names the
    /// polyline's stop end. Red where the snapped parameter keeps the
    /// place read before the snap, which names the start, `(0, 0)`: a
    /// wrong definite answer.
    #[test]
    fn a_mid_span_parameter_at_an_ends_point_snaps_by_parameter() {
        use geom_core::spline::{KnotVector, Knots};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let loop_back = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                Knots::from(
                    KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0], 1).unwrap(),
                ),
                vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(1.0, 0.0, 0.0),
                    Point3::new(1.0, 1.0, 0.0),
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(0.0, -1.0, 0.0),
                ],
                vec![1.0; 5],
            )
            .unwrap(),
        ));
        let span = Span::new(&loop_back, (0.0, 1.0));
        assert_eq!(at_end(&span, 0.75, band).0.to_bits(), 1.0f64.to_bits());
        let across = Curve3::line(
            Point3::new(0.0, -1.0, 0.0),
            geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        );
        let other = Span::new(&across, (-1.0, 1.0));
        let (ra, rb) = (Read::of(&span), Read::of(&other));
        let mut found = crate::curve_pair::Found::default();
        let piece = |a: f64, b: f64| Piece { a, b, depth: 0 };
        let (pa, pb) = (piece(1.0 - 1e-6, 1.0), piece(-1e-6, 1e-6));
        read_polished(&mut found, (&ra, pa), (&rb, pb), [0.75, 0.0], (true, band));
        assert!(found.strayed.is_none());
        assert!(
            matches!(
                found.points.as_slice(),
                [m] if m.on_a == crate::curve_pair::Hit::End(crate::curve_pair::SpanEnd::Stop)
                    && (m.point - Point3::new(0.0, -1.0, 0.0)).norm() < 1e-12
            ),
            "the meeting is at the stop end it snapped to: {:?}",
            found.points
        );
    }

    /// **A tie between the two ends takes the start** (ledger row F46): a
    /// degree-1 polyline that comes back through its start's point at its
    /// span's middle, `0.5`, where the two ends' parameters are equally
    /// far. The place reads `0.5` at the start, the nearer-end choice ties,
    /// and the tie takes `t₀`, the start, its place the start's. Red where
    /// the tie takes the stop end.
    #[test]
    fn a_tie_between_the_ends_takes_the_start() {
        use geom_core::spline::{KnotVector, Knots};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let back = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                Knots::from(
                    KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0], 1).unwrap(),
                ),
                vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(1.0, 0.0, 0.0),
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(0.0, 1.0, 0.0),
                    Point3::new(0.0, -1.0, 0.0),
                ],
                vec![1.0; 5],
            )
            .unwrap(),
        ));
        let span = Span::new(&back, (0.0, 1.0));
        let (t, read) = at_end(&span, 0.5, band);
        assert_eq!(t.to_bits(), 0.0f64.to_bits(), "the tie takes the start");
        assert_eq!(
            read.place,
            Ok(crate::curve_pair::Place::End(
                crate::curve_pair::SpanEnd::Start
            ))
        );
    }

    /// The escalations a reading left on its frame, by predicate.
    fn escalated<R>(read: impl FnOnce() -> R) -> Vec<geom_core::Predicate> {
        let (_, record) = geom_core::k_stats::detached(read);
        record
            .recorded()
            .escalations
            .iter()
            .map(geom_core::k_stats::Escalation::predicate)
            .collect()
    }

    /// The x axis over `(0, 1)`, and a line along `y` through the axis's
    /// point at `x`, lifted `z` off it, over `(−1, 1)`.
    fn axis_and_cross(x: f64, z: f64) -> (Curve3<f64>, Curve3<f64>) {
        (
            Curve3::line(
                Point3::origin(),
                geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
            ),
            Curve3::line(
                Point3::new(x, 0.0, z),
                geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
            ),
        )
    }

    /// **A pair read whose outcome rests on a place carries the place's
    /// escalation, and one whose outcome does not leaves none**
    /// ([`super::super::pair_both`]): the x axis's parameter `1 − 5·10⁻⁹`,
    /// its chord to the stop end in the band's gap, so its place refuses.
    /// Against a line crossing the axis there the gap is zero, the outcome
    /// is the place's refusal, and its escalation is on the frame. Against
    /// the same line lifted `10⁻⁶` off the axis the gap is positive, no
    /// outcome rests on the place, and its escalation is superseded. Red
    /// where a zero gap supersedes or drops the records, which leaves a
    /// refusal with no escalation behind it, and where a positive gap
    /// splices them.
    #[test]
    fn a_pair_read_carries_the_escalation_its_outcome_rests_on() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let ta = 1.0 - 5e-9;
        let chord = crate::curve_pair::span::SpanRead::EndChord.erased();
        for (lift, carried) in [(0.0, true), (1e-6, false)] {
            let (x, cross) = axis_and_cross(ta, lift);
            let (a, b) = (Span::new(&x, (0.0, 1.0)), Span::new(&cross, (-1.0, 1.0)));
            let pair = crate::curve_pair::Pair::of(&a, &b, (ta, 0.0));
            let mut read = None;
            let left = escalated(|| {
                let places = (at_end(&a, ta, band).1, at_end(&b, 0.0, band).1);
                read = Some(super::super::pair_both(&a, &b, &pair, places, band).0);
            });
            assert_eq!(
                left.contains(&chord),
                carried,
                "lift {lift}: escalations {left:?}, read {:?}",
                read
            );
            if carried {
                assert!(
                    read.is_some_and(|r| r.is_err()),
                    "the place's refusal is the outcome"
                );
            }
        }
    }

    /// **The run arm reads only where the polished pair is in the run**
    /// (the module docs, "The reach and the run, past a span"; [`super::super::window_off`]):
    /// the x axis over `(0, 1)` and a line square to it, read at a pair on
    /// the axis at `x = 1.5`, past the span, with a window of reach 10
    /// and no bend, so both of the axis span's ends are within reach.
    /// Where the line crosses the axis at `1.5` the pair's gap is zero, the
    /// pair is in the run, and each end's clearance from the line (0.5 and
    /// 1.5) clears it: no meeting, and nothing held. Where the line crosses
    /// at `0.5` instead, the pair at `1.5` is `1` off it, not in the run,
    /// and the reach alone clears no end: the window holds the crossing at
    /// `0.5`, and the Off escalates. Red where the run arm never reads (the
    /// first escalates), and where any decided gap counts as in the run (the
    /// second clears the crossing).
    #[test]
    fn the_run_arm_reads_only_where_the_pair_is_in_the_run() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let bound = crate::curve_pair::WindowBound {
            floor: f64::NEG_INFINITY,
            reach: 10.0,
            bend: 0.0,
            members: f64::INFINITY,
            spans: crate::curve_pair::WindowSpans::MayPass,
        };
        for (crossing, cleared) in [(1.5, true), (0.5, false)] {
            let (x, cross) = axis_and_cross(crossing, 0.0);
            let (a, b) = (Span::new(&x, (0.0, 1.0)), Span::new(&cross, (-1.0, 1.0)));
            let tb = cross.param_near(x.eval(1.5), 0.0).unwrap();
            let candidate = crate::curve_pair::Candidate {
                point: x.eval(1.5),
                ta: 1.5,
                tb,
                bound: Some(bound),
                root: crate::curve_pair::Root::Unread,
                members: [crate::curve_pair::Members::Enclosed; 2],
            };
            let places = (at_end(&a, 1.5, band).1, at_end(&b, tb, band).1);
            let mut found = crate::curve_pair::Found::default();
            found.read_pair(&a, &b, candidate, places, band);
            assert!(
                found.points.is_empty(),
                "crossing {crossing}: {:?}",
                found.points
            );
            assert_eq!(
                found.held.is_empty(),
                cleared,
                "crossing {crossing}: held {:?}",
                found.held
            );
        }
    }

    /// **A pair read at a positive gap is no meeting.** Two parallel lines
    /// `10⁻⁶` apart, their pair read at the middle of each with no window
    /// bounded (floor `−∞`): the gap is decided positive, so the pair read
    /// finds no meeting, and with no floor to clear it the window's Off
    /// escalates. Red where a positive gap still reads each parameter's
    /// place as a side (the pair read would invent a meeting at a near
    /// miss).
    #[test]
    fn a_pair_read_at_a_positive_gap_is_no_meeting() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let x = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let near = Curve3::line(
            Point3::new(0.0, 1e-6, 0.0),
            geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        );
        let (a, b) = (Span::new(&x, (0.0, 1.0)), Span::new(&near, (0.0, 1.0)));
        let candidate = crate::curve_pair::Candidate {
            point: x.eval(0.5),
            ta: 0.5,
            tb: 0.5,
            bound: Some(crate::curve_pair::polish::undecided()),
            root: crate::curve_pair::Root::Unread,
            members: [crate::curve_pair::Members::Enclosed; 2],
        };
        let places = (at_end(&a, 0.5, band).1, at_end(&b, 0.5, band).1);
        let mut found = crate::curve_pair::Found::default();
        found.read_pair(&a, &b, candidate, places, band);
        assert!(
            found.points.is_empty(),
            "no meeting at a near miss: {:?}",
            found.points
        );
        assert!(!found.held.is_empty(), "the undecided window escalates");
    }

    /// **A pair read past a span is off it.** The `x` axis's segment
    /// `x ∈ [0, 1]` and a line square to it through `(1.5, 0, 0)`: their
    /// pair at `(1.5, 0)` has a zero gap, but its first parameter lies past
    /// the first span, so the pair read finds no meeting. At the walk's
    /// stop the hold keeps both parameters on their spans and this arm is
    /// not reached; the pair read is a reading of any pair, and this pins
    /// it. Red where a parameter past its span reads as an end.
    #[test]
    fn a_pair_read_past_a_span_is_off_it() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let x = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let up = Curve3::line(
            Point3::new(1.5, 0.0, 0.0),
            geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
        );
        let (a, b) = (Span::new(&x, (0.0, 1.0)), Span::new(&up, (-1.0, 1.0)));
        let pair = crate::curve_pair::Pair::of(&a, &b, (1.5, 0.0));
        let places = (at_end(&a, 1.5, band).1, at_end(&b, 0.0, band).1);
        let (read, _) = crate::curve_pair::pair_both(&a, &b, &pair, places, band);
        assert!(matches!(read, Ok(None)), "off the first span: {read:?}");
    }

    /// **A held window with a gap reads the gap as its slack.** Two arcs of
    /// the unit circle, the first ending at angle `0` and the second
    /// starting at `−δ`, `δ = 10⁻⁴`, before it: each held at its span's
    /// end, their half-tangents part by `180°`, and the arcs lie on each
    /// other over `δ`, so pairs within the band reach `δ` from the held
    /// ends while the pair's own gap is the chord of `δ`. The two-sided
    /// sine is `sin δ`, which proves no basin; the one-sided window reads
    /// `g = 1`, the slack `|q − p|`, and bounds a reach covering every
    /// such pair. Red where the slack drops the gap (the reach falls to
    /// about the band's escalation).
    #[test]
    fn a_held_window_with_a_gap_reaches_its_overlap() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let circle = super::super::meet_rows::circle([0.0; 3], [0.0, 0.0, 1.0], 1.0);
        let delta = 1e-4;
        let (a, b) = (
            Span::new(&circle, (-0.3, 0.0)),
            Span::new(&circle, (-delta, 0.3)),
        );
        let reach = reach_covers_its_pairs(
            (&a, (-0.01, 0.0), 0.0),
            (&b, (-delta, 0.01), -delta),
            band,
            4000,
        );
        assert!(reach.is_finite(), "the one-sided window bounds its reach");
    }

    /// **A held window long enough to come round again proves no basin.**
    /// Two arcs of the unit circle leaving angle `0` in opposite
    /// directions, each `3.3` rad long, so they lie on each other again
    /// past `π`, about `3` metres from the held ends. The half-tangents
    /// part by `180°` (`g = 1`), but the curvature over the window,
    /// `K = 2` over a span of `3.3`, takes it past the basin: no reach is
    /// bounded, and none is claimed short of the far pairs. Red where the
    /// basin drops both of its turns over the span (`sine = g`,
    /// `basin = sine`). It does not pin either turn alone: dropping one
    /// leaves `g − K·span`, and two arcs that leave a held pair `180°`
    /// apart and come within the band again turn by more than `g` over
    /// the window, which that reading refuses too.
    #[test]
    fn a_held_window_that_comes_round_again_bounds_no_reach() {
        // A band wide enough that the samples' spacing (about `10⁻³` rad)
        // finds the far pairs within it.
        let band = Band::new(1e-3, 1e-2).unwrap();
        let circle = super::super::meet_rows::circle([0.0; 3], [0.0, 0.0, 1.0], 1.0);
        let (a, b) = (
            Span::new(&circle, (-3.3, 0.0)),
            Span::new(&circle, (0.0, 3.3)),
        );
        let reach =
            reach_covers_its_pairs((&a, (-3.3, 0.0), 0.0), (&b, (0.0, 3.3), 0.0), band, 3000);
        assert!(!reach.is_finite(), "no reach is bounded: {reach:e}");
    }

    /// **A held window at a crease reads each span's own half-tangent.** A
    /// degree-2 spline creased at `0.5` (a double knot), its two legs
    /// leaving the crease `20°` apart and bending slightly, read as two
    /// spans meeting there. `ders1` at the crease is one side's
    /// derivative; read for both ends it puts the half-tangents `180°`
    /// apart (`g = 1`) where the legs part by `20°` (`g = sin 20°`), and
    /// the pairs within the band (`e = 10⁻³`), which reach about
    /// `e/sin 20°` along the legs, fall past the reach. Each end reads its
    /// own span's one-sided derivative and the curvature over its own side
    /// of the crease, and the reach covers them. Red where both ends read
    /// `ders1`; and where the curvature is read across the crease the
    /// bound is infinite, which the row refuses too.
    #[test]
    fn a_held_window_at_a_crease_reads_each_spans_own_half_tangent() {
        use geom_core::spline::{KnotVector, Knots};
        let band = Band::new(1e-4, 1e-3).unwrap();
        let (c, s) = (10f64.to_radians().cos(), 10f64.to_radians().sin());
        let crease = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                Knots::from(
                    KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
                ),
                vec![
                    Point3::new(-0.2 * c, 0.2 * s + 0.004, 0.0),
                    Point3::new(-0.1 * c, 0.1 * s, 0.0),
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(-0.1 * c, -0.1 * s, 0.0),
                    Point3::new(-0.2 * c, -0.2 * s - 0.004, 0.0),
                ],
                vec![1.0; 5],
            )
            .unwrap(),
        ));
        let (a, b) = (
            Span::new(&crease, (0.0, 0.5)),
            Span::new(&crease, (0.5, 1.0)),
        );
        let reach =
            reach_covers_its_pairs((&a, (0.45, 0.5), 0.5), (&b, (0.5, 0.55), 0.5), band, 4000);
        assert!(reach.is_finite(), "the one-sided window bounds its reach");
    }

    /// **F35's tie drops the step.** A step that moves its point exactly
    /// `16·slack` is a decided zero against its bound at `f64`, and an
    /// enclosure astride the bound is undecided: each is dropped, as a
    /// step past the bound is, while one short of it is taken. None of
    /// it reaches the verdict log. Red where the tie keeps the step.
    #[test]
    fn a_polish_step_at_its_bound_or_astride_it_is_dropped() {
        use geom_core::Interval;
        let bracket = geom_core::k_stats::Bracket::open();
        assert!(step_taken(15.0_f64, 1.0));
        assert!(!step_taken(16.0_f64, 1.0), "at the bound");
        assert!(!step_taken(17.0_f64, 1.0));
        let one = Interval::from_bounds(1.0, 1.0);
        assert!(step_taken(Interval::from_bounds(15.0, 15.5), one));
        assert!(
            !step_taken(Interval::from_bounds(15.5, 16.5), one),
            "astride the bound"
        );
        let recorded = bracket.finish();
        assert!(recorded.verdicts.is_empty() && recorded.escalations.is_empty());
    }

    /// **A run of kept pieces seeds one foot**: on a cubic that crosses
    /// itself, a point of one pass alone has one seed, and the crossing
    /// has two, one for each pass, for the kept pieces about it are two
    /// runs. Red where each kept piece seeds a foot of its own (several
    /// for either), and where one run is taken for all (one for the
    /// crossing).
    #[test]
    fn a_run_of_kept_pieces_seeds_one_foot() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let c = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(
                    vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    3,
                )
                .unwrap(),
                vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(3.0, 2.0, 0.0),
                    Point3::new(-2.0, 2.0, 0.0),
                    Point3::new(1.0, 0.0, 0.0),
                ],
                vec![1.0; 4],
            )
            .unwrap(),
        ));
        let span = Span::new(&c, (0.0, 1.0));
        let seeds = |q| super::feet(&Read::of(&span), q, band).unwrap();
        // `x(t) − ½ = (2t − 1)·(8t² − 8t + ½)`: the passes cross where the
        // second factor vanishes.
        let crossing = 0.5 - 0.1875f64.sqrt();
        for (t, passes) in [(0.3, 1), (crossing, 2)] {
            let at = seeds(c.eval(t));
            assert_eq!(at.len(), passes, "t = {t}: seeds {at:?}");
        }
    }

    /// **The walk's witnesses stand on polished feet.** A quadratic spline
    /// ending at the origin, which no closed form inverts, and a segment
    /// leaving that end square to it: the joint of a lofted wall. The feet
    /// of the segment's start on the spline are seeded at the middles of
    /// the pieces near it, up to about the band's escalation from the
    /// joint; a witness halfway between such a seed and the spline's end
    /// lies a few nanometres off the joint, in the band's gap of both
    /// spans' ends. Polished, every foot is the joint, an end of both spans,
    /// and gives none: the witnesses are the two middles, and no end's place
    /// is left undecided. Red where the seeds are taken as feet.
    #[test]
    fn the_walks_witnesses_stand_on_polished_feet() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let spline = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
                    .unwrap(),
                vec![
                    Point3::new(-1.0, -1.0, 2.0),
                    Point3::new(-0.4, -1.0, 1.3),
                    Point3::new(0.0, 0.0, 0.0),
                ],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let edge = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_y());
        let (a, b) = (Span::new(&spline, (0.0, 1.0)), Span::new(&edge, (0.0, 1.0)));
        let points = witnesses(&Read::of(&a), &Read::of(&b), band).unwrap();
        assert_eq!(points.len(), 2, "{points:?}");
        for (span, other) in [(&a, &b), (&b, &a)] {
            let feet: Vec<f64> = other
                .ends()
                .flat_map(|(_, q)| super::polished_feet(&Read::of(span), q, band).unwrap())
                .collect();
            let bracket = geom_core::k_stats::Bracket::open();
            let _ = span.witness_params(feet.iter().copied(), band);
            let left = bracket.finish().escalations;
            assert!(left.is_empty(), "the feet {feet:?}: {left:?}");
        }
    }

    /// The least distance between two pieces, `(s, t)` its pair: the
    /// best of a `n × n` grid, refined by Gauss–Newton held to the pieces.
    fn least_within(
        (a, pa): (&Curve3<f64>, (f64, f64)),
        (b, pb): (&Curve3<f64>, (f64, f64)),
        n: usize,
    ) -> (f64, (f64, f64)) {
        let gap = |s: f64, t: f64| (a.eval(s) - b.eval(t)).norm();
        #[allow(clippy::cast_precision_loss)]
        let at = |(lo, hi): (f64, f64), i: usize| lo + (hi - lo) * i as f64 / n as f64;
        let mut best = (f64::INFINITY, (pa.0, pb.0));
        for i in 0..=n {
            for j in 0..=n {
                let (s, t) = (at(pa, i), at(pb, j));
                let g = gap(s, t);
                if g < best.0 {
                    best = (g, (s, t));
                }
            }
        }
        let (mut s, mut t) = best.1;
        for _ in 0..50 {
            let (p, du) = a.ders1(s);
            let (q, dv) = b.ders1(t);
            let w = p - q;
            let (a11, a12, a22) = (du.dot(du), -du.dot(dv), dv.dot(dv));
            let (b1, b2) = (-du.dot(w), dv.dot(w));
            let det = a11 * a22 - a12 * a12;
            if det == 0.0 {
                break;
            }
            let ns = (s + (b1 * a22 - a12 * b2) / det).clamp(pa.0, pa.1);
            let nt = (t + (a11 * b2 - a12 * b1) / det).clamp(pb.0, pb.1);
            if gap(ns, nt) >= gap(s, t) {
                break;
            }
            (s, t) = (ns, nt);
        }
        (gap(s, t), (s, t))
    }

    /// A cubic whose `n` control points lie within `spread` of the circle
    /// of radius `r` about the origin in `z = 0`, from angle `from` over
    /// `turn`: a spline that crosses, grazes or clears the circle.
    fn about_the_circle(
        rng: &mut test_utils::fuzz::Rng,
        r: f64,
        (from, turn): (f64, f64),
        spread: f64,
    ) -> Curve3<f64> {
        let n = 4 + rng.below(4);
        #[allow(clippy::cast_precision_loss)]
        let points: Vec<Point3<f64>> = (0..n)
            .map(|i| {
                let step = turn / (n - 1) as f64;
                let th = from + step * i as f64;
                // Lifted off the chord's sagitta, so the spline lies at
                // the circle and the spread moves it across.
                let rr = r / (step / 2.0).cos() + rng.range(-spread, spread);
                Point3::new(rr * th.cos(), rr * th.sin(), 0.0)
            })
            .collect();
        let mut knots = vec![0.0; 4];
        #[allow(clippy::cast_precision_loss)]
        knots.extend((1..n - 3).map(|i| i as f64 / (n - 3) as f64));
        knots.extend([1.0; 4]);
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
                points,
                vec![1.0; n],
            )
            .unwrap(),
        ))
    }

    /// **Every stop of the walk polishes to its pieces' least distance**,
    /// the guard of
    /// `work/onehome/the-stops-settling-rests-on-where-the-pair-polish-lands.md`.
    /// The window's bound is sound at any polished pair (`pose`'s module
    /// docs, "The gap's lower bound"); whether it settles rests on where
    /// the Gauss–Newton polish from the pieces' middles lands. The draws
    /// are the three carrier pairs the walk stops on in that item's three
    /// sweep rows, a circle, a line or a spline against a spline, all in
    /// one plane about a unit circle. At every stop the polished pair's
    /// gap is within the zero of the pieces' least distance: a `32 × 32`
    /// grid over the two pieces, refined by Gauss–Newton held to them.
    /// Red where the stop reads its pieces' middles unpolished.
    #[test]
    fn every_stop_polishes_to_its_pieces_least_distance() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let mut rng = test_utils::fuzz::pinned("walk_stop_polish", 0x5709_d150);
        let circle = Curve3::circle(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let mut stops = [0usize; 3];
        for draw in 0..60 {
            let kind = draw % 3;
            let spread = rng.log_uniform(1e-4, 0.3);
            let from = rng.range(-1.0, 1.0);
            let turn = rng.range(0.3, 1.5);
            let spline = about_the_circle(&mut rng, 1.0, (from, turn), spread);
            let other = match kind {
                0 => circle.clone(),
                1 => {
                    let th = from + rng.range(0.0, 1.0);
                    let (c, s) = (th.cos(), th.sin());
                    let off = 1.0 + rng.range(-spread, spread);
                    Curve3::line(
                        Point3::new(off * c, off * s, 0.0),
                        geom::stated_direction(Vec3::new(-s, c, 0.0)),
                    )
                }
                _ => {
                    let turn = rng.range(0.3, 1.5);
                    about_the_circle(&mut rng, 1.0, (from, turn), spread)
                }
            };
            let span_other = match kind {
                0 => (from - 0.5, from + 2.0),
                1 => (-1.0, 1.0),
                _ => (0.0, 1.0),
            };
            let (a, b) = (
                Span::new(&other, span_other),
                Span::new(&spline, (0.0, 1.0)),
            );
            let logged = stop_log::during(|| {
                let _ = super::meet(&a, &b, band);
            });
            stops[kind] += logged.len();
            for (pa, pb, (s, t)) in logged {
                let polished = (other.eval(s) - spline.eval(t)).norm();
                let (least, at) = least_within((&other, pa), (&spline, pb), 32);
                assert!(
                    polished <= least + band.zero(),
                    "draw {draw} (kind {kind}): the stop on {pa:?} × {pb:?} polished to \
                     ({s:e}, {t:e}) at gap {polished:e}, the pieces' least {least:e} at {at:?}"
                );
            }
        }
        assert!(
            stops.iter().all(|&n| n > 0),
            "every carrier pair stops: {stops:?}"
        );
    }

    /// **A window's run is read at the speed out to its pair, and not at
    /// its pieces'**: a spline that sets out at a crawl and ends 1.6 m on at
    /// 3 m/s, its first piece paired with the point it reaches at the end,
    /// and a line through that point. The piece lies 1.6 m from the pair,
    /// over which the spline turns further than the angle there, so nothing
    /// is proved over the window. Read at the piece's own speed the run is a
    /// tenth of that, the basin is proved, and an Off at the pair would
    /// drop a meeting the piece holds. A piece beside the pair does bound
    /// its reach, so the row does not pass by proving nothing. Red too where
    /// the run is read a tenth as long.
    #[test]
    fn a_windows_run_is_read_at_the_speed_out_to_its_pair() {
        use geom::NurbsCurve3;
        use geom_core::spline::{KnotVector, Knots};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0], 2).unwrap();
        let net = [
            [0.0, 0.0],
            [0.001, 0.0],
            [0.002, 0.0],
            [0.6, 0.0],
            [1.5, 0.6],
        ]
        .map(|[x, y]| Point3::new(x, y, 0.0))
        .to_vec();
        let net = NurbsCurve3::new(Knots::from(knots), net, vec![1.0; 5]).unwrap();
        let curve = Curve3::Nurbs(std::sync::Arc::new(net));
        let (end, along) = curve.ders1(3.0);
        let across = Vec3::unit_z().cross(along).normalize();
        let line = Curve3::line(end, geom::stated_direction(across));
        let (a, b) = (Span::new(&curve, (0.0, 3.0)), Span::new(&line, (-0.1, 0.1)));
        let (ra, rb) = (Read::of(&a), Read::of(&b));
        let piece = |a, b| Piece { a, b, depth: 0 };
        let short = piece(-1e-6, 1e-6);
        // The premise: the run turns the spline past the angle at its end.
        let start = curve.ders1(0.0).1.normalize();
        let turn = start.cross(along.normalize()).norm();
        assert!(turn > 0.5, "the spline turns by a sine of {turn}");
        let far = window((&ra, piece(0.0, 1e-3), 3.0), (&rb, short, 0.0), band);
        assert!(!far.reach.is_finite(), "a run past the turn: {far:?}");
        let near = window((&ra, piece(2.999, 3.0), 3.0), (&rb, short, 0.0), band);
        assert!(near.reach.is_finite(), "a run beside the pair: {near:?}");
        // At an even speed too, where the run is the whole of what is read:
        // a piece 0.9 m round the unit circle from a line square to it.
        let circle = super::super::meet_rows::circle([0.0; 3], [0.0, 0.0, 1.0], 1.0);
        let line = Curve3::line(Point3::new(1.0, 0.0, 0.0), geom_core::UnitVec3::exact_x());
        let (a, b) = (
            Span::new(&circle, (-1.0, 1.0)),
            Span::new(&line, (-0.1, 0.1)),
        );
        let (ra, rb) = (Read::of(&a), Read::of(&b));
        for (from, bounded) in [(0.9, false), (0.0, true)] {
            let got = window(
                (&ra, piece(from, from + 1e-3), 0.0),
                (&rb, short, 0.0),
                band,
            );
            assert_eq!(got.reach.is_finite(), bounded, "{from} m round: {got:?}");
        }
    }
}

#[cfg(test)]
mod member_rows;
