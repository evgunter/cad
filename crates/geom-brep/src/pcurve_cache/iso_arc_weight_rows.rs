//! **An arc rim's certificate pays its weight margin**: a chart column
//! whose sub-arc weight is `cos(h/2) + δ`, `δ` inside the band, misses
//! the circle by up to [`super::arc_rim_weight_miss`], and the envelope
//! must hold that miss. The miss is read here off the geometry itself,
//! `|S(P(t)) − C(t)|` sampled densely, never off the bound's formula.
//! Every row holds at `f64` and at `Interval`, at every ε of the run;
//! `iso_arc_weight_search` sweeps the same check, and
//! `scripts/oracles/iso_arc_weight_miss_mpmath.py` re-derives the miss
//! of its dumped rows at 50 digits.
//!
//! Built with `PCERT_RADIAL_PAIR_MUTANT` naming `arc-rim-weight-unpaid`
//! (the payment dropped), every weight row here and the search go red;
//! naming `arc-rim-span-unpaid` (an in-band overshoot past the arc left
//! unpaid), the overshoot row does; naming `arc-rim-tangent-under` (the
//! lever's tangential term under-read), the short sub-arc row does.
//!
//! The rows' wall: a circle of radius `R` about the origin in `z = 0`,
//! and a wall of `n` uniform rational-quadratic sub-arcs of angle `h` in
//! `u`, linear in `v`, at given held end weights and NORMALIZED interior
//! weights; it is the circle exactly where each interior weight is
//! `cos(h/2)`.

use core::f64::consts::FRAC_1_SQRT_2;

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::spline::{KnotVector, Knots, SpanLocate};
use geom_core::test_support::RawEnds as _;
use geom_core::{Decide, Interval, Point3, Real, Vec3};

/// The scalars the rows certify at, each read at its upper end.
pub(super) trait Scalar: Decide {
    /// A certified row's envelope at its upper end.
    fn envelope(row: &PcurveCache<Self>) -> f64;
}

impl Scalar for f64 {
    fn envelope(row: &PcurveCache<Self>) -> f64 {
        row.certificate().envelope
    }
}

impl Scalar for Interval {
    fn envelope(row: &PcurveCache<Self>) -> f64 {
        row.certificate().envelope.hi()
    }
}

use super::harmonic_sup_rows::{band, zero};
use super::{Pcurve, PcurveCache};
use crate::pick_arc_rim;

const HEIGHT: f64 = 0.01;

#[derive(Debug, Clone)]
pub(super) struct ArcRow {
    pub(super) radius: f64,
    /// The sub-arc angle.
    pub(super) h: f64,
    /// The held weights at the `n + 1` joints.
    pub(super) ends: Vec<f64>,
    /// The `n` interior weights at unit end weights.
    pub(super) normal: Vec<f64>,
}

#[derive(Debug)]
pub(super) enum Verdict {
    /// Certified, with the envelope's upper end.
    Certified {
        envelope: f64,
    },
    Refused(String),
    NoPick(String),
}

impl ArcRow {
    pub(super) fn uniform(radius: f64, h: f64, ends: &[f64], normal: &[f64]) -> Self {
        assert_eq!(
            ends.len(),
            normal.len() + 1,
            "one interior weight per sub-arc"
        );
        Self {
            radius,
            h,
            ends: ends.to_vec(),
            normal: normal.to_vec(),
        }
    }

    /// A row from its held weights `e₀, w₀, e₁, w₁, …, eₙ`.
    pub(super) fn held(radius: f64, h: f64, weights: &[f64]) -> Self {
        let ends: Vec<f64> = weights.iter().step_by(2).copied().collect();
        let normal = (0..ends.len() - 1)
            .map(|k| weights[2 * k + 1] / (ends[k] * ends[k + 1]).sqrt())
            .collect::<Vec<_>>();
        Self::uniform(radius, h, &ends, &normal)
    }

    /// One quarter sub-arc at held weights `w`.
    pub(super) fn quarter(radius: f64, w: [f64; 3]) -> Self {
        Self::held(radius, core::f64::consts::FRAC_PI_2, &w)
    }

    /// Two quarter sub-arcs at held weights `w`.
    pub(super) fn half(radius: f64, w: [f64; 5]) -> Self {
        Self::held(radius, core::f64::consts::FRAC_PI_2, &w)
    }

    pub(super) fn spans(&self) -> usize {
        self.normal.len()
    }

