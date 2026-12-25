//! Never merge: random documents with a curved wall, one leaf each, judged
//! as `holds_one_record` judges (editor-core's flush-union rows): the node
//! stands over the box, nothing open, its record the nominal's.
#![allow(clippy::all, missing_docs)]
use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::SymbolicDials;
use editor_core::test_support::{against, evaluate};
use editor_core::{Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, Frame, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, VarDecl, VarName};
use geom_core::{Interval, Sym, Tol};
use std::collections::BTreeMap;
use std::sync::Arc;
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn n(&mut self, k: usize) -> usize { ((self.u() * k as f64) as usize).min(k - 1) }
    fn c(&mut self, lo: f64, hi: f64, short: bool) -> f64 { let x = lo + self.u() * (hi - lo); if short { (x * 1e3).round() / 1e3 } else { x } }
}
fn len(x: f64) -> Formula { Formula::literal(x, Dimension::Length).unwrap() }
fn step(doc: ProfileDoc, e: DocEdit<ProfileProgram>) -> (ProfileDoc, Option<RecipeNodeId>) { let a = doc.apply(&e, Tol::witness()).unwrap(); (a.doc, a.record.minted) }
fn insert(doc: ProfileDoc, node: editor_core::AuthoredNode) -> (ProfileDoc, RecipeNodeId) { let (d, m) = step(doc, DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }); (d, m.unwrap()) }
fn extruded(doc: ProfileDoc, l: LoopProgram<Formula>, h: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(doc, Node::Profile(ProfileProgram { loops: vec![l], ids: Vec::new(), on: None }));
    insert(doc, Node::Extrude { profile: p.into(), distance: len(h), slide: editor_core::straight() })
}
fn moving() -> Formula { Formula::named(VarName::from_static("corner"), Dimension::Length) }
fn build(r: &mut R) -> (String, f64, ProfileDoc, RecipeNodeId) {
    let short = r.n(2) == 0;
    let (kind, op) = (r.n(4), r.n(2));
    let half = 10f64.powf(-6.0 + 4.0 * r.u());
    let turn = if r.n(2) == 0 { 0.0 } else { r.c(-0.7, 0.7, short) };
    let (sin, cos) = (Formula::scalar(turn.sin()).unwrap(), Formula::scalar(turn.cos()).unwrap());
    let place = |x: Formula, y: Formula| -> [Formula; 2] {
        if turn == 0.0 { return [x, y]; }
        let t = |k: &Formula, f: &Formula| Formula::mul(k.clone(), f.clone()).unwrap();
        [Formula::sub(t(&cos, &x), t(&sin, &y)).unwrap(), Formula::add(t(&sin, &x), t(&cos, &y)).unwrap()]
    };
    let (w, d) = (r.c(1.6, 2.4, short), r.c(0.8, 1.4, short));
    let (cx, cy, rad) = (r.c(0.5, 1.1, short), if r.n(2) == 0 { r.c(0.35, 0.45, short) } else { d + r.c(-0.1, 0.1, short) }, r.c(0.12, 0.28, short));
    let (h1, h2) = (1.0, if r.n(2) == 0 { 1.0 } else { r.c(0.4, 1.6, short) });
    let value = match kind { 0 => w, 1 => cx, 2 => rad, _ => cy };
    let doc = ProfileDoc::empty_derived("curved-draw", Tol::witness());
    let def = VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: None });
    let doc = step(doc, DocEdit::DeclareVar { name: VarName::from_static("corner"), def }).0;
    let v = |k: usize, x: f64| if kind == k { moving() } else { len(x) };
    let rect = vec![place(len(0.0), len(0.0)), place(v(0, w), len(0.0)), place(v(0, w), len(d)), place(len(0.0), len(d))];
    let (doc, a) = extruded(doc, LoopProgram::polygon_expr(rect), h1);
    let (doc, b) = extruded(doc, LoopProgram::Circle { centre: place(v(1, cx), v(3, cy)), radius: v(2, rad) }, h2);
    let (doc, b) = against(doc, a, b, &Frame::translation([0.0; 3]), Tol::witness());
    let node = if op == 0 { Node::Union { members: Bodies::spelled(vec![a.into(), b.into()]) } } else { Node::Subtract { from: a.into(), tool: Bodies::spelled(vec![b.into()]) } };
    let (doc, n) = insert(doc, node);
    (format!("op{op} kind{kind} turned{} half {half:.1e}", turn != 0.0), half, doc, n)
}
fn says(half: f64, doc: &ProfileDoc, node: RecipeNodeId) -> String {
    let (tol, cancel) = (Tol::witness(), CancelToken::new());
    let w: Evaluation<f64> = evaluate(doc, None, &cancel, &EvalOptions::default(), tol);
    let Some(w) = w.usable(node).ok() else { return "NOPOINT".into() };
    let corner = doc.var_named("corner").unwrap();
    let opts = EvalOptions { param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(corner, BoxAxis::Varying { lo: -half, hi: half })])))), ..EvalOptions::default() };
    let dials = SymbolicDials::default();
    let retry = geom_core::SymRetry { bits: std::env::var("RING").ok().map(|b| b.parse().unwrap()), ..dials.retry };
    let (boxed, c) = geom_core::sym::with_session_retry(dials.budget(), dials.rules, retry, || evaluate::<Sym<Interval>>(doc, None, &cancel, &opts, tol));
    let Ok(got) = boxed.usable(node) else { return format!("REFUSED {:?} retried {}", boxed.node_error(node), c.retried).chars().take(170).collect() };
    if let Some(e) = got.escalations.first() { return format!("OPEN {:?} retried {}", e.source.predicate, c.retried); }
    let rec = |i: &mut dyn Iterator<Item = String>| i.collect::<Vec<_>>();
    let a = rec(&mut w.verdicts.iter().map(|v| format!("{:?} {:?} {:?}", v.predicate, v.sign, v.role)));
    let b = rec(&mut got.verdicts.iter().map(|v| format!("{:?} {:?} {:?}", v.predicate, v.sign, v.role)));
    if a != b { let i = a.iter().zip(&b).position(|(x, y)| x != y); return format!("PARTS retried {} at {i:?} of {} {}: point {:?} box {:?}", c.retried, a.len(), b.len(), i.map(|i| &a[i]), i.map(|i| &b[i])); }
    format!("CERTIFIES retried {}", c.retried)
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    std::panic::set_hook(Box::new(|_| {}));
    let (seed, count): (u64, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..20 { r.u(); }
    for i in 0..count {
        let (what, half, doc, node) = build(&mut r);
        let t0 = std::time::Instant::now();
        let said = std::thread::scope(|s| std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || says(half, &doc, node)).unwrap().join()).unwrap_or("PANIC".into()).replace('\n', " ");
        println!("RUN {seed} {i} {what} | leaf={said} | secs {:.3}", t0.elapsed().as_secs_f64());
    }
}
