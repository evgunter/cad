//! The tilted plane × cone ellipse's exact chart image on its cone
//! (`Pcurve::FocalSection`'s cone instance): derived by `chart_pcurve`, exact against
//! the carrier through the chart map, certified with a rounding-scale
//! envelope, and refused when any of its numbers is wrong.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf::{at_apex, off_cone};
use crate::shared::tol::{band, eps};
use geom::{Curve3, Surface};
use geom_brep::intersect::{PlaneConeSection, plane_cone_section};
use geom_brep::{
    EnvelopeStatement, FocalImage, Pcurve, PcurveCache, PcurveCertifyError, chart_pcurve,
    chart_pcurve_over,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{Affine3, Interval, Point3, Real, Vec3};

/// A cone off the origin about a skew axis, given with either axis
/// sign. The two are the same locus; the cut below lies on the `+axis`
/// nappe of the first and the mirror nappe of the second.
fn cone(axis_sign: f64) -> Surface<f64> {
    cone_at(axis_sign, 0.45)
}

/// [`cone`] at another half-angle.
fn cone_at(axis_sign: f64, half_angle: f64) -> Surface<f64> {
    let axis = Vec3::new(0.2, -0.3, 1.0).normalize() * axis_sign;
    let seed = Vec3::unit_x();
    Surface::Cone {
        frame: geom::Frame::new(
            Point3::new(0.4, -0.7, 0.2),
            axis,
            (seed - axis * seed.dot(axis)).normalize(),
        ),
        slope: geom::ConeSlope::fixture_half_angle(half_angle),
    }
}

/// The section of `cone(+1)` by a plane tilted 0.5 rad off its axis,
/// 2.5 along it from the apex: an ellipse on the `+axis` nappe.
fn section() -> Curve3<f64> {
    section_of(0.45, 0.5)
}

/// The section of `cone_at(1, half_angle)` by a plane tilted `tilt` off
/// its axis, 2.5 along it from the apex.
fn section_of(half_angle: f64, tilt: f64) -> Curve3<f64> {
    let surface = cone_at(1.0, half_angle);
    let Surface::Cone {
        frame: carrier_frame,
        ..
    } = surface
    else {
        unreachable!()
    };
    let (apex, axis) = (carrier_frame.origin(), carrier_frame.axis());
    let side = axis.cross(Vec3::unit_x()).normalize();
    let normal = (axis * tilt.cos() + side * tilt.sin()).normalize();
    let plane = Surface::Plane {
        frame: geom::Frame::new(apex + axis * 2.5, normal, side.cross(normal)),
    };
    let Ok(PlaneConeSection::TiltedEllipse(e)) =
        plane_cone_section(&plane, &surface, &at_apex(&surface, 3.0), band())
    else {
        panic!("a {tilt} rad tilt of a {half_angle} rad cone is an ellipse");
    };
    e
}

/// The same locus traversed backwards (the arc-side rule's cw arm).
fn reversed(e: &Curve3<f64>) -> Curve3<f64> {
    let &Curve3::Ellipse(conic_k) = e else {
        unreachable!()
    };
    let (center, axis, u_ref) = (
        conic_k.frame().origin(),
        conic_k.frame().axis(),
        conic_k.frame().u_ref(),
    );
    let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
    Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(center, -axis, u_ref),
        geom_core::Size::fixture(semi_u),
        geom_core::Size::fixture(semi_v),
    ))
}

/// The same ellipse seamed `k` quarter turns on, at each of its four
/// principal vertices in turn: `u_ref` turned about `axis` and, on an
/// odd turn, the semi-axes swapped.
fn seamed(e: &Curve3<f64>, k: u32) -> Curve3<f64> {
    let &Curve3::Ellipse(conic_k) = e else {
        unreachable!()
    };
    let (center, axis, u_ref) = (
        conic_k.frame().origin(),
        conic_k.frame().axis(),
        conic_k.frame().u_ref(),
    );
    let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
    let (u_ref, semi_u, semi_v) = match k % 4 {
        0 => (u_ref, semi_u, semi_v),
        1 => (axis.cross(u_ref), semi_v, semi_u),
        2 => (-u_ref, semi_u, semi_v),
        _ => (-axis.cross(u_ref), semi_v, semi_u),
    };
    Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(center, axis, u_ref),
        geom_core::Size::fixture(semi_u),
        geom_core::Size::fixture(semi_v),
    ))
}

/// Every pairing of nappe and traversal, seamed at each principal
/// vertex: the image is the cone instance of the `FocalSection` form,
/// maps onto the carrier at rounding scale over two periods (the
/// azimuth's branch never jumps), and certifies over a span longer than
/// a half-turn with a rounding-scale envelope. A carrier seamed at a
/// minor vertex is read in its major frame through the image's `t0`.
#[test]
fn the_image_is_exact_on_both_nappes_and_both_traversals() {
    for axis_sign in [1.0, -1.0] {
        let surface = cone(axis_sign);
        let carriers = [section(), reversed(&section())]
            .iter()
            .flat_map(|e| (0..4).map(|k| seamed(e, k)))
            .collect::<Vec<_>>();
        for carrier in carriers {
            let what = format!("axis sign {axis_sign}, carrier {carrier:?}");
            let image = chart_pcurve(&carrier, &surface, band()).unwrap();
            let Pcurve::FocalSection(FocalImage { beta, sense, .. }) = image else {
                panic!("{what}: expected the cone-section image, got {image:?}");
            };
            assert!(
                beta.abs() > 0.05,
                "{what}: a genuinely eccentric projection"
            );
            assert_eq!(sense.abs(), 1.0, "{what}");
            for i in 0..=64 {
                let t = -3.0 + 9.0 * f64::from(i) / 64.0;
                let uv = image.eval(t);
                let d = surface.eval(uv.x, uv.y).distance(carrier.eval(t));
                assert!(d < 1e-12, "{what}: t {t}: {d:e}");
            }
            // The row is the image placed over the span it certifies on
            // (C4).
            let row = chart_pcurve_over(&carrier, 0.3, 4.0, &surface, band()).unwrap();
            let cache = PcurveCache::certify(row, 0.3, 4.0, &carrier, &surface, band())
                .unwrap_or_else(|e| {
                    panic!(
                        "{what}: {e_at}",
                        e_at = e.render(geom_brep::recourse::Reading::Build)
                    )
                });
            let cert = cache.certificate();
            assert!(
                cert.envelope < 1e-12,
                "{what}: envelope {:e}",
                cert.envelope
            );
            assert!(
                matches!(cert.statement, EnvelopeStatement::MapResidualClosedForm),
                "{what}"
            );
        }
    }
}

