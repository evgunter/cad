//! Review probe of the walk's exit "a found meeting answers for its stretch":
//! drawn pairs read in both orders, printed one line a reading so two trees
//! compare, with a search on distance beside. Not for merging.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    dead_code
)]

use std::io::Write as _;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, UnitVec3, Vec3};
use test_utils::fuzz::Rng;

use geom_brep::curve_pair::{Hit, MeetFault, MeetingKind, Span, SpanEnd, meet};

/// The band's zero, `PROBE_Z` metres (1e-9 where it is not given).
fn z() -> f64 {
    static Z: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *Z.get_or_init(|| {
        std::env::var("PROBE_Z")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1e-9)
    })
}
fn band() -> Band {
    Band::new(z(), 10.0 * z()).unwrap()
}
type Drawn = (Curve3<f64>, (f64, f64));

fn nurbs(knots: Vec<f64>, d: usize, net: Vec<Point3<f64>>, w: Vec<f64>) -> Curve3<f64> {
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(KnotVector::clamped(knots, d).unwrap(), net, w).unwrap(),
    ))
}
fn bezier(net: Vec<Point3<f64>>, w: Vec<f64>) -> Curve3<f64> {
    let d = net.len() - 1;
    let mut k = vec![0.0; d + 1];
    k.extend(vec![1.0; d + 1]);
    nurbs(k, d, net, w)
}
fn dir(r: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        if v.norm() > 0.2 {
            return v.normalize();
        }
    }
}
fn sq(u: Vec3<f64>, r: &mut Rng) -> Vec3<f64> {
    u.cross(dir(r)).normalize()
}
fn turned(r: &mut Rng, u: Vec3<f64>, a: f64) -> Vec3<f64> {
    let s = sq(u, r);
    (u * a.cos() + s * a.sin()).normalize()
}
fn angle(r: &mut Rng) -> f64 {
    let a = r.log_uniform(1e-5, 1.5);
    if r.below(4) == 0 {
        core::f64::consts::PI - a
    } else {
        a
    }
}
/// A bent, uneven or rational spline whose point at a drawn interior or end
/// parameter is known: the curve, its interval, and that parameter.
fn bent(r: &mut Rng) -> (Drawn, f64) {
    let size = r.log_uniform(0.01, 1.0);
    let c = match r.below(6) {
        0 => {
            // Uneven parameters: control points crowded at one side.
            let u = dir(r);
            let x = Point3::origin();
            let s = sq(u, r);
            let k = r.log_uniform(1e-3, 0.3);
            bezier(
                vec![
                    x,
                    x + u * (size * k),
                    x + u * size + s * (size * r.range(-0.4, 0.4)),
                    x + u * (2.0 * size),
                ],
                vec![1.0; 4],
            )
        }
        1 => {
            // Rational.
            let net = (0..4)
                .map(|k| Point3::origin() + dir(r) * size + Vec3::new(size * k as f64, 0.0, 0.0))
                .collect();
            bezier(net, (0..4).map(|_| r.log_uniform(0.1, 10.0)).collect())
        }
        2 => {
            // A kink at 0.5: degree 2, a knot of full multiplicity.
            let net = (0..5)
                .map(|k| {
                    Point3::origin() + dir(r) * (size * 0.6) + Vec3::new(size * k as f64, 0.0, 0.0)
                })
                .collect();
            nurbs(
                vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
                2,
                net,
                vec![1.0; 5],
            )
        }
        3 => {
            // Multi-span cubic.
            let n = 5 + r.below(3);
            let mut kn = vec![0.0; 4];
            let mut at = 0.0;
            for _ in 0..n - 4 {
                at += r.range(0.02, 1.0);
                kn.push(at);
            }
            let last = at + r.range(0.02, 1.0);
            kn.extend([last; 4]);
            let kn = kn.into_iter().map(|k| k / last).collect();
            let net = (0..n)
                .map(|k| {
                    Point3::origin() + dir(r) * (size * 0.5) + Vec3::new(size * k as f64, 0.0, 0.0)
                })
                .collect();
            nurbs(kn, 3, net, vec![1.0; n])
        }
        4 => {
            let u = dir(r);
            bezier(
                vec![
                    Point3::origin(),
                    Point3::origin() + u * (size * r.range(0.2, 0.8)),
                    Point3::origin() + u * size,
                ],
                vec![1.0; 3],
            )
        }
        _ => {
            let net = (0..3)
                .map(|k| {
                    Point3::origin() + dir(r) * (size * 0.4) + Vec3::new(size * k as f64, 0.0, 0.0)
                })
                .collect();
            bezier(net, vec![1.0; 3])
        }
    };
    let s = match r.below(6) {
        0 => 0.0,
        1 => 1.0,
        2 => 0.5,
        3 => 0.5 + r.log_uniform(1e-9, 1e-3) * if r.below(2) == 0 { 1.0 } else { -1.0 },
        _ => r.range(0.0, 1.0),
    };
    let (lo, hi) = match r.below(4) {
        0 => (0.0, (s + r.range(0.0, 1.0)).clamp(0.05, 1.0)),
        1 => ((s - r.range(0.0, 1.0)).clamp(0.0, 0.95), 1.0),
        _ => (0.0, 1.0),
    };
    ((c, (lo, hi)), s.clamp(lo, hi))
}
/// Another curve through `q` along `v`: at its end, or inside, or on past it.
fn through(r: &mut Rng, q: Point3<f64>, v: Vec3<f64>) -> Drawn {
    let on = r.log_uniform(0.01, 1.0);
    let back = match r.below(4) {
        0 => 0.0,
        1 => r.log_uniform(1e-10, 1e-3),
        _ => r.log_uniform(0.01, 1.0),
    };
    match r.below(3) {
        0 => (
            Curve3::line(q - v * back, UnitVec3::squared(v)),
            (0.0, back + on),
        ),
        1 => {
            // A quadratic whose point at `t` is `q`, bent.
            let l = back + on;
            let t = back / l;
            let bow = sq(v, r) * (l * r.log_uniform(1e-6, 0.5));
            let b1 = 2.0 * t * (1.0 - t);
            let shift = q - bow * b1;
            // v leans by the bow; the angle is drawn wide enough not to mind.
            let p0 = shift - v * (l * t);
            let p2 = shift + v * (l * (1.0 - t));
            let p1 =
                Point3::origin() + ((p0 - Point3::origin()) + (p2 - Point3::origin())) * 0.5 + bow;
            (bezier(vec![p0, p1, p2], vec![1.0; 3]), (0.0, 1.0))
        }
        _ => {
            let rad = r.log_uniform(0.01, 1.0);
            let n = sq(v, r);
            let axis = n.cross(v).normalize();
            // Centre `q + n·rad`; at angle θ0 about, the point is q.
            let c = q + n * rad;
            let circle = Curve3::circle(c, axis, geom_core::Size::fixture(rad), n * -1.0);
            let tau = core::f64::consts::TAU;
            let (lo, hi) = match r.below(4) {
                0 => (0.0, tau),
                1 => (-(back / rad).min(3.0), (on / rad).min(3.0)),
                2 => (r.range(-3.0, -0.1), r.range(0.1, 3.0)),
                _ => (tau - (back / rad).min(3.0), tau + (on / rad).min(3.0)),
            };
            (circle, (lo, hi))
        }
    }
}
const FAMILIES: usize = 7;
fn draw(r: &mut Rng, family: usize) -> [Drawn; 2] {
    match family {
        // A curve through a point of another, off it by up to a zero.
        0 | 1 => {
            let (a, s) = bent(r);
            let (p, d) = a.0.ders1(s);
            let v = {
                let x = angle(r);
                turned(r, d.normalize(), x)
            };
            let off = if r.below(2) == 0 {
                0.0
            } else {
                z() * r.range(0.0, 1.5)
            };
            let q = p + dir(r) * off;
            let b = through(r, q, v);
            [a, b]
        }
        // Two crossings `gap` apart: a parabola through the line twice.
        2 => {
            let gap = r.log_uniform(3e-9, 5e-3);
            let h = gap * r.log_uniform(1e-4, 3.0);
            let u = dir(r);
            let s = sq(u, r);
            let x = Point3::origin() + dir(r);
            // y = 4h·w(1−w) , w from −m to 1+n; as a quadratic Bézier.
            let (m, n) = (r.log_uniform(1e-3, 20.0), r.log_uniform(1e-3, 20.0));
            let y = |w: f64| 4.0 * h * w * (1.0 - w);
            let (w0, w2) = (-m * f64::from(u8::from(r.below(3) > 0)), 1.0 + n);
            let slope = 4.0 * h * (1.0 - 2.0 * w0);
            let w1 = 0.5 * (w0 + w2);
            let at = |w: f64, y: f64| x + u * (gap * w) + s * y;
            let b = bezier(
                vec![
                    at(w0, y(w0)),
                    at(w1, y(w0) + slope * (w1 - w0)),
                    at(w2, y(w2)),
                ],
                vec![1.0; 3],
            );
            let start = match r.below(3) {
                0 => 0.0,
                1 => gap * m,
                _ => 0.3,
            };
            [
                (
                    Curve3::line(x - u * start, UnitVec3::squared(u)),
                    (0.0, start + gap * w2 + 0.2),
                ),
                (b, (0.0, 1.0)),
            ]
        }
        // A kink whose two legs both cross a line just past the apex.
        3 => {
            let depth = r.log_uniform(1e-9, 1e-3);
            let u = dir(r);
            let s = sq(u, r);
            let x = Point3::origin();
            let (la, lb) = (r.log_uniform(0.05, 0.5), r.log_uniform(0.05, 0.5));
            let (aa, ab) = (r.log_uniform(1e-4, 1.4), r.log_uniform(1e-4, 1.4));
            let p = x - u * (la * aa.cos()) + s * (la * aa.sin() - depth);
            let q = x + u * (lb * ab.cos()) + s * (lb * ab.sin() - depth);
            let apex = x - s * depth;
            let m = |a: Point3<f64>, b: Point3<f64>| a + (b - a) * 0.5;
            let bow = s * (r.log_uniform(1e-6, 0.05));
            let v = nurbs(
                vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
                2,
                vec![p, m(p, apex) + bow, apex, m(apex, q) + bow, q],
                vec![1.0; 5],
            );
            let start = [0.0, 0.3, depth, 1e-3][r.below(4)];
            [
                (
                    Curve3::line(x - u * start, UnitVec3::squared(u)),
                    (0.0, start + 0.3),
                ),
                (v, (0.0, 1.0)),
            ]
        }
        // A curve back to its own start, or past it, against one from there.
        4 => {
            let x = Point3::origin();
            let size = r.log_uniform(1e-3, 1.0);
            let off = [0.0, 5e-10, 3e-9, 2e-8, 1e-6, 1e-3][r.below(6)];
            let (p, q) = (x + dir(r) * size, x + dir(r) * size);
            let loops = bezier(
                vec![x, p, q, x + dir(r) * off],
                vec![1.0, r.log_uniform(0.3, 3.0), 1.0, 1.0],
            );
            let v = {
                let a = angle(r);
                turned(r, (p - x).normalize(), a)
            };
            let b = through(r, x, v);
            [(loops, (0.0, 1.0)), b]
        }
        // A spiric or a periodic cubic, spans over the seam.
        5 => {
            let c = if r.below(2) == 0 {
                Curve3::Spiric {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
                    offset: r.range(0.0, 1.5),
                }
            } else {
                let points: Vec<Point3<f64>> = (0..9)
                    .map(|i| {
                        let a = core::f64::consts::TAU * f64::from(i) / 9.0;
                        Point3::new(2.0 * a.cos(), a.sin(), 0.3 * (2.0 * a).cos())
                    })
                    .collect();
                Curve3::Periodic(Arc::new(
                    geom::PeriodicNurbs3::interpolate(&points).unwrap(),
                ))
            };
            let turn = c.period().map_or(1.0, |_| match &c {
                Curve3::Periodic(p) => {
                    let (a, b) = p.base_span();
                    b - a
                }
                _ => core::f64::consts::TAU,
            });
            let lo = turn * r.range(-0.5, 1.0);
            let long = turn * [1.0, 0.3, 0.05, 0.9][r.below(4)];
            let s = match r.below(4) {
                0 => lo,
                1 => lo + long,
                _ => lo + long * r.range(0.0, 1.0),
            };
            let (p, d) = c.ders1(s);
            let v = {
                let a = angle(r);
                turned(r, d.normalize(), a)
            };
            let b = through(r, p, v);
            [(c, (lo, lo + long)), b]
        }
        // A shallow crossing beside the middle of a span: the witness.
        _ => {
            let a = r.log_uniform(1e-6, 1e-1);
            let u = dir(r);
            let s = sq(u, r);
            let off = z() * r.range(0.0, 1.0);
            let half = r.log_uniform(0.05, 0.5);
            let m = Point3::origin();
            let line = (
                Curve3::line(m - u * half, UnitVec3::squared(u)),
                (0.0, 2.0 * half),
            );
            let v = u * a.cos() + s * a.sin();
            let x = m + s * off;
            let bow = s * (r.log_uniform(1e-9, 1e-2) * a);
            let (k, l) = (r.range(0.1, 0.4), r.range(0.1, 0.4));
            let (p0, p2) = (x - v * k, x + v * l);
            let t = k / (k + l);
            let p1 = p0 + (p2 - p0) * 0.5 + bow;
            let b = bezier(vec![p0, p1, p2], vec![1.0; 3]);
            let _ = t;
            [line, (b, (0.0, 1.0))]
        }
    }
}

