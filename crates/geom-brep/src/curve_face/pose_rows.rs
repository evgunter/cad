//! **The curve × face pose's rows** (`super::pose`): each class read
//! through [`super::cross()`] on every arm that answers it, each rung's
//! escalation pinned to its rung, and a touch's arc against the true
//! distance. Every pose is built at the band it is read at; the cases in
//! the band's gap are aimed at its middle.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::Curve3;
use geom_core::{Band, Point3, Sign, Vec3};

use super::pose::{Pose, PoseRefusal, PoseRung};
use super::{CrossRefusal, CrossWhy, Crossings, cross, pose};
use crate::curve_pair::{Span, SpanEnd};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// A depth in the middle of the band's escalation gap.
fn gap() -> f64 {
    (band().zero() + band().escalate()) / 2.0
}

fn plane(z: f64) -> geom::Surface<f64> {
    geom::Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.3, -0.2, z), Vec3::unit_z(), Vec3::unit_x()),
    }
}

fn wall(r: f64) -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

fn sphere(r: f64) -> geom::Surface<f64> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// The cone of half-angle `π/4` with its apex at the origin, up `z`.
fn cone() -> geom::Surface<f64> {
    geom::Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    ))
}

/// The ring torus `(2, 0.7)` about `z`.
fn torus() -> geom::Surface<f64> {
    geom::Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(2.0, 0.7, geom_core::Tol::witness()),
    }
}

/// The circle about `(0, 0, z)` square to `z`, of radius `r`.
fn rim(r: f64, z: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, z),
        Vec3::unit_z(),
        geom_core::Size::fixture(r),
        Vec3::unit_x(),
    )
}

fn line(origin: [f64; 3], dir: [f64; 3]) -> Curve3<f64> {
    Curve3::line(
        Point3::from_array(origin),
        geom_core::UnitVec3::along(Vec3::from_array(dir)),
    )
}

/// The span of `c` over the whole turn, or over `(t0, t1)` of a line.
fn whole(c: &Curve3<f64>) -> Span<'_, f64> {
    match c {
        Curve3::Line(_) => Span::new(c, (-3.0, 3.0)),
        _ => Span::new(c, (0.0, TAU)),
    }
}

fn read(c: &Curve3<f64>, s: &geom::Surface<f64>) -> Result<Crossings<f64>, CrossRefusal<f64>> {
    cross(&whole(c), s, band())
}

/// The class `cross` answered, as a word, or the rung it escalated on.
fn class(c: &Curve3<f64>, s: &geom::Surface<f64>) -> String {
    match read(c, s) {
        Ok(found) => match found.pose {
            Pose::Lies(_) => "Lies".into(),
            Pose::Apart => "Apart".into(),
            Pose::Tangent(_) => "Tangent".into(),
            Pose::Through(_) => "Through".into(),
            Pose::Isolated(_) => format!("Isolated({})", found.meetings.len()),
        },
        Err(refusal) => match refusal.windows[0].why {
            CrossWhy::Pose(PoseRefusal::InBand { rung, .. }) => format!("InBand({rung:?})"),
            other => format!("{other:?}"),
        },
    }
}

