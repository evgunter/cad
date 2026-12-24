//! Review probe of PR 10340: a generator of its own, dumping `meet`'s answer
//! and its k_stats record, so the head and its merge base can be compared.
#![allow(clippy::all, clippy::unwrap_used, clippy::panic, missing_docs, dead_code)]

use core::f64::consts::{PI, TAU};
use std::io::Write as _;
use std::hash::{Hash, Hasher};

use geom::{Conic as _, Curve3, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::lift::Stated;
use geom_core::test_support::RawEnds;
use geom_core::{Band, Interval, Point3, Real, Size, UnitVec3, Vec3};
use test_utils::fuzz::Rng;

use super::{MeetFault, Span, meet};

pub(super) type Side = (Curve3<f64>, (f64, f64), bool);

fn envf(k: &str, d: f64) -> f64 {
    std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d)
}

fn unit(r: &mut Rng) -> Vec3<f64> {
    let (z, t) = (r.range(-1.0, 1.0), r.range(0.0, TAU));
    let f = (1.0 - z * z).sqrt();
    Vec3::new(f * t.cos(), f * t.sin(), z)
}

fn tiny(r: &mut Rng) -> f64 {
    let s = if r.below(2) == 0 { 1.0 } else { -1.0 };
    s * r.log_uniform(1e-16, 1e-2)
}

/// A curve through `at` with tangent `t` in the plane of normal `n`
/// (made square), kind 0 line, 1 circle, 2 ellipse, 3 arc-held ellipse.
fn through(r: &mut Rng, kind: usize, at: Point3<f64>, t: Vec3<f64>, n: Vec3<f64>, size: f64) -> Side {
    let t = t.normalize();
    let n = (n - t * n.dot(t)).normalize();
    if kind == 0 {
        let origin = match r.below(4) {
            0 => 0.0,
            1 => r.range(-900.0, 900.0),
            _ => r.range(-1.0, 1.0) * size.min(500.0),
        };
        let c = Curve3::line(at - t * origin, UnitVec3::squared(t));
        let mut reach = || match r.below(5) {
            0 => 0.0,
            1 => r.log_uniform(1e-12, 1e-3),
            _ => r.log_uniform(1e-3, 300.0),
        };
        let (lo, hi) = (reach(), reach());
        return (c, (origin - lo, origin + hi.max(1e-13)), true);
    }
    let ratio = if kind == 1 { 1.0 } else { r.log_uniform(1e-4, 1.0) };
    let (p, q) = if r.below(2) == 0 { (size, size * ratio) } else { (size * ratio, size) };
    let s = match r.below(4) {
        0 => [0.0, PI / 2.0, PI, 1.5 * PI][r.below(4)],
        1 => tiny(r),
        _ => r.range(0.0, TAU),
    };
    let (sin, cos) = s.sin_cos();
    let (x, y) = (-p * sin, q * cos);
    let sp = x.hypot(y);
    let (x, y) = (x / sp, y / sp);
    let side = n.cross(t);
    let (u, v) = ((t * x - side * y).normalize(), t * y + side * x);
    let (carrier, s) = match kind {
        1 => {
            let c = at - u * (p * cos) - v * (q * sin);
            (Curve3::Circle(geom::Circle::new(geom::Frame::new(c, n, u), Size::fixture(p))), s)
        }
        2 => {
            let c = at - u * (p * cos) - v * (q * sin);
            let f = geom::Frame::new(c, n, u);
            (Curve3::Ellipse(geom::Ellipse::new(f, Size::fixture(p), Size::fixture(q))), s)
        }
        _ => {
            let f = geom::Frame::new(at, n, u);
            let e = geom::Ellipse::anchored_at(f, (Size::fixture(p), Size::fixture(q)), (cos, sin));
            (Curve3::Ellipse(e), 0.0)
        }
    };
    if r.below(12) == 0 {
        let from = s - r.range(0.0, TAU);
        return (carrier, (from, from + TAU), r.below(2) == 0);
    }
    let turn = TAU * (r.below(3) as f64 - 1.0);
    let mut reach = || match r.below(6) {
        0 => 0.0,
        1 => r.log_uniform(1e-12, 1e-3),
        2 => r.range(2.0, 3.14159),
        3 => (1e-3 * TAU).min(30.0 / size),
        _ => r.log_uniform(1e-3, 3.0),
    };
    let (lo, hi) = (reach(), reach());
    let hi = hi.max(1e-13).min(TAU - lo - 1e-9);
    (carrier, (s - lo + turn, s + hi + turn), true)
}

