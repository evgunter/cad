//! **A torus's radii, as its surface holds them** (DESIGN `[sizes]`): a
//! ring `R > r > 0` decided on the run's band where the torus comes to
//! exist, its radii [`Size`]s.
//!
//! [`RingTorus::of`] is the one decision: the tube `r > 0` first, under
//! the producer's row ([`RadiusMint`]), then the ring `R − r > 0`, under
//! the convention's (`ring_torus_convention`), then both sizes. The
//! tube goes first because `R − r` alone passes a non-positive tube
//! whenever the difference stays positive (`r = −R` reads `2R`). The
//! one other mint is a blend spine's regularity token
//! ([`RingTorus::of_regular_spine`]), whose decision implies both
//! halves.
//!
//! A reader of a [`Surface::Torus`](crate::Surface::Torus) or a
//! [`Curve3::Spiric`](crate::Curve3::Spiric) holds the ring by holding
//! the carrier and decides nothing further about it; a re-frame or a
//! scalar lift ([`RingTorus::lifted`]) carries it, and a torus whose
//! radii are new numbers (an offset) mints its own.
//!
//! A ring is minted only by a decision:
//!
//! ```compile_fail,E0451
//! let s = geom_core::Size::new(2.0_f64).unwrap();
//! let _ = geom::RingTorus { major: s, minor: s };
//! ```

use geom_core::lift::{Lift, TryLift};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, Real, Sign, Size, SizeRefusal, SizeRole,
};

use super::SpineRegular;
use crate::rows::{RING_ROW, RadiusMint, RadiusSite};

/// **A torus's radii, decided a ring** (the module docs). The fields
/// are private; [`RingTorus::of`] mints it.
#[derive(Clone, Copy)]
pub struct RingTorus<T> {
    major: Size<T>,
    minor: Size<T>,
}

/// A ring renders as its two numbers, `(R, r)`: the witness is the same
/// values, so a reading of a surface by its `Debug` (a digest, a memo
/// key, a refusal's payload) is the one it was when the radii were bare
/// scalars.
impl<T: Real> core::fmt::Debug for RingTorus<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("")
            .field(&self.major_radius())
            .field(&self.minor_radius())
            .finish()
    }
}

/// **Radii the band did not decide a ring**, by the first half of the
/// convention that did not read `Positive`: the row it was decided
/// under and its verdict, decided non-positive or left undecided.
#[derive(Clone, Debug, PartialEq)]
pub enum NotARing {
    /// The tube half, `r > 0`.
    Tube {
        /// The row it was decided under.
        site: &'static str,
        /// Its verdict.
        verdict: Result<Decided, Indeterminate>,
    },
    /// The ring half, `R − r > 0`.
    Ring {
        /// The row it was decided under.
        site: &'static str,
        /// Its verdict.
        verdict: Result<Decided, Indeterminate>,
    },
}

impl NotARing {
    /// The refusal as the collapsed-arm gate states it
    /// ([`geom_core::k_stats::gate_rejection`]): an undecided half's own
    /// escalation, or a decided non-positive half's rejection under the
    /// half's row.
    #[must_use]
    pub fn escalation(self, band: Band) -> Indeterminate {
        let (Self::Tube { site, verdict } | Self::Ring { site, verdict }) = self;
        match verdict {
            Err(diag) => diag,
            Ok(decided) => geom_core::k_stats::gate_rejection(
                site,
                decided,
                band,
                geom_core::SizedPass::Positive,
            ),
        }
    }
}

/// **Numbers that are no ring torus**: a half of the convention the
/// band did not decide ([`NotARing`]), or a ring decided whose radius is
/// no finite length.
#[derive(Clone, Debug, PartialEq)]
pub enum NotARingTorus {
    /// The band did not decide the ring.
    NotARing(NotARing),
    /// Decided a ring, and a radius is no size (`R = ∞`, whose ring half
    /// reads `+∞`, positive).
    Unbounded(SizeRefusal),
}

