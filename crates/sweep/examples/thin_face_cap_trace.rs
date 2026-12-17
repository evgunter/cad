//! MEASUREMENT ONLY (embedcorner/thin-face-cap-measure): the tight rim's
//! slab, `rect(2, f·K·ε)` extruded by `(ε, 0, K·ε)`, its faces named and
//! its at-rest gate traced (`CAD_TRACE`). `TFC_F` picks `f` (default
//! 1.002); `TFC_H` scales the height off `K·ε` (default 1).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{Extrusion, extrude};

fn main() {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    let f: f64 = std::env::var("TFC_F").map_or(1.002, |s| s.parse().unwrap());
    let h: f64 = std::env::var("TFC_H").map_or(1.0, |s| s.parse().unwrap());
    println!("TFC eps={eps:e} k={k} f={f} h={h}");
    let w = Vec3::new(eps, 0.0, h * k * eps);
    let profile = Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::polygon([
            Point2::new(0.0, 0.0),
            Point2::new(2.0, 0.0),
            Point2::new(2.0, f * k * eps),
            Point2::new(0.0, f * k * eps),
        ])],
    )
    .validate(tol)
    .unwrap();
    let t0 = std::time::Instant::now();
    let built = match extrude(&profile, Extrusion::Vector(w), tol) {
        Ok(b) => b,
        Err(e) => {
            println!("TFC extrude=Err {e:?}");
            for (key, n, s) in topo::trace_measure::drain() {
                println!("TRACE\t{n}\t{key}\t{s}");
            }
            return;
        }
    };
    println!(
        "TFC extrude=Ok {:.3}s top={:?} bottom={:?}",
        t0.elapsed().as_secs_f64(),
        built.top,
        built.bottom
    );
    let body: &topo::Body<f64> = &built.body;
    for (v, p) in body.vertex_points() {
        println!("VERTEX {v:?} ({:e}, {:e}, {:e})", p.x, p.y, p.z);
    }
    let faces = topo::query::all_faces(body);
    for &fa in &faces {
        println!("FACE {fa:?} {:?}", topo::query::face_surface_kind(body, fa));
        for &fb in &faces {
            if fa < fb {
                if let Some(es) = topo::query::edges_between(body, fa, fb) {
                    for e in es {
                        println!("SHARED {fa:?}/{fb:?} {e:?} {:?}", body.edge_vertices(e));
                    }
                }
            }
        }
    }
    for (key, n, s) in topo::trace_measure::drain() {
        println!("BUILDTRACE\t{n}\t{key}\t{s}");
    }
    let t0 = std::time::Instant::now();
    let r = topo::validate_geometric(body, tol);
    println!("TFC validate {:.3}s {r:?}", t0.elapsed().as_secs_f64());
    for (key, n, s) in topo::trace_measure::drain() {
        println!("TRACE\t{n}\t{key}\t{s}");
    }
}
