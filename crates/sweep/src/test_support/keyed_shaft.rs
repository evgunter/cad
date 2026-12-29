//! **A shaft with keyways, flats and splines along it**, drawn with every
//! wall and free end inset by a thickness, and its volume in closed form: what
//! a shell of it is held to. Each of its walls is a plane or about its axis.

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use topo::{AtRestBody, BooleanResult};

use super::crossed_run::{BIG, REACH, rod_of_arcs};
use super::{finished, prism_at};

/// A slot along a [`Shaft`], open to its wall.
#[derive(Clone, Copy, Debug)]
pub struct Slot {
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
pub const fn keyway(turn: f64) -> Slot {
    Slot {
        half: Some(0.003),
        floor: 0.0065,
        turn,
        span: (-0.012, 0.012),
    }
}

/// How far a slot that runs out goes past the shaft's end.
pub const OUT: f64 = 2.0 * REACH;

impl Slot {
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
                let under_arc = w * (r.powi(2) - w.powi(2)).sqrt() + r.powi(2) * (w / r).asin();
                under_arc - 2.0 * w * f
            }
            None => r.powi(2) * (f / r).acos() - f * (r.powi(2) - f.powi(2)).sqrt(),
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
    pub slots: &'a [Slot],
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
        let mut body = finished("the shaft", rod, tol);
        for slot in self.slots.iter().map(|s| s.grown(t)) {
            let (w, far) = (slot.half.unwrap_or(2.0 * BIG), 2.0 * BIG);
            let outline = [(slot.floor, -w), (far, -w), (far, w), (slot.floor, w)];
            let outline = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
            let (z0, z1) = slot.span;
            let turn = Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::unit_z(),
                slot.turn.to_radians(),
            );
            let turn = geom_core::test_support::rigid(&turn, tol);
            let tool = topo::transform_rigid(&prism_at(outline, z0, z1 - z0, tol), &turn).unwrap();
            match topo::subtract(&body, &finished("a slot's tool", tool, tol), tol)? {
                BooleanResult::Body(cut) => body = cut.body,
                BooleanResult::Empty => panic!("a slot leaves the shaft"),
            }
        }
        Ok(body)
    }

    /// The volume of [`Self::inset`].
    #[must_use]
    pub fn volume(&self, t: f64) -> f64 {
        let (r, half) = (BIG - t, REACH - t);
        let taken = |slot: &Slot| {
            let slot = slot.grown(t);
            let long = slot.span.1.min(half) - slot.span.0.max(-half);
            slot.area(r) * long
        };
        PI * r.powi(2) * 2.0 * half - self.slots.iter().map(taken).sum::<f64>()
    }
}
