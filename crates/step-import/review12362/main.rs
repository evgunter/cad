//! Shells of every small file of the corpus and of parts written and read
//! back, one line each.
#![allow(clippy::all, dead_code)]
use geom_core::{Point2, Tol, WorkAllowance};
use step_export::{StepOptions, step_string};
use step_import::{StepImport, import_step};
use sweep::test_support::cut_block::CutBlock;
use sweep::test_support::{corners, cylinder_of_arcs_at, finished, revolved_about_y_at};
use topo::AtRestBody;

fn read(text: &str) -> Option<AtRestBody<f64>> {
    match std::panic::catch_unwind(|| import_step(text, &step_import::ImportOptions::default(), Tol::witness())).ok()?.ok()? {
        StepImport::Solid { body, .. } => Some(body),
        _ => None,
    }
}
fn vol(b: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).map_or(f64::NAN, |m| m.enclosure.volume)
}
fn say(label: &str, body: &AtRestBody<f64>, t: f64) {
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::shell(body, t, Tol::witness(), WorkAllowance::ONE)));
    let what = match out {
        Err(_) => "PANIC".to_string(),
        Ok(Ok(o)) => format!("served {:.9e}", vol(&o.body)),
        Ok(Err(e)) => format!("refused {}", format!("{e:?}").chars().take(60).collect::<String>()),
    };
    println!("ROW {label} t{t:.3e}: {what}");
}
#[test]
fn read_back() {
    let tol = Tol::witness();
    let und = |a: f64, h: f64| CutBlock { block: [(0.0, 6.0), (0.0, 6.0), (0.0, 3.0)], cuts: vec![
        [(-1.0, a), (-1.0, 7.0), (-1.0, h)], [(6.0 - a, 7.0), (-1.0, 7.0), (-1.0, h)],
        [(-1.0, 7.0), (-1.0, a), (-1.0, h)], [(-1.0, 7.0), (6.0 - a, 7.0), (-1.0, h)],
        [(2.0, 4.0), (2.0, 4.0), (1.0, 4.0)]] };
    for h in [1.0, 0.99, 0.7] {
        let part = und(1.0, h);
        let text = step_string(&part.body(tol), &StepOptions::default(), tol).unwrap();
        let back = read(&text).expect("reads");
        for t in [0.2, 0.45] { println!("want {:.9e}", part.walls(t)); say(&format!("cup {h}"), &back, t); }
        let line = [(0.0, 0.0), (2.0, 0.0), (2.0, h), (3.0, h), (3.0, 3.0), (1.0, 3.0), (1.0, 1.0), (0.0, 1.0)];
        let turned = finished("cup", revolved_about_y_at::<f64>(corners(&line), sweep::Revolution::Full, tol), tol);
        let text = step_string(&turned, &StepOptions::default(), tol).unwrap();
        match read(&text) { Some(b) => { say("round itself", &turned, 0.2); say(&format!("round {h}"), &b, 0.2) } None => println!("round {h}: not read") }
    }
}
#[test]
fn corpus() {
    let mut todo = vec![std::path::PathBuf::from("tests/fixtures")];
    let mut files = vec![];
    while let Some(d) = todo.pop() { for e in std::fs::read_dir(d).unwrap() { let p = e.unwrap().path(); if p.is_dir() { todo.push(p) } else if p.extension().is_some_and(|x| x == "step" || x == "stp") && p.metadata().unwrap().len() < 80_000 { files.push(p) } } }
    files.sort();
    for p in files {
        let Ok(text) = std::fs::read_to_string(&p) else { continue };
        let Some(body) = read(&text) else { continue };
        let own = body.edges().filter(|&(k, _)| { let e = body.get_edge(k).unwrap(); body.get_half_edge(e.he_plus).unwrap().start == body.get_half_edge(e.he_minus).unwrap().start }).count();
        let size = vol(&body).abs().cbrt();
        if body.faces().count() > 60 { continue }
        for s in [0.01, 0.04, 0.1] { say(&format!("{} closed-edges {own}", p.file_name().unwrap().to_string_lossy()), &body, size * s); }
    }
}
