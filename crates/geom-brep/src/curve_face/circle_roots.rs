//! **The circle root cores**: the two root finders every circle × surface
//! door hands its residual to. A door ([`super::conic_quadric`],
//! [`super::circle_torus`], [`super::ellipse_torus`]) computes the
//! residual's harmonics from the geometry, names its rows, and answers
//! [`CircleRoots`]; the first harmonic's root finding lives here, and a
//! degree-two or higher residual's in [`crate::half_angle`], read past
//! what it refuses, and the door rows' test readers read a method's
//! answer in the door's vocabulary (`door_shape`). Every door has one
//! shape: `(carrier, t0, t1, surface, band)`. A torus door refuses in
//! [`DoorRefusal`]: a wrong kind is [`DoorRefusal::Invariant`], and an
//! in-band classifying sign is [`DoorRefusal::Escalated`]. The conic × quadric door refuses in its
//! own [`super::conic_quadric::ConicQuadricRefusal`], naming the
//! surface's arm. The caller names the decision an escalation is.
//!
//! # The first-harmonic core
//!
//! A residual `R(θ) = c₀ + A₁ cos(θ − φ)`, a circle against a cone that it is
//! square to, has the EXACT range `[lo, hi] = [c₀ − A₁, c₀ + A₁]`. Its class is
//! decided on that range by the pose (`super::pose`, the zero lane's rungs, all
//! in the form's metres):
//!
//! - **noise** (`EdgeFacePose::Noise`) — the larger of the extremes'
//!   error bounds definitely past the escalation threshold, or not
//!   readable at all, refuses: every decision below reads the extremes,
//!   and the representation cannot resolve what the band asks of them.
//! - **coaxial** (`EdgeFacePose::Coaxial`) — the swing `A₁` in the zero
//!   band: the residual is `c₀` to within `A₁` plus that error, a
//!   constant whose ends (`EdgeFacePose::Constant`) definitely
//!   one-signed are apart, both in the zero band lie on the surface, and
//!   otherwise fall through to the extremes. Read at `c₀` alone, an
//!   in-band spread can cross zero while `c₀` sits past the escalation
//!   threshold whenever `K` is near 1.
//! - **extreme** (`EdgeFacePose::Extreme`), on `lo` and `hi`, each read
//!   as the interval its error bound spans — definitely one-signed is
//!   apart, definitely straddling is two roots, an end in the gap
//!   escalates, and an extreme in the zero band is a graze, whose
//!   curvature the pose reads. The noise meter bounds the error by the
//!   zero band, not by the gap's far edge, so an extreme read bare could
//!   clear `Kε` while its true value sits in the gap.
//!
//! # The roots of a crossing the pose read
//!
//! **A crossing is placed on its own residual, between the
//! extremes the pose decided** ([`roots_between_extremes`]). There the
//! harmonic is the residual less a second harmonic in the zero band,
//! `|A₂| ≤ ε`, so its roots are another curve's: on a shallow crossing
//! they stand `ε/|R′|` along the arc from the residual's, thousands of
//! bands. The two extremes stand past `Kε`, and past the second harmonic's
//! bound beyond that, on either side of zero, so each half turn between
//! them holds a root of the residual, and one only: at a root the harmonic
//! `R₁` is at most `|A₂|` from zero, so its slope
//! `√((R₁ − lo)(hi − R₁))` is at least `Kε` per radian, and the second
//! harmonic's is at most `2|A₂| ≤ 2ε`, less since `K > 2`
//! (`crates/geom-core/README.md`): every root there crosses one way.
//!
//! **Neither root's place is tested** (DL5.2, `crates/geom-core/README.md`):
//! it says which root it is, and not how near it lies along the arc.
//!
//! The half-angle ladder ([`crate::half_angle`]) is not used for a
//! first harmonic, for two reasons that are properties of the ladder
//! rather than of its cost. A CONSTANT residual (a coaxial carrier) makes
//! the quartic `F·(1 + t²)²`, a repeated complex pair the ladder cannot
//! answer, where the extremes say on-surface or miss. And a TANGENCY must
//! escalate: the extremes put it in the zero band, where the ladder,
//! deciding on a discriminant rather than on the range, can certify a
//! miss (`work/germ/the-half-angle-ladder-certifies-in-band-configurations.md`).

