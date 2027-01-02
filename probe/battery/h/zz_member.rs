//! NEVER MERGE. The members of a certified box, at `f64` on main: `ZZ_CASE`
//! names wide cases (`a;b`), each a document with boxed variables. For each
//! variable alone, and each offset, whether every node builds, whether the
//! nodes' certifying records equal the nominal's, and the finish record and
//! census findings of the product's gather.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, unused)]
use editor_core::{
    CancelToken, ChecksConfig, DocEdit, EvalOptions, Evaluation, FreeValue, FreeVar, ProfileDoc,
    RecipeNodeId,
};
use editor_core::test_support::evaluate;
use geom_core::Tol;
use std::collections::BTreeMap;

struct Seen {
    errors: Vec<String>,
    record: Vec<(RecipeNodeId, Vec<String>)>,
    gather: Result<Vec<String>, String>,
    findings: Vec<String>,
}
fn see(doc: &ProfileDoc) -> Seen {
    let tol = Tol::witness();
    let ev: Evaluation<f64> =
        evaluate(doc, None, &CancelToken::new(), &EvalOptions::default(), tol);
    let short = |s: String| s.chars().take(260).collect::<String>();
    let mut errors = vec![];
    let mut record = vec![];
    for id in &ev.order {
        if let Some(e) = ev.node_error(*id) {
            errors.push(short(format!("{id:?} {:?}", e.kind)));
        }
        if let Some(v) = ev.stand(*id).ok().map(|r| r.verdicts()) {
            record.push((*id, v.iter().map(|v| format!("{v:?}")).collect()));
        }
    }
    // Each node's own record holds its finish where every node finishes; no gather is finished apart.
    let gather: Result<Vec<String>, String> = Err("read at its node".to_owned());
    let findings = match editor_core::run_checks(
        doc,
        &ev,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        tol,
    ) {
        Ok(r) => r
            .findings
            .iter()
            .map(|f| short(format!("{:?}", f.evidence)))
            .collect(),
        Err(e) => vec![short(format!("CHECKS {e:?}"))],
    };
    Seen {
        errors,
        record,
        gather,
        findings,
    }
}
fn part(a: &[String], b: &[String]) -> Option<String> {
    let c = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    (c < a.len().max(b.len())).then(|| {
        let same = |v: &[String]| v.get(c).cloned().unwrap_or_else(|| "end".into());
        fn counts(v: &[String]) -> BTreeMap<&str, i64> {
            let mut m: BTreeMap<&str, i64> = BTreeMap::new();
            for x in v {
                *m.entry(x.as_str()).or_default() += 1;
            }
            m
        }
        let (ca, cb) = (counts(a), counts(b));
        let mut diff: Vec<String> = ca
            .keys()
            .chain(cb.keys())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .filter_map(|k| {
                let d = cb.get(*k).unwrap_or(&0) - ca.get(*k).unwrap_or(&0);
                (d != 0).then(|| format!("{d:+} {k}"))
            })
            .collect();
        diff.truncate(40);
        format!(
            "{c} of {}/{}: {} | {} DIFF {diff:?}",
            a.len(),
            b.len(),
            same(a),
            same(b)
        )
    })
}
#[test]
fn zz_member() {
    let all = crate::zz_sweep::cases();
    let long = std::env::var("ZZ_LONG").is_ok();
    for want in std::env::var("ZZ_CASE").unwrap().split(';') {
        let doc = all.iter().find(|(n, _)| n == want).expect("a case").1();
        let boxed: Vec<_> = doc
            .free_vars()
            .filter_map(|(id, p)| match p {
                FreeVar::Continuous {
                    value,
                    distribution: Some(editor_core::Distribution::Uniform { hi, .. }),
                    ..
                } => Some((id, *value, *hi)),
                _ => None,
            })
            .collect();
        let nominal = see(&doc);
        println!(
            "== {want} errors {:?} records {} gather {} findings {:?}",
            nominal.errors,
            nominal.record.iter().map(|r| r.1.len()).sum::<usize>(),
            nominal
                .gather
                .as_ref()
                .map_or_else(Clone::clone, |v| format!("ok {}", v.len())),
            nominal.findings
        );
        for (id, value, h) in boxed {
            let key = format!("{id:?}");
            if long {
                for n in doc.ids() {
                    let s = format!("{:?}", doc.node(n).unwrap());
                    if let Some(p) = s.find(&key) {
                        println!(
                            "USE {n:?} at {p} of {}: {}",
                            s.len(),
                            s.chars().take(6000).collect::<String>()
                        );
                    }
                }
            }
            let offsets: Vec<f64> = if long {
                [1e-9, 1e-7, 1e-5, 1e-4]
                    .iter()
                    .flat_map(|x| [-x, *x])
                    .collect()
            } else {
                std::env::var("ZZ_AT").map_or_else(
                    |_| vec![-h, -0.5 * h, -1e-3 * h, 1e-3 * h, 0.5 * h, h],
                    |a| {
                        a.split(',')
                            .map(|f| f.parse::<f64>().unwrap() * h)
                            .collect()
                    },
                )
            };
            for at in offsets {
                let moved = doc
                    .apply(
                        &DocEdit::SetVarValue {
                            var: editor_core::VarRef::Id(id),
                            value: FreeValue::Continuous(value + at),
                        },
                        Tol::witness(),
                    )
                    .expect("moves")
                    .doc;
                let m = see(&moved);
                let records: Vec<String> = nominal
                    .record
                    .iter()
                    .zip(&m.record)
                    .filter_map(|((n, a), (_, b))| part(a, b).map(|p| format!("{n:?} {p}")))
                    .collect();
                let gather = match (&nominal.gather, &m.gather) {
                    (Ok(a), Ok(b)) => {
                        part(a, b).map_or_else(|| "same".to_owned(), |p| format!("PARTS {p}"))
                    }
                    (a, b) => format!(
                        "{:?} -> {:?}",
                        a.as_ref().map(Vec::len),
                        b.as_ref().map(Vec::len)
                    ),
                };
                let findings = if m.findings == nominal.findings {
                    "same".to_owned()
                } else {
                    format!("{:?}", m.findings)
                };
                println!(
                    "MEMBER {want} {value:e}{at:+e} errors {:?} records {} | gather {gather} | findings {findings}",
                    m.errors,
                    if records.is_empty() {
                        "same".to_owned()
                    } else {
                        format!("PART {records:?}")
                    },
                );
            }
        }
    }
}

