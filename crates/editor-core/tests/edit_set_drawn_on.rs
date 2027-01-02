//! **`DocEdit::SetDrawnOn` writes a live profile's frame whole**: a free
//! profile put on a datum reads the datum's frame, and every reader
//! builds there; taken off again it is the free profile it was.
//! The door refuses what the insert door refuses of a profile's frame.

#![allow(clippy::expect_used, clippy::panic, clippy::result_large_err)]

use crate::fixture::{self, len};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::{
    CapEnd, DocEdit, DrawnOn, EditError, LoopProgram, Mate, MateSense, Node, Operand, Orientation,
    ProfileDoc, ProfileProgram, RecipeNodeId, Sensed, SignedAxis, VarId,
};
use geom_core::Tol;

/// A free unit square.
fn square() -> editor_core::AuthoredNode {
    Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
                .expect("finite corners")
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    })
}

/// A `2 × 2 × 1` block in the world, a world datum flush on its top
/// cap, and a free unit square extruded `1`: the document, the block,
/// the datum, the square and its extrude.
fn scene() -> (
    ProfileDoc,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
) {
    let doc = ProfileDoc::empty_derived("edit_set_drawn_on", Tol::witness());
    let (doc, outline) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![vec![
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 2.0),
            (0.0, 2.0),
        ]])),
    );
    let (doc, block) = fixture::insert(
        doc,
        Node::Extrude {
            profile: outline.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, copy) = fixture::insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(block))),
    );
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let own = doc.output(datum, 0).expect("a datum defines its frame");
    let top = Operand::select(
        editor_core::BodyRead::plain(Operand::from(copy)),
        vec![fixture::fname(
            block,
            editor_core::test_support::cap_role(
                &doc,
                block,
                CapEnd::End,
                geom_core::Tol::witness(),
            ),
        )],
    );
    let mate = Mate {
        on: RoleRead::through(Operand::Var(own), PoseRole::Xy),
        to: fixture::plane(top).into(),
        sensed: Some(Sensed {
            sense: MateSense::Same,
            orient: Orientation::new(SignedAxis::PlusX, SignedAxis::PlusZ).expect("two axes"),
        }),
    };
    let (doc, _) = fixture::mated(doc, datum, mate, &[]);
    let (doc, profile) = fixture::insert(doc, square());
    let (doc, boss) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (doc, block, datum, profile, boss)
}

fn apply(doc: &ProfileDoc, edit: DocEdit<ProfileProgram>) -> Result<ProfileDoc, EditError> {
    editor_core::apply(doc, &edit, Tol::witness()).map(|applied| applied.doc)
}

fn on_datum(datum: VarId) -> Option<DrawnOn<Operand>> {
    Some(DrawnOn {
        frame: Operand::Var(datum),
        faces: Vec::new(),
    })
}

/// **Free, then on the datum, then free again**: on the datum the
/// profile reads the datum's frame, its loops and step ids kept, and it
/// and its extrude build; taken off, it is the free profile it was.
#[test]
fn a_free_profile_is_put_on_a_datum_and_taken_off_again() {
    let (doc, _, datum, profile, boss) = scene();
    let free = doc.node(profile).cloned().expect("the profile");
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    let drawn = apply(
        &doc,
        DocEdit::SetDrawnOn {
            node: profile,
            on: on_datum(frame),
        },
    )
    .expect("the door puts the profile on the datum");
    let Node::Profile(mut expected) = free.clone() else {
        panic!("a profile: {free:?}");
    };
    expected.on = Some(DrawnOn {
        frame,
        faces: Vec::new(),
    });
    assert_eq!(
        drawn.node(profile),
        Some(&Node::Profile(expected)),
        "the profile is drawn on the datum's frame, its loops and step ids kept"
    );
    let ev = fixture::run(&drawn, &editor_core::EvalOptions::default());
    for (what, node) in [("profile", profile), ("extrude", boss)] {
        assert!(
            ev.usable(node).is_ok(),
            "the {what} builds on the datum: {:?}",
            ev.stand(node)
        );
    }
    let freed = apply(
        &drawn,
        DocEdit::SetDrawnOn {
            node: profile,
            on: None,
        },
    )
    .expect("the door takes the profile off");
    assert_eq!(freed.node(profile), Some(&free), "free again, as it was");
}

/// **What the door refuses**: a node that is no profile, a frame that is
/// a body, and a frame that reads the profile's own extrude.
#[test]
fn the_door_refuses_what_an_insert_refuses() {
    let (doc, block, _, profile, boss) = scene();
    let not_a_profile = apply(
        &doc,
        DocEdit::SetDrawnOn {
            node: boss,
            on: None,
        },
    );
    assert!(
        matches!(not_a_profile, Err(EditError::SetDrawnOnNonProfile { .. })),
        "an extrude is drawn on nothing: {not_a_profile:?}"
    );
    let a_body = apply(
        &doc,
        DocEdit::SetDrawnOn {
            node: profile,
            on: Some(DrawnOn {
                frame: Operand::from(block),
                faces: Vec::new(),
            }),
        },
    );
    assert!(
        matches!(a_body, Err(EditError::SlotVarKind { .. })),
        "a body is no frame: {a_body:?}"
    );
    // A datum flush on the boss's own top: the profile drawn on it
    // would read itself.
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, on_boss) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let own = doc.output(on_boss, 0).expect("a datum defines its frame");
    let top = Operand::select(
        Operand::from(boss),
        vec![fixture::fname(
            boss,
            editor_core::test_support::cap_role(&doc, boss, CapEnd::End, geom_core::Tol::witness()),
        )],
    );
    let (doc, _) = fixture::mated(
        doc,
        on_boss,
        Mate {
            on: RoleRead::through(Operand::Var(own), PoseRole::Xy),
            to: fixture::plane(top).into(),
            sensed: Some(Sensed::new(MateSense::Same)),
        },
        &[],
    );
    let cycle = apply(
        &doc,
        DocEdit::SetDrawnOn {
            node: profile,
            on: on_datum(own),
        },
    );
    assert!(
        matches!(cycle, Err(EditError::WouldCycle { .. })),
        "a frame downstream of the profile cycles: {cycle:?}"
    );
}
