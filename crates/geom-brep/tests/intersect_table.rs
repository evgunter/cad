//! THE C5 dispatch table (M5 PR 5): routing inventory pins, the rung-2
//! closed forms' residuals (zero-by-construction, both lanes), and the
//! per-predicate trilean trios (definite / exactly-degenerate /
//! in-band-escalation — the F6/K pattern).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf::{self, at_apex};
use crate::shared::tol::{band, eps};
use geom::Curve3;
use geom::{Surface, SurfaceKind};
use geom_brep::Reach;
use geom_brep::implicit_residual;
use geom_brep::intersect::{
    EqualCylinderSection, OpenConic, PlaneConeSection, PlaneCylinderSection, Rung, SectionError,
    cylinder_cylinder_section, plane_cone_section, plane_cylinder_section, route,
};
use geom_brep::recourse::Refused;
use geom_brep::{ClassCarrier, PairSection, SectionRead};
use geom_brep::{TorusConvention, TorusStanding};
use geom_core::test_support::fixture_lever;
use geom_core::{Point3, Real, Vec3};

/// A metre's lever about a cylinder's stored origin (the world origin
/// for any other kind): the reach these rows read a pose at, the unit
/// extent they read it at before the classifiers took a [`Reach`].
fn metre_on<T: Real>(s: &Surface<T>) -> Reach<T> {
    let at = match *s {
        Surface::Cylinder { frame, .. } => frame.origin(),
        _ => Point3::new(T::zero(), T::zero(), T::zero()),
    };
    {
        let lever = T::one();
        Reach::fixture(at, lever)
    }
}

/// The general rung EXISTS (M5 PR 7). So an arm that still refuses owes
/// what it is MISSING — a trace shape, a certificate, a conversion —
/// and may not spend the refusal on "unimplemented" or on a schedule
/// naming SSI, which arrived.
///
/// The rule was written in a comment in this file and asserted only in
/// its positive half, so five notes broke it while this test iterated
/// over them. This is the negative half, and it is deliberately NOT
/// scoped to `Rung::General`: the wording it bans appeared on
/// **conic-rung** notes describing what routes onward, which a rung-3
/// guard would never have visited.
fn refusal_is_grounded(text: &str, what: &str) {
    for banned in ["unimplemented until", "until SSI", "not ready until"] {
        assert!(
            !text.contains(banned),
            "{what}: a refusal must name what is MISSING, not {banned:?} — \
             the general rung has existed since M5 PR 7: {text}"
        );
    }
}

// ---------------------------------------------------------------------
// The table: full arm inventory, pinned
// ---------------------------------------------------------------------

/// Every unordered pair's routing decision, pinned row by row — the
/// table is data, and this is its committed inventory. (Adding a
/// `SurfaceKind` breaks `route`'s build before it breaks this pin —
/// the compile-break discipline is a doc-note per spec §6, not a
/// committed test.)
#[test]
fn route_inventory() {
    use SurfaceKind::{Cone, Cylinder, Nurbs, Plane, Sphere, Torus};
    let rows: &[(SurfaceKind, SurfaceKind, Rung, bool)] = &[
        (Plane, Plane, Rung::Closed, true),
        (Plane, Cylinder, Rung::Conic, true),
        (Plane, Cone, Rung::Conic, true),
        // M5 S13 retired this arm: the closed-form Circle
        // (plane_sphere_section — the die-pips join lane's row).
        (Plane, Sphere, Rung::Closed, true),
        // The axis-aligned poses are the meridian and concentric
        // closed-form Circles and the spiric's ovals
        // (plane_torus_section); every other pose is the section
        // value's march (PlaneTorusPose).
        (Plane, Torus, Rung::Conic, true),
        // M5 PR 7b retired this arm: the ℝ⁴ parametric-pair march of
        // PR 7 plus the tensor-composite sup bound for limb 2.
        (Plane, Nurbs, Rung::General, true),
        // Every pose on the section value; its closed forms are the
        // parallel rulings and the bisector ellipses.
        (Cylinder, Cylinder, Rung::General, true),
        // VERBS-C5ARMS retired this arm's coaxial half: two
        // closed-form Circles, one per nappe (cone_cylinder_section);
        // tilted and parallel-but-offset cylinders still route to the
        // general rung, named at the arm's refusal.
        (Cylinder, Cone, Rung::Closed, true),
        // M5 PR 7 retired this arm: the ℝ³ implicit-pair march, all
        // three C2 limbs, in-op exhaustiveness.
        (Cylinder, Sphere, Rung::General, true),
        // The ℝ³ implicit-pair march past the pose's critical gap
        // (`ssi::cylinder_torus_ssi`).
        (Cylinder, Torus, Rung::General, true),
        (Cylinder, Nurbs, Rung::General, false),
        // The ℝ³ implicit-pair march from the ruling sweep's witnesses
        // (`ssi::cone_ruled_ssi`); a node's arcs are classified only.
        (Cone, Cone, Rung::General, true),
        (Cone, Sphere, Rung::General, true),
        // The ℝ³ implicit-pair march past the pose's apex and gap
        // (`ssi::cone_torus_ssi`); the coaxial pose stays closed form.
        (Cone, Torus, Rung::General, true),
        (Cone, Nurbs, Rung::General, false),
        // VERBS-SPHSPH retired this arm: the closed-form radical-plane
        // Circle (sphere_sphere_section — the same algebra profile's
        // arc/arc carrier gate runs in 2-D).
        (Sphere, Sphere, Rung::Closed, true),
        // The ℝ³ implicit-pair march, the torus read through its
        // quartic (`ssi::sphere_torus_ssi`).
        (Sphere, Torus, Rung::General, true),
        (Sphere, Nurbs, Rung::General, false),
        // The same, both tori read through their quartics
        // (`ssi::torus_torus_ssi`).
        (Torus, Torus, Rung::General, true),
        (Torus, Nurbs, Rung::General, false),
        (Nurbs, Nurbs, Rung::General, true),
    ];
    assert_eq!(rows.len(), 21, "6 kinds ⇒ 21 unordered pairs");
    for &(a, b, rung, implemented) in rows {
        for (x, y) in [(a, b), (b, a)] {
            let r = route(x, y);
            assert_eq!(r.rung, rung, "{}×{}", x.name(), y.name());
            assert_eq!(r.implemented, implemented, "{}×{}", x.name(), y.name());
            // Every unimplemented arm's refusal names its routing.
            if !implemented {
                let msg = r.refusal(x, y);
                assert!(msg.contains("routes to"), "{msg}");
            }
            // The rule above, enforced for EVERY row rather than only
            // the rung-3 ones — see `refusal_is_grounded`.
            refusal_is_grounded(r.note, &format!("{}x{} note", x.name(), y.name()));
            // Every rung-3 arm names its TRACE SHAPE — a compile-time
            // decision per C5.
            if rung == Rung::General {
                assert!(
                    r.note.contains("IMPLICIT") || r.note.contains("PARAMETRIC"),
                    "{}×{}: {}",
                    x.name(),
                    y.name(),
                    r.note
                );
            }
        }
    }
    // Symmetry: the table is order-independent pair by pair.
    for &(a, b, ..) in rows {
        assert_eq!(route(a, b), route(b, a));
    }
}

// ---------------------------------------------------------------------
// plane × cylinder (§3.1)
// ---------------------------------------------------------------------

fn cyl_z(r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// A plane whose normal makes angle `phi` with the cylinder axis (z),
/// through `q`.
fn tilted_plane(phi: f64, q: Point3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            q,
            Vec3::new(phi.sin(), 0.0, phi.cos()),
            Vec3::new(phi.cos(), 0.0, -phi.sin()),
        ),
    }
}

#[test]
fn plane_cylinder_tilted_is_the_exact_ellipse() {
    let cyl = cyl_z(2.0);
    let phi = 0.5f64;
    let plane = tilted_plane(phi, Point3::new(0.0, 0.0, 7.0));
    let s = plane_cylinder_section(&plane, &cyl, &metre_on(&cyl), band()).unwrap();
    let PlaneCylinderSection::TiltedEllipse(e) = s else {
        panic!("expected the tilted ellipse, got {s:?}");
    };
    // Axes: a = r/cos φ, b = r.
    let Curve3::Ellipse(conic_k) = e else {
        panic!("carrier is an ellipse");
    };
    let carrier_frame = conic_k.frame();
    let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
    let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
    assert!((semi_u - 2.0 / phi.cos()).abs() < 1e-12);
    assert_eq!(semi_v, 2.0);
    // The carrier's plane is the cutting plane; the center is on the
    // cylinder axis and on the plane.
    assert!((center.x - 1.0).abs() < 1e-12 && (center.y - 2.0).abs() < 1e-12);
    assert!(implicit_residual(&plane, center).abs() < 1e-12);
    assert!(axis.dot(Vec3::new(phi.sin(), 0.0, phi.cos())) > 0.99);
    // Zero-residual-by-construction (D4 ¶2 identically zero in ℝ):
    // every sampled point satisfies BOTH implicit forms to rounding.
    for i in 0..=32 {
        let t = f64::from(i) / 32.0 * core::f64::consts::TAU;
        let p = e.eval(t);
        assert!(
            implicit_residual(&plane, p).abs() < 1e-13,
            "plane residual at {t}"
        );
        assert!(
            implicit_residual(&cyl, p).abs() < 1e-13,
            "cylinder residual at {t}"
        );
    }
}

#[test]
fn plane_cylinder_rim_stays_rung_1_circle() {
    let cyl = cyl_z(2.0);
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 7.0), Vec3::unit_z(), Vec3::unit_x()),
    };
    let s = plane_cylinder_section(&plane, &cyl, &metre_on(&cyl), band()).unwrap();
    let PlaneCylinderSection::Rim(c) = s else {
        panic!("expected the rim circle, got {s:?}");
    };
    let Curve3::Circle(conic_k) = c else {
        panic!("carrier is a circle");
    };
    let carrier_frame = conic_k.frame();
    let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
    let radius = conic_k.radius();
    assert_eq!(radius, 2.0);
    assert_eq!(axis.z, 1.0);
    assert_eq!((center.x, center.y, center.z), (1.0, 2.0, 7.0));
}

#[test]
fn plane_cylinder_parallel_trio() {
    let cyl = cyl_z(2.0);
    // Axis in-plane (normal ⊥ z), gap = 1 < r: two rulings.
    let mk_plane = |gap: f64| Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0 + gap, 0.0, 0.0),
            Vec3::unit_x(),
            Vec3::unit_y(),
        ),
    };
    let s = plane_cylinder_section(&mk_plane(1.0), &cyl, &metre_on(&cyl), band()).unwrap();
    let PlaneCylinderSection::ParallelLines { l1, l2 } = s else {
        panic!("expected two rulings, got {s:?}");
    };
    for l in [&l1, &l2] {
        let Curve3::Line(geom::Line { origin, dir }) = l else {
            panic!("ruling is a line");
        };
        assert_eq!(dir.get().z, 1.0);
        assert!(implicit_residual(&mk_plane(1.0), *origin).abs() < 1e-12);
        assert!(implicit_residual(&cyl, *origin).abs() < 1e-12);
    }
    // Gap exactly r: the tangency ruling (classification data).
    let s = plane_cylinder_section(&mk_plane(2.0), &cyl, &metre_on(&cyl), band()).unwrap();
    assert!(matches!(s, PlaneCylinderSection::TangentLine(_)), "{s:?}");
    // Gap definitely > r: empty.
    let s = plane_cylinder_section(&mk_plane(3.0), &cyl, &metre_on(&cyl), band()).unwrap();
    assert!(matches!(s, PlaneCylinderSection::Empty), "{s:?}");
    // Gap in the band (r + 3ε): escalated typed — F6, with the shared
    // recourse riding the Indeterminate Display exactly once.
    let err = plane_cylinder_section(&mk_plane(2.0 + 3.0 * eps()), &cyl, &metre_on(&cyl), band())
        .unwrap_err();
    let SectionError::Escalated(_) = err else {
        panic!("expected escalation, got {err:?}");
    };
    let msg = err.render(geom_brep::recourse::Reading::Build);
    assert_eq!(msg.matches(geom_core::COINCIDENCE_RECOURSE).count(), 1);
    assert!(msg.contains("ill-conditioned at this tolerance"), "{msg}");
}

#[test]
fn plane_cylinder_axis_angle_trios() {
    let cyl = cyl_z(2.0);
    // pc_axis_plane_parallel in-band: axis·normal = 3ε (at extent 1).
    let t = 3.0 * eps();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(10.0, 0.0, 0.0),
            Vec3::new((1.0 - t * t).sqrt(), 0.0, t),
            Vec3::unit_y(),
        ),
    };
    let err = plane_cylinder_section(&plane, &cyl, &metre_on(&cyl), band()).unwrap_err();
    assert!(matches!(err, SectionError::Escalated(_)), "{err:?}");

    // pc_rim_alignment in band (‖axis×normal‖·r = 3ε, tilt sine 1.5ε
    // at r = 2) is a lane choice: the exact tilted ellipse, on both
    // carriers.
    let s = 1.5 * eps();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 7.0),
            Vec3::new(s, 0.0, (1.0 - s * s).sqrt()),
            Vec3::unit_y(),
        ),
    };
    let got = plane_cylinder_section(&plane, &cyl, &metre_on(&cyl), band());
    let Ok(PlaneCylinderSection::TiltedEllipse(e)) = &got else {
        panic!("in band takes the tilted ellipse, got {got:?}");
    };
    for k in 0..8 {
        let p = e.eval(f64::from(k) * core::f64::consts::FRAC_PI_4);
        for (what, surface) in [("plane", &plane), ("cylinder", &cyl)] {
            let res = implicit_residual(surface, p);
            assert!(res.abs() < 1e-13, "in band, on the {what}: {res:e}");
        }
    }

    // A small-but-definite tilt whose semi-axes differ by
    // a − b = r(1/cos φ − 1) ≈ 6e-9, at or under the band at every ε
    // row: the rim row is the one decision of the kind, so it is the
    // exact ellipse. sin φ = 5.5e-5 ⇒ margin ‖a×n‖·r = 1.1e-4.
    let s = 5.5e-5;
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 7.0),
            Vec3::new(s, 0.0, (1.0 - s * s).sqrt()),
            Vec3::unit_y(),
        ),
    };
    let got = plane_cylinder_section(&plane, &cyl, &metre_on(&cyl), band()).unwrap();
    let PlaneCylinderSection::TiltedEllipse(Curve3::Ellipse(conic_k)) = got else {
        panic!("the tilted ellipse, got {got:?}");
    };
    let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
    let want = 2.0 / (1.0 - s * s).sqrt() - 2.0;
    assert!(
        (semi_u - semi_v - want).abs() < 1e-15,
        "a − b = {:e}, want {want:e}",
        semi_u - semi_v
    );
}

#[test]
fn wrong_lane_is_typed() {
    let cyl = cyl_z(1.0);
    let err = plane_cylinder_section(&cyl, &cyl, &metre_on(&cyl), band()).unwrap_err();
    assert!(matches!(err, SectionError::WrongLane { .. }));
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let plane = tilted_plane(0.3, Point3::origin());
    let err = plane_cylinder_section(&plane, &sphere, &metre_on(&sphere), band()).unwrap_err();
    assert!(matches!(err, SectionError::WrongLane { .. }));
}

// ---------------------------------------------------------------------
// cylinder × cylinder, equal radii (§3.2)
// ---------------------------------------------------------------------

/// Two equal-radius cylinders with axes crossing at the origin in the
/// xz-plane, each tilted `gamma` off z.
fn crossing_pair(r: f64, gamma: f64) -> (Surface<f64>, Surface<f64>) {
    let a1 = Vec3::new(gamma.sin(), 0.0, gamma.cos());
    let a2 = Vec3::new(-gamma.sin(), 0.0, gamma.cos());
    let mk = |axis: Vec3<f64>| Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), axis, Vec3::unit_y()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    (mk(a1), mk(a2))
}

#[test]
fn equal_cylinders_split_into_two_ellipses() {
    let (c1, c2) = crossing_pair(1.5, 0.6);
    let s = cylinder_cylinder_section(&c1, &c2, &metre_on(&c1).ball(), band()).unwrap();
    let EqualCylinderSection::TwoEllipses { e1, e2, .. } = s else {
        panic!("expected two ellipses, got {s:?}");
    };
    // The two-ellipse split verified against parametric substitution
    // residuals (spec §6): every sampled point of BOTH ellipses lies on
    // BOTH cylinders — exact in ℝ, rounding-scale at f64.
    for (name, e) in [("e1", &e1), ("e2", &e2)] {
        for i in 0..=32 {
            let t = f64::from(i) / 32.0 * core::f64::consts::TAU;
            let p = e.eval(t);
            assert!(
                implicit_residual(&c1, p).abs() < 1e-13,
                "{name}: cylinder-1 residual at {t}: {}",
                implicit_residual(&c1, p)
            );
            assert!(
                implicit_residual(&c2, p).abs() < 1e-13,
                "{name}: cylinder-2 residual at {t}: {}",
                implicit_residual(&c2, p)
            );
        }
    }
    // Both are genuine ellipses centered at the axes' intersection.
    for e in [&e1, &e2] {
        let Curve3::Ellipse(conic_k) = e else {
            panic!("carrier is an ellipse");
        };
        let carrier_frame = conic_k.frame();
        let center = carrier_frame.origin();
        let (_, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
        assert!(center.x.abs() < 1e-12 && center.y.abs() < 1e-12 && center.z.abs() < 1e-12);
        assert_eq!(semi_v, 1.5);
    }
}

/// **Radius equality is decided by its margin** (D10): bitwise-equal
/// radii are the equal-radius pose, so the crossing pair splits into
/// its two ellipses, and the route note says so.
#[test]
fn bitwise_equal_radii_are_the_equal_radius_pose() {
    let (c1, c2) = crossing_pair(1.5, 0.6);
    let got = cylinder_cylinder_section(&c1, &c2, &metre_on(&c1).ball(), band());
    assert!(
        matches!(got, Ok(EqualCylinderSection::TwoEllipses { .. })),
        "{got:?}"
    );
    let note = route(SurfaceKind::Cylinder, SurfaceKind::Cylinder).note;
    assert!(note.contains("decided Zero by their margin"), "{note}");
    refusal_is_grounded(note, "cylinder x cylinder, the route note");
}

#[test]
fn radius_equality_is_decided_by_its_margin() {
    // Definitely unequal radii on meeting axes: two loops, no conic
    // section, the general rung's.
    let (c1, _) = crossing_pair(1.5, 0.6);
    let c2 = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(-0.6f64.sin(), 0.0, 0.6f64.cos()),
            Vec3::unit_y(),
        ),
        radius: geom::Radius::fixture(1.75, geom_core::Tol::witness()),
    };
    let err = cylinder_cylinder_section(&c1, &c2, &metre_on(&c1).ball(), band()).unwrap_err();
    assert!(
        matches!(err, SectionError::RoutesToGeneralRung { .. }),
        "{err:?}"
    );
    // In-band radius difference: escalated (the pair is
    // ill-conditioned at this ε, F6).
    let c2 = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(-0.6f64.sin(), 0.0, 0.6f64.cos()),
            Vec3::unit_y(),
        ),
        radius: geom::Radius::fixture(1.5 + 3.0 * eps(), geom_core::Tol::witness()),
    };
    let err = cylinder_cylinder_section(&c1, &c2, &metre_on(&c1).ball(), band()).unwrap_err();
    assert!(matches!(err, SectionError::Escalated(_)), "{err:?}");
}

