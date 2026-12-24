//! **A net on a sphere that ends at its pole** (`projected`'s module docs,
//! "An end on the pole"): a spline carrier that leaves a pole, arrives at
//! it, or both, with those ends stated, images on the sphere's chart and
//! certifies, at `f64` and at `Interval`, and at every ε of the run. The
//! carriers are the circle a plane through the pole cuts, tilted off the
//! axis, held exactly as rational quadratic quarters: neither a meridian
//! nor a parallel, so the azimuth turns all along it, and by half a turn
//! over the whole circle.

use geom_core::Interval;

use super::harmonic_sup_rows::band;
use super::*;

const RADIUS: f64 = 0.7;

/// A sphere of radius [`RADIUS`], at rest or turned off every axis and
/// moved.
fn sphere(oblique: bool) -> Surface<f64> {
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
    Surface::Sphere {
        frame,
        radius: geom::Radius::fixture(RADIUS, geom_core::Tol::witness()),
    }
}

/// Which quarters of the circle a carrier runs, and so which of its ends
/// are on the pole.
#[derive(Clone, Copy, Debug)]
enum Run {
    Whole,
    Leaving,
    Arriving,
}

impl Run {
    fn stated(self) -> SingularEnds {
        SingularEnds {
            start: !matches!(self, Self::Arriving),
            end: !matches!(self, Self::Leaving),
        }
    }

    fn quarters(self) -> core::ops::Range<u32> {
        match self {
            Self::Whole => 0..4,
            Self::Leaving => 0..2,
            Self::Arriving => 2..4,
        }
    }
}

/// The run of the circle through the pole `σ·e₂` whose plane's normal
/// leans by `lean` off the chart's `e₀`: with `n̂ = (cos lean, 0, σ·sin
/// lean)` the centre is `σ·r·sin lean·n̂`, the pole's own foot on the
/// normal, and the radius `r·cos lean`. Over `[0, 1]`, a knot a quarter.
fn carrier(surface: &Surface<f64>, run: Run, sigma: f64, lean: f64) -> Curve3<f64> {
    let (o, e) = projected::chart_frame(surface).unwrap();
    let (s, c) = lean.sin_cos();
    let normal = e[0] * c + e[2] * (sigma * s);
    let pole = o + e[2] * (sigma * RADIUS);
    let centre = o + normal * (RADIUS * s);
    let (a, b) = (pole - centre, normal.cross(pole - centre));
    // The quarter points and, between them, their tangents' meetings.
    let at = |k: u32| match k % 4 {
        0 => a,
        1 => b,
        2 => -a,
        _ => -b,
    };
    let quarters = run.quarters();
    let spans = quarters.len();
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for k in quarters.clone() {
        points.push(centre + at(k));
        points.push(centre + at(k) + at(k + 1));
        weights.extend([1.0, core::f64::consts::FRAC_1_SQRT_2]);
    }
    points.push(centre + at(quarters.end));
    weights.push(1.0);
    // The pole's control is the pole, bit for bit.
    if run.stated().start {
        points[0] = pole;
    }
    if run.stated().end {
        *points.last_mut().unwrap() = pole;
    }
    let mut knots = vec![0.0; 3];
    for k in 1..spans {
        #[allow(clippy::cast_precision_loss)]
        let k = k as f64 / spans as f64;
        knots.extend([k, k]);
    }
    knots.extend([1.0; 3]);
    let net = NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), points, weights).unwrap();
    // A first span as short as a march's.
    let ends = [1e-6, 1e-3, 1.0 - 1e-3, 1.0 - 1e-6];
    Curve3::Nurbs(Arc::new(net.refine_knots(&ends).unwrap()))
}

fn cases() -> Vec<(String, Curve3<f64>, Surface<f64>, Run)> {
    let mut out = Vec::new();
    for oblique in [false, true] {
        let s = sphere(oblique);
        for run in [Run::Whole, Run::Leaving, Run::Arriving] {
            for sigma in [1.0, -1.0] {
                for lean in [0.3, 1.1] {
                    out.push((
                        format!("{run:?}, pole {sigma}, lean {lean}, turned {oblique}"),
                        carrier(&s, run, sigma, lean),
                        s.clone(),
                        run,
                    ));
                }
            }
        }
    }
    out
}

