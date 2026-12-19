//! **The parametric acceptance scene's rows** (LIB-SWITCH §7,
//! PROFILES-V2 §V8).
//!
//! `plate_param` is the corpus's first document whose PROFILE geometry
//! is driven by a document parameter. These rows are the demonstration
//! §V8 asks for — "one scene gains a REAL parameter and demonstrates:
//! edit param → re-evaluate → new geometry; drive it into a refusal →
//! typed error names the step" — plus the two doors §7 adds: the
//! validate ladder as a SECOND refusal class, and the doors, which
//! read no value (`[recipe.doors]`): a zero radius written at the slot
//! and one reached through the parameter refuse alike, at evaluation.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;

use crate::fixture::len;
use corpus::plate_param::{
    HOLE_CENTRES, HOLE_R, HOLE_R_VALUE, PLATE, PLATE_DEPTH, hole_loop, plate_profile,
};
use corpus::{body_of, eval};
use editor_core::{
    Dimension, DocEdit, EvalOutcome, FreeVar, Node, NodeErrorKind, NodeResult, ProfileDoc,
    RecipeNodeId, SlotId, StepArg, VarName, apply,
};
use editor_core::{WrittenLoop, WrittenPlace};
use geom_core::Tol;
use profile::{ContactKind, PathError, ProfileError, ReplayErrorKind};

/// The document, plus the ids the rows address.
struct Scene {
    doc: ProfileDoc,
    profile: RecipeNodeId,
    solid: RecipeNodeId,
}

/// The parametric plate ALONE (no tab, no union): the rows below are
/// about the profile and its parameter, and a boolean between them and
/// the refusal only adds noise. The corpus document keeps the union;
/// this is the same profile on a bare extrude.
fn scene() -> Scene {
    let doc = ProfileDoc::empty_derived("switch_plate_param", Tol::witness());
    let doc = apply(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static(HOLE_R),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, HOLE_R_VALUE)),
        },
        Tol::witness(),
    )
    .expect("the parameter declares")
    .doc;
    let applied = apply(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(plate_profile())),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the parametric profile inserts");
    let profile = applied.record.minted.expect("profile id");
    let applied = apply(
        &applied.doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: profile.into(),
                distance: len(PLATE_DEPTH),
            }),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the extrude inserts");
    let solid = applied.record.minted.expect("solid id");
    Scene {
        doc: applied.doc,
        profile,
        solid,
    }
}

/// Re-point `hole_r` — the edit that must NEVER refuse at the door
/// (§4d: `DefineVar` does not refuse for downstream profile breakage).
fn set_hole_r(doc: &editor_core::ProfileDoc, value: f64) -> ProfileDoc {
    apply(
        doc,
        &DocEdit::DefineVar {
            var: VarName::from_static(HOLE_R).into(),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, value)),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("DefineVar never refuses for downstream profile breakage")
    .doc
}

/// `id`'s replay refusal in `doc`: its loop, its step and its class.
fn replay_refusal(
    doc: &editor_core::ProfileDoc,
    id: RecipeNodeId,
) -> Option<(u32, usize, profile::PathErrorKind)> {
    let ev = eval::<f64>(doc);
    match ev.nodes.iter().find(|(n, _)| **n == id).map(|(_, r)| r) {
        Some(NodeResult::Failed(e)) => match &e.kind {
            NodeErrorKind::ProfileReplay { loop_, error, .. } => match &error.kind {
                ReplayErrorKind::Path(path) => Some((*loop_, error.step(), path.kind())),
                ReplayErrorKind::Transition { .. } => None,
            },
            _ => None,
        },
        _ => None,
    }
}

// ------------------------------------------------------------------
// Row 1 — edit the parameter, re-evaluate, get NEW geometry
// ------------------------------------------------------------------

