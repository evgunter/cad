//! Review A probe (PR 8490): `unproven-coincidence` findings over `⊔`
//! doors and a cut of pieces, counted, to compare head with the merge
//! base. Probe only.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, run};
use crate::fixture::{insert, pinned_where_solved};
use editor_core::{Bodies, BodyRead, EvalOptions, Node, Operand, ProfileDoc, RecipeNodeId};
use geom_core::Tol;

fn asm(doc: ProfileDoc, members: Vec<RecipeNodeId>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(members.into_iter().map(Into::into).collect()),
        },
    )
}

fn report(tag: &str, doc: &ProfileDoc) {
    let ev = run(doc);
    let report = editor_core::run_checks(
        doc,
        &ev,
        &editor_core::ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("checks run");
    let mut lines: Vec<String> = report
        .findings
        .iter()
        .map(|f| {
            let subject = match &f.subject {
                editor_core::FindingSubject::Copies { .. } => "copies".to_string(),
                editor_core::FindingSubject::Node(n) => format!("node{n:?}"),
                other => format!("{other:?}").chars().take(40).collect(),
            };
            let what = match &f.evidence {
                editor_core::CheckEvidence::UnprovenCoincidence { row, .. } => {
                    let ev = format!("{:?}", f.evidence);
                    let shape: String = ev
                        .match_indices("Ok(Construction")
                        .map(|_| "Ok ")
                        .chain(ev.match_indices("Err(").map(|_| "Err "))
                        .collect();
                    let replay = ev.find("replay: ").map(|i| ev[i..].chars().take(30).collect::<String>()).unwrap_or_default();
                    format!("{:?} {:?} [{shape}] {replay}", row.relation, row.site)
                }
                _ => String::new(),
            };
            format!("{:?} {subject} {what}", f.check)
        })
        .collect();
    lines.sort();
    println!("REPORT {tag}: {} findings", lines.len());
    for l in lines {
        println!("REPORT {tag}:   {l}");
    }
}

fn stacked(pinned: bool) -> (ProfileDoc, [RecipeNodeId; 4]) {
    let doc = ProfileDoc::empty_derived("review-census-rows-a-count", Tol::witness());
    let (doc, a) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    let (doc, b) = block_on(doc, a, (0.5, 1.5), (0.5, 1.5), 1.0, 1.0);
    let (doc, c) = block_on(doc, a, (0.2, 0.4), (0.2, 0.4), 1.0, 1.0);
    let (doc, t) = block_on(doc, a, (1.8, 2.5), (-0.5, 2.5), 0.0, 1.0);
    let doc = if pinned {
        pinned_where_solved(doc, &EvalOptions::default())
    } else {
        doc
    };
    (doc, [a, b, c, t])
}

#[test]
fn count_a_union_door_and_a_cut_of_pieces() {
    for pinned in [false, true] {
        let (doc, [a, b, c, t]) = stacked(pinned);
        let (doc, x) = asm(doc, vec![a, b, c]);
        report(&format!("asm pinned={pinned}"), &doc);
        let (doc, _) = insert(
            doc,
            Node::Subtract {
                from: BodyRead::plain(Operand::Node(x)),
                tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(t))]),
            },
        );
        report(&format!("asm+cut pinned={pinned}"), &doc);
    }
}
