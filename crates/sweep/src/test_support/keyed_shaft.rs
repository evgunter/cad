//! **A shaft with keyways, flats and splines along it**, drawn with every
//! wall and free end inset by a thickness, and its volume in closed form: what
//! a shell of it is held to. Each of its walls is a plane or about its axis.
//! A [`Shaft`] is of one radius; a [`Turned`] one has steps, chamfers and
//! tapers.

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Real, Tol, Vec3};
use topo::{AtRestBody, BooleanResult};

use super::crossed_run::{BIG, REACH, placed, rod_of_arcs};
use super::{finished, prism_at, revolved_about_y};

/// A slot along a [`Shaft`], open to its wall.
#[derive(Clone, Copy, Debug)]
pub struct Keyway {
    /// Half its width; a flat has none, and takes all past its floor.
    pub half: Option<f64>,
    /// How far its floor stands from the shaft's axis.
    pub floor: f64,
    /// Its turn about the shaft, in degrees.
    pub turn: f64,
    /// Where it ends along the shaft; past an end of the shaft it runs out.
    pub span: (f64, f64),
}

/// A keyway of half width 3 mm and depth 3.5 mm between two ends, turned
/// `turn` degrees.
#[must_use]
pub const fn keyway(turn: f64) -> Keyway {
    Keyway {
        half: Some(0.003),
        floor: 0.0065,
        turn,
        span: (-0.012, 0.012),
    }
}

/// How far a slot that runs out goes past the shaft's end.
pub const OUT: f64 = 2.0 * REACH;

impl Keyway {
    /// The slot with each wall of it moved into the shaft by `t`.
    fn grown(self, t: f64) -> Self {
        Self {
            half: self.half.map(|w| w + t),
            floor: self.floor - t,
            span: (self.span.0 - t, self.span.1 + t),
            ..self
        }
    }

    /// The area it takes off a disc of radius `r`, whose edge it cuts beyond
    /// its floor.
    fn area(self, r: f64) -> f64 {
        let f = self.floor;
        match self.half {
            Some(w) => {
                let under_arc = w * (r.powi(2) - w.powi(2)).sqrt() + r.powi(2) * Real::asin(w / r);
                under_arc - 2.0 * w * f
            }
            None => r.powi(2) * Real::acos(f / r) - f * (r.powi(2) - f.powi(2)).sqrt(),
        }
    }
}

/// A shaft of radius [`BIG`] about `z` over `|z| ≤` [`REACH`], its outline in
/// `arcs` arcs, the first from `seam` degrees round, and its slots, which
/// stand clear of each other.
#[derive(Clone, Copy, Debug)]
pub struct Shaft<'a> {
    pub arcs: usize,
    pub seam: f64,
    pub slots: &'a [Keyway],
}

impl Shaft<'_> {
    /// The shaft with every wall and free end inset by `t`.
    ///
    /// # Errors
    ///
    /// The boolean's.
    pub fn inset(&self, t: f64, tol: Tol) -> Result<AtRestBody<f64>, topo::BooleanError> {
        let half = REACH - t;
        let rod = rod_of_arcs(BIG - t, (-half, half), self.arcs, self.seam, tol);
        slotted(finished("the shaft", rod, tol), self.slots, t, tol)
    }

    /// The volume of [`Self::inset`].
    #[must_use]
    pub fn volume(&self, t: f64) -> f64 {
        let (r, half) = (BIG - t, REACH - t);
        let taken = |slot: &Keyway| {
            let slot = slot.grown(t);
            let long = slot.span.1.min(half) - slot.span.0.max(-half);
            slot.area(r) * long
        };
        PI * r.powi(2) * 2.0 * half - self.slots.iter().map(taken).sum::<f64>()
    }
}

/// `body`, a shaft about `z`, less `slots`, each grown by `t`.
fn slotted(
    mut body: AtRestBody<f64>,
    slots: &[Keyway],
    t: f64,
    tol: Tol,
) -> Result<AtRestBody<f64>, topo::BooleanError> {
    for slot in slots.iter().map(|s| s.grown(t)) {
        let (w, far) = (slot.half.unwrap_or(2.0 * BIG), 2.0 * BIG);
        let outline = [(slot.floor, -w), (far, -w), (far, w), (slot.floor, w)];
        let outline = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
        let (z0, z1) = slot.span;
        let turn =
            Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), slot.turn.to_radians());
        let turn = geom_core::test_support::rigid(&turn, tol);
        let tool = topo::transform_rigid(&prism_at(outline, z0, z1 - z0, tol), &turn).unwrap();
        match topo::subtract(&body, &finished("a slot's tool", tool, tol), tol)? {
            BooleanResult::Body(cut) => body = cut.body,
            BooleanResult::Empty => panic!("a slot leaves the shaft"),
        }
    }
    Ok(body)
}

