//! Probe (M19): a document whose body is cut by a tilted wall through
//! the kernel's own verbs (a prism over a slanted polygon, slid, then
//! subtracted), driven over a box on the wall's pivot. Prints only.
//!
//! `cargo nextest run -p editor-core m19_tilted_cut --run-ignored all --no-capture`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, certifying_vector, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;

fn tilted_cut(lift: f64, half: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("boxfinish-m19-tilted-cut", Tol::witness());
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

/// Probe: prints only.
#[test]
#[ignore = "probe: prints the drive's verdicts and the member replays"]
fn m19_tilted_cut() {
    let halves: Vec<f64> = std::env::var("BOXFINISH_M19_HALVES")
        .map(|v| v.split(',').map(|x| x.parse().unwrap()).collect())
        .unwrap_or_else(|_| vec![0.05]);
    for half in halves {
        let doc = tilted_cut(0.5, half);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let started = std::time::Instant::now();
        let v = match drive(
            &doc,
            &analyzed,
            &DriveConfig {
                max_leaves: std::env::var("BOXFINISH_M19_LEAVES")
                    .map_or(64, |v| v.parse().unwrap()),
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            Tol::witness(),
        ) {
            Ok(v) => v,
            Err(e) => {
                println!("M19 half {half}: the drive refuses: {e:?}");
                continue;
            }
        };
        println!(
            "M19 half {half}: receipt {:?}; nominal f64 vector {} the witness's; certified {} refused {} in {:.1} s",
            v.receipt(),
            {
                let nominal = tilted_cut(0.5, half);
                let ev = crate::blocks::run(&nominal);
                if certifying_vector(&nominal, &ev).key() == v.witness_vector().key() {
                    "EQUALS"
                } else {
                    "DIFFERS FROM"
                }
            },
            v.certified().len(),
            v.refused().len(),
            started.elapsed().as_secs_f64()
        );
        for l in v.refused() {
            let reason: String = format!("{:?}", l.reason).chars().take(700).collect();
            println!("M19 half {half}: REFUSED {:?} | {reason}", spans(&l.box_));
        }
        let witness_key = v.witness_vector().key();
        // PROBE (M22): named offsets rebuilt at `f64` against the witness.
        if let Ok(points) = std::env::var("BOXFINISH_M22_POINTS") {
            for at in points.split(',').map(|x| x.parse::<f64>().unwrap()) {
                let member = tilted_cut(0.5 + at, half);
                let ev = crate::blocks::run(&member);
                let key = certifying_vector(&member, &ev).key();
                let failed = ev
                    .nodes
                    .values()
                    .filter(|r| matches!(r, editor_core::NodeResult::Failed(_)))
                    .count();
                println!(
                    "M22 half {half}: point lift={at} f64 vector {} the witness's, failed nodes {failed}",
                    if key == witness_key {
                        "EQUALS"
                    } else {
                        "DIFFERS FROM"
                    }
                );
            }
        }
        for l in v.certified() {
            let span = spans(&l.box_);
            println!(
                "M19 half {half}: CERTIFIED {span:?} key {:032x}",
                l.verdict_vector_key
            );
            let (lo, hi) = span[0];
            for f in [0.0, 1.0, 0.5, 0.123, 0.377, 0.61, 0.889] {
                let at = lo + f * (hi - lo);
                let member = tilted_cut(0.5 + at, half);
                let ev = crate::blocks::run(&member);
                let key = certifying_vector(&member, &ev).key();
                let failed: Vec<String> = ev
                    .nodes
                    .iter()
                    .filter_map(|(id, r)| match r {
                        editor_core::NodeResult::Failed(e) => {
                            Some(format!("{} {:?}", id.0, e.kind).chars().take(200).collect())
                        }
                        _ => None,
                    })
                    .collect();
                println!(
                    "M19 half {half}:   member lift={at:.6} f64 vector {} the witness's{}",
                    if key == witness_key {
                        "EQUALS"
                    } else {
                        "DIFFERS FROM"
                    },
                    if failed.is_empty() {
                        String::new()
                    } else {
                        format!(" | failed nodes: {failed:?}")
                    }
                );
            }
        }
    }
}

fn spans(b: &editor_core::analysis::ParamBox) -> Vec<(f64, f64)> {
    b.varying().map(|(_, lo, hi)| (lo, hi)).collect()
}

/// Probe (M20-pruning): the tilted cut with a pocket under it. The
/// slanted face's box reaches down to the pocket's roof for some lifts
/// and not for others, while the two faces stay clear of each other.
fn pruning_doc(lift: f64, half: f64, roof: f64) -> ProfileDoc {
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

/// Probe: prints only. `BOXFINISH_M20P=lift:half:roof,...`.
#[test]
#[ignore = "probe: prints the drive's verdicts"]
fn m20_pruning() {
    let poses = std::env::var("BOXFINISH_M20P").unwrap_or_else(|_| "-0.1:0.2:0.2".to_owned());
    for pose in poses.split(',') {
        let v: Vec<f64> = pose.split(':').map(|x| x.parse().unwrap()).collect();
        let (lift, half, roof) = (v[0], v[1], v[2]);
        let doc = pruning_doc(lift, half, roof);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let nominal = crate::blocks::run(&doc);
        let failed = nominal
            .nodes
            .values()
            .filter(|r| matches!(r, editor_core::NodeResult::Failed(_)))
            .count();
        let driven = drive(
            &doc,
            &analyzed,
            &DriveConfig {
                max_leaves: std::env::var("BOXFINISH_M19_LEAVES")
                    .map_or(64, |v| v.parse().unwrap()),
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            Tol::witness(),
        );
        match driven {
            Ok(v) => {
                let witness_key = v.witness_vector().key();
                println!(
                    "M20P pose {pose}: nominal failed nodes {failed}; receipt {:?}; certified {} refused {}",
                    v.receipt(),
                    v.certified().len(),
                    v.refused().len()
                );
                for l in v.refused() {
                    let reason: String = format!("{:?}", l.reason).chars().take(260).collect();
                    println!("M20P pose {pose}: REFUSED {:?} | {reason}", spans(&l.box_));
                    if let Ok(n) = std::env::var("BOXFINISH_M20P_MEMBERS") {
                        let n: usize = n.parse().unwrap();
                        let (lo, hi) = spans(&l.box_)[0];
                        let mut equal = 0;
                        for i in 0..n {
                            let at = lo + (i as f64 + 0.5) / n as f64 * (hi - lo);
                            let member = pruning_doc(lift + at, half, roof);
                            let ev = crate::blocks::run(&member);
                            if certifying_vector(&member, &ev).key() == witness_key {
                                equal += 1;
                            }
                        }
                        println!(
                            "M20P pose {pose}:   members of that leaf equal to the witness: {equal} of {n}"
                        );
                    }
                }
                for l in v.certified() {
                    println!("M20P pose {pose}: CERTIFIED {:?}", spans(&l.box_));
                }
            }
            Err(e) => println!(
                "M20P pose {pose}: nominal failed nodes {failed}; the drive refuses: {e:?}"
            ),
        }
    }
}