/// The switch's headline claim, executed: one `DefineVar` changes a
/// profile's geometry, and changes it by the right amount.
///
/// The oracle is exact in the plate term and analytic in the holes: a
/// plate of `w·h·d` less two cylinders of radius r, so the volume moves
/// by `2·π·(r1² − r0²)·d`. The kernel's cylinder is an analytic
/// carrier, so the agreement is to a tolerance rather than to bits —
/// this row is about the DERIVATIVE being right, not about bit
/// identity (which the corpus round-trip rows already pin).
#[test]
fn a_parameter_edit_re_evaluates_into_new_geometry() {
    let s = scene();
    let (x0, x1, y0, y1) = PLATE;
    let plate = (x1 - x0) * (y1 - y0) * PLATE_DEPTH;

    let volume_at = |r: f64| {
        let doc = set_hole_r(&s.doc, r);
        let ev = eval::<f64>(&doc);
        assert_eq!(ev.outcome, EvalOutcome::Completed, "r = {r} evaluates");
        topo::test_support::pinned_volume(
            "mass properties",
            &topo::test_support::finished(
                "the measured body",
                topo::Body::clone(&(body_of(&ev, s.solid))),
                Tol::witness(),
            ),
            Tol::witness(),
        )
        .volume
    };

    let small = volume_at(HOLE_R_VALUE);
    let large = volume_at(0.4);

    // The geometry really moved.
    assert!(
        large < small,
        "growing the holes must remove material: {large} !< {small}"
    );
    // And it moved by the parametric amount, both holes together.
    let expected = |r: f64| plate - 2.0 * std::f64::consts::PI * r * r * PLATE_DEPTH;
    for (r, got) in [(HOLE_R_VALUE, small), (0.4, large)] {
        let want = expected(r);
        assert!(
            (got - want).abs() < 1e-6,
            "r = {r}: volume {got} vs oracle {want}"
        );
    }
}

/// The parameter is SHARED between the two hole loops, so one edit
/// moves both — the sharing the expression layer exists for. Measured
/// by the volume delta being twice a single hole's.
#[test]
fn one_parameter_drives_both_holes() {
    let s = scene();
    let delta = {
        let a = eval::<f64>(&set_hole_r(&s.doc, 0.2));
        let b = eval::<f64>(&set_hole_r(&s.doc, 0.3));
        topo::test_support::pinned_volume(
            "a",
            &topo::test_support::finished(
                "the measured body",
                topo::Body::clone(&(body_of(&a, s.solid))),
                Tol::witness(),
            ),
            Tol::witness(),
        )
        .volume
            - topo::test_support::pinned_volume(
                "b",
                &topo::test_support::finished(
                    "the measured body",
                    topo::Body::clone(&(body_of(&b, s.solid))),
                    Tol::witness(),
                ),
                Tol::witness(),
            )
            .volume
    };
    let one_hole = std::f64::consts::PI * (0.3 * 0.3 - 0.2 * 0.2) * PLATE_DEPTH;
    assert!(
        (delta - 2.0 * one_hole).abs() < 1e-6,
        "delta {delta} should be two holes' worth ({})",
        2.0 * one_hole
    );
    assert_eq!(HOLE_CENTRES.len(), 2, "the scene has two holes to share");
}

// ------------------------------------------------------------------
// Row 2 — drive it into a REPLAY refusal; the error names the step
// ------------------------------------------------------------------

