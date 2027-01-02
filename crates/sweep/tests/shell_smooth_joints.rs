//! **A turned body whose outline is of lines and arcs shells**, whether its
//! pieces run smoothly into each other, whichever way the rounding of the
//! joint falls, or meet at an angle: an arc into a line, level, upright or
//! slanted, and an arc into an arc, bending with it or against it. So
//! does a prism with such a joint.
//!
//! At such a joint the two moved surfaces are tangent, and a corner solve
//! that asks how steeply they cross reads the root of a rounding, some 1e-8
//! at a metre, which falls on either side of the band by chance. So each
//! row walks many outlines, and one that shells by luck does not carry it.
//!
//! Two pieces that meet at an angle cross again elsewhere, near by where the
//! angle is small, and the cavity's corner is the one crossing and not the
//! other.
//!
//! Every body's volume is checked against the outline moved in by the wall,
//! and so is each corner of its cavity
//! (`sweep::test_support::turned_outline`): near a touch a corner on the
//! wrong side of the tangent point leaves the volume the same to second
//! order.
//! Neither reads anything of the kernel's: a corner at an angle is followed
//! in small steps, each to the crossing nearest the last.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Real, Tol, Vec2, WorkAllowance};
use sweep::test_support::turned_outline::{
    Outline, Piece, WALL, against_a_side, arc_into_arc, arc_into_line, has_corners, lens,
    moved_together, shells, volume_of,
};
use sweep::{ExtrudeSide, Extrusion};
use topo::{ReplaceFaceError, ShellError};

#[test]
fn an_arc_that_runs_into_a_line_shells() {
    for outline in arc_into_line(0.0) {
        shells(&outline, None, (1e-11, 1e-12), Tol::witness());
    }
}

#[test]
fn an_arc_that_runs_into_an_arc_shells() {
    for outline in arc_into_arc(0.0) {
        shells(&outline, None, (1e-11, 1e-12), Tol::witness());
    }
}

/// A rim whose radius the wall all but uses up leaves the cavity a rim of
/// the remainder.
#[test]
fn a_smooth_rim_that_the_wall_all_but_uses_up_shells() {
    for rest in [1e-1, 1e-2, 1e-3] {
        let r = WALL * (1.0 + rest);
        for lean in [70.0_f64, 90.0] {
            let rim = Outline::floor(1.4).arc(r, lean.to_radians());
            shells(&rim.line(0.4).top(), None, (1e-11, 1e-12), Tol::witness());
        }
    }
}

/// A wedge's sides move too, and its corners at a smooth joint stand where
/// the moved joint meets them.
#[test]
fn a_wedge_of_a_smooth_outline_shells() {
    let some = |all: Vec<Outline>| all.into_iter().step_by(4);
    for outline in some(arc_into_line(0.0)).chain(some(arc_into_arc(0.0))) {
        shells(&outline, Some(2.0), (1e-11, 1e-12), Tol::witness());
    }
}

/// **On both sides of the band.** A joint off smooth by less than `ε` is
/// smooth, and its body is right to `ε` over its surface. One 300 `ε` off
/// is a crease, though the gap between its line and its circle is still
/// within the band of a touch. Its cavity's corner is their crossing on the
/// old corner's side of the tangent point, some hundreds of `ε` from it, and
/// `has_corners` tells it from that point and from the other crossing. A crease leaves an upright side leaning by its angle, a cone whose
/// apex stands too far off for the revolve to build
/// (`work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md`),
/// so the creases are on sides that lean.
#[test]
fn a_joint_nearly_smooth_shells_on_both_sides_of_the_band() {
    let eps = Tol::witness().eps();
    let within = 1e-11 + 30.0 * eps;
    let smooth = [arc_into_line(0.3 * eps), arc_into_arc(0.3 * eps)].concat();
    for outline in smooth.iter().step_by(2) {
        shells(outline, None, (within, 1e-12 + 2.0 * eps), Tol::witness());
    }
    for lean in [70.0, 103.0] {
        for outline in against_a_side(300.0 * eps, lean) {
            shells(&outline, None, (within, 1e-12 + 0.01 * eps), Tol::witness());
        }
    }
}

/// **Two pieces that meet at an angle shell**, an arc into a line or into an
/// arc, the joint turning either way.
#[test]
fn pieces_that_meet_at_an_angle_shell() {
    for off in [0.2, -0.2, 0.05, -0.05] {
        let all = [arc_into_line(off), arc_into_arc(off)].concat();
        for outline in all.iter().step_by(3) {
            shells(outline, None, (1e-11, 1e-12), Tol::witness());
        }
    }
    for off in [0.6, -0.3] {
        // So wide an angle turns some of them down, onto their own floor or
        // to a top edge as sharp as a blade, whose sides the wall uses up.
        let tall = (arc_into_arc(off).into_iter())
            .filter(|outline| {
                let top = outline.pieces.len() - 1;
                let blade = outline.pieces[top - 1].heading(1.0).cos() > 0.9;
                outline.pieces[top].start()[1] > 0.3 && !blade
            })
            .collect::<Vec<_>>();
        assert!(tall.len() > 3, "FIXTURE: {} outlines at {off}", tall.len());
        for outline in tall.iter().step_by(3) {
            shells(outline, None, (1e-11, 1e-12), Tol::witness());
        }
    }
}

