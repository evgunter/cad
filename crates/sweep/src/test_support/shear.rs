//! **A leaned extrusion's oracle: the upright one, cut by sheared planes.**
//!
//! A profile on `z = 0` extruded along `v` is the shear
//! `(x, y, z) → (x + lₓz, y + l_yz, z)`, `l = (vₓ, v_y)/v_z`, of the same
//! profile extruded straight up by `v_z`. The shear's inverse
//! ([`Shear::point`](crate::test_support::shear::Shear::point)) keeps every volume, and takes a plane to a plane with
//! its two sides kept ([`Shear::plane`](crate::test_support::shear::Shear::plane)). So a leaned body cut by a plane, or
//! by a body of plane faces, holds the volume of the upright one cut by the
//! sheared plane or body, whose walls are round and whose lanes share no
//! elliptic arm with the leaned one's.
//!
//! **It keeps no area, angle or distance.** It says nothing of a wall's
//! area, nor of whether a plane near a wall reads tangent or in band, whose
//! distance from the wall the shear changes. It keeps tangency itself. A
//! round hole it makes elliptic.

use std::sync::Arc;

use geom_core::test_support::fixture;
use geom_core::{Bounds, Decide, Point3, Tol, Vec3};
use profile::ValidatedProfile;
use topo::splitting::{SplitPlane, split};
use topo::AtRestPolicy;

use crate::{Extrusion, extrude};

/// The map that stands a leaned extrusion upright (module docs).
#[derive(Clone, Copy, Debug)]
pub struct Shear {
    lean: [f64; 2],
}

/// **A half-space**, the side of a plane its normal points away from: a
/// split's `Below`. The normal need not be unit.
#[derive(Clone, Copy, Debug)]
pub struct HalfSpace {
    /// A point of the plane.
    pub origin: Point3<f64>,
    /// Its normal, out of the half-space.
    pub normal: Vec3<f64>,
}

impl HalfSpace {
    /// The half-space through `origin` that `normal` points out of.
    #[must_use]
    pub fn new(origin: [f64; 3], normal: [f64; 3]) -> Self {
        let ([x, y, z], [a, b, c]) = (origin, normal);
        Self {
            origin: Point3::new(x, y, z),
            normal: Vec3::new(a, b, c),
        }
    }

    /// Its plane as a split takes it.
    #[must_use]
    pub fn split_plane<T: Decide>(&self, tol: Tol) -> SplitPlane<T> {
        let (o, n) = (self.origin, self.normal);
        let at = fixture::<T>;
        topo::test_support::split_plane(
            Point3::new(at(o.x), at(o.y), at(o.z)),
            Vec3::new(at(n.x), at(n.y), at(n.z)),
            tol,
        )
    }
}

impl Shear {
    /// The map that takes the direction `v` upright.
    #[must_use]
    pub fn uprighting(v: [f64; 3]) -> Self {
        Self {
            lean: [v[0] / v[2], v[1] / v[2]],
        }
    }

    /// The image of a point.
    #[must_use]
    pub fn point(&self, p: Point3<f64>) -> Point3<f64> {
        Point3::new(p.x - self.lean[0] * p.z, p.y - self.lean[1] * p.z, p.z)
    }

    /// The image of a half-space, its normal the length the map gives it.
    #[must_use]
    pub fn plane(&self, h: &HalfSpace) -> HalfSpace {
        let n = h.normal;
        HalfSpace {
            origin: self.point(h.origin),
            normal: Vec3::new(n.x, n.y, n.z + n.x * self.lean[0] + n.y * self.lean[1]),
        }
    }

    /// The images of a list of half-spaces.
    #[must_use]
    pub fn planes(&self, all: &[HalfSpace]) -> Vec<HalfSpace> {
        all.iter().map(|h| self.plane(h)).collect()
    }
}

/// `profile` extruded along `v`, and the upright extrusion that the shear
/// takes it to, each finished.
///
/// # Panics
///
/// Where either does not build or finish.
pub fn twins<T: Decide + AtRestPolicy>(
    profile: &ValidatedProfile<T>,
    v: [f64; 3],
    tol: Tol,
) -> [Arc<T::Finished>; 2] {
    let along = |[x, y, z]: [f64; 3]| {
        let v = Vec3::new(fixture(x), fixture(y), fixture(z));
        let built = extrude(profile, Extrusion::Vector(v), tol)
            .unwrap_or_else(|e| panic!("the extrusion along ({x}, {y}, {z}): {e}"));
        topo::take::<T>(&Arc::new(built.body), tol)
            .unwrap_or_else(|e| panic!("the extrusion along ({x}, {y}, {z}): {e}"))
    };
    [along(v), along([0.0, 0.0, v[2]])]
}

/// **The body that half-spaces bound**: their intersection inside the box
/// `within`, cut from it one plane at a time. Half-spaces that bound a body
/// clear of the box's faces give the body itself.
///
/// # Panics
///
/// Where a cut refuses, or leaves nothing.
#[must_use]
pub fn body_of_planes<T: Decide + AtRestPolicy + Bounds>(
    all: &[HalfSpace],
    within: [(f64, f64); 3],
    tol: Tol,
) -> T::Finished {
    let [x, y, z] = within;
    let start = topo::test_support::finished("the box", super::brick::<T>(x, y, z, tol), tol);
    all.iter().fold(start, |body, h| {
        let cut = split(&body, &h.split_plane(tol), tol)
            .unwrap_or_else(|e| panic!("the cut by {h:?}: {e}"));
        match cut.below {
            topo::splitting::SplitPart::Body(part) => part,
            topo::splitting::SplitPart::Empty => panic!("nothing is left inside {h:?}"),
        }
    })
}
