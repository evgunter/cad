//! **U2's `General` arm** (PCURVE P-1a, spec item 2): the general
//! curve-in-UV certifying at the honest Fitted grade.
//!
//! `PcurveCache::certify_fitted` was callerless, and its own docs
//! named this arm as the waiting consumer. The rows here are the
//! ε-row for the new door — its three outcomes, each drawn rather
//! than asserted.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::shared::fixture;
use crate::shared::surf;
use crate::shared::tol::band;
use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::recourse::Reading;
use geom_brep::{FittedLane, Pcurve, PcurveCache, PcurveCertifyError};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3, Vec3};

/// A rational quarter-cylinder wall of radius 1 about the z axis: the
/// `u = 0` boundary column is the ruling `x = 1, y = 0`.
fn quarter_cylinder_wall() -> Surface<f64> {
    Surface::Nurbs(Arc::new(fixture::quarter_cylinder_wall()))
}

/// The wall's `u = 0` ruling as a rung-3 carrier.
fn ruling() -> Curve3<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("knots");
    let n = NurbsCurve3::new(
        k,
        vec![Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0)],
        vec![1.0, 1.0],
    )
    .expect("the carrier builds");
    Curve3::Nurbs(Arc::new(n))
}

/// The chart image `(0, v)` as a general curve-in-UV.
fn image(u: f64) -> Arc<NurbsCurve2<f64>> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("image knots");
    Arc::new(
        NurbsCurve2::new(
            k,
            vec![Point2::new(u, 0.0), Point2::new(u, 1.0)],
            vec![1.0, 1.0],
        )
        .expect("the image builds"),
    )
}

/// **ε-row, outcome CERTIFY**: the ruling's own column as a general
/// image, certified against its chart alone — the row reads no mate
/// surface, since an intersection carrier's uniqueness tube is the
/// edge's certificate.
#[test]
fn a_general_image_certifies_against_its_chart_alone() {
    let got = PcurveCache::certify_general(
        std::sync::Arc::unwrap_or_clone(image(0.0)),
        0.0,
        1.0,
        &ruling(),
        &quarter_cylinder_wall(),
        band(),
        FittedLane::certified(),
    )
    .expect("the ruling's column certifies with no mate in hand");
    assert!(
        got.certificate().envelope <= band().zero(),
        "the hull bound is within ε: {:?}",
        got.certificate()
    );
}

/// **ε-row, outcome REFUSE**: the wall's OTHER boundary column as the
/// claimed image of this ruling. It is a legal curve-in-UV on a legal
/// chart, and it is not this carrier's image — a definite, measured
/// failure, never an escalation.
#[test]
fn a_general_image_of_the_wrong_column_refuses_definitely() {
    let got = PcurveCache::certify_general(
        std::sync::Arc::unwrap_or_clone(image(1.0)),
        0.0,
        1.0,
        &ruling(),
        &quarter_cylinder_wall(),
        band(),
        FittedLane::certified(),
    );
    assert!(
        matches!(
            got,
            Err(PcurveCertifyError::ResidualExceeded { .. }
                | PcurveCertifyError::FittedLimb { .. }
                | PcurveCertifyError::FittedCertificate { .. })
        ),
        "the wrong column is a definite refusal, not an escalation: {got:?}"
    );
}

/// The closed-form door refuses a general image by kind: `General` is
/// the fitted GRADE's arm, and `certify` is the closed-form lane's
/// door. Two doors, one grade each — no arm is ever a catch-all for
/// the other.
#[test]
fn the_closed_form_door_refuses_a_general_image() {
    let got = PcurveCache::certify(
        Pcurve::General(image(0.0)),
        0.0,
        1.0,
        &ruling(),
        &quarter_cylinder_wall(),
        band(),
    );
    assert!(
        matches!(
            got,
            Err(PcurveCertifyError::FittedGradeAtClosedFormDoor {
                image: geom_brep::PcurveKind::General,
            })
        ),
        "the closed-form door has no general arm: {got:?}"
    );
    // A call at the wrong door, not the kernel's defect: its lever is the
    // door the image certifies at, at every reading.
    let got = got.unwrap_err();
    for at in [Reading::Build, Reading::AtRest] {
        let text = got.render(at);
        assert!(
            text.ends_with(geom_brep::pcurve_cache::FITTED_GRADE_DOOR_RECOURSE)
                && !text.contains("defect"),
            "{at:?}: {text}"
        );
    }
}

