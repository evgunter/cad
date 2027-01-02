//! **A corner stands where its numbers fix it, however the pen got
//! there** (`profile`'s `path::pose`): it is the last number written for
//! each coordinate and the steps since, summed once. What the rows allow
//! beyond that is what rounds the steps themselves: a leg at its own
//! length, a swept arc at its radius, and a heading at each turn.
//!
//! The rows that draw many steps read their corners against the written
//! numbers, in closed form or summed without the rounding under test.
//!
//! The rows on arcs at the end hold what an endpoint-free arc's end owes
//! the circle it is stored on, since the end is not spelled from the
//! centre.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::path::program::{Step, pen};
use profile::path::{HasPos, NoAng, WithIncoming};
use profile::{
    ArcSide, AtX, AtY, ConstructedProfile, ConstructedSegment, CoordinateAxis, PartialPath,
    PathError, SketchPlane, Start, Sweep, start,
};

type LegEnd = PartialPath<f64, HasPos<WithIncoming>, NoAng>;

fn tol() -> Tol {
    Tol::witness()
}

/// The size of one step of `f64` at `x`.
fn ulp(x: f64) -> f64 {
    x.abs().next_up() - x.abs()
}

/// The tip of `path`: its corner as stored, and the unit ray it arrived
/// along.
fn tip(path: &LegEnd) -> (Point2<f64>, geom_core::Vec2<f64>) {
    let pen = pen(path.recorded(), None, tol())
        .expect("the steps replay")
        .expect("a leg end has a pen");
    (pen.at, pen.heading.expect("a leg end has a heading").get())
}

/// **Many short legs from a written height.** A 1:10000 fall drawn from
/// `y = 600.037` as 600 legs of 1.37 m, each going straight on: every
/// corner's height is the written one plus its own small rise, stored
/// once.
#[test]
fn many_short_legs_keep_the_height_they_were_written_from() {
    let (from, len) = (600.037, 1.37);
    let slope = 1.0e-4_f64;
    let up = slope / (1.0 + slope * slope).sqrt();
    let mut path = start(Point2::new(0.0, from))
        .toward(1.0, slope, tol())
        .and_then(|p| p.line(len, tol()))
        .unwrap();
    let mut worst = 0.0_f64;
    for k in 2..=600 {
        path = path.tangent().line(len, tol()).unwrap();
        if k % 25 == 0 {
            // The rise is exact far below a step at 600 m.
            worst = worst.max((tip(&path).0.y - from - f64::from(k) * len * up).abs());
        }
    }
    assert!(
        worst <= ulp(from),
        "a corner stands {worst:e} off its own height, a step there is {:e}",
        ulp(from)
    );
}

/// **A leg until a height reads its gap from where the tip is, and not
/// from the corner as stored.** Two legs on one 1:100000 fall, the second
/// until a height: it ends where the fall from the first point reaches
/// that height. The stored corner's rounding at 600 m, divided by the
/// fall, would be up to 5e-9 m along.
#[test]
fn a_leg_until_a_height_is_not_moved_by_the_stored_corners_rounding() {
    let (from, slope, to) = (600.037_f64, 1.0e-5, 600.0382_f64);
    let mut worst = 0.0_f64;
    for k in 0..40 {
        let path = start(Point2::new(0.0, from))
            .toward(1.0, slope, tol())
            .and_then(|p| p.line(40.0 + 1.37 * f64::from(k), tol()))
            .and_then(|p| p.tangent().line_to(AtY(to), tol()))
            .unwrap();
        // `to - from` is exact.
        worst = worst.max((tip(&path).0.x - (to - from) / slope).abs());
    }
    assert!(worst <= 1e-12, "a leg ends {worst:e} along from its height");
}

/// Where a leg down from `far` by `down`, a leg of slope `slope` until the
/// height `to`, and nothing else, end along `x`: the height between the
/// two is exact, both being near zero.
fn back_toward_zero(far: f64, down: f64, slope: f64, to: f64) -> (LegEnd, f64) {
    let path = start(Point2::new(0.0, far))
        .toward(0.0, -1.0, tol())
        .and_then(|p| p.line(down, tol()))
        .and_then(|p| p.toward(1.0, slope, tol()))
        .and_then(|p| p.line_to(AtY(to), tol()))
        .unwrap();
    (path, (to - (far - down)) / slope)
}

