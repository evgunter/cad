//! **Every taker of a `⊔` holds the witness's record, at every lane,
//! in shapes beyond one union** (review of `boxfinish/gather-taker-census`).
//!
//! The `⊔`'s gate runs once per value at the box scalars
//! (`topo::Replay`'s gate run) and each taker relogs its record. These
//! shapes take one `⊔` by different verbs (a union of it alone, a union
//! of it with another body, a subtract from it, an intersect of it
//! alone), nest it in another `⊔`, and move it; each taker's record at
//! `Interval` and `Sym<Interval>` must be the one the same taker holds
//! at `f64`.
//!
//! Red under: a box scalar's `take` that does not relog the run's
//! record; and one that relogs it only at the first take of a value
//! (every later taker then holds no census).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len, square};
use editor_core::drive::DriveConfig;
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, TargetAxis, UnitSym, VarName,
};
use geom_core::{Interval, Sym, Tol};

/// A block: a square of half-side 5 mm about `(cx, 0)`, extruded 1 cm.
fn block(r: &mut Recorder, cx: f64) -> RecipeNodeId {
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon(square(cx, 0.0, 0.005))
                .expect("finite corners")
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(0.01),
        slide: editor_core::straight(),
    })
}

/// Two blocks assembled and a corner of the first cut away, the second
/// diagonally past the first and slid along it: they touch along part of
/// an edge of each, which the body records. A `⊔` of copies of it confirms each copy's
/// records at its gate, so that gate's record holds census verdicts
/// however far apart the copies stand; copies of a body holding no record
/// leave it none. The cut is there because its body is finished, and holds
/// the records, at every lane; a `⊔`'s own leaf holds them at `f64` alone
/// (`work/boxfinish/a-box-lanes-join-hands-on-none-of-the-records-its-census-wrote.md`).
fn touching(r: &mut Recorder) -> RecipeNodeId {
    let a = block(r, 0.0);
    let b = block(r, 0.0);
    let b = r.against(a, b, &editor_core::test_support::shift([0.01, 0.002, 0.01]));
    let touching = r.insert(Node::Assemble {
        members: Bodies::spelled(vec![a.into(), b.into()]),
    });
    let corner = block(r, 0.0);
    let corner = r.against(
        a,
        corner,
        &editor_core::test_support::shift([-0.008, -0.008, 0.002]),
    );
    r.insert(Node::Subtract {
        from: touching.into(),
        tool: Bodies::spelled(vec![corner.into()]),
    })
}

/// Two copies of two touching blocks, one turned about `z` by
/// `theta` (uniform over `±half`), gathered by an `Assemble` of the two;
/// and a block placed clear of them. Returns the recorder, the gather
/// and the block.
fn base(half: f64) -> (Recorder, RecipeNodeId, RecipeNodeId) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("theta"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Angle,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Angle),
            distribution: Some(editor_core::Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let member = touching(&mut r);
    let turned = r.in_world_by(
        member,
        fixture::turned_to(
            [0.03, 0.0, 0.0],
            &[(
                TargetAxis::Z,
                Formula::named(VarName::from_static("theta"), Dimension::Angle),
            )],
        ),
    );
    let rest = r.in_world_by(member, fixture::turned_to([-0.03, 0.0, 0.0], &[]));
    let tool = block(&mut r, 0.0);
    let tool = r.in_world_by(tool, fixture::turned_to([0.0, 0.1, 0.0], &[]));
    let gather = r.insert(Node::Assemble {
        members: Bodies::spelled(vec![turned.into(), rest.into()]),
    });
    (r, gather, tool)
}

/// The record `node` holds in `ev`: its verdicts, in order.
fn record<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> Vec<String> {
    if let Some(e) = ev.node_error(node) {
        panic!("{node:?} builds: {:?}", e.kind);
    }
    ev.stand(node)
        .ok()
        .map(|r| r.verdicts().iter().map(|v| format!("{v:?}")).collect())
        .expect("the node holds a record")
}

/// Each of `takers` holds at `Interval` and at `Sym<Interval>` the
/// record it holds at `f64`, which holds verdicts of the `⊔`'s census.
fn takers_hold_the_witness(shape: &str, doc: &ProfileDoc, takers: &[RecipeNodeId]) {
    let tol = Tol::witness();
    let o = EvalOptions::default();
    let witness: Evaluation<f64> = evaluate(doc, None, &CancelToken::new(), &o, tol);
    let interval: Evaluation<Interval> = evaluate(doc, None, &CancelToken::new(), &o, tol);
    let budget = DriveConfig::default().symbolic.budget();
    let (symbolic, _) = geom_core::sym::with_session(budget, || {
        let ev: Evaluation<Sym<Interval>> = evaluate(doc, None, &CancelToken::new(), &o, tol);
        takers.iter().map(|&t| record(&ev, t)).collect::<Vec<_>>()
    });
    for (k, &taker) in takers.iter().enumerate() {
        let expected = record(&witness, taker);
        assert!(
            expected.iter().any(|v| v.contains("topo::CensusRead::")),
            "{shape}: taker {k} holds the gather's census: {expected:?}"
        );
        assert_eq!(
            record(&interval, taker),
            expected,
            "{shape}: Interval: taker {k} holds the witness's record"
        );
        assert_eq!(
            symbolic[k], expected,
            "{shape}: Sym<Interval>: taker {k} holds the witness's record"
        );
    }
}

#[test]
fn every_taker_of_a_gather_holds_the_witness_record_in_every_shape() {
    let (mut r, g, c) = base(0.01);
    let t1 = r.insert(Node::Union {
        members: Bodies::spelled(vec![g.into()]),
    });
    let t2 = r.insert(Node::Union {
        members: Bodies::spelled(vec![g.into(), c.into()]),
    });
    let t3 = r.insert(Node::Subtract {
        from: g.into(),
        tool: Bodies::spelled(vec![c.into()]),
    });
    let t4 = r.insert(Node::Intersect {
        members: Bodies::spelled(vec![g.into()]),
    });
    takers_hold_the_witness("four verbs", &r.doc, &[t1, t2, t3, t4]);

    let (mut r, g, c) = base(0.01);
    let outer = r.insert(Node::Assemble {
        members: Bodies::spelled(vec![g.into(), c.into()]),
    });
    let t1 = r.insert(Node::Union {
        members: Bodies::spelled(vec![outer.into()]),
    });
    let t2 = r.insert(Node::Union {
        members: Bodies::spelled(vec![g.into()]),
    });
    takers_hold_the_witness("nested", &r.doc, &[t1, t2]);

    let (mut r, g, _) = base(0.01);
    let moved = r.in_world_by(g, fixture::turned_to([0.0, 0.2, 0.0], &[]));
    let t1 = r.insert(Node::Union {
        members: Bodies::spelled(vec![moved.into()]),
    });
    let t2 = r.insert(Node::Union {
        members: Bodies::spelled(vec![g.into()]),
    });
    takers_hold_the_witness("moved", &r.doc, &[t1, t2]);
}