/// Case `i`: the pair, and its class.
pub(super) fn case(seed: u64, i: u64, band: Band) -> (Side, Side, String) {
    let mut r = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (i + 1).wrapping_mul(0xbf58_476d_1ce4_e5b9));
    let r = &mut r;
    for _ in 0..3 { r.next_u64(); }
    let kinds = [(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2), (0, 3), (1, 3), (2, 3), (3, 3)][r.below(10)];
    let c = [0.0, 5.0, 900.0][r.below(3)];
    let at = Point3::new(r.range(-1.0, 1.0) * c, r.range(-1.0, 1.0) * c, r.range(-1.0, 1.0) * c);
    let axes = r.below(3) == 0;
    let (t, n) = if axes {
        (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0))
    } else {
        let t = unit(r);
        (t, t.cross(unit(r)).normalize())
    };
    let side = n.cross(t);
    let sz = |r: &mut Rng| match r.below(6) {
        0 => r.log_uniform(1e-6, 1e-2),
        1 => r.log_uniform(1e2, 1e6),
        2 => 1.0,
        _ => r.log_uniform(1e-2, 1e2),
    };
    let (sa, mut sb) = (sz(r), sz(r));
    if r.below(5) == 0 { sb = sa * (1.0 + tiny(r) * 1e-3) }
    let shape = r.below(5);
    let sgn = if r.below(2) == 0 { 1.0 } else { -1.0 };
    let (t2, n2) = match shape {
        0 => (unit(r), unit(r)),
        1 => (t * sgn, n * if r.below(2) == 0 { 1.0 } else { -1.0 }),
        2 => (t * sgn + side * tiny(r), n),
        3 => (t * sgn + side * tiny(r) + n * tiny(r), n + side * tiny(r) + t * tiny(r)),
        _ => (t * sgn, unit(r)),
    };
    let (z, e) = (band.zero(), band.escalate());
    let gap = r.below(5);
    let d = match gap {
        0 => 0.0,
        1 => r.range(0.0, 1.0) * z,
        2 => r.range(z, e),
        3 => r.range(0.97, 1.0) * e,
        _ => r.range(1.0, 5.0) * e,
    };
    let off = match r.below(3) {
        0 => side,
        1 => n,
        _ => unit(r),
    };
    // The near place on both spans, or slid off one or both.
    let mut a = through(r, kinds.0, at, t, n, sa);
    let mut b = through(r, kinds.1, at + off * d, t2, n2, sb);
    let slid = r.below(3);
    if slid > 0 {
        let mut slide = |s: &mut Side| {
            let len = s.1.1 - s.1.0;
            let by = len * r.range(0.0, 1.0) + r.log_uniform(1e-9, 1.0);
            let by = if r.below(2) == 0 { by } else { -by };
            s.1 = (s.1.0 + by, s.1.1 + by);
        };
        slide(&mut a);
        if slid == 2 { slide(&mut b); }
    }
    let class = format!("k{}{} shape{shape} gap{gap} slid{slid}", kinds.0, kinds.1);
    (a, b, class)
}

pub(super) fn up(s: &Side) -> (Curve3<Interval>, (Interval, Interval)) {
    let i = <Interval as Real>::from_f64;
    (s.0.fixture_at(Stated(i)), (i(s.1.0), i(s.1.1)))
}

pub(super) fn span<'a, T: StoresFoot>(c: &'a Curve3<T>, w: (T, T), ended: bool) -> Span<'a, T> {
    let s = Span::new(c, w);
    if ended { s } else { s.endless() }
}

fn answer<T: StoresFoot>(a: &Span<'_, T>, b: &Span<'_, T>, band: Band) -> String {
    let br = Bracket::open();
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| meet(a, b, band)));
    let rec = br.finish();
    let short = match got {
        Err(_) => "PANIC".to_owned(),
        Ok(Ok(m)) => {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            format!("{m:?}").hash(&mut h);
            format!("ok:{}:{}:{:x}", m.points.len(), u8::from(m.shared.is_some()), h.finish())
        }
        Ok(Err(r)) => match r.fault {
            MeetFault::Escalated(i) | MeetFault::Touch(i) => format!("err:{}", i.predicate.unwrap_or("?")),
            other => format!("err:{}", format!("{other:?}").replace(' ', "").chars().take(60).collect::<String>()),
        },
    };
    let names: Vec<String> = rec.verdicts.iter().map(|v| format!("{}{:?}", v.predicate, v.sign))
        .chain(rec.escalations.iter().map(|e| format!("!{}", e.predicate()))).collect();
    let clear = names.iter().filter(|n| n.contains("span_clear")).count();
    format!("{short} clear{clear} [{}]", names.join(","))
}

#[test]
fn review_k7_dump() {
    let (eps, k) = (envf("K7_EPS", 1e-9), envf("K7_K", 10.0));
    let band = Band::new(eps, k * eps).unwrap();
    let (seed, n) = (envf("K7_SEED", 1.0) as u64, envf("K7_N", 200.0) as u64);
    let Ok(path) = std::env::var("K7_OUT") else { return };
    std::panic::set_hook(Box::new(|_| {}));
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let from = envf("K7_FROM", 0.0) as u64;
    for i in from..from + n {
        let (a, b, class) = case(seed, i, band);
        write!(out, "{i}|{class}|").unwrap();
        out.flush().unwrap();
        let (ai, bi) = (up(&a), up(&b));
        let (fa, fb) = (span(&a.0, a.1, a.2), span(&b.0, b.1, b.2));
        let (ia, ib) = (span(&ai.0, ai.1, a.2), span(&bi.0, bi.1, b.2));
        writeln!(out, "{}|{}|{}|{}", answer(&fa, &fb, band), answer(&fb, &fa, band),
            answer(&ia, &ib, band), answer(&ib, &ia, band)).unwrap();
    }
}

