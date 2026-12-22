//! Scratch. Never merged.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, unused)]
use crate::m10_8_arc_family_interval::replay;
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::{CancelToken, EvalOptions, Evaluation, ProfileDoc, evaluate};
use geom_core::sym::report::{DecisionShape, ShapeOutcome};
use geom_core::{SymRules, Tol};
use std::collections::BTreeMap;
fn split(sh: &[DecisionShape]) -> BTreeMap<&'static str, [u64; 2]> {
    let mut m = BTreeMap::new();
    for s in sh {
        let e: &mut [u64; 2] = m.entry(s.predicate).or_default();
        if s.outcome == ShapeOutcome::Symbolic {
            e[0] += 1
        } else {
            e[1] += 1
        }
    }
    m
}
#[test]
fn zz_hist() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let nom = |d: &ProfileDoc| {
        crate::m10_8_harness::nominal_box(&analyzed_box(d, &AnalysisPolicy::default()))
    };
    let whole = |d: &ProfileDoc| ParamBox::of(&analyzed_box(d, &AnalysisPolicy::default()));
    let p1 = crate::m10_7_plate::plate(5.0e-5 * 1.6e3 * eps, 1.0e-5 * 1.6e3 * eps, tol).0;
    let p = crate::m10_7_plate::plate(5.0e-5, 1.0e-5, tol).0;
    let p2 = crate::m10_7_plate::plate(5.0e-5 * 0.2, 1.0e-5 * 0.2, tol).0;
    let br = crate::m10_7_r2_probes_interval::bracket(1.0e1 * eps, tol).0;
    let pad = crate::m10_8_r2_probes_interval::pad_first_leg_by_angle(1.0e1 * eps, tol).0;
    let link = crate::m10_9_r2_probes_interval::link(1.0, tol).0;
    let ship = SymRules::shipped();
    let shut = SymRules {
        registered: false,
        ..ship
    };
    let alg = SymRules::without_the_algebra();
    for (n, d, b, r) in [
        ("plate1.6e3", &p1, whole(&p1), ship),
        (
            "plate1.6e3-noreg-noalg",
            &p1,
            whole(&p1),
            SymRules {
                registered: false,
                ..alg
            },
        ),
        ("plate1.6e3-noalg", &p1, whole(&p1), alg),
        ("plate-nominal-noalg", &p, nom(&p), alg),
        ("plate-nominal", &p, nom(&p), ship),
        ("plate0.2", &p2, whole(&p2), ship),
        ("bracket10", &br, whole(&br), ship),
        ("pad10", &pad, whole(&pad), ship),
        ("link-nominal", &link, nom(&link), ship),
    ] {
        let (sh, e, _) = replay(d, &b, r, tol);
        for (k, v) in split(&sh) {
            println!("H {n} {k} {} {}", v[0], v[1]);
        }
        println!("H {n} zz_refusal {}", e.is_some());
    }
}
#[test]
fn zz_m106() {
    for (n, d) in [
        ("neck", crate::m10_6_ci_rows_interval::min_clearance_neck()),
        ("plain", crate::m10_6_ci_rows_interval::plain_distance_doc()),
    ] {
        let ev = evaluate::<f64>(
            &d,
            None,
            &CancelToken::new(),
            &editor_core::drive::witness_options(
                &analyzed_box(&d, &AnalysisPolicy::default()),
                &editor_core::Stop::default(),
            ),
            Tol::witness(),
        );
        for id in &ev.order {
            let mut m: BTreeMap<String, u64> = BTreeMap::new();
            if let Some(v) = ev.result(*id).and_then(|r| r.verdicts()) {
                for x in v.iter() {
                    *m.entry(x.predicate.to_string()).or_default() += 1;
                }
            }
            let kind: String = d
                .node(*id)
                .map(|n| {
                    format!("{n:?}")
                        .chars()
                        .take_while(|c| c.is_alphanumeric())
                        .collect()
                })
                .unwrap_or_default();
            println!(
                "H {n}/{}{kind} zz_total {} 0",
                id.0.ordinal(),
                m.values().sum::<u64>()
            );
            for (k, c) in m {
                println!("H {n}/{}{kind} {k} {c} 0", id.0.ordinal());
            }
        }
    }
}
#[test]
fn zz_corpus() {
    println!("CORPUS {:?}", crate::corpus_finish_count::finishes());
}
#[test]
fn zz_contact() {
    let tol = Tol::witness();
    let doc = crate::zz_sweep::loft(crate::zz_sweep::M::Other, false, 6.25e-11, false);
    let (sh, _, _) = replay(
        &doc,
        &ParamBox::of(&analyzed_box(&doc, &AnalysisPolicy::default())),
        SymRules::shipped(),
        tol,
    );
    let at: Vec<usize> = sh
        .iter()
        .enumerate()
        .filter(|(_, s)| s.predicate.starts_with("contact_"))
        .map(|(i, _)| i)
        .collect();
    for i in at.iter().take(170) {
        let s = &sh[*i];
        println!(
            "{i} {} {:?} {:?} {}",
            s.predicate,
            s.outcome,
            s.enclosure,
            s.form
                .as_deref()
                .unwrap_or("")
                .chars()
                .take(160)
                .collect::<String>()
        );
    }
}
/// Where a case's box record parts from the witness's, both sides around it.
#[test]
fn zz_part() {
    use geom_core::sym::revalue::record;
    use std::sync::Arc;
    type SI = geom_core::Sym<geom_core::Interval>;
    let tol = Tol::witness();
    let (_, name, doc) = crate::zz_sweep::case();
    for (id, p) in doc.free_vars() {
        if let editor_core::FreeVar::Continuous {
            value,
            distribution: Some(d),
            ..
        } = p
        {
            println!(
                "{name}: {} = {value} {d:?}",
                editor_core::test_support::var_text(&doc.spoken_var(id))
            );
        }
    }
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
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
    geom_core::sym::report::start_shape_report();
    let (rows, _) = geom_core::sym::with_session_rules(
        editor_core::drive::DriveConfig::default().symbolic.budget(),
        SymRules::shipped(),
        || {
            let ev: Evaluation<SI> = evaluate(&doc, None, &CancelToken::new(), &opts, tol);
            ev.order
                .iter()
                .map(|id| {
                    (
                        *id,
                        ev.result(*id).and_then(|r| r.verdicts()).map(|v| {
                            v.iter()
                                .map(|x| (x.predicate, x.sign, x.role))
                                .collect::<Vec<_>>()
                        }),
                    )
                })
                .collect::<Vec<_>>()
        },
    );
    let shapes = geom_core::sym::report::take_shape_report();
    for (id, b) in rows {
        let (Some(a), Some(b)) = (
            w.result(id).and_then(|r| r.verdicts()).map(|v| {
                v.iter()
                    .map(|x| (x.predicate, x.sign, x.role))
                    .collect::<Vec<_>>()
            }),
            b,
        ) else {
            continue;
        };
        let c = a.iter().zip(&b).take_while(|(p, q)| p == q).count();
        if c == a.len().max(b.len()) {
            continue;
        }
        println!("node {id:?} len {} / {} part {c}", a.len(), b.len());
        for k in c.saturating_sub(40)..c + 30 {
            println!(
                "  {k}: {:?} | {:?}{}",
                a.get(k),
                b.get(k),
                if a.get(k) == b.get(k) { "" } else { "   <<<" }
            );
        }
        // Near-threshold parallel gates the box lane read, with their enclosures.
        for (j, s) in shapes
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                s.predicate == "bool_point_in_solid_denom"
                    && !matches!(s.outcome, ShapeOutcome::Definite(_))
            })
            .take(12)
        {
            println!("  shape {j} {:?} {:?} {:?}", s.outcome, s.enclosure, s.form);
        }
        break;
    }
}
#[test]
fn zz_kitchen() {
    let tol = Tol::witness();
    for n in [
        "kitchen_sink",
        "heat_sink",
        "measured_web",
        "axis_projection",
        "symmetric_plate",
    ] {
        let d = crate::corpus::documents()
            .into_iter()
            .find(|c| c.name == n)
            .unwrap();
        let t = topo::finishes_on_this_thread;
        let a = t();
        let ev: Evaluation<f64> = evaluate(
            &d.doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        );
        let b = t();
        let _p = editor_core::product_recorded(&d.doc, &ev, tol);
        let c = t();
        let _ = editor_core::run_checks(
            &d.doc,
            &ev,
            &editor_core::ChecksConfig::default(),
            &editor_core::Stop::default(),
            tol,
        );
        println!(
            "K {n}: evaluate {} product {} checks {}",
            b - a,
            c - b,
            t() - c
        );
    }
}
#[test]
fn zz_ray() {
    let tol = Tol::witness();
    let (_, _, doc) = crate::zz_sweep::case();
    let (sh, _, _) = replay(
        &doc,
        &ParamBox::of(&analyzed_box(&doc, &AnalysisPolicy::default())),
        SymRules::shipped(),
        tol,
    );
    let un: Vec<usize> = sh
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            matches!(
                s.outcome,
                ShapeOutcome::Indeterminate | ShapeOutcome::Invalid
            )
        })
        .map(|(i, _)| i)
        .collect();
    let mut m: BTreeMap<&str, usize> = BTreeMap::new();
    for i in &un {
        *m.entry(sh[*i].predicate).or_default() += 1;
    }
    println!("undecided {m:?}");
    for i in un
        .iter()
        .filter(|i| {
            sh[**i].predicate.starts_with("point_in_loop")
                || sh[**i].predicate.starts_with("bool_point")
        })
        .take(3)
    {
        for j in i.saturating_sub(25)..(i + 12).min(sh.len()) {
            println!(
                "  {j} {} {:?} {:?} {}",
                sh[j].predicate,
                sh[j].outcome,
                sh[j].enclosure,
                sh[j]
                    .form
                    .as_deref()
                    .unwrap_or("")
                    .chars()
                    .take(200)
                    .collect::<String>()
            );
        }
        println!("--");
    }
}