/// **`Lies`, on every arm that has it**: a circle in a plane, a wall's
/// ruling (its drift and offset both in the zero band), a coaxial circle
/// on a wall and on a sphere, a torus's rim and meridian, a cone's
/// generator.
#[test]
fn every_arm_reads_a_span_lying_on_its_surface() {
    let r = (0.7_f64.powi(2) + 0.0_f64).sqrt();
    let meridian = Curve3::circle(
        Point3::new(2.0, 0.0, 0.0),
        Vec3::unit_y(),
        geom_core::Size::fixture(0.7),
        Vec3::unit_x(),
    );
    let cases: [(&str, Curve3<f64>, geom::Surface<f64>); 7] = [
        ("a circle in a plane", rim(1.0, 0.0), plane(0.0)),
        (
            "a wall's ruling",
            line([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            wall(1.0),
        ),
        ("a rim of a wall", rim(1.0, 0.4), wall(1.0)),
        ("a coaxial circle on a sphere", rim(0.6, 0.8), sphere(1.0)),
        ("a torus's outer rim", rim(2.0 + r, 0.0), torus()),
        ("a torus's meridian", meridian, torus()),
        (
            "a cone's generator",
            line([0.0, 0.0, 0.0], [1.0, 0.0, 1.0]),
            cone(),
        ),
    ];
    for (label, c, s) in cases {
        assert_eq!(class(&c, &s), "Lies", "{label}");
    }
}

/// **`Apart`, on every arm**: a conic clear of a plane, a line clear of a
/// wall, a sphere and a cone, a circle clear of a wall and of a torus,
/// and a line parallel to a wall's axis off it, both through `cross`.
#[test]
fn every_arm_reads_a_span_apart_from_its_surface() {
    let cases: [(&str, Curve3<f64>, geom::Surface<f64>); 6] = [
        ("a circle clear of a plane", rim(1.0, 0.0), plane(2.0)),
        (
            "a line past a wall",
            line([3.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            wall(1.0),
        ),
        (
            "a parallel line off a wall",
            line([3.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            wall(1.0),
        ),
        (
            "a line past a sphere",
            line([0.0, 3.0, 0.0], [1.0, 0.0, 0.0]),
            sphere(1.0),
        ),
        ("a circle inside a wall", rim(0.5, 0.0), wall(1.0)),
        ("a circle in a torus's hole", rim(0.5, 0.0), torus()),
    ];
    for (label, c, s) in cases {
        assert_eq!(class(&c, &s), "Apart", "{label}");
    }
}

/// **Each rung escalates on itself**: a circle in a plane at an offset in
/// the gap (`PlaneParallel`), a wall's ruling at an offset in the gap
/// (`AxisParallel`), a rim of a wall standing in the gap all round
/// (`WithinBand`), a rim of a torus at a residual in the gap (`Coaxial`), and
/// a line grazing a wall in the gap (`Discriminant`).
#[test]
fn each_rung_escalates_on_itself() {
    let g = gap();
    let cases: [(&str, Curve3<f64>, geom::Surface<f64>, PoseRung); 5] = [
        (
            "a circle a gap off its plane",
            rim(1.0, g),
            plane(0.0),
            PoseRung::PlaneParallel,
        ),
        (
            "a ruling a gap off its wall",
            line([1.0 + g, 0.0, 0.0], [0.0, 0.0, 1.0]),
            wall(1.0),
            PoseRung::AxisParallel,
        ),
        (
            "a rim a gap off its wall",
            rim(1.0 + g, 0.3),
            wall(1.0),
            PoseRung::WithinBand,
        ),
        (
            "a rim a gap off a torus",
            rim(2.7 + g, 0.0),
            torus(),
            PoseRung::Coaxial,
        ),
        (
            "a line grazing a wall in the gap",
            line([1.0 - g, -2.0, 0.3], [0.0, 1.0, 0.0]),
            wall(1.0),
            PoseRung::Discriminant,
        ),
    ];
    for (label, c, s, rung) in cases {
        assert_eq!(class(&c, &s), format!("InBand({rung:?})"), "{label}");
    }
}

/// **A near-circle on a sphere that crosses it four times within the gap is
/// refused where it turns, by the walk**: an ellipse about the centre, its
/// semi-axes three zeros over the radius and three under, so no point of it is
/// clear of the sphere. It reads no one distance, so the pose refuses nothing.
#[test]
fn a_near_circle_that_crosses_a_sphere_within_the_gap_is_refused_at_its_turns() {
    let delta = 3.0 * band().zero();
    let ellipse = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(1.0 + delta),
        geom_core::Size::fixture(1.0 - delta),
    ));
    let said = class(&ellipse, &sphere(1.0));
    assert!(
        said.starts_with("Method { door: ConicQuadric, fault: Touch("),
        "{said}"
    );
}

/// **`Through` on both arms that have a singular point**: a line through
/// a cone's apex and a circle through it, each answering the apex as the
/// pose's datum, not as a meeting.
#[test]
fn a_span_through_a_cones_apex_is_through() {
    let tilted = Curve3::circle(
        Point3::new(0.5, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        geom_core::Size::fixture(0.5),
        Vec3::new(-1.0, 0.0, 0.0),
    );
    for (label, c) in [
        ("a line", line([-1.0, 0.0, 0.5], [1.0, 0.0, -0.5])),
        ("a circle", tilted),
    ] {
        let found = read(&c, &cone()).unwrap_or_else(|r| panic!("{label}: {r:?}"));
        let Pose::Through(apex) = found.pose else {
            panic!("{label}: {:?}", found.pose);
        };
        assert!(
            apex.point.equals_exactly(Point3::origin()),
            "{label}: the apex"
        );
        assert!(
            found
                .meetings
                .iter()
                .all(|m| (m.place.point() - Point3::origin()).norm() > band().escalate()),
            "{label}: the apex is no meeting: {:?}",
            found.meetings
        );
    }
}

/// **How near the apex a root can lie is held apart from where the apex
/// is**: a circle through a cone's apex, read a thousand turns on, where
/// one place of the parameter is wider than the spread. Read back out of
/// the two parameters `at ± spread`, the spread there is zero.
#[test]
fn a_circles_spread_at_a_cones_apex_keeps_its_size_far_along_its_turns() {
    let tilted = Curve3::circle(
        Point3::new(0.5, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        geom_core::Size::fixture(0.5),
        Vec3::new(-1.0, 0.0, 0.0),
    );
    let turn = core::f64::consts::TAU;
    let on = 1000.0 * turn;
    let span = Span::new(&tilted, (on - turn / 2.0, on + turn / 2.0));
    let found = cross(&span, &cone(), band()).unwrap_or_else(|r| panic!("{r:?}"));
    let Pose::Through(apex) = found.pose else {
        panic!("{:?}", found.pose);
    };
    assert!(apex.spread > 0.0, "{apex:?}");
    assert!(
        (apex.at + apex.spread) - apex.at < apex.spread,
        "the scene is past where the ends hold the spread: {apex:?}"
    );
}

/// **A higher-order contact escalates on `Kappa`, whatever the span**:
/// `κ` is levered by the carrier's own scale at the touch, never the
/// span's length. A line tangent to a unit wall at a slope `s` off its
/// axis has `κ = s²/r`, its sagitta over the wall's radius `s²r/2`: at
/// `s = 1e-4` that is `5e-9`, in the gap, and it escalates over the
/// whole run (levered by the run of `6`, it would read definite); at
/// `s = 1e-3` it is a definite touch over both. A conic against a plane is never so: past
/// the parallel gate its sagitta over its diameter is its whole swing
/// `2R`, past `Kε`.
#[test]
fn a_higher_order_contact_escalates_on_kappa() {
    for (slope, touches) in [(1e-4_f64, false), (1e-3, true)] {
        let c = line([1.0, 0.0, 0.0], [0.0, slope, (1.0 - slope * slope).sqrt()]);
        for span in [whole(&c), Span::new(&c, (-0.3, 0.3))] {
            let got = pose(&span, &wall(1.0), band());
            let label = format!("slope {slope} over {:?}", span.params());
            if touches {
                assert!(matches!(got, Ok(Pose::Tangent(_))), "{label}: {got:?}");
            } else {
                assert!(
                    matches!(
                        got,
                        Err(super::Undecided {
                            why: PoseRefusal::InBand {
                                rung: PoseRung::Kappa,
                                ..
                            },
                            ..
                        })
                    ),
                    "{label}: {got:?}"
                );
            }
        }
    }
}

/// **A short span far from a touch is read by the span itself**
/// (`Kappa` only where it decides): a unit hoop tangent to a plane at
/// `θ = π/2`, read over `±1e-5` about `θ = 0, 1, 2`, stands clear of the
/// touch's reach: `Apart`, never `Kappa` in band over the span's short
/// length. A line tangent to a wall, read over a metre 4 m from the touch,
/// is apart too.
#[test]
fn a_short_span_far_from_a_touch_is_apart() {
    let hoop = Curve3::circle(
        Point3::new(0.0, 0.0, -1.0),
        Vec3::unit_x(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_z(),
    );
    let touch = hoop.eval(PI / 2.0);
    assert!((touch.y + 1.0).abs() < 1e-15, "the hoop's touch: {touch:?}");
    let floor = |y: f64| geom::Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, y, 0.0), Vec3::unit_y(), Vec3::unit_x()),
    };
    for mid in [0.0, 1.0, 2.0] {
        let span = Span::new(&hoop, (mid - 1e-5, mid + 1e-5));
        let got = cross(&span, &floor(touch.y), band());
        assert!(
            matches!(
                got,
                Ok(Crossings {
                    pose: Pose::Apart,
                    ..
                })
            ),
            "about θ = {mid}: {got:?}"
        );
    }
    let l = line([1.0, -5.0, 0.0], [0.0, 1.0, 0.0]);
    let got = cross(&Span::new(&l, (8.5, 9.5)), &wall(1.0), band());
    assert!(
        matches!(
            got,
            Ok(Crossings {
                pose: Pose::Apart,
                ..
            })
        ),
        "a line tangent to a wall, read 4 m from the touch: {got:?}"
    );
}

/// **A touch just past the span whose reach falls inside it is the
/// span's end's meeting, never nothing**: a unit hoop poking `0.5e-9`
/// through a plane at `θ = 0`, read over `(2e-5, 1)`, has a true root at
/// `3.16e-5`, inside the span; a line just inside a wall the same way.
/// The span's start lies in the touch's in-band arc, so the run from the
/// touch to the start is decided on the surface throughout and the touch
/// is the start's by the span's end rule, carrying its arc: the stretch
/// of it inside the span, past the true root, is the reader's to read.
#[test]
fn a_touch_reaching_into_the_span_is_its_ends_meeting() {
    let hoop = Curve3::circle(
        Point3::origin(),
        Vec3::unit_y(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_z(),
    );
    let poke = geom::Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 1.0 - 0.5e-9),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
    };
    let l = line([1.0 - 0.5e-9, -1.0, 0.0], [0.0, 1.0, 0.0]);
    for (label, span, s) in [
        ("hoop", Span::new(&hoop, (2e-5, 1.0)), poke),
        ("line", Span::new(&l, (1.0 + 2e-5, 2.0)), wall(1.0)),
    ] {
        let got = cross(&span, &s, band());
        let start = span.params().0;
        assert!(
            matches!(
                &got,
                Ok(found) if matches!(
                    found.meetings[..],
                    [super::Meeting {
                        on_span: super::OnSpan::Joined {
                            end: crate::curve_pair::SpanEnd::Start,
                            ..
                        },
                        kind: super::MeetingKind::Touch { arc },
                        ..
                    }] if arc.0 <= start && arc.1 >= start + 3.2e-5 - 2e-5
                )
            ),
            "{label}: the start's meeting, its arc past the true root, got {got:?}"
        );
    }
}

/// A true distance from a surface.
type Distance = fn(&geom::Surface<f64>, Point3<f64>) -> f64;

/// **A touch's arc holds every span point within the band of the
/// surface**: a circle grazing a plane (and one whose swing across it is
/// `3Kε`, its arc a quarter radian wide), a line grazing a sphere and a
/// wall, each read at the true distance on a fine sampling of the span
/// about the touch.
#[test]
fn a_touchs_arc_holds_the_in_band_arc() {
    let sin = 1e-3_f64;
    let axis = Vec3::new(0.0, sin, (1.0 - sin * sin).sqrt());
    // A swing of `3Kε` across the plane: a definite touch whose arc is
    // wide, a quarter radian, where a first harmonic falls slower than its
    // quadratic and the arc's `π/2` is owed.
    let wide = 3.0 * band().escalate();
    let wide_axis = Vec3::new(0.0, wide, (1.0 - wide * wide).sqrt());
    let cases: [(&str, Curve3<f64>, geom::Surface<f64>, Distance); 4] = [
        (
            "a circle on a plane",
            Curve3::circle(
                Point3::new(0.0, 0.0, sin),
                axis,
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            ),
            plane(0.0),
            |_, p| p.z,
        ),
        (
            "a circle swinging 3Kε across a plane",
            Curve3::circle(
                Point3::new(0.0, 0.0, wide),
                wide_axis,
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            ),
            plane(0.0),
            |_, p| p.z,
        ),
        (
            "a line on a sphere",
            line([0.0, -2.0, 1.0], [0.0, 1.0, 0.0]),
            sphere(1.0),
            super::conic_oracle::distance,
        ),
        (
            "a line on a wall",
            line([1.0, -2.0, 0.3], [0.0, 1.0, 0.0]),
            wall(1.0),
            super::conic_oracle::distance,
        ),
    ];
    for (label, c, s, distance) in cases {
        let span = whole(&c);
        let got = pose(&span, &s, band());
        let Ok(Pose::Tangent(touch)) = got else {
            panic!("{label}: {got:?}");
        };
        let (t0, t1) = span.params();
        let n = 200_000;
        for k in 0..=n {
            let t = t0 + (t1 - t0) * f64::from(k) / f64::from(n);
            let near = |x: f64| {
                if matches!(c, Curve3::Line(_)) {
                    x
                } else {
                    geom_core::period::Period::angle().near(x, touch.at)
                }
            };
            let t = near(t);
            if (t - touch.at).abs() > PI - 1e-9 {
                continue;
            }
            let d = distance(&s, c.eval(t)).abs();
            if d <= band().zero() {
                assert!(
                    touch.arc.0 <= t && t <= touch.arc.1,
                    "{label}: {t} is {d:e} off the surface, outside the arc {:?}",
                    touch.arc
                );
            }
        }
    }
}

/// The cone of half-angle `alpha` with its apex at the origin, up `z`.
fn cone_of(alpha: f64) -> geom::Surface<f64> {
    geom::Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(alpha),
    ))
}

/// **A narrow cone's `F` is no residual** (`|res| ≤ |F| / floor`, the
/// floor about `sin 2α`): a line from the apex `4e-8` off a generator of
/// a cone of half-angle `0.01`, its residual `−4e-8` at the run's far
/// end, four bands, reads its apex and its lead in the zero band. It
/// does not lie on the cone: it passes through the apex
/// (`EdgeFacePose::ConeOnSurface` reads its whole reach through the
/// floor, past the band). The door's old entry does not call it on the
/// carrier.
#[test]
fn a_line_off_a_narrow_cones_generator_does_not_lie_on_it() {
    let (alpha, off) = (0.01f64, 4e-8);
    let c = line([0.0; 3], [(alpha - off).sin(), 0.0, (alpha - off).cos()]);
    let span = Span::new(&c, (0.0, 1.0));
    let got = pose(&span, &cone_of(alpha), band());
    assert!(
        matches!(got, Ok(Pose::Through(_))),
        "through the apex: {got:?}"
    );
    let Curve3::Line(l) = c else { unreachable!() };
    let old = super::line_quadric::line_quadric_roots(l, (0.0, 1.0), &cone_of(alpha), band());
    assert!(
        !matches!(old, Ok(Some(Ok(super::circle_roots::CircleRoots::On(_))))),
        "not on the carrier: {old:?}"
    );
    // On the generator itself it lies, at both half-angles' ends.
    for alpha in [0.01f64, 1.56] {
        let g = line([0.0; 3], [alpha.sin(), 0.0, alpha.cos()]);
        let got = pose(&Span::new(&g, (0.0, 1.0)), &cone_of(alpha), band());
        assert!(matches!(got, Ok(Pose::Lies(_))), "α {alpha}: {got:?}");
    }
}

/// **A narrow cone's `F` extreme in the zero band is no graze**: a circle
/// at height `1` square to the axis of a cone of half-angle `0.01` (and
/// `0.003`), its centre `1e-3` off the axis, its residual's least value
/// `±3e-8`, three bands either way: `F`'s extreme reads in the zero band,
/// and through the floor (`EdgeFacePose::ConeGraze`) it is past it.
/// A line across the cone at that height, its least residual the same,
/// reads its depth `|G|/R` in the zero band, the same way. Never
/// `Tangent`: apart above, two crossings below, or a refusal.
#[test]
fn a_circle_by_a_narrow_cone_is_not_read_tangent_off_fs_extreme() {
    for alpha in [0.01f64, 0.003] {
        for least in [3e-8, -3e-8] {
            let (sin, cos) = alpha.sin_cos();
            let r = (sin + least) / cos + 1e-3;
            let c = Curve3::circle(
                Point3::new(1e-3, 0.0, 1.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(r),
                Vec3::unit_x(),
            );
            // And a line across the axis's plane at height 1, its least
            // residual the same: its depth `|G|/R` in the zero band.
            let l = line([-0.1, (sin + least) / cos, 1.0], [1.0, 0.0, 0.0]);
            for (span, label) in [
                (whole(&c), format!("circle, α {alpha}, least {least:e}")),
                (
                    Span::new(&l, (0.0, 0.2)),
                    format!("line, α {alpha}, least {least:e}"),
                ),
            ] {
                let got = cross(&span, &cone_of(alpha), band());
                match &got {
                    Ok(found) => match found.pose {
                        Pose::Apart => assert!(least > 0.0, "{label}: {got:?}"),
                        Pose::Isolated(_) => {
                            assert!(least < 0.0 && found.meetings.len() == 2, "{label}: {got:?}");
                        }
                        _ => panic!("{label}: {got:?}"),
                    },
                    Err(refusal) => assert!(
                        matches!(
                            refusal.windows[0].why,
                            CrossWhy::Pose(PoseRefusal::InBand {
                                rung: PoseRung::Extreme | PoseRung::Discriminant,
                                ..
                            })
                        ),
                        "{label}: {got:?}"
                    ),
                }
            }
        }
    }
}

/// **A drift in the zero band still bounds the offset**
/// (`EdgeFacePose::AxisOffset` reads `at_mid ± drift/2`): a line along
/// a wall's axis, `0.8ε` off the wall at its middle and drifting `0.8ε`
/// over its run, reads its drift in the zero band, its middle in it too,
/// and its far end `1.2ε` off, in the gap: it refuses on the axis-parallel
/// rung, never `Lies`.
#[test]
fn an_axis_parallel_line_reads_its_offset_with_its_drift() {
    let eps = band().zero();
    let l = line([1.0 + 0.4 * eps, 0.0, 0.0], [0.8 * eps, 0.0, 1.0]);
    let got = pose(&Span::new(&l, (0.0, 1.0)), &wall(1.0), band());
    assert!(
        matches!(
            got,
            Err(super::Undecided {
                why: PoseRefusal::InBand {
                    rung: PoseRung::AxisParallel,
                    ..
                },
                ..
            })
        ),
        "{got:?}"
    );
}

/// **A circle parallel to a torus's axis in the plane of its tube's top
/// grazes it and refuses** (`super::pose`'s parallel arm): its plane's
/// depth into the tube reads in the zero band, and its extremes stand on
/// either side of the centre circle, one over the hole and one beyond:
/// two touches the band cannot call, never `Apart`.
#[test]
fn a_circle_grazing_a_tubes_top_across_its_centre_circle_refuses() {
    let c = Curve3::circle(
        Point3::new(2.0, 0.0, 0.7),
        Vec3::unit_z(),
        geom_core::Size::fixture(0.5),
        Vec3::unit_x(),
    );
    let got = pose(&whole(&c), &torus(), band());
    assert!(
        matches!(
            got,
            Err(super::Undecided {
                why: PoseRefusal::InBand {
                    rung: PoseRung::Contour,
                    ..
                },
                ..
            })
        ),
        "{got:?}"
    );
}

/// **A pair the band cannot part is one window, neither found**
/// (`super::cross::place`): two roots `1e-12` apart along a line are
/// within the band of each other by their chord, so the placement keeps
/// neither as a meeting and refuses one window over both; the found
/// meetings sit outside every window.
#[test]
fn a_pair_the_band_cannot_part_is_one_window() {
    let l = line([0.0; 3], [1.0, 0.0, 0.0]);
    let span = Span::new(&l, (0.0, 1.0));
    let placed = super::cross::place(
        &span,
        &[0.5, 0.5 + 1e-12],
        &[],
        &|_| super::carrier_distance::RunReading::Off,
        band(),
    );
    assert!(
        placed.meetings.is_empty() && placed.refused.len() == 1,
        "{:?} {:?}",
        placed.meetings,
        placed.refused.iter().map(|r| r.0).collect::<Vec<_>>()
    );
    let (window, ..) = placed.refused[0];
    assert!(window.0 <= 0.5 && window.1 >= 0.5 + 1e-12, "{window:?}");
}

/// **A touch past the span is read by its reach at `Kε`, and its window
/// is what that reach covers**: a unit hoop exactly tangent to a plane at
/// `θ = 0`, read over `(s, 1)` for `s` from `1e-4` to `2e-4`. Its points
/// from `s` to `√(2Kε) ≈ 1.41e-4` stand within `Kε` of the plane, in the
/// band's gap: none may read as decided. So the span is not `Apart` while
/// any is on it, and its window holds every one of them; no window is a
/// point.
#[test]
fn a_touch_past_the_span_is_windowed_by_its_reach() {
    let hoop = Curve3::circle(
        Point3::origin(),
        Vec3::unit_y(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_z(),
    );
    let top = geom::Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
    };
    for k in 0..=10 {
        let s = 1e-4 + 1e-5 * f64::from(k);
        let got = cross(&Span::new(&hoop, (s, 1.0)), &top, band());
        let gap: Vec<f64> = (0..=1000)
            .map(|i| s + (2e-4 - s) * f64::from(i) / 1000.0)
            .filter(|&t| 1.0 - t.cos() < band().escalate())
            .collect();
        match &got {
            Ok(found) => assert!(
                gap.is_empty() && found.meetings.is_empty(),
                "s = {s:e}: decided over points in the gap, {got:?}"
            ),
            Err(refusal) => {
                assert!(
                    refusal.windows.iter().all(|w| w.window.1 > w.window.0),
                    "s = {s:e}: a point window, {got:?}"
                );
                for t in gap {
                    assert!(
                        refusal
                            .windows
                            .iter()
                            .any(|w| w.window.0 <= t && t <= w.window.1),
                        "s = {s:e}: {t:e}, in the gap, outside every window: {got:?}"
                    );
                }
            }
        }
    }
}

/// The far-centred conic graze rows' readings: `(wrong, of them beyond
/// the escalation, definite)` of the poses read. Each pose is a graze
/// from [`crate::curve_pair::far_graze_rows::graze`] (an ellipse of
/// semi-axes `far` and `far/3`, held at its centre or on its arc, grazed
/// at any angle round the turn by a point in the box) against a plane
/// through that point, its normal the ellipse's in-plane normal there
/// tilted out of the ellipse's plane, its stored origin by the arc and its
/// gap within twice the band's escalation. Judged exactly on the stored
/// data ([`crate::curve_pair::far_graze_rows::judge`]). The run is the whole turn,
/// or (`part`) one that holds the graze, from a tenth of a radian to most of a
/// turn, whose ends stand far off the plane.
fn far_centre_conic_grazes(
    far: f64,
    arc_held: bool,
    (part, poses): (bool, usize),
) -> (usize, usize, usize) {
    use crate::curve_pair::far_graze_rows::{band, graze, judge};
    let band = band();
    let mut rng = test_utils::fuzz::start("curve_face::far_centre_conic_grazes");
    let (mut wrong, mut beyond, mut definite) = (0, 0, 0);
    for _ in 0..test_utils::fuzz::scaled(poses) {
        let g = graze(&mut rng, far, arc_held);
        let tilt = rng.range(-1.2, 1.2);
        let n = (g.outward * tilt.cos() + g.axis * tilt.sin()).normalize();
        let w = n.cross(g.along).normalize();
        let gap = rng.range(-2.0, 2.0) * band.escalate();
        let plane = geom::Frame::new(g.crest + n * gap + w * rng.range(-3.0, 3.0), n, w);
        let run = if part {
            let at = g.conic.conic().unwrap().param_in(g.crest, (0.0, TAU));
            let [back, on] = [0, 1].map(|_| rng.log_uniform(0.1, 3.0));
            [(at - back, at + on), (at + on, at - back)][rng.below(2)]
        } else {
            (0.0, TAU)
        };
        let span = Span::new(&g.conic, run);
        let read = match pose(&span, &geom::Surface::Plane { frame: plane }, band) {
            Ok(Pose::Isolated(_)) => Some(true),
            Ok(Pose::Apart) => Some(false),
            _ => None,
        };
        if let Some(meets) = read {
            definite += 1;
            let (w, b) = judge(g.stored, (plane.origin(), plane.axis()), meets, band);
            wrong += usize::from(w);
            beyond += usize::from(b);
        }
    }
    (wrong, beyond, definite)
}

/// **A graze of a far-centred conic is read wrong nowhere**: an ellipse
/// of semi-axes of the order `far`, held at its centre or on its arc,
/// whose height above a plane grazing it at any angle round the turn has
/// an amplitude and an offset each of the order `far` and a belly of the
/// band's order. The pose charges no rounding (`[simple.conditioned]`),
/// so no reading may be definite where the exact belly is not.
#[test]
fn a_graze_of_a_far_centred_conic_is_read_wrong_nowhere() {
    let got: Vec<_> = [false, true]
        .into_iter()
        .flat_map(|held| {
            [1e4, 1e5, 1e6]
                .map(|far| (held, far, far_centre_conic_grazes(far, held, (false, 2000))))
        })
        .collect();
    println!("(arc-held, far, (wrong, beyond the escalation, definite)): {got:?}");
    assert!(
        got.iter().all(|g| g.2.0 == 0),
        "read wrong: {got:?}; {}",
        test_utils::fuzz::replay()
    );
}

/// **A far-centred conic's run that holds a graze is read wrong nowhere**: as
/// [`a_graze_of_a_far_centred_conic_is_read_wrong_nowhere`], over part of the turn
/// and in either direction. Red where the run's nearest point is read as the sum of
/// two terms of the conic's size, about whatever point.
#[test]
fn a_run_of_a_far_centred_conic_that_holds_a_graze_is_read_wrong_nowhere() {
    let got: Vec<_> = [false, true]
        .into_iter()
        .flat_map(|held| {
            [1e4, 1e6].map(|far| (held, far, far_centre_conic_grazes(far, held, (true, 250))))
        })
        .collect();
    assert!(
        got.iter().all(|g| g.2.0 == 0),
        "(arc-held, far, (wrong, beyond the escalation, definite)): {got:?}; {}",
        test_utils::fuzz::replay()
    );
}

/// **A line drifting off a wall's axis by a gap in the band is apart where
/// its offset clears that drift**: a unit run along `z` tilted so its
/// distance from the axis moves by a gap in the band over the run, 3 m out
/// from a unit wall. The axis-parallel rung reads the drift in its gap, and
/// the offset `|at_mid| − half_drift`, the distance's 1-Lipschitz bound,
/// decides it `Apart`. Mutant: the gap read as the rung's refusal, red.
#[test]
fn a_line_drifting_in_band_off_a_walls_axis_is_apart_where_it_clears() {
    let drift = gap();
    let carrier = line([4.0, 0.0, 0.0], [drift, 0.0, 1.0]);
    let span = Span::new(&carrier, (0.0, 1.0));
    let got = pose(&span, &wall(1.0), band());
    assert!(matches!(got, Ok(Pose::Apart)), "{got:?}");
}

/// The wall's own rim on a tilted wall stored `far` metres back along
/// its axis from the rim's centre (`topo`'s `slit` billion-metre row's
/// pose), and the rim's centre's exact distance from the wall's stored
/// axis line, read in exact rationals off the stored numbers.
fn tilted_wall_rim(far: f64) -> (geom::Surface<f64>, Curve3<f64>, f64) {
    use crate::exact_q::Q;
    let axis = Vec3::new(0.3, 0.4, 0.75_f64.sqrt());
    let seam = Vec3::new(axis.z, 0.0, -axis.x);
    let centre = Point3::new(0.1, -0.2, 0.3);
    let frame = geom::Frame::new(centre - axis * far, axis, seam);
    let wall = geom::Surface::Cylinder {
        frame,
        radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
    };
    let rim = Curve3::Circle(geom::Circle::new(
        geom::Frame::new(centre, axis, seam),
        geom_core::Size::fixture(0.5),
    ));
    let q3 = |v: Vec3<f64>| [Q::of(v.x), Q::of(v.y), Q::of(v.z)];
    let (o, w) = (q3(frame.origin() - Point3::origin()), q3(frame.axis()));
    let c = q3(centre - Point3::origin());
    let d: [Q; 3] = core::array::from_fn(|i| c[i].sub(&o[i]));
    let dot = |x: &[Q; 3], y: &[Q; 3]| x[0].mul(&y[0]).add(&x[1].mul(&y[1])).add(&x[2].mul(&y[2]));
    let along = dot(&d, &w).div(&dot(&w, &w));
    let perp: [Q; 3] = core::array::from_fn(|i| d[i].sub(&w[i].mul(&along)));
    (wall, rim, dot(&perp, &perp).ratio(&Q::of(1.0)).sqrt())
}

/// **A wall's own rim stored within the reach reads on**, and one past it
/// refuses at the kernel's limit: the tilted wall stored `0.9` of the
/// reach back along its axis, and `1 mm` short of the reach by the rim's
/// farthest point (`√(far² + r²)`: the rim is square to the axis), the
/// rim's centre within the zero band of the wall's stored axis line
/// exactly, reads `Lies`; stored `1 mm` past it, and `1e9` m back, it
/// refuses ([`super::pose::within_reach`],
/// [`crate::AnalyticRung3Refusal::PastReach`]), whatever the stored offset.
/// Red where the reach refuses inside the box's diagonal, where the lever
/// is read longer than the rim stands, or where the far wall's frame is
/// read.
#[test]
fn a_walls_own_rim_reads_on_within_the_reach_and_refuses_past_it() {
    let b = band();
    let reach = super::pose::STORED_FRAME_REACH;
    let far_of = |lever: f64| (lever * lever - 0.25).sqrt();
    let just_under = far_of(reach - 1e-3);
    for far in [0.9 * reach, just_under] {
        let (wall, rim, off) = tilted_wall_rim(far);
        assert!(
            off <= b.zero(),
            "far {far}: the stored offset {off:e} is past the band"
        );
        let span = Span::new(&rim, (0.0, TAU));
        let got = pose(&span, &wall, b);
        assert!(
            matches!(got, Ok(Pose::Lies(_))),
            "far {far}: the wall's own rim within the reach: {got:?}"
        );
    }
    for far in [far_of(reach + 1e-3), 1e9] {
        let (wall, rim, _) = tilted_wall_rim(far);
        let span = Span::new(&rim, (0.0, TAU));
        let got = pose(&span, &wall, b).map_err(|u| u.why);
        assert!(
            matches!(
                got,
                Err(PoseRefusal::KernelLimit(
                    crate::AnalyticRung3Refusal::PastReach { .. }
                ))
            ),
            "the wall stored {far:e} m back: {got:?}"
        );
    }
}

/// **A line near-tangent to a wall, trimmed just short of the touch,
/// meets it at that end** (`pose`'s `reaches`, `carrier_distance::ConvexLine`):
/// a unit wall, a line through `(1, 0, 0)` at a slope of 0.0175 off its
/// axis (1°), touching the wall there; the span from 2.5 mm before the
/// touch, where the line stands 0.99 ε off the wall, to 81 mm past it,
/// at ε 1e-9. The touch is inside the span, and its run to the near end
/// stays within `ε` of the wall, so the touch is that end's one meeting,
/// its run from the end to the touch.
#[test]
fn a_near_tangent_line_trimmed_beside_its_touch_meets_the_wall_at_that_end() {
    let slope = 0.0175_f64;
    let c = line([1.0, 0.0, 0.0], [0.0, slope, (1.0 - slope * slope).sqrt()]);
    // The line stands `s²t²/2r` off the wall `t` from the touch.
    let k = slope * slope / 2.0;
    let (before, after) = (
        (0.99 * band().zero() / k).sqrt(),
        (1e3 * band().zero() / k).sqrt(),
    );
    assert!((2.4e-3..2.6e-3).contains(&before) && (0.08..0.082).contains(&after));
    let span = Span::new(&c, (-before, after));
    let found = cross(&span, &wall(1.0), band()).unwrap();
    assert!(matches!(found.pose, Pose::Tangent(_)), "{found:?}");
    let [meeting] = found.meetings.as_slice() else {
        panic!("one meeting, got {:?}", found.meetings);
    };
    let super::OnSpan::Joined { end, run, .. } = meeting.on_span else {
        panic!("the start's by its run, got {:?}", meeting.on_span);
    };
    assert_eq!(end, crate::curve_pair::SpanEnd::Start);
    assert!(
        run.0 == -before && run.1.abs() < 1e-9,
        "from the start to the touch, got {run:?}"
    );
}

/// The clamped cubic on uneven knots through a control net at the heights
/// `z`, winding in `x` and `y`, with the weights `w`.
fn winding(z: [f64; 5], w: [f64; 5]) -> Curve3<f64> {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0, 1.0];
    let at = [[0.0, 0.0], [0.5, 1.0], [1.0, -0.4], [1.5, 0.8], [2.0, 0.1]];
    let control = at.iter().zip(z).map(|(&[x, y], z)| Point3::new(x, y, z));
    Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            geom_core::spline::Knots::from(
                geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
            ),
            control.collect(),
            w.to_vec(),
        )
        .unwrap(),
    ))
}

