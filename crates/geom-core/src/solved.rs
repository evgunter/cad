//! **A solved value the body stores, admitted by its check** (the crate
//! README, DL5.2, the paragraphs after the table).
//!
//! An `f64` search proposes a candidate where the solve has no closed
//! form (a crossing, a meeting, a root), and proves an enclosure of the
//! model's root ([`Encloses`]); [`decide_admit`] refuses a candidate
//! outside that enclosure, enters it at the scalar the body is built at,
//! runs the residual of the equation it solves there, decides that
//! residual against the caller's band, and hands back the admitted value
//! or the refusal.
//!
//! What the door holds: the value exists only after the check ran on
//! it, the candidate inside the enclosure its search proved and its
//! residual's margin read in the band's zero. Every candidate the door
//! would admit for the root lies in that enclosure, so the bound it
//! hands on ([`Reach`]) is the enclosure's: its length along, the band's
//! zero across. The value leaves with that bound ([`Admitted`]), so a
//! reader that decides where the value stands decides for every
//! candidate ([`decide_reaching`]) and not for the one
//! drawn. What it does not hold: that the residual measures the
//! candidate's point (a residual that ignores its argument admits
//! anything inside the enclosure), that the enclosure is one its search
//! proved (that is the minting type's, [`Encloses`]), or that the band
//! is the run's. So an admitted value claims that it lies within the
//! enclosure of the root and its residual read zero, never that it is
//! the true root.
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
//! let held = geom_core::test_support::enclosure((0.0, 1.0), 1.0);
//! geom_core::decisions! { enum Read { Row } }
//! let _ = geom_core::solved::decide_admit(Read::Row, 0.5, &held, band, |t: Dual64| {
//!     geom_core::solved::Checked { residual: Margin::of(t), witness: () }
//! });
//! ```
//!
//! ```compile_fail,E0277
//! use geom_core::{Band, Dual, Interval, Margin, Slots, Tol};
//! let band = Band::linear(Tol::witness()).unwrap();
//! let held = geom_core::test_support::enclosure((0.0, 1.0), 1.0);
//! geom_core::decisions! { enum Read { Row } }
//! let _ = geom_core::solved::decide_admit(Read::Row, 0.5, &held, band, |t: Dual<Interval, Slots<Interval, 4>>| {
//!     geom_core::solved::Checked { residual: Margin::of(t), witness: () }
//! });
//! ```
//!
//! ```compile_fail,E0277
//! use geom_core::{Band, DualInterval, Margin, Tol};
//! let band = Band::linear(Tol::witness()).unwrap();
//! let held = geom_core::test_support::enclosure((0.0, 1.0), 1.0);
//! geom_core::decisions! { enum Read { Row } }
//! let _ = geom_core::solved::decide_admit(Read::Row, 0.5, &held, band, |t: DualInterval| {
//!     geom_core::solved::Checked { residual: Margin::of(t), witness: () }
//! });
//! ```
//!
//! The same calls at the scalars that certify compile:
//!
//! ```
//! use geom_core::solved::{Checked, decide_admit};
//! use geom_core::{Band, Interval, Margin, Tol};
//! let band = Band::linear(Tol::witness()).unwrap();
//! let held = geom_core::test_support::enclosure((0.0, 1.0), 1.0);
//! geom_core::decisions! { enum Read { Row } }
//! let _ = decide_admit(Read::Row, 0.5, &held, band, |t: f64| Checked {
//!     residual: Margin::of(t),
//!     witness: (),
//! });
//! let _ = decide_admit(Read::Row, 0.5, &held, band, |t: Interval| Checked {
//!     residual: Margin::of(t),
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
//! A line a search's points place (a chart's row or column through the
//! measured feet of an edge's ends) enters by [`decide_admit_line`]:
//! built at `T` with the same lift, and admitted by a probe of the whole
//! line, its largest miss at the points that fix it.
//!
//! [`decide_admit`] is the entry of a number, and a value is never
//! admitted with no bound on its other candidates.

use crate::decision::Names;
use crate::predicate::{Band, Decide, Decided, Indeterminate, Margin, Sign};
use crate::real::Certifies;

