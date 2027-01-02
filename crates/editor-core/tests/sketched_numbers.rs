//! **A number that was drawn is kept apart from one that was meant**
//! (DESIGN `[sketches.drawn]`, `[sketches.fixed]`;
//! `crates/editor-core/README.md`, W1, W4, W5): the sketched definition,
//! the hold, the profile's drawing, the edits that write them, what
//! evaluation makes of them, and what a delete, a copy, a split and an
//! inline do.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::fixture::resolver::PartStore;
use crate::fixture::{insert, len, run, run_with_prior};
use editor_core::eval::ContentKey;
use editor_core::persist::SnapshotError;
use editor_core::{
    BodyRead, CarryForwardDoor, Dimension, DocEdit, DocumentId, Drawing, DrawingFault, EditError,
    EvalError, EvalOptions, Formula, FreeValue, FreeVar, LoopProgram, Maintenance, Node,
    NodeErrorKind, NodeStanding, Operand, PersistError, ProfileDoc, ProfileProgram, RecipeNodeId,
    SlotId, SplitError, UnitSym, VarDecl, VarId, VarName, apply, inline, load, save, split,
};
use geom_core::Tol;

type Edit = DocEdit<ProfileProgram>;

fn n(name: &'static str) -> VarName {
    VarName::from_static(name)
}

fn named(name: &'static str) -> Formula {
    Formula::named(n(name), Dimension::Length)
}

fn plus(a: Formula, b: Formula) -> Formula {
    Formula::add(a, b).expect("lengths add")
}

fn applied(doc: &ProfileDoc, edit: Edit) -> editor_core::Applied<ProfileProgram> {
    apply(doc, &edit, Tol::witness()).unwrap_or_else(|e| panic!("the edit applies: {e}"))
}

fn step(doc: &ProfileDoc, edit: Edit) -> ProfileDoc {
    applied(doc, edit).doc
}

fn refused(doc: &ProfileDoc, edit: Edit) -> EditError {
    match apply(doc, &edit, Tol::witness()) {
        Ok(_) => panic!("the door refuses {edit:?}"),
        Err(e) => e,
    }
}

fn declare(doc: &ProfileDoc, name: &'static str, def: VarDecl) -> ProfileDoc {
    step(doc, DocEdit::DeclareVar { name: n(name), def })
}

fn length(value: f64) -> VarDecl {
    VarDecl::Free(FreeVar::continuous(Dimension::Length, value))
}

fn id(doc: &ProfileDoc, name: &str) -> VarId {
    doc.var_named(name).expect("declared")
}

/// A rectangle from `(x, 0)`, `w` by `h`.
fn rectangle(x: Formula, w: Formula, h: Formula) -> editor_core::AuthoredNode {
    let right = plus(x.clone(), w);
    let zero = || Formula::zero(Dimension::Length);
    Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon_expr([
                [x.clone(), zero()],
                [right.clone(), zero()],
                [right, h.clone()],
                [x, h],
            ])
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    })
}

/// A triangle, its corners typed.
fn triangle() -> editor_core::AuthoredNode {
    Node::Profile(crate::fixture::desc(vec![vec![
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
    ]]))
}

fn extrude(profile: RecipeNodeId, distance: Formula) -> editor_core::AuthoredNode {
    Node::Extrude {
        profile: profile.into(),
        distance,
        slide: editor_core::straight(),
    }
}

/// `x`, `w` and `h` declared, a rectangle that reads all three, and its
/// extrude by 1.
fn plain(seed: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty(DocumentId::derive(seed), Tol::witness());
    let doc = declare(&doc, "x", length(0.0));
    let doc = declare(&doc, "w", length(2.0));
    let doc = declare(&doc, "h", length(1.0));
    let (doc, profile) = insert(doc, rectangle(named("x"), named("w"), named("h")));
    let (doc, body) = insert(doc, extrude(profile, len(1.0)));
    (doc, profile, body)
}

fn sketch(doc: &ProfileDoc, name: &'static str, profile: RecipeNodeId) -> ProfileDoc {
    step(
        doc,
        DocEdit::Sketch {
            var: n(name).into(),
            profile,
        },
    )
}

fn set_held(doc: &ProfileDoc, name: &'static str, held: bool) -> ProfileDoc {
    step(
        doc,
        DocEdit::SetHeld {
            var: n(name).into(),
            held,
        },
    )
}

/// [`plain`] with `w` and `h` sketched, both held.
fn drawn(seed: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, profile, body) = plain(seed);
    let doc = sketch(&doc, "w", profile);
    let doc = sketch(&doc, "h", profile);
    let doc = set_held(&doc, "w", true);
    (set_held(&doc, "h", true), profile, body)
}

fn failure(doc: &ProfileDoc, node: RecipeNodeId) -> NodeErrorKind {
    let ev = run(doc, &EvalOptions::default());
    match ev.node_error(node) {
        Some(e) => e.kind.clone(),
        None => panic!("{node:?} refuses: {:?}", ev.usable(node).err()),
    }
}

fn key(doc: &ProfileDoc, node: RecipeNodeId) -> ContentKey {
    let ev = run(doc, &EvalOptions::default());
    ev.value(node).expect("it builds").content_key
}

/// The values of `profile`'s drawing that have a name, by it: a number
/// typed in a step is a variable that the profile reads too.
fn beside(doc: &ProfileDoc, profile: RecipeNodeId) -> BTreeMap<String, f64> {
    let values = doc.drawing(profile).expect("it is drawn").values;
    let named = values.into_iter().filter_map(|(var, value)| {
        let FreeValue::Continuous(value) = value else {
            return None;
        };
        Some((doc.var_name(var)?.as_str().to_owned(), value))
    });
    named.collect()
}

fn round_trip(doc: &ProfileDoc) -> String {
    let text = save(doc, Tol::witness()).unwrap_or_else(|e| panic!("it saves: {e}"));
    let back = load(&text, Tol::witness()).unwrap_or_else(|e| panic!("it loads: {e}"));
    assert!(back.bit_eq(doc), "a load gives back every bit");
    assert_eq!(save(&back, Tol::witness()).unwrap(), text, "and its text");
    text
}

fn load_fault(text: &str) -> DrawingFault {
    match load(text, Tol::witness()) {
        Err(PersistError::Snapshot(SnapshotError::Drawing { fault })) => *fault,
        Err(other) => panic!("the load refuses the drawing, not: {other}"),
        Ok(_) => panic!("the load refuses the drawing"),
    }
}

// ---------------------------------------------------------- evaluation