/// **An analytic chart holds no fitted-grade image.** Its image of a
/// carrier with no closed form is the projected one, so the general
/// door refuses a spline image on a cylinder or a sphere chart by kind,
/// whatever the carrier.
#[test]
fn an_analytic_chart_refuses_a_fitted_grade_image() {
    let cylinder = surf::cylinder::<f64>(1.0);
    let got = PcurveCache::certify_general(
        std::sync::Arc::unwrap_or_clone(image(0.0)),
        0.0,
        1.0,
        &ruling(),
        &cylinder,
        band(),
        FittedLane::certified(),
    );
    assert!(
        matches!(
            got,
            Err(PcurveCertifyError::ImageMismatch {
                image: geom_brep::PcurveKind::Fitted,
                ..
            })
        ),
        "an analytic chart refuses the fitted grade by kind: {got:?}"
    );
    let circle = Curve3::circle(
        Point3::origin(),
        geom_core::Vec3::new(0.6_f64.sin(), 0.0, 0.6_f64.cos()),
        geom_core::Size::fixture(1.0),
        geom_core::Vec3::new(0.6_f64.cos(), 0.0, -0.6_f64.sin()),
    );
    let got = PcurveCache::certify_general(
        std::sync::Arc::unwrap_or_clone(image(0.0)),
        0.0,
        1.0,
        &circle,
        &surf::sphere::<f64>(1.0),
        band(),
        FittedLane::certified(),
    );
    assert!(
        matches!(
            got,
            Err(PcurveCertifyError::ImageMismatch {
                image: geom_brep::PcurveKind::Fitted,
                ..
            })
        ),
        "the chart decides, the circle carrier nothing: {got:?}"
    );
}

/// **The two fitted-grade doors run one check sequence**: the same
/// inputs through the fitted lane's door (a fit) and the stated-image
/// door (a stated net) produce the same certificate. The two doors
/// differ only in what their callers may assume, never in what the
/// kernel measured.
#[test]
fn the_general_and_fitted_doors_certify_alike() {
    let fitted = PcurveCache::certify_general(
        std::sync::Arc::unwrap_or_clone(image(0.0)),
        0.0,
        1.0,
        &ruling(),
        &quarter_cylinder_wall(),
        band(),
        FittedLane::certified(),
    )
    .expect("the ruling certifies through the fitted lane's door");
    assert!(
        matches!(fitted.pcurve(), Pcurve::Fitted(_)),
        "the fitted lane's door stores a fit"
    );
    let general = PcurveCache::certify_stated_image(
        &Pcurve::General(image(0.0)),
        (0.0, 1.0),
        &ruling(),
        &quarter_cylinder_wall(),
        band(),
        Some(FittedLane::certified()),
    )
    .expect("the same inputs certify through the stated door");
    assert!(
        matches!(general.pcurve(), Pcurve::General(_)),
        "the stated door stores the net as stated"
    );
    assert_eq!(
        format!("{:?}", general.certificate()),
        format!("{:?}", fitted.certificate()),
        "the two doors run one check sequence"
    );
}

