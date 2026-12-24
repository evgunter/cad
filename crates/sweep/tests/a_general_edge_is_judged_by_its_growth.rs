//! scratch
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Arc2, Point2, Point3, Real, RigidMotion, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, EdgeKey, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// A rod about `plane`'s normal from its origin, its circle cut in `parts` arcs.
fn rod(plane: SketchPlane<f64>, r: f64, h: f64, parts: u32) -> AtRestBody<f64> {
    let turn = 2.0 * f64::pi() / f64::from(parts);
    let ring = RawLoop::new((0..parts).map(|i| {
        let (s, c) = (turn * f64::from(i)).sin_cos();
        (
            Point2::new(r * c, r * s),
            Segment::Arc(Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: r,
                sweep: turn,
            }),
        )
    }));
    let profile = Profile::new(plane, vec![ring]).validate(tol()).unwrap();
    let depth = Extrusion::Distance {
        depth: h,
        side: ExtrudeSide::Along,
    };
    sweep::test_support::finished("rod", extrude(&profile, depth, tol()).unwrap().body, tol())
}

fn run(parts: u32) -> AtRestBody<f64> {
    rod(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.040)),
        0.010,
        0.080,
        parts,
    )
}

fn tee(parts: u32) -> AtRestBody<f64> {
    let branch = rod(SketchPlane::yz(), 0.006, 0.040, 1);
    topo::union(&run(parts), &branch, tol())
        .unwrap()
        .body()
        .unwrap()
        .body
        .clone()
}

fn shaft(hole: f64) -> AtRestBody<f64> {
    let back = RigidMotion::translation(Vec3::new(-0.020, 0.0, 0.0)).unwrap();
    let hole = topo::transform_rigid(&*rod(SketchPlane::yz(), hole, 0.040, 1), &back).unwrap();
    let hole = topo::test_support::finished("hole", hole, tol());
    topo::subtract(&run(1), &hole, tol())
        .unwrap()
        .body()
        .unwrap()
        .body
        .clone()
}

fn faces(b: &AtRestBody<f64>, e: EdgeKey) -> [FaceKey; 2] {
    let (f, g) = topo::readback::edge_sides(b, e).unwrap().faces();
    [f, g]
}

fn rims(b: &AtRestBody<f64>, on: f64) -> Vec<EdgeKey> {
    b.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let radii = faces(b, e).map(|f| match b.face_surface(f).unwrap() {
                geom::Surface::Cylinder { radius, .. } => radius.get(),
                _ => 0.0,
            });
            let c = b
                .get_curve_geom(b.get_edge(e).unwrap().curve)
                .unwrap()
                .certified()
                .unwrap();
            let (t0, t1) = c.params();
            let mid = c.carrier().eval(0.5 * (t0 + t1));
            radii.iter().all(|r| *r > 0.0) && radii[0] != radii[1] && mid.x * on > 0.0
        })
        .collect()
}

#[test]
fn probe() {
    let say = |what: &str, b: &AtRestBody<f64>, on: &[EdgeKey], size: f64, ball: bool| {
        let t = std::time::Instant::now();
        let r = if ball {
            sweep::blend::fillet_edges(b, on, size, tol()).map(|_| ())
        } else {
            sweep::chamfer::chamfer_edges(b, on, size, tol()).map(|_| ())
        };
        println!(
            "{what} {size} {ball} {}: {} || {:?}",
            on.len(),
            r.as_ref()
                .map_or_else(|e| e.to_string(), |_| "built".into()),
            r.as_ref().map_err(|e| format!("{:?}", e.error)
                .chars()
                .take(300)
                .collect::<String>())
        );
        println!("   {:?}", t.elapsed());
    };
    for parts in [1, 2] {
        let b = tee(parts);
        let rim = rims(&b, 1.0);
        for e in &rim {
            println!(
                "{e:?} {:?} {:?}",
                b.edge_vertices(*e),
                faces(&b, *e).map(|f| b.get_face(f).unwrap().surface)
            );
        }
        say("tee", &b, &rim, 0.001, true);
        say("tee", &b, &rim, 0.001, false);
        for e in &rim {
            say("tee one", &b, &[*e], 0.001, true);
        }
        say("tee two", &b, &rim[..2], 0.001, true);
        say("tee one large", &b, &rim[..1], 0.05, true);
        let all: Vec<_> = b.edges().map(|(e, _)| e).collect();
        say("tee all", &b, &all, 0.001, true);
    }
    let b = shaft(0.003);
    for on in [-1.0, 1.0] {
        let rim = rims(&b, on);
        println!("shaft side {on}: {}", rim.len());
        for r in [0.001, 0.0034, 0.004] {
            say("shaft", &b, &rim, r, true);
        }
        for r in [0.001, 0.025] {
            say("shaft", &b, &rim, r, false);
        }
        say("shaft one", &b, &rim[..1], 0.001, true);
    }
    let b = shaft(0.0085);
    let rim = rims(&b, 1.0);
    say("wide", &b, &rim, 0.001, true);
}
