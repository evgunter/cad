//! **Each result is shown as soon as it is worked out, and the last body of
//! a node stands, faded, while it is worked out again** (GUI-DESIGN GQ2,
//! GQ6), through the whole app, with one operation held back.
//!
//! Module kind: **driver** — tests of the app driver.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use std::collections::BTreeSet;

use eframe::egui;
use pncad::document::{Doc, Node, Owed, ProfileProgram, RecipeNodeId, SlotId};
use pncad::geom_core::{Point3, Tol};

use super::Driver;
use crate::nodes::RowStatus;
use crate::session::{DocSession, Selection, SessionOp};
use crate::test_support::{PacedEvaluator, inserted, len, rectangle};

/// The frames after which a wait is said, and some.
const PAST_A_GLANCE: usize = 8;

/// The frames of a glance.
const A_GLANCE: usize = 4;

const FADED: u32 = crate::scene::SceneMesh::FLAG_FADED;
const STAND_IN: u32 = crate::scene::SceneMesh::FLAG_STAND_IN;

/// A 40 mm plate with a 10 mm slot cut out of it, and a 20 mm block 60 mm
/// to its right.
struct Bench {
    driver: Driver,
    paced: PacedEvaluator,
    /// The extrudes of the plate, the cutter and the block.
    plate: RecipeNodeId,
    cutter: RecipeNodeId,
    height: RecipeNodeId,
    /// What the cut reads: the plate and the cutter, in one space.
    inputs: [RecipeNodeId; 2],
    cut: RecipeNodeId,
    /// The block, in the same space.
    block: RecipeNodeId,
}

fn block_of(
    doc: &Doc<ProfileProgram>,
    [x, y]: [f64; 2],
    [w, h, d]: [f64; 3],
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    extruded(doc, rectangle([x, y], w, h), d)
}

fn extruded(
    doc: &Doc<ProfileProgram>,
    outline: pncad::document::AuthoredNode,
    d: f64,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let tol = Tol::witness();
    let (doc, profile) = inserted(doc, outline, tol);
    let extrude = Node::Extrude {
        profile: profile.into(),
        distance: len(d),
        slide: pncad::document::straight(),
    };
    inserted(&doc, extrude, tol)
}

impl Bench {
    /// The bench at rest, and `held` held from here on.
    fn at_rest() -> Self {
        Self::beside(Vec::new())
    }

    /// The bench at rest, and on each of `outlines` one more body in the same
    /// space, 20 mm high.
    fn beside(outlines: Vec<pncad::document::AuthoredNode>) -> Self {
        let tol = Tol::witness();
        let doc = Doc::empty_derived("as-it-settles", tol);
        // A run goes through the document in its order: the block first.
        let (doc, height) = block_of(&doc, [0.06, 0.0], [0.02, 0.02, 0.02]);
        let (doc, plate) = block_of(&doc, [0.0, 0.0], [0.04, 0.04, 0.01]);
        let (doc, cutter) = block_of(&doc, [0.015, -0.005], [0.01, 0.05, 0.01]);
        let (doc, room) = inserted(&doc, Node::Space, tol);
        let room = doc.output(room, 0).expect("its space");
        let stood = |doc: &Doc<ProfileProgram>, body: RecipeNodeId| {
            let body = pncad::document::BodyRead::plain(pncad::document::Operand::from(body));
            let place = Node::place(
                body,
                pncad::document::Operand::Var(room),
                pncad::document::stand().bundle(),
            );
            inserted(doc, place, tol)
        };
        let (doc, block) = stood(&doc, height);
        let (doc, plate_there) = stood(&doc, plate);
        let (doc, cutter_there) = stood(&doc, cutter);
        let inputs = [plate_there, cutter_there];
        let cut = Node::Subtract {
            from: inputs[0].into(),
            tool: inputs[1].into(),
        };
        let (mut doc, cut) = inserted(&doc, cut, tol);
        for outline in outlines {
            let (with, one) = extruded(&doc, outline, 0.02);
            doc = stood(&with, one).0;
        }
        static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let prefs = std::env::temp_dir().join(format!(
            "as-it-settles-{}-{}",
            std::process::id(),
            RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let mut driver = Driver::start(prefs, tol).expect("starts");
        let paced = PacedEvaluator::default();
        driver.app.session = DocSession::new(doc, tol, Box::new(paced.clone()));
        driver.app.picks = crate::pickcache::PickCache::inline();
        driver.app.fit = Box::new(crate::evalseam::InlineFitter::new());
        driver.app.document_replaced();
        driver.resize(egui::vec2(1280.0, 800.0));
        driver.settle().expect("settles");
        driver.click("Zoom to fit", 0).expect("framed");
        driver.settle().expect("settles");
        Self {
            driver,
            paced,
            plate,
            cutter,
            height,
            inputs,
            cut,
            block,
        }
    }

    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.driver.step(Vec::new());
            assert!(self.driver.session().kept_views_are_as_read());
        }
    }

    /// Frames until the run stands where it is held.
    fn until_held(&mut self) {
        for _ in 0..80 {
            self.frames(1);
            if self.paced.stands() {
                return self.frames(1);
            }
        }
        panic!("the run is not held: {}", self.driver.dump());
    }

    /// The block and the plate are made `mm` high: two edits, of which the
    /// first leaves the cut as it was.
    fn heights(&mut self, mm: f64) {
        let set = |node| SessionOp::SetSlot {
            node,
            slot: SlotId::Distance,
            value: crate::props::SlotValue::Continuous(mm * 1e-3),
        };
        self.driver
            .app
            .perform_batch(vec![set(self.height), set(self.plate)]);
    }

