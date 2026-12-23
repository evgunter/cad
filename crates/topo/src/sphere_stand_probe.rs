//! Probe: a sphere's small-circle leg against a circle and a spline off its sphere.
use super::*;
use crate::region::{Path, QueryFoot, RegionEdge, fixture_spline_of_conic, read_path};
use core::f64::consts::{PI, TAU};
use geom::Curve3;

#[test]
fn sphere_stand_table() {
    let m = 0.9e-9;
    let n = Vec3::new(0.48, 0.6, 0.64);
    let level = 0.3_f64;
    let e = Vec3::new(0.0, 0.0, 1.0).cross(n).normalize();
    let f = n.cross(e);
    let rim = (1.0 - level * level).sqrt();
    for (top, band) in [
        (1e-9, Band::new(0.5e-9, 1e-9).unwrap()),
        (1e-8, Band::new(1e-9, 1e-8).unwrap()),
    ] {
        for psi in [0.02_f64, 0.1, 0.5] {
            for spline in [false, true] {
                for h in [0.0, m, -m] {
                    let surface = geom::Surface::Sphere {
                        frame: geom::Frame::new(
                            Point3::origin(),
                            Vec3::new(0.0, 0.0, 1.0),
                            Vec3::new(1.0, 0.0, 0.0),
                        ),
                        radius: geom::Radius::fixture(1.0 + h, geom_core::Tol::witness()),
                    };
                    let circle = Curve3::circle(
                        Point3::origin() + n * level,
                        n,
                        geom_core::Size::fixture(rim),
                        e,
                    );
                    let edges = [(0.0, PI), (PI, TAU)].map(|(t0, t1)| {
                        let (carrier, t0, t1, turn) = if spline {
                            (fixture_spline_of_conic(&circle, (t0, t1)), 0.0, 1.0, None)
                        } else {
                            (circle.clone(), t0, t1, crate::region::fixture_turn(t0, t1))
                        };
                        RegionEdge {
                            edge: Default::default(),
                            r#loop: Default::default(),
                            cycle: 0,
                            carrier,
                            t0,
                            t1,
                            turn,
                            forward: true,
                            slit: false,
                        }
                    });
                    let region = SphereFaceRegion::on(
                        Charted::record(Default::default(), &surface),
                        geom_brep::FaceSense::ALONG,
                        edges.to_vec(),
                    );
                    let mut paths = [0usize; 3];
                    let mut door = [0usize; 3];
                    let at =
                        |lat: f64, t: f64| n * lat.sin() + (e * t.cos() + f * t.sin()) * lat.cos();
                    for t in [0.4, 1.9, 2.9, 4.0, 5.5] {
                        for past in [1.0, -1.0] {
                            let p = at(level.asin() + past * psi / 2f64.sqrt(), t);
                            let q = Point3::origin() + p * (1.0 + h);
                            let got = region.contains(q, band).ok().flatten();
                            door[got.map_or(2, |g| usize::from(g != (past > 0.0)))] += 1;
                            for eta in [1.5, 3.0, 6.0, 12.0, 25.0, 50.0, 200.0] {
                                for sign in [1.0, -1.0] {
                                    for first in [true, false] {
                                        // The target whose corner stands `eta` from the edge.
                                        let corner = |s: f64| {
                                            let b = at(level.asin(), s);
                                            let side = p.cross(b).normalize();
                                            let side = if first { side } else { -side };
                                            let c = p * p.dot(b) + side * p.cross(b).norm();
                                            c.dot(n).asin() - level.asin() - sign * eta * top
                                        };
                                        let arm = psi / rim;
                                        for (lo, hi) in [(t, t + arm), (t, t - arm)] {
                                            let (mut lo, mut hi) = (lo, hi);
                                            if corner(lo) * corner(hi) > 0.0 {
                                                continue;
                                            }
                                            let below = corner(lo) < 0.0;
                                            for _ in 0..70 {
                                                let mid = 0.5 * (lo + hi);
                                                if (corner(mid) < 0.0) == below {
                                                    lo = mid
                                                } else {
                                                    hi = mid
                                                }
                                            }
                                            let target =
                                                Point3::origin() + at(level.asin(), lo) * (1.0 + h);
                                            for then in [true, false] {
                                                let got = read_path(
                                                    &region,
                                                    QueryFoot::read(&surface, q, band),
                                                    Path::Aimed {
                                                        target,
                                                        parallel_first: false,
                                                        first_forward: first,
                                                        then_forward: then,
                                                    },
                                                    band,
                                                )
                                                .ok();
                                                paths[got.map_or(2, |g| {
                                                    usize::from(g != (past > 0.0))
                                                })] += 1;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    println!(
                        "SPHERE psi {psi} top {top:e} {} moved {h:+e}: aimed paths {paths:?} door {door:?}",
                        if spline { "spline" } else { "circle" }
                    );
                }
            }
        }
    }
}