/// Held numbers are what they were drawn at: the profile builds what the
/// same numbers build free. Let one go and it refuses, naming that one;
/// let both go and it names both, and what reads the profile is poisoned
/// by it.
#[test]
fn held_numbers_build_and_every_loose_one_is_named() {
    let (free, _, _) = plain("sketched-build");
    let (doc, profile, body) = drawn("sketched-build");
    let volume = |doc: &ProfileDoc| {
        let ev = run(doc, &EvalOptions::default());
        let value = ev.value(profile).expect("the profile builds");
        format!("{:?}", value.payload)
    };
    assert_eq!(volume(&doc), volume(&free), "the drawn outline is built");

    let (w, h) = (id(&doc, "w"), id(&doc, "h"));
    let one = set_held(&doc, "h", false);
    let NodeErrorKind::LooseNumbers { numbers } = failure(&one, profile) else {
        panic!("the profile refuses the loose number");
    };
    assert_eq!(numbers, vec![h]);
    let both = set_held(&one, "w", false);
    assert_eq!(both.loose_in(profile), vec![w, h]);
    let kind = failure(&both, profile);
    let NodeErrorKind::LooseNumbers { numbers } = &kind else {
        panic!("the profile refuses the loose numbers: {kind}");
    };
    assert_eq!(*numbers, vec![w, h]);
    let ev = run(&both, &EvalOptions::default());
    assert_eq!(
        ev.usable(body).err(),
        Some(NodeStanding::Poisoned {
            node: body,
            through: profile
        })
    );
}

/// `profile`'s rectangle written again with the width `name`.
fn set_program_width(doc: &ProfileDoc, profile: RecipeNodeId, name: &'static str) -> ProfileDoc {
    let Node::Profile(program) = rectangle(named("x"), named(name), named("h")) else {
        panic!("a rectangle is a profile");
    };
    let held = doc.node(profile).expect("it is live");
    let Node::Profile(held) = held else {
        panic!("it is a profile");
    };
    let ids = held
        .ids
        .iter()
        .map(|ids| ids.iter().copied().map(Some).collect());
    step(
        doc,
        DocEdit::SetProgram {
            node: profile,
            ids: ids.collect(),
            loops: program.loops,
            fresh: Vec::new(),
        },
    )
}

/// `profile`'s outline drawn again as [`triangle`], every number typed.
fn retyped(doc: &ProfileDoc, profile: RecipeNodeId) -> ProfileDoc {
    let Node::Profile(program) = triangle() else {
        panic!("a triangle is a profile");
    };
    // Each step is a new one, as many as the triangle has where it stands.
    let (aside, at) = insert(doc.clone(), triangle());
    let Some(Node::Profile(stands)) = aside.node(at) else {
        panic!("a triangle is a profile");
    };
    step(
        doc,
        DocEdit::SetProgram {
            node: profile,
            ids: stands.ids.iter().map(|ids| vec![None; ids.len()]).collect(),
            loops: program.loops,
            fresh: Vec::new(),
        },
    )
}

/// A named number whose step is dropped still stands, and still has
/// nothing that fixes it.
#[test]
fn a_loose_number_that_no_step_reads_refuses_too() {
    let (doc, profile, _) = plain("sketched-unread");
    let doc = declare(&doc, "spare", length(3.0));
    let doc = set_program_width(&doc, profile, "spare");
    let doc = retyped(&sketch(&doc, "spare", profile), profile);
    assert!(round_trip(&doc).contains("drawings"), "the row stands too");
    let NodeErrorKind::LooseNumbers { numbers } = failure(&doc, profile) else {
        panic!("the profile refuses the loose number");
    };
    assert_eq!(numbers, vec![id(&doc, "spare")]);
}

/// A loose number has no value, and one held has the value it was drawn
/// at, for whoever asks for a variable's.
#[test]
fn a_loose_number_has_no_value() {
    let (doc, _, _) = drawn("sketched-value");
    let w = id(&doc, "w");
    let env = doc.var_env::<f64>();
    assert_eq!(
        editor_core::eval_var(w, Dimension::Length, &env).unwrap(),
        2.0
    );
    let env = set_held(&doc, "w", false).var_env::<f64>();
    assert_eq!(
        editor_core::eval_var(w, Dimension::Length, &env),
        Err(EvalError::LooseNumber { var: w })
    );
}

/// A number that was drawn moves with what fixes it, so it has no
/// certified interval of its own, held or not, by name or at a slot that
/// reads it.
#[test]
fn a_sketched_number_has_no_range_of_its_own() {
    use editor_core::range::{RangeField, RangeRefusal, RangeSeed, derive};
    let (doc, _, _) = drawn("sketched-range");
    let (doc, under) = insert(doc, rectangle(len(0.0), len(1.0), len(1.0)));
    let (doc, reader) = insert(doc, extrude(under, named("w")));
    let w = id(&doc, "w");
    for field in [
        RangeField::Param(w),
        RangeField::Slot {
            node: reader,
            slot: SlotId::Distance,
        },
    ] {
        let refusal = derive(&doc, &field, RangeSeed::symmetric(0.25), Tol::witness());
        assert!(
            matches!(&refusal, Err(RangeRefusal::ParamIsSketched { param }) if param.id() == w),
            "{refusal:?}"
        );
    }
}

// --------------------------------------------------------- content key

/// The key covers the drawing, whole: where a number is drawn, and each
/// value that stood beside it. It covers nothing of a profile with
/// nothing sketched, and not the unit that a number is written in.
#[test]
fn the_key_covers_the_drawing_and_the_values_beside_its_numbers() {
    let (doc, profile, body) = drawn("sketched-key");
    let (w, x) = (id(&doc, "w"), id(&doc, "x"));
    let stands = key(&doc, profile);

    let mut moved = doc.drawing(profile).unwrap();
    moved.numbers.insert(w, 2.5);
    let redraw = |drawing| step(&doc, DocEdit::Redraw { profile, drawing });
    assert_ne!(stands, key(&redraw(moved), profile), "the number moved");

    let mut beside = doc.drawing(profile).unwrap();
    beside.values.insert(x, FreeValue::Continuous(7.0));
    let beside = redraw(beside);
    assert!(!beside.bit_eq(&doc), "the drawing is another");
    assert_ne!(stands, key(&beside, profile), "a value beside it moved");
    assert_eq!(doc.diff(&beside).drawings, vec![profile]);
    let before = run(&doc, &EvalOptions::default());
    assert_eq!(run_with_prior(&doc, &before).recomputed, 0);
    let after = run_with_prior(&beside, &before);
    assert!(after.usable(body).is_ok());
    assert_eq!(after.recomputed, 2, "the profile and its extrude");
}

// --------------------------------------------------------- the drawing

