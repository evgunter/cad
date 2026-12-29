//! **A cone held at a circle beside its wall reads as the same cone held
//! at its apex**: its elevation, normal and curvature, its offset, its
//! images and their bounds, its enclosing patch. No mint holds a cone at a
//! circle yet, so these rows are what reads the held radius.

test_utils::gated_to![
    "crates/geom-brep/src/implicit.rs",
    "crates/geom-brep/src/offset.rs",
    "crates/geom-brep/src/pcurve_cache.rs",
    "crates/geom-brep/src/pcurve_cache/closed_bound.rs",
    "crates/geom-brep/src/ssi/residual.rs",
    "crates/geom/src/surfaces/cone.rs",
];

use geom::{Curve3, Surface};
use geom_core::{Point3, Tol, Vec3};

use super::spline_door_rows::band;
use super::{Channel, FocalImage, Pcurve};

/// Walls of radius 1 at the held circle that grow by 0.25 to 7.6e-6 per
/// meter. The slopes are powers of two, so the apex is exact but for the
/// placement's own rounding.
const SLOPES: [f64; 3] = [0.25, 0.0009765625, 7.62939453125e-6];

/// One cone, twice: held at its circle of radius 1, and at its apex.
struct Twice {
    circle: geom::Cone<f64>,
    apex: geom::Cone<f64>,
    /// How much further `v` runs from the apex than from the circle.
    slant: f64,
    /// What the far apex costs a reading in meters: a few roundings of its
    /// distance.
    far: f64,
}

fn twice(k: f64) -> Twice {
    let slope = geom::ConeSlope::fixture(k);
    let at = geom::Frame::new(
        Point3::new(0.3, -1.2, 0.7),
        Vec3::new(0.0, 0.6, 0.8),
        Vec3::unit_x(),
    );
    let apex = at.origin() - at.axis() * (1.0 / k);
    Twice {
        circle: geom::Cone::at_circle(at, geom::Radius::fixture(1.0, Tol::witness()), slope),
        apex: geom::Cone::at_apex(at.with_origin(apex), slope),
        slant: 1.0 / slope.sin(),
        far: 16.0 * f64::EPSILON / k,
    }
}

/// Points beside the wall, inside it and out, over 2 m about the circle.
fn beside(cone: &geom::Cone<f64>) -> Vec<Point3<f64>> {
    let surface = Surface::Cone(*cone);
    let mut out = Vec::new();
    for u in [0.2, 1.9, 3.3, 5.1] {
        for v in [-1.0, -0.2, 0.0, 0.9] {
            for off in [-0.2, 0.0, 1e-3, 0.7] {
                out.push(surface.eval(u, v) + surface.normal(u, v) * off);
            }
        }
    }
    out
}

/// **The distance, the normal and the curvature** read alike, on the
/// nearer nappe and on a stated one.
#[test]
fn a_cones_implicit_readings_do_not_turn_on_where_it_is_held() {
    use crate::Nappe;
    use crate::implicit::{
        cone_elevation, cone_gradient, implicit_gradient, implicit_hessian, min_radius_of_curvature,
    };
    for k in SLOPES {
        let t = twice(k);
        let (circle, apex) = (Surface::Cone(t.circle), Surface::Cone(t.apex));
        for p in beside(&t.circle) {
            let what = format!("k = {k:e} at {p:?}");
            for nappe in [None, Some(Nappe::Opening), Some(Nappe::Mirror)] {
                let (a, b) = (
                    cone_elevation(&t.circle, nappe, p),
                    cone_elevation(&t.apex, nappe, p),
                );
                assert!((a - b).abs() <= t.far, "{what}, {nappe:?}: {a:e} and {b:e}");
                let (a, b) = (
                    cone_gradient(&t.circle, nappe, p),
                    cone_gradient(&t.apex, nappe, p),
                );
                assert!(
                    (a - b).norm() <= t.far,
                    "{what}, {nappe:?}: {a:?} and {b:?}"
                );
            }
            let (a, b) = (
                super::chart_distance(&circle, p),
                super::chart_distance(&apex, p),
            );
            assert!((a - b).abs() <= t.far, "{what}: {a:e} and {b:e}");
            let gap = implicit_gradient(&circle, p) - implicit_gradient(&apex, p);
            assert!(gap.norm() <= t.far, "{what}: the gradients part by {gap:?}");
            let d = Vec3::new(0.3, -0.5, 0.2);
            let gap = implicit_hessian(&circle, p) * d - implicit_hessian(&apex, p) * d;
            assert!(gap.norm() <= t.far, "{what}: the Hessians part by {gap:?}");
            let (a, b) = (
                min_radius_of_curvature(&circle, p),
                min_radius_of_curvature(&apex, p),
            );
            assert!(
                (a - b).abs() <= t.far * (1.0 + a),
                "{what}: radii of curvature {a} and {b}"
            );
        }
    }
}

