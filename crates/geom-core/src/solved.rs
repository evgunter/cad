//! **A solved value the body stores, admitted by its check** (the crate
//! README, DL5.2, the paragraphs after the table).
//!
//! An `f64` search proposes a candidate where the solve has no closed
//! form (a crossing, a meeting, a root); [`decide_admit`] enters it at
//! the scalar the body is built at, runs the residual the caller hands
//! it there, decides that residual against the caller's band, and hands
//! back the admitted value or the refusal.
//!
//! What the door holds: the value exists only after the check ran on
//! it, its residual's margin read in the band's zero and the check
//! bounded how far another candidate it would admit could lie
//! ([`Reach`]). The value leaves with that bound ([`Admitted`]), so a
//! reader that decides where the value stands decides for every
//! candidate ([`decide_reaching`], [`Reach::bands`]) and not for the one
//! drawn. What it does not hold: that the residual measures the
//! candidate's point (a residual that ignores its argument admits
//! anything), that the reach the check states is one, or that the band
//! is the run's (all three are the caller's). So an admitted value
//! claims that its residual read on and that every candidate the check
//! admits lies within its reach, never that it is the true root.
//!
//! What the admitted value is at each scalar the door admits:
//!
//! - `f64`: the candidate, its residual read on within the band;
//! - an enclosure scalar: the candidate as one point for the whole
//!   family, every member's residual there read on within the band;
//!   where no one number reads on for every member, the refusal;
//! - `Sym`: an opaque unknown, which claims nothing
//!   ([`Real::from_computed`](crate::Real::from_computed)).
//!
//! A dual is not admitted: it does not certify ([`Certifies`]), and a
//! candidate carries no tangent to give it.
//!
//! ```compile_fail,E0277
//! use geom_core::{Band, Dual64, Margin, Tol};
//! let band = Band::linear(Tol::witness()).unwrap();
//! let _ = geom_core::solved::decide_admit("row", 0.5, band, |t: Dual64| {
//!     geom_core::solved::Checked { residual: Margin::of(t), reach: 0.0, witness: () }
//! });
//! ```
//!
//! ```compile_fail,E0277
//! use geom_core::{Band, Dual, Interval, Margin, Slots, Tol};
//! let band = Band::linear(Tol::witness()).unwrap();
//! let _ = geom_core::solved::decide_admit("row", 0.5, band, |t: Dual<Interval, Slots<Interval, 4>>| {
//!     geom_core::solved::Checked { residual: Margin::of(t), reach: 0.0, witness: () }
//! });
//! ```
//!
//! ```compile_fail,E0277
//! use geom_core::{Band, DualInterval, Margin, Tol};
//! let band = Band::linear(Tol::witness()).unwrap();
//! let _ = geom_core::solved::decide_admit("row", 0.5, band, |t: DualInterval| {
//!     geom_core::solved::Checked { residual: Margin::of(t), reach: 0.0, witness: () }
//! });
//! ```
//!
//! The same calls at the scalars that certify compile:
//!
//! ```
//! use geom_core::solved::{Checked, decide_admit};
//! use geom_core::{Band, Interval, Margin, Tol};
//! let band = Band::linear(Tol::witness()).unwrap();
//! let _ = decide_admit("row", 0.5, band, |t: f64| Checked {
//!     residual: Margin::of(t),
//!     reach: 0.0,
//!     witness: (),
//! });
//! let _ = decide_admit("row", 0.5, band, |t: Interval| Checked {
//!     residual: Margin::of(t),
//!     reach: 0.0,
//!     witness: (),
//! });
//! ```
//!
//! A fitted net (a curve fitted through measured feet, one of many that
//! would serve) enters by [`admit_net`]: the caller builds the net at
//! `T` from the `f64` candidate with the lift the entry hands it, and the
//! entry runs the caller's check on what was built, the certificate that
//! admits the net, and hands back the net with what that check bounded.
//!
//! [`decide_admit`] is the entry of a number, and every check states its
//! reach: a value is never admitted with no bound on its other
//! candidates. It is spelled `decide_*` so the predicate censuses read
//! the row each caller hands it as decided, as they read any funnel's
//! (`test_utils::source::predicate_census`).

