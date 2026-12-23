//! NEVER MERGE. The certification sweep of the switch's deletion: each case
//! is one document over a narrow box (`ZZ_H` half-width, default eps/16),
//! driven with 8 leaves. `ZZ_CASE` is a case's index or its name
//! (`zz_list` prints both), `zz_case` drives it and prints where each node's
//! record parts from the witness's, and `zz_hist::zz_part` prints both
//! records around the parting.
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
fn boxed(doc: &ProfileDoc, ids: &[VarId], h: f64) -> ProfileDoc {
    let mut d = doc.clone();
    for (id, _) in vars(doc) {
        let distribution = ids.contains(&id).then(|| uni(h));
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
fn declare(r: &mut Recorder, n: &'static str, dim: Dimension, value: f64, h: f64) {
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static(n),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim,
            value,
            display_unit: UnitSym::canonical_for(dim),
            distribution: (h > 0.0).then(|| uni(h)),
        }),
    });
}
fn p(n: &'static str) -> Formula {
    Formula::named(VarName::from_static(n), Dimension::Length)
}
/// What moves on the loft.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum M {
    Width,
    Height,
    Placement,
    Other,
    Nothing,
}
pub(crate) fn loft(m: M, arc: bool, h: f64, union: bool) -> ProfileDoc {
    let mut r = Recorder::new();
    let on = |x: M| if x == m { h } else { 0.0 };
    declare(&mut r, "w", Dimension::Length, 2.0, on(M::Width));
    declare(&mut r, "ht", Dimension::Length, 1.0, on(M::Height));
    declare(&mut r, "th", Dimension::Angle, 0.0, on(M::Placement));
    declare(&mut r, "o", Dimension::Length, 1.0, on(M::Other));
    let section = || {
        let top = ProgramTarget::Point([len(0.0), len(1.0)]);
        let third = if arc {
            ProgramStep::ArcTo(editor_core::ProgramArcData::Bulge {
                target: top,
                b: fixture::scl(0.4),
            })
        } else {
            ProgramStep::LineTo(top)
        };
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![
                ProgramStep::At([len(0.0), len(0.0)]),
                ProgramStep::LineTo(ProgramTarget::Point([p("w"), len(0.0)])),
                ProgramStep::LineTo(ProgramTarget::Point([p("w"), len(1.0)])),
                third,
                ProgramStep::LineTo(ProgramTarget::Start),
            ])],
            ids: Vec::new(),
            on: None,
        })
    };
    let a = r.insert(section());
    let b = r.insert(section());
    let l = r.insert(Node::Loft {
        first: a.into(),
        then: vec![editor_core::LoftSection {
            id: None,
            profile: b.into(),
            station: vec![editor_core::StationMove::Slide {
                along: editor_core::Axis3::Z,
                by: p("ht"),
            }],
        }],
        v_degree: Formula::count(1),
        first_id: None,
    });
    if m == M::Placement {
        r.in_world_by(
            l,
            fixture::turned_to(
                [5.0, 0.0, 0.0],
                &[(
                    TargetAxis::Z,
                    Formula::named(VarName::from_static("th"), Dimension::Angle),
                )],
            ),
        );
        r.assemble_world_copies();
    }
    if m == M::Other || union {
        let q = r.insert(Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon(fixture::square(10.0, 0.0, 0.5)).expect("sq")],
            ids: Vec::new(),
            on: None,
        }));
        let e = r.insert(Node::Extrude {
            profile: q.into(),
            distance: p("o"),
        });
        if union {
            let e = r.against(l, e, &editor_core::Frame::IDENTITY);
            r.insert(Node::Union {
                members: Bodies::spelled(vec![l.into(), e.into()]),
            });
        }
    }
    r.doc
}
pub(crate) fn cases() -> Vec<(String, ProfileDoc)> {
    let tol = Tol::witness();
    let h = std::env::var("ZZ_H")
        .ok()
        .and_then(|h| h.parse().ok())
        .unwrap_or(tol.eps() / 16.0);
    let mut out: Vec<(String, ProfileDoc)> = vec![];
    for (n, m, a, u) in [
        ("loft_width", M::Width, false, false),
        ("loft_height", M::Height, false, false),
        ("loft_placed", M::Placement, false, false),
        ("loft_other", M::Other, false, false),
        ("arcloft_width", M::Width, true, false),
        ("arcloft_height", M::Height, true, false),
        ("arcloft_placed", M::Placement, true, false),
        ("arcloft_other", M::Other, true, false),
        ("loft_other_union", M::Other, false, true),
        ("arcloft_other_union", M::Other, true, true),
    ] {
        out.push((n.into(), loft(m, a, h, u)));
    }
    let s = (1.0e-4 - 20.0 * tol.eps()) / 1.6e-4;
    out.push((
        "plate_below_flip".into(),
        crate::m10_7_plate::plate(5.0e-5 * s, 1.0e-5 * s, tol).0,
    ));
    for study in crate::m10_9_pins_interval::measured_studies(tol) {
        out.push((
            format!("m10_9:{}", study.name),
            (study.at)(study.certifies_at * tol.eps()),
        ));
        out.push((
            format!("m10_9:{}/16", study.name),
            (study.at)(study.certifies_at * tol.eps() / 16.0),
        ));
    }
    out.push((
        "slab_wide".into(),
        crate::m10_3_driver_interval::slab(1.0, 0.25),
    ));
    out.push((
        "chamber".into(),
        crate::m10_3_r1_probes_interval::bounded_chamber(
            60.0 * tol.eps(),
            30.0 * tol.eps(),
            100.0 * tol.eps(),
        ),
    ));
    for d in [false, true] {
        out.push((
            format!("boss_tilted_{d}"),
            crate::m10_derived_frame_tilted_interval::boss_on_tilted(tol.eps(), d),
        ));
    }
    for bore in [false, true] {
        let doc = crate::gap_reads_a_cell_against_a_round_face::zz_round_gap(bore);
        let ids: Vec<VarId> = vars(&doc).iter().map(|x| x.0).collect();
        out.push((format!("round_gap_{bore}_eps16"), boxed(&doc, &ids, h)));
        out.push((format!("round_gap_{bore}"), doc));
    }
    for cd in crate::corpus::documents() {
        let ids: Vec<VarId> = vars(&cd.doc).iter().map(|x| x.0).collect();
        if ids.is_empty() {
            println!("NOVARS {}", cd.name);
            continue;
        }
        out.push((
            format!("{}#all{}", cd.name, ids.len()),
            boxed(&cd.doc, &ids, h),
        ));
        let k = ids.len().min(4);
        for j in 0..k {
            let i = (2 * j + 1) * ids.len() / (2 * k);
            out.push((format!("{}#v{i}", cd.name), boxed(&cd.doc, &[ids[i]], h)));
        }
    }
    out
}
/// The case `ZZ_CASE` names, by index or by name.
pub(crate) fn case() -> (usize, String, ProfileDoc) {
    let want = std::env::var("ZZ_CASE").expect("ZZ_CASE names a case");
    let mut all = cases();
    let i = want.parse().unwrap_or_else(|_| {
        all.iter()
            .position(|(n, _)| *n == want)
            .expect("a case's name")
    });
    let (name, doc) = all.swap_remove(i);
    (i, name, doc)
}
#[test]
fn zz_list() {
    for (i, (n, d)) in cases().iter().enumerate() {
        println!("CASE {i} {n}");
    }
}