    pub(super) fn angle(&self) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        let n = self.spans() as f64;
        self.h * n
    }

    /// The column's control points in the plane and its held weights.
    pub(super) fn column(&self) -> (Vec<[f64; 2]>, Vec<f64>) {
        let (r, h) = (self.radius, self.h);
        let c = (h / 2.0).cos();
        let mut pts = vec![[r, 0.0]];
        let mut w = vec![self.ends[0]];
        for k in 0..self.spans() {
            #[allow(clippy::cast_precision_loss)]
            let base = h * k as f64;
            let mid = base + h / 2.0;
            pts.push([r / c * mid.cos(), r / c * mid.sin()]);
            w.push(self.normal[k] * (self.ends[k] * self.ends[k + 1]).sqrt());
            pts.push([r * (base + h).cos(), r * (base + h).sin()]);
            w.push(self.ends[k + 1]);
        }
        (pts, w)
    }

    fn carrier<T: Real>(&self) -> Curve3<T> {
        let f = T::from_f64;
        Curve3::circle(
            Point3::new(f(0.0), f(0.0), f(0.0)),
            Vec3::new(f(0.0), f(0.0), f(1.0)),
            geom_core::Size::fixture(f(self.radius)),
            Vec3::new(f(1.0), f(0.0), f(0.0)),
        )
    }

    pub(super) fn wall<T: SpanLocate>(&self) -> Surface<T> {
        self.wall_off::<T>(0.0)
    }

    /// The wall with each interior knot `off` past its joint.
    fn wall_off<T: SpanLocate>(&self, off: f64) -> Surface<T> {
        let f = T::from_f64;
        let (pts, w) = self.column();
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for (p, wk) in pts.iter().zip(&w) {
            for z in [0.0, HEIGHT] {
                control.push(Point3::new(f(p[0]), f(p[1]), f(z)));
                weights.push(f(*wk));
            }
        }
        let n = self.spans();
        let mut ku = vec![0.0, 0.0, 0.0];
        for k in 1..n {
            #[allow(clippy::cast_precision_loss)]
            let t = k as f64 / n as f64 + off;
            ku.extend([t, t]);
        }
        ku.extend([1.0, 1.0, 1.0]);
        let ku = KnotVector::clamped(ku, 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        Surface::Nurbs(std::sync::Arc::new(
            NurbsSurface::new(
                Knots::from(ku).fixture_at(f),
                Knots::from(kv).fixture_at(f),
                control,
                weights,
            )
            .unwrap(),
        ))
    }

    /// The arc rim's certificate at `T`, at the run's band.
    pub(super) fn certify<T: Scalar>(&self) -> Verdict {
        self.certify_to::<T>(self.angle())
    }

    /// The arc rim's certificate at `T` for an edge over `[0, end]`, the
    /// image picked over the whole arc.
    pub(super) fn certify_to<T: Scalar>(&self, end: f64) -> Verdict {
        let band = band();
        let f = T::from_f64;
        let (carrier, wall) = (self.carrier::<T>(), self.wall::<T>());
        let angle = f(self.angle());
        match pick_arc_rim(&carrier, (f(0.0), angle), &wall, band) {
            Err(e) => Verdict::NoPick(format!("{e:?}")),
            Ok(None) => Verdict::NoPick("none".into()),
            Ok(Some(image)) => {
                match PcurveCache::certify(image, f(0.0), f(end), &carrier, &wall, band) {
                    Ok(c) => Verdict::Certified {
                        envelope: T::envelope(&c),
                    },
                    Err(e) => Verdict::Refused(format!("{e:?}")),
                }
            }
        }
    }

    /// `sup |S(P(t)) − C(t)|` over the arc at `f64`, sampled at 4001
    /// parameters and refined about the worst: a lower bound on the
    /// miss, read off the image and the wall rather than any formula.
    pub(super) fn sampled_miss(&self) -> f64 {
        self.sampled_miss_to(self.angle())
    }

    /// The same over an edge `[0, end]`, the image picked over the arc.
    pub(super) fn sampled_miss_to(&self, end: f64) -> f64 {
        let (carrier, wall) = (self.carrier::<f64>(), self.wall::<f64>());
        let image: Pcurve<f64> = pick_arc_rim(&carrier, (0.0, self.angle()), &wall, band())
            .expect("pick decided")
            .expect("an arc rim");
        let miss = |t: f64| {
            let p = image.eval(t);
            (wall.eval(p.x, p.y) - carrier.eval(t)).norm()
        };
        const N: usize = 4000;
        #[allow(clippy::cast_precision_loss)]
        let at = |i: usize| end * i as f64 / N as f64;
        let (mut best, mut arg) = (0.0_f64, 0);
        for i in 0..=N {
            let m = miss(at(i));
            if m > best {
                (best, arg) = (m, i);
            }
        }
        let (mut lo, mut hi) = (at(arg.saturating_sub(1)), at((arg + 1).min(N)));
        for _ in 0..60 {
            let (m1, m2) = (lo + (hi - lo) * 0.382, lo + (hi - lo) * 0.618);
            if miss(m1) < miss(m2) {
                lo = m1;
            } else {
                hi = m2;
            }
        }
        best.max(miss(0.5 * (lo + hi)))
    }

    /// The rounding the sampled miss carries: an `f64` read of a point
    /// at the radius's scale, a few units in the last place of it,
    /// amplified by the map's Möbius skew `max(λ, 1/λ)`. The oracle
    /// re-derives the dumped rows exactly, without it.
    pub(super) fn eval_rounding(&self) -> f64 {
        let skew = self
            .ends
            .windows(2)
            .map(|e| (e[0] / e[1]).sqrt().max((e[1] / e[0]).sqrt()))
            .fold(1.0_f64, f64::max);
        16.0 * f64::EPSILON * self.radius * skew
    }
}

