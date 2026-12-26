//! Throwaway review probe: a region's cap names under edits and through features.
#![allow(clippy::all, dead_code, unused, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[path = "../tests/corpus/mod.rs"]
mod corpus;
#[path = "../tests/fixture/mod.rs"]
mod fixture;
use editor_core::*;
use fixture::{fname, insert, len, table, tol};
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};

type Outline = Vec<(f64, f64)>;
fn rect(x0: f64, x1: f64, y0: f64, y1: f64) -> Outline { vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)] }
fn sketch(label: &str, loops: Vec<Outline>) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, p) = insert(ProfileDoc::empty_derived(label, tol()), Node::Profile(fixture::desc(loops)));
    let (doc, e) = insert(doc, Node::Extrude { profile: p.into(), distance: len(1.0), slide: straight() });
    (doc, p, e)
}
fn ids(doc: &ProfileDoc, p: RecipeNodeId) -> Vec<Vec<StepId>> { match doc.node(p) { Some(Node::Profile(p)) => p.ids.clone(), _ => panic!() } }
fn cap(e: RecipeNodeId, end: CapEnd, s: StepId) -> StableName { fname(e, RoleSeg::Cap(end, RegionRef::Drawn { step: s, member: vec![] })) }
fn caps(doc: &ProfileDoc, e: RecipeNodeId) -> BTreeSet<StableName> {
    let ev = fixture::run(doc, &EvalOptions::default());
    let bad = corpus::failures(&ev);
    if !bad.is_empty() { println!("   failures: {bad:?}"); return BTreeSet::new(); }
    table(&ev, e).iter().filter(|(n, _)| n.kind == EntityKind::Face && matches!(n.path[..], [RoleSeg::Cap(..)])).map(|(n, _)| n.clone()).collect()
}
fn set(doc: &ProfileDoc, p: RecipeNodeId, loops: Vec<Outline>, ids: Vec<Vec<Option<StepId>>>) -> Applied<ProfileProgram> {
    apply(doc, &DocEdit::SetProgram { node: p, loops: fixture::desc(loops).loops, ids, fresh: vec![] }, tol()).expect("edit")
}
fn keep(l: &[StepId]) -> Vec<Option<StepId>> { l.iter().copied().map(Some).collect() }
fn guard(what: &str, f: impl FnOnce()) { println!("== {what}"); if catch_unwind(AssertUnwindSafe(f)).is_err() { println!("PANIC {what}"); } }

