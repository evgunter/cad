//! **A rod drilled through at a slant**, and the volume it and its insets
//! have in closed form: its loop on the rod is long and thin, which is what
//! the shell's rows on it are about, from the `sweep` and `step-import`
//! suites.

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use topo::{AtRestBody, BooleanResult};

use super::{arc_polygon, finished, prism_at};

/// The rod's radius and half its length.
const ROD: (f64, f64) = (0.010, 0.080);

/// **A rod of radius 10 mm about `z`, 160 mm long, less a through hole.**
#[derive(Clone, Copy, Debug)]
pub struct SlantedHole {
    /// The angle between the two axes.
    pub degrees: f64,
    /// The hole's radius.
    pub hole: f64,
    /// How far the hole's axis passes from the rod's.
    pub off: f64,
    /// How many seams the hole and the rod have, evenly round each.
    pub seams: (usize, usize),
    /// Where the first of each stands, turned about its own axis.
    pub spins: (f64, f64),
}

impl SlantedHole {
    /// A hole of radius `hole` whose axis crosses the rod's at `degrees`,
    /// two seams on each.
    #[must_use]
    pub fn crossing(degrees: f64, hole: f64, spins: (f64, f64)) -> Self {
        Self {
            degrees,
            hole,
            off: 0.0,
            seams: (2, 2),
            spins,
        }
    }

    /// The drilled rod.
    ///
    /// # Panics
    ///
    /// If a step of the build refuses.
    #[must_use]
    pub fn body(self, tol: Tol) -> AtRestBody<f64> {
        let moved = |body: &AtRestBody<f64>, by: &Affine3<f64>| {
            let by = geom_core::test_support::rigid(by, tol);
            match topo::transform_rigid(body, &by) {
                Ok(moved) => finished("a placed rod", moved, tol),
                Err(e) => panic!("the rod is placed: {e:?}"),
            }
        };
        let about = |axis, by| Affine3::rotation_about_axis(Point3::origin(), axis, by);
        let rod = |r: f64, n: usize, spin| {
            let section = arc_polygon(n, r, Point2::new(0.0, 0.0));
            let rod = prism_at(section, -ROD.1, 2.0 * ROD.1, tol);
            moved(&finished("a rod", rod, tol), &about(Vec3::unit_z(), spin))
        };
        let place = Affine3::translation(Vec3::unit_y() * self.off)
            * about(Vec3::unit_y(), self.degrees.to_radians());
        let drill = moved(&rod(self.hole, self.seams.0, self.spins.0), &place);
        let run = rod(ROD.0, self.seams.1, self.spins.1);
        match topo::subtract(&run, &drill, tol) {
            Ok(BooleanResult::Body(cut)) => cut.body,
            other => panic!("the cut builds: {other:?}"),
        }
    }

    /// The volume with every wall inset by `inset`.
    ///
    /// A hole of radius `r` that crosses a rod of radius `R` square, its
    /// axis `d` from the rod's, takes the chord `2√(R² − (d + y)²)` over the
    /// hole's section, summed at the middles of even steps of the section's
    /// angle, where the integrand is smooth and repeats. At a slant of `φ`
    /// it takes `1/sin φ` of that.
    #[must_use]
    pub fn volume(self, inset: f64) -> f64 {
        let (big, half, r) = (ROD.0 - inset, ROD.1 - inset, self.hole + inset);
        let n = 4000;
        let step = PI / f64::from(n);
        let square: f64 = (0..n)
            .map(|k| {
                let (s, c) = geom_core::Real::sin_cos((f64::from(k) + 0.5) * step);
                let chord = (big.powi(2) - (self.off + r * c).powi(2)).sqrt();
                4.0 * (r * s).powi(2) * chord * step
            })
            .sum();
        let slant = geom_core::Real::sin(self.degrees.to_radians());
        // period: fixture — the volume of a disc over a length.
        2.0 * PI * big.powi(2) * half - square / slant
    }
}
