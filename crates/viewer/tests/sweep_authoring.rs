//! **A sweep authored through the session's ops alone**: a path drawn
//! step by step in the profile editor's door, a profile, the sweep tool's
//! two picks, one commit, and the sweep's own numbers edited afterwards —
//! read off a copy that stands moved and turned in the world, so a body
//! drawn in the wrong frame is seen.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use crate::common;

use common::session_insert;
use pncad::document::{
    Coord, Doc, Formula, LoopProgram, Node, NodeErrorKind, PathSweepRefusal, RecipeNodeId, SlotId,
    StepArg, TargetAxis,
};
use pncad::geom_core::{Point2, Tol};
use pncad::profile::{Step, Target};
use viewer::props::SlotValue;
use viewer::seats::{Seat, SeatError};
use viewer::session::{DocSession, Refusal, Selection, SessionOp};
use viewer::sketch;
use viewer::tools::{ToolKind, Tools};

fn start() -> Step<f64> {
    Step::At(Point2::new(0.0, 0.0))
}

fn line_to(x: f64, y: f64) -> Step<f64> {
    Step::LineTo(Target::Point(Point2::new(x, y)))
}

fn tangent_arc_to(x: f64, y: f64) -> Step<f64> {
    Step::TangentArcTo(Target::Point(Point2::new(x, y)))
}

/// The bend: 30 mm straight, a quarter turn left of radius 30 mm, and a
/// last leg `last` long.
fn bend(last: f64) -> Vec<Step<f64>> {
    vec![
        start(),
        line_to(0.03, 0.0),
        tangent_arc_to(0.06, 0.03),
        Step::ContinueTo(Target::Point(Point2::new(0.06, 0.03 + last))),
    ]
}

/// The section swept: 10 by 20 mm, centred on the profile's origin.
const SECTION: [f64; 2] = [0.01, 0.02];

/// The volume of [`SECTION`] swept along [`bend`]: its area by the
/// length its centre runs (Pappus).
fn bend_volume(last: f64) -> f64 {
    SECTION[0] * SECTION[1] * (0.03 + 0.03 * FRAC_PI_2 + last)
}

fn session(tol: Tol) -> DocSession {
    common::inline_without_door(Doc::empty_derived("sweep-authoring", tol), tol)
}

/// `path`'s program written over by `steps` through the profile editor's
/// op, every step it had kept where it stood.
fn write(session: &mut DocSession, path: RecipeNodeId, steps: &[Step<f64>]) {
    let doc = session.committed_doc();
    let base = sketch::held_written(doc, path).expect("the editor holds a path");
    let kept = base.kept_in_place();
    let ids = (0..steps.len())
        .map(|at| kept[0].get(at).copied().flatten())
        .collect();
    let out = session.perform(SessionOp::EditProfile {
        node: path,
        base,
        loops: vec![common::shape(steps)],
        ids: vec![ids],
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
}

/// A path of `steps`, drawn as a person draws one: its start, then each
/// further step added by a change of its own.
fn drawn_path(session: &mut DocSession, steps: &[Step<f64>]) -> RecipeNodeId {
    let path = session_insert(
        session,
        SessionOp::AddPath {
            chain: common::shape(&steps[..1]),
        },
    );
    session.pump();
    for end in 2..=steps.len() {
        write(session, path, &steps[..end]);
    }
    path
}

fn pick(tools: &mut Tools, session: &DocSession, node: RecipeNodeId) {
    let notices = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Node(node))],
    );
    assert!(notices.is_empty(), "the pick is taken: {notices:?}");
}

/// The sweep tool's commit over `profile` and `path`, picked in that
/// order.
fn swept(session: &mut DocSession, profile: RecipeNodeId, path: RecipeNodeId) -> RecipeNodeId {
    let mut tools = Tools::new();
    tools.open(ToolKind::Sweep);
    pick(&mut tools, session, profile);
    pick(&mut tools, session, path);
    let op = tools
        .sweep()
        .expect("the sweep tool is open")
        .op(common::ang(0.0))
        .expect("both seats are held");
    assert!(tools.commits_open_tool(&op), "the sweep is the tool's edit");
    let sweep = session_insert(session, op);
    session.pump();
    sweep
}

