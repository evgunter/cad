//! NEVER MERGE. A survey: pairs of primitives under each Boolean, one length
//! boxed, through the editor's drive. `ZZ_CASE=a;b`, `ZZ_W` the half-width
//! (1e-3), `ZZ_DEPTH` (8), `ZZ_LEAVES` (256).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, unused)]
use crate::corpus::{self, PlacePart, placed_in, revolved};
use crate::fixture::{Recorder, len, len2, scl};
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, BodyRead, CancelToken, Coord, Dimension, Distribution, DocEdit, EvalOptions,
    Evaluation, Formula, FreeVar, LoopEntry, LoopProgram, Node, Operand, Placed, ProfileDoc, ProfileProgram,
    ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, TargetAxis, UnitSym, VarName,
    evaluate,
};
use geom_core::{Interval, Sym, SymRules, Tol};
use std::collections::BTreeMap;
use std::sync::Arc;

fn p() -> Formula {
    Formula::named(VarName::from_static("p"), Dimension::Length)
}
fn neg(f: Formula) -> Formula {
    Formula::mul(f, scl(-1.0)).unwrap()
}
fn sq(cx: f64, cy: f64, w: f64, h: f64) -> LoopProgram<Formula> {
    LoopProgram::polygon([
        (cx - w / 2.0, cy - h / 2.0),
        (cx + w / 2.0, cy - h / 2.0),
        (cx + w / 2.0, cy + h / 2.0),
        (cx - w / 2.0, cy + h / 2.0),
    ])
    .unwrap()
}
/// A square about the origin whose half side is `f`.
fn sq_by(f: Formula) -> LoopProgram<Formula> {
    let (a, b) = (f.clone(), neg(f));
    LoopProgram::polygon_expr([
        [b.clone(), b.clone()],
        [a.clone(), b.clone()],
        [a.clone(), a.clone()],
        [b, a],
    ])
}
fn circle(radius: Formula) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius,
    }
}
fn prism(r: &mut Recorder, loops: Vec<LoopProgram<Formula>>, h: f64) -> Operand {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: loops.into_iter().map(LoopEntry::Drawn).collect(),
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(h),
        slide: editor_core::straight(),
    })
    .into()
}
/// A ball about the origin, its poles on `y`.
fn ball(r: &mut Recorder, radius: f64) -> Operand {
    revolved(
        r,
        vec![
            ProgramStep::Start(len2([0.0, -radius])),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([0.0, radius])),
                b: scl(1.0),
            }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    )
    .body()
}
/// A cone about `y`: its base at `y = 0`, its apex at `y = h`.
fn cone(r: &mut Recorder, base: f64, h: f64) -> Operand {
    let to = |x, y| ProgramTarget::Point(len2([x, y]));
    revolved(
        r,
        vec![
            ProgramStep::Start(len2([0.0, 0.0])),
            ProgramStep::LineTo(to(base, 0.0)),
            ProgramStep::LineTo(to(0.0, h)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    )
    .body()
}
/// `tool` in `body`'s space: turned about its axes, then slid.
fn at(
    r: &mut Recorder,
    body: &Operand,
    tool: Operand,
    slides: [Formula; 3],
    spins: [Formula; 3],
) -> RecipeNodeId {
    let axes = [TargetAxis::X, TargetAxis::Y, TargetAxis::Z];
    let values = axes
        .into_iter()
        .zip(slides)
        .map(|(a, f)| (Coord::slide(a), f))
        .chain(
            axes.into_iter()
                .zip(spins)
                .map(|(a, f)| (Coord::Spin(Some(a)), f)),
        )
        .collect();
    placed_in(
        r,
        body,
        tool,
        Placed {
            mates: Vec::new(),
            values,
        },
    )
}
fn l(x: f64) -> Formula {
    if x == 0.0 {
        Formula::zero(Dimension::Length)
    } else {
        len(x)
    }
}
fn turn(n: u64) -> Formula {
    Formula::turn_over(n).unwrap()
}
fn z() -> Formula {
    Formula::zero(Dimension::Angle)
}

const PAIRS: [(&str, f64); 18] = [
    ("disc on disc, spin", 0.7),
    ("disc on disc wide, spin", 1.9),
    ("ball-sqtube off seam, height", 0.3),
    ("ball-sqtube off seam, bore", 0.1),
    ("ball-rod off seam, height", 0.3),
    ("ball-sqtube mid, height", 0.0),
    ("ball-sqtube mid, bore", 0.1),
    ("ball-sqtube high, height", 0.3),
    ("ball-sqtube high, bore", 0.1),
    ("ball-rod off-centre, height", 0.3),
    ("rod-rod crossing, radius", 0.3),
    ("rod-rod crossing, height", 0.1),
    ("box-rod through, radius", 0.3),
    ("box-ball sunk, height", 1.2),
    ("box-cone, height", 0.8),
    ("rod-rod parallel, offset", 0.6),
    ("plate-sqtube about its axis 30, slide", 0.1),
    ("plate-sqtube tilted 30, slide", 0.1),
];
fn build(pair: &str, value: f64, op: &str, w: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let dim = if pair.starts_with("disc") {
        Dimension::Angle
    } else {
        Dimension::Length
    };
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("p"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim,
            value,
            display_unit: UnitSym::canonical_for(dim),
            distribution: Some(Distribution::Uniform { lo: -w, hi: w }),
        }),
    });
    let r = &mut r;
    let still = || [z(), z(), z()];
    let along_x = || [z(), turn(4), z()];
    let (a, b) = match pair {
        "disc on disc, spin" | "disc on disc wide, spin" => {
            let a = prism(r, vec![circle(len(1.0))], 1.0);
            let t = prism(r, vec![circle(len(1.0))], 1.0);
            let q = Formula::named(VarName::from_static("p"), Dimension::Angle);
            let b = at(r, &a, t, [l(0.0), l(0.0), l(1.0)], [z(), z(), q]);
            (a, b)
        }
        "ball-sqtube mid, height" | "ball-sqtube high, height" => {
            let a = ball(r, 1.0);
            let t = prism(r, vec![sq(0.0, 0.0, 0.4, 0.4), sq(0.0, 0.0, 0.2, 0.2)], 3.0);
            let b = at(r, &a, t, [l(-1.5), p(), l(0.0)], along_x());
            (a, b)
        }
        "ball-sqtube mid, bore" | "ball-sqtube high, bore" => {
            let y = if pair.contains("mid") { 0.0 } else { 0.3 };
            let a = ball(r, 1.0);
            let t = prism(r, vec![sq(0.0, 0.0, 0.4, 0.4), sq_by(p())], 3.0);
            let b = at(r, &a, t, [l(-1.5), l(y), l(0.0)], along_x());
            (a, b)
        }
        "ball-sqtube off seam, height" => {
            let a = ball(r, 1.0);
            let t = prism(r, vec![sq(0.0, 0.0, 0.4, 0.4), sq(0.0, 0.0, 0.2, 0.2)], 3.0);
            let b = at(r, &a, t, [l(-1.5), l(0.0), p()], along_x());
            (a, b)
        }
        "ball-sqtube off seam, bore" => {
            let a = ball(r, 1.0);
            let t = prism(r, vec![sq(0.0, 0.0, 0.4, 0.4), sq_by(p())], 3.0);
            let b = at(r, &a, t, [l(-1.5), l(0.0), l(0.3)], along_x());
            (a, b)
        }
        "ball-rod off seam, height" => {
            let a = ball(r, 1.0);
            let t = prism(r, vec![circle(len(0.25))], 3.0);
            let b = at(r, &a, t, [l(-1.5), l(0.0), p()], along_x());
            (a, b)
        }
        "ball-rod off-centre, height" => {
            let a = ball(r, 1.0);
            let t = prism(r, vec![circle(len(0.25))], 3.0);
            let b = at(r, &a, t, [l(-1.5), p(), l(0.0)], along_x());
            (a, b)
        }
        "rod-rod crossing, radius" => {
            let a = prism(r, vec![circle(len(0.5))], 3.0);
            let t = prism(r, vec![circle(p())], 3.0);
            let b = at(r, &a, t, [l(-1.5), l(0.0), l(1.5)], along_x());
            (a, b)
        }
        "rod-rod crossing, height" => {
            let a = prism(r, vec![circle(len(0.5))], 3.0);
            let t = prism(r, vec![circle(len(0.3))], 3.0);
            let b = at(r, &a, t, [l(-1.5), p(), l(1.5)], along_x());
            (a, b)
        }
        "box-rod through, radius" => {
            let a = prism(r, vec![sq(1.0, 1.0, 2.0, 2.0)], 1.0);
            let t = prism(r, vec![circle(p())], 2.0);
            let b = at(r, &a, t, [l(1.0), l(0.9), l(-0.5)], still());
            (a, b)
        }
        "box-ball sunk, height" => {
            let a = prism(r, vec![sq(1.0, 1.0, 2.0, 2.0)], 1.0);
            let t = ball(r, 0.5);
            let b = at(r, &a, t, [l(1.0), l(0.9), p()], [turn(4), z(), z()]);
            (a, b)
        }
        "box-cone, height" => {
            let a = prism(r, vec![sq(1.0, 1.0, 2.0, 2.0)], 1.0);
            let t = cone(r, 0.6, 1.0);
            let b = at(r, &a, t, [l(1.0), l(0.9), p()], [turn(4), z(), z()]);
            (a, b)
        }
        "rod-rod parallel, offset" => {
            let a = prism(r, vec![circle(len(0.5))], 2.0);
            let t = prism(r, vec![circle(len(0.5))], 2.0);
            let b = at(r, &a, t, [p(), l(0.0), l(0.3)], still());
            (a, b)
        }
        "plate-sqtube about its axis 30, slide" | "plate-sqtube tilted 30, slide" => {
            let a = prism(r, vec![sq(0.0, 0.0, 2.0, 2.0)], 0.2);
            let t = prism(r, vec![sq(0.0, 0.0, 0.4, 0.4), sq(0.0, 0.0, 0.2, 0.2)], 2.0);
            let (spin, slide) = if pair.contains("tilted") {
                ([z(), turn(12), z()], [p(), l(0.05), l(-0.8)])
            } else {
                ([z(), z(), turn(12)], [p(), l(0.05), l(-0.8)])
            };
            let b = at(r, &a, t, slide, spin);
            (a, b)
        }
        _ => panic!("no pair {pair}"),
    };
    let both = || Bodies::spelled(vec![BodyRead::plain(a.clone()), b.into()]);
    let whole = match op {
        "sub" => r.insert(Node::Subtract {
            from: BodyRead::plain(a.clone()),
            tool: b.into(),
        }),
        "int" => r.insert(Node::Intersect { members: both() }),
        "uni" => r.insert(Node::Union { members: both() }),
        _ => panic!("no op {op}"),
    };
    r.place_part(whole);
    r.doc.clone()
}
fn env<X: std::str::FromStr>(k: &str, d: X) -> X {
    std::env::var(k)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(d)
}
fn cut(s: String, n: usize) -> String {
    s.chars().take(n).collect::<String>().replace('\n', " ")
}
#[test]
fn zz_prim_list() {
    for (n, _) in PAIRS {
        for op in ["sub", "int", "uni"] {
            println!("CASE {n} {op}");
        }
    }
}
#[test]
fn zz_prim() {
    let tol = Tol::witness();
    let w: f64 = env("ZZ_W", 1e-3);
    for want in std::env::var("ZZ_CASE").unwrap().split(';') {
        println!("== {want}");
        let (pair, op) = want.rsplit_once(' ').unwrap();
        let value = PAIRS.iter().find(|(n, _)| *n == pair).unwrap().1;
        let doc = build(pair, value, op, w);
        let f: Evaluation<f64> = evaluate(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        )
        .expect("runs");
        let bad: Vec<String> = f
            .order
            .iter()
            .filter_map(|id| f.node_error(*id))
            .take(1)
            .map(|e| cut(format!("{} || {:?}", e.kind_spoken(&doc, &f), e.kind), 1500))
            .collect();
        println!(
            "F64 {want}|{}",
            if bad.is_empty() {
                "builds".into()
            } else {
                bad.join(" ")
            }
        );
        if bad.is_empty() {
            let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
            let t = std::time::Instant::now();
            let v = drive(
                &doc,
                &analyzed,
                &DriveConfig {
                    max_depth: env("ZZ_DEPTH", 8),
                    max_leaves: env("ZZ_LEAVES", 256),
                    parallel: std::env::var("ZZ_PAR").is_ok(),
                    symbolic: editor_core::drive::SymbolicDials {
                        
                        retry: geom_core::SymRetry {
                            bits: std::env::var("ZZ_BITS").ok().map_or(DriveConfig::default().symbolic.retry.bits, |v| v.parse().ok().filter(|&b: &u64| b > 0)),
                            ..DriveConfig::default().symbolic.retry
                        },
                        ..DriveConfig::default().symbolic
                    },
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                tol,
            );
            let s = t.elapsed().as_secs_f64();
            if false {
                
            }
            match v {
                Err(e) => println!("ROW {want}|DRIVE-ERR|{}|{s:.1}", cut(format!("{e:?}"), 400)),
                Ok(v) => {
                    let c = v.receipt();
                    println!(
                        "ROW {want}|c{} r{} s{}|{:?}|{:?}|{s:.1}",
                        c.certified,
                        c.refused,
                        c.splits,
                        v.accounting().certified,
                        v.accounting().refused
                    );
                    let mut why: BTreeMap<String, usize> = BTreeMap::new();
                    for leaf in v.refused() {
                        *why.entry(cut(format!("{:?}", leaf.reason), 420))
                            .or_default() += 1;
                    }
                    for (k, n) in why.iter().take(4) {
                        println!("  WHY {n} {k}");
                    }
                    // The stopping readings, over the whole box and, where some
                    // leaf refused, over the first refused leaf.
                    let boxes = std::iter::once(ParamBox::of(&analyzed))
                        .chain(v.refused().first().map(|l| l.box_.clone()));
                    for (k, b) in boxes.enumerate() {
                        if c.refused == 0 {
                            break;
                        }
                        let o = EvalOptions {
                            param_box: Some(Arc::new(b)),
                            ..EvalOptions::default()
                        };
                        geom_core::sym::with_session_rules(
                            DriveConfig::default().symbolic.budget(),
                            SymRules::shipped(),
                            || {
                                let shape = std::env::var("ZZ_SHAPE").ok();
                                if shape.is_some() && k == 0 {
                                    geom_core::sym::report::explain_depth(env("ZZ_EXPLAIN", 0));
                                    geom_core::sym::report::start_shape_report();
                                }
                                let ev: Evaluation<Sym<Interval>> =
                                    evaluate(&doc, None, &CancelToken::new(), &o, tol)
                                        .expect("runs");
                                if let Some(want) = shape.filter(|_| k == 0) {
                                    for d in geom_core::sym::report::take_shape_report() {
                                        if matches!(
                                            d.outcome,
                                            geom_core::sym::report::ShapeOutcome::Indeterminate
                                        ) && format!("{:?}", d.predicate).contains(&want)
                                        {
                                            println!("SHAPE {:?} {:?}", d.predicate, d.enclosure);
                                            println!(
                                                "   plain {}",
                                                cut(format!("{:?}", d.form), 60000)
                                            );
                                            println!(
                                                "   early {}",
                                                cut(format!("{:?}", d.early_form), 60000)
                                            );
                                            println!(
                                                "   explain {}",
                                                d.explain
                                                    .clone()
                                                    .unwrap_or_default()
                                                    .chars()
                                                    .take(200000)
                                                    .collect::<String>()
                                            );
                                        }
                                    }
                                }
                                for id in &ev.order {
                                    let kind = cut(format!("{:?}", doc.node(*id).unwrap()), 12);
                                    let part = f.stand(*id).ok().zip(ev.stand(*id).ok()).and_then(
                                        |(x, y)| {
                                            let (x, y) = (x.verdicts(), y.verdicts());
                                            let c = x
                                                .iter()
                                                .zip(y.iter())
                                                .take_while(|(p, q)| p == q)
                                                .count();
                                            (c < x.len().max(y.len())).then(|| {
                                                for (who, v) in [("f64", &x), ("box", &y)] {
                                                    for (i, w) in v
                                                        .iter()
                                                        .enumerate()
                                                        .skip(c.saturating_sub(14))
                                                        .take(24)
                                                    {
                                                        println!("  CTX{k} {who} {i} {w:?}");
                                                    }
                                                }
                                                format!(
                                                    "{c}: {:?} | {:?}",
                                                    x.iter().nth(c),
                                                    y.iter().nth(c)
                                                )
                                            })
                                        },
                                    );
                                    if let Some(part) = part {
                                        println!("  PART{k} {kind} {part}");
                                    }
                                    if let Some(e) = ev.stand(*id).ok().map(|s| s.escalations()) {
                                        let mut m: BTreeMap<String, usize> = BTreeMap::new();
                                        for x in e.iter() {
                                            *m.entry(format!("{:?}", x.predicate()))
                                                .or_default() += 1;
                                        }
                                        if let Some(x) = e.iter().next() {
                                            println!("  OPEN{k} {kind} {m:?} first {:?}", x);
                                        }
                                    }
                                }
                                if let Some(e) = ev.order.iter().find_map(|id| ev.node_error(*id)) {
                                    println!(
                                        "  ERR{k} {}",
                                        cut(
                                            format!("{} || {:?}", e.kind_spoken(&doc, &ev), e.kind),
                                            1800
                                        )
                                    );
                                }
                            },
                        );
                    }
                }
            }
        }
        println!("== end");
    }
}
