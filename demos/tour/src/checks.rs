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

// Authored CANONICALLY, deliberately: this scene is the default half of
// the units exhibit, against `ring` (millimetres and half-turns),
// `diefillet` and `heatsink` (millimetres and degrees).

use std::error::Error;

use pncad::document::{
    Bodies, CarriedAssertion, ChecksConfig, Dimension, DocumentId, Formula, LoopProgram, Node,
    ProfileDoc, ProfileProgram, RecipeNodeId, Recording, enforce_checks, run_checks,
};
use pncad::geom_core::Tol;
use pncad::topo::BooleanOp;

use crate::world::{evaluated, prism, product_in_world, seat, slides};

/// An extruded square: half-width `h` centered at `(cx, 0)` on its
/// own `xy`, extruded `dz` up.
fn slab(
    rec: &mut Recording<'_, ProfileProgram>,
    (cx, h, dz): (f64, f64, f64),
) -> Result<RecipeNodeId, Box<dyn Error>> {
    let square = LoopProgram::rectangle(cx, 0.0, 2.0 * h, 2.0 * h)?;
    let height = Formula::literal(dz, Dimension::Length)?;
    Ok(prism(rec, [square], height)?)
}

/// A one-boolean document with the boolean placed in the world. `a` and
/// `b` are [`slab`]'s numbers, and `rise` is how far `b` stands above
/// `a`.
fn build_doc(
    label: &str,
    op: BooleanOp,
    a: (f64, f64, f64),
    (rise, b): (f64, (f64, f64, f64)),
    tol: Tol,
) -> Result<ProfileDoc, Box<dyn Error>> {
    let empty = ProfileDoc::empty(DocumentId::derive(label), tol);
    let mut rec = Recording::start(&empty, tol);
    // Each slab is drawn on its own `xy`; the second is placed `rise` up
    // in the first's space, so the boolean reads one space.
    let a = slab(&mut rec, a)?;
    let b = slab(&mut rec, b)?;
    let b = seat(&mut rec, b, a, slides([0.0, 0.0, rise]))?.copy;
    let boolean = rec.insert(match op {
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
    })?;
    product_in_world(&mut rec, boolean)?;
    Ok(rec.finish()?.doc)
}

/// The two-cube DISJOINT union: two unit cubes three units apart, united
/// into one body.
fn two_cubes(tol: Tol) -> ProfileDoc {
    build_doc(
        "pncad-demo-checks-disjoint",
        BooleanOp::Union,
        (0.0, 0.5, 1.0),
        (0.0, (3.0, 0.5, 1.0)),
        tol,
    )
    .unwrap_or_else(|err| panic!("the two cubes' document is refused: {err}"))
}

/// The voided block: a cube with a smaller one subtracted from strictly
/// inside it.
fn voided_block(tol: Tol) -> ProfileDoc {
    build_doc(
        "pncad-demo-checks-voided",
        BooleanOp::Subtract,
        (0.0, 1.5, 3.0),
        (1.0, (0.0, 0.5, 1.0)),
        tol,
    )
    .unwrap_or_else(|err| panic!("the voided block's document is refused: {err}"))
}

/// This scene's recipe, as a document the GUI can open: the two-cube
/// DISJOINT union the narration checks first.
///
/// The same document the narration walks — a reader who opens
/// this in the viewer is looking at the document the connectedness
/// finding was raised against.
pub fn gallery_document(tol: Tol) -> ProfileDoc {
    two_cubes(tol)
}

pub fn narration(tol: Tol) {
    // (a) Two unit cubes three units apart, deliberately united into
    // one body: nothing in the document says two pieces were meant.
    let doc = two_cubes(tol);
    let ev = evaluated(&doc, tol);
    let cfg = ChecksConfig::default();
    let report =
        run_checks(&doc, &ev, &cfg, &pncad::document::Stop::default(), tol).expect("checks run");
    println!("   a two-cube DISJOINT union, checked as it stands:");
    println!("   {}", report.spoken(&doc));
    assert_eq!(report.findings.len(), 1);

    // The check REPORTS: its knob is an `Advisory`, so no
    // configuration makes the enforcement door refuse the count.
    assert!(enforce_checks(&report, &cfg).is_ok());

    // (b) The same document with the disjointness said in it: the
    // finding carries the assertion, and its edits author it.
    let Some(CarriedAssertion::Claim(claim)) = report.findings[0].carried_assertion() else {
        panic!("a count of pieces carries the assertion that says it")
    };
    let doc = claim.edits(&doc, tol).expect("the assertion applies").doc;
    let ev = evaluated(&doc, tol);
    let report =
        run_checks(&doc, &ev, &cfg, &pncad::document::Stop::default(), tol).expect("checks run");
    println!("   the same document, asserting the two pieces it means:");
    println!("   {}", report.spoken(&doc));
    assert!(report.findings.iter().all(|f| f.quiet.is_some()));

    // (c) The void birth: A ∖ B with B strictly inside. Two shells,
    // ONE piece — a cavity is boundary, not a piece.
    let doc = voided_block(tol);
    let ev = evaluated(&doc, tol);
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
