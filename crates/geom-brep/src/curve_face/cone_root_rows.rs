//! **A root of a conic on a cone is admitted on its monotone piece**
//! (`conic_quadric::cone_ladder`; `crates/geom-core/README.md` DL5.2): where it
//! stands along the conic is not asked. So a shallow crossing is answered, two
//! roots near each other are told apart by the walk alone, and a root beside
//! the apex is refused without it. Each row draws one of those on purpose, and
//! judges each answer against the exact oracle.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, Surface};
use geom_core::{Point3, Size, Vec3};
use test_utils::fuzz;

use super::cone_end_rows::{band, cone, conic, judged};
use super::conic_oracle::{exact, unit};
use super::{Pose, cross};
use crate::curve_pair::Span;

/// The ε that a row draws at.
const EPS: [f64; 3] = [1e-6, 1e-9, 1.37e-12];

/// A cone of `half_angle` about a drawn axis, its apex within a metre or so
/// of the origin.
fn drawn_cone(rng: &mut fuzz::Rng, half_angle: f64) -> (Surface<f64>, Point3<f64>, Vec3<f64>) {
    let axis = unit(|lo, hi| rng.range(lo, hi));
    let apex = Point3::origin() + unit(|lo, hi| rng.range(lo, hi));
    (cone(apex, axis, half_angle), apex, axis)
}

/// A drawn half-angle: a needle, a flat cone, or one between.
fn drawn_half_angle(rng: &mut fuzz::Rng) -> f64 {
    match rng.below(3) {
        0 => rng.log_uniform(2e-3, 0.1),
        1 => PI / 2.0 - rng.log_uniform(2e-3, 0.1),
        _ => rng.range(0.1, 1.45),
    }
}

/// The conic through `at` at its parameter zero, running along `tangent`
/// there, its centre `a` from `at` along `toward`.
fn through(
    at: Point3<f64>,
    tangent: Vec3<f64>,
    toward: Vec3<f64>,
    (a, b): (f64, f64),
) -> Curve3<f64> {
    let u = (toward - tangent * toward.dot(tangent)).normalize();
    let frame = geom::Frame::new(at + u * a, tangent.cross(u).normalize(), u * -1.0);
    if a.to_bits() == b.to_bits() {
        return Curve3::Circle(geom::Circle::new(frame, Size::fixture(a)));
    }
    Curve3::Ellipse(geom::Ellipse::new(
        frame,
        Size::fixture(a),
        Size::fixture(b),
    ))
}

/// The semi-axes of a drawn circle or ellipse.
fn drawn_axes(rng: &mut fuzz::Rng) -> (f64, f64) {
    let a = rng.log_uniform(1e-2, 10.0);
    let b = if rng.below(2) == 0 {
        a
    } else {
        a * rng.log_uniform(0.2, 1.0)
    };
    (a, b)
}

/// What one drawn conic came to, counted.
#[derive(Debug, Default)]
struct Count {
    answered: usize,
    refused: usize,
}

impl Count {
    /// `carrier`'s crossings of `surface` on `arc`, judged and counted:
    /// whether they were answered. Panics at a wrong answer.
    fn take(
        &mut self,
        (carrier, surface): (&Curve3<f64>, &Surface<f64>),
        arc: (f64, f64),
        eps: f64,
    ) -> bool {
        let read = cross(&Span::new(carrier, arc), surface, band(eps));
        let answered = judged(&read, (carrier, surface), arc, eps).unwrap_or_else(|why| {
            panic!(
                "ε {eps:e}: {carrier:?} against {surface:?} on {arc:?}: {why} — {}",
                fuzz::replay()
            )
        });
        if answered {
            self.answered += 1;
        } else {
            self.refused += 1;
        }
        answered
    }
}

/// **A conic all but on a cone is answered at its shallow crossings**: a
/// circle at the least ε, and an ellipse at 1e-9, each a cone's own section
/// tilted by a hair and crossing it twice, half a turn apart, at a slope near
/// 1e-6.
///
/// Mutant: a root refused where its residual over its slope passes the band,
/// red on both.
#[test]
fn a_conic_all_but_on_a_cone_is_answered_at_its_crossings() {
    for (eps, slope, (apex, axis), (centre, normal, u), axes, arc) in [
        (
            1.37e-12,
            6.0_f64,
            (
                [
                    0.28578218642468123,
                    0.47957250106775784,
                    -0.19661125342303976,
                ],
                [
                    0.29685557592909256,
                    -0.31324287217513885,
                    -0.9020840704010222,
                ],
            ),
            (
                [0.7078207945180102, 0.03423612712836521, -1.4791012462879538],
                [0.2968557856933928, -0.3132425995879321, -0.902084096026392],
                [0.7362066547077875, -0.5265694522370247, 0.4251168939653759],
            ),
            (8.530181467138503, 8.530181467138503),
            (-1.2625896039889928, 2.243623463180999),
        ),
        (
            1e-9,
            20.0,
            (
                [-0.8654912295809511, 0.8715012516621601, 0.29011591479793974],
                [
                    0.8882496758809147,
                    0.21352837643836456,
                    -0.40671629639473017,
                ],
            ),
            (
                [-0.8019885195432666, 0.8867668137467568, 0.2610389697239759],
                [0.888249687734601, 0.2135279548952374, -0.40671649181910685],
                [-0.4586524652061061, 0.3630984490435342, -0.8110471209877645],
            ),
            (1.4298392624996201, 1.4298391195156939),
            (-2.122863431431232, 2.378445664265924),
        ),
    ] {
        let surface = cone(
            Point3::from_array(apex),
            Vec3::from_array(axis).normalize(),
            slope.atan(),
        );
        let across = Vec3::from_array(normal).cross(Vec3::from_array(u));
        let carrier = conic(centre, u, [across.x, across.y, across.z], axes);
        let read = cross(&Span::new(&carrier, arc), &surface, band(eps));
        assert_eq!(
            judged(&read, (&carrier, &surface), arc, eps),
            Ok(true),
            "slope {slope}: {read:?}"
        );
    }
}

