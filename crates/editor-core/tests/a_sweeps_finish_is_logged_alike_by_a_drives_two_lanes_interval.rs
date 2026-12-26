//! **A drive's two lanes log a sweep's finish alike**: every sweep door
//! finishes its own body, at `f64` and at the box scalars, and logs that
//! finish at its own node, so a box leaf's verdict vector is the
//! witness's: these rows certify in one leaf (PR 6371's first review,
//! M1 and M2).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::Recorder;
use crate::m10_3_driver_interval::{param, uniform, unit_square};

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DEFAULT_MAX_DEPTH, DriveConfig, drive};
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, CancelToken, ChecksConfig, ChecksError, ChecksReport, Dimension, DocEdit, EvalOptions,
    Evaluation, FreeVar, LoopProgram, Node, NodeError, NodeStanding, ProfileDoc, ProfileProgram,
    RecipeNodeId, UnitSym, VarName, run_checks,
};
use geom_core::{Interval, Sym, Tol};

/// The slab's depth parameter, uniform over `1 ± half`.
fn depth(r: &mut Recorder, half: f64) {
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("depth"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(uniform(half)),
        }),
    });
}

/// A prism over `lp`, extruded `depth`.
fn prism(r: &mut Recorder, lp: LoopProgram<editor_core::Formula>) -> RecipeNodeId {
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![lp.into()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: param("depth"),
        slide: editor_core::straight(),
    })
}

/// The leaf the drive certifies, at the shipped depth and 32 leaves:
/// the receipt's certified count.
fn certified(doc: &ProfileDoc) -> usize {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let v = drive(
        doc,
        &analyzed,
        &DriveConfig {
            max_depth: DEFAULT_MAX_DEPTH,
            max_leaves: 32,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the drive runs");
    assert!(v.receipt().holds(), "{:?}", v.receipt());
    assert!(
        v.refused().is_empty(),
        "nothing refuses: {:?}",
        v.refused().iter().map(|l| &l.reason).collect::<Vec<_>>()
    );
    v.receipt().certified
}

/// **The reviewer's probe**: a slab of depth `1 ± half` under a
/// one-member union. It certifies in one leaf at both half-widths; a lane
/// that logged tier 3 at another node than its witness would refuse
/// `FlipCrossing` (`topo::LoopTurnRead::Turn` and the battery's rows
/// diverging).
#[test]
fn a_slab_under_a_union_certifies_in_one_leaf() {
    for half in [1e-6, 1e-9] {
        let mut r = Recorder::new();
        depth(&mut r, half);
        let slab = prism(&mut r, unit_square());
        r.insert(Node::Union {
            members: Bodies::spelled(vec![slab.into()]),
        });
        assert_eq!(certified(&r.doc), 1, "half {half}");
    }
}

/// **A sweep read through a placement**: the slab, a copy of it slid
/// clear along x, and the union of the two, which places the copy in its
/// computing frame. The two lanes log the move alike.
#[test]
fn a_slab_placed_then_unioned_certifies_in_one_leaf() {
    for half in [1e-6, 1e-9] {
        let mut r = Recorder::new();
        depth(&mut r, half);
        let slab = prism(&mut r, unit_square());
        let copy = crate::m10_5_clearance_interval::translated(
            &mut r,
            slab,
            editor_core::Formula::literal(3.0, Dimension::Length).expect("a length"),
        );
        r.insert(Node::Union {
            members: Bodies::spelled(vec![slab.into(), copy.into()]),
        });
        assert_eq!(certified(&r.doc), 1, "half {half}");
    }
}

/// **Copies assembled, then taken**: the slab and two copies of it, set
/// apart, as one `⊔` under a union. The `⊔`'s census reads the slab's own
/// pairs once at `f64` and at every copy at the box scalars, off the log
/// at both (`docs/predicate-dimension-audit.md` F69), so the two lanes
/// log the take alike.
///
/// *Breaks if* the census reads an arrival's own pairs on the log.
#[test]
fn a_slab_and_its_copies_assembled_then_taken_certify_in_one_leaf() {
    let half = 1e-6;
    let mut r = Recorder::new();
    depth(&mut r, half);
    let slab = prism(&mut r, unit_square());
    let mut members = vec![slab.into()];
    for x in [3.0, 6.0] {
        let by = editor_core::Formula::literal(x, Dimension::Length).expect("a length");
        members.push(crate::m10_5_clearance_interval::translated(&mut r, slab, by).into());
    }
    let row = r.insert(Node::Assemble {
        members: Bodies::spelled(members),
    });
    r.insert(Node::Union {
        members: Bodies::spelled(vec![row.into()]),
    });
    assert_eq!(certified(&r.doc), 1, "half {half}");
}

/// **A boxed loft finishes at its door**: at `Sym<Interval>` a loft over
/// NURBS walls runs tier 3 where it is built. Its wall rims read their
/// chart ends as their mints placed them, so check 7's rectangle
/// certificate takes every wall, and the connectedness walk counts both
/// its placements' components without a finding.
#[test]
fn a_boxed_loft_finishes_at_its_door_and_its_placements_are_counted() {
    // ±1 cm on the half-metre section, as `eval10`'s row widens the
    // same loft (ε/256 at plain `Interval`; holds to about 7 cm here).
    boxed_placements(0.01, |loft, report| {
        assert!(loft.is_none(), "the loft builds: {loft:?}");
        let report = report.expect("the walk runs");
        assert!(
            report.findings.is_empty(),
            "each copy is counted: {:?}",
            report.findings
        );
    });
}

/// **A body too wide to finish refuses at its door, and is never
/// counted** (F6): over a box too wide for the loft's walls to certify,
/// the loft's own node refuses, and the connectedness check refuses the
/// run for want of the copies' bodies, naming the loft, as it does at
/// `f64` (`node_standing`).
///
/// *Breaks if* a body tier 3 cannot certify leaves its door, or a copy
/// with no body is passed over.
#[test]
fn a_body_too_wide_to_finish_refuses_at_its_door() {
    // The width at which the refusal is reached soonest: the search of a
    // wider box's walls runs for minutes before it gives up.
    boxed_placements(0.1, |loft, report| {
        let loft = loft.expect("the loft's finish refuses it");
        assert!(
            format!("{:?}", loft.kind).contains("NotFinished"),
            "the finish is what refuses: {loft:?}"
        );
        assert!(
            matches!(
                report,
                Err(ChecksError::Placement(NodeStanding::Poisoned { through, .. }))
                    if through == loft.node
            ),
            "a copy with no body is no count: {report:?}"
        );
    });
}

/// Two copies of the half-metre loft over a box ±`w` wide: the loft
/// node's error, and what the connectedness walk says of the copies.
fn boxed_placements(
    w: f64,
    read: impl FnOnce(Option<&NodeError>, Result<ChecksReport, ChecksError>),
) {
    use editor_core::analysis::BoxAxis;
    let (doc, loft) = crate::eval10_section_reads_the_nominal::square_loft_doc(0.5);
    let (doc, _) = crate::fixture::place(doc, loft);
    let (doc, _) = crate::fixture::place(doc, loft);
    let mut axes = std::collections::BTreeMap::new();
    axes.insert(
        crate::eval10_section_reads_the_nominal::var(&doc),
        BoxAxis::Varying { lo: -w, hi: w },
    );
    let opts = EvalOptions {
        param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))),
        ..EvalOptions::default()
    };
    crate::fixture::in_session(|| {
        let ev: Evaluation<Sym<Interval>> =
            evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
        // The residents that read the gathered product refuse the run as a
        // whole when its aggregate does not finish (`ProductInvalid`): off
        // here, so the row reads the connectedness walk alone.
        let cfg = ChecksConfig {
            at_rest: editor_core::Severity::Off,
            unproven_coincidence: editor_core::Advisory::Off,
            unused: editor_core::Advisory::Off,
            ..ChecksConfig::default()
        };
        let report = run_checks(
            &doc,
            &ev,
            &cfg,
            &editor_core::Stop::default(),
            Tol::witness(),
        );
        read(ev.node_error(loft), report);
    });
}

