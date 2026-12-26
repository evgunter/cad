//! **Two tied solids at a shared corner, read by an edge far longer than
//! either** ([`super::cone_classes`]): each edge's class is the one it has over
//! flush solids.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};

/// **A long edge at a reflex corner of two stacked blocks is classed as over
/// flush ones**, through a subtraction. Two prisms on one L, the upper's
/// bottom leaning into the lower by under ε as far as it runs; a pyramid 30
/// long with its apex at the reflex corner, less the two. The corner's edges
/// say nothing of how far the L runs between them. The blocks' vertices list
/// the touching faces first, so that the first reference lies on one. Red
/// where the divider's run is not read: every edge then reads inside.
#[test]
fn a_long_edge_at_a_tied_reflex_corner_is_classed_as_at_a_flush_one() {
    use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
    use crate::test_support_meeting::{MEET, Pose, apex_pyramid_kept};
    let tol = Tol::witness();
    let foot = [
        (1.0, -1.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (0.0, 0.0),
        (0.0, -1.0),
    ];
    let stack = |lean: f64| {
        let mut body = crate::Body::<f64>::new();
        for (z, lean) in [((0.0, 1.0), lean), ((-1.0, 0.0), 0.0)] {
            let place = |x: f64, y: f64, z: f64| {
                Point3::from_array(MEET) + Vec3::new(x, y, z - lean * (0.6 * x + 0.2 * y))
            };
            prism_ops(&mut body, &foot, z, place, FaceGeometry::Certified, tol);
        }
        describe_as_intersections(&mut body, tol);
        let meet: Vec<_> = body
            .vertex_points()
            .filter(|(_, p)| (*p - Point3::from_array(MEET)).norm() < 1e-6)
            .map(|(v, _)| v)
            .collect();
        for v in meet {
            body.vertices[v].emanating = Some(body.vertex_orbit_linked(v)[1]);
        }
        <f64 as crate::AtRestPolicy>::finish(crate::Built::of(body), tol).expect("two blocks")
    };
    let rays = [
        [16.0, -2.6, -25.2],
        [-17.6, -22.6, 8.9],
        [22.4, -5.8, -19.0],
    ];
    let tool = apex_pyramid_kept(&rays, &Pose::rest(), tol).expect("a pyramid");
    let classes = |lean: f64| {
        let Ok(crate::BooleanResult::Body(cut)) = crate::subtract(&tool, &stack(lean), tol) else {
            panic!("a body");
        };
        let classes = cut.naming.edge_classes.iter();
        classes
            .filter(|c| c.operand == crate::Operand::A)
            .map(|c| (c.edge, c.class))
            .collect::<Vec<_>>()
    };
    let flush = classes(0.0);
    assert!(
        flush.iter().any(|c| c.1 == crate::SideCode::Out)
            && flush.iter().any(|c| c.1 == crate::SideCode::In),
        "{flush:?}"
    );
    assert_eq!(classes(tol.eps()), flush);
}
