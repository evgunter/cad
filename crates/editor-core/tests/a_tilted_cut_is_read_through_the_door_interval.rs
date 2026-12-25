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
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, NodeStanding,
    Operand, ProfileDoc, ProfileProgram, UnitSym, VarName,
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
            slide: editor_core::straight(),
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
            slide: editor_core::straight(),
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
                .stands()
                .filter(|(_, stand)| matches!(stand, Err(NodeStanding::Failed { .. })))
                .count();
            assert_eq!(
                (
                    certifying_vector(&member, &ev)
                        .expect("the evaluation is of the document")
                        .key(),
                    failed
                ),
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
/// `f64` on (bisected here from a bracket measured at each ε row, by a
/// scan of offsets 1e-4 apart: between 0.399574 and 0.399576 at the
/// default ε, 0.3865 and 0.3866 at 1e-6, 0.3999 and 0.4 at 1e-12), so no
/// certified leaf of the ± 0.4 drive reaches the change, the members of
/// every one rebuild the witness's decisions, and a leaf refused with a
/// decision named as turned lies past `before`. Red where the door reads
/// an opaque value's number as an enclosure: 25 leaves in `[-0.1, 0.16]`
/// were refused naming a turn at node 57, where every member builds the
/// witness's decisions.
///
/// Four leaves (five at ε 1e-6) are refused `Parted` at the subtract, no
/// decision turned: the pair walk's parting, shown since check 7 decides
/// the subtract's volume over a box
/// (`work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`);
/// while that check was undecided none parted. The pin moves back to none
/// when that row closes.
#[test]
fn the_tilted_cuts_certified_set_ends_short_of_its_real_change() {
    let at = |offset: f64| {
        let doc = tilted_cut(0.5 + offset, 0.4);
        certifying_vector(&doc, &crate::blocks::run(&doc))
            .expect("the evaluation is of the document")
            .key()
    };
    let witness = at(0.0);
    let eps = Tol::witness().eps();
    let (mut before, mut change) = if eps.to_bits() == 1e-6f64.to_bits() {
        (0.3865, 0.3866)
    } else if eps.to_bits() == test_utils::least_eps().to_bits() {
        (0.3999, 0.4)
    } else {
        (0.399_574, 0.399_576)
    };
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
    let mut parted = parted_at_the_subtract(&v, 0.4);
    parted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let pinned: Vec<(f64, f64)> = if eps.to_bits() == 1e-6f64.to_bits() {
        vec![
            (-0.4, -0.3),
            (-0.1, 0.0),
            (0.0, 0.1),
            (0.1, 0.2),
            (0.2, 0.3),
        ]
    } else {
        vec![(-0.4, -0.3), (-0.1, 0.0), (0.0, 0.2), (0.2, 0.3)]
    };
    let close = |a: &[(f64, f64)], b: &[(f64, f64)]| {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(x, y)| (x.0 - y.0).abs() < 1e-12 && (x.1 - y.1).abs() < 1e-12)
    };
    assert!(
        close(&parted, &pinned),
        "± 0.4: the leaves that part at the subtract (the pair walk's): {parted:?}, pinned {pinned:?}"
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

/// **Where the read door carries the cut's leaves to the subtract, each
/// leaf certifies or parts there, and none flips.** The door decides a
/// leaf's earlier margins and the leaf builds to the subtract, whose glue
/// query (`bool_glue_pairs`) hands on one face pair more over the leaf's
/// box than at the witness's point. Check 7 now decides that subtract's
/// volume over the box (the walk's own sum at an enclosing scalar), so the
/// drive compares such a leaf with the witness and refuses it `Parted`:
/// the pair walk's parting, owned by
/// `work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`.
/// Per width, (certified, parted): ± 0.05 (0, 1), ± 0.1 (0, 2), ± 0.2
/// (3, 2), and (3, 3) at ε 1e-6. While check 7 left that volume
/// undecided, the drive bisected these leaves and certified the cut whole
/// in 3, 6 and 12; the counts go back there when the pair walk's row
/// closes. Red where a leaf parts anywhere but the subtract, is refused
/// for any other reason, or the counts move.
#[test]
fn where_the_door_carries_the_cut_to_the_subtract_each_leaf_certifies_or_parts_there() {
    let at_1e_6 = Tol::witness().eps().to_bits() == 1e-6f64.to_bits();
    for (half, certified, parted) in [
        (0.05, 0, 1),
        (0.1, 0, 2),
        (0.2, 3, if at_1e_6 { 3 } else { 2 }),
    ] {
        let v = driven(half, 256);
        let at_the_subtract = parted_at_the_subtract(&v, half);
        let other: Vec<String> = v
            .refused()
            .iter()
            .filter(|l| !matches!(l.reason, editor_core::drive::RefusalReason::Parted { .. }))
            .map(|l| format!("{:?}: {:?}", span(&l.box_), l.reason))
            .collect();
        assert!(
            other.is_empty(),
            "± {half}: refused but not parted {other:?}"
        );
        assert_eq!(
            (v.certified().len(), at_the_subtract.len()),
            (certified, parted),
            "± {half}: certified and parted leaves, parted at {at_the_subtract:?}"
        );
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
                    v.certified()
                        .iter()
                        .map(|l| span(&l.box_))
                        .collect::<Vec<_>>()
                );
                for l in v.refused() {
                    let r = format!("{:?}", l.reason);
                    eprintln!(
                        "    refused {:?}: {}",
                        span(&l.box_),
                        &r[..r.len().min(700)]
                    );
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

/// Reviewer instrument: each half's leaves in order, and the root leaf
/// alone (a one-leaf drive), with the reason it is refused for.
#[test]
#[ignore = "reviewer instrument: prints the cut's root leaf and its leaves"]
fn review_the_cuts_root_leaf_alone() {
    for half in [0.025, 0.05, 0.1, 0.2, 0.4] {
        for max_leaves in [1usize, 2, 64] {
            let v = driven(half, max_leaves);
            println!(
                "ROOT ± {half} max_leaves {max_leaves}: certified {:?}",
                v.certified()
                    .iter()
                    .map(|l| span(&l.box_))
                    .collect::<Vec<_>>()
            );
            for l in v.refused() {
                let r = format!("{:?}", l.reason);
                println!(
                    "ROOT ± {half} max_leaves {max_leaves}: refused {:?}: {}",
                    span(&l.box_),
                    &r[..r.len().min(400)]
                );
            }
        }
    }
}

/// Reviewer instrument: the cut evaluated once over its whole box at the
/// symbolic interval, node by node: which node stops the leaf and on what.
#[test]
#[ignore = "reviewer instrument: prints where the cut's whole-box leaf stops"]
fn review_where_the_cuts_whole_box_leaf_stops() {
    use editor_core::analysis::ParamBox;
    use editor_core::test_support::evaluate;
    use editor_core::{CancelToken, EvalOptions, Evaluation};
    for half in [0.025, 0.05, 0.1] {
        let doc = tilted_cut(0.5, half);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let opts = EvalOptions {
            param_box: Some(std::sync::Arc::new(ParamBox::of(&analyzed))),
            ..EvalOptions::default()
        };
        let dials = editor_core::drive::SymbolicDials::default();
        let budget = geom_core::SymBudget {
            max_terms: dials.max_terms,
            max_degree: dials.max_degree,
        };
        let witness = certifying_vector(&doc, &crate::blocks::run(&doc))
            .expect("the evaluation is of the document")
            .key();
        let lines = geom_core::sym::with_session(budget, || {
            let ev: Evaluation<geom_core::Sym<geom_core::Interval>> =
                evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
            println!(
                "BOX ± {half}: the whole-box leaf's certifying vector equals the witness's: {}",
                certifying_vector(&doc, &ev).expect("the evaluation is of the document").key() == witness
            );
            let (w, l) = (
                certifying_vector(&doc, &crate::blocks::run(&doc)).expect("the evaluation is of the document"),
                certifying_vector(&doc, &ev).expect("the evaluation is of the document"),
            );
            for (i, (a, b)) in w.rows.iter().zip(l.rows.iter()).enumerate() {
                let (a, b) = (format!("{a:?}"), format!("{b:?}"));
                if a != b {
                    let (wa, wb): (Vec<String>, Vec<String>) = (
                        w.rows[i].verdicts.iter().map(|v| format!("{v:?}")).collect(),
                        l.rows[i].verdicts.iter().map(|v| format!("{v:?}")).collect(),
                    );
                    let first = wa.iter().zip(wb.iter()).position(|(x, y)| x != y);
                    println!("BOX ± {half}: row {i}: witness {} verdicts, leaf {}, first difference at {first:?}", wa.len(), wb.len());
                    if let Some(f) = first {
                        for j in f.saturating_sub(3)..(f + 6).min(wa.len()).min(wb.len()) {
                            println!("BOX ± {half}:   [{j}] witness {} | leaf {}", wa[j], wb[j]);
                        }
                    }
                    let mut count = std::collections::BTreeMap::<String, i64>::new();
                    for x in &wa { *count.entry(x.clone()).or_default() += 1; }
                    for x in &wb { *count.entry(x.clone()).or_default() -= 1; }
                    for (k, n) in count.iter().filter(|(_, n)| **n != 0) {
                        println!("BOX ± {half}:   multiset witness-minus-leaf {n:+}: {k}");
                    }
                    println!("BOX ± {half}: row {i} differs: witness {} | leaf {}", &a[..a.len().min(600)], &b[..b.len().min(600)]);
                }
            }
            ev.order
                .iter()
                .enumerate()
                .map(|(i, id)| match ev.usable(*id) {
                    Ok(v) => {
                        let e = format!("{:?}", v.escalations);
                        format!("node {i}: ok, escalations {}", &e[..e.len().min(300)])
                    }
                    Err(NodeStanding::Failed { .. }) => {
                        let e = ev.node_error(*id).expect("a failed node has its error");
                        let k = format!("{:?}", e.kind);
                        let x = format!("{:?}", e.escalations);
                        format!(
                            "node {i}: FAILED {} | escalations {}",
                            &k[..k.len().min(500)],
                            &x[..x.len().min(700)]
                        )
                    }
                    Err(NodeStanding::NotInDocument { .. }) => {
                        format!("node {i}: absent")
                    }
                    Err(_) => format!("node {i}: other"),
                })
                .collect::<Vec<_>>()
        })
        .0;
        for l in lines
            .iter()
            .filter(|l| !l.ends_with("escalations EscalationLog { entries: [] }"))
        {
            println!("BOX ± {half}: {l}");
        }
        println!("BOX ± {half}: {} nodes", lines.len());
    }
}

/// **Reviewer row: the cut's ± 0.05 root leaf parts at the subtract, its
/// volume check decided.** The cut evaluated once over its whole ± 0.05
/// box builds every node; the subtract's row holds the decisions of one
/// face pair more than the witness's (more `topo::VertexFaceRead::Plane` and
/// `geom_brep::PlaneEqRead::Parallel` choices), which is the parting of 2026-12-13; and
/// the subtract's `topo::AtRestRead::VolumeExact` check is decided over the box
/// (check 7 reads the walk's own sum at an enclosing scalar). So the
/// drive compares this leaf with the witness and refuses it `Parted` at
/// the subtract. While that check was undecided the drive bisected the
/// leaf first and certified the cut whole in three leaves, the parting
/// latent. It is the pair walk's
/// (`work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`),
/// and this row goes red when that row closes (the extra pair gone).
#[test]
fn review_the_cuts_root_leaf_parts_at_the_subtract_its_volume_check_decided() {
    use editor_core::analysis::ParamBox;
    use editor_core::test_support::evaluate;
    use editor_core::{CancelToken, EvalOptions, Evaluation};
    let half = 0.05;
    let doc = tilted_cut(0.5, half);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let opts = EvalOptions {
        param_box: Some(std::sync::Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    };
    let dials = editor_core::drive::SymbolicDials::default();
    let budget = geom_core::SymBudget {
        max_terms: dials.max_terms,
        max_degree: dials.max_degree,
    };
    let witness = certifying_vector(&doc, &crate::blocks::run(&doc))
        .expect("the evaluation is of the document");
    let (leaf, undecided) = geom_core::sym::with_session(budget, || {
        let ev: Evaluation<geom_core::Sym<geom_core::Interval>> =
            evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
        let last = *ev.order.last().expect("the cut has nodes");
        let undecided = match ev.usable(last) {
            Ok(v) => format!("{:?}", v.escalations),
            _ => panic!("the subtract does not build over the whole box"),
        };
        (
            certifying_vector(&doc, &ev).expect("the evaluation is of the document"),
            undecided,
        )
    })
    .0;
    assert!(
        !undecided.contains(topo::AtRestRead::VolumeExact.key()),
        "the subtract's volume check is decided over the box: {undecided}"
    );
    let count = |row: &editor_core::drive::VerdictVector, name: geom_core::Predicate| {
        row.rows
            .last()
            .expect("a row")
            .verdicts
            .iter()
            .filter(|v| v.predicate == name)
            .count()
    };
    for name in [
        topo::VertexFaceRead::Plane.erased(),
        geom_brep::PlaneEqRead::Parallel.erased(),
    ] {
        assert!(
            count(&leaf, name) > count(&witness, name),
            "{name}: the leaf's subtract decides {} against the witness's {}",
            count(&leaf, name),
            count(&witness, name)
        );
    }
    // And the drive compares the root leaf, which parts at the subtract.
    let v = driven(half, 64);
    assert_eq!(v.certified().len(), 0, "no leaf certifies");
    assert_eq!(
        parted_at_the_subtract(&v, half),
        [(-half, half)],
        "the root leaf parts"
    );
}
