//! **The curved faces whose side neither the closed form nor the lane
//! reads**, each off a public door, read by check 6 at a point clear of
//! their edges: a cone face between two hyperbolas, which no closed form
//! takes, and a cylinder face a few ε wide, whose mean width is in the
//! band. Each body is sound as built, and each such face turned alone is
//! named.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/validate.rs",
    "crates/topo/src/spline_trim.rs",
    "crates/topo/src/spline_trim/",
];

use geom::Surface;
use geom_core::{Point2, Tol, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{Body, BooleanResult, ValidationError};

/// `body` is sound, and each of its faces that `of` takes is named when it
/// alone is turned; how many those are.
fn each_is_named_when_turned(body: &Body<f64>, of: fn(&Surface<f64>) -> bool) -> usize {
    let tol = Tol::witness();
    assert_eq!(topo::validate_geometric(body, tol), Ok(()), "as built");
    let faces = body.faces().map(|(face, _)| face);
    let of: Vec<_> = faces
        .filter(|&face| of(body.face_surface(face).unwrap()))
        .collect();
    for &face in &of {
        let turned = body.flipped_face_sense_for_tests(face, tol).unwrap();
        let found = topo::validate_geometric(&turned, tol).unwrap_err();
        let named = ValidationError::CurvedSenseInverted { face };
        assert!(found.contains(&named), "{face:?} turned: {found:?}");
    }
    of.len()
}

/// **A cone face between two hyperbolas is read**: the cavity's wall of a
/// frustum turned three quarters round and hollowed, whose flat ends are
/// offset off the cone's axis and cut it in hyperbolas.
///
/// *Breaks if* a cone face passes unread, or an image that is a projection
/// is not read.
#[test]
fn a_cone_face_between_hyperbolas_is_named_when_turned() {
    let tol = Tol::witness();
    let corners = [(0.0, 0.0), (1.0, 0.0), (0.5, 2.0), (0.0, 2.0)];
    let outline = ProfileLoop::polygon(corners.map(|(x, y)| Point2::new(x, y)));
    let outline = Profile::new(SketchPlane::xy(), vec![outline])
        .validate(tol)
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let turn = Revolution::Partial(1.5 * core::f64::consts::PI);
    let solid = revolve(&outline, axis, turn, tol).unwrap().body;
    let solid = finished("the frustum", solid.into_body(), tol);
    let hollow = topo::shell(&solid, 0.05, tol, geom_core::WorkAllowance::ONE)
        .unwrap()
        .body;
    let read = each_is_named_when_turned(&hollow, |s| matches!(s, Surface::Cone { .. }));
    assert!(read >= 2, "the wall and the cavity's: {read}");
}

/// **A cylinder face a few ε wide is read**: the end of a three-sided plug,
/// `24ε` by `40ε`, on the pipe's wall that it is cut from. Its mean width is
/// 6 to 10ε, in the band.
///
/// *Breaks if* a cylinder face that the lane leaves in band passes unread.
#[test]
fn a_cylinder_face_a_few_eps_wide_is_named_when_turned() {
    let tol = Tol::witness();
    let e = tol.eps();
    if e < 1e-10 {
        test_utils::vacuity::stood_down(
            "ε below 1e-10",
            "a plug of 1e-21 m³ may refuse as one whose volume is not told from none",
        );
        return;
    }
    let circle = profile::circle(Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let section = Profile::new(SketchPlane::yz(), vec![circle.into()])
        .validate(tol)
        .unwrap();
    let along = Extrusion::straight(4.0, ExtrudeSide::Along);
    let pipe = finished("the pipe", extrude(&section, along, tol).unwrap().body, tol);
    let (w, l) = (24.0 * e, 40.0 * e);
    let triangle = [(1.7, 0.1), (1.7 + l, 0.1), (1.7 + l, 0.1 + w)];
    let bar = topo::test_support::prism_z::<f64>(&triangle, 0.5, 1.5, tol).body;
    let bar = finished("the bar", bar, tol);
    let BooleanResult::Body(plug) = topo::intersect(&pipe, &bar, tol).unwrap() else {
        panic!("the plug is empty")
    };
    let read = each_is_named_when_turned(&plug.body, |s| matches!(s, Surface::Cylinder { .. }));
    assert_eq!(read, 1, "the plug's round end");
}
