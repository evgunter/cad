//! **A section arm states a circle at a radius that is decided.** A
//! circle holds its radius as a `geom_core::Size`. A cylinder's or a
//! sphere's own radius is decided where the surface is minted
//! ([`geom::Radius`]); an arm that computes a radius decides its pose
//! first, then mints it, and a radius with no finite value refuses typed
//! there (`SectionError::Size`).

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
            assert_eq!(site, geom::RadiusMint::Convention, "radius {radius:e}");
            verdict.map(|d| d.sign)
        }
        got => panic!("radius {radius:e} is refused as not positive: {got:?}"),
    };
    assert_eq!(verdict(-1.0), Ok(Sign::Negative), "a negative radius");
    assert_eq!(verdict(0.0), Ok(Sign::Zero), "a zero radius");
    let undecided = verdict(in_band).expect_err("a radius in the band is undecided");
    assert_eq!(
        undecided.predicate,
        Some(geom::RadiusMint::Convention.erased())
    );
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

/// Whether a section refused at its size's mint, as past the range: a
/// limit, not an escalation and not a panic.
fn past_the_range<T: core::fmt::Debug>(got: &Result<T, SectionError>) -> bool {
    match got {
        Err(e @ SectionError::Size { refusal, .. }) => {
            matches!(refusal, geom_core::SizeRefusal::Unbounded { .. })
                && e.refusal() == Ok(geom_core::ladder::Refusal::Limit)
        }
        _ => false,
    }
}

/// At `r = 1e200` the product under the root is past the float range
/// (an infinite radius is no sphere's: its witness's mint refuses it).
/// `geom_brep::SectionPoseRead::PlaneSphereGap` decides the circle exists; its radius's mint then
/// refuses it as unbounded (`SectionError::Size`), a limit.
///
/// Mutant: the arm deciding its pose after the mint (the mint first)
/// changes no verdict here; the order is pinned by the plane × cone
/// apex row below, where the mint's zero is the pose's apex.
#[test]
fn a_plane_sphere_circle_with_no_finite_radius_refuses_past_the_range() {
    let cut = plane(Vec3::unit_z(), Vec3::unit_x());
    let sphere = |radius: f64| Surface::Sphere {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 6.5), Vec3::unit_y(), Vec3::unit_x()),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    };
    let got = plane_sphere_section(&cut, &sphere(1e200), band());
    assert!(past_the_range(&got), "radius 1e200: {got:?}");
    let got = plane_sphere_section(&cut, &sphere(1.0), band());
    let Ok(PlaneSphereSection::Circle(geom::Curve3::Circle(circle))) = got else {
        panic!("the control: a plane half a radius off the centre cuts a circle: {got:?}");
    };
    assert_eq!(circle.radius().to_bits(), 0.75_f64.sqrt().to_bits());
}

/// **At `Interval` a root past the float range has an infinite upper
/// end** (`[1.3e154, ∞]`), whose own width is not poison: the mint's
/// finiteness read refuses it.
///
/// Mutant: the mint's finiteness read switched to `is_finite_length`
/// (geom-core's `size` mutant row) builds the circle at `[MAX, ∞]`.
#[test]
fn a_plane_sphere_circle_past_the_float_range_refuses_at_interval() {
    let iv = <geom_core::Interval as geom_core::Real>::from_f64;
    let cut = plane(Vec3::unit_z(), Vec3::unit_x()).fixture_at(geom_core::lift::Stated(&iv));
    let sphere = |radius: f64| {
        Surface::Sphere {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 6.5), Vec3::unit_y(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        }
        .fixture_at(geom_core::lift::Stated(&iv))
    };
    for radius in [1e200, 1e160, f64::MAX] {
        let got = plane_sphere_section(&cut, &sphere(radius), band());
        assert!(past_the_range(&got), "radius {radius:e}: {got:?}");
    }
    let got = plane_sphere_section(&cut, &sphere(1.0), band());
    assert!(
        matches!(got, Ok(PlaneSphereSection::Circle(geom::Curve3::Circle(_)))),
        "the control: {got:?}"
    );
}

