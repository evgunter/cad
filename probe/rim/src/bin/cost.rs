#![allow(warnings, clippy::all)]
use core::f64::consts::PI; use geom_core::*; use sweep::test_support::{finished, prism_at}; use topo::{AtRestBody, Body, BooleanResult, ChartMove}; use std::time::Instant;
type B = AtRestBody<f64>;
fn disc(r: f64, z: f64, h: f64, t: Tol) -> Body<f64> { prism_at(vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)], z, h, t) }
#[derive(Clone, Copy, Debug)] struct P { r: f64, u0: f64, deep: f64, from: f64, tilt: f64 }
fn drawn(p: P, out: f64) -> Result<B, String> { let t = Tol::witness();
    let rod = finished("rod", disc(1.0 + out, -1.0 - out, 1.0 + 2.0 * out, t), t); let tool = disc(p.r - out, p.from + out, 3.0, t);
    let lie = Affine3::translation(Vec3::new(p.u0, 0.0, p.r / p.tilt.cos() - p.deep)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2. + p.tilt) * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.9);
    let tool = finished("tool", topo::transform_rigid(&tool, &test_support::rigid(&lie, t)).unwrap(), t);
    match topo::subtract(&rod, &tool, t) { Ok(BooleanResult::Body(c)) => Ok(c.body), o => Err(format!("{o:?}").chars().take(200).collect()) } }
fn main() { let t = Tol::witness();
    for p in [P { r: 0.1, u0: 0.5, deep: 1e-3, from: 0.7, tilt: 0. }, P { r: 0.1, u0: 0.5, deep: 2e-4, from: 0.7, tilt: 0. }] {
        let a = Instant::now(); let b = drawn(p, 0.0); let ta = a.elapsed(); let Ok(b) = b else { println!("{p:?} {:?}", b.err()); continue }; println!("{p:?} drawn {ta:.1?} faces {}", b.faces().count());
        let w = (2. * p.r * p.deep).sqrt();
        for k in [0.5, -0.5, 1.3, -1.3, 2.4, -2.1, 3.0] { let out = k * w / 0.6; let a = Instant::now(); let mut ch: Vec<(_, ChartMove<f64>)> = vec![];
            for (k, f) in b.faces() { if let Some((_, c)) = ch.iter_mut().find(|(s, _)| *s == f.surface) { c.faces.push(k); continue } ch.push((f.surface, ChartMove { faces: vec![k], distance: f.sense.signed(out) })); }
            let mv: Vec<_> = ch.into_iter().map(|x| x.1).collect(); let mut o: Body<f64> = (*b).clone(); let r = topo::offset_surfaces_together(&mut o, &mv, Band::linear(t).unwrap(), t, WorkAllowance::ONE); let tm = a.elapsed();
            let a = Instant::now(); let f = drawn(p, out); let tf = a.elapsed(); let a = Instant::now();
            let v = |b: &B| { let e = topo::mass_properties(b, t, topo::test_support::pinned_resolution(t)).unwrap().enclosure; (e.volume, e.volume_pad) };
            println!("   out {out:+.4} moved {tm:.1?} {} fresh {tf:.1?} {} | {:?} {:?} mass {:.1?}", r.as_ref().map(|_| "ok".to_string()).unwrap_or_else(|e| format!("{e:?}").chars().take(130).collect()), f.is_ok(), r.is_ok().then(|| v(&finished("m", o, t))), f.as_ref().ok().map(v), a.elapsed()); } } }
