//! Round 4 bench: one Boolean and one mesh on prisms with many straight edges.
use pncad::prelude::*;
use pncad::tolerance::Tol;
use std::hint::black_box;
use std::time::Instant;

/// A star prism of `n` points about `(cx, 0)`, from `z0` up by `h`.
fn star(n: usize, cx: f64, r: f64, z0: f64, h: f64) -> Body<f64> {
    let at = |k: usize| {
        let a = std::f64::consts::PI * (k as f64 + 0.137) / n as f64;
        let q = if k % 2 == 0 { r } else { r * 0.93 };
        p2(cx + q * a.cos(), q * a.sin())
    };
    let mut t = Open.at(at(0)).line_to(at(1), Tol::witness()).expect("side");
    for k in 2..2 * n {
        t = t.line_to(at(k), Tol::witness()).expect("side");
    }
    let l = t.line_to(Start, Tol::witness()).expect("closes");
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3::<f64>(0.0, 0.0, z0)));
    let profile = validated(plane, vec![l.into()], Tol::witness()).expect("profile");
    extrude(&profile, Extrusion::Distance { depth: real(h), side: ExtrudeSide::Along }, Tol::witness())
        .expect("extrudes")
        .body
        .into_body()
}
fn times(name: &str, reps: usize, mut f: impl FnMut()) {
    let mut v: Vec<f64> = (0..reps)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    v.sort_by(f64::total_cmp);
    println!("{name:28} min {:9.3} ms  median {:9.3} ms", v[0], v[v.len() / 2]);
}
fn main() {
    let fin = |b| pncad::topo::finish(pncad::topo::Built::of(b), Tol::witness()).expect("finishes");
    let n: usize = std::env::args().nth(1).map_or(40, |s| s.parse().unwrap());
    let (a, b) = (fin(star(n, 0.0, 1.0, 0.0, 1.0)), fin(star(n, 0.31, 0.9, 0.37, 1.0)));
    let u = union(&a, &b, Tol::witness()).expect("union");
    times("build+finish one prism", 15, || {
        black_box(fin(star(n, 0.0, 1.0, 0.0, 1.0)));
    });
    times("union of two prisms", 15, || {
        black_box(union(black_box(&a), black_box(&b), Tol::witness()).expect("union"));
    });
    times("mesh the prism", 25, || {
        black_box(tessellate(black_box(&a), 1e-4, Tol::witness()).expect("mesh"));
    });
    let _ = u;
}
