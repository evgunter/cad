//! **The region of a growth holds every arc of every ball on the way**
//! (`growth/region.rs`), read against centres solved here in closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4, SQRT_2, TAU};

use geom::Surface;
use geom_brep::SurfaceSide;
use geom_brep::growth::{Grown, Growth, Region, Stretch, grow};
use geom_core::{Band, Bounds, Interval, Point3, Tol, Vec3};

/// The pipe tee in millimetres: the ball stands outside the radii 10 about
/// `z` and 6 about `x`.
const RUN: f64 = 10.0;
const BRANCH: f64 = 6.0;

fn tee(r: f64) -> Growth {
    let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let cylinder = |axis, u, r| Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), axis, u),
        radius: geom::Radius::fixture(r, Tol::witness()),
    };
    let (run, branch) = (cylinder(z, x, RUN), cylinder(x, z, BRANCH));
    grow(
        [&run, &branch],
        [SurfaceSide::Outer; 2],
        Stretch {
            from: center(0.0, 0.0),
            toward: Vec3::new(0.0, 0.0, 1.0),
            to: None,
        },
        39.0,
        (Grown::Ball, r),
        Band::linear(Tol::witness()).unwrap(),
    )
    .expect("the tee's seam takes the ball")
}

/// The centre of the ball of radius `rho` at the angle `a` about the
/// branch.
fn center(rho: f64, a: f64) -> Point3<f64> {
    let (y, z) = ((BRANCH + rho) * a.cos(), (BRANCH + rho) * a.sin());
    Point3::new(((RUN + rho).powi(2) - y * y).sqrt(), y, z)
}

/// The point at the share `at` of the way round the ball's arc, from its
/// contact with the run to its contact with the branch.
fn on_the_arc(rho: f64, a: f64, at: f64) -> Point3<f64> {
    let c = center(rho, a);
    let run = Vec3::new(c.x, c.y, 0.0).normalize();
    let branch = Vec3::new(0.0, c.y, c.z).normalize();
    c - (run * (1.0 - at) + branch * at).normalize() * rho
}

/// The width of the narrowest box, `halvings` cuts down, that holds `x`;
/// `None` where at some depth none does.
fn narrowed(region: &Region, x: Point3<f64>, halvings: u32) -> Option<f64> {
    let holds = |b: Point3<Interval>| {
        [(b.x, x.x), (b.y, x.y), (b.z, x.z)].iter().all(|(b, x)| {
            b.ends()
                .is_some_and(|e| e.lo() <= x + 1e-12 && x - 1e-12 <= e.hi())
        })
    };
    let mut left = region.pieces();
    left.retain(|p| holds(region.hold(p)));
    for _ in 0..halvings {
        left = left.iter().flat_map(|p| region.halves(p)).collect();
        left.retain(|p| holds(region.hold(p)));
    }
    left.iter()
        .map(|p| {
            let b = region.hold(p);
            [b.x, b.y, b.z]
                .iter()
                .filter_map(|x| x.ends().map(|e| e.hi() - e.lo()))
                .fold(0.0, f64::max)
        })
        .reduce(f64::min)
}

/// Points all over the region, its corners among them, are in some piece
/// at every depth, and the pieces close in on them.
#[test]
fn every_arc_on_the_way_is_in_the_region_however_it_is_cut() {
    let growth = tee(1.0);
    let region = growth.region().unwrap();
    for rho in [0.0, 0.51, 1.0] {
        for a in [0.7, 3.3] {
            for at in [0.0, 0.37, 1.0] {
                let x = on_the_arc(rho, a, at);
                let wide = narrowed(region, x, 12);
                assert!(
                    wide.is_some_and(|w| w < 0.4),
                    "size {rho} angle {a} arc {at}: {wide:?}"
                );
            }
        }
    }
}

/// **Beyond the trim**: the reading is positive a micrometre past the trim
/// on either support, and nowhere in the strip, the trim itself within
/// rounding.
#[test]
fn a_point_reads_past_the_trim_only_where_it_is() {
    let growth = tee(1.0);
    let region = growth.region().unwrap();
    for (support, at) in [(0, 0.0), (1, 1.0)] {
        for a in [0.1, 1.4, 4.0] {
            for rho in [0.0, 0.3, 0.8, 1.0] {
                let read = region.beyond(support, on_the_arc(rho, a, at));
                let lo = read.ends().unwrap().lo();
                assert!(lo <= 1e-12, "support {support}, in the strip: {lo}");
            }
            // The contacts of a ball a little larger are past it.
            let read = region.beyond(support, on_the_arc(1.001, a, at));
            let lo = read.ends().unwrap().lo();
            assert!(lo > 1e-5, "support {support}, past the trim: {lo}");
        }
    }
}

/// **A ball past a cone's apex**: outside the nappe that opens upward at 45
/// degrees from the origin, and below a plane 1 mm over it. From the radius
/// 1 the ball's centre is under the apex, while it still touches the cone
/// above it. Every arc is held, and the reading past the trim keeps to its
/// strips there too.
#[test]
fn a_ball_past_a_cones_apex_is_in_the_region() {
    let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), z, x),
        half_angle: geom::HalfAngle::fixture(FRAC_PI_4),
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), z, x),
    };
    let growth = grow(
        [&cone, &plane],
        [SurfaceSide::Outer, SurfaceSide::Inner],
        Stretch {
            from: Point3::new(1.0, 0.0, 1.0),
            toward: Vec3::new(0.0, 1.0, 0.0),
            to: None,
        },
        TAU,
        (Grown::Ball, 2.0),
        Band::linear(Tol::witness()).unwrap(),
    )
    .expect("the ball fits between them");
    let region = growth.region().unwrap();
    // In a half plane, by the distance from the axis and the height.
    let arc = |rho: f64, a: f64, at: f64| {
        let h = 1.0 - rho;
        let c = Point3::new(
            (rho * SQRT_2 + h) * a.cos(),
            (rho * SQRT_2 + h) * a.sin(),
            h,
        );
        let cone = Vec3::new(a.cos(), a.sin(), -1.0) * FRAC_1_SQRT_2;
        c - (cone * (1.0 - at) - z * at).normalize() * rho
    };
    for rho in [0.5, 1.0, 1.4, 2.0] {
        for a in [0.4, 3.9] {
            for at in [0.0, 0.5, 1.0] {
                let wide = narrowed(region, arc(rho, a, at), 12);
                assert!(
                    wide.is_some_and(|w| w < 0.4),
                    "size {rho} angle {a} arc {at}: {wide:?}"
                );
            }
            for (support, at) in [(0, 0.0), (1, 1.0)] {
                let read = region.beyond(support, arc(rho, a, at));
                let lo = read.ends().unwrap().lo();
                assert!(lo <= 1e-12, "support {support}, in the strip: {lo}");
            }
        }
    }
    for (support, at) in [(0, 0.0), (1, 1.0)] {
        let read = region.beyond(support, arc(2.001, 0.4, at));
        let lo = read.ends().unwrap().lo();
        assert!(lo > 1e-5, "support {support}, past the trim: {lo}");
    }
}
