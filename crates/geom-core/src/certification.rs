//! **The certify half** (the crate README, DL5.3): the value by which
//! construction that runs at every scalar reaches certification through
//! the scalar ([`Real::certified`]).

use core::fmt::Debug;

use crate::real::{CertifiedBounds, Certifies, Real};
use crate::sym::Sym;

/// **A certify half, as a value** (the crate README, DL5.3): the checks
/// of one door with what they read, handed to the scalar
/// ([`Real::certified`]) by construction that runs at every scalar. Its
/// one method is bounded on the certifying traits, so it is no function
/// at a dual, and only the scalar's own impl calls it.
///
/// An impl is written for every scalar (`impl<T: Real>`), and its
/// `run` is the door: it may name any certifying routine.
///
/// ```compile_fail,E0277
/// use geom_core::{Certification, Dual64};
/// struct Half;
/// impl<T: geom_core::Real> Certification<T> for Half {
///     type Record = u32;
///     type Finding = ();
///     fn run(self) -> Result<u32, ()>
///     where
///         T: geom_core::Certifies + geom_core::CertifiedBounds,
///     {
///         Ok(7)
///     }
/// }
/// let _ = <Half as Certification<Dual64>>::run(Half);
/// ```
///
/// ```compile_fail,E0277
/// use geom_core::Certification;
/// struct Half;
/// impl<T: geom_core::Real> Certification<T> for Half {
///     type Record = u32;
///     type Finding = ();
///     fn run(self) -> Result<u32, ()>
///     where
///         T: geom_core::Certifies + geom_core::CertifiedBounds,
///     {
///         Ok(7)
///     }
/// }
/// // Construction at a bare bound cannot run the half either.
/// fn runs<T: geom_core::Decide>() -> Result<u32, ()> {
///     <Half as Certification<T>>::run(Half)
/// }
/// ```
///
/// A record held is opened only on a certifying trait
/// ([`crate::CertifiedEnclosure::held`]), so the construction that holds one
/// cannot read it:
///
/// ```compile_fail,E0308
/// use geom_core::{Certification, Real};
/// struct Half;
/// impl<T: Real> Certification<T> for Half {
///     type Record = u32;
///     type Finding = ();
///     fn run(self) -> Result<u32, ()>
///     where
///         T: geom_core::Certifies + geom_core::CertifiedBounds,
///     {
///         Ok(7)
///     }
/// }
/// fn reads<T: Real>() -> Result<u32, ()> {
///     T::certified(Half)
/// }
/// ```
///
/// ```
/// use geom_core::{Certification, CertifiedEnclosure, Dual64, Interval, Real, Sym, Uncertified};
/// struct Half;
/// impl<T: Real> Certification<T> for Half {
///     type Record = u32;
///     type Finding = ();
///     fn run(self) -> Result<u32, ()>
///     where
///         T: geom_core::Certifies + geom_core::CertifiedBounds,
///     {
///         Ok(7)
///     }
/// }
/// fn builds<T: Real>() -> Result<T::Carries<u32>, ()> {
///     T::certified(Half)
/// }
/// assert_eq!(builds::<f64>(), Ok(7));
/// assert_eq!(builds::<Interval>(), Ok(7));
/// assert_eq!(builds::<Sym<f64>>(), Ok(7));
/// assert_eq!(builds::<Dual64>(), Ok(Uncertified));
/// assert_eq!(builds::<Sym<Dual64>>(), Ok(Uncertified));
/// fn opens<T: CertifiedEnclosure>() -> Result<u32, ()> {
///     Ok(*T::held(&T::certified(Half)?))
/// }
/// assert_eq!(opens::<Sym<Sym<f64>>>(), Ok(7));
/// ```
pub trait Certification<T: Real> {
    /// What the checks certify: the record a certifying scalar holds.
    type Record: Copy + Debug + Send + Sync + 'static;
    /// The checks' refusal.
    type Finding;

    /// Runs the checks.
    ///
    /// # Errors
    ///
    /// The first check that refuses.
    fn run(self) -> Result<Self::Record, Self::Finding>
    where
        T: Certifies + CertifiedBounds;
}

/// **A certify half written at `Sym<T>`, as the half of `T`'s door it
/// is**: the tier certifies exactly where the scalar under it does
/// ([`Certifies`]), so the half runs there and nowhere else.
pub(crate) struct UnderTheTier<D>(pub(crate) D);

impl<T: Real, D: Certification<Sym<T>>> Certification<T> for UnderTheTier<D> {
    type Record = D::Record;
    type Finding = D::Finding;

    fn run(self) -> Result<D::Record, D::Finding>
    where
        T: Certifies + CertifiedBounds,
    {
        self.0.run()
    }
}