#[test]
fn skew_axes_route_to_rung_3() {
    let (c1, mut c2) = crossing_pair(1.5, 0.6);
    if let Surface::Cylinder { frame, .. } = &mut c2 {
        *frame = frame.with_origin(Point3::new(0.0, 0.5, 0.0)); // definitely off-plane
    }
    let err = cylinder_cylinder_section(&c1, &c2, &metre_on(&c1).ball(), band()).unwrap_err();
    let SectionError::RoutesToGeneralRung { why, .. } = err else {
        panic!("expected the rung-3 routing refusal, got {err:?}");
    };
    refusal_is_grounded(why, "cylinder x cylinder, skew axes");
    assert!(why.contains("have no conic section"), "{why}");

    // In-band axis offset: escalated.
    if let Surface::Cylinder { frame, .. } = &mut c2 {
        *frame = frame.with_origin(Point3::new(0.0, 3.0 * eps(), 0.0));
    }
    let err = cylinder_cylinder_section(&c1, &c2, &metre_on(&c1).ball(), band()).unwrap_err();
    assert!(matches!(err, SectionError::Escalated(_)), "{err:?}");
}

#[test]
fn parallel_equal_cylinders_trio() {
    let mk = |offset: f64| Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(offset, 0.0, 0.0),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let c1 = mk(0.0);
    // Overlapping (gap 1 < 2r = 2): two rulings, on both surfaces.
    let s = cylinder_cylinder_section(&c1, &mk(1.0), &metre_on(&c1).ball(), band()).unwrap();
    let EqualCylinderSection::ParallelLines { l1, l2 } = s else {
        panic!("expected two rulings, got {s:?}");
    };
    for l in [&l1, &l2] {
        let Curve3::Line(geom::Line { origin, .. }) = l else {
            panic!("ruling is a line");
        };
        assert!(implicit_residual(&c1, *origin).abs() < 1e-12);
        assert!(implicit_residual(&mk(1.0), *origin).abs() < 1e-12);
    }
    // Exactly tangent (gap = 2r): the tangency ruling.
    let s = cylinder_cylinder_section(&c1, &mk(2.0), &metre_on(&c1).ball(), band()).unwrap();
    assert!(matches!(s, EqualCylinderSection::TangentLine(_)), "{s:?}");
    // Definitely apart: empty.
    let s = cylinder_cylinder_section(&c1, &mk(3.0), &metre_on(&c1).ball(), band()).unwrap();
    assert!(matches!(s, EqualCylinderSection::Empty), "{s:?}");
    // In-band gap: escalated (F6).
    let err = cylinder_cylinder_section(&c1, &mk(2.0 + 3.0 * eps()), &metre_on(&c1).ball(), band())
        .unwrap_err();
    assert!(matches!(err, SectionError::Escalated(_)), "{err:?}");
    // Coaxial equal-radius: the coincident-surface refusal, carrying
    // the shared recourse exactly once.
    let err = cylinder_cylinder_section(&c1, &mk(0.0), &metre_on(&c1).ball(), band()).unwrap_err();
    assert!(matches!(err, SectionError::CoincidentSurfaces), "{err:?}");
    let msg = err.render(geom_brep::recourse::Reading::Build);
    assert_eq!(
        msg.matches(geom_core::COINCIDENCE_RECOURSE).count(),
        1,
        "{msg}"
    );
    assert_eq!(msg.matches("Recourse:").count(), 1, "{msg}");
}

// ---------------------------------------------------------------------
// plane × cone, exact-degenerates only (§3.3, R1)
// ---------------------------------------------------------------------

fn cone_z(half_angle: f64) -> Surface<f64> {
    Surface::Cone {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
        half_angle,
    }
}

#[test]
fn plane_cone_apex_trio() {
    let cone = cone_z(core::f64::consts::FRAC_PI_6); // α = 30°
    // A plane through the apex, steep enough to dip inside the cone
    // (angle from axis < α): two generator lines. Normal ⊥ z would be
    // a plane CONTAINING the axis — definitely two lines.
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_x(), Vec3::unit_y()),
    };
    let s = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band()).unwrap();
    let PlaneConeSection::ApexLinePair { l1, l2 } = s else {
        panic!("expected the apex line pair, got {s:?}");
    };
    for l in [&l1, &l2] {
        let Curve3::Line(geom::Line { origin, dir }) = l else {
            panic!("generator is a line");
        };
        assert_eq!((origin.x, origin.y, origin.z), (0.0, 0.0, 1.0));
        // On the plane and on the cone: dir ⊥ normal, dir at angle α
        // to the axis.
        assert!(dir.get().x.abs() < 1e-12, "in-plane");
        assert!(
            (dir.get().dot(Vec3::unit_z()) - core::f64::consts::FRAC_PI_6.cos()).abs() < 1e-12,
            "generator angle"
        );
    }
    // A plane through the apex tilted just at the cone: tangent along
    // one generator — exactly-degenerate. Plane normal at angle
    // (π/2 − α) from the axis touches the cone along one generator.
    let a = core::f64::consts::FRAC_PI_6;
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 1.0),
            Vec3::new(
                (core::f64::consts::FRAC_PI_2 - a).sin(),
                0.0,
                -(core::f64::consts::FRAC_PI_2 - a).cos(),
            ),
            Vec3::unit_y(),
        ),
    };
    let s = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band()).unwrap();
    let PlaneConeSection::ApexTangentLine(l) = s else {
        panic!("expected the tangent generator, got {s:?}");
    };
    let Curve3::Line(geom::Line { dir, .. }) = l else {
        panic!("generator is a line");
    };
    // The tangent generator lies in the plane.
    assert!(
        dir.get()
            .dot(Vec3::new(
                (core::f64::consts::FRAC_PI_2 - a).sin(),
                0.0,
                -(core::f64::consts::FRAC_PI_2 - a).cos()
            ))
            .abs()
            < 1e-9,
        "tangent generator in-plane"
    );
    // A shallow plane through the apex (angle from axis > α): the apex
    // point alone.
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 1.0),
            Vec3::new(0.3f64.sin(), 0.0, 0.3f64.cos()),
            Vec3::unit_y(),
        ),
    };
    let s = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band()).unwrap();
    let PlaneConeSection::ApexPoint(p) = s else {
        panic!("expected the apex point, got {s:?}");
    };
    assert_eq!((p.x, p.y, p.z), (0.0, 0.0, 1.0));
    // In-band apex offset: escalated (F6).
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 1.0 + 3.0 * eps()),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
    };
    let err = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band()).unwrap_err();
    assert!(matches!(err, SectionError::Escalated(_)), "{err:?}");
}

#[test]
fn plane_cone_axis_normal_circle() {
    let cone = cone_z(core::f64::consts::FRAC_PI_6);
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 3.0), Vec3::unit_z(), Vec3::unit_x()),
    };
    let s = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band()).unwrap();
    let PlaneConeSection::AxisNormalCircle(c) = s else {
        panic!("expected the circle, got {s:?}");
    };
    let Curve3::Circle(conic_k) = c else {
        panic!("carrier is a circle");
    };
    let carrier_frame = conic_k.frame();
    let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
    let radius = conic_k.radius();
    // h = 2 above the apex ⇒ r = 2·tan 30°.
    assert!((radius - 2.0 * core::f64::consts::FRAC_PI_6.tan()).abs() < 1e-12);
    assert_eq!((center.x, center.y, center.z), (0.0, 0.0, 3.0));
    assert_eq!(axis.z, 1.0);
    // Residuals: on the cone and on the plane, everywhere.
    for i in 0..=16 {
        let t = f64::from(i) / 16.0 * core::f64::consts::TAU;
        let p = c.eval(t);
        assert!(implicit_residual(&plane, p).abs() < 1e-13);
        assert!(implicit_residual(&cone, p).abs() < 1e-13);
    }
}

/// The tilted plane×cone section is the exact ellipse, across the
/// elliptic range of tilts for `α = 30°` (an ellipse while the tilt
/// `φ < 60°`). The oracle is independent of the arm's Dandelin
/// formulas: each generator line `apex + t·g(u)` is intersected with
/// the plane directly, and every such point must satisfy the carrier's
/// own ellipse equation in its frame. The semi-axes are also checked
/// against the two in-plane generators' crossings (the major vertices)
/// and the circle limit.
#[test]
fn plane_cone_tilted_is_the_exact_ellipse() {
    let alpha = core::f64::consts::FRAC_PI_6;
    let cone = cone_z(alpha);
    let apex = Point3::new(0.0, 0.0, 1.0);
    let q = Point3::new(0.0, 0.0, 4.0);
    for phi in [0.02f64, 0.2, 0.5, 0.9, 1.0] {
        let plane = tilted_plane(phi, q);
        let s = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band()).unwrap();
        let PlaneConeSection::TiltedEllipse(e) = s else {
            panic!("phi {phi}: expected the ellipse, got {s:?}");
        };
        let Curve3::Ellipse(conic_k) = e else {
            panic!("phi {phi}: the carrier is an ellipse");
        };
        let (center, axis, u_ref) = (
            conic_k.frame().origin(),
            conic_k.frame().axis(),
            conic_k.frame().u_ref(),
        );
        let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
        let n = Vec3::new(phi.sin(), 0.0, phi.cos());
        let v_ref = axis.cross(u_ref);
        // Every generator's crossing lies on the carrier.
        for i in 0..24 {
            let u = f64::from(i) / 24.0 * core::f64::consts::TAU;
            let g = Vec3::new(u.cos() * alpha.sin(), u.sin() * alpha.sin(), alpha.cos());
            let t = (q - apex).dot(n) / g.dot(n);
            assert!(t > 0.0, "phi {phi}: the ellipse lies on the +axis nappe");
            let d = (apex + g * t) - center;
            let lhs = (d.dot(u_ref) / semi_u).powi(2) + (d.dot(v_ref) / semi_v).powi(2);
            assert!((lhs - 1.0).abs() < 1e-12, "phi {phi}, u {u}: {lhs}");
        }
        // The major vertices are the in-plane generators' crossings:
        // g± = (±sin α, 0, cos α) in the x–z plane holding axis and n.
        let hit = |sx: f64| {
            let g = Vec3::new(sx * alpha.sin(), 0.0, alpha.cos());
            apex + g * ((q - apex).dot(n) / g.dot(n))
        };
        assert!(
            ((hit(1.0) - hit(-1.0)).norm() - 2.0 * semi_u).abs() < 1e-12,
            "phi {phi}: major"
        );
        // Residuals against both surfaces, at the carrier's own samples.
        for i in 0..=16 {
            let p = e.eval(f64::from(i) / 16.0 * core::f64::consts::TAU);
            assert!(implicit_residual(&plane, p).abs() < 1e-12, "phi {phi}");
            assert!(implicit_residual(&cone, p).abs() < 1e-12, "phi {phi}");
        }
    }
    // The circle limit: both semi-axes approach the axis-normal
    // circle's |h|·tan α = 3·tan 30° as the tilt φ closes, at O(φ²),
    // down to tilts whose semi-axes differ by far less than ε: the
    // axis-normal row is the one decision of circle against ellipse.
    let rim = 3.0 * alpha.tan();
    for phi in [0.04f64, 0.02, 0.01, 1e-4, 1e-5] {
        let s =
            plane_cone_section(&tilted_plane(phi, q), &cone, &at_apex(&cone, 1.0), band()).unwrap();
        let PlaneConeSection::TiltedEllipse(Curve3::Ellipse(conic_k)) = s else {
            panic!("phi {phi}: expected the ellipse, got {s:?}");
        };
        let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
        for axis in [semi_u, semi_v] {
            let rel = (axis / rim - 1.0).abs();
            assert!(rel > 0.0 && rel < 2.0 * phi * phi, "phi {phi}: {rel:e}");
        }
    }
}

/// A plane parallel to a generator cuts a parabola and a steeper one a
/// hyperbola: both are served as the open conic they are (C1). A tilt
/// `3ε` past the parabola escalates on the conic-type trilean — never
/// snapped to either side.
#[test]
fn plane_cone_parabola_and_hyperbola_are_served_as_their_conic() {
    let alpha = core::f64::consts::FRAC_PI_6;
    let cone = cone_z(alpha);
    let q = Point3::new(0.0, 0.0, 4.0);
    let parabola = core::f64::consts::FRAC_PI_2 - alpha;
    for (phi, conic) in [(parabola, OpenConic::Parabola), (1.2, OpenConic::Hyperbola)] {
        let got = plane_cone_section(&tilted_plane(phi, q), &cone, &at_apex(&cone, 1.0), band());
        let Ok(PlaneConeSection::OpenConic(s)) = &got else {
            panic!("phi {phi}: expected the open conic, got {got:?}");
        };
        assert_eq!(s.conic(), conic, "phi {phi}");
    }
    let near = tilted_plane(parabola - 3.0 * eps(), q);
    let err = plane_cone_section(&near, &cone, &at_apex(&cone, 1.0), band()).unwrap_err();
    let SectionError::Escalated(diag) = err else {
        panic!("expected escalation, got {err:?}");
    };
    assert_eq!(diag.predicate, Some("pn_conic_type"));
}

/// **A plane's classification does not depend on where its origin
/// sits.** A plane along the cone's axis, 0.03 off the apex, cuts a
/// hyperbola wherever the point the plane stores as its origin lies on
/// it, and is served as that conic. Stored level with the apex, the
/// would-be circle's radius read off that point's axial height is zero,
/// and a zero lever decided the axis-normal sine Zero: a radius-0
/// "circle" at the apex, whose zero tangent poisoned the join's chord
/// orientation downstream (the thin brick past a full cone's apex).
#[test]
fn a_plane_along_the_axis_is_a_hyperbola_wherever_its_origin_sits() {
    let cone = cone_z(core::f64::consts::FRAC_PI_4);
    for origin in [
        Point3::new(-0.03, 0.0, 1.0),
        Point3::new(-0.03, 0.4, 1.0),
        Point3::new(-0.03, 0.0, 0.0),
        Point3::new(-0.03, -2.0, 3.5),
    ] {
        let plane = Surface::Plane {
            frame: geom::Frame::new(origin, -Vec3::unit_x(), Vec3::unit_y()),
        };
        let got = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band());
        assert!(
            matches!(&got, Ok(PlaneConeSection::OpenConic(s)) if s.conic() == OpenConic::Hyperbola),
            "origin {origin:?}: expected the hyperbola, got {got:?}"
        );
    }
}

/// **A needle cone's plane along the axis, just definitely off the
/// apex, is a hyperbola too.** At α = 0.05 and a gap of 1.01 escalations
/// the would-be circle's radius is so small that the tilt sine levered
/// at it alone lands in the zero band, and the plane came back as an
/// axis-normal circle: radius 0 at the apex with the origin level with
/// it, and a radius-0.05 circle a metre up the axis with the origin
/// there. The sine is levered at the extent as well, which the plane
/// along the axis clears wherever its origin sits.
#[test]
fn a_needle_cones_plane_along_the_axis_just_off_the_apex_is_a_hyperbola() {
    let cone = cone_z(0.05);
    let gap = 1.01 * band().escalate();
    let wrong: Vec<String> = [1.0, 2.0]
        .into_iter()
        .filter_map(|z| {
            let plane = Surface::Plane {
                frame: geom::Frame::new(Point3::new(gap, 0.0, z), Vec3::unit_x(), Vec3::unit_y()),
            };
            match plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band()) {
                Ok(PlaneConeSection::OpenConic(s)) if s.conic() == OpenConic::Hyperbola => None,
                got => Some(format!("origin at z = {z}: {got:?}")),
            }
        })
        .collect();
    assert!(wrong.is_empty(), "not the hyperbola: {wrong:#?}");
}

// ---------------------------------------------------------------------
// cylinder × sphere, DECLARED coaxial
// ---------------------------------------------------------------------

/// The coaxial fixture, stated once: a `z`-axis cylinder of radius `r`
/// through the origin and a sphere of radius `big_r` centred ON that
/// axis at `cz`.
fn coaxial_pair(r: f64, big_r: f64, cz: f64) -> (Surface<f64>, Surface<f64>) {
    (
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        },
        Surface::Sphere {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, cz), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(big_r, geom_core::Tol::witness()),
        },
    )
}

/// **The re-posed twin's map**, off every axis plane: a rotation about
/// a non-axis direction through a non-origin point, after a
/// non-axis-aligned translation. Applied to BOTH operands, so the
/// configuration is unchanged and only its pose is.
fn twin_map() -> geom_core::Affine3<f64> {
    geom_core::Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.7),
        Vec3::new(1.0, 2.0, 3.0).normalize(),
        0.7,
    ) * geom_core::Affine3::translation(Vec3::new(0.11, 0.23, -0.37))
}

