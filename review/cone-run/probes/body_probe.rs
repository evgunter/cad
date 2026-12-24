//! Reviewer's body probe (C8): a block whose edge touches a cone beside the
//! edge's end, base against head. Mounted in `sweep`'s `tests/all.rs`.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::restriction)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::io::Write;
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{BooleanResult, intersect, subtract, union};

fn tol() -> Tol { Tol::witness() }

#[test]
fn probe_block_edge_beside_a_cone() {
    let mut out = std::fs::File::create(std::env::var("PROBE_OUT").unwrap()).unwrap();
    let eps = tol().eps();
    let (alpha, h) = (0.7f64, 2.0f64);
    let r = h * alpha.tan();
    let cone = finished("cone", revolved_about_y(vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(r, 0.0), 0.0), (Point2::new(0.0, h), 0.0)], Revolution::Full, tol()), tol());
    let apex = Point3::new(0.0, h, 0.0);
    let spin = 0.37f64;
    let (sin, cos) = alpha.sin_cos();
    let radial = Vec3::new(spin.cos(), 0.0, spin.sin());
    let up = Vec3::new(0.0, 1.0, 0.0);
    let down_ruling = radial * sin - up * cos;
    let nrm = radial * cos + up * sin;
    let across = down_ruling.cross(nrm).normalize();
    let kappa = 1.0 / alpha.tan();
    for slope in [0.0175, 0.1, 0.7] {
        for sense in [1.0, -1.0] {
            for near in [0.3, 0.9, 30.0] {
                for depth in [0.0, -0.5, 0.5, -5.0, -1e3, -1e6] {
                    for far in [13e-3, 0.4] {
                        let d = (across * slope + down_ruling * (sense * (1.0 - slope * slope).sqrt())).normalize();
                        let t_near = (2.0 * near * eps / (kappa * slope * slope)).sqrt();
                        let p = apex + down_ruling + nrm * (depth * eps);
                        let q = d.cross(nrm).normalize();
                        let e2 = (nrm - q).normalize();
                        // brick: edge along x from -t_near to far, in the wedge y, z >= 0
                        let brick = topo::test_support::brick((-t_near, far), (0.0, 0.3), (0.0, 0.3), tol());
                        // x -> d, then turn about d to take y's image to e2
                        let x = Vec3::new(1.0, 0.0, 0.0);
                        let ax = x.cross(d);
                        let m1 = if ax.norm() < 1e-12 { Affine3::identity() } else { Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), ax.normalize(), ax.norm().atan2(x.dot(d))) };
                        let y1 = m1.transform_point(Point3::new(0.0, 1.0, 0.0)) - Point3::new(0.0, 0.0, 0.0);
                        let phi = y1.cross(e2).dot(d).atan2(y1.dot(e2));
                        let m2 = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), d, phi);
                        let m = Affine3::translation(p - Point3::new(0.0, 0.0, 0.0)) * m2 * m1;
                        let moved = match topo::transform_rigid(&brick, &geom_core::test_support::rigid(&m, tol())) { Ok(b) => finished("block", b, tol()), Err(e) => { writeln!(out, "slope {slope} sense {sense} near {near} depth {depth} far {far}: block {e:?}").unwrap(); continue; } };
                        for (op, result) in [("c∩b", intersect(&cone, &moved, tol())), ("c∪b", union(&cone, &moved, tol())), ("c∖b", subtract(&cone, &moved, tol())), ("b∖c", subtract(&moved, &cone, tol()))] {
                            let said = match result {
                                Ok(BooleanResult::Body(body)) => format!("BODY faces {} edges {} vertices {} shells {}", body.body.faces().count(), body.body.edges().count(), body.body.vertices().count(), body.body.shells().count()),
                                Ok(BooleanResult::Empty) => "EMPTY".to_string(),
                                Err(e) => { let s = format!("{e:?}"); format!("ERR {}", s.chars().take(260).collect::<String>()) }
                            };
                            writeln!(out, "slope {slope} sense {sense} near {near}eps depth {depth}eps far {far} {op}: {said}").unwrap();
                        }
                    }
                }
            }
        }
    }
}
