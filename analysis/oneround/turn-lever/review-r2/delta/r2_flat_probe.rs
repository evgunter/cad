//! Review probe (PR 7262 delta, reviewer r2): a circle with a short
//! tangent flat, extruded through the public sketch door, its flat
//! turned `θ` off the circle's tangent at one end, so the wedge there
//! reads in band at the vertices' reach and past it at the faces'.
//! `cargo run -p sweep --example r2_flat_probe`; env `K` (θ = K·zero),
//! `H` (height), `G` (the arc's gap), `S` (the flat's first leg).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use geom_core::{Band, Point2, Tol};
use profile::{Profile, ProfileLoop};
use sweep::test_support::sketch_at;
use sweep::{ExtrudeSide, Extrusion, extrude};

fn env(k: &str, d: f64) -> f64 {
    std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d)
}

fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let theta = env("K", 15.0) * band.zero();
    let (h, g, s) = (env("H", 0.01), env("G", 0.05), env("S", 0.01));
    // P1 = (1, 0): the arc leaves it counterclockwise, heading +y. P0 is
    // `s` behind P1 on a line turned `θ` left of that tangent; P2 is the
    // arc's end, `g` short of a whole turn.
    let p1 = Point2::new(1.0, 0.0);
    let p0 = Point2::new(1.0 - s * theta.sin(), -s * theta.cos());
    let p2 = Point2::new(g.cos(), -g.sin());
    let lp: ProfileLoop<f64> = profile::RawLoop::new([
        (
            p1,
            profile::Segment::Arc(geom_core::Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: 1.0,
                sweep: std::f64::consts::TAU - g,
            }),
        ),
        (p2, profile::Segment::Line),
        (p0, profile::Segment::Line),
    ]);
    println!(
        "eps {:e} zero {:e} escalate {:e}; theta {theta:e}, h {h}, gap {g}, flat leg {s}",
        tol.eps(),
        band.zero(),
        band.escalate()
    );
    let profile = match Profile::new(sketch_at(0.0), vec![lp]).validate(tol) {
        Ok(p) => p,
        Err(e) => {
            println!("profile refused: {e:?}");
            return;
        }
    };
    let built = match extrude(
        &profile,
        Extrusion::Distance {
            depth: h,
            side: ExtrudeSide::Along,
        },
        tol,
    ) {
        Ok(b) => b,
        Err(e) => {
            println!("extrude refused: {e:?}");
            return;
        }
    };
    let body = built.body.into_body();
    for view in body.edge_views() {
        let Some(curve) = view.certified() else { continue };
        let (t0, t1) = curve.params();
        let (a, b) = (curve.carrier().eval(t0), curve.carrier().eval(t1));
        let at_p1 = |p: geom_core::Point3<f64>| (p.x - 1.0).abs() < 1e-9 && p.y.abs() < 1e-9;
        if at_p1(a) && at_p1(b) {
            println!("edge at P1 {:?}: {a:?} -> {b:?}", view.key());
            reach_line(&body, view.key(), band);
            println!("  edge_wedge: {:?}", topo::edge_wedge(&body, view.key(), band));
        }
    }
    match topo::finish(topo::Built::of(body.clone()), tol) {
        Ok(_) => println!("finish: passes (a finished body)"),
        Err(e) => {
            let v: Vec<_> = e.as_slice().iter().take(6).map(|f| format!("{f:?}")).collect();
            println!("finish refuses: {} findings", e.as_slice().len());
            for f in v {
                println!("  {}", f.chars().take(400).collect::<String>());
            }
        }
    }
}

fn reach_line(body: &topo::Body<f64>, edge: topo::EdgeKey, band: Band) {
    let read = topo::edge_wedge_reach(body, edge, band).unwrap();
    println!(
        "  reach: below {:e}, above {:?}",
        read.below().length(),
        read.bounds().above(band).map(|a| a.length())
    );
}
