//! **The whole profile vocabulary, authored headlessly**: the PATHS
//! verb set as a form's currency (`viewer::sketch`), lowered to the
//! document's recorded programs, replayed for the picture a form
//! shows, and driven through the real `AddProfile` door to a solid.
//!
//! # What the preview rows are actually claiming
//!
//! `sketch::preview` runs the ladder that evaluation runs on what the
//! document holds — resolve, replay, validate — and the point of the
//! rows below is that the two cannot disagree: a walk that evaluation
//! refuses is a walk the preview refuses, at the same step. That is why
//! the ill-typed row asserts against both rather than trusting one of
//! them.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use common::{len, session_insert, shape};
use pncad::document::{Doc, NodeStanding, ValuePayload};
use pncad::document::{LoopProgram, ProgramArcData, ProgramStep, ProgramTarget};
use pncad::geom_core::Point2;
use pncad::geom_core::Tol;
use pncad::profile::{
    ArcData, ArcMode, PathErrorKind, ReplayErrorKind, SketchPlane, Step, Target, TargetKind,
    TipState, Verb,
};
use viewer::props::Notation;
use viewer::session::{DocSession, SessionOp};
use viewer::sketch::{self, LoopEnd, PreviewError, ReadAs, admits_at, preview};

/// The flattening tolerance the rows read at — a tenth of a
/// millimetre, fine enough that a circle's points land on it to well
/// inside the assertions below.
const CHORD: f64 = 1.0e-4;

/// A display tolerance coarse enough that an arc of ordinary size
/// sags less than it over its whole sweep, so `arc_points` answers the
/// one-segment floor. One row needs that arm and nothing else here
/// does; it is a δ the caller chooses, not a property of the geometry.
const COARSE_CHORD: f64 = 1.0e-1;

/// A session over a throwaway document.
fn session(tol: Tol) -> DocSession {
    DocSession::inline(Doc::empty_derived("path-start", tol), tol)
}

/// A closed square, authored the way the form does: start at a point,
/// three legs, then a leg that targets the start.
fn square(side: f64) -> Vec<Step<f64>> {
    vec![
        Step::Start(Point2::new(0.0, 0.0)),
        Step::LineTo(Target::Point(Point2::new(side, 0.0))),
        Step::LineTo(Target::Point(Point2::new(side, side))),
        Step::LineTo(Target::Point(Point2::new(0.0, side))),
        Step::LineTo(Target::Start),
    ]
}

/// **A chain previews as the polygon it spells**, and the same chain
/// goes through the creation door to a real body.
///
/// The preview and the commit are the two consumers of one lowering;
/// a row that only checked the picture would not notice a chain the
/// door refuses, and one that only checked the door would not notice
/// a picture drawn from different numbers.
#[test]
fn a_line_chain_previews_and_authors_the_same_square() {
    let tol = Tol::witness();
    let side = 0.02;
    let drawn = preview(SketchPlane::xy(), &[square(side)], tol, CHORD).expect("the square closes");
    assert!(drawn.invalid.is_none(), "{:?}", drawn.invalid);
    assert_eq!(drawn.loops.len(), 1);
    // Four corners and no subdivision: a straight leg has no sag to
    // answer for, so the flattener adds nothing between its ends.
    assert!(
        drawn.loops[0].as_ref().expect("drawn").end.closes(),
        "the square's chain closes on its own"
    );
    assert_eq!(
        drawn.loops[0].as_ref().expect("drawn").points,
        vec![[0.0, 0.0], [side, 0.0], [side, side], [0.0, side]],
    );

    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![shape(&square(side)).into()],
        },
    );
    let extrude = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: len(0.01),
        },
    );
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    assert!(
        matches!(
            &eval.value(extrude).expect("the extrude evaluated").payload,
            ValuePayload::Body(_)
        ),
        "a chain-authored profile extrudes like any other",
    );
}

/// **An arc leg is flattened, not straightened.** A half circle
/// authored as one `arc_to` bulge leg comes back as a run of points
/// every one of which is on the carrier, to within the chord
/// tolerance the caller asked for.
#[test]
fn an_arc_leg_flattens_onto_its_own_carrier() {
    let tol = Tol::witness();
    let radius = 0.01;
    // A half turn: b = tan(θ/4) = tan(π/4) = 1 over the diameter.
    let template = vec![
        Step::Start(Point2::new(-radius, 0.0)),
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(radius, 0.0)),
            b: 1.0,
        }),
        Step::LineTo(Target::Start),
    ];
    let drawn = preview(
        SketchPlane::xy(),
        std::slice::from_ref(&template),
        tol,
        CHORD,
    )
    .expect("the half disc closes");
    let points = &drawn.loops[0].as_ref().expect("drawn").points;
    assert!(
        points.len() > 8,
        "a half circle is subdivided, not chorded: {} points",
        points.len(),
    );
    for point in points {
        let from_centre = (point[0] * point[0] + point[1] * point[1]).sqrt();
        assert!(
            (from_centre - radius).abs() <= CHORD,
            "{point:?} is {from_centre} from the centre, not {radius}",
        );
    }
    // **Which way it bulges is the convention, so it is asserted.**
    // A positive bulge travels COUNTERCLOCKWISE, and counterclockwise
    // from (-r, 0) is the way that goes DOWN: the tangent there is
    // -y, the carrier's centre is to the left of it, and the arc's
    // own midpoint is (0, -r). An arc drawn through (0, +r) instead
    // would be the same carrier travelled the other way — the one
    // mistake a bulge flattener makes, and the one this pins.
    assert!(
        points.iter().all(|p| p[1] <= CHORD),
        "the arc stays on one side of its chord",
    );
    let bottom = points
        .iter()
        .copied()
        .fold(f64::INFINITY, |lowest, p| lowest.min(p[1]));
    assert!(
        (bottom + radius).abs() <= CHORD,
        "the arc reaches its own midpoint at {bottom}, not {}",
        -radius,
    );
}

