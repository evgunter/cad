//! **A plane's section of a spheroid** (`plane_spheroid_section`): its
//! class, and its carrier on both surfaces, at ratios from a hundredth to
//! a hundred. Each want is worked here off the unit sphere that the
//! spheroid is a stretch of, or off its own sampled points, and not off
//! the door's formulas.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::{band, eps};
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::{Curve3, Frame, SpheroidRadii, Surface};
use geom_brep::intersect::{PlaneSpheroidSection, SectionError, plane_spheroid_section};
use geom_brep::{ClassCarrier, ComponentShape, SectionPoseRead, SectionRead};
use geom_core::lift::Stated;
use geom_core::test_support::RawEnds;
use geom_core::{Dual64, Interval, NoLane, Point3, Real, Tol, Vec3};

/// Prolate and oblate, near a sphere and far from one.
const RADII: [(f64, f64); 6] = [
    (1.0, 1.5),
    (1.5, 1.0),
    (1.0, 100.0),
    (100.0, 1.0),
    (0.01, 1.0),
    (1.0, 0.01),
];

/// The spheroid's centre, axis and a unit direction across it.
fn placed() -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    (
        Point3::new(0.4, -1.1, 0.7),
        Vec3::new(2.0, -1.0, 2.0) / 3.0,
        Vec3::new(1.0, 2.0, 0.0) / 5.0_f64.sqrt(),
    )
}

fn spheroid((a, c): (f64, f64)) -> Surface<f64> {
    let (centre, axis, across) = placed();
    Surface::Spheroid {
        frame: Frame::new(centre, axis, across),
        radii: SpheroidRadii::fixture(a, c, Tol::witness()),
    }
}

/// The unit normal `tilt` off the axis.
fn tilted(tilt: f64) -> Vec3<f64> {
    let (_, axis, across) = placed();
    axis * tilt.cos() + across * tilt.sin()
}

/// The plane of normal [`tilted`] whose offset from the centre is `d`,
/// stated at a point of it off the normal's foot.
fn plane(tilt: f64, d: f64) -> Surface<f64> {
    let (centre, axis, across) = placed();
    let n = tilted(tilt);
    let level = axis.cross(across);
    Surface::Plane {
        frame: Frame::new(centre + n * d + level * 0.3, n, level),
    }
}

/// How far the tangent planes of normal [`tilted`] stand from the centre.
fn support((a, c): (f64, f64), tilt: f64) -> f64 {
    (a * tilt.sin()).hypot(c * tilt.cos())
}

/// How far `p` is off the plane at `d`, and about how far off the
/// spheroid: its level over the level's gradient.
fn off((a, c): (f64, f64), (tilt, d): (f64, f64), p: Point3<f64>) -> (f64, f64) {
    let (centre, axis, _) = placed();
    let r = p - centre;
    let (h, rho) = (r.dot(axis), r.cross(axis).norm());
    let level = ((rho / a).powi(2) + (h / c).powi(2)).sqrt() - 1.0;
    let rate = (rho / (a * a)).hypot(h / (c * c));
    ((r.dot(tilted(tilt)) - d).abs(), (level / rate).abs())
}

fn cut(radii: (f64, f64), tilt: f64, d: f64) -> Result<PlaneSpheroidSection<f64>, SectionError> {
    plane_spheroid_section(&plane(tilt, d), &spheroid(radii), band())
}

/// The point at `turn` of the curve where the plane at `d` and the spheroid
/// meet: the unit sphere's circle on the plane's pull-back, stretched.
fn met((a, c): (f64, f64), (tilt, d): (f64, f64), turn: f64) -> Point3<f64> {
    let (centre, axis, across) = placed();
    let h = support((a, c), tilt);
    let (sin, cos) = (a * tilt.sin() / h, c * tilt.cos() / h);
    let (up, k) = (d / h, ((h - d) * (h + d)).sqrt() / h);
    let (x, y) = (k * turn.cos(), k * turn.sin());
    centre
        + across * (a * (up * sin + x * cos))
        + axis.cross(across) * (a * y)
        + axis * (c * (up * cos - x * sin))
}

/// How far `p` is from a circle, `None` of any other carrier.
fn to_circle(k: &Curve3<f64>, p: Point3<f64>) -> Option<f64> {
    let Curve3::Circle(circle) = k else {
        return None;
    };
    let (x, y, z) = circle.frame().local(p);
    Some((x.hypot(y) - circle.radius()).hypot(z))
}

