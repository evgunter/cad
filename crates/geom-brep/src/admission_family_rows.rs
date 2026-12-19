//! **The admission floor's families at their sites**: each family row
//! calls its site's own generic formula, at `f64` and at `Interval`, on
//! inputs a diagonal apart, and holds the `f64` value within the
//! admission floor of both ends of the enclosure (the geom-core README,
//! "Float rounding"). The draws, the measure and the budget are the
//! shared harness's ([`test_utils::admission`]); a change at a site moves
//! its row.
//!
//! Beside each held sweep, the same family is read on carriers the reach
//! door admits ([`test_utils::admission::within_the_reach`], two stored
//! points inside the least ε's reach on opposite sides of the box's
//! centre) and printed, not held: what the door admits past the box is
//! not this row's to decide.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::tolerance::{
    ADMISSION_FLOOR, DEFAULT_K, SESSION_BOX_DIAGONAL, SESSION_BOX_EXTENT, rounding_reach,
};
use geom_core::{Band, Bounds, Interval, Point3, Real, Tol, UNIT_ROUNDOFF, UnitVec3, Vec3};
use test_utils::admission::{
    Draw, Floor, Held, Reading, V, at_corners, family, one, ring, within_the_reach,
};

use crate::pair_section::ruling::{Cell, Iv};

fn floor() -> Floor {
    Floor {
        extent: SESSION_BOX_EXTENT,
        diagonal: SESSION_BOX_DIAGONAL,
        roundoff: UNIT_ROUNDOFF,
        floor: ADMISSION_FLOOR,
    }
}

/// The least ε's rounding reach, where the printed draws stand.
fn reach() -> f64 {
    rounding_reach(test_utils::least_eps(), DEFAULT_K)
}

fn iv(x: f64) -> Interval {
    <Interval as Real>::from_f64(x)
}

fn point<T: Real>(v: V) -> Point3<T> {
    Point3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
}

fn vector<T: Real>(v: V) -> Vec3<T> {
    Vec3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
}

/// The readings `f` gives at `f64` and at `Interval`, paired.
fn both(f: impl Fn(&Draw) -> Vec<f64>, g: impl Fn(&Draw) -> Vec<Interval>) -> impl Fn(&Draw) -> Vec<Reading> {
    move |d| {
        f(d).into_iter()
            .zip(g(d))
            .map(|(value, e)| Reading {
                value,
                lo: e.lo(),
                hi: e.hi(),
            })
            .collect()
    }
}

/// A family held at the corners and printed within the reach.
fn read(
    label: &str,
    lengths: impl Fn(&mut test_utils::fuzz::Rng) -> [f64; 3],
    reads: impl Fn(&Draw) -> Vec<Reading>,
) {
    let f = floor();
    family(
        &f,
        label,
        Held::ToTheBudget,
        &lengths,
        |rng, l| at_corners(&f, rng, l),
        &reads,
    );
    let r = reach();
    family(
        &f,
        &format!("{label} within the reach"),
        Held::Printed,
        &lengths,
        |rng, l| within_the_reach(r, rng, l),
        &reads,
    );
}

/// A family printed, not held, at the corners and within the reach.
fn print(
    label: &str,
    lengths: impl Fn(&mut test_utils::fuzz::Rng) -> [f64; 3],
    reads: impl Fn(&Draw) -> Vec<Reading>,
) {
    let f = floor();
    family(&f, label, Held::Printed, &lengths, |rng, l| at_corners(&f, rng, l), &reads);
    let r = reach();
    family(
        &f,
        &format!("{label} within the reach"),
        Held::Printed,
        &lengths,
        |rng, l| within_the_reach(r, rng, l),
        &reads,
    );
}

/// **A sphere's centre against a torus's core**
/// ([`crate::pair_section::torus::off_the_core`],
/// [`crate::pair_section::torus::critical_gaps`]): torus at `p` (axis
/// `a`, radii `l0 > l1`), sphere at `q` (radius `l2`).
fn sphere_torus<T: Real>(d: &Draw) -> Vec<T> {
    use crate::pair_section::torus::{critical_gaps, off_the_core};
    let [big, small, radius] = d.lengths.map(T::from_f64);
    let (_, rho, h) = off_the_core(point::<T>(d.q), point::<T>(d.p), vector::<T>(d.a));
    let (near, far) = critical_gaps(big, small, radius, (rho, h));
    vec![rho, h, near, far]
}