/// A shaft turned about `z` in one piece, so with one seam, at `seam` degrees,
/// and its slots, which stand clear of each other.
#[derive(Clone, Copy, Debug)]
pub struct Turned<'a> {
    /// The corners of its profile, `(radius, z)`, from its bottom end to its
    /// top one. Each end is square to the axis.
    pub profile: &'a [(f64, f64)],
    pub seam: f64,
    pub slots: &'a [Keyway],
}

impl Turned<'_> {
    /// The profile with every side of it moved into the shaft by `t`.
    fn drawn(&self, t: f64) -> Vec<(f64, f64)> {
        let at = self.profile;
        // Each side as its outward normal and how far along that it stands.
        let mut sides = vec![((0.0, -1.0), -at[0].1 - t)];
        sides.extend(at.windows(2).map(|w| {
            let (dr, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let long = (dr.powi(2) + dz.powi(2)).sqrt();
            let (a, b) = (dz / long, -dr / long);
            ((a, b), a * w[0].0 + b * w[0].1 - t)
        }));
        sides.push(((0.0, 1.0), at[at.len() - 1].1 - t));
        let meet = |w: &[((f64, f64), f64)]| {
            let (((a, b), c), ((d, e), f)) = (w[0], w[1]);
            let det = a * e - b * d;
            ((c * e - b * f) / det, (a * f - c * d) / det)
        };
        sides.windows(2).map(meet).collect()
    }

    /// The shaft with every wall and free end inset by `t`.
    ///
    /// # Errors
    ///
    /// The boolean's.
    pub fn inset(&self, t: f64, tol: Tol) -> Result<AtRestBody<f64>, topo::BooleanError> {
        let sides = self.drawn(t);
        let (low, high) = (sides[0].1, sides[sides.len() - 1].1);
        let round = [(0.0, low)].into_iter().chain(sides).chain([(0.0, high)]);
        let round = round.map(|(r, z)| (Point2::new(r, z), 0.0)).collect();
        let about_y = revolved_about_y(round, crate::Revolution::Full, tol);
        let still = Vec3::new(0.0, 0.0, 0.0);
        let up = placed(&about_y, (Vec3::unit_x(), PI / 2.0), still, tol);
        let turned = placed(&up, (Vec3::unit_z(), self.seam.to_radians()), still, tol);
        slotted(turned, self.slots, t, tol)
    }

    /// The volume of [`Self::inset`]: the area of its section, summed along
    /// each stretch of the profile and of a slot over it.
    #[must_use]
    pub fn volume(&self, t: f64) -> f64 {
        let slots: Vec<Keyway> = self.slots.iter().map(|s| s.grown(t)).collect();
        let sum = |(r0, z0): (f64, f64), (r1, z1): (f64, f64)| {
            let r = |z: f64| r0 + (r1 - r0) * (z - z0) / (z1 - z0);
            let whole = PI * (z1 - z0) * (r0.powi(2) + r0 * r1 + r1.powi(2)) / 3.0;
            let taken = |slot: &Keyway| {
                let (a, b) = (slot.span.0.max(z0), slot.span.1.min(z1));
                if a < b {
                    simpson(|z| slot.area(r(z)), (a, b))
                } else {
                    0.0
                }
            };
            whole - slots.iter().map(taken).sum::<f64>()
        };
        let sides = self.drawn(t);
        let along = sides.windows(2).filter(|w| w[0].1 < w[1].1);
        along.map(|w| sum(w[0], w[1])).sum()
    }
}

/// The integral of `f`, smooth over `(a, b)`.
fn simpson(f: impl Fn(f64) -> f64, (a, b): (f64, f64)) -> f64 {
    // work-bound: unspendable — every step is summed, and the volume a row holds a shell to is
    // exact to rounding at this many
    const STEPS: i32 = 256;
    let h = (b - a) / f64::from(STEPS);
    let weight = |k| match k {
        0 | STEPS => 1.0,
        k if k % 2 == 1 => 4.0,
        _ => 2.0,
    };
    let at = |k: i32| weight(k) * f(a + h * f64::from(k));
    (0..=STEPS).map(at).sum::<f64>() * h / 3.0
}
