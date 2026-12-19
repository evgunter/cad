//! **A far-placed piece read about a point of its own** (DESIGN
//! `[simple.conditioned]`: a stored form that loses digits is re-posed).
//!
//! A wall 900 m out holds its control points 1.1e-13 m apart, and a
//! residual formed from them in world coordinates rounds at that spacing,
//! whatever the wall's own size. Read about an anchor `o` of the piece's
//! own, the same stored numbers lose nothing: each coordinate `c` of the
//! piece is `c − o`, and per axis `o` is chosen so that every such
//! subtraction is exact (Sterbenz: `o/2 ≤ c ≤ 2o` for `o > 0`), which a
//! two-sum then checks of every number re-posed. An axis on which the
//! piece reaches within twice its extent of zero, or a subtraction
//! rounds, is read about zero: there the coordinates are already nearly
//! as fine as the piece. Translation moves no chart parameter, no derivative and no
//! distance, so a reading about `o` is the world reading, exactly, of the
//! same stored geometry.
//!
//! The march's residuals read their operands re-posed
//! ([`super::system::ImplicitChartR2`], [`super::system::ParametricPairR4`]);
//! the points a march emits stay the world operands' own.

use geom::{NurbsSurface, Surface};
use geom_core::exact::two_sum;
use geom_core::{Point3, Vec3};

/// **An anchor**: the point a piece is read about (module docs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Anchor {
    o: [f64; 3],
}

/// Whether `c − o` is exact: its two-sum carries no residual.
fn exact(c: f64, o: f64) -> bool {
    let (d, e) = two_sum(c, -o);
    d.is_finite() && e == 0.0
}

impl Anchor {
    /// **The anchor of a piece whose coordinates are `points`**: per axis
    /// the coordinate nearest zero, where every coordinate lies within
    /// half again of it on one side of zero and each subtraction is
    /// exact; zero otherwise. Red under the `world-coordinates` mutant,
    /// which reads every piece about zero.
    pub(crate) fn of(points: impl IntoIterator<Item = Point3<f64>> + Clone) -> Self {
        if super::march::mutant("world-coordinates") {
            return Self { o: [0.0; 3] };
        }
        let mut o = [0.0; 3];
        for (axis, slot) in o.iter_mut().enumerate() {
            let coords = || points.clone().into_iter().map(|p| p.to_array()[axis]);
            let (lo, hi) = coords().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), c| {
                (lo.min(c), hi.max(c))
            });
            // Within half again of its least magnitude, so that a point a
            // quarter of that past the piece (a fitted carrier's
            // overshoot) is still read exactly.
            let near = if lo > 0.0 && hi <= 1.5 * lo {
                lo
            } else if hi < 0.0 && lo >= 1.5 * hi {
                hi
            } else {
                0.0
            };
            if near != 0.0 && coords().all(|c| exact(c, near)) {
                *slot = near;
            }
        }
        Self { o }
    }

    /// The anchor of `wall` and, when given, the point `partner` its
    /// partner's frame stands on, so both are re-posed exactly.
    pub(crate) fn of_net(walls: &[&NurbsSurface<f64>], partner: Option<Point3<f64>>) -> Self {
        let points = walls
            .iter()
            .flat_map(|w| w.control().iter().copied())
            .chain(partner);
        Self::of(points.collect::<Vec<_>>())
    }

    /// The world's own anchor: nothing re-posed.
    pub(crate) const WORLD: Self = Self { o: [0.0; 3] };

    /// **`p`, a point read about the anchor, put on the world's grid**:
    /// the point about the anchor whose world point is stored exactly,
    /// `fl(p + o) − o`, and that world point; `None` where either step
    /// rounds (a point outside the anchor's reach, `o/2` to `2o`).
    pub(crate) fn on_grid(self, p: Point3<f64>) -> Option<(Point3<f64>, Point3<f64>)> {
        let mut here = [0.0; 3];
        let mut world = [0.0; 3];
        for (axis, (h, w)) in here.iter_mut().zip(world.iter_mut()).enumerate() {
            let (c, o) = (p.to_array()[axis], self.o[axis]);
            let up = c + o;
            let back = up - o;
            let (s, e) = two_sum(back, o);
            if !(up.is_finite() && s == up && e == 0.0) {
                return None;
            }
            (*h, *w) = (back, up);
        }
        Some((Point3::from_array(here), Point3::from_array(world)))
    }

    /// Whether this anchor is the world's own, zero on every axis.
    pub(crate) fn is_world(self) -> bool {
        self.o == [0.0; 3]
    }

    /// The offset from world coordinates to the anchor's.
    pub(crate) fn offset(self) -> Vec3<f64> {
        Vec3::from_array(self.o)
    }

    /// `p` read about the anchor: `p − o`, exact for every point the
    /// anchor was chosen over.
    pub(crate) fn about(self, p: Point3<f64>) -> Point3<f64> {
        p - self.offset()
    }

    /// `wall` read about the anchor: its control points re-posed, its
    /// knots and weights kept (a translation is affine, and the net is
    /// stored Euclidean: [`NurbsSurface::map_points`]).
    pub(crate) fn wall(self, wall: &NurbsSurface<f64>) -> NurbsSurface<f64> {
        if self.o == [0.0; 3] {
            return wall.clone();
        }
        wall.map_points(|p| self.about(p))
    }

    /// `partner` read about the anchor: its frame's origin re-posed, its
    /// axes kept. A NURBS or approximating partner is a piece of its own
    /// and is never handed here.
    pub(crate) fn partner(self, partner: &Surface<f64>) -> Surface<f64> {
        let mut posed = partner.clone();
        if self.o == [0.0; 3] {
            return posed;
        }
        match &mut posed {
            Surface::Plane { frame, .. }
            | Surface::Cylinder { frame, .. }
            | Surface::Sphere { frame, .. }
            | Surface::Cone { frame, .. }
            | Surface::Torus { frame, .. }
            | Surface::Spindle { frame, .. } => {
                *frame = frame.with_origin(self.about(frame.origin()));
            }
            Surface::Nurbs(_) | Surface::Approx(_) => {
                unreachable!("an implicit partner has a frame")
            }
        }
        posed
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// **A far piece is read about a coordinate of its own, exactly; a
    /// piece reaching near zero is read about zero.** Along `y` the piece
    /// lies at 900 m and its anchor is its least coordinate there, every
    /// subtraction exact; along `x` it reaches from 0.1 to 1.05, past
    /// twice its least, and along `z` it touches zero.
    #[test]
    fn a_far_piece_is_read_about_a_coordinate_of_its_own() {
        let points = [
            Point3::new(0.1, 900.0, 0.0),
            Point3::new(1.05, 900.3, 0.8),
            Point3::new(0.7, 900.123_456_789, 0.4),
        ];
        let a = Anchor::of(points);
        if super::super::march::mutant("world-coordinates") {
            assert_eq!(a.offset().to_array(), [0.0; 3], "the mutant reads about zero");
            return;
        }
        assert_eq!(a.offset().to_array(), [0.0, 900.0, 0.0]);
        for p in points {
            let q = a.about(p);
            assert_eq!((q + a.offset()).to_array(), p.to_array(), "exact: {p:?}");
        }
        let neg = Anchor::of([Point3::new(-700.5, 0.0, 0.0), Point3::new(-700.0, 0.0, 0.0)]);
        assert_eq!(neg.offset().x, -700.0, "the coordinate nearest zero");
    }
}