fn set(session: &mut DocSession, node: RecipeNodeId, slot: SlotId, value: f64) {
    let out = session.perform(SessionOp::SetSlot {
        node,
        slot,
        value: SlotValue::Continuous(value),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
}

fn failure(session: &DocSession, node: RecipeNodeId) -> &pncad::document::NodeError {
    session
        .evaluation()
        .expect("landed")
        .node_error(node)
        .unwrap_or_else(|| panic!("{node:?} fails"))
}

/// **A path is drawn, a profile is swept along it, and a leg and the
/// heading are edited after**, each by a session op, each one undo; read
/// off a copy turned a quarter about the world's z and moved.
///
/// Breaks if the path's plane or side is misread, if an edit of the path
/// does not reach the sweep, or if the body is drawn in another frame
/// than the profile's.
#[test]
fn a_path_is_drawn_swept_edited_and_undone_on_a_moved_copy() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let path = session_insert(
        &mut session,
        SessionOp::AddPath {
            chain: common::shape(&[start()]),
        },
    );
    session.pump();
    let run = session.evaluation().expect("landed");
    assert!(
        run.value(path).is_none() && run.unfinished(path),
        "a path with no leg is unfinished, and no failure"
    );
    let steps = bend(0.04);
    for end in 2..=steps.len() {
        write(&mut session, path, &steps[..end]);
        let run = session.evaluation().expect("landed");
        assert!(run.value(path).is_some(), "{end} steps end at a leg");
    }

    let profile = common::rectangle_in(&mut session, SECTION[0], SECTION[1]);
    let sweep = swept(&mut session, profile, path);
    let label = |doc: &Doc<_>| doc.label(sweep).map(|label| label.as_str().to_owned());
    assert_eq!(label(session.committed_doc()), None, "no label is proposed");
    assert!(matches!(
        session.committed_doc().node(sweep),
        Some(Node::Sweep { .. })
    ));

    // Stood in the world a quarter turn about z and moved: `(x, y, z)` of
    // the profile's frame is drawn at `(0.1 − y, x − 0.2, z + 0.3)`.
    let mut values = common::slides([0.1, -0.2, 0.3]);
    values.push((Coord::spin(TargetAxis::Z), common::ang(FRAC_PI_2)));
    let op = common::placed_with(&mut session, sweep, &values);
    let SessionOp::SetBundle {
        placement: copy, ..
    } = &op
    else {
        panic!("the editor writes a bundle: {op:?}")
    };
    let copy = *copy;
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let drawn = |session: &mut DocSession, lo: [f64; 3], hi: [f64; 3], last: f64, what: &str| {
        let [x, y, z] = [0, 1, 2].map(|i| (lo[i], hi[i]));
        common::drawn::assert_drawn(
            session,
            copy,
            [0.1 - y.1, x.0 - 0.2, z.0 + 0.3],
            [0.1 - y.0, x.1 - 0.2, z.1 + 0.3],
            bend_volume(last),
            what,
        );
    };
    let as_made = |session: &mut DocSession, what: &str| {
        drawn(
            session,
            [-0.005, -0.01, 0.0],
            [0.07, 0.01, 0.065],
            0.04,
            what,
        );
    };
    as_made(&mut session, "bent toward the profile's x");

    // The last leg, 20 mm longer.
    let end_y = SlotId::Profile {
        loop_: 0,
        step: 3,
        arg: StepArg::TargetY,
    };
    set(&mut session, path, end_y, 0.09);
    drawn(
        &mut session,
        [-0.005, -0.01, 0.0],
        [0.09, 0.01, 0.065],
        0.06,
        "a longer last leg",
    );
    // A quarter turn of the heading bends it toward the profile's y.
    set(&mut session, sweep, SlotId::Heading, FRAC_PI_2);
    drawn(
        &mut session,
        [-0.005, -0.01, 0.0],
        [0.005, 0.09, 0.07],
        0.06,
        "bent toward the profile's y",
    );

    for (what, last, hi_x) in [
        ("the heading undone", 0.06, 0.09),
        ("the leg undone", 0.04, 0.07),
    ] {
        session.perform(SessionOp::Undo);
        drawn(
            &mut session,
            [-0.005, -0.01, 0.0],
            [hi_x, 0.01, 0.065],
            last,
            what,
        );
    }
    as_made(&mut session, "as it was made");
}

/// **The sweep tool takes its two picks in either order**, routes each to
/// the seat whose kind it is, and withholds its commit by the seat still
/// open; opened on a selected path or profile, it holds that.
#[test]
fn the_sweep_tool_seats_each_pick_by_its_kind() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let path = drawn_path(&mut session, &bend(0.04));
    let other = drawn_path(&mut session, &bend(0.05));
    let profile = common::rectangle_in(&mut session, SECTION[0], SECTION[1]);
    let held = |tools: &Tools| {
        let seats = tools.sweep().expect("open").seats().clone();
        (seats.held(0), seats.held(1))
    };
    let waits = |tools: &Tools| tools.sweep().expect("open").op(common::ang(0.0)).err();

    let mut tools = Tools::new();
    tools.open(ToolKind::Sweep);
    assert_eq!(
        waits(&tools),
        Some(SeatError::Empty {
            seat: Seat::Profile
        })
    );
    pick(&mut tools, &session, path);
    assert_eq!(held(&tools), (None, Some(path)), "a path is the path");
    pick(&mut tools, &session, profile);
    assert_eq!(held(&tools), (Some(profile), Some(path)));
    pick(&mut tools, &session, other);
    assert_eq!(
        held(&tools),
        (Some(profile), Some(other)),
        "another path takes the first one's place"
    );

    for (on, want) in [(path, (None, Some(path))), (profile, (Some(profile), None))] {
        let mut tools = Tools::new();
        tools.open_on(ToolKind::Sweep, &Selection::Node(on));
        let _ = tools.feed(
            session.committed_doc(),
            Err(viewer::pickcache::NotIndexed::Absent),
            &[],
        );
        assert_eq!(held(&tools), want, "opened on {on:?}");
    }
}

