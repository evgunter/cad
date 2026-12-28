//! **A periodic channel's period, and the one rule a whole turn is
//! decided by.**
//!
//! [`Period`] answers every whole-period question of a channel: which
//! deck element a joint is on ([`Period::decide`]), how far `k` periods
//! shift ([`Period::times`]) and where they move a value
//! ([`Period::moved`]), and whether an extent along the channel is
//! short of one turn, a whole turn, or over one ([`Period::turn`]).
//!
//! # The turn rule
//!
//! The quantity is the headroom `h = period − extent`, crossed to metres
//! through the rate pair (`[tolerance.margins]` clause (iii); the module
//! docs of [`crate::predicate`], *The rate pair*). It is read for three
//! different questions — "not over", "strictly partial", "a whole turn"
//! — so the rule fixes the reading and leaves the disposition to the
//! caller: [`Turn`] has three values, and each question has its one
//! home ([`Period::not_over`], [`Period::strictly_partial`],
//! [`Period::whole_turn`]) for a site that asks it.
//!
//! The rate is typed. An [`Exact`] rate (a circle's radius, an authored
//! angle on its arm) reads `h` once. A [`Bounded`] rate (an ellipse, a
//! spiric, a chart image) reads it at both ends, each verdict on the end
//! that makes it sound:
//! - [`Turn::Over`] needs `h` at the inf rate definitely negative: a
//!   lower bound on the overlap's length past the band;
//! - [`Turn::Short`] needs `h` at the inf rate definitely positive;
//! - [`Turn::Whole`] needs `h` at the sup rate within the zero band: only
//!   an upper bound certifies that the extent is metrically a whole turn.
//!
//! Any other pair is [`TurnUndecided`]: on the inf reading's own margin
//! where it is in the band, on the caller's straddle row where the two
//! readings are decided and straddle the band
//! ([`crate::k_stats::straddle`]). At an `Exact` rate the two reads are
//! one, so `Whole` is `Zero` and no straddle can arise; that is why an
//! `Exact` site names no straddle row ([`TurnRows`]).
//!
//! # The extent cannot be reversed
//!
//! The extent enters as an [`Extent`], whose constructors each say why
//! it is not negative: [`Extent::forward`] decides `0 < t1 − t0` at a
//! positive rate, [`Extent::hull`] folds a hull's least and greatest
//! itself, [`Extent::decide_signed`] reads a signed net quantity's
//! magnitude after deciding its sign, and a certified edge's comes from
//! its certificate; a sum of extents is one. The field is private, and
//! the rule reads only a headroom it forms itself ([`Headroom`]), so no
//! bare value reaches it:
//!
//! ```compile_fail,E0423
//! let _ = geom_core::period::Extent(1.0_f64);
//! ```
//!
//! ```compile_fail,E0423
//! use geom_core::period::{Exact, Headroom, TurnRate as _, TurnRows};
//! let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
//! let _ = Exact::new(1.0_f64).read(TurnRows::exact(geom_core::LeastTurn::Conditioning), Headroom(7.0), band);
//! ```
//!
//! Their twins, through the doors, compile:
//!
//! ```
//! use geom_core::period::{Exact, Extent, Period, TurnRows};
//! let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
//! let extent = Extent::hull([1.0_f64, 0.0]).unwrap();
//! assert_eq!(extent.get(), 1.0);
//! let _ = Period::new(7.0_f64).turn(TurnRows::exact(geom_core::LeastTurn::Conditioning), extent, Exact::new(1.0), band);
//! ```

use crate::NonzeroSign;
use crate::decision::Names;
use crate::k_stats::{decide_nonzero_reported, decide_reported, straddle};
use crate::predicate::{
    Band, Decide, Decided, Indeterminate, InfSpeed, Margin, MarginDiag, Sign, SupSpeed,
};
use crate::real::Real;

/// Why a [`Period`] decided no branch.
#[derive(Clone, Debug)]
pub enum BranchMiss<E = Indeterminate> {
    /// A half-period mark is undecided: the gap is not resolved to one
    /// branch at this width (D4 ¶3, escalate-never-guess). A gap that is
    /// not a finite number, or whose branch no `i32` names, decides no
    /// mark either, and reads here with an invalid margin.
    Undecided(E),
    /// The gap sits ON a half-period mark (the mark decided Zero): it
    /// is half a period from two branches and is the gap of neither — a
    /// stored image half a period off (`topo::pcurves` reads a sphere's
    /// twin as its own orbit point, with half the period, so a twin is
    /// never this). It carries the mark's Zero, as the walk decided it.
    OnMark(Decided),
}

/// Where [`Period::decide`] stopped short of a branch: the miss, and the
/// two branches `[j, j + 1]` either side of the mark it stopped on (none
/// for a gap that names no mark at all, or where `j + 1` is past
/// `i32::MAX`).
#[derive(Clone, Debug)]
pub struct WalkStop<E = Indeterminate> {
    /// Why no branch was decided.
    pub miss: BranchMiss<E>,
    /// The branches either side of the mark the walk stopped on.
    pub astride: Option<[i32; 2]>,
}

impl<E> WalkStop<E> {
    /// The stop with an undecided mark's escalation read through `f`.
    fn map<F>(self, f: impl FnOnce(E) -> F) -> WalkStop<F> {
        WalkStop {
            miss: match self.miss {
                BranchMiss::Undecided(cause) => BranchMiss::Undecided(f(cause)),
                BranchMiss::OnMark(zero) => BranchMiss::OnMark(zero),
            },
            astride: self.astride,
        }
    }
}

/// Which end of a one-period window holds its own copy
/// ([`Period::above`], [`Period::at_or_above`]).
#[derive(Clone, Copy, Debug)]
enum Closed {
    /// `(a, a + P]`.
    Upper,
    /// `[a, a + P)`.
    Lower,
}

/// **A periodic channel's period**: the length one whole turn of the
/// channel spans, which every whole-period question of that channel is
/// asked of. Today that is τ in azimuth, its half on a sphere joint's
/// orbit (whose twin sits half a period over), and the first-channel
/// period a loop walk decides its joints in. Three questions go through
/// it:
/// - a joint's deck element, decided by the half-period marks
///   ([`Period::decide`]);
/// - a deck element's shift, `k` periods as a length ([`Period::times`]),
///   and a value moved by it ([`Period::moved`]: an end of a domain the
///   period is stated by moves to the other end itself);
/// - whether an extent along the channel is short of one turn, a whole
///   turn, or over one ([`Period::turn`]).
///
/// No whole-period integer that an answer rests on is read off a value:
/// [`Period::decide`] decides it through the marks, and every other
/// integer is structure. [`Period::turn_from`] counts turns off an `f64`
/// for a schedule, which decides nothing.
/// A chart places its angles in principal windows by deciding turns
/// off them through these marks (`geom::Window`, and `geom_brep`'s
/// placement, which re-exports this type).
///
/// It is not comparable: one period has two statings (a length, a
/// domain's two ends), and no `==` over them is the period's equality.
#[derive(Clone, Copy, Debug)]
pub struct Period<T> {
    stated: Stated<T>,
}

/// How a period is stated: as its length, or as the two ends of the
/// domain one turn of the channel spans.
#[derive(Clone, Copy, Debug)]
enum Stated<T> {
    /// The length of one turn.
    Length(T),
    /// The channel's domain `[lo, hi]`, whose two ends are one point of
    /// the channel a turn apart.
    Domain {
        /// The domain's low end.
        lo: T,
        /// The domain's high end.
        hi: T,
    },
}

/// Which end of a parameter's domain `[lo, hi]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DomainEnd {
    /// The domain's low end.
    Low,
    /// The domain's high end.
    High,
}

/// **The end of the domain `(lo, hi)` that `x` is exactly at**, `None`
/// where it is at neither: the one home of "is this stored value this
/// domain's end". The read is structure, of two copies of one stored
/// number ([`crate::is_exact_zero`] of the difference): a value the
/// kernel placed AT a domain's end (a row on a chart's side, a corner)
/// was written from that end and is its bits; a value that merely lands
/// near it, or encloses it with width, is not at it. `lo` is asked
/// first, so a domain whose two ends are one value reads
/// [`DomainEnd::Low`].
///
/// What it reads at each scalar ([`crate::is_exact_zero`]'s reading):
/// - `f64`: `x == lo`, up to the sign of zero;
/// - `Interval`: `x` and `lo` the same point; an enclosure with width
///   that contains `lo` is at neither end;
/// - `Dual`, `Sym`: the value channel alone. A value at `lo` whose
///   derivative is not `lo`'s, and another expression with `lo`'s value,
///   both read as at `lo`. So the answer names WHERE a value sits, and
///   is never licence to put the end in the value's place: a caller that
///   needs the end's own channels reads them from the end
///   ([`Period::moved`] does not ask this at all).
///
/// It is not a decision: a caller that takes `None` for a value within
/// rounding of an end must be one that reads the value some other way
/// (a refusal, a wider route), never one that concludes the value is
/// inside the domain.
pub fn domain_end<T: Real>(x: T, (lo, hi): (T, T)) -> Option<DomainEnd> {
    if crate::is_exact_zero(x - lo) {
        Some(DomainEnd::Low)
    } else if crate::is_exact_zero(x - hi) {
        Some(DomainEnd::High)
    } else {
        None
    }
}

impl Period<f64> {
    /// **The turn that holds `t`, counted from the one that starts at
    /// `start`**: `k` with `t` in `[start + kP, start + (k + 1)P)`, by one
    /// floored quotient, so a `t` within rounding of a turn's end may be
    /// named on either side of it. Where a reader's walk over the turns
    /// begins or ends, and never an answer: a reader whose answer turns
    /// on the side asks [`Period::at_or_above`]. `None` where the count
    /// is not a number an `i32` holds.
    #[must_use]
    pub fn turn_from(self, t: f64, start: f64) -> Option<i32> {
        let k = ((t - start) / self.length()).floor();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a whole number inside i32's range"
        )]
        (k.abs() < f64::from(i32::MAX)).then_some(k as i32)
    }
}

impl<T: Real> Period<T> {
    /// The channel's period, one whole turn of it.
    pub fn new(length: T) -> Self {
        Self {
            stated: Stated::Length(length),
        }
    }

    /// **The period of a channel closed over the domain `[lo, hi]`**
    /// (a spline chart closed in a direction, over that direction's knot
    /// domain): its length is `hi − lo`, and its two ends are the same
    /// point of the channel one turn apart, which [`Period::moved`]
    /// reads as stated.
    pub fn of_domain(lo: T, hi: T) -> Self {
        Self {
            stated: Stated::Domain { lo, hi },
        }
    }

    /// **An angle's period, `τ`**: one turn, as a period. What a conic's,
    /// a spiric's and an analytic chart's angle channels each state
    /// (`geom::conic_period`, `geom::spiric_period`,
    /// `geom::Surface::angle_periods`), and what a channel that is an
    /// angle by construction reads (an azimuth, a sweep's or a revolve's
    /// angle).
    pub fn angle() -> Self {
        Self::new(T::tau())
    }

    /// The period as a length.
    pub fn length(self) -> T {
        match self.stated {
            Stated::Length(length) => length,
            Stated::Domain { lo, hi } => hi - lo,
        }
    }

    /// **`x` moved `k` whole periods.** For a period stated by its
    /// domain's two ends ([`Period::of_domain`]), one period up is
    /// `hi + (x − lo)` and one period down is `lo + (x − hi)`: the value
    /// re-anchored on the other end, the same real as `x ± (hi − lo)`.
    /// No test is made and no branch taken on `x`. A value that IS an
    /// end has a zero offset from it, so it moves to the other end
    /// itself: `lo` moved one period is `hi` at every scalar, where
    /// `lo + (hi − lo)` rounds at `f64` and has width at an enclosure
    /// scalar. Every other move, `k` other than one step either way and
    /// every move of a period stated as a length, adds
    /// [`Period::times`]`(k)`.
    ///
    /// What the one step reads at each scalar, all by the arithmetic:
    /// - `f64`: `hi + (lo − lo)` is `hi`'s bits; a value an ulp off `lo`
    ///   lands that ulp's image off `hi`.
    /// - `Interval`: the difference of two equal points is the point
    ///   zero, so the end moves to the other end as a point; a value
    ///   with width moves with its width.
    /// - `Dual`: the derivative is `hi′ + x′ − lo′`, the move's own, so
    ///   a value passing through `lo` with a derivative of its own keeps
    ///   it.
    /// - `Sym`: the expression `hi + (x − lo)`, the same function of
    ///   the parameters as `x + (hi − lo)`; nothing is read off its
    ///   value.
    pub fn moved(self, x: T, k: i32) -> T {
        match (self.stated, k) {
            (Stated::Domain { lo, hi }, 1) => hi + (x - lo),
            (Stated::Domain { lo, hi }, -1) => lo + (x - hi),
            _ => x + self.times(k),
        }
    }

    /// Half the period, as a length: how far an offset may sit from a
    /// whole number of periods and still be nearer it than the next.
    pub fn half(self) -> T {
        self.length() / (T::one() + T::one())
    }

    /// `k` whole periods, as a length: a deck element's shift, or the
    /// advance of a winding of `k`.
    pub fn times(self, k: i32) -> T {
        T::integer(k) * self.length()
    }

    /// `k` windings of this channel as a rate per unit of a carrier's
    /// parameter: [`Period::times`]`(k)` of this channel's period over
    /// the carrier's `period`. A winding becomes a slope only here, read
    /// through the two periods it is counted in (C4). Exact at `f64`
    /// for the counts a closed-form table holds; at `Interval` it is a
    /// tight enclosure of the ratio.
    pub fn rate(self, k: i32, carrier: Period<T>) -> T {
        self.times(k) / carrier.length()
    }

    /// **`t`'s margins from the start and the stop of the span
    /// `(lo, hi)`, each also read on `t`'s copy a period away**: the
    /// start's is the greater of `t − lo` and `hi − (t + P)`, the stop's
    /// the greater of `hi − t` and `(t − P) − lo`. Each is negative only
    /// where `t` is past that end on its own copy and before the other
    /// end on the copy a period away, so a box named whole on one copy
    /// whose other copy reaches into the span reads no end decided past.
    ///
    /// **In the gap that a span shorter than a period leaves, one margin
    /// is negative and the other is not**, and which one is the copy's
    /// doing: the stop's for a `t` past the stop, the start's for the copy
    /// a period back. Either is the distance to the nearer end. So a
    /// reader that puts both signs on its record names `t` by a rule that
    /// no rounding decides ([`Period::at_or_above`] the start, where the
    /// stop's is the negative one throughout), or reads [`Period::inside_by`],
    /// which is one number for both copies.
    ///
    /// A `t` inside the span reads its own distance from either end on its
    /// own copy, and the copy's reading is never above it. A reader
    /// takes the period from its carrier (`geom::Curve3::period`), never
    /// one of its own, and meters the margins itself. One that has named `t` in
    /// the turn from the start and wants the two copies that a box so named holds,
    /// and no margin, reads [`Period::copies_from`].
    pub fn span_margins(self, t: T, (lo, hi): (T, T)) -> (T, T) {
        let p = self.length();
        ((t - lo).max(hi - (t + p)), (hi - t).max((t - p) - lo))
    }

    /// **How far inside the span `(lo, hi)` `t` lies**, negative past it:
    /// the lesser of [`Period::span_margins`]. In the gap it is the
    /// distance to the nearer end, the same number for the copy past the
    /// stop and the one before the start, so a tie between the two does
    /// not show in it.
    pub fn inside_by(self, t: T, span: (T, T)) -> T {
        let (start, stop) = self.span_margins(t, span);
        start.min(stop)
    }
}

