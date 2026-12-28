//! **A joint of two rods, cut flat**, and its volume by its sections: the
//! flat face crosses the joint's loops, so each loop has an arc whose ends
//! slide along it as the flat moves. For the `sweep` and `step-import`
//! suites, and the `rod_joint_flat_probe` example.

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Real, Tol, Vec3};
use topo::{AtRestBody, BooleanError, FaceKey, ReplaceFaceError};

use super::{brick, finished, prism_at};

/// Half of each rod's length.
const HALF: f64 = 4.0;

/// A rod of radius 1 along `z`, united with a second that passes through it.
#[derive(Clone, Copy, Debug)]
pub struct RodJoint {
    /// The second rod's radius.
    pub radius: f64,
    /// How far its axis leans from square to the first's, in radians.
    pub tilt: f64,
    /// The height `y` of its axis over the first's.
    pub lift: f64,
}

impl RodJoint {
    /// The joint, whole.
    ///
    /// # Errors
    ///
    /// The union's own refusal.
    pub fn whole(self, tol: Tol) -> Result<AtRestBody<f64>, BooleanError> {
        let rod = |r: f64| {
            let ends = vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
            finished("a rod", prism_at(ends, -HALF, 2.0 * HALF, tol), tol)
        };
        let lean =
            Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), PI / 2.0 - self.tilt);
        let up = Affine3::translation(Vec3::new(0.0, self.lift, 0.0));
        let mut second = rod(self.radius);
        for by in [lean, up] {
            let by = geom_core::test_support::rigid(&by, tol);
            match topo::transform_rigid(&second, &by) {
                Ok(placed) => second = finished("a placed rod", placed, tol),
                Err(e) => panic!("the rod is placed: {e:?}"),
            }
        }
        kept(topo::union(&rod(1.0), &second, tol)?, tol)
    }

    /// The volume of the joint under `y = top`: at each height the sections of
    /// the two rods are strips, which share a parallelogram. Summed over an
    /// angle, at the middles of even steps, on each stretch between the
    /// heights at which a strip begins or ends, where it is smooth; and the
    /// error of the second order in the step taken out of two such sums.
    #[must_use]
    pub fn volume_under(self, top: f64) -> f64 {
        let half = |r: f64, y: f64| (r * r - y * y).max(0.0).sqrt();
        let area = |y: f64| {
            let (a, b) = (half(1.0, y), half(self.radius, y - self.lift));
            4.0 * HALF * (a + b) - 4.0 * a * b / Real::cos(self.tilt)
        };
        let ends = [self.lift - self.radius, self.lift + self.radius, -1.0, 1.0];
        let mut stops: Vec<f64> = ends.into_iter().filter(|&s| s < top).collect();
        stops.push(top);
        stops.sort_by(f64::total_cmp);
        let over = |lo: f64, hi: f64, n: i32| -> f64 {
            let (mid, reach) = (0.5 * (lo + hi), 0.5 * (hi - lo));
            let step = PI / f64::from(n);
            (0..n)
                .map(|k| {
                    let (s, c) = Real::sin_cos((f64::from(k) + 0.5) * step);
                    area(mid + reach * c) * reach * s * step
                })
                .sum()
        };
        let over = |lo, hi| (4.0 * over(lo, hi, 2000) - over(lo, hi, 1000)) / 3.0;
        stops.windows(2).map(|w| over(w[0], w[1])).sum()
    }
}

fn kept(got: topo::BooleanResult<f64>, tol: Tol) -> Result<AtRestBody<f64>, BooleanError> {
    let Some(kept) = got.body() else {
        panic!("a cut joint keeps something")
    };
    Ok(finished("a joint", (*kept.body).clone(), tol))
}

/// `body` less all of it over `y = top`.
///
/// # Errors
///
/// The cut's own refusal.
pub fn cut_flat(
    body: &AtRestBody<f64>,
    top: f64,
    tol: Tol,
) -> Result<AtRestBody<f64>, BooleanError> {
    let past = brick::<f64>((-9.0, 9.0), (top, 9.0), (-9.0, 9.0), tol);
    kept(
        topo::subtract(body, &finished("past it", past, tol), tol)?,
        tol,
    )
}

/// `body` with its flat face at `y = top` moved outward by `d`.
///
/// # Errors
///
/// The move's own refusal.
pub fn push_flat(
    body: &AtRestBody<f64>,
    top: f64,
    d: f64,
    tol: Tol,
) -> Result<AtRestBody<f64>, ReplaceFaceError<f64>> {
    let flat: Vec<FaceKey> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().y - top).abs() < 1e-7 && frame.axis().y.abs() > 0.99)
        })
        .collect();
    let mut moved = (**body).clone();
    topo::replace_faces_offset(&mut moved, &flat, d, tol, geom_core::WorkAllowance::ONE)?;
    Ok(finished("the moved joint", moved, tol))
}
