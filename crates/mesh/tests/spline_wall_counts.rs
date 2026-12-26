//! What spline walls cost in triangles.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::NurbsCurve3;
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{rectangle_to_circle, sketch_from_axes, stacked_at};
use sweep::{LoftMatch, loft_body, sweep_body};
use topo::AtRestBody;

/// The plane through `path`'s start, square to its tangent there.
fn start(path: &NurbsCurve3<f64>, up: Vec3<f64>) -> SketchPlane<f64> {
    let (p, d) = path.ders1(path.domain().0);
    sketch_from_axes(p, up.cross(d), d.cross(up.cross(d)), Tol::witness())
}

/// A lens of two arcs on the chord `[-w/2, w/2]`, rising `ridge` above it
/// and `keel` below.
fn lens(w: f64, ridge: f64, keel: f64) -> Vec<ProfileLoop<f64>> {
    let h = 0.5 * w;
    vec![bulge_loop(vec![
        (Point2::new(h, 0.0), ridge / h),
        (Point2::new(-h, 0.0), keel / h),
    ])]
}

/// The tour lily's short leaf.
fn leaf() -> AtRestBody<f64> {
    let (len, curl) = (1.25_f64, -0.40_f64);
    let r = len / curl;
    let points: Vec<_> = (0..9)
        .map(|k| {
            let (s, c) = (curl * f64::from(k) / 8.0).sin_cos();
            Point3::new(r * s, 0.0, r * (1.0 - c))
        })
        .collect();
    let path = NurbsCurve3::interpolate(&points, 3).unwrap();
    let place = start(&path, Vec3::new(0.0, 0.0, 1.0));
    sweep_body::<f64>(
        &lens(0.170, 0.015, 0.007),
        place,
        &path,
        9,
        3,
        Tol::witness(),
    )
    .expect("the leaf sweeps")
    .body
}

/// A tapered blade: a sheath curled tightly, then a long gentle blade.
fn long_leaf() -> AtRestBody<f64> {
    let (mut p, mut a) = ((0.0, 0.0), 0.3_f64);
    let mut places = Vec::new();
    let mut sections = Vec::new();
    let mut put = |p: (f64, f64), a: f64, s: f64| {
        let (sin, cos) = a.sin_cos();
        places.push(sketch_from_axes(
            Point3::new(p.0, 0.0, p.1),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(-sin, 0.0, cos),
            Tol::witness(),
        ));
        let w = 0.17 + 0.25 * (core::f64::consts::PI * s).sin();
        sections.push(lens(w, 0.16 * w, 0.1 * w));
    };
    put(p, a, 0.0);
    for (n, len, curl) in [(8, 0.34, 0.85), (16, 5.1, -0.62)] {
        for k in 0..n {
            let (dl, da) = (len / f64::from(n), curl / f64::from(n));
            let chord = dl * (0.5 * da).sin() / (0.5 * da);
            p = (
                p.0 + chord * (a + 0.5 * da).cos(),
                p.1 + chord * (a + 0.5 * da).sin(),
            );
            a += da;
            put(p, a, if n == 8 { 0.0 } else { f64::from(k + 1) / 16.0 });
        }
    }
    loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, 3, Tol::witness())
        .expect("the long leaf lofts")
        .body
}

/// A round of four arcs lofted straight from radius 1 to radius `top`.
fn lofted_arc(top: f64) -> AtRestBody<f64> {
    let bulge = (TAU / 16.0).tan();
    let section = |r: f64| {
        vec![bulge_loop(
            (0..4)
                .map(|k| {
                    let (s, c) = (TAU * f64::from(k) / 4.0).sin_cos();
                    (Point2::new(r * c, r * s), bulge)
                })
                .collect(),
        )]
    };
    loft_body::<f64>(
        &[section(1.0), section(top)],
        &stacked_at(&[0.0, 1.0]),
        &LoftMatch::InOrder,
        1,
        Tol::witness(),
    )
    .expect("the round lofts")
    .body
}

/// A square wire swept `turns` turns along the projectbox's coil.
pub fn spring(turns: u32) -> AtRestBody<f64> {
    let n = turns * 32;
    let points: Vec<_> = (0..=n)
        .map(|k| {
            let a = TAU * f64::from(k) / 32.0;
            Point3::new(0.14 * a.cos(), 0.14 * a.sin(), 0.08 * a / TAU)
        })
        .collect();
    let path = NurbsCurve3::interpolate(&points, 3).unwrap();
    let place = start(&path, Vec3::new(0.0, 0.0, 1.0));
    let h = 0.025;
    let wire = vec![ProfileLoop::polygon(
        [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| Point2::new(x, y)),
    )];
    sweep_body::<f64>(&wire, place, &path, n as usize + 1, 3, Tol::witness())
        .expect("the spring sweeps")
        .body
}

/// A 20 x 10 rectangle lofted to a circle of radius 4 at height 6: four
/// flat triangles and four quarter cones.
fn duct() -> AtRestBody<f64> {
    let (sections, places, struts) = rectangle_to_circle(4.0, 6.0);
    loft_body::<f64>(&sections, &places, &struts, 1, Tol::witness())
        .expect("the duct lofts")
        .body
}

/// The table behind the rows: `cargo test -p mesh --release --features budget
/// -- --ignored --nocapture spline_wall_table`.
#[cfg(feature = "budget")]
#[cfg_attr(test, test, ignore = "prints a table")]
pub fn spline_wall_table() {
    use mesh::budget::{self, Mode};
    let only = std::env::var("ONLY").unwrap_or_default();
    for (name, body) in [
        ("leaf", leaf as fn() -> AtRestBody<f64>),
        ("long leaf", long_leaf),
        ("arc loft 1:1", || lofted_arc(1.0)),
        ("arc loft 1:.5", || lofted_arc(0.5)),
        ("spring", || spring(6)),
        ("duct", duct),
    ] {
        if !name.contains(&only) {
            continue;
        }
        let body = body();
        for delta in [1e-1, 1e-2, 1e-3] {
            budget::arm(Mode::Deviation {
                samples_per_edge: 6,
            });
            let t = std::time::Instant::now();
            let out = mesh::tessellate(&body, delta, Tol::witness());
            let ms = t.elapsed().as_millis();
            let measures = budget::take();
            match out {
                Ok(mesh) => {
                    mesh::validate::check_mesh(&mesh).unwrap();
                    let n = |f| {
                        mesh.patches
                            .iter()
                            .find(|p| p.face == f)
                            .unwrap()
                            .triangles
                            .len()
                    };
                    let total: usize = mesh.patches.iter().map(|p| p.triangles.len()).sum();
                    println!("{name} d={delta:e}: total {total} ({ms} ms)");
                    for m in measures {
                        println!(
                            "    tri {:6} grid {:6} bands {:4} patch {:.0}x{:.0} aspect {:.3e} cert {:.2}d dev {:.3}d ratio {:.2}",
                            n(m.face),
                            m.grid_cells,
                            m.bands,
                            ((m.u.1 - m.u.0) / m.patch_steps.0).ceil(),
                            ((m.v.1 - m.v.0) / m.patch_steps.1).ceil(),
                            m.realized_aspect,
                            m.worst_cert / delta,
                            m.worst_dev / delta,
                            m.worst_ratio,
                        );
                    }
                }
                Err(e) => println!("{name} d={delta:e}: REFUSED {e:?}"),
            }
        }
    }
}
