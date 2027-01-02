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
        "the y axis of Path: 10 mm long, 1 mm a turn, a number that will not follow the outline; an \
         outline that meets itself or its next turn fails once it is made"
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

/// A profile of `loops`, each a circle or an ellipse at `(x, y)`.
fn rounds(at: &[[f64; 2]], squashed: bool) -> SessionOp {
    let round = |&[x, y]: &[f64; 2]| {
        let centre = Point2::new(x, y);
        let step = if squashed {
            Step::Ellipse {
                centre,
                along: pncad::geom_core::Vec2::new(1.0, 0.0),
                a: 1e-3,
                b: 0.5e-3,
            }
        } else {
            Step::Circle {
                centre,
                radius: 1e-3,
            }
        };
        loop_of(&[step]).into()
    };
    SessionOp::AddProfile {
        loops: at.iter().map(round).collect(),
    }
}

/// An open outline through `points`, in millimetres.
fn outline(points: &[[f64; 2]]) -> SessionOp {
    let steps: Vec<_> = (points.iter().enumerate())
        .map(|(k, &[x, y])| match k {
            0 => start(x * 1e-3, y * 1e-3),
            _ => to(x * 1e-3, y * 1e-3),
        })
        .collect();
    SessionOp::AddPath {
        chain: loop_of(&steps),
    }
}

/// What a pointer resting on the button `label` is told, which takes no
/// press.
fn greyed(driver: &mut Driver, label: &str) {
    let at = driver.find(label, 0).expect("drawn");
    assert!(driver.disabled_at(at), "{label}\n{}", driver.dump());
    driver.rest_at(at);
}

/// **A section that no screw is built of is told so once**, by the prompt
/// and by both buttons, and never to be drawn clear of its axis: two
/// regions, and an ellipse.
#[test]
fn a_section_that_no_screw_is_built_of_is_told_so() {
    let two = rounds(&[[5e-3, 5e-3], [9e-3, 5e-3]], false);
    let ellipse = rounds(&[[5e-3, 5e-3]], true);
    for (op, why) in [(two, "2 separate regions"), (ellipse, "an ellipse")] {
        let mut driver = started_on(Vec::new(), vec![op]);
        click(&mut driver, "Screw…");
        let prompt = "Profile is no section for a screw about any line: ";
        assert!(says(&driver, prompt), "{}", driver.dump());
        assert!(!says(&driver, "draw it clear of"), "{}", driver.dump());
        let told = |driver: &Driver| {
            (driver.screen().iter())
                .filter(|run| run.visible().is_some() && run.text.contains(why))
                .count()
        };
        assert_eq!(told(&driver), 1, "{}", driver.dump());
        for button in ["New axis line", "Twist in place"] {
            greyed(&mut driver, button);
            assert_eq!(told(&driver), 2, "{button}\n{}", driver.dump());
        }
    }
}

/// **A new line is offered an outline that one would do for**, along the
/// axis that it rises by, and another is told why not: it leans, or it is
/// straight.
#[test]
fn a_new_line_is_asked_of_an_outline_before_it_is_offered() {
    for (points, why) in [
        (
            vec![[3.0, 0.0], [2.5, 0.5], [2.9, 1.0]],
            "Path ends nearer to it or further from it than it starts",
        ),
        (
            vec![[3.0, 0.0], [3.0, 1.0]],
            "with no width to stand a line",
        ),
    ] {
        let mut driver = started_on(Vec::new(), vec![outline(&points)]);
        click(&mut driver, "Screw…");
        greyed(&mut driver, "New axis line");
        assert!(says(&driver, why), "{}", driver.dump());
    }
    let along_x = outline(&[[0.0, 3.0], [0.5, 2.5], [1.0, 3.0]]);
    let mut driver = started_on(Vec::new(), vec![along_x]);
    click(&mut driver, "Screw…");
    click(&mut driver, "New axis line");
    assert_eq!(refused(&driver), None, "{}", driver.dump());
    let slid = |axis| written(&driver, SlotId::AxisLine(axis));
    assert_eq!(slid(LineMove::SlideX), "0 mm");
    assert_eq!(slid(LineMove::SlideY), "1 mm");
}

/// **A pick that makes nothing gives the view back**, a revolve's as a
/// screw's, by Cancel and by Escape; a view that was moved meanwhile, and
/// the view of what was made, stay.
#[test]
fn a_pick_that_makes_nothing_gives_the_view_back() {
    for (door, escape) in [("Screw…", false), ("Screw…", true), ("Revolve…", true)] {
        let leave = |driver: &mut Driver| {
            if escape {
                let none = egui::Modifiers::NONE;
                driver.key(egui::Key::Escape, none).expect("pressed");
                driver.settle().expect("settles");
            } else {
                click(driver, "Cancel");
            }
            assert!(driver.app.tools.axis().is_none());
        };
        let mut driver = wire(50e-3);
        let was = *driver.camera();
        click(&mut driver, door);
        assert_ne!(*driver.camera(), was, "{door} draws the view back");
        leave(&mut driver);
        assert_eq!(*driver.camera(), was, "{door}, {escape}");

        click(&mut driver, door);
        let at = driver
            .at_point(Point3::new(0.0, 0.0, 0.0))
            .expect("in view");
        driver.scroll(at, egui::vec2(0.0, 40.0)).expect("scrolled");
        driver.settle().expect("settles");
        let moved = *driver.camera();
        leave(&mut driver);
        assert_eq!(*driver.camera(), moved, "{door}, moved by the person");
    }
    let mut driver = wire(50e-3);
    click(&mut driver, "Screw…");
    let drawn = *driver.camera();
    press(&mut driver, 0.0, 0.5e-3);
    assert_eq!(refused(&driver), None, "{}", driver.dump());
    assert_eq!(*driver.camera(), drawn);
}

