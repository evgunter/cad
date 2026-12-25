use super::*;
use topo::{BooleanOp::*, SweepStrategy::Realized};

const S: f64 = 1.0;
const Q: f64 = std::f64::consts::SQRT_2 - 1.0;
/// Shapes about the origin, each with its inside test's clearance.
fn shapes() -> Vec<(&'static str, Vec<Loop>)> {
    let sq = |r: f64| vec![(-r, -r, 0.0), (r, -r, 0.0), (r, r, 0.0), (-r, r, 0.0)];
    let disc = |r: f64| vec![(-r, 0.0, 1.0), (r, 0.0, 1.0)];
    let disc3 = |r: f64| {
        let b = (std::f64::consts::PI / 6.0).tan();
        (0..3)
            .map(|k| {
                let t = std::f64::consts::TAU * f64::from(k) / 3.0;
                (r * t.cos(), r * t.sin(), b)
            })
            .collect::<Loop>()
    };
    let hole = |r: f64| vec![(-r, 0.0, -1.0), (r, 0.0, -1.0)];
    vec![
        ("sq", vec![sq(S)]),
        ("disc", vec![disc(S)]),
        ("disc3", vec![disc3(S)]),
        ("dee", vec![vec![(0.0, -S, 1.0), (0.0, S, 0.0)]]),
        (
            "corner",
            vec![vec![
                (-S, -S, 0.0),
                (S, -S, 0.0),
                (S, 0.0, Q),
                (0.0, S, 0.0),
                (-S, S, 0.0),
            ]],
        ),
        (
            "bite",
            vec![vec![
                (-S, -S, 0.0),
                (S, -S, 0.0),
                (S, 0.0, -Q),
                (0.0, S, 0.0),
                (-S, S, 0.0),
            ]],
        ),
        ("washer", vec![disc(2.0), hole(S)]),
        ("frame", vec![sq(2.0), hole(1.25)]),
        (
            "sqhole",
            vec![
                sq(2.0),
                vec![(-S, S, 0.0), (S, S, 0.0), (S, -S, 0.0), (-S, -S, 0.0)],
            ],
        ),
    ]
}
fn inside_loop(l: &Loop, x: f64, y: f64) -> f64 {
    // winding number by fine polygon, and distance is not needed
    let mut w = 0.0;
    let n = l.len();
    for i in 0..n {
        let (ax, ay, b) = l[i];
        let (bx, by, _) = l[(i + 1) % n];
        let m = if b == 0.0 { 1 } else { 64 };
        let mut p = (ax, ay);
        for k in 1..=m {
            let q = if k == m {
                (bx, by)
            } else {
                // arc of bulge b
                let th = 4.0 * b.atan();
                let (mx, my) = ((ax + bx) / 2.0, (ay + by) / 2.0);
                let (dx, dy) = (bx - ax, by - ay);
                let h = (1.0 - b * b) / (4.0 * b);
                let (cx, cy) = (mx - dy * h, my + dx * h);
                let t = th * f64::from(k) / f64::from(m);
                let (rx, ry) = (ax - cx, ay - cy);
                (
                    cx + rx * t.cos() - ry * t.sin(),
                    cy + rx * t.sin() + ry * t.cos(),
                )
            };
            let (ux, uy, vx, vy) = (p.0 - x, p.1 - y, q.0 - x, q.1 - y);
            w += (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
            p = q;
        }
    }
    w / std::f64::consts::TAU
}
fn inside(s: &[Loop], x: f64, y: f64) -> bool {
    s.iter().map(|l| inside_loop(l, x, y)).sum::<f64>().round() as i32 == 1
}
fn at(s: &[Loop], dx: f64, dy: f64) -> Vec<Loop> {
    s.iter()
        .map(|l| l.iter().map(|&(x, y, b)| (x + dx, y + dy, b)).collect())
        .collect()
}
/// The share of a fine grid's points in both.
fn shared(a: &[Loop], b: &[Loop]) -> usize {
    let mut n = 0;
    for i in 0..160 {
        for j in 0..160 {
            let (x, y) = (
                -4.0 + 0.05 * f64::from(i) + 0.0137,
                -4.0 + 0.05 * f64::from(j) + 0.0171,
            );
            n += usize::from(inside(a, x, y) && inside(b, x, y));
        }
    }
    n
}

/// Gaps and sinks about the band, up and across, at the run's tolerance.
#[test]
fn near() {
    let e = tol().eps();
    let shapes = shapes();
    let block = |z0: f64, h: f64| {
        fin(prism(
            &[vec![
                (-8.0, -8.0, 0.0),
                (8.0, -8.0, 0.0),
                (8.0, 8.0, 0.0),
                (-8.0, 8.0, 0.0),
            ]],
            z0,
            h,
        ))
    };
    let deep = block(-0.5, 3.0);
    let pick = |n: &str| shapes.iter().find(|(m, _)| *m == n).unwrap().1.clone();
    for (na, nb) in std::env::var("ONLY").map_or(
        vec![
            ("sq", "disc"),
            ("disc", "disc3"),
            ("sq", "sq"),
            ("sq", "corner"),
            ("dee", "disc"),
            ("washer", "disc"),
            ("sq", "bite"),
            ("frame", "sq"),
        ],
        |_| vec![("disc", "disc3"), ("dee", "disc")],
    ) {
        for (dx, dy) in [(0.5, 0.25), (2.0, 0.3), (3.0, 0.0), (0.0, 0.0), (2.0, 2.0)] {
            for (up, side) in [
                (3.0, 0.0),
                (-3.0, 0.0),
                (1.5, 0.0),
                (9.0, 0.0),
                (0.5, 0.0),
                (0.0, 0.5),
                (0.0, 3.0),
                (0.0, -3.0),
                (0.0, 9.0),
                (0.0, 30.0),
                (0.0, -30.0),
                (0.0, 1000.0),
                (0.0, -1000.0),
                (30.0, 0.0),
                (1000.0, 0.0),
                (3.0, 3.0),
            ] {
                let (a, b) = (pick(na), at(&pick(nb), dx + side * e, dy));
                let tag = format!(
                    "{na}+{nb}@{dx},{dy} up={up}e side={side}e sh={}",
                    shared(&a, &b)
                );
                match many(vec![prism(&a, 0.0, 1.0), prism(&b, 1.0 + up * e, 1.0)]) {
                    Err(x) => println!("ROW {tag} :: {x}"),
                    Ok(t) => println!(
                        "ROW {tag} cavity :: {}",
                        say(&boolean_op_with(Subtract, &deep, &t, Realized, tol()))
                    ),
                }
            }
        }
    }
}
/// A cap with a spline rim on a plate, and three solids in a stack.
#[test]
fn spline_and_stack() {
    let block = |z0: f64, h: f64| {
        fin(prism(
            &[vec![
                (-8.0, -8.0, 0.0),
                (8.0, -8.0, 0.0),
                (8.0, 8.0, 0.0),
                (-8.0, 8.0, 0.0),
            ]],
            z0,
            h,
        ))
    };
    let lofted = sweep::test_support::lofted_cylinder(1.0, tol());
    let up = |b: &Body<f64>, x: f64, y: f64, z: f64| {
        transform_rigid(
            b,
            &geom_core::RigidMotion::translation(geom_core::Vec3::new(x, y, z)).unwrap(),
        )
        .unwrap()
    };
    let shapes = shapes();
    let deep = block(-0.5, 6.0);
    let thin = block(0.5, 1.0);
    for (n, s) in &shapes {
        for (dx, dy) in [(0.0, 0.0), (0.7, 0.3), (1.6, 0.0), (5.0, 0.0)] {
            let l = up(&lofted, dx, dy, 1.0);
            let t = match many(vec![prism(s, 0.0, 1.0), l]) {
                Ok(t) => t,
                Err(x) => {
                    println!("ROW spline {n} {dx},{dy} :: {x}");
                    continue;
                }
            };
            for (w, k) in [("cavity", &deep), ("through", &thin)] {
                println!(
                    "ROW spline {n} {dx},{dy} {w} :: {}",
                    say(&boolean_op_with(Subtract, k, &t, Realized, tol()))
                );
            }
        }
    }
    for (i, (n, s)) in shapes.iter().enumerate() {
        for (j, (m, u)) in shapes.iter().enumerate() {
            if (i + j) % 3 != 0 {
                continue;
            }
            // a, clear; then b on it; then c on b, and d beside
            let t = many(vec![
                prism(s, 0.0, 1.0),
                prism(&at(u, 0.4, 0.2), 1.25, 1.0),
                prism(&at(s, 0.8, 0.1), 2.25, 1.0),
                prism(&at(u, 5.5, 0.0), 0.0, 1.0),
            ]);
            match t {
                Ok(t) => {
                    println!(
                        "ROW stack {n} {m} cavity :: {}",
                        say(&boolean_op_with(Subtract, &deep, &t, Realized, tol()))
                    );
                    let post = fin(prism(
                        &[vec![
                            (0.3, -7.0, 0.0),
                            (0.7, -7.0, 0.0),
                            (0.7, 7.0, 0.0),
                            (0.3, 7.0, 0.0),
                        ]],
                        0.5,
                        2.0,
                    ));
                    println!(
                        "ROW stack {n} {m} post :: {}",
                        say(&union(&t, &post, tol()))
                    );
                    println!(
                        "ROW stack {n} {m} post-rev :: {}",
                        say(&union(&post, &t, tol()))
                    );
                }
                Err(x) => println!("ROW stack {n} {m} :: {x}"),
            }
        }
    }
}

/// Every pair of shapes at every offset, each asked as a cavity, a cut
/// through, and a clamp's union either way round.
#[test]
fn grid() {
    let shard: usize = std::env::var("SHARD").map_or(0, |s| s.parse().unwrap());
    let shapes = shapes();
    let block = |z0: f64, h: f64| {
        fin(prism(
            &[vec![
                (-8.0, -8.0, 0.0),
                (8.0, -8.0, 0.0),
                (8.0, 8.0, 0.0),
                (-8.0, 8.0, 0.0),
            ]],
            z0,
            h,
        ))
    };
    let deep = block(-0.5, 3.0);
    let thin = block(0.5, 1.0);
    // Two plates, one a foot and one a lid, joined by a wall clear of the shapes.
    let plate = |z0, h| block(z0, h);
    let wall = fin(prism(
        &[vec![
            (6.0, -8.0, 0.0),
            (8.0, -8.0, 0.0),
            (8.0, 8.0, 0.0),
            (6.0, 8.0, 0.0),
        ]],
        0.25,
        1.5,
    ));
    let two = |x: &AtRestBody<f64>, y: &AtRestBody<f64>| match union(x, y, tol()).unwrap() {
        BooleanResult::Body(b) => b.body,
        BooleanResult::Empty => panic!(),
    };
    let clamp = two(&two(&plate(-1.0, 1.4), &wall), &plate(1.6, 1.4));
    assert_eq!(clamp.solids().count(), 1);
    let offs = [
        (0.0, 0.0),
        (0.5, 0.25),
        (1.0, 0.0),
        (1.0, 1.0),
        (2.0, 0.0),
        (2.0, 2.0),
        (2.0, 0.7),
        (3.0, 0.0),
        (0.25, 0.0),
        (2.0 - 5e-7, 0.0),
        (2.0 + 5e-10, 0.0),
        (std::f64::consts::SQRT_2, std::f64::consts::SQRT_2),
        (2.1, 0.0),
    ];
    let mut k = 0;
    for (na, a) in &shapes {
        for (nb, b) in &shapes {
            for (dx, dy) in offs {
                k += 1;
                if k % 4 != shard {
                    continue;
                }
                let b = at(b, dx, dy);
                let n = shared(a, &b);
                let tag = format!("{na}+{nb}@{dx:.9},{dy:.4} sh={n}");
                let tool = match many(vec![prism(a, 0.0, 1.0), prism(&b, 1.0, 1.0)]) {
                    Ok(t) => t,
                    Err(e) => {
                        println!("ROW {tag} :: {e}");
                        continue;
                    }
                };
                let rec = tool.records().rows().len();
                for (what, r) in [
                    (
                        "cavity",
                        boolean_op_with(Subtract, &deep, &tool, Realized, tol()),
                    ),
                    (
                        "through",
                        boolean_op_with(Subtract, &thin, &tool, Realized, tol()),
                    ),
                    (
                        "clampA",
                        boolean_op_with(Union, &tool, &clamp, Realized, tol()),
                    ),
                    (
                        "clampB",
                        boolean_op_with(Union, &clamp, &tool, Realized, tol()),
                    ),
                ] {
                    println!("ROW {tag} rec={rec} {what} :: {}", say(&r));
                }
            }
        }
    }
}