/// **An ill-typed walk refuses, and the preview and evaluation refuse
/// the same step.**
///
/// `tangent` needs an incoming carrier to be tangent TO; at a plain
/// bound point there is none, and the lattice says so. The preview
/// names the tip's state and the verb; the document holds the walk, and
/// evaluation refuses it at that step.
#[test]
fn an_illegal_walk_refuses_at_the_preview_and_when_evaluated() {
    let tol = Tol::witness();
    let template = vec![Step::Start(Point2::new(0.0, 0.0)), Step::Tangent];
    let refusal = preview(
        SketchPlane::xy(),
        core::slice::from_ref(&template),
        tol,
        CHORD,
    )
    .expect_err("a tangent off a plain point is ill-typed");
    assert!(
        matches!(
            refusal,
            PreviewError::Transition {
                loop_: 0,
                step: 1,
                state: TipState::PlainPoint,
                verb: Some(Verb::Tangent),
                after: Some(Verb::Start),
                read: ReadAs::Loops,
            }
        ),
        "{refusal}",
    );
    // The step is named by the phrase the row's menu offers
    // (`profile::Verb::phrase`), and what can follow by the same.
    let said = refusal.to_string();
    assert!(
        said.starts_with(
            "loop 0 refused at step 1: \"continue smoothly\" cannot come after \"start at\". \
             Recourse: write there "
        ),
        "{said}"
    );
    assert!(said.contains("\"line to\""), "{said}");

    let (loop_, error, unfinished) = held(&template, tol);
    assert_eq!((loop_, error.raised_at(), unfinished), (0, 1, false));
}

/// **An arc that takes a direction, written where none is bound, is
/// told what gives it one**, by the preview and by the evaluation of the
/// document alike, and each step that they name lets the chain through.
#[test]
fn an_arc_by_its_end_off_a_leg_is_told_to_continue_smoothly() {
    let tol = Tol::witness();
    let chain = |before: Option<Step<f64>>| {
        let mut steps = vec![
            Step::Start(Point2::new(0.0, 0.0)),
            Step::LineTo(Target::Point(Point2::new(0.02, 0.0))),
        ];
        steps.extend(before);
        steps.extend([
            Step::ArcTo(ArcData::End {
                target: Target::Point(Point2::new(0.02, 0.02)),
            }),
            Step::LineTo(Target::Start),
        ]);
        steps
    };
    let shown = |steps: &[Step<f64>]| preview(SketchPlane::xy(), &[steps.to_vec()], tol, CHORD);
    let evaluated = |steps: &[Step<f64>]| {
        let mut session = session(tol);
        let out = session.perform(SessionOp::AddProfile {
            loops: vec![shape(steps).into()],
        });
        let profile = out.made.expect("the op makes the profile");
        session.pump();
        let (_, ev) = session.landed_pair().expect("landed");
        ev.node_error(profile).map(|e| e.kind.to_string())
    };
    let ended = |steps: &[Step<f64>]| {
        let drawn = shown(steps).expect("the leg draws");
        drawn.loops[0].as_ref().expect("drawn").end.clone()
    };
    let LoopEnd::Refused(cut) = ended(&chain(None)) else {
        panic!("no direction is bound")
    };
    for said in [
        cut.refusal.to_string(),
        evaluated(&chain(None)).expect("evaluation refuses it too"),
    ] {
        assert!(
            said.contains(
                "Recourse: for an arc by \"sweep\", \"arc length\" or \"end\", first continue \
                 smoothly (`tangent`) or give a direction (`angle`, `toward` or `turn`)"
            ),
            "{said}"
        );
    }
    for before in [
        Step::Tangent,
        Step::Angle(0.3),
        Step::Toward { dx: 1.0, dy: 0.2 },
        Step::Turn(0.3),
    ] {
        let steps = chain(Some(before));
        assert!(ended(&steps).closes(), "{before:?}");
        assert_eq!(evaluated(&steps), None, "{before:?}");
    }
}

/// **A chain that has not closed yet draws, and the document holds
/// it as unfinished.**
///
/// The two halves are the point. A path is written one step at a time,
/// so refusing to draw it until the last step lands is a preview that
/// arrives when it is no longer needed — the chain is therefore
/// replayed as the open path it is and marked open, and the legs
/// that were authored are exactly the legs that come back. The door
/// takes the chain as written, and evaluation says it is unfinished.
#[test]
fn an_unclosed_chain_draws_its_authored_legs_and_is_held_unfinished() {
    let tol = Tol::witness();
    let template = vec![
        Step::Start(Point2::new(0.0, 0.0)),
        Step::LineTo(Target::Point(Point2::new(0.01, 0.0))),
        Step::LineTo(Target::Point(Point2::new(0.01, 0.01))),
    ];
    let drawn = preview(
        SketchPlane::xy(),
        std::slice::from_ref(&template),
        tol,
        CHORD,
    )
    .expect("an unfinished chain still draws what it has");
    assert_eq!(drawn.loops.len(), 1);
    assert!(
        matches!(
            drawn.loops[0].as_ref().expect("drawn").end,
            LoopEnd::Unfinished(Some(_))
        ),
        "the chain has no closing verb, and the preview says so",
    );
    assert!(drawn.has_unfinished_chain());
    // The authored vertices, and ONLY those: the polyline is the legs
    // the person wrote.
    assert_eq!(
        drawn.loops[0].as_ref().expect("drawn").points,
        vec![[0.0, 0.0], [0.01, 0.0], [0.01, 0.01]],
    );
    // An unfinished chain is not a profile, so there is no validation
    // verdict to report about it.
    assert!(drawn.invalid.is_none(), "{:?}", drawn.invalid);

    let (loop_, error, unfinished) = held(&template, tol);
    assert_eq!(
        (loop_, error.raised_at(), unfinished),
        (0, template.len(), true)
    );
}