impl NotARingTorus {
    /// **The refusal as a producer carries it** ([`RingRefusal`]): the
    /// band's escalation ([`NotARing::escalation`]), or the size mint's
    /// refusal.
    #[must_use]
    pub fn refusal(self, band: Band) -> RingRefusal {
        match self {
            Self::NotARing(not) => RingRefusal::Band(not.escalation(band)),
            Self::Unbounded(refusal) => RingRefusal::Size(refusal),
        }
    }
}

/// **Why a producer could not state a torus**: its radii refused at the
/// ring's mint ([`NotARingTorus::refusal`]).
#[derive(Clone, Debug, PartialEq)]
pub enum RingRefusal {
    /// The run's band did not decide the ring: a half in the band, not a
    /// number, or decided zero or negative.
    Band(Indeterminate),
    /// Decided a ring, and a radius is no finite length.
    Size(SizeRefusal),
}

impl RingRefusal {
    /// **The refusal's sentence about `whose` radii**, ending in its
    /// recourse: an undecided half as the question the band left open
    /// ([`Indeterminate::undecided`]), with the tolerance that decides
    /// it where the margin gives one.
    #[must_use]
    pub fn told(&self, whose: impl core::fmt::Display) -> String {
        match self {
            Self::Band(source) => source
                .undecided(
                    format_args!(
                        "whether {whose} is a ring torus (a positive tube inside a larger major \
                         radius)"
                    ),
                    source.ending(
                        "make the tube and the gap between the radii clearly larger than the \
                         tolerance",
                    ),
                )
                .to_string(),
            Self::Size(refusal) => format!(
                "{whose} has a radius that is no size: {refusal}. Recourse: supply finite radii"
            ),
        }
    }

    /// The band's escalation, where the refusal is one.
    #[must_use]
    pub const fn escalation(&self) -> Option<&Indeterminate> {
        match self {
            Self::Band(source) => Some(source),
            Self::Size(_) => None,
        }
    }
}

impl core::fmt::Display for NotARingTorus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unbounded(refusal) => write!(f, "a torus's radius is no size: {refusal}"),
            Self::NotARing(NotARing::Tube { verdict, .. }) => {
                write!(f, "a torus's tube is {}", not_positive(verdict))
            }
            Self::NotARing(NotARing::Ring { verdict, .. }) => write!(
                f,
                "a torus's major radius less its tube is {}: not a ring",
                not_positive(verdict)
            ),
        }
    }
}

impl core::error::Error for NotARingTorus {}

/// A verdict that is not `Positive`, in words.
fn not_positive(verdict: &Result<Decided, Indeterminate>) -> String {
    match verdict {
        Err(diag) => format!("not decided positive: {diag}"),
        Ok(Decided {
            sign: Sign::Zero, ..
        }) => "decided zero against the tolerance".into(),
        Ok(_) => "decided negative against the tolerance".into(),
    }
}

/// A half of the convention, `margin > 0` as a length on `band` under
/// `site`, logged once.
fn half<T: Decide>(
    site: &'static str,
    margin: T,
    band: Band,
) -> Result<(), (&'static str, Result<Decided, Indeterminate>)> {
    match geom_core::k_stats::decide_reported(site, Margin::of(margin), band) {
        Ok(Decided {
            sign: Sign::Positive,
            ..
        }) => Ok(()),
        verdict => Err((site, verdict)),
    }
}

impl<T: Decide> RingTorus<T> {
    /// **The mint's decision**: the tube `minor > 0` under `tube`'s row,
    /// then the ring `major − minor > 0` under the convention's
    /// ([`RING_ROW`]), each on `band` and logged once.
    fn decided(major: T, minor: T, tube: RadiusSite, band: Band) -> Result<(), NotARing> {
        Self::halves_decided(minor, major - minor, tube, band)
    }

