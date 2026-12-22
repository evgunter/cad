//! **A net on a cone that ends at its apex** (`projected`'s module docs,
//! "An end on the apex"): a spline carrier on a cone that leaves the
//! apex, arrives at it, or both, with those ends stated, images on the
//! cone's chart and certifies, on either nappe, on a cone at rest and on
//! one turned off every axis with its apex moved, at `f64` and at
//! `Interval`, and at every ε of the run. The carriers lie on the cone
//! exactly in ℝ: on the nappe `σ` of half-angle `α`, in the chart frame,
//!
//! ```text
//! both:     c·t(1 − t)·((1 − t²)·sin α, 2t·sin α, σ(1 + t²)·cos α),
//! leaving:  c·t·((1 − t²)·sin α, 2t·sin α, σ(1 + t²)·cos α),
//! ```
//!
//! with the radial part turned by `φ₀`: the radial part's length is
//! `c·t(1 − t)(1 + t²)·sin α` (`c·t(1 + t²)·sin α`), the axial part's the
//! same with `cos α`, so each point is on the generator at azimuth
//! `φ₀ + 2·atan t`. The arriving carrier is the leaving one reversed.
//! Each is a polynomial Bézier, refined at knots graded toward its apex
//! ends as the march's fits are (spans of `10⁻⁶` there).
//!
//! Mutants, by hand (each named on the row it turns red): the azimuth
//! read off the carrier's own radial at an apex end, the apex part read
//! as any part, and the levers and the sector decided on their own
//! scale rather than over the part's reach.

use geom_core::{Bounds, Interval};

use super::harmonic_sup_rows::band;
use super::*;

/// A cone of half-angle `alpha`: at rest about `z` at the origin, or
/// turned off every axis with its apex moved.
fn cone(alpha: f64, oblique: bool) -> Surface<f64> {
    let frame = if oblique {
        geom::Frame::new(
            Point3::new(0.3, 1.8, 0.5),
            Vec3::new(1.0, 0.4, -0.7).normalize(),
            Vec3::new(0.4, -1.0, 0.0).normalize(),
        )
    } else {
        geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
    };
    Surface::Cone {
        frame,
        half_angle: geom::HalfAngle::fixture(alpha),
    }
}

/// Which ends of a carrier lie on the apex.
#[derive(Clone, Copy, Debug)]
enum Ends {
    Both,
    Leaving,
    Arriving,
}

impl Ends {
    fn stated(self) -> SingularEnds {
        SingularEnds {
            start: !matches!(self, Self::Arriving),
            end: !matches!(self, Self::Leaving),
        }
    }
}

/// The Bézier controls of the power-basis polynomial `a` (degree
/// `a.len() − 1`): `bᵢ = Σⱼ≤ᵢ C(i, j)/C(n, j)·aⱼ`.
fn bezier(a: &[f64]) -> Vec<f64> {
    let n = a.len() - 1;
    let choose = |n: usize, k: usize| (0..k).fold(1.0, |c, j| c * (n - j) as f64 / (j + 1) as f64);
    (0..=n)
        .map(|i| (0..=i).map(|j| choose(i, j) / choose(n, j) * a[j]).sum())
        .collect()
}