/// A profile of the one loop `template`, which the door takes: the loop
/// and the refusal evaluation gives it, and whether it is unfinished.
fn held(template: &[Step<f64>], tol: Tol) -> (u32, pncad::profile::ReplayError<f64>, bool) {
    let mut session = session(tol);
    let out = session.perform(SessionOp::AddProfile {
        loops: vec![shape(template).into()],
    });
    assert!(
        out.refusal.is_none(),
        "the door takes it: {:?}",
        out.refusal
    );
    let profile = out.made.expect("the op makes the profile");
    session.pump();
    let (_, ev) = session.landed_pair().expect("landed");
    match ev.node_error(profile).map(|e| &e.kind) {
        Some(pncad::document::NodeErrorKind::ProfileReplay { loop_, error, .. }) => {
            (*loop_, error.clone(), ev.unfinished(profile))
        }
        other => panic!("evaluation refuses the loop, got {other:?}"),
    }
}

/// **A chain with no side ended yet draws nothing and reports the
/// ORIGINAL refusal.**
///
/// `at` then `angle` binds a position and a direction over a plain
/// point: a side with a start and no end, so no leg. The refusal a
/// reader gets is the end-of-program one naming that tip, about the
/// program they wrote, never one about a step nobody authored. With legs
/// before such a tip, the legs are drawn and the same refusal is said
/// beside them (the profile pane's rows).
#[test]
fn an_unclosable_chain_reports_the_refusal_for_the_program_that_was_written() {
    let tol = Tol::witness();
    let template = vec![Step::Start(Point2::new(0.0, 0.0)), Step::Angle(0.0)];
    let refusal = preview(
        SketchPlane::xy(),
        std::slice::from_ref(&template),
        tol,
        CHORD,
    )
    .expect_err("nothing before the tip draws");
    assert!(
        matches!(
            refusal,
            PreviewError::Transition {
                loop_: 0,
                step: 2,
                state: TipState::DirectedPlain,
                verb: None,
                after: Some(Verb::Angle),
                read: ReadAs::Loops,
            }
        ),
        "{refusal}",
    );
}

/// **A preview that replays but does not validate still draws.**
///
/// Two loops that cross are geometry a person needs to LOOK at to see
/// what is wrong with them, so the refusal rides beside the picture
/// rather than replacing it. The commit door admits the edit, and the
/// profile refuses at evaluation (`[recipe.doors]`).
#[test]
fn an_invalid_profile_is_drawn_with_its_refusal_beside_it() {
    let tol = Tol::witness();
    let overlapping = vec![
        vec![Step::Circle {
            centre: Point2::from_array([0.0, 0.0]),
            radius: 0.01,
        }],
        vec![Step::Circle {
            centre: Point2::from_array([0.015, 0.0]),
            radius: 0.01,
        }],
    ];
    let drawn = preview(SketchPlane::xy(), &overlapping, tol, CHORD).expect("both loops replay");
    assert_eq!(drawn.loops.len(), 2, "both are drawn");
    assert!(
        drawn.invalid.is_some(),
        "two crossing loops are not a profile",
    );

    let mut session = session(tol);
    let out = session.perform(SessionOp::AddProfile {
        loops: overlapping
            .iter()
            .map(|steps| shape(steps).into())
            .collect(),
    });
    assert!(
        out.refusal.is_none(),
        "the door reads no value: {:?}",
        out.refusal
    );
    let [profile] = out.minted.as_slice() else {
        panic!("one profile minted: {:?}", out.minted)
    };
    let ev = editor_core::test_support::evaluate::<f64>(
        session.committed_doc(),
        None,
        &pncad::document::CancelToken::new(),
        &pncad::document::EvalOptions::default(),
        tol,
    );
    assert!(
        ev.node_error(*profile).is_some(),
        "the crossing refuses at evaluation"
    );
}

/// **Every verb lowers, at every arc mode and every target form.**
///
/// The census the form's vocabulary deserves, keyed on the KERNEL's
/// own lists: each verb the transition table declares is taken at the
/// step the form starts it as (`sketch::fresh_step`) and put through
/// the door that mints its `Expr` slots, so a starting step the lift
/// refuses — a placeholder that is not a finite literal, a
/// complete-loop verb filed as a chain step — is caught here rather
/// than at somebody's first click. The same goes for each arc mode
/// inside `arc_to` and each target form inside `line_to` and a bulge
/// arc. The WALK is not the subject: each step is lowered alone and is
/// not asked to be a legal chain. Which DIMENSION each argument is
/// minted at is the lift's own table, and
/// `a_path_authored_in_millimetres_remembers_its_notation` below is the
/// row that reads it back.
#[test]
fn every_authoring_verb_lowers_to_its_recorded_step() {
    let mut steps: Vec<Step<f64>> = sketch::offered_verbs()
        .map(|&verb| sketch::fresh_step(verb))
        .collect();
    steps.extend(
        ArcMode::ALL
            .iter()
            .map(|&mode| Step::ArcTo(sketch::fresh_arc(mode))),
    );
    for &kind in TargetKind::ALL {
        steps.push(Step::LineTo(sketch::fresh_target(kind)));
        steps.push(Step::ArcTo(ArcData::Bulge {
            target: sketch::fresh_target(kind),
            b: 0.5,
        }));
    }
    for step in steps {
        let verb = step.verb();
        let program = shape(&[step]);
        // A verb the lift misfiles is caught as a count: the complete-
        // loop verbs become their own program forms, and every other
        // verb one step of a chain.
        match (verb, &program) {
            (Verb::Circle, LoopProgram::Circle { .. })
            | (Verb::CircleSplit, LoopProgram::CircleSplit { .. })
            | (Verb::Ellipse, LoopProgram::Ellipse { .. })
            | (Verb::Rectangle, LoopProgram::Rectangle { .. }) => {}
            (_, LoopProgram::Chain(lowered)) => assert_eq!(lowered.len(), 1, "{verb}"),
            (verb, program) => panic!("{verb} lowered to {program:?}"),
        }
    }
}

