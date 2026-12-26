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

/// **A run that stopped hands out the product it settled**, though the
/// document holds an assertion and a union that it owes, and says which
/// node it owes where that is the product's own. Red where a product is
/// kept back for what it does not read, or where its gather asks for it.
#[test]
fn a_stopped_runs_product_is_the_whole_runs_where_it_settled() {
    let (doc, tol) = (rows(), Tol::witness());
    let cell = (doc.ids().into_iter())
        .find(|&id| matches!(doc.node(id), Some(editor_core::Node::Extrude { .. })))
        .expect("the block");
    let (doc, copy) = fixture::insert(doc, fixture::stood(cell));
    let (doc, k) = fixture::index(doc, "k", 2);
    let slide = Formula::mul(fixture::scalar_of(k), fixture::len(1.0)).unwrap();
    let (doc, row) = fixture::family_of(doc, cell, vec![(Coord::slide(TargetAxis::X), slide)]);
    let (doc, fused) = fixture::insert(
        doc,
        editor_core::Node::Union {
            members: editor_core::Bodies::Family(row.into()),
        },
    );
    let (doc, measure) = fixture::insert(
        doc,
        editor_core::Node::measure(&editor_core::MeasurePrimitive::Solids {
            of: editor_core::Operand::Node(fused),
        }),
    );
    let value = fixture::value_of(&doc, measure);
    let (doc, assertion) = fixture::insert(
        doc,
        editor_core::Node::Assertion(editor_core::Claim::Value {
            value,
            bound: Formula::count(1),
            relation: editor_core::AssertionRelation::AtLeast,
        }),
    );
    let (doc, of_row) = fixture::insert(doc, fixture::stood(fused));
    let cancel = CancelToken::new();
    let run = |doc: &ProfileDoc, member_budget| {
        let opts = EvalOptions {
            member_budget,
            ..Default::default()
        };
        evaluate::<f64>(doc, None, &cancel, &opts, tol)
    };
    for (copy, settles) in [(copy, true), (of_row, false)] {
        let product = doc.output(copy, 0).map(editor_core::Operand::Var);
        let set = editor_core::DocEdit::SetProduct { product };
        let doc = doc.apply(&set, tol).expect("a copy in the world").doc;
        let whole = run(&doc, 100).expect("inside its budget");
        // The first two rows take the 8 steps, and the third has none.
        let stopped = run(&doc, 8).expect_err("the third row lists members");
        assert!(stopped.owed(assertion).is_some() && stopped.owed(fused).is_some());
        let read = editor_core::product_underway(&doc, &stopped, tol);
        if settles {
            let got = read.expect("it settled").expect("it gathers");
            let of_whole = editor_core::product_recorded(&doc, &whole, tol).expect("it gathers");
            assert_eq!(format!("{:?}", got.names), format!("{:?}", of_whole.names));
            assert_eq!(format!("{:?}", got.body), format!("{:?}", of_whole.body));
        } else {
            let why = stopped.owed(copy).expect("it reads a row");
            assert_eq!(read.map(|_| ()).expect_err("it is owed"), (copy, why));
        }
    }
}
