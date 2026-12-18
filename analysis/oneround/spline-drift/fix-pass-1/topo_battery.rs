//! U2 battery (not committed): base against head on bodies the suite
//! does not hold. One line per reading to `$U2_OUT`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::NurbsSurface;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol};
use std::io::Write;

fn out(line: String) {
    let Some(p) = std::env::var_os("U2_OUT") else { return };
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
    writeln!(f, "{line}").unwrap();
}

fn variant(s: String) -> String {
    s.split(|c: char| c == '(' || c == '{' || c == ' ').next().unwrap().to_owned()
}

/// A rational biquadratic chart, `l` across at `o` (each coordinate),
/// its knot domain `[d, d + 1]²` creased at the middle (a double break),
/// its rows and columns 0 and 2 flat and collinear, so the lower-left
/// quadrant's sides are straight segments; every other point raised,
/// weights drawn.
pub(crate) fn chart(rng: &mut test_utils::fuzz::Rng, l: f64, o: f64, d: f64, solid: bool) -> NurbsSurface<f64> {
    let k = || KnotVector::clamped(vec![d, d, d, d + 0.5, d + 0.5, d + 1.0, d + 1.0, d + 1.0], 2).unwrap();
    let mut control = Vec::new();
    let mut w = Vec::new();
    for i in 0..5 {
        for j in 0..5 {
            // Flat rows carry equal weights, so each straight side is
            // traversed at a constant rate, as its line edge is.
            let flat = if solid {
                i == 0 || i == 4 || j == 0 || j == 4
            } else {
                i == 0 || i == 2 || j == 0 || j == 2
            };
            let h = if flat { 0.0 } else { rng.range(0.05, 0.4) };
            control.push(Point3::new(o + l * i as f64 / 4.0, o + l * j as f64 / 4.0, o + l * h));
            w.push(if flat { 1.0 } else { 10f64.powf(rng.range(-1.3, 1.3)) });
        }
    }
    NurbsSurface::new(k(), k(), control, w).unwrap()
}

/// The chart's point at `(u, v)` moved `s` along its unit normal.
fn off(c: &NurbsSurface<f64>, u: f64, v: f64, s: f64) -> Point3<f64> {
    let jet = c.ders(u, v);
    let n = jet.du.cross(jet.dv).normalize();
    jet.point + n * s
}

const STEPS: [f64; 13] = [-11.0, -10.0, -9.0, -1.01, -0.99, -0.5, 0.0, 0.5, 0.99, 1.01, 9.0, 10.0, 11.0];

#[test]
fn u2_battery_spline_region_read() {
    let mut rng = test_utils::fuzz::start("u2-battery-region");
    for case in 0..24 {
        let l = [1.0, 10.0, 100.0][case % 3];
        let o = [0.0, 400.0, 900.0 - l][(case / 3) % 3];
        let d = [0.0, 1e3, 1e6][(case / 9) % 3];
        let c = chart(&mut rng, l, o, d, false);
        let (body, face) = super::rows::sheet(&c, &super::rows::rect((d, d + 0.5), (d, d + 0.5)));
        for q in 0..20 {
            let (u, v) = if q % 2 == 0 {
                (d + rng.range(0.1, 0.4), d + rng.range(0.1, 0.4))
            } else {
                let delta = 10f64.powf(rng.range(-15.0, -6.0)) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
                (d + delta.abs(), d + rng.range(0.1, 0.4))
            };
            let step = STEPS[rng.below(STEPS.len())];
            let tol = Tol::witness();
            let eps = tol.eps();
            let band = Band::linear(tol).unwrap();
            let p = match q % 4 {
                // Inside the trim near its boundary row `u = d`, on the
                // carrier, or off it by `step·ε` along the normal.
                0 | 1 => off(&c, u, v, step * eps),
                // Outside: the boundary point pushed out in the chart's
                // plane (the boundary is flat in `z`) by `|step|·ε`.
                _ => {
                    let jet = c.ders(d, v);
                    jet.point - jet.du.normalize() * (step.abs() * eps)
                }
            };
            let r = super::read(&body, face, &c, p, band);
            out(format!("region\t{eps:e}\tcase{case}\tl{l}\to{o}\td{d}\tq{q}\tstep{step}\t{}", variant(format!("{r:?}"))));
        }
    }
}

#[test]
fn u2_battery_point_in_solid() {
    let mut rng = test_utils::fuzz::start("u2-battery-solid");
    for case in 0..9 {
        let l = [1.0, 10.0, 100.0][case % 3];
        let o = [0.0, 400.0, 850.0 - l][(case / 3) % 3];
        let d = [0.0, 1e3][case % 2];
        let c = chart(&mut rng, l, o, d, true);
        {
            let tol = Tol::witness();
            let eps = tol.eps();
            let band = Band::linear(tol).unwrap();
            let mut body = crate::test_support_fixtures::brick::<f64>((o, o + l), (o, o + l), (o - l, o), tol);
            let top = body
                .faces()
                .map(|(k, _)| k)
                .find(|&k| {
                    let f = body.proven_face(k);
                    matches!(f.surface(), Ok(geom::Surface::Plane { frame, .. }) if frame.origin().z > o - l * 0.5)
                })
                .unwrap();
            let key = body.get_face(top).unwrap().surface;
            *body.surfaces.get_mut(key).unwrap() = crate::SurfaceSlot::plain(geom::Surface::Nurbs(std::sync::Arc::new(c.clone()))).unwrap();
            let minted = crate::mint_pcurves_of(&mut body, &[top], tol);
            if minted.is_err() {
                out(format!("solid\t{eps:e}\tcase{case}\tmint\t{}", variant(format!("{minted:?}"))));
                continue;
            }
            let mut qrng = test_utils::fuzz::Rng::from_seed(case as u64 * 7 + 1);
            for q in 0..8 {
                let (u, v) = (d + qrng.range(0.05, 0.95), d + qrng.range(0.05, 0.95));
                let step = STEPS[qrng.below(STEPS.len())];
                let p = off(&c, u, v, step * eps);
                let r = crate::solid_contain::point_in_solid(&body, p, band, tol);
                out(format!("solid\t{eps:e}\tcase{case}\tl{l}\to{o}\td{d}\tq{q}\tstep{step}\t{}", variant(format!("{r:?}").replace("Ok(", ""))));
            }
        }
    }
}
