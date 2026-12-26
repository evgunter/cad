//! PROBE (never merged): documents with a tangent arc, evaluated once over
//! their box and driven at a few leaves, under the spelling `RV_MODE` names
//! (`profile::rv_mode`: 0 the change's, 1 main's, 7 `√(1 + t²)`).
//! `RV_DOCS`, `RV_HS` choose the documents and half-widths.
#![allow(dead_code, unused, clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

mod corpus;
mod fixture;
// The rows that read the tangent-arc link, and what they are built of.
mod decide_1_self_dot_interval;
mod decide_3_split_rows_interval;
mod m10_10_pins_interval;
mod m10_10_r1_probes_interval;
mod m10_10_r2_probes_interval;
mod m10_3_driver_interval;
mod m10_7_plate;
mod m10_7_r1_probes_interval;
mod m10_7_r2_probes_interval;
mod m10_8_arc_family_interval;
mod m10_8_harness;
mod m10_8_r1_probes_interval;
mod m10_8_r2_probes_interval;
mod m10_9_pins_interval;
mod m10_9_r2_probes_interval;
mod sym11_exact_channel_rows;
mod sym_9_retry_interval;
#[path = "a_tangent_arc_whose_radius_has_a_tolerance_builds_over_its_box.rs"]
mod a_tangent_arc_whose_radius_has_a_tolerance_builds_over_its_box;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    CancelToken, Dimension, Distribution, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget,
    UnitSym, VarDecl, VarName,
};
use fixture::{Recorder, len};
use geom_core::{Interval, Sym, Tol};

fn s() -> Formula {
    Formula::named(VarName::from_static("s"), Dimension::Length)
}
fn plus(base: f64) -> Formula {
    Formula::add(len(base), s()).unwrap()
}
fn less(base: f64) -> Formula {
    Formula::sub(len(base), s()).unwrap()
}
/// `base + k·s`, `k` a plain number.
fn times(base: f64, k: f64) -> Formula {
    let ks = Formula::mul(Formula::scalar(k).unwrap(), s()).unwrap();
    Formula::add(len(base), ks).unwrap()
}
fn pt(x: Formula, y: Formula) -> ProgramTarget<Formula> {
    ProgramTarget::Point([x, y])
}
fn end(target: ProgramTarget<Formula>) -> ProgramStep<Formula> {
    ProgramStep::ArcTo(ProgramArcData::End { target })
}

fn steps(kind: &str) -> Vec<ProgramStep<Formula>> {
    match kind {
        // The body's document.
        "square" => vec![
            ProgramStep::Start([len(0.0), len(0.0)]),
            ProgramStep::LineTo(pt(len(3.0), len(0.0))),
            ProgramStep::LineTo(pt(len(3.0), less(2.0))),
            ProgramStep::Tangent,
            end(pt(less(2.0), len(3.0))),
            ProgramStep::Tangent,
            ProgramStep::Line(less(2.0)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
        // Its mirror, drawn clockwise.
        "clockwise" => vec![
            ProgramStep::Start([len(0.0), len(0.0)]),
            ProgramStep::LineTo(pt(len(0.0), len(3.0))),
            ProgramStep::LineTo(pt(less(2.0), len(3.0))),
            ProgramStep::Tangent,
            end(pt(len(3.0), less(2.0))),
            ProgramStep::Tangent,
            ProgramStep::Line(less(2.0)),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
        // A half turn whose diameter moves: an obround.
        "obround" => vec![
            ProgramStep::Start([len(-3.0), Formula::neg(plus(1.0)).unwrap()]),
            ProgramStep::LineTo(pt(len(3.0), Formula::neg(plus(1.0)).unwrap())),
            ProgramStep::Tangent,
            end(pt(len(3.0), plus(1.0))),
            ProgramStep::Tangent,
            ProgramStep::Line(len(6.0)),
            ProgramStep::Tangent,
            end(ProgramTarget::StartArriving),
        ],
        // The end alone slides across the departure: the turn moves too.
        "turn" => vec![
            ProgramStep::Start([len(0.0), len(0.0)]),
            ProgramStep::LineTo(pt(len(3.0), len(0.0))),
            ProgramStep::LineTo(pt(len(3.0), len(2.0))),
            ProgramStep::Tangent,
            end(pt(less(2.0), len(3.0))),
            ProgramStep::LineTo(pt(len(0.0), len(3.0))),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
        // The departure off both axes, heading (3, 4)/5, a quarter turn of
        // radius `1 + s` to the left: its end moves along (−1, 7)/5.
        "slant" => vec![
            ProgramStep::Start([len(0.0), len(0.0)]),
            ProgramStep::LineTo(pt(len(3.0), len(4.0))),
            ProgramStep::Tangent,
            end(pt(times(2.8, -0.2), times(5.4, 1.4))),
            ProgramStep::LineTo(pt(len(-4.0), len(4.0))),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
        // The sibling: the corner bitten by an arc typed through a point.
        "via" => vec![
            ProgramStep::Start([len(0.0), len(0.0)]),
            ProgramStep::LineTo(pt(len(3.0), len(0.0))),
            ProgramStep::LineTo(pt(len(3.0), less(2.0))),
            ProgramStep::ArcTo(ProgramArcData::Via {
                q: [times(2.4, -0.6), times(2.2, -0.8)],
                target: pt(less(2.0), len(3.0)),
            }),
            ProgramStep::LineTo(pt(len(0.0), len(3.0))),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
        // Past a half turn: `along` negative, the second arm.
        "major" => vec![
            ProgramStep::Start([len(0.0), len(-0.5)]),
            ProgramStep::LineTo(pt(len(3.0), len(-0.5))),
            ProgramStep::Tangent,
            end(pt(less(2.0), plus(0.5))),
            ProgramStep::LineTo(pt(len(0.0), len(0.25))),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
        k => panic!("no document {k}"),
    }
}

fn doc(kind: &str, h: f64) -> (ProfileDoc, editor_core::RecipeNodeId) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -h, hi: h }),
        }),
    });
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Chain(steps(kind)).into()],
        ids: Vec::new(),
        on: None,
    }));
    let solid = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    });
    (r.doc, solid)
}