fn hist<'a>(it: impl Iterator<Item = &'a str>) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for p in it {
        *m.entry(p.to_owned()).or_default() += 1;
    }
    m
}

#[test]
fn zz_case() {
    let tol = Tol::witness();
    let (i, name, doc) = case();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let t = std::time::Instant::now();
    let v = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves: std::env::var("ZZ_LEAVES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8),
            parallel: std::env::var_os("ZZ_PAR").is_some(),
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        tol,
    );
    let secs = t.elapsed().as_secs_f64();
    match v {
        Err(e) => println!(
            "ROW {i}|{name}|DRIVE-ERR|{}|{secs:.1}",
            format!("{e:?}").chars().take(300).collect::<String>()
        ),
        Ok(v) => {
            let r = v.receipt();
            let why = v
                .refused()
                .first()
                .map(|l| {
                    format!("{:?}", l.reason)
                        .chars()
                        .take(500)
                        .collect::<String>()
                })
                .unwrap_or_default();
            println!(
                "ROW {i}|{name}|c{} r{} s{}|{why}|{secs:.1}",
                r.certified, r.refused, r.splits
            );
            if r.refused > 0 {
                let opts = EvalOptions {
                    param_box: Some(Arc::new(ParamBox::of(&analyzed))),
                    ..EvalOptions::default()
                };
                let w: Evaluation<f64> = evaluate(
                    &doc,
                    None,
                    &CancelToken::new(),
                    &EvalOptions::default(),
                    tol,
                );
                geom_core::sym::with_session_rules(
                    DriveConfig::default().symbolic.budget(),
                    SymRules::shipped(),
                    || {
                        let ev: Evaluation<SI> =
                            evaluate(&doc, None, &CancelToken::new(), &opts, tol);
                        for id in &ev.order {
                            let (a, b) = (w.result(*id), ev.result(*id));
                            let ea = a
                                .and_then(|r| r.escalations())
                                .map(|v| hist(v.iter().map(|e| e.predicate())))
                                .unwrap_or_default();
                            let eb = b
                                .and_then(|r| r.escalations())
                                .map(|v| hist(v.iter().map(|e| e.predicate())))
                                .unwrap_or_default();
                            let (va, vb) =
                                (a.and_then(|r| r.verdicts()), b.and_then(|r| r.verdicts()));
                            let part = va.zip(vb).and_then(|(x, y)| {
                                let c = x.iter().zip(y.iter()).take_while(|(p, q)| p == q).count();
                                (c < x.len().max(y.len())).then(|| {
                                    format!(
                                        "{c}: {:?} | {:?}",
                                        x.iter().nth(c).map(|v| (v.predicate, v.sign)),
                                        y.iter().nth(c).map(|v| (v.predicate, v.sign))
                                    )
                                })
                            });
                            let err = ev.node_error(*id).map(|e| {
                                format!("{:?}", e.kind)
                                    .chars()
                                    .take(300)
                                    .collect::<String>()
                            });
                            if !ea.is_empty() || !eb.is_empty() || part.is_some() || err.is_some() {
                                println!(
                                    "   NODE {i} {:?} esc_f64 {ea:?} esc_box {eb:?} part {part:?} err {err:?}",
                                    doc.node(*id).map(|n| format!("{n:?}")
                                        .chars()
                                        .take(12)
                                        .collect::<String>())
                                );
                            }
                        }
                    },
                );
            }
        }
    }
}

