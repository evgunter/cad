//! **A round run with holes and branches across it**, drawn with every wall
//! and free end inset by a thickness, and its volume from the drawing: what a
//! shell of it is held to. Each rod's outline is in one arc to many, so its
//! wall is one face to many.

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, Real, Tol, Vec3};
use topo::{AtRestBody, Body, BooleanResult};

use super::{finished, prism_at, revolved_about_y};

/// The run's radius, and how far each pipe reaches from their crossing.
pub const BIG: f64 = 0.010;
pub const REACH: f64 = 0.030;

/// `body` turned `by` about `axis` through the origin, then moved.
pub(super) fn placed(
    body: &Body<f64>,
    (axis, by): (Vec3<f64>, f64),
    shift: Vec3<f64>,
    tol: Tol,
) -> AtRestBody<f64> {
    let m = Affine3::translation(shift) * Affine3::rotation_about_axis(Point3::origin(), axis, by);
    let m = geom_core::test_support::rigid(&m, tol);
    let moved = topo::transform_rigid(body, &m).unwrap();
    finished("a placed operand", moved, tol)
}

/// **A tee's volume**: the rod `big` about `z` over `|z| ≤ half`, and
/// `arms` rods `thin` about `x`, their axes at `y = off`, from inside it
/// out to `|x| = reach`. An arm adds the prism between the big wall and
/// its end over the thin disc, `∫ 2h(y)·(reach − √(big² − y²)) dy` with
/// `y = off + thin·cos θ` and `h = thin·sin θ`: the midpoint sum, whose
/// integrand is smooth and periodic in `θ` for `off + thin < big`, so it
/// converges faster than any power of its count.
#[must_use]
pub fn tee_volume(big: f64, half: f64, thin: f64, off: f64, reach: f64, arms: f64) -> f64 {
    let n = 4000;
    let step = PI / f64::from(n);
    let arm: f64 = (0..n)
        .map(|i| {
            let (sin, cos) = Real::sin_cos((f64::from(i) + 0.5) * step);
            let y = off + thin * cos;
            2.0 * (thin * sin).powi(2) * (reach - (big.powi(2) - y.powi(2)).sqrt()) * step
        })
        .sum();
    PI * big.powi(2) * 2.0 * half + arms * arm
}

/// A hole or a branch of a [`Run`], square to it.
#[derive(Clone, Copy, Debug)]
pub struct Cross {
    pub r: f64,
    pub hole: bool,
    /// Its height on the run, and its turn about it in degrees.
    pub z: f64,
    pub turn: f64,
    /// Its axis's distance off the run's.
    pub off: f64,
    /// Its own seams' turn, in degrees.
    pub spin: f64,
    /// Whether it runs out on both sides of the run, or starts at its axis.
    pub through: bool,
    /// How many arcs its outline is drawn in.
    pub arcs: usize,
}

/// A 6 mm branch or hole at the height `z`, turned `turn`.
#[must_use]
pub const fn crossing(hole: bool, z: f64, turn: f64) -> Cross {
    Cross {
        r: 0.006,
        hole,
        z,
        turn,
        off: 0.0,
        spin: 0.0,
        through: false,
        arcs: 2,
    }
}

/// A run of radius [`BIG`] about `z` over `|z| ≤ half`, its outline in `arcs`
/// arcs and turned `seam` degrees, and what crosses it.
pub struct Run<'a> {
    pub half: f64,
    pub arcs: usize,
    pub seam: f64,
    pub crosses: &'a [Cross],
}

/// A rod of radius `r` about `z`, its outline in `arcs` arcs, the first
/// from `spin` degrees round.
#[must_use]
pub fn rod_of_arcs(r: f64, (z0, z1): (f64, f64), arcs: usize, spin: f64, tol: Tol) -> Body<f64> {
    // period: fixture — a circle in equal arcs.
    let step = 2.0 * PI / arcs as f64;
    let corner = |k: usize| {
        let (sin, cos) = Real::sin_cos(spin.to_radians() + step * k as f64);
        (Point2::new(r * cos, r * sin), Real::tan(step / 4.0))
    };
    if arcs == 1 {
        let still = Vec3::new(0.0, 0.0, 0.0);
        let turn = [(0.0, z0), (r, z0), (r, z1), (0.0, z1)];
        let turn = turn.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
        let about_y = revolved_about_y(turn, crate::Revolution::Full, tol);
        let up = placed(&about_y, (Vec3::unit_x(), FRAC_PI_2), still, tol);
        return placed(&up, (Vec3::unit_z(), spin.to_radians()), still, tol).into_body();
    }
    prism_at((0..arcs).map(corner).collect(), z0, z1 - z0, tol)
}

impl Run<'_> {
    /// The body with every wall and free end inset by `t`.
    ///
    /// # Errors
    ///
    /// The boolean's.
    pub fn inset(&self, t: f64, tol: Tol) -> Result<AtRestBody<f64>, topo::BooleanError> {
        let half = self.half - t;
        let run = rod_of_arcs(BIG - t, (-half, half), self.arcs, self.seam, tol);
        self.crossed(finished("the run", run, tol), t, tol)
    }

    /// `body`, a run drawn otherwise, with what crosses this one, inset by
    /// `t`.
    ///
    /// # Errors
    ///
    /// The boolean's.
    pub fn crossed(
        &self,
        mut body: AtRestBody<f64>,
        t: f64,
        tol: Tol,
    ) -> Result<AtRestBody<f64>, topo::BooleanError> {
        let still = Vec3::new(0.0, 0.0, 0.0);
        for c in self.crosses {
            let (r, far) = if c.hole {
                (c.r + t, 2.0 * REACH)
            } else {
                (c.r - t, REACH - t)
            };
            // A hole's own end, on the run's axis, is a wall too.
            let near = match (c.through, c.hole) {
                (true, _) => -far,
                (false, true) => -t,
                (false, false) => 0.0,
            };
            let rod = rod_of_arcs(r, (near, far), c.arcs, c.spin, tol);
            let shift = Vec3::new(0.0, c.off, c.z);
            let rod = placed(&rod, (Vec3::unit_y(), FRAC_PI_2), shift, tol);
            let rod = placed(&rod, (Vec3::unit_z(), c.turn.to_radians()), still, tol);
            let made = if c.hole {
                topo::subtract(&body, &rod, tol)?
            } else {
                topo::union(&body, &rod, tol)?
            };
            let BooleanResult::Body(made) = made else {
                panic!("the run and what crosses it are one body")
            };
            body = made.body;
        }
        Ok(body)
    }

    /// The volume of [`Self::inset`]: what crosses it is clear of the rest.
    #[must_use]
    pub fn volume(&self, t: f64) -> f64 {
        let (r, half) = (BIG - t, self.half - t);
        let across = |c: &Cross| {
            let sides = if c.through { 2.0 } else { 1.0 };
            if c.hole {
                let past = if c.through { 0.0 } else { t };
                let end = PI * (c.r + t).powi(2) * past;
                tee_volume(r, 0.0, c.r + t, c.off, 0.0, sides) - end
            } else {
                tee_volume(r, 0.0, c.r - t, c.off, REACH - t, sides)
            }
        };
        PI * r.powi(2) * 2.0 * half + self.crosses.iter().map(across).sum::<f64>()
    }
}
