//! NEVER MERGE. The certification sweep of the switch's deletion: each case
//! is one document over a narrow box (`ZZ_H` half-width, default eps/16),
//! driven with 8 leaves. `ZZ_CASE` is a case's index or its name
//! (`zz_list` prints both), `zz_case` drives it and prints where each node's
//! record parts from the witness's, and `zz_hist::zz_part` prints both
//! records around the parting.
//!
//! Trimmed. A case is built only when it is driven: `ZZ_SET=narrow` (the default) is
//! the list above, `ZZ_SET=every` that list with every variable singly,
//! `ZZ_SET=wide` the one at real widths, `ZZ_LEAVES` the leaf
//! budget (8), several cases go in one process as `ZZ_CASE='a;b'`, and `zz_vars` prints each wide case's boxed variables.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, unused)]
use crate::fixture::{self, Recorder, len};
use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, CancelToken, Dimension, Distribution, DocEdit, EvalOptions, Evaluation, Formula,
    FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, TargetAxis,
    UnitSym, VarId, VarName, evaluate,
};
use geom_core::{Interval, Sym, SymRules, Tol};
use std::collections::BTreeMap;
use std::sync::Arc;
type SI = Sym<Interval>;

fn uni(h: f64) -> Distribution {
    Distribution::Uniform { lo: -h, hi: h }
}
fn vars(doc: &ProfileDoc) -> Vec<(VarId, f64)> {
    doc.free_vars()
        .filter_map(|(id, p)| match *p {
            FreeVar::Continuous { value, .. } => Some((id, value)),
            _ => None,
        })
        .collect()
}
/// `doc` with the variables of `h` boxed at those half-widths and no other.
fn boxed_by(doc: &ProfileDoc, h: &BTreeMap<VarId, f64>) -> ProfileDoc {
    let mut d = doc.clone();
    for id in vars(doc).into_iter().map(|v| v.0) {
        let distribution = h.get(&id).map(|h| uni(*h));
        let held = d.free_vars().any(|(i, p)| {
            i == id
                && matches!(
                    p,
                    FreeVar::Continuous {
                        distribution: Some(_),
                        ..
                    }
                )
        });
        if distribution.is_none() && !held {
            continue;
        }
        d = d
            .apply(
                &DocEdit::SetVarDistribution {
                    var: editor_core::VarRef::Id(id),
                    distribution,
                },
                Tol::witness(),
            )
            .expect("distribution")
            .doc;
    }
    d
}
fn boxed(doc: &ProfileDoc, ids: &[VarId], h: f64) -> ProfileDoc {
    boxed_by(doc, &ids.iter().map(|i| (*i, h)).collect())
}
/// Each of `ids` boxed at `w` of its own value. A variable at zero has no
/// value to be relative to: it takes `w` of the smallest nonzero value of its
/// dimension in the document, or `w` itself where there is none.
fn relative(doc: &ProfileDoc, ids: &[VarId], w: f64) -> ProfileDoc {
    let all: Vec<(VarId, Dimension, f64)> = doc
        .free_vars()
        .filter_map(|(id, p)| match *p {
            FreeVar::Continuous { dim, value, .. } => Some((id, dim, value.abs())),
            _ => None,
        })
        .collect();
    let h = all
        .iter()
        .filter(|(id, ..)| ids.contains(id))
        .map(|(id, dim, v)| {
            let of = if *v > 0.0 {
                *v
            } else {
                let least = all
                    .iter()
                    .filter(|(_, d, v)| d == dim && *v > 0.0)
                    .map(|x| x.2)
                    .fold(f64::INFINITY, f64::min);
                if least.is_finite() { least } else { 1.0 }
            };
            (*id, w * of)
        })
        .collect();
    boxed_by(doc, &h)
}
type Build = Box<dyn Fn() -> ProfileDoc>;
type Cases = Vec<(String, Build)>;
fn put(out: &mut Cases, n: impl Into<String>, f: impl Fn() -> ProfileDoc + 'static) {
    out.push((n.into(), Box::new(f)));
}
/// A corpus document's sets of boxed variables: all, and up to four singly;
/// each singly in the `every` list (the narrow one, whole) and the wide one.
fn sets(name: &str, doc: &ProfileDoc) -> Vec<(String, Vec<VarId>)> {
    let ids: Vec<VarId> = vars(doc).iter().map(|x| x.0).collect();
    if ids.is_empty() {
        println!("NOVARS {name}");
        return vec![];
    }
    let mut out = vec![(format!("{name}#all{}", ids.len()), ids.clone())];
    if std::env::var("ZZ_SET").is_ok_and(|s| s != "narrow") {
        out.extend(
            ids.iter()
                .enumerate()
                .map(|(i, id)| (format!("{name}#v{i}"), vec![*id])),
        );
        return out;
    }
    let k = ids.len().min(4);
    for j in 0..k {
        let i = (2 * j + 1) * ids.len() / (2 * k);
        out.push((format!("{name}#v{i}"), vec![ids[i]]));
    }
    out
}
#[test]
fn zz_case() {
    let widths: Vec<f64> = std::env::var("ZZ_W").unwrap().split(',').map(|w| w.parse().unwrap()).collect();
    let want: Vec<String> = std::env::var("ZZ_CASE").unwrap().split(';').map(String::from).collect();
    for cd in crate::corpus::documents() {
        for (n, ids) in sets(cd.name, &cd.doc) {
            for w in &widths {
                let name = format!("{n}~{w:e}");
                if want.contains(&name) {
                    one(&name, &relative(&cd.doc, &ids, *w));
                }
            }
        }
    }
}
fn one(name: &str, doc: &ProfileDoc) {
    let tol = Tol::witness();
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let t = std::time::Instant::now();
    let v = drive(doc, &analyzed, &DriveConfig { max_leaves: std::env::var("ZZ_LEAVES").map_or(8, |n| n.parse().unwrap()), parallel: false, ..DriveConfig::default() }, &editor_core::Stop::default(), tol);
    let secs = t.elapsed().as_secs_f64();
    match v {
        Err(e) => println!("ROW {name}|DRIVE-ERR|{}|{secs:.2}", format!("{e:?}").chars().take(300).collect::<String>()),
        Ok(v) => {
            let r = v.receipt();
            let why = v.refused().first().map(|l| format!("{:?}", l.reason).chars().take(700).collect::<String>()).unwrap_or_default();
            println!("ROW {name}|c{} r{} s{}|{why}|{secs:.2}", r.certified, r.refused, r.splits);
        }
    }
}
