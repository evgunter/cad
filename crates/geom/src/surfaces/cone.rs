//! **A cone as its surface holds it**: a point of its axis, its radius
//! there, and its slope (`crates/geom-core/README.md`, "Where a carrier
//! is held").
//!
//! The point is the origin of the cone's frame. The radius there is
//! decided positive at a **circle**, and zero exactly at the **apex**:
//! one that is neither has no way in ([`ConeHold`]). A held point is a
//! choice of coordinates on one cone, so every formula reads the radius
//! as the number it is ([`Cone::radius`]), and none asks where the cone
//! is held.
//!
//! **The chart is measured from the held point.** `v` runs along the
//! generator from the held circle, and the apex stands at
//! [`Cone::apex_v`]. The formulas of a point are formed from the radius
//! at its height, `r + k·h`, and never from the apex, which stands `r/k`
//! off and far away on a slender cone.
//!
//! **The held point is not the apex**, so the fields are private: a
//! reader asks [`Cone::apex`] for the one and [`Cone::held_point`] for
//! the other.
//!
//! ```compile_fail,E0616
//! fn read(cone: geom::Cone<f64>) -> geom::Frame<f64> {
//!     cone.frame
//! }
//! ```

use core::fmt;

use geom_core::lift::{Lift, TryLift};
use geom_core::{Point3, Real, UnitVec3, Vec3};

use super::{ConeSlope, Radius, SurfaceDatum, SurfaceJet};
use crate::datum::{AnalyticData, DatumValue};
use crate::{Frame, Line, azimuth};

/// **Where on its axis a cone is held** (the module docs).
#[derive(Clone, Copy, Debug)]
pub enum ConeHold<T: Real> {
    /// At its apex, where its radius is zero exactly.
    Apex,
    /// At a circle of this radius. The cone opens along its axis, so its
    /// apex stands behind the held point.
    Circle(Radius<T>),
}

/// **A cone** (the module docs): see [`crate::Surface::Cone`] for its
/// chart.
#[derive(Clone, Copy)]
pub struct Cone<T: Real> {
    /// The held point, the axis that the radius grows along, and the
    /// seam.
    frame: Frame<T>,
    hold: ConeHold<T>,
    slope: ConeSlope<T>,
}

/// A cone held at its apex reads as the frame and the slope that state
/// it, and one held at a circle has its radius beside them.
impl<T: Real> fmt::Debug for Cone<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { frame, hold, slope } = self;
        let mut out = f.debug_struct("Cone");
        out.field("frame", frame);
        if let ConeHold::Circle(radius) = hold {
            out.field("radius", radius);
        }
        out.field("slope", slope).finish()
    }
}

impl<T: Real> Cone<T> {
    /// The cone of `slope` whose apex is `frame`'s origin, opening along
    /// its axis.
    #[must_use]
    pub fn at_apex(frame: Frame<T>, slope: ConeSlope<T>) -> Self {
        let hold = ConeHold::Apex;
        Self { frame, hold, slope }
    }

    /// The cone of `slope` whose circle about `frame`'s origin, square to
    /// its axis, has `radius`, opening along that axis.
    #[must_use]
    pub fn at_circle(frame: Frame<T>, radius: Radius<T>, slope: ConeSlope<T>) -> Self {
        let hold = ConeHold::Circle(radius);
        Self { frame, hold, slope }
    }

    /// This cone in another place: the same radius and slope about
    /// `frame`, which keeps every `(u, v)`.
    #[must_use]
    pub fn placed(self, frame: Frame<T>) -> Self {
        Self { frame, ..self }
    }

    /// **The other half of the double cone**: the cone of the same slope
    /// and apex that opens the other way, held as far from the apex as this
    /// one is. Its seam is kept, so its azimuth runs back; and its chart
    /// normal points away from the axis as this one's does, so the double
    /// cone's normal at a point is the one of the half that the point is on.
    #[must_use]
    pub fn opposite(&self) -> Self {
        let across = match self.hold {
            ConeHold::Apex => self.frame,
            ConeHold::Circle(radius) => {
                let to_apex = self.axis() * (radius.get() / self.slope.get());
                self.frame.translated(-(to_apex + to_apex))
            }
        };
        self.placed(across.reversed())
    }

    /// The frame it is held in. **Its origin is the held point, and not
    /// the apex.**
    #[must_use]
    pub fn held_frame(&self) -> Frame<T> {
        self.frame
    }

    /// [`Self::held_frame`], to place the cone again.
    pub fn held_frame_mut(&mut self) -> &mut Frame<T> {
        &mut self.frame
    }

