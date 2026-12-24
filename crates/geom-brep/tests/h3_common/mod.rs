//! Review probes (H3): random pairs in one plane, against an oracle of the
//! review's own. Not for merge.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code, clippy::disallowed_methods)]
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Frame, StoresFoot, Surface};
use geom_core::lift::Stated;
use geom_core::{Arc2, Band, Decide, Interval, Point2, Point3, Real, Size, Vec3};

use geom_brep::curve_pair::on_surface::Charted;
use geom_brep::curve_pair::{Hit, InOnePlane, MeetRefusal, MeetingKind, Meetings, SketchSpan, Span, SpanEnd, meet};
use geom_brep::keys::SurfaceKey;
use geom_brep::{SketchLine, SketchSegment};

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn u(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * ((self.next() >> 11) as f64 / (1u64 << 53) as f64)
    }
    pub fn log(&mut self, lo: f64, hi: f64) -> f64 {
        self.u(lo.ln(), hi.ln()).exp()
    }
    pub fn n(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// A conic `c + p cos t U + q sin t V`, or a line `c + t U` (`q` NaN).
/// `rev`: run about -z.
#[derive(Clone, Copy, Debug)]
pub struct Sh {
    pub kind: u8, // 0 line 1 circle 2 ellipse
    pub c: [f64; 2],
    pub p: f64,
    pub q: f64,
    pub tilt: f64,
    pub rev: bool,
    pub t: (f64, f64),
    pub whole: bool,
}
impl Sh {
    pub fn at(&self, t: f64) -> [f64; 2] {
        let (s, c) = self.tilt.sin_cos();
        if self.kind == 0 {
            return [self.c[0] + t * c, self.c[1] + t * s];
        }
        let t = if self.rev { -t } else { t };
        let (u, v) = (self.p * t.cos(), self.q * t.sin());
        [self.c[0] + u * c - v * s, self.c[1] + u * s + v * c]
    }
    pub fn d(&self, t: f64) -> [f64; 2] {
        let (s, c) = self.tilt.sin_cos();
        if self.kind == 0 {
            return [c, s];
        }
        let g = if self.rev { -1.0 } else { 1.0 };
        let t = g * t;
        let (u, v) = (-g * self.p * t.sin(), g * self.q * t.cos());
        [u * c - v * s, u * s + v * c]
    }
    /// implicit, scaled to about a distance
    pub fn g(&self, x: [f64; 2]) -> f64 {
        let (s, c) = self.tilt.sin_cos();
        let (dx, dy) = (x[0] - self.c[0], x[1] - self.c[1]);
        let (u, v) = (dx * c + dy * s, -dx * s + dy * c);
        if self.kind == 0 { v } else { (u / self.p).powi(2) + (v / self.q).powi(2) - 1.0 }
    }
    /// The parameter of a point on it, on the copy at or above t0.
    pub fn param(&self, x: [f64; 2]) -> f64 {
        let (s, c) = self.tilt.sin_cos();
        let (dx, dy) = (x[0] - self.c[0], x[1] - self.c[1]);
        let (u, v) = (dx * c + dy * s, -dx * s + dy * c);
        if self.kind == 0 { return u; }
        let t = (v / self.q).atan2(u / self.p);
        let t = if self.rev { -t } else { t };
        self.t.0 + (t - self.t.0).rem_euclid(TAU)
    }
    pub fn dist(&self, x: [f64; 2]) -> f64 {
        let far = |t: f64| { let y = self.at(t); (y[0] - x[0]).hypot(y[1] - x[1]) };
        let n = 200;
        let h = (self.t.1 - self.t.0) / n as f64;
        let mut best = f64::INFINITY;
        let mut cand: Vec<(f64, f64)> = (0..=n).map(|i| { let t = self.t.0 + h * i as f64; (far(t), t) }).collect();
        cand.push({ let p = self.param(x); if p <= self.t.1 && p >= self.t.0 { (far(p), p) } else { (f64::INFINITY, self.t.0) } });
        cand.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(f, t) in cand.iter().take(3) {
            best = best.min(f);
            let (mut lo, mut hi) = ((t - h).max(self.t.0), (t + h).min(self.t.1));
            for _ in 0..90 {
                let (p, q) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if far(p) <= far(q) { hi = q } else { lo = p }
            }
            best = best.min(far(lo));
        }
        best
    }
    pub fn curve(&self, f: &Frame<f64>) -> Curve3<f64> {
        let at = f.at_local((self.c[0], self.c[1], 0.0));
        let (s, c) = self.tilt.sin_cos();
        let u = f.u_ref() * c + f.v_ref() * s;
        if self.kind == 0 {
            let (l, _) = geom::Line::chord(at, at + u * 1e4);
            return Curve3::Line(geom::Line { origin: at, dir: l.dir });
        }
        let axis = if self.rev { -f.axis() } else { f.axis() };
        let on = Frame::new(at, axis, u);
        if self.kind == 1 {
            Curve3::Circle(geom::Circle::new(on, Size::fixture(self.p)))
        } else {
            Curve3::Ellipse(geom::Ellipse::new(on, Size::fixture(self.p), Size::fixture(self.q)))
        }
    }
    pub fn sketched<T: StoresFoot>(&self) -> Option<SketchSpan<T>> {
        let f = T::from_f64;
        let pt = |[x, y]: [f64; 2]| Point2::new(f(x), f(y));
        let (a, b) = (pt(self.at(self.t.0)), pt(self.at(self.t.1)));
        let seg = match self.kind {
            0 => SketchSegment::Line(SketchLine::through(a, b).ok()?),
            1 => SketchSegment::Arc { a, b: if self.whole { a } else { b }, arc: Arc2 { centre: pt(self.c), radius: f(self.p),
                sweep: f((self.t.1 - self.t.0) * if self.rev { -1.0 } else { 1.0 }) } },
            _ => return None,
        };
        let s = SketchSpan::of(&seg, if self.whole { a } else { b }).ok()?;
        Some(if self.whole { s.endless() } else { s })
    }
}

pub fn tilted() -> Frame<f64> {
    Frame::new(Point3::new(1e3, 700.0, -300.0), Vec3::new(1.0, 2.0, 3.0), Vec3::new(3.0, 0.0, -1.0))
}
pub fn flat() -> Frame<f64> {
    Frame::new(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0))
}

