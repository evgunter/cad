//! Review probes (not for merge).
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, clippy::print_stdout)]
use super::meet_rows::{circle, flat_ellipse, line};
use super::{MeetingKind, Span, meet, walk};
use geom::Curve3;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

struct Rng(u64);
impl Rng {
    fn n(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.n()
    }
    fn lg(&mut self, a: f64, b: f64) -> f64 {
        10f64.powf(self.r(a, b))
    }
}
fn spline(pts: Vec<[f64; 2]>, inner: &[f64], w: Vec<f64>) -> Curve3<f64> {
    let mut k = vec![0.0; 4];
    k.extend_from_slice(inner);
    k.extend([1.0; 4]);
    let p = pts.iter().map(|p| Point3::new(p[0], p[1], 0.0)).collect();
    Curve3::Nurbs(Arc::new(geom::NurbsCurve3::new(KnotVector::clamped(k, 3).unwrap(), p, w).unwrap()))
}
/// Truth: signed offset `off(point)`; from s go each way until |off|>e.
fn truth(c: &Curve3<f64>, off: &dyn Fn(Point3<f64>) -> f64, s: f64, e: f64) -> &'static str {
    let mut out = [0.0f64; 2];
    for (i, dir) in [-1.0, 1.0].into_iter().enumerate() {
        let mut h = 1e-9;
        let mut u = s;
        loop {
            u += dir * h;
            if !(0.0..=1.0).contains(&u) {
                break;
            }
            let o = off(c.eval(u));
            if o.abs() > e {
                out[i] = o.signum();
                break;
            }
            h = (h * 1.1).min(1e-3);
        }
    }
    if out[0] * out[1] == 0.0 { "end" } else if out[0] * out[1] < 0.0 { "cross" } else { "touch" }
}

#[test]
fn rp_crosses_direct() {
    let mut g = Rng(0x1234_5678_9abc_def1);
    let mut tab = std::collections::BTreeMap::new();
    let mut bad = 0;
    for _ in 0..4_000 {
        let eps = g.lg(-9.0, -5.0);
        let b = Band::new(eps, 10.0 * eps).unwrap();
        let e = b.escalate();
        let size = g.lg(-3.0, 0.0);
        let bend = g.lg(-4.0, 0.0);
        let inner: Vec<f64> = match (g.n() * 4.0) as u32 {
            0 => vec![],
            1 => vec![0.5],
            2 => vec![0.4, 0.4],
            _ => vec![0.3, 0.3, 0.3],
        };
        let n = 4 + inner.len();
        let warp = g.n() < 0.3;
        let pts: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let x = i as f64 / (n - 1) as f64;
                let x = if warp { x.powi(3) } else { x };
                [size * (x + 0.1 * g.r(-1.0, 1.0)), size * bend * g.r(-1.0, 1.0)]
            })
            .collect();
        let w = if g.n() < 0.3 { (0..n).map(|_| g.r(0.3, 3.0)).collect() } else { vec![1.0; n] };
        let c = spline(pts, &inner, w);
        // A line, either tangent to within the band at a place, or random; or a circle.
        let s0 = g.r(0.02, 0.98);
        let (p, d) = c.ders1(s0);
        let d = d.normalize();
        let tilt = if g.n() < 0.5 { 0.0 } else { g.lg(-6.0, 0.5) };
        let (dx, dy) = (d.x * tilt.cos() - d.y * tilt.sin(), d.x * tilt.sin() + d.y * tilt.cos());
        let shift = g.r(-1.0, 1.0) * e;
        let (nx, ny) = (-dy, dx);
        let o = [p.x + nx * shift, p.y + ny * shift];
        let round = g.n() < 0.4;
        let r = g.lg(-2.0, 1.0);
        let (other, span, off, foot): (_, _, Box<dyn Fn(Point3<f64>) -> f64>, Box<dyn Fn(Point3<f64>) -> f64>) = if round {
            let cc = [o[0] + nx * r, o[1] + ny * r];
            let k = circle([cc[0], cc[1], 0.0], [0.0, 0.0, 1.0], r);
            let k2 = k.clone();
            (
                k,
                (0.0, TAU),
                Box::new(move |q: Point3<f64>| (q.x - cc[0]).hypot(q.y - cc[1]) - r),
                Box::new(move |q: Point3<f64>| k2.param_near(q, 0.0).unwrap()),
            )
        } else {
            (
                line([o[0], o[1], 0.0], [dx, dy, 0.0]),
                (-10.0, 10.0),
                Box::new(move |q: Point3<f64>| (q.x - o[0]) * nx + (q.y - o[1]) * ny),
                Box::new(move |q: Point3<f64>| (q.x - o[0]) * dx + (q.y - o[1]) * dy),
            )
        };
        let (a, bb) = (Span::new(&c, (0.0, 1.0)), Span::new(&other, span));
        // read at places all along the in-band stretch
        for k in 0..12 {
            let s = (s0 + g.r(-1.0, 1.0) * 10f64.powf(-(k as f64) / 2.0)).clamp(0.0, 1.0);
            let q = c.eval(s);
            if off(q).abs() > e {
                continue;
            }
            let t = foot(q) + if round { 0.0 } else { g.r(-1.0, 1.0) * (e * e - off(q).powi(2)).max(0.0).sqrt() };
            let said = walk::crosses(&a, &bb, (s, t), b);
            let tr = truth(&c, &off, s, e);
            *tab.entry((said, tr)).or_insert(0) += 1;
            if said && tr == "touch" {
                bad += 1;
                if bad < 6 {
                    println!("BAD eps {eps:e} size {size} s {s} t {t} inner {inner:?} round {round} r {r} {c:?}");
                }
            }
        }
    }
    println!("RP direct {tab:?} bad {bad}");
}

