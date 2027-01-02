#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use crate::corpus::{placed_in, revolved};
use crate::fixture::{self, Recorder, len, len2};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{Bodies, BodyRead, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, UnitSym, VarDecl, VarName};
use geom_core::Tol;

fn doc((x0, x1): (f64, f64), (y0, y1): (f64, f64), (near, deep): (f64, f64), along: usize, half: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let name = VarName::from_static("v");
    r.push(DocEdit::DeclareVar { name: name.clone(), def: VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value: 0.0, display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(Distribution::Uniform { lo: -half, hi: half }) }) });
    let line = |to| ProgramStep::LineTo(ProgramTarget::Point(len2(to)));
    let rod = revolved(&mut r, vec![ProgramStep::Start(len2([0.0, 0.0])), line([1.2, 0.0]), line([0.4, 1.6]), line([0.0, 1.6]), ProgramStep::LineTo(ProgramTarget::Start)]);
    let v = |on: bool, y: f64| if on { Formula::add(len(y), Formula::named(name.clone(), Dimension::Length)).unwrap() } else { len(y) };
    let (x, y) = (|a| v(along == 0, a), |a| v(along == 1, a));
    let far = |a| v(along == 0 || along == 2, a);
    let profile = r.insert(Node::Profile(ProfileProgram { loops: vec![LoopProgram::polygon_expr([
        [x(x0), y(y0)], [far(x1), y(y0)], [far(x1), y(y1)], [x(x0), y(y1)]]).into()], ids: Vec::new(), on: None }));
    let block = r.insert(Node::Extrude { profile: profile.into(), distance: len(deep), slide: editor_core::straight() });
    let at = editor_core::Placed { mates: Vec::new(), values: fixture::turned_to([0.0, 0.0, near], &[]) };
    let block = placed_in(&mut r, &rod.body(), Operand::output(block, 0), at);
    let members = Bodies::spelled(vec![block.into(), BodyRead::plain(rod.body())]);
    r.insert(Node::Union { members });
    r.doc
}

#[test]
fn zz_cone_drives() {
    let mut cases = vec![];
    let hs = [3e-2, 1e-3];
    for (xs, ys, near, hs) in [
        // Out through the caps.
        ((-0.2, 0.25), (-1.0, 3.0), (-0.15, 0.3), hs), ((-0.1, 0.3), (-0.5, 2.5), (-0.1, 0.25), hs),
        ((0.05, 0.2), (0.4, 2.2), (0.05, 0.2), hs), ((-0.25, 0.1), (-2.0, 0.9), (-0.2, 0.3), hs),
        ((0.1, 0.31), (-0.3, 1.9), (-0.12, 0.2), hs), ((-0.7, 0.75), (-1.0, 0.3), (-0.4, 0.8), hs),
        // Buried.
        ((-0.3, 0.35), (0.3, 0.9), (-0.2, 0.5), hs), ((0.1, 0.6), (0.2, 0.7), (0.0, 0.3), hs), ((-0.1, 0.12), (0.4, 1.3), (-0.1, 0.2), hs),
        // Beside.
        ((1.25, 2.0), (0.2, 1.5), (-0.4, 1.0), hs), ((0.95, 1.7), (0.8, 2.0), (-0.3, 0.7), hs), ((0.7, 1.9), (1.3, 2.5), (-0.6, 1.4), hs),
        ((-2.0, 2.0), (1.0, 2.0), (0.9, 0.5), hs), ((-0.5, 1.0), (0.6, 1.4), (1.0, 0.7), hs), ((0.85, 0.95), (0.9, 1.1), (0.3, 0.5), hs),
        // Across.
        ((0.6, 1.2), (0.8, 2.0), (0.2, 3.0), [1e-6, 1e-7]), ((0.3, 1.4), (0.5, 1.0), (0.2, 3.0), [1e-6, 1e-7]),
    ] { for along in 0..3 { for half in hs { cases.push((xs, ys, near, along, half)); } } }
    let mut total = 0.0;
    for (xs, ys, near, along, half) in cases {
        let d = doc(xs, ys, near, along, half);
        let analyzed = analyzed_box(&d, &AnalysisPolicy::default());
        let config = DriveConfig { max_depth: 3, ..DriveConfig::default() };
        let stop = editor_core::Stop::default();
        let t = std::time::Instant::now();
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match drive(&d, &analyzed, &config, &stop, Tol::witness()) {
            Ok(v) => (v.accounting().certified.clone().unwrap_or(-1.0), v.refused().len(), v.refused().first().map(|l| format!("{:?}", l.reason).chars().take(900).collect::<String>())),
            Err(e) => (-2.0, 0, Some(format!("{e:?}").chars().take(900).collect())),
        })).unwrap_or((-3.0, 0, None));
        total += got.0.max(0.0);
        println!("CASE {xs:?} {ys:?} {near:?} {along} {half:e} | {:.5} | {} | {:?} | {:.1}s", got.0, got.1, got.2, t.elapsed().as_secs_f64());
    }
    println!("TOTAL {total}");
}