    /// The point of the axis that it is held at.
    #[must_use]
    pub fn held_point(&self) -> Point3<T> {
        self.frame.origin()
    }

    /// Where on its axis it is held, for a mint or a telling. A formula
    /// reads [`Self::radius`].
    #[must_use]
    pub fn hold(&self) -> ConeHold<T> {
        self.hold
    }

    /// The radius `r` at the held point: an exact zero at the apex.
    #[must_use]
    pub fn radius(&self) -> T {
        match self.hold {
            ConeHold::Apex => T::zero(),
            ConeHold::Circle(radius) => radius.get(),
        }
    }

    /// The axis that the radius grows along.
    #[must_use]
    pub fn axis(&self) -> Vec3<T> {
        self.frame.axis()
    }

    /// [`Self::axis`] as the unit it is.
    #[must_use]
    pub fn axis_unit(&self) -> UnitVec3<T> {
        self.frame.axis_unit()
    }

    /// The seam direction.
    #[must_use]
    pub fn u_ref(&self) -> Vec3<T> {
        self.frame.u_ref()
    }

    /// The axis as a line from the held point.
    #[must_use]
    pub fn axis_line(&self) -> Line<T> {
        self.frame.axis_line()
    }

    /// The slope `k = tan α`.
    #[must_use]
    pub fn slope(&self) -> ConeSlope<T> {
        self.slope
    }

    /// **The apex.** The stored point where the cone is held there, and
    /// otherwise the held point less `axis·(r/k)`.
    ///
    /// **Ask it over a region that reaches the apex, and nowhere else.**
    /// The quotient carries the radius's and the slope's rounding out to
    /// the apex, which a slender cone has kilometres from its wall. A
    /// reading of the wall is formed from [`Self::radius_at`].
    #[must_use]
    pub fn apex(&self) -> Point3<T> {
        match self.hold {
            ConeHold::Apex => self.held_point(),
            ConeHold::Circle(radius) => {
                self.held_point() - self.axis() * (radius.get() / self.slope.get())
            }
        }
    }

    /// The cone's frame moved to its apex, for a reader that writes the
    /// cone about it: asked where [`Self::apex`] is, and no nearer the
    /// wall.
    #[must_use]
    pub fn apex_frame(&self) -> Frame<T> {
        self.frame.with_origin(self.apex())
    }

    /// The apex's `v`: `−r/sin α`, as well conditioned as
    /// [`Self::apex`].
    #[must_use]
    pub fn apex_v(&self) -> T {
        T::zero() - self.radius() / self.slope.sin()
    }

    /// **The signed slant from the apex of the parallel at `v`**: positive
    /// on the nappe that opens along the axis, negative on its mirror, and
    /// the length that a reader of the chart's rows takes from the apex
    /// wherever the cone is held. It errs by a rounding of the larger of
    /// `v` and [`Self::apex_v`], so its size is good to a rounding of its
    /// own but beside a far apex.
    #[must_use]
    pub fn slant_from_apex(&self, v: T) -> T {
        v - self.apex_v()
    }

    /// Where the ruling of the chart's azimuth `radial`, a unit square to
    /// the axis, passes the held circle: `v` runs from there along
    /// `axis·cos α + radial·sin α`.
    #[must_use]
    pub fn ruling_base(&self, radial: Vec3<T>) -> Point3<T> {
        self.held_point() + radial * self.radius()
    }

    /// The signed radius at the height `h` above the held point,
    /// `r + k·h`: positive on the nappe that opens along the axis, and
    /// negative on its mirror.
    #[must_use]
    pub fn radius_at(&self, h: T) -> T {
        self.radius() + h * self.slope.get()
    }

    /// The signed radius at the slant `v`, `r + v·sin α`.
    #[must_use]
    pub fn radius_along(&self, v: T) -> T {
        self.radius() + v * self.slope.sin()
    }

    /// **The height above the apex of a point `h` above the held point**,
    /// `(r + k·h)/k`: positive on the nappe that opens along the axis,
    /// negative on its mirror, and the one length that a margin reads a
    /// nappe by, wherever the cone is held. It errs by a rounding of the
    /// apex's own height, which only a point beside a far apex feels. A
    /// reader that wants the sign alone has it from [`Self::radius_at`].
    #[must_use]
    pub fn above_apex(&self, h: T) -> T {
        self.radius_at(h) / self.slope.get()
    }

    /// `p`'s offset from the axis, and the cone's signed radius at its
    /// height. The offset is a difference of vectors, so it stays good near
    /// the axis.
    fn meridian(&self, p: Point3<T>) -> (Vec3<T>, T) {
        let q = p - self.held_point();
        let h = q.dot(self.axis());
        (q - self.axis() * h, self.radius_at(h))
    }

