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

/// **The certified partner form** encloses the same `f` from each hold, so
/// the two enclosures meet at every point, and from the held circle it is
/// as narrow as the wall's own size makes it.
#[test]
fn a_cones_certified_form_is_one_wherever_it_is_held() {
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
            assert!(a.hi() - a.lo() <= 1e-13, "k = {k:e} at {p:?}: {a:?}");
            let fine = [p.x, p.y, p.z].map(crate::ssi::compensated::ErrorBounded::exact);
            let b = circle.value_at(&fine).unwrap();
            assert!(
                a.lo() <= b.hi() && b.lo() <= a.hi() && b.hi() - b.lo() <= 1e-13,
                "k = {k:e} at {p:?}: {a:?} and {b:?} past an f64's resolution"
            );
        }
    }
}

/// **A point beside the apex is told as one** from the held circle: at the
/// apex, a meter off it, and not at the held point.
#[test]
fn a_certified_form_tells_the_apex_from_the_held_circle() {
    use geom_core::k_stats::Magnitude;
    let t = twice(0.25);
    let form = crate::ssi::residual::ImplicitForm::of(&Surface::Cone(t.circle)).unwrap();
    let at = |p| form.off_apex(form.framed_point(p), band());
    let apex = t.apex.held_point();
    assert!(matches!(at(apex), Ok(Magnitude::Zero)));
    let up = t.circle.axis();
    for p in [apex + up, apex - up, t.circle.held_point()] {
        assert!(matches!(at(p), Ok(Magnitude::Positive)), "{p:?}");
    }
}

/// The point at `(ρ, h)` of `t`'s meridian half-plane at one azimuth, `h`
/// above its held circle.
fn meridian(t: &Twice, rho: f64, h: f64) -> Point3<f64> {
    let f = t.circle.held_frame();
    f.origin() + f.axis() * h + (f.u_ref() * 0.6 + f.v_ref() * 0.8) * rho
}