/// A changed value writes nothing (W4). The next act that draws writes
/// every value beside the numbers as it stands then (W1), and the numbers
/// drawn before it stay where they were.
#[test]
fn a_changed_value_leaves_the_drawing_alone() {
    let (doc, profile, _) = plain("sketched-drawing");
    assert_eq!(doc.drawing(profile), None, "nothing is drawn yet");
    let (x, w, h) = (id(&doc, "x"), id(&doc, "w"), id(&doc, "h"));
    let doc = sketch(&doc, "w", profile);
    let first = doc.drawing(profile).unwrap();
    assert_eq!(first.numbers, BTreeMap::from([(w, 2.0)]));
    let value = |v| FreeValue::Continuous(v);
    assert_eq!(first.values.get(&x), Some(&value(0.0)));
    assert_eq!(first.values.get(&h), Some(&value(1.0)));
    assert!(!first.values.contains_key(&w), "its own number is no value");

    let set = |doc: &ProfileDoc, name: &'static str, v: f64| {
        step(
            doc,
            DocEdit::SetVarValue {
                var: n(name).into(),
                value: value(v),
            },
        )
    };
    let moved = set(&doc, "x", 5.0);
    assert_eq!(moved.drawing(profile).unwrap(), first, "a changed value");

    let both = sketch(&moved, "h", profile);
    let drawing = both.drawing(profile).unwrap();
    assert_eq!(drawing.numbers, BTreeMap::from([(w, 2.0), (h, 1.0)]));
    assert_eq!(beside(&both, profile), BTreeMap::from([("x".into(), 5.0)]));

    let last = set(&both, "x", 8.0);
    assert_eq!(last.drawing(profile), Some(drawing));
    let again = last.redrawn(profile).unwrap();
    assert_eq!(again.values.get(&x), Some(&value(8.0)));
    let doc = step(
        &last,
        DocEdit::Redraw {
            profile,
            drawing: again.clone(),
        },
    );
    assert_eq!(doc.drawing(profile), Some(again));
}

/// A number made ordinary is an act on the drawing too: each value beside
/// the numbers that are left is written as it stands, the number's own
/// where it was drawn, and what is worked out from it as that gives it.
#[test]
fn a_number_made_ordinary_writes_the_values_whole() {
    let (doc, profile, _) = plain("sketched-ordinary-whole");
    let doc = declare(&doc, "past", VarDecl::defined(plus(named("w"), named("x"))));
    let doc = set_program_width(&doc, profile, "past");
    // `w` loose: it has a place in its drawing, if no value.
    let doc = sketch(&sketch(&doc, "w", profile), "h", profile);
    let doc = step(
        &doc,
        DocEdit::SetVarValue {
            var: n("x").into(),
            value: FreeValue::Continuous(5.0),
        },
    );
    let doc = step(
        &doc,
        DocEdit::DefineVar {
            var: n("w").into(),
            def: length(6.0),
            fresh: Vec::new(),
        },
    );
    let value = |name: &str| {
        doc.drawing(profile)
            .unwrap()
            .values
            .get(&id(&doc, name))
            .copied()
    };
    assert_eq!(value("x"), Some(FreeValue::Continuous(5.0)));
    assert_eq!(value("w"), Some(FreeValue::Continuous(2.0)));
    assert_eq!(value("past"), Some(FreeValue::Continuous(7.0)));
}

/// A value recorded as read leaves the drawing when it comes to be worked
/// out from the profile's own number, and a redraw may not write it back.
#[test]
fn what_its_own_number_gives_is_no_value_that_it_reads() {
    let (doc, profile, _) = plain("sketched-own");
    let doc = sketch(&doc, "w", profile);
    let (x, h) = (id(&doc, "x"), id(&doc, "h"));
    assert!(doc.drawing(profile).unwrap().values.contains_key(&x));
    let doc = step(
        &doc,
        DocEdit::DefineVar {
            var: n("x").into(),
            def: VarDecl::defined(plus(named("w"), named("w"))),
            fresh: Vec::new(),
        },
    );
    let drawing = doc.drawing(profile).unwrap();
    assert!(drawing.values.contains_key(&h) && !drawing.values.contains_key(&x));
    round_trip(&doc);
    let mut back = drawing;
    back.values.insert(x, FreeValue::Continuous(4.0));
    let error = refused(
        &doc,
        DocEdit::Redraw {
            profile,
            drawing: back,
        },
    );
    assert!(
        matches!(&error, EditError::Drawing { fault }
            if matches!(&**fault, DrawingFault::OwnNumber { var, .. } if var.id() == x)),
        "{error:?}"
    );
}

/// Another profile's loose number has no value to record, and neither has
/// what is worked out from one, so the drawing leaves both out and a
/// redraw does not ask for them.
#[test]
fn anothers_loose_number_has_no_value_to_record() {
    let (doc, first, _) = plain("sketched-others-loose");
    let doc = declare(&doc, "past", VarDecl::defined(plus(named("w"), named("h"))));
    let doc = declare(&doc, "s", length(1.5));
    let doc = sketch(&doc, "w", first);
    let (doc, second) = insert(doc, rectangle(named("w"), named("past"), named("s")));
    let doc = sketch(&doc, "s", second);
    let reads = |doc: &ProfileDoc| beside(doc, second).into_keys().collect::<Vec<_>>();
    assert_eq!(reads(&doc), ["h"]);
    let again = |doc: &ProfileDoc| {
        step(
            doc,
            DocEdit::Redraw {
                profile: second,
                drawing: doc.redrawn(second).unwrap(),
            },
        )
    };
    assert_eq!(reads(&again(&doc)), reads(&doc));
    let held = reads(&again(&set_held(&doc, "w", true)));
    assert_eq!(held, ["h", "past", "w"]);
}