/// The rigid image of a cylinder or sphere under [`twin_map`]. Written
/// here rather than borrowed from `topo::transform_rigid` because the
/// rows below are SURFACE rows: they must not depend on a body.
fn posed(s: &Surface<f64>) -> Surface<f64> {
    let m = twin_map();
    match *s {
        Surface::Cylinder {
            frame: carrier_frame,
            radius,
        } => {
            let (origin, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Surface::Cylinder {
                frame: geom::Frame::new(
                    m.transform_point(origin),
                    m.transform_vec(axis),
                    m.transform_vec(u_ref),
                ),
                radius,
            }
        }
        Surface::Sphere {
            frame: carrier_frame,
            radius,
        } => {
            let (center, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Surface::Sphere {
                frame: geom::Frame::new(
                    m.transform_point(center),
                    m.transform_vec(axis),
                    m.transform_vec(u_ref),
                ),
                radius,
            }
        }
        _ => panic!("the coaxial fixture is a cylinder and a sphere"),
    }
}

/// The 33 sample points of one section circle, as the classification
/// names it: `center + axis·station` ± the two in-plane unit vectors.
fn circle_samples(
    center: Point3<f64>,
    axis: Vec3<f64>,
    radius: f64,
    station: f64,
) -> Vec<Point3<f64>> {
    let u = if axis.cross(Vec3::unit_x()).norm() > 0.5 {
        axis.cross(Vec3::unit_x()).normalize()
    } else {
        axis.cross(Vec3::unit_y()).normalize()
    };
    let v = axis.cross(u);
    let c = center + axis * station;
    (0..=32)
        .map(|i| {
            let t = f64::from(i) / 32.0 * core::f64::consts::TAU;
            c + u * (radius * t.cos()) + v * (radius * t.sin())
        })
        .collect()
}

/// The cylinder × sphere section value of `cyl` and `sph`, at `T`.
pub(crate) fn cs_section<T: geom_core::Decide>(
    cyl: &Surface<T>,
    sph: &Surface<T>,
) -> Result<PairSection<T>, SectionError> {
    match geom_brep::pair_section(cyl, sph, None, None::<geom_core::NoLane>, band()) {
        Ok(SectionRead::Built(s)) => Ok(s),
        Ok(SectionRead::Elsewhere(route)) => panic!("cylinder × sphere is built: {route:?}"),
        Err(e) => Err(e),
    }
}

/// The closed-form circles of a section, each as (centre, axis, radius).
#[allow(clippy::type_complexity)] // (centre, axis, radius) per circle
pub(crate) fn cs_circles<T: geom_core::Decide>(s: &PairSection<T>) -> Vec<(Point3<T>, Vec3<T>, T)> {
    s.counted()
        .expect("a counted section")
        .iter()
        .map(|c| match c.carrier {
            ClassCarrier::Closed(Curve3::Circle(circle)) => {
                let (center, axis) = (circle.frame().origin(), circle.frame().axis());
                let radius = circle.radius();
                (center, axis, radius)
            }
            ref other => panic!("a coaxial circle, got {other:?}"),
        })
        .collect()
}

/// `R > r`: two circles of the CYLINDER's radius, at the factored
/// stations `±√((R−r)(R+r))` from the sphere centre — and every point
/// of both lies on BOTH surfaces, which is the only claim that matters.
///
/// The re-posed twin runs the same assertions under [`twin_map`].
#[test]
fn a_coaxial_crossing_is_two_circles() {
    for (label, cyl, sph) in [
        (
            "direct",
            coaxial_pair(1.0, 1.5, 0.0).0,
            coaxial_pair(1.0, 1.5, 0.0).1,
        ),
        (
            "re-posed twin",
            posed(&coaxial_pair(1.0, 1.5, 0.0).0),
            posed(&coaxial_pair(1.0, 1.5, 0.0).1),
        ),
    ] {
        let s = cs_section(&cyl, &sph).unwrap();
        let circles = cs_circles(&s);
        assert_eq!(circles.len(), 2, "{label}: two circles");
        let centre = s
            .pose()
            .cylinder_sphere()
            .expect("a cylinder × sphere pose")
            .center();
        for (c, axis, radius) in circles {
            assert_eq!(radius, 1.0, "{label}: the circles carry the CYLINDER's r");
            let station = (c - centre).dot(axis).abs();
            assert!(
                (station - 1.25f64.sqrt()).abs() < 1e-14,
                "{label}: station {station}"
            );
            for p in circle_samples(c, axis, radius, 0.0) {
                assert!(
                    implicit_residual(&cyl, p).abs() < 1e-13,
                    "{label}: cylinder residual {}",
                    implicit_residual(&cyl, p)
                );
                assert!(
                    implicit_residual(&sph, p).abs() < 1e-13,
                    "{label}: sphere residual {}",
                    implicit_residual(&sph, p)
                );
            }
        }
    }
}

/// `R = r`: ONE circle at the equator station — classification data.
/// The row also pins the CONSISTENCY clause: on the same pose the
/// marcher refuses toward C7 rather than marching, so the two doors
/// agree and neither constructs a carrier.
#[test]
fn a_coaxial_tangency_is_classification_data_at_both_doors() {
    for (label, cyl, sph) in [
        (
            "direct",
            coaxial_pair(1.0, 1.0, 0.0).0,
            coaxial_pair(1.0, 1.0, 0.0).1,
        ),
        (
            "re-posed twin",
            posed(&coaxial_pair(1.0, 1.0, 0.0).0),
            posed(&coaxial_pair(1.0, 1.0, 0.0).1),
        ),
    ] {
        let s = cs_section(&cyl, &sph).unwrap();
        assert_eq!(
            s.tangency().map(|z| z.decision.name()),
            Some("cs_wall_reach"),
            "{label}"
        );
        let [c] = s.counted().expect("a counted section") else {
            panic!("{label}: one component");
        };
        let ClassCarrier::Tangent(locus) = &c.carrier else {
            panic!(
                "{label}: the tangency carries its circle, got {:?}",
                c.carrier
            );
        };
        assert_eq!(
            c.carrier.unminted(),
            Some(geom_brep::NoCarrier::Tangent),
            "{label}"
        );
        // It IS the contact locus: zero residual against both, along the
        // circle the component carries and the pose's own.
        let pose = s
            .pose()
            .cylinder_sphere()
            .expect("a cylinder × sphere pose");
        let (centre, axis, (r, _)) = (pose.center(), pose.axis(), pose.radii());
        let carried = (0..8).map(|k| locus.eval(f64::from(k) * std::f64::consts::TAU / 8.0));
        for p in circle_samples(centre, axis, r, 0.0)
            .into_iter()
            .chain(carried)
        {
            assert!(implicit_residual(&cyl, p).abs() < 1e-13, "{label}");
            assert!(implicit_residual(&sph, p).abs() < 1e-13, "{label}");
        }
        // The SSI refuses the SAME pose toward C7 — one adjudication,
        // two doors that agree. Pinned to the tangency door exactly,
        // with its payload, the pose's own reach, decided zero.
        let domain = geom_brep::ssi::SsiDomain {
            center: centre,
            half_extent: 1.5,
            extent: 2.0,
            floor_scale: 1.0,
        };
        let err = geom_brep::ssi::cylinder_sphere_ssi(&cyl, &sph, domain, band())
            .expect_err("the marcher must refuse a tangency");
        let geom_brep::ssi::SsiError::PairTangent {
            pair: geom_brep::ssi::TangentPair::CylinderSphere,
            verdict: geom_brep::recourse::Refused::Zero(classified),
        } = err
        else {
            panic!("{label}: expected the SSI's TANGENCY door, got {err:?}");
        };
        let geom_core::ErrorTextReading::Value(gap) =
            classified.margin.diagnostic_f64_for_error_text()
        else {
            panic!("{label}: the gap is a value: {classified:?}");
        };
        assert_eq!(gap, 0.0, "{label}: the coaxial pose is tangent exactly");
    }
}

/// `R < r`: the sphere never reaches the wall.
#[test]
fn a_coaxial_short_sphere_is_empty() {
    for (label, cyl, sph) in [
        (
            "direct",
            coaxial_pair(1.0, 0.5, 0.0).0,
            coaxial_pair(1.0, 0.5, 0.0).1,
        ),
        (
            "re-posed twin",
            posed(&coaxial_pair(1.0, 0.5, 0.0).0),
            posed(&coaxial_pair(1.0, 0.5, 0.0).1),
        ),
    ] {
        let s = cs_section(&cyl, &sph).unwrap();
        assert!(
            s.counted().expect("a counted section").is_empty(),
            "{label}: {:?}",
            s.components()
        );
    }
}

/// **Coaxiality is decided by its margin** (D10): the axis-to-centre
/// distance, exactly zero here, is the coaxial pose, and the margin
/// that decided it is the coincidence the section records.
#[test]
fn coaxiality_is_decided_by_the_measured_distance() {
    for (label, cyl, sph) in [
        (
            "direct",
            coaxial_pair(1.0, 1.5, 0.0).0,
            coaxial_pair(1.0, 1.5, 0.0).1,
        ),
        (
            "re-posed twin",
            posed(&coaxial_pair(1.0, 1.5, 0.0).0),
            posed(&coaxial_pair(1.0, 1.5, 0.0).1),
        ),
    ] {
        let s = cs_section(&cyl, &sph).unwrap();
        assert_eq!(s.counted().expect("a counted section").len(), 2, "{label}");
        let (decided, margin) = s.coincidence().expect("the coaxiality is recorded");
        assert_eq!(decided.name(), "cs_coaxial", "{label}");
        let geom_core::ErrorTextReading::Value(d) = margin.diagnostic_f64_for_error_text() else {
            panic!("{label}: the distance is a value: {margin:?}");
        };
        assert!(d.abs() < 1e-12, "{label}: the coaxial margin {d}");
    }
}

/// **An off-axis centre takes the general rung; an in-band one
/// escalates.** A definitely off-axis centre is the transversal pose the
/// general rung marches; an offset inside the band is neither, and
/// escalates on the coaxial row.
#[test]
fn an_off_axis_centre_takes_the_general_rung_and_an_in_band_one_escalates() {
    let off = |dx: f64| Surface::Sphere {
        frame: geom::Frame::new(Point3::new(dx, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.5, geom_core::Tol::witness()),
    };
    let cyl = coaxial_pair(1.0, 1.5, 0.0).0;
    for (label, c, s) in [
        ("direct", cyl.clone(), off(0.25)),
        ("re-posed twin", posed(&cyl), posed(&off(0.25))),
    ] {
        let s = cs_section(&c, &s).unwrap();
        assert!(
            s.coincidence().is_none(),
            "{label}: no coincidence off the axis"
        );
        assert!(
            !s.counted().expect("a counted section").is_empty()
                && s.counted()
                    .expect("a counted section")
                    .iter()
                    .all(|c| matches!(c.carrier, ClassCarrier::General)),
            "{label}: {:?}",
            s.components()
        );
    }
    for (label, c, s) in [
        ("direct", cyl.clone(), off(3.0 * eps())),
        ("re-posed twin", posed(&cyl), posed(&off(3.0 * eps()))),
    ] {
        let err = cs_section(&c, &s).unwrap_err();
        let SectionError::Escalated(diag) = err else {
            panic!("{label}: expected an escalation, got {err:?}");
        };
        assert_eq!(diag.predicate, Some("cs_coaxial"), "{label}");
    }
}

/// **A cylinder's and a sphere's radius is the full convention where the
/// surface is minted**, so the pose decides `R − r` on two radii each
/// decided positive: the witness's mint refuses `0` and `−1`, the radii
/// with which a pose that decided only `R − r` would mint two circles of
/// radius zero (`r = 0`), a radius-zero tangent circle (`r = R = 0`), or
/// a false `Empty` (`R = −r`).
#[test]
fn the_radius_witness_covers_the_full_convention() {
    use geom_core::Sign;
    assert_eq!(surf::unminted(0.0), Ok(Sign::Zero), "r = 0");
    assert_eq!(surf::unminted(-1.0), Ok(Sign::Negative), "R = -r");
}

/// The reach trilean's in-band row: an ill-conditioned coaxial pair
/// escalates rather than picking a branch.
#[test]
fn the_reach_trilean_escalates_in_band() {
    for (label, c, s) in [
        (
            "direct",
            coaxial_pair(1.0, 1.0 + 3.0 * eps(), 0.0).0,
            coaxial_pair(1.0, 1.0 + 3.0 * eps(), 0.0).1,
        ),
        (
            "re-posed twin",
            posed(&coaxial_pair(1.0, 1.0 + 3.0 * eps(), 0.0).0),
            posed(&coaxial_pair(1.0, 1.0 + 3.0 * eps(), 0.0).1),
        ),
    ] {
        // The PREDICATE, not just the variant: the radius rows and the
        // coaxial row escalate through the same variant.
        let SectionError::Escalated(diag) = cs_section(&c, &s).unwrap_err() else {
            panic!("{label}: expected an escalation");
        };
        assert_eq!(diag.predicate, Some("cs_wall_reach"), "{label}");
    }
}

/// **The value reads the pair in either order**, the `winds` flags in
/// the order asked, and a pair that is not a cylinder and a sphere is
/// read elsewhere.
#[test]
fn the_cylinder_sphere_value_reads_either_order() {
    let (cyl, sph) = coaxial_pair(1.0, 1.5, 0.0);
    let forward = cs_section(&cyl, &sph).unwrap();
    let backward = cs_section(&sph, &cyl).unwrap();
    assert_eq!(
        forward.counted().expect("a counted section")[0].winds,
        [true, false]
    );
    assert_eq!(
        backward.counted().expect("a counted section")[0].winds,
        [false, true]
    );
    assert!(matches!(
        geom_brep::pair_section(&cyl, &cyl, None, None::<geom_core::NoLane>, band()),
        Err(geom_brep::SectionError::NoRegion { .. })
    ));
}

/// **The route note names the section value**: what is classified, by
/// which margin, what counts the rest, and what marches.
#[test]
fn the_cylinder_sphere_route_note_names_the_coaxial_arm() {
    for pair in [
        (SurfaceKind::Cylinder, SurfaceKind::Sphere),
        (SurfaceKind::Sphere, SurfaceKind::Cylinder),
    ] {
        let note = route(pair.0, pair.1).note;
        assert!(note.contains("decided Zero by its"), "{note}");
        assert!(note.contains("pair_section"), "{note}");
        assert!(note.contains("ruling sweep"), "{note}");
        assert!(note.contains("marched in ℝ³"), "{note}");
    }
}

// ---------------------------------------------------------------------
// The interval lane: classification replays and residuals enclose zero
// ---------------------------------------------------------------------

mod interval {
    use super::*;
    use crate::shared::interval::{ip, iv3 as iv};
    use geom_core::{Bounds, Interval, Real};

    /// The tilted plane×cylinder classification runs at `T = Interval`
    /// and its ellipse's residual enclosures contain zero — the
    /// exact-in-ℝ claim, certified.
    #[test]
    fn tilted_ellipse_residuals_enclose_zero_at_interval() {
        let phi = 0.5f64;
        let plane: Surface<Interval> = Surface::Plane {
            frame: geom::Frame::new(
                ip(Point3::new(0.0, 0.0, 7.0)),
                iv(Vec3::new(phi.sin(), 0.0, phi.cos())),
                iv(Vec3::new(phi.cos(), 0.0, -phi.sin())),
            ),
        };
        let cyl: Surface<Interval> = Surface::Cylinder {
            frame: geom::Frame::new(
                ip(Point3::new(1.0, 2.0, 3.0)),
                iv(Vec3::unit_z()),
                iv(Vec3::unit_x()),
            ),
            radius: geom::Radius::fixture_at(2.0, geom_core::Tol::witness()),
        };
        let s = plane_cylinder_section(&plane, &cyl, &metre_on(&cyl), band()).unwrap();
        let PlaneCylinderSection::TiltedEllipse(e) = s else {
            panic!("expected the tilted ellipse, got {s:?}");
        };
        for t in [0.0, 0.7, 2.9, -1.3, 4.4] {
            let p = e.eval(Interval::from_f64(t));
            for (name, r) in [
                ("plane", implicit_residual(&plane, p)),
                ("cylinder", implicit_residual(&cyl, p)),
            ] {
                assert!(
                    r.lo() <= 0.0 && 0.0 <= r.hi(),
                    "{name} residual at {t}: [{}, {}]",
                    r.lo(),
                    r.hi()
                );
                assert!(r.hi() - r.lo() < 1e-12, "{name} width at {t}");
            }
        }
    }

    /// The two-ellipse split's residual enclosures contain zero against
    /// BOTH cylinders (spec §6: exact in ℝ; enclosure width in f64).
    #[test]
    fn two_ellipse_split_residuals_enclose_zero_at_interval() {
        let gamma = 0.6f64;
        let mk = |sign: f64| -> Surface<Interval> {
            Surface::Cylinder {
                frame: geom::Frame::new(
                    ip(Point3::origin()),
                    iv(Vec3::new(sign * gamma.sin(), 0.0, gamma.cos())),
                    iv(Vec3::unit_y()),
                ),
                radius: geom::Radius::fixture_at(1.5, geom_core::Tol::witness()),
            }
        };
        let (c1, c2) = (mk(1.0), mk(-1.0));
        let s = cylinder_cylinder_section(&c1, &c2, &metre_on(&c1).ball(), band()).unwrap();
        let EqualCylinderSection::TwoEllipses { e1, e2, .. } = s else {
            panic!("expected two ellipses, got {s:?}");
        };
        for e in [&e1, &e2] {
            for t in [0.0, 0.9, 2.2, -2.8] {
                let p = e.eval(Interval::from_f64(t));
                for c in [&c1, &c2] {
                    let r = implicit_residual(c, p);
                    assert!(r.lo() <= 0.0 && 0.0 <= r.hi(), "[{}, {}]", r.lo(), r.hi());
                    assert!(r.hi() - r.lo() < 1e-12);
                }
            }
        }
    }

    /// The sphere×sphere radical-plane circle runs at `T = Interval`
    /// UNCHANGED — no lane fork, because the form is `atan2`-free and
    /// branch-cut-free by construction — and its residual enclosures
    /// contain zero against BOTH spheres.
    #[test]
    fn sphere_sphere_residuals_enclose_zero_at_interval() {
        let mk = |c: Point3<f64>, r: f64| -> Surface<Interval> {
            Surface::Sphere {
                frame: geom::Frame::new(ip(c), iv(Vec3::unit_y()), iv(Vec3::unit_x())),
                radius: geom::Radius::fixture_at(r, geom_core::Tol::witness()),
            }
        };
        let a = mk(Point3::new(1.0, 2.0, 3.0), 2.0);
        let b = mk(Point3::new(2.0, 0.5, 4.5), 1.75);
        let s = geom_brep::intersect::sphere_sphere_section(&a, &b, band()).unwrap();
        let geom_brep::intersect::SphereSphereSection::Circle(c) = s else {
            panic!("expected the circle, got {s:?}");
        };
        for t in [0.0, 0.9, 2.2, -2.8, 5.1] {
            let p = c.eval(Interval::from_f64(t));
            for (name, s) in [("sphere-1", &a), ("sphere-2", &b)] {
                let r = implicit_residual(s, p);
                assert!(
                    r.lo() <= 0.0 && 0.0 <= r.hi(),
                    "{name} residual at {t}: [{}, {}]",
                    r.lo(),
                    r.hi()
                );
                assert!(r.hi() - r.lo() < 1e-12, "{name} width at {t}");
            }
        }
    }

    /// The DECLARED-coaxial cylinder×sphere classification replays at
    /// `T = Interval`, and both section circles' points enclose zero
    /// against both operands.
    ///
    /// **This row does NOT pin the factored station form, and saying so
    /// is the point.** The station is the factored `√((R−r)(R+r))`, but
    /// at these comfortable radii (`r = 1`, `R = 1.5`) the factored and
    /// the squared `√(R² − r²)` forms are BIT-IDENTICAL — measured:
    /// both give a station enclosure of width `4.440892098500626e-16`,
    /// so every residual below is unchanged by the swap and this row
    /// greens under either. The rationale this doc once carried — that
    /// the two forms "differ in the last bits of the station" at exactly
    /// these numbers — was measured FALSE and is replaced by what is
    /// true. The factored form's real win is NEAR-CANCELLATION, where
    /// `R² − r²` subtracts two nearly equal widened squares, and it is
    /// [`cylinder_sphere_station_is_tight_near_tangency`] that pins it.
    #[test]
    fn cylinder_sphere_coaxial_residuals_enclose_zero_at_interval() {
        let cyl: Surface<Interval> = Surface::Cylinder {
            frame: geom::Frame::new(
                ip(Point3::new(0.0, 0.0, 0.0)),
                iv(Vec3::unit_z()),
                iv(Vec3::unit_x()),
            ),
            radius: geom::Radius::fixture_at(1.0, geom_core::Tol::witness()),
        };
        let sph: Surface<Interval> = Surface::Sphere {
            frame: geom::Frame::new(
                ip(Point3::new(0.0, 0.0, 0.25)),
                iv(Vec3::unit_z()),
                iv(Vec3::unit_x()),
            ),
            radius: geom::Radius::fixture_at(1.5, geom_core::Tol::witness()),
        };
        let s = super::cs_section(&cyl, &sph).unwrap();
        let circles = super::cs_circles(&s);
        assert_eq!(circles.len(), 2, "two circles");
        for (c, _, radius) in circles {
            for i in 0..=16 {
                let t = f64::from(i) / 16.0 * core::f64::consts::TAU;
                let p = c
                    + iv(Vec3::unit_x()) * (radius * Interval::from_f64(t.cos()))
                    + iv(Vec3::unit_y()) * (radius * Interval::from_f64(t.sin()));
                for (name, sf) in [("cylinder", &cyl), ("sphere", &sph)] {
                    let r = implicit_residual(sf, p);
                    assert!(
                        r.lo() <= 0.0 && 0.0 <= r.hi(),
                        "{name} residual at {t}: [{}, {}]",
                        r.lo(),
                        r.hi()
                    );
                    assert!(r.hi() - r.lo() < 1e-12, "{name} width at {t}");
                }
            }
        }
    }

    /// **The row that actually pins the FACTORED station form** — the
    /// spec-mandated `√((R−r)(R+r))` against its squared rewrite
    /// `√(R² − r²)`, at the radii where the two stop agreeing.
    ///
    /// The comfortable-radius row above cannot see the difference: at
    /// `r = 1, R = 1.5` both forms give the same station enclosure to
    /// the bit. NEAR TANGENCY they diverge, because that is where
    /// `R² − r²` is a subtraction of two nearly equal quantities each
    /// already widened by its own squaring: the squared form's `R²`
    /// enclosure is a full f64 ulp wide near `1`, and that `~2.2e-16`
    /// ABSOLUTE width survives the cancellation into a difference of
    /// size `2δ` — a relative blow-up that grows as `δ` shrinks — while
    /// the factored form subtracts exactly (Sterbenz: `R − r` is exact
    /// in f64 for `r ≤ R ≤ 2r`) and its width stays at the rounding of
    /// one product and one `sqrt`.
    ///
    /// **The gap `δ` is BAND-RELATIVE, and that is a correction rather
    /// than a preference.** This row first hardcoded `δ = 1e-7` and CI
    /// reds it on the `eps = 1e-6` draw, correctly: at that tolerance
    /// `R − r = 1e-7` is INSIDE the band, `cs_wall_reach` escalates, and
    /// there is no `TwoCircles` to measure at all. A fixture that only
    /// exists at one tolerance row is not a fixture. `δ` is now
    /// `100 × band.escalate()` — definitely positive at every draw by
    /// construction, and still tiny against the radii.
    ///
    /// **The tightness claim is RELATIVE too**, computed against the
    /// squared form evaluated here on the same interval inputs, so no
    /// absolute threshold has to be re-tuned per tolerance row. Both
    /// halves were measured at both draws:
    ///
    /// | draw | `δ` | factored | squared | ratio |
    /// |---|---|---|---|---|
    /// | `eps = 1e-6` | 1e-3 | 2.08e-17 | 4.98e-15 | 239× |
    /// | `eps = 1e-12` | 1e-9 | 2.71e-20 | 4.97e-12 | 1.8e8× |
    ///
    /// The assertion asks for 10×, which the worst draw clears by more
    /// than an order — deliberately, because `δ` moves with the draw
    /// and the ratio moves with `δ`. Under the squared-form mutation the two widths are EQUAL,
    /// so the row reds at BOTH draws — and under that mutation every
    /// OTHER row of this file, both lanes, still greens (45 passed, 1
    /// failed, at each draw), which is why the pin had to be written
    /// rather than assumed.
    ///
    /// It asserts the enclosure is HONEST first — against the surfaces,
    /// not against a recomputed station, which would only restate the
    /// form under test — because a tight interval that had lost the
    /// answer would be worse than a wide one, not better.
    #[test]
    fn cylinder_sphere_station_is_tight_near_tangency() {
        // Definitely outside the reach trilean's band at any draw (100×
        // its own escalation threshold), and still a near-tangency —
        // the gap the row needs, in the units the band is denominated
        // in rather than in a number that only works at one draw.
        let delta = 100.0 * band().escalate();
        let big_r = 1.0 + delta;
        let cyl: Surface<Interval> = Surface::Cylinder {
            frame: geom::Frame::new(
                ip(Point3::new(0.0, 0.0, 0.0)),
                iv(Vec3::unit_z()),
                iv(Vec3::unit_x()),
            ),
            radius: geom::Radius::fixture_at(1.0, geom_core::Tol::witness()),
        };
        let sph: Surface<Interval> = Surface::Sphere {
            frame: geom::Frame::new(
                ip(Point3::new(0.0, 0.0, 0.0)),
                iv(Vec3::unit_z()),
                iv(Vec3::unit_x()),
            ),
            radius: geom::Radius::fixture_at(big_r, geom_core::Tol::witness()),
        };
        let s = super::cs_section(&cyl, &sph).unwrap();
        let circles = super::cs_circles(&s);
        assert_eq!(
            circles.len(),
            2,
            "a near-tangent pose (delta {delta:e}) is still two circles"
        );
        // The sphere's centre is the origin, so the first circle's
        // height is its station.
        let station = circles[0].0.z;
        // Honest first: a point of each section circle still encloses
        // zero residual on BOTH operands.
        for sign in [Interval::one(), -Interval::one()] {
            let p = Point3::new(
                Interval::from_f64(1.0),
                Interval::from_f64(0.0),
                station * sign,
            );
            for (name, sf) in [("cylinder", &cyl), ("sphere", &sph)] {
                let res = implicit_residual(sf, p);
                assert!(
                    res.lo() <= 0.0 && 0.0 <= res.hi(),
                    "{name} residual lost zero: [{}, {}]",
                    res.lo(),
                    res.hi()
                );
            }
        }
        // Tight second, against the squared rewrite evaluated HERE on
        // the same interval inputs — the comparison the spec is about,
        // not an absolute number that would need re-tuning per draw.
        let big_r_i = Interval::from_f64(big_r);
        let r_i = Interval::from_f64(1.0);
        let squared = (big_r_i * big_r_i - r_i * r_i).sqrt();
        let squared_width = squared.hi() - squared.lo();
        let width = station.hi() - station.lo();
        assert!(
            squared_width > 0.0,
            "the squared rewrite is exact at this pose, so the row proves nothing \
             (delta {delta:e})"
        );
        assert!(
            width * 10.0 < squared_width,
            "the station enclosure is not the factored form's: width {width:e} \
             against the squared rewrite's {squared_width:e} (delta {delta:e}) — \
             under the squared form the two are EQUAL"
        );
    }

    /// Both plane×torus closed forms run at `T = Interval` UNCHANGED —
    /// no lane fork, because the form is `atan2`-free and
    /// branch-cut-free by construction — and every circle's residual
    /// enclosures contain zero against BOTH surfaces.
    #[test]
    fn plane_torus_residuals_enclose_zero_at_interval() {
        use geom_brep::intersect::{PlaneTorusSection, plane_torus_section};
        let tor: Surface<Interval> = Surface::Torus {
            frame: geom::Frame::new(
                ip(Point3::new(1.0, 2.0, 3.0)),
                iv(Vec3::unit_y()),
                iv(Vec3::unit_x()),
            ),
            major_radius: Interval::from_f64(0.75),
            minor_radius: Interval::from_f64(0.3),
        };
        // The axis-containing plane (generic in-xz normal) and the
        // axis-normal plane inside the tube — the f64 rows' twins.
        let meridian: Surface<Interval> = Surface::Plane {
            frame: geom::Frame::new(
                ip(Point3::new(1.0, 2.0, 3.0)),
                iv(Vec3::new(0.6, 0.0, 0.8)),
                iv(Vec3::new(-0.8, 0.0, 0.6)),
            ),
        };
        let cap: Surface<Interval> = Surface::Plane {
            frame: geom::Frame::new(
                ip(Point3::new(1.0, 2.18, 3.0)),
                iv(Vec3::unit_y()),
                iv(Vec3::unit_x()),
            ),
        };
        let m =
            plane_torus_section(&meridian, &tor, fixture_lever(Interval::one()), band()).unwrap();
        let PlaneTorusSection::MeridianCircles { c1, c2 } = m else {
            panic!("expected the meridian circles, got {m:?}");
        };
        let s = plane_torus_section(&cap, &tor, fixture_lever(Interval::one()), band()).unwrap();
        let PlaneTorusSection::ConcentricCircles { c1: k1, c2: k2 } = s else {
            panic!("expected the concentric circles, got {s:?}");
        };
        for (plane, c) in [(&meridian, &c1), (&meridian, &c2), (&cap, &k1), (&cap, &k2)] {
            for t in [0.0, 0.9, 2.2, -2.8, 5.1] {
                let p = c.eval(Interval::from_f64(t));
                for (name, s) in [("plane", plane), ("torus", &tor)] {
                    let r = implicit_residual(s, p);
                    assert!(
                        r.lo() <= 0.0 && 0.0 <= r.hi(),
                        "{name} residual at {t}: [{}, {}]",
                        r.lo(),
                        r.hi()
                    );
                    assert!(r.hi() - r.lo() < 1e-12, "{name} width at {t}");
                }
            }
        }
    }

    /// The cone×cylinder closed form runs at `T = Interval` UNCHANGED —
    /// no lane fork, because the form is `atan2`-free and
    /// branch-cut-free by construction — and both circles' residual
    /// enclosures contain zero against BOTH surfaces. The arm's own doc
    /// makes this claim in words; this is where it is measured.
    #[test]
    fn cone_cylinder_residuals_enclose_zero_at_interval() {
        use geom_brep::intersect::{ConeCylinderSection, cone_cylinder_section};
        // The f64 row's frame, at the interval scalar. `atan` is not on
        // the interval lane's menu, so the half-angle is stated as the
        // f64 constant the fixture is built on and lifted.
        let axis3 = Vec3::new(2.0, -1.0, 2.0).normalize();
        let u3 = {
            let u = Vec3::new(1.0, 2.0, 0.0).normalize();
            (u - axis3 * u.dot(axis3)).normalize()
        };
        let cone: Surface<Interval> = Surface::Cone {
            frame: geom::Frame::new(ip(Point3::new(1.0, 2.0, 3.0)), iv(axis3), iv(u3)),
            half_angle: Interval::from_f64((4.0_f64 / 3.0).atan()),
        };
        let cyl: Surface<Interval> = Surface::Cylinder {
            frame: geom::Frame::new(
                ip(Point3::new(1.0, 2.0, 3.0) + axis3 * 1.7),
                iv(axis3),
                iv(axis3.cross(u3)),
            ),
            radius: geom::Radius::fixture_at(0.5, geom_core::Tol::witness()),
        };
        let ConeCylinderSection::CoaxialCircles { c1, c2 } =
            cone_cylinder_section(&cone, &cyl, fixture_lever(Interval::one()), band())
                .expect("the coaxial pose classifies at the interval scalar");
        for (which, c) in [("c1", &c1), ("c2", &c2)] {
            for t in [0.0, 0.9, 2.2, -2.8, 5.1] {
                let p = c.eval(Interval::from_f64(t));
                for (name, surf) in [("cone", &cone), ("cylinder", &cyl)] {
                    let r = implicit_residual(surf, p);
                    assert!(
                        r.lo() <= 0.0 && 0.0 <= r.hi(),
                        "{which}: {name} residual at {t}: [{}, {}]",
                        r.lo(),
                        r.hi()
                    );
                    assert!(r.hi() - r.lo() < 1e-12, "{which}: {name} width at {t}");
                }
            }
        }
    }

    /// Coaxiality is decided by its margin at `T = Interval` too: an
    /// exactly coaxial pose is two circles.
    #[test]
    fn coaxiality_is_decided_at_interval() {
        let cyl: Surface<Interval> = Surface::Cylinder {
            frame: geom::Frame::new(
                ip(Point3::new(0.0, 0.0, 0.0)),
                iv(Vec3::unit_z()),
                iv(Vec3::unit_x()),
            ),
            radius: geom::Radius::fixture_at(1.0, geom_core::Tol::witness()),
        };
        let sph: Surface<Interval> = Surface::Sphere {
            frame: geom::Frame::new(
                ip(Point3::new(0.0, 0.0, 0.0)),
                iv(Vec3::unit_z()),
                iv(Vec3::unit_x()),
            ),
            radius: geom::Radius::fixture_at(1.5, geom_core::Tol::witness()),
        };
        let s = super::cs_section(&cyl, &sph).unwrap();
        assert!(s.coincidence().is_some(), "decided coaxial at interval");
        assert_eq!(super::cs_circles(&s).len(), 2, "two circles");
    }
}

// ---------------------------------------------------------------------
// Fix-pass M3 rows: the remaining in-band escalation arms
// ---------------------------------------------------------------------

/// `cc_axes_parallel` in-band: an axis pair 3ε off parallel (sine at
/// extent 1) escalates typed after the radii are decided equal.
#[test]
fn cc_axes_parallel_in_band_escalates() {
    let s = 3.0 * eps();
    let c1 = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let c2 = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(1.0, 0.0, 0.0),
            Vec3::new(s, 0.0, (1.0 - s * s).sqrt()),
            Vec3::unit_x(),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let err = cylinder_cylinder_section(&c1, &c2, &metre_on(&c1).ball(), band()).unwrap_err();
    let SectionError::Escalated(diag) = err else {
        panic!("expected escalation, got {err:?}");
    };
    assert_eq!(diag.predicate, Some("cc_axes_parallel"));
}

/// `cc_coaxial` in-band: parallel equal-radius cylinders 3ε apart are
/// too close to the coincident-surface coincidence — escalated typed.
#[test]
fn cc_coaxial_in_band_escalates() {
    let mk = |offset: f64| Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(offset, 0.0, 0.0),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let err = cylinder_cylinder_section(
        &mk(0.0),
        &mk(3.0 * eps()),
        &metre_on(&mk(0.0)).ball(),
        band(),
    )
    .unwrap_err();
    let SectionError::Escalated(diag) = err else {
        panic!("expected escalation, got {err:?}");
    };
    assert_eq!(diag.predicate, Some("cc_coaxial"));
}

/// `pn_apex_section` in-band: an apex-through plane whose two-line
/// discriminant sits 3ε inside the band (ψ = π/2 − α + 3ε at extent 1)
/// escalates typed.
#[test]
fn pn_apex_section_in_band_escalates() {
    let a = core::f64::consts::FRAC_PI_6;
    let cone = cone_z(a);
    let psi = core::f64::consts::FRAC_PI_2 - a + 3.0 * eps();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 1.0),
            Vec3::new(psi.sin(), 0.0, psi.cos()),
            Vec3::unit_y(),
        ),
    };
    let err = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band()).unwrap_err();
    let SectionError::Escalated(diag) = err else {
        panic!("expected escalation, got {err:?}");
    };
    assert_eq!(diag.predicate, Some("pn_apex_section"));
}

