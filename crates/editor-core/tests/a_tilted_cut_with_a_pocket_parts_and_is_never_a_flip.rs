//! **The tilted cut with a pocket parts, and is never a flip**: a unit
//! block less a slid prism under a tilted wall, then less a pocket from
//! below up to a roof, driven over the wall's lift through the public
//! door. With the nominal at lift -0.1 and a half-width of 0.2 at a
//! 64-leaf budget, the leaves whose records differ from the witness's
//! turn no decision: each is refused `Parted`, none is a `FlipCrossing`,
//! the box is not contained, and a parted leaf costs its one replay (the
//! receipt: 64 leaves, 63 splits).
//!
//! What parts, read at the parted steps: at both subtracts, the
//! Boolean's face-pair query for glue (`bool_glue_pairs`) hands on other
//! candidates over a leaf's box than at the witness's point. It is a
//! reader that tries readings in turn outside the reader door
//! (`work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`,
//! a known cause on `a-parted-leaf-panics-once-its-known-causes-are-closed`).
//! When it records its answer alone these leaves should certify, and
//! this row goes red: the lane that lands that re-cuts it to say so. The
//! two leaves that parted on a point-in-solid ray's steps certify, a
//! point's rays leaving its side alone (`topo::ray_walk::walk`).
//!
//! On the merge base the same 32 leaves were `flip_crossing unnamed`,
//! with the same receipt, and the verdict said `containment true`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, RefusalReason, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;

/// The cut, and the pocket under it where `roof` is given.
fn pruning_doc(lift: f64, half: f64, roof: Option<f64>) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("boxfinish-m20-pruning", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("lift"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: lift,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let lift = || Formula::named(VarName::from_static("lift"), Dimension::Length);
    let (doc, p) = insert(
        doc,
        Node::Profile(crate::fixture::desc(vec![vec![
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
        ]])),
    );
    let (doc, stock) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
        },
    );
    let (doc, q) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr([
                [len(-1.0), lift()],
                [len(2.0), len(0.9)],
                [len(2.0), len(3.0)],
                [len(-1.0), len(3.0)],
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, tool) = insert(
        doc,
        Node::Extrude {
            profile: q.into(),
            distance: len(3.0),
        },
    );
    let (doc, placed) = slid(doc, stock, tool, [0.0, 0.0, -1.0]);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(stock)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
        },
    );
    let Some(roof) = roof else {
        return doc;
    };
    let (doc, r) = insert(
        doc,
        Node::Profile(crate::fixture::desc(vec![vec![
            (0.4, -1.0),
            (0.6, -1.0),
            (0.6, roof),
            (0.4, roof),
        ]])),
    );
    let (doc, pocket) = insert(
        doc,
        Node::Extrude {
            profile: r.into(),
            distance: len(3.0),
        },
    );
    let (doc, pocket_at) = slid(doc, cut, pocket, [0.0, 0.0, -1.0]);
    let (doc, _) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(cut)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(pocket_at))]),
        },
    );
    doc
}