/// **A cone section's slant is its height, held as the section is and
/// of degree one, and nothing else**: an angle channel, a free harmonic
/// and a height of degree two in its place are each refused as an image
/// of another kind, typed, at `f64` and at `Interval`, before any of the
/// lane's arithmetic reads them.
#[test]
fn a_cone_sections_slant_of_another_kind_or_degree_is_refused() {
    let surface = cone(1.0);
    let carrier = section();
    let Pcurve::FocalSection(good) = chart_pcurve(&carrier, &surface, band()).unwrap() else {
        unreachable!()
    };
    let geom_brep::Channel::Along(slant) = good.second else {
        panic!("a cone section's slant is its height")
    };
    let Some(conic) = carrier.conic() else {
        unreachable!()
    };
    let squared = conic.position().squared_distance(Point3::origin(), None);
    let others = [
        (
            "an angle",
            geom_brep::Channel::Angle {
                phase: 0.0,
                winding: 1,
            },
        ),
        (
            "a free harmonic",
            geom_brep::Channel::Free {
                c: slant.at(0.0),
                a: 0.0,
                b: 0.0,
                l: 0.0,
            },
        ),
        (
            "a height of degree two",
            geom_brep::Channel::Along(slant.sum(&squared.scaled(1e-9))),
        ),
    ];
    let iv = <Interval as Real>::from_f64;
    let embed = geom_core::lift::Embed;
    for (what, second) in others {
        let bad = Pcurve::FocalSection(FocalImage { second, ..good });
        let at_f64 = PcurveCache::certify(bad.clone(), 0.3, 4.0, &carrier, &surface, band());
        assert!(
            matches!(at_f64, Err(PcurveCertifyError::ImageMismatch { .. })),
            "{what} at f64: {at_f64:?}"
        );
        let at_interval = PcurveCache::certify(
            bad.fixture_at(embed),
            iv(0.3),
            iv(4.0),
            &carrier.fixture_at(embed),
            &surface.fixture_at(embed),
            band(),
        );
        assert!(
            matches!(at_interval, Err(PcurveCertifyError::ImageMismatch { .. })),
            "{what} at Interval: {at_interval:?}"
        );
    }
}

/// Each number of the image is load-bearing: one moved by `1e-6`, or
/// the image offered against a different cone, refuses certification.
#[test]
fn a_wrong_number_in_the_image_refuses() {
    let surface = cone(1.0);
    let carrier = section();
    let image = chart_pcurve(&carrier, &surface, band()).unwrap();
    let Pcurve::FocalSection(good) = image else {
        unreachable!()
    };
    let h = 1e-6;
    // The slant moves held as the section is (`moved_along`): by `h` at
    // its constant, its `cos t` and its `sin t`.
    let slant = |d: (f64, f64, f64)| {
        let mut second = good.second;
        second.moved_along(&carrier, d);
        second
    };
    let wrong = [
        (
            "u0",
            FocalImage {
                u0: good.u0 + h,
                ..good
            },
        ),
        (
            "t0",
            FocalImage {
                t0: good.t0 + h,
                ..good
            },
        ),
        (
            "v0",
            FocalImage {
                second: slant((h, 0.0, 0.0)),
                ..good
            },
        ),
        (
            "va",
            FocalImage {
                second: slant((0.0, h, 0.0)),
                ..good
            },
        ),
        (
            "vb",
            FocalImage {
                second: slant((0.0, 0.0, h)),
                ..good
            },
        ),
        (
            "beta",
            FocalImage {
                beta: good.beta + h,
                ..good
            },
        ),
        (
            "sense",
            FocalImage {
                sense: -good.sense,
                ..good
            },
        ),
    ];
    for (name, bad) in wrong {
        let bad = Pcurve::FocalSection(bad);
        assert!(
            PcurveCache::certify(bad, 0.3, 4.0, &carrier, &surface, band()).is_err(),
            "{name} moved by {h} still certifies"
        );
    }
    let Surface::Cone {
        frame: carrier_frame,
        slope,
    } = surface
    else {
        unreachable!()
    };
    let other = Surface::Cone {
        frame: carrier_frame,
        slope: geom::ConeSlope::fixture_half_angle(slope.half_angle() + h),
    };
    assert!(
        PcurveCache::certify(image, 0.3, 4.0, &carrier, &other, band()).is_err(),
        "the image certified against another cone"
    );
}

