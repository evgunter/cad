//! **A coaxial pair touches along the circle its meridian profiles are
//! tangent at** (`geom_brep::coaxial_tangent`,
//! `geom_brep::shared_curves`), for a cone against a sphere or
//! a torus and for two tori, in either order.
//!
//! The first promises that the circle is all of where the two whole
//! surfaces meet; the second lists each circle they touch along, and of a
//! cone promises nothing past it. They part where a torus touches one nappe
//! of a cone and meets the other.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf::section_residual;
use crate::shared::tol::band;
use geom::{ConeSlope, Curve3, Frame, Radius, RingTorus, Surface};
use geom_brep::{
    Beside, CoaxialTangent, CurveKind, CurveUnread, ExtentBall, SectionError, SharedCurve,
    SharedCurveTag, coaxial_tangent, coaxial_touch_sites, shared_curves,
};
use geom_core::test_support::fixture_lever;
use geom_core::{Point3, Tol, Vec3};

fn at(x: f64, z: f64) -> Frame<f64> {
    Frame::new(Point3::new(x, 0.0, z), Vec3::unit_z(), Vec3::unit_x())
}

/// The cone of half angle `degrees` with its apex at the origin.
fn cone(degrees: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        at(0.0, 0.0),
        ConeSlope::fixture_half_angle(degrees.to_radians()),
    ))
}

fn ball((x, z): (f64, f64), r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: at(x, z),
        radius: Radius::fixture(r, Tol::witness()),
    }
}

/// The torus whose tube of radius `r` is centred `big` from the axis at
/// height `z`, its axis `x` off the cone's.
fn ring((x, z): (f64, f64), big: f64, r: f64) -> Surface<f64> {
    Surface::Torus {
        frame: at(x, z),
        ring: RingTorus::fixture(big, r, Tol::witness()),
    }
}

/// The tube's centre, `along` a wall of half angle `degrees` from the apex
/// and `off` it outward, as `(radius, height)`.
fn beside(degrees: f64, along: f64, off: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (along * sin + off * cos, along * cos - off * sin)
}

fn alone(a: &Surface<f64>, b: &Surface<f64>) -> Result<Option<CoaxialTangent<f64>>, SectionError> {
    Ok(coaxial_tangent(a, b, fixture_lever(10.0), band())?.along())
}

/// The circle by the point `(x, z)` of the half-plane: the parallel listed
/// nearest it, read.
fn by(
    a: &Surface<f64>,
    b: &Surface<f64>,
    (x, z): (f64, f64),
) -> Result<Option<Curve3<f64>>, CurveUnread> {
    let at = Point3::new(0.0, x, z);
    let beside = Beside {
        center: at,
        line: None,
        middle: at,
    };
    let off = |curve: &SharedCurve<'_, f64>| {
        let (radius, height) = station(curve.curve());
        (radius - x).hypot(height - z)
    };
    let parallel = |curve: &SharedCurve<'_, f64>| matches!(curve.kind(), CurveKind::Parallel(_));
    let nearest = shared_curves(a, b, &beside, ExtentBall::point(at), fixture_lever(10.0))
        .into_iter()
        .filter(parallel)
        .min_by(|a, b| off(a).total_cmp(&off(b)))
        .expect("a pair about one axis lists its parallels");
    let read = nearest.read(band())?;
    Ok(read.map(|(circle, meeting)| {
        let coned = [a, b].iter().any(|s| matches!(s, Surface::Cone(_)));
        let sided = if coned {
            SharedCurveTag::SidedBeside
        } else {
            SharedCurveTag::Sided
        };
        assert_eq!(meeting, sided, "a cone's other nappe is not read");
        circle
    }))
}

/// A circle's `(radius, height)`.
#[track_caller]
fn station(curve: &Curve3<f64>) -> (f64, f64) {
    let circle = curve.as_circle().expect("a tangent parallel is a circle");
    (circle.radius(), curve.eval(0.0).z)
}

fn near((x, y): (f64, f64), (p, q): (f64, f64)) -> bool {
    (x - p).abs() < 1e-12 && (y - q).abs() < 1e-12
}