/// The drive's leaves, by what they are called. With the read door
/// shut, 18 leaves certify, 33 part and 13 are refused for the budget,
/// at every ε row: since check 7 decides a subtract's volume over a box,
/// 3 leaves the budget took read on into the glue query and part there
/// (they go back when
/// `work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`
/// closes). With it open (the shipped drive) the door decides
/// margins the interval reading left undecided, so the leaves that
/// certified read on into both subtracts' glue query and part there as
/// the others do: none certifies, and a depth or leaf budget or a terminal
/// sliver takes the rest. In both no leaf is a flip and the box is not
/// contained. Red, through the door-shut pins, with the read door shut
/// in the shipped drive.
#[test]
fn the_leaves_that_differ_are_parted_and_none_is_a_flip() {
    for door in [false, true] {
        let doc = pruning_doc(-0.1, 0.2, Some(0.2));
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let mut config = DriveConfig {
            max_leaves: 64,
            ..DriveConfig::default()
        };
        config.symbolic.rules.read_door = door;
        let verdict = drive(
            &doc,
            &analyzed,
            &config,
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the witness builds");
        let receipt = verdict.receipt();
        let count = |pick: fn(&RefusalReason) -> bool| {
            verdict.refused().iter().filter(|l| pick(&l.reason)).count()
        };
        assert_eq!(
            count(|r| matches!(r, RefusalReason::FlipCrossing { .. })),
            0,
            "door {door}: no leaf of this drive answers a decision the other way: {}",
            verdict.serialize()
        );
        assert_eq!(
            receipt.splits + 1,
            receipt.certified + receipt.refused,
            "door {door}: a parted leaf costs one replay and no split"
        );
        let parted = count(|r| matches!(r, RefusalReason::Parted { .. }));
        if door {
            assert!(
                verdict.certified().is_empty() && parted >= 32,
                "door open: the certified leaves part at the glue query, {parted} parted: {}",
                verdict.serialize()
            );
        } else {
            assert_eq!(
                (receipt.certified, receipt.refused, receipt.splits),
                (18, 46, 63),
                "door shut: the leaves and their splits"
            );
            assert_eq!(
                (
                    verdict.certified().len(),
                    parted,
                    count(|r| matches!(r, RefusalReason::Budget { .. })),
                ),
                (18, 33, 13),
                "door shut: certified, parted and budget leaves: {}",
                verdict.serialize()
            );
        }
        assert!(
            verdict.serialize().contains("containment false"),
            "door {door}: a parted leaf on the boundary is no proof of containment"
        );
    }
}

/// **NEVER-MERGE** (PR 9850's delta review): every member sampled in a
/// certified leaf of the door-shut drive turns no decision against the
/// witness, and is the witness's body by its counts and its closed-form
/// volume.
#[test]
fn review_members_of_every_certified_leaf_are_the_witnesss_body() {
    use editor_core::Evaluation;
    use editor_core::analysis::ParamBox;
    use editor_core::resolve::compare_at;
    let tol = Tol::witness();
    let doc = pruning_doc(-0.1, 0.2, Some(0.2));
    let mut config = DriveConfig {
        max_leaves: 64,
        ..DriveConfig::default()
    };
    config.symbolic.rules.read_door = false;
    let verdict = drive(
        &doc,
        &analyzed_box(&doc, &AnalysisPolicy::default()),
        &config,
        &editor_core::Stop::default(),
        tol,
    )
    .expect("the witness builds");
    let at = |b: &ParamBox| b.axes().values().next().expect("one variable").span();
    let witness: Evaluation<f64> = crate::corpus::eval(&doc);
    let last = *doc.ids().last().expect("the pocketed cut");
    let read = |ev: &Evaluation<f64>| {
        let body = crate::corpus::body_of(ev, last);
        let counts = (
            body.solids().count(),
            body.shells().count(),
            body.faces().count(),
            body.edges().count(),
            body.vertices().count(),
        );
        let finished =
            topo::test_support::finished("member", topo::Body::clone(&body), Tol::witness());
        (
            counts,
            topo::test_support::pinned_volume("member", &finished, tol).volume,
        )
    };
    let (counts, _) = read(&witness);
    for leaf in verdict.refused() {
        println!(
            "RV refused {:?} {}",
            at(&leaf.box_),
            leaf.reason.class().name()
        );
    }
    for leaf in verdict.certified() {
        let (lo, hi) = at(&leaf.box_);
        let (mut alike, mut parted) = (0, 0);
        let mut at_query = std::collections::BTreeSet::new();
        for k in 0..=6 {
            let lift = lo + (hi - lo) * f64::from(k) / 6.0;
            let member = pruning_doc(lift, 0.2, Some(0.2));
            let ev: Evaluation<f64> = crate::corpus::eval(&member);
            for &id in doc.ids().iter() {
                let c = compare_at(&witness, &ev, id);
                assert_eq!(
                    c.standings.0, c.standings.1,
                    "{lift}: a node stands otherwise"
                );
                let Some(r) = c.records else { continue };
                // `RV_COUNT` lists the turns in place of stopping, to read
                // the drive under another walk.
                if r.turned() && std::env::var_os("RV_COUNT").is_some() {
                    at_query.insert(format!("TURNED {:?}", r.branch));
                    continue;
                }
                assert!(!r.turned(), "{lift}: a decision turned: {r:?}");
                if let Some(at) = r.parted() {
                    parted += 1;
                    at_query.insert(format!("{at:?}"));
                } else {
                    alike += 1;
                }
            }
            let (got, volume) = read(&ev);
            assert_eq!(got, counts, "{lift}: another body");
            let want = 0.45 + lift / 2.0 - 0.04;
            assert!(
                (volume - want).abs() < 1e-12,
                "{lift}: {volume} against {want}"
            );
        }
        println!("RV certified [{lo}, {hi}] nodes alike {alike} parted {parted} {at_query:?}");
    }
}