fn run(kind: &str, h: f64, leaves: usize) -> (usize, String) {
    let (doc, _) = doc(kind, h);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let out = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves: leaves,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    );
    match out {
        Ok(v) => {
            let t = v.serialize();
            let why: Vec<&str> = t.lines().filter(|l| l.contains("refused")).take(1).collect();
            (
                if v.receipt().refused == 0 { v.receipt().certified } else { 0 },
                format!(
                    "certified {} refused {} {}",
                    v.receipt().certified,
                    v.receipt().refused,
                    why.join(" ").chars().take(330).collect::<String>()
                ),
            )
        }
        Err(e) => (0, format!("ERR {e:?}").chars().take(300).collect()),
    }
}

fn list(k: &str, d: &str) -> Vec<String> {
    std::env::var(k).unwrap_or(d.into()).split(',').map(str::to_owned).collect()
}

#[test]
#[ignore = "probe"]
fn rv_table() {
    let mode = profile::rv_mode::get();
    for kind in list("RV_DOCS", "square,clockwise,obround,turn,slant,major") {
        for h in list("RV_HS", "1e-6,5e-6,1e-5,1e-3") {
            let h: f64 = h.parse().unwrap();
            let (d, solid) = doc(&kind, h);
            let analyzed = analyzed_box(&d, &AnalysisPolicy::default());
            let options = EvalOptions {
                param_box: Some(Arc::new(ParamBox::of(&analyzed))),
                ..EvalOptions::default()
            };
            let t = Instant::now();
            let open = fixture::in_session(|| {
                let over: Evaluation<Sym<Interval>> = editor_core::test_support::evaluate(
                    &d,
                    None,
                    &CancelToken::new(),
                    &options,
                    Tol::witness(),
                );
                match over.node_error(solid) {
                    Some(e) => format!("error {:?}", e.kind).chars().take(200).collect(),
                    None => format!(
                        "builds, open {}",
                        over.stands()
                            .filter_map(|(_, s)| s.ok())
                            .map(|s| s.escalations().len())
                            .sum::<usize>()
                    ),
                }
            });
            let once = t.elapsed().as_secs_f64();
            let t = Instant::now();
            let (_, drove) = run(&kind, h, 3);
            println!(
                "mode {mode} eps {:e} {kind:10} h {h:e} once {once:.2}s [{open}] drive {:.1}s [{drove}]",
                Tol::witness().eps(),
                t.elapsed().as_secs_f64()
            );
        }
    }
}

/// R2's slotted link at multiples of ε: its ceiling, bisected.
#[test]
#[ignore = "probe"]
fn rv_link_ceiling() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for (name, dials) in [
        ("rules alone", m10_8_harness::dials(geom_core::SymRules::shipped())),
        ("as driven", editor_core::drive::SymbolicDials::default()),
    ] {
        let (lo, hi, each) = m10_8_harness::ceiling_with(
            &|s| m10_9_r2_probes_interval::link(s, tol).0,
            dials,
            tol,
            1e2 * eps,
            1e6 * eps,
            10,
        );
        println!(
            "mode {} eps {eps:e} link, {name}: certifies {:.4e} eps refuses {:.4e} eps, {each:.2}s each",
            profile::rv_mode::get(),
            lo / eps,
            hi / eps
        );
    }
}

/// The widest half-width that certifies in one leaf, by bisection of its log.
#[test]
#[ignore = "probe"]
fn rv_ceilings() {
    let mode = profile::rv_mode::get();
    for kind in list("RV_DOCS", "square,clockwise,obround,turn,slant,major") {
        let (mut lo, mut hi) = (1e-8f64, 3e-2f64);
        if run(&kind, lo, 1).0 != 1 {
            println!("mode {mode} {kind}: refuses at {lo:e}: {}", run(&kind, lo, 1).1);
            continue;
        }
        for _ in 0..10 {
            let mid = (0.5 * (lo.ln() + hi.ln())).exp();
            if run(&kind, mid, 1).0 == 1 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        println!("mode {mode} eps {:e} {kind:10} certifies {lo:.3e} refuses {hi:.3e}: {}", Tol::witness().eps(), run(&kind, hi, 1).1);
    }
}