/// **A lens shells**: two spherical faces and the rim they cross in, blunt
/// and sharp, and a bowl, whose upper face bulges down.
#[test]
fn a_lens_shells() {
    for (under, over) in [(0.5, 0.5), (1.2, 0.4), (0.9, 1.3), (1.3, -0.4), (1.0, -0.2)] {
        shells(
            &lens([1.0, 0.0], under, over),
            None,
            (1e-11, 1e-12),
            Tol::witness(),
        );
    }
}

/// **A sharp corner of an arc bulging out and one bulging in shells at any
/// wall**, and so does its mirror image: a ball with a round dimple, and a
/// rim with a round trough in it. The outer arc shrinks as the inner grows,
/// so on the way they part where the one is asked to move before the other.
#[test]
fn a_dimple_and_a_trough_shell_under_a_thick_wall() {
    let (mut wedges, mut part) = (0, 0);
    for share in [0.1, 0.3, 0.45, 0.6, 0.7] {
        // The ball's radius, that the wall is this share of it.
        let r = WALL / share;
        let (rim, dimple) = (0.545 * r, 1.1135);
        let ball = PI - Real::asin(rim / r);
        let dimpled = lens([rim, 0.0], ball, -dimple);
        // Were the ball moved first, would it part from the dimple?
        let [Piece::Arc { c, .. }, Piece::Arc { c: d, r: q, .. }] = dimpled.pieces[..] else {
            panic!("FIXTURE: {dimpled:?}")
        };
        part += usize::from(r - WALL + q < d[1] - c[1]);
        shells(&dimpled, None, (1e-11, 1e-12), Tol::witness());
        let moved = dimpled.moved(&dimpled.walls(WALL, None));
        let rim = moved.expect("FIXTURE: a rim is left").pieces[1].start()[0];
        for turn in [2.0, 4.0] {
            // The wedge's own walls leave room as far off the axis as they
            // meet, or stand.
            let clear = WALL / Real::sin(f64::min(turn, PI) / 2.0);
            if rim > clear {
                shells(&dimpled, Some(turn), (1e-11, 1e-12), Tol::witness());
                wedges += 1;
            } else {
                let body = dimpled.turned(Some(turn), Tol::witness());
                let out = topo::shell(&body, WALL, Tol::witness(), WorkAllowance::ONE);
                assert!(out.is_err(), "{share}, {turn}: no room, and it shells");
            }
        }
    }
    assert_eq!((part, wedges), (2, 5), "FIXTURE: parting, wedges with room");
    let trough = Outline::floor(1.0)
        .arc(0.1, 2.618)
        .corner(FRAC_PI_2 * 3.0)
        .arc(0.03, -2.8)
        .top();
    let by = trough.walls(WALL, None);
    let parts = 0.1 - WALL + 0.03 < Vec2::new(0.02, 0.0866).norm();
    assert!(parts && trough.moved(&by).is_some(), "FIXTURE: {trough:?}");
    for turn in [None, Some(2.0), Some(4.0)] {
        shells(&trough, turn, (1e-11, 1e-12), Tol::witness());
    }
}

/// **Each wall moved by its own amount**, in or out, and one of them held:
/// the corner is still the crossing that keeps the old one's sense. Two
/// pieces that the moves part are refused.
#[test]
fn pieces_that_meet_at_an_angle_move_by_their_own_amounts() {
    let tol = Tol::witness();
    let ways: [fn(usize) -> f64; 5] = [
        |i| [0.010, 0.007, -0.003, 0.008][i % 4],
        |i| [-0.008, 0.003, 0.010, 0.001][i % 4],
        |i| if i == 1 { 0.0 } else { 0.01 },
        |i| if i == 2 { 0.0 } else { 0.01 },
        |_| -0.05,
    ];
    let all = [arc_into_line(0.2), arc_into_arc(0.2), arc_into_arc(-0.2)].concat();
    let lenses = [lens([1.0, 0.0], 0.9, 0.5), lens([1.0, 0.0], 1.3, -0.4)];
    let (mut built, mut parted) = (0, 0);
    for outline in all.iter().step_by(4).chain(&lenses) {
        let body = outline.turned(None, tol);
        for way in ways {
            let by: Vec<f64> = (0..outline.pieces.len()).map(way).collect();
            let moved = moved_together(&body, outline, &by, tol);
            let Some(want) = outline.moved(&by) else {
                assert!(
                    matches!(&moved, Err(ReplaceFaceError::TogetherAxialCorner { .. })),
                    "{outline:?} by {by:?}, whose pieces part"
                );
                parted += 1;
                continue;
            };
            built += 1;
            let moved = moved.unwrap_or_else(|e| panic!("{outline:?} by {by:?}: {e:?}"));
            has_corners(&moved, &want, |[x, y, z]| [x.hypot(z), y], 1e-12);
            let (got, pad) = volume_of(&moved, tol);
            let want = want.volume(|rho| PI * rho * rho, &[]);
            assert!(
                (got - want).abs() <= pad + 1e-11,
                "{outline:?} by {by:?}: {got}, {want}"
            );
        }
    }
    assert!(
        built > 40 && parted > 0,
        "FIXTURE: {built} built, {parted} parted"
    );
}

