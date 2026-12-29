//! scratch
#![allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
use geom_core::{Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use topo::test_support::{brick, finished, mapped_cube, prism, wedge_on_a_block_top};
use topo::{AtRestBody, BooleanResult};
type Op =
    fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, topo::BooleanError>;
const OPS: [(&str, Op); 3] = [
    ("U", |a, b, t| topo::union(a, b, t)),
    ("S", |a, b, t| topo::subtract(a, b, t)),
    ("I", |a, b, t| topo::intersect(a, b, t)),
];
fn t(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
fn run(name: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    let tol = Tol::witness();
    for (o, x, y) in [("AB", a, b), ("BA", b, a)] {
        for (op, f) in OPS {
            let out = catch_unwind(AssertUnwindSafe(|| match f(x, y, tol) {
                Ok(BooleanResult::Body(bb)) => {
                    let v = topo::test_support::volume_at("v", &bb.body, tol, 1e-6).volume;
                    format!(
                        "BUILT f={} v={v:.9} t3={}",
                        bb.body.faces().count(),
                        topo::validate_geometric(&bb.body, tol).is_ok()
                    )
                }
                Ok(_) => "EMPTY".into(),
                Err(e) => format!("ERR {}", t(&format!("{e:?}"), 230)),
            }))
            .unwrap_or_else(|_| "PANIC".into());
            println!("PROBE {name} {o} {op} | {out}");
        }
    }
}
#[test]
fn leaning_probe() {
    let tol = Tol::witness();
    let e = tol.eps();
    let slab = |len: f64, deep: f64| {
        let p = [
            (0.0, 0.0),
            (len / 2.0, 0.01),
            (len, 0.0),
            (len, deep),
            (0.0, deep),
        ];
        finished("slab", prism::<f64>(&p, 1.0, tol).body, tol)
    };
    for k in [0.0, 0.5, -0.5] {
        let th = k * e;
        let c = Point3::new(1.0, 0.01, 1.0);
        let rise = move |x: f64, y: f64| Vec3::new(x, y, th * y);
        let tool = finished(
            "t",
            mapped_cube(
                move |u, v, w| {
                    c + rise(0.5, 0.5) * u + rise(-0.5, 0.5) * v + Vec3::new(0.0, 0.0, 1.0) * w
                },
                tol,
            ),
            tol,
        );
        run(&format!("hundred k={k}"), &slab(2.0, 100.0), &tool);
        run(&format!("one-deep k={k}"), &slab(2.0, 1.0), &tool);
        let c = Point3::new(10.0, 0.2, 1.0 + th * 0.19);
        let tool = finished(
            "t",
            mapped_cube(
                move |u, v, w| {
                    c + Vec3::new(80.0, 0.0, 0.0) * u
                        + Vec3::new(0.0, 0.6, th * 0.6) * v
                        + Vec3::new(0.0, 0.0, 1.0) * w
                },
                tol,
            ),
            tol,
        );
        run(&format!("strip k={k}"), &slab(100.0, 1.0), &tool);
        for opening in [5.0, 60.0] {
            for (pose, h, d) in [("standing", 1.0, 0.0), ("sunk", 0.5, 0.5)] {
                let (b, w) = wedge_on_a_block_top(opening, th, h, d, tol);
                run(
                    &format!("wedge {pose} {opening} k={k}"),
                    &finished("b", b, tol),
                    &finished("w", w, tol),
                );
            }
        }
    }
    for k in [0.0, 0.2, 0.4, 0.8] {
        let th = k * e;
        let plate = finished(
            "p",
            brick::<f64>((0.0, 10.0), (0.0, 1.0), (0.0, 1.0), tol),
            tol,
        );
        let unit = finished(
            "u",
            mapped_cube(
                move |u, v, w| Point3::new(10.0 + u, v - th * (w - 1.0), w + th * v),
                tol,
            ),
            tol,
        );
        run(&format!("plate k={k}"), &plate, &unit);
    }
    // a small puck tilted about its own corner on a plate two hundred wide
    for k in [0.0, 0.5] {
        let th = k * e;
        let plate = finished(
            "p",
            brick::<f64>((-100.0, 100.0), (-100.0, 100.0), (0.0, 1.0), tol),
            tol,
        );
        let puck = finished(
            "u",
            mapped_cube(move |u, v, w| Point3::new(u, v, 1.0 + th * u + w), tol),
            tol,
        );
        run(&format!("puck k={k}"), &plate, &puck);
    }
}
#[test]
fn ridge_probe() {
    use topo::splitting::{SplitPart, split};
    let tol = Tol::witness();
    let e = tol.eps();
    let part = |r: Result<topo::splitting::SplitResult<f64>, topo::splitting::SplitError>| match r {
        Ok(r) => match r.below {
            SplitPart::Body(b) => Ok(b),
            other => Err(format!("below {}", t(&format!("{other:?}"), 40))),
        },
        Err(e) => Err(t(&format!("{e:?}"), 200)),
    };
    for d in [0.05, 0.2, 0.4, 0.6, 1.0, 2.0, 3.0, 5.0, 9.0, 20.0] {
        for (w, l) in [(1.0, 100.0), (1.0, 1.0), (0.01, 100.0), (100.0, 1.0)] {
            // the raw prism with a ridge, finished
            let p = [
                (0.0, 0.0),
                (2.0 * w, 0.0),
                (2.0 * w, 1.0),
                (w, 1.0 + d * e),
                (0.0, 1.0),
            ];
            let r = catch_unwind(AssertUnwindSafe(|| {
                match topo::validate_geometric(&prism::<f64>(&p, l, tol).body, tol) {
                    Ok(_) => "OK".to_string(),
                    Err(x) => t(&format!("{x:?}"), 200),
                }
            }));
            println!(
                "RIDGE prism d={d} w={w} l={l} | {}",
                r.unwrap_or_else(|_| "PANIC".into())
            );
            for (what, dir) in [
                ("roof", [0.0, 1.0]),
                ("taper", [0.5 * w / l, 1.0]),
                ("cross", [1.0, 0.0]),
            ] {
                let r = catch_unwind(AssertUnwindSafe(|| {
                    let b = finished(
                        "b",
                        brick::<f64>((0.0, 2.0 * w), (0.0, l), (0.0, 1.0), tol),
                        tol,
                    );
                    let half = if what == "cross" { 0.5 * l } else { w };
                    let k = d * e / half;
                    let n = f64::hypot(dir[0], dir[1]);
                    let (dx, dy) = (dir[1] / n, -dir[0] / n);
                    let mut b = b;
                    for s in [1.0, -1.0] {
                        let plane = topo::test_support::split_plane(
                            Point3::new(w, 0.5 * l, 1.0),
                            Vec3::new(s * k * dx, s * k * dy, 1.0).normalize(),
                            tol,
                        );
                        b = match part(split(&b, &plane, tol)) {
                            Ok(b) => b,
                            Err(x) => return format!("cut {s}: {x}"),
                        };
                    }
                    let tool = finished(
                        "t",
                        brick::<f64>((-1.0, 3.0 * w), (0.25 * l, 0.75 * l), (0.5, 2.0), tol),
                        tol,
                    );
                    let after = match topo::subtract(&b, &tool, tol) {
                        Ok(BooleanResult::Body(bb)) => {
                            format!("cut OK f={}", bb.body.faces().count())
                        }
                        Ok(_) => "empty".into(),
                        Err(x) => t(&format!("{x:?}"), 120),
                    };
                    format!(
                        "OK f={} v={:.9} ; {after}",
                        b.faces().count(),
                        topo::test_support::volume_at("v", &b, tol, 1e-6).volume
                    )
                }));
                println!(
                    "RIDGE {what} d={d} w={w} l={l} | {}",
                    r.unwrap_or_else(|_| "PANIC".into())
                );
            }
        }
    }
}