/// **A spline whose net is in a plane lies in it**: a net within the
/// band's zero, rational or not, is [`Pose::Lies`] with no meeting. One
/// control point off the plane that lifts the curve into the band's gap, or
/// past it, on either side, is not, though every other stands in the plane;
/// and no analytic surface but a plane is read so.
#[test]
fn a_spline_lies_in_a_plane_where_its_net_does() {
    let (zero, k) = (band().zero(), band().escalate());
    let flat = [1.0; 5];
    let lies = |c: &Curve3<f64>, s: &geom::Surface<f64>| {
        matches!(
            pose(&Span::new(c, (0.0, 1.0)), s, band()),
            Ok(Pose::Lies(_))
        )
    };
    for w in [flat, [1.0, 0.6, 2.0, 0.8, 1.0]] {
        let near = winding([0.5 * zero, -0.5 * zero, 0.0, 0.9 * zero, 0.0], w);
        assert!(
            lies(&near, &plane(0.0)),
            "a net within the zero, weights {w:?}"
        );
        let got = cross(&Span::new(&near, (0.0, 1.0)), &plane(0.0), band());
        assert!(
            matches!(&got, Ok(Crossings { pose: Pose::Lies(_), meetings }) if meetings.is_empty()),
            "it meets the plane nowhere apart from lying in it: {got:?}"
        );
        for off in [gap(), 2.0 * k, 1e-3].into_iter().flat_map(|d| [d, -d]) {
            for i in 0..5 {
                let mut z = [0.0; 5];
                z[i] = off;
                let c = winding(z, w);
                assert!(!lies(&c, &plane(0.0)), "control point {i} at {off:e}");
            }
        }
    }
    let on_axis = winding([0.0; 5], flat);
    for s in [wall(1.0), sphere(1.0), cone(), torus()] {
        assert!(!lies(&on_axis, &s), "{:?}", s.kind());
    }
}