/// **A path takes the form's notation at every argument that has
/// one**: its lengths remember millimetres and its angles degrees, and
/// a dimensionless argument is written as any dimensionless literal
/// is, because it has one spelling.
///
/// The notation is written over whatever arguments the lifted program
/// reports holding, so a row that only read one length would not
/// notice an angle left canonical, or a bulge given a unit.
#[test]
fn a_path_authored_in_millimetres_remembers_its_notation() {
    let mm = Notation {
        length: pncad::quantity::MM,
        angle: pncad::quantity::DEG,
    };
    let path = vec![
        Step::Start(Point2::new(0.0, 0.001)),
        Step::Angle(0.5),
        Step::Toward { dx: 1.0, dy: 0.0 },
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(0.01, 0.0)),
            b: 0.5,
        }),
    ];
    let LoopProgram::Chain(lowered) =
        sketch::path_program(&path, mm, &|_, _| None).expect("finite literals")
    else {
        panic!("a chain lowers to a chain");
    };
    let written = |expr: &pncad::document::Formula| expr.display_unit().map(|unit| unit.symbol());
    let [
        ProgramStep::Start([x, y]),
        ProgramStep::Angle(theta),
        ProgramStep::Toward { dx, dy },
        ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: ProgramTarget::Point([tx, ty]),
            b,
        }),
    ] = lowered.as_slice()
    else {
        panic!("the steps lower one for one: {lowered:?}");
    };
    for length in [x, y, tx, ty] {
        assert_eq!(written(length), Some("mm"));
    }
    assert_eq!(written(theta), Some("deg"));
    // A dimensionless argument is written the one way a dimensionless
    // literal is, whatever the form's notation says.
    let plain = common::scl(1.0);
    for scalar in [dx, dy, b] {
        assert_eq!(written(scalar), written(&plain));
    }
}

/// **The form's starting step for every verb is the verb it was asked
/// for.** `sketch::fresh_step` is exhaustive on `Verb`, which holds
/// that every verb HAS a starting step; this holds that each one is
/// the right verb's, which a match arm copied from its neighbour would
/// break while still compiling.
#[test]
fn every_verbs_starting_step_names_that_verb() {
    for &verb in sketch::offered_verbs() {
        assert_eq!(sketch::fresh_step(verb).verb(), verb);
    }
    for &mode in ArcMode::ALL {
        assert_eq!(sketch::fresh_arc(mode).mode(), mode);
    }
    for &kind in TargetKind::ALL {
        assert_eq!(sketch::fresh_target(kind).kind(), kind);
    }
}

/// **The declared straight continuation and the declared seam arrival
/// author through the form** — the two things it could not say while
/// it held a copy of the kernel's step rather than the step itself.
///
/// A square whose left side is cut at its midpoint and continued with
/// `.tangent().line_to`, and whose entry sits mid-way along the bottom side,
/// so the closing leg arrives continuing the side the entry leaves
/// along: a TANGENT seam, which is refused unless the target declares
/// it.
#[test]
fn a_declared_continuation_and_the_declared_arrival_author_through_the_door() {
    let tol = Tol::witness();
    let steps = vec![
        Step::Start(Point2::new(0.005, 0.0)),
        Step::LineTo(Target::Point(Point2::new(0.01, 0.0))),
        Step::LineTo(Target::Point(Point2::new(0.01, 0.01))),
        Step::LineTo(Target::Point(Point2::new(0.0, 0.01))),
        Step::LineTo(Target::Point(Point2::new(0.0, 0.005))),
        Step::Tangent,
        Step::LineTo(Target::Point(Point2::new(0.0, 0.0))),
        Step::LineTo(Target::StartArriving),
    ];
    let drawn = preview(SketchPlane::xy(), std::slice::from_ref(&steps), tol, CHORD)
        .expect("the declared seam previews");
    assert!(drawn.invalid.is_none(), "{:?}", drawn.invalid);
    assert!(drawn.loops[0].as_ref().expect("drawn").end.closes());

    // The same seam UNDECLARED is the refusal whose sentence names the
    // declaration — the one a person using this form now can act on —
    // carried by the loop it cut short, which draws every step before
    // the refused close.
    let mut undeclared = steps.clone();
    undeclared[7] = Step::LineTo(Target::Start);
    let cut = preview(SketchPlane::xy(), &[undeclared], tol, CHORD)
        .expect("the steps before an undeclared seam still draw");
    let refusal = cut.loops[0]
        .as_ref()
        .expect("drawn")
        .end
        .refusal()
        .expect("an undeclared tangent seam is refused");
    assert!(
        matches!(
            refusal,
            PreviewError::Geometry { step: 7, rendered, .. } if rendered.to_string().contains("arrives_tangent")
        ),
        "{refusal}",
    );
    let before: Vec<[f64; 2]> = cut.loops[0]
        .as_ref()
        .expect("drawn")
        .vertices
        .iter()
        .map(|&at| cut.loops[0].as_ref().expect("drawn").points[at])
        .collect();
    // Through the continuation: the drawn tip is where the refused
    // close leaves from.
    assert_eq!(
        before,
        [
            [0.005, 0.0],
            [0.01, 0.0],
            [0.01, 0.01],
            [0.0, 0.01],
            [0.0, 0.005],
            [0.0, 0.0]
        ],
        "the vertices of every step before the refused close"
    );

    let mut session = session(tol);
    session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![shape(&steps).into()],
        },
    );
}

