//! Review probes: slides of two parts, driven under main's rule and the head's
//! (`RV=main`). Never merged.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr, dead_code, unused_imports)]
mod corpus;
mod fixture;

use crate::fixture::{Recorder, len};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram,
    RecipeNodeId, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

fn solid(r: &mut Recorder, loops: Vec<LoopProgram<Formula>>, by: Formula, at: [f64; 3]) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
        ids: Vec::new(),
        on: None,
    }));
    let solid = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: by,
        slide: editor_core::straight(),
    });
    r.in_world_by(solid, fixture::turned_to(at, &[]))
}

/// A length sliding from `lo` to `hi`.
fn slides(r: &mut Recorder, lo: f64, hi: f64) -> Formula {
    let name = VarName::from_static("slid");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.5 * (lo + hi),
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -0.5 * (hi - lo), hi: 0.5 * (hi - lo) }),
        }),
    });
    Formula::named(name, Dimension::Length)
}

fn rect(x: (f64, f64), y: (f64, f64)) -> LoopProgram<Formula> {
    LoopProgram::polygon(vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]).unwrap()
}

fn poly(at: &[(f64, f64)]) -> LoopProgram<Formula> {
    LoopProgram::polygon(at.to_vec()).unwrap()
}

const HALF: [(f64, f64); 3] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
const NOTCHED: [(f64, f64); 6] = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.4), (0.4, 0.4), (0.4, 1.0), (0.0, 1.0)];

fn tell(what: &str, r: &mut Recorder, [a, b]: [RecipeNodeId; 2], depth: u32) {
    let both = r.insert(Node::Assemble { members: Bodies::spelled(vec![a.into(), b.into()]) });
    r.insert(Node::Union { members: Bodies::spelled(vec![both.into()]) });
    let v = drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &DriveConfig { max_depth: depth, max_leaves: 128, ..DriveConfig::default() },
        &editor_core::Stop::default(),
        Tol::witness(),
    );
    let v = match v {
        Ok(v) => v,
        Err(e) => return println!("{what}: DOES NOT DRIVE {}", format!("{e:?}").chars().take(300).collect::<String>()),
    };
    println!("{what}: certified {:?} {:?}", v.accounting().certified, v.receipt());
    for l in v.certified() {
        println!("    ok  {}", format!("{:?}", l.box_).chars().take(160).collect::<String>());
    }
    let mut why = std::collections::BTreeMap::<String, usize>::new();
    for l in v.refused() {
        *why.entry(format!("{:?}", l.reason).chars().take(220).collect()).or_default() += 1;
    }
    for (w, n) in why {
        println!("    {n} x {w}");
    }
}

/// `outer` a metre high, `inner` from a quarter up, its top `proud` over the
/// outer's.
fn stood(what: &str, outer: Vec<LoopProgram<Formula>>, inner: LoopProgram<Formula>, proud: (f64, f64), depth: u32) {
    let mut r = Recorder::new();
    let low = solid(&mut r, outer, len(1.0), [0.0; 3]);
    let high = slides(&mut r, 0.75 + proud.0, 0.75 + proud.1);
    let part = solid(&mut r, vec![inner], high, [0.0, 0.0, 0.25]);
    tell(&format!("{what} proud {proud:?}"), &mut r, [low, part], depth);
}

#[test]
fn rv1705_flush() {
    let pin = || rect((0.4, 0.6), (0.4, 0.6));
    let holed = || vec![rect((0.0, 1.0), (0.0, 1.0)), rect((0.3, 0.7), (0.3, 0.7))];
    stood("square pin", holed(), pin(), (-1e-3, 1e-3), 6);
    stood("square pin", holed(), pin(), (-5e-4, 1.5e-3), 6);
    let round = || LoopProgram::circle(0.5, 0.5, 0.1).unwrap();
    let bored = || vec![rect((0.0, 1.0), (0.0, 1.0)), LoopProgram::circle(0.5, 0.5, 0.2).unwrap()];
    stood("round pin", bored(), round(), (-1e-3, 1e-3), 6);
    let post = || LoopProgram::circle(0.85, 0.85, 0.12).unwrap();
    stood("post beside a cut", vec![poly(&HALF)], post(), (-5e-4, 1.5e-3), 6);
    stood("post beside a cut, +-60 eps", vec![poly(&HALF)], post(), (-6e-8, 6e-8), 8);
    stood("notch", vec![poly(&NOTCHED)], rect((0.6, 0.8), (0.6, 0.8)), (-1e-3, 1e-3), 6);
    // The wall within the gap of the hole's, and just past it.
    for gap in [5e-9, 9e-9, 1.2e-8, 1e-6] {
        let near = rect((0.3 + gap, 0.6), (0.4, 0.6));
        stood(&format!("pin whose wall is {gap:e} off"), holed(), near, (-1e-3, 1e-3), 6);
        let near = LoopProgram::circle(0.5, 0.5, 0.2 - gap).unwrap();
        stood(&format!("round pin whose wall is {gap:e} off"), bored(), near, (-1e-3, 1e-3), 6);
    }
}