/// A length that slides the frame a profile is drawn on is read by the
/// profile's own operand, in no step of it.
#[test]
fn a_length_in_the_frame_is_read_and_is_not_drawn() {
    let (doc, first, _) = plain("sketched-slid");
    let doc = declare(&doc, "up", length(0.75));
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let on = |by: &'static str| {
        use editor_core::pose::{PoseDef, PoseRole, RoleRead};
        let frame = Operand::Var(doc.output(datum, 0).expect("a datum defines its frame"));
        Some(editor_core::DrawnOn {
            frame: Operand::Pose(Box::new(PoseDef::Slide {
                pose: RoleRead::plain(frame.clone()),
                along: RoleRead::through(frame, PoseRole::Z),
                by: named(by),
            })),
            faces: Vec::new(),
        })
    };
    let drawn_on = |by| DocEdit::SetDrawnOn {
        node: first,
        on: on(by),
    };
    let slid = step(&doc, drawn_on("up"));
    let sketched = sketch(&slid, "w", first);
    let up = id(&slid, "up");
    assert_eq!(
        sketched.drawing(first).unwrap().values.get(&up),
        Some(&FreeValue::Continuous(0.75))
    );
    let error = refused(
        &slid,
        DocEdit::Sketch {
            var: up.into(),
            profile: first,
        },
    );
    assert!(
        matches!(&error, EditError::Drawing { fault }
            if matches!(&**fault, DrawingFault::NoStepReads { var, .. } if var.id() == up)),
        "{error:?}"
    );

    // A frame that reads a number of the profile drawn on it stands on
    // itself; one that reads another's number stands on that one.
    let error = refused(&sketched, drawn_on("w"));
    assert!(matches!(error, EditError::WouldCycle { .. }), "{error:?}");
    let (doc, second) = insert(sketched, rectangle(len(0.0), len(1.0), len(1.0)));
    let doc = step(
        &doc,
        DocEdit::SetDrawnOn {
            node: second,
            on: on("w"),
        },
    );
    assert_eq!(doc.upstream(second), vec![datum, first]);
    assert_eq!(
        run(&doc, &EvalOptions::default()).usable(second).err(),
        Some(NodeStanding::Poisoned {
            node: second,
            through: first
        })
    );
}

/// A profile that reads nothing beside its own number has a drawing with
/// no value beside it, and a file says nothing of one.
#[test]
fn a_drawing_with_no_value_beside_it_is_no_row() {
    let doc = ProfileDoc::empty(DocumentId::derive("sketched-alone"), Tol::witness());
    let doc = declare(&doc, "r", length(1.0));
    let circle = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Circle {
                centre: [named("r"), named("r")],
                radius: named("r"),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    });
    let (doc, profile) = insert(doc, circle);
    let doc = sketch(&doc, "r", profile);
    let drawing = doc.drawing(profile).unwrap();
    assert_eq!(drawing.numbers.len(), 1);
    assert!(drawing.values.is_empty());
    assert!(!round_trip(&doc).contains("drawings"));
}

/// What the profile reads is found however far up: through a definition,
/// and through what it is drawn on, down to the depth of the body that a
/// datum's face belongs to. What is worked out from its own number is not
/// a value that it reads.
#[test]
fn the_values_read_are_found_however_far_up() {
    use editor_core::pose::{PoseRole, RoleRead};
    use editor_core::{DrawnOn, Mate, MateSense, Orientation, Sensed, SignedAxis};
    let doc = ProfileDoc::empty(DocumentId::derive("sketched-far-up"), Tol::witness());
    let doc = declare(&doc, "depth", length(0.5));
    let doc = declare(&doc, "base", length(1.0));
    let doc = declare(
        &doc,
        "twice",
        VarDecl::defined(plus(named("base"), named("base"))),
    );
    let doc = declare(&doc, "w", length(0.25));
    let doc = declare(
        &doc,
        "past",
        VarDecl::defined(plus(named("w"), named("base"))),
    );
    let doc = declare(&doc, "aside", length(9.0));
    let (doc, under) = insert(doc, rectangle(len(0.0), len(4.0), len(4.0)));
    let (doc, block) = insert(doc, extrude(under, named("depth")));
    let (doc, copy) = insert(
        doc,
        crate::fixture::stood(BodyRead::plain(Operand::from(block))),
    );
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    let top = Operand::select(
        BodyRead::plain(Operand::from(copy)),
        vec![crate::fixture::fname(
            block,
            editor_core::test_support::cap_role(
                &doc,
                block,
                editor_core::CapEnd::End,
                Tol::witness(),
            ),
        )],
    );
    let mate = Mate {
        on: RoleRead::through(Operand::Var(frame), PoseRole::Xy),
        to: crate::fixture::plane(top).into(),
        sensed: Some(Sensed {
            sense: MateSense::Same,
            orient: Orientation::new(SignedAxis::PlusX, SignedAxis::PlusZ).expect("two axes"),
        }),
    };
    let (doc, _) = crate::fixture::mated(doc, datum, mate, &[]);
    let (doc, profile) = insert(doc, rectangle(named("twice"), named("w"), named("past")));
    let doc = step(
        &doc,
        DocEdit::SetDrawnOn {
            node: profile,
            on: Some(DrawnOn {
                frame: Operand::Var(frame),
                faces: Vec::new(),
            }),
        },
    );
    let doc = set_held(&sketch(&doc, "w", profile), "w", true);
    let values = doc.drawing(profile).unwrap().values;
    for (name, held) in [
        ("depth", Some(0.5)),
        ("base", Some(1.0)),
        ("twice", Some(2.0)),
        ("w", None),
        ("past", None),
        ("aside", None),
    ] {
        assert_eq!(
            values.get(&id(&doc, name)),
            held.map(FreeValue::Continuous).as_ref(),
            "{name}"
        );
    }
    assert!(
        run(&doc, &EvalOptions::default()).usable(profile).is_ok(),
        "and it builds"
    );
}

/// Giving a number a value of its own takes it out of the numbers and
/// leaves where it was drawn among the values; the last one takes the
/// drawing with it.
#[test]
fn a_number_made_ordinary_leaves_where_it_was_drawn() {
    let (doc, profile, _) = drawn("sketched-ordinary");
    let (w, h) = (id(&doc, "w"), id(&doc, "h"));
    let define = |doc: &ProfileDoc, name: &'static str, def| {
        step(
            doc,
            DocEdit::DefineVar {
                var: n(name).into(),
                def,
                fresh: Vec::new(),
            },
        )
    };
    let one = define(&doc, "w", length(6.0));
    let drawing = one.drawing(profile).unwrap();
    assert_eq!(drawing.numbers, BTreeMap::from([(h, 1.0)]));
    assert_eq!(drawing.values.get(&w), Some(&FreeValue::Continuous(2.0)));
    // Worked out from a number that is still sketched, it is no value read.
    let from_h = define(&doc, "w", VarDecl::defined(plus(named("h"), named("h"))));
    assert!(!from_h.drawing(profile).unwrap().values.contains_key(&w));

    let none = define(&one, "h", length(1.0));
    assert_eq!(none.drawing(profile), None);
    let text = round_trip(&none);
    assert!(!text.contains("drawings"), "no row is left: {text}");
}

// ----------------------------------------------------------- the edits