    /// **`p`'s distance from the cone, signed**: positive outside, negative
    /// on the axis's side, and to the apex from behind it
    /// ([`ConeSlope::signed_distance`]).
    #[must_use]
    pub fn signed_distance(&self, p: Point3<T>) -> T {
        let (w, radius) = self.meridian(p);
        self.slope.signed_distance(w.norm(), radius)
    }

    /// How far along its ruling from the apex `p`'s foot stands, negative
    /// where `p` is behind the apex ([`ConeSlope::along_ruling`]).
    #[must_use]
    pub fn along_ruling(&self, p: Point3<T>) -> T {
        let (w, radius) = self.meridian(p);
        self.slope.along_ruling(w.norm(), radius)
    }

    /// **The gradient of [`Self::signed_distance`] at `p`**, a unit vector:
    /// the cone's outward normal along the ruling nearest `p`, and behind the
    /// apex the direction from the apex to `p`. Poison on the axis inside the
    /// cone, where every ruling is as near, and at the apex, which has no
    /// tangent plane.
    #[must_use]
    pub fn distance_gradient(&self, p: Point3<T>) -> Vec3<T> {
        let (w, radius) = self.meridian(p);
        let (out, rho) = w.direction_and_length();
        let (sin, cos) = self.slope.sin_cos();
        let across = out * cos - self.axis() * sin;
        let from_apex = (w + self.axis() * (radius / self.slope.get())).normalize();
        let behind = T::zero() - self.slope.along_ruling(rho, radius);
        let pick = |on, off| behind.select_le_zero(on, off);
        Vec3::new(
            pick(across.x, from_apex.x),
            pick(across.y, from_apex.y),
            pick(across.z, from_apex.z),
        )
    }

    /// **`dᵀHd` for the Hessian `H` of [`Self::signed_distance`] at `p`**,
    /// `d` of any length. It bends across the rulings alone, as
    /// `cos α/ρ`; behind the apex it is the distance from a point, which
    /// bends as `1/r` square to the way there. Poison where
    /// [`Self::distance_gradient`] is.
    #[must_use]
    pub fn distance_hessian_form(&self, p: Point3<T>, d: Vec3<T>) -> T {
        let (w, radius) = self.meridian(p);
        let (out, rho) = w.direction_and_length();
        let along = d.dot(self.axis());
        let across =
            (d.norm_squared() - along.powi(2) - d.dot(out).powi(2)) * self.slope.cos() / rho;
        let (away, r) = (w + self.axis() * (radius / self.slope.get())).direction_and_length();
        let round = (d.norm_squared() - d.dot(away).powi(2)) / r;
        (T::zero() - self.slope.along_ruling(rho, radius)).select_le_zero(across, round)
    }

    /// The point at `(u, v)`.
    pub(super) fn point(&self, u: T, v: T) -> Point3<T> {
        let radial = azimuth::frame(&self.frame, u).radial.0;
        self.held_point() + self.axis() * (v * self.slope.cos()) + radial * self.radius_along(v)
    }

    /// The second-order jet at `(u, v)`.
    pub(super) fn jet(&self, u: T, v: T) -> SurfaceJet<T> {
        let axis = self.axis();
        let (s_a, c_a) = self.slope.sin_cos();
        let f = azimuth::frame(&self.frame, u);
        let (radial, tangential) = (f.radial.0, f.tangential.0);
        let rho = self.radius_along(v);
        SurfaceJet {
            point: self.held_point() + axis * (v * c_a) + radial * rho,
            du: tangential * rho,
            dv: axis * c_a + radial * s_a,
            duu: radial * (-rho),
            duv: tangential * s_a,
            dvv: Vec3::zero(),
        }
    }

    /// The cone's stored data ([`crate::Surface::data`]), one list wherever
    /// it is held: its radius is zero at the apex.
    pub(super) fn data(&self) -> AnalyticData<T, SurfaceDatum> {
        use DatumValue::{Direction, Held, Point};
        // `hold` is read as the radius it states.
        let Self {
            frame,
            hold: _,
            slope,
        } = *self;
        AnalyticData::new([
            (SurfaceDatum::Origin, Point(frame.origin())),
            (SurfaceDatum::Axis, Direction(frame.axis())),
            (SurfaceDatum::Radius, Held(self.radius())),
            (SurfaceDatum::Slope, Held(slope.get())),
            (SurfaceDatum::URef, Direction(frame.u_ref())),
        ])
    }

