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

use geom_core::decision::Escalation;
use geom_core::lift::{Lift, TryLift};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, Real, Sign, Size, SizeRefusal, SizeRole,
};

use crate::rows::RadiusMint;

/// **A radius decided positive on a band** (the module docs). The field
/// is private; [`Radius::of`] mints it.
#[derive(Clone, Copy)]
pub struct Radius<T>(Size<T>);

/// A radius renders as its number: the witness is the same value, so a
/// reading of a surface by its `Debug` (a digest, a memo key, a
/// refusal's payload) is the one it was when the field was a bare
/// scalar.
impl<T: Real> core::fmt::Debug for Radius<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.get().fmt(f)
    }
}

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
    pub site: RadiusMint,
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
            )
            .erased(),
        }
    }
}

impl NotARadius {
    /// **The refusal as a producer carries it** ([`RadiusRefusal`]): the
    /// band's escalation ([`RadiusNotPositive::escalation`]), or the
    /// size mint's refusal.
    #[must_use]
    pub fn refusal(self, band: Band) -> RadiusRefusal {
        match self {
            Self::NotPositive(not) => RadiusRefusal::Band(not.escalation(band)),
            Self::Unbounded(refusal) => RadiusRefusal::Size(refusal),
        }
    }
}

/// **Why a producer could not state a cylinder or a sphere**: its radius
/// refused at the witness's mint ([`NotARadius::refusal`]).
#[derive(Clone, Debug, PartialEq)]
pub enum RadiusRefusal {
    /// The run's band did not decide the radius positive: in the band,
    /// not a number, or decided zero or negative.
    Band(Indeterminate),
    /// Decided positive, and no finite length.
    Size(SizeRefusal),
}

impl RadiusRefusal {
    /// **The refusal's sentence about `whose` radius**, ending in its
    /// recourse: an undecided radius as the question the band left open
    /// ([`Indeterminate::undecided`]), with the tolerance that decides
    /// it where the margin gives one.
    #[must_use]
    pub fn told(&self, whose: impl core::fmt::Display) -> String {
        match self {
            Self::Band(source) => source
                .undecided(
                    format_args!("whether {whose} has a positive radius"),
                    source.ending("make the radius clearly larger than the tolerance"),
                )
                .to_string(),
            Self::Size(refusal) => format!(
                "{whose} has a radius that is no size: {refusal}. Recourse: supply a finite \
                 radius"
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
    pub fn of(radius: T, role: SizeRole, site: RadiusMint, band: Band) -> Result<Self, NotARadius> {
        Self::decided_positive(radius, site, band).map_err(NotARadius::NotPositive)?;
        Size::of(radius, role)
            .map(Self)
            .map_err(NotARadius::Unbounded)
    }

    /// The mint's decision: `radius > 0` on `band`, logged once under
    /// `site`.
    fn decided_positive(radius: T, site: RadiusMint, band: Band) -> Result<(), RadiusNotPositive> {
        match geom_core::k_stats::decide_reported(site, Margin::of(radius), band) {
            Ok(Decided {
                sign: Sign::Positive,
                ..
            }) => Ok(()),
            verdict => Err(RadiusNotPositive {
                site,
                verdict: verdict.map_err(Escalation::erased),
            }),
        }
    }

    /// **The mint at a size already minted**: `size` decided positive on
    /// `band` under `site`.
    ///
    /// # Errors
    ///
    /// [`RadiusNotPositive`] with the verdict where it is anything but
    /// `Positive`.
    pub fn of_size(size: Size<T>, site: RadiusMint, band: Band) -> Result<Self, RadiusNotPositive> {
        Self::decided_positive(size.get(), site, band).map(|()| Self(size))
    }

    /// **The mint at a number the kernel derived**, under the
    /// convention's own row ([`RadiusMint::Convention`]).
    ///
    /// # Errors
    ///
    /// As [`Radius::of`].
    pub fn new(radius: T, band: Band) -> Result<Self, NotARadius> {
        Self::of(radius, SizeRole::Computed, RadiusMint::Convention, band)
    }

    /// **The mint at the caller's or the file's own number**, under the
    /// convention's own row ([`RadiusMint::Convention`]).
    ///
    /// # Errors
    ///
    /// As [`Radius::of`].
    pub fn given(radius: T, band: Band) -> Result<Self, NotARadius> {
        Self::of(radius, SizeRole::Given, RadiusMint::Convention, band)
    }

    /// **A fixture's radius**: a size the run's linear band reads
    /// positive, as the mint decides it. A fixture is no kernel
    /// decision, so its reading is taken outside the recorder and the
    /// verdict log, and a row that counts a door's decisions counts the
    /// kernel's.
    ///
    /// # Panics
    ///
    /// Where `radius` is no size or the band does not read it positive,
    /// or the run's tolerance has no band.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped: a fixture states its surface, so the mint's run is no kernel decision"
    )]
    #[allow(clippy::panic)]
    pub fn fixture(radius: T, tol: geom_core::Tol) -> Self {
        let band = match Band::linear(tol) {
            Ok(band) => band,
            Err(e) => panic!("the run's tolerance has no linear band: {e:?}"),
        };
        match geom_core::k_stats::sealed(|| Self::given(radius, band)).dropped_under("F83") {
            Ok(minted) => minted,
            Err(e) => panic!("a fixture's radius: {e}"),
        }
    }
}

impl<T: Real> Radius<T> {
    /// MUTANT.
    pub(crate) fn mutant(r: T) -> Option<Self> {
        Size::new(r).ok().map(Self)
    }