const R: f64 = 0.005;

fn assert_holds<T: Scalar>(row: &ArcRow, label: &str) -> f64 {
    match row.certify::<T>() {
        Verdict::Certified { envelope } => {
            let miss = row.sampled_miss();
            assert!(
                envelope >= miss - row.eval_rounding(),
                "{label}: envelope {envelope:e} under the sampled miss {miss:e} ({row:?})"
            );
            envelope
        }
        other => panic!("{label}: expected a certificate, got {other:?} ({row:?})"),
    }
}

/// The reviewer's one-span quarter at weights `(1, 1 + δ, 2)`, with `δ`
/// a tenth of the band in metres, and the same at one end weight. The
/// miss is radial at the middle and its sup is `0.27·R·δ_w`.
#[test]
fn a_near_circle_quarter_pays_its_weight() {
    let d = zero() / (10.0 * R);
    for (label, row) in [
        (
            "held ends (1, 1+δ, 2)",
            ArcRow::quarter(R, [1.0, 1.0 + d, 2.0]),
        ),
        (
            "one end weight",
            ArcRow::quarter(R, [1.0, core::f64::consts::FRAC_1_SQRT_2 + d, 1.0]),
        ),
    ] {
        let env = assert_holds::<f64>(&row, label);
        let miss = row.sampled_miss();
        assert!(miss > 0.0, "{label}: the row is off the circle");
        assert!(
            env <= 2.0 * miss + 1e-15,
            "{label}: envelope {env:e} far over the miss {miss:e}"
        );
        assert_holds::<Interval>(&row, label);
    }
}

/// The reviewer's two-span half at ends `(1, 2, 1)`, the second span's
/// weight off by `δ`: each sub-arc's margin is paid, not the first's.
#[test]
fn a_near_circle_second_span_pays_its_weight() {
    let d = zero() / (10.0 * R);
    let row = ArcRow::half(R, [1.0, 1.0, 2.0, 1.0 + d, 1.0]);
    assert_holds::<f64>(&row, "half, second span off");
    assert_holds::<Interval>(&row, "half, second span off");
}

/// Short sub-arcs, where the weight's miss is mostly tangential: at 1°
/// it is 88 times the radial miss at the middle, and the bound holds it
/// within a few parts in 10⁵, so a lever that under-reads the
/// tangential half (`arc-rim-tangent-under`, 0.87 of the sup) goes red.
/// `δ` is half the band in metres, either side. The miss scales with the
/// band and the sampled miss's rounding with the radius, so the radius
/// is the one that makes the arc a thousand bands long: the span decides
/// forward, and the rounding stays far under the miss.
#[test]
fn a_short_sub_arc_pays_its_tangential_miss() {
    for deg in [1.0_f64, 3.0, 10.0] {
        let h = deg.to_radians();
        let r = 1e3 * zero() / h;
        let c = (h / 2.0).cos();
        for side in [1.0, -1.0] {
            let d = side * zero() / (2.0 * r);
            let row = ArcRow::uniform(r, h, &[1.0, 1.0], &[c + d]);
            let label = format!("{deg}° sub-arc, δ {d:e}");
            let env = assert_holds::<f64>(&row, &label);
            assert!(
                row.sampled_miss() > 100.0 * row.eval_rounding(),
                "{label}: the row is off the circle past rounding"
            );
            assert!(env > 0.0, "{label}: the weight is paid");
            assert_holds::<Interval>(&row, &label);
        }
    }
}

