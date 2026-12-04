//! **A spindle sheet's datums, as its surface holds them** (DESIGN
//! `[sizes]`): the tube `r > 0` and the signed major radius `R` decided
//! a sheet's, `−r < R ≤ r` and `R ≠ 0`, on the run's band where the
//! sheet comes to exist, `r` and `|R|` held as [`Size`]s beside the side
//! of the axis `R` lies on.
//!
//! [`SpindleSheet::of`] is the one decision ([`SpindleSheet::new`] and
//! [`SpindleSheet::given`] name its role): the tube first, then the
//! range's three ends in order ([`SpindleEnd`]). The tube goes first for
//! the reason a torus's does: the ends relate the two datums, and pass a
//! non-positive tube wherever the differences keep their signs. A reader
//! of a [`Surface::Spindle`](crate::Surface::Spindle) holds the sheet by
//! holding the carrier and decides nothing further about it; a re-frame
//! or a scalar lift ([`SpindleSheet::lifted`]) carries it, side and all.
//!
//! The horn end accepts `R − r` in the band of zero, so a sheet may hold
//! `R` a hair over `r`: the surface it stands for is then a ring torus
//! within the band of the horn ([`crate::sheet_apex`] closes it at its
//! one cusp).
//!
//! A sheet is minted only by the decision:
//!
//! ```compile_fail,E0451
//! let s = geom_core::Size::new(1.0_f64).unwrap();
//! let _ = geom::SpindleSheet { major: s, minor: s, side: geom::SheetSide::Apple };
//! ```

use geom_core::lift::{Lift, TryLift};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, Real, Sign, Size, SizeRefusal, SizeRole,
};

/// **A spindle sheet's datums, decided** (the module docs). The fields
/// are private; [`SpindleSheet::of`] mints it.
#[derive(Clone, Copy)]
pub struct SpindleSheet<T> {
    /// `|R|`.
    major: Size<T>,
    /// `r`.
    minor: Size<T>,
    /// The side of the axis `R` lies on, as its decision read it.
    side: SheetSide,
}

/// A sheet renders as its two numbers, `(R, r)` with `R` signed, the
/// values themselves, and no wrapper's name, so a reading of a surface by
/// its `Debug` (a digest, a memo key, a refusal's payload) reads the
/// datums.
impl<T: Real> core::fmt::Debug for SpindleSheet<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("")
            .field(&self.major_radius())
            .field(&self.minor_radius())
            .finish()
    }
}

/// **The side of the axis a sheet's meridian circle is centred on**: the
/// sign of its `R`, decided nonzero where the sheet was minted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SheetSide {
    /// `0 < R ≤ r`: the major arc of the meridian circle, the apple (the
    /// horn at `R = r`).
    Apple,
    /// `−r < R < 0`: the minor arc, the lemon.
    Lemon,
}

/// An end of [`Surface::Spindle`](crate::Surface::Spindle)'s datum range
/// `r > 0`, `−r < R ≤ r`, `R ≠ 0`, in the order [`SpindleSheet::of`]
/// decides them, each under its own row ([`SpindleEnd::row`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::VariantArray)]
pub enum SpindleEnd {
    /// `r > 0`: the tube, asked first.
    Tube,
    /// `R + r > 0`: at `R = −r` the lemon closes to a point on its axis.
    Far,
    /// `R ≠ 0`: at `R = 0` the sheet is a sphere, its own kind.
    Sphere,
    /// `r − R ≥ 0`: the horn closes the range, and past it the circle
    /// sweeps a ring torus, its own kind.
    Horn,
}

impl SpindleEnd {
    /// What the end decides, as a clause.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::Tube => "whether a spindle sheet's minor radius is positive",
            Self::Far => "whether a spindle sheet's major radius lies above minus its minor radius",
            Self::Sphere => "whether a spindle sheet's major radius is nonzero",
            Self::Horn => "whether a spindle sheet's major radius is at most its minor radius",
        }
    }

    /// The end's margin, a length on the datums `(major, minor)`, `major`
    /// signed: `r`, `R + r`, `R`, `R − r`.
    fn margin<T: Real>(self, major: T, minor: T) -> T {
        match self {
            Self::Tube => minor,
            Self::Far => major + minor,
            Self::Sphere => major,
            Self::Horn => major - minor,
        }
    }

    /// The row the end is decided under.
    #[must_use]
    pub const fn row(self) -> &'static str {
        match self {
            Self::Tube => "spindle_tube_positive",
            Self::Far => "spindle_far_end",
            Self::Sphere => "spindle_not_sphere",
            Self::Horn => "spindle_horn_end",
        }
    }
}