/// **A composite's chart reads one form, one distance and one divisor**
/// from each hold, and beside a slender wall it reads them from the held
/// circle to a rounding of the wall.
///
/// Its metres are a bound on the distance at every point, on the double
/// cone and on a nappe, behind the apex too.
#[test]
fn a_composites_chart_is_one_wherever_the_cone_is_held() {
    use crate::Nappe;
    use crate::curve_face::composite::chart;
    use crate::pcurve_cache::projected::{Locus, Meters, distance_floor};
    use geom_core::Interval;
    use geom_core::canonical_form::{Powers, TorusPose, Unweighted};
    use geom_core::test_support::RawEnds as _;
    let iv = |x: f64| Interval::from_bounds(x, x);
    for k in SLOPES {
        let t = twice(k);
        let (sin, cos) = t.circle.slope().sin_cos();
        let mut points = vec![(1.3, 0.4), (0.8, -0.2), (1.0 + 1e-6, 0.0), (0.1, 1.0)];
        if k == 0.25 {
            // Behind the apex, 4 m down, and on the mirror nappe.
            points.extend([(0.3, -4.5), (0.5, -6.0), (2.0, -4.0)]);
        }
        for (hold, cone, further) in thrice(k) {
            let on = Surface::Cone(cone);
            let far = if further == t.slant { t.far } else { 0.0 };
            let read = chart(&on, iv, |x| x.is_certified()).unwrap();
            for &(rho, h) in &points {
                let what = format!("k = {k:e}, ({rho}, {h}) from {hold}");
                let p = meridian(&t, rho, h);
                let d = Point3::new(iv(p.x), iv(p.y), iv(p.z)) - read.origin;
                let q = Vec3::new(
                    d.dot(read.axes[0]),
                    d.dot(read.axes[1]),
                    d.dot(read.axes[2]),
                );
                // The axial part, by hand, off the held circle.
                let w = h * sin + cos;
                let (near, other) = (rho * cos - w, rho * cos + w);
                let slack = 1e-14 + far;
                let of = |x: Interval| (x.lo() - 8.0 * slack, x.hi() + 8.0 * slack);
                let row = |x| Powers(vec![x]);
                let f = read
                    .form
                    .along(
                        [&row(q.x), &row(q.y), &row(q.z)],
                        &Unweighted,
                        TorusPose::Centre,
                    )
                    .0
                    .at(0);
                let holds = |x: Interval, want: f64, name: &str| {
                    let (lo, hi) = of(x);
                    assert!(lo <= want && want <= hi, "{what}: {name} {x:?} for {want}");
                    assert!(
                        x.hi() - x.lo() <= 1e-13 + 16.0 * far,
                        "{what}: {name} is wide, {x:?}"
                    );
                };
                holds(f, near * other, "the form");
                holds(read.meters.divisor(q), rho * cos + w.abs(), "the divisor");
                let truth = near.abs().min(other.abs());
                let floor = distance_floor(read.meters, f, q);
                assert!(floor <= truth + slack, "{what}: floor {floor:e}");
                for (locus, sigma) in [
                    (Locus::Carrier, 0.0),
                    (Locus::Nappe(Nappe::Opening), 1.0),
                    (Locus::Nappe(Nappe::Mirror), -1.0),
                ] {
                    let what = format!("{what} on {locus:?}");
                    let meters = Meters::of(&on, locus, iv).unwrap();
                    let z = (q.z.lo(), q.z.hi());
                    let r = (iv(rho), iv(rho));
                    let mag = iv((near * other).abs() + far);
                    let bound = meters
                        .certified(mag, r, z, |lever| lever.lo() > 0.0)
                        .unwrap()
                        .hi();
                    let foot = rho * sin + sigma * (h + 1.0 / k) * cos;
                    let line = (rho * cos - sigma * w).abs();
                    let distance = if sigma == 0.0 {
                        truth
                    } else {
                        line.hypot(foot.min(0.0))
                    };
                    assert!(
                        bound >= distance - slack && bound <= distance + 1e-7 + 4.0 * far.sqrt(),
                        "{what}: {bound:e} for {distance:e}"
                    );
                    let signed = meters.signed_divisor(iv(rho), q.z);
                    if sigma == 0.0 || foot < -0.1 {
                        assert!(signed.is_none(), "{what}: {signed:?}");
                    } else if foot > 0.1 && rho * cos + sigma * w > 0.1 {
                        holds(signed.unwrap(), rho * cos + sigma * w, "the signed divisor");
                    }
                }
            }
        }
    }
}

/// **Limb 2 reads a slender wall's net at a rounding of the wall** from a
/// circle beside it, on the double cone and on the net's own nappe, and one
/// that stands off the wall as standing off.
#[test]
fn limb_2_reads_a_net_from_the_held_circle() {
    use super::Limb2Locus;
    for k in SLOPES {
        let t = twice(k);
        let net = quarter_net(k, 0.5);
        let off = 1e-3;
        for (hold, cone, further) in thrice(k) {
            let far = if further == t.slant { t.far } else { 0.0 };
            // The same wall, a millimeter wider.
            let wider = geom::Cone::at_circle(
                t.circle.held_frame(),
                geom::Radius::fixture(1.0 + off / t.circle.slope().cos(), Tol::witness()),
                t.circle.slope(),
            );
            for locus in [Limb2Locus::Face, Limb2Locus::Carrier] {
                let what = format!("k = {k:e}, from {hold} on {locus:?}");
                let read = |cone| {
                    super::limb2_offset_sup(&net, (0.0, 1.0), &Surface::Cone(cone), locus, band())
                };
                let on = read(cone).unwrap().upper();
                assert!(on <= 1e-13 + 16.0 * far, "{what}: {on:e}");
                if further == 0.0 {
                    let miss = read(wider).unwrap().floor();
                    assert!((miss - off).abs() <= 1e-9, "{what}: a miss of {miss:e}");
                }
            }
        }
    }
}

