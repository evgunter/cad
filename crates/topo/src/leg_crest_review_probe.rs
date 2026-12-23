//! REVIEW PROBE: the square surface against main's plane, in one binary
//! (`geom_brep::curve_pair::on_surface::MUTANT`). Run with `--nocapture`.
use super::*;
use crate::region::{Path, QueryFoot, read_path};
use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
use geom_brep::curve_pair::on_surface::{ARMS, MUTANT};
use geom_core::{Interval, Point2, Real};
use std::time::{Duration, Instant};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        10f64.powf(self.of(a.log10(), b.log10()))
    }
    fn sign(&mut self) -> f64 {
        if self.next() & 1 == 0 { 1.0 } else { -1.0 }
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[derive(Clone, Copy, Debug)]
struct Surf {
    major: f64,
    minor: f64,
    sheet: bool,
    frame: geom::Frame<f64>,
}
impl Surf {
    fn surface(&self) -> geom::Surface<f64> {
        let tol = geom_core::Tol::witness();
        if self.sheet {
            geom::Surface::Spindle {
                frame: self.frame,
                sheet: geom::SpindleSheet::fixture(self.major, self.minor, tol),
            }
        } else {
            geom::Surface::Torus {
                frame: self.frame,
                ring: geom::RingTorus::fixture(self.major, self.minor, tol),
            }
        }
    }
    fn normal(&self, u: f64, v: f64) -> Vec3<f64> {
        let f = &self.frame;
        (f.u_ref() * u.cos() + f.v_ref() * u.sin()) * v.cos() + f.axis() * v.sin()
    }
    fn chart(&self, p: Point3<f64>) -> (f64, f64) {
        let (x, y, z) = self.frame.local(p);
        (y.atan2(x), z.atan2(x.hypot(y) - self.major))
    }
    fn rho(&self, v: f64) -> f64 {
        self.major + self.minor * v.cos()
    }
    fn edge(
        &self,
        f: &dyn Fn(f64) -> (f64, f64),
        stand: &dyn Fn(f64) -> f64,
        (s0, s1): (f64, f64),
        n: usize,
        forward: bool,
    ) -> RegionEdge<f64> {
        let surface = self.surface();
        let points: Vec<_> = (0..=n)
            .map(|i| s0 + (s1 - s0) * i as f64 / n as f64)
            .map(|s| {
                let (u, v) = f(s);
                surface.eval(u, v) + self.normal(u, v) * stand(s)
            })
            .collect();
        let spline = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
        let (t0, t1) = spline.domain();
        RegionEdge {
            edge: crate::EdgeKey::default(),
            r#loop: crate::entity::LoopKey::default(),
            cycle: 0,
            carrier: geom::Curve3::Nurbs(std::sync::Arc::new(spline)),
            t0,
            t1,
            turn: None,
            forward,
            slit: false,
        }
    }
    fn region(&self, edges: Vec<RegionEdge<f64>>) -> TorusFaceRegion<f64> {
        TorusFaceRegion::on(
            Charted::record(crate::SurfaceKey::default(), &self.surface()),
            geom_brep::FaceSense::ALONG,
            edges,
        )
    }
}
fn wrap(d: f64) -> f64 {
    d - TAU * (d / TAU).round()
}
fn pose(r: &mut Rng, far: f64) -> geom::Frame<f64> {
    let mut v = || loop {
        let v = Vec3::new(r.of(-1.0, 1.0), r.of(-1.0, 1.0), r.of(-1.0, 1.0));
        if v.norm() > 0.2 && v.norm() < 1.0 {
            break v.normalize();
        }
    };
    let (a, b, o) = (v(), v(), v());
    let u = (b - a * b.dot(a)).normalize();
    geom::Frame::new(Point3::origin() + o * far, a, u)
}

/// The other foot coordinate of `edges` where one of them (`by_v`: v,
/// else u) is `at`: the pieces are in order of that coordinate.
fn foot(s: &Surf, edges: &[RegionEdge<f64>], by_v: bool, at: f64) -> Option<f64> {
    let get = |e: &RegionEdge<f64>, t: f64| {
        let (u, v) = s.chart(e.carrier.eval(t));
        if by_v { (wrap(v - at), u) } else { (wrap(u - at), v) }
    };
    for e in edges {
        let (mut a, mut b) = (e.t0, e.t1);
        let (ga, gb) = (get(e, a).0, get(e, b).0);
        if ga * gb <= 0.0 && ga.abs() < 1.5 && gb.abs() < 1.5 {
            let rises = gb > ga;
            for _ in 0..70 {
                let m = 0.5 * (a + b);
                if (get(e, m).0 < 0.0) == rises { a = m } else { b = m }
            }
            return Some(get(e, a).1);
        }
    }
    None
}

#[derive(Clone, Copy, Debug, Default)]
struct T3 {
    right: u64,
    wrong: u64,
    none: u64,
    far: f64,
}
impl T3 {
    fn note(&mut self, got: Option<bool>, want: bool, bands: f64) -> bool {
        match got {
            Some(g) if g == want => self.right += 1,
            Some(_) => {
                self.wrong += 1;
                self.far = self.far.max(bands);
                return true;
            }
            None => self.none += 1,
        }
        false
    }
    fn add(&mut self, o: &Self) {
        self.right += o.right;
        self.wrong += o.wrong;
        self.none += o.none;
        self.far = self.far.max(o.far);
    }
}
#[derive(Default, Clone, Debug)]
struct Sum {
    door: [T3; 2],
    legs: [T3; 2],
    secs: [f64; 2],
    lost: u64,
    gained: u64,
    arms: [u64; 4],
    say: Vec<String>,
}
impl Sum {
    fn add(&mut self, o: &Self) {
        for i in 0..2 {
            self.door[i].add(&o.door[i]);
            self.legs[i].add(&o.legs[i]);
            self.secs[i] += o.secs[i];
        }
        for i in 0..4 {
            self.arms[i] += o.arms[i];
        }
        self.lost += o.lost;
        self.gained += o.gained;
        self.say.extend(o.say.iter().cloned());
    }
    fn read(
        &mut self,
        s: &Surf,
        region: &TorusFaceRegion<f64>,
        (u, v): (f64, f64),
        want: bool,
        bands: f64,
        band: Band,
        what: &dyn Fn() -> String,
    ) {
        let surface = s.surface();
        let mut door = [None; 2];
        for (i, m) in [head(), 1].into_iter().enumerate() {
            MUTANT.with(|c| c.set(m));
            let at = Instant::now();
            let got = region.contains(surface.eval(u, v), band).ok().flatten();
            self.secs[i] += at.elapsed().as_secs_f64();
            door[i] = got;
            if self.door[i].note(got, want, bands) && i == 0 && self.say.len() < 12 {
                self.say.push(format!("WRONG at ({u},{v:e}) {bands} bands {band:?} {}", what()));
            }
            let foot = QueryFoot::of_chart(&surface, Point2::new(u, v));
            for forward in [true, false] {
                let got = read_path(region, foot, Path::Single { parallel: true, forward }, band).ok();
                if self.legs[i].note(got, want, bands) && i == 0 && self.say.len() < 12 {
                    self.say.push(format!("LEG WRONG at ({u},{v:e}) {bands} bands {band:?} {}", what()));
                }
            }
        }
        if door[0].is_none() && door[1].is_some() {
            self.lost += 1;
            if self.say.len() < 12 {
                MUTANT.with(|c| c.set(head()));
                self.say.push(faults(&surface, region, (u, v), band));
                self.say.push(format!("LOST at ({u},{v:e}) main {:?} want {want} {bands} bands {band:?} {}", door[1], what()));
            }
        }
        if door[1].is_none() && door[0].is_some() {
            self.gained += 1;
        }
    }
    fn show(&self, name: &str) {
        println!("== {name}");
        for i in 0..2 {
            println!(
                "  {}: door {:?}  legs {:?}  {:.1}s",
                ["head", "main"][i], self.door[i], self.legs[i], self.secs[i]
            );
        }
        println!("  lost {} gained {} arms(plane,sphere,cone,none) {:?}", self.lost, self.gained, self.arms);
        for l in self.say.iter().take(12) {
            println!("  {l}");
        }
    }
}
fn head() -> u32 {
    std::env::var("LEG_MUTANT").ok().and_then(|v| v.parse().ok()).unwrap_or(0)
}
fn secs() -> Duration {
    Duration::from_secs(std::env::var("PROBE_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(40))
}
fn threads(name: &str, f: impl Fn(&mut Rng, &mut Sum) + Sync) {
    let seed: u64 = std::env::var("PROBE_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let end = Instant::now() + secs();
    let sums: Vec<Sum> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..4u64)
            .map(|k| {
                let f = &f;
                s.spawn(move || {
                    let mut r = Rng(seed * 1000 + k);
                    let mut sum = Sum::default();
                    ARMS.with(|a| a.set([0; 4]));
                    while Instant::now() < end {
                        f(&mut r, &mut sum);
                    }
                    sum.arms = ARMS.with(|a| a.get());
                    sum
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut all = Sum::default();
    for s in &sums {
        all.add(s);
    }
    all.show(name);
}

/// A tube angle at one of the places the surface changes, or anywhere.
fn tube(r: &mut Rng) -> f64 {
    let base = [
        FRAC_PI_2, -FRAC_PI_2, FRAC_PI_4, 3.0 * FRAC_PI_4, -FRAC_PI_4, -3.0 * FRAC_PI_4, 0.0, PI,
    ];
    match r.pick(10) {
        9 => r.of(-PI, PI),
        k => base[k % 8] + r.sign() * r.log(1e-9, 0.3),
    }
}
fn a_band(r: &mut Rng) -> Band {
    let (a, b) = [(0.5e-9, 1e-9), (1e-9, 1e-8), (2.5e-10, 5e-10), (3e-9, 6e-9)][r.pick(4)];
    Band::new(a, b).unwrap()
}
fn a_ring(r: &mut Rng) -> Surf {
    let major = r.log(2e-3, 100.0);
    let minor = major * [r.of(0.02, 0.2), r.of(0.2, 0.9), 1.0 - r.log(1e-3, 0.1)][r.pick(3)];
    let far = [0.0, 1.0, 100.0][r.pick(3)];
    Surf { major, minor, sheet: false, frame: pose(r, far) }
}
type Wave = (f64, f64, f64, f64);
fn wave(w: Wave, s: f64) -> f64 {
    w.0 + w.1 * (w.2 * s + w.3).sin()
}
fn stands(r: &mut Rng, top: f64) -> Wave {
    let a = r.sign() * [0.95, 0.5, 0.0, 0.95][r.pick(4)] * top;
    if r.pick(2) == 0 { (a, 0.0, 0.0, 0.0) } else { (0.0, a, r.of(0.5, 6.0), r.of(0.0, TAU)) }
}
fn count(s: &Surf) -> usize {
    if s.major + s.minor > 5.0 { 60 } else { 30 }
}

/// Strips `u = f(v)` round the tube and annuli `v = f(u)` about the axis,
/// closed, each side on eight splines standing off by a wave.
#[test]
fn review_fuzz_bands_of_a_ring() {
    let kind: Option<usize> = std::env::var("PROBE_KIND").ok().and_then(|v| v.parse().ok());
    threads("strips and annuli of ring tori", |r, sum| {
        let s = a_ring(r);
        let band = a_band(r);
        let top = band.escalate();
        let by_v = kind.map_or(r.pick(2) == 0, |k| k == 0);
        let v0 = tube(r);
        let amp = r.log(1e-3, if by_v { 1.0 } else { 0.4 });
        let k = f64::from(1 + r.pick(if by_v { 3 } else { 4 }) as u32);
        // The first side crosses v0 at the phase drawn.
        let phase = r.of(0.0, TAU);
        let one: Wave = if by_v { (0.0, amp, k, phase) } else { (v0, amp, k, phase) };
        let width = r.of(0.4, 2.0);
        let two: Wave = if by_v {
            (width + amp, r.log(1e-3, 0.2), k, r.of(0.0, TAU))
        } else {
            (v0 + width + 2.0 * amp, r.log(1e-3, 0.2), k, r.of(0.0, TAU))
        };
        let off = [stands(r, top), stands(r, top)];
        let n = count(&s);
        let start = r.of(0.0, TAU);
        let side = |w: Wave, off: Wave, forward: bool| -> Vec<RegionEdge<f64>> {
            (0..8)
                .map(|i| {
                    let a = start + f64::from(i) * FRAC_PI_4;
                    s.edge(
                        &|x| if by_v { (wave(w, x), x) } else { (x, wave(w, x)) },
                        &|x| off.0 + off.1 * ((off.2.round()) * x + off.3).sin(),
                        (a, a + FRAC_PI_4),
                        n,
                        forward,
                    )
                })
                .collect()
        };
        let sides = [side(one, off[0], !by_v), side(two, off[1], by_v)];
        let region = s.region(sides.concat());
        for _ in 0..6 {
            let which = r.pick(2);
            let along = if by_v { tube(r) } else { r.of(0.0, TAU) };
            let Some(f) = foot(&s, &sides[which], by_v, along) else { continue };
            let k = r.sign() * [1.5, 3.0, 10.0, 100.0, 1e4][r.pick(5)];
            if by_v && (k * top / s.rho(along)).abs() > 0.15 || !by_v && (k * top / s.minor).abs() > 0.15 {
                continue;
            }
            let (at, inside_sign) = if by_v {
                ((f + k * top / s.rho(along), along), k)
            } else {
                ((along, f + k * top / s.minor), k)
            };
            let want = (inside_sign > 0.0) == (which == 0);
            sum.read(&s, &region, at, want, k.abs(), band, &|| {
                format!("by_v {by_v} {s:?} v0 {v0} one {one:?} two {two:?} off {off:?}")
            });
        }
    });
}

/// Quads of the chart between straight chart lines, of every size.
fn quads(name: &str, surf: impl Fn(&mut Rng) -> (Surf, (f64, f64)) + Sync, slender: bool) {
    threads(name, |r, sum| {
        let (s, (vlo, vhi)) = surf(r);
        let band = if s.sheet { Band::new(1e-9, 1e-8).unwrap() } else { a_band(r) };
        let top = band.escalate();
        let v0 = loop {
            let v = tube(r);
            if v > vlo && v < vhi { break v }
        };
        let half_u = r.log(1e-2, 0.6);
        let half_v = if slender { r.log(1e-5, 1e-1) } else { r.log(1e-2, 0.5) };
        if v0 - half_v < vlo || v0 + half_v > vhi { return; }
        let skew = |r: &mut Rng, h: f64| h * if r.pick(3) == 0 { 0.0 } else { r.of(-0.4, 0.4) };
        let c: Vec<(f64, f64)> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(a, b)| (a * half_u + skew(r, half_u), v0 + b * half_v + skew(r, half_v)))
            .collect();
        if c.iter().any(|p| p.1 <= vlo || p.1 >= vhi) { return; }
        let off = stands(r, top);
        let n = 2 * count(&s);
        let line = |i: usize, x: f64| {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            (a.0 + (b.0 - a.0) * x, a.1 + (b.1 - a.1) * x)
        };
        let edges: Vec<_> = (0..4)
            .map(|i| s.edge(&|x| line(i, x), &|_| if i % 2 == 0 { off.0 } else { -off.0 } * if (i == 0) | (i == 1) | true { 1.0 } else { 0.0 }, (0.0, 1.0), n, true))
            .collect();
        let region = s.region(edges);
        let inside = |(u, v): (f64, f64)| {
            (0..4).all(|i| {
                let (a, b) = (c[i], c[(i + 1) % 4]);
                (b.0 - a.0) * (v - a.1) - (b.1 - a.1) * (u - a.0) > 0.0
            })
        };
        for _ in 0..6 {
            let (at, k) = if r.pick(3) == 0 {
                // Anywhere near its tube angles, beside it.
                ((r.of(-3.0, 3.0), v0 + r.of(-1.2, 1.2) * half_v), 1e6)
            } else {
                let i = r.pick(4);
                let x = r.of(0.03, 0.97);
                let (a, b) = (line(i, 0.0), line(i, 1.0));
                let p = line(i, x);
                let (ru, rv) = (s.rho(p.1), s.minor);
                let (tu, tv) = ((b.0 - a.0) * ru, (b.1 - a.1) * rv);
                let l = tu.hypot(tv);
                let k = r.sign() * [1.6, 3.0, 10.0, 100.0, 1e4][r.pick(5)];
                ((p.0 + k * top * tv / l / ru, p.1 - k * top * tu / l / rv), k.abs())
            };
            // Off every edge's line by a band and a half at least.
            let clear = (0..4).all(|i| {
                let (a, b) = (c[i], c[(i + 1) % 4]);
                let (ru, rv) = (s.rho(at.1), s.minor);
                let (tu, tv) = ((b.0 - a.0) * ru, (b.1 - a.1) * rv);
                ((tu * (at.1 - a.1) * rv - tv * (at.0 - a.0) * ru) / tu.hypot(tv)).abs() > 1.45 * top
            });
            if !clear || at.1 <= vlo || at.1 >= vhi || s.rho(at.1) * 0.5 < 10.0 * top { continue; }
            sum.read(&s, &region, at, inside(at), k, band, &|| {
                format!("{s:?} corners {c:?} off {off:?}")
            });
        }
    });
}

#[test]
fn review_fuzz_quads_of_a_ring() {
    quads("quads of ring tori", |r| (a_ring(r), (-PI, PI)), false);
}
#[test]
fn review_fuzz_slender_quads_of_a_ring() {
    quads("slender quads of ring tori", |r| (a_ring(r), (-PI, PI)), true);
}
#[test]
fn review_fuzz_quads_of_sheets() {
    quads(
        "quads of apples and lemons",
        |r| {
            let minor = r.log(2e-3, 100.0);
            let major = minor * r.of(0.05, 0.95) * r.sign();
            let end = (-major / minor).acos();
            let s = Surf { major, minor, sheet: true, frame: pose(r, 1.0) };
            let shy = end - r.log(1e-4, 1e-1) * end;
            (s, (-shy, shy))
        },
        false,
    );
}

/// Sampled at `Interval`, the tube angle an enclosure of a width drawn:
/// a leg from a loose foot must name no side a point of it does not have.
#[test]
fn review_loose_angles_at_interval() {
    threads("parallel legs from loose feet, Interval", |r, sum| {
        let s = a_ring(r);
        let band = a_band(r);
        let top = band.escalate();
        let v0 = tube(r);
        let (h, slope) = (0.2, r.sign() * r.log(0.1, 5.0));
        let off = stands(r, top);
        let n = count(&s);
        let edges: Vec<_> = [(0.0, false), (1.0, true)]
            .map(|(u0, forward)| s.edge(&|x| (u0 + slope * (x - v0), x), &|_| off.0, (v0 - h, v0 + h), n, forward))
            .to_vec();
        let region = s.region(edges);
        let lifted = TorusFaceRegion::on(
            Charted::record(crate::SurfaceKey::default(), &s.surface().fixture_at(geom_core::lift::Embed)),
            region.sense,
            region
                .edges
                .iter()
                .map(|e| RegionEdge {
                    edge: e.edge,
                    r#loop: e.r#loop,
                    cycle: e.cycle,
                    carrier: e.carrier.fixture_at(geom_core::lift::Embed),
                    t0: Interval::from_f64(e.t0),
                    t1: Interval::from_f64(e.t1),
                    turn: None,
                    forward: e.forward,
                    slit: e.slit,
                })
                .collect(),
        );
        let surface = lifted.charted.surface().clone();
        for _ in 0..4 {
            let v = v0 + r.of(-0.1, 0.1) * f64::from(r.pick(2) as u32);
            let wide = if r.pick(3) == 0 { 0.0 } else { r.log(1e-15, 3.0) };
            let k = r.sign() * [2.0, 30.0, 1e3, 1e6][r.pick(4)];
            let base = foot(&s, &region.edges[..1], true, v).unwrap();
            let u = base + k * top / s.rho(v);
            if (u - base).abs() > 0.5 { continue; }
            let want = k > 0.0;
            // The box's own spread moves the edge under it by slope·wide.
            let safe = slope.abs() * wide * s.rho(v) < 0.5 * k.abs() * top;
            let foot = QueryFoot::of_chart(
                &surface,
                Point2::new(Interval::from_f64(u), Interval::from_bounds(v - wide, v + wide)),
            );
            for (i, m) in [head(), 1].into_iter().enumerate() {
                MUTANT.with(|c| c.set(m));
                for forward in [true, false] {
                    let got = read_path(&lifted, foot, Path::Single { parallel: true, forward }, band).ok();
                    if (safe || i == 0) && got.is_some() && !safe {
                        sum.gained += 1;
                    }
                    if safe && sum.legs[i].note(got, want, k.abs()) && i == 0 && sum.say.len() < 12 {
                        sum.say.push(format!("WRONG v {v} ±{wide:e} k {k} {band:?} slope {slope} {s:?}"));
                    }
                }
            }
        }
    });
}

/// One placement's cost, spline edges and circle edges.
#[test]
fn review_cost() {
    let surf = Surf { major: 2.0, minor: 0.5, sheet: false, frame: pose(&mut Rng(3), 0.0) };
    let band = Band::new(1e-9, 1e-8).unwrap();
    for (name, n) in [("16 splines of 10 spans", 10), ("16 splines of 60 spans", 60)] {
        let side = |u0: f64, forward| -> Vec<_> {
            (0..8)
                .map(|i| {
                    let a = f64::from(i) * FRAC_PI_4 + 0.1;
                    surf.edge(&|x| (u0 + 0.4 * x.sin(), x), &|_| 0.0, (a, a + FRAC_PI_4), n, forward)
                })
                .collect()
        };
        let region = surf.region([side(0.0, false), side(1.0, true)].concat());
        time(name, &surf, &region, band);
    }
    let circle = |u: f64, forward| -> Vec<_> {
        let f = &surf.frame;
        let out = f.u_ref() * u.cos() + f.v_ref() * u.sin();
        let c = geom::Curve3::circle(
            f.origin() + out * surf.major,
            out.cross(f.axis()),
            geom_core::Size::fixture(surf.minor),
            out,
        );
        (0..8)
            .map(|i| {
                let a = f64::from(i) * FRAC_PI_4 + 0.1;
                RegionEdge {
                    edge: crate::EdgeKey::default(),
                    r#loop: crate::entity::LoopKey::default(),
                    cycle: 0,
                    carrier: c.clone(),
                    t0: a,
                    t1: a + FRAC_PI_4,
                    turn: crate::region::fixture_turn(a, a + FRAC_PI_4),
                    forward,
                    slit: false,
                }
            })
            .collect()
    };
    time("16 circle arcs", &surf, &surf.region([circle(0.0, false), circle(1.0, true)].concat()), band);
}
fn time(name: &str, s: &Surf, region: &TorusFaceRegion<f64>, band: Band) {
    let mut r = Rng(9);
    let at: Vec<_> = (0..150).map(|_| s.surface().eval(r.of(-PI, PI), r.of(-PI, PI))).collect();
    for m in [0, 1, 0, 1] {
        MUTANT.with(|c| c.set(m));
        let t = Instant::now();
        let none = at.iter().filter(|p| region.contains(**p, band).ok().flatten().is_none()).count();
        println!("{name} {}: {:.3} ms a placement, {none} unread", ["head", "main"][m as usize], t.elapsed().as_secs_f64() / 150.0 * 1e3);
    }
}

/// Each path's end from a station, by kind.
fn faults(surface: &geom::Surface<f64>, region: &TorusFaceRegion<f64>, (u, v): (f64, f64), band: Band) -> String {
    use crate::ray_walk::RayFault;
    let foot = QueryFoot::of_chart(surface, Point2::new(u, v));
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let both = [(true, true), (true, false), (false, true), (false, false)];
    let mut note = |name: &str, path| {
        let end = match read_path(region, foot, path, band) {
            Ok(_) => "read",
            Err(RayFault::Graze) => "graze",
            Err(RayFault::Unread) => "unread",
            Err(RayFault::InBand(_)) => "in band",
            Err(RayFault::Blocked(_)) => "blocked",
            Err(RayFault::Fatal(_)) => "fatal",
        };
        *tally.entry(format!("{name} {end}")).or_default() += 1;
    };
    for (parallel, forward) in both {
        note(if parallel { "parallel" } else { "meridian" }, Path::Single { parallel, forward });
    }
    for target in crate::region::targets(&region.edges) {
        for parallel_first in [true, false] {
            for (first_forward, then_forward) in both {
                note(
                    if parallel_first { "parallel then meridian" } else { "meridian then parallel" },
                    Path::Aimed { target, parallel_first, first_forward, then_forward },
                );
            }
        }
    }
    format!("  paths {tally:?}")
}

/// **By an equator**: named tori and faces, stations at a tube angle
/// drawn by its distance from the equator, anywhere along it. Each face
/// is one a door could hand: a strip round the whole tube (an elbow), a
/// slender patch along the equator, a patch the equator halves, a hole.
#[test]
fn review_by_an_equator() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let only: Option<usize> = std::env::var("PROBE_FACE").ok().and_then(|v| v.parse().ok());
    for (which, name) in ["strip round the tube, oblique", "strip round the tube, meridian ends", "slender patch, 2e-5 rad high", "slender patch, 2e-3 rad high", "patch 1 rad high", "outside a hole 2e-3 rad high"].into_iter().enumerate() {
        if only.is_some_and(|o| o != which) { continue; }
        for (major, minor) in [(2.0, 0.5), (0.005, 0.001), (0.005, 0.0048), (100.0, 20.0)] {
            for inner in [false, true] {
                threads(&format!("{name}, torus ({major}, {minor}), {} equator", if inner { "inner" } else { "outer" }), |r, sum| {
                    let s = Surf { major, minor, sheet: false, frame: pose(r, 1.0) };
                    let eq = if inner { PI } else { 0.0 };
                    let n = count(&s);
                    let start = r.of(0.0, TAU);
                    let (edges, f): (Vec<RegionEdge<f64>>, Box<dyn Fn(f64, f64) -> bool>) = if which < 2 {
                        let amp = if which == 0 { r.of(0.1, 0.8) } else { 1e-7 };
                        let phase = r.of(0.0, TAU);
                        let g = move |u0: f64, v: f64| u0 + amp * (v + phase).sin();
                        let side = |u0: f64, forward| -> Vec<_> {
                            (0..4).map(|i| {
                                let a = start + f64::from(i) * FRAC_PI_2;
                                s.edge(&|x| (g(u0, x), x), &|_| 0.0, (a, a + FRAC_PI_2), 2 * n, forward)
                            }).collect()
                        };
                        (
                            [side(0.0, false), side(1.2, true)].concat(),
                            Box::new(move |u, v| { let d = wrap(u - 0.6 - g(0.0, v)); d.abs() < 0.6 }),
                        )
                    } else {
                        let h = [0.0, 0.0, 1e-5, 1e-3, 0.5, 1e-3][which];
                        let (l, m) = (0.3, eq + h * r.of(-0.5, 0.5));
                        let tilt = h * r.of(-0.2, 0.2);
                        let c = [(-l, m - h), (l, m - h + tilt), (l, m + h + tilt), (-l, m + h)];
                        let edges = (0..4).map(|i| {
                            let (a, b) = (c[i], c[(i + 1) % 4]);
                            s.edge(&|x| (a.0 + (b.0 - a.0) * x, a.1 + (b.1 - a.1) * x), &|_| 0.0, (0.0, 1.0), n, which != 5)
                        }).collect();
                        (edges, Box::new(move |u, v| {
                            let u = wrap(u);
                            let mid = m + tilt * (u + l) / (2.0 * l);
                            (u.abs() < l && (v - mid).abs() < h) == (which != 5)
                        }))
                    };
                    let region = s.region(edges);
                    for _ in 0..8 {
                        let v = eq + r.sign() * r.log(1e-7, 1e-1);
                        let u = r.of(-PI, PI);
                        sum.read(&s, &region, (u, v), f(u, v), 1e6, band, &|| format!("start {start}"));
                    }
                });
            }
        }
    }
}
