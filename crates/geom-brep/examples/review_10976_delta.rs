//! Delta review of PR 10976: `foot` against a wall point solved for, and `rides`
//! and `pose` of a conic against an elliptic wall held to a dense sampling.
//! `review_10976_delta <foot|conic|interval> <seed> <count>`
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, missing_docs)]
use geom::{Curve3, Ellipse, Frame, SectionAxes, Surface};
use geom_brep::curve_face::carrier_distance::foot;
use geom_brep::curve_face::conic_elliptic::rides;
use geom_brep::curve_face::{Pose, pose};
use geom_brep::curve_pair::Span;
use geom_core::{Band, Interval, Point3, Real, Size, Tol, Vec3};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
struct Rng(u64);
impl Rng {
    fn new(s: u64) -> Self { let mut r = Rng(s.wrapping_mul(0x9E3779B97F4A7C15) | 1); for _ in 0..8 { r.u(); } r }
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn l(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
    fn n(&mut self, k: usize) -> usize { (self.u() * k as f64) as usize % k }
    fn s(&mut self) -> f64 { if self.u() < 0.5 { -1.0 } else { 1.0 } }
    fn dir(&mut self) -> Vec3<f64> { loop { let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0)); let n = v.norm(); if n > 0.1 && n < 1.0 { return v * (1.0 / n); } } }
}
#[derive(Clone, Copy, Debug)]
struct Wall { f: Frame<f64>, a: f64, b: f64 }
impl Wall {
    fn random(rng: &mut Rng, s: f64) -> Self { let k = if rng.n(4) == 0 { rng.r(1.01, 1.3) } else { rng.l(1.01, 100.0) }; let (a, b) = if rng.n(2) == 0 { (s * k, s) } else { (s, s * k) }; let n = rng.dir(); let mut u = rng.dir(); u = (u - n * n.dot(u)).normalize(); let o = if rng.n(2) == 0 { Vec3::new(0.0, 0.0, 0.0) } else { rng.dir() * (3.0 * s) }; Wall { f: Frame::new(Point3::origin() + o, n, u), a, b } }
    fn surface(&self) -> Surface<f64> { Surface::EllipticCylinder { frame: self.f, section: SectionAxes::fixture(self.a, self.b, Tol::witness()) } }
    fn put(&self, x: f64, y: f64, z: f64) -> Point3<f64> { self.f.origin() + self.f.u_ref() * x + self.f.v_ref() * y + self.f.axis() * z }
    fn plane(&self, p: Point3<f64>) -> (f64, f64) { let e = p - self.f.origin(); (e.dot(self.f.u_ref()), e.dot(self.f.v_ref())) }
    /// The signed distance of a section point and the nearest wall point: the
    /// foot's Lagrange root on the arc of the point's quadrant, bracketed.
    fn near(&self, x: f64, y: f64) -> (f64, f64, f64) {
        let (sx, sy) = (x.signum(), y.signum()); let (x, y, a, b, turned) = if self.a >= self.b { (x.abs(), y.abs(), self.a, self.b, false) } else { (y.abs(), x.abs(), self.b, self.a, true) };
        // Scaled by the shorter semi-axis.
        let (px, py, r) = (x / b, y / b, a / b); let g = |t: f64| (r * px / (t + r * r)).powi(2) + (py / (t + 1.0)).powi(2) - 1.0;
        let out = (px / r).powi(2) + py * py > 1.0; let (mut lo, mut hi) = if out { (0.0, r * px.hypot(py)) } else { (py - 1.0, 0.0) };
        let (fx, fy);
        if !out && (py == 0.0 || g(lo.max(-1.0 + 1e-300)) < 0.0) && r * px < (r * r - 1.0) { let c = r * r * px / (r * r - 1.0); fx = c; fy = (1.0 - (c / r).powi(2)).max(0.0).sqrt(); }
        else { for _ in 0..200 { let m = 0.5 * (lo + hi); if g(m) > 0.0 { lo = m } else { hi = m } } let t = 0.5 * (lo + hi); fx = r * r * px / (t + r * r); fy = if t + 1.0 > 0.1 { py / (t + 1.0) } else { ((1.0 - fx / r) * (1.0 + fx / r)).max(0.0).sqrt() };
            let d = if t + 1.0 > 0.1 { t.abs() * (px / (t + r * r)).hypot(py / (t + 1.0)) } else { (px - fx).hypot(py - fy) }; let (u, v) = if turned { (fy, fx) } else { (fx, fy) }; return ((if out { d } else { -d }) * b, u * b * sx, v * b * sy); }
        let d = (px - fx).hypot(py - fy); let (u, v) = if turned { (fy, fx) } else { (fx, fy) }; ((if out { d } else { -d }) * b, u * b * sx, v * b * sy)
    }
    fn dist(&self, p: Point3<f64>) -> f64 { let (x, y) = self.plane(p); self.near(x, y).0 }
    fn rho(&self) -> f64 { self.a.min(self.b).powi(2) / self.a.max(self.b) }
}
/// The ellipse of two conjugate semi-diameters about `c`.
fn conic(c: Point3<f64>, p: Vec3<f64>, q: Vec3<f64>) -> Curve3<f64> { let t = 0.5 * (2.0 * p.dot(q)).atan2(p.dot(p) - q.dot(q)); let (u, v) = (p * t.cos() + q * t.sin(), q * t.cos() - p * t.sin()); Curve3::Ellipse(Ellipse::new(Frame::new(c, u.cross(v).normalize(), u.normalize()), Size::fixture(u.norm()), Size::fixture(v.norm()))) }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (mode, seed, count) = (a[1].as_str(), a[2].parse::<u64>().unwrap(), a[3].parse::<usize>().unwrap());
    let tol = Tol::witness(); let band = Band::linear(tol).unwrap(); let (eps, esc) = (band.zero(), band.escalate()); let rng = &mut Rng::new(seed);
    let mut tally: BTreeMap<String, (usize, String)> = BTreeMap::new(); let mut note = |k: &str, w: String| { let e = tally.entry(k.to_string()).or_insert((0, w)); e.0 += 1; };
    // The oracle against a dense sampling of the section.
    for _ in 0..300 { let w = Wall::random(rng, 1.0); let (x, y) = (rng.r(-2.0, 2.0) * w.a, rng.r(-2.0, 2.0) * w.b); let mut best = f64::MAX; for i in 0..100_000 { let t = i as f64 * TAU / 1e5; best = best.min((w.a * t.cos() - x).hypot(w.b * t.sin() - y)); } let d = w.near(x, y).0.abs(); let step = w.a.max(w.b) * TAU / 1e5; if (best - d) < -1e-9 || best - d > step * step / (2.0 * best.max(step)) + 1e-9 { note("ORACLE off", format!("{w:?} ({x},{y}) {d} sampled {best}")); } }
    match mode {
        "foot" => { let mut least_ratio = (f64::MAX, String::new()); let mut worst = [0.0f64; 4];
            for _ in 0..count { let s = [1e-6, 1e-3, 1.0, 1.0, 1e3][rng.n(5)]; let w = Wall::random(rng, s); let (long, rho) = (w.a.max(w.b), w.rho()); let t = match rng.n(4) { 0 => [0.0, 0.5 * PI, PI, 1.5 * PI][rng.n(4)] + rng.s() * rng.l(1e-9, 0.3), _ => rng.r(0.0, TAU) };
                let (c, sn) = (t.cos(), t.sin()); let mut n = (c / w.a, sn / w.b); let l = n.0.hypot(n.1); n = (n.0 / l, n.1 / l); let bend = (w.a * w.b).powi(2) * l.powi(3); let on = |o: f64| (w.a * c + n.0 * o, w.b * sn + n.1 * o);
                let kind = ["within half the reach", "on the wall", "near the evolute", "near the axis", "on the long axis", "far outside", "a little outside", "anywhere inside", "on the axis"][rng.n(9)];
                let (x, y) = match kind { "within half the reach" => on(rng.r(-0.5, 0.5) * rho), "on the wall" => on(rng.s() * rng.l(1e-14, 1e-6) * rho), "near the evolute" => on(-bend * (1.0 + rng.s() * rng.l(1e-12, 0.3))), "near the axis" => (rng.s() * rng.l(1e-12, 0.1) * long, rng.s() * rng.l(1e-12, 0.1) * long), "on the long axis" => { let k = rng.r(-1.2, 1.2) * long; if w.a > w.b { (k, 0.0) } else { (0.0, k) } } "far outside" => on(rng.l(0.5 * rho, 1e3 * long)), "a little outside" => on(rng.r(0.0, 3.0) * rho), "anywhere inside" => { let k = rng.u().sqrt(); (w.a * c * k, w.b * sn * k) } _ => (0.0, 0.0) };
                let q = w.put(x, y, rng.r(-2.0, 2.0) * s); let (x, y) = w.plane(q); let (d, fx, fy) = w.near(x, y); let got = foot(&w.surface(), q).unwrap();
                let slack = 2e-14 * (long + x.hypot(y) + 6.0 * s) + 1e-300; let say = || format!("{w:?} at ({x:e}, {y:e}): d {d:e}, foot ({fx:e},{fy:e}), got {got:?}");
                if !got.least.is_finite() || !got.most.is_finite() { note(&format!("{kind}: a length is not finite"), say()); continue; }
                if d.abs() > slack && got.least.abs() > slack && got.least.signum() != d.signum() { note(&format!("{kind}: WRONG SIDE"), say()); }
                if got.least.abs() > d.abs() * (1.0 + 1e-9) + slack { note(&format!("{kind}: LEAST over the distance"), say()); worst[0] = worst[0].max((got.least.abs() - d.abs()) / d.abs().max(slack)); }
                if got.most < d.abs() * (1.0 - 1e-9) - slack { note(&format!("{kind}: MOST under the distance"), say()); }
                if d.abs() > 1e3 * slack { let r = got.least.abs() / d.abs(); if r < least_ratio.0 { least_ratio = (r, say()); } }
                let (gx, gy) = w.plane(got.foot); if got.foot.x.is_finite() { if w.near(gx, gy).0.abs() > 4.0 * slack { note(&format!("{kind}: the foot is off the wall"), say()); } if ((q - got.foot).norm() - ((got.foot - w.f.origin()).dot(w.f.axis()) - (q - w.f.origin()).dot(w.f.axis())).abs()).abs() > got.most * (1.0 + 1e-9) + 4.0 * slack { note(&format!("{kind}: most is less than |q - foot|"), say()); } } else { note(&format!("{kind}: no foot"), say()); }
                if d.abs() < 0.4999 * rho { let e = (got.least - d).abs().max((got.most - d.abs()).abs()); worst[1] = worst[1].max((e - slack) / rho); if e > slack + 1e-9 * rho { note(&format!("{kind}: inexact within half the reach"), say()); } let mut m = (fx / (w.a * w.a), fy / (w.b * w.b)); let k = m.0.hypot(m.1); m = (m.0 / k, m.1 / k); let g = (got.normal.dot(w.f.u_ref()), got.normal.dot(w.f.v_ref())); let e = (g.0 - m.0).hypot(g.1 - m.1); worst[2] = worst[2].max(e - slack / rho); if e > 1e-7 + 10.0 * slack / rho { note(&format!("{kind}: the normal within half the reach"), format!("{} wants {m:?}", say())); } }
                note(&format!("read: {kind}"), String::new()); }
            println!("worst least over: {:e}; within half the reach: length {:e} rho, normal {:e}; the least floor is {:e} of the distance: {}", worst[0], worst[1], worst[2], least_ratio.0, least_ratio.1); }
        "conic" => { let (mut held, mut tight) = (0usize, 0.0f64);
            for _ in 0..count { let s = [1e-2, 1.0, 1.0, 1.0, 10.0][rng.n(5)]; let w = Wall::random(rng, s); let (x0, y0) = (w.f.u_ref(), w.f.v_ref()); let k = [0.0, 0.3, 0.9, 1.1, 3.0, 9.0, 11.0, 15.0, 40.0, 1e3][rng.n(10)] * eps * rng.s(); let lean = |rng: &mut Rng| match rng.n(4) { 0 => (0.0, 0.0), 1 => (rng.s() * rng.l(1e-9, 1e-2), rng.s() * rng.l(1e-9, 1e-2)), _ => (rng.r(-2.0, 2.0), rng.r(-2.0, 2.0)) };
                let kind = ["the wall's section, moved", "the section, swollen", "the section, tilted", "a random conic at a clearance", "a circle across", "coaxial circle", "in a plane along the axis"][rng.n(7)];
                let (tx, ty) = lean(rng); let z = w.f.axis(); let c0 = w.put(0.0, 0.0, rng.r(-1.0, 1.0) * s); let (p, q) = (x0 * w.a + z * (tx * w.a), y0 * w.b + z * (ty * w.b));
                let base = match kind { "the wall's section, moved" => conic(c0 + x0 * (k * rng.r(-1.0, 1.0)) + y0 * k, p, q), "the section, swollen" => conic(c0, p * (1.0 + k / w.a), q * (1.0 + rng.r(-1.0, 1.0) * k / w.b)), "the section, tilted" => { let t = k / w.a.max(w.b); conic(c0, p + y0 * (t * w.a), q) } "coaxial circle" => conic(c0, x0 * w.a.max(w.b), y0 * w.a.max(w.b)), "in a plane along the axis" => { let r = rng.l(0.05, 3.0) * s; let t = rng.r(0.0, TAU); conic(w.put(w.a * t.cos() * rng.r(0.0, 2.5), w.b * t.sin() * rng.r(0.0, 2.5), 0.0), z * r, (x0 * rng.r(-1.0, 1.0) + y0 * rng.r(-1.0, 1.0)).normalize() * (r * rng.r(0.2, 1.0))) } _ => { let r = rng.l(0.05, 3.0) * [w.a, w.b][rng.n(2)]; let u = rng.dir(); let mut v = rng.dir(); v = (v - u * u.dot(v)).normalize(); let t = rng.r(0.0, TAU); let m = rng.r(0.0, 3.0); conic(w.put(w.a * t.cos() * m, w.b * t.sin() * m, 0.0), u * r, v * (r * if rng.n(2) == 0 { 1.0 } else { rng.l(0.05, 1.0) })) } };
                let whole = rng.n(3) == 0; let t0 = rng.r(-PI, PI); let span = if whole { (t0, t0 + TAU) } else { (t0, t0 + rng.l(1e-3, 6.0)) };
                // The extremes of the signed distance: samples, then closed on.
                let ext = |c: &Curve3<f64>| { let at = |t: f64| w.dist(c.eval(t)); let n = 400; let h = (span.1 - span.0) / n as f64; let v: Vec<f64> = (0..=n).map(|i| at(span.0 + h * i as f64)).collect(); [1.0, -1.0].map(|way| { let mut best = (f64::MAX, 0.0); for i in 0..=n { let here = way * v[i]; if (i == 0 || here <= way * v[i - 1]) && (i == n || here <= way * v[i + 1]) { let (mut lo, mut hi) = (span.0 + h * i.saturating_sub(1) as f64, span.0 + h * (i + 1).min(n) as f64); for _ in 0..60 { let (p, q) = (lo + 0.382 * (hi - lo), lo + 0.618 * (hi - lo)); if way * at(p) < way * at(q) { hi = q } else { lo = p } } let t = 0.5 * (lo + hi); for (x, t) in [(way * at(t), t), (here, span.0 + h * i as f64)] { if x < best.0 { best = (x, t); } } } } (way * best.0, best.1) }) };
                let mut c = base; if kind == "a random conic at a clearance" { let [(lo, tl), (hi, th)] = ext(&c); let (d, t) = if lo > 0.0 { (lo, tl) } else if hi < 0.0 { (hi, th) } else { (0.0, 0.0) }; if d != 0.0 { let p = c.eval(t); let (x, y) = w.plane(p); let (_, fx, fy) = w.near(x, y); let n = (p - (p + x0 * (fx - x) + y0 * (fy - y))).normalize(); let want = d.signum() * k.abs().max(0.2 * eps); let Curve3::Ellipse(e) = c else { unreachable!() }; let m = n * (want * d.signum() - d.abs()); c = Curve3::Ellipse(Ellipse::new(Frame::new(e.frame().origin() + m, e.frame().axis(), e.frame().u_ref()), Size::fixture(e.semi_u()), Size::fixture(e.semi_v()))); } }
                let [(lo, _), (hi, _)] = ext(&c); let sup = hi.abs().max(lo.abs()); let inf = if lo > 0.0 { lo } else if hi < 0.0 { -hi } else { 0.0 }; let rounding = 1e-14 * (w.a.max(w.b) + 6.0 * s); let sp = Span::new(&c, span); let surface = w.surface();
                let say = || format!("{w:?} span {span:?} in [{lo:e}, {hi:e}] {c:?}"); held += 1;
                match rides(&sp, &surface, band) { Ok(Some(_)) => { if sup > eps * 1.001 + rounding { note(&format!("rides ON, {} : {kind}", if sup > esc { "FALSE past K eps" } else { "past eps, in the gap" }), format!("sup {sup:e} {}", say())); } else { note("rides on, right", String::new()); } } Ok(None) => if sup < esc * 0.999 - rounding { note(&format!("rides OFF within K eps: {kind}"), format!("sup {sup:e} {}", say())); } else { note("rides off, right", String::new()); }, Err(e) => { let k = format!("{e:?}").chars().take_while(|c| c.is_alphabetic()).collect::<String>(); note(&format!("rides refuses {k}{}", if sup > 2.0 * esc { " though off" } else if sup < 0.5 * eps { " though on" } else { ", in band" }), say()); } }
                match pose(&sp, &surface, band) { Ok(Pose::Apart) => if inf < esc * (1.0 - 1e-6) - rounding { note(&format!("pose APART, FALSE: {kind}"), format!("inf {inf:e} {}", say())); } else { note("pose apart, right", String::new()); tight = tight.max(esc / inf); }, Ok(Pose::Lies(_)) => if sup > eps * 1.001 + rounding { note(&format!("pose LIES, FALSE: {kind}"), format!("sup {sup:e} {}", say())); } else { note("pose lies, right", String::new()); }, Ok(p) => note("pose another", format!("{p:?} {}", say())), Err(e) => { let r = inf / esc; note(&format!("pose refuses, {}", if r > 1.5 { "though clear past 1.5 K eps" } else if inf == 0.0 { "it meets the wall" } else { "within 1.5 K eps" }), format!("inf {inf:e} {:?} {}", e.why, say())); } } }
            println!("{held} conics; the nearest read apart stands {:.6} K eps off", 1.0 / tight); }
        _ => { // Boxes: a wall and a circle each a box of centres; members at the corners and inside.
            for _ in 0..count { let s = 1.0; let mut w = Wall::random(rng, s); w.f = Frame::new(Point3::origin(), w.f.axis(), w.f.u_ref()); let r = rng.l(0.05, 2.0); let u = rng.dir(); let mut v = rng.dir(); v = (v - u * u.dot(v)).normalize(); let t = rng.r(0.0, TAU); let m = rng.r(0.0, 2.5); let o = w.put(w.a * t.cos() * m, w.b * t.sin() * m, 0.0); let wide = rng.l(1e-13, 1e-2); let iv = |x: f64, w: f64| Interval::from_bounds(x - w, x + w); let pt = |x: f64| Interval::from_f64(x);
                let vec = |v: Vec3<f64>| Vec3::new(pt(v.x), pt(v.y), pt(v.z)); let wall: Surface<Interval> = Surface::EllipticCylinder { frame: Frame::new(Point3::new(pt(0.0), pt(0.0), pt(0.0)), vec(w.f.axis()), vec(w.f.u_ref())), section: SectionAxes::fixture(pt(w.a), pt(w.b), tol) };
                let n = u.cross(v); let c = Curve3::circle(Point3::new(iv(o.x, wide), iv(o.y, wide), iv(o.z, wide)), vec(n), Size::fixture(pt(r)), vec(u)); let span = (0.0, rng.r(0.3, TAU)); let sp = Span::new(&c, (pt(span.0), pt(span.1)));
                let got = pose(&sp, &wall, band); let member = |rng: &mut Rng, corner: bool| { let mut e = || if corner { rng.s() * wide } else { rng.r(-wide, wide) }; Curve3::circle(Point3::new(o.x + e(), o.y + e(), o.z + e()), n, Size::fixture(r), u) };
                let mut inf = f64::MAX; let mut sides = (false, false); let mut sup = 0.0f64; for i in 0..14 { let m = member(rng, i % 2 == 0); for j in 0..=300 { let d = w.dist(m.eval(span.0 + (span.1 - span.0) * j as f64 / 300.0)); inf = inf.min(d.abs()); sup = sup.max(d.abs()); if d > 0.0 { sides.0 = true } else { sides.1 = true } } } if sides.0 && sides.1 { inf = 0.0; }
                match got { Ok(Pose::Apart) => if inf < esc * 0.999 { note("boxed APART, FALSE of a member", format!("wide {wide:e} inf {inf:e} {w:?} {c:?}")); } else { note("boxed apart, right", String::new()); }, Ok(Pose::Lies(_)) => if sup > eps * 1.001 { note("boxed LIES, FALSE of a member", format!("{w:?}")); }, Ok(_) => note("boxed another", String::new()), Err(_) => note(if inf > 20.0 * wide + 100.0 * esc { "boxed refuses though well clear" } else { "boxed refuses" }, format!("wide {wide:e} inf {inf:e} {w:?}")) } } }
    }
    println!("== {mode} seed {seed} eps {eps:e}"); let mut t: Vec<_> = tally.into_iter().collect(); t.sort_by_key(|x| std::cmp::Reverse(x.1.0)); for (k, (n, w)) in t { println!("{n:8} {k}"); if !w.is_empty() { println!("           {}", w.chars().take(620).collect::<String>()); } }
}