/// **An admitted value with what its check bounded.** Only a door of
/// this module makes one, and the value leaves it only beside the bound
/// ([`Self::into_parts`]): a [`Reach`] for a number ([`decide_admit`]),
/// what the certificate bounded for a net ([`admit_net`]), a [`Probed`]
/// for a line ([`decide_admit_line`]).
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

/// **What a number's admission bounded**, in metres, in each direction a
/// reader decides on: every candidate the door admits has its point
/// within `across` of what the residual measures against (a crossing's
/// face), and within `along` of the admitted candidate's point, the
/// length of the enclosure its search proved (for a crossing parameter,
/// along the edge).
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
pub fn decide_reaching<T: Decide, N: Names>(
    row: N,
    length: Margin<T>,
    reach: f64,
    band: Band,
) -> Result<Sign, Indeterminate> {
    let nearest =
        crate::k_stats::decide_reported(row, length.less_floored(reach), band).map_err(N::erase)?;
    if nearest.sign == Sign::Positive {
        return Ok(Sign::Positive);
    }
    let farthest =
        crate::k_stats::decide_reported(row, length.less(-reach), band).map_err(N::erase)?;
    if farthest.sign == nearest.sign {
        return Ok(nearest.sign);
    }
    Err(N::erase(crate::k_stats::straddle(
        row, nearest, farthest, band,
    )))
}

/// **A distance decided out to every candidate**: lengthened by `reach`,
/// how far along another admissible candidate could lie, where the value
/// it was read at has one. `None` is a value that is one stated number (a
/// closed form's parameter, a held end), read alone: that is not a reach
/// of zero, which is a bound, and over a bound no distance is proved zero
/// ([`Margin::less`]).
///
/// # Errors
///
/// The band's escalation.
pub fn decide_lengthened<T: Decide, N: Names>(
    row: N,
    length: Margin<T>,
    reach: Option<f64>,
    band: Band,
) -> Result<Decided, N::Escalation> {
    match reach {
        None => crate::k_stats::decide_reported(row, length, band),
        Some(reach) => crate::k_stats::decide_reported(row, length.less(-reach), band),
    }
}

/// **Why [`decide_reaching_signed`] gave no sign**: one bound's reading
/// in the band's escalation, or two bounds that each decided and
/// disagree, the straddle ([`crate::k_stats::straddle`]). Both carry the
/// escalation they recorded; a reader that files them apart reads which.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Unreached {
    /// A bound's reading in the band's escalation.
    InBand(Indeterminate),
    /// Two decided bounds that disagree: `Zero` against a sign, or
    /// opposite signs.
    Straddle(Indeterminate),
}

impl Unreached {
    /// The escalation either kind recorded.
    #[must_use]
    pub const fn diag(self) -> Indeterminate {
        match self {
            Self::InBand(diag) | Self::Straddle(diag) => diag,
        }
    }
}

/// **A signed length read at an admitted value's point, decided for
/// every candidate within `reach` of it** (metres), as
/// [`decide_reaching`] decides a distance: `value − reach` and
/// `value + reach` are each decided under `row`, and where the two agree
/// that is every candidate's sign, both `Zero` included. Two decided
/// apart are the straddle, and so is a bound in band whose hull with
/// the other holds zero: no tighter tolerance decides those alike. A
/// bound in band beside one that keeps to its side of zero is in band.
/// `value` moves by at most the reach between two
/// candidates' points (a distance, a component along a unit, a height).
/// `None` is a value with no other candidate (a closed-form root, an
/// edge's own end), read once.
///
/// *Not yet*: over a box a refusal here is called final though the reach
/// shrinks with the box
/// (`work/boxfinish/a-leaf-is-refused-as-final-where-a-split-could-decide-it.md`).
///
/// # Errors
///
/// [`Unreached`], as its variants say.
pub fn decide_reaching_signed<T: Decide, N: Names>(
    row: N,
    value: T,
    reach: Option<T>,
    band: Band,
) -> Result<Sign, Unreached> {
    let Some(reach) = reach else {
        return crate::k_stats::decide(row, Margin::of(value), band)
            .map_err(|e| Unreached::InBand(N::erase(e)));
    };
    let lower =
        crate::k_stats::decide_reported(row, Margin::of(value - reach), band).map_err(N::erase);
    if matches!(
        lower,
        Ok(Decided {
            sign: Sign::Positive,
            ..
        })
    ) {
        return Ok(Sign::Positive);
    }
    let upper =
        crate::k_stats::decide_reported(row, Margin::of(value + reach), band).map_err(N::erase);
    match (lower, upper) {
        (Ok(lower), Ok(upper)) if lower.sign == upper.sign => Ok(lower.sign),
        (Ok(lower), Ok(upper)) => Err(Unreached::Straddle(N::erase(crate::k_stats::straddle(
            row, lower, upper, band,
        )))),
        // A bound in band: a tighter tolerance decides the two alike only
        // where their hull keeps to one side of zero. One that holds zero
        // is the straddle, whichever bound is in band, its margin the hull.
        (lower, upper) => {
            let margin = |read: &Result<Decided, Indeterminate>| match read {
                Ok(decided) => decided.margin,
                Err(diag) => diag.margin,
            };
            let hull = margin(&lower).hull(margin(&upper));
            let Some(diag) = lower.err().or(upper.err()) else {
                unreachable!("two decided bounds are read above")
            };
            match hull {
                Some(hull) if hull.holds_zero() => Err(Unreached::Straddle(diag.on(hull))),
                _ => Err(Unreached::InBand(diag)),
            }
        }
    }
}