/// **A pair whose profiles touch once and never cross answers its
/// circle**, and the radius the two part at: the curved profile's own
/// against a line, `r₁r₂/(r₁ + r₂)` for two circles outside each other,
/// `r₁r₂/|r₁ − r₂|` for one inside the other.
#[test]
fn a_pair_that_touches_once_answers_its_circle_in_either_order() {
    let outside = beside(20.0, 2.0, 0.2);
    let inside = beside(20.0, 2.0, -0.1);
    let below = beside(20.0, -2.0, -0.2);
    let on_wall = beside(20.0, 2.0, 0.0);
    let rows = [
        (
            "a ball in a cone",
            cone(30.0),
            ball((0.0, 1.0), 0.5),
            (0.75 * 30.0_f64.to_radians().tan(), 0.75),
            0.5,
        ),
        (
            "a ball in a cone's lower nappe",
            cone(30.0),
            ball((0.0, -1.0), 0.5),
            (0.75 * 30.0_f64.to_radians().tan(), -0.75),
            0.5,
        ),
        (
            "a ring round a cone",
            cone(20.0),
            ring((0.0, outside.1), outside.0, 0.2),
            on_wall,
            0.2,
        ),
        (
            "a ring in a cone",
            cone(20.0),
            ring((0.0, inside.1), inside.0, 0.1),
            on_wall,
            0.1,
        ),
        (
            "a ring round a cone's lower nappe",
            cone(20.0),
            ring((0.0, below.1), -below.0, 0.2),
            (on_wall.0, -on_wall.1),
            0.2,
        ),
        (
            "two rings outside each other",
            ring((0.0, 0.0), 2.0, 0.5),
            ring((0.0, 0.6), 2.8, 0.5),
            (2.4, 0.3),
            0.25,
        ),
        (
            "a ring inside a ring",
            ring((0.0, 0.0), 2.0, 0.5),
            ring((0.0, 0.4), 2.0, 0.1),
            (2.0, 0.5),
            0.125,
        ),
        (
            "a ball on a ring of its own radius",
            ball((0.0, 0.6), 0.5),
            ring((0.0, 0.0), 0.8, 0.5),
            (0.4, 0.3),
            0.25,
        ),
        (
            "a ball inside a ring's hole",
            ball((0.0, 0.0), 1.5),
            ring((0.0, 0.0), 2.0, 0.5),
            (1.5, 0.0),
            0.375,
        ),
    ];
    for (name, a, b, want, parting) in rows {
        for (a, b) in [(&a, &b), (&b, &a)] {
            let got = alone(a, b)
                .unwrap_or_else(|e| panic!("{name}: the pose reads, {e:?}"))
                .unwrap_or_else(|| panic!("{name}: a tangent circle"));
            assert!(
                near(station(&got.circle), want),
                "{name}: at {want:?}, got {:?}",
                station(&got.circle)
            );
            for t in [0.0, 1.1, 2.7, 4.9] {
                let p = got.circle.eval(t);
                assert!(
                    section_residual(a, p).abs() < 1e-12 && section_residual(b, p).abs() < 1e-12,
                    "{name}: the circle lies on both at {t}"
                );
            }
            assert!(
                (got.parting - parting).abs() < 1e-12,
                "{name}: parts at {parting}, got {:?}",
                got.parting
            );
            let circle = by(a, b, want).expect("the pose reads");
            assert!(
                circle.is_some_and(|circle| near(station(&circle), want)),
                "{name}: the circle by itself"
            );
            assert!(
                coaxial_touch_sites(a, b).iter().any(|site| {
                    let at = (site.parallel.radius, site.parallel.axis.origin.z);
                    near(at, want) && (site.parting - parting).abs() < 1e-12
                }),
                "{name}: the circle is where the pair would touch"
            );
        }
    }
}

/// **A torus that touches one nappe and meets the other has its circles
/// and no promise**: a flat cone's lower nappe passes through the tube of
/// a ring its upper nappe rests on, and a ring wedged in the angle between
/// the nappes touches both.
#[test]
fn a_torus_that_meets_both_nappes_has_circles_and_no_one_circle() {
    let (wide, high) = 80.0_f64.to_radians().sin_cos();
    // Tube centre `(1, z)`, 0.3 under the upper wall.
    let under = ring((0.0, (high - 0.3) / wide), 1.0, 0.3);
    let foot = wide + high * (high - 0.3) / wide;
    let wedged = ring((0.0, 0.0), 1.0, 45.0_f64.to_radians().sin());
    for (name, cone, torus, want) in [
        (
            "a ring under a dish",
            cone(80.0),
            under,
            vec![(foot * wide, foot * high)],
        ),
        (
            "a wedged ring",
            cone(45.0),
            wedged,
            vec![(0.5, 0.5), (0.5, -0.5)],
        ),
    ] {
        for (a, b) in [(&cone, &torus), (&torus, &cone)] {
            assert!(
                alone(a, b).expect("the pose reads").is_none(),
                "{name}: the two meet off the circle"
            );
            for &w in &want {
                // A point a little off the circle, as a printed one is.
                let got = by(a, b, (w.0 + 1e-3, w.1)).expect("the pose reads");
                assert!(
                    got.as_ref().is_some_and(|got| near(station(got), w)),
                    "{name}: {w:?}, got {got:?}"
                );
            }
        }
    }
}

