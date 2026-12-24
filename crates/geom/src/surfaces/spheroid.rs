//! **A spheroid's radii, as its surface holds them** (DESIGN `[sizes]`):
//! the equatorial radius `a > 0` and the polar radius `c > 0` decided a
//! spheroid's, `a ≠ c`, on the run's band where the spheroid comes to
//! exist, each held as a [`Size`].
//!
//! [`SpheroidRadii::of`] is the one decision ([`SpheroidRadii::new`] and
//! [`SpheroidRadii::given`] name its role): each radius, then their
//! difference ([`SpheroidEnd`]). A spheroid within the band of a sphere
//! is unrepresentable, so a sphere stays its own kind. A reader of a
//! [`Surface::Spheroid`](crate::Surface::Spheroid) holds the radii by
//! holding the carrier and decides nothing further about them; a
//! re-frame or a scalar lift ([`SpheroidRadii::lifted`]) carries them.
//!
//! They are minted only by the decision:
//!
//! ```compile_fail,E0451
//! let s = geom_core::Size::new(1.0_f64).unwrap();
//! let _ = geom::SpheroidRadii { equatorial: s, polar: s };
//! ```

use geom_core::decision::Escalation;
use geom_core::lift::{Lift, TryLift};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, Real, Sign, Size, SizeRefusal, SizeRole,
};

/// **A spheroid's two radii, decided** (the module docs). The fields are
/// private; [`SpheroidRadii::of`] mints them.
#[derive(Clone, Copy)]
pub struct SpheroidRadii<T> {
    /// `a`, off the axis.
    equatorial: Size<T>,
    /// `c`, along it.
    polar: Size<T>,
}

/// The radii render as their two numbers, `(a, c)`, and no wrapper's
/// name, so a reading of a surface by its `Debug` (a digest, a memo key,
/// a refusal's payload) reads the datums.
impl<T: Real> core::fmt::Debug for SpheroidRadii<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("")
            .field(&self.equatorial_radius())
            .field(&self.polar_radius())
            .finish()
    }
}

geom_core::decisions! {
    /// A half of [`Surface::Spheroid`](crate::Surface::Spheroid)'s
    /// convention `a > 0`, `c > 0`, `a ≠ c`, in the order
    /// [`SpheroidRadii::of`] decides them, each a decision of its own.
    pub enum SpheroidEnd {
        /// `a > 0`.
        Equatorial,
        /// `c > 0`.
        Polar,
        /// `a ≠ c`: at `a = c` the surface is a sphere, its own kind.
        Sphere,
    }
}

impl SpheroidEnd {
    /// What the half decides, as a clause.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::Equatorial => "whether a spheroid's equatorial radius is positive",
            Self::Polar => "whether a spheroid's polar radius is positive",
            Self::Sphere => "whether a spheroid's equatorial and polar radii differ",
        }
    }

    /// The half's margin, a length on the radii `(a, c)`: `a`, `c`,
    /// `a − c`.
    fn margin<T: Real>(self, equatorial: T, polar: T) -> T {
        match self {
            Self::Equatorial => equatorial,
            Self::Polar => polar,
            Self::Sphere => equatorial - polar,
        }
    }

    /// Whether `sign`, decided for the margin, is one the convention asks.
    const fn passes(self, sign: Sign) -> bool {
        match self {
            Self::Equatorial | Self::Polar => matches!(sign, Sign::Positive),
            Self::Sphere => matches!(sign, Sign::Positive | Sign::Negative),
        }
    }
}

/// A spheroid's radii outside its convention: the half missed, and its
/// margin's verdict, decided with a sign that refuses, or undecided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpheroidMiss {
    /// The half of the convention missed.
    pub end: SpheroidEnd,
    /// The half's margin, decided or not.
    pub verdict: Result<Decided, Indeterminate>,
}