/// A step of [`last_and_first`]: the `i` asked, and what was answered.
type Asked<A> = (i32, A);

/// **The last `i` that holds and the first that does not**, each with what
/// was answered there, for an `ask` that holds (`Ok`) at 0, where it
/// answered `at_zero`, and is monotone (`Ok` below some `i*`, `Err` from it
/// on). It gallops out 1, 2, 4, ... to the first `Err`, then bisects between
/// it and the last `Ok`, asking O(log i*). `None` where `ask` holds through
/// `i32::MAX`.
fn last_and_first<A>(
    at_zero: A,
    mut ask: impl FnMut(i32) -> Result<A, A>,
) -> Option<(Asked<A>, Asked<A>)> {
    let (mut held, mut next) = ((0, at_zero), 1);
    let mut failed = loop {
        match ask(next) {
            Err(a) => break (next, a),
            Ok(_) if next == i32::MAX => return None,
            Ok(a) => (held, next) = ((next, a), next.saturating_mul(2)),
        }
    };
    while failed.0 - held.0 > 1 {
        let mid = held.0 + (failed.0 - held.0) / 2;
        match ask(mid) {
            Ok(a) => held = (mid, a),
            Err(a) => failed = (mid, a),
        }
    }
    Some((held, failed))
}

impl<T: Decide> Period<T> {
    /// **Whether the stop's margin of [`Period::span_margins`] was read
    /// against the start**, on `t`'s copy a period back: whether that copy
    /// is nearer the start than `t` is the stop. It says whose chord to
    /// quote beside the margin, and answers nothing. **A tie takes the
    /// stop**: the two distances are then one, so the margin is as much the
    /// stop's.
    pub fn start_is_nearer(self, t: T, (lo, hi): (T, T)) -> bool {
        use crate::k_stats::{Pick, steer};
        let by = ((t - self.length()) - lo) - (hi - t);
        steer(PeriodRow::NearerEnd, Margin::of(by), "F76") == Pick::Positive
    }

    /// **A branch, decided as structure**: the whole number of periods
    /// `k` with `|gap − k·length| < length/2`, as the integer it is. It
    /// is read off the half period of room a branch has, by sign
    /// decisions against the half-period marks (`name`, metered through
    /// `meter`), read outward from zero, never by rounding the gap. The
    /// marks either side of zero first; then, on the side the gap lies,
    /// the marks 1, 2, 4, 8, ... periods out until one is not cleared
    /// (decided past, away from zero), and a bisection between it and
    /// the last cleared. A gap that clears a mark clears every mark
    /// nearer zero (the meter grows with the gap's distance from the
    /// mark), so the mark the walk stops on is the first, from zero, that
    /// the gap does not clear; where that mark decides Zero
    /// ([`BranchMiss::OnMark`]) the gap is within the band's zero of it
    /// in the meter's units, and the branches astride it are the gap's
    /// own nearest. Out to two periods the marks asked are the ones a
    /// step-by-step walk asks, in its order.
    ///
    /// No cap: the walk asks O(log k) marks however far out the gap
    /// lies, and stops only on a mark it does not clear. Once images are
    /// placed over their edges' spans (C4's placement, unit B of the
    /// `[ev]` PR 5142 answer), a joint's gap is within about two periods
    /// and the walk is a handful of decisions; until then a carrier
    /// stated far off puts its gap that far out. A gap that is not
    /// finite, or whose branch is past `i32`, decides nothing and stops
    /// as undecided.
    ///
    /// # Errors
    ///
    /// [`WalkStop`]: a mark undecided, or the gap on a mark, each with
    /// the branches astride it.
    pub fn decide<N: Names>(
        self,
        name: N,
        gap: T,
        meter: impl Fn(T) -> Margin<T>,
        band: Band,
    ) -> Result<i32, WalkStop> {
        self.asked(name, gap, meter, band)
            .map_err(|stop| stop.map(N::erase))
    }

    /// [`Period::decide`], keeping an undecided mark as `name`'s own
    /// escalation, so the stop still says which decision it was.
    ///
    /// # Errors
    ///
    /// As [`Period::decide`].
    pub fn asked<N: Names>(
        self,
        name: N,
        gap: T,
        meter: impl Fn(T) -> Margin<T>,
        band: Band,
    ) -> Result<i32, WalkStop<N::Escalation>> {
        self.walk(gap, |past| decide_reported(name, meter(past), band))
    }

    /// The walk of [`Period::decide`], `read` classifying how far the gap is
    /// past a mark.
    fn walk<E>(self, gap: T, read: impl Fn(T) -> Result<Decided, E>) -> Result<i32, WalkStop<E>> {
        // A gap that names no branch reads as an unreadable margin, and
        // the funnel records it as it records any. Two paths reach it: a
        // gap that is not finite, which decided no mark, and a gap that
        // clears the mark past `i32::MAX`, whose branch no `i32` names.
        // A stop ON a mark keeps that mark's own miss (`across` below).
        let unnamed = || WalkStop {
            miss: BranchMiss::Undecided(match read(T::from_f64(f64::NAN)) {
                Err(cause) => cause,
                Ok(decided) => unreachable!("an unreadable margin classified {decided:?}"),
            }),
            astride: None,
        };
        if !crate::real::is_finite_length(gap) {
            return Err(unnamed());
        }
        let half = T::from_f64(0.5);
        // The mark `i + ½` periods up (`up`), or `i + ½` down, and
        // whether the gap clears it: decided past it, away from zero.
        // Answered `Ok` where it clears it, `Err` where it does not.
        // Spelled `k + side` with `k` the branch below or above it, as
        // a step-by-step walk spells it, so the forms a decision builds
        // are that walk's.
        let mark = |i: i32, up: bool| {
            let at = if up {
                T::integer(i) + half
            } else {
                T::integer(-i) + (T::zero() - half)
            };
            let said = read(gap - at * self.length());
            let past = if up { Sign::Positive } else { Sign::Negative };
            match said {
                Ok(at) if at.sign == past => Ok(said),
                Ok(_) | Err(_) => Err(said),
            }
        };
        // The branch across the first mark, from zero, the gap does not
        // clear: `i` periods out where the gap is decided short of it,
        // else the stop on it with the branches astride it.
        let across = |i: i32, up: bool, sign: Result<Decided, E>| {
            // The branch is `±i`, which an `i32` always names; the pair
            // astride the mark is named only where both of its ends are
            // (not past `i32::MAX`), and the stop keeps the mark's own
            // miss either way.
            let astride = || {
                let i = i64::from(i);
                let [lo, hi] = if up { [i, i + 1] } else { [-i - 1, -i] };
                Some([i32::try_from(lo).ok()?, i32::try_from(hi).ok()?])
            };
            match sign {
                Ok(
                    zero @ Decided {
                        sign: Sign::Zero, ..
                    },
                ) => Err(WalkStop {
                    miss: BranchMiss::OnMark(zero),
                    astride: astride(),
                }),
                Ok(_) => Ok(if up { i } else { -i }),
                Err(cause) => Err(WalkStop {
                    miss: BranchMiss::Undecided(cause),
                    astride: astride(),
                }),
            }
        };
        let (up, at_zero) = match mark(0, true) {
            Ok(past) => (true, past),
            Err(
                sign @ (Ok(Decided {
                    sign: Sign::Zero, ..
                })
                | Err(_)),
            ) => return across(0, true, sign),
            Err(Ok(_)) => match mark(0, false) {
                Ok(past) => (false, past),
                Err(sign) => return across(0, false, sign),
            },
        };
        // Mark 0 is cleared. The marks the gap clears are those nearer
        // zero, so the mark found is the first uncleared from zero.
        match last_and_first(at_zero, |i| mark(i, up)) {
            Some((_, (i, sign))) => across(i, up, sign),
            None => Err(unnamed()),
        }
    }

    /// **`t` renamed by whole periods to within half a period of
    /// `reference`**: `t + k·length` with `|t + k·length − reference| ≤
    /// length/2`, the one whole-period rename of a channel. `k` is decided
    /// as [`Period::decide`] decides a branch, through the half-period
    /// marks about `reference` at [`Band::least`], never by a floor or a
    /// rounding of the gap: a floor of an enclosure about the reference's
    /// antipode is a whole period wide, a mark decision there is not.
    ///
    /// **A tie takes the upper copy**, `reference + length/2`: where a
    /// mark decides zero or is undecided, `k` is the branch above it. That
    /// is the side `geom::Window`'s `(a, a + τ]` closes and `atan2(0, −1)
    /// = π` reads, stated here once. Either copy names the same point, so
    /// no outcome of a mark is a reading, and the marks are decided
    /// outside the log (`docs/predicate-dimension-audit.md` row F31, a
    /// renaming between copies equal modulo a period).
    ///
    /// **Over an enclosure the answer is a name, and not every member's own
    /// copy.** One `k` renames the whole box, so where the box is astride the
    /// mark, part of it lies more than half a period from `reference`: the
    /// bound above holds of a point, and of a box clear of the marks. A run
    /// or a length read off the difference is then one that a member may not
    /// have. Where the shorter way round is what is asked, it ends at
    /// [`Period::beside`].
    ///
    /// **A span's middle as the reference** (the argument the sites that
    /// rename a parameter onto a span and read it only against the span's
    /// ends cite). A parameter inside the span lies within half the span
    /// of the middle and lands on its own copy. Only one half a period
    /// from the middle is in doubt: on a span shorter than a period it is
    /// outside the span on either copy, and on a whole-period span it IS
    /// the span's end, which lands on the upper one, `hi`, and every
    /// reader of an end reads `lo` and `hi` alike. That holds for a point.
    /// An enclosure is renamed whole by one `k`, so a box astride the
    /// middle's antipode lands on one copy, and where the span's gap is
    /// narrower than the box, part of it lies inside the span on the copy
    /// a turn away: a reader of such a box against the ends reads each
    /// side on both copies, through [`Period::span_margins`], the copy
    /// rule's home.
    ///
    /// `k = 0` returns `t` itself, bit for bit. A `t` or `reference` that
    /// is not finite, or a gap no `i32` of periods names, has no copy, and
    /// reads NaN.
    ///
    /// A rename into a window that STARTS at a value, rather than one
    /// centred on it, is [`Period::above`] (`(a, a + P]`) or
    /// [`Period::at_or_above`] (`[a, a + P)`): `near` about `a + P/2`
    /// rounds that centre, so it does not hold the window's end exactly.
    #[must_use]
    pub fn near(self, t: T, reference: T) -> T {
        match self.near_turns(t, reference) {
            Some(0) => t,
            Some(k) => t + self.times(k),
            None => T::from_f64(f64::NAN),
        }
    }