/// The inner part slides in `x` until its wall is `from..to` off the hole's,
/// `to` 0 or past it; its top sunk, proud, or flush.
#[test]
fn rv1705_touch() {
    for (from, to) in [(0.05, 0.0), (0.05, -0.05), (1e-6, 0.0), (1e-7, -1e-7)] {
        for up in [-0.1, 0.0, 0.1] {
            for round in [false, true] {
                let mut r = Recorder::new();
                let bore = if round { LoopProgram::circle(0.5, 0.5, 0.2).unwrap() } else { rect((0.3, 0.7), (0.3, 0.7)) };
                let low = solid(&mut r, vec![rect((0.0, 1.0), (0.0, 1.0)), bore], len(1.0), [0.0; 3]);
                let far = slides(&mut r, 0.7 - from, 0.7 - to);
                let pin = LoopProgram::polygon_expr([
                    [len(0.45), len(0.45)],
                    [far.clone(), len(if round { 0.5 } else { 0.45 })],
                    [far, len(0.55)],
                    [len(0.45), len(0.55)],
                ]);
                let part = solid(&mut r, vec![pin], len(0.75 + up), [0.0, 0.0, 0.25]);
                tell(&format!("touching from {from:e} to {to:e}, top {up}, round {round}"), &mut r, [low, part], 6);
            }
        }
    }
}

/// Names a build leaves at `node`, with its standing.
fn names<T: topo::AtRestPolicy + geom_core::Decide>(ev: &editor_core::Evaluation<T>, node: RecipeNodeId) -> String {
    if let Some(e) = ev.node_error(node) {
        return format!("FAILS {}", format!("{:?}", e.kind).chars().take(400).collect::<String>());
    }
    let held = ev.stand(node).expect("a record");
    let names: Vec<_> = held.marks().iter().filter_map(|m| m.candidate().map(|c| (m.site.name, c))).collect();
    format!("{names:?}, escalations {}", held.escalations().len())
}

