//! **A step that cannot follow the one before it is held at both doors
//! and refused when evaluated** (`[recipe.doors]`): a person writes an
//! outline over several edits, so its order is not judged between them.
//! An arc leg or a fused arc off a fillet's open arrival, an arc closing
//! on its own entry and a chain that opens with no `start` each insert and
//! load, and evaluation refuses each typed at its step.
//!
//! A `circle_split` of one arc is one step written whole, and no later
//! edit is on the way from it, so its written count refuses at both
//! doors.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::eval;
use crate::fixture::{self, len, len2, scl};
use crate::wire::doctored;
use editor_core::{
    Dimension, DocEdit, EditError, Formula, FreeVar, LoopEntry, LoopProgram, Node, NodeErrorKind,
    PersistError, ProfileDoc, ProfileProgram, ProgramDirectedTarget, ProgramRefusal, ProgramStep,
    ProgramTarget, RecipeNodeId, VarDecl, VarName, load, save,
};
use geom_core::Tol;
use profile::{PathErrorKind, ReplayErrorKind};

fn profile(loops: Vec<LoopEntry<Formula>>) -> editor_core::AuthoredNode {
    Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    })
}

/// Where evaluation refuses `id`'s loop for the order of its steps, and
/// in what class.
fn refused_when_evaluated(doc: &ProfileDoc, id: RecipeNodeId) -> (usize, PathErrorKind) {
    let ev = eval::<f64>(doc);
    match fixture::own_failure(&ev, id).map(|e| &e.kind) {
        Some(NodeErrorKind::ProfileReplay {
            loop_: 0, error, ..
        }) => match &error.kind {
            ReplayErrorKind::Path(kind) => {
                assert!(
                    !error.is_unfinished(),
                    "a wrong step is no unfinished outline"
                );
                (error.raised_at(), kind.kind())
            }
            other => panic!("an order refusal, got {other:?}"),
        },
        other => panic!("the replay's refusal, got {other:?}"),
    }
}

/// The insert door holds `loops`, the load door holds the document
/// saved, and evaluation refuses both at the same step in the same class.
fn held_then_refused(doc: &ProfileDoc, loops: Vec<LoopEntry<Formula>>) -> (usize, PathErrorKind) {
    let (doc, id) = fixture::insert(doc.clone(), profile(loops));
    let refused = refused_when_evaluated(&doc, id);
    let text = save(&doc, Tol::witness()).expect("the save door judges no order of steps");
    let loaded = load(&text, Tol::witness()).expect("the load door judges no order of steps");
    assert_eq!(refused_when_evaluated(&loaded, id), refused, "loaded");
    refused
}

/// A split circle's count, as the insert door refuses it.
fn refused_at_insert(doc: &ProfileDoc, loops: Vec<LoopEntry<Formula>>) -> (u32, PathErrorKind) {
    match fixture::insert_refused(doc, profile(loops)) {
        EditError::ProfileProgramRefused { refusal, .. } => match *refusal {
            ProgramRefusal::Order {
                loop_: 0,
                step,
                kind,
                ..
            } => (step, kind),
            other => panic!("an order refusal, got {other:?}"),
        },
        other => panic!("a program refusal, got {other:?}"),
    }
}

/// A split circle's count, as the load door refuses it.
fn refused_at_load(text: &str) -> (u32, PathErrorKind) {
    match load(text, Tol::witness()) {
        Err(PersistError::ProfileProgram { refusal, .. }) => match *refusal {
            ProgramRefusal::Order {
                loop_: 0,
                step,
                kind,
                ..
            } => (step, kind),
            other => panic!("an order refusal at load, got {other:?}"),
        },
        other => panic!("a program refusal at load, got {other:?}"),
    }
}

fn toward(dx: f64, dy: f64) -> ProgramStep<Formula> {
    ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    }
}

fn point(x: f64, y: f64) -> ProgramTarget<Formula> {
    ProgramTarget::Point(len2([x, y]).into())
}

/// A fillet opened off `(0, 0)` heading `+x`, its arrival anchored at
/// `(4, 2)`, then `leg` from that anchor, closing back.
fn after_an_open_fillet(leg: ProgramStep<Formula>) -> Vec<LoopEntry<Formula>> {
    vec![
        LoopProgram::Chain(vec![
            ProgramStep::Start(len2([0.0, 0.0]).into()),
            toward(1.0, 0.0),
            ProgramStep::Fillet(len(0.5)),
            ProgramStep::At(len2([4.0, 2.0]).into()),
            leg,
            ProgramStep::LineTo(ProgramTarget::Start),
        ])
        .into(),
    ]
}

/// **An arc leg off a fillet's open arrival is held at both doors and
/// refused when evaluated**, where `line_to` from the same anchor is the
/// fillet's arrival and lands. Red if a door refuses it, or evaluation
/// says another step or class.
#[test]
fn an_arc_leg_off_an_open_fillet_refuses_when_evaluated() {
    let doc = ProfileDoc::empty_derived("door-step-order-arc", Tol::witness());
    let named = fixture::step(
        doc.clone(),
        DocEdit::DeclareVar {
            name: VarName::from_static("b"),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Scalar, 0.3)),
        },
    )
    .0;
    for (doc, b) in [
        (&doc, scl(0.3)),
        (
            &named,
            Formula::named(VarName::from_static("b"), Dimension::Scalar),
        ),
    ] {
        let arc = ProgramStep::ArcTo(editor_core::ProgramArcData::Bulge {
            target: point(4.0, 4.0),
            b,
        });
        assert_eq!(
            held_then_refused(doc, after_an_open_fillet(arc)),
            (4, PathErrorKind::ArcLegOnOpenFillet)
        );
    }
    the_line_twin_lands(doc);
}

