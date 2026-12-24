//! Review probes of `ellipse(c, along, a, b)` in a document (PR 10553).
//! Not for merge: each prints what it measured (`--nocapture`).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
use crate::fixture::{self, len, scl};
use editor_core::{
    Axis3, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar, LoftSection,
    LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId,
    StationMove, ValuePayload, VarDecl, VarName, apply, evaluate, persist,
};
use geom_core::Tol;
use profile::{ArcSweep, SegmentKind};

fn tol() -> Tol {
    Tol::witness()
}
const VARS: [(&str, Dimension, f64); 6] = [
    ("cx", Dimension::Length, 0.5),
    ("cy", Dimension::Length, 0.25),
    ("dx", Dimension::Scalar, 3.0),
    ("dy", Dimension::Scalar, 4.0),
    ("a", Dimension::Length, 2.0),
    ("b", Dimension::Length, 1.0),
];
fn v(n: &'static str) -> Formula {
    let d = VARS.iter().find(|x| x.0 == n).unwrap().1;
    Formula::named(VarName::from_static(n), d)
}
fn oval() -> LoopProgram<Formula> {
    LoopProgram::Ellipse {
        centre: [v("cx"), v("cy")],
        along: [v("dx"), v("dy")],
        a: v("a"),
        b: v("b"),
    }
}
fn declared() -> ProfileDoc {
    let mut d = ProfileDoc::empty_derived("review_d5_whole", tol());
    for (n, dim, x) in VARS {
        d = apply(
            &d,
            &DocEdit::DeclareVar {
                name: VarName::from_static(n),
                def: VarDecl::Free(FreeVar::continuous(dim, x)),
            },
            tol(),
        )
        .unwrap()
        .doc;
    }
    d
}
fn profile(d: ProfileDoc, loops: Vec<LoopProgram<Formula>>) -> (ProfileDoc, RecipeNodeId) {
    fixture::insert(
        d,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    )
}
fn set(d: &ProfileDoc, n: &'static str, x: f64) -> ProfileDoc {
    let dim = VARS.iter().find(|q| q.0 == n).unwrap().1;
    apply(
        d,
        &DocEdit::DefineVar {
            var: VarName::from_static(n).into(),
            def: VarDecl::Free(FreeVar::continuous(dim, x)),
            fresh: Vec::new(),
        },
        tol(),
    )
    .unwrap()
    .doc
}
fn eval(d: &ProfileDoc, prior: Option<&Evaluation<f64>>) -> Evaluation<f64> {
    evaluate::<f64>(
        d,
        prior,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol(),
    )
}
fn read(ev: &Evaluation<f64>, n: RecipeNodeId) -> String {
    match ev.usable(n) {
        Ok(x) => match &x.payload {
            ValuePayload::Profile(p) => p
                .validated
                .loops()
                .iter()
                .flat_map(|l| l.segments().iter().map(|s| (s.start, s.kind)))
                .map(|(at, k)| match k {
                    SegmentKind::Ellipse {
                        ellipse: e, turn, ..
                    } => format!(
                        "ellipse {:?}x{:?} along {:?} {turn:?} from {at:?}",
                        e.semi_u,
                        e.semi_v,
                        e.principal.get()
                    ),
                    o => format!("{o:?}"),
                })
                .collect(),
            o => o.kind_name().to_string(),
        },
        Err(_) => fixture::own_failure(ev, n).map_or("poisoned".into(), |e| e.kind.to_string()),
    }
}

#[test]
fn d5w_every_value_is_driven_and_the_memo_follows() {
    let (d, n) = profile(declared(), vec![oval()]);
    let first = eval(&d, None);
    println!("base: {}", read(&first, n));
    for (name, x) in [
        ("cx", 0.75),
        ("cy", -0.75),
        ("dx", -3.0),
        ("dy", 0.0),
        ("a", 2.0 + 1e-12),
        ("a", 0.5),
        ("a", 1.0),
        ("a", -1.0),
        ("b", 3.0),
        ("b", 0.0),
    ] {
        let e = set(&d, name, x);
        let memo = read(&eval(&e, Some(&first)), n);
        assert_eq!(memo, read(&eval(&e, None), n), "{name}={x}");
        println!("{name}={x}: {memo}");
    }
    // Two parameters swapped are two values: a warm prior must not serve.
    let e = set(&set(&d, "a", 1.0), "b", 2.0);
    let memo = read(&eval(&e, Some(&first)), n);
    assert_eq!(memo, read(&eval(&e, None), n));
    assert_ne!(memo, read(&first, n));
    println!("a, b swapped: {memo}");
}

