//! Review probe on spheres: disjoint caps as holes, in whole circles and in
//! arcs, native and on splines.
use super::*;
use crate::region::clear_probe::{Tally, bare, compare, offset};
use core::f64::consts::TAU;
use test_utils::fuzz::{scaled, start};

fn run(spline: bool, interval: bool, what: &str, n: usize) {
    let mut rng = start(what);
    let mut t = Tally::default();
    let b = Band::new(1e-9, 1e-8).unwrap();
    for _ in 0..scaled(n) {
        let mut dir = |r: &mut test_utils::fuzz::Rng| match r.below(8) {
            0 => Vec3::new(0.0, 0.0, 1.0),
            1 => Vec3::new(1.0, 0.0, 0.0),
            _ => { let (z, a) = (r.range(-1.0, 1.0f64), r.range(0.0, TAU)); let s = (1.0 - z * z).sqrt(); Vec3::new(s * a.cos(), s * a.sin(), z) }
        };
        let mut caps: Vec<(Vec3<f64>, f64)> = Vec::new();
        for _ in 0..8 {
            let d = dir(&mut rng);
            let room = caps.iter().map(|(c, th)| c.dot(d).clamp(-1.0, 1.0).acos() - th).fold(1.4, f64::min);
            if room > 1e-3 && caps.len() < 5 {
                // Now and then all but touching its neighbour.
                let th = if rng.below(3) == 0 && caps.len() > 0 { room - rng.log_uniform(1e-7, 1e-4) } else { room * rng.range(0.05, 0.9) };
                caps.push((d, th));
            }
        }
        let mut edges = Vec::new();
        for (i, &(c, th)) in caps.iter().enumerate() {
            let u = if c.x.abs() < 0.8 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 1.0, 0.0) };
            let n = 1 + rng.below(4);
            // A stand off the sphere of up to the band.
            let sp = spline && rng.below(2) == 0;
            for k in 0..n {
                let span = (TAU * k as f64 / n as f64, TAU * (k + 1) as f64 / n as f64);
                let mut e = circle_arc(c, th, u, span, false, (10 * (i + 1) + k) as u64);
                if sp { e = crate::region::fixture_spline_of_arc(&e); }
                e.cycle = i;
                edges.push(e);
            }
        }
        if edges.iter().any(|e| e.turn.is_none() && matches!(e.carrier, geom::Curve3::Circle(_))) { continue; }
        let truth = |d: Vec3<f64>, clear: f64| caps.iter().map(|&(c, th)| {
            let a = c.cross(d).norm().atan2(c.dot(d)) - th;
            (a.abs() > clear).then_some(a > 0.0)
        }).fold(Some(true), |x, y| match (x, y) { (Some(false), _) | (_, Some(false)) => Some(false), (Some(true), Some(true)) => Some(true), _ => None });
        let mut at: Vec<Vec3<f64>> = Vec::new();
        for _ in 0..20 {
            let (c, th) = caps[rng.below(caps.len())];
            let u = if c.x.abs() < 0.8 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 1.0, 0.0) };
            let u = (u - c * c.dot(u)).normalize();
            let v = c.cross(u);
            let a = [rng.range(0.0, TAU), 0.0, TAU / 2.0][rng.below(3)];
            let th = th + offset(&mut rng);
            at.push(if rng.below(4) == 0 { dir(&mut rng) } else { c * th.cos() + (u * a.cos() + v * a.sin()) * th.sin() });
        }
        let (head, base) = (face(geom_brep::FaceSense::ALONG, edges.clone()), face(geom_brep::FaceSense::ALONG, bare(&edges)));
        if interval {
            use geom_core::{Interval, Real as _};
            let w = match rng.below(3) { 0 => 0.0, 1 => rng.log_uniform(1e-12, 1e-9), _ => rng.log_uniform(1e-9, 1e-3) };
            let bx = Interval::from_bounds(-w, w);
            let (on, lift) = crate::stand_rows::enclosed(&head.charted, &edges);
            let (h, bs) = (SphereFaceRegion::on(on.clone(), head.sense, lift.clone()), SphereFaceRegion::on(on, head.sense, bare(&lift)));
            let pts: Vec<_> = at[..8].iter().map(|&d| {
                let i = |x: f64| Interval::from_f64(x) + bx;
                (Point3::new(i(d.x), i(d.y), i(d.z)), truth(d, 4e-8 + 4.0 * w))
            }).collect();
            compare(&format!("box {w:e}"), &mut t, (&h, &bs), |r, p, placed, b| r.contains_beside(p, placed, b), &pts, b);
        } else {
            let pts: Vec<_> = at.iter().map(|&d| (Point3::origin() + d, truth(d, 4e-8))).collect();
            compare("", &mut t, (&head, &base), |r, p, placed, b| r.contains_beside(p, placed, b), &pts, b);
        }
    }
    t.print(what);
}

#[test] fn probe_sphere() { run(false, false, "sphere", 200); }
#[test] fn probe_sphere_splines() { run(true, false, "sphere, splines", 40); }
#[test] fn probe_interval_sphere() { run(false, true, "Interval sphere", 30); }
