//! Review probe (PR 7262 delta, reviewer r2): a profile touching the
//! revolve axis along a short segment, its far side a big arc, revolved
//! by 2π − θ. The two wedge caps meet on the axis segment: their
//! vertices stand within about 0.05 of its middle, their arcs about 2.
//! `cargo run -p sweep --example r2_revolve_probe`; env `K` (θ =
//! K·zero), `C` (the axis segment), `W` (the short legs), `R` (radius).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use geom_core::{Band, Point2, Tol, Vec2};
use profile::{Profile, ProfileLoop, SketchPlane};
use sweep::{Revolution, RevolveAxis, revolve};

fn env(k: &str, d: f64) -> f64 {
    std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d)
}

fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let gap = env("K", 10.0) * band.zero();
    let (c, w, r) = (env("C", 0.1), env("W", 0.01), env("R", 1.0));
    let half = c / 2.0;
    let x0 = w + (r * r - half * half).sqrt();
    let (pa, pb) = (Point2::new(0.0, -half), Point2::new(0.0, half));
    let (qa, qb) = (Point2::new(w, -half), Point2::new(w, half));
    // The arc from qa counterclockwise about (x0, 0) round the far side
    // to qb.
    let delta = (half).atan2(x0 - w);
    let lp: ProfileLoop<f64> = profile::RawLoop::new([
        (pb, profile::Segment::Line),
        (pa, profile::Segment::Line),
        (
            qa,
            profile::Segment::Arc(geom_core::Arc2 {
                centre: Point2::new(x0, 0.0),
                radius: r,
                sweep: std::f64::consts::TAU - 2.0 * delta,
            }),
        ),
        (qb, profile::Segment::Line),
    ]);
    println!(
        "eps {:e} zero {:e} escalate {:e}; gap {gap:e} (revolve by 2π − gap), c {c}, w {w}, r {r}",
        tol.eps(),
        band.zero(),
        band.escalate()
    );
    let profile = match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol) {
        Ok(p) => p,
        Err(e) => {
            println!("profile refused: {e:?}");
            return;
        }
    };
    let built = match revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Partial(env("A", std::f64::consts::TAU) - gap),
        tol,
    ) {
        Ok(b) => b,
        Err(e) => {
            let s = format!("{e:?}");
            println!("revolve refused: {}", s.chars().take(1500).collect::<String>());
            return;
        }
    };
    let body = built.body.into_body();
    println!("revolve built a finished body");
    for view in body.edge_views() {
        let Some(curve) = view.certified() else { continue };
        let (t0, t1) = curve.params();
        let (a, b) = (curve.carrier().eval(t0), curve.carrier().eval(t1));
        if a.x.abs() < 1e-9 && a.z.abs() < 1e-9 && b.x.abs() < 1e-9 && b.z.abs() < 1e-9 {
            println!("axis edge {:?}: {a:?} -> {b:?}", view.key());
            reach_line(&body, view.key(), band);
            let v = format!("{:?}", topo::edge_wedge(&body, view.key(), band));
            println!("  edge_wedge: {}", v.chars().take(600).collect::<String>());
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
