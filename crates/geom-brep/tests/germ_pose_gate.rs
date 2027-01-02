//! **The C5 table asked about a POSE** (`route_pose`), and the aperture
//! division guards of the plane×cone arm.
//!
//! [`route`] answers per KIND pair, and every implemented arm below is
//! configuration-scoped. These rows hold `route_pose` to the arm it
//! asks, pose by pose: a pose the arm classifies keeps `implemented`, a
//! pose the arm routes to the general rung loses it and carries the
//! arm's own grounds, and an in-band pose escalates. The cylinder×
//! cylinder rows hold the one-sided reading: asked with the most
//! permissive evidence, the answer refuses only what no evidence would
//! admit.
//!
//! The aperture rows hold plane×cone to the file's BAND posture on the
//! cone's convention `α ∈ (0, π/2)` (the module docs; the posture itself
//! is the open row `a-cones-half-angle-band-has-no-lever-where-the-surface-is-minted`). Each was red before the guard: a cone at the
//! stored right angle minted an axis-normal circle `h·tan α ≈ 3e16`
//! metres wide, and a cone closed to `1e-300` answered its apex lane's
//! tangent generator. Both answers are the correctly rounded values for
//! the datums as stored; what the rows pin is the posture, which refuses
//! a cone whose aperture the band cannot tell from its convention's end.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::{band, eps};
use geom::{Surface, SurfaceKind};
use geom_brep::Reach;
use geom_brep::intersect::{PlaneConeSection, SectionError, plane_cone_section, route, route_pose};
use geom_brep::pair_section::cones::CONES_UNCLASSIFIED;
use geom_core::{Point3, Vec3};

const PI_6: f64 = core::f64::consts::FRAC_PI_6;
const PI_2: f64 = core::f64::consts::FRAC_PI_2;

fn plane(origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    let normal = normal.normalize();
    let seed = if normal.x.abs() < 0.9 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    Surface::Plane {
        frame: geom::Frame::new(
            origin,
            normal,
            (seed - normal * seed.dot(normal)).normalize(),
        ),
    }
}

/// A reach of `lever` about [`cone_z`]'s apex: the scalar extent these
/// rows read a pose at before `route_pose` took a [`Reach`].
fn at_apex(lever: f64) -> Reach<f64> {
    Reach::fixture(Point3::new(0.0, 0.0, 1.0), lever)
}

/// The `z`-axis cone, apex at `(0, 0, 1)`.
fn cone_z(half_angle: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(half_angle),
    ))
}

fn cyl(origin: Point3<f64>, axis: Vec3<f64>, radius: f64) -> Surface<f64> {
    let axis = axis.normalize();
    let seed = if axis.x.abs() < 0.9 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    Surface::Cylinder {
        frame: geom::Frame::new(origin, axis, (seed - axis * seed.dot(axis)).normalize()),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

/// The `y`-axis ring torus at the origin, `R = 2`, `r = 0.5`.
fn torus_y() -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    }
}

