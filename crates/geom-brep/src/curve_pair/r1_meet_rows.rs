//! Probe of review R1: what `meet` says on an arc of an ellipse, against
//! samples of its distance from the other curve. It prints and does not assert.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

use core::f64::consts::PI;
use std::collections::BTreeMap;

use geom::Curve3;
use geom_core::{Band, Point3, Size, Vec3};

use super::{MeetingKind, Span, meet};

#[derive(Clone, Copy, Debug)]
struct Oval {
    c: [f64; 2],
    turn: f64,
    a: f64,
    b: f64,
}

impl Oval {
    fn curve(self) -> Curve3<f64> {
        let (p, n) = (Point3::new(self.c[0], self.c[1], 0.0), Vec3::new(0.0, 0.0, 1.0));
        let u = Vec3::new(self.turn.cos(), self.turn.sin(), 0.0);
        if self.a == self.b {
            Curve3::circle(p, n, Size::fixture(self.a), u)
        } else {
            Curve3::ellipse(p, n, Size::fixture(self.a), Size::fixture(self.b), u).unwrap()
        }
    }
    fn local(self, q: Point3<f64>) -> [f64; 2] {
        let (x, y) = (q.x - self.c[0], q.y - self.c[1]);
        let (s, c) = self.turn.sin_cos();
        [x * c + y * s, y * c - x * s]
    }
    /// Signed distance to first order, true where it is small, and the angle.
    fn off(self, q: Point3<f64>) -> (f64, f64) {
        let [x, y] = self.local(q);
        let f = (x / self.a).powi(2) + (y / self.b).powi(2) - 1.0;
        let g = 2.0 * (x / self.a.powi(2)).hypot(y / self.b.powi(2));
        (f / g, (y / self.b).atan2(x / self.a))
    }
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn log(&mut self, lo: f64, hi: f64) -> f64 {
        lo * (hi / lo).powf(self.f())
    }
}

