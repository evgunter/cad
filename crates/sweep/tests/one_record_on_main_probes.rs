//! Scratch probes (not for any PR): the bodies PR 8330 turned on, run
//! alike on the base `877b48a052`, PR 8330's head and `origin/main`.
//! One line per result, `PROBE <name> | <outcome>`, so the three outputs
//! diff.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::panic::{AssertUnwindSafe, catch_unwind};

use geom_core::{Point2, Point3, RigidMotion, Tol, Turns, UnitVec3, Vec3};
use sweep::test_support::{cylinder_of_arcs_at, finished as sweep_finished};
use topo::test_support::{brick, finished, mapped_cube, prism, wedge_on_a_block_top};
use topo::{AtRestBody, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

type Mk = Box<dyn Fn() -> AtRestBody<f64>>;
type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, topo::BooleanError>;

const OPS: [(&str, Op); 3] = [
    ("U", |a, b, t| topo::union(a, b, t)),
    ("S", |a, b, t| topo::subtract(a, b, t)),
    ("I", |a, b, t| topo::intersect(a, b, t)),
];

/// `x ∈ [x0,x1]`, `y ∈ [y0,y1]`, bottom `zb`, top `zt + st·ε·x`.
fn lean(x: (f64, f64), y: (f64, f64), zb: f64, zt: f64, st: f64) -> AtRestBody<f64> {
    let e = tol().eps();
    finished(
        "lean",
        mapped_cube::<f64>(
            move |u, v, w| {
                let gx = x.0 + u * (x.1 - x.0);
                let t = zt + st * e * gx;
                Point3::new(gx, y.0 + v * (y.1 - y.0), zb + w * (t - zb))
            },
            tol(),
        ),
        tol(),
    )
}

fn blk(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("blk", brick::<f64>(x, y, z, tol()), tol())
}

fn un(p: &AtRestBody<f64>, q: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::union(p, q, tol()) {
        Ok(BooleanResult::Body(bb)) => bb.body,
        other => panic!("operand union: {:?}", other.map(|_| ())),
    }
}

fn walled(len: f64) -> AtRestBody<f64> {
    un(
        &un(&lean((-len, 1.0), (0.0, 1.0), -1.0, 0.0, 0.3), &blk((1.0, 2.0), (0.0, 1.0), (-1.0, 1.0))),
        &lean((2.0, 3.0 + len), (0.0, 1.0), -1.0, 0.0, 0.0),
    )
}

fn trunc(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn vol(body: &AtRestBody<f64>) -> String {
    catch_unwind(AssertUnwindSafe(|| {
        format!("{:.6}", topo::test_support::volume_at("v", body, tol(), tol().eps()).volume)
    }))
    .unwrap_or_else(|_| "novol".into())
}

fn sig(r: &Result<BooleanResult<f64>, topo::BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Body(bb)) => {
            let t3 = match topo::validate_geometric(&bb.body, tol()) {
                Ok(_) => "t3ok".to_string(),
                Err(e) => format!("T3RED {}", trunc(&format!("{e:?}"), 120)),
            };
            format!("BUILT f={} v={} {t3}", bb.body.faces().count(), vol(&bb.body))
        }
        Ok(_) => "EMPTY".into(),
        Err(e) => format!("ERR {}", trunc(&format!("{e:?}"), 400)),
    }
}

fn run(name: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    for (order, x, y) in [("AB", a, b), ("BA", b, a)] {
        for (op, f) in OPS {
            let out = catch_unwind(AssertUnwindSafe(|| sig(&f(x, y, tol()))))
                .unwrap_or_else(|p| format!("PANIC {}", trunc(&panic_text(&p), 200)));
            println!("PROBE {name} {order} {op} | {out}");
        }
    }
}

fn panic_text(p: &Box<dyn std::any::Any + Send>) -> String {
    p.downcast_ref::<String>()
        .cloned()
        .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_default()
}

fn guarded(name: &str, f: impl FnOnce()) {
    if let Err(p) = catch_unwind(AssertUnwindSafe(f)) {
        println!("PROBE {name} | FIXTURE-PANIC {}", trunc(&panic_text(&p), 300));
    }
}

#[test]
#[ignore = "scratch probe"]
fn probe_walled() {
    for len in [50.0, 1.0] {
        guarded(&format!("walled len={len}"), || {
            let a = walled(len);
            run(&format!("walled len={len} exact"), &a, &blk((1.0, 2.0), (0.0, 1.0), (0.0, 1.0)));
            run(&format!("walled len={len} area"), &a, &blk((0.5, 2.5), (-1.0, 2.0), (0.0, 2.0)));
        });
    }
}

#[test]
#[ignore = "scratch probe"]
fn probe_turned() {
    guarded("turned", || {
        let a = walled(50.0);
        let b = blk((1.2, 2.0), (0.0, 1.0), (0.0, 1.0));
        println!("PROBE short-tool aligned AB U | {}", sig(&topo::union(&a, &b, tol())));
        let turn = RigidMotion::turned(
            Point3::new(0.0, 0.0, 0.0),
            UnitVec3::exact_z(),
            Turns::new(1, 8).unwrap(),
        );
        let t = |body: &AtRestBody<f64>| finished("t", topo::transform_rigid(body, &turn).unwrap(), tol());
        println!("PROBE short-tool turned45 AB U | {}", sig(&topo::union(&t(&a), &t(&b), tol())));
    });
}

