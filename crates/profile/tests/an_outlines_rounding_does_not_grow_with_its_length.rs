//! **An outline is rounded at the size of what its steps add, and not at
//! where it stands** (`profile`'s `path::pose`): a corner stands off the
//! one its written numbers fix by the rounding of storing it and of the
//! displacements added since the last written number, and not by a
//! rounding at the sketch's distance from its origin at every step.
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
    ArcSide, AtY, ConstructedProfile, ConstructedSegment, CoordinateAxis, PartialPath, PathError,
    SketchPlane, Start, Sweep, start,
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

/// `hi + lo + by`, the rounding of the sum kept in the second part.
fn two_sum((hi, lo): (f64, f64), by: f64) -> (f64, f64) {
    let sum = hi + by;
    let took = sum - hi;
    (sum, lo + ((hi - (sum - took)) + (by - took)))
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
            (at, sum) = (to, two_sum(sum, by));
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

/// **Many short arcs of a far centre.** 200 arcs of half a metre on a
/// 900 m radius, each going straight on from the last, from a written
/// height near the origin: a corner is on the one arc they make, to the
/// rounding of its own metres and not of the radius.
#[test]
fn many_short_arcs_do_not_round_at_their_radius() {
    let (r, each) = (900.0, 0.5 / 900.0);
    let arc = Sweep {
        r,
        side: ArcSide::Left,
        angle: each,
    };
    let mut path = start(Point2::new(0.0, 0.25))
        .toward(1.0, 0.0, tol())
        .and_then(|p| p.arc_to(arc, tol()))
        .unwrap();
    let mut worst = 0.0_f64;
    for k in 2..=200 {
        path = path.tangent().arc_to(arc, tol()).unwrap();
        if k % 10 == 0 {
            let half = 0.5 * f64::from(k) * each;
            let rise = 2.0 * r * half.sin() * half.sin();
            worst = worst.max((tip(&path).0.y - 0.25 - rise).abs());
        }
    }
    assert!(
        worst <= 0.25 * ulp(r),
        "a corner stands {worst:e} off the arc the steps make, a step at the radius is {:e}",
        ulp(r)
    );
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