fn sphere(center: Point3<f64>, radius: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

/// `route_pose` in both argument orders: the table is symmetric and so
/// must its pose reading be.
fn served(a: &Surface<f64>, b: &Surface<f64>) -> bool {
    let ab = route_pose(a, b, &at_apex(4.0), band()).expect("the pose decides");
    let ba = route_pose(b, a, &at_apex(4.0), band()).expect("the pose decides");
    assert_eq!(ab.implemented, ba.implemented, "asymmetric: {a:?} / {b:?}");
    assert_eq!(ab.rung, route(a.kind(), b.kind()).rung);
    ab.implemented
}

/// **The configuration-scoped pairs, pose by pose.** Each pair's served
/// poses keep the kind-level answer and each refused pose loses it. A
/// gate reading the kind pair answers `true` on every row, so every
/// `false` below is a pose that gate admitted.
#[test]
fn each_scoped_arm_serves_its_own_poses_and_refuses_the_rest() {
    let cone = cone_z(PI_6);
    let apex = Point3::new(0.0, 0.0, 1.0);
    let tor = torus_y();
    let cases: Vec<(&str, Surface<f64>, &Surface<f64>, bool)> = vec![
        // plane × cone
        (
            "plane through the apex",
            plane(apex, Vec3::unit_x()),
            &cone,
            true,
        ),
        (
            "axis-normal plane",
            plane(Point3::new(0.0, 0.0, 3.0), Vec3::unit_z()),
            &cone,
            true,
        ),
        (
            "axis-parallel plane off the apex (a hyperbola)",
            plane(Point3::new(0.05, 0.0, 0.0), Vec3::unit_x()),
            &cone,
            true,
        ),
        (
            "tilted plane off the apex (an ellipse)",
            plane(Point3::new(0.0, 0.0, 3.0), Vec3::new(0.3, 0.0, 1.0)),
            &cone,
            true,
        ),
        (
            "plane parallel to a generator (a parabola)",
            plane(
                Point3::new(0.0, 0.0, 3.0),
                Vec3::new((PI_2 - PI_6).sin(), 0.0, (PI_2 - PI_6).cos()),
            ),
            &cone,
            true,
        ),
        // plane × torus
        (
            "axis-containing plane",
            plane(Point3::new(0.0, 0.0, 0.0), Vec3::unit_x()),
            &tor,
            true,
        ),
        (
            "axis-normal plane",
            plane(Point3::new(0.0, 0.2, 0.0), Vec3::unit_y()),
            &tor,
            true,
        ),
        (
            "axis-parallel plane off the axis (a spiric's two ovals)",
            plane(Point3::new(0.05, 0.0, 0.0), Vec3::unit_x()),
            &tor,
            true,
        ),
        (
            "axis-parallel plane past the inner equator (one folded loop, marched)",
            plane(Point3::new(1.8, 0.0, 0.0), Vec3::unit_x()),
            &tor,
            true,
        ),
        (
            "tilted plane (marched)",
            plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.3, 1.0, 0.0)),
            &tor,
            true,
        ),
    ];
    for (what, a, b, want) in &cases {
        assert_eq!(served(a, b), *want, "{what}");
    }
    // cone × cylinder, the cone first and second: the section value
    // builds every pose, the coaxial circles in closed form and the
    // quartic by its sweep.
    let z = Vec3::unit_z();
    for (what, c, want) in [
        ("coaxial", cyl(apex, z, 0.5), true),
        (
            "coaxial, cylinder origin elsewhere on the axis",
            cyl(Point3::new(0.0, 0.0, -2.0), -z, 0.5),
            true,
        ),
        (
            "parallel but offset",
            cyl(Point3::new(0.1, 0.0, 1.0), z, 0.5),
            true,
        ),
        ("tilted", cyl(apex, Vec3::new(0.2, 0.0, 1.0), 0.5), true),
    ] {
        assert_eq!(served(&cone, &c), want, "cone x cylinder, {what}");
    }
}

/// **The refused pose carries the reading's grounds**, not the kind
/// pair's note: a consumer that surfaces `note` must say why THIS pose is
/// not served, and the kind-level note says what the arm does serve. Two
/// cones through one apex, which the section value classifies by no
/// reading, carry its words.
#[test]
fn a_refused_pose_carries_the_arms_own_grounds() {
    let cone = cone_z(PI_6);
    let through = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_x(), Vec3::unit_y()),
        geom::ConeSlope::fixture_half_angle(0.4),
    ));
    let kind = route(SurfaceKind::Cone, SurfaceKind::Cone);
    for (a, b) in [(&cone, &through), (&through, &cone)] {
        let posed = route_pose(a, b, &at_apex(4.0), band()).unwrap();
        assert!(!posed.implemented);
        assert_ne!(posed.note, kind.note);
        assert_eq!(posed.note, CONES_UNCLASSIFIED);
    }
}