fn edits() {
    let plate = rect(0.0, 10.0, 0.0, 10.0); let hole = rect(1.0, 9.0, 1.0, 9.0); let isl = rect(3.0, 7.0, 3.0, 7.0);
    guard("delete the hole between an island and its plate", || {
        let (doc, p, e) = sketch("del-hole", vec![plate.clone(), hole.clone(), isl.clone()]);
        let i = ids(&doc, p);
        let island = cap(e, CapEnd::End, i[2][0]);
        println!("   island's cap held before: {}", caps(&doc, e).contains(&island));
        let (held, sh) = insert(doc.clone(), Node::shell(e, len(0.01), vec![island.clone()]));
        println!("   held evaluates before: {:?}", corpus::failures(&fixture::run(&held, &EvalOptions::default())));
        let a = set(&held, p, vec![plate.clone(), isl.clone()], vec![keep(&i[0]), keep(&i[2])]);
        println!("   strands reported: {:?}", a.maintenance.iter().filter(|m| format!("{m:?}").starts_with("Strand")).map(|m| editor_core::test_support::said_text(m)).collect::<Vec<_>>());
        let ev = fixture::run(&a.doc, &EvalOptions::default());
        println!("   shell after: {}", ev.node_error(sh).map(|x| x.to_string()).unwrap_or("OK".into()));
        println!("   island's cap still a name on the extrude: {}", table(&ev, e).iter().any(|(n, _)| *n == island));
    });
    guard("delete the outer: the hole becomes a region", || {
        let (doc, p, e) = sketch("del-outer", vec![plate.clone(), hole.clone()]);
        let i = ids(&doc, p);
        let a = set(&doc, p, vec![hole.clone()], vec![keep(&i[1])]);
        println!("   caps {:?}", caps(&a.doc, e).contains(&cap(e, CapEnd::End, i[1][0])));
    });
    guard("a value edit moves a region into another", || {
        let small = rect(12.0, 13.0, 0.0, 1.0); let inside = rect(4.0, 5.0, 4.0, 5.0);
        let (doc, p, e) = sketch("move-in", vec![plate.clone(), small.clone()]);
        let i = ids(&doc, p);
        let c = cap(e, CapEnd::End, i[1][0]);
        let a = set(&doc, p, vec![plate.clone(), inside], vec![keep(&i[0]), keep(&i[1])]);
        println!("   held before {} after {}", caps(&doc, e).contains(&c), caps(&a.doc, e).contains(&c));
    });
    guard("a value edit moves an existing loop round a region", || {
        let small = rect(12.0, 13.0, 0.0, 1.0); let big = rect(11.0, 14.0, -1.0, 2.0);
        let (doc, p, e) = sketch("grow-round", vec![rect(20.0, 21.0, 0.0, 1.0), small.clone()]);
        let i = ids(&doc, p);
        let c = cap(e, CapEnd::End, i[1][0]);
        let a = set(&doc, p, vec![big, small], vec![keep(&i[0]), keep(&i[1])]);
        println!("   held before {} after {}", caps(&doc, e).contains(&c), caps(&a.doc, e).contains(&c));
    });
    guard("split one region in two, merge two in one", || {
        let (doc, p, e) = sketch("split", vec![rect(0.0, 4.0, 0.0, 1.0)]);
        let i = ids(&doc, p);
        let a = set(&doc, p, vec![rect(0.0, 1.0, 0.0, 1.0), rect(2.0, 4.0, 0.0, 1.0)], vec![vec![Some(i[0][0]), None, None, Some(i[0][3]), Some(i[0][4])], vec![None, Some(i[0][1]), Some(i[0][2]), None, None]]);
        println!("   caps after split {} (first keeps its name: {})", caps(&a.doc, e).len(), caps(&a.doc, e).contains(&cap(e, CapEnd::End, i[0][0])));
        let j = ids(&a.doc, p);
        let b = set(&a.doc, p, vec![rect(0.0, 4.0, 0.0, 1.0)], vec![keep(&j[1])]);
        println!("   merged under the second's ids: second's cap kept {}, first's {}", caps(&b.doc, e).contains(&cap(e, CapEnd::End, j[1][0])), caps(&b.doc, e).contains(&cap(e, CapEnd::End, j[0][0])));
        // A step that opened A kept as the opener of B.
        let (doc, p, e) = sketch("swap-openers", vec![rect(0.0, 1.0, 0.0, 1.0), rect(5.0, 7.0, 0.0, 1.0)]);
        let i = ids(&doc, p);
        let a = set(&doc, p, vec![rect(5.0, 7.0, 0.0, 1.0)], vec![keep(&i[0])]);
        println!("   (A's ids given to B's outline: name follows the ids: {})", caps(&a.doc, e).contains(&cap(e, CapEnd::End, i[0][0])));
    });
}

fn left(doc: &ProfileDoc, at: RecipeNodeId, want: &dyn Fn(&StableName) -> bool) -> Vec<(f64, f64, f64)> {
    let ev = fixture::run(doc, &EvalOptions::default());
    let bad = corpus::failures(&ev); if !bad.is_empty() { println!("   failures: {bad:?}"); }
    let body = corpus::body_of(&ev, at);
    let mut out = vec![];
    for (n, _) in table(&ev, at).iter().filter(|(n, _)| n.kind == EntityKind::Face && want(n)) {
        let f = fixture::face_of(table(&ev, at), "cap", n);
        let ps: Vec<_> = fixture::face_vertices(&body, f).into_iter().map(|v| fixture::point(&body, v)).collect();
        out.push((ps.iter().map(|p| p.x).fold(f64::INFINITY, f64::min), ps.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max), ps[0].z));
    }
    out
}