    /// The two halves, the tube `tube_margin` under `tube`'s row and
    /// then the ring half `ring_margin` under [`RING_ROW`], each on
    /// `band` and logged once.
    fn halves_decided(
        tube_margin: T,
        ring_margin: T,
        tube: RadiusSite,
        band: Band,
    ) -> Result<(), NotARing> {
        half(tube.row(), tube_margin, band)
            .map_err(|(site, verdict)| NotARing::Tube { site, verdict })?;
        half(RING_ROW, ring_margin, band)
            .map_err(|(site, verdict)| NotARing::Ring { site, verdict })
    }

    /// **The one mint**: radii `(major, minor)` decided a ring on `band`,
    /// the run's, the tube under the producer's row `tube`, and then two
    /// sizes ([`Size::of`], told in `role`). A sign decision reads `+∞`
    /// as positive, so the size mint is where an unbounded radius
    /// refuses.
    ///
    /// # Errors
    ///
    /// [`NotARingTorus::NotARing`] naming the first half that does not
    /// read `Positive`; [`NotARingTorus::Unbounded`] where a ring decided
    /// has a radius that is no finite length.
    pub fn of(
        major: T,
        minor: T,
        role: SizeRole,
        tube: RadiusSite,
        band: Band,
    ) -> Result<Self, NotARingTorus> {
        Self::decided(major, minor, tube, band).map_err(NotARingTorus::NotARing)?;
        let size = |x| Size::of(x, role).map_err(NotARingTorus::Unbounded);
        Ok(Self {
            major: size(major)?,
            minor: size(minor)?,
        })
    }

    /// **The mint at sizes already minted**: `(major, minor)` decided a
    /// ring on `band`, the tube under `tube`'s row.
    ///
    /// # Errors
    ///
    /// [`NotARing`] naming the first half that does not read `Positive`.
    pub fn of_sizes(
        major: Size<T>,
        minor: Size<T>,
        tube: RadiusSite,
        band: Band,
    ) -> Result<Self, NotARing> {
        Self::decided(major.get(), minor.get(), tube, band).map(|()| Self { major, minor })
    }

    /// **The mint at its two halves**, for a producer that holds the ring
    /// half `R − r` as a size of its own (a blend corner's, which is its
    /// tube again): the tube under `tube`'s row and the ring half under
    /// the convention's, each decided as it is held, nothing subtracted,
    /// and then `R = tube + ring_half` minted computed.
    ///
    /// # Errors
    ///
    /// [`NotARingTorus::NotARing`] naming the first half that does not
    /// read `Positive`; [`NotARingTorus::Unbounded`] where the sum is no
    /// finite length.
    pub fn of_halves(
        tube: Size<T>,
        ring_half: Size<T>,
        tube_row: RadiusSite,
        band: Band,
    ) -> Result<Self, NotARingTorus> {
        Self::halves_decided(tube.get(), ring_half.get(), tube_row, band)
            .map_err(NotARingTorus::NotARing)?;
        let major = Size::of(tube.get() + ring_half.get(), SizeRole::Computed)
            .map_err(NotARingTorus::Unbounded)?;
        Ok(Self { major, minor: tube })
    }

    /// **The mint at numbers the kernel derived**, the tube under the
    /// convention's own row ([`RadiusMint::TorusTube`]).
    ///
    /// # Errors
    ///
    /// As [`RingTorus::of`].
    pub fn new(major: T, minor: T, band: Band) -> Result<Self, NotARingTorus> {
        Self::of(
            major,
            minor,
            SizeRole::Computed,
            RadiusMint::TorusTube.site(),
            band,
        )
    }

    /// **The mint at the caller's or the file's own numbers**, the tube
    /// under the convention's own row ([`RadiusMint::TorusTube`]).
    ///
    /// # Errors
    ///
    /// As [`RingTorus::of`].
    pub fn given(major: T, minor: T, band: Band) -> Result<Self, NotARingTorus> {
        Self::of(
            major,
            minor,
            SizeRole::Given,
            RadiusMint::TorusTube.site(),
            band,
        )
    }