/// **Cylinder × cylinder, read one-sidedly.** Asked with the most
/// permissive evidence: every pose is on the section value, so none is
/// refused, unequal radii and skew axes included.
#[test]
fn cylinder_pairs_are_refused_only_where_no_evidence_admits_them() {
    let x = Vec3::unit_x();
    let z = Vec3::unit_z();
    let o = Point3::new(0.0, 0.0, 0.0);
    let base = cyl(o, z, 0.5);
    for (what, c, want) in [
        ("equal radii, crossing axes", cyl(o, x, 0.5), true),
        (
            "equal radii, parallel axes",
            cyl(Point3::new(0.7, 0.0, 0.0), z, 0.5),
            true,
        ),
        ("unequal radii, crossing axes", cyl(o, x, 0.55), true),
        (
            "equal radii, skew axes",
            cyl(Point3::new(0.3, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.5),
            true,
        ),
    ] {
        assert_eq!(served(&base, &c), want, "{what}");
    }
}

/// **Every pose of the unscoped implemented pairs is served** where a
/// reading classifies it: a cone against a sphere is among them, its
/// coaxial pose the closed form's and every other the general rung's. Two
/// cones through one apex, which the section value reads elsewhere and no
/// closed form serves, are not.
#[test]
fn unscoped_pairs_answer_the_kind_table() {
    let cone = cone_z(PI_6);
    let tilted = plane(Point3::new(0.0, 0.0, 3.0), Vec3::new(0.3, 0.0, 1.0));
    let s = sphere(Point3::new(0.2, 0.1, 0.0), 1.0);
    let c = cyl(Point3::new(0.3, 0.0, 0.0), Vec3::new(0.1, 0.2, 1.0), 0.4);
    assert!(served(&tilted, &s));
    assert!(served(&tilted, &c));
    assert!(served(&c, &s));
    assert!(served(&s, &sphere(Point3::new(1.0, 0.0, 0.0), 0.7)));
    assert!(served(&cone, &sphere(Point3::new(0.0, 0.0, -1.0), 0.5)));
    assert!(served(&cone, &sphere(Point3::new(0.3, 0.0, 2.0), 0.5)));
    assert!(!served(&cone, &cone_z(0.4)));
}

/// **An in-band pose escalates**; it is neither served nor refused. The
/// axis-parallel plane `3ε` off a cone's apex is the apex lane's
/// neighbour at this ε.
#[test]
fn an_in_band_pose_escalates() {
    let cone = cone_z(PI_6);
    let near = plane(Point3::new(3.0 * eps(), 0.0, 0.0), Vec3::unit_x());
    let err = route_pose(&near, &cone, &at_apex(4.0), band()).expect_err("in band");
    assert!(matches!(err, SectionError::Escalated(_)), "{err:?}");
}

/// **A cone on its convention's edge offers the tolerance that parts it.**
/// A cone half a tolerance short of a right angle is decided Zero, and a
/// smaller tolerance decides it open, so the section and the march both
/// name one, sized by the margin decided; and the section builds under it.
#[test]
fn a_cone_on_its_conventions_edge_offers_a_smaller_tolerance() {
    let band = geom_core::Band::new(1e-6, 1e-5).unwrap();
    let cone = cone_z(5.0e-7f64.acos());
    let cut = plane(Point3::new(0.0, 0.0, 3.0), Vec3::unit_z());
    let refused = plane_cone_section(&cut, &cone, &at_apex(1.0), band).unwrap_err();
    let SectionError::ConeAtTheBand { what, at } = refused else {
        panic!("decided Zero: {refused:?}");
    };
    let offer = "or, if this half-angle is intended, tighten the tolerance below ";
    let said = refused.to_string();
    assert!(said.contains(offer), "the section: {said}");
    let marched = geom_brep::ConeTorusRefusal::Aperture { what, at };
    let said = geom_brep::SsiError::of_cone_torus_pose(marched)
        .ending(geom_brep::recourse::Reading::Build);
    let (_, number) = said
        .split_once(offer)
        .unwrap_or_else(|| panic!("the march: {said}"));
    let below: f64 = number.trim_end_matches(" m").parse().unwrap();
    let finer = geom_core::Band::new(0.5 * below, 5.0 * below).unwrap();
    let built = plane_cone_section(&cut, &cone, &at_apex(1.0), finer);
    assert!(built.is_ok(), "under the tolerance offered: {built:?}");
}

/// **The axis-normal lane's `cos α` clause, decided on the band.** One
/// ulp under a right angle `cos α` is `2.8e-16`, inside the band, and
/// the arm used to mint a "circle" of radius `h·tan α ≈ 1e16` from it.
/// Red before the guard: `Ok(AxisNormalCircle)`.
#[test]
fn a_right_angled_cone_refuses_the_axis_normal_division() {
    let right = core::f64::consts::FRAC_PI_2;
    let cone = cone_z(f64::from_bits(right.to_bits() - 1));
    let cut = plane(Point3::new(0.0, 0.0, 3.0), Vec3::unit_z());
    let got = plane_cone_section(&cut, &cone, &at_apex(1.0), band());
    assert!(
        matches!(got, Err(SectionError::ConeAtTheBand { .. })),
        "the cos alpha division must be decided first, got {got:?}"
    );
    // The in-band twin escalates on the guard's own name.
    let cone = cone_z((3.0 * eps()).acos());
    let Err(SectionError::Escalated(diag)) = plane_cone_section(&cut, &cone, &at_apex(1.0), band())
    else {
        panic!("the in-band aperture must escalate");
    };
    assert_eq!(
        diag.predicate,
        geom_brep::SectionPoseRead::PlaneConeCos.erased()
    );
}

/// **The apex lane's `sin α` clause, decided on the band.** A cone
/// closed to within ε of its axis, cut by a plane through its apex,
/// used to answer the tangent-generator lane. Red before the guard:
/// `Ok(ApexTangentLine)`.
#[test]
fn a_closed_cone_refuses_the_apex_lane_division() {
    let cone = cone_z(1e-300);
    let through = plane(Point3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 1e-17));
    let got = plane_cone_section(&through, &cone, &at_apex(1.0), band());
    assert!(
        matches!(got, Err(SectionError::ConeAtTheBand { .. })),
        "the sin alpha division must be decided first, got {got:?}"
    );
    let cone = cone_z((3.0 * eps()).asin());
    let Err(SectionError::Escalated(diag)) =
        plane_cone_section(&through, &cone, &at_apex(1.0), band())
    else {
        panic!("the in-band aperture must escalate");
    };
    assert_eq!(
        diag.predicate,
        geom_brep::SectionPoseRead::PlaneConeSin.erased()
    );
    // A cone well inside its convention keeps its lanes.
    assert!(matches!(
        plane_cone_section(&through, &cone_z(PI_6), &at_apex(1.0), band()),
        Ok(PlaneConeSection::ApexLinePair { .. })
    ));
}

