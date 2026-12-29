//! **A flat cut across a joint of two rods moves out as well as in.** Each
//! loop that the rods cross on is parted by the flat, and the arc left on the
//! body ends on it. The edge stores the whole loop, so a corner that the flat
//! carries outward goes on along it past the edge's old end, and one carried
//! in and out again comes back to where one move would have put it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use sweep::test_support::rod_joint::{
    RodJoint, arcs, cut_flat, cut_notch, off_volume, push_flat, push_plane, same_spans,
};
use topo::{AtRestBody, ReplaceFaceError};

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

/// Holds `body` to the volume of `joint` under `top`, to a closed mesh that
/// holds it too, and every arc of a loop to its loop.
fn is_the_joint_under(body: &AtRestBody<f64>, joint: RodJoint, top: f64, what: &str, tol: Tol) {
    let want = joint.volume_under(top);
    let (off, slack) = off_volume(body, want, tol);
    assert!(off <= slack, "{what}: {off:e} off {want}, slack {slack:e}");
    let fine = 1e-2;
    let mesh = mesh::tessellate(body, fine, tol).unwrap_or_else(|e| panic!("{what}: {e}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let area = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the body measures")
        .enclosure
        .surface_area;
    mesh::validate::check_volume(&mesh, want, area, fine)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let arcs = arcs(body);
    assert!(!arcs.is_empty(), "{what}: the joint has a loop");
    assert!(
        arcs.iter().all(|a| a.on_loop),
        "{what}: an arc of a loop stores a clamped net"
    );
}

fn moves_and_comes_back(joint: RodJoint, top: f64, moves: &[f64], tol: Tol) {
    let Some(body) = cut(joint, top, tol) else {
        return;
    };
    let of = loops(&body);
    let push = |body: &AtRestBody<f64>, from: f64, d: f64, what: &str| {
        let moved = push_flat(body, from, d, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        is_the_joint_under(&moved, joint, from + d, what, tol);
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
        let (twice, once) = (arcs(&twice), arcs(&once));
        let (_, same) = same_spans(&twice, &once, tol);
        assert!(same, "{what}: {twice:?} for {once:?}");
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
    assert!(loops(&body) < arcs(&body).len(), "a loop has two arcs");
    moves_and_comes_back(PROUD, 0.61, &[0.2, -0.4], tol);
}

/// A flat a thousandth under the loops' tops meets them at a shallow angle,
/// and there a corner goes thirty times as far along its loop as the flat
/// does up.
#[test]
fn a_flat_near_its_loops_tops_moves_out_and_in_and_out_again() {
    let tol = Tol::witness();
    moves_and_comes_back(SQUARE, 0.499, &[5e-4, -1e-3], tol);
}

/// **A corner that moves by less than ε goes nowhere**, so which way round its
/// loop it went is no question: the arcs keep their intervals, and the flat
/// moves on from there as from its first place.
#[test]
fn a_flat_moved_by_less_than_eps_keeps_its_arcs() {
    let tol = Tol::witness();
    let Some(body) = cut(SQUARE, 0.1, tol) else {
        return;
    };
    for share in [0.0, 0.3, -0.3, 0.5, -0.9] {
        let d = share * tol.eps();
        let what = format!("by {share} of eps");
        let moved = push_flat(&body, 0.1, d, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        is_the_joint_under(&moved, SQUARE, 0.1 + d, &what, tol);
        let spans = |b| arcs(b).into_iter().map(|a| a.span).collect::<Vec<_>>();
        assert_eq!(spans(&moved), spans(&body), "{what}: the arcs");
        let on = push_flat(&moved, 0.1, 0.15, tol).unwrap_or_else(|e| panic!("{what}, on: {e:?}"));
        is_the_joint_under(&on, SQUARE, 0.25 + d, &format!("{what}, and on"), tol);
    }
}

/// On a long loop a corner can go more than half a turn from its old arc's
/// middle, and the copy of its place nearest that middle is a turn away from
/// the one it went to.
#[test]
fn a_corner_goes_most_of_the_way_round_a_long_loop() {
    let tol = Tol::witness();
    let long = RodJoint {
        radius: 0.8,
        tilt: 1.0,
        lift: 0.1,
    };
    let Some(body) = cut(long, -0.69, tol) else {
        return;
    };
    let moved = push_flat(&body, -0.69, 1.58, tol).unwrap_or_else(|e| panic!("{e:?}"));
    is_the_joint_under(&moved, long, 0.89, "by 1.58", tol);
}

/// Past the top of its loops the flat meets the joint in one rod alone, and
/// no corner has a place there: none is named on the loop's other side.
#[test]
fn a_flat_moved_past_its_loops_tops_refuses() {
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
}

/// Past the foot of its loops the flat has used their arcs up.
#[test]
fn a_flat_moved_past_its_loops_feet_uses_their_arcs_up() {
    let tol = Tol::witness();
    let Some(body) = cut(SQUARE, 0.1, tol) else {
        return;
    };
    for d in [-0.65, -0.9] {
        let got = push_flat(&body, 0.1, d, tol);
        assert!(
            matches!(
                got,
                Err(ReplaceFaceError::CornerSection {
                    verdict: topo::CornerVerdict::ComesBack { offset },
                    ..
                }) if offset == d
            ),
            "in by {d}: {got:?}"
        );
    }
}

/// **An arc is used up where one corner slides past the other**, though each
/// has a place on the loop: one end of an arc beside a notch stands on the
/// notch's wall, which moves, and the other on a seam, which does not.
#[test]
fn a_notchs_wall_moved_past_a_seam_uses_an_arc_up() {
    let tol = Tol::witness();
    let whole = SQUARE.whole(tol).expect("the rods join");
    let body = cut_notch(&whole, (0.1, -0.3), tol).expect("the notch is cut");
    for d in [-0.11, -0.2] {
        let got = push_plane(&body, (geom_core::Vec3::unit_z(), -0.3), d, tol);
        assert!(
            matches!(got, Err(ReplaceFaceError::ReanchorCollapse { offset, .. }) if offset == d),
            "by {d}: {got:?}"
        );
    }
}
