//! MEASUREMENT (not a gate): does a clearance assertion between two
//! adjacent links of the chain, written the way a user writes one,
//! make the links' interpenetration a violation — on the advisory
//! (`f64`) lane over the study's draws, and on the certified lane with
//! the symbolic tier off and on? Run with `--nocapture`; it prints.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::time::Instant;

use demo_tour::chain::study;
use pncad::analysis::{
    AnalysisPolicy, ClearanceVerdict, DEFAULT_SAMPLES, McConfig, ParamBox, SymbolicDials,
    analyzed_box, assertion_at, monte_carlo,
};
use pncad::document::{
    AssertionVerdict, ClearanceBounds, Dimension, DocEdit, Formula, Node, Operand, ProfileDoc,
    RecipeNodeId, Stop, apply,
};
use pncad::geom_core::Tol;

fn with_clearance(
    doc: &ProfileDoc,
    a: RecipeNodeId,
    b: RecipeNodeId,
    c: f64,
    tol: Tol,
) -> (ProfileDoc, RecipeNodeId) {
    let node = Node::clearance(
        Operand::Node(a),
        Operand::Node(b),
        ClearanceBounds::AtLeast(Formula::literal(c, Dimension::Length).expect("finite")),
    );
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        tol,
    )
    .expect("the clearance assertion applies");
    let id = applied.record.minted.expect("minted");
    (applied.doc, id)
}

fn verdict(v: &Option<AssertionVerdict<pncad::geom_core::Interval>>) -> String {
    match v {
        Some(AssertionVerdict::Clearance(report)) => match report.verdict() {
            ClearanceVerdict::Refused(r) => format!("REFUSED {} — {}", r.name(), r),
            other => format!("{} — {}", other.label(), report.render()),
        },
        other => format!("not a clearance verdict: {other:?}"),
    }
}

#[test]
#[ignore]
fn probe_adjacent_link_clearance() {
    let tol = Tol::witness();
    for links in [2usize, 4] {
        let chain = study(links, tol);
        for c in [0.0, 1.0e-6, 1.0e-5] {
            let mut doc = chain.doc.clone();
            let mut ids = Vec::new();
            for k in 0..links - 1 {
                let (d, id) = with_clearance(&doc, chain.bars[k], chain.bars[k + 1], c, tol);
                doc = d;
                ids.push(id);
            }
            let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
            // Advisory lane.
            let t0 = Instant::now();
            let config = McConfig {
                samples: DEFAULT_SAMPLES,
                parallel: true,
                ..McConfig::default()
            };
            let report = monte_carlo(&doc, &analyzed, &config, &Stop::default(), tol)
                .expect("the nominal builds");
            for (k, id) in ids.iter().enumerate() {
                let a = report
                    .assertions
                    .iter()
                    .find(|a| a.node == *id)
                    .expect("row");
                println!(
                    "PROBE links={links} c={c:e} pair={}-{} ADVISORY({} draws, {:.1}s): holds {} violated {} unevaluated {}",
                    k + 1,
                    k + 2,
                    report.samples,
                    t0.elapsed().as_secs_f64(),
                    a.holds,
                    a.violated,
                    a.unevaluated
                );
            }
            // Certified lane: the whole study as one leaf, and the
            // nominal point, tier off and on.
            let whole = ParamBox::of(&analyzed);
            let nominal = whole.at_nominal();
            for (bname, b) in [("whole-box", &whole), ("nominal", &nominal)] {
                for (lane, dials) in [
                    ("Interval", SymbolicDials::off()),
                    ("Sym", SymbolicDials::default()),
                ] {
                    for (k, id) in ids.iter().enumerate() {
                        let t0 = Instant::now();
                        let v = assertion_at(&doc, *id, b, dials.clone(), &Stop::default(), tol)
                            .expect("not stopped");
                        println!(
                            "PROBE links={links} c={c:e} pair={}-{} CERTIFIED {bname} {lane} ({:.1}s): {}",
                            k + 1,
                            k + 2,
                            t0.elapsed().as_secs_f64(),
                            verdict(&v)
                        );
                    }
                }
            }
        }
    }
}

macro_rules! census {
    ($doc:expr, $ev:expr, $bars:expr, $tol:expr) => {{
        use pncad::document::{CheckEvidence, CheckId, ChecksConfig, run_checks};
        let cfg = if std::env::var("PROBE_INSIDE").is_ok() {
            ChecksConfig {
                unproven_coincidence: pncad::document::Advisory::Off,
                ..ChecksConfig::default()
            }
        } else {
            ChecksConfig::default()
        };
        match run_checks($doc, $ev, &cfg, &Stop::default(), $tol) {
            Err(e) => Err(format!("{}", e.spoken($doc))),
            Ok(report) => {
                let at = |n| $bars.iter().position(|b| *b == n);
                let mut overlap = std::collections::BTreeSet::new();
                let mut unlocalized = 0usize;
                for f in &report.findings {
                    if let CheckEvidence::Interference { finding } = &f.evidence {
                        if let (Some(i), Some(j)) = (at(finding.a.node), at(finding.b.node)) {
                            overlap.insert((i.min(j) + 1, i.max(j) + 1));
                            if matches!(finding.overlap, pncad::document::Overlap::Unlocalized(_)) {
                                unlocalized += 1;
                            }
                        }
                    }
                }
                let at_rest = report
                    .findings
                    .iter()
                    .filter(|f| f.check == CheckId::AtRest)
                    .count();
                Ok((
                    overlap,
                    unlocalized,
                    at_rest,
                    report.spoken($doc).to_string(),
                ))
            }
        }
    }};
}

