//! Review probes of PR 10006: a stand-in's caption, driven.
use super::*;
use crate::session::{BooleanSpec, PatternDirection, PatternRuleSpec};
use crate::test_support::{inserted, len, placed, rectangle};
use pncad::document::{Doc, ProfileProgram};

/// What one frame wrote over the picture.
#[derive(Clone, Debug, PartialEq)]
struct Seen {
    viewport: egui::Rect,
    /// Captions, by their words.
    captions: Vec<(String, egui::Rect)>,
    /// Boxes a caption is to stand clear of, named.
    boxes: Vec<(String, egui::Rect)>,
    leaders: Vec<[egui::Pos2; 2]>,
    /// Everything written outside the viewport.
    pane: Vec<String>,
    /// What the callouts, the overflow line and the leaders are.
    callouts: Vec<egui::Rect>,
}

const CAPTIONS: [&str; 2] = ["showing ", "in the space of "];

fn see(driven: &mut Driven, scale: f32, dt: f64, pointer: Option<egui::Pos2>) -> Seen {
    driven.time += dt;
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, driven.window)),
        time: Some(driven.time),
        events: pointer.map(egui::Event::PointerMoved).into_iter().collect(),
        ..Default::default()
    };
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .native_pixels_per_point = Some(scale);
    eframe::App::raw_input_hook(&mut driven.app, &driven.ctx, &mut input);
    let (app, frame) = (&mut driven.app, &mut driven.frame);
    let mut output = driven.ctx.run_ui(input, |ui| {
        eframe::App::logic(app, ui.ctx(), frame);
        eframe::App::ui(app, ui, frame);
    });
    output.textures_delta.clear();
    let viewport = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Callback(callback) => Some(callback.rect),
            _ => None,
        })
        .expect("the picture is drawn");
    let mut captions = Vec::new();
    let mut pane = Vec::new();
    for landed in crate::app::drive::landed_in(&output.shapes) {
        if landed.visible().is_none() {
            continue;
        }
        let caption = CAPTIONS.iter().any(|said| landed.text.starts_with(said));
        if viewport.contains(landed.allocated.center()) {
            if caption {
                captions.push((landed.text, landed.allocated));
            }
        } else {
            pane.push(landed.text);
        }
    }
    let ids: Vec<(String, egui::Id)> = driven
        .app
        .session
        .failed_rows()
        .iter()
        .map(|(node, _)| {
            (
                "callout".to_owned(),
                crate::pane::viewport::callout_area(*node),
            )
        })
        .chain([("line".to_owned(), crate::pane::viewport::overflow_area())])
        .collect();
    let mut boxes: Vec<(String, egui::Rect)> = driven.ctx.memory(|memory| {
        ids.iter()
            .filter(|(_, id)| {
                memory
                    .areas()
                    .is_visible(&egui::LayerId::new(egui::Order::Foreground, *id))
            })
            .filter_map(|(said, id)| Some((said.clone(), memory.area_rect(*id)?)))
            .collect()
    });
    let callouts: Vec<egui::Rect> = boxes.iter().map(|(_, at)| *at).collect();
    let foot = |w: f32, h: f32| {
        egui::Rect::from_min_size(
            egui::pos2(viewport.left(), viewport.bottom() - h),
            egui::vec2(w, h),
        )
    };
    boxes.push(("axes".to_owned(), foot(88.0, 88.0)));
    boxes.push(("scale".to_owned(), foot(viewport.width(), 46.0)));
    let mut shapes = Vec::new();
    for clipped in &output.shapes {
        each_shape(&clipped.shape, &mut shapes);
    }
    let dots: Vec<egui::Pos2> = shapes
        .iter()
        .filter_map(|shape| match shape {
            egui::Shape::Circle(circle) if circle.radius == 4.0 => Some(circle.center),
            _ => None,
        })
        .collect();
    let leaders = shapes
        .iter()
        .filter_map(|shape| match shape {
            egui::Shape::LineSegment { points, .. } if dots.contains(&points[0]) => Some(*points),
            _ => None,
        })
        .collect();
    Seen {
        viewport,
        captions,
        boxes,
        leaders,
        pane,
        callouts,
    }
}

