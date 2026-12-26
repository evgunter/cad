//! **A reflection across a plane**, [`Reflection`]: the one improper
//! isometry the kernel acts with, held as its construction made it. It is
//! what [`RigidMotion::reflected_by`](super::RigidMotion::reflected_by)
//! takes, so no map that scales or shears reaches a frame.

use crate::linalg::frame::{FrameError, mirror_across_plane, mirror_across_unit_plane};
use crate::linalg::{Affine3, Point3, UnitVec3, Vec3};
use crate::predicate::Decide;
use crate::real::Real;
use crate::tolerance::Tol;

/// A reflection across a plane, minted from the plane's point and normal
/// ([`Reflection::across`], [`Reflection::across_unit`]): its linear part
/// is a Householder matrix, determinant `−1`, so no rigid motion is one,
/// and the field is private, so no other map is one either:
///
/// ```compile_fail,E0451
/// use geom_core::{Affine3, Reflection};
/// fn stretch(map: Affine3<f64>) -> Reflection<f64> {
///     Reflection { map }
/// }
/// ```
#[derive(Clone, Copy, Debug, crate::MapScalar)]
pub struct Reflection<T: Real> {
    map: Affine3<T>,
}

impl<T: Decide> Reflection<T> {
    /// The reflection across the plane through `point` with normal
    /// `normal` (of any nonzero length).
    ///
    /// # Errors
    ///
    /// [`mirror_across_plane`]'s: a normal whose length is not
    /// definitely nonzero and finite, or a tolerance with no band.
    pub fn across(point: Point3<T>, normal: Vec3<T>, tol: Tol) -> Result<Self, FrameError> {
        mirror_across_plane(point, normal, tol).map(|map| Self { map })
    }
}

impl<T: Real> Reflection<T> {
    /// The reflection across the plane through `point` with the decided
    /// unit normal `normal`.
    #[must_use]
    pub fn across_unit(point: Point3<T>, normal: UnitVec3<T>) -> Self {
        Self {
            map: mirror_across_unit_plane(point, normal),
        }
    }

    /// The affine map.
    #[must_use]
    pub fn to_affine(&self) -> Affine3<T> {
        self.map
    }

    /// **`direction` reflected**: its stored vector through the linear
    /// part, as [`RigidMotion::turn`](super::RigidMotion::turn) carries one
    /// through a rotation. The image points where the plane's mirror does,
    /// for whatever length the vector has, so nothing is measured.
    #[must_use]
    pub fn turn(&self, direction: UnitVec3<T>) -> UnitVec3<T> {
        UnitVec3::along(self.map.linear * direction.stored())
    }
}
