//! **A loop of arcs on one circle is read as its disc, and every other
//! loop by ray parity** (`validate::point_in_loop`'s `one_circle`): a
//! hole with a chord is no one-circle loop, and two concentric circles
//! nest. The loops that wind their circle twice or retrace it are
//! `circle_disc_containment_review.rs`'s.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{chain, circle_h, profile, rect, tol};
use profile::{LoopRole, ProfileError};

/// The roles a profile validates to, or its refusal's words.
fn roles(loops: Vec<profile::ProfileLoop<f64>>) -> Result<Vec<LoopRole>, String> {
    profile(loops)
        .validate(tol())
        .map(|vp| vp.loops().iter().map(|l| l.role()).collect())
        .map_err(|e| format!("{e:?}"))
}

/// Two holes on one circle's two halves, as separate loops with a
/// chord each, are not one-circle loops: read by parity as before.
#[test]
fn a_hole_with_a_chord_is_read_by_parity() {
    let got = roles(vec![
        rect(0.0, 0.0, 2.0, 2.0),
        chain(&[(0.5, 1.0, 1.0), (1.5, 1.0, 0.0)]),
    ]);
    assert_eq!(got, Ok(vec![LoopRole::Outer, LoopRole::Hole]));
}

/// A circle inside a circle inside a square is nested two deep: the
/// inner disc lies in the outer disc and in the square, so the profile
/// is refused at the inner circle by its depth.
#[test]
fn concentric_circles_nest_by_their_discs() {
    let refused = profile(vec![
        rect(0.0, 0.0, 2.0, 2.0),
        circle_h(1.0, 1.0, 0.75),
        circle_h(1.0, 1.0, 0.25),
    ])
    .validate(tol())
    .err();
    assert_eq!(
        refused,
        Some(ProfileError::NestingTooDeep {
            loop_index: 2,
            depth: 2,
        })
    );
}