/// **Numbers that are no spheroid's radii**: a half of the convention the
/// band did not decide ([`SpheroidMiss`]), or radii decided a spheroid's
/// of which one is no finite length.
#[derive(Clone, Debug, PartialEq)]
pub enum NotASpheroid {
    /// The band did not decide the convention.
    Miss(SpheroidMiss),
    /// Decided a spheroid's, and a radius is no size (`a = ∞` with `c`
    /// finite reads every half as the convention asks).
    Unbounded(SizeRefusal),
}

impl core::fmt::Display for SpheroidMiss {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let reading = match &self.verdict {
            Err(diag) => format!("left undecided: {diag}"),
            Ok(Decided { sign, .. }) => format!(
                "decided {} against the tolerance",
                match sign {
                    Sign::Positive => "positive",
                    Sign::Zero => "zero",
                    Sign::Negative => "negative",
                }
            ),
        };
        write!(f, "{}: {reading}", self.end.subject())
    }
}

impl core::fmt::Display for NotASpheroid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unbounded(refusal) => write!(f, "a spheroid's radius is no size: {refusal}"),
            Self::Miss(miss) => write!(f, "{miss}"),
        }
    }
}

impl core::error::Error for NotASpheroid {}

impl<T: Decide> SpheroidRadii<T> {
    /// **The one mint**: radii `(a, c)`, equatorial then polar, decided a
    /// spheroid's on `band`, the run's, each half once in order, and then
    /// two sizes ([`Size::of`], told in `role`). A sign decision reads an
    /// infinite radius as positive, so the size mint is where it refuses.
    ///
    /// # Errors
    ///
    /// [`NotASpheroid::Miss`] naming the first half the band does not
    /// decide as the convention asks; [`NotASpheroid::Unbounded`] where
    /// radii decided a spheroid's hold one that is no finite length.
    pub fn of(equatorial: T, polar: T, role: SizeRole, band: Band) -> Result<Self, NotASpheroid> {
        for &end in SpheroidEnd::ALL {
            let margin = Margin::of(end.margin(equatorial, polar));
            let verdict = geom_core::k_stats::decide_reported(end, margin, band);
            if !matches!(&verdict, Ok(d) if end.passes(d.sign)) {
                return Err(NotASpheroid::Miss(SpheroidMiss {
                    end,
                    verdict: verdict.map_err(Escalation::erased),
                }));
            }
        }
        let size = |x| Size::of(x, role).map_err(NotASpheroid::Unbounded);
        Ok(Self {
            equatorial: size(equatorial)?,
            polar: size(polar)?,
        })
    }

    /// **The mint at numbers the kernel derived**.
    ///
    /// # Errors
    ///
    /// As [`SpheroidRadii::of`].
    pub fn new(equatorial: T, polar: T, band: Band) -> Result<Self, NotASpheroid> {
        Self::of(equatorial, polar, SizeRole::Computed, band)
    }

    /// **The mint at the caller's or the file's own numbers**.
    ///
    /// # Errors
    ///
    /// As [`SpheroidRadii::of`].
    pub fn given(equatorial: T, polar: T, band: Band) -> Result<Self, NotASpheroid> {
        Self::of(equatorial, polar, SizeRole::Given, band)
    }

    /// **A fixture's radii**: numbers the run's linear band reads a
    /// spheroid's, as the mint decides them. A fixture is no kernel
    /// decision, so its reading is taken outside the recorder and the
    /// verdict log.
    ///
    /// # Panics
    ///
    /// Where a radius is no size, the band does not read the convention,
    /// or the run's tolerance has no band.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    #[allow(clippy::panic)]
    pub fn fixture(equatorial: T, polar: T, tol: geom_core::Tol) -> Self {
        let band = match Band::linear(tol) {
            Ok(band) => band,
            Err(e) => panic!("the run's tolerance has no linear band: {e:?}"),
        };
        for &end in SpheroidEnd::ALL {
            // NO-DECISION: a fixture states its surface; no reader decides on this reading.
            match end.margin(equatorial, polar).sign_within(band) {
                Ok(d) if end.passes(d.sign) => {}
                verdict => panic!(
                    "a fixture spheroid's radii ({equatorial:?}, {polar:?}) miss {}: {verdict:?}",
                    end.subject()
                ),
            }
        }
        let size = |x: T| match Size::given(x) {
            Ok(size) => size,
            Err(e) => panic!("a fixture spheroid's radius is no size: {e}"),
        };
        Self {
            equatorial: size(equatorial),
            polar: size(polar),
        }
    }
}