use crate::predicate::{Band, BandError, Decide, Indeterminate, Margin, Sign};
use crate::real::Certifies;

/// **An admitted value with what its check bounded.** Only a door of
/// this module makes one, and the value leaves it only beside the bound
/// ([`Self::into_parts`]): a [`Reach`] for a number ([`decide_admit`]),
/// what the certificate bounded for a net ([`admit_net`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Admitted<V, B = Reach> {
    value: V,
    bound: B,
}

impl<V, B> Admitted<V, B> {
    /// The value and the bound its check gave.
    pub fn into_parts(self) -> (V, B) {
        (self.value, self.bound)
    }

    /// What the check bounded.
    pub const fn bound(&self) -> &B {
        &self.bound
    }
}

/// **What a number's check bounded**, in metres, in each direction a
/// reader decides on: every candidate the check admits has its point
/// within `across` of what the residual measures against (a crossing's
/// face), and within `along` of the admitted candidate's point (for a
/// crossing parameter, along the edge).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reach {
    across: f64,
    along: f64,
}

impl Reach {
    /// How far a candidate's point lies from what the residual measures
    /// against: the zero of the band the residual was decided in.
    #[must_use]
    pub const fn across(self) -> f64 {
        self.across
    }

    /// How far another admissible candidate's point lies from the
    /// admitted one's.
    #[must_use]
    pub const fn along(self) -> f64 {
        self.along
    }

    /// **The bands a reading taken at the admitted point is decided
    /// against, for a reader that takes a band and not a margin**: under
    /// the first a length decided past the band is past `band` at every
    /// candidate's point, a length moving by at most [`Self::along`]
    /// between them; under the second a length decided zero is zero at
    /// every candidate's too. The second is `None` where the reach is
    /// not inside the band's zero: no zero reading there is every
    /// candidate's.
    ///
    /// # Errors
    ///
    /// [`Band::new`]'s, for a reach that takes the escalation past the
    /// finite range.
    pub fn bands(self, band: Band) -> Result<(Band, Option<Band>), BandError> {
        let escalate = band.escalate() + self.along;
        let clear = Band::new(band.zero(), escalate)?;
        let on = if self.along < band.zero() {
            Some(Band::new(band.zero() - self.along, escalate)?)
        } else {
            None
        };
        Ok((clear, on))
    }
}

/// **A distance read at an admitted value's point, decided for every
/// candidate within `reach` of it**: past the band where `length` less
/// the reach is, zero where `length` and the reach together are, and
/// otherwise the band's escalation, a straddle of the two under the
/// same `row` where each decided ([`crate::k_stats::straddle`]: the two
/// bounds are one reading's, so the straddle is that reading's).
/// `length` is a distance, never negative.
///
/// # Errors
///
/// The band's escalation where the reading is not every candidate's.
pub fn decide_reaching<T: Decide>(
    row: &'static str,
    length: Margin<T>,
    reach: f64,
    band: Band,
) -> Result<Sign, Indeterminate> {
    let nearest = crate::k_stats::decide_reported(row, length.less_floored(reach), band)?;
    if nearest.sign == Sign::Positive {
        return Ok(Sign::Positive);
    }
    let farthest = crate::k_stats::decide_reported(row, length.less(-reach), band)?;
    if farthest.sign == nearest.sign {
        return Ok(nearest.sign);
    }
    Err(crate::k_stats::straddle(row, nearest, farthest, band))
}

/// **What a candidate's check read** ([`decide_admit`]): the residual's
/// margin at the candidate, what the check states of how far along
/// another candidate it would admit could lie from it (metres,
/// [`Reach::along`]), and whatever else the check computed there (the
/// point it read, say).
pub struct Checked<T, W> {
    /// The residual at the candidate, decided against the door's band.
    pub residual: Margin<T>,
    /// The check's bound on [`Reach::along`].
    pub reach: f64,
    /// What else the check computed at the candidate.
    pub witness: W,
}

