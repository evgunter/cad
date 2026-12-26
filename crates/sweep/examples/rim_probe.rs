//! **The comparison program of the review of PR 11386.** It runs the ops of
//! keels against plane faces, balls, cylinders, cones and tori, and prints one
//! line for each: solids, faces, edges, vertices, edge-edge records, volume,
//! tier 3 and tier 3′, or the refusal. Two builds' outputs diff.
//!
//! `cargo run -p sweep --features test-support --example rim_probe -- <letters>`
//! runs the families whose letters are given (each `on("…")` below), or all.
//! For the other side of the comparison, build it again with the base's
//! `crates/topo/src/boolean/slit.rs` in the tree. It was run as a test target
//! of its own, without a harness.
#![allow(missing_docs, clippy::all, clippy::pedantic)]
use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, SQRT_2};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use sweep::test_support::{
    ball_poled_z, brick, extruded, finished, revolved_about_y, sketch_at, two_lunes,
};
use topo::{AtRestBody, BooleanError, BooleanResult, intersect, subtract, union};

type B = AtRestBody<f64>;
fn tol() -> Tol {
    Tol::witness()
}
fn rev(pts: &[(f64, f64, f64)], r: Revolution<f64>) -> B {
    let v = pts
        .iter()
        .map(|&(x, y, b)| (Point2::new(x, y), b))
        .collect();
    finished("rev", revolved_about_y(v, r, tol()), tol())
}
fn poly(pts: &[(f64, f64)]) -> B {
    rev(
        &pts.iter().map(|&(x, y)| (x, y, 0.0)).collect::<Vec<_>>(),
        Revolution::Full,
    )
}
fn mv(b: &B, m: &Affine3<f64>) -> B {
    finished(
        "mv",
        topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol())).unwrap(),
        tol(),
    )
}
fn rot(b: &B, ax: Vec3<f64>, a: f64) -> B {
    if a == 0.0 {
        return b.clone();
    }
    mv(b, &Affine3::rotation_about_axis(Point3::origin(), ax, a))
}
fn shift(b: &B, x: f64, y: f64, z: f64) -> B {
    if x == 0.0 && y == 0.0 && z == 0.0 {
        return b.clone();
    }
    mv(b, &Affine3::translation(Vec3::new(x, y, z)))
}
fn vol(b: &B) -> String {
    match catch_unwind(AssertUnwindSafe(|| {
        topo::test_support::pinned_volume("v", b, tol()).volume
    })) {
        Ok(v) => format!("{v:.9}"),
        Err(_) => "novol".into(),
    }
}
fn show(r: Result<BooleanResult<f64>, BooleanError>) -> String {
    match r {
        Err(e) => {
            let s = format!("{e:?}");
            format!("ERR {}", s.chars().take(230).collect::<String>())
        }
        Ok(BooleanResult::Body(r)) => {
            let b = &r.body;
            let t3 = topo::validate_geometric(b, tol()).is_ok();
            let t3p = match topo::validate_pseudomanifold(b, r.contacts(), tol()) {
                Ok(()) => "ok".to_string(),
                Err(e) => {
                    let s = format!("{e:?}");
                    format!("BAD({})", s.chars().take(90).collect::<String>())
                }
            };
            format!(
                "s{} f{} e{} v{} ee{} vol {} t3 {} t3' {}",
                b.solids().count(),
                b.faces().count(),
                b.edges().count(),
                b.vertices().count(),
                r.contacts().edge_edge().count(),
                catch_unwind(AssertUnwindSafe(|| vol(&finished("r", b.clone(), tol()))))
                    .unwrap_or("nofin".into()),
                t3,
                t3p
            )
        }
        Ok(o) => {
            let s = format!("{o:?}");
            format!("NONBODY {}", s.chars().take(60).collect::<String>())
        }
    }
}
fn case(what: &str, a: &B, b: &B) {
    for (n, op) in [("-", 0), ("&", 1), ("+", 2), ("r-", 3)] {
        let r = catch_unwind(AssertUnwindSafe(|| {
            show(match op {
                0 => subtract(a, b, tol()),
                1 => intersect(a, b, tol()),
                2 => union(a, b, tol()),
                _ => subtract(b, a, tol()),
            })
        }));
        println!("{what} [{n}] {}", r.unwrap_or("PANIC".into()));
    }
}
/// The keel about y through `spin`, so that its rim's vertex moves and its solid does not.
fn spun(k: &B, spin: f64) -> B {
    rot(k, Vec3::unit_y(), spin)
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let only = std::env::args().nth(1).unwrap_or_default();
    let on = |s: &str| only.is_empty() || only.contains(s);
    let y = Vec3::unit_y();
    // P: plane faces. The groove: apex circle radius 1 in y = 0, both cones below.
    let groove = poly(&[(1.0, 0.0), (0.7, -0.4), (1.3, -0.4)]);
    let ring = poly(&[(0.5, -0.5), (1.0, -0.5), (1.0, 0.0), (0.6, -0.4)]);
    if on("P") {
        let slab = finished(
            "slab",
            brick::<f64>((-2.0, 2.0), (-1.0, 0.0), (-2.0, 2.0), tol()),
            tol(),
        );
        let bar = finished(
            "bar",
            brick::<f64>((-0.6, 0.6), (-1.0, 0.0), (-2.0, 2.0), tol()),
            tol(),
        );
        // vertex sits at spin angle: point (cx + cos s, cz - sin s).
        for (nm, keel) in [("groove", &groove), ("ring", &ring)] {
            let h = (3f64).sqrt() / 2.0; // x=2 cut at z = ±h for cx = 1.5
            let _ = h;
            let a60 = PI / 3.0;
            for (w, body, cx, cz, spins) in [
                ("edge2", &slab, 1.5, 0.0, vec![0.4, a60, -a60, 2.0]),
                ("corner2x2", &slab, 1.4, 1.2, vec![0.1, 0.5]),
                (
                    "fourcross",
                    &slab,
                    1.3,
                    1.2,
                    vec![
                        0.1,
                        (0.7f64).acos(),
                        -(0.7f64).acos(),
                        -(0.8f64).asin(),
                        -(PI - (0.8f64).asin()),
                        3.0,
                    ],
                ),
                (
                    "throughcorner",
                    &slab,
                    1.4,
                    1.2,
                    vec![0.1, -(0.8f64).asin(), (0.6f64).acos()],
                ),
                ("tanin", &slab, 1.0, 0.0, vec![0.3, 0.0, PI]),
                ("tanout", &slab, 3.0, 0.0, vec![0.3, 0.0, PI]),
                ("tanoutcornerish", &slab, 3.0, 1.5, vec![0.3, PI]),
                (
                    "bar4",
                    &bar,
                    0.0,
                    0.0,
                    vec![
                        0.2,
                        (0.6f64).acos(),
                        -(0.6f64).acos(),
                        PI - (0.6f64).acos(),
                        PI + (0.6f64).acos(),
                    ],
                ),
            ] {
                for s in spins {
                    case(
                        &format!("P {nm} {w} spin {s:.4}"),
                        body,
                        &shift(&spun(keel, s), cx, 0.0, cz),
                    );
                }
            }
        }
    }
    // S: spheres, with spins.
    if on("S") {
        let apex = (SQRT_2 * 0.4f64.sin(), SQRT_2 * 0.4f64.cos());
        let keel = poly(&[apex, (0.45, 1.15), (0.7, 1.05)]);
        let one = |a: f64| {
            finished(
                "spun",
                revolved_about_y(
                    vec![
                        (Point2::new(0.0, -SQRT_2), 1.0),
                        (Point2::new(0.0, SQRT_2), 0.0),
                    ],
                    Revolution::Full,
                    a_tol(a),
                ),
                tol(),
            )
        };
        fn a_tol(_: f64) -> Tol {
            Tol::witness()
        }
        let spun_ball = one(0.0);
        let poled = finished("poled", ball_poled_z(SQRT_2, Vec3::zero(), tol()), tol());
        let lunes = {
            let mut b = revolved_about_y(
                vec![
                    (Point2::new(0.0, -SQRT_2), 1.0),
                    (Point2::new(0.0, SQRT_2), 0.0),
                ],
                Revolution::Full,
                tol(),
            );
            two_lunes(&mut b, tol());
            finished("lunes", b, tol())
        };
        // two sphere faces about y split at the equator
        let q = (FRAC_PI_2 / 4.0).tan();
        let halves = catch_unwind(|| {
            rev(
                &[(0.0, -SQRT_2, q), (SQRT_2, 0.0, q), (0.0, SQRT_2, 0.0)],
                Revolution::Full,
            )
        })
        .ok();
        for (nm, ball) in [
            ("spun", Some(&spun_ball)),
            ("poled", Some(&poled)),
            ("lunes", Some(&lunes)),
            ("halves", halves.as_ref()),
        ] {
            let Some(ball) = ball else {
                println!("S {nm} unbuilt");
                continue;
            };
            let tz = -(FRAC_PI_2 - 0.4);
            // spin about its own axis, then tilt
            for (w, tilt, spins) in [
                ("z-1", -1.0, vec![0.0, 0.3, PI]),
                ("z-1.2", -1.2, vec![0.0, FRAC_PI_2, PI]),
                (
                    "z-1.5708",
                    -FRAC_PI_2,
                    vec![0.0, 0.5, FRAC_PI_2, PI, -FRAC_PI_2],
                ),
                ("ztan", tz, vec![0.0, 0.5, PI]),
                ("ztan2", -(FRAC_PI_2 + 0.4), vec![0.0, 0.5, PI]),
                ("z1.5708", FRAC_PI_2, vec![0.0, 0.5, FRAC_PI_2, PI]),
            ] {
                for s in spins {
                    for turn in [0.0, 0.4] {
                        let k = rot(&rot(&spun(&keel, s), Vec3::unit_z(), tilt), y, turn);
                        case(&format!("S {nm} {w} spin {s:.4} turn {turn}"), ball, &k);
                    }
                }
            }
            // axis on the x axis off the meridian by the rim's angle: tangent to the meridian z=0 at own vertex
            for (w, off) in [("mtan", 0.4), ("mtan-", -0.4), ("moff", 0.2)] {
                for s in [0.0, FRAC_PI_2, -FRAC_PI_2, 0.9, PI] {
                    let k = rot(&rot(&spun(&keel, s), Vec3::unit_z(), -FRAC_PI_2), y, off);
                    case(&format!("S {nm} {w} spin {s:.4}"), ball, &k);
                }
            }
        }
    }
    // C: cylinder bores, extruded from arcs; K: cone bores.
    if on("C") {
        let keel = poly(&[(1.0, 0.5), (1.2, 0.7), (1.2, 0.3)]);
        let tube = poly(&[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)]);
        let box1 = |x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64| {
            finished(
                "bx",
                brick::<f64>((x0, x1), (y0, y1), (z0, z1), tol()),
                tol(),
            )
        };
        let cutb = |a: &B, b: &B| match subtract(a, b, tol()) {
            Ok(BooleanResult::Body(r)) => Some(finished("cut", r.body, tol())),
            o => {
                println!("fixture {:?}", o.map(drop));
                None
            }
        };
        // two wall faces: half tubes united keep seams? a slot through the wall, and a notch below the rim.
        let slot = cutb(&tube, &box1(0.5, 3.0, 0.2, 0.8, -0.3, 0.3));
        let slot2 = cutb(&tube, &box1(-3.0, 3.0, 0.2, 0.8, -0.3, 0.3));
        let half = cutb(&tube, &box1(-3.0, 3.0, -1.0, 2.0, -3.0, 0.0));
        let tangent = cutb(&tube, &box1(0.5, 3.0, 0.5, 2.0, -0.3, 0.3));
        let a = (0.3f64).asin();
        for (w, body) in [
            ("tube", Some(tube.clone())),
            ("slot", slot),
            ("slot2", slot2),
            ("half", half),
            ("flushnotch", tangent),
        ] {
            let Some(body) = body else { continue };
            for s in [0.0, 0.5, a, -a, PI, PI - a, PI + a, 1.7] {
                case(&format!("C {w} spin {s:.4}"), &body, &spun(&keel, s));
            }
        }
        // outside wall
        let rod = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        let okeel = poly(&[(1.0, 0.5), (0.8, 0.7), (0.8, 0.3)]);
        let flat = cutb(&rod, &box1(0.5, 3.0, -1.0, 2.0, -3.0, 3.0));
        for (w, body) in [("rod", Some(rod.clone())), ("flatrod", flat)] {
            let Some(body) = body else { continue };
            for s in [0.0, 0.5, PI / 3.0, -PI / 3.0, PI] {
                case(&format!("C {w} spin {s:.4}"), &body, &spun(&okeel, s));
            }
        }
        // multi-arc extruded rods and bores about y
        for n in [2usize, 3] {
            let seg = 2.0 * PI / n as f64;
            let b = (seg / 4.0).tan();
            let ring = |r: f64, cw: bool| {
                profile::test_support::bulge_loop(
                    (0..n)
                        .map(|k| {
                            let t = if cw {
                                -(k as f64) * seg
                            } else {
                                k as f64 * seg
                            };
                            (
                                Point2::new(r * t.cos(), r * t.sin()),
                                if cw { -b } else { b },
                            )
                        })
                        .collect::<Vec<_>>(),
                )
            };
            for bore in [false, true] {
                let loops = if bore {
                    vec![ring(2.0, false), ring(1.0, true)]
                } else {
                    vec![ring(1.0, false)]
                };
                let body = catch_unwind(AssertUnwindSafe(|| {
                    rot(
                        &finished("arcs", extruded(sketch_at(0.0), loops, 1.0, tol()), tol()),
                        Vec3::unit_x(),
                        -FRAC_PI_2,
                    )
                }));
                let Ok(body) = body else {
                    println!("C arcs{n} bore {bore} unbuilt");
                    continue;
                };
                let k = if bore { &keel } else { &okeel };
                for s in [0.0, 0.5, seg, -seg, PI] {
                    case(
                        &format!("C arcs{n} bore {bore} spin {s:.4}"),
                        &body,
                        &spun(k, s),
                    );
                }
            }
        }
    }
    if on("K") {
        // cone bore: from (1,0) to (1.4,1)
        let fr = poly(&[(1.0, 0.0), (2.4, 0.0), (2.4, 1.0), (1.4, 1.0)]);
        let keel = poly(&[(1.2, 0.5), (1.5, 0.7), (1.5, 0.3)]);
        let rod = poly(&[(0.0, 0.0), (1.0, 0.0), (1.4, 1.0), (0.0, 1.0)]);
        let ok = poly(&[(1.2, 0.5), (0.9, 0.7), (0.9, 0.3)]);
        let bx = finished(
            "bx",
            brick::<f64>((0.6, 3.0), (-1.0, 2.0), (-3.0, 3.0), tol()),
            tol(),
        );
        let slot = finished(
            "bx",
            brick::<f64>((0.5, 3.0), (0.2, 0.8), (-0.3, 0.3), tol()),
            tol(),
        );
        let cutb = |a: &B, b: &B| match subtract(a, b, tol()) {
            Ok(BooleanResult::Body(r)) => Some(finished("cut", r.body, tol())),
            o => {
                println!("fixture {:?}", o.map(drop));
                None
            }
        };
        let a = (0.25f64).asin();
        for (w, body, k) in [
            ("bore", Some(fr.clone()), &keel),
            ("rod", Some(rod.clone()), &ok),
            ("flatrod", cutb(&rod, &bx), &ok),
            ("boreslot", cutb(&fr, &slot), &keel),
        ] {
            let Some(body) = body else { continue };
            for s in [0.0, 0.5, PI / 3.0, -PI / 3.0, a, -a, PI] {
                case(&format!("K {w} spin {s:.4}"), &body, &spun(k, s));
            }
        }
    }
    if on("T") {
        let torus1 = rev(&[(2.0, 0.0, 1.0), (4.0, 0.0, 1.0)], Revolution::Full);
        let q = (FRAC_PI_4 / 2.0).tan();
        let torus4 = rev(
            &[(2.0, 0.0, q), (3.0, -1.0, q), (4.0, 0.0, q), (3.0, 1.0, q)],
            Revolution::Full,
        );
        let half = rev(&[(2.0, 0.0, 1.0), (4.0, 0.0, 1.0)], Revolution::Partial(PI));
        let top = poly(&[(3.0, 1.0), (2.8, 0.6), (3.2, 0.6)]);
        let p = PI / 3.0;
        let side = poly(&[(3.0 + p.cos(), p.sin()), (3.0, 0.5), (3.3, 0.4)]);
        // meridian keel: about y, radius 1, moved so that the axis is the tube's tangent at (3,0,0).
        let mer = poly(&[(1.0, 0.0), (0.7, 0.2), (0.7, -0.2)]);
        for (w, t) in [
            ("torus", &torus1),
            ("torus4", &torus4),
            ("halftorus", &half),
        ] {
            for s in [0.0, 0.5, PI] {
                case(&format!("T {w} top spin {s:.4}"), t, &spun(&top, s));
                case(&format!("T {w} side spin {s:.4}"), t, &spun(&side, s));
            }
            for s in [0.0, 0.5, FRAC_PI_2, PI, -FRAC_PI_2] {
                for turn in [0.0, 0.7, -0.7] {
                    let k = rot(
                        &shift(
                            &rot(&spun(&mer, s), Vec3::unit_x(), FRAC_PI_2),
                            3.0,
                            0.0,
                            0.0,
                        ),
                        y,
                        turn,
                    );
                    case(&format!("T {w} mer spin {s:.4} turn {turn}"), t, &k);
                }
            }
        }
    }
    // L: plane faces, the keel's walls two spheres about its axis, so that their sections with side planes are circles.
    let lens = |r: Revolution<f64>| {
        let arc = |cx: (f64, f64), a: (f64, f64), b: (f64, f64)| {
            let t = |p: (f64, f64)| (p.1 - cx.1).atan2(p.0 - cx.0);
            ((t(b) - t(a)) / 4.0).tan()
        };
        let (p, q, s) = (
            (1.0, 0.0),
            ((1.25f64 - 0.81).sqrt(), -0.4),
            ((2.0f64 - 0.36).sqrt(), -0.4),
        );
        rev(
            &[
                (p.0, p.1, arc((0.0, 0.5), p, q)),
                (q.0, q.1, 0.0),
                (s.0, s.1, arc((0.0, -1.0), s, p)),
            ],
            r,
        )
    };
    if on("L") {
        let slab = finished(
            "slab",
            brick::<f64>((-2.0, 2.0), (-1.0, 0.0), (-2.0, 2.0), tol()),
            tol(),
        );
        let bar = finished(
            "bar",
            brick::<f64>((-0.6, 0.6), (-1.0, 0.0), (-2.0, 2.0), tol()),
            tol(),
        );
        for (kn, r) in [
            ("full", Revolution::Full),
            ("part2", Revolution::Partial(2.0)),
            ("part4.5", Revolution::Partial(4.5)),
        ] {
            let keel = lens(r);
            let (a7, a8) = ((0.7f64).acos(), (0.8f64).asin());
            for (w, body, cx, cz, spins) in [
                (
                    "edge2",
                    &slab,
                    1.5,
                    0.0,
                    vec![0.4, PI / 3.0, -PI / 3.0, 2.0],
                ),
                ("corner2x2", &slab, 1.4, 1.2, vec![0.1, 0.5]),
                (
                    "fourcross",
                    &slab,
                    1.3,
                    1.2,
                    vec![0.1, a7, -a7, -a8, a8 - PI, 3.0],
                ),
                ("throughcorner", &slab, 1.4, 1.2, vec![0.1, -a8, a8]),
                ("tanin", &slab, 1.0, 0.0, vec![0.3, 0.0, PI]),
                ("tanout", &slab, 3.0, 0.0, vec![0.3, 0.0, PI]),
                (
                    "nearout",
                    &slab,
                    2.95,
                    0.0,
                    vec![0.3, PI, PI - (0.95f64).acos(), PI + (0.95f64).acos()],
                ),
                (
                    "bar4",
                    &bar,
                    0.0,
                    0.0,
                    vec![
                        0.2,
                        (0.6f64).acos(),
                        -(0.6f64).acos(),
                        PI - (0.6f64).acos(),
                        PI + (0.6f64).acos(),
                    ],
                ),
            ] {
                for s in spins {
                    case(
                        &format!("L {kn} {w} spin {s:.4}"),
                        body,
                        &shift(&spun(&keel, s), cx, 0.0, cz),
                    );
                }
            }
        }
    }
    // Q: spheres, the keel a partial turn, its rim an open arc from the seam across it again.
    if on("Q") {
        let apex = (SQRT_2 * 0.4f64.sin(), SQRT_2 * 0.4f64.cos());
        let ball = || {
            revolved_about_y(
                vec![
                    (Point2::new(0.0, -SQRT_2), 1.0),
                    (Point2::new(0.0, SQRT_2), 0.0),
                ],
                Revolution::Full,
                tol(),
            )
        };
        let whole = finished("spun", ball(), tol());
        let lunes = {
            let mut b = ball();
            two_lunes(&mut b, tol());
            finished("lunes", b, tol())
        };
        for ang in [2.0, PI, 4.5, 6.0] {
            let keel = rev(
                &[(apex.0, apex.1, 0.0), (0.45, 1.15, 0.0), (0.7, 1.05, 0.0)],
                Revolution::Partial(ang),
            );
            for (nm, b) in [("spun", &whole), ("lunes", &lunes)] {
                for tilt in [-1.0, -1.2, -FRAC_PI_2, 1.2] {
                    for s in [0.0, 0.3, PI, -ang, PI - ang] {
                        case(
                            &format!("Q {nm} ang {ang:.3} tilt {tilt:.3} spin {s:.4}"),
                            b,
                            &rot(&spun(&keel, s), Vec3::unit_z(), tilt),
                        );
                    }
                }
            }
        }
    }
    // N: rims about a pole and through it, a wide rim across both meridians, and vertices a few tolerances off the seam.
    if on("N") {
        let ball = || {
            revolved_about_y(
                vec![
                    (Point2::new(0.0, -SQRT_2), 1.0),
                    (Point2::new(0.0, SQRT_2), 0.0),
                ],
                Revolution::Full,
                tol(),
            )
        };
        let whole = finished("spun", ball(), tol());
        let lunes = {
            let mut b = ball();
            two_lunes(&mut b, tol());
            finished("lunes", b, tol())
        };
        let poled = finished("poled", ball_poled_z(SQRT_2, Vec3::zero(), tol()), tol());
        let small = poly(&[
            (SQRT_2 * 0.4f64.sin(), SQRT_2 * 0.4f64.cos()),
            (0.45, 1.15),
            (0.7, 1.05),
        ]);
        let at = |r: f64, a: f64| (r * f64::sin(a), r * f64::cos(a));
        let wide = poly(&[at(SQRT_2, 1.2), at(1.1, 1.0), at(1.1, 1.4)]);
        for (nm, b) in [("spun", &whole), ("lunes", &lunes), ("poled", &poled)] {
            for (kn, k, tilts) in [
                ("small", &small, [0.0, 0.2, 0.4, -0.2, -0.4]),
                ("wide", &wide, [0.0, 0.5, 1.2, -0.7, -1.4]),
            ] {
                for t in tilts {
                    for s in [0.0, 0.6, PI, FRAC_PI_2, -FRAC_PI_2] {
                        case(
                            &format!("N {nm} {kn} tilt {t} spin {s:.4}"),
                            b,
                            &rot(&spun(k, s), Vec3::unit_z(), t),
                        );
                    }
                }
            }
            for d in [
                1e-10, 6e-10, 1e-9, 2e-9, 5e-9, 1e-8, 2e-8, 1e-7, -2e-9, -5e-9, -1e-7,
            ] {
                for s in [0.0, PI] {
                    case(
                        &format!("N {nm} off {d:e} spin {s:.4}"),
                        b,
                        &rot(&spun(&small, s + d), Vec3::unit_z(), -1.0),
                    );
                    case(
                        &format!("N {nm} turnoff {d:e} spin {s:.4}"),
                        b,
                        &rot(&rot(&spun(&small, s), Vec3::unit_z(), -1.0), y, d),
                    );
                }
            }
        }
    }
    if on("U") {
        let t = |a: f64, b: f64| rev(&[(a, 0.0, 1.0), (b, 0.0, 1.0)], Revolution::Full);
        let (torus, small) = (t(2.0, 4.0), t(1.0, 3.0));
        let k = |r| rev(&[(3.0, 1.0, 0.0), (2.8, 0.6, 0.0), (3.2, 0.6, 0.0)], r);
        for s in [0.0, 0.5] {
            for a in [FRAC_PI_2, 3.0, 5.0] {
                case(
                    &format!("U torus top partial {a:.3} spin {s}"),
                    &torus,
                    &spun(&k(Revolution::Partial(a)), s),
                );
            }
        }
        let circle = profile::circle(Point2::new(0.0, 0.0), 2.5, tol()).unwrap();
        let puck = rot(
            &finished(
                "puck",
                extruded(
                    sketch_at(0.0),
                    vec![circle.into()],
                    3f64.sqrt() / 2.0,
                    tol(),
                ),
                tol(),
            ),
            Vec3::unit_x(),
            -FRAC_PI_2,
        );
        for s in [0.0, 1.0, PI] {
            case(
                &format!("U small torus puck {s:.4}"),
                &small,
                &spun(&puck, s),
            );
        }
        // meridian rims, the union left out (it runs for minutes on the seam itself).
        let mer = poly(&[(1.0, 0.0), (0.7, 0.2), (0.7, -0.2)]);
        for s in [0.5, FRAC_PI_2, PI, -FRAC_PI_2] {
            for turn in [0.7, -0.7] {
                let m = rot(
                    &shift(
                        &rot(&spun(&mer, s), Vec3::unit_x(), FRAC_PI_2),
                        3.0,
                        0.0,
                        0.0,
                    ),
                    y,
                    turn,
                );
                println!(
                    "U torus mer spin {s:.4} turn {turn} [-] {}",
                    show(subtract(&torus, &m, tol()))
                );
            }
        }
    }
    let _ = (extruded::<f64>, sketch_at::<f64>);
}