/// **A fillet refused steps after it is pointed at by its own step.**
/// The fillet at step 2 is built, and its arc, half ε long, is refused
/// where the close at step 8 re-reads its stored form: the preview and
/// the document's evaluation both name step 2, whose radius the recourse edits, and say
/// that step 8 raised it.
#[test]
fn a_fillet_refused_at_the_close_names_its_own_step_at_the_preview_and_the_door() {
    let tol = Tol::witness();
    let theta = 1e-3;
    let steps = vec![
        Step::Start(Point2::new(0.0, 0.0)),
        Step::Angle(0.0),
        Step::Fillet {
            radius: 0.5 * tol.eps() / theta,
        },
        Step::At(Point2::new(4.0 + 3.0 * theta.cos(), 3.0 * theta.sin())),
        Step::Angle(theta),
        Step::Line(1.0),
        Step::LineTo(Target::Point(Point2::new(8.0, 2.0))),
        Step::LineTo(Target::Point(Point2::new(4.0, 3.0))),
        Step::LineTo(Target::Start),
    ];
    // Every prefix that would draw holds the fillet, so none draws.
    let refusal = preview(SketchPlane::xy(), std::slice::from_ref(&steps), tol, CHORD)
        .expect_err("the flattened fillet is refused");
    assert!(
        matches!(
            &refusal,
            PreviewError::Geometry { loop_: 0, step: 2, kind: PathErrorKind::FilletArcFlattenedInStorage, read: ReadAs::Loops, rendered }
                if rendered.to_string().starts_with(
                    "step 2's fillet, not stored at the close: "
                )
        ),
        "{refusal}",
    );
    // The sentence opens on the step it names, so the preview's own
    // prefix does not name it again.
    assert!(
        refusal
            .to_string()
            .starts_with("loop 0: step 2's fillet, not stored at the close: "),
        "{refusal}"
    );

    // The document lands the profile and its evaluation refuses it,
    // as its row draws it.
    let mut session = session(tol);
    let node = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![shape(&steps).into()],
        },
    );
    session.pump();
    let evaluation = session.evaluation().expect("a result landed");
    let (Err(NodeStanding::Failed { .. }), Some(error)) =
        (evaluation.usable(node), evaluation.node_error(node))
    else {
        panic!("the evaluation reports the profile as failed");
    };
    let said = error.to_string();
    assert!(
        said.contains("profile loop 0 refused at step 2's fillet, not stored at the close: "),
        "the document files it at the fillet too: {said}",
    );
}

/// **The lattice, not the form, decides where a verb is offered** —
/// and the kernel's complete-loop verbs are offered only where a loop
/// can begin.
#[test]
fn a_complete_loop_verb_is_admitted_only_at_the_entry() {
    let tol = Tol::witness();
    let circle = sketch::fresh_step(Verb::Circle);
    let entry = sketch::tip_state_at(&[circle], 0, tol);
    assert_eq!(entry, Some(TipState::Entry));
    assert!(admits_at(entry, Verb::Circle).is_ok());
    let chain = [sketch::fresh_step(Verb::Start), circle];
    let state = sketch::tip_state_at(&chain, 1, tol);
    assert_eq!(
        admits_at(state, Verb::Circle),
        Err(TipState::PlainPoint),
        "a circle cannot follow a verb",
    );
}

/// **An arc-spec verb is offered wherever its row is, and lands in a
/// form its row takes.** The combo used to judge `arc_to` by one fixed
/// starting spec — `Radius`, which no `arc_to` row admits — so it was
/// greyed at every tip. At a leg end (an `arc_to(End)`'s end, the
/// middle of a `B`) it is offered and starts self-aiming; over a
/// bound direction it starts endpoint-free; and either way the chain
/// it lands in replays without a lattice refusal at that step.
#[test]
fn an_arc_spec_verb_starts_in_a_form_its_row_takes() {
    let tol = Tol::witness();
    let leg_end = vec![
        Step::Start(Point2::new(0.0, 0.0)),
        Step::Angle(0.0),
        Step::ArcTo(ArcData::End {
            target: Target::Point(Point2::new(0.0, 0.01)),
        }),
    ];
    let directed = vec![Step::Start(Point2::new(0.0, 0.0)), Step::Angle(0.0)];
    let at_a_leg_end = [Verb::ArcTo, Verb::ArcFillet, Verb::ArcFilletArc];
    let along_a_direction = [
        Verb::ArcTo,
        Verb::FilletArc,
        Verb::ArcFillet,
        Verb::ArcFilletArc,
    ];
    for (prefix, want, verbs) in [
        (&leg_end, TipState::DirectedPoint, &at_a_leg_end[..]),
        (&directed, TipState::DirectedPlain, &along_a_direction[..]),
    ] {
        let at = prefix.len();
        let state = sketch::tip_state_at(prefix, at, tol);
        assert_eq!(state, Some(want));
        for &verb in verbs {
            assert!(admits_at(state, verb).is_ok(), "{verb} at {want:?}");
            let mut chain = prefix.clone();
            chain.push(sketch::fresh_step_at(verb, state));
            let refused = pncad::profile::replay(&chain, tol).err().filter(|e| {
                e.step() == at
                    && matches!(e.kind, ReplayErrorKind::Transition { verb: Some(_), .. })
            });
            assert!(refused.is_none(), "{verb} at {want:?}: {refused:?}");
        }
    }
    let Step::ArcTo(spec) = sketch::fresh_step_at(Verb::ArcTo, Some(TipState::DirectedPoint))
    else {
        unreachable!("fresh_step_at names the verb it was asked for");
    };
    assert_eq!(spec.mode(), ArcMode::Bulge);
    let Step::ArcTo(spec) = sketch::fresh_step_at(Verb::ArcTo, Some(TipState::DirectedPlain))
    else {
        unreachable!("fresh_step_at names the verb it was asked for");
    };
    assert_eq!(spec.mode(), ArcMode::Sweep);
}