/// r → 0: the driver refuses `NonpositiveCircleRadius`, and the node's
/// typed error names the LOOP and the STEP (§7's row, verbatim).
///
/// Note which door this is NOT: `DefineVar` applies cleanly. A
/// program that refuses under the current binding is legal AT REST
/// (V1 class 2) — the refusal is the evaluation's, not the edit's.
#[test]
fn a_zero_radius_refuses_at_replay_naming_the_loop_and_step() {
    let s = scene();
    let doc = set_hole_r(&s.doc, 0.0);
    let ev = eval::<f64>(&doc);

    let failed = ev
        .nodes
        .iter()
        .find(|(n, _)| **n == s.profile)
        .map(|(_, r)| r)
        .expect("the profile node has a result");
    let NodeResult::Failed(err) = failed else {
        panic!("a zero hole radius must refuse: {failed:?}");
    };
    let NodeErrorKind::ProfileReplay { loop_, error, .. } = &err.kind else {
        panic!("expected the replay class, got {:?}", err.kind);
    };

    // The LOOP: hole 0 is loop 1 (the outline is loop 0).
    assert_eq!(*loop_, 1, "the first hole is loop 1");
    // The STEP: a circle program is exactly one step.
    assert_eq!(error.step(), 0, "a Circle program's only step");
    // And the refusal is the named one.
    assert!(
        matches!(
            error.kind,
            ReplayErrorKind::Path(PathError::NonpositiveCircleRadius { .. })
        ),
        "expected NonpositiveCircleRadius, got {:?}",
        error.kind
    );

    // What the profile wrote is kept beside the refusal: the outline
    // whole, both holes cut at their one step with nothing before it to
    // draw, each at its own centre; and the refusal names the first
    // refused loop alone. Red if a replay refusal keeps nothing, if a
    // loop after the refused one is not replayed, if a hole that drew
    // nothing has no place, or if the second hole is named too.
    let written = ev.written(s.profile).expect("the loops are kept");
    assert!(written.frame.is_none(), "a free profile has no frame");
    assert!(
        matches!(written.loops[0], WrittenLoop::Closed(_)),
        "the outline replays whole: {:?}",
        written.loops[0]
    );
    for (hole, &(x, y)) in written.loops[1..].iter().zip(HOLE_CENTRES.iter()) {
        let WrittenLoop::Cut {
            drawn: None,
            anchor: Some(anchor),
        } = hole
        else {
            panic!("a zero-radius hole draws nothing and is at its centre: {hole:?}");
        };
        assert!(
            anchor.x == x && anchor.y == y,
            "the hole is at its centre ({x}, {y}): {anchor:?}"
        );
    }
    assert_eq!(written.loops.len(), 3, "every loop is kept");
    assert_eq!(
        written.named,
        [WrittenPlace::Stop(1)],
        "the refused loop, and only it"
    );
}

// ------------------------------------------------------------------
// Row 3 — drive it into a VALIDATE refusal (a different door)
// ------------------------------------------------------------------

/// r → 0.8: both holes replay fine, but they now overlap each other,
/// so the VALIDATE ladder refuses. Two refusal classes, one parameter
/// — which is the point of pinning both.
#[test]
fn an_overlapping_radius_refuses_at_validate() {
    let s = scene();
    // The separation makes 0.8 an overlap of the holes with each other
    // while both still clear the plate walls.
    let gap = HOLE_CENTRES[1].0 - HOLE_CENTRES[0].0;
    assert!(2.0 * 0.8 > gap, "0.8 must actually overlap the holes");

    let doc = set_hole_r(&s.doc, 0.8);
    let ev = eval::<f64>(&doc);
    let failed = ev
        .nodes
        .iter()
        .find(|(n, _)| **n == s.profile)
        .map(|(_, r)| r)
        .expect("the profile node has a result");
    let NodeResult::Failed(err) = failed else {
        panic!("an overlapping profile must refuse: {failed:?}");
    };

    // The VALIDATE class, typed — and NOT the replay class: both hole
    // programs elaborate fine, it is the assembled profile that is bad.
    let NodeErrorKind::Profile(ProfileError::NonSimple {
        first,
        second,
        kind,
    }) = &err.kind
    else {
        panic!("expected Profile(NonSimple), got {:?}", err.kind);
    };

    // Pin WHICH refusal: the two HOLES crossing EACH OTHER. This is what
    // makes the engineered separation load-bearing — a hole/wall
    // crossing would name loop 0 and pass a weaker assertion.
    assert_eq!(*kind, ContactKind::Crossing);
    let mut loops = [first.loop_index, second.loop_index];
    loops.sort_unstable();
    assert_eq!(
        loops,
        [1, 2],
        "the two hole loops must be the offenders, not the outline (loop 0): \
         {first} × {second}"
    );

    // The loops a failed validation refused are kept whole, indexed
    // as its refusal counts them: a hole is one segment, and the
    // refusal's places are what is named on them.
    let written = ev.written(s.profile).expect("the loops are kept");
    assert_eq!(written.loops.len(), 3, "every loop is kept");
    assert!(
        (written.loops.iter()).all(|lp| matches!(lp, WrittenLoop::Closed(_))),
        "every loop replayed whole: {:?}",
        written.loops
    );
    assert_eq!(
        (first.segment_index, second.segment_index),
        (0, 0),
        "a hole is one segment: {first} × {second}"
    );
    assert_eq!(
        written.named,
        [
            WrittenPlace::Segment(*first),
            WrittenPlace::Segment(*second)
        ],
        "the two crossing segments, in the refusal's order"
    );
}

