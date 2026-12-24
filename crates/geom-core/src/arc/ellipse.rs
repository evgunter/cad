//! The planar ellipse-arc carrier ([`Ellipse2`]): [`Arc2`]'s sibling,
//! an ellipse and a signed sweep on it in the eccentric anomaly.

use super::{Arc2, ArcSweep, turn_less_identity};
use crate::Real;
use crate::linalg::{Point2, UnitVec2, Vec2};

/// An elliptic arc in the plane, without its endpoints: the carrier
/// (`centre`, a unit `principal` direction, the semi-axis along it and
/// the one across it) and the signed sweep ΔE from the arc's start to
/// its end.
///
/// **It is a circle's arc stretched.** With `S` the linear map that
/// scales by `semi_u` along `principal` and by `semi_v` across it, the
/// carrier is `centre + S·(unit circle)`, and the *eccentric anomaly* of
/// a carrier point is the angle, from `principal`, of the unit vector it
/// is the image of: its [phase](Self::phase_at). `S` keeps orientation,
/// so a positive sweep is counterclockwise, and every reading here is a
/// reading of the unit circle's arc carried through `S`.
///
/// Either semi-axis may be the larger: `principal` is a principal
/// direction, along either axis, and which one is the construction's.
///
/// Plain data, checked nowhere at this type's door, as [`Arc2`] is.
#[derive(Clone, Copy, Debug, crate::MapScalar)]
pub struct Ellipse2<T: Real> {
    /// The carrier's centre.
    pub centre: Point2<T>,
    /// The principal direction `semi_u` is measured along.
    pub principal: UnitVec2<T>,
    /// The semi-axis along `principal`: positive in value.
    pub semi_u: T,
    /// The semi-axis across `principal`: positive in value.
    pub semi_v: T,
    /// The signed sweep ΔE in the eccentric anomaly, positive
    /// counterclockwise, with 0 < |ΔE| ≤ 2π (a full turn is |ΔE| = 2π).
    pub sweep: T,
}

impl<T: Real> Ellipse2<T> {
    /// The arc of the unit circle this one is the stretch of.
    fn unit_arc(self) -> Arc2<T> {
        Arc2 {
            centre: Point2::new(T::zero(), T::zero()),
            radius: T::one(),
            sweep: self.sweep,
        }
    }

    /// `S·v`: a vector of the principal frame, stretched.
    fn stretched(self, v: Vec2<T>) -> Vec2<T> {
        self.principal.get() * (v.x * self.semi_u)
            + self.principal.quarter_turn().get() * (v.y * self.semi_v)
    }

    /// `S⁻¹·(p − centre)`, in the principal frame: a unit vector exactly
    /// where `p` is on the carrier, and then its phase.
    fn unstretched(self, p: Point2<T>) -> Vec2<T> {
        let w = p - self.centre;
        Vec2::new(
            w.dot(self.principal.get()) / self.semi_u,
            w.dot(self.principal.quarter_turn().get()) / self.semi_v,
        )
    }

    /// **`p`'s step to the carrier**, to first order: how far it is taken
    /// along the carrier's normal, as a vector of the principal frame in
    /// metres, and where that leaves it, unstretched.
    ///
    /// The length is `(n − 1)/‖∇n‖`, `n` the length of
    /// [`Self::unstretched`], the function the carrier is the level
    /// `n = 1` of; zero, as a form, at a point built at a phase.
    ///
    /// Each component is `v`'s own, scaled, so a vertex on a principal
    /// axis stays on it. The scale is held to a half or more: a point far
    /// past a tip sharper than its offset would step across the ellipse,
    /// and over a box of semi-axes the step's enclosure would hold the
    /// centre. A shorter step leaves the foot on the carrier all the same.
    fn step(self, p: Point2<T>) -> (Vec2<T>, Vec2<T>) {
        let v = self.unstretched(p);
        let half = T::from_f64(0.5);
        let rise = v.radius_gap(T::one()) * v.norm();
        let aspect = self.semi_u / self.semi_v;
        let x = (rise / (v.x.powi(2) + (v.y * aspect).powi(2))).min(half);
        let y = (rise / (v.y.powi(2) + (v.x / aspect).powi(2))).min(half);
        (
            Vec2::new(v.x * x * self.semi_u, v.y * y * self.semi_v),
            Vec2::new(v.x * (T::one() - x), v.y * (T::one() - y)),
        )
    }