    /// **A fixture's radius at any scalar**: [`Radius::fixture`] at
    /// `f64`, embedded ([`geom_core::lift::Embed`]).
    ///
    /// # Panics
    ///
    /// As [`Radius::fixture`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at(radius: f64, tol: geom_core::Tol) -> Self {
        Radius::<f64>::fixture(radius, tol).lifted(&geom_core::lift::Embed)
    }

    /// A size decided positive as part of another convention, its caller's
    /// ([`crate::SpheroidRadii::least_radius`]).
    pub(crate) fn decided(size: Size<T>) -> Self {
        Self(size)
    }

    /// The radius, a size.
    #[must_use]
    pub fn size(self) -> Size<T> {
        self.0
    }

    /// The greater of two radii, decided positive as each is.
    #[must_use]
    pub fn greater(self, other: Self) -> Self {
        Self(self.0.greater(other.0))
    }

    /// The smaller of two radii, told by the value they read.
    #[must_use]
    pub fn lesser(self, other: Self) -> Self {
        Self(self.0.lesser(other.0))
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
    /// it** ([`TryLift`]), re-read by its mint: `None` where it has
    /// none.
    #[must_use]
    pub fn try_lifted<U: Real>(self, lift: &impl TryLift<T, U>) -> Option<Radius<U>> {
        self.0.try_lifted(lift).map(Radius)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{NotARadius, Radius, RadiusNotPositive};
    use crate::rows::RadiusMint;
    use geom_core::k_stats::Bracket;
    use geom_core::lift::{Certified, CertifiedPoint, Embed, Stated};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Dual64, Interval, Real, Sign, SizeRefusal, SizeRole, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the run's band")
    }

    /// The verdict a refusal as not positive carries, under `row`.
    fn not_positive<T: Real>(
        got: Result<Radius<T>, NotARadius>,
        row: RadiusMint,
    ) -> Result<Sign, geom_core::Indeterminate> {
        match got {
            Err(NotARadius::NotPositive(RadiusNotPositive { site, verdict })) => {
                assert_eq!(site, row);
                verdict.map(|d| d.sign)
            }
            got => panic!("refused as not positive: {got:?}"),
        }
    }

    /// **The mint's table at `f64`**: `−1`, zero, a radius at each end of
    /// the band's open interval, NaN and `∞` refuse, each as what it is,
    /// and a radius past the band is held bit for bit.
    ///
    /// Mutants: the `Positive` arm widened to every verdict but
    /// `Negative` (the zero and both in-band radii mint); the decision
    /// read on twice the radius (the radius under the escalation edge
    /// mints).
    #[test]
    fn the_mint_refuses_what_no_radius_is() {
        let (b, row) = (band(), RadiusMint::Convention);
        let read = |r: f64| not_positive(Radius::given(r, b), row);
        assert_eq!(read(-1.0), Ok(Sign::Negative), "a negative radius");
        assert_eq!(read(0.0), Ok(Sign::Zero), "zero");
        assert_eq!(read(-0.0), Ok(Sign::Zero), "minus zero");
        assert_eq!(read(0.5 * b.zero()), Ok(Sign::Zero), "inside the zero");
        for in_band in [
            b.zero() + 0.1 * (b.escalate() - b.zero()),
            b.zero() + 0.9 * (b.escalate() - b.zero()),
        ] {
            let undecided = read(in_band).expect_err("a radius in the band is undecided");
            assert_eq!(undecided.predicate, row.erased(), "{in_band:e}");
            assert!(!undecided.margin.is_invalid(), "{in_band:e}: {undecided:?}");
        }
        let poisoned = read(f64::NAN).expect_err("NaN is undecided");
        assert!(poisoned.margin.is_invalid(), "{poisoned:?}");
        for (role, mint) in [
            (
                SizeRole::Given,
                Radius::given as fn(f64, Band) -> Result<Radius<f64>, NotARadius>,
            ),
            (SizeRole::Computed, Radius::new),
        ] {
            let Err(NotARadius::Unbounded(SizeRefusal::Unbounded { size })) =
                mint(f64::INFINITY, b)
            else {
                panic!("an infinite radius decides positive and is no size");
            };
            assert_eq!(
                size.as_given().is_some(),
                role == SizeRole::Given,
                "the refusal tells the radius in its role"
            );
        }
        for held in [2.0 * b.escalate(), 0.25, f64::MAX] {
            let radius = Radius::given(held, b).expect("a radius past the band");
            assert_eq!(radius.get().to_bits(), held.to_bits());
            assert_eq!(radius.size().get().to_bits(), held.to_bits());
        }
    }

    /// **The mint's table at `Interval`**: an enclosure wholly past the
    /// band is a radius; one that straddles zero is a size and no
    /// radius; one reaching `∞` decides positive and is no size.
    #[test]
    fn the_mint_reads_an_enclosure_whole() {
        let (b, row) = (band(), RadiusMint::Convention);
        let iv = Interval::from_bounds;
        let held = Radius::new(iv(0.5, 0.75), b).expect("an enclosure past the band");
        assert_eq!((held.get().lo(), held.get().hi()), (0.5, 0.75));
        let straddle = not_positive(Radius::new(iv(-1.0, 1.0), b), row);
        assert!(
            !matches!(straddle, Ok(Sign::Positive)),
            "a straddle is not decided positive: {straddle:?}"
        );
        assert_eq!(
            not_positive(Radius::new(iv(-2.0, -1.0), b), row),
            Ok(Sign::Negative)
        );
        assert!(
            matches!(
                Radius::new(iv(1.0, f64::INFINITY), b),
                Err(NotARadius::Unbounded(SizeRefusal::Unbounded { .. }))
            ),
            "an enclosure reaching infinity is no size"
        );
    }

    /// **Each producer's mint decides once, under its own row**, and the
    /// fixture door decides nothing the log holds.
    ///
    /// Mutant: the fixture door reading through the funnel logs a
    /// decision under `RadiusMint::Convention`.
    #[test]
    fn a_mint_is_one_decision_under_its_producers_row() {
        let b = band();
        for &site in RadiusMint::ALL {
            let log = Bracket::open();
            let minted = Radius::of(0.25_f64, SizeRole::Computed, site, b);
            let refused = Radius::of(-0.25_f64, SizeRole::Computed, site, b);
            let recorded = log.finish();
            assert!(minted.is_ok(), "{site:?}");
            assert_eq!(not_positive(refused, site), Ok(Sign::Negative), "{site:?}");
            let rows: Vec<geom_core::Predicate> =
                recorded.verdicts.iter().map(|v| v.predicate).collect();
            assert_eq!(rows, [site.erased(), site.erased()], "{site:?}");
        }
        let size = geom_core::Size::new(0.25_f64).unwrap();
        let log = Bracket::open();
        let of_size = Radius::of_size(size, RadiusMint::Convention, b);
        let recorded = log.finish();
        assert!(of_size.is_ok());
        assert_eq!(recorded.verdicts.len(), 1, "a size is decided once");

        let log = Bracket::open();
        let fixture = Radius::fixture(0.25_f64, Tol::witness());
        let recorded = log.finish();
        assert_eq!(fixture.get(), 0.25);
        assert!(
            recorded.verdicts.is_empty() && recorded.escalations.is_empty(),
            "a fixture is no kernel decision: {recorded:?}"
        );
    }

    /// **A refused mint tells whose radius, its lever and the tolerance
    /// the radius gives, once**: a radius in the band is the question the
    /// band left open, about the surface the producer names; its recourse
    /// is the radius or the tolerance, the offered tolerance the radius
    /// over K; and it names no stage and offers no declaration, since no
    /// face pair names a surface's own size. (The rendering the section
    /// arms' radius guards gave, at the mint that replaced them.)
    #[test]
    fn a_refused_mint_tells_its_radius_its_lever_and_its_tolerance() {
        // At the least ε only the offered tolerance (its words and value)
        // stands down; the subject, the lever and the shape still run.
        let offers = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "a_refused_mint_tells_its_radius_its_lever_and_its_tolerance",
        );
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let refusal = Radius::given(mid, b)
            .expect_err("a radius in the band refuses")
            .refusal(b);
        let text = refusal.told("a cylinder");
        assert_eq!(test_utils::refusal::recourse_markers(&text), 1, "{text}");
        assert!(
            test_utils::refusal::subjectless_escalations(&text).is_empty()
                && test_utils::refusal::stage_prefixes(&text, &[]).is_empty(),
            "{text}"
        );
        assert!(
            text.starts_with("whether a cylinder has a positive radius is undecided: ")
                && text.contains("Recourse: make the radius clearly larger than the tolerance"),
            "{text}"
        );
        let k = b.k();
        if offers {
            assert!(
                text.contains(
                    "Recourse: make the radius clearly larger than the tolerance, or, if this \
                     size is intended, tighten the tolerance below "
                ) && geom_core::test_support::offered_tolerance(&text).is_some_and(|offered| {
                    geom_core::test_support::is_told_offer_of(offered, mid / k)
                }),
                "{text}"
            );
        } else {
            assert!(!text.contains("tighten the tolerance"), "{text}");
        }
    }