/// **What a proving search showed holds every candidate of a root**: the
/// least and greatest parameter every candidate lies between, and an
/// upper bound, in metres, on the carrier's length between them.
/// [`decide_admit`] admits no candidate outside it, and the reach it
/// hands on along is its length.
///
/// For a crossing the search closed on, it encloses the model's root (a
/// sign change on a piece shown monotone, a box shown to hold one
/// solution). A span end a search names the meeting by the span's end
/// rule is the end's own parameter, of length zero: the root is within
/// the band's zero of it across, which is [`Reach::across`], and the
/// door admits that one parameter, so no other candidate stands along it.
///
/// An implementor is the type a search mints where it proves the
/// enclosure: it has no constructor outside that search but a test's,
/// so an enclosure is never a pair of numbers a caller states. The
/// implementors are held to that by one roster
/// (`tests/enclosure_mints.rs`), and a test states one through the test
/// door ([`crate::test_support::enclosure`]).
pub trait Encloses {
    /// The least and greatest parameter the search proved hold every
    /// candidate, ascending; at an enclosure scalar, the outer ends.
    fn over(&self) -> (f64, f64);

    /// An upper bound, in metres, on the carrier's length over
    /// [`Self::over`], rounded outward. NaN where nothing bounds it.
    fn length(&self) -> f64;
}

/// **What a candidate's check read** ([`decide_admit`]): the residual's
/// margin at the candidate, and whatever else the check computed there
/// (the point it read, say).
pub struct Checked<T, W> {
    /// The residual at the candidate, decided against the door's band.
    pub residual: Margin<T>,
    /// What else the check computed at the candidate.
    pub witness: W,
}

/// **Why [`decide_admit`] refused a candidate**: the enclosure bounds
/// nothing, the candidate lies outside it, its residual read definitely
/// past the band, or the band could not decide it. The site that asked
/// words the refusal; the door knows only which it was.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Unadmitted {
    /// The candidate lies outside the enclosure its search proved: it is
    /// no candidate of this root, whatever its residual reads.
    Outside {
        /// The check's decision.
        row: crate::decision::Predicate,
        /// The candidate the search proposed.
        candidate: f64,
        /// The parameters the enclosure holds ([`Encloses::over`]).
        over: (f64, f64),
    },
    /// The candidate's residual (`row`) read definitely past the band.
    Off {
        /// The check's decision.
        row: crate::decision::Predicate,
        /// The candidate the search proposed.
        candidate: f64,
    },
    /// The candidate's residual is in the band's escalation: neither on
    /// nor off at this tolerance.
    Undecided(Indeterminate),
    /// The enclosure gave no finite, ordered bound: no reader could
    /// decide for every candidate it holds.
    Unbounded {
        /// The check's decision.
        row: crate::decision::Predicate,
        /// The candidate the search proposed.
        candidate: f64,
    },
}

