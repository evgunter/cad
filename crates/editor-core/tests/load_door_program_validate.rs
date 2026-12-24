//! **A profile program whose replayed loops fail `Profile::validate`
//! is legal at rest: the load door passes it and evaluation refuses it
//! typed** (`PersistError::ProfileProgram`'s doc, the validate class).
//!
//! The load door rebuilds a profile program by its derive and re-checks
//! it with one walk, which refuses the lattice class alone
//! (`m4_pr6_refusal::program_structure_doors_refuse_typed_at_load`).
//! A validate refusal is not that class, so it reaches evaluation and
//! answers there as `NodeErrorKind::Profile`, carrying the validator's
//! own `ProfileError`.
//!
//! The witness is the sharpest case of the class: a bowtie drawn in
//! LITERALS, which no binding rescues. The insert door admits it as the
//! load door does (`[recipe.doors]`: the doors judge the document, never
//! one evaluation of it), and the file is made by surgery on a saved
//! square.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::eval;
use crate::fixture::{desc, on_frame, square};
use crate::wire::doctored;
use editor_core::{DocEdit, Node, NodeErrorKind, ProfileDoc, apply, load, save};
use geom_core::Tol;
use profile::{ContactKind, ProfileError, SegmentRef};

/// The unit square's corners in the bowtie's order: its first and
/// third segments cross at the centre.
const BOWTIE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 1.0), (1.0, 0.0), (0.0, 1.0)];

/// The validator's answer for [`BOWTIE`]: segments 0 and 2 of loop 0
/// cross.
fn is_the_bowtie_crossing(e: &ProfileError) -> bool {
    *e == ProfileError::NonSimple {
        first: SegmentRef {
            loop_index: 0,
            segment_index: 0,
        },
        second: SegmentRef {
            loop_index: 0,
            segment_index: 2,
        },
        kind: ContactKind::Crossing,
    }
}

#[test]
fn a_program_failing_validate_loads_clean_and_refuses_typed_at_evaluation() {
    let (doc, profile) = on_frame(
        ProfileDoc::empty_derived("load_door_program_validate", Tol::witness()),
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.5, 0.5, 0.5)],
    );

    // The insert door admits the bowtie, and evaluation refuses it as
    // the validate class.
    let inserted = apply(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(desc(vec![BOWTIE.to_vec()]))),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the insert door reads no value");
    let id = inserted
        .record
        .minted
        .expect("the insert mints the profile");
    let ev = eval::<f64>(&inserted.doc);
    match crate::fixture::own_failure(&ev, id) {
        Some(err) => match &err.kind {
            NodeErrorKind::Profile(e) => assert!(
                is_the_bowtie_crossing(e),
                "evaluation names the crossing: {e:?}"
            ),
            other => panic!("expected the validate class at evaluation, got {other:?}"),
        },
        None => panic!(
            "the inserted bowtie must refuse at evaluation, got {:?}",
            ev.stand(id)
        ),
    }

    // The same program in a file: the square's second and third
    // corners trade y, which is the bowtie.
    let text = save(&doc, Tol::witness()).expect("the square saves");
    let bowtie = doctored(&text, |v| {
        for (step, from, to) in [(1, 0.0, 1.0), (2, 1.0, 0.0)] {
            let y = &mut crate::wire::slot_var_def(v, |v| {
                &v["snapshot"]["nodes"][profile.0.to_string()]["Profile"]["loops"][0]["Chain"][step]
                    ["LineTo"]["Point"][1]
            })["value"];
            assert_eq!(
                *y,
                serde_json::json!(from),
                "step {step}'s y is the square's"
            );
            *y = serde_json::json!(to);
        }
    });

    let loaded = match load(&bowtie, Tol::witness()) {
        Ok(loaded) => loaded,
        Err(e) => panic!("a validate refusal is legal at rest; the load door refused {e:?}"),
    };

    let ev = eval::<f64>(&loaded);
    match crate::fixture::own_failure(&ev, profile) {
        Some(err) => match &err.kind {
            NodeErrorKind::Profile(e) => assert!(
                is_the_bowtie_crossing(e),
                "evaluation names the crossing: {e:?}"
            ),
            other => panic!("expected the validate class at evaluation, got {other:?}"),
        },
        None => panic!(
            "the loaded bowtie must refuse at evaluation, got {:?}",
            ev.stand(profile)
        ),
    }
}
