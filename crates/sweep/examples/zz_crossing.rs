//! scratch
#![allow(warnings)]
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{loft_body_construction, loft_prism_sections};
use topo::construction::Construct;
use topo::test_support::finished;
use topo::{AtRestBody, Body};

#[derive(Clone, Copy)]
struct Pose {
    o: [f64; 3],
    w: [f64; 3],
    u: [f64; 3],
}
fn places(p: Pose, zs: &[f64]) -> Vec<SketchPlane<f64>> {
    let w = Vec3::new(p.w[0], p.w[1], p.w[2]);
    let n = w * (1.0 / w.norm());
    zs.iter()
        .map(|&z| {
            let o = Point3::new(p.o[0], p.o[1], p.o[2]) + n * z;
            SketchPlane::from_frame(RigidMotion::squared(
                o,
                w,
                Vec3::new(p.u[0], p.u[1], p.u[2]),
            ))
        })
        .collect()
}
fn cyl(r: f64, h: (f64, f64), p: Pose, tol: Tol) -> AtRestBody<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(r, 0.0), 1.0),
        (Point2::new(-r, 0.0), 1.0),
    ]);
    finished(
        "cyl",
        loft_body_construction::<f64>(
            &[vec![lp.clone()], vec![lp]],
            &places(p, &[h.0, h.1]),
            &sweep::LoftMatch::InOrder,
            1,
            tol,
        )
        .unwrap()
        .body,
        tol,
    )
}
fn square(ws: &[f64], zs: &[f64], deg: usize, p: Pose, tol: Tol) -> AtRestBody<f64> {
    let secs: Vec<_> = ws
        .iter()
        .map(|&s| {
            vec![ProfileLoop::polygon(
                [(-s, -s), (s, -s), (s, s), (-s, s)].map(|(x, y)| Point2::new(x, y)),
            )]
        })
        .collect();
    finished(
        "sq",
        loft_body_construction::<f64>(&secs, &places(p, zs), &sweep::LoftMatch::InOrder, deg, tol)
            .unwrap()
            .body,
        tol,
    )
}
fn rect(ws: &[(f64, f64)], zs: &[f64], deg: usize, p: Pose, tol: Tol) -> AtRestBody<f64> {
    let secs: Vec<_> = ws
        .iter()
        .map(|&(s, r)| {
            vec![ProfileLoop::polygon(
                [(-s, -r), (s, -r), (s, r), (-s, r)].map(|(x, y)| Point2::new(x, y)),
            )]
        })
        .collect();
    finished(
        "sq",
        loft_body_construction::<f64>(&secs, &places(p, zs), &sweep::LoftMatch::InOrder, deg, tol)
            .unwrap()
            .body,
        tol,
    )
}
/// The motion: about `ax` by `an`, then `t`.
fn mv(ax: [f64; 3], an: f64, t: [f64; 3]) -> Pose {
    let n = (ax[0] * ax[0] + ax[1] * ax[1] + ax[2] * ax[2]).sqrt();
    let k = ax.map(|c| c / n);
    let turn = |v: [f64; 3]| {
        let (s, c) = an.sin_cos();
        let d = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
        let x = [
            k[1] * v[2] - k[2] * v[1],
            k[2] * v[0] - k[0] * v[2],
            k[0] * v[1] - k[1] * v[0],
        ];
        std::array::from_fn(|i| v[i] * c + x[i] * s + k[i] * d * (1.0 - c))
    };
    Pose {
        o: t,
        w: turn([0.0, 0.0, 1.0]),
        u: turn([1.0, 0.0, 0.0]),
    }
}
const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Q: f64 = std::f64::consts::FRAC_PI_2;
fn bar3(p: Pose, tol: Tol) -> AtRestBody<f64> {
    square(&[1.0, 1.3, 1.0], &[0.0, 0.5, 1.0], 2, p, tol)
}
fn lprism(p: Pose, tol: Tol) -> AtRestBody<f64> {
    finished(
        "lp",
        loft_body_construction::<f64>(
            &loft_prism_sections(),
            &places(p, &[0.0, 1.0, 2.0]),
            &sweep::LoftMatch::InOrder,
            2,
            tol,
        )
        .unwrap()
        .body,
        tol,
    )
}
fn main() {
    let tol = Tol::witness();
    let z = Pose {
        o: [0.0; 3],
        w: [0.0, 0.0, 1.0],
        u: [1.0, 0.0, 0.0],
    };
    let x = Pose {
        o: [0.03, 0.1, 0.07],
        w: [1.0, 0.0, 0.0],
        u: [0.0, 1.0, 0.3],
    };
    let t = Pose {
        o: [0.03, 0.1, 0.07],
        w: [1.0, 0.31, 0.24],
        u: [0.0, 1.0, 0.3],
    };
    let bar = [1.0, 1.25, 1.0];
    let zs = [-1.0, 0.0, 1.0];
    let which = std::env::var("P").unwrap_or_default();
    let only = std::env::var("OP").unwrap_or_default();
    let mk: Vec<(&str, Box<dyn Fn() -> (AtRestBody<f64>, AtRestBody<f64>)>)> = vec![
        (
            "cylcyl",
            Box::new(move || (cyl(1.0, (-2.0, 2.0), z, tol), cyl(0.6, (-2.0, 2.0), x, tol))),
        ),
        (
            "cylcyl_tilt",
            Box::new(move || (cyl(1.0, (-2.0, 2.0), z, tol), cyl(0.6, (-2.0, 2.0), t, tol))),
        ),
        (
            "cylbarrel",
            Box::new(move || (square(&bar, &zs, 2, z, tol), cyl(0.4, (-2.0, 2.0), t, tol))),
        ),
        (
            "barbar",
            Box::new(move || {
                (
                    square(&bar, &zs, 2, z, tol),
                    square(&[0.4, 0.5, 0.4], &[-2.0, 0.0, 2.0], 2, t, tol),
                )
            }),
        ),
        (
            "barinto",
            Box::new(move || {
                (
                    square(&bar, &zs, 2, z, tol),
                    square(&[0.4, 0.5, 0.4], &[0.2, 1.2, 2.2], 2, t, tol),
                )
            }),
        ),
        (
            "prism",
            Box::new(move || {
                (
                    square(&[1.0, 1.0], &[-1.0, 1.0], 1, z, tol),
                    square(&[0.4, 0.4], &[-2.0, 2.0], 1, t, tol),
                )
            }),
        ),
        (
            "p1",
            Box::new(move || {
                (
                    cyl(1.0, (0.0, 2.0), z, tol),
                    cyl(1.0, (-3.0, 3.0), mv(Y, Q, [0.0, 0.9, 0.3]), tol),
                )
            }),
        ),
        (
            "p2",
            Box::new(move || {
                (
                    cyl(1.0, (0.0, 2.0), z, tol),
                    cyl(1.0, (-3.0, 3.0), mv(Y, Q, [0.0, 0.31, 0.9]), tol),
                )
            }),
        ),
        (
            "p3",
            Box::new(move || {
                (
                    bar3(z, tol),
                    cyl(1.0, (0.0, 6.0), mv(Y, 0.0, [1.2, 0.0, -3.0]), tol),
                )
            }),
        ),
        (
            "p4",
            Box::new(move || {
                (
                    bar3(z, tol),
                    bar3(mv([0.6, 0.8, 0.0], 0.7, [1.1, 0.3, 0.2]), tol),
                )
            }),
        ),
        (
            "p5",
            Box::new(move || (bar3(z, tol), bar3(mv(Y, 0.0, [0.7, 0.4, 0.3]), tol))),
        ),
        (
            "p6",
            Box::new(move || {
                (
                    lprism(z, tol),
                    lprism(mv([0.0, 0.6, 0.8], 0.6, [0.9, 0.5, 0.7]), tol),
                )
            }),
        ),
        (
            "edge",
            Box::new(move || {
                (
                    bar3(z, tol),
                    cyl(
                        0.05,
                        (0.0, 2.0),
                        Pose {
                            o: [0.3, 0.1, 0.93],
                            w: [1.0, 0.02, 0.01],
                            u: [0.0, 1.0, 0.0],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "edge2",
            Box::new(move || {
                (
                    square(&bar, &zs, 2, z, tol),
                    cyl(
                        0.05,
                        (0.0, 2.0),
                        Pose {
                            o: [0.3, 1.12, 0.1],
                            w: [1.0, 0.02, 0.01],
                            u: [0.0, 1.0, 0.0],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "corner",
            Box::new(move || {
                (
                    square(&bar, &zs, 2, z, tol),
                    cyl(
                        0.3,
                        (0.0, 3.0),
                        Pose {
                            o: [0.4, 0.45, 0.05],
                            w: [1.0, 0.9, 0.1],
                            u: [0.0, 1.0, 0.0],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "near",
            Box::new(move || {
                (
                    square(&bar, &zs, 2, z, tol),
                    cyl(
                        0.3,
                        (-2.0, 2.0),
                        Pose {
                            o: [1.551, 0.0, 0.05],
                            w: [0.0, 1.0, 0.0],
                            u: [1.0, 0.0, 0.0],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "near6",
            Box::new(move || {
                (
                    square(&bar, &zs, 2, z, tol),
                    cyl(
                        0.3,
                        (-2.0, 2.0),
                        Pose {
                            o: [1.55001, 0.0, 0.0],
                            w: [0.0, 1.0, 0.0],
                            u: [1.0, 0.0, 0.0],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "sym",
            Box::new(move || {
                (
                    cyl(1.0, (-2.0, 2.0), z, tol),
                    cyl(
                        0.6,
                        (-2.0, 2.0),
                        Pose {
                            o: [0.0; 3],
                            w: [1.0, 0.0, 0.0],
                            u: [0.0, 1.0, 0.0],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "seam",
            Box::new(move || {
                (
                    cyl(1.0, (-2.0, 2.0), z, tol),
                    cyl(
                        0.6,
                        (-2.0, 2.0),
                        Pose {
                            o: [0.0; 3],
                            w: [1.0, 0.0, 0.0],
                            u: [0.0, 1.0, 0.4],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "degs",
            Box::new(move || {
                (
                    square(
                        &[1.0, 1.1, 1.3, 1.05, 0.9],
                        &[-1.0, -0.5, 0.1, 0.6, 1.0],
                        3,
                        z,
                        tol,
                    ),
                    square(&[0.4, 0.5, 0.4], &[-2.0, 0.0, 2.0], 2, t, tol),
                )
            }),
        ),
        (
            "graze",
            Box::new(move || {
                (
                    square(&bar, &zs, 2, z, tol),
                    cyl(
                        0.3,
                        (-2.0, 2.0),
                        Pose {
                            o: [1.55 - 3e-9, 0.0, 0.0],
                            w: [0.0, 1.0, 0.0],
                            u: [1.0, 0.0, 0.0],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "shallow",
            Box::new(move || {
                (
                    square(&bar, &zs, 2, z, tol),
                    cyl(
                        0.3,
                        (-2.0, 2.0),
                        Pose {
                            o: [1.54, 0.0, 0.0],
                            w: [0.0, 1.0, 0.0],
                            u: [1.0, 0.0, 0.0],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "dimple",
            Box::new(move || {
                (
                    cyl(1.0, (-2.0, 2.0), z, tol),
                    cyl(
                        0.6,
                        (-2.0, 2.0),
                        Pose {
                            o: [0.0, 1.58, 0.0],
                            w: [1.0, 0.0, 0.0],
                            u: [0.0, 1.0, 0.3],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "stein",
            Box::new(move || {
                (
                    cyl(1.0, (-2.0, 2.0), z, tol),
                    cyl(
                        1.0,
                        (-2.0, 2.0),
                        Pose {
                            o: [0.0; 3],
                            w: [1.0, 0.0, 0.0],
                            u: [0.0, 1.0, 0.4],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "table",
            Box::new(move || {
                (
                    cyl(1.0, (0.0, 2.0), z, tol),
                    cyl(
                        0.7,
                        (0.0, 2.0),
                        Pose {
                            o: [0.8, 0.3, 0.0],
                            w: [0.0, 0.0, 1.0],
                            u: [1.0, 0.2, 0.0],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "tablehi",
            Box::new(move || {
                (
                    cyl(1.0, (0.0, 2.0), z, tol),
                    cyl(
                        0.7,
                        (0.0, 1.5),
                        Pose {
                            o: [0.8, 0.3, 0.0],
                            w: [0.0, 0.0, 1.0],
                            u: [1.0, 0.2, 0.0],
                        },
                        tol,
                    ),
                )
            }),
        ),
        (
            "tablebar",
            Box::new(move || {
                (
                    bar3(z, tol),
                    bar3(mv([0.0, 0.0, 1.0], 0.3, [0.7, 0.4, 0.0]), tol),
                )
            }),
        ),
        (
            "share",
            Box::new(move || {
                (
                    bar3(z, tol),
                    rect(
                        &[(1.0, 2.0), (1.1, 2.0), (1.3, 2.0)],
                        &[0.0, 0.5, 1.0],
                        2,
                        z,
                        tol,
                    ),
                )
            }),
        ),
        (
            "shareno",
            Box::new(move || {
                (
                    bar3(z, tol),
                    rect(
                        &[(1.0, 2.0), (1.4, 2.0), (1.5, 2.0)],
                        &[0.0, 0.5, 1.0],
                        2,
                        z,
                        tol,
                    ),
                )
            }),
        ),
        (
            "full",
            Box::new(move || {
                (
                    bar3(z, tol),
                    rect(
                        &[(1.0, 1.0), (1.1, 1.0), (1.3, 1.0)],
                        &[0.0, 0.5, 1.2],
                        2,
                        z,
                        tol,
                    ),
                )
            }),
        ),
        (
            "within",
            Box::new(move || {
                (
                    bar3(z, tol),
                    rect(
                        &[(1.0, 1.0), (1.1, 1.1), (0.9, 0.9)],
                        &[0.0, 0.5, 1.2],
                        2,
                        z,
                        tol,
                    ),
                )
            }),
        ),
        (
            "onewall",
            Box::new(move || {
                (
                    bar3(z, tol),
                    rect(
                        &[(1.0, 0.6), (1.1, 0.7), (1.3, 0.6)],
                        &[0.0, 0.5, 1.2],
                        2,
                        z,
                        tol,
                    ),
                )
            }),
        ),
        (
            "half",
            Box::new(move || (cyl(1.0, (-2.0, 2.0), z, tol), cyl(0.6, (0.0, 2.0), x, tol))),
        ),
    ];
    for (name, f) in mk {
        if !which.is_empty() && !which.split(',').any(|w| w == name) {
            continue;
        }
        let (a, b) = f();
        let vol = |r: &AtRestBody<f64>| {
            topo::mass_properties(r, tol, topo::test_support::pinned_resolution(tol))
                .map(|m| m.enclosure.volume)
        };
        println!(
            "== {name} A {:?} B {:?}",
            vol(&a).unwrap(),
            vol(&b).unwrap()
        );
        for (op, l, r) in [
            ("uni", &a, &b),
            ("uniR", &b, &a),
            ("int", &a, &b),
            ("intR", &b, &a),
            ("sub", &a, &b),
            ("subR", &b, &a),
        ] {
            if !only.is_empty() && !only.split(',').any(|w| w == op) {
                continue;
            }
            let t0 = std::time::Instant::now();
            let got = match &op[..3] {
                "uni" => topo::union(l, r, tol),
                "int" => topo::intersect(l, r, tol),
                _ => topo::subtract(l, r, tol),
            };
            let dt = t0.elapsed().as_secs_f64();
            match got {
                Err(e) => {
                    let s = format!("{e:?}");
                    println!("{name} {op} {dt:.1}s REFUSED {}", &s[..s.len().min(900)]);
                }
                Ok(o) => {
                    let Some(built) = o.body() else {
                        println!("{name} {op} empty");
                        continue;
                    };
                    let body = &built.body;
                    let v = topo::mass_properties(
                        body,
                        tol,
                        topo::test_support::pinned_resolution(tol),
                    );
                    println!(
                        "{name} {op} {dt:.1}s BUILT f{} e{} v{} vol {:?}",
                        body.faces().count(),
                        body.edges().count(),
                        body.vertices().count(),
                        v.map(|m| (m.enclosure.volume, m.enclosure.volume_pad))
                            .map_err(|e| format!("{e:?}").chars().take(500).collect::<String>())
                    );
                }
            }
        }
    }
}
