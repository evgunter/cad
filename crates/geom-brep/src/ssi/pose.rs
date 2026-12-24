//! **A far-placed piece read about a point of its own** (DESIGN
//! `[simple.conditioned]`: a stored form that loses digits is re-posed).
//!
//! A wall 900 m out holds its control points 1.1e-13 m apart, and a
//! residual formed from them in world coordinates rounds at that spacing,
//! whatever the wall's own size. Read about an anchor `o` of the piece's
//! own, the same stored numbers lose nothing: each coordinate `c` of the
//! piece is `c − o`, and per axis `o` is chosen so that every such
//! subtraction is exact (Sterbenz: `o/2 ≤ c ≤ 2o` for `o > 0`).
//! Translation moves no chart parameter, no derivative and no distance,
//! so a reading about `o` is the world reading, exactly, of the same
//! stored geometry.
//!
//! **Where an axis is read about zero.** Per axis the anchor is the
//! piece's coordinate nearest zero when every coordinate lies on one side
//! of zero within half again of it; otherwise that axis is read about
//! zero. That happens when the piece straddles zero on the axis, or its
//! extent `w` along it is more than half its least magnitude `m`; then
//! every coordinate is below `m + w < 3w`, so its spacing is already of
//! the piece's own size, and there is nothing to gain. Read about zero,
//! `c − 0` is `c` itself: nothing is subtracted, the reading is the world
//! reading of the stored numbers, and no allowance is added for it. A
//! partner's frame origin is one of the piece's points (its frame is
//! re-posed with it), so a partner whose origin stands far from the wall
//! on an axis reads that axis about zero too.
//!
//! **The write-back rule.** A door's results are put on the world grid
//! about its anchor before they are certified, and written back exactly;
//! a write-back that is not exact is a kernel bug and panics. A result
//! point `c` read about `o` is first replaced by `fl(c + o) − o`
//! ([`Anchor::snapped`]), the point about the anchor whose world point is
//! stored exactly, and the certificate is read on that point; the world
//! point is then `c + o`, which [`Anchor::written_back`] checks by a
//! two-sum. Every door that reads about an anchor writes its results
//! back through this module, and the snap is where a point the anchor
//! cannot hold is refused (a fit's, [`super::ends::CARRIER_OFF_GRID`]).
//!
//! **The doors that read about an anchor.** `plane_nurbs_ssi`;
//! `pair_section`'s spline × implicit arm (its classification past the
//! plane's hull and door, and its whole reading) and its spline-pair
//! arm; and the readings at a seed that topo's offset derivation takes,
//! [`super::ImplicitSection::read_about`] and
//! [`super::Section::branch_about`]. Each re-poses its operands about the
//! anchor of its pieces and writes its results back here. A march read
//! on world operands still reads its residuals about the pair's own point
//! ([`super::system::ImplicitChartR2`], [`super::system::ParametricPairR4`]),
//! and the points it emits stay the world operands' own.

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::exact::two_sum;
use geom_core::interval::Interval;
use geom_core::{Bounds, Point3, Vec3};