/// Captions nearer than 6.9 points (8, less a half and a pixel's rounding) to what they are to stand clear of.
fn faults(seen: &Seen, at: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (i, (said, rect)) in seen.captions.iter().enumerate() {
        let wide = rect.expand(6.9);
        for (what, other) in seen
            .boxes
            .iter()
            .chain(seen.captions[..i].iter())
            .filter(|(_, other)| other.intersects(wide))
        {
            out.push(format!("{at}: {said:?} {rect:?} by {what} {other:?}"));
        }
        for [a, b] in &seen.leaders {
            if (0..=400).any(|k| wide.contains(*a + (*b - *a) * (k as f32 / 400.0))) {
                out.push(format!("{at}: {said:?} {rect:?} by a leader {a:?} {b:?}"));
            }
        }
        if !seen.viewport.contains_rect(*rect) {
            out.push(format!("{at}: {said:?} {rect:?} past {:?}", seen.viewport));
        }
    }
    out
}

fn on(window: egui::Vec2, doc: Doc<ProfileProgram>) -> Driven {
    let mut driven = Driven::in_window(
        Vec::new(),
        |app| {
            app.session = crate::session::DocSession::inline(doc, pncad::tolerance::witness());
            app.session.pump();
        },
        window,
    );
    driven.settle();
    fit(&mut driven);
    driven
}

fn fit(driven: &mut Driven) {
    driven.app.pending_fit = true;
    driven.quiet();
}

/// Blocks in the world, `[x, y, w, d, h]` each; answers their copies.
fn blocks(window: egui::Vec2, each: &[(&str, [f64; 5])]) -> (Driven, Vec<RecipeNodeId>) {
    mixed(window, each, |_| true)
}

/// [`blocks`], those `in_world` refuses each left in its own space.
fn mixed(
    window: egui::Vec2,
    each: &[(&str, [f64; 5])],
    in_world: impl Fn(usize) -> bool,
) -> (Driven, Vec<RecipeNodeId>) {
    let tol = pncad::tolerance::witness();
    let mut doc = Doc::empty_derived("review-10006", tol);
    let mut copies = Vec::new();
    for (i, (label, [x, y, w, d, h])) in each.iter().enumerate() {
        let (with, profile) = inserted(&doc, rectangle([*x, *y], *w, *d), tol);
        let (with, block) = inserted(
            &with,
            Node::Extrude {
                profile: profile.into(),
                distance: len(*h),
            },
            tol,
        );
        let (with, _) = crate::test_support::edited(
            &with,
            pncad::document::DocEdit::SetLabel {
                node: block,
                label: Some(pncad::document::Label::new(*label).expect("a label")),
            },
            tol,
        );
        let (with, drawn) = if in_world(i) {
            placed(&with, block, tol)
        } else {
            (with, block)
        };
        doc = with;
        copies.push(drawn);
    }
    (on(window, doc), copies)
}

fn fillet(driven: &mut Driven, target: RecipeNodeId, radius: f64) {
    let edge = {
        let eval = driven.app.session.evaluation().expect("landed");
        pncad::select::all_edges(eval, target)
            .into_iter()
            .find(|name| format!("{name:?}").contains("LateralEdge"))
            .expect("a vertical edge")
    };
    go(
        driven,
        SessionOp::AddFillet {
            target,
            radius: len(radius),
            selection: vec![edge],
        },
    );
}

fn go(driven: &mut Driven, op: SessionOp) {
    let out = driven.app.session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    driven.settle();
}

const NEAR: [(&str, [f64; 5]); 2] = [
    ("Block", [0.0, 0.0, 0.04, 0.03, 0.01]),
    ("Post", [0.02, 0.01, 0.04, 0.03, 0.02]),
];
const FAR: [(&str, [f64; 5]); 2] = [
    ("Block", [0.0, 0.0, 0.04, 0.03, 0.01]),
    ("Post", [0.06, 0.0, 0.04, 0.03, 0.01]),
];

