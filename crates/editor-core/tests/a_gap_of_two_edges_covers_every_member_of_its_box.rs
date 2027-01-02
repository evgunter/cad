//! **A gap of two edges over a box covers every member of it**, so an
//! assertion on it does not hold where a member violates it.
//!
//! A block, and an extruded triangle leaning by a thousandth of a turn beside
//! the block's upright edge, inside it. One corner of the triangle moves by
//! `s`. Over the box the two faces' offsets run along the triangle's edge at
//! rates whose difference holds zero, so the place where they are equal, the
//! least's, has no bounded place on the edge (`topo::Link::lowest_on`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::fixture::{self, Recorder, ename, len, piece, vpiece};

use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, SymbolicDials, assertion_at, drive};
use editor_core::{
    AssertionRelation, AssertionVerdict, CancelToken, CapEnd, Claim, Dimension, Distribution,
    DocEdit, EvalOptions, Evaluation, Formula, FreeVar, LoopProgram, MeasurePrimitive, Node,
    ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, RoleSeg, SitedRef, Stop, UnitSym,
    ValuePayload, VarDecl, VarName,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Sym, Tol, Turns};

fn s() -> Formula {
    Formula::named(VarName::from_static("s"), Dimension::Length)
}

fn extrude(r: &mut Recorder, sketch: LoopProgram<Formula>, by: f64) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![sketch.into()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(by),
        slide: editor_core::straight(),
    })
}

/// The gap is `−0.1` where `s ≥ 0`, and `−(0.1 + h/3)` at `s = −h/2`. It is
/// asserted at least `−(0.1 + h/4)`, over `s` from `−h/2` to `3h/2`.
///
/// **And the drive ends**: it splits down to where the gap meets the bound, at
/// `s = −h/3`, and leaves nothing else open. Over the half of the box above
/// `s = h/2` the box loses the place of a tie that the witness reads, and neither
/// record holds it.
///
/// Pinned red at 1e-6, where since BOXFINISH PR 11942 a leaf from −0.8359·h to
/// −0.8340·h stops as a sliver of the assertion's bound, further from the place
/// the gap meets it than the row allows
/// (`work/boxfinish/at-1e-6-a-gap-of-two-edges-leaves-a-sliver-wider-than-its-row-allows-beside-the-bound.md`).
#[test]
fn an_assertion_on_a_gap_does_not_hold_over_a_box_whose_member_violates_it() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "the gap's drive",
        &[
            "h is refused away from the bound: SliverTerminal { predicate: \"editor_core::AssertionRead::Bound\" }",
        ],
        an_assertion_on_a_gap_does_not_hold_over_a_box_whose_member_violates_it_row,
    );
}

