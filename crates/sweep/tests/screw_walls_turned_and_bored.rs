//! **A screw's walls cut by a cylinder about the axis** (`topo::boolean`):
//! a crest turned down, a hole drilled out, a die run down a thin blank, and
//! a plain shank on a thread's end. What each holds is known in closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use sweep::{ScrewSection, screw_sweep};
use topo::{AtRestBody, BooleanBody, BooleanError, PairRefusalSite};

use super::screw_walls_cut_square::{Pose, bar_volume, holds_walls, made, stands_walls};
use super::sections_swept_along_a_screw::{DEPTH, P, R, axis, m6_climb, outline, tol};

/// What one climb of the thread holds inside a bar of `radius` about its
/// axis, by Pappus: the section of [`super::sections_swept_along_a_screw::m6`]
/// clipped at that radius, between its root and its crest.
fn climb_within(radius: f64) -> f64 {
    let low = R - DEPTH;
    let clipped = 0.3125 * (R - radius) / DEPTH;
    let flank = PI * (0.3125 - clipped) * (radius * radius + radius * low + low * low) / 3.0;
    let flat = (0.125 + 2.0 * clipped) * radius * radius + 0.25 * low * low;
    P * (PI * flat + 2.0 * flank)
}

/// A tube about the axis, from `within` out past the crest.
fn ring(pose: &Pose, within: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
    let bore = pose.bar(within, (from - P, to + P));
    made("ring", || {
        topo::subtract(&pose.bar(4.0e-3, (from, to)), &bore, tol())
    })
    .body
}

/// The bodies of a thread of `turns` and a cylinder of `radius` between its
/// root and its crest, by `check`, which is told how many of the screw's
/// walls are left.
fn every_body(
    what: &str,
    pose: &Pose,
    start: (f64, f64),
    turns: f64,
    radius: f64,
    check: fn(&str, &BooleanBody<f64>, f64, usize),
) {
    let (len, over) = (turns * P, 0.6 * P);
    let thread = pose.thread(start, (0.0, len));
    let through = pose.bar(radius, (-over, len + over));
    let kept = turns * climb_within(radius);

    let turned = made(what, || topo::intersect(&thread, &through, tol()));
    check(&format!("{what}: turned"), &turned, kept, 3);

    let bored = made(what, || topo::subtract(&thread, &through, tol()));
    let ridge = turns * m6_climb() - kept;
    check(&format!("{what}: bored"), &bored, ridge, 3);

    let tap = pose.thread(start, (-over, len + over));
    let block = pose.bar(4.0e-3, (-0.3 * P, len + 0.3 * P));
    let die = made(what, || topo::subtract(&block, &tap, tol()));
    let blank = pose.bar(radius, (0.0, len));
    let cut = made(what, || topo::subtract(&blank, &die.body, tol()));
    check(&format!("{what}: blank less die"), &cut, kept, 3);

    joined(what, pose, start, turns, radius, check);
}

/// A plain shank of `radius` on the thread's end, by `check`.
fn joined(
    what: &str,
    pose: &Pose,
    start: (f64, f64),
    turns: f64,
    radius: f64,
    check: fn(&str, &BooleanBody<f64>, f64, usize),
) {
    let len = turns * P;
    let thread = pose.thread(start, (0.0, len));
    let shank = pose.bar(radius, (len, len + 1.0e-3));
    let bolt = made(what, || topo::union(&thread, &shank, tol()));
    let want = turns * m6_climb() + bar_volume(radius, 1.0e-3);
    check(&format!("{what}: shank"), &bolt, want, 4);
}

/// *Red where* a column's chord lands off the wall or the cylinder, or a
/// strut of the section is kept on the wrong side of the radius.
#[test]
fn a_thread_is_turned_bored_and_joined_between_root_and_crest() {
    let stands = stands_walls;
    every_body(
        "right",
        &Pose::upright(),
        (0.1 * P, 1.0),
        1.0,
        2.9e-3,
        stands,
    );
    every_body(
        "left",
        &Pose::leaning(),
        (0.7 * P, -1.0),
        2.0,
        2.6e-3,
        stands,
    );
}

