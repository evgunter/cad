//! Reviewer probes for PR 8981 (local only, not for merge).

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use crate::common;
use common::{inserted, len};

use editor_core::pose::PoseConstruction;
use editor_core::{
    BodyRead, CancelToken, EvalOptions, LoopProgram, NodeErrorKind, OnFace, Operand,
    Orientation, SignedAxis,
};
use pncad::document::{
    Dimension, Doc, DocEdit, Formula, FreeVar, Node, ProfileProgram, RecipeNodeId, ValuePayload,
    VarName,
};
use pncad::geom_core::{RigidMotion, Tol};
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
use viewer::session::{DocSession, SessionOp};

const SIDE: f64 = 0.02;
const HEIGHT: f64 = 0.01;

/// A 20 mm box on its own `xy`, unplaced: its bottom cap's plane runs
/// through its space's origin.
fn block(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let doc = Doc::empty_derived("rev-8981", tol);
    let (doc, profile) = inserted(&doc, common::square(SIDE), tol);
    inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(HEIGHT),
        },
        tol,
    )
}

fn cap(node: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node,
        path: vec![RoleSeg::Cap(end)],
    }
}

fn on(orient: Option<Orientation>) -> OnFace {
    OnFace {
        orient,
        ..OnFace::nearest()
    }
}

fn drawn(
    doc: &Doc<ProfileProgram>,
    body: RecipeNodeId,
    end: CapEnd,
    loops: Vec<LoopProgram<Formula>>,
    on: OnFace,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let out = editor_core::draw_on_face(
        doc,
        BodyRead::plain(Operand::from(body)),
        cap(body, end),
        loops,
        on,
        &EvalOptions::default(),
        &CancelToken::new(),
        tol,
    )
    .unwrap_or_else(|e| panic!("the door draws: {e}"));
    (out.doc, out.profile)
}

fn chart(
    doc: &Doc<ProfileProgram>,
    profile: RecipeNodeId,
    tol: Tol,
) -> Result<RigidMotion<f64>, NodeErrorKind> {
    let ev = editor_core::evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    if let Some(value) = ev.value(profile) {
        let ValuePayload::Profile(drawn) = &value.payload else {
            panic!("a profile");
        };
        return Ok(*drawn.drawn_frame().expect("drawn on a frame"));
    }
    Err(ev
        .node_error(profile)
        .map(|e| e.kind.clone())
        .expect("a value or an error"))
}

fn bits(f: &RigidMotion<f64>) -> Vec<u64> {
    let o = f.origin();
    let xyz = |v: pncad::geom_core::Vec3<f64>| [v.x, v.y, v.z];
    [
        xyz(f.u().get()),
        xyz(f.v().get()),
        xyz(f.w().get()),
        [o.x, o.y, o.z],
    ]
    .concat()
    .into_iter()
    .map(f64::to_bits)
    .collect()
}

/// An empty profile (the `None` arm of `FaceChart::decided`, then
/// `FaceChart::select`) stands bit for bit where a profile with a loop
/// on the same face stands (the decided arm), on the bottom cap through
/// the origin and on the top cap.
#[test]
fn rev8981_an_empty_profile_stands_where_a_drawn_one_does() {
    let tol = Tol::witness();
    let (doc, body) = block(tol);
    let disc = || common::circle_at([0.0, 0.0], 0.003);
    for end in [CapEnd::Start, CapEnd::End] {
        let (d0, empty) = drawn(&doc, body, end, Vec::new(), on(None), tol);
        let (d1, full) = drawn(&doc, body, end, vec![disc()], on(None), tol);
        let e = chart(&d0, empty, tol).unwrap_or_else(|e| panic!("{end:?}: empty charts: {e}"));
        let f = chart(&d1, full, tol).unwrap_or_else(|e| panic!("{end:?}: disc charts: {e}"));
        assert_eq!(bits(&e), bits(&f), "{end:?}: one frame, every bit");
    }
}

