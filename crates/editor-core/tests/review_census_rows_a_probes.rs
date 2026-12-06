//! Review A probes for PR 8490 (`heldrecords/census-rows`): every
//! `Decided(k)` a value's records mint names a row of the value's own
//! `coincidences`, at nested distributes, a family, a placed copy and
//! the gathers. Probe only; not for merging.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, failure, run};
use crate::fixture::{insert, linear, slid};
use editor_core::{
    Bodies, BodyRead, Evaluation, Node, NodeResult, NodeValue, Operand, ProfileDoc, RecipeNodeId,
};
use geom_core::Tol;

fn asm(doc: ProfileDoc, members: Vec<RecipeNodeId>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(members.into_iter().map(Into::into).collect()),
        },
    )
}

fn cut(doc: ProfileDoc, from: RecipeNodeId, tools: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(from)),
            tool: Bodies::spelled(
                tools
                    .iter()
                    .map(|&t| BodyRead::plain(Operand::Node(t)))
                    .collect(),
            ),
        },
    )
}

/// One value's check: (rows, census rows, decided cites, census rows
/// uncited). Panics where a citation names past the list.
fn check_value(tag: &str, value: &NodeValue<f64>) -> (usize, usize, usize, usize) {
    let cited = value.contacts().decided();
    let n = value.coincidences.len();
    for &k in &cited {
        assert!((k as usize) < n, "{tag}: a record cites row {k} of {n}");
    }
    let census: Vec<usize> = value
        .coincidences
        .iter()
        .enumerate()
        .filter(|(_, r)| r.site == topo::DecisionSite::CensusAtRest)
        .map(|(i, _)| i)
        .collect();
    let uncited = census
        .iter()
        .filter(|&&i| !cited.contains(&(i as u32)))
        .count();
    (n, census.len(), cited.len(), uncited)
}

/// Every node's values checked; returns a report line per node.
fn sweep(doc: &ProfileDoc, ev: &Evaluation<f64>, names: &[(&str, RecipeNodeId)]) -> Vec<String> {
    let mut out = Vec::new();
    for &(tag, id) in names {
        match ev.nodes.get(&id) {
            Some(NodeResult::Ok(value)) => {
                let r = check_value(tag, value);
                out.push(format!("{tag}: rows {} census {} cited {} uncited-census {}", r.0, r.1, r.2, r.3));
                assert_eq!(r.3, 0, "{tag}: a census row no record cites");
            }
            Some(NodeResult::Members(family)) => {
                for (i, (_, value)) in family.members.members.iter().enumerate() {
                    let r = check_value(&format!("{tag}[{i}]"), value);
                    out.push(format!("{tag}[{i}]: rows {} census {} cited {} uncited-census {}", r.0, r.1, r.2, r.3));
                }
                let census = family
                    .coincidences
                    .iter()
                    .filter(|r| r.site == topo::DecisionSite::CensusAtRest)
                    .count();
                out.push(format!("{tag}: family rows {} census {census}", family.coincidences.len()));
            }
            _ => panic!("{tag}: {:?}", failure(ev, id)),
        }
    }
    // Each door's census gather: its records cite its own census rows.
    for g in editor_core::assemble_gathers(doc, ev, Tol::witness(), None) {
        let product = g
            .gather
            .as_ref()
            .unwrap_or_else(|e| panic!("{:?} gathered: {e:?}", g.var));
        let census: Vec<usize> = product
            .coincidences
            .iter()
            .enumerate()
            .filter(|(_, r)| r.row.site == topo::DecisionSite::CensusAtRest)
            .map(|(i, _)| i)
            .collect();
        let minted = product.contacts().decided();
        for &k in &minted {
            assert!(
                census.contains(&(k as usize)),
                "{:?}: the product's record cites row {k}, census rows {census:?} of {}",
                g.var,
                product.coincidences.len()
            );
        }
        out.push(format!(
            "gather {:?}: rows {} census {} minted {:?}",
            g.var,
            product.coincidences.len(),
            census.len(),
            minted
        ));
    }
    out
}