#[test]
#[ignore = "scratch probe"]
fn probe_cylinders() {
    let e = tol().eps();
    for k in [0.3, 0.9, 3.0] {
        guarded(&format!("cyl k={k}"), || {
            let x = sweep_finished("x", cylinder_of_arcs_at(4, 1.0, Point2::new(0.0, 0.0), 0.0, 2.0, tol()), tol());
            let y = sweep_finished("y", cylinder_of_arcs_at(4, 1.0, Point2::new(k * e, 0.0), 2.0, 1.0, tol()), tol());
            run(&format!("cyl-end k={k}"), &x, &y);
        });
    }
}

#[test]
#[ignore = "scratch probe"]
fn probe_wedge() {
    let e = tol().eps();
    for opening in [5.0, 60.0] {
        for k in [0.5, -0.5] {
            for (pose, h, d) in [("standing", 1.0, 0.0), ("sunk", 0.5, 0.5)] {
                guarded(&format!("wedge {pose} {opening} {k}"), || {
                    let (block, tool) = wedge_on_a_block_top(opening, k * e, h, d, tol());
                    let (block, tool) = (finished("b", block, tol()), finished("t", tool, tol()));
                    run(&format!("wedge {pose} {opening}deg k={k}"), &block, &tool);
                });
            }
        }
    }
}

#[test]
#[ignore = "scratch probe"]
fn probe_hundred_deep() {
    let e = tol().eps();
    for k in [0.5, -0.5] {
        guarded(&format!("hundred k={k}"), || {
            let theta = k * e;
            let slab = prism::<f64>(&[(0.0, 0.0), (1.0, 0.01), (2.0, 0.0), (2.0, 100.0), (0.0, 100.0)], 1.0, tol()).body;
            let corner = Point3::new(1.0, 0.01, 1.0);
            let rise = move |x: f64, y: f64| Vec3::new(x, y, theta * y);
            let tool = mapped_cube(
                move |u, v, w| corner + rise(0.5, 0.5) * u + rise(-0.5, 0.5) * v + Vec3::new(0.0, 0.0, 1.0) * w,
                tol(),
            );
            run(&format!("hundred-deep k={k}"), &finished("s", slab, tol()), &finished("t", tool, tol()));
        });
    }
}

#[test]
#[ignore = "scratch probe"]
fn probe_three_walls() {
    let e = tol().eps();
    for a in [0.3, 0.7] {
        guarded(&format!("walls a={a}"), || {
            let y2 = a * e;
            let y3 = y2 + 2.0 * a * e;
            let profile = [(0.0, -1.0), (3.0, -1.0), (3.0, y3), (2.0, y2), (1.0, 0.0), (0.0, 0.0)];
            let mut pr = prism::<f64>(&profile, 1.0, tol());
            let walls = |body: &topo::Body<f64>| -> Vec<String> {
                body.faces()
                    .filter_map(|(f, face)| match body.face_surface(f) {
                        Ok(geom::Surface::Plane { frame, .. })
                            if frame.axis().y.abs() > 0.5 && frame.origin().y > -0.5 =>
                        {
                            Some(format!("{:?}:{:.3}", face.surface, frame.axis().x / e))
                        }
                        _ => None,
                    })
                    .collect()
            };
            let before = walls(&pr.body);
            let out = pr.body.merge_coplanar_faces(tol());
            println!(
                "PROBE three-walls a={a} | before {before:?} merge {} after {:?}",
                trunc(&format!("{:?}", out.as_ref().map(|_| ())), 300),
                walls(&pr.body)
            );
        });
    }
}

/// The base's A ∖ B of the walled body: the edge between the leaning
/// top and the pit's floor, its stored description, and where that
/// description's pair meets.
#[test]
#[ignore = "scratch probe"]
fn probe_walled_cut_edge() {
    guarded("walled cut edge", || {
        let a = walled(50.0);
        let r = topo::subtract(&a, &blk((1.0, 2.0), (0.0, 1.0), (0.0, 1.0)), tol());
        println!("PROBE walled-cut | {}", sig(&r));
        let Ok(BooleanResult::Body(bb)) = r else { return };
        let body = &bb.body;
        for (f, face) in body.faces() {
            if let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(f) {
                if frame.axis().z.abs() > 0.9 && frame.origin().z.abs() < 0.5 {
                    println!(
                        "PROBE walled-cut face {f:?} rec {:?} origin {:?} axis {:?}",
                        face.surface,
                        frame.origin(),
                        frame.axis()
                    );
                }
            }
        }
        for (e, _) in body.edges() {
            let Some(edge) = body.edge(e) else { continue };
            let Some(curve) = edge.certified() else { continue };
            let text = format!("{curve:?}");
            if text.contains("Intersection") && text.contains("x: 1.0") && text.contains("z: 3.0") {
                println!("PROBE walled-cut edge {e:?} | {}", trunc(&text, 700));
            }
        }
    });
}

/// A plate and a tool of its length, the tool's bottom leaning `s` ε
/// per unit: the order-dependence pose.
#[test]
#[ignore = "scratch probe"]
fn probe_both_long() {
    let e = tol().eps();
    for s in [0.05, 0.3] {
        guarded(&format!("both-long s={s}"), || {
            let plate = blk((-10.0, 10.0), (0.0, 1.0), (-1.0, 0.0));
            let tool = finished(
                "tool",
                mapped_cube::<f64>(
                    move |u, v, w| {
                        let gx = -10.0 + 20.0 * u;
                        let b = s * e * gx;
                        Point3::new(gx, 0.2 + 0.6 * v, b + w * (1.0 - b))
                    },
                    tol(),
                ),
                tol(),
            );
            run(&format!("both-long l=10 s={s}"), &plate, &tool);
        });
    }
}
