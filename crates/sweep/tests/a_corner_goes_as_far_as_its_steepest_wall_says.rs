//! **Whether two walls move does not hang on which is listed first.** A
//! pyramid's tip goes along one of its four ridges, whose two walls stay. The
//! other two move by what takes the tip there, one of them 0.4 ε less, which is
//! within what the walls may disagree by. One of the two leans 0.026 off that
//! ridge and the other crosses it. Red where the tip goes as far as the first
//! wall listed says: read off the one that leans, 0.4 ε is 15 ε along the ridge.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3, WorkAllowance};
use topo::test_support::meeting::{Pose, posed_pyramid};

#[test]
fn two_walls_move_whichever_is_listed_first() {
    let tol = Tol::witness();
    // The second base corner is beside the first, whose ridge stays.
    let base = [
        [1.0, 0.0, 0.0],
        [0.998, 0.04, 0.0],
        [-1.0, 0.5, 0.0],
        [-0.5, -1.0, 0.0],
    ];
    let tip = [0.0, 0.0, 1.0];
    let pose = Pose::turn("square", [0.0, 0.0, 1.0], 0.0, [0.0; 3]);
    let body = posed_pyramid(&base, tip, &pose, tol);
    let at = |p: [f64; 3]| Point3::new(p[0], p[1], p[2]);
    // The ridge to the first base corner stays, and so do the walls beside it.
    let along = (at(base[0]) - at(tip)).normalize();
    let walls: Vec<(topo::FaceKey, Vec3<f64>)> = body
        .faces()
        .filter_map(|(f, _)| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame }) => Some((f, frame.axis())),
            _ => None,
        })
        .collect();
    let (stay, go): (Vec<_>, Vec<_>) =
        (walls.into_iter()).partition(|(_, n)| n.z.abs() > 0.999 || n.dot(along).abs() < 1e-9);
    assert_eq!((stay.len(), go.len()), (3, 2));
    let leans = usize::from(go[0].1.dot(along).abs() > go[1].1.dot(along).abs());
    let run = 0.1;
    let asked: Vec<(topo::FaceKey, f64)> = (go.iter().enumerate())
        .map(|(i, (f, n))| {
            let short = if i == leans { 0.4 * tol.eps() } else { 0.0 };
            (*f, n.dot(along) * run - short)
        })
        .collect();
    for first in [1 - leans, leans] {
        let moves: Vec<topo::ChartMove<f64>> = [asked[first], asked[1 - first]]
            .into_iter()
            .chain(stay.iter().map(|&(f, _)| (f, 0.0)))
            .map(|(f, distance)| topo::ChartMove {
                faces: vec![f],
                distance,
            })
            .collect();
        let mut one = topo::Body::clone(&body);
        let band = Band::linear(tol).unwrap();
        topo::offset_surfaces_together(&mut one, &moves, band, tol, WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("the leaning wall first {}: {e:?}", first == leans));
        topo::validate_geometric(&one, tol).unwrap();
    }
}
