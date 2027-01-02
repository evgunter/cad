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
    Coord, Doc, Formula, LoopEntry, Node, NodeErrorKind, PathSweepRefusal, RecipeNodeId, SlotId,
    StepArg, TargetAxis, ValuePayload,
};
use pncad::geom_core::{Point2, Tol};
use pncad::profile::{ArcData, ArcSide, Step, Target};
use viewer::props::SlotValue;
use viewer::seats::{Seat, SeatError};
use viewer::session::{DocSession, Refusal, Selection, SessionOp};
use viewer::sketch;
use viewer::tools::{ToolKind, Tools};

fn start() -> Step<f64> {
    Step::Start(Point2::new(0.0, 0.0))
}

fn line_to(x: f64, y: f64) -> Step<f64> {
    Step::LineTo(Target::Point(Point2::new(x, y)))
}

/// The bend: 30 mm straight, a quarter turn left of radius 30 mm, and a
/// last leg `last` long.
fn bend(last: f64) -> Vec<Step<f64>> {
    vec![
        start(),
        line_to(0.03, 0.0),
        Step::Tangent,
        Step::ArcTo(ArcData::End {
            target: Target::Point(Point2::new(0.06, 0.03)),
        }),
        Step::Tangent,
        Step::LineTo(Target::Point(Point2::new(0.06, 0.03 + last))),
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
    let out = session.perform(SessionOp::EditSteps {
        node: path,
        base,
        loops: vec![common::shape(steps).into()],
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
        let ends = !matches!(steps[end - 1], Step::Tangent);
        assert_eq!(run.value(path).is_some(), ends, "{end} steps");
        assert_eq!(run.unfinished(path), !ends, "{end} steps");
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
        step: 5,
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

/// **A path is asked of the bodies made along it what copy it is built
/// on**, as a profile is of its own: one swept to a body whose copy is
/// chamfered is built on that copy.
#[test]
fn a_path_is_built_on_the_copy_its_sweep_is_read_through() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let path = drawn_path(&mut session, &bend(0.04));
    let profile = common::rectangle_in(&mut session, SECTION[0], SECTION[1]);
    let sweep = swept(&mut session, profile, path);
    let copy = common::moved_to(&mut session, sweep, [0.1, 0.0, 0.0]);
    let on = |session: &DocSession, node| {
        viewer::world::built_on_copy(session.committed_doc(), node).map(|(copy, _)| copy)
    };
    assert_eq!(on(&session, path), None, "nothing is made of the copy yet");
    let edge = pncad::select::all_edges(session.evaluation().expect("landed"), copy).remove(0);
    session_insert(
        &mut session,
        SessionOp::AddChamfer {
            target: copy,
            distance: common::len(0.001),
            selection: vec![edge],
        },
    );
    assert_eq!(on(&session, path), Some(copy));
    assert_eq!(on(&session, profile), Some(copy), "as its profile is");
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
            .contains("\"continue smoothly\" (`tangent`) and \"arc\" (`arc_to`)"),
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
        Step::ArcTo(ArcData::End {
            target: Target::Point(Point2::new(0.0, 0.02)),
        }),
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

/// **An arc too tight for the section is said by its leg, its radius and
/// the section's reach**, on the side it bends to: 5 mm of the section
/// reach left and right of its origin, and 10 mm along the other axis,
/// which a quarter turn of the heading bends toward.
///
/// Red if the refusal is the revolve's, or the reach is read on another
/// side.
#[test]
fn a_bend_too_tight_for_the_section_names_its_radius_and_the_reach() {
    let tol = Tol::witness();
    for (turn, left) in [("left", 1.0), ("right", -1.0)] {
        let mut session = session(tol);
        let tight = [
            start(),
            line_to(0.03, 0.0),
            Step::Tangent,
            Step::ArcTo(ArcData::End {
                target: Target::Point(Point2::new(0.034, left * 0.004)),
            }),
        ];
        let path = drawn_path(&mut session, &tight);
        let profile = common::rectangle_in(&mut session, SECTION[0], SECTION[1]);
        let sweep = swept(&mut session, profile, path);
        // The sixth turn's reach is 10.60660171… mm, told rounded up: a radius
        // typed above what the sentence says is above the reach.
        for (heading, reach) in [
            (0.0, "0.005 m"),
            (FRAC_PI_2, "0.01 m"),
            (FRAC_PI_2 / 2.0, "0.0106066018 m"),
        ] {
            set(&mut session, sweep, SlotId::Heading, heading);
            let kind = &failure(&session, sweep).kind;
            assert!(
                matches!(
                    kind,
                    NodeErrorKind::PathSweep(PathSweepRefusal::Bend { leg: 1, .. })
                ),
                "{turn}: {kind:?}"
            );
            let said = kind.to_string();
            assert!(
                said.contains(&format!(
                    "Its radius is 0.004 m and has to be greater than {reach},"
                )) && !said.contains("axis"),
                "{turn}: {said}"
            );
        }
    }
}

/// An arc from `from` whose chord runs straight down, turning right by
/// `turn` at radius `r`.
fn downward([x, y]: [f64; 2], r: f64, turn: f64) -> Step<f64> {
    Step::ArcTo(ArcData::Bulge {
        target: Target::Point(Point2::new(x, y - 2.0 * r * libm::sin(turn / 2.0))),
        b: -libm::tan(turn / 4.0),
    })
}

/// The bend that `sweep`'s refusal offers, once its trial has answered.
fn bend_offered(session: &mut DocSession, sweep: RecipeNodeId) -> Option<viewer::recourse::Commit> {
    use viewer::recourse::{Failure, Offer, offers};
    let offered = session.tried_out(|session| {
        let current = session.whole_run().expect("landed");
        let ran = current.node(sweep).expect("the sweep's own failure");
        offers(Failure::Run(ran)).drawn
    });
    offered.into_iter().find_map(|offer| match offer {
        Offer::Commit(commit) if commit.label.starts_with("bend ") => Some(*commit),
        _ => None,
    })
}

fn press(session: &mut DocSession, op: SessionOp) {
    let pressed = session.perform(op);
    assert!(pressed.refusal.is_none(), "{:?}", pressed.refusal);
    session.pump();
}

/// The radius and the signed turn of each arc of `path`.
fn arcs(session: &DocSession, path: RecipeNodeId) -> Vec<(f64, f64)> {
    let run = session.evaluation().expect("landed");
    let Some(ValuePayload::Path(chain)) = run.value(path).map(|value| &value.payload) else {
        panic!("the path has a value")
    };
    { chain.chain.legs() }
        .filter_map(|leg| match leg.segment {
            pncad::profile::ConstructedSegment::Arc { arc, .. } => Some((arc.radius, arc.sweep)),
            _ => None,
        })
        .collect()
}

/// The steps of legs along `heading` (radians) from the origin, each of
/// `arcs` a radius and a signed turn that leaves the leg before it at a
/// corner of 20 degrees and is followed by a leg of 30 mm.
fn cornered(arcs: &[(f64, f64)]) -> Vec<Step<f64>> {
    let corner = PI / 9.0;
    let mut steps = vec![start(), line_to(0.03, 0.0)];
    let (mut from, mut heading) = ([0.03, 0.0], 0.0_f64);
    for &(r, turn) in arcs {
        let left = turn.signum();
        heading += left * corner;
        let chord = 2.0 * r * libm::sin(turn.abs() / 2.0);
        let along = heading + turn / 2.0;
        from = [
            from[0] + chord * libm::cos(along),
            from[1] + chord * libm::sin(along),
        ];
        steps.push(Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(from[0], from[1])),
            b: libm::tan(turn / 4.0),
        }));
        heading += turn;
        steps.extend([Step::Tangent, Step::Line(0.03)]);
        from = [
            from[0] + 0.03 * libm::cos(heading),
            from[1] + 0.03 * libm::sin(heading),
        ];
    }
    steps
}

/// What one press on an offered bend did ([`bent_by_one_press`]).
struct Pressed {
    /// What its button was called.
    label: String,
    /// Each arc's radius and signed turn after it.
    arcs: Vec<(f64, f64)>,
    /// The drawn leg that the sweep is still refused at.
    refused: Option<usize>,
}

/// `steps` swept by a section 10 mm square whose middle stands `side` to
/// the path's left, `driven` typed for the bulge of step `.0`: what the
/// offered bend is called, and once it is pressed, each arc's radius and
/// turn and the drawn leg that the sweep is refused at.
fn bent_by_one_press(
    steps: &[Step<f64>],
    side: f64,
    driven: Option<(u32, &str)>,
) -> Option<Pressed> {
    let tol = Tol::witness();
    let mut session = session(tol);
    let path = drawn_path(&mut session, steps);
    if let Some((step, text)) = driven {
        let slot = SlotId::Profile {
            loop_: 0,
            step,
            arg: StepArg::Bulge,
        };
        press(
            &mut session,
            SessionOp::SetSlotExpression {
                node: path,
                slot,
                text: text.to_owned(),
            },
        );
    }
    let section = SessionOp::AddProfile {
        loops: vec![common::rectangle_at([side, 0.0], 0.01, 0.01).into()],
    };
    let profile = session_insert(&mut session, section);
    session.pump();
    let sweep = swept(&mut session, profile, path);
    let commit = bend_offered(&mut session, sweep)?;
    press(&mut session, commit.op);
    common::assert_tried_before(&session, &commit.label);
    let left = session.evaluation().expect("landed").node_error(sweep);
    let left = left.map(|error| match &error.kind {
        NodeErrorKind::PathSweep(PathSweepRefusal::Corner { after, .. }) => after + 1,
        other => panic!("a corner: {other:?}"),
    });
    Some(Pressed {
        label: commit.label,
        arcs: arcs(&session, path),
        refused: left,
    })
}

/// **One press bends every corner that an arc makes, each arc as it was
/// drawn**, though each ends at a point that the bend before it moves the
/// path away from. An arc whose bend is too tight, and no other, is made
/// 20 mm; one that this does not help stays, with those after it, and the
/// ones before it are bent all the same. The label says each, and what is
/// refused next.
///
/// Red where a press reads a later arc after an earlier one has moved,
/// widens an arc by its radius alone, or is offered whole or not at all.
#[test]
fn one_press_bends_every_corner_that_an_arc_makes() {
    let (left, right) = (PI / 4.5, -PI / 4.5);
    let case = |what: &str,
                steps: &[Step<f64>],
                side: f64,
                driven,
                label: &str,
                bent: &[(f64, f64)],
                next: Option<usize>| {
        let pressed =
            bent_by_one_press(steps, side, driven).unwrap_or_else(|| panic!("{what}: offered"));
        let now = &pressed.arcs;
        assert_eq!(pressed.label, label, "{what}");
        assert_eq!(pressed.refused, next, "{what}");
        for (&(r, turn), &(radius, by)) in now.iter().zip(bent) {
            assert!((r - radius).abs() < 5.0e-6 * radius, "{what}: {now:?}");
            assert!((turn - by).abs() < 5.0e-7 * PI, "{what}: {now:?}");
        }
        assert!(now.len() >= bent.len(), "{what}: {now:?}");
    };
    let drawn = [(0.03, PI / 6.0), (0.0313, -PI / 5.0), (0.04, PI / 4.0)];
    let all = "bend all three corners smoothly";
    case("three", &cornered(&drawn), 0.0, None, all, &drawn, None);
    // Only a turn to the section's side needs a radius: the wider arc gives
    // way here, and the tighter one keeps its own.
    case(
        "one of two too tight, and not the tighter",
        &cornered(&[(0.012, right), (0.006, left)]),
        -0.01,
        None,
        "bend both corners smoothly, one at a radius of 0.02 m",
        &[(0.02, right), (0.006, left)],
        None,
    );
    // The section reaches 25 mm, past what 20 helps.
    case(
        "a later one that nothing helps",
        &cornered(&[(0.05, left), (0.004, left)]),
        0.02,
        None,
        "bend smoothly there: another stays refused",
        &[(0.05, left)],
        Some(3),
    );
    let mut turned = cornered(&[(0.03, left), (0.03, left)]);
    turned.extend([Step::Turn(0.5), Step::Line(0.05)]);
    case(
        "two, and a turn of the author's own",
        &turned,
        0.0,
        None,
        "bend two corners smoothly: another stays refused",
        &[(0.03, left), (0.03, left)],
        Some(5),
    );
    case(
        "two, the second on an expression",
        &cornered(&drawn[..2]),
        0.0,
        Some((5, "0.1 - 0.25")),
        "bend smoothly there: another stays refused",
        &drawn[..1],
        Some(3),
    );
    // Drawn, the line turns left off the arc, clear of a section to the
    // right; the arc's end moves, and it turns right.
    let mut on = cornered(&[(0.03, -PI / 6.0)]);
    on.truncate(3);
    let Some(Step::ArcTo(ArcData::Bulge {
        target: Target::Point(end),
        ..
    })) = on.last().copied()
    else {
        unreachable!("the arc")
    };
    let heading = -PI / 9.0 - PI / 6.0 + PI / 18.0;
    on.push(line_to(
        end.x + 0.04 * libm::cos(heading),
        end.y + 0.04 * libm::sin(heading),
    ));
    case(
        "a line that was clear",
        &on,
        -0.01,
        None,
        "bend smoothly there: leg 3 is refused next",
        &[(0.03, -PI / 6.0)],
        Some(2),
    );
    // Bent too, the second arc would leave its run's typed point off the
    // run's line, and the path itself would refuse.
    let mut straight = cornered(&[(0.03, left)]);
    let Some(Step::ArcTo(ArcData::Bulge {
        target: Target::Point(first),
        ..
    })) = straight.get(2).copied()
    else {
        unreachable!("the arc")
    };
    straight.truncate(3);
    let typed = [first.x + 0.03, first.y + 0.05];
    let run = libm::atan2(0.05, 0.03);
    let chord = 2.0 * 0.04 * libm::sin(left / 2.0);
    let (leaves, arrives) = (run + PI / 9.0, run + PI / 9.0 + left);
    let end = [
        typed[0] + chord * libm::cos(leaves + left / 2.0),
        typed[1] + chord * libm::sin(leaves + left / 2.0),
    ];
    straight.extend([
        line_to(typed[0], typed[1]),
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(end[0], end[1])),
            b: libm::tan(left / 4.0),
        }),
        Step::Tangent,
        Step::LineTo(Target::Point(Point2::new(
            end[0] + 0.05 * libm::cos(arrives),
            end[1] + 0.05 * libm::sin(arrives),
        ))),
    ]);
    case(
        "a later one whose bend breaks the path",
        &straight,
        0.0,
        None,
        "bend smoothly there: another stays refused",
        &[(0.03, left), (0.04, left)],
        Some(2),
    );
    // Nothing helps the first.
    let reached = cornered(&[(0.004, left), (0.05, left)]);
    assert!(bent_by_one_press(&reached, 0.02, None).is_none());
}

