//! **The checks stop** (DISCIPLINES-DESIGN DS6; LONGTERM-IDEAS
//! I1(0b)): the advisory-check registry driven the way a user would —
//! author a recipe, evaluate it, ask `run_checks` for a report, read
//! the report.
//!
//! Three documents, chosen to say what the connectedness check IS:
//!
//! - a deliberate two-cube DISJOINT union — the finding fires
//!   (`actual 2, expected 1`): a stray piece usually means a
//!   boolean that did not reach its operand;
//! - the same document with the disjointness SAID in it, by the
//!   assertion the finding carries (`solids(x) = 2`) — quiet: a count
//!   that is meant is the document's to state;
//! - a subtract whose tool is strictly interior (the void birth) —
//!   clean: a CAVITY is boundary, not a piece, so a voided body
//!   counts 1.
//!
//! Narration-only (no render stop): the subject is a REPORT, and its
//! `Display` is the picture. Every door used here is `pncad::…` (the
//! tour's standing invariant).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// Authored CANONICALLY, deliberately: this scene and `heatsink` are
// the default half of the units exhibit, against `ring` (millimetres
// and half-turns) and `diefillet` (millimetres and degrees).

use pncad::prelude::AuthoredNode;
use pncad::document::{
    Bodies, CancelToken, CarriedAssertion, ChecksConfig, Dimension, DocEdit, DocumentId, EvalOptions, Evaluation,
    Formula, LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, Severity, apply,
    enforce_checks, evaluate, run_checks,
};
use pncad::geom_core::Tol;
use pncad::topo::BooleanOp;

/// Inserts a node and returns its minted id.
fn insert(doc: &mut ProfileDoc, node: AuthoredNode, tol: Tol) -> RecipeNodeId {
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        tol,
    )
    .expect("the insert applies");
    *doc = applied.doc;
    applied.record.minted.expect("an insert mints an id")
}

/// An extruded square: half-width `h` centered at `(cx, 0)` on its
/// own `xy`, extruded `dz` up.
fn slab(doc: &mut ProfileDoc, cx: f64, h: f64, dz: f64, tol: Tol) -> RecipeNodeId {
    let corners = vec![(cx - h, -h), (cx + h, -h), (cx + h, h), (cx - h, h)];
    let profile = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon(corners).expect("finite corners")],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: Formula::literal(dz, Dimension::Length).unwrap(),
        },
        tol,
    )
}

/// Builds and evaluates a one-boolean document with the boolean placed
/// in the world; returns the document and the evaluation.
fn boolean_doc(
    label: &str,
    op: BooleanOp,
    a: (f64, f64, f64, f64),
    b: (f64, f64, f64, f64),
    tol: Tol,
) -> (ProfileDoc, Evaluation<f64>) {
    let mut doc = ProfileDoc::empty(DocumentId::derive(label), tol);
    // Each slab is drawn on its own `xy`; the second is placed against
    // the first, `b.2 − a.2` up, so the boolean reads one space, and
    // the boolean stands in the world `a.2` up.
    let (lift, rise) = (a.2, b.2 - a.2);
    let a = slab(&mut doc, a.0, a.1, a.3, tol);
    let b = slab(&mut doc, b.0, b.1, b.3, tol);
    let placed = crate::world::against(&doc, a, b, crate::world::slides([0.0, 0.0, rise]), tol);
    doc = placed.doc;
    let b = placed.placement;
    let boolean = insert(
        &mut doc,
        match op {
            BooleanOp::Union => Node::Union {
                members: Bodies::spelled(vec![a.into(), b.into()]),
            },
            BooleanOp::Intersect => Node::Intersect {
                members: Bodies::spelled(vec![a.into(), b.into()]),
            },
            BooleanOp::Subtract => Node::Subtract {
                from: a.into(),
                tool: b.into(),
            },
        },
        tol,
    );
    let placed =
        crate::world::in_world_by(&doc, boolean, crate::world::slides([0.0, 0.0, lift]), tol);
    // What the document makes: the boolean's one copy.
    doc = crate::world::set_product(
        &placed.doc,
        &[pncad::document::Operand::Node(placed.placement)],
        tol,
    );
    let ev = evaluated(&doc, tol);
    (doc, ev)
}

fn evaluated(doc: &ProfileDoc, tol: Tol) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    )
}

/// This scene's recipe, as a document the GUI can open: the two-cube
/// DISJOINT union the narration checks first.
///
/// The same `boolean_doc` the narration walks — a reader who opens
/// this in the viewer is looking at the document the connectedness
/// finding was raised against.
pub fn gallery_document(tol: Tol) -> ProfileDoc {
    boolean_doc(
        "pncad-demo-checks-disjoint",
        BooleanOp::Union,
        (0.0, 0.5, 0.0, 1.0),
        (3.0, 0.5, 0.0, 1.0),
        tol,
    )
    .0
}

pub fn narration(tol: Tol) {
    // (a) Two unit cubes three units apart, deliberately united into
    // one body: nothing in the document says two pieces were meant.
    let (doc, ev) = boolean_doc(
        "pncad-demo-checks-disjoint",
        BooleanOp::Union,
        (0.0, 0.5, 0.0, 1.0),
        (3.0, 0.5, 0.0, 1.0),
        tol,
    );
    let cfg = ChecksConfig::default();
    let report =
        run_checks(&doc, &ev, &cfg, &pncad::document::Stop::default(), tol).expect("checks run");
    println!("   a two-cube DISJOINT union, checked as it stands:");
    println!("   {}", report.spoken(&doc));
    assert_eq!(report.findings.len(), 1);

    // The severity knob changes only what is ACCEPTED, and only at
    // the enforcement door the CALLER places: the same report refuses
    // at Error, passes at the default Warn.
    let strict = ChecksConfig {
        connectedness: Severity::Error,
        ..ChecksConfig::default()
    };
    assert!(enforce_checks(&report, &cfg).is_ok());
    match enforce_checks(&report, &strict) {
        Ok(()) => panic!("Error severity refuses at enforce_checks"),
        Err(refusal) => println!(
            "   at Severity::Error, enforce_checks refuses: {}",
            refusal.spoken(&doc)
        ),
    }

    // (b) The same document with the disjointness said in it: the
    // finding carries the assertion, and its edits author it.
    let Some(CarriedAssertion::Claim(claim)) = report.findings[0].carried_assertion() else {
        panic!("a count of pieces carries the assertion that says it")
    };
    let doc = claim.edits(&doc, tol).expect("the assertion applies").doc;
    let ev = evaluated(&doc, tol);
    let report =
        run_checks(&doc, &ev, &strict, &pncad::document::Stop::default(), tol).expect("checks run");
    println!("   the same document, asserting the two pieces it means:");
    println!("   {}", report.spoken(&doc));
    assert!(report.findings.iter().all(|f| f.quiet.is_some()));
    assert!(enforce_checks(&report, &strict).is_ok());

    // (c) The void birth: A ∖ B with B strictly inside. Two shells,
    // ONE piece — a cavity is boundary, not a piece.
    let (doc, ev) = boolean_doc(
        "pncad-demo-checks-voided",
        BooleanOp::Subtract,
        (0.0, 1.5, 0.0, 3.0),
        (0.0, 0.5, 1.0, 1.0),
        tol,
    );
    let report = run_checks(
        &doc,
        &ev,
        &ChecksConfig::default(),
        &pncad::document::Stop::default(),
        tol,
    )
    .expect("checks run");
    println!("   a subtract with the tool strictly interior (outer shell + void shell):");
    println!("   {}", report.spoken(&doc));
    assert!(report.findings.is_empty());
}
