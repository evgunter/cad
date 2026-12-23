//! **A line's run on a plane, a cylinder and a sphere**, read at its ends
//! and at its nearest point to the axis or the centre
//! (`carrier_distance::line_run`), and what the pose and `cross` answer
//! from it: a line touching a wall at a slope as low as a milliradian off
//! its axis, with its span's ends anywhere from a thousandth of `ε` to a
//! thousand `ε` off the wall.
//!
//! Every length is a multiple of the session band, so the rows read the
//! same question at each ε row.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};

use super::carrier_distance::{Between, Run, RunReading, between, run_on, run_reading};
use super::pose::{PoseRefusal, PoseRung};
use super::{CrossWhy, OnSpan, Pose, cross};
use crate::curve_pair::{Span, SpanEnd};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A frame turned off every world axis, its origin off the world's.
fn frame() -> Frame<f64> {
    let n = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let u = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
    Frame::new(Point3::new(3.0, -2.0, 5.0), n, u)
}

fn wall(r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(),
        radius: geom::Radius::fixture(r, Tol::witness()),
    }
}

fn ball(r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: frame(),
        radius: geom::Radius::fixture(r, Tol::witness()),
    }
}

/// The line passing `off` from the axis (or, at slope 1, from the centre),
/// at a slope `s` to the axis, nearest it at parameter 0.
fn passing(off: f64, s: f64) -> Curve3<f64> {
    let (n, u) = (frame().axis(), frame().u_ref());
    let across = n.cross(u);
    Curve3::line(
        frame().origin() + u * off,
        UnitVec3::squared(across * s + n * (1.0 - s * s).sqrt()),
    )
}

/// **A touch beside an end is that end's where the end stands within `ε`
/// of the surface, and inside the span where it does not**, by the line's
/// own closed form, `s²t²/2r` off a wall and `t²/2r` off a sphere: a wall
/// and a sphere of 1 cm, 1 m and 100 m, the line at slopes of `1e-3` to
/// `0.7` off the wall's axis, each end `0.001ε` to `1000ε` off. A touch
/// within `ε` of the surface all the way to both ends is neither's.
///
/// What still refuses is no run's: a line whose sagitta over the wall's
/// radius, `s²r/2`, or whose drift across the axis over the span stands
/// within the band is no definite touch, and one whose chord to an end
/// does has no definite place. The pose says each on its own rungs.
///
/// Mutant: a line's run read by its pieces, red (refused on the run's
/// budget from a slope of `1e-3` to `3e-2`).
#[test]
fn a_touch_beside_an_end_on_the_surface_is_the_ends() {
    let eps = band().zero();
    let offs = [1e-3, 0.3, 0.9, 1.1, 9.0, 11.0, 1e3];
    let (mut joined, mut inside) = (0, 0);
    for r in [0.01, 1.0, 100.0] {
        let walls = [1e-3, 1e-2, 1.75e-2, 3e-2, 5e-2, 0.1, 0.7].map(|s| (wall(r), s));
        for (surface, s) in walls.into_iter().chain([(ball(r), 1.0)]) {
            let c = passing(r, s);
            let reach = |off: f64| (off * eps * (2.0 * r + off * eps)).sqrt() / s;
            for start in offs {
                for stop in offs {
                    let (before, after) = (reach(start), reach(stop));
                    let least = (s * s * r / 2.0).min(s * (before + after));
                    let definite = least.min(before).min(after) > 1.01 * band().escalate();
                    let label = format!("r {r}, slope {s}, ends {start}ε and {stop}ε off");
                    let found = match cross(&Span::new(&c, (-before, after)), &surface, band()) {
                        Ok(found) => found,
                        Err(refused) => {
                            assert!(!definite, "{label}: {:?}", refused.windows);
                            assert!(
                                refused.windows.iter().all(|w| matches!(
                                    w.why,
                                    CrossWhy::Pose(PoseRefusal::InBand {
                                        rung: PoseRung::Kappa | PoseRung::AxisParallel,
                                        ..
                                    })
                                )),
                                "{label}: {:?}",
                                refused.windows
                            );
                            continue;
                        }
                    };
                    if !definite {
                        continue;
                    }
                    assert!(matches!(found.pose, Pose::Tangent(_)), "{label}: {found:?}");
                    let [meeting] = found.meetings.as_slice() else {
                        panic!("{label}: one meeting, got {:?}", found.meetings);
                    };
                    let owed = match (start < 1.0, stop < 1.0) {
                        (true, false) => Some(SpanEnd::Start),
                        (false, true) => Some(SpanEnd::Stop),
                        (true, true) | (false, false) => None,
                    };
                    match (owed, meeting.on_span) {
                        (Some(end), OnSpan::Joined { end: at, .. }) if at == end => joined += 1,
                        (None, OnSpan::Inside) => inside += 1,
                        (_, got) => panic!("{label}: owed {owed:?}, got {got:?}"),
                    }
                }
            }
        }
    }
    assert!(joined > 0 && inside > 0, "{joined} joined, {inside} inside");
}

