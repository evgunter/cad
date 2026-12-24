//! Probes of what a blend's growth is told as, on bodies: each prints and then fails, so that the log is kept.
#![allow(warnings, clippy::all)]
use geom_core::{Arc2, Point2, Point3, RigidMotion, Tol, Vec2, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use std::time::Instant;
use sweep::blend::{BlendError, BlendKind, fillet_edges};
use sweep::chamfer::chamfer_edges;
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{AtRestBody, EdgeKey};
fn tol() -> Tol {
    Tol::witness()
}
macro_rules! raw {
    ($x:expr) => {
        <_ as RawLoop<_>>::new($x)
    };
}
fn ext(plane: SketchPlane<f64>, ring: profile::ProfileLoop<f64>, h: f64) -> AtRestBody<f64> {
    let profile = Profile::new(plane, vec![ring]).validate(tol()).unwrap();
    let made = extrude(
        &profile,
        Extrusion::Distance {
            depth: h,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body;
    topo::test_support::finished("x", made, tol())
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
fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let pts = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    ext(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, z.0)),
        RawLoop::new(pts.map(|(a, b)| (Point2::new(a, b), Segment::Line))),
        z.1 - z.0,
    )
}
fn mv(b: &AtRestBody<f64>, v: Vec3<f64>) -> AtRestBody<f64> {
    topo::test_support::finished(
        "m",
        topo::transform_rigid(&**b, &RigidMotion::translation(v).unwrap()).unwrap(),
        tol(),
    )
}
fn kind(b: &AtRestBody<f64>, f: topo::FaceKey) -> String {
    format!("{:?}", b.face_surface(f).unwrap().kind())
}
fn edges(
    b: &AtRestBody<f64>,
    want: impl Fn([String; 2], [bool; 1], Point3<f64>) -> bool,
) -> Vec<EdgeKey> {
    b.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (f, g) = topo::readback::edge_sides(b, e).unwrap().faces();
            let c = b
                .get_curve_geom(b.get_edge(e).unwrap().curve)
                .unwrap()
                .certified()
                .unwrap();
            let (t0, t1) = c.params();
            want(
                [kind(b, f), kind(b, g)],
                [f == g || b.get_face(f).unwrap().surface == b.get_face(g).unwrap().surface],
                c.carrier().eval(0.5 * (t0 + t1)),
            )
        })
        .collect()
}
fn ask(what: &str, b: &AtRestBody<f64>, on: &[EdgeKey], size: f64, k: BlendKind) {
    let t = Instant::now();
    let a = match k {
        BlendKind::Fillet => fillet_edges(b, on, size, tol()).map(|_| ()),
        BlendKind::Chamfer => chamfer_edges(b, on, size, tol()).map(|_| ()),
    };
    match a {
        Ok(()) => println!("{what} {k:?} {size}: BUILT {:.2?}", t.elapsed()),
        Err(e) => println!("{what} {k:?} {size}: {:.2?} {}", t.elapsed(), e.error),
    }
}
#[test]
fn rev_g_ring() {
    // A napkin ring: a sphere's zone round a bore. Bore radius 10, height 4.
    let (a, h, r) = (0.010, 0.002, (0.010f64.powi(2) + 0.002f64.powi(2)).sqrt());
    let half = (h / r).asin();
    let lp = RawLoop::new([
        (
            Point2::new(a, -h),
            Segment::Arc(Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: r,
                sweep: 2.0 * half,
            }),
        ),
        (Point2::new(a, h), Segment::Line),
    ]);
    match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) {
        Ok(p) => {
            let axis = RevolveAxis {
                origin: Point2::new(0.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
            };
            let ring = revolve(&p, axis, Revolution::Full, tol()).unwrap().body;
            let ring = topo::test_support::finished("ring", ring, tol());
            let top = edges(&ring, |k, s, m| !s[0] && m.y > 0.001);
            println!("ring top edges {} of {}", top.len(), ring.edges().count());
            for d in [0.001, 0.003, 0.0039, 0.00396, 0.00401, 0.0041, 0.005, 0.007] {
                ask("ring", &ring, &top, d, BlendKind::Chamfer);
            }
            for d in [0.00005, 0.0003] {
                ask("ring", &ring, &top, d, BlendKind::Fillet);
            }
        }
        Err(e) => println!("profile {e:?}"),
    }
    panic!("printed");
}
fn rim(asks: &[(f64, BlendKind)]) {
    let cy = |k: &[String; 2]| k.iter().all(|k| k == "Cylinder");
    let shaft = rod(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.040)),
        0.010,
        0.080,
    );
    let hole = mv(
        &rod(SketchPlane::yz(), 0.003, 0.040),
        Vec3::new(-0.020, 0.0, 0.0),
    );
    let t = Instant::now();
    let b = topo::subtract(&shaft, &hole, tol())
        .unwrap()
        .body()
        .unwrap()
        .body
        .clone();
    println!("boolean {:.2?}", t.elapsed());
    let on = edges(&b, |k, s2, m| cy(&k) && !s2[0] && m.x > 0.0);
    for (z, k) in asks {
        ask(&format!("rim of {}", on.len()), &b, &on, *z, *k);
    }
    panic!("printed");
}
#[test]
fn rev_g_rim_near_the_stop() {
    rim(&[
        (0.00348, BlendKind::Fillet),
        (0.003495, BlendKind::Fillet),
        (0.0034989, BlendKind::Fillet),
    ]);
}
#[test]
fn rev_g_rim_fillets() {
    rim(&[
        (0.001, BlendKind::Fillet),
        (0.0034, BlendKind::Fillet),
        (0.004, BlendKind::Fillet),
        (0.0105, BlendKind::Fillet),
    ]);
}
#[test]
fn rev_g_rim_chamfers() {
    rim(&[
        (0.001, BlendKind::Chamfer),
        (0.019, BlendKind::Chamfer),
        (0.0192, BlendKind::Chamfer),
        (0.025, BlendKind::Chamfer),
    ]);
}
fn cut(args: &[f64]) {
    let cy = |k: &[String; 2]| k.iter().all(|k| k == "Cylinder");
    let shaft = rod(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.040)),
        0.010,
        0.080,
    );
    let hole = mv(
        &rod(SketchPlane::yz(), 0.003, 0.040),
        Vec3::new(-0.020, 0.0, 0.0),
    );
    let t = Instant::now();
    let _b = topo::subtract(&shaft, &hole, tol())
        .unwrap()
        .body()
        .unwrap()
        .body
        .clone();
    println!("boolean {:.2?}", t.elapsed());
    for c in &args[..1] {
        println!("---");
        let c = *c;
        let mut w = shaft.clone();
        for y in [(c, 0.02), (-0.02, -c)] {
            match topo::subtract(&w, &slab((-0.02, 0.02), y, (-0.05, 0.05)), tol()) {
                Ok(m) => {
                    w = m.body().unwrap().body.clone();
                }
                Err(e) => {
                    println!("cut refused {e:?}");
                    return;
                }
            }
        }
        match topo::subtract(&w, &hole, tol()) {
            Ok(m) => {
                w = m.body().unwrap().body.clone();
            }
            Err(e) => {
                println!("hole refused {:.300}", format!("{e:?}"));
                continue;
            }
        }
        let on = edges(&w, |k, s, m| cy(&k) && !s[0] && m.x > 0.0 && m.z > 0.0);
        println!("cut at {c}: rim edges {}", on.len());
        for z in &args[1..] {
            let (z, k) = if *z < 0.0 {
                (-z, BlendKind::Chamfer)
            } else {
                (*z, BlendKind::Fillet)
            };
            ask("cut rim", &w, &on, z, k);
        }
    }
    panic!("printed");
}
#[test]
fn rev_g_cut_a() {
    cut(&[0.0029997, 0.0036, 0.0042, 0.0044]);
}
#[test]
fn rev_g_cut_b() {
    cut(&[0.0015, -0.0225, -0.0230, -0.0236]);
}
#[test]
fn rev_g_cut_c() {
    cut(&[0.002997, 0.0031, 0.0032, 0.0033, 0.0042]);
}