#[test]
fn d5w_saves_and_loads() {
    let (d, n) = profile(declared(), vec![oval()]);
    let text = persist::save(&d, tol()).unwrap();
    let back = persist::load(&text, tol()).unwrap();
    assert_eq!(text, persist::save(&back, tol()).unwrap());
    assert_eq!(read(&eval(&d, None), n), read(&eval(&back, None), n));
    println!("saved and loaded: {}", read(&eval(&back, None), n));
}

/// Each value over a range: the variable's distribution, certified by the
/// driver's replay at the box.
#[test]
fn d5w_each_value_over_a_range() {
    use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
    use editor_core::{Distribution, UnitSym};
    for (name, r) in [
        ("cx", 0.25),
        ("cy", 0.25),
        ("dx", 0.25),
        ("dy", 0.25),
        ("a", 0.25),
        ("b", 0.25),
        ("a", 1.5),
    ] {
        let (d, n) = profile(declared(), vec![oval()]);
        let &(_, dim, value) = VARS.iter().find(|q| q.0 == name).unwrap();
        let d = apply(
            &d,
            &DocEdit::DefineVar {
                var: VarName::from_static(name).into(),
                def: VarDecl::Free(FreeVar::Continuous {
                    dim,
                    value,
                    display_unit: UnitSym::canonical_for(dim),
                    distribution: Some(Distribution::Uniform { lo: -r, hi: r }),
                }),
                fresh: Vec::new(),
            },
            tol(),
        )
        .unwrap()
        .doc;
        let root = analyzed_box(&d, &AnalysisPolicy::default());
        let (decided, refusal, _) = crate::m10_8_arc_family_interval::replay(
            &d,
            &ParamBox::of(&root),
            geom_core::SymRules::shipped(),
            tol(),
        );
        println!(
            "{name} +- {r} (node {}): {} decisions, refusal {refusal:?}",
            n.0,
            decided.len()
        );
    }
}

fn loft(mut doc: ProfileDoc, sections: [LoopProgram<Formula>; 2]) -> String {
    let mut ids = Vec::new();
    for l in sections {
        let (d, id) = profile(doc, vec![l]);
        doc = d;
        ids.push(id);
    }
    let (doc, l) = fixture::insert(
        doc,
        Node::Loft {
            first: ids[0].into(),
            then: vec![LoftSection {
                id: None,
                profile: ids[1].into(),
                station: vec![StationMove::Slide {
                    along: Axis3::Z,
                    by: len(1.0),
                }],
            }],
            v_degree: Formula::count(1),
            first_id: None,
        },
    );
    let ev = eval(&doc, None);
    let own = |n| read(&ev, n);
    format!(
        "sections [{}] [{}]\n   loft: {}",
        own(ids[0]).chars().take(200).collect::<String>(),
        own(ids[1]).chars().take(200).collect::<String>(),
        match ev.usable(l) {
            Ok(_) => "BUILDS".to_owned(),
            Err(_) => ev
                .node_error(l)
                .map_or("poisoned".into(), |e| e.spoken(&doc, &ev).to_string()),
        }
    )
}
/// The 2 by 1 ellipse about the origin as `n` ellipse arcs.
fn arcs(n: usize) -> LoopProgram<Formula> {
    let at = |k: usize| {
        let t = std::f64::consts::TAU * k as f64 / n as f64;
        [len(2.0 * t.cos()), len(t.sin())]
    };
    let mut steps = vec![ProgramStep::At(at(0))];
    for k in 1..=n {
        if k > 1 {
            steps.push(ProgramStep::Tangent);
        }
        steps.push(ProgramStep::EllipseTo {
            c: [len(0.0), len(0.0)],
            along: [scl(1.0), scl(0.0)],
            factor: scl(2.0),
            winding: ArcSweep::Ccw,
            target: if k == n {
                ProgramTarget::StartArriving
            } else {
                ProgramTarget::Point(at(k))
            },
        });
    }
    LoopProgram::Chain(steps)
}
/// Claim 8: the loft's advice, followed.
#[test]
fn d5w_the_lofts_advice_followed() {
    let doc = || ProfileDoc::empty_derived("review_d5_loft", tol());
    let e = |a: f64, b: f64| LoopProgram::ellipse([0.0, 0.0], [1.0, 0.0], a, b).unwrap();
    let circle = || LoopProgram::circle(0.0, 0.0, 1.0).unwrap();
    let rect = || LoopProgram::rectangle(0.0, 0.0, 2.0, 2.0).unwrap();
    println!("asked: {}", loft(doc(), [e(2.0, 1.0), circle()]));
    println!("followed, 2 arcs: {}", loft(doc(), [arcs(2), circle()]));
    println!("asked: {}", loft(doc(), [rect(), e(2.0, 1.0)]));
    println!("followed, 4 arcs: {}", loft(doc(), [rect(), arcs(4)]));
    println!("two ellipses: {}", loft(doc(), [e(2.0, 1.0), e(1.0, 0.5)]));
}