/// The everyday failures, each by name.
fn everyday(window: egui::Vec2) -> Vec<(&'static str, Driven)> {
    let mut all = Vec::new();
    all.push(("fillet, one body", {
        let (mut d, c) = blocks(window, &NEAR[..1]);
        fillet(&mut d, c[0], 10.0);
        d
    }));
    all.push(("fillet, of two bodies apart", {
        let (mut d, c) = blocks(window, &FAR);
        fillet(&mut d, c[0], 10.0);
        d
    }));
    all.push(("fillet, of the block before its copy", {
        let (mut d, c) = blocks(window, &NEAR[..1]);
        let block = crate::world::original_of(d.app.session.committed_doc(), c[0]);
        fillet(&mut d, block, 10.0);
        d
    }));
    all.push(("shell, one body", {
        let (mut d, c) = blocks(window, &NEAR[..1]);
        go(
            &mut d,
            SessionOp::AddShell {
                target: c[0],
                thickness: len(1.0),
                open: Vec::new(),
            },
        );
        d
    }));
    all.push(("union of blocks touching along an edge", {
        let (mut d, c) = blocks(
            window,
            &[
                ("Block", [0.0, 0.0, 0.03, 0.02, 0.01]),
                ("Post", [0.03, 0.02, 0.03, 0.02, 0.01]),
            ],
        );
        go(
            &mut d,
            SessionOp::AddBoolean {
                spec: BooleanSpec::Union(vec![c[0].into(), c[1].into()]),
                relates: Vec::new(),
            },
        );
        d
    }));
    all.push(("union of a failed fillet and a post through it", {
        let (mut d, c) = blocks(window, &NEAR);
        go(
            &mut d,
            SessionOp::AddBoolean {
                spec: BooleanSpec::Union(vec![c[0].into(), c[1].into()]),
                relates: Vec::new(),
            },
        );
        fillet(&mut d, c[0], 10.0);
        d
    }));
    all.push(("pattern of a failed fillet", {
        let (mut d, c) = blocks(window, &NEAR[..1]);
        fillet(&mut d, c[0], 0.002);
        let blend = d.the_one(|n| matches!(n, Node::Fillet { .. }));
        go(
            &mut d,
            SessionOp::AddPattern {
                input: blend.into(),
                count: 3,
                rule: PatternRuleSpec::Linear {
                    direction: PatternDirection::Axis(pncad::document::TargetAxis::X),
                    spacing: len(0.05),
                },
            },
        );
        go(
            &mut d,
            SessionOp::SetSlot {
                node: blend,
                slot: SlotId::Radius,
                value: crate::props::SlotValue::Continuous(10.0),
            },
        );
        d
    }));
    all
}

fn moved(driven: &mut Driven, op: crate::camera::CameraOp) {
    driven.app.camera = crate::camera::apply(&driven.app.camera, &op).expect("a move");
}

/// Prints what the picture says of each everyday failure.
#[test]
fn table_of_everyday_failures() {
    for window in [egui::vec2(1600.0, 1000.0), egui::vec2(1000.0, 650.0)] {
        for (name, mut driven) in everyday(window) {
            driven.select(Selection::None);
            let index = driven.app.session.failed_rows().len();
            println!("## {name} in {window:?}: {index} failed");
            for (view, dolly) in [
                ("default", None),
                ("fit", None),
                ("zoom 0.6", Some(0.6)),
                ("zoom 0.4", Some(0.4)),
            ] {
                if view == "fit" {
                    fit(&mut driven);
                }
                if let Some(factor) = dolly {
                    moved(&mut driven, crate::camera::CameraOp::Dolly { factor });
                }
                see(&mut driven, 1.0, 1.0, None);
                let seen = see(&mut driven, 1.0, 1.0, None);
                let said: Vec<&String> = seen.captions.iter().map(|(said, _)| said).collect();
                let pane: Vec<&String> = seen
                    .pane
                    .iter()
                    .filter(|run| run.starts_with("showing ") || run.contains("failed"))
                    .collect();
                println!(
                    "  {view}: captions {said:?}; {} callouts; pane {pane:?}",
                    seen.callouts.len()
                );
            }
        }
    }
}

