//! **A circle's general lane on a cylinder, cone and torus** (D3's lane
//! choice on a circle's class readings): a circle the incidence read
//! does not show off the chart, that is none of the chart's own circles
//! or whose class reading is in band, takes the projected image, whose
//! check-4 incidence term is `implicit::conic_form_sup` converted through
//! `projected::Meters`. A circle definitely off ends as its incidence
//! read. Every row holds at `f64` and at `Interval`, and at every ε of
//! the run.
//!
//! Built with `PCERT_RADIAL_PAIR_MUTANT` naming `circle-incidence`
//! (the incidence term dropped on these charts), the rows standing a
//! measured distance off the chart refuse, and so does the search.

use core::f64::consts::TAU;

use geom_core::Interval;
use geom_core::test_support::RawEnds as _;
use test_utils::fuzz;

use super::harmonic_sup_rows::{band, covers, sampled_residual, zero};
use super::*;

/// A class reading in band: the geometric mean of the band's two
/// thresholds, in metres.
pub(super) fn in_band() -> f64 {
    (band().zero() * band().escalate()).sqrt()
}

/// A chart-frame point or direction of `surface`, in the world.
pub(super) fn world(surface: &Surface<f64>, p: Vec3<f64>) -> Point3<f64> {
    let Some((o, e)) = projected::chart_frame(surface) else {
        unreachable!("the rows' charts are analytic")
    };
    o + e[0] * p.x + e[1] * p.y + e[2] * p.z
}

pub(super) fn world_dir(surface: &Surface<f64>, v: Vec3<f64>) -> Vec3<f64> {
    world(surface, v) - world(surface, Vec3::zero())
}

/// The circle of centre `c`, in the plane of the orthonormal `u`, `v`,
/// of radius `r`, all in `surface`'s chart frame.
fn framed_circle(
    surface: &Surface<f64>,
    c: Vec3<f64>,
    u: Vec3<f64>,
    v: Vec3<f64>,
    r: f64,
) -> Curve3<f64> {
    let (u, v) = (world_dir(surface, u), world_dir(surface, v));
    Curve3::circle(
        world(surface, c),
        u.cross(v).normalize(),
        geom_core::Size::fixture(r),
        u.normalize(),
    )
}

pub(super) fn cone(half_angle: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            Point3::new(0.3, -0.2, 0.5),
            Vec3::new(0.2, 0.1, 1.0).normalize(),
            Vec3::new(1.0, 0.0, -0.2).normalize(),
        ),
        geom::ConeSlope::fixture_half_angle(half_angle),
    ))
}

pub(super) fn torus(major: f64, minor: f64) -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(
            Point3::new(-0.4, 0.7, 0.2),
            Vec3::new(0.0, 0.3, 1.0).normalize(),
            Vec3::unit_x(),
        ),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    }
}

pub(super) fn cylinder(radius: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.1, 0.2, -0.3),
            Vec3::new(-0.3, 0.0, 1.0).normalize(),
            Vec3::unit_y(),
        ),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    }
}

/// The circle nearest the section of the cone (half-angle `alpha`, on
/// the nappe `h`'s sign names) by the plane through the axis point at
/// height `h` tilted by `tau` about the frame's `x`: centred at the
/// section ellipse's centre, in its plane, its radius the mean of the
/// semi-axes. At `tau = 0` the rim at `h`; tilted, it leaves the cone to
/// second order in `tau`.
fn cone_section_circle(surface: &Surface<f64>, alpha: f64, h: f64, tau: f64) -> Curve3<f64> {
    let Some(circle) = section_circle(surface, alpha, h, tau) else {
        panic!("the plane cuts the cone in an ellipse")
    };
    circle
}

/// [`cone_section_circle`], or `None` where the plane cuts no ellipse
/// (a wide cone tilted past its opening cuts a hyperbola, whose minor
/// semi-axis reads NaN).
fn section_circle(surface: &Surface<f64>, alpha: f64, h: f64, tau: f64) -> Option<Curve3<f64>> {
    let (sa, ca) = alpha.sin_cos();
    let (st, ct) = tau.sin_cos();
    let n = Vec3::new(0.0, -st, ct);
    let sigma = h.signum();
    // The generators at azimuth ±π/2 of the nappe meet the plane at the
    // major axis's ends.
    let vertex = |s_phi: f64| {
        let g = Vec3::new(0.0, sa * s_phi, ca) * sigma;
        g * (h * ct / n.dot(g))
    };
    let (p, q) = (vertex(1.0), vertex(-1.0));
    let m = (p + q) * 0.5;
    let semi_major = (p - q).norm() * 0.5;
    let semi_minor = ((m.z * sa / ca).powi(2) - m.y.powi(2)).sqrt();
    let u = Vec3::unit_x();
    let v = (p - q).normalize();
    let r = 0.5 * (semi_major + semi_minor);
    r.is_finite().then(|| framed_circle(surface, m, u, v, r))
}

/// The cone's frame distance `|ρ cos α − σ z sin α|` of a world point.
pub(super) fn cone_distance(surface: &Surface<f64>, alpha: f64, p: Point3<f64>) -> f64 {
    let Some((o, e)) = projected::chart_frame(surface) else {
        unreachable!("a cone has a frame")
    };
    let w = p - o;
    let (x, y, z) = (w.dot(e[0]), w.dot(e[1]), w.dot(e[2]));
    (x.hypot(y) * alpha.cos() - z.abs() * alpha.sin()).abs()
}

pub(super) fn sampled_distance(
    carrier: &Curve3<f64>,
    distance: impl Fn(Point3<f64>) -> f64,
) -> f64 {
    (0..4096)
        .map(|i| distance(carrier.eval(f64::from(i) * TAU / 4096.0)))
        .fold(0.0, f64::max)
}

/// The tilt that stands [`cone_section_circle`] `target` off the cone:
/// its distance is quadratic in the tilt, so one probe scales it.
fn cone_tilt_for(surface: &Surface<f64>, alpha: f64, h: f64, target: f64) -> f64 {
    let probe = 1e-3;
    let at = sampled_distance(&cone_section_circle(surface, alpha, h, probe), |p| {
        cone_distance(surface, alpha, p)
    });
    probe * (target / at).sqrt()
}

/// The circle in the torus's crest plane `z = r` through the crest
/// circle's point at azimuth `phi`, its centre `delta` off the axis: the
/// crest's own parallel at `delta = 0`, otherwise none of the torus's
/// circles, `δ²/2r` off it at most.
fn crest_circle(surface: &Surface<f64>, delta: f64, phi: f64) -> Curve3<f64> {
    let Surface::Torus { ring, .. } = *surface else {
        unreachable!("a crest circle is a torus's")
    };
    let major_radius = ring.major_radius();
    let minor_radius = ring.minor_radius();
    let (s, c) = phi.sin_cos();
    let centre = Vec3::new(c, s, 0.0) * delta + Vec3::new(0.0, 0.0, minor_radius);
    framed_circle(
        surface,
        centre,
        Vec3::unit_x(),
        Vec3::unit_y(),
        major_radius,
    )
}

/// The image `chart_pcurve_over` derives over `span`, at `f64` and at
/// `Interval`.
pub(super) fn derived(
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    surface: &Surface<f64>,
) -> (
    Result<Pcurve<f64>, PcurveCertifyError>,
    Result<Pcurve<Interval>, PcurveCertifyError>,
) {
    let f = Interval::from_f64;
    (
        chart_pcurve_over(carrier, t0, t1, surface, band()),
        chart_pcurve_over(
            &carrier.fixture_at(geom_core::lift::Stated(f)),
            f(t0),
            f(t1),
            &surface.fixture_at(geom_core::lift::Stated(&f)),
            band(),
        ),
    )
}

/// The projected circle image certifies at both scalars, with envelopes
/// inside the band that cover the sampled residual; answers the `f64`
/// and `Interval` envelopes and the residual.
pub(super) fn certifies_projected(
    what: &str,
    carrier: &Curve3<f64>,
    span: (f64, f64),
    surface: &Surface<f64>,
) -> (f64, f64, f64) {
    let (at_f64, at_interval) = derived(carrier, span, surface);
    let image = at_f64.unwrap_or_else(|e| panic!("{what}: derives at f64: {e:?}"));
    let image_i = at_interval.unwrap_or_else(|e| panic!("{what}: derives at Interval: {e:?}"));
    assert!(
        image
            .projected()
            .is_some_and(|p| matches!(p.carrier(), projected::FramedCarrier::Conic { .. }))
            && image_i
                .projected()
                .is_some_and(|p| matches!(p.carrier(), projected::FramedCarrier::Conic { .. })),
        "{what}: takes the projected circle image at both scalars"
    );
    let f = Interval::from_f64;
    let cache = PcurveCache::certify(image.clone(), span.0, span.1, carrier, surface, band())
        .unwrap_or_else(|e| panic!("{what}: certifies at f64: {e:?}"));
    let cache_i = PcurveCache::certify(
        image_i,
        f(span.0),
        f(span.1),
        &carrier.fixture_at(geom_core::lift::Stated(f)),
        &surface.fixture_at(geom_core::lift::Stated(&f)),
        band(),
    )
    .unwrap_or_else(|e| panic!("{what}: certifies at Interval: {e:?}"));
    let (envelope, hi) = (
        cache.certificate().envelope,
        cache_i.certificate().envelope.hi(),
    );
    assert!(
        envelope < zero() && hi < zero(),
        "{what}: the envelopes {envelope:e} (f64) and {hi:e} (Interval) are inside the band"
    );
    let sup = sampled_residual(&image, span, carrier, surface, 4096);
    let slack = 64.0 * f64::EPSILON;
    assert!(
        envelope >= sup - slack && hi >= sup - slack,
        "{what}: the envelopes {envelope:e} (f64) and {hi:e} (Interval) cover the sampled \
         residual {sup:e}"
    );
    if sup > zero() / 2.0 {
        covers(what, &image, span, carrier, surface, envelope, hi);
    }
    (envelope, hi, sup)
}

/// The class reading lands in band: the closed-form derivation escalates
/// as a class reading.
pub(super) fn class_in_band(
    what: &str,
    carrier: &Curve3<f64>,
    span: (f64, f64),
    surface: &Surface<f64>,
) {
    let derivation = derive_harmonic(
        carrier,
        surface,
        Placement::over(span, carrier, surface),
        band(),
    );
    assert!(
        matches!(
            derivation,
            Err(PcurveCertifyError::Escalated {
                check: PcurveCheck::ChartClass,
                ..
            })
        ),
        "{what}: the class reading is in band: {derivation:?}"
    );
}