    /// The vector, unstretched, whose direction is [`Self::phase_at`]'s.
    #[must_use]
    pub fn phase_vector(self, p: Point2<T>) -> Vec2<T> {
        self.step(p).1
    }

    /// **The phase of `p`'s foot on the carrier**, `(cos E, sin E)` of its
    /// eccentric anomaly: `p`'s own where it is on the carrier.
    ///
    /// The foot is one step along the carrier's normal, and not the
    /// carrier point on `p`'s ray from the centre, which a circle's foot
    /// is. On a slender ellipse the ray meets the carrier at a slant, and
    /// a point `δ` off it can have its ray's point `δ·semi_max/semi_min`
    /// along. The foot stands `δ` from the point, wherever it is.
    ///
    /// Poison at the centre, which has none.
    #[must_use]
    pub fn phase_at(self, p: Point2<T>) -> UnitVec2<T> {
        UnitVec2::normalized(self.phase_vector(p))
    }

    /// The carrier point at `phase`.
    #[must_use]
    pub fn on_phase(self, phase: UnitVec2<T>) -> Point2<T> {
        self.centre + self.stretched(phase.get())
    }

    /// **The phase at fraction `s` of the sweep**, from the phase at its
    /// start: a rotation of a unit, so a unit at every value, as
    /// [`Arc2::radial_from`] is.
    #[must_use]
    pub fn phase_from(self, phase: UnitVec2<T>, s: T) -> UnitVec2<T> {
        let v = phase.get();
        UnitVec2::by_identity(v + turn_less_identity(v, s, self.sweep))
    }

    /// The same carrier traversed the other way: the sweep negated, an
    /// involution bit for bit.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self {
            sweep: -self.sweep,
            ..self
        }
    }

    /// The point at normalized parameter `s ∈ [0, 1]` of this arc
    /// started at `a`: `a + S·(R − I)·φ`, `φ` the phase of `a` and `R` the
    /// rotation by `s·sweep`. Anchored on `a` for [`Arc2::point_from`]'s
    /// reasons: `a` itself at `s = 0` (to a rounding at `Interval`), and
    /// the centre's width scaled by the turn rather than paid twice.
    ///
    /// The carrier's own arc from `a`'s foot, moved by `a`'s offset from
    /// it, so every point of it stands off the carrier by at most what
    /// `a` does. Turning `a`'s unstretched vector instead would hold its
    /// level and not its distance: an offset at the flat end of an
    /// ellipse is as many times greater at the sharp one as the ellipse
    /// is longer than it is wide.
    #[must_use]
    pub fn point_from(self, a: Point2<T>, s: T) -> Point2<T> {
        a + self.stretched(turn_less_identity(self.phase_at(a).get(), s, self.sweep))
    }

    /// Where this arc started at `a` ends: [`Self::point_from`] at
    /// `s = 1`.
    #[must_use]
    pub fn landing(self, a: Point2<T>) -> Point2<T> {
        self.point_from(a, T::one())
    }

    /// **`p` stands at least this far off the carrier**, in metres: the
    /// greater of two readings that are each never over its distance.
    ///
    /// - `n·(n − 1)/‖∇n‖`, `n` the length of [`Self::unstretched`]: how far
    ///   `p` is past the line that bounds the ellipse square to `∇n`. The
    ///   ellipse is all on the line's other side. It is the distance to
    ///   first order, and negative inside, where it says nothing.
    /// - `semi_min·|n − 1|`, inside and out: unstretching makes a vector
    ///   at most `1/semi_min` times as long, and the lengths of `p` and of
    ///   any carrier point, unstretched, differ by at least `|n − 1|`.
    ///
    /// [`Self::off_carrier`] is the reading from above. The two part at a
    /// tip about as sharp as the offset is long. Zero, as a form, at a
    /// point built at a phase, and poison at the centre.
    #[must_use]
    pub fn off_carrier_at_least(self, p: Point2<T>) -> T {
        let v = self.unstretched(p);
        let level = v.radius_gap(T::one());
        let steepness = Vec2::new(v.x / self.semi_u, v.y / self.semi_v).norm();
        (self.semi_min() * level.abs()).max(level * (v.norm() / steepness))
    }

    /// **How far `p` stands from its foot on the carrier**, in metres:
    /// the length of `p − foot`, the foot the carrier point at
    /// [`Self::phase_at`]. The foot is on the carrier, so this is never
    /// under `p`'s distance from it. It is that distance to second order
    /// in the offset over the radius of curvature, and over it, many
    /// times over at a needle's tip, where the radius is the shorter.
    /// So a small one says that `p` is on the carrier, and a great one
    /// does not say that it is off ([`Self::off_carrier_at_least`] does).
    /// Zero, as a form, at a point built at a phase.
    ///
    /// Poison at the centre, which has no foot.
    #[must_use]
    pub fn off_carrier(self, p: Point2<T>) -> T {
        let (back, stepped) = self.step(p);
        // What the step leaves: the stepped vector less its own unit.
        let left = stepped * (stepped.radius_gap(T::one()) / stepped.norm());
        (back + Vec2::new(left.x * self.semi_u, left.y * self.semi_v)).norm()
    }

    /// The lesser semi-axis: the least speed over the anomaly.
    #[must_use]
    pub fn semi_min(self) -> T {
        self.semi_u.min(self.semi_v)
    }

    /// The greater semi-axis: the greatest speed over the anomaly.
    #[must_use]
    pub fn semi_max(self) -> T {
        self.semi_u.max(self.semi_v)
    }

    /// **The semi-diameter conjugate to the one through `phase`**, the
    /// derivative by the anomaly there: counterclockwise along the
    /// tangent, its length the speed. On a circle it is the radius
    /// vector turned a quarter.
    #[must_use]
    pub fn conjugate(self, phase: UnitVec2<T>) -> Vec2<T> {
        self.stretched(phase.quarter_turn().get())
    }

    /// The unit tangent at `phase` in the direction of travel, an arc
    /// that winds as `turn`.
    #[must_use]
    pub fn heading(self, phase: UnitVec2<T>, turn: ArcSweep) -> UnitVec2<T> {
        UnitVec2::normalized(self.conjugate(phase)).sensed(turn)
    }

    /// The carrier point opposite `a`: the midpoint of a full turn
    /// started there.
    #[must_use]
    pub fn antipode(self, a: Point2<T>) -> Point2<T> {
        self.centre + (self.centre - a)
    }
}

