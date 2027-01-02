//! **A scalar lift that keeps what a witness holds** (DESIGN `[sizes]`):
//! a [`Size`](crate::Size) lifted is a size, and a sign decided on a band
//! is decided the same on the lifted value. A [`Lift`] carries the value
//! itself to another scalar; a [`TryLift`] answers with an image of its
//! own, where it has one, and each implementation says what that image
//! is.
//!
//! [`Lift`] is sealed: its implementations are the lifts below and no
//! closure, so a holder of a size or of a decided witness can cross
//! scalars through one without minting or deciding again. Each
//! implementation says why it keeps both facts.
//!
//! In a shipped build the lifts are the walks a record map takes
//! ([`Walk`]): the projection's ([`ValueChannel`]), the inclusion's
//! ([`Inclusion`]) and the named reads' at `f64` or `Interval`. `Embed`,
//! `Certified`, `Bracket` and `Stated` are a test build's, the maps a
//! row's fixture is built by.
//!
//! A closure is no lift:
//!
//! ```compile_fail,E0277
//! fn takes(_: impl geom_core::lift::Lift<f64, f64>) {}
//! takes(|x: f64| -x);
//! ```

#[cfg(any(test, feature = "test-support"))]
use crate::real::CertifiedBounds;
use crate::real::{Bounds, CertifiedEnclosure};
use crate::scalar_map::Reads;
use crate::{Ends, Interval, Real};
use std::sync::Arc;

pub(crate) mod sealed {
    pub trait Sealed {}
}

/// **A lift from scalar `T` to scalar `U` that keeps a size a size and a
/// decided sign decided** (the module docs). Sealed.
pub trait Lift<T, U>: sealed::Sealed {
    /// `x` at `U`.
    fn of(&self, x: T) -> U;
}

impl<L: sealed::Sealed + ?Sized> sealed::Sealed for &L {}

impl<T, U, L: Lift<T, U> + ?Sized> Lift<T, U> for &L {
    fn of(&self, x: T) -> U {
        (**self).of(x)
    }
}

/// **A point value embedded** ([`Real::from_f64`]): the scalar's exact
/// image of one `f64`, a point enclosure, a constant jet or a literal
/// leaf. It carries the same one number, so every read of it agrees
/// with the `f64`'s.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug, Default)]
pub struct Embed;

#[cfg(any(test, feature = "test-support"))]
impl sealed::Sealed for Embed {}

#[cfg(any(test, feature = "test-support"))]
impl<U: Real> Lift<f64, U> for Embed {
    fn of(&self, x: f64) -> U {
        crate::test_support::fixture(x)
    }
}

/// **A value's certified enclosure** ([`Interval::from_certified`]): the
/// scalar's own bracket, end for end, so a sign decided past the band
/// on the bracket is decided the same on the enclosure.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug, Default)]
pub struct Certified;

#[cfg(any(test, feature = "test-support"))]
impl sealed::Sealed for Certified {}

#[cfg(any(test, feature = "test-support"))]
impl<T: CertifiedBounds> Lift<T, Interval> for Certified {
    fn of(&self, x: T) -> Interval {
        Interval::from_certified(x)
    }
}

/// **A value's bracket read as an enclosure** ([`Interval::from_bounds`]
/// over its raw ends): the driver's spelling, which reads the bracket
/// without certifying it. The same ends as [`Certified`], so it keeps a size and a decided sign as that lift
/// does; only the decoration differs.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug, Default)]
pub struct Bracket;

#[cfg(any(test, feature = "test-support"))]
impl sealed::Sealed for Bracket {}

#[cfg(any(test, feature = "test-support"))]
// sole-bounds: impl — a sealed lift whose bound is the door itself: the bracket's two ends become
// the enclosure's, the driver's spelling beside `Certified`'s certified one
impl<T: Bounds> Lift<T, Interval> for Bracket {
    fn of(&self, x: T) -> Interval {
        Interval::from_bounds(
            crate::test_support::RawEnds::lo(x),
            crate::test_support::RawEnds::hi(x),
        )
    }
}

/// **A lift that has an image only for some values**, sealed as
/// [`Lift`] is: where it answers, a size and a decided sign cross with
/// it. Each implementation says what its image is.
pub trait TryLift<T, U>: sealed::Sealed {
    /// `x` at `U`, where it has an image there.
    fn try_of(&self, x: T) -> Option<U>;
}

/// **A value's one point**: the `f64` a certified bracket holds where
/// its two ends are one number. A widened or domain-violated value has
/// none.
#[derive(Clone, Copy, Debug, Default)]
pub struct CertifiedPoint;