/// A circle of the cone that is no rim (a tilted section's nearest
/// circle, its tilt reading definite) stands `0.4·zero` off the cone and
/// certifies through the projected lane on both nappes, on a narrow and
/// a wide cone, over an arc across the azimuth window's cut and over a
/// whole turn; its envelope covers the residual, which is incidence
/// alone (red under `circle-incidence`).
#[test]
fn a_cone_circle_that_is_no_rim_certifies_through_the_projected_lane() {
    for alpha in [0.15, 1.1] {
        let surface = cone(alpha);
        for h in [2.0, -1.5] {
            let tau = cone_tilt_for(&surface, alpha, h, 0.4 * zero());
            let carrier = cone_section_circle(&surface, alpha, h, tau);
            let what = format!("α {alpha}, h {h}, τ {tau:e}");
            let Some(form) = carrier_harmonic(&carrier) else {
                unreachable!("a circle has a harmonic form")
            };
            let Surface::Cone(cone) = surface else {
                unreachable!("a cone")
            };
            let axis = cone.axis();
            assert!(
                harmonic_sup_scalar(form.a.dot(axis), form.b.dot(axis)) > band().escalate(),
                "{what}: the tilt reads definite"
            );
            for span in [(2.0, 4.5), (0.0, TAU)] {
                let (_, _, sup) = certifies_projected(
                    &format!("{what}, over {span:?}"),
                    &carrier,
                    span,
                    &surface,
                );
                assert!(sup > 0.2 * zero(), "{what}: stands off by {sup:e}");
            }
        }
    }
}

/// A torus crest circle (the crest plane's circle of radius `R` centred
/// off the axis, so none of the torus's circles) standing up to
/// `0.4·zero` off the tube certifies through the projected lane on a
/// ring torus, its tube channel's sector held, and names no iso family;
/// red under `circle-incidence`.
#[test]
fn a_torus_crest_circle_certifies_through_the_projected_lane() {
    for (major, minor) in [(2.0, 0.5), (1.0, 0.9)] {
        let surface = torus(major, minor);
        let delta = (0.8 * minor * zero()).sqrt();
        assert!(
            delta > band().escalate(),
            "the centre's offset reads definite"
        );
        for phi in [0.4, 3.0] {
            let carrier = crest_circle(&surface, delta, phi);
            let what = format!("R {major}, r {minor}, φ {phi}");
            assert_eq!(
                chart_iso_family(&carrier, (0.0, TAU), &surface, band())
                    .map(|r| r.map(|r| r.family)),
                Ok(None),
                "{what}: a crest circle's image is the general one, on no family"
            );
            for span in [(1.0, 3.9), (0.0, TAU)] {
                let (_, _, sup) = certifies_projected(
                    &format!("{what}, over {span:?}"),
                    &carrier,
                    span,
                    &surface,
                );
                assert!(sup > 0.2 * zero(), "{what}: stands off by {sup:e}");
            }
        }
    }
}

/// A circle whose class reading is in band takes the projected lane and
/// certifies: a rim whose tilt reads in band on the cone (both nappes)
/// and the torus (its outer equator, where an axial move is tangent to
/// the tube), and on the cylinder a circle whose radial amplitude reads
/// in band.
#[test]
fn an_in_band_rim_certifies_through_the_projected_lane() {
    let mut rows: Vec<(String, Surface<f64>, Curve3<f64>)> = Vec::new();
    for h in [1.2, -2.0] {
        let alpha = 0.6;
        let surface = cone(alpha);
        let rho = h.abs() * alpha.tan();
        let carrier = cone_section_circle(&surface, alpha, h, (in_band() / rho).asin());
        rows.push((format!("cone, h {h}"), surface, carrier));
    }
    {
        let surface = torus(2.0, 0.5);
        let rho = 2.5_f64;
        let tau = (in_band() / rho).asin();
        let (st, ct) = tau.sin_cos();
        let carrier = framed_circle(
            &surface,
            Vec3::zero(),
            Vec3::unit_x(),
            Vec3::new(0.0, ct, st),
            rho,
        );
        rows.push(("torus equator".into(), surface, carrier));
    }
    {
        // A tilted rim on a cylinder is a moving circle at any tilt,
        // which its closed form images; the reading a circle near the
        // wall can take in band is its radial amplitude, a circle of
        // in-band radius in the wall's tangent plane.
        let surface = cylinder(0.8);
        let carrier = framed_circle(
            &surface,
            Vec3::new(0.0, 0.8, 1.3),
            Vec3::unit_x(),
            Vec3::unit_z(),
            in_band(),
        );
        rows.push(("cylinder".into(), surface, carrier));
    }
    for (what, surface, carrier) in rows {
        for span in [(-0.7, 2.2), (0.5, 0.5 + TAU)] {
            class_in_band(&what, &carrier, span, &surface);
            if what == "cylinder" {
                band_scale_circle_mints(&carrier, span, &surface);
            } else {
                certifies_projected(&format!("{what}, over {span:?}"), &carrier, span, &surface);
            }
        }
    }
}

/// A circle of in-band radius: its projected image mints at both
/// scalars and check 4's envelope covers its sampled residual, but its
/// certificate escalates at check 2, on the carrier's own speed, as
/// every band-scale circle's does whatever its image.
fn band_scale_circle_mints(carrier: &Curve3<f64>, span: (f64, f64), surface: &Surface<f64>) {
    let (Ok(image), Ok(image_i)) = derived(carrier, span, surface) else {
        panic!("{span:?}: the band-scale circle mints at both scalars")
    };
    let f = Interval::from_f64;
    let lift = |c: &Curve3<f64>| c.fixture_at(geom_core::lift::Stated(f));
    for (scalar, certified) in [
        (
            "f64",
            PcurveCache::certify(image.clone(), span.0, span.1, carrier, surface, band()).err(),
        ),
        (
            "Interval",
            PcurveCache::certify(
                image_i.clone(),
                f(span.0),
                f(span.1),
                &lift(carrier),
                &surface.fixture_at(geom_core::lift::Stated(&f)),
                band(),
            )
            .err(),
        ),
    ] {
        assert!(
            matches!(
                certified,
                Some(PcurveCertifyError::Escalated {
                    check: PcurveCheck::ParamSpan,
                    ..
                })
            ),
            "{scalar}, {span:?}: escalates on the carrier's speed: {certified:?}"
        );
    }
    let (envelope, hi) = lemma_envelopes(&image, &image_i, carrier, span, surface)
        .unwrap_or_else(|e| panic!("{span:?}: check 4's terms: {e:?}"));
    let sup = sampled_residual(&image, span, carrier, surface, 4096);
    assert!(
        envelope >= sup - 64.0 * f64::EPSILON && hi >= sup && envelope < zero(),
        "{span:?}: the envelopes {envelope:e} (f64) and {hi:e} (Interval) cover the residual \
         {sup:e} inside the band"
    );
}

/// The projected lemma's envelope of an image over `span`
/// ([`projected::projected_envelope`], without check 4's placement pair,
/// which `projected::check_4_terms` adds), at `f64` and at `Interval`
/// (the latter's upper end), so a carrier whose certificate stops at an
/// earlier check still has its lemma read.
pub(super) fn lemma_envelopes(
    image: &Pcurve<f64>,
    image_i: &Pcurve<Interval>,
    carrier: &Curve3<f64>,
    span: (f64, f64),
    surface: &Surface<f64>,
) -> Result<(f64, f64), PcurveCertifyError> {
    let f = Interval::from_f64;
    let (Some(p), Some(p_i)) = (image.projected(), image_i.projected()) else {
        panic!("{span:?}: not a projected image")
    };
    let (terms, _) = projected::projected_envelope(
        p,
        span.0,
        span.1,
        &p.chart_box(span.0, span.1),
        carrier,
        surface,
        band(),
        None::<geom_core::NoLane>,
        crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
    )?;
    let (terms_i, _) = projected::projected_envelope(
        p_i,
        f(span.0),
        f(span.1),
        &p_i.chart_box(f(span.0), f(span.1)),
        &carrier.fixture_at(geom_core::lift::Stated(f)),
        &surface.fixture_at(geom_core::lift::Stated(&f)),
        band(),
        None::<geom_core::NoLane>,
        crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
    )?;
    Ok((terms.total().hi(), terms_i.total().hi()))
}

/// A circle definitely off its chart ends as its incidence read before
/// any lane (E1c): a tilted cone section standing `4·escalate` off, a
/// crest circle centred far off the axis, and a cylinder rim of the
/// wrong radius.
#[test]
fn a_circle_definitely_off_ends_as_its_incidence_read() {
    let cone = cone(0.5);
    let tau = cone_tilt_for(&cone, 0.5, 1.5, 4.0 * band().escalate());
    let torus = torus(2.0, 0.5);
    let cylinder = cylinder(1.0);
    for (what, surface, carrier) in [
        ("cone", &cone, cone_section_circle(&cone, 0.5, 1.5, tau)),
        ("torus", &torus, crest_circle(&torus, 0.05, 1.0)),
        (
            "cylinder",
            &cylinder,
            framed_circle(
                &cylinder,
                Vec3::zero(),
                Vec3::unit_x(),
                Vec3::unit_y(),
                1.0 + 4.0 * band().escalate(),
            ),
        ),
    ] {
        let (at_f64, at_interval) = derived(&carrier, (0.0, 2.0), surface);
        assert!(
            matches!(
                at_f64.as_ref().err().and_then(IncidenceRead::of),
                Some(IncidenceRead::Off(_))
            ) && matches!(
                at_interval.as_ref().err().and_then(IncidenceRead::of),
                Some(IncidenceRead::Off(_))
            ),
            "{what}: ends as its incidence read: {at_f64:?} / {at_interval:?}"
        );
    }
}

/// A chart's form at a world point, its factors read apart so the
/// near-zero one carries no cancellation of the other's size: at
/// `Interval` it encloses the exact form at every point of the point's
/// enclosure. The cylinder `(ρ − R)(ρ + R)`, the cone
/// `(ρ cos α − h sin α)(ρ cos α + h sin α)`, the sphere
/// `(|q| − R)(|q| + R)` and the torus
/// `((ρ − R)² + h² − r²)((ρ + R)² + h² − r²)`.
fn form_at<T: Real>(surface: &Surface<T>, p: Point3<T>) -> T {
    let split = |o: Point3<T>, axis: Vec3<T>| {
        let q = p - o;
        let h = q.dot(axis);
        let rho = (q - axis * h).norm();
        (q, rho, h)
    };
    match *surface {
        Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            let (_, rho, _) = split(origin, axis);
            (rho - radius.get()) * (rho + radius.get())
        }
        Surface::Cone(cone) => {
            let (apex, axis) = (cone.apex(), cone.axis());
            let (_, rho, h) = split(apex, axis);
            let (sa, ca) = cone.slope().sin_cos();
            (rho * ca - h * sa) * (rho * ca + h * sa)
        }
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            let q = (p - center).norm();
            (q - radius.get()) * (q + radius.get())
        }
        Surface::Torus { frame, ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis) = (frame.origin(), frame.axis());
            let (_, rho, h) = split(center, axis);
            let tube = |x: T| x.powi(2) + h.powi(2) - minor_radius.powi(2);
            tube(rho - major_radius) * tube(rho + major_radius)
        }
        _ => unreachable!("the rows' charts are the four a circle's lane reads"),
    }
}

