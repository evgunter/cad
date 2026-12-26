//! **A click on an edge of the face a profile is drawn on takes the
//! edge's loop into the profile** (`SessionOp::TakeFaceLoop`): the face's
//! outline, or the hole through the edge. The profile then holds the loop
//! as the face has it, and no number of its own.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used, clippy::panic)]

use crate::common;
use common::{ang, inserted, len, session_insert};

use editor_core::names::{EntityKey, EntityRef, Entry};
use pncad::document::{
    Bodies, BodyRead, Dimension, Doc, FaceLoop, FaceLoopFault, FaceLoopKind, Formula, LoopProgram,
    Node, NodeErrorKind, Operand, Pose2Def, ProfileProgram, RecipeNodeId, SketchAxis,
};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName, SurfaceKind};
use pncad::select::{CurveKind, all_faces, edge_carrier_kind, face_carrier_kind};
use viewer::session::{
    DocSession, EdgeSelection, FaceLoopRefused, FaceSelection, Refusal, SessionOp,
};

/// The pipe's axis, off its sketch's origin, so that an elbow on its end
/// turns about the end's own `y`.
const ASIDE: f64 = 0.03;
/// The pipe's outer radius and its bore's.
const RADII: [f64; 2] = [0.01, 0.006];
/// The pipe's length.
const LONG: f64 = 0.02;

fn circle(radius: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [len(ASIDE), Formula::zero(Dimension::Length)],
        radius: len(radius),
    }
}

/// `loops` drawn free and swept `long` up.
fn raised(
    doc: &Doc<ProfileProgram>,
    loops: Vec<LoopProgram<Formula>>,
    long: f64,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let profile = ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
        ids: Vec::new(),
        on: None,
    };
    let (doc, profile) = inserted(doc, Node::Profile(profile), tol);
    let extrude = Node::Extrude {
        profile: profile.into(),
        distance: len(long),
        slide: pncad::document::straight(),
    };
    inserted(&doc, extrude, tol)
}

pub(crate) fn pipe(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let doc = Doc::empty_derived("face-loop-click", tol);
    raised(&doc, RADII.map(circle).into(), LONG, tol)
}

fn cap(node: RecipeNodeId, end: CapEnd) -> FaceSelection {
    let name = StableName {
        kind: EntityKind::Face,
        node,
        path: vec![RoleSeg::Cap(end)],
    };
    picked_face(node, name)
}

fn picked_face(node: RecipeNodeId, name: StableName) -> FaceSelection {
    FaceSelection {
        name,
        node,
        body: 0,
    }
}

/// The edges of `face`, loop by loop, its outline first, as clicks on
/// them pick them.
fn rims(session: &DocSession, face: &FaceSelection) -> Vec<Vec<EdgeSelection>> {
    let ev = session.evaluation().expect("landed");
    let table = ev.table_at(face.node).expect("a table");
    let value = ev.value(face.node).expect("a value");
    let body = value.payload.output_body(0).expect("one body").body();
    let Some(Entry::Unique(EntityRef {
        key: EntityKey::Face(key),
        ..
    })) = table.lookup(&face.name)
    else {
        panic!("{face:?} names no face")
    };
    let picked = |edge| {
        let key = EntityKey::Edge(edge);
        let name = table.name_of(&EntityRef { body: 0, key });
        EdgeSelection {
            name: name.expect("an edge is named").clone(),
            node: face.node,
            body: 0,
        }
    };
    let view = body.face(*key).expect("the face");
    (view.cycle_loops())
        .map(|(cycle, _)| cycle.sides().into_iter().map(|(_, e)| picked(e)).collect())
        .collect()
}

/// An empty profile drawn on `face`, as the form's commit leaves it.
fn drawn_on(session: &mut DocSession, face: FaceSelection) -> RecipeNodeId {
    let drawn = SessionOp::DrawOnFace {
        face,
        traced: Vec::new(),
        chains: Vec::new(),
    };
    let profile = session_insert(session, drawn);
    session.pump();
    profile
}

pub(crate) fn program(session: &DocSession, profile: RecipeNodeId) -> &ProfileProgram {
    let Some(Node::Profile(program)) = session.committed_doc().node(profile) else {
        panic!("a profile")
    };
    program
}