/// **The reviewer's probe, asserting** (PR 6371 review r1, M1): a slab of
/// depth `1 ± half` alone and under a one-member union. Main (merge base
/// `8ae2b9bf`) certifies every case in one leaf; `6b946403` refused the
/// union cases `FlipCrossing`.
///
/// The probe's third case, the slab unioned with a fixed cube, is not a
/// row here. Unioning the two now asks the cube to join the slab's space,
/// and with that join main refuses it too: `FlipCrossing` at the union, on
/// `topo::SolidPointRead::Beside`, 0 certified, measured at `origin/main`.
/// That is a genuine verdict flip, the same on both trees, not the two
/// lanes' logs.
#[test]
fn review_probe_6371_union_after_a_box_extrude() {
    use editor_core::Operand;
    let square = |x0: f64, s: f64| {
        LoopProgram::polygon([(x0, 0.0), (x0 + s, 0.0), (x0 + s, s), (x0, s)]).expect("a square")
    };
    for (members, half) in [(0usize, 1e-6), (1, 1e-6), (0, 1e-9), (1, 1e-9)] {
        let mut r = Recorder::new();
        depth(&mut r, half);
        let slab = prism(&mut r, square(0.0, 1.0));
        if members > 0 {
            let ms = vec![Operand::output(slab, 0).into()];
            r.insert(Node::Union {
                members: Bodies::spelled(ms),
            });
        }
        assert_eq!(certified(&r.doc), 1, "members {members}, half {half}");
    }
}

/// **A union of a placed block and a placed boxed loft evaluates** at
/// `Sym<Interval>`: both members finish at their doors, the loft's walls
/// reading their rims' chart ends as their mints placed them.
#[test]
fn a_union_of_a_block_and_a_boxed_loft_evaluates() {
    use editor_core::analysis::BoxAxis;
    let (doc, loft) = crate::eval10_section_reads_the_nominal::square_loft_doc(0.5);
    let (doc, block) = crate::fixture::on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![crate::fixture::square(0.5, 0.5, 0.5)],
    );
    let (doc, block) = crate::fixture::insert(
        doc,
        Node::Extrude {
            profile: block.into(),
            distance: crate::fixture::len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, block_copy) = editor_core::test_support::in_world(
        doc,
        block,
        &editor_core::test_support::shift([3.0, 0.0, 0.0]),
        Tol::witness(),
    );
    let (doc, loft_copy) = crate::fixture::place(doc, loft);
    let (doc, union) = crate::fixture::union_over(doc, &[block_copy, loft_copy]);
    // ±1 cm on the half-metre section, as `eval10`'s row widens the
    // same loft (ε/256 at plain `Interval`; holds to about 7 cm here).
    let w = 0.01;
    let mut axes = std::collections::BTreeMap::new();
    axes.insert(
        crate::eval10_section_reads_the_nominal::var(&doc),
        BoxAxis::Varying { lo: -w, hi: w },
    );
    let opts = EvalOptions {
        param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))),
        ..EvalOptions::default()
    };
    let ev = crate::fixture::run_over(&doc, &opts);
    assert!(
        ev.node_error(block_copy).is_none(),
        "the block's copy builds"
    );
    assert!(ev.node_error(loft_copy).is_none(), "the loft's copy builds");
    assert!(
        ev.node_error(union).is_none(),
        "the union evaluates: {:?}",
        ev.node_error(union)
    );
}
