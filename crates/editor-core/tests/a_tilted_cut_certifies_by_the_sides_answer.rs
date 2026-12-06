//! **A body cut by a tilted wall certifies over its box on the side
//! reader's answer, not its route** (ERROR-DESIGN E6, the reader door).
//! A prism less a tool whose slanted wall pivots on one toleranced
//! variable: over a leaf, the side reader's first aimed ray can be
//! undecided where its witness's answered, and a later ray answers. The
//! record holds the side read, once, so the leaf certifies on the
//! witness's record; that is sound because the answering ray read only
//! signs definite over the leaf, which the member rebuilds below hold.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, certifying_vector, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;

/// The tilted cut at nominal `lift`, its lift toleranced `± half`.
fn tilted_cut(lift: f64, half: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("a-tilted-cut", Tol::witness());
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
    let (doc, _) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(stock)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
        },
    );
    doc
}

fn driven(half: f64) -> ParamBoxVerdict {
    let doc = tilted_cut(0.5, half);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves: 64,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the tilted cut drives at ±{half}: {e:?}"))
}

fn span(b: &ParamBox) -> (f64, f64) {
    b.varying()
        .map(|(_, lo, hi)| (lo, hi))
        .next()
        .expect("the lift varies")
}

/// **The tilted cut certifies whole at ±0.025 and ±0.05**, no leaf
/// refused (a parted leaf is refused at once), in 4 leaves (3 splits) and
/// 8 leaves (7 splits). A leaf whose first aim is undecided over its box
/// and whose second answers holds the side read and nothing of either
/// ray, so it never parts from its witness on the side reader's route;
/// it bisects where the answering ray read past an edge or a vertex in
/// band (the crossing walk's own escalation, recorded beside the answer).
#[test]
fn a_tilted_cut_certifies_whole_over_its_box() {
    for (half, splits) in [(0.025, 3), (0.05, 7)] {
        let v = driven(half);
        let r = v.receipt();
        assert!(
            v.refused().is_empty(),
            "±{half}: every leaf certifies, none parts or flips: {:?}",
            v.refused()
                .iter()
                .map(|l| (span(&l.box_), format!("{:?}", l.reason)))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            (r.certified, r.splits),
            (splits + 1, splits),
            "±{half}: the leaves the side read leaves"
        );
    }
}

/// **The members of every certified leaf build the witness's part**:
/// over every certified leaf of the tilted cut at ±0.05, `f64` member
/// builds at its corners and at interior points record what the witness
/// records. (The reader's own row for a side read on another aim than its
/// witness's is `topo`'s `a_side_read_on_another_aim_is_every_members_side`:
/// on this document every leaf whose answering ray read past an edge in
/// band bisects, so no certified leaf answers on another aim.)
#[test]
fn members_of_every_certified_leaf_build_the_witness_part() {
    let half = 0.05;
    let v = driven(half);
    let witness_key = v.witness_vector().key();
    assert!(!v.certified().is_empty(), "the box certifies");
    for leaf in v.certified() {
        let (lo, hi) = span(&leaf.box_);
        for f in [0.0, 1.0, 0.5, 0.123, 0.377, 0.61, 0.889] {
            let at = lo + f * (hi - lo);
            let member = tilted_cut(0.5 + at, half);
            let ev = crate::blocks::run(&member);
            assert_eq!(
                certifying_vector(&member, &ev).key(),
                witness_key,
                "a member at lift {at} of the leaf {:?} builds another part",
                span(&leaf.box_)
            );
        }
    }
}