    /// **The count of periods [`Period::near`] moves `t` by**: `near`'s one
    /// decision, for a reader that names several parameters by the copy
    /// it names one by (a bracket's two ends by its root's), adding
    /// [`Period::times`] of the one count to each. `None` where `near`
    /// reads NaN.
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F31): the mark walk's choice of a branch, no outcome a reading"
    )]
    pub fn near_turns(self, t: T, reference: T) -> Option<i32> {
        crate::k_stats::unlogged("F31", || {
            // A mark proved and a mark left undecided stop the walk with the
            // same two copies, so no proof is asked for.
            match self.walk(reference - t, |past| {
                crate::k_stats::side_of_a_pick(PeriodRow::NearMark, Margin::of(past))
            }) {
                Ok(k) => Some(k),
                Err(WalkStop { astride, .. }) => astride.map(|[_, upper]| upper),
            }
        })
    }

    /// **`t` renamed by whole periods into `(a, a + length]`**, the
    /// window open at `a`: a copy that reads `a` itself moves a whole
    /// period, so an arc from `a` to a value equal to it is a whole turn,
    /// never zero length. The open end is decided on `t`'s copy
    /// [`Period::near`] `a`, against `a` itself, so it holds exactly: a
    /// `t` equal to `a` reads `a + length`, and one past it by an ulp
    /// reads itself.
    ///
    /// **A tie takes the closed end.** Where the copy's side of `a`
    /// decides zero or is undecided, the answer is the copy at
    /// `a + length`, as [`Period::near`]'s tie takes its upper copy. The
    /// two copies name the same point, but not the same window: an extent
    /// formed off it (an arc's `t1 − t0`, a whole turn or none) rests on
    /// the pick. It is outside the log (F31) because at `f64` the side is
    /// a float difference's sign, which is exact. A caller that forms an
    /// extent off the window at an enclosure scalar must decide the side
    /// at its own band. Its twin closed at `a` is [`Period::at_or_above`].
    #[must_use]
    pub fn above(self, t: T, a: T) -> T {
        self.in_window(t, a, Closed::Upper)
    }

    /// **`t` renamed by whole periods into `[a, a + length)`**, the
    /// window closed at `a`: a `t` equal to `a` reads itself, bit for bit,
    /// and one equal to `a + length` reads `a`'s copy. A tie (the copy's
    /// side of `a` decided zero or undecided) takes the closed end, the
    /// copy at `a`. A point copy just under `a` whose lift rounds onto
    /// `a + length`, the excluded end, reads `a` too (at `f64`, every
    /// finite value). An enclosure that ties there is not folded: it
    /// keeps the lifted copy, which it encloses, and may reach past
    /// `a + length`. The twin open at `a`, and what rests on the pick, is
    /// [`Period::above`].
    #[must_use]
    pub fn at_or_above(self, t: T, a: T) -> T {
        self.in_window(t, a, Closed::Lower)
    }

    /// **Every copy in `[a, a + length)` that a `t` named by
    /// [`Period::at_or_above`] stands for**. A point is its own. A box named so
    /// may run past `a + length`, and its members there are named a turn back:
    /// where `t` is not shown at or short of `a + length`, this holds both
    /// copies. **It holds no copy a turn on**: a box astride `a` has members
    /// before it, which that window names near its top, and whoever reads a
    /// place against the top reads it against `a` too. A margin that says how far
    /// inside a span a place is, on whichever copy it is, is
    /// [`Period::span_margins`]'s.
    #[must_use]
    pub fn copies_from(self, t: T, a: T) -> T {
        let turn = self.length();
        (t - (a + turn)).select_le_zero(t, t - turn)
    }

    /// **The raw run from `from` to `to`**, forward round the turn, in
    /// `[0, length]`: the run from `from` to the least copy `to + k·length`
    /// not behind it. A point's run is held to `length` where its rounding
    /// passes it. A run is a raw extent, read against a period only by the
    /// turn rule ([`Period::turn`]); a sketch's own forward turn is
    /// `profile::sugar::swept`, which folds a turn's fraction instead.
    ///
    /// **About `from`.** A `to` equal to `from` runs nothing, never a whole
    /// turn: a caller whose two ends may name one point and mean a whole
    /// turn says so itself. A `to` a hair behind `from` runs a hair short
    /// of a whole turn, which may round to `length` itself, never to
    /// nothing ([`Period::at_or_above`]'s point fold onto `from` is the
    /// window's, not the run's). An enclosure with a copy astride `from`
    /// holds runs of nothing and of nearly a whole turn at once, and runs
    /// `[0, length]`, where every run lies.
    ///
    /// **`k` is decided only where the run jumps**, on the sides of `from`
    /// that copies of `to` lie: two sides from a turn behind `from` to short
    /// of a turn ahead, on `from` and either side of it alike, and O(log k)
    /// past that. A side that ties (decided zero, or undecided) counts as
    /// ahead. `k = 0` runs `to − from`.
    ///
    /// A `to` or `from` that is not finite, or a `to` that is, or over an
    /// enclosure may be, `i32::MAX` periods or more from `from`, reads NaN.
    #[must_use]
    pub fn run_from(self, from: T, to: T) -> T {
        self.run(from, to).0
    }

    /// **Where the run from `from` to `to` ends** ([`Period::run_from`]):
    /// `to`'s own copy, never `from` and a rounded run past it. Which copy is
    /// the run's one choice, so the two agree to a rounding: the least copy of
    /// `to` not behind `from`, `to` itself, bit for bit, where that moves it by
    /// no period. At a run of nothing, a point on `from` ends there and one a
    /// hair behind it ends a hair short of a period on. An enclosure with a
    /// copy astride `from` ends anywhere from `from` to a period past it, since
    /// its members may end on any copy that meets that stretch.
    #[must_use]
    pub fn run_end(self, from: T, to: T) -> T {
        self.run(from, to).1
    }

    /// The run from `from` to `to` and where it ends: the one choice behind
    /// [`Period::run_from`] and [`Period::run_end`].
    fn run(self, from: T, to: T) -> (T, T) {
        use crate::k_stats::{Pick, respell};
        // Copy `k`'s run and where it ends, both rising in `k`.
        let run = |k: i32| {
            let end = match k {
                0 => to,
                k => to + self.times(k),
            };
            (end - from, end)
        };
        // `Ok` where copy `k` is ahead of `from` or ties with it.
        let ahead = |k: i32| match respell(PeriodRow::RunBehind, Margin::of(run(k).0), "F31") {
            Pick::Negative => Err(Pick::Negative),
            at @ (Pick::Positive | Pick::Tie) => Ok(at),
        };
        // The least copy not behind `from`: the last ahead going down from
        // copy 0, or the first going up. It ties if any copy does.
        let least = match ahead(0) {
            Ok(at) => last_and_first(at, |i| ahead(-i)).map(|((i, at), _)| (-i, at)),
            Err(at) => last_and_first(at, |i| match ahead(i) {
                Ok(at) => Err(at),
                Err(at) => Ok(at),
            })
            .map(|(_, first)| first),
        };
        let Some((k, at)) = least else {
            let nan = T::from_f64(f64::NAN);
            return (nan, nan);
        };
        let (gone, end) = run(k);
        match (gone.point_value(), at) {
            // The difference rounded past the period. The copy before this
            // one is not ahead, so a period less its gap is not past it.
            (Some(at), _) if self.length().point_value().is_some_and(|p| at > p) => {
                (self.length() + run(k - 1).0, end)
            }
            (Some(_), _) => (gone, end),
            (None, Pick::Positive | Pick::Negative) => (gone, end),
            // Hulled before it is held, so that a tangent of the hull has
            // the run's own in it, and the end's has `to`'s: members run at
            // `to`'s rate less `from`'s whichever copy they end on, the period
            // being a constant.
            (None, Pick::Tie) => {
                let turn = gone
                    .enclosure_hull(T::zero())
                    .enclosure_hull(self.length())
                    .max(T::zero())
                    .min(self.length());
                (turn, from + turn)
            }
        }
    }

    /// **Where the shorter way round from `from` to `t` ends**: the far end
    /// of a step between two places, which a member may take either way, so
    /// `beside − from` is a run where a difference of two names is not one.
    ///
    /// Short of half a turn, and at a tie decided on it, this is
    /// [`Period::near`]'s copy, bit for bit; at `f64` that is every value.
    /// Where an enclosure does not say which side of half a turn the run is,
    /// it is all from half a turn before `from` to half a turn past it, which
    /// holds the end of every member's run, both ways round. The run is read
    /// off the two enclosures alone, so two that move together by nearly half
    /// a turn read both ways too.
    ///
    /// **A place that is only named takes [`Period::near`]**: this is no safer
    /// a name. What it gives over an enclosure is a whole turn wide, and no
    /// reference to name by: `near` ties about it, and takes one copy.
    ///
    /// **`t` is named once**, here: a copy that [`Period::near`] has already
    /// named about `from` is not handed on to be named again. At half a turn
    /// that copy rounds to either side of the mark, and a second naming takes
    /// it a whole turn back.
    ///
    /// [`Period::run_from`] is the run one way round, cut at `from`, where
    /// this is cut half a turn away. Neither reads the other's cut narrow.
    #[must_use]
    pub fn beside(self, t: T, from: T) -> T {
        use crate::k_stats::{Pick, respell};
        let at = self.near(t, from);
        let half = self.length() / T::from_f64(2.0);
        let short = half - (at - from).abs();
        match respell(PeriodRow::StepShort, Margin::of(short), "F31") {
            Pick::Positive => at,
            // The tie decided, or no copy at all.
            _ if short.point_value().is_some() || short.is_poison() => at,
            Pick::Negative | Pick::Tie => (from - half).enclosure_hull(from + half),
        }
    }

    /// The copy of `t` in the window of one period from `a`, closed at
    /// `closed`: `t`'s copy near `a`, lifted a period where it lies on
    /// the side of `a` the window excludes. A copy an ulp or so under `a`
    /// lifts to a value that rounds onto `a + length`; closed at `a`, that
    /// is the excluded end, and a point copy reads `a` instead.
    fn in_window(self, t: T, a: T, closed: Closed) -> T {
        use crate::k_stats::{Pick, respell};
        let n = self.near(t, a);
        let lift = match (
            closed,
            respell(PeriodRow::WindowEnd, Margin::of(n - a), "F31"),
        ) {
            (Closed::Upper, Pick::Positive) | (Closed::Lower, Pick::Positive | Pick::Tie) => false,
            (Closed::Upper, Pick::Negative | Pick::Tie) | (Closed::Lower, Pick::Negative) => true,
        };
        if !lift {
            return n;
        }
        let lifted = n + self.length();
        let open_end = a + self.length();
        // Only a point lands on the excluded end: an enclosure that ties
        // there still holds the lifted copy, so it keeps it.
        match closed {
            Closed::Lower
                if lifted.point_value().is_some()
                    && respell(
                        PeriodRow::WindowOpenEnd,
                        Margin::of(lifted - open_end),
                        "F31",
                    ) != Pick::Negative =>
            {
                a
            }
            _ => lifted,
        }
    }

    /// **The turn rule** (module docs): `extent` against one period, at
    /// `rate`, under the caller's `rows`.
    ///
    /// # Errors
    ///
    /// [`TurnUndecided`] where no reading settles a [`Turn`].
    pub fn turn<R: TurnRate<T>, N: Names>(
        self,
        rows: TurnRows<R::Straddle<N>, N>,
        extent: Extent<T>,
        rate: R,
        band: Band,
    ) -> Result<Turn, TurnUndecided<N::Escalation>> {
        rate.read(rows, Headroom(self.length() - extent.0), band)
    }

    /// **"Not over"** (module docs): whether `extent` is not over one
    /// period — [`Turn::Short`], [`Turn::Whole`], or a reading the sup
    /// decides short ([`TurnUndecided::not_over_at_sup`]), whose
    /// escalation the answer supersedes
    /// ([`crate::k_stats::splice_superseded`]).
    ///
    /// # Errors
    ///
    /// Any other [`TurnUndecided`].
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: whether a turn is not over: an undecided turn not over at its sup supersedes the reading, else the turn's run is spliced"
    )]
    pub fn not_over<R: TurnRate<T>, N: Names>(
        self,
        rows: TurnRows<R::Straddle<N>, N>,
        extent: Extent<T>,
        rate: R,
        band: Band,
    ) -> Result<bool, TurnUndecided<N::Escalation>> {
        let settled = |turn: &Result<_, TurnUndecided<N::Escalation>>| matches!(turn, Err(undecided) if undecided.not_over_at_sup());
        let turn = crate::k_stats::sealed(|| self.turn(rows, extent, rate, band))
            .splice_where(|turn| !settled(turn));
        if settled(&turn) {
            return Ok(true);
        }
        turn.map(|turn| !matches!(turn, Turn::Over(_)))
    }

    /// **"Strictly partial"** (module docs): whether `extent` is
    /// definitely short of one period, [`Turn::Short`].
    ///
    /// # Errors
    ///
    /// [`TurnUndecided`] where no reading settles a [`Turn`].
    pub fn strictly_partial<R: TurnRate<T>, N: Names>(
        self,
        rows: TurnRows<R::Straddle<N>, N>,
        extent: Extent<T>,
        rate: R,
        band: Band,
    ) -> Result<bool, TurnUndecided<N::Escalation>> {
        self.turn(rows, extent, rate, band)
            .map(|turn| matches!(turn, Turn::Short(_)))
    }

    /// **"A whole turn"** (module docs): whether `extent` is one period,
    /// [`Turn::Whole`].
    ///
    /// # Errors
    ///
    /// [`TurnUndecided`] where no reading settles a [`Turn`].
    pub fn whole_turn<R: TurnRate<T>, N: Names>(
        self,
        rows: TurnRows<R::Straddle<N>, N>,
        extent: Extent<T>,
        rate: R,
        band: Band,
    ) -> Result<bool, TurnUndecided<N::Escalation>> {
        self.turn(rows, extent, rate, band)
            .map(|turn| matches!(turn, Turn::Whole(_)))
    }
}

/// **An extent along a periodic channel**, in its parameter units, never
/// negative by construction (module docs, *The extent cannot be
/// reversed*).
#[derive(Clone, Copy, Debug)]
pub struct Extent<T>(T);

/// Why [`Extent::forward`] gave no extent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NotForward<E = Indeterminate> {
    /// The span is in the band: the escalation of the decision it was
    /// read under ([`Names::Escalation`]).
    Undecided(E),
    /// The span is within the zero band, as this decided: no extent.
    Zero(Decided),
    /// The span runs definitely backwards.
    Reversed(MarginDiag),
}

impl<T: Real> Extent<T> {
    /// The extent on the value channel, where its sign was decided.
    #[must_use]
    pub fn without_tangent(self) -> Extent<T::Value> {
        Extent(self.0.without_tangent())
    }

    /// The width of the hull of `values`: their greatest less their
    /// least, folded here so that no caller hands in a pair in the wrong
    /// order. `None` for no values. Poison propagates
    /// ([`Real::max`], [`Real::min`]). A span's two ends are not a hull;
    /// they enter through [`Extent::forward`].
    pub fn hull(values: impl IntoIterator<Item = T>) -> Option<Self> {
        let mut values = values.into_iter();
        let first = values.next()?;
        let (lo, hi) = values.fold((first, first), |(lo, hi), x| (lo.min(x), hi.max(x)));
        Some(Self(hi - lo))
    }

    /// The width of the hull of two values, whatever their order:
    /// [`Extent::hull`] of the pair.
    pub fn between(a: T, b: T) -> Self {
        let (lo, hi) = (a.min(b), a.max(b));
        Self(hi - lo)
    }

    /// The extent, in the channel's parameter units.
    pub fn get(self) -> T {
        self.0
    }

    /// A fixture's extent, unchecked: this module's rows only.
    #[cfg(test)]
    pub(crate) fn fixture(x: T) -> Self {
        Self(x)
    }
}

impl<T: Decide> Extent<T> {
    /// A span `t1 − t0` decided forward under `name`: its length at
    /// `rate`, the "definitely apart" door ([`Margin::metered`]), must be
    /// definitely positive. At a rate that is not positive no span is
    /// forward (it reads as its magnitude against that rate).
    ///
    /// # Errors
    ///
    /// [`NotForward`] for a span in the band, within the zero band, or
    /// reversed.
    pub fn forward<N: Names>(
        name: N,
        t0: T,
        t1: T,
        rate: InfSpeed<T>,
        band: Band,
    ) -> Result<Self, NotForward<N::Escalation>> {
        let span = t1 - t0;
        // A rate that is not positive decides every span not forward: the
        // span's magnitude against it, never a reversed span's product
        // with a negative rate.
        let read = rate.get().select_le_zero(span.abs(), span);
        match decide_reported(name, Margin::metered(read, rate), band) {
            Ok(Decided {
                sign: Sign::Positive,
                ..
            }) => Ok(Self(span)),
            Ok(
                zero @ Decided {
                    sign: Sign::Zero, ..
                },
            ) => Err(NotForward::Zero(zero)),
            Ok(Decided {
                sign: Sign::Negative,
                margin,
                ..
            }) => Err(NotForward::Reversed(margin)),
            Err(cause) => Err(NotForward::Undecided(cause)),
        }
    }

    /// **A span forward by its arc's lower bounds**: [`Extent::forward`]
    /// at the `inf` rate, or, where that reads short of positive, the
    /// chord between the span's end points past the band (`chord_name`)
    /// with the span's sense positive at the `sup` rate (`sense_name`).
    /// Both readings bound the arc from below (`Δt·inf ≤ arc`, `|chord| ≤
    /// arc`), so either past the band certifies the span is not
    /// degenerate. The chord alone carries no sense; the sup reading
    /// does, and is positive wherever the arc is past the band and the
    /// span runs forward (`Δt·sup ≥ arc ≥ |chord|`). On a carrier whose
    /// speed varies (an ellipse's fast vertex), the floor under-reads a
    /// short span by up to `sup/inf`, which the chord does not. A span
    /// whose chord is past the band and whose sense reads negative is
    /// [`NotForward::Reversed`], as at the floor: it is no point, it runs
    /// backwards.
    ///
    /// # Errors
    ///
    /// [`Extent::forward`]'s, where neither reading settles it.
    pub fn forward_by_arc<N: Names>(
        (name, chord_name, sense_name): (N, N, N),
        t0: T,
        t1: T,
        (inf, sup): (InfSpeed<T>, SupSpeed<T>),
        chord: crate::Vec3<T>,
        band: Band,
    ) -> Result<Self, NotForward<N::Escalation>> {
        let short = match Self::forward(name, t0, t1, inf, band) {
            Ok(extent) => return Ok(extent),
            Err(NotForward::Reversed(margin)) => return Err(NotForward::Reversed(margin)),
            Err(short) => short,
        };
        let apart = matches!(
            decide_reported(chord_name, Margin::norm3(chord), band),
            Ok(Decided {
                sign: Sign::Positive,
                ..
            })
        );
        if !apart {
            return Err(short);
        }
        // Apart past the band, so the span is no point: its sense at the
        // sup speed says which way it runs. Backwards it is `Reversed`,
        // as `forward` reads a span definitely backwards at the floor.
        match decide_reported(sense_name, Margin::metered_sup(t1 - t0, sup), band) {
            Ok(Decided {
                sign: Sign::Positive,
                ..
            }) => Ok(Self(t1 - t0)),
            Ok(Decided {
                sign: Sign::Negative,
                margin,
                ..
            }) => Err(NotForward::Reversed(margin)),
            _ => Err(short),
        }
    }

    /// The magnitude of a signed net quantity (a revolve's angle, a
    /// loop's net turn), with its sign, decided definitely nonzero under
    /// `name` at `rate`.
    ///
    /// # Errors
    ///
    /// [`decide_nonzero_reported`]'s: in the band, or definitely zero.
    pub fn decide_signed<N: Names>(
        name: N,
        net: T,
        rate: InfSpeed<T>,
        band: Band,
    ) -> Result<(NonzeroSign, Self), N::Escalation> {
        let (sign, _) = decide_nonzero_reported(name, Margin::metered(net, rate), band)?;
        Ok(match sign {
            NonzeroSign::Positive => (sign, Self(net)),
            NonzeroSign::Negative => (sign, Self(-net)),
        })
    }
}

