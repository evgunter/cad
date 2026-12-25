//! **One corpus variable moved alone certifies**: the three that a
//! Boolean's search for a parting direction used to lose
//! (`topo::SeparatingRead::Apart`). Each leaf tried more directions of a
//! face pair than its witness did, decided every one, and was refused as
//! parted.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::drive::{ParamBoxVerdict, drive};
use editor_core::{
    AnalysisPolicy, Distribution, DocEdit, DriveConfig, FreeVar, ProfileDoc, VarRef, analyzed_box,
    apply,
};
use geom_core::Tol;

use crate::corpus;

/// `doc` driven with its `nth` continuous variable moved by `± half`;
/// `None` past its last.
fn moved(doc: &ProfileDoc, nth: usize, half: f64, max_leaves: usize) -> Option<ParamBoxVerdict> {
    let tol = Tol::witness();
    let (var, _) = doc
        .free_vars()
        .filter(|(_, free)| matches!(free, FreeVar::Continuous { .. }))
        .nth(nth)?;
    let edit = DocEdit::SetVarDistribution {
        var: VarRef::Id(var),
        distribution: Some(Distribution::Band {
            lo: -half,
            hi: half,
        }),
    };
    let doc = apply(doc, &edit, tol).expect("a band applies").doc;
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    Some(drive(&doc, &analyzed, &config, &stop, tol).expect("the nominal builds"))
}

fn certifies(doc: &ProfileDoc, nth: usize) {
    let verdict = moved(doc, nth, 1e-3, 4).expect("the document has the variable");
    let refused: Vec<_> = verdict.refused().iter().map(|l| &l.reason).collect();
    assert!(refused.is_empty(), "variable {nth}: {refused:?}");
}

#[test]
fn a_bosss_first_lost_variable() {
    certifies(&corpus::boss::document().doc, 1);
}

#[test]
fn a_bosss_second_lost_variable() {
    certifies(&corpus::boss::document().doc, 5);
}

#[test]
fn a_pipped_dies_lost_variable() {
    certifies(&corpus::die_pips::document().doc, 7);
}

/// What each variable of the document `CORPUS_DOC`, or of every one,
/// answers: `CORPUS_DOC=die_pips cargo nextest run -p editor-core
/// --run-ignored only -E 'test(what_each_variable_answers)' --no-capture`.
#[test]
#[ignore = "an instrument: prints each corpus variable's drive"]
fn what_each_variable_answers() {
    let only = std::env::var("CORPUS_DOC").ok();
    let asked = |name: &str| only.as_ref().is_none_or(|only| only == name);
    for d in corpus::documents().into_iter().filter(|d| asked(d.name)) {
        for nth in 0.. {
            let from = std::time::Instant::now();
            let Some(v) = moved(&d.doc, nth, 1e-3, 1) else {
                break;
            };
            let refused = v.refused().iter().map(|l| format!("{:?}", l.reason));
            let refused: Vec<String> = refused.map(|r| r.chars().take(160).collect()).collect();
            println!(
                "VAR {} {nth} | certified {} | {refused:?} | {:?}",
                d.name,
                v.certified().len(),
                from.elapsed()
            );
        }
    }
}