/// **The pose is read over the caller's reach.** A cylinder tilted off
/// a cone's axis by `ε/10` is coaxial to within the band over a unit
/// reach, and in the band over a reach of thirty: the same two surfaces
/// are served for an edge near the apex and escalate for one far from
/// it. A `route_pose` that dropped its reach for a constant answers
/// both the same.
#[test]
fn the_pose_is_read_over_the_callers_reach() {
    let cone = cone_z(PI_6);
    let tilt = 0.1 * eps();
    let c = cyl(Point3::new(0.0, 0.0, 1.0), Vec3::new(tilt, 0.0, 1.0), 0.5);
    let near = route_pose(&cone, &c, &at_apex(1.0), band()).expect("decides at a unit reach");
    let far = route_pose(&cone, &c, &at_apex(30.0), band());
    assert!(near.implemented, "within the band over a unit reach");
    assert!(
        matches!(far, Err(SectionError::Escalated(ref d)) if d.predicate == geom_brep::SectionPoseRead::ConeCylinderParallel.erased()),
        "in the band over a reach of thirty: {far:?}"
    );
}

/// **A pose the arm cannot classify is not served.** The aperture
/// guards run ahead of plane×cone's pose trileans, so a cone whose
/// `cos α` is inside the band refuses before the tilt is ever read. The
/// same tilted plane against a classifiable cone is the served ellipse,
/// so the guard is the only thing refusing here.
#[test]
fn an_unclassified_pose_is_not_served() {
    let cone = cone_z((0.2 * eps()).acos());
    let tilted = plane(Point3::new(0.0, 0.0, 3.0), Vec3::new(0.3, 0.0, 1.0));
    let p = route_pose(&tilted, &cone, &at_apex(1.0), band()).unwrap();
    assert!(!p.implemented, "an operand guard classified no pose");
    let control = route_pose(&tilted, &cone_z(0.5), &at_apex(1.0), band()).unwrap();
    assert!(control.implemented, "the classifiable twin is the ellipse");
}

/// **The aperture guard is levered by the arm's extent.** `sin α = 20ε`
/// over a unit reach is definitely open; over a reach of `0.01` it is
/// inside the band. A guard that dropped its lever answers both alike.
#[test]
fn the_aperture_guard_is_levered_by_extent() {
    let cone = cone_z(20.0 * eps());
    let through = plane(Point3::new(0.0, 0.0, 1.0), Vec3::unit_x());
    assert!(plane_cone_section(&through, &cone, &at_apex(1.0), band()).is_ok());
    assert!(matches!(
        plane_cone_section(&through, &cone, &at_apex(0.01), band()),
        Err(SectionError::ConeAtTheBand { .. })
    ));
}

