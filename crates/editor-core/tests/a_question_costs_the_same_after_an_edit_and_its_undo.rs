//! **What a question's work comes to turns on the question alone, and not
//! on what a session evaluated before** (DESIGN `[failure]`, "Work is
//! counted where it is done, in one unit"): a document is evaluated,
//! edited, and put back, each run over the one before it. What the later
//! runs ask costs what it costs from nothing.
//!
//! `crates/sweep/tests/a_question_costs_the_same_full_and_empty.rs` asks
//! single operations.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::{
    Axis3, DocEdit, EvalOptions, Evaluation, LoftMatch, LoftSection, LoopProgram, Node, ProfileDoc,
    ProfileProgram, RecipeNodeId, SlotId, StationMove,
};
use geom_core::Tol;
use geom_core::work::questions_in;

use crate::fixture::{against, insert, len, parallel, prism, run_after, step};

/// A question by where it was opened, and its work.
type Told = Vec<(String, u64)>;

/// `doc` evaluated over `prior`, node by node on this thread, and what it
/// asked.
fn asked(doc: &ProfileDoc, prior: Option<&Evaluation<f64>>) -> (Evaluation<f64>, Told) {
    let opts: EvalOptions = parallel(false);
    let (ev, asked) = questions_in(|| run_after(doc, prior, &opts));
    let told = asked
        .iter()
        .map(|q| (format!("{}:{}", q.at.file(), q.at.line()), q.work))
        .collect();
    (ev, told)
}

/// The first of `part` that `whole` does not hold after those before it.
fn beyond<'a>(part: &'a Told, whole: &Told) -> Option<&'a (String, u64)> {
    let mut rest = whole.iter();
    part.iter().find(|&q| !rest.any(|w| w == q))
}

/// A square of side 2 about the origin, turned by `by`.
fn square(doc: ProfileDoc, by: f64) -> (ProfileDoc, RecipeNodeId) {
    let (s, c) = by.sin_cos();
    let corner = |(x, y): (f64, f64)| (c * x - s * y, s * x + c * y);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(corner);
    insert(
        doc,
        Node::Profile(ProfileProgram {
            on: None,
            loops: vec![LoopProgram::polygon(corners).unwrap().into()],
            ids: Vec::new(),
        }),
    )
}

/// A loft of two squares, one turned over the other, less a block across
/// its walls; with the block and the cut.
fn twisted_and_cut() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("edit-and-undo", Tol::witness());
    let (doc, foot) = square(doc, 0.0);
    let (doc, head) = square(doc, 0.3);
    let (doc, loft) = insert(
        doc,
        Node::Loft {
            first: foot.into(),
            first_id: None,
            then: vec![LoftSection {
                id: None,
                profile: head.into(),
                station: vec![StationMove::Slide {
                    along: Axis3::Z,
                    by: len(1.0),
                }],
            }],
            matching: LoftMatch::InOrder,
            v_degree: editor_core::Formula::count(1),
        },
    );
    let across = vec![(0.3, -2.0), (2.0, -2.0), (2.0, 2.0), (0.3, 2.0)];
    let (doc, block) = prism(doc, across, 3.0);
    let down = geom_core::RigidMotion::translation(geom_core::Vec3::new(0.0, 0.0, -1.0)).unwrap();
    let (doc, tool) = against(doc, loft, block, &down);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: loft.into(),
            tool: tool.into(),
        },
    );
    (doc, block, cut)
}

/// The block made to end half way up the loft, and put back.
#[test]
fn a_cut_loft_edited_and_put_back() {
    let (doc, block, cut) = twisted_and_cut();
    let edit = DocEdit::SetParam {
        node: block,
        slot: SlotId::Distance,
        value: len(1.5).into(),
        fresh: Vec::new(),
    };
    let edited = step(doc.clone(), edit).0;

    let (ev, first) = asked(&doc, None);
    assert!(ev.value(cut).is_some(), "{:?}", ev.node_error(cut));
    let (ev, after) = asked(&edited, Some(&ev));
    assert!(ev.value(cut).is_some(), "{:?}", ev.node_error(cut));
    let (_, undone) = asked(&doc, Some(&ev));

    // The thread's stores are full by now, and another thread's are not.
    let (_, again) = asked(&doc, None);
    let elsewhere =
        std::thread::scope(|s| s.spawn(|| asked(&edited, None).1).join().expect("it runs"));

    assert_eq!(first, again, "from nothing, again");
    // A run over a prior asks a part of what one from nothing asks.
    assert_eq!(beyond(&after, &elsewhere), None, "after the edit");
    assert_eq!(beyond(&undone, &first), None, "put back");
    for (which, run) in [("edited", &after), ("undone", &undone)] {
        let dearest = run.iter().map(|(_, work)| *work).max().unwrap_or(0);
        assert!(dearest >= 10_000, "{which}: the dearest costs {dearest}");
    }
}