fn golden((mut lo, mut hi): (f64, f64), f: impl Fn(f64) -> f64) -> (f64, f64) {
    let g = 0.618_033_988_749_895;
    for _ in 0..60 {
        let (x, y) = (hi - g * (hi - lo), lo + g * (hi - lo));
        if f(x) < f(y) { hi = y } else { lo = x }
    }
    let t = 0.5 * (lo + hi);
    [lo, t, hi]
        .into_iter()
        .map(|t| (t, f(t)))
        .fold((t, f64::INFINITY), |m, n| if n.1 < m.1 { n } else { m })
}
/// The closest pair from `(s, t)` by Gauss–Newton held to the spans.
fn closest(a: &Drawn, b: &Drawn, (mut s, mut t): (f64, f64)) -> (f64, f64, f64) {
    let gap = |s: f64, t: f64| (a.0.eval(s) - b.0.eval(t)).norm();
    let mut best = (s, t, gap(s, t));
    for _ in 0..30 {
        let ((p, da), (q, db)) = (a.0.ders1(s), b.0.ders1(t));
        let w = q - p;
        let (aa, ab, bb) = (da.dot(da), da.dot(db), db.dot(db));
        let det = aa * bb - ab * ab;
        let (wa, wb) = (w.dot(da), w.dot(db));
        let (ds, dt) = ((wa * bb - wb * ab) / det, (wa * ab - wb * aa) / det);
        if !ds.is_finite() || !dt.is_finite() {
            break;
        }
        let mut k = 1.0;
        let mut moved = false;
        for _ in 0..20 {
            let (s1, t1) = (
                (s + k * ds).clamp(a.1.0, a.1.1),
                (t + k * dt).clamp(b.1.0, b.1.1),
            );
            if gap(s1, t1) < best.2 {
                (s, t) = (s1, t1);
                best = (s, t, gap(s, t));
                moved = true;
                break;
            }
            k *= 0.5;
        }
        if !moved {
            break;
        }
    }
    // One side at a time, for a pair held at an end.
    for _ in 0..3 {
        let wide = |d: &Drawn| (d.1.1 - d.1.0) * 1e-3;
        let (s0, w) = (best.0, wide(a));
        let (s1, g) = golden(((s0 - w).max(a.1.0), (s0 + w).min(a.1.1)), |s| {
            gap(s, best.1)
        });
        if g < best.2 {
            best = (s1, best.1, g)
        }
        let (t0, w) = (best.1, wide(b));
        let (t1, g) = golden(((t0 - w).max(b.1.0), (t0 + w).min(b.1.1)), |t| {
            gap(best.0, t)
        });
        if g < best.2 {
            best = (best.0, t1, g)
        }
    }
    best
}
/// Places the spans certainly meet: seeds from a grid's valleys.
fn places(a: &Drawn, b: &Drawn) -> Vec<(f64, f64, f64)> {
    const N: usize = 160;
    let at = |d: &Drawn, k: usize| d.1.0 + (d.1.1 - d.1.0) * k as f64 / N as f64;
    let (pa, pb): (Vec<_>, Vec<_>) = (
        (0..=N).map(|k| a.0.eval(at(a, k))).collect(),
        (0..=N).map(|k| b.0.eval(at(b, k))).collect(),
    );
    let mut out: Vec<(f64, f64, f64)> = Vec::new();
    let d = |i: usize, j: usize| (pa[i] - pb[j]).norm();
    for i in 0..=N {
        for j in 0..=N {
            let g = d(i, j);
            let low = (i.saturating_sub(1)..=(i + 1).min(N))
                .all(|k| (j.saturating_sub(1)..=(j + 1).min(N)).all(|l| d(k, l) >= g));
            if !low {
                continue;
            }
            for (ds, dt) in [
                (0.0, 0.0),
                (0.5, 0.5),
                (-0.5, -0.5),
                (0.5, -0.5),
                (-0.5, 0.5),
            ] {
                let sa = (at(a, i) + ds * (a.1.1 - a.1.0) / N as f64).clamp(a.1.0, a.1.1);
                let sb = (at(b, j) + dt * (b.1.1 - b.1.0) / N as f64).clamp(b.1.0, b.1.1);
                let m = closest(a, b, (sa, sb));
                if m.2 <= 0.5 * z() {
                    out.push(m)
                }
            }
        }
    }
    out
}
/// The gap from `a(s)` to `b` between `t0` and `t1`, a little past both.
fn near(a: &Drawn, b: &Drawn, s: f64, (t0, t1): (f64, f64)) -> f64 {
    let p = a.0.eval(s);
    let (lo, hi) = (t0.min(t1), t0.max(t1));
    let past = (hi - lo) * 0.5 + 1e-9 * (b.1.1 - b.1.0);
    golden(((lo - past).max(b.1.0), (hi + past).min(b.1.1)), |t| {
        (b.0.eval(t) - p).norm()
    })
    .1
}
/// What is wrong with a list, and how far the farthest place that a
/// crossing inside both spans answers for lies from its point.
fn check(a: &Drawn, b: &Drawn, listed: &[(f64, f64, &'static str)]) -> (Option<String>, f64) {
    let mut far = 0.0f64;
    for (s0, t0, g) in places(a, b) {
        let p = a.0.eval(s0);
        let joined = |&(s, t, _): &(f64, f64, &str)| {
            (p - a.0.eval(s)).norm() <= 10.0 * z()
                || (0..=60)
                    .all(|k| near(a, b, s0 + (s - s0) * f64::from(k) / 60.0, (t0, t)) <= 10.1 * z())
        };
        let Some(m) = listed.iter().filter(|m| joined(m)).min_by(|m, n| {
            (p - a.0.eval(m.0))
                .norm()
                .total_cmp(&(p - a.0.eval(n.0)).norm())
        }) else {
            return (
                Some(format!("LOST a place at {s0:?} {t0:?} gap {g:e}")),
                far,
            );
        };
        if m.2 == "Crossing" && g <= 0.01 * z() {
            far = far.max((p - a.0.eval(m.0)).norm())
        }
    }
    (None, far)
}
fn kind(k: &MeetingKind<f64>) -> &'static str {
    match k {
        MeetingKind::Crossing => "Crossing",
        MeetingKind::Touch { .. } => "Touch",
        MeetingKind::AtEnd => "AtEnd",
        MeetingKind::Along => "Along",
        MeetingKind::Undecided => "Undecided",
    }
}
fn var(k: &str, d: u64) -> u64 {
    std::env::var(k)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(d)
}

fn probe_draws() {
    let (from, to) = (var("PROBE_FROM", 0), var("PROBE_TO", 50));
    let mut out = std::io::BufWriter::new(
        std::fs::File::create(std::env::var("PROBE_OUT").unwrap()).unwrap(),
    );
    let checked = var("PROBE_CHECK", 1) == 1;
    let mut spent = [0.0f64; FAMILIES];
    for n in from..to {
        for family in 0..FAMILIES {
            let mut r = Rng::from_seed(
                (n + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ ((family as u64 + 1) << 40),
            );
            let [a, b] = draw(&mut r, family);
            let mut seen: Vec<Vec<Point3<f64>>> = Vec::new();
            for turned in [false, true] {
                let (sa, sb) = (Span::new(&a.0, a.1), Span::new(&b.0, b.1));
                let clock = std::time::Instant::now();
                let got = if turned {
                    meet(&sb, &sa, band())
                } else {
                    meet(&sa, &sb, band())
                };
                spent[family] += clock.elapsed().as_secs_f64();
                match got {
                    Ok(m) => {
                        let (x, y) = if turned { (&sb, &sa) } else { (&sa, &sb) };
                        let at: Vec<_> = m
                            .points
                            .iter()
                            .map(|m| (x.at(m.on_a), y.at(m.on_b), kind(&m.kind)))
                            .map(|(s, t, k)| if turned { (t, s, k) } else { (s, t, k) })
                            .collect();
                        let ends: Vec<_> = m
                            .points
                            .iter()
                            .map(|m| {
                                [m.on_a, m.on_b].map(|h| match h {
                                    Hit::End(SpanEnd::Start) => 'S',
                                    Hit::End(SpanEnd::Stop) => 'E',
                                    Hit::On { .. } => 'o',
                                })
                            })
                            .collect();
                        let (wrong, far) = if checked && m.shared.is_none() {
                            check(&a, &b, &at)
                        } else {
                            (None, 0.0)
                        };
                        seen.push(m.points.iter().map(|m| m.point).collect());
                        writeln!(out, "{family} {n} {turned} OK shared={} n={} {at:?} {ends:?} far={far:e} wrong={wrong:?}", m.shared.is_some(), at.len()).unwrap();
                    }
                    Err(e) => {
                        let why = match e.fault {
                            MeetFault::Escalated(d) => format!("Escalated {:?}", d.predicate),
                            other => format!("{:?}", other).chars().take(70).collect(),
                        };
                        writeln!(out, "{family} {n} {turned} ERR {why}").unwrap();
                    }
                }
            }
            if let [p, q] = &seen[..] {
                if p.len() == q.len() {
                    let apart = p
                        .iter()
                        .map(|x| {
                            q.iter()
                                .map(|y| (*x - *y).norm())
                                .fold(f64::INFINITY, f64::min)
                        })
                        .fold(0.0, f64::max);
                    if apart > 10.0 * z() {
                        writeln!(out, "{family} {n} ORDERS apart={apart:e}").unwrap()
                    }
                } else {
                    writeln!(out, "{family} {n} ORDERS counts {} {}", p.len(), q.len()).unwrap();
                }
            }
        }
    }
    writeln!(out, "TIME {spent:?}").unwrap();
}

/// A shallow crossing whose middle witness lies off it: what is handed out,
/// in both orders.
fn probe_witness() {
    for a in [1e-2f64, 1e-3, 1e-4, 1e-5, 1e-6] {
        for off in [0.05, 0.5, 0.9] {
            // The line's middle `off` zeros under the straight quadratic,
            // which crosses it `off·z/a` metres away.
            let line = Curve3::line(
                Point3::new(-0.3, 0.0, 0.0),
                UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)),
            );
            let root = off * z() / a;
            let p = |x: f64| Point3::new(x, a * (x - root), 0.0);
            let b = bezier(vec![p(-0.2), p(0.02), p(0.31)], vec![1.0; 3]);
            let (sa, sb) = (Span::new(&line, (0.0, 0.6)), Span::new(&b, (0.0, 1.0)));
            for (label, got) in [
                ("ab", meet(&sa, &sb, band())),
                ("ba", meet(&sb, &sa, band())),
            ] {
                let said = match got {
                    Ok(m) => m
                        .points
                        .iter()
                        .map(|m| {
                            format!(
                                "{} x={:e} from the root {:e} m",
                                kind(&m.kind),
                                m.point.x,
                                m.point.x - root
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("; "),
                    Err(e) => format!("ERR {:?}", e.fault).chars().take(120).collect(),
                };
                println!("sine {a:e}, middle {off}z off, root {root:e} m along, {label}: {said}");
            }
        }
    }
}

/// One crossing of one pair of carriers, the first span's stop moved: every
/// answer names the one crossing, and how far apart they name it.
fn probe_two_readings() {
    for (a, off) in [(1e-2f64, 0.9), (3e-3, 0.9), (1e-3, 0.9), (1e-3, 0.5)] {
        let line = Curve3::line(
            Point3::new(-0.3, 0.0, 0.0),
            UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)),
        );
        let root = off * z() / a;
        let p = |x: f64| Point3::new(x, a * (x - root), 0.0);
        let b = bezier(vec![p(-0.2), p(0.02), p(0.31)], vec![1.0; 3]);
        let sb = Span::new(&b, (0.0, 1.0));
        let mut at = Vec::new();
        for stop in [0.6, 0.5, 0.7] {
            match meet(&Span::new(&line, (0.0, stop)), &sb, band()) {
                Ok(m) => at.extend(m.points.iter().map(|m| (stop, m.point.x, kind(&m.kind)))),
                Err(_) => println!("  stop {stop}: refused"),
            }
        }
        println!("sine {a:e}, {off}z: root {root:e}; {at:?}");
    }
}

/// What a reading costs: by outcome over the draws, and on a wiggling spline
/// that crosses a line `n` times.
fn probe_cost() {
    let mut by = std::collections::BTreeMap::<(usize, &str), (usize, f64)>::new();
    for n in 50_000..50_000 + var("PROBE_N", 1500) {
        for family in 0..FAMILIES {
            let mut r = Rng::from_seed(
                (n + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ ((family as u64 + 1) << 40),
            );
            let [a, b] = draw(&mut r, family);
            let (sa, sb) = (Span::new(&a.0, a.1), Span::new(&b.0, b.1));
            let clock = std::time::Instant::now();
            let got = meet(&sa, &sb, band());
            let t = clock.elapsed().as_secs_f64();
            let what = match got {
                Ok(m) if m.points.is_empty() => "ok none",
                Ok(m) if m.points.len() == 1 => "ok one",
                Ok(_) => "ok more",
                Err(e) => match e.fault {
                    MeetFault::Unsettled(_) => "unsettled",
                    _ => "escalated",
                },
            };
            let e = by.entry((family, what)).or_default();
            e.0 += 1;
            e.1 += t;
        }
    }
    for (k, (n, t)) in by {
        println!(
            "{k:?} n={n} mean {:.1} us total {:.2}",
            t / n as f64 * 1e6,
            t
        )
    }
    for n in [4usize, 16, 64, 128] {
        let net: Vec<_> = (0..n + 3)
            .map(|k| Point3::new(0.1 * k as f64, if k % 2 == 0 { 0.05 } else { -0.05 }, 0.0))
            .collect();
        let inner = net.len() - 3;
        let mut kn = vec![0.0; 4];
        kn.extend((1..inner).map(|i| i as f64 / inner as f64));
        kn.extend([1.0; 4]);
        let w = vec![1.0; net.len()];
        let c = nurbs(kn, 3, net, w);
        let l = Curve3::line(
            Point3::new(-0.1, 0.001, 0.0),
            UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)),
        );
        let (sa, sb) = (
            Span::new(&c, (0.0, 1.0)),
            Span::new(&l, (0.0, 0.1 * n as f64 + 0.5)),
        );
        let clock = std::time::Instant::now();
        let mut met = 0;
        for _ in 0..3 {
            met = meet(&sa, &sb, band()).map_or(0, |m| m.points.len());
        }
        println!(
            "{n} spans: {met} meetings, {:.2} ms",
            clock.elapsed().as_secs_f64() / 3.0 * 1e3
        );
    }
}