/// The carrier (module docs) on `surface`'s nappe `sigma`, radial part
/// turned by `phi`, scale `c`, as a net refined at knots graded toward
/// its apex ends: to `10⁻⁶` at scale `0.7`, to `10⁻³` on a carrier inside
/// the band's few thousand zeros of the apex ([`cases`]).
fn carrier(surface: &Surface<f64>, ends: Ends, sigma: f64, phi: f64, c: f64) -> Curve3<f64> {
    let Surface::Cone { half_angle, .. } = *surface else {
        unreachable!("the rows' chart is a cone")
    };
    let (sa, ca) = half_angle.sin_cos();
    let (o, e) = projected::chart_frame(surface).unwrap();
    // Power-basis coefficients of the three frame channels.
    let (x, y, z): (Vec<f64>, Vec<f64>, Vec<f64>) = match ends {
        Ends::Both => (
            vec![0.0, 1.0, -1.0, -1.0, 1.0],
            vec![0.0, 0.0, 2.0, -2.0, 0.0],
            vec![0.0, 1.0, -1.0, 1.0, -1.0],
        ),
        Ends::Leaving | Ends::Arriving => (
            vec![0.0, 1.0, 0.0, -1.0],
            vec![0.0, 0.0, 2.0, 0.0],
            vec![0.0, 1.0, 0.0, 1.0],
        ),
    };
    let (bx, by, bz) = (bezier(&x), bezier(&y), bezier(&z));
    let (cp, sp) = (phi.cos(), phi.sin());
    let mut points: Vec<Point3<f64>> = (0..bx.len())
        .map(|i| {
            let (rx, ry) = (c * sa * bx[i], c * sa * by[i]);
            o + e[0] * (cp * rx - sp * ry)
                + e[1] * (sp * rx + cp * ry)
                + e[2] * (sigma * c * ca * bz[i])
        })
        .collect();
    if matches!(ends, Ends::Arriving) {
        points.reverse();
    }
    // The apex control is the apex itself, bit for bit, as a march's is.
    match ends {
        Ends::Both => {
            let last = points.len() - 1;
            points[0] = o;
            points[last] = o;
        }
        Ends::Leaving => points[0] = o,
        Ends::Arriving => *points.last_mut().unwrap() = o,
    }
    let degree = points.len() - 1;
    let knots: Vec<f64> = [0.0]
        .repeat(degree + 1)
        .into_iter()
        .chain([1.0].repeat(degree + 1))
        .collect();
    let net = NurbsCurve3::new(
        KnotVector::clamped(knots, degree).unwrap(),
        points.clone(),
        vec![1.0; points.len()],
    )
    .unwrap();
    let graded = [
        1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.1, 0.25, 0.4, 0.5, 0.6, 0.75, 0.9,
    ];
    let first = if c < 0.1 { 1e-3 } else { 1e-6 };
    let graded: Vec<f64> = graded.into_iter().filter(|&k| k >= first).collect();
    let mut add = graded.clone();
    add.extend(graded.iter().rev().map(|k| 1.0 - k).filter(|k| *k > 0.9));
    add.sort_by(f64::total_cmp);
    add.dedup();
    Curve3::Nurbs(Arc::new(net.refine_knots(&add).unwrap()))
}

/// Every carrier the rows read: each end kind on each nappe, turned to
/// two azimuths, on a cone of three half-angles at rest and turned, at
/// two scales: `0.7`, and `2000` band zeros, small enough that the pieces
/// by the apex lie within the band of the axis at any ε (the march's
/// arcs at the default ε have spans that short). The small carrier's
/// tangent at the apex stands at its coordinates' rounding.
fn cases() -> Vec<(String, Curve3<f64>, Surface<f64>, Ends)> {
    let mut out = Vec::new();
    for oblique in [false, true] {
        for alpha in [0.5_f64.atan(), 0.3, 1.1] {
            let s = cone(alpha, oblique);
            for ends in [Ends::Both, Ends::Leaving, Ends::Arriving] {
                for sigma in [1.0, -1.0] {
                    for (phi, scale) in [(0.4, 0.7), (2.9, 0.7), (2.9, 2000.0 * band().zero())] {
                        out.push((
                            format!(
                                "{ends:?}, σ {sigma}, φ₀ {phi}, scale {scale:e}, α {alpha:.3}, {}",
                                if oblique { "turned" } else { "at rest" }
                            ),
                            carrier(&s, ends, sigma, phi, scale),
                            s.clone(),
                            ends,
                        ));
                    }
                }
            }
        }
    }
    out
}

/// The image of `carrier` over its domain with `ends` stated, and its
/// certificate's envelope, at the scalar `T`, read through `lane` (the
/// fitted door at `T`, `Some(FittedLane::certified())`).
fn certified<T: Decide>(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    ends: SingularEnds,
    at: impl Fn(f64) -> T + Copy,
    lane: Option<impl crate::FittedLaneOf<T>>,
) -> Result<(ProjectedImage<T>, PcurveCache<T>), PcurveCertifyError> {
    let (c, s) = (
        carrier.fixture_at(geom_core::lift::Stated(at)),
        surface.fixture_at(geom_core::lift::Stated(&at)),
    );
    let (t0, t1) = (at(0.0), at(1.0));
    let Pcurve::Projected(image) = chart_pcurve_over_ends(&c, t0, t1, ends, &s, band())? else {
        panic!("a net's image on a cone is the projected one")
    };
    let cert = PcurveCache::certify_projected((*image).clone(), t0, t1, &c, &s, band(), lane)?;
    Ok((*image, cert))
}