use crate::half_angle::MAX_DEGREE;
#[cfg(test)]
use crate::roots::Unsettled;
use crate::roots::{OnCarrier, Roots};
use geom_core::{Band, Decide, Indeterminate, Rounded, Sign};

/// **Why a conic root door refused**, in the door's own words: the
/// caller names the decision an escalation is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DoorRefusal {
    /// A classifying sign the door needed, or a touch it read, fell in
    /// the band's escalation gap.
    Escalated(Indeterminate),
    /// The door's readings contradict, or it was handed a carrier or a
    /// surface of a kind it does not read: a kernel defect.
    Invariant(&'static str),
}

/// What the certified roots of a circle against a surface say about the
/// whole carrier — the one answer every circle root door gives, in the
/// root finders' one shape ([`crate::roots`]): a miss, the carrier ON
/// the surface (its residual a zero constant; a constant definite
/// residual is a miss), or a certified count (even, at most twice the
/// residual's degree) of carrier parameters `θ`, each within `π` of the
/// arc's midpoint ([`Period::near`]), so it
/// compares with the arc `[t₀, t₁]` the caller passed without wrapping. A door that certifies none of these refuses
/// with an [`Unsettled`](crate::roots::Unsettled) beside its [`DoorRefusal`].
pub type CircleRoots<T> = Roots<T, { 2 * MAX_DEGREE }, OnCarrier>;

/// **A method's answer in the root doors' shape** (their wrappers): its
/// roots where no window meets the span, else the first window that does
/// ([`super::cross::Walked::on_span`]), refused as the door's escalation.
/// A window off the arc refuses nothing. A touch on the arc, which no count of
/// crossings says, is [`Unsettled::Tangency`], and one off it is no root.
///
/// # Errors
///
/// [`DoorRefusal::Escalated`] for a sign in the band's gap, and
/// [`DoorRefusal::Invariant`] for a fault or a count past the degree.
#[cfg(test)]
pub(super) fn door_shape<T: Decide>(
    span: &crate::curve_pair::Span<'_, T>,
    walked: &super::cross::Walked<T>,
    band: Band,
) -> Result<Result<CircleRoots<T>, Unsettled>, DoorRefusal> {
    use super::cross::WindowOf;
    use crate::curve_pair::MeetFault;
    match walked.on_span(span, band).first() {
        None if walked.touches(span, band) => Ok(Err(Unsettled::Tangency)),
        None => Roots::of(&walked.crossings())
            .map(Ok)
            .ok_or(DoorRefusal::Invariant(
                "a method read more roots than its degree allows",
            )),
        Some(&(_, of, left)) => {
            // The door refuses on it.
            left.rests();
            match of {
                WindowOf::End(_, diag) => Err(DoorRefusal::Escalated(diag)),
                WindowOf::Stretch(fault) | WindowOf::Root(_, fault) => match fault {
                    MeetFault::Escalated(diag) | MeetFault::Touch(diag) => {
                        Err(DoorRefusal::Escalated(diag))
                    }
                    MeetFault::Unsettled(why) => Ok(Err(why)),
                    MeetFault::Contradiction { readings } => Err(DoorRefusal::Invariant(readings)),
                    MeetFault::Desync
                    | MeetFault::Unwalked(_)
                    | MeetFault::Unsupported { .. }
                    | MeetFault::SurfaceUnread { .. } => Err(DoorRefusal::Invariant(
                        "a root door's method answered a window of no root door",
                    )),
                },
            }
        }
    }
}

/// A residual `c₀ + A₁ cos(θ − φ)` along a circle, `φ = atan2(sin_part, cos_part)`,
/// in metres of residual, given by its extremes `lo = c₀ − A₁` and
/// `hi = c₀ + A₁` — the one spelling of the range the door decides on,
/// `c₀` and `A₁` read off it — and the phase's two components.
///
/// Each extreme comes with a bound on its error as the door evaluated it,
/// in metres of residual: its rounding, and any term the caller dropped
/// to reach this form.
#[derive(Clone, Copy, Debug)]
pub struct FirstHarmonic<T: geom_core::Real> {
    /// The least residual, `c₀ − A₁`, with the bound on its error.
    pub lo: Rounded<T>,
    /// The greatest residual, `c₀ + A₁`, with the bound on its error.
    pub hi: Rounded<T>,
    /// The phase's cosine component.
    pub cos_part: T,
    /// The phase's sine component.
    pub sin_part: T,
}

