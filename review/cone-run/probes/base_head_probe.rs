//! Reviewer's base-against-head transcript (C5): a sibling module of
//! `carrier_distance`, using only what both trees export to `curve_face`.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::restriction)]

use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};
use std::io::Write;

use super::carrier_distance::{Between, Run, RunReading, between, run_on, run_reading};

fn band() -> Band { Band::linear(Tol::witness()).unwrap() }

fn tag(r: &RunReading) -> &'static str {
    match r { RunReading::On => "On", RunReading::Off => "Off", RunReading::Uncertified(Some(_)) => "Unc", RunReading::Uncertified(None) => "UncNone", RunReading::Unread => "Unread" }
}
fn btag(b: &Between) -> &'static str {
    match b { Between::Stays => "Stays", Between::Leaves => "Leaves", Between::Undecided(Some(_)) => "Und", Between::Undecided(None) => "UndNone" }
}

#[test]
fn probe_parallel_transcript() {
    let mut out = std::fs::File::create(std::env::var("PROBE_OUT").unwrap()).unwrap();
    let eps = band().zero();
    let nn = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let uu = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
    let frames = [
        Frame::new(Point3::new(3.0, -2.0, 5.0), nn, uu),
        Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
    ];
    let point = |x: f64| Interval::from_bounds(x, x);
    for (fi, frame) in frames.iter().enumerate() {
        for r in [0.01, 1.0, 100.0] {
            let wall = Surface::Cylinder { frame: *frame, radius: geom::Radius::fixture(r, Tol::witness()) };
            let lifted = wall.fixture_at(geom_core::lift::Stated(&point));
            let (n, u) = (frame.axis(), frame.u_ref());
            let v = n.cross(u);
            for off in [0.0, 0.3, -0.3, 0.9, -0.9, 1.1, -1.1, 5.0, -5.0, 9.0, 11.0, -11.0, 20.0] {
                for tilt in [0.0, 1e-17, 1e-16, 1e-15, 1e-13, 1e-12, 1e-10, 1e-9, 1e-8, 1e-6, 1e-4] {
                    for (tu, tv) in [(tilt, 0.0), (0.0, tilt), (-tilt, tilt)] {
                        if tilt == 0.0 && (tu, tv) != (0.0, 0.0) { continue; }
                        let dir = n + u * tu + v * tv;
                        let origin = frame.origin() + u * (r + off * eps);
                        let c = Curve3::line(origin, UnitVec3::squared(dir));
                        let unit = c.as_line().unwrap().dir.get();
                        for len in [1e-6, 1e-3, 1.0, 100.0] {
                            for (root, end) in [(0.0, len), (len, 0.0), (-len, len)] {
                                let run = Run { root, end };
                                let a = (tag(&run_reading(&wall, &c, run, band())), run_on(&wall, &c, run, band()), btag(&between(&wall, &c, (root, end), band())));
                                // exact-ish truth: distance from the axis is convex along the line
                                let d = |t: f64| ((c.eval(t) - frame.origin()).cross(n)).norm() - r;
                                let (lo, hi) = (root.min(end), root.max(end));
                                let mut worst = d(lo).abs().max(d(hi).abs());
                                for i in 0..=200 { worst = worst.max(d(lo + (hi - lo) * i as f64 / 200.0).abs()); }
                                writeln!(out, "f64 fr{fi} r{r} off{off} tilt({tu:e},{tv:e}) run({root:e},{end:e}) worst {:.3}eps root {:.3}eps -> {} {} {}", worst / eps, d(root).abs() / eps, a.0, a.1, a.2).unwrap();
                                for w in [0.0, 1e-16, 1e-13, 1e-10, 1e-7, 1e-4, 1e-2] {
                                    let iv = |x: f64| Interval::from_bounds(x - w, x + w);
                                    let ci = Curve3::line(Point3::new(point(origin.x), point(origin.y), point(origin.z)), UnitVec3::squared(Vec3::new(iv(unit.x), iv(unit.y), iv(unit.z))));
                                    for wr in [0.0, 0.25 * len] {
                                        let run = Run { root: Interval::from_bounds(root - wr, root + wr), end: point(end) };
                                        let a = (tag(&run_reading(&lifted, &ci, run, band())), run_on(&lifted, &ci, run, band()), btag(&between(&lifted, &ci, (run.root, run.end), band())));
                                        writeln!(out, "iv w{w:e} wr{wr:e} fr{fi} r{r} off{off} tilt({tu:e},{tv:e}) run({root:e},{end:e}) worst {:.3}eps root {:.3}eps -> {} {} {}", worst / eps, d(root).abs() / eps, a.0, a.1, a.2).unwrap();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// C5: the moved `Interval` answers on a cylinder, checked on members.
#[test]
fn probe_parallel_members() {
    let eps = band().zero();
    let nn = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let uu = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
    let frames = [
        Frame::new(Point3::new(3.0, -2.0, 5.0), nn, uu),
        Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
    ];
    let point = |x: f64| Interval::from_bounds(x, x);
    let (mut answers, mut checked, mut bad) = (0usize, 0usize, Vec::new());
    let mut seed = 12345u64;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((seed >> 11) as f64) / ((1u64 << 53) as f64) * 2.0 - 1.0 };
    for (fi, frame) in frames.iter().enumerate() {
        for r in [0.01, 1.0, 100.0] {
            let wall = Surface::Cylinder { frame: *frame, radius: geom::Radius::fixture(r, Tol::witness()) };
            let lifted = wall.fixture_at(geom_core::lift::Stated(&point));
            let (n, u) = (frame.axis(), frame.u_ref());
            let v = n.cross(u);
            for off in [0.0, 0.3, -0.3, 0.9, -0.9, 0.99, -0.99] {
                for tilt in [0.0, 1e-16, 1e-13, 1e-10, 1e-8, 1e-6, 1e-4] {
                    for (tu, tv) in [(tilt, 0.0), (0.0, tilt), (-tilt, tilt), (-tilt, 0.0)] {
                        let dir = n + u * tu + v * tv;
                        let origin = frame.origin() + u * (r + off * eps);
                        let c = Curve3::line(origin, UnitVec3::squared(dir));
                        let unit = c.as_line().unwrap().dir.get();
                        for len in [1e-9, 1e-6, 1e-3, 1.0, 100.0] {
                            for (root, end) in [(0.0, len), (len, 0.0), (-len, len), (0.0, -len)] {
                                for w in [1e-16, 1e-13, 1e-10, 1e-7, 1e-4, 1e-2] {
                                    let iv = |x: f64| Interval::from_bounds(x - w, x + w);
                                    let ci = Curve3::line(Point3::new(point(origin.x), point(origin.y), point(origin.z)), UnitVec3::squared(Vec3::new(iv(unit.x), iv(unit.y), iv(unit.z))));
                                    let run = Run { root: point(root), end: point(end) };
                                    let rr = run_reading(&lifted, &ci, run, band());
                                    let on = run_on(&lifted, &ci, run, band());
                                    let bt = between(&lifted, &ci, (run.root, run.end), band());
                                    if !(rr == RunReading::On || on || bt == Between::Stays) { continue; }
                                    answers += 1;
                                    for m in 0..40 {
                                        let mut pick = |x: f64| if m < 8 { x + w * [-1.0, 1.0][(m >> 0) & 1] * if x == unit.x { 1.0 } else if x == unit.y { [-1.0, 1.0][(m >> 1) & 1] } else { [-1.0, 1.0][(m >> 2) & 1] } } else { x + w * rnd() };
                                        let dm = Vec3::new(pick(unit.x), pick(unit.y), pick(unit.z));
                                        let cm = Curve3::line(origin, UnitVec3::squared(dm));
                                        let d = |t: f64| ((cm.eval(t) - frame.origin()).cross(n)).norm() - r;
                                        let (lo, hi) = (root.min(end), root.max(end));
                                        let mut worst = 0.0f64;
                                        for i in 0..=400 { worst = worst.max(d(lo + (hi - lo) * i as f64 / 400.0).abs()); }
                                        checked += 1;
                                        let slack = 1e-3 * eps + 64.0 * f64::EPSILON * (r + 100.0);
                                        let held = d(root).abs() <= eps;
                                        if (on || ((rr == RunReading::On || bt == Between::Stays) && held)) && worst > eps + slack {
                                            bad.push(format!("member {m} worst {:.3}eps (root {:.3}eps): fr{fi} r{r} off{off} tilt({tu:e},{tv:e}) run({root:e},{end:e}) w{w:e} -> {rr:?} {on} {bt:?}", worst / eps, d(root).abs() / eps));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    println!("cylinder near-parallel at Interval: {answers} on/stays answers, {checked} members checked, {} violations", bad.len());
    for b in bad.iter().take(20) { println!("  {b}"); }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn range(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    fn log(&mut self, a: f64, b: f64) -> f64 { (a.ln() + (b.ln() - a.ln()) * self.f()).exp() }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T { xs[(self.next() % xs.len() as u64) as usize] }
    fn sign(&mut self) -> f64 { if self.next() & 1 == 0 { 1.0 } else { -1.0 } }
}

/// C8: a line's run and its span's crossings on a cone, base against head.
#[test]
fn probe_cone_transcript() {
    use super::{OnSpan, cross};
    use crate::curve_pair::Span;
    let mut out = std::fs::File::create(std::env::var("PROBE_OUT").unwrap()).unwrap();
    let n: usize = std::env::var("PROBE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(30000);
    let (eps, esc) = (band().zero(), band().escalate());
    let nn = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let uu = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
    let frames = [
        Frame::new(Point3::new(3.0, -2.0, 5.0), nn, uu),
        Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        Frame::new(Point3::new(100.0, -200.0, 50.0), nn, uu),
    ];
    let mut rng = Rng(4242);
    for i in 0..n {
        let frame = frames[(rng.next() % 3) as usize];
        let a = rng.pick(&[0.0175, 0.05, 0.2, 0.5, 0.7, core::f64::consts::FRAC_PI_4, 1.0, 1.3, 1.5]);
        let way = rng.sign();
        let (nv, u) = (frame.axis() * way, frame.u_ref());
        let (sin, cos) = a.sin_cos();
        let ruling = nv * cos + u * sin;
        let normal = u * cos - nv * sin;
        let across = ruling.cross(normal);
        let s = Surface::Cone { frame, half_angle: geom::HalfAngle::fixture(a) };
        let class = rng.pick(&["beside", "beside", "beside", "apex", "steep", "random", "chord"]);
        let depth = rng.pick(&[0.0, 0.0, 0.3, -0.3, 0.9, -0.9, 1.1, -1.1, 5.0, -5.0, 11.0, -11.0, 100.0, -100.0, -1e4, -1e6]) * eps;
        let (origin, dir) = match class {
            "beside" => {
                let slant = rng.log(1e-2, 1e2);
                let sl = rng.log(1e-4, 1.0);
                (frame.origin() + ruling * slant + normal * depth, across * sl + ruling * (1.0 - sl * sl).sqrt() + normal * rng.pick(&[0.0, 0.0, 0.0, 1e-9, -1e-9, 1e-6, -1e-6, 1e-3, -1e-3]))
            }
            "apex" => {
                let aside = rng.pick(&[0.0, 0.5, 0.9, 5.0, 30.0, 1e6]) * eps;
                (frame.origin() + (across * rng.range(-1.0, 1.0) + normal * rng.range(-1.0, 1.0)).normalize() * aside, match rng.next() % 3 { 0 => ruling + normal * rng.pick(&[0.0, 0.02, -0.02]), 1 => frame.u_ref() + frame.axis() * rng.range(-0.5, 0.5), _ => Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) })
            }
            "steep" => (frame.origin() + ruling * rng.log(1e-2, 1e2) + normal * depth + across * rng.pick(&[0.0, 1e-9, 1e-6, 1e-3]), ruling + normal * rng.pick(&[0.0, 1e-16, -1e-16, 1e-12, -1e-12, 1e-9, -1e-9, 1e-6, -1e-6]) + across * rng.pick(&[0.0, 1e-9, 1e-6])),
            "chord" => {
                let (u1, u2) = (rng.range(0.0, 6.28), rng.range(0.0, 6.28));
                let (v1, v2) = (rng.log(1e-2, 10.0) * rng.sign(), rng.log(1e-2, 10.0) * rng.sign());
                let (p, q) = (s.eval(u1, v1), s.eval(u2, v2));
                (p, q - p)
            }
            _ => (frame.origin() + ruling * rng.log(1e-2, 10.0), Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0))),
        };
        if !(dir.norm() > 1e-9) { continue; }
        let c = Curve3::line(origin, UnitVec3::squared(dir));
        let e = |t: f64| crate::implicit_residual(&s, c.eval(t));
        let leaves = |way: f64, off: f64| {
            let over = |t: f64| e(way * t).abs() > off;
            let mut hi = 1e-12;
            while !over(hi) { hi *= 2.0; if hi > 200.0 { return way * 200.0; } }
            let mut lo = 0.0;
            for _ in 0..100 { let mid = 0.5 * (lo + hi); if over(mid) { hi = mid } else { lo = mid } }
            way * lo
        };
        let mut end_of = |rng: &mut Rng| match rng.next() % 4 {
            0 => rng.sign() * rng.log(1e-10, 1e2),
            1 => 0.0,
            2 => leaves(rng.sign(), rng.pick(&[0.5, 0.9, 0.99, 1.01, 5.0, 9.9, 10.1, 30.0, 1e3]) * eps),
            _ => rng.sign() * rng.pick(&[0.3, 3.0, 30.0]) * eps,
        };
        let (root, end) = (end_of(&mut rng), end_of(&mut rng));
        let (lo, hi) = (root.min(end), root.max(end));
        let mut worst = 0.0f64;
        for j in 0..=1000 { worst = worst.max(e(lo + (hi - lo) * j as f64 / 1000.0).abs()); }
        let run = Run { root, end };
        let a3 = (tag(&run_reading(&s, &c, run, band())), run_on(&s, &c, run, band()), btag(&between(&s, &c, (root, end), band())));
        let crossed = if hi > lo {
            match cross(&Span::new(&c, (lo, hi)), &s, band()) {
                Ok(found) => {
                    let ms: Vec<String> = found.meetings.iter().map(|m| match m.on_span { OnSpan::Joined { end, .. } => format!("J{end:?}"), OnSpan::End(end) => format!("E{end:?}"), OnSpan::Inside => "I".to_string() }).collect();
                    format!("ok[{}]", ms.join(","))
                }
                Err(r) => format!("refused[{} windows, {} found]", r.windows.len(), r.found.len()),
            }
        } else { "nospan".to_string() };
        writeln!(out, "{class} {i} worst {:.3} root {:.3} end {:.3} -> {} {} {} | {crossed}", worst / eps, e(root).abs() / eps, e(end).abs() / eps, a3.0, a3.1, a3.2).unwrap();
    }
}
