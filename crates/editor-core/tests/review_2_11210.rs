//! **Review 2 of PR 11210**: a written coordinate read off the extruded
//! body at each scalar, and through a saved file; and two programs that
//! differ in the axis alone, with the steps' ids held still.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, len, len2, scl};
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, EvalOptions, Formula, LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramStep,
    ProgramTarget, RecipeNodeId, ValuePayload,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Tol};

/// Two numbers that a stride from `(0.1, -0.7)` lands beside.
const X: f64 = 1.234_567_89;
const Y: f64 = 2.1;

fn doc(first: ProgramTarget<Formula>) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let toward = |dx, dy| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    let (doc, profile) = fixture::insert(
        ProfileDoc::empty_derived("review_2_11210", Tol::witness()),
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Chain(vec![
                    ProgramStep::Start(len2([0.1, -0.7]).into()),
                    toward(3.0, 0.7),
                    ProgramStep::LineTo(first),
                    toward(-0.3, 1.0),
                    ProgramStep::LineTo(ProgramTarget::AtY(len(Y))),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ])
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, body) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (doc, profile, body)
}

fn vertices<T: editor_core::OwnRecord + topo::AtRestPolicy>(
    doc: &ProfileDoc,
    body: RecipeNodeId,
) -> Vec<[T; 2]> {
    let ev = evaluate::<T>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let value = ev
        .value(body)
        .unwrap_or_else(|| panic!("{:?}", ev.node_error(body).map(|e| e.kind.to_string())));
    let ValuePayload::Body(b) = &value.payload else {
        panic!("a body")
    };
    let b = fixture::in_space(b);
    b.vertices()
        .map(|(v, _)| {
            let p = topo::readback::vertex_point(&b, v).expect("a live vertex");
            [p.x, p.y]
        })
        .collect()
}

/// **The body's vertices hold both written numbers, exactly, at `f64` and
/// `Interval`, and again from the saved file.** Each stands on two of them:
/// the leg's end on the base and on the top.
#[test]
fn a_bodys_vertices_hold_the_written_coordinates() {
    let (made, _, body) = doc(ProgramTarget::AtX(len(X)));
    let text = editor_core::persist::save(&made, Tol::witness()).unwrap();
    let opened = editor_core::persist::load(&text, Tol::witness()).unwrap();
    for (what, doc) in [("as made", &made), ("as opened", &opened)] {
        let count = |reads: &dyn Fn(usize) -> usize| (reads(0), reads(1));
        let f = vertices::<f64>(doc, body);
        let at = |c: usize| if c == 0 { X } else { Y };
        assert_eq!(
            count(&|c| f
                .iter()
                .filter(|p| p[c].to_bits() == at(c).to_bits())
                .count()),
            (2, 2),
            "{what}: {f:?}"
        );
        let i = vertices::<Interval>(doc, body);
        assert_eq!(
            count(&|c| i
                .iter()
                .filter(|p| p[c].lo() == at(c) && p[c].hi() == at(c))
                .count()),
            (2, 2),
            "{what}: {i:?}"
        );
    }
}

/// **The axis is in the profile's own key**, end to end, and not only at
/// the hasher: the saved file of one document with `AtX` written `AtY` is
/// the same document with the same ids.
#[test]
fn the_axis_alone_moves_a_profiles_key() {
    let (made, profile, _) = doc(ProgramTarget::AtX(len(0.9)));
    let text = editor_core::persist::save(&made, Tol::witness()).unwrap();
    let key = |doc: &ProfileDoc| {
        evaluate::<f64>(
            doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        )
        .value(profile)
        .map(|v| v.content_key)
    };
    let again = editor_core::persist::load(&text, Tol::witness()).unwrap();
    assert_eq!(key(&made), key(&again), "one program, one key");
    assert!(key(&made).is_some());
    let swapped = text.replacen("at_x", "at_y", 1).replacen("AtX", "AtY", 1);
    assert_ne!(text, swapped, "the file writes the axis: {text}");
    match editor_core::persist::load(&swapped, Tol::witness()) {
        Ok(swapped) => assert_ne!(key(&made), key(&swapped)),
        Err(e) => panic!("the edited file loads: {e:?}"),
    }
}