/// The least magnitude an `Interval` encloses: `0` where it holds `0`.
fn least_magnitude(x: Interval) -> f64 {
    if x.lo() > 0.0 {
        x.lo()
    } else if x.hi() < 0.0 {
        -x.hi()
    } else {
        0.0
    }
}

/// `implicit::conic_form_sup`'s `f64` bound holds against the form
/// enclosed at `Interval` at dense points of the carrier (the exact form
/// of the carrier as stored is at least [`least_magnitude`] of each
/// enclosure there): thin tori's crest circles (`R` from 1 to 50, `r/R`
/// from `1e-2` to `1e-4`, standing `1e-12` to `1e-9` off, the reviewers'
/// probes on PR 6485), near-horn tori, needle and flat cones near their
/// apex, a sphere's tilted circle and a cylinder's tilted rim, each
/// placed far from the origin too.
#[test]
fn the_form_bound_covers_the_form_enclosed_at_interval() {
    let f = Interval::from_f64;
    let mut rows: Vec<(String, Surface<f64>, Curve3<f64>)> = Vec::new();
    for far in [0.0, 300.0] {
        let at = Point3::new(0.3 + far, -0.7, 0.2 + 0.5 * far);
        let axis = Vec3::new(0.2, -0.4, 1.0).normalize();
        let u_ref = axis.cross(Vec3::unit_x()).normalize();
        for (major, ratio) in [
            (1.0, 1e-2),
            (5.0, 1e-3),
            (20.0, 1e-2),
            (50.0, 1e-4),
            (50.0, 1e-2),
            (2.0, 1.0 - 1e-5),
            (3.0, 0.5),
        ] {
            let surface = Surface::Torus {
                frame: geom::Frame::new(at, axis, u_ref),
                ring: geom::RingTorus::fixture(major, major * ratio, geom_core::Tol::witness()),
            };
            for target in [1e-12, 2e-10, 1e-9] {
                let delta = (2.0 * major * ratio * target).sqrt();
                let c = Vec3::new(0.7 * delta, 0.714 * delta, major * ratio);
                rows.push((
                    format!("torus R {major}, r/R {ratio:e}, off {target:e}, far {far}"),
                    surface.clone(),
                    framed_circle(&surface, c, Vec3::unit_x(), Vec3::unit_y(), major),
                ));
            }
        }
        for (alpha, h) in [(0.003, 1e-4), (1.567, 1e-4), (0.6, 2.0)] {
            let surface = Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(at, axis, u_ref),
                geom::ConeSlope::fixture_half_angle(alpha),
            ));
            rows.push((
                format!("cone α {alpha}, h {h:e}, far {far}"),
                surface.clone(),
                cone_section_circle(&surface, alpha, h, 1e-5),
            ));
        }
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(at, axis, u_ref),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        let (st, ct) = 0.3_f64.sin_cos();
        rows.push((
            format!("sphere, far {far}"),
            sphere.clone(),
            framed_circle(
                &sphere,
                Vec3::new(0.0, -0.6 * st, 0.6 * ct),
                Vec3::unit_x(),
                Vec3::new(0.0, ct, st),
                (4.0_f64 - 0.36).sqrt(),
            ),
        ));
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(at, axis, u_ref),
            radius: geom::Radius::fixture(0.7, geom_core::Tol::witness()),
        };
        rows.push((
            format!("cylinder, far {far}"),
            wall.clone(),
            framed_circle(
                &wall,
                Vec3::new(0.0, 0.0, 0.4),
                Vec3::unit_x(),
                Vec3::new(0.0, ct, st),
                0.7,
            ),
        ));
    }
    for (what, surface, carrier) in rows {
        let Some(conic) = carrier.conic() else {
            unreachable!("the rows are circles")
        };
        let Some(bound) = crate::implicit::conic_form_sup(&surface, conic) else {
            unreachable!("the rows' charts have a form along a conic")
        };
        let (carrier_i, surface_i) = (
            carrier.fixture_at(geom_core::lift::Stated(f)),
            surface.fixture_at(geom_core::lift::Stated(&f)),
        );
        let exact = (0..2048)
            .map(|i| {
                let t = f(f64::from(i) * TAU / 2048.0);
                least_magnitude(form_at(&surface_i, carrier_i.eval(t)))
            })
            .fold(0.0, f64::max);
        assert!(
            bound >= exact,
            "{what}: the f64 bound {bound:e} is under the form's enclosed magnitude {exact:e}"
        );
    }
}

/// **Whether a cone section's form holds the exact form within its own
/// bound** at 64 parameters round the turn: `implicit::conic_cone_form`'s
/// value times its `per`, against the exact rational
/// `cos²α·|⊥q|² − sin²α·(q·â)²` of the stored inputs, `q = C(θ) − apex`
/// summed from the stored centre with the scalar's own `(cos θ, sin θ)`
/// read as exact (`v = n × u` exactly), and `cos²α = 1/(1 + k²)`,
/// `sin²α = k²·cos²α` of the stored slope `k`, rational in it. Returned with
/// the widest bound read.
pub(super) fn cone_form_within(surface: &Surface<f64>, carrier: &Curve3<f64>) -> (bool, f64) {
    use crate::exact_q::Q;
    let Surface::Cone(cone) = *surface else {
        unreachable!("a cone row")
    };
    let slope = cone.slope();
    let (apex, axis) = (cone.apex(), cone.axis());
    let Some(conic) = carrier.conic() else {
        unreachable!("a circle row")
    };
    let h = crate::implicit::conic_cone_form(
        conic,
        geom::Line {
            origin: apex,
            dir: geom::stated_direction(axis),
        },
        slope,
    );
    let frame = conic.frame();
    let (a, b) = conic.semi_axes();
    let ax = q3(axis);
    let perp = |x: &Q3| {
        let along = q_dot(&ax, x);
        [
            x[0].sub(&ax[0].mul(&along)),
            x[1].sub(&ax[1].mul(&along)),
            x[2].sub(&ax[2].mul(&along)),
        ]
    };
    let d = q_sub(
        &q3(frame.origin() - Point3::origin()),
        &q3(apex - Point3::origin()),
    );
    let u = q3(frame.u_ref());
    let v = if std::env::var("REVIEW_V").is_ok() {
        q3(frame.v_ref())
    } else {
        q_cross(&q3(frame.axis()), &u)
    };
    let k = Q::of(slope.get());
    let k2 = k.mul(&k);
    let cc = Q::of(1.0).div(&Q::of(1.0).add(&k2));
    let ss = k2.mul(&cc);
    form_values_within(&h, |c, s| {
        let q: Q3 = core::array::from_fn(|i| {
            d[i].add(&Q::of(a).mul(&u[i]).mul(&c))
                .add(&Q::of(b).mul(&v[i]).mul(&s))
        });
        let (w, hh) = (perp(&q), q_dot(&q, &ax));
        let (wall, height) = (q_dot(&w, &w), hh.mul(&hh));
        vec![cc.mul(&wall).sub(&ss.mul(&height))]
    })
}

/// **Whether a form's values hold every exact value `exact` states at 64
/// parameters round the turn, each within its own bound**: the value
/// read at `θ` ([`geom::ConicPoly::value_at`]) times `per`, against
/// `exact(cos θ, sin θ)` at the scalar's own sine and cosine, read as
/// exact. Returned with the widest bound read, in the form's units.
fn form_values_within(
    form: &crate::ConicForm<f64>,
    exact: impl Fn(crate::exact_q::Q, crate::exact_q::Q) -> Vec<crate::exact_q::Q>,
) -> (bool, f64) {
    use crate::exact_q::Q;
    let mut widest = 0.0_f64;
    let mut held = true;
    for i in 0..64 {
        let t = f64::from(i) * TAU / 64.0;
        let (s, c) = geom_core::Real::sin_cos(t);
        let got = form.f.value_at(t);
        // The bound in the form's units, past the product's own rounding.
        let bound = got.error * form.per * (1.0 + 1e-12);
        widest = widest.max(bound);
        let value = Q::of(got.value).mul(&Q::of(form.per));
        held &= exact(Q::of(c), Q::of(s))
            .iter()
            .all(|e| value.sub(e).abs().le(&Q::of(bound)));
    }
    (held, widest)
}

/// **A cone section's form stays within its bound**, exactly:
/// [`cone_form_within`] over the delta verifier's needle
/// (`α 0.003`, a section at height 1 tilted `1e-7`, the apex `1e5` off
/// the origin, whose 50-digit distance from the cone is `2.72e-12` m)
/// and 600 draws of its coefficient search on PR 6485 (needle, wide and
/// middling cones, the apex at the origin or up to `1e5` off it,
/// sections at heights `1e-4` to `1e3` of either nappe, level or tilted
/// up to `1e-2`; a draw tilted past a wide cone's opening is skipped).
/// `curve_face::conic_quadric` reads this form and its bounds, so the
/// row is its too.
#[test]
fn a_cone_sections_form_stays_within_its_bound() {
    let mut rows: Vec<(String, Surface<f64>, Curve3<f64>)> = Vec::new();
    let needle = |far: f64, axis: Vec3<f64>, u_ref: Vec3<f64>, alpha: f64| {
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.3 + far, -0.7 - 0.6 * far, 0.2 + 0.5 * far),
                axis,
                u_ref,
            ),
            geom::ConeSlope::fixture_half_angle(alpha),
        ))
    };
    let axis = Vec3::new(0.2, -0.4, 1.0).normalize();
    let surface = needle(1e5, axis, axis.cross(Vec3::unit_x()).normalize(), 0.003);
    rows.push((
        "the verifier's needle".into(),
        surface.clone(),
        cone_section_circle(&surface, 0.003, 1.0, 1e-7),
    ));
    let mut s = fuzz::start("pcurve_cache::circle_lane_rows::cone_coefficients");
    for i in 0..600 {
        let alpha = match s.below(3) {
            0 => s.log_uniform(1e-4, 0.05),
            1 => s.range(1.52, core::f64::consts::FRAC_PI_2 - 1e-4),
            _ => s.range(0.05, 1.5),
        };
        let far = if s.below(2) == 0 {
            0.0
        } else {
            s.log_uniform(1.0, 1e5)
        };
        let axis =
            Vec3::new(s.range(-1.0, 1.0), s.range(-1.0, 1.0), s.range(-1.0, 1.0)).normalize();
        let u_ref = axis.cross(Vec3::new(0.3, 1.0, -0.2)).normalize();
        let surface = needle(far, axis, u_ref, alpha);
        let h = s.log_uniform(1e-4, 1e3) * if s.below(2) == 0 { 1.0 } else { -1.0 };
        let tau = if s.below(2) == 0 {
            0.0
        } else {
            s.log_uniform(1e-9, 1e-2)
        };
        if let Some(carrier) = section_circle(&surface, alpha, h, tau) {
            rows.push((
                format!("draw {i}: α {alpha:e}, far {far:e}, h {h:e}, τ {tau:e}"),
                surface,
                carrier,
            ));
        }
    }
    for (what, surface, carrier) in rows {
        let (within, charge) = cone_form_within(&surface, &carrier);
        assert!(
            within,
            "{what}: the form is off the exact one past its bound (widest {charge:e})"
        );
    }
}

