//! **A cylinder and its cap moved by a general turn are decided parallel**,
//! at the least ε the part's own extent admits, and their circle edge is
//! still a circle. A move takes each stored frame to its nearest rotation,
//! which no two frames share bit for bit, so what holds the wall's axis
//! along the cap's normal after a move is the band.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::k_stats::decide;
use geom_core::predicate::Margin;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Point3, RigidMotion, Sign, Tol, UnitVec3, Vec3};
use topo::Body;

use crate::common::bores::turned_cylinder;

/// The wall's axis, the caps' normals, and each circle edge's normal.
fn directions(body: &Body<f64>) -> (Vec<Vec3<f64>>, Vec<Vec3<f64>>) {
    let (mut walls, mut flats) = (vec![], vec![]);
    for (_, s) in body
        .faces()
        .map(|(k, _)| (k, body.face_surface(k).unwrap()))
    {
        match s {
            Surface::Cylinder { frame, .. } => walls.push(frame.axis()),
            Surface::Plane { frame, .. } => flats.push(frame.axis()),
            other => panic!("a cylinder has no {other:?}"),
        }
    }
    for (_, e) in body.edges() {
        if let Some(c) = body.get_curve_geom(e.curve).and_then(|c| c.certified())
            && let Some(circle) = c.carrier().as_circle()
        {
            flats.push(circle.frame().axis());
        }
    }
    (walls, flats)
}

/// 100 turns, each composed onto the last: after each, the axis against
/// every cap's normal and every rim's, over the cylinder's extent, is
/// decided `Zero` at the least ε that extent admits; after the last the
/// body rests at tier 3, its circle edges decided. Some move parts the
/// axis from a cap's normal by a bit, so the row reads the band.
#[test]
fn a_moved_cylinders_axis_is_decided_along_its_caps_normal() {
    const H: f64 = 5.0;
    let eps = geom_core::tolerance::eps_admitting_extent(H, geom_core::tolerance::DEFAULT_K);
    let band = Band::new(eps, geom_core::tolerance::DEFAULT_K * eps).unwrap();
    let mut body = turned_cylinder(0.3, H);
    let turn = RigidMotion::rotation_about_axis(
        Point3::new(0.3, -1.2, 0.7),
        UnitVec3::squared(Vec3::new(0.3, -0.7, 0.2)),
        1.234,
    )
    .unwrap();
    let mut parted = 0;
    for k in 0..100 {
        body = topo::transform_rigid(&body, &turn).unwrap();
        let (walls, flats) = directions(&body);
        assert!(
            !walls.is_empty() && flats.len() > 2,
            "caps and rims: {flats:?}"
        );
        for w in &walls {
            for n in &flats {
                parted += usize::from(!w.same_bits(*n) && !w.same_bits(-*n));
                let across = Margin::levered(w.cross(*n).norm(), fixture_lever(H));
                assert_eq!(
                    decide(geom_core::test_support::StandIn::Reading, across, band).ok(),
                    Some(Sign::Zero),
                    "after turn {k}: {w:?} against {n:?}"
                );
            }
        }
    }
    assert!(parted > 0, "every axis kept its cap's bits");
    assert_eq!(
        topo::test_support::validate_completed(&body, Tol::witness()),
        Ok(())
    );
}
