//! **A record's every scalar, carried to another scalar by one total
//! map** (DUAL-DESIGN DL3's copy-out: a body at a dual is copied out as
//! a body at its base scalar by the one map every stored record
//! derives).
//!
//! [`MapScalar<T>`] is a record at scalar `T` rebuilt at scalar `U`:
//! every scalar it holds crossed by a sealed [`Lift`], every structure
//! kept. It is total by the compiler, two ways:
//!
//! - **derived** (`#[derive(MapScalar)]`): every field is bound by
//!   pattern and rebuilt; a field whose type names `T` goes through its
//!   own map, so a field added to the type is mapped the day it is
//!   added, and one whose type has no map does not compile;
//! - **written by hand** where a record does not cross as itself (an
//!   edge, a chart row: their certificates are earned at the target,
//!   never carried): the impl destructures every field by name with no
//!   `..`, so a field added there does not compile until it is mapped
//!   or dropped by name.
//!
//! A certificate-kind type has no map, so a field holding one does not
//! cross by type:
//!
//! ```compile_fail,E0277
//! use geom_core::scalar_map::MapScalar;
//! fn crosses<X: MapScalar<f64>>() {}
//! crosses::<geom_core::real::Uncertified>();
//! ```
//!
//! **Sharing is kept** ([`Mapping::shared`]): an `Arc` the source holds
//! twice is mapped once and held twice by the image, so a reader that
//! names a payload by its address (one spline payload under two
//! surface slots, `geom::Surface::same_content_by`) reads the image as
//! it read the source.
//!
//! The families that already crossed scalars by their own doors
//! (`geom::Curve3::map_scalar`, `geom::Surface::map_scalar`, the NURBS
//! nets', a chart row's image) are this map's leaves: their impls of
//! [`MapScalar`] call those doors, through [`Mapping::shared`] where
//! the family holds an `Arc`.
//!
//! **What it is at each scalar** (the lift the caller hands in): at a
//! scalar that carries no tangent (`f64`, [`crate::Interval`],
//! [`crate::Probe`]) read down to [`crate::Real::Value`] it is the
//! identity on every scalar, and a copy only of the structure; at a dual
//! it is the value channel ([`crate::Real::without_tangent`]), bit for
//! bit; at [`crate::Sym`] the value is `Sym<T::Value>`, node for node.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

use crate::Real;
use crate::lift::Lift;

/// **A record at scalar `T`, rebuilt at any scalar `U`** (the module
/// docs). Derive it (`#[derive(MapScalar)]`) or write it with every
/// field destructured by name.
pub trait MapScalar<T: Real> {
    /// The record at scalar `U`.
    type At<U: Real>: 'static;

    /// This record with every scalar crossed by `by`'s lift, every
    /// structure kept, every `Arc` it shares with another record mapped
    /// once.
    fn map_scalar<U: Real>(&self, by: &mut Mapping<'_, T, U>) -> Self::At<U>;
}

/// **One map in progress**: the lift every scalar crosses by, and the
/// image of every `Arc` already mapped, so that two holders of one
/// payload hold one image.
pub struct Mapping<'l, T, U> {
    lift: &'l dyn Lift<T, U>,
    /// Keyed by the source payload's address and the image's type. The
    /// source is borrowed for the whole map, so no address is reused
    /// while it is held here.
    shared: HashMap<(usize, TypeId), Box<dyn Any>>,
}

impl<'l, T: Real, U: Real> Mapping<'l, T, U> {
    /// A map by `lift`, nothing shared yet.
    #[must_use]
    pub fn new(lift: &'l dyn Lift<T, U>) -> Self {
        Self {
            lift,
            shared: HashMap::new(),
        }
    }

    /// `x` at `U`.
    pub fn scalar(&self, x: T) -> U {
        self.lift.of(x)
    }

