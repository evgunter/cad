//! Reviewer's scratch probe: not for commit.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code)]

use std::io::Write;

use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

use super::carrier_distance::{Run, between, run_on, run_reading};
use super::cross;
use crate::curve_pair::Span;

pub(super) struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn sym(&mut self) -> f64 {
        2.0 * self.unit() - 1.0
    }
    pub fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[(self.next() % xs.len() as u64) as usize]
    }
    pub fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.sym(), self.sym(), self.sym());
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v * (1.0 / n);
            }
        }
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn hex(xs: &[f64]) -> String {
    xs.iter().map(|x| format!("{:016x}", x.to_bits())).collect::<Vec<_>>().join(",")
}

fn v3(v: Vec3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

pub(super) struct Case {
    pub surface: Surface<f64>,
    pub curve: Curve3<f64>,
    pub root: f64,
    pub end: f64,
    pub kind: u8,
    pub r: f64,
    pub slope: f64,
    pub delta: f64,
}

pub(super) fn draw(rng: &mut Rng, eps: f64, k: f64) -> Case {
    let kind = rng.pick(&[0u8, 0, 0, 1]);
    let n = rng.dir();
    let u0 = n.cross(rng.dir()).normalize();
    let far = rng.pick(&[0.0, 1.0, 30.0, 500.0]);
    let origin = Point3::new(rng.sym() * far, rng.sym() * far, rng.sym() * far);
    let frame = Frame::new(origin, n, u0);
    let r = rng.pick(&[0.01, 0.37, 1.0, 13.0, 100.0, 450.0, 900.0]);
    let radius = geom::Radius::fixture(r, Tol::witness());
    let surface = if kind == 0 {
        Surface::Cylinder { frame, radius }
    } else {
        Surface::Sphere { frame, radius }
    };
    let (n, u0) = (frame.axis(), frame.u_ref());
    let phi = rng.unit() * core::f64::consts::TAU;
    let u = u0 * phi.cos() + n.cross(u0) * phi.sin();
    let across = n.cross(u);
    let dmul = if std::env::var("REVIEW_MODE").is_ok() { rng.pick(&[-1.1 * k, -3.0 * k, -100.0 * k, -1e4, -1e6]) } else { rng.pick(&[
        0.0, 0.0, 0.5, -0.5, 0.9, -0.9, 1.1, -1.1, 5.0, -5.0, 0.9 * k, -0.9 * k, 1.1 * k,
        -1.1 * k, 100.0 * k, -100.0 * k, -1e6,
    ]) };
    let delta = dmul * eps;
    let slope = if kind == 0 {
        rng.pick(&[0.0, 1e-12, 1e-9, 1e-6, 1e-4, 1e-3, 1e-2, 1.75e-2, 0.1, 0.7, 1.0])
    } else {
        1.0
    };
    let h_axis = if kind == 0 { rng.sym() * rng.pick(&[0.0, 1.0, 200.0]) } else { 0.0 };
    let d = if kind == 0 {
        across * slope + n * (1.0 - slope * slope).sqrt()
    } else {
        let psi = rng.unit() * core::f64::consts::TAU;
        across * psi.cos() + n * psi.sin()
    };
    let dir = UnitVec3::squared(d);
    let tau0 = rng.sym() * rng.pick(&[0.0, 1.0, 50.0, 800.0]);
    let p = origin + n * h_axis + u * (r + delta);
    let q = p + dir.get() * tau0;
    let curve = Curve3::line(q, dir);
    // Parameter offsets from the nearest point at which the line stands
    // `h` over the surface.
    let s_eff = if slope > 0.0 { slope } else { 1.0 };
    let reach = |h: f64| {
        let x = (h - delta) * (2.0 * r + h + delta);
        if x > 0.0 { x.sqrt() / s_eff } else { 0.0 }
    };
    let heights = [0.0, 0.0, 0.3, 0.9, 0.99, 1.01, 1.1, 5.0, 0.9 * k, 1.1 * k, 30.0 * k];
    let mut at = |rng: &mut Rng| {
        let mode = rng.pick(&[0u8, 0, 0, 0, 1, 2]);
        let base = match mode {
            0 => reach(rng.pick(&heights) * eps) * rng.pick(&[1.0, -1.0]),
            1 => rng.sym() * rng.pick(&[1e-6, 1e-3, 1.0, 100.0]),
            _ => 0.0,
        };
        base - tau0
    };
    let ends_mode = std::env::var("REVIEW_MODE").is_ok();
    let root = at(rng);
    let end = if ends_mode {
        let jitter = rng.pick(&[0.0, 0.0, 1e-9, -1e-9, 3e-9, -3e-9, 5e-9, -5e-9, 2e-8, -2e-8, 1e-6, -1e-6]) * (eps / 1e-9);
        reach(0.0) * rng.pick(&[1.0, -1.0]) + jitter - tau0
    } else if rng.next() % 23 == 0 { root } else { at(rng) };
    Case { surface, curve, root, end, kind, r, slope, delta }
}

fn dump(name: &str, seed: u64, count: usize) {
    let (eps, k) = (band().zero(), band().escalate() / band().zero());
    let path = std::env::var("REVIEW_OUT").unwrap();
    let mut out = std::fs::File::create(format!("{path}/{name}")).unwrap();
    writeln!(out, "# eps {} k {}", hex(&[eps]), hex(&[k])).unwrap();
    let mut rng = Rng(seed);
    for i in 0..count {
        let c = draw(&mut rng, eps, k);
        let frame = c.surface.frame().unwrap();
        let line = c.curve.as_line().unwrap();
        let run = Run { root: c.root, end: c.end };
        let reading = run_reading(&c.surface, &c.curve, run, band());
        let on = run_on(&c.surface, &c.curve, run, band());
        let stays = between(&c.surface, &c.curve, (c.root, c.end), band());
        let tag = |s: String| s.split(['(', ' ', '{']).next().unwrap().to_string();
        let crossed = if c.root != c.end {
            let (lo, hi) = if c.root < c.end { (c.root, c.end) } else { (c.end, c.root) };
            match cross(&Span::new(&c.curve, (lo, hi)), &c.surface, band()) {
                Ok(found) => format!(
                    "Ok:{}:{}",
                    tag(format!("{:?}", found.pose)),
                    found
                        .meetings
                        .iter()
                        .map(|m| format!("{:?}", m.on_span).replace(' ', ""))
                        .collect::<Vec<_>>()
                        .join("+")
                ),
                Err(refused) => format!(
                    "Err:{}",
                    refused
                        .windows
                        .iter()
                        .map(|w| format!("{:?}", w.why).replace(' ', ""))
                        .collect::<Vec<_>>()
                        .join("+")
                ),
            }
        } else {
            "none".into()
        };
        writeln!(
            out,
            "{i} {} {} {} {} {} {} {} {} | {} {} {} | {}",
            c.kind,
            hex(&v3(frame.origin() - Point3::origin())),
            hex(&v3(frame.axis_unit().get())),
            hex(&[c.r]),
            hex(&v3(line.origin - Point3::origin())),
            hex(&v3(line.dir.get())),
            hex(&[c.root, c.end]),
            hex(&[c.slope, c.delta]),
            tag(format!("{reading:?}")),
            on,
            tag(format!("{stays:?}")),
            crossed,
        )
        .unwrap();
    }
}

#[test]
fn zz_review_dump() {
    let count = std::env::var("REVIEW_N").map(|n| n.parse().unwrap()).unwrap_or(20000);
    dump(&std::env::var("REVIEW_FILE").unwrap_or("runs.txt".into()), 0x9e3779b97f4a7c15, count);
}
