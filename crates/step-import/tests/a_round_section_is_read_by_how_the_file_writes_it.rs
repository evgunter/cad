//! **An extruded circle imports on a circular wall, however the file writes
//! it, and an extruded ellipse on an elliptic one, however nearly round**;
//! and a thin leaning wall meshes at a target fine enough for its sharpest
//! end.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::{Extrusion, extrude};
use topo::AtRestBody;

fn import(text: &str) -> AtRestBody<f64> {
    match import_step(text, &ImportOptions::default(), Tol::witness()).unwrap() {
        StepImport::Solid { body, .. } => body,
        StepImport::Wireframe { .. } => panic!("the file states a solid"),
    }
}

/// `(circular, elliptic)` faces.
fn round_faces(body: &AtRestBody<f64>) -> (usize, usize) {
    let count = |want| {
        body.faces()
            .filter(|(f, _)| body.face_surface(*f).unwrap().kind() == want)
            .count()
    };
    (
        count(geom::SurfaceKind::Cylinder),
        count(geom::SurfaceKind::EllipticCylinder),
    )
}

/// `text` with every ellipse of equal semi-axes written as the circle it is.
fn as_circles(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        match line.strip_suffix(", 1.0, 1.0);") {
            Some(head) if head.contains("= ELLIPSE(") => {
                out += &format!("{}, 1.0);", head.replace("= ELLIPSE(", "= CIRCLE("));
            }
            _ => out += line,
        }
        out.push('\n');
    }
    assert_ne!(out, text, "the file states a round ellipse");
    out
}

/// **A circle's wall is circular, written as a circle or as an ellipse of
/// equal semi-axes, and a nearly round ellipse's is elliptic**, in one file
/// stated three ways.
///
/// Mutants: the general form for every extruded conic, or for every
/// extruded ellipse, which leaves a file's plain round bore on a wall that
/// no Boolean cuts.
#[test]
fn an_extruded_circle_imports_circular_and_a_nearly_round_ellipse_elliptic() {
    let nearly = format!(", {:?}, 1.0);", 1.0 + 0.1 * Tol::witness().eps());
    for (what, text) in [
        (
            "bore",
            include_str!("fixtures/elliptic-wall/bore_round.stp"),
        ),
        (
            "slot",
            include_str!("fixtures/elliptic-wall/slot_round.stp"),
        ),
    ] {
        let (round, none) = round_faces(&import(&as_circles(text)));
        assert_eq!(none, 0, "{what}: a circle's walls");
        assert!(round > 0, "{what}: a circle's walls");
        assert_eq!(
            round_faces(&import(text)),
            (round, 0),
            "{what}: a round ellipse's"
        );
        assert_eq!(
            round_faces(&import(&text.replace(", 1.0, 1.0);", &nearly))),
            (0, round),
            "{what}: a nearly round ellipse's"
        );
    }
}

/// **A slot whose round ends a file writes as ellipses is cut**, to its
/// closed form: its walls are the circular cylinders it states.
#[test]
fn a_slot_with_round_ends_written_as_ellipses_is_cut_by_a_slab() {
    let tol = Tol::witness();
    let volume = |body: &AtRestBody<f64>| {
        let at = topo::test_support::pinned_resolution(tol);
        let read = topo::mass_properties(body, tol, at).expect("a measured slot");
        read.enclosure.volume
    };
    let slot = import(include_str!("fixtures/elliptic-wall/slot_round.stp"));
    let slab = topo::test_support::brick::<f64>((-9.0, 9.0), (-9.0, 9.0), (0.5, 2.0), tol);
    let slab = topo::test_support::finished("the slab", slab, tol);
    let topo::BooleanResult::Body(cut) = topo::subtract(&slot, &slab, tol).expect("the cut") else {
        panic!("half the slot is left")
    };
    let (half, whole) = (volume(&cut.body), volume(&slot));
    assert!((half - 0.5 * whole).abs() < 1e-12, "{half} of {whole}");
}

/// **A wall a hundred times wider than it is thick meshes once the target is
/// near its sharpest radius of curvature**, `b²/a`: 4.3e-5 here. A coarser
/// target refuses it as a folded triangle
/// (`work/tesslane/a-thin-elliptic-wall-refuses-to-mesh-with-a-folded-triangle.md`).
#[test]
fn a_thin_leaning_wall_meshes_at_a_target_near_its_sharpest_end() {
    let tol = Tol::witness();
    let obround = [
        (-1.0, -0.5, 0.0),
        (1.0, -0.5, 1.0),
        (1.0, 0.5, 0.0),
        (-1.0, 0.5, 1.0),
    ];
    let outline = bulge_loop(obround.map(|(x, y, b)| (Point2::new(x, y), b)).to_vec());
    let profile = Profile::new(SketchPlane::xy(), vec![outline])
        .validate(tol)
        .unwrap();
    let built = extrude(&profile, Extrusion::Vector(Vec3::new(10.0, 4.0, 0.1)), tol).unwrap();
    let mesh = mesh::tessellate(&built.body, 1e-4, tol).expect("it meshes at 1e-4");
    mesh::validate::check_mesh(&mesh).expect("the mesh is closed");
}
