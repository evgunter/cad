#![allow(dead_code, unused_imports, clippy::all)]
#[path = "../../../wdoc/crates/editor-core/tests/fixture/mod.rs"]
mod fixture;
#[path = "../../../wdoc/crates/editor-core/tests/corpus/mod.rs"]
mod corpus;
use corpus::PlacePart as _;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{Bodies, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, VarName};
use fixture::{Recorder, len, square};
use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};

fn extruded(r: &mut Recorder, loops: Vec<LoopProgram<Formula>>) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram { loops: loops.into_iter().map(Into::into).collect(), ids: Vec::new(), on: None }));
    r.insert(Node::Extrude { profile: profile.into(), distance: len(0.01), slide: editor_core::straight() })
}
#[derive(Clone, Copy)]
struct Case { what: &'static str, clear: f64, at: f64, lo: f64, hi: f64, along: usize, tilt: f64, union: bool }
fn doc(c: Case) -> ProfileDoc {
    let mut r = Recorder::new();
    let aside = VarName::from_static("aside");
    r.push(DocEdit::DeclareVar { name: aside.clone(), def: editor_core::VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value: c.at, display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(editor_core::Distribution::Uniform { lo: c.lo, hi: c.hi }) }) });
    let round = |x: Formula, y: Formula, radius: f64| LoopProgram::Circle { centre: [x, y], radius: len(radius) };
    let ring = extruded(&mut r, vec![round(len(0.0), len(0.0), 0.75), round(len(0.0), len(0.0), 0.25)]);
    let a = || Formula::named(aside.clone(), Dimension::Length);
    let (x, y) = match c.along { 0 => (a(), len(0.0)), 1 => (len(0.0), a()), _ => (a(), a()) };
    let pin = extruded(&mut r, vec![round(x, y, 0.25 - c.clear)]);
    let axis = UnitVec3::new(Vec3::new(1.0, 0.3, 0.0), geom_core::test_support::StandIn::Reading, Band::linear(Tol::witness()).unwrap()).unwrap();
    let m = RigidMotion::rotation_about_axis(Point3::origin(), axis, c.tilt).unwrap().translated(Vec3::new(0.0, 0.0, 0.002)).unwrap();
    let pin = if c.tilt == 0.0 { r.against(ring, pin, &editor_core::test_support::shift([0.0, 0.0, 0.002])) } else { r.against(ring, pin, &m) };
    let both = r.insert(Node::Assemble { members: Bodies::spelled(vec![ring.into(), pin.into()]) });
    let both = r.place_part(both);
    if c.union {
        let block = extruded(&mut r, vec![LoopProgram::polygon(square(0.0, 0.0, 0.005)).unwrap()]);
        let block = r.in_world(block, &editor_core::test_support::shift([2.0, 0.0, 0.0]));
        r.insert(Node::Union { members: Bodies::spelled(vec![both.into(), block.into()]) });
    }
    r.doc
}

fn main() {
    use editor_core::{CancelToken, EvalOptions, Evaluation, analysis::{BoxAxis, ParamBox}, evaluate, drive::SymbolicDials};
    use geom_core::{Interval, Sym};
    let b = Case { what: "", clear: 5e-4, at: 0.0, lo: -1e-4, hi: 1e-4, along: 1, tilt: 0.0, union: true };
    for (clear, lo, hi, along) in [(5e-4, -1e-4, 1e-4, 1), (5e-4, -1e-4, 1e-4, 0), (5e-4, -1e-6, 1e-6, 1), (5e-4, 1e-5, 1e-4, 1), (5e-4, 0.0, 0.0, 1), (1e-2, -2.5e-4, 2.5e-4, 1)] { for mode in [0u8, 8] {
        topo::hunt11902::MODE.store(mode, std::sync::atomic::Ordering::Relaxed);
        let d = doc(Case { clear, along, ..b });
        let var = d.var_named("aside").unwrap();
        let axes = std::collections::BTreeMap::from([(var, BoxAxis::Varying { lo, hi })]);
        let opts = EvalOptions { param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))), ..EvalOptions::default() };
        let dials = SymbolicDials::default();
        let t = std::time::Instant::now();
        let out = geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
            let ev: Evaluation<Sym<Interval>> = evaluate(&d, None, &CancelToken::new(), &opts, Tol::witness()).expect("evaluates");
            let mut open = Vec::new();
            for (k, id) in d.ids().into_iter().enumerate() {
                match ev.stand(id) { Ok(stand) => for e in stand.escalations().iter() { open.push(format!("node {k} {}: {} {:?} final {}", format!("{:?}", d.node(id)).chars().take(14).collect::<String>(), e.source.predicate, e.source.margin, e.source.terminal_sliver)); }, Err(e) => open.push(format!("node {k} {}", format!("{e:?}").chars().take(200).collect::<String>())) }
            }
            open
        }).0;
        println!("clear {clear:e} [{lo:e}, {hi:e}] along {along} {}: {} open ({:.1}s)", if mode == 0 { "head" } else { "main" }, out.len(), t.elapsed().as_secs_f64());
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for o in out { *seen.entry(o).or_default() += 1; }
        for (o, n) in seen.iter().take(12) { println!("   {n} x {}", o.chars().take(260).collect::<String>()); }
    } }
}
