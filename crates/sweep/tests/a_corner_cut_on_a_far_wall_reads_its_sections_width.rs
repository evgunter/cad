//! **A corner cut on a far wall reads its section at the section's own
//! width.** A plate with one side an arc of radius 10 km, its centre
//! 10 km outside the session box, split by a plane `12ε` inside the
//! corner where the arc wall, a flat wall and the top meet. The section
//! is a triangle about `30ε` across with one side an arc of an ellipse
//! whose centre is as far off as the wall's. It is measured at its own area:
//! a reading of the arc's segment about its far centre is off by four
//! orders here.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use topo::splitting::{SplitError, SplitPart, split};

const FAR: f64 = 1.0e4;

#[test]
fn a_corners_section_is_measured_at_its_own_area() {
    let tol = Tol::witness();
    let eps = tol.eps();
    if eps < 1.0e-9 {
        test_utils::vacuity::stood_down(
            "ε below 1e-9",
            "the plate's far arcs do not certify there (`geom_brep::CertifyRead::MappedSource`)",
        );
        return;
    }
    let bulge = ((5.0 / FAR).asin() / 2.0).tan();
    let plate = topo::finish(
        topo::Built::of(sweep::test_support::prism(
            vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(10.0, 0.0), 0.0),
                (Point2::new(10.0, 1.0), bulge),
                (Point2::new(0.0, 1.0), 0.0),
            ],
            1.0,
            tol,
        )),
        tol,
    )
    .expect("the plate");
    let corner = Point3::new(10.0, 1.0, 1.0);
    // The corner's three edges, leaving it: down the wall, along the
    // top of the flat wall, and along the arc.
    let rise = (FAR * FAR - 25.0).sqrt();
    let edges = [
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(-rise / FAR, 5.0 / FAR, 0.0),
    ];
    for (normal, read) in [
        (Vec3::new(1.0, 1.0, 1.0), false),
        (Vec3::new(0.05, 1.0, 1.0), eps < 1.0e-8),
    ] {
        let n = normal / normal.norm();
        let d = 12.0 * eps;
        let [a, b, c] = edges.map(|e| corner + e * (-d / n.dot(e)));
        let twice_area = (b - a).cross(c - a).norm();
        let width = twice_area / ((b - a).norm() + (c - b).norm() + (a - c).norm());
        assert!(
            width > 2.0 * eps && width < 20.0 * eps,
            "normal {normal:?}: the cut's triangle is {width:e} wide, not what this row is \
             sized to"
        );
        let plane = topo::test_support::split_plane(corner - n * d, n, tol);
        let what = format!("normal {normal:?}, a section {width:e} wide");
        let section = topo::plane_section(&plate, &plane, tol).expect(&what);
        let [region] = &section.regions[..] else {
            panic!("{what}: {} regions", section.regions.len())
        };
        let off = region.area() / (0.5 * twice_area) - 1.0;
        assert!(off.abs() < 1.0e-4, "{what}: its area is off by {off:e}");
        // The corner's volume is a cube of a few ε, and a curved face's
        // quadrature reads the sign of the flatter corner's alone, at the
        // finer ε.
        match split(&plate, &plane, tol) {
            Ok(cut) => {
                assert!(read, "{what}: the corner's volume was read");
                assert!(
                    matches!(
                        (&cut.above, &cut.below),
                        (SplitPart::Body(_), SplitPart::Body(_))
                    ),
                    "{what}: a side is empty"
                );
            }
            Err(SplitError::Finish(topo::splitting::SplitFinishError::ResultNotAtRest {
                findings,
                ..
            })) => assert!(
                !read
                    && matches!(
                        findings.as_slice(),
                        [topo::ValidationError::VolumeSignUnresolved { .. }]
                    ),
                "{what}: {findings:?}"
            ),
            Err(e) => panic!("{what}: {e}"),
        }
    }
}