/// The quarter-cylinder wall's chart `u` at azimuth `theta`: its
/// rational-quadratic arc's angle, inverted by bisection to roundoff.
fn wall_u(theta: f64) -> f64 {
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let angle = |u: f64| {
        let (a, b, c) = ((1.0 - u) * (1.0 - u), 2.0 * u * (1.0 - u) * w, u * u);
        (b + c).atan2(a + b)
    };
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if angle(mid) < theta {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The image of a carrier on the quarter-cylinder wall over `[t0, t1]`
/// a construction would state: its exact chart feet at 257 stations
/// (`u` from the azimuth, `v` the height), interpolated at degree 5 on
/// its own parameter.
fn stated_image(carrier: &Curve3<f64>, (t0, t1): (f64, f64)) -> Arc<NurbsCurve2<f64>> {
    let n = 256;
    let fracs: Vec<f64> = (0..=n).map(|i| f64::from(i) / f64::from(n)).collect();
    let feet: Vec<Point2<f64>> = fracs
        .iter()
        .map(|f| {
            let p = carrier.eval(t0 + (t1 - t0) * f);
            Point2::new(wall_u(p.y.atan2(p.x)), p.z)
        })
        .collect();
    let fit = NurbsCurve2::<f64>::interpolate_with_params(&feet, 5, &fracs).expect("the fit");
    Arc::new(fit.on_domain(t0, t1).expect("on the carrier's interval"))
}

/// [`stated_image`] under-refined: the carrier's exact chart feet at
/// `feet` stations, joined at degree 1, the image the mint's producer
/// gave a bending carrier before it climbed.
fn chorded_image(carrier: &Curve3<f64>, (t0, t1): (f64, f64), feet: u32) -> Arc<NurbsCurve2<f64>> {
    let fracs: Vec<f64> = (0..feet)
        .map(|i| f64::from(i) / f64::from(feet - 1))
        .collect();
    let points: Vec<Point2<f64>> = fracs
        .iter()
        .map(|f| {
            let p = carrier.eval(t0 + (t1 - t0) * f);
            Point2::new(wall_u(p.y.atan2(p.x)), p.z)
        })
        .collect();
    let fit = NurbsCurve2::<f64>::interpolate_with_params(&points, 1, &fracs).expect("the fit");
    Arc::new(fit.on_domain(t0, t1).expect("on the carrier's interval"))
}

/// **A bending carrier's fit its certificate refuses ends as the lane's
/// gap, and a stated net's as its own term, at every ε** ([`geom_brep::minted_refusal`]):
/// a circle's and an ellipse's image on the quarter cylinder, exact at
/// nine feet and straight between them, misses its path by millimetres,
/// which every band decides; the mint's door reads that refusal as
/// `NoGeneralLane { gap: Image }`, ending "not yet" with its own lever,
/// never a tolerance offer.
fn a_refused_bending_image_ends_as_the_lanes_gap<
    T: geom_core::Certifies + geom_core::CertifiedBounds,
>() {
    let lift = |x: f64| T::from_f64(x);
    let wall = Surface::Nurbs(Arc::new(fixture::quarter_cylinder_wall().map_scalar(lift)));
    for (name, carrier) in [("the circle", circle(0.5)), ("the ellipse", ellipse())] {
        let span = (0.1, 1.4);
        let image = Arc::new(chorded_image(&carrier, span, 9).map_scalar(lift));
        let carrier = carrier.map_scalar(geom_core::lift::Stated(lift));
        let (t0, t1) = (lift(span.0), lift(span.1));
        let refused = PcurveCache::certify_stated_image(
            &geom_brep::Pcurve::General(Arc::clone(&image)),
            (t0, t1),
            &carrier,
            &wall,
            band(),
            Some(FittedLane::<T>::certified()),
        )
        .map(|_| ())
        .expect_err("an image millimetres off its path refuses");
        // A stated net's refusal is its own term; the same refusal of a fit
        // is the lane's gap. The fit is the one the lane admits for this
        // carrier: only its door makes one.
        let stated =
            geom_brep::minted_refusal(refused.clone(), &Pcurve::General(image), &carrier, &wall);
        assert!(
            matches!(stated, PcurveCertifyError::FittedLimb { .. }),
            "{name}: a stated net's refusal keeps its term at {}: {stated:?}",
            T::NAME
        );
        let fit = match FittedLane::<T>::certified().general_image(
            &carrier,
            (t0, t1),
            &wall,
            band(),
        ) {
            Ok(fit) => fit,
            // The lane's own fit reads in band where the band is narrow:
            // there is no fit to relabel a refusal of.
            Err(PcurveCertifyError::Escalated { .. }) => {
                test_utils::vacuity::stood_down(
                    &format!("{name} at {}", T::NAME),
                    "a fit's refusal relabelled as the lane's gap: the lane's own fit escalates",
                );
                continue;
            }
            Err(e) => panic!("{name}: the lane admits its own fit of the carrier: {e:?}"),
        };
        let got = geom_brep::minted_refusal(refused, fit.pcurve(), &carrier, &wall);
        let ending = got.ending(Reading::Build);
        assert!(
            matches!(
                got,
                PcurveCertifyError::NoGeneralLane {
                    gap: geom_brep::LaneGap::Image,
                    ..
                }
            ) && ending.contains(geom_core::NOT_YET_ENDING)
                && !ending.contains("loosen"),
            "{name}: the lane's gap at {}: {got:?} :: {ending}",
            T::NAME
        );
    }
}

#[test]
fn a_refused_bending_image_ends_as_the_lanes_gap_at_f64() {
    a_refused_bending_image_ends_as_the_lanes_gap::<f64>();
}

#[test]
fn a_refused_bending_image_ends_as_the_lanes_gap_at_interval() {
    a_refused_bending_image_ends_as_the_lanes_gap::<geom_core::interval::Interval>();
}

/// A height-`z` circle on the quarter-cylinder wall, `t` its angle.
fn circle(z: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, z),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    )
}

