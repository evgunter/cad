//! Review probes of PR 10573.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]
use std::collections::BTreeSet;

use crate::fixture::{self, insert, step};
use editor_core::{
    AuthoredNode, Bodies, BodyRead, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    Node, Operand, ProfileDoc, RecipeNodeId, Spell, TargetAxis, VarDecl, VarId, VarName,
};
use geom_core::Tol;

fn row_of(n: i64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, VarId) {
    let doc = ProfileDoc::empty_derived("review-10573", Tol::witness());
    let square = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let (doc, block) = fixture::prism(doc, square, 1.0);
    let (doc, k, row) = fixture::row(doc, block, ("k", n), TargetAxis::X, 2.0);
    (doc, block, row, k)
}
fn count(i: i64) -> Formula {
    Formula::count(i)
}
fn less(row: impl Into<Operand>, keys: &[i64]) -> Spell<Formula> {
    let row: Operand = row.into();
    Spell::less(row, keys.iter().map(|&i| vec![count(i)]).collect())
}
fn assemble(entries: Vec<Spell<Formula>>) -> AuthoredNode {
    Node::Assemble { members: Bodies::Spelled(entries) }
}
fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}
fn named(doc: ProfileDoc, name: &str, value: i64) -> ProfileDoc {
    let def = VarDecl::Free(FreeVar::Count { value });
    step(doc, DocEdit::DeclareVar { name: VarName::new(name).unwrap(), def }).0
}
fn xs_of(ev: &Evaluation<f64>, id: RecipeNodeId) -> String {
    match ev.value(id).map(|v| v.payload.one_body()) {
        Some(Some(Some(b))) => {
            let s: BTreeSet<i64> = b.body().vertex_points().map(|(_, p)| (p.x * 2.0).round() as i64).collect();
            format!("{s:?}")
        }
        Some(Some(None)) => "empty".into(),
        _ => format!("no body: {:?}", ev.node_error(id).map(|e| format!("{}", e.kind))),
    }
}

/// The index `k` nested under a new one changes the family's rank.
#[test]
fn p1_a_rank_that_changes_under_a_key() {
    for keys in [&[][..], &[0][..], &[0, 1][..]] {
        for member in [false, true] {
            let (doc, _b, row, k) = row_of(3);
            let entry = if member {
                Spell::One(BodyRead::indexed(Operand::Node(row), vec![count(0)]))
            } else {
                less(row, keys)
            };
            let (doc, _rest) = insert(doc, assemble(vec![entry]));
            let (doc, i) = fixture::index(doc, "i", 2);
            let edit = DocEdit::DefineVar {
                var: k.into(),
                def: VarDecl::Index { count: count(3), after: Some(Formula::var(i, Dimension::Count)) },
                fresh: Vec::new(),
            };
            match editor_core::apply(&doc, &edit, Tol::witness()) {
                Err(e) => eprintln!("P1 keys {keys:?} member {member}: refused {e}"),
                Ok(a) => {
                    let text = editor_core::save(&a.doc, Tol::witness());
                    let loaded = text.as_ref().map(|t| editor_core::load(t, Tol::witness()).map(|_| ()).map_err(|e| e.to_string()));
                    eprintln!("P1 keys {keys:?} member {member}: lands; save ok {}; then load {loaded:?}", text.is_ok());
                }
            }
        }
    }
}

/// A list inside a binder leaving out its own index's member.
#[test]
fn p2_all_but_each() {
    let (doc, _b, row, _k) = row_of(3);
    let (doc, i) = fixture::index(doc, "i", 3);
    let entry = || Spell::less(Operand::Node(row), vec![vec![Formula::var(i, Dimension::Count)]]);
    let (doc, each) = insert(doc, assemble(vec![entry()]));
    let ev = run(&doc);
    eprintln!("P2 reach {:?} stand {:?}", doc.node_reach(each).chain(), ev.stand(each).map(|_| "ok"));
    eprintln!("P2 yielding {:?}", doc.output(each, 0).and_then(|v| doc.yielding(v)));
    let read = doc.output(each, 0).unwrap();
    let r = editor_core::apply(&doc, &DocEdit::SetProduct { product: Some(Operand::Var(read)) }, Tol::witness());
    eprintln!("P2 unyielded read as product: {:?}", r.err().map(|e| e.to_string()));
    let doc = fixture::yielded(doc, each);
    let ev = run(&doc);
    let (doc, u) = insert(doc, Node::Union { members: Bodies::one(BodyRead::indexed(Operand::Node(each), vec![count(1)])) });
    let _ = ev;
    eprintln!("P2 yielded, member 1: {}", xs_of(&run(&doc), u));
    let (doc, u) = insert(doc, assemble(vec![less(each, &[1, 2])]));
    eprintln!("P2 all but 1 and 2 of it: {}", xs_of(&run(&doc), u));
}

