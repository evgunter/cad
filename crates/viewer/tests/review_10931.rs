//! Review probes of a path's bend (PR 10931): what "bend smoothly there"
//! makes of the arc somebody drew.
#![allow(clippy::expect_used, clippy::panic, clippy::print_stdout)]

use crate::common;
use common::session_insert;
use pncad::document::{Doc, RecipeNodeId, ValuePayload};
use pncad::geom_core::{Point2, Tol};
use pncad::profile::{ArcData, Step, Target};
use viewer::recourse::{BEND_HERE, Failure, Offer, offers};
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
    let profile = common::rectangle_in(&mut s, 0.01, 0.01);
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
    let offered = s.tried_out(|s| {
        let current = s.current().expect("landed");
        current
            .node(sweep)
            .map(|ran| offers(Failure::Run(ran)).drawn)
    });
    let op = offered.into_iter().flatten().find_map(|offer| match offer {
        Offer::Commit(commit) if commit.label == BEND_HERE => Some(commit.op),
        _ => None,
    });
    let Some(op) = op else {
        println!("   NO OFFER");
        return;
    };
    let out = s.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    s.pump();
    println!("   slots an expression drives, pressed: {}", reads(&s));
    println!("   pressed {:?}\n   sweep {:?}", legs(&s, path), said(&s));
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
}
