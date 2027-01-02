//! **A closed-form section's curve rests on the class it was read in.**
//! A rim circle, a ruling, an axis-normal circle or a meridian circle is
//! the section only while the tilt or the offset that put the pair in
//! that class is zero, and the curve states nothing of it. So its numbers
//! carry the Zero (`geom_core::sym::resting`), and a proof that reads the
//! curve answers for it (`docs/DESIGN.md` `[coincidence.structural]`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf::{at_apex, sphere_at, torus_at};
use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::intersect::{
    ConeCylinderSection, ConeSphereSection, EqualCylinderSection, PlaneConeSection,
    PlaneCylinderSection, PlaneTorusSection, cone_cylinder_section, cone_sphere_section,
    cone_torus_section, cylinder_cylinder_section, plane_cone_section, plane_cylinder_section,
    plane_torus_section,
};
use geom_brep::pair_section::{ClassCarrier, Components};
use geom_brep::{ExtentBall, Reach, SectionRead};
use geom_core::sym::deferred::{rests_or_why, with_deferred_session};
use geom_core::sym::resting::Rests;
use geom_core::test_support::fixture_lever;
use geom_core::{ParamSymbol, Point3, Real, Sym, SymBudget, SymRetry, SymRules, Tol, Vec3};

type S = Sym<f64>;

fn lit(x: f64) -> S {
    S::from_f64(x)
}

fn v([x, y, z]: [f64; 3]) -> Vec3<S> {
    Vec3::new(lit(x), lit(y), lit(z))
}

fn at(p: [f64; 3]) -> Point3<S> {
    Point3::origin() + v(p)
}

fn frame(origin: Point3<S>, axis: Vec3<S>, u: [f64; 3]) -> geom::Frame<S> {
    geom::Frame::new(origin, axis, v(u))
}

fn plane(origin: [f64; 3], n: Vec3<S>, u: [f64; 3]) -> Surface<S> {
    Surface::Plane {
        frame: frame(at(origin), n, u),
    }
}

/// About `axis` through `origin`, radius `r`.
fn wall(origin: Point3<S>, axis: Vec3<S>, r: f64) -> Surface<S> {
    Surface::Cylinder {
        frame: frame(origin, axis, [0.0, 1.0, 0.0]),
        radius: geom::Radius::fixture_at(r, Tol::witness()),
    }
}