/// The case at each half-width of `ZZ_WIDTHS`, one evaluation each: what
/// escalates, at which node, with its margin; where the lanes part; what
/// refuses.
#[test]
fn zz_width() {
    let tol = Tol::witness();
    let (_, name, base) = case();
    let ids: Vec<VarId> = vars(&base).iter().map(|x| x.0).collect();
    let widths = std::env::var("ZZ_WIDTHS").expect("ZZ_WIDTHS lists half-widths");
    for h in widths
        .split(',')
        .map(|h| h.parse::<f64>().expect("a width"))
    {
        let doc = boxed(&base, &ids, h);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let opts = EvalOptions {
            param_box: Some(Arc::new(ParamBox::of(&analyzed))),
            ..EvalOptions::default()
        };
        let f: Evaluation<f64> = evaluate(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        );
        if std::env::var_os("ZZ_SUBJ").is_some() {
            for id in &f.order {
                let assembled = doc
                    .node(*id)
                    .is_some_and(|n| format!("{n:?}").starts_with("Assemble"));
                let Some(v) = f.value(*id).filter(|_| assembled) else {
                    continue;
                };
                let Some(Some(framed)) = v.payload.one_body() else {
                    continue;
                };
                let body = framed.body();
                let at = |k| {
                    body.vertex_points()
                        .find(|(v, _)| *v == k)
                        .map(|(_, p)| [p.x, p.y, p.z])
                };
                for (k, _) in body.edges() {
                    let ends = body.edge_vertices(k).map(|(a, b)| (a, at(a), b, at(b)));
                    println!("  EDGE {k:?} {ends:?}");
                }
                for (k, _) in body.faces() {
                    println!("  FACE {k:?} {:?}", topo::query::face_surface_kind(body, k));
                }
            }
        }
        let t = std::time::Instant::now();
        geom_core::sym::with_session_rules(
            DriveConfig::default().symbolic.budget(),
            SymRules::shipped(),
            || {
                let ev: Evaluation<SI> = evaluate(&doc, None, &CancelToken::new(), &opts, tol);
                println!("WIDTH {name} {h:e} {:.1}s", t.elapsed().as_secs_f64());
                for id in &ev.order {
                    let r = ev.result(*id);
                    let node = doc
                        .node(*id)
                        .map(|n| format!("{n:?}").chars().take(24).collect::<String>());
                    if let Some(e) = ev.node_error(*id) {
                        println!(
                            "  ERR {node:?} {}",
                            format!("{:?}", e.kind)
                                .chars()
                                .take(600)
                                .collect::<String>()
                        );
                    }
                    if let Some(es) = r.and_then(|r| r.escalations()) {
                        for e in es.iter() {
                            println!("  ESC {node:?} {:?}", e.source);
                        }
                    }
                    let (a, b) = (
                        f.result(*id).and_then(|r| r.verdicts()),
                        r.and_then(|r| r.verdicts()),
                    );
                    if let Some((x, y)) = a.zip(b) {
                        let c = x.iter().zip(y.iter()).take_while(|(p, q)| p == q).count();
                        if c < x.len().max(y.len()) {
                            let near = |v: &Vec<(&'static str, geom_core::Sign)>| {
                                v.iter()
                                    .skip(c.saturating_sub(12))
                                    .take(60)
                                    .map(|v| format!("{}:{:?}", v.0, v.1))
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            };
                            println!("  PART {node:?} at {c} of {}/{}", x.len(), y.len());
                            let (ha, hb) = (
                                hist(x.iter().map(|v| v.predicate)),
                                hist(y.iter().map(|v| v.predicate)),
                            );
                            for k in ha
                                .keys()
                                .chain(hb.keys())
                                .collect::<std::collections::BTreeSet<_>>()
                            {
                                let (m, n) = (
                                    ha.get(k).copied().unwrap_or(0),
                                    hb.get(k).copied().unwrap_or(0),
                                );
                                if m != n {
                                    println!("    HIST {k} f64 {m} box {n}");
                                }
                            }
                            println!(
                                "    f64 {}",
                                near(&x.iter().map(|v| (v.predicate, v.sign)).collect())
                            );
                            println!(
                                "    box {}",
                                near(&y.iter().map(|v| (v.predicate, v.sign)).collect())
                            );
                        }
                    }
                }
            },
        );
    }
}