/// A wedge's sides move with its arcs.
#[test]
fn a_wedge_whose_arcs_meet_at_an_angle_shells() {
    for outline in arc_into_arc(0.2).iter().step_by(4) {
        shells(outline, Some(2.0), (1e-11, 1e-12), Tol::witness());
    }
}

/// **An arc that the wall uses up refuses**, as a face whose corners pass:
/// the arc between two others that lean in over it, whose ends the wall
/// carries past each other.
#[test]
fn an_arc_that_the_wall_uses_up_refuses() {
    let tol = Tol::witness();
    for (length, builds) in [(0.09, true), (0.03, false)] {
        // A short band bulging out by a hair between two sides, each
        // turned from it by 0.7.
        let r = 0.5;
        let outline = Outline::floor(1.0)
            .corner(FRAC_PI_2 - 0.7 - length / (2.0 * r))
            .line(0.4)
            .corner(FRAC_PI_2 - length / (2.0 * r))
            .arc(r, length / r)
            .corner(FRAC_PI_2 + 0.7 + length / (2.0 * r))
            .line(0.4)
            .top();
        let body = outline.turned(None, tol);
        let shelled = topo::shell(&body, WALL, tol, WorkAllowance::ONE);
        match shelled {
            Ok(_) => assert!(builds, "a band {length} long is used up"),
            Err(ShellError::Face { error, .. })
                if matches!(&*error, ReplaceFaceError::MovedCornersPass { .. }) =>
            {
                assert!(!builds, "a band {length} long is left: {error:?}");
            }
            Err(other) => panic!("a band {length} long: {other:?}"),
        }
    }
}

/// **A prism whose line runs into its arc a hair off tangent shells**, its
/// cavity's edge at the crossing beside the tangent point. The moved plane
/// and cylinder cross in two lines, and which is the edge is asked at the
/// corner's azimuth.
#[test]
fn a_plate_whose_line_runs_into_its_arc_a_hair_off_tangent_shells() {
    let tol = Tol::witness();
    const DEPTH: f64 = 0.5;
    let eps = tol.eps();
    // From a crease that the profile's own band barely tells from a touch;
    // and one whose gap is past the band, beneath a wall that all but uses
    // the arc up, so that the two crossings stand equally far, to the
    // band, from the corner that is moved.
    let creases = [1e2, 1e3, 1e4].map(|k| (0.5, k * eps));
    for (r, size) in creases.into_iter().chain([(0.06, (375.0 * eps).sqrt())]) {
        for off in [size, -size] {
            let plate = Outline::floor(1.4).off(off).corner(FRAC_PI_2).line(0.4);
            let plate = plate.arc(r, FRAC_PI_2).line(0.4);
            let plate = plate.corner(3.0 * FRAC_PI_2).line(0.2).top();
            let along = Extrusion::straight(DEPTH, ExtrudeSide::Along);
            let body = sweep::extrude(&plate.profile(tol), along, tol)
                .unwrap_or_else(|e| panic!("{off}: {e:?}"))
                .body;
            let shelled = topo::shell(&body, WALL, tol, WorkAllowance::ONE)
                .unwrap_or_else(|e| panic!("{off}: {e:?}"));
            let moved = (plate.moved(&plate.walls(WALL, None))).expect("the plate's pieces meet");
            // The gap places a crossing past the band of a touch, and as well
            // as it is known itself.
            let placed = r * size * size / 2.0 > eps;
            let within = 1e-12 + if placed { 1e-15 / size } else { 0.0 };
            has_corners(&shelled.body, &moved, |[x, y, _]| [x, y], within);
            let (got, pad) = volume_of(&shelled.body, tol);
            let want = plate.volume(|x| x, &[]) * DEPTH
                - moved.volume(|x| x - WALL, &[]) * (DEPTH - 2.0 * WALL);
            assert!(
                (got - want).abs() <= pad + 1e-11,
                "{off}: {got} against {want}"
            );
        }
    }
}
