//! An ellipse held on its arc is imaged and bounded from the point it
//! stores, at every size: its plane chart image certifies on its own
//! plane and refuses a plane the band's width off it, and the cone's
//! incidence bound and its focal chart image pass a cone section whose
//! centre lies megametres off the arc it serves.
//!
//! The oracles, taken in 60-digit arithmetic on the stored numbers each
//! fixture prints (anchor, axis, seam, semi-axes, phase, span): every
//! ellipse below lies in its own plane to 1e-16 m over the span, and
//! every cone section lies on its cone to 1.3e-16 m over the edge's span.
//! So a refusal on the own plane or the own cone, or
//! `geom_brep::ConeFaceRead::EllipseOnCone` read off or in band, is a false refusal;
//! a certificate `30 ε` off would be a wrong one.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Conic, Curve3, Ellipse, Frame, Surface};
use geom_brep::intersect::{PlaneConeSection, plane_cone_section};
use geom_brep::props::{PropsError, curved_face_loops};
use geom_core::{Point3, Size, Vec3};

/// The anchored ellipse `plane_cone_section` mints, of semi-axes `a` and
/// `b`, its anchor off the origin and its frame turned off the axes.
#[allow(clippy::disallowed_methods)]
fn anchored(a: f64, b: f64) -> Ellipse<f64> {
    Ellipse::anchored(
        Point3::new(1.3, -0.7, 0.4),
        Vec3::new(
            0.552_224_005_079_454_5,
            0.311_002_641_842_427_3,
            0.773_515_355_362_152_8,
        ),
        Vec3::new(
            0.681_651_412_537_234_2,
            -0.702_621_773_621_506,
            -0.204_142_095_166_485_82,
        ),
        Size::fixture(a),
        Size::fixture(b),
    )
}

/// `e`'s own plane lifted `lift` along its normal.
#[allow(clippy::disallowed_methods)]
fn plane_of(e: &Ellipse<f64>, lift: f64) -> Surface<f64> {
    let (n, u) = (e.axis(), e.plane_basis().0);
    Surface::Plane {
        frame: Frame::new(Point3::new(1.3, -0.7, 0.4) + n * lift, n, u),
    }
}

/// `chart_pcurve` then the certificate over ten metres of arc either side
/// of the anchor.
fn certify(e: Ellipse<f64>, plane: &Surface<f64>) -> Result<(), String> {
    let carrier = Curve3::Ellipse(e);
    let half = 10.0 / e.semi_v();
    let image = geom_brep::chart_pcurve(&carrier, plane, band()).map_err(|r| format!("{r:?}"))?;
    geom_brep::PcurveCache::certify(image, -half, half, &carrier, plane, band())
        .map(|_| ())
        .map_err(|r| format!("{r:?}"))
}

#[test]
fn a_far_sections_plane_image_certifies_on_its_own_plane_at_every_size() {
    let eps = band().zero();
    for a in [1e3_f64, 1e6, 1e9] {
        for (shape, b) in [("fat", 0.3 * a), ("thin", 1.04 * a.sqrt())] {
            let e = anchored(a, b);
            assert!(
                certify(e, &plane_of(&e, 0.0)).is_ok(),
                "{shape} a = {a:e}: the image on its own plane refuses: {:?}",
                certify(e, &plane_of(&e, 0.0))
            );
            assert!(
                certify(e, &plane_of(&e, 30.0 * eps)).is_err(),
                "{shape} a = {a:e}: the image certifies on a plane 30 ε off"
            );
        }
    }
}

/// The cone `z ≥ 1` of half-angle `0.5` about the `z` axis, and the
/// section by the plane through the point at slant `1` on the generator
/// at azimuth `0`, tilted `delta` from the plane parallel to the opposite
/// generator: an ellipse whose centre runs off as `1/delta`.
#[allow(clippy::disallowed_methods)]
fn near_parabola(delta: f64) -> Option<(Surface<f64>, Curve3<f64>, Point3<f64>)> {
    near_parabola_at(delta, Vec3::new(0.0, 0.0, 0.0))
}