/// **What the kernel refuses of a sweep is said in its words, on the
/// sweep**: a section that reaches across a corner's axis, which a fillet
/// past its reach turns clear, and a path that doubles back at a cusp.
/// The path and the profile stand.
#[test]
fn a_sweep_the_path_cannot_carry_refuses_in_the_kernels_words() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let corner = [start(), line_to(0.03, 0.0), line_to(0.03, 0.04)];
    let path = drawn_path(&mut session, &corner);
    let profile = common::rectangle_in(&mut session, SECTION[0], SECTION[1]);
    let sweep = swept(&mut session, profile, path);
    let error = failure(&session, sweep);
    assert!(
        matches!(
            &error.kind,
            NodeErrorKind::PathSweep(PathSweepRefusal::Corner { after: 0, .. })
        ),
        "{:?}",
        error.kind
    );
    assert!(
        error
            .kind
            .to_string()
            .contains("round the corner with fillet(r)"),
        "{}",
        error.kind
    );

    // The recourse, taken in the path's own editor.
    let rounded = [
        start(),
        Step::Angle(0.0),
        Step::Fillet { radius: 0.01 },
        Step::Angle(FRAC_PI_2),
        Step::FarEndTo(Point2::new(0.03, 0.04)),
    ];
    write(&mut session, path, &rounded);
    let run = session.evaluation().expect("landed");
    assert!(
        run.value(sweep).is_some(),
        "rounded past the section's reach: {:?}",
        run.node_error(sweep)
    );
    let want = SECTION[0] * SECTION[1] * (0.02 + 0.01 * FRAC_PI_2 + 0.03);
    let got = common::body_volume(&mut session, sweep, tol);
    assert!(common::near(got, want), "{got}, want {want}");

    let cusp = [
        start(),
        line_to(0.03, 0.0),
        Step::Cusp,
        Step::TangentArcTo(Target::Point(Point2::new(0.0, 0.02))),
    ];
    let path = drawn_path(&mut session, &cusp);
    let sweep = swept(&mut session, profile, path);
    let error = failure(&session, sweep);
    assert!(
        matches!(
            &error.kind,
            NodeErrorKind::PathSweep(PathSweepRefusal::Cusp { leg: 1 })
        ),
        "{:?}",
        error.kind
    );
}