/// The wall's section by the plane `z = 0.4 + 0.3·x`:
/// `(cos t, sin t, 0.4 + 0.3·cos t)`.
fn ellipse() -> Curve3<f64> {
    let k = 0.3_f64;
    let s = (1.0 + k * k).sqrt();
    Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(
            Point3::new(0.0, 0.0, 0.4),
            Vec3::new(-k / s, 0.0, 1.0 / s),
            Vec3::new(1.0 / s, 0.0, k / s),
        ),
        geom_core::Size::fixture(s),
        geom_core::Size::fixture(1.0),
    ))
}

/// **A circle and an ellipse on a spline chart certify at the fitted
/// grade**, each carrier enclosed span by span in certification
/// arithmetic; the same image offered for a carrier a millimetre off
/// the wall refuses at the hull.
#[test]
fn a_circle_and_an_ellipse_certify_on_a_spline_chart() {
    let wall = quarter_cylinder_wall();
    let span = (0.1, 1.4);
    for (name, carrier, off) in [
        ("circle", circle(0.5), circle(0.501)),
        ("ellipse", ellipse(), {
            let Curve3::Ellipse(conic_k) = ellipse() else {
                unreachable!()
            };
            let (center, axis, u_ref) = (
                conic_k.frame().origin(),
                conic_k.frame().axis(),
                conic_k.frame().u_ref(),
            );
            let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
            Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(center + Vec3::new(0.0, 0.0, 1e-3), axis, u_ref),
                geom_core::Size::fixture(semi_u),
                geom_core::Size::fixture(semi_v),
            ))
        }),
    ] {
        let image = stated_image(&carrier, span);
        let got = PcurveCache::certify_general(
            std::sync::Arc::unwrap_or_clone(Arc::clone(&image)),
            span.0,
            span.1,
            &carrier,
            &wall,
            band(),
            FittedLane::certified(),
        )
        .unwrap_or_else(|e| {
            panic!(
                "{name}: certifies on the spline chart: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        assert!(
            got.certificate().envelope <= band().zero(),
            "{name}: the hull bound is within ε: {:?}",
            got.certificate()
        );
        let refused = PcurveCache::certify_general(
            std::sync::Arc::unwrap_or_clone(image),
            span.0,
            span.1,
            &off,
            &wall,
            band(),
            FittedLane::certified(),
        );
        assert!(
            matches!(
                refused,
                Err(PcurveCertifyError::ResidualExceeded { .. }
                    | PcurveCertifyError::FittedLimb { .. }
                    | PcurveCertifyError::FittedCertificate { .. })
            ),
            "{name}: a millimetre off the wall refuses definitely: {refused:?}"
        );
    }
}

/// **A stated image wrong only between samples refuses at the hull**,
/// over the ruling as a spline carrier and as a line alike. The
/// ruling's column, bent a millimetre off the wall's `u = 0` edge
/// midway between each pair of the certificate's samples and exact at
/// every sample: check 3 passes and check 4's hull refuses.
/// The circle's or ellipse's image with exact feet at every
/// certificate sample and a foot pushed `bow` in chart `u` midway
/// between each pair, interpolated at degree 3 through all of them on
/// the carrier's parameter: the checks that sample see nothing, and
/// only the hull sees the bow.
fn bowed_image(carrier: &Curve3<f64>, (t0, t1): (f64, f64), bow: f64) -> Arc<NurbsCurve2<f64>> {
    let n = geom_brep::CERT_SAMPLES;
    let foot = |t: f64| {
        let p = carrier.eval(t);
        Point2::new(wall_u(p.y.atan2(p.x)), p.z)
    };
    let (mut fracs, mut feet) = (Vec::new(), Vec::new());
    for i in 0..n {
        let t = geom_brep::certify::sample_param(t0, t1, i);
        fracs.push((t - t0) / (t1 - t0));
        feet.push(foot(t));
        if i + 1 < n {
            let fm = (f64::from(i) + 0.5) / f64::from(n - 1);
            let mut q = foot(t0 + (t1 - t0) * fm);
            q.x += bow;
            fracs.push(fm);
            feet.push(q);
        }
    }
    let fit = NurbsCurve2::<f64>::interpolate_with_params(&feet, 3, &fracs).expect("the fit");
    Arc::new(fit.on_domain(t0, t1).expect("on the carrier's interval"))
}

/// **Check 4 holds a curved carrier's image to its chart between the
/// samples.** A circle and an ellipse on the rational quarter-cylinder,
/// their images exact at every certificate sample and bowed 1e-3,
/// 1e-5 and 1e-7 in `u` between them (each where it clears the band):
/// checks 1–3 see an exact image, and the hull refuses it
/// (`FittedCertificate`, check 4) at `f64` and at `Interval`. The exact
/// images certify at both, except at Interval under the tightest band
/// (body comment).
#[test]
fn a_curved_carriers_image_bowed_between_samples_refuses_at_the_hull_at_every_scalar() {
    use geom_core::Real;
    use geom_core::interval::Interval;
    let wall = quarter_cylinder_wall();
    let span = (0.1, 1.4);
    let lift = Interval::from_f64;
    let at_interval = |image: &NurbsCurve2<f64>, carrier: &Curve3<f64>| {
        PcurveCache::certify_stated_image(
            &geom_brep::Pcurve::General(Arc::new(image.map_scalar(lift))),
            (lift(span.0), lift(span.1)),
            &carrier.map_scalar(geom_core::lift::Stated(lift)),
            &wall.map_scalar(geom_core::lift::Stated(&lift)),
            band(),
            Some(FittedLane::<Interval>::certified()),
        )
        .map(|_| ())
    };
    let at_f64 = |image: &Arc<NurbsCurve2<f64>>, carrier: &Curve3<f64>| {
        PcurveCache::certify_general(
            std::sync::Arc::unwrap_or_clone(Arc::clone(image)),
            span.0,
            span.1,
            carrier,
            &wall,
            band(),
            FittedLane::certified(),
        )
        .map(|_| ())
    };
    // A bow is only a defect past the band: at ε = 1e-6 a 1e-7 bow is
    // inside it and certifies, as it should. Each bow is read where it
    // clears the escalation edge by a decade.
    let bows: Vec<f64> = [1e-3, 1e-5, 1e-7]
        .into_iter()
        .filter(|bow| *bow > 10.0 * band().escalate())
        .collect();
    assert!(
        !bows.is_empty(),
        "at least the 1e-3 bow clears every CI band"
    );
    for (name, carrier) in [("circle", circle(0.5)), ("ellipse", ellipse())] {
        let exact = stated_image(&carrier, span);
        assert_eq!(
            at_f64(&exact, &carrier),
            Ok(()),
            "{name}: the exact image certifies at f64"
        );
        // At Interval the rational wall's own evaluation is a few 1e-12
        // m wide, so at the tightest band the exact image's sampled
        // checks escalate before check 4 is asked: there the Interval
        // leg has no hull to reach, and says so rather than passing.
        let interval = match at_interval(&exact, &carrier) {
            Ok(()) => true,
            Err(PcurveCertifyError::Escalated {
                check: geom_brep::PcurveCheck::MapResidual,
                ..
            }) if band().escalate() < 1e-10 => false,
            other => panic!("{name}: the exact image certifies at Interval: {other:?}"),
        };
        for &bow in &bows {
            let bent = bowed_image(&carrier, span, bow);
            let mut legs = vec![("f64", at_f64(&bent, &carrier))];
            if interval {
                legs.push(("Interval", at_interval(&bent, &carrier)));
            }
            for (scalar, got) in legs {
                assert!(
                    matches!(
                        got,
                        Err(PcurveCertifyError::FittedLimb { .. }
                            | PcurveCertifyError::FittedCertificate { .. })
                    ),
                    "{name} bowed {bow:e} at {scalar}: refused at the hull (check 4), no \
                     earlier: {got:?}"
                );
            }
        }
    }
}

/// **A spline image short of the edge refuses.** The bound is over the
/// image's domain, and a spline carrier evaluated past its knot domain
/// extends its end span, off the bounded wall: the door's incidence read
/// ends an edge interval that overruns it, at either end, and certifies
/// one inside.
#[test]
fn a_spline_image_short_of_the_edge_refuses() {
    for ((a, b), certifies) in [
        ((0.0, 1.5), false),
        ((-0.5, 1.0), false),
        ((0.2, 0.8), true),
    ] {
        let got = PcurveCache::certify_general(
            std::sync::Arc::unwrap_or_clone(image(0.0)),
            a,
            b,
            &ruling(),
            &quarter_cylinder_wall(),
            band(),
            FittedLane::certified(),
        );
        if certifies {
            assert!(got.is_ok(), "[{a}, {b}] lies in the image: {got:?}");
        } else {
            assert!(
                got.as_ref().err().is_some_and(|e| read_off(e, None, None)),
                "[{a}, {b}] overruns the image's [0, 1]: {got:?}"
            );
        }
    }
}

#[test]
fn a_general_image_wrong_between_samples_refuses_at_the_hull() {
    let n = geom_brep::CERT_SAMPLES;
    let mut points = Vec::new();
    for i in 0..n {
        let t = f64::from(i) / f64::from(n - 1);
        points.push(Point2::new(0.0, t));
        if i + 1 < n {
            let mid = (f64::from(i) + 0.5) / f64::from(n - 1);
            points.push(Point2::new(1e-3, mid));
        }
    }
    let mut knots = vec![0.0, 0.0];
    let count = points.len();
    knots.extend((1..count - 1).map(|k| points[k].y));
    knots.extend([1.0, 1.0]);
    let bent = NurbsCurve2::new(
        KnotVector::clamped(knots, 1).expect("knots"),
        points,
        vec![1.0; count],
    )
    .expect("the bent image builds");
    let bent = Arc::new(bent);
    let line = Curve3::line(
        Point3::new(1.0, 0.0, 0.0),
        geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
    );
    for (name, carrier) in [("spline", ruling()), ("line", line)] {
        let got = PcurveCache::certify_general(
            std::sync::Arc::unwrap_or_clone(Arc::clone(&bent)),
            0.0,
            1.0,
            &carrier,
            &quarter_cylinder_wall(),
            band(),
            FittedLane::certified(),
        );
        let Err(refusal @ PcurveCertifyError::FittedLimb { limb, .. }) = got else {
            panic!("{name}: the bend between samples refuses at the hull: {got:?}");
        };
        // The bend sits on a break of the composite, so the hull reads
        // the stored image's value there past the band: the image's own
        // miss, which no loosening repairs.
        assert_eq!(
            limb,
            geom_brep::SsiLimb::HullValueChart,
            "{name}: check 4's hull reads the bend at its break"
        );
        assert_eq!(
            refusal.ending(Reading::AtRest),
            geom_brep::recourse::defect_ending(Reading::AtRest),
            "{name}: a stored image a millimetre off is a stored contradiction: {refusal_at}",
            refusal_at = refusal.render(geom_brep::recourse::Reading::Build)
        );
    }
}

/// The bilinear wall `z = 0` over `[0, 1]²`, its chart the identity.
fn flat_wall() -> NurbsSurface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("knots");
    let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
        .into_iter()
        .map(|(x, y)| Point3::new(x, y, 0.0))
        .collect();
    NurbsSurface::new(k.clone(), k, control, vec![1.0; 4]).expect("the wall builds")
}

