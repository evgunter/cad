//! **The tilted cut with a pocket parts, and is never a flip**: a unit
//! block less a slid prism under a tilted wall, then less a pocket from
//! below up to a roof, driven over the wall's lift through the public
//! door. With the nominal at lift -0.1 and a half-width of 0.2 at a
//! 64-leaf budget, the leaves whose records differ from the witness's
//! turn no decision: each is refused `Parted`, none is a `FlipCrossing`,
//! the box is not contained, and a parted leaf costs its one replay (with
//! the read door shut, the receipt is 64 leaves, 63 splits).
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
    Bodies, BodyRead, BooleanValue, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node,
    Operand, ProfileDoc, ProfileProgram, UnitSym, ValuePayload, VarName,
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

/// The body of the document's member at `offset` from the nominal, built
/// at `f64`: its faces, edges and vertices, counted, and its volume.
fn body_read(offset: f64) -> ([usize; 3], f64) {
    let doc = pruning_doc(-0.1 + offset, 0.2, Some(0.2));
    let ev = crate::blocks::run(&doc);
    let last = *ev.order.last().expect("the document has nodes");
    let Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) =
        ev.value(last).map(|v| &v.payload)
    else {
        panic!(
            "the member at {offset} is not one body: {:?}",
            ev.stand(last)
        );
    };
    let body = body.body();
    let cells = [
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    ];
    let done = topo::test_support::finished("a member", body.clone(), Tol::witness());
    let read = topo::test_support::pinned_volume("a member", &done, Tol::witness());
    (cells, read.volume)
}

/// The drive's leaves, by what they are called. With the read door
/// shut, 18 leaves certify, 31 part and 15 are refused for the budget,
/// at every ε row: since check 7 decides a subtract's volume over a box,
/// 3 leaves the budget took read on into the glue query and part there
/// (they go back when
/// `work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`
/// closes). Two that parted are the budget's since the part of an edge
/// read about a crossing is chosen by bisection: the leaf
/// `[-0.1875, -0.18125]` left nothing undecided and now leaves two
/// touches and a pose there, so its parents are split instead of parting
/// whole
/// (`work/scalar/a-crossings-record-turns-on-how-far-its-edge-runs.md`).
/// With it open (the shipped drive) the door decides margins
/// the interval reading left undecided and the glue query's boxes stand
/// on the points' ends over the box, so leaves certify through both
/// subtracts: 20 at the default ε, in 47 leaves, with 25 parted, and 10
/// at 1e-6, where the drive spends its 64 leaves and 26 part. Red, through
/// the count, where a moving value's ends are its own number's: none
/// certifies and at least 32 part.
///
/// Nine members of each certified leaf are built at `f64`, and each is the
/// witness's body: its faces, edges and vertices as many, its volume the
/// document's own `0.36 + t/2`. They are not held to the witness's record.
/// Past `t = 0.1` the first subtract's pair walk hands on fewer face pairs
/// than at the witness, and the leaf `[0, 0.2]` certifies across that, as
/// the shut door's leaf `[0.1, 0.10625]` does (the attempts row above).
///
/// In both no leaf is a flip and the box is not contained. Red, through
/// the door-shut pins, with the read door shut in the shipped drive.
#[test]
fn the_leaves_that_differ_are_parted_and_none_is_a_flip() {
    for door in [true, false] {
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
            let at_1e_6 = Tol::witness().eps().to_bits() == 1e-6f64.to_bits();
            let least = if at_1e_6 { 10 } else { 20 };
            assert!(
                verdict.certified().len() >= least && parted > 0,
                "door open: {} certified, {parted} parted: {}",
                verdict.certified().len(),
                verdict.serialize()
            );
            let witness = body_read(0.0);
            for leaf in verdict.certified() {
                let (_, lo, hi) = leaf.box_.varying().next().expect("the lift varies");
                for k in 0..=8 {
                    let at = lo + f64::from(k) / 8.0 * (hi - lo);
                    let (cells, volume) = body_read(at);
                    assert_eq!(
                        cells, witness.0,
                        "the member at offset {at} of the certified leaf [{lo}, {hi}]"
                    );
                    assert!(
                        (volume - (0.36 + at / 2.0)).abs() < 1e-12,
                        "the member at offset {at} of the certified leaf [{lo}, {hi}]: {volume}"
                    );
                }
            }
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
                (18, 31, 15),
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
