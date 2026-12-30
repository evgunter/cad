//! **R1 review probes for VERBS-GERMARMS PR-1** (the curved pierce
//! ring lane). Lane-private, blinded; these rows are falsification
//! attempts on the PR body's load-bearing claims, not acceptance.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use sweep::ExtrudeSide;

use crate::common::approx::band;
use geom_brep::{EntersMaterial, OutwardNormal, enters_material, implicit_residual};
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::test_support::{brick, finished};
use sweep::{Extrusion, extrude};
use topo::{AtRestBody, BooleanError};

fn cyl(cx: f64, cy: f64, r: f64, z0: f64, z1: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let lp = profile::circle(Point2::new(cx, cy), r, tol).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    let profile = Profile::new(plane, vec![lp.into()]).validate(tol).unwrap();
    let cyl = extrude(
        &profile,
        Extrusion::straight(z1 - z0, ExtrudeSide::Along),
        tol,
    )
    .unwrap()
    .body;
    finished("the cylinder", cyl, tol)
}

/// **PROBE 1 — the tangency finding, re-derived from the surfaces
/// rather than from the fold's printout.**
///
/// A's seam ruling in the steinmetz fixture is `x = −1, y = 0`,
/// `z ∈ [−2, 2]`; B's wall is the unit cylinder about the y axis,
/// `x² + z² = 1`. The residual along the seam is therefore `z²/2` —
/// non-negative everywhere, zero at exactly one interior point. That is
/// a TANGENCY, not a crossing, and the PR's claim that the ring lane
/// must not move this row stands on it.
#[test]
fn r1_the_steinmetz_seam_residual_is_a_nonnegative_parabola() {
    let b_wall = geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    for k in -20i32..=20 {
        let z = f64::from(k) * 0.1;
        let r = implicit_residual(&b_wall, Point3::new(-1.0, 0.0, z));
        assert!((r - z * z / 2.0).abs() < 1e-15, "z={z}: {r}");
        assert!(r >= 0.0, "the seam dips through the wall at z={z}");
    }
    // Exactly zero at the section's singular point, and the two section
    // ellipses (y = ±z) do cross there.
    assert_eq!(implicit_residual(&b_wall, Point3::new(-1.0, 0.0, 0.0)), 0.0);

    // The fold's own arithmetic (reduce.rs, the (Positive, Positive)
    // arm), reproduced: f2 = (|d|² − (d·axis)²)/r, q = f2·Δt², m = the
    // endpoint gap, charge = max(0, q/2 − m)/4.
    let dir = Vec3::new(0.0, 0.0, 1.0);
    let axis = Vec3::new(0.0, -1.0, 0.0);
    let f2 = (dir.norm_squared() - dir.dot(axis).powi(2)) / 1.0;
    let q = f2 * 4.0f64.powi(2);
    let r_u = implicit_residual(&b_wall, Point3::new(-1.0, 0.0, -2.0));
    let r_v = implicit_residual(&b_wall, Point3::new(-1.0, 0.0, 2.0));
    let m = (r_v - r_u).abs();
    let charge = (q * 0.5 - m).max(0.0) * 0.25;
    assert_eq!((f2, q, m, charge), (1.0, 16.0, 0.0, 2.0));
    // m = 0 ⇒ the charge IS the true dip (chord 2, true minimum 0), so
    // the bound is exact and the zero it reports is the geometry's.
    assert_eq!(charge, r_u.min(r_v) - 0.0);
    assert_eq!(r_u.min(r_v) - charge, 0.0);

    // The 45°-spun control: the same fold, a definite crossing, and the
    // bound is exact there too (true minimum −0.25).
    let c = (PI / 4.0).cos();
    let spun = Point3::new(-c, -c, 0.0);
    let r_u = implicit_residual(&b_wall, Point3::new(spun.x, spun.y, -2.0));
    let charge = (q * 0.5 - 0.0).max(0.0) * 0.25;
    assert!((r_u - 1.75).abs() < 1e-15, "{r_u}");
    // The bound is exact here too: it equals the TRUE minimum, to float
    // noise. (The PR quotes −0.25000000000000044 off the real body; the
    // ideal point gives −0.24999999999999994. Both are that same −0.25,
    // and the PR's exactness claim survives either reading.)
    let truth = implicit_residual(&b_wall, spun);
    assert!((truth + 0.25).abs() < 1e-15, "{truth}");
    assert!(((r_u - charge) - truth).abs() < 1e-15, "{}", r_u - charge);
}

