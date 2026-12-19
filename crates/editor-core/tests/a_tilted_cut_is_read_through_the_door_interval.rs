//! **A body cut by a tilted wall, driven over the wall's pivot**: a
//! prism over a slanted polygon, slid, then subtracted, all through the
//! kernel's own verbs. Its margins read the pivot twice in their values
//! (a plane's offset against a point on it), so over a box the value
//! leaves them undecided where their expressions do not: the read door's
//! document (ERROR-DESIGN E12).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{desc, insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, certifying_vector, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, NodeResult, Operand,
    ProfileDoc, ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;

/// The cut, its pivot at `lift` and the pivot's distribution `± half`.
pub(crate) fn tilted_cut(lift: f64, half: f64) -> ProfileDoc {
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
        Node::Profile(desc(vec![vec![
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

/// The pivot's offset from its nominal `0.5` over a leaf's box.
fn span(b: &editor_core::analysis::ParamBox) -> (f64, f64) {
    b.varying()
        .map(|(_, lo, hi)| (lo, hi))
        .next()
        .expect("one varying parameter")
}

/// The cut driven at `± half` around `0.5`.
fn driven(half: f64, max_leaves: usize) -> ParamBoxVerdict {
    let doc = tilted_cut(0.5, half);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the cut's nominal builds")
}

/// **Every certified leaf speaks for its members' `f64` builds**: at its
/// ends and at interior points, the cut rebuilt at `f64` takes the
/// witness's decisions and fails no node. What it pins is this document:
/// a door that certified a leaf over a member that builds otherwise.
/// It does not pin the first-order enclosure's soundness: with the unary
/// remainder or the product's cross term dropped this document's members
/// still build alike (measured by the read door's review), so a too-narrow
/// enclosure that turns no decision here passes it. Soundness at every
/// member is `geom-core`'s `sym::read::review_probe::random_programs_hold_every_member`
/// and `sym::read::review_rows::review_every_node_of_a_random_graph_encloses_its_members`.
fn members_agree(v: &ParamBoxVerdict, half: f64) {
    let witness = v.witness_vector().key();
    for l in v.certified() {
        let (lo, hi) = span(&l.box_);
        for f in [0.0, 1.0, 0.5, 0.123, 0.377, 0.61, 0.889] {
            let at = lo + f * (hi - lo);
            let member = tilted_cut(0.5 + at, half);
            let ev = crate::blocks::run(&member);
            let failed = ev
                .nodes
                .values()
                .filter(|r| matches!(r, NodeResult::Failed(_)))
                .count();
            assert_eq!(
                (certifying_vector(&member, &ev).key(), failed),
                (witness, 0),
                "± {half}: the member at offset {at} of the certified leaf [{lo}, {hi}] does not \
                 build the witness's decisions"
            );
        }
    }
}

/// **The cut certifies whole at ± 0.025, through the door**, and every
/// certified leaf's members rebuild the witness's decisions. (At ± 0.05
/// its root leaf parts from the witness with no decision turned:
/// `work/boxfinish/an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log.md`.)
#[test]
fn the_tilted_cut_certifies_whole_through_the_door() {
    let half = 0.025;
    let v = driven(half, 64);
    let refused: Vec<String> = v
        .refused()
        .iter()
        .map(|l| format!("{:?}: {:?}", span(&l.box_), l.reason))
        .collect();
    assert!(refused.is_empty(), "± {half}: refused {refused:?}");
    assert_eq!(
        v.certified().len(),
        1,
        "± {half}: one leaf, where the value alone bisects it into four"
    );
    members_agree(&v, half);
}

/// **Its certified set ends short of the real change, and no turn is
/// named before it**: the cut's `f64` build takes the witness's
/// decisions up to an offset `before` and other decisions from the next
/// `f64` on (bisected here, between 0.399574 and 0.399576), so no
/// certified leaf of the ± 0.4 drive reaches the change, the members of
/// every one rebuild the witness's decisions, and a leaf refused with a
/// decision named as turned lies past `before`. Red where the door reads
/// an opaque value's number as an enclosure: 25 leaves in `[-0.1, 0.16]`
/// were refused naming a turn at node 57, where every member builds the
/// witness's decisions.
#[test]
fn the_tilted_cuts_certified_set_ends_short_of_its_real_change() {
    let at = |offset: f64| {
        let doc = tilted_cut(0.5 + offset, 0.4);
        certifying_vector(&doc, &crate::blocks::run(&doc)).key()
    };
    let witness = at(0.0);
    let (mut before, mut change) = (0.399_574, 0.399_576);
    assert_eq!(at(before), witness, "the build before the change");
    assert_ne!(at(change), witness, "the build after it");
    loop {
        let mid = geom_core::mid_param(before, change);
        if mid <= before || mid >= change {
            break;
        }
        if at(mid) == witness {
            before = mid;
        } else {
            change = mid;
        }
    }
    let v = driven(0.4, 256);
    for l in v.refused() {
        // A leaf that parts with no decision turned is `Parted`, so every
        // `FlipCrossing` names a turn.
        if let editor_core::drive::RefusalReason::FlipCrossing { flipped } = &l.reason {
            let (lo, hi) = span(&l.box_);
            assert!(
                hi > before,
                "[{lo}, {hi}] is refused naming a turn before the real change: {flipped:?}"
            );
        }
    }
    assert_eq!(
        parted_at_the_subtract(&v, 0.4),
        [],
        "± 0.4: no leaf parts at the subtract (see the row below)"
    );
    let reach = v
        .certified()
        .iter()
        .map(|l| span(&l.box_).1)
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        reach < change,
        "a certified leaf reaches {reach}, past the change at {change}"
    );
    members_agree(&v, 0.4);
}

/// The boxes of `v`'s leaves refused `Parted` at the cut's subtract (its
/// last node), in order; any other `Parted` leaf is a panic here.
fn parted_at_the_subtract(v: &ParamBoxVerdict, half: f64) -> Vec<(f64, f64)> {
    let subtract = *crate::blocks::run(&tilted_cut(0.5, half))
        .order
        .last()
        .expect("the cut has nodes");
    v.refused()
        .iter()
        .filter_map(|l| match &l.reason {
            editor_core::drive::RefusalReason::Parted { node, .. } => {
                assert_eq!(
                    *node, subtract,
                    "± {half}: a leaf parts elsewhere: {:?}",
                    l.reason
                );
                Some(span(&l.box_))
            }
            _ => None,
        })
        .collect()
}

/// **The cut certifies whole where the read door carries its leaves to
/// the subtract**: the door decides a leaf's earlier margins and the leaf
/// builds to the subtract, whose glue query (`bool_glue_pairs`) used to
/// hand on one face pair more over the leaf's box than at the witness's
/// point, so the leaf was refused `Parted` there (the pair walk's
/// `work/boxfinish/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`,
/// which takes these documents as its acceptance). Since main
/// `eb7d6574d6` no leaf parts: ± 0.05 certifies whole in 3 leaves,
/// ± 0.1 in 6, ± 0.2 in 12. Red where a leaf parts at the subtract again
/// or a leaf is refused.
#[test]
fn the_cut_certifies_whole_where_the_door_carries_it_to_the_subtract() {
    for (half, certified) in [(0.05, 3), (0.1, 6), (0.2, 12)] {
        let v = driven(half, 256);
        assert_eq!(
            parted_at_the_subtract(&v, half),
            [],
            "± {half}: no leaf parts at the subtract"
        );
        let refused: Vec<String> = v
            .refused()
            .iter()
            .map(|l| format!("{:?}: {:?}", span(&l.box_), l.reason))
            .collect();
        assert!(refused.is_empty(), "± {half}: refused {refused:?}");
        assert_eq!(v.certified().len(), certified, "± {half}: certified leaves");
        members_agree(&v, half);
    }
}

/// Reviewer probe (prints; run with `--ignored --nocapture`): what the
/// cut's root leaf and its first children do when the drive may not
/// bisect past them, the door open and shut.
#[test]
#[ignore = "a reviewer's print, not a pin"]
fn review_what_the_cuts_first_leaves_are_refused_for() {
    for half in [0.05, 0.2] {
        for max_leaves in [1usize, 2, 3] {
            for door in [true, false] {
                let doc = tilted_cut(0.5, half);
                let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
                let mut config = DriveConfig {
                    max_leaves,
                    ..DriveConfig::default()
                };
                config.symbolic.rules.read_door = door;
                let v = drive(
                    &doc,
                    &analyzed,
                    &config,
                    &editor_core::Stop::default(),
                    Tol::witness(),
                )
                .expect("the cut's nominal builds");
                eprintln!(
                    "± {half} max_leaves {max_leaves} door {door}: certified {:?}",
                    v.certified().iter().map(|l| span(&l.box_)).collect::<Vec<_>>()
                );
                for l in v.refused() {
                    let r = format!("{:?}", l.reason);
                    eprintln!("    refused {:?}: {}", span(&l.box_), &r[..r.len().min(700)]);
                }
            }
        }
    }
}

/// Reviewer probe (prints): the cut over boxes off the pinned ones, the
/// door open: does any leaf part?
#[test]
#[ignore = "a reviewer's print, not a pin"]
fn review_does_the_cut_part_off_the_pinned_boxes() {
    for centre in [0.5, 0.47, 0.53, 0.56, 0.44, 0.6] {
        for half in [0.03, 0.05, 0.07, 0.1] {
            let doc = tilted_cut(centre, half);
            let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
            let v = drive(
                &doc,
                &analyzed,
                &DriveConfig {
                    max_leaves: 48,
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                Tol::witness(),
            );
            let Ok(v) = v else {
                eprintln!("centre {centre} ± {half}: the nominal does not build");
                continue;
            };
            let mut kinds = std::collections::BTreeMap::<String, usize>::new();
            for l in v.refused() {
                let r = format!("{:?}", l.reason);
                let k = r.split(['(', ' ', '{']).next().unwrap_or("").to_string();
                if k == "Parted" {
                    eprintln!("    PARTED {:?}: {}", span(&l.box_), &r[..r.len().min(300)]);
                }
                *kinds.entry(k).or_default() += 1;
            }
            eprintln!(
                "centre {centre} ± {half}: certified {}, refused {kinds:?}",
                v.certified().len()
            );
        }
    }
}