/// **A spline lies in a plane its net stands off, where the curve is within
/// the zero**: weighed at `1e-6`, a control point `1e-3` up lifts the net
/// past the band and the curve by less than `1e-9`, which the net's pieces
/// show. Weighed at one, it lifts the curve too, and the span is not in
/// the plane.
#[test]
fn a_spline_in_a_plane_is_read_past_a_light_control_point() {
    for (w, within) in [(1e-6, true), (1.0, false)] {
        let c = winding([0.0, 0.0, 1e-3, 0.0, 0.0], [1.0, 1.0, w, 1.0, 1.0]);
        let farthest = (0..=1000)
            .map(|k| c.eval(f64::from(k) / 1000.0).z.abs())
            .fold(0.0, f64::max);
        assert_eq!(farthest < band().zero(), within, "{farthest:e} off");
        let posed = pose(&Span::new(&c, (0.0, 1.0)), &plane(0.0), band());
        assert_eq!(matches!(posed, Ok(Pose::Lies(_))), within, "{posed:?}");
    }
}

/// **A spline lies in a plane over the span it is read on**: one whose last
/// control point alone leaves the plane is in it up to its interior knot,
/// and not past it.
#[test]
fn a_spline_lies_in_a_plane_over_its_own_span() {
    let c = winding([0.0, 0.0, 0.0, 0.0, 0.5], [1.0; 5]);
    let lies = |t0: f64, t1: f64| {
        matches!(
            pose(&Span::new(&c, (t0, t1)), &plane(0.0), band()),
            Ok(Pose::Lies(_))
        )
    };
    assert!(lies(0.0, 0.4), "up to the knot");
    assert!(!lies(0.0, 1.0), "the whole of it");
    assert!(!lies(0.4, 1.0), "past the knot");
}

