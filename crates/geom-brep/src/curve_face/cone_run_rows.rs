//! **A line's run on a cone** (`carrier_distance::ConeLine`), read by its
//! ends and its least point, and what `cross` answers from it. Every length is a multiple of the session
//! band, so the rows read the same question at each ε row.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Interval, Point3, Real, Tol, UnitVec3, Vec3};

use super::carrier_distance::{
    Between, EndRunRead, Root, Run, RunReading, between, run_on, run_reading,
};
use super::pose::{PoseRefusal, PoseRung};
use super::{CrossRefusal, CrossWhy, Crossings, OnSpan, Pose, cross, ends_agree};
use crate::curve_pair::{MeetFault, Span, SpanEnd};

const HALF_ANGLES: [f64; 3] = [0.2, 0.7, 1.3];
/// Cones along whose rulings a line crosses the axis slowly.
const NEEDLES: [f64; 3] = [1e-2, 1e-3, 1e-4];

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A frame turned off every world axis, its origin off the world's.
fn frame() -> Frame<f64> {
    let n = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let u = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
    Frame::new(Point3::new(3.0, -2.0, 5.0), n, u)
}

fn cone(half_angle: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        frame(),
        geom::ConeSlope::fixture_half_angle(half_angle),
    ))
}

/// [`cone`], or with `way` −1 the other half of its double cone.
fn cone_half(half_angle: f64, way: f64) -> Surface<f64> {
    let cone = *cone(half_angle).cone().unwrap();
    Surface::Cone(if way < 0.0 { cone.opposite() } else { cone })
}

/// The ruling at `u` of [`cone_half`], away from the apex, the outward normal
/// along it, and the direction across both.
fn at_ruling(half_angle: f64, way: f64) -> (Vec3<f64>, Vec3<f64>, Vec3<f64>) {
    let (n, u) = (frame().axis() * way, frame().u_ref());
    let (sin, cos) = half_angle.sin_cos();
    let ruling = n * cos + u * sin;
    let normal = u * cos - n * sin;
    (ruling, normal, ruling.cross(normal))
}

/// The line `off` over the cone at slant `slant`, in the plane parallel to
/// the tangent plane there, at a slope `s` off the ruling. It is nearest
/// the cone near parameter 0.
fn beside(half_angle: f64, way: f64, slant: f64, (off, s): (f64, f64)) -> Curve3<f64> {
    let (ruling, normal, across) = at_ruling(half_angle, way);
    Curve3::line(
        frame().origin() + ruling * slant + normal * off,
        UnitVec3::along(across * s + ruling * (1.0 - s * s).sqrt()),
    )
}

/// The parameter past `from`, `way` along the line, where it first stands
/// `off` over the cone, by bisection.
fn rises_to(surface: &Surface<f64>, c: &Curve3<f64>, (from, way): (f64, f64), off: f64) -> f64 {
    let over = |t: f64| crate::implicit_residual(surface, c.eval(from + way * t)) > off;
    let mut hi = 1e-9;
    while !over(hi) {
        hi *= 2.0;
    }
    let mut lo = 0.0;
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if over(mid) { hi = mid } else { lo = mid }
    }
    from + way * hi
}

/// **A touch beside an end within `ε` of the cone is that end's, and
/// inside the span where neither end is**: touches at 0.1, 1 and 10 m of
/// slant on both halves of cones of 0.2, 0.7 and 1.3 rad, at slopes of
/// `1e-2` to `0.7` off the ruling, each end `0.3ε`, `0.9ε`, `30ε` or
/// `1000ε` off. An end in the band's gap (`1.1ε` or `9ε` off) owns no
/// meeting (C5): the touch's place turns on its run there, and it refuses.
/// A touch whose own curvature is in the band refuses on a rung of its
/// pose, and fewer than a quarter do at any ε.
///
/// Mutant: a line's run on a cone unread, red (`Inside` at every end).
#[test]
fn a_touch_beside_an_end_on_a_cone_is_the_ends() {
    let eps = band().zero();
    let (mut joined, mut inside, mut open, mut gapped) = (0, 0, 0, 0);
    for half_angle in HALF_ANGLES {
        for (way, slant) in [(1.0, 0.1), (-1.0, 1.0), (1.0, 10.0)] {
            let surface = cone_half(half_angle, way);
            for s in [1e-2, 1.75e-2, 0.1, 0.7] {
                let c = beside(half_angle, way, slant, (0.0, s));
                for (near, far) in [
                    (0.3, 30.0),
                    (0.9, 1e3),
                    (30.0, 30.0),
                    (1.1, 30.0),
                    (9.0, 30.0),
                ] {
                    let in_gap = near > 1.0 && near * eps <= band().escalate();
                    for flip in [1.0, -1.0] {
                        let a = rises_to(&surface, &c, (0.0, -flip), near * eps);
                        let b = rises_to(&surface, &c, (0.0, flip), far * eps);
                        let label = format!(
                            "{half_angle} rad, half {way}, slant {slant}, slope {s}, ends {near}ε and {far}ε, {flip}"
                        );
                        let span = Span::new(&c, (a.min(b), a.max(b)));
                        let found = match cross(&span, &surface, band()) {
                            Ok(found) => found,
                            Err(refused) => {
                                let refused = refused.windows;
                                let in_band = refused.iter().all(|w| {
                                    matches!(
                                        w.why,
                                        CrossWhy::Pose(PoseRefusal::InBand {
                                            rung: PoseRung::Kappa | PoseRung::ConeLead,
                                            ..
                                        })
                                    )
                                });
                                let on_the_run = refused.iter().all(|w| {
                                    matches!(
                                        w.why,
                                        CrossWhy::Pose(PoseRefusal::InBand { diag, .. })
                                            if diag.predicate == EndRunRead::Off.erased()
                                    )
                                });
                                if in_gap && on_the_run {
                                    gapped += 1;
                                } else {
                                    assert!(in_band, "{label}: {refused:?}");
                                    open += 1;
                                }
                                continue;
                            }
                        };
                        assert!(!in_gap, "{label}: an end in the gap: {found:?}");
                        assert!(matches!(found.pose, Pose::Tangent(_)), "{label}: {found:?}");
                        let [meeting] = found.meetings.as_slice() else {
                            panic!("{label}: one meeting, got {:?}", found.meetings);
                        };
                        let owed = if flip > 0.0 {
                            SpanEnd::Start
                        } else {
                            SpanEnd::Stop
                        };
                        match meeting.on_span {
                            OnSpan::Joined { end, .. } if near < 1.0 && end == owed => joined += 1,
                            OnSpan::Inside if near > 1.0 => inside += 1,
                            got => panic!("{label}: got {got:?}"),
                        }
                    }
                }
            }
        }
    }
    let all = joined + inside + open + gapped;
    assert!(4 * open < all, "{open} of {all} touches refused");
    assert!(
        joined > all / 5 && inside > all / 8 && gapped > all / 5,
        "{joined} joined, {inside} inside, {gapped} refused at a gap end of {all}"
    );
}

