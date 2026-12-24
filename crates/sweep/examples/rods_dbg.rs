//! PROBE: `rods_dbg <seed> <count> | rods_dbg one px py pz dx dy dz w op`.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom_core::{Affine3, Band, Mat3, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop as _, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve, test_support::finished};
use topo::Body;
use topo::clearance::{Budgets, Embedding, embedded};
fn framed_bar(o: Point3<f64>, d: Vec3<f64>, t0: f64, t1: f64, w: f64) -> Body<f64> {
    let d = d.normalize(); let u = d.cross(Vec3::new(0.0, 1.0, 0.0)).normalize(); let v = d.cross(u); let h = w / 2.0;
    let lp = ProfileLoop::polygon([Point2::new(-h, -h), Point2::new(h, -h), Point2::new(h, h), Point2::new(-h, h)]);
    let plane = SketchPlane::from_frame(geom_core::test_support::rigid(&Affine3::from_parts(Mat3::from_cols(u, v, d), (o + d * t0) - Point3::origin()), Tol::witness()));
    let vp = Profile::new(plane, vec![lp]).validate(Tol::witness()).unwrap();
    sweep::extrude(&vp, sweep::Extrusion::Distance { depth: t1 - t0, side: sweep::ExtrudeSide::Along }, Tol::witness()).unwrap().body.into_body()
}
fn main() {
    let tol = Tol::witness();
    let a: Vec<String> = std::env::args().skip(1).collect();
    let donut = revolve(&Profile::new(SketchPlane::xy(), vec![bulge_loop(vec![(Point2::new(2.0, -0.5), 1.0), (Point2::new(2.0, 0.5), 1.0)])]).validate(tol).unwrap(), RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, Revolution::Full, tol).unwrap().body.into_body();
    let donut = finished("donut", donut, tol);
    let band = Band::linear(tol).unwrap();
    let ask = |p: Point3<f64>, d: Vec3<f64>, w: f64, only: Option<usize>| {
        let rod = finished("rod", framed_bar(p, d, -4.0, 4.0, w), tol);
        for op in 0..3 {
            if only.is_some_and(|k| k != op) { continue }
            let r = match op { 0 => topo::subtract(&donut, &rod, tol), 1 => topo::subtract(&rod, &donut, tol), _ => topo::intersect(&donut, &rod, tol) };
            let Ok(topo::BooleanResult::Body(b)) = r else { continue };
            let body = b.body.into_body(); let g = topo::geometric(&body, tol).unwrap();
            if std::env::var_os("RUNS").is_some() { for r in g.edge_runs_beside_their_stations() { println!("RUN {:?} span {:?} kept {:?} stations {} {:?}", r.carrier.kind(), r.span, r.kept.length(), r.stations.len(), r.stations.iter().map(|q| format!("{:.6},{:.6},{:.6}", q.x, q.y, q.z)).collect::<Vec<_>>()); } }
            for (solid, _) in body.solids() {
                let faces = body.faces_of_solid(solid).unwrap();
                let e = embedded(&g, faces.clone(), band, Budgets { max_cell_pairs: 1 << 16, ..Budgets::MIN_SEPARATION });
                let ok = matches!(e.verdict, Embedding::Embedded);
                if !ok || only.is_some() { println!("{} op {op} rod {:?} {:?} {:?} {:?} {:?} {:?} {w:?}: {} faces {} splits {}", if ok { "ok" } else { "BAD" }, p.x, p.y, p.z, d.x, d.y, d.z, faces.len(), e.receipt.splits, format!("{:?}", e.verdict).chars().take(170).collect::<String>()); }
            }
        }
    };
    if a[0] == "bore" {
        let gap = a[1].parse::<f64>().unwrap() * band.escalate();
        let b = sweep::tube_along_arc_hollow::<f64>(sweep::test_support::tube_frame(Point3::new(0.0, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_x(), tol), 2.0, sweep::TubeWindow::Full, 0.5, 0.5 - gap, tol).unwrap().body;
        for (k, f) in b.faces() { println!("REC {k:?} {f:?}"); }
        let e = embedded(&b.geometric(), b.faces().map(|(k, _)| k).collect(), band, Budgets { max_cell_pairs: 1 << 16, ..Budgets::MIN_SEPARATION });
        println!("BORE {} bands zero {:e} escalate {:e}: {:?} {:?}", a[1], band.zero(), band.escalate(), e.verdict, e.receipt); return
    }
    if a[0] == "fuzz" {
        let mut rng = test_utils::fuzz::start("germ_torus_rods");
        for _ in 0..a[1].parse::<usize>().unwrap() {
            let theta = rng.range(0.0, std::f64::consts::TAU); let phi = rng.range(0.0, std::f64::consts::TAU);
            let s = 0.45 * rng.unit().sqrt(); let rho = 2.0 + s * phi.cos();
            let p = Point3::new(rho * theta.cos(), s * phi.sin(), rho * theta.sin());
            let z = rng.range(-1.0, 1.0); let az = rng.range(0.0, std::f64::consts::TAU); let q = (1.0 - z * z).sqrt();
            let mut d = Vec3::new(q * az.cos(), z, q * az.sin());
            if d.cross(Vec3::new(0.0, 1.0, 0.0)).norm() < 0.05 { d = Vec3::new(1.0, 0.1, 0.0); }
            let w = rng.range(1e-3, 0.1);
            println!("ROD {:?} {:?} {:?} {:?} {:?} {:?} {w:?}", p.x, p.y, p.z, d.x, d.y, d.z);
            if a.len() > 2 { for op in 0..3 { ask(p, d, w, Some(op)); } }
        }
        return
    }
    if a[0] == "one" { let x: Vec<f64> = a[1..].iter().map(|s| s.parse().unwrap()).collect(); ask(Point3::new(x[0], x[1], x[2]), Vec3::new(x[3], x[4], x[5]), x[6], Some(x[7] as usize)); return }
    let mut s: u64 = a[0].parse::<u64>().unwrap().wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let mut unit = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 };
    let tau = std::f64::consts::TAU;
    for _ in 0..a[1].parse::<usize>().unwrap() {
        let (theta, phi, q) = (tau * unit(), tau * unit(), 0.45 * unit().sqrt());
        let rho = 2.0 + q * phi.cos();
        let p = Point3::new(rho * theta.cos(), q * phi.sin(), rho * theta.sin());
        let (z, az) = (2.0 * unit() - 1.0, tau * unit());
        let c = (1.0f64 - z * z).sqrt();
        ask(p, Vec3::new(c * az.cos(), z, c * az.sin()), 1e-3 + 0.099 * unit(), None);
    }
    println!("done {}", a[0]);
}
