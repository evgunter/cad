//! **A screw made, seen and re-picked through the window**: a spring of a
//! profile, a rod of an open outline and a bar that twists, each from a
//! section and a click, and what the wrong lines and numbers are told.
//!
//! Module kind: **driver** — tests of the app driver.
#![allow(clippy::expect_used, clippy::panic)]

use eframe::egui;
use pncad::document::{
    DocEdit, Formula, LineMove, Node, ProfileProgram, RecipeNodeId, ScrewExtent, ScrewStance,
    SlotId, SweepMotion, ThreadName, ThreadSize, ThreadTable, VarDecl, VarName,
};
use pncad::geom_core::{Notation, Point2, Point3, Tol};
use pncad::profile::{Step, Target};

use super::Driver;
use crate::session::{DocSession, Selection, SessionOp};

/// The notation these screws are drawn and read in.
const MILLIMETRES: Notation = Notation {
    length: pncad::quantity::MM,
    ..Notation::DEFAULT
};

fn start(x: f64, y: f64) -> Step<f64> {
    Step::Start(Point2::new(x, y))
}

fn to(x: f64, y: f64) -> Step<f64> {
    Step::LineTo(Target::Point(Point2::new(x, y)))
}

fn loop_of(steps: &[Step<f64>]) -> pncad::document::LoopProgram<Formula> {
    crate::sketch::path_program(steps, MILLIMETRES, &|_, _| None).expect("lowers")
}

fn session(doc: pncad::document::Doc<ProfileProgram>) -> DocSession {
    let seam = Box::new(crate::evalseam::InlineEvaluator::new());
    let mut session = DocSession::new(doc, Tol::witness(), seam);
    session.set_notation(MILLIMETRES);
    session
}

