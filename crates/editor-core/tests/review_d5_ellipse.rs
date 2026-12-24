//! Review probes of `ellipse_to` in a document (PR 10480). Not for merge.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
use crate::fixture::{self, len, len2, scl};
use editor_core::{
    CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar, LoopProgram, Node,
    ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, ValuePayload, VarDecl,
    VarName, apply, evaluate, persist,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Tol};
use profile::{ArcSweep, ConstructedSegment};

fn tol() -> Tol {
    Tol::witness()
}
const VARS: [(&str, Dimension, f64); 5] = [
    ("k", Dimension::Scalar, 2.0),
    ("cx", Dimension::Length, 0.0),
    ("cy", Dimension::Length, 0.0),
    ("px", Dimension::Length, 0.0),
    ("ax", Dimension::Scalar, 1.0),
];
fn v(n: &'static str) -> Formula {
    let d = VARS.iter().find(|x| x.0 == n).unwrap().1;
    Formula::named(VarName::from_static(n), d)
}
fn doc(w: ArcSweep, open: bool, y: f64) -> (ProfileDoc, RecipeNodeId) {
    let mut d = ProfileDoc::empty_derived("review_d5_ellipse", tol());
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
    let mut steps = vec![
        ProgramStep::At(len2([2.0, 0.0])),
        ProgramStep::EllipseTo {
            c: [v("cx"), v("cy")],
            along: [v("ax"), scl(0.0)],
            factor: v("k"),
            winding: w,
            target: ProgramTarget::Point([v("px"), len(y)]),
        },
    ];
    if !open {
        steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    }
    let program = ProfileProgram {
        loops: vec![LoopProgram::Chain(steps)],
        ids: Vec::new(),
        on: None,
    };
    fixture::insert(
        d,
        if open {
            Node::Path(program)
        } else {
            Node::Profile(program)
        },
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
fn read(ev: &Evaluation<f64>, n: RecipeNodeId) -> String {
    match ev.usable(n) {
        Ok(x) => match &x.payload {
            ValuePayload::Path(c) => c
                .legs()
                .map(|l| match l.segment {
                    ConstructedSegment::Ellipse { ellipse: e } => format!(
                        "ellipse {}x{} sweep {} -> ({}, {})",
                        e.semi_u, e.semi_v, e.sweep, l.to.x, l.to.y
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
fn d5_parameters_drive_every_field_and_the_memo_follows() {
    let (d, n) = doc(ArcSweep::Cw, true, -1.0);
    let first = evaluate::<f64>(
        &d,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol(),
    );
    println!("base: {}", read(&first, n));
    for (name, x) in [
        ("k", 2.0 + 1e-12),
        ("k", 3.0),
        ("cx", 0.1),
        ("cy", 0.1),
        ("px", 0.1),
        ("ax", -1.0),
        ("ax", 0.5),
        ("k", 1.0),
        ("k", 0.0),
    ] {
        let e = set(&d, name, x);
        let memo = evaluate(
            &e,
            Some(&first),
            &CancelToken::new(),
            &EvalOptions::default(),
            tol(),
        );
        let cold = evaluate::<f64>(
            &e,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol(),
        );
        assert_eq!(read(&memo, n), read(&cold, n));
        println!("{name}={x}: {}", read(&memo, n));
    }
    // a different way round is a different value, on the same prior
    let (ccw, m) = doc(ArcSweep::Ccw, true, -1.0);
    let memo = evaluate(
        &ccw,
        Some(&first),
        &CancelToken::new(),
        &EvalOptions::default(),
        tol(),
    );
    println!("ccw on the cw prior: {}", read(&memo, m));
}
#[test]
fn d5_saves_and_loads() {
    for w in [ArcSweep::Cw, ArcSweep::Ccw] {
        for open in [true, false] {
            let (d, n) = doc(w, open, -1.0);
            let text = persist::save(&d, tol()).unwrap();
            let back = persist::load(&text, tol()).unwrap();
            assert_eq!(text, persist::save(&back, tol()).unwrap());
            let of = |d: &ProfileDoc| {
                read(
                    &evaluate::<f64>(d, None, &CancelToken::new(), &EvalOptions::default(), tol()),
                    n,
                )
            };
            assert_eq!(of(&d), of(&back));
            println!("{w:?} open {open}: {}", of(&back));
            if open && w == ArcSweep::Cw {
                if let Some(i) = text.find("EllipseTo") {
                    println!("{}", &text[i.saturating_sub(20)..(i + 700).min(text.len())]);
                }
            }
        }
    }
}
#[test]
fn d5_interval_lane() {
    let (d, n) = doc(ArcSweep::Ccw, true, 1.0);
    let ev = evaluate::<Interval>(
        &d,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol(),
    );
    let ValuePayload::Path(c) = &ev.usable(n).ok().unwrap().payload else {
        panic!()
    };
    for l in c.legs() {
        if let ConstructedSegment::Ellipse { ellipse: e } = l.segment {
            println!(
                "interval sweep {}..{} semi_u {}..{}",
                e.sweep.lo(),
                e.sweep.hi(),
                e.semi_u.lo(),
                e.semi_u.hi()
            );
            assert!(e.sweep.lo() <= 1.570796326794897 && e.sweep.hi() >= 1.570796326794896);
        }
    }
}
