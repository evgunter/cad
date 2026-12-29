//! **An edge of an imported solid lying in a face of the same solid is
//! parted by the next Boolean, though no record names the pair.** A
//! prism spans a notch in a block, joined to the notch's two end walls,
//! its lower edge along the notch's floor. The union that builds the
//! body records that edge in the floor. A STEP file states no record, and
//! the at-rest gate does not refuse the touch where the edge's ends lie
//! on the floor's own boundary
//! (`work/embedgate/the-at-rest-gate-certifies-embedding.md`), so the
//! imported body arrives with none. Cut out of a larger block, both the
//! prism's walls go into the floor's material, and the edge is two. The
//! parting decides the line itself then and its two edges cite that row
//! (`topo::DecisionSite::LineOnFace`), so the cut holds the record that the
//! imported body lacks.
//!
//! The volume does not tell the two results apart, and neither does
//! tier 3: the counts do.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol};
use profile::SketchPlane;
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support::{brick, finished, prism_on};
use topo::{AtRestBody, BooleanBody, BooleanError, BooleanResult, DecisionSite};

fn tol() -> Tol {
    Tol::witness()
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn result(what: &str, r: Result<BooleanResult<f64>, BooleanError>) -> BooleanBody<f64> {
    match r {
        Ok(BooleanResult::Body(r)) => r,
        other => panic!("{what}: {:?}, not a body", other.map(drop)),
    }
}

fn built(what: &str, r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    result(what, r).body
}

/// The body's faces, edges and vertices.
fn cells(body: &AtRestBody<f64>) -> (usize, usize, usize) {
    (
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    )
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap()
        .enclosure
        .volume
}

/// *Breaks if* the parting reads an edge in a face only where a record
/// names the pair: the imported body's cut then has 20 faces, 47 edges
/// and 30 vertices, at the same volume. Or if the edge is parted and its two
/// edges hold no record, which tier 3′ refuses, as it does the next operation
/// across them.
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
    let want = 125.0 - 16.0 - 0.12;
    // Across the parted line, through the material on each side of it.
    let next = block((1.3, 1.6), (1.4, 1.6), (0.8, 1.2));
    let mut then = Vec::new();
    for (what, tool, own_rows) in [("as built", &native, 0), ("imported", &imported, 1)] {
        let cut = result(what, topo::subtract(&around, tool, tol()));
        assert_eq!(
            cells(&cut.body),
            (21, 48, 32),
            "{what}: the prism's edge is two, and the floor two faces"
        );
        let got = volume(&cut.body);
        assert!(
            (got - want).abs() < 1e-9 * want,
            "{what}: volume {got}, closed form {want}"
        );
        assert_eq!(
            topo::validate_pseudomanifold(&cut.body, cut.contacts(), tol()),
            Ok(()),
            "{what}: its own records"
        );
        let own = cut.coincidences.iter();
        assert_eq!(
            own.filter(|row| row.site == DecisionSite::LineOnFace)
                .count(),
            own_rows,
            "{what}: the parting's own row of the line, where no record is"
        );
        let less = built(what, topo::subtract(&cut.body, &next, tol()));
        let more = built(what, topo::union(&cut.body, &next, tol()));
        then.push([less, more].map(|body| (cells(&body), volume(&body))));
    }
    for (native, imported) in then[0].iter().zip(&then[1]) {
        assert_eq!(native.0, imported.0, "the next operation's cells");
        assert!((native.1 - imported.1).abs() < 1e-9 * want, "{then:?}");
    }
}
