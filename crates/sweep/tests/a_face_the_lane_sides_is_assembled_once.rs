//! **Tier 3 assembles a face its quadrature lane sides once.** Check 6
//! reads the side of a cylinder or sphere face no closed form parses
//! through the rotational lane, and check 7 reads the face's volume from
//! what that reading assembled.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::props::quad::lane_work_by;
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::Body;
use topo::splitting::{SplitPart, split};

/// A unit cylinder on z, and its part above a plane tilted across its
/// wall, which the plane's ellipse trims.
fn whole_and_cut(tol: Tol) -> (Body<f64>, Body<f64>) {
    let lp = profile::circle(Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let profile = Profile::new(SketchPlane::xy(), vec![lp.into()])
        .validate(tol)
        .unwrap();
    let depth = Extrusion::Distance {
        depth: 2.5,
        side: ExtrudeSide::Along,
    };
    let whole = extrude(&profile, depth, tol).unwrap().body;
    let whole = topo::test_support::finished("the cylinder", whole, tol);
    let tilt = 0.3_f64;
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.0, 1.25),
        Vec3::new(tilt.sin(), 0.0, tilt.cos()),
        tol,
    );
    let parts = split(&whole, &plane, tol).unwrap();
    let SplitPart::Body(above) = &parts.above else {
        panic!("the part above carries material");
    };
    (Body::clone(&whole), Body::clone(above))
}

/// How many cylinder faces `body` has.
fn walls(body: &Body<f64>) -> usize {
    body.faces()
        .filter(|&(k, _)| matches!(body.face_surface(k), Ok(geom::Surface::Cylinder { .. })))
        .count()
}

/// **A wall is assembled once and its edges entered once**, for its side
/// and its volume together: a door that makes check 7 does the lane's
/// work of one that stops at the side. So by the composed door, by the
/// one-pass one, and by the finish. None on a body no face of which the
/// lane sides. And the volume read so is the one read from the body
/// alone, bit for bit.
#[test]
fn a_walls_side_and_volume_read_one_assembly() {
    let tol = Tol::witness();
    let (whole, cut) = whole_and_cut(tol);
    let (_, sides) = lane_work_by(|| topo::geometric(&cut, tol).map(drop).unwrap());
    assert_eq!(sides.assembled, walls(&cut), "one assembly a wall");
    assert!(sides.entered >= sides.assembled, "a wall's edges");

    let (kept, work) = lane_work_by(|| topo::validate_geometric_certificate(&cut, tol).unwrap());
    assert_eq!(work, sides, "the composed door");
    let (_, work) = lane_work_by(|| topo::contact_marks(&cut, tol).unwrap());
    assert_eq!(work, sides, "the one-pass door");
    let raw = cut.clone();
    let (_, work) = lane_work_by(|| topo::test_support::finished("the cut", raw, tol));
    assert_eq!(work, sides, "the finish");
    let (_, work) = lane_work_by(|| topo::validate_geometric(&whole, tol).unwrap());
    assert_eq!((work.assembled, work.entered), (0, 0), "closed forms alone");

    // A resolution this coarse is met by each face's first round, where
    // the sign was read too.
    let coarse = topo::test_support::resolution(1.0);
    // Raw door: tier 3 passes this body (above), and the measurement of it alone is the subject, against the one check 7 reads.
    let alone = topo::test_support::measure_unvalidated(&cut, tol, coarse).unwrap();
    let ends = |e: topo::VolumeEnclosure| {
        [
            e.volume.expect("a certified volume").lo(),
            e.volume.expect("a certified volume").hi(),
            e.surface_area,
        ]
        .map(f64::to_bits)
    };
    assert_eq!(ends(kept.enclosure()), ends(alone.enclosure.enclosure()));
}

/// **A boolean's result gate does the lane's work once too**: the
/// cylinder less a tilted block, whose result's walls the lane sides. The
/// whole operation assembles and enters what one reading of its result's
/// sides does.
#[test]
fn a_booleans_gate_reads_each_side_and_volume_from_one_assembly() {
    let tol = Tol::witness();
    let (whole, _) = whole_and_cut(tol);
    let block = topo::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.0, 3.0), tol);
    let tilt = geom_core::Affine3::translation(Vec3::new(0.0, 0.0, 1.25))
        * geom_core::Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.3);
    let block = topo::transform_rigid(&block, &geom_core::test_support::rigid(&tilt, tol)).unwrap();
    let (whole, block) = (
        topo::test_support::finished("the cylinder", whole, tol),
        topo::test_support::finished("the block", block, tol),
    );
    let (made, op) = lane_work_by(|| topo::boolean::subtract(&whole, &block, tol).unwrap());
    let body = &made.body().unwrap().body;
    let (_, sides) = lane_work_by(|| topo::geometric(body, tol).map(drop).unwrap());
    assert_eq!(sides.assembled, walls(body), "one assembly a wall");
    assert!(sides.assembled > 0, "the cut leaves a wall");
    assert_eq!(op, sides, "the operation against one reading of the sides");
}
