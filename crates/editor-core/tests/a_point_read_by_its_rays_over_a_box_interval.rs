//! **A union whose points are placed by rays, driven over a box**
//! (ERROR-DESIGN E6; `topo::ray_walk::walk`): a point's rays leave one
//! row, its side, so a box over which its rays end differently
//! certifies, and a box over which the side itself turns does not.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::Recorder;
use crate::m10_3_driver_interval::param;
use crate::m10_5_clearance_interval::{extruded, slid_by};
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, RefusalReason, drive};
use editor_core::{
    Bodies, Dimension, Distribution, DocEdit, FreeVar, Node, ProfileDoc, UnitSym, VarName, VarRef,
    apply,
};
use geom_core::Tol;

fn driven(doc: &ProfileDoc, max_leaves: usize) -> ParamBoxVerdict {
    drive(
        doc,
        &analyzed_box(doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs")
}

/// **The fused fins certify whole with every size moving at once.**
/// Over `± ε/16` the census places one fin's corner against another's
/// face, and the face's loop is read on the second scheduled ray at the
/// nominal and on the third over the box, whose second ray's tilt out of
/// the loop's plane is undecided. One side, so one record.
///
/// Red with the walk a ladder: `FlipCrossing` on `topo::LoopRead::PolygonArm`.
#[test]
fn a_box_whose_rays_end_differently_certifies_in_one_leaf() {
    let half = Tol::witness().eps() / 16.0;
    let mut doc = crate::corpus::heatsink_union::document().doc;
    let vars: Vec<_> = doc
        .free_vars()
        .filter(|(_, free)| matches!(free, FreeVar::Continuous { .. }))
        .map(|(id, _)| id)
        .collect();
    assert!(vars.len() > 1, "several sizes move");
    for var in vars {
        let edit = DocEdit::SetVarDistribution {
            var: VarRef::Id(var),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        };
        doc = apply(&doc, &edit, Tol::witness())
            .expect("a band applies")
            .doc;
    }
    let verdict = driven(&doc, 4);
    let receipt = verdict.receipt();
    assert_eq!(
        (receipt.certified, receipt.refused),
        (1, 0),
        "{:?}",
        verdict
            .refused()
            .iter()
            .map(|leaf| &leaf.reason)
            .collect::<Vec<_>>()
    );
}

/// **A box over which a point's side truly turns certifies only the
/// witness's side.** A cube `0.2` across slides through a unit block: at
/// the nominal it stands inside, and the union
/// keeps nothing of it; past the block's walls it stands outside, a second solid. Every
/// certified leaf holds the cube strictly inside, and a leaf that holds
/// it clear outside is refused for a decision that turned. (That
/// the side's own row turns is `topo`'s
/// `a_scheduled_ray_set_aside_leaves_nothing_on_the_record`'s: the drive
/// names the first turn, which here is an earlier decision's.)
#[test]
fn a_box_over_which_a_side_turns_certifies_only_the_witnesss_side() {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("at"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: 0.0, hi: 1.6 }),
        }),
    });
    let block = extruded(&mut r, &crate::fixture::square(0.0, 0.5, 0.5), 1.0);
    let cube = extruded(&mut r, &crate::fixture::square(0.0, 0.5, 0.1), 0.2);
    // Off the block's foot, so the two share no plane.
    let raised = slid_by(
        &mut r,
        block,
        cube,
        [
            param("at"),
            editor_core::Formula::zero(Dimension::Length),
            crate::fixture::len(0.4),
        ],
    );
    r.insert(Node::Union {
        members: Bodies::spelled(vec![block.into(), raised.into()]),
    });
    let verdict = driven(&r.doc, 24);
    let at = |leaf: &ParamBox| {
        let axis = leaf.axes().values().next();
        axis.expect("the one variable varies").span()
    };
    assert!(
        !verdict.certified().is_empty(),
        "the cube certifies inside the block"
    );
    for leaf in verdict.certified() {
        let (lo, hi) = at(&leaf.box_);
        assert!(
            -0.4 < lo && hi < 0.4,
            "a certified leaf holds the cube inside: [{lo}, {hi}]"
        );
    }
    let turned = verdict
        .refused()
        .iter()
        .filter(|leaf| at(&leaf.box_).0 > 0.6)
        .filter(|leaf| matches!(leaf.reason, RefusalReason::FlipCrossing { .. }))
        .count();
    assert!(
        turned > 0,
        "a leaf holding the cube outside turns a decision: {:?}",
        verdict
            .refused()
            .iter()
            .map(|leaf| (at(&leaf.box_), leaf.reason.class().name()))
            .collect::<Vec<_>>()
    );
}
