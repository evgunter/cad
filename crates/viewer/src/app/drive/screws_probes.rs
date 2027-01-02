//! Throwaway review probes of a screw made from the viewer.
//!
//! Module kind: **driver** — review probes.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    unused
)]

use super::*;
use crate::axispick::{ProfileLine, Turn, candidates};
use crate::session::ScrewAbout;
use pncad::document::{Dimension, FreeVar, LoopEntry, Pose2Def, SketchAxis, StepArg};
use pncad::geom_core::Vec2;
use pncad::profile::{ArcData, ArcSide};

const MMU: f64 = 1e-3;

fn poly(pts: &[[f64; 2]]) -> Vec<Step<f64>> {
    let mut out = vec![start(pts[0][0] * MMU, pts[0][1] * MMU)];
    out.extend(pts[1..].iter().map(|p| to(p[0] * MMU, p[1] * MMU)));
    out.push(Step::LineTo(Target::Start));
    out
}
fn open(pts: &[[f64; 2]]) -> Vec<Step<f64>> {
    let mut out = poly(pts);
    out.pop();
    out
}
fn circle(x: f64, y: f64, r: f64) -> Vec<Step<f64>> {
    vec![Step::Circle {
        centre: Point2::new(x * MMU, y * MMU),
        radius: r * MMU,
    }]
}
fn ellipse(x: f64, y: f64, a: f64, b: f64) -> Vec<Step<f64>> {
    vec![Step::Ellipse {
        centre: Point2::new(x * MMU, y * MMU),
        along: Vec2::new(1.0, 0.0),
        a: a * MMU,
        b: b * MMU,
    }]
}
fn rect(x: f64, y: f64, w: f64, h: f64) -> Vec<Step<f64>> {
    poly(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]])
}
fn fresh(
    loops: Option<Vec<Vec<Step<f64>>>>,
    path: Option<Vec<Step<f64>>>,
) -> (DocSession, RecipeNodeId) {
    let prefs = std::env::temp_dir().join(format!(
        "sp-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let doc = Driver::start(prefs, Tol::witness())
        .expect("starts")
        .session()
        .doc()
        .clone();
    let mut s = session(doc);
    let op = match (loops, path) {
        (Some(l), _) => SessionOp::AddProfile {
            loops: l.iter().map(|l| LoopEntry::from(loop_of(l))).collect(),
        },
        (_, Some(p)) => SessionOp::AddPath { chain: loop_of(&p) },
        _ => unreachable!(),
    };
    let out = s.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    s.pump();
    (s, out.made.expect("made"))
}
fn verdict(s: &DocSession, node: RecipeNodeId) -> String {
    let run = s.evaluation().expect("run");
    match (run.value(node), run.node_error(node)) {
        (Some(_), _) => "BUILDS".into(),
        (None, e) => format!(
            "FAILS: {}",
            e.map(|e| e.kind.to_string()).unwrap_or_default()
        ),
    }
}
/// Every line on offer, clicked as the viewer does, and twisted.
fn sweep_all(name: &str, mk: &dyn Fn() -> (DocSession, RecipeNodeId)) {
    let (s, sec) = mk();
    let Some(v) = s.evaluation().and_then(|r| r.value(sec)) else {
        println!("{name}: section itself: {}", verdict(&s, sec));
        return;
    };
    let lines = candidates(v, Turn::Climbs, Tol::witness()).expect("lines");
    for line in lines {
        let ProfileLine::Axis(axis) = line.line else {
            continue;
        };
        if let Some(why) = &line.refused {
            println!(
                "{name} / {axis:?}: refused before: {}",
                line.said(s.doc(), sec)
            );
            continue;
        }
        let (mut s, sec) = mk();
        let v = s.evaluation().unwrap().value(sec).unwrap().clone();
        let st = crate::climb::start((s.doc(), sec), &v, axis, pncad::quantity::MM).unwrap();
        let Some(st) = st else {
            println!("{name} / {axis:?}: NO START");
            continue;
        };
        let said = st.said(s.doc());
        let t = std::time::Instant::now();
        let out = s.perform(SessionOp::AddScrew {
            section: sec,
            about: ScrewAbout::Line(line.line.def()),
            climb: st.climb,
            extent: st.extent,
        });
        s.pump();
        println!(
            "{name} / {axis:?}: [{said}] {} ({:?})",
            verdict(&s, out.made.unwrap()),
            t.elapsed()
        );
    }
    let (mut s, sec) = mk();
    let v = s.evaluation().unwrap().value(sec).unwrap().clone();
    if let Some(st) = crate::climb::twist(&v, pncad::quantity::MM).unwrap() {
        let [lo, hi] = crate::sketch::section_extent(&v).unwrap();
        let mid = [0, 1]
            .map(|k| crate::climb::number(0.5 * (lo[k] + hi[k]), pncad::quantity::MM).unwrap());
        let said = st.said(s.doc());
        let out = s.perform(SessionOp::AddScrew {
            section: sec,
            about: ScrewAbout::Across(mid),
            climb: st.climb,
            extent: st.extent,
        });
        s.pump();
        println!(
            "{name} / twist: [{said}] {}",
            verdict(&s, out.made.unwrap())
        );
    }
}

#[test]
fn probe_sections() {
    let prof = |name: &str, loops: Vec<Vec<Step<f64>>>| {
        sweep_all(name, &|| fresh(Some(loops.clone()), None))
    };
    prof("low 10x0.1 at 5", vec![rect(5.0, 1.0, 10.0, 0.1)]);
    prof("tall 0.5x20 at 5", vec![rect(5.0, 1.0, 0.5, 20.0)]);
    prof("tall 0.5x20 at 0.1", vec![rect(0.1, 1.0, 0.5, 20.0)]);
    prof("tiny 0.01 at 0.02", vec![rect(0.02, 0.02, 0.01, 0.01)]);
    prof("tiny 0.001 at 5", vec![rect(5.0, 5.0, 0.001, 0.001)]);
    prof(
        "leaning",
        vec![poly(&[[5.0, 1.0], [5.5, 1.0], [15.5, 11.0], [15.0, 11.0]])],
    );
    prof(
        "hole",
        vec![rect(5.0, 1.0, 4.0, 4.0), circle(7.0, 3.0, 1.0)],
    );
    prof("near 0.001", vec![rect(0.001, 0.001, 1.0, 1.0)]);
    prof("near 1e-5", vec![rect(1e-5, 1e-5, 1.0, 1.0)]);
    prof("far 1 m", vec![rect(1000.0, 1000.0, 1.0, 1.0)]);
    prof("far 10 m", vec![rect(10000.0, 10000.0, 1.0, 1.0)]);
    prof("left", vec![rect(-5.0, -5.0, 1.0, 1.0)]);
    prof("circle", vec![circle(5.0, 5.0, 1.0)]);
    prof("big circle near", vec![circle(10.01, 10.01, 10.0)]);
    prof(
        "two regions",
        vec![rect(5.0, 5.0, 1.0, 1.0), rect(8.0, 5.0, 1.0, 1.0)],
    );
    prof("ellipse", vec![ellipse(5.0, 5.0, 1.0, 0.5)]);
    prof("strip 100x0.1", vec![rect(5.0, 5.0, 100.0, 0.1)]);
    prof("big 300x300", vec![rect(300.0, 300.0, 300.0, 300.0)]);
}

#[test]
fn probe_outlines() {
    let path = |name: &str, pts: &[[f64; 2]]| {
        let p = open(pts);
        sweep_all(name, &|| fresh(None, Some(p.clone())));
    };
    let m6 = [
        [3.0, 0.0],
        [3.0, 0.125],
        [2.459, 0.4375],
        [2.459, 0.6875],
        [3.0, 1.0],
    ];
    path("m6", &m6);
    path("m6 downwards", &m6.map(|[x, y]| [x, -y]));
    path(
        "m6 reversed",
        &[
            [3.0, 1.0],
            [2.459, 0.6875],
            [2.459, 0.4375],
            [3.0, 0.125],
            [3.0, 0.0],
        ],
    );
    path("m6 left", &m6.map(|[x, y]| [-x, y]));
    path("m6 along x", &m6.map(|[x, y]| [y, x]));
    path("m6 centred", &m6.map(|[x, y]| [x, y - 0.5]));
    path(
        "m6 leans 1e-10 m",
        &[
            [3.0, 0.0],
            [3.0, 0.125],
            [2.459, 0.4375],
            [2.459, 0.6875],
            [3.0 + 1e-7, 1.0],
        ],
    );
    path(
        "m6 leans 1e-9 m",
        &[
            [3.0, 0.0],
            [3.0, 0.125],
            [2.459, 0.4375],
            [2.459, 0.6875],
            [3.0 + 1e-6, 1.0],
        ],
    );
    path(
        "overhang: one crest over the next",
        &[[3.0, 0.0], [4.0, 1.5], [4.0, 2.0], [2.5, 0.5], [3.0, 1.0]],
    );
    path(
        "dovetail",
        &[[3.0, 0.0], [4.0, -0.4], [4.0, 1.0], [3.0, 0.6], [3.0, 1.0]],
    );
    path(
        "crosses itself",
        &[[3.0, 0.0], [4.0, 0.8], [4.0, 0.2], [3.0, 1.0]],
    );
    path("straight", &[[3.0, 0.0], [3.0, 1.0]]);
    path("thirds", &[[3.0, 0.0], [2.0, 0.1], [3.0, 1.0 / 3.0]]);
    path("fine 0.01", &[[3.0, 0.0], [2.995, 0.005], [3.0, 0.01]]);
    path("coarse 200", &[[30.0, 0.0], [20.0, 100.0], [30.0, 200.0]]);
}

/// The climb as written for outlines driven by a variable, then the variable changed.
#[test]
fn probe_written_climb() {
    let name = VarName::from_static;
    // start y, last y
    for (from, last) in [
        ("0 mm", "p"),
        ("0 mm", "4 * p"),
        ("0 * p", "p"),
        ("-0.5 * p", "0.5 * p"),
        ("2 mm", "2 mm + p"),
        ("p", "2 * p"),
        ("0 mm", "-p"),
        ("p", "0 mm"),
        ("0 mm", "p - 0 mm"),
    ] {
        let (mut s, sec) = fresh(None, Some(open(&[[3.0, 0.0], [2.5, 0.4], [3.0, 1.0]])));
        let out = s.perform(SessionOp::DeclareVar {
            name: name("p"),
            value: FreeVar::continuous(Dimension::Length, 1e-3),
        });
        assert!(out.refusal.is_none());
        let base = match from {
            "-0.5 * p" => "-0.1 * p",
            "2 mm" => "2 mm + 0.4 * p",
            "p" if last == "2 * p" => "1.4 * p",
            "0 mm" if last == "-p" => "-0.4*p",
            _ => "0.4 * p",
        };
        for (step, text) in [(0u32, from), (1, base), (2, last)] {
            let arg = if step == 0 {
                StepArg::PointY
            } else {
                StepArg::TargetY
            };
            let out = s.perform(SessionOp::SetSlotExpression {
                node: sec,
                slot: SlotId::Profile {
                    loop_: 0,
                    step,
                    arg,
                },
                text: text.into(),
            });
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
        }
        s.pump();
        let v = s.evaluation().unwrap().value(sec).unwrap().clone();
        let c = candidates(&v, Turn::Climbs, Tol::witness()).unwrap();
        let y = &c[c.len() - 1];
        let st = crate::climb::start((s.doc(), sec), &v, SketchAxis::Y, pncad::quantity::MM)
            .unwrap()
            .unwrap();
        let said = st.said(s.doc());
        let climb = s.doc().unparse(&st.climb);
        let out = s.perform(SessionOp::AddScrew {
            section: sec,
            about: ScrewAbout::Line(y.line.def()),
            climb: st.climb,
            extent: st.extent,
        });
        s.pump();
        let node = out.made.unwrap();
        let before = verdict(&s, node);
        let var = s.doc().var_named("p").unwrap();
        let out = s.perform(SessionOp::SetVariable {
            var: var.into(),
            value: crate::props::SlotValue::Continuous(1.25e-3),
        });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        s.pump();
        println!(
            "start {from:9} last {last:9}: refused {:?}; hover [{said}]; climb `{climb}`; {before}; p=1.25: {}",
            y.refused,
            verdict(&s, node)
        );
    }
}

fn screens(driver: &Driver, needle: &str) -> Vec<String> {
    driver
        .screen()
        .iter()
        .filter(|r| r.visible().is_some() && r.text.contains(needle))
        .map(|r| r.text.clone())
        .collect()
}
fn probe_window(name: &str, op: SessionOp, button: &str) {
    let mut d = started_on(Vec::new(), vec![op]);
    click(&mut d, "Screw…");
    println!("{name}: prompt {:?}", screens(&d, "Screw: "));
    match d.find(button, 0) {
        Err(e) => println!("{name}: no button {button}"),
        Ok(at) => {
            d.rest_at(at);
            println!(
                "{name}: disabled {} hover {:?}",
                d.disabled_at(at),
                screens(&d, "about a line")
            );
            if d.disabled_at(at) {
                return;
            }
            click(&mut d, button);
            println!(
                "{name}: {button} -> {:?}; keyboard {:?}",
                refused(&d),
                d.focused()
            );
            d.app.perform_batch(vec![SessionOp::Undo]);
            d.settle().unwrap();
            println!(
                "{name}: after one undo {} nodes",
                d.session().doc().ids().len()
            );
        }
    }
}
fn prof_op(loops: Vec<Vec<Step<f64>>>) -> SessionOp {
    SessionOp::AddProfile {
        loops: loops.iter().map(|l| LoopEntry::from(loop_of(l))).collect(),
    }
}
fn path_op(pts: &[[f64; 2]]) -> SessionOp {
    SessionOp::AddPath {
        chain: loop_of(&open(pts)),
    }
}

#[test]
fn probe_buttons() {
    let two = vec![rect(5.0, 5.0, 1.0, 1.0), rect(8.0, 5.0, 1.0, 1.0)];
    let ell = vec![ellipse(5.0, 5.0, 1.0, 0.5)];
    for b in ["New axis line", "Twist in place"] {
        probe_window("two regions", prof_op(two.clone()), b);
        probe_window("ellipse", prof_op(ell.clone()), b);
        probe_window("circle", prof_op(vec![circle(0.0, 0.0, 1.0)]), b);
    }
    probe_window(
        "leaning outline",
        path_op(&[[3.0, 0.0], [2.5, 0.5], [2.9, 1.0]]),
        "New axis line",
    );
    probe_window(
        "good outline",
        path_op(&[[3.0, 0.0], [2.5, 0.5], [3.0, 1.0]]),
        "New axis line",
    );
    probe_window(
        "good outline along x",
        path_op(&[[0.0, 3.0], [0.5, 2.5], [1.0, 3.0]]),
        "New axis line",
    );
    probe_window(
        "straight outline",
        path_op(&[[3.0, 0.0], [3.0, 1.0]]),
        "New axis line",
    );
    probe_window(
        "dovetail",
        path_op(&[[3.0, 0.0], [4.0, -0.4], [4.0, 1.0], [3.0, 0.6], [3.0, 1.0]]),
        "New axis line",
    );
}

#[test]
fn probe_overhang_hover() {
    let mut d = started_on(
        Vec::new(),
        vec![path_op(&[
            [3.0, 0.0],
            [4.0, -0.4],
            [4.0, 1.0],
            [3.0, 0.6],
            [3.0, 1.0],
        ])],
    );
    click(&mut d, "Screw…");
    println!("prompt {:?}", screens(&d, "Screw: "));
    println!("hover {}", hovering(&mut d, 0.0, 0.9e-3));
    press(&mut d, 0.0, 0.9e-3);
    println!("result {:?}", refused(&d));
}

/// The camera across open, cancel and Escape, and a far wire.
#[test]
fn probe_camera() {
    for x in [4.5e-3, 1.0, 50.0] {
        for out in ["cancel", "escape"] {
            let mut d = wire(x);
            let was = (d.camera().distance(), d.camera().target());
            click(&mut d, "Screw…");
            let open = d.camera().distance();
            let y = d.at_point(Point3::new(0.0, 0.5e-3, 0.0));
            if out == "cancel" {
                click(&mut d, "Cancel");
            } else {
                d.key(egui::Key::Escape, egui::Modifiers::NONE).unwrap();
                d.settle().unwrap();
            }
            println!(
                "x {x} {out}: {} -> {open} -> {} axis on screen {:?} tool open {}",
                was.0,
                d.camera().distance(),
                y.is_ok(),
                d.app.tools.axis().is_some()
            );
        }
    }
}

/// The axis drawn beside a screw whose axis is slid along itself, and beside a bar on a raised frame.
#[test]
fn probe_drawn_axis() {
    let mut d = wire(4.5e-3);
    click(&mut d, "Screw…");
    press(&mut d, 0.0, 0.9e-3);
    for slide in ["0 mm", "10 mm", "30 mm", "-30 mm"] {
        let node = screw(&d);
        d.app.perform_batch(vec![SessionOp::SetSlotExpression {
            node,
            slot: SlotId::AxisLine(LineMove::SlideY),
            text: slide.into(),
        }]);
        d.settle().unwrap();
        let (doc, run) = d.session().landed_pair().unwrap();
        let axes = crate::sketch::turned_axes(
            doc,
            run,
            node,
            &d.session().display_view(),
            1e-5,
            Tol::witness(),
        );
        let [lo, hi] = extent(&d);
        println!(
            "slide y {slide}: body y {:.1}..{:.1} mm; axis y {:.1}..{:.1} mm",
            lo[1] * 1e3,
            hi[1] * 1e3,
            axes[0].ends[0].y * 1e3,
            axes[0].ends[1].y * 1e3
        );
    }
}

/// Re-pick of a tall wire onto its other axis.
#[test]
fn probe_repick() {
    let mut d = started_on(Vec::new(), vec![prof_op(vec![rect(5.0, 5.0, 8.0, 1.0)])]);
    click(&mut d, "Screw…");
    press(&mut d, 0.0, 5.5e-3);
    println!(
        "made {:?} climb {}",
        refused(&d),
        written(&d, SlotId::Climb)
    );
    click(&mut d, "Re-pick…");
    println!(
        "prompt {:?} hover {}",
        screens(&d, "Screw: "),
        hovering(&mut d, 9.0e-3, 0.0)
    );
    press(&mut d, 9.0e-3, 0.0);
    println!(
        "re-picked {:?} climb {}",
        refused(&d),
        written(&d, SlotId::Climb)
    );
    d.app.perform_batch(vec![SessionOp::Undo]);
    d.settle().unwrap();
    println!(
        "undone {:?} {:?}",
        refused(&d),
        crate::axispick::axis_said(d.session().doc(), screw(&d))
    );
}

/// A rod whose outline reads a variable from below zero, in the window: is anything said?
#[test]
fn probe_number_said() {
    let mut d = started_on(
        Vec::new(),
        vec![path_op(&[[3.0, -0.5], [2.5, 0.0], [3.0, 0.5]])],
    );
    let Selection::Node(path) = *d.session().selection() else {
        panic!()
    };
    d.app.perform_batch(vec![SessionOp::DeclareVar {
        name: VarName::from_static("p"),
        value: FreeVar::continuous(Dimension::Length, 1e-3),
    }]);
    for (step, arg, t) in [
        (0, StepArg::PointY, "-0.5 * p"),
        (2, StepArg::TargetY, "0.5 * p"),
    ] {
        d.app.perform_batch(vec![SessionOp::SetSlotExpression {
            node: path,
            slot: SlotId::Profile {
                loop_: 0,
                step,
                arg,
            },
            text: t.into(),
        }]);
    }
    d.settle().unwrap();
    d.select(path).unwrap();
    d.settle().unwrap();
    click(&mut d, "Screw…");
    println!("hover {}", hovering(&mut d, 0.0, 0.4e-3));
    press(&mut d, 0.0, 0.4e-3);
    println!("climb {}\n{}", written(&d, SlotId::Climb), d.dump());
}

/// Random sections, each made about each axis on offer as the click makes it.
#[test]
fn probe_fuzz() {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut unit = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let kinds = [
        "rect",
        "circle",
        "tube",
        "square tube",
        "slot",
        "triangle",
        "rect with two holes",
    ];
    let mut counts = std::collections::BTreeMap::<String, [usize; 2]>::new();
    let mut whys = std::collections::BTreeMap::<String, usize>::new();
    let n: usize = std::env::var("N")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(20);
    for k in 0..n * kinds.len() {
        let kind = kinds[k % kinds.len()];
        let round = |x: f64| {
            let p = 10f64.powf(x.abs().log10().floor() - 1.0);
            (x / p).round() * p
        };
        let size = round(10f64.powf(unit() * 2.0 - 0.5));
        let (w, h) = (size, round(size * 10f64.powf(unit() * 1.4 - 0.7)));
        let (x, y) = (
            round(size * 10f64.powf(unit() * 2.0 - 1.0)),
            round(size * 10f64.powf(unit() * 2.0 - 1.0)),
        );
        let loops = match kind {
            "rect" => vec![rect(x, y, w, h)],
            "circle" => vec![circle(x + w, y + w, w)],
            "tube" => vec![
                circle(x + w, y + w, w),
                circle(x + w, y + w, round(w * (0.3 + 0.5 * unit()))),
            ],
            "square tube" => vec![
                rect(x, y, w, h),
                rect(x + 0.2 * w, y + 0.2 * h, 0.6 * w, 0.6 * h),
            ],
            "slot" => {
                let r = 0.25 * h;
                vec![vec![
                    start((x + r) * MMU, y * MMU),
                    to((x + r + w) * MMU, y * MMU),
                    Step::ArcTo(ArcData::Via {
                        q: Point2::new((x + 2.0 * r + w) * MMU, (y + r) * MMU),
                        target: Target::Point(Point2::new((x + r + w) * MMU, (y + 2.0 * r) * MMU)),
                    }),
                    to((x + r) * MMU, (y + 2.0 * r) * MMU),
                    Step::ArcTo(ArcData::Via {
                        q: Point2::new(x * MMU, (y + r) * MMU),
                        target: Target::Start,
                    }),
                ]]
            }
            "triangle" => vec![poly(&[[x, y], [x + w, y + 0.2 * h], [x + 0.3 * w, y + h]])],
            _ => vec![
                rect(x, y, w, h),
                circle(x + 0.3 * w, y + 0.5 * h, 0.1 * w.min(h)),
                circle(x + 0.7 * w, y + 0.5 * h, 0.1 * w.min(h)),
            ],
        };
        let (s, sec) = fresh(Some(loops.clone()), None);
        let Some(v) = s.evaluation().and_then(|r| r.value(sec)).cloned() else {
            *counts.entry(format!("{kind} no section")).or_default() = [1, 0];
            continue;
        };
        for line in candidates(&v, Turn::Climbs, Tol::witness()).unwrap() {
            let ProfileLine::Axis(axis) = line.line else {
                continue;
            };
            if line.refused.is_some() {
                continue;
            }
            let (mut s, sec) = fresh(Some(loops.clone()), None);
            let st = crate::climb::start((s.doc(), sec), &v, axis, pncad::quantity::MM)
                .unwrap()
                .unwrap();
            let said = st.said(s.doc());
            let out = s.perform(SessionOp::AddScrew {
                section: sec,
                about: ScrewAbout::Line(line.line.def()),
                climb: st.climb,
                extent: st.extent,
            });
            s.pump();
            let why = verdict(&s, out.made.unwrap());
            let ok = why == "BUILDS";
            counts.entry(kind.to_owned()).or_default()[usize::from(!ok)] += 1;
            if !ok {
                println!(
                    "{kind} x {x} y {y} w {w} h {h} about {axis:?} [{said}]: {}",
                    why.chars().take(230).collect::<String>()
                );
            }
        }
    }
    for (k, [ok, bad]) in counts {
        println!("TOTAL {k}: {ok} build, {bad} fail");
    }
}

/// An outline of plain numbers made a rod, and then its last point typed over.
#[test]
fn probe_numbers_then_edited() {
    let mut d = started_on(Vec::new(), vec![m6([3e-3, 1e-3])]);
    let Selection::Node(path) = *d.session().selection() else {
        panic!()
    };
    click(&mut d, "Screw…");
    println!("numbers: hover {}", hovering(&mut d, 0.0, 0.9e-3));
    press(&mut d, 0.0, 0.9e-3);
    d.app.perform_batch(vec![SessionOp::SetSlotExpression {
        node: path,
        slot: SlotId::Profile {
            loop_: 0,
            step: 4,
            arg: StepArg::TargetY,
        },
        text: "1.25 mm".into(),
    }]);
    d.settle().unwrap();
    let node = d
        .session()
        .doc()
        .ids()
        .into_iter()
        .find(|&id| matches!(d.session().doc().node(id), Some(Node::Sweep { .. })))
        .unwrap();
    println!("numbers: edited to 1.25: {}", verdict(d.session(), node));
}

/// A hollow wire, clicked through the window.
#[test]
fn probe_hollow_click() {
    let mut d = started_on(
        Vec::new(),
        vec![prof_op(vec![
            rect(5.0, 1.0, 4.0, 4.0),
            circle(7.0, 3.0, 1.0),
        ])],
    );
    click(&mut d, "Screw…");
    println!("hollow: hover {}", hovering(&mut d, 7.0e-3, 0.0));
    press(&mut d, 7.0e-3, 0.0);
    println!("hollow: {:?}", refused(&d));
    for t in ["6 mm", "8 mm", "12 mm"] {
        let node = screw(&d);
        d.app.perform_batch(vec![SessionOp::SetSlotExpression {
            node,
            slot: SlotId::Climb,
            text: t.into(),
        }]);
        d.settle().unwrap();
        println!(
            "hollow: climb {t}: {:?}",
            refused(&d).map(|w| w.chars().take(120).collect::<String>())
        );
    }
}

/// The climb as a difference whose ends pass each other.
#[test]
fn probe_hand_turns_over() {
    let name = VarName::from_static;
    let (mut s, sec) = fresh(None, Some(open(&[[3.0, 0.5], [2.5, 0.9], [3.0, 1.0]])));
    s.perform(SessionOp::DeclareVar {
        name: name("p"),
        value: FreeVar::continuous(Dimension::Length, 1e-3),
    });
    s.perform(SessionOp::SetSlotExpression {
        node: sec,
        slot: SlotId::Profile {
            loop_: 0,
            step: 2,
            arg: StepArg::TargetY,
        },
        text: "p".into(),
    });
    s.pump();
    let v = s.evaluation().unwrap().value(sec).unwrap().clone();
    let st = crate::climb::start((s.doc(), sec), &v, SketchAxis::Y, pncad::quantity::MM)
        .unwrap()
        .unwrap();
    println!(
        "over: climb {} hover {}",
        s.doc().unparse(&st.climb),
        st.said(s.doc())
    );
    let out = s.perform(SessionOp::AddScrew {
        section: sec,
        about: ScrewAbout::Line(ProfileLine::Axis(SketchAxis::Y).def()),
        climb: st.climb,
        extent: st.extent,
    });
    s.pump();
    let node = out.made.unwrap();
    println!("over: {}", verdict(&s, node));
    let var = s.doc().var_named("p").unwrap();
    s.perform(SessionOp::SetVariable {
        var: var.into(),
        value: crate::props::SlotValue::Continuous(0.1e-3),
    });
    s.pump();
    println!(
        "over: p = 0.1 mm: {} climb value {:?}",
        verdict(&s, node),
        crate::sketch::slot_number(s.doc(), node, SlotId::Climb)
    );
}

/// A round wire that refuses at its start: does another climb, count of turns or axis help?
#[test]
fn probe_round_wire() {
    use pncad::document::ScrewExtent;
    let make = |c: [f64; 3], axis: SketchAxis, climb: f64, turns: f64| {
        let (mut s, sec) = fresh(Some(vec![circle(c[0], c[1], c[2])]), None);
        let mm = |x: f64| crate::climb::number(x * MMU, pncad::quantity::MM).unwrap();
        let out = s.perform(SessionOp::AddScrew {
            section: sec,
            about: ScrewAbout::Line(ProfileLine::Axis(axis).def()),
            climb: mm(climb),
            extent: ScrewExtent::Turns(Formula::literal(turns, Dimension::Scalar).unwrap()),
        });
        s.pump();
        if verdict(&s, out.made.unwrap()) == "BUILDS" {
            "ok"
        } else {
            "FAIL"
        }
    };
    for (c, climb) in [
        ([2.25, 2.8, 1.8], 6.0),
        ([10.0, 10.0, 1.0], 3.0),
        ([0.0, 10.0, 1.0], 3.0),
        ([0.0, 5.0, 1.0], 3.0),
        ([0.0, 20.0, 2.0], 6.0),
        ([10.0, 0.0, 1.0], 3.0),
        ([5.0, 0.0, 0.5], 2.0),
    ] {
        for axis in [SketchAxis::X, SketchAxis::Y] {
            if (axis == SketchAxis::X && c[1] < c[2]) || (axis == SketchAxis::Y && c[0] <= c[2]) {
                continue;
            }
            let climbs: Vec<_> = [1.0, 1.1, 1.3, 1.7, 2.0, 3.0]
                .map(|k| make(c, axis, climb * k, 3.0))
                .into();
            let turns: Vec<_> = [0.5, 1.0, 2.0, 5.0, 10.0]
                .map(|t| make(c, axis, climb, t))
                .into();
            println!(
                "circle {c:?} about {axis:?}, climb {climb} x[1,1.1,1.3,1.7,2,3]: {climbs:?}; turns [.5,1,2,5,10]: {turns:?}"
            );
        }
    }
}

/// The round wire in the window, from the click.
#[test]
fn probe_round_click() {
    let mut d = started_on(Vec::new(), vec![prof_op(vec![circle(2.25, 2.8, 1.8)])]);
    click(&mut d, "Screw…");
    println!("round: prompt {:?}", screens(&d, "Screw: "));
    println!("round: hover {}", hovering(&mut d, 2.0e-3, 0.0));
    press(&mut d, 2.0e-3, 0.0);
    println!("round: {:?}\n{}", refused(&d), d.dump());
}
