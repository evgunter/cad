//! PROBE (M28, boxfinish/probe-read-cost): growing documents driven over
//! a box, for the cost of reading the expression at scale. Driven by
//! env (`M28_DOC`, `M28_N`, `M28_K`, `M28_W`, `M28_LEAVES`); the
//! per-read and per-leaf lines go to `BOXFINISH_M28=<file>`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use crate::fixture::{Recorder, len};

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc,
    ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;

fn vname(s: String) -> VarName {
    VarName::from_static(Box::leak(s.into_boxed_str()))
}

fn declare(r: &mut Recorder, n: &str, value: f64, half: Option<f64>) -> Formula {
    let nm = vname(n.to_owned());
    r.push(DocEdit::DeclareVar {
        name: nm.clone(),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: half.map(|w| Distribution::Uniform { lo: -w, hi: w }),
        }),
    });
    Formula::named(nm, Dimension::Length)
}

fn rect(w: f64, h: f64) -> LoopProgram<Formula> {
    LoopProgram::polygon([(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]).expect("finite corners")
}

/// A plate of `n` holes on a grid of pitch 1 (`cols` across), hole `i`'s
/// radius the parameter `r{i % k}` (nominal 0.25, ±`w`), extruded by the
/// parameter `depth` (±`w`) when `depth_param`, else by 0.5.
fn plate(n: usize, cols: usize, k: usize, w: f64, depth_param: bool) -> ProfileDoc {
    let mut r = Recorder::new();
    let radii: Vec<Formula> = (0..k).map(|j| declare(&mut r, &format!("r{j}"), 0.25, Some(w))).collect();
    let depth = if depth_param { declare(&mut r, "depth", 0.5, Some(w)) } else { len(0.5) };
    let rows = n.div_ceil(cols);
    let mut loops = vec![rect(cols as f64, rows as f64)];
    for i in 0..n {
        let (cx, cy) = ((i % cols) as f64 + 0.5, (i / cols) as f64 + 0.5);
        loops.push(LoopProgram::Circle { centre: [len(cx), len(cy)], radius: radii[i % k].clone() });
    }
    let p = r.insert(Node::Profile(ProfileProgram { loops, ids: Vec::new(), on: None }));
    r.insert(Node::Extrude { profile: p.into(), distance: depth });
    r.doc
}

/// A row of `n` holes, each centre the last one's plus the parameter
/// `pitch` (nominal 1, ±`w`), radius the parameter `r` (±`w`), in a
/// plate of width 1.5·n, extruded by 0.5.
fn chain(n: usize, w: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let pitch = declare(&mut r, "pitch", 1.0, Some(w));
    let rad = declare(&mut r, "r", 0.25, Some(w));
    let mut loops = vec![rect(1.5 * n as f64, 1.0)];
    let mut x = len(0.5);
    for i in 0..n {
        if i > 0 {
            x = Formula::add(x, pitch.clone()).expect("a length");
        }
        loops.push(LoopProgram::Circle { centre: [x.clone(), len(0.5)], radius: rad.clone() });
    }
    let p = r.insert(Node::Profile(ProfileProgram { loops, ids: Vec::new(), on: None }));
    r.insert(Node::Extrude { profile: p.into(), distance: len(0.5) });
    r.doc
}

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

#[test]
#[ignore = "probe: driven by env"]
fn m28_drive() {
    let kind: String = env("M28_DOC", "plate".to_owned());
    let n: usize = env("M28_N", 4);
    let k: usize = env("M28_K", 1);
    let w: f64 = env("M28_W", 0.05);
    let leaves: usize = env("M28_LEAVES", 64);
    let doc = match kind.as_str() {
        "plate" => plate(n, (n as f64).sqrt().ceil() as usize, 1, w, true),
        "kplate" => plate(n, 4, k, w, false),
        "chain" => chain(n, w),
        other => panic!("unknown doc {other}"),
    };
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    geom_core::sym::m16::note(&format!("M28DOC\t{kind}\tn={n}\tk={k}\tw={w}"));
    let t0 = std::time::Instant::now();
    let v = drive(
        &doc,
        &analyzed,
        &DriveConfig { max_leaves: leaves, parallel: false, ..DriveConfig::default() },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the nominal builds");
    let secs = t0.elapsed().as_secs_f64();
    geom_core::sym::m16::m28::flush();
    let mut why: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for l in v.refused() {
        let r = format!("{:?}", l.reason);
        *why.entry(r.chars().take(90).collect()).or_insert(0) += 1;
    }
    println!("M28REFUSED\t{why:?}");
    let rc = v.receipt();
    let acc = v.accounting();
    println!(
        "M28RESULT\t{kind}\tn={n}\tk={k}\tw={w}\tsecs={secs:.3}\treceipt={rc:?}\tcertified_mass={:?}\tdecisions={:?}",
        acc.certified,
        v.decisions()
    );
}
