//! **A cone across a lofted wall is joined on the pair's section
//! value.** The loft prism's walls are held as splines, its two flat ones
//! too (`loft_prism_on_nets`); a cone standing through
//! the prism's floor beside a wall meets the wall in an arc from the
//! floor's rim back to it, which the join reads as the carried component
//! the section value lists. Every operation builds, at the volume an
//! independent quadrature of the slices gives, the cone's face on either
//! nappe of its frame. The section is of carriers, and a cone's carrier
//! has a second nappe its face does not hold: a cone wholly inside the
//! prism, whose far nappe alone meets a wall, joins as the nested bodies
//! it is. The prism as the loft stores it has planes for its flat walls,
//! and there the join has no carrier for the hyperbola and refuses typed.
//!
//! Each run is at the witness tolerance. Red against main before the
//! arm took a cone, where a germ on a cone and a spline has no frame
//! (`GermFrameUnsupported`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, loft_prism_on_nets, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The loft prism's volume in closed form: `4 + 3v(1 − v)` square metres
/// at height `2v`, over two metres.
const PRISM_VOLUME: f64 = 9.0;

/// The nappe of its frame a cone's face lies on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Nappe {
    /// The one the frame's axis points into: the base above the apex.
    Opening,
    /// The other: the apex above the base.
    Mirror,
}

/// The cone of base radius `r` and height `h` about `y`, its lower end
/// at the origin, its seam turned off the prism's planes, moved by
/// `pose`: its base below for the mirror nappe, its apex below for the
/// opening one.
fn cone(nappe: Nappe, r: f64, h: f64, pose: Affine3<f64>, t: Tol) -> AtRestBody<f64> {
    let at = |x, y| (Point2::new(x, y), 0.0);
    let profile = match nappe {
        Nappe::Mirror => vec![at(0.0, 0.0), at(r, 0.0), at(0.0, h)],
        Nappe::Opening => vec![at(0.0, 0.0), at(r, h), at(0.0, h)],
    };
    let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.37);
    let body = revolved_about_y(profile, sweep::Revolution::Full, t);
    let placed =
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&(pose * spin), t)).unwrap();
    // The face's nappe, read off its own surface: the side of the apex the
    // solid's middle lies on along the frame's axis.
    let half = if nappe == Nappe::Opening { h } else { 0.0 };
    let base = (pose * spin).transform_point(Point3::new(0.0, half, 0.0));
    let held = placed
        .faces()
        .find_map(|(f, _)| match placed.face_surface(f) {
            Ok(topo::Surface::Cone { frame, .. }) => {
                Some((base - frame.origin()).dot(frame.axis()))
            }
            _ => None,
        });
    assert_eq!(
        held.expect("the cone's face") > 0.0,
        nappe == Nappe::Opening,
        "the {nappe:?} nappe's face"
    );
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
/// difference builds no body, and is the volume 0.
fn every_operation_builds(
    what: &str,
    cone: &AtRestBody<f64>,
    (cone_volume, common): (f64, f64),
    t: Tol,
) {
    let prism = finished("the loft prism", loft_prism_on_nets(t), t);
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
        let ran = run();
        let built = ran.unwrap_or_else(|refusal| panic!("{what}: builds: {refusal:?}"));
        let Some(result) = built.body() else {
            assert!(want == 0.0, "{what}: is not empty");
            continue;
        };
        let body = &result.body;
        assert_eq!(topo::validate_geometric(body, t), Ok(()), "{what}: tier 3");
        let measured = topo::mass_properties(body, t, topo::test_support::pinned_resolution(t))
            .expect("the body measures");
        let (volume, pad) = (measured.enclosure.volume, measured.enclosure.volume_pad);
        println!(
            "{what}: V = {volume} ± {pad:e}, want {want}, {:?}",
            measured.stop
        );
        topo::test_support::assert_volume_near(&what, volume, pad, want, 1e-9);
        // Met is the target: `1024·ε` of mean displacement over the
        // body's boundary. The kernel's constant can run out first at
        // the least ε, on a certified width of its own: the widest
        // measured there is `1.1e-7`.
        let widest = match measured.stop {
            topo::Stop::Met => 1024.0 * t.eps() * measured.enclosure.surface_area,
            topo::Stop::Wall if t.eps() == test_utils::least_eps() => 1.5e-7,
            stop => panic!("{what}: stops at {stop:?}"),
        };
        assert!(
            pad <= widest,
            "{what}: the volume's half-width {pad:e} is past {widest:e}"
        );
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
    cone(Nappe::Mirror, 0.75, 1.5, to * up, t)
}

