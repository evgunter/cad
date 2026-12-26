//! **Rounding in an outline does not grow with its length from what its
//! author wrote** (PATHS-DESIGN §2, "The state"): a corner stands off the
//! one its written numbers fix by the rounding of storing it and of the
//! displacements added since the last written number, and not by a
//! rounding at the sketch's distance from its origin at every step.
//!
//! Each row draws hundreds of steps and reads every corner against a
//! reference that adds nothing up: the `k`th corner of the outline in
//! closed form from its written numbers.
//!
//! The rows on arcs at the end hold what an endpoint-free arc's end owes
//! the circle it is stored on, since the end is not spelled from the
//! centre.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::path::program::pen;
use profile::path::{HasPos, NoAng, WithIncoming};
use profile::{
    ArcSide, ConstructedProfile, ConstructedSegment, Open, PartialPath, PathError, SketchPlane,
    Start, Sweep,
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
    let mut path = Open
        .at(Point2::new(0.0, from))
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

/// **Many turns.** A leg at 0.1 rad and 400 legs after it, each turned
/// by 1/16, eight to the left and eight to the right in turn, by a turn
/// at a corner and by a swept arc: the `k`th heading is the written one
/// plus the turns' sum, read off once.
#[test]
fn many_turns_keep_the_direction_they_were_written_from() {
    let cornered = |path: LegEnd, by: f64| path.turn(by, tol())?.line(1.0, tol());
    let swept = |path: LegEnd, by: f64| {
        path.tangent().arc_to(
            Sweep {
                r: 16.0,
                side: if by > 0.0 {
                    ArcSide::Left
                } else {
                    ArcSide::Right
                },
                angle: by.abs(),
            },
            tol(),
        )
    };
    type Next<'a> = &'a dyn Fn(LegEnd, f64) -> Result<LegEnd, PathError<f64>>;
    for (what, next) in [("turns", &cornered as Next), ("arcs", &swept)] {
        let mut path = Open
            .at(Point2::new(0.0, 0.0))
            .angle(0.1, tol())
            .and_then(|p| p.line(1.0, tol()))
            .unwrap();
        let (mut sum, mut worst) = (0_i32, 0.0_f64);
        for k in 0..400 {
            let step = if (k / 8) % 2 == 0 { 1 } else { -1 };
            sum += step;
            path = next(path, f64::from(step) / 16.0).unwrap();
            // The sum is exact, a small whole number of sixteenths.
            let (s, c) = (0.1 + f64::from(sum) / 16.0).sin_cos();
            if k % 8 == 3 {
                let ray = tip(&path).1;
                worst = worst.max((ray.x - c).abs().max((ray.y - s).abs()));
            }
        }
        assert!(
            worst <= 4.0 * f64::EPSILON,
            "{what}: a heading stands {worst:e} off the one its written angles sum to"
        );
    }
}

/// **A cusp reverses the heading that the turns after it add to**, off a
/// written angle and off a written ray: back along 0.1, turned by 0.5, is
/// `0.6 + π`, and a second cusp and a turn of 0.25 is 0.85.
#[test]
fn a_cusp_reverses_the_heading_that_later_turns_add_to() {
    let at = || Open.at(Point2::new(0.0, 0.0));
    let (dy, dx) = 0.1_f64.sin_cos();
    let starts = [
        ("angle", at().angle(0.1, tol())),
        ("ray", at().toward(dx, dy, tol())),
    ];
    for (what, start) in starts {
        let back = start
            .and_then(|p| p.line(4.0, tol()))
            .and_then(|p| p.cusp().line(1.0, tol()))
            .and_then(|p| p.turn(0.5, tol()))
            .and_then(|p| p.line(1.0, tol()))
            .unwrap();
        let on = back
            .clone()
            .cusp()
            .line(0.5, tol())
            .and_then(|p| p.turn(0.25, tol()))
            .and_then(|p| p.line(1.0, tol()))
            .unwrap();
        for (path, sign, sum) in [(&back, -1.0, 0.6_f64), (&on, 1.0, 0.85)] {
            let (ray, (s, c)) = (tip(path).1, sum.sin_cos());
            let off = (ray.x - sign * c).abs().max((ray.y - sign * s).abs());
            assert!(
                off <= 1e-15,
                "{what}: a heading of {ray:?} at a sum of {sum}"
            );
        }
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
    let mut path = Open
        .at(Point2::new(0.0, 0.25))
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
    Open.at(Point2::new(x, 600.0))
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
