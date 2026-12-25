//! Lane probe: not for merge.
#![allow(warnings, clippy::all, clippy::pedantic)]
use std::time::{Duration, Instant};

use pncad::document::*;
use pncad::geom_core::Tol;

use super::Driver;
use crate::session::{DocSession, SessionOp};
use crate::test_support::*;

type D = Doc<ProfileProgram>;
fn ngon(n: usize, c: [f64; 2], r: f64) -> AuthoredNode {
    let at = |i: usize| {
        let a = (i as f64) * core::f64::consts::TAU / n as f64;
        (c[0] + r * a.cos(), c[1] + r * a.sin())
    };
    Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon((0..n).map(at)).unwrap()],
        ids: Vec::new(),
        on: None,
    })
}
struct Case {
    doc: D,
    var: VarId,
    block: RecipeNodeId,
    cuts: Vec<RecipeNodeId>,
}
fn case(sides: usize, chain: usize) -> Case {
    let tol = Tol::witness();
    let mut doc: D = Doc::empty_derived("lane-probe", tol);
    edit_into(
        &mut doc,
        DocEdit::DeclareVar {
            name: VarName::new("high").unwrap(),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.01)),
        },
        tol,
    );
    let var = doc.var_named("high").unwrap();
    let high = || Formula::named(VarName::new("high").unwrap(), Dimension::Length);
    let ext = |doc: &mut D, p: AuthoredNode, d: Formula| {
        let p = insert_into(doc, p, tol);
        insert_into(doc, Node::Extrude { profile: p.into(), distance: d, slide: pncad::document::straight() }, tol)
    };
    let b = ext(&mut doc, rectangle([-0.05, 0.0], 0.02, 0.02), high());
    let plate = ext(&mut doc, rectangle([0.0, 0.0], 0.04 * chain as f64, 0.04), high());
    let tools: Vec<_> = (0..chain)
        .map(|i| ext(&mut doc, ngon(sides, [0.02 + 0.04 * i as f64, 0.02], 0.012), len(0.1)))
        .collect();
    let room = insert_into(&mut doc, Node::Space, tol);
    let room = doc.output(room, 0).unwrap();
    let stand = |doc: &mut D, b: RecipeNodeId| {
        let n = Node::place(
            BodyRead::plain(Operand::from(b)),
            Operand::Var(room),
            stand().bundle(),
        );
        insert_into(doc, n, tol)
    };
    let block = stand(&mut doc, b);
    let mut body = stand(&mut doc, plate);
    let tools: Vec<_> = tools.into_iter().map(|t| stand(&mut doc, t)).collect();
    let mut cuts = vec![];
    for t in tools {
        body = insert_into(&mut doc, Node::Subtract { from: body.into(), tool: t.into() }, tol);
        cuts.push(body);
    }
    Case { doc, var, block, cuts }
}
/// `n` blocks placed in the world, the first of the variable's height.
fn many(n: usize) -> Case {
    let tol = Tol::witness();
    let mut doc: D = Doc::empty_derived("lane-probe", tol);
    edit_into(&mut doc, DocEdit::DeclareVar {
        name: VarName::new("high").unwrap(),
        def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.01)),
    }, tol);
    let var = doc.var_named("high").unwrap();
    let mut all = Vec::new();
    for i in 0..n {
        let d = if i == 0 { Formula::named(VarName::new("high").unwrap(), Dimension::Length) } else { len(0.01) };
        let p = insert_into(&mut doc, rectangle([0.03 * (i % 20) as f64, 0.03 * (i / 20) as f64], 0.02, 0.02), tol);
        let b = insert_into(&mut doc, Node::Extrude { profile: p.into(), distance: d, slide: pncad::document::straight() }, tol);
        let n = Node::place(BodyRead::plain(Operand::from(b)), Operand::Var(VarId::WORLD), stand().bundle());
        all.push(insert_into(&mut doc, n, tol));
    }
    let doc = editor_core::test_support::assemble_world_copies(doc, tol);
    Case { doc, var, block: all[0], cuts: vec![all[0]] }
}
/// The two documents of the row on drags longer than a frame.
fn alone(kind: &str) -> Case {
    let tol = Tol::witness();
    let mut doc: D = Doc::empty_derived("lane-probe", tol);
    edit_into(&mut doc, DocEdit::DeclareVar {
        name: VarName::new("high").unwrap(),
        def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.01)),
    }, tol);
    let var = doc.var_named("high").unwrap();
    let high = || Formula::named(VarName::new("high").unwrap(), Dimension::Length);
    let ext = |doc: &mut D, p: AuthoredNode, d: Formula| {
        let p = insert_into(doc, p, tol);
        insert_into(doc, Node::Extrude { profile: p.into(), distance: d, slide: pncad::document::straight() }, tol)
    };
    let body = if let Some(n) = kind.strip_prefix("bore") {
        let plate = ext(&mut doc, ngon(n.parse().unwrap_or(400), [0.0, 0.0], 0.03), high());
        let circle = Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::circle(0.0, 0.0, 0.01).unwrap()], ids: Vec::new(), on: None,
        });
        let bore = ext(&mut doc, circle, len(0.1));
        let (with, tool) = against_in(&doc, plate.into(), bore.into(),
            &Frame::translation([0.0, 0.0, -0.05]), &EvalOptions::default(), tol);
        doc = with;
        insert_into(&mut doc, Node::Subtract { from: plate.into(), tool: tool.into() }, tol)
    } else {
        // "row": all of one height; "one": the last alone is changed.
        let mut blocks: Vec<RecipeNodeId> = Vec::new();
        let n: usize = kind.trim_start_matches(char::is_alphabetic).parse().unwrap_or(12);
        for i in 0..n {
            let d = if kind.starts_with("row") || i == n - 1 { high() } else { len(0.01) };
            let b = ext(&mut doc, rectangle([0.0, 0.0], 0.02, 0.02), d);
            blocks.push(match blocks.last() {
                None => b,
                Some(&to) => {
                    let (with, copy) = against_in(&doc, to.into(), b.into(),
                        &Frame::translation([0.02 * i as f64, 0.0, 0.0]), &EvalOptions::default(), tol);
                    doc = with;
                    copy
                }
            });
        }
        let union = Node::Union { members: Bodies::spelled(blocks.into_iter().map(Into::into).collect()) };
        insert_into(&mut doc, union, tol)
    };
    let (doc, last) = placed_read(&doc, Operand::from(body), tol);
    Case { doc, var, block: last, cuts: vec![last] }
}
struct Seen {
    at: Option<crate::generation::Generation>,
    n: usize,
    last: Instant,
    gap: Duration,
}
impl Seen {
    fn new() -> Self {
        Self { at: None, n: 0, last: Instant::now(), gap: Duration::ZERO }
    }
    fn look(&mut self, now: Option<crate::generation::Generation>) {
        if now != self.at {
            self.n += usize::from(self.at.is_some());
            self.at = now;
            self.last = Instant::now();
        }
        self.gap = self.gap.max(self.last.elapsed());
    }
}
thread_local! { static SUMS: std::cell::RefCell<std::collections::BTreeMap<&'static str, f64>> = Default::default(); }
fn frame(d: &mut Driver, start: Instant, next: &mut Instant) -> f64 {
    let t = Instant::now();
    d.time = 1e4 + start.elapsed().as_secs_f64() - super::FRAME_SECONDS;
    crate::app::LANE.with(|l| *l.borrow_mut() = (Some(Instant::now()), Vec::new()));
    d.step(Vec::new());
    crate::app::lane_mark("ui");
    let took = t.elapsed().as_secs_f64() * 1e3;
    let floor: f64 = std::env::var("LANE_FLOOR").map_or(1e9, |v| v.parse().unwrap());
    if took > floor {
        let mut parts = crate::app::LANE.with(|l| l.borrow().1.clone());
        parts.sort_by(|a, b| b.1.total_cmp(&a.1));
        let said: Vec<String> = parts.iter().take(6).map(|(n, ms)| format!("{n} {ms:.1}")).collect();
        println!("  frame {took:.1} ms, tris {}: {}", d.app.scene.positions().len() / 3, said.join(", "));
    }
    SUMS.with(|sums| { let mut sums = sums.borrow_mut();
        for (n, ms) in crate::app::LANE.with(|l| l.borrow().1.clone()) { *sums.entry(n).or_insert(0.0) += ms; } });
    *next += Duration::from_micros(16_667);
    let now = Instant::now();
    if *next > now {
        std::thread::sleep(*next - now);
    } else {
        *next = now;
    }
    took
}
fn quiet(d: &Driver) -> bool {
    super::at_rest(&d.app)
}
#[test]
#[ignore]
fn lane_drags() {
    let tol = Tol::witness();
    let cases = std::env::var("LANE_CASES").unwrap_or("100x1,400x1,400x3".into());
    for one in cases.split(',') {
        let (sides, chain) = one.split_once('x').unwrap_or(("0", "0"));
        let (sides, chain): (usize, usize) = (sides.parse().unwrap(), chain.parse().unwrap());
        let name = one.to_owned();
        let t = Instant::now();
        let c = if let Some(n) = one.strip_prefix("many") { many(n.parse().unwrap()) } else if chain == 0 { alone(one) } else { case(sides, chain) };
        let prefs = std::env::temp_dir().join(format!("lane-probe-{}-{sides}-{chain}", std::process::id()));
        println!("{name}: authored in {:?}", t.elapsed());
        let t = Instant::now();
        let ev = evaluate::<f64>(&c.doc, None, &CancelToken::default(), &EvalOptions::default(), tol).unwrap();
        println!("{name}: cold run {:?}", t.elapsed());
        let mut d = Driver::start(prefs, tol).unwrap();
        d.app.session = crate::app::lane_threaded(DocSession::new(c.doc.clone(), tol, Box::new(crate::evalseam::ThreadEvaluator::new())), &d.ctx);
        d.app.document_replaced();
        let t = Instant::now();
        let start = Instant::now();
        let mut next = start;
        while !quiet(&d) {
            frame(&mut d, start, &mut next);
        }
        for _ in 0..20 {
            frame(&mut d, start, &mut next);
        }
        println!("{name}: opened in {:?}", t.elapsed());
        let last = *c.cuts.last().unwrap();
        // One edit of both: to each picture.
        let set = |v: f64| SessionOp::SetVariable { var: c.var, value: crate::props::SlotValue::Continuous(v) };
        for round in 0..3 {
            let was = [c.block, last].map(|n| d.app.drawn.last().run_of(n));
            let mut at = [None; 2];
            let t = Instant::now();
            d.app.perform_batch(vec![set(0.011 + 0.001 * round as f64)]);
            let mut typed = vec![];
            while at.contains(&None) || !quiet(&d) {
                typed.push(frame(&mut d, start, &mut next));
                for (i, n) in [c.block, last].into_iter().enumerate() {
                    if at[i].is_none() && d.app.drawn.last().run_of(n) != was[i] {
                        at[i] = Some(t.elapsed().as_secs_f64() * 1e3);
                    }
                }
            }
            typed.sort_by(f64::total_cmp);
            println!("{name}: typed: first {:.0} ms, last {:.0} ms; {} frames, median {:.1}, longest {:.1}", at[0].unwrap(), at[1].unwrap(), typed.len(), typed[typed.len() / 2], typed[typed.len() - 1]);
        }
        // A run after one edit, as the evaluator takes it: over the last.
        {
            let doc = d.app.session.committed_doc().clone();
            let t = Instant::now();
            let next = evaluate::<f64>(&doc, Some(&ev), &CancelToken::default(), &EvalOptions::default(), tol).unwrap();
            println!("{name}: a run after an edit {:?}; last node settled {}", t.elapsed(), next.stand(last).is_ok());
        }
        // A batch of edits: every extrude another height, in one go.
        if std::env::var_os("LANE_BATCH").is_some() {
            for round in 0..3 {
                let doc = d.app.session.committed_doc().clone();
                let ops: Vec<_> = doc.ids().into_iter().filter(|&id| matches!(doc.node(id), Some(Node::Extrude { .. }))).skip(1)
                    .map(|node| SessionOp::SetSlot { node, slot: SlotId::Distance, value: crate::props::SlotValue::Continuous(0.02 + 0.001 * round as f64) }).collect();
                let n = ops.len();
                let t = Instant::now();
                d.app.perform_batch(ops);
                let edit = t.elapsed().as_secs_f64() * 1e3;
                let mut all = vec![];
                while !quiet(&d) { all.push(frame(&mut d, start, &mut next)); }
                all.sort_by(|a, b| b.total_cmp(a));
                println!("{name}: batch of {n}: the edit {edit:.0} ms, settled after {:.0} ms in {} frames, longest {:?} ms", t.elapsed().as_secs_f64() * 1e3, all.len(), all.iter().take(5).map(|v| v.round()).collect::<Vec<_>>());
            }
        }
        for every in [1usize, 2] {
            d.app.perform_batch(vec![SessionOp::BeginVariableGesture { var: c.var }]);
            let (mut block, mut cut) = (Seen::new(), Seen::new());
            let (mut worst, mut marked, mut faded) = (0.0f64, 0, 0);
            block.at = d.app.drawn.last().run_of(c.block);
            cut.at = d.app.drawn.last().run_of(last);
            SUMS.with(|s| s.borrow_mut().clear()); let t0 = Instant::now(); let mut all: Vec<f64> = Vec::new();
            for i in 0..120usize {
                if i % every == 0 {
                    d.app.perform_batch(vec![SessionOp::PreviewVariableGesture {
                        var: c.var,
                        value: 0.012 + 1e-4 * i as f64,
                    }]);
                }
                { let took = frame(&mut d, start, &mut next); worst = worst.max(took); all.push(took); }
                block.look(d.app.drawn.last().run_of(c.block));
                cut.look(d.app.drawn.last().run_of(last));
                marked += usize::from(d.app.drawn.marked().contains(&last));
                faded += usize::from(d.app.drawn.waiting().keys().any(|k| k.0 == last));
            }
            let dragged = t0.elapsed().as_secs_f64(); all.sort_by(f64::total_cmp); println!("{name}: drag every {every}: frames median {:.1}, 90% {:.1}, 95% {:.1}, longest {:.1} {:.1} {:.1} ms", all[60], all[108], all[114], all[119], all[118], all[117]);
            SUMS.with(|s| { let mut v: Vec<_> = s.borrow().iter().map(|(n, ms)| (*n, *ms / 120.0)).collect(); v.sort_by(|a, b| b.1.total_cmp(&a.1));
                println!("    mean ms a frame: {}", v.iter().filter(|v| v.1 > 0.05).map(|(n, ms)| format!("{n} {ms:.2}")).collect::<Vec<_>>().join(", ")); });
            let t = Instant::now();
            while !quiet(&d) {
                frame(&mut d, start, &mut next);
            }
            println!(
                "{name}: drag every {every}: {dragged:.2} s; block {} pictures, longest wait {:.0} ms; cut {} pictures, longest wait {:.0} ms; marked {marked}, faded {faded} of 120 frames; worst frame {worst:.0} ms; settled {:.0} ms after",
                block.n, block.gap.as_secs_f64() * 1e3, cut.n, cut.gap.as_secs_f64() * 1e3,
                t.elapsed().as_secs_f64() * 1e3
            );
            d.app.perform_batch(vec![SessionOp::CommitVariableGesture { var: c.var }]);
            while !quiet(&d) {
                frame(&mut d, start, &mut next);
            }
        }
    }
}
