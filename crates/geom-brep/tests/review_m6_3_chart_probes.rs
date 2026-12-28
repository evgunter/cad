//! M6-3 adversarial review probes (Leg E, walk row 4): the new
//! cone/sphere/torus chart closed forms attacked at their stated
//! boundaries — the pole-crossing meridian branch, the mirror-nappe
//! cone rim, the apex limit, the torus inner equator, and the sphere
//! envelope's domination of a corrupted pcurve's true sup.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use crate::shared::patch::{met, patch_net, to_target};
use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use core::num::NonZeroUsize;
use geom_core::interval::certification::Certification;
use geom_core::test_support::RawEnds as _;

use crate::shared::tol::{band, eps};
use geom::Curve3;
use geom::Surface;
use geom_brep::{PcurveCache, chart_pcurve, chart_pcurve_over};
use geom_core::{Point3, Vec3};

/// **Deliberately not `shared::surf::sphere`.** This sphere is placed
/// OFF the origin, at `(0.3, -0.2, 1.1)`: these rows are about a chart
/// window on a surface the frame does not privilege, and a centred one
/// would make the claim vacuous.
fn sphere(r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(Point3::new(0.3, -0.2, 1.1), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// Evaluate the sphere chart by hand (the probe's own oracle).
fn sphere_eval(s: &Surface<f64>, u: f64, v: f64) -> Point3<f64> {
    let Surface::Sphere {
        frame: carrier_frame,
        radius,
    } = *s
    else {
        panic!("sphere only")
    };
    let (center, axis, u_ref) = (
        carrier_frame.origin(),
        carrier_frame.axis(),
        carrier_frame.u_ref(),
    );
    let cv = axis.cross(u_ref);
    let rad = u_ref * u.cos() + cv * u.sin();
    center + rad * (radius.get() * v.cos()) + axis * (radius.get() * v.sin())
}

/// The completion report says pole-crossing sphere meridian arcs are
/// EXACT harmonics ("the chart formula extends smoothly past the
/// pole"); the in-code comment at the sphere arm says the residual
/// schedule REFUSES an arc whose interior crosses a pole. Both cannot
/// be true. Executed verdict: the arc CERTIFIES with an ~ulp envelope
/// — the completion report is right and the comment is stale.
#[test]
fn probe_pole_crossing_meridian_arc_certifies() {
    let r = 0.7;
    let s = sphere(r);
    let Surface::Sphere {
        frame: carrier_frame,
        ..
    } = s
    else {
        unreachable!()
    };
    let center = carrier_frame.origin();
    // Great circle in the xz-plane of the chart frame: v(t) = t,
    // azimuth 0. The window [pi/4, 3pi/4] crosses the north pole
    // (v = pi/2) in its INTERIOR.
    let carrier = Curve3::circle(
        center,
        Vec3::unit_y() * -1.0,
        geom_core::Size::fixture(r),
        Vec3::unit_x(),
    );
    let p = chart_pcurve_over(&carrier, FRAC_PI_4, 3.0 * FRAC_PI_4, &s, band()).unwrap();
    let Some((p0, _, _, pl)) = p.harmonic_form() else {
        panic!("harmonic expected")
    };
    assert!(p0.y.abs() < 1e-12, "delta should be 0, got {}", p0.y);
    assert_eq!(pl.y, 1.0, "sigma should be +1");
    let cache = PcurveCache::certify(p, FRAC_PI_4, 3.0 * FRAC_PI_4, &carrier, &s, band())
        .expect("a pole-crossing meridian arc is an exact harmonic and must certify");
    assert!(
        cache.certificate().envelope < 1e-12,
        "envelope {} not ~0",
        cache.certificate().envelope
    );
}

/// Mirror-nappe cone rim (h < 0): the chart azimuth must be the
/// spatial azimuth + pi, and the closed form must certify exactly.
#[test]
fn probe_mirror_nappe_cone_rim_certifies_at_azimuth_plus_pi() {
    let half_angle: f64 = 0.5;
    let apex = Point3::new(1.0, 2.0, 3.0);
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(apex, Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(half_angle),
    ));
    let h: f64 = -0.4;
    let rho = h.abs() * half_angle.tan();
    let carrier = Curve3::circle(
        apex + Vec3::unit_z() * h,
        Vec3::unit_z(),
        geom_core::Size::fixture(rho),
        Vec3::unit_x(),
    );
    let p = chart_pcurve_over(&carrier, 0.0, 2.0, &cone, band()).unwrap();
    let Some((p0, _, _, pl)) = p.harmonic_form() else {
        panic!("harmonic expected")
    };
    // Spatial azimuth of the t=0 point is 0; the mirror nappe's chart
    // azimuth is pi.
    assert!(
        (p0.x - PI).abs() < 1e-12 || (p0.x + PI).abs() < 1e-12,
        "nappe azimuth should be +-pi, got {}",
        p0.x
    );
    assert!(p0.y < 0.0, "mirror-nappe slant v0 must be negative");
    assert_eq!(pl.x, 1.0, "spatial CCW keeps beta = +1 on either nappe");
    let cache = PcurveCache::certify(p, 0.0, 2.0, &carrier, &cone, band())
        .expect("mirror-nappe rim is in the closed-form class");
    assert!(cache.certificate().envelope < 1e-12);
}

/// The apex limit: an apex-level "rim" (h = 0) refuses as a carrier
/// off the chart — the apex plane meets the cone only at the apex —
/// rather than deriving a degenerate image.
#[test]
fn probe_apex_level_rim_refuses() {
    let apex = Point3::new(0.0, 0.0, 0.0);
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(apex, Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(0.5),
    ));
    let carrier = Curve3::circle(
        apex,
        Vec3::unit_z(),
        geom_core::Size::fixture(1e-3),
        Vec3::unit_x(),
    );
    let got = chart_pcurve(&carrier, &cone, band());
    let refusal = got.as_ref().err();
    assert!(
        refusal.and_then(geom_brep::IncidenceRead::of).is_some()
            && refusal.and_then(|e| e.chart_carrier_kinds()) == Some((cone.kind(), carrier.kind())),
        "expected the cone's incidence refusal of the circle, got {got:?}"
    );
}