impl<T: Decide> FirstHarmonic<T> {
    /// An upper bound on `|R|` over the turn: the larger extreme's
    /// magnitude, its bound included.
    pub fn most(&self) -> T {
        self.lo.magnitude().max(self.hi.magnitude())
    }

    /// The noise the pose's meter reads (`EdgeFacePose::Noise`): the
    /// larger of the extremes' error bounds, a bound on the residual's
    /// error at every `θ`.
    pub fn noise(&self) -> T {
        // bare-rounding: re-pose — a door read in a computation owed a re-posing.
        geom_core::running::widest_bound([self.lo, self.hi])
    }
}

/// **The two roots of a conic whose first harmonic the pose read
/// crossing**, each placed on the surface's `residual` along the conic
/// between the harmonic's two extremes, which the pose decided on either
/// side of zero ([`crate::half_angle::placed_between`], module docs), on a
/// carrier at most `speed_hi` fast. A half turn whose root does not read on
/// the surface under `row` is a window.
///
/// # Errors
///
/// A kernel fault's readings.
pub(super) fn roots_between_extremes<N: geom_core::decision::Names, T: Decide>(
    residual: &impl Fn(T) -> T,
    h: &FirstHarmonic<T>,
    (t0, t1): (T, T),
    speed_hi: T,
    row: N,
    band: Band,
) -> Result<super::cross::Walked<T>, &'static str> {
    let middle = geom::mid_param(t0, t1);
    let most = geom::Azimuth::of(h.sin_part, h.cos_part).near(middle);
    let (before, after) = (most - T::pi(), most + T::pi());
    super::cross::Walked::between(
        residual,
        &[
            ((before, Sign::Negative), most),
            ((most, Sign::Positive), after),
        ],
        (middle, speed_hi),
        row,
        band,
    )
}

/// A root door's answer for a row: its roots, or its refusal, a limit
/// (`Some`) or `None` for its decision's escalation.
///
/// # Panics
///
/// On any other refusal.
#[cfg(test)]
#[allow(clippy::panic)]
pub fn door_answer<T: geom_core::Real>(
    got: Result<Result<CircleRoots<T>, Unsettled>, DoorRefusal>,
) -> Result<CircleRoots<T>, Option<Unsettled>> {
    match got {
        Ok(found) => found.map_err(Some),
        Err(DoorRefusal::Escalated(_)) => Err(None),
        Err(other) => panic!("the door refused outside its decision: {other:?}"),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// **The most residual charges the larger extreme's bound.** `−0.5`
    /// within `0.25` and `0.6` within `0.1`: the most is `0.75`, the
    /// lower extreme's magnitude, which its value alone would put below
    /// the upper's.
    #[test]
    fn the_most_residual_charges_the_extremes_bound() {
        let h = FirstHarmonic {
            lo: Rounded {
                value: -0.5,
                error: 0.25,
            },
            hi: Rounded {
                value: 0.6,
                error: 0.1,
            },
            cos_part: 1.0,
            sin_part: 0.0,
        };
        assert_eq!(h.most(), 0.75, "the larger magnitude, bound included");
    }

    /// **The noise is the larger extreme's bound, on either side.** With
    /// the wider bound on the lower extreme and then on the upper, the
    /// noise is that wider one each time.
    #[test]
    fn the_noise_is_the_wider_extremes_bound() {
        let harmonic = |lo_error: f64, hi_error: f64| FirstHarmonic {
            lo: Rounded {
                value: -0.5,
                error: lo_error,
            },
            hi: Rounded {
                value: 0.6,
                error: hi_error,
            },
            cos_part: 1.0,
            sin_part: 0.0,
        };
        assert_eq!(harmonic(0.25, 0.1).noise(), 0.25, "the lower's wider");
        assert_eq!(harmonic(0.1, 0.25).noise(), 0.25, "the upper's wider");
    }
}