/// **The bend offered at an arc's corner is the arc's**: its radius, its
/// side and its turn, here 60 degrees to the right at 31.3 mm; one of 4 mm,
/// too tight for the section, keeps its side and its turn at 20 mm, and the
/// label says that radius. A corner turned by a step of its own before the
/// arc is that step's, and offers none, and so does an arc that an
/// expression drives.
#[test]
fn a_bend_offered_at_a_corner_keeps_the_arcs_side_and_turn() {
    use viewer::recourse::BEND_HERE;
    let tol = Tol::witness();
    let mut session = session(tol);
    let sixth = PI / 3.0;
    let cornered = |r: f64| [start(), line_to(0.03, 0.0), downward([0.03, 0.0], r, sixth)];
    let path = drawn_path(&mut session, &cornered(0.0313));
    let profile = common::rectangle_in(&mut session, SECTION[0], SECTION[1]);
    let sweep = swept(&mut session, profile, path);
    let wider = format!("{BEND_HERE} at a radius of 0.02 m");
    for (radius, bent, label) in [(0.0313, 0.0313, BEND_HERE), (0.004, 0.02, wider.as_str())] {
        write(&mut session, path, &cornered(radius));
        let commit = bend_offered(&mut session, sweep).expect("the bend clears it");
        assert_eq!(commit.label, label);
        assert!(
            commit
                .hover
                .is_some_and(|says| says.contains("its end moves")),
            "{:?}",
            commit.hover
        );
        press(&mut session, commit.op);
        common::assert_tried_before(&session, label);
        let run = session.evaluation().expect("landed");
        assert!(run.value(sweep).is_some(), "{:?}", run.node_error(sweep));
        let [(r, turn)] = arcs(&session, path)[..] else {
            panic!("one arc")
        };
        // To six figures: a turn of 60 degrees is no round number of `pi rad`.
        assert!((r - bent).abs() < 5.0e-6 * bent, "{radius}: {r}");
        assert!((turn + sixth).abs() < 5.0e-7 * PI, "{radius}: {turn}");
    }

    write(&mut session, path, &cornered(0.0313));
    assert!(bend_offered(&mut session, sweep).is_some(), "the premise");
    let slot = SlotId::Profile {
        loop_: 0,
        step: 2,
        arg: StepArg::Bulge,
    };
    let driven = session.perform(SessionOp::SetSlotExpression {
        node: path,
        slot,
        text: "0.1 - 0.4".to_owned(),
    });
    assert!(driven.refusal.is_none(), "{:?}", driven.refusal);
    session.pump();
    assert!(
        bend_offered(&mut session, sweep).is_none(),
        "an expression drives the arc"
    );

    let turned = [
        start(),
        line_to(0.03, 0.0),
        Step::Turn(-FRAC_PI_2 / 2.0),
        Step::ArcTo(ArcData::Sweep {
            r: 0.05,
            side: ArcSide::Right,
            angle: FRAC_PI_2,
        }),
    ];
    write(&mut session, path, &turned);
    assert!(
        matches!(
            &failure(&session, sweep).kind,
            NodeErrorKind::PathSweep(PathSweepRefusal::Corner { after: 0, .. })
        ),
        "the premise"
    );
    assert!(
        bend_offered(&mut session, sweep).is_none(),
        "the turn's corner"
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
        loops: Vec::<LoopEntry<Formula>>::new(),
        ids: Vec::new(),
        on: None,
    };
    let out = session.perform(SessionOp::EditSteps {
        node: block,
        base,
        loops: Vec::new(),
        ids: Vec::new(),
    });
    assert!(
        matches!(out.refusal, Some(Refusal::NoSteps { .. })),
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
    assert!(matches!(
        whole.kind,
        sketch::OutlineDrawing::Whole(sketch::ReadAs::Path)
    ));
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
        std::slice::from_ref(&steps),
        tol,
        1.0e-4,
    );
    let preview = preview.expect("it draws");
    assert!(preview.hold().is_none(), "a whole path holds nothing");
    assert_eq!(preview.loops[0].points, legs.points);
    assert_eq!(
        preview.loops[0].legs(),
        Some(&[1, 3, 5][..]),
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
    // The editor's preview refuses it too, and names no loop.
    let (preview, _) = sketch::drawn(
        (sketch::profile_plane(), sketch::ReadAs::Path),
        std::slice::from_ref(&broken),
        tol,
        1.0e-4,
    );
    let preview = preview.expect("its legs draw");
    let said = preview.hold().expect("refused").to_string();
    assert!(
        said.starts_with("the path ") && !said.contains("loop 0"),
        "{said}"
    );
}

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_sweep_by_the_window_here,
    absent = "coverage of the sweep made by the window",
);