/// `line_to` from the anchor [`after_an_open_fillet`] leaves draws the
/// loop: the control that the leg, and nothing before it, is what a
/// refused twin is refused for.
fn the_line_twin_lands(doc: ProfileDoc) {
    let line = ProgramStep::LineTo(point(4.0, 4.0));
    let (doc, twin) = fixture::insert(doc, profile(after_an_open_fillet(line)));
    let ev = eval::<f64>(&doc);
    assert!(ev.usable(twin).is_ok(), "{:?}", ev.stand(twin));
}

/// **A fused arc incoming off a fillet's open arrival is held at both
/// doors and refused when evaluated**: `arc_fillet` from the anchor would
/// claim the open fillet's arrival a second time. Red if evaluation draws
/// it; the replay's own check is pinned in the profile crate
/// (`chain_shape_random::each_order_refusal_refuses_at_the_replay_and_the_shape_alike`).
#[test]
fn a_fused_arc_off_an_open_fillet_refuses_when_evaluated() {
    let doc = ProfileDoc::empty_derived("door-step-order-fused", Tol::witness());
    let fused = ProgramStep::ArcFillet {
        spec: editor_core::ProgramArcData::Via {
            q: len2([5.0, 3.0]).into(),
            target: point(4.0, 4.0),
        },
        radius: len(0.5),
    };
    assert_eq!(
        held_then_refused(&doc, after_an_open_fillet(fused)),
        (4, PathErrorKind::ArcLegOnOpenFillet)
    );
    the_line_twin_lands(doc);
}

/// **An arc closing on its own entry is held at both doors and refused
/// when evaluated**: with no leg drawn, `arc_onto(StartArriving)` from
/// the entry spans the zero chord at every value. Red if a door refuses
/// it.
#[test]
fn an_arc_closing_on_its_own_entry_refuses_when_evaluated() {
    let doc = ProfileDoc::empty_derived("door-step-order-entry", Tol::witness());
    let closing = vec![
        LoopProgram::Chain(vec![
            ProgramStep::Start(len2([1.0, 2.0]).into()),
            ProgramStep::ArcOnto(ProgramDirectedTarget::StartArriving),
        ])
        .into(),
    ];
    assert_eq!(
        held_then_refused(&doc, closing),
        (1, PathErrorKind::DegenerateArcChord)
    );
}

/// **A file whose chain opens with an anchor loads, and its profile
/// refuses when evaluated**, saying what a chain starts with. The file is
/// a triangle with its `Start` spelled `At`. Red if the load door refuses
/// it, or if an anchor starts a chain.
#[test]
fn a_file_whose_chain_opens_with_an_anchor_loads_and_refuses_when_evaluated() {
    let doc = ProfileDoc::empty_derived("door-step-order-anchor", Tol::witness());
    let (doc, id) = fixture::insert(
        doc,
        profile(vec![
            LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)])
                .expect("finite")
                .into(),
        ]),
    );
    let text = save(&doc, Tol::witness()).expect("saves");
    assert_eq!(text.matches("\"Start\": \"").count(), 1);
    let text = text.replace("\"Start\": \"", "\"At\": \"");
    let loaded = load(&text, Tol::witness()).expect("the load door judges no order of steps");
    let ev = eval::<f64>(&loaded);
    let said = fixture::own_failure(&ev, id)
        .expect("it refuses")
        .to_string();
    assert!(
        said.contains(
            "refused at step 0: \"anchor side at\" cannot be the first step. Recourse: start \
             with \"start at\""
        ),
        "{said}"
    );
}

/// **A `circle_split` of one arc refuses at both doors**: its count is
/// written, and one vertex cannot carry a full turn. The file is a
/// four-arc split with its count rewritten. Red if either door admits
/// it, which evaluation would then refuse as `CircleSplitCount`.
#[test]
fn a_circle_split_of_one_arc_refuses_at_both_doors() {
    let doc = ProfileDoc::empty_derived("door-step-order-split", Tol::witness());
    let split = |n| LoopProgram::CircleSplit {
        centre: [len(0.0), len(0.0)].into(),
        radius: len(1.0),
        n,
        phase: Formula::zero(editor_core::Dimension::Angle),
    };
    assert_eq!(
        refused_at_insert(&doc, vec![split(1).into()]),
        (0, PathErrorKind::CircleSplitCount),
        "the insert door"
    );
    let (doc, four) = fixture::insert(doc, profile(vec![split(4).into()]));
    let text = save(&doc, Tol::witness()).expect("the four-arc split saves");
    let mangled = doctored(&text, |v| {
        v["snapshot"]["nodes"][four.0.to_string()]["Profile"]["loops"][0]["Drawn"]["CircleSplit"]
            ["n"] = serde_json::json!(1);
    });
    assert_eq!(
        refused_at_load(&mangled),
        (0, PathErrorKind::CircleSplitCount),
        "the load door"
    );
}
