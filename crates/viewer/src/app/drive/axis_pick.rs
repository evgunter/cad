//! **The axis of a revolve, picked in the running app**
//! ([`crate::axispick`]): Revolve pressed, a line of the profile clicked,
//! and what each line says before it is.
#![allow(clippy::expect_used, clippy::panic)]

use eframe::egui;
use pncad::document::{Node, RecipeNodeId};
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
    let rect = driver.viewport().expect("a viewport");
    let viewport = crate::input::ViewportSize {
        width_px: f64::from(rect.width()),
        height_px: f64::from(rect.height()),
    };
    let aspect = viewport.aspect().expect("an aspect");
    let ndc = (driver.app.camera.project(Point3::new(x, y, 0.0), aspect))
        .expect("projects")
        .expect("in view");
    let pixel = viewport.cursor_of([ndc[0], ndc[1]]).expect("in view");
    #[allow(clippy::cast_possible_truncation)]
    let at = egui::vec2(pixel[0] as f32, pixel[1] as f32);
    rect.min + at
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