/// **A pair that crosses, stands clear or leaves the axis has no circle,
/// and one in the band of tangent refuses**: each of three kissing pairs
/// with its second operand's own radius moved, or its axis.
#[test]
fn a_pair_off_its_kiss_has_no_circle_and_one_in_the_band_escalates() {
    let outside = beside(20.0, 2.0, 0.2);
    type Moved = Box<dyn Fn(f64, f64) -> Surface<f64>>;
    let rows: [(&str, Surface<f64>, Moved); 3] = [
        (
            "a cone and a ball",
            cone(30.0),
            Box::new(|x, dr| ball((x, 1.0), 0.5 + dr)),
        ),
        (
            "a cone and a ring",
            cone(20.0),
            Box::new(move |x, dr| ring((x, outside.1), outside.0, 0.2 + dr)),
        ),
        (
            "two rings",
            ring((0.0, 0.0), 2.0, 0.5),
            Box::new(|x, dr| ring((x, 0.6), 2.8, 0.5 + dr)),
        ),
    ];
    let zero = band().zero();
    for (name, still, moved) in rows {
        for (what, x, dr) in [
            ("crossing", 0.0, 0.05),
            ("clear", 0.0, -0.05),
            ("off the axis", 0.01, 0.0),
        ] {
            let other = moved(x, dr);
            for (a, b) in [(&still, &other), (&other, &still)] {
                assert!(matches!(alone(a, b), Ok(None)), "{name}, {what}: no circle");
                assert!(
                    matches!(by(a, b, (1.0, 1.0)), Ok(None)),
                    "{name}, {what}: no circle to describe an edge on"
                );
            }
        }
        for (what, x, dr) in [
            ("a radius in the band", 0.0, 3.0 * zero),
            ("a radius in the band, short", 0.0, -3.0 * zero),
            ("an axis in the band", 3.0 * zero, 0.0),
        ] {
            let other = moved(x, dr);
            for (a, b) in [(&still, &other), (&other, &still)] {
                let got = alone(a, b).map(|t| t.map(|t| station(&t.circle)));
                assert!(
                    matches!(got, Err(SectionError::Escalated(_))),
                    "{name}, {what}: escalates, got {got:?}"
                );
                assert!(
                    matches!(by(a, b, (1.0, 1.0)), Err(CurveUnread::Undecided(_))),
                    "{name}, {what}: escalates"
                );
            }
        }
    }
}

/// **The circle lies on the walls however near two nested tubes' radii
/// are**: a tube inside one a little larger, half the zero band from
/// touching, either way. Its circle stands off neither wall by more than
/// that miss, where the radical line of the two tubes' circles stands the
/// miss times `r / (r₁ − r₂)` off both.
#[test]
fn the_circle_of_two_nested_rings_lies_on_their_walls() {
    let zero = band().zero();
    let off = |s: &Surface<f64>, p: Point3<f64>| match s {
        Surface::Torus { frame, ring } => {
            let q = p - frame.origin();
            let across = q.x.hypot(q.y) - ring.major_radius();
            across.hypot(q.z) - ring.minor_radius()
        }
        _ => panic!("a ring"),
    };
    // The narrowest pair is a hundred bands apart, or its two rings read
    // as one surface.
    for thinner in [0.1, 1e-2, 1e-3, (100.0 * zero).max(1e-6)] {
        for miss in [0.0, 0.5 * zero, -0.5 * zero] {
            let between = thinner + miss;
            let outer = ring((0.0, 0.0), 2.0, 0.5);
            let inner = ring((0.0, 0.8 * between), 2.0 + 0.6 * between, 0.5 - thinner);
            for (a, b) in [(&outer, &inner), (&inner, &outer)] {
                let got = alone(a, b)
                    .unwrap_or_else(|e| panic!("{thinner:e} thinner: the pose reads, {e:?}"))
                    .unwrap_or_else(|| panic!("{thinner:e} thinner: a tangent circle"));
                for t in [0.0, 2.0, 4.0] {
                    let p = got.circle.eval(t);
                    for wall in [a, b] {
                        assert!(
                            off(wall, p).abs() < miss.abs() + 1e-14,
                            "{thinner:e} thinner, {miss:e} off: {:e} off a wall",
                            off(wall, p)
                        );
                    }
                }
            }
        }
    }
}