impl<T: Real> core::ops::Add for Extent<T> {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

/// **Where an extent stands against one turn** ([`Period::turn`]), with
/// the margin that decided it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn {
    /// Definitely short of a whole turn.
    Short(MarginDiag),
    /// A whole turn, within the zero band at the sup rate.
    Whole(MarginDiag),
    /// Definitely over a whole turn.
    Over(MarginDiag),
}

/// A [`Turn`] that is not over: what a certificate stores.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Within {
    /// Definitely short of a whole turn.
    Short,
    /// A whole turn.
    Whole,
}

impl Turn {
    fn of(decided: Decided) -> Self {
        match decided.sign {
            Sign::Positive => Self::Short(decided.margin),
            Sign::Zero => Self::Whole(decided.margin),
            Sign::Negative => Self::Over(decided.margin),
        }
    }

    /// The turn, where it is not over.
    #[must_use]
    pub fn within(self) -> Option<Within> {
        match self {
            Self::Short(_) => Some(Within::Short),
            Self::Whole(_) => Some(Within::Whole),
            Self::Over(_) => None,
        }
    }

    /// The margin that decided it.
    #[must_use]
    pub fn margin(self) -> MarginDiag {
        match self {
            Self::Short(m) | Self::Whole(m) | Self::Over(m) => m,
        }
    }
}

crate::decisions! {
    /// **What a period decides of its own** (all at the least band, under
    /// ledger row F31, [`Self::NearerEnd`] under F76): which copy of a
    /// parameter is nearest, and which side of a window's ends a copy lies.
    pub enum PeriodRow {
        /// [`Period::near_turns`]'s mark walk.
        NearMark,
        /// [`Period::run_from`]'s walk: which side of its start a copy
        /// lies.
        RunBehind,
        /// Whether the run of [`Period::beside`] is short of half a turn.
        StepShort,
        /// Which side of a window's start a copy lies.
        WindowEnd,
        /// Whether a lifted copy lands on a window's excluded end.
        WindowOpenEnd,
        /// Which end of a span a parameter in its gap is nearer
        /// ([`Period::start_is_nearer`]).
        NearerEnd,
    }
}

/// **The rows a caller decides a turn under**: its own, so each site's
/// population stays separable in the telemetry. `straddle` is `()` at an
/// [`Exact`] rate, which cannot straddle, and the straddle row's name at
/// a [`Bounded`] one. At a `Bounded` rate `turn` carries both readings
/// of the headroom, the inf's and (where it is read) the sup's: they are
/// two bounds on one quantity, so one row holds them, as the site's own
/// spelling did.
///
/// A reader that reads both under names of its own holds them as a row
/// bundle of its crate's (`topo`'s `rows::ConicRows`), which alone
/// builds one.
#[derive(Clone, Copy, Debug)]
pub struct TurnRows<S, N> {
    /// The headroom's row, `(period − extent)` at the rate.
    turn: N,
    /// The row a straddle of the two readings is named by.
    straddle: S,
}

impl<S: Copy, N: Copy> TurnRows<S, N> {
    /// The headroom's row.
    #[must_use]
    pub const fn turn(&self) -> N {
        self.turn
    }

    /// The straddle's row.
    #[must_use]
    pub const fn straddle(&self) -> S {
        self.straddle
    }
}

impl<N: Copy> TurnRows<(), N> {
    /// The rows of an [`Exact`] site.
    #[must_use]
    pub const fn exact(turn: N) -> Self {
        Self { turn, straddle: () }
    }
}

impl<D: crate::decision::Decision> TurnRows<D, D> {
    /// The rows of a [`Bounded`] site that decides under one family of
    /// decisions: the reading's, and the straddle's.
    #[must_use]
    pub const fn straddling(turn: D, straddle: D) -> Self {
        Self { turn, straddle }
    }
}

/// Which row a [`TurnUndecided`] is named by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnRow {
    /// [`TurnRows::turn`]: a reading in the band.
    Turn,
    /// [`TurnRows::straddle`]: two decided readings straddling the band.
    Straddle,
}

/// **No [`Turn`] settled**: the escalation, the row it is named by, and
/// the sign the sup reading decided, where it was read and decided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurnUndecided<E = Indeterminate> {
    /// The escalation, keyed by the row it is named by.
    pub diag: E,
    /// The row it is named by.
    pub on: TurnRow,
    /// The sign of the headroom at the sup rate: `None` at an [`Exact`]
    /// rate (whose one reading is the one undecided) and where the sup
    /// reading is itself in the band.
    pub sup: Option<Sign>,
}

impl<E> TurnUndecided<E> {
    /// Whether the sup reading put the extent definitely over a turn.
    #[must_use]
    pub fn over_at_sup(&self) -> bool {
        self.sup == Some(Sign::Negative)
    }

    /// **Whether "not over" may take this reading as an extent that is
    /// not over a turn**, the one home of that admission: the sup read
    /// the headroom definitely positive, so the extent is short of a
    /// turn in the parameter, whatever the speed. Admitting a reading
    /// the sup does not decide would admit an overlap up to the
    /// escalation band.
    #[must_use]
    pub fn not_over_at_sup(&self) -> bool {
        self.sup == Some(Sign::Positive)
    }
}

/// An exact rate: the speed at every point of the extent, so its inf and
/// its sup are one (a circle's radius, an authored angle on its arm).
#[derive(Clone, Copy, Debug)]
pub struct Exact<T>(T);

impl<T: Real> Exact<T> {
    /// The rate `r`, as a speed: its magnitude, so no rate the rule reads
    /// is negative (a negative one would flip `Over` and `Short`).
    pub fn new(r: T) -> Self {
        Self(r.abs())
    }
}

/// A rate known only between bounds: the least and the greatest speed
/// over the stretch the headroom measures (an ellipse, a spiric, a chart
/// image).
#[derive(Clone, Copy, Debug)]
pub struct Bounded<T> {
    inf: InfSpeed<T>,
    sup: SupSpeed<T>,
}

impl<T: Real> Bounded<T> {
    /// A lower bound `inf` and an upper bound `sup` on the speed over the
    /// headroom's stretch — the caller's premise, which the rule's
    /// soundness rests on. Both are read as speeds: an inf below zero
    /// bounds nothing and is zero, at which the headroom's least length
    /// decides neither `Short` nor `Over`, and the sup is never below the
    /// inf (the larger of an upper and a lower bound on one speed is still
    /// an upper bound), so a pair with `sup < inf` is not representable.
    pub fn new(inf: InfSpeed<T>, sup: SupSpeed<T>) -> Self {
        let inf = inf.get().max(T::zero());
        Self {
            inf: InfSpeed::new(inf),
            sup: SupSpeed::new(sup.get().max(inf)),
        }
    }

    /// The upper bound.
    pub fn sup(self) -> SupSpeed<T> {
        self.sup
    }
}

/// The headroom `period − extent` the rule reads, formed only by
/// [`Period::turn`]: no caller hands the rule a bare value.
#[derive(Clone, Copy, Debug)]
pub struct Headroom<T>(T);

mod sealed {
    pub trait Sealed {}
}

impl<T> sealed::Sealed for Exact<T> {}
impl<T> sealed::Sealed for Bounded<T> {}

/// **A typed rate** the turn rule reads at: [`Exact`] or [`Bounded`].
/// Sealed: the rule's readings are these two.
pub trait TurnRate<T: Decide>: sealed::Sealed + Copy {
    /// What a caller names a straddle by: `()` where none can arise.
    type Straddle<N: Names>: Copy;

    /// The lower bound, the rate `Over` and `Short` read the headroom at.
    fn inf(self) -> InfSpeed<T>;

    /// The rule at this rate, on the headroom [`Period::turn`] formed.
    #[doc(hidden)]
    fn read<N: Names>(
        self,
        rows: TurnRows<Self::Straddle<N>, N>,
        headroom: Headroom<T>,
        band: Band,
    ) -> Result<Turn, TurnUndecided<N::Escalation>>;
}

impl<T: Decide> TurnRate<T> for Exact<T> {
    type Straddle<N: Names> = ();

    fn inf(self) -> InfSpeed<T> {
        InfSpeed::new(self.0)
    }

    fn read<N: Names>(
        self,
        rows: TurnRows<(), N>,
        Headroom(headroom): Headroom<T>,
        band: Band,
    ) -> Result<Turn, TurnUndecided<N::Escalation>> {
        decide_reported(rows.turn, Margin::metered(headroom, self.inf()), band)
            .map(Turn::of)
            .map_err(|diag| TurnUndecided {
                diag,
                on: TurnRow::Turn,
                sup: None,
            })
    }
}

impl<T: Decide> TurnRate<T> for Bounded<T> {
    type Straddle<N: Names> = N;

    fn inf(self) -> InfSpeed<T> {
        self.inf
    }