use geom_core::sym::{ParamSymbol, with_session_retry};
use geom_core::{Interval, Real, Sym, SymBudget, SymRetry, SymRules};

/// A pair of shape `shape` whose one variable is `p`: its answer, as the
/// ends each meeting names, or the refusal; and the verdicts it left.
fn boxed_pair<T: geom::StoresFoot>(
    p: T,
    shape: usize,
    k: [f64; 4],
) -> (Result<Vec<String>, String>, Vec<String>) {
    let f = T::from_f64;
    let kn = |d: usize| {
        let mut v = vec![0.0; d + 1];
        v.extend(vec![1.0; d + 1]);
        geom_core::spline::Knots::from(KnotVector::clamped(v, d).unwrap()).fixture_at(f)
    };
    let pt = |x: T, y: T, z: T| Point3::new(x, y, z);
    let o = T::zero();
    let line = |a: Point3<T>, b: Point3<T>| {
        (
            Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(kn(1), vec![a, b], vec![T::one(); 2]).unwrap(),
            )),
            (o, T::one()),
        )
    };
    let (a, b) = match shape {
        // From one corner, and across again at `p`: `y = k0·x(x − p)`.
        0 => {
            let y = |x: T| f(k[0]) * x * (x - p);
            let end = f(0.4);
            let mid = end * f(0.5);
            let c = vec![
                pt(o, o, o),
                pt(mid, -(f(k[0]) * p * mid), o),
                pt(end, y(end), o),
            ];
            (
                line(pt(o, o, o), pt(f(0.5), o, o)),
                (
                    Curve3::Nurbs(Arc::new(
                        NurbsCurve3::new(kn(2), c, vec![T::one(); 3]).unwrap(),
                    )),
                    (o, T::one()),
                ),
            )
        }
        // A corner whose straight edge is `p` long and ends there.
        1 => {
            let c = vec![
                pt(o, o, o),
                pt(f(0.2), f(0.2 * k[1]), f(k[2] * 0.2)),
                pt(f(0.5), f(0.4 * k[1]), f(k[3] * 0.1)),
            ];
            (
                line(pt(o, -p, f(0.1) * p), pt(o, o, o)),
                (
                    Curve3::Nurbs(Arc::new(
                        NurbsCurve3::new(kn(2), c, vec![T::one(); 3]).unwrap(),
                    )),
                    (o, T::one()),
                ),
            )
        }
        // A crossing `p` past the common neighbourhood of an end: the line
        // starts `p` short of the spline.
        2 => {
            let c = vec![
                pt(f(-0.2 * k[1]), f(-0.2), o),
                pt(o, o, f(0.0)),
                pt(f(0.3 * k[1]), f(0.2), o),
            ];
            (
                line(pt(-p, o, o), pt(f(0.5), o, o)),
                (
                    Curve3::Nurbs(Arc::new(
                        NurbsCurve3::new(kn(2), c, vec![T::one(); 3]).unwrap(),
                    )),
                    (o, T::one()),
                ),
            )
        }
        // A straight spline at slope `k1` whose middle is `p` over the line's.
        _ => {
            let m = f(k[1]);
            let at = |x: f64| pt(f(x), f(x) * m + p, o);
            (
                line(pt(f(-0.3), o, o), pt(f(0.3), o, o)),
                (
                    Curve3::Nurbs(Arc::new(
                        NurbsCurve3::new(
                            kn(2),
                            vec![at(-0.2), at(0.02), at(0.31)],
                            vec![T::one(); 3],
                        )
                        .unwrap(),
                    )),
                    (o, T::one()),
                ),
            )
        }
    };
    let (sa, sb) = (Span::new(&a.0, a.1), Span::new(&b.0, b.1));
    let (got, rec) = geom_core::k_stats::detached(|| meet(&sa, &sb, band()));
    let log = rec
        .recorded()
        .verdicts
        .iter()
        .map(|v| format!("{:?}{:?}", v.predicate, v.sign))
        .collect();
    let h = |h: Hit<T>| match h {
        Hit::End(SpanEnd::Start) => 'S',
        Hit::End(SpanEnd::Stop) => 'E',
        Hit::On { .. } => 'o',
    };
    (
        got.map(|m| {
            m.points
                .iter()
                .map(|m| format!("{}{}", h(m.on_a), h(m.on_b)))
                .collect::<Vec<_>>()
        })
        .map(|mut v| {
            v.sort();
            v
        })
        .map_err(|e| match e.fault {
            MeetFault::Escalated(d) => format!("Esc {:?}", d.predicate),
            o => format!("{o:?}"),
        }),
        log,
    )
}