/// **The window past a crossing** is one from each hold: a line through a
/// wall leaves the root at its start by the same order, to the same
/// parameter.
#[test]
fn a_crossings_window_is_one_wherever_the_cone_is_held() {
    use crate::curve_face::end_root::end_window;
    use crate::curve_pair::SpanEnd;
    for k in SLOPES {
        let t = twice(k);
        let start = t.circle.held_point() + t.circle.held_frame().u_ref();
        let line = Curve3::line(
            start,
            geom::stated_direction(t.circle.held_frame().u_ref() + t.circle.axis() * 0.3),
        );
        let mut first = None;
        for (hold, cone, further) in thrice(k) {
            if further == t.slant && t.far > 0.1 * band().zero() {
                continue;
            }
            let on = Surface::Cone(cone);
            let read = end_window(&line, (0.0, 0.5), SpanEnd::Start, &on, band())
                .unwrap_or_else(|e| panic!("k = {k:e}, from {hold}: {e:?}"));
            assert_eq!(read.order, 1, "k = {k:e}, from {hold}");
            let at = *first.get_or_insert(read.at);
            assert!(
                (read.at - at).abs() <= 1e-9,
                "k = {k:e}, from {hold}: {} for {at}",
                read.at
            );
        }
    }
}

/// **The azimuth's lever** of a placement is the carrier's own distance
/// from the axis, wherever the cone is held.
#[test]
fn a_placement_is_one_wherever_the_cone_is_held() {
    let k = 0.25;
    let net = quarter_net(k, 0.5);
    let read = thrice(k).map(|(_, cone, _)| {
        super::Placement::over((0.0, 1.0), &net, &Surface::Cone(cone))
            .levers
            .azimuth
    });
    assert!(
        read.iter().all(|x| (x - read[0]).abs() <= 1e-14),
        "{read:?}"
    );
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

/// **A ruling whose origin is the apex takes one image from each hold, and
/// is bounded by a rounding**: its nappe is its direction's, and its foot the
/// held circle's. Caught here: that foot read as the apex's own from a
/// circle.
#[test]
fn a_ruling_from_the_apex_takes_one_image_wherever_the_cone_is_held() {
    for k in [0.25, 0.0009765625] {
        let t = twice(k);
        let frame = t.circle.held_frame();
        let (sin, cos) = t.circle.slope().sin_cos();
        let ruling = Curve3::line(
            t.apex.held_point(),
            geom::stated_direction(frame.axis() * cos + frame.u_ref() * sin),
        );
        for (hold, cone, further) in thrice(k) {
            let on = Surface::Cone(cone);
            let image = super::chart_pcurve_over(&ruling, 0.5, 2.0, &on, band()).unwrap();
            assert!(matches!(image, Pcurve::Harmonic { .. }), "{image:?}");
            let off = image.eval(1.0).y - further - (1.0 - t.slant);
            assert!(off.abs() <= 4.0 * t.far, "k = {k:e}, from {hold}: {off:e}");
            let held = envelope(image, &ruling, &on, (0.5, 2.0)).unwrap();
            assert!(
                held <= 1e-13 + 8.0 * t.far,
                "k = {k:e}, from {hold}: {held:e}"
            );
        }
    }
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
/// Written for a wall of an eighth of ε more slope about one apex, its `v` is
/// off by the held radius's change times `sin α`, which is charged from the
/// circle, and from the apex the image is charged no less than it moves. The
/// net is up to 4.7 m from the apex, so that slope turns the wall there by 0.6
/// of ε at most, and each charge is inside the band.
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
    let radius = geom::Radius::fixture(steeper.get() / k, Tol::witness());
    let moved = (radius.get() - 1.0) * steeper.sin();
    for (hold, stated, on) in [
        (
            "the circle",
            geom::Cone::at_circle(at, radius, steeper),
            t.circle,
        ),
        (
            "the apex",
            geom::Cone::at_apex(t.apex.held_frame(), steeper),
            t.apex,
        ),
    ] {
        let (image, on) = (written(stated), Surface::Cone(on));
        let off = (0..=16)
            .map(|i| {
                let at = f64::from(i) / 16.0;
                let read = image.eval(at);
                on.eval(read.x, read.y).distance(net.eval(at))
            })
            .fold(0.0, f64::max);
        let charged = projected_envelope(image, &net, &on).unwrap();
        assert!(
            charged >= off,
            "from {hold}: off by {off:e}, charged {charged:e}"
        );
        if hold == "the circle" {
            assert!(
                off >= 0.99 * moved && charged <= 2.0 * moved,
                "moved {moved:e}, off by {off:e}, charged {charged:e}"
            );
        }
    }
}

/// How far an image of `net` whose chart scalars are a cone of half-angle
/// slope `slope` and radius `radius` stands from it on `on`, at the most of 17
/// samples, and the envelope of its certificate at `Interval`, which samples
/// nothing itself.
fn off_and_charged(
    net: &Curve3<f64>,
    on: &Surface<f64>,
    (slope, radius): (geom::ConeSlope<f64>, f64),
) -> (f64, Result<f64, super::PcurveCertifyError>) {
    use super::projected::ProjectedChart;
    use geom_core::{Interval, Real as _};
    let (sin, cos) = slope.sin_cos();
    let Ok(Pcurve::Projected(mut image)) = super::chart_pcurve_over(net, 0.0, 1.0, on, band())
    else {
        panic!("a net images as a projected one")
    };
    let ProjectedChart::Cone { nappe, .. } = image.chart else {
        panic!("a cone's image")
    };
    image.chart = ProjectedChart::Cone {
        sin,
        cos,
        radius,
        nappe,
    };
    let off = (0..=16)
        .map(|i| {
            let at = f64::from(i) / 16.0;
            let read = image.eval(at);
            on.eval(read.x, read.y).distance(net.eval(at))
        })
        .fold(0.0, f64::max);
    let f = Interval::from_f64;
    let net = net.fixture_at(geom_core::lift::Stated(f));
    let on = on.fixture_at(geom_core::lift::Stated(&f));
    let Ok(Pcurve::Projected(mut image)) =
        super::chart_pcurve_over(&net, f(0.0), f(1.0), &on, band())
    else {
        panic!("a net images as a projected one")
    };
    image.chart = ProjectedChart::Cone {
        sin: f(sin),
        cos: f(cos),
        radius: f(radius),
        nappe,
    };
    let lane = Some(crate::FittedLane::<Interval>::certified());
    let charged =
        super::PcurveCache::certify_projected(*image, f(0.0), f(1.0), &net, &on, band(), lane)
            .map(|held| held.certificate().envelope);
    (off, charged)
}

/// **A held radius moves `v` at the image's own sine**: an image whose radius
/// and slope are both another cone's is off by the one move times the other,
/// on walls so slender that the chart's sine hides it.
#[test]
fn a_moved_radius_is_charged_at_the_images_sine() {
    for (k, steeper, by) in [(1e-9, 1e-6, 1e-2), (1e-9, 1e-5, 1e-3), (1.2e-7, 2e-6, 1e-2)] {
        let scalars = (geom::ConeSlope::fixture(steeper), 1.0 + by);
        let on = Surface::Cone(twice(k).circle);
        let (off, charged) = off_and_charged(&quarter_net(k, 0.0), &on, scalars);
        assert!(
            charged.as_ref().map_or(true, |charged| *charged >= off),
            "k = {k:e}, written for {steeper:e} and {by:e} wider: off by {off:e}, {charged:?}"
        );
    }
}

/// **A slant direction's drift is levered at the chart's own slant**, not at
/// the `v` that the image writes: a parallel `0.4` of ε up the wall, whose
/// image is written half a radian steeper about a circle so much wider that
/// it reads `v = 0` there. The arc is short, so that its box is: a box on `v`
/// is as wide as the square of the arc.
#[test]
fn a_slants_drift_is_levered_where_the_chart_reads_it() {
    let (k, turned) = (0.25_f64, 0.5_f64);
    let cone = twice(k).circle;
    let up = 0.4 * band().zero();
    let (sin, cos) = cone.slope().sin_cos();
    let frame = cone.held_frame();
    let half = 0.5e-2 * band().zero().sqrt();
    let corner = |x: f64, y: f64| {
        let radial = frame.u_ref() * x + frame.v_ref() * y;
        frame.origin() + radial * (1.0 + up * sin) + frame.axis() * (up * cos)
    };
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
    let points = vec![
        corner(1.0, 0.0),
        corner(1.0, half.tan()),
        corner((2.0 * half).cos(), (2.0 * half).sin()),
    ];
    let net = geom::NurbsCurve3::new(knots.unwrap(), points, vec![1.0, half.cos(), 1.0]).unwrap();
    let steeper = geom::ConeSlope::fixture_half_angle(k.atan() + turned);
    let wider = up * turned.cos() / steeper.sin();
    let (off, charged) = off_and_charged(
        &Curve3::Nurbs(std::sync::Arc::new(net)),
        &Surface::Cone(cone),
        (steeper, 1.0 + wider),
    );
    let charged = charged.unwrap();
    assert!(
        off >= 0.99 * up && charged >= off,
        "{up:e} up, off by {off:e}, charged {charged:e}"
    );
}

/// **How far an image moves with its carrier is read off the parallel's own
/// radius**: a stored carrier `10⁻¹⁰` off the edge's is charged as much
/// fidelity from the held circle as from the apex.
#[test]
fn a_moved_carriers_fidelity_is_one_wherever_the_cone_is_held() {
    use super::HeldEnds as _;
    use super::projected::{INCIDENCE_CUTS, projected_envelope};
    let k = 0.25;
    let t = twice(k);
    let net = quarter_net(k, 0.5);
    let Curve3::Nurbs(stored) = &net else {
        unreachable!("the carrier is a net")
    };
    let off = t.circle.axis() * 1e-10;
    let points = stored.control().iter().map(|&p| p + off).collect();
    let moved = geom::NurbsCurve3::new(
        stored.knot_values().clone(),
        points,
        stored.weights().to_vec(),
    );
    let moved = Curve3::Nurbs(std::sync::Arc::new(moved.unwrap()));
    let read = [t.circle, t.apex].map(|cone| {
        let on = Surface::Cone(cone);
        let image = super::chart_pcurve_over(&net, 0.0, 1.0, &on, band()).unwrap();
        let image = image.projected().unwrap();
        let (terms, _) = projected_envelope(
            image,
            0.0,
            1.0,
            &image.chart_box(0.0, 1.0),
            &moved,
            &on,
            band(),
            Some(crate::FittedLane::<f64>::certified()),
            super::Parts::Each(INCIDENCE_CUTS),
        )
        .unwrap();
        terms.0[super::EnvelopeTerm::Fidelity.slot()].hi()
    });
    assert!(
        read[0] >= 1e-10 && (read[0] - read[1]).abs() <= 1e-3 * read[1],
        "{read:?}"
    );
}

/// **A spline's projected image is one from each hold, bounded at a
/// rounding of the wall from a circle beside it**, however slender the
/// wall. From its apex the bound carries four roundings of the apex's
/// distance `1/k`: the wall's axis runs `(0, 0.6, 0.8)`, so a point's offset
/// across it is `0.8·y - 0.6·z` of an offset from the apex whose parts reach
/// `0.6/k` and `0.8/k`. The apex's placement, the two subtractions and the
/// two products each round that by up to `0.48·ε/k`, `ε` the machine's, and
/// the re-derived frame turns by a rounding about the apex. The stored apex is
/// itself that far off the wall's, and its cone off the net. So the image may
/// be refused from there where those reach the run's band, as on the most
/// slender wall at the default one, and nowhere else.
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
            let (rounded, far) = if further == t.slant {
                (4.0 * f64::EPSILON / k, t.far)
            } else {
                (0.0, 0.0)
            };
            let (image, envelope) = match read {
                Ok(read) => read,
                Err(_) if rounded >= band().zero() => continue,
                Err(e) => panic!("{what}: {e:?}"),
            };
            assert!(
                envelope <= 1e-13 + rounded,
                "{what}: bounded at {envelope:e}"
            );
            let boxed = image.chart_box(0.0, 1.0);
            for at in [0.0, 0.3, 1.0] {
                let read = image.eval(at);
                let slack = 1e-15 * (1.0 + further);
                assert!(
                    boxed.v_min - slack <= read.y && read.y <= boxed.v_max + slack,
                    "{what} at {at}: v = {} outside {boxed:?}",
                    read.y
                );
                let p = Surface::Cone(t.circle).eval(read.x, read.y - further);
                let off = p.distance(carrier.eval(at));
                assert!(off <= 1e-13 + 4.0 * far, "{what} at {at}: {off:e} off");
            }
        }
    }
}