struct Stack {
    doc: ProfileDoc,
    a: RecipeNodeId,
    b: RecipeNodeId,
    c: RecipeNodeId,
    d: RecipeNodeId,
    far: RecipeNodeId,
    t: RecipeNodeId,
}

/// A = [0,2]²×[0,1]; B on it, C on B, D on C; `far` apart from all; T
/// flush with A's top and bottom cutting A's far wall.
fn stack() -> Stack {
    let doc = ProfileDoc::empty_derived("review-census-rows-a", Tol::witness());
    let (doc, a) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    let (doc, b) = block_on(doc, a, (0.5, 1.5), (0.5, 1.5), 1.0, 1.0);
    let (doc, c) = block_on(doc, a, (0.7, 1.3), (0.7, 1.3), 2.0, 1.0);
    let (doc, d) = block_on(doc, a, (0.8, 1.2), (0.8, 1.2), 3.0, 1.0);
    let (doc, far) = block_on(doc, a, (5.0, 6.0), (5.0, 6.0), 0.0, 1.0);
    let (doc, t) = block_on(doc, a, (1.8, 2.5), (-0.5, 2.5), 0.0, 1.0);
    Stack { doc, a, b, c, d, far, t }
}

#[test]
fn p1_two_deep() {
    let s = stack();
    let (doc, x) = asm(s.doc, vec![s.a, s.b]);
    let (doc, y) = asm(doc, vec![x, s.c]);
    let (doc, k) = cut(doc, y, &[s.t]);
    let ev = run(&doc);
    for l in sweep(&doc, &ev, &[("x", x), ("y", y), ("cut", k)]) {
        println!("{l}");
    }
}

#[test]
fn p2_three_deep() {
    let s = stack();
    let (doc, x) = asm(s.doc, vec![s.a, s.b]);
    let (doc, y) = asm(doc, vec![x, s.c]);
    let (doc, z) = asm(doc, vec![y, s.d]);
    let (doc, k) = cut(doc, z, &[s.t]);
    let ev = run(&doc);
    for l in sweep(&doc, &ev, &[("x", x), ("y", y), ("z", z), ("cut", k)]) {
        println!("{l}");
    }
}

#[test]
fn p3_nested_empty_census() {
    let s = stack();
    let (doc, x) = asm(s.doc, vec![s.a, s.far]);
    let (doc, y) = asm(doc, vec![x, s.b]);
    let (doc, k) = cut(doc, y, &[s.t]);
    let ev = run(&doc);
    for l in sweep(&doc, &ev, &[("x", x), ("y", y), ("cut", k)]) {
        println!("{l}");
    }
}

#[test]
fn p4_mixed_order() {
    let s = stack();
    let (doc, x) = asm(s.doc, vec![s.b, s.c]);
    let (doc, y) = asm(doc, vec![s.a, x]);
    let (doc, k) = cut(doc, y, &[s.t]);
    let (doc, y2) = asm(doc, vec![x, s.a]);
    let (doc, k2) = cut(doc, y2, &[s.t]);
    let ev = run(&doc);
    for l in sweep(&doc, &ev, &[("x", x), ("y", y), ("cut", k), ("y2", y2), ("cut2", k2)]) {
        println!("{l}");
    }
}

#[test]
fn p5_nary_tools_and_three_members() {
    let s = stack();
    let (doc, t2) = block_on(s.doc, s.a, (-0.5, 0.2), (-0.5, 2.5), 0.0, 1.0);
    let (doc, y) = asm(doc, vec![s.a, s.b, s.c]);
    let (doc, k) = cut(doc, y, &[s.t, t2]);
    let ev = run(&doc);
    for l in sweep(&doc, &ev, &[("y", y), ("cut", k)]) {
        println!("{l}");
    }
}