/// **The derived route for a closed-form carrier**: the mint's two
/// doors in its order, `general_image` over the edge's interval and
/// then `certify_general`. An off-iso line on a flat wall has a
/// straight foot path, and its degree-1 image certifies. A circle's and
/// an ellipse's foot path bends, and their image is the finer one the
/// producer climbs to, which certifies on the quarter cylinder and on a
/// ring wall in two sub-arcs, where the circle crosses the knot line
/// between them and the image breaks there.
fn the_derived_route_certifies_a_line_and_a_bending_carrier<
    T: geom_core::Certifies + geom_core::CertifiedBounds,
>() {
    let r = core::f64::consts::FRAC_1_SQRT_2;
    let diagonal = Curve3::line(
        Point3::new(0.1, 0.2, 0.0),
        geom::stated_direction(Vec3::new(r, r, 0.0)),
    );
    derived_route_certifies::<T>("the diagonal", &diagonal, (0.0, 0.9), &flat_wall());
    let quarter = fixture::quarter_cylinder_wall();
    derived_route_certifies::<T>("the circle", &circle(0.5), (0.1, 1.4), &quarter);
    derived_route_certifies::<T>("the ellipse", &ellipse(), (0.1, 1.4), &quarter);
    derived_route_certifies::<T>(
        "the circle across a knot line",
        &circle(0.0),
        (0.0, 1.2),
        &ring_wall(),
    );
}