/// The carrier of a cut decided to have one.
fn carrier(section: PlaneSpheroidSection<f64>, at: &str) -> Curve3<f64> {
    match section {
        PlaneSpheroidSection::Parallel(k) | PlaneSpheroidSection::Aslant(k) => k,
        other => panic!("{at}: {other:?}"),
    }
}

/// **Every cut's carrier lies on both surfaces**, all round, square to the
/// axis either way up and by every slope to along it, through the centre and
/// close under a tangent plane; and it is an ellipse wherever the slope is one.
///
/// Mutants: the two semi-axes exchanged; the centre at the foot of the
/// plane's normal; the parallel at the plane's own offset, which is its
/// height only where the normal is the axis.
#[test]
fn a_cut_lies_on_the_plane_and_on_the_spheroid() {
    for radii in RADII {
        let longest = radii.0.max(radii.1);
        for tilt in [0.0, 1e-3, 0.3, 1.2, FRAC_PI_2 - 1e-3, FRAC_PI_2, 2.0, PI] {
            let square = [0.0, PI].contains(&tilt);
            for part in [0.0, 0.5, -0.5, 0.999, -0.999] {
                let at = format!("{radii:?} tilted {tilt} at {part}");
                let d = support(radii, tilt) * part;
                if support(radii, tilt) - d.abs() < 20.0 * eps() {
                    continue;
                }
                let k = carrier(cut(radii, tilt, d).unwrap(), &at);
                if square {
                    assert!(matches!(k, Curve3::Circle(_)), "{at}: {k:?}");
                } else if tilt > 0.1 && part.abs() < 0.9 {
                    assert!(matches!(k, Curve3::Ellipse(_)), "{at}: {k:?}");
                }
                for i in 0..24 {
                    let p = k.eval(TAU * f64::from(i) / 24.0);
                    let (plane, spheroid) = off(radii, (tilt, d), p);
                    // A circle off square rests on its semi-axes' reading.
                    let read = !square && matches!(k, Curve3::Circle(_));
                    let slack = 1e-14 * (longest + 2.0) + if read { eps() } else { 0.0 };
                    assert!(plane < slack, "{at}: {plane} off the plane");
                    assert!(spheroid < slack, "{at}: {spheroid} off the spheroid");
                }
            }
        }
    }
}

/// **A cut too near square for its slope to show is the parallel**, and
/// one a little past that is the aslant section, read as a circle where
/// its semi-axes differ by less than the tolerance: on either side of each
/// choice the carrier is within the tolerance of both surfaces, and of the
/// curve where they meet, near a pole as at the equator. A slope that reads
/// in the band's gap is not shown to be none, and is aslant.
///
/// Mutants: the slope's margin taken at a ninth of itself, which calls a rim
/// nine tolerances off the parallel's the parallel; the slope levered at the
/// section's own radius, which calls the parallel a section that meets the
/// wall seventy tolerances from it near a pole; the shape's margin without
/// the slope, which mints an ellipse of equal semi-axes.
#[test]
fn a_cut_near_square_is_within_the_tolerance_of_both_surfaces() {
    for radii in RADII {
        for part in [0.0, 0.9, -0.9, 0.9999] {
            for steps in [0.1, 0.9, 1.1, 3.0, 9.0, 11.0, 30.0, 1e3] {
                // The section's radius square to the axis.
                let reach = radii.0 * (1.0_f64 - part * part).sqrt();
                // The wall's radius of curvature about the axis there.
                let bend = reach.hypot(part * radii.0 * radii.0 / radii.1);
                let tilt = steps * eps() / bend;
                let d = support(radii, tilt) * part;
                if support(radii, tilt) - d.abs() < 100.0 * eps() {
                    // Too near the tangent plane to be a cut.
                    continue;
                }
                let at = format!("{radii:?} by {steps} ε at {part}");
                let section = cut(radii, tilt, d).unwrap();
                assert_eq!(
                    matches!(section, PlaneSpheroidSection::Parallel(_)),
                    steps < 1.0,
                    "{at}: {section:?}"
                );
                let k = carrier(section, &at);
                // The section's other semi-axis is `c/h` times the level one.
                let longer = reach * (1.0 - radii.1 / support(radii, tilt)).abs();
                assert_eq!(
                    matches!(k, Curve3::Circle(_)),
                    longer < eps(),
                    "{at}: {k:?}"
                );
                for i in 0..24 {
                    let p = k.eval(TAU * f64::from(i) / 24.0);
                    let (plane, spheroid) = off(radii, (tilt, d), p);
                    let slack = eps() + 1e-14 * (radii.0.max(radii.1) + 2.0);
                    assert!(
                        plane < slack && spheroid < slack,
                        "{at}: {plane}, {spheroid}"
                    );
                    let meets = met(radii, (tilt, d), TAU * f64::from(i) / 24.0);
                    let apart = to_circle(&k, meets);
                    // A height's rounding parts them along the wall by
                    // itself over the wall's steepness.
                    let slack = slack + 1e-15 * bend / reach;
                    assert!(
                        apart.is_none_or(|by| by < 1.01 * slack),
                        "{at}: {apart:?} from where the surfaces meet"
                    );
                }
            }
        }
    }
}