/// A non-finite field refuses at the lowering, before anything is
/// replayed — the literal constructors' one door, and the only thing
/// this layer judges.
#[test]
fn a_non_finite_field_refuses_at_the_lowering() {
    let template = vec![Step::Start(Point2::new(f64::NAN, 0.0))];
    let refusal = preview(
        SketchPlane::xy(),
        std::slice::from_ref(&template),
        Tol::witness(),
        CHORD,
    )
    .expect_err("NaN is not a coordinate");
    assert!(matches!(refusal, PreviewError::Lowering(_)), "{refusal}",);
}

/// **An arc whose radius is not a number refuses, rather than being
/// drawn at coordinates that are not numbers.**
///
/// A bulge of `1e-320` is a finite literal — `Formula::literal` accepts
/// it, and `widgets::named_field` is an ordinary field a person types
/// it into — so nothing upstream of the flattener has a reason to
/// refuse. What it makes is `theta = 4e-320`, `sin(theta/2)` of the
/// same order, and a radius of `inf`; every point along such an arc is
/// `±inf` or a `NaN`. `arc_points` answers `None` for it and
/// `sketch::flatten` turns that into this refusal.
///
/// **The two-vertex version of this loop never gets here**, which is
/// worth the sentence because it is the shape the defect was first
/// written down in: an arc straight across a chord and a closing leg
/// back makes the seam reverse onto itself, and the driver refuses it
/// as an undeclared cusp two steps earlier. It takes a third vertex
/// for the arc to reach the flattener at all.
#[test]
fn an_arc_whose_radius_is_not_a_number_refuses_at_the_preview() {
    let tol = Tol::witness();
    let template = vec![
        Step::Start(Point2::new(0.0, 0.0)),
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(0.01, 0.0)),
            b: 1.0e-320,
        }),
        Step::LineTo(Target::Point(Point2::new(0.005, 0.01))),
        Step::LineTo(Target::Start),
    ];
    let refusal = preview(
        SketchPlane::xy(),
        core::slice::from_ref(&template),
        tol,
        CHORD,
    )
    .expect_err("an arc of infinite radius has no drawable shape");
    assert!(
        matches!(
            refusal,
            PreviewError::Unflattenable {
                loop_: 0,
                vertex: 0,
                ..
            }
        ),
        "{refusal}",
    );
}

/// **An arc whose CENTRE overflows refuses too, and it is a different
/// arm from the row above.**
///
/// Here the radius is an ordinary finite number — about `5e306` for
/// this chord — so `arc_points` answers `Some(256)` and refuses
/// nothing. What is not a number is the centre: the chord's own
/// midpoint is `(1.6e308 + 1.5e308) / 2`, which overflows on its way
/// to a value that would have been representable, and the arc's
/// points are all `centre + radius·(cos, sin)`.
///
/// So `radius` does not carry the whole frame. It carries the
/// apothem — `apothem = ±radius·cos(θ/2)` — but not the midpoint the
/// apothem is measured from, and this row is the population that
/// distinction produces.
///
/// **The path door refuses it first.** At `f64` the door reads every
/// arc it builds back against what was authored before it stores it,
/// and this arc's reads, taken about a centre that is not a point, are
/// not numbers, so the read-back escalates and the chain never reaches
/// the flattener. The row pins that refusal.
#[test]
fn an_arc_whose_centre_overflows_refuses_at_the_preview() {
    let tol = Tol::witness();
    let template = vec![
        Step::Start(Point2::new(1.6e308, 0.0)),
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(1.5e308, 0.0)),
            b: 1.0,
        }),
        Step::LineTo(Target::Point(Point2::new(1.55e308, 1.0e307))),
        Step::LineTo(Target::Start),
    ];
    let refusal = preview(
        SketchPlane::xy(),
        core::slice::from_ref(&template),
        tol,
        CHORD,
    )
    .expect_err("an arc about a centre that is not a point has no drawable shape");
    assert!(
        matches!(
            refusal,
            PreviewError::Geometry {
                loop_: 0,
                kind: PathErrorKind::Escalated,
                ..
            }
        ) && refusal.to_string().contains("nearer the origin"),
        "{refusal}",
    );
}

/// **The refusal is a refusal and not a shortened loop**, which is
/// what `flatten`'s own doc claims and what nothing else here would
/// notice. Skipping the segment instead would leave `preview`
/// answering `Ok` with a loop drawn along a leg its author never
/// wrote — a straight chord standing in for an arc — and every row
/// above would stay green through it.
#[test]
fn an_undrawable_arc_is_refused_and_not_skipped() {
    let tol = Tol::witness();
    let template = vec![
        Step::Start(Point2::new(0.0, 0.0)),
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(0.01, 0.0)),
            b: 1.0e-320,
        }),
        Step::LineTo(Target::Point(Point2::new(0.005, 0.01))),
        Step::LineTo(Target::Start),
    ];
    let drawn = preview(
        SketchPlane::xy(),
        core::slice::from_ref(&template),
        tol,
        CHORD,
    );
    assert!(
        drawn.is_err(),
        "the preview drew a loop whose arc it could not flatten",
    );
}

/// The refusal renders as a sentence naming the loop, the vertex and
/// what has no answer — the vocabulary the other preview refusals use,
/// so a form showing this one shows the same kind of thing it shows
/// for an ill-typed walk.
#[test]
fn an_undrawable_arcs_refusal_says_which_vertex_and_why() {
    let refusal = PreviewError::Unflattenable {
        loop_: 2,
        vertex: 7,
        read: sketch::ReadAs::Loops,
    };
    let sentence = refusal.to_string();
    assert!(sentence.contains("loop 2"), "{sentence}");
    assert!(sentence.contains("vertex 7"), "{sentence}");
    assert!(sentence.contains("not a number"), "{sentence}");
}