/// **Every section that divides by a cone's aperture decides it under its
/// own two names, across its own lever, and refuses its ends alike.** A
/// cone whose sine, or cosine, is `3ε` over the site's lever escalates
/// on that site's sine, or cosine, with a margin of `3ε`: the region's
/// centre and the torus's stand off the apex, so a lever read from
/// either centre is another number. A cone of `1e-300` rad, and one an
/// ulp short of a right angle, stand at the band, and the refusal says
/// which end.
///
/// Mutants: a site handing its two decisions over in the other order, or
/// another site's; the home reading one clause for both; a site's lever
/// read from its ball's centre (`region.lever()` in `cones::carrier`,
/// `ball.lever()` in `ConeTorusPose::decide`).
#[test]
fn every_cone_section_decides_the_aperture_under_its_own_names() {
    use geom_brep::pair_section::{ConeDecision, ConeRuledPose, ConeTorusPose};
    use geom_brep::{
        ConeTorusRead, ExtentBall, SectionPoseRead as Pose, cone_cylinder_section,
        cone_sphere_section, cone_torus_section,
    };
    type Read = Box<dyn Fn(&Surface<f64>) -> Result<(), SectionError>>;
    let apex = Point3::new(0.0, 0.0, 1.0);
    // One metre off the apex, one in radius: two metres of lever.
    let ball = ExtentBall::fixture(Point3::new(0.0, 0.0, 2.0), 1.0);
    let from_apex = 2.0;
    let normal = plane(Point3::new(0.0, 0.0, 1.5), Vec3::unit_z());
    let wall = cyl(apex, Vec3::unit_z(), 0.5);
    let globe = sphere(apex, 0.5);
    let tube = Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.5), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(0.5, 0.1, geom_core::Tol::witness()),
    };
    let [wall_2, tube_2] = [wall.clone(), tube.clone()];
    // The torus's ball is `R + r = 0.6` about its centre, half a metre
    // off the apex, and its lever is doubled.
    let from_torus = 2.0 * (0.5 + 0.6);
    let passed = ExtentBall::fixture(apex, 1.5).lever();
    let sites: [(&str, _, f64, Read); 6] = [
        (
            "plane",
            [Pose::PlaneConeSin.erased(), Pose::PlaneConeCos.erased()],
            from_apex,
            Box::new(move |c| plane_cone_section(&normal, c, &Reach::Ball(ball), band()).map(drop)),
        ),
        (
            "sphere",
            [Pose::ConeSphereSin.erased(), Pose::ConeSphereCos.erased()],
            1.5,
            Box::new(move |c| cone_sphere_section(c, &globe, passed, band()).map(drop)),
        ),
        (
            "torus",
            [Pose::ConeTorusSin.erased(), Pose::ConeTorusCos.erased()],
            1.5,
            Box::new(move |c| cone_torus_section(c, &tube, passed, band()).map(drop)),
        ),
        (
            "cylinder",
            [
                Pose::ConeCylinderSin.erased(),
                Pose::ConeCylinderCos.erased(),
            ],
            from_apex,
            Box::new(move |c| cone_cylinder_section(c, &wall, ball, band()).map(drop)),
        ),
        (
            "ruled pose",
            [
                ConeDecision::ApertureSin.erased(),
                ConeDecision::ApertureCos.erased(),
            ],
            from_apex,
            Box::new(move |c| {
                ConeRuledPose::decide(c, &wall_2, ball, band())
                    .expect("a cone and a cylinder")
                    .map(drop)
            }),
        ),
        (
            "torus pose",
            [
                ConeTorusRead::ApertureSin.erased(),
                ConeTorusRead::ApertureCos.erased(),
            ],
            from_torus,
            Box::new(move |c| {
                ConeTorusPose::decide(c, &tube_2, band())
                    .expect("a cone and a torus")
                    .map(drop)
                    .map_err(SectionError::from)
            }),
        ),
    ];
    let ulp_inside = f64::from_bits(PI_2.to_bits() - 1);
    for (site, names, lever, read) in sites {
        let s = 3.0 * eps() / lever;
        for (angle, name) in [s.asin(), s.acos()].into_iter().zip(names) {
            let Err(SectionError::Escalated(diag)) = read(&cone_z(angle)) else {
                panic!("{site}: an in-band aperture escalates");
            };
            assert_eq!(diag.predicate, name, "{site}");
            let margin = geom_core::test_support::upper(diag.reading().margin);
            assert!(
                (margin / (3.0 * eps()) - 1.0).abs() < 1e-3,
                "{site}: {name:?} read {margin:e}, not 3ε, over {lever}"
            );
        }
        for (angle, end) in [(1e-300, "zero"), (ulp_inside, "a right angle")] {
            let got = read(&cone_z(angle));
            assert!(
                matches!(got, Err(SectionError::ConeAtTheBand { what, .. }) if what.contains(end)),
                "{site}, at {end}: {got:?}"
            );
        }
    }
}
