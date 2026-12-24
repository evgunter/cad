//! Scratch readings of a review.
#![allow(
    warnings,
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    clippy::print_stdout
)]
use geom_core::{Arc2, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use std::time::Instant;
use sweep::blend::*;
use sweep::{ExtrudeSide, Extrusion, chamfer::chamfer_edges, extrude};
use topo::{AtRestBody, EdgeKey};
fn tol() -> Tol {
    Tol::witness()
}
fn ext(plane: SketchPlane<f64>, l: profile::ProfileLoop<f64>, h: f64) -> AtRestBody<f64> {
    let p = Profile::new(plane, vec![l]).validate(tol()).unwrap();
    let m = extrude(
        &p,
        Extrusion::Distance {
            depth: h,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body;
    topo::test_support::finished("x", m, tol())
}
fn rod(plane: SketchPlane<f64>, r: f64, h: f64) -> AtRestBody<f64> {
    ext(
        plane,
        RawLoop::new([(
            Point2::new(r, 0.0),
            Segment::Arc(Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: r,
                sweep: std::f64::consts::TAU,
            }),
        )]),
        h,
    )
}
fn upright() -> AtRestBody<f64> {
    rod(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.040)),
        0.010,
        0.080,
    )
}
fn moved(b: &AtRestBody<f64>, x: f64, y: f64, z: f64) -> AtRestBody<f64> {
    topo::test_support::finished(
        "m",
        topo::transform_rigid(&**b, &RigidMotion::translation(Vec3::new(x, y, z)).unwrap())
            .unwrap(),
        tol(),
    )
}
fn boxy(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let p = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
        .map(|(a, b)| (Point2::new(a, b), Segment::Line));
    ext(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0)),
        RawLoop::new(p),
        z.1 - z.0,
    )
}
fn rim(b: &AtRestBody<f64>, side: f64) -> Vec<EdgeKey> {
    b.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (f, g) = topo::readback::edge_sides(b, e).unwrap().faces();
            let r = [f, g].map(|f| match b.face_surface(f).unwrap() {
                geom::Surface::Cylinder { radius, .. } => Some(radius.get()),
                _ => None,
            });
            let (sf, sg) = topo::readback::edge_sides(b, e).unwrap().surfaces();
            let c = b
                .get_curve_geom(b.get_edge(e).unwrap().curve)
                .unwrap()
                .certified()
                .unwrap();
            let (t0, t1) = c.params();
            r[0].is_some()
                && r[1].is_some()
                && sf != sg
                && c.carrier().eval(0.5 * (t0 + t1)).x * side > 0.0
        })
        .collect()
}
fn ask(what: &str, b: &AtRestBody<f64>, on: &[EdgeKey], size: f64, chamfer: bool) {
    let t = Instant::now();
    let a = if chamfer {
        chamfer_edges(b, on, size, tol()).map(|_| ())
    } else {
        fillet_edges(b, on, size, tol()).map(|_| ())
    };
    let s = match a {
        Ok(()) => "BUILT".to_string(),
        Err(e) => format!("{}", e.error),
    };
    println!(
        "{what} n={} {} {size}: {:.2}s\n    {s}",
        on.len(),
        if chamfer { "chamfer" } else { "fillet" },
        t.elapsed().as_secs_f64()
    );
}
fn ends(b: &AtRestBody<f64>, on: &[EdgeKey]) {
    for e in on {
        let (p, q) = b.edge_vertices(*e).unwrap();
        let at = |v| {
            let x = b.get_point(b.get_vertex(v).unwrap().point).unwrap();
            (x.x, x.y, x.z)
        };
        println!("   edge {:?} -> {:?}", at(p), at(q));
    }
}
fn b_mid(b: &AtRestBody<f64>, e: EdgeKey) -> Point3<f64> {
    let c = b
        .get_curve_geom(b.get_edge(e).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap();
    let (a, z) = c.params();
    c.carrier().eval(0.5 * (a + z))
}
#[test]
fn rev_f_lens() {
    // the lens, the flats of a drilled shaft, a hole off the axis, a rod cut aslant asked near its own radius
    let h = 19f64.sqrt();
    let a = 2.0 * (h / 10.0).asin();
    let k = 1e-3;
    let lens = RawLoop::new([
        (
            Point2::new(0.0, -h * k),
            Segment::Arc(Arc2 {
                centre: Point2::new(-9.0 * k, 0.0),
                radius: 10.0 * k,
                sweep: a,
            }),
        ),
        (
            Point2::new(0.0, h * k),
            Segment::Arc(Arc2 {
                centre: Point2::new(9.0 * k, 0.0),
                radius: 10.0 * k,
                sweep: a,
            }),
        ),
    ]);
    let lens = ext(SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.0)), lens, 0.01);
    let e: Vec<EdgeKey> = lens
        .edges()
        .map(|x| x.0)
        .filter(|&e| {
            let (f, g) = topo::readback::edge_sides(&lens, e).unwrap().faces();
            [f, g].iter().all(|f| {
                matches!(
                    lens.face_surface(*f).unwrap(),
                    geom::Surface::Cylinder { .. }
                )
            })
        })
        .collect();
    for d in [0.001, 0.0086, 0.009, 0.012] {
        ask("lens", &lens, &e[..1], d, true);
    }
    panic!("read the lines above");
}
#[test]
fn rev_f_off() {
    let hole = |r: f64| {
        let b = rod(SketchPlane::yz(), r, 0.040);
        moved(&b, -0.020, 0.0, 0.0)
    };
    let off = topo::subtract(&upright(), &moved(&hole(0.003), 0.0, 0.002, 0.0), tol())
        .unwrap()
        .body()
        .unwrap()
        .body
        .clone();
    for s in [0.002, 0.0024, 0.0026, 0.0044, 0.012] {
        ask("hole off by 2", &off, &rim(&off, 1.0), s, false);
    }
    panic!("read the lines above");
}
#[test]
fn rev_f_rod() {
    let rod = self::rod(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.02)),
        0.002,
        0.04,
    );
    let turn = RigidMotion::rotation_about_normalized_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        0.6,
    )
    .unwrap();
    let rod =
        topo::test_support::finished("r", topo::transform_rigid(&*rod, &turn).unwrap(), tol());
    let cut = topo::intersect(
        &rod,
        &boxy((-0.05, 0.05), (-0.05, 0.05), (-0.05, 0.0)),
        tol(),
    )
    .unwrap()
    .body()
    .unwrap()
    .body
    .clone();
    let e: Vec<EdgeKey> = cut
        .edges()
        .map(|x| x.0)
        .filter(|&e| {
            let (f, g) = topo::readback::edge_sides(&cut, e).unwrap().faces();
            let c = b_mid(&cut, e);
            let k = [f, g]
                .iter()
                .filter(|f| {
                    matches!(
                        cut.face_surface(**f).unwrap(),
                        geom::Surface::Cylinder { .. }
                    )
                })
                .count();
            k == 1 && c.z.abs() < 1e-7
        })
        .collect();
    for s in [0.001, 0.0018, 0.00198, 0.001992, 0.001995, 0.001999, 0.0021] {
        ask("aslant rod", &cut, &e, s, false);
    }
    panic!("read the lines above");
}
#[test]
fn rev_f_shaft() {
    let hole = |r: f64| {
        let b = rod(SketchPlane::yz(), r, 0.040);
        moved(&b, -0.020, 0.0, 0.0)
    };
    let shaft = topo::subtract(&upright(), &hole(0.003), tol())
        .unwrap()
        .body()
        .unwrap()
        .body
        .clone();
    for s in [0.0034, 0.0035, 0.0035000000001, 0.004] {
        ask("shaft", &shaft, &rim(&shaft, 1.0), s, false);
    }
    for s in [0.019, 0.025] {
        ask("shaft", &shaft, &rim(&shaft, 1.0), s, true);
    }
    let cut = topo::intersect(
        &shaft,
        &boxy((-0.05, 0.05), (0.0010, 0.05), (-0.03, 0.03)),
        tol(),
    )
    .unwrap()
    .body()
    .unwrap()
    .body
    .clone();
    let r = rim(&cut, 1.0);
    ends(&cut, &r);
    for s in [0.0031, 0.0034] {
        ask("y>=1", &cut, &r, s, false);
    }
    for s in [0.0205] {
        ask("y>=1", &cut, &r, s, true);
    }
    panic!("read the lines above");
}