fn through() {
    let loops = vec![rect(0.0, 1.0, 0.0, 1.0), rect(2.0, 3.0, 0.0, 1.0), rect(4.0, 7.0, 0.0, 3.0), rect(5.0, 6.0, 1.0, 2.0)];
    guard("through a subtract, a save and a load", || {
        let (doc, p, e) = sketch("through", loops.clone());
        let i = ids(&doc, p);
        let (doc, pl) = insert(doc, Node::Profile(fixture::desc(vec![rect(-1.0, 8.0, -1.0, 4.0)])));
        let (doc, plate) = insert(doc, Node::Extrude { profile: pl.into(), distance: len(2.0), slide: straight() });
        let (doc, tool) = fixture::slid(doc, plate, e, [0.0, 0.0, 1.5]);
        let (doc, cut) = insert(doc, Node::Subtract { from: plate.into(), tool: tool.into() });
        let text = save(&doc, tol()).unwrap();
        let back = load(&text, tol()).unwrap();
        println!("   round trip text equal: {}", save(&back, tol()).unwrap() == text);
        for (l, x) in [(0usize, 0.0), (1, 2.0), (2, 4.0)] {
            let s = i[l][0];
            for (what, d) in [("made", &doc), ("loaded", &back)] {
                let hit = left(d, cut, &|n| { let t = format!("{n:?}"); t.contains("Cap(Start") && t.contains(&format!("{s:?}")) });
                println!("   {what} loop {l} want x0={x}: floor faces citing its Start cap: {hit:?}");
            }
        }
    });
    guard("words: each region's cap is said apart", || {
        let (doc, _, e) = sketch("words", loops.clone());
        let ev = fixture::run(&doc, &EvalOptions::default());
        for (n, _) in table(&ev, e).iter().filter(|(n, _)| matches!(n.path[..], [RoleSeg::Cap(CapEnd::End, _)])) {
            println!("   {}", editor_core::test_support::said_text(&doc.spoken_name(n)));
        }
    });
    guard("a fillet of one letter's top by a held cap: shell opened at one letter", || {
        let (doc, p, e) = sketch("shell", loops.clone());
        let i = ids(&doc, p);
        let (doc, sh) = insert(doc, Node::shell(e, len(0.1), vec![cap(e, CapEnd::End, i[1][0])]));
        let ev = fixture::run(&doc, &EvalOptions::default());
        println!("   shell of the word opened at loop 1's top: {}", ev.node_error(sh).map(|x| x.to_string()).unwrap_or("OK".into()));
        if ev.node_error(sh).is_none() { let b = corpus::body_of(&ev, sh); println!("   solids {} shells {}", b.solids().count(), b.shells().count()); }
    });
}

