use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::test_support::{ang, len};
use editor_core::{Distribution, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, UnitSym, VarName};
use geom_core::Tol;

fn step(doc: ProfileDoc, edit: DocEdit<ProfileProgram>) -> (ProfileDoc, Option<editor_core::RecipeNodeId>) {
    let out = doc.apply(&edit, Tol::witness()).expect("the edit applies");
    (out.doc, out.record.minted)
}
/// A polygon prism cut by a plane through mid-height, turned `a` about y then `b` about x, its height `cut` ± half.
fn cut(poly: &[(f64, f64)], (a, b): (f64, f64), at: f64, half: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("a-cut", Tol::witness());
    let name = VarName::from_static("cut");
    let (doc, _) = step(doc, DocEdit::DeclareVar { name: name.clone(), def: editor_core::VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value: at, display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(Distribution::Uniform { lo: -half, hi: half }) }) });
    let (doc, p) = step(doc, DocEdit::InsertNode { fresh: Vec::new(), node: Box::new(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon_expr(poly.iter().map(|&(x, y)| [len(x), len(y)]))], ids: Vec::new(), on: None })) });
    let (doc, stock) = step(doc, DocEdit::InsertNode { fresh: Vec::new(), node: Box::new(Node::Extrude { profile: p.unwrap().into(), distance: len(1.0) }) });
    let stock = stock.unwrap();
    let own = editor_core::test_support::frame_on(&doc, &Operand::from(stock), &editor_core::Frame::IDENTITY, Tol::witness());
    let pose = |def| Operand::Pose(Box::new(def));
    let slid = pose(PoseDef::Slide { pose: RoleRead::plain(own.clone()), along: RoleRead::through(own, PoseRole::Z), by: Formula::named(name, Dimension::Length) });
    let t1 = pose(PoseDef::Spin { pose: RoleRead::plain(slid.clone()), about: RoleRead::through(slid, PoseRole::Y), by: ang(a) });
    let t2 = if b == 0.0 { t1 } else { pose(PoseDef::Spin { pose: RoleRead::plain(t1.clone()), about: RoleRead::through(t1, PoseRole::X), by: ang(b) }) };
    let (doc, _) = step(doc, DocEdit::InsertNode { fresh: Vec::new(), node: Box::new(Node::Split { target: stock.into(), tool: RoleRead::through(t2, PoseRole::Xy) }) });
    doc
}
fn answer(doc: &ProfileDoc, mode: u8, leaves: usize) -> String {
    geom_brep::lab::MODE.with(|m| m.set(mode));
    let _ = geom_brep::lab::take();
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let v = drive(doc, &analyzed, &DriveConfig { max_leaves: leaves, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness());
    let log = geom_brep::lab::take();
    match v {
        Err(e) => format!("witness: {}", e.to_string().chars().take(200).collect::<String>()),
        Ok(v) => {
            let why = v.refused().first().map(|r| format!("{r:?}").chars().take(1500).collect::<String>()).unwrap_or_default();
            format!("certified {} refused {} minted {} escalated {} {why}", v.certified().len(), v.refused().len(), log.iter().filter(|l| l.starts_with("sine")).count(), log.iter().filter(|l| l.starts_with("ESC")).count())
        }
    }
}
fn main() {
    let sq: &[(f64, f64)] = &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let small: &[(f64, f64)] = &[(0.0, 0.0), (0.05, 0.0), (0.05, 0.02), (0.0, 0.02)];
    let lean: &[(f64, f64)] = &[(0.1, 0.05), (1.03, 0.21), (0.87, 1.13), (0.07, 0.9)];
    let tri: &[(f64, f64)] = &[(0.1, 0.05), (0.33, 0.12), (0.19, 0.41)];
    let which: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let start = std::time::Instant::now();
    let turned: &[(f64, f64)] = &[(0.0, 0.0), (0.4, 0.3), (0.25, 0.5), (-0.15, 0.2)];
    let _ = (sq, small, which);
    let mut k = 0;
    for (nm, poly, turn) in [("tri", tri, (0.3, 0.0)), ("quad", lean, (0.3, 0.0)), ("turned", turned, (0.3, 0.0)), ("quad", lean, (0.02, 0.0)), ("tri", tri, (0.0, 0.0)), ("turned", turned, (0.0, 0.0)), ("tri", tri, (0.3, 0.2)), ("turned", turned, (0.05, 0.02))] {
        for half in [1e-5, 1e-6, 1e-7] {
            k += 1;
            if k % 4 != which || start.elapsed().as_secs() > 70 { continue; }
            let doc = cut(poly, turn, 0.5, half);
            let (h, b) = (answer(&doc, 0, 1), answer(&doc, 1, 1));
            let say = |s: &str| format!("{} {}", s.split(' ').take(8).collect::<Vec<_>>().join(" "), s.find("unsettle").map_or("", |i| &s[i..]).chars().take(420).collect::<String>());
            println!("{nm} {turn:?} ±{half:e} {}\n    head   {}\n    chords {}", if h.split(' ').take(4).eq(b.split(' ').take(4)) { "same" } else { "DIFFERS" }, say(&h), say(&b));
        }
    }
}
