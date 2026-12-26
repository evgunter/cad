//! **A leaf that cannot show whether two neighbours are one face does not
//! certify** (ERROR-DESIGN E6; DESIGN `[topology.conventions]`): the merge
//! that ends an operation leaves two faces it does not decide, and the leaf
//! it did so over is bisected or refused, never taken for one that agrees
//! with the witness. `topo`'s `neighbour_runs_rows` holds that the merge's
//! own reading is on the record the driver reads.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, RefusalReason, drive};
use editor_core::{
    Bodies, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram,
    UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

use crate::fixture::{Recorder, insert, len, slid};
use crate::m10_3_driver_interval::{param, uniform};

/// Two bars side by side, `w` wide, united: the first is square, and the
/// second's top falls away from their common edge by `drop` across its
/// width, `at ± half`, all in ε. They are long enough that no wedge between
/// the two tops is in question at their edge.
fn bars(w: f64, at: f64, half: f64) -> ProfileDoc {
    let eps = Tol::witness().eps();
    let (w, long) = (w * eps, 400.0 * w * eps);
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("drop"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: at * eps,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(uniform(half * eps)),
        }),
    });
    let mut bar = |corners: [[Formula; 2]; 4]| {
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr(corners.to_vec())],
            ids: Vec::new(),
            on: None,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(long),
        })
    };
    let square = bar([
        [len(-w), len(-w)],
        [len(0.0), len(-w)],
        [len(0.0), len(0.0)],
        [len(-w), len(0.0)],
    ]);
    let low = Formula::neg(param("drop")).unwrap();
    let falling = bar([
        [len(0.0), len(-w)],
        [len(w), len(-w)],
        [len(w), low],
        [len(0.0), len(0.0)],
    ]);
    let (doc, falling) = slid(r.doc, square, falling, [0.0; 3]);
    let members = Bodies::spelled(vec![square.into(), falling.into()]);
    insert(doc, Node::Union { members }).0
}

/// The union of [`bars`] over `0.7ε ± 0.6ε`. At the witness the two tops
/// are one plane and merge. Where the drop is under ε every leaf shows
/// that, and the leaves certify up to it; past ε none does, and the leaf is
/// refused on a reading of the two tops. The union reads the two planes
/// before its merge does, so the refusal named here is the union's.
#[test]
fn a_leaf_that_cannot_show_two_neighbours_one_does_not_certify() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let doc = bars(1e4, 0.7, 0.6);
    let config = DriveConfig {
        max_leaves: 8,
        ..DriveConfig::default()
    };
    let boxes = analyzed_box(&doc, &AnalysisPolicy::default());
    let verdict = drive(&doc, &boxes, &config, &editor_core::Stop::default(), tol).unwrap();
    let ends = |leaf: &ParamBox| match leaf.axes().iter().next() {
        Some((_, &BoxAxis::Varying { lo, hi })) => (0.7 + lo / eps, 0.7 + hi / eps),
        other => panic!("one axis varies: {other:?}"),
    };
    let certified: Vec<_> = verdict.certified().iter().map(|c| ends(&c.box_)).collect();
    assert!(
        certified.iter().any(|&(lo, _)| lo < 0.11) && certified.iter().all(|&(_, hi)| hi <= 1.0),
        "{certified:?}"
    );
    let mut past = 0;
    for leaf in verdict.refused() {
        let (lo, hi) = ends(&leaf.box_);
        match &leaf.reason {
            RefusalReason::SliverTerminal { predicate } => {
                assert!(
                    hi > 1.0 && predicate.name().starts_with("topo::CarrierPairRead"),
                    "{lo} to {hi}: {predicate:?}"
                );
                past += 1;
            }
            RefusalReason::Budget { .. } => {}
            other => panic!("{lo} to {hi}: {other:?}"),
        }
    }
    assert!(past > 0, "no leaf stands past ε");
}
