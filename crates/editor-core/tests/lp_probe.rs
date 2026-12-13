//! lane-partings probe (scratch, not committed).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use editor_core::test_support::lanes_at_the_nominal;
use editor_core::{AnalysisPolicy, DocEdit, Distribution, DriveConfig, FreeVar, ProfileDoc, VarRef, VerdictVector, analyzed_box, apply};
use geom_core::Tol;
use crate::corpus::{self, CorpusDoc};

fn driven(doc: &ProfileDoc) -> ProfileDoc {
    let Some((var, value)) = doc.free_vars().find_map(|(id, free)| match free {
        FreeVar::Continuous { value, .. } => Some((id, *value)), _ => None }) else { return doc.clone() };
    let half = value.abs().max(1.0) * 1e-3;
    let edit = DocEdit::SetVarDistribution { var: VarRef::Id(var), distribution: Some(Distribution::Band { lo: -half, hi: half }) };
    apply(doc, &edit, Tol::witness()).unwrap().doc
}
fn dump(d: &CorpusDoc) {
    let doc = driven(&d.doc);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let [a, b]: [VerdictVector; 2] = lanes_at_the_nominal(&doc, &analyzed, &DriveConfig::default(), Tol::witness()).unwrap();
    let w: usize = std::env::var("LP_W").ok().and_then(|s| s.parse().ok()).unwrap_or(12);
    let Some(k) = (0..a.rows.len().max(b.rows.len())).find(|&k| a.rows.get(k) != b.rows.get(k)) else { eprintln!("{}: EQUAL", d.name); return };
    let (ra, rb) = (a.rows.get(k), b.rows.get(k));
    let kind = ra.or(rb).and_then(|r| d.doc.node(r.node)).map(corpus::node_kind);
    eprintln!("==== {} row {k} node {:?} kind {:?} out {:?} / {:?} len {} / {}", d.name, ra.map(|r| r.node), kind,
        ra.map(|r| &r.outcome), rb.map(|r| &r.outcome), ra.map_or(0, |r| r.verdicts.len()), rb.map_or(0, |r| r.verdicts.len()));
    let (va, vb) = (ra.map(|r| &r.verdicts[..]).unwrap_or(&[]), rb.map(|r| &r.verdicts[..]).unwrap_or(&[]));
    let s = va.iter().zip(vb).position(|(x, y)| x != y).unwrap_or(va.len().min(vb.len()));
    let mut ca = std::collections::BTreeMap::<&str,(i32,i32)>::new();
    for v in va { ca.entry(v.predicate).or_default().0 += 1; }
    for v in vb { ca.entry(v.predicate).or_default().1 += 1; }
    for (k,(x,y)) in &ca { if x != y { eprintln!("COUNT {k} {x}:{y}"); } }
    if let Ok(path) = std::env::var("LP_FULL") {
        let f = |v: &[geom_core::k_stats::Verdict]| v.iter().map(|v| format!("{}:{:?}:{:?}", v.predicate, v.sign, v.role)).collect::<Vec<_>>().join("\n");
        std::fs::write(format!("{path}/{}.f64", d.name), f(va)).unwrap();
        std::fs::write(format!("{path}/{}.box", d.name), f(vb)).unwrap();
    }
    let lo = s.saturating_sub(w);
    for i in lo..(s + w) {
        let f = |v: &[geom_core::k_stats::Verdict]| v.get(i).map_or("-".to_owned(), |v| format!("{}:{:?}:{:?}", v.predicate, v.sign, v.role));
        eprintln!("{}{i:5} {:60} {}", if i == s { ">" } else { " " }, f(va), f(vb));
    }
}
macro_rules! probes { ($($n:ident: $d:expr;)*) => { $( #[test] fn $n() { dump(&$d); } )* } }
probes! {
    boss_union: corpus::boss::document();
    die_fillet: corpus::die_fillet::document();
    die_pips: corpus::die_pips::document();
    axis_projection: corpus::axis_projection::document();
    path_sweeps: corpus::path_sweeps::document();
    revolves_on_one_axis: corpus::revolves_on_one_axis::document();
    cup: corpus::cup::document();
    vessel: corpus::vessel::document();
    die_tool: corpus::die_tool::document();
    die_composed: corpus::die_composed::document();
    die_composed_tour: corpus::die_composed_tour::document();
}