impl<T: Real> SpheroidRadii<T> {
    /// **A fixture's radii at any scalar**: [`SpheroidRadii::fixture`] at
    /// `f64`, embedded ([`geom_core::lift::Embed`]).
    ///
    /// # Panics
    ///
    /// As [`SpheroidRadii::fixture`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at(equatorial: f64, polar: f64, tol: geom_core::Tol) -> Self {
        SpheroidRadii::<f64>::fixture(equatorial, polar, tol).lifted(&geom_core::lift::Embed)
    }

    /// `a`, a size.
    #[must_use]
    pub fn equatorial(self) -> Size<T> {
        self.equatorial
    }

    /// `c`, a size.
    #[must_use]
    pub fn polar(self) -> Size<T> {
        self.polar
    }

    /// `a`, in meters.
    #[must_use]
    pub fn equatorial_radius(self) -> T {
        self.equatorial.get()
    }

    /// `c`, in meters.
    #[must_use]
    pub fn polar_radius(self) -> T {
        self.polar.get()
    }

    /// **These radii at another scalar**, through a sealed lift, which
    /// keeps each radius the same number, so the decided convention holds
    /// of the lifted radii ([`Lift`]).
    #[must_use]
    pub fn lifted<U: Real>(self, lift: &impl Lift<T, U>) -> SpheroidRadii<U> {
        SpheroidRadii {
            equatorial: self.equatorial.lifted(lift),
            polar: self.polar.lifted(lift),
        }
    }

    /// **These radii at another scalar, where the lift has an image for
    /// both** ([`TryLift`]): `None` where it has none. The decision holds
    /// of the images where the lift answers with the very numbers it read,
    /// as [`geom_core::lift::CertifiedPoint`] does.
    #[must_use]
    pub fn try_lifted<U: Real>(self, lift: &impl TryLift<T, U>) -> Option<SpheroidRadii<U>> {
        Some(SpheroidRadii {
            equatorial: self.equatorial.try_lifted(lift)?,
            polar: self.polar.try_lifted(lift)?,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{NotASpheroid, SpheroidEnd, SpheroidMiss, SpheroidRadii};
    use geom_core::k_stats::Bracket;
    use geom_core::lift::{CertifiedPoint, Embed};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Interval, Sign, SizeRefusal, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the run's band")
    }

    /// **The mint's table at `f64`, half by half**: numbers that are no
    /// spheroid's refuse at the first half they miss, decided as it is,
    /// and a margin in the band refuses there undecided; an oblate and a
    /// prolate pair, however near the band's far edge, are held bit for
    /// bit.
    ///
    /// Mutants: the difference passing `Zero` (a sphere mints); the
    /// difference passing `Positive` alone (no prolate mints); the polar
    /// half dropped (`c < 0` refuses at no half).
    #[test]
    fn the_mint_refuses_what_no_spheroid_is_half_by_half() {
        use SpheroidEnd::{Equatorial, Polar, Sphere};
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        for (what, a, c, want) in [
            ("a zero", 0.0, 1.0, (Equatorial, Some(Sign::Zero))),
            ("a negative", -2.0, 1.0, (Equatorial, Some(Sign::Negative))),
            ("a in band", mid, 1.0, (Equatorial, None)),
            ("a NaN", f64::NAN, 1.0, (Equatorial, None)),
            ("c zero", 1.0, 0.0, (Polar, Some(Sign::Zero))),
            ("c negative", 1.0, -2.0, (Polar, Some(Sign::Negative))),
            ("c in band", 1.0, mid, (Polar, None)),
            ("a sphere", 1.0, 1.0, (Sphere, Some(Sign::Zero))),
            ("oblate in band", 1.0 + mid, 1.0, (Sphere, None)),
            ("prolate in band", 1.0, 1.0 + mid, (Sphere, None)),
        ] {
            match SpheroidRadii::given(a, c, b) {
                Err(NotASpheroid::Miss(SpheroidMiss { end, verdict })) => {
                    assert_eq!((end, verdict.ok().map(|d| d.sign)), want, "{what}");
                }
                got => panic!("{what}: refused at a half of the convention, got {got:?}"),
            }
        }
        for (a, c) in [(f64::INFINITY, 1.0), (1.0, f64::INFINITY)] {
            assert!(
                matches!(
                    SpheroidRadii::given(a, c, b),
                    Err(NotASpheroid::Unbounded(SizeRefusal::Unbounded { .. }))
                ),
                "({a}, {c}) reads the convention and one is no size"
            );
        }
        for (a, c) in [(2.0, 1.0), (1.0, 2.0), (1.0, 1.0 + 2.0 * b.escalate())] {
            let radii = SpheroidRadii::given(a, c, b).expect("past the band");
            assert_eq!(radii.equatorial_radius().to_bits(), a.to_bits());
            assert_eq!(radii.polar_radius().to_bits(), c.to_bits());
        }
    }

    /// **The mint reads an enclosure whole**: enclosures wholly apart are
    /// a spheroid's; two that overlap are not decided apart.
    #[test]
    fn the_mint_reads_an_enclosure_whole() {
        let iv = Interval::from_bounds;
        let radii = SpheroidRadii::new(iv(1.0, 1.25), iv(2.0, 2.5), band()).expect("apart");
        assert_eq!(radii.polar_radius().hi(), 2.5);
        let got = SpheroidRadii::new(iv(1.0, 1.5), iv(1.25, 2.0), band());
        assert!(
            matches!(
                &got,
                Err(NotASpheroid::Miss(SpheroidMiss {
                    end: SpheroidEnd::Sphere,
                    verdict: Err(_)
                }))
            ),
            "{got:?}"
        );
    }

    /// **The mint decides its three halves in order, each once**, the
    /// fixture none the log holds, and a lift none.
    #[test]
    fn the_mint_decides_its_three_halves_in_order() {
        let log = Bracket::open();
        let radii = SpheroidRadii::new(2.0_f64, 1.0, band()).unwrap();
        let rows: Vec<_> = log.finish().verdicts.iter().map(|v| v.predicate).collect();
        let ends: Vec<_> = SpheroidEnd::ALL.iter().map(|end| end.key()).collect();
        assert_eq!(rows, ends);
        let log = Bracket::open();
        let _ = SpheroidRadii::fixture(2.0_f64, 1.0, Tol::witness());
        let up: SpheroidRadii<Interval> = radii.lifted(&Embed);
        let back: SpheroidRadii<f64> = up.try_lifted(&CertifiedPoint).expect("a point each");
        let recorded = log.finish();
        assert!(recorded.verdicts.is_empty() && recorded.escalations.is_empty());
        assert_eq!((back.equatorial_radius(), back.polar_radius()), (2.0, 1.0));
    }

    /// **A refusal says which half it missed and how**.
    #[test]
    fn a_refusal_names_its_half() {
        let text = SpheroidRadii::given(1.0, 1.0, band())
            .unwrap_err()
            .to_string();
        assert!(
            text.starts_with(SpheroidEnd::Sphere.subject()) && text.contains("decided zero"),
            "{text}"
        );
    }
}