/// Sub-arcs past 129°, where the radius alone under-reads the miss: a
/// 150° sub-arc costs 2.27·R·δ at its middle, a 170° one 9.6·R·δ.
#[test]
fn a_wide_sub_arc_pays_past_the_radius() {
    for deg in [150.0_f64, 170.0] {
        let h = deg.to_radians();
        let c = (h / 2.0).cos();
        let d = zero() / (40.0 * R);
        let row = ArcRow::uniform(R, h, &[1.0, 1.0], &[c + d]);
        let env = assert_holds::<f64>(&row, "wide sub-arc");
        assert!(
            row.sampled_miss() > R * d,
            "{deg}°: the miss is over the radius's reading"
        );
        assert!(env > R * d, "{deg}°: the envelope reads past the radius");
        assert_holds::<Interval>(&row, "wide sub-arc");
    }
}

/// An edge running past its image's arc by a tenth of the band in
/// metres reads as on the arc's end, and pays the chord the clamped map
/// leaves there.
#[test]
fn a_span_past_the_arc_pays_its_overshoot() {
    let row = ArcRow::quarter(R, [1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0]);
    let end = row.angle() + zero() / (10.0 * R);
    let miss = row.sampled_miss_to(end);
    assert!(
        miss > 1e3 * row.eval_rounding(),
        "the edge runs off the arc: {miss:e}"
    );
    for (scalar, verdict) in [
        ("f64", row.certify_to::<f64>(end)),
        ("interval", row.certify_to::<Interval>(end)),
    ] {
        match verdict {
            Verdict::Certified { envelope } => assert!(
                envelope >= miss - row.eval_rounding(),
                "{scalar}: envelope {envelope:e} under the overshoot's miss {miss:e}"
            ),
            other => panic!("{scalar}: expected a certificate, got {other:?}"),
        }
    }
}

/// **Each parameter slack is paid at the wall's stretch.** On an exact rim,
/// one parameter at a time a twentieth of the band off: the wall's middle
/// knot, the image's far end, its start on the high side, and its row, which
/// drifts across. The envelope holds that much, where the rim as it stands
/// costs rounding alone. Each case is red with its own term dropped.
#[test]
fn a_rims_parameter_slacks_are_paid_at_the_walls_stretch() {
    let row = ArcRow::half(R, [1.0, FRAC_1_SQRT_2, 1.0, FRAC_1_SQRT_2, 1.0]);
    let carrier = row.carrier::<f64>();
    // The half circle from its far end back, for an image that runs down.
    let back = Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
        geom_core::Size::fixture(R),
        Vec3::new(-1.0, 0.0, 0.0),
    );
    let picked = pick_arc_rim(&carrier, (0.0, row.angle()), &row.wall::<f64>(), band());
    let Ok(Some(Pcurve::IsoArc { breaks, .. })) = picked else {
        panic!("an exact arc rim: {picked:?}")
    };
    let envelope = |off: f64, (u, v): (f64, f64), (du, dv): (f64, f64)| {
        let Curve3::Circle(circle) = (if du > 0.0 { &carrier } else { &back }) else {
            unreachable!("the rows' carrier is a circle")
        };
        let wall = row.wall_off::<f64>(off);
        let payload = wall.spline_chart().unwrap();
        let placed = (geom_core::Point2::new(u, v), geom_core::Vec2::new(du, dv));
        let arc = (0.0, row.angle());
        super::iso_arc_envelope(
            placed,
            arc,
            (&breaks, &[]),
            circle,
            (payload, super::stretch_ends(payload)),
            0.0,
            band(),
        )
        .unwrap()
        .ends()
        .unwrap()
        .hi()
    };
    let (sup_u, sup_v) = {
        let wall = row.wall::<f64>();
        let (u, v) = super::stretch_ends(wall.spline_chart().unwrap());
        (u.greatest().get(), v.greatest().get())
    };
    let paid = zero() / 20.0;
    let (u, v) = (paid / sup_u, paid / sup_v);
    assert!(envelope(0.0, (0.0, 0.0), (1.0, 0.0)) < 0.1 * paid);
    assert!(envelope(0.0, (1.0, 0.0), (-1.0, 0.0)) < 0.1 * paid);
    for (what, got) in [
        ("a knot", envelope(u, (0.0, 0.0), (1.0, 0.0))),
        ("the far end", envelope(0.0, (0.0, 0.0), (1.0 - u, 0.0))),
        (
            "a high start",
            envelope(0.0, (1.0 - u, 0.0), (u - 1.0, 0.0)),
        ),
        ("a drift", envelope(0.0, (0.0, 0.0), (1.0, v))),
    ] {
        assert!(
            0.9 * paid <= got && got < 2.0 * paid,
            "{what}: {got:e} of {paid:e}"
        );
    }
}