/// The one axis drawn while `node` is selected, its two ends.
fn axis_ends(driver: &Driver, node: RecipeNodeId) -> [Point3<f64>; 2] {
    let (doc, run) = driver.session().landed_pair().expect("landed");
    let display = driver.session().display_view();
    let axes = crate::sketch::turned_axes(doc, run, node, &display, 1e-5, Tol::witness());
    let [axis] = axes.as_slice() else {
        panic!("one axis: {axes:?}")
    };
    axis.ends
}

/// **A screw's axis is drawn from where it was slid to**, past both ends of
/// the body, either way along itself, and a bar's from the plane that its
/// section is drawn on, raised as that is.
#[test]
fn a_screws_axis_is_drawn_where_the_screw_stands() {
    let mut driver = wire(4.5e-3);
    click(&mut driver, "Screw…");
    press(&mut driver, 0.0, 0.9e-3);
    for slide in ["30 mm", "-30 mm"] {
        let node = screw(&driver);
        driver.app.perform_batch(vec![SessionOp::SetSlotExpression {
            node,
            slot: SlotId::AxisLine(LineMove::SlideY),
            text: slide.to_owned(),
        }]);
        driver.settle().expect("settles");
        let [tail, head] = axis_ends(&driver, node);
        let [lo, hi] = extent(&driver);
        assert!((hi[1] - lo[1] - 6e-3).abs() < 1e-4, "{lo:?} {hi:?}");
        assert!(
            tail.y < lo[1] && hi[1] < head.y,
            "{slide}: {tail:?} {head:?}"
        );
    }

    use pncad::document::{Coord, DrawnOn, Operand, Placed, TargetAxis, VarId};
    let doc = started_on(Vec::new(), Vec::new()).session().doc().clone();
    let raised = Formula::literal(30e-3, pncad::document::Dimension::Length).expect("finite");
    let moves = vec![(Coord::slide(TargetAxis::Z), raised)];
    let placed = Placed::of(&doc, Vec::new(), moves).bundle();
    let insert = crate::test_support::inserted;
    let datum = Node::datum(Operand::Var(VarId::WORLD), placed);
    let (doc, datum) = insert(&doc, datum, Tol::witness());
    let steps = [
        start(4e-3, 0.0),
        to(5e-3, 0.0),
        to(5e-3, 1e-3),
        Step::LineTo(Target::Start),
    ];
    let section = ProfileProgram {
        loops: vec![loop_of(&steps).into()],
        ids: Vec::new(),
        on: Some(DrawnOn {
            frame: Operand::output(datum, 0),
            faces: Vec::new(),
        }),
    };
    let (doc, section) = insert(&doc, Node::Profile(section), Tol::witness());
    let mut session = session(doc);
    let length = |mm: f64| crate::climb::number(mm * 1e-3, pncad::quantity::MM).expect("finite");
    let made = session.perform(SessionOp::AddScrew {
        section,
        about: crate::session::ScrewAbout::Across([length(4.5), length(0.5)]),
        climb: length(5.0),
        extent: ScrewExtent::Length(length(5.0)),
    });
    assert!(made.refusal.is_none(), "{:?}", made.refusal);
    session.pump();
    let mut driver = started_on(Vec::new(), Vec::new());
    driver.app.session = session;
    driver.settle().expect("settles");
    let bar = made.made.expect("the bar");
    let [tail, head] = axis_ends(&driver, bar);
    assert!(tail.z > 25e-3 && tail.z < 30e-3, "{tail:?}");
    assert!(head.z > 35e-3 && head.z < 40e-3, "{head:?}");
}

/// **A line that the climb kept would not suit says so before the click**:
/// a wire taller along the one axis than its screw climbs about the other,
/// and an outline that rises otherwise along it.
#[test]
fn a_re_pick_says_that_the_climb_kept_is_too_short() {
    let steps = [
        start(5e-3, 5e-3),
        to(13e-3, 5e-3),
        to(13e-3, 6e-3),
        to(5e-3, 6e-3),
        Step::LineTo(Target::Start),
    ];
    let loops = vec![loop_of(&steps).into()];
    let mut driver = started_on(Vec::new(), vec![SessionOp::AddProfile { loops }]);
    click(&mut driver, "Screw…");
    press(&mut driver, 0.0, 5.5e-3);
    assert_eq!(written(&driver, SlotId::Climb), "2 mm");
    click(&mut driver, "Re-pick…");
    assert_eq!(hovering(&mut driver, 0.0, 5.5e-3), "the y axis of Profile");
    assert_eq!(
        hovering(&mut driver, 9e-3, 0.0),
        "the x axis of Profile: its climb of 2 mm is too short for it, since Profile is 8 mm \
         along it, and turns that meet are refused: give it a longer climb first"
    );
}