/// **A long leg back toward the origin leaves the next leg its digits.**
/// A plate drawn from 300 to 950 m down to near zero and then along a
/// shallow leg until a height ends where its numbers fix it, and the leg
/// straight up to the point over that corner is on its ray, at every ε.
#[test]
fn a_leg_back_toward_the_origin_leaves_the_next_its_digits() {
    for (far, down) in [(600.807, 600.763), (950.065, 950.015), (300.412, 300.019)] {
        for slope in [1e-2, 1e-3, 1e-4, 1e-5, 2e-6] {
            let to = far - down + slope * 60.0;
            let (path, x) = back_toward_zero(far, down, slope, to);
            let off = (tip(&path).0.x - x).abs();
            assert!(
                off <= 4.0 * ulp(x),
                "from {far} at {slope}: {off:e} along from its corner"
            );
            let closed = path
                .line_to(Point2::new(x, 200.5), tol())
                .and_then(|p| p.line_to(Point2::new(0.5, far), tol()))
                .and_then(|p| p.line_to(Start, tol()))
                .unwrap_or_else(|e| panic!("from {far} at {slope}: {e}"));
            ConstructedProfile::new(SketchPlane::xy(), vec![closed.loop_])
                .validate(tol())
                .unwrap_or_else(|e| panic!("from {far} at {slope}: {e:?}"));
        }
    }
}

/// **Small legs far from the last written number keep their digits.**
/// From up to 950 m down to near zero, and then `n` legs of 50 mm straight
/// on and one until a height: the corner is where the written numbers fix
/// it. One sum of the steps would round each small leg at the size of the
/// way down.
#[test]
fn small_legs_far_from_the_written_number_keep_their_digits() {
    for (far, down) in [(600.807, 600.763), (950.065, 950.015)] {
        for slope in [1e-3, 1e-4, 1e-5] {
            for n in [1, 20, 100, 300] {
                let to = far - down + slope * (0.05 * f64::from(n) + 7.0);
                let mut path = start(Point2::new(0.0, far))
                    .toward(0.0, -1.0, tol())
                    .and_then(|p| p.line(down, tol()))
                    .and_then(|p| p.toward(1.0, slope, tol()))
                    .and_then(|p| p.line(0.05, tol()))
                    .unwrap();
                for _ in 1..n {
                    path = path.tangent().line(0.05, tol()).unwrap();
                }
                let path = path.tangent().line_to(AtY(to), tol()).unwrap();
                // Both heights are near zero, so their difference is exact.
                let x = (to - (far - down)) / slope;
                let off = (tip(&path).0.x - x).abs();
                // The legs' own rounding, 300 of 50 mm at most, over the slope.
                let owed = 1e-15 / slope + 4.0 * ulp(x);
                assert!(
                    off <= owed,
                    "from {far}, {n} legs at {slope}: {off:e} along from its corner"
                );
            }
        }
    }
}

/// **A straight run drawn far from the last written number stays
/// straight**: two legs of 50 mm and one of 5 m, after the way from a far
/// corner to the origin, validate at every ε.
#[test]
fn a_straight_run_far_from_the_written_number_validates() {
    for k in 0..40 {
        let far = 600.037 - 0.513 * f64::from(k);
        for slope in [1e-2, 0.7] {
            let what = format!("from {far} along {slope}");
            let closed = start(Point2::new(-far, -far))
                .toward(1.0, 1.0, tol())
                .and_then(|p| p.line(far * std::f64::consts::SQRT_2, tol()))
                .and_then(|p| p.toward(1.0, slope, tol()))
                .and_then(|p| p.line(0.05, tol()))
                .and_then(|p| p.tangent().line(0.05, tol()))
                .and_then(|p| p.tangent().line(5.0, tol()))
                .and_then(|p| p.toward(0.0, -1.0, tol()))
                .and_then(|p| p.line_to(AtY(-3.0), tol()))
                .and_then(|p| p.line_to(Start, tol()))
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            ConstructedProfile::new(SketchPlane::xy(), vec![closed.loop_])
                .validate(tol())
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
        }
    }
}

