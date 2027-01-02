//! **What a screw starts at** ([`crate::climb`]), over sections that a
//! session holds: how a rod's climb is written, and that a spring's start
//! always builds.
//!
//! Module kind: **driver** — tests of the app driver.

#![allow(clippy::expect_used, clippy::panic)]

use crate::climb::{Follows, MAY_MEET, NOT_FOLLOWED, NOT_WRITTEN, Rise, Start};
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

/// A session with lengths `a` of 2 mm, `p` of 1 mm and `z` of nothing.
fn session() -> DocSession {
    let tol = Tol::witness();
    let mut doc = Doc::empty_derived("climb", tol);
    for (name, value) in [("a", 2e-3), ("p", 1e-3), ("z", 0.0)] {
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
        .unwrap_or_else(|| {
            let run = session.evaluation().expect("a run");
            panic!("{:?}", run.node_error(node).map(|e| e.kind.to_string()))
        });
    crate::climb::start((session.doc(), node), value, axis, MM)
        .expect("finite")
        .expect("it has a height")
}

/// The climb of a rod whose outline is written from `from` to `to`, and
/// how it stands to that outline.
fn climb(from: [&str; 2], to: [&str; 2], along: SketchAxis) -> (String, Follows) {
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
    (session.doc().unparse(&start.climb), start.follows)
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
        // A number climbs, and keeps its figures.
        ("1 mm", "0 mm", "1 mm"),
        ("0 mm", "1.2345 mm", "1.2345 mm"),
        // A zero that a variable reads may come to be another number.
        ("z", "p", "p - z"),
        ("p", "z", "p - z"),
        ("a", "a + p", "p"),
        ("a", "p + a", "p"),
        ("a", "3 mm", "3 mm - a"),
        ("1 mm", "a", "a - 1 mm"),
        ("p", "a", "a - p"),
        // It falls, and a screw climbs by as much.
        ("p", "0 mm", "p"),
        ("a", "a - p", "a - (a - p)"),
    ] {
        let number =
            (want.strip_suffix(" mm")).is_some_and(|figures| figures.parse::<f64>().is_ok());
        let follows = if number {
            Follows::Number
        } else {
            Follows::Yes
        };
        let want = (want.to_owned(), follows);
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
    assert_eq!(start.follows, Follows::Unwritten);
    let said = start.said(session.doc());
    let want = format!("10 mm long, 1 mm a turn, {NOT_FOLLOWED}{NOT_WRITTEN}; {MAY_MEET}");
    assert_eq!(said, want);
}

/// **A last step that writes two places ends at the second**, and the climb
/// reads that one.
#[test]
fn a_climb_reads_the_end_of_a_step_that_writes_two_places() {
    use pncad::profile::ArcData;
    let mut session = session();
    let about = |c: [f64; 2], p: [f64; 2]| ArcData::Center {
        c: Point2::from_array(c),
        winding: pncad::profile::ArcSweep::Cw,
        target: Target::Point(Point2::from_array(p)),
    };
    let steps = [
        Step::Start(Point2::new(5e-3, 0.0)),
        Step::ArcFilletArc {
            spec: about([5e-3, 1.25e-3], [4.65e-3, 0.05e-3]),
            radius: 0.05e-3,
            spec2: about([5e-3, -0.25e-3], [5e-3, 1e-3]),
        },
    ];
    let chain = crate::sketch::path_program(&steps, Notation::DEFAULT, &|_, _| None);
    let chain = chain.expect("lowers");
    perform(&mut session, SessionOp::AddPath { chain });
    let node = made(&session);
    let slot = SlotId::Profile {
        loop_: 0,
        step: 1,
        arg: StepArg::Target2Y,
    };
    let text = "p".to_owned();
    perform(
        &mut session,
        SessionOp::SetSlotExpression { node, slot, text },
    );
    let start = started(&session, SketchAxis::Y);
    assert_eq!(session.doc().unparse(&start.climb), "p");
    assert_eq!(start.follows, Follows::Yes);
}

/// **An outline whose written ends are not where its value ends is read as
/// not writing them**, so no climb is a formula that the outline does not
/// rise by.
#[test]
fn a_rise_that_the_written_ends_do_not_have_is_unwritten() {
    let mut session = session();
    let chain = through(&[[5e-3, 0.0], [4e-3, 0.4e-3], [5e-3, 1e-3]], false);
    perform(&mut session, SessionOp::AddPath { chain });
    let rise = |metres| {
        crate::climb::written_rise(session.doc(), made(&session), SketchAxis::Y, metres)
            .expect("finite")
    };
    assert!(matches!(rise(1e-3), Rise::Number));
    assert!(matches!(rise(1.1e-3), Rise::Unwritten));
}

/// **A spring starts with its turns half a wire apart or more.**
#[test]
fn a_springs_climb_is_half_as_much_again_as_its_wire() {
    let mut session = session();
    let wire = through(
        &[[5.0, 0.0], [6.0, 0.0], [6.0, 4.0], [5.0, 4.0]].map(|p| p.map(|x| x * 1e-3)),
        true,
    );
    perform(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![wire.into()],
        },
    );
    let start = started(&session, SketchAxis::Y);
    assert_eq!(start.said(session.doc()), "3 turns, 6 mm a turn");
}

/// **The start that a click gives always builds**: of a low, a tall,
/// a square and two leaning wires, about the upright axis and the level one,
/// and of a round wire and a tube about the upright one, near its axis and
/// far from it. Not yet: a round one about the level axis
/// (`work/newverbs/a-round-wire-about-its-x-axis-is-refused-at-its-seams.md`).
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
    let mut made_of = Vec::new();
    for (what, wire) in wires {
        for (axis, clear) in [
            (SketchAxis::Y, 1.0),
            (SketchAxis::Y, 40.0),
            (SketchAxis::X, 1.0),
            (SketchAxis::X, 40.0),
        ] {
            let at: Vec<[f64; 2]> = (wire.iter())
                .map(|&[x, y]| match axis {
                    SketchAxis::Y => [(x + clear) * 1e-3, y * 1e-3],
                    SketchAxis::X => [x * 1e-3, (y + clear) * 1e-3],
                })
                .collect();
            made_of.push((what, axis, clear, vec![through(&at, true).into()]));
        }
    }
    let round = |x: f64, r: f64| {
        let circle = pncad::document::LoopProgram::circle(x * 1e-3, 2.8e-3, r * 1e-3);
        pncad::document::LoopEntry::from(circle.expect("finite"))
    };
    for clear in [0.45, 40.0] {
        let at = clear + 1.8;
        made_of.push(("round", SketchAxis::Y, clear, vec![round(at, 1.8)]));
        let tube = vec![round(at, 1.8), round(at, 1.2)];
        made_of.push(("a tube", SketchAxis::Y, clear, tube));
    }
    for (what, axis, clear, loops) in made_of {
        let mut session = session();
        perform(&mut session, SessionOp::AddProfile { loops });
        let Start { climb, extent, .. } = started(&session, axis);
        let section = made(&session);
        let about = ScrewAbout::Line(ProfileLine::Axis(axis).def());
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