/// **A vertex the replay put past the top of the exponent range
/// refuses, and no arc is involved anywhere.**
///
/// Every literal here is a finite number and the chain has no bulge
/// at all: `At` at `1e308`, a direction, and a leg of `1e308` along
/// it, whose far end is the sum of the two. `replay` accepts it and
/// hands back a loop whose second vertex is at `inf`.
///
/// That is the population the arc guards cannot reach — they are
/// under a `bulge == 0.0` `continue`, so a polygon passes all of them
/// without ever being asked — and what the flattener used to do with
/// it was emit the point and report success. The vertex the refusal
/// names is the one whose own position is not a place, which is `1`
/// and not the `0` both arc rows name.
#[test]
fn a_vertex_past_the_exponent_range_refuses_at_the_preview() {
    let tol = Tol::witness();
    let template = vec![
        Step::Start(Point2::new(1.0e308, 0.0)),
        Step::Toward { dx: 1.0, dy: 0.0 },
        Step::Line(1.0e308),
        Step::LineTo(Target::Point(Point2::new(0.0, 1.0e307))),
        Step::LineTo(Target::Start),
    ];
    let refusal = preview(
        SketchPlane::xy(),
        core::slice::from_ref(&template),
        tol,
        CHORD,
    )
    .expect_err("a vertex that is not a place has no drawable loop around it");
    assert!(
        matches!(
            refusal,
            PreviewError::Unflattenable {
                loop_: 0,
                vertex: 1,
                ..
            }
        ),
        "{refusal}",
    );
}

/// **An arc whose frame is finite and whose far side is not refuses
/// too — a third arm, and the one a frame check cannot see.**
///
/// The two rows above refuse on the frame: a radius that is not a
/// number, a centre that is not a point. Here all four frame values
/// are ordinary — radius about `5.05e307`, centre about
/// `(1.29e308, 0)`, a finite sweep and start — and the arc is major
/// enough to carry its own far side past the top of the range, so
/// nine of the 256 points it draws are at `inf`.
///
/// A guard on the frame is therefore not a guard on the points, which
/// is what makes this the population rather than a fourth instance:
/// the question is asked where a coordinate is MINTED.
///
/// **The path door refuses it first.** At `f64` the door reads the arc
/// back against what was authored before it stores it, at a magnitude
/// of about `1e308` m that no read survives, so the chain refuses
/// there, loudly, and never reaches the flattener. The row pins that
/// refusal.
#[test]
fn an_arcs_far_side_past_the_range_refuses_though_its_frame_is_finite() {
    let tol = Tol::witness();
    let template = vec![
        Step::Start(Point2::new(8.0e307, -1.0e307)),
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(8.0e307, 1.0e307)),
            b: 10.0,
        }),
        Step::LineTo(Target::Point(Point2::new(0.0, 0.0))),
        Step::LineTo(Target::Start),
    ];
    let refusal = preview(
        SketchPlane::xy(),
        core::slice::from_ref(&template),
        tol,
        CHORD,
    )
    .expect_err("an arc whose far side is not a place has no drawable shape");
    assert!(
        matches!(
            refusal,
            PreviewError::Geometry {
                loop_: 0,
                kind: PathErrorKind::ArcMissBelowSceneResolution | PathErrorKind::Escalated,
                ..
            }
        ) && refusal.to_string().contains("nearer the origin"),
        "{refusal}",
    );
}

/// **A leg whose separation overflows gets no heading, and the legs
/// beside it still get theirs.**
///
/// `sketch::heading` answers `Option<[f64; 2]>`, so the type says a
/// unit vector or none. The loop here is drawn — every vertex is an
/// ordinary finite number, and `preview` hands back all three — but
/// the diagonal's `dx` and `dy` are each `1.4e308`, and their `hypot`
/// is the one value in this arithmetic that overflows. An infinite
/// length is greater than zero, so the old guard let it through and
/// each component divided by it came back `0.0`.
///
/// Both halves are asserted, because neither says anything alone: a
/// float-valued door that answered its refusal for everything would
/// pass the first, and one that answered a vector for everything
/// would pass the second. The vertex that overflows is the ONLY one
/// that refuses, and the other two answer vectors of length one.
#[test]
fn a_leg_whose_separation_overflows_gets_no_heading() {
    let tol = Tol::witness();
    let template = vec![
        Step::Start(Point2::new(-7.0e307, -7.0e307)),
        Step::LineTo(Target::Point(Point2::new(7.0e307, 7.0e307))),
        Step::LineTo(Target::Point(Point2::new(0.0, 7.0e307))),
        Step::LineTo(Target::Start),
    ];
    let drawn = preview(
        SketchPlane::xy(),
        core::slice::from_ref(&template),
        tol,
        CHORD,
    )
    .expect("a loop of finite vertices draws");
    let polyline = drawn.loops[0].as_ref().expect("drawn");
    let points = &polyline.points;
    assert_eq!(points.len(), 3, "{points:?}");
    assert_eq!(
        sketch::heading(points, 0, polyline.end.closes()),
        None,
        "a separation of 1.4e308 in each axis answered a heading",
    );
    for at in [1, 2] {
        let [dx, dy] = sketch::heading(points, at, polyline.end.closes())
            .unwrap_or_else(|| panic!("vertex {at} of a drawn loop has a heading"));
        let length = dx.hypot(dy);
        assert!(
            (length - 1.0).abs() < 1.0e-12,
            "vertex {at} answered [{dx}, {dy}], of length {length}",
        );
    }
}

