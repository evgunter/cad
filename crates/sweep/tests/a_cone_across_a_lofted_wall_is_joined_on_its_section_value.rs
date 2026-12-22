//! **A cone across a lofted wall is joined on the pair's section
//! value.** The loft prism's walls are splines; a cone standing through
//! the prism's floor beside a wall meets the wall in an arc from the
//! floor's rim back to it, which the join reads as the carried component
//! the section value lists. Every operation builds, at the volume an
//! independent quadrature of the slices gives. The section is of
//! carriers, and a cone's carrier has a second nappe its face does not
//! hold: a cone wholly inside the prism, whose mirror nappe alone meets a
//! wall, joins as the nested bodies it is.
//!
//! Each run is at the witness tolerance. Red against main before the
//! arm took a cone, where a germ on a cone and a spline has no frame
//! (`GermFrameUnsupported`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, loft_prism, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The loft prism's volume in closed form: `4 + 3v(1 − v)` square metres
/// at height `2v`, over two metres.
const PRISM_VOLUME: f64 = 9.0;

/// The words of the trimmed lane's span limit (`TRIM_IMAGE_SPANS`), where
/// a result's volume stops at `ε = 1e-12` on the carried arc's image.
const SPAN_LIMIT: &str = "more knot spans than the trimmed lane";

/// The cone of base radius `r` and height `h` about `y`, its base's
/// centre at the origin, its seam turned off the prism's planes, moved by
/// `pose`.
fn cone(r: f64, h: f64, pose: Affine3<f64>, t: Tol) -> AtRestBody<f64> {
    let profile = vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(r, 0.0), 0.0),
        (Point2::new(0.0, h), 0.0),
    ];
    let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.37);
    let body = revolved_about_y(profile, sweep::Revolution::Full, t);
    let placed =
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&(pose * spin), t)).unwrap();
    finished("the cone", placed, t)
}

/// **The part of the standing cone inside the prism**, apart from the
/// kernel: at height `z ∈ [0, 1]` a disc of radius `ρ = (1 − z)/2` cut by
/// the wall's line `inside(z)` from its centre (negative where the centre
/// stands outside), of area `ρ²·acos(−inside/ρ) + inside·√(ρ² − inside²)`.
/// The slices are integrated by Simpson's rule over `z = 1 − s²`, on
/// 200 000 panels: the area's one kink, where the wall's line leaves the
/// disc, costs it less than `1e-10`.
fn cone_inside_the_prism(inside: impl Fn(f64) -> f64) -> f64 {
    let slice = |s: f64| {
        let z = 1.0 - s * s;
        let (rho, d) = (0.5 * (1.0 - z), inside(z));
        let area = if d >= rho {
            core::f64::consts::PI * rho * rho
        } else if d <= -rho {
            0.0
        } else {
            rho * rho * (-d / rho).acos() + d * (rho * rho - d * d).sqrt()
        };
        2.0 * s * area
    };
    let n = 200_000_u32;
    let h = 1.0 / f64::from(n);
    let inner: f64 = (1..n)
        .map(|k| f64::from(2 + 2 * (k % 2)) * slice(f64::from(k) * h))
        .sum();
    h / 3.0 * (slice(0.0) + inner + slice(1.0))
}

/// **Every operation of the prism and `cone` builds a body tier 3 holds,
/// at the volume `common`, their common part, gives it**; an empty
/// difference builds no body, and is the volume 0. At `ε = 1e-12`, where
/// the wall is `crossed`, a run may stop at its result's volume instead,
/// by name ([`SPAN_LIMIT`]).
fn every_operation_builds(
    what: &str,
    cone: &AtRestBody<f64>,
    (cone_volume, common): (f64, f64),
    crossed: bool,
    t: Tol,
) {
    let prism = finished("the loft prism", loft_prism(t), t);
    type Run = Result<BooleanResult<f64>, BooleanError>;
    type Row<'a> = (&'a str, &'a dyn Fn() -> Run, f64);
    let rows: [Row<'_>; 5] = [
        (
            "prism ∪ cone",
            &|| topo::union(&prism, cone, t),
            PRISM_VOLUME + cone_volume - common,
        ),
        (
            "cone ∪ prism",
            &|| topo::union(cone, &prism, t),
            PRISM_VOLUME + cone_volume - common,
        ),
        ("prism ∩ cone", &|| topo::intersect(&prism, cone, t), common),
        (
            "prism ∖ cone",
            &|| topo::subtract(&prism, cone, t),
            PRISM_VOLUME - common,
        ),
        (
            "cone ∖ prism",
            &|| topo::subtract(cone, &prism, t),
            cone_volume - common,
        ),
    ];
    for (op, run, want) in rows {
        let what = format!("{what}: {op}");
        let built = match run() {
            Ok(built) => built,
            Err(refusal) => {
                assert!(
                    crossed
                        && t.eps() == 1e-12
                        && matches!(&refusal, BooleanError::ResultInvalid { findings }
                            if format!("{findings:?}").contains(SPAN_LIMIT)),
                    "{what}: builds: {refusal:?}"
                );
                continue;
            }
        };
        let Some(result) = built.body() else {
            assert!(want == 0.0, "{what}: is not empty");
            continue;
        };
        let body = &result.body;
        assert_eq!(topo::validate_geometric(body, t), Ok(()), "{what}: tier 3");
        let measured = topo::mass_properties(body, t, topo::test_support::pinned_resolution(t))
            .expect("the body measures")
            .met()
            .expect("the measure settles");
        println!(
            "{what}: V = {} ± {:e}, want {want}",
            measured.volume, measured.volume_pad
        );
        topo::test_support::assert_volume_near(
            &what,
            measured.volume,
            measured.volume_pad,
            want,
            1e-9,
        );
        if t.eps() != 1e-6 {
            assert!(
                measured.volume_pad <= 2e-5,
                "{what}: the volume's half-width {:e}",
                measured.volume_pad
            );
        }
    }
}

