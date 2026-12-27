//! **Sections read at the least admitted band, stated far out.** Each row
//! states a pose 900 m or more from the origin and reads it at the least
//! admitted band (the least ε, [`test_utils::least_eps`], at K 10), whose
//! headroom is the admission floor.
//! The cylinder rows and the cone × sphere row store their data across the
//! box (the cylinders' axis origins some 2,500 m apart, the sphere's centre
//! 2,000 m from the cone's apex), where an `f64` chain from a
//! world-coordinate difference rounds at that distance. The cone apex,
//! coaxial sphere and cone × cylinder rows hold both surfaces near one
//! corner, where the coordinates round at the box's edge. Each pose's exact answer
//! is set by its construction (dyadic coordinates whose differences are
//! exact), so a row asks only that no read is definite on the wrong side:
//! a refusal is allowed, a wrong answer is not.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/pair_section/ruling.rs",
    "crates/geom-brep/src/pair_section/cylinders.rs",
    "crates/geom-brep/src/pair_section/cones.rs",
    "crates/geom-brep/src/pair_section/torus.rs",
    "crates/geom-brep/src/pair_section/cone_torus.rs",
    "crates/geom/src/surfaces/cone_slope.rs",
    "crates/geom-core/src/exact.rs",
];

use geom::Surface;
use geom_brep::{ComponentShape, ExtentBall, KtStance, PairPose, SectionRead};
use geom_core::{Band, Point3, Tol, Vec3};

/// The least admitted band: the least ε at `K = 10`.
fn least() -> Band {
    let eps = test_utils::least_eps();
    Band::new(eps, 10.0 * eps).unwrap()
}

/// A band below the least admitted one, `ε = 2e-13`, `K = 10`: no run
/// admits it, and a row reads it directly where it needs a reading's
/// rounding to pass the band's headroom.
fn below_least() -> Band {
    Band::new(2e-13, 2e-12).unwrap()
}

fn frame(o: Point3<f64>, axis: Vec3<f64>, u: Vec3<f64>) -> geom::Frame<f64> {
    geom::Frame::new(o, axis, u)
}

fn cylinder(o: Point3<f64>, axis: Vec3<f64>, u: Vec3<f64>, r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(o, axis, u),
        radius: geom::Radius::fixture(r, Tol::witness()),
    }
}

fn sphere(c: Point3<f64>, r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: frame(c, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, Tol::witness()),
    }
}

/// What a section read says, by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Read {
    /// No component: the surfaces are apart over the region.
    Apart,
    /// Point components only: a touch.
    Touch,
    /// A curve component: the surfaces cross.
    Cross,
    /// Refused (escalated, routed, or undecided).
    Refused,
}

fn read(a: &Surface<f64>, b: &Surface<f64>, region: ExtentBall<f64>) -> Read {
    match geom_brep::pair_section(a, b, Some(region), None::<geom_core::NoLane>, least()) {
        Ok(SectionRead::Built(section)) => {
            let Some(parts) = section.counted() else {
                return Read::Refused;
            };
            if parts.is_empty() {
                Read::Apart
            } else if parts
                .iter()
                .all(|c| matches!(c.shape, ComponentShape::Point))
            {
                Read::Touch
            } else {
                Read::Cross
            }
        }
        _ => Read::Refused,
    }
}

/// One ulp of a coordinate near 900 m: `2⁻⁴³` (≈ 1.1e-13 m).
const ULP_900: f64 = 1.0 / (1u64 << 43) as f64;