fn probe_box() {
    let (from, to) = (var("PROBE_FROM", 0), var("PROBE_TO", 40));
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (clock, limit) = (std::time::Instant::now(), var("PROBE_SECS", 50));
    let only = var("PROBE_SHAPE", 9) as usize;
    for n in from..to {
        for shape in (0..4).filter(|s| only == 9 || *s == only) {
            if clock.elapsed().as_secs() > limit {
                continue;
            }
            let mut r = Rng::from_seed(
                (n + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ ((shape as u64 + 11) << 40),
            );
            let k = [
                r.log_uniform(1e-2, 10.0),
                r.log_uniform(1e-3, 2.0),
                r.range(-1.0, 1.0),
                r.range(-1.0, 1.0),
            ];
            let p0 = match shape {
                0 => r.log_uniform(1e-9, 1e-1),
                1 => r.range(0.3, 0.7),
                2 => r.log_uniform(1e-10, 1e-2),
                _ => 1e-9 * r.range(-2.0, 2.0),
            };
            let half = if shape == 1 {
                r.log_uniform(1e-10, 5e-2)
            } else {
                p0.abs() * r.log_uniform(1e-6, 0.95)
            };
            let (lo, hi) = (p0 - half, p0 + half);
            let members: Vec<_> = (0..9)
                .map(|i| {
                    boxed_pair::<f64>((lo + (hi - lo) * i as f64 / 8.0).clamp(lo, hi), shape, k)
                })
                .collect();
            let nominal = boxed_pair::<f64>(p0, shape, k);
            for sym in [false, true]
                .into_iter()
                .filter(|&s| s == (var("PROBE_SYM", 0) == 1))
            {
                let i = Interval::from_bounds(lo, hi);
                let (got, log) = if sym {
                    with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
                        boxed_pair(Sym::param_over(ParamSymbol::new(1), i, lo, hi), shape, k)
                    })
                    .0
                } else {
                    boxed_pair(i, shape, k)
                };
                let label = if sym { "sym" } else { "interval" };
                let what = match &got {
                    Err(_) => "refuses".to_string(),
                    Ok(v) => {
                        let differ = members.iter().find(|m| matches!(&m.0, Ok(w) if w != v));
                        let refuse = members.iter().find(|m| m.0.is_err());
                        if let Some(m) = differ {
                            println!(
                                "DIFFER shape {shape} n {n} {label} k {k:?} p {p0:?} half {half:?}: box {v:?} member {:?}",
                                m.0
                            );
                            "ANSWERS, A MEMBER DIFFERS".into()
                        } else if let Some(m) = refuse {
                            println!(
                                "REFUSED shape {shape} n {n} {label} k {k:?} p {p0:?} half {half:?}: box {v:?} member {:?}",
                                m.0
                            );
                            "answers, a member refuses".into()
                        } else if log == nominal.1 {
                            "answers, record as the nominal's".into()
                        } else {
                            "answers, record differs".to_string()
                        }
                    }
                };
                *tally
                    .entry(format!("shape {shape} {label}: {what}"))
                    .or_default() += 1;
            }
        }
    }
    for (k, v) in tally {
        println!("{k} {v}")
    }
}

