//! **What a solid of parallel lines adds to a donut in general pose**: the
//! volume of a rod or of a second donut outside a donut about `y` at the
//! origin, whole or its half `z ≤ 0`, read line by line along the other
//! solid's own axis. A line meets the donut at the real roots of a
//! quartic, each bracketed between the roots of its derivative and
//! bisected, and the measure outside is the sum of the pieces between
//! them whose middle is outside. Nothing of the kernel's reading enters
//! it: with the donut's own closed form it is the union's volume. The
//! lines are a fixed grid's, and not an adaptive rule's, whose panels can
//! step over a sliver that one solid leaves of the other: at donuts of
//! 0.6 and 0.2 one did, by `3e-5`.

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Point3, Vec3};

/// How far an answer here may stand from its limit: a grid of twice the
/// lines each way moves none of the rows' poses by more than `1.5e-6`.
pub const OFF: f64 = 3e-6;

/// `∫∫ f` over the rectangle `a × b`, at the middles of `n × m` cells.
fn grid(f: &dyn Fn(f64, f64) -> f64, a: (f64, f64), b: (f64, f64), (n, m): (u32, u32)) -> f64 {
    let step = |(lo, hi): (f64, f64), n: u32| (hi - lo) / f64::from(n);
    let (da, db) = (step(a, n), step(b, m));
    let mid = |lo: f64, d: f64, k: u32| lo + d * (f64::from(k) + 0.5);
    let row = |i| {
        (0..m)
            .map(|j| f(mid(a.0, da, i), mid(b.0, db, j)))
            .sum::<f64>()
    };
    (0..n).map(row).sum::<f64>() * da * db
}

/// The donut about `y` at the origin, or its half `z ≤ 0`.
#[derive(Clone, Copy, Debug)]
pub struct Donut {
    pub major: f64,
    pub minor: f64,
    pub half: bool,
}

/// The real roots of `c[0] + c[1]·t + …` in `(lo, hi)`, a root where the
/// polynomial touches zero without crossing left out.
fn roots(c: &[f64], (lo, hi): (f64, f64)) -> Vec<f64> {
    if c.len() < 2 {
        return Vec::new();
    }
    let at = |t: f64| c.iter().rev().fold(0.0, |s, x| s * t + x);
    let slope: Vec<f64> = (1..c.len()).map(|k| k as f64 * c[k]).collect();
    let mut ends = vec![lo];
    ends.extend(roots(&slope, (lo, hi)));
    ends.push(hi);
    let mut out = Vec::new();
    for pair in ends.windows(2) {
        let (mut a, mut b) = (pair[0], pair[1]);
        let below = at(a) < 0.0;
        if below == (at(b) < 0.0) {
            continue;
        }
        for _ in 0..45 {
            let m = 0.5 * (a + b);
            if (at(m) < 0.0) == below {
                a = m;
            } else {
                b = m;
            }
        }
        out.push(0.5 * (a + b));
    }
    out
}

impl Donut {
    /// Its volume, by Pappus.
    pub fn volume(self) -> f64 {
        let whole = TAU * self.major * PI * self.minor * self.minor;
        if self.half { 0.5 * whole } else { whole }
    }

    fn holds(self, p: Point3<f64>) -> bool {
        (p.x.hypot(p.z) - self.major).hypot(p.y) < self.minor && !(self.half && p.z > 0.0)
    }

    /// How much of the line `o + t·d` over `span`, `d` a unit, is outside.
    fn outside(self, o: Point3<f64>, d: Vec3<f64>, span: (f64, f64)) -> f64 {
        let o = o - Point3::new(0.0, 0.0, 0.0);
        // `(|p|² + R² − r²)² − 4R²(x² + z²)`, zero on the torus.
        let (b, c) = (
            2.0 * o.dot(d),
            o.dot(o) + self.major * self.major - self.minor * self.minor,
        );
        let four = 4.0 * self.major * self.major;
        let quartic = [
            c * c - four * (o.x * o.x + o.z * o.z),
            2.0 * b * c - 2.0 * four * (o.x * d.x + o.z * d.z),
            b * b + 2.0 * c - four * (d.x * d.x + d.z * d.z),
            2.0 * b,
            1.0,
        ];
        let mut cuts = roots(&quartic, span);
        if self.half {
            cuts.extend(roots(&[o.z, d.z], span));
        }
        cuts.extend([span.0, span.1]);
        cuts.sort_by(f64::total_cmp);
        cuts.windows(2)
            .filter(|w| {
                let t = 0.5 * (w[0] + w[1]);
                !self.holds(Point3::new(0.0, 0.0, 0.0) + o + d * t)
            })
            .map(|w| w[1] - w[0])
            .sum()
    }

    /// The volume outside of the rod of radius `rc` whose axis is
    /// `at + t·d` over `span`.
    pub fn rod_outside(self, (at, d, span): (Point3<f64>, Vec3<f64>, (f64, f64)), rc: f64) -> f64 {
        let x = if d.x.abs() < 0.7 {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        };
        let x = (x - d * x.dot(d)).normalize();
        let y = d.cross(x);
        // Each chord of the rod's disc, and the lines through it, under the
        // sine that reads its ends as smooth.
        let line = |a: f64, b: f64| {
            let (s, c) = a.sin_cos();
            let o = at + x * (rc * s) + y * (rc * c * b.sin());
            self.outside(o, d, span) * rc * c * b.cos() * rc * c
        };
        let half = (-FRAC_PI_2, FRAC_PI_2);
        grid(&line, half, half, (600, 600))
    }

    /// The volume outside of the whole donut of the same radii about the
    /// axis `y` at `at`, `x` square to `y`.
    pub fn donut_outside(self, at: Point3<f64>, (x, y): (Vec3<f64>, Vec3<f64>)) -> f64 {
        let z = x.cross(y);
        let line = |turn: f64, a: f64| {
            let (s, c) = turn.sin_cos();
            let e = x * c + z * s;
            let (s, c) = a.sin_cos();
            let (rho, h) = (self.major + self.minor * s, self.minor * c);
            self.outside(at + e * rho, y, (-h, h)) * rho * h
        };
        grid(&line, (0.0, TAU), (-FRAC_PI_2, FRAC_PI_2), (600, 150))
    }
}
