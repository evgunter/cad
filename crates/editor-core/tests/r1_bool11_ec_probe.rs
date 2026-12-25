//! A declared straight continuation, `.tangent().line_to(t)`, lifts from
//! the kernel's record into a document's program, to a point and to the
//! start.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::Formula;
use editor_core::{LoopProgram, ProgramStep, ProgramTarget};
use geom_core::{Point2, Tol};
use profile::{Open, Start};

/// Both continuations, the interior point target and the closer, arrive
/// in the document program as `Tangent` then `LineTo`.
#[test]
fn r1_lifting_door_lifts_a_declared_continuation() {
    use std::f64::consts::FRAC_PI_2;
    let t = Tol::witness();
    let closed = Open
        .at(Point2::new(0.0, 0.0))
        .angle(0.0, t)
        .unwrap()
        .line(1.0, t)
        .unwrap()
        .tangent()
        .line_to(Point2::new(2.0, 0.0), t)
        .unwrap()
        .turn(FRAC_PI_2, t)
        .unwrap()
        .line(2.0, t)
        .unwrap()
        .turn(FRAC_PI_2, t)
        .unwrap()
        .line(2.0, t)
        .unwrap()
        .turn(FRAC_PI_2, t)
        .unwrap()
        .line(1.0, t)
        .unwrap()
        .tangent()
        .line_to(Start, t)
        .unwrap();
    let prog = LoopProgram::from_recorded(&closed.program)
        .expect("a declared continuation has a document spelling");
    let LoopProgram::Chain(steps) = &prog else {
        panic!("a chain program: {prog:?}")
    };
    let arms: Vec<&ProgramStep<Formula>> = steps
        .windows(2)
        .filter(|w| matches!(w, [ProgramStep::Tangent, ProgramStep::LineTo(_)]))
        .map(|w| &w[1])
        .collect();
    assert_eq!(arms.len(), 2, "{steps:?}");
    assert!(matches!(
        arms[0],
        ProgramStep::LineTo(ProgramTarget::Point(_))
    ));
    assert!(matches!(arms[1], ProgramStep::LineTo(ProgramTarget::Start)));
}

/// And the `Start` arm alone lifts too (the closer, with no interior
/// point target).
#[test]
fn r1_lifting_door_lifts_the_closer_too() {
    use std::f64::consts::FRAC_PI_2;
    let t = Tol::witness();
    let closed = Open
        .at(Point2::new(0.0, 0.0))
        .angle(0.0, t)
        .unwrap()
        .line(1.0, t)
        .unwrap()
        .turn(FRAC_PI_2, t)
        .unwrap()
        .line(1.0, t)
        .unwrap()
        .turn(FRAC_PI_2, t)
        .unwrap()
        .line(1.0, t)
        .unwrap()
        .turn(FRAC_PI_2, t)
        .unwrap()
        .line(0.5, t)
        .unwrap()
        .tangent()
        .line_to(Start, t)
        .unwrap();
    let prog = LoopProgram::from_recorded(&closed.program).expect("the closer has a spelling");
    let LoopProgram::Chain(steps) = &prog else {
        panic!("a chain program: {prog:?}")
    };
    assert!(
        matches!(
            steps.as_slice(),
            [
                ..,
                ProgramStep::Tangent,
                ProgramStep::LineTo(ProgramTarget::Start)
            ]
        ),
        "{steps:?}"
    );
}
