//! Review probe of the walk (never merged): drawn pairs whose crossings are
//! known by sign changes, so a lost one is told without the walk.
//!
//! `P2_FROM`, `P2_TO`, `P2_FAM` (one family), `P2_Z` (the band's zero),
//! `P2_WILD=1` (every polish random), `P2_OUT` (one line a reading).
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    clippy::disallowed_methods
)]

use std::collections::BTreeMap;
use std::io::Write as _;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, UnitVec3, Vec3};
use test_utils::fuzz::Rng;

use super::{MeetFault, Meeting, MeetingKind, Span, meet, polish, walk};

fn var(k: &str, d: f64) -> f64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

type Drawn = (Curve3<f64>, (f64, f64));

pub(super) fn nurbs(knots: Vec<f64>, d: usize, net: Vec<Point3<f64>>, w: Vec<f64>) -> Curve3<f64> {
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(KnotVector::clamped(knots, d).unwrap(), net, w).unwrap(),
    ))
}

struct Case {
    a: Drawn,
    b: Drawn,
    /// `a` is `y = q·x²` over `x ∈ [x0, x1]`; both before `place`.
    q: f64,
    x: (f64, f64),
    /// `b` before it was placed.
    flat: Curve3<f64>,
    /// `s` of `a` where it is at `x`.
    kind_a: usize,
    endless: bool,
}

fn seeded(n: u64, f: u64) -> Rng {
    let mut z = n.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (f + 1).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    Rng::from_seed(z ^ (z >> 31))
}

fn uneven(r: &mut Rng, n: usize, d: usize, full: bool) -> Vec<f64> {
    let mut k = vec![0.0; d + 1];
    let mut at = 0.0;
    let mut left = n - d - 1;
    while left > 0 {
        at += r.log_uniform(0.01, 1.0);
        let m = if full { (1 + r.below(d)).min(left) } else { 1 };
        k.extend(vec![at; m]);
        left -= m;
    }
    let last = at + r.log_uniform(0.01, 1.0);
    k.extend(vec![last; d + 1]);
    k.into_iter().map(|x| x / last).collect()
}

