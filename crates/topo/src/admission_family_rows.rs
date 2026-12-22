//! **The admission floor's family at the ray's reach site**: the row
//! calls [`crate::solid_contain::reach_reading`], the formula
//! `reach_margin` decides on, at `f64` and at `Interval`, for a ray from
//! a corner of the session box to a sphere through it, and holds each length it reads (the incidence, the
//! rise, the passage's clearance and the lengths its rounding is read
//! at) within the admission floor of both ends of the enclosure (the
//! geom-core README, "Float rounding"). The harness is shared
//! ([`test_utils::admission`]); the same family on carriers the reach
//! door admits is printed beside it, not held.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::tolerance::{
    ADMISSION_FLOOR, DEFAULT_K, SESSION_BOX_DIAGONAL, SESSION_BOX_EXTENT, rounding_reach,
};
use geom_core::{Bounds, Decide, Interval, Point3, Real, UNIT_ROUNDOFF, Vec3};
use test_utils::admission::{
    Draw, Floor, Held, Reading, V, at_corners, family, in_the_box, up_to_the_box, within_the_reach,
};

use crate::solid_contain::reach_reading;

fn floor() -> Floor {
    Floor {
        extent: SESSION_BOX_EXTENT,
        diagonal: SESSION_BOX_DIAGONAL,
        roundoff: UNIT_ROUNDOFF,
        floor: ADMISSION_FLOOR,
    }
}

fn point<T: Real>(v: V) -> Point3<T> {
    Point3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
}

fn vector<T: Real>(v: V) -> Vec3<T> {
    Vec3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
}

/// **A ray's reach against a sphere** (`reach_margin`; a root it reads
/// is a curved analytic carrier's, a plane's crossing is read by the
/// face alone): the sphere through the corner `p`, of radius `l1`, its
/// centre `l1` along `−b`; the ray from `q = p − l0·a` along `a`, its
/// root at advance `l0` (the corner) and the met span `[0, l0/2]` read
/// at advance zero. The chart normal is the carrier's own
/// ([`geom_brep::implicit_gradient`]) at the root.
fn sphere_reach<T: Decide>(d: &Draw) -> Vec<T> {
    let [l0, l1, _] = d.lengths;
    let (a, b) = (
        Vec3::new(d.a[0], d.a[1], d.a[2]),
        Vec3::new(d.b[0], d.b[1], d.b[2]),
    );
    let p = point::<f64>(d.p);
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(p - b * l1, b, b.orthonormal_basis().0),
        radius: geom::Radius::fixture(l1, geom_core::Tol::witness()),
    };
    let surface: Surface<T> = sphere.map_scalar(geom_core::lift::Stated(T::from_f64));
    let q = p - a * l0;
    let (q, dir) = (point::<T>([q.x, q.y, q.z]), vector::<T>(d.a));
    let root = T::from_f64(l0);
    let n = geom_brep::implicit_gradient(&surface, q + dir * root);
    let r = reach_reading(
        &surface,
        (q, dir),
        n,
        (root, T::zero(), (T::zero(), root * T::from_f64(0.5))),
    );
    vec![r.incidence, r.rise, r.clearance, r.terms]
}

fn reads(d: &Draw) -> Vec<Reading> {
    sphere_reach::<f64>(d)
        .into_iter()
        .zip(sphere_reach::<Interval>(d))
        .map(|(value, e)| Reading {
            value,
            lo: e.lo(),
            hi: e.hi(),
        })
        .collect()
}

/// **The ray's reach family holds the floor at the diagonal**, read by
/// its site's own formula; it prints its worst reading in `u·D`, and its
/// worst on carriers the reach door admits beside it.
#[test]
fn the_ray_reach_family_holds_its_reading_within_the_floor_at_the_diagonal() {
    let f = floor();
    let lengths = |rng: &mut test_utils::fuzz::Rng| {
        // The passage within the sphere's diameter of it: a margin read
        // where the ray meets the carrier, not a residual far off it.
        let radius = rng.log_uniform(1e-3, 1e3);
        [radius * rng.range(0.01, 1.0), radius, 0.0]
    };
    // The lengths the margin's arithmetic reads, and the clearance, are
    // held. The incidence and the rise are printed: they divide by the
    // carrier's least radius of curvature (`residual / radius`), outside
    // the rule's form, and the margin keeps its charge
    // (`reach_margin`, `bare-rounding: re-pose`).
    let held = |d: &Draw| reads(d).into_iter().skip(2).collect::<Vec<_>>();
    let printed = |d: &Draw| reads(d).into_iter().take(2).collect::<Vec<_>>();
    family(
        &f,
        "ray_reach clearance, terms",
        Held::ToTheBudget,
        lengths,
        |rng, l| at_corners(&f, rng, l),
        held,
    );
    family(
        &f,
        "ray_reach incidence, rise",
        Held::Printed,
        lengths,
        |rng, l| at_corners(&f, rng, l),
        printed,
    );
    let r = rounding_reach(test_utils::least_eps(), DEFAULT_K);
    family(
        &f,
        "ray_reach within the reach",
        Held::Printed,
        lengths,
        |rng, l| within_the_reach(r, rng, l),
        reads,
    );
    family(
        &f,
        "ray_reach clearance, terms in the box",
        Held::Printed,
        up_to_the_box(&f, lengths),
        |rng, l| in_the_box(&f, rng, l),
        held,
    );
}