/// **The one door a stored solved number enters `T` by**: the `f64`
/// `candidate` an `f64` search proposed, the `enclosure` of the root
/// that search proved, and the `check` the site holds it to, the
/// residual of the equation the root solves read at `T` at the
/// candidate. A candidate outside the enclosure is refused before
/// anything is read. The check's residual is decided against `band`
/// under `row`; a reading in the band's zero admits the candidate with
/// its [`Reach`] (the band's zero across, the enclosure's length along)
/// and whatever else the check computed there (`W`). Any other reading
/// refuses ([`Unadmitted`]).
///
/// # Errors
///
/// [`Unadmitted::Unbounded`] where the enclosure's ends or length bound
/// nothing, [`Unadmitted::Outside`] where the candidate lies outside it,
/// [`Unadmitted::Off`] where the residual reads definitely past the
/// band, [`Unadmitted::Undecided`] where it is in its escalation.
pub fn decide_admit<T: Certifies, W>(
    row: impl Names,
    candidate: f64,
    enclosure: &(impl Encloses + ?Sized),
    band: Band,
    check: impl FnOnce(T) -> Checked<T, W>,
) -> Result<(Admitted<T>, W), Unadmitted> {
    let key = row.predicate();
    let over = enclosure.over();
    let along = enclosure.length();
    // NaN ends or length, ends out of order, or a negative length bound
    // nothing.
    if !(over.0 <= over.1 && along.is_finite() && along >= 0.0) {
        return Err(Unadmitted::Unbounded {
            row: key,
            candidate,
        });
    }
    if !(over.0 <= candidate && candidate <= over.1) {
        return Err(Unadmitted::Outside {
            row: key,
            candidate,
            over,
        });
    }
    // from_computed: door — geom_core::solved::decide_admit: the stored solved value's check runs
    //   at T inside it
    let value = T::from_computed(candidate);
    let Checked { residual, witness } = check(value);
    match crate::k_stats::decide(row, residual, band) {
        Ok(Sign::Zero) => Ok((
            Admitted {
                value,
                bound: Reach {
                    across: band.zero(),
                    along,
                },
            },
            witness,
        )),
        Ok(Sign::Positive | Sign::Negative) => Err(Unadmitted::Off {
            row: key,
            candidate,
        }),
        Err(why) => Err(Unadmitted::Undecided(crate::decision::erased_as(row, why))),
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

/// **The lift a proposal of several numbers is built at `T` with**,
/// handed to the builder by [`admit_net`] and [`decide_admit_line`] and
/// constructed nowhere else: its field is private, so a net or a line is
/// built at `T` from its `f64` candidate only inside its entry, where its
/// check runs.
///
/// ```compile_fail,E0451
/// let _ = geom_core::solved::NetLift::<f64> { enter: &|x| x };
/// ```
pub struct NetLift<'a, T> {
    enter: &'a dyn Fn(f64) -> T,
}

impl<T> NetLift<'_, T> {
    /// A computed number of the proposal (a fit's knot or pole, a foot's
    /// coordinate), entered at `T`: at `Sym` an opaque unknown.
    pub fn enter(&self, x: f64) -> T {
        (self.enter)(x)
    }
}