/// `pn_axis_normal` in band: an off-apex plane tilted so the alignment
/// sine at the cut-radius arm lands in the band is a lane choice, and
/// takes the conic lane: the exact tilted ellipse, on both carriers.
#[test]
fn pn_axis_normal_in_band_takes_the_conic_lane() {
    let a = core::f64::consts::FRAC_PI_6;
    let cone = cone_z(a);
    let rim_r = 2.0 * a.tan(); // h = 2 above the apex
    let s = 3.0 * eps() / rim_r;
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 3.0),
            Vec3::new(s, 0.0, (1.0 - s * s).sqrt()),
            Vec3::unit_y(),
        ),
    };
    let got = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band());
    let Ok(PlaneConeSection::TiltedEllipse(e)) = &got else {
        panic!("in band takes the tilted ellipse, got {got:?}");
    };
    for k in 0..8 {
        let p = e.eval(f64::from(k) * core::f64::consts::FRAC_PI_4);
        for (what, surface) in [("plane", &plane), ("cone", &cone)] {
            let res = implicit_residual(surface, p);
            assert!(res.abs() < 1e-13, "in band, on the {what}: {res:e}");
        }
    }
}

// ---------------------------------------------------------------------
// plane × sphere (M5 S13 — the die-pips row)
// ---------------------------------------------------------------------