use super::enclose::Box3;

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
    /// the coordinate nearest zero, where every coordinate is finite and
    /// lies within half again of it on one side of zero; zero otherwise
    /// (module docs). Each subtraction is then exact by Sterbenz, and a
    /// two-sum checks it: one that rounds is a kernel bug and panics. A
    /// piece with a coordinate that is not finite is read about zero and
    /// refused by its door. Red under the `world-coordinates` mutant,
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
            if near != 0.0 && coords().all(f64::is_finite) {
                assert!(
                    coords().all(|c| exact(c, near)),
                    "a coordinate within half again of {near:e} is re-posed exactly (Sterbenz)"
                );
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
    /// `fl(p + o) − o`, the point about the anchor whose world point is
    /// stored exactly (the write-back rule, module docs); `None` where a
    /// step rounds, a point outside the anchor's reach (`o/2` to `2o`).
    pub(crate) fn snapped(self, p: Point3<f64>) -> Option<Point3<f64>> {
        let mut here = [0.0; 3];
        for (axis, h) in here.iter_mut().enumerate() {
            let (c, o) = (p.to_array()[axis], self.o[axis]);
            let up = c + o;
            let back = up - o;
            let (s, e) = two_sum(back, o);
            if !(up.is_finite() && s == up && e == 0.0) {
                return None;
            }
            *h = back;
        }
        Some(Point3::from_array(here))
    }

    /// **`b`, an enclosure read about the anchor, put on the world's grid
    /// outward**: per axis the least interval about the anchor holding
    /// `b` whose ends' world points are stored exactly, so the enclosure
    /// still holds what `b` held and its corners' write-back
    /// ([`Self::written_back`]) is exact; `None` where an end lies
    /// outside the anchor's reach. An axis that does not certify decides
    /// nothing and is kept as it is. The world's own anchor moves nothing.
    pub(crate) fn snapped_box(self, b: Box3) -> Option<Box3> {
        if self.is_world() {
            return Some(b);
        }
        let axis = |x: Interval, o: f64| -> Option<Interval> {
            let Some(ends) = x.ends() else {
                return Some(x);
            };
            // `lo + o` rounded down and `hi + o` rounded up, by the
            // two-sum's residual, each then moved back exactly.
            let end = |c: f64, down: bool| -> Option<f64> {
                let (s, e) = two_sum(c, o);
                let up = match (down, e) {
                    (true, e) if e < 0.0 => s.next_down(),
                    (false, e) if e > 0.0 => s.next_up(),
                    _ => s,
                };
                let back = up - o;
                let (t, r) = two_sum(back, o);
                (up.is_finite() && t == up && r == 0.0).then_some(back)
            };
            Some(Interval::from_bounds(
                end(ends.lo(), true)?,
                end(ends.hi(), false)?,
            ))
        };
        Some(Box3 {
            x: axis(b.x, self.o[0])?,
            y: axis(b.y, self.o[1])?,
            z: axis(b.z, self.o[2])?,
        })
    }

    /// `carrier`, a net read about the anchor, with each control point
    /// [`Self::snapped`]: its knots and weights kept; `None` where a
    /// control point lies outside the anchor's reach. The world's own
    /// anchor snaps nothing.
    pub(crate) fn carrier_snapped(self, carrier: &NurbsCurve3<f64>) -> Option<NurbsCurve3<f64>> {
        if self.is_world() {
            return Some(carrier.clone());
        }
        let off = core::cell::Cell::new(false);
        let snapped = carrier.map_points(|c| {
            self.snapped(c).unwrap_or_else(|| {
                off.set(true);
                c
            })
        });
        (!off.get()).then_some(snapped)
    }

    /// **`p`, a point on the world's grid about the anchor
    /// ([`Self::snapped`]), written back**: `p + o`, exact. A point not on
    /// the grid was certified where it cannot be stored, which is a kernel
    /// bug, and panics.
    pub(crate) fn written_back(self, p: Point3<f64>) -> Point3<f64> {
        let mut world = [0.0; 3];
        for (axis, w) in world.iter_mut().enumerate() {
            let (c, o) = (p.to_array()[axis], self.o[axis]);
            let (s, e) = two_sum(c, o);
            assert!(
                s.is_finite() && e == 0.0,
                "a result read about {o:e} is written back exactly: {c:e} + {o:e} rounds by {e:e}"
            );
            *w = s;
        }
        Point3::from_array(world)
    }

    /// `carrier`, a net on the world's grid about the anchor, written
    /// back: each control point by [`Self::written_back`], its knots and
    /// weights kept (a translation is affine, and the net is stored
    /// Euclidean).
    pub(crate) fn carrier_written_back(self, carrier: &NurbsCurve3<f64>) -> NurbsCurve3<f64> {
        carrier.map_points(|c| self.written_back(c))
    }

    /// **`curve`, a carrier on the world's grid about the anchor, written
    /// back**: a spline's control points each by [`Self::written_back`],
    /// its knots and weights kept. A re-posed door's carriers are its
    /// fitted splines and its wall's rows; a closed form is never one.
    pub(crate) fn curve_written_back(self, curve: &Curve3<f64>) -> Curve3<f64> {
        match curve {
            Curve3::Nurbs(net) => {
                Curve3::Nurbs(std::sync::Arc::new(self.carrier_written_back(net)))
            }
            Curve3::Periodic(p) => {
                Curve3::Periodic(std::sync::Arc::new(p.map_points(|c| self.written_back(c))))
            }
            Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
                unreachable!("a re-posed door's carrier is a spline")
            }
        }
    }

    /// **A branch read about the anchor, written back**: its carrier by
    /// [`Self::curve_written_back`], and its witness read on the world
    /// carrier. Everything else a branch holds is a chart's or a
    /// distance, which a translation leaves alone.
    pub(crate) fn branch_written_back(self, b: super::SsiBranch) -> super::SsiBranch {
        if self.is_world() {
            return b;
        }
        let carrier = self.curve_written_back(&b.carrier);
        let witness = carrier.mid_point(b.params.0, b.params.1);
        super::SsiBranch {
            carrier,
            witness,
            ..b
        }
    }

    /// **An outcome read about the anchor, written back**: each branch by
    /// [`Self::branch_written_back`]. Its regions are a chart's, which a
    /// translation leaves alone.
    pub(crate) fn outcome_written_back(self, outcome: super::SsiOutcome) -> super::SsiOutcome {
        super::SsiOutcome {
            branches: outcome
                .branches
                .into_iter()
                .map(|b| self.branch_written_back(b))
                .collect(),
            ..outcome
        }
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
    /// axes kept. The origin is one of the points the anchor was chosen
    /// over ([`Self::of_net`]), so on every axis the anchor reads about a
    /// point of its own its subtraction is exact, and a two-sum checks it:
    /// a door that chose its anchor without the partner's origin is a
    /// kernel bug, and panics here. An axis read about zero subtracts
    /// nothing, so it is not checked: there a coordinate that is not
    /// finite stays as it is, and its door refuses it
    /// ([`Self::of`]). A NURBS or approximating partner is a piece of its
    /// own and is never handed here.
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
                let origin = frame.origin();
                assert!(
                    (0..3).all(|axis| {
                        let o = self.o[axis];
                        o == 0.0 || exact(origin.to_array()[axis], o)
                    }),
                    "a partner's origin is re-posed exactly about its anchor: {:?} about {:?}",
                    origin.to_array(),
                    self.o
                );
                *frame = frame.with_origin(self.about(origin));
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
    use geom_core::test_support::RawEnds;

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
            assert_eq!(
                a.offset().to_array(),
                [0.0; 3],
                "the mutant reads about zero"
            );
            return;
        }
        assert_eq!(a.offset().to_array(), [0.0, 900.0, 0.0]);
        for p in points {
            let q = a.about(p);
            assert!((q + a.offset()).same_bits(p), "exact: {p:?}");
        }
        let neg = Anchor::of([Point3::new(-700.5, 0.0, 0.0), Point3::new(-700.0, 0.0, 0.0)]);
        assert_eq!(neg.offset().x, -700.0, "the coordinate nearest zero");
    }

    /// **A point put on the grid writes back exactly; one that is not
    /// panics.** About an anchor 900 m out, a point read about it is
    /// snapped to `fl(c + o) − o`, whose write-back is exact and is the
    /// world point that snap stored; the unsnapped point's sum rounds,
    /// and its write-back is a kernel bug.
    #[test]
    fn a_point_on_the_grid_writes_back_exactly() {
        let a = Anchor {
            o: [0.0, 900.0, 0.0],
        };
        let p = Point3::new(0.1, 0.123_456_789_012_345_6, -0.3);
        let q = a.snapped(p).expect("within the anchor's reach");
        let w = a.written_back(q);
        assert_eq!(w.to_array(), [0.1, 900.0 + 0.123_456_789_012_345_6, -0.3]);
        assert!((w - a.offset()).same_bits(q), "exact both ways");
        assert!(
            a.snapped(Point3::new(0.0, 1e20, 0.0)).is_none(),
            "past its reach"
        );
    }

    /// The unsnapped point of [`a_point_on_the_grid_writes_back_exactly`]
    /// panics on its write-back.
    #[test]
    #[should_panic(expected = "written back exactly")]
    fn a_write_back_that_rounds_panics() {
        let a = Anchor {
            o: [0.0, 900.0, 0.0],
        };
        let _ = a.written_back(Point3::new(0.0, 0.123_456_789_012_345_6, 0.0));
    }

    /// **An enclosure is snapped outward**: the snapped box holds the
    /// box, and its corners write back exactly.
    #[test]
    fn a_snapped_box_holds_its_box_and_writes_back_exactly() {
        let a = Anchor {
            o: [700.0, 0.0, 0.0],
        };
        let i = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
        let b = Box3 {
            x: i(0.100_000_000_000_001, 0.100_000_000_000_002),
            y: i(-1.0, 1.0),
            z: i(0.5, 0.5),
        };
        let s = a.snapped_box(b).expect("within the anchor's reach");
        for (bx, sx) in [(b.x, s.x), (b.y, s.y), (b.z, s.z)] {
            assert!(
                sx.lo() <= bx.lo() && bx.hi() <= sx.hi(),
                "{sx:?} holds {bx:?}"
            );
        }
        for c in [s.x.lo(), s.x.hi()] {
            let (w, e) = two_sum(c, 700.0);
            assert_eq!(e, 0.0, "{c:e} writes back exactly to {w:e}");
        }
    }

    /// **A piece just past the margin reads about zero, and nothing
    /// panics.** Along `x` the piece runs from `1 + 2⁻⁵²` to
    /// `3 + 2⁻⁵¹`, past half again of its least coordinate, so that axis
    /// is read about zero; an anchor chosen with a wider margin would
    /// subtract `1 + 2⁻⁵²` from `3 + 2⁻⁵¹`, which rounds, and the
    /// exactness assert would panic on geometry a user can write.
    #[test]
    fn a_piece_past_the_margin_reads_about_zero_without_panicking() {
        let lo = 1.0 + f64::EPSILON;
        let hi = 3.0 + 2.0 * f64::EPSILON;
        let a = Anchor::of([Point3::new(lo, 0.0, 0.0), Point3::new(hi, 0.0, 0.0)]);
        assert_eq!(a.offset().to_array(), [0.0; 3]);
    }

    /// **The partner's origin is in the anchor.** A wall about
    /// `(300.1, -520.7, 700.3)` and a plane whose origin stands at
    /// `(1000.1, -820.7, 700.65)`: along `x` and `y` the origin lies past
    /// half again of the wall's nearest coordinate, so those axes are read
    /// about zero, and along `z`, where both share a point, about the
    /// wall's; on every axis the origin re-poses exactly. An anchor chosen
    /// over the wall alone would read `x` about 300.1 and round the
    /// origin's subtraction.
    #[test]
    fn the_partners_origin_re_poses_exactly() {
        let o = [300.1, -520.7, 700.3];
        let wall =
            super::super::four::tests::bilinear(|i, j| [o[0] + i, o[1] + j, o[2] + 0.3 * i * j]);
        let origin = Point3::new(700.0 + o[0], -300.0 + o[1], 0.35 + o[2]);
        let a = Anchor::of_net(&[&wall], Some(origin));
        for (axis, (&c, &oa)) in origin
            .to_array()
            .iter()
            .zip(&a.offset().to_array())
            .enumerate()
        {
            assert!(exact(c, oa), "axis {axis}: {c:e} about {oa:e}");
        }
        assert!((a.about(origin) + a.offset()).same_bits(origin));
        if !super::super::march::mutant("world-coordinates") {
            assert_eq!(a.offset().to_array()[..2], [0.0; 2], "x and y about zero");
            assert_eq!(a.offset().z, o[2], "z about the wall's nearest");
        }
    }

    /// **An axis read about zero moves nothing** (module docs): a piece
    /// that straddles zero along `x`, or whose extent along `z` passes
    /// half its least magnitude, reads those axes about zero; there `c −
    /// 0` is `c`, its snap is itself, and its write-back is itself, bit
    /// for bit, so the reading is the world reading of the stored numbers.
    #[test]
    fn an_axis_read_about_zero_moves_nothing() {
        let points = [Point3::new(-0.4, 900.0, 2.0), Point3::new(0.6, 900.3, 3.5)];
        let a = Anchor::of(points);
        let o = a.offset().to_array();
        assert_eq!(
            (o[0], o[2]),
            (0.0, 0.0),
            "x straddles zero, z spans 2 to 3.5"
        );
        if !super::super::march::mutant("world-coordinates") {
            assert_eq!(o[1], 900.0, "y is read about its own point");
        }
        for p in points {
            let (about, snapped) = (a.about(p), a.snapped(a.about(p)).expect("on the grid"));
            for (axis, &oa) in o.iter().enumerate() {
                if oa == 0.0 {
                    let bits = |q: Point3<f64>| q.to_array()[axis].to_bits();
                    assert_eq!(bits(about), bits(p));
                    assert_eq!(bits(snapped), bits(p));
                    assert_eq!(bits(a.written_back(snapped)), bits(p));
                }
            }
        }
    }
}