    /// The nodes drawn of the document as it stands, and those whose last
    /// body stands in their place.
    fn drawn(&self) -> [BTreeSet<RecipeNodeId>; 2] {
        let index = self.driver.app.drawn.index().expect("a picture");
        let of = |parts: &[pncad::select::NodePick]| parts.iter().map(|part| part.node()).collect();
        [of(index.parts()), of(index.held())]
    }

    fn row(&self, node: RecipeNodeId) -> RowStatus {
        self.driver.session().node_row(node).expect("a row").status
    }

    /// The marks of the bodies drawn, each set of them that some corner of
    /// the picture wears, that of the selection aside.
    fn shades(&self) -> BTreeSet<u32> {
        let flags = self.driver.scene().flags().iter();
        flags
            .map(|flags| flags & !crate::scene::SceneMesh::FLAG_FOCUS)
            .collect()
    }

    /// **Frames while `node`, which has had no body, is worked out**, held
    /// for `held` of them, and until its body is there. In each the picture
    /// shows `stands` and no failure; what it is drawn for is marked and said
    /// from a glance on, not before.
    fn a_first_body(&mut self, node: RecipeNodeId, held: usize, stands: &BTreeSet<RecipeNodeId>) {
        let at_rest = self.shades();
        self.paced.hold(Some(node));
        for frame in 0..held + 20 {
            if frame == held {
                self.paced.hold(None);
            }
            self.frames(1);
            let at = format!("held for {held}, frame {frame}");
            assert!(!self.says("in place of"), "{at}");
            let [drawn, last] = self.drawn();
            let shades = self.shades();
            assert!(shades.iter().all(|f| f & STAND_IN == 0), "{at}: {shades:?}");
            if drawn.contains(&node) {
                assert!(frame >= held, "{at}: the premise");
                assert!(shades.iter().all(|f| f & FADED == 0), "{at}: {shades:?}");
                assert!(!self.says("being worked out"), "{at}");
                return;
            }
            assert_eq!(&(&drawn | &last), stands, "{at}");
            // The frame the wait began in is the first.
            let marked = frame >= A_GLANCE;
            assert_eq!(shades.iter().any(|f| f & FADED != 0), marked, "{at}");
            assert_eq!(self.says("being worked out"), marked, "{at}");
            let plain: BTreeSet<_> = shades.iter().map(|f| f & !FADED).collect();
            assert_eq!(plain, at_rest, "{at}");
        }
        panic!("its body never came");
    }

    fn click_at(&mut self, [x, y, z]: [f64; 3]) {
        self.press(self.driver.at_point(Point3::new(x, y, z)).expect("in view"));
    }