    /// **A radius renders as its number**: a cylinder's `Debug` holds
    /// `radius: 0.5` and names no wrapper, at `f64` and at `Interval`
    /// alike. Every digest, memo key and payload that reads a surface by
    /// its `Debug` stands on this: a derived `Debug` on the witness would
    /// move each of them with no value moving.
    #[test]
    fn a_radius_renders_as_its_number() {
        let frame = crate::Frame::new(
            geom_core::Point3::origin(),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        );
        let cylinder = crate::Surface::Cylinder {
            frame,
            radius: Radius::fixture(0.5, Tol::witness()),
        };
        let text = format!("{cylinder:?}");
        assert!(text.contains("radius: 0.5 }"), "{text}");
        assert!(
            !text.contains("Radius(") && !text.contains("Size("),
            "{text}"
        );
        let wide = Radius::fixture(Interval::from_bounds(0.25, 0.75), Tol::witness());
        assert_eq!(
            format!("{wide:?}"),
            format!("{:?}", Interval::from_bounds(0.25, 0.75))
        );
        assert_eq!(format!("{:?}", Radius::fixture(0.5, Tol::witness())), "0.5");
    }

    /// **A sealed lift carries the witness**: the same number at the
    /// other scalar, with no decision taken, and a surface's lift keeps
    /// its radius. A fallible lift answers where the value has one
    /// point.
    ///
    /// Mutant: `Size::lifted` minting another number than the lift's
    /// image moves the radius.
    #[test]
    fn a_lift_carries_the_witness() {
        let r = Radius::fixture(2.5_f64, Tol::witness());
        let log = Bracket::open();
        let at_interval: Radius<Interval> = r.lifted(&Embed);
        let at_dual: Radius<Dual64> = r.lifted(&Stated(Dual64::constant));
        let certified: Radius<Interval> = r.lifted(&Certified);
        let back = at_interval.try_lifted(&CertifiedPoint);
        let recorded = log.finish();
        assert!(recorded.verdicts.is_empty(), "a lift decides nothing");
        assert_eq!((at_interval.get().lo(), at_interval.get().hi()), (2.5, 2.5));
        assert_eq!((at_dual.get().value, at_dual.get().deriv), (2.5, 0.0));
        assert_eq!((certified.get().lo(), certified.get().hi()), (2.5, 2.5));
        assert_eq!(back.map(Radius::get), Some(2.5));
        let wide = Radius::new(Interval::from_bounds(2.0, 3.0), band()).unwrap();
        assert!(
            wide.try_lifted(&CertifiedPoint).is_none(),
            "a widened radius has no one point"
        );

        let cylinder = crate::Surface::Cylinder {
            frame: crate::Frame::new(
                geom_core::Point3::new(1.0, 2.0, 3.0),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            radius: r,
        };
        let lifted: crate::Surface<Interval> = cylinder.fixture_at(Embed);
        let crate::Surface::Cylinder { radius, .. } = lifted else {
            panic!("a cylinder lifts to a cylinder");
        };
        assert_eq!(radius.get().lo().to_bits(), 2.5_f64.to_bits());
        assert_eq!(<Interval as Real>::from_f64(2.5).hi(), radius.get().hi());
    }
}
