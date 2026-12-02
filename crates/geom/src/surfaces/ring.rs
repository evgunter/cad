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
//! let _ = crate::RingTorus { major: s, minor: s };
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
        half(tube.row(), minor, band)
            .map_err(|(site, verdict)| NotARing::Tube { site, verdict })?;
        half(RING_ROW, major - minor, band)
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