/// Each door refuses what no document may hold, by its own words.
#[test]
fn the_doors_refuse_what_no_document_may_hold() {
    let (doc, profile, body) = drawn("sketched-doors");
    let doc = declare(&doc, "k", VarDecl::Free(FreeVar::Count { value: 3 }));
    let doc = declare(
        &doc,
        "twice",
        VarDecl::defined(plus(named("x"), named("x"))),
    );
    let (w, x, k) = (id(&doc, "w"), id(&doc, "x"), id(&doc, "k"));
    let doc = declare(&doc, "aside", length(9.0));
    let aside = id(&doc, "aside");
    let other = declare(&doc, "s", length(1.0));
    let (other, second) = insert(other, rectangle(named("w"), named("s"), len(1.0)));
    let doc = crate::sketched_numbers::sketch(&other, "s", second);
    let s = id(&doc, "s");
    let body_var = doc.output(body, 0).expect("an extrude's body");
    let sketch = |name, profile| DocEdit::Sketch {
        var: n(name).into(),
        profile,
    };
    let is = |edit: Edit, what: &str, holds: &dyn Fn(&EditError) -> bool| {
        let error = refused(&doc, edit);
        assert!(holds(&error), "{what}: {error:?}");
    };
    let fault = |edit: Edit, what: &str, holds: &dyn Fn(&DrawingFault) -> bool| {
        is(
            edit,
            what,
            &|e| matches!(e, EditError::Drawing { fault } if holds(fault)),
        );
    };
    is(
        sketch("k", profile),
        "a count",
        &|e| matches!(e, EditError::CountSketched { var } if var.id() == k),
    );
    is(
        sketch("twice", profile),
        "a formula",
        &|e| matches!(e, EditError::NotAFreeVar { door, .. } if *door == CarryForwardDoor::Sketch),
    );
    is(
        sketch("w", profile),
        "sketched already",
        &|e| matches!(e, EditError::VarIsSketched { var, .. } if var.id() == w),
    );
    fault(
        sketch("x", body),
        "in an extrude",
        &|f| matches!(f, DrawingFault::NotAProfile { node } if node.id() == body),
    );
    fault(
        sketch("aside", profile),
        "a number that no step reads",
        &|f| matches!(f, DrawingFault::NoStepReads { var, .. } if var.id() == aside),
    );
    is(
        DocEdit::SetHeld {
            var: x.into(),
            held: true,
        },
        "a hold on a free variable",
        &|e| matches!(e, EditError::NotSketched { var } if var.id() == x),
    );
    is(
        DocEdit::SetHeld {
            var: n("nobody").into(),
            held: true,
        },
        "a hold on nothing",
        &|e| matches!(e, EditError::UnknownVar { door, .. } if *door == CarryForwardDoor::Hold),
    );
    is(
        DocEdit::SetVarValue {
            var: w.into(),
            value: FreeValue::Continuous(3.0),
        },
        "a value typed over a drawn one",
        &|e| {
            matches!(e, EditError::VarIsSketched { profile: at, door, .. }
                if at.id() == profile && *door == CarryForwardDoor::Value)
        },
    );
    is(
        DocEdit::SetVarUnit {
            var: w.into(),
            unit: UnitSym::from_def(&quantity::DEG.def()),
        },
        "an angle's unit on a length",
        &|e| matches!(e, EditError::VarUnitMismatch { .. }),
    );

    let redraw = |numbers: &[(VarId, f64)], values: &[(VarId, FreeValue)]| DocEdit::Redraw {
        profile,
        drawing: Drawing {
            numbers: numbers.iter().copied().collect(),
            values: values.iter().copied().collect(),
        },
    };
    let number = FreeValue::Continuous;
    fault(
        redraw(&[(x, 1.0)], &[]),
        "a free variable",
        &|f| matches!(f, DrawingFault::NotDrawnHere { var, .. } if var.id() == x),
    );
    fault(
        redraw(&[(s, 1.0)], &[(x, number(0.0))]),
        "another profile's number",
        &|f| {
            matches!(f, DrawingFault::NotDrawnHere { var, profile: at }
                if var.id() == s && at.id() == profile)
        },
    );
    fault(
        redraw(&[], &[(x, number(0.0)), (aside, number(9.0))]),
        "a value that the profile does not read",
        &|f| matches!(f, DrawingFault::NotRead { var, .. } if var.id() == aside),
    );
    fault(
        redraw(&[], &[(x, number(0.0)), (body_var, number(9.0))]),
        "a value for a body",
        &|f| matches!(f, DrawingFault::Type { var, .. } if var.id() == body_var),
    );
    fault(redraw(&[(w, 1.0)], &[]), "a value left out", &|f| {
        matches!(f, DrawingFault::Missing { vars, .. }
                if vars.iter().any(|var| var.id() == x))
    });
    fault(
        redraw(&[(w, f64::NAN)], &[]),
        "no number",
        &|f| matches!(f, DrawingFault::NonFinite { var, .. } if var.id() == w),
    );
    fault(
        redraw(&[], &[(x, number(f64::INFINITY))]),
        "no value",
        &|f| matches!(f, DrawingFault::NonFinite { var, .. } if var.id() == x),
    );
    fault(
        redraw(&[], &[(w, number(1.0))]),
        "its own number",
        &|f| matches!(f, DrawingFault::OwnNumber { var, .. } if var.id() == w),
    );
    fault(
        redraw(&[], &[(k, number(1.0))]),
        "a count's type",
        &|f| matches!(f, DrawingFault::Type { var, .. } if var.id() == k),
    );
    fault(
        redraw(&[], &[(x, FreeValue::Count(1))]),
        "a length's type",
        &|f| matches!(f, DrawingFault::Type { var, .. } if var.id() == x),
    );
    let gone = step(&doc, DocEdit::DeleteVar { var: x.into() });
    let left = gone.drawing(profile).unwrap();
    assert!(!left.values.contains_key(&x), "it left the drawing");
    round_trip(&gone);
    assert!(matches!(
        refused(&gone, redraw(&[], &[(x, number(1.0))])),
        EditError::Drawing { fault } if matches!(*fault, DrawingFault::NoSuchVariable { .. })
    ));
    let (bare, other, _) = plain("sketched-doors-bare");
    assert!(matches!(
        refused(&bare, DocEdit::Redraw { profile: other, drawing: Drawing::default() }),
        EditError::Drawing { fault } if matches!(*fault, DrawingFault::NothingSketched { .. })
    ));
}