    fn read<N: Names>(
        self,
        rows: TurnRows<N, N>,
        Headroom(headroom): Headroom<T>,
        band: Band,
    ) -> Result<Turn, TurnUndecided<N::Escalation>> {
        let low = decide_reported(rows.turn, Margin::metered(headroom, self.inf), band);
        if let Ok(
            decided @ Decided {
                sign: Sign::Negative | Sign::Positive,
                ..
            },
        ) = low
        {
            return Ok(Turn::of(decided));
        }
        let high = decide_reported(rows.turn, Margin::metered_sup(headroom, self.sup), band);
        let sup = high.as_ref().ok().map(|decided| decided.sign);
        let undecided = |diag, on| Err(TurnUndecided { diag, on, sup });
        match (low, high) {
            (
                _,
                Ok(
                    whole @ Decided {
                        sign: Sign::Zero, ..
                    },
                ),
            ) => Ok(Turn::of(whole)),
            // The inf reading is Zero: the two are decided and straddle
            // the band, the lower bound on `h`'s length below the upper.
            (Ok(zero), Ok(high)) => {
                let over = high.sign == Sign::Negative;
                let (lower, upper) = if over { (high, zero) } else { (zero, high) };
                undecided(
                    straddle(rows.straddle, lower, upper, band),
                    TurnRow::Straddle,
                )
            }
            (Ok(_), Err(diag)) | (Err(diag), _) => undecided(diag, TurnRow::Turn),
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod period_rows {
    use crate::{Band, Interval, Margin, Real, SpanLocate};

    use super::{BranchMiss, Period, WalkStop};

    crate::decisions! {
        /// What this file's rows decide.
        enum PeriodAsked {
            T,
            TForward,
            Fwd,
            TChord,
            Net,
            TSense,
            Straddle,
            Turn,
        }
    }

    fn band() -> Band {
        Band::new(1e-9, 1e-8).expect("a band")
    }

    /// **The marks are read from zero, however far out.** A gap 25 and a
    /// fraction periods out decides `25`; seven half periods decide `7`
    /// on an orbit whose step is half a period.
    #[test]
    fn a_far_gap_decides_its_branch_with_no_cap() {
        let tau = f64::tau();
        let period = Period::new(tau);
        assert!(matches!(
            period.decide(PeriodAsked::T, 25.3 * tau, Margin::of, band()),
            Ok(25)
        ));
        assert!(matches!(
            period.decide(PeriodAsked::T, -25.3 * tau, Margin::of, band()),
            Ok(-25)
        ));
        let half = Period::new(tau / 2.0);
        assert!(matches!(
            half.decide(PeriodAsked::T, 3.5 * tau, Margin::of, band()),
            Ok(7)
        ));
    }

    /// **`near` lands within half a period of its reference, and a copy
    /// already there comes back bit for bit.** Far references, both signs.
    #[test]
    fn near_lands_within_half_a_period_and_keeps_k_zero_bits() {
        let tau = f64::tau();
        let period = Period::new(tau);
        for (t, r) in [
            (0.3, 0.1),
            (0.3, 40.0),
            (-7.0, 25.0),
            (100.0, -3.0),
            (2.9, -2.9),
        ] {
            let n = period.near(t, r);
            assert!((n - r).abs() <= tau / 2.0, "near({t}, {r}) = {n}");
            let k = ((n - t) / tau).round();
            assert!(
                (n - t - k * tau).abs() < 1e-12,
                "near({t}, {r}) is t by whole turns"
            );
        }
        assert_eq!(
            period.near(0.3, 0.1).to_bits(),
            0.3f64.to_bits(),
            "k = 0 is t"
        );
    }

    /// **A tie takes the upper copy.** A `t` exactly half a period from
    /// the reference, below or above, lands on `reference + length/2`.
    #[test]
    fn near_takes_the_upper_copy_at_a_tie() {
        let period = Period::new(4.0_f64);
        assert_eq!(period.near(-1.0, 1.0), 3.0, "from below");
        assert_eq!(period.near(3.0, 1.0), 3.0, "from above");
        assert_eq!(period.near(-5.0, 1.0), 3.0, "a turn below the lower tie");
    }

    /// **`above` and `at_or_above` hold both ends of their windows.** At
    /// `f64`: a `t` at exactly `a` (on an `a` whose `a + π` rounds short),
    /// one at `a + P`, one a whole period below, and one an ulp inside
    /// the open end. At `Interval`: a `t` astride `a` is undecided, and
    /// a `t` at `a` decides zero; each takes the closed end, as narrow as
    /// `t`.
    #[test]
    fn the_windows_from_an_end_hold_both_ends() {
        use crate::test_support::RawEnds as _;
        let tau = f64::tau();
        let period = Period::new(tau);
        let a = 0.89_f64;
        assert_eq!(
            period.near(a, a + core::f64::consts::PI).to_bits(),
            a.to_bits(),
            "near about a + π keeps a, the zero-length arc these windows exist to refuse"
        );
        let bits = |x: f64| x.to_bits();
        assert_eq!(
            bits(period.above(a, a)),
            bits(a + tau),
            "above: a reads a + P"
        );
        assert_eq!(
            bits(period.at_or_above(a, a)),
            bits(a),
            "at_or_above: a reads a"
        );
        // `b ± P` rounds back to `b` both ways, so `b + P` IS the closed
        // end's value and `b − P` a whole turn below.
        let b = 0.5_f64;
        let (up, below) = (b + tau, b - tau);
        assert_eq!(
            (bits(up - tau), bits(below + tau)),
            (bits(b), bits(b)),
            "b ± P is exact"
        );
        assert_eq!(
            bits(period.above(up, b)),
            bits(up),
            "above: b + P reads itself"
        );
        assert_eq!(
            bits(period.at_or_above(up, b)),
            bits(b),
            "at_or_above: b + P reads b"
        );
        assert_eq!(
            bits(period.above(below, b)),
            bits(up),
            "above: a turn below b reads b + P"
        );
        assert_eq!(
            bits(period.at_or_above(below, b)),
            bits(b),
            "at_or_above: a turn below b reads b"
        );
        let inside = a.next_up();
        assert_eq!(
            bits(period.above(inside, a)),
            bits(inside),
            "above: an ulp past a"
        );
        let under = a.next_down();
        assert_eq!(
            bits(under + tau),
            bits(a + tau),
            "an ulp under a lifts onto a + P"
        );
        let r = period.at_or_above(under, a);
        assert!(
            a <= r && r < a + tau,
            "at_or_above: an ulp under a reads in [a, a + P), not {r}"
        );
        let ia = Interval::from_f64(a);
        let w = Interval::from_f64(1e-12);
        let t = (ia - w).enclosure_hull(ia + w);
        let period = Period::new(Interval::tau());
        let width = |x: Interval| x.hi() - x.lo();
        let (hi, lo) = (period.above(t, ia), period.at_or_above(t, ia));
        assert!(
            hi.lo() <= a + tau && a + tau <= hi.hi(),
            "above: a tie takes a + P, {hi:?}"
        );
        assert!(width(hi) < 1e-11, "above: as narrow as t, {hi:?}");
        assert_eq!(
            (lo.lo(), lo.hi()),
            (t.lo(), t.hi()),
            "at_or_above: a tie takes a, t itself"
        );
        let (hi, lo) = (period.above(ia, ia), period.at_or_above(ia, ia));
        assert!(
            hi.lo() <= a + tau && a + tau <= hi.hi() && width(hi) < 1e-14,
            "above: a decided zero takes a + P, {hi:?}"
        );
        assert_eq!(
            (lo.lo(), lo.hi()),
            (a, a),
            "at_or_above: a decided zero is a itself"
        );
        // Wholly under `a`, by less than `a + P`'s width: it ties on the
        // excluded end, and still reads its own lifted copy, not `[a, a]`.
        let under = Interval::from_bounds(a - 1e-12, a.next_down());
        let r = period.at_or_above(under, ia);
        assert!(
            r.lo() <= under.lo() + tau && under.hi() + tau <= r.hi(),
            "at_or_above: an enclosure under a holds its lifted copy, {r:?}"
        );
        assert!(width(r) < 1e-11, "at_or_above: as narrow as t, {r:?}");
    }

    /// **`run_from` runs `[0, P]` from its start**: nothing to the start
    /// itself, a whole turn less the gap to a point just behind it, and a
    /// point ahead by itself, a turn or more away included.
    #[test]
    fn run_from_runs_from_its_start() {
        let tau = f64::tau();
        let period = Period::new(tau);
        let a = 0.89_f64;
        assert_eq!(
            period.run_from(a, a).to_bits(),
            0.0_f64.to_bits(),
            "to the start itself"
        );
        let behind = period.run_from(a, a - 0.25);
        assert!((behind - (tau - 0.25)).abs() < 1e-15, "behind: {behind}");
        assert_eq!(
            period.run_from(a, a + 1.5),
            (a + 1.5) - a,
            "ahead, a copy of itself"
        );
        let far = period.run_from(a, a + 1.5 + 3.0 * tau);
        assert!((far - 1.5).abs() < 1e-14, "three turns ahead: {far}");
        // A hair behind the start runs a hair short of a whole turn, never
        // nothing (the window's point fold onto `from` is not the run's).
        for from in [4.0_f64, 1.0, 3.0, 5.5, 0.89] {
            let r = period.run_from(from, from.next_down());
            assert!(
                (r - tau).abs() < 1e-14,
                "{from} → an ulp behind: a whole turn short of an ulp, {r}"
            );
        }
        for (from, to) in [(0.3, 5.9), (5.9, 0.3), (-2.0, 2.0), (3.0, -40.0)] {
            let r = period.run_from(from, to);
            assert!((0.0..tau).contains(&r), "{from} → {to}: {r}");
            assert!(
                (r - (to - from).reduce_periodic(tau)).abs() < 1e-13,
                "{from} → {to}: the forward fold's value, {r}"
            );
        }
    }

    /// **`run_from` asks alike on either side of `from`'s antipode**, and
    /// asks no `near` mark: the run is continuous there. A `to` on the
    /// antipode, and one a rounding either side of it, ask one sequence of
    /// sides and run half a turn. Named by `near` about `from`, the
    /// antipode is a mark: on it the walk stops at once, and a rounding off
    /// it asks the next mark, so two builds a rounding apart take different
    /// steps there.
    #[cfg(feature = "probe")]
    #[test]
    fn run_from_asks_alike_about_the_antipode() {
        use super::PeriodRow;
        use crate::k_stats::{self, Probe};
        let period = Period::new(Probe(f64::tau()));
        let from = Probe(core::f64::consts::PI);
        let asked = |to: f64| {
            k_stats::start_recording();
            let run = period.run_from(from, Probe(to)).0;
            let names: Vec<_> = k_stats::take_samples()
                .iter()
                .map(|s| s.predicate)
                .collect();
            (run, names)
        };
        let (on, on_names) = asked(0.0);
        assert_eq!(
            on_names,
            [PeriodRow::RunBehind.erased(), PeriodRow::RunBehind.erased()],
            "on the antipode: one side of copy 0, one of copy 1"
        );
        assert_eq!(on, core::f64::consts::PI, "on the antipode: half a turn");
        for to in [4.0 * f64::EPSILON, -4.0 * f64::EPSILON] {
            let (run, names) = asked(to);
            assert_eq!(names, on_names, "{to:e} off the antipode: the same sides");
            assert!(
                (run - core::f64::consts::PI).abs() < 1e-14,
                "{to:e} off the antipode: half a turn, {run}"
            );
        }
    }

    /// The run and the signs of the sides a probed `run_from` asks, each
    /// a `RunBehind`.
    #[cfg(feature = "probe")]
    fn probed_run_from(from: f64, to: f64) -> (f64, Vec<i8>) {
        use super::PeriodRow;
        use crate::k_stats::{self, Probe};
        k_stats::start_recording();
        let run = Period::new(Probe(f64::tau()))
            .run_from(Probe(from), Probe(to))
            .0;
        let samples = k_stats::take_samples();
        assert!(
            samples
                .iter()
                .all(|s| s.predicate == PeriodRow::RunBehind.erased()),
            "{from} → {to}: only sides of `from` are asked"
        );
        let signs = samples
            .iter()
            .map(|s| match s.margin {
                m if m > 0.0 => 1,
                m if m < 0.0 => -1,
                _ => 0,
            })
            .collect();
        (run, signs)
    }

    /// **`run_from` asks by the copy it reads, and a tie as the `to` just
    /// above it.** Two sides from a turn behind `from` to short of a turn
    /// ahead, on `from` itself and a rounding either side of it alike, so
    /// two builds a rounding apart with an exact zero there record alike.
    /// A turn ahead the count steps from two to three at `from + P`, which
    /// asks as the `to` above it; a turn behind it steps from three to two
    /// at `from − P`, which asks as the `to` above it. Each exact tie is
    /// built so that the copy's run is exactly zero.
    #[cfg(feature = "probe")]
    #[test]
    fn run_from_asks_by_the_copy_it_reads() {
        let tau = f64::tau();
        let from = 1.0_f64;
        let turn_on = 1.0 + tau;
        let from_a_turn_back = turn_on - tau;
        let turn_back = -5.0_f64;
        let from_a_turn_on = turn_back + tau;
        for (what, from, to, signs) in [
            ("on from", from, from, &[0, -1][..]),
            ("an ulp above from", from, from.next_up(), &[1, -1]),
            ("an ulp below from", from, from.next_down(), &[-1, 1]),
            (
                "an ulp short of from + P",
                from_a_turn_back,
                turn_on.next_down(),
                &[1, -1],
            ),
            ("on from + P", from_a_turn_back, turn_on, &[1, 0, -1]),
            (
                "an ulp past from + P",
                from_a_turn_back,
                turn_on.next_up(),
                &[1, 1, -1],
            ),
            (
                "an ulp past from − P",
                from_a_turn_on,
                turn_back.next_down(),
                &[-1, -1, 1],
            ),
            ("on from − P", from_a_turn_on, turn_back, &[-1, 0]),
            (
                "an ulp short of from − P",
                from_a_turn_on,
                turn_back.next_up(),
                &[-1, 1],
            ),
        ] {
            let (run, asked) = probed_run_from(from, to);
            assert_eq!(asked, signs, "{what}: the sides asked");
            assert!((0.0..=tau).contains(&run), "{what}: in [0, P], {run}");
        }
        for (what, from, to) in [
            ("on from", from, from),
            ("on from + P", from_a_turn_back, turn_on),
            ("on from − P", from_a_turn_on, turn_back),
        ] {
            assert_eq!(
                probed_run_from(from, to).0.to_bits(),
                0.0_f64.to_bits(),
                "{what}: a point on a copy of from runs nothing"
            );
        }
    }

    /// **`run_from` gallops and bisects to a far copy, and a tie inside
    /// the walk asks on as a copy ahead does and runs nothing.** From 0:
    /// five and a half turns ahead gallops to copy −8 and bisects back to
    /// −5, whose run it returns exactly; five turns ahead ties inside the
    /// bisection, four ahead in the gallop down, four behind in the gallop
    /// up.
    #[cfg(feature = "probe")]
    #[test]
    fn run_from_walks_to_a_far_copy_and_through_a_tie() {
        let tau = f64::tau();
        let far = 5.5 * tau;
        let (run, asked) = probed_run_from(0.0, far);
        assert_eq!(
            asked,
            [1, 1, 1, 1, -1, -1, 1],
            "5.5 turns ahead: the sides asked"
        );
        assert_eq!(
            run.to_bits(),
            (far + (-5.0) * tau).to_bits(),
            "5.5 turns ahead: copy −5's run, {run}"
        );
        for (what, to, signs) in [
            (
                "a tie inside the bisection",
                5.0 * tau,
                &[1, 1, 1, 1, -1, -1, 0][..],
            ),
            (
                "a tie in the gallop down",
                4.0 * tau,
                &[1, 1, 1, 0, -1, -1, -1],
            ),
            ("a tie in the gallop up", -4.0 * tau, &[-1, -1, -1, 0, -1]),
        ] {
            let (run, asked) = probed_run_from(0.0, to);
            assert_eq!(asked, signs, "{what}: the sides asked");
            assert_eq!(
                run.to_bits(),
                0.0_f64.to_bits(),
                "{what}: runs nothing, {run}"
            );
        }
    }

    /// **`run_from` reads NaN where there is no copy**: an end that is not
    /// finite, or a `to` past `i32::MAX` turns either way. Two billion
    /// turns either way is inside, and runs its copy exactly.
    #[test]
    fn run_from_reads_nan_where_there_is_no_copy() {
        let tau = f64::tau();
        let period = Period::new(tau);
        for (from, to) in [
            (f64::NAN, 0.0),
            (0.0, f64::NAN),
            (f64::INFINITY, 0.0),
            (0.0, f64::NEG_INFINITY),
            (0.0, 2.2e9 * tau),
            (0.0, -2.2e9 * tau),
        ] {
            assert!(period.run_from(from, to).is_nan(), "{from} → {to}: NaN");
        }
        for (to, k) in [(2.0e9 * tau + 1.0, -2.0e9), (1.0 - 2.0e9 * tau, 2.0e9)] {
            let run = period.run_from(0.0, to);
            assert_eq!(
                run.to_bits(),
                (to + k * tau).to_bits(),
                "{to:e}: copy {k:e}'s run, {run}"
            );
        }
    }

    /// **An enclosure wider than half a turn, whose least copy ahead of
    /// `from` reaches past `from + P`, runs `[0, P]`**: it ties on the
    /// copy below, so the run encloses every run of its points, the near
    /// nothing of those just past a turn among them. The run of the copy
    /// ahead alone, `[0.97, 8.63]`, holds neither those nor `[0, P]`.
    #[test]
    fn run_from_at_an_enclosure_past_a_turn_runs_the_whole_turn() {
        use crate::test_support::RawEnds as _;
        let tau = f64::tau();
        let to = Interval::from_bounds(0.97, 8.63);
        let r = Period::new(Interval::tau()).run_from(Interval::from_f64(0.0), to);
        assert!(
            r.lo() == 0.0 && tau <= r.hi() && r.hi() <= tau + 1e-12,
            "the run is [0, P], {r:?}"
        );
    }

    /// **Over an enclosure, a run and its end hold every member's**, with
    /// `from` and `to` each a point to two periods wide, and copies out to
    /// three periods off. The period is 1 and every number a multiple of a
    /// quarter, so a member's run is exactly `(to − from).rem_euclid(1)` and
    /// its end exactly `from` and that.
    ///
    /// Red with an enclosure astride `from` ended at two copies of `to`,
    /// where members of one wider than the rest of the turn end on others.
    #[test]
    fn a_run_and_its_end_hold_every_members_over_wide_enclosures() {
        use crate::test_support::RawEnds as _;
        let at = |k: i32| f64::from(k) / 4.0;
        let period = Period::new(Interval::from_f64(1.0));
        let point = Period::new(1.0);
        let mut narrow = 0;
        for (f0, fw) in (0..4).flat_map(|f0| (0..=8).map(move |w| (f0, w))) {
            for (t0, tw) in (-12..=12).flat_map(|t0| (0..=8).map(move |w| (t0, w))) {
                let from = Interval::from_bounds(at(f0), at(f0 + fw));
                let to = Interval::from_bounds(at(t0), at(t0 + tw));
                let (run, end) = (period.run_from(from, to), period.run_end(from, to));
                assert!(
                    run.lo() >= 0.0 && run.hi() <= 1.0,
                    "{from:?} → {to:?}: {run:?}"
                );
                narrow += i32::from(run.hi() - run.lo() < 1.0);
                for (f, t) in (f0..=f0 + fw).flat_map(|f| (t0..=t0 + tw).map(move |t| (f, t))) {
                    let gone = at(t - f).rem_euclid(1.0);
                    assert!(
                        run.lo() <= gone && gone <= run.hi(),
                        "{from:?} → {to:?}: {run:?} misses {gone}, from {} to {}",
                        at(f),
                        at(t)
                    );
                    assert!(
                        end.lo() <= at(f) + gone && at(f) + gone <= end.hi(),
                        "{from:?} → {to:?}: {end:?} misses {}, from {} to {}",
                        at(f) + gone,
                        at(f),
                        at(t)
                    );
                }
                if fw + tw == 0 {
                    let (f, t) = (at(f0), at(t0));
                    let gone = (t - f).rem_euclid(1.0);
                    assert_eq!(point.run_from(f, t), gone, "{f} → {t}");
                    assert_eq!(point.run_end(f, t), f + gone, "{f} → {t}");
                    assert_eq!((run.lo(), run.hi()), (gone, gone), "{f} → {t}");
                }
            }
        }
        assert!(
            narrow > 100,
            "{narrow} of them run less than a turn's width"
        );
    }

    /// **Over an enclosure astride `from`, a run turns at `to`'s rate less
    /// `from`'s and its end at `to`'s**, whichever copies its members end
    /// on: the tangents hold both, where the end is formed on `from`. `to`
    /// is astride `from`, wholly at or behind it, and two turns wide.
    #[test]
    fn a_run_astride_its_start_keeps_its_tangent() {
        use crate::Dual;
        use crate::test_support::RawEnds as _;
        let dual = |(lo, hi), d| Dual {
            value: Interval::from_bounds(lo, hi),
            deriv: Interval::from_f64(d),
        };
        let period = Period::new(Dual::<Interval>::from_f64(1.0));
        for to in [(-0.25, 0.25), (-0.5, 0.0), (0.0, 0.5), (-1.0, 1.0)] {
            let (from, to) = (dual((0.0, 0.0), 3.0), dual(to, 7.0));
            let run = period.run_from(from, to);
            let end = period.run_end(from, to);
            assert_eq!((run.value.lo(), run.value.hi()), (0.0, 1.0), "{to:?}");
            assert_eq!((end.value.lo(), end.value.hi()), (0.0, 1.0), "{to:?}");
            let holds = |d: Interval, x: f64| d.lo() <= x && x <= d.hi();
            assert!(holds(run.deriv, 4.0), "{to:?}: {run:?}");
            assert!(holds(end.deriv, 7.0), "{to:?}: {end:?}");
        }
    }

    /// **A point's run never passes the period**, where its copy's
    /// difference rounds past it, and keeps its tangent there.
    #[test]
    fn a_points_run_is_held_to_the_period() {
        use crate::Dual;
        let (from, to) = (-0.060_582_586_743_915_77, 0.239_417_413_256_084_26);
        let length = 0.1;
        let run = Period::new(length).run_from(from, to);
        assert!(run <= length && run > length - 1e-15, "{run}");
        let dual = |value, deriv| Dual { value, deriv };
        let run =
            Period::new(Dual::<f64>::from_f64(length)).run_from(dual(from, 3.0), dual(to, 7.0));
        assert!(run.value <= length, "{run:?}");
        assert_eq!(run.deriv, 4.0);
    }

    /// **A run ends at its end's own copy**, on both sides of each of its
    /// choices: ahead, `to` itself bit for bit; behind, or half a period off
    /// on the lower copy, `to` lifted; on `from`, `from`. An enclosure ends as
    /// narrow as it came, and one astride `from` holds both ends.
    #[test]
    fn a_run_ends_at_its_ends_own_copy() {
        use crate::test_support::RawEnds as _;
        let tau = f64::tau();
        let period = Period::new(tau);
        for (from, to, want) in [
            (0.3, 2.9, 2.9),
            (
                -0.007_634_418_659_672_917,
                -0.003_162_278_977_760_808,
                -0.003_162_278_977_760_808,
            ),
            (2.0, -3.0, -3.0 + tau),
            (0.5, 0.25, 0.25 + tau),
            (0.89, 0.89, 0.89),
            (0.89, 0.89_f64.next_up(), 0.89_f64.next_up()),
            (0.89, 0.89_f64.next_down(), 0.89_f64.next_down() + tau),
        ] {
            let end = period.run_end(from, to);
            assert_eq!(end.to_bits(), f64::to_bits(want), "{from} → {to}: {end}");
            let run = period.run_from(from, to);
            assert!(
                (end - from - run).abs() < 1e-15 * 8.0,
                "{from} → {to}: {run}"
            );
        }
        // Either side of the mark half a period off, and on it.
        let half = tau / 2.0;
        for to in [half.next_down(), half, half.next_up(), -half] {
            let end = period.run_end(0.0, to);
            assert!((end - half).abs() < 1e-15, "0 → {to}: {end}");
        }
        let period = Period::new(Interval::tau());
        let at = |lo, hi| Interval::from_bounds(lo, hi);
        let end = period.run_end(at(0.1, 0.2), at(1.0, 1.1));
        assert_eq!(
            (end.lo(), end.hi()),
            (1.0, 1.1),
            "ahead, as narrow as it came"
        );
        let end = period.run_end(at(0.1, 0.2), at(0.15, 0.25));
        assert!(
            end.lo() <= 0.15 && end.hi() >= 0.15 + tau && end.hi() <= 0.2 + tau + 1e-14,
            "astride: {end:?}"
        );
    }

    /// **`forward_by_arc` reads the chord where the floor under-reads.**
    /// Rates 1 and 1000 m per unit (a 1000 × 1 ellipse's): a span of
    /// `5·10⁻¹¹` reads `5·10⁻¹¹` m at the floor, in the zero, but its
    /// chord of `5·10⁻⁸` m is past the band, so it is forward. The same
    /// span run backwards is reversed, and a span whose chord is in the
    /// zero too is a point.
    #[test]
    fn forward_by_arc_reads_the_chord_where_the_floor_under_reads() {
        use super::{Extent, NotForward};
        use crate::{InfSpeed, SupSpeed};
        let band = band();
        let rates = (InfSpeed::new(1.0_f64), SupSpeed::new(1000.0));
        const ARC_ROWS: (PeriodAsked, PeriodAsked, PeriodAsked) = (
            PeriodAsked::TForward,
            PeriodAsked::TChord,
            PeriodAsked::TSense,
        );
        let chord = |x: f64| crate::Vec3::new(x, 0.0, 0.0);
        let dt = 5e-11;
        assert!(matches!(
            Extent::forward(PeriodAsked::TForward, 0.0, dt, rates.0, band),
            Err(NotForward::Zero(_))
        ));
        let extent = Extent::forward_by_arc(ARC_ROWS, 0.0, dt, rates, chord(5e-8), band)
            .expect("forward by its chord");
        assert_eq!(extent.get(), dt);
        assert!(
            matches!(
                Extent::forward_by_arc(ARC_ROWS, dt, 0.0, rates, chord(-5e-8), band),
                Err(NotForward::Reversed(_))
            ),
            "run backwards, apart past the band: reversed, not a point"
        );
        assert!(
            matches!(
                Extent::forward_by_arc(ARC_ROWS, 0.0, dt, rates, chord(5e-10), band),
                Err(NotForward::Zero(_))
            ),
            "a chord in the zero"
        );
    }

    /// **`run_from` at `Interval` encloses every run of its points.** A `to`
    /// astride `from` holds points just ahead of it (runs near nothing)
    /// and just behind it (runs near a whole turn): its run is the hull,
    /// `[0, τ]` up to rounding. A `to` a whole turn on, as an enclosure of
    /// `from + τ`, is astride `from`'s copy the same way.
    #[test]
    fn run_from_at_an_enclosure_astride_the_start_holds_both_runs() {
        use crate::test_support::RawEnds as _;
        let period = Period::new(Interval::tau());
        let from = Interval::from_f64(1.0);
        let tau = f64::tau();
        for (what, to) in [
            ("a whole turn on", from + Interval::tau()),
            ("a box about the start", Interval::from_bounds(0.999, 1.001)),
        ] {
            let r = period.run_from(from, to);
            assert!(
                r.lo() <= 1e-12 && r.hi() >= tau - 1e-3,
                "{what}: the run encloses both nothing and nearly a whole turn, {r:?}"
            );
            assert!(
                r.lo() >= -1e-12 && r.hi() <= tau + 1e-12,
                "{what}: within [0, τ], {r:?}"
            );
        }
        let point = period.run_from(from, from);
        assert_eq!(
            (point.lo(), point.hi()),
            (0.0, 0.0),
            "a point on the start runs nothing"
        );
    }

    /// **`beside` holds the end of every point's run.** Astride half a turn,
    /// points a little short run forward and points a little past run back,
    /// and the box holds both. Red where the box takes `near`'s one copy.
    #[test]
    fn beside_at_an_enclosure_astride_half_a_turn_holds_both_ways() {
        use crate::test_support::RawEnds as _;
        let pi = core::f64::consts::PI;
        let point = Period::new(f64::tau());
        let period = Period::new(Interval::tau());
        let about = |mid: f64, w: f64| Interval::from_bounds(mid - w, mid + w);
        // How wide the end and the reference are, and how far apart.
        for (to, from) in [(0.01, 0.0), (0.0, 0.01), (0.01, 0.01), (0.0, 0.0)] {
            let astride = period.beside(about(1.0 + pi, to), about(1.0, from));
            for way in [-0.5, 0.5] {
                let start = 1.0 - way * from;
                let own = point.beside(1.0 + pi + way * to, start);
                assert!(
                    astride.lo() <= own && own <= astride.hi(),
                    "±{to} about ±{from}: a member's run ends at {own}, the box's {astride:?}"
                );
            }
            let short = period.beside(about(3.0, to), about(1.0, from));
            let width = short.hi() - short.lo();
            assert!(width < 0.021, "narrow short of it: {short:?}");
        }
        // A point a hair past half a turn, whose tie the box leaves open: the
        // run back that its one member takes is held as well.
        let past = pi.next_up();
        let own = point.beside(past, 0.0);
        let boxed = period.beside(Interval::from_f64(past), Interval::from_f64(0.0));
        assert!(
            boxed.lo() <= own && own <= boxed.hi(),
            "{own} is in {boxed:?}"
        );
    }

    /// **Two ends that move together read by their boxes alone**: each member
    /// runs one way by one length, and both ways are held where that length is
    /// within the boxes' width of half a turn.
    #[test]
    fn beside_holds_the_run_of_two_ends_that_move_together() {
        use crate::test_support::RawEnds as _;
        let pi = core::f64::consts::PI;
        let (point, period) = (Period::new(f64::tau()), Period::new(Interval::tau()));
        let from = Interval::from_bounds(0.9, 1.1);
        for (run, narrow) in [(1.0, true), (pi - 0.05, false), (pi + 0.05, false)] {
            let boxed = period.beside(from + Interval::from_f64(run), from);
            for start in [0.9, 1.0, 1.1] {
                let own = point.beside(start + run, start);
                assert!(
                    boxed.lo() <= own && own <= boxed.hi(),
                    "{run} from {start}: {own} is in {boxed:?}"
                );
            }
            assert_eq!(boxed.hi() - boxed.lo() < 0.21, narrow, "{run}: {boxed:?}");
        }
    }

    /// **At a point `beside` is `near` bit for bit**, on exact half turns and
    /// a few ulps to either side of them, whole turns off as well. Red where
    /// `near`'s own answer is named again.
    #[test]
    fn beside_at_a_point_is_near_on_half_turns_too() {
        let pi = core::f64::consts::PI;
        let point = Period::new(f64::tau());
        let mut rng = test_utils::fuzz::Rng::from_seed(0x4a1f);
        for _ in 0..20_000 {
            let from = rng.range(-7.0, 7.0);
            let way = if rng.below(2) == 0 { pi } else { -pi };
            let turns = [0.0, 1.0, 2.0][rng.below(3)] * f64::tau();
            let ulps = [-3, -2, -1, 0, 1, 2, 3][rng.below(7)];
            let mark = from + way + turns;
            let t = f64::from_bits(mark.to_bits().wrapping_add_signed(ulps));
            assert_eq!(
                point.beside(t, from).to_bits(),
                point.near(t, from).to_bits(),
                "{t} about {from}"
            );
        }
    }

    /// **A `t` that has no copy reads NaN**, rather than answering.
    #[test]
    fn near_reads_nan_where_there_is_no_copy() {
        let period = Period::new(f64::tau());
        assert!(period.near(f64::NAN, 0.0).is_nan());
        assert!(period.near(0.0, f64::INFINITY).is_nan());
    }

    /// **`near` does not widen an enclosure at the reference's antipode.**
    /// `t − reference` straddles half a turn: a floor of the gap there is a
    /// whole turn wide, the mark is undecided and takes the upper copy,
    /// and the answer is `t` moved by one turn, as narrow as `t` to the
    /// rounding of that turn.
    #[test]
    fn near_keeps_an_enclosure_narrow_across_the_antipode() {
        use crate::test_support::RawEnds as _;
        let tau = Interval::tau();
        let period = Period::new(tau);
        let r = Interval::from_f64(0.4);
        let w = 1e-9;
        let t = (r - Interval::pi()) + Interval::from_bounds(-w, w);
        let n = period.near(t, r);
        let width = |x: Interval| x.hi() - x.lo();
        assert!(
            width(n) <= width(t) + 1e-14,
            "width {} from {}",
            width(n),
            width(t)
        );
        assert!(n.lo() <= 0.4 + core::f64::consts::PI && 0.4 + core::f64::consts::PI <= n.hi());
        let floored = t + (r - t).periodic_branch(tau) * tau;
        assert!(
            width(floored) > 6.0,
            "the floor it replaces reads a turn wide"
        );
    }

    /// **A far gap on a mark names the branches astride it.** A bracket
    /// straddling the mark 40.5 periods out decides neither branch, and
    /// the walk stops on that mark with `[40, 41]`.
    #[test]
    fn a_far_gap_on_a_mark_stops_astride_it() {
        let mark = Interval::from_f64(40.5 * f64::tau());
        let gap =
            (mark - Interval::from_f64(1e-10)).enclosure_hull(mark + Interval::from_f64(1e-10));
        match Period::new(Interval::tau()).decide(PeriodAsked::T, gap, Margin::of, band()) {
            Err(WalkStop {
                miss: BranchMiss::OnMark(_) | BranchMiss::Undecided(_),
                astride: Some([40, 41]),
            }) => {}
            other => panic!("the walk stops on the mark at 40.5 periods: {other:?}"),
        }
    }

    /// **A mark proved and a mark left open stop the walk alike**, astride
    /// the same two branches, so [`Period::near`]'s copy is the same with a
    /// proof and without. Gaps in periods: on a mark near zero and far out,
    /// on either side, on the seam, just astride one, and wide enough to
    /// reach two or more. Red where the two arms of the walk's stop part.
    #[test]
    fn a_mark_proved_and_a_mark_left_open_stop_the_walk_alike() {
        use crate::test_support::RawEnds;
        let sign =
            |past: f64| crate::k_stats::decide_reported(PeriodAsked::T, Margin::of(past), band());
        let [below, on, above] = [-1.0, 0.0, 1.0].map(|past| sign(past).expect("a point's side"));
        let period = Period::new(Interval::from_f64(1.0));
        for ((lo, hi), astride) in [
            ((0.5, 0.5), [0, 1]),
            ((-0.5, -0.5), [-1, 0]),
            ((2.5, 2.5), [2, 3]),
            ((-6.5, -6.5), [-7, -6]),
            ((40.5, 40.5), [40, 41]),
            ((0.5 - 1e-12, 0.5 + 1e-12), [0, 1]),
            ((-0.6, 0.6), [0, 1]),
            ((0.4, 1.6), [0, 1]),
            ((0.6, 2.6), [1, 2]),
            ((-3.6, -1.4), [-2, -1]),
        ] {
            let gap = Interval::from_bounds(lo, hi);
            for proved in [false, true] {
                let stop = period.walk(gap, |past: Interval| {
                    if past.lo() > 0.0 {
                        Ok(above)
                    } else if past.hi() < 0.0 {
                        Ok(below)
                    } else if proved {
                        Ok(on)
                    } else {
                        Err(())
                    }
                });
                let stop = stop.map_err(|stop| stop.astride);
                assert_eq!(stop, Err(Some(astride)), "[{lo}, {hi}], proved: {proved}");
            }
        }
    }

    /// **Naming a copy asks for no proof**
    /// ([`Asks::Pick`](crate::sym::Asks::Pick)): `x − τ/2` is on the mark
    /// about `x` as an expression, which an ordinary walk has proved, and
    /// `near` names the upper copy with nothing proved. Red with the marks
    /// asked as decisions are.
    #[test]
    fn naming_a_copy_asks_for_no_proof() {
        use crate::{ParamSymbol, Sym, SymBudget};
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 16,
        };
        let at_the_mark = || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("named_copy_x"));
            let x = Sym::param(symbol, Interval::from_f64(0.7));
            let period = Period::new(Sym::tau());
            (period, x - Sym::from_f64(0.5) * period.length(), x)
        };
        let (stop, counts) = crate::sym::with_session(budget, || {
            let (period, t, x) = at_the_mark();
            period.decide(PeriodAsked::T, x - t, Margin::of, Band::least())
        });
        assert!(
            matches!(
                stop,
                Err(WalkStop {
                    miss: BranchMiss::OnMark(_),
                    ..
                })
            ),
            "{stop:?}"
        );
        assert_eq!(counts.symbolic, 1, "the gap is on the mark by identity");
        let (turns, counts) = crate::sym::with_session(budget, || {
            let (period, t, x) = at_the_mark();
            period.near_turns(t, x)
        });
        assert_eq!((turns, counts.symbolic), (Some(1), 0));
    }

