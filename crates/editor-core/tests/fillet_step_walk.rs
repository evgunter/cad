//! **A `Fillet` chain is learnable from its refusals.** A newcomer
//! authoring R2's rounded pad (`m10_8_r2_probes_interval::pad`) writes
//! the steps a sketch would suggest and is refused; each refusal names
//! the steps its tip state takes, read off the transition table the
//! replay ran on, so the next attempt is the one the refusal named.
//! Once the steps are legal, a corner the legs mis-anchor names the
//! leg end to move.
//!
//! The walk below is the attempts in the order a newcomer makes them,
//! each held by the insert door a person uses, then read by the
//! program's own ladder at the document's values
//! (`ProfileProgram::pieces`, the replay evaluation runs), which
//! refuses the step order and the geometry.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{len, len2, scl};
use editor_core::{
    DocEdit, LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramRefusal, ProgramStep,
    ProgramTarget, apply,
};
use geom_core::Tol;
use profile::{TipState, Verb};

const W: f64 = 4.0e-3;
const H: f64 = 2.5e-3;
const R: f64 = 0.8e-3;

/// One chain held by the insert door, and its replay's answer at the
/// document's values: `Ok` when it builds, the typed refusal
/// otherwise.
fn insert(steps: Vec<ProgramStep<editor_core::Formula>>) -> Result<(), ProgramRefusal> {
    let doc = ProfileDoc::empty_derived("fillet_step_walk", Tol::witness());
    let applied = match apply(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Chain(steps).into()],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
        Tol::witness(),
    ) {
        Ok(applied) => applied,
        Err(refused) => panic!("the insert door judges no order of steps: {refused}"),
    };
    let id = applied.record.minted.expect("the insert mints the profile");
    let Some(Node::Profile(program)) = applied.doc.node(id) else {
        panic!("{id} is the profile inserted")
    };
    program
        .pieces(&applied.doc.var_env::<f64>(), Tol::witness())
        .map(|_| ())
}

fn pt(x: f64, y: f64) -> ProgramStep<editor_core::Formula> {
    ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]).into()))
}

fn fillet() -> ProgramStep<editor_core::Formula> {
    ProgramStep::Fillet(len(R))
}

fn on() -> ProgramStep<editor_core::Formula> {
    ProgramStep::Tangent
}

fn toward(dx: f64, dy: f64) -> ProgramStep<editor_core::Formula> {
    ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    }
}

fn far_end(x: f64, y: f64) -> ProgramStep<editor_core::Formula> {
    ProgramStep::FarEndTo([len(x), len(y)].into())
}

/// The sentence of a refusal the lattice admits and the geometry does
/// not.
fn geometry(attempt: &str, steps: Vec<ProgramStep<editor_core::Formula>>) -> String {
    match insert(steps) {
        Err(refusal @ ProgramRefusal::Geometry { .. }) => {
            let said = refusal.to_string();
            eprintln!("WALK {attempt}: {said}");
            said
        }
        other => panic!("{attempt}: expected a geometry refusal, got {other:?}"),
    }
}

/// The refusal's lattice coordinate and its sentence.
fn lattice(
    attempt: &str,
    steps: Vec<ProgramStep<editor_core::Formula>>,
) -> (u32, TipState, Option<Verb>, String) {
    match insert(steps) {
        Err(refusal @ ProgramRefusal::Transition { .. }) => {
            let ProgramRefusal::Transition {
                step, state, verb, ..
            } = refusal
            else {
                unreachable!()
            };
            let said = refusal.to_string();
            eprintln!("WALK {attempt}: {said}");
            (step, state, verb, said)
        }
        other => panic!("{attempt}: expected a lattice refusal, got {other:?}"),
    }
}