/// **A net ending at a cone's apex images and certifies, at every
/// scalar.** Leaving the apex, arriving at it, or both, on either nappe,
/// at two azimuths, on cones of three half-angles at rest and turned off
/// every axis with the apex moved: the image reads the stated ends
/// (`ProjectedImage::apex`) and certifies against the cone alone, at
/// `f64` and at `Interval`, at a scale of the carrier and at one inside
/// the band of the apex. Red under each mutant of the module docs: the
/// azimuth read off the carrier's own radial at an apex end (the
/// derivation refuses the end piece's sector), the apex part read as any
/// part (its lever refuses), and the levers or the sector decided on
/// their own scale (the parts by the apex refuse in band).
#[test]
fn a_net_ending_at_a_cones_apex_certifies_at_every_scalar() {
    for (name, c, s, ends) in cases() {
        let stated = ends.stated();
        let (image, _) = certified(
            &c,
            &s,
            stated,
            |x| x,
            Some(crate::FittedLane::<f64>::certified()),
        )
        .unwrap_or_else(|e| panic!("{name}: certifies at f64, got {e:?}"));
        assert_eq!(
            image.apex(),
            stated,
            "{name}: the image reads its stated ends"
        );
        certified(
            &c,
            &s,
            stated,
            Interval::from_f64,
            Some(crate::FittedLane::<Interval>::certified()),
        )
        .unwrap_or_else(|e| panic!("{name}: certifies at Interval, got {e:?}"));
    }
}

/// **The same nets with no end stated stop at the apex.** What images
/// them is the ends' statement, not a wider sector: derived with no end
/// on the apex, each refuses the pose gap at the piece holding it, or
/// reads it in band (red if the plain lane starts reading the axis).
#[test]
fn a_net_ending_at_a_cones_apex_with_no_end_stated_stops_at_the_apex() {
    for (name, c, s, _) in cases() {
        let got = chart_pcurve_over(&c, 0.0, 1.0, &s, band());
        assert!(
            matches!(
                got,
                Err(PcurveCertifyError::NoGeneralLane {
                    gap: LaneGap::Pose { .. },
                    ..
                } | PcurveCertifyError::Escalated {
                    check: PcurveCheck::GeneralLane,
                    ..
                })
            ),
            "{name}: stops at the apex, got {got:?}"
        );
    }
}

/// **At an apex end the image is the end's limit along the edge**, on
/// the chart's degenerate edge: `v` (the slant) is zero there, where
/// `S(u, 0)` is the apex whatever `u`, and `u` is the azimuth of the
/// carrier's tangent leaving the apex, or its tangent reversed arriving
/// (an independent oracle, spelled here from the carrier's derivative
/// in the chart frame, read on the image's own branch, where the tangent
/// stands above its coordinates' rounding). Near the end the
/// image's point is within the envelope of the carrier's (sampled
/// geometrically toward the apex).
#[test]
fn the_image_at_an_apex_end_is_its_limit_along_the_edge() {
    for (name, c, s, ends) in cases() {
        let stated = ends.stated();
        let (image, cert) = certified(
            &c,
            &s,
            stated,
            |x| x,
            Some(crate::FittedLane::<f64>::certified()),
        )
        .unwrap();
        let envelope = cert.certificate().limbs().1;
        let pcurve = Pcurve::Projected(Box::new(image));
        let (_, e) = projected::chart_frame(&s).unwrap();
        let Surface::Cone { frame, .. } = s else {
            unreachable!("the rows' chart is a cone")
        };
        for (at, leaving, on) in [(0.0, true, stated.start), (1.0, false, stated.end)] {
            if !on {
                continue;
            }
            let p = pcurve.eval(at);
            assert!(
                p.y.abs() < 1e-12,
                "{name} at {at}: the slant is zero, got {}",
                p.y
            );
            let (_, d) = c.ders1(at);
            let d = if leaving { d } else { -d };
            let sigma = match image_nappe(&pcurve) {
                crate::offset::Nappe::Opening => 1.0,
                crate::offset::Nappe::Mirror => -1.0,
            };
            let want = (sigma * d.dot(e[1])).atan2(sigma * d.dot(e[0]));
            let off = (p.x - want).rem_euclid(core::f64::consts::TAU);
            let off = off.min(core::f64::consts::TAU - off);
            // The small carrier's tangent is at its coordinates' rounding.
            assert!(
                d.norm() < 1e-3 || off < 1e-9,
                "{name} at {at}: u = {} is the tangent's azimuth {want}",
                p.x
            );
            for k in 1..=40 {
                let h = 0.5_f64.powi(k);
                let t = if leaving { h } else { 1.0 - h };
                let q = pcurve.eval(t);
                let miss = s.eval(q.x, q.y).distance(c.eval(t));
                assert!(
                    miss <= envelope,
                    "{name} at t = {t}: S(P) is {miss:e} off C, past the envelope {envelope:e}"
                );
            }
            assert!(
                frame.origin().distance(s.eval(p.x, p.y)) < 1e-12,
                "{name}: S(P) at the apex"
            );
        }
    }
}

