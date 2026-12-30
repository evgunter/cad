//! **A rod drilled through at a slant**, and the volume it and its insets
//! have in closed form: its loop on the rod is long and thin, which is what
//! the shell's rows on it are about, from the `sweep` and `step-import`
//! suites.

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use topo::{AtRestBody, BooleanResult};

use super::{arc_polygon, finished, prism_at, revolved_about_y};

/// The rod's radius.
const ROD: f64 = 0.010;

/// **A rod of radius 10 mm about `z`, 160 mm long, less a through hole.** At
/// a slant that takes the hole out through the rod's ends, it is longer.
#[derive(Clone, Copy, Debug)]
pub struct SlantedHole {
    /// The angle between the two axes.
    pub degrees: f64,
    /// The hole's radius.
    pub hole: f64,
    /// How far the hole's axis passes from the rod's.
    pub off: f64,
    /// How many seams the hole and the rod have, evenly round each. One is
    /// what a full revolve makes.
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

    /// Half the rod's length, and the drill's.
    fn half_length(self) -> f64 {
        let slant = geom_core::Real::sin(self.degrees.to_radians());
        ((ROD + self.hole) / slant + 0.010).max(0.080)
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
        let half = self.half_length();
        let about = |axis, by| Affine3::rotation_about_axis(Point3::origin(), axis, by);
        let rod = |r: f64, n: usize, spin| {
            let turned = about(Vec3::unit_z(), spin);
            if n == 1 {
                let side = [(0.0, -half), (r, -half), (r, half), (0.0, half)];
                let side = side.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
                let rod = revolved_about_y(side, crate::Revolution::Full, tol);
                let upright = about(Vec3::unit_x(), PI / 2.0);
                return moved(&finished("a rod", rod, tol), &(turned * upright));
            }
            let section = arc_polygon(n, r, Point2::new(0.0, 0.0));
            let rod = prism_at(section, -half, 2.0 * half, tol);
            moved(&finished("a rod", rod, tol), &turned)
        };
        let place = Affine3::translation(Vec3::unit_y() * self.off)
            * about(Vec3::unit_y(), self.degrees.to_radians());
        let drill = moved(&rod(self.hole, self.seams.0, self.spins.0), &place);
        let run = rod(ROD, self.seams.1, self.spins.1);
        match topo::subtract(&run, &drill, tol) {
            Ok(BooleanResult::Body(cut)) => cut.body,
            other => panic!("the cut builds: {other:?}"),
        }
    }

    /// **Whether the corners keep their order round the hole's loop** as every
    /// wall is inset by `inset`: none passes another, and no seam of the rod
    /// comes onto the loop or leaves it. Read off the seams' angles alone.
    ///
    /// Across both axes, the hole's seam at `φ` stands at `off + r·sin φ` and
    /// the rod's at `β` at `R·sin β`, so the rod's crosses the loop where
    /// `sin φ` is `(R·sin β − off) / r`, while that is within ±1. On walls
    /// moved by `s` it is a ratio of two linear functions of `s`, and so goes
    /// one way: its two ends tell what it passed.
    #[must_use]
    pub fn corners_keep_their_order(self, inset: f64) -> bool {
        let sines = |n: usize, spin: f64| {
            (0..n).map(move |k| {
                // period: fixture — seams evenly round a rod.
                geom_core::Real::sin(spin + 2.0 * PI * (k as f64) / (n as f64))
            })
        };
        let side = |x: f64| i8::from(x > 1e-9) - i8::from(x < -1e-9);
        let crosses = |sine: f64, by: f64| ((ROD - by) * sine - self.off) / (self.hole + by);
        sines(self.seams.1, self.spins.1).all(|rod| {
            let (old, new) = (crosses(rod, 0.0), crosses(rod, inset));
            [-1.0, 1.0]
                .into_iter()
                .chain(sines(self.seams.0, self.spins.0))
                .all(|hole| side(old - hole) == side(new - hole))
        })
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
        let (big, half, r) = (ROD - inset, self.half_length() - inset, self.hole + inset);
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