/// A number is drawn at its own kind, an angle and a scalar as much as a
/// length, and whether it is held is part of what it is.
#[test]
fn an_angle_and_a_scalar_are_drawn_too() {
    let doc = ProfileDoc::empty(DocumentId::derive("sketched-kinds"), Tol::witness());
    let dims = [
        ("lean", Dimension::Angle, 0.5),
        ("size", Dimension::Scalar, 2.0),
    ];
    let doc = dims.iter().fold(doc, |doc, &(name, dim, value)| {
        declare(&doc, name, VarDecl::Free(FreeVar::continuous(dim, value)))
    });
    let times = |by: Formula| Formula::mul(by, len(1.0)).expect("a length");
    let circle = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Circle {
                centre: [
                    times(
                        Formula::cos(Formula::named(n("lean"), Dimension::Angle))
                            .expect("a cosine"),
                    ),
                    len(0.0),
                ],
                radius: times(Formula::named(n("size"), Dimension::Scalar)),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    });
    let (doc, profile) = insert(doc, circle);
    let loose = dims
        .iter()
        .fold(doc, |doc, &(name, ..)| sketch(&doc, name, profile));
    let doc = dims
        .iter()
        .fold(loose.clone(), |doc, &(name, ..)| set_held(&doc, name, true));
    for (name, dim, value) in dims {
        let var = id(&doc, name);
        assert_eq!(doc.sketched(var).unwrap().dim(), dim, "{name}");
        assert_eq!(
            doc.var(var).unwrap().kind().dimension(),
            Some(dim),
            "{name}"
        );
        let read = editor_core::eval_var(var, dim, &doc.var_env::<f64>());
        assert_eq!(read, Ok(value), "{name}");
    }
    assert!(run(&doc, &EvalOptions::default()).usable(profile).is_ok());
    assert!(!doc.bit_eq(&loose), "a hold is part of the document");
    round_trip(&doc);
    round_trip(&loose);
}

/// Sketching a number changes what evaluates, and redrawing one only what
/// it evaluates to. The tolerance that a sketched number loses is said.
#[test]
fn a_sketch_is_structural_and_says_what_it_drops() {
    let (doc, profile, _) = plain("sketched-record");
    let w = id(&doc, "w");
    let sketch = || DocEdit::Sketch {
        var: w.into(),
        profile,
    };
    let bare = applied(&doc, sketch());
    assert!(bare.record.structural);
    assert!(bare.maintenance.is_empty(), "{:?}", bare.maintenance);
    let redrawn = applied(
        &bare.doc,
        DocEdit::Redraw {
            profile,
            drawing: bare.doc.redrawn(profile).unwrap(),
        },
    );
    assert!(!redrawn.record.structural);

    let band = editor_core::Distribution::Normal { sigma: 0.001 };
    let doc = step(
        &doc,
        DocEdit::SetVarDistribution {
            var: w.into(),
            distribution: Some(band),
        },
    );
    assert_eq!(
        applied(&doc, sketch()).maintenance,
        vec![Maintenance::ToleranceDropped {
            var: doc.spoken_var(w),
            distribution: band,
        }]
    );
}

/// An action that draws a profile of its own and deletes it again took
/// nothing from the document that it started from.
#[test]
fn what_an_action_mints_and_removes_is_not_reported() {
    let doc = ProfileDoc::empty(DocumentId::derive("sketched-action"), Tol::witness());
    let mut action = editor_core::Recording::start(&doc, Tol::witness());
    let band = editor_core::Distribution::Normal { sigma: 0.001 };
    let mut free = FreeVar::continuous(Dimension::Length, 1.0);
    if let FreeVar::Continuous { distribution, .. } = &mut free {
        *distribution = Some(band);
    }
    action
        .apply(DocEdit::DeclareVar {
            name: n("w"),
            def: VarDecl::Free(free),
        })
        .expect("it declares");
    let profile = action
        .apply(DocEdit::InsertNode {
            node: Box::new(rectangle(len(0.0), named("w"), len(1.0))),
            fresh: Vec::new(),
        })
        .expect("it inserts")
        .expect("a node");
    for edit in [
        DocEdit::Sketch {
            var: n("w").into(),
            profile,
        },
        DocEdit::DeleteNode { id: profile },
    ] {
        action.apply(edit).expect("it applies");
    }
    let done = action.finish().expect("it finishes");
    assert!(
        done.doc.var_named("w").is_none(),
        "it went with its profile"
    );
    let of_numbers = |row: &&Maintenance| {
        matches!(
            row,
            Maintenance::SketchedNumberRemoved { .. } | Maintenance::ToleranceDropped { .. }
        )
    };
    assert_eq!(done.maintenance.iter().filter(of_numbers).count(), 0);
}

/// The unit a number is written in is its own to change, and is no part
/// of what it is.
#[test]
fn a_sketched_number_takes_another_unit() {
    let (doc, profile, _) = drawn("sketched-unit");
    let w = id(&doc, "w");
    let unit = UnitSym::from_def(&quantity::MM.def());
    let doc_mm = step(
        &doc,
        DocEdit::SetVarUnit {
            var: w.into(),
            unit,
        },
    );
    assert_eq!(doc_mm.sketched(w).unwrap().unit, unit);
    assert!(doc_mm.bit_eq(&doc));
    assert_eq!(key(&doc_mm, profile), key(&doc, profile));
}

// ------------------------------------------------- reads from elsewhere

/// A formula elsewhere reads a named number, and depends on its profile:
/// it is evaluated after it, poisoned by it, and has the number's value
/// when it builds.
#[test]
fn a_read_from_elsewhere_depends_on_the_profile() {
    let (doc, profile, _) = drawn("sketched-elsewhere");
    let doc = declare(&doc, "deep", VarDecl::defined(plus(named("w"), len(0.5))));
    let (doc, under) = insert(doc, rectangle(len(0.0), len(1.0), len(1.0)));
    let (doc, reader) = insert(doc, extrude(under, named("deep")));
    assert_eq!(doc.upstream(reader), vec![under, profile]);
    assert!(doc.upstream(profile).is_empty(), "its own steps are inside");
    assert!(
        run(&doc, &EvalOptions::default()).usable(reader).is_ok(),
        "held, the number has a value"
    );
    let loose = set_held(&doc, "h", false);
    assert_eq!(
        run(&loose, &EvalOptions::default()).usable(reader).err(),
        Some(NodeStanding::Poisoned {
            node: reader,
            through: profile
        }),
        "any loose number of the profile stops it"
    );

    // A second profile that reads it reads a value of the first's.
    let doc = declare(&doc, "s", length(1.5));
    let (doc, second) = insert(doc, rectangle(len(0.0), named("w"), named("s")));
    let doc = sketch(&doc, "s", second);
    let values = doc.drawing(second).unwrap().values;
    assert_eq!(
        values.get(&id(&doc, "w")),
        Some(&FreeValue::Continuous(2.0))
    );
    assert!(
        !values.contains_key(&id(&doc, "h")),
        "and nothing beyond it: {values:?}"
    );
}

/// Two profiles that read each other's numbers are a loop, refused at the
/// edit that closes it.
#[test]
fn profiles_that_read_each_others_numbers_are_a_loop() {
    let (doc, first, _) = plain("sketched-loop");
    let (doc, second) = insert(doc, rectangle(len(0.0), named("w"), named("h")));
    let doc = sketch(&doc, "w", first);
    let edit = DocEdit::Sketch {
        var: n("h").into(),
        profile: second,
    };
    let error = refused(&doc, edit);
    assert!(matches!(error, EditError::WouldCycle { .. }), "{error:?}");
}