/// **The doors take a profile for the profile and a path for the path**,
/// refuse the other way round by kind, and refuse a path that is a whole
/// loop's program or that closes, in the kernel's words; the profile
/// editor's door writes a path and refuses a node written in no steps.
#[test]
fn the_path_and_sweep_doors_refuse_by_kind_and_in_the_kernels_words() {
    use viewer::session::NodeKindWanted;
    let tol = Tol::witness();
    let mut session = session(tol);
    let path = drawn_path(&mut session, &bend(0.04));
    let (profile, block) = common::box_in(&mut session, [0.01, 0.02, 0.01]);
    let heading = || common::ang(0.0);
    for (profile, path, wanted, refused) in [
        (path, path, NodeKindWanted::Profile, path),
        (profile, profile, NodeKindWanted::Path, profile),
        (block, path, NodeKindWanted::Profile, block),
    ] {
        let out = session.perform(SessionOp::AddSweep {
            profile,
            path,
            heading: heading(),
        });
        match out.refusal {
            Some(Refusal::WrongNodeKind {
                node, wanted: by, ..
            }) => assert_eq!((node.id(), by), (refused, wanted)),
            other => panic!("refused by kind: {other:?}"),
        }
    }
    let out = session.perform(SessionOp::AddPath {
        chain: common::circle_at([0.0, 0.0], 0.01),
    });
    assert!(
        matches!(out.refusal, Some(Refusal::Edit(_))),
        "a circle is no path: {:?}",
        out.refusal
    );

    // A chain that closes lands, and is a failure said as a path's.
    let closed = [
        start(),
        line_to(0.03, 0.0),
        line_to(0.03, 0.03),
        Step::LineTo(Target::Start),
    ];
    let loop_ = drawn_path(&mut session, &closed);
    let run = session.evaluation().expect("landed");
    assert!(!run.unfinished(loop_), "it went past its end");
    let said = failure(&session, loop_).kind.to_string();
    assert!(
        said.starts_with("the path closes on its start, and a path ends open"),
        "{said}"
    );
    // The editor's preview says the same of it, ahead of the run.
    let (preview, _) = sketch::drawn(
        (sketch::profile_plane(), sketch::ReadAs::Path),
        &[closed.to_vec()],
        tol,
        1.0e-4,
    );
    let preview = preview.expect("its legs draw");
    let hold = preview.hold().expect("refused").to_string();
    assert_eq!(hold, said, "the preview and the run say one thing");

    let base = pncad::document::ProfileProgram::<Formula> {
        loops: Vec::<LoopProgram<Formula>>::new(),
        ids: Vec::new(),
        on: None,
    };
    let out = session.perform(SessionOp::EditProfile {
        node: block,
        base,
        loops: Vec::new(),
        ids: Vec::new(),
    });
    assert!(
        matches!(out.refusal, Some(Refusal::WrongNodeKind { .. })),
        "an extrude is written in no steps: {:?}",
        out.refusal
    );
}

/// **A path's outline is drawn as its legs, open**: whole from its value,
/// as far as they go from what a failed one wrote, and in the editor's
/// preview, each the same polyline, with no line back to the start. An
/// arc's leg is among them.
#[test]
fn a_paths_outline_is_its_legs_and_no_line_back() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let steps = bend(0.04);
    let path = drawn_path(&mut session, &steps);
    let outline = |session: &DocSession, node| {
        let (doc, run) = session.landed_pair().expect("landed");
        let drawn = sketch::committed(doc, run, 1.0e-4, None);
        assert!(drawn.undrawn.is_empty());
        let mut of = drawn.drawn.into_iter().filter(|one| one.node == node);
        let one = of.next().expect("the path is drawn");
        assert!(of.next().is_none(), "once");
        one
    };
    let whole = outline(&session, path);
    assert!(matches!(whole.kind, sketch::OutlineDrawing::Path));
    let [legs] = &whole.loops[..] else {
        panic!("one chain")
    };
    assert_eq!(legs.vertices.len(), 4, "three legs");
    assert!(!legs.end.closes());
    let world = legs.drawn_on(&whole.plane);
    let (first, last) = (world[0], world[world.len() - 1]);
    assert!((first.x, first.y) == (0.0, 0.0) && (last.x, last.y) == (0.06, 0.07));

    let (preview, _) = sketch::drawn(
        (sketch::profile_plane(), sketch::ReadAs::Path),
        &[steps.clone()],
        tol,
        1.0e-4,
    );
    let preview = preview.expect("it draws");
    assert!(preview.hold().is_none(), "a whole path holds nothing");
    assert_eq!(preview.loops[0].points, legs.points);
    assert_eq!(
        preview.loops[0].legs(),
        Some(&[1, 2, 3][..]),
        "each leg is the step that drew it"
    );

    // Its last leg taken back on itself refuses; the legs before it stay.
    let mut broken = steps.clone();
    broken.push(Step::Turn(PI));
    broken.push(Step::Line(0.01));
    write(&mut session, path, &broken);
    assert!(session.evaluation().expect("landed").value(path).is_none());
    let cut = outline(&session, path);
    assert!(matches!(cut.kind, sketch::OutlineDrawing::StandIn(_)));
    assert_eq!(cut.loops[0].points, legs.points);
}