/// *Red where* a shank a little wider or thinner than the crest or the root
/// is read as one that runs along it, or its rim is read against every turn
/// of a wall that it hardly parts from.
#[test]
fn a_shank_nearly_as_wide_as_the_crest_or_the_root_is_joined() {
    let hair = 2.0e-6;
    for (what, radius) in [
        ("under the crest", R - hair),
        ("over the crest", R + hair),
        ("under the root", R - DEPTH - hair),
        ("over the root", R - DEPTH + hair),
    ] {
        for (pose, hand, turns) in [(Pose::upright(), 1.0, 2.0), (Pose::leaning(), -1.0, 20.0)] {
            joined(what, &pose, (0.4 * P, hand), turns, radius, holds_walls);
        }
    }
}

/// Twenty turns, a shank joined at each of `angles` of the 24 about the turn,
/// and every body made at the `whole` one.
fn starts_at(angles: core::ops::Range<u8>, whole: u8) {
    for k in angles {
        let (pose, hand) = if k % 2 == 0 {
            (Pose::upright(), 1.0)
        } else {
            (Pose::leaning(), -1.0)
        };
        let start = (P * f64::from(k) / 24.0, hand);
        // From a hair under the crest to a hair over the root.
        let radius = R - DEPTH * (0.02 + 0.04 * f64::from(k));
        let what = format!("{k} of 24");
        if k == whole {
            every_body(&what, &pose, start, 20.0, radius, holds_walls);
        } else {
            joined(&what, &pose, start, 20.0, radius, holds_walls);
        }
    }
}

#[test]
fn twenty_turns_are_turned_at_any_angle_of_the_first_quarter() {
    starts_at(0..6, 5);
}

#[test]
fn twenty_turns_are_turned_at_any_angle_of_the_second_quarter() {
    starts_at(6..12, 8);
}

#[test]
fn twenty_turns_are_turned_at_any_angle_of_the_third_quarter() {
    starts_at(12..18, 15);
}

#[test]
fn twenty_turns_are_turned_at_any_angle_of_the_last_quarter() {
    starts_at(18..24, 22);
}

/// A radius whose column stands beside a knot of the section's, so that a cut
/// edge of the thread's end ends a hair past that knot.
#[test]
fn a_column_beside_a_knot_of_the_section_is_cut() {
    let pose = Pose::upright();
    let thread = pose.thread((0.1 * P, 1.0), (0.0, 2.0 * P));
    for off in [-1e-13, 0.0, 6e-13, 1e-12] {
        let radius = 2.729_367_061_5e-3 + off;
        let bored = made("beside", || {
            topo::subtract(&thread, &pose.bar(radius, (-P, 3.0 * P)), tol())
        });
        let want = 2.0 * (m6_climb() - climb_within(radius));
        holds_walls("beside", &bored, want, 3);
    }
}

