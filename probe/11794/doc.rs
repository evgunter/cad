//! A plate and a post whose corner stands on the plate's edge, its side a hair
//! off square and toleranced, through `editor_core::drive`.
use editor_core::analysis::{analyzed_box, AnalysisPolicy};
use editor_core::drive::{drive, DriveConfig};
use editor_core::test_support::len;
use editor_core::*;
use geom_core::Tol;

fn step(doc: ProfileDoc, e: DocEdit<ProfileProgram>) -> (ProfileDoc, Option<RecipeNodeId>) {
    let a = doc.apply(&e, Tol::witness()).unwrap();
    (a.doc, a.record.minted)
}
fn insert(doc: ProfileDoc, node: AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let (d, m) = step(doc, DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() });
    (d, m.unwrap())
}
fn prism(doc: ProfileDoc, outline: Vec<[Formula; 2]>, h: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = insert(doc, Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon_expr(outline).into()], ids: Vec::new(), on: None }));
    insert(doc, Node::Extrude { profile: p.into(), distance: len(h), slide: straight() })
}
fn doc(nominal: f64, half: f64, op: &str, z: f64) -> ProfileDoc {
    let name = || VarName::from_static("w");
    let d = ProfileDoc::empty_derived("post-on-an-edge", Tol::witness());
    let (d, _) = step(d, DocEdit::DeclareVar { name: name(), def: VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value: nominal, display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(Distribution::Uniform { lo: -half, hi: half }) }) });
    let pts = |p: &[(f64, f64)]| p.iter().map(|&(x, y)| [len(x), len(y)]).collect::<Vec<_>>();
    let (d, plate) = prism(d, pts(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), 0.5);
    let mut post = pts(&[(0.4, 0.0), (0.7, 0.35), (0.6, 0.6), (0.4, 0.5)]);
    post[3][0] = Formula::named(name(), Dimension::Length);
    let (d, post) = prism(d, post, 1.0);
    let motion = editor_core::test_support::shift([0.0, 0.0, z]);
    let (d, plate) = editor_core::test_support::against(d, post, plate, &motion, Tol::witness());
    let members = Bodies::spelled(vec![plate.into(), post.into()]);
    let node = if op == "and" { Node::Intersect { members } } else { Node::Union { members } };
    insert(d, node).0
}
/// The triangle post through the plate, the pose whose box keeps a cut its nominal moves.
fn through(nominal: f64, half: f64, op: &str) -> ProfileDoc {
    let name = || VarName::from_static("w");
    let d = ProfileDoc::empty_derived("post-through-an-edge", Tol::witness());
    let (d, _) = step(d, DocEdit::DeclareVar { name: name(), def: VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value: nominal, display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(Distribution::Uniform { lo: -half, hi: half }) }) });
    let pts = |p: &[(f64, f64)]| p.iter().map(|&(x, y)| [len(x), len(y)]).collect::<Vec<_>>();
    let (d, plate) = prism(d, pts(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), 0.5);
    let mut post = pts(&[(0.346, 0.0), (0.589, 0.31), (0.346, 0.452)]);
    post[2][0] = Formula::named(name(), Dimension::Length);
    let (d, post) = prism(d, post, 1.3);
    let motion = editor_core::test_support::shift([0.0, 0.0, 0.3]);
    let (d, plate) = editor_core::test_support::against(d, post, plate, &motion, Tol::witness());
    let members = Bodies::spelled(vec![plate.into(), post.into()]);
    let node = if op == "and" { Node::Intersect { members } } else { Node::Union { members } };
    insert(d, node).0
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    #[cfg(feature = "toggle")]
    topo::PROBE_MODE.store(a[1].parse().unwrap(), std::sync::atomic::Ordering::Relaxed);
    let leaves: usize = a[2].parse().unwrap();
    if a[3] == "through" {
        for (nominal, half) in [(0.346_000_002_7, 1.3e-9), (0.346_000_002_7, 1.2e-9), (0.346_000_002_7, 1e-10), (0.346_000_002_7, 1e-6)] {
            let d = through(nominal, half, &a[4]);
            let v = drive(&d, &analyzed_box(&d, &AnalysisPolicy::default()), &DriveConfig { max_leaves: leaves, ..DriveConfig::default() }, &Stop::default(), Tol::witness()).unwrap();
            println!("{} w={nominal} ± {half:e}: {} certified, {} refused; {:?}", a[4], v.certified().len(), v.refused().len(), v.accounting());
            for l in v.refused().iter().take(1) { println!("     {:.420}", format!("{:?}", l.reason)); }
        }
        return;
    }
    for op in [a[4].as_str()] { for (nominal, half) in [(0.4, 1e-4), (0.400_000_003, 1e-8), (0.400_000_003, 1e-4), (0.41, 1e-4)] {
        let d = doc(nominal, half, op, a[3].parse().unwrap());
        let t = std::time::Instant::now();
        let v = drive(&d, &analyzed_box(&d, &AnalysisPolicy::default()),
            &DriveConfig { max_leaves: leaves, ..DriveConfig::default() }, &Stop::default(), Tol::witness());
        match v {
            Err(e) => println!("{op} w={nominal} ± {half:e}: drive refuses {:.200}", format!("{e:?}")),
            Ok(v) => {
                let mut why = std::collections::BTreeMap::new();
                for l in v.refused() { *why.entry(format!("{:.90}", format!("{:?}", l.reason))).or_insert(0) += 1; }
                println!("{op} w={nominal} ± {half:e}: {} certified, {} refused {why:?}; mass {:?} [{:.1?}]", v.certified().len(), v.refused().len(), v.accounting(), t.elapsed());
            }
        }
    }}
}