/// What `SetMembers` reports of names on a member it leaves out.
#[test]
fn p3_strands() {
    let (doc, block, row, _k) = row_of(3);
    let (doc, two) = fixture::stood_in(doc, block, block);
    for (what, before, after) in [
        ("less", vec![less(row, &[])], vec![less(row, &[1])]),
        ("members", (0..3).map(|i| Spell::One(BodyRead::indexed(Operand::Node(row), vec![count(i)]))).collect(),
         [0, 2].map(|i| Spell::One(BodyRead::indexed(Operand::Node(row), vec![count(i)]))).to_vec()),
        ("whole body", vec![less(row, &[]), Spell::One(BodyRead::plain(two))], vec![less(row, &[])]),
    ] {
        let (doc, all) = insert(doc.clone(), assemble(before));
        let edges = editor_core::all_edges(&run(&doc), all);
        let edge = edges.iter().find(|e| {
            let s = format!("{e:?}");
            match what { "whole body" => !s.contains("Member"), "less" => s.contains(", 1)]"), _ => true }
        });
        let Some(edge) = edge else { eprintln!("P3 {what}: no edge {:?}", edges[0]); continue };
        let edge = if what == "members" { edges[edges.len() / 2].clone() } else { edge.clone() };
        let (doc, _f) = insert(doc, Node::Fillet {
            radius: fixture::len(0.1),
            selection: Operand::select(BodyRead::plain(all), vec![edge]),
        });
        let a = editor_core::apply(&doc, &DocEdit::SetMembers { node: all, members: Bodies::Spelled(after) }, Tol::witness()).unwrap();
        eprintln!("P3 {what}: {} maintenance rows: {:?}", a.maintenance.len(), a.maintenance.iter().map(ToString::to_string).collect::<Vec<_>>());
    }
}

/// Sentences, and picks at a key.
#[test]
fn p5_sentences_and_picks() {
    let (doc, _b, row, _k) = row_of(3);
    let doc = named(doc, "a", 1);
    let var = |n: &'static str| vec![Formula::named(VarName::from_static(n), Dimension::Count)];
    let (doc, past) = insert(doc, assemble(vec![less(row, &[7])]));
    let (doc, neg) = insert(doc, assemble(vec![less(row, &[-1])]));
    let (doc, both) = insert(doc, assemble(vec![Spell::less(row, vec![var("a"), vec![count(1)]])]));
    let ev = run(&doc);
    for (w, id) in [("past", past), ("neg", neg), ("both", both)] {
        eprintln!("P5 {w}: {}", xs_of(&ev, id));
    }
    for s in [less(row, &[1, 1]), Spell::less(row, vec![vec![count(0), count(1)]]), Spell::less(row, vec![vec![]]), Spell::less(row, vec![var("a"), var("a")])] {
        eprintln!("P5 door: {}", fixture::insert_refused(&doc, assemble(vec![s])));
    }
    let (doc, rest) = insert(doc, assemble(vec![Spell::less(row, vec![var("a")])]));
    let (doc, copy) = insert(doc, fixture::stood(rest));
    let read = doc.output(row, 0).unwrap();
    let mut doc = doc;
    let mut us = Vec::new();
    for i in 0..4 {
        let pick = Operand::pick(Operand::Node(copy), vec![read]);
        let node: AuthoredNode = Node::Union { members: Bodies::one(BodyRead::indexed(pick, vec![count(i)])) };
        match editor_core::apply(&doc, &DocEdit::InsertNode { node: Box::new(node), fresh: vec![] }, Tol::witness()) {
            Ok(a) => { us.push(a.record.minted.unwrap()); doc = a.doc; }
            Err(e) => eprintln!("P5 pick[{i}] refused: {e}"),
        }
    }
    let ev = run(&doc);
    for (i, u) in us.iter().enumerate() {
        eprintln!("P5 pick[{i}]: {}", xs_of(&ev, *u));
    }
    // plain read of the picked family where a list needs a splice
    let pick = Operand::pick(Operand::Node(copy), vec![read]);
    let r = editor_core::apply(&doc, &DocEdit::InsertNode { node: Box::new(assemble(vec![Spell::less(pick, vec![vec![count(0)]])])), fresh: vec![] }, Tol::witness());
    match r {
        Err(e) => eprintln!("P5 pick less: refused {e}"),
        Ok(a) => { let id = a.record.minted.unwrap(); eprintln!("P5 pick less: {}", xs_of(&run(&a.doc), id)); }
    }
    // the variable moves
    let v = doc.var_named("a").unwrap();
    let (doc, _) = step(doc, DocEdit::SetVarValue { var: v.into(), value: editor_core::FreeValue::Count(2) });
    let ev = run(&doc);
    eprintln!("P5 moved: rest {}", xs_of(&ev, rest));
    for (i, u) in us.iter().enumerate() { eprintln!("P5 moved pick[{i}]: {}", xs_of(&ev, *u)); }
}