impl sealed::Sealed for CertifiedPoint {}

/// **A bracket's lower end, where it holds the bracket's side of
/// zero**: the stored `f64` of a point, and the lower end of a bracket
/// that does not straddle zero. A bracket across zero has none, and nor
/// does one that reaches zero from above, `[0, h]` with `h > 0`, so a
/// size, positive at its upper end, crosses only as a size: its image
/// is positive. A bracket at or below zero, `[l, 0]` or `[l, h]` with
/// `h ≤ 0`, answers its lower end `l`, on the bracket's own side: zero
/// for `[0, 0]`, negative for `[−3, 0]`, so a sign decided not positive
/// on the bracket is the image's too, and the bracket `[−3, 0]`, which
/// the mint refuses as zero, crosses as a negative number, which it
/// refuses as negative.
#[derive(Clone, Copy, Debug, Default)]
pub struct LowerEnd;

impl sealed::Sealed for LowerEnd {}

// sole-bounds: selection — a sealed fallible lift: it reads a bracket's ends to SELECT whether the
// value holds one side of zero, and answers with the lower end there; a size, whose upper end is
// positive, crosses only as a size, and a straddle has no image
impl<T: Bounds> TryLift<T, f64> for LowerEnd {
    fn try_of(&self, x: T) -> Option<f64> {
        x.ends()
            .filter(|x| !(x.lo() <= 0.0 && x.hi() > 0.0))
            .map(Ends::lo)
    }
}

impl<T: CertifiedEnclosure> TryLift<T, f64> for CertifiedPoint {
    fn try_of(&self, x: T) -> Option<f64> {
        x.certified_bracket().and_then(Ends::point)
    }
}

/// **A value's value channel** ([`Real::without_tangent`]): a dual's
/// value part, bit for bit; every other scalar itself (a `Sym` node for
/// node over its numeric channel's read). The lift a dual body is copied
/// out to its base scalar by ([`crate::scalar_map`]). It carries the
/// value a decision at the scalar reads, so a size and a decided sign
/// cross with it.
#[derive(Clone, Copy, Debug, Default)]
pub struct ValueChannel;

impl sealed::Sealed for ValueChannel {}

impl<T: Real> Lift<T, T::Value> for ValueChannel {
    fn of(&self, x: T) -> T::Value {
        x.without_tangent()
    }
}

/// **The walk a record map takes** ([`crate::scalar_map::MapScalar`]):
/// a sealed lift whose target is fixed by its type, so a record's map
/// names no target and takes no caller's closure. Its shipped walks are
/// the projection's [`ValueChannel`] (`T` to `T::Value`), the
/// inclusion's [`Inclusion`] (`f64` to `Interval`), and the named reads'
/// walks ([`crate::scalar_map::Reads`]: [`Brackets`], [`PointValues`],
/// [`CertifiedPoints`], [`LowerEnds`], [`Middles`]); `Listing` records
/// each number for [`crate::scalar_map::numbers`]. A test build adds
/// `Stated`, a fixture's walk.
pub trait Walk<T: Real>: Lift<T, Self::To> {
    /// The scalar the walk lands on.
    type To: Real;

    /// **The image of a payload that holds its own brackets**
    /// ([`HoldsBrackets`]), shared: what `payload` holds where this walk
    /// reads brackets ([`Brackets`]), and every other walk's own image,
    /// made anew.
    fn shared<X: HoldsBrackets<T>>(&self, payload: &X) -> Arc<X::At<Self::To>>
    where
        Self: Sized,
    {
        Arc::new(payload.walked(self))
    }
}

/// **A record that holds its own brackets** ([`HeldBrackets`]), so a walk
/// that reads them ([`Walk::shared`]) serves one image to every read of
/// it, and what that image remembers of itself is read once. A record
/// reached through a carrier's walk is served whatever record the carrier
/// is a field of.
pub trait HoldsBrackets<T: Real>: Reads<T> {
    /// The brackets as held: a function of the record alone, equal to a
    /// fresh read's.
    fn held_brackets(&self) -> HeldBrackets<Self::At<Interval>>
    where
        T: CertifiedEnclosure;
}

/// **A record's brackets, and whether every one certifies**, the two
/// things a walk of it finds ([`Brackets`]). Held together, so a walk
/// served them notes an uncertified bracket as the walk that read them
/// did.
#[derive(Clone, Debug)]
pub struct HeldBrackets<X> {
    read: Arc<X>,
    certified: bool,
}

