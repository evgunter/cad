//! The red census row's document: a loft placed twice in one place, each finding printed.
#![allow(warnings, clippy::all)]
#[path = "../../../../crates/editor-core/tests/fixture/mod.rs"]
mod fixture;
mod corpus {
    use editor_core::{BooleanValue, Evaluation, RecipeNodeId, ValuePayload};
    use topo::Body;
    pub fn body_of<T: geom_core::Decide + topo::AtRestPolicy>(ev: &Evaluation<T>, id: RecipeNodeId) -> Body<T> { panic!() }
}
#[path = "../../../../crates/editor-core/tests/eval10_section_reads_the_nominal.rs"]
mod eval10;
use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::test_support::evaluate;
use editor_core::*;
use geom_core::{Decide, Interval, Sym, Tol};
use topo::{EdgeKey, ValidationError};
fn say<T: Decide + topo::AtRestPolicy + std::fmt::Debug>(tag: &str, doc: &ProfileDoc, ev: &Evaluation<T>) {
    let p = product_recorded(doc, ev, Tol::witness()).expect("gathers");
    let mut n = std::collections::BTreeMap::new();
    for e in &p.census {
        let s = format!("{e:?}");
        let k: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
        *n.entry(k).or_insert(0) += 1;
        println!("{tag} {}", s.chars().take(1500).collect::<String>().replace('\n', " "));
    }
    println!("{tag} COUNT {} {n:?}", p.census.len());
}
/// The loft with its lower section's top side slanted, from `(p, 1 + slant p)` to `(0, 1)`.
fn slanted(slant: f64) -> (ProfileDoc, RecipeNodeId) {
    use editor_core::{ProgramStep as P, ProgramTarget as G};
    let (doc, _) = eval10::square_loft_doc(0.5);
    let name = VarName::new("p").unwrap();
    let doc0 = ProfileDoc::empty_derived("slanted", Tol::witness());
    let mut r = fixture::Recorder::new();
    r.push(DocEdit::DeclareVar { name: name.clone(), def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.5)) });
    let x = || Formula::named(name.clone(), Dimension::Length);
    let y = Formula::add(fixture::len(1.0), Formula::mul(fixture::scl(slant), x()).unwrap()).unwrap();
    let l = fixture::len;
    let sec = |w: Formula, h: Formula| Node::Profile(ProfileProgram { loops: vec![LoopProgram::Chain(vec![
        P::At([l(0.), l(0.)]), P::LineTo(G::Point([w.clone(), l(0.)])), P::LineTo(G::Point([w, h])), P::LineTo(G::Point([l(0.), l(1.)])), P::LineTo(G::Start)])], ids: Vec::new(), on: None });
    let a = r.insert(sec(x(), y));
    let b = r.insert(sec(l(1.0), l(1.0 + slant)));
    let loft = r.insert(Node::Loft { first: a.into(), then: vec![LoftSection { id: None, profile: b.into(), station: vec![StationMove::Slide { along: Axis3::Z, by: l(1.0) }] }], v_degree: Formula::count(1), first_id: None });
    (r.doc, loft)
}
fn main() {
    let half: f64 = std::env::args().nth(1).map_or(0.01, |s| s.parse().unwrap());
    let slant: f64 = std::env::args().nth(2).map_or(0.0, |s| s.parse().unwrap());
    let (doc, loft) = if slant == 0.0 { eval10::square_loft_doc(0.5) } else { slanted(slant) };
    let (doc, _) = fixture::place(doc, loft);
    let (doc, _) = fixture::place(doc, loft);
    let nominal: Evaluation<f64> = evaluate(&doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
    say("F64", &doc, &nominal);
    let axes = std::collections::BTreeMap::from([(eval10::var(&doc), BoxAxis::Varying { lo: -half, hi: half })]);
    let opts = EvalOptions { param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))), ..EvalOptions::default() };
    fixture::in_session(|| {
        let b: Evaluation<Sym<Interval>> = evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
        say("BOX", &doc, &b);
    });
}
