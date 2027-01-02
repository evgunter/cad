//! **An elbow of a rod's own radius, bent back into the rod and slid out
//! past its mouth, cuts it along the branch of their section.** The two
//! walls share the meridian that the elbow starts on, so their carriers
//! touch along it, and it lies past the rod's end. Inside the rod the walls
//! cross along the one other curve of the section
//! (`geom_brep::pair_section::shared_meridian`), which the section value
//! lists beside the tangency.
//!
//! Each volume is read against a quadrature written here over the two
//! solids' own inequalities, which holds nothing of the section.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{extruded, finished, rigid_places, tube_frame, turn_about};
use sweep::{TubeWindow, tube_along_arc};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The rod `x² + y² ≤ r²`, `0 ≤ z ≤ len`, and a quarter turn of the tube
/// about the line through `(big_r + aside, ·, len + slid)` along `y`,
/// starting on the circle of the rod's radius there and running down.
#[derive(Clone, Copy, Debug)]
struct Pose {
    big_r: f64,
    r: f64,
    len: f64,
    slid: f64,
    aside: f64,
}

impl Pose {
    /// The row's proportions at `scale`.
    fn at(scale: f64) -> Self {
        Self {
            big_r: 3.0 * scale,
            r: scale,
            len: 2.0 * scale,
            slid: 0.3 * scale,
            aside: 0.0,
        }
    }

    fn bodies(self, at: Affine3<f64>) -> (AtRestBody<f64>, AtRestBody<f64>) {
        let tol = Tol::witness();
        let circle = vec![
            (Point2::new(self.r, 0.0), 1.0),
            (Point2::new(-self.r, 0.0), 1.0),
        ];
        let rod = extruded(
            rigid_places(&[at], tol).remove(0),
            vec![profile::test_support::bulge_loop(circle)],
            self.len,
            tol,
        );
        let frame = tube_frame(
            at.transform_point(Point3::new(
                self.big_r + self.aside,
                0.0,
                self.len + self.slid,
            )),
            at.linear * -Vec3::unit_y(),
            at.linear * -Vec3::unit_x(),
            tol,
        );
        let window = TubeWindow::Arc {
            t0: 0.0,
            t1: FRAC_PI_2,
        };
        let elbow = tube_along_arc(frame, self.big_r, window, self.r, tol).unwrap();
        (
            finished("rod", rod, tol),
            finished("elbow", elbow.body, tol),
        )
    }

    /// The rod's volume and the elbow's.
    fn wholes(self) -> (f64, f64) {
        let disc = core::f64::consts::PI * self.r * self.r;
        (disc * self.len, disc * self.big_r * FRAC_PI_2)
    }

    /// **The volume the two solids share**, over the depth `h` below the
    /// elbow's start and the rod's `x`: `y` runs over the shorter of the
    /// two solids' own chords. The chord's one kink is where the two are
    /// as long, `h² = 4Rx`, which a bisection finds, and its ends' roots
    /// go under `t²(3 − 2t)`.
    fn shared(self) -> f64 {
        const N: i32 = 200;
        let area = |a: f64, b: f64, f: &dyn Fn(f64) -> f64| {
            (0..N)
                .map(|i| {
                    let t = (f64::from(i) + 0.5) / f64::from(N);
                    let x = a + (b - a) * t * t * (3.0 - 2.0 * t);
                    f(x) * 6.0 * t * (1.0 - t)
                })
                .sum::<f64>()
                * (b - a)
                / f64::from(N)
        };
        let r2 = self.r * self.r;
        let slice = |h: f64| {
            let rod = |x: f64| r2 - x * x;
            let elbow = |x: f64| r2 - ((self.big_r - x).hypot(h) - self.big_r).powi(2);
            let first = |f: &dyn Fn(f64) -> f64| {
                let (mut a, mut b) = (-self.r, self.r);
                for _ in 0..60 {
                    let m = 0.5 * (a + b);
                    if f(m) < 0.0 { a = m } else { b = m }
                }
                b
            };
            let (from, kink) = (first(&elbow), first(&|x| elbow(x) - rod(x)));
            let y = |x: f64| 2.0 * rod(x).min(elbow(x)).max(0.0).sqrt();
            area(from, kink, &y) + area(kink, self.r, &y)
        };
        area(self.slid, self.len + self.slid, &slice)
    }
}

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

/// Every operation on `pose` placed by `at`, in the `orders` asked (whether
/// the rod is first), sound at tier
/// 3 and 3′ and at the quadrature's volume.
fn builds(pose: Pose, at: Affine3<f64>, orders: &[bool], what: &str) {
    let tol = Tol::witness();
    let (rod, elbow) = pose.bodies(at);
    let ((v_rod, v_elbow), shared) = (pose.wholes(), pose.shared());
    let rows: [(&str, Op, bool, f64); 6] = [
        ("rod ∪ elbow", topo::union, true, v_rod + v_elbow - shared),
        ("elbow ∪ rod", topo::union, false, v_rod + v_elbow - shared),
        ("rod ∩ elbow", topo::intersect, true, shared),
        ("elbow ∩ rod", topo::intersect, false, shared),
        ("rod ∖ elbow", topo::subtract, true, v_rod - shared),
        ("elbow ∖ rod", topo::subtract, false, v_elbow - shared),
    ];
    for (name, op, rod_first, want) in rows.into_iter().filter(|r| orders.contains(&r.2)) {
        let (a, b) = if rod_first {
            (&rod, &elbow)
        } else {
            (&elbow, &rod)
        };
        let out = match op(a, b, tol) {
            Ok(BooleanResult::Body(out)) => out,
            other => panic!("{what}, {name}: builds, got {other:?}"),
        };
        assert_eq!(
            topo::validate_geometric(&out.body, tol).err(),
            None,
            "{what}, {name}: tier 3"
        );
        assert_eq!(
            topo::validate_pseudomanifold(&out.body, out.contacts(), tol).err(),
            None,
            "{what}, {name}: tier 3′"
        );
        // No finer than the tolerance, which is the most a body is measured to.
        let to = (1e-6 * v_rod).max(tol.eps());
        let read = topo::test_support::volume_at(name, &out.body, tol, to);
        let got = read.volume;
        assert!(
            (got - want).abs() < 2e-5 * v_rod + to * read.surface_area,
            "{what}, {name}: volume {got}, the quadrature's {want}"
        );
    }
}

/// **Every operation builds in both orders**, upright. Red before the
/// section value listed the branch: each refused its germs' section as
/// tangent (`GermSectionUnbuilt`).
#[test]
fn the_slid_elbow_builds_in_every_operation_and_order() {
    builds(
        Pose::at(1.0),
        Affine3::translation(Vec3::new(0.0, 0.0, 0.0)),
        &[true, false],
        "upright",
    );
}

/// The same turned about an oblique axis at a tenth of the size, the rod
/// first.
#[test]
fn the_slid_elbow_builds_turned_and_small() {
    builds(
        Pose::at(0.1),
        turn_about([0.7, -1.3, 2.1], [0.3, -0.5, 0.8], 0.9),
        &[true],
        "turned",
    );
}
