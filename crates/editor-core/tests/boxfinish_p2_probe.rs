//! Probe (M22e): the two-parameter plate (a 2×2 plate with a round hole,
//! extruded) widened to three independent parameters — the hole's
//! radius, the extrude's depth, and the hole's centre `x` — driven with
//! 1, 2 or 3 of them varying at one half-width each. Prints only.
//!
//! `BOXFINISH_P2E_HALVES=0.05,0.1 BOXFINISH_P2E_MASKS=100,110,111
//!  cargo nextest run -p editor-core --features test-support p2e_plate --run-ignored all --no-capture`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, certifying_vector, drive};
use editor_core::{
    Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram, UnitSym,
    VarName,
};
use geom_core::Tol;

const VARS: [(&str, f64); 3] = [("hole_r", 0.25), ("depth", 0.5), ("hole_x", 1.0)];

/// The plate with the parameters `mask` names varying by `± half`, each
/// at `nominal + offset[i]`.
fn plate(mask: [bool; 3], half: f64, offset: [f64; 3]) -> ProfileDoc {
    let mut doc = ProfileDoc::empty_derived("boxfinish-p2e-plate", Tol::witness());
    for (i, (n, v)) in VARS.iter().enumerate() {
        doc = step(
            doc,
            DocEdit::DeclareVar {
                name: VarName::from_static(n),
                def: editor_core::VarDecl::Free(FreeVar::Continuous {
                    dim: Dimension::Length,
                    value: v + offset[i],
                    display_unit: UnitSym::canonical_for(Dimension::Length),
                    distribution: mask[i].then(|| uniform(half)),
                }),
            },
        )
        .0;
    }
    let p = |n: &'static str| Formula::named(VarName::from_static(n), Dimension::Length);
    let (doc, prof) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)])
                    .expect("finite plate corners"),
                LoopProgram::Circle {
                    centre: [p("hole_x"), len(1.0)],
                    radius: p("hole_r"),
                },
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, _) = insert(
        doc,
        Node::Extrude {
            profile: prof.into(),
            distance: p("depth"),
        },
    );
    doc
}

fn list<T: std::str::FromStr>(key: &str, default: &str) -> Vec<T>
where
    T::Err: std::fmt::Debug,
{
    std::env::var(key)
        .unwrap_or_else(|_| default.to_owned())
        .split(',')
        .map(|x| x.parse().unwrap())
        .collect()
}

/// Probe: prints only.
#[test]
#[ignore = "probe: prints the drive's leaves, volume by class and member replays"]
fn p2e_plate() {
    let halves: Vec<f64> = list("BOXFINISH_P2E_HALVES", "0.05");
    let masks: Vec<String> = list("BOXFINISH_P2E_MASKS", "100,110,111");
    let leaves: usize = list("BOXFINISH_P2E_LEAVES", "256")[0];
    let members: usize = list("BOXFINISH_P2E_MEMBERS", "0")[0];
    for &half in &halves {
        for m in &masks {
            let mask = [0, 1, 2].map(|i| m.as_bytes()[i] == b'1');
            let d = mask.iter().filter(|b| **b).count();
            let doc = plate(mask, half, [0.0; 3]);
            let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
            let started = std::time::Instant::now();
            let v = match drive(
                &doc,
                &analyzed,
                &DriveConfig {
                    max_leaves: leaves,
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                Tol::witness(),
            ) {
                Ok(v) => v,
                Err(e) => {
                    println!("P2E mask {m} half {half}: the drive refuses: {e:?}");
                    continue;
                }
            };
            let secs = started.elapsed().as_secs_f64();
            let vol = |b: &editor_core::analysis::ParamBox| -> f64 {
                b.varying()
                    .map(|(_, lo, hi)| (hi - lo) / (2.0 * half))
                    .product()
            };
            let mut by = std::collections::BTreeMap::<String, (usize, f64)>::new();
            for l in v.certified() {
                let e = by.entry("Certified".to_owned()).or_default();
                e.0 += 1;
                e.1 += vol(&l.box_);
            }
            for l in v.refused() {
                let k = format!("{:?}", l.reason.class());
                let e = by.entry(k).or_default();
                e.0 += 1;
                e.1 += vol(&l.box_);
            }
            println!(
                "P2E mask {m} half {half}: receipt {:?}; {secs:.1} s; by class {by:?}",
                v.receipt()
            );
            for l in v.refused() {
                let spans: Vec<(f64, f64)> = l.box_.varying().map(|(_, lo, hi)| (lo, hi)).collect();
                let reason: String = format!("{:?}", l.reason).chars().take(300).collect();
                println!("P2E mask {m} half {half}: REFUSED {spans:?} | {reason}");
            }
            if members > 0 {
                // Members on a lattice through the root, replayed at f64
                // where a certified leaf holds them.
                let witness_key = v.witness_vector().key();
                let per = (members as f64).powf(1.0 / d as f64).round().max(2.0) as usize;
                let (mut equal, mut differ, mut none) = (0usize, 0usize, 0usize);
                let total = per.pow(d as u32);
                for idx in 0..total {
                    let mut off = [0.0; 3];
                    let mut k = idx;
                    for (o, _) in off.iter_mut().zip(mask).filter(|(_, b)| *b) {
                        let i = k % per;
                        k /= per;
                        *o = -half + 2.0 * half * (i as f64) / ((per - 1) as f64);
                    }
                    let on: Vec<f64> = off
                        .iter()
                        .zip(mask)
                        .filter(|(_, b)| *b)
                        .map(|(o, _)| *o)
                        .collect();
                    let held = v.certified().iter().any(|l| {
                        l.box_
                            .varying()
                            .zip(on.iter())
                            .all(|((_, lo, hi), o)| lo <= *o && *o <= hi)
                    });
                    if !held {
                        none += 1;
                        continue;
                    }
                    let member = plate(mask, half, off);
                    let ev = crate::blocks::run(&member);
                    if certifying_vector(&member, &ev).key() == witness_key {
                        equal += 1;
                    } else {
                        differ += 1;
                        println!("P2E mask {m} half {half}: member {off:?} DIFFERS");
                    }
                }
                println!(
                    "P2E mask {m} half {half}: members {total}: certified-held {} (equal {equal}, differ {differ}), in none {none}",
                    equal + differ
                );
            }
        }
    }
}

/// Probe: the members listed in `BOXFINISH_P2E_POINTS` (lines `mask r
/// depth x`, offsets), each rebuilt at `f64` and compared with its
/// mask's nominal vector. Prints only.
#[test]
#[ignore = "probe: rebuilds listed members at f64"]
fn p2e_points() {
    let path = std::env::var("BOXFINISH_P2E_POINTS").expect("a points file");
    let text = std::fs::read_to_string(path).unwrap();
    let mut keys = std::collections::BTreeMap::new();
    let (mut equal, mut differ) = (0usize, 0usize);
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let m = parts[0];
        let mask = [0, 1, 2].map(|i| m.as_bytes()[i] == b'1');
        let off = [1, 2, 3].map(|i| parts[i].parse::<f64>().unwrap());
        let witness = *keys.entry(m.to_owned()).or_insert_with(|| {
            let nominal = plate(mask, 0.1, [0.0; 3]);
            let ev = crate::blocks::run(&nominal);
            certifying_vector(&nominal, &ev).key()
        });
        let member = plate(mask, 0.1, off);
        let ev = crate::blocks::run(&member);
        if certifying_vector(&member, &ev).key() == witness {
            equal += 1;
        } else {
            differ += 1;
            println!("P2E point {line} DIFFERS");
        }
    }
    println!("P2E points: equal {equal}, differ {differ}");
}
