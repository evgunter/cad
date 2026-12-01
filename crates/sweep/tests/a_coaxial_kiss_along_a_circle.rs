//! Probe: the coaxial kisses along a circle (work in progress).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::FRAC_PI_2;

use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{AtRestBody, Body};

fn tol() -> Tol {
    Tol::witness()
}

fn turn() -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.7)
}

fn moved(body: Body<f64>, m: &Affine3<f64>) -> Body<f64> {
    topo::transform_rigid(&body, &geom_core::test_support::rigid(m, tol())).expect("rigid")
}

/// Y-axis revolved body to Z axis.
fn y_to_z() -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), FRAC_PI_2)
}

fn revolved(lp: profile::ProfileLoop<f64>) -> Body<f64> {
    let vp = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    moved(revolve(&vp, axis, Revolution::Full, tol()).unwrap().body.into_body(), &y_to_z())
}

/// Ball radius r about (0,0,z), poles on z.
fn ball(r: f64, z: f64) -> Body<f64> {
    let lp = bulge_loop(vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)]);
    moved(revolved(lp), &Affine3::translation(Vec3::new(0.0, 0.0, z)))
}

/// Torus major R minor r about z, centre height z.
fn torus(big: f64, r: f64, z: f64) -> Body<f64> {
    let lp = bulge_loop(vec![(Point2::new(big - r, 0.0), 1.0), (Point2::new(big + r, 0.0), 1.0)]);
    moved(revolved(lp), &Affine3::translation(Vec3::new(0.0, 0.0, z)))
}

fn extruded(loops: Vec<profile::ProfileLoop<f64>>, z0: f64, z1: f64) -> Body<f64> {
    let p = Profile::new(SketchPlane::xy_at(Point3::new(0.0, 0.0, z0)), loops)
        .validate(tol())
        .unwrap();
    extrude(&p, Extrusion::Distance { depth: z1 - z0, side: ExtrudeSide::Along }, tol())
        .unwrap()
        .body
        .into_body()
}

fn square(h: f64) -> profile::ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-h, -h), 0.0),
        (Point2::new(h, -h), 0.0),
        (Point2::new(h, h), 0.0),
        (Point2::new(-h, h), 0.0),
    ])
}

fn circle(r: f64) -> profile::ProfileLoop<f64> {
    profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap().into()
}

fn rod(r: f64, z0: f64, z1: f64) -> Body<f64> {
    extruded(vec![circle(r)], z0, z1)
}

fn bored(h: f64, r: f64, z0: f64, z1: f64) -> Body<f64> {
    extruded(vec![square(h), circle(r)], z0, z1)
}

fn slab(h: f64, z0: f64, z1: f64) -> Body<f64> {
    extruded(vec![square(h)], z0, z1)
}

fn poses() -> Vec<(&'static str, Body<f64>, Body<f64>)> {
    vec![
        ("ball in an equal bore", ball(1.0, 0.0), bored(2.0, 1.0, -2.0, 2.0)),
        ("ball inside an equal rod", ball(1.0, 0.0), rod(1.0, -2.0, 2.0)),
        ("rod with a ball on its end", ball(1.0, 0.0), rod(1.0, -2.0, 0.0)),
        ("ball resting on a torus", ball(2.0, 1.5), torus(2.0, 0.5, 0.0)),
        ("torus on a plate", torus(2.0, 0.5, 0.5), slab(3.0, -1.0, 0.0)),
        ("torus sunk in a slab", torus(2.0, 0.5, -0.5), slab(3.0, -2.0, 0.0)),
    ]
}

fn fin(what: &str, b: Body<f64>, turned: bool) -> AtRestBody<f64> {
    let b = if turned { moved(b, &turn()) } else { b };
    finished(what, b, tol())
}

#[test]
fn probe_every_pose() {
    for turned in [false, true] {
        for (name, a, b) in poses() {
            let (a, b) = (fin(name, a, turned), fin(name, b, turned));
            for (op, x, y, s) in [
                (0, &a, &b, "A∪B"), (0, &b, &a, "B∪A"),
                (1, &a, &b, "A∩B"), (1, &b, &a, "B∩A"),
                (2, &a, &b, "A∖B"), (2, &b, &a, "B∖A"),
            ] {
                let r = match op {
                    0 => topo::union(x, y, tol()),
                    1 => topo::intersect(x, y, tol()),
                    _ => topo::subtract(x, y, tol()),
                };
                let got = match &r {
                    Ok(topo::BooleanResult::Body(bb)) => {
                        let t3 = topo::validate_geometric(&bb.body, tol());
                        let t3p = topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol());
                        let kinds: Vec<String> =
                            bb.contacts().kinds().map(|k| format!("{k:?}").chars().take(12).collect()).collect();
                        format!(
                            "OK {:?} vol={} solids={} t3={} t3p={} recs={:?}",
                            bb.kind,
                            crate::common::differential::body_volume(&bb.body),
                            bb.body.solids().count(),
                            format!("{t3:?}").chars().take(150).collect::<String>(),
                            format!("{t3p:?}").chars().take(300).collect::<String>(),
                            kinds
                        )
                    }
                    Ok(other) => format!("OK {other:?}").chars().take(100).collect(),
                    Err(e) => format!("ERR {e:?}").chars().take(300).collect(),
                };
                eprintln!("PROBE turned={turned} {name} {s}: {got}");
                if let Ok(topo::BooleanResult::Body(bb)) = &r {
                    for k in bb.contacts().kinds() {
                        let desc = |id: topo::EntityId| match id {
                            topo::EntityId::Face(f) => format!(
                                "F{:?}/{:?}/s{:?}",
                                f,
                                bb.body.face(f).and_then(|x| x.surface().ok()).map(|s| s.kind()),
                                bb.body.solid_of_face(f)
                            ),
                            topo::EntityId::Edge(e) => {
                                let ed = bb.body.get_edge(e).unwrap();
                                let f = bb.body.face_of_half_edge(ed.he_plus);
                                format!("E{e:?}/s{:?}", f.and_then(|f| bb.body.solid_of_face(f)))
                            }
                            other => format!("{other:?}"),
                        };
                        use topo::ContactKind as K;
                        use topo::EntityId as E;
                        let (a, b) = match k {
                            K::EdgeEdge(x, y) => (E::Edge(x), E::Edge(y)),
                            K::EdgeFace(x, y) => (E::Edge(x), E::Face(y)),
                            K::FaceFace(x, y) => (E::Face(x), E::Face(y)),
                            K::VertexVertex(x, y) => (E::Vertex(x), E::Vertex(y)),
                            K::VertexEdge(x, y) => (E::Vertex(x), E::Edge(y)),
                            K::VertexFace(x, y) => (E::Vertex(x), E::Face(y)),
                        };
                        eprintln!("   REC {} -- {}", desc(a), desc(b));
                    }
                }
            }
        }
    }
}