/// Apex at the origin, about `z`, of tangent one.
fn cone() -> Surface<S> {
    Surface::Cone(geom::Cone::at_apex(
        frame(Point3::origin(), v([0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]),
        geom::ConeSlope::fixture_half_angle(lit(core::f64::consts::FRAC_PI_4)),
    ))
}

fn region() -> ExtentBall<S> {
    ExtentBall::fixture(Point3::origin(), lit(2.0))
}

/// Each class's curves, the number that puts the pair in the class
/// written `zero`.
fn sections(zero: S) -> Vec<(&'static str, Vec<Curve3<S>>)> {
    let up = Vec3::new(zero, lit(0.0), lit(1.0));
    let across = Vec3::new(lit(1.0), lit(0.0), zero);
    let along_x = Point3::new(zero, lit(0.0), lit(0.0));
    let z = [0.0, 0.0, 1.0];
    let y = [0.0, 1.0, 0.0];
    let ball = Reach::Ball(region());
    let level = |h| plane([0.0, 0.0, h], up, y);
    let standing = |x| plane([x, 0.0, 0.0], across, y);
    let drum = || wall(Point3::origin(), v(z), 0.5);
    let ring = || torus_at::<S>([0.0; 3], 1.0, 0.25);
    let lever = || fixture_lever(lit(2.0));

    let cylinder = |p: &Surface<S>| plane_cylinder_section(p, &drum(), &ball, band()).unwrap();
    let nappe =
        |p: &Surface<S>| plane_cone_section(p, &cone(), &at_apex(&cone(), lit(2.0)), band());
    let torus = |p: &Surface<S>| plane_torus_section(p, &ring(), lever(), band()).unwrap();
    let mut out = Vec::new();

    let PlaneCylinderSection::Rim(rim) = cylinder(&level(0.0)) else {
        panic!("a rim");
    };
    out.push(("plane, cylinder: rim", vec![rim]));
    let PlaneCylinderSection::ParallelLines { l1, l2 } = cylinder(&standing(0.2)) else {
        panic!("two rulings");
    };
    out.push(("plane, cylinder: rulings", vec![l1, l2]));

    let beside = |x| wall(at([x, 0.0, 0.0]), up, 0.5);
    let pair = |x| cylinder_cylinder_section(&drum(), &beside(x), &region(), band()).unwrap();
    let EqualCylinderSection::ParallelLines { l1, l2 } = pair(0.6) else {
        panic!("two rulings");
    };
    out.push(("two cylinders: rulings", vec![l1, l2]));
    let EqualCylinderSection::TangentLine(line) = pair(1.0) else {
        panic!("a tangent line");
    };
    out.push(("two cylinders: tangent line", vec![line]));
    let Ok(SectionRead::Built(value)) = geom_brep::pair_section(
        &drum(),
        &beside(0.6),
        Some(region()),
        None::<geom_core::NoLane>,
        band(),
    ) else {
        panic!("a section value");
    };
    let Components::Counted(components) = value.components() else {
        panic!("counted components");
    };
    let rulings = components.iter().map(|c| match &c.carrier {
        ClassCarrier::Closed(curve) | ClassCarrier::Span { curve, .. } => curve.clone(),
        other => panic!("a ruling: {other:?}"),
    });
    out.push(("two cylinders: the section value", rulings.collect()));

    let PlaneConeSection::AxisNormalCircle(circle) = nappe(&level(1.0)).unwrap() else {
        panic!("an axis-normal circle");
    };
    out.push(("plane, cone: circle", vec![circle]));
    let through = Surface::Plane {
        frame: frame(along_x, v([1.0, 0.0, 0.0]), y),
    };
    let PlaneConeSection::ApexLinePair { l1, l2 } = nappe(&through).unwrap() else {
        panic!("two generators");
    };
    out.push(("plane, cone: generators", vec![l1, l2]));

    let PlaneTorusSection::MeridianCircles { c1, c2 } = torus(&standing(0.0)) else {
        panic!("two meridians");
    };
    out.push(("plane, torus: meridians by the tilt", vec![c1, c2]));
    let PlaneTorusSection::MeridianCircles { c1, c2 } = torus(&through) else {
        panic!("two meridians");
    };
    out.push(("plane, torus: meridians by the offset", vec![c1, c2]));
    let PlaneTorusSection::SpiricOvals { s1, s2 } = torus(&standing(0.2)) else {
        panic!("two ovals");
    };
    out.push(("plane, torus: ovals", vec![s1, s2]));
    let PlaneTorusSection::ConcentricCircles { c1, c2 } = torus(&level(0.1)) else {
        panic!("two circles");
    };
    out.push(("plane, torus: circles", vec![c1, c2]));

    let moved = |mut s: Surface<S>| {
        if let Surface::Sphere { frame, .. } | Surface::Torus { frame, .. } = &mut s {
            *frame = frame.with_origin(frame.origin() + (along_x - Point3::origin()));
        }
        s
    };
    let ball_on = moved(sphere_at::<S>([0.0, 0.0, 1.0], 0.9));
    let ConeSphereSection::CoaxialCircles(circles) =
        cone_sphere_section(&cone(), &ball_on, lever(), band()).unwrap()
    else {
        panic!("coaxial circles");
    };
    out.push(("cone, sphere", circles));
    let ring_on = moved(torus_at::<S>([0.0, 0.0, 1.0], 1.0, 0.25));
    let section = cone_torus_section(&cone(), &ring_on, lever(), band()).unwrap();
    out.push(("cone, torus by the offset", section.crossing));
    let mut leaning = torus_at::<S>([0.0, 0.0, 1.0], 1.0, 0.25);
    if let Surface::Torus { frame: f, .. } = &mut leaning {
        *f = frame(f.origin(), up, y);
    }
    let section = cone_torus_section(&cone(), &leaning, lever(), band()).unwrap();
    out.push(("cone, torus by the tilt", section.crossing));
    for (name, bore) in [
        ("cone, cylinder by the offset", wall(along_x, v(z), 0.5)),
        (
            "cone, cylinder by the tilt",
            wall(Point3::origin(), up, 0.5),
        ),
    ] {
        let ConeCylinderSection::CoaxialCircles(circles) =
            cone_cylinder_section(&cone(), &bore, region(), band()).unwrap();
        assert_eq!(circles.len(), 2, "{name}: either nappe's");
        out.push((name, circles));
    }
    out
}

/// Written as a variable at zero, the class's number leaves every curve
/// resting on it; written as the constant zero, none rests on anything
/// open.
///
/// Red for a class whose curve is minted without its Zero.
#[test]
fn a_closed_forms_curves_rest_on_what_put_the_pair_in_its_class() {
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 128,
    };
    for written in [false, true] {
        with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), || {
            let zero = if written {
                lit(0.0)
            } else {
                S::param(ParamSymbol::new(test_utils::symbol_id("t")), 0.0)
            };
            for (name, curves) in sections(zero) {
                assert!(!curves.is_empty(), "{name}");
                for curve in &curves {
                    assert_eq!(
                        rests_or_why(Rests::of_all(curve)).is_ok(),
                        written,
                        "{name}: {curve:?}"
                    );
                }
            }
        });
    }
}