/// Several failures, some copies in spaces of their own.
fn crowd(dice: &mut Dice, window: egui::Vec2) -> Driven {
    let n = 1 + dice.below(4);
    let sizes: Vec<[f64; 5]> = (0..n)
        .map(|i| {
            let at = 0.045 * i as f64 * f64::from(dice.unit());
            [
                at,
                0.03 * f64::from(dice.unit()),
                0.02,
                0.03,
                0.004 + 0.03 * f64::from(dice.unit()),
            ]
        })
        .collect();
    let names: Vec<String> = (0..n).map(|i| format!("{} {i}", dice.name(i))).collect();
    let each: Vec<(&str, [f64; 5])> = names.iter().map(String::as_str).zip(sizes).collect();
    let world: Vec<bool> = each.iter().map(|_| dice.below(2) == 0).collect();
    let (mut driven, copies) = mixed(window, &each, |i| world[i]);
    for (i, &copy) in copies.iter().enumerate() {
        if i == 0 || dice.below(3) > 0 {
            fillet(&mut driven, copy, 10.0);
        }
        if world[i] && dice.below(4) == 0 {
            let block = crate::world::original_of(driven.app.session.committed_doc(), copy);
            fillet(&mut driven, block, 10.0);
        }
    }
    let failed = driven.app.session.failed_rows().len();
    let labels: Vec<String> = (0..failed).map(|i| dice.name(i)).collect();
    label_failures(&mut driven, &labels);
    driven.select(Selection::None);
    fit(&mut driven);
    driven
}

/// Every caption is clear of everything over a random camera, window,
/// scale, set of failures and set of spaces.
fn fuzz(seeds: std::ops::Range<u64>) {
    let mut out = Vec::new();
    let (mut frames, mut stands, mut spaces, mut both) = (0, 0, 0, 0);
    for seed in seeds {
        let mut dice = Dice(seed * 104_729 + 5);
        let mut driven = crowd(&mut dice, egui::vec2(1400.0, 900.0));
        let home = driven.app.camera;
        for round in 0..40 {
            driven.window = egui::vec2(420.0 + 1200.0 * dice.unit(), 260.0 + 800.0 * dice.unit());
            let scale = [1.0, 1.25, 1.5, 2.0][dice.below(4)];
            driven.app.camera = home;
            let mut r = |by: f64| by * (2.0 * f64::from(dice.unit()) - 1.0);
            let (yaw, pitch) = (r(3.1), r(0.9));
            let (right, up) = (r(0.05), r(0.05));
            let factor = 1.0 + 0.6 * r(1.0);
            use crate::camera::CameraOp;
            moved(&mut driven, CameraOp::Orbit { yaw, pitch });
            moved(&mut driven, CameraOp::Pan { right, up });
            moved(&mut driven, CameraOp::Dolly { factor });
            let at = format!("seed {seed} round {round} {:?} x{scale}", driven.window);
            let first = see(&mut driven, scale, 0.016, None);
            out.extend(faults(&first, &at));
            let second = see(&mut driven, scale, 0.016, None);
            if first.captions != second.captions || first.callouts != second.callouts {
                out.push(format!(
                    "{at}: first {:?}, then {:?}",
                    first.captions, second.captions
                ));
            }
            frames += 1;
            let st = first
                .captions
                .iter()
                .filter(|(s, _)| s.starts_with("showing"))
                .count();
            let sp = first.captions.len() - st;
            stands += st;
            spaces += sp;
            both += usize::from(st > 0 && sp > 0);
        }
    }
    println!(
        "{frames} frames, {stands} stand-in captions, {spaces} space captions, {both} with both"
    );
    assert!(stands > 0 && spaces > 0);
    println!(
        "{} faults\n{}",
        out.len(),
        out.iter().take(20).cloned().collect::<Vec<_>>().join("\n")
    );
    assert!(out.is_empty());
}