/// A tool that ends inside the thread cuts it in rows as well, and a row
/// meets a column at a corner. The tool's end may be at the thread's own, a
/// hair from it, on a whole turn from it, or through the crest's start.
#[test]
fn a_cylinder_may_stop_anywhere_along_the_thread() {
    let hair = 1000.0 * tol().eps() / P;
    let (pose, len, radius) = (Pose::upright(), 2.0, 2.8e-3);
    let thread = pose.thread((0.1 * P, 1.0), (0.0, len * P));
    let (all, kept) = (m6_climb(), climb_within(radius));
    for (what, from) in [
        ("flush", 0.0),
        ("a hair in", hair),
        ("through the crest's start", 0.9),
        ("a hair before a turn", 1.0 - hair),
        ("a whole turn", 1.0),
        ("a hair before the end", 2.0 - hair),
    ] {
        // The tool runs out of the far end, where some of it is left.
        let (at, out) = (from * P, (len + 0.6) * P);
        let over = len - from;
        let around = ring(&pose, radius, (at, out));
        let turned = made(what, || topo::subtract(&thread, &around, tol()));
        let walls = turned_walls(&turned);
        let want = from * all + over * kept;
        stands_walls(&format!("{what}: turned"), &turned, want, walls);

        let bored = made(what, || {
            topo::subtract(&thread, &pose.bar(radius, (at, out)), tol())
        });
        let walls = turned_walls(&bored);
        let want = len * all - over * kept;
        stands_walls(&format!("{what}: bored"), &bored, want, walls);

        // A shank that reaches down into the thread.
        let bolt = made(what, || {
            topo::union(&thread, &pose.bar(radius, (at, out)), tol())
        });
        let walls = turned_walls(&bolt);
        let want = len * all + bar_volume(radius, out - at) - over * kept;
        stands_walls(&format!("{what}: shank"), &bolt, want, walls);
    }
}

/// How many walls of a screw a body has.
fn turned_walls(made: &BooleanBody<f64>) -> usize {
    (made.body.faces())
        .filter(|&(f, _)| made.body.face_surface(f).unwrap().screw().is_some())
        .count()
}

/// *Red where* a point straight out from the axis past the crest is read
/// against every turn, which no search budget covers on a long thread at a
/// tight tolerance, or where such a point is called outside though a face of
/// the body stands farther out: the thread, and the same thread tapped
/// through a block.
#[test]
fn a_point_beside_a_long_thread_is_read_past_its_turns() {
    use topo::SolidContainment::{In, Out};
    let turns = 20.0;
    let len = turns * P;
    let eps = tol().eps();
    let band = geom_core::Band::new(eps, 10.0 * eps).unwrap();
    for (pose, hand) in [(Pose::upright(), 1.0), (Pose::leaning(), -1.0)] {
        let start = (0.4 * P, hand);
        let thread = pose.thread(start, (0.0, len));
        let tap = pose.thread(start, (-0.6 * P, len + 0.6 * P));
        let block = pose.bar(4.0e-3, (0.0, len));
        let tapped = made("tapped", || topo::subtract(&block, &tap, tol()));
        let reads = |body: &AtRestBody<f64>, r: f64, h: f64| {
            let q = pose.o + pose.u * r + pose.w * h;
            topo::point_in_solid(body, q, band, tol())
        };
        // Beside the end's plane, in it, and between two turns.
        for h in [-0.3 * P, 0.0, 0.5 * P, 9.3 * P, len, len + 0.3 * P] {
            for r in [R + 2.0e-6, 1.05 * R, 1.3 * R] {
                assert_eq!(reads(&thread, r, h), Ok(Out), "{r} {h}");
            }
        }
        for h in [0.5 * P, 9.3 * P] {
            for r in [R + 2.0e-6, 1.05 * R, 1.3 * R] {
                match reads(&tapped.body, r, h) {
                    Ok(In) => {}
                    // A ray through that many turns ends undecided at a tight
                    // tolerance.
                    Err(topo::PointInSolidError::RayExhausted) if eps < 1.0e-10 => {}
                    other => panic!("{r} {h}: {other:?}"),
                }
            }
            assert_eq!(reads(&tapped.body, 4.1e-3, h), Ok(Out), "{h}");
        }
    }
}

