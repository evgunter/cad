//! **The bracket half**: the value by which code that holds a scalar's
//! bracket reads its value channel's ([`Bounds::on_value`]).

use crate::real::{Bounds, Real};
use crate::sym::Sym;

/// **A reading of brackets on a value channel, as a value**, handed to
/// the scalar ([`Bounds::on_value`]) by code that already holds the
/// scalar's own bracket. `V` is that scalar's [`Real::Value`], which
/// brackets wherever the scalar does; its one method's clause says so to
/// the reading, and only the scalar's own impl calls it.
///
/// ```
/// use geom_core::{BracketHalf, Bounds, Dual64, Interval, Real, Sym};
/// struct High<V>(V);
/// impl<V: Real> BracketHalf<V> for High<V> {
///     type Out = Option<f64>;
///     fn run(self) -> Option<f64>
///     where
///         V: Bounds,
///     {
///         self.0.ends().map(|e| e.hi())
///     }
/// }
/// fn high<T: Bounds>(x: T) -> Option<f64> {
///     T::on_value(High(x.without_tangent()))
/// }
/// assert_eq!(high(2.0), Some(2.0));
/// assert_eq!(high(Interval::from_f64(2.0)), Some(2.0));
/// assert_eq!(high(Dual64::new(2.0, 3.0)), Some(2.0));
/// assert_eq!(high(Sym::<Dual64>::from_f64(2.0)), Some(2.0));
/// ```
///
/// Code that holds no bracket of its own reaches none this way:
///
/// ```compile_fail,E0277
/// use geom_core::{BracketHalf, Bounds, Decide, Real};
/// struct High<V>(V);
/// impl<V: Real> BracketHalf<V> for High<V> {
///     type Out = Option<f64>;
///     fn run(self) -> Option<f64>
///     where
///         V: Bounds,
///     {
///         self.0.ends().map(|e| e.hi())
///     }
/// }
/// fn high<T: Decide>(x: T) -> Option<f64> {
///     <High<T::Value> as BracketHalf<T::Value>>::run(High(x.without_tangent()))
/// }
/// ```
pub trait BracketHalf<V: Real> {
    /// What the reading leaves.
    type Out;

    /// Runs the reading.
    fn run(self) -> Self::Out
    where
        V: Bounds;
}

/// **A bracket half written at `Sym<V>`, as the half of `V`'s door it
/// is**: the tier's bracket is the bracket of the scalar under it.
pub(crate) struct UnderTheTier<H>(pub(crate) H);

impl<V: Real, H: BracketHalf<Sym<V>>> BracketHalf<V> for UnderTheTier<H> {
    type Out = H::Out;

    fn run(self) -> H::Out
    where
        V: Bounds,
    {
        self.0.run()
    }
}