/// **A spline that crosses a plane has an answer from its cover**: that it is
/// off the plane, at a point as over a box, and no question of it is left
/// without one. A drive refuses a witness that leaves such a question. Red where
/// a cover off the plane ends unanswered.
#[test]
fn a_spline_across_a_plane_is_answered_off_it() {
    fn read<T: crate::ScalarLanes>(up: T) -> geom_core::k_stats::Recorded {
        let Curve3::Nurbs(net) = winding([-0.5, -0.3, 0.1, 0.3, 0.5], [1.0; 5]) else {
            panic!("a net");
        };
        let c = Curve3::Nurbs(std::sync::Arc::new(net.fixture_at(T::from_f64)));
        let floor = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(T::zero(), T::zero(), up),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
        };
        let bracket = geom_core::k_stats::Bracket::open();
        let got = cross(&Span::new(&c, (T::zero(), T::one())), &floor, band());
        assert!(
            matches!(&got, Ok(met) if met.meetings.len() == 1),
            "{got:?}"
        );
        bracket.finish()
    }
    let (asked, door) = (
        super::pose::SplinePlaneRead::InPlane.erased(),
        geom_core::k_stats::DoorRead::Unanswered.erased(),
    );
    let w = 0.1 * band().zero();
    let over = read(geom_core::Interval::from_bounds(-w, w));
    for (record, at) in [(read(0.0), "at a point"), (over, "over a box")] {
        let said = |name| {
            let of = record.verdicts.iter().filter(|v| v.predicate == name);
            of.map(|v| v.sign).collect::<Vec<_>>()
        };
        assert_eq!(said(asked), [Sign::Positive], "{at}");
        assert_eq!(said(door), [], "{at}");
    }
}

