//! Review probes of a path's bend (PR 10931): what "bend smoothly there"
//! makes of the arc somebody drew.
#![allow(clippy::expect_used, clippy::panic, clippy::print_stdout)]

use crate::common;
use common::session_insert;
use pncad::document::{Doc, RecipeNodeId, ValuePayload};
use pncad::geom_core::{Point2, Tol};
use pncad::profile::{ArcData, ArcSide, Step, Target};
use viewer::recourse::{Failure, Offer, offers};
use viewer::session::{DocSession, SessionOp};

fn at(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

/// The end of an arc from `from`, leaving along `heading` degrees, of
/// signed `turn` degrees and radius `r`, and its bulge.
fn arc(from: [f64; 2], heading: f64, r: f64, turn: f64) -> (Step<f64>, [f64; 2]) {
    let (h, t) = (heading.to_radians(), turn.to_radians());
    let s = t.signum();
    let (cx, cy) = (
        from[0] - s * r * libm::sin(h),
        from[1] + s * r * libm::cos(h),
    );
    let a = h + t;
    let end = [cx + s * r * libm::sin(a), cy - s * r * libm::cos(a)];
    let step = Step::ArcTo(ArcData::Bulge {
        target: Target::Point(at(end[0], end[1])),
        b: libm::tan(t / 4.0),
    });
    (step, end)
}

fn line(x: f64, y: f64) -> Step<f64> {
    Step::LineTo(Target::Point(at(x, y)))
}

fn legs(s: &DocSession, path: RecipeNodeId) -> Vec<String> {
    let run = s.evaluation().expect("run");
    let Some(ValuePayload::Path(chain)) = run.value(path).map(|v| &v.payload) else {
        return vec![format!(
            "NO PATH: {:?}",
            run.node_error(path).map(|e| e.kind.to_string())
        )];
    };
    chain
        .legs()
        .map(|leg| match leg.segment {
            pncad::profile::ConstructedSegment::Arc { arc, .. } => {
                format!(
                    "arc r {:.1} mm turn {:.0}",
                    arc.radius * 1e3,
                    arc.sweep.to_degrees()
                )
            }
            _ => "line".to_owned(),
        })
        .collect()
}

fn case(what: &str, steps: &[Step<f64>]) {
    driven_case(what, steps, None);
}

fn driven_case(what: &str, steps: &[Step<f64>], driven: Option<(pncad::document::SlotId, &str)>) {
    all_of(what, steps, driven, 0.0);
}

/// `side`: how far the section's middle stands along the profile's x,
/// the path's left.
fn all_of(
    what: &str,
    steps: &[Step<f64>],
    driven: Option<(pncad::document::SlotId, &str)>,
    side: f64,
) {
    println!("==== {what}");
    let tol = Tol::witness();
    let mut s = common::inline_without_door(Doc::empty_derived("review-10931", tol), tol);
    let path = session_insert(
        &mut s,
        SessionOp::AddPath {
            chain: common::shape(steps),
        },
    );
    s.pump();
    if let Some((slot, text)) = driven {
        let out = s.perform(SessionOp::DeclareVar {
            name: pncad::document::VarName::new("reach").expect("a name"),
            value: pncad::document::FreeVar::continuous(pncad::document::Dimension::Length, 0.03),
        });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let out = s.perform(SessionOp::SetSlotExpression {
            node: path,
            slot,
            text: text.to_owned(),
        });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        s.pump();
    }
    let reads = |s: &DocSession| {
        let doc = s.committed_doc();
        let rows = viewer::props::slot_rows(doc, path);
        rows.iter()
            .filter(|r| format!("{:?}", r.driver).contains("Expression"))
            .count()
    };
    println!("   slots an expression drives, drawn: {}", reads(&s));
    let profile = session_insert(
        &mut s,
        SessionOp::AddProfile {
            loops: vec![common::rectangle_at([side, 0.0], 0.01, 0.01)],
        },
    );
    let sweep = session_insert(
        &mut s,
        SessionOp::AddSweep {
            profile,
            path,
            heading: common::ang(0.0),
        },
    );
    s.pump();
    let said = |s: &DocSession| {
        let run = s.evaluation().expect("run");
        run.node_error(sweep)
            .map(|e| e.kind.to_string().chars().take(150).collect::<String>())
    };
    println!(
        "## {what}\n   drawn {:?}\n   sweep {:?}",
        legs(&s, path),
        said(&s)
    );
    for press in 1..=5 {
        let offered = s.tried_out(|s| {
            let current = s.current().expect("landed");
            current
                .node(sweep)
                .map(|ran| offers(Failure::Run(ran)).drawn)
        });
        let commit = offered.into_iter().flatten().find_map(|offer| match offer {
            Offer::Commit(commit) if commit.label.starts_with("bend ") => Some(*commit),
            _ => None,
        });
        let Some(commit) = commit else {
            println!("   {press}: NO OFFER");
            return;
        };
        println!(
            "   {press}: OFFER {:?} hover {:?}",
            commit.label, commit.hover
        );
        let out = s.perform(commit.op);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        s.pump();
        println!("      now {:?}\n      sweep {:?}", legs(&s, path), said(&s));
        if said(&s).is_none() {
            return;
        }
    }
}

#[test]
fn what_the_offer_makes_of_a_drawn_arc() {
    let leg = [0.03, 0.0];
    let start = || vec![Step::At(at(0.0, 0.0)), line(leg[0], leg[1])];
    for (what, heading, r, turn) in [
        ("45 degrees, 50 mm, off by 20", 20.0, 0.05, 45.0),
        ("90 degrees, 10 mm, off by 20", 20.0, 0.01, 90.0),
        ("half turn, 30 mm, off by 20", 20.0, 0.03, 180.0),
        ("90 right, 30 mm, off by -20", -20.0, 0.03, -90.0),
        ("45 degrees, 50 mm, already tangent", 0.0, 0.05, 45.0),
        ("20 degrees, 100 mm, off by 5", 5.0, 0.1, 20.0),
    ] {
        let mut steps = start();
        steps.push(arc(leg, heading, r, turn).0);
        case(what, &steps);
    }
    // An absolute step after the arc.
    let mut steps = start();
    let (a, end) = arc(leg, 20.0, 0.03, 70.0);
    println!("arc ends at {end:?}");
    steps.extend([a, line(end[0] + 0.02, end[1] + 0.03)]);
    case("then line to a point", &steps);
    // Its end's y read off a variable.
    let mut steps = start();
    steps.push(arc(leg, 20.0, 0.03, 70.0).0);
    let y = pncad::document::SlotId::Profile {
        loop_: 0,
        step: 2,
        arg: pncad::document::StepArg::TargetY,
    };
    driven_case("the arc's end reads a variable", &steps, Some((y, "reach")));
    // Two arcs, each at a corner.
    let mut steps = start();
    let (a, end) = arc(leg, 20.0, 0.03, 70.0);
    let (b, _) = arc([end[0], end[1] + 0.03], 110.0, 0.03, 70.0);
    steps.extend([a, Step::Tangent, Step::Line(0.03), b]);
    case("two arcs at corners", &steps);
    // Three arcs, each at a corner.
    let mut steps = start();
    let (mut from, mut h) = (leg, 0.0_f64);
    for _ in 0..3 {
        let (a, end) = arc(from, h + 20.0, 0.03, 30.0);
        h += 50.0;
        from = [
            end[0] + 0.03 * libm::cos(h.to_radians()),
            end[1] + 0.03 * libm::sin(h.to_radians()),
        ];
        steps.extend([a, Step::Tangent, Step::Line(0.03)]);
    }
    case("three arcs at corners", &steps);
    // A section to the right of the path: a left corner is clear of it, and
    // a right one is not. The arc leaves by a right corner; the line after
    // it turns left as drawn.
    for (length, off) in [(0.04_f64, 10.0_f64), (0.04, 20.0), (0.1, 5.0)] {
        let (a, end) = arc(leg, -20.0, 0.03, -30.0);
        let on = (-50.0 + off).to_radians();
        let to = [
            end[0] + length * libm::cos(on),
            end[1] + length * libm::sin(on),
        ];
        let mut steps = start();
        steps.extend([a, line(to[0], to[1])]);
        all_of(
            &format!("to one side, then a clear line {length} {off}"),
            &steps,
            None,
            -0.01,
        );
        // The premise: without the arc's own corner the line's is clear.
        let mut straight = vec![Step::At(at(0.0, 0.0))];
        straight.extend([
            line(0.03, 0.0),
            Step::Turn(off.to_radians()),
            Step::Line(0.04),
        ]);
        all_of("premise: that left corner alone", &straight, None, -0.01);
    }
}

/// Steps of arcs `(off, r, turn)`, each leaving the leg before it at a
/// corner of `off` degrees and followed by a straight of 60 mm; the end
/// and heading reached.
fn chained(arcs: &[(f64, f64, f64)]) -> (Vec<Step<f64>>, [f64; 2], f64) {
    let mut steps = vec![Step::At(at(0.0, 0.0)), line(0.06, 0.0)];
    let (mut from, mut h) = ([0.06, 0.0], 0.0_f64);
    for &(off, r, turn) in arcs {
        let (a, end) = arc(from, h + off, r, turn);
        h += off + turn;
        from = [
            end[0] + 0.06 * libm::cos(h.to_radians()),
            end[1] + 0.06 * libm::sin(h.to_radians()),
        ];
        steps.extend([a, Step::Tangent, Step::Line(0.06)]);
    }
    (steps, from, h)
}

#[test]
fn what_one_press_makes_of_several() {
    let of = |what: &str, arcs: &[(f64, f64, f64)], side: f64| {
        all_of(what, &chained(arcs).0, None, side);
    };
    let l = 20.0;
    of("30 30 30", &[(l, 0.03, 30.0); 3], 0.0);
    of(
        "4 8 3 tight, one 30",
        &[
            (l, 0.004, 40.0),
            (l, 0.008, 40.0),
            (l, 0.03, 40.0),
            (l, 0.003, 40.0),
        ],
        0.0,
    );
    of(
        "all three too tight, reach 20: 20 mm is no help",
        &[(l, 0.03, 30.0), (l, 0.004, 30.0)],
        0.03,
    );
    // The section to the path's right: a right turn needs radius, a left
    // turn needs none.
    of(
        "left 6 and right 12, section 5..15 right",
        &[(-l, 0.012, -40.0), (l, 0.006, 40.0)],
        -0.01,
    );
    of("right 12 alone", &[(-l, 0.012, -40.0)], -0.01);
    of(
        "right 30, then left 30 which is clear",
        &[(-l, 0.03, -40.0), (l, 0.03, 40.0)],
        -0.01,
    );
    of("premise: left 30 alone is clear", &[(l, 0.03, 40.0)], -0.01);
    // The first alone can be bent; 20 mm is no help to the second.
    of(
        "left 50 and left 4, section 15..25 left",
        &[(l, 0.05, 40.0), (l, 0.004, 40.0)],
        0.02,
    );
    of("left 50 alone, that section", &[(l, 0.05, 40.0)], 0.02);
    // Three, the middle one past help: does the third, which could be bent,
    // go, and what becomes of the middle one's own shape?
    of(
        "left 50, left 4, right 30, section 15..25 left",
        &[(l, 0.05, 40.0), (l, 0.004, 40.0), (-l, 0.03, -40.0)],
        0.02,
    );
    of(
        "left 50, left 4, left 50, section 15..25 left",
        &[(l, 0.05, 40.0), (l, 0.004, 40.0), (l, 0.05, 40.0)],
        0.02,
    );
    // An early one that is widened, a later one past help.
    of(
        "left 14 and left 12 and a tight smooth arc, section 5..15 left",
        &[(l, 0.014, 40.0), (l, 0.012, 40.0)],
        0.01,
    );
    // A smooth arc drawn too tight, after one that can be bent.
    let (mut steps, ..) = chained(&[(l, 0.03, 40.0)]);
    steps.extend([
        Step::Tangent,
        Step::ArcTo(ArcData::Sweep {
            r: 0.003,
            side: ArcSide::Left,
            angle: 0.7,
        }),
    ]);
    all_of("then a smooth arc of 3 mm", &steps, None, 0.0);
    // The second one's bend leaves the straight after it no way to its
    // typed point; the first alone could be bent.
    let (mut steps, from, h) = chained(&[(l, 0.03, 40.0)]);
    let (b, end) = arc(from, h + l, 0.03, 40.0);
    let far = h + l + 40.0;
    let to = [
        end[0] + 0.1 * libm::cos(far.to_radians()),
        end[1] + 0.1 * libm::sin(far.to_radians()),
    ];
    steps.extend([b, Step::ContinueTo(Target::Point(at(to[0], to[1])))]);
    all_of("two arcs, then on to a typed point", &steps, None, 0.0);
    // A straight written by its length and a turn, then the same.
    let (mut steps, from, h) = chained(&[(l, 0.03, 40.0)]);
    steps.push(line(from[0] + 0.05, from[1]));
    let (b, end) = arc([from[0] + 0.05, from[1]], l, 0.03, 40.0);
    let far = l + 40.0_f64;
    let to = [
        end[0] + 0.1 * libm::cos(far.to_radians()),
        end[1] + 0.1 * libm::sin(far.to_radians()),
    ];
    steps.extend([b, Step::ContinueTo(Target::Point(at(to[0], to[1])))]);
    println!("heading before the typed line {h}");
    all_of(
        "an arc, a typed line, an arc, on to a typed point",
        &steps,
        None,
        0.0,
    );
    // Two arcs and a turn.
    let (mut steps, ..) = chained(&[(l, 0.03, 40.0); 2]);
    steps.extend([Step::Turn(0.5), Step::Line(0.05)]);
    all_of("two arcs, then a turn", &steps, None, 0.0);
    // A clear turn and a line the press makes a refused corner of.
    let (mut steps, from, h) = chained(&[(-l, 0.03, -30.0)]);
    let on = |from: [f64; 2], h: f64, d: f64| {
        [
            from[0] + d * libm::cos(h.to_radians()),
            from[1] + d * libm::sin(h.to_radians()),
        ]
    };
    let mid = on(from, h + 40.0, 0.06);
    let to = on(mid, h + 45.0, 0.04);
    steps.extend([line(mid[0], mid[1]), line(to[0], to[1])]);
    all_of("right arc, then two clear left lines", &steps, None, -0.01);
    // Each arc is followed by a straight to a typed point on its heading.
    for (what, turn) in [("left", 1.0), ("right", -1.0)] {
        let (a, end) = arc([0.1, 0.0], turn * 10.0, 0.03, turn * 40.0);
        let on_it = on(end, turn * 50.0, 0.1);
        let steps = [
            Step::At(at(0.0, 0.0)),
            line(0.1, 0.0),
            a,
            Step::ContinueTo(Target::Point(at(on_it[0], on_it[1]))),
        ];
        all_of(
            &format!("arc {what}, then on to a typed point"),
            &steps,
            None,
            0.0,
        );
        let steps = [
            Step::At(at(0.0, 0.0)),
            line(0.1, 0.0),
            a,
            Step::Tangent,
            Step::TangentArcTo(Target::Point(at(on_it[0], on_it[1] + 0.02))),
        ];
        all_of(
            &format!("arc {what}, then a tangent arc to a point"),
            &steps,
            None,
            0.0,
        );
    }
    // An arc on from an arc.
    let (a, e) = arc([0.06, 0.0], 20.0, 0.03, 40.0);
    let (b, _) = arc(e, 90.0, 0.03, 40.0);
    all_of(
        "arc straight on from an arc",
        &[Step::At(at(0.0, 0.0)), line(0.06, 0.0), a, b],
        None,
        0.0,
    );
}
