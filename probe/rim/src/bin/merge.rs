#![allow(warnings, clippy::all)]
//! A rod less a second rod at any pose, moved so that the wall's stretches on the rim change, or a corner's own crossing closes; against the same cut afresh.
use core::f64::consts::PI; use geom::Surface; use geom_core::*; use std::collections::BTreeMap; use std::panic::{AssertUnwindSafe, catch_unwind}; use std::sync::atomic::Ordering::Relaxed;
use sweep::test_support::{finished, prism_at}; use topo::offset_derive::PROBE; use topo::{AtRestBody, Body, BooleanResult, ChartMove};
type B = AtRestBody<f64>; fn tol() -> Tol { Tol::witness() }
struct R(u64); impl R { fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 } fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() } }
fn disc(r: f64, z: f64, h: f64) -> Body<f64> { prism_at(vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)], z, h, tol()) }
fn vol(b: &B) -> (f64, f64) { let t = tol(); let e = topo::mass_properties(b, t, topo::test_support::pinned_resolution(t)).unwrap().enclosure; (e.volume, e.volume_pad) }
#[derive(Clone, Debug)] struct P { o: Vec3<f64>, a: Vec3<f64>, r: f64, by: [f64; 3], boss: bool }
impl P {
    fn drawn(&self, m: [f64; 3]) -> Option<B> { let t = tol(); let [e, w, c] = m; let rod = finished("rod", disc(1.0 + w, -4.0, 4.0 + e), t);
        let tool = disc(self.r + c, -5.0, 10.0); let z = Vec3::unit_z(); let ax = z.cross(self.a); let s = ax.norm(); let ang = s.atan2(self.a.z);
        let m = Affine3::translation(self.o) * Affine3::rotation_about_axis(Point3::origin(), ax * (1.0 / s), ang) * Affine3::rotation_about_axis(Point3::origin(), z, 0.9);
        let tool = finished("tool", topo::transform_rigid(&tool, &test_support::rigid(&m, t)).ok()?, t);
        match if self.boss { topo::union(&rod, &tool, t) } else { topo::subtract(&rod, &tool, t) } { Ok(BooleanResult::Body(c)) => Some(c.body), _ => None } }
    fn f(&self, s: f64, th: f64) -> f64 { let [e, w, c] = self.by; let q = Vec3::new((1. + w * s) * th.cos(), (1. + w * s) * th.sin(), e * s) - self.o; (q - self.a * q.dot(self.a)).norm() - self.r - c * s }
    fn stretches(&self, s: f64) -> usize { let n = 2000; let at = |k: usize| self.f(s, 2. * PI * k as f64 / n as f64) > 0.; (0..n).filter(|&k| at(k) && !at((k + 1) % n)).count() }
}
fn cells(b: &B) -> (usize, usize, usize) { (b.vertices().count(), b.edges().count(), b.faces().count()) }
fn main() {
    std::panic::set_hook(Box::new(|_| {})); let a: Vec<String> = std::env::args().collect(); let only: usize = a.get(3).map_or(0, |x| x.parse().unwrap()); let mut drawn = 0usize; let mut r = R(0x9e3779b97f4a7c15 ^ a[1].parse::<u64>().unwrap().wrapping_mul(0x2545F4914F6CDD1D)); let lim: u64 = a[2].parse().unwrap();
    let t0 = std::time::Instant::now(); let mut tab: BTreeMap<String, usize> = BTreeMap::new();
    // `merge x y 0 <file> <boss>`: the poses of a file in place of the draw.
    let mut listed: Vec<Vec<f64>> = a.get(4).map_or(vec![], |f| std::fs::read_to_string(f).unwrap().lines().filter(|l| l.starts_with("POSE")).map(|l| l.split(' ').skip(1).map(|x| x.parse().unwrap()).collect()).collect()); let from_list = !listed.is_empty(); listed.reverse();
    while t0.elapsed().as_secs() < lim {
        if from_list && listed.is_empty() { break }
        let d = Vec3::new(r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.)); if d.norm() > 1. || d.norm() < 0.1 { continue }
        let mut by = [0.0; 3]; for b in &mut by { if r.u() < 0.75 { *b = 10f64.powf(r.r(-2.3, -0.5)) * if r.u() < 0.5 { 1. } else { -1. } } }
        let p = P { o: Vec3::new(r.r(-1.6, 1.6), r.r(-1.6, 1.6), r.r(-1.6, 1.6)), a: d.normalize(), r: r.r(0.2, 1.3), by, boss: r.u() < 0.3 };
        let mut p = p; let mut by = by; if let Some(v) = listed.pop() { by = [v[9], v[10], v[11]]; p = P { o: Vec3::new(v[2], v[3], v[4]), a: Vec3::new(v[5], v[6], v[7]), r: v[8], by, boss: a[5] == "1" }; } let p = p;
        let (old, new) = (p.stretches(0.), p.stretches(1.)); if (old == 0 || new == 0) && !from_list { continue }
        // Two stretches that become one or the other way, or one stretch whose ends went far.
        let far = { let n = 400; let inside = |s: f64| (0..n).filter(|&k| p.f(s, 2. * PI * k as f64 / n as f64) < 0.).collect::<Vec<_>>(); let (x, y) = (inside(0.), inside(1.)); x.iter().filter(|k| y.contains(k)).count() * 4 < x.len().min(y.len()) };
        if old == new && !far && !from_list { continue }
        drawn += 1; if only > 0 && drawn > only { break }
        let Ok(Some(body)) = catch_unwind(AssertUnwindSafe(|| p.drawn([0.; 3]))) else { continue };
        PROBE[2].store(0, Relaxed);
        let got = catch_unwind(AssertUnwindSafe(|| -> Result<B, String> { let t = tol(); let mut ch: Vec<(_, ChartMove<f64>)> = vec![];
            for (k, f) in body.faces() { if let Some((_, c)) = ch.iter_mut().find(|(s, _)| *s == f.surface) { c.faces.push(k); continue }
                let near = |a: f64, b: f64| (a - b).abs() < 1e-7;
                // A face's outward move is the solid's: a groove's wall out is its radius in.
                let d = match body.face_surface(k).unwrap() { Surface::Plane { frame, .. } if near(frame.origin().z, 0.) && near(frame.axis().z.abs(), 1.) => by[0], Surface::Cylinder { frame, radius } if near(radius.get(), 1.0) && near(frame.axis().z.abs(), 1.) => by[1], Surface::Cylinder { .. } => if p.boss { by[2] } else { -by[2] }, _ => 0. };
                ch.push((f.surface, ChartMove { faces: vec![k], distance: f.sense.signed(d) })); }
            let mv: Vec<_> = ch.into_iter().map(|x| x.1).collect(); let mut o: Body<f64> = (*body).clone();
            topo::offset_surfaces_together(&mut o, &mv, Band::linear(t).unwrap(), t, WorkAllowance::ONE).map_err(|e| format!("{e:?}"))?; topo::finish(topo::Built::of(o), t).map_err(|e| format!("UNFINISHED {e:?}")) })).unwrap_or(Err("PANIC".into()));
        let asked = PROBE[2].load(Relaxed) > 0; let fresh = catch_unwind(AssertUnwindSafe(|| p.drawn(p.by))).ok().flatten();
        let what = match (&got, &fresh) { (Err(e), _) => { let w: String = e.find("verdict: ").map_or(e.as_str(), |i| &e[i + 9..]).chars().take_while(|c| c.is_alphanumeric()).collect(); format!("refuse {w}") }
            (Ok(b), Some(f)) => { let (x, y) = (vol(b), vol(f)); let ok = topo::validate_pseudomanifold(b, &topo::ContactRecords::default(), tol()).is_ok(); format!("{}{}", if (x.0 - y.0).abs() < 1e-9 + x.1 + y.1 { "RIGHT" } else { "WRONG" }, if ok { "" } else { " INVALID" }) } (Ok(b), None) => "BUILT no fresh".into() };
        let key = format!("{old} -> {new}{} {} {what}", if far { " far" } else { "" }, if asked { "asked" } else { "-" });
        if !what.starts_with("refuse") { println!("#{drawn} {key} | {p:?} | cells {:?} of {:?} vol {:?} {:?}", got.as_ref().ok().map(cells), fresh.as_ref().map(cells), got.as_ref().ok().map(vol), fresh.as_ref().map(vol)); }
        *tab.entry(key).or_default() += 1;
    }
    println!("---"); for (k, n) in tab { println!("{n:5} {k}"); }
}