    /// The step-by-step walk the gallop stands for: each mark from zero
    /// in turn, out to the first the gap does not clear.
    fn step_walk(gap: f64, asked: &core::cell::RefCell<Vec<f64>>) -> Result<i32, String> {
        let tau = f64::tau();
        let mark = |at: f64| {
            let m = gap - at * tau;
            asked.borrow_mut().push(m);
            crate::k_stats::decide(PeriodAsked::T, Margin::of(m), band())
                .map_err(crate::Escalation::erased)
        };
        let on = |k: i32, side: f64| f64::from(k) + side;
        let mut k = 0;
        let (mut below, mut above) = (false, false);
        loop {
            if !above {
                match mark(on(k, 0.5)) {
                    Ok(crate::Sign::Negative) => {}
                    Ok(crate::Sign::Positive) => {
                        (k, below, above) = (k + 1, true, false);
                        continue;
                    }
                    other => return Err(format!("{other:?} [{k}, {}]", k + 1)),
                }
            }
            if !below {
                match mark(on(k, -0.5)) {
                    Ok(crate::Sign::Positive) => {}
                    Ok(crate::Sign::Negative) => {
                        (k, below, above) = (k - 1, false, true);
                        continue;
                    }
                    other => return Err(format!("{other:?} [{}, {k}]", k - 1)),
                }
            }
            return Ok(k);
        }
    }