// ------------------------------------------------------------------
// Row 4 — the doors read no value
// ------------------------------------------------------------------

/// The two doors, side by side: writing a refusing radius INTO the
/// program and re-pointing the document parameter to the same
/// effective value are both admitted, and both surface at evaluation
/// (`[recipe.doors]`: a door judges the document, never one
/// evaluation of it).
#[test]
fn the_slot_door_and_define_var_both_leave_a_zero_radius_to_evaluation() {
    let s = scene();
    let radius_slot = SlotId::Profile {
        loop_: 1,
        step: 0,
        arg: StepArg::Radius,
    };

    // (a) Writing zero into the slot: admitted, refused at evaluation.
    let written = apply(
        &s.doc,
        &DocEdit::SetParam {
            node: s.profile,
            slot: radius_slot,
            value: len(0.0).into(),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the slot door reads no value");
    let zero_radius = Some((1, 0, profile::PathErrorKind::NonpositiveCircleRadius));
    assert_eq!(
        replay_refusal(&written.doc, s.profile),
        zero_radius,
        "the zero radius refuses at evaluation, at the hole's circle step"
    );

    // (b) The same breakage via the document parameter: APPLIES, and
    //     surfaces later, at evaluation.
    let doc = set_hole_r(&s.doc, 0.0);
    assert_eq!(
        replay_refusal(&doc, s.profile),
        zero_radius,
        "the same refusal, at the same step"
    );

    // (c) And a GOOD radius evaluates cleanly, so (a) is a refusal
    //     about the value, not about the slot.
    let ok = apply(
        &s.doc,
        &DocEdit::SetParam {
            node: s.profile,
            slot: radius_slot,
            value: len(0.3).into(),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("a well-formed radius applies");
    let ev = eval::<f64>(&ok.doc);
    assert_eq!(ev.outcome, EvalOutcome::Completed);
}

/// The profile node really does expose the parametric slots (§5 item 3:
/// profile nodes flip from slot-free), and the hole radii are among
/// them.
#[test]
fn the_hole_radii_are_addressable_slots() {
    let s = scene();
    let node = s.doc.node(s.profile).expect("the profile node");
    let Node::Profile(program) = node else {
        panic!("expected a profile node");
    };
    for loop_ in 1..=2 {
        let slot = SlotId::Profile {
            loop_,
            step: 0,
            arg: StepArg::Radius,
        };
        assert!(
            node.slots().contains(&slot),
            "loop {loop_}'s radius should be addressable"
        );
    }
    // Sanity: the helper builds the same loop the document carries —
    // its radius authored by name, and stored as a reader of the
    // variable that name holds.
    let circle = |lp: &editor_core::LoopProgram| match lp {
        editor_core::LoopProgram::Circle { centre, radius } => (
            centre.map(|c| s.doc.written(&editor_core::Expr::var(c, Dimension::Length))),
            s.doc.unparse(
                &s.doc
                    .written(&editor_core::Expr::var(*radius, Dimension::Length)),
            ),
        ),
        other => panic!("a hole is a circle, got {other:?}"),
    };
    assert_eq!(
        program.loops.get(1).map(circle),
        Some(match hole_loop(HOLE_CENTRES[0]) {
            editor_core::LoopProgram::Circle { centre, radius } =>
                (centre, s.doc.unparse(&radius),),
            other => panic!("a hole is a circle, got {other:?}"),
        }),
        "the hole loop is the shared-parameter circle"
    );
}

/// **A profile refused at resolve keeps the loops that resolve, and
/// re-resolving them decides nothing for the node.** The circle reads a
/// variable the document then deletes, so the program refuses at loop 0
/// and never resolves loop 1, a chain whose `line_to x = 1` is found
/// along its heading by walking the pen. The kept chain is re-resolved
/// and replayed aside: the node's log is its twin's, the same circle
/// with no chain beside it, whose refusal is the same and keeps nothing
/// to re-resolve.
#[test]
fn a_resolve_refusal_keeps_the_other_loops_and_logs_nothing_for_them() {
    use editor_core::{Formula, LoopProgram, ProfileProgram, ProgramStep, ProgramTarget};
    let tol = Tol::witness();
    let at = |x: f64, y: f64| [len(x), len(y)];
    let pen_loop = LoopProgram::Chain(vec![
        ProgramStep::At(at(0.0, 0.0)),
        ProgramStep::Angle(Formula::zero(Dimension::Angle)),
        ProgramStep::LineTo(ProgramTarget::AtX(len(1.0))),
        ProgramStep::LineTo(ProgramTarget::Point(at(1.0, 1.0))),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let circle = || LoopProgram::Circle {
        centre: at(5.0, 5.0),
        radius: Formula::named(VarName::from_static(HOLE_R), Dimension::Length),
    };
    let inserted = |doc: &ProfileDoc, loops| {
        let applied = apply(
            doc,
            &DocEdit::InsertNode {
                node: Box::new(Node::Profile(ProfileProgram {
                    loops,
                    ids: Vec::new(),
                    on: None,
                })),
                fresh: Vec::new(),
            },
            tol,
        )
        .expect("the profile inserts");
        (applied.doc, applied.record.minted.expect("an id"))
    };
    let doc = apply(
        &ProfileDoc::empty_derived("resolve-refusal-keeps", tol),
        &DocEdit::DeclareVar {
            name: VarName::from_static(HOLE_R),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.1)),
        },
        tol,
    )
    .expect("declares")
    .doc;
    let (doc, profile) = inserted(&doc, vec![circle(), pen_loop]);
    let (doc, twin) = inserted(&doc, vec![circle()]);
    let var = doc.var_named(HOLE_R).expect("declared");
    let doc = apply(&doc, &DocEdit::DeleteVar { var: var.into() }, tol)
        .expect("a variable deletes, its readers left unresolved")
        .doc;
    let ev = eval::<f64>(&doc);
    let error = |node| match ev.result(node) {
        Some(NodeResult::Failed(err)) => err,
        other => panic!("the profile refuses at resolve: {other:?}"),
    };
    let (err, twin_err) = (error(profile), error(twin));
    assert_eq!(
        format!("{:?}", err.kind),
        format!("{:?}", twin_err.kind),
        "the premise: both refuse alike, on the circle"
    );
    let written = ev.written(profile).expect("the loops are kept");
    assert!(
        matches!(
            written.loops[..],
            [WrittenLoop::Unresolved { .. }, WrittenLoop::Closed(_)]
        ),
        "the circle unresolved, the chain kept whole: {:?}",
        written.loops
    );
    assert!(
        err.verdicts.len() == twin_err.verdicts.len()
            && err.escalations.len() == twin_err.escalations.len(),
        "re-resolving the kept chain logged into the node's frame: {} verdicts, its twin {}",
        err.verdicts.len(),
        twin_err.verdicts.len()
    );
}