impl<T: crate::SpanLocate> Ellipse2<T> {
    /// **This arc's value channel**: each number's point value and the
    /// principal direction's ([`UnitVec2::value_channel`]), NaN where one
    /// has no point.
    #[must_use]
    pub fn value_channel(self) -> Ellipse2<f64> {
        Ellipse2 {
            centre: Point2::new(self.centre.x.value_channel(), self.centre.y.value_channel()),
            principal: self.principal.value_channel(),
            semi_u: self.semi_u.value_channel(),
            semi_v: self.semi_v.value_channel(),
            sweep: self.sweep.value_channel(),
        }
    }

    /// **The anomaly swept, |ΔE|**, through `turn`, the decided sense of
    /// the sweep's sign ([`Arc2::angle_swept`]).
    #[must_use]
    pub fn angle_swept(self, turn: ArcSweep) -> T {
        self.unit_arc().angle_swept(turn)
    }

    /// A debug build's check that `turn` is this sweep's sense
    /// ([`Arc2::debug_assert_turn`]).
    pub fn debug_assert_turn(self, turn: ArcSweep) {
        self.unit_arc().debug_assert_turn(turn);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Interval;
    use crate::test_support::RawEnds as _;
    use core::f64::consts::{FRAC_PI_2, TAU};

    /// A turned 3:1 ellipse, its long axis first or second.
    fn oval(long_first: bool, sweep: f64) -> Ellipse2<f64> {
        let (semi_u, semi_v) = if long_first { (3.0, 1.0) } else { (1.0, 3.0) };
        Ellipse2 {
            centre: Point2::new(0.5, -2.0),
            principal: UnitVec2::of_angle(0.3),
            semi_u,
            semi_v,
            sweep,
        }
    }

    /// The definition, written out: `centre + semi_u·cos E·p̂ +
    /// semi_v·sin E·q̂`.
    fn at_anomaly(e: Ellipse2<f64>, anomaly: f64) -> Point2<f64> {
        let (sin, cos) = 0.3_f64.sin_cos();
        let (u, v) = (e.semi_u * anomaly.cos(), e.semi_v * anomaly.sin());
        Point2::new(
            e.centre.x + u * cos - v * sin,
            e.centre.y + u * sin + v * cos,
        )
    }

    fn close(what: &str, p: Point2<f64>, q: Point2<f64>) {
        assert!(p.distance(q) < 1e-14, "{what}: {p:?} against {q:?}");
    }

    /// Every point of the arc is the definition's at the start anomaly
    /// plus the fraction of the sweep, both senses, a whole turn
    /// included; the start is exact, and the phases agree.
    #[test]
    fn the_arc_runs_through_the_eccentric_anomaly() {
        let start = 0.8;
        for long_first in [true, false] {
            for sweep in [1.1, -2.7, 5.9, TAU, -TAU] {
                let e = oval(long_first, sweep);
                let a = at_anomaly(e, start);
                let start_point = e.point_from(a, 0.0);
                assert_eq!((start_point.x, start_point.y), (a.x, a.y), "the start");
                let phase = e.phase_at(a);
                for k in 0..=8 {
                    let s = f64::from(k) / 8.0;
                    let want = at_anomaly(e, start + s * sweep);
                    close("the point", e.point_from(a, s), want);
                    close("the phase", e.on_phase(e.phase_from(phase, s)), want);
                }
                close("the retrace", e.reversed().landing(e.landing(a)), a);
            }
            let e = oval(long_first, TAU);
            let a = at_anomaly(e, start);
            close("the antipode", e.antipode(a), e.point_from(a, 0.5));
        }
    }

    /// The heading is the finite difference's direction, in the sense of
    /// travel, and the conjugate semi-diameter's length its speed.
    #[test]
    fn the_heading_is_the_direction_of_travel() {
        let h = 1e-6;
        for turn in [ArcSweep::Ccw, ArcSweep::Cw] {
            for anomaly in [0.0, 0.8, FRAC_PI_2, 4.0] {
                let e = oval(true, turn.sign::<f64>());
                let step = turn.sign::<f64>() * h;
                let d = at_anomaly(e, anomaly + step) - at_anomaly(e, anomaly - step);
                let phase = e.phase_at(at_anomaly(e, anomaly));
                let got = e.heading(phase, turn).get();
                assert!((got - d / d.norm()).norm() < 1e-8, "{turn:?} at {anomaly}");
                let speed = e.conjugate(phase).norm();
                assert!((speed - d.norm() / (2.0 * h)).abs() < 1e-8, "{anomaly}");
            }
        }
    }

    /// The distance from `p` to the ellipse about the origin along x, by
    /// a scan of the quadrant `p` is in, narrowed onto its least.
    fn scanned(e: Ellipse2<f64>, p: Point2<f64>) -> f64 {
        let at = |t: f64| e.on_phase(UnitVec2::of_angle(t)).distance(p);
        let (mut lo, mut hi) = (0.0, FRAC_PI_2);
        let mut best = f64::INFINITY;
        for _ in 0..12 {
            let step = (hi - lo) / 400.0;
            let (k, d) = (0..=400)
                .map(|k| (k, at(lo + f64::from(k) * step)))
                .fold((0, f64::INFINITY), |m, x| if x.1 < m.1 { x } else { m });
            best = best.min(d);
            let mid = lo + f64::from(k) * step;
            (lo, hi) = (mid - 2.0 * step, mid + 2.0 * step);
        }
        best
    }

    fn along_x(semi_u: f64, semi_v: f64) -> Ellipse2<f64> {
        Ellipse2 {
            centre: Point2::new(0.0, 0.0),
            principal: UnitVec2::<f64>::exact_x(),
            semi_u,
            semi_v,
            sweep: 1.0,
        }
    }

    /// **The offset is the distance**, at every anomaly and on either
    /// side, down to a 1000:1 ellipse. Red for a reading scaled by one
    /// semi-axis, and for one along the ray from the centre.
    #[test]
    fn the_offset_off_the_carrier_is_the_distance() {
        for semi_v in [1.0, 0.1, 1e-3] {
            let e = along_x(1.0, semi_v);
            for k in 0..=8 {
                let phase = UnitVec2::of_angle(FRAC_PI_2 * f64::from(k) / 8.0);
                let normal = e.conjugate(phase).normalize();
                for d in [1e-8, -1e-8] {
                    let p = e.on_phase(phase) + Vec2::new(normal.y, -normal.x) * d;
                    let off = e.off_carrier(p);
                    assert!((off - 1e-8).abs() < 1e-10, "{semi_v}, {k}, {d}: {off}");
                    let least = e.off_carrier_at_least(p);
                    assert!(least < 1.01e-8, "{semi_v}, {k}, {d}: {least} over");
                    if d > 0.0 {
                        assert!(least > 0.99e-8, "{semi_v}, {k}: {least} is loose outside");
                    } else {
                        assert!(least > 0.99e-8 * semi_v, "{semi_v}, {k}: {least} inside");
                    }
                    let slip = e.on_phase(e.phase_at(p)).distance(e.on_phase(phase));
                    assert!(slip < 1e-10, "{semi_v}, {k}, {d}: the foot slips {slip}");
                }
            }
        }
        let round = along_x(100.0, 100.0);
        let circle = Arc2 {
            centre: round.centre,
            radius: 100.0,
            sweep: 1.0,
        };
        let p = Point2::new(70.0, 90.0);
        assert!((round.off_carrier(p) - circle.off_carrier(p).abs()).abs() < 1e-12);
    }

    /// **The two readings hold the distance between them**, past a tip
    /// sharper than the offset too, where neither is it.
    #[test]
    fn the_two_readings_hold_the_distance_past_a_sharp_tip() {
        for semi_v in [1e-3, 1e-5, 1e-6, 1e-7] {
            let e = along_x(1.0, semi_v);
            for past in [1e-9, 3e-8, 3e-7, 3e-5] {
                for side in [0.0, 0.3, 1.0, 3.0] {
                    let p = Point2::new(1.0 + past, side * semi_v * (2.0 * past).sqrt());
                    let (off, far) = (e.off_carrier(p), scanned(e, p));
                    assert!(
                        off >= far * (1.0 - 1e-6) - 1e-15,
                        "{semi_v}, {past}, {side}: {off:e} against {far:e}"
                    );
                    let least = e.off_carrier_at_least(p);
                    assert!(
                        (0.0..=far * (1.0 + 1e-6) + 1e-15).contains(&least),
                        "{semi_v}, {past}, {side}: {least:e} over {far:e}"
                    );
                }
            }
        }
    }

    /// **A turn keeps a start's offset in metres**: from either end of a
    /// slender ellipse the landing stands as far off as the start.
    #[test]
    fn a_landing_stands_as_far_off_as_its_start() {
        for semi_v in [0.1, 1e-3] {
            for (from, out) in [(FRAC_PI_2, Vec2::new(0.0, 1.0)), (0.0, Vec2::new(1.0, 0.0))] {
                for sweep in [FRAC_PI_2, -FRAC_PI_2, 1.0] {
                    let e = Ellipse2 {
                        sweep,
                        ..along_x(1.0, semi_v)
                    };
                    let a = e.on_phase(UnitVec2::of_angle(from)) + out * 1e-9;
                    let want = e.on_phase(UnitVec2::of_angle(from + sweep)) + out * 1e-9;
                    let miss = e.landing(a).distance(want);
                    assert!(miss < 1e-13, "{semi_v}, {from}, {sweep}: {miss:e}");
                }
            }
        }
    }

    /// Over a box of semi-axes the start is the point it was given, to
    /// one rounding, and the enclosure holds the member's landing.
    #[test]
    fn a_box_keeps_its_start_and_encloses_its_landing() {
        let member = oval(true, 1.1);
        let boxed = Ellipse2 {
            centre: member.centre.map(Interval::from_f64),
            principal: member.principal.lifted(),
            semi_u: Interval::from_bounds(2.9, 3.1),
            semi_v: Interval::from_f64(1.0),
            sweep: Interval::from_f64(1.1),
        };
        let a = at_anomaly(member, 0.8);
        let start = a.map(Interval::from_f64);
        let at_zero = boxed.point_from(start, Interval::from_f64(0.0));
        assert!(at_zero.x.lo() <= a.x && a.x <= at_zero.x.hi());
        let width = at_zero.x.hi() - at_zero.x.lo();
        assert!(width <= 2.0 * f64::EPSILON * a.x.abs(), "{width}");
        let (end, want) = (boxed.landing(start), member.landing(a));
        assert!(end.x.lo() <= want.x && want.x <= end.x.hi());
        assert!(end.y.lo() <= want.y && want.y <= end.y.hi());
    }
}