// ------------------------------------------------------ delete and copy

/// The numbers sketched in a profile go with it, named and not, and so
/// does its drawing. A named one is reported, and its reader elsewhere is
/// left unresolved.
#[test]
fn a_deleted_profile_takes_its_numbers() {
    let (doc, profile, body) = drawn("sketched-delete");
    let (doc, under) = insert(doc, rectangle(len(0.0), len(1.0), len(1.0)));
    let (doc, reader) = insert(doc, extrude(under, named("w")));
    let (w, h) = (id(&doc, "w"), id(&doc, "h"));
    let doc = step(&doc, DocEdit::DeleteNode { id: body });
    let gone = applied(&doc, DocEdit::DeleteNode { id: profile });
    for var in [w, h] {
        assert!(gone.doc.var(var).is_none());
        assert!(
            gone.maintenance.iter().any(|row| matches!(
                row,
                Maintenance::SketchedNumberRemoved { var: at, profile: from }
                    if at.id() == var && from.id() == profile
            )),
            "{:?}",
            gone.maintenance
        );
    }
    let kind = failure(&gone.doc, reader);
    assert!(
        matches!(&kind, NodeErrorKind::Expr { source: EvalError::UnresolvedVar { var }, .. } if *var == w),
        "{kind}"
    );
    round_trip(&gone.doc);
}

/// A number typed in a step is sketched without a name. It goes with its
/// step, and a named one, or the drawing of another, does not.
#[test]
fn a_dropped_step_takes_its_unnamed_number() {
    let doc = ProfileDoc::empty(DocumentId::derive("sketched-step"), Tol::witness());
    let (doc, profile) = insert(doc, triangle());
    let slots = doc.node(profile).unwrap().own_slots();
    let read = |doc: &ProfileDoc, slot| doc.slot(profile, slot).expect("a step reads it");
    let (moved, stays) = (read(&doc, slots[2]), read(&doc, slots[4]));
    let sketch = |doc: &ProfileDoc, var: VarId| {
        step(
            doc,
            DocEdit::Sketch {
                var: var.into(),
                profile,
            },
        )
    };
    let doc = sketch(&sketch(&doc, moved), stays);
    assert_eq!(doc.sketched_in(profile).len(), 2);
    round_trip(&doc);
    // Another number typed there means it.
    let typed = applied(
        &doc,
        DocEdit::SetParam {
            node: profile,
            slot: slots[2],
            value: len(3.0).into(),
            fresh: Vec::new(),
        },
    );
    assert!(typed.doc.var(moved).is_none(), "it went with its reader");
    assert_eq!(typed.doc.sketched_in(profile), &[stays]);
    assert_eq!(typed.doc.drawing(profile).unwrap().numbers.len(), 1);
}

/// A profile written again beside itself reads the same unnamed numbers,
/// which are drawn in one profile: refused until they are named, and never
/// copied as numbers that were meant.
#[test]
fn a_copy_never_makes_a_drawn_number_a_meant_one() {
    let doc = ProfileDoc::empty(DocumentId::derive("sketched-copy"), Tol::witness());
    let (doc, profile) = insert(doc, triangle());
    let slot = doc.node(profile).unwrap().own_slots()[2];
    let var = doc.slot(profile, slot).unwrap();
    let sketched = step(
        &doc,
        DocEdit::Sketch {
            var: var.into(),
            profile,
        },
    );
    let again = |doc: &ProfileDoc| {
        let mut node = doc.node(profile).unwrap().written(doc);
        if let Node::Profile(program) = &mut node {
            program.ids.clear();
        }
        DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        }
    };
    step(&doc, again(&doc));
    assert!(matches!(
        refused(&sketched, again(&sketched)),
        EditError::SharedVarNeedsName { var: at } if at.id() == var
    ));
    assert_eq!(sketched.written_would_not_reproduce(), vec![var]);

    let named = step(
        &sketched,
        DocEdit::RenameVar {
            var: var.into(),
            name: Some(n("reach")),
        },
    );
    let copied = applied(&named, again(&named));
    let copy = copied.record.minted.expect("the copy");
    assert!(copied.doc.sketched_in(copy).is_empty());
    assert_eq!(copied.doc.upstream(copy), vec![profile]);
}

