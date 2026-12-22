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
//! as any part, the levers and the sector decided in metres against the
//! band rather than by their sign, a two-span net's shared knot read as a
//! span that is both, the apex part's whole bound zeroed, the rate box's
//! apex guard dropped, and the apex cuts let collapse onto the span's
//! end.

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
    let graded = [
        1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.1, 0.25, 0.4, 0.5, 0.6, 0.75, 0.9,
    ];
    let first = if c < 0.1 { 1e-3 } else { 1e-6 };
    let graded: Vec<f64> = graded.into_iter().filter(|&k| k >= first).collect();
    let mut add = graded.clone();
    add.extend(graded.iter().rev().map(|k| 1.0 - k).filter(|k| *k > 0.9));
    add.sort_by(f64::total_cmp);
    add.dedup();
    net_on(surface, ends, (sigma, phi, c), &add, (1.0, 0.0))
}

/// The carrier (module docs) on `surface`'s nappe `sigma`, radial part
/// turned by `phi`, scale `c`, as one Bézier span on the knot domain
/// `[shift, shift + 1]`, its `i`-th weight `λⁱ` (a rational net whose
/// points are the polynomial's reparametrized: the same curve, on the
/// cone exactly in ℝ), refined at `shift` plus each of `add`.
fn net_on(
    surface: &Surface<f64>,
    ends: Ends,
    (sigma, phi, c): (f64, f64, f64),
    add: &[f64],
    (lambda, shift): (f64, f64),
) -> Curve3<f64> {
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
    let knots: Vec<f64> = [shift]
        .repeat(degree + 1)
        .into_iter()
        .chain([shift + 1.0].repeat(degree + 1))
        .collect();
    let weights: Vec<f64> = (0..points.len())
        .map(|i| lambda.powi(i32::try_from(i).unwrap()))
        .collect();
    let net =
        NurbsCurve3::new(KnotVector::clamped(knots, degree).unwrap(), points, weights).unwrap();
    if add.is_empty() {
        return Curve3::Nurbs(Arc::new(net));
    }
    let add: Vec<f64> = add.iter().map(|k| shift + k).collect();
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

/// The image of `carrier` over its domain `[0, 1]` with `ends` stated,
/// and its certificate's envelope, at the scalar `T`, read through `lane`
/// (the fitted door at `T`, `Some(FittedLane::certified())`).
fn certified<T: Decide>(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    ends: SingularEnds,
    at: impl Fn(f64) -> T + Copy,
    lane: Option<impl crate::FittedLaneOf<T>>,
) -> Result<(ProjectedImage<T>, PcurveCache<T>), PcurveCertifyError> {
    certified_over(carrier, surface, ends, (0.0, 1.0), at, lane)
}

/// [`certified`] over the domain `[a, b]`.
fn certified_over<T: Decide>(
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
/// part (its lever refuses), and the levers or the sector decided in
/// metres against the band (the parts by the apex refuse in band).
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
        projected::apex_read_for_rows(&image, stored, &hull, (at(0.0), at(1.0)), &twin, band())
            .unwrap()
            .pole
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

/// **A two-span net with both ends on the apex reads each span at its
/// shared knot.** The carrier with both ends on the apex refined at one
/// knot (`0.5` or `0.25`), polynomial and rational (weights `3ⁱ`), on a
/// cone at rest and turned off every axis with its apex moved: its first
/// span leaves the apex and its last arrives, so the knot they share is
/// the far end of each, where `G` points along the carrier's own radial
/// (`ApexEnds::of`). The image certifies at `f64` and at `Interval`, its
/// azimuth is continuous through the knot, and sampled densely there and
/// toward both ends `S(P)` stays within the envelope of `C`. Red under
/// the reading the PR 9745 review found (mutant `two-span-both`: a point
/// at the shared knot read on the first span as a span that is both,
/// which moves `u` there by about `0.2` and the image's point `2e-2` off
/// the carrier, refused by the certificate's sampled residual).
#[test]
fn a_two_span_net_with_both_ends_on_the_apex_reads_each_span_at_its_shared_knot() {
    for oblique in [false, true] {
        for knot in [0.5, 0.25] {
            for lambda in [1.0, 3.0] {
                let s = cone(0.5_f64.atan(), oblique);
                let c = net_on(&s, Ends::Both, (1.0, 0.4, 0.7), &[knot], (lambda, 0.0));
                let name = format!("knot {knot}, λ {lambda}, oblique {oblique}");
                let stated = Ends::Both.stated();
                let (image, cert) = certified(
                    &c,
                    &s,
                    stated,
                    |x| x,
                    Some(crate::FittedLane::<f64>::certified()),
                )
                .unwrap_or_else(|e| panic!("{name}: certifies at f64, got {e:?}"));
                certified(
                    &c,
                    &s,
                    stated,
                    Interval::from_f64,
                    Some(crate::FittedLane::<Interval>::certified()),
                )
                .unwrap_or_else(|e| panic!("{name}: certifies at Interval, got {e:?}"));
                let envelope = cert.certificate().limbs().1;
                let pcurve = Pcurve::Projected(Box::new(image));
                let u = |t: f64| pcurve.eval(t).x;
                for h in [1e-9, 1e-6] {
                    assert!(
                        (u(knot - h) - u(knot)).abs() < 1e-5
                            && (u(knot + h) - u(knot)).abs() < 1e-5,
                        "{name}: u is continuous through the knot: {} {} {}",
                        u(knot - h),
                        u(knot),
                        u(knot + h)
                    );
                }
                let mut ts: Vec<f64> = (0..=200).map(|i| f64::from(i) / 200.0).collect();
                for k in 1..=40 {
                    let h = 0.5_f64.powi(k);
                    ts.extend([h, 1.0 - h, knot - h, knot + h]);
                }
                ts.retain(|t| (0.0..=1.0).contains(t));
                for t in ts {
                    let q = pcurve.eval(t);
                    let miss = s.eval(q.x, q.y).distance(c.eval(t));
                    assert!(
                        miss <= envelope,
                        "{name} at t = {t}: S(P) is {miss:e} off C, past the envelope {envelope:e}"
                    );
                }
            }
        }
    }
}

/// **The apex part's whole bound holds the part's sampled miss.** The
/// leaving net of the pole term's row, its apex control moved off the
/// apex by a tenth of the band's zero, first along the cone's radial and
/// then along its axis: the net stands off the cone at the apex part by
/// about that, and the bound `apex_reading` charges the apex part alone
/// (`|v_P| + |ξ̂|`, its reach off its controls) is at least `|S(P) − C|`
/// sampled over the part, toward the apex geometrically (red if that
/// bound is zeroed: every other part's terms bound every certifying
/// carrier's miss, so no envelope row sees it, PR 9745's review).
#[test]
fn the_apex_parts_whole_bound_holds_its_sampled_miss() {
    let s = cone(0.5_f64.atan(), true);
    let at = Interval::from_f64;
    let si = s.fixture_at(geom_core::lift::Stated(&at));
    let base = carrier(&s, Ends::Leaving, 1.0, 0.4, 0.7);
    let Curve3::Nurbs(net) = &base else {
        unreachable!("the carrier is a net")
    };
    let (o, e) = projected::chart_frame(&s).unwrap();
    let delta = 0.1 * band().zero();
    for (along, off) in [("the radial", e[0]), ("the axis", e[2])] {
        let mut points = net.control().to_vec();
        points[0] = o + off * delta;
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
        let bound =
            projected::apex_read_for_rows(&image, stored, &hull, (at(0.0), at(1.0)), &twin, band())
                .unwrap_or_else(|e| panic!("{along}: the apex reading reads, got {e:?}"))
                .apex_part
                .hi();
        let end = hull
            .spans
            .iter()
            .find(|part| part.range.0 <= 0.0)
            .unwrap()
            .range
            .1;
        let pcurve = Pcurve::Projected(image);
        let mut most = 0.0_f64;
        for k in 0..=200 {
            let t = end * 0.5_f64.powf(f64::from(k) / 8.0);
            let q = pcurve.eval(at(t));
            let (u, v) = (0.5 * (q.x.lo() + q.x.hi()), 0.5 * (q.y.lo() + q.y.hi()));
            most = most.max(s.eval(u, v).distance(c.eval(t)));
        }
        assert!(
            most > 0.1 * delta,
            "{along}: the miss is there to bound: {most:e}"
        );
        assert!(
            bound >= most,
            "{along}: the apex part's bound {bound:e} holds its sampled miss {most:e}"
        );
    }
}

/// **An apex image's rate box refuses through the singular set over
/// every span**, the end span's parts off the apex included: there the
/// image reads its azimuth off `G`, and the rate box reads the carrier's
/// own radial, so it names no box of the image's rate
/// (`ProjectedImage::rate_box`; the speed bound that would read `G` is
/// filed, `an-apex-images-rate-and-speed-bounds-refuse-through-the-singular-set`).
/// Red if the guard goes: a span off the apex then returns the carrier
/// radial's box (PR 9745's review).
#[test]
fn an_apex_images_rate_box_refuses_through_the_singular_set_over_every_span() {
    for oblique in [false, true] {
        let s = cone(0.5_f64.atan(), oblique);
        for ends in [Ends::Leaving, Ends::Both] {
            let c = carrier(&s, ends, 1.0, 0.4, 0.7);
            let Pcurve::Projected(image) =
                chart_pcurve_over_ends(&c, 0.0, 1.0, ends.stated(), &s, band()).unwrap()
            else {
                panic!("a net's image on a cone is the projected one")
            };
            let pcurve = Pcurve::Projected(image);
            for (a, b) in [(0.0, 1e-7), (1e-7, 2e-7), (0.2, 0.3), (0.0, 1.0)] {
                assert!(
                    matches!(
                        pcurve.rate_box(a, b),
                        Err(crate::NoSpeedBound::ThroughSingularSet)
                    ),
                    "{ends:?}, oblique {oblique}, [{a:e}, {b:e}]: refuses through the singular set, \
                     got {:?}",
                    pcurve.rate_box(a, b)
                );
            }
        }
    }
}

/// **On a knot domain far from zero the apex cuts stay distinct, and the
/// part they leave refuses typed.** The leaving net on the domain
/// `[10⁹, 10⁹ + 1]` (whose knots' resolution is `1.2e-7`), at a scale of
/// `300`: the schedule's halvings reach that resolution long before the
/// apex part's reach falls under its share of the band's zero, so the
/// cuts end where the next would not fall strictly inside the span, each
/// strictly inside it and each nearer the apex; the apex part keeps a reach past the
/// band at every ε, and check 4 refuses at its incidence term, never
/// certifying (`projected::apex_cuts`; the reading relative to the span's
/// start is filed,
/// `an-apex-end-span-on-a-knot-domain-far-from-zero-cannot-be-graded-under-the-band`).
#[test]
fn an_apex_end_far_from_zero_cuts_distinctly_and_refuses_at_the_apex_parts_incidence() {
    let shift = 1e9;
    for oblique in [false, true] {
        let s = cone(0.5_f64.atan(), oblique);
        let c = net_on(&s, Ends::Leaving, (1.0, 0.4, 300.0), &[0.5], (1.0, shift));
        let stated = Ends::Leaving.stated();
        let Pcurve::Projected(image) =
            chart_pcurve_over_ends(&c, shift, shift + 1.0, stated, &s, band()).unwrap()
        else {
            panic!("a net's image on a cone is the projected one")
        };
        let twin = orthonormal_chart(&s);
        let (ot, et) = projected::chart_frame(&twin).unwrap();
        let Curve3::Nurbs(cn) = &c else {
            unreachable!("the carrier is a net")
        };
        let twin_net = projected::framed_net(cn, ot, &et);
        let cuts = projected::apex_cuts_for_rows(&image, &twin_net, band());
        assert!(!cuts.is_empty(), "oblique {oblique}: the span is graded");
        let mut last = shift + 0.5;
        for &cut in &cuts {
            assert!(
                shift < cut && cut < last,
                "oblique {oblique}: the cuts are distinct, toward the apex, inside the span: \
                 {cuts:?}"
            );
            last = cut;
        }
        let got = certified_over(
            &c,
            &s,
            stated,
            (shift, shift + 1.0),
            |x| x,
            Some(crate::FittedLane::<f64>::certified()),
        );
        assert!(
            matches!(
                got,
                Err(PcurveCertifyError::ResidualExceeded {
                    check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::Incidence),
                    ..
                } | PcurveCertifyError::Escalated {
                    check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::Incidence),
                    ..
                })
            ),
            "oblique {oblique}: refuses at the apex part's incidence, got {:?}",
            got.map(|(_, cert)| cert.certificate().limbs().1)
        );
    }
}