/// The cone standing on `z = −½` with its apex at `z = 1`, base radius
/// ¾, its axis through `(x, y)`.
fn standing(x: f64, y: f64, t: Tol) -> AtRestBody<f64> {
    let up = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::unit_x(),
        core::f64::consts::FRAC_PI_2,
    );
    let to = Affine3::translation(Vec3::new(x, y, -0.5));
    cone(0.75, 1.5, to * up, t)
}

/// The standing cone's volume.
const STANDING: f64 = core::f64::consts::PI * 0.75 * 0.75 * 1.5 / 3.0;

/// **A cone across the prism's flat wall and its floor**: the wall is
/// the plane `y = 1`, `0.1` from the cone's axis, so their arc is a
/// hyperbola's, from the floor's rim back to it. The apex stands at half
/// the wall's height, so the hyperbola's other branch, on the nappe the
/// cone's face does not hold, crosses the same wall above it.
#[test]
fn a_cone_across_a_flat_lofted_wall_builds_every_operation() {
    let t = Tol::witness();
    every_operation_builds(
        "the flat wall",
        &standing(0.1, 0.9, t),
        (STANDING, cone_inside_the_prism(|_| 0.1)),
        true,
        t,
    );
}

/// **A cone across the prism's ruled wall and its floor**: at height `z`
/// the wall's line runs from `(1, 1)` to `(1 + k, −1)`,
/// `k = 0.375·z(2 − z)`, so the wall is no quadric and the arc no conic. The mirror nappe
/// crosses the wall above the apex here too.
#[test]
fn a_cone_across_a_ruled_lofted_wall_builds_every_operation() {
    let t = Tol::witness();
    let inside = |z: f64| {
        let k = 0.375 * z * (2.0 - z);
        0.9 * k / k.hypot(2.0)
    };
    every_operation_builds(
        "the ruled wall",
        &standing(1.0, 0.1, t),
        (STANDING, cone_inside_the_prism(inside)),
        true,
        t,
    );
}

/// **A cone whose apex stands on the flat wall**: the wall `y = 1` holds
/// the cone's axis, so they meet in two rulings from the floor's rim to
/// the apex, a node of the section, and half the cone above the floor is
/// inside.
#[test]
fn a_cone_with_its_apex_on_a_flat_lofted_wall_builds_every_operation() {
    let t = Tol::witness();
    every_operation_builds(
        "the apex on the flat wall",
        &standing(0.1, 1.0, t),
        (STANDING, cone_inside_the_prism(|_| 0.0)),
        true,
        t,
    );
}

/// **A cone whose apex stands on the ruled wall**: at height 1 the wall's
/// line passes through `(1.1875, 0)`, the cone's axis, and at no other,
/// so the two arcs to the apex are no rulings.
#[test]
fn a_cone_with_its_apex_on_a_ruled_lofted_wall_builds_every_operation() {
    let t = Tol::witness();
    let inside = |z: f64| {
        let k = 0.375 * z * (2.0 - z);
        (k - 0.375) / k.hypot(2.0)
    };
    every_operation_builds(
        "the apex on the ruled wall",
        &standing(1.1875, 0.0, t),
        (STANDING, cone_inside_the_prism(inside)),
        true,
        t,
    );
}

/// **A cone whose mirror nappe alone meets a wall is nested.** The cone
/// lies inside the prism, its apex half a metre from the flat wall and
/// its base beyond: the carriers meet in a loop on the wall, on the nappe
/// the face does not hold, which no operation may cut.
#[test]
fn a_cone_whose_mirror_nappe_alone_meets_a_wall_is_nested() {
    let t = Tol::witness();
    let volume = core::f64::consts::PI * 0.5 * 0.5 / 3.0;
    every_operation_builds(
        "the mirror nappe",
        &cone(0.5, 1.0, Affine3::translation(Vec3::new(0.1, -0.5, 1.0)), t),
        (volume, volume),
        false,
        t,
    );
}