/// `general_image` over `span`, which fits the image and admits it
/// through `certify_general` within ε. At `Interval` a degree-5 image is about 1e-12 m
/// wide at a sample, which an ε of that size reads in band.
fn derived_route_certifies<T: geom_core::Certifies + geom_core::CertifiedBounds>(
    name: &str,
    carrier: &Curve3<f64>,
    span: (f64, f64),
    wall: &NurbsSurface<f64>,
) {
    let lane = FittedLane::<T>::certified();
    let lift = |x: f64| T::from_f64(x);
    let carrier = carrier.map_scalar(geom_core::lift::Stated(lift));
    let wall = wall.map_scalar(lift);
    let (t0, t1) = (lift(span.0), lift(span.1));
    let got = lane.general_image(&carrier, (t0, t1), &Surface::Nurbs(Arc::new(wall)), band());
    match got {
        Ok(row) => assert!(
            matches!(row.pcurve(), Pcurve::Fitted(_))
                && row.certificate().envelope.hi() <= band().zero(),
            "{name}: a fitted row within ε at {}: {:?}",
            T::NAME,
            row.certificate()
        ),
        // The lane's gap: a map residual escalated, as the lane names it.
        Err(PcurveCertifyError::Escalated {
            check: geom_brep::PcurveCheck::GeneralLane,
            ..
        }) if T::NAME == "interval" && band().zero() < 2e-12 => {}
        Err(e) => panic!("{name}: the derived image certifies at {}: {e:?}", T::NAME),
    }
}