    /// **This cone at another scalar**, its frame by `frame_of` and its
    /// sizes by the sealed lift `lift`, which keeps where it is held.
    pub(crate) fn lifted<U: Real>(
        &self,
        lift: &impl Lift<T, U>,
        frame_of: impl Fn(&Frame<T>) -> Frame<U>,
    ) -> Cone<U> {
        Cone {
            frame: frame_of(&self.frame),
            hold: match self.hold {
                ConeHold::Apex => ConeHold::Apex,
                ConeHold::Circle(radius) => ConeHold::Circle(radius.lifted(lift)),
            },
            slope: self.slope.lifted(lift),
        }
    }

    /// **This cone at another scalar, about `frame`**, its sizes by the
    /// lift `lift`, which keeps where it is held; `None` where the lift
    /// takes one of them to no size.
    #[must_use]
    pub fn try_lifted<U: Real>(
        &self,
        lift: &impl TryLift<T, U>,
        frame: Frame<U>,
    ) -> Option<Cone<U>> {
        let hold = match self.hold {
            ConeHold::Apex => ConeHold::Apex,
            ConeHold::Circle(radius) => ConeHold::Circle(radius.try_lifted(lift)?),
        };
        let slope = self.slope.try_lifted(lift)?;
        Some(Cone { frame, hold, slope })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::Surface;
    use crate::cover::{Meridian, ParamWindow};
    use bvh::Axis::{X, Y, Z};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Interval, Tol};

    const AXES: [bvh::Axis; 3] = [X, Y, Z];

    /// Walls of radius 1 that grow by 0.25 to 1.2e-7 per meter. The slopes
    /// are powers of two, so `r/k` is exact.
    const SLOPES: [f64; 4] = [0.25, 0.0009765625, 1.52587890625e-5, 1.1920928955078125e-7];

    fn placement<T: Real>() -> Frame<T> {
        let f = T::from_f64;
        Frame::new(
            Point3::new(f(0.3), f(-1.2), f(0.7)),
            Vec3::new(f(0.0), f(0.6), f(0.8)),
            Vec3::unit_x(),
        )
    }

    /// One cone held at its circle of radius 1, and at its apex, which is
    /// formed here and not asked of the first.
    fn held_twice<T: geom_core::Decide>(k: f64) -> (Surface<T>, Surface<T>) {
        let slope = ConeSlope::fixture(T::from_f64(k));
        let radius = Radius::fixture(T::one(), Tol::witness());
        let at = placement::<T>();
        let apex = at.origin() - at.axis() * T::from_f64(1.0 / k);
        (
            Surface::Cone(Cone::at_circle(at, radius, slope)),
            Surface::Cone(Cone::at_apex(
                Frame::new(apex, at.axis(), at.u_ref()),
                slope,
            )),
        )
    }

    /// The parameters of a wall 2 m long about the held circle, and at the
    /// widest slope ones on the mirror nappe, past the apex at `v ≈ −4.1`.
    fn params(k: f64) -> Vec<(f64, f64)> {
        let mut vs = vec![-1.0, -0.3, 0.0, 1e-9, 0.7, 1.0];
        if k == SLOPES[0] {
            vs.extend([-5.0, -9.5]);
        }
        let us = [0.2, 1.1, 3.0, 4.4, 6.0];
        us.iter()
            .flat_map(|&u| vs.iter().map(move |&v| (u, v)))
            .collect()
    }

    fn meet(what: &str, a: Interval, b: Interval) {
        let (a, b) = ((a.lo(), a.hi()), (b.lo(), b.hi()));
        assert!(a.0 <= b.1 && b.0 <= a.1, "{what}: {a:?} against {b:?}");
    }

    fn vectors_meet(what: &str, a: Vec3<Interval>, b: Vec3<Interval>) {
        for (a, b) in [(a.x, b.x), (a.y, b.y), (a.z, b.z)] {
            meet(what, a, b);
        }
    }

    /// **The two holds state one surface.** At [`Interval`] both enclose
    /// it, so every coordinate of the point, of the five derivatives and
    /// of the normal has to meet its twin's at the same place, `r/sin α`
    /// further along from the apex. The one held at its circle is narrow
    /// beside it: 1e-14 m, however far off the apex is.
    #[test]
    fn a_cone_held_at_its_circle_is_the_one_held_at_its_apex() {
        let iv = Interval::from_f64;
        for k in SLOPES {
            let (circle, apex) = held_twice::<Interval>(k);
            let slant = iv(1.0) / ConeSlope::fixture(iv(k)).sin();
            for (u, v) in params(k) {
                let what = format!("k = {k:e}, (u, v) = ({u}, {v})");
                let (u, v) = (iv(u), iv(v));
                let (a, b) = (circle.jet(u, v), apex.jet(u, v + slant));
                let point = a.point - Point3::origin();
                vectors_meet(&what, point, b.point - Point3::origin());
                for (a, b) in [
                    (a.du, b.du),
                    (a.dv, b.dv),
                    (a.duu, b.duu),
                    (a.duv, b.duv),
                    (a.dvv, b.dvv),
                    (circle.normal(u, v), apex.normal(u, v + slant)),
                ] {
                    vectors_meet(&what, a, b);
                }
                for x in [point.x, point.y, point.z] {
                    assert!(x.hi() - x.lo() < 1e-13, "{what}: {x:?}");
                }
            }
        }
    }

