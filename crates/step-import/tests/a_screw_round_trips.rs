//! **A section swept along a screw comes back from its STEP file**, at any
//! number of turns. STEP has no screw, so the file states its walls as
//! splines, and over a whole number of turns the ends of a crest's helix
//! stand one over the other: a reader of the crest's few points sees a
//! cylinder there, whose chart has one period where the crest has several.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec2};
use profile::{ConstructedProfile, SketchPlane, Start, start};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::{RevolveAxis, ScrewExtent, ScrewSection, screw_sweep};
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
pub(super) fn rod(pitch: f64, turns: f64) -> AtRestBody<f64> {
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
    screw_sweep(section, pitch, ScrewExtent::Turns(turns), tol)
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
    screw_sweep(section, pitch, ScrewExtent::Turns(turns), tol)
        .expect("the spring is swept")
        .body
}

/// The body's faces, edges and vertices, its volume and that volume's pad.
///
/// The volume is read at the suites' own resolution, and never finer than a
/// micrometre: a wall that came back is a spline, and reading one turn of a
/// rod to 1024 of the least ε takes over half an hour, where the import is
/// seconds and is what these rows ask about.
pub(super) fn read(body: &AtRestBody<f64>) -> ([usize; 3], f64, f64) {
    let tol = Tol::witness();
    let cells = [
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    ];
    let resolution = topo::test_support::resolution((1024.0 * tol.eps()).max(1e-6));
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

/// Whether the run's ε is one that the long screws are asked at; `what` is
/// said to be left out where it is not. An import checks that the body it
/// built is not inside out, which measures the area of each spline wall to a
/// width that goes by ε: at the least ε that takes seven times as long as at
/// 1e-9 (116 s for 16 s, one turn), and ten turns more than the nightly
/// allows a test. Nothing that is asked of a long screw goes by ε but the
/// bands, and a rod of one and of two turns and a spring of two are asked of
/// those at every ε.
fn long_ones(what: &str) -> bool {
    let eps = Tol::witness().eps();
    let asked = eps > 1e-10;
    if !asked {
        println!("{what}: not asked at ε {eps:e}, where its import takes too long");
    }
    asked
}

/// The rod that comes back has no screw, so its walls are meshed on their
/// fits' own chart: at a tenth of a millimetre in some ten times the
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
    assert!((12_000..=29_000).contains(&back), "{back}");
}

#[test]
fn a_rod_comes_back_at_whole_turns_and_beside_them() {
    let rods = [(1e-3, 2.0), (-1e-3, 3.0), (1e-3, 1.999), (-1e-3, 2.5)];
    let asked = if long_ones("the rods of 3, 1.999 and 2.5 turns") {
        rods.len()
    } else {
        1
    };
    for (pitch, turns) in rods.into_iter().take(asked) {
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
    if long_ones("the rod of twenty turns") {
        comes_back("a rod of twenty turns", &rod(1e-3, 20.0));
    }
}

#[test]
fn a_spring_of_eight_turns_comes_back() {
    if long_ones("the spring of eight turns") {
        comes_back("a spring of eight turns", &spring(-2e-3, 8.0));
    }
}

/// **A bolt comes back**: a thread, a shank of the crest's own radius on its
/// end and a head on that. The crest and the shank are one cylinder in the
/// file, and the root another; the flanks are splines.
///
/// At a tolerance of 1e-7 and looser no such shank joins
/// (`work/finethread/a-thread-is-seldom-cut-at-a-loose-tolerance.md`).
#[test]
fn a_bolt_comes_back() {
    let tol = Tol::witness();
    if tol.eps() >= 1e-7 {
        test_utils::vacuity::stood_down(
            "a bolt through STEP",
            "no nominal shank joins a thread at 1e-7 or looser, so there is no bolt to read",
        );
        return;
    }
    let (pitch, turns) = (1e-3, 1.3);
    let bar = |radius: f64, from: f64, high: f64| {
        // Square to the rod's axis, which is the world's x.
        let at = geom_core::Point3::new(from, 0.0, 0.0);
        let plane = SketchPlane::from_frame(geom_core::RigidMotion::axes_yz(at));
        let round = profile::circle(Point2::new(0.0, 0.0), radius, tol).unwrap();
        let round = ConstructedProfile::new(plane, vec![round.loop_])
            .validate(tol)
            .unwrap();
        let along = sweep::Extrusion::straight(high, sweep::ExtrudeSide::Along);
        sweep::extrude(&round, along, tol).unwrap().body
    };
    let join = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| match topo::union(a, b, tol) {
        Ok(topo::BooleanResult::Body(joined)) => joined.body,
        other => panic!("{other:?}"),
    };
    let len = pitch * turns;
    let plain = join(&bar(5e-3, len + 2e-3, 2e-3), &bar(3e-3, len, 2e-3));
    let bolt = join(&plain, &rod(pitch, turns));
    let text = step_export::step_string(&bolt, &step_export::StepOptions::default(), tol).unwrap();
    let count = |what: &str| text.matches(what).count();
    // The head's, the shank's with the crest, and the root's.
    assert_eq!(count("CYLINDRICAL_SURFACE"), 3);
    assert_eq!(count("B_SPLINE_SURFACE_WITH_KNOTS"), 2);
    comes_back("a bolt", &bolt);
}
