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

#[test]
fn an_open_derives_no_more_over_twice_the_bodies() {
    derives_no_more("bodies", bodies);
}

#[test]
fn an_open_derives_no_more_over_twice_the_copies() {
    derives_no_more("copies", copies);
}

#[test]
fn an_open_derives_no_more_over_twice_the_members() {
    derives_no_more("members", members);
}

#[test]
fn an_open_derives_no_more_over_twice_the_patterns() {
    derives_no_more("patterns", patterns);
}

#[test]
fn an_open_derives_no_more_over_twice_the_variables() {
    derives_no_more("variables", variables);
}