/// Torus inner equator: the parallel at v = pi (radius R - r) derives
/// v0 = pi exactly (atan2 of the negative residual radius) and
/// certifies.
#[test]
fn probe_torus_inner_equator_certifies_at_v_pi() {
    let (major, minor) = (1.0, 0.3);
    let center = Point3::new(-1.0, 0.5, 2.0);
    let torus = Surface::Torus {
        frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
    };
    let carrier = Curve3::circle(
        center,
        Vec3::unit_z(),
        geom_core::Size::fixture(major - minor),
        Vec3::unit_x(),
    );
    let p = chart_pcurve(&carrier, &torus, band()).unwrap();
    let Some((p0, _, _, _)) = p.harmonic_form() else {
        panic!("harmonic expected")
    };
    assert!(
        (p0.y.abs() - PI).abs() < 1e-12,
        "inner equator v0 should be +-pi, got {}",
        p0.y
    );
    let cache = PcurveCache::certify(p, 0.0, 3.0, &carrier, &torus, band())
        .expect("inner equator parallel certifies");
    assert!(cache.certificate().envelope < 1e-12);
}

/// Envelope domination on the NEW sphere arm: a corrupted meridian
/// pcurve (polar-channel harmonic + linear drift) must either refuse
/// certification, and its stated envelope formula must dominate a
/// densely sampled true sup — the cylinder-lane law transposed.
#[test]
fn probe_sphere_envelope_dominates_a_corrupted_meridian() {
    let r = 0.7;
    let s = sphere(r);
    let Surface::Sphere { frame, .. } = s else {
        unreachable!()
    };
    let center = frame.origin();
    let carrier = Curve3::circle(
        center,
        Vec3::unit_y() * -1.0,
        geom_core::Size::fixture(r),
        Vec3::unit_x(),
    );
    let image = chart_pcurve(&carrier, &s, band()).unwrap();
    let d = 1e-4;
    let (t0, t1) = (0.0, FRAC_PI_2);
    // The polar channel is an angle (`geom_brep::Channel::Angle`): its
    // slope is its windings and it has no `cos`/`sin` part, so the drift
    // a stored row can carry there is its phase alone.
    for c0 in [d, -d] {
        let bad = image
            .translate(0.0, c0)
            .expect("a closed form takes the map");
        // True sup of |S(P(t)) - C(t)| by dense sampling.
        let mut sup: f64 = 0.0;
        for i in 0..=2000 {
            let t = t0 + (t1 - t0) * (i as f64) / 2000.0;
            let at = bad.eval(t);
            let e = sphere_eval(&s, at.x, at.y) - carrier.eval(t);
            sup = sup.max(e.norm());
        }
        // The certificate's envelope statement for the snapped image:
        // the phase drift at the polar arm r (all corruption is in the
        // v channel here).
        let env = c0.abs() * r;
        assert!(
            sup <= env * (1.0 + 1e-9),
            "true sup {sup:e} beats the envelope bound {env:e} for a phase drift {c0}"
        );
        assert!(
            PcurveCache::certify(bad, t0, t1, &carrier, &s, band()).is_err(),
            "an off-by-1e-4 sphere pcurve certified"
        );
    }
}