/// **A root beside a cone's apex is refused, and one clear of it is read
/// rightly**: conics through a point of either nappe from half to a hundred ε
/// from the apex, on needles, flat cones and ones between, twice to ten
/// thousand times as long as that distance. None is answered with a root
/// within the escalation band of the apex, unless as a conic through it.
#[test]
fn a_root_beside_a_cones_apex_is_refused() {
    let mut rng = fuzz::start("cone_root_rows::beside_the_apex");
    let mut clear = Count::default();
    for eps in EPS {
        for off in [0.5, 1.0, 5.0, 9.9, 20.0, 100.0] {
            for _ in 0..fuzz::scaled(60) {
                let alpha = drawn_half_angle(&mut rng);
                let (surface, apex, axis) = drawn_cone(&mut rng, alpha);
                let (x, y) = axis.orthonormal_basis();
                let phi = rng.range(0.0, TAU);
                let nappe = [1.0, -1.0][rng.below(2)];
                let out =
                    (x * phi.cos() + y * phi.sin()) * alpha.sin() + axis * (nappe * alpha.cos());
                let a = rng.log_uniform(2.0, 1e4) * off * eps;
                let b = if rng.below(2) == 0 {
                    a
                } else {
                    a * rng.log_uniform(0.2, 1.0)
                };
                let carrier = through(
                    apex + out * (off * eps),
                    unit(|lo, hi| rng.range(lo, hi)),
                    unit(|lo, hi| rng.range(lo, hi)),
                    (a, b),
                );
                if off > 10.0 {
                    clear.take((&carrier, &surface), (-PI, PI), eps);
                    continue;
                }
                let read = cross(&Span::new(&carrier, (-PI, PI)), &surface, band(eps));
                assert!(
                    !matches!(&read, Ok(got) if matches!(got.pose, Pose::Isolated(_))),
                    "ε {eps:e}, {off} ε off: {carrier:?} against {surface:?}: {read:?} — {}",
                    fuzz::replay()
                );
            }
        }
    }
    println!("clear of the apex: {clear:?}");
}

/// **Two roots near each other are counted rightly or refused**: conics that
/// pass a tenth to a hundred thousand ε past a cone where they run along it,
/// on either side of it and either nappe, each bent its own way.
#[test]
fn a_conic_near_tangent_to_a_cone_is_counted_rightly() {
    let mut rng = fuzz::start("cone_root_rows::near_tangent");
    for eps in EPS {
        let mut count = Count::default();
        for depth in [0.1, 0.9, 1.1, 9.0, 11.0, 30.0, 1e3, 1e5] {
            for _ in 0..fuzz::scaled(40) {
                let alpha = drawn_half_angle(&mut rng);
                let (surface, apex, axis) = drawn_cone(&mut rng, alpha);
                let (x, y) = axis.orthonormal_basis();
                let phi = rng.range(0.0, TAU);
                let radial = x * phi.cos() + y * phi.sin();
                let nappe = [1.0, -1.0][rng.below(2)];
                let along = radial * alpha.sin() + axis * (nappe * alpha.cos());
                let normal = radial * alpha.cos() - axis * (nappe * alpha.sin());
                let turn = rng.range(0.0, TAU);
                let tangent = along * turn.cos() + along.cross(normal) * turn.sin();
                let toward =
                    normal * rng.range(-1.0, 1.0) + normal.cross(tangent) * rng.range(-1.0, 1.0);
                let side = [1.0, -1.0][rng.below(2)];
                let axes = drawn_axes(&mut rng);
                let at = apex + along * rng.log_uniform(1e-3, 3.0) + normal * (side * depth * eps);
                let carrier = through(at, tangent, toward, axes);
                count.take((&carrier, &surface), (-PI, PI), eps);
            }
        }
        println!("ε {eps:e}: {count:?}");
        assert!(count.answered > 0, "ε {eps:e}: {count:?}");
    }
}

/// **A drawn conic's crossings of a drawn cone are answered, and rightly**:
/// circles and ellipses from a centimetre to ten metres, on arcs of any
/// length. Nine in ten are answered at each ε.
#[test]
fn a_drawn_conics_crossings_of_a_cone_are_answered_rightly() {
    let mut rng = fuzz::start("cone_root_rows::drawn");
    for eps in EPS {
        let mut count = Count::default();
        for _ in 0..fuzz::scaled(200) {
            let alpha = drawn_half_angle(&mut rng);
            let (surface, apex, _) = drawn_cone(&mut rng, alpha);
            let axes = drawn_axes(&mut rng);
            let carrier = through(
                apex + unit(|lo, hi| rng.range(lo, hi)) * rng.log_uniform(1e-3, 10.0),
                unit(|lo, hi| rng.range(lo, hi)),
                unit(|lo, hi| rng.range(lo, hi)),
                axes,
            );
            let from = rng.range(-PI, PI);
            let arc = (from, from + rng.log_uniform(1e-3, TAU));
            count.take((&carrier, &surface), arc, eps);
        }
        println!("ε {eps:e}: {count:?}");
        assert!(
            count.answered >= 9 * count.refused,
            "ε {eps:e}: {count:?} — {}",
            fuzz::replay()
        );
    }
}