fn image_nappe<T: Real>(pcurve: &Pcurve<T>) -> crate::offset::Nappe {
    match pcurve.projected().map(|p| *p.chart()) {
        Some(ProjectedChart::Cone { nappe, .. }) => nappe,
        other => panic!("a cone image, got {other:?}"),
    }
}

/// **The pole term bounds the azimuth's move off the carrier's radial.**
/// A leaving net whose apex control is moved off the apex along the
/// cone's radial by `δ`, a tenth of the band's zero (a producer's apex
/// control within its band, not at it): the image still reads `G`, which drops that control, so at
/// each sample its point stands off `N(ξ)`, the chart's foot of the
/// carrier read through its own radial, by up to about `δ`. The pole
/// term `apex_reading` charges is at least every sampled distance (red if
/// the pole term goes, or reads the apex control's radial part as zero).
#[test]
fn the_pole_term_bounds_the_azimuths_move_off_the_carriers_radial() {
    let s = cone(0.5_f64.atan(), true);
    let at = Interval::from_f64;
    let si = s.fixture_at(geom_core::lift::Stated(&at));
    let base = carrier(&s, Ends::Leaving, 1.0, 0.4, 0.7);
    let Curve3::Nurbs(net) = &base else {
        unreachable!("the carrier is a net")
    };
    let (o, e) = projected::chart_frame(&s).unwrap();
    let delta = 0.1 * band().zero();
    let mut points = net.control().to_vec();
    points[0] = o + e[0] * delta;
    let moved =
        NurbsCurve3::new(net.knot_values().clone(), points, net.weights().to_vec()).unwrap();
    let c = Curve3::Nurbs(Arc::new(moved));
    let ci = c.fixture_at(geom_core::lift::Stated(at));
    let stated = Ends::Leaving.stated();
    let Pcurve::Projected(image) =
        chart_pcurve_over_ends(&ci, at(0.0), at(1.0), stated, &si, band()).unwrap()
    else {
        panic!("a net's image on a cone is the projected one")
    };
    let twin = orthonormal_chart(&si);
    let (ot, et) = projected::chart_frame(&twin).unwrap();
    let Curve3::Nurbs(cn) = &ci else {
        unreachable!("the carrier is a net")
    };
    let twin_net = projected::framed_net(cn, ot, &et);
    let hull = projected_hull_lane(
        &image,
        &twin_net,
        &twin,
        Parts::Each(projected::INCIDENCE_CUTS),
        &projected::apex_cuts_for_rows(&image, &twin_net, band()),
    )
    .unwrap();
    let FramedCarrier::Net(stored) = image.carrier() else {
        unreachable!("the image's carrier is a net")
    };
    let pole =
        projected::apex_pole_for_rows(&image, stored, &hull, (at(0.0), at(1.0)), &twin, band())
            .unwrap()
            .hi();
    let Surface::Cone { half_angle, .. } = s else {
        unreachable!("the rows' chart is a cone")
    };
    let (sa, ca) = half_angle.sin_cos();
    let pcurve = Pcurve::Projected(image);
    let mut most = 0.0_f64;
    for k in 1..=200 {
        let t = 0.5_f64.powf(f64::from(k) / 8.0);
        let u = pcurve.eval(at(t)).x;
        let u = 0.5 * (u.lo() + u.hi());
        let xi = c.eval(t) - o;
        let (x, y, z) = (xi.dot(e[0]), xi.dot(e[1]), xi.dot(e[2]));
        let rho = x.hypot(y);
        let slant = rho * sa + z * ca;
        let foot = |azimuth: f64| (e[0] * azimuth.cos() + e[1] * azimuth.sin()) * (slant * sa);
        most = most.max((foot(u) - foot(y.atan2(x))).norm());
    }
    assert!(most > 0.1 * delta, "the move is there to bound: {most:e}");
    assert!(
        pole >= most,
        "the pole term {pole:e} bounds the sampled move {most:e}"
    );
}

// ======================= REVIEW PROBES =======================