/// A profile that moves into a part, and back out of one, takes its
/// numbers, its holds and its drawing, by the target's own ids.
#[test]
fn a_split_and_an_inline_carry_the_drawing() {
    let (doc, profile, body) = drawn("sketched-split");
    let doc = declare(&doc, "spare", length(3.0));
    let doc = sketch(&set_program_width(&doc, profile, "spare"), "spare", profile);
    let doc = set_program_width(&doc, profile, "w");
    let x = id(&doc, "x");
    let doc = step(
        &doc,
        DocEdit::SetVarValue {
            var: x.into(),
            value: FreeValue::Continuous(4.0),
        },
    );
    let (doc, kept) = insert(doc, rectangle(len(0.0), len(1.0), len(1.0)));
    let (doc, kept) = insert(doc, extrude(kept, len(1.0)));
    let (doc, _) = crate::fixture::place(doc, kept);
    let (doc, placed) = crate::fixture::place(doc, body);
    let out = split(
        &doc,
        &BTreeSet::from([profile, body, placed]),
        DocumentId::derive("sketched-split-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .unwrap_or_else(|e| panic!("the split admits the cut: {e}"));
    let same = |there: &ProfileDoc| {
        let at = there
            .ids()
            .into_iter()
            .find(|&node| !there.sketched_in(node).is_empty())
            .expect("a drawn profile");
        let drawing = there.drawing(at).unwrap();
        for (name, held, value) in [("w", true, 2.0), ("h", true, 1.0), ("spare", false, 3.0)] {
            let var = id(there, name);
            assert_eq!(there.sketched(var).unwrap().held, held, "{name}");
            assert_eq!(drawing.numbers.get(&var), Some(&value), "{name}");
        }
        assert_eq!(drawing.numbers.len(), 3);
        assert_eq!(
            drawing.values.get(&id(there, "x")),
            Some(&FreeValue::Continuous(0.0)),
            "the value as it was drawn with"
        );
        round_trip(there);
    };
    same(&out.part);
    for name in ["w", "h", "spare", "x"] {
        assert_eq!(out.remainder.var_named(name), None, "{name} moved");
    }
    assert!(
        !out.remainder_maintenance
            .iter()
            .any(|row| matches!(row, Maintenance::SketchedNumberRemoved { .. })),
        "a number that moved was not removed"
    );
    let mut store = PartStore::default();
    store.insert(out.part.clone(), Tol::witness());
    let store: Arc<dyn editor_core::PartResolver> = Arc::new(store);
    let back = inline(&out.remainder, out.instance, &store, Tol::witness())
        .unwrap_or_else(|e| panic!("it inlines: {e}"));
    same(&back.doc);

    // What is left behind may not read a number that goes.
    let (doc, reader) = insert(doc, rectangle(len(0.0), named("w"), len(1.0)));
    let refusal = split(
        &doc,
        &BTreeSet::from([profile, body, placed]),
        DocumentId::derive("sketched-split-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    );
    assert!(
        matches!(&refusal, Err(SplitError::SeveredEdge { consumer, .. }) if consumer.id() == reader),
        "{refusal:?}"
    );
}

// --------------------------------------------------------- persistence

/// A drawing is kept to the bit, a negative zero and a subnormal among
/// its numbers.
#[test]
fn a_drawing_round_trips_bit_for_bit() {
    let (doc, profile, _) = drawn("sketched-bits");
    let (w, h, x) = (id(&doc, "w"), id(&doc, "h"), id(&doc, "x"));
    let values = doc.read_by_profile(profile);
    let at = |numbers, beside| {
        let mut values = values.clone();
        values.insert(x, FreeValue::Continuous(beside));
        Drawing { numbers, values }
    };
    let doc = step(
        &doc,
        DocEdit::Redraw {
            profile,
            drawing: at(BTreeMap::from([(w, 0.1 + 0.2), (h, 5e-324)]), -0.0),
        },
    );
    let text = round_trip(&set_held(&doc, "h", false));
    let back = load(&text, Tol::witness()).unwrap();
    assert_eq!(
        back.sketched(w).unwrap().drawn.to_bits(),
        (0.1f64 + 0.2).to_bits()
    );
    let other = step(
        &doc,
        DocEdit::Redraw {
            profile,
            drawing: at(BTreeMap::new(), 0.0),
        },
    );
    assert!(!other.bit_eq(&doc), "a zero's sign is a bit of the drawing");
}

/// A row of values that one document has and another lacks tells the two
/// apart, whichever has it.
#[test]
fn a_row_on_one_side_is_a_difference() {
    let (doc, profile, _) = drawn("sketched-one-side");
    let text = round_trip(&doc);
    let at = text.find("\"drawings\"").expect("a drawing");
    let open = at + text[at..].find(['[', '{']).expect("its rows");
    let close = match &text[open..=open] {
        "[" => "[]",
        _ => "{}",
    };
    let bare = format!("{}{close}{}", &text[..open], &text[end_of(&text, open)..]);
    let bare = load(&bare, Tol::witness()).unwrap_or_else(|e| panic!("it loads: {e}"));
    assert!(bare.drawing(profile).unwrap().values.is_empty());
    for (a, b) in [(&doc, &bare), (&bare, &doc)] {
        assert!(!a.bit_eq(b));
        assert_eq!(a.diff(b).drawings, vec![profile]);
        assert!(!a.diff(b).is_empty());
    }
}

/// An id as a file spells it.
fn spelled(id: impl serde::Serialize) -> String {
    serde_json::to_string(&id).expect("an id is text")
}

/// Where the list or object that opens at `open` ends, past its bracket.
fn end_of(text: &str, open: usize) -> usize {
    let mut depth = 0;
    for (i, c) in text[open..].char_indices() {
        match c {
            '{' | '[' => depth += 1,
            '}' | ']' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return open + i + 1;
        }
    }
    panic!("nothing closes: {}", &text[open..])
}

/// The first profile's values in a file's `drawings` section, as text.
fn tail_values(section: &str) -> &str {
    let open = section.match_indices('{').nth(1).expect("its values").0;
    &section[open..end_of(section, open)]
}

/// A file that holds what no edit could have written is refused, by the
/// fault, and so is one that says a key twice.
#[test]
fn a_file_with_a_corrupt_drawing_refuses() {
    let (doc, profile, body) = drawn("sketched-files");
    let text = round_trip(&doc);
    let (w, x) = (id(&doc, "w"), id(&doc, "x"));
    let at = text.find("\"drawings\"").expect("a drawing");
    let row = &text[at..];
    assert!(row.contains(&spelled(profile)), "{row}");

    let in_drawings = |from: &str, to: &str| {
        let (head, tail) = text.split_at(at);
        assert!(tail.contains(from), "{from} in {tail}");
        format!("{head}{}", tail.replacen(from, to, 1))
    };
    let (own, value) = (spelled(w), spelled(x));
    assert!(matches!(
        load_fault(&in_drawings(&value, &own)),
        DrawingFault::OwnNumber { var, .. } if var.id() == w
    ));
    assert!(matches!(
        load_fault(&in_drawings("\"Continuous\": 0.0", "\"Count\": 0")),
        DrawingFault::Type { var, .. } if var.id() == x
    ));
    assert!(matches!(
        load_fault(&in_drawings(&spelled(profile), &spelled(body))),
        DrawingFault::NotAProfile { node } if node.id() == body
    ));
    let empty = {
        let from = tail_values(&text[at..]);
        text.replacen(from, "{}", 1)
    };
    assert!(matches!(
        load_fault(&empty),
        DrawingFault::Empty { profile: from } if from.id() == profile
    ));
    // A number drawn in a node that is no profile.
    let moved = text.replace(
        &format!("\"profile\": {}", spelled(profile)),
        &format!("\"profile\": {}", spelled(body)),
    );
    assert!(matches!(
        load_fault(&moved),
        DrawingFault::NotAProfile { node } if node.id() == body
    ));
    let twice = in_drawings(
        &value,
        &format!("{value}: {{ \"Continuous\": 1.0 }}, {value}"),
    );
    let refusal = load(&twice, Tol::witness()).expect_err("a key said twice");
    assert!(refusal.to_string().contains("duplicate"), "{refusal}");
}

/// What a slot reads when its number was drawn is a read of that number,
/// so nothing takes the drawn value for one that was typed.
#[test]
fn a_slot_says_that_it_reads_a_drawn_number() {
    let (doc, _, _) = drawn("sketched-slot");
    let (doc, under) = insert(doc, rectangle(len(0.0), len(1.0), len(1.0)));
    let (doc, body) = insert(doc, extrude(under, named("w")));
    let depth = id(&doc, "w");
    assert_eq!(doc.slot_free(body, SlotId::Distance), None);
    assert_eq!(
        doc.slot_expansion(body, SlotId::Distance),
        Some(Formula::var(depth, Dimension::Length))
    );
}
