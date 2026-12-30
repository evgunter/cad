//! **A flat cut across a joint of two rods moves out as well as in.** Each
//! loop that the rods cross on is parted by the flat, and the arc left on the
//! body ends on it. The edge stores the whole loop, so a corner that the flat
//! carries outward goes on along it past the edge's old end, and one carried
//! in and out again comes back to where one move would have put it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::FRAC_PI_2;

use geom_core::{Point2, Tol, Vec3};
use sweep::test_support::rod_joint::{
    RodJoint, arcs, cut_flat, cut_notch, cut_past, off_volume, push_flat, push_plane, same_spans,
};
use sweep::test_support::{finished, prism_at};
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
        let on =
            push_flat(&moved, 0.1 + d, 0.15, tol).unwrap_or_else(|e| panic!("{what}, on: {e:?}"));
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

/// Past the foot of its loops the flat meets no root: the way down an arc
/// goes round the foot and up through the old plane, and the refusal says so
/// with the distance.
#[test]
fn a_flat_moved_past_its_loops_feet_says_that_their_arcs_come_back() {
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
        let got = push_plane(&body, (Vec3::unit_y(), 0.1), d, tol);
        assert!(
            matches!(got, Err(ReplaceFaceError::ReanchorCollapse { offset, .. }) if offset == d),
            "by {d}: {got:?}"
        );
    }
}

/// **A plain rod's flat goes from any height to any other.** Near the rod's
/// top or foot its corner's circle hardly slopes against the flat, and a
/// Newton step there can land whole turns away from the root beside it.
#[test]
fn a_plain_rods_flat_moves_to_any_height() {
    let tol = Tol::witness();
    let ends = vec![(Point2::new(-1.0, 0.0), 1.0), (Point2::new(1.0, 0.0), 1.0)];
    let rod = finished("the rod", prism_at(ends, -4.0, 8.0, tol), tol);
    let under = |y: f64| 8.0 * (FRAC_PI_2 + y.asin() + y * (1.0 - y * y).sqrt());
    for from in [-0.8, 0.4999, 0.99] {
        let body = cut_flat(&rod, from, tol).expect("the flat is cut");
        for to in [-0.9, -0.5, 0.1, 0.7, 0.75, 0.8, 0.95] {
            let moved = push_flat(&body, from, to - from, tol)
                .unwrap_or_else(|e| panic!("{from} to {to}: {e:?}"));
            let (off, slack) = off_volume(&moved, under(to), tol);
            assert!(
                off <= slack,
                "{from} to {to}: off by {off:e} over {slack:e}"
            );
        }
    }
}

/// **A slanted cut moves by a hair as it does by more.** Its edges are arcs
/// of ellipses, up to nearly four times as long as the rod is wide here, and a
/// bound on one that is loose by more than the move put the moved edge
/// outside the ball it was read over. The rod under the cut is as long, on
/// average, as its axis is.
#[test]
fn a_plain_rods_slanted_cut_moves_by_a_hair() {
    let tol = Tol::witness();
    let ends = vec![(Point2::new(-1.0, 0.0), 1.0), (Point2::new(1.0, 0.0), 1.0)];
    let rod = finished("the rod", prism_at(ends, -4.0, 8.0, tol), tol);
    let h = 0.1;
    for lean in [0.3_f64, 1.0, 1.3] {
        for round in [0.0_f64, 1.1] {
            let n = Vec3::new(
                lean.sin() * round.cos(),
                lean.sin() * round.sin(),
                lean.cos(),
            );
            let body = cut_past(&rod, (n, h), tol).expect("the rod is cut");
            for d in [4e-4, -4e-4, 0.02, -0.02] {
                let what = format!("leaning {lean}, {round} round, by {d}");
                let moved =
                    push_plane(&body, (n, h), d, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let want = std::f64::consts::PI * (4.0 + (h + d) / lean.cos());
                let (off, slack) = off_volume(&moved, want, tol);
                assert!(off <= slack, "{what}: {off:e} off, slack {slack:e}");
            }
        }
    }
}

/// **A tilted flat across a joint of two rods moves by a hair**, to the
/// volume that cutting the joint afresh leaves.
#[test]
fn a_tilted_flat_across_a_joint_moves_by_a_hair() {
    let tol = Tol::witness();
    let (n, h, d) = (Vec3::new(-0.11, -0.97, -0.21).normalize(), 0.27, 0.003);
    let whole = SQUARE.whole(tol).expect("the rods join");
    let cut = |h| cut_past(&whole, (n, h), tol).expect("the joint is cut");
    let moved = push_plane(&cut(h), (n, h), d, tol).unwrap_or_else(|e| panic!("{e:?}"));
    let afresh =
        topo::mass_properties(&cut(h + d), tol, topo::test_support::pinned_resolution(tol))
            .expect("the cut joint measures")
            .enclosure;
    let (off, slack) = off_volume(&moved, afresh.volume, tol);
    let slack = slack + afresh.volume_pad;
    assert!(off <= slack, "{off:e} off, slack {slack:e}");
}

/// **An edge between two cuts is used up where its two corners pass**, though
/// a cut afresh there has as many edges: the short one on the thicker rod is
/// gone, and one on the thinner is in its place. A second cut's line on the
/// flat leaves it by the thicker rod's side, close by the corner where the
/// rods' outlines meet, and by the closed forms goes over that corner where
/// the flat has risen by 0.0729.
#[test]
fn a_flats_short_edge_is_used_up_where_the_second_cut_passes_its_corner() {
    let tol = Tol::witness();
    let flat = -0.431_712_501_280_232_9;
    let n = Vec3::new(
        -0.164_939_855_192_352_05,
        -0.277_565_467_288_309,
        0.946_441_892_319_939_8,
    );
    let second = (n, 0.275_231_503_246_391_5);
    let edges = |body: &AtRestBody<f64>| body.edges().count();
    let whole = SQUARE.whole(tol).expect("the rods join");
    let body = |top| {
        let under = cut_flat(&whole, top, tol).expect("the flat is cut");
        cut_past(&under, second, tol).expect("the second cut is made")
    };
    let first = body(flat);
    let short_of_it = push_flat(&first, flat, 0.07, tol).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(edges(&short_of_it), edges(&first), "by 0.07");
    assert_eq!(edges(&body(flat + 0.076)), edges(&first), "cut afresh");
    let past_it = push_flat(&first, flat, 0.076, tol);
    assert!(
        matches!(past_it, Err(ReplaceFaceError::MovedCornersPass { .. })),
        "by 0.076: {past_it:?}"
    );
}
