//! **The frame doors' second review**: the invariant the frame doors
//! hold (a profile's frame never reads the profile back through a
//! space read by name, `Doc::reader_cycle`) asked at a door that
//! moves the datum rather than the profile; a profile drawn on a node
//! that is no datum (the session's `DrawOnDatum` insert); a trace step
//! written into a profile drawn on a datum with no traced faces; and the
//! load door's refusal of a trace step past the traced faces.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::result_large_err,
    clippy::unwrap_used
)]

use crate::fixture::{self, len};
use crate::intent_s6_c_trace::{RADIUS, boss_on, boss_steps, cylinder};
use editor_core::{
    DocEdit, DrawnOn, EditError, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram,
    RecipeNodeId, SlotId, SlotValue, VarId,
};
use geom_core::Tol;

fn apply(doc: &ProfileDoc, edit: DocEdit<ProfileProgram>) -> Result<ProfileDoc, EditError> {
    editor_core::apply(doc, &edit, Tol::witness()).map(|applied| applied.doc)
}

/// A datum with an empty bundle in `space`: its node and frame.
fn bare_datum(doc: ProfileDoc, space: VarId) -> (ProfileDoc, RecipeNodeId, VarId) {
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = fixture::insert(doc, Node::datum(Operand::Var(space), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    (doc, datum, frame)
}

/// An empty profile drawn on `frame`, tracing nothing — what the
/// session's `DrawOnDatum` inserts — and its extrude.
fn on_datum(doc: ProfileDoc, frame: Operand) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
                    .expect("finite corners")
                    .into(),
            ],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame,
                faces: Vec::new(),
            }),
        }),
    );
    let (doc, boss) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (doc, profile, boss)
}

/// **The state `SetDrawnOn` refuses, reached from the datum's side**: a
/// profile drawn on a world datum, extruded; the datum is then placed
/// into the space of a copy of that extrude. The datum now reads the
/// profile back through a space read by name — the state the frame
/// doors refuse as `WouldCycle` — so the datum's space door refuses it
/// too.
#[test]
fn a_datum_moved_into_the_space_of_what_is_drawn_on_it_is_refused() {
    let doc = ProfileDoc::empty_derived("draw_on_datum_doors", Tol::witness());
    let (doc, datum, frame) = bare_datum(doc, VarId::WORLD);
    let (doc, profile, boss) = on_datum(doc, Operand::Var(frame));
    let (doc, copy) = fixture::insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(boss))),
    );
    let spaces: Vec<VarId> = doc
        .var_ids()
        .into_iter()
        .filter(|&v| {
            doc.var(v)
                .is_some_and(|held| held.kind() == editor_core::VarKind::Space)
                && (0..4).any(|i| doc.output(copy, i) == Some(v) || doc.output(boss, i) == Some(v))
        })
        .collect();
    assert!(
        !spaces.is_empty(),
        "the copy or the extrude defines a space"
    );
    for space in spaces {
        let moved = apply(
            &doc,
            DocEdit::SetParam {
                node: datum,
                slot: SlotId::Operand(editor_core::OperandSlot::Space),
                value: SlotValue::Read(Operand::Var(space)),
                fresh: Vec::new(),
            },
        );
        let definer = if (0..4).any(|i| doc.output(copy, i) == Some(space)) {
            "the extrude's copy"
        } else {
            "the extrude"
        };
        let Ok(moved) = moved else { continue };
        // The document admitted is one the frame doors refuse: re-writing
        // the profile's frame as it already stands is refused.
        let rewrite = apply(
            &moved,
            DocEdit::SetDrawnOn {
                node: profile,
                on: Some(DrawnOn {
                    frame: Operand::Var(frame),
                    faces: Vec::new(),
                }),
            },
        );
        let ev = crate::intent_s6_c_trace::eval(&moved);
        panic!(
            "the datum placed into the space of {definer}, which reads the profile drawn on it, \
             is admitted; SetDrawnOn re-writing the same frame then answers {:?}; at \
             evaluation the datum {:?}, the profile {:?}, the extrude {:?}",
            rewrite.map(|_| ()),
            ev.node_error(datum).map(|e| e.kind.to_string()),
            ev.node_error(profile).map(|e| e.kind.to_string()),
            ev.node_error(boss).map(|e| e.kind.to_string()),
        );
    }
}

