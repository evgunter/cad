//! Review of PR 11884: a touch along a ruling, placed on a round wall and on its slid twin.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, missing_docs)]
use geom_core::{Band, Point2, Point3, Tol, Vec2};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{CensusContact, ValidationError};
fn main() {
    let tol = Tol::witness();
    for x in [0.0, 0.5] {
        // A half disc: its flat side and its arc meet along the ruling from (0, 1, 0) to (x, 1, 1).
        let lp = bulge_loop(vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)]);
        let vp = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol).unwrap();
        let post = extrude(&vp, Extrusion::Distance { depth: 1.0, side: ExtrudeSide::Along, slide: Vec2::new(x, 0.0) }, tol).unwrap();
        let mut body: topo::Body<f64> = (*post.body).clone();
        let brick = sweep::test_support::brick((-2.0, 2.0), (1.0, 2.0), (0.2, 0.8), tol);
        topo::graft_disjoint(&mut body, &brick).unwrap();
        let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let near = |p: Point3<f64>, q: Point3<f64>| (p - q).norm() < 1e-9;
        let (a, b) = (Point3::new(0.0, 1.0, 0.0), Point3::new(x, 1.0, 1.0));
        let edge = body.edges().map(|(e, _)| e).find(|&e| { let (v, w) = body.edge_vertices(e).unwrap(); let (p, q) = (at(v), at(w)); near(p, a) && near(q, b) || near(p, b) && near(q, a) }).unwrap();
        let face = body.faces().map(|(f, _)| f).filter(|&f| { let n = body.face_surface(f).unwrap(); matches!(n, geom::Surface::Plane { frame } if frame.axis().y.abs() > 0.99 && (frame.origin().y - 1.0).abs() < 1e-9) }).last().unwrap();
        let finding = ValidationError::UnrecordedContact { contact: CensusContact::EdgeFaceOverlap { edge, face }, witness: String::new(), margin: None };
        let got = topo::ContactPlaces::new(&body, Band::linear(tol).unwrap()).of(&finding);
        println!("slide {x}: placed {:?}", got.map(|p| p.into_iter().map(|p| p.point).collect::<Vec<_>>()));
    }
}