fn face_x(doc: &ProfileDoc, at: RecipeNodeId, n: &StableName) -> f64 {
    let ev = fixture::run(doc, &EvalOptions::default()); let body = corpus::body_of(&ev, at);
    let f = fixture::face_of(table(&ev, at), "cap", n);
    fixture::face_vertices(&body, f).into_iter().map(|v| fixture::point(&body, v).x).fold(f64::INFINITY, f64::min)
}
fn families() {
    // each k { circle((3 k, 0), 1) }: every region opened by ONE step.
    let block = |count: i64| { let (doc, k) = fixture::index(ProfileDoc::empty_derived("block", tol()), "k", count);
        let x = Formula::mul(fixture::scalar_of(k), len(3.0)).unwrap();
        let (doc, p) = insert(doc, Node::Profile(ProfileProgram { loops: vec![LoopProgram::Each { index: Formula::var(k, Dimension::Count), body: Box::new(LoopProgram::Circle { centre: [x, len(0.0)], radius: len(1.0) }) }], ids: vec![], on: None }));
        let (doc, e) = insert(doc, Node::Extrude { profile: p.into(), distance: len(1.0), slide: straight() }); (doc, p, e, k) };
    guard("a block whose copies are regions", || {
        let (doc, p, e, k) = block(4);
        let c = caps(&doc, e);
        println!("   caps {} (want 8 distinct)", c.len());
        for n in &c { if format!("{n:?}").contains("Cap(End") { println!("   x0={} {:?} | {}", face_x(&doc, e, n), n.path, editor_core::test_support::said_text(&doc.spoken_name(n))); } }
        let back = load(&save(&doc, tol()).unwrap(), tol()).unwrap();
        println!("   same caps after a load: {}", caps(&back, e) == c);
        let held = c.iter().find(|n| { let t = format!("{:?}", n.path); t.contains("Cap(End") && t.contains(", 2)") }).cloned();
        println!("   member 2's cap found: {}", held.is_some());
        if let Some(h) = held { let (doc, sh) = insert(doc.clone(), Node::shell(e, len(0.1), vec![h])); let ev = fixture::run(&doc, &EvalOptions::default()); println!("   shell opened at member 2: {}", ev.node_error(sh).map(|x| x.to_string()).unwrap_or("OK".into())); }
    });
    guard("a row of a word: each copy's cap of each letter", || {
        let (doc, p, e) = sketch("row", vec![rect(0.0, 1.0, 0.0, 1.0), rect(2.0, 3.0, 0.0, 1.0)]);
        let i = ids(&doc, p);
        let (doc, k, row) = fixture::linear(doc, e, [0.0, 1.0, 0.0], 5.0, 3);
        let (doc, m) = fixture::member(doc, row, 2);
        let ev = fixture::run(&doc, &EvalOptions::default()); println!("   failures {:?}", corpus::failures(&ev));
        let b = corpus::body_of(&ev, m);
        for (n, _) in table(&ev, m).iter().filter(|(n, _)| n.kind == EntityKind::Face && format!("{:?}", n.path).contains("Cap(End")) { println!("   x0={} {:?} | {}", face_x(&doc, m, n), n.path, editor_core::test_support::said_text(&doc.spoken_name(n))); }
    });
    guard("cut the word in one plane: two halves, caps still told apart", || {
        let (doc, p, e) = sketch("join", vec![rect(0.0, 1.0, 0.0, 1.0), rect(2.0, 3.0, 0.0, 1.0)]);
        let i = ids(&doc, p);
        // a bar joining both letters flush with their tops: the caps merge
        let (doc, bp) = insert(doc, Node::Profile(fixture::desc(vec![rect(0.5, 2.5, 0.25, 0.75)])));
        let (doc, be) = insert(doc, Node::Extrude { profile: bp.into(), distance: len(1.0), slide: straight() });
        let (doc, t) = fixture::slid(doc, e, be, [0.0, 0.0, 0.0]);
        let (doc, u) = fixture::union_over(doc, &[e, t]);
        let ev = fixture::run(&doc, &EvalOptions::default()); println!("   failures {:?}", corpus::failures(&ev));
        for (n, _) in table(&ev, u).iter().filter(|(n, _)| n.kind == EntityKind::Face && format!("{:?}", n.path).contains("Cap(")) { println!("   {:?}", n.path); }
    });
    guard("a half turn and a wedge of two regions", || {
        for ang_ in [1.0, std::f64::consts::PI, 5.9] {
            let (doc, p) = insert(ProfileDoc::empty_derived("rev", tol()), Node::Profile(fixture::desc(vec![rect(1.0, 2.0, 0.0, 1.0), rect(4.0, 5.0, 0.0, 1.0)])));
            let (doc, r) = insert(doc, Node::Revolve { profile: p.into(), axis: Pose2Def::moved(SketchAxis::Y, [len(0.0), len(0.0)], Formula::zero(Dimension::Angle)).into(), angle: fixture::ang(ang_) });
            let ev = fixture::run(&doc, &EvalOptions::default()); println!("   {ang_}: failures {:?}", corpus::failures(&ev));
            for (n, _) in table(&ev, r).iter().filter(|(n, _)| n.kind == EntityKind::Face && format!("{:?}", n.path).contains("RevolveCap")) { println!("     x0={:.3} {:?} | {}", face_x(&doc, r, n), n.path, editor_core::test_support::said_text(&doc.spoken_name(n))); }
        }
    });
}

