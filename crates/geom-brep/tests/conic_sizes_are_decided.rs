//! **A section arm states a circle at a radius that is decided.**
//! `geom::Circle::new` panics on a radius that is negative or not
//! finite. A cylinder's or a sphere's own radius is decided where the
//! surface is minted ([`geom::Radius`]); an arm that computes a radius
//! with no finite value refuses typed first.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::Surface;
use geom_brep::Reach;
use geom_brep::intersect::{
    PlaneCylinderSection, PlaneSphereSection, SectionError, plane_cylinder_section,
    plane_sphere_section,
};
use geom_core::{Point3, Vec3};

fn cylinder_z(radius: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

fn plane(normal: Vec3<f64>, u_ref: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 7.0), normal, u_ref),
    }
}

/// The rim of a plane square to a cylinder's axis is stated at the stored
/// radius, which the cylinder's witness holds decided positive: the
/// witness's mint refuses `−1.0`, zero, a radius in the band, NaN and
/// `∞`, so no cylinder with one reaches the arm.
///
/// Mutant: `geom::Radius::of` minting on any verdict but `Negative`
/// (its `Positive` arm widened) admits the zero and the in-band radius.
#[test]
fn a_plane_cylinder_rim_reads_a_radius_its_mint_decided() {
    use geom::{NotARadius, Radius, RadiusNotPositive};
    use geom_core::{Sign, SizeRefusal};
    let band = band();
    let in_band = 0.5 * (band.zero() + band.escalate());
    let verdict = |radius: f64| match Radius::given(radius, band) {
        Err(NotARadius::NotPositive(RadiusNotPositive { site, verdict })) => {
            assert_eq!(site, "surface_radius_positive", "radius {radius:e}");
            verdict.map(|d| d.sign)
        }
        got => panic!("radius {radius:e} is refused as not positive: {got:?}"),
    };
    assert_eq!(verdict(-1.0), Ok(Sign::Negative), "a negative radius");
    assert_eq!(verdict(0.0), Ok(Sign::Zero), "a zero radius");
    let undecided = verdict(in_band).expect_err("a radius in the band is undecided");
    assert_eq!(undecided.predicate, Some("surface_radius_positive"));
    assert!(!undecided.margin.is_invalid(), "in band: {undecided:?}");
    let poisoned = verdict(f64::NAN).expect_err("a poisoned radius is undecided");
    assert!(poisoned.margin.is_invalid(), "NaN: {poisoned:?}");
    assert!(
        matches!(
            Radius::given(f64::INFINITY, band),
            Err(NotARadius::Unbounded(SizeRefusal::Unbounded { .. }))
        ),
        "an infinite radius decides positive and is no size"
    );

    let reach = Reach::fixture(Point3::new(1.0, 2.0, 3.0), 1.0);
    let cut = plane(Vec3::unit_z(), Vec3::unit_x());
    let got = plane_cylinder_section(&cut, &cylinder_z(2.0), &reach, band);
    let Ok(PlaneCylinderSection::Rim(geom::Curve3::Circle(rim))) = got else {
        panic!("the control: a square cut of a cylinder is its rim: {got:?}");
    };
    assert_eq!(rim.radius().to_bits(), 2.0_f64.to_bits());
}

/// At `r = 1e200` the product under the root is past the float range
/// (an infinite radius is no sphere's: its witness's mint refuses it).
///
/// Mutant: `plane_sphere_section_read` without the read of the radius'
/// width panics in `Circle::new: radius inf`.
#[test]
fn a_plane_sphere_circle_with_no_finite_radius_escalates() {
    let cut = plane(Vec3::unit_z(), Vec3::unit_x());
    let sphere = |radius: f64| Surface::Sphere {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 6.5), Vec3::unit_y(), Vec3::unit_x()),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    };
    for radius in [1e200] {
        let got = plane_sphere_section(&cut, &sphere(radius), band());
        assert!(
            matches!(got, Err(SectionError::Escalated(_))),
            "radius {radius:e}: a circle with no finite radius is a poisoned read: {got:?}"
        );
    }
    let got = plane_sphere_section(&cut, &sphere(1.0), band());
    let Ok(PlaneSphereSection::Circle(geom::Curve3::Circle(circle))) = got else {
        panic!("the control: a plane half a radius off the centre cuts a circle: {got:?}");
    };
    assert_eq!(circle.radius().to_bits(), 0.75_f64.sqrt().to_bits());
}

/// **At `Interval` a root past the float range has an infinite upper
/// end** (`[1.3e154, ∞]`), whose own width is not poison: the arm reads it through the constructors'
/// predicate (`geom::conic_size_read`) and escalates.
///
/// Mutant: `conic_size_read` asking `is_finite_length` panics in
/// `Circle::new` at every radius.
#[test]
fn a_plane_sphere_circle_past_the_float_range_escalates_at_interval() {
    let iv = <geom_core::Interval as geom_core::Real>::from_f64;
    let cut = plane(Vec3::unit_z(), Vec3::unit_x()).map_scalar(geom_core::lift::Stated(&iv));
    let sphere = |radius: f64| {
        Surface::Sphere {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 6.5), Vec3::unit_y(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        }
        .map_scalar(geom_core::lift::Stated(&iv))
    };
    for radius in [1e200, 1e160, f64::MAX] {
        let got = plane_sphere_section(&cut, &sphere(radius), band());
        assert!(
            matches!(got, Err(SectionError::Escalated(_))),
            "radius {radius:e}: a root past the float range is a poisoned read: {got:?}"
        );
    }
    let got = plane_sphere_section(&cut, &sphere(1.0), band());
    assert!(
        matches!(got, Ok(PlaneSphereSection::Circle(geom::Curve3::Circle(_)))),
        "the control: {got:?}"
    );
}