/// **Two cylinders across the box, axes square, read through their
/// tangency.** The first's axis runs along `x` through `(900, −900, −900)`,
/// the second's along `y` through `(−900, 900, z)`: the common
/// perpendicular is the `z` line at `(−900, −900)`, and the gap between the
/// axes is `z + 900` exactly. The radii `0.5` and `0.75` touch where the gap
/// is `1.25`; the pose is read at that gap and `±40` ulps of `z` off it
/// (`±4.5e-12` m, past `Kε`). The stored origins stand some 2,500 m from
/// the meeting, so every reading of the gap rounds at that scale. At the
/// touch the read is a touch or a refusal; past it apart or a refusal;
/// short of it a crossing or a refusal. Red against the discriminant's
/// rounding read with the wrong sign.
#[test]
fn square_cylinders_across_the_box_read_no_wrong_side() {
    let (r1, r2) = (0.5, 0.75);
    let first = cylinder(
        Point3::new(900.0, -900.0, -900.0),
        Vec3::unit_x(),
        Vec3::unit_y(),
        r1,
    );
    let region = ExtentBall::fixture(Point3::new(-900.0, -900.0, -899.4), 3.0);
    let at = |steps: f64| {
        let z = -900.0 + (r1 + r2) + steps * ULP_900;
        let second = cylinder(
            Point3::new(-900.0, 900.0, z),
            Vec3::unit_y(),
            Vec3::unit_z(),
            r2,
        );
        read(&first, &second, region)
    };
    let touch = at(0.0);
    assert!(
        matches!(touch, Read::Touch | Read::Refused),
        "the touch read {touch:?}"
    );
    let apart = at(40.0);
    assert!(
        matches!(apart, Read::Apart | Read::Refused),
        "4.5e-12 m apart read {apart:?}"
    );
    let crossing = at(-40.0);
    assert!(
        matches!(crossing, Read::Cross | Read::Refused),
        "4.5e-12 m deep read {crossing:?}"
    );
}

/// **Crossing cylinders at the escalation edge of their nest level refuse,
/// near the origin and 900 m out**, at a band below the least admitted
/// one ([`below_least`]): at an admitted band the discriminant's rounding
/// fits the headroom, and 900 m out the pose reads its crossing. The thinner wall (radius `rho`) along
/// `x`, the partner (radius `r`) along a direction 45° off it, their axes
/// `r − rho − Kε` apart: the nest level's margin stands on the band's
/// escalation edge, within the discriminant's own rounding of it. The
/// sweep reads the discriminant across that rounding, so the pose
/// refuses rather than read a crossing it cannot tell from the nest. Red
/// against the discriminant's rounding read with the wrong sign, which
/// reads a definite crossing at both.
#[test]
fn crossing_cylinders_at_the_nest_levels_escalation_edge_refuse() {
    let band = below_least();
    for (off, rho, r) in [(0.0, 0.5, 0.75), (900.0, 0.3, 1.0)] {
        let base = Point3::new(-off, -off, -off);
        let a = core::f64::consts::FRAC_PI_4;
        let gap = (r - rho) - band.escalate();
        let first = cylinder(
            base + Vec3::new(2.0 * off, 0.0, 0.0),
            Vec3::unit_x(),
            Vec3::unit_y(),
            rho,
        );
        let dir = Vec3::new(a.cos(), a.sin(), 0.0);
        let second = cylinder(
            base + Vec3::new(0.0, 0.0, gap) + dir * (-2.0 * off),
            dir,
            Vec3::unit_z(),
            r,
        );
        let region = ExtentBall::fixture(base + Vec3::new(0.0, 0.0, gap * 0.5), 4.0);
        let got = read(&first, &second, region);
        assert_eq!(
            got,
            Read::Refused,
            "{off} m out (rho {rho}, r {r}): read {got:?}"
        );
    }
}

fn cone(apex: Point3<f64>, axis: Vec3<f64>, u: Vec3<f64>, alpha: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        frame(apex, axis, u),
        geom::ConeSlope::fixture_half_angle(alpha),
    ))
}

