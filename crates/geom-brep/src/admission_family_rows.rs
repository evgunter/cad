//! **The admission floor's families at their sites**: each family row
//! calls its site's own generic formula, at `f64` and at `Interval`, on
//! inputs a diagonal apart, and holds the `f64` value within the
//! admission floor of both ends of the enclosure (the geom-core README,
//! "Float rounding"). Two crossing lines' gap is held against exact
//! arithmetic instead ([`crossing_gap`]). The draws, the measure and the
//! budget are the shared harness's ([`test_utils::admission`]); a change at a site moves
//! its row.
//!
//! Each family is drawn by the session-box door's own predicate
//! ([`crate::session_box::admits_stored`]) at the run's tolerance: at
//! the corners of the box the door admits, and anywhere in it with radii
//! up to its half-extent, each point with its own carrier's radii; both
//! are held. A door that admits more widens the
//! draw.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::test_support::RawEnds;
use geom_core::tolerance::{
    ADMISSION_FLOOR, SESSION_BOX_DIAGONAL, rounding_reach, stored_extent_bound,
};
use geom_core::{Band, Interval, Point3, Real, Tol, UNIT_ROUNDOFF, UnitVec3, Vec3};
use test_utils::admission::{
    Draw, Floor, Held, Reading, V, at_corners, family, in_the_box, one, ring, up_to_the_box,
};

use crate::pair_section::ruling::{Cell, Form, Iv, Ruled, RuledCone, RuledCylinders};

/// The run's band, at which the session-box door is asked.
fn band() -> geom_core::Band {
    geom_core::Band::linear(geom_core::Tol::witness()).unwrap()
}

/// The box the session-box door reads at the run's tolerance, and the
/// floor read at it ([`Floor`]).
pub(crate) fn floor() -> Floor {
    let b = band();
    let reach = rounding_reach(b.zero(), b.k());
    Floor {
        extent: stored_extent_bound(b.zero(), b.k()),
        diagonal: reach,
        roundoff: UNIT_ROUNDOFF,
        floor: ADMISSION_FLOOR * (reach / SESSION_BOX_DIAGONAL),
    }
}

