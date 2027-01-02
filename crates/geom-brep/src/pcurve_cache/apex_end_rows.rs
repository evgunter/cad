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
//! apex guard dropped, the apex cuts let collapse onto the span's end,
//! and the sector, a lever or a radial floor forced positive on an image
//! with an apex end.

use geom_core::Interval;
use geom_core::test_support::RawEnds as _;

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
    Surface::Cone(geom::Cone::at_apex(
        frame,
        geom::ConeSlope::fixture_half_angle(alpha),
    ))
}

/// `s`, held at its apex, held `0.6` up its axis instead: the same cone at
/// its circle there.
pub(super) fn at_a_circle(s: &Surface<f64>) -> Surface<f64> {
    let cone = s.cone().unwrap();
    let (frame, up) = (cone.apex_frame(), 0.6);
    Surface::Cone(geom::Cone::at_circle(
        frame.with_origin(frame.origin() + frame.axis() * up),
        geom::Radius::fixture(up * cone.slope().get(), geom_core::Tol::witness()),
        cone.slope(),
    ))
}

/// A cone's apex and its frame's axes.
fn apex_axes(s: &Surface<f64>) -> (Point3<f64>, [Vec3<f64>; 3]) {
    let frame = s.cone().unwrap().apex_frame();
    (frame.origin(), [frame.u_ref(), frame.v_ref(), frame.axis()])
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
    let Surface::Cone(cone) = *surface else {
        unreachable!("the rows' chart is a cone")
    };
    let (sa, ca) = cone.slope().sin_cos();
    let (o, e) = apex_axes(surface);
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
/// tangent at the apex stands at its coordinates' rounding. Each is read
/// on the cone held at its apex and on it held at a circle.
fn cases() -> Vec<(String, Curve3<f64>, Surface<f64>, Ends)> {
    let mut out = Vec::new();
    for oblique in [false, true] {
        for alpha in [0.5_f64.atan(), 0.3, 1.1] {
            let at_apex = cone(alpha, oblique);
            for (hold, s) in [("circle", at_a_circle(&at_apex)), ("apex", at_apex)] {
                for ends in [Ends::Both, Ends::Leaving, Ends::Arriving] {
                    for sigma in [1.0, -1.0] {
                        for (phi, scale) in [(0.4, 0.7), (2.9, 0.7), (2.9, 2000.0 * band().zero())]
                        {
                            out.push((
                                format!(
                                    "{ends:?}, σ {sigma}, φ₀ {phi}, scale {scale:e}, \
                                     α {alpha:.3}, {}, held at its {hold}",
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
    }
    out
}

/// The image of `carrier` over its domain `[0, 1]` with `ends` stated,
/// and its certificate's envelope, at the scalar `T`, read through `lane`
/// (the fitted door at `T`, `Some(FittedLane::certified())`).
pub(super) fn certified<T: Decide>(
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
        panic!("a net's image on a cone or a sphere is the projected one")
    };
    let cert = PcurveCache::certify_projected((*image).clone(), t0, t1, &c, &s, band(), lane)?;
    Ok((*image, cert))
}

/// **A net ending at a cone's apex images and certifies, at every
/// scalar.** Leaving the apex, arriving at it, or both, on either nappe,
/// at two azimuths, on cones of three half-angles at rest and turned off
/// every axis with the apex moved: the image reads the stated ends
/// (`ProjectedImage::net_singular_ends`) and certifies against the cone alone, at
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
            image.net_singular_ends(),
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
/// the chart's degenerate edge: the slant from the apex is zero there, where
/// `S(u, v)` is the apex whatever `u`, and `u` is the azimuth of the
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
        let Surface::Cone(cone) = s else {
            unreachable!("the rows' chart is a cone")
        };
        for (at, leaving, on) in [(0.0, true, stated.start), (1.0, false, stated.end)] {
            if !on {
                continue;
            }
            let p = pcurve.eval(at);
            assert!(
                cone.slant_from_apex(p.y).abs() < 1e-12,
                "{name} at {at}: the slant is zero, got {}",
                cone.slant_from_apex(p.y)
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
            // The tangent is read off a control about `10⁻⁶` m from the apex,
            // which from a circle is rounded at the circle's distance.
            let rounding = if cone.radius() > 0.0 { 1e-8 } else { 1e-9 };
            // The small carrier's tangent is at its coordinates' rounding.
            assert!(
                d.norm() < 1e-3 || off < rounding,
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
                cone.apex().distance(s.eval(p.x, p.y)) < 1e-12,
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
/// the pole term goes, or reads the apex control's radial part as zero),
/// and check 4's fidelity is charged it.
#[test]
fn the_pole_term_bounds_the_azimuths_move_off_the_carriers_radial() {
    let at_apex = cone(0.5_f64.atan(), true);
    for s in [at_a_circle(&at_apex), at_apex] {
        let at = Interval::from_f64;
        let si = s.fixture_at(geom_core::lift::Stated(&at));
        let base = carrier(&s, Ends::Leaving, 1.0, 0.4, 0.7);
        let Curve3::Nurbs(net) = &base else {
            unreachable!("the carrier is a net")
        };
        let (o, e) = apex_axes(&s);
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
            panic!("a net's image on a cone or a sphere is the projected one")
        };
        let twin = si.clone();
        let (ot, et) = projected::chart_frame(&twin).unwrap();
        let Curve3::Nurbs(cn) = &ci else {
            unreachable!("the carrier is a net")
        };
        let twin_net = projected::framed_net(cn, ot, &et);
        let hull = projected_hull_lane(
            (&image, (0, image.pieces() - 1)),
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
        let (terms, _) = projected::projected_envelope(
            &image,
            at(0.0),
            at(1.0),
            &image.chart_box(at(0.0), at(1.0)),
            &ci,
            &twin,
            band(),
            Some(crate::FittedLane::certified()),
            Parts::Each(projected::INCIDENCE_CUTS),
        )
        .unwrap();
        let fidelity = terms.0[EnvelopeTerm::Fidelity.slot()].hi();
        assert!(
            pole > 0.0 && fidelity >= pole,
            "the envelope's fidelity {fidelity:e} is charged the pole term {pole:e}"
        );
        let Surface::Cone(cone) = s else {
            unreachable!("the rows' chart is a cone")
        };
        let (sa, ca) = cone.slope().sin_cos();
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
}

/// **A two-span net with both ends on the apex reads each span at its
/// shared knot.** The carrier with both ends on the apex refined at one
/// knot (`0.5` or `0.25`), polynomial and rational (weights `3ⁱ`), on a
/// cone at rest and turned off every axis with its apex moved: its first
/// span leaves the apex and its last arrives, so the knot they share is
/// the far end of each, where `G` points along the carrier's own radial
/// (`NetEnds::of`). The image certifies at `f64` and at `Interval`, its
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
    let at_apex = cone(0.5_f64.atan(), true);
    for s in [at_a_circle(&at_apex), at_apex] {
        let at = Interval::from_f64;
        let si = s.fixture_at(geom_core::lift::Stated(&at));
        let base = carrier(&s, Ends::Leaving, 1.0, 0.4, 0.7);
        let Curve3::Nurbs(net) = &base else {
            unreachable!("the carrier is a net")
        };
        let (o, e) = apex_axes(&s);
        let delta = 0.1 * band().zero();
        for (along, off) in [("the radial", e[0]), ("the axis", e[2])] {
            let mut points = net.control().to_vec();
            points[0] = o + off * delta;
            let moved = NurbsCurve3::new(net.knot_values().clone(), points, net.weights().to_vec())
                .unwrap();
            let c = Curve3::Nurbs(Arc::new(moved));
            let ci = c.fixture_at(geom_core::lift::Stated(at));
            let stated = Ends::Leaving.stated();
            let Pcurve::Projected(image) =
                chart_pcurve_over_ends(&ci, at(0.0), at(1.0), stated, &si, band()).unwrap()
            else {
                panic!("a net's image on a cone or a sphere is the projected one")
            };
            let twin = si.clone();
            let (ot, et) = projected::chart_frame(&twin).unwrap();
            let Curve3::Nurbs(cn) = &ci else {
                unreachable!("the carrier is a net")
            };
            let twin_net = projected::framed_net(cn, ot, &et);
            let hull = projected_hull_lane(
                (&image, (0, image.pieces() - 1)),
                &twin_net,
                &twin,
                Parts::Each(projected::INCIDENCE_CUTS),
                &projected::apex_cuts_for_rows(&image, &twin_net, band()),
            )
            .unwrap();
            let FramedCarrier::Net(stored) = image.carrier() else {
                unreachable!("the image's carrier is a net")
            };
            let bound = projected::apex_read_for_rows(
                &image,
                stored,
                &hull,
                (at(0.0), at(1.0)),
                &twin,
                band(),
            )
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
                panic!("a net's image on a cone or a sphere is the projected one")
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
            panic!("a net's image on a cone or a sphere is the projected one")
        };
        let twin = s.clone();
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

/// **An apex image's sign decisions refuse a bound that is not
/// positive.** The leaving net on the turned cone, imaged and its hull
/// walked as check 4 walks it; then one bound of that hull set by hand
/// at a time, each read under the image's own reading (by sign,
/// `ProjectedImage::positivity`):
///
/// - a piece's sector, its `x′` lower end set to zero, is undecided at
///   the piece (`hull_sector`), a lower bound showing no more, where
///   `1e-300` passes by sign and not in metres;
/// - the first part off the apex, its `z` floor set to `−1` (a part
///   reaching the other nappe), leaves its lever undecided at the part
///   (`apex_reading`'s parts off the apex);
/// - the same part, its radial floor set just below zero (`−1e-15`, a
///   bound past the axis, the lever still positive on its `z` floor),
///   leaves its Lipschitz floor undecided at the fidelity term.
///
/// Each is a lower bound, so one that is not positive shows no miss.
///
/// Set by hand because no carrier reaches any of them alone through the
/// certifier: the derivation decides the sector over the same pieces
/// first (the image does not derive), and a part off the apex whose
/// sector holds has a radial floor at least its `x′` lower end, so its
/// lever and its floor less the stored net's rounding gap from its twin
/// stay positive (PR 9745's confirming review, finding 2). Red if any
/// of the three is forced positive on an image with an apex end
/// (mutants `sector-forced`, `lever-forced`, `floor-forced`).
#[test]
fn an_apex_images_sign_decisions_refuse_a_bound_not_positive() {
    let s = cone(0.5_f64.atan(), true);
    let at = Interval::from_f64;
    let si = s.fixture_at(geom_core::lift::Stated(&at));
    let c = carrier(&s, Ends::Leaving, 1.0, 0.4, 0.7);
    let ci = c.fixture_at(geom_core::lift::Stated(at));
    let stated = Ends::Leaving.stated();
    let Pcurve::Projected(image) =
        chart_pcurve_over_ends(&ci, at(0.0), at(1.0), stated, &si, band()).unwrap()
    else {
        panic!("a net's image on a cone or a sphere is the projected one")
    };
    assert_eq!(image.positivity(), projected::Positivity::Sign);
    let twin = si.clone();
    let (ot, et) = projected::chart_frame(&twin).unwrap();
    let Curve3::Nurbs(cn) = &ci else {
        unreachable!("the carrier is a net")
    };
    let twin_net = projected::framed_net(cn, ot, &et);
    let hull = projected_hull_lane(
        (&image, (0, image.pieces() - 1)),
        &twin_net,
        &twin,
        Parts::Each(projected::INCIDENCE_CUTS),
        &projected::apex_cuts_for_rows(&image, &twin_net, band()),
    )
    .unwrap();
    let FramedCarrier::Net(stored) = image.carrier() else {
        unreachable!("the image's carrier is a net")
    };
    let read = |hull: &projected::ProjectedHull| {
        projected::apex_read_for_rows(&image, stored, hull, (at(0.0), at(1.0)), &twin, band())
            .map(|_| ())
    };
    assert!(read(&hull).is_ok(), "the hull as walked reads");
    // The sector, on the piece at the apex.
    let sector = |x_lo: f64, reading| {
        let piece = projected::PieceHull {
            x_lo,
            ..hull.pieces[0]
        };
        projected::hull_sector::<Interval>(&piece, 0, image.chart(), reading, band())
    };
    assert!(
        matches!(
            sector(0.0, image.positivity()),
            Err(PcurveCertifyError::Escalated {
                check: PcurveCheck::Sector,
                sample: 0,
                cause,
            }) if !cause.margin.is_invalid()
        ),
        "a zero sector bound is undecided by sign, got {:?}",
        sector(0.0, image.positivity())
    );
    assert!(
        sector(1e-300, image.positivity()).is_ok(),
        "a positive one passes by sign"
    );
    assert!(
        sector(1e-300, projected::Positivity::Metres).is_err(),
        "and refuses in metres"
    );
    // The first part off the apex.
    let j = hull
        .spans
        .iter()
        .position(|part| part.range.0 > 0.0)
        .unwrap();
    let with = |set: &dyn Fn(&mut projected::SpanHull)| {
        let mut h = hull.clone();
        set(&mut h.spans[j]);
        read(&h)
    };
    let lever = with(&|part| part.z.0 = -1.0);
    assert!(
        matches!(
            lever,
            Err(PcurveCertifyError::Escalated {
                check: PcurveCheck::Sector,
                cause,
                ..
            }) if !cause.margin.is_invalid()
        ),
        "a part reaching the other nappe leaves its lever undecided by sign, got {lever:?}"
    );
    let floor = with(&|part| part.rho_lo = -1e-15);
    assert!(
        matches!(
            floor,
            Err(PcurveCertifyError::Escalated {
                check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::Fidelity),
                cause,
                ..
            }) if !cause.margin.is_invalid()
        ),
        "a part reaching the axis leaves its floor undecided by sign, got {floor:?}"
    );
}