/// **The gap is the plane's distance from the tangent plane beside it**:
/// touching there, at the point of the surface farthest along the normal;
/// a cut and a clear plane a hundred tolerances to either side, and no
/// verdict at three.
///
/// Mutants: the gap read on the unit sphere's scale; read against the
/// polar radius; `|d|` read as `d`.
#[test]
fn a_plane_touches_where_it_is_tangent_and_is_undecided_beside_it() {
    for radii in RADII {
        let ball = spheroid(radii);
        for tilt in [0.0, 1e-3, 0.3, 1.2, FRAC_PI_2, 2.0, PI] {
            let n = tilted(tilt);
            let h = support(radii, tilt);
            for side in [1.0, -1.0] {
                let at = format!("{radii:?} tilted {tilt}, side {side}");
                let by = |steps: f64| cut(radii, tilt, side * (h + steps * eps()));
                let PlaneSpheroidSection::TangentPoint(p) = by(0.0).unwrap() else {
                    panic!("{at}: {:?}", by(0.0));
                };
                let (plane, spheroid) = off(radii, (tilt, side * h), p);
                let slack = 1e-14 * (radii.0.max(radii.1) + 2.0);
                assert!(
                    plane < slack && spheroid < slack,
                    "{at}: {plane}, {spheroid}"
                );
                for (i, j) in (0..24).flat_map(|i| (-6..=6).map(move |j| (i, j))) {
                    let q = ball.eval(TAU * f64::from(i) / 24.0, FRAC_PI_2 * f64::from(j) / 6.0);
                    assert!((q - p).dot(n) * side < slack, "{at}: {q:?} is past {p:?}");
                }
                assert!(
                    matches!(by(100.0), Ok(PlaneSpheroidSection::Empty)),
                    "{at}: {:?}",
                    by(100.0)
                );
                carrier(by(-100.0).unwrap(), &at);
                for steps in [3.0, -3.0] {
                    assert!(
                        matches!(by(steps), Err(SectionError::Escalated(_))),
                        "{at}, by {steps}: {:?}",
                        by(steps)
                    );
                }
            }
        }
    }
    let wrong = plane_spheroid_section(&spheroid(RADII[0]), &spheroid(RADII[0]), band());
    assert!(matches!(wrong, Err(SectionError::WrongLane { .. })));
}

/// **The section at `Interval` holds the section at `f64`**, class and
/// carrier, and is as narrow as the ratio allows. A square cut far up a flat
/// spheroid is left out where the tolerance is no wider than its rounding.
#[test]
fn a_cut_over_a_box_holds_the_cut_at_a_point() {
    let lifted = |s: Surface<f64>| s.fixture_at(Stated(&<Interval as Real>::from_f64));
    for radii in RADII {
        for tilt in [0.0, 0.3, 1.2, FRAC_PI_2] {
            for part in [0.0, 0.5, -0.9] {
                let at = format!("{radii:?} tilted {tilt} at {part}");
                let d = support(radii, tilt) * part;
                // A box of a normal's rounding, over the wall's bend about the
                // axis, may be as wide as the tolerance: it shows no parallel.
                let bend = radii.0.hypot(part * radii.0 * radii.0 / radii.1);
                if tilt == 0.0 && 1e-15 * bend > eps() {
                    continue;
                }
                let point = carrier(cut(radii, tilt, d).unwrap(), &at);
                let boxed = plane_spheroid_section(
                    &lifted(plane(tilt, d)),
                    &lifted(spheroid(radii)),
                    band(),
                )
                .unwrap();
                let (PlaneSpheroidSection::Parallel(k) | PlaneSpheroidSection::Aslant(k)) = boxed
                else {
                    panic!("{at}: {boxed:?}");
                };
                for i in 0..8 {
                    let t = TAU * f64::from(i) / 8.0;
                    let (p, q) = (point.eval(t), k.eval(Interval::from_f64(t)));
                    for (x, y) in [(p.x, q.x), (p.y, q.y), (p.z, q.z)] {
                        let wide = 1e-11 * (radii.0.max(radii.1) + 1.0);
                        let near = x - wide..=x + wide;
                        assert!(
                            near.contains(&y.lo()) && near.contains(&y.hi()),
                            "{at}: {y:?}"
                        );
                    }
                }
            }
        }
    }
}

