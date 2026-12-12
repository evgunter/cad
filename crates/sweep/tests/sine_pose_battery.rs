//! **The vertex-section battery** (`oneround/sine-pose`): bodies the
//! suite does not hold, one line per body to `$BATTERY_OUT` (family,
//! parameters, outcome), for a base-against-head comparison. Ignored; it
//! asserts nothing. Run on each tree, at each ε, and diff the two files:
//!
//! ```text
//! BATTERY_OUT=out.tsv CAD_TOLERANCE_EPS=1e-9 cargo nextest run -p sweep \
//!   --test all --run-ignored only -E 'test(sine_pose_battery)'
//! ```
//!
//! `BATTERY_ONLY=A,G` runs the named families only.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::wrap_tip::{NORTH, one_wrap_edge};
use crate::revolve_common::axis_y;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::{Revolution, revolve};
use topo::splitting::split;
use topo::{AtRestBody, Body, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

fn finished(body: Body<f64>) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(body), tol()).expect("a valid operand")
}

fn moved(body: &AtRestBody<f64>, by: Affine3<f64>) -> AtRestBody<f64> {
    finished(topo::transform_rigid(body, &geom_core::test_support::rigid(&by, tol())).unwrap())
}

fn counts(b: &Body<f64>) -> String {
    format!(
        "f{}e{}v{}",
        b.faces().count(),
        b.edges().count(),
        b.vertices().count()
    )
}

fn err_text<E: core::fmt::Debug>(e: &E) -> String {
    let s = format!("{e:?}");
    let kind: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
    let pred = s
        .split("predicate: Some(\"")
        .nth(1)
        .and_then(|r| r.split('"').next())
        .unwrap_or("-");
    let inner = s
        .split('(')
        .nth(1)
        .map(|r| {
            r.chars()
                .take_while(|c| c.is_alphanumeric())
                .collect::<String>()
        })
        .unwrap_or_default();
    format!("Err:{kind}:{inner}:{pred}")
}

fn boolean(r: Result<BooleanResult<f64>, topo::BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Body(b)) => format!("Ok:{}", counts(&b.body)),
        Ok(other) => format!(
            "Ok:{}",
            format!("{other:?}").chars().take(24).collect::<String>()
        ),
        Err(e) => err_text(&e),
    }
}

fn write(line: &str) {
    use std::io::Write;
    let Some(path) = std::env::var_os("BATTERY_OUT") else {
        return;
    };
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    writeln!(f, "{line}").unwrap();
}

fn run(family: &str, params: String, outcome: impl FnOnce() -> String) {
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(outcome))
        .unwrap_or_else(|_| "PANIC".to_string());
    write(&format!("{family}\t{params}\t{got}"));
}

/// The torus of radii `(2s, s)` about `y`: its saddle vertex `(s, 0, 0)`.
fn torus(s: f64) -> AtRestBody<f64> {
    let profile = profile::Profile::new(
        profile::SketchPlane::<f64>::xy(),
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(s, 0.0), 1.0),
            (Point2::new(3.0 * s, 0.0), 1.0),
        ])],
    )
    .validate(tol())
    .unwrap();
    finished(
        revolve(&profile, axis_y(), Revolution::Full, tol())
            .unwrap()
            .body
            .into_body(),
    )
}

/// The slab `x ≥ s` about the torus's saddle vertex, turned `theta` about
/// `z` through it and moved `d` along `x`.
fn slab(s: f64, theta: f64, d: f64) -> AtRestBody<f64> {
    let v = Point3::new(s, 0.0, 0.0);
    let slab = finished(sweep::test_support::prism_at(
        [
            (s, -3.0 * s),
            (4.0 * s, -3.0 * s),
            (4.0 * s, 3.0 * s),
            (s, 3.0 * s),
        ]
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect(),
        -3.0 * s,
        6.0 * s,
        tol(),
    ));
    let slab = moved(
        &slab,
        Affine3::rotation_about_axis(v, Vec3::new(0.0, 0.0, 1.0), theta),
    );
    moved(&slab, Affine3::translation(Vec3::new(d, 0.0, 0.0)))
}