/// A spindle sheet's datums outside its range: the end missed, and its
/// margin's verdict, decided with a sign that refuses, or undecided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpindleMiss {
    /// The end of the range missed.
    pub end: SpindleEnd,
    /// The end's margin, decided or not.
    pub verdict: Result<Decided, Indeterminate>,
}

/// **Numbers that are no spindle sheet**: an end of the range the band
/// did not decide ([`SpindleMiss`]), or a sheet decided whose datum is no
/// finite length.
#[derive(Clone, Debug, PartialEq)]
pub enum NotASheet {
    /// The band did not decide the range.
    Miss(SpindleMiss),
    /// Decided a sheet, and a datum is no size (`r = ∞` with `R`
    /// finite reads every end as the range asks).
    Unbounded(SizeRefusal),
}

impl core::fmt::Display for SpindleMiss {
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
        let subject = self.end.subject();
        write!(f, "{subject}: {reading}")
    }
}

impl core::fmt::Display for NotASheet {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unbounded(refusal) => write!(f, "a spindle sheet's radius is no size: {refusal}"),
            Self::Miss(miss) => write!(f, "{miss}"),
        }
    }
}

impl core::error::Error for NotASheet {}

impl<T: Decide> SpindleSheet<T> {
    /// **The mint's decision**: each end in order, its margin a length on
    /// `band` under its row, logged once; the side of `R` as the sphere
    /// end decided it.
    fn decided(major: T, minor: T, band: Band) -> Result<SheetSide, SpindleMiss> {
        use Sign::{Negative, Positive, Zero};
        let held = |end: SpindleEnd, passes: &[Sign]| {
            let margin = Margin::of(end.margin(major, minor));
            let verdict = geom_core::k_stats::decide_reported(end.row(), margin, band);
            match verdict {
                Ok(d) if passes.contains(&d.sign) => Ok(d.sign),
                _ => Err(SpindleMiss { end, verdict }),
            }
        };
        held(SpindleEnd::Tube, &[Positive])?;
        held(SpindleEnd::Far, &[Positive])?;
        let side = match held(SpindleEnd::Sphere, &[Positive, Negative])? {
            Positive => SheetSide::Apple,
            _ => SheetSide::Lemon,
        };
        held(SpindleEnd::Horn, &[Negative, Zero])?;
        Ok(side)
    }

    /// **The one mint**: datums `(major, minor)`, `major` signed, decided
    /// a sheet on `band`, the run's, and then two sizes, `|R|` and `r`
    /// ([`Size::of`], told in `role`). A sign decision reads an infinite
    /// tube as positive, so the size mint is where it refuses.
    ///
    /// # Errors
    ///
    /// [`NotASheet::Miss`] naming the first end the band does not decide
    /// as the range asks; [`NotASheet::Unbounded`] where a sheet decided
    /// has a datum that is no finite length.
    pub fn of(major: T, minor: T, role: SizeRole, band: Band) -> Result<Self, NotASheet> {
        let side = Self::decided(major, minor, band).map_err(NotASheet::Miss)?;
        let size = |x| Size::of(x, role).map_err(NotASheet::Unbounded);
        Ok(Self {
            major: size(match side {
                SheetSide::Apple => major,
                SheetSide::Lemon => T::zero() - major,
            })?,
            minor: size(minor)?,
            side,
        })
    }

    /// **The mint at numbers the kernel derived**.
    ///
    /// # Errors
    ///
    /// As [`SpindleSheet::of`].
    pub fn new(major: T, minor: T, band: Band) -> Result<Self, NotASheet> {
        Self::of(major, minor, SizeRole::Computed, band)
    }

    /// **The mint at the caller's or the file's own numbers**.
    ///
    /// # Errors
    ///
    /// As [`SpindleSheet::of`].
    pub fn given(major: T, minor: T, band: Band) -> Result<Self, NotASheet> {
        Self::of(major, minor, SizeRole::Given, band)
    }