/// The session-box door's own predicate, at the run's band: the draws'
/// stored points pass it ([`test_utils::admission::Admits`]).
fn admits(p: [f64; 3], radii: f64) -> bool {
    crate::session_box::admits_stored(geom_core::Point3::new(p[0], p[1], p[2]), radii, band())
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
fn both(
    f: impl Fn(&Draw) -> Vec<f64>,
    g: impl Fn(&Draw) -> Vec<Interval>,
) -> impl Fn(&Draw) -> Vec<Reading> {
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

/// What a family's two carriers keep about their stored points, of the
/// draw's lengths: `p`'s radii summed, then `q`'s.
pub(crate) type Radii = fn([f64; 3]) -> [f64; 2];

/// A family held at the corners of the box the door admits, and on
/// stored extents anywhere in it, its two points' carriers keeping
/// `radii` of the draw's lengths about them.
pub(crate) fn read(
    label: &str,
    lengths: impl Fn(&mut test_utils::fuzz::Rng) -> [f64; 3],
    radii: Radii,
    reads: impl Fn(&Draw) -> Vec<Reading>,
) {
    let f = floor();
    family(
        &f,
        label,
        Held::ToTheBudget,
        &lengths,
        |rng, l| at_corners(&f, &admits, rng, l, radii(l)),
        &reads,
    );
    family(
        &f,
        &format!("{label} in the box"),
        Held::ToTheBudget,
        up_to_the_box(&lengths),
        |rng, l| in_the_box(&f, &admits, rng, l, radii(l)),
        &reads,
    );
}

/// A family printed, not held, at the corners of the box the door admits.
fn print(
    label: &str,
    lengths: impl Fn(&mut test_utils::fuzz::Rng) -> [f64; 3],
    radii: Radii,
    reads: impl Fn(&Draw) -> Vec<Reading>,
) {
    let f = floor();
    family(
        &f,
        label,
        Held::Printed,
        &lengths,
        |rng, l| at_corners(&f, &admits, rng, l, radii(l)),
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
    vec![coaxial_tube_cut(big, small, radius, h)]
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
/// [`crate::pair_section::cones::generator_stand_off`], and the apex's own
/// stand-off, [`RuledCone::partner_residual`]): apex at `p`
/// (axis `a`, half-angle `(cos, sin)` folded to the first quadrant),
/// sphere at `q` (radius `l0`).
fn cone_sphere<T: Real>(d: &Draw) -> Vec<T> {
    use crate::pair_section::cones::{generator_stand_off, off_the_cone_axis};
    let radius = T::from_f64(d.lengths[0]);
    let sc = (T::from_f64(d.cs.1.abs()), T::from_f64(d.cs.0.abs()));
    let (apex, centre, axis) = (point::<T>(d.p), point::<T>(d.q), vector::<T>(d.a));
    let (_, h, _, rho) = off_the_cone_axis(centre, apex, axis);
    let apex = RuledCone {
        apex,
        axis,
        n: axis,
        m: axis,
        sc,
        partner: Form::sphere(centre, axis, radius),
        lever: geom_core::Lever::<T>::session_box(),
    }
    .partner_residual(apex);
    let g = |side: f64| generator_stand_off((rho, h), sc, T::from_f64(side)).abs() - radius;
    vec![rho, g(1.0), g(-1.0), apex]
}

/// **A circle's meridian pose against a torus**
/// ([`crate::curve_face::circle_torus::axes`],
/// [`crate::curve_face::circle_torus::meridian_deviation`]): torus at `p`
/// (axis `a`, radii `l0` and `l1`), circle at `q` (axis `b`, radius
/// `l1`).
fn circle_torus_meridian<T: geom_core::Decide>(circle: &geom::Circle<T>, d: &Draw) -> Vec<T> {
    use crate::circle_distance::axes;
    use crate::curve_face::circle_torus::meridian_deviation;
    // The torus's stored axis, lifted as its frame lifts it.
    let t_axis = UnitVec3::along(Vec3::new(d.a[0], d.a[1], d.a[2])).fixture_at(T::from_f64);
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

/// **A circle close by a meridian of the torus**
/// `circle_torus_meridian` reads (at `p`, axis `a`, radii `l0 > l1`):
/// centred by the core circle along `b`'s part square to `a`, its plane
/// tilted from the axis's, and its radius beside the tube's, each moving
/// the circle's points off the torus by up to `far`.
fn circle_by_a_meridian(d: &Draw) -> geom::Circle<f64> {
    let far = 20.0 * floor().floor;
    let [big, small, _] = d.lengths;
    let (c, s) = d.cs;
    let a = vector::<f64>(d.a);
    let radial = a.cross(vector::<f64>(d.b)).normalize();
    let tilt = (2.0 * far * s.abs() * (big - small) / (big * small)).sqrt();
    let axis = (a.cross(radial) + (radial * c + a * s) * tilt).normalize();
    geom::Circle::new(
        geom::Frame::new(
            point::<f64>(d.p) + radial * (big + far * s) + a * (far * c),
            axis,
            axis.orthonormal_basis().0,
        ),
        geom_core::Size::fixture(small + far * c * s),
    )
}

/// **Two ruled cylinders' discriminant and its slope**
/// ([`RuledCylinders`]'s, at the angle `(cos, sin)`), of walls of radii
/// `l0` and `l1` whose gap is given: `|(q − p)·a|` at `f64`, taken as
/// exact in both lanes. So this holds the chain after the gap, and not
/// the gap's own rounding, which is `crossing_gap`'s.
fn ruled_discriminant<T: Real>(d: &Draw) -> Vec<Iv<T>> {
    let gap = (point::<f64>(d.q) - point::<f64>(d.p)).dot(vector::<f64>(d.a));
    let at = T::from_f64;
    let ruled = RuledCylinders {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(T::zero(), T::zero(), T::one()),
            Vec3::new(T::one(), T::zero(), T::zero()),
        ),
        rho: at(d.lengths[0]),
        r: at(d.lengths[1]),
        gap: at(gap.abs()),
        cos: T::zero(),
        beta: T::one(),
        lever: geom_core::Lever::<T>::session_box(),
        lean: None,
    };
    let cell = Cell {
        lo: 0.0,
        hi: 0.0,
        cos: Iv::point(at(d.cs.0)),
        sin: Iv::point(at(d.cs.1)),
        half_width: T::zero(),
    };
    vec![ruled.discriminant(&cell), ruled.discriminant_slope(&cell)]
}

/// `d` with its second direction leaned off its first, either way along it,
/// by a sine between `least` and one, log-uniform by the draw's angle.
fn nearly_parallel(d: &Draw, least: f64) -> Draw {
    let sine = least.powf(d.cs.0.abs());
    let (a, off) = (vector::<f64>(d.a), vector::<f64>(d.b));
    let b = a * d.cs.1.signum() + a.cross(off).normalize() * sine;
    let b = b.normalize();
    Draw {
        b: [b.x, b.y, b.z],
        ..*d
    }
}

/// **Two crossing cylinders' gap** ([`crate::Reach::common_perpendicular`],
/// by [`crate::pair_section::CylinderCylinderPose::decide`]): axes through
/// `p` along `a` and `q` along `b`, radii `l0`, `l1`, against the stored
/// axes' own in exact arithmetic ([`geom_core::test_support::exact_pass`]).
/// Where a decision on the gap is in band the draw reads nothing.
fn crossing_gap(d: &Draw) -> Vec<Reading> {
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
    let region = crate::ExtentBall::fixture(Point3::origin(), floor().diagonal);
    let reach = crate::Reach::Ball(region);
    let Some(Ok(pose)) = crate::pair_section::CylinderCylinderPose::decide(&a, &b, &reach, band)
    else {
        return Vec::new();
    };
    let crate::pair_section::CcStance::Crossing { gap, .. } = pose.stance() else {
        return Vec::new();
    };
    let [one, other] = pose.axes().map(|axis| {
        let axis = axis.get();
        [axis.x, axis.y, axis.z]
    });
    let [(lo, hi), ..] = geom_core::test_support::exact_pass((d.p, one), (d.q, other), 0.0);
    vec![Reading { value: gap, lo, hi }]
}

/// **The sites' families hold the floor at the diagonal**, each read by
/// its site's own formula on carriers the session-box door admits, at
/// the corners of its box and anywhere in it; each prints its worst
/// reading in `u·D`. *Breaks if* the door admits a carrier whose
/// readings pass the floor (a door that asks each stored length alone
/// draws centres a reach apart, twice the box's diagonal).
#[test]
fn every_family_holds_its_reading_within_the_floor_at_the_diagonal() {
    let tilt = one(1e-3, 2e2);
    read(
        "sphere_torus_gap",
        ring,
        |[big, small, ball]| [big + small, ball],
        both(sphere_torus::<f64>, sphere_torus::<Interval>),
    );
    read(
        "coaxial_tube",
        ring,
        |[big, small, ball]| [big + small, ball],
        both(coaxial_tube::<f64>, coaxial_tube::<Interval>),
    );
    read(
        "cone_apex_torus",
        ring,
        |[big, small, _]| [big + small, 0.0],
        both(cone_apex_torus::<f64>, cone_apex_torus::<Interval>),
    );
    read(
        "cone_sphere",
        |rng| [tilt(rng), 0.0, 0.0],
        |[ball, _, _]| [0.0, ball],
        both(cone_sphere::<f64>, cone_sphere::<Interval>),
    );
    let meridian = both(
        |d| circle_torus_meridian(&circle_at(d), d),
        |d| {
            let c = circle_at(d);
            let ci = c.fixture_at(|f| f.fixture_at(iv), &geom_core::lift::Stated(iv));
            circle_torus_meridian(&ci, d)
        },
    );
    let radii = |rng: &mut test_utils::fuzz::Rng| {
        let big = tilt(rng);
        [big, big * rng.range(0.05, 0.95), 0.0]
    };
    let kept: Radii = |[big, small, _]| [big + small, small];
    read("circle_torus_meridian", radii, kept, |d| {
        meridian(d).into_iter().take(3).collect()
    });
    // By a meridian, where the tilt term's `R/(R − r)` is against a
    // tilt of the band's own size, the deviation holds the floor.
    let by_a_meridian = both(
        |d| circle_torus_meridian(&circle_by_a_meridian(d), d),
        |d| {
            let c = circle_by_a_meridian(d);
            let ci = c.fixture_at(|f| f.fixture_at(iv), &geom_core::lift::Stated(iv));
            circle_torus_meridian(&ci, d)
        },
    );
    let up_to_a_horn = |rng: &mut test_utils::fuzz::Rng| {
        let big = tilt(rng);
        [big, big * (1.0 - rng.log_uniform(1e-7, 0.95)), 0.0]
    };
    read(
        "circle_by_a_meridian",
        up_to_a_horn,
        |[big, small, _]| [big + small, 0.0],
        |d| by_a_meridian(d).into_iter().skip(3).collect(),
    );
    // Away from one, its rounding is a share of a deviation far past the
    // band: printed, and what it reads is true of its enclosure, definite
    // or `Zero`.
    let (zero, escalate) = (band().zero(), band().escalate());
    print("circle_torus_meridian deviation", radii, kept, |d| {
        let far: Vec<_> = meridian(d).into_iter().skip(3).collect();
        for r in &far {
            assert!(
                r.value < escalate || r.lo > zero,
                "a deviation read definite is not: {r:?} on {d:?}"
            );
            assert!(
                r.value > zero || r.hi < escalate,
                "a circle read on the torus is not within the band of it: {r:?} on {d:?}"
            );
        }
        far
    });
    read(
        "ruled_cylinders",
        |rng| [tilt(rng), tilt(rng), 0.0],
        |[one, other, _]| [one, other],
        |d| {
            ruled_discriminant::<f64>(d)
                .into_iter()
                .zip(ruled_discriminant::<Interval>(d))
                .map(|(v, e)| {
                    assert!(v.lo.to_bits() == v.hi.to_bits(), "a point cell reads {v:?}");
                    Reading {
                        value: v.lo,
                        lo: e.lo.lo().min(e.hi.lo()),
                        hi: e.lo.hi().max(e.hi.hi()),
                    }
                })
                .collect()
        },
    );
    let walls = |rng: &mut test_utils::fuzz::Rng| [tilt(rng), tilt(rng), 0.0];
    let kept: Radii = |[one, other, _]| [one, other];
    read("crossing_gap", walls, kept, crossing_gap);
    read("crossing_gap near parallel", walls, kept, |d| {
        crossing_gap(&d.leaned(band().escalate() / floor().diagonal))
    });
}

/// **Each site reads its exact pose**: at integer poses whose readings
/// are exact in `f64` (the 3-4-5 and 5-12-13 triangles), every site the
/// families call answers the closed form to the bit, at `f64` and at
/// `Interval`. The families measure the rounding between the two
/// lanes, which a change made to the formula in both lanes leaves alone;
/// these pin the formula. *Breaks if* a site's formula moves (r1's
/// `h · 1.000001` and r2's `near + ρ·1e-9` in
/// [`crate::pair_section::torus::critical_gaps`], r2's `off + |q|·1e-9`
/// in [`crate::pair_section::cone_torus::off_the_tube`]; an offset off by
/// a part in 1e9 in [`crate::curve_face::circle_torus::axes`], the tilt
/// term's in `meridian_deviation`, or `r − |x|`'s in
/// [`RuledCylinders`]'s `discriminant`).
#[test]
fn each_site_reads_its_exact_pose() {
    use crate::pair_section::cone_torus::off_the_tube;
    use crate::pair_section::cones::{generator_stand_off, off_the_cone_axis};
    use crate::pair_section::torus::{coaxial_tube_cut, critical_gaps, off_the_core};
    fn at<T: Real>(f: f64) -> T {
        T::from_f64(f)
    }
    fn exact<T: RawEnds>(what: &str, got: T, want: f64) {
        assert!(
            got.lo() == want && got.hi() == want,
            "{what}: reads [{:e}, {:e}], the closed form {want:e}",
            got.lo(),
            got.hi()
        );
    }
    fn lane<T: RawEnds>() {
        // A torus R = 10, r = 2 against a sphere of radius 1: the levels
        // 3 and 1. A centre at ρ = 13, h = 4 stands 5 from the near core
        // point (2 from the level 3); at ρ = 2, h = 5, 13 from the far one
        // (10 from the level 3).
        let (big_r, r, radius) = (at::<T>(10.0), at::<T>(2.0), at::<T>(1.0));
        exact(
            "critical_gaps near",
            critical_gaps(big_r, r, radius, (at(13.0), at(4.0))).0,
            2.0,
        );
        exact(
            "critical_gaps far",
            critical_gaps(big_r, r, radius, (at(2.0), at(5.0))).1,
            10.0,
        );
        exact(
            "off_the_tube",
            off_the_tube(big_r, r, (at(13.0), at(4.0))),
            3.0,
        );
        // A coaxial sphere of radius 2, 4 along the axis of a torus R = 3,
        // r = 1: `d = 5`, the cut `min(5 + 1 − 2, 2 − |5 − 1|) = −2`.
        let cut = coaxial_tube_cut(at::<T>(3.0), at(1.0), at(2.0), at(4.0));
        exact("coaxial_tube_cut", cut, -2.0);
        let (p, o) = (
            Point3::new(at::<T>(5.0), at(12.0), at(4.0)),
            Point3::new(at::<T>(0.0), at(0.0), at(0.0)),
        );
        let z = Vec3::new(at::<T>(0.0), at(0.0), at(1.0));
        let (_, rho, h) = off_the_core(p, o, z);
        exact("off_the_core rho", rho, 13.0);
        exact("off_the_core h", h, 4.0);
        let (_, h, _, rho) = off_the_cone_axis(p, o, z);
        exact("off_the_cone_axis h", h, 4.0);
        exact("off_the_cone_axis rho", rho, 13.0);
        let s = generator_stand_off((at::<T>(3.0), at(4.0)), (at(0.5), at(0.75)), at(1.0));
        exact("generator_stand_off", s, 0.25);
        // Two walls: the ruled one of radius 5, the partner of radius 6 a
        // gap of 1 off. At the direction (0.5, 0.75), `x = 5·0.5 − 1 = 1.5`:
        // the discriminant's `6 − 1.5` and the slope's `1.5·0.75`.
        let ruled = RuledCylinders {
            frame: geom::Frame::new(o, z, Vec3::new(at(1.0), at(0.0), at(0.0))),
            rho: at::<T>(5.0),
            r: at(6.0),
            gap: at(1.0),
            cos: at(0.0),
            beta: at(1.0),
            lever: geom_core::Lever::<T>::session_box(),
            lean: None,
        };
        let cell = Cell {
            lo: 0.0,
            hi: 0.0,
            cos: Iv::point(at(0.5)),
            sin: Iv::point(at(0.75)),
            half_width: at(0.0),
        };
        let (disc, slope) = (ruled.discriminant(&cell), ruled.discriminant_slope(&cell));
        for (what, v, want) in [("discriminant", disc, 4.5), ("its slope", slope, 1.125)] {
            exact(what, v.lo, want);
            exact(what, v.hi, want);
        }
        // A circle of radius 3 about `y`, centred 14 off a torus's axis and
        // 3 up it: `R = 10`, `r = 2`. Its centre stands 5 from the core
        // circle and its radius 1 over the tube's; it lies in the meridian
        // plane, so its tilt term is zero. About `x`, square to that plane,
        // `σ = 1`: `η = 4/16`, `x = 4 + 1 + 1/16`, the term `x/2`.
        let x = Vec3::new(at::<T>(1.0), at(0.0), at(0.0));
        let y = Vec3::new(at::<T>(0.0), at(1.0), at(0.0));
        let w = x * at(14.0);
        for (what, axis, want) in [
            ("meridian_deviation in its plane", y, 6.0),
            ("meridian_deviation across its plane", x, 8.53125),
        ] {
            let got = crate::curve_face::circle_torus::meridian_deviation(
                axis,
                at(3.0),
                w,
                at(14.0),
                at(3.0),
                z,
                at(10.0),
                at(2.0),
            );
            exact(what, got, want);
        }
    }
    lane::<f64>();
    lane::<Interval>();
    // A circle of radius 2 about `x` at (5, 12, 4) against the axis `z`
    // through the origin: square to it (the tilt its radius), 4 up, 13 off.
    let circle = geom::Circle::new(
        geom::Frame::new(Point3::new(5.0, 12.0, 4.0), Vec3::unit_x(), Vec3::unit_y()),
        geom_core::Size::fixture(2.0),
    );
    let lifted = circle.fixture_at(|f| f.fixture_at(iv), &geom_core::lift::Stated(iv));
    let z = UnitVec3::exact_z();
    let a = crate::circle_distance::axes(&circle, (Point3::origin(), z));
    let b =
        crate::circle_distance::axes(&lifted, (Point3::origin(), UnitVec3::<Interval>::exact_z()));
    for (what, got, enclosed, want) in [
        ("axes tilt", a.tilt, b.tilt, 2.0),
        ("axes h0", a.h0, b.h0, 4.0),
        ("axes offset", a.offset, b.offset, 13.0),
    ] {
        exact(what, got, want);
        exact(what, enclosed, want);
    }
}