fn certified<T: Decide>(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    ends: SingularEnds,
    at: impl Fn(f64) -> T + Copy,
    lane: Option<impl crate::FittedLaneOf<T>>,
) -> Result<(Pcurve<T>, PcurveCache<T>), PcurveCertifyError> {
    let (c, s) = (
        carrier.fixture_at(geom_core::lift::Stated(at)),
        surface.fixture_at(geom_core::lift::Stated(&at)),
    );
    let (t0, t1) = (at(0.0), at(1.0));
    let Pcurve::Projected(image) = chart_pcurve_over_ends(&c, t0, t1, ends, &s, band())? else {
        panic!("a net's image on a sphere is the projected one")
    };
    let cert = PcurveCache::certify_projected((*image).clone(), t0, t1, &c, &s, band(), lane)?;
    Ok((Pcurve::Projected(image), cert))
}

fn at_f64(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    run: Run,
) -> Result<(Pcurve<f64>, PcurveCache<f64>), PcurveCertifyError> {
    let lane = Some(crate::FittedLane::<f64>::certified());
    certified(carrier, surface, run.stated(), |x| x, lane)
}

/// The largest `|S(P(t)) − C(t)|` at samples graded toward both ends.
fn sampled_miss(pcurve: &Pcurve<f64>, c: &Curve3<f64>, s: &Surface<f64>) -> f64 {
    (0..=400)
        .map(|k| 0.5_f64.powf(f64::from(k) / 8.0))
        .flat_map(|h| [h, 1.0 - h])
        .chain([0.0, 1.0])
        .map(|t| {
            let p = pcurve.eval(t);
            s.eval(p.x, p.y).distance(c.eval(t))
        })
        .fold(0.0, f64::max)
}

/// **A net ending at a sphere's pole images and certifies at every
/// scalar, and stands within its envelope up to the pole; with no end
/// stated it stops there.** Red if the sphere's nets lose the reduced
/// radial, or read it with no end stated.
#[test]
fn a_net_ending_at_a_spheres_pole_certifies_at_every_scalar() {
    for (name, c, s, run) in cases() {
        let (pcurve, cert) =
            at_f64(&c, &s, run).unwrap_or_else(|e| panic!("{name}: certifies at f64, got {e:?}"));
        let read = pcurve.projected().map(ProjectedImage::apex);
        assert_eq!(read, Some(run.stated()), "{name}: reads its stated ends");
        let (miss, envelope) = (sampled_miss(&pcurve, &c, &s), cert.certificate().limbs().1);
        assert!(miss <= envelope, "{name}: {miss:e} past {envelope:e}");
        let lane = Some(crate::FittedLane::<Interval>::certified());
        certified(&c, &s, run.stated(), Interval::from_f64, lane)
            .unwrap_or_else(|e| panic!("{name}: certifies at Interval, got {e:?}"));
        let unstated = chart_pcurve_over(&c, 0.0, 1.0, &s, band());
        assert!(
            matches!(
                unstated,
                Err(PcurveCertifyError::NoGeneralLane {
                    gap: LaneGap::Pose { .. },
                    ..
                } | PcurveCertifyError::Escalated {
                    check: PcurveCheck::GeneralLane,
                    ..
                })
            ),
            "{name}: with no end stated stops at the pole, got {unstated:?}"
        );
    }
}

/// **At the pole the image's azimuth is the edge's limit there**: the
/// carrier's tangent's leaving it, reversed arriving.
#[test]
fn the_image_at_a_pole_end_is_its_limit_along_the_edge() {
    for (name, c, s, run) in cases() {
        let (pcurve, _) = at_f64(&c, &s, run).unwrap();
        let (_, e) = projected::chart_frame(&s).unwrap();
        for (t, sign, on) in [
            (0.0, 1.0, run.stated().start),
            (1.0, -1.0, run.stated().end),
        ] {
            if !on {
                continue;
            }
            let d = c.ders1(t).1 * sign;
            let p = pcurve.eval(t);
            let off = (p.x - d.dot(e[1]).atan2(d.dot(e[0]))).rem_euclid(core::f64::consts::TAU);
            let off = off.min(core::f64::consts::TAU - off);
            assert!(off < 1e-9, "{name} at {t}: u is {off:e} off the tangent's");
            let v = p.y.abs() - core::f64::consts::FRAC_PI_2;
            assert!(v.abs() < 1e-7, "{name} at {t}: v is {v:e} off the pole's");
        }
    }
}

