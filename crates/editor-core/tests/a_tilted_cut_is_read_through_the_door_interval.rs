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
    Bodies, BodyRead, BooleanValue, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node,
    NodeStanding, Operand, ProfileDoc, ProfileProgram, UnitSym, ValuePayload, VarName,
};
use geom_core::{Bounds as _, Tol};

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
/// certified leaf's members rebuild the witness's decisions.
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
/// **No leaf parts at the subtract**: the face pairs its glue query
/// hands on are read off boxes over the points' ends, and those are the
/// read door's, as wide as the members spread and no wider. Red where a
/// moving value's ends are its own number's, whose boxes meet one pair
/// more than the witness's do: four leaves parted (five at ε 1e-6).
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
    } else if eps.to_bits() == 1e-12f64.to_bits() {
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
    let parted = parted_at_the_subtract(&v, 0.4);
    assert!(
        parted.is_empty(),
        "± 0.4: the leaves that part at the subtract: {parted:?}"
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

/// **The cut certifies whole at every width short of its real change**,
/// and every certified leaf's members rebuild the witness's decisions:
/// one leaf at ± 0.05, two at ± 0.1 and five at ± 0.2 (six at ε 1e-6,
/// where one leaf more reads in band). The door decides
/// each leaf's margins and the leaf builds to the subtract, whose glue
/// query (`bool_glue_pairs`) meets the boxes of the points it stands on.
/// Red where a moving value's ends are its own number's: those boxes are
/// wider than the members spread and hand on one face pair more than the
/// witness's, and the leaf is refused `Parted` with no decision turned
/// (one leaf at ± 0.05, two at ± 0.1, and two of five at ± 0.2).
#[test]
fn the_tilted_cut_certifies_whole_at_every_width_short_of_its_change() {
    let at_1e_6 = Tol::witness().eps().to_bits() == 1e-6f64.to_bits();
    for (half, certified) in [(0.05, 1), (0.1, 2), (0.2, if at_1e_6 { 6 } else { 5 })] {
        let v = driven(half, 256);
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
    use editor_core::{CancelToken, EvalOptions, Evaluation, evaluate};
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
                    Err(NodeStanding::NotEvaluated { .. } | NodeStanding::NotInDocument { .. }) => {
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

/// The last node's body, its vertices in the body's order, each
/// coordinate by `read`. One document's members and its leaf build one
/// topology by the same steps, so the order pairs them.
fn vertices<T: topo::AtRestPolicy + geom_core::Decide, R>(
    ev: &editor_core::Evaluation<T>,
    read: impl Fn(T) -> R,
) -> Vec<[R; 3]> {
    let last = *ev.order.last().expect("the cut has nodes");
    let Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) =
        ev.value(last).map(|v| &v.payload)
    else {
        panic!("the cut is not one body: {:?}", ev.stand(last));
    };
    let body = body.body();
    body.vertices()
        .map(|(v, _)| {
            let p = topo::readback::vertex_point(body, v).expect("a live vertex");
            [read(p.x), read(p.y), read(p.z)]
        })
        .collect()
}

/// **The cut's ± 0.05 root leaf hands on no face pair more than the
/// witness.** The cut evaluated once over its whole ± 0.05 box builds
/// every node, and its subtract holds as many
/// `topo::ReduceRead::VertexFaceSide` and `geom_brep::PlaneEqRead::Parallel`
/// choices as the witness's, with its volume check
/// (`topo::AtRestRead::VolumeExact`) decided over the box; so the drive compares
/// this leaf with the witness and certifies it. Red where a moving
/// value's ends are its own number's: the boxes the glue query meets are
/// then wider than the members spread and hand on one pair more.
///
/// **And the leaf holds its members.** Nine members, built at `f64`, have
/// every vertex inside the leaf's ends for it, and between them they come
/// to both of those ends, so the row is red where an enclosure leaves out
/// members and where it is wider than they are.
#[test]
fn the_cuts_root_leaf_hands_on_no_pair_more_than_the_witness() {
    use editor_core::analysis::ParamBox;
    use editor_core::{CancelToken, EvalOptions, Evaluation, evaluate};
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
    let (leaf, undecided, over_the_leaf) = geom_core::sym::with_session(budget, || {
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
            // Read here: outside its session a value has no box.
            vertices(&ev, |x| x.ends().expect("a corner certifies").pair()),
        )
    })
    .0;
    assert!(
        !undecided.contains(topo::AtRestRead::VolumeExact.key()),
        "the subtract's volume check is decided over the box: {undecided}"
    );
    let count = |row: &editor_core::drive::VerdictVector, name: &str| {
        row.rows
            .last()
            .expect("a row")
            .verdicts
            .iter()
            .filter(|v| format!("{v:?}").contains(name))
            .count()
    };
    for name in [
        topo::ReduceRead::VertexFaceSide.key(),
        geom_brep::PlaneEqRead::Parallel.key(),
    ] {
        assert!(count(&witness, name) > 0, "{name}: the witness asks it");
        assert_eq!(
            count(&leaf, name),
            count(&witness, name),
            "{name}: the leaf's subtract against the witness's"
        );
    }
    let mut reached = vec![[(false, false); 3]; over_the_leaf.len()];
    for k in 0..=8 {
        let offset = half * (f64::from(k) / 4.0 - 1.0);
        let ev = crate::blocks::run(&tilted_cut(0.5 + offset, half));
        let member = vertices(&ev, |x| x);
        assert_eq!(member.len(), over_the_leaf.len(), "the member at {offset}");
        for (v, (at, held)) in member.iter().zip(&over_the_leaf).enumerate() {
            for axis in 0..3 {
                let (x, (lo, hi)) = (at[axis], held[axis]);
                // A member's own rounding, at the body's size.
                let slack = 8.0 * f64::EPSILON;
                assert!(
                    lo - slack <= x && x <= hi + slack,
                    "vertex {v}, axis {axis}, of the member at {offset}: {x} outside [{lo}, {hi}]"
                );
                // Within a twentieth of the leaf's width of each end: the
                // enclosure is of the first order, and a little wider.
                let near = 0.05 * (hi - lo) + slack;
                reached[v][axis].0 |= x - lo <= near;
                reached[v][axis].1 |= hi - x <= near;
            }
        }
    }
    assert!(
        reached.iter().flatten().all(|&r| r == (true, true)),
        "the leaf's ends are its members' spread: {reached:?}, {over_the_leaf:?}"
    );
    let v = driven(half, 64);
    assert_eq!(
        (v.certified().len(), v.refused().len()),
        (1, 0),
        "the root leaf certifies"
    );
}
