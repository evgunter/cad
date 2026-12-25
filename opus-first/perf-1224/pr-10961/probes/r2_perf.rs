//! Reviewer probe: the last cut of a plate drilled one hole at a time,
//! evaluated over the run before it, for callgrind.
#![allow(clippy::all, clippy::pedantic, dead_code, unused_imports)]

use crate::blocks::block;
use crate::fixture::{self, len};
use editor_core::{
    Bodies, BodyRead, Evaluation, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram,
    RecipeNodeId,
};
use geom_core::Tol;

fn hole(
    doc: ProfileDoc,
    plate: RecipeNodeId,
    from: RecipeNodeId,
    x: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Circle {
                centre: [len(x), len(2.0)],
                radius: len(0.2),
            }],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(3.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, placed) = fixture::slid(doc, plate, ext, [0.0, 0.0, -1.0]);
    let read = |n: RecipeNodeId| BodyRead::plain(Operand::Node(n));
    fixture::insert(
        doc,
        Node::Subtract {
            from: read(from),
            tool: Bodies::spelled(vec![read(placed)]),
        },
    )
}

#[inline(never)]
fn r2_measured_last_cut(doc: &ProfileDoc, prior: &Evaluation<f64>) -> Evaluation<f64> {
    fixture::run_with_prior(doc, prior)
}

#[test]
fn r2_perf_last_cut() {
    let Some(n) = std::env::var("R2_HOLES")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
    else {
        return;
    };
    let doc = ProfileDoc::empty_derived("r2-perf", Tol::witness());
    let (mut doc, plate) = block(doc, (0.0, f64::from(n) + 1.0), (0.0, 4.0), 0.5);
    let mut end = plate;
    for i in 1..n {
        let (d, cut) = hole(doc, plate, end, f64::from(i));
        doc = d;
        end = cut;
    }
    let prior = fixture::run(&doc, &editor_core::EvalOptions::default());
    assert!(prior.stand(end).is_ok(), "{:?}", prior.node_error(end));
    let (doc, last) = hole(doc, plate, end, f64::from(n));
    if let Ok(go) = std::env::var("R2_GO") {
        println!("R2_READY {}", std::process::id());
        use std::io::Write;
        std::io::stdout().flush().unwrap();
        while !std::path::Path::new(&go).exists() {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    }
    let ev = r2_measured_last_cut(&doc, &prior);
    assert!(ev.stand(last).is_ok(), "{:?}", ev.node_error(last));
    let rows = ev.table_at(last).map(|t| t.iter().count());
    println!("R2_DONE holes {n} rows {rows:?}");
}