// ======================= REVIEW PROBES (r2, not for merge) =======================

fn zz_short(e: &PcurveCertifyError) -> String {
    format!("{e:?}").chars().take(140).collect()
}

fn zz_mutant(m: u8) {
    projected::PROBE_MUTANT.store(m, core::sync::atomic::Ordering::Relaxed);
}

/// The `f64` certification of `c` over `[0, 1]`: its image and envelope.
fn zz_f64(
    c: &Curve3<f64>,
    s: &Surface<f64>,
    stated: SingularEnds,
) -> Result<(Pcurve<f64>, f64), String> {
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        certified(
            c,
            s,
            stated,
            |x| x,
            Some(crate::FittedLane::<f64>::certified()),
        )
    }));
    match got {
        Err(_) => Err("PANIC".to_owned()),
        Ok(Err(e)) => Err(zz_short(&e)),
        Ok(Ok((image, cert))) => Ok((
            Pcurve::Projected(Box::new(image)),
            cert.certificate().limbs().1,
        )),
    }
}

/// The `Interval` certification of `c` over `[0, 1]`.
fn zz_interval(c: &Curve3<f64>, s: &Surface<f64>, stated: SingularEnds) -> Result<(), String> {
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        certified(
            c,
            s,
            stated,
            Interval::from_f64,
            Some(crate::FittedLane::<Interval>::certified()),
        )
    }));
    match got {
        Err(_) => Err("PANIC".to_owned()),
        Ok(Err(e)) => Err(zz_short(&e)),
        Ok(Ok(_)) => Ok(()),
    }
}