    /// **A fixture's sheet**: datums the run's linear band reads a sheet,
    /// as the mint decides them. A fixture is no kernel decision, so its
    /// reading is taken outside the recorder and the verdict log, and a
    /// row that counts a door's decisions counts the kernel's.
    ///
    /// # Panics
    ///
    /// Where a datum is no size, the band does not read the range, or the
    /// run's tolerance has no band.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    #[allow(clippy::panic)]
    pub fn fixture(major: T, minor: T, tol: geom_core::Tol) -> Self {
        use Sign::{Negative, Positive, Zero};
        let band = match Band::linear(tol) {
            Ok(band) => band,
            Err(e) => panic!("the run's tolerance has no linear band: {e:?}"),
        };
        let read = |end: SpindleEnd, passes: &[Sign]| {
            // NO-DECISION: a fixture states its surface; no reader decides on this reading.
            match end.margin(major, minor).sign_within(band) {
                Ok(d) if passes.contains(&d.sign) => d.sign,
                verdict => panic!(
                    "a fixture sheet's datums ({major:?}, {minor:?}) miss {}: {verdict:?}",
                    end.subject()
                ),
            }
        };
        read(SpindleEnd::Tube, &[Positive]);
        read(SpindleEnd::Far, &[Positive]);
        let side = match read(SpindleEnd::Sphere, &[Positive, Negative]) {
            Positive => SheetSide::Apple,
            _ => SheetSide::Lemon,
        };
        read(SpindleEnd::Horn, &[Negative, Zero]);
        let size = |x: T| match Size::given(x) {
            Ok(size) => size,
            Err(e) => panic!("a fixture sheet's datum is no size: {e}"),
        };
        Self {
            major: size(match side {
                SheetSide::Apple => major,
                SheetSide::Lemon => T::zero() - major,
            }),
            minor: size(minor),
            side,
        }
    }
}