fn draw(n: u64, fam: usize, z: f64) -> Case {
    let mut r = seeded(n, fam as u64);
    let r = &mut r;
    let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
    let size = r.log_uniform(1e-3, 1.0);
    let from0 = r.below(3) != 0;
    let signed = |r: &mut Rng, lo: f64, hi: f64| {
        let v = r.log_uniform(lo, hi);
        if r.below(2) == 0 { -v } else { v }
    };
    let q = if r.below(2) == 0 { 0.0 } else { signed(r, 1e-3, 2.0) };
    let (net, d, w, full): (Vec<[f64; 2]>, usize, bool, bool) = match fam {
        // Any net from the corner or beside it.
        0 => {
            let d = 1 + r.below(4);
            let k = d + 1 + r.below(4);
            let mut net = vec![[0.0, 0.0]];
            for _ in 1..k {
                net.push([r.range(-0.3, 1.0) * size, r.range(-0.5, 0.5) * size]);
            }
            (net, d, r.below(3) == 0, r.below(3) == 0)
        }
        // A place where the spline all but stops, beside the axis.
        1 => {
            let d = 2 + r.below(3);
            let mut net = vec![[0.0, 0.0]];
            for _ in 0..r.below(2) {
                net.push([r.range(0.0, 1.0) * size, r.range(-0.5, 0.5) * size]);
            }
            let c = [r.range(0.1, 0.9) * size, signed(r, 1e-13, 1e-3) * size];
            for _ in 0..(d - r.below(2)) {
                let off = r.log_uniform(1e-14, 1e-2) * size;
                net.push([
                    c[0] + r.range(-1.0, 1.0) * off,
                    c[1] + r.range(-1.0, 1.0) * off,
                ]);
            }
            for _ in 0..1 + r.below(2) {
                net.push([r.range(0.0, 1.0) * size, r.range(-0.5, 0.5) * size]);
            }
            let d = d.min(net.len() - 1);
            (net, d, r.below(4) == 0, r.below(4) == 0)
        }
        // Polylines and creased nets with features down to the band.
        2 => {
            let d = 1 + r.below(2);
            let mut net = vec![[0.0, 0.0]];
            let mut x = 0.0;
            for _ in 0..d + 1 + r.below(5) {
                let h = r.log_uniform(3.0 * z, 0.3);
                x += h * r.range(-0.3, 1.0);
                let y = if r.below(3) == 0 { 0.0 } else { signed(r, 1e-3, 1.0) * h };
                net.push([x, y]);
            }
            (net, d, false, true)
        }
        // A shallow curve that crosses several times.
        3 => {
            let d = 2 + r.below(3);
            let k = d + 1 + r.below(5);
            let tall = size * r.log_uniform(1e-8, 1e-1);
            let mut net: Vec<_> = (0..k)
                .map(|i| [size * i as f64 / k as f64, tall * r.range(-1.0, 1.0)])
                .collect();
            if from0 {
                net[0] = [0.0, 0.0];
            }
            (net, d, r.below(4) == 0, false)
        }
        // Back to the corner, or beside it, by a loop.
        4 => {
            let d = 3;
            let off = [0.0, 3.0 * z, 30.0 * z, 300.0 * z, 1e-5, 1e-3][r.below(6)];
            let mut net = vec![[0.0, 0.0]];
            for _ in 0..2 + r.below(2) {
                net.push([r.range(-1.0, 1.0) * size, r.range(-1.0, 1.0) * size]);
            }
            net.push([off * r.range(0.0, 1.0), off * r.range(-1.0, 1.0)]);
            net.push([r.range(-1.0, 1.0) * size, r.range(-1.0, 1.0) * size]);
            (net, d, false, r.below(2) == 0)
        }
        // Rational, its weights a thousand apart.
        5 => {
            let d = 2 + r.below(2);
            let net = (0..d + 1 + r.below(2))
                .map(|i| {
                    if i == 0 && from0 {
                        [0.0, 0.0]
                    } else {
                        [r.range(-0.1, 1.0) * size, r.range(-0.5, 0.5) * size]
                    }
                })
                .collect();
            (net, d, true, false)
        }
        // A corner, and a crossing a set way on past it by a hop.
        6 => {
            let gap = r.log_uniform(5.0 * z, 1e-2);
            let rise = gap * r.log_uniform(1e-5, 3.0);
            let net = vec![
                [0.0, 0.0],
                [gap * r.range(0.1, 0.9), rise],
                [gap, r.range(-0.3, 0.3) * rise],
                [gap * r.range(1.0, 2.0), -rise],
                [gap * 2.0 + r.log_uniform(1e-6, 0.5), -rise * r.range(0.0, 2.0)],
            ];
            (net, 1 + r.below(4), false, r.below(2) == 0)
        }
        _ => (vec![], 0, false, false),
    };
    let (flat, over, endless) = if fam == 7 {
        // A circle, whole or not, or a spiric's section: closed forms.
        let rad = size;
        let at = Point3::new(r.range(-1.2, 1.2) * rad, r.range(-1.2, 1.2) * rad, 0.0);
        let c = if r.below(2) == 0 {
            Curve3::circle(
                at,
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(rad),
                Vec3::new(1.0, 0.0, 0.0),
            )
        } else {
            let x = Vec3::new(1.0, 0.0, 0.0);
            Curve3::Spiric {
                frame: geom::Frame::new(at, Vec3::new(0.0, 0.0, 1.0), x),
                ring: geom::RingTorus::fixture(rad, rad * r.range(0.2, 0.6), geom_core::Tol::witness()),
                offset: rad * r.range(0.1, 0.3),
            }
        };
        let t0 = r.range(-7.0, 7.0);
        let whole = r.below(2) == 0;
        let t1 = if whole {
            t0 + core::f64::consts::TAU
        } else {
            t0 + r.range(0.3, 6.0)
        };
        (c, (t0, t1), whole && r.below(2) == 0)
    } else {
        let k = net.len();
        let d = d.min(k - 1);
        let knots = uneven(r, k, d, full);
        let w = (0..k)
            .map(|_| if w { r.log_uniform(0.03, 30.0) } else { 1.0 })
            .collect();
        let pts: Vec<_> = net.iter().map(|&[x, y]| p(x, y + q * x * x)).collect();
        (nurbs(knots, d, pts, w), (0.0, 1.0), false)
    };
    let x0 = if from0 { 0.0 } else { -size * r.range(0.0, 1.2) };
    let x1 = size * r.range(0.05, 2.5);
    let kind_a = if q != 0.0 { 1 } else { r.below(3) };
    let a = match kind_a {
        0 if fam != 7 || matches!(flat, Curve3::Spiric { .. }) => {
            let l = Curve3::line(p(x0, 0.0), UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)));
            (l, (0.0, x1 - x0))
        }
        0 | 1 => {
            // `x` linear in the parameter.
            let m = 0.5 * (x0 + x1);
            let net = vec![p(x0, q * x0 * x0), p(m, q * x0 * x1), p(x1, q * x1 * x1)];
            (
                nurbs(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2, net, vec![1.0; 3]),
                (0.0, 1.0),
            )
        }
        _ => {
            // A straight cubic, unevenly run.
            let mut at = [r.unit(), r.unit()];
            at.sort_by(f64::total_cmp);
            let net = [0.0, at[0], at[1], 1.0]
                .map(|u| p(x0 + (x1 - x0) * u, 0.0))
                .to_vec();
            let k = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
            (nurbs(k, 3, net, vec![1.0; 4]), (0.0, 1.0))
        }
    };
    let (a, b) = if fam != 7 && r.below(2) == 0 {
        // Turned and moved, so nothing is exact.
        let mut v = || Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        let u = v().normalize();
        let w = u.cross(v()).normalize();
        let o = Point3::origin() + v();
        let go = |c: &Curve3<f64>| match c {
            Curve3::Nurbs(n) => {
                let net = n.control().iter().map(|c| o + u * c.x + w * c.y).collect();
                let kv = KnotVector::clamped(
                    n.knot_values().values().to_vec(),
                    n.knot_values().degree(),
                )
                .unwrap();
                Curve3::Nurbs(Arc::new(
                    NurbsCurve3::new(kv, net, n.weights().to_vec()).unwrap(),
                ))
            }
            Curve3::Line(l) => Curve3::line(o + u * l.origin.x, UnitVec3::squared(u)),
            _ => unreachable!(),
        };
        ((go(&a.0), a.1), (go(&flat), over))
    } else {
        (a, (flat.clone(), over))
    };
    Case { a, b, q, x: (x0, x1), flat, kind_a, endless }
}

