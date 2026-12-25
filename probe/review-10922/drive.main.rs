#![allow(dead_code, unused, clippy::all)]
#[path = "/home/user/rev-new/crates/editor-core/tests/corpus/mod.rs"]
mod corpus;
#[path = "/home/user/rev-new/crates/editor-core/tests/fixture/mod.rs"]
mod fixture;
use crate::fixture::{Recorder, len};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::*;
use geom_core::Tol;
const EPS: f64 = 1e-9;
/// A triangular prism, and beside its cut a V standing on a level-ish edge
/// `x` from 0.5 to 0.9 at `y` 0.8: the edge's near end `near` ε over the
/// plane of the prism's top, its far end from `lo` to `hi`.
fn run(near: f64, (lo, hi): (f64, f64), depth: u32) {
    let mut r = Recorder::new();
    let up = 2f64.sqrt() * EPS;
    let slid = || VarName::from_static("slid");
    r.push(DocEdit::DeclareVar { name: slid(), def: VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value: 1.0 + 0.5 * (lo + hi) * up,
        display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(Distribution::Uniform { lo: -0.5 * (hi - lo) * up, hi: 0.5 * (hi - lo) * up }) }) });
    let mut solid = |r: &mut Recorder, outline, by: f64, at: [f64; 3], turned: bool| {
        let profile = r.insert(Node::Profile(ProfileProgram { loops: vec![outline], ids: Vec::new(), on: None }));
        let s = r.insert(Node::Extrude { profile: profile.into(), distance: len(by), slide: editor_core::straight() });
        let turns = [(TargetAxis::X, Formula::turn_over(8).unwrap())];
        r.in_world_by(s, fixture::turned_to(at, &turns[..usize::from(turned)]))
    };
    let cut = solid(&mut r, LoopProgram::polygon(vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]).unwrap(), 1.0, [0.0; 3], false);
    let far = Formula::named(slid(), Dimension::Length);
    let v = LoopProgram::polygon_expr([
        [len(0.5), len(1.0 + near * up)], [len(0.9), far], [len(0.9), len(1.3)], [len(0.5), len(1.3)]]);
    // The profile's y is 1 on the edge, which an eighth turn lifts by 1/sqrt 2.
    let s = 0.5f64.sqrt();
    let v = solid(&mut r, v, 0.2, [0.0, 0.8 - s, 1.0 - s], true);
    let both = r.insert(Node::Assemble { members: Bodies::spelled(vec![cut.into(), v.into()]) });
    r.insert(Node::Union { members: Bodies::spelled(vec![both.into()]) });
    let v = drive(&r.doc, &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &DriveConfig { max_depth: depth, max_leaves: 64, ..DriveConfig::default() },
        &editor_core::Stop::default(), Tol::witness());
    match v { Err(e) => println!("near {near} far {lo}..{hi}: {e:?}"),
      Ok(v) => { println!("near {near} far {lo}..{hi}: certified {:?} {:?}", v.accounting().certified, v.receipt());
        for l in v.refused().iter().take(3) { println!("    {}", format!("{:?}", l.reason).chars().take(420).collect::<String>()); } } }
}
fn main() {
    for (near, far) in [(5.5, (-4.0, 0.5)), (5.5, (-0.9, 0.5)), (5.5, (-4.0, -0.5)), (5.5, (-0.9, -0.5)), (5.5, (-2.4, 1.9)), (5.5, (-3.4, 2.0)), (50.0, (31.0, 60.0)), (5.0, (31.0, 60.0))] {
        run(near, far, 6);
    }
}
