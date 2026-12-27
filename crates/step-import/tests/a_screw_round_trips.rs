//! **A section swept along a screw comes back from its STEP file**, at any
//! number of turns. STEP has no screw, so the file states its walls as
//! splines, and over a whole number of turns the ends of a crest's helix
//! stand one over the other: a reader of the crest's few points sees a
//! cylinder there, whose chart has one period where the crest has several.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec2};
use profile::{ConstructedProfile, SketchPlane, Start, start};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::{RevolveAxis, ScrewSection, screw_sweep};
use topo::AtRestBody;

/// The axis of every screw here, the sketch's second.
fn axis() -> RevolveAxis<f64> {
    RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    }
}

/// An M6 rod: a crest an eighth of the pitch wide, a root a quarter, and
/// the two flanks between them.
fn rod(pitch: f64, turns: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let (crest, root) = (3e-3, 3e-3 - 0.541e-3);
    let p = |radius: f64, along: f64| Point2::new(radius, along * pitch.abs());
    let outline = start(p(crest, 0.0))
        .line_to(p(crest, 0.125), tol)
        .and_then(|o| o.line_to(p(root, 0.4375), tol))
        .and_then(|o| o.line_to(p(root, 0.6875), tol))
        .and_then(|o| o.line_to(p(crest, 1.0), tol))
        .unwrap()
        .end(tol)
        .unwrap()
        .chain;
    let section = ScrewSection::Around {
        outline: &outline,
        plane: SketchPlane::zx(),
        axis: axis(),
    };
    screw_sweep(section, pitch, turns, tol)
        .expect("the rod is swept")
        .body
}

/// A spring of square wire, 1 mm across and 5 mm from its axis.
fn spring(pitch: f64, turns: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let p = |x: f64, y: f64| Point2::new(5e-3 + 0.5e-3 * x, 0.5e-3 * y);
    let square = start(p(-1.0, -1.0))
        .line_to(p(1.0, -1.0), tol)
        .and_then(|o| o.line_to(p(1.0, 1.0), tol))
        .and_then(|o| o.line_to(p(-1.0, 1.0), tol))
        .and_then(|o| o.line_to(Start, tol))
        .unwrap();
    let profile = ConstructedProfile::new(SketchPlane::zx(), vec![square.into()])
        .validate(tol)
        .unwrap();
    let section = ScrewSection::Beside {
        profile: &profile,
        axis: axis(),
    };
    screw_sweep(section, pitch, turns, tol)
        .expect("the spring is swept")
        .body
}

/// The body's faces, edges and vertices, its volume and that volume's pad.
fn read(body: &AtRestBody<f64>) -> ([usize; 3], f64, f64) {
    let tol = Tol::witness();
    let cells = [
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    ];
    let resolution = topo::test_support::pinned_resolution(tol);
    let enclosure = topo::mass_properties(body, tol, resolution)
        .unwrap()
        .enclosure;
    (cells, enclosure.volume, enclosure.volume_pad)
}

/// `body` out to a file and back: its cells the ones that went out, and its
/// volume theirs within the two pads.
fn comes_back(what: &str, body: &AtRestBody<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let (cells, volume, pad) = read(body);
    let text = step_export::step_string(body, &step_export::StepOptions::default(), tol)
        .unwrap_or_else(|e| panic!("{what} exports: {e}"));
    let StepImport::Solid { body, .. } = import_step(&text, &ImportOptions::default(), tol)
        .unwrap_or_else(|e| panic!("{what} imports: {}", e.render()))
    else {
        panic!("{what} is one solid")
    };
    let (back, measured, back_pad) = read(&body);
    assert_eq!(back, cells, "{what}'s cells");
    assert!(
        (measured - volume).abs() <= pad + back_pad,
        "{what}: {measured} ± {back_pad} is {volume} ± {pad}"
    );
    body
}

/// The rod that comes back has no screw, so its walls are meshed on their
/// fits' own chart: at a tenth of a millimetre in some fifteen times the
/// triangles that the rod sent out takes
/// (`crates/mesh/README.md`, "The sizing rule").
#[test]
fn a_rod_of_one_turn_comes_back() {
    let sent = rod(1e-3, 1.0);
    let back = comes_back("a rod of one turn", &sent);
    let count = |body: &AtRestBody<f64>| -> usize {
        let mesh = mesh::tessellate(body, 1e-4, Tol::witness()).unwrap();
        mesh.patches.iter().map(|p| p.triangles.len()).sum()
    };
    let (sent, back) = (count(&sent), count(&back));
    assert!(sent <= 2_700, "{sent}");
    assert!((20_000..=30_000).contains(&back), "{back}");
}

#[test]
fn a_rod_comes_back_at_whole_turns_and_beside_them() {
    for (pitch, turns) in [(1e-3, 2.0), (-1e-3, 3.0), (1e-3, 1.999), (-1e-3, 2.5)] {
        comes_back(
            &format!("a rod of {turns} turns, {pitch} m each"),
            &rod(pitch, turns),
        );
    }
}

#[test]
fn a_spring_of_two_turns_comes_back() {
    comes_back("a left-handed spring of two turns", &spring(-2e-3, 2.0));
}

#[test]
fn a_rod_of_twenty_turns_comes_back() {
    comes_back("a rod of twenty turns", &rod(1e-3, 20.0));
}

#[test]
fn a_spring_of_twenty_turns_comes_back() {
    comes_back("a spring of twenty turns", &spring(-2e-3, 20.0));
}
