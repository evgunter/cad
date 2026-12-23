//! **A tilted cut whose side is read on a later aim certifies whole**
//! (ERROR-DESIGN E6, the reader door). A prism less a tool whose slanted
//! wall pivots on one toleranced variable, driven over its box. With the
//! read door open (the shipped drive) every side read answers on its
//! first aim, at every width and lift measured, and the box certifies in
//! fewer leaves: those rows pin the leaves, each certified leaf's members
//! checked against the witness. With the read door shut
//! (`SymRules::read_door` off), at ±0.2 a few side reads answer on a
//! later aim, past an earlier ray the box left undecided: the record
//! holds the side read once and nothing of the abandoned ray, so those
//! leaves certify on the witness's record. Where an abandoned ray's
//! steps reach the record, the leaves part from the witness or bisect
//! further.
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

/// The tilted cut at lift `0.5 ± half`, driven with the read door
/// open (`door`, the shipped drive) or shut.
fn driven(half: f64, door: bool) -> ParamBoxVerdict {
    let doc = tilted_cut(0.5, half);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let mut config = DriveConfig {
        max_leaves: 64,
        ..DriveConfig::default()
    };
    config.symbolic.rules.read_door = door;
    drive(
        &doc,
        &analyzed,
        &config,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the tilted cut drives at ±{half}: {e:?}"))
}

/// Every certified leaf of `v` (the tilted cut at `0.5 ± half`) builds the
/// witness's part at members across it, its ends included.
fn members_build_the_witness_part(v: &ParamBoxVerdict, half: f64) {
    let witness = v.witness_vector().key();
    for leaf in v.certified() {
        let (lo, hi) = span(&leaf.box_);
        for f in [0.0, 1.0, 0.5, 0.123, 0.61] {
            let at = lo + f * (hi - lo);
            let member = tilted_cut(0.5 + at, half);
            let ev = crate::blocks::run(&member);
            assert_eq!(
                certifying_vector(&member, &ev).key(),
                witness,
                "±{half}: the member at lift offset {at} of the leaf {:?} builds another part",
                (lo, hi)
            );
        }
    }
}

/// The side reads `run` answers, and how many answered on a later aim.
fn side_reads<R>(run: impl FnOnce() -> R) -> (R, usize, usize) {
    let watch = geom_core::k_stats::door_watch::watch();
    let out = run();
    let side: Vec<usize> = watch
        .finish()
        .iter()
        .filter(|a| a.name == "side_read")
        .map(|a| a.at)
        .collect();
    let later = side.iter().filter(|&&at| at > 0).count();
    (out, side.len(), later)
}

fn refusals(v: &ParamBoxVerdict) -> Vec<((f64, f64), String)> {
    v.refused()
        .iter()
        .map(|l| (span(&l.box_), format!("{:?}", l.reason)))
        .collect()
}

/// `v`'s refused leaves: how many are `Parted`, and the rest as text.
fn parted_and_other(v: &ParamBoxVerdict) -> (usize, Vec<String>) {
    let parted = v
        .refused()
        .iter()
        .filter(|l| matches!(l.reason, editor_core::drive::RefusalReason::Parted { .. }))
        .count();
    let other = v
        .refused()
        .iter()
        .filter(|l| !matches!(l.reason, editor_core::drive::RefusalReason::Parted { .. }))
        .map(|l| format!("{:?}: {:?}", span(&l.box_), l.reason))
        .collect();
    (parted, other)
}

fn span(b: &ParamBox) -> (f64, f64) {
    b.varying()
        .map(|(_, lo, hi)| (lo, hi))
        .next()
        .expect("the lift varies")
}

/// **The tilted cut certifies whole at ±0.025, and at ±0.05 with the
/// read door shut; with it open its ±0.05 root leaf parts.** With the
/// read door open: ±0.025 in 1 leaf, every member across it building the
/// witness's part, and ±0.05 one root leaf refused `Parted` at the
/// subtract's glue query, no decision turned. That parting is the pair
/// walk's (`work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`),
/// shown since check 7 decides the subtract's volume over a box; before,
/// ±0.05 certified whole in 3 leaves (2 splits), and it goes back there
/// when that row closes. With the door shut: in 4 leaves (3 splits) and 8
/// (7 splits), none refused. Every side read at these widths answers on
/// its first aim, so this row pins the drive and not the door's route
/// (the next row reads that). Red where an answering attempt's
/// escalations are dropped (the reader door's mutant M6: fewer splits
/// with the door shut), since a leaf whose answering ray read past an
/// edge in band bisects; and with the read door shut in the shipped drive
/// (more leaves where it is open).
#[test]
fn a_tilted_cut_at_narrow_widths_certifies_or_parts_at_the_pair_walk() {
    for (door, half, certified, parted, splits) in [
        (true, 0.025, 1, 0, 0),
        (true, 0.05, 0, 1, 0),
        (false, 0.025, 4, 0, 3),
        (false, 0.05, 8, 0, 7),
    ] {
        let (v, reads, later) = side_reads(|| driven(half, door));
        let (got, other) = parted_and_other(&v);
        assert!(
            other.is_empty(),
            "door {door}, ±{half}: no leaf refused but by a parting, none flips: {other:?}"
        );
        assert_eq!(
            later, 0,
            "door {door}, ±{half}: {later} of {reads} side reads on a later aim"
        );
        let r = v.receipt();
        assert_eq!(
            (r.certified, got, r.splits),
            (certified, parted, splits),
            "door {door}, ±{half}: certified, parted and splits: {:?}",
            refusals(&v)
        );
        if door {
            members_build_the_witness_part(&v, half);
        }
    }
}

/// **At ±0.2 the tilted cut certifies whole though some side reads answer
/// on a later aim**, with the read door shut: no leaf is refused, and at
/// least one side read in the drive answered on an aim after its first
/// (the door watch), so the row cannot go vacuous, in 58 leaves (57
/// splits; 2 of 537 side reads on a later aim), 59 at ε = 1e-6 (2 of
/// 547), where one leaf more reads in band. Red where an answering
/// attempt's escalations are dropped (the reader door's M6: fewer
/// leaves). The reader door's M1 and M5, an abandoned attempt's steps
/// reaching the record, leave it green at this pin: main's crossing walk
/// bisects these leaves where their escalations would. A rerouted box's
/// record against its witness's is `topo`'s
/// `review_a_box_answering_on_another_aim_holds_its_witness_record`, red
/// under both.
///
/// With the read door open (the shipped drive) the read door decides the
/// first aim's ray where the interval reading left it undecided: 3 leaves
/// certify, every member across each building the witness's part, and 2
/// (3 at ε 1e-6) are refused `Parted` at the subtract's glue query, no
/// decision turned. That parting is the pair walk's
/// (`work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`),
/// shown since check 7 decides the subtract's volume over a box; before,
/// the box certified whole in 12 leaves (11 splits), and it goes back
/// there when that row closes. How many of its side reads
/// still answer on a later aim is not this row's claim: none at the
/// default ε and 1e-6, one of 116 at 1e-12. Red with the read door shut
/// in the shipped drive (58 leaves).
#[test]
fn a_tilted_cut_read_on_a_later_aim_certifies_shut_and_parts_with_the_door_open() {
    let half = 0.2;
    let at_1e_6 = Tol::witness().eps().to_bits() == 1e-6f64.to_bits();
    let shut_leaves = if at_1e_6 { 59 } else { 58 };
    // (door, certified, parted, splits)
    for (door, certified, parted, splits) in [
        (false, shut_leaves, 0, shut_leaves - 1),
        (
            true,
            3,
            if at_1e_6 { 3 } else { 2 },
            if at_1e_6 { 5 } else { 4 },
        ),
    ] {
        let (v, reads, later) = side_reads(|| driven(half, door));
        if !door {
            assert!(
                later > 0,
                "door shut, ±{half}: some side read answers on a later aim ({reads} reads, all on \
                 the first)"
            );
        }
        let (got, other) = parted_and_other(&v);
        assert!(
            other.is_empty(),
            "door {door}, ±{half}: no leaf refused but by a parting, none flips ({later} of \
             {reads} side reads on a later aim): {other:?}"
        );
        let r = v.receipt();
        assert_eq!(
            (r.certified, got, r.splits),
            (certified, parted, splits),
            "door {door}, ±{half}: certified, parted and splits ({later} of {reads} side reads on \
             a later aim): {:?}",
            refusals(&v)
        );
        if door {
            members_build_the_witness_part(&v, half);
        }
    }
}

/// NEVER-MERGE probe: the tilted cut leaving a short edge `2δ/3` at the
/// stock's side, driven over a box of real width; `CG_DROP` in the review's
/// instrumented tree restores the dropped gap. Prints; asserts nothing.
#[test]
fn review_a_short_edged_cut_with_and_without_the_gap() {
    for half in [1e-3, 1e-4, 1e-5] {
        for ratio in [1.2, 1.5, 2.0, 3.0, 5.0, 10.0] {
            for door in [true, false] {
                let doc = tilted_cut(-0.45 + ratio * half, half);
                let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
                let mut config = DriveConfig {
                    max_leaves: 64,
                    ..DriveConfig::default()
                };
                config.symbolic.rules.read_door = door;
                match drive(
                    &doc,
                    &analyzed,
                    &config,
                    &editor_core::Stop::default(),
                    Tol::witness(),
                ) {
                    Ok(v) => {
                        let r = v.receipt();
                        let (parted, other) = parted_and_other(&v);
                        println!(
                            "ROW {half:e} {ratio} door {door}: certified {} splits {} parted {parted} other {}",
                            r.certified,
                            r.splits,
                            other.len()
                        );
                    }
                    Err(e) => println!(
                        "ROW {half:e} {ratio} door {door}: no drive {:.60}",
                        format!("{e:?}")
                    ),
                }
            }
        }
    }
}
