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

/// Walls of radius 1 at the held circle that grow by 0.25 to 1.2e-7 per
/// meter. The slopes are powers of two, so the apex is exact but for the
/// placement's own rounding.
const SLOPES: [f64; 4] = [0.25, 0.0009765625, 7.62939453125e-6, SLENDER];

/// The most slender wall, whose apex stands 8,389 km off.
const SLENDER: f64 = 1.1920928955078125e-7;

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

/// One cone, three times: held at its circle of radius 1, at one a meter
/// up its wall's axis, and at its apex; and beside each, how much further
/// `v` runs from there than from the first.
fn thrice(k: f64) -> [(&'static str, geom::Cone<f64>, f64); 3] {
    let t = twice(k);
    let at = t.circle.held_frame();
    let up = geom::Cone::at_circle(
        at.with_origin(at.origin() + at.axis()),
        geom::Radius::fixture(1.0 + k, Tol::witness()),
        t.circle.slope(),
    );
    [
        ("a circle", t.circle, 0.0),
        ("a second circle", up, -1.0 / t.circle.slope().cos()),
        ("the apex", t.apex, t.slant),
    ]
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
/// from where the base is held; its cone, its displacement and how far it
/// slides a point along its slant are the same from either hold.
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
            let (a, b) = (from_circle.slide(), from_apex.slide());
            assert!(a == b && b == from_apex.shift(), "{a} and {b}");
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

/// The envelope of `image`'s certificate over `span`, by the closed door.
fn envelope(
    image: Pcurve<f64>,
    carrier: &Curve3<f64>,
    on: &Surface<f64>,
    (t0, t1): (f64, f64),
) -> Result<f64, super::PcurveCertifyError> {
    super::PcurveCache::certify(image, t0, t1, carrier, on, band())
        .map(|held| held.certificate().envelope)
}

/// **A ruling's and a rim's image are one chart point from each hold**, on
/// the nappe of the held circle and on the other: what the derivation
/// mints from a circle a meter up is the first circle's, `v` counted from
/// there, and so is the apex's where the apex is near enough for the
/// carrier to read as on the cone from it. A ruling whose origin stands off
/// the held circle's plane states its `v` there.
#[test]
fn a_ruling_and_a_rim_take_one_image_wherever_the_cone_is_held() {
    let mut from_apex = 0;
    for k in SLOPES {
        let t = twice(k);
        let surface = Surface::Cone(t.circle);
        let frame = t.circle.held_frame();
        let (sin, cos) = t.circle.slope().sin_cos();
        for v0 in [-0.4, 0.7, -2.0 * t.slant] {
            let u0 = 0.7f64;
            let rho = 1.0 + v0 * sin;
            let radial = frame.u_ref() * u0.cos() + frame.v_ref() * u0.sin();
            let ruling = Curve3::line(
                surface.eval(u0, v0),
                geom::stated_direction(frame.axis() * cos + radial * sin),
            );
            let rim = Curve3::Circle(geom::Circle::new(
                frame.with_origin(frame.origin() + frame.axis() * (v0 * cos)),
                geom::Radius::fixture(rho.abs(), Tol::witness()).size(),
            ));
            // The other nappe of a slender wall stands as far off as its
            // apex, which a carrier there is rounded at.
            let far = if rho < 0.0 { t.far } else { 0.0 };
            for (what, carrier) in [("a ruling", ruling), ("a rim", rim)] {
                for (hold, cone, further) in thrice(k) {
                    let what = format!("k = {k:e}, {what} at v = {v0:e}, from {hold}");
                    let read =
                        super::chart_pcurve_over(&carrier, 0.0, 2.0, &Surface::Cone(cone), band());
                    let apart = if further == t.slant { t.far } else { far };
                    let image = match read {
                        Ok(image) => image,
                        Err(_) if apart > 0.1 * band().zero() => continue,
                        Err(e) => panic!("{what}: {e:?}"),
                    };
                    from_apex += usize::from(further == t.slant);
                    if apart <= 0.01 * band().zero() {
                        let on = Surface::Cone(cone);
                        let held = envelope(image.clone(), &carrier, &on, (0.0, 2.0)).unwrap();
                        assert!(held <= 1e-13 + 8.0 * apart, "{what}: bounded at {held:e}");
                    }
                    for at in [0.0, 0.3, 2.0] {
                        let read = image.eval(at) - geom_core::Vec2::new(0.0, further);
                        let p = surface.eval(read.x, read.y);
                        let off = p.distance(carrier.eval(at));
                        assert!(off <= 1e-14 + 4.0 * apart, "{what} at {at}: {off:e} off");
                    }
                }
            }
        }
    }
    assert!(from_apex >= 8, "{from_apex} images from the apex");
}

/// **An oblique section's focal image is one from each hold, and its
/// envelope is a rounding**, on a steep wall and on one that parts from a
/// cylinder by a millimeter a meter: its slant counts from the held
/// circle, its radii from the held radius.
#[test]
fn a_focal_section_takes_one_image_wherever_the_cone_is_held() {
    for k in [0.25, 0.0009765625] {
        let t = twice(k);
        let frame = t.circle.held_frame();
        let normal = geom::stated_direction(frame.axis() + frame.u_ref() * 0.5);
        let plane = Surface::Plane {
            frame: geom::Frame::new(frame.origin(), normal.get(), frame.v_ref()),
        };
        let section = crate::intersect::plane_cone_section(
            &plane,
            &Surface::Cone(t.circle),
            &crate::Reach::fixture(frame.origin(), 4.0),
            band(),
        );
        let Ok(crate::intersect::PlaneConeSection::TiltedEllipse(carrier)) = section else {
            panic!("an oblique plane cuts an ellipse: {section:?}");
        };
        let span = (0.2, 2.0);
        for (hold, cone, further) in thrice(k) {
            let on = Surface::Cone(cone);
            let image = super::chart_pcurve_over(&carrier, span.0, span.1, &on, band())
                .unwrap_or_else(|e| panic!("k = {k:e}, from {hold}: {e:?}"));
            assert!(matches!(image, Pcurve::FocalSection(_)), "{image:?}");
            for at in [0.2, 1.1, 2.0] {
                let read = image.eval(at);
                let p = Surface::Cone(t.circle).eval(read.x, read.y - further);
                let off = p.distance(carrier.eval(at));
                assert!(
                    off <= 1e-13 + t.far,
                    "k = {k:e}, from {hold} at {at}: {off:e} off"
                );
            }
            let held =
                super::PcurveCache::certify(image, span.0, span.1, &carrier, &on, band()).unwrap();
            let envelope = held.certificate().envelope;
            assert!(
                envelope <= 1e-12 + 4.0 * t.far,
                "k = {k:e}, from {hold}: bounded at {envelope:e}"
            );
        }
    }
}

/// **A focal image off its section is charged as much from a circle as from
/// the apex**: with its Kepler parameter, its sense or its slant moved, on a
/// round section and a long one, the envelope from each circle is not short of
/// the apex's, and at most twice it, but for rounding. So each radius that the
/// envelope reads is the wall's.
///
/// The moves are shares of the band's zero, so that each is charged inside it at
/// every ε: a turn of the sense, the dearest, is charged 13 times itself on
/// the round section and 289 times on the long one. The rounding is what the
/// image is charged unmoved.
#[test]
fn a_focal_image_off_its_section_is_charged_alike_wherever_the_cone_is_held() {
    let k = 0.25;
    let t = twice(k);
    let frame = t.circle.held_frame();
    for (tilt, share) in [(0.5, 0.02), (3.9, 0.002)] {
        let by = share * band().zero();
        let normal = geom::stated_direction(frame.axis() + frame.u_ref() * tilt);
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
        // The Kepler parameter, the sense or the slant moved, over a span
        // beside the vertex or nearly a whole turn.
        let moves = [
            (by, 0.0, 0.0, 0.2),
            (0.0, by, 0.0, 0.2),
            (0.0, by, 0.0, 3.0),
            (0.0, 0.0, by, 3.0),
        ];
        for (beta, sense, slant, half) in moves {
            let charged = |beta: f64, sense: f64, slant: f64| {
                thrice(k).map(|(hold, cone, _)| {
                    let on = Surface::Cone(cone);
                    let read = super::chart_pcurve_over(&carrier, -0.1, 0.1, &on, band());
                    let Ok(Pcurve::FocalSection(f)) = read else {
                        panic!("tilt {tilt}, from {hold}: a focal section, {read:?}")
                    };
                    let span = (f.t0 - half, f.t0 + half);
                    let along = cone.axis() * (1.0 / cone.slope().cos());
                    let from = cone.held_point() - cone.axis() * slant;
                    let height = carrier.conic().unwrap().position().height(from, along);
                    let off = Pcurve::FocalSection(FocalImage {
                        beta: f.beta + beta,
                        sense: f.sense * (1.0 + sense),
                        second: Channel::Along(height),
                        ..f
                    });
                    envelope(off, &carrier, &on, span)
                        .unwrap_or_else(|e| panic!("tilt {tilt}, from {hold}: {e:?}"))
                })
            };
            let charged = [charged(beta, sense, slant), charged(0.0, 0.0, 0.0)];
            let [[from_circle, from_second, from_apex], unmoved] = charged;
            let rounded = unmoved.into_iter().fold(0.0, f64::max);
            for from in [from_circle, from_second] {
                assert!(
                    from >= from_apex - rounded && from <= 2.0 * from_apex + rounded,
                    "tilt {tilt}, moved by {beta:e}, {sense:e} and {slant:e}: {charged:?}"
                );
            }
        }
    }
}

/// A net on `twice(k)`'s wall: its held circle's first quarter, moved along
/// the generators by the projection from the apex that takes the circle's
/// plane to one tilted by about `rise`. The projection scales a point's
/// distance from the apex by `1 + mu`, and `mu / k` is formed with no `k` in
/// it, so the net is as near the wall as its own coordinates are rounded.
fn quarter_net(k: f64, rise: f64) -> Curve3<f64> {
    let frame = twice(k).circle.held_frame();
    let root = core::f64::consts::FRAC_1_SQRT_2;
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for (x, y, w) in [(1.0, 0.0, 1.0), (1.0, 1.0, root), (0.0, 1.0, 1.0)] {
        let scale = 1.0 - k * rise * x;
        let along = rise * x / scale;
        let radial = frame.u_ref() * x + frame.v_ref() * y;
        points.push(frame.origin() + radial * (1.0 + k * along) + frame.axis() * along);
        weights.push(w * scale);
    }
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
    let net = geom::NurbsCurve3::new(knots.unwrap(), points, weights).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(net))
}

/// The envelope of a projected image's certificate over the whole net.
fn projected_envelope(
    image: super::ProjectedImage<f64>,
    net: &Curve3<f64>,
    on: &Surface<f64>,
) -> Result<f64, super::PcurveCertifyError> {
    let lane = Some(crate::FittedLane::<f64>::certified());
    super::PcurveCache::certify_projected(image, 0.0, 1.0, net, on, band(), lane)
        .map(|held| held.certificate().envelope)
}

/// **A projected image read on a cone that it was not written for is charged
/// what that moves.** Held a fifth of ε up its own axis, a cone holds the same
/// net, and an image written for the first hold misses by that much of `v`.
/// Written for a wall of an eighth of ε more slope about one apex, it is off
/// by that much of its slant from the apex, which a circle a few meters up
/// charges as the apex does, but for what an image is charged unmoved. The net
/// is up to 4.7 m from the apex, so that slope turns the wall there by 0.6 of
/// ε at most, and each charge is inside the band.
#[test]
fn a_projected_image_is_charged_where_its_cone_is_held() {
    let k = 0.25;
    let t = twice(k);
    let net = quarter_net(k, 0.5);
    let written = |cone: geom::Cone<f64>| {
        let read = super::chart_pcurve_over(&net, 0.0, 1.0, &Surface::Cone(cone), band());
        let Ok(Pcurve::Projected(image)) = read else {
            panic!("a net images as a projected one: {read:?}")
        };
        *image
    };
    let up = band().zero() / 5.0;
    let at = t.circle.held_frame();
    let held_up = geom::Cone::at_circle(
        at.with_origin(at.origin() + at.axis() * up),
        geom::Radius::fixture(1.0 + k * up, Tol::witness()),
        t.circle.slope(),
    );
    let charged = projected_envelope(written(t.circle), &net, &Surface::Cone(held_up)).unwrap();
    assert!(charged >= up, "held {up:e} up, charged {charged:e}");

    let steeper = geom::ConeSlope::fixture(k + band().zero() / 8.0);
    let from_apex = written(geom::Cone::at_apex(t.apex.held_frame(), steeper));
    let from_apex = projected_envelope(from_apex, &net, &Surface::Cone(t.apex)).unwrap();
    let radius = geom::Radius::fixture(steeper.get() / k, Tol::witness());
    let from_circle = written(geom::Cone::at_circle(at, radius, steeper));
    let from_circle = projected_envelope(from_circle, &net, &Surface::Cone(t.circle)).unwrap();
    let unmoved = projected_envelope(written(t.apex), &net, &Surface::Cone(t.apex)).unwrap();
    assert!(
        from_circle >= from_apex - unmoved,
        "{from_circle:e} from the circle and {from_apex:e} from the apex"
    );
}

/// **A spline's projected image is one from each hold, and a slender
/// wall's is refused from each**, never answered. The image's frame stands
/// at the apex, so its bound carries four roundings of the apex's distance
/// `1/k`: the wall's axis runs `(0, 0.6, 0.8)`, so a point's offset across it
/// is `0.8·y - 0.6·z` of an offset from the apex whose parts reach `0.6/k` and
/// `0.8/k`. The apex's placement, the two subtractions and the two products
/// each round that by up to `0.48·ε/k`, `ε` the machine's, and the re-derived
/// frame turns by a rounding about the apex. So the image may be refused where
/// those reach the run's band, from its circles as from its apex, as on the
/// most slender wall at the default one, and nowhere else.
#[test]
fn a_projected_image_is_one_or_a_refusal_wherever_the_cone_is_held() {
    for k in SLOPES {
        let t = twice(k);
        let carrier = quarter_net(k, 0.5);
        for (hold, cone, further) in thrice(k) {
            let on = Surface::Cone(cone);
            let what = format!("k = {k:e}, from {hold}");
            let read =
                super::chart_pcurve_over(&carrier, 0.0, 1.0, &on, band()).and_then(|image| {
                    let Pcurve::Projected(framed) = &image else {
                        panic!("{what}: {image:?}")
                    };
                    projected_envelope((**framed).clone(), &carrier, &on)
                        .map(|bound| (image, bound))
                });
            eprintln!("{what}: {:?}", read.as_ref().map(|(_, e)| e));
            let rounded = 4.0 * f64::EPSILON / k;
            let (image, envelope) = match read {
                Ok(read) => read,
                Err(_) if rounded >= band().zero() => continue,
                Err(e) => panic!("{what}: {e:?}"),
            };
            assert!(
                envelope <= 1e-13 + rounded,
                "{what}: bounded at {envelope:e}"
            );
            for at in [0.0, 0.3, 1.0] {
                let read = image.eval(at);
                let p = Surface::Cone(t.circle).eval(read.x, read.y - further);
                let off = p.distance(carrier.eval(at));
                assert!(off <= 1e-13 + 4.0 * t.far, "{what} at {at}: {off:e} off");
            }
        }
    }
}