impl<X> HeldBrackets<X> {
    /// `record`'s brackets, read now.
    pub fn of<T: CertifiedEnclosure, R: Reads<T, At<Interval> = X>>(record: &R) -> Self {
        let uncertified = core::cell::Cell::new(false);
        let read = Arc::new(record.read_brackets_noting(&uncertified));
        Self {
            read,
            certified: !uncertified.get(),
        }
    }

    /// The record at `Interval`.
    #[must_use]
    pub fn read(&self) -> &Arc<X> {
        &self.read
    }

    /// The record at `Interval` where every bracket certifies.
    #[must_use]
    pub fn whole(&self) -> Option<&Arc<X>> {
        self.certified.then_some(&self.read)
    }
}

impl<T: Real> Walk<T> for ValueChannel {
    type To = T::Value;
}

/// **A target of the inclusion** ([`crate::scalar_map::Included`]):
/// a scalar that encloses every `f64` it is handed as a point. Sealed;
/// its one member is [`Interval`]. No dual is one: an `f64` geometry
/// has no door into a dual (DL5.2).
///
/// ```compile_fail,E0277
/// fn into<U: geom_core::lift::InclusionTarget>() {}
/// into::<geom_core::Dual64>();
/// ```
pub trait InclusionTarget: inclusion_seal::Sealed {
    /// `x`'s point enclosure: `[x, x]`, a non-finite `x` poison.
    fn point(x: f64) -> Self;
}

mod inclusion_seal {
    pub trait Sealed: crate::Real {}
    impl Sealed for crate::Interval {}
}

impl InclusionTarget for Interval {
    fn point(x: f64) -> Self {
        // from_f64: concrete — the inclusion's point at Interval: a stored f64 of geometry built at
        //   f64, which is exactly the number it encloses
        <Interval as Real>::from_f64(x)
    }
}

/// **The inclusion's walk** ([`crate::scalar_map::Included::included`]):
/// every `f64` its point enclosure at `U`. Built only by that door.
pub struct Inclusion<U>(core::marker::PhantomData<fn() -> U>);

impl<U> Inclusion<U> {
    pub(crate) fn new() -> Self {
        Self(core::marker::PhantomData)
    }
}

impl<U> sealed::Sealed for Inclusion<U> {}

impl<U: InclusionTarget> Lift<f64, U> for Inclusion<U> {
    fn of(&self, x: f64) -> U {
        U::point(x)
    }
}

impl<U: InclusionTarget> Walk<f64> for Inclusion<U> {
    type To = U;
}

/// **Each number's point value, NaN where it has none**
/// ([`crate::SpanLocate::value_channel`]): the walk of a record's
/// `f64` shadow ([`crate::scalar_map::Reads::point_values`]).
pub struct PointValues(());

impl sealed::Sealed for PointValues {}

impl<T: crate::SpanLocate> Lift<T, f64> for PointValues {
    fn of(&self, x: T) -> f64 {
        x.value_channel()
    }
}

impl<T: crate::SpanLocate> Walk<T> for PointValues {
    type To = f64;
}

/// **Each number's bracket's lower end** ([`Bounds::ends`]): the walk of
/// a record's lower ends ([`crate::scalar_map::Reads::lower_ends`]).
pub struct LowerEnds(());

impl LowerEnds {
    pub(crate) fn new() -> Self {
        Self(())
    }
}

impl sealed::Sealed for LowerEnds {}

// sole-bounds: payload — a number's lower end as an f64, the stated rims' read at a point scalar
impl<T: Bounds> Lift<T, f64> for LowerEnds {
    fn of(&self, x: T) -> f64 {
        x.ends().map_or(f64::NAN, Ends::lo)
    }
}

// sole-bounds: impl — the walk whose lift is the lower end above
impl<T: Bounds> Walk<T> for LowerEnds {
    type To = f64;
}

/// **Each number's bracket's middle** ([`crate::param::bracket_mid`] of
/// [`crate::SpanLocate::unasked_ends`]), NaN at poison: the walk of
/// a record's middles ([`crate::scalar_map::Reads::bracket_middles`]), and the
/// lift of a size whose frame its reader makes at `f64` itself.
pub struct Middles(());

impl Middles {
    /// The lift.
    #[expect(
        clippy::new_without_default,
        reason = "a lift is named where it is used"
    )]
    #[must_use]
    pub fn new() -> Self {
        Self(())
    }
}

impl sealed::Sealed for Middles {}

