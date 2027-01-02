//! **A conic's form on a cone is a number at every slope the mint holds**
//! ([`geom_brep::implicit::conic_cone_form`]), and it bounds the residual
//! from both sides.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Cone, ConeSlope, Frame, Surface};
use geom_brep::curve_face::conic_oracle::held_up;
use geom_brep::implicit::{conic_cone_form, conic_cone_residual};
use geom_core::{Point3, Vec3};

/// **A conic's form on a cone is a number at every slope the mint
/// holds**, for a circle of radius 2 a few metres from the apex.
///
/// The form is `(cos²α·ρ² − a²)/L` with `L ≥ ρ cos α + |a|`, so it is no
/// more than `L`, however flat the cone or thin the needle. Mutant:
/// `|⊥q|² − k²(q·â)²` with no `cos²α` over it.
#[test]
fn a_conics_form_on_a_cone_is_a_number_at_every_slope_held() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let circle = geom::Circle::new(
        Frame::new(
            Point3::new(0.5, 0.25, 3.0),
            Vec3::new(0.1, 0.2, 1.0),
            Vec3::unit_x(),
        ),
        geom_core::Size::fixture(2.0),
    );
    let mut wrong = Vec::new();
    for k in [1e-300, 1e-150, 1.0, 1e9, 4e15] {
        let form = conic_cone_form(&circle, &Cone::at_apex(frame, ConeSlope::fixture(k)));
        let sup = form.f.sup();
        let reach = form.per;
        if sup.is_nan() || sup > reach * (1.0 + 1e-12) {
            wrong.push(format!("k = {k:e}: the form's bound reads {sup:e}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A conic's form on a cone is no more than the residual and no less
/// than its floor's share of it**, `floor·|res| ≤ |F| ≤ |res|` with one
/// sign, at 64 parameters of four circles (level about the axis, tilted
/// across the wall, off to one side, and about the apex, where the floor
/// is zero) on needles, a right cone and a flat one, each held at its apex
/// and at two circles. On the level circle, which lies on the wall, the
/// floor is `1/√2` on every cone. The length is no more than `√2` times the
/// most that the residual's other factor reads, nor than the carrier's reach
/// from the apex. Red under a length that the factor passes, and under either
/// of the two lengths alone: the reach's floor on a needle is its slope, and
/// the other passes the reach of the circle about the apex.
#[test]
fn a_conics_form_stands_between_its_floor_and_the_residual() {
    let frame = Frame::new(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(0.2, 0.1, 1.0).normalize(),
        Vec3::unit_x(),
    );
    let circle = |centre: Point3<f64>, normal: Vec3<f64>, r: f64| {
        let n = normal.normalize();
        geom::Circle::new(
            Frame::new(centre, n, n.orthonormal_basis().0),
            geom_core::Size::fixture(r),
        )
    };
    let mut wrong = Vec::new();
    for k in [1e-5, 0.02, 1.0, 300.0] {
        let apex = Surface::Cone(Cone::at_apex(frame, ConeSlope::fixture(k)));
        let (at, axis, side) = (frame.origin(), frame.axis(), frame.u_ref());
        // The wall's radius `h` up.
        let h = 2.0 / (1.0 + k);
        let r = k * h;
        let circles = [
            ("level", circle(at + axis * h, axis, r)),
            ("tilted", circle(at + axis * h, axis + side * 0.3, r)),
            ("aside", circle(at + axis * h + side * (3.0 * r), side, r)),
            ("about the apex", circle(at + side * r, axis.cross(side), r)),
        ];
        let holds = [
            ("apex", apex.clone()),
            ("circle", held_up(&apex, 0.7 * h, geom_core::Tol::witness())),
            ("circle", held_up(&apex, 40.0, geom_core::Tol::witness())),
        ];
        for (hold, surface) in &holds {
            let Surface::Cone(cone) = surface else {
                unreachable!("a cone")
            };
            for (name, circle) in &circles {
                let case = format!("k = {k:e}, held at its {hold}, {name}");
                let form = conic_cone_form(circle, cone);
                let floor_wanted = match *name {
                    "level" => Some(core::f64::consts::FRAC_1_SQRT_2),
                    "about the apex" => Some(0.0),
                    _ => None,
                };
                if floor_wanted.is_some_and(|want| (form.floor - want).abs() > 1e-6) {
                    wrong.push(format!("{case}: the floor is {:e}", form.floor));
                }
                let (sin, cos) = cone.slope().sin_cos();
                let (mut factor, mut reach) = (0.0_f64, 0.0_f64);
                for i in 0..64 {
                    let t = f64::from(i) * core::f64::consts::TAU / 64.0;
                    let off = geom::Conic::point_at(circle, t) - at;
                    let (up, far) = (off.dot(axis), off.norm());
                    factor = factor.max((off - axis * up).norm() * cos + up.abs() * sin);
                    reach = reach.max(far);
                    let (f, res) = (form.f.value_at(t), conic_cone_residual(circle, cone, t));
                    let slack = f.error + res.error;
                    let (size, truth) = (f.value.abs(), res.value.abs());
                    let signs = f.value * res.value >= 0.0 || size.min(truth) <= slack;
                    let ordered =
                        size <= truth * (1.0 + 1e-12) + slack && form.floor * truth <= size + slack;
                    if !(signs && ordered) {
                        wrong.push(format!(
                            "{case} at {t}: F = {:e}, the residual {:e}, the floor {:e}",
                            f.value, res.value, form.floor
                        ));
                    }
                }
                // The most over 64 points is within a hundredth of the turn's.
                let most = 1.01 * reach.min(core::f64::consts::SQRT_2 * factor);
                if form.per > most {
                    wrong.push(format!("{case}: the length is {:e}, {most:e}", form.per));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong, {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(8)]
    );
}