/// Deviation 1's area door attacked where O(h) width matters: a
/// violently warped degree-3 patch. The fixed-resolution (16x16)
/// first-order hull-rule enclosure must CONTAIN a fine independent
/// oracle of the true area — the honesty is containment, not
/// tightness — and the width must be visibly nonzero (the O(h) cost
/// is real, reported, and carried into `area_pad`, not hidden).
#[test]
fn probe_dev1_area_enclosure_contains_a_violent_patch_oracle() {
    use geom_brep::props::quad::nurbs_patch_face;
    use geom_core::Interval;
    use geom_core::spline::KnotVector;
    let band = band();
    let eps = eps();
    let kv = KnotVector::unit_segment(const { NonZeroUsize::new(3).unwrap() });
    let p = |x: f64, y: f64, z: f64| [Interval::point(x), Interval::point(y), Interval::point(z)];
    // 4x4 cubic Bezier net, z warped hard (amplitude 3 on a unit
    // footprint - slopes of order 10).
    let z = [
        [0.0, 3.0, -3.0, 0.0],
        [-3.0, 0.0, 3.0, -3.0],
        [3.0, -3.0, 0.0, 3.0],
        [0.0, 3.0, -3.0, 0.0],
    ];
    let mut control = Vec::new();
    for (iu, zr) in z.iter().enumerate() {
        for (iv, zz) in zr.iter().enumerate() {
            control.push(p(iu as f64 / 3.0, iv as f64 / 3.0, *zz));
        }
    }
    let out = met(nurbs_patch_face::<f64>(
        &patch_net(&kv, &kv, &control, &[1.0; 16]),
        (0.0, 1.0, 0.0, 1.0),
        4.0,
        0.0,
        band,
        &mut to_target(eps),
    ));
    // The flux side may refuse at the budget on such a patch; the
    // AREA question is only posed when the call answers.
    let Ok(out) = out else {
        println!("violent patch refused typed at the flux budget: {out:?} (area not reachable)");
        return;
    };
    // Independent oracle: tensor Bernstein evaluation + central
    // differences on a 60x60 midpoint grid (the enclosure is 2.6 wide, so
    // the rule's O(h^2) error is far inside the question).
    let bern = |i: usize, t: f64| -> f64 {
        let c = [1.0, 3.0, 3.0, 1.0][i];
        c * t.powi(i as i32) * (1.0 - t).powi(3 - i as i32)
    };
    let eval = |u: f64, v: f64| -> [f64; 3] {
        let mut s = [0.0; 3];
        for iu in 0..4 {
            for iv in 0..4 {
                let w = bern(iu, u) * bern(iv, v);
                let c = &control[iu * 4 + iv];
                s[0] += w * c[0].lo();
                s[1] += w * c[1].lo();
                s[2] += w * c[2].lo();
            }
        }
        s
    };
    let n = 60usize;
    let h = 1.0 / n as f64;
    let mut oracle = 0.0f64;
    for i in 0..n {
        for j in 0..n {
            let (u, v) = ((i as f64 + 0.5) * h, (j as f64 + 0.5) * h);
            let du: [f64; 3] =
                core::array::from_fn(|k| (eval(u + 1e-6, v)[k] - eval(u - 1e-6, v)[k]) / 2e-6);
            let dv: [f64; 3] =
                core::array::from_fn(|k| (eval(u, v + 1e-6)[k] - eval(u, v - 1e-6)[k]) / 2e-6);
            let cr = [
                du[1] * dv[2] - du[2] * dv[1],
                du[2] * dv[0] - du[0] * dv[2],
                du[0] * dv[1] - du[1] * dv[0],
            ];
            oracle += (cr[0].powi(2) + cr[1].powi(2) + cr[2].powi(2)).sqrt() * h * h;
        }
    }
    println!(
        "violent patch: oracle area {oracle}, enclosure [{}, {}] width {}",
        out.area.lo(),
        out.area.hi(),
        out.area.width()
    );
    assert!(
        out.area.lo() - 1e-3 <= oracle && oracle <= out.area.hi() + 1e-3,
        "oracle {oracle} escapes the area enclosure [{}, {}]",
        out.area.lo(),
        out.area.hi()
    );
    // A deliberate LOWER bound, and the only row in the tree that
    // reads the area enclosure's width directly. It says the O(h) cost
    // is REPORTED rather than hidden, so it goes red if the width ever
    // silently collapses.
    //
    // Re-derived on the post-CERT-5 tree: the width is 2.6340 on an
    // enclosure of [1.8587, 4.4927] against a 2.97 oracle, clearing
    // this floor by 2634x. It was scheduled to be invalidated by an
    // area-refining funnel — S-CERT Q1 ruled that funnel out (a
    // wide-but-sound bracket is sound; an ε-scale area target is a
    // 10³–10⁴x piece-count multiplier), so nothing is now queued to
    // drive this width down and the row is a standing invariant rather
    // than a dependency waiting on a fix.
    //
    // A row that must stay WIDE and a tripwire for widths that mean a
    // bug are not in tension: this face is among the widest brackets in
    // the corpus the A2 gauge is calibrated on, and the gauge is silent
    // on it by well over an order of magnitude. That separation is what
    // the ceiling's generosity buys. The gauge's figures live at
    // `props/quad/area.rs`'s `area_gauge_ok` and are deliberately not
    // restated here.
    assert!(
        out.area.width() > 1e-3,
        "a violent patch at fixed resolution must pay a visible O(h) width, got {}",
        out.area.width()
    );
}
