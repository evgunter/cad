//! **A rod drilled through at a slant**, and the volume it and its insets
//! have in closed form: its loop on the rod is long and thin, which is what
//! the shell's rows on it are about, from the `sweep` and `step-import`
//! suites.

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use topo::{AtRestBody, BooleanResult};

use super::{finished, prism_at};

/// The rod's radius and half its length.
const ROD: (f64, f64) = (0.010, 0.080);

/// A rod of radius 10 mm about `z`, 160 mm long, less a through hole of
/// radius `hole` crossing its axis at `degrees`; the seams of the hole and
/// of the rod turned `spins` about their own axes.
///
/// # Panics
///
/// If a step of the build refuses.
#[must_use]
pub fn drilled_at_a_slant(degrees: f64, hole: f64, spins: (f64, f64), tol: Tol) -> AtRestBody<f64> {
    let turned = |body: &AtRestBody<f64>, axis, by| {
        let turn = Affine3::rotation_about_axis(Point3::origin(), axis, by);
        let turn = geom_core::test_support::rigid(&turn, tol);
        match topo::transform_rigid(body, &turn) {
            Ok(turned) => finished("a turned rod", turned, tol),
            Err(e) => panic!("the rod turns: {e:?}"),
        }
    };
    let rod = |r: f64, spin| {
        let section = vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
        let rod = prism_at(section, -ROD.1, 2.0 * ROD.1, tol);
        turned(&finished("a rod", rod, tol), Vec3::unit_z(), spin)
    };
    let drill = turned(&rod(hole, spins.0), Vec3::unit_y(), degrees.to_radians());
    match topo::subtract(&rod(ROD.0, spins.1), &drill, tol) {
        Ok(BooleanResult::Body(cut)) => cut.body,
        other => panic!("the cut builds: {other:?}"),
    }
}

/// The volume of [`drilled_at_a_slant`] with every wall inset by `inset`.
///
/// A hole of radius `r` that crosses a rod of radius `R` square takes the
/// chord `2√(R² − y²)` over the hole's section, summed at the middles of
/// even steps of the section's angle, where the integrand is smooth and
/// repeats. At a slant of `φ` it takes `1/sin φ` of that.
#[must_use]
pub fn drilled_at_a_slant_volume(degrees: f64, hole: f64, inset: f64) -> f64 {
    let (big, half, r) = (ROD.0 - inset, ROD.1 - inset, hole + inset);
    let n = 4000;
    let step = PI / f64::from(n);
    let square: f64 = (0..n)
        .map(|k| {
            let (s, c) = geom_core::Real::sin_cos((f64::from(k) + 0.5) * step);
            4.0 * (r * s).powi(2) * (big.powi(2) - (r * c).powi(2)).sqrt() * step
        })
        .sum();
    // period: fixture — the volume of a disc over a length.
    2.0 * PI * big.powi(2) * half - square / geom_core::Real::sin(degrees.to_radians())
}