/// The verifier's needle (the row above): its `f64` projected envelope
/// covers its 50-digit distance from the cone, `2.7234227197864185e-12`
/// m, and so does its `Interval` envelope's upper end, the end the
/// certificate reads.
#[test]
fn a_needle_cones_far_section_is_covered_at_its_50_digit_distance() {
    let far = 1e5;
    let axis = Vec3::new(0.2, -0.4, 1.0).normalize();
    let surface = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            Point3::new(0.3 + far, -0.7 - 0.6 * far, 0.2 + 0.5 * far),
            axis,
            axis.cross(Vec3::unit_x()).normalize(),
        ),
        geom::ConeSlope::fixture_half_angle(0.003),
    ));
    let carrier = cone_section_circle(&surface, 0.003, 1.0, 1e-7);
    let exact = 2.723_422_719_786_418_5e-12;
    let b = band();
    let p = projected::project(&carrier, Some((0.0, TAU)), &surface, b)
        .unwrap_or_else(|e| panic!("the section projects: {e:?}"));
    let (t, _) = projected::projected_envelope(
        &p,
        0.0,
        TAU,
        &p.chart_box(0.0, TAU),
        &carrier,
        &surface,
        b,
        None::<geom_core::NoLane>,
        crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
    )
    .unwrap_or_else(|e| panic!("the envelope reads: {e:?}"));
    assert!(
        t.total().hi() >= exact,
        "f64 envelope {:e} under the 50-digit distance {exact:e}",
        t.total().hi()
    );
    let f = Interval::from_f64;
    let (ci, si) = (
        carrier.fixture_at(geom_core::lift::Stated(f)),
        surface.fixture_at(geom_core::lift::Stated(&f)),
    );
    let pi = projected::project(&ci, Some((f(0.0), f(TAU))), &si, b)
        .unwrap_or_else(|e| panic!("the section projects at Interval: {e:?}"));
    let (ti, _) = projected::projected_envelope(
        &pi,
        f(0.0),
        f(TAU),
        &pi.chart_box(f(0.0), f(TAU)),
        &ci,
        &si,
        b,
        None::<geom_core::NoLane>,
        crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
    )
    .unwrap_or_else(|e| panic!("the envelope reads at Interval: {e:?}"));
    // The certificate reads an enclosure's envelope by its upper end
    // (`certifies_projected`); its lower end need not bound.
    assert!(
        ti.total().hi() >= exact,
        "Interval envelope {:?} under the 50-digit distance {exact:e}",
        ti.total()
    );
}

/// **Every sector channel of a lane choice's own image ends "not yet"**,
/// not only the lever (the delta verifier's note on PR 6485: the one
/// home relabels every `SectorRefused` of the mint's fresh image, since
/// a sector is the pose's). A wall's rim circle projected over `2.5`
/// rad, read as one piece (`envelope_lemma_fuzz`'s grazing row, on a
/// circle): the piece's box reaches the axis, so its azimuth sector
/// refuses, `SectorRefused { Azimuth }`, at `f64` and at `Interval`,
/// and [`minted_refusal`] reads it as `LaneGap::Pose { Azimuth }`, ending
/// "not yet" at a build and at rest, never a defect or a tolerance offer.
#[test]
fn a_lane_choices_azimuth_refusal_ends_not_yet() {
    use crate::recourse::Reading;
    const SPAN: f64 = 2.5;
    let b = band();
    let f = Interval::from_f64;
    let surface = cylinder(0.7);
    let carrier = framed_circle(
        &surface,
        Vec3::new(0.0, 0.0, 0.4),
        Vec3::unit_x(),
        Vec3::unit_y(),
        0.7,
    );
    let one_piece = || {
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, SPAN, SPAN], 1)
            .unwrap_or_else(|e| panic!("one piece: {e:?}"))
    };
    let azimuth = |refused: &PcurveCertifyError| {
        matches!(
            refused,
            PcurveCertifyError::SectorRefused {
                channel: projected::SectorChannel::Azimuth,
                ..
            }
        )
    };
    let pose = |minted: &PcurveCertifyError| {
        matches!(
            minted,
            PcurveCertifyError::NoGeneralLane {
                gap: LaneGap::Pose {
                    channel: projected::SectorChannel::Azimuth,
                    ..
                },
                ..
            }
        )
    };
    let mut image = projected::project(&carrier, Some((0.0, SPAN)), &surface, b)
        .unwrap_or_else(|e| panic!("the rim projects: {e:?}"));
    image.breaks = one_piece();
    image.azimuth.truncate(1);
    let Err(refused) = PcurveCache::certify_projected(
        image.clone(),
        0.0,
        SPAN,
        &carrier,
        &surface,
        b,
        None::<geom_core::NoLane>,
    ) else {
        panic!("a piece reaching the axis certified")
    };
    assert!(azimuth(&refused), "f64: {refused:?}");
    let minted = minted_refusal(
        refused,
        &Pcurve::Projected(Box::new(image)),
        &carrier,
        &surface,
    );
    assert!(pose(&minted), "f64: {minted:?}");
    for reading in [Reading::Build, Reading::AtRest] {
        let ending = minted.ending(reading);
        assert!(
            ending.starts_with(geom_core::NOT_YET_ENDING),
            "{reading:?}: {ending}"
        );
        for not in ["defect", "tolerance"] {
            assert!(!ending.contains(not), "{reading:?}: {ending}");
        }
    }
    let (ci, si) = (
        carrier.fixture_at(geom_core::lift::Stated(f)),
        surface.fixture_at(geom_core::lift::Stated(&f)),
    );
    let mut image_i = projected::project(&ci, Some((f(0.0), f(SPAN))), &si, b)
        .unwrap_or_else(|e| panic!("the rim projects at Interval: {e:?}"));
    image_i.breaks = one_piece();
    image_i.azimuth.truncate(1);
    let Err(refused_i) = PcurveCache::certify_projected(
        image_i.clone(),
        f(0.0),
        f(SPAN),
        &ci,
        &si,
        b,
        None::<geom_core::NoLane>,
    ) else {
        panic!("a piece reaching the axis certified at Interval")
    };
    assert!(azimuth(&refused_i), "Interval: {refused_i:?}");
    let minted_i = minted_refusal(refused_i, &Pcurve::Projected(Box::new(image_i)), &ci, &si);
    assert!(pose(&minted_i), "Interval: {minted_i:?}");
}