/// **A long leg drawn straight on from a short one is one line with it**,
/// wherever it is drawn. Pinned red, and the refusal is the fault: 900 m
/// out, validation reads 250 m against the line through two stored corners
/// 5 mm apart
/// (`work/lever/a-long-leg-straight-on-from-a-short-one-is-refused-where-the-stored-corners-rounding-bends-them.md`).
#[test]
fn a_long_leg_straight_on_from_a_short_one_far_out_validates() {
    let what = "250 m straight on from 5 mm, 900 m out";
    test_utils::pinned_red::row(
        tol().eps(),
        &[1e-9, test_utils::least_eps()],
        what,
        &["Escalated", "ChordSide"],
        || {
            let quarter = std::f64::consts::FRAC_PI_2;
            for k in 0..64 {
                let k = f64::from(k);
                let closed = start(Point2::new(900.037 - 0.513 * k, 871.3 + 0.217 * k))
                    .angle(-3.0 + 0.093 * k, tol())
                    .and_then(|p| p.line(3.0, tol()))
                    .and_then(|p| p.turn(quarter, tol()))
                    .and_then(|p| p.line(0.005, tol()))
                    .and_then(|p| p.tangent().line(250.0, tol()))
                    .and_then(|p| p.turn(quarter, tol()))
                    .and_then(|p| p.line(3.0, tol()))
                    .and_then(|p| p.line_to(Start, tol()))
                    .unwrap_or_else(|e| panic!("{what}: {e}"));
                ConstructedProfile::new(SketchPlane::xy(), vec![closed.loop_])
                    .validate(tol())
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            }
        },
    );
}

/// **A corner is where its steps put it whatever they pass through.**
/// Legs along the axes, which round nothing of their own, up and down
/// through zero by centimetres and by hundreds of metres in turn, and then
/// a shallow leg until a height, whose slope would multiply anything the
/// height had lost.
#[test]
fn legs_that_pass_zero_and_come_back_lose_nothing() {
    use geom_core::exact::Expansion;
    for slope in [1e-2, 1e-4, 2e-6] {
        for from in [600.807, -430.193, 0.311] {
            let mut y = Expansion::product(from, 1.0);
            let mut path = start(Point2::new(0.0, from))
                .toward(0.0, 1.0, tol())
                .and_then(|p| p.line(0.125, tol()))
                .unwrap();
            y.add(0.125);
            let mut level = 0.0;
            for k in 0..24_u32 {
                let at = y.estimate();
                let len = match k % 4 {
                    0 => at.abs() + 0.0417,
                    1 => 0.0103 * f64::from(k + 1),
                    2 => 811.7 - 13.31 * f64::from(k),
                    _ => 0.3071,
                };
                let up = if at > 0.0 { -1.0 } else { 1.0 };
                let across = if k % 2 == 0 { 1.0 } else { -1.0 };
                path = path
                    .toward(across, 0.0, tol())
                    .and_then(|p| p.line(0.5, tol()))
                    .and_then(|p| p.toward(0.0, up, tol()))
                    .and_then(|p| p.line(len, tol()))
                    .unwrap();
                y.add(up * len);
                level += 0.5 * across;
            }
            let to = y.estimate() + slope * 40.0;
            let mut gap = y.negated();
            gap.add(to);
            let x = level + gap.estimate() / slope;
            path = path
                .toward(1.0, slope, tol())
                .and_then(|p| p.line_to(AtY(to), tol()))
                .unwrap();
            let off = (tip(&path).0.x - x).abs();
            assert!(
                off <= 4.0 * ulp(x),
                "from {from} at {slope}: {off:e} along from its corner"
            );
        }
    }
}

/// **A leg until an `x` keeps the height its steps have reached**, and
/// does not round it into a written one: 600 legs on a 1:10000 fall at
/// `y = 600.037`, each until an `x`.
#[test]
fn legs_until_an_x_do_not_round_the_height() {
    let (from, slope) = (600.037, 1.0e-4_f64);
    let mut path = start(Point2::new(0.0, from))
        .toward(1.0, slope, tol())
        .and_then(|p| p.line_to(AtX(1.37), tol()))
        .unwrap();
    let mut worst = 0.0_f64;
    for k in 2..=600 {
        let x = f64::from(k) * 1.37;
        path = path.tangent().line_to(AtX(x), tol()).unwrap();
        worst = worst.max((tip(&path).0.y - from - x * slope).abs());
    }
    assert!(
        worst <= ulp(from),
        "a corner stands {worst:e} off its height"
    );
}

