//! **DOCM-2 under the box lane** — A7's lane rows: the `part_select`
//! corpus document evaluates at `Sym<Interval>` with a WIDENED
//! parameter the split's body reads, and the read member's body is the
//! member's own, read off the family's value at the same lane; and the
//! amendment's `Sym<Interval>` pin of the exact document.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::corpus;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DEFAULT_SYM_MAX_DEGREE, DEFAULT_SYM_MAX_TERMS};
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, Dimension, Distribution, DocEdit, EvalOptions, Evaluation, FreeVar, Node,
    ProfileDoc, RecipeNodeId, SplitSide, UnitSym, ValuePayload, VarName, apply,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Decide, Interval, Sym, SymBudget, Tol};
use topo::Body;

/// `doc` at `Sym<Interval>`, in the caller's session.
fn run(
    doc: &ProfileDoc,
    prior: Option<&Evaluation<Sym<Interval>>>,
    opts: &EvalOptions,
) -> Evaluation<Sym<Interval>> {
    evaluate(doc, prior, &CancelToken::new(), opts, Tol::witness())
}

/// Every description of a body as sorted text (`docm2_part`'s
/// instrument, at the lane scalar).
fn bits<T: Decide + core::fmt::Debug>(b: &Body<T>) -> Vec<String> {
    let mut v: Vec<String> = vec![format!(
        "counts f{} e{} v{}",
        b.faces().count(),
        b.edges().count(),
        b.vertices().count()
    )];
    let mut s: Vec<String> = b
        .described_surfaces()
        .map(|(_, s)| format!("S {s:?}"))
        .collect();
    let mut c: Vec<String> = b.curves().map(|(_, c)| format!("C {c:?}")).collect();
    let mut p: Vec<String> = b.points().map(|(_, p)| format!("P {p:?}")).collect();
    s.sort();
    c.sort();
    p.sort();
    v.extend(s);
    v.extend(c);
    v.extend(p);
    v
}

/// The corpus document with its height parameter WIDENED to ±`width`.
fn widened_document(width: f64) -> ProfileDoc {
    let cd = corpus::part_select::document();
    apply(
        &cd.doc,
        &DocEdit::DefineVar {
            var: VarName::from_static(corpus::part_select::H).into(),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 1.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform {
                    lo: -width,
                    hi: width,
                }),
            }),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the parameter re-declares with a distribution")
    .doc
}

/// Every placement of `doc` whose source is an indexed read, with the
/// family it reads.
fn parts(doc: &ProfileDoc) -> Vec<(RecipeNodeId, RecipeNodeId)> {
    doc.ids()
        .iter()
        .filter_map(|&id| match doc.node(id) {
            Some(Node::Place { source, .. }) if source.is_member() => {
                Some((id, doc.operation_of(source.read)?))
            }
            _ => None,
        })
        .collect()
}

/// **The read member's body IS the body read off the value at the
/// lane** — the same `Arc`, and description for description.
fn assert_parts_are_their_bodies(ev: &Evaluation<Sym<Interval>>, doc: &ProfileDoc, label: &str) {
    let found = parts(doc);
    assert_eq!(found.len(), 1, "{label}: one member read");
    for (id, of) in found {
        let ValuePayload::Body(part) = &ev.value(id).expect("the copy").payload else {
            panic!("{label}: a body value");
        };
        let family = crate::fixture::gathered(ev, of);
        let read = crate::fixture::every_body(&family)[1].finished();
        assert!(
            std::sync::Arc::ptr_eq(part.finished(), read),
            "{label}: node {}'s Arc",
            id.0
        );
        assert_eq!(bits(part.body()), bits(read), "{label}: node {}", id.0);
    }
}

/// **The half-width the height is widened by: 1 cm on a 1 m height**, a
/// tolerance at the part's own scale. It was ε/128 while the row ran at
/// plain `Interval`, whose identities' enclosures widened with the box;
/// at the pair the row holds to about 3 cm and fails at about 13 cm
/// (measured 2026-12-13, PR 8496; the failure not read).
const A7_HALF_WIDTH: f64 = 0.01;

/// **A7 — the corpus document at `Sym<Interval>`, nominal and
/// widened.** The height the split's body reads is widened by
/// ±`A7_HALF_WIDTH`; the split and the union of its halves recompute
/// through the upstream key; the read member's body is the member's own
/// at the lane. Both runs are in one session, so the nominal is a prior
/// the widened run may read (`PriorRefusal::Table`).
#[test]
fn a7_the_corpus_document_evaluates_over_a_widened_height() {
    crate::fixture::in_session(a7_body);
}

fn a7_body() {
    let width = A7_HALF_WIDTH;
    let doc = widened_document(width);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    // The prior is the drive's witness: the box collapsed to the
    // nominal, so it elaborates under the widened run's (guided) lift
    // and the memo compares like with like (`ParamBox::at_nominal`).
    let nominal = run(
        &doc,
        None,
        &EvalOptions {
            param_box: Some(Arc::new(ParamBox::of(&analyzed).at_nominal())),
            ..EvalOptions::default()
        },
    );
    assert!(
        corpus::failures(&nominal).is_empty(),
        "nominal: {:?}",
        corpus::failures(&nominal)
    );
    assert_parts_are_their_bodies(&nominal, &doc, "nominal");

    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    };
    let widened = run(&doc, Some(&nominal), &opts);
    assert!(
        corpus::failures(&widened).is_empty(),
        "widened by ±{A7_HALF_WIDTH}: {:?}",
        corpus::failures(&widened)
    );
    assert_parts_are_their_bodies(&widened, &doc, "widened");
    // The profile reads no parameter and is served from the memo; the
    // box and everything that reads it — the split (its tool plane is
    // read off the box), the union of its halves, the family, the
    // lifted member's placement — recompute.
    assert_eq!(widened.reused, 1, "the one parameter-free leaf");
    assert_eq!(widened.recomputed, doc.len() - 1);
    // The widened box reaches the halves: the above half's top cap
    // carries the width.
    let split = *doc
        .ids()
        .iter()
        .find(|id| matches!(doc.node(**id), Some(Node::Split { .. })))
        .expect("the split");
    let ValuePayload::Split {
        above: SplitSide::Body(above),
        ..
    } = &widened.value(split).expect("the split").payload
    else {
        panic!("a split with an above half");
    };
    let top = above
        .body()
        .points()
        .map(|(_, p)| p.z.value())
        .max_by(|a, b| a.hi().partial_cmp(&b.hi()).expect("finite"))
        .expect("points");
    assert!(
        top.hi() - top.lo() >= 1.9 * width,
        "the above half's top carries the widened height: {top:?}"
    );
}

/// **The `Sym<Interval>` pin** (the amendment, item 2): the exact
/// corpus document — whose union rejoins the two halves of one split
/// — evaluates green at the symbolic scalar, which has no bit channel
/// either.
#[test]
fn the_part_select_document_evaluates_at_sym_interval() {
    let cd = corpus::part_select::document();
    let budget = SymBudget {
        max_terms: DEFAULT_SYM_MAX_TERMS,
        max_degree: DEFAULT_SYM_MAX_DEGREE,
    };
    let (bad, _) = geom_core::sym::with_session(budget, || {
        let ev: Evaluation<geom_core::Sym<Interval>> = evaluate(
            &cd.doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        corpus::failures(&ev)
    });
    assert!(bad.is_empty(), "{bad:?}");
}