/// **A profile drawn on a node that is no datum** — the `DrawOnDatum`
/// insert's frame read off any node — is refused at the insert door
/// (`SessionOp::DrawOnDatum`'s docs: "a node that is no datum is the
/// insert door's to refuse, by kind").
#[test]
fn a_profile_drawn_on_a_node_that_is_no_datum_is_refused() {
    let doc = ProfileDoc::empty_derived("draw_on_datum_doors", Tol::witness());
    let (doc, _profile, boss) = {
        let (doc, _d, frame) = bare_datum(doc, VarId::WORLD);
        on_datum(doc, Operand::Var(frame))
    };
    let inserted = apply(
        &doc,
        DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: Vec::new(),
                ids: Vec::new(),
                on: Some(DrawnOn {
                    frame: Operand::Node(boss),
                    faces: Vec::new(),
                }),
            })),
            fresh: Vec::new(),
        },
    );
    assert!(
        inserted.is_err(),
        "an extrude is no frame: {:?}",
        inserted.map(|_| ())
    );
}

/// **A trace step written into a profile started on a datum** (which
/// traces nothing) is refused at the program door, as a crossing of a
/// face past the ones it traces.
#[test]
fn set_program_adding_a_trace_step_to_a_profile_on_a_datum_is_refused() {
    let (doc, cyl) = cylinder(RADIUS, None);
    let space = doc.output(cyl, 1).expect("the cylinder's space");
    let (doc, _d, frame) = bare_datum(doc, space);
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: Vec::new(),
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: Operand::Var(frame),
                faces: Vec::new(),
            }),
        }),
    );
    let steps = boss_steps();
    let ids = vec![vec![None; steps.len()]];
    let refused = apply(
        &doc,
        DocEdit::SetProgram {
            node: profile,
            loops: vec![LoopProgram::Chain(steps).into()],
            ids,
            fresh: Vec::new(),
        },
    );
    assert!(
        matches!(
            &refused,
            Err(EditError::ProfileProgramRefused { refusal, .. })
                if matches!(
                    &**refusal,
                    editor_core::ProgramRefusal::Trace(editor_core::TraceRefusal {
                        fault: editor_core::TraceStepFault::NoSuchFace { traced: 0 },
                        ..
                    })
                )
        ),
        "a trace read on a datum that traces nothing: {:?}",
        refused.map(|_| ())
    );
}

/// **The load door refuses a trace step past the traced faces**: the
/// traced boss saved, its one `OnTrace` re-pointed at face 1 by hand.
#[test]
fn the_load_door_refuses_a_trace_step_past_the_traced_faces() {
    let (doc, cyl) = cylinder(RADIUS, None);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(cyl, 0),
        &editor_core::Frame::IDENTITY,
        Tol::witness(),
    );
    let scene = boss_on(doc, cyl, frame, boss_steps());
    let text = editor_core::persist::save(&scene.doc, Tol::witness()).expect("it saves");
    editor_core::persist::load(&text, Tol::witness()).expect("as saved, it loads");
    let (header, body) = text.split_once('\n').expect("an id line");
    let mut value: serde_json::Value = serde_json::from_str(body).expect("json");
    let mut hit = 0;
    fn walk(v: &mut serde_json::Value, hit: &mut usize) {
        match v {
            serde_json::Value::Object(map) => {
                for (k, child) in map.iter_mut() {
                    if k.to_lowercase().replace('_', "") == "ontrace"
                        && let Some(face) = child.get_mut("face")
                    {
                        *face = serde_json::json!(1);
                        *hit += 1;
                    }
                    walk(child, hit);
                }
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(|c| walk(c, hit)),
            _ => {}
        }
    }
    walk(&mut value, &mut hit);
    assert!(
        hit > 0,
        "the saved text spells an on_trace step: {}",
        &text[text.find("trace").unwrap_or(0)..][..400.min(text.len())]
    );
    let edited = format!(
        "{header}\n{}\n",
        serde_json::to_string_pretty(&value).expect("json")
    );
    let loaded = editor_core::persist::load(&edited, Tol::witness());
    assert!(
        loaded.is_err(),
        "a trace step past the traced faces is refused at load"
    );
}