fn probe_carrier(
    surface: &Surface<f64>,
    ends: Ends,
    sigma: f64,
    phi: f64,
    c: f64,
    add: &[f64],
    lambda: f64,
    shift: f64,
) -> Curve3<f64> {
    let Surface::Cone { half_angle, .. } = *surface else {
        unreachable!()
    };
    let (sa, ca) = half_angle.sin_cos();
    let (o, e) = projected::chart_frame(surface).unwrap();
    let (x, y, z): (Vec<f64>, Vec<f64>, Vec<f64>) = match ends {
        Ends::Both => (
            vec![0.0, 1.0, -1.0, -1.0, 1.0],
            vec![0.0, 0.0, 2.0, -2.0, 0.0],
            vec![0.0, 1.0, -1.0, 1.0, -1.0],
        ),
        Ends::Leaving | Ends::Arriving => (
            vec![0.0, 1.0, 0.0, -1.0],
            vec![0.0, 0.0, 2.0, 0.0],
            vec![0.0, 1.0, 0.0, 1.0],
        ),
    };
    let (bx, by, bz) = (bezier(&x), bezier(&y), bezier(&z));
    let (cp, sp) = (phi.cos(), phi.sin());
    let mut points: Vec<Point3<f64>> = (0..bx.len())
        .map(|i| {
            let (rx, ry) = (c * sa * bx[i], c * sa * by[i]);
            o + e[0] * (cp * rx - sp * ry)
                + e[1] * (sp * rx + cp * ry)
                + e[2] * (sigma * c * ca * bz[i])
        })
        .collect();
    if matches!(ends, Ends::Arriving) {
        points.reverse();
    }
    match ends {
        Ends::Both => {
            let last = points.len() - 1;
            points[0] = o;
            points[last] = o;
        }
        Ends::Leaving => points[0] = o,
        Ends::Arriving => *points.last_mut().unwrap() = o,
    }
    let degree = points.len() - 1;
    let knots: Vec<f64> = [shift]
        .repeat(degree + 1)
        .into_iter()
        .chain([shift + 1.0].repeat(degree + 1))
        .collect();
    let weights: Vec<f64> = (0..points.len()).map(|i| lambda.powi(i as i32)).collect();
    let net = NurbsCurve3::new(
        KnotVector::clamped(knots, degree).unwrap(),
        points.clone(),
        weights,
    )
    .unwrap();
    let add: Vec<f64> = add.iter().map(|k| shift + k).collect();
    if add.is_empty() {
        Curve3::Nurbs(Arc::new(net))
    } else {
        Curve3::Nurbs(Arc::new(net.refine_knots(&add).unwrap()))
    }
}

fn probe_certified<T: Decide>(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    ends: SingularEnds,
    (a, b): (f64, f64),
    at: impl Fn(f64) -> T + Copy,
    lane: Option<impl crate::FittedLaneOf<T>>,
) -> Result<(ProjectedImage<T>, PcurveCache<T>), PcurveCertifyError> {
    let (c, s) = (
        carrier.fixture_at(geom_core::lift::Stated(at)),
        surface.fixture_at(geom_core::lift::Stated(&at)),
    );
    let (t0, t1) = (at(a), at(b));
    let Pcurve::Projected(image) = chart_pcurve_over_ends(&c, t0, t1, ends, &s, band())? else {
        panic!("projected")
    };
    let cert = PcurveCache::certify_projected((*image).clone(), t0, t1, &c, &s, band(), lane)?;
    Ok((*image, cert))
}

fn short(e: &PcurveCertifyError) -> String {
    let s = format!("{e:?}");
    s.chars().take(170).collect()
}

/// The sampled max miss of the image against the carrier, with the worst t.
fn probe_miss(
    pcurve: &Pcurve<f64>,
    c: &Curve3<f64>,
    s: &Surface<f64>,
    shift: f64,
    extra: &[f64],
) -> (f64, f64) {
    let mut ts: Vec<f64> = (0..=600).map(|i| f64::from(i) / 600.0).collect();
    for k in 1..=50 {
        let h = 0.5_f64.powi(k);
        ts.push(h);
        ts.push(1.0 - h);
    }
    for &k in extra {
        ts.push(k);
        ts.push(k - 1e-9);
        ts.push(k + 1e-9);
    }
    let mut worst = (0.0_f64, 0.0_f64);
    for t in ts {
        let t = shift + t;
        if !(shift..=shift + 1.0).contains(&t) {
            continue;
        }
        let q = pcurve.eval(t);
        let miss = s.eval(q.x, q.y).distance(c.eval(t));
        if !(miss <= worst.0) {
            worst = (miss, t);
        }
    }
    worst
}