    /// **The gallop answers as the step-by-step walk does**, on branches,
    /// on marks and in band, from 40 periods down to 40 up; out to two
    /// periods it asks the same marks in the same order.
    #[test]
    fn the_gallop_answers_as_the_step_walk_does() {
        let tau = f64::tau();
        let band = band();
        let mut gaps = Vec::new();
        for k in -40..=40 {
            for frac in [0.0, 0.2, 0.49, -0.3] {
                gaps.push((f64::from(k) + frac) * tau);
            }
            let mark = (f64::from(k) + 0.5) * tau;
            gaps.extend([
                mark,
                mark + 0.5 * band.zero(),
                mark + 0.5 * (band.zero() + band.escalate()),
            ]);
        }
        for gap in gaps {
            let (walked, galloped) = (
                core::cell::RefCell::new(Vec::new()),
                core::cell::RefCell::new(Vec::new()),
            );
            let want = step_walk(gap, &walked);
            let got = Period::new(tau)
                .decide(
                    PeriodAsked::T,
                    gap,
                    |m| {
                        galloped.borrow_mut().push(m);
                        Margin::of(m)
                    },
                    band,
                )
                .map_err(|stop| {
                    let [lo, hi] = stop.astride.expect("a finite gap stops on a mark");
                    let sign = match stop.miss {
                        BranchMiss::OnMark(_) => "Ok(Zero)".to_owned(),
                        BranchMiss::Undecided(cause) => format!("{:?}", Err::<(), _>(cause)),
                    };
                    format!("{sign} [{lo}, {hi}]")
                });
            assert_eq!(got, want, "gap {:.6} periods", gap / tau);
            if (gap / tau).abs() <= 2.5 {
                assert_eq!(
                    *galloped.borrow(),
                    *walked.borrow(),
                    "gap {:.6} periods",
                    gap / tau
                );
            }
        }
    }

    /// **A far gap costs O(log k) marks**, and a branch past `i32`
    /// decides nothing: a billion periods out answers in under a hundred
    /// marks, and three billion stops undecided with no mark named.
    #[test]
    fn a_far_gap_costs_log_k_marks() {
        let tau = f64::tau();
        let asked = core::cell::Cell::new(0);
        let meter = |m| {
            asked.set(asked.get() + 1);
            Margin::of(m)
        };
        let period = Period::new(tau);
        assert!(matches!(
            period.decide(PeriodAsked::T, (1e9 + 0.25) * tau, meter, band()),
            Ok(1_000_000_000)
        ));
        assert!(asked.get() < 100, "{} marks", asked.get());
        assert!(matches!(
            period.decide(PeriodAsked::T, -3e9 * tau, Margin::of, band()),
            Err(WalkStop {
                miss: BranchMiss::Undecided(_),
                astride: None
            })
        ));
    }

    /// **A branch an `i32` names is answered, to its last value.** A
    /// gap just past `i32::MAX` periods decides `i32::MAX`, and its
    /// mirror `−i32::MAX`: the pair astride a mark is formed only where
    /// the walk stops on one.
    #[test]
    fn a_branch_at_i32_max_is_answered() {
        let tau = f64::tau();
        let k = f64::from(i32::MAX);
        let period = Period::new(tau);
        let up = period.decide(PeriodAsked::T, (k + 0.1) * tau, Margin::of, band());
        let down = period.decide(PeriodAsked::T, -(k + 0.1) * tau, Margin::of, band());
        assert!(matches!(up, Ok(i32::MAX)), "up: {up:?}");
        assert!(matches!(down, Ok(-2_147_483_647)), "down: {down:?}");
    }

    test_utils::gated_to!["crates/geom-core/src/period.rs"];

    /// **The gallop answers as the step-by-step walk does at `Interval`,
    /// metered** (a counterexample search: the seed varies). Enclosures
    /// of every width from a point to two periods, centred out to 300
    /// periods, half of them within 1e-7 periods of a half-period mark,
    /// metered at a lever of 0.37: the answer, the miss and the pair
    /// astride it agree with a walk that asks every mark from zero.
    #[test]
    fn the_gallop_answers_as_the_step_walk_does_at_interval() {
        use crate::k_stats::decide;
        use crate::{Real as _, Sign};
        use test_utils::fuzz;
        let mut rng = fuzz::start("period::period_rows::gallop_at_interval");
        let tau = Interval::tau();
        let arm = Interval::from_f64(0.37);
        let band = band();
        let meter = |g| Margin::metered(g, crate::InfSpeed::new(arm));
        let step_walk = |gap: Interval| -> String {
            let half = Interval::from_f64(0.5);
            let mark = |k: i32, side: Interval| {
                decide(
                    PeriodAsked::T,
                    meter(gap - (Interval::from_f64(f64::from(k)) + side) * tau),
                    band,
                )
            };
            let (mut k, mut below, mut above) = (0i32, false, false);
            loop {
                if !above {
                    match mark(k, half) {
                        Ok(Sign::Negative) => {}
                        Ok(Sign::Positive) => {
                            (k, below, above) = (k + 1, true, false);
                            continue;
                        }
                        Ok(Sign::Zero) => return format!("OnMark {:?}", [k, k + 1]),
                        Err(_) => return format!("Undecided {:?}", [k, k + 1]),
                    }
                }
                if !below {
                    match mark(k, Interval::zero() - half) {
                        Ok(Sign::Positive) => {}
                        Ok(Sign::Negative) => {
                            (k, below, above) = (k - 1, false, true);
                            continue;
                        }
                        Ok(Sign::Zero) => return format!("OnMark {:?}", [k - 1, k]),
                        Err(_) => return format!("Undecided {:?}", [k - 1, k]),
                    }
                }
                return format!("Ok({k})");
            }
        };
        let widths = [0.0, 1e-12, 1e-9, 3e-8, 1e-3, 0.4, 2.0];
        for trial in 0..fuzz::scaled(20_000) {
            let mut c = rng.range(-300.0, 300.0);
            if rng.unit() < 0.5 {
                c = c.round() + 0.5 + rng.range(-5e-8, 5e-8);
            }
            let w = widths[rng.below(widths.len())];
            let gap = (tau * Interval::from_f64(c)).enclosure_hull(tau * Interval::from_f64(c + w));
            let got = match Period::new(tau).decide(PeriodAsked::T, gap, meter, band) {
                Ok(k) => format!("Ok({k})"),
                Err(WalkStop {
                    miss: BranchMiss::OnMark(_),
                    astride: Some(a),
                }) => format!("OnMark {a:?}"),
                Err(WalkStop {
                    miss: BranchMiss::Undecided(_),
                    astride: Some(a),
                }) => format!("Undecided {a:?}"),
                Err(other) => format!("{other:?}"),
            };
            assert_eq!(
                got,
                step_walk(gap),
                "seed {:#x}, trial {trial}: centre {c} periods, width {w}",
                fuzz::seed()
            );
        }
    }

