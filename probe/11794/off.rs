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
fn doc(nominal: f64, (lo, hi): (f64, f64), op: &str, z: f64) -> ProfileDoc {
    let name = || VarName::from_static("w");
    let d = ProfileDoc::empty_derived("post-on-an-edge", Tol::witness());
    let (d, _) = step(d, DocEdit::DeclareVar { name: name(), def: VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value: nominal, display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(Distribution::Uniform { lo, hi }) }) });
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
fn main() {
    for (lo, hi) in [(-1e-4, 1e-4), (-1e-4, 1.1e-4), (-0.5e-4, 1.5e-4), (0.0, 2e-4), (-1e-8, 1e-8), (0.0, 2e-8)] {
        let d = doc(0.400_000_003, (lo, hi), "union", -0.5);
        let v = drive(&d, &analyzed_box(&d, &AnalysisPolicy::default()), &DriveConfig { max_leaves: 32, ..DriveConfig::default() }, &Stop::default(), Tol::witness()).unwrap();
        let mut why = std::collections::BTreeMap::new();
        for l in v.refused() { let r = format!("{:?}", l.reason); let r = r.split("flip: ").nth(1).map(|x| format!("{:.110}", x)).unwrap_or(format!("{r:.40}")); *why.entry(r).or_insert(0) += 1; }
        println!("[{lo:e}, {hi:e}]: {} certified, mass {:?}; refused {why:?}", v.certified().len(), v.accounting().certified);
    }
}