/// `ZZ_CASE` at the member `ZZ_OFF` metres from its nominal: the checks'
/// report in its own words, and each interference's two copies and overlap.
#[test]
fn zz_say() {
    let all = crate::zz_sweep::cases();
    let off: f64 = std::env::var("ZZ_OFF").unwrap().parse().unwrap();
    for want in std::env::var("ZZ_CASE").unwrap().split(';') {
        let doc = all.iter().find(|(n, _)| n == want).expect("a case").1();
        let (id, value) = doc
            .free_vars()
            .find_map(|(id, p)| match p {
                FreeVar::Continuous {
                    value,
                    distribution: Some(_),
                    ..
                } => Some((id, *value)),
                _ => None,
            })
            .unwrap();
        let doc = doc
            .apply(
                &DocEdit::SetVarValue {
                    var: editor_core::VarRef::Id(id),
                    value: FreeValue::Continuous(value + off),
                },
                Tol::witness(),
            )
            .expect("moves")
            .doc;
        let ev: Evaluation<f64> = evaluate(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        let report = editor_core::run_checks(
            &doc,
            &ev,
            &ChecksConfig::default(),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the checks run");
        println!("REPORT {want} {value}{off:+e}\n{}", report.spoken(&doc));
        for f in &report.findings {
            if let editor_core::CheckEvidence::Interference { finding } = &f.evidence {
                println!("SAY {want} {value}{off:+e}");
                println!(
                    "  a {:?}\n  b {:?}\n  overlap {:?}",
                    finding.a, finding.b, finding.overlap
                );
            }
        }
    }
}

/// What each variable of the corpus documents named in `ZZ_CASE` (`a;b`) is:
/// its index, value, dimension, and the first node or definition reading it.
#[test]
fn zz_uses() {
    let want: Vec<String> = std::env::var("ZZ_CASE")
        .unwrap()
        .split(';')
        .map(str::to_owned)
        .collect();
    for cd in crate::corpus::documents() {
        if !want.iter().any(|w| w == cd.name) {
            continue;
        }
        let vars: Vec<_> = cd
            .doc
            .free_vars()
            .filter_map(|(id, p)| match p {
                FreeVar::Continuous { value, dim, .. } => Some((id, *value, *dim)),
                _ => None,
            })
            .collect();
        let nodes: Vec<_> = cd
            .doc
            .ids()
            .into_iter()
            .map(|n| (n, format!("{:?}", cd.doc.node(n).unwrap())))
            .collect();
        for (i, (id, value, dim)) in vars.iter().enumerate() {
            let key = format!("{id:?}");
            let by: Vec<String> = nodes
                .iter()
                .filter_map(|(n, s)| {
                    s.find(&key).map(|p| {
                        let from = s[..p].char_indices().rev().nth(45).map_or(0, |c| c.0);
                        let kind = s.split([' ', '(', '{']).next().unwrap_or("");
                        format!(
                            "{kind}@{} ..{}",
                            format!("{n:?}")
                                .chars()
                                .skip(35)
                                .take(5)
                                .collect::<String>(),
                            &s[from..p]
                        )
                    })
                })
                .collect();
            println!(
                "USES {} {i} {value} {dim:?} n{} {:?}",
                cd.name,
                by.len(),
                by.first()
            );
        }
    }
}

/// `ZZ_CASE` boxed on one side of its nominal, `ZZ_LO` to `ZZ_HI` metres from
/// it, each `;` side in turn, at each leaf budget of `ZZ_N`: the drive's row
/// and what the first refused leaf leaves open.
#[test]
fn zz_side() {
    use editor_core::Distribution;
    use editor_core::analysis::{AnalysisPolicy, analyzed_box};
    use editor_core::drive::{DriveConfig, drive};
    use geom_core::{Interval, Sym, SymRules};
    let tol = Tol::witness();
    let all = crate::zz_sweep::cases();
    let num = |k: &str| std::env::var(k).unwrap().parse::<f64>().unwrap();
    let (lo, hi) = (num("ZZ_LO"), num("ZZ_HI"));
    for want in std::env::var("ZZ_CASE").unwrap().split(';') {
        let doc = all.iter().find(|(n, _)| n == want).expect("a case").1();
        let (id, value) = doc
            .free_vars()
            .find_map(|(id, p)| match p {
                FreeVar::Continuous { value, distribution: Some(_), .. } => Some((id, *value)),
                _ => None,
            })
            .unwrap();
        for side in [-1.0, 1.0] {
            let var = || editor_core::VarRef::Id(id);
            let mid = value + side * 0.5 * (lo + hi);
            let h = 0.5 * (hi - lo);
            let doc = doc
                .apply(&DocEdit::SetVarValue { var: var(), value: FreeValue::Continuous(mid) }, tol)
                .expect("moves")
                .doc
                .apply(
                    &DocEdit::SetVarDistribution {
                        var: var(),
                        distribution: Some(Distribution::Uniform { lo: -h, hi: h }),
                    },
                    tol,
                )
                .expect("boxes")
                .doc;
            let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
            for n in std::env::var("ZZ_N").unwrap().split(',') {
                let t = std::time::Instant::now();
                let v = drive(
                    &doc,
                    &analyzed,
                    &DriveConfig {
                        max_leaves: n.parse().unwrap(),
                        parallel: false,
                        ..DriveConfig::default()
                    },
                    &editor_core::Stop::default(),
                    tol,
                )
                .expect("drives");
                let c = v.receipt();
                println!(
                    "SIDE {want}|{}|{value}|n{n}|c{} r{} s{}|{:?}|{:.1}",
                    if side < 0.0 { "below" } else { "above" },
                    c.certified,
                    c.refused,
                    c.splits,
                    v.accounting().certified,
                    t.elapsed().as_secs_f64()
                );
                let Some(leaf) = v.refused().first() else { continue };
                println!("  WHY {:?}", leaf.reason);
                println!("  BOX {:?}", leaf.box_);
                let o = EvalOptions {
                    param_box: Some(std::sync::Arc::new(leaf.box_.clone())),
                    ..EvalOptions::default()
                };
                geom_core::sym::with_session_rules(
                    DriveConfig::default().symbolic.budget(),
                    SymRules::shipped(),
                    || {
                        let ev: Evaluation<Sym<Interval>> =
                            evaluate(&doc, None, &CancelToken::new(), &o, tol);
                        for id in &ev.order {
                            if let Some(e) = ev.stand(*id).ok().map(|s| s.escalations()) {
                                let mut m: BTreeMap<String, usize> = BTreeMap::new();
                                for x in e.iter() {
                                    *m.entry(format!("{:?}", x.predicate())).or_default() += 1;
                                }
                                if let Some(x) = e.iter().next() {
                                    println!("  OPEN {id:?} {m:?} first {x:?}");
                                }
                            }
                            if let Some(e) = ev.node_error(*id) {
                                let s = format!("{} || {:?}", e.kind_spoken(&doc, &ev), e.kind);
                                println!("  ERR {}", s.chars().take(1500).collect::<String>());
                            }
                        }
                    },
                );
            }
        }
    }
}