/// **A run is off where its nearest point is, though both its ends are
/// on, and on where that point is no part of it**: a line dipping `depth`
/// zero bands into a wall and a sphere of 1 m. Across the dip the run is
/// on, in the gap or off as the depth is within `ε`, between `ε` and `Kε`
/// or past it. Beside the dip, the run from a crossing outward to `0.9ε`
/// off is on at every depth.
///
/// Mutants: the nearest point not read, red at the deep dips; the nearest
/// point not held to the run, red beside them.
#[test]
fn a_run_reads_the_dip_between_its_ends_and_no_other() {
    let eps = band().zero();
    let k = band().escalate() / eps;
    for (surface, s) in [(wall(1.0), 1e-3), (wall(1.0), 0.7), (ball(1.0), 1.0)] {
        for depth in [0.5, 0.9, 1.1, 0.9 * k, 1.1 * k, 100.0 * k] {
            let c = passing(1.0 - depth * eps, s);
            // Where the line stands `h` over the surface.
            let at = |h: f64| ((h + depth) * eps * (2.0 + (h - depth) * eps)).sqrt() / s;
            let label = format!("{:?}, slope {s}, {depth}ε deep", surface.kind());
            let across = Run {
                root: -at(0.0),
                end: at(0.9),
            };
            let read = run_reading(&surface, &c, across, band());
            let stays = between(&surface, &c, (across.root, across.end), band());
            if depth < 1.0 {
                assert_eq!(read, RunReading::On, "{label}");
                assert!(matches!(stays, Between::Stays), "{label}: {stays:?}");
            } else if depth < k {
                assert!(
                    matches!(read, RunReading::Uncertified(Some(_))),
                    "{label}: {read:?}"
                );
                assert!(
                    matches!(stays, Between::Undecided(Some(_))),
                    "{label}: {stays:?}"
                );
            } else {
                assert_eq!(read, RunReading::Off, "{label}");
                assert!(matches!(stays, Between::Leaves), "{label}: {stays:?}");
            }
            assert_eq!(run_on(&surface, &c, across, band()), depth < 1.0, "{label}");
            for way in [1.0, -1.0] {
                let beside = Run {
                    root: way * at(0.0),
                    end: way * at(0.9),
                };
                let read = run_reading(&surface, &c, beside, band());
                assert_eq!(read, RunReading::On, "{label}, beside the dip");
            }
        }
    }
}