/// A grid less a member: rank two.
#[test]
fn p6_grid() {
    let (doc, block, _row, _k) = row_of(3);
    let (doc, i) = fixture::index(doc, "i", 2);
    let (doc, j) = {
        let (d, _) = step(doc, DocEdit::DeclareVar { name: VarName::new("j").unwrap(), def: VarDecl::Index { count: count(3), after: Some(Formula::var(i, Dimension::Count)) } });
        let v = d.var_named("j").unwrap();
        (d, v)
    };
    let s = |v, p: f64| Formula::mul(fixture::scalar_of(v), fixture::len(p)).unwrap();
    let (doc, grid) = fixture::family_of(doc, block, vec![
        (editor_core::Coord::slide(TargetAxis::X), s(i, 2.0)),
        (editor_core::Coord::slide(TargetAxis::Y), s(j, 2.0)),
    ]);
    let (doc, whole) = insert(doc, assemble(vec![Spell::all(grid)]));
    let (doc, rest) = insert(doc, assemble(vec![Spell::less(grid, vec![vec![count(1), count(0)]])]));
    let ev = run(&doc);
    let all: BTreeSet<_> = editor_core::all_faces(&ev, whole).into_iter().map(|n| fixture::renoded(&n, whole, rest)).collect();
    let some: BTreeSet<_> = editor_core::all_faces(&ev, rest).into_iter().collect();
    let gone: BTreeSet<_> = all.difference(&some).map(|n| format!("{n:?}").chars().take(160).collect::<String>()).collect();
    eprintln!("P6 grid {} less {} subset {} gone e.g. {:?}", all.len(), some.len(), some.is_subset(&all), gone.iter().next());
    let text = editor_core::save(&doc, Tol::witness()).unwrap();
    assert!(editor_core::load(&text, Tol::witness()).unwrap().bit_eq(&doc));
}

/// A split and an inline, the key a named variable, and only the list cut.
#[test]
fn p4_split_with_a_variable_key() {
    use crate::fixture::resolver::{PartStore, with_resolver};
    let (doc, _, row, _) = row_of(3);
    let doc = named(doc, "a", 1);
    let key = vec![vec![Formula::named(VarName::from_static("a"), Dimension::Count)]];
    let (doc, rest) = insert(doc, assemble(vec![Spell::less(row, key)]));
    let (doc, _) = fixture::place(doc, rest);
    let vol = |doc: &ProfileDoc, opts: &EvalOptions| {
        let ev = fixture::run(doc, opts);
        fixture::product_in_world(doc, &ev, Tol::witness()).map(|b| b.points().map(|(_, p)| p.x.round() as i64).collect::<BTreeSet<_>>()).map_err(|e| format!("{e:?}"))
    };
    eprintln!("P4 before {:?}", vol(&doc, &EvalOptions::default()));
    let cut: BTreeSet<_> = doc.ids().into_iter().collect();
    let split = fixture::split_world(&doc, &cut, editor_core::DocumentId::derive("p4"), Tol::witness(), None);
    match split {
        Err(e) => eprintln!("P4 split refused {e}"),
        Ok(split) => {
            let mut store = PartStore::default();
            store.insert(split.part.clone(), Tol::witness());
            let opts = with_resolver(store.clone());
            eprintln!("P4 split {:?}", vol(&split.remainder, &opts));
            let resolver: std::sync::Arc<dyn editor_core::PartResolver> = std::sync::Arc::new(store);
            match editor_core::inline(&split.remainder, split.instance, &resolver, Tol::witness()) {
                Ok(back) => eprintln!("P4 back {:?}; vars {:?}", vol(&back.doc, &opts), back.doc.var_named("a").is_some()),
                Err(e) => eprintln!("P4 inline refused {e}"),
            }
        }
    }
}