/// The sampled worst `|S(P) − C|` over `[0, 1]` and where: uniform, and
/// geometric toward both ends and each of `knots`.
fn zz_miss(p: &Pcurve<f64>, c: &Curve3<f64>, s: &Surface<f64>, knots: &[f64]) -> (f64, f64) {
    let mut ts: Vec<f64> = (0..=400).map(|i| f64::from(i) / 400.0).collect();
    for k in 1..=120 {
        let h = 0.5_f64.powi(k);
        ts.push(h);
        ts.push(1.0 - h);
        for &x in knots {
            ts.push(x - h);
            ts.push(x + h);
        }
    }
    ts.extend_from_slice(knots);
    let mut worst = (0.0_f64, 0.0_f64);
    for t in ts {
        if !(0.0..=1.0).contains(&t) {
            continue;
        }
        let q = p.eval(t);
        let miss = s.eval(q.x, q.y).distance(c.eval(t));
        if !(miss <= worst.0) {
            worst = (miss, t);
        }
    }
    worst
}

/// The largest move of `u` within `1e-9` of the knot `k`.
fn zz_jump(p: &Pcurve<f64>, k: f64) -> f64 {
    let (l, m, r) = (p.eval(k - 1e-9).x, p.eval(k).x, p.eval(k + 1e-9).x);
    (l - m).abs().max((r - m).abs())
}

