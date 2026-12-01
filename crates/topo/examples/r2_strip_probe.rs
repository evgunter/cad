//! Review probe (PR 7262, reviewer r2): the 100 x 1 strip hinged on its
//! long side, built through `prism_ops` and asked through the public
//! door `topo::edge_wedge`, and the finish (tier 3) over the body.
//! Not a test: run with `cargo run -p topo --example r2_strip_probe`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use geom_core::{Band, Tol};
use topo::Body;
use topo::test_support::{FaceGeometry, describe_as_intersections, identity_map, prism_ops};

fn main() {
    if std::env::var("TIMING").is_ok() {
        timing();
        return;
    }
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let h: f64 = std::env::var("STRIP_H").ok().and_then(|s| s.parse().ok()).unwrap_or(100.0);
    let k: f64 = std::env::var("STRIP_K").ok().and_then(|s| s.parse().ok()).unwrap_or(4.0);
    // theta * (h/2) = k * escalate.
    let theta = k * band.escalate() / (h / 2.0);
    println!(
        "eps {:e} zero {:e} escalate {:e}; H {h} theta {theta:e}; theta*1 {:e} (true stand-off of the strip), theta*H/2 {:e}",
        tol.eps(),
        band.zero(),
        band.escalate(),
        theta,
        theta * h / 2.0
    );
    // A(0,0) B(1,0) C(2,theta) D(2,3) E(0,3): the side faces AB and BC
    // meet on the vertical edge at B (length H), turned by theta.
    let profile = [(0.0, 0.0), (1.0, 0.0), (2.0, theta), (2.0, 3.0), (0.0, 3.0)];
    let mut body = Body::<f64>::new();
    prism_ops(&mut body, &profile, (0.0, h), identity_map, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut body, tol);
    for view in body.edge_views() {
        let Some(curve) = view.certified() else { continue };
        let (t0, t1) = curve.params();
        let (a, b) = (curve.carrier().eval(t0), curve.carrier().eval(t1));
        let hinge = (a.x - 1.0).abs() < 1e-12 && (b.x - 1.0).abs() < 1e-12 && a.y.abs() < 1e-12 && b.y.abs() < 1e-12;
        if !hinge {
            continue;
        }
        let verdict = topo::edge_wedge(&body, view.key(), band);
        println!("hinge edge {:?}: {a:?} -> {b:?}", view.key());
        reach_line(&body, view.key(), band);
        println!("  edge_wedge verdict: {verdict:?}");
    }
    match topo::test_support::validate_completed(&body, tol) {
        Ok(()) => println!("finish: passes"),
        Err(findings) => {
            println!("finish: {} findings", findings.len());
            for f in findings.iter().take(10) {
                println!("  {f:?}");
            }
        }
    }
}

fn reach_line(body: &Body<f64>, edge: topo::EdgeKey, band: Band) {
    let read = topo::edge_wedge_reach(body, edge, band).unwrap();
    let bounds = read.bounds();
    println!(
        "  reach: below {:e}, above {:?}",
        bounds.below().length(),
        bounds.above().map(|a| a.length())
    );
}

/// C9: one finish (tier 3 included) on a many-faced prism, timed; a
/// circle's polygon (every edge a definite corner) and a square whose
/// sides are split into collinear runs (every split edge a Zero).
pub fn timing() {
    let tol = Tol::witness();
    let n: usize = std::env::var("TIMING_N").ok().and_then(|s| s.parse().ok()).unwrap_or(256);
    let circle: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / n as f64;
            (a.cos(), a.sin())
        })
        .collect();
    let per = n / 4;
    let mut square = Vec::new();
    for (x0, y0, dx, dy) in [(-1.0, -1.0, 2.0, 0.0), (1.0, -1.0, 0.0, 2.0), (1.0, 1.0, -2.0, 0.0), (-1.0, 1.0, 0.0, -2.0)] {
        for j in 0..per {
            let s = j as f64 / per as f64;
            square.push((x0 + dx * s, y0 + dy * s));
        }
    }
    for (name, profile) in [("circle polygon", circle), ("split square", square)] {
        let mut body = Body::<f64>::new();
        prism_ops(&mut body, &profile, (0.0, 1.0), identity_map, FaceGeometry::Certified, tol);
        describe_as_intersections(&mut body, tol);
        for round in 0..2 {
            let t = std::time::Instant::now();
            let r = topo::test_support::validate_completed(&body, tol);
            println!(
                "timing {name} n={n} round {round}: {:.3} s, {}",
                t.elapsed().as_secs_f64(),
                match &r {
                    Ok(()) => "passes".to_string(),
                    Err(f) => format!("{} findings, first {:?}", f.len(), f.first().map(|f| format!("{f:?}").chars().take(120).collect::<String>())),
                }
            );
        }
    }
}