/// **A line parallel to a wall's axis reads its one distance**, having no
/// nearest point: `0.9ε` off it is on, `5ε` off it neither, `20ε` off it
/// off, whatever the run's length.
///
/// At `Interval` a direction enclosed to a milliradian either way of the
/// axis may be the axis's or cross it, dipping a tenth of a micron into
/// the wall over a metre between two ends on it. So such a run is neither
/// on nor off, though its end is read exactly on.
///
/// Mutant: the drift across the axis not read, red at the last.
#[test]
fn a_run_parallel_to_the_axis_reads_its_one_distance() {
    let eps = band().zero();
    let straight = Surface::Cylinder {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    };
    for (off, on) in [(0.9, Some(true)), (5.0, None), (20.0, Some(false))] {
        for x in [1.0 + off * eps, 1.0 - off * eps] {
            let c = Curve3::line(Point3::new(x, 0.0, 0.0), UnitVec3::exact_z());
            for reach in [1e-3, 1.0, 900.0] {
                let got = between(&straight, &c, (0.0, reach), band());
                let as_owed = match on {
                    Some(true) => matches!(got, Between::Stays),
                    Some(false) => matches!(got, Between::Leaves),
                    None => matches!(got, Between::Undecided(Some(_))),
                };
                assert!(as_owed, "x = {x}, over {reach} m: {got:?}");
            }
        }
    }
    let point = |x: f64| Interval::from_bounds(x, x);
    let lifted = straight.fixture_at(geom_core::lift::Stated(&point));
    let (none, one) = (point(0.0), point(1.0));
    let dir = Vec3::new(none, Interval::from_bounds(-1e-3, 1e-3), one);
    let c = Curve3::line(Point3::new(one, none, none), UnitVec3::squared(dir));
    let got = between(&lifted, &c, (one, none), band());
    assert!(
        matches!(got, Between::Undecided(Some(_))),
        "a direction not told from the axis's: {got:?}"
    );
}

/// **A root enclosed over a long stretch loses no run that the exact root
/// decides**, and joins none that a value in its enclosure would not, at
/// `Interval`, on a wall and a sphere of 1 m:
///
/// - a touch whose root is enclosed `half` either way of the nearest
///   point, half as far as the line takes to leave the surface by `ε`: on;
/// - the crossing of a dip of `100Kε`, its root enclosed over a stretch
///   along which the line rises by tens of `ε`, to an end just outside
///   it: on, since the dip is decided past the root;
/// - the same dip under a root whose enclosure holds both its crossings:
///   neither on nor off, since from one of them the run crosses the dip.
///
/// Mutants: the nearest approach's side not asked, red at the second; the
/// approach's distance read without its reading from the free approach
/// (`line_quadric`), red at the first at ε 1e-12.
#[test]
fn a_wide_root_joins_what_the_exact_root_joins() {
    let eps = band().zero();
    let k = band().escalate() / eps;
    let point = |x: f64| Interval::from_bounds(x, x);
    for (surface, s) in [(wall(1.0), 1e-3), (wall(1.0), 0.3), (ball(1.0), 1.0)] {
        let label = format!("{:?}, slope {s}", surface.kind());
        let lifted = surface.fixture_at(geom_core::lift::Stated(&point));
        let read = |c: &Curve3<f64>, (lo, hi): (f64, f64), end: f64| {
            let run = Run {
                root: Interval::from_bounds(lo, hi),
                end: point(end),
            };
            let carrier = c.fixture_at(geom_core::lift::Stated(&point));
            run_reading(&lifted, &carrier, run, band())
        };
        let half = (2.0 * eps).sqrt() / s / 2.0;
        let touch = passing(1.0, s);
        assert_eq!(
            read(&touch, (-half, half), 1.8 * half),
            RunReading::On,
            "{label}: the touch"
        );
        let depth = 100.0 * k * eps;
        let dip = passing(1.0 - depth, s);
        let at = |h: f64| ((h + depth) * (2.0 + h - depth)).sqrt() / s;
        let (crossing, end) = (at(0.0), at(0.5 * eps));
        // The line leaves the surface at a slope of `2·depth/crossing`.
        let wide = 20.0 * eps * crossing / (2.0 * depth);
        assert!(wide < crossing / 2.0, "the root stands clear of the dip");
        assert_eq!(
            read(&dip, (crossing - wide, crossing + wide), end),
            RunReading::On,
            "{label}: the crossing beside a dip"
        );
        let both = read(&dip, (-crossing, crossing), end);
        assert!(
            matches!(both, RunReading::Uncertified(Some(_))),
            "{label}: a root on either side of the dip, {both:?}"
        );
    }
}