/// **The certified partner form** encloses the same `f`: about an apex
/// derived on the enclosure, so the two enclosures meet at every point.
#[test]
fn a_cones_certified_form_stands_about_the_enclosed_apex() {
    use geom_core::test_support::RawEnds as _;
    for k in SLOPES {
        let t = twice(k);
        let form = |cone| crate::ssi::residual::ImplicitForm::of(&Surface::Cone(cone)).unwrap();
        let (circle, apex) = (form(t.circle), form(t.apex));
        for p in beside(&t.circle) {
            let at = |f: &crate::ssi::residual::ImplicitForm| f.value(f.framed_point(p));
            let (a, b) = (at(&circle), at(&apex));
            // `f` changes by at most `2ρ` for each meter that its cone
            // moves, and the witness apex is `far` off the exact one.
            let slack = 4.0 * t.far;
            assert!(
                a.lo() <= b.hi() + slack && b.lo() <= a.hi() + slack,
                "k = {k:e} at {p:?}: {a:?} and {b:?}"
            );
        }
    }
}

/// **The azimuth's lever** is the radius at `v`, and its least over a
/// window that straddles the apex is zero.
#[test]
fn an_azimuths_lever_holds_the_held_radius() {
    for k in SLOPES {
        let t = twice(k);
        let (circle, apex) = (Surface::Cone(t.circle), Surface::Cone(t.apex));
        for v in [-1.0, 0.0, 0.8] {
            let (a, b) = (
                super::azimuth_lever(&circle, v),
                super::azimuth_lever(&apex, v + t.slant),
            );
            assert!((a - b).abs() <= 1e-14, "k = {k:e}, v = {v}: {a} and {b}");
        }
        for (lo, hi) in [
            (-1.0, 0.8),
            (-3.0 * t.slant, -2.0 * t.slant),
            (-2.0 * t.slant, 0.0),
        ] {
            let (a, b) = (
                super::azimuth_lever_inf(&circle, lo, hi).get(),
                super::azimuth_lever_inf(&apex, lo + t.slant, hi + t.slant).get(),
            );
            assert!(
                (a - b).abs() <= 1e-14,
                "k = {k:e}, v over [{lo}, {hi}]: {a} and {b}"
            );
        }
    }
}

/// **An offset keeps `u` and moves `v` by its own shift**, which counts
/// from where the base is held; its cone and its displacement are the same
/// from either hold.
#[test]
fn an_offset_states_its_shift_from_where_the_base_is_held() {
    use crate::Nappe;
    use crate::offset::ConeOffset;
    for k in SLOPES {
        let t = twice(k);
        for d in [-0.3, 0.05] {
            let (from_circle, from_apex) =
                (ConeOffset::new(t.circle, d), ConeOffset::new(t.apex, d));
            let gap = from_circle.apex().distance(from_apex.apex());
            assert!(
                gap <= t.far,
                "k = {k:e}, d = {d}: the apexes part by {gap:e}"
            );
            let base = Surface::Cone(t.circle);
            let moved = Surface::Cone(from_circle.cone());
            for (u, v) in [(0.4, -0.9), (2.8, 0.0), (5.5, 1.0)] {
                let want = base.eval(u, v) + base.normal(u, v) * d;
                let got = moved.eval(u, v + from_circle.shift());
                assert!(
                    got.distance(want) <= t.far,
                    "k = {k:e}, d = {d}, ({u}, {v}): {got:?} for {want:?}"
                );
                let p = base.eval(u, v);
                let step = from_circle.displacement(Nappe::Opening, p);
                assert!(
                    (step - base.normal(u, v) * d).norm() <= 1e-14,
                    "k = {k:e}, d = {d}, ({u}, {v}): moved by {step:?}"
                );
            }
        }
    }
}

/// The image `u = u₀ + winding·t`, `v = v₀ + l·t`.
fn image((u0, winding): (f64, i32), (v0, l): (f64, f64)) -> Pcurve<f64> {
    Pcurve::Harmonic {
        u: Channel::Angle { phase: u0, winding },
        v: Channel::Free {
            c: v0,
            a: 0.0,
            b: 0.0,
            l,
        },
    }
}

