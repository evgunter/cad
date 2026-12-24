#![allow(clippy::all, clippy::pedantic, clippy::print_stdout, clippy::expect_used, clippy::unwrap_used)]
use pncad::document::*;
use pncad::geom_core::Tol;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use viewer::test_support::{inserted, len_mm, rectangle};
fn placed(doc: &ProfileDoc, b: RecipeNodeId, tol: Tol) -> (ProfileDoc, RecipeNodeId) {
    inserted(doc, Node::place(BodyRead::plain(Operand::from(b)), Operand::Var(VarId::WORLD), stand().bundle()), tol)
}

fn cyl(doc: &ProfileDoc, x: f64, y: f64, r: f64, h: Formula, tol: Tol) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = inserted(doc, Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::circle(x, y, r).unwrap()], ids: Vec::new(), on: None }), tol);
    let (doc, e) = inserted(&doc, Node::Extrude { profile: p.into(), distance: h }, tol);
    placed(&doc, e, tol)
}
fn plate(name: &str, r: f64, fail: bool, tol: Tol) -> ProfileDoc {
    let doc = Doc::empty_derived(name, tol);
    let (doc, p) = inserted(&doc, rectangle([0.0, 0.0], 0.12, 0.12), tol);
    let (doc, e) = inserted(&doc, Node::Extrude { profile: p.into(), distance: len_mm(0.008) }, tol);
    let (mut doc, from) = placed(&doc, e, tol);
    let mut tools = vec![];
    for i in 0..6 { for j in 0..6 {
        let (d, c) = cyl(&doc, 0.01 + 0.02 * i as f64, 0.01 + 0.02 * j as f64, r, len_mm(0.020), tol);
        doc = d; tools.push(c);
    }}
    if fail {
        let bad = Formula::div(len_mm(0.001), viewer::test_support::scl(0.0)).unwrap();
        let (d, c) = cyl(&doc, 0.3, 0.3, r, bad, tol);
        doc = d; tools.push(c);
    }
    let read = |n: RecipeNodeId| BodyRead::plain(Operand::from(n));
    let (doc, _) = inserted(&doc, Node::Subtract { from: read(from),
        tool: Bodies::spelled(tools.into_iter().map(read).collect()) }, tol);
    doc
}
/// The holed plate used downstream: three copies of it, stacked.
fn copies(name: &str, r: f64, fail: bool, tol: Tol) -> ProfileDoc {
    let mut doc = plate(name, r, fail, tol);
    let sub = *doc.ids().last().unwrap();
    for k in 1..4 {
        let at = Frame { translation: [0.0, 0.0, 0.05 * k as f64], ..Frame::IDENTITY };
        let at = editor_core::Placed::unmated(editor_core::test_support::moves_at(&at));
        doc = inserted(&doc, Node::place(BodyRead::plain(Operand::from(sub)),
            Operand::Var(VarId::WORLD), at.bundle()), tol).0;
    }
    doc
}
fn cpu() -> f64 {
    let s = std::fs::read_to_string("/proc/self/stat").unwrap();
    let f: Vec<&str> = s.rsplit(')').next().unwrap().split_whitespace().collect();
    (f[11].parse::<f64>().unwrap() + f[12].parse::<f64>().unwrap()) / 100.0
}
fn main() {
    let tol = Tol::witness();
    let dir = std::env::args().nth(1).unwrap();
    for (n, r, f) in [("plate", 0.004, false), ("standin", 0.006, true)] {
        std::fs::write(format!("{dir}/{n}.pncad"), save(&plate(n, r, f, tol), tol).unwrap()).unwrap();
    }
    for (n, r, f) in [("copies", 0.004, false), ("copies-standin", 0.006, true)] {
        std::fs::write(format!("{dir}/{n}.pncad"), save(&copies(n, r, f, tol), tol).unwrap()).unwrap();
    }
    if std::env::var("DOCS").is_ok() { return; }
    let run = |d: &ProfileDoc| { let t = Instant::now();
        let e = evaluate::<f64>(d, None, &CancelToken::new(), &EvalOptions { parallel: std::env::var("PAR").is_ok(), ..EvalOptions::default() }, tol);
        (t.elapsed().as_secs_f64(), e.outcome) };
    let (cheap, _) = { let d = Doc::empty_derived("cheap", tol);
        cyl(&d, 0.0, 0.0, 0.004, len_mm(0.01), tol) };
    let slow = plate("plate", 0.004, false, tol);
    run(&cheap);
    let med = |mut v: Vec<f64>| { v.sort_by(f64::total_cmp); (v.len(), v[v.len()/2], v[v.len()-1]) };
    println!("cheap alone (n, median, max s): {:?}", med((0..200).map(|_| run(&cheap).0).collect()));
    let c0 = cpu(); let s = run(&slow); println!("slow alone: {s:?}, cpu {:.2}", cpu() - c0);
    for k in 0..3 {
        let done = AtomicBool::new(false);
        std::thread::scope(|sc| {
            sc.spawn(|| { let s = run(&slow); done.store(true, Ordering::SeqCst); println!("slow beside cheap #{k}: {s:?}"); });
            std::thread::sleep(std::time::Duration::from_millis(50));
            let mut v = vec![];
            while !done.load(Ordering::SeqCst) { v.push(run(&cheap).0); std::thread::sleep(std::time::Duration::from_millis(5)); }
            println!("cheap beside slow: {:?}", med(v));
        });
    }
}
