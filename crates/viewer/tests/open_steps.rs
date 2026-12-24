//! **What an open derives of the whole document, counted**: how many of
//! the tables a document keeps its evaluation and its product's gather
//! build, how many times they order its definitions and how many
//! environments they bind. Each reads the whole document, so a stage that
//! does one of them for each node, or for each member of a family, costs
//! the square of the document.

#![cfg(feature = "app")]
#![allow(clippy::expect_used)]

use editor_core::test_support::derivations;
use pncad::document::{CancelToken, Doc, EvalOptions, ProfileProgram, evaluate, product_recorded};
use pncad::geom_core::Tol;

use crate::frame_steps::{bodies, copies, members, patterns, variables};

/// A document of `n` of something.
type Shape = fn(u8, Tol) -> Doc<ProfileProgram>;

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

/// **An open derives as much of a document twice the size, and no more**,
/// over every shape a document grows in. Red where a node or a member
/// asks one of these for itself: at five more nodes, five more at least.
#[test]
fn an_open_derives_as_much_of_a_document_twice_the_size() {
    let tol = pncad::tolerance::witness();
    let shapes: [(&str, Shape); 5] = [
        ("bodies", bodies),
        ("copies", copies),
        ("members", members),
        ("patterns", patterns),
        ("variables", variables),
    ];
    for (name, shape) in shapes {
        let [small, large] = [5, 10].map(|n| derived(&shape(n, tol), tol));
        assert_eq!(small, large, "{name}: [evaluation, gather] at 5 and at 10");
    }
}
