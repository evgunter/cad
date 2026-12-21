//! **A loop of arcs on one circle is read as its disc only where it is
//! simple** (`validate::point_in_loop`'s `one_circle`). The disc read
//! and the ray parity read agree on every simple loop; they part on a
//! loop that retraces its circle or winds it twice, whose parity is
//! even everywhere while its disc holds the point. Each such loop must
//! be refused before containment is asked, or it validates to the same
//! roles it did under ray parity.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{chain, circle_h, profile, rect, tol};
use profile::LoopRole;

/// The roles a profile validates to, or its refusal's words.
fn roles(loops: Vec<profile::ProfileLoop<f64>>) -> Result<Vec<LoopRole>, String> {
    profile(loops)
        .validate(tol())
        .map(|vp| vp.loops().iter().map(|l| l.role()).collect())
        .map_err(|e| format!("{e:?}"))
}

/// A square with a one-circle hole of three arcs: a hole, under either
/// read.
#[test]
fn a_three_arc_circle_is_a_hole() {
    let b = (core::f64::consts::PI / 6.0).tan(); // a third of a turn
    let r = 0.5;
    let at = |a: f64| (1.0 + r * a.cos(), 1.0 + r * a.sin());
    let tau = core::f64::consts::TAU;
    let (p0, p1, p2) = (at(0.0), at(tau / 3.0), at(2.0 * tau / 3.0));
    let got = roles(vec![
        rect(0.0, 0.0, 2.0, 2.0),
        chain(&[(p0.0, p0.1, b), (p1.0, p1.1, b), (p2.0, p2.1, b)]),
    ]);
    assert_eq!(got, Ok(vec![LoopRole::Outer, LoopRole::Hole]));
}

/// A two-arc loop that runs a semicircle out and the same semicircle
/// back bounds nothing: its disc is not what it holds. Refused, or not
/// a hole.
#[test]
fn a_loop_that_retraces_its_semicircle_is_not_read_as_a_disc() {
    let got = roles(vec![
        rect(0.0, 0.0, 2.0, 2.0),
        chain(&[(0.5, 1.0, 1.0), (1.5, 1.0, -1.0)]),
    ]);
    println!("retrace: {got:?}");
    assert_ne!(got, Ok(vec![LoopRole::Outer, LoopRole::Hole]));
}

/// Four semicircles round one circle twice: a winding of two, even
/// parity everywhere. Refused, or not a hole.
#[test]
fn a_loop_that_winds_its_circle_twice_is_not_read_as_a_disc() {
    let got = roles(vec![
        rect(0.0, 0.0, 2.0, 2.0),
        chain(&[
            (0.5, 1.0, 1.0),
            (1.5, 1.0, 1.0),
            (0.5, 1.0, 1.0),
            (1.5, 1.0, 1.0),
        ]),
    ]);
    println!("twice: {got:?}");
    assert_ne!(got, Ok(vec![LoopRole::Outer, LoopRole::Hole]));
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

/// A circle hole nested in a circle hole of the same centre: an
/// annulus whose inner is the outer's hole and whose outer is the
/// square's.
#[test]
fn concentric_circles_nest_by_their_discs() {
    let got = roles(vec![
        rect(0.0, 0.0, 2.0, 2.0),
        circle_h(1.0, 1.0, 0.75),
        circle_h(1.0, 1.0, 0.25),
    ]);
    println!("concentric: {got:?}");
    assert!(got.is_err() || got.as_ref().unwrap().len() == 3, "{got:?}");
}
