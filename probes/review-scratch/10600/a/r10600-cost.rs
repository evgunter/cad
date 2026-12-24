#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, prism, revolved_about_y};

#[test]
fn r10600_cost() {
    let tol = Tol::witness();
    let p = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    let rev = |v| revolved_about_y(v, sweep::Revolution::Full, tol);
    let bodies = [
        ("drum", prism(vec![p(1.0, 0.0, 1.0), p(-1.0, 0.0, 1.0)], 1.0, tol)),
        ("frustum", rev(vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.5, 1.0, 0.0), p(0.0, 1.0, 0.0)])),
        ("ball", rev(vec![p(0.0, -1.0, 1.0), p(0.0, 1.0, 0.0)])),
        ("ring", rev(vec![p(1.5, 0.0, 1.0), p(2.5, 0.0, 1.0)])),
    ];
    for (name, body) in bodies {
        let body = finished(name, body, tol);
        for phi in [0.05f64, 0.7, 2.2] {
            for deep in [0.0, 1e-7, 1e-5, 1e-3, 5e-2] {
                for lean in [0.0f64, 1e-4, 1e-2, 0.3] {
                    let (s, c) = phi.sin_cos();
                    // a wall point and its normal
                    let (at, n, up) = match name {
                        "drum" => (Point3::new(c, s, 0.4), Vec3::new(c, s, 0.0), Vec3::new(0.0, 0.0, 1.0)),
                        "frustum" => {
                            let k = 1.25f64.sqrt();
                            (Point3::new(0.75 * c, 0.5, 0.75 * s), Vec3::new(c / k, 0.5 / k, s / k), Vec3::new(-0.5 * c / k, 1.0 / k, -0.5 * s / k))
                        }
                        "ball" => (Point3::new(0.8 * c, 0.6, 0.8 * s), Vec3::new(0.8 * c, 0.6, 0.8 * s), Vec3::new(-0.6 * c, 0.8, -0.6 * s)),
                        _ => (Point3::new(2.4 * c, 0.3, 2.4 * s), Vec3::new(0.8 * c, 0.6, 0.8 * s), Vec3::new(-0.6 * c, 0.8, -0.6 * s)),
                    };
                    if deep == 0.0 && lean == 0.0 { continue; }
                    let n2 = n * lean.cos() + up * lean.sin();
                    let plane = topo::test_support::split_plane(at - n * deep, n2, tol);
                    let t = std::time::Instant::now();
                    let got = topo::splitting::split(&body, &plane, tol);
                    let said = match got {
                        Ok(_) => "ok".to_string(),
                        Err(e) => format!("{e:?}").chars().take(330).collect(),
                    };
                    println!("ROW {name} phi {phi} deep {deep:e} lean {lean:e} | {:.2}s | {said}", t.elapsed().as_secs_f64());
                }
            }
        }
    }
}
