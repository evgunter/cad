//! Review probes for PR 9026 (not part of the PR).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]
use crate::common::*;
use core::f64::consts::PI;
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::Revolution;
use topo::Body;

fn rev_at(lp: ProfileLoop<f64>, x0: f64) -> Option<Body<f64>> {
    let axis = sweep::RevolveAxis { origin: Point2::new(x0, 0.0), dir: geom_core::Vec2::new(0.0, 1.0) };
    sweep::revolve(&validated(vec![lp]), axis, Revolution::Full, Tol::witness()).ok().map(|b| b.body.into_body())
}

fn grooved(x0: f64, r: f64, big: f64, k: usize) -> Option<Body<f64>> {
    let mut pts = vec![Point2::new(x0, 0.0)];
    let mut y = 0.0;
    for i in 0..k {
        pts.push(Point2::new(x0 + r, y));
        pts.push(Point2::new(x0 + r, y + 1.0));
        y += 1.0;
        if i + 1 < k {
            pts.push(Point2::new(x0 + big, y));
            pts.push(Point2::new(x0 + big, y + 1.0));
            y += 1.0;
        }
    }
    pts.push(Point2::new(x0, y));
    rev_at(ProfileLoop::polygon(pts), x0)
}

fn capsule(x0: f64, r: f64, h: f64) -> Option<Body<f64>> {
    let b = (PI / 2.0 / 4.0).tan();
    let chain = vec![
        (Point2::new(x0, -r), b),
        (Point2::new(x0 + r, 0.0), 0.0),
        (Point2::new(x0 + r, h), b),
        (Point2::new(x0, h + r), 0.0),
    ];
    rev_at(bulge_loop(chain), x0)
}

fn ball(x0: f64, r: f64) -> Option<Body<f64>> {
    let b = (PI / 4.0).tan();
    rev_at(bulge_loop(vec![(Point2::new(x0, -r), b), (Point2::new(x0, r), 0.0)]), x0)
}

fn cone(x0: f64, r0: f64, r1: f64) -> Option<Body<f64>> {
    let mut pts = vec![Point2::new(x0, 0.0), Point2::new(x0 + r0, 0.0)];
    if r1 > 0.0 { pts.push(Point2::new(x0 + r1, 1.0)); }
    pts.push(Point2::new(x0, 1.0));
    rev_at(ProfileLoop::polygon(pts), x0)
}

fn torus(x0: f64, big: f64, small: f64) -> Option<Body<f64>> {
    let b = (PI / 4.0).tan();
    rev_at(bulge_loop(vec![(Point2::new(x0 + big - small, 0.0), b), (Point2::new(x0 + big + small, 0.0), b)]), x0)
}

fn row(name: &str, body: Option<Body<f64>>, delta: f64) {
    let Some(body) = body else { println!("ROW {name} => NOBODY"); return; };
    let t = std::time::Instant::now();
    let got = mesh::tessellate(&body, delta, Tol::witness());
    let ms = t.elapsed().as_secs_f64() * 1e3;
    match got {
        Ok(mesh) => {
            let mut worst: f64 = 0.0;
            let mut tris = 0;
            for p in &mesh.patches {
                let s = body.face_surface(p.face).unwrap();
                if matches!(s, geom::Surface::Plane { .. }) { tris += p.triangles.len(); continue; }
                for t in &p.triangles {
                    tris += 1;
                    let tri = t.map(|i| mesh.positions[i as usize]);
                    worst = worst.max(sampled_deviation(s, tri, 4));
                }
            }
            let over = worst > delta + eps();
            println!("ROW {name} => OK tris {tris} worst/delta {:.6} {} ms {ms:.1}", worst / delta, if over { "OVER" } else { "" });
        }
        Err(e) => {
            let s = format!("{e:?}");
            println!("ROW {name} => ERR {} ms {ms:.1}", &s[..s.len().min(110)]);
        }
    }
}

#[test]
fn review9026_grooved_shaft_passes() {
    for k in [1usize, 4, 8, 16] {
        for n in [11usize, 13, 17, 23, 29, 31, 37, 41] {
            let d = 1.0 - (PI / n as f64).cos();
            row(&format!("grooved k {k} n {n}"), grooved(0.0, 1.0, 1.5, k), d);
        }
    }
}

#[test]
fn review9026_battery() {
    for x0 in [0.0, 100.0, 900.0] {
        for n in (9..=64).step_by(1) {
            let d = 1.0 - (PI / n as f64).cos();
            row(&format!("capsule x0 {x0} n {n}"), capsule(x0, 1.0, 1.0), d);
            row(&format!("ball x0 {x0} n {n}"), ball(x0, 1.0), d);
            row(&format!("cone x0 {x0} n {n}"), cone(x0, 1.0, 0.5), d);
            row(&format!("apexcone x0 {x0} n {n}"), cone(x0, 1.0, 0.0), d);
            row(&format!("torus x0 {x0} n {n}"), torus(x0, 1.0, 0.25), 1.25 * d);
            row(&format!("torusin x0 {x0} n {n}"), torus(x0, 1.0, 0.25), 0.25 * d);
        }
    }
}

fn zone_at(x0: f64, r: f64, a: f64, b: f64) -> Option<Body<f64>> {
    let p = |t: f64| Point2::new(x0 + r * t.cos(), r * t.sin());
    let bulge = ((b - a) / 4.0).tan();
    let mut chain = Vec::new();
    if a > -PI / 2.0 + 1e-12 { chain.push((Point2::new(x0, r * a.sin()), 0.0)); }
    chain.push((p(a), bulge));
    chain.push((p(b), 0.0));
    if b < PI / 2.0 - 1e-12 { chain.push((Point2::new(x0, r * b.sin()), 0.0)); }
    rev_at(bulge_loop(chain), x0)
}

#[test]
fn review9026_sphere_ties() {
    for x0 in [0.0, 100.0, 900.0] {
        for r in [1.0, 0.3, 2.5] {
            for m in 3..=48usize {
                let d = 4.0 * r * (PI / (4.0 * m as f64)).sin().powi(2);
                row(&format!("ball x0 {x0} r {r} m {m}"), ball(x0, r), d);
                row(&format!("hemi x0 {x0} r {r} m {m}"), zone_at(x0, r, 0.0, PI / 2.0), d);
                row(&format!("band x0 {x0} r {r} m {m}"), zone_at(x0, r, -PI / 4.0, PI / 4.0), d);
                // cylinder n-gon with sphere-cap neighbour at the same radius
                let dc = r * (1.0 - (PI / m as f64).cos());
                row(&format!("capsule x0 {x0} r {r} m {m}"), capsule(x0, r, r), dc);
                row(&format!("grooved x0 {x0} r {r} m {m}"), grooved(x0, r, 1.5 * r, 3), dc);
            }
        }
    }
}