/// **A cut moves with its plane**: the tangent of the section's point under
/// the plane's offset is the difference quotient.
#[test]
fn a_cuts_tangent_is_its_difference_quotient() {
    let (centre, axis, across) = placed();
    let level = axis.cross(across);
    for radii in RADII {
        for tilt in [0.3, 1.2] {
            let h = support(radii, tilt);
            let (d, step) = (0.4 * h, 1e-6 * h);
            let fixed = |x: f64| Dual64::constant(x);
            let still = |s: Surface<f64>| s.fixture_at(Stated(&fixed));
            let lift = |v: Vec3<f64>| Vec3::new(fixed(v.x), fixed(v.y), fixed(v.z));
            let n = tilted(tilt);
            let foot = Point3::new(fixed(centre.x), fixed(centre.y), fixed(centre.z))
                + lift(n) * Dual64::variable(d);
            let moving = Surface::Plane {
                frame: Frame::new(foot, lift(n), lift(level)),
            };
            let at = format!("{radii:?} tilted {tilt}");
            let section = plane_spheroid_section(&moving, &still(spheroid(radii)), band()).unwrap();
            let PlaneSpheroidSection::Aslant(k) = section else {
                panic!("{at}: {section:?}");
            };
            for t in [0.2, 1.9, 4.0] {
                let ends = [d - step, d + step]
                    .map(|d| carrier(cut(radii, tilt, d).unwrap(), &at).eval(t));
                let want = (ends[1] - ends[0]) / (2.0 * step);
                let p = k.eval(fixed(t));
                let got = Vec3::new(p.x.deriv, p.y.deriv, p.z.deriv);
                assert!(
                    (got - want).norm() < 1e-7 * (1.0 + want.norm()),
                    "{at}, {t}: {got:?} against {want:?}"
                );
            }
        }
    }
}

/// **The section value lists the cut as the door reads it**, in either
/// order: one closed loop, a touch with its row, or nothing; and its lever is
/// the least radius of curvature of the body.
///
/// Mutant: the lever at the greatest.
#[test]
fn the_section_value_lists_a_cut_a_touch_or_nothing() {
    for radii in RADII {
        let ball = spheroid(radii);
        for tilt in [0.0, 0.8] {
            let h = support(radii, tilt);
            for part in [0.5, 1.0, 1.5] {
                let level = plane(tilt, h * part);
                for (a, b) in [(&level, &ball), (&ball, &level)] {
                    let at = format!("{radii:?} tilted {tilt} at {part}, {:?} first", a.kind());
                    let read = geom_brep::pair_section(a, b, None, None::<NoLane>, band());
                    let SectionRead::Built(section) = read.unwrap() else {
                        panic!("{at}: read elsewhere");
                    };
                    let (first, second) = section.pose().operands();
                    assert_eq!((first.kind(), second.kind()), (a.kind(), b.kind()), "{at}");
                    let listed = section
                        .counted()
                        .expect("a closed form counts its components");
                    let least = radii.0.min(radii.1).powi(2) / radii.0.max(radii.1);
                    // It rests on the sharpest bend there is.
                    let lever = section.lever().length();
                    assert!((lever / least - 1.0).abs() < 1e-12, "{at}: {lever}");
                    let touch = section.tangency().map(|z| z.decision.name());
                    match (listed, part) {
                        ([], 1.5) => assert_eq!(touch, None, "{at}"),
                        ([one], 1.0) => {
                            assert_eq!(one.shape, ComponentShape::Point, "{at}");
                            assert_eq!(touch, Some(SectionPoseRead::PlaneSpheroidGap.erased()));
                        }
                        ([one], 0.5) => {
                            assert_eq!(one.shape, ComponentShape::Loop, "{at}");
                            assert!(matches!(one.carrier, ClassCarrier::Closed(_)), "{at}");
                            assert_eq!(one.winds, [false, false], "{at}: it winds about neither");
                            assert_eq!(touch, None, "{at}");
                        }
                        other => panic!("{at}: {other:?}"),
                    }
                }
            }
        }
    }
}