/// `c` with its first (or last) control moved to `to`.
fn zz_moved(c: &Curve3<f64>, last: bool, to: Point3<f64>) -> Curve3<f64> {
    let Curve3::Nurbs(net) = c else {
        unreachable!("the carrier is a net")
    };
    let mut points = net.control().to_vec();
    let i = if last { points.len() - 1 } else { 0 };
    points[i] = to;
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(net.knot_values().clone(), points, net.weights().to_vec()).unwrap(),
    ))
}

/// Claim 1: nets of one to four spans, uneven knots, rational weights.
#[test]
fn zz_probe_1_span_counts() {
    let mut out = String::new();
    let (mut ok, mut refused, mut past, mut jumps, mut split) = (0, 0, 0, 0, 0);
    let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
    let knot_sets: Vec<Vec<f64>> = vec![
        vec![],
        vec![0.5],
        vec![0.25],
        vec![1e-3],
        vec![0.999],
        vec![0.3, 0.7],
        vec![0.1, 0.9],
        vec![1e-6, 0.5],
        vec![0.2, 0.5, 0.9],
        vec![1e-4, 0.3, 0.9999],
        vec![0.05, 0.1, 0.2],
    ];
    let mut env = (f64::INFINITY, 0.0_f64);
    for oblique in [false, true] {
        let s = cone(0.5_f64.atan(), oblique);
        for ends in [Ends::Both, Ends::Leaving, Ends::Arriving] {
            for add in &knot_sets {
                for lambda in [1.0, 3.0, 1.0 / 3.0, 10.0] {
                    for (phi, scale) in [(0.4, 0.7), (2.9, 2000.0 * band().zero())] {
                        let c = net_on(&s, ends, (1.0, phi, scale), add, (lambda, 0.0));
                        let head = format!(
                            "{ends:?} obl {oblique} knots {add:?} λ {lambda:.3} scale {scale:e}"
                        );
                        let f = zz_f64(&c, &s, ends.stated());
                        match &f {
                            Ok((p, envelope)) => {
                                ok += 1;
                                env = (env.0.min(*envelope), env.1.max(*envelope));
                                let (worst, t) = zz_miss(p, &c, &s, add);
                                if !(worst <= *envelope) {
                                    past += 1;
                                    let slack = 8.0
                                        * f64::EPSILON
                                        * (c.eval(t) - Point3::origin()).norm().max(1.0);
                                    out += &format!(
                                        "PAST {head}: miss {worst:e} at {t} envelope {envelope:e} beyond-rounding {}\n",
                                        !(worst <= *envelope + slack)
                                    );
                                }
                                for &k in add {
                                    let j = zz_jump(p, k);
                                    if !(j < 1e-5) {
                                        jumps += 1;
                                        out += &format!("JUMP {head}: u moves {j:e} at knot {k}\n");
                                    }
                                }
                            }
                            Err(e) => {
                                refused += 1;
                                let brief: String = e.chars().take(60).collect();
                                out += &format!("REFUSED f64 {head}: {brief}\n");
                                *kinds
                                    .entry(format!("f64 knots {add:?} scale {scale:e}: {e}"))
                                    .or_default() += 1;
                            }
                        }
                        if lambda == 1.0 || lambda == 3.0 {
                            match zz_interval(&c, &s, ends.stated()) {
                                Ok(()) => ok += 1,
                                Err(e) => {
                                    refused += 1;
                                    if f.is_ok() {
                                        split += 1;
                                    }
                                    *kinds
                                        .entry(format!(
                                            "Interval knots {add:?} scale {scale:e}: {e}"
                                        ))
                                        .or_default() += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // One end only stated on a net with both ends on the apex.
    for oblique in [false, true] {
        let s = cone(0.5_f64.atan(), oblique);
        for add in [vec![], vec![0.5], vec![0.3, 0.7]] {
            for (start, end) in [(true, false), (false, true)] {
                let c = net_on(&s, Ends::Both, (1.0, 0.4, 0.7), &add, (1.0, 0.0));
                let got = zz_f64(&c, &s, SingularEnds { start, end });
                out += &format!(
                    "ONE-END obl {oblique} knots {add:?} start {start} end {end}: {}\n",
                    match got {
                        Ok((p, envelope)) => {
                            let (worst, t) = zz_miss(&p, &c, &s, &add);
                            format!("CERTIFIED envelope {envelope:e} miss {worst:e} at {t}")
                        }
                        Err(e) => format!("REFUSED {e}"),
                    }
                );
            }
        }
    }
    out += &format!(
        "TOTAL ok {ok} refused {refused} past {past} jumps {jumps} f64-ok-interval-refused {split} \
         envelope {:e}..{:e} zero {:e}\n",
        env.0,
        env.1,
        band().zero()
    );
    for (k, n) in kinds {
        out += &format!("  {n:4} x {k}\n");
    }
    panic!("PROBE-1\n{out}");
}

/// Claim 3: rational spans of high weight ratio under the new schedule.
#[test]
fn zz_probe_2_weight_ratio() {
    let mut out = String::new();
    let (mut ok, mut refused, mut past) = (0, 0, 0);
    let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
    let mut env = (f64::INFINITY, 0.0_f64);
    let mut tight = 0.0_f64;
    let graded = vec![
        1e-6, 1e-4, 1e-2, 0.1, 0.25, 0.5, 0.75, 0.9, 0.99, 0.9999, 0.999999,
    ];
    for oblique in [false, true] {
        for alpha in [0.5_f64.atan(), 0.05, 1.45] {
            let s = cone(alpha, oblique);
            for ends in [Ends::Both, Ends::Leaving, Ends::Arriving] {
                for (kn, add) in [
                    ("none", vec![]),
                    ("half", vec![0.5]),
                    ("quarter", vec![0.25]),
                    ("graded", graded.clone()),
                ] {
                    for lambda in [1.0, 100.0, 0.01, 1000.0, 0.001] {
                        for scale in [0.7, 2000.0 * band().zero(), 300.0] {
                            let c = net_on(&s, ends, (-1.0, 2.9, scale), &add, (lambda, 0.0));
                            let head = format!(
                                "{ends:?} α {alpha:.3} obl {oblique} knots {kn} λ {lambda} scale {scale:e}"
                            );
                            let f = zz_f64(&c, &s, ends.stated());
                            match &f {
                                Ok((p, envelope)) => {
                                    ok += 1;
                                    env = (env.0.min(*envelope), env.1.max(*envelope));
                                    let (worst, t) = zz_miss(p, &c, &s, &add);
                                    tight = tight.max(worst / envelope);
                                    if !(worst <= *envelope) {
                                        past += 1;
                                        let slack = 8.0
                                            * f64::EPSILON
                                            * (c.eval(t) - Point3::origin()).norm().max(1.0);
                                        out += &format!(
                                            "PAST {head}: miss {worst:e} at {t} envelope {envelope:e} beyond-rounding {}\n",
                                            !(worst <= *envelope + slack)
                                        );
                                    }
                                }
                                Err(e) => {
                                    refused += 1;
                                    *kinds
                                        .entry(format!("f64 {kn} λ {lambda} scale {scale:e}: {e}"))
                                        .or_default() += 1;
                                }
                            }
                            if lambda == 1.0 || lambda == 100.0 {
                                match zz_interval(&c, &s, ends.stated()) {
                                    Ok(()) => ok += 1,
                                    Err(e) => {
                                        refused += 1;
                                        *kinds
                                            .entry(format!(
                                                "Interval {kn} λ {lambda} scale {scale:e}: {e}"
                                            ))
                                            .or_default() += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out += &format!(
        "TOTAL ok {ok} refused {refused} past {past} envelope {:e}..{:e} zero {:e} worst miss/envelope {tight:e}\n",
        env.0,
        env.1,
        band().zero()
    );
    for (k, n) in kinds {
        out += &format!("  {n:4} x {k}\n");
    }
    panic!("PROBE-2\n{out}");
}

/// Claim 2: the stated apex control moved off the apex, from far under
/// the coordinates' rounding to past the band.
fn zz_moved_apex(mutant: u8) -> String {
    zz_mutant(mutant);
    let mut out = String::new();
    let zero = band().zero();
    let deltas = [
        1e-300,
        1e-100,
        1e-30,
        1e-20,
        1e-17,
        1e-16,
        1e-15,
        1e-13,
        0.01 * zero,
        0.1 * zero,
        0.5 * zero,
        zero,
        2.0 * zero,
    ];
    let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
    let mut total_past = 0;
    for delta in deltas {
        let (mut ok, mut refused, mut past, mut iok, mut split) = (0, 0, 0, 0, 0);
        let mut tight = 0.0_f64;
        for oblique in [false, true] {
            let s = cone(0.5_f64.atan(), oblique);
            let (o, e) = projected::chart_frame(&s).unwrap();
            let bases = [
                (Ends::Leaving, carrier(&s, Ends::Leaving, 1.0, 0.4, 0.7)),
                (
                    Ends::Both,
                    net_on(&s, Ends::Both, (1.0, 0.4, 0.7), &[0.5], (1.0, 0.0)),
                ),
                (
                    Ends::Leaving,
                    net_on(&s, Ends::Leaving, (1.0, 0.4, 0.7), &[0.5], (3.0, 0.0)),
                ),
                (
                    Ends::Leaving,
                    carrier(&s, Ends::Leaving, -1.0, 2.9, 2000.0 * zero),
                ),
            ];
            for (b, (ends, base)) in bases.iter().enumerate() {
                for (d, dir) in [
                    e[0],
                    -e[0],
                    e[1],
                    e[2],
                    -e[2],
                    (e[0] + e[2]) * 0.7,
                    (e[1] - e[2]) * 0.7,
                ]
                .into_iter()
                .enumerate()
                {
                    let c = zz_moved(base, false, o + dir * delta);
                    let head = format!("δ {delta:e} dir {d} base {b} obl {oblique}");
                    let f = zz_f64(&c, &s, ends.stated());
                    match &f {
                        Ok((p, envelope)) => {
                            ok += 1;
                            let (worst, t) = zz_miss(p, &c, &s, &[0.5]);
                            tight = tight.max(worst / envelope);
                            if !(worst <= *envelope) {
                                past += 1;
                                if total_past < 12 {
                                    out += &format!(
                                        "PAST {head}: miss {worst:e} at {t:e} envelope {envelope:e}\n"
                                    );
                                }
                                total_past += 1;
                            }
                        }
                        Err(err) => {
                            refused += 1;
                            *kinds.entry(format!("f64: {err}")).or_default() += 1;
                        }
                    }
                    match zz_interval(&c, &s, ends.stated()) {
                        Ok(()) => iok += 1,
                        Err(err) => {
                            if f.is_ok() {
                                split += 1;
                            }
                            *kinds.entry(format!("Interval: {err}")).or_default() += 1;
                        }
                    }
                }
            }
        }
        out += &format!(
            "δ {delta:e} ({:.3} zeros): f64 ok {ok} refused {refused} past {past} worst miss/envelope {tight:.3e}; Interval ok {iok}; f64-ok-Interval-refused {split}\n",
            delta / zero
        );
    }
    out += &format!("mutant {mutant} TOTAL past {total_past}\n");
    for (k, n) in kinds {
        out += &format!("  {n:4} x {k}\n");
    }
    out
}

#[test]
fn zz_probe_3_moved_apex_control() {
    panic!("PROBE-3\n{}", zz_moved_apex(0));
}
#[test]
fn zz_probe_3_moved_apex_control_sector_undecided() {
    panic!("PROBE-3\n{}", zz_moved_apex(21));
}
#[test]
fn zz_probe_3_moved_apex_control_lever_undecided() {
    panic!("PROBE-3\n{}", zz_moved_apex(22));
}
#[test]
fn zz_probe_3_moved_apex_control_floor_undecided() {
    panic!("PROBE-3\n{}", zz_moved_apex(23));
}

/// Claim 2: a net leaving the apex (stated) whose far end comes back to
/// within `δ` of the apex, unstated: the parts by that end are decided by
/// sign with no apex part's whole bound over them.
fn zz_far_end(mutant: u8) -> String {
    zz_mutant(mutant);
    let mut out = String::new();
    let zero = band().zero();
    let deltas = [
        0.0,
        1e-300,
        1e-30,
        1e-17,
        1e-16,
        1e-15,
        1e-13,
        0.01 * zero,
        0.1 * zero,
        0.5 * zero,
        zero,
        2.0 * zero,
        1e-6,
        1e-3,
    ];
    let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
    let mut total_past = 0;
    let stated = SingularEnds {
        start: true,
        end: false,
    };
    for delta in deltas {
        let (mut ok, mut refused, mut past, mut iok, mut split) = (0, 0, 0, 0, 0);
        let mut tight = 0.0_f64;
        for oblique in [false, true] {
            let s = cone(0.5_f64.atan(), oblique);
            let (o, e) = projected::chart_frame(&s).unwrap();
            let bases = [
                carrier(&s, Ends::Both, 1.0, 0.4, 0.7),
                net_on(&s, Ends::Both, (1.0, 0.4, 0.7), &[0.5], (1.0, 0.0)),
                net_on(&s, Ends::Both, (1.0, 0.4, 0.7), &[0.3, 0.7], (3.0, 0.0)),
            ];
            for (b, base) in bases.iter().enumerate() {
                for (d, dir) in [
                    e[0],
                    -e[0],
                    e[1],
                    -e[1],
                    e[2],
                    -e[2],
                    (e[0] + e[2]) * 0.7,
                    (e[1] + e[2]) * 0.7,
                ]
                .into_iter()
                .enumerate()
                {
                    let c = zz_moved(base, true, o + dir * delta);
                    let head = format!("δ {delta:e} dir {d} base {b} obl {oblique}");
                    let f = zz_f64(&c, &s, stated);
                    match &f {
                        Ok((p, envelope)) => {
                            ok += 1;
                            let (worst, t) = zz_miss(p, &c, &s, &[0.5]);
                            tight = tight.max(worst / envelope);
                            if !(worst <= *envelope) {
                                past += 1;
                                if total_past < 12 {
                                    out += &format!(
                                        "PAST {head}: miss {worst:e} at 1-t {:e} envelope {envelope:e}\n",
                                        1.0 - t
                                    );
                                }
                                total_past += 1;
                            }
                        }
                        Err(err) => {
                            refused += 1;
                            *kinds.entry(format!("f64: {err}")).or_default() += 1;
                        }
                    }
                    match zz_interval(&c, &s, stated) {
                        Ok(()) => iok += 1,
                        Err(err) => {
                            if f.is_ok() {
                                split += 1;
                            }
                            *kinds.entry(format!("Interval: {err}")).or_default() += 1;
                        }
                    }
                }
            }
        }
        out += &format!(
            "δ {delta:e} ({:.3} zeros): f64 ok {ok} refused {refused} past {past} worst miss/envelope {tight:.3e}; Interval ok {iok}; f64-ok-Interval-refused {split}\n",
            delta / zero
        );
    }
    out += &format!("mutant {mutant} TOTAL past {total_past}\n");
    for (k, n) in kinds {
        out += &format!("  {n:4} x {k}\n");
    }
    out
}

#[test]
fn zz_probe_4_far_end_near_the_axis() {
    panic!("PROBE-4\n{}", zz_far_end(0));
}
#[test]
fn zz_probe_4_far_end_near_the_axis_sector_undecided() {
    panic!("PROBE-4\n{}", zz_far_end(21));
}
#[test]
fn zz_probe_4_far_end_near_the_axis_lever_undecided() {
    panic!("PROBE-4\n{}", zz_far_end(22));
}
#[test]
fn zz_probe_4_far_end_near_the_axis_floor_undecided() {
    panic!("PROBE-4\n{}", zz_far_end(23));
}

/// The module's rows under each mutant: which go red.
#[test]
fn zz_probe_5_rows_under_mutants() {
    let rows: [(&str, fn()); 8] = [
        (
            "certify",
            a_net_ending_at_a_cones_apex_certifies_at_every_scalar,
        ),
        (
            "unstated",
            a_net_ending_at_a_cones_apex_with_no_end_stated_stops_at_the_apex,
        ),
        (
            "limit",
            the_image_at_an_apex_end_is_its_limit_along_the_edge,
        ),
        (
            "pole",
            the_pole_term_bounds_the_azimuths_move_off_the_carriers_radial,
        ),
        (
            "two-span",
            a_two_span_net_with_both_ends_on_the_apex_reads_each_span_at_its_shared_knot,
        ),
        (
            "apex-part",
            the_apex_parts_whole_bound_holds_its_sampled_miss,
        ),
        (
            "rate-box",
            an_apex_images_rate_box_refuses_through_the_singular_set_over_every_span,
        ),
        (
            "far-from-zero",
            an_apex_end_far_from_zero_cuts_distinctly_and_refuses_at_the_apex_parts_incidence,
        ),
    ];
    let mut out = String::new();
    std::panic::set_hook(Box::new(|_| {}));
    for m in [0_u8, 10, 11, 12, 13, 14, 15, 16, 21, 22, 23] {
        let mut red = Vec::new();
        for (name, row) in rows {
            zz_mutant(m);
            if std::panic::catch_unwind(row).is_err() {
                red.push(name);
            }
        }
        out += &format!("mutant {m}: red {red:?}\n");
    }
    zz_mutant(0);
    drop(std::panic::take_hook());
    panic!("PROBE-5\n{out}");
}

/// Claim 2: a net leaving the apex (stated) whose edge stops short of its
/// far apex end, inside the band of the axis there, with a control by
/// that end moved off the cone by `δ`: parts off the end span, in band,
/// decided by sign, bounded by the ordinary incidence and fidelity.
fn zz_window(mutant: u8) -> String {
    zz_mutant(mutant);
    let mut out = String::new();
    let z = band().zero();
    let add = [
        0.5,
        1.0 - 1e6 * z,
        1.0 - 1e3 * z,
        1.0 - 10.0 * z,
        1.0 - z,
        1.0 - 0.1 * z,
    ];
    let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
    let mut total_past = 0;
    let stated = SingularEnds {
        start: true,
        end: false,
    };
    for short in [300.0, 30.0, 3.0, 0.3] {
        let tend = 1.0 - short * z;
        for frac in [0.0, 0.01, 0.1, 0.3, 1.0, 3.0] {
            let delta = frac * z;
            let (mut ok, mut refused, mut past, mut iok, mut split) = (0, 0, 0, 0, 0);
            let (mut tight, mut most, mut least) = (0.0_f64, 0.0_f64, f64::INFINITY);
            for oblique in [false, true] {
                let s = cone(0.5_f64.atan(), oblique);
                let (_, e) = projected::chart_frame(&s).unwrap();
                let base = net_on(&s, Ends::Both, (1.0, 0.4, 0.7), &add, (1.0, 0.0));
                let Curve3::Nurbs(net) = &base else {
                    unreachable!("the carrier is a net")
                };
                let n = net.control().len() - 1;
                for back in [2, 3, 4] {
                    for (d, dir) in [e[0], e[1], e[2], -e[2]].into_iter().enumerate() {
                        let mut points = net.control().to_vec();
                        points[n - back] = points[n - back] + dir * delta;
                        let c = Curve3::Nurbs(Arc::new(
                            NurbsCurve3::new(
                                net.knot_values().clone(),
                                points,
                                net.weights().to_vec(),
                            )
                            .unwrap(),
                        ));
                        let head = format!(
                            "short {short} δ {frac}·zero back {back} dir {d} obl {oblique}"
                        );
                        let f = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            certified_over(
                                &c,
                                &s,
                                stated,
                                (0.0, tend),
                                |x| x,
                                Some(crate::FittedLane::<f64>::certified()),
                            )
                        }));
                        let f_ok = matches!(f, Ok(Ok(_)));
                        match f {
                            Err(_) => {
                                refused += 1;
                                *kinds.entry("f64: PANIC".to_owned()).or_default() += 1;
                            }
                            Ok(Err(err)) => {
                                refused += 1;
                                *kinds.entry(format!("f64: {}", zz_short(&err))).or_default() += 1;
                            }
                            Ok(Ok((image, cert))) => {
                                ok += 1;
                                let envelope = cert.certificate().limbs().1;
                                let p = Pcurve::Projected(Box::new(image));
                                let mut ts: Vec<f64> =
                                    (0..=200).map(|i| tend * f64::from(i) / 200.0).collect();
                                for i in 0..=400 {
                                    ts.push(tend - 2e6 * z * f64::from(i) / 400.0);
                                    ts.push(tend - 2e3 * z * f64::from(i) / 400.0);
                                    ts.push(tend - 40.0 * z * f64::from(i) / 400.0);
                                }
                                let mut worst = (0.0_f64, 0.0_f64);
                                for t in ts {
                                    if !(0.0..=tend).contains(&t) {
                                        continue;
                                    }
                                    let q = p.eval(t);
                                    let miss = s.eval(q.x, q.y).distance(c.eval(t));
                                    if !(miss <= worst.0) {
                                        worst = (miss, t);
                                    }
                                }
                                tight = tight.max(worst.0 / envelope);
                                most = most.max(worst.0);
                                least = least.min(envelope);
                                if !(worst.0 <= envelope) {
                                    past += 1;
                                    if total_past < 16 {
                                        out += &format!(
                                            "PAST {head}: miss {:e} at 1-t {:e} envelope {envelope:e}\n",
                                            worst.0,
                                            1.0 - worst.1
                                        );
                                    }
                                    total_past += 1;
                                }
                            }
                        }
                        let i = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            certified_over(
                                &c,
                                &s,
                                stated,
                                (0.0, tend),
                                Interval::from_f64,
                                Some(crate::FittedLane::<Interval>::certified()),
                            )
                        }));
                        match i {
                            Ok(Ok(_)) => iok += 1,
                            Ok(Err(err)) => {
                                if f_ok {
                                    split += 1;
                                }
                                *kinds
                                    .entry(format!("Interval: {}", zz_short(&err)))
                                    .or_default() += 1;
                            }
                            Err(_) => {
                                *kinds.entry("Interval: PANIC".to_owned()).or_default() += 1;
                            }
                        }
                    }
                }
            }
            out += &format!(
                "short {short} zeros, δ {frac} zeros: f64 ok {ok} refused {refused} past {past} worst miss/envelope {tight:.3e} (largest miss {most:e}, least envelope {least:e}); Interval ok {iok}; f64-ok-Interval-refused {split}\n"
            );
        }
    }
    out += &format!("mutant {mutant} zero {z:e} TOTAL past {total_past}\n");
    for (k, n) in kinds {
        out += &format!("  {n:4} x {k}\n");
    }
    out
}

#[test]
fn zz_probe_6_window_short_of_the_far_apex() {
    panic!("PROBE-6\n{}", zz_window(0));
}
#[test]
fn zz_probe_6_window_short_of_the_far_apex_sector_undecided() {
    panic!("PROBE-6\n{}", zz_window(21));
}
#[test]
fn zz_probe_6_window_short_of_the_far_apex_lever_undecided() {
    panic!("PROBE-6\n{}", zz_window(22));
}
#[test]
fn zz_probe_6_window_short_of_the_far_apex_floor_undecided() {
    panic!("PROBE-6\n{}", zz_window(23));
}

/// Probe 1 on the cut schedule before the fix pass's second commit.
#[test]
fn zz_probe_1_span_counts_on_the_earlier_schedule() {
    zz_mutant(40);
    zz_probe_1_span_counts();
}