/// The envelope BOUNDS what it certifies. An image with `va` or `vb`
/// moved by a quarter of ε still certifies, and its residual is then
/// the moved slant `δ·(cos t | sin t)` along a unit generator — the
/// harmonic part carries only `cos α` of it, the Kepler remainder the
/// `sin α` rest. The certified envelope must cover the residual sampled
/// densely over the span. At `α = 1.2`, `cos α + sin α / 2 < 1`, so even
/// a HALVED remainder leaves the envelope under the residual: a
/// remainder dropped or shrunk is red here.
#[test]
fn the_envelope_covers_an_admitted_slant_error() {
    for (half_angle, tilt) in [(0.45, 0.5), (1.2, 0.2)] {
        let surface = cone_at(1.0, half_angle);
        let carrier = section_of(half_angle, tilt);
        let image = chart_pcurve(&carrier, &surface, band()).unwrap();
        let Pcurve::FocalSection(good) = image else {
            unreachable!()
        };
        let h = 0.25 * crate::shared::tol::eps();
        for (name, d) in [("va", (0.0, h, 0.0)), ("vb", (0.0, 0.0, h))] {
            let what = format!("alpha {half_angle}, {name} moved by eps/4");
            let mut second = good.second;
            second.moved_along(&carrier, d);
            let moved = Pcurve::FocalSection(FocalImage { second, ..good });
            let (t0, t1) = (0.3, 4.0);
            let cache = PcurveCache::certify(moved.clone(), t0, t1, &carrier, &surface, band())
                .unwrap_or_else(|e| {
                    panic!(
                        "{what}: {e_at}",
                        e_at = e.render(geom_brep::recourse::Reading::Build)
                    )
                });
            let envelope = cache.certificate().envelope;
            let sup = (0..=4096)
                .map(|i| {
                    let t = t0 + (t1 - t0) * f64::from(i) / 4096.0;
                    let uv = moved.eval(t);
                    surface.eval(uv.x, uv.y).distance(carrier.eval(t))
                })
                .fold(0.0, f64::max);
            assert!(sup > 0.9 * h, "{what}: off its carrier by {sup:e}");
            assert!(
                envelope >= sup,
                "{what}: envelope {envelope:e} under the sampled residual {sup:e}"
            );
        }
    }
}

/// The probe's generic rigid motion: a skew pose holds no exact zero
/// off the plane of the axis and the plane's normal.
fn skew() -> Affine3<f64> {
    Affine3::rotation_about_axis(
        Point3::new(0.37, -0.21, 0.13),
        Vec3::new(0.3, 0.5, 0.8).normalize(),
        0.7,
    )
}

/// A frustum's cone (half-angle `alpha`, height `s`, top radius `s/2`,
/// about `−y`) cut by the plane through `(0, s/2, 0)` whose normal
/// stands `f·(π/2 − α)` off the axis, all moved by [`skew`]: the
/// section, its cone, and `k = √(1 − e²)` for the projection's
/// eccentricity `e = tan α·tan φ`; or what the arm answered instead.
fn skew_section(alpha: f64, s: f64, f: f64) -> Result<(Curve3<f64>, Surface<f64>, f64), String> {
    let m = skew();
    let (top, foot) = (0.5 * s, 0.5 * s + s * alpha.tan());
    let surface = Surface::Cone {
        frame: geom::Frame::new(
            m.transform_point(Point3::new(0.0, s + top / alpha.tan(), 0.0)),
            m.transform_vec(Vec3::new(0.0, -1.0, 0.0)),
            m.transform_vec(Vec3::unit_x()),
        ),
        slope: geom::ConeSlope::fixture_half_angle(alpha),
    };
    let phi = f * (core::f64::consts::FRAC_PI_2 - alpha);
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            m.transform_point(Point3::new(0.0, 0.5 * s, 0.0)),
            m.transform_vec(Vec3::new(phi.sin(), phi.cos(), 0.0)),
            m.transform_vec(Vec3::unit_z()),
        ),
    };
    let across = (2.0 * foot).max((s * s + (foot + top).powi(2)).sqrt());
    let e = match plane_cone_section(&plane, &surface, &at_apex(&surface, across), band()) {
        Ok(PlaneConeSection::TiltedEllipse(e)) => e,
        other => return Err(format!("the arm answers {other:?}")),
    };
    let ecc = alpha.tan() * phi.tan();
    Ok((e, surface, (1.0 - ecc * ecc).sqrt()))
}

/// `image` with its vertex azimuth read off the cancelling sum
/// `r0 + ra` instead of off `ra`: the kernel's old arithmetic replayed
/// (`radial(center − apex) + radial(e_u·major)`, turned by the nappe's
/// sign), with `atan2` for `stable_azimuth`, which agrees with it mod τ.
fn read_off_the_sum(
    image: &Pcurve<f64>,
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
) -> Pcurve<f64> {
    let (
        &Pcurve::FocalSection(focal),
        &Curve3::Ellipse(ellipse),
        &Surface::Cone {
            frame: cone_frame, ..
        },
    ) = (image, carrier, surface)
    else {
        unreachable!()
    };
    let (center, e_u) = (ellipse.frame().origin(), ellipse.frame().u_ref());
    let (apex, axis, u_ref) = (cone_frame.origin(), cone_frame.axis(), cone_frame.u_ref());
    let semi_u = ellipse.semi_u();
    let radial = |v: Vec3<f64>| v - axis * v.dot(axis);
    let w = center - apex;
    let start = (radial(w) + radial(e_u * semi_u)) * w.dot(axis).signum();
    let u0 = start.dot(axis.cross(u_ref)).atan2(start.dot(u_ref));
    Pcurve::FocalSection(FocalImage { u0, ..focal })
}