#[test]
fn zz_probe_a_two_span_net_with_both_ends_on_the_apex() {
    let mut out = String::new();
    let mut bad = 0;
    for oblique in [false, true] {
        for add in [vec![0.5], vec![0.3, 0.7], vec![0.25]] {
            for lambda in [1.0, 3.0] {
                let s = cone(0.5_f64.atan(), oblique);
                let c = probe_carrier(&s, Ends::Both, 1.0, 0.4, 0.7, &add, lambda, 0.0);
                let stated = Ends::Both.stated();
                let got = probe_certified(
                    &c,
                    &s,
                    stated,
                    (0.0, 1.0),
                    |x| x,
                    Some(crate::FittedLane::<f64>::certified()),
                );
                let head = format!("oblique {oblique} knots {add:?} λ {lambda}");
                match got {
                    Err(e) => {
                        out += &format!("{head}: REFUSED {}\n", short(&e));
                        // the image alone
                        if let Ok(Pcurve::Projected(image)) =
                            chart_pcurve_over_ends(&c, 0.0, 1.0, stated, &s, band())
                        {
                            let p = Pcurve::Projected(image);
                            for &k in &add {
                                let (l, m, r) = (p.eval(k - 1e-9), p.eval(k), p.eval(k + 1e-9));
                                let miss = s.eval(m.x, m.y).distance(c.eval(k));
                                out += &format!(
                                    "   image only: knot {k}: u- {} u {} u+ {} miss {miss:e}\n",
                                    l.x, m.x, r.x
                                );
                            }
                        }
                    }
                    Ok((image, cert)) => {
                        let envelope = cert.certificate().limbs().1;
                        let p = Pcurve::Projected(Box::new(image));
                        out += &format!("{head}: CERTIFIED envelope {envelope:e}\n");
                        for &k in &add {
                            let (l, m, r) = (p.eval(k - 1e-9), p.eval(k), p.eval(k + 1e-9));
                            let miss = s.eval(m.x, m.y).distance(c.eval(k));
                            let flag = if miss > envelope {
                                bad += 1;
                                "  <-- PAST ENVELOPE"
                            } else {
                                ""
                            };
                            out += &format!(
                                "   knot {k}: u- {} u {} u+ {} miss {miss:e}{flag}\n",
                                l.x, m.x, r.x
                            );
                        }
                        let (worst, t) = probe_miss(&p, &c, &s, 0.0, &add);
                        out += &format!("   sampled worst miss {worst:e} at t {t}\n");
                    }
                }
            }
        }
    }
    panic!("PROBE-A bad {bad}\n{out}");
}