/// A meeting read back in the plane, its parameters and names.
#[derive(Clone, Debug)]
pub struct M { pub x: [f64; 2], pub z: f64, pub t: [f64; 2], pub on: [&'static str; 2], pub kind: &'static str, pub arc: Option<[(f64, f64); 2]>, pub margin: String }
pub type Got = Result<(bool, Vec<M>), String>;

fn said<T: Decide>(r: Result<Meetings<T>, MeetRefusal<T>>, sp: [&Span<'_, T>; 2], back: impl Fn(Point3<f64>) -> [f64; 3]) -> Got {
    let m = r.map_err(|e| format!("{:?}", e.fault).chars().take(420).collect::<String>())?;
    let mid = |x: T| x.middle().unwrap_or(f64::NAN);
    let nm = |h: Hit<T>| match h { Hit::On { .. } => "on", Hit::End(SpanEnd::Start) => "start", Hit::End(SpanEnd::Stop) => "stop" };
    Ok((m.shared.is_some(), m.points.iter().map(|p| {
        let y = back(Point3::new(mid(p.point.x), mid(p.point.y), mid(p.point.z)));
        let (kind, arc) = match &p.kind {
            MeetingKind::Crossing => ("crossing", None),
            MeetingKind::Touch { arc, .. } => ("touch", Some(arc.ends.map(|(s, t)| (mid(s), mid(t))))),
            MeetingKind::AtEnd => ("end", None), MeetingKind::Along => ("along", None), MeetingKind::Undecided => ("undecided", None),
        };
        M { x: [y[0], y[1]], z: y[2], t: [mid(sp[0].at(p.on_a)), mid(sp[1].at(p.on_b))], on: [nm(p.on_a), nm(p.on_b)], kind, arc,
            margin: format!("{:?} {:?}", p.on_a, p.on_b) }
    }).collect()))
}

/// the door on a record, and `meet`
pub fn on_record<T: StoresFoot>(pair: [Sh; 2], fr: &Frame<f64>, band: Band, lift: bool) -> [Option<Got>; 2] {
    let l = T::from_f64;
    let cv = pair.map(|s| s.curve(fr).fixture_at(Stated(l)));
    let sp: Vec<Span<'_, T>> = (0..2).map(|k| {
        let s = Span::new(&cv[k], (l(pair[k].t.0), l(pair[k].t.1)));
        if pair[k].whole { return s.endless(); }
        let v = |t: f64| { let x = pair[k].at(t); let q = fr.at_local((x[0], x[1], 0.0)); Point3::new(l(q.x), l(q.y), l(q.z)) };
        s.joined(SpanEnd::Start, v(pair[k].t.0), band).joined(SpanEnd::Stop, v(pair[k].t.1), band)
    }).collect();
    let key = SurfaceKey::default();
    let rec = Charted::record(key, &Surface::Plane { frame: fr.fixture_at(l) });
    let back = |q: Point3<f64>| { let d = q - fr.origin(); [d.dot(fr.u_ref()), d.dot(fr.v_ref()), d.dot(fr.axis())] };
    let held = InOnePlane::on_record(&rec, [(key, sp[0]), (key, sp[1])]).unwrap();
    [Some(said(held.meet(band), [&sp[0], &sp[1]], back)), lift.then(|| said(meet(&sp[0], &sp[1], band), [&sp[0], &sp[1]], back))]
}

/// meetings' parameters are mapped to the caller's by adding t0
pub fn in_sketch<T: StoresFoot>(pair: [Sh; 2], band: Band) -> Option<Got> {
    let (a, b) = (pair[0].sketched::<T>()?, pair[1].sketched::<T>()?);
    let r = InOnePlane::in_sketch(a, b).meet(band);
    let cv = pair.map(|s| s.curve(&flat()).fixture_at(Stated(T::from_f64)));
    let l = T::from_f64;
    let sp: Vec<Span<'_, T>> = (0..2).map(|k| Span::new(&cv[k], (l(0.0), l(pair[k].t.1 - pair[k].t.0)))).collect();
    let mut g = said(r, [&sp[0], &sp[1]], |q| [q.x, q.y, q.z]);
    if let Ok((_, ms)) = &mut g { for m in ms { for k in 0..2 { m.t[k] += pair[k].t.0; if let Some(a) = &mut m.arc { for e in a { if k == 0 { e.0 += pair[0].t.0 } else { e.1 += pair[1].t.0 } } } } } }
    Some(g)
}