/// Deleting a variable a key reads, and the family.
#[test]
fn p12_deletes() {
    let (doc, _, row, _) = row_of(3);
    let doc = named(doc, "a", 1);
    let key = vec![vec![Formula::named(VarName::from_static("a"), Dimension::Count)]];
    let (doc, rest) = insert(doc, assemble(vec![Spell::less(row, key)]));
    let v = doc.var_named("a").unwrap();
    match editor_core::apply(&doc, &DocEdit::DeleteVar { var: v.into() }, Tol::witness()) {
        Err(e) => eprintln!("P12 delete var: refused {e}"),
        Ok(a) => eprintln!("P12 delete var lands: {} | {:?}", xs_of(&run(&a.doc), rest), a.maintenance.iter().map(ToString::to_string).collect::<Vec<_>>()),
    }
    match editor_core::continuation::splice(&doc, row) {
        Ok(Some(s)) => {
            let mut r = editor_core::Recording::start(&doc, Tol::witness());
            s.apply(&mut r).unwrap();
            let d = r.finish().unwrap().doc;
            eprintln!("P12 delete family: list live {}", d.node(rest).is_some());
        }
        other => eprintln!("P12 delete family: {:?}", other.map(|_| ())),
    }
}

/// The same key moved from one splice to the other, over a prior run.
#[test]
fn p20_a_key_moves_between_two_splices() {
    let (doc, block, row, _) = row_of(3);
    let own = fixture::space(&doc, block);
    let _ = own;
    let (doc, k2) = fixture::index(doc, "q", 3);
    let slide = Formula::mul(fixture::scalar_of(k2), fixture::len(2.0)).unwrap();
    let (doc, other) = fixture::family_of(doc, block, vec![
        (editor_core::Coord::slide(TargetAxis::X), slide),
        (editor_core::Coord::slide(TargetAxis::Y), fixture::len(5.0)),
    ]);
    let (doc, rest) = insert(doc, assemble(vec![less(row, &[1]), less(other, &[])]));
    let ys = |ev: &Evaluation<f64>| match ev.value(rest).map(|v| v.payload.one_body()) {
        Some(Some(Some(b))) => b.body().vertex_points().map(|(_, p)| (p.x.round() as i64, p.y.round() as i64)).collect::<BTreeSet<_>>(),
        _ => panic!(),
    };
    let prior = run(&doc);
    let (doc, _) = step(doc, DocEdit::SetMembers { node: rest, members: Bodies::Spelled(vec![less(row, &[]), less(other, &[1])]) });
    let kept = fixture::run_with_prior(&doc, &prior);
    assert_eq!(ys(&kept), ys(&run(&doc)), "P20 the kept run is the fresh one");
}

/// A list a placement reads too, its fillet deleted.
#[test]
fn p21_a_list_something_else_reads_stays() {
    let (doc, block, row, _) = row_of(3);
    let (doc, world) = fixture::place_each(doc, row);
    let family = doc.output(world, 0).unwrap();
    let edge = editor_core::all_edges(&run(&doc), block)[0].clone();
    let (doc, f) = insert(doc, Node::Fillet { radius: fixture::len(0.1),
        selection: Operand::select(BodyRead::indexed(Operand::Var(family), vec![count(1)]), vec![edge]) });
    let (doc, list) = insert(doc, assemble(vec![less(Operand::Var(family), &[1]), Spell::One(BodyRead::plain(f))]));
    let (doc, copy) = insert(doc, fixture::stood(list));
    let (doc, _) = step(doc, DocEdit::SetProduct { product: Some(Operand::Node(list)) });
    let s = editor_core::continuation::splice(&doc, f).expect("splices").unwrap();
    let mut r = editor_core::Recording::start(&doc, Tol::witness());
    s.apply(&mut r).expect("applies");
    let d = r.finish().expect("finishes").doc;
    assert!(d.node(list).is_some() && d.node(copy).is_some(), "P21 the list and its copy stand");
}
