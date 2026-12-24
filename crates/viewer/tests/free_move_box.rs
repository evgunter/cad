//! **Nothing is free-moved outside the session box** (IDENTITY DI5, Ev
//! on PR 7793), asked near the box's edge: a free circle whose arc
//! reaches a millimetre past the box is refused, and one a millimetre
//! inside is admitted. The circle's extreme in `y` is a point of an arc
//! and not one of its vertices, so the reach read is the arc's own.

#![allow(clippy::expect_used)]

use pncad::document::{Doc, RecipeNodeId};
use pncad::geom_core::Tol;
use pncad::tolerance::SESSION_BOX_EXTENT;
use viewer::display::DisplayFault;
use viewer::session::{DocSession, Refusal, SessionOp};

use crate::common;

/// The circle's radius, metres: large enough that an arc's flattening
/// sags past a millimetre-scale margin.
const RADIUS: f64 = 50.0;

/// How far past, or short of, the box the circle's top is put, metres.
const MARGIN: f64 = 1.0e-3;

fn free_circle(tol: Tol) -> (DocSession, RecipeNodeId) {
    let mut session = DocSession::inline(Doc::empty_derived("free-move-box", tol), tol);
    let made = session.perform(SessionOp::AddProfile {
        loops: vec![common::circle_at([0.0, 0.0], RADIUS)],
    });
    assert!(made.refusal.is_none(), "{:?}", made.refusal);
    session.pump();
    (session, made.made.expect("a profile"))
}

#[test]
fn a_free_circle_is_refused_a_millimetre_past_the_box_and_admitted_inside() {
    let tol = Tol::witness();
    let (mut session, circle) = free_circle(tol);
    let begun = session.perform(SessionOp::BeginFreeMove { node: circle });
    assert!(begun.refusal.is_none(), "{:?}", begun.refusal);
    let to = |top: f64| editor_core::test_support::shift([0.0, top - RADIUS, 0.0]);

    let past = session.perform(SessionOp::PreviewFreeMove {
        node: circle,
        frame: to(SESSION_BOX_EXTENT + MARGIN).into(),
    });
    assert!(
        matches!(
            &past.refusal,
            Some(Refusal::Display(DisplayFault::PastSessionBox { .. }))
        ),
        "the arc's top a millimetre past the box: {:?}",
        past.refusal
    );
    let inside = session.perform(SessionOp::PreviewFreeMove {
        node: circle,
        frame: to(SESSION_BOX_EXTENT - MARGIN).into(),
    });
    assert!(
        inside.refusal.is_none(),
        "the arc's top a millimetre inside the box: {:?}",
        inside.refusal
    );
    let committed = session.perform(SessionOp::CommitFreeMove { node: circle });
    assert!(committed.refusal.is_none(), "{:?}", committed.refusal);
}

/// **A free-move refused by a finding says the finding whole**, its ending
/// with it: the refusal is read at a door, and hands it the reading.
#[test]
fn a_free_moves_refusal_ends_as_its_finding_does() {
    use pncad::geom_brep::recourse::Reading;
    let findings = || {
        pncad::topo::NotFinished::for_tests(vec![pncad::topo::ValidationError::NegativeVolume {
            solid: pncad::topo::SolidKey::default(),
        }])
    };
    let own = findings().render(Reading::AtRest);
    assert!(own.contains(". There is no way through"), "{own}");
    for fault in [
        DisplayFault::PastSessionBox {
            findings: findings(),
        },
        DisplayFault::UnmovablePicture {
            findings: findings(),
        },
    ] {
        let said = Refusal::Display(fault).render(Reading::Build);
        assert!(said.ends_with(&own), "{said}");
    }
}
