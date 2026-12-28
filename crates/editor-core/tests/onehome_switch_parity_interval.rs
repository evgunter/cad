//! **The box-scalar switch keeps the drive's two lanes logging alike**
//! (`topo::AtRestPolicy::leaf`, `docs/predicate-dimension-audit.md`
//! F34; PR 6371's first review, M1 and M2).
//!
//! At the box scalars a sweep door's leaf is tier 2 alone, and the
//! consumer that takes a finished body runs tier 3 there, logged. At
//! `f64` the leaf is finished where it is built, its finish's decisions
//! held off that node's log and relogged by the taker. So both lanes
//! log tier 3 at the taker, once, and a box leaf's verdict vector is the
//! witness's: these rows certify in one leaf.
//!
//! The connectedness check takes each placement's body the same way,
//! and a body that does not finish at a box scalar is that output's
//! finding (`CheckEvidence::NotAtRest`); the walk goes on.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::Recorder;
use crate::m10_3_driver_interval::{param, uniform, unit_square};

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DEFAULT_MAX_DEPTH, DriveConfig, drive};
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, CancelToken, CheckEvidence, ChecksConfig, Dimension, DocEdit, EvalOptions, Evaluation,
    FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, VarName,
    run_checks,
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
/// one-member union, so its leaf feeds a taker. It certifies in one
/// leaf at both half-widths; a lane that logged tier 3 at the taker on
/// one side only would refuse `FlipCrossing` (`topo::LoopTurnRead::Turn`
/// and the battery's rows diverging).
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

/// **A sweep read through a placement, then taken**: the slab, a copy
/// of it slid clear along x, and the union of the two. The union reads
/// the copy through the placement's map (`Framed::read_in`, ending in
/// the scalar's leaf) and takes both; the two lanes log the take alike.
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

/// **A boxed loft's placements finish at the connectedness walk's take.**
/// At `Sym<Interval>` a loft over NURBS walls is a tier-2 leaf, and the walk's
/// take runs tier 3 on it. Its wall rims read their chart ends as
/// their mints placed them, so check 7's rectangle certificate takes every
/// wall and neither placement is a `NotAtRest` finding.
#[test]
fn a_boxed_lofts_placements_finish_at_the_walks_take() {
    // ±1 cm on the half-metre section, as `eval10`'s row widens the
    // same loft (ε/256 at plain `Interval`; holds to about 7 cm here).
    boxed_placements(0.01, true);
}

/// **A body whose pieces cannot be counted is a finding, never a silent
/// skip** (F6): over a box too wide for the loft's walls to certify, the
/// take refuses each copy, and the connectedness check says so of each.
///
/// *Breaks if* a body that does not finish is counted, or passed over.
#[test]
fn a_body_too_wide_to_finish_is_a_finding_and_not_a_count() {
    // The width at which the refusal is reached soonest: the search of a
    // wider box's walls runs for minutes before it gives up.
    boxed_placements(0.1, false);
}

/// Two copies of the half-metre loft over a box ±`w` wide: whether the
/// connectedness walk's take finishes them.
fn boxed_placements(w: f64, finishes: bool) {
    use editor_core::analysis::BoxAxis;
    let (doc, loft) = crate::eval10_section_reads_the_nominal::twisted_loft_doc(0.5);
    let (doc, first) = crate::fixture::place(doc, loft);
    let (doc, second) = crate::fixture::place(doc, loft);
    let mut axes = std::collections::BTreeMap::new();
    axes.insert(
        crate::eval10_section_reads_the_nominal::var(&doc),
        BoxAxis::Varying { lo: -w, hi: w },
    );
    let opts = EvalOptions {
        param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))),
        ..EvalOptions::default()
    };
    crate::fixture::in_session(|| placements_body(&doc, loft, [first, second], (&opts, finishes)));
}

fn placements_body(
    doc: &editor_core::ProfileDoc,
    loft: editor_core::RecipeNodeId,
    placements: [editor_core::RecipeNodeId; 2],
    (opts, finishes): (&EvalOptions, bool),
) {
    let ev: Evaluation<Sym<Interval>> =
        evaluate(doc, None, &CancelToken::new(), opts, Tol::witness());
    assert!(
        ev.node_error(loft).is_none(),
        "the loft's leaf builds: {:?}",
        ev.node_error(loft)
    );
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
        doc,
        &ev,
        &cfg,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the walk runs");
    let read = placements.map(|placement| doc.output(placement, 0).expect("a copy"));
    let findings: Vec<_> = (report.findings.iter())
        .map(|f| (&f.subject, &f.evidence))
        .collect();
    if finishes {
        assert!(findings.is_empty(), "each copy is counted: {findings:?}");
        return;
    }
    assert_eq!(findings.len(), 2, "{findings:?}");
    for (read, (subject, evidence)) in read.iter().zip(findings) {
        assert!(
            matches!(subject, editor_core::FindingSubject::Output { read: at, member }
                if at == read && member.is_empty()),
            "{subject:?}"
        );
        assert!(
            matches!(evidence, CheckEvidence::NotAtRest { .. }),
            "{evidence:?}"
        );
    }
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
/// `Sym<Interval>`: the union takes each member, and both finish, the loft's
/// walls reading their rims' chart ends as their mints placed them.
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
