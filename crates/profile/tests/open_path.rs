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

use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point2, Real, Tol};
use profile::test_support::{every_state, prefix};
use profile::{
    Bulge, End, JointKind, Open, OpenPath, PathError, PlanarChain, ReplayErrorKind, Segment, Start,
    Step, TipState, Vocabulary, replay_open, replay_open_guided, replay_open_recording,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The chain's legs as the words a reader would say, in order.
fn shapes(c: &PlanarChain<f64>) -> Vec<String> {
    c.legs()
        .map(|leg| match leg.segment.segment() {
            Segment::Line => format!("line {}", leg.length().expect("a line has a length")),
            Segment::Arc(arc) => format!(
                "arc about ({}, {}) r {} sweep {}",
                arc.centre.x, arc.centre.y, arc.radius, arc.sweep
            ),
            profile::Segment::Ellipse(_) => profile::test_support::no_ellipse_arc(),
        })
        .collect()
}

fn kinds(c: &PlanarChain<f64>) -> Vec<&'static str> {
    c.joints()
        .map(|j| match j.kind {
            JointKind::Tangent => "tangent",
            JointKind::Cusp => "cusp",
            JointKind::Corner { .. } => "corner",
        })
        .collect()
}

fn ends(c: &PlanarChain<f64>) -> Vec<(f64, f64)> {
    c.legs().map(|leg| (leg.to.x, leg.to.y)).collect()
}

/// The chain's every number, for a bitwise comparison: `f64`'s `Debug`
/// is its shortest round-trip spelling, so two values print alike
/// exactly when their bits agree (NaN aside). The chain types derive no
/// `PartialEq`, as no geometry value in the kernel does: a comparison
/// of numbers is a decision, made where it is asked.
fn bits(c: &PlanarChain<f64>) -> String {
    format!(
        "{:?} {:?} {:?} {:?}",
        c.start(),
        c.heading().get(),
        c.legs()
            .map(|leg| (
                leg.from,
                leg.to,
                leg.segment,
                leg.departs,
                leg.arrives,
                leg.own_turn
            ))
            .collect::<Vec<_>>(),
        c.joints().map(|j| j.kind).collect::<Vec<_>>()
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
            .and_then(|tip| {
                tip.arc_to(
                    End {
                        p: Point2::new(4.0, 2.0),
                    },
                    t,
                )
            })
            .map(|tip| tip.tangent())
            .and_then(|tip| tip.line(1.0, t))
            .and_then(|tip| tip.end(t)),
    );
    assert_eq!(shapes(&c).len(), 3);
    assert_eq!(shapes(&c)[0], "line 2");
    match c.legs().nth(1).map(|leg| leg.segment.segment()) {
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
    assert_eq!(kinds(&c), ["tangent", "tangent"]);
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
    assert_eq!(kinds(&c), ["corner"]);
    let turn = c.joints().next().and_then(|j| j.kind.turn());
    assert!(
        turn.is_some_and(|(sin, cos)| sin == 1.0 && cos.abs() < 1e-15),
        "the corner turns left a quarter, as the junction check read it: {turn:?}"
    );
}

/// A fillet whose incoming fit is exactly zero: its arc springs off the
/// leg end itself, and the joint there is the ray extension's
/// constructed tangency, not a corner.
#[test]
fn a_zero_fit_fillet_leaves_the_leg_end_tangent() {
    let t = tol();
    let c = pinned(
        Open.at(Point2::new(0.0, 0.0))
            .angle(0.0, t)
            .and_then(|tip| tip.line(2.0, t))
            .and_then(|tip| tip.tangent().fillet(1.0, t))
            .and_then(|tip| tip.toward(0.0, 1.0, t))
            .and_then(|tip| tip.to(Point2::new(3.0, 2.0), t))
            .and_then(|tip| tip.end(t)),
    );
    assert_eq!(
        ends(&c),
        [(2.0, 0.0), (3.0, 1.0), (3.0, 2.0)],
        "the leg, the arc from its end, the run out"
    );
    assert_eq!(kinds(&c), ["tangent", "tangent"]);
    assert!(
        c.joints().all(|j| j.kind.turn() == Some((0.0, 1.0))),
        "a tangent joint turns by nothing"
    );
}

#[test]
fn a_cusp_is_its_own_joint_kind() {
    let t = tol();
    let c = pinned(
        Open.at(Point2::new(0.0, 4.0))
            .angle(-FRAC_PI_2, t)
            .and_then(|tip| tip.line(2.0, t))
            .and_then(|tip| tip.turn(FRAC_PI_2, t))
            .and_then(|tip| {
                tip.arc_to(
                    End {
                        p: Point2::new(0.0, 0.0),
                    },
                    t,
                )
            })
            .map(|tip| tip.cusp())
            .and_then(|tip| {
                tip.arc_to(
                    End {
                        p: Point2::new(0.0, -2.0),
                    },
                    t,
                )
            })
            .and_then(|tip| tip.end(t)),
    );
    assert_eq!(
        kinds(&c),
        ["corner", "cusp"],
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
            .and_then(|tip| tip.tangent().fillet(0.5, t))
            .and_then(|tip| tip.toward(0.0, 1.0, t))
            .and_then(|tip| tip.to(Point2::new(3.0, 2.0), t))
            .and_then(|tip| tip.end(t)),
    );
    assert_eq!(
        ends(&c),
        [(2.0, 0.0), (2.5, 0.0), (3.0, 0.5), (3.0, 2.0)],
        "the leg, the run in, the arc, the run out"
    );
    assert_eq!(kinds(&c), ["tangent", "tangent", "tangent"]);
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
        .and_then(|tip| tip.tangent().fillet(0.5, t))
        .and_then(|tip| tip.toward(0.0, 1.0, t))
        .and_then(|tip| tip.to(Point2::new(3.0, 2.0), t))
        .expect("the filleted chain authors");
    tip.recorded().to_vec()
}

#[test]
fn a_path_ends_only_at_a_leg_end() {
    let program = fillet_prefix();
    // [at, angle, line, tangent, fillet, toward, to]: stopping after
    // `fillet` leaves its line arrival side open, after `toward` its
    // anchor unbound; stopping after `angle` or `tangent` leaves a
    // direction with no leg.
    for (stop, state) in [
        (2, TipState::DirectedPlain),
        (4, TipState::DirectedIncoming),
        (5, TipState::Open),
        (6, TipState::Angle),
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
            )) && !said.contains("closing the loop"),
            "the sentence is a path's: {said}"
        );
    }
    // Every prefix that stops at a leg end is a path.
    assert!(replay_open(&program[..3], tol()).is_ok(), "after the line");
    assert!(replay_open(&program, tol()).is_ok(), "after the arrival");
}

