//! **An edge of an imported solid lying in a face of the same solid is
//! parted by the next Boolean, though no record names the pair.** A
//! prism spans a notch in a block, joined to the notch's two end walls,
//! its lower edge along the notch's floor. The union that builds the
//! body records that edge in the floor. A STEP file states no record, and
//! the at-rest gate does not refuse the touch where the edge's ends lie
//! on the floor's own boundary
//! (`work/embedgate/the-at-rest-gate-certifies-embedding.md`), so the
//! imported body arrives with none. Cut out of a larger block, both the
//! prism's walls go into the floor's material, and the edge is two.
//!
//! The volume does not tell the two results apart, and neither does
//! tier 3: the counts do.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol};
use profile::SketchPlane;
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support::{brick, finished, prism_on};
use topo::{AtRestBody, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn built(what: &str, r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("{what}: {:?}, not a body", other.map(drop)),
    }
}

/// *Breaks if* the parting reads an edge in a face only where a record
/// names the pair: the imported body's cut then has 20 faces, 47 edges
/// and 30 vertices, at the same volume.
#[test]
fn an_imported_solid_resting_on_itself_is_parted_as_the_one_that_was_built() {
    let notched = built(
        "the notched block",
        topo::subtract(
            &block((0.0, 3.0), (0.0, 3.0), (0.0, 2.0)),
            &block((1.0, 2.0), (0.5, 2.5), (1.0, 3.0)),
            tol(),
        ),
    );
    let across = SketchPlane::from_frame(RigidMotion::axes_yz(Point3::new(0.9, 0.0, 0.0)));
    let corners = [(1.5, 1.0), (1.8, 1.4), (1.2, 1.4)];
    let prism = finished(
        "the prism",
        prism_on(
            across,
            corners.map(|(y, z)| (Point2::new(y, z), 0.0)).to_vec(),
            1.2,
            tol(),
        ),
        tol(),
    );
    let native = built("the prism across", topo::union(&notched, &prism, tol()));
    assert_eq!(
        native.records().edge_face().count(),
        1,
        "the union records the prism's edge in the floor"
    );
    let text =
        step_export::step_string(&native, &step_export::StepOptions::default(), tol()).unwrap();
    let imported = match import_step(&text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, .. }) => body,
        other => panic!("{:?}, not a solid", other.map(drop)),
    };
    assert!(
        imported.records().rows().is_empty(),
        "the premise: the imported body arrives with no record of the touch"
    );
    let around = block((-1.0, 4.0), (-1.0, 4.0), (-1.0, 4.0));
    let volume = 125.0 - 16.0 - 0.12;
    for (what, tool) in [("as built", &native), ("imported", &imported)] {
        let cut = built(what, topo::subtract(&around, tool, tol()));
        assert_eq!(
            (
                cut.faces().count(),
                cut.edges().count(),
                cut.vertices().count()
            ),
            (21, 48, 32),
            "{what}: the prism's edge is two, and the floor two faces"
        );
        let got = topo::mass_properties(&cut, tol(), topo::test_support::pinned_resolution(tol()))
            .unwrap()
            .enclosure
            .volume;
        assert!(
            (got - volume).abs() < 1e-9 * volume,
            "{what}: volume {got}, closed form {volume}"
        );
    }
}