/// The unit cylinder `0 ≤ z ≤ h` turned `phi`, and the plane's unit
/// normal at its seam vertex for dihedral `psi`.
fn cylinder(phi: f64, psi: f64, h: f64) -> (AtRestBody<f64>, Point3<f64>, Vec3<f64>) {
    let circle = vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)];
    let cyl = finished(sweep::test_support::prism(circle, h, tol()));
    let z = Vec3::new(0.0, 0.0, 1.0);
    let cyl = moved(
        &cyl,
        Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), z, phi),
    );
    let (c, s) = (phi.cos(), phi.sin());
    let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
    (cyl, Point3::new(c, s, 0.0), n)
}

/// The slab whose face is the plane through `at` with outward normal
/// `-n` (the slab lies on `n`'s side).
fn plane_slab(at: Point3<f64>, n: Vec3<f64>, size: f64) -> AtRestBody<f64> {
    let base = finished(sweep::test_support::prism_at(
        [(0.0, -size), (size, -size), (size, size), (0.0, size)]
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
        -size,
        2.0 * size,
        tol(),
    ));
    // Turn +x onto n about the axis square to both, then move to `at`.
    let x = Vec3::new(1.0, 0.0, 0.0);
    let axis = x.cross(n);
    let turned = if axis.norm() < 1e-300 {
        if n.x > 0.0 {
            base
        } else {
            moved(
                &base,
                Affine3::rotation_about_axis(
                    Point3::origin(),
                    Vec3::new(0.0, 0.0, 1.0),
                    core::f64::consts::PI,
                ),
            )
        }
    } else {
        let angle = axis.norm().atan2(x.dot(n));
        moved(
            &base,
            Affine3::rotation_about_axis(Point3::origin(), axis.normalize(), angle),
        )
    };
    moved(&turned, Affine3::translation(at - Point3::origin()))
}

fn split_outcome(body: &AtRestBody<f64>, origin: Point3<f64>, n: Vec3<f64>) -> String {
    let plane = topo::test_support::split_plane(origin, n, tol());
    match split(body, &plane, tol()) {
        Ok(h) => format!(
            "Ok:{}|{}",
            h.above.body().map_or("-".into(), |b| counts(b)),
            h.below.body().map_or("-".into(), |b| counts(b))
        ),
        Err(e) => err_text(&e),
    }
}

/// The frustum of radii 1 and 2 over height 1 about `y`: its rim vertex
/// `(1, 0, 0)` on the cone wall.
fn frustum() -> AtRestBody<f64> {
    use profile::RawLoop;
    let meridian = profile::ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    let profile = profile::Profile::new(profile::SketchPlane::<f64>::xy(), vec![meridian])
        .validate(tol())
        .unwrap();
    finished(
        revolve(&profile, axis_y(), Revolution::Full, tol())
            .unwrap()
            .body
            .into_body(),
    )
}

/// A cone of half-angle `alpha` (radians), height 1, apex at `NORTH`, one
/// wrap edge, turned `t` about `z` through the apex.
fn cone(alpha: f64, t: f64) -> AtRestBody<f64> {
    let r = alpha.tan();
    let body = sweep::test_support::revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r, 0.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        Revolution::Full,
        tol(),
    );
    let c = finished(one_wrap_edge(body, true).0);
    if t == 0.0 {
        c
    } else {
        moved(
            &c,
            Affine3::rotation_about_axis(NORTH, Vec3::new(0.0, 0.0, 1.0), t),
        )
    }
}