/// **A circle's or a cone line's projected envelope covers its
/// residual** (a counterexample search; the seed varies). Each draw
/// places a chart at a random scale and axis, at the origin or up to
/// `1e3` from it, and a carrier near it, and mints its projected image
/// directly (`projected::project`, past the class readings, so a carrier
/// at any distance is read):
///
/// - a cone of half-angle `0.003` to `1.567` and a tilted section's
///   nearest circle at a height down to `1e-4` of the scale, standing up
///   to `0.9·zero` off, or tilted in band, or far off;
/// - a torus with `r/R` from `1e-3` to `1 − 1e-5`, and a crest circle (top
///   or bottom) standing up to `0.9·zero` or far off, or a parallel at a
///   random tube angle tilted in band or past it;
/// - a cylinder and a circle of in-band radius on its wall, or a rim
///   tilted and resized;
/// - a ruling of the cone anchored at the apex's height within the band
///   or past it, read over a segment starting as near the apex as `1e-6`
///   of the scale.
///
/// Each carrier is moved by an offset inside the zero band, and a circle
/// read over a random arc that may cross the azimuth window's cut or
/// make a whole turn. Wherever check 4 reads the envelope, its `f64` and
/// `Interval` envelopes cover the densely sampled residual. Red under
/// `circle-incidence`.
#[test]
fn a_circles_projected_envelope_covers_its_residual() {
    let mut s = fuzz::start("pcurve_cache::circle_lane_rows::search");
    let b = band();
    let f = Interval::from_f64;
    let mut tally = [[0usize; 3]; 4];
    let sign = |s: &mut fuzz::Rng| if s.below(2) == 0 { 1.0 } else { -1.0 };
    // A distance off the chart: inside the zero band, or past it.
    let off = |s: &mut fuzz::Rng| {
        if s.below(3) == 0 {
            s.log_uniform(b.escalate(), 1e-4)
        } else {
            b.zero() * s.range(0.01, 0.9)
        }
    };
    for trial in 0..fuzz::scaled(300) {
        let scale = s.log_uniform(0.05, 20.0);
        let far = if s.below(2) == 0 {
            0.0
        } else {
            s.log_uniform(1.0, 1e3)
        };
        let place = Point3::new(far, -0.5 * far, 0.3 * far);
        let axis = Vec3::new(s.range(-1.0, 1.0), s.range(-1.0, 1.0), 1.0).normalize();
        let u_ref = axis.cross(Vec3::new(0.3, 1.0, -0.2)).normalize();
        let chart = s.below(4);
        let (surface, carrier) = match chart {
            0 => {
                let alpha = s.log_uniform(0.003, 1.567);
                let surface = Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(place, axis, u_ref),
                    geom::ConeSlope::fixture_half_angle(alpha),
                ));
                let h = s.log_uniform(1e-4, 2.0) * scale * sign(&mut s);
                let tau = if s.below(2) == 0 {
                    cone_tilt_for(&surface, alpha, h, off(&mut s))
                } else {
                    s.range(b.zero(), b.escalate()) / (h.abs() * alpha.tan())
                };
                // The section circle is read off the plane's cut of one
                // nappe, an ellipse only while the plane's tilt stays
                // under the generators' `π/2 − α` from it; at a half-angle
                // near `π/2` the scaled tilt can pass that and cut a
                // hyperbola, which has no mean semi-axis. Capped at nine
                // tenths of it, so the cut is always an ellipse.
                let tau = tau.min(0.9 * (core::f64::consts::FRAC_PI_2 - alpha));
                (
                    surface.clone(),
                    cone_section_circle(&surface, alpha, h, tau),
                )
            }
            1 => {
                let ratio = if s.below(2) == 0 {
                    s.log_uniform(1e-3, 0.5)
                } else {
                    1.0 - s.log_uniform(1e-5, 0.5)
                };
                let (major, minor) = (scale, scale * ratio);
                let surface = Surface::Torus {
                    frame: geom::Frame::new(place, axis, u_ref),
                    ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
                };
                let carrier = if s.below(2) == 0 {
                    let delta = (2.0 * minor * off(&mut s)).sqrt();
                    let phi = s.range(-3.1, 3.1);
                    let centre = Vec3::new(phi.cos(), phi.sin(), 0.0) * delta
                        + Vec3::new(0.0, 0.0, minor * sign(&mut s));
                    framed_circle(&surface, centre, Vec3::unit_x(), Vec3::unit_y(), major)
                } else {
                    let theta = s.range(-3.1, 3.1);
                    let (z, rho) = (minor * theta.sin(), major + minor * theta.cos());
                    let tau = (off(&mut s) / rho).min(0.5).asin();
                    let (st, ct) = tau.sin_cos();
                    framed_circle(
                        &surface,
                        Vec3::new(0.0, 0.0, z),
                        Vec3::unit_x(),
                        Vec3::new(0.0, ct, st),
                        rho,
                    )
                };
                (surface, carrier)
            }
            2 => {
                let radius = scale;
                let surface = Surface::Cylinder {
                    frame: geom::Frame::new(place, axis, u_ref),
                    radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
                };
                let carrier = if s.below(2) == 0 {
                    let phi = s.range(-3.1, 3.1);
                    let (sp, cp) = phi.sin_cos();
                    let psi = s.range(-1.5, 1.5);
                    let tangent = Vec3::new(-sp, cp, 0.0);
                    framed_circle(
                        &surface,
                        Vec3::new(cp * radius, sp * radius, s.range(-1.0, 1.0) * scale),
                        tangent * psi.cos() + Vec3::unit_z() * psi.sin(),
                        Vec3::unit_z() * psi.cos() - tangent * psi.sin(),
                        s.range(b.zero(), b.escalate()),
                    )
                } else {
                    let tau = (off(&mut s) / radius).min(0.5).asin();
                    let (st, ct) = tau.sin_cos();
                    framed_circle(
                        &surface,
                        Vec3::new(0.0, 0.0, s.range(-1.0, 1.0) * scale),
                        Vec3::unit_x(),
                        Vec3::new(0.0, ct, st),
                        radius + sign(&mut s) * off(&mut s),
                    )
                };
                (surface, carrier)
            }
            _ => {
                let alpha = s.log_uniform(0.003, 1.567);
                let surface = Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(place, axis, u_ref),
                    geom::ConeSlope::fixture_half_angle(alpha),
                ));
                let (sa, ca) = alpha.sin_cos();
                let phi = s.range(-3.1, 3.1);
                let g = Vec3::new(sa * phi.cos(), sa * phi.sin(), ca) * sign(&mut s);
                let h = if s.below(2) == 0 {
                    s.range(b.zero(), b.escalate())
                } else {
                    off(&mut s)
                } * sign(&mut s);
                // `world_dir` is a difference of two placed points, unit
                // only to their rounding.
                let carrier = Curve3::line(
                    world(&surface, g * (h / ca)),
                    geom_core::UnitVec3::along(world_dir(&surface, g)),
                );
                (surface, carrier)
            }
        };
        let offset = Vec3::new(s.range(-1.0, 1.0), s.range(-1.0, 1.0), s.range(-1.0, 1.0))
            * (0.3 * b.zero() * f64::from(u8::from(s.below(2) == 0)));
        let (carrier, t0, t1) = match carrier {
            Curve3::Circle(conic_k) => {
                let (center, n, x) = (
                    conic_k.frame().origin(),
                    conic_k.frame().axis(),
                    conic_k.frame().u_ref(),
                );
                let radius = conic_k.radius();
                let t0 = s.range(-4.0, 4.0);
                let t1 = t0
                    + if s.below(4) == 0 {
                        TAU
                    } else {
                        s.range(0.2, 6.0)
                    };
                (
                    Curve3::circle(center + offset, n, geom_core::Size::fixture(radius), x),
                    t0,
                    t1,
                )
            }
            Curve3::Line(geom::Line { origin, dir }) => {
                let t0 = s.log_uniform(1e-6, 1.0) * scale;
                let t1 = t0 + s.log_uniform(1e-2, 3.0) * scale;
                (Curve3::line(origin + offset, dir), t0, t1)
            }
            _ => unreachable!("the draws are circles and lines"),
        };
        let context = || {
            format!(
                "trial {trial}, chart {chart}, scale {scale:e}, far {far:e}, span ({t0}, {t1}), \
                 carrier {carrier:?} on {surface:?} — {}",
                fuzz::replay()
            )
        };
        let (Ok(image), Ok(image_i)) = (
            projected::project(&carrier, Some((t0, t1)), &surface, b),
            projected::project(
                &carrier.fixture_at(geom_core::lift::Stated(f)),
                Some((f(t0), f(t1))),
                &surface.fixture_at(geom_core::lift::Stated(&f)),
                b,
            ),
        ) else {
            tally[chart][0] += 1;
            continue;
        };
        let (image, image_i) = (
            Pcurve::Projected(Box::new(image)),
            Pcurve::Projected(Box::new(image_i)),
        );
        let Ok((envelope, hi)) = lemma_envelopes(&image, &image_i, &carrier, (t0, t1), &surface)
        else {
            tally[chart][1] += 1;
            continue;
        };
        tally[chart][2] += 1;
        let sup = sampled_residual(&image, (t0, t1), &carrier, &surface, 2048);
        let noise = 16.0 * f64::EPSILON * (scale + far);
        assert!(
            envelope >= sup - noise && hi >= sup - noise,
            "{}: envelopes {envelope:e} / {hi:e} under the residual {sup:e}",
            context()
        );
    }
    for (chart, [none, refused, read]) in tally.iter().enumerate() {
        println!(
            "[fuzz] circle_lane_rows::search, chart {chart}: {none} took no projected image, \
             {refused} refused at check 4, {read} read check 4's envelope"
        );
    }
}

/// The mint's image of `carrier` over `span`, certified as the mint
/// certifies its own image ([`minted_refusal`]), at `f64` and at
/// `Interval`: the envelope's upper end, or the refusal.
fn minted_and_certified(
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    surface: &Surface<f64>,
) -> [Result<f64, PcurveCertifyError>; 2] {
    let f = Interval::from_f64;
    let (c, s) = (
        carrier.fixture_at(geom_core::lift::Stated(f)),
        surface.fixture_at(geom_core::lift::Stated(&f)),
    );
    [
        chart_pcurve_over(carrier, t0, t1, surface, band()).and_then(|image| {
            PcurveCache::certify(image.clone(), t0, t1, carrier, surface, band())
                .map(|cache| cache.certificate().envelope)
                .map_err(|e| minted_refusal(e, &image, carrier, surface))
        }),
        chart_pcurve_over(&c, f(t0), f(t1), &s, band()).and_then(|image| {
            PcurveCache::certify(image.clone(), f(t0), f(t1), &c, &s, band())
                .map(|cache| cache.certificate().envelope.hi())
                .map_err(|e| minted_refusal(e, &image, &c, &s))
        }),
    ]
}

/// Whether a refusal ends lever-only "not yet", never a tolerance offer
/// or a defect, at a build and at rest.
fn ends_not_yet(e: &PcurveCertifyError) -> bool {
    use crate::recourse::Reading;
    [Reading::Build, Reading::AtRest].into_iter().all(|at| {
        let ending = e.ending(at);
        ending.starts_with(geom_core::NOT_YET_ENDING)
            && !ending.contains(geom_core::KERNEL_LIMIT_RECOURSE)
            && !ending.contains("tolerance")
    })
}

