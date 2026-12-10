//! Phase-1 measurement probe for `declared-tangency-needs-the-registered-identity-door`.
//! Evidence-only; lives on a probe branch, never on main.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::time::Instant;

use editor_core::ProfileDoc;
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use geom_core::{SymRules, Tol};

use crate::m10_8_arc_family_interval::replay;
use crate::m10_8_harness::{bound, nominal_box, render_over_band, split};

fn report(label: &str, doc: &ProfileDoc, box_: &ParamBox, rules: SymRules, tol: Tol) {
    let t = Instant::now();
    let (shapes, refusal, counts) = replay(doc, box_, rules, tol);
    let sp = split(&shapes);
    println!(
        "PROBE {label}: carrier_line_circle [sym,num]={:?} carrier_circles_*={:?}/{:?}/{:?} counts={counts:?} refusal={refusal:?} ({:.1}s)",
        sp.get("carrier_line_circle"),
        sp.get("carrier_circles_identity"),
        sp.get("carrier_circles_external"),
        sp.get("carrier_circles_internal"),
        t.elapsed().as_secs_f64()
    );
    println!("PROBE {label}: split {sp:?}");
}

#[test]
fn decide_tangency_probe_pad() {
    let tol = Tol::witness();
    let eps = tol.eps();
    println!("PROBE eps={eps:e}");
    let at = |s: f64| crate::m10_8_r2_probes_interval::pad(s, tol).0;
    let doc = at(1.0);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let nominal = nominal_box(&analyzed);
    report("nominal shipped", &doc, &nominal, SymRules::shipped(), tol);
    report(
        "nominal door-shut",
        &doc,
        &nominal,
        SymRules::shipped_without_the_door(),
        tol,
    );
    let doc = at(3.151e3 * eps);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    report(
        "whole-box@3.151e3eps shipped",
        &doc,
        &ParamBox::of(&analyzed),
        SymRules::shipped(),
        tol,
    );
    report(
        "whole-box@3.151e3eps door-shut",
        &doc,
        &ParamBox::of(&analyzed),
        SymRules::shipped_without_the_door(),
        tol,
    );
    let mut pass = String::new();
    for stage in 0..4 {
        geom_core::k_stats::identity_pass_set(&pass);
        let t = Instant::now();
        let (lo, hi, set) = bound(&at, SymRules::shipped(), tol, 1.0e1 * eps, 1.0e7 * eps, 16);
        println!(
            "PROBE stage {stage} passing [{pass}]: certifies {:.4e}·eps refuses {:.4e}·eps ({:.1}s)",
            lo / eps,
            hi / eps,
            t.elapsed().as_secs_f64()
        );
        let Some(set) = set else { break };
        println!("{}", render_over_band(&set));
        if hi.is_finite() {
            let d = at(hi);
            let a = analyzed_box(&d, &AnalysisPolicy::default());
            report(
                &format!("stage {stage} at refusing end"),
                &d,
                &ParamBox::of(&a),
                SymRules::shipped(),
                tol,
            );
        }
        let Some(top) = set.first() else { break };
        if !pass.is_empty() {
            pass.push(',');
        }
        pass.push_str(top.predicate);
    }
    geom_core::k_stats::identity_pass_set("");
    panic!("PROBE done (deliberate red so nextest prints the output)");
}