fn probe_matrix(mutant: u8) -> String {
    projected::PROBE_MUTANT.store(mutant, core::sync::atomic::Ordering::Relaxed);
    let mut out = String::new();
    let (mut ok, mut refused, mut past) = (0, 0, 0);
    let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
    let graded = [
        1e-6, 1e-4, 1e-2, 0.1, 0.25, 0.5, 0.75, 0.9, 0.99, 0.9999, 0.999999,
    ];
    for oblique in [false, true] {
        for alpha in [0.5_f64.atan(), 0.05, 1.45] {
            let s = cone(alpha, oblique);
            for ends in [Ends::Both, Ends::Leaving, Ends::Arriving] {
                for (kn, add) in [
                    ("none", vec![]),
                    ("half", vec![0.5]),
                    ("thirds", vec![0.3, 0.7]),
                    ("graded", graded.to_vec()),
                ] {
                    for lambda in [1.0, 4.0, 0.25] {
                        for shift in [0.0, 1.0e3, 1.0e6] {
                            for scale in [0.7, 2000.0 * band().zero(), 300.0, 1.0e4] {
                                if shift > 0.0 && kn == "graded" {
                                    // 1e-6 graded knots are not representable distinctly enough far out
                                }
                                let c =
                                    probe_carrier(&s, ends, -1.0, 2.9, scale, &add, lambda, shift);
                                let stated = ends.stated();
                                let head = format!(
                                    "{ends:?} α {alpha:.3} obl {oblique} knots {kn} λ {lambda} shift {shift:e} scale {scale:e}"
                                );
                                let f = probe_certified(
                                    &c,
                                    &s,
                                    stated,
                                    (shift, shift + 1.0),
                                    |x| x,
                                    Some(crate::FittedLane::<f64>::certified()),
                                );
                                match f {
                                    Ok((image, cert)) => {
                                        ok += 1;
                                        let envelope = cert.certificate().limbs().1;
                                        let p = Pcurve::Projected(Box::new(image));
                                        let (worst, t) = probe_miss(&p, &c, &s, shift, &add);
                                        if !(worst <= envelope + 1e-13 * scale.max(1.0)) {
                                            past += 1;
                                            out += &format!(
                                                "PAST f64 {head}: miss {worst:e} at t-shift {} envelope {envelope:e}\n",
                                                t - shift
                                            );
                                        }
                                    }
                                    Err(e) => {
                                        refused += 1;
                                        let k: String = format!(
                                            "f64 {kn} shift {shift:e} scale {scale:e}: {}",
                                            short(&e)
                                        )
                                        .chars()
                                        .take(150)
                                        .collect();
                                        *kinds.entry(k).or_default() += 1;
                                    }
                                }
                                if lambda == 1.0 && shift == 0.0 {
                                    let i = probe_certified(
                                        &c,
                                        &s,
                                        stated,
                                        (shift, shift + 1.0),
                                        Interval::from_f64,
                                        Some(crate::FittedLane::<Interval>::certified()),
                                    );
                                    match i {
                                        Ok(_) => ok += 1,
                                        Err(e) => {
                                            refused += 1;
                                            let k: String = format!(
                                                "Interval {kn} scale {scale:e}: {}",
                                                short(&e)
                                            )
                                            .chars()
                                            .take(150)
                                            .collect();
                                            *kinds.entry(k).or_default() += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out += &format!("TOTAL ok {ok} refused {refused} past {past}\n");
    for (k, n) in kinds {
        out += &format!("  {n:4} x {k}\n");
    }
    out
}

#[test]
fn zz_probe_b_matrix() {
    panic!("PROBE-B\n{}", probe_matrix(0));
}

fn probe_rows(mutant: u8) -> String {
    projected::PROBE_MUTANT.store(mutant, core::sync::atomic::Ordering::Relaxed);
    let (mut ok, mut refused, mut past) = (0, 0, 0);
    let mut first = String::new();
    let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
    let mut env = (f64::INFINITY, 0.0_f64);
    for (name, c, s, ends) in cases() {
        let stated = ends.stated();
        match certified(
            &c,
            &s,
            stated,
            |x| x,
            Some(crate::FittedLane::<f64>::certified()),
        ) {
            Ok((image, cert)) => {
                ok += 1;
                let envelope = cert.certificate().limbs().1;
                env = (env.0.min(envelope), env.1.max(envelope));
                let p = Pcurve::Projected(Box::new(image));
                let (worst, t) = probe_miss(&p, &c, &s, 0.0, &[]);
                if !(worst <= envelope) {
                    past += 1;
                    if first.len() < 600 {
                        first +=
                            &format!("PAST {name}: miss {worst:e} at {t} envelope {envelope:e}\n");
                    }
                }
            }
            Err(e) => {
                refused += 1;
                let k: String = format!("f64: {}", short(&e)).chars().take(130).collect();
                *kinds.entry(k).or_default() += 1;
            }
        }
        match certified(
            &c,
            &s,
            stated,
            Interval::from_f64,
            Some(crate::FittedLane::<Interval>::certified()),
        ) {
            Ok(_) => ok += 1,
            Err(e) => {
                refused += 1;
                let k: String = format!("Interval: {}", short(&e))
                    .chars()
                    .take(130)
                    .collect();
                *kinds.entry(k).or_default() += 1;
            }
        }
    }
    let mut out = format!(
        "mutant {mutant}: ok {ok} refused {refused} past {past} envelope range {:e}..{:e}\n{first}",
        env.0, env.1
    );
    for (k, n) in kinds {
        out += &format!("  {n:4} x {k}\n");
    }
    out
}

#[test]
fn zz_probe_c_rows_baseline() {
    panic!("PROBE-C\n{}", probe_rows(0));
}
#[test]
fn zz_probe_c_apex_bound_zero() {
    panic!("PROBE-C\n{}", probe_rows(2));
}
#[test]
fn zz_probe_c_share_64th() {
    panic!("PROBE-C\n{}", probe_rows(4));
}
#[test]
fn zz_probe_c_share_one() {
    panic!("PROBE-C\n{}", probe_rows(5));
}
#[test]
fn zz_probe_c_share_half() {
    panic!("PROBE-C\n{}", probe_rows(6));
}
#[test]
fn zz_probe_c_share_1024th() {
    panic!("PROBE-C\n{}", probe_rows(8));
}
#[test]
fn zz_probe_c_grade_20() {
    panic!("PROBE-C\n{}", probe_rows(7));
}

#[test]
fn zz_probe_d_rate_box_without_the_apex_guard() {
    let mut out = String::new();
    let s = cone(0.5_f64.atan(), true);
    for ends in [Ends::Leaving, Ends::Both] {
        let c = carrier(&s, ends, 1.0, 0.4, 0.7);
        let stated = ends.stated();
        let Pcurve::Projected(image) =
            chart_pcurve_over_ends(&c, 0.0, 1.0, stated, &s, band()).unwrap()
        else {
            panic!()
        };
        let p = Pcurve::Projected(image);
        for (a, b) in [
            (0.0, 1.0),
            (0.0, 1e-7),
            (0.0, 0.0),
            (1e-7, 2e-7),
            (0.2, 0.3),
        ] {
            projected::PROBE_MUTANT.store(0, core::sync::atomic::Ordering::Relaxed);
            let guarded = p.rate_box(a, b);
            projected::PROBE_MUTANT.store(1, core::sync::atomic::Ordering::Relaxed);
            let open = p.rate_box(a, b);
            // a sampled du/dt over the span
            let mut rate = (f64::INFINITY, f64::NEG_INFINITY);
            if b > a {
                for i in 0..200 {
                    let t = a + (b - a) * (f64::from(i) + 0.5) / 200.0;
                    let h = (b - a) * 1e-4;
                    let d = (p.eval(t + h).x - p.eval(t - h).x) / (2.0 * h);
                    rate = (rate.0.min(d), rate.1.max(d));
                }
            }
            out += &format!(
                "{ends:?} [{a:e}, {b:e}]: guarded {guarded:?}\n    unguarded {open:?}\n    sampled du/dt {rate:?}\n"
            );
        }
    }
    panic!("PROBE-D\n{out}");
}

/// REVIEW PROBE: the apex control moved along the axis inside the band.
#[test]
fn zz_probe_e_an_apex_control_moved_along_the_axis() {
    let mut out = String::new();
    for oblique in [false, true] {
        for frac in [0.1, 0.5] {
            for dir in [1.0, -1.0] {
                let s = cone(0.5_f64.atan(), oblique);
                let base = carrier(&s, Ends::Leaving, 1.0, 0.4, 0.7);
                let Curve3::Nurbs(net) = &base else {
                    unreachable!()
                };
                let (o, e) = projected::chart_frame(&s).unwrap();
                let delta = frac * band().zero();
                let mut points = net.control().to_vec();
                points[0] = o + e[2] * (dir * delta);
                let moved =
                    NurbsCurve3::new(net.knot_values().clone(), points, net.weights().to_vec())
                        .unwrap();
                let c = Curve3::Nurbs(Arc::new(moved));
                for mutant in [0_u8, 2] {
                    projected::PROBE_MUTANT.store(mutant, core::sync::atomic::Ordering::Relaxed);
                    let got = probe_certified(
                        &c,
                        &s,
                        Ends::Leaving.stated(),
                        (0.0, 1.0),
                        |x| x,
                        Some(crate::FittedLane::<f64>::certified()),
                    );
                    let head = format!(
                        "oblique {oblique} δ {frac}·zero ({delta:e}) dir {dir} mutant {mutant}"
                    );
                    match got {
                        Err(err) => out += &format!("{head}: REFUSED {}\n", short(&err)),
                        Ok((image, cert)) => {
                            let envelope = cert.certificate().limbs().1;
                            let p = Pcurve::Projected(Box::new(image));
                            let mut worst = (0.0_f64, 0.0_f64);
                            for k in 0..=70 {
                                let t = if k == 0 { 0.0 } else { 0.5_f64.powi(k) };
                                let q = p.eval(t);
                                let miss = s.eval(q.x, q.y).distance(c.eval(t));
                                if miss > worst.0 {
                                    worst = (miss, t);
                                }
                            }
                            let flag = if worst.0 > envelope {
                                "  <-- PAST ENVELOPE"
                            } else {
                                ""
                            };
                            out += &format!(
                                "{head}: CERTIFIED envelope {envelope:e}, worst miss {:e} at t {:e}{flag}\n",
                                worst.0, worst.1
                            );
                        }
                    }
                }
            }
        }
    }
    panic!("PROBE-E zero {:e}\n{out}", band().zero());
}