    /// **The chart is read back from the held circle.** `(u, v)` returns
    /// to 1e-13 for a point on the wall and for one off it along the
    /// normal, and the foot of the second is the first, at each ε. Red where
    /// the radius is left out of the inversion or of the foot.
    #[test]
    fn a_cone_held_at_its_circle_inverts_its_chart() {
        for zero in [1e-6, 1e-9, 1.37e-12] {
            let band = Band::new(zero, 10.0 * zero).unwrap();
            for k in SLOPES {
                let (cone, _) = held_twice::<f64>(k);
                for (u, v) in params(k).into_iter().filter(|p| p.1 > -4.0) {
                    let what = format!("ε {zero:e}, k = {k:e}, (u, v) = ({u}, {v})");
                    let on = cone.eval(u, v);
                    let n = cone.normal(u, v);
                    for off in [0.0, 0.05, -0.05] {
                        let p = on + n * off;
                        let read = cone.chart_point(p, band).unwrap();
                        assert!(!read.singular, "{what}, off {off}");
                        // The azimuth, by the turn.
                        let du = (read.uv.x - u).sin().abs();
                        let miss = du.max((read.uv.y - v).abs());
                        assert!(miss < 1e-13, "{what}, off {off}: {:?}", read.uv);
                        let foot = cone.foot(p).unwrap();
                        assert!((foot - on).norm() < 1e-13, "{what}, off {off}: {foot:?}");
                    }
                }
            }
        }
    }

    /// **Every other closed form reads the held radius**: a rectangle's
    /// region and its derivatives' ranges hold the wall's points and
    /// derivatives, and are as narrow as the wall is, and the meridian's
    /// two distances are the ones off the wall and off its mirror.
    #[test]
    fn a_walls_region_and_its_meridian_read_the_held_radius() {
        let iv = Interval::from_f64;
        for k in SLOPES {
            let (exact, _) = held_twice::<f64>(k);
            let (cone, _) = held_twice::<Interval>(k);
            let ((u0, u1), (v0, v1)) = ((0.2, 1.1), (-0.5, 0.75));
            let window = |a: f64, b: f64| ParamWindow {
                lo: iv(a),
                hi: iv(b),
            };
            let region = cone.cover_over(window(u0, u1), window(v0, v1)).unwrap();
            let whole = region.aabb(0.0);
            let reach = AXES.map(|axis| whole.max(axis) - whole.min(axis));
            assert!(reach.iter().all(|&r| r < 2.5), "{k:e}: {whole:?}");
            let n = Vec3::new(iv(0.48), iv(-0.6), iv(0.64));
            let along = cone.jet_along(n, (u0, u1), (v0, v1)).unwrap();
            for (u, v) in [(u0, v0), (0.6, 0.1), (u1, v1)] {
                let p = exact.eval(u, v);
                for (axis, x) in AXES.into_iter().zip([p.x, p.y, p.z]) {
                    let held = whole.min(axis) <= x && x <= whole.max(axis);
                    assert!(held, "{k:e}: {p:?} in {whole:?}");
                }
                let jet = cone.jet(iv(u), iv(v));
                for (range, d) in [
                    (along.du, jet.du),
                    (along.dv, jet.dv),
                    (along.duu, jet.duu),
                    (along.duv, jet.duv),
                ] {
                    meet("a derivative along n", range, n.dot(d));
                }
                // 0.03 m off the wall along its normal.
                let q = p + exact.normal(u, v) * 0.03;
                let frame = exact.frame().unwrap();
                let (x, y, h) = frame.local(q);
                let signed = Meridian::of(&exact).unwrap();
                let (near, mirror) = signed.signed(x.hypot(y), h);
                assert!((near - 0.03).abs() < 1e-14, "{k:e}: {near}");
                // The mirror's line passes the held plane at −r.
                let across = 2.0 * x.hypot(y) * ConeSlope::fixture(k).cos();
                assert!((mirror.unwrap() + near - across).abs() < 1e-14, "{k:e}");
            }
        }
    }

