//! Review of PR 11968's mend: conics drawn to leave an elliptic wall early,
//! late or only in the middle, each edge that measures held to the distance
//! it was shown to and to a quadrature of its own points.
//! `review_11968_arc <seed> <count>`
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    missing_docs
)]
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Frame, SectionAxes, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{LoopEdge, curved_face_loops};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Dual, Interval, Point3, Real, Size, Tol, Vec3};
use std::collections::BTreeMap;
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
}
fn v3<T: Real>(v: Vec3<f64>) -> Vec3<T> {
    Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}
fn p3<T: Real>(v: Point3<f64>) -> Point3<T> {
    Point3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}
fn frame<T: Real>() -> Frame<T> {
    let v = |x: f64, y: f64, z: f64| {
        let t = |k: f64| T::from_f64(k) / T::from_f64(3.0);
        Vec3::new(t(x), t(y), t(z))
    };
    Frame::new(
        p3(Point3::new(-0.5, 4.0, 1.25)),
        v(2.0, 2.0, 1.0),
        v(1.0, -2.0, 2.0),
    )
}
/// An ellipse by its frame and semi-axes.
#[derive(Clone, Copy)]
struct Oval {
    centre: Point3<f64>,
    n: Vec3<f64>,
    x: Vec3<f64>,
    size: (f64, f64),
}
impl Oval {
    /// The ellipse `centre + a·cos s + b·sin s`, and what `s` is less its own parameter.
    fn of(centre: Point3<f64>, a: Vec3<f64>, b: Vec3<f64>) -> (Self, f64) {
        let th = 0.5 * (2.0 * a.dot(b)).atan2(a.norm_squared() - b.norm_squared());
        let (x, y) = (a * th.cos() + b * th.sin(), b * th.cos() - a * th.sin());
        (
            Self {
                centre,
                n: x.cross(y).normalize(),
                x: x.normalize(),
                size: (x.norm(), y.norm()),
            },
            th,
        )
    }
    fn curve<T: Real>(&self) -> Curve3<T> {
        Curve3::Ellipse(geom::Ellipse::new(
            Frame::new(p3(self.centre), v3(self.n), v3(self.x)),
            Size::fixture(T::from_f64(self.size.0)),
            Size::fixture(T::from_f64(self.size.1)),
        ))
    }
}
fn measure<T: Decide>(
    (a, b): (f64, f64),
    (low, high): (&Oval, &Oval),
    (u0, u1): (f64, f64),
    tall: (f64, f64),
    (t0, t1): (f64, f64),
    back: bool,
) -> Result<(T, T), String> {
    let f = frame::<T>();
    let l = T::from_f64;
    let up = |u: f64, (v0, v1): (f64, f64)| {
        let foot = f.origin() + f.u_ref() * l(a * u.cos()) + f.v_ref() * l(b * u.sin());
        LoopEdge::hand_built(
            Curve3::line(foot, f.axis_unit()),
            l(v0.min(v1)),
            l(v0.max(v1)),
            v0 < v1,
            0,
            1,
        )
    };
    let (lo, hi) = (u0.min(u1), u0.max(u1));
    let left = u0 < u1;
    let top = LoopEdge::hand_built(high.curve::<T>(), l(t0), l(t1), back, 0, 1);
    let bottom = LoopEdge::hand_built(low.curve::<T>(), l(lo), l(hi), left, 0, 1);
    let loops = if (t1 - t0) >= TAU - 1e-13 {
        vec![vec![bottom], vec![top]]
    } else {
        vec![vec![
            bottom,
            up(u1, (0.0, tall.1)),
            top,
            up(u0, (tall.0, 0.0)),
        ]]
    };
    let loops: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
    let wall = Surface::EllipticCylinder {
        frame: f,
        section: SectionAxes::fixture_at(a, b, Tol::witness()),
    };
    curved_face_loops(
        &wall,
        &loops,
        FaceSense::ALONG,
        Band::linear(Tol::witness()).unwrap(),
    )
    .map(|m| (m.area, m.flux))
    .map_err(|e| format!("{e:?}").chars().take(28).collect())
}
fn main() {
    let arg: Vec<u64> = std::env::args()
        .skip(1)
        .map(|a| a.parse().unwrap())
        .collect();
    let eps = Tol::witness().eps();
    let mut r = Rng(arg[0].wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let f = frame::<f64>();
    let (eu, ev, k) = (f.u_ref(), f.v_ref(), f.axis());
    let mut tally = BTreeMap::<String, usize>::new();
    let mut top = BTreeMap::<&str, (f64, String)>::new();
    for i in 0..arg[1] {
        let ratio = 40f64.powf(r.u());
        let (a, b) = if r.u() < 0.5 {
            (2.0, 2.0 / ratio)
        } else {
            (2.0 / ratio, 2.0)
        };
        let u0 = if r.u() < 0.2 {
            [0.0, 0.5, 1.0, 1.5][(r.u() * 4.0) as usize] * PI
        } else {
            r.r(-PI, PI)
        };
        // Which way the conic runs about the axis.
        let beta = if r.u() < 0.5 { 1.0 } else { -1.0 };
        let span = match (r.u() * 5.0) as usize {
            0 => TAU,
            1 => r.r(PI, TAU - 0.05),
            2 => r.r(PI / 2.0, PI),
            _ => 10f64.powf(r.r(if eps > 1e-10 { -3.0 } else { -4.0 }, 0.19)),
        };
        // The conic less the section, `d + g·sin δ + h·(1 − cos δ)`.
        let mut any = || eu * r.r(-1.0, 1.0) + ev * r.r(-1.0, 1.0);
        let (mut d, mut g, mut h) = (any(), any(), any());
        let how = (r.u() * 5.0) as usize;
        let zero = Vec3::new(0.0, 0.0, 0.0);
        match how {
            0 => (g, h) = (zero, zero),
            1 => (d, h) = (zero, zero),
            2 => (d, g) = (zero, zero),
            3 => {
                d = zero;
                g = h * (-(span / 2.0).tan());
            }
            _ => {}
        }
        let miss = |s: f64| (d + g * s.sin() + h * (1.0 - s.cos())).norm();
        let most = (0..=400)
            .map(|j| miss(span * f64::from(j) / 400.0))
            .fold(0.0, f64::max);
        let share = r.r(0.2, 1.4) * eps / most;
        let (d, g, h) = (d * share, g * share, h * share);
        if [d, g, h].iter().any(|v| v.norm() > 0.3 * a.min(b)) {
            *tally.entry("skipped, no such conic".into()).or_default() += 1;
            continue;
        }
        let at = |u: f64| eu * (a * u.cos()) + ev * (b * u.sin());
        let on = |u: f64| ev * (b * u.cos()) - eu * (a * u.sin());
        let steep = 10f64.powf(r.r(-1.0, 0.5))
            * std::env::var("STEEP").map_or(1.0, |x| x.parse::<f64>().unwrap());
        let (level, climb) = (steep * r.r(-1.0, 1.0), steep * r.r(-1.0, 1.0));
        let mid = 8.0 + 2.0 * steep;
        let out = at(u0) - h + k * level;
        let ahead = on(u0) * beta + g + k * climb;
        let (high, th) = Oval::of(f.origin() + d + h + k * mid, out, ahead);
        let low = Oval {
            centre: f.origin(),
            n: k,
            x: eu,
            size: (a, b),
        };
        let point = |s: f64| at(u0 + beta * s) + d + g * s.sin() + h * (1.0 - s.cos());
        let height = |s: f64| mid + level * s.cos() + climb * s.sin();
        let anomaly = |s: f64| {
            let p = point(s);
            let near = u0 + beta * s;
            let got = (p.dot(ev) / b).atan2(p.dot(eu) / a);
            near + (got - near + PI).rem_euclid(TAU) - PI
        };
        // The face lies under the conic: its foot runs the way `u` grows.
        let (s0, s1) = if beta > 0.0 { (0.0, span) } else { (span, 0.0) };
        let (from, to) = if span == TAU {
            (u0, u0 + TAU)
        } else {
            (anomaly(s0), anomaly(s1))
        };
        let got = |t: ()| {
            let _ = t;
            (
                (a, b),
                (&low, &high),
                (from, to),
                (height(s0), height(s1)),
                (-th, span - th),
                beta < 0.0,
            )
        };
        let (x1, x2, x3, x4, x5, x6) = got(());
        let plain = measure::<f64>(x1, x2, x3, x4, x5, x6);
        let wide = measure::<Interval>(x1, x2, x3, x4, x5, x6);
        let dual = measure::<Dual<f64>>(x1, x2, x3, x4, x5, x6);
        let spans = if span == TAU {
            "whole"
        } else if span > PI {
            "past a half"
        } else if span > PI / 2.0 {
            "past a quarter"
        } else {
            "short"
        };
        let real = most * share;
        let kind = [
            "off by one step",
            "slope",
            "bend",
            "middle only",
            "all three",
        ][how];
        *tally
            .entry(format!(
                "{spans}: f64 {}",
                plain
                    .as_ref()
                    .map_or_else(String::clone, |_| "measured".into())
            ))
            .or_default() += 1;
        *tally
            .entry(format!(
                "interval {}",
                wide.as_ref()
                    .map_or_else(String::clone, |_| "measured".into())
            ))
            .or_default() += 1;
        if plain.is_ok() != dual.is_ok() {
            *tally.entry("DUAL ANSWERS OTHERWISE".into()).or_default() += 1;
        }
        let Ok((area, flux)) = plain else { continue };
        // The truth: the conic's own points.
        let n = 2000;
        let g3 = [
            (-(0.6f64.sqrt()), 5.0 / 18.0),
            (0.0, 8.0 / 18.0),
            (0.6f64.sqrt(), 5.0 / 18.0),
        ];
        let mut want = 0.0;
        for j in 0..n {
            for (z, w) in g3 {
                let s = span * (f64::from(j) + 0.5 + 0.5 * z) / f64::from(n);
                let p = point(s);
                let rate = on(u0 + beta * s) * beta + g * s.cos() + h * s.sin();
                let (x, y) = (p.dot(eu) / a, p.dot(ev) / b);
                let du = (x * rate.dot(ev) / b - y * rate.dot(eu) / a) / (x * x + y * y);
                let l = x.hypot(y);
                want +=
                    beta * w * span / f64::from(n) * height(s) * du * (a * y / l).hypot(b * x / l);
            }
        }
        // The section measured: the start's own direction, turned.
        let (p0, turn) = (
            point(if beta > 0.0 { span } else { 0.0 }),
            if beta > 0.0 { -1.0 } else { 1.0 },
        );
        let _ = (p0, turn);
        let first = anomaly(if beta < 0.0 { 0.0 } else { span });
        let shown = (0..=400)
            .map(|j| {
                let s = span * f64::from(j) / 400.0;
                let u = if beta < 0.0 {
                    first - s
                } else {
                    first - (span - s)
                };
                (point(s) - at(u)).norm()
            })
            .fold(0.0, f64::max);
        let what = format!(
            "#{i} ({a},{b}) {kind} {spans} {span:.3} from {u0:.3} beta {beta} level {level:.2} climb {climb:.2}"
        );
        let mut note = |name: &'static str, x: f64| {
            let e = top.entry(name).or_insert((0.0, String::new()));
            if x > e.0 {
                *e = (x, what.clone());
            }
        };
        note("1 edge off its wall at most by the draw, eps", real / eps);
        note("2 edge off the section measured, eps", shown / eps);
        note("3 area's miss, eps", (area - want).abs() / eps);
        note(
            "4 area's miss over the face's height, eps",
            (area - want).abs() / (eps * mid),
        );
        if shown > 1.01 * eps + 1e-14 {
            *tally
                .entry("measured, and past eps off the section measured".into())
                .or_default() += 1;
        }
        if let Ok((ia, il)) = wide {
            let out = |e: Interval, x: f64| x < e.lo() - 1e-14 || x > e.hi() + 1e-14;
            if out(ia, area) || out(il, flux) {
                *tally.entry("INTERVAL MISSES f64".into()).or_default() += 1;
            }
        }
    }
    println!("eps {eps:e}");
    for (k, n) in tally {
        println!("{n:7} {k}");
    }
    for (k, (x, w)) in top {
        println!("  worst {k}: {x:.3e}  {w}");
    }
}