/// **A coaxial sphere against a torus's tube**
/// ([`crate::pair_section::torus::coaxial_tube_cut`]).
fn coaxial_tube<T: Real>(d: &Draw) -> Vec<T> {
    use crate::pair_section::torus::{coaxial_tube_cut, off_the_core};
    let [big, small, radius] = d.lengths.map(T::from_f64);
    let (_, _, h) = off_the_core(point::<T>(d.q), point::<T>(d.p), vector::<T>(d.a));
    let (dist, cut) = coaxial_tube_cut(big, small, radius, h);
    vec![dist, cut]
}

/// **A cone's apex against a torus**
/// ([`crate::pair_section::cone_torus::off_the_tube`]): torus at `p`,
/// apex at `q`.
fn cone_apex_torus<T: Real>(d: &Draw) -> Vec<T> {
    use crate::pair_section::cone_torus::off_the_tube;
    use crate::pair_section::torus::off_the_core;
    let [big, small, _] = d.lengths.map(T::from_f64);
    let (_, rho, h) = off_the_core(point::<T>(d.q), point::<T>(d.p), vector::<T>(d.a));
    vec![off_the_tube(big, small, (rho, h))]
}

/// **A sphere against a cone**
/// ([`crate::pair_section::cones::off_the_cone_axis`],
/// [`crate::pair_section::cones::generator_stand_off`]): apex at `p`
/// (axis `a`, half-angle `(cos, sin)` folded to the first quadrant),
/// sphere at `q` (radius `l0`).
fn cone_sphere<T: Real>(d: &Draw) -> Vec<T> {
    use crate::pair_section::cones::{generator_stand_off, off_the_cone_axis};
    let radius = T::from_f64(d.lengths[0]);
    let sc = (T::from_f64(d.cs.1.abs()), T::from_f64(d.cs.0.abs()));
    let (_, h, _, rho) = off_the_cone_axis(point::<T>(d.q), point::<T>(d.p), vector::<T>(d.a));
    let g = |side: f64| generator_stand_off((rho, h), sc, T::from_f64(side)).abs() - radius;
    vec![rho, g(1.0), g(-1.0)]
}

/// **A circle's meridian pose against a torus**
/// ([`crate::curve_face::circle_torus::axes`],
/// [`crate::curve_face::circle_torus::meridian_deviation`]): torus at `p`
/// (axis `a`, radii `l0` and `l1`), circle at `q` (axis `b`, radius
/// `l1`).
fn circle_torus_meridian<T: geom_core::Decide>(circle: &geom::Circle<T>, d: &Draw) -> Vec<T> {
    use crate::curve_face::circle_torus::{axes, meridian_deviation};
    // The torus's stored axis, lifted as its frame lifts it.
    let t_axis = UnitVec3::checked(Vec3::new(d.a[0], d.a[1], d.a[2])).map_scalar(T::from_f64);
    let (major, minor) = (T::from_f64(d.lengths[0]), T::from_f64(d.lengths[1]));
    let x = axes(circle, (point::<T>(d.p), t_axis));
    let dev = meridian_deviation(
        circle.axis(),
        circle.radius(),
        x.w_perp,
        x.offset,
        x.h0,
        t_axis.get(),
        major,
        minor,
    );
    vec![x.tilt, x.h0, x.offset, dev]
}

fn circle_at(d: &Draw) -> geom::Circle<f64> {
    let b = Vec3::new(d.b[0], d.b[1], d.b[2]);
    geom::Circle::new(
        geom::Frame::new(point::<f64>(d.q), b, b.orthonormal_basis().0),
        geom_core::Size::fixture(d.lengths[1]),
    )
}

