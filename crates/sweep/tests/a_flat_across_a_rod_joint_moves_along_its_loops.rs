//! **A flat cut across a joint of two rods moves out as well as in.** Each
//! loop that the rods cross on is parted by the flat, and the arc left on the
//! body ends on it. The edge stores the whole loop, so a corner that the flat
//! carries outward goes on along it past the edge's old end, and one carried
//! in and out again comes back to where one move would have put it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use sweep::test_support::rod_joint::{RodJoint, cut_flat, push_flat};
use topo::{AtRestBody, ReplaceFaceError};

use crate::common::oracles::volume_slack;

/// Two loops, one on each side of the thicker rod.
const SQUARE: RodJoint = RodJoint {
    radius: 0.5,
    tilt: 0.0,
    lift: 0.0,
};

/// One long loop, which a seam of the second rod parts: the rod stands out
/// of the first's side.
const PROUD: RodJoint = RodJoint {
    radius: 0.8,
    tilt: 0.3,
    lift: 0.45,
};

/// `joint` cut flat at `top`, or `None` where the build stops on a reading in
/// the band, at an ε away from the default only.
fn cut(joint: RodJoint, top: f64, tol: Tol) -> Option<AtRestBody<f64>> {
    match joint
        .whole(tol)
        .and_then(|whole| cut_flat(&whole, top, tol))
    {
        Ok(body) => Some(body),
        Err(e) if e.escalated().is_some() && !(1e-10..1e-7).contains(&tol.eps()) => {
            test_utils::vacuity::stood_down(
                "the joint's build stops on a reading in the band at this ε",
                &format!("{joint:?} at {top}, at ε {:e}", tol.eps()),
            );
            None
        }
        Err(e) => panic!("{joint:?} at {top}: {e:?}"),
    }
}

/// The spans of the loops' arcs, in order, every one of them stored on its
/// loop.
fn arcs(body: &AtRestBody<f64>, what: &str) -> Vec<(f64, f64)> {
    let mut spans: Vec<_> = body
        .edge_views()
        .filter_map(|view| view.certified())
        .filter(|c| {
            let stored = c.stored_carrier().curve();
            assert!(
                !matches!(stored, geom::Curve3::Nurbs(_)),
                "{what}: an arc of a loop stores a clamped net"
            );
            matches!(stored, geom::Curve3::Periodic(_))
        })
        .map(geom_brep::EdgeCurve::params)
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    spans
}

/// How many loops `body`'s arcs are pieces of, by the statement that they
/// share.
fn loops(body: &AtRestBody<f64>) -> usize {
    let mut stated: Vec<&geom_brep::StatedCurve<f64>> = Vec::new();
    for curve in body.edge_views().filter_map(|view| view.certified()) {
        let c = curve.stored_carrier();
        if matches!(c.curve(), geom::Curve3::Periodic(_)) && !stated.iter().any(|s| s.states_as(c))
        {
            stated.push(c);
        }
    }
    stated.len()
}

/// Whether `body` has the volume of `joint` under `top`, and a closed mesh
/// that holds it.
fn holds_its_volume(body: &AtRestBody<f64>, joint: RodJoint, top: f64, what: &str, tol: Tol) {
    let got = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the body measures")
        .enclosure;
    let want = joint.volume_under(top);
    let slack = volume_slack(&got, want);
    assert!(
        (got.volume - want).abs() <= slack,
        "{what}: volume {} for {want}, slack {slack:e}",
        got.volume
    );
    let fine = 1e-2;
    let mesh = mesh::tessellate(body, fine, tol).unwrap_or_else(|e| panic!("{what}: {e}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    mesh::validate::check_volume(&mesh, want, got.surface_area, fine)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
}

fn moves_and_comes_back(joint: RodJoint, top: f64, moves: &[f64], tol: Tol) {
    let Some(body) = cut(joint, top, tol) else {
        return;
    };
    let of = loops(&body);
    let push = |body: &AtRestBody<f64>, from: f64, d: f64, what: &str| {
        let moved = push_flat(body, from, d, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        holds_its_volume(&moved, joint, from + d, what, tol);
        assert_eq!(loops(&moved), of, "{what}: arcs of one loop share it");
        moved
    };
    for &d in moves {
        let what = format!("{joint:?} at {top} by {d}");
        let there = push(&body, top, d, &what);
        // Back past the first place, against one move there.
        let past = -0.5 * d;
        let twice = push(&there, top + d, past - d, &format!("{what} and back"));
        let once = push(&body, top, past, &format!("{joint:?} at {top} by {past}"));
        let (twice, once) = (arcs(&twice, &what), arcs(&once, &what));
        assert!(!once.is_empty(), "{what}: the joint has a loop");
        assert_eq!(twice.len(), once.len(), "{what}: the arcs");
        for (a, b) in twice.iter().zip(&once) {
            let off = (a.0 - b.0).abs().max((a.1 - b.1).abs());
            assert!(
                off <= 100.0 * tol.eps().max(1e-9),
                "{what}: {a:?} for {b:?}"
            );
        }
    }
}

#[test]
fn two_loops_arcs_move_out_and_in_and_out_again() {
    let tol = Tol::witness();
    moves_and_comes_back(SQUARE, 0.1, &[0.15, 0.3, -0.3], tol);
}

#[test]
fn one_long_loops_arcs_move_out_and_in_and_out_again() {
    let tol = Tol::witness();
    let Some(body) = cut(PROUD, 0.61, tol) else {
        return;
    };
    assert!(
        loops(&body) < arcs(&body, "the joint").len(),
        "a loop has two arcs"
    );
    moves_and_comes_back(PROUD, 0.61, &[0.2, -0.4], tol);
}

/// A flat a thousandth under the loops' tops meets them at a shallow angle,
/// and there a corner goes thirty times as far along its loop as the flat
/// does up.
#[test]
fn a_flat_near_its_loops_tops_moves_out_and_in_and_out_again() {
    let tol = Tol::witness();
    moves_and_comes_back(SQUARE, 0.499, &[5e-4, -2e-3], tol);
}

/// Past the top of its loops the flat meets the joint in one rod alone, and
/// past their foot the arcs are used up: no corner has a place there, and none
/// is named on the loop's other side.
#[test]
fn a_flat_moved_off_its_loops_refuses() {
    let tol = Tol::witness();
    let Some(body) = cut(SQUARE, 0.1, tol) else {
        return;
    };
    for d in [0.45, 0.7] {
        let got = push_flat(&body, 0.1, d, tol);
        assert!(
            matches!(
                got,
                Err(ReplaceFaceError::CornerSection {
                    verdict: topo::CornerVerdict::NoRoot,
                    ..
                })
            ),
            "out by {d}: {got:?}"
        );
    }
    for d in [-0.65, -0.9] {
        let got = push_flat(&body, 0.1, d, tol);
        assert!(
            matches!(
                got,
                Err(ReplaceFaceError::ReanchorCollapse { .. }
                    | ReplaceFaceError::CornerSection {
                        verdict: topo::CornerVerdict::NoRoot,
                        ..
                    })
            ),
            "in by {d}: {got:?}"
        );
    }
}