/// **A knot crossing anywhere along the rim**: the ring's circle over
/// spans whose crossing of the `u = ½` knot line falls at a foot of the
/// first rung's schedule, between two feet, a millionth to a thousandth
/// of a step past one, and within a few feet of either end of the span.
/// The crossing is a node of every rung wherever it falls, and the image
/// certifies.
fn a_knot_crossing_anywhere_certifies<T: geom_core::Certifies + geom_core::CertifiedBounds>() {
    let ring = ring_wall();
    let mut spans = vec![
        ("at a foot", (0.0, 1.2)),
        ("between feet", (0.013, 1.2)),
        ("between feet, short", (0.0, 1.19)),
        ("between feet, both ends in", (0.05, 1.17)),
        ("near the start", (0.57, 1.2)),
        ("near the end", (0.0, 0.63)),
    ];
    for d in [3e-6, 3e-5, 3e-4, 3e-3] {
        spans.push(("past a foot", (0.0, 0.6 / (0.5 + d / 32.0))));
    }
    for (name, span) in spans {
        derived_route_certifies::<T>(&format!("{name} {span:?}"), &circle(0.0), span, &ring);
    }
}

#[test]
fn a_knot_crossing_anywhere_certifies_at_f64() {
    a_knot_crossing_anywhere_certifies::<f64>();
}

