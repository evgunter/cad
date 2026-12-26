//! The least document over a box of one length: step's foot, groove's place, groove's apex height.
#![allow(warnings)]
#[path = "/home/user/cad/crates/editor-core/tests/fixture/mod.rs"]
mod fixture;
mod corpus { use editor_core::{Evaluation, RecipeNodeId}; use topo::Body; pub fn body_of<T: geom_core::Decide + topo::AtRestPolicy>(_: &Evaluation<T>, _: RecipeNodeId) -> Body<T> { panic!() } }
use fixture::{Recorder, len};
use editor_core::{*, analysis::{AnalysisPolicy, analyzed_box}, drive::{DriveConfig, drive}};
use geom_core::Tol;
fn s(base: f64) -> Formula { Formula::add(len(base), Formula::named(VarName::from_static("s"), Dimension::Length)).unwrap() }
fn main() { std::thread::Builder::new().stack_size(512<<20).spawn(go).unwrap().join().unwrap() }
fn go() {
  let want: Vec<String> = std::env::args().skip(1).collect();
  for what in ["foot", "outer", "place", "apex", "none"] { for (cut, y) in [("over all", (-1.0, 6.0)), ("over the block", (0.0, 4.0))] { for half in [1e-3, 1e-6] {
    let tag = format!("{what}/{cut}/{half:e}"); if !want.is_empty() && !want.iter().any(|w| tag.contains(w.as_str())) { continue }
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar { name: VarName::from_static("s"), def: VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value: 0.0, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: Some(Distribution::Uniform { lo: -half, hi: half }) }) });
    let v = |is: &str, b: f64| if is == what { s(b) } else { len(b) };
    // "none": no groove reaches the trim, a control (apex at 0.8), the step's foot boxed
    let foot = |z: f64| [if what == "none" { s(4.0) } else { v("foot", 4.0) }, len(z)];
    let h = if what == "none" { len(0.8) } else { v("apex", 1.0) };
    let bar = LoopProgram::polygon_expr([[len(0.0), len(0.0)], [len(1.5), len(0.0)], [v("place", 2.0), h], [len(2.5), len(0.0)], [v("outer", 5.0), len(0.0)], [v("outer", 5.0), len(1.0)], foot(1.0), foot(1.5), [len(0.0), len(1.5)]]);
    let tool_end = if cut == "over the block" && what == "foot" { s(4.0) } else { len(y.1) };
    let tool = LoopProgram::polygon_expr([[len(y.0), len(1.0)], [tool_end.clone(), len(1.0)], [tool_end, len(3.0)], [len(y.0), len(3.0)]]);
    let mut ex = |r: &mut Recorder, l: LoopProgram<Formula>, d: f64| { let p = r.insert(Node::Profile(ProfileProgram { loops: vec![l.into()], ids: vec![], on: None })); r.insert(Node::Extrude { profile: p.into(), distance: len(d), slide: straight() }) };
    let bar = ex(&mut r, bar, 2.0); let tool = ex(&mut r, tool, 4.0);
    let tool = r.against(bar, tool, &Frame::translation([0.0, 0.0, -1.0]));
    let cutn = r.insert(Node::Subtract { from: bar.into(), tool: tool.into() });
    let ev = editor_core::test_support::evaluate::<f64>(&r.doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
    let nominal = if ev.value(cutn).is_some() { "builds".to_string() } else { format!("FAILS {:?}", ev.node_error(cutn).map(|e| format!("{:?}", e.kind).chars().take(160).collect::<String>())) };
    let t0 = std::time::Instant::now();
    let doc = r.doc.clone();
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let a = analyzed_box(&doc, &AnalysisPolicy::default()); let d = drive(&doc, &a, &DriveConfig { max_leaves: 8, ..DriveConfig::default() }, &Stop::default(), Tol::witness()).expect("runs"); let mut k = std::collections::BTreeMap::<String, usize>::new(); for l in d.refused() { *k.entry(format!("{:?}", l.reason).chars().take(420).collect()).or_default() += 1 } format!("certified {} {k:#?}", d.receipt().certified) }));
    let out = out.unwrap_or_else(|_| "PANIC".into());
    println!("== {tag} nominal {nominal} in {:.1?}\n   {}", t0.elapsed(), out.chars().take(1500).collect::<String>());
  } } }
}