fn sphere_at(c: Point3<f64>, r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(c, Vec3::unit_y(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// The definite cut is the exact Circle — center at the sphere
/// center's plane foot, radius √(r² − s²), axis the plane normal —
/// and the residual is identically zero in ℝ against BOTH surfaces,
/// attacked with a tilted plane (the review charter's angle).
#[test]
fn plane_sphere_cut_is_the_exact_circle_zero_residual() {
    use geom_brep::intersect::{PlaneSphereSection, plane_sphere_section};
    let sph = sphere_at(Point3::new(1.0, 2.0, 3.0), 2.0);
    // Deliberately tilted: normal nowhere near a chart axis.
    let n = Vec3::new(1.0, -2.0, 2.0) / 3.0;
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.5, 1.0, 2.0),
            n,
            Vec3::new(2.0, 2.0, 1.0) / 3.0,
        ),
    };
    let s = plane_sphere_section(&plane, &sph, band()).unwrap();
    let PlaneSphereSection::Circle(c) = s else {
        panic!("expected the circle, got {s:?}");
    };
    let Curve3::Circle(conic_k) = c else {
        panic!("carrier is a circle");
    };
    let carrier_frame = conic_k.frame();
    let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
    let radius = conic_k.radius();
    let gap = (Point3::new(1.0, 2.0, 3.0) - plane_origin(&plane)).dot(n);
    assert!((radius - (4.0 - gap * gap).sqrt()).abs() < 1e-12);
    assert!(axis.dot(n) > 0.999_999);
    assert!(implicit_residual(&plane, center).abs() < 1e-12);
    for k in 0..17 {
        let p = c.eval(0.37 * k as f64);
        assert!(
            implicit_residual(&plane, p).abs() < 1e-12,
            "plane residual at sample {k}"
        );
        assert!(
            implicit_residual(&sph, p).abs() < 1e-12,
            "sphere residual at sample {k}"
        );
    }
}

fn plane_origin(p: &Surface<f64>) -> Point3<f64> {
    let Surface::Plane {
        frame: carrier_frame,
        ..
    } = p
    else {
        panic!("plane")
    };

    carrier_frame.origin()
}

/// The `ps_center_gap` trilean trio: definite cut / exact tangency
/// (a POINT, classification data — C7, never a carrier) / definite
/// empty — and the in-band twin of all three escalates typed (F6),
/// the two-tolerance pair on one named predicate.
#[test]
fn plane_sphere_gap_trilean_trio() {
    use geom_brep::intersect::{PlaneSphereSection, plane_sphere_section};
    let sph = sphere_at(Point3::new(0.0, 0.0, 0.0), 1.0);
    let plane_z = |z: f64| Surface::Plane {
        frame: geom::Frame::new(Point3::new(10.0, -3.0, z), Vec3::unit_z(), Vec3::unit_x()),
    };
    // Definite cut.
    assert!(matches!(
        plane_sphere_section(&plane_z(0.25), &sph, band()).unwrap(),
        PlaneSphereSection::Circle(_)
    ));
    // Exact tangency: the point, at the pole.
    let s = plane_sphere_section(&plane_z(1.0), &sph, band()).unwrap();
    let PlaneSphereSection::TangentPoint(p) = s else {
        panic!("expected the tangent point, got {s:?}");
    };
    assert!(p.x.abs() < 1e-15 && p.y.abs() < 1e-15 && (p.z - 1.0).abs() < 1e-15);
    // Definite empty.
    assert!(matches!(
        plane_sphere_section(&plane_z(1.5), &sph, band()).unwrap(),
        PlaneSphereSection::Empty
    ));
    // In-band: |s| = r + 3ε — neither tangent nor clear; escalated.
    let err = plane_sphere_section(&plane_z(1.0 + 3.0 * eps()), &sph, band())
        .expect_err("in-band gap must escalate");
    let SectionError::Escalated(_) = err else {
        panic!("expected escalation, got {err:?}");
    };
    // Wrong-lane kinds refuse typed.
    let err = plane_sphere_section(&sph, &sph, band()).expect_err("wrong lane");
    assert!(matches!(err, SectionError::WrongLane { .. }));
}

/// A sphere with a **tilted, non-chart-aligned** centre offset — the
/// generic pair — cuts in the exact radical-plane Circle: the residual
/// is identically zero in ℝ against BOTH surfaces, the axis is the unit
/// centre direction, and the radius matches the closed form derived
/// independently here.
#[test]
fn sphere_sphere_cut_is_the_exact_circle_zero_residual() {
    use geom_brep::intersect::{SphereSphereSection, sphere_sphere_section};
    let (c1, r1) = (Point3::new(1.0, 2.0, 3.0), 2.0);
    let (c2, r2) = (Point3::new(2.0, 0.5, 4.5), 1.75);
    let a = sphere_at(c1, r1);
    let b = sphere_at(c2, r2);
    let SphereSphereSection::Circle(c) = sphere_sphere_section(&a, &b, band()).unwrap() else {
        panic!("expected the circle");
    };
    let Curve3::Circle(conic_k) = c else {
        panic!("carrier is a circle");
    };
    let (center, axis, u_ref) = (
        conic_k.frame().origin(),
        conic_k.frame().axis(),
        conic_k.frame().u_ref(),
    );
    let radius = conic_k.radius();
    let delta = c2 - c1;
    let d = delta.norm();
    let n = delta / d;
    let off = (d * d + r1 * r1 - r2 * r2) / (2.0 * d);
    assert!((radius - (r1 * r1 - off * off).sqrt()).abs() < 1e-12);
    assert!((center - (c1 + n * off)).norm() < 1e-12);
    assert!(axis.dot(n) > 0.999_999_999);
    // The placement is a unit vector in the section plane (D2/D9).
    assert!((u_ref.norm() - 1.0).abs() < 1e-12);
    assert!(u_ref.dot(n).abs() < 1e-12);
    for k in 0..17 {
        let p = c.eval(0.37 * k as f64);
        assert!(
            implicit_residual(&a, p).abs() < 1e-12,
            "sphere-1 residual at sample {k}"
        );
        assert!(
            implicit_residual(&b, p).abs() < 1e-12,
            "sphere-2 residual at sample {k}"
        );
    }
}

/// **At radii six orders of magnitude apart the section circle lies on
/// the smaller sphere.** `r₁² − a²` would be a difference of numbers
/// near `10¹²` whose true value is about 1, taking the circle off the
/// unit sphere by about `10⁻⁴`. The clearance-factored half-chord
/// keeps every sample on both spheres to a few ulps of the large
/// radius.
#[test]
fn sphere_sphere_cut_at_unequal_radii_lies_on_the_smaller_sphere() {
    use geom_brep::intersect::{SphereSphereSection, sphere_sphere_section};
    let (c1, r1) = (Point3::origin(), 1.0e6);
    let (c2, r2) = (Point3::new(1.0e6 + 0.25, 0.0, 0.0), 1.0);
    let SphereSphereSection::Circle(c) =
        sphere_sphere_section(&sphere_at(c1, r1), &sphere_at(c2, r2), band()).unwrap()
    else {
        panic!("expected the circle");
    };
    let ulp = f64::EPSILON * r1;
    for k in 0..17 {
        let p = c.eval(0.37 * k as f64);
        let off_small = ((p - c2).norm() - r2).abs();
        let off_large = ((p - c1).norm() - r1).abs();
        assert!(
            off_small <= 8.0 * ulp && off_large <= 8.0 * ulp,
            "sample {k}: {off_small:.3e} off the small sphere, {off_large:.3e} off the \
             large, against 8 ulps = {:.3e}",
            8.0 * ulp
        );
    }
}

/// The `ss_carrier_*` trilean trio, in gate order: coincident surfaces
/// refuse typed (a whole-sphere REST is a coincidence to declare, never
/// a section); separated and strictly nested are both `Empty`; external
/// and internal tangency are both the one POINT (C7 — classification
/// data, never a carrier), each at the degenerate section circle's own
/// signed offset `c₁ + n̂·a`; the in-band twin of each definite verdict
/// escalates through its own named predicate (F6), the two-tolerance
/// pair.
///
/// **Internal tangency is pinned in BOTH operand orders**, because the
/// sign of `a` is the only thing that separates them: with `r₁ > r₂`
/// the contact is at `+n̂·r₁`, with `r₂ > r₁` it is at `−n̂·r₁`, on the
/// far side of sphere A. Pinning one order only lets a `+r₁` spelling
/// pass while placing the contact a diameter away — inside the larger
/// ball — in the other.
#[test]
fn sphere_sphere_carrier_trilean_trio() {
    use geom_brep::intersect::{SphereSphereSection, sphere_sphere_section};
    let unit = sphere_at(Point3::origin(), 1.0);
    let at = |x: f64, r: f64| sphere_at(Point3::new(x, 0.0, 0.0), r);
    let sec = |x: f64, r: f64| sphere_sphere_section(&unit, &at(x, r), band());

    // One sphere given twice: the identity gate, refused typed.
    let err = sphere_sphere_section(&unit, &unit, band()).expect_err("coincident");
    assert!(matches!(err, SectionError::CoincidentSurfaces));
    // Concentric but unequal is NOT coincident — it is strictly nested.
    assert!(matches!(sec(0.0, 0.5).unwrap(), SphereSphereSection::Empty));
    // Definitely separated / definitely nested.
    assert!(matches!(sec(3.0, 1.0).unwrap(), SphereSphereSection::Empty));
    assert!(matches!(
        sec(0.25, 0.5).unwrap(),
        SphereSphereSection::Empty
    ));
    // The tangency rows, EVERY configuration in BOTH operand orders.
    // The contact is a fact about the two spheres, so it may not move
    // when the arguments swap — and the near/far distinction the sign
    // of `a` carries is only visible in the `r₂ > r₁` order.
    //
    // Columns: sphere B's centre `x` and radius, and the contact.
    for (x, r2, want, what) in [
        // External, r₁ > r₂: d = r₁ + r₂ = 1.5, a = +1.
        (1.5, 0.5, Point3::new(1.0, 0.0, 0.0), "external r1>r2"),
        // External, r₂ > r₁: d = 4, a = +1, contact still at +x.
        (4.0, 3.0, Point3::new(1.0, 0.0, 0.0), "external r2>r1"),
        // Internal, r₁ > r₂ (B inside A): d = |Δr| = 0.5, a = +1.
        (0.5, 0.5, Point3::new(1.0, 0.0, 0.0), "internal r1>r2"),
        // Internal, r₂ > r₁ (A strictly inside B): d = |Δr| = 2,
        // a = (4 + 1 − 9)/4 = −1, so the contact is at −x — the far
        // side of A. A `+r₁` spelling returns (1,0,0) here, which is
        // B's own CENTRE, 1 m inside B.
        (2.0, 3.0, Point3::new(-1.0, 0.0, 0.0), "internal r2>r1"),
    ] {
        let other = at(x, r2);
        for (a, b, order) in [(&unit, &other, "A,B"), (&other, &unit, "B,A")] {
            let SphereSphereSection::TangentPoint(p) = sphere_sphere_section(a, b, band()).unwrap()
            else {
                panic!("{what} ({order}): expected a tangency");
            };
            assert!(
                (p - want).norm() < 1e-15,
                "{what} ({order}): contact at {p:?}, want {want:?}"
            );
            // The contact is on BOTH carriers — the property the point
            // exists to state, checked rather than assumed.
            for s in [a, b] {
                assert!(
                    implicit_residual(s, p).abs() < 1e-15,
                    "{what} ({order}): the contact is off a carrier"
                );
            }
        }
    }
    // Proper secant between the two tangencies.
    assert!(matches!(
        sec(1.0, 0.5).unwrap(),
        SphereSphereSection::Circle(_)
    ));

    // Each definite verdict's in-band twin escalates, on its own
    // predicate: the external clearance, the internal clearance, and
    // the identity gate.
    for (x, r, what) in [
        (1.5 + 3.0 * eps(), 0.5, "external"),
        (0.5 + 3.0 * eps(), 0.5, "internal"),
        (3.0 * eps(), 1.0, "identity"),
    ] {
        let err = sec(x, r).expect_err(what);
        let SectionError::Escalated(_) = err else {
            panic!("{what}: expected escalation, got {err:?}");
        };
    }

    // Wrong-lane kinds refuse typed, both sides.
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    for (a, b) in [(&plane, &unit), (&unit, &plane)] {
        let err = sphere_sphere_section(a, b, band()).expect_err("wrong lane");
        assert!(matches!(err, SectionError::WrongLane { .. }));
    }
}

// ---------------------------------------------------------------------
// plane × torus (VERBS-C5ARMS PR-1)
// ---------------------------------------------------------------------

/// A y-axis ring torus, deliberately off the origin.
fn torus_y(big_r: f64, r: f64) -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_y(), Vec3::unit_x()),
        major_radius: big_r,
        minor_radius: r,
    }
}

/// An axis-CONTAINING plane cuts the two meridian circles — radius `r`,
/// centres `c ± m·R`, carrier axis the plane normal, `u_ref` the torus
/// axis — and the residual is identically zero in ℝ against BOTH
/// surfaces. The containing plane is deliberately NOT a chart plane:
/// its normal is a generic in-`xz` direction through the centre.
#[test]
fn plane_torus_meridian_cut_is_two_exact_circles_zero_residual() {
    use geom_brep::intersect::{PlaneTorusSection, plane_torus_section};
    let (big_r, r) = (0.75, 0.3);
    let tor = torus_y(big_r, r);
    // Normal in the xz-plane (⊥ the axis), plane through the centre —
    // the plane q offset along its own in-plane directions changes
    // nothing, and the origin is deliberately off the centre.
    let n = Vec3::new(0.6, 0.0, 0.8);
    let m = n.cross(Vec3::unit_y()).normalize();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0, 2.0, 3.0) + m * 0.4 + Vec3::unit_y() * 0.2,
            n,
            m,
        ),
    };
    let s = plane_torus_section(&plane, &tor, fixture_lever(1.0), band()).unwrap();
    let PlaneTorusSection::MeridianCircles { c1, c2 } = s else {
        panic!("expected the meridian circles, got {s:?}");
    };
    let centre = Point3::new(1.0, 2.0, 3.0);
    for (which, c, sign) in [("c1", &c1, 1.0), ("c2", &c2, -1.0)] {
        let Curve3::Circle(conic_k) = *c else {
            panic!("{which}: carrier is a circle");
        };
        let (center, axis, u_ref) = (
            conic_k.frame().origin(),
            conic_k.frame().axis(),
            conic_k.frame().u_ref(),
        );
        let radius = conic_k.radius();
        assert!((radius - r).abs() < 1e-15, "{which}: minor radius");
        assert!(
            (center - (centre + m * (sign * big_r))).norm() < 1e-15,
            "{which}: centre at c ± m·R"
        );
        assert!(axis.dot(n) > 0.999_999_999, "{which}: axis is the normal");
        assert!(
            u_ref.dot(Vec3::unit_y()) > 0.999_999_999,
            "{which}: u_ref is the torus axis"
        );
        for k in 0..17 {
            let p = c.eval(0.37 * k as f64);
            assert!(
                implicit_residual(&plane, p).abs() < 1e-13,
                "{which}: plane residual at sample {k}"
            );
            assert!(
                implicit_residual(&tor, p).abs() < 1e-13,
                "{which}: torus residual at sample {k}"
            );
        }
    }
}

/// An axis-NORMAL plane inside the tube cuts the two concentric
/// circles — radii `R ± √(r² − h²)`, common centre on the axis at the
/// station — and the residual is identically zero in ℝ against BOTH
/// surfaces.
#[test]
fn plane_torus_axis_normal_cut_is_two_concentric_circles_zero_residual() {
    use geom_brep::intersect::{PlaneTorusSection, plane_torus_section};
    let (big_r, r, h) = (0.75, 0.3, 0.18);
    let tor = torus_y(big_r, r);
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(4.0, 2.0 + h, -1.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
        ),
    };
    let s = plane_torus_section(&plane, &tor, fixture_lever(1.0), band()).unwrap();
    let PlaneTorusSection::ConcentricCircles { c1, c2 } = s else {
        panic!("expected the concentric circles, got {s:?}");
    };
    let w = (r * r - h * h).sqrt();
    let centre = Point3::new(1.0, 2.0 + h, 3.0);
    for (which, c, want_r) in [("outer", &c1, big_r + w), ("inner", &c2, big_r - w)] {
        let Curve3::Circle(conic_k) = *c else {
            panic!("{which}: carrier is a circle");
        };
        let (center, axis, u_ref) = (
            conic_k.frame().origin(),
            conic_k.frame().axis(),
            conic_k.frame().u_ref(),
        );
        let radius = conic_k.radius();
        assert!((radius - want_r).abs() < 1e-15, "{which}: radius R ± w");
        assert!(
            (center - centre).norm() < 1e-15,
            "{which}: centre on the axis at the station"
        );
        assert!(
            axis.dot(Vec3::unit_y()) > 0.999_999_999,
            "{which}: axis is the torus axis"
        );
        assert!(
            u_ref.dot(Vec3::unit_x()) > 0.999_999_999,
            "{which}: u_ref is the torus seam"
        );
        for k in 0..17 {
            let p = c.eval(0.37 * k as f64);
            assert!(
                implicit_residual(&plane, p).abs() < 1e-13,
                "{which}: plane residual at sample {k}"
            );
            assert!(
                implicit_residual(&tor, p).abs() < 1e-13,
                "{which}: torus residual at sample {k}"
            );
        }
    }
}