#[test]
fn a_knot_crossing_anywhere_certifies_at_interval() {
    a_knot_crossing_anywhere_certifies::<geom_core::Interval>();
}

#[test]
fn the_derived_route_certifies_a_line_and_a_bending_carrier_at_f64() {
    the_derived_route_certifies_a_line_and_a_bending_carrier::<f64>();
}

#[test]
fn the_derived_route_certifies_a_line_and_a_bending_carrier_at_interval() {
    the_derived_route_certifies_a_line_and_a_bending_carrier::<geom_core::Interval>();
}

/// The unit cylinder over `z ∈ [−½, ½]` through `1.2` rad from `x̂`, in two
/// rational quadratic sub-arcs: its `u = ½` knot line is the joint.
fn ring_wall() -> NurbsSurface<f64> {
    let h = 0.6_f64;
    let mut ku = vec![0.0; 3];
    ku.extend([0.5; 2]);
    ku.extend([1.0; 3]);
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for j in 0..=4 {
        let theta = f64::from(j) * h / 2.0;
        let (reach, w) = if j % 2 == 1 {
            (1.0 / (h / 2.0).cos(), (h / 2.0).cos())
        } else {
            (1.0, 1.0)
        };
        for z in [-0.5, 0.5] {
            control.push(Point3::new(reach * theta.cos(), reach * theta.sin(), z));
            weights.push(w);
        }
    }
    NurbsSurface::new(
        KnotVector::clamped(ku, 2).expect("the ring's u knots"),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("the ring's v knots"),
        control,
        weights,
    )
    .expect("the ring builds")
}

fn read_off(
    e: &geom_brep::PcurveCertifyError,
    chart: Option<geom::SurfaceKind>,
    carrier: Option<geom::CurveKind>,
) -> bool {
    let geom_brep::PcurveCertifyError::Incidence(r) = e else {
        return false;
    };
    matches!(r.read(), geom_brep::IncidenceRead::Off(_)) && kinds_are(r.kinds(), chart, carrier)
}

fn kinds_are(
    kinds: Option<(geom::SurfaceKind, geom::CurveKind)>,
    chart: Option<geom::SurfaceKind>,
    carrier: Option<geom::CurveKind>,
) -> bool {
    kinds.is_some_and(|(c, k)| chart.is_none_or(|x| x == c) && carrier.is_none_or(|x| x == k))
}