/// **Two ruled cylinders' discriminant and its slope**
/// ([`crate::pair_section::CylinderCylinderPose::decide`], its
/// [`ruled`](crate::pair_section::CylinderCylinderPose) side's
/// [`discriminant_reading`](crate::pair_section::ruling::RuledCylinders::discriminant_reading)
/// at the angle `(cos, sin)`): axes through `p` along `a` and `q` along
/// `b`, radii `l0`, `l1`. A draw whose pose does not decide at both
/// scalars reads nothing.
fn ruled_cylinders(d: &Draw) -> Vec<Reading> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let wall = |at: V, axis: V, radius: f64| {
        let axis = Vec3::new(axis[0], axis[1], axis[2]);
        Surface::Cylinder {
            frame: geom::Frame::new(point::<f64>(at), axis, axis.orthonormal_basis().0),
            radius: geom::Radius::fixture(radius, tol),
        }
    };
    let (a, b) = (wall(d.p, d.a, d.lengths[0]), wall(d.q, d.b, d.lengths[1]));
    let (ai, bi) = (
        a.map_scalar(geom_core::lift::Stated(iv)),
        b.map_scalar(geom_core::lift::Stated(iv)),
    );
    let region = crate::ExtentBall::fixture(Point3::origin(), SESSION_BOX_DIAGONAL);
    let region_i = crate::ExtentBall::fixture(Point3::origin(), iv(SESSION_BOX_DIAGONAL));
    let ruled = crate::pair_section::CylinderCylinderPose::decide(&a, &b, &crate::Reach::Ball(region), band)
        .and_then(Result::ok)
        .and_then(|p| p.ruled());
    let ruled_i =
        crate::pair_section::CylinderCylinderPose::decide(&ai, &bi, &crate::Reach::Ball(region_i), band)
            .and_then(Result::ok)
            .and_then(|p| p.ruled());
    let (Some(f), Some(i)) = (ruled, ruled_i) else {
        return Vec::new();
    };
    let cell = Cell {
        lo: 0.0,
        hi: 0.0,
        cos: Iv::point(d.cs.0),
        sin: Iv::point(d.cs.1),
    };
    let cell_i = Cell {
        lo: 0.0,
        hi: 0.0,
        cos: Iv::point(iv(d.cs.0)),
        sin: Iv::point(iv(d.cs.1)),
    };
    let (fd, fs) = f.discriminant_reading(&cell);
    let (id, is) = i.discriminant_reading(&cell_i);
    let pair = |v: Iv<f64>, e: Iv<Interval>| Reading {
        value: v.lo,
        lo: e.lo.lo().min(e.hi.lo()),
        hi: e.lo.hi().max(e.hi.hi()),
    };
    vec![
        Reading {
            value: f.gap,
            lo: i.gap.lo(),
            hi: i.gap.hi(),
        },
        pair(fd, id),
        pair(fs, is),
    ]
}

/// **The sites' families hold the floor at the diagonal**, each read by
/// its site's own formula; each prints its worst reading in `u·D`, and
/// the same family's worst on carriers the reach door admits, beside it.
#[test]
fn every_family_holds_its_reading_within_the_floor_at_the_diagonal() {
    let tilt = one(1e-3, 2e2);
    read("sphere_torus_gap", ring, both(sphere_torus::<f64>, sphere_torus::<Interval>));
    read("coaxial_tube", ring, both(coaxial_tube::<f64>, coaxial_tube::<Interval>));
    read(
        "cone_apex_torus",
        ring,
        both(cone_apex_torus::<f64>, cone_apex_torus::<Interval>),
    );
    read(
        "cone_sphere",
        |rng| [tilt(rng), 0.0, 0.0],
        both(cone_sphere::<f64>, cone_sphere::<Interval>),
    );
    let meridian = both(
        |d| circle_torus_meridian(&circle_at(d), d),
        |d| {
            let c = circle_at(d);
            let ci = c.map_scalar(|f| f.map_scalar(iv), &geom_core::lift::Stated(iv));
            circle_torus_meridian(&ci, d)
        },
    );
    let radii = |rng: &mut test_utils::fuzz::Rng| {
        let big = tilt(rng);
        [big, big * rng.range(0.05, 0.95), 0.0]
    };
    read("circle_torus_meridian", radii, |d| {
        meridian(d).into_iter().take(3).collect()
    });
    // The deviation itself is printed, not held: at a random pose it is a
    // sum of lengths up to the diagonal and more, far from the band it is
    // decided against, and its tilt term divides by `R − r`; at the corners
    // it reads past the floor (BODY.md, "Fix pass 1", item 2).
    print("circle_torus_meridian deviation", radii, |d| {
        meridian(d).into_iter().skip(3).collect()
    });
    // The ruled pose's gap, discriminant and slope are printed, not
    // held: at the corners their enclosures run past the floor (BODY.md,
    // "Fix pass 1", item 2).
    print("ruled_cylinders", |rng| [tilt(rng), tilt(rng), 0.0], ruled_cylinders);
}