impl<T: crate::SpanLocate> Lift<T, f64> for Middles {
    fn of(&self, x: T) -> f64 {
        x.middle().unwrap_or(f64::NAN)
    }
}

impl<T: crate::SpanLocate> Walk<T> for Middles {
    type To = f64;
}

/// **Each number's certified point, noting where one has none**
/// ([`crate::scalar_map::Reads::certified_points`]).
pub struct CertifiedPoints<'a>(&'a core::cell::Cell<bool>);

impl sealed::Sealed for CertifiedPoints<'_> {}

impl<T: CertifiedEnclosure> Lift<T, f64> for CertifiedPoints<'_> {
    fn of(&self, x: T) -> f64 {
        match CertifiedPoint.try_of(x) {
            Some(point) => point,
            None => {
                self.0.set(true);
                f64::NAN
            }
        }
    }
}

impl<T: CertifiedEnclosure> Walk<T> for CertifiedPoints<'_> {
    type To = f64;
}

impl PointValues {
    pub(crate) fn new() -> Self {
        Self(())
    }
}

impl<'a> CertifiedPoints<'a> {
    pub(crate) fn new(missing: &'a core::cell::Cell<bool>) -> Self {
        Self(missing)
    }
}

/// **Each number's bracket as an `Interval`**
/// ([`CertifiedEnclosure::bracket_read`]), noting where one does not
/// certify ([`crate::scalar_map::Reads::read_brackets`]).
pub struct Brackets<'a>(&'a core::cell::Cell<bool>);

impl<'a> Brackets<'a> {
    pub(crate) fn new(uncertified: &'a core::cell::Cell<bool>) -> Self {
        Self(uncertified)
    }
}

impl sealed::Sealed for Brackets<'_> {}

impl<T: CertifiedEnclosure> Lift<T, Interval> for Brackets<'_> {
    fn of(&self, x: T) -> Interval {
        let read = x.bracket_read();
        if !read.is_certified() {
            self.0.set(true);
        }
        read
    }
}

impl<T: CertifiedEnclosure> Walk<T> for Brackets<'_> {
    type To = Interval;

    fn shared<X: HoldsBrackets<T>>(&self, payload: &X) -> Arc<X::At<Interval>> {
        let held = payload.held_brackets();
        if !held.certified {
            self.0.set(true);
        }
        held.read
    }
}

/// **Each number's certified ends as an `Interval`**
/// ([`crate::SpanLocate::structure_ends`]), noting where one has none
/// ([`crate::scalar_map::Reads::structure_brackets`]): [`Brackets`] at a
/// scalar that decides and may not certify, where it reads the value part.
pub struct StructureBrackets<'a>(&'a core::cell::Cell<bool>);

impl<'a> StructureBrackets<'a> {
    pub(crate) fn new(missing: &'a core::cell::Cell<bool>) -> Self {
        Self(missing)
    }
}

impl sealed::Sealed for StructureBrackets<'_> {}

impl<T: crate::SpanLocate> Lift<T, Interval> for StructureBrackets<'_> {
    fn of(&self, x: T) -> Interval {
        x.structure_ends().map_or_else(
            || {
                self.0.set(true);
                Interval::from_f64(f64::NAN)
            },
            Interval::from,
        )
    }
}

impl<T: crate::SpanLocate> Walk<T> for StructureBrackets<'_> {
    type To = Interval;
}

/// **A record's numbers, listed in its walk's order**
/// ([`crate::scalar_map::numbers`]): each number kept, at its scalar.
pub(crate) struct Listing<'a, T>(pub(crate) &'a core::cell::RefCell<Vec<T>>);

impl<T> sealed::Sealed for Listing<'_, T> {}

impl<T: Real> Lift<T, T> for Listing<'_, T> {
    fn of(&self, x: T) -> T {
        self.0.borrow_mut().push(x);
        x
    }
}

impl<T: Real> Walk<T> for Listing<'_, T> {
    type To = T;
}

/// **Each number marked as resting on one Zero**
/// ([`crate::Decide::resting_on`]): the walk of a form's data
/// ([`crate::scalar_map::resting_on`]). It moves no number.
pub(crate) struct Resting(pub(crate) crate::MarginDiag);

impl sealed::Sealed for Resting {}

impl<T: crate::Decide> Lift<T, T> for Resting {
    fn of(&self, x: T) -> T {
        x.resting_on(self.0)
    }
}

impl<T: crate::Decide> Walk<T> for Resting {
    type To = T;
}

