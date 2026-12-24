//! **The axis of a revolve, picked in the running app**
//! ([`crate::axispick`]): Revolve pressed, a line of the profile clicked,
//! and what each line says before it is.
#![allow(clippy::expect_used, clippy::panic)]

use eframe::egui;
use pncad::document::{Node, RecipeNodeId, SlotId};
use pncad::geom_core::{Notation, Point2, Point3, Tol};
use pncad::profile::{ArcData, Step, Target};

use super::Driver;
use crate::session::{Selection, SessionOp};

fn at(x: f64, y: f64) -> Step<f64> {
    Step::At(Point2::new(x, y))
}

fn to(x: f64, y: f64) -> Step<f64> {
    Step::LineTo(Target::Point(Point2::new(x, y)))
}

/// A half disc of radius 10 mm about `(x, 0)`, its straight side along
/// the profile's x axis.
fn half_disc(x: f64) -> Vec<Step<f64>> {
    let r = 0.01;
    vec![
        at(x - r, 0.0),
        to(x + r, 0.0),
        Step::ArcTo(ArcData::Via {
            q: Point2::new(x, r),
            target: Target::Start,
        }),
    ]
}

/// The app at the size a laptop has it, on a document holding one profile
/// of `steps`, selected and framed.
fn started(steps: &[Step<f64>]) -> Driver {
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let prefs = std::env::temp_dir().join(format!(
        "axis-pick-{}-{}",
        std::process::id(),
        RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let mut driver = Driver::start(prefs, Tol::witness()).expect("starts");
    driver.resize(egui::vec2(1280.0, 800.0));
    let program =
        crate::sketch::path_program(steps, Notation::CANONICAL, &|_, _| None).expect("lowers");
    driver.app.perform_batch(vec![SessionOp::AddProfile {
        loops: vec![program],
    }]);
    driver.settle().expect("settles");
    driver.click("Zoom to fit", 0).expect("framed");
    driver.settle().expect("settles");
    driver
}

/// Where `(x, y)` of the profile's plane is on screen.
fn on_screen(driver: &Driver, x: f64, y: f64) -> egui::Pos2 {
    driver.at_point(Point3::new(x, y, 0.0)).expect("in view")
}

fn press(driver: &mut Driver, x: f64, y: f64) {
    let at = on_screen(driver, x, y);
    driver
        .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
        .expect("clicked");
    driver.settle().expect("settles");
}

/// The tooltip of a pointer resting at `(x, y)` of the plane, read as
/// whatever is on screen then and was not before.
fn hovering(driver: &mut Driver, x: f64, y: f64) -> Vec<String> {
    let runs = |driver: &Driver| -> Vec<String> {
        (driver.screen().iter())
            .filter(|run| run.visible().is_some())
            .map(|run| run.text.clone())
            .collect()
    };
    driver.move_to(egui::pos2(640.0, 1.0));
    driver.settle().expect("settles");
    let before = runs(driver);
    driver.rest_at(on_screen(driver, x, y));
    let mut said = runs(driver);
    said.retain(|run| !before.contains(run));
    said
}

fn revolves(driver: &Driver) -> Vec<RecipeNodeId> {
    let doc = driver.app.session.doc();
    (doc.ids().into_iter())
        .filter(|&id| matches!(doc.node(id), Some(Node::Revolve { .. })))
        .collect()
}

/// The box of what is on screen, metres.
fn extent(driver: &Driver) -> [[f64; 3]; 2] {
    let drawn = driver.scene().bounds().expect("something is drawn");
    let axes = [bvh::Axis::X, bvh::Axis::Y, bvh::Axis::Z];
    [
        axes.map(|axis| drawn.min(axis)),
        axes.map(|axis| drawn.max(axis)),
    ]
}

/// **The walk**: a half disc, Revolve, a click on its straight side, and
/// there is a sphere. Nothing is typed, and one undo takes it back.
///
/// *Red if* Revolve makes a node before the click, the click takes any
/// line but the one under it, or the turn is not whole.
#[test]
fn a_half_disc_revolved_about_its_straight_side_is_a_sphere() {
    // Off the origin along x, so neither axis is the side by accident of
    // the y axis running through it.
    let mut driver = started(&half_disc(0.02));
    driver.click("Revolve…", 0).expect("Revolve is offered");
    driver.settle().expect("settles");
    assert!(revolves(&driver).is_empty(), "the button writes nothing");

    press(&mut driver, 0.02, 0.0);
    let made = revolves(&driver);
    let &[ball] = made.as_slice() else {
        panic!("one revolve: {made:?}\n{}", driver.dump());
    };
    assert_eq!(*driver.session().selection(), Selection::Node(ball));
    assert!(driver.app.tools.axis().is_none(), "the pick is over");
    let r = 0.01;
    let want = [[0.02 - r, -r, -r], [0.02 + r, r, r]];
    for (got, want) in extent(&driver).iter().flatten().zip(want.iter().flatten()) {
        // Chords of the tessellation fall inside the ball.
        assert!((got - want).abs() < 0.03 * r, "{:?}", extent(&driver));
    }

    driver
        .key(egui::Key::Z, egui::Modifiers::COMMAND)
        .expect("undone");
    driver.settle().expect("settles");
    assert!(revolves(&driver).is_empty(), "one undo takes it back");
}

/// A history of `n` states, and no axis tool open.
fn at_rest(driver: &Driver, n: usize) {
    assert!(driver.app.tools.axis().is_none(), "{}", driver.dump());
    assert_eq!(driver.session().history().len(), n, "{}", driver.dump());
}

fn click(driver: &mut Driver, label: &str) {
    driver.click(label, 0).expect("offered");
    driver.settle().expect("settles");
}

/// **A line that cannot be turned about says why before it is pressed**,
/// a line that can says which it is, and a press on the first makes
/// nothing and says the same.
///
/// *Red if* the y axis of a half disc about the origin is offered, an arc
/// is, or either is silent.
#[test]
fn each_line_says_what_a_click_on_it_would_do() {
    let mut driver = started(&half_disc(0.0));
    let steps = driver.session().history().len();
    click(&mut driver, "Revolve…");
    let r = 0.01;
    let across = "not the y axis of Profile: Profile is on both sides of it";
    let bent =
        "not along step 2 of Profile: it is an arc, and a revolve turns about a straight line";
    for (at, said) in [
        ([0.5 * r, 0.0], "along step 1 of Profile"),
        // Past the side's end, where only the axis along it is.
        ([1.1 * r, 0.0], "the x axis of Profile"),
        ([0.0, 0.5 * r], across),
        ([-r * 0.6, r * 0.8], bent),
    ] {
        assert_eq!(hovering(&mut driver, at[0], at[1]), [said], "{at:?}");
    }
    for ([x, y], said) in [([0.0, 0.5 * r], across), ([-r * 0.6, r * 0.8], bent)] {
        press(&mut driver, x, y);
        assert!(
            driver.shows(&format!("Revolve: {said}")),
            "{}",
            driver.dump()
        );
        assert!(driver.app.tools.axis().is_some(), "still asking");
    }
    assert_eq!(driver.session().history().len(), steps, "nothing written");
}

/// **Escape and Cancel leave nothing behind.**
///
/// *Red if* Escape is not the tool's, or opening it wrote something.
#[test]
fn leaving_the_pick_leaves_the_document_as_it_was() {
    let mut driver = started(&half_disc(0.02));
    let steps = driver.session().history().len();
    click(&mut driver, "Revolve…");
    assert!(driver.app.tools.axis().is_some(), "the premise: it is open");
    driver
        .key(egui::Key::Escape, egui::Modifiers::NONE)
        .expect("pressed");
    driver.settle().expect("settles");
    at_rest(&driver, steps);
    click(&mut driver, "Revolve…");
    click(&mut driver, "Cancel");
    at_rest(&driver, steps);
}

/// **A profile with no line to turn about says so, and the way on**: a
/// circle about the origin has only arcs, and is on both sides of each
/// axis.
///
/// *Red if* the panel asks for a click no line can answer.
#[test]
fn a_circle_about_the_origin_says_how_to_give_it_a_line() {
    let mut driver = started(&half_disc(0.0));
    let circle = pncad::document::LoopProgram::circle(0.0, 0.0, 0.01).expect("a finite circle");
    driver.app.perform_batch(vec![SessionOp::AddProfile {
        loops: vec![circle],
    }]);
    driver.settle().expect("settles");
    click(&mut driver, "Revolve…");
    assert!(
        driver.screen().iter().any(|run| run
            .text
            .contains("can turn about none of its lines: draw it to one side of its x or y axis")),
        "{}",
        driver.dump()
    );
}

/// The angle of `revolve` as written, and as it evaluates.
fn angle(driver: &Driver, revolve: RecipeNodeId) -> (String, f64) {
    let doc = driver.session().doc();
    let written = (doc.slot_expansion(revolve, SlotId::RevolveAngle)).expect("a slot");
    let value = crate::sketch::revolve_angle(doc, revolve).expect("a value");
    (doc.unparse(&written), value)
}

/// **A revolve's axis is a row: said, picked again, and flipped**, each
/// change one undo step.
///
/// *Red if* a re-pick makes a second revolve or moves the angle, one of
/// the line it reads already writes a step, or Flip twice is not where it
/// began.
#[test]
fn a_revolves_axis_is_picked_again_and_flipped_from_its_row() {
    let mut driver = started(&half_disc(0.02));
    click(&mut driver, "Revolve…");
    press(&mut driver, 0.02, 0.0);
    let ball = revolves(&driver)[0];
    assert!(
        driver.shows("axis: along step 1 of Profile"),
        "{}",
        driver.dump()
    );

    let whole = angle(&driver, ball);
    click(&mut driver, "Flip");
    let turned = angle(&driver, ball);
    assert!(
        (turned.1 + whole.1).abs() < 1e-12,
        "{whole:?} to {turned:?}"
    );
    assert!(!turned.0.contains('('), "written as typed: {turned:?}");
    click(&mut driver, "Flip");
    assert_eq!(angle(&driver, ball), whole, "and back");

    let steps = driver.session().history().len();
    click(&mut driver, "Re-pick…");
    // The profile's lines are not behind the body they made.
    press(&mut driver, 0.02, 0.0);
    at_rest(&driver, steps);
    click(&mut driver, "Re-pick…");
    press(&mut driver, 0.0, 0.005);
    at_rest(&driver, steps + 1);
    assert_eq!(revolves(&driver), [ball], "the same revolve");
    assert!(
        driver.shows("axis: the y axis of Profile"),
        "{}",
        driver.dump()
    );
    assert_eq!(angle(&driver, ball), whole, "its angle is kept");
    // A ring now, as wide as the half disc's far side reaches.
    let reach = extent(&driver)[1][0];
    assert!((reach - 0.03).abs() < 1e-3, "{reach}");

    // Moved, it is said to be, and Flip and the pick are there still.
    driver.app.perform_batch(vec![SessionOp::SetSlotExpression {
        node: ball,
        slot: SlotId::AxisLine(pncad::document::LineMove::SlideX),
        text: "1 mm".to_owned(),
    }]);
    driver.settle().expect("settles");
    assert!(
        driver.shows("axis: the y axis of Profile, moved"),
        "{}",
        driver.dump()
    );
}