#[test]
#[ignore = "a measurement: run by hand, see the module docs"]
fn sine_pose_battery() {
    let e = tol().eps();
    let only = std::env::var("BATTERY_ONLY").unwrap_or_default();
    let on = |f: &str| only.is_empty() || only.split(',').any(|o| o == f);
    // A. The torus saddle against a slab tangent at it, turned θ.
    if on("A") {
        for s in [1.0f64, 30.0] {
            let t = torus(s);
            let lever = 4.0 * s;
            for k in [0.0f64, 0.1, 0.3, 1.0, 3.0, 10.0, 30.0, 100.0, 1e4] {
                for sign in [1.0, -1.0] {
                    if k == 0.0 && sign < 0.0 {
                        continue;
                    }
                    let theta = sign * k * e / lever;
                    for d in [0.0, 0.3 * e, -0.3 * e, 3.0 * e] {
                        let params = format!("s={s} theta={:+}eps/L d={:+}eps", sign * k, d / e);
                        run("A-torus-saddle-minus", params, || {
                            boolean(topo::subtract(&t, &slab(s, theta, d), tol()))
                        });
                    }
                }
            }
        }
    }
    // B. The cylinder's seam vertex, the plane's dihedral near 0 and π.
    if on("B") {
        for h in [1.0f64, 50.0] {
            let lever = (4.0 + h * h).sqrt();
            for near_pi in [false, true] {
                for k in [0.3f64, 1.0, 3.0, 10.0, 100.0, 1e3, 1e5] {
                    let small = k * e / lever;
                    let psi = if near_pi {
                        core::f64::consts::PI - small
                    } else {
                        small
                    };
                    let (cyl, v, n) = cylinder(2.2, psi, h);
                    for d in [0.0, 0.3 * e, -0.3 * e] {
                        let params = format!(
                            "h={h} psi={}{k}eps/L d={:+}eps",
                            if near_pi { "pi-" } else { "" },
                            d / e
                        );
                        run("B-cyl-seam-split", params.clone(), || {
                            split_outcome(&cyl, v + n * d, n)
                        });
                        run("B-cyl-seam-minus-slab", params, || {
                            boolean(topo::subtract(
                                &cyl,
                                &plane_slab(v + n * d, n, 3.0 * h),
                                tol(),
                            ))
                        });
                    }
                }
            }
        }
    }
    // C. The plane through the seam vertex stated far along the rim's
    // tangent (`a_vertex_on_a_grazing_plane`'s family, more poses).
    if on("C") {
        let k = tol().k();
        let u = geom_core::UNIT_ROUNDOFF;
        for psi in [
            3e-4,
            1e-4,
            1e-5,
            (0.1 * k * u / e).asin(),
            (4.0 * u / e).asin(),
        ] {
            for l in [0.5, 2.5, 100.0, 400.0, 1100.0, 2600.0] {
                let phi = 2.2;
                let (cyl, v, n) = cylinder(phi, psi, 1.0);
                let along = Vec3::new(-phi.sin(), phi.cos(), 0.0);
                run("C-far-origin-split", format!("psi={psi:e} l={l}"), || {
                    split_outcome(&cyl, v + along * l, n)
                });
            }
        }
    }
    // E. `a_vertex_on_a_grazing_plane`'s own far-origin rows, exactly.
    if on("E") {
        let k = tol().k();
        let u = geom_core::UNIT_ROUNDOFF;
        let near: Vec<f64> = (1..=25).map(|i| 0.1 * f64::from(i)).collect();
        let fam: Vec<(f64, Vec<f64>)> = vec![
            (
                3e-4,
                vec![1100.0, 1350.0, 1600.0, 1850.0, 2100.0, 2350.0, 2600.0],
            ),
            (
                1e-4,
                vec![1100.0, 1350.0, 1600.0, 1850.0, 2100.0, 2350.0, 2600.0],
            ),
            (
                1e-5,
                vec![100.0, 125.0, 150.0, 175.0, 200.0, 225.0, 250.0, 270.0],
            ),
            ((0.1 * k * u / e).asin(), near),
        ];
        for (psi, ls) in fam {
            for l in ls {
                let phi = 2.2;
                let (cyl, v, n) = cylinder(phi, psi, 1.0);
                let along = Vec3::new(-phi.sin(), phi.cos(), 0.0);
                run("E-seam-family-split", format!("psi={psi:e} l={l}"), || {
                    split_outcome(&cyl, v + along * l, n)
                });
            }
        }
    }
    if on("F") {
        let phi = 2.2;
        for l in [175.0f64, 270.0, 0.0, 0.5, 1.0] {
            let (cyl, v, n) = cylinder(phi, 1e-5, 1.0);
            let along = Vec3::new(-phi.sin(), phi.cos(), 0.0);
            let plane = topo::test_support::split_plane(v + along * l, n, tol());
            let off = geom::plane_offset(plane.origin, plane.normal.get(), v);
            let text = match split(&cyl, &plane, tol()) {
                Ok(h) => format!(
                    "Ok:{}|{}",
                    h.above.body().map_or("-".into(), |b| counts(b)),
                    h.below.body().map_or("-".into(), |b| counts(b))
                ),
                Err(e) => format!("{} || DISPLAY: {}", err_text(&e), e),
            };
            write(&format!("F\tl={l} offset={off:e}\t{text}"));
        }
    }
    // G. The far-stated plane through a seam vertex, its stated origin
    // `l` along the rim's tangent, at dihedral `ψ`: the cylinder's seam
    // at two azimuths and the frustum's rim. Each line carries the stored
    // plane's section reading over ε.
    if on("G") {
        let psis = [3e-4f64, 1e-4, 3e-5, 1e-5, 3e-6, 1e-6, 3e-7];
        let ls = [
            0.0f64, 1.0, 10.0, 30.0, 100.0, 175.0, 270.0, 400.0, 700.0, 1000.0,
        ];
        let read = |plane: &topo::SplitPlane<f64>, v: Point3<f64>, psi: f64| {
            geom::plane_offset(plane.origin, plane.normal.get(), v) / psi.sin() / e
        };
        for phi in [2.2f64, 0.7] {
            let (c, s) = (phi.cos(), phi.sin());
            let cyl = cylinder(phi, 0.0, 1.0).0;
            let v = Point3::new(c, s, 0.0);
            let along = Vec3::new(-s, c, 0.0);
            for psi in psis {
                let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
                for l in ls {
                    let plane = topo::test_support::split_plane(v + along * l, n, tol());
                    let r = read(&plane, v, psi);
                    run(
                        "G-cyl",
                        format!("phi={phi} psi={psi:e} l={l} read/eps={r:.4}"),
                        || split_outcome(&cyl, v + along * l, n),
                    );
                }
            }
        }
        let cone = frustum();
        let v = Point3::new(1.0, 0.0, 0.0);
        let r2 = 0.5f64.sqrt();
        let (w, ruling, along) = (
            Vec3::new(r2, -r2, 0.0),
            Vec3::new(r2, r2, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        for psi in psis {
            let n = w * psi.cos() + ruling * psi.sin();
            for l in ls {
                let plane = topo::test_support::split_plane(v + along * l, n, tol());
                let r = read(&plane, v, psi);
                run(
                    "G-cone",
                    format!("psi={psi:e} l={l} read/eps={r:.4}"),
                    || split_outcome(&cone, v + along * l, n),
                );
            }
        }
    }
    // F. What the far-stated class reads to a user: the split's refusal
    // in full, and the torus saddle's at the Boolean.
    if on("F") {
        let phi = 2.2f64;
        let (c, s) = (phi.cos(), phi.sin());
        let cyl = cylinder(phi, 0.0, 1.0).0;
        let v = Point3::new(c, s, 0.0);
        for (psi, l) in [(1e-5f64, 175.0f64), (1e-5, 270.0), (1e-5, 0.0)] {
            let n = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
            let plane = topo::test_support::split_plane(v + Vec3::new(-s, c, 0.0) * l, n, tol());
            let text = match split(&cyl, &plane, tol()) {
                Ok(_) => "Ok".to_string(),
                Err(e) => format!("{e}"),
            };
            write(&format!("F-split\tpsi={psi:e} l={l}\t{text}"));
        }
        let t = torus(1.0);
        let text = match topo::subtract(&t, &slab(1.0, 0.0, 0.0), tol()) {
            Ok(_) => "Ok".to_string(),
            Err(e) => format!("{}", e.render(geom_brep::recourse::Reading::Build)),
        };
        write(&format!("F-saddle\ttheta=0\t{text}"));
    }
    // D. Two cones through one apex, near coaxial: ∪, ∖ and ∩.
    if on("D") {
        for alpha in [0.5f64, 0.8] {
            let a = cone(alpha, 0.0);
            for t in [1e-2, 1e-3, 1e-5, 1e-7, 1e-8, 3e-9, 1e-9, 1e-10, 1e-12] {
                for (what, beta) in [("same", alpha), ("wider", alpha + 0.5 * t)] {
                    let b = cone(beta, t);
                    let params = format!("alpha={alpha} t={t:e} {what}");
                    run("D-fans-union", params.clone(), || {
                        boolean(topo::union(&a, &b, tol()))
                    });
                    run("D-fans-minus", params.clone(), || {
                        boolean(topo::subtract(&a, &b, tol()))
                    });
                    run("D-fans-meet", params, || {
                        boolean(topo::intersect(&a, &b, tol()))
                    });
                }
            }
        }
    }
}