#[test]
fn rp_slow_or_folded_splines() {
    // Splines whose speed floor is not positive: a U, an S, a loop. Crossed by lines at large angles.
    let b = Band::new(1e-6, 1e-5).unwrap();
    let shapes: Vec<(&str, Curve3<f64>)> = vec![
        ("graph", spline(vec![[0.0, 0.0], [1.0, 0.3], [2.0, -0.3], [3.0, 0.0]], &[], vec![1.0; 4])),
        ("U one span", spline(vec![[0.0, 1.0], [0.0, -1.0], [1.0, -1.0], [1.0, 1.0]], &[], vec![1.0; 4])),
        ("deep U", spline(vec![[0.0, 2.0], [-0.5, -1.0], [1.5, -1.0], [1.0, 2.0]], &[], vec![1.0; 4])),
        ("S 3 spans", spline(vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0], [0.0, 2.0], [2.0, 2.0]], &[1.0 / 3.0, 2.0 / 3.0], vec![1.0; 6])),
        ("closed 5 spans", spline(vec![[1.0, 0.0], [1.0, 0.6], [0.0, 1.2], [-1.2, 0.6], [-1.2, -0.6], [0.0, -1.2], [1.0, -0.6], [1.0, 0.0]], &[0.2, 0.4, 0.6, 0.8], vec![1.0; 8])),
    ];
    for (what, c) in &shapes {
        let floor = geom::carrier_speed::speed_range(c).0.get();
        let mut tab = std::collections::BTreeMap::new();
        let mut g = Rng(99_991);
        for _ in 0..300 {
            let s = g.r(0.05, 0.95);
            let (p, d) = c.ders1(s);
            let d = d.normalize();
            let phi = g.r(0.3, PI - 0.3);
            let dir = [d.x * phi.cos() - d.y * phi.sin(), d.x * phi.sin() + d.y * phi.cos(), 0.0];
            let l = line([p.x - 5.0 * dir[0], p.y - 5.0 * dir[1], 0.0], dir);
            match meet(&Span::new(&l, (0.0, 10.0)), &Span::new(c, (0.0, 1.0)), b) {
                Ok(m) => {
                    for m in m.points {
                        let k = match m.kind {
                            MeetingKind::Crossing => "Crossing",
                            MeetingKind::Undecided => "Undecided",
                            MeetingKind::AtEnd => "AtEnd",
                            _ => "other",
                        };
                        let (super::Hit::On { t: x, .. }, super::Hit::On { t: y, .. }) = (m.on_a, m.on_b) else { continue };
                        let sine = l.deriv(x).normalize().cross(c.deriv(y).normalize()).norm();
                        let e = tab.entry(k).or_insert((0, 0.0f64));
                        e.0 += 1;
                        e.1 = e.1.max(sine);
                    }
                }
                Err(e) => tab.entry("refused").or_insert((0, 0.0)).0 += { let _ = e; 1 },
            }
        }
        println!("RP slow {what}: speed floor {floor:e} -> (count, greatest sine) {tab:?}");
    }
}