    /// **A fixture's ring**: sizes the run's linear band reads a ring,
    /// as the mint decides it. A fixture is no kernel decision, so its
    /// reading is taken outside the recorder and the verdict log, and a
    /// row that counts a door's decisions counts the kernel's.
    ///
    /// # Panics
    ///
    /// Where a radius is no size, the band does not read the tube or
    /// the ring positive, or the run's tolerance has no band.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    #[allow(clippy::panic)]
    pub fn fixture(major: T, minor: T, tol: geom_core::Tol) -> Self {
        let band = match Band::linear(tol) {
            Ok(band) => band,
            Err(e) => panic!("the run's tolerance has no linear band: {e:?}"),
        };
        let size = |x: T| match Size::given(x) {
            Ok(size) => size,
            Err(e) => panic!("a fixture's torus radius is no size: {e}"),
        };
        for (what, margin) in [("tube", minor), ("ring", major - minor)] {
            // NO-DECISION: a fixture states its surface; no reader decides on this reading.
            match margin.sign_within(band) {
                Ok(Decided {
                    sign: Sign::Positive,
                    ..
                }) => {}
                verdict => panic!(
                    "a fixture torus's {what} is not decided positive on the run's band: \
                     {verdict:?}"
                ),
            }
        }
        Self {
            major: size(major),
            minor: size(minor),
        }
    }
}

