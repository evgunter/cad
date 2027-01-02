//! Reviewer probe: coaxial against leaned at the band's edge; the split's words; a truncated cone.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_z, finished, revolved_about_y};
use topo::{AtRestBody, intersect, subtract, union};
fn tol() -> Tol {
    Tol::witness()
}
fn cone(t: f64, h: f64, w: f64) -> AtRestBody<f64> {
    finished(
        "cone",
        revolved_about_y(
            vec![
                (Point2::new(0.0, -h), 0.0),
                (Point2::new(h * t, -h), 0.0),
                (Point2::new(0.0, 0.0), 0.0),
            ],
            if w > 6.2 {
                sweep::Revolution::Full
            } else {
                sweep::Revolution::Partial(w)
            },
            tol(),
        ),
        tol(),
    )
}
fn s<T>(r: &Result<T, topo::BooleanError>) -> String {
    match r {
        Ok(_) => "OK".into(),
        Err(e) => {
            format!("{e:?}").chars().take(90).collect::<String>()
                + " :: "
                + &format!("{e}").chars().take(200).collect::<String>()
        }
    }
}
fn main() {
    let eps = tol().eps();
    for lean in [0.0f64, 1e-7, 1e-3, 0.3] {
        for k in [
            0.0,
            0.9,
            -0.9,
            1.0 - 6e-7,
            -(1.0 - 6e-7),
            1.0 - 1e-7,
            1.0 - 1e-5,
        ] {
            for r in [0.05, 0.4, 2.0] {
                let m = Vec3::new(lean.sin(), lean.cos(), 0.0);
                let b = finished("ball", ball_poled_z(r, m * (r + k * eps), tol()), tol());
                let c = cone(1.0, 1.0, 7.0);
                println!(
                    "COAX lean {lean:e} k {k:.7} R {r}: c+b {} | b-c {}",
                    s(&union(&c, &b, tol())),
                    s(&subtract(&b, &c, tol()))
                );
                let _ = intersect(&c, &b, tol());
            }
        }
    }
    // the split's words
    for (tilt, k) in [
        (1.55, 0.9),
        (PI / 4.0 + 1e-3, 0.5),
        (PI / 4.0 + 1e-3, 1e-3),
        (PI / 4.0 + 1e-5, 0.5),
        (PI / 4.0 + 3e-6, 0.0),
    ] {
        for w in [7.0, 5.5, 2.0] {
            let n = Vec3::new(
                f64::sin(tilt) * f64::cos(0.4),
                f64::cos(tilt),
                f64::sin(tilt) * f64::sin(0.4),
            );
            for h in [1.0, 300.0 * eps, 100.0 * eps, 50.0 * eps] {
                let c = match std::panic::catch_unwind(|| cone(1.0, h, w)) {
                    Ok(c) => c,
                    Err(_) => {
                        println!("SPLIT tilt {tilt:.6} k {k} w {w} h {h:e}: no cone");
                        continue;
                    }
                };
                let plane =
                    topo::test_support::split_plane(Point3::origin() + n * (k * eps), n, tol());
                let v = |b: Option<&AtRestBody<f64>>| {
                    b.map_or(0.0, |b| {
                        topo::test_support::pinned_volume("x", b, tol()).volume
                    })
                };
                let mut n_above = 0u32;
                let mut nn = 0u32;
                // share of the cone past the plane, by lattice in its own scale
                for i in 0..120 {
                    for j in 0..120 {
                        for l in 0..120 {
                            let p = Point3::new(
                                (i as f64 + 0.5) / 60.0 - 1.0,
                                -(j as f64 + 0.5) / 120.0,
                                (l as f64 + 0.5) / 60.0 - 1.0,
                            );
                            if p.x.hypot(p.z) > -p.y {
                                continue;
                            }
                            if w < 6.2 {
                                let a = (-p.z).atan2(p.x).rem_euclid(2.0 * PI);
                                if a > w {
                                    continue;
                                }
                            }
                            nn += 1;
                            if (p - Point3::origin()).dot(n) * h - k * eps > 0.0 {
                                n_above += 1
                            }
                        }
                    }
                }
                let r = topo::splitting::split(&c, &plane, tol());
                println!(
                    "SPLIT tilt {tilt:.6} k {k} w {w} h {h:e} true share above {:.4}: {}",
                    n_above as f64 / nn as f64,
                    match r {
                        Ok(r) => {
                            let (a, b) = (v(r.above.body()), v(r.below.body()));
                            format!("OK above {:.4}", a / (a + b))
                        }
                        Err(e) => format!("{:.60} :: {e}", format!("{e:?}")),
                    }
                );
            }
        }
    }
    let _: Option<Affine3<f64>> = None;
}
