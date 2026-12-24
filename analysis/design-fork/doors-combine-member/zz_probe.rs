//! probe
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::common::{self, len, session_insert};
use pncad::document::{BodyRead, Doc, Formula, Operand, RecipeNodeId};
use pncad::prelude::StableName;
use pncad::geom_core::Tol;
use viewer::session::{BooleanSpec, DocSession, PatternRuleSpec, SessionOp};

const A: [f64; 3] = [0.04, 0.02, 0.01];
const B: [f64; 3] = [0.02, 0.01, 0.006];

fn member(p: RecipeNodeId, k: i64) -> BodyRead<Formula> {
    BodyRead::indexed(Operand::Node(p), vec![Formula::count(k)])
}
fn show(s: &mut DocSession, what: &str) {
    s.pump();
    let doc = s.committed_doc().clone();
    println!("==== {what}");
    for id in doc.ids() {
        println!("  {id}: {}", format!("{:?}", doc.node(id).unwrap()).chars().take(170).collect::<String>());
    }
    let pic = viewer::world::Picture::of(&doc, &s.run_standing());
    for d in &pic.drawn { println!("  DRAWN {} {:?} within {:?}", d.node, d.covers, d.within); }
    for d in &pic.product { println!("  PRODUCT {} {:?} within {:?}", d.node, d.covers, d.within); }
    println!("  slot {:?}", doc.product());
}
fn pattern(s: &mut DocSession, input: RecipeNodeId) -> RecipeNodeId {
    session_insert(s, SessionOp::AddPattern { input: input.into(), count: 3,
        rule: PatternRuleSpec::Linear { direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X), spacing: len(A[0]*2.0) } })
}
/// Pattern of a world copy the product reads, with a second world body B.
fn start(second_in_product: bool) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let tol = Tol::witness();
    let mut s = common::inline_without_door(Doc::empty_derived("zz-probe", tol), tol);
    let a = common::xy_box_in(&mut s, A);
    let (mut s, copy) = common::world_copy_in(&s, a, tol);
    if second_in_product {
        let d = common::xy_box_in(&mut s, B);
        s.pump();
        let o = s.perform(SessionOp::AddToProduct { node: d, body: None });
        assert!(o.refusal.is_none(), "{:?}", o.refusal);
        s.pump();
    }
    let p = pattern(&mut s, copy);
    let b = common::xy_box_in(&mut s, B);
    s.pump();
    (s, p, b)
}
fn combine(s: &mut DocSession, spec: BooleanSpec, what: &str) {
    s.pump();
    let offer = s.combine_offer(&spec);
    match offer.op {
        Err(r) => { println!("==== {what}: OFFER HELD {r}"); }
        Ok(op) => { let o = s.perform(op); println!("==== {what}: refusal {:?}", o.refusal); show(s, what); }
    }
}
#[test]
fn zz_whole() { for two in [false, true] { let (mut s,p,b)=start(two); show(&mut s,"before"); combine(&mut s, BooleanSpec::Union(vec![p.into(), b.into()]), &format!("whole two={two}")); } }
#[test]
fn zz_member() { for two in [false, true] { let (mut s,p,b)=start(two); combine(&mut s, BooleanSpec::Union(vec![member(p,0), b.into()]), &format!("member two={two}")); } }
#[test]
fn zz_fillet() { for two in [false, true] { let (mut s,p,_)=start(two);
    let e: Vec<StableName> = pncad::select::all_edges(s.evaluation().unwrap(), p).into_iter().filter(|n| format!("{n:?}").contains("Member")).collect();
    println!("edges {}: {:?}", e.len(), e.first());
    let o = s.perform(SessionOp::AddFillet { target: p, radius: len(0.001), selection: vec![e[0].clone()] });
    println!("fillet two={two} refusal {:?}", o.refusal); show(&mut s, "fillet of one member"); } }
/// A family in its own space, copied into the world member by member.
#[test]
fn zz_copied() {
    let tol = Tol::witness();
    let mut s = common::inline_without_door(Doc::empty_derived("zz-probe", tol), tol);
    let a = common::xy_box_in(&mut s, A);
    let p = pattern(&mut s, a);
    s.pump();
    let o = s.perform(SessionOp::AddToProduct { node: p, body: None });
    println!("add {:?} made {:?}", o.refusal, o.made);
    show(&mut s, "pattern added to the product");
    let b = common::xy_box_in(&mut s, B);
    let doc = s.committed_doc().clone();
    println!("seen {} copies {:?}", viewer::world::is_seen(&doc, p), doc.placements_of(p));
    combine(&mut s, BooleanSpec::Union(vec![member(p,0), b.into()]), "member of the original");
    let q = doc.placements_of(p);
    if let Some(&q) = q.first() {
        let mut s2 = common::inline_without_door(doc.clone(), tol);
        s2.pump();
        combine(&mut s2, BooleanSpec::Union(vec![member(q,0), b.into()]), "member of the copy");
    }
}
/// A product listing two members written out, then another body added to it.
#[test]
fn zz_written_out_then_add() {
    let tol = Tol::witness();
    let (s, p, b) = start(false);
    let doc = s.committed_doc().clone();
    let (doc, l) = common::inserted(&doc, pncad::document::Node::Assemble { members: pncad::document::Bodies::spelled(vec![member(p,1), member(p,2)]) }, tol);
    let doc = pncad::document::apply(&doc, &pncad::document::DocEdit::SetProduct { product: Some(l.into()) }, tol).expect("product").doc;
    let mut s = common::inline_without_door(doc, tol);
    show(&mut s, "product lists members 1 and 2");
    let o = s.perform(SessionOp::AddToProduct { node: b, body: None });
    println!("add {:?}", o.refusal);
    show(&mut s, "another body added");
}
/// A family placed again member by member, Q[k] = place(F[k]).
#[test]
fn zz_family_copied() {
    let tol = Tol::witness();
    let mut s = common::inline_without_door(Doc::empty_derived("zz-probe", tol), tol);
    let a = common::xy_box_in(&mut s, A);
    let f = pattern(&mut s, a);
    let (doc, q) = crate::fixture::family_of_members(s.committed_doc().clone(), f, vec![(pncad::document::Coord::slide(pncad::document::TargetAxis::Y), len(0.06))]);
    let mut base = common::inline_without_door(doc, tol);
    let b = common::xy_box_in(&mut base, B);
    println!("F={f} Q={q} seen(F)={} seen(Q)={}", viewer::world::is_seen(base.committed_doc(), f), viewer::world::is_seen(base.committed_doc(), q));
    show(&mut base, "before");
    for (n, what) in [(q, "member of the copy"), (f, "member of the original")] {
        let mut s2 = common::inline_without_door(base.committed_doc().clone(), tol);
        combine(&mut s2, BooleanSpec::Union(vec![member(n,0), b.into()]), what);
    }
}
