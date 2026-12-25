//! **At which scalar a reader takes what a body stores.**
//!
//! A reading of a face gathers what the body stores (points, carriers with
//! their spans and turns, surfaces) and then decides about it. What it
//! decides is a selection, taken on the values alone (the `geom-core`
//! README, DL5.3), so a reading whose answer holds no scalar gathers
//! [`AsValue`] and decides at [`Real::Value`]. One whose answer is a
//! number of the model (a hit's parameter, a cut) gathers [`AsStored`]. The
//! gathering code is one, generic over the two.
//!
//! Where the scalar is its own value the two are one: a curve and a surface
//! are borrowed ([`geom_core::Real::view`]) and nothing is copied for the
//! value's sake.

use geom::{Curve3, Surface};
use geom_brep::SpanTurn;
use geom_core::scalar_map::MapScalar;
use geom_core::{Point3, Real, ValueView, Vec3};

/// The scalar a reading of a body at `T` is taken at (module docs). A
/// reader that decides asks `At: Decide`.
pub(crate) trait ReadAs<T: Real> {
    /// The scalar read at.
    type At: Real;

    /// A number.
    fn scalar(x: T) -> Self::At;

    /// An edge's carrier.
    fn curve(x: &Curve3<T>) -> ValueView<'_, Curve3<Self::At>>;

    /// A face's surface.
    fn surface(x: &Surface<T>) -> ValueView<'_, Surface<Self::At>>;

    /// An edge's turn.
    fn turn(x: SpanTurn<T>) -> SpanTurn<Self::At>;

    /// A point.
    fn point(x: Point3<T>) -> Point3<Self::At> {
        x.map(Self::scalar)
    }

    /// A vector.
    fn vec(x: Vec3<T>) -> Vec3<Self::At> {
        x.map(Self::scalar)
    }

    /// An edge's span.
    fn span((t0, t1): (T, T)) -> (Self::At, Self::At) {
        (Self::scalar(t0), Self::scalar(t1))
    }
}

/// As the body stores it, with any tangent.
pub(crate) enum AsStored {}

/// On the value channel.
pub(crate) enum AsValue {}

impl<T: Real> ReadAs<T> for AsStored {
    type At = T;

    fn scalar(x: T) -> T {
        x
    }

    fn curve(x: &Curve3<T>) -> ValueView<'_, Curve3<T>> {
        ValueView::Same(x)
    }

    fn surface(x: &Surface<T>) -> ValueView<'_, Surface<T>> {
        ValueView::Same(x)
    }

    fn turn(x: SpanTurn<T>) -> SpanTurn<T> {
        x
    }
}

impl<T: Real> ReadAs<T> for AsValue {
    type At = T::Value;

    fn scalar(x: T) -> T::Value {
        x.without_tangent()
    }

    fn curve(x: &Curve3<T>) -> ValueView<'_, Curve3<T::Value>> {
        x.value_view()
    }

    fn surface(x: &Surface<T>) -> ValueView<'_, Surface<T::Value>> {
        x.value_view()
    }

    fn turn(x: SpanTurn<T>) -> SpanTurn<T::Value> {
        MapScalar::projected(&x)
    }
}