/// The line from height `h0` to height `h1` over the plane `z = 0`, a metre
/// along `x`: what `read` answers of it, the verdicts recorded, and whether
/// nothing was left open.
fn over_the_floor<T: crate::ScalarLanes, R>(
    (h0, h1): (T, T),
    read: impl FnOnce(&Span<'_, T>, &geom::Surface<T>) -> R,
) -> (R, Vec<(geom_core::Predicate, Sign)>, bool) {
    let start = Point3::new(T::zero(), T::zero(), h0);
    let along = Point3::new(T::one(), T::zero(), h1) - start;
    let carrier = Curve3::line(start, geom_core::UnitVec3::along(along));
    let floor = geom::Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let bracket = geom_core::k_stats::Bracket::open();
    let got = read(&Span::new(&carrier, (T::zero(), along.norm())), &floor);
    let log = bracket.finish();
    let said = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
    (got, said, log.escalations.is_empty())
}

/// **A line clear of a plane is clear whichever way it leans, and its
/// record says that alone.** A line `0.16` m over a plane, level, leaning by
/// a drift in the band's gap, and leaning by `1e-3`; then a box of them,
/// level at the nominal and at no other member. Each answers clear with one
/// verdict and nothing open. Red where the drift is asked first: the box
/// leaves it open, and the level line and the leaning one record two
/// decisions.
#[test]
fn a_line_clear_of_a_plane_records_that_alone_however_it_leans() {
    fn clear<T: crate::ScalarLanes>(heights: (T, T)) {
        let (got, said, closed) = over_the_floor(heights, |span, floor| cross(span, floor, band()));
        let row = super::pose::EdgeFacePose::PlaneRun.erased();
        assert!(
            matches!(&got, Ok(found) if matches!(found.pose, Pose::Apart)),
            "{heights:?}: {got:?}"
        );
        assert_eq!(said, [(row, Sign::Positive)], "{heights:?}");
        assert!(closed, "{heights:?}");
    }
    for lean in [0.0, gap(), -gap(), 1e-3, -1e-3] {
        clear((0.16, 0.16 + lean));
        clear((-0.16, -0.16 + lean));
    }
    let at = geom_core::Interval::from_bounds;
    for half in [3e-6, 1e-3] {
        clear((at(0.16, 0.16), at(0.16 - half, 0.16 + half)));
    }
}

/// **An end in the band's gap is left open, and the line still meets the
/// plane elsewhere or not at all**: a line leaving a plane from `end` at one
/// end, past the band at the other, on either side. The pose answers by the
/// drift, and `cross` refuses for the end, never clear and never whole on
/// the pose. Red where an end left open refuses the pose.
#[test]
fn a_line_with_an_end_in_the_gap_is_refused_at_that_end() {
    for far in [0.2, -0.2] {
        let carrier = line([0.0, 0.0, gap()], [1.0, 0.0, far]);
        let span = Span::new(&carrier, (0.0, 1.0));
        assert!(
            matches!(pose(&span, &plane(0.0), band()), Ok(Pose::Isolated(_))),
            "{far}"
        );
        let got = cross(&span, &plane(0.0), band());
        let Err(CrossRefusal { windows, .. }) = &got else {
            panic!("{far}: {got:?}");
        };
        let [window] = &windows[..] else {
            panic!("{far}: {windows:?}");
        };
        assert!(
            matches!(
                window.why,
                CrossWhy::End {
                    end: SpanEnd::Start,
                    ..
                }
            ) && window.window.1 < 0.5,
            "{far}: {window:?}"
        );
    }
}

/// **A line that ends on a plane far from the world's origin meets it at
/// that end**: a metre along `x`, falling one to seven times the band's
/// escalation onto a plane `700` m up. Its root is the end to its chord, and not a
/// point beside it that a run joins to the end. Red where the line's height
/// is read off a point formed first, which rounds at the size of its
/// coordinates and moves so shallow a root by microns.
#[test]
fn a_line_ending_on_a_plane_far_out_meets_it_at_that_end() {
    let up = 700.0;
    for step in 0..16 {
        let fall = (1.03 + 0.37 * f64::from(step)) * band().escalate();
        let start = Point3::new(0.0, 0.0, up + fall);
        let along = Point3::new(1.0, 0.0, up) - start;
        let carrier = Curve3::line(start, geom_core::UnitVec3::along(along));
        let span = Span::new(&carrier, (0.0, along.norm()));
        let got = cross(&span, &plane(up), band());
        let ends = |found: &Crossings<f64>| {
            let at = |m: &super::Meeting<f64>| matches!(m.on_span, super::OnSpan::End(_));
            found.meetings.len() == 1 && found.meetings.iter().all(at)
        };
        assert!(
            matches!(&got, Ok(found) if ends(found)),
            "{fall:e}: {got:?}"
        );
    }
}

/// **A box of lines and its member's poses say alike whether the line lies on
/// the plane, and record alike**, where neither leaves anything open: drawn
/// end heights zero, about either edge of the band, or past it, each end a
/// box of up to twice the band's escalation or a millimetre. A box with an
/// end reaching into the band's gap answers by the drift where its member
/// stands clear. Red where the record says which of the two answered.
#[test]
fn a_box_of_lines_and_its_member_pose_alike_against_a_plane() {
    use test_utils::fuzz;
    fn lies<T: crate::ScalarLanes>(
        heights: (T, T),
    ) -> (Option<bool>, Vec<(geom_core::Predicate, Sign)>, bool) {
        over_the_floor(heights, |span, floor| {
            let got = pose(span, floor, band());
            got.ok().map(|pose| matches!(pose, Pose::Lies(_)))
        })
    }
    let mut rng = fuzz::start("line-plane-box-and-member");
    let (zero, escalate) = (band().zero(), band().escalate());
    for _ in 0..fuzz::scaled(2000) {
        let mut ends = [(0.0, 0.0); 2].map(|_| {
            let size = [0.0, zero, 1.1 * zero, 1.1 * escalate, 30.0 * escalate, 1.0][rng.below(6)];
            let half = [0.0, zero, 2.0 * escalate, 1e-3][rng.below(4)] * rng.unit();
            (rng.range(-size, size), half)
        });
        if rng.below(3) == 0 {
            ends[1].0 = ends[0].0;
        }
        let at = |(x, half)| geom_core::Interval::from_bounds(x - half, x + half);
        let whole = lies((at(ends[0]), at(ends[1])));
        let mut pick = |(x, half): (f64, f64)| [x - half, x, x + half][rng.below(3)];
        let member = lies((pick(ends[0]), pick(ends[1])));
        if whole.2 && member.2 {
            assert_eq!(whole, member, "{ends:?}; {}", fuzz::replay());
        }
    }
}
