//! **What a screw starts at** ([`crate::climb`]), over sections that a
//! session holds: how a rod's climb is written, and that a spring's start
//! always builds.
//!
//! Module kind: **driver** — tests of the app driver.

#![allow(clippy::expect_used, clippy::panic)]

use crate::climb::{NOT_FOLLOWED, Start};
use pncad::document::{
    Dimension, Doc, Formula, ProfileProgram, RecipeNodeId, SketchAxis, SlotId, StepArg,
};
use pncad::document::{DocEdit, Node, VarDecl, VarName};
use pncad::geom_core::Point2;
use pncad::geom_core::{Notation, Tol};
use pncad::profile::{Step, Target};
use pncad::quantity::MM;

use crate::axispick::ProfileLine;
use crate::session::{DocSession, ScrewAbout, SessionOp};

fn perform(session: &mut DocSession, op: SessionOp) {
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
}

/// The screw, where there is one, and the section it is made of where
/// there is none yet.
fn made(session: &DocSession) -> RecipeNodeId {
    let doc = session.doc();
    let of = |wanted: fn(&Node<ProfileProgram>) -> bool| {
        (doc.ids().into_iter()).find(|&id| doc.node(id).is_some_and(wanted))
    };
    of(|node| matches!(node, Node::Sweep { .. }))
        .or_else(|| of(|node| matches!(node, Node::Profile(_) | Node::Path(_))))
        .expect("a section")
}

/// A session with lengths `a` of 2 mm and `p` of 1 mm.
fn session() -> DocSession {
    let tol = Tol::witness();
    let mut doc = Doc::empty_derived("climb", tol);
    for (name, value) in [("a", 2e-3), ("p", 1e-3)] {
        let name = VarName::from_static(name);
        let value = pncad::document::FreeVar::continuous(Dimension::Length, value);
        let def = VarDecl::Free(value);
        let declared = doc.apply(&DocEdit::DeclareVar { name, def }, tol);
        doc = declared.expect("declares").doc;
    }
    DocSession::inline(doc, tol)
}

/// The program through `points`, closed or open.
fn through(points: &[[f64; 2]], closed: bool) -> pncad::document::LoopProgram<Formula> {
    let mut steps: Vec<Step<f64>> = Vec::new();
    for &[x, y] in points {
        let at = Point2::new(x, y);
        steps.push(if steps.is_empty() {
            Step::Start(at)
        } else {
            Step::LineTo(Target::Point(at))
        });
    }
    if closed {
        steps.push(Step::LineTo(Target::Start));
    }
    crate::sketch::path_program(&steps, Notation::DEFAULT, &|_, _| None).expect("lowers")
}

/// What a screw of the section starts at about `axis`.
fn started(session: &DocSession, axis: SketchAxis) -> Start {
    let node = made(session);
    let value = session
        .evaluation()
        .and_then(|run| run.value(node))
        .expect("it evaluates");
    crate::climb::start((session.doc(), node), value, axis, MM)
        .expect("finite")
        .expect("it has a height")
}

/// The climb of a rod whose outline is written from `from` to `to`.
fn climb(from: [&str; 2], to: [&str; 2], along: SketchAxis) -> String {
    let mut session = session();
    let points = [[5e-3, 0.0], [4e-3, 0.4e-3], [5e-3, 1e-3]];
    let chain = through(&points, false);
    perform(&mut session, SessionOp::AddPath { chain });
    let node = made(&session);
    let ends = [
        (0, StepArg::PointX, from[0]),
        (0, StepArg::PointY, from[1]),
        (2, StepArg::TargetX, to[0]),
        (2, StepArg::TargetY, to[1]),
    ];
    for (step, arg, text) in ends {
        let slot = SlotId::Profile {
            loop_: 0,
            step,
            arg,
        };
        let text = text.to_owned();
        perform(
            &mut session,
            SessionOp::SetSlotExpression { node, slot, text },
        );
    }
    let start = started(&session, along);
    assert!(!start.left_behind);
    session.doc().unparse(&start.climb)
}

