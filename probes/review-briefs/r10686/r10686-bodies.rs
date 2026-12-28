//! Scratch: cut pipes whose joint is a meridian of a torus on both sides, or on one.
#![allow(clippy::all, unused)]
#[path = "../tests/revolve_common/mod.rs"]
mod revolve_common;
use revolve_common::{axis_y, donut_profile, validated};
use profile::test_support::bulge_loop;
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, revolved_about_y};
use sweep::{Revolution, revolve};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::test_support::finished;
use topo::{AtRestBody, Body};

fn placed(b: Body<f64>, by: &Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    let by = geom_core::test_support::rigid(by, tol);
    let b = finished("before the move", b, tol);
    finished("moved", topo::transform_rigid(&b, &by).expect("moves"), tol)
}
fn elbow(big: f64, r: f64, turn: f64, tol: Tol) -> Body<f64> {
    let p = bulge_loop(vec![(Point2::new(big, -r), 1.0), (Point2::new(big, r), 1.0)]);
    revolve(&validated(vec![p]), axis_y(), Revolution::Partial(turn), tol).expect("revolves").body.into_body()
}
fn rot(axis: Vec3<f64>, a: f64, by: Vec3<f64>) -> Affine3<f64> {
    Affine3::from_parts(Affine3::rotation_about_axis(Point3::origin(), axis, a).linear, by)
}
fn join(a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) -> AtRestBody<f64> {
    let j = topo::union(a, b, tol).expect("joins");
    finished("joined", j.body().expect("a body").body.clone(), tol)
}
fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let pi = core::f64::consts::PI;
    let want = std::env::args().nth(1).unwrap_or_default();
    let first = finished("elbow", elbow(2.0, 0.5, 1.5, tol), tol);
    let mut pipes: Vec<(&str, AtRestBody<f64>)> = Vec::new();
    let s = placed(elbow(2.0, 0.5, 1.5, tol), &rot(Vec3::unit_y(), pi, Vec3::new(4.0, 0.0, 0.0)), tol);
    pipes.push(("S-bend 2,2", join(&first, &s, tol)));
    // the leg of the PR's own pipe, to be cut far from the axis too
    let leg = revolved_about_y([(0.0, 0.0), (0.5, 0.0), (0.5, 1.0), (0.0, 1.0)].map(|(r, y)| (Point2::new(r, y), 0.0)).to_vec(), Revolution::Full, tol);
    let leg = placed(leg, &rot(Vec3::unit_x(), pi / 2.0, Vec3::new(2.0, 0.0, 0.0)), tol);
    pipes.push(("leg", join(&first, &leg, tol)));
    let c = placed(elbow(3.0, 0.5, 1.0, tol), &rot(Vec3::unit_x(), pi, Vec3::new(-1.0, 0.0, 0.0)), tol);
    pipes.push(("C-bend 2,3", join(&first, &c, tol)));
    for (name, pipe) in &pipes {
        if !name.starts_with(&want) { continue }
        println!("{name}: {} faces", pipe.faces().count());
        for x0 in [2.1, 2.35, 1.75] {
            for lean in [1.0, -1.0, 0.8, -0.8, 1.3, -1.3] {
                let block = brick::<f64>((0.0, 4.0), (-2.0, 2.0), (-6.0, 6.0), tol);
                let block = placed(block, &rot(Vec3::unit_y(), lean, Vec3::new(x0, 0.0, 0.0)), tol);
                for (op, built) in [("less", topo::subtract(pipe, &block, tol)), ("within", topo::intersect(pipe, &block, tol))] {
                    let built = match built { Ok(b) => b, Err(e) => { println!("{name} {op} {x0} {lean}: not built {}", format!("{e:?}").chars().take(160).collect::<String>()); continue } };
                    let Some(body) = built.body() else { println!("{name} {op} {x0} {lean}: no body"); continue };
                    let b = &body.body;
                    let faces: Vec<_> = b.faces().map(|(f, _)| f).collect();
                    let n = faces.len();
                    let t = std::time::Instant::now();
                    let v = embedded(&b.geometric(), faces, band, Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 }).verdict;
                    println!("{name} {op} x0 {x0} lean {lean}: {n} faces, {} ({:?})", format!("{v:?}").chars().take(330).collect::<String>(), t.elapsed());
                }
            }
        }
    }
}