impl<T: Real> SpindleSheet<T> {
    /// **A fixture's sheet at any scalar**: [`SpindleSheet::fixture`] at
    /// `f64`, embedded ([`geom_core::lift::Embed`]).
    ///
    /// # Panics
    ///
    /// As [`SpindleSheet::fixture`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at(major: f64, minor: f64, tol: geom_core::Tol) -> Self {
        SpindleSheet::<f64>::fixture(major, minor, tol).lifted(&geom_core::lift::Embed)
    }

    /// `|R|`, a size.
    #[must_use]
    pub fn major_magnitude(self) -> Size<T> {
        self.major
    }

    /// `r`, a size.
    #[must_use]
    pub fn minor(self) -> Size<T> {
        self.minor
    }

    /// The side of the axis `R` lies on.
    #[must_use]
    pub fn side(self) -> SheetSide {
        self.side
    }

    /// `R`, signed, in meters: `|R|` on the side it was decided on.
    #[must_use]
    pub fn major_radius(self) -> T {
        match self.side {
            SheetSide::Apple => self.major.get(),
            SheetSide::Lemon => T::zero() - self.major.get(),
        }
    }

    /// `r`, in meters.
    #[must_use]
    pub fn minor_radius(self) -> T {
        self.minor.get()
    }

    /// `(R, r)`, `R` signed, in meters: the numbers the revolved circle's
    /// formulas read.
    #[must_use]
    pub fn radii(self) -> (T, T) {
        (self.major_radius(), self.minor_radius())
    }

    /// **This sheet at another scalar**, through a sealed lift, which
    /// keeps each datum the same number, so the decided range and side
    /// hold of the lifted datums ([`Lift`]).
    #[must_use]
    pub fn lifted<U: Real>(self, lift: &impl Lift<T, U>) -> SpindleSheet<U> {
        SpindleSheet {
            major: self.major.lifted(lift),
            minor: self.minor.lifted(lift),
            side: self.side,
        }
    }

    /// **This sheet at another scalar, where the lift has an image for
    /// both datums** ([`TryLift`]): `None` where it has none. The sheet's
    /// own decision holds of the images where the lift answers with the
    /// very numbers it read, as [`geom_core::lift::CertifiedPoint`] does,
    /// the one fallible lift a sheet takes.
    #[must_use]
    pub fn try_lifted<U: Real>(self, lift: &impl TryLift<T, U>) -> Option<SpindleSheet<U>> {
        Some(SpindleSheet {
            major: self.major.try_lifted(lift)?,
            minor: self.minor.try_lifted(lift)?,
            side: self.side,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{NotASheet, SheetSide, SpindleEnd, SpindleMiss, SpindleSheet};
    use geom_core::k_stats::Bracket;
    use geom_core::lift::{Certified, CertifiedPoint, Embed, Stated};
    use geom_core::{Band, Bounds, Dual64, Interval, Real, Sign, SizeRefusal, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the run's band")
    }

    /// The end missed, and its verdict's sign or `None` undecided.
    fn missed<T: geom_core::Real>(
        got: Result<SpindleSheet<T>, NotASheet>,
    ) -> (SpindleEnd, Option<Sign>) {
        match got {
            Err(NotASheet::Miss(SpindleMiss { end, verdict })) => {
                (end, verdict.ok().map(|d| d.sign))
            }
            got => panic!("refused at an end of the range: {got:?}"),
        }
    }

    /// **The mint's table at `f64`, end by end**: each pair that is no
    /// sheet refuses at the first end it misses, decided as it is, and a
    /// margin in the band refuses there undecided, each under its row;
    /// a lemon, an apple and a horn are held bit for bit, the side of
    /// `R` kept.
    ///
    /// - the tube: `r ≤ 0` decided, `r` in the band undecided, NaN
    ///   undecided; `r = −R` refuses at the tube though `R + r` and the
    ///   horn's `R − r` read as the range asks, so the tube is first;
    /// - the far end: `R = −r` decided zero, `R < −r` negative, `R + r`
    ///   in the band undecided;
    /// - the sphere: `R = 0` decided zero, `R` in the band undecided;
    /// - the horn: `R > r` decided positive (a ring), `R − r` in the
    ///   escalation band undecided, `R = ∞` decided positive;
    /// - `r = ∞` with `R` finite reads every end as the range asks, and
    ///   is no size.
    ///
    /// Mutants: the tube asked after the far end (`r = −R` with `R > 0`
    /// refuses at the far end instead); the far end passing `Zero`
    /// (`R = −r` mints); the horn passing `Positive` (the ring mints).
    #[test]
    fn the_mint_refuses_what_no_sheet_is_end_by_end() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let read = |major: f64, minor: f64| missed(SpindleSheet::given(major, minor, b));
        use SpindleEnd::{Far, Horn, Sphere, Tube};
        for (what, major, minor, want) in [
            ("a negative tube", 0.25, -1.0, (Tube, Some(Sign::Negative))),
            ("a zero tube", 0.0, 0.0, (Tube, Some(Sign::Zero))),
            ("r = −R", 0.5, -0.5, (Tube, Some(Sign::Negative))),
            ("a tube in band", 0.25 * mid, mid, (Tube, None)),
            ("a NaN tube", 0.5, f64::NAN, (Tube, None)),
            ("R = −r", -1.0, 1.0, (Far, Some(Sign::Zero))),
            ("R < −r", -1.5, 1.0, (Far, Some(Sign::Negative))),
            ("R + r in band", -1.0 + mid, 1.0, (Far, None)),
            ("R = 0", 0.0, 1.0, (Sphere, Some(Sign::Zero))),
            ("R in band", mid, 1.0, (Sphere, None)),
            ("R in band, a lemon", -mid, 1.0, (Sphere, None)),
            ("a ring", 1.5, 1.0, (Horn, Some(Sign::Positive))),
            ("R − r in band", 1.0 + mid, 1.0, (Horn, None)),
            ("R = ∞", f64::INFINITY, 1.0, (Horn, Some(Sign::Positive))),
        ] {
            assert_eq!(read(major, minor), want, "{what}: R = {major}, r = {minor}");
        }
        let Err(NotASheet::Unbounded(SizeRefusal::Unbounded { .. })) =
            SpindleSheet::given(0.5, f64::INFINITY, b)
        else {
            panic!("r = ∞ reads the range and is no size");
        };
        for (major, minor, side) in [
            (-0.4, 1.0, SheetSide::Lemon),
            (0.4, 1.0, SheetSide::Apple),
            (1.0, 1.0, SheetSide::Apple),
            (1.0 + 0.5 * b.zero(), 1.0, SheetSide::Apple),
            (-1.0 + 2.0 * b.escalate(), 1.0, SheetSide::Lemon),
        ] {
            let sheet = SpindleSheet::given(major, minor, b).expect("a sheet past the band");
            assert_eq!(sheet.side(), side, "R = {major}");
            assert_eq!(
                sheet.major_radius().to_bits(),
                major.to_bits(),
                "R = {major}"
            );
            assert_eq!(sheet.minor_radius().to_bits(), minor.to_bits());
            assert_eq!(
                sheet.major_magnitude().get().to_bits(),
                major.abs().to_bits()
            );
            assert_eq!(sheet.minor().get().to_bits(), minor.to_bits());
        }
    }

    /// **The mint reads an enclosure whole**: datums wholly past the band
    /// are a sheet, its `|R|` and `R` the enclosure's own bounds; an
    /// enclosure of `R` that straddles zero is no sheet, nor one of
    /// `R − r` that straddles the band's zero on the ring's side.
    #[test]
    fn the_mint_reads_an_enclosure_whole() {
        let b = band();
        let iv = Interval::from_bounds;
        let lemon = SpindleSheet::new(iv(-0.5, -0.25), iv(1.0, 1.25), b).expect("past the band");
        assert_eq!(lemon.side(), SheetSide::Lemon);
        assert_eq!(
            (lemon.major_radius().lo(), lemon.major_radius().hi()),
            (-0.5, -0.25)
        );
        assert_eq!(
            (
                lemon.major_magnitude().get().lo(),
                lemon.major_magnitude().get().hi()
            ),
            (0.25, 0.5)
        );
        assert_eq!(
            missed(SpindleSheet::new(iv(-0.25, 0.25), iv(1.0, 1.0), b)).0,
            SpindleEnd::Sphere
        );
        let (end, sign) = missed(SpindleSheet::new(iv(0.75, 1.25), iv(1.0, 1.0), b));
        assert!(
            end == SpindleEnd::Horn && sign != Some(Sign::Zero),
            "{sign:?}"
        );
    }

    /// **The mint decides four rows, the tube's first, each once**; a
    /// refused end stops the rest; the fixture decides nothing the log
    /// holds.
    ///
    /// Mutant: the fixture read through the funnel logs four decisions.
    #[test]
    fn the_mint_decides_its_four_ends_in_order() {
        let b = band();
        let rows = |log: Bracket| -> Vec<&'static str> {
            log.finish().verdicts.iter().map(|v| v.predicate).collect()
        };
        let log = Bracket::open();
        let _ = SpindleSheet::new(-0.5_f64, 1.0, b).unwrap();
        assert_eq!(
            rows(log),
            [
                "spindle_tube_positive",
                "spindle_far_end",
                "spindle_not_sphere",
                "spindle_horn_end"
            ]
        );
        let log = Bracket::open();
        let _ = SpindleSheet::new(0.0_f64, 1.0, b).unwrap_err();
        assert_eq!(
            rows(log),
            [
                "spindle_tube_positive",
                "spindle_far_end",
                "spindle_not_sphere"
            ]
        );
        let log = Bracket::open();
        let fixture = SpindleSheet::fixture(-0.5_f64, 1.0, Tol::witness());
        let recorded = log.finish();
        assert_eq!(
            (fixture.major_radius(), fixture.minor_radius()),
            (-0.5, 1.0)
        );
        assert!(
            recorded.verdicts.is_empty() && recorded.escalations.is_empty(),
            "a fixture is no kernel decision: {recorded:?}"
        );
    }

    /// **A refusal says which end it missed and how**.
    #[test]
    fn a_refusal_names_its_end() {
        let b = band();
        let text = SpindleSheet::given(1.5, 1.0, b).unwrap_err().to_string();
        assert!(
            text.starts_with(SpindleEnd::Horn.subject()) && text.contains("decided positive"),
            "{text}"
        );
        let mid = f64::midpoint(b.zero(), b.escalate());
        let text = SpindleSheet::given(mid, 1.0, b).unwrap_err().to_string();
        assert!(
            text.starts_with(SpindleEnd::Sphere.subject()) && text.contains("undecided"),
            "{text}"
        );
    }

    /// **A sheet renders as its two numbers, `R` signed**: a lemon's
    /// `Debug` holds `sheet: (-0.5, 1.0)` and names no wrapper, at `f64`
    /// and at `Interval` alike.
    ///
    /// Mutant: a derived `Debug` (`SpindleSheet { major: Size(0.5), .. }`),
    /// or `|R|` rendered in place of `R`.
    #[test]
    fn a_sheet_renders_as_its_numbers() {
        let lemon = crate::Surface::Spindle {
            frame: crate::Frame::new(
                geom_core::Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            sheet: SpindleSheet::fixture(-0.5, 1.0, Tol::witness()),
        };
        let text = format!("{lemon:?}");
        assert!(text.contains("sheet: (-0.5, 1.0) }"), "{text}");
        assert!(
            !text.contains("SpindleSheet") && !text.contains("Size(") && !text.contains("Lemon"),
            "{text}"
        );
        let wide = SpindleSheet::<Interval>::fixture_at(-0.5, 1.0, Tol::witness());
        assert_eq!(
            format!("{wide:?}"),
            format!(
                "({:?}, {:?})",
                Interval::from_f64(-0.5),
                Interval::from_f64(1.0)
            )
        );
    }

    /// **A held sheet states no representability margin**: its tube and
    /// its range were decided where it was minted, so tier 3's check 1
    /// has nothing of a spindle's to read.
    ///
    /// Mutant: the minor radius's lower margin restored.
    #[test]
    fn a_held_sheet_states_no_representability_margin() {
        for major in [-0.5, 0.4, 1.0] {
            let sheet = crate::Surface::Spindle {
                frame: crate::Frame::new(
                    geom_core::Point3::origin(),
                    geom_core::Vec3::unit_z(),
                    geom_core::Vec3::unit_x(),
                ),
                sheet: SpindleSheet::fixture(major, 1.0, Tol::witness()),
            };
            assert!(sheet.representability_margins().is_empty(), "R = {major}");
        }
    }

    /// **A sealed lift carries the sheet, its side with it**: the same
    /// numbers at the other scalar, no decision taken, a lemon still a
    /// lemon; a spindle surface's lift keeps its sheet. A fallible lift
    /// answers where both datums have one point.
    ///
    /// Mutant: a lift that reads the side off the lifted `|R|` (every
    /// lemon lifts to an apple).
    #[test]
    fn a_lift_carries_the_sheet_and_its_side() {
        let sheet = SpindleSheet::fixture(-0.25_f64, 0.5, Tol::witness());
        let log = Bracket::open();
        let at_interval: SpindleSheet<Interval> = sheet.lifted(&Embed);
        let at_dual: SpindleSheet<Dual64> = sheet.lifted(&Stated(Dual64::constant));
        let certified: SpindleSheet<Interval> = sheet.lifted(&Certified);
        let back = at_interval.try_lifted(&CertifiedPoint);
        assert!(log.finish().verdicts.is_empty(), "a lift decides nothing");
        assert_eq!(at_interval.side(), SheetSide::Lemon);
        assert_eq!(
            (
                at_interval.major_radius().lo(),
                at_interval.minor_radius().hi()
            ),
            (-0.25, 0.5)
        );
        assert_eq!(at_dual.major_radius().value, -0.25);
        assert_eq!(certified.major_radius().hi(), -0.25);
        assert_eq!(
            back.map(|s| (s.major_radius(), s.minor_radius(), s.side())),
            Some((-0.25, 0.5, SheetSide::Lemon))
        );
        let wide = SpindleSheet::new(
            Interval::from_bounds(0.25, 0.5),
            Interval::from_f64(1.0),
            band(),
        )
        .unwrap();
        assert!(wide.try_lifted(&CertifiedPoint).is_none(), "no one point");

        let surface = crate::Surface::Spindle {
            frame: crate::Frame::new(
                geom_core::Point3::new(1.0, 2.0, 3.0),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            sheet,
        };
        let crate::Surface::<Interval>::Spindle { sheet: lifted, .. } = surface.map_scalar(Embed)
        else {
            panic!("a sheet lifts to a sheet");
        };
        assert_eq!(lifted.side(), SheetSide::Lemon);
        assert_eq!(lifted.major_radius().lo().to_bits(), (-0.25_f64).to_bits());
    }
}