/// The app on a document of `edits` and then `ops`, its last node selected and framed.
fn started_on(edits: Vec<DocEdit<ProfileProgram>>, ops: Vec<SessionOp>) -> Driver {
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let prefs = std::env::temp_dir().join(format!(
        "screws-{}-{}",
        std::process::id(),
        RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let tol = Tol::witness();
    let mut driver = Driver::start(prefs, tol).expect("starts");
    let mut doc = driver.session().doc().clone();
    for edit in edits {
        doc = doc.apply(&edit, tol).expect("applies").doc;
    }
    driver.app.session = session(doc);
    driver.resize(egui::vec2(1280.0, 800.0));
    for op in ops {
        driver.app.perform_batch(vec![op]);
        driver.settle().expect("settles");
    }
    click(&mut driver, "Zoom to fit");
    driver
}

/// The app on a closed wire, a millimetre square with its near side `x`
/// from the y axis.
fn wire(x: f64) -> Driver {
    let steps = [
        start(x, 0.0),
        to(x + 1e-3, 0.0),
        to(x + 1e-3, 1e-3),
        to(x, 1e-3),
        Step::LineTo(Target::Start),
    ];
    let loops = vec![loop_of(&steps).into()];
    started_on(Vec::new(), vec![SessionOp::AddProfile { loops }])
}

/// One climb of an M6 × 1 rod's outline, its last point `end`.
fn m6(end: [f64; 2]) -> SessionOp {
    let steps = [
        start(3e-3, 0.0),
        to(3e-3, 0.125e-3),
        to(2.459e-3, 0.4375e-3),
        to(2.459e-3, 0.6875e-3),
        to(end[0], end[1]),
    ];
    SessionOp::AddPath {
        chain: loop_of(&steps),
    }
}

fn click(driver: &mut Driver, label: &str) {
    driver
        .click(label, 0)
        .unwrap_or_else(|e| panic!("{label}: {e}\n{}", driver.dump()));
    driver.settle().expect("settles");
}

fn press(driver: &mut Driver, x: f64, y: f64) {
    let at = driver.at_point(Point3::new(x, y, 0.0)).expect("in view");
    driver
        .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
        .expect("clicked");
    driver.settle().expect("settles");
}

/// The line named by a pointer resting at `(x, y)` of the plane.
fn hovering(driver: &mut Driver, x: f64, y: f64) -> String {
    let at = driver.at_point(Point3::new(x, y, 0.0)).expect("in view");
    driver.rest_at(at);
    let said: Vec<String> = (driver.screen().iter())
        .filter(|run| run.visible().is_some())
        .map(|run| run.text.clone())
        .filter(|text| {
            let bare = text.strip_prefix("not ").unwrap_or(text);
            bare.starts_with("along ") || bare.starts_with("the x a") || bare.starts_with("the y a")
        })
        .collect();
    let [said] = said.as_slice() else {
        panic!("one line: {said:?}\n{}", driver.dump())
    };
    said.clone()
}

/// Whether a line on screen holds `text`.
fn says(driver: &Driver, text: &str) -> bool {
    (driver.screen().iter()).any(|run| run.visible().is_some() && run.text.contains(text))
}

fn type_in(driver: &mut Driver, text: &str) {
    driver.type_text(text).expect("typed");
    driver
        .key(egui::Key::Enter, egui::Modifiers::NONE)
        .expect("entered");
    driver.settle().expect("settles");
}

/// The one sweep, which is selected.
fn screw(driver: &Driver) -> RecipeNodeId {
    let doc = driver.session().doc();
    let made: Vec<_> = (doc.ids().into_iter())
        .filter(|&id| matches!(doc.node(id), Some(Node::Sweep { .. })))
        .collect();
    let [made] = made[..] else {
        panic!("one screw: {made:?}\n{}", driver.dump())
    };
    assert_eq!(*driver.session().selection(), Selection::Node(made));
    assert!(driver.app.tools.axis().is_none(), "the pick is over");
    made
}

/// How `slot` of the screw is written.
fn written(driver: &Driver, slot: SlotId) -> String {
    let doc = driver.session().doc();
    doc.unparse(&doc.slot_expansion(screw(driver), slot).expect("a slot"))
}

/// What its evaluation says: nothing, or its failure.
fn refused(driver: &Driver) -> Option<String> {
    let run = driver.session().evaluation().expect("a run");
    let node = screw(driver);
    match (run.value(node), run.node_error(node)) {
        (Some(_), _) => None,
        (None, error) => Some(error.expect("a failure").kind.to_string()),
    }
}

/// The box of what is drawn, metres.
fn extent(driver: &Driver) -> [[f64; 3]; 2] {
    let drawn = driver.scene().bounds().expect("something is drawn");
    let axes = [bvh::Axis::X, bvh::Axis::Y, bvh::Axis::Z];
    [
        axes.map(|axis| drawn.min(axis)),
        axes.map(|axis| drawn.max(axis)),
    ]
}

/// **A spring from a wire and one click**: the hover says what the click
/// gives, the body climbs clear of itself, the climb has the keyboard, and
/// a climb shorter than the wire is high is refused in the sweep's words.
/// A longer one builds again.
#[test]
fn a_wire_clicked_to_its_axis_is_a_spring() {
    let mut driver = wire(4.5e-3);
    click(&mut driver, "Screw…");
    assert!(
        says(
            &driver,
            "Screw: click the line Profile climbs about: the y axis of Profile"
        ),
        "{}",
        driver.dump()
    );
    let said = hovering(&mut driver, 0.0, 0.9e-3);
    assert_eq!(said, "the y axis of Profile: 3 turns, 2 mm a turn");
    press(&mut driver, 0.0, 0.9e-3);
    assert_eq!(refused(&driver), None, "{}", driver.dump());
    let [lo, hi] = extent(&driver);
    assert!((hi[0] - 5.5e-3).abs() < 1e-4 && (lo[0] + 5.5e-3).abs() < 1e-4);
    assert!((hi[1] - lo[1] - 6e-3).abs() < 1e-4, "{lo:?} {hi:?}");

    type_in(&mut driver, "0.9 mm");
    assert_eq!(written(&driver, SlotId::Climb), "0.9 mm");
    let why = refused(&driver).expect("its turns meet");
    assert!(why.contains("give a longer climb"), "{why}");
    assert!(says(&driver, "give a longer climb"), "{}", driver.dump());
    let node = screw(&driver);
    driver.app.perform_batch(vec![SessionOp::SetSlotExpression {
        node,
        slot: SlotId::Climb,
        text: "1.5 mm".to_owned(),
    }]);
    driver.settle().expect("settles");
    assert_eq!(refused(&driver), None);
}

/// **Each line that cannot be its axis says why, and a click on it makes
/// nothing**: a side of the wire, and an axis that the wire touches. With
/// none left, a new line clear of the wire makes the spring, and where it
/// stands is what is typed next.
#[test]
fn a_wire_on_its_axes_says_why_and_climbs_about_a_new_line() {
    let mut driver = wire(0.0);
    click(&mut driver, "Screw…");
    assert!(
        says(&driver, "Profile can climb about none of its lines"),
        "{}",
        driver.dump()
    );
    let side = "it is a side of Profile, which a screw keeps clear of its axis";
    let side = format!("not along step 1 of Profile: {side}");
    assert_eq!(hovering(&mut driver, 0.5e-3, 0.0), side);
    press(&mut driver, 0.5e-3, 0.0);
    assert!(
        says(&driver, &format!("Screw: {side}")),
        "{}",
        driver.dump()
    );
    let axis = "not the y axis of Profile: Profile touches or crosses it, and a screw climbs clear \
                of it";
    assert_eq!(hovering(&mut driver, 0.0, 1.14e-3), axis);
    press(&mut driver, 0.0, 1.14e-3);
    assert!(driver.app.tools.axis().is_some(), "nothing is made");

    click(&mut driver, "New axis line");
    assert_eq!(refused(&driver), None, "{}", driver.dump());
    let slide = SlotId::AxisLine(LineMove::SlideX);
    assert_eq!(written(&driver, slide), "-3 mm");
    type_in(&mut driver, "-5 mm");
    assert_eq!(written(&driver, slide), "-5 mm");
    assert_eq!(refused(&driver), None);
}

/// **A rod from an outline and one click**: its climb is the outline's rise
/// and is not asked, and its length has the keyboard.
#[test]
fn an_outline_clicked_to_its_axis_is_a_rod() {
    let mut driver = started_on(Vec::new(), vec![m6([3e-3, 1e-3])]);
    click(&mut driver, "Screw…");
    assert_eq!(
        hovering(&mut driver, 0.0, 0.9e-3),
        "the y axis of Path: 10 mm long, 1 mm a turn"
    );
    press(&mut driver, 0.0, 0.9e-3);
    assert_eq!(refused(&driver), None, "{}", driver.dump());
    assert_eq!(written(&driver, SlotId::Climb), "1 mm");
    type_in(&mut driver, "5 mm");
    assert_eq!(written(&driver, SlotId::ScrewLength), "5 mm");
    assert_eq!(refused(&driver), None);
    let [lo, hi] = extent(&driver);
    assert!(
        (hi[1] - 5e-3).abs() < 1e-5 && lo[1].abs() < 1e-5,
        "{lo:?} {hi:?}"
    );
    // Either hand is a rod, and the climb says which.
    click(&mut driver, "Flip");
    assert_eq!(written(&driver, SlotId::Climb), "-1 mm");
    assert_eq!(refused(&driver), None);
}

/// **An outline that is no one turn of a rod is told so by each axis**: it
/// starts on the one, and does not end straight up the other.
#[test]
fn an_outline_that_does_not_close_says_why_of_each_axis() {
    let mut driver = started_on(Vec::new(), vec![m6([2.9e-3, 1e-3])]);
    click(&mut driver, "Screw…");
    assert!(
        says(&driver, "Path can climb about neither of its axes"),
        "{}",
        driver.dump()
    );
    let ends = "Path ends nearer to it or further from it than it starts, so one turn would not \
                close onto the next";
    let on = "Path touches or crosses it, and a screw climbs clear of it";
    for (x, y, axis, why) in [(0.0, 0.9e-3, "y", ends), (2.7e-3, 0.0, "x", on)] {
        let said = hovering(&mut driver, x, y);
        assert_eq!(said, format!("not the {axis} axis of Path: {why}"));
    }
}

/// **The climb of a rod whose outline reads a thread's pitch reads it too**,
/// so the size changed from M6 to M8 carries both, and the rod builds.
#[test]
fn a_rods_climb_is_the_pitch_that_its_outline_reads() {
    let name = VarName::from_static;
    let row = |it: &str| ThreadSize::Row(ThreadName::new(it).expect("a name"));
    let declare = |it, def| DocEdit::DeclareVar {
        name: name(it),
        def,
    };
    let edits = vec![
        declare(
            "threads",
            VarDecl::Threads(ThreadTable::iso_metric_coarse()),
        ),
        declare("screw", VarDecl::size(name("threads"), row("M6"))),
    ];
    let mut driver = started_on(edits, vec![m6([3e-3, 1e-3])]);
    let Selection::Node(path) = *driver.session().selection() else {
        panic!("the path is selected")
    };
    let last = SlotId::Profile {
        loop_: 0,
        step: 4,
        arg: pncad::document::StepArg::TargetY,
    };
    driver.app.perform_batch(vec![SessionOp::SetSlotExpression {
        node: path,
        slot: last,
        text: "screw.pitch".to_owned(),
    }]);
    driver.settle().expect("settles");
    click(&mut driver, "Screw…");
    press(&mut driver, 0.0, 0.9e-3);
    assert_eq!(written(&driver, SlotId::Climb), "screw.pitch");
    assert_eq!(refused(&driver), None, "{}", driver.dump());
    assert!(says(&driver, "screw.pitch"), "{}", driver.dump());

    let doc = driver.session().doc();
    let var = doc.var_named("screw").expect("the size");
    let m8 = DocEdit::DefineVar {
        var: var.into(),
        def: VarDecl::size(name("threads"), row("M8")),
        fresh: Vec::new(),
    };
    let doc = doc.apply(&m8, Tol::witness()).expect("applies").doc;
    let node = screw(&driver);
    driver.app.session = session(doc);
    driver.settle().expect("settles");
    let run = driver.session().evaluation().expect("a run");
    assert!(run.value(node).is_some(), "the rod of an M8's pitch");
}

/// **A bar twists about its own middle**, from the axis pick's second
/// button, and its row says the axis and offers the other hand alone.
#[test]
fn a_profile_twisted_in_place_is_a_bar() {
    let mut driver = wire(4.5e-3);
    click(&mut driver, "Screw…");
    click(&mut driver, "Twist in place");
    assert_eq!(refused(&driver), None, "{}", driver.dump());
    assert_eq!(written(&driver, SlotId::AcrossX), "5 mm");
    assert_eq!(written(&driver, SlotId::AcrossY), "0.5 mm");
    let [lo, hi] = extent(&driver);
    assert!((hi[2] - lo[2] - 5e-3).abs() < 1e-5, "{lo:?} {hi:?}");
    assert!(
        says(&driver, "axis: square to Profile"),
        "{}",
        driver.dump()
    );
    assert!(!driver.shows("Re-pick…"), "{}", driver.dump());
    click(&mut driver, "Flip");
    assert_eq!(written(&driver, SlotId::Climb), "-5 mm");
}

/// **A screw's axis is said, picked again and seen, as a revolve's is**: a
/// moved one is re-picked as it stands in the profile, its climb and turns
/// stay, and it is drawn past the body's two ends while the screw or its
/// wire is selected.
#[test]
fn a_screws_axis_is_picked_again_and_drawn() {
    let mut driver = wire(4.5e-3);
    let wire = match *driver.session().selection() {
        Selection::Node(wire) => wire,
        ref other => panic!("the wire is selected: {other:?}"),
    };
    click(&mut driver, "Screw…");
    press(&mut driver, 0.0, 0.9e-3);
    let node = screw(&driver);
    let drawn = |driver: &Driver, selected| {
        let (doc, run) = driver.session().landed_pair().expect("landed");
        let display = driver.session().display_view();
        let axes = crate::sketch::turned_axes(doc, run, selected, &display, 1e-5, Tol::witness());
        let [axis] = axes.as_slice() else {
            panic!("one axis: {axes:?}")
        };
        axis.clone()
    };
    for selected in [node, wire] {
        let axis = drawn(&driver, selected);
        let [tail, head] = axis.ends;
        assert!(
            tail.y < 0.0 && head.y > 6e-3 && axis.right_handed,
            "{axis:?}"
        );
        assert!(tail.x.abs() + head.x.abs() < 1e-12, "{axis:?}");
    }
    let slide = SlotId::AxisLine(LineMove::SlideX);
    driver.app.perform_batch(vec![SessionOp::SetSlotExpression {
        node,
        slot: slide,
        text: "0.5 mm".to_owned(),
    }]);
    driver.settle().expect("settles");
    assert!(
        says(&driver, "axis: the y axis of Profile, moved"),
        "{}",
        driver.dump()
    );
    click(&mut driver, "Flip");
    assert!(!drawn(&driver, node).right_handed);
    click(&mut driver, "Re-pick…");
    press(&mut driver, 0.0, 0.9e-3);
    assert_eq!(
        crate::axispick::axis_said(driver.session().doc(), screw(&driver)).as_deref(),
        Some("the y axis of Profile")
    );
    assert_eq!(written(&driver, SlotId::Climb), "-2 mm");
    let Some(Node::Sweep {
        motion:
            SweepMotion::Screw {
                stance: ScrewStance::Beside { .. },
                extent: ScrewExtent::Turns(_),
                ..
            },
        ..
    }) = driver.session().doc().node(node)
    else {
        panic!("the same spring")
    };
    assert_eq!(refused(&driver), None);
}

#[path = "screws_probes.rs"]
mod probes;