/// **A lane choice's envelope refusal ends "not yet"** (D3: a lane choice
/// refuses with its pose as its lever, never a tolerance offer), at
/// `f64` and at `Interval`:
///
/// - a ruling of the reviewers' needle cone (half-angle `0.016`), standing
///   `0.13·zero` off, read from `9e-4` of the apex: its incidence is
///   converted on parts halved where the cone's lever spreads, so it
///   certifies at `f64`, its envelope over the residual, and at
///   `Interval` too but where its enclosures' width, read through the
///   fidelity term's lever (the part's box's slant over its least
///   radius, the box's spread rather than the pose's, filed as
///   `work/pcert/the-cones-fidelity-lever-reads-the-boxs-spread-not-the-poses.md`),
///   reaches the band, where it ends "not yet";
/// - a crest circle on a near-horn torus (`r = R − 1e-5`, at an ε whose
///   band reads it a ring), whose fidelity
///   reads the tube's core `1e-5` away: at `Interval` its envelope lands
///   in band, the lane's escalation (`GeneralLane`);
/// - a chord of a cylinder dipping `0.6·zero` inside the wall (a line
///   shown off its rulings, so the general lane), whose Bernstein bound
///   reads the dip twice over: its envelope refuses or lands in band at
///   both scalars, ending as the lane's gap.
#[test]
fn a_lane_choices_envelope_refusal_ends_not_yet() {
    // The reviewers' needle cone and span, with a ruling of it anchored
    // at the apex's height within the band and standing `0.13·zero` off
    // (their pose stood a fixed `1.298e-10` off, at 60 digits: past the
    // band at a smaller ε, where its incidence read ends it first).
    let apex = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            Point3::origin(),
            Vec3::new(
                0.036582851423955946,
                -0.3691082383934535,
                -0.9286661420186344,
            ),
            Vec3::new(-0.7808453755737287, -0.590498825246728, 0.203940277599489),
        ),
        geom::ConeSlope::fixture_half_angle(0.016142392389299435),
    ));
    let (sa, ca) = 0.016142392389299435_f64.sin_cos();
    let phi = 1.9_f64;
    let g = Vec3::new(sa * phi.cos(), sa * phi.sin(), ca);
    let normal = Vec3::new(ca * phi.cos(), ca * phi.sin(), -sa);
    let line = Curve3::line(
        world(&apex, g * (in_band() / ca) + normal * (0.13 * zero())),
        geom::stated_direction(world_dir(&apex, g)),
    );
    let span = (0.0009067415940370447, 2.4187216369829954);
    let image = chart_pcurve_over(&line, span.0, span.1, &apex, band())
        .unwrap_or_else(|e| panic!("the apex ruling mints: {e:?}"));
    let sup = sampled_residual(&image, span, &line, &apex, 4096);
    // At `Interval` the fidelity's Lipschitz bound near the apex
    // (`1 + v·sin α/ρ`, some thousands here) multiplies the enclosures'
    // own width, which at a small ε reaches the band: the lane's "not
    // yet", the apex's pose its lever.
    for (scalar, got) in ["f64", "Interval"]
        .into_iter()
        .zip(minted_and_certified(&line, span, &apex))
    {
        match got {
            Ok(envelope) => assert!(
                envelope >= sup && envelope < zero(),
                "apex ruling, {scalar}: the envelope {envelope:e} covers the residual {sup:e}"
            ),
            Err(e) => assert!(
                scalar == "Interval" && ends_not_yet(&e),
                "apex ruling, {scalar}: certifies, or at Interval ends not yet: {e:?}"
            ),
        }
    }

    // The near-horn torus exists only where the run's band reads its
    // ring `1e-5` past the band (a torus holds a ring, `geom::RingTorus`).
    if geom::RingTorus::new(1.0, 1.0 - 1e-5, band()).is_ok() {
        let horn = torus(1.0, 1.0 - 1e-5);
        let crest = crest_circle(&horn, (1.3 * (1.0 - 1e-5) * zero()).sqrt(), 0.3);
        let [_, at_interval] = minted_and_certified(&crest, (0.0, TAU), &horn);
        assert!(
            at_interval.as_ref().err().is_some_and(|e| {
                matches!(
                    e,
                    PcurveCertifyError::Escalated {
                        check: PcurveCheck::GeneralLane,
                        ..
                    }
                ) && ends_not_yet(e)
            }),
            "near-horn crest circle, Interval: ends not yet: {at_interval:?}"
        );
    }

    let wall = cylinder(1.0);
    let a = (1.0 - 0.6 * zero()).acos();
    let (sa, ca) = a.sin_cos();
    let (q0, q1) = (Vec3::new(ca, -sa, 0.1), Vec3::new(ca, sa, 0.4));
    // The chord from `q0` to `q1`, its span in metres.
    let (chord, chord_len) = geom::Line::chord(world(&wall, q0), world(&wall, q1));
    let chord = Curve3::Line(chord);
    for (scalar, got) in
        ["f64", "Interval"]
            .into_iter()
            .zip(minted_and_certified(&chord, (0.0, chord_len), &wall))
    {
        assert!(
            got.as_ref().err().is_some_and(|e| {
                matches!(
                    e,
                    PcurveCertifyError::Escalated {
                        check: PcurveCheck::GeneralLane,
                        ..
                    } | PcurveCertifyError::NoGeneralLane {
                        gap: LaneGap::Envelope,
                        ..
                    }
                ) && ends_not_yet(e)
            }),
            "cylinder chord, {scalar}: ends not yet: {got:?}"
        );
    }
}

/// **A stored row's envelope refusal ends as its own term; the mint's own
/// image's ends as the lane's gap** (the provenance [`minted_refusal`]
/// reads). The cylinder chord of
/// [`a_lane_choices_envelope_refusal_ends_not_yet`]: its fresh image,
/// certified as the mint certifies it, ends "not yet". The same image,
/// stored and then moved a whole period off its deck, re-certified as a
/// stored row is, ends as the deck's term (`FidelityU`), the lifted copy
/// the row is, never relabelled. At `f64` and at `Interval`.
#[test]
fn a_stored_rows_envelope_refusal_keeps_its_term() {
    let wall = cylinder(1.0);
    let a = (1.0 - 0.6 * zero()).acos();
    let (sa, ca) = a.sin_cos();
    let (q0, q1) = (Vec3::new(ca, -sa, 0.1), Vec3::new(ca, sa, 0.4));
    // The chord from `q0` to `q1`, its span in metres.
    let (chord, chord_len) = geom::Line::chord(world(&wall, q0), world(&wall, q1));
    let chord = Curve3::Line(chord);
    let span = (0.0, chord_len);
    for (scalar, got) in ["f64", "Interval"]
        .into_iter()
        .zip(minted_and_certified(&chord, span, &wall))
    {
        assert!(
            got.as_ref().err().is_some_and(ends_not_yet),
            "the fresh image, {scalar}: ends not yet: {got:?}"
        );
    }
    let image = chart_pcurve_over(&chord, span.0, span.1, &wall, band())
        .unwrap_or_else(|e| panic!("the chord mints: {e:?}"));
    let moved = image.translate(TAU, 0.0).unwrap();
    let f = Interval::from_f64;
    for (scalar, got) in [
        (
            "f64",
            PcurveCache::certify(moved.clone(), span.0, span.1, &chord, &wall, band()).err(),
        ),
        (
            "Interval",
            PcurveCache::certify(
                chart_pcurve_over(
                    &chord.fixture_at(geom_core::lift::Stated(f)),
                    f(span.0),
                    f(span.1),
                    &wall.fixture_at(geom_core::lift::Stated(&f)),
                    band(),
                )
                .unwrap_or_else(|e| panic!("the chord mints at Interval: {e:?}"))
                .translate(f(TAU), f(0.0))
                .unwrap(),
                f(span.0),
                f(span.1),
                &chord.fixture_at(geom_core::lift::Stated(f)),
                &wall.fixture_at(geom_core::lift::Stated(&f)),
                band(),
            )
            .err(),
        ),
    ] {
        assert!(
            matches!(
                got,
                Some(PcurveCertifyError::ResidualExceeded {
                    check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::FidelityU),
                    ..
                })
            ),
            "the stored copy moved a period, {scalar}: ends as the deck's term: {got:?}"
        );
    }
}

/// A carrier turned about `surface`'s axis by `angle`: on a surface of
/// revolution, as much on the chart as before, and no longer the carrier
/// a row minted for the original images.
fn turned(carrier: &Curve3<f64>, surface: &Surface<f64>, angle: f64) -> Curve3<f64> {
    let Some((o, e)) = projected::chart_frame(surface) else {
        unreachable!("the rows' charts are analytic")
    };
    let k = e[2];
    let (s, c) = angle.sin_cos();
    let turn = |v: Vec3<f64>| v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c));
    match *carrier {
        Curve3::Circle(conic_k) => {
            let (centre, n, x) = (
                conic_k.frame().origin(),
                conic_k.frame().axis(),
                conic_k.frame().u_ref(),
            );
            let radius = conic_k.radius();
            Curve3::circle(
                o + turn(centre - o),
                turn(n),
                geom_core::Size::fixture(radius),
                turn(x),
            )
        }
        Curve3::Line(geom::Line { origin, dir }) => Curve3::line(
            o + turn(origin - o),
            geom::stated_direction(turn(dir.get())),
        ),
        _ => unreachable!("the rows' carriers are circles and lines"),
    }
}

/// **A stored row that is not its edge's carrier never ends "not yet"**
/// (the delta verifier's probe on PR 6485): the mint's own image of a
/// carrier `A` (a torus crest circle, a cone ruling read clear of its
/// apex, a cone's tilted section), certified for `A`, re-checked at rest
/// (`recertify`) against `A` turned about the chart's axis by `1e-6` to
/// `1e-2` rad, which is on the chart as much as `A` is. The stored row is
/// wrong, so at `f64` and at `Interval` it ends by its own term's
/// decision, never as the lane's gap, which only the mint's own image
/// takes ([`minted_refusal`]).
#[test]
fn a_foreign_stored_row_never_ends_not_yet() {
    use crate::recourse::Reading;
    let f = Interval::from_f64;
    let torus = torus(2.0, 0.5);
    let cone = cone(1.1);
    let (sa, ca) = 1.1_f64.sin_cos();
    let g = Vec3::new(sa * 0.7_f64.cos(), sa * 0.7_f64.sin(), ca);
    let ruling = Curve3::line(
        world(&cone, g * (in_band() / ca)),
        geom::stated_direction(world_dir(&cone, g)),
    );
    let tau = cone_tilt_for(&cone, 1.1, 2.0, 0.4 * zero());
    let rows = [
        (
            "torus crest",
            &torus,
            crest_circle(&torus, (0.4 * zero()).sqrt(), 0.3),
            (1.0, 3.9),
        ),
        ("cone ruling", &cone, ruling, (0.5, 2.0)),
        (
            "cone section",
            &cone,
            cone_section_circle(&cone, 1.1, 2.0, tau),
            (2.0, 4.5),
        ),
    ];
    for (what, surface, a, span) in rows {
        let (a_i, s_i) = (
            a.fixture_at(geom_core::lift::Stated(f)),
            surface.fixture_at(geom_core::lift::Stated(&f)),
        );
        let row = chart_pcurve_over(&a, span.0, span.1, surface, band())
            .and_then(|image| PcurveCache::certify(image, span.0, span.1, &a, surface, band()))
            .unwrap_or_else(|e| panic!("{what}: A's row certifies at f64: {e:?}"));
        let row_i = chart_pcurve_over(&a_i, f(span.0), f(span.1), &s_i, band())
            .and_then(|image| PcurveCache::certify(image, f(span.0), f(span.1), &a_i, &s_i, band()))
            .unwrap_or_else(|e| panic!("{what}: A's row certifies at Interval: {e:?}"));
        for angle in [1e-6, 1e-4, 1e-2] {
            let b = turned(&a, surface, angle);
            for (scalar, got) in [
                (
                    "f64",
                    row.recertify(&b, span, surface, band(), None::<geom_core::NoLane>)
                        .err(),
                ),
                (
                    "Interval",
                    row_i
                        .recertify(
                            &b.fixture_at(geom_core::lift::Stated(f)),
                            (f(span.0), f(span.1)),
                            &s_i,
                            band(),
                            None::<geom_core::NoLane>,
                        )
                        .err(),
                ),
            ] {
                let Some(e) = got else {
                    panic!("{what}, turned {angle:e}, {scalar}: a foreign row certified")
                };
                assert!(
                    !e.ending(Reading::AtRest)
                        .starts_with(geom_core::NOT_YET_ENDING),
                    "{what}, turned {angle:e}, {scalar}: a foreign stored row ends not yet: {e:?}"
                );
            }
        }
    }
}