impl<T: crate::Real> NetLift<'_, T> {
    /// **A fitted net's knots entered at `T`**: each breakpoint its
    /// [`Self::enter`], the structure carried. A fit's knots are computed
    /// numbers, and `from_computed` at a certifying scalar keeps a point
    /// a point, so the structure stays the values' value channel. The
    /// entry's one crossing of held knots: it is no record walk, so no
    /// other record enters `T` by it:
    ///
    /// ```compile_fail,E0277
    /// use geom_core::scalar_map::MapScalar;
    /// use geom_core::solved::{admit_net, NetLift};
    /// use geom_core::test_support::TestCertificate;
    /// let _ = admit_net(&0.5_f64, |c: &f64, lift: &NetLift<'_, geom_core::Interval>| {
    ///     Ok::<_, ()>(geom_core::Point3::new(*c, *c, *c).walked(lift))
    /// }, |_| Ok(TestCertificate::bounding(0.25)));
    /// ```
    ///
    /// while a net's knots enter by it:
    ///
    /// ```
    /// use geom_core::solved::{admit_net, NetLift};
    /// use geom_core::spline::Knots;
    /// use geom_core::test_support::TestCertificate;
    /// let k = Knots::from(geom_core::KnotVector::unit_segment(core::num::NonZeroUsize::MIN));
    /// let admitted = admit_net(&k, |k: &Knots<f64>, lift: &NetLift<'_, geom_core::Interval>| {
    ///     Ok::<_, ()>(lift.knots(k))
    /// }, |_| Ok(TestCertificate::bounding(0.25)));
    /// assert!(admitted.is_ok());
    /// ```
    #[must_use]
    pub fn knots(&self, knots: &crate::spline::Knots<f64>) -> crate::spline::Knots<T> {
        knots.carried(|x| self.enter(x))
    }

    /// **A fitted net's weights entered at `T`**, each its
    /// [`Self::enter`], the `f64` channel carried: a positive point
    /// entered is a positive point, so the certification holds.
    #[must_use]
    pub fn weights(&self, weights: &crate::spline::Weights<f64>) -> crate::spline::Weights<T> {
        weights.carried(|x| self.enter(x))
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

/// **What a line's probe bounded** ([`decide_admit_line`]), in metres:
/// each point the probe read stands within `across` of what it was read
/// against. The probe reads the points that fix the line, so another line
/// it admits passes within twice that of this one there; between them it
/// bounds nothing, which the row's certificate does over the whole span.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Probed {
    across: f64,
}

impl Probed {
    /// How far a probed point lies from what it was read against: the
    /// zero of the band the probe was decided in.
    #[must_use]
    pub const fn across(self) -> f64 {
        self.across
    }
}

/// **The entry a line placed by measured points enters `T` by** (the
/// crate README, DL5.2): the first of `candidates` whose probe decides
/// zero. `enter` builds each at `T` from its `f64` points through the
/// [`NetLift`] it is handed, and `probe` reads what was built, its
/// largest miss at the points that fix the line. A candidate decided off
/// passes to the next, one in band is kept and refuses only where no
/// later one is admitted ([`crate::ladder::Answering::First`]).
/// `Ok(None)` where every candidate is off.
///
/// What it does not hold, and is the caller's: that `probe` reads the
/// line it is handed, at points that fix it.
///
/// A dual is not admitted ([`Certifies`]):
///
/// ```compile_fail,E0277
/// use geom_core::{Band, Dual64, Margin, Tol};
/// let band = Band::linear(Tol::witness()).unwrap();
/// geom_core::decisions! { enum Read { Row } }
/// let _ = geom_core::solved::decide_admit_line(
///     Read::Row, [0.0], band, |c, lift| lift.enter(*c), |t: &Dual64| Margin::of(*t),
/// );
/// ```
///
/// ```
/// use geom_core::{Band, Interval, Margin, Tol};
/// let band = Band::linear(Tol::witness()).unwrap();
/// geom_core::decisions! { enum Read { Row } }
/// let admitted = geom_core::solved::decide_admit_line(
///     Read::Row, [1.0, 0.0], band, |c, lift| lift.enter(*c), |t: &Interval| Margin::of(*t),
/// );
/// assert_eq!(admitted.unwrap().unwrap().bound().across(), band.zero());
/// ```
///
/// # Errors
///
/// The ladder's ranked [`Indeterminate`], where none decides zero and one
/// did not decide.
pub fn decide_admit_line<T: Certifies, C, L>(
    row: impl Names,
    candidates: impl IntoIterator<Item = C>,
    band: Band,
    enter: impl Fn(&C, &NetLift<'_, T>) -> L,
    probe: impl Fn(&L) -> Margin<T>,
) -> Result<Option<Admitted<L, Probed>>, Indeterminate> {
    use crate::ladder::{Answering, Rung, climb};
    let lift = NetLift {
        // from_computed: door — geom_core::solved::decide_admit_line: a line is built at T inside
        //   it, and its probe is decided there
        enter: &|x: f64| T::from_computed(x),
    };
    let bound = Probed {
        across: band.zero(),
    };
    climb(Answering::First, candidates, |candidate| {
        let value = enter(&candidate, &lift);
        Rung::decide(row, probe(&value), band, |d| {
            (d.sign == Sign::Zero).then_some(Admitted { value, bound })
        })
    })
    .into_reading()
}

#[cfg(test)]
mod rows;
