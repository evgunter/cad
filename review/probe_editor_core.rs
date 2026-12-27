//! Scratch probe of the review.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]
use crate::fixture::{ang, insert, len, scl, step};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::*;
use geom_core::Tol;
use profile::ArcSweep;

fn s(dim: Dimension) -> Formula { Formula::named(VarName::from_static("s"), dim) }
fn ls(b: f64) -> Formula { Formula::add(len(b), s(Dimension::Length)).unwrap() }
fn ss(b: f64) -> Formula { Formula::add(scl(b), s(Dimension::Scalar)).unwrap() }
fn pt(x: Formula, y: Formula) -> ProgramTarget<Formula> { ProgramTarget::Point([x, y]) }
fn half_ellipse(factor: Formula, y: f64, target: ProgramTarget<Formula>) -> ProgramStep<Formula> {
    ProgramStep::EllipseTo { c: [len(0.0), len(y)], along: [scl(0.0), scl(1.0)], factor, winding: ArcSweep::Ccw, target }
}
fn run(name: &str, dim: Dimension, loops: Vec<LoopProgram<Formula>>, half: f64, op: u8, leaves: usize) {
    let t = std::time::Instant::now();
    let doc = ProfileDoc::empty_derived("u9", Tol::witness());
    let (doc, _) = step(doc, DocEdit::DeclareVar { name: VarName::from_static("s"), def: VarDecl::Free(FreeVar::Continuous {
        dim, value: 0.0, display_unit: UnitSym::canonical_for(dim), distribution: Some(uniform(half)) }) });
    let bundle = Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("frame");
    let (doc, profile) = insert(doc, Node::Profile(ProfileProgram { loops: loops.into_iter().map(Into::into).collect(), ids: Vec::new(),
        on: Some(DrawnOn { frame: Operand::Var(frame), faces: Vec::new() }) }));
    let doc = match op {
        1 => insert(doc, Node::Revolve { profile: profile.into(), axis: Pose2Def::moved(SketchAxis::X, [len(0.0), len(0.0)], Formula::zero(Dimension::Angle)).into(), angle: ang(core::f64::consts::TAU) }).0,
        _ => doc,
    };
    let v = drive(&doc, &analyzed_box(&doc, &AnalysisPolicy::default()), &DriveConfig { max_leaves: leaves, ..DriveConfig::default() }, &Stop::default(), Tol::witness());
    match v {
        Err(e) => eprintln!("U9 {name} ±{half:e} op{op}: nominal refused: {}", format!("{e:?}").chars().take(300).collect::<String>()),
        Ok(v) => { let r = v.receipt(); eprintln!("U9 {name} ±{half:e} op{op}: certified {} refused {} splits {} in {:?} {}", r.certified, r.refused, r.splits, t.elapsed(),
            v.refused().first().map(|r| format!("{:?}", r.reason).chars().take(260).collect::<String>()).unwrap_or_default()); }
    }
}
fn whole(a: f64) -> LoopProgram<Formula> { LoopProgram::Ellipse { centre: [len(0.0), len(0.0)], along: [scl(1.0), scl(0.0)], a: ls(a), b: len(1.0) } }
fn chord(f: f64) -> LoopProgram<Formula> { LoopProgram::Chain(vec![ProgramStep::Start([len(1.0), len(0.0)]), half_ellipse(ss(f), 0.0, pt(len(-1.0), len(0.0))), ProgramStep::LineTo(ProgramTarget::Start)]) }
#[test]
fn u9_drives() {
    use Dimension::{Length as L, Scalar as S};
    for h in [1e-6, 1e-3, 0.1] { run("whole 2+s", L, vec![whole(2.0)], h, 0, 8); }
    // Round at a member of the box and not at the witness; and at the witness.
    run("whole 1.0005+s", L, vec![whole(1.0005)], 1e-3, 0, 8);
    run("whole 1+s", L, vec![whole(1.0)], 1e-3, 0, 8);
    run("whole in band", L, vec![whole(1.0 + 2.0 * Tol::witness().eps())], 1e-3, 0, 8);
    for h in [1e-6, 1e-3, 0.1] { run("chord 0.6+s", S, vec![chord(0.6)], h, 0, 8); }
    run("chord 1.0005+s", S, vec![chord(1.0005)], 1e-3, 0, 8);
    run("chord 0.95+s", S, vec![chord(0.95)], 0.1, 0, 8);
    let hole = LoopProgram::polygon_expr([[ls(-5.0), len(-5.0)], [len(5.0), len(-5.0)], [len(5.0), len(5.0)], [len(-5.0), len(5.0)]]);
    let still = LoopProgram::Ellipse { centre: [len(0.0), len(0.0)], along: [scl(1.0), scl(0.0)], a: len(2.0), b: len(1.0) };
    run("ellipse hole", L, vec![hole, still], 1e-3, 0, 8);
}
#[test]
fn u9_walls() {
    let l = |x: Formula, y: Formula| ProgramStep::LineTo(pt(x, y));
    // Upright walls, floor moves.
    for h in [1e-6, 1e-3] {
        run("upright", Dimension::Length, vec![LoopProgram::Chain(vec![ProgramStep::Start([len(-1.0), ls(-1.0)]), l(len(1.0), ls(-1.0)), l(len(1.0), len(0.0)), ProgramStep::Tangent,
            half_ellipse(scl(0.5), 0.0, pt(len(-1.0), len(0.0))), ProgramStep::Tangent, ProgramStep::LineTo(ProgramTarget::Start)])], h, 0, 8);
    }
}
#[test]
fn u9_revolved() {
    use Dimension::Scalar as S;
    run("chord turned 0.6+s", S, vec![chord(0.6)], 1e-6, 1, 1);
    run("chord turned 1.0005+s", S, vec![chord(1.0005)], 1e-3, 1, 8);
}
fn spike() -> LoopProgram<Formula> {
    let l = |x: Formula, y: Formula| ProgramStep::LineTo(pt(x, y));
    // The upper half of the 2:1 ellipse from (2, 0) to (-2, 0), as its row draws it.
    LoopProgram::Chain(vec![ProgramStep::Start([len(-1.5), len(-1.0)]), l(len(-0.3), len(-1.0)), l(ls(-0.3), ls(0.3)), l(ls(0.3), ls(0.3)), l(len(0.3), len(-1.0)), l(len(1.5), len(-1.0)), l(len(2.0), len(0.0)),
        half_ellipse(scl(0.5), 0.0, pt(len(-2.0), len(0.0))), ProgramStep::LineTo(ProgramTarget::Start)])
}
#[test]
fn u9_spike_narrow() { run("spike", Dimension::Length, vec![spike()], 1e-6, 0, 1); }
#[test]
fn u9_spike() { run("spike", Dimension::Length, vec![spike()], 1e-3, 0, 1); }
#[test]
fn u9_two() {
    let below = |f: Formula, t| half_ellipse(f, 0.0, t);
    let two = |first: ProgramStep<Formula>, f: f64| vec![LoopProgram::Chain(vec![ProgramStep::Start([len(1.0), len(0.0)]), first, ProgramStep::Tangent, below(ss(f), ProgramTarget::StartArriving)])];
    let circle = || ProgramStep::ArcTo(ProgramArcData::Bulge { target: pt(len(-1.0), len(0.0)), b: scl(1.0) });
    let round = || half_ellipse(scl(1.0), 0.0, pt(len(-1.0), len(0.0)));
    for (n, f) in [("0.6", 0.6), ("1.01", 1.01), ("1.0005", 1.0005)] {
        run(&format!("half circle and half ellipse {n}+s"), Dimension::Scalar, two(circle(), f), 1e-3, 0, 8);
        run(&format!("round ellipse leg and half ellipse {n}+s"), Dimension::Scalar, two(round(), f), 1e-3, 0, 8);
    }
}
