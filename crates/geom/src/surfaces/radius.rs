//! **A cylinder's or a sphere's radius, as its surface holds it**
//! (DESIGN `[sizes]`): a [`Size`] decided positive on the run's band
//! where the surface comes to exist.
//!
//! [`Radius::of`] is the one decision, under the producer's row
//! ([`RadiusMint`]). A
//! reader of a cylinder or a sphere holds it by holding the surface and
//! decides nothing further about the radius's sign; a re-frame or a
//! scalar lift ([`Radius::lifted`]) carries it, and a surface whose
//! radius is a new number (an offset, a scaling) mints its own.
//!
//! A witness is minted only by the decision:
//!
//! ```compile_fail,E0423
//! let size = geom_core::Size::new(2.0_f64).unwrap();
//! let _ = geom::Radius(size);
//! ```

use geom_core::lift::{Lift, TryLift};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, Real, Sign, Size, SizeRefusal, SizeRole,
};

use crate::rows::{RadiusMint, RadiusSite};

/// **A radius decided positive on a band** (the module docs). The field
/// is private; [`Radius::of`] mints it.
#[derive(Clone, Copy, Debug)]
pub struct Radius<T>(Size<T>);

/// **A number that is not a surface's radius**.
#[derive(Clone, Debug, PartialEq)]
pub enum NotARadius {
    /// The band did not decide it positive.
    NotPositive(RadiusNotPositive),
    /// Decided positive, and no size: it is not a finite length.
    Unbounded(SizeRefusal),
}

/// **A radius the band did not decide positive**: the row it was
/// decided under and its verdict, decided zero or negative, or left
/// undecided (in the band, or not a number).
#[derive(Clone, Debug, PartialEq)]
pub struct RadiusNotPositive {
    /// The row it was decided under.
    pub site: &'static str,
    /// Its verdict.
    pub verdict: Result<Decided, Indeterminate>,
}

impl RadiusNotPositive {
    /// The refusal as the collapsed-arm gate states it
    /// ([`geom_core::k_stats::gate_rejection`]): an undecided radius's
    /// own escalation, or a decided one's rejection under its row.
    #[must_use]
    pub fn escalation(self, band: Band) -> Indeterminate {
        match self.verdict {
            Err(diag) => diag,
            Ok(decided) => geom_core::k_stats::gate_rejection(
                self.site,
                decided,
                band,
                geom_core::SizedPass::Positive,
            ),
        }
    }
}

impl core::fmt::Display for NotARadius {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unbounded(refusal) => write!(f, "a radius is no size: {refusal}"),
            Self::NotPositive(RadiusNotPositive {
                verdict: Err(diag), ..
            }) => write!(f, "a radius is not decided positive: {diag}"),
            Self::NotPositive(RadiusNotPositive {
                verdict: Ok(decided),
                ..
            }) => write!(
                f,
                "a radius is decided {} against the tolerance, not positive",
                if decided.sign == Sign::Zero {
                    "zero"
                } else {
                    "negative"
                }
            ),
        }
    }
}

impl core::error::Error for NotARadius {}

impl<T: Decide> Radius<T> {
    /// **The one mint**: `radius` decided positive on `band`, the run's,
    /// under the producer's row `site`, and then a size
    /// ([`Size::of`], told in `role`). A sign decision reads `+∞` as
    /// positive, so the size mint is where an unbounded radius refuses.
    ///
    /// # Errors
    ///
    /// [`NotARadius::NotPositive`] with the verdict where it is anything
    /// but `Positive`; [`NotARadius::Unbounded`] where a radius decided
    /// positive is no finite length.
    pub fn of(radius: T, role: SizeRole, site: RadiusSite, band: Band) -> Result<Self, NotARadius> {
        let site = site.row();
        let verdict = geom_core::k_stats::decide_reported(site, Margin::of(radius), band);
        match verdict {
            Ok(Decided {
                sign: Sign::Positive,
                ..
            }) => Size::of(radius, role)
                .map(Self)
                .map_err(NotARadius::Unbounded),
            verdict => Err(NotARadius::NotPositive(RadiusNotPositive { site, verdict })),
        }
    }

    /// **The mint at a number the kernel derived**, under the
    /// convention's own row ([`RadiusMint::Convention`]).
    ///
    /// # Errors
    ///
    /// As [`Radius::of`].
    pub fn new(radius: T, band: Band) -> Result<Self, NotARadius> {
        Self::of(
            radius,
            SizeRole::Computed,
            RadiusMint::Convention.site(),
            band,
        )
    }

    /// **The mint at the caller's or the file's own number**, under the
    /// convention's own row ([`RadiusMint::Convention`]).
    ///
    /// # Errors
    ///
    /// As [`Radius::of`].
    pub fn given(radius: T, band: Band) -> Result<Self, NotARadius> {
        Self::of(radius, SizeRole::Given, RadiusMint::Convention.site(), band)
    }

    /// **A fixture's radius**, minted on the run's linear band.
    ///
    /// # Panics
    ///
    /// Where the mint refuses `radius`, or the run's tolerance has no
    /// band.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    #[allow(clippy::panic)]
    pub fn fixture(radius: T) -> Self {
        let band = match Band::linear(geom_core::Tol::witness()) {
            Ok(band) => band,
            Err(e) => panic!("the run's tolerance has no linear band: {e:?}"),
        };
        match Self::given(radius, band) {
            Ok(radius) => radius,
            Err(e) => panic!("a fixture's radius is refused: {e}"),
        }
    }
}

impl<T: Real> Radius<T> {
    /// **A fixture's radius at any scalar**: [`Radius::fixture`] at
    /// `f64`, embedded ([`geom_core::lift::Embed`]).
    ///
    /// # Panics
    ///
    /// As [`Radius::fixture`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at(radius: f64) -> Self {
        Radius::<f64>::fixture(radius).lifted(&geom_core::lift::Embed)
    }

    /// The radius, a size.
    #[must_use]
    pub fn size(self) -> Size<T> {
        self.0
    }

    /// The radius, in meters.
    #[must_use]
    pub fn get(self) -> T {
        self.0.get()
    }

    /// **This radius at another scalar**, through a sealed lift, which
    /// keeps a size a size and a decided sign decided ([`Lift`]).
    #[must_use]
    pub fn lifted<U: Real>(self, lift: &impl Lift<T, U>) -> Radius<U> {
        Radius(self.0.lifted(lift))
    }

    /// **This radius at another scalar, where the lift has an image for
    /// it** ([`TryLift`]), which is the same number: `None` where it has
    /// none.
    #[must_use]
    pub fn try_lifted<U: Real>(self, lift: &impl TryLift<T, U>) -> Option<Radius<U>> {
        self.0.try_lifted(lift).map(Radius)
    }
}
