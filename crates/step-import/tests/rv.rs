//! Review probes for PR 10461 (not for merge).
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unused)]
mod common;
use std::panic::{AssertUnwindSafe, catch_unwind};
use geom_brep::recourse::Reading;
use geom_core::{Affine3, Band, Point2, Point3, Tol, UnitVec3, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::splitting::{SplitPart, SplitPlane, split};
use topo::{AtRestBody, Body, SolidContainment};

pub fn fine() -> usize { std::env::var("RV_FINE").ok().and_then(|s| s.parse().ok()).unwrap_or(1) }
pub fn tol() -> Tol { Tol::witness() }
pub fn band() -> Band { Band::linear(tol()).unwrap() }
type Iv = Vec<(f64, f64)>;

/// A solid the oracle reads: z-intervals over (x, y), with breakpoints.
#[derive(Clone)]
pub enum S {
    /// Solid of revolution about y: polyline of (r, y), y ascending.
    Rev(Vec<(f64, f64)>),
    Box([(f64, f64); 3]),
    /// Cylinder along z: centre, r, z range.
    CylZ(f64, f64, f64, (f64, f64)),
    Ball([f64; 3], f64),
    /// {a·p <= b}
    Half([f64; 3], f64),
    And(Box<S>, Box<S>),
    Or(Box<S>, Box<S>),
    Sub(Box<S>, Box<S>),
}
const BIG: f64 = 1e3;
fn and(a: &Iv, b: &Iv) -> Iv {
    let mut o = vec![];
    for x in a { for y in b { let (l, h) = (x.0.max(y.0), x.1.min(y.1)); if h > l { o.push((l, h)); } } }
    o.sort_by(|p, q| p.0.total_cmp(&q.0)); o
}
fn not(a: &Iv) -> Iv {
    let mut o = vec![]; let mut at = -BIG;
    let mut a = a.clone(); a.sort_by(|p, q| p.0.total_cmp(&q.0));
    for x in &a { if x.0 > at { o.push((at, x.0)); } at = at.max(x.1); }
    if at < BIG { o.push((at, BIG)); } o
}
impl S {
    pub fn or(self, b: S) -> S { S::Or(Box::new(self), Box::new(b)) }
    pub fn sub(self, b: S) -> S { S::Sub(Box::new(self), Box::new(b)) }
    pub fn and(self, b: S) -> S { S::And(Box::new(self), Box::new(b)) }
    fn iv(&self, x: f64, y: f64) -> Iv {
        match self {
            S::Rev(p) => { let r = rad(p, y); if r > x.abs() { let h = (r * r - x * x).sqrt(); vec![(-h, h)] } else { vec![] } }
            S::Box(b) => if x > b[0].0 && x < b[0].1 && y > b[1].0 && y < b[1].1 { vec![b[2]] } else { vec![] },
            S::CylZ(cx, cy, r, z) => if (x - cx).hypot(y - cy) < *r { vec![*z] } else { vec![] },
            S::Ball(c, r) => { let h = r * r - (x - c[0]).powi(2) - (y - c[1]).powi(2); if h > 0.0 { vec![(c[2] - h.sqrt(), c[2] + h.sqrt())] } else { vec![] } }
            S::Half(a, b) => { let rest = b - a[0] * x - a[1] * y;
                if a[2].abs() < 1e-14 { if rest > 0.0 { vec![(-BIG, BIG)] } else { vec![] } }
                else if a[2] > 0.0 { vec![(-BIG, (rest / a[2]).clamp(-BIG, BIG))] } else { vec![((rest / a[2]).clamp(-BIG, BIG), BIG)] } }
            S::And(a, b) => and(&a.iv(x, y), &b.iv(x, y)),
            S::Or(a, b) => not(&and(&not(&a.iv(x, y)), &not(&b.iv(x, y)))),
            S::Sub(a, b) => and(&a.iv(x, y), &not(&b.iv(x, y))),
        }
    }
    fn xs(&self, y: f64, o: &mut Vec<f64>) {
        match self {
            S::Rev(p) => { let r = rad(p, y); o.push(-r); o.push(r); }
            S::Box(b) => { o.push(b[0].0); o.push(b[0].1); }
            S::CylZ(cx, cy, r, _) => { let h = r * r - (y - cy).powi(2); if h > 0.0 { o.push(cx - h.sqrt()); o.push(cx + h.sqrt()); } }
            S::Ball(c, r) => { let h = r * r - (y - c[1]).powi(2); if h > 0.0 { o.push(c[0] - h.sqrt()); o.push(c[0] + h.sqrt()); } }
            S::Half(a, b) => if a[2].abs() < 1e-14 && a[0] != 0.0 { o.push((b - a[1] * y) / a[0]); },
            S::And(a, b) | S::Or(a, b) | S::Sub(a, b) => { a.xs(y, o); b.xs(y, o); }
        }
    }
    fn ys(&self, o: &mut Vec<f64>) {
        match self {
            S::Rev(p) => for q in p { o.push(q.1); },
            S::Box(b) => { o.push(b[1].0); o.push(b[1].1); }
            S::CylZ(_, cy, r, _) => { o.push(cy - r); o.push(cy + r); }
            S::Ball(c, r) => { o.push(c[1] - r); o.push(c[1] + r); }
            S::Half(a, b) => if a[2].abs() < 1e-14 && a[0].abs() < 1e-14 { o.push(b / a[1]); },
            S::And(a, b) | S::Or(a, b) | S::Sub(a, b) => { a.ys(o); b.ys(o); }
        }
    }
    fn lines(&self, o: &mut Vec<([f64; 3], f64)>) {
        match self { S::Half(a, b) if a[2].abs() < 1e-14 => o.push((*a, *b)),
            S::Box(q) => { o.push(([1., 0., 0.], q[0].0)); o.push(([1., 0., 0.], q[0].1)); }
            S::And(a, b) | S::Or(a, b) | S::Sub(a, b) => { a.lines(o); b.lines(o); } _ => {} }
    }
    pub fn vol(&self, ny: usize, nx: usize) -> f64 {
        let mut ys = vec![]; self.ys(&mut ys);
        let (lo, hi) = (ys.iter().cloned().filter(|y| y.abs() < 5.0).fold(f64::MAX, f64::min), ys.iter().cloned().filter(|y| y.abs() < 5.0).fold(f64::MIN, f64::max));
        let mut ls = vec![]; self.lines(&mut ls);
        for i in 0..ls.len() { for j in 0..i { let (a, b) = (ls[i], ls[j]); let det = a.0[0] * b.0[1] - a.0[1] * b.0[0]; if det.abs() > 1e-9 { let y = (a.0[0] * b.1 - b.0[0] * a.1) / det; if y > lo && y < hi { ys.push(y); } } } }
 ys.sort_by(f64::total_cmp); ys.dedup();
        let mut t = 0.0;
        const G: [(f64, f64); 8] = [(-0.9602898564975363, 0.1012285362903763), (-0.7966664774136267, 0.2223810344533745), (-0.5255324099163290, 0.3137066458778873), (-0.1834346424956498, 0.3626837833783620), (0.1834346424956498, 0.3626837833783620), (0.5255324099163290, 0.3137066458778873), (0.7966664774136267, 0.2223810344533745), (0.9602898564975363, 0.1012285362903763)];
        let per = |n: usize, k: usize| { // point and weight on [-1,1]: Gauss panels in the angle whose sine is the coordinate
            let m = n / 8; let h = 1.0 / m as f64; let c = -1.0 + (2.0 * (k / 8) as f64 + 1.0) * h; let u = c + h * G[k % 8].0; let a = core::f64::consts::FRAC_PI_2;
            ((a * u).sin(), a * (a * u).cos() * h * G[k % 8].1) };
        let len = ys[ys.len() - 1] - ys[0];
        for w in ys.windows(2) {
            if w[1] - w[0] < 1e-13 { continue; }
            let n = ((ny as f64 * (w[1] - w[0]) / len) as usize).max(32) / 8 * 8;
            for i in 0..n {
                let (s, wy) = per(n, i); let h = (w[1] - w[0]) / 2.0; let y = (w[0] + w[1]) / 2.0 + h * s;
                let mut xs = vec![]; self.xs(y, &mut xs); xs.sort_by(f64::total_cmp);
                let mut a = 0.0;
                for v in xs.windows(2) {
                    let g = (v[1] - v[0]) / 2.0; if g < 1e-14 { continue; }
                    for j in 0..nx { let (s, wx) = per(nx, j);
                        a += g * wx * self.iv((v[0] + v[1]) / 2.0 + g * s, y).iter().map(|i| i.1 - i.0).sum::<f64>(); }
                }
                t += a * h * wy;
            }
        }
        t
    }
    pub fn holds(&self, p: [f64; 3]) -> bool { self.iv(p[0], p[1]).iter().any(|i| p[2] > i.0 && p[2] < i.1) }
}
fn rad(p: &[(f64, f64)], y: f64) -> f64 {
    for w in p.windows(2) { if y >= w[0].1 && y <= w[1].1 && w[1].1 > w[0].1 {
        return w[0].0 + (w[1].0 - w[0].0) * (y - w[0].1) / (w[1].1 - w[0].1); } }
    -1.0
}

pub fn fin(b: Body<f64>) -> AtRestBody<f64> { sweep::test_support::finished("operand", b, tol()) }
/// The body of revolution of the polyline (r, y), y ascending.
pub fn rev(p: &[(f64, f64)]) -> (Body<f64>, S) { rev_by(p, None) }
pub fn rev_by(p: &[(f64, f64)], turn: Option<f64>) -> (Body<f64>, S) {
    let mut pts: Vec<(f64, f64)> = p.to_vec();
    if p[p.len() - 1].0 > 0.0 { pts.push((0.0, p[p.len() - 1].1)); }
    if p[0].0 > 0.0 { pts.push((0.0, p[0].1)); }
    let lp = ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)));
    let prof = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).unwrap();
    let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let b = revolve(&prof, axis, turn.map_or(Revolution::Full, Revolution::Partial), tol()).unwrap().body.into_body();
    let mut s = S::Rev(p.to_vec());
    if let Some(t) = turn { // about +y: (1,0,0) -> (cos t, 0, -sin t); t in (0, pi)
        s = s.and(S::Half([0.0, 0.0, 1.0], 0.0)); // z <= 0
        s = s.and(S::Half([-t.sin(), 0.0, -t.cos()], 0.0)); // keep azimuth <= t
    }
    (b, s)
}
pub fn bx(b: [(f64, f64); 3]) -> (Body<f64>, S) { (sweep::test_support::brick::<f64>(b[0], b[1], b[2], tol()), S::Box(b)) }
pub fn cylz(cx: f64, cy: f64, r: f64, z: (f64, f64)) -> (Body<f64>, S) {
    // revolve about y then turn to z
    let (b, _) = rev(&[(r, z.0), (r, z.1)]);
    let m = Affine3::translation(Vec3::new(cx, cy, 0.0)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), core::f64::consts::FRAC_PI_2);
    (mv(&b, &m), S::CylZ(cx, cy, r, z))
}
pub fn mv(b: &Body<f64>, m: &Affine3<f64>) -> Body<f64> { topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol())).unwrap() }
pub fn ball(c: [f64; 3], r: f64) -> (Body<f64>, S) { (sweep::test_support::ball_poled_z(r, Vec3::new(c[0], c[1], c[2]), tol()), S::Ball(c, r)) }
pub fn op(k: char, a: (Body<f64>, S), b: (Body<f64>, S)) -> Result<(Body<f64>, S), String> {
    let (x, y) = (fin(a.0), fin(b.0));
    let r = match k { '+' => topo::union(&x, &y, tol()), '-' => topo::subtract(&x, &y, tol()), _ => topo::intersect(&x, &y, tol()) }
        .map_err(|e| short(&format!("{e:?}")))?;
    let topo::BooleanResult::Body(b2) = r else { return Err("empty".into()) };
    let s = match k { '+' => a.1.or(b.1), '-' => a.1.sub(b.1), _ => a.1.and(b.1) };
    Ok((b2.body.into_body_(), s))
}
trait IB { fn into_body_(self) -> Body<f64>; }
impl IB for AtRestBody<f64> { fn into_body_(self) -> Body<f64> { topo::Body::clone(&self) } }
pub fn short(s: &str) -> String { let s: String = s.chars().filter(|c| !c.is_whitespace()).collect(); s.chars().take(230).collect() }