#[test]
fn r1_meet_on_an_arc() {
    let get = |name: &str, or: f64| std::env::var(name).map_or(or, |s| s.parse().unwrap());
    let (n, seed, eps) = (get("R1_N", 6000.0) as usize, get("R1_SEED", 1.0) as u64, get("R1_EPS", 1e-9));
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut rng = Rng(0x1234_5678_9ABC_DEF1 ^ (seed * 104_729));
    let mut table = BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for _ in 0..n {
        let a = rng.log(0.05, 2.0);
        let one = Oval { c: [0.0, 0.0], turn: 2.0 * PI * rng.f(), a, b: a * rng.log(0.1, 0.98) };
        let curve = one.curve();
        // The other passes `one` at `at`, `gap` off, tangent there.
        let at = 2.0 * PI * rng.f();
        let gap = eps * (30.0 * rng.f() - 15.0);
        let (p, d) = (curve.eval(at), curve.deriv(at).normalize());
        let b = rng.log(0.05, 2.0);
        let ratio = if rng.f() < 0.4 { 1.0 } else { rng.log(0.1, 0.98) };
        let ph = 2.0 * PI * rng.f();
        let bare = Oval { c: [0.0, 0.0], turn: 0.0, a: b, b: b * ratio };
        let (t0, q0) = (bare.curve().deriv(ph), bare.curve().eval(ph));
        let flip = if rng.f() < 0.5 { PI } else { 0.0 };
        let turn = d.y.atan2(d.x) - t0.y.atan2(t0.x) + flip;
        let (s, c) = turn.sin_cos();
        let out = [d.y, -d.x];
        let two = Oval {
            c: [p.x + out[0] * gap - (q0.x * c - q0.y * s), p.y + out[1] * gap - (q0.x * s + q0.y * c)],
            turn,
            ..bare
        };
        let other = two.curve();
        // An arc with an end by the near pass, or anywhere.
        let bend = 1.0 / a;
        let arc = (2.0 * eps / bend).sqrt() / a;
        let near = |rng: &mut Rng| at + (if rng.f() < 0.5 { 1.0 } else { -1.0 }) * rng.log(0.1, 1e4) * arc;
        let from = if rng.f() < 0.6 { near(&mut rng) } else { 2.0 * PI * rng.f() };
        let span = (from, from + rng.log(1e-3, 6.0));
        let whole = rng.f() < 0.5;
        let start = 2.0 * PI * rng.f();
        let (sa, sb) = (Span::new(&curve, span), Span::new(&other, if whole { (start, start + 6.2) } else { (start, start + rng.log(0.3, 6.0)) }));
        let bspan = sb.params();
        for (order, met) in [("ab", meet(&sa, &sb, band)), ("ba", meet(&sb, &sa, band))] {
            let Ok(met) = met else {
                *table.entry(format!("{order} refused")).or_default() += 1;
                continue;
            };
            if met.shared.is_some() {
                *table.entry(format!("{order} shared")).or_default() += 1;
                continue;
            }
            let ts: Vec<(f64, bool)> = met.points.iter().map(|m| (if order == "ab" { m.params.0 } else { m.params.1 }, matches!(m.kind, MeetingKind::Touch { .. }))).collect();
            // Every reported point is in the band of both.
            let mut verdict = "ok";
            for &(t, _) in &ts {
                if two.off(curve.eval(t)).0.abs() > 1.2 * eps {
                    verdict = "REPORTED OFF";
                }
            }
            // Every sampled place well in the zero, on both spans, has a point
            // reported in its own stretch.
            let off = |t: f64| two.off(curve.eval(t));
            let on_b = |ang: f64| {
                let k = (ang - bspan.0).rem_euclid(2.0 * PI);
                let slack = 20.0 * eps / b / ratio;
                k > slack && k < bspan.1 - bspan.0 - slack
            };
            let m = 3000;
            let step = (span.1 - span.0) / f64::from(m);
            let mut places = Vec::new();
            for i in 0..m {
                let (l, r) = (span.0 + step * f64::from(i), span.0 + step * f64::from(i + 1));
                let (fl, fr) = (off(l).0, off(r).0);
                if fl.signum() != fr.signum() {
                    let (mut l, mut r) = (l, r);
                    for _ in 0..60 {
                        let c = 0.5 * (l + r);
                        if off(c).0.signum() == fl.signum() { l = c } else { r = c }
                    }
                    places.push((0.5 * (l + r), true));
                } else {
                    // A least by golden halving.
                    let (mut l, mut r) = (l - step, r + step);
                    if off(0.5 * (l + r)).0.abs() > off(l).0.abs().min(off(r).0.abs()) { continue }
                    for _ in 0..90 {
                        let (c, d) = (l + (r - l) * 0.45, l + (r - l) * 0.55);
                        if off(c).0.abs() < off(d).0.abs() { r = d } else { l = c }
                    }
                    let t = 0.5 * (l + r);
                    if t > span.0 && t < span.1 && off(t).0.abs() < 0.8 * eps {
                        places.push((t, false));
                    }
                }
            }
            let mut worst = String::new();
            for &(t, _) in &places {
                if !on_b(off(t).1) || (off(t).0.abs() > 0.8 * eps) {
                    continue;
                }
                let held = ts.iter().any(|&(m, _)| {
                    let by = (m - t).rem_euclid(2.0 * PI);
                    let by = if by > PI { by - 2.0 * PI } else { by };
                    (0..=60).all(|i| off(t + by * f64::from(i) / 60.0).0.abs() < 10.0 * eps)
                });
                if !held {
                    verdict = "MISSED";
                    worst = format!("t {t} off {} eps", off(t).0 / eps);
                }
            }
            if verdict != "ok" && shown < 8 {
                shown += 1;
                println!("{verdict} {order} {worst} span {span:?} gap {} eps at {at}\n   {one:?}\n   {two:?} {bspan:?}\n   met {ts:?}", gap / eps);
            }
            *table.entry(format!("{order} {verdict}")).or_default() += 1;
        }
    }
    for (k, n) in table {
        println!("T {k} {n}");
    }
}