/// **The sites the audit left open for finiteness refuse at
/// `f64::MAX`-scale data**, typed and never a panic. Each pose is decided
/// first, and the circle's radius is then minted:
/// - two spheres of radius `1e154` a radius apart
///   (`sphere_sphere_section_read`): the half-chord's square is a
///   quotient of two overflows, which the mint refuses as no number;
/// - a coaxial sphere of radius `1e300` on a cone of half-angle `1.5`
///   (`coaxial_cone_sphere`) and a coaxial torus as wide
///   (`coaxial_cone_torus`): each circle's radius overflows;
/// - a plane `1e307` up the axis of a cone of half-angle `1.55`
///   (`plane_cone_section`'s axis-normal circle, `|t|·tan α`): the
///   radius overflows;
/// - an axis-normal torus whose `R + r` passes `MAX`
///   (`plane_torus_read`): its tilt lever overflows first, so the pose
///   escalates (`geom_brep::SectionPoseRead::PlaneTorusNormal` on poison) before any radius is read;
/// - audit #17, a crossing parallel of the torus (`crossing_parallels`,
///   `Ring::parallel`): a sphere coaxial with that torus, crossing its
///   tube at `1.5e308`, escalates its tube pose
///   (`geom_brep::TorusPairRead::SphereTubeFloor` on a margin of no number) before any
///   crossing is read, so the crossing's mint (`SectionError::Size`)
///   stays the backstop.
///
/// `cone_cylinder_section`, `gap::Core::of` and `winds`' core channel
/// read a witness's size and mint nothing: they close by type.
#[test]
fn the_audits_open_sites_refuse_past_the_range() {
    use geom_core::test_support::fixture_lever;
    let frame = |z: f64| geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x());
    let sphere = |z: f64, radius: f64| Surface::Sphere {
        frame: frame(z),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    };
    let got = geom_brep::intersect::sphere_sphere_section(
        &sphere(0.0, 1e154),
        &sphere(1e154, 1e154),
        band(),
    );
    assert!(
        matches!(
            &got,
            Err(e @ SectionError::Size {
                refusal: geom_core::SizeRefusal::NaN,
                ..
            }) if e.refusal() == Ok(geom_core::ladder::Refusal::Limit)
        ),
        "two spheres of 1e154: {got:?}"
    );

    let cone = Surface::Cone {
        frame: frame(0.0),
        slope: geom::ConeSlope::fixture_half_angle(1.5),
    };
    let got = geom_brep::intersect::cone_sphere_section(
        &cone,
        &sphere(1e300, 1e300),
        fixture_lever(1e300),
        band(),
    );
    assert!(past_the_range(&got), "a coaxial sphere of 1e300: {got:?}");
    let wide = Surface::Torus {
        frame: frame(1e300),
        ring: geom::RingTorus::fixture(2e300, 1e300, geom_core::Tol::witness()),
    };
    let got = geom_brep::intersect::cone_torus_section(&cone, &wide, fixture_lever(1e300), band());
    assert!(past_the_range(&got), "a coaxial torus of 1e300: {got:?}");

    let steep = Surface::Cone {
        frame: frame(0.0),
        slope: geom::ConeSlope::fixture_half_angle(1.55),
    };
    let far = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1e307), Vec3::unit_z(), Vec3::unit_x()),
    };
    let reach = geom_brep::Reach::fixture(Point3::origin(), 1e308);
    let got = geom_brep::intersect::plane_cone_section(&far, &steep, &reach, band());
    assert!(
        past_the_range(&got),
        "an axis-normal circle past the range: {got:?}"
    );

    let torus = Surface::Torus {
        frame: frame(0.0),
        ring: geom::RingTorus::fixture(1.7e308, 1e308, geom_core::Tol::witness()),
    };
    let across = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let got =
        geom_brep::intersect::plane_torus_section(&across, &torus, fixture_lever(1e308), band());
    assert!(
        matches!(&got, Err(SectionError::Escalated(d)) if d.predicate == Some(geom_brep::SectionPoseRead::PlaneTorusNormal.erased())),
        "a torus past the range escalates its pose: {got:?}"
    );
    // Audit #17, `Ring::parallel` at a crossing: a sphere coaxial with
    // the torus, crossing its tube, at the top of the range. Whether the
    // sphere crosses the tube is read first, over squares past the range,
    // so the pose escalates on a margin of no number
    // (`geom_brep::TorusPairRead::SphereTubeFloor`), and no crossing parallel is minted.
    let ball = sphere(0.0, 1.5e308);
    let got = geom_brep::pair_section(&ball, &torus, None, None::<geom_core::NoLane>, band());
    assert!(
        matches!(
            &got,
            Err(SectionError::Escalated(d))
                if d.predicate == Some(geom_brep::TorusPairRead::SphereTubeFloor.erased()) && d.margin.is_invalid()
        ),
        "a coaxial sphere crossing a torus past the range escalates its pose: {got:?}"
    );
}