    /// **The image of a shared payload**: `map` of it the first time
    /// this map meets `source`, and the same `Arc` every time after.
    pub fn shared<X, Y: 'static>(
        &mut self,
        source: &Arc<X>,
        map: impl FnOnce(&X, &mut Self) -> Y,
    ) -> Arc<Y> {
        let key = (Arc::as_ptr(source).cast::<()>() as usize, TypeId::of::<Y>());
        if let Some(image) = self
            .shared
            .get(&key)
            .and_then(|b| b.downcast_ref::<Arc<Y>>())
        {
            return Arc::clone(image);
        }
        let image = Arc::new(map(source, self));
        self.shared.insert(key, Box::new(Arc::clone(&image)));
        image
    }
}

/// The map is the lift it carries, so a family's own door takes it.
impl<T, U> crate::lift::sealed::Sealed for Mapping<'_, T, U> {}
impl<T: Real, U: Real> Lift<T, U> for Mapping<'_, T, U> {
    fn of(&self, x: T) -> U {
        self.lift.of(x)
    }
}

/// A scalar is its own record: the lift's image.
impl<T: Real> MapScalar<T> for T {
    type At<U: Real> = U;
    fn map_scalar<U: Real>(&self, by: &mut Mapping<'_, T, U>) -> U {
        by.scalar(*self)
    }
}

impl<T: Real, X: MapScalar<T>> MapScalar<T> for Option<X> {
    type At<U: Real> = Option<X::At<U>>;
    fn map_scalar<U: Real>(&self, by: &mut Mapping<'_, T, U>) -> Self::At<U> {
        self.as_ref().map(|x| x.map_scalar(by))
    }
}

impl<T: Real, X: MapScalar<T>> MapScalar<T> for Vec<X> {
    type At<U: Real> = Vec<X::At<U>>;
    fn map_scalar<U: Real>(&self, by: &mut Mapping<'_, T, U>) -> Self::At<U> {
        self.iter().map(|x| x.map_scalar(by)).collect()
    }
}

// No impl for `Box`: it is `#[fundamental]`, so a scalar could be a
// `Box` downstream and the scalar's own impl above would overlap. A
// boxed field is mapped by its record's hand-written impl.

/// An `Arc` maps once per payload ([`Mapping::shared`]).
impl<T: Real, X: MapScalar<T>> MapScalar<T> for Arc<X> {
    type At<U: Real> = Arc<X::At<U>>;
    fn map_scalar<U: Real>(&self, by: &mut Mapping<'_, T, U>) -> Self::At<U> {
        by.shared(self, |x, by| x.map_scalar(by))
    }
}

impl<T: Real, X: MapScalar<T>, const N: usize> MapScalar<T> for [X; N] {
    type At<U: Real> = [X::At<U>; N];
    fn map_scalar<U: Real>(&self, by: &mut Mapping<'_, T, U>) -> Self::At<U> {
        core::array::from_fn(|i| self[i].map_scalar(by))
    }
}

impl<T: Real, A: MapScalar<T>, B: MapScalar<T>> MapScalar<T> for (A, B) {
    type At<U: Real> = (A::At<U>, B::At<U>);
    fn map_scalar<U: Real>(&self, by: &mut Mapping<'_, T, U>) -> Self::At<U> {
        let (a, b) = self;
        (a.map_scalar(by), b.map_scalar(by))
    }
}

impl<T: Real, A: MapScalar<T>, B: MapScalar<T>, C: MapScalar<T>> MapScalar<T> for (A, B, C) {
    type At<U: Real> = (A::At<U>, B::At<U>, C::At<U>);
    fn map_scalar<U: Real>(&self, by: &mut Mapping<'_, T, U>) -> Self::At<U> {
        let (a, b, c) = self;
        (a.map_scalar(by), b.map_scalar(by), c.map_scalar(by))
    }
}

/// A direction crosses by its own door ([`crate::UnitVec3::map_scalar`]),
/// which says what it is between witness kinds.
impl<T: Real> MapScalar<T> for crate::UnitVec3<T> {
    type At<U: Real> = crate::UnitVec3<U>;
    fn map_scalar<U: Real>(&self, by: &mut Mapping<'_, T, U>) -> Self::At<U> {
        let by = &*by;
        (*self).map_scalar(|x| by.scalar(x))
    }
}