/// The images of a wall on `row`, the held weight `k` of its column read
/// at `weight(k, w)`.
fn images<T: SpanLocate>(row: &ArcRow, weight: impl Fn(usize, f64) -> T) -> Vec<Pcurve<T>> {
    let wall = row.wall::<f64>();
    let wall = wall.spline_chart().unwrap();
    let chart = NurbsSurface::new(
        wall.knot_values_u().fixture_at(T::from_f64),
        wall.knot_values_v().fixture_at(T::from_f64),
        wall.control().iter().map(|p| p.map(T::from_f64)).collect(),
        // Two rows, `v` first.
        (wall.weights().iter().enumerate())
            .map(|(at, &w)| weight(at / 2, w))
            .collect(),
    )
    .unwrap();
    crate::arc_rim_candidates(&chart, T::zero(), T::from_f64(row.angle()))
}

/// **A joint's weight that moves moves the arc rim's map**, whatever the
/// joints' weights are at the value: on columns whose end weights are one
/// value and on one whose are not, each held weight moves alone, and each
/// image's tangent is the central difference of the plain image. The
/// values are the plain image's bits, and a four-slot image has the
/// one-slot images' tangents. Red where an image at one end weight keeps
/// the standard map's tangent.
#[test]
fn a_moving_joint_weight_moves_the_arc_rims_map() {
    use geom_core::{Dual64, Dual64x4, TangentSlot};
    const H: f64 = 1e-5;
    let w = FRAC_1_SQRT_2;
    for row in [
        ArcRow::quarter(R, [1.0, w, 1.0]),
        ArcRow::half(R, [0.7, 0.7 * w, 0.7, 0.7 * w, 0.7]),
        ArcRow::half(R, [1.0, w, 1.0, w * 2.0_f64.sqrt(), 2.0]),
    ] {
        let joints = row.ends.len();
        let plain = images(&row, |_, w| w);
        let four = images(&row, |k, w| {
            if k % 2 == 0 {
                Dual64x4::seeded(w, TangentSlot(k / 2)).unwrap()
            } else {
                Dual64x4::still(w)
            }
        });
        assert_eq!(plain.len(), 4);
        let mut most = 0.0_f64;
        for (joint, share) in (0..joints).flat_map(|j| [0.1, 0.3, 0.45, 0.8].map(|s| (j, s))) {
            let t = share * row.angle();
            let moved = |h: f64| images(&row, |k, w| if k == 2 * joint { w + h } else { w });
            let one = images(&row, |k, w| {
                Dual64::new(w, if k == 2 * joint { 1.0 } else { 0.0 })
            });
            let (ahead, behind) = (moved(H), moved(-H));
            for i in 0..4 {
                let got = one[i].eval(Dual64::constant(t)).x;
                let fd = (ahead[i].eval(t).x - behind[i].eval(t).x) / (2.0 * H);
                assert!(
                    (got.deriv - fd).abs() < 1e-8,
                    "{row:?}, joint {joint}, t={t}, image {i}: {got:?}, {fd}"
                );
                assert_eq!(got.value.to_bits(), plain[i].eval(t).x.to_bits());
                let slots = four[i].eval(Dual64x4::still(t)).x;
                assert_eq!(slots.value.to_bits(), got.value.to_bits());
                let slot = slots.slot(TangentSlot(joint)).unwrap();
                assert!((slot - got.deriv).abs() < 1e-12, "{slot}, {got:?}");
                most = most.max(fd.abs());
            }
        }
        assert!(most > 0.05, "{row:?}: {most}");
    }
}

/// **The normal weight moves as `w₁/√(w₀·w₂)` does** where its end weights
/// are one value: `−w₁/2w₀²` in each of them, and `1/w₀` in the interior
/// one. Red where it moves as `w₁/w₀`.
#[test]
fn a_normal_weight_at_one_end_weight_moves_with_both() {
    use geom_core::Dual64;
    let held = [0.8, 0.6, 0.8];
    let by_end = -0.6 / (2.0 * 0.8 * 0.8);
    for (k, want) in [by_end, 1.0 / 0.8, by_end].into_iter().enumerate() {
        let at = |j: usize| Dual64::new(held[j], if j == k { 1.0 } else { 0.0 });
        let got = super::arc_rim_normal_weight(at(0), at(1), at(2));
        assert_eq!(got.value.to_bits(), (held[1] / held[0]).to_bits());
        assert!(
            (got.deriv - want).abs() < 1e-14,
            "weight {k}: {got:?}, {want}"
        );
    }
}