/// **A run between two ends on a cone is off where it dips off between
/// them**: a line `depth` bands under the cone at its touch, on both
/// halves, across the dip and beside it.
///
/// Mutants: the least point not read, red at the deep dips; not held to
/// the run, red beside them.
#[test]
fn a_run_on_a_cone_reads_the_dip_between_its_ends_and_no_other() {
    let eps = band().zero();
    let k = band().escalate() / eps;
    for half_angle in NEEDLES.into_iter().chain(HALF_ANGLES) {
        for (way, s) in [(1.0, 1e-2), (-1.0, 0.1), (1.0, 0.7)] {
            let surface = cone_half(half_angle, way);
            for depth in [0.5, 0.9, 1.1, 0.9 * k, 1.1 * k, 100.0 * k] {
                // A dip is a dip only well inside the cone's own radius.
                if depth * eps > 0.1 * half_angle.sin() {
                    continue;
                }
                let c = beside(half_angle, way, 1.0, (-depth * eps, s));
                let at = |way: f64, off: f64| rises_to(&surface, &c, (0.0, way), off * eps);
                let label = format!("{half_angle} rad, half {way}, slope {s}, {depth}ε deep");
                let across = Run {
                    root: at(-1.0, 0.0),
                    end: at(1.0, 0.9),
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
                } else {
                    assert_eq!(read, RunReading::Off, "{label}");
                    assert!(matches!(stays, Between::Leaves), "{label}: {stays:?}");
                }
                assert_eq!(run_on(&surface, &c, across, band()), depth < 1.0, "{label}");
                for way in [1.0, -1.0] {
                    let beside = Run {
                        root: at(way, 0.0),
                        end: at(way, 0.9),
                    };
                    let read = run_reading(&surface, &c, beside, band());
                    assert_eq!(read, RunReading::On, "{label}, beside the dip");
                }
            }
        }
    }
}

/// **A run to the apex is read like any other, and one past it is off**, on
/// every cone:
///
/// - along a ruling, from the apex and back to it: on;
/// - along it on past the apex, where the other half of the double cone is:
///   off;
/// - along that ruling moved `9Kε` off, square to the cone: off;
/// - along a line leaning a fiftieth off a ruling, for `5ε` from the apex, or
///   `0.9ε` past it: on;
/// - along the axis from the apex, whose ends alone are on: off;
/// - along a line square to the axis at the apex: off a metre out.
#[test]
fn a_run_to_the_apex_is_on_and_one_past_it_is_off() {
    let far = 9.0 * band().escalate();
    let apex = frame().origin();
    for half_angle in NEEDLES.into_iter().chain(HALF_ANGLES) {
        let surface = cone(half_angle);
        let read = |c: &Curve3<f64>, (root, end): (f64, f64)| {
            let run = Run { root, end };
            (
                run_reading(&surface, c, run, band()),
                run_on(&surface, c, run, band()),
            )
        };
        let on = (RunReading::On, true);
        let (ruling, normal, _) = at_ruling(half_angle, 1.0);
        let through = |off: f64| Curve3::line(apex + normal * off, UnitVec3::along(ruling));
        for run in [(2.0, -0.5), (0.0, -1.0), (0.5, -1.0)] {
            let past = read(&through(0.0), run);
            let off = (RunReading::Off, false);
            assert_eq!(past, off, "{half_angle} rad, {run:?}");
        }
        for run in [(0.0, 1.0), (1.0, 0.0)] {
            assert_eq!(read(&through(0.0), run), on, "{half_angle} rad, {run:?}");
            let (moved, all) = read(&through(far), run);
            assert_eq!(
                (moved, all),
                (RunReading::Off, false),
                "{half_angle} rad, {run:?}, moved off"
            );
        }
        // Off the ruling by a tenth of a band's zero over a run a few long,
        // steeper than it and less steep.
        for lean in [-0.02, 0.0, 0.02] {
            let d = UnitVec3::along(ruling + normal * lean);
            for end in [-0.9, 5.0] {
                let run = (0.0, end * band().zero());
                let short = read(&Curve3::line(apex, d), run);
                assert_eq!(
                    short, on,
                    "{half_angle} rad, {lean} off the ruling, {run:?}"
                );
            }
        }
        let axis = Curve3::line(apex, UnitVec3::along(frame().axis()));
        assert_eq!(read(&axis, (0.0, 1.0)), (RunReading::Off, false));
        let square = Curve3::line(apex, UnitVec3::along(frame().u_ref()));
        assert_eq!(read(&square, (0.0, 1.0)), (RunReading::Off, false));
        // From the crossing of one half to that of the other, the line
        // passing the apex a millimetre off.
        let (_, _, across) = at_ruling(half_angle, 1.0);
        let tilt = UnitVec3::along(frame().axis() + frame().u_ref() * (0.5 * half_angle.tan()));
        let past = Curve3::line(apex + across * 1e-3, tilt);
        let root = |way: f64| {
            let half = cone_half(half_angle, way);
            let over = |t: f64| crate::implicit_residual(&half, past.eval(t));
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..200 {
                let mid = 0.5 * (lo + hi);
                if over(way * mid) > 0.0 {
                    lo = mid
                } else {
                    hi = mid
                }
            }
            way * hi
        };
        assert_eq!(
            read(&past, (root(-1.0), root(1.0))),
            (RunReading::Off, false),
            "{half_angle} rad, past the apex from one half to the other"
        );
    }
}