/// **A ruling and a rim** on a cone held at its circle: the image's
/// harmonic is the chart's own at every parameter, and the closed form's
/// bound against the carrier is a rounding.
#[test]
fn a_ruling_and_a_rim_are_imaged_from_the_held_circle() {
    for k in SLOPES {
        let t = twice(k);
        let surface = Surface::Cone(t.circle);
        let (u0, v0) = (0.7f64, -0.4);
        let frame = t.circle.held_frame();
        let (sin, cos) = t.circle.slope().sin_cos();
        let radial = frame.u_ref() * u0.cos() + frame.v_ref() * u0.sin();
        let ruling = Curve3::line(
            surface.eval(u0, 0.0),
            geom::stated_direction(frame.axis() * cos + radial * sin),
        );
        let rim = Curve3::Circle(geom::Circle::new(
            frame.with_origin(frame.origin() + frame.axis() * (v0 * cos)),
            geom::Radius::fixture(1.0 + v0 * sin, Tol::witness()).size(),
        ));
        for (what, image, carrier) in [
            ("a ruling", image((u0, 0), (0.0, 1.0)), ruling),
            ("a rim", image((0.0, 1), (v0, 0.0)), rim),
        ] {
            let h = super::chart_image_harmonic(&image, &surface).unwrap();
            for t in [0.0f64, 0.3, 1.1, 2.0] {
                let (s, c) = t.sin_cos();
                let got = h.c + h.a * c + h.b * s + h.l * t;
                let gap = got.distance(carrier.eval(t));
                assert!(gap <= 1e-14, "k = {k:e}, {what} at {t}: {gap:e} off");
            }
            let bound =
                super::closed_bound::bound_of(&image, &carrier, &surface, (0.0, 2.0), band())
                    .unwrap();
            assert!(bound <= 1e-13, "k = {k:e}, {what}: bounded at {bound:e}");
        }
    }
}

/// **An oblique section's focal image**, minted on the cone held at its
/// apex: on the same cone held at the circle its slant is its height over
/// that circle's plane, over `cos α`, and the closed bound reads it on its
/// carrier there too.
#[test]
fn a_focal_section_is_bounded_from_the_held_circle() {
    let t = twice(0.25);
    let frame = t.circle.held_frame();
    // Tilted by less than the wall, through the axis at the held circle.
    let normal = geom::stated_direction(frame.axis() + frame.u_ref() * 0.5);
    let section = crate::intersect::plane_cone_section(
        &Surface::Plane {
            frame: geom::Frame::new(frame.origin(), normal.get(), frame.v_ref()),
        },
        &Surface::Cone(t.circle),
        &crate::Reach::fixture(frame.origin(), 4.0),
        band(),
    );
    let Ok(crate::intersect::PlaneConeSection::TiltedEllipse(carrier)) = section else {
        panic!("an oblique plane cuts an ellipse: {section:?}");
    };
    let span = (0.2, 2.0);
    let Ok(Pcurve::FocalSection(f)) =
        super::chart_pcurve_over(&carrier, span.0, span.1, &Surface::Cone(t.apex), band())
    else {
        panic!("an oblique section images as a focal section");
    };
    let bound = |cone: geom::Cone<f64>| {
        let along = cone.axis() * (1.0 / cone.slope().cos());
        let height = carrier.conic().unwrap().position();
        let image = Pcurve::FocalSection(FocalImage {
            second: Channel::Along(height.height(cone.held_point(), along)),
            ..f
        });
        super::closed_bound::bound_of(&image, &carrier, &Surface::Cone(cone), span, band()).unwrap()
    };
    let (from_apex, from_circle) = (bound(t.apex), bound(t.circle));
    assert!(
        from_apex <= 1e-12 && from_circle <= 1e-12,
        "{from_apex:e} from the apex and {from_circle:e} from the circle"
    );
}

/// **An enclosing patch is cut for the radius it turns at**: a window of
/// one cone takes as many pieces from the held circle as from the apex.
#[test]
fn an_enclosing_patch_is_cut_for_the_held_radius() {
    for k in SLOPES {
        let t = twice(k);
        let pieces = |cone: geom::Cone<f64>, v: (f64, f64)| {
            let lifted = Surface::Cone(cone).fixture_at(geom_core::lift::Certified);
            let window = ((0.0, core::f64::consts::TAU), v);
            let (ku, ..) =
                super::patch::patch(super::patch::PatchClass::Enclosed, &lifted, window, band())
                    .unwrap();
            ku.control_count()
        };
        let (circle, apex) = (
            pieces(t.circle, (-1e-3, 1e-3)),
            pieces(t.apex, (t.slant - 1e-3, t.slant + 1e-3)),
        );
        assert_eq!(circle, apex, "k = {k:e}: the angle's controls");
    }
}

/// **The scale an incidence is rounded at** holds the held radius beside
/// the samples' distance from the held point.
#[test]
fn an_incidences_reach_holds_the_held_radius() {
    let t = twice(0.25);
    let at = t.circle.held_point() + t.circle.axis() * 0.5;
    let (_, reach) = super::farthest_at(&Surface::Cone(t.circle), [0.0], |_| at);
    assert!((reach - 1.5).abs() <= 1e-15, "{reach}");
}
