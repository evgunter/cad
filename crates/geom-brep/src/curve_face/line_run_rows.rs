//! **A line's run on a plane, a cylinder and a sphere**, read at its ends
//! and at its nearest point to the axis or the centre
//! (`carrier_distance::ConvexLine`), and what the pose and `cross` answer
//! from it: a line touching a wall at a slope as low as a milliradian off
//! its axis, with its span's ends anywhere from a thousandth of `ε` to a
//! thousand `ε` off the wall.
//!
//! Every length is a multiple of the session band, so the rows read the
//! same question at each ε row.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};

use super::carrier_distance::{
    Between, Root, Run, RunReading, between, run_on, run_on_plane, run_reading,
};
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
/// within `ε` of the surface all the way to both ends is no meeting of its own:
/// the span lies on the surface. An end
/// in the band's gap (`1.1ε` and `9ε` off) owns no meeting (C5): the
/// touch's run to it joins neither way, its place turns on that run, and
/// the pose refuses.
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
    let (mut joined, mut inside, mut lying) = (0, 0, 0);
    let (mut open, mut gapped, mut walked) = (0, 0, 0);
    let in_gap = |off: f64| off > 1.0 && off * eps <= band().escalate();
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
                    let gap_end = in_gap(start) || in_gap(stop);
                    walked += 1;
                    if start < 1.0 && stop < 1.0 {
                        let got = cross(&Span::new(&c, (-before, after)), &surface, band());
                        assert!(
                            matches!(&got, Ok(found) if matches!(found.pose, Pose::Lies(_))),
                            "{label}: {got:?}"
                        );
                        lying += 1;
                        continue;
                    }
                    open += usize::from(!definite);
                    gapped += usize::from(definite && gap_end);
                    let found = match cross(&Span::new(&c, (-before, after)), &surface, band()) {
                        Ok(found) => found,
                        Err(refused) => {
                            assert!(!definite || gap_end, "{label}: {:?}", refused.windows);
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
                    assert!(
                        !gap_end,
                        "{label}: an end in the gap owns no meeting: {found:?}"
                    );
                    assert!(matches!(found.pose, Pose::Tangent(_)), "{label}: {found:?}");
                    let [meeting] = found.meetings.as_slice() else {
                        panic!("{label}: one meeting, got {:?}", found.meetings);
                    };
                    let owed = match (start < 1.0, stop < 1.0) {
                        (true, false) => Some(SpanEnd::Start),
                        (false, true) => Some(SpanEnd::Stop),
                        _ => None,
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
    assert_eq!(joined + inside + lying + open + gapped, walked);
    assert!(4 * open < walked, "{open} of {walked} spans not looked at");
    let each = walked / 20;
    assert!(
        joined > each && inside > each && gapped > each,
        "{joined} joined, {inside} inside, {gapped} refused at a gap end of {walked}"
    );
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
            let stays = between(&surface, &c, (across.root, across.end), Root::Held, band());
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
/// At `Interval` a direction enclosed to a tenth of a radian either way of
/// the axis may be the axis's or cross it, dipping a millimetre into the
/// wall over a metre between two ends on it. So such a run is neither on
/// nor off, though its end is read exactly on. A direction one rounding
/// step off the axis reads as the axis does.
///
/// Mutant: the tangent's fall not read, red at the last.
#[test]
fn a_run_parallel_to_the_axis_reads_its_one_distance() {
    let eps = band().zero();
    let straight = Surface::Cylinder {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    };
    for (off, on) in [(0.9, Some(true)), (5.0, None), (20.0, Some(false))] {
        for x in [1.0 + off * eps, 1.0 - off * eps] {
            let step = Vec3::new(f64::EPSILON, 0.0, 1.0);
            let lines = [UnitVec3::exact_z(), UnitVec3::squared(step)]
                .map(|dir| Curve3::line(Point3::new(x, 0.0, 0.0), dir));
            for (c, reach) in lines.iter().flat_map(|c| [(c, 1e-3), (c, 1.0), (c, 100.0)]) {
                let got = between(&straight, c, (0.0, reach), Root::Held, band());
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
    let wide = |by: f64| Interval::from_bounds(-by, by);
    let dir = Vec3::new(wide(0.01), wide(0.1), one);
    let c = Curve3::line(Point3::new(one, none, none), UnitVec3::squared(dir));
    let got = between(&lifted, &c, (one, none), Root::Held, band());
    assert!(
        matches!(got, Between::Undecided(Some(_))),
        "a direction not told from the axis's: {got:?}"
    );
}

/// **A line not told from parallel to a wall's axis is read by its falls,
/// not its rises**, at `Interval`: over a metre from a point `h` aside of
/// where it would be nearest, a direction enclosed from the axis's to one
/// that crosses to `h` on the other side falls away from the root and
/// climbs into the end, or the same turned about. Every line enclosed dips
/// `0.9ε` at most, but neither tangent shows it: they fall `3.6ε`. So the
/// run is neither on nor off.
///
/// Mutant: the distance's rate read with its sign turned, red (on).
#[test]
fn a_line_not_told_from_the_axis_is_read_by_its_falls() {
    let eps = band().zero();
    let point = |x: f64| Interval::from_bounds(x, x);
    let straight = Surface::Cylinder {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    }
    .fixture_at(geom_core::lift::Stated(&point));
    let h = (2.0 * 0.9 * eps).sqrt();
    let from = Point3::new(point((1.0 - h * h).sqrt()), point(h), point(0.0));
    for (dir, run) in [
        (Interval::from_bounds(-2.0 * h, 0.0), (0.0, 1.0)),
        (Interval::from_bounds(0.0, 2.0 * h), (0.0, -1.0)),
    ] {
        let dir = UnitVec3::squared(Vec3::new(point(0.0), dir, point(1.0)));
        let c = Curve3::line(from, dir);
        let got = between(
            &straight,
            &c,
            (point(run.0), point(run.1)),
            Root::Held,
            band(),
        );
        assert!(
            matches!(got, Between::Undecided(Some(_))),
            "{run:?}: {got:?}"
        );
    }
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

/// **`run_on` reads both ends of a line's run, and an end rule the end
/// alone**: a line touching a wall and a sphere, one parameter `0.5ε` off
/// the surface and the other `5ε` or `30Kε` off. `between` reads both, and
/// a held root only where it is decided off.
///
/// Mutants: `run_on` reading the end alone; `between` reading its first
/// parameter as the end, or dropping the end's gap.
#[test]
fn a_lines_run_is_read_at_its_root_where_the_reader_does_not_hold_it() {
    let eps = band().zero();
    let k = band().escalate() / eps;
    for (surface, s) in [(wall(1.0), 1e-3), (wall(1.0), 0.3), (ball(1.0), 1.0)] {
        let c = passing(1.0, s);
        let at = |h: f64| (h * eps * (2.0 + h * eps)).sqrt() / s;
        for far in [5.0, 30.0 * k] {
            let label = format!("{:?}, slope {s}, {far}ε off", surface.kind());
            let (near, far_off) = (at(0.5), at(far));
            let held_far = Run {
                root: far_off,
                end: near,
            };
            let asked_far = Run {
                root: near,
                end: far_off,
            };
            let read = |run| run_reading(&surface, &c, run, band());
            assert_eq!(read(held_far), RunReading::On, "{label}");
            assert_ne!(read(asked_far), RunReading::On, "{label}");
            assert!(!run_on(&surface, &c, held_far, band()), "{label}");
            assert!(!run_on(&surface, &c, asked_far, band()), "{label}");
            let held = between(&surface, &c, (far_off, near), Root::Held, band());
            let asked = between(&surface, &c, (near, far_off), Root::Held, band());
            if far < k {
                assert!(matches!(held, Between::Stays), "{label}: {held:?}");
                assert!(
                    matches!(asked, Between::Undecided(Some(_))),
                    "{label}: {asked:?}"
                );
            } else {
                assert!(matches!(held, Between::Leaves), "{label}: {held:?}");
                assert!(matches!(asked, Between::Leaves), "{label}: {asked:?}");
            }
        }
    }
}

/// **`run_on_plane` reads both ends of a line's run**: a line on a plane
/// at one parameter and `30Kε` off it at the other, told either way. Red
/// with either end not read.
#[test]
fn a_lines_run_on_a_plane_is_off_at_either_end() {
    let eps = band().zero();
    let rise = 30.0 * band().escalate();
    let dir = Vec3::new((1.0f64 - rise * rise).sqrt(), 0.0, rise);
    let c = Curve3::line(Point3::origin(), UnitVec3::squared(dir));
    let plane = (Point3::origin(), Vec3::unit_z());
    let on = |root: f64, end: f64| run_on_plane(plane, &c, Run { root, end }, band());
    assert!(!on(0.0, 1.0) && !on(1.0, 0.0));
    assert!(on(0.0, 0.5 * eps / rise));
}

/// **A span that hugs the wall to both its ends lies on it, wherever its
/// crossing stands** (C5):
///
/// - a line `11ε` inside a unit wall at a slope of `1e-4`, its span from
///   just before the crossing to `0.9ε` off;
/// - a line crossing a unit wall at just under a hundredth of a radian, its
///   span from `0.5ε` and from `3ε` before the crossing to `0.9ε` off, whose
///   chord to the near end is within `ε` and in the band's gap.
///
/// Red where the line's crossing of the whole wall excludes it.
#[test]
fn a_span_that_hugs_the_wall_to_both_its_ends_lies_on_it() {
    let (eps, far) = (band().zero(), band().escalate());
    let near = [(1e-3, 0.2, 0.5 * eps), (1e-3, 0.2, 3.0 * eps)];
    for (depth, s, before) in [(11.0 * eps, 1e-4, (100.0 * far).max(1e-6))]
        .into_iter()
        .chain(near)
    {
        let at = |h: f64| ((h + depth) * (2.0 + h - depth)).sqrt() / s;
        let c = passing(1.0 - depth, s);
        let span = Span::new(&c, (at(0.0) - before, at(0.9 * eps)));
        let got = cross(&span, &wall(1.0), band());
        assert!(
            matches!(&got, Ok(found) if matches!(found.pose, Pose::Lies(_)) && found.meetings.is_empty()),
            "{depth:e} deep at {s}, from {before:e} before: {got:?}"
        );
    }
}

/// **A span on the surface from end to end lies in it on every pair of
/// kinds** (C5): a line and a unit circle through a point of a plane, a wall,
/// a sphere, a cone and a torus, at slopes of `1e-4` to `0.5` to it, over a
/// span that stands `0.9ε` off at most, with the crossing in its middle, by
/// its start, and just before it. The carrier crosses the surface there at
/// that slope, and as soon as the span runs on to `30ε` off it does not lie.
#[test]
fn a_span_on_the_surface_from_end_to_end_lies_in_it_on_every_pair() {
    let eps = band().zero();
    let (o, n, u) = (frame().origin(), frame().axis(), frame().u_ref());
    let v = n.cross(u);
    let half = core::f64::consts::FRAC_1_SQRT_2;
    let cone = Surface::Cone {
        frame: frame(),
        slope: geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    };
    let torus = Surface::Torus {
        frame: frame(),
        ring: geom::RingTorus::fixture(2.0, 0.7, Tol::witness()),
    };
    // A point of each, its normal there and a direction in it.
    let on = [
        (Surface::Plane { frame: frame() }, o + u * 0.3, n, u),
        (wall(1.0), o + u + n * 0.4, u, (v + n * 0.5).normalize()),
        (ball(1.0), o + u, u, (v + n * 0.5).normalize()),
        (
            cone,
            o + (u + n) * 1.3,
            (u - n) * half,
            (v + u + n).normalize(),
        ),
        (torus, o + u * 2.7, u, (v + n).normalize()),
    ];
    let mut read = 0;
    for (surface, p, normal, along) in on {
        for slope in [0.5, 1e-1, 1e-2, 1e-3, 1e-4_f64] {
            let dir = along * (1.0 - slope * slope).sqrt() + normal * slope;
            let line = Curve3::line(p, UnitVec3::squared(dir));
            let aside = dir.cross(normal).normalize();
            let circle = Curve3::circle(
                p + aside,
                aside.cross(dir),
                geom_core::Size::fixture(1.0),
                -aside,
            );
            // `slope·s` off, and less than `3s²/2` more by what the two bend.
            let reach = (0.4 * eps / slope).min((eps / 3.0).sqrt());
            for c in [line, circle] {
                for (from, to) in [(-1.0, 1.0), (-0.02, 1.0), (0.02, 1.0)] {
                    let label = format!("{:?} at {slope}, {from} to {to}", surface.kind());
                    let span = Span::new(&c, (from * reach, to * reach));
                    let got = cross(&span, &surface, band());
                    assert!(
                        matches!(&got, Ok(found) if matches!(found.pose, Pose::Lies(_))),
                        "{label}: {got:?}"
                    );
                    let past = 30.0 * eps / slope;
                    if past < 0.05 * slope {
                        let on = Span::new(&c, (from * reach, past));
                        let got = cross(&on, &surface, band());
                        assert!(
                            !matches!(&got, Ok(found) if matches!(found.pose, Pose::Lies(_))),
                            "{label}, on to {past:e}: {got:?}"
                        );
                    }
                    read += 1;
                }
            }
        }
    }
    assert_eq!(read, 150);
}