/// **A line steeper than the cone, or as steep, has no least point, and its
/// run is as its ends are**: lines crossing the cone from outside to
/// inside in the ruling's own plane, at angles past it by `1e-12` to 0.1
/// rad either way, whose run from a crossing to an end within `ε` is on.
/// The two ways of reading it, by a least point and by the tangents, agree
/// across the angle where they change over.
#[test]
fn a_run_near_a_rulings_steepness_reads_alike_either_way() {
    let eps = band().zero();
    for half_angle in NEEDLES.into_iter().chain(HALF_ANGLES) {
        let surface = cone(half_angle);
        let (ruling, normal, across) = at_ruling(half_angle, 1.0);
        for lean in [0.0, 1e-16, 1e-12, 1e-9, 1e-6, 1e-3, 0.1] {
            for lean in [lean, -lean] {
                for skew in [0.0, 1e-9, 1e-4] {
                    let dir = ruling + normal * lean + across * skew;
                    let c = Curve3::line(frame().origin() + ruling, UnitVec3::along(dir));
                    for off in [0.9, 20.0] {
                        for way in [1.0, -1.0] {
                            let bend = lean.abs().max(skew);
                            let end = way * (off * eps / bend.max(1e-300)).min(0.5);
                            let at = crate::implicit_residual(&surface, c.eval(end)).abs();
                            let run = Run { root: 0.0, end };
                            let read = run_reading(&surface, &c, run, band());
                            let label = format!(
                                "{half_angle} rad, lean {lean}, skew {skew}, to {end}, {at:e} off"
                            );
                            if at < 0.95 * eps {
                                assert_eq!(read, RunReading::On, "{label}");
                            } else if at > 1.05 * band().escalate() {
                                assert_eq!(read, RunReading::Off, "{label}");
                            }
                        }
                    }
                }
            }
        }
    }
}

/// **At `Interval` a run on a cone answers as at `f64`**, a root enclosed
/// widely and a line not told from as steep as the cone included:
///
/// - a touch whose root is enclosed half as far either way as the line
///   takes to leave the cone by `ε`: on;
/// - the crossing of a dip of `100Kε`, its root enclosed over tens of `ε`
///   of rise, to an end just outside it: on;
/// - that dip under a root enclosing both its crossings: neither;
/// - a ruling, from the apex and from a point past it: on.
#[test]
fn a_run_on_a_cone_answers_at_interval() {
    let eps = band().zero();
    let k = band().escalate() / eps;
    let point = |x: f64| Interval::from_bounds(x, x);
    for half_angle in NEEDLES.into_iter().chain(HALF_ANGLES) {
        let surface = cone(half_angle);
        let lifted = surface.fixture_at(geom_core::lift::Stated(&point));
        let read = |c: &Curve3<f64>, (lo, hi): (f64, f64), end: f64| {
            let run = Run {
                root: Interval::from_bounds(lo, hi),
                end: point(end),
            };
            let carrier = c.fixture_at(geom_core::lift::Stated(&point));
            run_reading(&lifted, &carrier, run, band())
        };
        for s in [1e-2, 0.1, 0.7] {
            let label = format!("{half_angle} rad, slope {s}");
            let touch = beside(half_angle, 1.0, 1.0, (0.0, s));
            let at = rises_to(&surface, &touch, (0.0, 1.0), 0.8 * eps);
            assert_eq!(
                read(&touch, (-0.5 * at, 0.5 * at), at),
                RunReading::On,
                "{label}: the touch"
            );
            let depth = 100.0 * k * eps;
            if depth > 0.1 * half_angle.sin() {
                continue;
            }
            let dip = beside(half_angle, 1.0, 1.0, (-depth, s));
            let before = rises_to(&surface, &dip, (0.0, -1.0), 0.0);
            let crossing = rises_to(&surface, &dip, (0.0, 1.0), 0.0);
            let end = rises_to(&surface, &dip, (0.0, 1.0), 0.5 * eps);
            let wide = 20.0 * eps * crossing / (2.0 * depth);
            assert_eq!(
                read(&dip, (crossing - wide, crossing + wide), end),
                RunReading::On,
                "{label}: the crossing beside a dip"
            );
            let both = read(&dip, (before, crossing), end);
            assert!(
                matches!(both, RunReading::Uncertified(Some(_))),
                "{label}: a root on either side of the dip, {both:?}"
            );
        }
        let (ruling, ..) = at_ruling(half_angle, 1.0);
        let along = Curve3::line(frame().origin(), UnitVec3::along(ruling));
        for (root, end) in [(0.5, 1.0), (1.0, 0.5), (0.0, 1.0), (1.0, 0.0)] {
            assert_eq!(
                read(&along, (root, root), end),
                RunReading::On,
                "{half_angle} rad: a ruling from {root} to {end}"
            );
        }
    }
}

