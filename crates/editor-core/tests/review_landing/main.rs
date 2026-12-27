//! REVIEW PROBE of PR 11788, never merged: documents whose union or cut reads
//! an edge's touch off a glued ruling, at `f64`, at the zero-width replay and
//! driven. `REVIEW_MODE` picks what `first_landing` does (0 head, 1 plain main,
//! 7 head with `own_meeting`'s verdicts off the log).
#![allow(dead_code, unused, clippy::all)]
#[path = "../blocks/mod.rs"]
mod blocks;
#[path = "../corpus/mod.rs"]
mod corpus;
#[path = "../fixture/mod.rs"]
mod fixture;

use corpus::Recorder;
use editor_core::test_support::{lanes_at_the_nominal, shift};
use editor_core::{
    AnalysisPolicy, Dimension, Distribution, DocEdit, DriveConfig, Formula, FreeVar, LoopProgram,
    Node, ProfileDoc, ProfileProgram, RecipeNodeId, VarName, VarRef, analyzed_box, apply,
};
use fixture::len;
use geom_core::Tol;

fn prism(r: &mut Recorder, loops: Vec<LoopProgram<Formula>>, h: Formula) -> RecipeNodeId {
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude { profile: p.into(), distance: h, slide: editor_core::straight() })
}
#[derive(Clone, Copy, Debug)]
enum Op { Union, AlessB, BlessA }

/// `boxed` names whose height is the variable: the first's or the second's.
fn scene(plate: bool, op: Op, second: bool) -> (ProfileDoc, RecipeNodeId) {
    let mut r = Recorder::new();
    let (ha, hb) = if plate { (2.0, 0.5) } else { (1.0, 0.5) };
    let name = VarName::from_static("h");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: editor_core::VarDecl::Free(FreeVar::continuous(
            Dimension::Length, if second { hb } else { ha },
        )),
    });
    let var = || corpus_var(&name);
    let (fa, fb) = if second { (len(ha), var()) } else { (var(), len(hb)) };
    let circle = |x, y, rad| LoopProgram::circle(x, y, rad).unwrap();
    let (a, b, up) = if plate {
        let square = LoopProgram::polygon([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]).unwrap();
        (
            prism(&mut r, vec![circle(0.0, 0.0, 0.25)], fa),
            prism(&mut r, vec![square, circle(0.0, 0.375, 0.125)], fb),
            0.75,
        )
    } else {
        (
            prism(&mut r, vec![circle(0.0, 0.0, 0.5)], fa),
            prism(&mut r, vec![circle(0.0, 1.0, 0.5)], fb),
            0.25,
        )
    };
    let placed = r.against(a, b, &shift([0.0, 0.0, up]));
    let out = r.insert(match op {
        Op::Union => Node::Union { members: editor_core::Bodies::spelled(vec![a.into(), placed.into()]) },
        Op::AlessB => Node::Subtract { from: a.into(), tool: placed.into() },
        Op::BlessA => Node::Subtract { from: placed.into(), tool: a.into() },
    });
    (r.doc, out)
}
fn corpus_var(name: &VarName) -> Formula {
    Formula::named(name.clone(), Dimension::Length)
}

fn run(plate: bool, op: Op, second: bool) {
    let what = format!("plate {plate} {op:?} box on {}", if second { "B" } else { "A" });
    let (doc, out) = scene(plate, op, second);
    let ev = corpus::eval::<f64>(&doc);
    println!("{what}: f64 {}", match ev.usable(out) { Ok(_) => "builds".into(), Err(_) => format!("{:?}", ev.node_error(out)).chars().take(300).collect::<String>() });
    if ev.usable(out).is_err() { return; }
    let var = doc.free_vars().next().unwrap().0;
    let halves = std::env::var("DOC_HALVES").unwrap_or_else(|_| "1e-6 1e-3 0.05".into());
    let only = std::env::var("DOC_ON").unwrap_or_default();
    if only == (if second { "A" } else { "B" }) { return; }
    for (i, half) in halves.split(' ').map(|h| h.parse::<f64>().unwrap()).enumerate() {
        let edit = DocEdit::SetVarDistribution {
            var: VarRef::Id(var),
            distribution: Some(Distribution::Band { lo: -half, hi: half }),
        };
        let doc = apply(&doc, &edit, Tol::witness()).unwrap().doc;
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        if i == 0 {
            match lanes_at_the_nominal(&doc, &analyzed, &DriveConfig::default(), Tol::witness()) {
                Ok(l) => println!("  zero width: vectors equal {}; first {:?}", l.vectors[0] == l.vectors[1],
                    l.first.map(|(_, c)| c.records.map(|r| r.first))),
                Err(e) => println!("  zero width: {e:?}"),
            }
        }
        if std::env::var_os("DOC_NO_DRIVE").is_some() { return; }
        match editor_core::drive(&doc, &analyzed, &DriveConfig::default(), &editor_core::Stop::default(), Tol::witness()) {
            Ok(v) => println!("  +-{half:e}: {} certified, {} refused: {}", v.certified().len(), v.refused().len(),
                v.refused().first().map_or(String::new(), |r| format!("{r:?}").chars().take(420).collect())),
            Err(e) => println!("  +-{half:e}: {}", format!("{e:?}").chars().take(300).collect::<String>()),
        }
    }
}
#[test] fn discs_union() { for s in [false, true] { run(false, Op::Union, s) } }
#[test] fn discs_a_less_b() { for s in [false, true] { run(false, Op::AlessB, s) } }
#[test] fn discs_b_less_a() { for s in [false, true] { run(false, Op::BlessA, s) } }
#[test] fn plate_union() { for s in [false, true] { run(true, Op::Union, s) } }
#[test] fn plate_a_less_b() { for s in [false, true] { run(true, Op::AlessB, s) } }