#[test]
fn rp_arc_ends_small_radius() {
    let b = Band::new(1e-6, 1e-5).unwrap();
    let e = 1e-5;
    for f in [0.55, 0.8, 1.2, 1.5, 1.9, 2.5, 3.0, 4.0, 6.0, 20.0] {
        let r = f * e;
        let l = line([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let c = circle([0.0, r, 0.0], [0.0, 0.0, 1.0], r);
        let el = flat_ellipse([0.0, r.sqrt()], [0.0, 1.0], r.sqrt(), r); // tip radius r
        let big = circle([0.0, -1.0, 0.0], [0.0, 0.0, 1.0], 1.0);
        for (what, x, y, sx) in [("line/circle", &l, &c, (0.0, 2.0)), ("circle/circle", &big, &c, (0.0, TAU)), ("ellipse tip/circle", &big, &el, (0.0, TAU))] {
            match meet(&Span::new(x, sx), &Span::new(y, (-PI, PI)), b) {
                Ok(m) => for m in m.points {
                    if let MeetingKind::Touch { arc } = m.kind {
                        let v: Vec<_> = arc.ends.iter().map(|&(s, t)| {
                            let (p, dp) = x.ders1(s);
                            let (q, dq) = y.ders1(t);
                            let up = geom_core::Vec3::new(0.0, 0.0, 1.0);
                            // is x's point inside y's disc side, by its tangent
                            let inn = up.cross(dq).normalize();
                            (((q - p).norm() / e * 100.0).round() / 100.0, ((p - q).dot(inn) / e * 100.0).round() / 100.0, dp.normalize().dot(dq.normalize()))
                        }).collect();
                        println!("RP small r={f}e {what}: (gap/e, first on second's inner side/e, cos) {v:?}");
                    } else { println!("RP small r={f}e {what}: {:?}", m.kind) }
                },
                Err(er) => println!("RP small r={f}e {what}: refused {:?}", er.fault),
            }
        }
    }
}

fn kind_name<T: geom_core::Real>(k: &MeetingKind<T>) -> &'static str {
    match k {
        MeetingKind::Crossing => "Crossing",
        MeetingKind::Touch { .. } => "Touch",
        MeetingKind::AtEnd => "AtEnd",
        MeetingKind::Along => "Along",
        MeetingKind::Undecided => "Undecided",
    }
}

/// Conic pairs in one plane, many near a touch or an osculation: kind against a sampled truth, both orders, both scalars.
#[test]
fn rp_conics() {
    use geom_core::{Interval, Real};
    let mut g = Rng(0x51ab_77f1_9917_0003);
    let mut tab = std::collections::BTreeMap::new();
    let mut bad = 0;
    let lift = geom_core::lift::Stated(Interval::from_f64);
    for draw in 0..2500 {
        let eps = [1e-6, 1e-8][(g.n() * 2.0) as usize];
        let b = Band::new(eps, 10.0 * eps).unwrap();
        let e = b.escalate();
        let (a1, b1) = (g.lg(-1.5, 0.3), g.lg(-1.5, 0.3));
        let first_circle = g.n() < 0.3;
        let b1 = if first_circle { a1 } else { b1 };
        let one = if first_circle { circle([0.0; 3], [0.0, 0.0, 1.0], a1) } else { flat_ellipse([0.0, 0.0], [1.0, 0.0], a1, b1) };
        let s = g.r(0.0, TAU);
        let (p, d) = one.ders1(s);
        let k = a1 * b1 / d.norm().powi(3);
        let d = d.normalize();
        // the inward normal
        let n = [-d.y, d.x];
        // second: circle tangent at p with radius near a multiple of the osculating one, shifted a few bands
        let mode = (g.n() * 4.0) as u32;
        let r2 = match mode {
            0 => 1.0 / k,
            1 => 1.0 / k * (1.0 + g.r(-1.0, 1.0) * g.lg(-5.0, -0.5)),
            _ => g.lg(-1.5, 0.5),
        };
        let side = if mode >= 2 && g.n() < 0.5 { -1.0 } else { 1.0 };
        let shift = [0.0, g.r(-1.0, 1.0) * eps, g.r(-60.0, 60.0) * eps][(g.n() * 3.0) as usize];
        let slide = [0.0, g.r(-1.0, 1.0) * e][(g.n() * 2.0) as usize];
        let cc = [p.x + n[0] * (side * r2 + shift) + d.x * slide, p.y + n[1] * (side * r2 + shift) + d.y * slide];
        let straight = g.n() < 0.2 && mode >= 2;
        let (two, span2) = if straight {
            (line([p.x + n[0] * shift - 3.0 * d.x, p.y + n[1] * shift - 3.0 * d.y, 0.0], [d.x, d.y, 0.0]), (0.0, 6.0))
        } else {
            (circle([cc[0], cc[1], 0.0], [0.0, 0.0, 1.0], r2), (0.3, 0.3 + TAU))
        };
        let off = |q: Point3<f64>| if straight { (q.x - p.x - n[0] * shift) * n[0] + (q.y - p.y - n[1] * shift) * n[1] } else { (q.x - cc[0]).hypot(q.y - cc[1]) - r2 };
        let near = |s: f64| {
            let mut out = [0.0f64; 2];
            for (i, dir) in [-1.0, 1.0].into_iter().enumerate() {
                let (mut u, mut h) = (s, 1e-9);
                while (u - s).abs() < TAU {
                    u += dir * h;
                    let o = off(one.eval(u));
                    if o.abs() > e { out[i] = o.signum(); break; }
                    h = (h * 1.1).min(2e-3);
                }
            }
            if out[0] * out[1] == 0.0 { "all" } else if out[0] * out[1] < 0.0 { "cross" } else { "touch" }
        };
        let sp1 = (0.1, 0.1 + TAU);
        let (sa, sb) = (Span::new(&one, sp1), Span::new(&two, span2));
        let fwd = meet(&sa, &sb, b);
        let bwd = meet(&sb, &sa, b);
        let (ia, ib) = (one.fixture_at(lift), two.fixture_at(lift));
        let iv = |x: f64| Interval::from_f64(x);
        let enc = meet(&Span::new(&ia, (iv(sp1.0), iv(sp1.1))), &Span::new(&ib, (iv(span2.0), iv(span2.1))), b);
        let names = |m: Vec<&'static str>| { let mut m = m; m.sort(); m };
        match (&fwd, &bwd) {
            (Ok(x), Ok(y)) => {
                let (x, y) = (names(x.points.iter().map(|m| kind_name(&m.kind)).collect()), names(y.points.iter().map(|m| kind_name(&m.kind)).collect()));
                if x != y { println!("RP order draw {draw} {x:?} {y:?}"); }
            }
            _ => {}
        }
        if let (Ok(x), Ok(y)) = (&fwd, &enc) {
            let (x, y) = (names(x.points.iter().map(|m| kind_name(&m.kind)).collect()), names(y.points.iter().map(|m| kind_name(&m.kind)).collect()));
            *tab.entry(("f64~Interval".to_string(), if x == y { "same" } else { "differ" })).or_insert(0) += 1;
            if x != y { println!("RP scalar draw {draw} {x:?} {y:?}"); }
        }
        let Ok(met) = fwd else { *tab.entry(("refused".into(), "")).or_insert(0) += 1; continue };
        for m in &met.points {
            let super::Hit::On { t: s, .. } = m.on_a else { continue };
            let tr = near(s);
            let nm = kind_name(&m.kind);
            *tab.entry((nm.to_string(), tr)).or_insert(0) += 1;
            let mut wrong = (nm == "Touch" && tr == "cross") || (nm == "Crossing" && tr == "touch");
            if let MeetingKind::Touch { arc } = m.kind {
                let [x, y] = arc.ends.map(|(s, _)| off(one.eval(s)));
                let gaps = arc.ends.map(|(s, t)| (one.eval(s) - two.eval(t)).norm() / e);
                if x * y <= 0.0 || gaps.iter().any(|&g| g < 0.99 || g > 3.0) {
                    wrong = true;
                    println!("RP arc draw {draw} mode {mode} offs {:e} {:e} gaps/e {gaps:?}", x, y);
                }
                // nothing but the touch between: only one in-band run between the ends
                let (lo, hi) = (arc.ends[0].0.min(arc.ends[1].0), arc.ends[0].0.max(arc.ends[1].0));
                let mut runs = 0; let mut inside = false; let mut neg = false;
                for i in 0..=4000 {
                    let o = off(one.eval(lo + (hi - lo) * i as f64 / 4000.0));
                    let now = o.abs() < e;
                    if now && !inside { runs += 1; }
                    inside = now;
                    if o * x < 0.0 && o.abs() > eps { neg = true; }
                }
                if runs > 1 || neg || ![-TAU, 0.0, TAU].iter().any(|k| (lo..=hi).contains(&(s + k))) { println!("RP between draw {draw}: runs {runs} other side {neg} s {s} [{lo},{hi}]"); wrong = true; }
            }
            if wrong { bad += 1; if bad < 12 { println!("BAD draw {draw} {nm} truth {tr} eps {eps:e} axes {a1} {b1} s0 {s} mode {mode} r2 {r2} side {side} shift {shift:e} slide {slide:e} straight {straight}"); } }
        }
    }
    println!("RP conics {tab:?} bad {bad}");
}

#[test]
fn rp_thin_tip() {
    let b = Band::new(1e-6, 1e-5).unwrap();
    for f in [0.3, 0.8, 1.2, 1.5, 3.0, 10.0, 100.0] {
        let (a, rho) = (0.5, f * 1e-5);
        let half = (a * rho as f64).sqrt();
        let el = flat_ellipse([0.0, a], [0.0, 1.0], a, half);
        for (what, o, sx) in [("line", line([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), (0.0, 2.0)), ("circle", circle([0.0, -1.0, 0.0], [0.0, 0.0, 1.0], 1.0), (0.0, TAU))] {
            match meet(&Span::new(&o, sx), &Span::new(&el, (0.0, TAU)), b) {
                Ok(m) => for m in m.points {
                    if let MeetingKind::Touch { arc } = m.kind {
                        let v = arc.ends.map(|(s, t)| {
                            let (q, dq) = el.ders1(t);
                            let inn = geom_core::Vec3::new(0.0, 0.0, 1.0).cross(dq).normalize();
                            ((q - o.eval(s)).norm() / 1e-5, (o.eval(s) - q).dot(inn) / 1e-5)
                        });
                        println!("RP tip rho={f}e ellipse 1.0 x {:.4} m, {what}: (gap/e, side/e) {v:?}", 2.0 * half);
                    } else { println!("RP tip rho={f}e {what}: {:?}", kind_name(&m.kind)) }
                },
                Err(er) => println!("RP tip rho={f}e {what}: refused {:?}", er.fault.kind()),
            }
        }
    }
}

/// How steep a crossing of a spline of radius R must be to be said one, at the default band.
#[test]
fn rp_threshold() {
    let b = Band::new(1e-6, 1e-5).unwrap();
    for r in [1e-3, 1e-2, 1e-1, 1.0] {
        let mut row = vec![];
        for deg in [0.5, 1.0, 2.0, 4.0, 6.0, 8.0, 12.0, 16.0, 20.0, 30.0, 45.0f64] {
            // about a sixth of a turn of a circle of radius r, as a cubic
            let k = 4.0 / 3.0 * (std::f64::consts::PI / 12.0).tan() * r;
            let h = std::f64::consts::PI / 6.0;
            let (p0, p3) = ([-r * h.sin(), r * h.cos()], [r * h.sin(), r * h.cos()]);
            let c = spline(vec![p0, [p0[0] + k * h.cos(), p0[1] + k * h.sin()], [p3[0] - k * h.cos(), p3[1] + k * h.sin()], p3], &[], vec![1.0; 4]);
            let (p, d) = c.ders1(0.45);
            let d = d.normalize();
            let th = deg.to_radians();
            let dir = [d.x * th.cos() - d.y * th.sin(), d.x * th.sin() + d.y * th.cos(), 0.0];
            let l = line([p.x - 0.5 * dir[0], p.y - 0.5 * dir[1], 0.0], dir);
            row.push((deg, match meet(&Span::new(&l, (0.0, 1.0)), &Span::new(&c, (0.0, 1.0)), b) {
                Ok(m) => m.points.iter().map(|m| kind_name(&m.kind)).collect::<Vec<_>>().join("+"),
                Err(e) => format!("refused {:?}", e.fault.kind()).chars().take(20).collect(),
            }));
        }
        println!("RP threshold R={r}: {row:?}");
    }
}