/// **Why [`decide_admit`] refused a candidate**: its residual read
/// definitely past the band, the band could not decide it, or the check
/// bounded no reach. The site that asked words the refusal; the door
/// knows only which of the three it was.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Unadmitted {
    /// The candidate's residual (`row`) read definitely past the band.
    Off {
        /// The check's predicate name.
        row: &'static str,
        /// The candidate the search proposed.
        candidate: f64,
    },
    /// The candidate's residual is in the band's escalation: neither on
    /// nor off at this tolerance.
    Undecided(Indeterminate),
    /// The candidate's residual read on, and the check gave no finite
    /// bound on how far another candidate it would admit could lie.
    Unbounded {
        /// The check's predicate name.
        row: &'static str,
        /// The candidate the search proposed.
        candidate: f64,
    },
}

/// **The one door a stored solved number enters `T` by**: the `f64`
/// `candidate` an `f64` search proposed, and the `check` the site holds
/// it to, read at `T` at the candidate. The check's residual is decided
/// against `band` under `row`; a reading in the band's zero admits the
/// candidate with what the check stated, a finite reach as a [`Reach`]
/// (the band's zero across, the check's reach along), and whatever else
/// the check computed there (`W`). Any other reading refuses
/// ([`Unadmitted`]).
///
/// # Errors
///
/// [`Unadmitted::Off`] where the residual reads definitely past the
/// band, [`Unadmitted::Undecided`] where it is in its escalation,
/// [`Unadmitted::Unbounded`] where the check stated a reach that bounds
/// nothing.
pub fn decide_admit<T: Certifies, W>(
    row: &'static str,
    candidate: f64,
    band: Band,
    check: impl FnOnce(T) -> Checked<T, W>,
) -> Result<(Admitted<T>, W), Unadmitted> {
    // from_computed: door — geom_core::solved::decide_admit: the stored solved value's check runs
    //   at T inside it
    let value = T::from_computed(candidate);
    let Checked {
        residual,
        reach,
        witness,
    } = check(value);
    match crate::k_stats::decide(row, residual, band) {
        // A reach that is not finite, or is negative, bounds nothing.
        Ok(Sign::Zero) if reach.is_finite() && reach >= 0.0 => Ok((
            Admitted {
                value,
                bound: Reach {
                    across: band.zero(),
                    along: reach,
                },
            },
            witness,
        )),
        Ok(Sign::Zero) => Err(Unadmitted::Unbounded { row, candidate }),
        Ok(Sign::Positive | Sign::Negative) => Err(Unadmitted::Off { row, candidate }),
        Err(why) => Err(Unadmitted::Undecided(why)),
    }
}

/// **What a fitted net's certificate bounded**: the type a check
/// [`admit_net`] runs must return. Only certificate results implement it
/// (a pcurve row's record, an edge certificate's limbs), so a check that
/// bounds nothing (`|_| Ok(())`) does not compile, and the entry returns
/// no net beside nothing:
///
/// ```compile_fail,E0277
/// use geom_core::solved::{admit_net, NetLift};
/// let _ = admit_net(&0.5_f64, |c: &f64, lift: &NetLift<'_, f64>| Ok::<_, ()>(lift.enter(*c)), |_| Ok(()));
/// ```
///
/// Its implementors live in the crates that certify nets, so it is no
/// seal: any crate can implement [`net_certificate_roster::Listed`]. What
/// closes the roster is the census in `scripts/gates/from-computed-sites.sh`,
/// which names every implementor and every caller of the entry by path and
/// refuses any other mention of either name.
pub trait NetCertificate: net_certificate_roster::Listed {}

impl<B: net_certificate_roster::Listed> NetCertificate for B {}

/// **The roster of [`NetCertificate`]'s implementors**: not a seal, since
/// any crate can implement [`Listed`](net_certificate_roster::Listed).
/// The census in `scripts/gates/from-computed-sites.sh` closes it: an
/// implementor it does not name by path, or any other mention of this
/// module outside this file, fails the gate.
#[doc(hidden)]
pub mod net_certificate_roster {
    /// A certificate result the census names.
    pub trait Listed {}
}