/// **The point a conic carrier stores, and the phase it is stored at**:
/// an ellipse held on its arc, its anchor and `(cos θ₀, sin θ₀)`; any
/// other conic, its centre and `(0, 0)`. Read off the carrier's data, so
/// the oracle sums `q` from what the conic stores, not from its derived
/// centre.
fn stored_point(carrier: &Curve3<f64>) -> (Point3<f64>, (f64, f64)) {
    use geom::{CurveDatum, DatumValue};
    let datum = |d| carrier.data().named(d);
    match (datum(CurveDatum::Anchor), datum(CurveDatum::Phase)) {
        (Some(DatumValue::Point(p)), Some(DatumValue::Direction(d))) => (p, (d.x, d.y)),
        _ => match datum(CurveDatum::Center) {
            Some(DatumValue::Point(p)) => (p, (0.0, 0.0)),
            _ => unreachable!("a conic stores its centre or its anchor"),
        },
    }
}

/// Whether [`crate::implicit::conic_torus_form`]'s values of `conic`
/// against the torus `(at, axis, big, small)` hold the exact form within
/// their own bounds ([`torus_form_tightness`] at most one).
fn torus_coefficients_within(
    carrier: &Curve3<f64>,
    at: Point3<f64>,
    axis: Vec3<f64>,
    big: f64,
    small: f64,
) -> bool {
    torus_form_tightness(carrier, at, axis, big, small) <= 1.0
}

/// **How much of its own bound a torus form's value spends**, the most
/// over 64 parameters round the turn: the exact distance of
/// [`crate::implicit::conic_torus_form`]'s value from the exact
/// `(|q|² + R² − r²)² − 4R²(|q|² − (q·â)²)` of the stored inputs, over
/// the bound the value carries ([`geom::ConicPoly::value_at`]). `q` is
/// summed from the point the carrier stores ([`stored_point`]) with the
/// placement's `(κ, σ)` at the scalar's own `θ`, `κ = −2·sin²(θ/2) +
/// (1 − cos θ₀)` and `σ = sin θ − sin θ₀`, each sine read as exact,
/// `v = n × u` exactly.
fn torus_form_tightness(
    carrier: &Curve3<f64>,
    at: Point3<f64>,
    axis: Vec3<f64>,
    big: f64,
    small: f64,
) -> f64 {
    use crate::exact_q::Q;
    let Some(conic) = carrier.conic() else {
        unreachable!("a conic row")
    };
    let frame = conic.frame();
    let (a, b) = conic.semi_axes();
    let (stored, (c0, s0)) = stored_point(carrier);
    let d = q_sub(&q3(stored - Point3::origin()), &q3(at - Point3::origin()));
    let (uq, ax) = (q3(frame.u_ref()), q3(axis));
    let vq = q_cross(&q3(frame.axis()), &uq);
    let (aq, bq) = (Q::of(a), Q::of(b));
    let (bigq, tube) = (Q::of(big), Q::of(small));
    let rr = bigq.mul(&bigq);
    let k = rr.sub(&tube.mul(&tube));
    let four_rr = Q::of(4.0).mul(&rr);
    let h = crate::implicit::conic_torus_form(
        conic,
        geom::Line {
            origin: at,
            dir: geom::stated_direction(axis),
        },
        big,
        small,
    );
    (0..64)
        .map(|i| {
            let t = f64::from(i) * TAU / 64.0;
            let half = Q::of(geom_core::Real::sin(0.5 * t));
            let kappa = Q::of(-2.0)
                .mul(&half)
                .mul(&half)
                .add(&Q::of(1.0).sub(&Q::of(c0)));
            let sigma = Q::of(geom_core::Real::sin(t)).sub(&Q::of(s0));
            let q: Q3 = core::array::from_fn(|i| {
                d[i].add(&aq.mul(&uq[i]).mul(&kappa))
                    .add(&bq.mul(&vq[i]).mul(&sigma))
            });
            let (sq, hq) = (q_dot(&q, &q), q_dot(&q, &ax));
            let p = sq.add(&k);
            let exact = p.mul(&p).sub(&four_rr.mul(&sq.sub(&hq.mul(&hq))));
            let got = h.f.value_at(t);
            Q::of(got.value).sub(&exact).abs().ratio(&Q::of(got.error))
        })
        .fold(0.0, f64::max)
}

/// **A fat torus's form is charged its radii's rounding.** Draw 367
/// of [`the_other_charts_circle_coefficients_stay_within_their_charge`]
/// at `CAD_FUZZ_SEED=0xbb6048d2e37fd735`: a circle of radius 0.055 near
/// the axis of a torus with `R` 605.5 and `r` 589.1. `R² − r²`, about
/// 19613, cancels about 18 to 1, and the form's constant carries the
/// rounding of `R²` and `r²` into its square once. The values hold the
/// exact form within their bounds and spend 0.30 of them at most; the
/// window `[1/8, 1]` fails a charge three times looser.
#[test]
fn a_fat_toruss_coefficients_charge_its_radii_whole() {
    let carrier = Curve3::circle(
        Point3::new(6.645320747587753, -5.888510562998156, 2.2816750242865442),
        Vec3::new(0.5998506490606371, -0.4998430390616577, -0.6247688653599335),
        geom_core::Size::fixture(0.05530282542288743),
        Vec3::new(0.6935363963776837, -0.0645562489373641, 0.7175233498797051),
    );
    let tight = torus_form_tightness(
        &carrier,
        Point3::new(0.3, -0.7, 0.2),
        Vec3::new(0.7503459161728594, -0.6135055041311948, 0.24615442812072436),
        605.5159837781142,
        589.0976035691452,
    );
    assert!(
        (1.0 / 8.0..=1.0).contains(&tight),
        "the fat torus's form spends {tight} of its bound"
    );
}

/// **A thin torus's form is charged its scale.** A circle of radius 10,
/// centred 10 m from the centre of a torus of `R` 10 and `r` 0.01 and
/// tilted to its axis. `R² − r²` cancels nothing, and the form's terms
/// are of `(|S| + R²)²`'s size. The values hold the exact form within
/// their bounds and spend 0.044 of them at most; the window `[1/32, 1]`
/// fails a charge three times looser.
#[test]
fn a_thin_toruss_coefficients_charge_their_scale() {
    let (at, axis) = (Point3::new(0.3, -0.7, 0.2), Vec3::new(0.48, 0.6, 0.64));
    let radial = Vec3::new(0.8, -0.64, 0.0).normalize();
    let n = Vec3::new(0.0, 0.64, -0.6).normalize();
    let carrier = Curve3::circle(
        at + radial * 10.0,
        n,
        geom_core::Size::fixture(10.0),
        radial.cross(n).normalize(),
    );
    let tight = torus_form_tightness(&carrier, at, axis, 10.0, 0.01);
    assert!(
        (1.0 / 32.0..=1.0).contains(&tight),
        "the thin torus's form spends {tight} of its bound"
    );
}

/// **The torus's charge holds on every family the suites build.** Thin
/// tori (`r/R` up to 0.1), ordinary ones and fat ones (`r/R` from 0.9 to
/// within 1e-5 of one), against circles and ellipses placed near the axis
/// (within `0.2R` of it), along the axis (anywhere on it) and on the core
/// circle (within `r` of it), near and far from the origin, each
/// ellipse also held on its arc at its vertex: the form's values hold the
/// exact form within their own bounds ([`torus_form_tightness`]).
#[test]
fn the_torus_charge_holds_on_every_family() {
    let mut s = fuzz::start("pcurve_cache::circle_lane_rows::torus_families");
    let unit = |s: &mut fuzz::Rng| {
        Vec3::new(s.range(-1.0, 1.0), s.range(-1.0, 1.0), s.range(-1.0, 1.0)).normalize()
    };
    let (mut ellipses, mut refused) = (0, 0);
    for i in 0..90 {
        let far = if s.below(2) == 0 {
            0.0
        } else {
            s.log_uniform(1.0, 1e5)
        };
        let at = Point3::new(0.3 + far, -0.7 - 0.6 * far, 0.2 + 0.5 * far);
        let axis = unit(&mut s);
        let scale = s.log_uniform(1e-3, 1e3);
        let big = scale * s.log_uniform(0.1, 3.0);
        let (family, small) = match i % 3 {
            0 => ("thin", big * s.log_uniform(1e-4, 0.1)),
            1 => ("ordinary", big * s.range(0.1, 0.9)),
            _ => ("fat", big * (1.0 - s.log_uniform(1e-5, 0.1))),
        };
        let n = if s.below(3) == 0 { axis } else { unit(&mut s) };
        let u = n.cross(Vec3::new(0.3, 1.0, -0.2)).normalize();
        let (place, centre) = match (i / 3) % 3 {
            0 => (
                "near the axis",
                at + axis * (s.range(-1.0, 1.0) * small) + unit(&mut s) * big * s.range(0.0, 0.2),
            ),
            1 => (
                "along the axis",
                at + axis * s.range(-3.0, 3.0) * scale
                    + unit(&mut s) * scale * s.log_uniform(1e-6, 2.0),
            ),
            _ => {
                let radial = unit(&mut s).cross(axis).normalize();
                (
                    "on the core circle",
                    at + radial * big + axis * small * s.range(-1.0, 1.0),
                )
            }
        };
        let radius = scale * s.log_uniform(1e-4, 3.0);
        let carrier = if (i / 9) % 2 == 0 {
            Curve3::circle(centre, n, geom_core::Size::fixture(radius), u)
        } else {
            ellipses += 1;
            // The mint decides the minor semi-axis against the band in
            // force, so at a coarse ε a small draw's is no ellipse: it is
            // skipped and counted, and most still are.
            let Ok(c) = Curve3::ellipse(
                centre,
                n,
                geom_core::Size::fixture(radius),
                geom_core::Size::fixture(radius * s.log_uniform(0.05, 1.0)),
                u,
            ) else {
                refused += 1;
                continue;
            };
            c
        };
        assert!(
            torus_coefficients_within(&carrier, at, axis, big, small),
            "draw {i} ({family} torus, conic {place}): the form's value is off the exact one past its bound"
        );
        // An ellipse's twin held on its arc at its vertex, its form read
        // about the anchor ([`stored_point`]).
        if let Curve3::Ellipse(e) = &carrier {
            let (a, b) = geom::Conic::semi_axes(e);
            let vertex = carrier.eval(0.0);
            let Ok(twin) = Curve3::ellipse_anchored(
                vertex,
                n,
                vertex - centre,
                (geom_core::Size::fixture(a), geom_core::Size::fixture(b)),
            ) else {
                continue;
            };
            assert!(
                torus_coefficients_within(&twin, at, axis, big, small),
                "draw {i} ({family} torus, conic {place}, held on its arc): the form's value is off the exact one past its bound"
            );
        }
    }
    assert!(
        2 * refused < ellipses,
        "{refused} of {ellipses} ellipse draws the band refused: the sweep reads too few ellipses"
    );
}