pub struct Rng(pub u64);
impl Rng { pub fn f(&mut self) -> f64 { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let x = self.0; let x = (x ^ (x >> 33)).wrapping_mul(0xff51afd7ed558ccd); ((x ^ (x >> 29)) >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() } }

#[derive(Clone, Copy)]
pub struct Opt { pub step_in: bool, pub step_out: bool, pub pose: Option<Affine3<f64>>, pub pts: usize }
pub const PLAIN: Opt = Opt { step_in: false, step_out: false, pose: None, pts: 40 };

pub fn read_step(b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    let t = step_export::step_string(b, &step_export::StepOptions::default(), tol()).map_err(|e| format!("export {}", short(&format!("{e:?}"))))?;
    if let Ok(d) = std::env::var("RV_DUMP") { use std::sync::atomic::*; static N: AtomicUsize = AtomicUsize::new(0); let _ = std::fs::write(format!("{d}/{}.step", N.fetch_add(1, Ordering::Relaxed)), &t); }
    match step_import::import_step(&t, &common::own_import_options(), tol()) {
        Ok(step_import::StepImport::Solid { body, .. }) => Ok(body),
        Ok(o) => Err(format!("import other {}", short(&format!("{o:?}")))),
        Err(e) => Err(format!("import {} || {}", short(&format!("{e:?}")), e.render())),
    }
}
/// Volume, pad.
pub fn mass(b: &AtRestBody<f64>) -> Result<(f64, f64), String> {
    b.measure(topo::test_support::pinned_resolution::<f64>(tol())).map(|m| (m.enclosure.volume, m.enclosure.volume_pad)).map_err(|e| format!("measure {}", short(&format!("{e:?}"))))
}
/// Every tier, volume and membership of `b` against `s` (carried by `m`).
pub fn sound(what: &str, b: &AtRestBody<f64>, s: &S, m: &Affine3<f64>, near: &[[f64; 3]], want: Option<f64>) -> Vec<String> {
    let mut bad = vec![];
    if let Err(e) = topo::validate(b) { bad.push(format!("{what}: tier1 {}", short(&format!("{e:?}")))); }
    if let Err(e) = topo::validate_closed(b) { bad.push(format!("{what}: tier2 {}", short(&format!("{e:?}")))); }
    if let Err(e) = topo::validate_geometric(b, tol()) { bad.push(format!("{what}: tier3 {}", short(&format!("{e:?}")))); }
    let want = want.unwrap_or_else(|| s.vol(400, 48));
    match mass(b) {
        Ok((v, pad)) => if (v - want).abs() > pad.min(1e-3 * want.abs().max(1e-6)) + std::env::var("RV_VTOL").ok().and_then(|s| s.parse().ok()).unwrap_or(1e-5) * want.abs().max(1e-3) { bad.push(format!("{what}: VOLUME {v} ± {pad:e} against {want}")); } else if pad > 1e-3 { bad.push(format!("{what}: wide pad {pad:e}")); },
        Err(e) => bad.push(format!("{what}: {e}")),
    }
    for p in near {
        let q = m.transform_point(Point3::new(p[0], p[1], p[2]));
        // skip points within 1e-5 of the oracle's boundary
        let h = 2e-5; let i = s.holds(*p);
        let mut clear = true;
        for d in [[h,0.,0.],[-h,0.,0.],[0.,h,0.],[0.,-h,0.],[0.,0.,h],[0.,0.,-h],[h,h,h],[-h,-h,-h],[h,-h,h],[-h,h,-h],[h,h,-h],[-h,-h,h],[-h,h,h],[h,-h,-h]] { clear &= s.holds([p[0]+d[0],p[1]+d[1],p[2]+d[2]]) == i; }
        if !clear { continue; }
        match topo::point_in_solid(b, q, band(), tol()) {
            Ok(SolidContainment::In) if i => {} Ok(SolidContainment::Out) if !i => {}
            Ok(o) => bad.push(format!("{what}: MEMBER {p:?} read {o:?}, oracle in={i}")),
            Err(topo::PointInSolidError::Escalated { .. }) => {}
            Err(e) => bad.push(format!("{what}: member err {}", short(&format!("{e:?}")))),
        }
    }
    bad
}
/// Points near where the plane crosses `s`' boundary, and at large.
pub fn samples(s: &S, n: [f64; 3], d: f64, k: usize, seed: u64) -> Vec<[f64; 3]> {
    let mut g = Rng(seed); let mut o = vec![]; let mut ys = vec![]; s.ys(&mut ys);
    let (y0, y1) = (ys.iter().cloned().fold(f64::MAX, f64::min), ys.iter().cloned().fold(f64::MIN, f64::max));
    let mut tries = 0;
    while o.len() < k && tries < 400 * k {
        tries += 1;
        let y = g.r(y0, y1); let mut xs = vec![]; s.xs(y, &mut xs); if xs.is_empty() { continue; }
        let (a, b) = (xs.iter().cloned().fold(f64::MAX, f64::min), xs.iter().cloned().fold(f64::MIN, f64::max));
        let (a, b) = (a.max(-3.0), b.min(3.0)); if b <= a { continue; }
        let x = if n[2].abs() < 1e-9 && n[0].abs() > 1e-9 { (d - n[1] * y) / n[0] } else { g.r(a, b) };
        let iv = s.iv(x, y); if iv.is_empty() { continue; }
        let i = iv[(g.f() * iv.len() as f64) as usize];
        let z = if n[2].abs() < 1e-9 { if g.f() < 0.5 { i.0 } else { i.1 } } else {
            let z = (d - n[0] * x - n[1] * y) / n[2];
            if g.f() < 0.8 && !((z - i.0).abs() < 0.03 || (z - i.1).abs() < 0.03) { continue; } z };
        let r = 10f64.powf(g.r(-3.5, -0.7));
        o.push([x + r * g.r(-1.0, 1.0), y + r * g.r(-1.0, 1.0), z + r * g.r(-1.0, 1.0)]);
    }
    o
}
/// Splits and judges: "OK", "EMPTY..", "REFUSE ..", "BAD ..".
pub fn judge(b: &(Body<f64>, S), n: [f64; 3], at: [f64; 3], o: Opt) -> (String, Option<[AtRestBody<f64>; 2]>) {
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt(); let n = n.map(|x| x / l);
    let d = n[0] * at[0] + n[1] * at[1] + n[2] * at[2];
    let m = o.pose.unwrap_or(Affine3::identity());
    let mut body = fin(if o.pose.is_some() { mv(&b.0, &m) } else { b.0.clone() });
    if o.step_in { match read_step(&body) { Ok(x) => body = x, Err(e) => return (format!("NOIMPORT {e}"), None) } }
    let nn = m.transform_vec(Vec3::new(n[0], n[1], n[2]));
    let cut = SplitPlane { origin: m.transform_point(Point3::new(at[0], at[1], at[2])), normal: UnitVec3::new(nn, topo::PoseQueryRead::UnitNorm, band()).unwrap() };
    let r = match catch_unwind(AssertUnwindSafe(|| split(&body, &cut, tol()))) { Ok(r) => r, Err(p) => return (format!("PANIC {}", p.downcast_ref::<String>().cloned().or(p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()), None) };
    let r = match r { Ok(r) => r, Err(e) => return (format!("REFUSE {} || {}", short(&format!("{e:?}")), e.render(Reading::Build)), None) };
    let sa = b.1.clone().and(S::Half([-n[0], -n[1], -n[2]], -d)); let sb = b.1.clone().and(S::Half(n, d));
    let near = samples(&b.1, n, d, o.pts, (at[0] * 1e6) as i64 as u64 ^ 77);
    let mut bad = vec![]; let mut out = vec![];
    for (w, part, s) in [("above", r.above, sa), ("below", r.below, sb)] {
        match part {
            SplitPart::Empty => { let v = if n[2].abs() < 1e-12 { s.vol(400 * fine(), 48) } else { s.vol(800 * fine(), 400) }; if v > 1e-6 { bad.push(format!("{w}: EMPTY against {v}")); } }
            SplitPart::Body(h) => {
                let v = if n[2].abs() < 1e-12 { s.vol(400 * fine(), 48) } else { s.vol(800 * fine(), 400) };
                bad.extend(sound(w, &h, &s, &m, &near, Some(v)));
                if o.step_out { match read_step(&h) {
                    Ok(back) => bad.extend(sound(&format!("{w} read back"), &back, &s, &m, &near[..near.len().min(12)], Some(v))),
                    Err(e) => bad.push(format!("{w}: STEPBACK {e}")) } }
                out.push(h);
            }
        }
    }
    let two = out.len() == 2;
    let bodies = if two { let mut i = out.into_iter(); Some([i.next().unwrap(), i.next().unwrap()]) } else { None };
    if bad.is_empty() { (if two { "OK".into() } else { "OK-ONESIDED".into() }, bodies) } else { (format!("BAD {}", bad.join(" ;; ")), bodies) }
}
pub fn say(what: &str, r: &str) { println!("{} :: {what} :: {r}", if r.starts_with("OK") { "ok  " } else if r.starts_with("REF") { "ref " } else { "BAD " }); }
pub fn askew() -> Affine3<f64> { Affine3::translation(Vec3::new(3.1, -1.7, 2.3)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.48, 0.6, 0.64), 0.83) }

#[path = "rv_cases.rs"]
mod cases;