/// `sup |S(P(t)) − C(t)|` over a whole turn.
fn whole_turn_miss(image: &Pcurve<f64>, carrier: &Curve3<f64>, surface: &Surface<f64>) -> f64 {
    (0..1024)
        .map(|i| {
            let t = core::f64::consts::TAU * f64::from(i) / 1024.0;
            let uv = image.eval(t);
            surface.eval(uv.x, uv.y).distance(carrier.eval(t))
        })
        .fold(0.0, f64::max)
}

/// **The vertex azimuth is read off `ra`, not off `r0 + ra`.** Near a
/// parabola `r0 + ra = (1 − e)·ra` cancels to `A·k²/2`, so in a skew
/// pose the centre's off-plane rounding (about `u·A`) turns the image by
/// about `u/k²` and it misses its far side by about `u·A/k²`. At
/// `α = atan ½`, scale `0.1`, `k ≈ 2.4e-3` (`A ≈ 3e4`) the image read off
/// the sum misses by about `1e-6`, and the minted one by about `u·A/k`.
///
/// What certification makes of the two depends on ε, so each verdict is
/// asserted where its miss puts it: the image read off the sum refuses
/// wherever its miss clears the band, and the minted one certifies
/// wherever its miss is under a quarter of ε at `f64`, and lifted to
/// `Interval` certifies or reads in band (its frames lifted there to
/// their polar enclosures, η ≤ 5.3e-16, are a few ulps wide, levered by
/// `A/k`). At ε = 1e-9 both are asserted. The pose itself exists
/// only near that ε: at 1e-6 the arm's own band refuses it, and at 1e-12
/// the carrier's rounding (`u·A ≈ 7e-12`) is past the chart's incidence
/// band; the row says so, and is required to reach its verdicts at the
/// default ε. (Minted AT `Interval` it certifies too:
/// [`a_near_parabola_section_minted_at_interval_certifies`].)
#[test]
fn a_skew_section_near_the_parabola_certifies() {
    let at_default = eps() == geom_core::tolerance::DEFAULT_EPS;
    let reached = skew_section(0.5_f64.atan(), 0.1, 0.999_999).and_then(|(c, s, k)| {
        let image = chart_pcurve(&c, &s, band()).map_err(|e| {
            format!(
                "the chart answers {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        })?;
        Ok((c, s, k, image))
    });
    let (carrier, surface, k, image) = match reached {
        Ok(found) => found,
        Err(why) => {
            assert!(!at_default, "the pose is unreached at the default ε: {why}");
            println!("SKIPPED at ε {:e}: no image to certify ({why})", eps());
            return;
        }
    };
    assert!((2e-3..3e-3).contains(&k), "k {k:e}");
    let (t0, t1) = (-1.0, 1.0);
    let minted = whole_turn_miss(&image, &carrier, &surface);
    let summed = read_off_the_sum(&image, &carrier, &surface);
    let summed_miss = whole_turn_miss(&summed, &carrier, &surface);
    assert!(
        summed_miss > 1000.0 * minted,
        "read off the sum {summed_miss:e}, minted {minted:e}"
    );

    let lift = <Interval as Real>::from_f64;
    let (lc, ls) = (
        carrier.fixture_at(geom_core::lift::Stated(lift)),
        surface.fixture_at(geom_core::lift::Stated(&lift)),
    );
    let certify_lifted = |image: &Pcurve<f64>| {
        let lifted: Pcurve<Interval> = image.fixture_at(geom_core::lift::Embed);
        PcurveCache::certify(lifted, lift(t0), lift(t1), &lc, &ls, band())
    };
    let refuses = summed_miss > band().escalate();
    if refuses {
        assert!(
            PcurveCache::certify(summed.clone(), t0, t1, &carrier, &surface, band()).is_err(),
            "the image read off the sum ({summed_miss:e}) certifies"
        );
        assert!(
            certify_lifted(&summed).is_err(),
            "the image read off the sum ({summed_miss:e}) certifies at Interval"
        );
    }
    let certifies = minted < 0.25 * eps();
    if certifies {
        let cache = PcurveCache::certify(image.clone(), t0, t1, &carrier, &surface, band())
            .unwrap_or_else(|e| {
                panic!(
                    "f64: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            });
        let envelope = cache.certificate().envelope;
        assert!(envelope < 0.5 * eps(), "f64 envelope {envelope:e}");
        // Lifted to `Interval` the frames are their polar enclosures
        // (η ≤ 5.3e-16), about an ulp wide at each entry, that the
        // envelope levers by about `A/k`: certified or in band at this
        // pose, never a definite miss. Certified, the envelope is under
        // the zero band, as certification states; the `0.5·ε` the f64
        // read meets is not the enclosure's (it certifies at 9.5e-10 at
        // ε 1e-9, where the wider interval-only polar read it in band).
        match certify_lifted(&image) {
            Ok(cache) => {
                let envelope = cache.certificate().envelope.hi();
                assert!(envelope < eps(), "Interval envelope {envelope:e}");
            }
            Err(e @ geom_brep::PcurveCertifyError::Escalated { .. }) => {
                println!(
                    "IN BAND at Interval: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                );
            }
            Err(e) => panic!(
                "Interval: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
    println!(
        "eps {:e}: the sum's refusal {}, the mint's certificate {}",
        eps(),
        if refuses {
            "asserted"
        } else {
            "not reached (its miss is inside the band)"
        },
        if certifies {
            "asserted"
        } else {
            "not reached (its miss is past ε/4)"
        },
    );
    assert!(
        refuses || certifies,
        "neither verdict is reached at ε {:e}",
        eps()
    );
}

/// The exact section of the cone `ρ = tan α·z` (apex at the origin,
/// axis `z`) by the plane through `(0, 0, h)` tilted `φ` about `y`, its
/// vertices `z = h/(1 ∓ tan α·tan φ)` on `y = 0`, with its centre moved
/// `off` along `y` (off the plane of the axis and the major axis), all
/// moved by [`skew`]. Built by hand because at `|e| ~ 1e-11` the arm
/// decides a circle.
fn skew_near_circle(alpha: f64, h: f64, phi: f64, off: f64) -> (Curve3<f64>, Surface<f64>) {
    let m = skew();
    let (ta, tp) = (alpha.tan(), phi.tan());
    let (z1, z2) = (h / (1.0 - ta * tp), h / (1.0 + ta * tp));
    let (p1, p2) = (
        Point3::new(ta * z1, 0.0, z1),
        Point3::new(-ta * z2, 0.0, z2),
    );
    let center = p2 + (p1 - p2) * 0.5;
    let (cx, cz) = (center.x, center.z);
    let u_ref = (p1 - p2).normalize();
    let carrier = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(
            m.transform_point(center + Vec3::unit_y() * off),
            m.transform_vec(u_ref.cross(Vec3::unit_y())),
            m.transform_vec(u_ref),
        ),
        geom_core::Size::fixture(0.5 * (p1 - p2).norm()),
        geom_core::Size::fixture((ta * ta * cz * cz - cx * cx).sqrt()),
    ));
    let surface = Surface::Cone {
        frame: geom::Frame::new(
            m.transform_point(Point3::new(0.0, 0.0, 0.0)),
            m.transform_vec(Vec3::unit_z()),
            m.transform_vec(Vec3::unit_x()),
        ),
        slope: geom::ConeSlope::fixture_half_angle(alpha),
    };
    (carrier, surface)
}

/// **Near a circle the sum does not cancel, and reading `ra` alone is
/// still no worse.** A centre `δ` off the plane of the axis and the
/// major axis (inside the band, as check 1 admits it) puts `r0` off
/// `ra`'s line by `δ`. Read off the sum, `u0` turns the whole image to
/// meet the carrier at `t = 0` and misses its far side by about `2δ`;
/// read off `ra`, it misses by about `δ` everywhere.
#[test]
fn a_near_circular_section_off_its_plane_misses_by_its_offset_not_twice() {
    let alpha = 0.5_f64.atan();
    let off = 0.1 * eps();
    let (carrier, surface) = skew_near_circle(alpha, 2.0, 2e-11 / alpha.tan(), off);
    let image = chart_pcurve(&carrier, &surface, band()).unwrap();
    let Pcurve::FocalSection(FocalImage { beta, .. }) = image else {
        unreachable!()
    };
    assert!(beta.abs() < 1e-10, "a near-circle: beta {beta:e}");
    let minted = whole_turn_miss(&image, &carrier, &surface);
    let summed = whole_turn_miss(
        &read_off_the_sum(&image, &carrier, &surface),
        &carrier,
        &surface,
    );
    assert!(
        minted < 1.5 * off && summed > 1.5 * off,
        "minted {minted:e}, read off the sum {summed:e}, centre off by {off:e}"
    );
}

/// **Minted AT `Interval`, the vertex azimuth is tight.** Read off the
/// cancelling sum, `u0`'s enclosure widened like `u/k²` (1.6e-13 at
/// `f = 0.99`, 1.3e-11 at 0.9999, 1.3e-9 at 0.999999 on this pose), and
/// at `f = 0.9999` the Interval mint escalated; read off `ra` it is
/// about 4e-15 throughout and that mint certifies. Each `f` the arm
/// reaches at this ε is asserted, and the default ε must reach
/// `f = 0.9999`. (`β`'s enclosure:
/// [`beta_encloses_to_rounding_however_near_the_parabola`].)
#[test]
fn a_skew_section_minted_at_interval_reads_a_tight_vertex_azimuth() {
    let lift = <Interval as Real>::from_f64;
    let at_default = eps() == geom_core::tolerance::DEFAULT_EPS;
    let mut certified = false;
    for f in [0.99, 0.9999, 0.999_999] {
        let reached = skew_section(0.5_f64.atan(), 0.1, f).and_then(|(c, s, _)| {
            let (lc, ls) = (
                c.fixture_at(geom_core::lift::Stated(lift)),
                s.fixture_at(geom_core::lift::Stated(&lift)),
            );
            let image = chart_pcurve(&lc, &ls, band()).map_err(|e| {
                format!(
                    "the chart answers {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            })?;
            Ok((lc, ls, image))
        });
        let (lc, ls, image) = match reached {
            Ok(found) => found,
            Err(why) => {
                println!("SKIPPED f {f} at ε {:e}: {why}", eps());
                continue;
            }
        };
        let Pcurve::FocalSection(focal) = &image else {
            unreachable!()
        };
        let width = focal.u0.hi() - focal.u0.lo();
        assert!(width < 100.0 * f64::EPSILON, "f {f}: u0 width {width:e}");
        if f == 0.9999 {
            // Off the default ε the box may now mint a section its read
            // used to refuse, and its envelope may land in band there:
            // the certificate's honest answer, not this row's subject.
            let cache = match PcurveCache::certify(
                image.clone(),
                lift(-1.0),
                lift(1.0),
                &lc,
                &ls,
                band(),
            ) {
                Ok(cache) => cache,
                Err(e @ geom_brep::PcurveCertifyError::Escalated { .. }) if !at_default => {
                    println!(
                        "IN BAND f {f} at ε {:e}: {e_at}",
                        eps(),
                        e_at = e.render(geom_brep::recourse::Reading::Build)
                    );
                    continue;
                }
                Err(e) => panic!(
                    "f {f}: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                ),
            };
            let envelope = cache.certificate().envelope.hi();
            assert!(envelope < 0.5 * eps(), "f {f}: envelope {envelope:e}");
            certified = true;
        }
    }
    assert!(
        certified || !at_default,
        "f 0.9999 is unreached at the default ε"
    );
}

/// A skew pose minted at `Interval` on its lifted carrier and chart.
struct IntervalMint {
    scale: f64,
    f: f64,
    k: f64,
    carrier: Curve3<f64>,
    surface: Surface<f64>,
    image: FocalImage<Interval>,
}

/// The skew poses of [`skew_section`] the arm reaches at this ε, minted
/// at `Interval` on the lifted carrier and chart, with what did not
/// reach printed. The default ε must reach all of them.
fn interval_mints(poses: &[(f64, f64)]) -> Vec<IntervalMint> {
    let lift = <Interval as Real>::from_f64;
    let at_default = eps() == geom_core::tolerance::DEFAULT_EPS;
    let mut reached = Vec::new();
    for &(scale, f) in poses {
        let minted = skew_section(0.5_f64.atan(), scale, f).and_then(|(carrier, surface, k)| {
            let lifted = (
                carrier.fixture_at(geom_core::lift::Stated(lift)),
                surface.fixture_at(geom_core::lift::Stated(&lift)),
            );
            match chart_pcurve(&lifted.0, &lifted.1, band()) {
                Ok(Pcurve::FocalSection(image)) => Ok(IntervalMint {
                    scale,
                    f,
                    k,
                    carrier,
                    surface,
                    image,
                }),
                Ok(other) => Err(format!("the chart answers {other:?}")),
                Err(e) => Err(format!(
                    "the chart answers {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )),
            }
        });
        match minted {
            Ok(mint) => reached.push(mint),
            Err(why) => {
                assert!(
                    !at_default,
                    "scale {scale}, f {f} is unreached at the default ε: {why}"
                );
                println!("SKIPPED scale {scale}, f {f} at ε {:e}: {why}", eps());
            }
        }
    }
    reached
}

/// **`β` is read off the projection's axis ratio.** `β = e/(1 + √(1 − e²))`
/// with the root taken of `1 − e²` gains `1/k` on `e`'s rounding near a
/// parabola (`k² = 1 − e²`): minted at `Interval` its enclosure was
/// 5.3e-14 at `k = 0.23`, 6.1e-13 at 2.4e-2 and 5.7e-12 at 2.4e-3 on
/// this pose. Read as `|rb|/|ra|` it is rounding-wide at every `k`:
/// 176–229u at every pose (measured), the width of the frames the cone
/// and the section are lifted to at `Interval` (polar enclosure, η ≤
/// 5.3e-16, 4.8u), and no `1/k`.
#[test]
fn beta_encloses_to_rounding_however_near_the_parabola() {
    let poses = [
        (0.1, 0.99),
        (0.1, 0.9999),
        (1.0, 0.9999),
        (1.0, 0.99999),
        (0.1, 0.99999),
        (0.1, 0.999_999),
    ];
    for IntervalMint {
        scale, f, k, image, ..
    } in interval_mints(&poses)
    {
        let width = image.beta.hi() - image.beta.lo();
        assert!(
            width < 256.0 * f64::EPSILON,
            "scale {scale}, f {f}, k {k:e}: beta width {width:e}"
        );
    }
}

/// **Minted at `Interval`, a near-parabola section certifies, at a cost
/// of its own rounding.** With `β`'s enclosure widening like `u/k`, the
/// envelope (which levers `β` by about `1/k` near `|β| → 1`) escalated
/// at the last four poses (`[0, 2.7e-9]`, `[0, 6.8e-8]`, `[0, 6.5e-9]`,
/// `[0, 2.0e-7]`) and at the first certified at 58× the f64 mint's
/// lifted envelope (2.1e-10 against 3.6e-12). With `β` rounding-wide the
/// Interval envelope is 3.3–3.9× the lifted one at every pose it
/// certifies, so the ceiling is 8×. The frames are lifted to `Interval`
/// as polar enclosures of their rotations (η ≤ 5.3e-16, 4.8u), a few
/// ulps wide. Read about the vertex, the envelope no longer levers that
/// width by `1/k`, so no pose lands in band at the default ε (the two
/// nearest the parabola, `k` 7.4e-3 at scale 1 and 2.4e-3 at scale 0.1,
/// did, at `[0, 4.2e-9]`): pinned as no pose in band.
#[test]
fn a_near_parabola_section_minted_at_interval_certifies() {
    let lift = <Interval as Real>::from_f64;
    let poses = [
        (0.1, 0.9999),
        (1.0, 0.9999),
        (1.0, 0.99999),
        (0.1, 0.99999),
        (0.1, 0.999_999),
    ];
    let certify = |image: Pcurve<Interval>, c: &Curve3<f64>, s: &Surface<f64>| {
        let (lc, ls) = (
            c.fixture_at(geom_core::lift::Stated(lift)),
            s.fixture_at(geom_core::lift::Stated(&lift)),
        );
        PcurveCache::certify(image, lift(-1.0), lift(1.0), &lc, &ls, band())
            .map(|cache| cache.certificate().envelope.hi())
    };
    let mut in_band = Vec::new();
    for IntervalMint {
        scale,
        f,
        k,
        carrier,
        surface,
        image,
    } in interval_mints(&poses)
    {
        let at = format!("scale {scale}, f {f}, k {k:e}");
        // Off the default ε the box may now mint a section its read used
        // to refuse, and its envelope may land in band there: the
        // certificate's honest answer, not this row's subject.
        let minted = match certify(Pcurve::FocalSection(image), &carrier, &surface) {
            Ok(minted) => minted,
            Err(e @ geom_brep::PcurveCertifyError::Escalated { .. }) => {
                println!(
                    "IN BAND {at} at ε {:e}: {e_at}",
                    eps(),
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                );
                in_band.push((scale, f));
                continue;
            }
            Err(e) => panic!(
                "{at}: minted at Interval: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        };
        let Ok(Pcurve::FocalSection(at_f64)) = chart_pcurve(&carrier, &surface, band()) else {
            panic!("{at}: the f64 mint");
        };
        let lifted: Pcurve<Interval> =
            Pcurve::FocalSection(at_f64).fixture_at(geom_core::lift::Embed);
        let lifted = certify(lifted, &carrier, &surface).unwrap_or_else(|e| {
            panic!(
                "{at}: the f64 mint, lifted: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        assert!(
            minted < 8.0 * lifted,
            "{at}: envelope {minted:e} minted at Interval, {lifted:e} lifted"
        );
    }
    if eps() == geom_core::tolerance::DEFAULT_EPS {
        assert_eq!(in_band, [], "the poses in band at the default ε");
    }
}

/// **A section minted and turned at `Interval` certifies at ε 1e-12**:
/// its image has no miss, so its envelope is the enclosures' width. The
/// cone of a frustum of radii 0.7 and 0.31 over 0.9, cut at
/// `(0, 0.43, 0)` by a plane tilted 0.3 toward the azimuth 0.7, every
/// datum an enclosure, moved by [`skew`], its image read whole on the
/// band `(1e-12, 1e-11)` at every ε row.
///
/// The ceiling holds each reading that keeps a datum's width from
/// entering twice, and goes red where one is undone: the point's reach and
/// radius read about the vertex alone, the enclosure frame squared again,
/// a radial part taken in space and then read on the chart's axes, or the
/// eccentricity read off its focus alone.
#[test]
fn a_section_turned_at_interval_certifies_at_its_enclosures_width() {
    let f = <Interval as Real>::from_f64;
    let band = geom_core::Band::new(1e-12, 1e-11).unwrap();
    let alpha = (f(0.7) - f(0.31)) / f(0.9);
    let up = Vec3::<Interval>::unit_y();
    let cone = |motion: Option<&geom_core::RigidMotion<Interval>>| {
        let frame = geom::Frame::new(
            Point3::new(f(0.0), f(0.7) / alpha, f(0.0)),
            up,
            Vec3::unit_x(),
        );
        Surface::Cone {
            frame: motion.map_or(frame, |m| frame.moved(m)),
            slope: geom::ConeSlope::fixture_half_angle(alpha.atan()),
        }
    };
    let (tilt, toward) = (f(0.3), f(0.7));
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(f(0.0), f(0.43), f(0.0)),
            Vec3::new(
                tilt.sin() * toward.cos(),
                tilt.cos(),
                tilt.sin() * toward.sin(),
            ),
            Vec3::new(-toward.sin(), f(0.0), toward.cos()),
        ),
    };
    let still = cone(None);
    let Ok(PlaneConeSection::TiltedEllipse(Curve3::Ellipse(section))) =
        plane_cone_section(&plane, &still, &at_apex(&still, f(2.0)), band)
    else {
        panic!("the wall cut is an ellipse")
    };
    let motion = geom_core::test_support::rigid(&skew(), geom_core::Tol::witness()).fixture_at(f);
    let turned = cone(Some(&motion));
    let carrier = Curve3::Ellipse(section.mapped(|at| at.moved(&motion)));
    let (t0, t1) = (f(0.0), Interval::tau());
    let envelope = chart_pcurve_over(&carrier, t0, t1, &turned, band)
        .and_then(|image| PcurveCache::certify(image, t0, t1, &carrier, &turned, band))
        .map(|cache| cache.certificate().envelope.hi());
    assert!(
        envelope.as_ref().is_ok_and(|&e| e < 0.54 * band.zero()),
        "the turned section's envelope: {envelope:?}"
    );
}

/// **Near a parabola the eccentricity is read off its focus**: a cone of
/// half-angle 0.2 cut 0.995 of the way to its own slope, lifted to
/// `Interval` and read over a short span on the band `(1e-12, 1e-11)` at
/// every ε row. The rise's weight must be gone there, its width with it:
/// the ceiling goes red where the mean enters the weight twice or the
/// weight falls only as `1 − e²`, and with both the envelope is over the
/// band.
#[test]
fn an_eccentric_section_certifies_at_its_focus_readings_width() {
    let f = <Interval as Real>::from_f64;
    let band = geom_core::Band::new(1e-12, 1e-11).unwrap();
    let (carrier, surface, _) = skew_section(0.2, 1.3, 0.995).expect("the cut is an ellipse");
    let (carrier, surface) = (
        carrier.fixture_at(geom_core::lift::Stated(f)),
        surface.fixture_at(geom_core::lift::Stated(&f)),
    );
    let (t0, t1) = (f(0.4), f(1.1));
    let envelope = chart_pcurve_over(&carrier, t0, t1, &surface, band)
        .and_then(|image| PcurveCache::certify(image, t0, t1, &carrier, &surface, band))
        .map(|cache| cache.certificate().envelope.hi());
    assert!(
        envelope.as_ref().is_ok_and(|&e| e < 0.69 * band.zero()),
        "the eccentric section's envelope: {envelope:?}"
    );
}

/// **Off a section, the image misses by the carrier's own radial gap.**
/// The image puts each carrier point on the cone at the point's own
/// height and azimuth, so it misses by the radial gap `off/cos α`
/// (`off` the distance along the cone's normal) plus its rounding, about
/// `u·A/k`. The carrier is a near-parabola section (`α = atan ½`,
/// `k = 2.4e-2`, `A = 3.0e3`) with its centre moved `0.3·ε` along its
/// major axis: that parts `√(1 − e²)` from `|rb|/|ra|` at first order,
/// by `δ/(A·k)`, and `β` read off the root misses by 5.7e-9 there,
/// 24× the carrier's distance, against 2.68e-10 = `off/cos α`.
#[test]
fn an_off_section_carrier_is_imaged_to_its_own_distance_from_the_cone() {
    let alpha = 0.5_f64.atan();
    let refused = |why: String| {
        assert!(
            eps() != geom_core::tolerance::DEFAULT_EPS,
            "refused at the default ε: {why}"
        );
        println!("SKIPPED at ε {:e}: {why}", eps());
    };
    let (exact, surface, k) = match skew_section(alpha, 1.0, 0.9999) {
        Ok(pose) => pose,
        Err(why) => return refused(why),
    };
    let Curve3::Ellipse(conic_k) = exact else {
        unreachable!()
    };
    let (center, axis, u_ref) = (
        conic_k.frame().origin(),
        conic_k.frame().axis(),
        conic_k.frame().u_ref(),
    );
    let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
    let carrier = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(center + u_ref * (0.3 * eps()), axis, u_ref),
        geom_core::Size::fixture(semi_u),
        geom_core::Size::fixture(semi_v),
    ));
    let off = off_cone(&carrier, &surface);
    let image = match chart_pcurve(&carrier, &surface, band()) {
        Ok(image) => image,
        Err(e) => {
            return refused(format!(
                "a carrier {off:e} off the cone: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ));
        }
    };
    let miss = whole_turn_miss(&image, &carrier, &surface);
    let bound = off / alpha.cos() + 4.0 * f64::EPSILON * semi_u / k;
    assert!(
        miss < bound,
        "carrier {off:e} off the cone (k {k:e}, A {semi_u:e}): image misses by {miss:e}, \
         past {bound:e}"
    );
}

/// **This row's ceiling, for its three poses and nothing else**: how
/// many `u` of a flat cone's section `size` (the `size`
/// `flat_cone_tilted_ellipse.rs` holds the carrier itself to:
/// `max(larger semi-axis, |centre|, |apex|)`) the image's envelope may
/// read at the row's three poses. Nothing outside this row reads it,
/// and it says nothing of other poses.
///
/// The envelopes read 94, 72 and 63 `u`, almost all of it the carrier's
/// heights' own bounds (`geom::ConicPoly::jet_at`'s `error`) read through
/// a whole turn (`focal_cone_vertex_envelope`), and this is a tenth over
/// the largest, under the band's zero at the largest `size` (697 `u`).
/// It says the image has not got worse.
const FLAT_IMAGE_ULPS: f64 = 103.0;

/// **A flat cone's section images and certifies at its own resolution**
/// (`work/pcert/focal-section-image-on-a-flat-cone-misses-by-a-cos-squared-factor`).
/// The item's own frustum pose, [`skew_section`], at
/// half-angle 1.55 (`1/cos²α ≈ 2300`), height 0.1, the plane leaning
/// `f·(π/2 − α)` off square to the axis for `f` of 0.5, 0.8 and 0.9.
/// Each section's `FocalSection` image certifies over a whole turn on a
/// band of its own, `(1e-12, 1e-11)`, so the row reads the same at every
/// ε row, with an envelope within [`FLAT_IMAGE_ULPS`] `u` of its `size`.
///
/// The ceiling binds at every pose: the band's zero is 697 `u` of the
/// largest `size` here and more of the others, so the ceiling, not the
/// band, decides. The section is held on its arc at its near vertex,
/// and its image is read from the point it stores (the slant its height
/// polynomial, the vertex its stored phase).
///
/// What the row holds is that the envelope does not grow past the
/// measured ceiling ([`FLAT_IMAGE_ULPS`]).
#[test]
fn a_flat_cones_section_images_and_certifies_at_its_own_resolution() {
    let band = geom_core::Band::new(1e-12, 1e-11).unwrap();
    let mut wrong = Vec::new();
    for f in [0.5, 0.8, 0.9] {
        let (carrier, surface, _) = skew_section(1.55, 0.1, f).unwrap();
        let Curve3::Ellipse(e) = carrier else {
            unreachable!("skew_section answers an ellipse")
        };
        let center = e.frame().origin();
        let Surface::Cone { frame, .. } = surface else {
            unreachable!("skew_section answers a cone")
        };
        let apex = frame.origin();
        let size = e
            .semi_axes_by_size()
            .0
            .max(center.distance(Point3::origin()))
            .max(apex.distance(Point3::origin()));
        let ceiling = FLAT_IMAGE_ULPS * 0.5 * f64::EPSILON * size;
        assert!(
            ceiling < band.zero(),
            "f {f}: the ceiling {ceiling:e} must bind below the band's zero"
        );
        let got = chart_pcurve(&carrier, &surface, band).and_then(|image| {
            PcurveCache::certify(image, 0.0, core::f64::consts::TAU, &carrier, &surface, band)
        });
        match got {
            Ok(cache) if cache.certificate().envelope <= ceiling => {}
            Ok(cache) => wrong.push(format!(
                "f {f}: envelope {:e} past {FLAT_IMAGE_ULPS} u of size {size:e}",
                cache.certificate().envelope
            )),
            Err(e) => wrong.push(format!("f {f}, size {size:e}: {e:?}")),
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