/// Two parts at rest whose touch is on record by edges alone: a ridge laid
/// across a block, and two ridges crossed. No corner is on either part.
#[test]
fn rv1705_edges_at_rest() {
    use editor_core::{CancelToken, EvalOptions, TargetAxis, test_support::evaluate};
    for what in ["a ridge on a block", "two ridges crossed"] {
        let mut r = Recorder::new();
        let s = slides(&mut r, 0.05, 0.15);
        let quarter = || Formula::turn_over(4).unwrap();
        let past = |by: f64| Formula::add(s.clone(), len(by)).unwrap();
        let bar = |r: &mut Recorder, outline: LoopProgram<Formula>, axis: TargetAxis, at: [f64; 3]| {
            let profile = r.insert(Node::Profile(ProfileProgram { loops: vec![outline.into()], ids: Vec::new(), on: None }));
            let solid = r.insert(Node::Extrude { profile: profile.into(), distance: len(4.0), slide: editor_core::straight() });
            r.in_world_by(solid, fixture::turned_to(at, &[(axis, quarter())]))
        };
        let (low, high) = if what == "a ridge on a block" {
            let low = solid(&mut r, vec![rect((-0.5, 0.5), (-0.5, 0.5))], len(1.0), [0.0; 3]);
            let ridge = LoopProgram::polygon_expr([[s.clone(), len(0.0)], [past(0.5), len(0.5)], [past(-0.5), len(0.5)]]);
            (low, bar(&mut r, ridge, TargetAxis::X, [0.0, 2.0, 1.0]))
        } else {
            let up = LoopProgram::polygon_expr([[past(-0.5), len(-0.5)], [past(0.5), len(-0.5)], [s.clone(), len(0.0)]]);
            let low = bar(&mut r, up, TargetAxis::X, [0.0, 2.0, 0.0]);
            (low, bar(&mut r, poly(&[(0.0, 0.0), (-0.5, 0.5), (-0.5, -0.5)]), TargetAxis::Y, [-2.0, 0.0, 0.0]))
        };
        let both = r.insert(Node::Assemble { members: Bodies::spelled(vec![low.into(), high.into()]) });
        let ev: editor_core::Evaluation<f64> = evaluate(&r.doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
        println!("{what}, the gather: {}", names(&ev, both));
        let taker = r.insert(Node::Union { members: Bodies::spelled(vec![both.into()]) });
        let ev: editor_core::Evaluation<f64> = evaluate(&r.doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
        println!("{what}, the union: {}", names(&ev, taker));
        let v = drive(&r.doc, &analyzed_box(&r.doc, &AnalysisPolicy::default()), &DriveConfig { max_depth: 3, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness());
        match v {
            Ok(v) => println!("{what}, driven: {:?} {:?}", v.accounting().certified, v.receipt()),
            Err(e) => println!("{what}: does not drive {}", format!("{e:?}").chars().take(300).collect::<String>()),
        }
    }
}

/// A round pin whose wall is in the gap off a round hole's away from the
/// pin's one corner: every corner of each is outside the other.
#[test]
fn rv1705_wall_unread_off_the_corner() {
    for gap in [5e-9, 1.2e-8] {
        let bore = LoopProgram::circle(0.5, 0.5, 0.2).unwrap();
        let near = LoopProgram::circle(0.5, 0.4 + gap, 0.1).unwrap();
        stood(&format!("round pin, wall {gap:e} off on -y"), vec![rect((0.0, 1.0), (0.0, 1.0)), bore], near, (-1e-3, 1e-3), 4);
    }
}

/// A pin whose ridge crosses a tooth of the hole it hangs in: the two touch
/// at one crossing of two edges, every corner of each is outside the other,
/// and the pin is within the frame's reach on every axis.
#[test]
fn rv1705_ridge_on_a_tooth() {
    use editor_core::{CancelToken, EvalOptions, TargetAxis, test_support::evaluate};
    for off in [0.0, 1e-3] {
        let mut r = Recorder::new();
        let s = slides(&mut r, -0.05, 0.05);
        let hole = poly(&[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5), (-0.5, 0.2), (-0.3, 0.0), (-0.5, -0.2)]);
        let frame = solid(&mut r, vec![rect((-1.0, 1.0), (-1.0, 1.0)), hole], len(1.0), [0.0; 3]);
        let past = |by: f64| Formula::add(s.clone(), len(by)).unwrap();
        let ridge = LoopProgram::polygon_expr([[len(-0.3 + off), past(0.0)], [len(-0.1), past(-0.1)], [len(-0.1), past(0.1)]]);
        let profile = r.insert(Node::Profile(ProfileProgram { loops: vec![ridge.into()], ids: Vec::new(), on: None }));
        let pin = r.insert(Node::Extrude { profile: profile.into(), distance: len(0.2), slide: editor_core::straight() });
        let pin = r.in_world_by(pin, fixture::turned_to([0.0, 0.1, 0.5], &[(TargetAxis::X, Formula::turn_over(4).unwrap())]));
        let both = r.insert(Node::Assemble { members: Bodies::spelled(vec![frame.into(), pin.into()]) });
        let taker = r.insert(Node::Union { members: Bodies::spelled(vec![both.into()]) });
        let ev: editor_core::Evaluation<f64> = evaluate(&r.doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
        println!("ridge {off:e} off a tooth, the gather: {}", names(&ev, both));
        println!("ridge {off:e} off a tooth, the union: {}", names(&ev, taker));
        let v = drive(&r.doc, &analyzed_box(&r.doc, &AnalysisPolicy::default()), &DriveConfig { max_depth: 3, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness());
        match v {
            Ok(v) => println!("ridge {off:e} off a tooth, driven: {:?} {:?}", v.accounting().certified, v.receipt()),
            Err(e) => println!("ridge {off:e} off a tooth: does not drive {}", format!("{e:?}").chars().take(300).collect::<String>()),
        }
    }
}

/// One pose of `rv1705_flush` alone, for its cost: the round pin whose wall
/// is `RV_GAP` off its hole's, to depth `RV_DEPTH`.
#[test]
fn rv1705_one_pose() {
    let read = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<f64>().ok());
    let (Some(gap), Some(depth)) = (read("RV_GAP"), read("RV_DEPTH")) else { return };
    let circle = |radius: f64| LoopProgram::circle(0.5, 0.5, radius).unwrap();
    let begun = std::time::Instant::now();
    stood(&format!("round pin, wall {gap:e} off, depth {depth}"), vec![rect((0.0, 1.0), (0.0, 1.0)), circle(0.2)], circle(0.2 - gap), (-1e-3, 1e-3), depth as u32);
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    println!("took {:?}, {}", begun.elapsed(), status.lines().find(|l| l.starts_with("VmHWM")).unwrap());
}
