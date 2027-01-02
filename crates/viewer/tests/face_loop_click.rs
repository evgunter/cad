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
    Bodies, BodyRead, CancelToken, Dimension, Doc, DocEdit, EvalOptions, FaceLoop, FaceLoopFault,
    FaceLoopKind, Formula, LoopAtEdgeError, LoopEntry, LoopProgram, Node, NodeErrorKind, OnFace,
    Operand, Pose2Def, ProfileProgram, RecipeNodeId, SketchAxis, VarDecl, VarName, draw_on_face,
};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, MeridianEnd, RoleSeg, StableName, SurfaceKind};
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

fn cap(doc: &Doc<ProfileProgram>, node: RecipeNodeId, end: CapEnd) -> FaceSelection {
    let tol = Tol::witness();
    let name = StableName {
        kind: EntityKind::Face,
        node,
        path: vec![editor_core::test_support::cap_role(doc, node, end, tol)],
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

/// `profile` turned a quarter about the line along its `y` at `x`.
fn turned_about(profile: RecipeNodeId, x: f64) -> SessionOp {
    let quarter = Formula::turn_over(4).expect("a quarter turn");
    let at = [len(x), Formula::zero(Dimension::Length)];
    SessionOp::AddRevolve {
        profile,
        axis: Pose2Def::moved(SketchAxis::X, at, quarter),
        angle: ang(core::f64::consts::FRAC_PI_2),
    }
}

fn why_not(session: &DocSession, node: RecipeNodeId) -> Option<String> {
    let ev = session.evaluation().expect("landed");
    ev.node_error(node).map(|error| error.kind.to_string())
}

fn stands(session: &DocSession, node: RecipeNodeId) {
    assert_eq!(why_not(session, node), None);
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
    let end = cap(session.committed_doc(), pipe, CapEnd::End);
    let on_the_end = rims(&session, &end);
    let [outer, bore] = on_the_end.as_slice() else {
        panic!("an outline and a hole: {on_the_end:?}")
    };
    let elsewhere =
        rims(&session, &cap(session.committed_doc(), pipe, CapEnd::Start))[0][0].clone();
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
                    matches!(why, FaceLoopRefused::Held { of, .. } if of == kind),
                    "{why:?}"
                );
            }
            session.pump();
        }
        assert_eq!(held(&session, profile), holds);
        let elbow = session_insert(&mut session, turned_about(profile, 0.0));
        session.pump();
        stands(&session, elbow);
    }
}

