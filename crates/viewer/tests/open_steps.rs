//! **What an open derives of the whole document, counted**: how many of
//! the tables a document keeps its evaluation and its product's gather
//! build, how many times they order its definitions and how many
//! environments they bind. Each reads the whole document, so a stage that
//! does one of them for each node, or for each member of a family, costs
//! the square of the document.

#![cfg(feature = "app")]
#![allow(clippy::expect_used)]

use editor_core::test_support::assemble_world_copies;
use editor_core::test_support::derivations;
use pncad::document::{
    BodyRead, CancelToken, Doc, EvalOptions, Formula, Operand, ProfileProgram, TargetAxis, VarId,
    VarName, evaluate, product_recorded,
};
use pncad::geom_core::Tol;
use viewer::test_support::{edited, inserted, len};

use crate::frame_steps::{block, members};

/// `n` bodies of their own, each written three times over in a row.
fn patterns(n: u8, tol: Tol) -> Doc<ProfileProgram> {
    let mut doc = Doc::empty_derived("open-steps", tol);
    for i in 0..n {
        let (next, body) = block(&doc, 0.02 * f64::from(i), tol);
        let index = VarName::new(format!("k{i}")).expect("a name");
        let declares = pncad::pattern::index_decl(index.clone(), Formula::count(3), None);
        let next = edited(&next, declares, tol).0;
        let row = pncad::pattern::linear_pattern(
            &index,
            BodyRead::plain(Operand::Node(body)),
            Operand::Var(VarId::WORLD),
            &[(pncad::pattern::RowDirection::Axis(TargetAxis::Y), len(0.02))],
            None,
        )
        .expect("a length pitch");
        let (next, row) = inserted(&next, row, tol);
        let binder = next.var_named(index.as_str()).expect("declared");
        let copy = next.output(row, 0).expect("a placement defines its copy");
        let yields = pncad::pattern::yields_edit(binder, &[copy]);
        doc = edited(&next, yields, tol).0;
    }
    assemble_world_copies(doc, tol)
}

/// What an open of `doc` derives of it whole: its evaluation's count, on
/// this thread alone, and its gather's.
fn derived(doc: &Doc<ProfileProgram>, tol: Tol) -> [usize; 2] {
    // A document read from a file has derived nothing yet.
    let doc = doc.clone();
    let opts = EvalOptions {
        parallel: false,
        ..EvalOptions::default()
    };
    let mut evaluation = None;
    let evaluating = derivations(|| {
        evaluation = Some(evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, tol));
    });
    let evaluation = evaluation.expect("run").expect("evaluates");
    let gathering = derivations(|| {
        product_recorded(&doc, &evaluation, tol).expect("a product");
    });
    [evaluating, gathering]
}

/// **An open derives as much of a document twice the size, and no more.**
/// Red where a node or a member asks one of these for itself: at five
/// more nodes, five more at least.
fn derives_no_more(name: &str, shape: fn(u8, Tol) -> Doc<ProfileProgram>) {
    let tol = pncad::tolerance::witness();
    let [small, large] = [5, 10].map(|n| derived(&shape(n, tol), tol));
    assert_eq!(small, large, "{name}: [evaluation, gather] at 5 and at 10");
}

/// `n` unions, each reading a member of one family. Red for a member
/// that walks or orders every definition of the document to bind its
/// own.
#[test]
fn an_open_derives_no_more_over_twice_the_members() {
    derives_no_more("members", members);
}

/// `n` families of three. Red for the same, and by more.
#[test]
fn an_open_derives_no_more_over_twice_the_patterns() {
    derives_no_more("patterns", patterns);
}
