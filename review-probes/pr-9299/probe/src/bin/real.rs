use geom_core::{Point2, Point3, Tol, Vec3};
use mesh::{read_bounds, tessellate};
use profile::{Profile, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::AtRestBody;
use std::time::Instant;
fn tol() -> Tol { Tol::witness() }
fn ball(r: f64) -> AtRestBody<f64> { topo::test_support::finished("the ball", sweep::test_support::ball_poled_y(r, Vec3::new(0.0, 0.0, 0.0), tol()), tol()) }
fn bored(b: f64, r: f64) -> AtRestBody<f64> {
    let ball = ball(b);
    let circle = profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, -2.0));
    let section = Profile::new(plane, vec![circle.into()]).validate(tol()).unwrap();
    let rod = extrude(&section, Extrusion::Distance { depth: 4.0, side: ExtrudeSide::Along }, tol()).unwrap().body;
    topo::subtract(&ball, &rod, tol()).expect("subtracts").body().expect("body").body.clone()
}
fn run(name: &str, body: &AtRestBody<f64>, deltas: &[f64]) {
    for &d in deltas {
        let t0 = Instant::now();
        let m = match tessellate(body, d, tol()) { Ok(m) => m, Err(e) => { println!("{name} δ={d:e}: tessellate refused {e:?}"); continue; } };
        let tt = t0.elapsed().as_secs_f64();
        let n: usize = m.patches.iter().map(|p| p.triangles.len()).sum();
        let solids: std::collections::HashSet<_> = m.patches.iter().map(|p| p.solid).collect();
        let t1 = Instant::now();
        let r = read_bounds(&m).map(|_| ());
        let tr = t1.elapsed().as_secs_f64();
        let vol = mesh::validate::signed_volume(&m);
        println!("{name} δ={d:e}: {n} tris, {} solids, chordal={:e}, tessellate {tt:.4} s, read {tr:.4} s ({:.2} us/tri, {:.1}% of tessellate), vol {vol:.6}, {}", solids.len(), m.chordal, tr * 1e6 / n as f64, 100.0 * tr / tt,
            match r { Ok(()) => "PASS".into(), Err(e) => format!("REFUSE {e}").chars().take(230).collect::<String>() });
    }
}
fn main() {
    run("ball r=1", &ball(1.0), &[1.0, 1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6]);
    run("bored ball 1.05/1.0", &bored(1.05, 1.0), &[1.0, 0.3, 0.1, 5e-2, 2e-2, 5e-3, 1e-3, 1e-4]);
    run("thin ring", &bored(1.0, (1.0f64 - 0.01).sqrt()), &[1e-1, 2e-2, 5e-3, 1e-3, 2e-4, 2e-5]);
}
