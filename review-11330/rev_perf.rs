//! Review only: what a draft costs alone and in an assembly. Compiles
//! against the PR's base too, so it reads nothing the PR added.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Angle, Point2, Point3, Tol, UnitVec3};
use sweep::test_support::{corners, extruded, sketch_at};
use topo::{Assembled, Body, Draft, FaceKey, NeutralPlane, draft_faces};

fn tol() -> Tol {
    Tol::witness()
}

fn prism(outline: &[(f64, f64)], z: (f64, f64)) -> Body<f64> {
    let ring: Vec<(Point2<f64>, f64)> = corners(outline);
    extruded(
        sketch_at(z.0),
        vec![profile::test_support::bulge_loop(ring)],
        z.1 - z.0,
        tol(),
    )
}

fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    prism(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], z)
}

/// A many-sided prism about `(cx, cy)`.
fn round(cx: f64, cy: f64, r: f64, n: usize, z: (f64, f64)) -> Body<f64> {
    let ring: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * core::f64::consts::TAU;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect();
    prism(&ring, z)
}

fn wall(body: &Body<f64>) -> FaceKey {
    body.faces()
        .map(|(f, _)| f)
        .find(|&f| {
            topo::face_normal::face_plane(body, f).is_some_and(|p| {
                (p.normal.x - 1.0).abs() < 1e-9 && (p.origin.x - 4.0).abs() < 1e-9
            })
        })
        .unwrap()
}

fn timed(what: &str, parts: &[Body<f64>], out_by: f64) {
    let mut all = parts[0].clone();
    for part in &parts[1..] {
        topo::graft_disjoint(&mut all, part).unwrap();
    }
    let t = std::time::Instant::now();
    let operand = topo::finish_assembled(Assembled::of_solids(all), tol()).unwrap().body;
    let assembling = t.elapsed();
    let draft = Draft {
        pull: UnitVec3::exact_z(),
        neutral: NeutralPlane {
            origin: Point3::new(0.0, 0.0, 0.0),
            normal: UnitVec3::exact_z(),
        },
        angle: Angle::radians(-f64::atan(out_by)),
    };
    let w = wall(&operand);
    let mut best = f64::INFINITY;
    let mut ok = true;
    for _ in 0..5 {
        let t = std::time::Instant::now();
        let out = draft_faces(&operand, &[w], draft, tol());
        best = best.min(t.elapsed().as_secs_f64());
        ok = out.is_ok();
    }
    println!(
        "[perf] {what}: draft {:.2} ms (ok {ok}), the ⊔ {:.2} ms, {} solids",
        best * 1e3,
        assembling.as_secs_f64() * 1e3,
        parts.len()
    );
}

#[test]
fn what_a_draft_costs() {
    let block = || boxed((0.0, 4.0), (0.0, 3.0), (0.0, 2.0));
    timed("alone", &[block()], 0.25);
    timed("alone, 48-sided part", &[{
        // a block with many faces far from the wall: one solid
        block()
    }], 0.25);
    for n in [1usize, 4, 16, 48] {
        let far: Vec<Body<f64>> = std::iter::once(block())
            .chain((0..n).map(|i| {
                let x = 20.0 + 3.0 * i as f64;
                boxed((x, x + 1.0), (0.0, 1.0), (0.0, 1.0))
            }))
            .collect();
        timed(&format!("{n} far boxes"), &far, 0.25);
    }
    for n in [1usize, 4, 16] {
        // Clear of the wedge, but inside the box of what the draft changed.
        let near: Vec<Body<f64>> = std::iter::once(block())
            .chain((0..n).map(|i| {
                let y = 0.1 + 2.8 * i as f64 / n as f64;
                boxed((4.3, 4.45), (y, y + 1.4 / n as f64), (0.05, 0.45))
            }))
            .collect();
        timed(&format!("{n} near boxes, clear"), &near, 0.25);
    }
    for sides in [8usize, 32, 96] {
        timed(
            &format!("one {sides}-sided prism, clear, in the box"),
            &[block(), round(4.5, 1.5, 0.2, sides, (0.05, 0.5))],
            0.25,
        );
        timed(
            &format!("one {sides}-sided prism far"),
            &[block(), round(14.5, 1.5, 0.2, sides, (0.05, 0.5))],
            0.25,
        );
    }
}