/// **The lift a fitted net is built at `T` with**, handed to the builder
/// by [`admit_net`] and constructed nowhere else: its field is private,
/// so a net is built at `T` from its `f64` candidate only inside the
/// entry, where its certificate runs.
///
/// ```compile_fail,E0451
/// let _ = geom_core::solved::NetLift::<f64> { enter: &|x| x };
/// ```
pub struct NetLift<'a, T> {
    enter: &'a dyn Fn(f64) -> T,
}

impl<T> NetLift<'_, T> {
    /// A computed number of the net (a fit's knot or pole), entered at
    /// `T`: at `Sym` an opaque unknown.
    pub fn enter(&self, x: f64) -> T {
        (self.enter)(x)
    }
}

/// **The one entry a fitted net enters `T` by** (the crate README,
/// DL5.2: a fitted image is a proposal, `f64` by type until the door of
/// the check that admits it). `enter` builds the net at `T` from the
/// `f64` `candidate`, every computed number of it (a fit's knots and
/// poles) through the [`NetLift`] it is handed, which only this entry
/// constructs; `check` runs the certificate that admits the net on what
/// was built, held as an admitted value is held ([`crate::Real::Admits`]),
/// and its `Ok` is what that certificate bounded ([`NetCertificate`]: for
/// a chart image, the envelope of the wall composed with it about its
/// carrier). The held net leaves only beside that bound ([`Admitted`]),
/// and never without the check having run. It is the only maker of a
/// held value (DL5.3), so a variant that holds one holds this entry's.
///
/// The entry takes no enclosure, unlike [`decide_admit`]: a net is one of
/// many that would serve, admitted by its certificate, not a number
/// chosen inside a bracket a search proved. What the types hold: the net
/// is built at `T` only here, and a check returns a certificate's result.
/// What they do not, and the census of the entry's callers
/// (`scripts/gates/from-computed-sites.sh`) is where review reads it: that
/// `enter` builds from `candidate`, and that `check` reads the net it is
/// handed.
///
/// A dual is not admitted ([`Certifies`]):
///
/// ```compile_fail,E0277
/// use geom_core::solved::{admit_net, NetLift};
/// use geom_core::test_support::TestCertificate;
/// let _ = admit_net(&0.5_f64, |c: &f64, lift: &NetLift<'_, geom_core::Dual64>| {
///     Ok::<_, ()>(lift.enter(*c))
/// }, |_| Ok(TestCertificate::bounding(0.25)));
/// ```
///
/// ```
/// use geom_core::solved::{admit_net, NetLift};
/// use geom_core::test_support::TestCertificate;
/// let admitted = admit_net(&0.5_f64, |c: &f64, lift: &NetLift<'_, geom_core::Interval>| {
///     Ok::<_, ()>(lift.enter(*c))
/// }, |_| Ok(TestCertificate::bounding(0.25)));
/// assert_eq!(admitted.map(|a| *a.bound()), Ok(TestCertificate::bounding(0.25)));
/// ```
///
/// # Errors
///
/// `enter`'s refusal where the net does not build at `T`, and `check`'s
/// where the certificate refuses it.
pub fn admit_net<T: Certifies, C: ?Sized, N, B: NetCertificate, E>(
    candidate: &C,
    enter: impl FnOnce(&C, &NetLift<'_, T>) -> Result<N, E>,
    check: impl FnOnce(&T::Admits<N>) -> Result<B, E>,
) -> Result<Admitted<T::Admits<N>, B>, E>
where
    N: Clone + core::fmt::Debug + Send + Sync + 'static,
{
    let lift = NetLift {
        // from_computed: door — geom_core::solved::admit_net: a fitted net is built at T inside
        //   it, and its certificate runs there
        enter: &|x: f64| T::from_computed(x),
    };
    let value = T::admit_entered(enter(candidate, &lift)?, crate::real::door::NET_ENTRY);
    let bound = check(&value)?;
    Ok(Admitted { value, bound })
}

#[cfg(test)]
mod rows;