/// A rigorous upper bound on the spans' distance: the least found at `f64`,
/// read at `Interval`.
pub(super) fn upper(a: &Side, b: &Side) -> f64 {
    let (ea, eb) = (|t: f64| a.0.eval(t), |t: f64| b.0.eval(t));
    let mut best = (f64::INFINITY, a.1.0, b.1.0);
    let n = 48;
    let grid = |w: (f64, f64), k: i32| w.0 + (w.1 - w.0) * f64::from(k) / f64::from(n);
    let pb: Vec<_> = (0..=n).map(|j| (grid(b.1, j), eb(grid(b.1, j)))).collect();
    let mut starts = Vec::new();
    for i in 0..=n {
        let s = grid(a.1, i);
        let p = ea(s);
        for &(t, q) in &pb { starts.push(((p - q).norm(), s, t)); }
    }
    starts.sort_by(|x, y| x.0.total_cmp(&y.0));
    for &(d, s, t) in starts.iter().step_by(1).take(6).chain(starts.iter().skip(6).step_by(200).take(6)) {
        let (mut d, mut s, mut t) = (d, s, t);
        let (mut hs, mut ht) = ((a.1.1 - a.1.0) / 48.0, (b.1.1 - b.1.0) / 48.0);
        for _ in 0..400 {
            let mut moved = false;
            // Joint Gauss-Newton step, then coordinate probes.
            let (p, q) = (ea(s), eb(t));
            let hh = 1e-6;
            let (da, db) = ((ea(s + hh) - ea(s - hh)) * (0.5 / hh), (eb(t + hh) - eb(t - hh)) * (0.5 / hh));
            let w = p - q;
            let (aa, bb, ab) = (da.dot(da), db.dot(db), da.dot(db));
            let det = aa * bb - ab * ab;
            let (g1, g2) = (da.dot(w), db.dot(w));
            for (s1, t1) in [
                (s - (g1 * bb - ab * g2) / det, t - (ab * g1 - aa * g2) / det),
                (s + hs, t), (s - hs, t), (s, t + ht), (s, t - ht),
                (s - g1 / aa, t), (s, t + g2 / bb),
            ] {
                if s1.is_nan() || t1.is_nan() { continue }
                let (s1, t1) = (s1.clamp(a.1.0, a.1.1), t1.clamp(b.1.0, b.1.1));
                let d1 = (ea(s1) - eb(t1)).norm();
                if d1 < d { (d, s, t, moved) = (d1, s1, t1, true); }
            }
            if !moved { hs *= 0.5; ht *= 0.5; if hs < 1e-17 { break } }
        }
        if d < best.0 { best = (d, s, t); }
    }
    let i = <Interval as Real>::from_f64;
    let (ai, bi) = (up(a), up(b));
    (ai.0.eval(i(best.1)) - bi.0.eval(i(best.2))).norm().hi()
}

/// Two arcs that share an end, on carriers in the gap at a place that
/// neither holds: the stage is not read once an end has met.
#[test]
fn review_k7_shared_end() {
    let (p, q) = (2.0_f64, 1.0_f64);
    for eps in [1e-6, 1e-9] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for g in [0.0, 5.5 * eps] {
        let e = |t: f64| (p * t.cos(), q * t.sin());
        for (touch, end) in [(0.5_f64, 2.5_f64), (0.3, 2.0), (1.2, 3.0), (1.4, 2.6)] {
            let (x, y) = e(touch);
            let (nx, ny) = (-x / (p * p), -y / (q * q));
            let l = nx.hypot(ny);
            let (nx, ny) = (nx / l, ny / l);
            let (px, py) = e(end);
            // |E(touch) + n(r+g) - P| = r
            let (dx, dy) = (x + nx * g - px, y + ny * g - py);
            let r = -(dx * dx + dy * dy) / (2.0 * (dx * nx + dy * ny));
            let (cx, cy) = (x + nx * (r + g), y + ny * (r + g));
            let at = (py - cy).atan2(px - cx);
            let ell = super::meet_rows::ellipse([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], p, q);
            let cir = super::meet_rows::circle([cx, cy, 0.0], [0.0, 0.0, 1.0], r);
            let u = cir.conic().unwrap().point_at(0.0);
            let turn = (u.y - cy).atan2(u.x - cx);
            for (da, db) in [(0.3, 0.3), (0.3, -0.3), (-0.3, 0.3)] {
                let a: Side = (ell.clone(), if da > 0.0 { (end, end + da) } else { (end + da, end) }, true);
                let s = at - turn;
                let b: Side = (cir.clone(), if db > 0.0 { (s, s + db) } else { (s + db, s) }, true);
                println!("SHARED eps {eps:e} g {g:e} touch {touch} end {end} r {r:.3} {da} {db}: {}",
                    answer(&span(&a.0, a.1, true), &span(&b.0, b.1, true), band));
            }
        }}
    }
}