/// The row [`an_assertion_on_a_gap_does_not_hold_over_a_box_whose_member_violates_it`]
/// runs, under its pin.
fn an_assertion_on_a_gap_does_not_hold_over_a_box_whose_member_violates_it_row() {
    // The lean over the edge's length, 1 m.
    let h = (core::f64::consts::TAU / 1000.0).sin();
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.5 * h,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -h, hi: h }),
        }),
    });
    let corners = vec![(0.0, 0.0), (-2.0, 0.0), (-2.0, -2.0), (0.0, -2.0)];
    let block = extrude(&mut r, LoopProgram::polygon(corners).unwrap(), 10.0);
    let to = |x: Formula, y: f64| ProgramStep::LineTo(ProgramTarget::Point([x, len(y)].into()));
    let triangle = LoopProgram::Chain(vec![
        ProgramStep::Start([len(-0.1), len(0.0)].into()),
        to(Formula::add(len(-0.1), s()).unwrap(), 1.0),
        to(len(-0.6), 0.5),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let blade = extrude(&mut r, triangle, 0.25);
    let lean = editor_core::rotate_by_turns_then_translate(
        [1.0, 0.0, 0.0],
        Turns::new(249, 1000).unwrap(),
        [0.0, -0.1 - h, 6.0],
        fixture::band(),
    )
    .unwrap();
    let (stood, leant) = (r.place(block), r.in_world(blade, &lean));
    let upright = RoleSeg::LateralEdge(vpiece(&r.doc, block, 0, 0));
    let slanted = RoleSeg::RimEdge(CapEnd::Start, piece(&r.doc, blade, 0, 0).into());
    let (doc, gap) = fixture::measure_node(
        &r.doc,
        MeasurePrimitive::Gap { outer: 0, inner: 1 },
        vec![
            SitedRef::new(stood, ename(block, upright)),
            SitedRef::new(leant, ename(blade, slanted)),
        ],
    );
    r.doc = doc;
    let claim = r.insert(Node::Assertion(Claim::Value {
        value: fixture::value_of(&r.doc, gap),
        bound: len(-0.1 - 0.25 * h),
        relation: AssertionRelation::AtLeast,
    }));
    let doc = r.doc;
    let var = doc
        .resolve_var(&VarName::from_static("s").into())
        .expect("the corner's variable");
    let over = |lo: f64, hi: f64| {
        ParamBox::from_axes(BTreeMap::from([(var, BoxAxis::Varying { lo, hi })]))
    };
    // The whole box, and its low end alone.
    let (whole, low) = (over(-h, h), over(-h, -h * (1.0 - 1e-9)));

    let measured = |b: &ParamBox| {
        fixture::in_session(|| {
            let options = EvalOptions {
                param_box: Some(Arc::new(b.clone())),
                ..EvalOptions::default()
            };
            let run: Evaluation<Sym<Interval>> = editor_core::test_support::evaluate(
                &doc,
                None,
                &CancelToken::new(),
                &options,
                Tol::witness(),
            );
            match &run.usable(gap).expect("the gap reads").payload {
                ValuePayload::Measure { value, .. } => (value.lo(), value.hi()),
                other => panic!("a measure, not {}", other.kind_name()),
            }
        })
    };
    let ((lo, hi), (member, _)) = (measured(&whole), measured(&low));
    assert!((member + 0.1 + h / 3.0).abs() < 1e-6, "the member's gap");
    assert!(
        lo <= member && member <= hi,
        "the gap over the box, [{lo}, {hi}], misses a member's {member}"
    );

    let verdict = |b: &ParamBox| {
        assertion_at(
            &doc,
            claim,
            b,
            SymbolicDials::default(),
            &Stop::default(),
            Tol::witness(),
        )
        .expect("nothing stops it")
        .expect("a verdict")
    };
    assert!(
        matches!(verdict(&low), AssertionVerdict::Violated { .. }),
        "the low end violates it: {:?}",
        verdict(&low)
    );
    assert!(
        !matches!(verdict(&whole), AssertionVerdict::Holds { .. }),
        "it holds over a box that holds the low end: {:?}",
        verdict(&whole)
    );

    let settings = DriveConfig {
        max_leaves: 64,
        ..DriveConfig::default()
    };
    let driven = drive(
        &doc,
        &analyzed_box(&doc, &AnalysisPolicy::default()),
        &settings,
        &Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    let span = |b: &ParamBox| b.get(var).expect("the corner's axis").span();
    assert!(
        driven.certified().iter().any(|l| {
            let (lo, hi) = span(&l.box_);
            lo <= 0.25 * h && 0.75 * h <= hi
        }),
        "one leaf holds the upper half"
    );
    for leaf in driven.refused() {
        let (lo, hi) = span(&leaf.box_);
        assert!(
            (lo + 5.0 * h / 6.0).abs() < 1e-4 * h && (hi + 5.0 * h / 6.0).abs() < 1e-4 * h,
            "[{:.6}, {:.6}]h is refused away from the bound: {:?}",
            lo / h,
            hi / h,
            leaf.reason
        );
    }
}