/// Exact-rational vectors for the coefficient rows.
type Q3 = [crate::exact_q::Q; 3];

fn q3(v: Vec3<f64>) -> Q3 {
    use crate::exact_q::Q;
    [Q::of(v.x), Q::of(v.y), Q::of(v.z)]
}

fn q_dot(x: &Q3, y: &Q3) -> crate::exact_q::Q {
    x[0].mul(&y[0]).add(&x[1].mul(&y[1])).add(&x[2].mul(&y[2]))
}

fn q_sub(x: &Q3, y: &Q3) -> Q3 {
    [x[0].sub(&y[0]), x[1].sub(&y[1]), x[2].sub(&y[2])]
}

fn q_cross(x: &Q3, y: &Q3) -> Q3 {
    [
        x[1].mul(&y[2]).sub(&x[2].mul(&y[1])),
        x[2].mul(&y[0]).sub(&x[0].mul(&y[2])),
        x[0].mul(&y[1]).sub(&x[1].mul(&y[0])),
    ]
}

/// **A sphere's, a wall's and a torus's circle coefficients stay within
/// their charge**, exactly (the cone's row above, for the other three
/// charts the circle lane reads; the delta verifier asked on PR 6485
/// whether their `terms` miss the cone's `|d|`-scale rounding). Each
/// draw places the chart at the origin or up to `1e5` off it, at a
/// scale `1e-3` to `1e3`, and a circle of any normal (a third of them
/// the chart's axis) up to `3e3` scales along the axis and up to two
/// off it; the torus's tube ratio runs from `1e-4` to `1 − 1e-5`. Each
/// form's values (times their `per` on the quadrics) hold the exact form
/// of the stored inputs within their own bounds at 64 parameters round
/// the turn ([`other_charts_within`]).
#[test]
fn the_other_charts_circle_coefficients_stay_within_their_charge() {
    let mut s = fuzz::start("pcurve_cache::circle_lane_rows::other_coefficients");
    for i in 0..400 {
        let far = if s.below(2) == 0 {
            0.0
        } else {
            s.log_uniform(1.0, 1e5)
        };
        let at = Point3::new(0.3 + far, -0.7 - 0.6 * far, 0.2 + 0.5 * far);
        let unit = |s: &mut fuzz::Rng| {
            Vec3::new(s.range(-1.0, 1.0), s.range(-1.0, 1.0), s.range(-1.0, 1.0)).normalize()
        };
        let axis = unit(&mut s);
        let scale = s.log_uniform(1e-3, 1e3);
        let n = if s.below(3) == 0 { axis } else { unit(&mut s) };
        let u = n.cross(Vec3::new(0.3, 1.0, -0.2)).normalize();
        let along = s.range(-3.0, 3.0) * scale * if s.below(2) == 0 { 1.0 } else { 1e3 };
        let off = unit(&mut s) * scale * s.log_uniform(1e-6, 2.0);
        let radius = scale * s.log_uniform(1e-4, 3.0);
        let carrier = Curve3::circle(
            at + axis * along + off,
            n,
            geom_core::Size::fixture(radius),
            u,
        );
        let r = scale * s.log_uniform(0.1, 3.0);
        let small = r * s.log_uniform(1e-4, 0.99999);
        let [sphere, wall, torus] = other_charts_within(&carrier, at, axis, r, small);
        for (what, within) in [("sphere", sphere), ("cylinder", wall), ("torus", torus)] {
            assert!(
                within,
                "draw {i}: the {what}'s coefficients' exact excess is over their charge"
            );
        }
    }
}

/// Whether a conic's form holds the exact form within its own bounds on
/// the sphere `(at, r)`, the wall `(at, axis, r)` and the torus
/// `(at, axis, r, small)`, in that order ([`form_values_within`],
/// [`torus_coefficients_within`]).
pub(super) fn other_charts_within(
    carrier: &Curve3<f64>,
    at: Point3<f64>,
    axis: Vec3<f64>,
    r: f64,
    small: f64,
) -> [bool; 3] {
    let Some(conic) = carrier.conic() else {
        unreachable!("a conic row")
    };
    use crate::exact_q::Q;
    let mut within = [false; 3];
    let frame = conic.frame();
    let (a, b) = conic.semi_axes();
    let (o, c) = (
        q3(at - Point3::origin()),
        q3(frame.origin() - Point3::origin()),
    );
    let d = q_sub(&c, &o);
    let (uq, ax) = (q3(frame.u_ref()), q3(axis));
    let vq = q_cross(&q3(frame.axis()), &uq);
    let (aq, bq, rq) = (Q::of(a), Q::of(b), Q::of(r));
    // The quadrics: `|⊥(C − o)|² − r²`, `⊥` the identity on the sphere.
    for (slot, wall) in [(0, false), (1, true)] {
        let perp = |x: &Q3| {
            if wall {
                let along = q_dot(&ax, x);
                [
                    x[0].sub(&ax[0].mul(&along)),
                    x[1].sub(&ax[1].mul(&along)),
                    x[2].sub(&ax[2].mul(&along)),
                ]
            } else {
                x.clone()
            }
        };
        let h = if wall {
            crate::implicit::conic_cylinder_form(
                conic,
                geom::Line {
                    origin: at,
                    dir: geom::stated_direction(axis),
                },
                r,
            )
        } else {
            crate::implicit::conic_sphere_form(conic, at, r)
        };
        within[slot] = form_values_within(&h, |c, s| {
            let q: Q3 = core::array::from_fn(|i| {
                d[i].add(&aq.mul(&uq[i]).mul(&c))
                    .add(&bq.mul(&vq[i]).mul(&s))
            });
            let w = perp(&q);
            vec![q_dot(&w, &w).sub(&rq.mul(&rq))]
        })
        .0;
    }
    within[2] = torus_coefficients_within(carrier, at, axis, r, small);
    within
}

/// Review probe: the form with the apex derived from a held circle, against
/// the exact form of the held numbers, beside the form from the apex.
#[test]
fn review_probe_the_conic_form_from_a_circle() {
    use crate::exact_q::Q;
    let mut s = fuzz::start("review::conic_form_from_a_circle");
    // per class: draws, misses from the apex, from the circle, the greatest error over bound of each
    let mut tally = [[0.0_f64; 5]; 3];
    let mut worst = [[0.0_f64; 2]; 3];
    for _ in 0..600 {
        let class = usize::try_from(s.below(3)).unwrap();
        let alpha = match class {
            0 => s.log_uniform(1e-4, 0.05),
            1 => s.range(1.52, core::f64::consts::FRAC_PI_2 - 1e-4),
            _ => s.range(0.05, 1.5),
        };
        let far = if s.below(2) == 0 {
            0.0
        } else {
            s.log_uniform(1.0, 1e5)
        };
        let axis =
            Vec3::new(s.range(-1.0, 1.0), s.range(-1.0, 1.0), s.range(-1.0, 1.0)).normalize();
        let u_ref = axis.cross(Vec3::new(0.3, 1.0, -0.2)).normalize();
        let frame = geom::Frame::new(
            Point3::new(0.3 + far, -0.7 - 0.6 * far, 0.2 + 0.5 * far),
            axis,
            u_ref,
        );
        let slope = geom::ConeSlope::fixture_half_angle(alpha);
        let at_apex = geom::Cone::at_apex(frame, slope);
        let h = s.log_uniform(1e-4, 1e3) * if s.below(2) == 0 { 1.0 } else { -1.0 };
        let up = h.abs() * s.log_uniform(1e-2, 1e2);
        let held = geom::Cone::at_circle(
            frame.with_origin(frame.origin() + frame.axis() * up),
            geom::Radius::fixture(up * slope.get(), geom_core::Tol::witness()),
            slope,
        );
        let tau = if s.below(2) == 0 {
            0.0
        } else {
            s.log_uniform(1e-9, 1e-2)
        };
        let Some(carrier) = section_circle(&Surface::Cone(at_apex), alpha, h, tau) else {
            continue;
        };
        let conic = carrier.conic().unwrap();
        let (a, b) = conic.semi_axes();
        tally[class][0] += 1.0;
        for (slot, cone) in [at_apex, held].into_iter().enumerate() {
            let form = crate::implicit::conic_cone_form(
                conic,
                geom::Line {
                    origin: cone.apex(),
                    dir: geom::stated_direction(cone.axis()),
                },
                slope,
            );
            let ax = q3(cone.axis());
            let d = q_sub(
                &q3(conic.frame().origin() - Point3::origin()),
                &q3(cone.held_point() - Point3::origin()),
            );
            let (u, v) = (q3(conic.frame().u_ref()), q3(conic.frame().v_ref()));
            let (k, r) = (Q::of(slope.get()), Q::of(cone.radius()));
            let cc = Q::of(1.0).div(&Q::of(1.0).add(&k.mul(&k)));
            let mut missed = false;
            for i in 0..16 {
                let t = f64::from(i) * TAU / 16.0;
                let (sn, cs) = geom_core::Real::sin_cos(t);
                let got = form.f.value_at(t);
                let q: Q3 = core::array::from_fn(|i| {
                    d[i].add(&Q::of(a).mul(&u[i]).mul(&Q::of(cs)))
                        .add(&Q::of(b).mul(&v[i]).mul(&Q::of(sn)))
                });
                let along = q_dot(&ax, &q);
                let w: Q3 = core::array::from_fn(|i| q[i].sub(&ax[i].mul(&along)));
                let line = k.mul(&along).add(&r);
                let exact = cc.mul(&q_dot(&w, &w).sub(&line.mul(&line)));
                let off = Q::of(got.value).mul(&Q::of(form.per)).sub(&exact).abs();
                let bound = got.error * form.per * (1.0 + 1e-12);
                missed |= !off.le(&Q::of(bound));
                // The ratio, by halvings of a power of two.
                let mut ratio = 1024.0;
                while ratio > 1e-3 && off.le(&Q::of(bound * ratio)) {
                    ratio *= 0.9;
                }
                tally[class][3 + slot] = tally[class][3 + slot].max(ratio);
                if missed {
                    worst[class][slot] = worst[class][slot].max(got.error * ratio);
                }
            }
            if missed {
                tally[class][1 + slot] += 1.0;
            }
        }
    }
    eprintln!("PROBE2 [draws, missed from apex, from circle, off/bound apex, circle]");
    for (name, row, w) in [
        ("needle", tally[0], worst[0]),
        ("wide", tally[1], worst[1]),
        ("middling", tally[2], worst[2]),
    ] {
        eprintln!("PROBE2 {name}: {row:?}, greatest miss in metres of F {w:?}");
    }
    panic!("PROBE2: read the lines above");
}