/// The `⊔` census over the product: which adjacent bar pairs it reports
/// overlapping, at nominal, at each of the study's draws (f64), and
/// over the whole box on the symbolic lane.
#[test]
fn probe_assemble_census() {
    use pncad::analysis::sample_offsets;
    use pncad::document::{CancelToken, EvalOptions, Evaluation, FreeValue, evaluate};
    use pncad::geom_core::{Interval, Sym};
    let tol = Tol::witness();
    let chain = study(4, tol);
    let bars = chain.bars.clone();
    let analyzed = analyzed_box(&chain.doc, &AnalysisPolicy::default());
    let ev: Evaluation<f64> = evaluate(
        &chain.doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let r0 = census!(&chain.doc, &ev, bars, tol).expect("runs");
    println!(
        "PROBE CENSUS f64 nominal: bar-bar overlaps {:?} unlocalized {} at-rest {}",
        r0.0, r0.1, r0.2
    );
    for (bname, b) in [
        ("nominal", ParamBox::of(&analyzed).at_nominal()),
        ("whole-box", ParamBox::of(&analyzed)),
    ] {
        let opts = EvalOptions {
            param_box: Some(std::sync::Arc::new(b)),
            ..EvalOptions::default()
        };
        let dials = SymbolicDials::default();
        let t0 = Instant::now();
        let (ev, _) = pncad::geom_core::sym::with_session_retry(
            dials.budget(),
            dials.rules,
            dials.retry,
            || {
                let ev: Evaluation<Sym<Interval>> =
                    evaluate(&chain.doc, None, &CancelToken::new(), &opts, tol);
                if std::env::var("PROBE_INSIDE").is_ok() {
                    let said = match census!(&chain.doc, &ev, bars, tol) {
                        Ok((o, u, n, _)) => {
                            format!("bar-bar overlaps {o:?} unlocalized {u} at-rest {n}")
                        }
                        Err(e) => format!("REFUSED {e}"),
                    };
                    println!("PROBE CENSUS Sym INSIDE {bname}: {said}");
                }
                ev
            },
        );
        let said = match census!(&chain.doc, &ev, bars, tol) {
            Ok((o, u, n, spoken)) => {
                format!("bar-bar overlaps {o:?} unlocalized {u} at-rest {n}\n{spoken}")
            }
            Err(e) => format!("REFUSED {e}"),
        };
        if std::env::var("PROBE_INSIDE").is_ok() {
            continue;
        }
        println!(
            "PROBE CENSUS Sym {bname} ({:.1}s): {}",
            t0.elapsed().as_secs_f64(),
            said.chars().take(6000).collect::<String>()
        );
    }
    if std::env::var("PROBE_INSIDE").is_ok() {
        return;
    }
    let config = McConfig {
        samples: DEFAULT_SAMPLES,
        ..McConfig::default()
    };
    let nominal: Vec<_> = analyzed.varying().map(|(v, p)| (v, p.nominal)).collect();
    let mut per_pair = std::collections::BTreeMap::<(usize, usize), usize>::new();
    let mut any = 0usize;
    let mut unloc = 0usize;
    let mut refused = 0usize;
    let t0 = Instant::now();
    for i in 0..config.samples {
        let offsets = sample_offsets(&chain.doc, &analyzed, &config, i).expect("sampleable");
        let mut doc = chain.doc.clone();
        for (var, value) in &nominal {
            doc = apply(
                &doc,
                &DocEdit::SetVarValue {
                    var: (*var).into(),
                    value: FreeValue::Continuous(value + offsets[var]),
                },
                tol,
            )
            .expect("value edit")
            .doc;
        }
        let ev: Evaluation<f64> = evaluate(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        );
        match census!(&doc, &ev, bars, tol) {
            Err(_) => refused += 1,
            Ok((o, u, ..)) => {
                if !o.is_empty() {
                    any += 1;
                }
                unloc += u;
                for p in o {
                    *per_pair.entry(p).or_default() += 1;
                }
            }
        }
    }
    println!(
        "PROBE CENSUS f64 over {} draws ({:.1}s): draws with any adjacent-bar overlap {any}, per pair {per_pair:?}, unlocalized bar-bar findings {unloc}, registry refused {refused}",
        config.samples,
        t0.elapsed().as_secs_f64()
    );
}