/// **The pole term pays for an end off the pole.** The end control moved
/// off the axis along the sphere by `δ`, a tenth of the band's zero, across
/// the edge: the azimuth reads `G`, which drops that control, so the image
/// stands off the carrier by about `δ` and the envelope is at least what is
/// sampled. Red if the pole term goes: no other term sees the move, which
/// is along the sphere.
#[test]
fn the_pole_term_pays_for_an_end_off_the_pole() {
    let s = sphere(true);
    let (_, e) = projected::chart_frame(&s).unwrap();
    let delta = 0.1 * band().zero();
    for run in [Run::Leaving, Run::Arriving] {
        let Curve3::Nurbs(net) = carrier(&s, run, 1.0, 0.3) else {
            unreachable!("the carrier is a net")
        };
        let mut points = net.control().to_vec();
        let end = if run.stated().start {
            0
        } else {
            points.len() - 1
        };
        points[end] = points[end] + e[0] * delta;
        let moved =
            NurbsCurve3::new(net.knot_values().clone(), points, net.weights().to_vec()).unwrap();
        let c = Curve3::Nurbs(Arc::new(moved));
        let (pcurve, cert) =
            at_f64(&c, &s, run).unwrap_or_else(|e| panic!("{run:?}: certifies, got {e:?}"));
        let miss = sampled_miss(&pcurve, &c, &s);
        let envelope = cert.certificate().limbs().1;
        assert!(miss > 0.1 * delta, "{run:?}: the move is there: {miss:e}");
        assert!(miss <= envelope, "{run:?}: {miss:e} past {envelope:e}");
        assert!(
            envelope < 4.0 * delta,
            "{run:?}: {envelope:e} for {delta:e}"
        );
    }
}

/// **The speed bound holds up to the pole**, over the whole edge and over
/// spans that end there, however short: at least each sampled difference
/// quotient on both channels, and within ten times the largest. Red if an
/// end span's azimuth is read over the distance from the axis, which is
/// zero there, or its rate is read off another span's.
#[test]
fn a_pole_ended_nets_speed_bound_holds_up_to_the_pole() {
    for (name, c, s, run) in cases() {
        let (pcurve, _) = at_f64(&c, &s, run).unwrap();
        for (a, b) in [
            (0.0, 1.0),
            (0.0, 0.5),
            (0.5, 1.0),
            (0.0, 5e-7),
            (0.0, 1e-4),
            (1.0 - 1e-4, 1.0),
        ] {
            let what = format!("{name} over [{a}, {b}]");
            let (u, v) = pcurve
                .speed_bound(a, b)
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let n = 400;
            let step = (b - a) / f64::from(n);
            let (mut most_u, mut most_v) = (0.0_f64, 0.0_f64);
            for k in 0..n {
                let (p, q) = (
                    pcurve.eval(a + step * f64::from(k)),
                    pcurve.eval(a + step * f64::from(k + 1)),
                );
                most_u = most_u.max((q.x - p.x).abs() / step);
                most_v = most_v.max((q.y - p.y).abs() / step);
            }
            // The quotient's own rounding over a step.
            let round = 1e-7 + 1e-15 / step;
            assert!(
                most_u <= u * (1.0 + 1e-9) + round,
                "{what}: {most_u} past {u}"
            );
            // The latitude is an arctangent of a distance that falls to
            // its rounding at the pole.
            if b - a > 1e-3 {
                assert!(
                    most_v <= v * (1.0 + 1e-6) + 1e-3,
                    "{what}: {most_v} past {v}"
                );
            }
            assert!(u <= 10.0 * most_u + round, "{what}: {u} for {most_u}");
        }
    }
}