/// **Each number's slope as one that holds while a gap stays zero**
/// ([`crate::Decide::slope_resting_on`]): the walk of a form's data
/// ([`crate::scalar_map::slope_resting_on`]). It moves no value.
pub(crate) struct SlopeResting<T>(pub(crate) T);

impl<T> sealed::Sealed for SlopeResting<T> {}

impl<T: crate::Decide> Lift<T, T> for SlopeResting<T> {
    fn of(&self, x: T) -> T {
        x.slope_resting_on(self.0)
    }
}

impl<T: crate::Decide> Walk<T> for SlopeResting<T> {
    type To = T;
}

/// **A test's own map as a lift**: the row states the map and answers
/// for what it keeps. A size it does not take to a size panics where it
/// is lifted ([`Size::lifted`](crate::Size::lifted)).
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug)]
pub struct Stated<F>(pub F);

#[cfg(any(test, feature = "test-support"))]
impl<F> sealed::Sealed for Stated<F> {}

#[cfg(any(test, feature = "test-support"))]
impl<T, U, F: Fn(T) -> U> Lift<T, U> for Stated<F> {
    fn of(&self, x: T) -> U {
        (self.0)(x)
    }
}

/// A test's own map is a walk to the scalar it returns: the fixture
/// doors' (each family's `fixture_at`, built in test builds only).
#[cfg(any(test, feature = "test-support"))]
impl<T: Real, U: Real, F: Fn(T) -> U> Walk<T> for Stated<F> {
    type To = U;
}

/// **A test's own fallible map as a lift**: [`Stated`]'s twin for
/// [`TryLift`]: the one way a row hands a `try_lifted` an image the
/// row chooses, such as one off its type's range, to reach the mint
/// that re-reads it.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug)]
pub struct StatedTry<F>(pub F);

#[cfg(any(test, feature = "test-support"))]
impl<F> sealed::Sealed for StatedTry<F> {}

#[cfg(any(test, feature = "test-support"))]
impl<T, U, F: Fn(T) -> Option<U>> TryLift<T, U> for StatedTry<F> {
    fn try_of(&self, x: T) -> Option<U> {
        (self.0)(x)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp)]
mod tests {
    use super::{Bracket, Lift, LowerEnd, TryLift};
    use crate::test_support::RawEnds as _;
    use crate::{Interval, Real, Size};

    /// **`LowerEnd` answers only where the bracket holds one side of
    /// zero**: a point is its own `f64`, a positive bracket its lower end,
    /// a negative one its lower end, and a bracket across zero has none,
    /// so a size crosses only as a size. Red with the straddle answered
    /// (`Size::try_lifted` then panics on `[−1, 2]`'s `−1`).
    #[test]
    fn the_lower_end_answers_on_one_side_of_zero_only() {
        let lo = |x: Interval| LowerEnd.try_of(x);
        assert_eq!(lo(Interval::from_f64(0.5)), Some(0.5), "a point");
        assert_eq!(lo(Interval::from_bounds(0.25, 2.0)), Some(0.25), "positive");
        assert_eq!(
            lo(Interval::from_bounds(-3.0, -1.0)),
            Some(-3.0),
            "negative"
        );
        assert_eq!(lo(Interval::from_bounds(-1.0, 2.0)), None, "across zero");
        // A bracket touching zero: from above it has no image, a point
        // at zero is zero, and from below it answers its negative end.
        assert_eq!(lo(Interval::from_bounds(0.0, 2.0)), None, "from zero up");
        assert_eq!(lo(Interval::from_f64(0.0)), Some(0.0), "zero");
        assert_eq!(
            lo(Interval::from_bounds(-3.0, 0.0)),
            Some(-3.0),
            "up to zero"
        );
        let straddle = Size::new(Interval::from_bounds(-1.0, 2.0)).unwrap();
        assert!(
            straddle.try_lifted(&LowerEnd).is_none(),
            "a straddling size"
        );
        let size = Size::new(Interval::from_bounds(0.25, 2.0)).unwrap();
        assert_eq!(size.try_lifted(&LowerEnd).unwrap().get(), 0.25);
    }

    /// **`Bracket` keeps a value's ends**: the enclosure of a bracket is
    /// that bracket, so a size lifts to a size.
    #[test]
    fn the_bracket_keeps_the_ends() {
        let x = Interval::from_bounds(0.25, 2.0);
        let y = Bracket.of(x);
        assert_eq!((y.lo(), y.hi()), (0.25, 2.0));
        assert_eq!(Size::new(0.5_f64).unwrap().lifted(&Bracket).get().hi(), 0.5);
    }
}