/// A corpus document (`ZZ_DOC`) at `f64` and at `Interval` with no box:
/// the first node whose records part, and each lane's whole
/// classification log, written to `ZZ_OUT.f64` and `ZZ_OUT.int`. A
/// backtrace is printed at `ZZ_BT_F`'s and `ZZ_BT_I`'s entry.
#[test]
fn zz_point() {
    let tol = Tol::witness();
    let want = std::env::var("ZZ_DOC").expect("ZZ_DOC");
    let out = std::env::var("ZZ_OUT").expect("ZZ_OUT");
    let bt = |k: &str| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(usize::MAX)
    };
    let doc = crate::corpus::documents()
        .into_iter()
        .chain([crate::corpus::cup::document()])
        .find(|d| d.name == want)
        .expect("a corpus document")
        .doc;
    let one = EvalOptions::default();
    geom_core::k_stats::zz_log_start(bt("ZZ_BT_F"));
    let f: Evaluation<f64> = evaluate(&doc, None, &CancelToken::new(), &one, tol);
    let lf = geom_core::k_stats::zz_log_take();
    geom_core::k_stats::zz_log_start(bt("ZZ_BT_I"));
    let i: Evaluation<geom_core::Interval> = evaluate(&doc, None, &CancelToken::new(), &one, tol);
    let li = geom_core::k_stats::zz_log_take();
    std::fs::write(format!("{out}.f64"), lf.join("\n")).unwrap();
    std::fs::write(format!("{out}.int"), li.join("\n")).unwrap();
    println!("LOG {} {}", lf.len(), li.len());
    for id in &i.order {
        let (Some(a), Some(b)) = (
            f.result(*id).and_then(|r| r.verdicts()),
            i.result(*id).and_then(|r| r.verdicts()),
        ) else {
            println!(
                "NODE {:?} no record",
                doc.node(*id)
                    .map(|n| format!("{n:?}").chars().take(24).collect::<String>())
            );
            continue;
        };
        let c = a.iter().zip(b.iter()).take_while(|(p, q)| p == q).count();
        let esc = i
            .result(*id)
            .and_then(|r| r.escalations())
            .map_or(0, |e| e.len());
        println!(
            "NODE {:?} f64 {} int {} same {c} esc {esc}",
            doc.node(*id)
                .map(|n| format!("{n:?}").chars().take(24).collect::<String>()),
            a.len(),
            b.len()
        );
        if c < a.len().max(b.len()) {
            let (ha, hb) = (
                hist(a.iter().map(|v| v.predicate)),
                hist(b.iter().map(|v| v.predicate)),
            );
            for k in ha
                .keys()
                .chain(hb.keys())
                .collect::<std::collections::BTreeSet<_>>()
            {
                let (m, n) = (
                    ha.get(k).copied().unwrap_or(0),
                    hb.get(k).copied().unwrap_or(0),
                );
                if m != n {
                    println!("  HIST {k} {m} {n}");
                }
            }
            for k in c.saturating_sub(15)..c + 25 {
                println!(
                    "  {k} {:?} | {:?}",
                    a.iter().nth(k).map(|v| (v.predicate, v.sign)),
                    b.iter().nth(k).map(|v| (v.predicate, v.sign))
                );
            }
        }
    }
}
