#![allow(warnings, clippy::all)]
#[path = "/home/user/growhole/fix/crates/editor-core/tests/fixture/mod.rs"]
mod fixture;
mod corpus { use editor_core::{Evaluation, RecipeNodeId}; use topo::Body; pub fn body_of<T: geom_core::Decide + topo::AtRestPolicy>(_: &Evaluation<T>, _: RecipeNodeId) -> Body<T> { panic!() } }
use fixture::{Recorder, len};
use editor_core::{*, analysis::{AnalysisPolicy, analyzed_box}, drive::{DriveConfig, drive}};
use geom_core::Tol;
fn main() { std::thread::Builder::new().stack_size(512<<20).spawn(go).unwrap().join().unwrap() }
type C = (f64, bool);
fn go() {
  let k = |x: f64| (x, false); let s = |x: f64| (x, true);
  // which coordinate moves
  let t1 = [k(1.0), k(0.0)]; let t2 = [k(2.5), k(0.0)];
  let tri = |a: [C; 2], b: [C; 2], c: [C; 2]| vec![a, b, c];
  let docs: Vec<(&str, [Vec<[C; 2]>; 2])> = vec![
    ("far corner of one", [tri(t1, [k(1.5), s(1.0)], [k(0.5), k(1.0)]), tri(t2, [k(3.0), k(1.0)], [k(2.0), k(1.0)])]),
    ("one hole along the side", [tri([s(1.0), k(0.0)], [s(1.5), k(1.0)], [s(0.5), k(1.0)]), tri(t2, [k(3.0), k(1.0)], [k(2.0), k(1.0)])]),
    ("both holes along the side", [tri([s(1.0), k(0.0)], [s(1.5), k(1.0)], [s(0.5), k(1.0)]), tri([s(2.5), k(0.0)], [s(3.0), k(1.0)], [s(2.0), k(1.0)])]),
    ("the square's far side", [tri(t1, [k(1.5), k(1.0)], [k(0.5), k(1.0)]), tri(t2, [k(3.0), k(1.0)], [k(2.0), k(1.0)])]),
  ];
  for swap in [false, true] { for (name, holes) in docs.clone() { for turn in 0..3 { for flip in [false, true] { for half in [1e-6, 1e-3] {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar { name: VarName::from_static("s"), def: VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value: 0.0, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: Some(Distribution::Uniform { lo: -half, hi: half }) }) });
    let f = |(x, m): C| if m { Formula::add(len(x), Formula::named(VarName::from_static("s"), Dimension::Length)).unwrap() } else { len(x) };
    let sq = |x: f64, y: f64, w: f64, far: C| LoopProgram::polygon_expr([[len(x), len(y)], [len(x + w), len(y)], [len(x + w), f(far)], [len(x), f(far)]]);
    let mut holes = holes.clone(); if swap { holes.reverse(); }
    let mut ex = |r: &mut Recorder, l: LoopProgram<Formula>, d: Formula| { let p = r.insert(Node::Profile(ProfileProgram { loops: vec![LoopEntry::Drawn(l)], ids: vec![], on: None })); r.insert(Node::Extrude { profile: p.into(), distance: d, slide: straight() }) };
    let up = |z: f64| geom_core::RigidMotion::translation(geom_core::Vec3::new(0.0, 0.0, z)).unwrap();
    let a = ex(&mut r, sq(0.0, 0.0, 4.0, if name.starts_with("the square") { s(4.0) } else { k(4.0) }), len(1.0));
    let mut b = ex(&mut r, sq(-1.0, -1.0, 6.0, k(5.0)), len(1.0)); b = r.against(a, b, &up(0.0));
    for hole in &holes { let mut h: Vec<[Formula; 2]> = hole.iter().map(|c| [f(c[0]), f(c[1])]).collect(); h.rotate_left(turn); let h: [[Formula; 2]; 3] = h.try_into().unwrap();
      let t = ex(&mut r, LoopProgram::polygon_expr(h), len(3.0)); let t = r.against(a, t, &up(-1.0)); b = r.insert(Node::Subtract { from: b.into(), tool: t.into() }); }
    let (x, y) = if flip { (b, a) } else { (a, b) };
    let m = Bodies::spelled([x, y].map(|n| BodyRead::plain(Operand::output(n, 0))).into());
    let n = r.insert(Node::Intersect { members: m });
    let ev = editor_core::test_support::evaluate::<f64>(&r.doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
    let nominal = if ev.value(n).is_some() { "builds".to_string() } else { format!("FAILS {:?}", ev.node_error(n).map(|e| format!("{:?}", e.kind).chars().take(90).collect::<String>())) };
    let doc = r.doc.clone();
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let a = analyzed_box(&doc, &AnalysisPolicy::default()); let d = drive(&doc, &a, &DriveConfig { max_leaves: 4, ..DriveConfig::default() }, &Stop::default(), Tol::witness()).expect("runs"); let mut k: Vec<String> = d.refused().iter().map(|l| format!("{:?}", l.reason).chars().take(330).collect()).collect(); k.sort(); k.dedup(); format!("certified {} of {} {k:?}", d.certified().len(), d.certified().len() + d.refused().len()) })).unwrap_or_else(|_| "PANIC".into());
    println!("{}{name}/{turn}/{flip}/{half:e} | {nominal} | {}", if swap { "SWAP " } else { "" }, out.chars().take(500).collect::<String>());
  } } } } }
}