/// [`standing`] turned over about the prism's middle height, `z = 1`: its
/// apex there and its base at `z = 2½`, through the prism's ceiling. The
/// prism is its own mirror in that plane, so the common part's volume is
/// the standing cone's.
fn hanging(x: f64, y: f64, t: Tol) -> AtRestBody<f64> {
    let up = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::unit_x(),
        core::f64::consts::FRAC_PI_2,
    );
    let to = Affine3::translation(Vec3::new(x, y, 1.0));
    cone(Nappe::Opening, 0.75, 1.5, to * up, t)
}

/// The standing cone's volume.
const STANDING: f64 = core::f64::consts::PI * 0.75 * 0.75 * 1.5 / 3.0;

/// **A cone across the prism's flat wall and its floor**: the wall is
/// the plane `y = 1`, `0.1` from the cone's axis, so their arc is a
/// hyperbola's, from the floor's rim back to it. The apex stands at half
/// the wall's height, so the hyperbola's other branch, on the nappe the
/// cone's face does not hold, crosses the same wall above it.
#[test]
fn a_cone_on_its_mirror_nappe_across_a_flat_wall_builds_every_operation() {
    let t = Tol::witness();
    every_operation_builds(
        "the flat wall",
        &standing(0.1, 0.9, t),
        (STANDING, cone_inside_the_prism(|_| 0.1)),
        t,
    );
}

/// **On the plane that the loft stores for its flat wall, the same cuts
/// refuse by name**: a plane and a cone meet in a hyperbola, which the
/// section carries no edge for, as an extrusion's wall and a cone do.
#[test]
fn a_cone_across_a_lofts_plane_wall_refuses_its_hyperbola() {
    let t = Tol::witness();
    let prism = finished("the loft prism", sweep::test_support::loft_prism(t), t);
    for (what, cone) in [
        ("the mirror nappe", standing(0.1, 0.9, t)),
        ("the opening nappe", hanging(0.1, 0.9, t)),
    ] {
        for (op, ran) in [
            ("∪", topo::union(&prism, &cone, t)),
            ("∩", topo::intersect(&prism, &cone, t)),
            ("∖", topo::subtract(&prism, &cone, t)),
        ] {
            assert!(
                matches!(
                    ran,
                    Err(BooleanError::GermSectionOpenConic {
                        a_kind: geom::SurfaceKind::Plane,
                        b_kind: geom::SurfaceKind::Cone,
                        conic: geom_brep::OpenConic::Hyperbola,
                        ..
                    })
                ),
                "{what}: prism {op} cone: {:?}",
                ran.err()
            );
        }
    }
}

/// **A cone across the prism's ruled wall and its floor**: at height `z`
/// the wall's line runs from `(1, 1)` to `(1 + k, −1)`,
/// `k = 0.375·z(2 − z)`, so the wall is no quadric and the arc no conic. The
/// cone's far nappe crosses the wall above the apex here too.
#[test]
fn a_cone_on_its_mirror_nappe_across_a_ruled_wall_builds_every_operation() {
    let t = Tol::witness();
    let inside = |z: f64| {
        let k = 0.375 * z * (2.0 - z);
        0.9 * k / k.hypot(2.0)
    };
    every_operation_builds(
        "the ruled wall",
        &standing(1.0, 0.1, t),
        (STANDING, cone_inside_the_prism(inside)),
        t,
    );
}

/// **A cone on its opening nappe across the prism's flat wall and its
/// ceiling** ([`hanging`]): the mirror of the standing cone's row, the
/// far nappe crossing the wall below the apex.
#[test]
fn a_cone_on_its_opening_nappe_across_a_flat_wall_builds_every_operation() {
    let t = Tol::witness();
    every_operation_builds(
        "the opening nappe",
        &hanging(0.1, 0.9, t),
        (STANDING, cone_inside_the_prism(|_| 0.1)),
        t,
    );
}

/// **A cone whose far nappe alone meets a wall is nested.** The cone lies
/// inside the prism, its axis square to the ruled wall's line at height 1
/// and its apex 8 cm short of it, its base behind: the carriers meet in a
/// loop on the wall about the axis, on the nappe the face does not hold,
/// which no operation may cut. Red with that loop's witness read as in
/// the cone's face: the operation refuses to cut it in.
#[test]
fn a_cone_whose_far_nappe_alone_meets_a_wall_is_nested() {
    let t = Tol::witness();
    let volume = core::f64::consts::PI * 0.5 * 0.5 / 3.0;
    // The wall's line at height 1 runs from (1, 1) to (1.375, −1).
    let out = Vec3::new(2.0, 0.375, 0.0).normalize();
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), -out.y.acos());
    let base = Vec3::new(1.1875, 0.0, 1.0) - out * 1.08;
    every_operation_builds(
        "the far nappe",
        &cone(
            Nappe::Mirror,
            0.5,
            1.0,
            Affine3::translation(base) * turn,
            t,
        ),
        (volume, volume),
        t,
    );
}
