//! Probe (M25): M22e's plate (hole_r, depth, hole_x) driven on main and
//! on arm X, and the member check: the volume's enclosure over a
//! certified leaf against `f64` member rebuilds. Prints only.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, certifying_vector, drive};
use editor_core::{
    CancelToken, Dimension, DocEdit, EvalOptions, Formula, FreeVar, LoopProgram, Node, ProfileDoc,
    ProfileProgram, RecipeNodeId, UnitSym, ValuePayload, VarName, evaluate,
};
use geom_core::{Bounds, Interval, Sym, Tol};
use std::sync::Arc;

const VARS: [(&str, f64); 3] = [("hole_r", 0.25), ("depth", 0.5), ("hole_x", 1.0)];

fn plate(mask: [bool; 3], half: f64, offset: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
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
    insert(
        doc,
        Node::Extrude {
            profile: prof.into(),
            distance: p("depth"),
        },
    )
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

fn mask_of(m: &str) -> [bool; 3] {
    [0, 1, 2].map(|i| m.as_bytes()[i] == b'1')
}

/// Probe: the plate's drives. Prints only.
#[test]
#[ignore = "probe: M25 plate drives"]
fn m25_plate() {
    let halves: Vec<f64> = list("M25_HALVES", "0.05,0.1");
    let masks: Vec<String> = list("M25_MASKS", "110,101,011,111");
    let leaves: usize = list("M25_LEAVES", "256")[0];
    for &half in &halves {
        for m in &masks {
            let (doc, _) = plate(mask_of(m), half, [0.0; 3]);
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
                    println!("M25 mask {m} half {half}: the drive refuses: {e:?}");
                    continue;
                }
            };
            let secs = started.elapsed().as_secs_f64();
            let vol = |b: &ParamBox| -> f64 {
                b.varying().map(|(_, lo, hi)| (hi - lo) / (2.0 * half)).product()
            };
            let mut by = std::collections::BTreeMap::<String, (usize, f64)>::new();
            for l in v.certified() {
                let e = by.entry("Certified".to_owned()).or_default();
                e.0 += 1;
                e.1 += vol(&l.box_);
            }
            let mut why = std::collections::BTreeMap::<String, usize>::new();
            for l in v.refused() {
                let e = by.entry(format!("{:?}", l.reason.class())).or_default();
                e.0 += 1;
                e.1 += vol(&l.box_);
                let r: String = format!("{:?}", l.reason).chars().take(120).collect();
                *why.entry(r).or_default() += 1;
            }
            println!(
                "M25 mask {m} half {half}: receipt {:?}; {secs:.1} s; by class {by:?}; refused {why:?}",
                v.receipt()
            );
        }
    }
}

fn body_volume<T>(ev: &editor_core::Evaluation<T>, n: RecipeNodeId) -> Result<(f64, f64), String>
where
    T: geom_core::Decide + topo::AtRestPolicy + topo::CertifiedPolicy + geom_core::CertifiedBounds + Bounds,
{
    let value = ev.value(n).ok_or_else(|| format!("node {} has no value: {:?}", n.0, ev.result(n).map(|r| format!("{r:?}").chars().take(300).collect::<String>())))?;
    let ValuePayload::Body(b) = value.payload.clone() else {
        return Err(format!("payload {}", value.payload.kind_name()));
    };
    let body = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        topo::test_support::finished("the plate", crate::fixture::in_space(&b), Tol::witness())
    }))
    .map_err(|e| {
        let t = e.downcast_ref::<String>().cloned().unwrap_or_default();
        let pick = |k: &str| t.find(k).map(|i| t[i..].chars().take(60).collect::<String>()).unwrap_or_default();
        format!("not finished: {} {} {}", pick("face: FaceKey"), pick("predicate"), pick("MarginDiag"))
    })?;
    let m = topo::mass_properties(&body, Tol::witness(), topo::test_support::pinned_resolution(Tol::witness()))
        .map_err(|e| format!("{e:?}").chars().take(300).collect::<String>())?;
    let met = m.met().map_err(|e| format!("{e:?}").chars().take(300).collect::<String>())?;
    Ok((met.volume.lo(), met.volume.hi()))
}