/// Which of the face's loops `profile` holds, in order: every loop it has
/// is one of the face's, and it holds no number.
pub(crate) fn held(session: &DocSession, profile: RecipeNodeId) -> Vec<FaceLoopKind> {
    let program = program(session, profile);
    let numbers = Node::Profile(program.clone()).own_slots();
    assert!(
        numbers.is_empty(),
        "the profile holds no number: {numbers:?}"
    );
    (program.loops.iter())
        .map(|entry| entry.of_face().expect("a loop of the face").kind())
        .collect()
}

fn take(profile: RecipeNodeId, edge: &EdgeSelection) -> SessionOp {
    SessionOp::TakeFaceLoop {
        profile,
        edge: edge.clone(),
    }
}

/// `op` writes nothing, and is refused for why it says.
fn refused(session: &mut DocSession, op: SessionOp) -> FaceLoopRefused {
    let before = session.history().len();
    let outcome = session.perform(op);
    assert!(outcome.committed.is_empty(), "{:?}", outcome.committed);
    assert_eq!(session.history().len(), before, "no undo step");
    match outcome.refusal {
        Some(Refusal::FaceLoop { why, .. }) => why,
        other => panic!("refused as a loop of the face: {other:?}"),
    }
}

/// **An elbow is drawn on a pipe's end by its two rims, clicked in either
/// order**: which loop is the outline is the face's to say and the check's
/// to find, never the order of the clicks. A second click on a rim, by
/// either of its arcs, is refused, however soon it follows the first, and
/// so is one on an edge of the pipe's other end, which is no click of the
/// gesture at all.
#[test]
fn a_pipes_two_rims_make_an_elbow_in_either_order() {
    let tol = Tol::witness();
    let (doc, pipe) = pipe(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let end = cap(pipe, CapEnd::End);
    let on_the_end = rims(&session, &end);
    let [outer, bore] = on_the_end.as_slice() else {
        panic!("an outline and a hole: {on_the_end:?}")
    };
    let elsewhere = rims(&session, &cap(pipe, CapEnd::Start))[0][0].clone();
    let (outline, hole) = (FaceLoopKind::Outline, FaceLoopKind::Hole);
    for (clicks, holds) in [
        ([outer, bore], [outline, hole]),
        ([bore, outer], [hole, outline]),
    ] {
        let profile = drawn_on(&mut session, end.clone());
        assert!(!session.takes_loop_at(profile, &elsewhere));
        assert!(matches!(
            refused(&mut session, take(profile, &elsewhere)),
            FaceLoopRefused::NotOnTheFace
        ));
        for (rim, kind) in clicks.into_iter().zip(holds) {
            let taken = session.perform(take(profile, &rim[0]));
            assert!(taken.refusal.is_none(), "{:?}", taken.refusal);
            assert_eq!(taken.committed.len(), 1, "one undo step");
            // Before any run answers the first.
            for edge in rim {
                assert!(session.takes_loop_at(profile, edge));
                let why = refused(&mut session, take(profile, edge));
                assert!(
                    matches!(why, FaceLoopRefused::Held(held) if held == kind),
                    "{why:?}"
                );
            }
            session.pump();
        }
        assert_eq!(held(&session, profile), holds);
        let elbow = session_insert(
            &mut session,
            SessionOp::AddRevolve {
                profile,
                axis: Pose2Def::moved(
                    SketchAxis::X,
                    [
                        Formula::zero(Dimension::Length),
                        Formula::zero(Dimension::Length),
                    ],
                    Formula::turn_over(4).expect("a quarter turn"),
                ),
                angle: ang(core::f64::consts::FRAC_PI_2),
            },
        );
        session.pump();
        let ev = session.evaluation().expect("landed");
        if let Some(error) = ev.node_error(elbow) {
            panic!("{clicks:?}: {}", error.kind);
        }
    }
}

/// **A loop taken keeps the loops drawn beside it**, their steps and the
/// numbers they are written in, so what names them goes on naming them.
#[test]
fn a_loop_taken_keeps_the_loops_drawn_beside_it() {
    let tol = Tol::witness();
    let (doc, pipe) = pipe(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let end = cap(pipe, CapEnd::End);
    let outer = rims(&session, &end)[0][0].clone();
    let drawn = SessionOp::DrawOnFace {
        face: end,
        traced: Vec::new(),
        chains: vec![common::rectangle_chain([ASIDE, 0.0], 0.001, 0.001)],
    };
    let profile = session_insert(&mut session, drawn);
    session.pump();
    let before = program(&session, profile).clone();
    let taken = session.perform(take(profile, &outer));
    assert!(taken.refusal.is_none(), "{:?}", taken.refusal);
    let after = program(&session, profile);
    assert_eq!(after.loops[..1], before.loops[..]);
    assert_eq!(after.ids[..1], before.ids[..]);
    assert_eq!(after.loops[1].of_face(), Some(&FaceLoop::Outline));
}

/// **The editor draws a face's loop as the last run did**, finding it by
/// its step wherever the run put it: in a profile that stands, where the
/// outline is canonical loop 0, and in one the run refused for a loop
/// drawn outside the face.
#[test]
fn the_last_run_answers_how_it_drew_a_faces_loop() {
    let tol = Tol::witness();
    for (at, stands) in [(ASIDE, true), (0.0, false)] {
        let (doc, pipe) = pipe(tol);
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let end = cap(pipe, CapEnd::End);
        let outer = rims(&session, &end)[0][0].clone();
        let drawn = SessionOp::DrawOnFace {
            face: end,
            traced: Vec::new(),
            chains: vec![common::rectangle_chain([at, 0.0], 0.001, 0.001)],
        };
        let profile = session_insert(&mut session, drawn);
        session.pump();
        let taken = session.perform(take(profile, &outer));
        assert!(taken.refusal.is_none(), "{:?}", taken.refusal);
        session.pump();
        let ids = program(&session, profile).ids.clone();
        let ran = session.landed_pair().expect("landed");
        assert_eq!(ran.1.value(profile).is_some(), stands);
        let of = |step| viewer::sketch::face_loop_drawing(ran, (profile, step), 1.0e-5);
        let outline = of(ids[1][0]).expect("the run drew it");
        assert!(outline.points.len() > 8, "{outline:?}");
        for [x, y] in &outline.points {
            let off = (x - ASIDE).hypot(*y);
            assert!((off - RADII[0]).abs() < 1.0e-9, "{outline:?}");
        }
        assert!(of(ids[0][0]).is_none(), "steps draw that one");
    }
}

/// **A loop with a side that no profile step draws is taken all the same**:
/// the click writes it, and the profile says at its own badge which curve
/// it cannot draw. The face is a cut through a bend beside its axis, whose
/// sides are spiric sections.
#[test]
fn a_loop_no_step_draws_is_written_and_refused_by_the_profile() {
    let tol = Tol::witness();
    let doc = Doc::empty_derived("face-loop-click-spiric", tol);
    let zero = || Formula::zero(Dimension::Length);
    let section = ProfileProgram {
        loops: vec![
            LoopProgram::CircleSplit {
                centre: [len(0.02), zero()],
                radius: len(0.005),
                n: 2,
                phase: ang(0.3),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    };
    let (doc, section) = inserted(&doc, Node::Profile(section), tol);
    let turn = Node::Revolve {
        profile: section.into(),
        axis: Pose2Def::moved(
            SketchAxis::X,
            [zero(), zero()],
            Formula::turn_over(4).expect("a quarter turn"),
        )
        .into(),
        angle: ang(core::f64::consts::FRAC_PI_2),
    };
    let (doc, ring) = inserted(&doc, turn, tol);
    let (doc, ring) = common::placed_read(&doc, Operand::output(ring, 0), tol);
    let square = LoopProgram::Rectangle {
        centre: [len(-0.047), zero()],
        width: len(0.1),
        height: len(0.1),
    };
    let (doc, slab) = raised(&doc, vec![square], 0.1, tol);
    let (doc, slab) = common::placed_at(&doc, slab, [0.0, 0.0, -0.05], tol);
    let cut = Node::Subtract {
        from: ring.into(),
        tool: Bodies::spelled(vec![BodyRead::plain(Operand::from(slab))]),
    };
    let (doc, cut) = inserted(&doc, cut, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let ev = session.evaluation().expect("landed");
    if let Some(error) = ev.node_error(cut) {
        panic!("the premise, the ring is cut: {}", error.kind);
    }
    let flat = (all_faces(ev, cut).into_iter())
        .find(|face| {
            face_carrier_kind(ev, cut, face) == Ok(SurfaceKind::Plane)
                && rims(&session, &picked_face(cut, face.clone()))[0]
                    .iter()
                    .all(|side| edge_carrier_kind(ev, cut, &side.name) == Ok(CurveKind::Spiric))
        })
        .expect("the cut's face");
    let end = picked_face(cut, flat);
    let side = rims(&session, &end)[0][0].clone();
    let profile = drawn_on(&mut session, end);
    let taken = session.perform(take(profile, &side));
    assert!(taken.refusal.is_none(), "{:?}", taken.refusal);
    session.pump();
    assert_eq!(held(&session, profile), [FaceLoopKind::Outline]);
    let ev = session.evaluation().expect("landed");
    match ev.node_error(profile).map(|error| &error.kind) {
        Some(NodeErrorKind::FaceLoop(refusal)) => assert_eq!(
            refusal.fault,
            FaceLoopFault::Curve {
                kind: CurveKind::Spiric
            }
        ),
        other => panic!("the profile says which curve: {other:?}"),
    }
}

/// The gesture, clicked in the window.
#[cfg(feature = "app")]
mod driven {
    use super::{ASIDE, LONG, RADII, held, pipe, program};
    use crate::common;
    use eframe::egui;
    use pncad::document::{FaceLoop, FaceLoopKind, Node, RecipeNodeId, SketchAxis};
    use pncad::geom_core::Point3;
    use viewer::app::drive::Driver;
    use viewer::axispick::NoTurn;
    use viewer::session::Selection;

    fn click_point(d: &mut Driver, at: [f64; 3]) {
        let at = d
            .at_point(Point3::new(at[0], at[1], at[2]))
            .expect("in view");
        d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
    }

    /// The point of the circle of `radius` about the pipe's axis, at
    /// height `z`, that is nearest the eye.
    fn facing(d: &Driver, radius: f64, z: f64) -> [f64; 3] {
        let eye = d.camera().eye();
        let (x, y) = (eye.x - ASIDE, eye.y);
        let off = x.hypot(y);
        [ASIDE + radius * x / off, radius * y / off, z]
    }

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|why| panic!("{label:?} clicked: {why}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    /// The pipe, and an empty profile made on its end by the form, which
    /// is selected.
    fn sketching_on_the_end(label: &str) -> (Driver, RecipeNodeId) {
        let tol = pncad::tolerance::witness();
        let (doc, made) = pipe(tol);
        let (doc, _) = common::placed(&doc, made, tol);
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut d = Driver::start_on(prefs, tol, Some(doc)).expect("the app starts");
        d.resize(egui::vec2(1280.0, 800.0));
        d.settle().expect("settles");
        click(&mut d, "Add");
        click(&mut d, "New profile on a face…");
        let between = facing(&d, f64::midpoint(RADII[0], RADII[1]), LONG);
        click_point(&mut d, between);
        click(&mut d, "New profile on a face");
        let Selection::Node(profile) = *d.session().selection() else {
            panic!("the new profile is selected: {}", d.dump())
        };
        assert!(program(d.session(), profile).loops.is_empty());
        (d, profile)
    }

    /// **A number typed and left by the click on a rim is kept**: it lands
    /// before the loop does, so the loop is added to the profile as the
    /// person had it.
    #[test]
    fn a_number_left_by_the_click_lands_before_the_loop() {
        let (mut d, profile) = sketching_on_the_end("face-loop-click-field");
        click(&mut d, "Add circle loop");
        let screen = d.screen();
        let label = (screen.iter())
            .filter(|landed| landed.text.trim() == "radius =")
            .find_map(|landed| landed.visible())
            .unwrap_or_else(|| panic!("a radius: {}", d.dump()));
        let field = (screen.iter())
            .filter_map(|landed| landed.visible())
            .filter(|at| {
                (at.center().y - label.center().y).abs() < 3.0 && at.left() >= label.right()
            })
            .min_by(|a, b| a.left().total_cmp(&b.left()))
            .expect("its field")
            .center();
        d.click_at(
            field,
            egui::PointerButton::Primary,
            egui::Modifiers::NONE,
            1,
        )
        .expect("clicked");
        d.key(egui::Key::A, egui::Modifiers::COMMAND)
            .expect("all of it");
        d.type_text("2.5 mm").expect("typed");
        let outer = facing(&d, RADII[0], LONG);
        click_point(&mut d, outer);
        let held = program(d.session(), profile);
        assert_eq!(held.loops.len(), 2, "{}", d.dump());
        assert_eq!(held.loops[1].of_face(), Some(&FaceLoop::Outline));
        let Some(&radius) = held.loops[0].carrier_radius() else {
            panic!("a circle")
        };
        let radius = format!(
            "{:?}",
            d.session().committed_doc().nominal_env().binding(radius)
        );
        assert!(radius.contains("value: 0.0025"), "{radius}");
    }

    /// **An elbow, clicked**: New profile on a face on the pipe's end, the
    /// outer rim, the bore's, Revolve. The profile stays selected and its
    /// editor open as the rims are taken, and a rim clicked again is said
    /// to be held. An edge of the pipe's far end, clicked in the same
    /// state, is selected, as an edge is with any other node selected.
    #[test]
    fn an_elbow_is_clicked_on_a_pipes_end() {
        let (mut d, profile) = sketching_on_the_end("face-loop-click");

        let far = facing(&d, RADII[0], 0.0);
        click_point(&mut d, far);
        assert!(
            matches!(d.session().selection(), Selection::Edge(_)),
            "an edge of the far end is selected: {:?}",
            d.session().selection()
        );
        assert!(program(d.session(), profile).loops.is_empty());
        d.select(profile).expect("selected again");
        d.settle().expect("settles");

        let steps = d.session().history().len();
        let already = "holds the outline of its face already";
        let outer = facing(&d, RADII[0], LONG);
        let bore = facing(&d, RADII[1], LONG);
        for (press, loops, said) in [(outer, 1, false), (outer, 1, true), (bore, 2, false)] {
            click_point(&mut d, press);
            assert_eq!(program(d.session(), profile).loops.len(), loops);
            assert_eq!(d.session().history().len(), steps + loops, "undo steps");
            assert_eq!(d.dump().contains(already), said, "{}", d.dump());
            assert!(
                matches!(d.session().selection(), Selection::Node(at) if *at == profile),
                "the profile stays selected: {:?}",
                d.session().selection()
            );
        }
        assert_eq!(
            held(d.session(), profile),
            [FaceLoopKind::Outline, FaceLoopKind::Hole]
        );

        // The editor previews both, as the run drew them.
        let previewed = d.shows("2 loop(s), drawn in the viewport");
        assert!(previewed, "{}", d.dump_all());

        let (_, ev) = d.session().landed_pair().expect("landed");
        if let Some(error) = ev.node_error(profile) {
            panic!("the profile stands: {}", error.kind);
        }

        // Each of its four arcs is a line on offer only to say why not, and
        // its own axes follow them, in the order the picture draws them.
        let lines = d.session().axis_lines(profile, None).expect("it evaluates");
        let (sides, axes) = lines.split_at(4);
        assert!(
            (sides.iter()).all(|side| side.line.is_none() && side.refused == Some(NoTurn::OfFace)),
            "{sides:?}"
        );
        assert_eq!(axes.len(), 2);

        common::revolve_about(&mut d, &viewer::axispick::ProfileLine::Axis(SketchAxis::Y));
        let Selection::Node(elbow) = *d.session().selection() else {
            panic!("the elbow is selected: {}", d.dump())
        };
        let (doc, ev) = d.session().landed_pair().expect("landed");
        assert!(matches!(doc.node(elbow), Some(Node::Revolve { .. })));
        if let Some(error) = ev.node_error(elbow) {
            panic!("the elbow stands: {}", error.kind);
        }
    }
}
