//! **A PATHS program that ends open** ([`PartialPath::end`],
//! [`profile::replay_open`]): a planar chain of line and arc legs, its
//! entry pose, and the joint between each two legs.
//!
//! Every row authors its chain through the typed surface and replays the
//! program it recorded, so the recorded program and the typed chain are
//! held to one answer, bit for bit. The lane rows lift that program to
//! `Interval` and replay it under the `f64` pass's structure record.
#![allow(clippy::expect_used, clippy::float_cmp, clippy::panic)]

use std::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Bounds, Interval, Point2, Real, Tol};
use profile::{
    Bulge, JointKind, LegShape, Open, OpenPath, PathError, PlanarChain, ReplayErrorKind, Segment,
    Start, Step, TipState, Vocabulary, replay_open, replay_open_guided, replay_open_recording,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The chain's legs as the words a reader would say, in order.
fn shapes(c: &PlanarChain<f64>) -> Vec<String> {
    c.legs()
        .map(|leg| match leg.shape() {
            LegShape::Line { length } => format!("line {length}"),
            LegShape::Arc(arc) => format!(
                "arc about ({}, {}) r {} sweep {}",
                arc.centre.x, arc.centre.y, arc.radius, arc.sweep
            ),
        })
        .collect()
}

fn kinds(c: &PlanarChain<f64>) -> Vec<JointKind> {
    c.joints().map(|j| j.kind).collect()
}

fn ends(c: &PlanarChain<f64>) -> Vec<(f64, f64)> {
    c.legs().map(|leg| (leg.to.x, leg.to.y)).collect()
}

/// The chain's every number, as bits, for a bitwise comparison.
fn bits(c: &PlanarChain<f64>) -> String {
    format!(
        "{:?} {:?} {:?} {:?}",
        c.start(),
        c.heading().get(),
        c.legs()
            .map(|leg| (leg.from, leg.to, leg.segment))
            .collect::<Vec<_>>(),
        kinds(c)
    )
}

/// The path, its program replayed as a path to the same chain and the
/// same structure record, and guided by that record to the same chain
/// again.
fn pinned(built: Result<OpenPath<f64>, PathError<f64>>) -> PlanarChain<f64> {
    let path = built.unwrap_or_else(|e| panic!("the path ends: {e}"));
    let (replayed, structure) =
        replay_open_recording(&path.program, tol()).expect("its program replays as a path");
    assert_eq!(
        bits(&replayed),
        bits(&path.chain),
        "replay reproduces the chain"
    );
    assert_eq!(
        structure, path.structure,
        "replay rebuilds the lowering's record"
    );
    let guided =
        replay_open_guided(&path.program, &structure, tol()).expect("its record guides it");
    assert_eq!(
        bits(&guided),
        bits(&path.chain),
        "guided replay reproduces it"
    );
    assert_eq!(
        bits(&replay_open(&path.program, tol()).expect("and plain replay")),
        bits(&path.chain),
        "plain replay reproduces it"
    );
    path.chain
}

fn line_only() -> Result<OpenPath<f64>, PathError<f64>> {
    let t = tol();
    Open.at(Point2::new(1.0, 1.0))
        .angle(FRAC_PI_2, t)?
        .line(3.0, t)?
        .end(t)
}

#[test]
fn a_line_only_path_is_one_leg_with_no_joint() {
    let c = pinned(line_only());
    assert_eq!((c.start().x, c.start().y), (1.0, 1.0), "the entry");
    let h = c.heading().get();
    assert!(
        (h.x.abs() < 1e-15, h.y) == (true, 1.0),
        "the heading is the bound angle: {h:?}"
    );
    assert_eq!(shapes(&c), ["line 3"]);
    assert!(kinds(&c).is_empty(), "one leg, no joint");
    assert!(
        (c.end().x - 1.0).abs() < 1e-15 && c.end().y == 4.0,
        "{:?}",
        c.end()
    );
}

#[test]
fn an_arc_only_path_is_one_arc_leg_with_its_carrier() {
    let t = tol();
    let c = pinned(
        Open.at(Point2::new(0.0, 0.0))
            .arc_to(
                Bulge {
                    p: Point2::new(2.0, 0.0),
                    b: 1.0,
                },
                t,
            )
            .and_then(|tip| tip.end(t)),
    );
    // b = 1 is the counterclockwise semicircle on the chord: centre at
    // its midpoint, apex below it, so the path leaves heading south.
    assert_eq!(shapes(&c), [format!("arc about (1, 0) r 1 sweep {PI}")]);
    let h = c.heading().get();
    assert!(h.x.abs() < 1e-15 && h.y == -1.0, "leaves south: {h:?}");
    assert!(kinds(&c).is_empty());
    assert_eq!(ends(&c), [(2.0, 0.0)]);
}

#[test]
fn a_tangent_chain_of_lines_and_arcs_declares_each_joint() {
    let t = tol();
    let c = pinned(
        Open.at(Point2::new(0.0, 0.0))
            .angle(0.0, t)
            .and_then(|tip| tip.line(2.0, t))
            .map(|tip| tip.tangent())
            .and_then(|tip| tip.tangent_arc_to(Point2::new(4.0, 2.0), t))
            .map(|tip| tip.tangent())
            .and_then(|tip| tip.line(1.0, t))
            .and_then(|tip| tip.end(t)),
    );
    assert_eq!(shapes(&c).len(), 3);
    assert_eq!(shapes(&c)[0], "line 2");
    match c.legs().nth(1).map(|leg| leg.segment) {
        Some(Segment::Arc(arc)) => {
            assert_eq!(
                (arc.centre.x, arc.centre.y),
                (2.0, 2.0),
                "the quarter's centre"
            );
            assert!((arc.radius - 2.0).abs() < 1e-15 && (arc.sweep - FRAC_PI_2).abs() < 1e-15);
        }
        other => panic!("leg 1 is the quarter arc, not {other:?}"),
    }
    assert_eq!(kinds(&c), [JointKind::Tangent, JointKind::Tangent]);
    let ats: Vec<_> = c.joints().map(|j| (j.at.x, j.at.y)).collect();
    assert_eq!(ats, [(2.0, 0.0), (4.0, 2.0)], "joint k is where leg k ends");
}

#[test]
fn an_authored_turn_is_a_corner() {
    let t = tol();
    let c = pinned(
        Open.at(Point2::new(0.0, 0.0))
            .angle(0.0, t)
            .and_then(|tip| tip.line(2.0, t))
            .and_then(|tip| tip.turn(FRAC_PI_2, t))
            .and_then(|tip| tip.line(1.0, t))
            .and_then(|tip| tip.end(t)),
    );
    assert_eq!(shapes(&c), ["line 2", "line 1"]);
    assert_eq!(kinds(&c), [JointKind::Corner]);
}

#[test]
fn a_cusp_is_its_own_joint_kind() {
    let t = tol();
    let c = pinned(
        Open.at(Point2::new(0.0, 4.0))
            .angle(-FRAC_PI_2, t)
            .and_then(|tip| tip.line(2.0, t))
            .and_then(|tip| tip.turn(FRAC_PI_2, t))
            .and_then(|tip| tip.tangent_arc_to(Point2::new(0.0, 0.0), t))
            .map(|tip| tip.cusp())
            .and_then(|tip| tip.tangent_arc_to(Point2::new(0.0, -2.0), t))
            .and_then(|tip| tip.end(t)),
    );
    assert_eq!(
        kinds(&c),
        [JointKind::Corner, JointKind::Cusp],
        "a reversal is not read as a smooth continuation"
    );
}

/// A fillet between two straight legs: the run in, the arc and the run
/// out, each joint the fillet made declared tangent.
#[test]
fn a_filleted_corner_lowers_to_its_runs_and_arc() {
    let t = tol();
    let c = pinned(
        Open.at(Point2::new(0.0, 0.0))
            .angle(0.0, t)
            .and_then(|tip| tip.line(2.0, t))
            .and_then(|tip| tip.fillet(0.5, t))
            .and_then(|tip| tip.toward(0.0, 1.0, t))
            .and_then(|tip| tip.to(Point2::new(3.0, 2.0), t))
            .and_then(|tip| tip.end(t)),
    );
    assert_eq!(
        ends(&c),
        [(2.0, 0.0), (2.5, 0.0), (3.0, 0.5), (3.0, 2.0)],
        "the leg, the run in, the arc, the run out"
    );
    assert_eq!(
        kinds(&c),
        [JointKind::Tangent, JointKind::Tangent, JointKind::Tangent]
    );
    assert_eq!((c.end().x, c.end().y), (3.0, 2.0));
}

/// The prefix of [`a_filleted_corner_lowers_to_its_runs_and_arc`] up to
/// a point the program may stop at, or not.
fn fillet_prefix() -> Vec<Step<f64>> {
    let t = tol();
    let tip = Open
        .at(Point2::new(0.0, 0.0))
        .angle(0.0, t)
        .and_then(|tip| tip.line(2.0, t))
        .and_then(|tip| tip.fillet(0.5, t))
        .and_then(|tip| tip.toward(0.0, 1.0, t))
        .and_then(|tip| tip.to(Point2::new(3.0, 2.0), t))
        .expect("the filleted chain authors");
    tip.recorded().to_vec()
}

#[test]
fn a_path_ends_only_at_a_leg_end() {
    let program = fillet_prefix();
    // [at, angle, line, fillet, toward, to]: stopping after `fillet`
    // leaves its line arrival side open, after `toward` its anchor
    // unbound; stopping after `angle` leaves a director with no leg.
    for (stop, state) in [
        (2, TipState::DirectedPlain),
        (4, TipState::Open),
        (5, TipState::Angle),
    ] {
        let err = replay_open(&program[..stop], tol())
            .expect_err("a path does not end where a step is half taken");
        match err.kind {
            ReplayErrorKind::Transition {
                state: at,
                verb: None,
            } => {
                assert_eq!(at, state, "stopped after {stop} steps");
            }
            ref other => panic!("stopped after {stop} steps: {other:?}"),
        }
        assert_eq!(err.vocabulary(), Vocabulary::Path);
        assert_eq!(err.raised_at(), stop, "raised at the end of the program");
        let said = err.to_string();
        assert!(
            said.contains(&format!(
                "ends at tip state {}, which is not a leg end",
                state.identifier()
            )) && said.contains("a path ends at a leg end"),
            "the sentence is a path's: {said}"
        );
    }
    // Every prefix that stops at a leg end is a path.
    assert!(replay_open(&program[..3], tol()).is_ok(), "after the line");
    assert!(replay_open(&program, tol()).is_ok(), "after the arrival");
}

#[test]
fn a_closed_program_is_not_a_path_and_an_open_one_is_not_a_loop() {
    let t = tol();
    let square = Open
        .at(Point2::new(0.0, 0.0))
        .angle(0.0, t)
        .and_then(|tip| tip.line(1.0, t))
        .and_then(|tip| tip.turn(FRAC_PI_2, t))
        .and_then(|tip| tip.line(1.0, t))
        .and_then(|tip| tip.line_to(Start, t))
        .expect("the triangle closes")
        .program;
    let err = replay_open(&square, tol()).expect_err("a closed program is no path");
    assert!(
        matches!(
            err.kind,
            ReplayErrorKind::Transition {
                state: TipState::Closed,
                verb: None
            }
        ),
        "{err:?}"
    );
    assert!(
        err.to_string()
            .contains("closes the loop, and a path ends open"),
        "{err}"
    );

    let open = line_only().expect("the line ends").program;
    let err = profile::replay(&open, tol()).expect_err("an open program is no loop");
    assert!(
        matches!(
            err.kind,
            ReplayErrorKind::Transition {
                state: TipState::DirectedPoint,
                verb: None
            }
        ) && err.vocabulary() == Vocabulary::Program,
        "{err:?}"
    );
    assert!(
        err.to_string().contains("without closing the loop"),
        "{err}"
    );
}

/// Whether the enclosure `x` holds the `f64` value `v`.
fn holds(x: Interval, v: f64) -> bool {
    x.lo() <= v && v <= x.hi()
}

/// **A lane replays the path the `f64` pass drew**: every number of the
/// chain at `Interval`, guided by the `f64` record, encloses the `f64`
/// chain's, and the joints are the same joints.
#[test]
fn an_interval_lane_replays_the_f64_path_under_its_record() {
    let t = tol();
    let mixed = Open
        .at(Point2::new(0.0, 0.0))
        .angle(0.0, t)
        .and_then(|tip| tip.line(2.0, t))
        .and_then(|tip| tip.fillet(0.5, t))
        .and_then(|tip| tip.toward(0.0, 1.0, t))
        .and_then(|tip| tip.to(Point2::new(3.0, 2.0), t))
        .map(|tip| tip.tangent())
        .and_then(|tip| tip.tangent_arc_to(Point2::new(5.0, 4.0), t))
        .and_then(|tip| tip.turn(-FRAC_PI_2, t))
        .and_then(|tip| tip.line(1.5, t))
        .and_then(|tip| tip.end(t))
        .expect("the mixed path ends");
    let (f64_chain, structure) =
        replay_open_recording(&mixed.program, t).expect("the f64 pass replays");
    let lifted: Vec<Step<Interval>> = mixed
        .program
        .iter()
        .map(|s| s.map_scalar(Interval::from_f64))
        .collect();
    let lane = replay_open_guided(&lifted, &structure, t).expect("the lane confirms the record");

    let point = |p: Point2<Interval>, q: Point2<f64>, what: &str| {
        assert!(
            holds(p.x, q.x) && holds(p.y, q.y),
            "{what}: {p:?} holds {q:?}"
        );
    };
    point(lane.start(), f64_chain.start(), "the entry");
    let (h, hf) = (lane.heading().get(), f64_chain.heading().get());
    assert!(holds(h.x, hf.x) && holds(h.y, hf.y), "the heading");
    assert_eq!(
        lane.legs().count(),
        f64_chain.legs().count(),
        "the leg count"
    );
    for (k, (a, b)) in lane.legs().zip(f64_chain.legs()).enumerate() {
        point(a.to, b.to, &format!("leg {k}'s end"));
        match (a.segment, b.segment) {
            (Segment::Line, Segment::Line) => {}
            (Segment::Arc(a), Segment::Arc(b)) => {
                point(a.centre, b.centre, &format!("leg {k}'s centre"));
                assert!(
                    holds(a.radius, b.radius) && holds(a.sweep, b.sweep),
                    "leg {k}'s carrier"
                );
            }
            (a, b) => panic!("leg {k}: the lane drew {a:?} where f64 drew {b:?}"),
        }
    }
    let lane_kinds: Vec<_> = lane.joints().map(|j| j.kind).collect();
    assert_eq!(lane_kinds, kinds(&f64_chain), "the joints");
    assert!(
        lane_kinds.contains(&JointKind::Corner) && lane_kinds.contains(&JointKind::Tangent),
        "the row holds both joint kinds: {lane_kinds:?}"
    );
}
