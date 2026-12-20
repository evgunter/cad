//! **A tilted cut whose side is read on a later aim certifies whole**
//! (ERROR-DESIGN E6, the reader door). A prism less a tool whose slanted
//! wall pivots on one toleranced variable, driven over its box. At
//! ±0.025 and ±0.05 every side read answers on its first aim, so those
//! widths pin the drive's leaves and nothing of the door's route. At
//! ±0.2 a few side reads answer on a later aim, past an earlier ray the
//! box left undecided: the record holds the side read once and nothing
//! of the abandoned ray, so those leaves certify on the witness's
//! record. Where an abandoned ray's steps reach the record, the leaves
//! part from the witness or bisect further.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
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
/// 8 leaves (7 splits). Every side read at these widths answers on its
/// first aim, so this row pins the drive and not the door's route (the
/// next row reads that); it is red where an answering attempt's
/// escalations are dropped (the door's mutant M6: fewer splits), since a
/// leaf whose answering ray read past an edge in band bisects.
#[test]
fn a_tilted_cut_certifies_whole_at_narrow_widths() {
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

/// **At ±0.2 the tilted cut certifies whole though some side reads answer
/// on a later aim**: no leaf is refused, and at least one side read in
/// the drive answered on an aim after its first (the door watch), so the
/// row cannot go vacuous, in 58 leaves (57 splits; 3 of 537 side reads on
/// a later aim). Red where an abandoned attempt leaves the leaf's record
/// something its witness's does not: its escalations, which the leaf
/// bisects on, or its verdicts, which part the leaf from its witness
/// (the door's mutant M5: leaves refused `Parted`). The leaves were 25
/// (24 splits) until main's crossing walk (merged 2026-12-19) began to
/// keep a lone `side_at_infinity_edge` beside 27 first-aim answers:
/// measured, every escalation kept is beside an answer, and the count
/// is the same with main's own side reader in the door's place. The
/// mutants were measured on the old pin (M1: 58 leaves; M5: two
/// leaves parted) and not since.
#[test]
fn a_tilted_cut_read_on_a_later_aim_certifies_whole() {
    let half = 0.2;
    let watch = geom_core::k_stats::door_watch::watch();
    let v = driven(half);
    let answers = watch.finish();
    let side: Vec<usize> = answers
        .iter()
        .filter(|a| a.name == "side_read")
        .map(|a| a.at)
        .collect();
    let later = side.iter().filter(|&&at| at > 0).count();
    assert!(
        later > 0,
        "±{half}: some side read answers on a later aim ({} reads, all on the first)",
        side.len()
    );
    assert!(
        v.refused().is_empty(),
        "±{half}: every leaf certifies, none parts or flips ({later} of {} side reads on a later \
         aim): {:?}",
        side.len(),
        v.refused()
            .iter()
            .map(|l| (span(&l.box_), format!("{:?}", l.reason)))
            .collect::<Vec<_>>()
    );
    let r = v.receipt();
    assert_eq!(
        (r.certified, r.splits),
        (58, 57),
        "±{half}: the leaves the side read leaves ({later} of {} side reads on a later aim)",
        side.len()
    );
}
