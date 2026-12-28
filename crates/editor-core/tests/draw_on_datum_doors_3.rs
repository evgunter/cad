//! **The reader-cycle invariant's third review** (`Doc::reader_cycle`,
//! `EditError::ReadsItsReader`): a copy re-targeted into the space of a
//! construction that reads it, at the funnel every arm passes; and a
//! profile re-drawn on a face of a body that reads it only through a
//! space read by name, whose refusal the viewer's `Draw on` pick
//! foretells (`RepickTool`'s face decline).

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::result_large_err,
    clippy::unwrap_used
)]

use crate::fixture::{self, len};
use editor_core::{
    BodyRead, DocEdit, DrawnOn, EditError, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram,
    RecipeNodeId, SlotId, SlotValue, VarId, VarKind,
};
use geom_core::Tol;

fn apply(doc: &ProfileDoc, edit: DocEdit<ProfileProgram>) -> Result<ProfileDoc, EditError> {
    editor_core::apply(doc, &edit, Tol::witness()).map(|applied| applied.doc)
}

/// The space `node` defines as its own output, if it defines one.
fn own_space(doc: &ProfileDoc, node: RecipeNodeId) -> Option<VarId> {
    (0..8)
        .filter_map(|i| doc.output(node, i))
        .find(|&v| doc.var(v).is_some_and(|held| held.kind() == VarKind::Space))
}

/// A world datum, a square profile drawn on it, and its extrude.
fn bossed(doc: ProfileDoc, at: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = fixture::insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(at, 0.0), (at + 1.0, 0.0), (at + 1.0, 1.0), (at, 1.0)])
                    .expect("finite corners")
                    .into(),
            ],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: Operand::Var(frame),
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
    (doc, datum, profile, boss)
}

/// **A copy re-targeted into the space of what is drawn on it**: a
/// profile drawn on a face of a world copy of a boss, extruded; the copy
/// is then placed into that extrude's own space. The copy reads the
/// space by name and the extrude reads the copy through the profile's
/// frame, a loop no read closes alone — refused at the funnel as
/// `ReadsItsReader`, on the `SetParam`-at-`Space` arm (the one re-point
/// `repointed` leaves unheld), naming the copy, the node placed.
#[test]
fn a_copy_retargeted_into_the_space_of_its_reader_is_refused() {
    let doc = ProfileDoc::empty_derived("draw_on_datum_doors_3", Tol::witness());
    let (doc, _d, _p, boss) = bossed(doc, 0.0);
    let (doc, copy) = fixture::insert(doc, fixture::stood(BodyRead::plain(Operand::from(boss))));
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(copy, 0),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let (doc, on_copy) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (0.0, 0.5)])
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
    let (doc, stud) = fixture::insert(
        doc,
        Node::Extrude {
            profile: on_copy.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let space = own_space(&doc, stud).expect("an extrude defines its own space");
    let moved = apply(
        &doc,
        DocEdit::SetParam {
            node: copy,
            slot: SlotId::Operand(editor_core::OperandSlot::Space),
            value: SlotValue::from(Operand::Var(space)),
            fresh: Vec::new(),
        },
    );
    let Err(EditError::ReadsItsReader { at }) = &moved else {
        panic!(
            "a copy placed into the space of what is drawn on it: {:?}",
            moved.map(|_| ())
        );
    };
    // The variant's own docs: `at` is "the node on the loop: the one
    // placed into the space", and the sentence says it "would be placed
    // into the space of a node built from what reads it".
    assert_eq!(at.id(), copy, "the refusal names the node placed: {at:?}");
}

/// **A profile re-drawn on a face of a body that reads it only through a
/// space read by name**: a copy of an unrelated boss placed into the
/// profile's own extrude's space. The commit refuses the loop as
/// `ReadsItsReader` — a loop no read closes alone — so the `Draw on`
/// pick, which declines that face "in the words the commit's door would
/// give", owes `ReadsItsReader` too, not `WouldCycle`.
#[test]
fn a_profile_redrawn_on_a_face_reading_it_through_a_space_is_reads_its_reader() {
    let doc = ProfileDoc::empty_derived("draw_on_datum_doors_3", Tol::witness());
    let (doc, _d, profile, boss) = bossed(doc, 0.0);
    let (doc, _d2, _p2, other) = bossed(doc, 5.0);
    let space = own_space(&doc, boss).expect("an extrude defines its own space");
    let (doc, copy) = fixture::insert(
        doc,
        editor_core::Node::place(
            BodyRead::plain(Operand::from(other)),
            Operand::Var(space),
            editor_core::stand().bundle(),
        ),
    );
    assert!(
        !editor_core::Doc::readers(&doc, profile, false).contains(&copy),
        "the copy reads the profile through no read"
    );
    assert!(
        editor_core::Doc::readers(&doc, profile, true).contains(&copy),
        "the copy reads the profile through its target: the pick declines its faces"
    );
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(copy, 0),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let redrawn = apply(
        &doc,
        DocEdit::SetDrawnOn {
            node: profile,
            on: Some(DrawnOn {
                frame,
                faces: Vec::new(),
            }),
        },
    );
    let Err(EditError::ReadsItsReader { at }) = &redrawn else {
        panic!(
            "the commit's words for a face built through a space read: {:?}",
            redrawn.map(|_| ())
        );
    };
    // The node the sentence says "would be placed into the space of a
    // node built from what reads it" is the copy, the one placed; the
    // profile is placed into no space.
    assert_eq!(at.id(), copy, "the refusal names the node placed: {at:?}");
}