/// **A rod's climb is where its outline ends less where it starts, as
/// both are written**, whichever end reads a formula and whichever is
/// the higher, and a number where both are numbers.
#[test]
fn a_rods_climb_is_written_from_both_ends_of_its_outline() {
    use SketchAxis::{X, Y};
    let x = "5 mm";
    for (from, to, want) in [
        ("0 mm", "p", "p"),
        ("0 mm", "1 mm", "1 mm"),
        ("-0.5 mm", "0.5 mm", "1 mm"),
        ("a", "a + p", "p"),
        ("a", "p + a", "p"),
        ("a", "3 mm", "3 mm - a"),
        ("1 mm", "a", "a - 1 mm"),
        ("p", "a", "a - p"),
        // It falls, and a screw climbs by as much.
        ("p", "0 mm", "p"),
        ("a", "a - p", "a - (a - p)"),
    ] {
        assert_eq!(climb([x, from], [x, to], Y), want, "{from} to {to}");
        assert_eq!(climb([from, x], [to, x], X), want, "{from} to {to}");
    }
}

/// **An outline that ends by a length and not by a place says that the
/// climb will not follow it.**
#[test]
fn a_climb_that_the_outline_does_not_write_is_said() {
    let mut session = session();
    let steps = [
        Step::Start(Point2::new(5e-3, 0.0)),
        Step::LineTo(Target::Point(Point2::new(4e-3, 0.0))),
        Step::LineTo(Target::Point(Point2::new(5e-3, 0.5e-3))),
        Step::Toward { dx: 0.0, dy: 1.0 },
        Step::Line(0.5e-3),
    ];
    let chain = crate::sketch::path_program(&steps, Notation::DEFAULT, &|_, _| None);
    let chain = chain.expect("lowers");
    perform(&mut session, SessionOp::AddPath { chain });
    let start = started(&session, SketchAxis::Y);
    assert!(start.left_behind);
    let said = start.said(session.doc());
    assert_eq!(said, format!("10 mm long, 1 mm a turn, {NOT_FOLLOWED}"));
}

/// **The start that a click gives always builds**: of a low, a tall,
/// a square and two leaning wires, about the upright axis and the level one,
/// near its axis and far from it.
#[test]
fn a_spring_as_it_starts_is_built() {
    let wires: [(&str, &[[f64; 2]]); 5] = [
        ("low", &[[0.0, 0.0], [3.0, 0.0], [3.0, 0.1], [0.0, 0.1]]),
        ("tall", &[[0.0, 0.0], [0.2, 0.0], [0.2, 4.0], [0.0, 4.0]]),
        ("leaning", &[[0.0, 0.0], [0.5, 0.0], [3.5, 2.0], [3.0, 2.0]]),
        (
            "leaning back",
            &[[3.0, 0.0], [3.5, 0.0], [0.5, 2.0], [0.0, 2.0]],
        ),
        ("square", &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
    ];
    for (what, wire) in wires {
        for (axis, clear) in [
            (SketchAxis::Y, 1.0),
            (SketchAxis::Y, 40.0),
            (SketchAxis::X, 1.0),
            (SketchAxis::X, 40.0),
        ] {
            let mut session = session();
            let at: Vec<[f64; 2]> = (wire.iter())
                .map(|&[x, y]| match axis {
                    SketchAxis::Y => [(x + clear) * 1e-3, y * 1e-3],
                    SketchAxis::X => [x * 1e-3, (y + clear) * 1e-3],
                })
                .collect();
            let loops = vec![through(&at, true).into()];
            perform(&mut session, SessionOp::AddProfile { loops });
            let start = started(&session, axis);
            let section = made(&session);
            let about = ScrewAbout::Line(ProfileLine::Axis(axis).def());
            let (climb, extent) = (start.climb, start.extent);
            perform(
                &mut session,
                SessionOp::AddScrew {
                    section,
                    about,
                    climb,
                    extent,
                },
            );
            let node = made(&session);
            let run = session.evaluation().expect("a run");
            assert!(matches!(session.doc().node(node), Some(Node::Sweep { .. })));
            assert!(
                run.value(node).is_some(),
                "{what}, {clear} mm from {axis:?}: {:?}",
                run.node_error(node).map(|error| error.kind.to_string())
            );
        }
    }
}
