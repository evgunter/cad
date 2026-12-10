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

// ------------------------------------------- arc-carrier fillet documents

use editor_core::{
    Dimension, Distribution, DocEdit, EntityKind, Formula, FreeVar, GeomPred, LoopProgram,
    MeasurePrimitive, NamePat, Node, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget,
    Selector, SitedRef, SurfaceKindSet, UnitSym, VarName, select_where,
};

use crate::fixture::{Recorder, len, len2, scl};

const MM: f64 = 1.0e-3;

fn fr() -> Formula {
    Formula::named(VarName::from_static("fillet_r"), Dimension::Length)
}

fn pt(x: f64, y: f64) -> ProgramTarget<Formula> {
    ProgramTarget::Point(len2([x * MM, y * MM]))
}

fn centre(x: f64, y: f64, target: ProgramTarget<Formula>) -> ProgramArcData<Formula> {
    ProgramArcData::Center {
        c: len2([x * MM, y * MM]),
        winding: profile::ArcSweep::Ccw,
        target,
    }
}

/// The chain `steps` extruded, a bore at `bore` drilled through it, and
/// the distance from the body's first cylindrical wall to the bore wall
/// asserted non-negative; `fillet_r` nominal `r` mm, uniform ±2e-5·scale.
fn arc_doc(
    steps: Vec<ProgramStep<Formula>>,
    r: f64,
    bore: [f64; 3],
    scale: f64,
    tol: Tol,
) -> ProfileDoc {
    let mut rec = Recorder::new();
    rec.push(DocEdit::DeclareVar {
        name: VarName::from_static("fillet_r"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: r * MM,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -2.0e-5 * scale,
                hi: 2.0e-5 * scale,
            }),
        }),
    });
    let profile = rec.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Chain(steps)],
        ids: Vec::new(),
        on: None,
    }));
    let thickness = len(1.2e-3);
    let body = rec.insert(Node::Extrude {
        profile: profile.into(),
        distance: thickness.clone(),
    });
    let bore_profile = rec.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Circle {
            centre: [len(bore[0] * MM), len(bore[1] * MM)],
            radius: len(bore[2] * MM),
        }],
        ids: Vec::new(),
        on: None,
    }));
    let bore_body = rec.insert(Node::Extrude {
        profile: bore_profile.into(),
        distance: thickness,
    });
    let bore_body = rec.against(body, bore_body, &editor_core::Frame::IDENTITY);
    let refs = {
        let ev: editor_core::Evaluation<f64> = editor_core::evaluate(
            &rec.doc,
            None,
            &editor_core::CancelToken::new(),
            &editor_core::EvalOptions::default(),
            tol,
        );
        let env = rec.doc.var_env::<f64>();
        let wall = |node: editor_core::RecipeNodeId| {
            let mut faces = select_where(
                &ev,
                node,
                &Selector::of(NamePat::of_kind(EntityKind::Face)),
                &[GeomPred::SurfaceKind(SurfaceKindSet::just(
                    geom::SurfaceKind::Cylinder,
                ))],
                &env,
                tol,
            )
            .expect("the surface-kind atom is exact");
            faces.sort();
            assert!(
                !faces.is_empty(),
                "no cylindrical wall on node {node:?}: {:?}",
                ev.result(node).map(|_| ())
            );
            SitedRef::new(node, faces.remove(0))
        };
        vec![wall(body), wall(bore_body)]
    };
    let measured = rec.measure(&[MeasurePrimitive::Distance { a: 0, b: 1 }], &refs);
    let assertion = rec.insert(Node::Assertion(editor_core::Claim::Value {
        value: rec.len_of(measured.outputs[0]),
        bound: len(0.0),
        relation: editor_core::AssertionRelation::AtLeast,
    }));
    let _ = assertion;
    rec.doc
}

/// Line → arc, the fillet INSIDE the carrier circle (internal): a
/// quarter disc of radius 2 mm, its round corner filleted.
fn quarter(scale: f64, tol: Tol) -> ProfileDoc {
    arc_doc(
        vec![
            ProgramStep::At([len(0.0), len(2.0 * MM)]),
            ProgramStep::LineTo(pt(0.0, 0.0)),
            ProgramStep::Toward {
                dx: scl(1.0),
                dy: scl(0.0),
            },
            ProgramStep::FilletArc {
                radius: fr(),
                spec: centre(0.0, 0.0, ProgramTarget::Start),
            },
        ],
        0.5,
        [0.6, 0.6, 0.2],
        scale,
        tol,
    )
}

/// Line → arc and arc → line, the fillets OUTSIDE the boss circle
/// (external).
fn boss(scale: f64, tol: Tol) -> ProfileDoc {
    arc_doc(
        vec![
            ProgramStep::At([len(5.05 * MM), len(-1.6 * MM)]),
            ProgramStep::Toward {
                dx: scl(2.1),
                dy: scl(0.8),
            },
            ProgramStep::FilletArc {
                radius: fr(),
                spec: centre(7.0, 0.0, pt(8.5, 0.0)),
            },
            ProgramStep::ArcFillet {
                spec: ProgramArcData::Radius {
                    r: len(1.5 * MM),
                    side: profile::ArcSide::Left,
                },
                radius: fr(),
            },
            ProgramStep::At([len(4.05 * MM), len(1.35 * MM)]),
            ProgramStep::Toward {
                dx: scl(-4.1),
                dy: scl(0.3),
            },
            ProgramStep::Line(len(1.0 * MM)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
        0.5,
        [7.0, 0.0, 0.5],
        scale,
        tol,
    )
}

/// Arc → arc, the fillet inside both carriers (internal): the lens.
fn lens(scale: f64, tol: Tol) -> ProfileDoc {
    let tip = 0.75_f64.sqrt();
    arc_doc(
        vec![ProgramStep::ArcFilletArc {
            spec: centre(-0.5, 0.0, pt(0.0, -tip)),
            radius: fr(),
            spec2: centre(0.5, 0.0, ProgramTarget::Start),
        }],
        0.25,
        [0.0, 0.2, 0.2],
        scale,
        tol,
    )
}

#[test]
fn decide_tangency_probe_arc_fillets() {
    let tol = Tol::witness();
    let eps = tol.eps();
    println!("PROBE eps={eps:e}");
    let docs: [(&str, fn(f64, Tol) -> ProfileDoc); 3] =
        [("quarter", quarter), ("boss", boss), ("lens", lens)];
    for (name, at) in docs {
        let built = std::panic::catch_unwind(|| at(1.0, tol));
        let Ok(doc) = built else {
            println!("PROBE {name}: the document did not build");
            continue;
        };
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let nominal = nominal_box(&analyzed);
        report(
            &format!("{name} nominal shipped"),
            &doc,
            &nominal,
            SymRules::shipped(),
            tol,
        );
        report(
            &format!("{name} nominal door-shut"),
            &doc,
            &nominal,
            SymRules::shipped_without_the_door(),
            tol,
        );
        let at_s = |s: f64| at(s, tol);
        let t = Instant::now();
        let (lo, hi, set) = bound(
            &at_s,
            SymRules::shipped(),
            tol,
            1.0e0 * eps,
            1.0e7 * eps,
            14,
        );
        println!(
            "PROBE {name} ceiling: certifies {:.4e}·eps refuses {:.4e}·eps ({:.1}s)",
            lo / eps,
            hi / eps,
            t.elapsed().as_secs_f64()
        );
        if let Some(set) = set {
            println!("{}", render_over_band(&set));
        }
    }
    panic!("PROBE done (deliberate red so nextest prints the output)");
}