fn torus(c: Point3<f64>, big: f64, small: f64) -> Surface<f64> {
    Surface::Torus {
        frame: frame(c, Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(big, small, Tol::witness()),
    }
}

/// `5Kε` at the least band: past the escalation by four bands, and past
/// the `f64` placement of a tangency stated across the box (some `1e-13`
/// m) by far.
const CLEAR: f64 = 1e-11;

/// **A sphere against a cone across the box reads no wrong side.** The
/// cone's apex near one corner (axis `z`, half-angle `atan(3/4)`), a
/// sphere centred near the opposite corner in its meridian plane, `3·CLEAR`
/// short of and past the generator's tangency (the decision is read across
/// a rounding charge of about `1e-11` m at this size): apart or a refusal
/// short of it, a crossing or a refusal past it.
#[test]
fn a_sphere_against_a_cone_across_the_box_reads_no_wrong_side() {
    let apex = Point3::new(-900.0, -900.0, -900.0);
    let alpha = 0.75f64.atan();
    let k = cone(apex, Vec3::unit_z(), Vec3::unit_x(), alpha);
    // The centre `1600` out from the axis and `1200` up it: its distance
    // from the generator is `1600·cos α − 1200·sin α` = 560.
    let c = apex + Vec3::new(1600.0, 0.0, 1200.0);
    let touch = 1600.0 * alpha.cos() - 1200.0 * alpha.sin();
    let region = ExtentBall::fixture(Point3::new(0.0, 0.0, 0.0), 1700.0);
    for (d, ok) in [
        (-3.0 * CLEAR, [Read::Apart, Read::Refused]),
        (3.0 * CLEAR, [Read::Cross, Read::Refused]),
    ] {
        let got = read(&k, &sphere(c, touch + d), region);
        assert!(
            ok.contains(&got),
            "a sphere {d:e} m off the tangency read {got:?}"
        );
    }
}

/// **A cone's apex on a torus across the box reads no wrong side.** A torus
/// (radii `2`, `0.5`) centred near one corner and a cone whose apex stands
/// `CLEAR` inside and outside its tube on the outer equator, the cone's
/// axis leaving toward the opposite corner: the apex is off the torus both
/// times, so the read is the general pose's or a refusal, never the
/// apex-on-torus node.
#[test]
fn a_cones_apex_by_a_torus_across_the_box_reads_off_it() {
    let centre = Point3::new(-900.0, -900.0, -900.0);
    let ring = torus(centre, 2.0, 0.5);
    let axis = Vec3::new(1.0, 1.0, 1.0).normalize();
    let region = ExtentBall::fixture(centre, 4.0);
    for d in [-CLEAR, CLEAR] {
        let k = cone(
            centre + Vec3::new(2.5 + d, 0.0, 0.0),
            axis,
            axis.orthonormal_basis().0,
            0.35,
        );
        let got =
            geom_brep::pair_section(&k, &ring, Some(region), None::<geom_core::NoLane>, least());
        let on = matches!(
            &got,
            Ok(SectionRead::Built(s))
                if matches!(s.pose(), PairPose::ConeTorus(pose) if matches!(pose.stance(), KtStance::Apex(_)))
        );
        assert!(!on, "an apex {d:e} m off the tube read on it: {got:?}");
    }
}

/// **A sphere coaxial with a torus across the box reads no wrong side.** A
/// torus (radii `2`, `0.5`) centred near one corner and a sphere on its
/// axis at its centre, of radius `1.5 ∓ CLEAR`: short of the tube's inner
/// equator apart or a refusal, past it a crossing or a refusal.
#[test]
fn a_coaxial_sphere_by_a_torus_across_the_box_reads_no_wrong_side() {
    let centre = Point3::new(900.0, -900.0, 900.0);
    let ring = torus(centre, 2.0, 0.5);
    let region = ExtentBall::fixture(centre, 3.0);
    for (d, ok) in [
        (-CLEAR, [Read::Apart, Read::Refused]),
        (CLEAR, [Read::Cross, Read::Refused]),
    ] {
        let got = read(&sphere(centre, 1.5 + d), &ring, region);
        assert!(
            ok.contains(&got),
            "a sphere {d:e} m off the inner equator read {got:?}"
        );
    }
}

/// **A cylinder against a cone across the box reads no wrong side** (the
/// ruled cone's discriminant). The cone's apex near one corner (axis `z`,
/// 30°), a cylinder along `y` through `(2, 0, 1)` from the apex, of radius
/// `2 cos 30° − sin 30° ∓ CLEAR`: short of the generator's tangency apart
/// or a refusal, past it a crossing or a refusal.
#[test]
fn a_cylinder_against_a_cone_across_the_box_reads_no_wrong_side() {
    let apex = Point3::new(900.0, 900.0, -900.0);
    let a = core::f64::consts::FRAC_PI_6;
    let k = cone(apex, Vec3::unit_z(), Vec3::unit_x(), a);
    let touch = 2.0 * a.cos() - a.sin();
    let region = ExtentBall::fixture(apex + Vec3::new(1.5, 0.0, 1.0), 2.5);
    for (d, ok) in [
        (-CLEAR, [Read::Apart, Read::Refused]),
        (CLEAR, [Read::Cross, Read::Refused]),
    ] {
        let wall = cylinder(
            apex + Vec3::new(2.0, 0.0, 1.0),
            Vec3::unit_y(),
            Vec3::unit_z(),
            touch + d,
        );
        let got = read(&k, &wall, region);
        assert!(
            ok.contains(&got),
            "a cylinder {d:e} m off the tangency read {got:?}"
        );
    }
}
