//! **A line's director and its signed length, as one value**: what a
//! validated line side ([`crate::SegmentKind::Line`]) and a constructed
//! line segment ([`crate::ConstructedSegment::Line`]) record, so that
//! the start plus the length along the director is the end as a
//! formula, and no door re-derives either from the two points.

use geom_core::spline::SpanLocate;
use geom_core::{Point2, Real, UnitVec2};

/// **A line's director and its signed length, minted together.**
///
/// Minted at one site per kind of side, so `start + length·director`
/// is the end as a formula ([`Stride::end_from`]):
/// - from a chord (`seg::mint_stride`): along an axis proved as an
///   expression, the exact axis with the other component signed by the
///   axis's literal sense; otherwise the chord's unit and norm from one
///   read ([`UnitVec2::chord`]);
/// - a side a verb states by direction and length: what it was given;
/// - a line whose two ends its construction puts on a held unit's ray
///   (`path`'s `HeadStride::of`: a fillet's run in along its ray, a
///   first side a line×line seam fillet retrimmed): that unit, beside
///   the chord read along it.
///
/// Read per scalar:
/// - at `f64`, and at `Probe` (an `f64` that records its decisions),
///   the director is a unit to rounding and the length the chord's to
///   rounding, so `end_from` is the end to rounding;
/// - at `Interval` each encloses its value at every point of the box,
///   so `end_from` encloses the end;
/// - at `Sym` each is the form its mint wrote, and `end_from` is the
///   end as a form, proved zero with no rule along an axis, on the
///   chord's quotient and for a stated side. For a held unit `u` beside
///   `u·(to − from)` it is a form only where `to − from` is `u` times a
///   scalar as a form and `u·u` folds to one: proved with no rule for
///   the runs in and the seam-retrimmed side of a line×line rounded
///   quadrilateral (`a_stored_line_reaches_its_end`), and claimed no
///   wider;
/// - at `Dual` each carries its value and its tangent through the
///   mint's formula.
///
/// The fields are not reachable outside this crate and its constructor
/// is crate-private, so no stride is written from a bare director and a
/// bare length. Two public makers build a stride from strides:
/// [`Stride::continued`] (a run's: one director, lengths summed) and
/// [`Stride::part`] (a fraction of one), and through them a caller can
/// set one stride's director beside another's length
/// (`s1.part(0.0).continued(s2)`). This type does not hold a stride to
/// its segment: the chain that stores a constructed line does (its head
/// keeps a stride its own segment starts from, or reads one off its own
/// chord), validation mints a
/// table's, and the door that built a chain reads each stride back
/// against its segment's end. A [`crate::ValidatedSegment`]'s fields are
/// public and its kind is `Copy`, so a caller can also write a validated
/// segment whose stride is another's.
///
/// ```compile_fail,E0451
/// use geom_core::UnitVec2;
/// use profile::Stride;
/// let _ = Stride::<f64> { director: UnitVec2::exact_x(), length: 1.0 };
/// ```
///
/// ```compile_fail,E0624
/// use geom_core::UnitVec2;
/// use profile::Stride;
/// let _ = Stride::<f64>::new(UnitVec2::exact_x(), 1.0);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Stride<T: Real> {
    director: UnitVec2<T>,
    length: T,
}

impl<T: geom_core::Decide> Stride<T> {
    /// This stride, of a line that is one only where `zero` holds
    /// ([`geom_core::Decide::resting_on`]): no number moves.
    #[must_use]
    pub fn resting_on(self, zero: geom_core::MarginDiag) -> Self {
        Self {
            director: geom_core::scalar_map::resting_on(&self.director, zero),
            length: self.length.resting_on(zero),
        }
    }
}

impl<T: Real> Stride<T> {
    /// The pair, as its mint made it (type docs): the one constructor,
    /// beside the test-support doors (`fixture_chord`, `lifted`).
    pub(crate) fn new(director: UnitVec2<T>, length: T) -> Self {
        Self { director, length }
    }

    /// The unit director, start to end.
    #[must_use]
    pub fn director(self) -> UnitVec2<T> {
        self.director
    }

    /// The signed length along the director, start to end.
    #[must_use]
    pub fn length(self) -> T {
        self.length
    }

    /// **How far this stride goes**, end from start:
    /// `length·director`.
    pub(crate) fn displacement(self) -> geom_core::Vec2<T> {
        self.director.get() * self.length
    }

    /// **The end this stride reaches from `start`**:
    /// `start + length·director`.
    #[must_use]
    pub fn end_from(self, start: Point2<T>) -> Point2<T> {
        start + self.displacement()
    }

    /// The same line traversed the other way: the director negated,
    /// the length kept. Exact at every scalar, an involution bit for
    /// bit.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self::new(-self.director, self.length)
    }

    /// **A run of collinear sides joined into one**: this side's
    /// director and the two lengths summed.
    #[must_use]
    pub fn continued(self, next: Self) -> Self {
        Self::new(self.director, self.length + next.length)
    }

    /// **The part of this side `fraction` of its length long**: the
    /// director kept, the length scaled.
    #[must_use]
    pub fn part(self, fraction: T) -> Self {
        Self::new(self.director, self.length * fraction)
    }

    /// This stride's value channel at `f64`: the director through the
    /// witness's own read down ([`UnitVec2::value_channel`]), the length
    /// its point ([`SpanLocate::value_channel`]).
    #[must_use]
    pub fn value_channel(self) -> Stride<f64>
    where
        T: SpanLocate,
    {
        Stride::new(self.director.value_channel(), self.length.value_channel())
    }
}

#[cfg(any(test, feature = "test-support"))]
impl<T: Real> Stride<T> {
    /// **The chord `w`'s quotient stride**, for a fixture that builds a
    /// validated kind by hand: the unit and norm of `w` from one read
    /// ([`UnitVec2::chord`]), the mint's arm where no axis is proved.
    /// Absent from every shipped build.
    #[must_use]
    pub fn fixture_chord(w: geom_core::Vec2<T>) -> Self {
        let (director, length) = UnitVec2::chord(w);
        Self::new(director, length)
    }
}

impl Stride<f64> {
    /// The `f64` stride embedded at `U`: the director as the witness
    /// crosses ([`UnitVec2::lifted`]), the length through `from_f64`.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn lifted<U: geom_core::PlaneUnitTarget>(self) -> Stride<U> {
        Stride::new(
            self.director.lifted(),
            geom_core::test_support::fixture::<U>(self.length),
        )
    }
}
