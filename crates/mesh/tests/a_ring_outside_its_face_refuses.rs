//! probe
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::Body;

fn plate(r_hole: f64, at: f64, az_deg: f64) -> Body<f64> {
    let disc = bulge_loop(vec![
        (Point2::new(1.0, 0.0), 1.0),
        (Point2::new(-1.0, 0.0), 1.0),
    ]);
    let a = az_deg.to_radians();
    let (cx, cy) = (at * a.cos(), at * a.sin());
    let hole = bulge_loop(vec![
        (Point2::new(cx + r_hole, cy), -1.0),
        (Point2::new(cx - r_hole, cy), -1.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![disc, hole])
        .validate(Tol::witness())
        .expect("validates");
    let ex = sweep::Extrusion::Distance {
        depth: 0.1,
        side: sweep::ExtrudeSide::Along,
    };
    sweep::extrude(&vp, ex, Tol::witness())
        .expect("extrudes")
        .body
        .into_body()
}

#[test]
fn probe() {
    for at in [0.97, 0.90] {
        for d in [1e9, 1.0, 0.1, 0.01] {
            let body = plate(0.01, at, 22.5);
            let r = mesh::tessellate(&body, d, Tol::witness());
            match r {
                Ok(m) => println!(
                    "at {at} d {d}: Ok check {:?} tris {:?}",
                    mesh::validate::check_mesh(&m),
                    m.patches
                        .iter()
                        .map(|p| p.triangles.len())
                        .collect::<Vec<_>>()
                ),
                Err(e) => println!("at {at} d {d}: {e:?}"),
            }
        }
    }
}

fn tilted_cone(s: f64, h: f64) -> (Body<f64>, geom_core::Vec3<f64>) {
    use geom_core::{Point3, RigidMotion, Vec2, Vec3};
    let r3 = 3f64.sqrt();
    let v = Vec3::new(1.0 / r3, 1.0 / r3, 1.0 / r3);
    let u = Vec3::new(1.0 / 2f64.sqrt(), -1.0 / 2f64.sqrt(), 0.0);
    let w = u.cross(v);
    let frame = RigidMotion::squared(Point3::origin(), w, u);
    use profile::RawLoop;
    let lp = profile::ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(s, 0.0),
        Point2::new(0.0, h),
    ]);
    let vp = Profile::new(SketchPlane::from_frame(frame), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let b = sweep::revolve(&vp, axis, sweep::Revolution::Full, Tol::witness())
        .unwrap()
        .body
        .into_body();
    (b, v)
}

#[test]
fn probe_cone() {
    let (s, hh) = (0.5, 1.5);
    let (cone, v) = tilted_cone(s, hh);
    let apex = geom_core::Point3::new(v.x * hh, v.y * hh, v.z * hh);
    let m = mesh::tessellate(&cone, 1e9, Tol::witness()).unwrap();
    let mut rim = vec![];
    for b in &m.boundaries {
        let pts: Vec<_> = b.points.iter().map(|&i| m.positions[i as usize]).collect();
        let along = |p: &geom_core::Point3<f64>| p.x * v.x + p.y * v.y + p.z * v.z;
        if pts.len() > 2 && pts.iter().all(|p| along(p).abs() < 1e-9) {
            rim = pts.clone();
        }
        println!("boundary {} pts", pts.len());
    }
    println!(
        "rim {} pts; patches {:?}",
        rim.len(),
        m.patches
            .iter()
            .map(|p| p.triangles.len())
            .collect::<Vec<_>>()
    );
    let fin = topo::test_support::finished("cone", cone, Tol::witness());
    let l = (s * s + hh * hh).sqrt();
    for (k, t, h) in [
        (0usize, 0.005, 0.002),
        (2, 0.005, 0.002),
        (0, 0.004, 0.001),
        (0, 0.3, 0.002),
    ] {
        let (p0, p1) = (rim[k], rim[k + 1]);
        let mid = geom_core::Point3::new(
            (p0.x + p1.x) / 2.0,
            (p0.y + p1.y) / 2.0,
            (p0.z + p1.z) / 2.0,
        );
        let n = (mid.x * mid.x + mid.y * mid.y + mid.z * mid.z).sqrt();
        let on = geom_core::Point3::new(mid.x / n * s, mid.y / n * s, mid.z / n * s);
        let f = t / l;
        let c = geom_core::Point3::new(
            on.x + (apex.x - on.x) * f,
            on.y + (apex.y - on.y) * f,
            on.z + (apex.z - on.z) * f,
        );
        let brick = sweep::test_support::brick::<f64>(
            (c.x - h, c.x + h),
            (c.y - h, c.y + h),
            (c.z - h, c.z + h),
            Tol::witness(),
        );
        let brick = topo::test_support::finished("brick", brick, Tol::witness());
        let res = topo::boolean_op_with(
            topo::BooleanOp::Subtract,
            &fin,
            &brick,
            topo::SweepStrategy::Realized,
            Tol::witness(),
        );
        let body = match res {
            Err(e) => {
                println!("k {k} t {t} h {h}: boolean refused {e:?}");
                continue;
            }
            Ok(br) => match br.body() {
                Some(b) => b.body.clone(),
                None => {
                    println!("empty");
                    continue;
                }
            },
        };
        println!("k {k} t {t} h {h}: faces {}", body.faces().count());
        for d in [1e9, 1.0, 0.1, 0.01, 0.003, 0.001] {
            match mesh::tessellate(&body, d, Tol::witness()) {
                Ok(m) => println!(
                    "  d {d}: Ok check {:?} tris {:?}",
                    mesh::validate::check_mesh(&m),
                    m.patches
                        .iter()
                        .map(|p| (p.face, p.triangles.len()))
                        .collect::<Vec<_>>()
                ),
                Err(e) => println!("  d {d}: {e:?}"),
            }
        }
    }
}