    /// [`held_twice`]'s two, as cones.
    fn cones<T: geom_core::Decide>(k: f64) -> [Cone<T>; 2] {
        let (circle, apex) = held_twice(k);
        [circle, apex].map(|s| *s.cone().unwrap())
    }

    /// Points about the held circle and about the apex, at each azimuth of
    /// `us`: a slant from the apex and a height off the ruling's line there,
    /// with the meridian's ruling direction and outward normal. A negative
    /// slant is a point behind the apex.
    fn about_the_ruling(k: f64) -> Vec<(Point3<f64>, Point3<f64>, Vec3<f64>, Vec3<f64>, f64)> {
        let (_, apex) = held_twice::<f64>(k);
        let at = apex.frame().unwrap();
        let (sin, cos) = ConeSlope::fixture(k).sin_cos();
        let slant = 1.0 / sin;
        let mut out = Vec::new();
        for u in [0.2_f64, 1.9, 3.3, 5.1] {
            let out_of = at.u_ref() * u.cos() + at.axis().cross(at.u_ref()) * u.sin();
            let ruling = at.axis() * cos + out_of * sin;
            let normal = out_of * cos - at.axis() * sin;
            for along in [slant - 1.0, slant, slant + 0.9, 0.3, 0.0, -0.2, -2.0] {
                for off in [-0.05, 0.0, 1e-3, 0.7] {
                    // Off the axis on the meridian's own side.
                    if off * cos + along * sin > 1e-6 {
                        let p = at.origin() + ruling * along + normal * off;
                        out.push((p, at.origin(), ruling, normal, slant));
                    }
                }
            }
        }
        out
    }

    /// **The distance is the one to the half-cone.** Against the distance to
    /// the ruling as a ray from the apex, in the point's own meridian plane,
    /// signed by the side of the ruling that the point is on: over the
    /// cone, under it and behind the apex, for a cone held at its circle and
    /// at its apex. The gradient is the unit vector from the foot, and the
    /// apex is behind exactly where the slant is negative.
    ///
    /// Mutants: the double cone's elevation and the ruling's line without its
    /// end are each red behind the apex.
    #[test]
    fn the_distance_is_the_one_to_a_ray_from_the_apex() {
        for k in SLOPES {
            for (p, tip, ruling, normal, slant) in about_the_ruling(k) {
                // A length rounds at the apex's distance.
                let far = 1e-15 * (10.0 + 4.0 * slant);
                let from = p - tip;
                let along = from.dot(ruling);
                let foot = tip + ruling * along.max(0.0);
                let side = if from.dot(normal) < 0.0 { -1.0 } else { 1.0 };
                let want = (p - foot).norm() * side;
                for cone in cones::<f64>(k) {
                    let what = format!("k = {k:e} at {p:?}, {:?}", cone.hold);
                    let got = cone.signed_distance(p);
                    assert!((got - want).abs() <= far, "{what}: {got:e}, want {want:e}");
                    assert!((cone.along_ruling(p) - along).abs() <= far, "{what}");
                    let grad = cone.distance_gradient(p);
                    // A direction rounds as the way from the apex does.
                    let turned = 1e-14 + far / from.norm();
                    assert!((grad.norm() - 1.0).abs() < turned, "{what}: {grad:?}");
                    if want.abs() > 0.5 {
                        let to_foot = (p - grad * got - foot).norm();
                        assert!(to_foot <= 4.0 * far, "{what}: the foot by {to_foot:e}");
                    }
                }
            }
        }
    }

    /// **The distance's derivatives are its own**: the Hessian form is the
    /// gradient's difference along a step, over the ruling and behind the
    /// apex, and the dual scalar's tangent is the gradient. Level with the
    /// apex on the ruling's normal the two meet and the Hessian steps, so no
    /// point there is read.
    #[test]
    fn the_distances_derivatives_are_the_distances() {
        use geom_core::Dual64;
        let k = SLOPES[0];
        for (p, tip, ruling, ..) in about_the_ruling(k) {
            if (p - tip).dot(ruling).abs() < 1e-3 {
                continue;
            }
            for (cone, dual) in cones::<f64>(k).into_iter().zip(cones::<Dual64>(k)) {
                let d = Vec3::new(0.3, -0.5, 0.2);
                let h = 1e-5;
                let ends = [h, -h].map(|t| cone.distance_gradient(p + d * t).dot(d));
                let want = (ends[0] - ends[1]) / (2.0 * h);
                let got = cone.distance_hessian_form(p, d);
                let bound = 1e-6 * (1.0 + got.abs().powi(3));
                assert!((got - want).abs() < bound, "{p:?}: {got}, want {want}");
                let moved = |x: f64, dx: f64| Dual64::new(x, dx);
                let q = Point3::new(moved(p.x, d.x), moved(p.y, d.y), moved(p.z, d.z));
                let (got, want) = (dual.signed_distance(q), cone.distance_gradient(p).dot(d));
                assert_eq!(got.value.to_bits(), cone.signed_distance(p).to_bits());
                assert!((got.deriv - want).abs() < 1e-12, "{p:?}: {got:?}");
            }
        }
    }

