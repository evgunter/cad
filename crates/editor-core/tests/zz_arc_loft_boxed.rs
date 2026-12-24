//! Probe: does a loft whose section holds an arc certify over a box?
#![allow(clippy::all, clippy::pedantic, clippy::restriction)]
use crate::fixture;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram,
    ProgramStep as P, ProgramTarget as G, UnitSym, VarName,
};
use fixture::{Recorder, len};
use geom_core::Tol;

fn disc(w: Formula) -> LoopProgram<Formula> {
    LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: w }
}
fn rect(w: Formula) -> LoopProgram<Formula> {
    let at = |x: Formula, y: f64| P::LineTo(G::Point([x, len(y)]));
    LoopProgram::Chain(vec![
        P::At([len(0.0), len(0.0)]),
        at(w.clone(), 0.0),
        at(w, 1.0),
        at(len(0.0), 1.0),
        P::LineTo(G::Start),
    ])
}
fn foot(w: Formula, h: f64, start: f64, r: Formula) -> LoopProgram<Formula> {
    let at = |x: Formula, y: f64| P::LineTo(G::Point([x, len(y)]));
    LoopProgram::Chain(vec![
        P::At([len(start), len(0.0)]),
        at(w.clone(), 0.0),
        at(w, h),
        at(len(0.0), h),
        P::Toward { dx: crate::fixture::scl(0.0), dy: crate::fixture::scl(-1.0) },
        P::Fillet(r),
        P::CloseTo,
    ])
}
/// One corner rounded at a fixed radius, the far side at `w`.
fn fixed_arc(w: Formula) -> LoopProgram<Formula> {
    foot(w, 1.0, 0.5, len(0.25))
}
/// One corner rounded at the radius `w`.
fn moving_arc(w: Formula) -> LoopProgram<Formula> {
    foot(len(3.0), 3.0, 2.0, w)
}
/// The half disc on the chord from the origin to `(w, 0)`.
fn half_disc(w: Formula) -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        P::At([len(0.0), len(0.0)]),
        P::LineTo(G::Point([w, len(0.0)])),
        P::ArcTo(editor_core::ProgramArcData::Bulge { target: G::Start, b: crate::fixture::scl(1.0) }),
    ])
}

fn doc(
    section: fn(Formula) -> LoopProgram<Formula>,
    half: f64,
    v_degree: i64,
    others: [f64; 2],
) -> (editor_core::ProfileDoc, editor_core::RecipeNodeId) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("w"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
        }),
    });
    let w = Formula::named(VarName::from_static("w"), Dimension::Length);
    let s: Vec<_> = [w, len(others[0]), len(others[1])]
        .into_iter()
        .map(|x| {
            r.insert(Node::Profile(ProfileProgram {
                loops: vec![section(x)],
                ids: Vec::new(),
                on: None,
            }))
        })
        .collect();
    let up = |k: usize| editor_core::LoftSection {
        id: None,
        profile: s[k].into(),
        station: vec![editor_core::StationMove::Slide {
            along: editor_core::Axis3::Z,
            by: len(k as f64),
        }],
    };
    let loft = r.insert(Node::Loft {
        first: s[0].into(),
        then: vec![up(1), up(2)],
        v_degree: Formula::count(v_degree.try_into().unwrap()),
        first_id: None,
    });
    (r.doc, loft)
}

#[test]
fn zz_table() {
    let cases: [(&str, fn(Formula) -> LoopProgram<Formula>, [f64; 2]); 5] = [
        ("polygon", rect, [1.3, 1.1]),
        ("disc", disc, [1.3, 1.1]),
        ("fixed arc", fixed_arc, [1.3, 1.1]),
        ("moving arc", moving_arc, [1.3, 1.1]),
        ("half disc", half_disc, [1.3, 1.1]),
    ];
    for (name, section, others) in cases {
        for (walls, degree) in [("smooth", 2), ("slabs", 1)] {
            let (d, loft) = doc(section, 1e-3, degree, others);
            let ev = editor_core::evaluate::<f64>(
                &d, None, &editor_core::CancelToken::new(), &editor_core::EvalOptions::default(), Tol::witness());
            let said = ev.node_error(loft).map(|e| format!("{:?}", e.kind));
            println!("ZZ {name} {walls} f64: {}", said.map_or("builds".into(), |s| s.chars().take(300).collect::<String>()));
            for half in [1e-3, 1e-5, 1e-7] {
                let (d, _) = doc(section, half, degree, others);
                let analyzed = analyzed_box(&d, &AnalysisPolicy::default());
                let t = std::time::Instant::now();
                match drive(&d, &analyzed, &DriveConfig { max_leaves: 32, ..DriveConfig::default() },
                    &editor_core::Stop::default(), Tol::witness()) {
                    Ok(v) => {
                        println!("ZZ {name} {walls} +-{half:e}: {:?} {:.1?}", v.receipt(), t.elapsed());
                        if let Some(l) = v.refused().first() {
                            println!("ZZ    {}", format!("{:?}", l.reason).chars().take(700).collect::<String>());
                        }
                    }
                    Err(e) => println!("ZZ {name} {walls} +-{half:e}: no drive {}", format!("{e:?}").chars().take(400).collect::<String>()),
                }
            }
        }
    }
    panic!("ZZ done");
}
