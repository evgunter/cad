//! **A vertex's gap from an edge over a box covers every member of it**, so an
//! assertion on it does not hold where a member violates it.
//!
//! A slab extruded at a slant, and a small cube whose corner stands square off
//! the slab's leaning edge, near its middle. The slab's wall turns about that
//! edge with `s`. Over the box the corner's side of the wall is open, and at a
//! member the corner stands over the wall, which is then nearer than the edge
//! (`topo::Link::offset`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::fixture::{self, Recorder, ename, len, vname, vpiece};

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::{SymbolicDials, assertion_at};
use editor_core::{
    AssertionRelation, AssertionVerdict, CancelToken, CapEnd, Claim, Dimension, Distribution,
    DocEdit, EvalOptions, Evaluation, Formula, FreeVar, LoopProgram, MeasurePrimitive, Node,
    ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, RoleSeg, SitedRef, Stop, UnitSym,
    ValuePayload, VarDecl, VarName,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Sym, Tol};

fn s() -> Formula {
    Formula::named(VarName::from_static("s"), Dimension::Length)
}

fn extrude(r: &mut Recorder, sketch: LoopProgram<Formula>, by: f64, slide: f64) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![sketch.into()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(by),
        slide: [len(slide), len(0.0)],
    })
}

/// The gap is 0.25, the corner's distance from the edge, where the wall turns
/// away, and `0.25·cos` of the wall's turn where it turns under the corner. It
/// is asserted at least 0.2497, over a turn that brings it to 0.24944.
#[test]
fn an_assertion_on_a_vertexs_gap_does_not_hold_over_a_box_whose_member_violates_it() {
    let h = 0.1;
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -h, hi: h }),
        }),
    });
    let to = |x: f64, y: Formula| ProgramStep::LineTo(ProgramTarget::Point([len(x), y].into()));
    let slab = LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        to(-4.0, s()),
        to(-4.0, len(-1.0)),
        to(0.0, len(-1.0)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let slab = extrude(&mut r, slab, 1.0, 2.5);
    let corners = vec![(0.0, 0.0), (0.1, 0.0), (0.1, 0.1), (0.0, 0.1)];
    let cube = extrude(&mut r, LoopProgram::polygon(corners).unwrap(), 0.1, 0.0);
    let stood = r.place(slab);
    let off = r.in_world(cube, &editor_core::test_support::shift([1.27, 0.25, 0.508]));
    let leaning = RoleSeg::LateralEdge(vpiece(&r.doc, slab, 0, 0));
    let corner = RoleSeg::CapVertex(CapEnd::Start, vpiece(&r.doc, cube, 0, 0));
    let (doc, gap) = fixture::measure_node(
        &r.doc,
        MeasurePrimitive::Gap { outer: 0, inner: 1 },
        vec![
            SitedRef::new(stood, ename(slab, leaning)),
            SitedRef::new(off, vname(cube, corner)),
        ],
    );
    r.doc = doc;
    let claim = r.insert(Node::Assertion(Claim::Value {
        value: fixture::value_of(&r.doc, gap),
        bound: len(0.2497),
        relation: AssertionRelation::AtLeast,
    }));
    let doc = r.doc;
    let var = doc
        .resolve_var(&VarName::from_static("s").into())
        .expect("the wall's variable");
    let over = |lo: f64, hi: f64| {
        ParamBox::from_axes(BTreeMap::from([(var, BoxAxis::Varying { lo, hi })]))
    };
    // The whole box, and its high end alone.
    let (whole, high) = (over(-h, h), over(h * (1.0 - 1e-9), h));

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
    let ((lo, hi), (member, _)) = (measured(&whole), measured(&high));
    assert!(
        (member - 0.249_435_5).abs() < 1e-6,
        "the member's gap: {member}"
    );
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
        matches!(verdict(&high), AssertionVerdict::Violated { .. }),
        "the high end violates it: {:?}",
        verdict(&high)
    );
    assert!(
        !matches!(verdict(&whole), AssertionVerdict::Holds { .. }),
        "it holds over a box that holds the high end: {:?}",
        verdict(&whole)
    );
}