    /// **An enclosure of the distance holds the distance**, where the point's
    /// box is to one side of the apex and where it straddles the change from
    /// the ruling to the apex, and there it is no wider than the box's own
    /// reach and the rounding.
    #[test]
    fn an_enclosed_distance_holds_every_point_of_its_box() {
        let k = SLOPES[0];
        for (p, ..) in about_the_ruling(k) {
            for (cone, boxed) in cones::<f64>(k).into_iter().zip(cones::<Interval>(k)) {
                let half = 1e-3;
                let wide = |x: f64| Interval::from_bounds(x - half, x + half);
                let held = boxed.signed_distance(Point3::new(wide(p.x), wide(p.y), wide(p.z)));
                for (i, j, l) in [(0.0, 0.0, 0.0), (1.0, -1.0, 1.0), (-1.0, 1.0, 1.0)] {
                    let q = p + Vec3::new(i, j, l) * half;
                    let at = cone.signed_distance(q);
                    let slack = 1e-14;
                    assert!(
                        held.lo() - slack <= at && at <= held.hi() + slack,
                        "{q:?}: {at} in {held:?}"
                    );
                }
                assert!(held.hi() - held.lo() < 40.0 * half, "{p:?}: {held:?}");
            }
        }
    }

    /// **The opposite half is the double cone's rest**: it has this one's
    /// apex, and the point at `(u, v)` past the apex is its own at `π − u`
    /// and the slant turned, with the same normal, wherever the cone is
    /// held.
    #[test]
    fn the_opposite_half_is_the_double_cones_rest() {
        let k = SLOPES[0];
        let (circle, apex) = held_twice::<f64>(k);
        for cone in [circle, apex] {
            let Surface::Cone(cone) = cone else {
                panic!("a cone");
            };
            let other = cone.opposite();
            assert!((other.apex() - cone.apex()).norm() < 1e-14);
            assert!((other.axis() + cone.axis()).norm() == 0.0);
            for (u, slant) in [(0.2, -0.5), (1.1, -3.0), (4.4, -7.0)] {
                let (at, to) = ((u, cone.apex_v() + slant), other.apex_v() - slant);
                let (here, there) = (Surface::Cone(cone), Surface::Cone(other));
                let turned = core::f64::consts::PI - u;
                let apart = (here.eval(at.0, at.1) - there.eval(turned, to)).norm();
                assert!(apart < 1e-13, "{cone:?} at {at:?}: {apart:e}");
                let bend = (here.normal(at.0, at.1) - there.normal(turned, to)).norm();
                assert!(bend < 1e-13, "{cone:?} at {at:?}: {bend:e}");
            }
        }
    }

    /// **The apex derived is the apex**, by its point, its `v` and the
    /// surface's own point there, to the rounding of a length its size.
    #[test]
    fn the_apex_is_derived_from_the_held_circle() {
        for k in SLOPES {
            let (circle, apex) = held_twice::<f64>(k);
            let (Surface::Cone(circle), Surface::Cone(apex)) = (circle, apex) else {
                panic!("two cones");
            };
            let near = 1e-15 / k;
            assert!((circle.apex() - apex.held_point()).norm() <= near, "{k:e}");
            assert!((circle.point(0.4, circle.apex_v()) - circle.apex()).norm() <= near);
            assert_eq!((apex.apex() - apex.held_point()).norm(), 0.0);
            assert_eq!(apex.apex_v(), 0.0);
        }
    }

