//! **A cylinder's or a sphere's radius, as its surface holds it**
//! (DESIGN `[sizes]`): a [`Size`] decided positive on the run's band
//! where the surface comes to exist.
//!
//! [`Radius::of`] is the one decision, under [`RADIUS_POSITIVE`]. A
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

use geom_core::lift::Lift;
use geom_core::{Band, Decide, Decided, Indeterminate, Margin, Real, Sign, Size, SizeRefusal};

use crate::rows::RADIUS_POSITIVE;

/// **A radius decided positive on a band** (the module docs). The field
/// is private; [`Radius::of`] mints it.
#[derive(Clone, Copy, Debug)]
pub struct Radius<T>(Size<T>);

/// **A number that is not a surface's radius**.
#[derive(Clone, Debug, PartialEq)]
pub enum NotARadius {
    /// No size at all: zero or negative at every point, not a number,
    /// or unbounded.
    Size(SizeRefusal),
    /// A size the band does not decide positive.
    Band(RadiusInBand),
}

/// **A size the band did not decide positive**: the verdict of
/// [`RADIUS_POSITIVE`] on it, decided zero (within the band's zero) or
/// left undecided.
#[derive(Clone, Debug, PartialEq)]
pub struct RadiusInBand {
    /// The verdict.
    pub verdict: Result<Decided, Indeterminate>,
}

impl RadiusInBand {
    /// The refusal as the collapsed-arm gate states it
    /// ([`geom_core::k_stats::gate_rejection`]): an undecided radius's
    /// own escalation, or a decided one's rejection under
    /// [`RADIUS_POSITIVE`].
    #[must_use]
    pub fn escalation(self, band: Band) -> Indeterminate {
        match self.verdict {
            Err(diag) => diag,
            Ok(decided) => geom_core::k_stats::gate_rejection(
                RADIUS_POSITIVE,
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
            Self::Size(refusal) => write!(f, "a radius is no size: {refusal}"),
            Self::Band(RadiusInBand { verdict: Err(diag) }) => {
                write!(f, "a radius is not decided positive: {diag}")
            }
            Self::Band(RadiusInBand { verdict: Ok(_) }) => {
                f.write_str("a radius is within the tolerance of zero")
            }
        }
    }
}

impl core::error::Error for NotARadius {}

impl<T: Decide> Radius<T> {
    /// **The one mint**: `size` decided positive on `band`, the run's.
    ///
    /// # Errors
    ///
    /// [`RadiusInBand`] with the verdict where it is anything but
    /// `Positive`.
    pub fn of(size: Size<T>, band: Band) -> Result<Self, RadiusInBand> {
        let verdict =
            geom_core::k_stats::decide_reported(RADIUS_POSITIVE, Margin::of(size.get()), band);
        match verdict {
            Ok(Decided {
                sign: Sign::Positive,
                ..
            }) => Ok(Self(size)),
            verdict => Err(RadiusInBand { verdict }),
        }
    }

    /// **The mint at a number the kernel derived**: `radius` as a size
    /// ([`Size::new`]), then [`Radius::of`].
    ///
    /// # Errors
    ///
    /// [`NotARadius::Size`] where `radius` is no size, and
    /// [`NotARadius::Band`] where the band does not decide it positive.
    pub fn new(radius: T, band: Band) -> Result<Self, NotARadius> {
        Self::of(Size::new(radius).map_err(NotARadius::Size)?, band).map_err(NotARadius::Band)
    }

    /// **The mint at the caller's or the file's own number**: `radius`
    /// as a size ([`Size::given`]), then [`Radius::of`].
    ///
    /// # Errors
    ///
    /// As [`Radius::new`].
    pub fn given(radius: T, band: Band) -> Result<Self, NotARadius> {
        Self::of(Size::given(radius).map_err(NotARadius::Size)?, band).map_err(NotARadius::Band)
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
}