/// **A nearly level outline folded back by turns** keeps its corners.
/// Forty runs of three 50 m legs at falls about 1:10000, each folded back
/// by two turns of about a right angle and a leg of 1.5 m down, from a
/// written height near 600 m. Drawn with every height written, and with
/// none but the first and the last. A corner is where the written heights
/// and the angles, written to 1e-7 and summed in two parts, put it.
///
/// Every turn is one of a heading near 0, −π/2 or −π, where a ray keeps
/// its slope's own last places. A heading read off the angles' sum is
/// rounded at π's, which the fall then divides by 1e-4.
#[test]
fn a_nearly_level_outline_folded_back_by_turns_keeps_its_corners() {
    const RIGHT: i32 = 15_707_963; // π/2 in steps of 1e-7
    const LEGS: i32 = 40 * 4 - 1;
    let from = 600.037_f64;
    for (what, every, bound) in [
        ("every height written", true, 5e-10),
        ("a height at the start and at the close", false, 3e-9),
    ] {
        let mut steps = vec![Step::Start(Point2::new(0.0, from))];
        // The heading aimed at in steps of 1e-7, the written angles' sum,
        // and the corner that the numbers fix: its `x`, and its height
        // over `from`.
        let (mut at, mut sum) = (0_i32, (0.0, 0.0));
        let (mut x, mut y, mut worst) = (0.0_f64, 0.0_f64, 0.0_f64);
        for k in 0..LEGS {
            let (fall, folds) = (1000 + (70 * k) % 310, k % 4 == 3);
            let (to, len) = match (folds, (k / 4) % 2) {
                (true, _) => (-RIGHT + (k % 5) * 5000, 1.5),
                (false, 0) => (-fall, 50.0),
                (false, _) => (fall - 2 * RIGHT, 50.0),
            };
            let by = f64::from(to - at) / 1e7;
            steps.push(if k == 0 {
                Step::Angle(by)
            } else {
                Step::Turn(by)
            });
            let (hi, rest) = geom_core::exact::two_sum(sum.0, by);
            (at, sum) = (to, (hi, sum.1 + rest));
            let (s, c) = sum.0.sin_cos();
            let (s, c) = (s + sum.1 * c, c - sum.1 * s);
            if every || k == LEGS - 1 {
                let written = from + y + len * s;
                steps.push(Step::LineToCoordinate {
                    axis: CoordinateAxis::Y,
                    at: written,
                });
                // `written - from` is exact: both are near 600.
                x += ((written - from) - y) / s * c;
                y = written - from;
            } else {
                steps.push(Step::Line(len));
                x += len * c;
                y += len * s;
            }
            let tip = pen(&steps, None, tol())
                .expect("the steps replay")
                .expect("a leg end has a pen")
                .at;
            worst = worst.max((tip.x - x).abs().max((tip.y - from - y).abs()));
        }
        assert!(
            worst <= bound,
            "{what}: a corner stands {worst:e} off the one its numbers fix"
        );
    }
}

/// **Many arcs far from the origin do not round there.** 200 arcs of half
/// a metre about one centre, after a leg, at `y = 600`: each corner is on
/// the circle they make, to its one rounding when stored and the arcs'
/// own at their 2 m radius.
#[test]
fn many_arcs_far_out_do_not_round_where_they_stand() {
    let (from, r, each) = (600.037, 2.0, 0.25_f64);
    let arc = Sweep {
        r,
        side: ArcSide::Left,
        angle: each,
    };
    let mut path = start(Point2::new(0.0, from))
        .toward(0.0, 1.0, tol())
        .and_then(|p| p.line(0.1, tol()))
        .and_then(|p| p.toward(1.0, 0.0, tol()))
        .and_then(|p| p.arc_to(arc, tol()))
        .unwrap();
    let mut worst = 0.0_f64;
    for k in 2..=200 {
        path = path.tangent().arc_to(arc, tol()).unwrap();
        let (s, c) = (f64::from(k) * each).sin_cos();
        let at = tip(&path).0;
        let off = Point2::new(at.x - r * s, (at.y - from) - 0.1 - r * (1.0 - c));
        worst = worst.max(off.x.abs().max(off.y.abs()));
    }
    assert!(
        worst <= ulp(from),
        "a corner stands {worst:e} off the circle, a step there is {:e}",
        ulp(from)
    );
}