    /// **Behind the apex is one verdict, wherever the cone is held.** Points
    /// on each side of the apex, inside the band and outside it, read alike
    /// off one cone held at its apex and at two circles, and by the sign
    /// that their side has. A margin formed as the radius there is `k`
    /// times the height, and puts the wider ones in the band.
    #[test]
    fn behind_the_apex_is_one_verdict_wherever_the_cone_is_held() {
        use crate::ChartPointRead::ClearOfApex;
        use geom_core::k_stats::decide;
        use geom_core::{Margin, Sign};
        for zero in [1e-6, 1e-9, 1.37e-12] {
            let band = Band::new(zero, 10.0 * zero).unwrap();
            for k in [SLOPES[0], SLOPES[1]] {
                let slope = ConeSlope::fixture(k);
                let at_radius = |r: f64| {
                    let up = Point3::origin() + Vec3::unit_z() * (r / k);
                    let radius = Radius::fixture(r, Tol::witness());
                    let frame = Frame::new(up, Vec3::unit_z(), Vec3::unit_x());
                    Cone::at_circle(frame, radius, slope)
                };
                let apex = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
                let holds = [Cone::at_apex(apex, slope), at_radius(1.0), at_radius(2.0)];
                for (off, want) in [
                    (20.0 * zero, Some(Sign::Positive)),
                    (3.0 * zero, None),
                    (0.5 * zero, Some(Sign::Zero)),
                    (-0.5 * zero, Some(Sign::Zero)),
                    (-3.0 * zero, None),
                    (-20.0 * zero, Some(Sign::Negative)),
                ] {
                    let p = Point3::new(0.0, 0.0, off);
                    for cone in holds {
                        let up = Margin::of(cone.along_ruling(p));
                        let read = decide(ClearOfApex, up, band);
                        assert_eq!(read.ok(), want, "ε {zero:e}, {cone:?}, {off:e} off");
                    }
                }
            }
        }
    }

    /// **A cone's radius is kept by whatever hands it on.** The lift to
    /// another scalar keeps it; content compared field by field parts two
    /// cones that differ in it alone, or in one being held at its apex; the
    /// data are the same five wherever it is held, each with its own
    /// meaning; and a face that may hold its apex has its region reach the
    /// apex, and not the held point.
    #[test]
    fn a_cones_radius_is_kept_by_every_reader_that_hands_it_on() {
        use crate::cover::{Apex, Cover};
        use crate::{SurfaceData, SurfaceDatum as D};
        let slope = ConeSlope::fixture(0.25);
        let at = placement::<f64>();
        let held = |r: f64| Cone::at_circle(at, Radius::fixture(r, Tol::witness()), slope);
        let (apex, one, two) = (Cone::at_apex(at, slope), held(1.0), held(2.0));

        for (cone, radius) in [(apex, 0.0), (one, 1.0), (two, 2.0)] {
            let lifted = cone.try_lifted(&geom_core::lift::LowerEnd, at).unwrap();
            assert_eq!(lifted.radius(), radius);
            let SurfaceData::Analytic(data) = Surface::Cone(cone).data() else {
                panic!("a cone reads as analytic data")
            };
            let data: Vec<_> = data.into_iter().collect();
            let named: Vec<_> = data.iter().map(|(datum, _)| *datum).collect();
            assert_eq!(named, [D::Origin, D::Axis, D::Radius, D::Slope, D::URef]);
            let numbers: Vec<_> = data[2].1.scalars().chain(data[3].1.scalars()).collect();
            assert_eq!(numbers, [radius, 0.25]);
        }

        let content = |a, b| Surface::Cone(a).shares_content_by(&Surface::Cone(b), |x, y| x == y);
        for (i, a) in [apex, one, two].into_iter().enumerate() {
            for (j, b) in [apex, one, two].into_iter().enumerate() {
                assert_eq!(content(a, b), i == j, "{a:?} and {b:?}");
            }
        }

        // Two points of the rim at radius 1, and the apex 4 below.
        let rim = [0.0, 2.0].map(|u| one.point(u, 0.0));
        let region = |reach: Apex| {
            let boundary = Cover::points(rim.to_vec()).unwrap();
            reach.with(&one, boundary).unwrap().aabb(0.0)
        };
        let tip = one.held_point() - one.axis() * 4.0;
        let (with, without) = (region(Apex::MayHold), region(Apex::Off));
        for (axis, x) in AXES.into_iter().zip([tip.x, tip.y, tip.z]) {
            let held = with.min(axis) <= x + 1e-14 && x - 1e-14 <= with.max(axis);
            assert!(held, "{axis:?}: {with:?} short of {x}");
        }
        assert!(without.min(Z) > tip.z + 2.0, "{without:?}");
    }

    /// **A cone held at its apex reads as the frame and the
    /// slope that state it**: digests and memo keys read this text.
    #[test]
    fn a_cone_held_at_its_apex_reads_as_a_frame_and_a_slope() {
        let (circle, apex) = held_twice::<f64>(0.25);
        let (frame, text) = (apex.frame().unwrap(), format!("{apex:?}"));
        assert_eq!(text, format!("Cone {{ frame: {frame:?}, slope: 0.25 }}"));
        assert!(format!("{circle:?}").contains("radius: 1.0, slope: 0.25 }"));
    }
}
