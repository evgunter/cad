#![allow(warnings, clippy::all, clippy::pedantic)]
use core::f64::consts::{FRAC_PI_8, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, Body, BooleanResult};

fn tol() -> Tol { Tol::witness() }
fn posed(b: Body<f64>, pose: &Affine3<f64>) -> AtRestBody<f64> {
    let b = topo::transform_rigid(&b, &geom_core::test_support::rigid(pose, tol())).unwrap();
    finished("posed", b, tol())
}
fn prism(chain: Vec<(Point2<f64>, f64)>, z: (f64, f64)) -> Body<f64> {
    let p = Profile::new(SketchPlane::xy(), vec![bulge_loop(chain)]).validate(tol()).unwrap();
    let b = extrude(&p, Extrusion::Distance { depth: z.1 - z.0, side: ExtrudeSide::Along }, tol()).unwrap().body.into_body();
    posed(b, &Affine3::translation(Vec3::new(0.0, 0.0, z.0))).into_body()
}
fn inflected(r1: f64, r2: f64) -> Body<f64> {
    let t = FRAC_PI_8.tan();
    let x = 0.8;
    prism(vec![
        (Point2::new(-1.0, -1.0), 0.0), (Point2::new(x + r1, -1.0), 0.0),
        (Point2::new(x + r1, 1.0 - r1), t), (Point2::new(x, 1.0), -t),
        (Point2::new(x - r2, 1.0 + r2), 0.0), (Point2::new(-1.0, 1.0 + r2), 0.0)], (0.0, 1.0))
}
fn in_a(r1: f64, r2: f64, x: f64, y: f64) -> bool {
    if x < -1.0 || y < -1.0 { return false; }
    if x > 0.8 { x <= 0.8 + r1 && (y <= 1.0 - r1 || (x - 0.8).powi(2) + (y - 1.0 + r1).powi(2) <= r1 * r1) }
    else if x > 0.8 - r2 { y <= 1.0 || (y <= 1.0 + r2 && (x - 0.8).powi(2) + (y - 1.0 - r2).powi(2) >= r2 * r2) }
    else { y <= 1.0 + r2 }
}
fn vol(b: &AtRestBody<f64>) -> f64 { topo::test_support::volume_at("v", b, tol(), 1e-4).volume }
fn run(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, held: f64, slack: f64) {
    let (va, vb) = (vol(a), vol(b));
    for (op, r, want) in [
        ("A+B", topo::union(a, b, tol()), va + vb - held), ("B+A", topo::union(b, a, tol()), va + vb - held),
        ("A&B", topo::intersect(a, b, tol()), held), ("B&A", topo::intersect(b, a, tol()), held),
        ("A-B", topo::subtract(a, b, tol()), va - held), ("B-A", topo::subtract(b, a, tol()), vb - held)] {
        match r {
            Ok(BooleanResult::Body(k)) => {
                let k = finished("r", k.body, tol());
                let v = vol(&k);
                let facts: usize = topo::geometric(&k, tol()).map(|g| k.vertices().map(|(x, _)| g.facts().edges_along(x).count()).sum()).unwrap_or(999);
                println!("{} {what} {op} facts {facts} dv {:e}", if (v - want).abs() < slack { "OK" } else { "WRONG" }, v - want);
            }
            Ok(_) => println!("OTHER {what} {op}"),
            Err(e) => { let s = format!("{e:?}"); println!("REFUSED {what} {op} {}", &s[..s.len().min(330)]); }
        }
    }
}
fn generic(k: usize) -> Affine3<f64> {
    let ax = [Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0), Vec3::new(-6.0 / 7.0, 2.0 / 7.0, 3.0 / 7.0), Vec3::new(1.0 / 9.0, -4.0 / 9.0, 8.0 / 9.0)][k % 3];
    Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.1), ax, 0.7 + 1.1 * k as f64)
}
fn section(r1: f64, r2: f64) -> f64 { // box [.5,1.5]x[.5,1] in A
    0.3 * 0.5 + if r1 <= 0.5 { r1 * 0.5 - (r1 * r1 - PI * r1 * r1 / 4.0) } else { 0.0 }
}
#[test]
fn spans() {
    for (k, (r1, r2)) in [(0.2, 0.2), (0.35, 0.1), (0.05, 0.5)].into_iter().enumerate() {
        let pose = generic(k);
        let a = posed(inflected(r1, r2), &pose);
        for z in [(0.25, 0.75), (0.0, 0.5), (-0.5, 0.5), (0.5, 1.5)] {
            let b = posed(brick((0.5, 1.5), (0.5, 1.0), z, tol()), &pose);
            let h = f64::min(z.1, 1.0) - f64::max(z.0, 0.0);
            run(&format!("spans r {r1} {r2} z {z:?}"), &a, &b, section(r1, r2) * h, 1e-3);
        }
    }
}
#[test]
fn tilted() {
    for (k, deg) in [15.0f64, 40.0, -60.0].into_iter().enumerate() {
        let (r1, r2) = (0.2, 0.2);
        let t = deg.to_radians();
        let tilt = Affine3::rotation_about_axis(Point3::new(0.8, 0.0, 0.5), Vec3::new(0.0, 1.0, 0.0), t);
        let back = Affine3::rotation_about_axis(Point3::new(0.8, 0.0, 0.5), Vec3::new(0.0, 1.0, 0.0), -t);
        let (bx, bz) = ((0.6, 1.3), (0.4, 0.6));
        let mut held = 0.0;
        let n = 300;
        for i in 0..n { for j in 0..n { for l in 0..60 {
            let q = Point3::new(bx.0 + (bx.1 - bx.0) * (i as f64 + 0.5) / n as f64, 0.5 + 0.5 * (j as f64 + 0.5) / n as f64, bz.0 + (bz.1 - bz.0) * (l as f64 + 0.5) / 60.0);
            let p = tilt.transform_point(q);
            if p.z >= 0.0 && p.z <= 1.0 && in_a(r1, r2, p.x, p.y) { held += 1.0; }
        }}}
        held *= (bx.1 - bx.0) * 0.5 * (bz.1 - bz.0) / (n * n * 60) as f64;
        let pose = generic(k);
        let a = posed(inflected(r1, r2), &pose);
        let b = posed(posed(brick(bx, (0.5, 1.0), bz, tol()), &tilt).into_body(), &pose);
        run(&format!("tilted {deg}"), &a, &b, held, 1e-3);
        let _ = back;
    }
}
#[test]
fn arcs_half() {
    // A: y = 1 from (1.2, 1) to (.8, 1), then the hollow up to (.6, 1.2).
    let t = FRAC_PI_8.tan();
    for (k, rho) in [0.3f64, 0.15].into_iter().enumerate() {
        let a0 = prism(vec![(Point2::new(-1.0, -1.0), 0.0), (Point2::new(1.2, -1.0), 0.0), (Point2::new(1.2, 1.0), 0.0),
            (Point2::new(0.8, 1.0), -t), (Point2::new(0.6, 1.2), 0.0), (Point2::new(-1.0, 1.2), 0.0)], (0.0, 1.0));
        // C: top y = 1 for x > .8, falling by an arc of radius rho for x < .8.
        let c0 = prism(vec![(Point2::new(0.8 - rho, 0.2), 0.0), (Point2::new(1.5, 0.2), 0.0), (Point2::new(1.5, 1.0), 0.0),
            (Point2::new(0.8, 1.0), t), (Point2::new(0.8 - rho, 1.0 - rho), 0.0)], (0.25, 0.75));
        let held = 0.5 * (0.4 * 0.8 + rho * 0.8 - (rho * rho - PI * rho * rho / 4.0));
        for (p, pose) in [("rest", Affine3::translation(Vec3::new(0.0, 0.0, 0.0))), ("turned", generic(k))] {
            run(&format!("arc half rho {rho} {p}"), &posed(a0.clone(), &pose), &posed(c0.clone(), &pose), held, 1e-3);
        }
    }
}
#[test]
fn raised() {
    let e = tol().eps();
    let a = posed(inflected(0.2, 0.2), &generic(1));
    for d in [-20.0, -0.9, 0.5, 0.9, 1.5, 3.0, 20.0, 1000.0] {
        let b = posed(brick((0.5, 1.5), (0.5, 1.0 + d * e), (0.25, 0.75), tol()), &generic(1));
        run(&format!("raised {d}"), &a, &b, section(0.2, 0.2) * 0.5, 2e-3);
    }
}