/// A placement crosses by its own door ([`crate::RigidMotion::map_scalar`]).
impl<T: Real> MapScalar<T> for crate::RigidMotion<T> {
    type At<U: Real> = crate::RigidMotion<U>;
    fn map_scalar<U: Real>(&self, by: &mut Mapping<'_, T, U>) -> Self::At<U> {
        let by = &*by;
        (*self).map_scalar(|x| by.scalar(x))
    }
}

/// `x` at `U` through `lift`: a fresh [`Mapping`] over one record.
pub fn mapped<T: Real, U: Real, X: MapScalar<T>>(x: &X, lift: &dyn Lift<T, U>) -> X::At<U> {
    x.map_scalar(&mut Mapping::new(lift))
}

/// **Every scalar `x` holds, in its map's order, each as its `Debug`**
/// (an `f64`'s round-trips its bits but for a NaN's payload): a typed
/// reading of a record's stored numbers, total as the map is, for a row
/// that compares two records field by field.
#[cfg(any(test, feature = "test-support"))]
pub fn stored_numbers<T: Real, X: MapScalar<T>>(x: &X) -> Vec<String> {
    let seen = core::cell::RefCell::new(Vec::new());
    let record = crate::lift::Stated(|t: T| {
        seen.borrow_mut().push(format!("{t:?}"));
        t
    });
    let _ = x.map_scalar(&mut Mapping::new(&record));
    seen.into_inner()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp)]
mod tests {
    use super::{MapScalar, Mapping};
    use crate::{Dual64, Point3, Real};
    use std::sync::Arc;

    #[derive(crate::MapScalar, Clone, Debug)]
    struct Held<T: Real> {
        at: Point3<T>,
        weight: T,
        span: (T, T),
        name: &'static str,
        shared: [Arc<Vec<T>>; 2],
    }

    /// **A dual record's image is its value channel, bit for bit, with
    /// its sharing kept**: one `Arc` held twice maps once. Red with the
    /// `Arc` impl mapping each holder afresh (`Arc::ptr_eq` on the
    /// image), or with any field read off the tangent.
    #[test]
    fn a_dual_record_maps_to_its_value_channel_sharing_kept() {
        let net = Arc::new(vec![Dual64::new(0.1, 7.0), Dual64::new(-2.5, 1.0)]);
        let held = Held {
            at: Point3::new(
                Dual64::new(1.0, 2.0),
                Dual64::new(f64::MIN_POSITIVE, -1.0),
                Dual64::new(-0.0, 3.0),
            ),
            weight: Dual64::new(3.25, 9.0),
            span: (Dual64::new(0.5, 1.0), Dual64::new(f64::INFINITY, 0.0)),
            name: "kept",
            shared: [Arc::clone(&net), net],
        };
        let lift = crate::lift::Tangentless(|d: Dual64| d.without_tangent());
        let image: Held<f64> = held.map_scalar(&mut Mapping::new(&lift));
        assert_eq!(image.at.x.to_bits(), 1.0f64.to_bits(), "a point's x");
        assert_eq!(
            image.at.y.to_bits(),
            f64::MIN_POSITIVE.to_bits(),
            "a subnormal-adjacent y"
        );
        assert_eq!(image.at.z.to_bits(), (-0.0f64).to_bits(), "a signed zero");
        assert_eq!(image.weight, 3.25, "a bare scalar");
        assert_eq!(image.span.1, f64::INFINITY, "a pair's second");
        assert_eq!(image.name, "kept", "a field with no scalar is cloned");
        assert!(
            Arc::ptr_eq(&image.shared[0], &image.shared[1]),
            "one payload, one image"
        );
        assert_eq!(*image.shared[0], vec![0.1, -2.5], "the payload's values");
    }
}