fn memo() {
    guard("two shells of one word, each opened at another letter", || {
        let (doc, p, e) = sketch("memo", vec![rect(0.0, 1.0, 0.0, 1.0), rect(2.0, 5.0, 0.0, 3.0)]);
        let i = ids(&doc, p);
        let (doc, a) = insert(doc, Node::shell(e, len(0.1), vec![cap(e, CapEnd::End, i[0][0])]));
        let (doc, b) = insert(doc, Node::shell(e, len(0.1), vec![cap(e, CapEnd::End, i[1][0])]));
        let ev = fixture::run(&doc, &EvalOptions::default()); println!("   failures {:?}", corpus::failures(&ev));
        for (n, at) in [("opened at the small letter", a), ("opened at the large letter", b)] {
            let body = corpus::body_of(&ev, at);
            let small = body.solids().map(|(k, s)| s.shells.len()).collect::<Vec<_>>();
            let v = body.faces().count();
            println!("   {n}: shells per solid {small:?}, faces {v}");
        }
    });
}

fn memo_prior() {
    guard("one shell re-opened at another letter, evaluated over the first run", || {
        let (doc, p, e) = sketch("memo2", vec![rect(0.0, 1.0, 0.0, 1.0), rect(2.0, 5.0, 0.0, 3.0)]);
        let i = ids(&doc, p);
        let (one, a) = insert(doc.clone(), Node::shell(e, len(0.1), vec![cap(e, CapEnd::End, i[0][0])]));
        let (two, b) = insert(doc, Node::shell(e, len(0.1), vec![cap(e, CapEnd::End, i[1][0])]));
        let first = fixture::run(&one, &EvalOptions::default());
        let shells = |ev: &_, at| corpus::body_of(ev, at).solids().map(|(_, s)| s.shells.len()).collect::<Vec<_>>();
        println!("   same node id {}; first {:?}; second fresh {:?}; second over the first {:?}", a == b, shells(&first, a),
            shells(&fixture::run(&two, &EvalOptions::default()), b), shells(&fixture::run_with_prior(&two, &first), b));
    });
}

fn said() {
    for d in corpus::documents() {
        let ev = fixture::run(&d.doc, &EvalOptions::default());
        let mut said = std::collections::BTreeSet::new();
        for id in d.doc.ids() { for t in fixture::tables(&ev, id) { for (n, _) in t.iter() {
            let t = editor_core::test_support::said_text(&d.doc.spoken_name(n)); if t.contains("cap over ") || t.contains("caps over ") { said.insert(t); }
        } } }
        if !said.is_empty() { println!("{}: {} names; e.g. {}", d.name, said.len(), said.iter().next().unwrap()); }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() { Some("edits") => edits(), Some("through") => through(), Some("families") => families(), Some("said") => said(), Some("memo") => { memo(); memo_prior() } Some("old") => for f in std::env::args().skip(2) { let t = std::fs::read_to_string(&f).unwrap(); println!("{f}: {}", match load(&t, tol()) { Ok(_) => "LOADED".to_string(), Err(e) => e.to_string() }); }, _ => panic!("which") }
}