/// A tool that ends at a knot of the wall's, one of which stands at every
/// twenty-fourth of a turn, or a hair past one, about an axis that leans.
#[test]
fn a_cylinder_may_stop_at_a_round_part_of_a_turn() {
    let (turns, radius, eps) = (2.0, 2.8e-3, tol().eps());
    let (all, kept) = (m6_climb(), climb_within(radius));
    for (what, pose, hand) in [
        ("upright", Pose::upright(), 1.0),
        ("leaning", Pose::leaning(), -1.0),
    ] {
        let start = (0.1 * P, hand);
        let thread = pose.thread(start, (0.0, turns * P));
        for (at, knot) in [6, 8, 12, 24, 36].into_iter().enumerate() {
            let from = f64::from(knot) / 24.0 + [0.0, 1.0, 10.0, 100.0][at % 4] * eps / P;
            let over = turns - from;
            let what = format!("{what}: {knot} of 24");
            let tool = pose.bar(radius, (from * P, (turns + 0.6) * P));
            let bored = made(&what, || topo::subtract(&thread, &tool, tol()));
            let want = turns * all - over * kept;
            holds_walls(&what, &bored, want, turned_walls(&bored));

            // A shank on a thread that ends at the knot.
            let short = pose.thread(start, (0.0, from * P));
            let shank = pose.bar(radius, (from * P, from * P + 1.0e-3));
            let bolt = made(&what, || topo::union(&short, &shank, tol()));
            let want = from * all + bar_volume(radius, 1.0e-3);
            holds_walls(&what, &bolt, want, 4);
        }
    }
}

/// What a thread and a bar through it share, what each has alone, and what
/// they hold together agree, either operand first.
#[test]
fn a_cylinder_and_a_thread_agree_either_way_round() {
    let (pose, turns, radius) = (Pose::leaning(), 1.4, 2.75e-3);
    let thread = pose.thread((0.3 * P, 1.0), (0.0, turns * P));
    let bar = pose.bar(radius, (-0.6 * P, (turns + 0.6) * P));
    let volume = |what: &str, made: &BooleanBody<f64>| {
        let measured = topo::test_support::pinned_resolution(tol());
        let got = topo::mass_properties(&made.body, tol(), measured).unwrap();
        assert!(got.enclosure.volume > 0.0, "{what}");
        got.enclosure.volume
    };
    let (a, b) = (turns * m6_climb(), bar_volume(radius, (turns + 1.2) * P));
    let both = turns * climb_within(radius);
    let near = |what: &str, got: f64, want: f64| {
        assert!(
            (got - want).abs() <= tol().eps() / R * (a + b),
            "{what}: {got:e}, {want:e}"
        );
    };
    for (what, first, second, alone) in [
        ("thread", &thread, &bar, a - both),
        ("bar", &bar, &thread, b - both),
    ] {
        let shared = made(what, || topo::intersect(first, second, tol()));
        let shared = volume(what, &shared);
        let joined = made(what, || topo::union(first, second, tol()));
        let joined = volume(what, &joined);
        let left = volume(what, &made(what, || topo::subtract(first, second, tol())));
        near(what, shared, both);
        near(what, left, alone);
        near(what, joined + shared, a + b);
    }
}

/// What a circle of radius `wire` about a point `about` from an axis holds
/// past `radius` from it, carried once round: `2π∫ r·2√(wire² − (r − about)²)`.
fn wire_past((about, wire): (f64, f64), radius: f64) -> f64 {
    let s = (radius - about) / wire;
    let (root, angle) = ((1.0 - s * s).sqrt(), s.acos());
    let area = wire * wire * (angle - s * root);
    let moment = 2.0 / 3.0 * wire.powi(3) * root.powi(3);
    2.0 * PI * (about * area + moment)
}