/// [`near_parabola`] with the cone and the plane moved by `off`; `None`
/// where the section is past what `plane_cone_section` mints at this ε.
fn near_parabola_at(
    delta: f64,
    off: Vec3<f64>,
) -> Option<(Surface<f64>, Curve3<f64>, Point3<f64>)> {
    let alpha = 0.5_f64;
    let cone = Surface::Cone {
        frame: Frame::new(
            Point3::new(0.0, 0.0, 1.0) + off,
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
        half_angle: geom::HalfAngle::fixture(alpha),
    };
    let q = Point3::new(alpha.sin(), 0.0, 1.0 + alpha.cos()) + off;
    let n = Vec3::new((alpha + delta).cos(), 0.0, (alpha + delta).sin());
    let plane = Surface::Plane {
        frame: Frame::new(q, n, Vec3::unit_y()),
    };
    let reach = geom_brep::Reach::fixture(q, 4.0);
    let Ok(PlaneConeSection::TiltedEllipse(section)) =
        plane_cone_section(&plane, &cone, &reach, band())
    else {
        return None;
    };
    Some((cone, section, q))
}

#[test]
fn a_far_cone_sections_arc_is_bounded_on_its_cone() {
    for delta in [1e-2_f64, 1e-5, 1e-8] {
        // A section past what this ε mints (`a = 4.2e7` at 1e-6) is
        // no row.
        let Some((cone, section, q)) = near_parabola(delta) else {
            assert!(
                delta < 1e-4,
                "δ = {delta:e}: the plane meets the cone in an ellipse"
            );
            continue;
        };
        let Curve3::Ellipse(e) = section else {
            panic!("an ellipse")
        };
        let (a, b) = e.semi_axes();
        let t = e.param_in(q, (-3.0, 3.0));
        let half = 0.5 / b.min(a);
        let edge = crate::shared::topo::edge(section, t - half, t + half, 0, 1);
        // The one edge does not close a loop, so the lane answers
        // `ChartLoopOpen` after every edge's incidence has passed.
        match curved_face_loops(&cone, &[&[edge]], geom_brep::FaceSense::ALONG, band()) {
            Err(PropsError::ChartLoopOpen) => {}
            other => {
                panic!("δ = {delta:e}, a = {a:e}: the arc on the cone is not read on it: {other:?}")
            }
        }
    }
}

/// The near-parabolic section's arc against its cone moved `k ε` off
/// along its axis (`k ε / sin α`): the lane reads its incidence.
fn against_moved_cone(
    delta: f64,
    k: f64,
) -> Option<Result<geom_brep::props::FaceContribution<f64>, PropsError>> {
    let (_, section, q) = near_parabola(delta)?;
    let Curve3::Ellipse(e) = section else {
        panic!("an ellipse")
    };
    let (a, b) = e.semi_axes();
    let t = e.param_in(q, (-3.0, 3.0));
    let half = 0.5 / b.min(a);
    #[allow(clippy::disallowed_methods)]
    let moved = Surface::Cone {
        frame: Frame::new(
            Point3::new(0.0, 0.0, 1.0 + k * band().zero() / 0.5_f64.sin()),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
        half_angle: geom::HalfAngle::fixture(0.5),
    };
    let edge = crate::shared::topo::edge(section, t - half, t + half, 0, 1);
    Some(curved_face_loops(
        &moved,
        &[&[edge]],
        geom_brep::FaceSense::ALONG,
        band(),
    ))
}

#[test]
fn a_far_cone_sections_arc_off_its_cone_reads_the_distance() {
    let eps = band().zero();
    for delta in [1e-1_f64, 1e-4, 1e-8] {
        // A section past what this ε mints is no row.
        let Some(at_five) = against_moved_cone(delta, 5.0) else {
            assert!(
                delta < 1e-4,
                "δ = {delta:e}: the plane meets the cone in an ellipse"
            );
            continue;
        };
        match at_five {
            Err(PropsError::Escalated { cause, .. }) => {
                let geom_core::ErrorTextReading::Value(m) =
                    cause.margin.diagnostic_f64_for_error_text()
                else {
                    panic!("δ = {delta:e}: 5 ε off reads no margin: {cause:?}")
                };
                assert!(
                    (4.0 * eps..6.0 * eps).contains(&m),
                    "δ = {delta:e}: 5 ε off reads {m:e}"
                );
            }
            other => panic!("δ = {delta:e}: 5 ε off is not in band: {other:?}"),
        }
        for k in [30.0, 300.0] {
            assert!(
                matches!(
                    against_moved_cone(delta, k),
                    Some(Err(PropsError::OffSurface {
                        what
                    })) if what == geom_brep::ConeFaceRead::EllipseOnCone.erased()),
                "δ = {delta:e}: {k} ε off is not off the cone: {:?}",
                against_moved_cone(delta, k)
            );
        }
    }
}

/// The unit circle about the origin in the plane `z = 0`, and its plane
/// image's two heights with `δ·f(t − m)` added to the first, `f` one of
/// `1`, `sin`, `cos − 1`, written through the circle's own heights
/// (`cos t`, `sin t` are its heights along `x`, `y`).
#[allow(clippy::disallowed_methods)]
fn perturbed_circle(kind: &str, delta: f64, m: f64) -> (Curve3<f64>, Surface<f64>, Pcurve) {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let carrier = Curve3::Circle(geom::Circle::new(frame, Size::fixture(1.0)));
    let plane = Surface::Plane { frame };
    let Ok(Pcurve::Harmonic {
        u: Channel::Along(fu),
        v,
    }) = geom_brep::chart_pcurve(&carrier, &plane, band())
    else {
        panic!("a circle on its plane images as its two heights")
    };
    let Some(conic) = carrier.conic() else {
        unreachable!("a circle")
    };
    let p = conic.position();
    let (cos, sin) = (
        p.height(Point3::origin(), Vec3::unit_x()),
        p.height(Point3::origin(), Vec3::unit_y()),
    );
    let (sm, cm) = m.sin_cos();
    let moved = match kind {
        "constant" => fu.shifted(delta),
        // sin(t − m) = cos m·sin t − sin m·cos t
        "sine" => fu
            .sum(&sin.scaled(delta * cm))
            .sum(&cos.scaled(-delta * sm)),
        // cos(t − m) − 1 = cos m·cos t + sin m·sin t − 1
        "bend" => fu
            .sum(&cos.scaled(delta * cm))
            .sum(&sin.scaled(delta * sm))
            .shifted(-delta),
        _ => unreachable!(),
    };
    let image = Pcurve::Harmonic {
        u: Channel::Along(moved),
        v,
    };
    (carrier, plane, image)
}

type Pcurve = geom_brep::Pcurve<f64>;
use geom_brep::Channel;

/// **Each term of the plane envelope holds a miss of its own** over a
/// span `m ± w`: an image moved by a constant (the value at the middle),
/// by `sin(t − m)` (the first derivative's `sin s`) and by
/// `cos(t − m) − 1` (the second's `1 − cos s`), each sized so its sup
/// over the span is `0.9 ε`, which certifies, and `2 ε`, which does not.
/// Read at `Interval`, where the closed form is the whole statement (the
/// sampled schedule, which would catch a `2 ε` miss on its own, runs at
/// `f64` only): an envelope read as zero certifies the constant's
/// `2 ε`; one that drops `D′·sin s`, the sine's; one that drops
/// `D″·(1 − cos s)`, the bend's; one read at the middle alone, the
/// sine's and the bend's.
#[test]
fn each_term_of_the_plane_envelope_holds_its_own_miss() {
    let eps = band().zero();
    let (m, w) = (0.7_f64, 0.1_f64);
    for (kind, unit) in [
        ("constant", 1.0),
        ("sine", w.sin()),
        ("bend", 1.0 - w.cos()),
    ] {
        for (k, certifies) in [(0.9, true), (2.0, false)] {
            let (carrier, plane, image) = perturbed_circle(kind, k * eps / unit, m);
            let iv = <geom_core::Interval as geom_core::Real>::from_f64;
            let embed = geom_core::lift::Embed;
            let got = geom_brep::PcurveCache::certify(
                image.fixture_at(embed),
                iv(m - w),
                iv(m + w),
                &carrier.fixture_at(embed),
                &plane.fixture_at(embed),
                band(),
            );
            assert_eq!(
                got.is_ok(),
                certifies,
                "{kind} moved to {k} ε over the span, at Interval: {:?}",
                got.map(|c| geom_core::test_support::RawEnds::hi(c.certificate().envelope))
            );
        }
    }
}

/// Certify `image` of `carrier` on `plane` over `m ± w` at `Interval`,
/// where check 4's closed form is the whole statement: the envelope's
/// upper end, or the refusal.
fn envelope_at_interval(
    image: &Pcurve,
    carrier: &Curve3<f64>,
    plane: &Surface<f64>,
    (m, w): (f64, f64),
) -> Result<f64, geom_brep::PcurveCertifyError> {
    let iv = <geom_core::Interval as geom_core::Real>::from_f64;
    let embed = geom_core::lift::Embed;
    geom_brep::PcurveCache::certify(
        image.fixture_at(embed),
        iv(m - w),
        iv(m + w),
        &carrier.fixture_at(embed),
        &plane.fixture_at(embed),
        band(),
    )
    .map(|c| geom_core::test_support::RawEnds::hi(c.certificate().envelope))
}

/// **The plane envelope holds the carrier's distance off the plane**:
/// the unit circle's image on `z = 0`, certified against the same
/// circle stated `0.9 ε` above that plane, reads an envelope of at least
/// that distance (the miss's normal component, `−G_n`), at both ε. An
/// envelope that dropped the normal component would read zero here.
#[test]
#[allow(clippy::disallowed_methods)]
fn the_plane_envelope_holds_the_carriers_distance_off_its_plane() {
    let eps = band().zero();
    let (m, w) = (0.7_f64, 0.1_f64);
    let (_, plane, image) = perturbed_circle("constant", 0.0, m);
    let lifted = Frame::new(
        Point3::new(0.0, 0.0, 0.9 * eps),
        Vec3::unit_z(),
        Vec3::unit_x(),
    );
    let off = Curve3::Circle(geom::Circle::new(lifted, Size::fixture(1.0)));
    let envelope = envelope_at_interval(&image, &off, &plane, (m, w))
        .unwrap_or_else(|e| panic!("0.9 ε off its plane certifies at Interval: {e:?}"));
    assert!(
        envelope >= 0.9 * eps * (1.0 - 1e-6),
        "the envelope {envelope:e} holds the carrier's 0.9 ε = {:e} off the plane",
        0.9 * eps
    );
}

/// **The plane envelope charges the chart frame's rounding at the
/// carrier's offset from the chart's origin**: the unit circle in
/// a generic plane whose origin sits `L` away along the plane's `u`. Its image's
/// heights are about that origin, so image and check form the same
/// heights and the miss reads zero; the frame's rounding, charged at the
/// offset's size, is what stands between that zero and the heights'
/// rounding at `L`'s scale.
///
/// - At `f64` the jets are values, so the charge is the envelope's only
///   term: at `L = 1e3` it certifies with an envelope of at least the
///   frame's measured rounding times `L` (about 6e-13 m), at both ε. An
///   envelope that dropped the charge would read zero.
/// - At `Interval` the jets' own widths carry the rounding as well: at
///   `L = 1e9` the envelope passes ε and does not certify.
#[test]
#[allow(clippy::disallowed_methods)]
fn the_plane_envelope_charges_a_far_chart_origins_rounding() {
    let (m, w) = (0.7_f64, 0.1_f64);
    // A generic frame, whose stored axes the frame's rounding measures
    // off a rotation (an axis-aligned frame's is zero).
    let (n, u) = (
        Vec3::new(
            0.552_224_005_079_454_5,
            0.311_002_641_842_427_3,
            0.773_515_355_362_152_8,
        ),
        Vec3::new(
            0.681_651_412_537_234_2,
            -0.702_621_773_621_506,
            -0.204_142_095_166_485_82,
        ),
    );
    let carrier = Curve3::Circle(geom::Circle::new(
        Frame::new(Point3::origin(), n, u),
        Size::fixture(1.0),
    ));
    let far_plane = |far: f64| Surface::Plane {
        frame: Frame::new(Point3::origin() + u * far, n, u),
    };
    let image_on = |plane: &Surface<f64>| {
        geom_brep::chart_pcurve(&carrier, plane, band())
            .unwrap_or_else(|e| panic!("the circle's plane image mints: {e:?}"))
    };
    let far = 1e3_f64;
    let plane = far_plane(far);
    let Surface::Plane { frame } = plane else {
        unreachable!("a plane")
    };
    let (d_w, d_seam) = frame.rounding();
    let charge = (d_w + d_seam) * far;
    let envelope =
        geom_brep::PcurveCache::certify(image_on(&plane), m - w, m + w, &carrier, &plane, band())
            .map(|c| c.certificate().envelope)
            .unwrap_or_else(|e| panic!("L = {far:e}: certifies at f64: {e:?}"));
    assert!(
        charge > 0.0 && envelope >= charge,
        "L = {far:e}: the envelope {envelope:e} holds the frame's rounding at the offset, {charge:e}"
    );
    let plane = far_plane(1e9);
    let got = envelope_at_interval(&image_on(&plane), &carrier, &plane, (m, w));
    assert!(got.is_err(), "L = 1e9 at Interval: {got:?}");
}

/// `chart_pcurve` then the certificate of `section` on `cone` over
/// `±0.5/b` about the anchor `q`.
fn certify_on(cone: &Surface<f64>, section: &Curve3<f64>, q: Point3<f64>) -> Result<(), String> {
    let Curve3::Ellipse(e) = section else {
        panic!("an ellipse")
    };
    let (a, b) = e.semi_axes();
    let t = e.param_in(q, (-3.0, 3.0));
    let half = 0.5 / b.min(a);
    let image = geom_brep::chart_pcurve(section, cone, band()).map_err(|r| format!("{r:?}"))?;
    geom_brep::PcurveCache::certify(image, t - half, t + half, section, cone, band())
        .map(|_| ())
        .map_err(|r| format!("{r:?}"))
}

/// The oracle's reading of any image's miss of `section` over `±0.5/b`
/// about the anchor `q`, as `(floor, top)`: the larger of the arc's own
/// distance from the cone (`|ρ·cos α − h·sin α|` at 129 stations,
/// `Interval` on the stored doubles) and, where the image mints, its
/// own (`geom_brep::pcurve_cache::test_support_focal_oracle::cone_truth_bounds`). The
/// floor is rigorous; the top is the stations' enclosures' upper end,
/// wide where the stored coordinates are.
fn miss_on(cone: &Surface<f64>, section: &Curve3<f64>, q: Point3<f64>) -> (f64, f64) {
    let Curve3::Ellipse(e) = section else {
        panic!("an ellipse")
    };
    let (a, b) = e.semi_axes();
    let t = e.param_in(q, (-3.0, 3.0));
    let half = 0.5 / b.min(a);
    let embed = geom_core::lift::Embed;
    let iv = <geom_core::Interval as geom_core::Real>::from_f64;
    let Surface::Cone { frame, half_angle } = cone.fixture_at(embed) else {
        unreachable!("a cone")
    };
    let curve = section.fixture_at(embed);
    let (sin_a, cos_a) = half_angle.sin_cos();
    let arc: Vec<geom_core::Interval> = (0..=128)
        .map(|i| t - half + 2.0 * half * f64::from(i) / 128.0)
        .map(|s| {
            let w = curve.eval(iv(s)) - frame.origin();
            let h = w.dot(frame.axis());
            let rho = (w - frame.axis() * h).norm();
            geom_core::Real::abs(rho * cos_a - h * sin_a)
        })
        .collect();
    let (arc_lo, arc_hi) = arc.iter().fold((0.0_f64, 0.0_f64), |(lo, hi), &d| {
        (
            lo.max(geom_core::test_support::RawEnds::lo(d)),
            hi.max(geom_core::test_support::RawEnds::hi(d)),
        )
    });
    let (image_lo, image_hi) = match geom_brep::chart_pcurve(section, cone, band()) {
        Ok(geom_brep::Pcurve::FocalSection(image)) => {
            geom_brep::pcurve_cache::test_support_focal_oracle::cone_truth_bounds(
                &image,
                section,
                cone,
                (t - half, t + half),
            )
        }
        _ => (0.0, f64::INFINITY),
    };
    (arc_lo.max(image_lo), arc_hi.max(image_hi))
}

/// **The focal image of a near-parabolic section certifies on its cone
/// where its own true miss is well inside the band, and refuses where it
/// stands past it**, at every size the section is minted at, at both ε,
/// with the section's centre megametres off the arc and the whole
/// fixture at the origin or moved `1e3`, `1e6` off it. Each verdict is
/// read off the oracle, not a table (`miss_on`): refused where the floor
/// under the true miss stands past ε, certified where the stations'
/// upper end stays under `ε/4`, and either way between. A section moved `30 ε` off
/// its cone is refused wherever the unmoved one certifies.
///
/// The oracles' figures (60 digits; the scripts and output are in the
/// PR): the stored arcs lie on their cone to 1.3e-16 m at the origin,
/// 1.7e-14 m at `1e3` and 2.6e-11 m at `1e6`, where the arc's own
/// doubles are that coarse, so at `1e6` off and ε 1e-12 the unmoved
/// section refuses. The image misses its arc by 1.29e-12 m at
/// `a = 4.2e9`: there its `β`, a double, cannot hold the section's
/// Kepler parameter finely enough, so at ε 1e-12, the one ε that mints a
/// section that size, it refuses.
#[test]
fn a_far_cone_sections_focal_image_certifies_on_its_cone_and_refuses_off_it() {
    let eps = band().zero();
    let (mut certified, mut refused) = (0, 0);
    for far in [0.0_f64, 1e3, 1e6] {
        let off = Vec3::new(far, 0.7 * far, -0.3 * far);
        let mut minted = 0;
        for delta in [
            1e-1_f64, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10,
        ] {
            let Some((cone, section, q)) = near_parabola_at(delta, off) else {
                continue;
            };
            minted += 1;
            let Curve3::Ellipse(e) = &section else {
                panic!("an ellipse")
            };
            let a = e.semi_axes().0;
            let at = format!("{far:e} off, δ = {delta:e}, a = {a:e}");
            let (floor, top) = miss_on(&cone, &section, q);
            let on = certify_on(&cone, &section, q);
            if floor > eps {
                assert!(on.is_err(), "{at}: certified with a true miss of {floor:e}");
                refused += 1;
            } else if top <= 0.25 * eps {
                assert!(
                    on.is_ok(),
                    "{at}: a true miss under {top:e} refused: {on:?}"
                );
                certified += 1;
            }
            if on.is_ok() {
                // Moved along the axis by `30 ε / sin α`: 30 ε off the cone.
                let moved = section
                    .translated(Vec3::unit_z() * (30.0 * eps / 0.5_f64.sin()))
                    .unwrap();
                assert!(
                    certify_on(&cone, &moved, q).is_err(),
                    "{at}: the image certifies for a section 30 ε off its cone"
                );
            }
        }
        assert!(
            minted >= 5,
            "{far:e} off: the ladder mints {minted} sections"
        );
    }
    assert!(
        certified >= 8,
        "the ladder certifies {certified} sections on the oracle's word"
    );
    if eps <= 1e-11 {
        assert!(
            refused >= 1,
            "at ε {eps:e} the ladder refuses {refused} sections on the oracle's word"
        );
    }
}
