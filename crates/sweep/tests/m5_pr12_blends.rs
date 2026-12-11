//! **The analytic blend arms, pinned against their closed forms**
//! (M5 PR 12 §2).
//!
//! These rows are the geometric half of the ordering claim: the
//! setbacks the battery refuses on are these functions' outputs, so
//! if the closed forms here are right, predicate 2 is measuring the
//! real thing. They also pin the two structural facts the corner
//! patch rests on — the corner ball's centre lies on EVERY incident
//! blend cylinder's axis, and both have radius `r`, which is what
//! makes sphere and cylinder tangent along a whole circle rather than
//! crossing — and the second-order separation that keeps those
//! circular trimlines jet-determinate.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::Curve3;
use geom::Surface;
use geom_brep::{implicit_residual, tangent_jet};
use geom_core::{Point3, UnitVec3, Vec3};
use sweep::blend::arms::{corner_ball, plane_plane_blend, plane_sphere_blend};
use sweep::blend::{Convexity, blend_sense};
use sweep::test_support::Minted;

/// The box edge at `x = y = 0` of the solid `x, y > 0`: outward
/// normals `−x̂`, `−ŷ`, edge along `+ẑ`. The blend is the cylinder of
/// radius `r` about `(r, r, ·)`, the trimlines are the rulings at
/// `(0, r, ·)` and `(r, 0, ·)`, and the setback is exactly `r`.
#[test]
fn plane_plane_blend_on_a_right_dihedral_is_the_quarter_cylinder() {
    let r = 0.15;
    let b = plane_plane_blend(
        Point3::new(0.0, 0.0, 0.4),
        geom_core::UnitVec3::exact_z(),
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        geom_core::Size::fixture(r),
        Convexity::Convex,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .minted(geom_core::Tol::witness());
    let Surface::Cylinder { frame, radius, .. } = b.surface else {
        panic!("a plane–plane blend is a cylinder");
    };
    let (origin, axis) = (frame.origin(), frame.axis());
    assert!((origin.x - r).abs() < 1e-15 && (origin.y - r).abs() < 1e-15);
    assert!((axis - Vec3::new(0.0, 0.0, 1.0)).norm() < 1e-15);
    assert!((radius.get() - r).abs() < 1e-15);
    assert_eq!(b.record.band.spine().curvature(), 0.0, "a straight spine");
    assert!((b.trim_a.1 - r).abs() < 1e-15, "the 90° setback is r");
    assert!((b.trim_b.1 - r).abs() < 1e-15);
    let Curve3::Line(geom::Line { origin: oa, .. }) = b.trim_a.0 else {
        panic!("a straight trimline");
    };
    assert!(
        (oa.x).abs() < 1e-15 && (oa.y - r).abs() < 1e-15,
        "on x = 0 at y = r"
    );
}

/// The setback closed form `r·tan(φ/2)` (φ = the outward-normal
/// angle), checked away from the right angle where the two candidate
/// formulas would agree by accident. A shallow wedge sets back less
/// than `r`; a sharp one sets back more.
#[test]
fn plane_plane_setback_is_r_times_tan_half_the_normal_angle() {
    let r = 0.1;
    for phi_deg in [30.0_f64, 60.0, 90.0, 120.0, 150.0] {
        let phi = phi_deg.to_radians();
        let n_a = Vec3::new(-1.0, 0.0, 0.0);
        let n_b = Vec3::new(-phi.cos(), -phi.sin(), 0.0);
        let b = plane_plane_blend(
            Point3::new(0.0, 0.0, 0.0),
            geom_core::UnitVec3::exact_z(),
            n_a,
            n_b,
            geom_core::Size::fixture(r),
            Convexity::Convex,
            geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
        )
        .minted(geom_core::Tol::witness());
        let want = r * (phi / 2.0).tan();
        assert!(
            (b.trim_a.1 - want).abs() < 1e-12,
            "φ = {phi_deg}°: setback {} vs r·tan(φ/2) = {want}",
            b.trim_a.1
        );
    }
}

/// A CONCAVE chain rolls the ball on the other side: the centre moves
/// to the opposite side of both supports, and the blend face's sense
/// bit is `false` — read off the stored convexity verdict, never off
/// a sampled normal (S10/S11).
#[test]
fn a_concave_chain_rolls_the_ball_on_the_other_side_and_reverses_sense() {
    let r = 0.15;
    let (n_a, n_b) = (Vec3::new(-1.0, 0.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    let convex = plane_plane_blend(
        Point3::new(0.0, 0.0, 0.0),
        geom_core::UnitVec3::exact_z(),
        n_a,
        n_b,
        geom_core::Size::fixture(r),
        Convexity::Convex,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .minted(geom_core::Tol::witness());
    let concave = plane_plane_blend(
        Point3::new(0.0, 0.0, 0.0),
        geom_core::UnitVec3::exact_z(),
        n_a,
        n_b,
        geom_core::Size::fixture(r),
        Convexity::Concave,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .minted(geom_core::Tol::witness());
    let (
        Surface::Cylinder {
            frame: cylinder_frame_2,
            ..
        },
        Surface::Cylinder {
            frame: cylinder_frame,
            ..
        },
    ) = (convex.surface, concave.surface)
    else {
        panic!("cylinders");
    };
    let oc = cylinder_frame_2.origin();
    let ok = cylinder_frame.origin();
    assert!((oc.x - r).abs() < 1e-15 && (ok.x + r).abs() < 1e-15);
    assert!(blend_sense(Convexity::Convex));
    assert!(!blend_sense(Convexity::Concave));
}

/// The corner ball of the box corner at the origin (solid `x,y,z > 0`)
/// sits at `(r, r, r)` with `|det(n₁,n₂,n₃)| = 1`.
#[test]
fn the_corner_ball_is_the_point_at_depth_r_inside_all_three_planes() {
    let r = 0.15;
    let ball = corner_ball(
        [Point3::new(0.0, 0.0, 0.0); 3],
        [
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
        ],
        geom_core::Size::fixture(r),
        Convexity::Convex,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .expect("the sphere's frame mints");
    assert!((ball.center - Point3::new(r, r, r)).norm() < 1e-15);
    assert!((ball.independence - 1.0).abs() < 1e-15);
    let center = ball.frame.origin();
    assert!((center - Point3::new(r, r, r)).norm() < 1e-15);
    assert!((ball.radius.get() - r).abs() < 1e-15);
}

/// **The structural fact the octant patch rests on**: the corner
/// ball's centre lies ON the axis of every incident blend cylinder
/// (each axis is the locus at distance `r` from two of the three
/// planes; the centre is at distance `r` from all three), and both
/// have radius `r`. Two surfaces of revolution that share a point on
/// one's axis and have equal radii are TANGENT along a whole circle —
/// which is why the corner trimlines are circles and why the jet
/// certificate's circle arm is the one that certifies them.
#[test]
fn the_corner_ball_centre_lies_on_every_incident_cylinder_axis() {
    let r = 0.15;
    let normals = [
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
    ];
    let ball = corner_ball(
        [Point3::new(0.0, 0.0, 0.0); 3],
        normals,
        geom_core::Size::fixture(r),
        Convexity::Convex,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .expect("the sphere's frame mints");
    // The three edges at the corner, each between a pair of planes.
    for (i, j, tau) in [
        (0usize, 1usize, Vec3::new(0.0, 0.0, 1.0)),
        (1, 2, Vec3::new(1.0, 0.0, 0.0)),
        (2, 0, Vec3::new(0.0, 1.0, 0.0)),
    ] {
        let b = plane_plane_blend(
            Point3::new(0.0, 0.0, 0.0),
            geom::stated_direction(tau),
            normals[i],
            normals[j],
            geom_core::Size::fixture(r),
            Convexity::Convex,
            geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
        )
        .minted(geom_core::Tol::witness());
        let Surface::Cylinder {
            frame: carrier_frame,
            radius,
            ..
        } = b.surface
        else {
            panic!("a cylinder");
        };
        let (origin, axis) = (carrier_frame.origin(), carrier_frame.axis());
        let d = ball.center - origin;
        let off = (d - axis * d.dot(axis)).norm();
        assert!(off < 1e-14, "the ball centre is off the axis by {off}");
        assert!((radius.get() - r).abs() < 1e-15, "equal radii");
    }
}

/// The pip-rim torus: plane `z = 0` with material below, pip ball of
/// radius `R` centred `c` ABOVE the plane. Closed forms:
/// `h = c + r`, `s = √((R+r)² − h²)`, torus centre `(0,0,−r)`, plane
/// trimline the circle of radius `s` at `z = 0`, sphere trimline the
/// circle of radius `Rs/(R+r)` at `z = −r(R−c)/(R+r)`; and `s > a`
/// for the rim radius `a = √(R²−c²)` — the blend eats into the FLAT
/// face, which is what makes it a fillet.
#[test]
fn plane_sphere_blend_is_the_rim_torus_and_it_widens_the_flat_face() {
    let (big_r, c, r) = (0.5, 0.2, 0.06);
    let b = plane_sphere_blend(
        Point3::new(0.0, 0.0, 0.0),
        UnitVec3::exact_z(),
        Vec3::new(1.0, 0.0, 0.0),
        Point3::new(0.0, 0.0, c),
        big_r,
        geom_core::Size::fixture(r),
        // The pip's dimple: material OUTSIDE the ball.
        false,
        // A CONVEX chain: the ball rests on the material side of both.
        Convexity::Convex,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .minted(geom_core::Tol::witness());
    let h = c + r;
    let s = ((big_r + r).powi(2) - h * h).sqrt();
    let a = (big_r * big_r - c * c).sqrt();
    assert!(s > a, "s = {s} must exceed the rim radius a = {a}");
    assert!(
        (s * s - (a * a + 2.0 * r * (big_r - c))).abs() < 1e-12,
        "s² = a² + 2r(R − c)"
    );
    let Surface::Torus {
        frame: carrier_frame,
        ring: torus_ring,
        ..
    } = b.surface
    else {
        panic!("a plane–sphere blend is a torus");
    };
    let major_radius = torus_ring.major_radius();
    let minor_radius = torus_ring.minor_radius();
    let center = carrier_frame.origin();
    assert!((center - Point3::new(0.0, 0.0, -r)).norm() < 1e-14);
    assert!((major_radius - s).abs() < 1e-12);
    assert!((minor_radius - r).abs() < 1e-15);
    assert!((b.record.band.spine().curvature() - 1.0 / s).abs() < 1e-12);
    let Curve3::Circle(conic_k) = b.trim_a.0 else {
        panic!("a circular trimline on the plane");
    };
    let carrier_frame = conic_k.frame();
    let ca = carrier_frame.origin();
    let ra = conic_k.radius();
    assert!(ca.z.abs() < 1e-14 && (ra - s).abs() < 1e-12);
    assert!(
        (b.trim_a.1 - (s - a)).abs() < 1e-12,
        "the plane-side setback is s − a"
    );
    let Curve3::Circle(conic_k) = b.trim_b.0 else {
        panic!("a circular trimline on the sphere");
    };
    let carrier_frame = conic_k.frame();
    let cb = carrier_frame.origin();
    let rb = conic_k.radius();
    assert!((rb - big_r * s / (big_r + r)).abs() < 1e-12);
    assert!((cb.z + r * (big_r - c) / (big_r + r)).abs() < 1e-12);
}

/// **The pair's other configuration: a CONVEX sphere.** A solid of
/// revolution's latitude rim meets its flat face from the other side —
/// the material is INSIDE the sphere, so the rolling ball rides the
/// `R − r` offset sphere, not the `R + r` one, and the blend eats
/// INWARD on the flat face instead of widening a hole. Closed forms
/// for the unit dome (plane z = 0 with outward normal −z, sphere of
/// radius R at the origin, rim the equator): `h = r`,
/// `s = √((R − r)² − r²)`, torus centre `(0, 0, r)`, plane trimline the
/// circle of radius `s` at `z = 0`, sphere trimline
/// `R·s/(R − r)` — and `s < a = R`, the shrink.
#[test]
fn plane_sphere_blend_takes_the_inner_offset_against_a_convex_sphere() {
    let (big_r, r) = (1.0, 0.05);
    let b = plane_sphere_blend(
        Point3::new(0.0, 0.0, 0.0),
        -UnitVec3::exact_z(),
        Vec3::new(1.0, 0.0, 0.0),
        Point3::new(0.0, 0.0, 0.0),
        big_r,
        geom_core::Size::fixture(r),
        true,
        // A CONVEX chain: the ball rests on the material side of both.
        Convexity::Convex,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .minted(geom_core::Tol::witness());
    let h = r;
    let s = ((big_r - r).powi(2) - h * h).sqrt();
    assert!(s < big_r, "s = {s} must fall inside the rim radius {big_r}");
    let Surface::Torus {
        frame: carrier_frame,
        ring: torus_ring,
        ..
    } = b.surface
    else {
        panic!("a plane–sphere blend is a torus");
    };
    let major_radius = torus_ring.major_radius();
    let minor_radius = torus_ring.minor_radius();
    let center = carrier_frame.origin();
    assert!(
        (center - Point3::new(0.0, 0.0, r)).norm() < 1e-14,
        "the ball rests ABOVE the plane"
    );
    assert!((major_radius - s).abs() < 1e-12);
    assert!((minor_radius - r).abs() < 1e-15);
    assert!(
        major_radius > minor_radius,
        "the spine is a ring torus, which is what #889's net also checks at rest"
    );
    let Curve3::Circle(conic_k) = b.trim_a.0 else {
        panic!("a circular trimline on the plane");
    };
    let carrier_frame = conic_k.frame();
    let ca = carrier_frame.origin();
    let ra = conic_k.radius();
    assert!(ca.z.abs() < 1e-14 && (ra - s).abs() < 1e-12);
    assert!(
        (b.trim_a.1 - (big_r - s)).abs() < 1e-12,
        "the plane-side setback is a − s: the flat face SHRINKS"
    );
    let Curve3::Circle(conic_k) = b.trim_b.0 else {
        panic!("a circular trimline on the sphere");
    };
    let frame = conic_k.frame();
    let cb = frame.origin();
    let rb = conic_k.radius();
    assert!((rb - big_r * s / (big_r - r)).abs() < 1e-12);
    assert!(
        (cb.z - r * big_r / (big_r - r)).abs() < 1e-12,
        "the contact circle sits ABOVE the plane, on the sphere"
    );
}

/// **Near the pole, the spine and rim radii hold to a few ulps.** The
/// pip configuration with the ball centre `2⁻³⁰` below the sphere's
/// top: `s² = (R+r)² − (c+r)²` and `a² = R² − c²` are each about
/// `2⁻²⁹`, so a difference of squares formed at the inputs' unit
/// scale loses about 2²⁹ ulps of either. Every input, `h` and the
/// offset are exact dyadics, so `(offset − h)(offset + h)` and
/// `(R − c)(R + c)` are exact factors and the reference radii are one
/// rounding each.
#[test]
fn plane_sphere_blend_radii_hold_near_the_pole() {
    let (big_r, r) = (1.0_f64, 2.0_f64.powi(-10));
    let gap = 2.0_f64.powi(-30);
    let c = big_r - gap;
    // The spine the tube swallows: the record's numbers, read before
    // predicate 3 refuses it.
    let b = plane_sphere_blend(
        Point3::new(0.0, 0.0, 0.0),
        UnitVec3::exact_z(),
        Vec3::new(1.0, 0.0, 0.0),
        Point3::new(0.0, 0.0, c),
        big_r,
        geom_core::Size::fixture(r),
        false,
        Convexity::Convex,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .expect("the arm records");
    let s = (gap * (2.0 * big_r + 2.0 * r - gap)).sqrt();
    let a = (gap * (2.0 * big_r - gap)).sqrt();
    let sweep::blend::arms::BandRecord::Torus { spine, .. } = b.band else {
        panic!("a plane–sphere blend is a torus");
    };
    let major_radius = spine;
    let ulp = f64::EPSILON * s;
    assert!(
        (major_radius - s).abs() <= 4.0 * ulp,
        "spine radius {major_radius:.17e} against {s:.17e}"
    );
    assert!(
        (b.trim_a.setback - (s - a)).abs() <= 4.0 * ulp,
        "plane setback {:.17e} against s − a = {:.17e}",
        b.trim_a.setback,
        s - a
    );
}

/// The rim blend's two trimlines are genuine TANGENCY loci with a
/// second-order separation bounded away from zero: on the plane
/// `|κ_rel| = 1/r` (the tube against a flat face), on the sphere
/// `|κ_rel| = 1/R + 1/r` (the two curve away from each other, so the
/// curvatures ADD). Both are the `TangentIntersection` regime, and
/// both are exactly what the jet certificate needs.
#[test]
fn the_rim_trimlines_are_tangency_loci_with_definite_second_order_separation() {
    let (big_r, c, r) = (0.5, 0.2, 0.06);
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, c),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(big_r, geom_core::Tol::witness()),
    };
    let b = plane_sphere_blend(
        Point3::new(0.0, 0.0, 0.0),
        UnitVec3::exact_z(),
        Vec3::new(1.0, 0.0, 0.0),
        Point3::new(0.0, 0.0, c),
        big_r,
        geom_core::Size::fixture(r),
        // The pip's dimple: material OUTSIDE the ball.
        false,
        // A CONVEX chain: the ball rests on the material side of both.
        Convexity::Convex,
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
    )
    .minted(geom_core::Tol::witness());
    for (support, trim, want) in [
        (&plane, &b.trim_a.0, 1.0 / r),
        (&sphere, &b.trim_b.0, 1.0 / big_r + 1.0 / r),
    ] {
        for i in 0..9 {
            let t = 2.0 * PI * f64::from(i) / 8.0;
            let pt = trim.eval(t);
            assert!(
                implicit_residual(support, pt).abs() < 1e-12,
                "the trimline lies on its support"
            );
            assert!(
                implicit_residual(&b.surface, pt).abs() < 1e-12,
                "the trimline lies on the blend"
            );
            let jet = tangent_jet(&b.surface, support, pt, trim.deriv(t));
            assert!(
                jet.sin_theta.abs() < 1e-9,
                "tangency: sin θ = {}",
                jet.sin_theta
            );
            assert!(
                (jet.kappa_rel.abs() - want).abs() < 1e-6,
                "κ_rel magnitude {} vs {want}",
                jet.kappa_rel.abs()
            );
        }
    }
}

/// **A band cylinder's radius is minted where the band is**: the
/// post-battery mint decides the ball's radius positive on the run's
/// band and states the cylinder at it, and a radius in the band is
/// `Unminted::Ball`, the mint's own escalation. No request the doors
/// admit reaches that refusal: predicate 1 escalates a radius in the
/// band first.
///
/// Mutant: `ArmRecord::mint` stating the cylinder on any verdict of the
/// band (the witness's `Positive` arm widened) mints the in-band band.
#[test]
fn a_band_cylinders_radius_is_minted_on_the_runs_band() {
    use sweep::blend::arms::Unminted;
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let record = |r: f64| {
        plane_plane_blend(
            Point3::new(0.0, 0.0, 0.4),
            geom_core::UnitVec3::exact_z(),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            geom_core::Size::fixture(r),
            Convexity::Convex,
            band,
        )
        .expect("the ball is a size")
    };
    let minted = record(0.05)
        .mint(None, band)
        .expect("a band past the tolerance");
    let Surface::Cylinder { radius, .. } = minted.surface else {
        panic!("a plane–plane blend is a cylinder");
    };
    assert_eq!(radius.get().to_bits(), 0.05_f64.to_bits());

    let in_band = 0.5 * (band.zero() + band.escalate());
    match record(in_band).mint(None, band) {
        Err(Unminted::Ball(source)) => {
            assert_eq!(source.predicate, Some("surface_radius_positive"));
            assert_eq!(source.band, band);
        }
        other => panic!("a radius in the band is not minted: {other:?}"),
    }
}

/// **A torus is minted only on its own link's token.** Two pip-rim records
/// at two radii have two spines. Predicate 3's token for the first mints
/// the first's torus, its ring exactly the record's spine over its tube.
/// The same kind of token, decided for the second record, is refused for
/// the first, as is no token at all, and a token handed to a cylinder.
///
/// Mutant: `ArmRecord::mint` taking any token, or none, for a torus mints
/// the crossed spend and reds the refusals.
#[test]
fn a_torus_mints_only_on_its_own_links_token() {
    use sweep::blend::arms::{BandRecord, Unminted};
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let pip = |r: f64| {
        plane_sphere_blend(
            Point3::new(0.0, 0.0, 0.0),
            UnitVec3::exact_z(),
            Vec3::new(1.0, 0.0, 0.0),
            Point3::new(0.3, -0.2, -0.05),
            0.09,
            geom_core::Size::fixture(r),
            false,
            Convexity::Convex,
            band,
        )
        .expect("the ball is a size")
    };
    let token = |rec: &sweep::blend::arms::ArmRecord<f64>| {
        sweep::blend::battery::spine_regularity(
            rec.band.spine(),
            rec.band.ball().expect("a ball"),
            (sweep::blend::Meet::Edge(topo::EdgeKey::default()), band),
        )
        .expect("predicate 3 passes")
        .expect("a circular spine hands back its token")
    };
    let (a, b) = (pip(0.02), pip(0.025));
    let BandRecord::Torus { spine, tube, .. } = a.band else {
        panic!("a pip rim's band is a torus");
    };
    let minted = a
        .mint(Some(token(&a)), band)
        .expect("its own token mints it");
    let Surface::Torus {
        ring: torus_ring, ..
    } = minted.surface
    else {
        panic!("a torus");
    };
    let major_radius = torus_ring.major_radius();
    let minor_radius = torus_ring.minor_radius();
    assert_eq!(
        major_radius.to_bits(),
        spine.to_bits(),
        "the ring's R is the record's spine"
    );
    assert_eq!(
        minor_radius.to_bits(),
        tube.get().to_bits(),
        "the ring's r is the tube"
    );
    assert!(
        matches!(a.mint(Some(token(&b)), band), Err(Unminted::Unregulated)),
        "another link's token mints no torus"
    );
    assert!(
        matches!(a.mint(None, band), Err(Unminted::Unregulated)),
        "no token mints no torus"
    );
    assert!(
        matches!(
            a.mint(Some(token(&a)), geom_core::Band::least()),
            Err(Unminted::Unregulated)
        ),
        "a token decided on another band mints no torus"
    );
    let cylinder = plane_plane_blend(
        Point3::new(0.0, 0.0, 0.0),
        geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        geom_core::Size::fixture(0.1),
        Convexity::Convex,
        band,
    )
    .expect("the ball is a size");
    assert!(
        matches!(
            cylinder.mint(Some(token(&a)), band),
            Err(Unminted::Unregulated)
        ),
        "a straight band takes no token"
    );
}