#[test]
fn p6_cut_of_a_cut_of_pieces() {
    let s = stack();
    let (doc, t2) = block_on(s.doc, s.a, (-0.5, 0.2), (-0.5, 2.5), 0.0, 1.0);
    let (doc, x) = asm(doc, vec![s.a, s.b]);
    let (doc, y) = asm(doc, vec![x, s.c]);
    let (doc, k) = cut(doc, y, &[s.t]);
    let (doc, k2) = cut(doc, k, &[t2]);
    let ev = run(&doc);
    for l in sweep(&doc, &ev, &[("cut", k), ("cut2", k2)]) {
        println!("{l}");
    }
}

#[test]
fn p7_family_and_placed_copy() {
    let s = stack();
    let (doc, x) = asm(s.doc, vec![s.a, s.b]);
    let (doc, y) = asm(doc, vec![x, s.c]);
    let (doc, k) = cut(doc, y, &[s.t]);
    let (doc, copy) = slid(doc, s.a, k, [10.0, 0.0, 0.0]);
    let (doc, _, row) = linear(doc, k, [1.0, 0.0, 0.0], 20.0, 2);
    let (doc, _, row_y) = linear(doc, y, [0.0, 1.0, 0.0], 20.0, 2);
    let ev = run(&doc);
    for l in sweep(&doc, &ev, &[("cut", k), ("copy", copy), ("row", row), ("row_y", row_y)]) {
        println!("{l}");
    }
}

#[test]
fn p8_union_and_intersect_of_pieces() {
    let s = stack();
    let (doc, x) = asm(s.doc, vec![s.a, s.b]);
    let (doc, y) = asm(doc, vec![x, s.c]);
    let (doc, u) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![y.into(), s.t.into()]),
        },
    );
    let (doc, i) = insert(
        doc,
        Node::Intersect {
            members: Bodies::spelled(vec![y.into(), s.t.into()]),
        },
    );
    let ev = run(&doc);
    let mut names = vec![("y", y)];
    for (tag, id) in [("union", u), ("meet", i)] {
        match ev.nodes.get(&id) {
            Some(NodeResult::Ok(_) | NodeResult::Members(_)) => names.push((tag, id)),
            _ => println!("{tag}: {:?}", failure(&ev, id)),
        }
    }
    for l in sweep(&doc, &ev, &names) {
        println!("{l}");
    }
}

/// The door's proof of each census row read off a node's list (what
/// `Evaluation.coincidences` answers in Python), beside the
/// `unproven-coincidence` check's report of the same rows.
#[test]
fn p9_node_level_proof_of_census_rows() {
    for pinned in [false, true] {
        let s = stack();
        let doc = if pinned {
            crate::fixture::pinned_where_solved(s.doc, &editor_core::EvalOptions::default())
        } else {
            s.doc
        };
        let (doc, x) = asm(doc, vec![s.a, s.b]);
        let (doc, y) = asm(doc, vec![x, s.c]);
        let (doc, k) = cut(doc, y, &[s.t]);
        let ev = run(&doc);
        for (tag, id) in [("x", x), ("y", y), ("cut", k)] {
            let value = ev.value(id).unwrap();
            let proofs = editor_core::coincide::prove(
                &doc,
                &[(id, &*value.coincidences)],
                None,
                Tol::witness(),
                &editor_core::Stop::default(),
            )
            .expect("an uncanceled door");
            for (row, proof) in value.coincidences.iter().zip(proofs.into_iter().flatten()) {
                if row.site == topo::DecisionSite::CensusAtRest {
                    println!("NODE pinned={pinned} {tag}: {:?} {:?} -> {proof:?}", row.relation, row.site);
                }
            }
        }
        let report = editor_core::run_checks(
            &doc,
            &ev,
            &editor_core::ChecksConfig::default(),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .unwrap();
        let census = report
            .findings
            .iter()
            .filter(|f| matches!(&f.evidence, editor_core::CheckEvidence::UnprovenCoincidence { row, .. } if row.site == topo::DecisionSite::CensusAtRest))
            .count();
        println!("CHECK pinned={pinned}: {census} census rows reported unproven");
    }
}