/// The same, by the window: what a person who has never seen the tool
/// presses.
#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use pncad::document::{Node, RecipeNodeId};
    use viewer::app::drive::Driver;
    use viewer::tools::ToolKind;

    fn empty(label: &str) -> Driver {
        let mut d = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        d
    }

    fn nth(d: &mut Driver, label: &str, nth: usize) {
        d.click(label, nth)
            .unwrap_or_else(|why| panic!("{label:?} clicked: {why}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn click(d: &mut Driver, label: &str) {
        nth(d, label, 0);
    }

    fn type_in(d: &mut Driver, text: &str) {
        d.type_text(text).expect("typed");
        d.key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("entered");
        d.settle().expect("settles");
    }

    fn the_one(
        d: &Driver,
        wanted: fn(&Node<pncad::document::ProfileProgram>) -> bool,
    ) -> RecipeNodeId {
        let doc = d.session().doc();
        let found: Vec<_> = (doc.ids().into_iter())
            .filter(|&id| doc.node(id).is_some_and(wanted))
            .collect();
        let [one] = found[..] else {
            panic!("one: {found:?}\n{}", d.dump())
        };
        one
    }

    /// Whether the control reading `label` can be pressed.
    fn live(d: &mut Driver, label: &str) -> bool {
        let at = d
            .find(label, 0)
            .unwrap_or_else(|why| panic!("{why}\n{}", d.dump()));
        d.pressable(label, at).is_ok()
    }

    /// **From an empty document to a swept body by the window alone**: a
    /// path of a line, a tangent arc and a line, a rectangle, the sweep
    /// tool opened on it and the path clicked in the graph; the heading
    /// typed where the commit leaves the keyboard; a leg typed over in the
    /// path's own editor; and the path's rows offering nothing that would
    /// close it, no loop to add and none to remove.
    #[test]
    fn a_first_sweep_is_made_by_the_window_alone() {
        let mut d = empty("sweep-by-the-window");
        click(&mut d, "Add");
        click(&mut d, "New path");
        for absent in ["Add rectangle loop", "Remove loop", "New path"] {
            assert!(!d.shows(absent), "{absent:?}: {}", d.dump());
        }
        assert!(d.shows("unfinished"), "{}", d.dump());
        click(&mut d, "Add step");
        type_in(&mut d, "0.04");
        nth(&mut d, "☰", 1);
        click(&mut d, "Insert step after");
        click(&mut d, "pick a verb");
        for closes in [
            "circle",
            "split circle",
            "rectangle",
            "close with the fillet",
        ] {
            assert!(!live(&mut d, closes), "{closes:?} closes a path");
        }
        click(&mut d, "continue smoothly");
        click(&mut d, "Add step");
        click(&mut d, "sweep");
        click(&mut d, "end");
        nth(&mut d, "point", 1);
        assert!(!live(&mut d, "Start (close)"), "{}", d.dump());
        d.key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("the menu closes");
        d.settle().expect("settles");
        click(&mut d, "Add step");
        assert!(d.shows("3 leg(s), drawn in the viewport"), "{}", d.dump());
        assert!(!d.shows("unfinished"), "{}", d.dump());

        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add rectangle loop");
        click(&mut d, "Sweep…");
        assert!(!live(&mut d, &ToolKind::Sweep.commit()), "no path yet");
        assert!(d.shows("no path picked yet"), "{}", d.dump());
        click(&mut d, "Path 1");
        click(&mut d, &ToolKind::Sweep.commit());
        let sweep = the_one(&d, |node| matches!(node, Node::Sweep { .. }));
        let built = |d: &Driver| {
            let run = d.session().evaluation().expect("landed");
            assert!(run.value(sweep).is_some(), "{:?}", run.node_error(sweep));
        };
        built(&d);
        assert_eq!(
            d.session().selection().node(d.session().doc()),
            Some(sweep),
            "the sweep is selected"
        );
        type_in(&mut d, "0.5");
        assert!(d.shows("0.5 pi rad"), "the heading: {}", d.dump());
        built(&d);

        let before = common::drawn::bounds(&points(&d, sweep));
        click(&mut d, "Path 1");
        click(&mut d, "0.04 m");
        type_in(&mut d, "0.05");
        built(&d);
        let after = common::drawn::bounds(&points(&d, sweep));
        assert_ne!(before, after, "the edited leg moves the body");
    }

    /// The path just written, swept by the loop `shape` adds to a new
    /// profile at the values it opens with; answers the sweep.
    fn swept_by_presses(d: &mut Driver, shape: &str) -> RecipeNodeId {
        click(d, "Add");
        click(d, "New profile");
        click(d, shape);
        click(d, "Sweep…");
        click(d, "Path 1");
        click(d, &ToolKind::Sweep.commit());
        the_one(d, |node| matches!(node, Node::Sweep { .. }))
    }

    /// The sweep `sweep` built, `what`.
    fn built(d: &Driver, sweep: RecipeNodeId, what: &str) {
        let run = d.session().evaluation().expect("landed");
        assert!(
            run.value(sweep).is_some(),
            "{what}: {:?}\n{}",
            run.node_error(sweep).map(|error| error.kind.to_string()),
            d.dump()
        );
    }

    /// The radius and the signed sweep of the path's arcs.
    fn arcs(d: &Driver) -> Vec<(f64, f64)> {
        let path = the_one(d, |node| matches!(node, Node::Path(_)));
        let run = d.session().evaluation().expect("landed");
        let Some(pncad::document::ValuePayload::Path(chain)) =
            run.value(path).map(|value| &value.payload)
        else {
            panic!("the path has a value: {}", d.dump())
        };
        chain
            .chain
            .legs()
            .filter_map(|leg| match leg.segment {
                pncad::profile::ConstructedSegment::Arc { arc, .. } => {
                    Some((arc.radius, arc.sweep))
                }
                _ => None,
            })
            .collect()
    }

    /// A row added after row `row`, its verb picked.
    fn insert_after(d: &mut Driver, row: usize, verb: &str) {
        nth(d, "☰", row);
        click(d, "Insert step after");
        click(d, "pick a verb");
        click(d, verb);
    }

    fn new_path(d: &mut Driver, steps: usize) {
        click(d, "Add");
        click(d, "New path");
        for _ in 0..steps {
            click(d, "Add step");
        }
    }

    /// **A path bent by presses alone, every number the one it opens
    /// with, sweeps** a rectangle and a circle: a leg, on smoothly, the arc
    /// that `Add step` writes there or the one known by its end, and a
    /// leg out of it. The bend is a quarter turn at twice the first leg.
    ///
    /// Red where a default bend is tighter than a default section reaches,
    /// or where the leg after it does not go on from it.
    #[test]
    fn a_path_bent_by_presses_alone_is_swept() {
        for shape in ["Add rectangle loop", "Add circle loop"] {
            for by_its_end in [false, true] {
                let mut d = empty("bent-by-presses");
                new_path(&mut d, 1);
                insert_after(&mut d, 1, "continue smoothly");
                let before = steps(&d);
                click(&mut d, "Add step");
                assert_eq!(steps(&d), before + 1, "the arc alone: {}", d.dump());
                if by_its_end {
                    click(&mut d, "sweep");
                    click(&mut d, "end");
                }
                click(&mut d, "Add step");
                assert!(d.shows("3 leg(s), drawn in the viewport"), "{}", d.dump());
                let sweep = swept_by_presses(&mut d, shape);
                built(&d, sweep, &format!("{shape}, by its end {by_its_end}"));
                let [(radius, turn)] = arcs(&d)[..] else {
                    panic!("one bend: {}", d.dump())
                };
                assert!((radius - 0.02).abs() < 1.0e-12, "{radius}");
                assert!(
                    (turn - core::f64::consts::FRAC_PI_2).abs() < 1.0e-9,
                    "{turn}"
                );
            }
        }
    }

    /// **Each leg of the pipe that three presses make can be turned after
    /// it is swept, and the legs after it go along**: the first by the
    /// point it ends at, a later one by going on smoothly into an arc. A
    /// longer first leg moves the later ones too.
    ///
    /// Red where a later leg stands at a point of its own, which the
    /// turned one does not reach.
    #[test]
    fn a_turn_typed_into_each_leg_of_the_swept_pipe_carries_the_rest() {
        let mut d = empty("turned-after");
        new_path(&mut d, 3);
        assert!(arcs(&d).is_empty(), "the premise: straight");
        let sweep = swept_by_presses(&mut d, "Add rectangle loop");
        built(&d, sweep, "straight");
        click(&mut d, "Path 1");
        // The first leg's end: its y, then its x.
        nth(&mut d, "0 m", 2);
        type_in(&mut d, "0.01");
        built(&d, sweep, "the first leg turned");
        // The scale bar reads so too.
        nth(&mut d, "0.01 m", 1);
        type_in(&mut d, "0.03");
        built(&d, sweep, "the first leg longer");
        // The second leg goes on smoothly already, so it can be the arc.
        click(&mut d, "line of length");
        click(&mut d, "arc");
        built(&d, sweep, "the second leg an arc");
        assert_eq!(arcs(&d).len(), 1, "{}", d.dump());
    }

    fn undo(d: &mut Driver) {
        d.key(egui::Key::Z, egui::Modifiers::COMMAND)
            .expect("undone");
        d.settle().expect("settles");
    }

    /// The steps of the document's one path.
    fn steps(d: &Driver) -> usize {
        let path = the_one(d, |node| matches!(node, Node::Path(_)));
        match d.session().doc().node(path) {
            Some(Node::Path(program)) => program.loops[0].authored_steps(),
            _ => unreachable!("the path"),
        }
    }

    /// **`Add step` takes a path straight on**: three presses are three runs
    /// along one line, the path stays open, and the pipe sweeps, for a
    /// rectangle and a circle. The last run's length has the keyboard, and
    /// one undo takes a run back whole.
    ///
    /// Red where a press at a leg's end writes a point, which turns a corner
    /// and closes the path at the third, or where a run is two edits.
    #[test]
    fn a_path_is_taken_straight_on_by_add_step_alone() {
        let runs = |d: &Driver| -> Vec<[f64; 2]> {
            let path = the_one(d, |node| matches!(node, Node::Path(_)));
            let run = d.session().evaluation().expect("landed");
            let Some(pncad::document::ValuePayload::Path(chain)) =
                run.value(path).map(|value| &value.payload)
            else {
                panic!("the path is open and has a value: {}", d.dump())
            };
            (chain.chain.legs())
                .map(|leg| {
                    assert!(
                        matches!(leg.segment, pncad::profile::ConstructedSegment::Line { .. }),
                        "{}",
                        d.dump()
                    );
                    [leg.to.x - leg.from.x, leg.to.y - leg.from.y]
                })
                .collect()
        };
        for shape in ["Add rectangle loop", "Add circle loop"] {
            let mut d = empty("straight-on");
            new_path(&mut d, 2);
            let before = steps(&d);
            click(&mut d, "Add step");
            assert_eq!(steps(&d), before + 2, "{}", d.dump());
            undo(&mut d);
            assert_eq!(steps(&d), before, "one undo: {}", d.dump());
            click(&mut d, "Add step");
            let straight = runs(&d);
            assert_eq!(straight.len(), 3, "{straight:?}");
            for [x, y] in &straight {
                assert!(
                    (x - 0.01).abs() < 1.0e-12 && y.abs() < 1.0e-12,
                    "{straight:?}"
                );
            }
            type_in(&mut d, "0.03");
            let typed = runs(&d);
            assert_eq!(typed[..2], straight[..2]);
            assert!((typed[2][0] - 0.03).abs() < 1.0e-12, "{typed:?}");
            let sweep = swept_by_presses(&mut d, shape);
            built(&d, sweep, shape);
        }
    }

    /// **A pipe is Add step, Add bend, Add step, Sweep**, for a rectangle
    /// and a circle. One undo takes the whole bend back; the first leg
    /// turned, and then longer, keeps the bend's radius and its turn; and a
    /// bend straight after a bend goes on round, the pipe with it.
    ///
    /// Red where the bend is two edits, or its arc ends at a point of its
    /// own.
    #[test]
    fn a_pipe_is_bent_by_its_own_button() {
        for shape in ["Add rectangle loop", "Add circle loop"] {
            let mut d = empty("a-bend-of-its-own");
            new_path(&mut d, 0);
            assert!(!live(&mut d, "Add bend"), "no leg to go on from yet");
            click(&mut d, "Add step");
            let before = steps(&d);
            click(&mut d, "Add bend");
            assert_eq!(steps(&d), before + 2, "{}", d.dump());
            undo(&mut d);
            assert_eq!(steps(&d), before, "one undo: {}", d.dump());
            click(&mut d, "Add bend");
            click(&mut d, "Add step");
            let sweep = swept_by_presses(&mut d, shape);
            built(&d, sweep, shape);
            let quarter = |d: &Driver, what: &str| {
                let [(radius, turn)] = arcs(d)[..] else {
                    panic!("one bend: {}", d.dump())
                };
                assert!((radius - 0.02).abs() < 1.0e-12, "{what}: {radius}");
                assert!(
                    (turn - core::f64::consts::FRAC_PI_2).abs() < 1.0e-9,
                    "{what}: {turn}"
                );
            };
            quarter(&d, "as pressed");
            click(&mut d, "Path 1");
            nth(&mut d, "0 m", 2);
            type_in(&mut d, "0.01");
            built(&d, sweep, "the first leg turned");
            quarter(&d, "the first leg turned");
            nth(&mut d, "0.01 m", 1);
            type_in(&mut d, "0.03");
            built(&d, sweep, "the first leg longer");
            quarter(&d, "the first leg longer");
            click(&mut d, "Add bend");
            built(&d, sweep, "a second bend");
            click(&mut d, "Add bend");
            built(&d, sweep, "a bend straight after a bend");
            assert_eq!(arcs(&d).len(), 3, "{}", d.dump());
        }
    }

    /// A path of one leg, and a bend of `radius` typed where the press
    /// leaves the keyboard.
    fn bent_at(d: &mut Driver, radius: f64) {
        new_path(d, 1);
        click(d, "Add bend");
        type_in(d, &radius.to_string());
        let [(drawn, _)] = arcs(d)[..] else {
            panic!("one bend: {}", d.dump())
        };
        assert!((drawn - radius).abs() < 1.0e-12, "{drawn}");
    }

    /// The sweep's refusal says `radius` and `reach` of a bend too tight, and
    /// no second radius; and it offers no press that bends a corner.
    #[track_caller]
    fn too_tight(d: &mut Driver, radius: &str, reach: &str) {
        let said = d.dump();
        for says in [
            "the bend at leg 2 is too tight for the section",
            &format!("Its radius is {radius} and has to be greater than {reach},"),
        ] {
            assert!(said.contains(says), "{says:?}: {said}");
        }
        assert!(!d.shows(viewer::recourse::BEND_HERE), "{said}");
    }

    /// **The bend's radius has the keyboard, and one too tight for the
    /// section is refused by its leg, radius and reach.**
    ///
    /// Red where the arc's own radius, a rounding off itself, is told as a
    /// second one.
    #[test]
    fn a_bends_radius_is_typed_where_the_press_leaves_the_keyboard() {
        let mut d = empty("a-bend-too-tight");
        bent_at(&mut d, 0.002);
        swept_by_presses(&mut d, "Add circle loop");
        too_tight(&mut d, "0.002 m", "0.005 m");
    }

    /// **A bend of 6.25 mm under a section that reaches 22.5 mm is refused
    /// as too tight, by those two numbers**, the section's radius typed
    /// after the sweep is made.
    #[test]
    fn a_section_grown_past_its_bend_is_refused_by_both_sizes() {
        let mut d = empty("a-section-past-its-bend");
        bent_at(&mut d, 0.00625);
        let sweep = swept_by_presses(&mut d, "Add circle loop");
        built(&d, sweep, "the premise");
        click(&mut d, "Profile 1");
        click(&mut d, "0.005 m");
        type_in(&mut d, "0.0225");
        too_tight(&mut d, "0.00625 m", "0.0225 m");
    }

    /// **A corner that an arc makes offers the bend**: an arc picked
    /// straight after a leg stops the sweep, one press puts a bend there,
    /// and one undo puts the arc back.
    ///
    /// Red where the press leaves the sweep refused, or takes more than one
    /// undo.
    #[test]
    fn a_corner_an_arc_makes_is_bent_by_one_press() {
        for shape in ["Add rectangle loop", "Add circle loop"] {
            let mut d = empty("a-corner-an-arc-makes");
            new_path(&mut d, 1);
            insert_after(&mut d, 1, "arc");
            let sweep = swept_by_presses(&mut d, shape);
            let failed = |d: &Driver| {
                let run = d.session().evaluation().expect("landed");
                run.value(sweep).is_none()
            };
            assert!(failed(&d), "the premise: {}", d.dump());
            let before = steps(&d);
            click(&mut d, viewer::recourse::BEND_HERE);
            built(&d, sweep, shape);
            assert_eq!(steps(&d), before + 1, "{}", d.dump());
            click(&mut d, "Path 1");
            for written in ["0.00625 m", "0.590334 pi rad"] {
                assert!(d.shows(written), "{written}: {}", d.dump());
            }
            undo(&mut d);
            assert!(failed(&d) && steps(&d) == before, "{}", d.dump());
        }
    }

    /// **A number that does not evaluate keeps the legs before it, and is
    /// said of a step of the path**: a path has no loops, whoever says
    /// what is wrong with it. The verbs that carry it on say nothing of
    /// closing one either.
    #[test]
    fn a_paths_bad_number_keeps_its_legs_and_names_no_loop() {
        let mut d = empty("bad-number");
        click(&mut d, "Add");
        click(&mut d, "New path");
        for _ in 0..3 {
            click(&mut d, "Add step");
        }
        let path = the_one(&d, |node| matches!(node, Node::Path(_)));
        let legs = |d: &Driver| {
            let (doc, run) = d.session().landed_pair().expect("landed");
            let drawn = viewer::sketch::committed(doc, run, 1.0e-4, None).drawn;
            let one = drawn.into_iter().find(|one| one.node == path);
            one.map_or(0, |one| one.loops[0].vertices.len() - 1)
        };
        assert_eq!(legs(&d), 3);
        // The last step's length, which has the keyboard.
        type_in(&mut d, "0.01 m/0");
        assert!(d.shows("Path 1 failed"), "{}", d.dump());
        assert_eq!(legs(&d), 2, "{}", d.dump());
        let said = d.dump();
        assert!(said.contains("step 5 · length"), "{said}");
        assert!(!said.contains("loop"), "{said}");
    }

    fn points(d: &Driver, node: RecipeNodeId) -> Vec<[f64; 3]> {
        let run = d.session().evaluation().expect("landed");
        let value = run.value(node).expect("built");
        let body = value.payload.one_body().flatten().expect("a body");
        crate::fixture::in_space(body)
            .points()
            .map(|(_, p)| p.to_array())
            .collect()
    }

    /// **An outline made with a tool open is shown**: the tool is left, so
    /// the new path's rows, and the new profile's, are what the pane
    /// edits. Red where the tool stays in front of what was made.
    #[test]
    fn a_new_outline_is_not_made_behind_the_open_tool() {
        for (made, shows) in [
            ("New path", "Add step"),
            ("New profile", "Add rectangle loop"),
        ] {
            let mut d = empty("outline-over-a-tool");
            click(&mut d, "Add");
            click(&mut d, &ToolKind::Sweep.button());
            assert!(d.shows(&ToolKind::Sweep.commit()), "the premise");
            click(&mut d, "Add");
            click(&mut d, made);
            assert!(d.shows(shows), "{made}: {}", d.dump());
            assert!(!d.shows(&ToolKind::Sweep.commit()), "{made}: {}", d.dump());
        }
    }
}