    /// A click at `at`, waiting for nothing: the run goes on.
    fn press(&mut self, at: egui::Pos2) {
        self.driver.step(vec![egui::Event::PointerMoved(at)]);
        for pressed in [true, false] {
            self.driver.step(vec![egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
    }

    fn says(&self, text: &str) -> bool {
        (self.driver.screen().iter()).any(|run| run.visible().is_some() && run.text.contains(text))
    }
}

/// **While the cut is held, the block beside it is drawn as edited, picked
/// and read; the cut's last body is drawn in its place, faded and said once
/// it has stood for longer than a glance; a click on it is refused by
/// name.**
///
/// *Red if* the window shows whole runs alone, or the held body is a part of
/// the index.
#[test]
fn a_block_is_drawn_and_picked_while_the_cut_beside_it_is_worked_out() {
    let mut bench = Bench::at_rest();
    let (cut, block) = (bench.cut, bench.block);
    bench.paced.hold(Some(cut));
    bench.heights(15.0);
    bench.until_held();
    let [drawn, held] = bench.drawn();
    assert_eq!((drawn, held), ([block].into(), [cut].into()));
    let run = bench.driver.session().landed_run().cloned().expect("a run");
    assert_eq!(run.owed(cut), Some(Owed::Running));
    assert!(bench.driver.session().busy(), "it goes on");
    // The block is 15 mm high, and answers a click there.
    bench.click_at([0.07, 0.01, 0.015]);
    bench.frames(2);
    let selected = bench.driver.session().selection().clone();
    assert_eq!(selected.seat_node(), Some(block), "{selected:?}");
    // The cut's place refuses one, and the selection stays.
    bench.frames(PAST_A_GLANCE);
    assert!(matches!(
        bench.row(cut),
        RowStatus::Underway {
            owed: Owed::Running,
            ..
        }
    ));
    assert!(
        bench.says("as it was, being worked out"),
        "{}",
        bench.driver.dump()
    );
    let faded = |bench: &Bench| {
        let flag = crate::scene::SceneMesh::FLAG_FADED;
        (bench.driver.scene().flags().iter())
            .filter(|flags| **flags & flag != 0)
            .count()
    };
    assert!(faded(&bench) > 0);
    bench.click_at([0.005, 0.02, 0.01]);
    bench.frames(2);
    assert_eq!(*bench.driver.session().selection(), selected);
    assert!(
        bench.says("which is not worked out yet"),
        "{}",
        bench.driver.dump()
    );
    // Let go, it is drawn as edited, and nothing says that it waits.
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    let [drawn, held] = bench.drawn();
    assert_eq!((drawn, held), ([cut, block].into(), BTreeSet::new()));
    assert_eq!(bench.row(cut), RowStatus::Ok);
    assert_eq!(faded(&bench), 0);
    assert!(!bench.says("as it was"));
}

/// **An edit worked out within a glance changes bodies and no mark**: each
/// frame shows a body of every node, and none faded, captioned or marked.
///
/// *Red if* a node with no result yet is drawn as its inputs, or marked at
/// once, or loses the shade of a body outside the product, or if the
/// caption of the space it stands in goes in any frame.
#[test]
fn a_quick_edit_shows_no_mark_and_never_an_input() {
    let mut bench = Bench::at_rest();
    bench.heights(15.0);
    let nodes: BTreeSet<_> = [bench.cut, bench.block].into();
    let at_rest = bench.shades();
    let space = "in the space of";
    assert!(bench.says(space), "the premise");
    let mut held_at_all = false;
    for frame in 0..12 {
        bench.paced.hold((frame < 3).then_some(bench.cut));
        bench.frames(1);
        let [drawn, held] = bench.drawn();
        held_at_all |= !held.is_empty();
        assert_eq!(&drawn | &held, nodes, "frame {frame}");
        assert_eq!(bench.row(bench.cut), RowStatus::Ok, "frame {frame}");
        assert!(!bench.says("as it was"), "frame {frame}");
        assert!(bench.says(space), "frame {frame}");
        assert_eq!(bench.shades(), at_rest, "frame {frame}");
    }
    assert!(held_at_all, "the premise");
}

/// **Once nothing works it out, a node's place is its inputs'**: Cancel
/// takes the last body away and draws what the node reads.
///
/// *Red if* a stopped run keeps the last bodies.
#[test]
fn cancel_draws_the_inputs_of_what_was_being_worked_out() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    bench.frames(PAST_A_GLANCE);
    assert_eq!(bench.drawn()[1], [bench.cut].into(), "the premise");
    bench
        .driver
        .app
        .perform_batch(vec![SessionOp::CancelEvaluation]);
    bench.frames(4);
    let [drawn, held] = bench.drawn();
    assert_eq!(
        (drawn, held),
        (
            &BTreeSet::from(bench.inputs) | &[bench.block].into(),
            BTreeSet::new()
        )
    );
    assert!(bench.says("showing what was worked out"));
    // Nothing failed: the inputs of a run that was stopped wear a wait's shade.
    let shades = bench.shades();
    assert!(shades.iter().all(|f| f & STAND_IN == 0), "{shades:?}");
    assert!(shades.iter().any(|f| f & FADED != 0), "{shades:?}");
}

/// **Cancel leaves the outline of an extrude that was edited**, wherever in
/// its run it comes: its profile is what it reads.
///
/// *Red if* the picture of a stopped run loses the profile's outline.
#[test]
fn cancel_draws_the_outline_of_an_edited_extrude() {
    let mut bench = Bench::at_rest();
    let profile = (bench.driver.session().doc().ids().into_iter())
        .take_while(|&id| id != bench.plate)
        .last()
        .expect("its profile");
    let outlined = |bench: &Bench| {
        let run = bench.driver.session().landed_run().expect("a run");
        let (doc, eval) = run.pair();
        let drawn = crate::sketch::committed(doc, eval, 1e-4, None).drawn;
        let display = bench.driver.app.display_view();
        drawn.iter().any(|line| {
            let loops: Vec<_> = (line.loops.iter())
                .map(|at| at.drawn_on(&line.plane))
                .collect();
            let shown = display.outline(line.node, line.frame, line.copy, &loops);
            line.node == profile && shown.is_some_and(|loops| loops.iter().any(|at| at.len() > 3))
        })
    };
    assert!(outlined(&bench), "the premise");
    bench.paced.hold(Some(bench.plate));
    bench.heights(15.0);
    bench.until_held();
    bench.ops(vec![SessionOp::CancelEvaluation]);
    bench.frames(4);
    let [drawn, held] = bench.drawn();
    assert!(
        !drawn.contains(&bench.plate) && held.is_empty(),
        "the premise"
    );
    assert!(outlined(&bench));
}

/// **No frame shows neither a body nor what stood in its place**: of a
/// document that opens, what a node reads stands from its first picture on,
/// and goes in the frame in which the node's own body comes.
///
/// *Red if* an owed node with no last body is drawn as nothing.
#[test]
fn an_opening_document_draws_the_inputs_until_the_body_is_there() {
    let mut bench = Bench::at_rest();
    let doc = bench.driver.session().doc().clone();
    let paced = PacedEvaluator::by_steps();
    bench.driver.app.session = DocSession::new(doc, Tol::witness(), Box::new(paced));
    bench.driver.app.picks = crate::pickcache::PickCache::inline();
    bench.driver.app.document_replaced();
    let [plate_there, cutter_there] = bench.inputs;
    // What draws the block, the plate and the cutter, one after another.
    let places = [
        vec![bench.height, bench.block],
        vec![bench.plate, plate_there, bench.cut],
        vec![bench.cutter, cutter_there, bench.cut],
    ];
    let mut reached = [None; 3];
    let mut stood_in = false;
    for frame in 0..60 {
        bench.frames(1);
        assert!(!bench.says("in place of"), "frame {frame}");
        assert!(
            bench.shades().iter().all(|f| f & STAND_IN == 0),
            "frame {frame}"
        );
        let Some(index) = bench.driver.app.drawn.index() else {
            assert_eq!(reached, [None; 3], "a picture went away at frame {frame}");
            continue;
        };
        assert!(index.held().is_empty(), "it never had a body");
        let drawn: BTreeSet<_> = index.parts().iter().map(|part| part.node()).collect();
        for (place, reached) in places.iter().zip(&mut reached) {
            let shows = place.iter().position(|node| drawn.contains(node));
            assert!(shows >= *reached, "frame {frame}: {drawn:?} of {place:?}");
            *reached = shows;
        }
        stood_in |= drawn.is_superset(&bench.inputs.into());
    }
    assert!(stood_in, "the inputs are drawn");
    assert_eq!(bench.drawn()[0], [bench.cut, bench.block].into());
}

/// **A tool takes nothing drawn in the place of a node still being worked
/// out, and with none open the click selects.**
///
/// *Red if* the tool is given the input.
#[test]
fn a_tool_refuses_an_input_drawn_in_the_place_of_a_waiting_node() {
    let mut bench = Bench::at_rest();
    let doc = bench.driver.session().doc().clone();
    let paced = PacedEvaluator::default();
    bench.driver.app.session = DocSession::new(doc, Tol::witness(), Box::new(paced.clone()));
    bench.driver.app.picks = crate::pickcache::PickCache::inline();
    bench.driver.app.document_replaced();
    bench.paced = paced;
    bench.paced.hold(Some(bench.cut));
    bench.until_held();
    let on_the_plate = [0.005, 0.02, 0.01];
    bench.click_at(on_the_plate);
    bench.frames(2);
    let selected = bench.driver.session().selection().clone();
    assert_eq!(selected.seat_node(), Some(bench.inputs[0]));
    bench
        .driver
        .app
        .perform_batch(vec![SessionOp::Select(Selection::None)]);
    bench.driver.app.tools.open(crate::tools::ToolKind::Shell);
    bench.frames(2);
    bench.click_at(on_the_plate);
    bench.frames(2);
    assert!(
        bench.says("which is not worked out yet"),
        "{}",
        bench.driver.dump()
    );
}

/// **A size read off a body is offered once the body is there**: the shell
/// opens at a thickness taken from the shortest edge of what it hollows, so
/// its button waits for the cut, by name.
///
/// *Red if* the press writes the thickness of no body, or of the body that
/// the edit replaced.
#[test]
fn a_shell_waits_for_the_body_its_thickness_is_read_off() {
    let mut bench = Bench::at_rest();
    bench.driver.app.tools.open(crate::tools::ToolKind::Shell);
    bench.frames(2);
    bench.click_at([0.005, 0.02, 0.01]);
    bench.frames(2);
    let commit = crate::tools::ToolKind::Shell.commit();
    let greyed = |bench: &Bench| {
        let at = bench.driver.find(&commit, 0).expect("the button");
        bench.driver.disabled_at(at)
    };
    assert!(!greyed(&bench), "the premise: {}", bench.driver.dump());
    bench.paced.hold(Some(bench.cut));
    bench.heights(5.0);
    bench.until_held();
    assert!(greyed(&bench), "{}", bench.driver.dump());
    assert!(
        bench.says("is still being worked out"),
        "{}",
        bench.driver.dump()
    );
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert!(!greyed(&bench), "{}", bench.driver.dump());
}

/// **The shell tool asks how the walls end once a face is held**, and the
/// shell's own rows ask it after. A mode that is not built is greyed with
/// what it would do, and one written all the same refuses by name and is
/// undone as any edit is.
///
/// *Red if* the row is drawn for a sealed hollow, a mode not built can be
/// pressed, or the shell is written with another mode than the panel shows.
#[test]
fn a_shell_asks_how_its_walls_end_where_it_opens_a_face() {
    use pncad::topo::OpeningMode;
    let mut bench = Bench::at_rest();
    bench.driver.app.tools.open(crate::tools::ToolKind::Shell);
    bench.frames(2);
    let asks = |bench: &Bench| bench.driver.shows("walls end");
    assert!(!asks(&bench), "no face is held: {}", bench.driver.dump());
    // The cut plate's top, beside the slot.
    bench.click_at([0.005, 0.02, 0.01]);
    bench.frames(2);
    assert!(asks(&bench), "{}", bench.driver.dump());
    let unbuilt = OpeningMode::Mitred;
    match bench.driver.click(unbuilt.word(), 0) {
        Err(super::DriveError::Disabled { why, .. }) => assert!(
            why.contains("not built yet") && why.contains(crate::shelltool::mode_says(unbuilt)),
            "{why}"
        ),
        other => panic!("{unbuilt:?} is not built: {other:?}"),
    }
    let commit = crate::tools::ToolKind::Shell.commit();
    bench.driver.click(&commit, 0).expect("the shell is made");
    bench.driver.settle().expect("settles");
    let doc = bench.driver.session().doc();
    let shell = (doc.ids().into_iter())
        .find(|&id| matches!(doc.node(id), Some(Node::Shell { .. })))
        .expect("a shell");
    let mode = |bench: &Bench| match bench.driver.session().doc().node(shell) {
        Some(Node::Shell { open, .. }) => open.opening().map(|opening| opening.mode),
        other => panic!("a shell, got {other:?}"),
    };
    // Nothing was picked, so it is the mode that the tool starts at.
    assert_eq!(mode(&bench), Some(OpeningMode::SquareToWall));
    assert!(!matches!(bench.row(shell), RowStatus::Failed { .. }));
    bench.driver.select(shell).expect("selected");
    assert!(asks(&bench), "its own row: {}", bench.driver.dump());
    let mitred = SessionOp::SetOpeningMode {
        node: shell,
        mode: unbuilt,
    };
    bench.driver.app.perform_batch(vec![mitred]);
    bench.driver.settle().expect("settles");
    assert_eq!(mode(&bench), Some(unbuilt));
    assert!(
        matches!(bench.row(shell), RowStatus::Failed { .. })
            && bench.says("Recourse: open it flat or square to the wall"),
        "{}",
        bench.driver.dump()
    );
    bench.driver.click("Undo", 0).expect("undone");
    bench.driver.settle().expect("settles");
    assert_eq!(mode(&bench), Some(OpeningMode::SquareToWall));
}

/// **A shell's re-pick asks how the walls end wherever it holds a face**, as
/// the shell tool does: a closed one asks nothing until a face is picked,
/// and what is written ends as the row says. One that is open starts at the
/// mode it has, and keeps it.
///
/// *Red if* the row is missing from the re-pick, stands while no face is
/// held, or the re-pick writes a mode that its row does not show.
#[test]
fn a_shell_re_picked_asks_how_its_walls_end() {
    use pncad::topo::OpeningMode;
    let mut bench = Bench::at_rest();
    let sealed = SessionOp::AddShell {
        target: bench.cut,
        open: None,
        thickness: len(0.001),
    };
    bench.driver.app.perform_batch(vec![sealed]);
    bench.driver.settle().expect("settles");
    let doc = bench.driver.session().doc();
    let shell = (doc.ids().into_iter())
        .find(|&id| matches!(doc.node(id), Some(Node::Shell { .. })))
        .expect("a shell");
    let mode = |bench: &Bench| match bench.driver.session().doc().node(shell) {
        Some(Node::Shell { open, .. }) => open.opening().map(|opening| opening.mode),
        other => panic!("a shell, got {other:?}"),
    };
    assert_eq!(mode(&bench), None);
    let re_pick = |bench: &mut Bench| {
        let session = bench.driver.session();
        let tool = crate::combine::RepickTool::aimed(
            session.committed_doc(),
            shell,
            pncad::document::OperandSlot::Open,
            session.tol(),
        )
        .expect("what a shell opens re-picks")
        .reading(session.committed_doc(), session.evaluation());
        bench.driver.app.tools.open_repick(tool);
        bench.driver.settle().expect("settles");
    };
    let asks = |bench: &Bench| bench.driver.shows("walls end");
    let commit = crate::tools::ToolKind::Repick.commit();

    re_pick(&mut bench);
    assert!(!asks(&bench), "no face is held: {}", bench.driver.dump());
    bench.click_at([0.005, 0.02, 0.01]);
    bench.driver.settle().expect("settles");
    assert!(asks(&bench), "{}", bench.driver.dump());
    bench.driver.click(&commit, 0).expect("the face is opened");
    bench.driver.settle().expect("settles");
    assert_eq!(mode(&bench), Some(crate::shelltool::STARTS_AT));

    // A mode that the tool does not start at.
    let flat = SessionOp::SetOpeningMode {
        node: shell,
        mode: OpeningMode::Flat,
    };
    bench.driver.app.perform_batch(vec![flat]);
    bench.driver.settle().expect("settles");
    re_pick(&mut bench);
    assert!(asks(&bench), "{}", bench.driver.dump());
    let held = |bench: &Bench| {
        let tool = bench
            .driver
            .app
            .tools
            .repick()
            .expect("the re-pick is open");
        tool.opening().expect("a shell's").mode
    };
    assert_eq!(held(&bench), OpeningMode::Flat, "the mode it has");
    bench
        .driver
        .click("square to the wall", 0)
        .expect("it is built");
    bench.driver.settle().expect("settles");
    assert_eq!(held(&bench), OpeningMode::SquareToWall);
    bench.driver.click(&commit, 0).expect("the mode is written");
    bench.driver.settle().expect("settles");
    assert_eq!(mode(&bench), Some(OpeningMode::SquareToWall));
}

/// **What reads the node being worked out waits, by name**: its box in the
/// graph, and the requirement on it, which is pending; what reads something
/// else waits for no node.
///
/// *Red if* a node's own box is all that is marked, or a requirement keeps
/// the answer of the run before.
#[test]
fn what_reads_the_cut_waits_for_it_by_name_and_nothing_else_does() {
    let mut bench = Bench::at_rest();
    let ask = |a: RecipeNodeId, b: RecipeNodeId| SessionOp::AddAssertion {
        a: crate::session::AssertedSeat::Body(a.into()),
        b: crate::session::AssertedSeat::Body(b.into()),
        claim: crate::session::AssertedClaim::Clearance(pncad::document::ClearanceBounds::AtLeast(
            len(0.005),
        )),
    };
    let [_, cutter] = bench.inputs;
    let ops = vec![ask(bench.cut, bench.block), ask(cutter, bench.block)];
    bench.driver.app.perform_batch(ops);
    bench.driver.settle().expect("settles");
    let doc = bench.driver.session().doc();
    let asked: Vec<_> = (doc.ids().into_iter())
        .filter(|&id| matches!(doc.node(id), Some(Node::Assertion(_))))
        .collect();
    let [of_the_cut, of_the_cutter] = asked[..] else {
        panic!("two requirements: {asked:?}");
    };
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    // Not yet for a glance: each says what it said.
    assert_eq!(bench.row(of_the_cut), RowStatus::Ok);
    bench.frames(PAST_A_GLANCE);
    let RowStatus::Underway { owed, said } = bench.row(of_the_cut) else {
        panic!("{:?}", bench.row(of_the_cut));
    };
    assert_eq!(owed, Owed::Waiting { on: bench.cut });
    assert!(said.is_some_and(|said| said.to_string().contains("is worked out")));
    // The run is held, and the other is next: it waits for nothing.
    let other = bench.row(of_the_cutter);
    assert!(matches!(
        other,
        RowStatus::Underway {
            owed: Owed::Queued,
            said: None
        }
    ));
    let stands = |node| {
        let row = bench.driver.session().node_row(node).expect("a row");
        row.requirement().expect("a requirement").judged()
    };
    assert_eq!(stands(of_the_cut), crate::nodes::Judged::Pending);
    // The graph draws the document as it stands, each box wearing its row.
    let graph = bench.driver.session().recipe_graph();
    let glyph = |node| {
        let row = &graph.node_box(node).expect("a box").row;
        crate::pane::graph::status_glyph(&row.status)
    };
    assert_eq!(glyph(bench.cut), Some("⏱"));
    assert_eq!(glyph(of_the_cut), Some("◎"));
    assert_eq!(glyph(bench.block), Some("⏺"));
}

/// **What stands in for a node is of the picture's nodes, and goes with the
/// wait for it**: an undo while the cut is held draws the cut that was
/// there, whole, and a node taken out of the document has no last body.
///
/// *Red if* a held body outlives the wait for its node, or its node.
#[test]
fn an_undo_draws_the_cut_that_was_there() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    bench.frames(PAST_A_GLANCE);
    assert_eq!(bench.drawn()[1], [bench.cut].into(), "the premise");
    bench.paced.hold(None);
    bench.driver.app.perform_batch(vec![SessionOp::Undo]);
    bench.driver.settle().expect("settles");
    let [drawn, held] = bench.drawn();
    assert_eq!(
        (drawn, held),
        ([bench.cut, bench.block].into(), BTreeSet::new())
    );
    let ops = vec![SessionOp::DeleteNode { node: bench.block }];
    bench.driver.app.perform_batch(ops);
    bench.driver.settle().expect("settles");
    let last = bench.driver.app.drawn.last();
    assert!(!last.of_node(bench.cut).is_empty());
    assert!(last.of_node(bench.block).is_empty(), "it is not kept");
}

/// **A drag of a body slower than its steps draws the newest body that was
/// finished, step after step**, and what is quick beside it follows the
/// drag. Once marked as out of date it stays so for as long as it is.
///
/// *Red if* what a replaced run finished is dropped, or a new body that is
/// out of date itself takes the mark away.
#[test]
fn a_drag_of_a_slow_body_draws_each_one_it_finished() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.cut));
    bench.paced.finishes();
    let top = |bench: &Bench, node: RecipeNodeId| {
        let index = bench.driver.app.drawn.index().expect("a picture");
        let mut bodies = (index.parts().iter().chain(index.held())).filter(|p| p.node() == node);
        let body = bodies.next().expect("a body is drawn");
        assert!(bodies.next().is_none(), "one body of a node");
        let heights = body.mesh().positions.iter().map(|at| at.z);
        (heights.fold(0.0, f64::max) * 1e3).round()
    };
    let mut marked = false;
    for step in 1..=5_u32 {
        let mm = 10.0 + f64::from(step);
        bench.heights(mm);
        for frame in 0..5 {
            bench.frames(1);
            let at = format!("step {step}, frame {frame}");
            let [drawn, held] = bench.drawn();
            let nodes = [bench.cut, bench.block].into();
            assert_eq!(&drawn | &held, nodes, "{at}");
            let cut = top(&bench, bench.cut);
            assert!(
                cut == mm - 1.0 || frame == 0 && cut == mm - 2.0,
                "{at}: {cut}"
            );
            let is_marked = bench.driver.app.drawn.marked().contains(&bench.cut);
            assert!(is_marked || !marked, "{at}: the mark blinks");
            assert_eq!(
                bench.shades().iter().any(|f| f & FADED != 0),
                is_marked,
                "{at}"
            );
            assert_eq!(bench.says("as it was, being worked out"), is_marked, "{at}");
            marked |= is_marked;
        }
        assert_eq!(top(&bench, bench.block), mm, "step {step}");
    }
    assert!(marked, "it is marked");
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert_eq!(top(&bench, bench.cut), 15.0);
    assert!(bench.driver.app.drawn.marked().is_empty());
}

