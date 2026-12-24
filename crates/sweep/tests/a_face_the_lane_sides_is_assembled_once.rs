//! **Tier 3 assembles a face its quadrature lane sides once.** Check 6
//! reads the side of a cylinder or sphere face no closed form parses
//! through the rotational lane, and check 7 reads the face's volume from
//! what that reading assembled.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::Body;
use topo::splitting::{SplitPart, split};
use topo::test_support::read_points::assemblies;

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

/// **One assembly a face**, for its side and its volume together, by the
/// composed door and by the one-pass one; the same count where check 7 is
/// not made; none on a body no face of which the lane sides. And the
/// volume read so is the one read from the body alone, bit for bit.
#[test]
fn a_walls_side_and_volume_read_one_assembly() {
    let tol = Tol::witness();
    let (whole, cut) = whole_and_cut(tol);
    let walls = cut
        .faces()
        .filter(|&(k, _)| matches!(cut.face_surface(k), Ok(geom::Surface::Cylinder { .. })))
        .count();
    assert!(walls > 0, "the cut leaves a wall");

    let (kept, made) = assemblies(&cut, || {
        topo::validate_geometric_certificate(&cut, tol).unwrap()
    });
    assert_eq!(made, walls, "the composed door");
    let (_, made) = assemblies(&cut, || topo::contact_marks(&cut, tol).unwrap());
    assert_eq!(made, walls, "the one-pass door");
    let (_, made) = assemblies(&cut, || topo::geometric(&cut, tol).map(drop).unwrap());
    assert_eq!(made, walls, "check 6 alone");
    let (_, made) = assemblies(&whole, || topo::validate_geometric(&whole, tol).unwrap());
    assert_eq!(made, 0, "a body of closed forms");

    // A resolution this coarse is met by each face's first round, where
    // the sign was read too.
    let coarse = topo::test_support::resolution(1.0);
    // Raw door: tier 3 passes this body (above), and the measurement of it alone is the subject, against the one check 7 reads.
    let alone = topo::test_support::measure_unvalidated(&cut, tol, coarse).unwrap();
    let ends = |e: topo::VolumeEnclosure<f64>| {
        [e.volume_lo, e.volume_hi, e.surface_area].map(f64::to_bits)
    };
    assert_eq!(ends(kept.enclosure()), ends(alone.enclosure.enclosure()));
}
