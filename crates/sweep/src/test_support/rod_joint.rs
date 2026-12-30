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
        let half = |r: f64, y: f64| (r.powi(2) - y.powi(2)).max(0.0).sqrt();
        let area = |y: f64| {
            let (a, b) = (half(1.0, y), half(self.radius, y - self.lift));
            4.0 * HALF * (a + b) - 4.0 * a * b / Real::cos(self.tilt)
        };
        let ends = [self.lift - self.radius, self.lift + self.radius, -1.0, 1.0];
        let mut stops: Vec<f64> = ends.into_iter().filter(|&s| s < top).collect();
        stops.push(top);
        stops.sort_by(f64::total_cmp);
        let over = |lo: f64, hi: f64, n: i32| -> f64 {
            let (mid, reach) = (geom_core::mid_param(lo, hi), 0.5 * (hi - lo));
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

/// `body` less all of it both over `y = top` and under `z = foot`.
///
/// # Errors
///
/// The cut's own refusal.
pub fn cut_notch(
    body: &AtRestBody<f64>,
    (top, foot): (f64, f64),
    tol: Tol,
) -> Result<AtRestBody<f64>, BooleanError> {
    let past = brick::<f64>((-9.0, 9.0), (top, 9.0), (-9.0, foot), tol);
    kept(
        topo::subtract(body, &finished("the notch", past, tol), tol)?,
        tol,
    )
}

/// `body` less all of it over height `h` along the unit vector `n`.
///
/// # Errors
///
/// The cut's own refusal.
pub fn cut_past(
    body: &AtRestBody<f64>,
    (n, h): (Vec3<f64>, f64),
    tol: Tol,
) -> Result<AtRestBody<f64>, BooleanError> {
    let past = brick::<f64>((-9.0, 9.0), (0.0, 12.0), (-9.0, 9.0), tol);
    let across = Vec3::unit_y().cross(n);
    let lean = Affine3::rotation_about_axis(
        Point3::origin(),
        across.normalize(),
        // atan2: turn — the angle between two directions, atan2(cross, dot)
        Real::atan2(across.norm(), Vec3::unit_y().dot(n)),
    );
    let past = [lean, Affine3::translation(n * h)]
        .iter()
        .fold(past, |past, by| {
            match topo::transform_rigid(&past, &geom_core::test_support::rigid(by, tol)) {
                Ok(placed) => placed,
                Err(e) => panic!("the half space is placed: {e:?}"),
            }
        });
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
    push_plane(body, (Vec3::unit_y(), top), d, tol)
}

/// `body` with its flat faces square to the unit vector `n`, at height `h`
/// along it, moved outward by `d`.
///
/// # Errors
///
/// The move's own refusal.
pub fn push_plane(
    body: &AtRestBody<f64>,
    (n, h): (Vec3<f64>, f64),
    d: f64,
    tol: Tol,
) -> Result<AtRestBody<f64>, ReplaceFaceError<f64>> {
    let flat: Vec<FaceKey> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if ((frame.origin() - Point3::origin()).dot(n) - h).abs() < 1e-7
                    && frame.axis().dot(n).abs() > 0.99)
        })
        .collect();
    let mut moved = (**body).clone();
    topo::replace_faces_offset(&mut moved, &flat, d, tol, geom_core::WorkAllowance::ONE)?;
    Ok(finished("the moved joint", moved, tol))
}

/// An edge of a joint between two round walls.
#[derive(Clone, Copy, Debug)]
pub struct JointArc {
    /// Its interval on the curve that it stores.
    pub span: (f64, f64),
    /// Whether that curve is the whole loop, and not a net of the arc alone.
    pub on_loop: bool,
}

/// The arcs of `body`'s loops, in the order of their intervals.
#[must_use]
pub fn arcs(body: &AtRestBody<f64>) -> Vec<JointArc> {
    let mut out: Vec<_> = body
        .edge_views()
        .filter_map(|view| {
            let c = view.certified()?;
            let on_loop = match c.stored_carrier().curve() {
                geom::Curve3::Periodic(_) => true,
                geom::Curve3::Nurbs(_) => false,
                _ => return None,
            };
            let span = c.params();
            Some(JointArc { span, on_loop })
        })
        .collect();
    out.sort_by(|a, b| (a.span.0.total_cmp(&b.span.0)).then(a.span.1.total_cmp(&b.span.1)));
    out
}

/// The most that an end of an arc of `a` is off its fellow of `b`, and whether
/// they are the same arcs: as many, each end within the slack at `tol`.
#[must_use]
pub fn same_spans(a: &[JointArc], b: &[JointArc], tol: Tol) -> (f64, bool) {
    let off = a.iter().zip(b).fold(0.0_f64, |most, (p, q)| {
        let ends = (p.span.0 - q.span.0).abs().max((p.span.1 - q.span.1).abs());
        most.max(ends)
    });
    (
        off,
        a.len() == b.len() && off <= 100.0 * tol.eps().max(1e-9),
    )
}

/// How far `body`'s volume is off `want`, and how far it may be: its own pad,
/// ε over its surface, and the rounding of `want`.
///
/// # Panics
///
/// Where the body does not measure.
#[must_use]
pub fn off_volume(body: &AtRestBody<f64>, want: f64, tol: Tol) -> (f64, f64) {
    let m = match topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)) {
        Ok(m) => m.enclosure,
        Err(e) => panic!("the body measures: {e:?}"),
    };
    let slack = m.volume_pad + m.surface_area * tol.eps() + 1e-12 * want.abs().max(1.0);
    ((m.volume - want).abs(), slack)
}
