#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use crate::corpus::{placed_in, revolved};
use crate::fixture::{self, Recorder, len, len2};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{Bodies, BodyRead, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, UnitSym, VarDecl, VarName};
use geom_core::Tol;


fn doc(rho: f64, s: f64, past: f64, k: (usize, usize), half: f64) -> ProfileDoc {
    let mut r = Recorder::new(); let name = VarName::from_static("v");
    r.push(DocEdit::DeclareVar { name: name.clone(), def: VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value: 0.0, display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(Distribution::Uniform { lo: -half, hi: half }) }) });
    let v = |on: bool, a: f64| if on { Formula::add(len(a), Formula::named(name.clone(), Dimension::Length)).unwrap() } else { len(a) };
    let (op, moves) = k; let c = rho - s * 0.5 - past;
    let body = |r: &mut Recorder, pts: Vec<[Formula; 2]>| r.insert(Node::Profile(ProfileProgram { loops: vec![LoopProgram::polygon_expr(pts).into()], ids: Vec::new(), on: None }));
    let p = body(&mut r, vec![[len(0.0), len(0.0)], [v(moves == 2, rho), len(0.0)], [v(moves == 2, rho - s), len(1.0)], [len(0.0), len(1.0)]]);
    let revolve = r.insert(fixture::revolve_about(p, (0.0, 0.0), fixture::along_y(), fixture::ang(std::f64::consts::TAU)));
    let shaft = crate::corpus::Revolved { profile: p, revolve };
    let x = |a| v(moves == 0, a); let y = |a| v(moves == 1, a);
    let q = body(&mut r, vec![[x(c), y(0.5)], [x(c + 0.14), y(0.36)], [x(c + 0.28), y(0.5)], [x(c + 0.14), y(0.64)]]);
    let bar = r.insert(Node::Extrude { profile: q.into(), distance: len(0.6), slide: editor_core::straight() });
    let at = editor_core::Placed { mates: Vec::new(), values: fixture::turned_to([0.0, 0.0, -0.3], &[]) };
    let bar = placed_in(&mut r, &shaft.body(), Operand::output(bar, 0), at);
    let (a, b): (BodyRead<Formula>, BodyRead<Formula>) = (BodyRead::plain(shaft.body()), bar.into());
    r.insert(match op { 0 => Node::Union { members: Bodies::spelled(vec![a, b]) }, 1 => Node::Union { members: Bodies::spelled(vec![b, a]) },
        2 => Node::Subtract { from: a, tool: Bodies::spelled(vec![b]) }, _ => Node::Subtract { from: b, tool: Bodies::spelled(vec![a]) } });
    r.doc
}
#[test]
fn zz_cone_shafts() {
    let eps = Tol::witness().eps(); let mut z = 7u64; let mut u = |a: f64, b: f64| { z = z.wrapping_add(0x9e3779b97f4a7c15); let mut w = z; w = (w ^ (w >> 30)).wrapping_mul(0xbf58476d1ce4e5b9); w = (w ^ (w >> 27)).wrapping_mul(0x94d049bb133111eb); a + (b - a) * ((w ^ (w >> 31)) >> 11) as f64 / (1u64 << 53) as f64 };
    let mut tab = std::collections::BTreeMap::<String, usize>::new();
    for i in 0..240 {
        let s = 10f64.powf(u(-6.0, -3.5)); let rho = u(0.3, 3.0); let past = eps * 10f64.powf(u(1.2, 4.0)); let half = past * [0.0001, 0.01, 0.3][i % 3]; let k = (i % 4, (i / 4) % 3);
        let (s, rho, past) = if i == 0 { (2.4e-5, 2.848, 16.5 * eps) } else { (s, rho, past) };
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let d = doc(rho, s, past, k, half); let analyzed = analyzed_box(&d, &AnalysisPolicy::default());
            let config = DriveConfig { max_depth: 2, ..DriveConfig::default() };
            match drive(&d, &analyzed, &config, &editor_core::Stop::default(), Tol::witness()) { Ok(v) => { let c = v.accounting().certified.clone().unwrap_or(-1.0); if c > 0.0 { "CERTIFIED".to_string() } else { "built, no leaf certifies".into() } }, Err(e) => { let t = format!("{e:?}"); if t.contains("WitnessDoesNotBuild") { "refuses at its values".into() } else { t.chars().take(60).collect() } } } })).unwrap_or("panic".into());
        if got == "CERTIFIED" || got.starts_with("built") { println!("LOOK {got} s {s:e} rho {rho} past {:.1} eps {k:?} half {half:e}", past / eps); }
        *tab.entry(format!("op {} moves {} {got}", k.0, k.1)).or_default() += 1;
    }
    for (k, v) in tab { println!("T {k:60} {v}"); }
}