#[test]
fn fuzz_captions_keep_clear_a() {
    fuzz(0..8);
}

#[test]
fn fuzz_captions_keep_clear_b() {
    fuzz(8..16);
}

/// Moves slowly over crowded scenes, and counts how often a caption goes
/// and is back, or comes and is gone, within six frames.
#[test]
fn flicker_on_a_slow_move() {
    use crate::camera::CameraOp;
    let (mut drawn, mut turned, mut out) = (0, 0, Vec::new());
    for seed in 0..5u64 {
        let mut dice = Dice(seed * 7919 + 77);
        let mut driven = crowd(&mut dice, egui::vec2(1400.0, 900.0));
        let home = driven.app.camera;
        for (way, op) in [
            (
                "yaw",
                CameraOp::Orbit {
                    yaw: 0.008,
                    pitch: 0.0,
                },
            ),
            (
                "pitch",
                CameraOp::Orbit {
                    yaw: 0.0,
                    pitch: 0.003,
                },
            ),
            ("dolly", CameraOp::Dolly { factor: 0.996 }),
        ] {
            driven.app.camera = home;
            let mut frames: Vec<Vec<String>> = Vec::new();
            for _ in 0..250 {
                moved(&mut driven, op);
                let seen = see(&mut driven, 1.0, 0.016, None);
                frames.push(seen.captions.into_iter().map(|(said, _)| said).collect());
            }
            let all: std::collections::BTreeSet<String> =
                frames.iter().flatten().cloned().collect();
            for said in all {
                let on: Vec<bool> = frames.iter().map(|f| f.contains(&said)).collect();
                drawn += on.iter().filter(|on| **on).count();
                let turns: Vec<usize> = (1..on.len()).filter(|&i| on[i] != on[i - 1]).collect();
                turned += turns.len();
                if turns.windows(2).any(|two| two[1] - two[0] <= 6) {
                    out.push(format!("seed {seed} {way}: {said:?} turns at {turns:?}"));
                }
            }
        }
    }
    println!("{drawn} drawn, {turned} turns, blinks:\n{}", out.join("\n"));
}