/// The `pt_cap_gap` trilean trio on the axis-normal lane: definite cut
/// (two circles) / exact tangency (ONE circle of radius `R` —
/// classification data, C7 lineage, never a carrier) / definite empty —
/// and the in-band twin escalates typed (F6), the two-tolerance pair on
/// one named predicate.
#[test]
fn plane_torus_cap_gap_trilean_trio() {
    use geom_brep::intersect::{PlaneTorusSection, plane_torus_section};
    let (big_r, r) = (0.75, 0.3);
    let tor = torus_y(big_r, r);
    let plane_at = |h: f64| Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0, 2.0 + h, 3.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
        ),
    };
    // Definite cut.
    assert!(matches!(
        plane_torus_section(&plane_at(0.2), &tor, fixture_lever(1.0), band()).unwrap(),
        PlaneTorusSection::ConcentricCircles { .. }
    ));
    // Exact tangency: the tube's top circle, radius exactly R.
    let s = plane_torus_section(&plane_at(r), &tor, fixture_lever(1.0), band()).unwrap();
    let PlaneTorusSection::TangentCircle(c) = s else {
        panic!("expected the tangency circle, got {s:?}");
    };
    let Curve3::Circle(conic_k) = c else {
        panic!("carrier is a circle");
    };
    let frame = conic_k.frame();
    let center = frame.origin();
    let radius = conic_k.radius();
    assert!((radius - big_r).abs() < 1e-15);
    assert!((center - Point3::new(1.0, 2.0 + r, 3.0)).norm() < 1e-15);
    // The tangency circle IS on the torus (residual zero) — it is
    // refused as a carrier for transversality, not for accuracy.
    for k in 0..9 {
        let p = c.eval(0.7 * k as f64);
        assert!(implicit_residual(&tor, p).abs() < 1e-13);
    }
    // Definite empty (both sides).
    for h in [r + 0.1, -(r + 0.1)] {
        assert!(matches!(
            plane_torus_section(&plane_at(h), &tor, fixture_lever(1.0), band()).unwrap(),
            PlaneTorusSection::Empty
        ));
    }
    // In-band: |h| = r + 3ε — neither tangent nor clear; escalated,
    // naming the predicate (the :919 precedent).
    let err = plane_torus_section(&plane_at(r + 3.0 * eps()), &tor, fixture_lever(1.0), band())
        .expect_err("in-band cap gap must escalate");
    let SectionError::Escalated(diag) = err else {
        panic!("expected escalation, got {err:?}");
    };
    assert_eq!(diag.predicate, Some("pt_cap_gap"));
}

/// An axis-parallel plane OFF the axis cuts the spiric's two ovals:
/// each sample of each lies on the plane and on the torus, `s1` on the
/// `+a × n` side of the plane's trace and `s2` on the other, and both
/// carry the plane's normal (up to sign) and its stand-off.
#[test]
fn plane_torus_axis_parallel_off_axis_is_two_spiric_ovals() {
    use geom_brep::intersect::{PlaneTorusSection, plane_torus_section};
    let tor = torus_y(0.75, 0.3);
    // Off the axis by 0.1 m along `+x`; `a × n = y × x = −z`.
    let off = Surface::Plane {
        frame: geom::Frame::new(Point3::new(1.1, 2.0, 3.0), Vec3::unit_x(), Vec3::unit_y()),
    };
    let s = plane_torus_section(&off, &tor, fixture_lever(1.0), band()).expect("the spiric arm");
    let PlaneTorusSection::SpiricOvals { s1, s2 } = s else {
        panic!("expected the two spiric ovals, got {s:?}");
    };
    for (oval, side) in [(&s1, -1.0), (&s2, 1.0)] {
        let Curve3::Spiric {
            frame: carrier_frame,
            offset,
            ..
        } = *oval
        else {
            panic!("a spiric oval, got {oval:?}");
        };
        let u_ref = carrier_frame.u_ref();
        assert!(
            (offset * u_ref.x - 0.1).abs() < 1e-15,
            "the stand-off along x"
        );
        for k in 0..12 {
            let p = oval.eval(f64::from(k) * core::f64::consts::TAU / 12.0);
            assert!((p.x - 1.1).abs() < 1e-14, "on the plane: {p:?}");
            let (x, y, z) = (p.x - 1.0, p.y - 2.0, p.z - 3.0);
            let implicit = (x.hypot(z) - 0.75).powi(2) + y * y - 0.09;
            assert!(implicit.abs() < 1e-14, "on the torus: {implicit:e}");
            assert!(side * (p.z - 3.0) > 0.0, "on its own side: {p:?}");
        }
    }
}

/// The general-rung refusals are DIFFERENT decisions and each is named:
/// an axis-parallel plane at or past the inner equator (no two ovals —
/// `pt_spiric_two_ovals`'s refusing arm) and generic tilt (naming the
/// Villarceau bitangent case as deliberately unclassified). The axis
/// rows are lane choices, so a tilt in their band takes the definite
/// arm's lane and refuses as the generic tilt does; the gap row in band
/// escalates typed (F6).
#[test]
fn plane_torus_tilted_and_offset_route_to_rung_3() {
    use geom_brep::intersect::plane_torus_section;
    let tor = torus_y(0.75, 0.3);
    // Axis-parallel, exactly at the inner equator: the node.
    let off = Surface::Plane {
        frame: geom::Frame::new(Point3::new(1.45, 2.0, 3.0), Vec3::unit_x(), Vec3::unit_y()),
    };
    let err = plane_torus_section(&off, &tor, fixture_lever(1.0), band()).expect_err("node plane");
    let SectionError::RoutesToGeneralRung { pair, why } = err else {
        panic!("expected the routing refusal, got {err:?}");
    };
    assert_eq!(pair, "plane×torus");
    assert!(
        why.contains("inner equator"),
        "the refusal names the regime: {why}"
    );
    // Generic tilt — the Villarceau band's own angle family included.
    let n = Vec3::new(0.6, 0.8, 0.0);
    let tilted = Surface::Plane {
        frame: geom::Frame::new(Point3::new(1.0, 2.0, 3.0), n, Vec3::new(0.8, -0.6, 0.0)),
    };
    let err =
        plane_torus_section(&tilted, &tor, fixture_lever(1.0), band()).expect_err("tilted plane");
    let SectionError::RoutesToGeneralRung { why, .. } = err else {
        panic!("expected the routing refusal, got {err:?}");
    };
    assert!(
        why.contains("Villarceau"),
        "the tilt refusal names the deliberately unclassified case: {why}"
    );
    let generic = |what: &str, plane: &Surface<f64>| {
        let err = plane_torus_section(plane, &tor, fixture_lever(1.0), band())
            .expect_err("an in-band axis tilt is no closed form");
        let SectionError::RoutesToGeneralRung { why, .. } = err else {
            panic!("{what}: the generic tilt's routing refusal, got {err:?}");
        };
        assert!(why.contains("Villarceau"), "{what}: {why}");
    };
    // In band on `pt_axis_in_plane`: axis 3ε off in-plane (sine at
    // extent 1).
    let s = 3.0 * eps();
    let almost_in_plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0, 2.0, 3.0),
            Vec3::new((1.0 - s * s).sqrt(), s, 0.0),
            Vec3::unit_z(),
        ),
    };
    generic("pt_axis_in_plane in band", &almost_in_plane);
    // In-band on `pt_axis_plane_gap`: axis-parallel plane 3ε off
    // containing.
    let near_containing = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0 + s, 2.0, 3.0),
            Vec3::unit_x(),
            Vec3::unit_y(),
        ),
    };
    let err = plane_torus_section(&near_containing, &tor, fixture_lever(1.0), band())
        .expect_err("in-band containment gap must escalate");
    let SectionError::Escalated(diag) = err else {
        panic!("expected escalation, got {err:?}");
    };
    assert_eq!(diag.predicate, Some("pt_axis_plane_gap"));
    // In-band on `pt_axis_normal`: normal 3ε/R of a radian off the
    // axis (sine levered at R + r ⇒ margin 3ε·(1 + r/R)).
    let t = 3.0 * eps() / 0.75;
    let almost_normal = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0, 2.0, 3.0),
            Vec3::new(t, (1.0 - t * t).sqrt(), 0.0),
            Vec3::unit_z(),
        ),
    };
    generic("pt_axis_normal in band", &almost_normal);
}

/// The half of the ring convention `err` refused at, and whether it
/// refused in band (`None`) or decided (`Some(negative)`).
fn torus_refusal(err: &SectionError) -> (TorusConvention, Option<bool>) {
    let SectionError::DegenerateTorus(refusal) = err else {
        panic!("expected the ring-convention refusal, got {err:?}");
    };
    let decided = match refusal.standing() {
        TorusStanding::Ranked(_) => None,
        TorusStanding::InvalidInput(Refused::Zero(_)) => Some(false),
        TorusStanding::InvalidInput(Refused::Negative { .. }) => Some(true),
    };
    (refusal.convention, decided)
}

/// The ring guard: a spindle torus (`r > R`) and a horn (`r = R`)
/// refuse at the ring half, decided negative and zero, before any
/// classification; the in-band twin (`R − r` at 3ε) refuses at the same
/// half undecided, naming the half's predicate. Wrong-lane kinds refuse
/// typed, both sides.
#[test]
fn plane_torus_ring_guard_and_wrong_lane() {
    use geom_brep::intersect::plane_torus_section;
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_y(), Vec3::unit_x()),
    };
    for (what, tor, decided) in [
        ("spindle", torus_y(0.3, 0.75), Some(true)),
        ("horn", torus_y(0.3, 0.3), Some(false)),
        ("near horn", torus_y(0.3 + 3.0 * eps(), 0.3), None),
    ] {
        let err = plane_torus_section(&plane, &tor, fixture_lever(1.0), band()).expect_err(what);
        assert_eq!(
            torus_refusal(&err),
            (TorusConvention::Ring, decided),
            "{what}: {err:?}"
        );
    }
    let near_horn = torus_y(0.3 + 3.0 * eps(), 0.3);
    let err =
        plane_torus_section(&plane, &near_horn, fixture_lever(1.0), band()).expect_err("near horn");
    let SectionError::DegenerateTorus(refusal) = err else {
        panic!("expected the ring half undecided, got {err:?}");
    };
    let TorusStanding::Ranked(diag) = refusal.standing() else {
        panic!("expected the ring half undecided, got {refusal:?}");
    };
    assert_eq!(diag.predicate, Some("ring_torus_convention"));
    // Wrong-lane kinds refuse typed, both sides.
    let tor = torus_y(0.75, 0.3);
    for (a, b) in [(&tor, &tor), (&plane, &plane)] {
        let err = plane_torus_section(a, b, fixture_lever(1.0), band()).expect_err("wrong lane");
        assert!(matches!(err, SectionError::WrongLane { .. }));
    }
}

/// The ring convention `R > r > 0` is TWO inequalities, and the review
/// walked the three poses `R − r` alone waves through: a negative
/// minor radius (`r = −0.3` against `R = 0.75` has `R − r = 1.05`,
/// definitely Positive — the unguarded arm minted
/// `MeridianCircles { radius: −0.3 }`), a zero minor radius
/// (zero-radius meridian circles, and a spurious `TangentCircle` at
/// the cap), and a doubly-negative pair (`R = −0.75, r = −0.9`:
/// `R − r = 0.15` — the unguarded arm transposed the `±m` centres).
/// The tube half (`torus_tube_positive`, margin `r`, metres) refuses all
/// three before any classification, in every configuration; its
/// in-band twin refuses at the same half undecided, naming it.
#[test]
fn plane_torus_tube_guard_refuses_nonpositive_minor_radius() {
    use geom_brep::intersect::plane_torus_section;
    let meridian = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0, 2.0, 3.0),
            Vec3::new(0.6, 0.0, 0.8),
            Vec3::new(-0.8, 0.0, 0.6),
        ),
    };
    let cap = Surface::Plane {
        frame: geom::Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_y(), Vec3::unit_x()),
    };
    for (what, tor, plane, negative) in [
        ("r < 0, meridian pose", torus_y(0.75, -0.3), &meridian, true),
        ("r < 0, cap pose", torus_y(0.75, -0.3), &cap, true),
        ("r = 0, cap pose", torus_y(0.75, 0.0), &cap, false),
        ("R < 0 and r < 0", torus_y(-0.75, -0.9), &meridian, true),
    ] {
        let err = plane_torus_section(plane, &tor, fixture_lever(1.0), band()).expect_err(what);
        assert_eq!(
            torus_refusal(&err),
            (TorusConvention::Tube, Some(negative)),
            "{what}: {err:?}"
        );
    }
    // In-band twin: `r` at 3ε — neither a tube nor definitely not one.
    let err = plane_torus_section(
        &cap,
        &torus_y(0.75, 3.0 * eps()),
        fixture_lever(1.0),
        band(),
    )
    .expect_err("in-band tube radius must escalate");
    let SectionError::DegenerateTorus(refusal) = err else {
        panic!("expected the tube half undecided, got {err:?}");
    };
    let (TorusConvention::Tube, TorusStanding::Ranked(diag)) =
        (refusal.convention, refusal.standing())
    else {
        panic!("expected the tube half undecided, got {refusal:?}");
    };
    assert_eq!(diag.predicate, Some("torus_tube_positive"));
}

/// **The section ends each half of the ring convention in that half's
/// one lever, in band and decided alike** (D4 ¶1 (iv)), as tier 3 and
/// the Boolean's pierce do: no arm renders the whole escalation's
/// coincidence recourse, and none calls the torus corrupt, since the
/// section reads bodies no one validated (`topo::replace_face_offset`'s).
/// `route_pose` returns the same refusal rather than reading it as a
/// pose it does not serve.
#[test]
fn the_ring_guard_ends_each_half_in_its_lever() {
    use geom_brep::intersect::{plane_torus_section, route_pose};
    const TUBE: &str =
        "Recourse: reshape the torus so its tube is clearly thicker than the tolerance";
    const RING: &str = "Recourse: make the tube radius clearly smaller than the ring radius";
    let b = band();
    let (z, e) = (b.zero(), b.escalate());
    let mid = (z + e) / 2.0;
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_y(), Vec3::unit_x()),
    };
    let reach = Reach::fixture(Point3::new(1.0, 2.0, 3.0), 1.0);
    for (what, tor, half, lever) in [
        (
            "tube in band",
            torus_y(0.75, mid),
            TorusConvention::Tube,
            TUBE,
        ),
        (
            "tube at zero",
            torus_y(0.75, 0.5 * z),
            TorusConvention::Tube,
            TUBE,
        ),
        (
            "tube negative",
            torus_y(0.75, -0.3),
            TorusConvention::Tube,
            TUBE,
        ),
        (
            "ring in band",
            torus_y(0.3 + mid, 0.3),
            TorusConvention::Ring,
            RING,
        ),
        ("horn", torus_y(0.3, 0.3), TorusConvention::Ring, RING),
        ("spindle", torus_y(0.3, 0.75), TorusConvention::Ring, RING),
    ] {
        let err = plane_torus_section(&plane, &tor, fixture_lever(1.0), b).expect_err(what);
        assert_eq!(torus_refusal(&err).0, half, "{what}: {err:?}");
        let text = err.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.contains(lever)
                && !text.contains("corrupt")
                && !text.contains("ill-conditioned")
                && !text.contains(geom_core::COINCIDENCE_RECOURSE),
            "{what}: the half's lever and nothing else's: {text}"
        );
        let routed = route_pose(&plane, &tor, &reach, b).expect_err(what);
        assert_eq!(routed, err, "{what}: route_pose returns the arm's refusal");
    }
}

/// Every axis-normal fixture above sits at `h > 0`, which left the
/// station's SIGN unexercised: an `h.abs()` mutant at the centre
/// computation (`c + a·h`) survived the whole suite (R1). These are
/// the negative-station twins — a concentric cut and the tangency at
/// `h < 0` — pinning the common centre BELOW the torus centre, with
/// the residuals re-checked against the plane that actually cut.
#[test]
fn plane_torus_negative_station_pins_the_centre_sign() {
    use geom_brep::intersect::{PlaneTorusSection, plane_torus_section};
    let (big_r, r, h) = (0.75, 0.3, -0.18);
    let tor = torus_y(big_r, r);
    let plane_at = |h: f64| Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0, 2.0 + h, 3.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
        ),
    };
    let s = plane_torus_section(&plane_at(h), &tor, fixture_lever(1.0), band()).unwrap();
    let PlaneTorusSection::ConcentricCircles { c1, c2 } = s else {
        panic!("expected the concentric circles, got {s:?}");
    };
    let centre = Point3::new(1.0, 2.0 + h, 3.0);
    let w = (r * r - h * h).sqrt();
    for (which, c, want_r) in [("outer", &c1, big_r + w), ("inner", &c2, big_r - w)] {
        let Curve3::Circle(conic_k) = *c else {
            panic!("{which}: carrier is a circle");
        };
        let carrier_frame = conic_k.frame();
        let center = carrier_frame.origin();
        let radius = conic_k.radius();
        assert!((radius - want_r).abs() < 1e-15, "{which}: radius R ± w");
        assert!(
            (center - centre).norm() < 1e-15,
            "{which}: centre BELOW the torus centre — the station keeps its sign"
        );
        for k in 0..9 {
            let p = c.eval(0.7 * k as f64);
            assert!(
                implicit_residual(&plane_at(h), p).abs() < 1e-13,
                "{which}: plane residual at sample {k}"
            );
            assert!(
                implicit_residual(&tor, p).abs() < 1e-13,
                "{which}: torus residual at sample {k}"
            );
        }
    }
    // The tangency at `h = −r`: the tube's BOTTOM circle.
    let s = plane_torus_section(&plane_at(-r), &tor, fixture_lever(1.0), band()).unwrap();
    let PlaneTorusSection::TangentCircle(c) = s else {
        panic!("expected the tangency circle, got {s:?}");
    };
    let Curve3::Circle(conic_k) = c else {
        panic!("carrier is a circle");
    };
    let carrier_frame = conic_k.frame();
    let center = carrier_frame.origin();
    let radius = conic_k.radius();
    assert!((radius - big_r).abs() < 1e-15);
    assert!(
        (center - Point3::new(1.0, 2.0 - r, 3.0)).norm() < 1e-15,
        "the bottom tangency's centre keeps the station's sign"
    );
}

