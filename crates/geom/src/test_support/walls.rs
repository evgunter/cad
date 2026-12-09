//! **Spline walls with more than one answer to a point**, the fixtures
//! the all-answers inversion's rows and `geom-brep`'s wall-image rows
//! both read: a fold, a seam, a crease and a wall of many cells.

use crate::NurbsSurface;
use geom_core::Point3;
use geom_core::spline::KnotVector;

/// A hairpin: the cubic profile from `(0, 0)` out along `x` and back to
/// `(0.3, gap)` above its start, extruded along `y`. Its two sheets stand
/// `gap` apart, far nearer than a step of the projection's seed grid,
/// and its return runs slower than its way out, so the grid's points on
/// the two sheets do not face each other.
///
/// # Panics
///
/// Never: the counts and weights are a valid net's.
#[must_use]
#[allow(clippy::unwrap_used)]
pub fn folded_wall(gap: f64) -> NurbsSurface<f64> {
    let profile = [(0.0, 0.0), (3.0, 0.0), (1.5, gap), (0.3, gap)];
    let mut control = Vec::new();
    for (x, z) in profile {
        for y in [0.0, 1.0] {
            control.push(Point3::new(x, y, z));
        }
    }
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 8],
    )
    .unwrap()
}

/// The whole unit cylinder over `z ∈ [0, 1]` in four rational quadratic
/// quarter arcs: closed along `u`, its seam the ruling at azimuth 0.
///
/// # Panics
///
/// Never: the counts and weights are a valid net's.
#[must_use]
#[allow(clippy::unwrap_used)]
pub fn closed_wall() -> NurbsSurface<f64> {
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (j, (x, y)) in ring.into_iter().enumerate() {
        for z in [0.0, 1.0] {
            control.push(Point3::new(x, y, z));
            weights.push(if j % 2 == 1 { w } else { 1.0 });
        }
    }
    let ku = vec![
        0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
    ];
    NurbsSurface::new(
        KnotVector::clamped(ku, 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        weights,
    )
    .unwrap()
}

/// A tent: two flat panels meeting along the ridge `x = 0.5`, `z = rise`,
/// over the unit square, extruded along `y`. Degree one along `u` with a
/// knot at `u = 0.5`, so the wall is only continuous across the ridge.
///
/// # Panics
///
/// Never: the counts and weights are a valid net's.
#[must_use]
#[allow(clippy::unwrap_used)]
pub fn tent_wall(rise: f64) -> NurbsSurface<f64> {
    let mut control = Vec::new();
    for (x, z) in [(0.0, 0.0), (0.5, rise), (1.0, 0.0)] {
        for y in [0.0, 1.0] {
            control.push(Point3::new(x, y, z));
        }
    }
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 6],
    )
    .unwrap()
}

/// The unit square in the plane `z = 0` as a bicubic of `cells × cells`
/// knot cells: flat, and as many cells as a dense wall has.
///
/// # Panics
///
/// Never: the counts and weights are a valid net's.
#[must_use]
#[allow(clippy::unwrap_used)]
pub fn flat_wall_of_cells(cells: u32) -> NurbsSurface<f64> {
    let line = || {
        let mut knots = vec![0.0; 4];
        knots.extend((1..cells).map(|i| f64::from(i) / f64::from(cells)));
        knots.extend([1.0; 4]);
        KnotVector::clamped(knots, 3).unwrap()
    };
    // The Greville abscissae of the knots: the net of the identity.
    let greville = |knots: &KnotVector| -> Vec<f64> {
        let k = knots.knots();
        (0..knots.control_count())
            .map(|i| (k[i + 1] + k[i + 2] + k[i + 3]) / 3.0)
            .collect()
    };
    let (ku, kv) = (line(), line());
    let (xs, ys) = (greville(&ku), greville(&kv));
    let mut control = Vec::new();
    for x in &xs {
        for y in &ys {
            control.push(Point3::new(*x, *y, 0.0));
        }
    }
    let n = control.len();
    NurbsSurface::new(ku, kv, control, vec![1.0; n]).unwrap()
}

/// A floor with a valley hung over it: the flat panel `z = 0` over
/// `x ∈ [0, 1]`, a riser at `x = 1`, and two panels that fall back to a
/// crease at `x = 0.5`, `gap` above the floor, and rise again, extruded
/// along `y`. Degree one along `u`, so the wall is only continuous
/// across the crease, and the crease is the valley's nearest point to
/// the floor under it: a foot stationary on neither panel.
///
/// # Panics
///
/// Never: the counts and weights are a valid net's.
#[must_use]
#[allow(clippy::unwrap_used)]
pub fn valley_over_floor(gap: f64) -> NurbsSurface<f64> {
    let mut control = Vec::new();
    for (x, z) in [(0.0, 0.0), (1.0, 0.0), (1.0, 0.2), (0.5, gap), (0.0, 0.2)] {
        for y in [0.0, 1.0] {
            control.push(Point3::new(x, y, z));
        }
    }
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 10],
    )
    .unwrap()
}

/// A flat triangle in `z = 0` whose `u = 0` side is collapsed to its
/// apex at the origin, opening along `y` to `(±1, 1)`.
///
/// # Panics
///
/// Never: the counts and weights are a valid net's.
#[must_use]
#[allow(clippy::unwrap_used)]
pub fn apex_wall() -> NurbsSurface<f64> {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    NurbsSurface::new(
        k(),
        k(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(-1.0, 1.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
        ],
        vec![1.0; 4],
    )
    .unwrap()
}