/// The second of two failed readers of one stand-in, and the pane under
/// an open tool.
#[test]
fn the_pane_says_it_of_every_failed_reader() {
    let mut out = Vec::new();
    let (mut driven, copies) = blocks(egui::vec2(1400.0, 1000.0), &NEAR[..1]);
    let laterals: Vec<_> = {
        let eval = driven.app.session.evaluation().expect("landed");
        pncad::select::all_edges(eval, copies[0])
            .into_iter()
            .filter(|name| format!("{name:?}").contains("LateralEdge"))
            .take(2)
            .collect()
    };
    for (i, edge) in laterals.into_iter().enumerate() {
        go(
            &mut driven,
            SessionOp::AddFillet {
                target: copies[0],
                radius: len(10.0 + i as f64),
                selection: vec![edge],
            },
        );
    }
    let failed: Vec<_> = driven
        .app
        .session
        .failed_rows()
        .iter()
        .map(|(n, _)| *n)
        .collect();
    println!("{} failed", failed.len());
    label_failures(&mut driven, &["first".to_owned(), "second".to_owned()]);
    for &node in failed.iter().chain(&copies) {
        driven.select(Selection::Node(node));
        see(&mut driven, 1.0, 1.0, None);
        let seen = see(&mut driven, 1.0, 1.0, None);
        let said: Vec<_> = seen
            .pane
            .iter()
            .filter(|run| run.starts_with("showing "))
            .collect();
        let name = crate::tree::name_of(driven.app.session.doc(), node);
        println!(
            "selected {name}: pane {said:?}, picture {:?}",
            seen.captions
        );
        if said.is_empty() {
            out.push(format!("{name}: the pane says no stand-in"));
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// Under an open tool the pane shows the selected failure; does it say
/// the stand-in?
#[test]
fn the_pane_says_it_under_an_open_tool() {
    let (mut driven, copies) = blocks(egui::vec2(1400.0, 1000.0), &NEAR[..1]);
    fillet(&mut driven, copies[0], 10.0);
    let failed = driven.app.session.failed_rows()[0].0;
    driven.app.tools.open(crate::tools::ToolKind::Place);
    driven
        .app
        .perform_batch(vec![SessionOp::Follow(Selection::Node(failed))]);
    driven.settle();
    moved(&mut driven, crate::camera::CameraOp::Dolly { factor: 0.3 });
    see(&mut driven, 1.0, 1.0, None);
    let seen = see(&mut driven, 1.0, 1.0, None);
    println!("{seen:#?}");
    assert!(seen.captions.is_empty(), "the premise: no caption");
    assert!(
        seen.pane.iter().any(|run| run.starts_with("showing ")),
        "nothing on the screen says it"
    );
}

/// A body turned off has its stand-in said neither in the picture nor in
/// the pane, and the other keeps its own.
#[test]
fn a_hidden_stand_in_is_said_nowhere() {
    let (mut driven, copies) = blocks(egui::vec2(1400.0, 1000.0), &FAR);
    fillet(&mut driven, copies[0], 10.0);
    fillet(&mut driven, copies[1], 10.0);
    for (off, other) in [(0, 1), (1, 0)] {
        let toggle = |on| SessionOp::SetBodyOn {
            node: copies[off],
            on,
        };
        go(&mut driven, toggle(false));
        for (at, says) in [(off, 0), (other, 1)] {
            driven.select(Selection::Node(copies[at]));
            see(&mut driven, 1.0, 1.0, None);
            let seen = see(&mut driven, 1.0, 1.0, None);
            let pane = seen
                .pane
                .iter()
                .filter(|r| r.starts_with("showing "))
                .count();
            assert_eq!(
                (seen.captions.len(), pane),
                (1, says),
                "{off} off, {at} selected: {seen:?}"
            );
        }
        go(&mut driven, toggle(true));
    }
}

/// The value dragged so that the operation fails and recovers: each
/// frame's caption is clear of the same frame's callouts.
#[test]
fn a_drag_that_fails_and_recovers() {
    for settling in [0, 1] {
        dragged(settling);
    }
}

fn dragged(settling: usize) {
    let (mut driven, copies) = blocks(egui::vec2(1000.0, 700.0), &NEAR[..1]);
    fillet(&mut driven, copies[0], 0.002);
    let node = driven.the_one(|n| matches!(n, Node::Fillet { .. }));
    driven.select(Selection::None);
    let slot = SlotId::Radius;
    driven
        .app
        .perform_batch(vec![SessionOp::BeginGesture { node, slot }]);
    let mut out = Vec::new();
    let mut stood = Vec::new();
    for step in 0..60 {
        let value = 0.002 + 0.05 * f64::from(step % 20) / 20.0;
        driven
            .app
            .perform_batch(vec![SessionOp::PreviewGesture { node, slot, value }]);
        for _ in 0..settling {
            driven.frame(Vec::new());
        }
        if settling > 0 {
            driven.settled(index_answered, None);
        }
        let seen = see(&mut driven, 1.0, 0.016, None);
        out.extend(faults(&seen, &format!("step {step} at {value}")));
        stood.push((seen.captions.first().map(|c| c.1.min), seen.callouts.len()));
    }
    println!("settling {settling}: {stood:?}");
    let failing: Vec<_> = stood.iter().filter(|s| s.0.is_some() && s.1 == 0).collect();
    println!("captions with no callout: {}", failing.len());
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// One block failed in a space of its own beside one in the world: which
/// of its two captions the picture draws as the view closes in.
#[test]
fn both_captions_at_every_zoom() {
    for (name, each) in [("apart", &FAR), ("near", &NEAR)] {
        let (mut driven, c) = mixed(egui::vec2(1400.0, 900.0), each, |i| i == 1);
        fillet(&mut driven, c[0], 10.0);
        driven.select(Selection::None);
        fit(&mut driven);
        let mut last = Vec::new();
        for step in 0..120 {
            let seen = see(&mut driven, 1.0, 0.016, None);
            let said: Vec<String> = seen.captions.iter().map(|(said, _)| said.clone()).collect();
            if said != last {
                println!("{name} step {step}: {said:?}");
                last = said;
            }
            moved(
                &mut driven,
                crate::camera::CameraOp::Dolly { factor: 0.985 },
            );
        }
    }
}

/// Prints every callout over a set of scenes, windows and views, to read
/// beside main's.
#[test]
fn the_callouts_of_a_set_of_scenes() {
    let mut n = 0;
    for (fillets, docked) in [(1, 0), (2, 3), (4, 4), (3, 1)] {
        let mut driven = failing(WINDOW, fillets, docked);
        let home = driven.app.camera;
        let mut dice = Dice(fillets as u64 * 31 + docked as u64);
        for _ in 0..60 {
            driven.window = egui::vec2(420.0 + 1200.0 * dice.unit(), 260.0 + 800.0 * dice.unit());
            driven.app.camera = home;
            let (yaw, up) = (
                f64::from(dice.unit()) * 6.0,
                f64::from(dice.unit()) * 0.1 - 0.05,
            );
            moved(
                &mut driven,
                crate::camera::CameraOp::Orbit { yaw, pitch: 0.0 },
            );
            moved(&mut driven, crate::camera::CameraOp::Pan { right: 0.0, up });
            let seen = see(&mut driven, 1.0, 1.0, None);
            println!("CALLOUTS {:?} {:?}", seen.callouts, seen.leaders);
            n += seen.callouts.len();
        }
    }
    assert!(n > 200, "{n}");
}

/// With the failed body's profile in the editor, the captions keep clear
/// of its step numbers too.
#[test]
fn captions_keep_clear_of_step_numbers() {
    let (mut driven, c) = blocks(egui::vec2(1400.0, 900.0), &NEAR[..1]);
    fillet(&mut driven, c[0], 10.0);
    let profile = driven.the_one(|n| matches!(n, Node::Profile(_)));
    driven.select(Selection::Node(profile));
    fit(&mut driven);
    let home = driven.app.camera;
    let mut dice = Dice(9);
    let (mut out, mut captions, mut numbers) = (Vec::new(), 0, 0);
    for round in 0..150 {
        driven.app.camera = home;
        let (yaw, pitch) = (f64::from(dice.unit()) * 6.0, f64::from(dice.unit()) - 0.5);
        moved(&mut driven, crate::camera::CameraOp::Orbit { yaw, pitch });
        see(&mut driven, 1.0, 1.0, None);
        let mut seen = see(&mut driven, 1.0, 1.0, None);
        let landed = {
            let view = seen.viewport;
            let painted = driven.landed();
            painted
                .into_iter()
                .filter(|l| view.contains(l.allocated.center()))
                .filter(|l| {
                    !l.text.is_empty() && l.text.chars().all(|c| "0123456789, ".contains(c))
                })
                .map(|l| ("a step".to_owned(), l.allocated))
                .collect::<Vec<_>>()
        };
        numbers += landed.len();
        captions += seen.captions.len();
        seen.boxes.extend(landed);
        out.extend(faults(&seen, &format!("round {round}")));
    }
    println!("{captions} captions, {numbers} numbers");
    assert!(numbers > 0, "the premise: numbers");
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// The stand-in's sentence arrives and leaves over a resting pointer.
#[test]
fn the_panes_sentence_moves_nothing_under_the_pointer() {
    let (mut driven, c) = blocks(egui::vec2(1400.0, 900.0), &NEAR[..1]);
    fillet(&mut driven, c[0], 0.002);
    let node = driven.the_one(|n| matches!(n, Node::Fillet { .. }));
    for selected in [c[0], node] {
        driven.select(Selection::Node(selected));
        let painted = driven.quiet();
        let delete = painted
            .iter()
            .find(|(run, _)| run.starts_with("Delete"))
            .expect("the premise: a Delete")
            .clone();
        let at = delete.1.center();
        driven.hovered(at);
        for (radius, says) in [(10.0, true), (0.002, false), (10.0, true), (0.002, false)] {
            driven.app.perform_batch(vec![SessionOp::SetSlot {
                node,
                slot: SlotId::Radius,
                value: crate::props::SlotValue::Continuous(radius),
            }]);
            let mut last = Vec::new();
            for _ in 0..40 {
                last = driven.frame(vec![egui::Event::PointerMoved(at)]);
                let now = last.iter().find(|(run, _)| *run == delete.0);
                let now = now.map(|(_, rect)| rect.center());
                assert!(
                    now.is_some_and(|now| (now.y - at.y).abs() < 1.0),
                    "selected {selected:?} at {radius}: {at:?} then {now:?}"
                );
                if quiescent(&driven.app) {
                    break;
                }
            }
            let view = 920.0;
            println!(
                "{radius}: {:?}",
                last.iter()
                    .filter(|(r, _)| r.starts_with("showing "))
                    .collect::<Vec<_>>()
            );
            let _ = (view, says);
        }
    }
}

/// Everyday scenes: a stand-in the fitted view shows is said under it.
#[test]
fn a_fitted_view_says_every_failed_operations_stand_in() {
    let mut out = Vec::new();
    for (name, mut driven) in everyday(egui::vec2(1600.0, 1000.0)) {
        driven.select(Selection::None);
        fit(&mut driven);
        let failed = driven.app.session.failed_rows();
        let seen = see(&mut driven, 1.0, 1.0, None);
        for (node, _) in failed {
            let node = crate::tree::name_of(driven.app.session.doc(), node);
            let said = format!(" in place of {node}");
            if !seen
                .captions
                .iter()
                .any(|(words, _)| words.ends_with(&said))
            {
                out.push(format!("{name}: nothing{said}"));
            }
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// Whether a leader ever runs where a caption's place is: a fillet whose
/// site is at the body's foot, turned and panned through every height.
#[test]
fn captions_keep_clear_of_leaders() {
    let (mut out, mut near) = (Vec::new(), 0);
    for size in [egui::vec2(1400.0, 900.0), egui::vec2(1000.0, 560.0)] {
        let (mut driven, c) = blocks(size, &FAR);
        fillet(&mut driven, c[0], 10.0);
        fillet(&mut driven, c[1], 10.0);
        driven.select(Selection::None);
        fit(&mut driven);
        let home = driven.app.camera;
        for yaw in 0..24 {
            for up in -6..=6 {
                driven.app.camera = home;
                let (yaw, up) = (f64::from(yaw) * 0.26, f64::from(up) * 0.006);
                moved(
                    &mut driven,
                    crate::camera::CameraOp::Orbit { yaw, pitch: 0.2 },
                );
                moved(&mut driven, crate::camera::CameraOp::Pan { right: 0.0, up });
                let seen = see(&mut driven, 1.0, 1.0, None);
                near += usize::from(!seen.captions.is_empty() && !seen.leaders.is_empty());
                out.extend(faults(&seen, &format!("{size:?} yaw {yaw} up {up}")));
            }
        }
    }
    println!("{near} frames with a caption and a leader");
    assert!(near > 0, "the premise");
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// Two blocks, the first with a failed fillet, fitted in a 1000 by 650
/// window: where the picture captions the block nothing is wrong with, it
/// captions the failed one too.
#[test]
fn the_failed_body_is_captioned_where_its_neighbour_is() {
    let (mut driven, c) = blocks(egui::vec2(1000.0, 650.0), &FAR);
    fillet(&mut driven, c[0], 10.0);
    driven.select(Selection::None);
    fit(&mut driven);
    let seen = see(&mut driven, 1.0, 1.0, None);
    let said = |what: &str| seen.captions.iter().any(|(words, _)| words.contains(what));
    assert!(
        said("the copy of Block") || !said("the copy of Post"),
        "only the neighbour is captioned: {:?}",
        seen.captions
    );
}