/// The two levered predicates at a lever arm ≠ 1 (R1: every
/// `intersect_table` call site passed `extent = 1`, so delevering
/// `Margin::levered(x, arm)` to `Margin::of(x)` survived the suite).
/// A raw sine of 3ε is IN BAND at lever 1 — both rows below sit there
/// deliberately, so a delevered mutant escalates exactly where the
/// levered predicate decides Zero and classifies.
#[test]
fn plane_torus_levers_are_live_at_non_unit_arms() {
    use geom_brep::intersect::{PlaneTorusSection, plane_torus_section};
    let s = 3.0 * eps();
    // `pt_axis_in_plane` at extent 0.01: levered margin 0.03ε ⇒ Zero,
    // and the meridian classification proceeds. Delevered, the raw 3ε
    // sine is in band and would escalate. (This row is also the lever
    // CONDITION's own pose — see the caveat at the decide site: the
    // minted circles here sit off their own plane by ~r·sinθ, which is
    // why no plane residual is asserted.)
    let tor = torus_y(0.75, 0.3);
    let almost_in_plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0, 2.0, 3.0),
            Vec3::new((1.0 - s * s).sqrt(), s, 0.0),
            Vec3::unit_z(),
        ),
    };
    let m = plane_torus_section(&almost_in_plane, &tor, fixture_lever(0.01), band()).unwrap();
    assert!(
        matches!(m, PlaneTorusSection::MeridianCircles { .. }),
        "extent 0.01 puts a 3ε sine inside Zero: got {m:?}"
    );
    // `pt_axis_normal` — its arm is `R + r`, not the extent — at
    // R + r = 0.25: levered margin 0.75ε ⇒ Zero, and the cap
    // classification proceeds.
    // Delevered, the raw 3ε sine would escalate.
    let small = torus_y(0.2, 0.05);
    let almost_normal = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0, 2.0, 3.0),
            Vec3::new(s, (1.0 - s * s).sqrt(), 0.0),
            Vec3::unit_z(),
        ),
    };
    let c = plane_torus_section(&almost_normal, &small, fixture_lever(1.0), band()).unwrap();
    assert!(
        matches!(c, PlaneTorusSection::ConcentricCircles { .. }),
        "R + r = 0.25 puts a 3ε sine inside Zero: got {c:?}"
    );
}

// ---------------------------------------------------------------------
// cone × cylinder (VERBS-C5ARMS PR-2)
// ---------------------------------------------------------------------

/// A cone whose axis is a generic unit direction, apex deliberately off
/// the origin. Half-angle `atan(4/3)` — `sin α = 0.8`, `cos α = 0.6`,
/// `cot α = 0.75` exactly in binary, so the station is exact and a
/// residual is the arm's own, not the fixture's.
fn cone_43(apex: Point3<f64>, axis: Vec3<f64>, u_ref: Vec3<f64>) -> Surface<f64> {
    Surface::Cone {
        frame: geom::Frame::new(apex, axis, u_ref),
        half_angle: (4.0_f64 / 3.0).atan(),
    }
}

/// The oblique frame both cone×cylinder rows are stated in: axis, seam
/// and apex all off the chart directions, so a form that only works on
/// an axis-aligned fixture cannot pass.
fn cc_frame() -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    let axis = Vec3::new(2.0, -1.0, 2.0).normalize();
    let u_ref = Vec3::new(1.0, 2.0, 0.0).normalize();
    // Re-orthogonalize the seam against the axis (the surface
    // convention), so `u_ref` is the frame's own datum.
    let u_ref = (u_ref - axis * u_ref.dot(axis)).normalize();
    (Point3::new(1.0, 2.0, 3.0), axis, u_ref)
}

/// **A cone stated with its seam off square to its axis serves its
/// circles in their planes.** The cone of [`cc_frame`] stated with its
/// `u_ref` leaning along the axis, and once with its axis 1.5 long, each
/// squared into its frame where it is stated: the coaxial cylinder's two
/// circles and the axis-normal plane's circle each carry the cone's own
/// frame, moved along its axis (its axis and seam bit for bit), and lie
/// on both surfaces. The cone's frame is square only as its squaring
/// leaves it, `ε / sin` at a near-axis seam
/// (`work/onehome/a-frame-squared-from-a-near-axis-seam-is-square-only-to-eps-over-sine.md`).
#[test]
fn a_cones_tilted_seam_serves_its_circles_in_their_planes() {
    use geom_brep::intersect::{ConeCylinderSection, cone_cylinder_section};
    let (apex, axis, u_ref) = cc_frame();
    let unit_cone = cone_43(apex, axis, u_ref);
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(apex, axis, u_ref),
        radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(apex + axis * 0.8, axis, u_ref),
    };
    let leaning = |tilt: f64| u_ref * (1.0 - tilt * tilt).sqrt() + axis * tilt;
    for (which, stored_axis, seam) in [
        ("tilt 1e-6", axis, leaning(1e-6)),
        ("tilt 0.9", axis, leaning(0.9)),
        ("tilt 0.995", axis, leaning(0.995)),
        ("tilt -0.999999", axis, leaning(-0.999_999)),
        ("axis 1.5 long, tilt 0.9", axis * 1.5, leaning(0.9)),
    ] {
        let cone = cone_43(apex, stored_axis, seam);
        let ConeCylinderSection::CoaxialCircles { c1, c2 } =
            cone_cylinder_section(&cone, &cyl, fixture_lever(1.0), band()).unwrap();
        let s = plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band()).unwrap();
        let PlaneConeSection::AxisNormalCircle(c3) = s else {
            panic!("{which}: the axis-normal circle, got {s:?}");
        };
        for (arm, c, other) in [
            ("cylinder c1", &c1, &cyl),
            ("cylinder c2", &c2, &cyl),
            ("plane", &c3, &plane),
        ] {
            let Curve3::Circle(the_circle @ geom::Circle { .. }) = *c else {
                panic!("{which}, {arm}: carrier is a circle");
            };
            let frame = the_circle.frame();
            let Surface::Cone {
                frame: cone_frame, ..
            } = cone
            else {
                panic!("{which}: the fixture is a cone");
            };
            let bits = |v: Vec3<f64>| [v.x, v.y, v.z].map(f64::to_bits);
            assert_eq!(
                (bits(frame.axis()), bits(frame.u_ref())),
                (bits(cone_frame.axis()), bits(cone_frame.u_ref())),
                "{which}, {arm}: the circle carries the cone's own frame"
            );
            for k in 0..17 {
                let p = c.eval(0.37 * k as f64);
                assert!(
                    implicit_residual(&unit_cone, p).abs() < 1e-13
                        && implicit_residual(other, p).abs() < 1e-13,
                    "{which}, {arm}: sample {k} stands {:e} off the cone, {:e} off its partner",
                    implicit_residual(&unit_cone, p),
                    implicit_residual(other, p)
                );
            }
        }
    }
}

/// **The closed form.** A COAXIAL cylinder cuts each nappe in one exact
/// circle: radius the CYLINDER's `R`, centres `apex ± a·R·cot α`,
/// carrier axis the cone's axis, `u_ref` the cone's seam squared to it.
/// The residual is identically zero in ℝ against BOTH surfaces, and `c1`
/// and `c2` sit on OPPOSITE nappes — which is the assertion a flipped
/// station sign or a single-nappe form fails, since both centres are
/// on the cone either way and the residual alone cannot see it.
#[test]
fn cone_cylinder_coaxial_cut_is_two_exact_circles_zero_residual() {
    use geom_brep::intersect::{ConeCylinderSection, cone_cylinder_section};
    let (apex, axis, u_ref) = cc_frame();
    let cone = cone_43(apex, axis, u_ref);
    let big_r = 0.5;
    // The cylinder's own origin is slid ALONG the shared axis and its
    // seam is unrelated to the cone's: neither may reach the answer.
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(apex + axis * 1.7, axis, axis.cross(u_ref)),
        radius: geom::Radius::fixture(big_r, geom_core::Tol::witness()),
    };
    let s = cone_cylinder_section(&cone, &cyl, fixture_lever(1.0), band()).unwrap();
    // `CoaxialCircles` is the arm's only live variant, so this pattern
    // is irrefutable — the classification's other outcomes are typed
    // ERRORS, not variants, and the refusal rows below are where they
    // are pinned.
    let ConeCylinderSection::CoaxialCircles { c1, c2 } = s;
    let station = big_r * 0.75;
    for (which, c, sign) in [("c1", &c1, 1.0), ("c2", &c2, -1.0)] {
        let Curve3::Circle(conic_k) = *c else {
            panic!("{which}: carrier is a circle");
        };
        let (center, c_axis, c_u) = (
            conic_k.frame().origin(),
            conic_k.frame().axis(),
            conic_k.frame().u_ref(),
        );
        let radius = conic_k.radius();
        assert!(
            (radius - big_r).abs() < 1e-15,
            "{which}: the cylinder's own radius"
        );
        assert!(
            (center - (apex + axis * (sign * station))).norm() < 1e-15,
            "{which}: centre at apex ± a·R·cot α"
        );
        assert!(
            c_axis.dot(axis) > 0.999_999_999,
            "{which}: axis is the cone's"
        );
        assert!(
            c_u.dot(u_ref) > 0.999_999_999,
            "{which}: u_ref is the cone's"
        );
        // The nappe: `v = (p − apex)·a / cos α` is positive on the
        // opening nappe and negative on its mirror.
        assert!(
            (center - apex).dot(axis) * sign > 0.0,
            "{which}: on the nappe its own sign names"
        );
        for k in 0..17 {
            let p = c.eval(0.37 * k as f64);
            assert!(
                implicit_residual(&cone, p).abs() < 1e-13,
                "{which}: cone residual at sample {k}"
            );
            assert!(
                implicit_residual(&cyl, p).abs() < 1e-13,
                "{which}: cylinder residual at sample {k}"
            );
        }
    }
}

/// The two general-rung refusals are DIFFERENT decisions and both are
/// named: a cylinder tilted off the axis, and one parallel to it but
/// OFFSET. The in-band twins of both routing trileans escalate typed
/// (F6), each naming its own predicate. An ANTIPARALLEL coaxial
/// cylinder is the same configuration read backwards and still cuts.
#[test]
fn cone_cylinder_tilted_and_offset_route_to_rung_3() {
    use geom_brep::intersect::{ConeCylinderSection, cone_cylinder_section};
    let (apex, axis, u_ref) = cc_frame();
    let cone = cone_43(apex, axis, u_ref);
    let cyl_at = |origin: Point3<f64>, b: Vec3<f64>| Surface::Cylinder {
        frame: geom::Frame::new(origin, b, (u_ref - b * u_ref.dot(b)).normalize()),
        radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
    };
    // Tilted: 0.3 rad off the shared axis.
    let tilted = cyl_at(
        apex,
        (axis * 0.3_f64.cos() + u_ref * 0.3_f64.sin()).normalize(),
    );
    let err = cone_cylinder_section(&cone, &tilted, fixture_lever(1.0), band())
        .expect_err("tilted cylinder");
    let SectionError::RoutesToGeneralRung { pair, why } = err else {
        panic!("expected the routing refusal, got {err:?}");
    };
    assert_eq!(pair, "cone×cylinder");
    assert!(
        why.contains("tilted"),
        "the tilt refusal names the pose: {why}"
    );
    refusal_is_grounded(why, "cone×cylinder tilted");
    // Parallel but 0.1 m off the axis.
    let off = cyl_at(apex + u_ref * 0.1, axis);
    let err = cone_cylinder_section(&cone, &off, fixture_lever(1.0), band())
        .expect_err("offset cylinder");
    let SectionError::RoutesToGeneralRung { why, .. } = err else {
        panic!("expected the routing refusal, got {err:?}");
    };
    assert!(
        why.contains("OFF it"),
        "the offset refusal names the pose: {why}"
    );
    refusal_is_grounded(why, "cone×cylinder parallel-offset");
    // Antiparallel and coaxial: the same configuration, and it cuts.
    let anti = cyl_at(apex - axis * 2.0, axis * -1.0);
    let ConeCylinderSection::CoaxialCircles { c1, .. } =
        cone_cylinder_section(&cone, &anti, fixture_lever(1.0), band())
            .expect("an antiparallel coaxial cylinder still cuts");
    let Curve3::Circle(the_circle @ geom::Circle { .. }) = c1 else {
        panic!("carrier is a circle");
    };
    let frame = the_circle.frame();
    let (center, c_axis) = (frame.origin(), frame.axis());
    assert!(
        (center - (apex + axis * 0.375)).norm() < 1e-15,
        "the cone's own nappe convention decides c1, not the cylinder's axis sign"
    );
    // The CARRIER's axis is the cone's too. On every other fixture the
    // two agree and this says nothing; here they are opposed, so a
    // carrier minted from the cylinder's `b` fails exactly here.
    assert!(
        c_axis.dot(axis) > 0.999_999_999,
        "the carrier axis is the CONE's, not the cylinder's: {c_axis:?}"
    );
    // In-band on `coc_axes_parallel`: 3ε of a radian off parallel,
    // levered at extent 1.
    let t = 3.0 * eps();
    let almost = cyl_at(apex, (axis * (1.0 - t * t).sqrt() + u_ref * t).normalize());
    let err = cone_cylinder_section(&cone, &almost, fixture_lever(1.0), band())
        .expect_err("in-band axis angle must escalate");
    let SectionError::Escalated(diag) = err else {
        panic!("expected escalation, got {err:?}");
    };
    assert_eq!(diag.predicate, Some("coc_axes_parallel"));
    // In-band on `coc_coaxial`: parallel, 3ε off the axis.
    let near = cyl_at(apex + u_ref * (3.0 * eps()), axis);
    let err = cone_cylinder_section(&cone, &near, fixture_lever(1.0), band())
        .expect_err("in-band axis distance must escalate");
    let SectionError::Escalated(diag) = err else {
        panic!("expected escalation, got {err:?}");
    };
    assert_eq!(diag.predicate, Some("coc_coaxial"));
}

/// The convention guards, each its OWN question: a half-angle closing
/// onto the axis
/// (`sin α`, which the station divides by), and one opening to a right
/// angle (`cos α` — a plane through the apex, not a cone). Every
/// in-band twin escalates naming its predicate, and wrong-lane kinds
/// refuse typed on both sides. The cylinder's radius is no guard of the
/// arm's: its witness's mint refuses a radius decided zero or negative,
/// or in the band, so none reaches it.
#[test]
fn cone_cylinder_convention_guards_and_wrong_lane() {
    use geom_brep::intersect::cone_cylinder_section;
    let (apex, axis, u_ref) = cc_frame();
    let cone = cone_43(apex, axis, u_ref);
    let cyl_r = |radius: f64| Surface::Cylinder {
        frame: geom::Frame::new(apex, axis, axis.cross(u_ref)),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    };
    let cone_at = |half_angle: f64| Surface::Cone {
        frame: geom::Frame::new(apex, axis, u_ref),
        half_angle,
    };
    use geom_core::Sign;
    assert_eq!(surf::unminted(0.0), Ok(Sign::Zero), "zero radius");
    assert_eq!(surf::unminted(-0.5), Ok(Sign::Negative), "negative radius");
    assert_eq!(
        surf::unminted(3.0 * eps())
            .expect_err("a radius in the band is undecided")
            .predicate,
        Some("surface_radius_positive"),
        "the in-band radius"
    );
    // A half-angle decided `Zero` at its convention's edge stands at the
    // band.
    for (what, cone, cyl, at_the_band) in [
        ("closed half-angle", &cone_at(0.0), cyl_r(0.5), true),
        (
            "right half-angle",
            &cone_at(core::f64::consts::FRAC_PI_2),
            cyl_r(0.5),
            true,
        ),
        // Decided negative: outside the convention, never at its edge.
        (
            "half-angle past a right angle",
            &cone_at(2.0),
            cyl_r(0.5),
            false,
        ),
    ] {
        let err = cone_cylinder_section(cone, &cyl, fixture_lever(1.0), band()).expect_err(what);
        assert!(
            if at_the_band {
                matches!(err, SectionError::ConeAtTheBand { .. })
            } else {
                matches!(err, SectionError::DegenerateOperand { .. })
            },
            "{what}: got {err:?}"
        );
    }
    // The in-band twins, one per guard.
    let s = 3.0 * eps();
    for (what, cone, cyl, predicate) in [
        (
            "aperture sin",
            &cone_at(s.asin()),
            cyl_r(0.5),
            "coc_aperture_sin",
        ),
        (
            "aperture cos",
            &cone_at(s.acos()),
            cyl_r(0.5),
            "coc_aperture_cos",
        ),
    ] {
        let err = cone_cylinder_section(cone, &cyl, fixture_lever(1.0), band())
            .expect_err("an in-band guard must escalate");
        // The aperture guards escalate untyped
        // (`work/sect/section-arm-guards-escalate-untyped-and-certify-reads-the-dihedral-arm-as-transversality.md`).
        let SectionError::Escalated(diag) = err else {
            panic!("{what}: expected its escalation, got {err:?}");
        };
        assert_eq!(diag.predicate, Some(predicate), "{what}");
    }
    // Wrong-lane kinds refuse typed, both sides (the cylinder-first
    // spelling is a caller bug, not a symmetric alternative).
    let cyl = cyl_r(0.5);
    // The message has to say WHICH SEAT was wrong — a single
    // "cone×cylinder" string leaves a caller who swapped its arguments
    // to guess, and the cylinder-first spelling is exactly the bug this
    // arm's asymmetry invites.
    for (a, b, want) in [
        (&cyl, &cyl, "cone first"),
        (&cyl, &cone, "cone first"),
        (&cone, &cone, "cylinder second"),
        (&cone, &plane_xy(), "cylinder second"),
    ] {
        let err = cone_cylinder_section(a, b, fixture_lever(1.0), band()).expect_err("wrong lane");
        let SectionError::WrongLane { expected } = err else {
            panic!("expected the wrong-lane refusal, got {err:?}");
        };
        assert!(
            expected.contains(want),
            "the wrong-lane text names which seat: want {want:?}, got {expected:?}"
        );
    }
}