/// **A line as steep as the cone is read alike whichever side of that
/// rounding puts it**: lines parallel to a ruling, or leaning off it by a
/// few rounding steps or by a thousandth of `ε` over the run, either way.
/// Each crosses the cone a metre of slant out and sinks toward `0.5ε`,
/// `5ε` or `30ε` inside it over the next 100 m, falling all the way. So
/// the run is on, neither, or off by its far end, whether or not rounding
/// names a least point far along the line.
#[test]
fn a_line_as_steep_as_the_cone_is_read_by_its_ends_over_a_hundred_metres() {
    let eps = band().zero();
    for half_angle in NEEDLES.into_iter().chain(HALF_ANGLES) {
        for way in [1.0, -1.0] {
            let surface = cone_half(half_angle, way);
            let (ruling, normal, across) = at_ruling(half_angle, way);
            for (deep, want) in [(0.5, "on"), (5.0, "neither"), (30.0, "off")] {
                let deep = deep * eps;
                let aside = (2.0 * deep * half_angle.tan()).sqrt();
                let from = frame().origin() + ruling + across * aside - normal * deep;
                for lean in [0.0, 1e-16, 1e-15, 1e-5 * eps] {
                    for lean in [lean, -lean] {
                        let c = Curve3::line(from, UnitVec3::along(ruling + normal * lean));
                        let label = format!("{half_angle} rad, half {way}, {want}, lean {lean}");
                        let run = Run {
                            root: 0.0,
                            end: 100.0,
                        };
                        let read = run_reading(&surface, &c, run, band());
                        let stays = between(&surface, &c, (0.0, 100.0), Root::Held, band());
                        let all = run_on(&surface, &c, run, band());
                        let back = Run {
                            root: 100.0,
                            end: 0.0,
                        };
                        assert_eq!(all, run_on(&surface, &c, back, band()), "{label}, back");
                        assert_eq!(all, want == "on", "{label}");
                        match want {
                            "on" => {
                                assert_eq!(read, RunReading::On, "{label}");
                                assert!(matches!(stays, Between::Stays), "{label}: {stays:?}");
                            }
                            "neither" => {
                                assert!(
                                    matches!(stays, Between::Undecided(_)),
                                    "{label}: {stays:?}"
                                );
                            }
                            _ => {
                                assert_eq!(read, RunReading::Off, "{label}");
                                assert!(matches!(stays, Between::Leaves), "{label}: {stays:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}

/// **A run beside the apex is read by how far it stands off the cone, and
/// not refused for being there**:
///
/// - from the apex and back to it, a run of no length: on;
/// - along a line parallel to a ruling, from `0.5ε`, `5ε` or `30ε` aside of
///   the apex or to there. It is farthest off there, in the apex's plane, by
///   that distance times the half angle's cosine, and is on, neither or off
///   by that;
/// - along a chord `8ε` over the apex, level or tilted either
///   way, whose ends are on the cone and not told from the apex's plane:
///   neither, since its middle is in the gap.
///
/// Mutant: the least point not read, red at the chord.
#[test]
fn a_run_beside_the_apex_is_read_by_how_far_it_stands_off() {
    let eps = band().zero();
    let apex = frame().origin();
    for half_angle in HALF_ANGLES {
        let surface = cone(half_angle);
        let (ruling, _, across) = at_ruling(half_angle, 1.0);
        let along = Curve3::line(apex, UnitVec3::along(ruling));
        let still = Run {
            root: 0.0,
            end: 0.0,
        };
        assert_eq!(run_reading(&surface, &along, still, band()), RunReading::On);
        assert!(run_on(&surface, &along, still, band()));
        for aside in [0.5, 5.0, 30.0] {
            let past = Curve3::line(apex + across * (aside * eps), UnitVec3::along(ruling));
            let off = aside * eps * half_angle.cos();
            for (root, end) in [(1.0, 0.0), (0.0, 1.0)] {
                let read = run_reading(&surface, &past, Run { root, end }, band());
                let label = format!("{half_angle} rad, {aside}ε aside, {root} to {end}: {read:?}");
                let all = run_on(&surface, &past, Run { root, end }, band());
                assert_eq!(all, off < eps, "{label}");
                if end > 0.0 {
                    // The root is held on the cone, so the end alone is read.
                    continue;
                }
                if off < eps {
                    assert_eq!(read, RunReading::On, "{label}");
                } else if off > band().escalate() {
                    assert_eq!(read, RunReading::Off, "{label}");
                } else {
                    assert!(matches!(read, RunReading::EndInGap(_)), "{label}");
                }
            }
        }
        for tilt in [0.0, 0.01, -0.01] {
            let over = apex + frame().axis() * (8.0 * eps);
            let chord = Curve3::line(
                over,
                UnitVec3::along(frame().u_ref() + frame().axis() * tilt),
            );
            let (root, end) = (
                rises_to(&surface, &chord, (0.0, -1.0), 0.0),
                rises_to(&surface, &chord, (0.0, 1.0), 0.0),
            );
            for (root, end) in [(root, end), (end, root)] {
                let label = format!("{half_angle} rad, a chord tilted {tilt}, {root} to {end}");
                let read = run_reading(&surface, &chord, Run { root, end }, band());
                assert!(
                    matches!(read, RunReading::Uncertified(Some(_))),
                    "{label}: {read:?}"
                );
                assert!(
                    !run_on(&surface, &chord, Run { root, end }, band()),
                    "{label}"
                );
            }
        }
    }
}

/// **A dip in the band's gap under a needle cone, far from its apex, is
/// neither on nor off**, over the slants and depths where the whole line's
/// least distance, read as a quotient by the line's rate across the axis,
/// rounds by more than the dip.
///
/// Mutant: that quotient read, red at the least ε.
#[test]
fn a_dip_in_the_gap_under_a_needle_cone_is_not_on() {
    let eps = band().zero();
    for (half_angle, way, slant, s, depth) in [
        (1e-3, 1.0, 600.0, 1e-3, 8.0),
        (1e-3, -1.0, 600.0, 1e-2, 2.0),
        (1e-4, -1.0, 100.0, 1e-3, 2.0),
        (1e-4, -1.0, 600.0, 1e-2, 2.0),
    ] {
        let surface = cone_half(half_angle, way);
        let c = beside(half_angle, way, slant, (-depth * eps, s));
        let run = Run {
            root: rises_to(&surface, &c, (0.0, -1.0), 0.0),
            end: rises_to(&surface, &c, (0.0, 1.0), 0.5 * eps),
        };
        let read = run_reading(&surface, &c, run, band());
        assert!(
            matches!(read, RunReading::Uncertified(Some(_))),
            "{half_angle} rad, slant {slant}, {depth}ε deep: {read:?}"
        );
    }
}

/// **A line parallel to the axis, and one level with the apex's plane, are
/// read like any other**, on every cone:
///
/// - parallel to the axis from the cone, outward or into it, till `0.9ε`,
///   `5ε` or `20ε` off: on, neither, off;
/// - in the apex's plane through the apex, and past it `0.5ε` aside, till
///   that far off, one way or both: on, neither, off;
/// - level `0.5ε` over the plane, whose ends are on the cone: on.
///
/// Mutant: a line with no nearest point read as one with, red.
#[test]
fn a_line_square_to_the_axis_or_along_it_is_read() {
    let eps = band().zero();
    let (apex, axis, u) = (frame().origin(), frame().axis(), frame().u_ref());
    let v = axis.cross(u);
    let check = |surface: &Surface<f64>, c: &Curve3<f64>, (root, end): (f64, f64), off, label| {
        let run = Run { root, end };
        let read = run_reading(surface, c, run, band());
        match off {
            0.9 => {
                assert_eq!(read, RunReading::On, "{label}");
                assert!(run_on(surface, c, run, band()), "{label}");
            }
            5.0 => assert_ne!(read, RunReading::On, "{label}"),
            _ => {
                assert_eq!(read, RunReading::Off, "{label}");
                assert_eq!(
                    between(surface, c, (root, end), Root::Held, band()),
                    Between::Leaves,
                    "{label}"
                );
            }
        }
    };
    for half_angle in NEEDLES.into_iter().chain(HALF_ANGLES) {
        let surface = cone(half_angle);
        let (sin, cos) = half_angle.sin_cos();
        for off in [0.9, 5.0, 20.0] {
            for way in [1.0, -1.0] {
                let label = format!("{half_angle} rad, {off}ε, {way}");
                for half in [1.0, -1.0] {
                    let surface = cone_half(half_angle, half);
                    let (ruling, ..) = at_ruling(half_angle, half);
                    let along = Curve3::line(apex + ruling, UnitVec3::along(axis));
                    let end = way * off * eps / sin;
                    // Past a tenth of the slant the line may have gone
                    // through the cone, or on past the apex.
                    if end.abs() < 0.1 {
                        check(&surface, &along, (0.0, end), off, format!("{label}, along"));
                    }
                }
                let end = way * off * eps / cos;
                for aside in [0.0, 0.5] {
                    let across = Curve3::line(apex + v * (aside * eps), UnitVec3::along(u));
                    // Aside of the apex the line stands off by the two
                    // offsets together.
                    if off == 0.9 && off.hypot(aside * cos) > 1.0 {
                        continue;
                    }
                    for root in [0.0, -end] {
                        let label = format!("{label}, {aside}ε aside, from {root}");
                        check(&surface, &across, (root, end), off, label);
                    }
                }
            }
        }
        let level = Curve3::line(apex + axis * (0.5 * eps), UnitVec3::along(u));
        let end = 0.5 * eps * half_angle.tan();
        check(
            &surface,
            &level,
            (-end, end),
            0.9,
            format!("{half_angle} rad, level"),
        );
    }
}

/// **A cone's foot is on it at the distance read, and its reach over a run
/// is under the reach at every foot of it** (`carrier_distance::foot`,
/// `carrier_distance::reach_over`): over runs up to a metre from
/// the apex, on both halves, and through it. At slant `L` a cone's reach is
/// `L` by the half angle's tangent. A run a centimetre long and a metre out
/// is given nine tenths of `L·sin α`, and one through the apex nothing.
///
/// Mutants: the run's half length not taken off, red through the apex; a
/// quotient by the distance from the apex, red where that is the middle.
#[test]
fn a_cones_reach_over_a_run_is_under_the_reach_at_each_foot() {
    use super::carrier_distance::{MedialDistance, foot, reach_over};
    let apex = frame().origin();
    for half_angle in NEEDLES.into_iter().chain(HALF_ANGLES) {
        for half in [1.0, -1.0] {
            let surface = cone_half(half_angle, half);
            let (ruling, normal, across) = at_ruling(half_angle, half);
            for lean in [0.0, 0.1, -0.3] {
                let dir = UnitVec3::along(ruling + across * lean);
                let c = Curve3::line(apex + normal * (0.5 * band().zero()), dir);
                for (lo, hi) in [(0.995, 1.005), (0.2, 1.0), (-1.0, 1.0), (-0.1, 0.9)] {
                    let label = format!("{half_angle} rad, {half}, {lean}, {lo} to {hi}");
                    let read = reach_over(&surface, &c, (hi, lo), band());
                    let Some(MedialDistance::Bounded(rho)) = read else {
                        panic!("{label}: {read:?}");
                    };
                    assert!(rho.is_finite(), "{label}: {rho}");
                    for k in 0..=20 {
                        let q = c.eval(lo + (hi - lo) * f64::from(k) / 20.0);
                        let near = foot(&surface, q).unwrap();
                        let (dist, at, unit) = (near.least, near.foot, near.normal);
                        assert!(
                            crate::implicit_residual(&surface, at).abs() < 1e-15,
                            "{label}"
                        );
                        assert!((at + unit * dist - q).norm() < 1e-15, "{label}");
                        if dist.abs() < band().zero() {
                            assert!(
                                rho <= (at - apex).norm() * half_angle.tan(),
                                "{label}, {k}: {rho}"
                            );
                        }
                    }
                    if lo > 0.9 && lean == 0.0 {
                        let near = half_angle.sin();
                        assert!(near < 0.02 || rho > 0.9 * near, "{label}: {rho}");
                    }
                    assert!(lo > 0.0 || rho <= 0.0, "{label}: {rho}");
                }
            }
        }
    }
}

/// **A cone's reach holds at the foot of a point the escalation off it**,
/// on either side: near a needle's axis the foot of a point outside stands
/// nearer the axis than the point by nearly all of that width, more than
/// the reach has over the lesser length it is read from.
///
/// Mutant: the escalation not taken off, red.
#[test]
fn a_cones_reach_holds_at_the_foot_of_a_point_the_escalation_off() {
    use super::carrier_distance::{MedialDistance, foot, reach_over};
    let (apex, off) = (frame().origin(), 0.99 * band().escalate());
    for half_angle in NEEDLES {
        let surface = cone(half_angle);
        for side in [1.0, -1.0] {
            let (ruling, normal, _) = at_ruling(half_angle, 1.0);
            let slant = 100.0 * off / half_angle.sin();
            let from = apex + ruling * slant + normal * (side * off);
            let c = Curve3::line(from, UnitVec3::along(ruling));
            let read = reach_over(&surface, &c, (0.0, 0.0), band());
            let Some(MedialDistance::Bounded(rho)) = read else {
                panic!("{half_angle} rad, {side}: {read:?}");
            };
            let at = foot(&surface, from).unwrap().foot;
            let reach = (at - apex).norm() * half_angle.tan();
            assert!(
                0.0 < rho && rho <= reach,
                "{half_angle} rad, {side}: {rho}, {reach}"
            );
        }
    }
}

/// **A line exactly level with the apex's plane, or enclosed about level,
/// is read by its ends where they bound it, and by its closed form where
/// not**, at `f64` and at `Interval`, over a cone about `z`:
///
/// - in the plane, passing the apex `0.5ε` aside, to `0.8ε` off or back: on;
/// - `8ε` over the plane, across the cone from `0.9ε` in to `0.9ε` out: on;
/// - `8ε` over it, a chord from the cone to the cone: neither, its middle
///   being in the gap;
/// - at 1.5 rad, enclosing a line that comes in to the apex's plane from over
///   it and ends under it, each end within `ε` of the cone at every
///   line enclosed and the crossing `1.14ε` off it at one: neither.
///
/// Mutant: the least point not read, red at `8ε`.
#[test]
fn a_line_level_with_the_apexs_plane_is_read() {
    let eps = band().zero();
    let point = |x: f64| Interval::from_bounds(x, x);
    let along_z = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let read = |half_angle: f64, from: Point3<f64>, dir: (f64, (f64, f64)), end: f64| {
        let surface = Surface::Cone(geom::Cone::at_apex(
            along_z,
            geom::ConeSlope::fixture_half_angle(half_angle),
        ));
        let boxed = surface.fixture_at(geom_core::lift::Stated(&point));
        let (across, (low, high)) = dir;
        let up = Interval::from_bounds(low, high);
        let dir = UnitVec3::along(Vec3::new(point(across), point(0.0), up));
        let over = run_reading(
            &boxed,
            &Curve3::line(from.map(point), dir),
            Run {
                root: point(0.0),
                end: point(end),
            },
            band(),
        );
        let level = Curve3::line(from, UnitVec3::along(Vec3::new(across, 0.0, 0.0)));
        let exact = run_reading(&surface, &level, Run { root: 0.0, end }, band());
        (exact, over)
    };
    let neither = |read: &RunReading| matches!(read, RunReading::Uncertified(Some(_)));
    let level = (1.0, (0.0, 0.0));
    for half_angle in HALF_ANGLES {
        let label = format!("{half_angle} rad");
        let far = 0.6 * eps / half_angle.cos();
        for (x, end) in [(0.0, far), (far, -far), (-far, 2.0 * far)] {
            let got = read(half_angle, Point3::new(x, 0.5 * eps, 0.0), level, end);
            assert_eq!(
                got,
                (RunReading::On, RunReading::On),
                "{label}, {x} to {end}"
            );
        }
        let (over, wall) = (8.0 * eps, 8.0 * eps * half_angle.tan());
        let from = |x: f64| Point3::new(x, 0.0, over);
        let short = 0.9 * eps / half_angle.cos();
        for (x, end) in [(wall - short, 2.0 * short), (wall, short)] {
            let (exact, _) = read(half_angle, from(x), level, end);
            assert_eq!(exact, RunReading::On, "{label}, {x} to {end}");
        }
        let (exact, over) = read(half_angle, from(-wall), level, 2.0 * wall);
        assert!(
            neither(&exact) && neither(&over),
            "{label}: {exact:?}, {over:?}"
        );
    }
    // In `ε` of elevation: the distance from the axis falls from 1.28 to
    // 0.97 along the run, and the height goes from 0.3 to between 0.98 and
    // −0.38. The cone is nearly flat, so the direction is nearly level and
    // its length nearly one all over the box.
    let (sin, cos) = 1.5f64.sin_cos();
    let from = Point3::new(1.28 * eps / cos, 0.0, 0.3 * eps / sin);
    let end = 0.31 * eps / cos;
    let up = 0.68 * eps / sin / end;
    let (_, over) = read(1.5, from, (-1.0, (-up, up)), end);
    assert!(neither(&over), "{over:?}");
}

/// **A line not told from as steep as the cone is read by its falls, not its
/// rises**, at `Interval`: ten metres from a point of the cone a metre out,
/// its direction enclosed from that point's ruling to the chord that comes
/// to the cone as far round the other side. Every line enclosed dips `0.9ε`
/// at most, but neither tangent shows it. So the run is neither on nor off,
/// from either end.
///
/// Mutant: the distance's rate read with its sign turned, red (on).
#[test]
fn a_line_not_told_from_a_ruling_is_read_by_its_falls() {
    let eps = band().zero();
    let point = |x: f64| Interval::from_bounds(x, x);
    // A box of directions is made of unit length again, which widens a rate
    // on a cone by its half angle's sine squared: a narrow cone's by less
    // than the band.
    for half_angle in [0.1, 0.2] {
        let surface = Surface::Cone(geom::Cone::at_apex(
            Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(half_angle),
        ))
        .fixture_at(geom_core::lift::Stated(&point));
        let (sin, cos) = half_angle.sin_cos();
        let round = (0.763 * eps / (sin * cos)).sqrt();
        for (from, run) in [(1.0, 10.0), (11.0, -10.0)] {
            let ruling = Vec3::new(sin * round.cos(), sin * round.sin(), cos);
            let (own, other) = (ruling.y, -(2.0 * from + run) / run * ruling.y);
            let aside = Interval::from_bounds(own.min(other), own.max(other));
            let dir = geom::stated_direction(ruling);
            let boxed = |x: f64| if x == dir.get().y { aside } else { point(x) };
            let c = Curve3::Line(geom::Line {
                origin: Point3::origin() + (ruling * from).map(point),
                dir: dir.fixture_at(boxed),
            });
            let got = between(&surface, &c, (point(0.0), point(run)), Root::Held, band());
            assert!(
                matches!(got, Between::Undecided(Some(_))),
                "{half_angle} rad, {run}: {got:?}"
            );
        }
    }
}

/// **A run on a cone with an end in the band's gap joins neither way, on
/// every line that has a run there** (C5), and quotes that end: from a
/// point on the cone, or from the end back to it, `1.1ε`, `5ε` or `9ε` off
/// it at the end, at `f64` and at `Interval`:
///
/// - along a ruling moved off, and from beside the apex;
/// - along a line a hundredth off a ruling's steepness, either way;
/// - along a touch at a slope of a hundredth and of 0.7;
/// - along a level line touching the cone a metre up;
/// - along a line in the apex's plane, from the apex.
///
/// Mutants: a line's end not carried into its closed form, red (on); an
/// uncertified run with such an end read as off, red.
#[test]
fn a_run_on_a_cone_to_an_end_in_the_gap_joins_neither_way() {
    let eps = band().zero();
    let point = |x: f64| Interval::from_bounds(x, x);
    let apex = Point3::origin();
    let (n, u, v) = (Vec3::unit_z(), Vec3::unit_x(), Vec3::unit_y());
    for half_angle in NEEDLES.into_iter().chain(HALF_ANGLES) {
        let surface = Surface::Cone(geom::Cone::at_apex(
            Frame::new(apex, n, u),
            geom::ConeSlope::fixture_half_angle(half_angle),
        ));
        let boxed = surface.fixture_at(geom_core::lift::Stated(&point));
        let (sin, cos) = half_angle.sin_cos();
        let (ruling, normal) = (n * cos + u * sin, u * cos - n * sin);
        for off in [1.1, 5.0, 9.0].map(|off| off * eps) {
            // From a point of the cone, `off` over or under it at `end`.
            let to_the_end = |c: Curve3<f64>| {
                let mut end = 1e-9;
                let away = |t: f64| crate::implicit_residual(&surface, c.eval(t)).abs();
                while away(end) < off {
                    end *= 2.0;
                }
                let mut lo = 0.0;
                for _ in 0..200 {
                    let mid = 0.5 * (lo + end);
                    if away(mid) < off { lo = mid } else { end = mid }
                }
                (c, 0.0, end)
            };
            let from = |at: Point3<f64>, dir: Vec3<f64>| {
                to_the_end(Curve3::line(at, UnitVec3::along(dir)))
            };
            let moved = Curve3::line(apex + normal * off, UnitVec3::along(ruling));
            let slope = |s: f64| v * s + ruling * (1.0 - s * s).sqrt();
            let lines = [
                (moved.clone(), 1.0, 2.0),
                (moved, 0.0, 1.0),
                from(apex + ruling, ruling + normal * 0.01),
                from(apex + ruling, ruling - normal * 0.01),
                from(apex + ruling, slope(0.01)),
                from(apex + ruling, slope(0.7)),
                from(apex + ruling, v),
                from(apex, u),
            ];
            for (i, (c, root, end)) in lines.into_iter().enumerate() {
                let label = format!("{half_angle} rad, line {i}, {off:e} off");
                let lifted = c.fixture_at(geom_core::lift::Stated(&point));
                for (root, end) in [(root, end), (end, root)] {
                    assert!(!run_on(&surface, &c, Run { root, end }, band()), "{label}");
                    // A root is held on the cone, so an end alone is read.
                    if crate::implicit_residual(&surface, c.eval(end)).abs() < 0.5 * eps {
                        continue;
                    }
                    let exact = run_reading(&surface, &c, Run { root, end }, band());
                    let run = Run {
                        root: point(root),
                        end: point(end),
                    };
                    let over = run_reading(&boxed, &lifted, run, band());
                    for read in [exact, over] {
                        assert!(
                            matches!(read, RunReading::EndInGap(diag)
                                if diag.predicate == EndRunRead::Off.erased()),
                            "{label}: {read:?}"
                        );
                    }
                }
            }
        }
    }
}

/// **A span's end at the apex is held by the apex the pose names**
/// (`cross`'s end pass), with no meeting beside it, at `f64` and at
/// `Interval`: lines through the apex at 0.3, 0.1 and 0.01 rad off a
/// ruling, whose near end stands at it or `0.9ε` short of it or past it.
/// An end in the band's gap (`5ε` past the apex, and so `5ε` off the cone)
/// owns no meeting (C5) and refuses. One decided off is owed none, `50ε`
/// past as well, along a line that stays `0.5ε` from the ruling's own.
///
/// Mutants: the pose's apex holding no end, red; holding every end, red.
#[test]
fn an_end_at_the_apex_is_held_by_the_poses_apex() {
    /// Whether the pose names the apex, and how many meetings; or whether
    /// an end's own reading is all that refused.
    fn seen<T: Real>(got: Result<Crossings<T>, CrossRefusal<T>>) -> Result<(bool, usize), bool> {
        got.map(|got| (matches!(got.pose, Pose::Through(_)), got.meetings.len()))
            .map_err(|got| {
                got.windows.iter().all(|w| {
                    matches!(
                        w.why,
                        CrossWhy::End { diag, .. }
                            if diag.predicate == EndRunRead::At.erased()
                    )
                })
            })
    }
    let eps = band().zero();
    let point = |x: f64| Interval::from_bounds(x, x);
    let steep = [0.3, -0.1].map(|angle: f64| (angle, &[0.0, 0.9, -0.9][..]));
    let near = [0.01, -0.01].map(|angle| (angle, &[0.0, 0.9, -0.9, 5.0, 50.0, 5e3][..]));
    for half_angle in HALF_ANGLES {
        let surface = cone(half_angle);
        let boxed = surface.fixture_at(geom_core::lift::Stated(&point));
        let (ruling, normal, _) = at_ruling(half_angle, 1.0);
        for (angle, ends) in steep.into_iter().chain(near) {
            let (sin, cos) = angle.sin_cos();
            for (&past, way) in ends.iter().flat_map(|past| [(past, 1.0), (past, -1.0)]) {
                let dir = (ruling * cos + normal * sin) * way;
                let c = Curve3::line(frame().origin(), UnitVec3::along(dir));
                let (lo, hi) = Run {
                    root: -past * eps * way,
                    end: way,
                }
                .ascending();
                let lifted = c.fixture_at(geom_core::lift::Stated(&point));
                let over = Span::new(&lifted, (point(lo), point(hi)));
                let got = (
                    seen(cross(&Span::new(&c, (lo, hi)), &surface, band())),
                    seen(cross(&over, &boxed, band())),
                );
                let owed = if past == 5.0 {
                    Err(true)
                } else {
                    Ok((true, 0))
                };
                assert_eq!(
                    got,
                    (owed, owed),
                    "{half_angle} rad, {angle} off, {past}ε past, {way}"
                );
            }
        }
    }
}

/// **A level run its bounds hold, whose end's own box reads past the
/// zero, joins neither way** (C5).
///
/// Mutant: the end's reading dropped where the bounds hold, red (on).
#[test]
fn a_level_run_whose_end_is_not_read_on_joins_neither_way() {
    let eps = band().zero();
    let iv = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
    let p = |x: f64| iv(x, 0.0);
    let frame = Frame::new(
        Point3::new(p(0.0), p(0.0), p(0.0)),
        Vec3::new(p(0.0), p(0.0), p(1.0)),
        Vec3::new(p(1.0), p(0.0), p(0.0)),
    );
    let surface = Surface::Cone(geom::Cone::at_apex(
        frame,
        geom::ConeSlope::fixture_half_angle(p(0.2)),
    ));
    let w = 0.3 * eps;
    let from = Point3::new(iv(0.0, w), iv(0.430_867_248_570_956_6 * eps, w), iv(0.0, w));
    let dir = UnitVec3::along(Vec3::new(p(1.0), p(0.0), iv(0.0, 1e-18)));
    let run = Run {
        root: p(-0.153_199_856_521_495_05 * eps),
        end: p(0.208_926_275_690_300_37 * eps),
    };
    let read = run_reading(&surface, &Curve3::line(from, dir), run, band());
    assert!(matches!(read, RunReading::EndInGap(_)), "{read:?}");
}

/// **An end given a meeting on a cone is checked against its vertex**
/// (`ends_agree`), as on a cylinder: a touch joined to the end `0.5ε` off
/// is that end's, so a vertex decided off the cone there contradicts it,
/// and one not decided off agrees.
///
/// Mutant: an end's point on a cone unread, red.
#[test]
fn a_vertex_off_a_cone_contradicts_its_ends_meeting() {
    let surface = cone(0.7);
    let c = beside(0.7, 1.0, 1.0, (0.0, 0.1));
    let end = rises_to(&surface, &c, (0.0, 1.0), 0.5 * band().zero());
    let span = Span::new(&c, (-0.5, end));
    let answer = cross(&span, &surface, band());
    let agree = |off| ends_agree(&span, &surface, &answer, ([false, off], false), band());
    assert!(agree(false).is_ok());
    let fault = agree(true);
    assert!(
        matches!(
            fault,
            Err(CrossWhy::Method {
                fault: MeetFault::Contradiction { .. },
                ..
            })
        ),
        "{fault:?}"
    );
}