mod rev {
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use crate::corpus::{placed_in, revolved};
use crate::fixture::{self, Recorder, len, len2};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{Bodies, BodyRead, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, UnitSym, VarDecl, VarName};
use geom_core::Tol;


type P = (f64, f64, f64, f64);
fn doc(a: &[P], b: &[P], op: usize, half: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let name = VarName::from_static("v");
    r.push(DocEdit::DeclareVar { name: name.clone(), def: VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value: 0.0, display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(Distribution::Uniform { lo: -half, hi: half }) }) });
    let v = |at: f64, k: f64| if k != 0.0 { Formula::add(len(at), Formula::named(name.clone(), Dimension::Length)).unwrap() } else { len(at) };
    let bodies: Vec<_> = [a, b].iter().map(|pts| {
        let profile = r.insert(Node::Profile(ProfileProgram { loops: vec![LoopProgram::polygon_expr(pts.iter().map(|p| [v(p.0, p.2), v(p.1, p.3)])).into()], ids: Vec::new(), on: None }));
        let revolve = r.insert(fixture::revolve_about(profile, (0.0, 0.0), fixture::along_y(), fixture::ang(std::f64::consts::TAU)));
        crate::corpus::Revolved { profile, revolve }
    }).collect();
    let b = placed_in(&mut r, &bodies[0].body(), bodies[1].body(), editor_core::stand());
    let [a, b] = [BodyRead::plain(bodies[0].body()), b.into()];
    r.insert(match op {
        0 => Node::Union { members: Bodies::spelled(vec![a, b]) },
        1 => Node::Subtract { from: a, tool: Bodies::spelled(vec![b]) },
        _ => Node::Subtract { from: b, tool: Bodies::spelled(vec![a]) },
    });
    r.doc
}

#[test]
fn zz_cone_revolves() {
    let p = |x: f64, y: f64| (x, y, 0.0, 0.0);
    let x = |x: f64, y: f64| (x, y, 1.0, 0.0);
    let y = |x: f64, y: f64| (x, y, 0.0, 1.0);
    let fr = vec![p(0., 0.), p(1.2, 0.), p(0.4, 1.6), p(0., 1.6)];
    let fl = vec![p(0., 0.), p(1., 0.), p(2., 1.), p(0., 1.)];
    let pairs: Vec<(&str, Vec<P>, Vec<P>)> = vec![
        ("funnel, inner radius", fl.clone(), vec![p(0., -0.2), x(0.6, -0.2), x(2., 1.2), p(0., 1.2)]),
        ("funnel, inner height", fl.clone(), vec![y(0., -0.2), y(0.6, -0.2), y(2., 1.2), y(0., 1.2)]),
        ("funnel, height of a cap", vec![p(0., 0.), p(1., 0.), p(2., 1.), p(2., 1.2), p(0., 1.2)], vec![p(0., -0.2), p(0.6, -0.2), p(1.8, 1.0), y(1.8, 1.5), y(0., 1.5)]),
        ("tube halves", vec![p(0.3, 0.), p(0.4, 0.), p(0.45, 0.5), p(0.35, 0.5)], vec![p(0.35, 0.5), p(0.45, 0.5), x(0.5, 1.), x(0.4, 1.)]),
        ("tube on a tube, a sleeve above", vec![p(0.3, 0.), p(0.4, 0.), p(0.45, 0.5), p(0.35, 0.5)], vec![p(0.35, 0.5), p(0.45, 0.5), p(0.5, 1.), y(0.5, 1.2), y(0.4, 1.2), p(0.4, 1.)]),
        ("frustum and rod, radius", fr.clone(), vec![p(0., 0.5), x(0.8, 0.5), x(0.8, 3.), p(0., 3.)]),
        ("frustum and rod, height", fr.clone(), vec![y(0., 0.5), y(0.8, 0.5), y(0.8, 3.), y(0., 3.)]),
        ("frustum and disc", fr.clone(), vec![p(0., 0.5), x(1.5, 0.5), x(1.5, 0.7), p(0., 0.7)]),
        ("facing, one slope", fr.clone(), vec![y(0., 0.4), y(0.3, 0.4), y(1.1, 2.), y(0., 2.)]),
        ("facing, one slope, height of a cap", fr.clone(), vec![p(0., 0.4), p(0.3, 0.4), p(1.1, 2.), y(1.1, 2.3), y(0., 2.3)]),
        ("facing, two slopes", fr.clone(), vec![y(0., 0.4), y(0.3, 0.4), y(1.3, 2.), y(0., 2.)]),
    ];
    let mut total = 0.0;
    for (what, a, b) in &pairs { for op in 0..3 { for half in [1e-2, 1e-4, 1e-6] {
        let t = std::time::Instant::now();
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let d = doc(a, b, op, half);
            let analyzed = analyzed_box(&d, &AnalysisPolicy::default());
            let config = DriveConfig { max_depth: 3, ..DriveConfig::default() };
            match drive(&d, &analyzed, &config, &editor_core::Stop::default(), Tol::witness()) {
            Ok(v) => (v.accounting().certified.clone().unwrap_or(-1.0), v.refused().len(), v.refused().first().map(|l| format!("{:?}", l.reason).chars().take(900).collect::<String>())),
            Err(e) => (-2.0, 0, Some(format!("{e:?}").chars().take(500).collect())),
        }})).unwrap_or((-3.0, 0, None));
        total += got.0.max(0.0);
        println!("CASE {what} op {op} {half:e} | {:.5} | {} | {:?} | {:.1}s", got.0, got.1, got.2, t.elapsed().as_secs_f64());
    } } }
    println!("TOTAL {total}");
}
}