/// **A sphere that touches one nappe is read against the other too**: a
/// cone so flat that the sphere touching one wall reaches the apex within
/// the band has no circle that is all of where they meet, or none decided,
/// and still touches along the one.
#[test]
fn a_ball_in_a_nearly_flat_cone_is_read_against_both_nappes() {
    let zero = band().zero();
    // The ball about `(0, 0, 1)` stands `1 − sin α ≈ (π/2 − α)²/2` short of
    // the apex.
    for (short, want) in [(0.1, "none"), (4.0, "undecided"), (100.0, "circle")] {
        let flat = (2.0 * short * zero).sqrt();
        let wide = std::f64::consts::FRAC_PI_2 - flat;
        let cone = cone(wide.to_degrees());
        let ball = ball((0.0, 1.0), wide.sin());
        for (a, b) in [(&cone, &ball), (&ball, &cone)] {
            let got = alone(a, b);
            let is = match &got {
                Ok(Some(_)) => "circle",
                Ok(None) => "none",
                Err(SectionError::Escalated(_)) => "undecided",
                Err(_) => "refused",
            };
            assert_eq!(is, want, "{short} of the zero band short: {got:?}");
            let foot = (wide.sin() * wide.cos(), wide.cos().powi(2));
            let along = by(a, b, foot).expect("the nappe it touches reads");
            assert!(
                along.is_some_and(|c| {
                    let (radius, height) = station(&c);
                    (radius - foot.0).abs() < 1e-9 && (height - foot.1).abs() < 1e-9
                }),
                "{short} of the zero band short: it touches along the wall"
            );
        }
    }
}

/// **A ring's circle on one nappe is its own, however the ring stands to
/// the other**: a ring in the angle between the two, touching the upper
/// wall and in the band of touching the lower. The pair has no circle that
/// is all of where they meet, and an edge on the upper wall has its own.
#[test]
fn a_ring_in_the_band_of_one_nappe_keeps_its_circle_on_the_other() {
    let zero = band().zero();
    let (sin, cos) = 45.0_f64.to_radians().sin_cos();
    // Raised by `lift` and grown to the upper wall: `lift·√2` short of the
    // lower.
    let lift = 3.0 * zero;
    let wedged = ring((0.0, lift), 1.0, cos - lift * sin);
    let cone = cone(45.0);
    for (a, b) in [(&cone, &wedged), (&wedged, &cone)] {
        assert!(
            matches!(alone(a, b), Err(SectionError::Escalated(_))),
            "the lower nappe is not decided clear"
        );
        let upper = by(a, b, (0.5, 0.5)).expect("the upper nappe reads");
        let want = (0.5 + 0.5 * lift, 0.5 + 0.5 * lift);
        assert!(
            upper.is_some_and(|circle| near(station(&circle), want)),
            "the circle on the upper wall"
        );
        assert!(
            matches!(by(a, b, (0.5, -0.5)), Err(CurveUnread::Undecided(_))),
            "an edge on the lower wall is not decided"
        );
    }
}

/// **Two rings read one answer in both orders, at the band's edge too**:
/// two rings half the zero band from touching with their axes half of it
/// apart, so the row and the slack it is read across come to the band's
/// zero together and the last bit decides, turned every way, inside each
/// other and out.
#[test]
fn two_rings_answer_one_kind_in_both_orders_at_the_bands_edge() {
    let half = 0.5 * band().zero();
    let kind = |got: Result<Option<CoaxialTangent<f64>>, SectionError>| match got {
        Ok(Some(_)) => "circle",
        Ok(None) => "none",
        Err(_) => "refused",
    };
    let mut kinds = std::collections::BTreeSet::new();
    for step in 0..400 {
        let turn = f64::from(step);
        let axis = Vec3::new((1.7 * turn).cos(), (2.3 * turn).sin(), 0.6).normalize();
        let aside = axis.cross(Vec3::new(0.3, -0.5, 1.1)).normalize();
        let at = Point3::new(0.4, turn.sin(), -0.7);
        let placed =
            |along: f64, off: f64| Frame::new(at + axis * along + aside * off, axis, aside);
        let (lean, miss) = (0.37 * turn, if step % 2 == 0 { half } else { -half });
        for (r, between) in [(0.3, 0.8), (0.2, 0.3)] {
            let between = between + miss;
            let still = Surface::Torus {
                frame: placed(0.0, 0.0),
                ring: RingTorus::fixture(2.0, 0.5, Tol::witness()),
            };
            let moved = Surface::Torus {
                frame: placed(between * lean.sin(), half),
                ring: RingTorus::fixture(2.0 + between * lean.cos(), r, Tol::witness()),
            };
            let (one, other) = (kind(alone(&still, &moved)), kind(alone(&moved, &still)));
            assert_eq!(one, other, "step {step}, tube {r}");
            kinds.insert(one);
        }
    }
    assert_eq!(
        kinds.into_iter().collect::<Vec<_>>(),
        ["circle", "refused"],
        "the edge is met from both sides"
    );
}