impl Case {
    /// How far `b` at `t` stands from `a`, signed; and its `x`.
    fn off(&self, t: f64) -> (f64, f64) {
        let c = self.flat.eval(t);
        let y = c.y - self.q * c.x * c.x;
        (y / (1.0 + (2.0 * self.q * c.x).powi(2)).sqrt(), c.x)
    }
    /// The same from the span `a`.
    fn dist(&self, t: f64) -> f64 {
        let (y, x) = self.off(t);
        let past = (self.x.0 - x).max(x - self.x.1).max(0.0);
        y.hypot(past)
    }
    /// Every sign change of `b` across `a`, inside `a`'s span by `clear`.
    fn roots(&self, clear: f64) -> Vec<f64> {
        let (t0, t1) = self.b.1;
        let mut ts: Vec<f64> = (0..=3000).map(|k| t0 + (t1 - t0) * k as f64 / 3000.0).collect();
        let mut about = vec![t0, t1];
        if let Curve3::Nurbs(n) = &self.flat {
            about.extend(n.knot_values().values());
        }
        about.dedup();
        for c in about {
            for k in 0..100 {
                let o = (t1 - t0) * 10f64.powf(-(k as f64) / 9.0);
                ts.extend([c - o, c + o]);
            }
        }
        ts.retain(|t| (t0..=t1).contains(t));
        ts.sort_by(f64::total_cmp);
        ts.dedup();
        let mut out = vec![];
        let ys: Vec<f64> = ts.iter().map(|&t| self.off(t).0).collect();
        for k in 1..ts.len() {
            if ys[k - 1] * ys[k] >= 0.0 {
                continue;
            }
            let (mut lo, mut hi) = (ts[k - 1], ts[k]);
            for _ in 0..80 {
                let m = 0.5 * (lo + hi);
                if self.off(m).0 * ys[k - 1] > 0.0 {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            let x = self.off(lo).1;
            if x > self.x.0 + clear && x < self.x.1 - clear {
                out.push(lo);
            }
        }
        out
    }
    /// Whether `b` stays within `e` of `a` all the way from `t` to `u`.
    fn joined(&self, t: f64, u: f64, e: f64) -> bool {
        (0..=80).all(|k| self.dist(t + (u - t) * f64::from(k) / 80.0) <= e)
    }
    /// `x` on `a` at its parameter `s`.
    fn x_at(&self, s: f64) -> f64 {
        match self.kind_a {
            0 if matches!(self.a.0, Curve3::Line(_)) => self.x.0 + s,
            _ => {
                let (p, q) = (self.a.0.eval(s), self.a.0.eval(self.a.1.0));
                if self.q == 0.0 {
                    self.x.0 + (p - q).norm()
                } else {
                    self.x.0 + (self.x.1 - self.x.0) * s
                }
            }
        }
    }
}

#[test]
#[ignore = "a review probe"]
fn second_draws() {
    let z = var("P2_Z", 1e-9);
    let band = Band::new(z, 10.0 * z).unwrap();
    let e = 10.0 * z;
    let (from, to) = (var("P2_FROM", 0.0) as u64, var("P2_TO", 200.0) as u64);
    let only = var("P2_FAM", -1.0);
    let wild = var("P2_WILD", 0.0) != 0.0;
    let mut out = std::env::var("P2_OUT")
        .ok()
        .map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap()));
    let mut tally = BTreeMap::<String, usize>::new();
    let mut spent = 0.0;
    for n in from..to {
        for fam in (0..8).filter(|&f| only < 0.0 || f as f64 == only) {
            let c = draw(n, fam, z);
            let a = Span::new(&c.a.0, c.a.1);
            let b = Span::new(&c.b.0, c.b.1);
            let b = if c.endless { b.endless() } else { b };
            let roots = c.roots(3.0 * z);
            for turned in [false, true] {
                let (p, q) = if turned { (&b, &a) } else { (&a, &b) };
                let clock = std::time::Instant::now();
                let seed = n.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (fam as u64) << 3 ^ u64::from(turned);
                let (met, log) = walk::answer_log::during(|| {
                    if wild {
                        polish::wild::during(seed, || meet(p, q, band))
                    } else {
                        meet(p, q, band)
                    }
                });
                spent += clock.elapsed().as_secs_f64();
                let st = |m: &Meeting<f64>| {
                    let (s, t) = (p.at(m.on_a), q.at(m.on_b));
                    if turned { (t, s) } else { (s, t) }
                };
                let id = format!("{n} {fam} {}", u8::from(turned));
                // Every root in pieces that a meeting answered for is joined
                // to that meeting.
                for &(pa, pb, at) in &log {
                    let (pa, pb, at) = if turned { (pb, pa, (at.1, at.0)) } else { (pa, pb, at) };
                    let inside = |(l, h): (f64, f64), v: f64| (l.min(h)..=l.max(h)).contains(&v);
                    for &t in &roots {
                        let x = c.off(t).1;
                        let xs = (c.x_at(pa.0), c.x_at(pa.1));
                        if inside(pb, t) && inside(xs, x) && !c.joined(t, at.1, 1.02 * e) {
                            *tally.entry(format!("fam {fam} RULE SETTLED A ROOT")).or_default() += 1;
                            println!("RULE {id} root {t:?} meeting {at:?} pieces {pa:?} {pb:?}");
                        }
                    }
                }
                let line = match &met {
                    Err(f) => {
                        let why = match f.fault {
                            MeetFault::Escalated(d) => format!("Esc {:?}", d.predicate),
                            MeetFault::Unsettled(u) => format!("{u:?}"),
                            _ => "other".into(),
                        };
                        *tally.entry(format!("fam {fam} refused")).or_default() += 1;
                        format!("{id} ERR {why}")
                    }
                    Ok(m) => {
                        *tally.entry(format!("fam {fam} answered")).or_default() += 1;
                        let listed: Vec<_> = m.points.iter().map(st).collect();
                        for &t in roots.iter().filter(|_| m.shared.is_none()) {
                            let at = c.b.0.eval(t);
                            let whole = c.endless || matches!(c.b.0, Curve3::Circle(_) | Curve3::Spiric { .. });
                            let on = listed.iter().any(|&(_, u)| {
                                c.joined(t, u, 1.02 * e)
                                    || whole && {
                                        let turn = core::f64::consts::TAU;
                                        [u - turn, u + turn].iter().any(|&u| (u - t).abs() < 1.0 && c.joined(t, u, 1.02 * e))
                                    }
                            });
                            let ringed = m.points.iter().any(|m| (m.point - at).norm() <= 1.02 * e + z);
                            if !on && !ringed {
                                let near = m
                                    .points
                                    .iter()
                                    .map(|m| (m.point - at).norm())
                                    .fold(f64::INFINITY, f64::min);
                                *tally.entry(format!("fam {fam} LOST")).or_default() += 1;
                                println!("LOST {id} root {t:?}, nearest meeting {near:e}; listed {listed:?} roots {roots:?}");
                            } else if !on {
                                *tally.entry(format!("fam {fam} at a listed point, another strand")).or_default() += 1;
                            }
                        }
                        let mut s = format!("{id} OK {}", m.points.len());
                        let mut sorted: Vec<_> = m.points.iter().collect();
                        sorted.sort_by(|m, n| st(m).1.total_cmp(&st(n).1));
                        for m in sorted {
                            let (u, t) = st(m);
                            let gap = (c.a.0.eval(u) - c.b.0.eval(t)).norm();
                            if gap > 2.01 * z {
                                println!("APART {id} {gap:e}");
                                *tally.entry(format!("fam {fam} APART")).or_default() += 1;
                            }
                            let k = match m.kind {
                                MeetingKind::Crossing => 'x',
                                MeetingKind::Touch { .. } => 't',
                                MeetingKind::AtEnd => 'e',
                                MeetingKind::Undecided => 'u',
                                #[allow(unreachable_patterns)]
                                _ => '?',
                            };
                            if k == 'x' {
                                let near = roots
                                    .iter()
                                    .map(|&r| (c.b.0.eval(r) - m.point).norm())
                                    .fold(f64::INFINITY, f64::min);
                                if near > z && near.is_finite() {
                                    *tally.entry(format!("fam {fam} crossing past the zero from a root")).or_default() += 1;
                                }
                            }
                            s += &format!(" {k}@{t:.9}");
                        }
                        s
                    }
                };
                if let Some(o) = &mut out {
                    writeln!(o, "{line}").unwrap();
                }
            }
        }
    }
    println!("z {z:e} draws {from}..{to} wild {wild}: {spent:.2} s in meet");
    for (k, v) in tally {
        println!("TALLY {k}: {v}");
    }
}

/// One draw, said whole.
#[test]
#[ignore = "a review probe"]
fn second_show() {
    let z = var("P2_Z", 1e-9);
    let c = draw(var("P2_FROM", 0.0) as u64, var("P2_FAM", 0.0) as usize, z);
    println!("{:?}\n{:?}\nflat {:?} q {} x {:?} endless {}", c.a, c.b, c.flat, c.q, c.x, c.endless);
    for t in c.roots(3.0 * z) {
        let at = c.b.0.eval(t);
        let (a0, a1) = c.a.1;
        let best = (0..=200_000)
            .map(|k| a0 + (a1 - a0) * k as f64 / 200_000.0)
            .map(|s| ((c.a.0.eval(s) - at).norm(), s))
            .min_by(|m, n| m.0.total_cmp(&n.0));
        println!("root {t:?} at {at:?}, off {:?}: nearest of a {best:?}", c.off(t));
    }
    let band = Band::new(z, 10.0 * z).unwrap();
    let (a, b) = (Span::new(&c.a.0, c.a.1), Span::new(&c.b.0, c.b.1));
    let b = if c.endless { b.endless() } else { b };
    println!("{:?}\n{:?}", meet(&a, &b, band), meet(&b, &a, band));
}