/// **A vertex whose Y is past the range refuses, and its X is an
/// ordinary number** — which is the only row here that separates the
/// two coordinates.
///
/// `drawable` asks both, and every other fixture in this file carries
/// its non-finite value in `x`: the vertex row's `inf` is `(inf, 0)`
/// and the arc row's first bad point is `[inf, -4.6e306]`, so
/// weakening the predicate to `point[0].is_finite()` alone leaves the
/// whole viewer suite green. Measured, not supposed: 637 rows passed
/// under exactly that mutation. This is the row that reds it.
#[test]
fn a_vertexs_second_coordinate_is_asked_the_question_too() {
    let tol = Tol::witness();
    let template = vec![
        Step::Start(Point2::new(0.0, 1.0e308)),
        Step::Toward { dx: 0.0, dy: 1.0 },
        Step::Line(1.0e308),
        Step::LineTo(Target::Point(Point2::new(1.0e307, 0.0))),
        Step::LineTo(Target::Start),
    ];
    let refusal = preview(
        SketchPlane::xy(),
        core::slice::from_ref(&template),
        tol,
        CHORD,
    )
    .expect_err("a vertex whose ordinate is not a number has no drawable loop around it");
    assert!(
        matches!(
            refusal,
            PreviewError::Unflattenable {
                loop_: 0,
                vertex: 1,
                ..
            }
        ),
        "{refusal}",
    );
}

/// **A millimetre arc at `1.6e308` refuses at the door, as a scene
/// that cannot resolve it.**
///
/// Two vertices a millimetre apart at `1.6e308`, bulge `0.5`: the
/// lowering stores a carrier whose centre is finite (its chord
/// midpoint is `a + (b − a)/2`, which does not overflow). The
/// coordinates there round at ~1e292 m against a `6.25e-4` m radius,
/// so at `f64` the door's read of the arc's landing on its end vertex
/// misses by more than the band at a magnitude whose rounding is far
/// past it, and the chain refuses `ArcMissBelowSceneResolution`, with
/// its recourse, rather than drawing an arc nothing can place.
#[test]
fn a_far_millimetre_arc_refuses_at_the_door() {
    let tol = Tol::witness();
    let template = vec![
        Step::Start(Point2::new(1.6e308, 0.0)),
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(1.6e308, 1.0e-3)),
            b: 0.5,
        }),
        Step::LineTo(Target::Point(Point2::new(1.0e307, 5.0e-4))),
        Step::LineTo(Target::Start),
    ];
    let refusal = preview(
        SketchPlane::xy(),
        core::slice::from_ref(&template),
        tol,
        COARSE_CHORD,
    )
    .expect_err("an arc the scene cannot resolve refuses at the door");
    assert!(
        matches!(
            refusal,
            PreviewError::Geometry {
                loop_: 0,
                kind: PathErrorKind::ArcMissBelowSceneResolution,
                ..
            }
        ) && refusal.to_string().contains("nearer the origin"),
        "{refusal}",
    );
}

/// **Recording the dimensionless row on a scalar argument changes
/// nothing a document holds**: a path whose bulge `sketch::path_program` now records `""` on lowers to the
/// program the old recording (lengths and angles only) lowered to,
/// saves to the same bytes, loads back equal, and its scalar fields are
/// written alike before and after the round trip.
#[cfg(feature = "app")]
#[test]
fn a_scalar_arguments_recorded_row_leaves_the_lowering_the_save_and_the_field_alone() {
    use pncad::document::{Dimension, RecordedNotation};
    use viewer::app::FieldWriting;
    let tol = Tol::witness();
    let mm = Notation {
        length: pncad::quantity::MM,
        angle: pncad::quantity::DEG,
    };
    let path = vec![
        Step::Start(Point2::new(0.0, 0.0)),
        Step::LineTo(Target::Point(Point2::new(0.01, 0.0))),
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(0.01, 0.01)),
            b: 0.3,
        }),
        Step::LineTo(Target::Start),
    ];
    let now = sketch::path_program(&path, mm, &|_, _| None).expect("finite literals");
    let lifted = LoopProgram::from_recorded(&path).expect("a program");
    let mut old = RecordedNotation::new();
    for (step, arg) in lifted.step_args() {
        match arg.dimension() {
            Dimension::Length => old.set(step, arg, mm.length.def()),
            Dimension::Angle => old.set(step, arg, mm.angle.def()),
            Dimension::Scalar | Dimension::Count => Ok(()),
        }
        .expect("a unit of the role's own quantity");
    }
    let was = LoopProgram::from_recorded_with_notation(&path, &old).expect("lowers");
    assert_eq!(now, was, "the lowering is the old one");

    let saved = |program: LoopProgram<pncad::document::Formula>| {
        let mut session = session(tol);
        session_insert(
            &mut session,
            SessionOp::AddProfile {
                loops: vec![program.into()],
            },
        );
        let doc = session.committed_doc().clone();
        (pncad::document::save(&doc, tol).expect("saves"), doc)
    };
    let (now_text, now_doc) = saved(now.clone());
    let (was_text, _) = saved(was);
    assert_eq!(now_text, was_text, "the saved bytes are the old ones");
    let loaded = pncad::document::load(&now_text, tol).expect("loads");
    assert!(loaded == now_doc, "and load back as written");

    // The field a scalar argument is drawn in: from the editor's draft
    // (no unit noted) and from the committed literal (its own unit),
    // before and after the round trip.
    let LoopProgram::Chain(steps) = &now else {
        panic!("a chain")
    };
    let ProgramStep::ArcTo(ProgramArcData::Bulge { b: dx, .. }) = &steps[2] else {
        panic!("a bulge step: {steps:?}")
    };
    let drafted = FieldWriting::of(Dimension::Scalar, None, mm);
    let committed = FieldWriting::of(Dimension::Scalar, dx.display_unit(), mm);
    assert_eq!(drafted, committed, "draft and literal are written alike");
    assert_eq!(drafted.unit.map(|unit| unit.symbol()), Some(""));
    assert_eq!(drafted.tick, 0.01, "a scalar's tick, unscaled");
}