/// **The walk.** Each attempt is the previous one repaired the way its
/// refusal said; the last builds.
#[test]
fn each_refusal_on_the_way_to_a_fillet_names_what_its_state_takes() {
    // 0. The first leg with no start point. A chain cannot spell the
    //    complete-loop forms the entry also takes, so they are not
    //    offered.
    let (step, state, verb, said) = lattice("no start point", vec![pt(-W, H - 2.0 * R)]);
    assert_eq!(
        (step, state, verb),
        (0, TipState::Entry, Some(Verb::LineTo))
    );
    assert!(
        said.ends_with(
            "loop 0 refused at step 0: \"line to\" cannot be the first step. Recourse: start with \
             \"start at\", \"arc, then fillet corner\" or \"arc, fillet corner, arc\""
        ),
        "the entry names the chain's entry steps and no loop form: {said}"
    );

    // 1. A fillet straight after the start point: there is no incoming
    //    leg to round.
    let (step, state, verb, said) = lattice(
        "fillet at the start",
        vec![ProgramStep::Start([len(-W), len(0.0)].into()), fillet()],
    );
    assert_eq!(
        (step, state, verb),
        (1, TipState::PlainPoint, Some(Verb::Fillet))
    );
    assert!(
        said.ends_with(
            "loop 0 refused at step 1: \"fillet corner\" cannot come there. Recourse: write there \
             \"head at angle\", \"head toward\", \"line to\", \"arc\", \"ellipse arc to\", \"arc onto\", \
             \"arc, then fillet corner\" or \"arc, fillet corner, arc\""
        ),
        "the start point names the legs that may precede a fillet: {said}"
    );

    // 2. A leg, then the fillet: a leg's end holds no direction until a
    //    step writes one, and the fillet rounds the side it carries on.
    let (step, state, verb, said) = lattice(
        "fillet off a leg's end",
        vec![
            ProgramStep::Start([len(-W), len(0.0)].into()),
            pt(-W, H - 2.0 * R),
            fillet(),
        ],
    );
    assert_eq!(
        (step, state, verb),
        (2, TipState::DirectedPoint, Some(Verb::Fillet))
    );
    assert!(
        said.contains("\"continue smoothly\""),
        "a leg's end names the step that carries it on: {said}"
    );

    // 3. The leg carried on into the fillet, then the next leg as a
    //    point target: the fillet opened its arrival side, which a
    //    point target does not fill.
    let (step, state, verb, said) = lattice(
        "line_to after the fillet",
        vec![
            ProgramStep::Start([len(-W), len(0.0)].into()),
            pt(-W, H - 2.0 * R),
            on(),
            fillet(),
            pt(W - 2.0 * R, H),
        ],
    );
    assert_eq!((step, state, verb), (4, TipState::Open, Some(Verb::LineTo)));
    assert!(
        said.ends_with(
            "loop 0 refused at step 4: \"line to\" cannot come there. Recourse: write there \
             \"anchor side at\", \"head at angle\", \"head toward\" or \"close with the fillet\""
        ),
        "the fillet's arrival side names its directors, anchor and seam close: {said}"
    );

    // 4. The arrival's direction, then the leg by length: the arrival
    //    ends at an anchor, not after a run.
    let (step, state, verb, said) = lattice(
        "line after the arrival's direction",
        vec![
            ProgramStep::Start([len(-W), len(0.0)].into()),
            pt(-W, H - 2.0 * R),
            on(),
            fillet(),
            toward(1.0, 0.0),
            ProgramStep::Line(len(2.0 * (W - R))),
        ],
    );
    assert_eq!((step, state), (5, TipState::Angle));
    assert_eq!(verb, Some(Verb::Line));
    assert!(
        said.ends_with(
            "loop 0 refused at step 5: \"line of length\" cannot come there. Recourse: write there \
             \"anchor side at\" or \"end fillet side at\""
        ),
        "a bound arrival direction names the far-end anchor: {said}"
    );

    // 5. Closing with a point target back to the start after the last
    //    fillet.
    let (_, state, _, said) = lattice(
        "line_to Start after the last fillet",
        vec![
            ProgramStep::Start([len(-W), len(0.0)].into()),
            pt(-W, H - 2.0 * R),
            on(),
            fillet(),
            toward(1.0, 0.0),
            far_end(W - 2.0 * R, H),
            on(),
            fillet(),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    assert_eq!(state, TipState::Open);
    assert!(
        said.contains("\"close with the fillet\""),
        "the arrival side after a fillet names the seam close: {said}"
    );

    // 6. The chain left open after the last leg.
    let (_, state, verb, said) = lattice(
        "unclosed after the last fillet",
        vec![
            ProgramStep::Start([len(-W), len(0.0)].into()),
            pt(-W, H - 2.0 * R),
            on(),
            fillet(),
        ],
    );
    assert_eq!((state, verb), (TipState::Open, None));
    assert!(
        said.ends_with(
            "loop 0 is not closed yet: it stops after step 3. Recourse: make the last step \
             \"close with the fillet\""
        ),
        "an unclosed chain names how it closes: {said}"
    );

    // 7. The lattice satisfied, the first leg drawn to the pad's
    //    corner: the corner is where the carriers cross, so the leg
    //    into it has to stop short of it.
    let pad = |incoming_end: f64, arrival_end: f64| {
        let mut steps = vec![
            ProgramStep::Start([len(-W), len(0.0)].into()),
            pt(-W, incoming_end),
        ];
        steps.extend([on(), fillet(), toward(1.0, 0.0), far_end(arrival_end, H)]);
        steps.extend([on(), fillet(), toward(0.0, -1.0), far_end(W, -H + 2.0 * R)]);
        steps.extend([on(), fillet(), toward(-1.0, 0.0), far_end(-W + 2.0 * R, -H)]);
        steps.extend([on(), fillet(), ProgramStep::CloseTo]);
        steps
    };
    let said = geometry("incoming leg ends at its corner", pad(H, W - 2.0 * R));
    assert!(
        said.contains("this corner lies behind the incoming ray's start")
            && said.ends_with(
                "Recourse: start the incoming side short of the corner (end its leg, or move its \
                 start); a fillet's corner is where its carriers cross, never an authored point"
            ),
        "a leg ending at its corner names the leg's end as the lever: {said}"
    );

    // 8. The arrival anchored on the corner it leaves.
    let said = geometry("arrival anchored at its corner", pad(H - 2.0 * R, -W));
    assert!(
        said.contains("this corner does not lie behind the arrival side's anchor")
            && said.ends_with(
                "Recourse: anchor the arrival side beyond the corner, within half a turn on an \
                 arc; a fillet's corner is where its carriers cross, never an authored point"
            ),
        "an arrival anchored at its corner names its anchor as the lever: {said}"
    );

    // The pad as the refusals led to it.
    insert(pad(H - 2.0 * R, W - 2.0 * R)).expect("the pad the refusals led to builds");
}