/// Probe: the member check. For the certified leaves of one drive, the
/// volume over the leaf at `Interval` and at `Sym<Interval>`, against
/// `f64` members at the corners and interior points. Prints only.
#[test]
#[ignore = "probe: M25 member check"]
fn m25_member() {
    for m in list::<String>("M25_MASKS", "110") {
    for half in list::<f64>("M25_HALVES", "0.05") {
    let mask = mask_of(&m);
    std::panic::set_hook(Box::new(|_| {}));
    let (doc, node) = plate(mask, half, [0.0; 3]);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let v = drive(&doc, &analyzed, &DriveConfig { max_leaves: 256, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness()).unwrap();
    let witness = v.witness_vector().key();
    let (mut contained, mut outside, mut unread) = (0usize, 0usize, 0usize);
    for (li, l) in v.certified().iter().enumerate() {
        let spans: Vec<(f64, f64)> = l.box_.varying().map(|(_, lo, hi)| (lo, hi)).collect();
        let opts = EvalOptions { param_box: Some(Arc::new(l.box_.clone())), ..EvalOptions::default() };
        let iv = body_volume(&evaluate::<Interval>(&doc, None, &CancelToken::new(), &opts, Tol::witness()), node);
        // As the drive replays a leaf: its dials, a fresh memo.
        let dials = DriveConfig::default().symbolic;
        let budget = geom_core::SymBudget { max_terms: dials.max_terms, max_degree: dials.max_degree };
        let memo = Arc::new(geom_core::sym::DriveMemo::new(budget, dials.rules));
        let (sy, _) = geom_core::sym::with_session_memo_retry(budget, dials.rules, dials.retry, &memo, || {
            body_volume(&evaluate::<Sym<Interval>>(&doc, None, &CancelToken::new(), &opts, Tol::witness()), node)
        });
        // Members: corners and five interior points.
        let d = spans.len();
        let mut pts: Vec<Vec<f64>> = (0..1usize << d)
            .map(|c| (0..d).map(|j| if c >> j & 1 == 1 { spans[j].1 } else { spans[j].0 }).collect())
            .collect();
        for f in [0.5, 0.123, 0.377, 0.61, 0.889] {
            pts.push(spans.iter().enumerate().map(|(j, (a, b))| a + ((f + 0.29 * j as f64) % 1.0) * (b - a)).collect());
        }
        let mut members = Vec::new();
        for p in &pts {
            let mut off = [0.0; 3];
            let mut k = 0;
            for i in 0..3 {
                if mask[i] {
                    off[i] = p[k];
                    k += 1;
                }
            }
            let (mdoc, mnode) = plate(mask, half, off);
            let ev = evaluate::<f64>(&mdoc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
            let key_ok = certifying_vector(&mdoc, &ev).key() == witness;
            let mv = body_volume(&ev, mnode).map(|x| x.0);
            members.push((p.clone(), key_ok, mv));
        }
        for (name, enc) in [("Interval", &iv), ("Sym<Interval>", &sy)] {
            match enc {
                Ok((lo, hi)) => {
                    let mut c = 0;
                    let mut o = Vec::new();
                    for (p, _, mv) in &members {
                        if let Ok(x) = mv {
                            if lo <= x && x <= hi { c += 1 } else { o.push((p.clone(), *x)) }
                        }
                    }
                    contained += c;
                    outside += o.len();
                    println!("M25 member {m} {half} leaf {li} {spans:?} {name} volume [{lo:.12e}, {hi:.12e}] width {:.3e}: members contained {c} of {}, outside {o:?}", hi - lo, members.len());
                }
                Err(e) => {
                    unread += 1;
                    println!("M25 member {m} {half} leaf {li} {spans:?} {name} volume unread: {e}");
                }
            }
        }
        let keys = members.iter().filter(|(_, k, _)| *k).count();
        println!("M25 member {m} {half} leaf {li}: member vectors equal to the witness {keys} of {}", members.len());
    }
    println!("M25 member mask {m} half {half} total: contained {contained}, outside {outside}, unread {unread}");
    }
    }
}