impl<T: Real> RingTorus<T> {
    /// **A fixture's ring at any scalar**: [`RingTorus::fixture`] at
    /// `f64`, embedded ([`geom_core::lift::Embed`]).
    ///
    /// # Panics
    ///
    /// As [`RingTorus::fixture`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at(major: f64, minor: f64, tol: geom_core::Tol) -> Self {
        RingTorus::<f64>::fixture(major, minor, tol).lifted(&geom_core::lift::Embed)
    }

    /// **The ring of a spine decided regular**: `R = s`, `r` the tube,
    /// read off the token and decided nothing further.
    #[must_use]
    pub fn of_regular_spine(token: SpineRegular<T>) -> Self {
        Self {
            major: token.spine,
            minor: token.tube,
        }
    }

    /// `R`, a size.
    #[must_use]
    pub fn major(self) -> Size<T> {
        self.major
    }

    /// `r`, a size.
    #[must_use]
    pub fn minor(self) -> Size<T> {
        self.minor
    }

    /// `R`, in meters.
    #[must_use]
    pub fn major_radius(self) -> T {
        self.major.get()
    }

    /// `r`, in meters.
    #[must_use]
    pub fn minor_radius(self) -> T {
        self.minor.get()
    }

    /// **This ring at another scalar**, through a sealed lift, which
    /// keeps each radius the same number, so the decided ring holds of
    /// the lifted radii ([`Lift`]).
    #[must_use]
    pub fn lifted<U: Real>(self, lift: &impl Lift<T, U>) -> RingTorus<U> {
        RingTorus {
            major: self.major.lifted(lift),
            minor: self.minor.lifted(lift),
        }
    }

    /// **This ring at another scalar, where the lift has an image for
    /// both radii** ([`TryLift`]), which are the same numbers: `None`
    /// where it has none.
    #[must_use]
    pub fn try_lifted<U: Real>(self, lift: &impl TryLift<T, U>) -> Option<RingTorus<U>> {
        Some(RingTorus {
            major: self.major.try_lifted(lift)?,
            minor: self.minor.try_lifted(lift)?,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{NotARing, NotARingTorus, RingRefusal, RingTorus};
    use crate::rows::{RING_ROW, RadiusMint};
    use geom_core::k_stats::Bracket;
    use geom_core::lift::{Certified, CertifiedPoint, Embed, Stated};
    use geom_core::{Band, Bounds, Dual64, Indeterminate, Interval, Real, Sign, SizeRefusal, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the run's band")
    }

    /// Which half refused, under which row, and its verdict's sign.
    fn refused<T: Real>(
        got: Result<RingTorus<T>, NotARingTorus>,
    ) -> (&'static str, &'static str, Result<Sign, Indeterminate>) {
        match got {
            Err(NotARingTorus::NotARing(NotARing::Tube { site, verdict })) => {
                ("tube", site, verdict.map(|d| d.sign))
            }
            Err(NotARingTorus::NotARing(NotARing::Ring { site, verdict })) => {
                ("ring", site, verdict.map(|d| d.sign))
            }
            got => panic!("refused by a half of the convention: {got:?}"),
        }
    }

    /// **The mint's table at `f64`**: each pair of numbers that is no
    /// ring refuses at the half it fails, under that half's row, decided
    /// or undecided as it is, and a ring past the band is held bit for
    /// bit.
    ///
    /// - a negative or zero tube refuses at the tube, decided;
    /// - `r = −R` refuses at the tube, though `R − r = 2R` reads
    ///   positive: the tube is decided first;
    /// - a tube in the band refuses at the tube undecided;
    /// - a horn (`R = r`) and a spindle (`R < r`) refuse at the ring,
    ///   decided zero and negative; a ring in the band, undecided;
    /// - NaN refuses at the tube, its margin poisoned;
    /// - `R = ∞` reads the ring positive and is no size, told in its
    ///   role.
    ///
    /// Mutants: the ring decided before the tube (`r = −R` refuses at the
    /// ring, or mints); the `Positive` arm widened to every verdict but
    /// `Negative` (the horn and the zero tube mint); the ring half read
    /// on `R + r` (the spindle mints).
    #[test]
    fn the_mint_refuses_what_no_ring_is() {
        let b = band();
        let tube = RadiusMint::TorusTube.site().row();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let read = |major: f64, minor: f64| refused(RingTorus::given(major, minor, b));
        assert_eq!(read(2.0, -0.5), ("tube", tube, Ok(Sign::Negative)));
        assert_eq!(read(2.0, 0.0), ("tube", tube, Ok(Sign::Zero)));
        assert_eq!(
            read(2.0, -2.0),
            ("tube", tube, Ok(Sign::Negative)),
            "r = −R: the tube is decided before the ring"
        );
        let (half, row, verdict) = read(2.0, mid);
        assert_eq!((half, row), ("tube", tube), "a tube in the band");
        assert_eq!(verdict.expect_err("undecided").predicate, Some(tube));
        assert_eq!(read(0.5, 0.5), ("ring", RING_ROW, Ok(Sign::Zero)), "a horn");
        assert_eq!(
            read(0.5, 0.75),
            ("ring", RING_ROW, Ok(Sign::Negative)),
            "a spindle"
        );
        let (half, row, verdict) = read(0.5 + mid, 0.5);
        assert_eq!((half, row), ("ring", RING_ROW), "a ring in the band");
        assert_eq!(verdict.expect_err("undecided").predicate, Some(RING_ROW));
        let (half, _, verdict) = read(2.0, f64::NAN);
        assert_eq!(half, "tube", "NaN");
        assert!(verdict.expect_err("NaN is undecided").margin.is_invalid());
        for (given, mint) in [
            (
                true,
                RingTorus::given as fn(f64, f64, Band) -> Result<RingTorus<f64>, NotARingTorus>,
            ),
            (false, RingTorus::new),
        ] {
            let Err(NotARingTorus::Unbounded(SizeRefusal::Unbounded { size })) =
                mint(f64::INFINITY, 0.5, b)
            else {
                panic!("R = ∞ decides a ring and is no size");
            };
            assert_eq!(size.as_given().is_some(), given, "told in its role");
        }
        for (major, minor) in [(2.0, 0.5), (0.5 + 2.0 * b.escalate(), 0.5), (1.0, 0.25)] {
            let ring = RingTorus::given(major, minor, b).expect("a ring past the band");
            assert_eq!(ring.major_radius().to_bits(), major.to_bits());
            assert_eq!(ring.minor_radius().to_bits(), minor.to_bits());
            assert_eq!(ring.major().get().to_bits(), major.to_bits());
            assert_eq!(ring.minor().get().to_bits(), minor.to_bits());
        }
    }

    /// **The mint reads an enclosure whole**: radii wholly past the band
    /// are a ring; a tube that straddles zero is no tube, and a ring half
    /// that straddles zero no ring.
    #[test]
    fn the_mint_reads_an_enclosure_whole() {
        let b = band();
        let iv = Interval::from_bounds;
        let held = RingTorus::new(iv(1.75, 2.0), iv(0.5, 0.75), b).expect("past the band");
        assert_eq!(
            (held.major_radius().lo(), held.minor_radius().hi()),
            (1.75, 0.75)
        );
        let (half, _, verdict) = refused(RingTorus::new(iv(2.0, 2.0), iv(-0.5, 0.5), b));
        assert!(
            half == "tube" && verdict != Ok(Sign::Positive),
            "{verdict:?}"
        );
        let (half, _, verdict) = refused(RingTorus::new(iv(0.75, 1.25), iv(1.0, 1.0), b));
        assert!(
            half == "ring" && verdict != Ok(Sign::Positive),
            "{verdict:?}"
        );
    }

    /// **Each producer's mint decides twice, once a half, under its own
    /// row then the convention's**; a tube refused decides once; the mint
    /// at sizes decides the same two halves; the fixture and the spine's
    /// token decide nothing the log holds.
    ///
    /// Mutant: the tube decided under `RING_ROW` (or under
    /// `TorusTube` whatever the producer) moves a producer's first row;
    /// the fixture reading through the funnel logs two decisions.
    #[test]
    fn a_mint_is_one_decision_a_half_under_its_producers_row() {
        use strum::VariantArray as _;
        let b = band();
        for producer in RadiusMint::VARIANTS {
            let site = producer.site();
            let log = Bracket::open();
            let minted = RingTorus::of(2.0_f64, 0.5, geom_core::SizeRole::Computed, site, b);
            let tube = RingTorus::of(2.0_f64, -0.5, geom_core::SizeRole::Computed, site, b);
            let recorded = log.finish();
            assert!(minted.is_ok(), "{producer:?}");
            assert!(matches!(
                tube,
                Err(NotARingTorus::NotARing(NotARing::Tube { .. }))
            ));
            let rows: Vec<&str> = recorded.verdicts.iter().map(|v| v.predicate).collect();
            assert_eq!(
                rows,
                [site.row(), RING_ROW, site.row()],
                "{producer:?}: the tube, then the ring; a refused tube alone"
            );
        }
        let (major, minor) = (
            geom_core::Size::new(2.0_f64).unwrap(),
            geom_core::Size::new(0.5_f64).unwrap(),
        );
        let log = Bracket::open();
        let of_sizes = RingTorus::of_sizes(major, minor, RadiusMint::TorusTube.site(), b);
        let spindle = RingTorus::of_sizes(minor, major, RadiusMint::TorusTube.site(), b);
        let recorded = log.finish();
        assert!(of_sizes.is_ok());
        assert!(matches!(spindle, Err(NotARing::Ring { .. })), "{spindle:?}");
        assert_eq!(
            recorded.verdicts.len(),
            4,
            "sizes are decided a half at a time"
        );

        let log = Bracket::open();
        let fixture = RingTorus::fixture(2.0_f64, 0.5, Tol::witness());
        let recorded = log.finish();
        assert_eq!((fixture.major_radius(), fixture.minor_radius()), (2.0, 0.5));
        assert!(
            recorded.verdicts.is_empty() && recorded.escalations.is_empty(),
            "a fixture is no kernel decision: {recorded:?}"
        );
    }

    /// **A mint at its halves decides each as held, nothing subtracted**
    /// ([`RingTorus::of_halves`]): at `Interval`, a tube `r` that is no
    /// point is decided as itself for both halves, where `(r + r) − r`
    /// would widen; the tube under its row, then the ring half under the
    /// convention's, and `R = tube + ring half`. A half the band does not
    /// read refuses at that half, and a sum past the floats is unbounded.
    ///
    /// Mutant: `of_halves` deciding `R − r` from the sum refuses the
    /// wide `r`.
    #[test]
    fn a_mint_at_its_halves_decides_each_as_held() {
        use geom_core::Interval;
        let b = band();
        // `r` past the band, `(r + r) − r = [2lo − hi, 2hi − lo]` reaching
        // below zero.
        let e = b.escalate();
        let r = Interval::from_bounds(1.5 * e, 3.5 * e);
        let size = geom_core::Size::new(r).unwrap();
        let log = Bracket::open();
        let ring = RingTorus::of_halves(size, size, RadiusMint::TorusTube.site(), b)
            .expect("a ring at its halves");
        let recorded = log.finish();
        let rows: Vec<&str> = recorded.verdicts.iter().map(|v| v.predicate).collect();
        assert_eq!(rows, [RadiusMint::TorusTube.site().row(), RING_ROW]);
        assert!(
            RingTorus::of_sizes(
                geom_core::Size::new(r + r).unwrap(),
                size,
                RadiusMint::TorusTube.site(),
                b
            )
            .is_err(),
            "the subtracted half widens past the band"
        );
        let bits = |x: Interval| (x.lo().to_bits(), x.hi().to_bits());
        assert_eq!(
            bits(ring.minor_radius()),
            bits(r),
            "the tube is the size handed in"
        );
        assert_eq!(
            bits(ring.major_radius()),
            bits(r + r),
            "R is the halves' sum"
        );
        let in_band = geom_core::Size::new(b.zero() / 2.0).unwrap();
        let one = geom_core::Size::new(1.0_f64).unwrap();
        assert!(matches!(
            RingTorus::of_halves(in_band, one, RadiusMint::TorusTube.site(), b),
            Err(NotARingTorus::NotARing(NotARing::Tube { .. }))
        ));
        assert!(matches!(
            RingTorus::of_halves(one, in_band, RadiusMint::TorusTube.site(), b),
            Err(NotARingTorus::NotARing(NotARing::Ring { .. }))
        ));
        let huge = geom_core::Size::new(1.5e308_f64).unwrap();
        assert!(matches!(
            RingTorus::of_halves(huge, huge, RadiusMint::TorusTube.site(), b),
            Err(NotARingTorus::Unbounded(_))
        ));
    }

    /// **A refused mint tells whose radii, once, ending in its lever**:
    /// a half in the band is the question the band left open, with the
    /// tolerance its margin offers; a decided half is the gate's
    /// rejection of it; an unbounded radius asks for finite radii.
    #[test]
    fn a_refused_mint_tells_its_torus_and_its_lever() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        for (what, major, minor) in [("tube", 2.0, mid), ("ring", 0.5 + mid, 0.5)] {
            let refusal = RingTorus::given(major, minor, b)
                .expect_err("a half in the band refuses")
                .refusal(b);
            assert!(refusal.escalation().is_some(), "{what}");
            let text = refusal.told("an offset torus");
            assert_eq!(
                test_utils::refusal::recourse_markers(&text),
                1,
                "{what}: {text}"
            );
            assert!(
                test_utils::refusal::subjectless_escalations(&text).is_empty()
                    && test_utils::refusal::stage_prefixes(&text, &[]).is_empty(),
                "{what}: {text}"
            );
            assert!(
                text.starts_with(
                    "whether an offset torus is a ring torus (a positive tube inside a larger \
                     major radius) is undecided: "
                ) && text.contains(
                    "Recourse: make the tube and the gap between the radii clearly larger than \
                     the tolerance"
                ),
                "{what}: {text}"
            );
        }
        let decided = RingTorus::given(0.5, 0.75, b)
            .expect_err("a spindle refuses")
            .refusal(b);
        let RingRefusal::Band(diag) = &decided else {
            panic!("a decided half is the band's rejection: {decided:?}");
        };
        assert_eq!(diag.predicate, Some(RING_ROW));
        let unbounded = RingTorus::given(f64::INFINITY, 0.5, b)
            .expect_err("R = ∞")
            .refusal(b);
        assert!(unbounded.escalation().is_none());
        let text = unbounded.told("a torus");
        assert!(
            text.starts_with("a torus has a radius that is no size: ")
                && text.ends_with("Recourse: supply finite radii"),
            "{text}"
        );
    }

    /// **A ring renders as its two numbers**: a torus's `Debug` holds
    /// `ring: (2.0, 0.5)` and names no wrapper, at `f64` and at
    /// `Interval` alike.
    ///
    /// Mutant: a derived `Debug` (`RingTorus { major: Size(2.0), .. }`).
    #[test]
    fn a_ring_renders_as_its_numbers() {
        let torus = crate::Surface::Torus {
            frame: crate::Frame::new(
                geom_core::Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            ring: RingTorus::fixture(2.0, 0.5, Tol::witness()),
        };
        let text = format!("{torus:?}");
        assert!(text.contains("ring: (2.0, 0.5) }"), "{text}");
        assert!(
            !text.contains("RingTorus") && !text.contains("Size("),
            "{text}"
        );
        let wide = RingTorus::<Interval>::fixture_at(2.0, 0.5, Tol::witness());
        assert_eq!(
            format!("{wide:?}"),
            format!(
                "({:?}, {:?})",
                Interval::from_f64(2.0),
                Interval::from_f64(0.5)
            )
        );
    }

    /// **A sealed lift carries the witness**: the same two numbers at the
    /// other scalar, no decision taken, and a torus's and a spiric's lift
    /// keep their ring. A fallible lift answers where both radii have
    /// one point.
    #[test]
    fn a_lift_carries_the_witness() {
        let ring = RingTorus::fixture(2.5_f64, 0.5, Tol::witness());
        let log = Bracket::open();
        let at_interval: RingTorus<Interval> = ring.lifted(&Embed);
        let at_dual: RingTorus<Dual64> = ring.lifted(&Stated(Dual64::constant));
        let certified: RingTorus<Interval> = ring.lifted(&Certified);
        let back = at_interval.try_lifted(&CertifiedPoint);
        let recorded = log.finish();
        assert!(recorded.verdicts.is_empty(), "a lift decides nothing");
        assert_eq!(
            (
                at_interval.major_radius().lo(),
                at_interval.minor_radius().hi()
            ),
            (2.5, 0.5)
        );
        assert_eq!(at_dual.minor_radius().value, 0.5);
        assert_eq!(certified.major_radius().hi(), 2.5);
        assert_eq!(
            back.map(|r| (r.major_radius(), r.minor_radius())),
            Some((2.5, 0.5))
        );
        let wide = RingTorus::new(
            Interval::from_bounds(2.0, 3.0),
            Interval::from_f64(0.5),
            band(),
        )
        .unwrap();
        assert!(wide.try_lifted(&CertifiedPoint).is_none(), "no one point");

        let frame = crate::Frame::new(
            geom_core::Point3::new(1.0, 2.0, 3.0),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        );
        let torus = crate::Surface::Torus { frame, ring };
        let crate::Surface::<Interval>::Torus { ring: lifted, .. } = torus.map_scalar(Embed) else {
            panic!("a torus lifts to a torus");
        };
        assert_eq!(lifted.major_radius().lo().to_bits(), 2.5_f64.to_bits());
        let spiric = crate::Curve3::spiric(
            geom_core::Point3::origin(),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
            ring,
            0.5,
            band(),
        )
        .expect("a two-oval cut");
        let crate::Curve3::<Interval>::Spiric { ring: lifted, .. } = spiric.map_scalar(Embed)
        else {
            panic!("a spiric lifts to a spiric");
        };
        assert_eq!(lifted.minor_radius().hi().to_bits(), 0.5_f64.to_bits());
        assert_eq!(
            spiric.spiric_torus().map(RingTorus::major_radius),
            Some(2.5)
        );
    }
}
