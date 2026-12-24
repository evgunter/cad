//! Review of PR 10479: what a stopped run hands out is what the whole run
//! holds, node by node, wherever the budget stopped it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::block;
use crate::fixture;
use editor_core::{
    CancelToken, Coord, EvalOptions, Formula, NotStanding, ProfileDoc, RecipeNodeId, RunCtx,
    TargetAxis, evaluate,
};
use geom_core::Tol;

/// Two rows of one block, of 3 and 5 copies, and a copy of the block.
fn rows() -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("review-10479", Tol::witness());
    let (doc, i) = fixture::index(doc, "i", 3);
    let (doc, j) = fixture::index(doc, "j", 5);
    let (doc, cell) = block(doc, (0.0, 0.5), (0.0, 0.5), 0.5);
    let slide = |index| Formula::mul(fixture::scalar_of(index), fixture::len(1.0)).unwrap();
    let (doc, _) = fixture::family_of(doc, cell, vec![(Coord::slide(TargetAxis::X), slide(i))]);
    let (doc, _) = fixture::family_of(doc, cell, vec![(Coord::slide(TargetAxis::X), slide(j))]);
    fixture::insert(doc, fixture::stood(cell)).0
}

/// Red if a stopped run's settled node reads otherwise than in the whole
/// run, if it hands out a node it owes, or if a run that owes nothing is
/// told as stopped.
#[test]
fn a_stopped_runs_settled_nodes_read_as_in_the_whole_run() {
    let (doc, tol) = (rows(), Tol::witness());
    let cancel = CancelToken::new();
    for parallel in [false, true] {
        let opts = |member_budget| EvalOptions {
            parallel,
            member_budget,
            ..Default::default()
        };
        let whole = evaluate::<f64>(&doc, None, &cancel, &opts(8), tol).expect("inside its budget");
        for budget in 0..8 {
            let run = evaluate::<f64>(&doc, None, &cancel, &opts(budget), tol)
                .expect_err("the two rows take 8 steps");
            let mut settled: Vec<RecipeNodeId> = Vec::new();
            for id in doc.ids() {
                match run.stand(id) {
                    Err(NotStanding::Owed { .. }) => assert!(run.reads(&[id]).is_err()),
                    _ => settled.push(id),
                }
            }
            assert!(settled.len() < doc.ids().len());
            for &id in &settled {
                let read = run.reads(&[id]).expect("it settled");
                let stand = |s| format!("{s:?}").replace("run: true", "run: false");
                assert_eq!(stand(read.stand(id)), stand(whole.stand(id)), "{id:?}");
            }
            run.reads(&settled).expect("they all settled");
            // The run over it is the whole one.
            let next = evaluate::<f64>(&doc, Some(&run), &cancel, &opts(8), tol).expect("whole");
            assert_eq!(next.reused, settled.len());
        }
    }
}

/// A document with nothing in it owes nothing, so no budget and no cancel
/// stops its run.
#[test]
fn an_empty_document_is_whole_however_it_is_run() {
    let doc = ProfileDoc::empty_derived("review-10479-empty", Tol::witness());
    let cancel = CancelToken::new();
    cancel.cancel();
    let opts = EvalOptions {
        member_budget: 0,
        ..Default::default()
    };
    assert!(evaluate::<f64>(&doc, None, &cancel, &opts, Tol::witness()).is_ok());
}

/// **A name resolves in a stopped run as in the whole one** wherever the
/// run settled what it is read off, and where it did not the answer is
/// the node the name is read off, never a verdict on the name. Red where
/// a stopped run's name is told vanished, or another node is named.
#[test]
fn a_stopped_runs_names_resolve_as_in_the_whole_run() {
    let (doc, tol) = (rows(), Tol::witness());
    let cancel = CancelToken::new();
    let opts = |member_budget| EvalOptions {
        member_budget,
        ..Default::default()
    };
    let whole = evaluate::<f64>(&doc, None, &cancel, &opts(8), tol).expect("inside its budget");
    let reads: Vec<_> = (doc.ids().into_iter())
        .flat_map(|id| doc.outputs(id).to_vec())
        .filter(|&at| doc.holds_body(at))
        .collect();
    let name = (reads.iter())
        .filter_map(|&at| doc.operation_of(at))
        .find_map(|node| editor_core::all_faces(&whole, node).into_iter().next())
        .expect("a body has faces");
    let (mut told, mut owed) = (0, 0);
    for budget in 0..8 {
        let run = evaluate::<f64>(&doc, None, &cancel, &opts(budget), tol)
            .expect_err("the two rows take 8 steps");
        for &at in &reads {
            let node = doc.operation_of(at).expect("an output's node");
            let said = editor_core::resolve_underway(&doc, &run, at, &name).expect("a body's read");
            match (said, run.owed(node)) {
                (Ok(said), None) => {
                    let ctx = RunCtx {
                        doc: &doc,
                        eval: &whole,
                    };
                    let in_whole = editor_core::resolve(ctx, at, &name).expect("a body's read");
                    assert_eq!(format!("{said:?}"), format!("{in_whole:?}"), "{at:?}");
                    told += 1;
                }
                (Err(said), Some(why)) => {
                    assert_eq!(said, (node, why), "{at:?}");
                    owed += 1;
                }
                (said, why) => panic!("{at:?}: {said:?} where the run owes {why:?}"),
            }
        }
    }
    assert!(told > 0 && owed > 0, "both answers are met: {told} {owed}");
}
