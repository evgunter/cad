//! **A union whose points stand on an edge's carrier, driven over a
//! box** (ERROR-DESIGN E6; `geom_brep::curve_pair::Span::read`): a
//! point's place on a span is recorded once, so a box over which its
//! carrier's gap is undecided certifies where the point stays past the
//! edge's end, and a box over which the point truly crosses that end does
//! not.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::Recorder;
use crate::m10_3_driver_interval::param;
use crate::m10_5_clearance_interval::{extruded, slid_by};
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, RefusalReason, drive};
use editor_core::{
    Bodies, Dimension, Distribution, DocEdit, Formula, FreeVar, Node, UnitSym, VarName,
};
use geom_core::Tol;

/// Two unit blocks side by side, their fronts, feet and tops flush, so
/// each one's corners stand on the carriers of the other's edges. The
/// second stands `at` along; the two share a wall at `at = 1`.
fn driven(at: f64, (lo, hi): (f64, f64), max_leaves: usize) -> ParamBoxVerdict {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("at"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: at,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo, hi }),
        }),
    });
    let first = extruded(&mut r, &crate::fixture::square(0.0, 0.5, 0.5), 1.0);
    let second = extruded(&mut r, &crate::fixture::square(0.0, 0.5, 0.5), 1.0);
    let zero = || Formula::zero(Dimension::Length);
    let moved = slid_by(&mut r, first, second, [param("at"), zero(), zero()]);
    r.insert(Node::Union {
        members: Bodies::spelled(vec![first.into(), moved.into()]),
    });
    drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs")
}

/// **A corner that truly crosses an edge's end is no certificate.** At
/// the nominal the blocks stand clear of each other, each corner past the
/// other's edges on their carriers. Every certified leaf holds them
/// clear; a leaf that holds the corner a tenth or more along the other's
/// edge is refused as one that differs from its witness. (Nearer the end
/// a leaf can stop undecided on the budget.) (The first difference the drive
/// names is the glue's pruning query, which hands on a face pair more
/// once the blocks meet. That the point's own place turns is
/// `geom_brep`'s `a_point_that_crosses_a_spans_end_turns_its_record`.)
#[test]
fn a_box_over_which_a_corner_crosses_an_edges_end_certifies_only_its_witness() {
    let verdict = driven(1.3, (-0.6, 0.2), 8);
    let at = |leaf: &ParamBox| {
        let axis = leaf.axes().values().next();
        axis.expect("the one variable varies").span()
    };
    assert!(
        !verdict.certified().is_empty(),
        "the blocks certify clear of each other"
    );
    for leaf in verdict.certified() {
        let (lo, _) = at(&leaf.box_);
        assert!(lo > -0.3, "a certified leaf holds the blocks clear: {lo}");
    }
    let past: Vec<_> = verdict
        .refused()
        .iter()
        .filter(|leaf| at(&leaf.box_).1 < -0.39)
        .map(|leaf| &leaf.reason)
        .collect();
    assert!(!past.is_empty(), "a leaf holds the corner on the edge");
    for reason in past {
        assert!(
            matches!(
                reason,
                RefusalReason::FlipCrossing { .. } | RefusalReason::Parted { .. }
            ),
            "a leaf holding the corner on the edge differs from its witness: {reason:?}"
        );
    }
}
