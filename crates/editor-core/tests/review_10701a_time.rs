//! Review of PR 10701, A: what a run costs.
//! Prints; asserts nothing. Run by name, in release.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::{
    blocks::block,
    corpus,
    fixture::{self, on_pool},
};
use editor_core::{CancelToken, EvalOptions, ProfileDoc, RecipeNodeId};
use geom_core::Tol;
use std::time::Instant;

fn wide(n: u32) -> ProfileDoc {
    (0..n).fold(
        ProfileDoc::empty_derived("rev-wide", Tol::witness()),
        |doc, k| {
            let at = 2.0 * f64::from(k);
            block(doc, (at, at + 1.0), (0.0, 1.0), 0.5).0
        },
    )
}
/// A shelf of brackets: a base with posts, each a copy, unioned a few at a time.
fn shelf(n: u32) -> ProfileDoc {
    let tol = Tol::witness();
    (0..n).fold(ProfileDoc::empty_derived("rev-shelf", tol), |doc, k| {
        let at = 2.0 * f64::from(k);
        let (doc, base) = block(doc, (at, at + 1.0), (0.0, 1.0), 0.5);
        let (doc, base) = fixture::insert(doc, fixture::stood(base));
        let (doc, post) = block(doc, (at + 0.25, at + 0.5), (0.25, 0.5), 0.5);
        let (doc, post) = fixture::slid(doc, base, post, [0.0, 0.0, 0.31]);
        fixture::insert(
            doc,
            editor_core::Node::Union {
                members: editor_core::Bodies::spelled(vec![base.into(), post.into()]),
            },
        )
        .0
    })
}
/// A chain of cuts, each reading the one before.
fn chain(n: u32) -> ProfileDoc {
    let tol = Tol::witness();
    let doc = ProfileDoc::empty_derived("rev-chain", tol);
    let (doc, stock) = block(doc, (0.0, 2.0 * f64::from(n)), (0.0, 1.0), 1.0);
    let mut on = stock;
    let mut doc = doc;
    for k in 0..n {
        let at = 2.0 * f64::from(k) + 0.3;
        let (d, tool) = block(doc, (at, at + 0.6), (0.2, 0.7), 1.0);
        let (d, tool): (_, RecipeNodeId) = fixture::slid(d, stock, tool, [0.0, 0.0, 0.55]);
        let (d, cut) = fixture::insert(
            d,
            editor_core::Node::Subtract {
                from: on.into(),
                tool: tool.into(),
            },
        );
        doc = d;
        on = cut;
    }
    doc
}
fn time(doc: &ProfileDoc, parallel: bool, threads: usize, runs: usize) -> [f64; 3] {
    let opts = EvalOptions {
        parallel,
        ..EvalOptions::default()
    };
    let mut ms: Vec<f64> = on_pool(threads, || {
        (0..runs + 2)
            .map(|_| {
                let t = Instant::now();
                let ev = editor_core::evaluate::<f64>(
                    doc,
                    None,
                    &CancelToken::new(),
                    &opts,
                    Tol::witness(),
                );
                let t = t.elapsed().as_secs_f64() * 1e3;
                drop(ev);
                t
            })
            .skip(2)
            .collect()
    });
    ms.sort_by(f64::total_cmp);
    [ms[ms.len() / 10], ms[ms.len() / 2], ms[ms.len() * 9 / 10]]
}
#[test]
#[ignore = "a measurement"]
fn time_whole_runs() {
    let t = Instant::now();
    let mut docs: Vec<(String, ProfileDoc)> = vec![
        ("wide60".into(), wide(60)),
        ("wide200".into(), wide(200)),
        ("shelf20".into(), shelf(20)),
        ("chain6".into(), chain(6)),
    ];
    if std::env::var("CORPUS").is_ok() {
        docs = corpus::documents()
            .into_iter()
            .map(|d| (d.name.to_owned(), d.doc))
            .collect();
    }
    println!("T documents built in {:?}", t.elapsed());
    for (name, doc) in docs {
        let runs = std::env::var("RUNS")
            .ok()
            .and_then(|r| r.parse().ok())
            .unwrap_or(20);
        let show = |x: [f64; 3]| format!("{:8.2} [{:.2} {:.2}]", x[1], x[0], x[2]);
        println!(
            "T {name:28} n={:4} serial {} p4 {} p8 {}",
            doc.ids().len(),
            show(time(&doc, false, 4, runs)),
            show(time(&doc, true, 4, runs)),
            show(time(&doc, true, 8, runs))
        );
    }
}

/// A part whose last operation is its slow one, canceled at tenths of its
/// build: how often the next run builds the part again though the last
/// operation had begun, by when the cancel came. Prints.
#[test]
#[ignore = "a measurement"]
fn a_part_canceled_in_its_last_operation_is_built_again() {
    use editor_core::{Bodies, Node};
    let tol = Tol::witness();
    let (mut part, stock) = block(
        ProfileDoc::empty_derived("rev-slow-part", tol),
        (0.0, 40.0),
        (0.0, 40.0),
        1.0,
    );
    let mut members = vec![stock.into()];
    for k in 0..5u32 {
        for j in 0..5u32 {
            let (x, y) = (3.0 * f64::from(k) + 0.37, 3.0 * f64::from(j) + 0.41);
            let (p, b) = block(part, (x, x + 1.0), (y, y + 1.0), 1.0);
            let (p, b) = fixture::slid(p, stock, b, [0.0, 0.0, 0.53]);
            part = p;
            members.push(b.into());
        }
    }
    let (part, union) = fixture::insert(
        part,
        Node::Union {
            members: Bodies::spelled(members),
        },
    );
    let (part, _) = fixture::insert(part, fixture::stood(union));
    let mut store = fixture::resolver::PartStore::default();
    let part = store.insert(part, tol);
    let (doc, _) = fixture::insert(
        ProfileDoc::empty_derived("rev-asm", tol),
        fixture::mated_instance(part),
    );
    let opts = fixture::resolver::with_resolver(store);
    let t = Instant::now();
    let whole = editor_core::evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, tol).unwrap();
    let whole_t = t.elapsed();
    println!(
        "P whole {whole_t:?}, {} parts, ok {}",
        whole.part_evaluations,
        whole.stands().all(|(_, s)| s.is_ok())
    );
    for tenth in 1..10u32 {
        let cancel = CancelToken::new();
        let stop = cancel.clone();
        let at = whole_t * tenth / 10;
        let h = std::thread::spawn(move || {
            std::thread::sleep(at);
            stop.cancel();
        });
        let t = Instant::now();
        let ran = editor_core::evaluate::<f64>(&doc, None, &cancel, &opts, tol);
        let took = t.elapsed();
        h.join().unwrap();
        let next = match &ran {
            Ok(ev) => editor_core::evaluate::<f64>(&doc, Some(ev), &CancelToken::new(), &opts, tol),
            Err(run) => {
                editor_core::evaluate::<f64>(&doc, Some(run), &CancelToken::new(), &opts, tol)
            }
        }
        .unwrap();
        println!(
            "P canceled at {tenth}/10: run ended after {took:?} ({}), next run builds {} parts",
            if ran.is_ok() { "whole" } else { "stopped" },
            next.part_evaluations
        );
    }
}
