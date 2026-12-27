//! Review probe: `StraightWall`'s bounds against exact derivatives of the
//! described wall on the leaning chart, at random screws and lines.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs, unused)]
use core::f64::consts::TAU;
use geom::surfaces::screw::{Screw, SweptByScrew};
use geom::surfaces::screw_fit::{ScrewNet, fit_section, turn_spans, wall};
use geom_core::{Point3, Tol, UnitVec3, Vec3};
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
}
fn main() {
    let tol = Tol::witness();
    let n: usize = std::env::args().nth(1).map_or(3000, |s| s.parse().unwrap());
    let mut r = R(0x9e3779b97f4a7c15);
    let (mut built, mut none, mut over, mut tight, mut strayed) = (0, 0, 0, [f64::MAX; 5], 0);
    let mut fails = std::collections::BTreeMap::<String, usize>::new();
    let mut worst_stray = 0.0f64;
    for k in 0..n {
        let d = |r: &mut R| Vec3::new(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0));
        let (z, t) = (d(&mut r), d(&mut r));
        let z = z / z.norm();
        let x = t - z * t.dot(z); let x = x / x.norm();
        let o = Point3::new(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0)) ;
        let y = z.cross(x);
        let scale = 10f64.powf(r.r(-3.5, -1.0));
        let climb = scale * 10f64.powf(r.r(-1.5, 2.0)) * if r.u() < 0.5 { -1.0 } else { 1.0 };
        // Kinds of line: any, square to the axis, along it, through it, far off.
        let kind = k % 6;
        let far = if kind == 4 { 50.0 * scale } else { 3.0 * scale };
        let mut a = (r.r(-far, far), r.r(-far, far), 0.0);
        let len = scale * 10f64.powf(r.r(-2.0, 0.5));
        let (ph, th) = (r.r(0.0, TAU), match kind { 1 => 0.0, 2 => core::f64::consts::FRAC_PI_2, 3 => r.r(-1e-6, 1e-6), 5 => r.r(1.5, 1.6407), _ => r.r(-1.5, 1.5) });
        let v = (len * th.cos() * ph.cos(), len * th.cos() * ph.sin(), len * th.sin());
        if kind == 3 || r.u() < 0.1 { let f = r.r(-0.5, 1.5); a = (-f * v.0 + 1e-3 * len * r.r(-1.0, 1.0), -f * v.1, 0.0); }
        let w3 = |p: (f64, f64, f64)| o + x * p.0 + y * p.1 + z * p.2;
        let (pa, pb) = (w3(a), w3((a.0 + v.0, a.1 + v.1, v.2)));
        let rise = climb.abs() * 10f64.powf(r.r(-2.0, 0.8));
        let s = SweptByScrew {
            screw: Screw { frame: geom::Frame::new(o, z, x), climb },
            curve: geom::Curve3::line(pa, UnitVec3::along(pb - pa)), span: (0.0, (pb - pa).norm()), rise,
        };
        let made = fit_section(&s, tol).and_then(|f| { let sp = turn_spans(&s.screw, s.rise, f.reach(), tol)?; wall(&s, &f, sp) });
        let spec = match made { Ok(x) => x, Err(e) => { *fails.entry(format!("{e:?}").chars().take(14).collect()).or_default() += 1; continue; } };
        let net = ScrewNet::read(&s, &spec.fit).unwrap();
        let Some(st) = net.straight() else { none += 1; continue; };
        built += 1;
        // exact derivatives of `S(u, w) = screw(k(w + σu) − z(u))·C(u)`.
        let kk = rise / st.end;
        let om = TAU / climb;
        let loc = |p: Point3<f64>| { let q = p - o; (q.dot(x), q.dot(y), q.dot(z)) };
        let (la, lb) = (loc(pa), loc(pb));
        let (dx, dy, dz) = (lb.0 - la.0, lb.1 - la.1, lb.2 - la.2);
        let g = om * (kk * st.slope - dz); // turn rate along u
        let q = om * kk;
        let mut m = [0.0f64; 5];
        let mut lo = [f64::MAX; 2];
        for i in 0..=64 {
            let u = f64::from(i) / 64.0;
            let (cx, cy) = (la.0 + u * dx, la.1 + u * dy);
            let (px, py) = (-cy, cx);
            let su = ((dx + g * px).powi(2) + (dy + g * py).powi(2) + (kk * st.slope).powi(2)).sqrt();
            let rr = cx.hypot(cy);
            let sw = ((q * rr).powi(2) + kk * kk).sqrt();
            let suu = ((2.0 * g * -dy - g * g * cx).powi(2) + (2.0 * g * dx - g * g * cy).powi(2)).sqrt();
            // d/du (q J C) turned = q (J C' + g J J C)
            let suw = q.abs() * ((-dy - g * cx).powi(2) + (dx - g * cy).powi(2)).sqrt();
            let sww = q * q * rr;
            for (a, b) in m.iter_mut().zip([su, sw, suu, suw, sww]) { *a = a.max(b); }
        }
        let b = [st.first.0, st.first.1, st.second.0, st.second.1, st.second.2];
        for i in 0..5 {
            let slack = 1e-12 * b[i] + 1e-17;
            if m[i] > b[i] + slack && i != 2 { over += 1; println!("OVER {k} {i}: {:e} > {:e} {s:?}", m[i], b[i]); }
            if i != 2 && b[i] > 1e-14 { tight[i] = tight[i].min(m[i] / b[i]); }
        }
        if m[2] > b[2] + 1e-13 { over += 1; println!("OVER uu {k}: {:e} > {:e}", m[2], b[2]); }
        // the fit against the described wall
        for i in 0..40 {
            let (u, v) = (r.u(), r.u() * st.end);
            let e = (spec.fit.eval(u, v) - s.at(u, v * kk)).norm();
            worst_stray = worst_stray.max(e / st.stray);
            if e > st.stray + 1e-15 { strayed += 1; if strayed < 5 { println!("STRAY {k} {e:e} over {:e}", st.stray); } }
        }
    }
    println!("eps {:e}: built {built}, no chart {none}, not built {fails:?}; bounds over {over}; least found/bound {tight:.4?}; stray exceeded {strayed}, worst share {worst_stray:.3}", tol.eps());
}
