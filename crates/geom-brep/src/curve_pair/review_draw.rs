//! Review draws, shared by the probes. Not for merge.
#![allow(clippy::all, clippy::pedantic, unused)]
use geom::{Circle, Curve3, Ellipse, Frame, Line};
use geom_core::*;
use std::f64::consts::{PI, TAU};

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    pub fn u(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
    }
    pub fn lg(&mut self, lo: f64, hi: f64) -> f64 {
        self.u(lo.ln(), hi.ln()).exp()
    }
    pub fn n(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Drawn: exact in-plane curve of my own, evaluated independently.
#[derive(Clone, Copy, Debug)]
pub enum D {
    // point, dir angle, params
    L([f64; 2], f64, (f64, f64)),
    // centre, semi-axes, tilt, params, ccw
    C([f64; 2], f64, f64, (f64, f64), bool),
    E([f64; 2], (f64, f64), f64, (f64, f64), bool),
}
impl D {
    pub fn at(&self, t: f64) -> [f64; 2] {
        match *self {
            D::L([x, y], d, _) => [x + t * d.cos(), y + t * d.sin()],
            D::C(c, r, ph, _, w) => D::E(c, (r, r), ph, (0., 0.), w).at(t),
            D::E([x, y], (a, b), ph, _, w) => {
                let (u, v) = (a * t.cos(), if w { b } else { -b } * t.sin());
                [x + u * ph.cos() - v * ph.sin(), y + u * ph.sin() + v * ph.cos()]
            }
        }
    }
    pub fn span(&self) -> (f64, f64) {
        match *self {
            D::L(_, _, s) | D::C(_, _, _, s, _) | D::E(_, _, _, s, _) => s,
        }
    }
    pub fn set(&mut self, n: (f64, f64)) {
        match self {
            D::L(_, _, s) | D::C(_, _, _, s, _) | D::E(_, _, _, s, _) => *s = n,
        }
    }
    pub fn mv(&mut self, by: [f64; 2]) {
        match self {
            D::L(p, _, _) | D::C(p, _, _, _, _) | D::E(p, _, _, _, _) => {
                p[0] += by[0];
                p[1] += by[1];
            }
        }
    }
    /// implicit function and own param
    pub fn imp(&self, q: [f64; 2]) -> (f64, f64) {
        match *self {
            D::L([x, y], d, _) => {
                let (u, v) = (q[0] - x, q[1] - y);
                (-u * d.sin() + v * d.cos(), u * d.cos() + v * d.sin())
            }
            D::C(c, r, ph, s, w) => D::E(c, (r, r), ph, s, w).imp(q),
            D::E([x, y], (a, b), ph, _, w) => {
                let (u, v) = (q[0] - x, q[1] - y);
                let (p, z) = (u * ph.cos() + v * ph.sin(), -u * ph.sin() + v * ph.cos());
                let z = if w { z } else { -z };
                ((p / a).powi(2) + (z / b).powi(2) - 1.0, (z / b).atan2(p / a))
            }
        }
    }
    pub fn curve(&self, f: &Frame<f64>) -> Curve3<f64> {
        let at = |[x, y]: [f64; 2]| f.at_local((x, y, 0.0));
        let dir = |t: f64| f.u_ref() * t.cos() + f.v_ref() * t.sin();
        match *self {
            D::L(p, d, _) => Curve3::Line(Line { origin: at(p), dir: Frame::new(at(p), f.axis(), dir(d)).u_ref_unit() }),
            D::C(c, r, ph, _, w) => Curve3::Circle(Circle::new(
                Frame::new(at(c), f.axis() * if w { 1. } else { -1. }, dir(ph)),
                Size::fixture(r),
            )),
            D::E(c, (a, b), ph, _, w) => Curve3::Ellipse(Ellipse::new(
                Frame::new(at(c), f.axis() * if w { 1. } else { -1. }, dir(ph)),
                Size::fixture(a),
                Size::fixture(b),
            )),
        }
    }
    /// contains param (mod period), margin rad/metre
    pub fn holds(&self, t: f64) -> (bool, f64) {
        let (t0, t1) = self.span();
        if let D::L(..) = self {
            return (t > t0 && t < t1, (t - t0).abs().min((t - t1).abs()));
        }
        let k = (t - t0).rem_euclid(TAU);
        let w = t1 - t0;
        let edge = k.min(TAU - k).min((k - w).abs());
        (k < w, edge)
    }
}

/// all transversal crossings by dense sampling, my oracle.
pub fn oracle(a: &D, b: &D) -> Vec<(f64, f64, [f64; 2])> {
    let (t0, t1) = a.span();
    let n = 6000;
    let f = |t: f64| b.imp(a.at(t)).0;
    let mut out = vec![];
    let mut p = f(t0);
    for i in 1..=n {
        let (lo, hi) = (
            t0 + (t1 - t0) * (i - 1) as f64 / n as f64,
            t0 + (t1 - t0) * i as f64 / n as f64,
        );
        let q = f(hi);
        if (p <= 0.0) != (q <= 0.0) {
            let (mut l, mut h) = (lo, hi);
            for _ in 0..80 {
                let m = 0.5 * (l + h);
                if (f(m) <= 0.0) == (p <= 0.0) { l = m } else { h = m }
            }
            let t = 0.5 * (l + h);
            let pt = a.at(t);
            let tb = b.imp(pt).1;
            if b.holds(tb).0 {
                out.push((t, tb, pt));
            }
        }
        p = q;
    }
    out
}

pub fn frame(k: u64) -> Frame<f64> {
    match k {
        0 => Frame::new(Point3::origin(), Vec3::new(0., 0., 1.), Vec3::new(1., 0., 0.)),
        1 => Frame::new(Point3::new(1e3, 700., -300.), Vec3::new(1., 2., 3.), Vec3::new(3., 0., -1.)),
        _ => Frame::new(Point3::new(-3., 7., 11.), Vec3::new(-2., 0.3, -1.), Vec3::new(0.1, 1., 0.1)),
    }
}

pub fn draw(r: &mut Rng, kind: u64, aspect: f64) -> D {
    let c = [r.u(-1., 1.), r.u(-1., 1.)];
    let ph = r.u(-PI, PI);
    let w = r.n(2) == 0;
    let turns = [0., 0., 0., 1., -1., 3., -7.][r.n(7) as usize] * TAU;
    let sweep = match r.n(5) { 0 => TAU, 1 => TAU * (1. - 1e-3), _ => r.lg(0.02, 6.) };
    let s0 = r.u(-PI, PI) + turns;
    match kind {
        0 => { let o = if r.n(4) == 0 { r.u(-300., 300.) } else { r.u(-2., 2.) }; D::L(c, ph, (o, o + r.lg(0.01, 6.))) }
        1 => D::C(c, r.lg(0.1, 10.), ph, (s0, s0 + sweep), w),
        _ => { let a = r.lg(0.2, 5.); D::E(c, (a, a / r.lg(1.05, aspect)), ph, (s0, s0 + sweep), w) }
    }
}

/// Build b through a point of a.
pub fn pair(r: &mut Rng, ka: u64, kb: u64, aspect: f64) -> (D, D) {
    let a = draw(r, ka, aspect);
    let mut b = draw(r, kb, aspect);
    let pick = |r: &mut Rng, s: (f64, f64)| {
        let w = s.1 - s.0;
        match r.n(4) { 0 => s.0 + w * r.lg(1e-5, 1e-2), 1 => s.1 - w * r.lg(1e-5, 1e-2), _ => s.0 + w * r.u(0., 1.) }
    };
    let (ta, tb) = (pick(r, a.span()), pick(r, b.span()));
    let (p, q) = (a.at(ta), b.at(tb));
    b.mv([p[0] - q[0], p[1] - q[1]]);
    (a, b)
}