/// **PROBE 2 — the missing second-order charge (GERMARMS spec item 3).**
///
/// `side_code` decides a sector bound against the pierced face's
/// TANGENT plane at `p`, with no curvature term anywhere in
/// `geom_brep::EntersRead::Enters` (its margin is `d̂·n̂ · arm`). On a HOLE wall — the
/// material OUTSIDE the cylinder, so the outward normal points at the
/// axis — a bound direction that first-order says leaves the material
/// can be inside it at the sector's own lever arm, by the sagitta
/// `arm²/(2r)`. The spec named exactly this and required a named
/// trilean plus a planted red; neither is in the PR.
///
/// This row is the witness: a DEFINITE `Exits` whose point at the lever
/// arm is definitely in the material.
#[test]
fn r1_a_first_order_exits_verdict_on_a_hole_wall_is_contradicted_at_its_own_arm() {
    let r = 1.0;
    let arm = 0.5;
    let eps = 0.1; // the first-order slope away from the material
    let p = Point3::new(r, 0.0, 0.0);
    // A hole: the solid is everything OUTSIDE the cylinder, so the
    // face's outward normal points toward the axis.
    let n = OutwardNormal::from_chart(Vec3::new(-1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG);
    let d = Vec3::new(-eps, 1.0, 0.0).normalize();
    assert_eq!(
        enters_material(d, n, geom_core::test_support::fixture_lever(arm), band()).unwrap(),
        EntersMaterial::Exits,
        "the first-order verdict is a definite Out"
    );
    // The truth at that very lever arm: the wall curves away, so the
    // point is OUTSIDE the cylinder — which is INSIDE the material.
    let q = p + d * arm;
    let rho = (q.x.powi(2) + q.y.powi(2)).sqrt();
    assert!(
        rho > r,
        "the witness needs the arm point outside the wall: {rho}"
    );
    // And the charge the spec asked for would have caught it: the
    // sagitta exceeds the first-order displacement.
    let first_order = d.dot(n.vec()) * arm;
    let sagitta = arm.powi(2) / (2.0 * r);
    assert!(
        sagitta > first_order,
        "sagitta {sagitta} vs first-order {first_order}"
    );
}

/// **PROBE 3 — the "shared absent arm" claim, measured.**
///
/// The PR argued the curved ring's join refusal was the same absent arm
/// the planar cap pierce had. Measured side by side, both pierces now
/// JOIN: the planar cap's `SectionLoopMixed` was the role probe
/// misreading the arc-bounded cap through `point_in_solid`'s planar arm,
/// and the wall's `NoChartedRun` was a cross-loop chord reading its
/// window from a ring's scaffolding instead of the face. Each union is
/// the two volumes less the overlap, counted once.
#[test]
fn r1_the_planar_cap_pierce_and_the_curved_wall_pierce_both_join() {
    let tol = Tol::witness();
    let volume = |r: Result<topo::BooleanResult<f64>, BooleanError>, what: &str| match r {
        Ok(topo::BooleanResult::Body(out)) => {
            topo::test_support::pinned_volume("the measured body", &out.body, tol).volume
        }
        other => panic!("{what} joins, got {other:?}"),
    };
    let cap = volume(
        topo::union(
            &cyl(0.0, 0.0, 1.0, 0.0, 2.0),
            &finished(
                "the bar",
                brick::<f64>((-0.3, 0.3), (-0.3, 0.3), (1.0, 3.0), tol),
                tol,
            ),
            tol,
        ),
        "the planar cap pierce",
    );
    assert!(
        (cap - 6.643185307179586).abs() < 1e-12,
        "planar sibling: the overlap is counted once, volume {cap}"
    );
    let wall = volume(
        topo::union(
            &cyl(0.0, 0.0, 1.0, -2.0, 2.0),
            &finished(
                "the bar",
                brick::<f64>((-1.1, 1.1), (-0.3, 0.3), (-0.3, 0.3), tol),
                tol,
            ),
            tol,
        ),
        "the curved wall pierce",
    );
    let strip = |y: f64| y * (1.0 - y * y).sqrt() + y.asin();
    let truth = core::f64::consts::PI * 4.0 + 2.2 * 0.36 - 0.6 * (strip(0.3) - strip(-0.3));
    assert!(
        (wall - truth).abs() < 1e-12,
        "curved lane: the overlap is counted once, volume {wall} vs {truth}"
    );
}

/// **PROBE 5 — the grazing red, sharpened.**
///
/// The acceptance row asserts only the VARIANT of the refusal, so any
/// other frontier of the same kind would satisfy it. This row pins that
/// the refusing edge is a LINE (the tangent long edge), which is what
/// makes it the tangency the row claims to plant.
#[test]
fn r1_the_grazing_red_refuses_on_a_line_carrier() {
    let tol = Tol::witness();
    // The bar's long edge along `y` touches a donut at its outer equator, the
    // bar turned about it so that neither face beside it is tangent to the
    // donut. A torus is the wall whose touch is not certified
    // (`work/sectarms/an-edges-touch-of-a-torus-or-of-a-wall-met-four-times-is-not-certified.md`).
    let about = geom_core::Affine3::translation(Vec3::new(2.5, 0.0, 0.0))
        * geom_core::Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.2);
    let bar = finished(
        "the bar",
        topo::transform_rigid(
            &brick::<f64>((0.0, 1.0), (-3.0, 3.0), (0.0, 1.0), tol),
            &geom_core::test_support::rigid(&about, tol),
        )
        .unwrap(),
        tol,
    );
    let donut = finished(
        "the donut",
        sweep::test_support::revolved_about_y(
            vec![(Point2::new(1.5, 0.0), 1.0), (Point2::new(2.5, 0.0), 1.0)],
            sweep::Revolution::Full,
            tol,
        ),
        tol,
    );
    let err = topo::union(&donut, &bar, tol).expect_err("a tangency keeps the pierce door");
    let text = err.render(geom_brep::recourse::Reading::Build);
    let BooleanError::CurvedPierceUnsupported { operand, edge, .. } = err else {
        panic!("not the pierce door: {err:?}");
    };
    // The sentence the viewer shows for a TANGENCY: it must not claim a
    // crossing, it names the edge's operand, and it ends on the recourse.
    let which = match operand {
        topo::Operand::A => "first",
        topo::Operand::B => "second",
    };
    assert!(
        text.starts_with(&format!(
            "an edge of the {which} operand touches or crosses a face"
        )) && text.ends_with(&format!("Recourse: {}", geom_core::COINCIDENCE_RECOURSE)),
        "{text}"
    );
    let owner = match operand {
        topo::Operand::A => &donut,
        topo::Operand::B => &bar,
    };
    let Some(topo::CurveGeom::Certified(c)) = owner
        .get_edge(edge)
        .and_then(|e| owner.get_curve_geom(e.curve))
    else {
        panic!("the named edge has no certified curve");
    };
    assert!(
        matches!(c.carrier(), topo::Curve3::Line(_)),
        "the grazing red must refuse on the tangent LINE: {:?}",
        c.carrier()
    );
}