/// **A section that is round, in two walls**: a cylinder about the axis cuts
/// a coil's walls in columns, and one that only touches the coil along its
/// whole helix, at its widest or its narrowest, is refused by name.
#[test]
fn a_coil_of_round_wire_is_turned_and_not_grazed() {
    let (about, wire, climb) = (5.0e-3, 0.5e-3, 2.0 * P);
    for (what, pose, hand, turns) in [
        ("upright", Pose::upright(), 1.0, 1.0),
        ("leaning", Pose::leaning(), -1.0, 1.6),
    ] {
        let coil = pose.coil((about, wire), hand * climb, turns);
        let bar = |radius: f64| pose.bar(radius, (-P, turns * climb + P));
        let turn = PI * wire * wire * 2.0 * PI * about;
        for radius in [4.7e-3, 5.02e-3, 5.31e-3] {
            let what = format!("{what} at {radius:e}");
            let past = wire_past((about, wire), radius);
            let bored = made(&what, || topo::subtract(&coil, &bar(radius), tol()));
            holds_walls(&what, &bored, turns * past, turned_walls(&bored));
            let turned = made(&what, || topo::intersect(&coil, &bar(radius), tol()));
            let want = turns * (turn - past);
            holds_walls(&what, &turned, want, turned_walls(&turned));
        }
        for radius in [about + wire, about - wire] {
            let why = topo::subtract(&coil, &bar(radius), tol()).expect_err(&what);
            assert!(
                matches!(
                    why,
                    BooleanError::CurvedPairUnsupported {
                        site: PairRefusalSite::ScrewStand,
                        ..
                    }
                ),
                "{what} at {radius:e}: {why:?}"
            );
            assert!(why.to_string().contains("by a hundredth of its radius"));
            // The way through that it names.
            for by in [1.01, 0.99] {
                topo::subtract(&coil, &bar(by * radius), tol())
                    .unwrap_or_else(|e| panic!("{what} at {by} of {radius:e}: {e}"));
            }
        }
    }
}

/// **A bar on the end of a section that was drawn beside the axis**: the coil
/// ends in a plane square to the axis, as every screw does, so a bar whose
/// end is in that plane touches it there alone. One whose end is in the middle
/// of the coil's heights shares them, and cuts it.
#[test]
fn a_bar_on_a_coils_end_only_touches_it_there() {
    let (about, wire, climb) = (5.0e-3, 0.5e-3, 2.0 * P);
    let (pose, turns) = (Pose::leaning(), 1.0);
    let coil = pose.coil((about, wire), climb, turns);
    let turn = PI * wire * wire * 2.0 * PI * about;
    for part in [1.0, 0.9, 0.5] {
        let what = format!("from {part}");
        let from = part * turns * climb;
        let head = pose.bar(7.0e-3, (from, from + 4.0 * P));
        let joined = made(&what, || topo::union(&coil, &head, tol()));
        let want = part * turn + bar_volume(7.0e-3, 4.0 * P);
        holds_walls(&what, &joined, want, 2);
    }
}

/// **A square thread**, whose flanks run straight out from the axis: each is
/// cut by the cylinder at a right angle, all along it.
#[test]
fn a_square_thread_is_turned_bored_and_joined() {
    let (turns, radius, low) = (2.0, 2.8e-3, R - DEPTH);
    let at = |r: f64, h: f64| (r, (0.1 + h) * P);
    let across = outline(&[
        at(R, 0.0),
        at(R, 0.5),
        at(low, 0.5),
        at(low, 1.0),
        at(R, 1.0),
    ]);
    // Half of each climb is ridge, and half of it root.
    let within = |r: f64| turns * P * PI * 0.5 * (r * r + low * low);
    for (what, pose, hand) in [
        ("right", Pose::upright(), 1.0),
        ("left", Pose::leaning(), -1.0),
    ] {
        let section = ScrewSection::Around {
            outline: &across,
            plane: pose.along(0.0),
            axis: axis(0.0),
        };
        let thread = screw_sweep(section, hand * P, turns, tol()).unwrap().body;
        let bar = pose.bar(radius, (-P, (turns + 1.0) * P));
        let turned = made(what, || topo::intersect(&thread, &bar, tol()));
        holds_walls(what, &turned, within(radius), 3);
        let bored = made(what, || topo::subtract(&thread, &bar, tol()));
        holds_walls(what, &bored, within(R) - within(radius), 3);
        let shank = pose.bar(radius, (turns * P, (turns + 1.0) * P));
        let bolt = made(what, || topo::union(&thread, &shank, tol()));
        let want = within(R) + bar_volume(radius, P);
        holds_walls(what, &bolt, want, 4);
    }
}