/// **Nothing of the document before is drawn in one that opens**, whatever
/// a run of the former still finishes, though the two hold nodes of the
/// same ids: here the file of the bench, opened over the bench edited.
///
/// *Red if* opening a document leaves the runs or the bodies of the one
/// before as steps on the way to it.
#[test]
fn an_opening_document_draws_no_body_of_the_one_before() {
    let mut bench = Bench::at_rest();
    let folder = std::env::temp_dir().join(format!("as-it-settles-open-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let path = folder.join("bench.pncad");
    bench.driver.save(&path).expect("saves");
    let was = format!(
        "{:?}",
        bench.driver.session().committed_doc().node(bench.height)
    );
    bench.heights(15.0);
    bench.driver.settle().expect("settles");
    bench.paced.hold(Some(bench.cut));
    bench.paced.finishes();
    bench.heights(25.0);
    bench.until_held();
    bench.driver.app.perform_batch(vec![SessionOp::Open(path)]);
    let opened = bench.driver.session().committed_doc();
    let high = |doc: &Doc<ProfileProgram>| format!("{:?}", doc.node(bench.height));
    assert_eq!(high(opened), was, "{}", bench.driver.dump());
    for frame in 0..PAST_A_GLANCE {
        bench.frames(1);
        let Some(index) = bench.driver.app.drawn.index() else {
            continue;
        };
        assert!(
            index.held().is_empty(),
            "frame {frame}: {:?}",
            bench.drawn()
        );
        for body in index.parts().iter().filter(|p| p.node() == bench.block) {
            let heights = body.mesh().positions.iter().map(|at| at.z);
            assert_eq!(heights.fold(0.0, f64::max), 0.02, "frame {frame}");
        }
    }
    assert!(
        bench.driver.app.drawn.index().is_some(),
        "{}",
        bench.driver.dump()
    );
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert_eq!(bench.drawn()[0], [bench.cut, bench.block].into());
}

/// An index seam that builds nothing and keeps what it was asked for.
#[derive(Clone, Default)]
struct Asked(std::sync::Arc<std::sync::Mutex<Vec<crate::pickindex::PictureKey>>>);

impl crate::evalseam::IndexService for Asked {
    fn submit(&mut self, request: crate::evalseam::IndexRequest) {
        self.0.lock().unwrap().push(request.key);
    }
    fn poll(&mut self) -> Option<crate::evalseam::IndexDone> {
        None
    }
    fn busy(&self) -> bool {
        false
    }
    fn builds(&self, _: crate::generation::Generation) -> bool {
        false
    }
}

/// Three rings in the world, each more triangles than the budget at
/// [`FINE`].
fn rings() -> Doc<ProfileProgram> {
    use pncad::document::{Formula, LoopProgram, Pose2Def, SketchAxis};
    let tol = Tol::witness();
    let mut doc = Doc::empty_derived("rings", tol);
    for major in [0.04, 0.05, 0.06] {
        let section = Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::circle(major, 0.0, 0.01)
                    .expect("a circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        });
        let (with, section) = inserted(&doc, section, tol);
        let turn = Formula::turn_over(4).expect("a quarter turn");
        let ring = Node::Revolve {
            profile: section.into(),
            axis: Pose2Def::moved(SketchAxis::X, [len(0.0), len(0.0)], turn).into(),
            angle: crate::test_support::ang(core::f64::consts::TAU),
        };
        let (with, ring) = inserted(&with, ring, tol);
        let body = with.output(ring, 0).expect("its body");
        let body = pncad::document::Operand::Var(body);
        doc = crate::test_support::placed_read(&with, body, tol).0;
    }
    doc
}

const FINE: f64 = 1e-7;

/// The tolerances that `rings` opened over `seam` asks its pictures at, and
/// the one it opens at.
fn opened_at(seam: Box<dyn crate::evalseam::EvalService>) -> (Vec<f64>, f64) {
    let mut bench = Bench::at_rest();
    let asked = Asked::default();
    let app = &mut bench.driver.app;
    app.session = DocSession::new(rings(), Tol::witness(), seam);
    app.picks = crate::pickcache::PickCache::new(Box::new(asked.clone()));
    app.document_replaced();
    app.delta = crate::scene::DisplayTolerance::new(FINE).expect("a tolerance");
    while bench.driver.app.session.busy()
        || bench.driver.app.derived.fit_delta
        || bench.driver.app.fit.busy()
    {
        bench.frames(1);
    }
    bench.frames(2);
    let asked = asked.0.lock().unwrap();
    let at = asked.iter().map(|key| key.delta().get()).collect();
    (at, bench.driver.app.delta.get())
}

/// **Nothing is tessellated at a tolerance that the budget does not hold
/// for, and a document opens at the tolerance that it would have opened at
/// whole.** While the first run goes on the tolerance only gets coarser.
///
/// *Red if* a part is drawn before it is priced, is priced alone, or the
/// whole is priced from a part's tolerance.
#[test]
fn a_document_opens_part_by_part_at_the_tolerance_its_whole_opens_at() {
    let (whole, opens) = opened_at(Box::new(crate::evalseam::InlineEvaluator::new()));
    assert_eq!(whole, [opens]);
    let (parts, last) = opened_at(Box::new(PacedEvaluator::by_steps()));
    assert_eq!(last.to_bits(), opens.to_bits());
    let (settled, parts) = parts.split_last().expect("pictures");
    assert_eq!(settled.to_bits(), opens.to_bits());
    let mut drawn = parts.to_vec();
    assert!(drawn.is_sorted(), "only coarser: {drawn:?}");
    drawn.dedup();
    // A part with nothing to tessellate is drawn at the tolerance asked for.
    drawn.retain(|&at| at > FINE);
    assert_eq!(drawn.len(), 3, "one for each ring that comes: {parts:?}");
}

/// **The line of a leaning extrude waits for its body**: while the extrude
/// is worked out again there is none, and it comes with the body.
///
/// *Red if* the line is drawn across the bodies beside it meanwhile.
#[test]
fn the_line_of_a_leaning_extrude_waits_for_its_body() {
    let mut bench = Bench::at_rest();
    let tol = Tol::witness();
    let doc = Doc::empty_derived("as-it-leans", tol);
    let (doc, beside) = block_of(&doc, [0.2, 0.0], [0.02, 0.02, 0.02]);
    let (doc, profile) = inserted(&doc, rectangle([0.0, 0.0], 0.02, 0.02), tol);
    let leaning = Node::Extrude {
        profile: profile.into(),
        distance: len(0.02),
        slide: [len(0.005), len(0.0)],
    };
    let (doc, leaning) = inserted(&doc, leaning, tol);
    // Something else drawn in the extrude's own space, which no edit of it
    // reaches.
    let space = doc.node_space(leaning).expect("its space");
    let copy = Node::place(
        pncad::document::BodyRead::plain(pncad::document::Operand::from(beside)),
        pncad::document::Operand::Var(space),
        pncad::document::stand().bundle(),
    );
    let (doc, beside) = inserted(&doc, copy, tol);
    bench.driver.app.session = DocSession::new(doc, tol, Box::new(bench.paced.clone()));
    bench.driver.app.picks = crate::pickcache::PickCache::inline();
    bench.driver.app.document_replaced();
    bench.driver.settle().expect("settles");
    let session = &mut bench.driver.app;
    session.perform_batch(vec![SessionOp::Select(Selection::Node(leaning))]);
    bench.driver.settle().expect("settles");
    let line = |bench: &Bench| {
        let app = &bench.driver.app;
        let marks = crate::pane::viewport::frame_marks(
            app.picks.index(),
            &app.display_view(),
            &app.session,
            &app.tools,
            app.profile_drawn.create,
            app.row_hovered,
            &[],
            &app.planes,
        );
        marks.edges().selected_outline.len()
    };
    assert!(line(&bench) > 0, "the premise");
    bench.paced.hold(Some(leaning));
    bench.driver.app.perform_batch(vec![SessionOp::SetSlot {
        node: leaning,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(0.03),
    }]);
    bench.until_held();
    bench.frames(PAST_A_GLANCE);
    assert_eq!(
        bench.drawn(),
        [[beside].into(), [leaning].into()],
        "the premise"
    );
    assert_eq!(line(&bench), 0);
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert!(line(&bench) > 0);
}

/// **A node made on a drawn body changes nothing until its own is there, and
/// is no failure**: held for one frame, for less than a glance and for more.
///
/// *Red if* what a node with no body yet reads is marked as standing in for
/// one that failed, or before a glance, or is said as anything but what is
/// being worked out.
#[test]
fn a_node_made_on_a_drawn_body_is_waited_for_and_is_no_failure() {
    for held in [1, A_GLANCE - 1, 2 * A_GLANCE] {
        let mut bench = Bench::at_rest();
        let shell = SessionOp::AddShell {
            target: bench.cut,
            thickness: len(0.001),
            open: None,
        };
        let before = bench.driver.session().doc().ids();
        bench.driver.app.perform_batch(vec![shell]);
        let now = bench.driver.session().doc().ids();
        let made = (now.iter()).find(|id| !before.contains(id));
        let made = *made.expect("the shell is made");
        let stands = [bench.cut, bench.block].into();
        bench.a_first_body(made, held, &stands);
    }
}

/// **A cut that an undo brings back is there at once**: its result is kept,
/// so nothing is worked out, and it is not marked.
///
/// *Red if* the undo has the cut worked out again, or says of a node that
/// is back that something stands in for it.
#[test]
fn a_cut_that_an_undo_brings_back_is_there_at_once() {
    let mut bench = Bench::at_rest();
    let (at_rest, shades) = (bench.drawn(), bench.shades());
    let delete = SessionOp::DeleteNode { node: bench.cut };
    bench.driver.app.perform_batch(vec![delete]);
    bench.driver.settle().expect("settles");
    let stands = &BTreeSet::from(bench.inputs) | &[bench.block].into();
    assert_eq!(bench.drawn()[0], stands, "the premise");
    bench.paced.hold(Some(bench.cut));
    bench.driver.app.perform_batch(vec![SessionOp::Undo]);
    for frame in 0..PAST_A_GLANCE {
        bench.frames(1);
        assert!(!bench.paced.stands(), "frame {frame}: it is worked out");
        assert!(!bench.says("in place of"), "frame {frame}");
        assert_eq!(bench.shades(), shades, "frame {frame}");
    }
    assert_eq!(bench.drawn(), at_rest);
}

/// **What the product holds keeps its shade while the product is worked
/// out**, and each held body is the whole of its place: a list is drawn as
/// what it holds, and what an owed body reads is not drawn beside it.
///
/// *Red if* an edit marks the bodies of a list as standing in for it, or
/// draws what a held body is made of beside it.
#[test]
fn what_the_product_holds_keeps_its_shade_while_it_is_worked_out() {
    let mut bench = Bench::at_rest();
    for node in [bench.cut, bench.block] {
        let add = SessionOp::AddToProduct { node, body: None };
        bench.driver.app.perform_batch(vec![add]);
        bench.driver.settle().expect("settles");
    }
    assert_eq!(
        bench.shades(),
        [0].into(),
        "the premise: all in the product"
    );
    // The copies in the world: the cut is not drawn, being the one of them's.
    let at_rest = bench.drawn()[0].clone();
    assert!(!at_rest.contains(&bench.cut), "the premise: a chain");
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    for frame in 0..2 * A_GLANCE {
        bench.frames(1);
        let [drawn, held] = bench.drawn();
        assert_eq!(&drawn | &held, at_rest, "frame {frame}");
        let plain: BTreeSet<_> = bench.shades().iter().map(|f| f & !FADED).collect();
        assert_eq!(plain, [0].into(), "frame {frame}");
        assert!(!bench.says("in place of"), "frame {frame}");
    }
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert_eq!(bench.shades(), [0].into());
}

mod around_a_landing;
mod every_frame;
mod graph_kept;
mod loft;
mod older_run;
mod pivot;
mod place_by_place;
mod which_run;