/// The `None` arm admits no backwards orientation: an empty profile on
/// the bottom cap through the origin under the identity (the frame's
/// `z` on `+z`, exactly opposite the cap's outward normal) still refuses
/// backwards, and so does one on the top cap under `z: -z`.
#[test]
fn rev8981_an_empty_profile_written_backwards_still_refuses() {
    let tol = Tol::witness();
    let (doc, body) = block(tol);
    let down = Orientation::new(SignedAxis::PlusX, SignedAxis::MinusZ).expect("two axes");
    for (end, orient) in [(CapEnd::Start, Orientation::IDENTITY), (CapEnd::End, down)] {
        let (d, empty) = drawn(&doc, body, end, Vec::new(), on(Some(orient)), tol);
        let refused = chart(&d, empty, tol);
        assert!(
            matches!(
                &refused,
                Err(NodeErrorKind::PoseDegenerate {
                    construction: PoseConstruction::FaceChartBackwards { orient: o, .. }
                }) if *o == orient
            ),
            "{end:?}: {refused:?}"
        );
    }
}

/// The turn arrow reads the angle as it EVALUATES: a revolve whose angle
/// is written `-a`, `a` holding a quarter turn, turns left-handed. (Red
/// under the literal read the first review flagged: `slot_value` has no
/// number for a slot that reads a formula and falls back to
/// right-handed. A bare `a` would not do: its slot reads the free
/// variable itself, whose number the literal read finds.)
#[test]
fn rev8981_a_revolve_angle_written_as_a_negated_variable_turns_left_handed() {
    let tol = Tol::witness();
    let doc = Doc::empty_derived("rev-8981-angle", tol);
    let a = VarName::new("a").expect("a name");
    let (doc, _) = common::edited(
        &doc,
        DocEdit::DeclareVar {
            name: a.clone(),
            def: pncad::document::VarDecl::Free(FreeVar::continuous(
                Dimension::Angle,
                core::f64::consts::FRAC_PI_2,
            )),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let profile = common::session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![common::circle_at([0.3, 0.0], 0.07)],
        },
    );
    let revolve = common::session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis_through: [len(0.0), len(0.0)],
            axis_heading: Formula::turn_over(4).expect("a quarter turn"),
            angle: Formula::neg(Formula::named(a, Dimension::Angle)).expect("-a"),
        },
    );
    session.pump();
    let (doc, ev) = session.landed_pair().expect("landed");
    assert!(ev.value(revolve).is_some(), "the revolve builds");
    let display = session.display_view();
    let [axis] = &viewer::sketch::revolve_axes(doc, ev, revolve, &display, 1e-4, tol)[..] else {
        panic!("one axis");
    };
    assert!(!axis.right_handed, "-a = -90°: left-handed");
}

/// The PR body's untested reader: an empty profile drawn on a datum's
/// frame (no loop, so `loops_reach` reads 0) evaluates, at a datum at
/// the space's origin, as the same profile with a loop does.
#[test]
fn rev8981_an_empty_profile_on_a_datums_frame_evaluates() {
    use pncad::document::VarId;
    let tol = Tol::witness();
    let doc = Doc::empty_derived("rev-8981-datum", tol);
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = inserted(
        &doc,
        Node::datum(editor_core::Operand::Var(VarId::WORLD), bundle),
        tol,
    );
    let own = doc.output(datum, 0).expect("a datum defines its frame");
    for loops in [Vec::new(), vec![common::circle_at([0.0, 0.0], 0.003)]] {
        let empty = loops.is_empty();
        let (doc, profile) = inserted(
            &doc,
            Node::Profile(ProfileProgram {
                loops,
                ids: Vec::new(),
                on: Some(editor_core::DrawnOn {
                    frame: editor_core::Operand::Var(own),
                    faces: Vec::new(),
                }),
            }),
            tol,
        );
        let ev = editor_core::evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        );
        assert!(
            ev.value(profile).is_some(),
            "empty {empty}: {:?}",
            ev.node_error(profile).map(|e| e.kind.to_string())
        );
    }
}