/// **A swept arc's reach is its chord**, which is what a turn after it
/// displaces ([`PathError`]'s joint arms), and not its length: after
/// nearly a whole turn a turn too small to show over the chord is refused,
/// though over the arc's length or its radius it would show, and one just
/// past it is drawn.
#[test]
fn a_turn_after_a_nearly_whole_arc_is_read_over_its_chord() {
    let (r, chord) = (100.0, 0.3);
    let arc = |angle| {
        start(Point2::new(0.0, 0.0))
            .toward(1.0, 0.0, tol())
            .and_then(|p| {
                p.arc_to(
                    Sweep {
                        r,
                        side: ArcSide::Left,
                        angle,
                    },
                    tol(),
                )
            })
            .unwrap()
    };
    let after = |angle: f64, over_chord: f64| {
        arc(angle)
            .turn(over_chord * tol().k() * tol().eps() / chord, tol())
            .and_then(|p| p.line(200.0, tol()))
    };
    let nearly_whole = std::f64::consts::TAU - chord / r;
    assert!(
        after(3.0, 0.05).is_ok(),
        "a chord of 200 m shows the smallest turn"
    );
    for (shift, shows) in [(0.05, false), (0.7, false), (1.5, true)] {
        assert_eq!(
            after(nearly_whole, shift).is_ok(),
            shows,
            "a turn that moves the chord's end {shift} of the band"
        );
    }
}

/// An arc of `angle` radians on radius `r` from `(x, 600)` along `+x`,
/// closed by a line.
fn swept(x: f64, r: f64, angle: f64) -> Result<profile::ClosedLoop<f64>, PathError<f64>> {
    start(Point2::new(x, 600.0))
        .toward(1.0, 0.0, tol())?
        .arc_to(
            Sweep {
                r,
                side: ArcSide::Right,
                angle,
            },
            tol(),
        )?
        .line_to(Start, tol())
}

/// **An endpoint-free arc ends on the circle it is stored on**, at every
/// sweep up to nearly a whole turn and at 1 km and 1 mm: within the
/// rounding of its stored centre, far inside ε, and the loop closes and
/// validates. A sweep of a whole turn or past it is refused.
#[test]
fn an_endpoint_free_arc_ends_on_its_stored_circle() {
    let turn = std::f64::consts::TAU;
    for r in [1000.0, 1.0, 1.0e-3] {
        // What the arc leaves of the turn, wide enough for validation to
        // tell the arc from its whole circle (`r·clear²/16`, twice Kε)
        // and at least 0.01
        // ([`a_nearly_whole_turn_validates_with_its_short_chord`]).
        let clear = (32.0 * tol().k() * tol().eps() / r).sqrt().max(0.01);
        let mut worst = 0.0_f64;
        for x in [0.0, 0.1, 371.3] {
            let mut sweeps = vec![turn - clear];
            sweeps.extend([0.7, 1.0, 2.5, 3.2, 4.0, 5.5]);
            for angle in sweeps {
                let what = format!("r = {r}, x = {x}, sweep {angle}");
                let c = swept(x, r, angle).unwrap_or_else(|e| panic!("{what}: {e}"));
                let ConstructedSegment::Arc { arc, .. } = c.loop_.segments()[0] else {
                    panic!("{what}: the first segment is the arc")
                };
                let off = ((c.loop_.vertices()[1] - arc.centre).norm() - r).abs();
                worst = worst.max(off);
                ConstructedProfile::new(SketchPlane::xy(), vec![c.loop_.clone()])
                    .validate(tol())
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            }
            for angle in [turn, turn + clear, 7.0] {
                assert!(
                    matches!(
                        swept(x, r, angle).map_err(|e| e.refusal().clone()),
                        Err(PathError::ArcSweepNotShortOfFullTurn { .. })
                    ),
                    "r = {r}: a sweep of {angle} is a whole turn or past it"
                );
            }
        }
        assert!(
            worst <= 4.0 * ulp(1000.0),
            "r = {r}: an arc ends {worst:e} off its stored circle"
        );
    }
}

/// **An arc of nearly a whole turn meets the line that closes it at their
/// joints alone.** Pinned red at the least ε on
/// `work/profile/a-near-full-arc-reads-a-touch-with-its-own-short-chord.md`.
#[test]
fn a_nearly_whole_turn_validates_with_its_short_chord() {
    let what = "2π less a few milliradians";
    test_utils::pinned_red::row(
        tol().eps(),
        &[test_utils::least_eps()],
        what,
        &["NonSimple", "Touch"],
        || {
            for k in 0..64 {
                let less = 0.01 * (1.0 + 0.01 * f64::from(k));
                // At a radius that keeps the arc clear of its whole circle
                // at every ε row.
                let c = swept(0.1, 100.0, std::f64::consts::TAU - 0.3 * less).expect("builds");
                ConstructedProfile::new(SketchPlane::xy(), vec![c.loop_])
                    .validate(tol())
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            }
        },
    );
}