/// Two curves named to end at one point that each carrier's own end stands
/// `k` zeros off, one on either side, and that cross further on.
fn probe_named_ends() {
    for slope in [0.3, 0.1, 0.03] {
        for k in [0.9, 1.4, 2.0, 5.0, 9.0] {
            let off = k * z();
            let line = Curve3::line(
                Point3::new(0.0, off, 0.0),
                UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)),
            );
            let p = |x: f64| Point3::new(x, slope * x - off, 0.0);
            let b = bezier(vec![p(0.0), p(0.11), p(0.3)], vec![1.0; 3]);
            let j = Point3::origin();
            let sa = Span::new(&line, (0.0, 0.3)).joined(SpanEnd::Start, j, band());
            let sb = Span::new(&b, (0.0, 1.0)).joined(SpanEnd::Start, j, band());
            let said = match meet(&sa, &sb, band()) {
                Ok(m) => format!(
                    "{:?}",
                    m.points
                        .iter()
                        .map(|m| (sa.at(m.on_a), kind(&m.kind)))
                        .collect::<Vec<_>>()
                ),
                Err(e) => format!("ERR {:?}", e.fault).chars().take(40).collect(),
            };
            println!(
                "slope {slope}, own ends {k}z off: crossing at {:e}: {said}",
                2.0 * off / slope
            );
        }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("witness") => probe_witness(),
        Some("two") => probe_two_readings(),
        Some("named") => probe_named_ends(),
        Some("cost") => probe_cost(),
        Some("box") => probe_box(),
        _ => probe_draws(),
    }
}