/// A plate with two square holes, and its session.
fn plate(tol: Tol) -> (DocSession, RecipeNodeId) {
    let rectangle = |x: f64, width: f64, height: f64| LoopProgram::Rectangle {
        centre: [len(x), Formula::zero(Dimension::Length)],
        width: len(width),
        height: len(height),
    };
    let hole = |x: f64| rectangle(x, 0.01, 0.01);
    let doc = Doc::empty_derived("face-loop-click-plate", tol);
    let loops = vec![rectangle(0.0, 0.1, 0.06), hole(0.02), hole(-0.02)];
    let (doc, plate) = raised(&doc, loops, 0.01, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    (session, plate)
}

/// The sketch that `plate`'s session draws it from.
fn sketch_of(session: &DocSession) -> RecipeNodeId {
    let doc = session.committed_doc();
    (doc.ids().into_iter())
        .find(|&id| matches!(doc.node(id), Some(Node::Profile(program)) if program.on.is_none()))
        .expect("the plate's sketch")
}

/// The loops of `sketch` that `anew` says drawn again, by steps of other
/// ids, and the rest kept.
fn drawn_anew(session: &mut DocSession, sketch: RecipeNodeId, anew: impl Fn(usize) -> bool) {
    let program = program(session, sketch);
    let loops = program.loops.iter().map(LoopEntry::authored).collect();
    let mut ids = program.kept_in_place();
    for (_, ids) in ids.iter_mut().enumerate().filter(|(at, _)| anew(*at)) {
        ids.fill(None);
    }
    let base = viewer::sketch::written_steps_of(session.committed_doc(), sketch);
    let redrawn = session.perform(SessionOp::EditSteps {
        node: sketch,
        base: base.expect("a sketch"),
        loops,
        ids,
    });
    assert!(redrawn.refusal.is_none(), "{:?}", redrawn.refusal);
    session.pump();
}

/// **Every edge of a loop takes it, and answers for it once it is held**, by
/// the place it is held at; and each loop taken is said, and is one undo
/// step.
#[test]
fn any_edge_of_a_loop_takes_it_once() {
    let (mut session, plate) = plate(Tol::witness());
    let doc = session.committed_doc();
    let (top, below) = (cap(doc, plate, CapEnd::End), cap(doc, plate, CapEnd::Start));
    let (rims, below) = (rims(&session, &top), rims(&session, &below).concat());
    assert_eq!(rims.len(), 3, "an outline and two holes");
    let profile = drawn_on(&mut session, top);
    for (loop_, (at, said)) in (0..).zip([
        (1, "added a hole of the face to "),
        (0, "added the face's outline to "),
        (2, "added a hole of the face to "),
    ]) {
        assert!(
            rims.concat()
                .iter()
                .all(|e| session.takes_loop_at(profile, e))
        );
        assert!(!below.iter().any(|e| session.takes_loop_at(profile, e)));
        let taken = session.perform(take(profile, &rims[at][at + 1]));
        assert!(taken.refusal.is_none(), "{:?}", taken.refusal);
        let added = taken.added.expect("a loop was added").to_string();
        assert!(added.starts_with(said), "{added}");
        for edge in &rims[at] {
            let why = refused(&mut session, take(profile, edge));
            assert!(
                matches!(why, FaceLoopRefused::Held { loop_: by, .. } if by == loop_),
                "{why:?}"
            );
        }
    }
    session.pump();
    stands(&session, profile);
    for (step, left) in [(SessionOp::Undo, [2, 1, 0]), (SessionOp::Redo, [1, 2, 3])] {
        for left in left {
            session.perform(step.clone());
            assert_eq!(program(&session, profile).loops.len(), left);
        }
    }
}

/// **Only a profile drawn on the edge's own face takes its loop**: a profile
/// on no face takes none, a node that is no profile none, and one whose face
/// is no longer there none, which the act says.
#[test]
fn a_profile_without_the_edges_face_takes_no_loop() {
    let (mut session, plate) = plate(Tol::witness());
    let sketch = sketch_of(&session);
    let top = cap(session.committed_doc(), plate, CapEnd::End);
    let on_top = rims(&session, &top).concat();
    for edge in &on_top {
        assert!(!session.takes_loop_at(sketch, edge));
        assert!(!session.takes_loop_at(plate, edge));
    }
    let why = refused(&mut session, take(sketch, &on_top[0]));
    assert!(matches!(why, FaceLoopRefused::NotOnTheFace), "{why:?}");

    let walls = |session: &DocSession| {
        let ev = session.evaluation().expect("landed");
        (all_faces(ev, plate).into_iter())
            .map(|name| picked_face(plate, name))
            .filter(|face| rims(session, face).len() == 1)
            .collect::<Vec<_>>()
    };
    let wall = walls(&session).remove(0);
    let on_wall = rims(&session, &wall).concat();
    let profile = drawn_on(&mut session, wall);
    assert!(on_wall.iter().all(|e| session.takes_loop_at(profile, e)));
    drawn_anew(&mut session, sketch, |_| true);
    for wall in walls(&session) {
        for edge in rims(&session, &wall).concat() {
            assert!(!session.takes_loop_at(profile, &edge));
            let why = refused(&mut session, take(profile, &edge));
            assert!(matches!(why, FaceLoopRefused::Unread(_)), "{why:?}");
        }
    }
}

/// **A loop held by an edge that is gone is held no more**, so a click on
/// the hole adds it again, and the profile goes on refusing for the first
/// entry: it says to remove that one, and stands once it is removed.
#[test]
fn a_hole_whose_edge_is_gone_is_added_again_beside_the_dead_entry() {
    let (mut session, plate) = plate(Tol::witness());
    let sketch = sketch_of(&session);
    let top = cap(session.committed_doc(), plate, CapEnd::End);
    let hole = rims(&session, &top)[1][0].clone();
    let profile = drawn_on(&mut session, top.clone());
    assert!(session.perform(take(profile, &hole)).refusal.is_none());
    drawn_anew(&mut session, sketch, |at| at == 1);
    let says = "remove loop 0, the hole that this edge was to pick out";
    let why = why_not(&session, profile).expect("the edge is gone");
    assert!(why.contains(says), "{why}");

    let doc = session.committed_doc();
    let hole = rims(&session, &cap(doc, plate, CapEnd::End))
        .into_iter()
        .skip(1)
        .find(|rim| rim.iter().all(|edge| edge.name != hole.name) && rim[0].name.node == plate)
        .expect("the hole drawn anew");
    assert!(session.takes_loop_at(profile, &hole[0]));
    let taken = session.perform(take(profile, &hole[0]));
    assert!(taken.refusal.is_none(), "{:?}", taken.refusal);
    session.pump();
    assert_eq!(program(&session, profile).loops.len(), 2);
    let why = why_not(&session, profile).expect("the dead entry is still there");
    assert!(why.contains(says), "{why}");

    let held = program(&session, profile);
    let base = viewer::sketch::written_steps_of(session.committed_doc(), profile);
    let drop_it = SessionOp::EditSteps {
        node: profile,
        base: base.expect("a profile"),
        loops: vec![held.loops[1].authored()],
        ids: vec![held.kept_in_place().remove(1)],
    };
    assert!(session.perform(drop_it).refusal.is_none());
    session.pump();
    stands(&session, profile);
}

/// A pipe turned whole about its axis, so that each circle of its ends is
/// one closed edge, and one of its ends.
fn turned_pipe(tol: Tol) -> (DocSession, RecipeNodeId, FaceSelection) {
    let [outer, bore] = RADII;
    let wall = LoopProgram::Rectangle {
        centre: [len(f64::midpoint(outer, bore)), len(LONG / 2.0)],
        width: len(outer - bore),
        height: len(LONG),
    };
    let section = ProfileProgram {
        loops: vec![wall.into()],
        ids: Vec::new(),
        on: None,
    };
    let doc = Doc::empty_derived("face-loop-click-turned", tol);
    let (doc, section) = inserted(&doc, Node::Profile(section), tol);
    let quarter = Formula::turn_over(4).expect("a quarter turn");
    let zero = || Formula::zero(Dimension::Length);
    let whole = Node::Revolve {
        profile: section.into(),
        axis: Pose2Def::moved(SketchAxis::X, [zero(), zero()], quarter).into(),
        angle: ang(core::f64::consts::TAU),
    };
    let (doc, pipe) = inserted(&doc, whole, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let ev = session.evaluation().expect("landed");
    let end = (all_faces(ev, pipe).into_iter())
        .find(|face| face_carrier_kind(ev, pipe, face) == Ok(SurfaceKind::Plane))
        .expect("an end");
    (session, pipe, picked_face(pipe, end))
}

/// The far end of the sweep `of`, off the run: what its region is named by
/// is read off the face that lends the loops.
fn far_end(session: &DocSession, of: RecipeNodeId) -> FaceSelection {
    let ev = session.evaluation().expect("landed");
    let end = |name: &StableName| {
        use RoleSeg::{Cap, RevolveCap};
        matches!(
            name.path[..],
            [Cap(CapEnd::End, _) | RevolveCap(MeridianEnd::End, _)]
        )
    };
    let end = all_faces(ev, of).into_iter().find(end);
    picked_face(of, end.expect("a far end"))
}

/// A profile on `end` of both its rims, clicked.
fn of_both_rims(session: &mut DocSession, end: FaceSelection) -> RecipeNodeId {
    let on_the_end = rims(session, &end);
    let [outer, bore] = on_the_end.as_slice() else {
        panic!("an outline and a hole: {on_the_end:?}")
    };
    let profile = drawn_on(session, end);
    for rim in [outer, bore] {
        for edge in rim {
            assert!(session.takes_loop_at(profile, edge));
        }
        let taken = session.perform(take(profile, &rim[0]));
        assert!(taken.refusal.is_none(), "{:?}", taken.refusal);
    }
    session.pump();
    let kinds = [FaceLoopKind::Outline, FaceLoopKind::Hole];
    assert_eq!(held(session, profile), kinds);
    stands(session, profile);
    profile
}

/// **A person goes on from what the gesture made**: the far end of an elbow,
/// or of a straight length, lends its two rims as the first end did, on a
/// pipe whose circles are drawn and on one whose circles are each one closed
/// edge, where a rim's two halves have one name.
#[test]
fn the_far_end_of_an_elbow_lends_its_rims_too() {
    let tol = Tol::witness();
    let drawn = {
        let (doc, pipe) = pipe(tol);
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let end = cap(session.committed_doc(), pipe, CapEnd::End);
        (session, end)
    };
    let (turned, _, end) = turned_pipe(tol);
    for (mut session, end) in [drawn, (turned, end)] {
        let first = of_both_rims(&mut session, end);
        let straight = |profile| SessionOp::AddExtrude {
            profile,
            distance: len(LONG),
        };
        for go_on in [turned_about(first, 0.06), straight(first)] {
            let made = session_insert(&mut session, go_on);
            session.pump();
            stands(&session, made);
            let far = far_end(&session, made);
            let next = of_both_rims(&mut session, far);
            let next = session_insert(&mut session, straight(next));
            session.pump();
            stands(&session, next);
        }
    }
}

/// **An edge of the face that picks out no one loop is refused, and not
/// selected**: a pipe's end slotted in two where the halves of its rims meet,
/// so that one name is on both of the faces left. The same name on a face
/// that the profile is not drawn on is no click of the gesture.
#[test]
fn an_edge_of_no_one_loop_is_refused_and_says_why() {
    let tol = Tol::witness();
    let (mut session, _, end) = turned_pipe(tol);
    let first = of_both_rims(&mut session, end);
    let long = SessionOp::AddExtrude {
        profile: first,
        distance: len(LONG),
    };
    let pipe = session_insert(&mut session, long);
    let doc = session.committed_doc().clone();
    let (doc, whole) = common::placed_read(&doc, Operand::output(pipe, 0), tol);
    // Across the far end, on the plane where the halves meet.
    let slot = LoopProgram::Rectangle {
        centre: [Formula::zero(Dimension::Length), len(-LONG)],
        width: len(0.1),
        height: len(LONG),
    };
    let (doc, tool) = raised(&doc, vec![slot], 0.002, tol);
    let (doc, tool) = common::placed_at(&doc, tool, [0.0, 0.0, -0.001], tol);
    let cut = Node::Subtract {
        from: whole.into(),
        tool: Bodies::spelled(vec![BodyRead::plain(Operand::from(tool))]),
    };
    let (doc, cut) = inserted(&doc, cut, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    stands(&session, cut);

    // A face left of an end, an edge of it that is also another's, and a
    // face that has no edge of the name.
    let ev = session.evaluation().expect("landed");
    let faces: Vec<_> = (all_faces(ev, cut).into_iter())
        .map(|name| picked_face(cut, name))
        .collect();
    let edges: Vec<_> = faces.iter().map(|f| rims(&session, f).concat()).collect();
    let has = |at: usize, edge: &EdgeSelection| edges[at].iter().any(|e| e.name == edge.name);
    let flat = |at: &usize| face_carrier_kind(ev, cut, &faces[*at].name) == Ok(SurfaceKind::Plane);
    let (of, edge) = (0..faces.len())
        .filter(flat)
        .find_map(|at| {
            let shared = |edge: &&EdgeSelection| {
                (0..faces.len())
                    .filter(flat)
                    .any(|other| other != at && has(other, edge))
                    && edges[at].iter().filter(|e| e.name == edge.name).count() == 1
            };
            edges[at].iter().find(shared).map(|edge| (at, edge.clone()))
        })
        .expect("one name over two faces");
    let off = (0..faces.len())
        .find(|&at| !has(at, &edge))
        .expect("a face without it");
    let (of, off) = (faces[of].clone(), faces[off].clone());
    let profile = drawn_on(&mut session, of);
    assert!(session.takes_loop_at(profile, &edge));
    let why = refused(&mut session, take(profile, &edge));
    assert!(
        matches!(why, FaceLoopRefused::Unread(LoopAtEdgeError::Tied(_))),
        "{why:?}"
    );
    let elsewhere = drawn_on(&mut session, off);
    assert!(!session.takes_loop_at(elsewhere, &edge));
}

/// **A block drawn before a face's loop is never taken for it**: a run that
/// refused the profile keeps each member as a loop, so a written place is not
/// a kept one there, and the face's loop is not drawn.
#[test]
fn a_block_before_a_faces_loop_leaves_it_undrawn_where_the_run_refused() {
    let tol = Tol::witness();
    let (doc, pipe) = pipe(tol);
    let index = DocEdit::DeclareVar {
        name: VarName::new("k").expect("a name"),
        def: VarDecl::Index {
            count: Formula::count(2),
            after: None,
        },
    };
    let doc = common::edited(&doc, index, tol).0;
    let k = doc.var_named("k").expect("declared");
    let read = || Formula::var(k, Dimension::Count);
    let across = Formula::count_to_scalar(read()).expect("a count");
    let block = LoopEntry::Each {
        index: read(),
        body: LoopProgram::Circle {
            centre: [
                Formula::mul(len(0.01), across).expect("a length"),
                Formula::zero(Dimension::Length),
            ],
            radius: len(0.001),
        },
    };
    let drawn = draw_on_face(
        &doc,
        BodyRead::plain(Operand::output(pipe, 0)),
        cap(&doc, pipe, CapEnd::End).name,
        vec![block, FaceLoop::Outline.into()],
        OnFace::nearest(),
        &EvalOptions::default(),
        &CancelToken::new(),
        tol,
    )
    .expect("drawn on the end");
    let mut session = DocSession::inline(drawn.doc, tol);
    session.pump();
    let ran = session.landed_pair().expect("landed");
    assert!(ran.1.value(drawn.profile).is_none(), "off the face");
    assert!(ran.1.written(drawn.profile).is_some(), "read all the same");
    let step = program(&session, drawn.profile).ids[1][0];
    let outline = viewer::sketch::face_loop_drawing(ran, (drawn.profile, step), 1.0e-5);
    assert!(outline.is_none(), "{outline:?}");
}

/// **A loop taken keeps the loops drawn beside it**, their steps and the
/// numbers they are written in, so what names them goes on naming them.
#[test]
fn a_loop_taken_keeps_the_loops_drawn_beside_it() {
    let tol = Tol::witness();
    let (doc, pipe) = pipe(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let end = cap(session.committed_doc(), pipe, CapEnd::End);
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
        let end = cap(session.committed_doc(), pipe, CapEnd::End);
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
    use viewer::axispick::Candidate;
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
        let offer = "no loops yet, so nothing is drawn: a click on an edge of the face adds";
        assert!(d.dump_all().contains(offer), "{}", d.dump_all());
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

    /// **With a tool open, a click on an edge of the face is the tool's**, and
    /// the profile takes no loop by it.
    #[test]
    fn an_open_tool_takes_the_click_on_an_edge_of_the_face() {
        let (mut d, profile) = sketching_on_the_end("face-loop-click-tool");
        click(&mut d, "Reshape");
        click(&mut d, "Blend tool…");
        let steps = d.session().history().len();
        let outer = facing(&d, RADII[0], LONG);
        click_point(&mut d, outer);
        assert!(
            program(d.session(), profile).loops.is_empty(),
            "{}",
            d.dump()
        );
        assert_eq!(d.session().history().len(), steps);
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

        assert!(
            d.dump().contains("added a hole of the face to "),
            "{}",
            d.dump()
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
            (sides.iter()).all(|side| *side == Candidate::OfFace),
            "{sides:?}"
        );
        assert_eq!(axes.len(), 2);

        click(&mut d, "Revolve…");
        let prompt = "turns about: the x or y axis of it. Its sides are the face's";
        assert!(d.dump().contains(prompt), "{}", d.dump());
        click(&mut d, "Cancel");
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