/// **Every tip state but a leg end refuses to end a path**: the
/// lattice's own fixture prefix for each state, replayed as a path.
#[test]
fn every_state_but_a_leg_end_refuses_to_end_a_path() {
    for state in every_state() {
        let steps = prefix(state);
        let ended = replay_open(&steps, tol());
        match (state, ended) {
            (TipState::DirectedPoint, Ok(_)) => {}
            (TipState::DirectedPoint, Err(e)) => panic!("a leg end ends a path: {e}"),
            (_, Ok(_)) => panic!("{state:?} ended a path"),
            (_, Err(e)) => {
                assert!(
                    matches!(
                        e.kind,
                        ReplayErrorKind::Transition { state: at, verb: None } if at == state
                    ) && e.raised_at() == steps.len()
                        && e.vocabulary() == Vocabulary::Path,
                    "{state:?} refuses as the end of a path's program: {e:?}"
                );
            }
        }
    }
    let reached: Vec<TipState> = every_state();
    for state in [
        TipState::Entry,
        TipState::PlainPoint,
        TipState::RadiusArrival,
        TipState::RadiusArrivalAt,
        TipState::RadiusArrivalDir,
        TipState::ViaArrival,
        TipState::ViaArrivalStart,
        TipState::ArcOnto,
        TipState::ArcOntoStart,
    ] {
        assert!(reached.contains(&state), "the census reaches {state:?}");
    }
}

/// **A guided path pass consumes its record**: a record that does not
/// describe the program refuses as a structure disagreement, read as a
/// path's.
#[test]
fn a_record_that_is_not_the_programs_refuses_the_guided_path() {
    let path = fillet_prefix();
    let (_, mut record) = replay_open_recording(&path, tol()).expect("the path replays");
    record.pieces.pop().expect("the path names its pieces");
    let err = replay_open_guided(&path, &record, tol())
        .expect_err("a record one piece short does not guide this program");
    assert!(
        matches!(err.kind, ReplayErrorKind::Path(PathError::Structure(_))),
        "{err:?}"
    );
    assert_eq!(err.vocabulary(), Vocabulary::Path);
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

/// Whether the enclosure `x` holds the `f64` value `v`, and is tight
/// about it: no wider than a lane's rounding on numbers of this chain's
/// size, so a lane that widened to everything would not pass.
fn holds(x: Interval, v: f64) -> bool {
    x.lo() <= v && v <= x.hi() && x.hi() - x.lo() <= 1e-12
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
        .and_then(|tip| tip.tangent().fillet(0.5, t))
        .and_then(|tip| tip.toward(0.0, 1.0, t))
        .and_then(|tip| tip.to(Point2::new(3.0, 2.0), t))
        .map(|tip| tip.tangent())
        .and_then(|tip| {
            tip.arc_to(
                End {
                    p: Point2::new(5.0, 4.0),
                },
                t,
            )
        })
        .and_then(|tip| tip.turn(-FRAC_PI_2, t))
        .and_then(|tip| tip.line(1.5, t))
        .and_then(|tip| tip.end(t))
        .expect("the mixed path ends");
    let (f64_chain, structure) =
        replay_open_recording(&mixed.program, t).expect("the f64 pass replays");
    let lifted: Vec<Step<Interval>> = mixed
        .program
        .iter()
        .map(|s| s.fixture_at(geom_core::Interval::from_f64))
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
        for (what, a, b) in [
            ("departs", a.departs, b.departs),
            ("arrives", a.arrives, b.arrives),
        ] {
            let (a, b) = (a.get(), b.get());
            assert!(
                holds(a.x, b.x) && holds(a.y, b.y),
                "the direction leg {k} {what} along: {a:?} holds {b:?}"
            );
        }
        match (a.segment.segment(), b.segment.segment()) {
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
    let lane_kinds: Vec<&str> = lane
        .joints()
        .map(|j| match j.kind {
            JointKind::Tangent => "tangent",
            JointKind::Cusp => "cusp",
            JointKind::Corner { .. } => "corner",
        })
        .collect();
    assert_eq!(lane_kinds, kinds(&f64_chain), "the joints");
    assert!(
        lane_kinds.contains(&"corner") && lane_kinds.contains(&"tangent"),
        "the row holds both joint kinds: {lane_kinds:?}"
    );
    for (k, (a, b)) in lane.joints().zip(f64_chain.joints()).enumerate() {
        match (a.kind.turn(), b.kind.turn()) {
            (Some(x), Some(v)) => assert!(
                holds(x.0, v.0) && holds(x.1, v.1),
                "joint {k}'s turn: {x:?} holds {v:?}"
            ),
            (x, v) => assert!(x.is_none() && v.is_none(), "joint {k}'s turn"),
        }
    }
}