    /// **A gap that names no number decides nothing.** An infinite or
    /// NaN gap stops at once as undecided, with no mark: an infinite
    /// margin would read every mark definite and the walk would never
    /// end.
    #[test]
    fn a_gap_that_is_not_finite_stops_undecided() {
        let period = Period::new(f64::tau());
        for gap in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            assert!(
                matches!(
                    period.decide(PeriodAsked::T, gap, Margin::of, band()),
                    Err(WalkStop {
                        miss: BranchMiss::Undecided(_),
                        astride: None
                    })
                ),
                "{gap}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
mod turn_rows {
    use crate::NonzeroSign;
    use crate::k_stats::Bracket;
    use crate::{Band, Escalation, InfSpeed, MarginDiag, Real, SupSpeed};

    use super::{
        Bounded, Exact, Extent, NotForward, Period, Turn, TurnRow, TurnRows, TurnUndecided, Within,
    };

    crate::decisions! {
        /// What this module's rows decide.
        enum TurnAsked {
            Turn,
            Straddle,
            Fwd,
            Net,
        }
    }

    const EPS: f64 = 1e-9;
    const ROWS: TurnRows<TurnAsked, TurnAsked> =
        TurnRows::straddling(TurnAsked::Turn, TurnAsked::Straddle);

    fn band() -> Band {
        Band::new(EPS, 10.0 * EPS).expect("a band")
    }

    fn one_turn() -> Period<f64> {
        Period::new(f64::tau())
    }

    /// The extent `τ − h` of a fixture whose headroom is `h` parameter
    /// units: a hull from zero, so a negative `h` is an extent past a turn.
    fn past(h: f64) -> Extent<f64> {
        Extent::fixture(f64::tau() - h)
    }

    fn exact(h: f64) -> Result<Turn, TurnUndecided<Escalation<TurnAsked>>> {
        one_turn().turn(
            TurnRows::exact(TurnAsked::Turn),
            past(h),
            Exact::new(1.0),
            band(),
        )
    }

    /// The rule at an inf of 1 and a sup of 20, with what it recorded.
    fn turn_of(
        h: f64,
    ) -> (
        Result<Turn, TurnUndecided<Escalation<TurnAsked>>>,
        crate::k_stats::Recorded,
    ) {
        let bracket = Bracket::open();
        let rate = Bounded::new(InfSpeed::new(1.0), SupSpeed::new(20.0));
        let got = one_turn().turn(ROWS, past(h), rate, band());
        (got, bracket.finish())
    }

    fn reads(recorded: &crate::k_stats::Recorded) -> usize {
        recorded.verdicts.len() + recorded.escalations.len()
    }

    /// **An exact rate reads the headroom once**: short, whole and over
    /// are its three signs, and a reading in the band is undecided on the
    /// turn row, never over at the sup (which is the same reading).
    #[test]
    fn an_exact_rate_reads_the_headroom_once() {
        assert!(matches!(exact(20.0 * EPS), Ok(Turn::Short(_))), "short");
        assert!(matches!(exact(0.0), Ok(Turn::Whole(_))), "whole");
        assert!(
            matches!(exact(-0.5 * EPS), Ok(Turn::Whole(_))),
            "whole, over by ε/2"
        );
        assert!(matches!(exact(-20.0 * EPS), Ok(Turn::Over(_))), "over");
        for h in [3.0 * EPS, -3.0 * EPS] {
            let got = exact(h);
            assert!(
                matches!(
                    got,
                    Err(TurnUndecided {
                        on: TurnRow::Turn,
                        sup: None,
                        ..
                    })
                ),
                "{h:e}: {got:?}"
            );
        }
    }

    /// **A bounded rate decides each verdict on the bound that makes it
    /// sound** (module docs): a definite inf reading is the answer and the
    /// sup is not read; `Whole` needs the sup reading in the zero band;
    /// an inf `Zero` against a definite sup straddles, the lower bound on
    /// `h`'s length below the upper, and is over at the sup exactly where
    /// that sup reading is negative.
    #[test]
    fn a_bounded_rate_decides_on_the_sound_bound() {
        for (h, short) in [(20.0 * EPS, true), (-20.0 * EPS, false)] {
            let (got, recorded) = turn_of(h);
            let want = if short { "short" } else { "over" };
            assert!(
                matches!(
                    (got, short),
                    (Ok(Turn::Short(_)), true) | (Ok(Turn::Over(_)), false)
                ),
                "{want}: {got:?}"
            );
            assert_eq!(reads(&recorded), 1, "{want}: the inf reading alone");
        }
        let (got, recorded) = turn_of(0.04 * EPS);
        assert!(matches!(got, Ok(Turn::Whole(_))), "whole: {got:?}");
        assert_eq!(reads(&recorded), 2, "whole: both readings");
        for (h, over) in [(-0.9 * EPS, true), (0.9 * EPS, false)] {
            let (got, recorded) = turn_of(h);
            let Err(
                undecided @ TurnUndecided {
                    diag,
                    on: TurnRow::Straddle,
                    ..
                },
            ) = got
            else {
                panic!("{h:e}: a straddle: {got:?}");
            };
            assert_eq!(undecided.over_at_sup(), over, "{h:e}");
            assert_eq!(undecided.not_over_at_sup(), !over, "{h:e}");
            let diag = diag.erased();
            assert_eq!(diag.predicate, TurnAsked::Straddle.erased(), "{h:e}");
            // The headroom the rule read: `τ − (τ − h)`, rounded.
            let read = f64::tau() - (f64::tau() - h);
            let (lo, hi) = if over {
                (read * 20.0, read)
            } else {
                (read, read * 20.0)
            };
            assert_eq!(
                diag.margin,
                MarginDiag::enclosure(lo, hi),
                "{h:e}: the two readings' hull"
            );
            let escalations: Vec<_> = recorded.escalations.iter().map(|e| e.predicate()).collect();
            assert_eq!(
                escalations,
                [TurnAsked::Straddle.erased()],
                "{h:e}: one escalation, the straddle"
            );
        }
        // The inf reading in the band: undecided on its own margin, over at
        // the sup where the sup reading is definitely negative.
        for (h, over) in [(-3.0 * EPS, true), (3.0 * EPS, false)] {
            let (got, _) = turn_of(h);
            assert!(
                matches!(
                    got,
                    Err(u @ TurnUndecided { on: TurnRow::Turn, .. }) if u.over_at_sup() == over
                        && u.not_over_at_sup() == !over
                ),
                "{h:e}: {got:?}"
            );
        }
        // The inf reading Zero, the sup in the band: undecided on the sup's
        // margin, not over.
        let (got, _) = turn_of(-0.3 * EPS);
        assert!(
            matches!(
                got,
                Err(TurnUndecided {
                    on: TurnRow::Turn,
                    sup: None,
                    ..
                })
            ),
            "{got:?}"
        );
    }

    /// **The extent's doors**: a forward span decides its sign, refusing
    /// zero and reversed typed; a signed net quantity keeps its sign and
    /// its magnitude, refusing zero; a hull is its width; extents add.
    #[test]
    fn the_extent_doors_decide_what_they_claim() {
        let rate = InfSpeed::new(1.0);
        assert_eq!(
            Extent::forward(TurnAsked::Fwd, 1.0, 3.0, rate, band()).map(Extent::get),
            Ok(2.0)
        );
        assert!(matches!(
            Extent::forward(TurnAsked::Fwd, 1.0, 1.0, rate, band()),
            Err(NotForward::Zero(_))
        ));
        assert!(matches!(
            Extent::forward(TurnAsked::Fwd, 3.0, 1.0, rate, band()),
            Err(NotForward::Reversed(_))
        ));
        assert!(matches!(
            Extent::forward(TurnAsked::Fwd, 1.0, 1.0 + 3.0 * EPS, rate, band()),
            Err(NotForward::Undecided(_))
        ));
        let (sign, extent) = Extent::decide_signed(TurnAsked::Net, -2.0, rate, band()).unwrap();
        assert_eq!((sign, extent.get()), (NonzeroSign::Negative, 2.0));
        assert!(Extent::decide_signed(TurnAsked::Net, 0.0, rate, band()).is_err());
        assert_eq!(Extent::hull([2.0, -1.0, 0.5]).map(Extent::get), Some(3.0));
        assert_eq!(
            Extent::hull([1.0, 0.0]).map(Extent::get),
            Some(1.0),
            "either order"
        );
        assert!(Extent::hull(core::iter::empty::<f64>()).is_none());
        assert_eq!((Extent::fixture(1.0) + Extent::fixture(2.0)).get(), 3.0);
        let hull = one_turn().turn(
            TurnRows::exact(TurnAsked::Turn),
            Extent::hull([1.0]).unwrap(),
            Exact::new(1.0),
            band(),
        );
        assert!(
            matches!(hull, Ok(Turn::Short(_))),
            "a zero-width hull: {hull:?}"
        );
    }

    /// **No public door yields a negative extent or a rate the rule would
    /// read backwards** (the holes the review executed): at a negative
    /// rate a reversed span is not forward, and neither is a forward one;
    /// a negative exact rate reads as its magnitude, so an extent over a
    /// turn is still over; a bounded pair whose sup is below its inf is
    /// read with the sup lifted to the inf.
    #[test]
    fn no_door_yields_a_reversed_extent_or_rate() {
        let negative = InfSpeed::new(-1.0);
        for (t0, t1) in [(3.0, 1.0), (1.0, 3.0)] {
            assert!(
                matches!(
                    Extent::forward(TurnAsked::Fwd, t0, t1, negative, band()),
                    Err(NotForward::Reversed(_))
                ),
                "({t0}, {t1}) at a negative rate"
            );
        }
        let over = one_turn().turn(
            TurnRows::exact(TurnAsked::Turn),
            past(-20.0 * EPS),
            Exact::new(-1.0),
            band(),
        );
        assert!(matches!(over, Ok(Turn::Over(_))), "{over:?}");
        let odd = Bounded::new(InfSpeed::new(2.0), SupSpeed::new(1.0));
        assert_eq!(odd.sup().get(), 2.0, "the sup is lifted to the inf");
        let whole = one_turn().turn(ROWS, past(0.25 * EPS), odd, band());
        assert!(matches!(whole, Ok(Turn::Whole(_))), "{whole:?}");
    }

    /// **A floor below zero bounds nothing**: a headroom past the band at
    /// its magnitude is undecided, on either side of a turn, as at a floor
    /// of zero, and the sup alone says which side it lies on.
    #[test]
    fn a_floor_below_zero_decides_no_side_of_a_turn() {
        for (h, side) in [
            (20.0 * EPS, crate::Sign::Positive),
            (-20.0 * EPS, crate::Sign::Negative),
        ] {
            for floor in [0.0, -20.0] {
                let rate = Bounded::new(InfSpeed::new(floor), SupSpeed::new(20.0));
                let got = one_turn().turn(ROWS, past(h), rate, band());
                assert!(
                    matches!(&got, Err(undecided) if undecided.sup == Some(side)),
                    "short by {h:e} at a floor of {floor}: {got:?}"
                );
            }
        }
    }

    /// `Turn::within` is the turn a certificate keeps, and `Over` keeps none.
    #[test]
    fn within_drops_only_over() {
        let m = exact(0.0).unwrap().margin();
        assert_eq!(Turn::Short(m).within(), Some(Within::Short));
        assert_eq!(Turn::Whole(m).within(), Some(Within::Whole));
        assert_eq!(Turn::Over(m).within(), None);
    }
}

/// **A period stated by its domain's two ends** ([`Period::of_domain`]),
/// and where it moves a value ([`Period::moved`], [`domain_end`]), at
/// each scalar.
#[cfg(test)]
#[allow(clippy::float_cmp)]
mod domain_rows {
    use crate::test_support::RawEnds as _;
    use crate::{Dual, Interval, ParamSymbol, Real, Sym};

    use super::{DomainEnd, Period, domain_end};

    /// Domains that do not start at zero, three of whose `lo + (hi − lo)`
    /// misses `hi` at `f64`.
    const DOMAINS: [(f64, f64); 4] = [(0.3, 1.7), (0.4, 1.7), (0.6, 1.7), (0.7, 3.1)];

    fn up(x: f64) -> f64 {
        f64::from_bits(x.to_bits() + 1)
    }

    /// A bracket's two ends. A macro: the rows read brackets at several
    /// scalars and name no bound to do it.
    macro_rules! ends {
        ($x:expr) => {{
            let x = $x;
            (x.lo(), x.hi())
        }};
    }

    /// **The length is `hi − lo`, and the ends are kept as stated**: a
    /// period of a domain is a length for every reader of one
    /// ([`Period::length`], [`Period::times`], [`Period::half`]), the
    /// difference of its ends as the scalar computes it.
    #[test]
    fn a_domains_period_is_the_difference_of_its_ends() {
        for (lo, hi) in DOMAINS {
            let p = Period::of_domain(lo, hi);
            assert_eq!(p.length(), hi - lo, "[{lo}, {hi}] at f64");
            assert_eq!(p.times(3), 3.0 * (hi - lo), "[{lo}, {hi}]: three periods");
            assert_eq!(p.half(), (hi - lo) / 2.0, "[{lo}, {hi}]: half");
            let c = Interval::from_f64;
            let q = Period::of_domain(c(lo), c(hi));
            assert_eq!(
                ends!(q.length()),
                ends!(c(hi) - c(lo)),
                "[{lo}, {hi}] at Interval: the enclosure of the difference"
            );
        }
    }

    /// **Which end a value is at, per scalar** ([`domain_end`]): the same
    /// stored value is at its end; a value an ulp off, and an enclosure
    /// with width that contains the end, is at neither. At a scalar that
    /// carries more than a value the read is the value channel's.
    #[test]
    fn a_value_is_at_an_end_only_as_the_same_stored_number() {
        let (lo, hi) = (0.4, 1.7);
        assert_eq!(
            [lo, hi, up(lo), up(hi), 1.0].map(|x| domain_end(x, (lo, hi))),
            [
                Some(DomainEnd::Low),
                Some(DomainEnd::High),
                None,
                None,
                None
            ],
            "f64"
        );
        assert_eq!(
            domain_end(0.0_f64, (-0.0, 1.0)),
            Some(DomainEnd::Low),
            "f64: a zero of either sign is the zero end"
        );
        assert_eq!(
            domain_end(lo, (lo, lo)),
            Some(DomainEnd::Low),
            "a domain of one value reads its low end"
        );
        let c = Interval::from_f64;
        let wide = c(lo) + (c(hi) - c(lo)) - (c(hi) - c(lo));
        assert_eq!(
            (wide.lo() <= lo, lo <= wide.hi(), wide.lo() < wide.hi()),
            (true, true, true),
            "the round trip encloses lo with width"
        );
        assert_eq!(
            [
                c(lo),
                c(hi),
                c(up(lo)),
                wide,
                Interval::from_bounds(lo, up(lo))
            ]
            .map(|x| domain_end(x, (c(lo), c(hi)))),
            [
                Some(DomainEnd::Low),
                Some(DomainEnd::High),
                None,
                None,
                None
            ],
            "Interval"
        );
        let d = Dual::new;
        assert_eq!(
            [d(lo, 0.0), d(lo, 1.0), d(hi, -2.0), d(up(lo), 0.0)]
                .map(|x| domain_end(x, (Dual::constant(lo), Dual::constant(hi)))),
            [
                Some(DomainEnd::Low),
                // The value channel alone: a derivative is not read.
                Some(DomainEnd::Low),
                Some(DomainEnd::High),
                None
            ],
            "Dual: the value channel's reading"
        );
        let p =
            |name: &str, v: f64| Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), c(v));
        let (a, b, h) = (p("domain_a", lo), p("domain_b", lo), p("domain_h", hi));
        assert_eq!(
            [a, b, h, p("domain_c", up(lo)), a + (h - a) - (h - a)].map(|x| domain_end(x, (a, h))),
            [
                Some(DomainEnd::Low),
                // Another symbol with the same value: the numeric
                // channel's reading, as the function's doc says.
                Some(DomainEnd::Low),
                Some(DomainEnd::High),
                None,
                // An identity by expression whose numeric channel has
                // width is not read as the end.
                None
            ],
            "Sym<Interval>: the numeric channel's reading"
        );
    }

    /// **One period either way re-anchors the value on the other end;
    /// every other move is the sum**, at `f64` and at `Interval`. An end
    /// moved towards the other IS the other, as a point; a value off the
    /// ends moves by its offset from the end; `k` other than one step,
    /// and a period stated as a length, add `k` lengths.
    #[test]
    fn one_step_re_anchors_on_the_other_end() {
        macro_rules! at {
            ($t:ty, $scalar:expr) => {{
                let f = <$t>::from_f64;
                for (lo, hi) in DOMAINS {
                    let p = Period::of_domain(f(lo), f(hi));
                    let case = format!("{} [{lo}, {hi}]", $scalar);
                    assert_eq!(
                        ends!(p.moved(f(lo), 1)),
                        (hi, hi),
                        "{case}: lo up one is hi"
                    );
                    assert_eq!(
                        ends!(p.moved(f(hi), -1)),
                        (lo, lo),
                        "{case}: hi down one is lo"
                    );
                    assert_eq!(
                        ends!(p.moved(p.moved(f(lo), 1), -1)),
                        (lo, lo),
                        "{case}: there and back"
                    );
                    // One step from anywhere else: the offset from the
                    // near end, laid off from the far one.
                    for x in [hi, up(lo), 0.5 * (lo + hi), lo - 0.25] {
                        assert_eq!(
                            ends!(p.moved(f(x), 1)),
                            ends!(f(hi) + (f(x) - f(lo))),
                            "{case}: {x} up one is hi + (x − lo)"
                        );
                    }
                    for x in [lo, up(hi), 0.5 * (lo + hi), hi + 0.25] {
                        assert_eq!(
                            ends!(p.moved(f(x), -1)),
                            ends!(f(lo) + (f(x) - f(hi))),
                            "{case}: {x} down one is lo + (x − hi)"
                        );
                    }
                    // Every other `k` forms the sum, as the scalar computes it.
                    for (x, k) in [(lo, 0), (hi, 0), (lo, 2), (hi, -2), (lo, -3), (up(lo), 5)] {
                        assert_eq!(
                            ends!(p.moved(f(x), k)),
                            ends!(f(x) + f(f64::from(k)) * (f(hi) - f(lo))),
                            "{case}: {x} moved {k} is the sum"
                        );
                    }
                    // Stated as a length, there is no end to anchor on.
                    let stated = Period::new(f(hi) - f(lo));
                    for (x, k) in [(lo, 1), (hi, -1)] {
                        assert_eq!(
                            ends!(stated.moved(f(x), k)),
                            ends!(f(x) + f(f64::from(k)) * (f(hi) - f(lo))),
                            "{case}: a period stated as a length moves {x} by the sum"
                        );
                    }
                }
            }};
        }
        at!(f64, "f64");
        at!(Interval, "Interval");
        // What the re-anchoring is for: at `f64` the sum misses `hi` on
        // three of the four domains, and at `Interval` it has width on
        // every one.
        assert_eq!(
            DOMAINS.map(|(lo, hi)| lo + (hi - lo) == hi),
            [true, false, false, false],
            "f64: lo + (hi − lo) against hi"
        );
        let c = Interval::from_f64;
        assert_eq!(
            DOMAINS.map(|(lo, hi)| {
                let sum = c(lo) + (c(hi) - c(lo));
                sum.lo() < sum.hi()
            }),
            [true; 4],
            "Interval: the sum has width"
        );
        // A value an ulp off the end is laid off from the other end by
        // that ulp. At `f64` an offset under the far end's own rounding
        // rounds onto it; at `Interval` the result encloses the end and
        // the offset both, and is no point.
        let (lo, hi) = (0.4, 1.7);
        assert_eq!(
            Period::of_domain(lo, hi).moved(up(lo), 1),
            hi + (up(lo) - lo),
            "f64: an ulp past lo is hi + that ulp, as f64 rounds it"
        );
        let wide = Period::of_domain(c(lo), c(hi)).moved(c(up(lo)), 1);
        assert_eq!(
            (wide.lo() <= hi, hi < wide.hi()),
            (true, true),
            "Interval: an ulp past lo is an enclosure past hi, no point"
        );
    }

    /// **A move carries the value's derivative**, at `Dual`: the move's
    /// own, `x′ + hi′ − lo′`, whether or not the value is at an end.
    ///
    /// Red under a move that returns the end where the value equals it
    /// in its value channel (`moved(Dual::variable(lo), 1)` then has
    /// the end's derivative, `0`).
    #[test]
    fn a_move_at_dual_keeps_the_values_derivative() {
        let d = Dual::new;
        let (lo, hi) = (d(0.4, 0.0), d(1.7, 0.0));
        let p = Period::of_domain(lo, hi);
        let read = |x: Dual<f64>| (x.value, x.deriv);
        assert_eq!(
            read(p.moved(lo, 1)),
            (1.7, 0.0),
            "the end itself moves to the other end"
        );
        assert_eq!(
            read(p.moved(Dual::variable(0.4), 1)),
            (1.7, 1.0),
            "a value passing through lo moves to hi and keeps its derivative"
        );
        assert_eq!(
            read(p.moved(Dual::variable(1.7), -1)),
            (0.4, 1.0),
            "likewise through hi"
        );
        // Ends that move with the parameter.
        let (lo, hi) = (d(0.4, 0.25), d(1.7, 2.0));
        let p = Period::of_domain(lo, hi);
        assert_eq!(
            read(p.moved(lo, 1)),
            (1.7, 2.0),
            "moving ends: lo up one is hi, derivative and all"
        );
        assert_eq!(
            read(p.moved(d(0.4, 1.0), 1)),
            (1.7, 2.75),
            "moving ends: x′ + hi′ − lo′"
        );
    }

    /// **At `Sym` a move is arithmetic on the expression**: the
    /// domain's own end moves to the other end's value as a point; a
    /// value an ulp off moves with its offset.
    #[test]
    fn a_move_at_sym_is_arithmetic_on_the_expression() {
        let c = Interval::from_f64;
        let p =
            |name: &str, v: f64| Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), c(v));
        let (lo, hi) = (p("moved_lo", 0.4), p("moved_hi", 1.7));
        let period = Period::of_domain(lo, hi);
        assert_eq!(
            ends!(period.moved(lo, 1).value()),
            (1.7, 1.7),
            "lo up one is hi"
        );
        assert_eq!(
            ends!(period.moved(hi, -1).value()),
            (0.4, 0.4),
            "hi down one is lo"
        );
        let near = p("moved_near", up(0.4));
        assert_eq!(
            ends!(period.moved(near, 1).value()),
            ends!(c(1.7) + (c(up(0.4)) - c(0.4))),
            "a value an ulp off moves with its offset"
        );
    }
}