/// A plane, for the wrong-lane row's second-operand seat.
fn plane_xy() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// **The parallel lever is live.** `coc_axes_parallel` meters a
/// SINE at the operand extent, so the same pose reads differently at a
/// different extent — a bare `Margin::of` on the sine would make both
/// calls agree and this row is what would fail.
#[test]
fn cone_cylinder_parallel_lever_is_live_at_a_non_unit_arm() {
    use geom_brep::intersect::{ConeCylinderSection, cone_cylinder_section};
    let (apex, axis, u_ref) = cc_frame();
    let cone = cone_43(apex, axis, u_ref);
    // 3ε of a radian off parallel: in-band at extent 1 (levered
    // margin 3ε), definitely tilted at extent 100 (300ε).
    let t = 3.0 * eps();
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(
            apex,
            (axis * (1.0 - t * t).sqrt() + u_ref * t).normalize(),
            axis.cross(u_ref),
        ),
        radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
    };
    let err = cone_cylinder_section(&cone, &cyl, fixture_lever(100.0), band())
        .expect_err("tilted at extent 100");
    assert!(
        matches!(err, SectionError::RoutesToGeneralRung { .. }),
        "the large arm reads the same sine as definite: got {err:?}"
    );
    // The SAME pose at extent 0.01 levers to 0.03ε, which is Zero: the
    // arm reads it as coaxial and mints, and the circles it mints are
    // the exact ones — a lever that changed the verdict without
    // changing the construction would pass the line above and fail
    // here. The radius shrinks with the extent because the station
    // `R·cot α` has to stay inside it; that is `coc_station_reach`
    // doing its job, and the row below is where IT is pinned.
    let small = Surface::Cylinder {
        frame: geom::Frame::new(
            apex,
            (axis * (1.0 - t * t).sqrt() + u_ref * t).normalize(),
            axis.cross(u_ref),
        ),
        radius: geom::Radius::fixture(0.002, geom_core::Tol::witness()),
    };
    let ConeCylinderSection::CoaxialCircles { c1, c2 } =
        cone_cylinder_section(&cone, &small, fixture_lever(0.01), band())
            .expect("the small arm reads the same sine as Zero");
    for c in [&c1, &c2] {
        let Curve3::Circle(conic_k) = *c else {
            panic!("carrier is a circle");
        };
        let radius = conic_k.radius();
        assert!((radius - 0.002).abs() < 1e-15, "the cylinder's own radius");
    }
}

/// **The lever is LINEAR in the extent, not quadratic.** The row above
/// shows the lever is live; this one shows it is the right lever. One
/// pose, `30ε` of a radian off parallel: definite at `extent = 1`
/// (`30ε ≥ Kε`) and in-band at `extent = 0.1` (`3ε`). Under an
/// `extent²` lever the second call reads `0.3ε` — Zero — and mints
/// instead of escalating, which is what this row catches.
#[test]
fn cone_cylinder_parallel_lever_is_linear_in_the_extent() {
    use geom_brep::intersect::cone_cylinder_section;
    let (apex, axis, u_ref) = cc_frame();
    let cone = cone_43(apex, axis, u_ref);
    let t = 30.0 * eps();
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(
            apex,
            (axis * (1.0 - t * t).sqrt() + u_ref * t).normalize(),
            axis.cross(u_ref),
        ),
        radius: geom::Radius::fixture(0.002, geom_core::Tol::witness()),
    };
    let err = cone_cylinder_section(&cone, &cyl, fixture_lever(1.0), band())
        .expect_err("definite at extent 1");
    assert!(
        matches!(err, SectionError::RoutesToGeneralRung { .. }),
        "30ε at extent 1 is definitely tilted: got {err:?}"
    );
    let err = cone_cylinder_section(&cone, &cyl, fixture_lever(0.1), band())
        .expect_err("in-band at extent 0.1");
    let SectionError::Escalated(diag) = err else {
        panic!("30ε at extent 0.1 levers to 3ε and must escalate, got {err:?}");
    };
    assert_eq!(diag.predicate, Some("coc_axes_parallel"));
}

/// **The aperture guard's lever is live too.** `sin α = 30ε` is a
/// definite length at `extent = 1` and an in-band one at
/// `extent = 0.1`; an unlevered `Margin::of(sin α)` reads the same
/// value twice and never escalates. The station guard cannot stand in
/// for this row: it fires later, and the pose here is refused by the
/// aperture clause first.
#[test]
fn cone_cylinder_aperture_guard_is_levered() {
    use geom_brep::intersect::cone_cylinder_section;
    let (apex, axis, u_ref) = cc_frame();
    let cone = Surface::Cone {
        frame: geom::Frame::new(apex, axis, u_ref),
        half_angle: (30.0 * eps()).asin(),
    };
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(apex, axis, axis.cross(u_ref)),
        radius: geom::Radius::fixture(0.002, geom_core::Tol::witness()),
    };
    let err = cone_cylinder_section(&cone, &cyl, fixture_lever(0.1), band())
        .expect_err("the in-band aperture must escalate");
    let SectionError::Escalated(diag) = err else {
        panic!("expected the aperture escalation, got {err:?}");
    };
    assert_eq!(diag.predicate, Some("coc_aperture_sin"));
}

/// **The admission criterion is the STATION, and this is the table it
/// was written for.** `coc_station_reach` refuses a section circle the
/// caller's own metered reach does not cover, because the mint's
/// absolute error is carried by `R·cot α` and diverges as the
/// half-angle closes — while an angular guard levered at `extent`
/// LOOSENS as the operand grows, so metering the aperture alone lets a
/// BIGGER operand admit a WORSE mint.
///
/// Row 2 is the measured falsifier: at `ε = 1e-9` the aperture clause
/// reads `sin α · extent = 30ε`, definitely positive, and the arm used
/// to return `Ok` with both circles ~1.7e9 m from the apex — points off
/// BOTH operands, under a doc that says "zero residual by
/// construction".
#[test]
fn cone_cylinder_station_reach_is_the_admission_criterion() {
    use geom_brep::intersect::{ConeCylinderSection, cone_cylinder_section};
    let (apex, axis, u_ref) = cc_frame();
    let cyl_r = |radius: f64| Surface::Cylinder {
        frame: geom::Frame::new(apex, axis, axis.cross(u_ref)),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    };
    let cone_at = |half_angle: f64| Surface::Cone {
        frame: geom::Frame::new(apex, axis, u_ref),
        half_angle,
    };
    // Row 1: the well-posed pose. Station 0.375 inside extent 1.
    let ConeCylinderSection::CoaxialCircles { c1, .. } = cone_cylinder_section(
        &cone_43(apex, axis, u_ref),
        &cyl_r(0.5),
        fixture_lever(1.0),
        band(),
    )
    .expect("a station well inside the reach mints");
    let Curve3::Circle(the_circle @ geom::Circle { .. }) = c1 else {
        panic!("carrier is a circle");
    };
    let frame = the_circle.frame();
    let center = frame.origin();
    assert!(
        (center - (apex + axis * 0.375)).norm() < 1e-15,
        "row 1's station"
    );
    // Row 2: R1's falsifier, robustly spelled — a half-angle whose
    // levered aperture margin is definitely positive at this extent
    // (30ε) and whose station is 1.7e9 m.
    let err = cone_cylinder_section(
        &cone_at((0.3 * eps()).asin()),
        &cyl_r(0.5),
        fixture_lever(100.0),
        band(),
    )
    .expect_err("a station beyond the reach must refuse");
    let SectionError::BeyondOperandExtent { what } = err else {
        panic!("expected the extent refusal, got {err:?}");
    };
    assert!(
        what.contains("R·cot α"),
        "the refusal names the station: {what}"
    );
    // Row 2b: R1's literal row, α = 1e-10 at extent 100. Its aperture
    // margin sits exactly on the escalation boundary, so WHICH door
    // refuses is a boundary detail; that it refuses is not.
    assert!(
        cone_cylinder_section(&cone_at(1e-10), &cyl_r(0.5), fixture_lever(100.0), band()).is_err(),
        "α = 1e-10 at extent 100 must not mint"
    );
    // Row 3: the in-band twin — a station 3ε short of the reach.
    let alpha = (4.0_f64 / 3.0).atan();
    let station = |r: f64| r * (alpha.cos() / alpha.sin());
    let r_at = |want_station: f64| want_station * (alpha.sin() / alpha.cos());
    let r = r_at(1.0 - 3.0 * eps());
    assert!((station(r) - (1.0 - 3.0 * eps())).abs() < 1e-14);
    let err = cone_cylinder_section(&cone_at(alpha), &cyl_r(r), fixture_lever(1.0), band())
        .expect_err("a station 3ε inside the reach is in-band");
    let SectionError::Escalated(diag) = err else {
        panic!("expected the station escalation, got {err:?}");
    };
    assert_eq!(diag.predicate, Some("coc_station_reach"));
}

/// **A coaxial torus crosses a cone in circles that lie on both**
/// (`cone_torus_section`): the five-wall sleeve's cone wall and the torus
/// whose top parallel it passes through, a transverse cut, and a torus
/// whose tube clears the cone, which misses. Each crossing circle's points
/// read zero against both implicit forms.
#[test]
fn a_coaxial_cone_torus_section_is_circles_on_both() {
    use geom_brep::intersect::cone_torus_section;
    let axis = Vec3::new(0.0, 1.0, 0.0);
    let u_ref = Vec3::new(1.0, 0.0, 0.0);
    let cone: Surface<f64> = Surface::Cone {
        frame: geom::Frame::new(Point3::new(0.0, -0.65625, 0.0), axis, u_ref),
        half_angle: (1.0_f64 / 6.0).atan(),
    };
    let torus = |major: f64, minor: f64| Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.0, 0.109375, 0.0), axis, u_ref),
        major_radius: major,
        minor_radius: minor,
    };
    let crossed = torus(0.140625, 0.078125);
    let s = cone_torus_section(&cone, &crossed, fixture_lever(1.0), band())
        .expect("the coaxial pose classifies");
    assert!(s.tangent.is_empty(), "a transverse cut: {s:?}");
    assert_eq!(
        s.crossing.len(),
        2,
        "the tube crosses one nappe twice: {s:?}"
    );
    for c in &s.crossing {
        let Curve3::Circle(circle) = c else {
            panic!("a coaxial section is circles: {c:?}");
        };
        for t in [0.0, 1.3, 2.9, 4.4] {
            let p = c.eval(t);
            for (what, surface) in [("cone", &cone), ("torus", &crossed)] {
                assert!(
                    implicit_residual(surface, p).abs() < 1e-12,
                    "{what} at t = {t} on the circle of radius {}",
                    circle.radius()
                );
            }
        }
    }
    let top = s.crossing.iter().filter_map(|c| c.as_circle()).any(|c| {
        (c.radius() - 0.140625).abs() < 1e-12 && (c.frame().origin().y - 0.1875).abs() < 1e-12
    });
    assert!(top, "the torus's top parallel is one of them: {s:?}");
    let missed = cone_torus_section(&cone, &torus(0.6, 0.05), fixture_lever(1.0), band())
        .expect("the coaxial pose classifies");
    assert!(
        missed.crossing.is_empty() && missed.tangent.is_empty(),
        "{missed:?}"
    );
}

/// **A torus off the cone's axis routes to the general rung**: the
/// closed form holds only the coaxial pose, and the general rung's door
/// is `ssi::cone_torus_ssi`.
#[test]
fn an_off_axis_cone_torus_routes_to_the_general_rung() {
    use geom_brep::intersect::cone_torus_section;
    let axis = Vec3::new(0.0, 1.0, 0.0);
    let u_ref = Vec3::new(1.0, 0.0, 0.0);
    let cone: Surface<f64> = Surface::Cone {
        frame: geom::Frame::new(Point3::new(0.0, -0.65625, 0.0), axis, u_ref),
        half_angle: (1.0_f64 / 6.0).atan(),
    };
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.01, 0.109375, 0.0), axis, u_ref),
        major_radius: 0.140625,
        minor_radius: 0.078125,
    };
    let refused = cone_torus_section(&cone, &torus, fixture_lever(1.0), band());
    assert!(
        matches!(
            refused,
            Err(SectionError::RoutesToGeneralRung {
                pair: "cone×torus",
                ..
            })
        ),
        "{refused:?}"
    );
}

/// **The coaxial tangent circle is built only where the pose reads
/// tangent** (`geom_brep::coaxial_tangent_circle`): a sphere of the
/// cylinder's radius on its axis touches it along its equator, which lies
/// on both; a larger coaxial sphere crosses it, and has no tangent circle
/// (the mutant that drops the cylinder × sphere pose's `Zero`-wall guard,
/// `cs_anywall`, answers one). The same for a sphere touching a coaxial
/// torus's tube from inside, and one crossing it (`st_anytube`).
#[test]
fn a_coaxial_tangent_circle_is_built_only_where_the_pose_reads_tangent() {
    use geom_brep::coaxial_tangent_circle;
    let axis = Vec3::new(0.0, 0.0, 1.0);
    let u_ref = Vec3::new(1.0, 0.0, 0.0);
    let sphere = |radius: f64| Surface::Sphere {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.5), axis, u_ref),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    };
    let cylinder: Surface<f64> = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, u_ref),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let on_both = |c: &Curve3<f64>, a: &Surface<f64>, b: &Surface<f64>| {
        for t in [0.0, 1.1, 2.7, 4.9] {
            let p = c.eval(t);
            assert!(
                implicit_residual(a, p).abs() < 1e-12 && implicit_residual(b, p).abs() < 1e-12,
                "the tangent circle lies on both at t = {t}: {c:?}"
            );
        }
    };
    let touching = coaxial_tangent_circle(&cylinder, &sphere(1.0), fixture_lever(1.0), band())
        .expect("the coaxial pose classifies")
        .expect("a sphere of the cylinder's radius touches it along its equator");
    on_both(&touching, &cylinder, &sphere(1.0));
    let crossing = coaxial_tangent_circle(&cylinder, &sphere(1.5), fixture_lever(1.0), band())
        .expect("the coaxial pose classifies");
    assert!(
        crossing.is_none(),
        "a larger coaxial sphere crosses the cylinder: no tangent circle, {crossing:?}"
    );
    let torus: Surface<f64> = Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.5), axis, u_ref),
        major_radius: 3.0,
        minor_radius: 1.0,
    };
    let inside = coaxial_tangent_circle(&sphere(2.0), &torus, fixture_lever(4.0), band())
        .expect("the coaxial pose classifies")
        .expect("a sphere of radius R − r touches the tube from inside along one parallel");
    on_both(&inside, &sphere(2.0), &torus);
    let through = coaxial_tangent_circle(&sphere(2.5), &torus, fixture_lever(4.0), band())
        .expect("the coaxial pose classifies");
    assert!(
        through.is_none(),
        "a sphere crossing the tube has no tangent parallel: {through:?}"
    );
    // A plane on the tube's top touches it along its crown circle. A tilt
    // in the band of `pt_axis_normal` leaves that tangency undecided, so
    // the tangent reader escalates where the section's lane choice would
    // route to the general rung.
    let cap = |s: f64| Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 1.5),
            Vec3::new(s, 0.0, (1.0 - s * s).sqrt()),
            Vec3::unit_y(),
        ),
    };
    let crown = coaxial_tangent_circle(&cap(0.0), &torus, fixture_lever(4.0), band())
        .expect("the square pose classifies")
        .expect("a plane on the tube's top touches it along a circle");
    on_both(&crown, &cap(0.0), &torus);
    let tilted = cap(0.5 * eps());
    let got = coaxial_tangent_circle(&tilted, &torus, fixture_lever(4.0), band());
    assert!(
        matches!(&got, Err(SectionError::Escalated(d)) if d.predicate == Some("pt_axis_normal")),
        "an in-band tilt leaves the tangency undecided: {got:?}"
    );
    assert!(
        matches!(
            geom_brep::intersect::plane_torus_section(&tilted, &torus, fixture_lever(4.0), band()),
            Err(SectionError::RoutesToGeneralRung { .. })
        ),
        "the section itself takes the general lane"
    );
}

/// **The coaxial cone × sphere section keeps only what the pose reads**
/// (`geom_brep::intersect::cone_sphere_section`): a sphere through the
/// cone's apex lists the one circle away from it, and the apex root (a
/// point) none (`kos_apexkeep`, the mutant that keeps the apex station,
/// lists two); a sphere whose centre stands off the axis routes to the
/// general rung (`kos_coaxany`, the mutant that reads any pose coaxial,
/// builds circles).
#[test]
fn a_coaxial_cone_sphere_section_lists_no_apex_and_no_off_axis_pose() {
    use geom_brep::intersect::{ConeSphereSection, cone_sphere_section};
    let axis = Vec3::new(0.0, 0.0, 1.0);
    let u_ref = Vec3::new(1.0, 0.0, 0.0);
    let cone: Surface<f64> = Surface::Cone {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, u_ref),
        half_angle: core::f64::consts::FRAC_PI_4,
    };
    let sphere = |x: f64| Surface::Sphere {
        frame: geom::Frame::new(Point3::new(x, 0.0, 1.0), axis, u_ref),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let through_apex = cone_sphere_section(&cone, &sphere(0.0), fixture_lever(2.0), band())
        .expect("the coaxial pose classifies");
    let ConeSphereSection::CoaxialCircles(circles) = through_apex else {
        panic!("a sphere through the apex crosses the cone: {through_apex:?}");
    };
    assert_eq!(
        circles.len(),
        1,
        "the apex root is a point and lists no circle: {circles:?}"
    );
    for t in [0.0, 2.0, 4.0] {
        let p = circles[0].eval(t);
        assert!(
            implicit_residual(&cone, p).abs() < 1e-12
                && implicit_residual(&sphere(0.0), p).abs() < 1e-12,
            "the circle lies on both: {p:?}"
        );
    }
    let off_axis = cone_sphere_section(&cone, &sphere(0.01), fixture_lever(2.0), band());
    assert!(
        matches!(
            off_axis,
            Err(SectionError::RoutesToGeneralRung {
                pair: "cone×sphere",
                ..
            })
        ),
        "a sphere off the cone's axis routes to the general rung: {off_axis:?}"
    );
}
