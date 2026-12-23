//! The projected image's lemma, swept (`pcurve_cache::projected`'s
//! module docs): on every analytic chart, a carrier exactly on the chart
//! images exactly, to rounding, at `f64` and at `Interval`; `S(ψ(ξ))` is
//! the chart's nearest point to `ξ`; and the envelope's terms dominate
//! the true sup of `|S(P(t)) − C(t)|` with each term load-bearing in a
//! row where only its own respect is moved. The sector condition and the
//! cone's lever refuse typed rather than bound.

use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::tolerance::Tol;
use geom_core::{Bounds, Interval, Point3, Real, Vec3};
use test_utils::fuzz;

use super::super::projected::{
    FramedCarrier, SectorChannel, check_4_terms, project, projected_envelope,
};
use super::super::{EnvelopeTerm, Pcurve, PcurveCache, PcurveCertifyError, PcurveCheck};
use super::{band, frame, unit};
use crate::FittedLaneOf;

/// The five charts, in a random pose.
#[derive(Clone, Copy, Debug)]
enum Chart {
    Plane,
    Cylinder,
    Cone,
    Sphere,
    Torus,
}

const CHARTS: [Chart; 5] = [
    Chart::Plane,
    Chart::Cylinder,
    Chart::Cone,
    Chart::Sphere,
    Chart::Torus,
];

fn surface(chart: Chart, s: &mut fuzz::Rng) -> Surface<f64> {
    let (axis, u_ref) = frame(s);
    let o = Point3::new(s.range(-2.0, 2.0), s.range(-2.0, 2.0), s.range(-2.0, 2.0));
    match chart {
        Chart::Plane => Surface::Plane {
            frame: geom::Frame::new(o, axis, u_ref),
        },
        Chart::Cylinder => Surface::Cylinder {
            frame: geom::Frame::new(o, axis, u_ref),
            radius: geom::Radius::fixture(s.range(0.3, 2.0), geom_core::Tol::witness()),
        },
        Chart::Cone => Surface::Cone {
            frame: geom::Frame::new(o, axis, u_ref),
            half_angle: geom::HalfAngle::fixture(s.range(0.2, 1.3)),
        },
        Chart::Sphere => Surface::Sphere {
            frame: geom::Frame::new(o, axis, u_ref),
            radius: geom::Radius::fixture(s.range(0.3, 2.0), geom_core::Tol::witness()),
        },
        Chart::Torus => {
            let major = s.range(0.8, 2.0);
            Surface::Torus {
                frame: geom::Frame::new(o, axis, u_ref),
                ring: geom::RingTorus::fixture(
                    major,
                    major * s.range(0.15, 0.7),
                    geom_core::Tol::witness(),
                ),
            }
        }
    }
}

/// The rational quadratic arc of the circle `c + r·(cos θ·e₁ + sin θ·e₂)`
/// over `[a, a + span]`, `span ≤ 2π/3`, on the parameter `[0, 1]`.
fn arc(c: Point3<f64>, e1: Vec3<f64>, e2: Vec3<f64>, r: f64, a: f64, span: f64) -> Curve3<f64> {
    let at = |th: f64| c + (e1 * th.cos() + e2 * th.sin()) * r;
    let h = 0.5 * span;
    let mid = c + (e1 * (a + h).cos() + e2 * (a + h).sin()) * (r / h.cos());
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![at(a), mid, at(a + span)],
            vec![1.0, h.cos(), 1.0],
        )
        .unwrap(),
    ))
}

fn segment(p: Point3<f64>, q: Point3<f64>) -> Curve3<f64> {
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![p, q],
            vec![1.0, 1.0],
        )
        .unwrap(),
    ))
}

fn rad(axis: Vec3<f64>, u_ref: Vec3<f64>, u: f64) -> Vec3<f64> {
    u_ref * u.cos() + axis.cross(u_ref) * u.sin()
}

/// A spline carrier exactly on `surf` (a rational arc of one of its
/// circles, a segment of one of its lines, or a planar cubic).
fn on_chart(surf: &Surface<f64>, s: &mut fuzz::Rng) -> Curve3<f64> {
    let span = s.range(0.3, 2.0);
    let a = s.range(0.0, TAU);
    match *surf {
        Surface::Plane { frame } => {
            let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            let v_ref = normal.cross(u_ref);
            // Monotone in `u`, so the net's speed bound is positive.
            let ctl: Vec<Point3<f64>> = (0..4)
                .map(|i| {
                    origin
                        + u_ref * (f64::from(i) * 0.6 + s.range(-0.1, 0.1))
                        + v_ref * s.range(-0.5, 0.5)
                })
                .collect();
            Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(
                    KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
                    ctl,
                    vec![1.0, s.range(0.8, 1.25), s.range(0.8, 1.25), 1.0],
                )
                .unwrap(),
            ))
        }
        Surface::Cylinder { frame, radius } => {
            let (origin, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            let h = s.range(-1.0, 1.0);
            if s.below(2) == 0 {
                arc(
                    origin + axis * h,
                    u_ref,
                    axis.cross(u_ref),
                    radius.get(),
                    a,
                    span,
                )
            } else {
                let p = origin + rad(axis, u_ref, a) * radius.get();
                segment(p + axis * h, p + axis * (h + span))
            }
        }
        Surface::Cone { frame, half_angle } => {
            let (apex, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            let sign = if s.below(2) == 0 { 1.0 } else { -1.0 };
            let v = sign * s.range(0.4, 2.0);
            if s.below(2) == 0 {
                let (sa, ca) = half_angle.sin_cos();
                arc(
                    apex + axis * (v * ca),
                    u_ref,
                    axis.cross(u_ref),
                    v.abs() * sa,
                    a,
                    span,
                )
            } else {
                let g = |w: f64| {
                    apex + (axis * half_angle.cos() + rad(axis, u_ref, a) * half_angle.sin()) * w
                };
                segment(g(v), g(v + sign * span))
            }
        }
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            let n = unit(s);
            let d = radius.get() * s.range(-0.8, 0.8);
            let e1 = n.cross(unit(s)).normalize();
            arc(
                center + n * d,
                e1,
                n.cross(e1),
                (radius.get() * radius.get() - d * d).sqrt(),
                a,
                span,
            )
        }
        Surface::Torus { frame, ring } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            if s.below(2) == 0 {
                let v = s.range(0.0, TAU);
                arc(
                    center + axis * (minor_radius * v.sin()),
                    u_ref,
                    axis.cross(u_ref),
                    major_radius + minor_radius * v.cos(),
                    a,
                    span,
                )
            } else {
                let r = rad(axis, u_ref, s.range(0.0, TAU));
                arc(center + r * major_radius, r, axis, minor_radius, a, span)
            }
        }
        Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => {
            unreachable!("the projected lane's charts only")
        }
    }
}

/// A circle on `sphere` that is neither a parallel nor a meridian, with
/// an arc of it.
fn general_circle(sphere: &Surface<f64>, s: &mut fuzz::Rng) -> (Curve3<f64>, f64, f64) {
    let Surface::Sphere {
        frame: carrier_frame,
        radius,
        ..
    } = *sphere
    else {
        unreachable!()
    };
    let center = carrier_frame.origin();
    let n = unit(s);
    let d = radius.get() * s.range(-0.8, 0.8);
    let u_ref = n.cross(unit(s)).normalize();
    let t0 = s.range(-TAU, TAU);
    (
        Curve3::circle(
            center + n * d,
            n,
            geom_core::Size::fixture((radius.get() * radius.get() - d * d).sqrt()),
            u_ref,
        ),
        t0,
        t0 + s.range(0.3, 4.0),
    )
}

fn domain(c: &Curve3<f64>) -> (f64, f64) {
    match c {
        Curve3::Nurbs(n) => n.domain(),
        _ => unreachable!(),
    }
}

/// The densely sampled `max |S(P(t)) − C(t)|`.
fn sampled(p: &Pcurve<f64>, c: &Curve3<f64>, surf: &Surface<f64>, t0: f64, t1: f64) -> f64 {
    super::super::harmonic_sup_rows::sampled_residual(p, (t0, t1), c, surf, 256)
}

/// The smallest distance of the carrier from the chart's singular set
/// (a sphere's poles' axis, the cone's axis), sampled — what makes a
/// sector refusal honest rather than a counterexample.
fn axis_clearance(c: &Curve3<f64>, surf: &Surface<f64>, t0: f64, t1: f64) -> f64 {
    let (o, axis) = match *surf {
        Surface::Sphere { frame, .. } => {
            let (center, axis) = (frame.origin(), frame.axis());
            (center, axis)
        }
        Surface::Cone { frame, .. } => {
            let (apex, axis) = (frame.origin(), frame.axis());
            (apex, axis)
        }
        _ => return f64::INFINITY,
    };
    (0..=256)
        .map(|i| {
            let w = c.eval(t0 + (t1 - t0) * f64::from(i) / 256.0) - o;
            (w - axis * w.dot(axis)).norm()
        })
        .fold(f64::INFINITY, f64::min)
}

fn lift(c: &Curve3<f64>) -> Curve3<Interval> {
    c.fixture_at(geom_core::lift::Embed)
}

/// **Exactness**: on each chart, random poses and carriers on the chart
/// — splines on all five, general circles on the sphere — image to
/// rounding and certify with a rounding-sized envelope, at `f64` and at
/// `Interval`. A counterexample search.
///
/// At ε 1e-12 a draw's `Interval` certificate may escalate
/// `pcurve_envelope` with its margin in `(1.0e-12, 2.0e-12]` (a ceiling
/// across seeds). Cause: polar, a stored frame read as its polar
/// enclosure (decision 1, #7131): mutant A alone certifies every such
/// draw. The bracket cause no longer reaches this sweep: under mutant
/// F1X alone each of the 16 escalating seeds found in a 2,700-seed scan
/// (2026-12-19, PR 9446) still escalates. F1X's own rows are
/// `RigidMotion`'s bracket-squaring rows in `geom-core`. Such a draw is
/// counted, not certified; any other refusal is a failure.
/// [`a_carrier_on_its_chart_pinned_where_the_frame_cost_refuses`]
/// replays the seed that draws one.
#[test]
fn a_carrier_on_its_chart_images_exactly_at_f64_and_interval() {
    exactness_sweep(fuzz::start("projected_exactness"));
}

/// The seed at which [`a_carrier_on_its_chart_images_exactly_at_f64_and_interval`]
/// drew a torus spline whose `Interval` certificate escalates at ε 1e-12.
const EXACTNESS_FRAME_COST_SEED: u64 = 0xbb3d_a7f6_656d_a9e2;

/// **The exactness sweep at the seed that draws the frame cost**: at
/// ε 1e-12 at least one draw's `Interval` certificate escalates
/// `pcurve_envelope` in `(1.0e-12, 2.0e-12]`. Cause: polar, a stored
/// frame read as its polar enclosure (decision 1, #7131): mutant A alone
/// certifies every draw and turns this pin red; under mutant F1X alone
/// the draw still escalates (measured 2026-12-19, PR 9446). At ε 1e-9
/// and 1e-6 every draw certifies.
#[test]
fn a_carrier_on_its_chart_pinned_where_the_frame_cost_refuses() {
    let escalated = exactness_sweep(fuzz::pinned_sweep(
        "projected_exactness",
        EXACTNESS_FRAME_COST_SEED,
    ));
    assert!(
        !super::super::frame_cost::at_the_least_band() || escalated > 0,
        "pinned to escalate pcurve_envelope at Interval on some draw at ε 1e-12; none did"
    );
}

/// The exactness sweep's body over the stream `s`: the count of draws
/// whose `Interval` certificate escalated as the frame cost at ε 1e-12.
fn exactness_sweep(mut s: fuzz::Rng) -> usize {
    let (mut escalated, mut reached) = (0, 0);
    let b = band();
    let lane64 = crate::FittedLane::<f64>::certified();
    let lane_iv = crate::FittedLane::<Interval>::certified();
    for _ in 0..fuzz::scaled(12) {
        for chart in CHARTS {
            let surf = surface(chart, &mut s);
            let (carrier, t0, t1) = if matches!(chart, Chart::Sphere) && s.below(2) == 0 {
                general_circle(&surf, &mut s)
            } else {
                let c = on_chart(&surf, &mut s);
                let (t0, t1) = domain(&c);
                (c, t0, t1)
            };
            let what = format!(
                "{chart:?} {carrier:?} [{t0}, {t1}] on {surf:?} — {}",
                fuzz::replay()
            );
            let image = match super::super::chart_pcurve_over(&carrier, t0, t1, &surf, b) {
                Ok(image) => image,
                Err(PcurveCertifyError::SectorRefused { .. })
                    if axis_clearance(&carrier, &surf, t0, t1) < 1e-6 =>
                {
                    continue;
                }
                Err(e) => panic!("{what}: the derivation refused: {e:?}"),
            };
            assert!(matches!(image, Pcurve::Projected(_)), "{what}: {image:?}");
            let worst = sampled(&image, &carrier, &surf, t0, t1);
            assert!(worst < 1e-12, "{what}: sampled displacement {worst:e}");
            // The period headroom reads the image's per-piece boxes, which
            // overstate the sweep near a pole: an arc whose sampled
            // azimuth already sweeps most of a turn may refuse it
            // conservatively, and is not this row's subject.
            let us: Vec<f64> = (0..=256)
                .map(|i| image.eval(t0 + (t1 - t0) * f64::from(i) / 256.0).x)
                .collect();
            let sweep = us.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                - us.iter().copied().fold(f64::INFINITY, f64::min);
            if sweep > 1.5 * PI {
                continue;
            }
            // The door the row certified through, and the same door for its
            // lifts below: the closed-form one, or the fitted lane's.
            let door = |image: Pcurve<f64>, closed: bool| {
                if closed {
                    PcurveCache::certify(image, t0, t1, &carrier, &surf, b)
                } else {
                    let Pcurve::Projected(p) = image else {
                        unreachable!("a projected image")
                    };
                    PcurveCache::certify_projected(*p, t0, t1, &carrier, &surf, b, Some(lane64))
                }
            };
            let closed = door(image.clone(), true).is_ok();
            let cache = door(image.clone(), closed)
                .unwrap_or_else(|e| panic!("{what}: f64 certification refused: {e:?}"));
            let env = cache.certificate().envelope;
            assert!(env < 1e-10, "{what}: f64 envelope {env:e}");
            // The same row lifted a whole period along each angle channel
            // is no row (C4): spline net or circle, it never certifies.
            let mut lifts = Vec::new();
            if !matches!(chart, Chart::Plane) {
                lifts.push((TAU, 0.0));
            }
            if matches!(chart, Chart::Sphere | Chart::Torus) {
                lifts.push((0.0, TAU));
            }
            for &(du, dv) in &lifts {
                let lifted = door(
                    image
                        .translate(du, dv)
                        .expect("a closed form takes the map"),
                    closed,
                );
                assert!(
                    lifted.is_err(),
                    "{what}: the row lifted ({du}, {dv}) certified at f64"
                );
            }
            // The f64 lane rounds both, so the comparison has rounding room.
            assert!(
                env >= worst - 1e-13,
                "{what}: envelope {env:e} under sampled {worst:e}"
            );
            // The interval scalar: the same pair, lifted.
            let (ci, si) = (lift(&carrier), surf.fixture_at(geom_core::lift::Embed));
            let (i0, i1) = (Interval::from_f64(t0), Interval::from_f64(t1));
            let image = super::super::chart_pcurve_over(&ci, i0, i1, &si, b)
                .unwrap_or_else(|e| panic!("{what}: interval derivation refused: {e:?}"));
            let Pcurve::Projected(p) = image else {
                panic!("{what}: interval image {image:?}")
            };
            for &(du, dv) in &lifts {
                let lifted = PcurveCache::certify_projected(
                    p.map_affine(
                        |q| {
                            geom_core::Point2::new(
                                q.x + Interval::from_f64(du),
                                q.y + Interval::from_f64(dv),
                            )
                        },
                        |w| w,
                    ),
                    i0,
                    i1,
                    &ci,
                    &si,
                    b,
                    Some(lane_iv),
                );
                assert!(
                    lifted.is_err(),
                    "{what}: the row lifted ({du}, {dv}) certified at Interval"
                );
            }
            reached += 1;
            let cache = match PcurveCache::certify_projected(*p, i0, i1, &ci, &si, b, Some(lane_iv))
            {
                Ok(cache) => cache,
                Err(e)
                    if super::super::frame_cost::at_the_least_band()
                        && super::super::frame_cost::envelope_escalates(&e, (1.0e-12, 2.0e-12)) =>
                {
                    escalated += 1;
                    continue;
                }
                Err(e) => panic!("{what}: interval certification refused: {e:?}"),
            };
            let env = cache.certificate().envelope;
            assert!(env.hi() < 1e-9, "{what}: interval envelope {:e}", env.hi());
            // Every sampled point's displacement encloses the f64 truth.
            for i in 0..=8 {
                let t = Interval::from_f64(t0 + (t1 - t0) * f64::from(i) / 8.0);
                let q = cache.pcurve().eval(t);
                let d = si.eval(q.x, q.y).distance(ci.eval(t));
                assert!(
                    d.hi() < 1e-9,
                    "{what}: interval displacement at {i}: {:e}; image {q:?} on {si:?}",
                    d.hi()
                );
            }
        }
    }
    // The skip is capped: the frame cost is a few far or long-levered
    // draws, so a sweep where most certificates escalate is a regression
    // the count would otherwise hide.
    assert!(
        4 * escalated <= reached,
        "{escalated} of {reached} Interval certificates escalated as the frame cost: \
         more than a quarter"
    );
    escalated
}

/// **`S(ψ(ξ))` is the nearest point**: for points near each chart, the
/// projected image's point maps to a point whose offset from `ξ` is
/// normal to the chart there and is the chart's own distance.
#[test]
fn the_projection_is_the_nearest_point_on_every_chart() {
    let mut s = fuzz::start("projected_nearest_point");
    let b = band();
    for _ in 0..fuzz::scaled(40) {
        for chart in CHARTS {
            let surf = surface(chart, &mut s);
            let base = on_chart(&surf, &mut s);
            let (t0, t1) = domain(&base);
            let on = base.eval(t0 + (t1 - t0) * s.range(0.1, 0.9));
            let off = unit(&mut s) * s.range(0.0, 0.05);
            let xi = on + off;
            let point = segment(xi, xi + unit(&mut s) * 1e-3);
            let Ok(image) = project(&point, None, &surf, b) else {
                continue;
            };
            let q = Pcurve::Projected(Box::new(image)).eval(0.0);
            let foot = surf.eval(q.x, q.y);
            let h = 1e-6;
            let du = surf.eval(q.x + h, q.y) - surf.eval(q.x - h, q.y);
            let dv = surf.eval(q.x, q.y + h) - surf.eval(q.x, q.y - h);
            let gap = xi - foot;
            let what = format!("{chart:?} ξ = {xi:?} — {}", fuzz::replay());
            for (name, d) in [("u", du), ("v", dv)] {
                if d.norm() > 1e-9 {
                    let cos = gap.dot(d) / (d.norm() * gap.norm().max(1e-300));
                    assert!(
                        gap.norm() < 1e-12 || cos.abs() < 1e-5,
                        "{what}: the offset is not normal along {name}: cos {cos:e}"
                    );
                }
            }
            assert!(
                gap.norm() <= off.norm() + 1e-12,
                "{what}: the foot {:e} is farther than the point it came from {:e}",
                gap.norm(),
                off.norm()
            );
        }
    }
}

/// The least of `g` over a turn of azimuth: the least sample of a grid,
/// then a golden-section search on the two grid steps around it.
fn least_over_a_turn(g: impl Fn(f64) -> f64) -> f64 {
    const GRID: u32 = 720;
    let step = TAU / f64::from(GRID);
    let best = (0..GRID)
        .map(|k| f64::from(k) * step)
        .min_by(|a, b| g(*a).total_cmp(&g(*b)))
        .expect("the grid is not empty");
    let golden = geom_core::GOLDEN_SECTION;
    let (mut a, mut b) = (best - step, best + step);
    for _ in 0..100 {
        let (c, d) = (b - golden * (b - a), a + golden * (b - a));
        if g(c) < g(d) {
            b = d;
        } else {
            a = c;
        }
    }
    g(0.5 * (a + b)).min(g(best))
}

/// The torus's three shapes: `r < R` (ring), `r = R` (horn), `r > R`
/// (spindle). A stored torus may be any of them.
fn torus_radii(s: &mut fuzz::Rng) -> (f64, f64) {
    let major = s.range(1.0, 3.0);
    let ratio = match s.below(3) {
        0 => s.range(0.1, 0.9),
        1 => 1.0,
        _ => s.range(1.05, 2.0),
    };
    (major, major * ratio)
}

/// The torus's canonical form `(|p|² + R² − r²)² − 4R²ρ²` at `p`.
fn torus_form(major: f64, minor: f64, p: Vec3<Interval>) -> Interval {
    let iv = Interval::from_f64;
    let q = p.x.powi(2) + p.y.powi(2) + p.z.powi(2) + iv(major).powi(2) - iv(minor).powi(2);
    q.powi(2) - iv(4.0) * iv(major).powi(2) * (p.x.powi(2) + p.y.powi(2))
}

/// The distance of `p` from a torus, searched: the least over azimuth
/// `θ` of its distance from the tube circle about `R·(cos θ, sin θ, 0)`.
fn torus_distance(major: f64, minor: f64, p: Vec3<f64>) -> f64 {
    least_over_a_turn(|t| {
        let (e, tangent) = (
            Vec3::new(t.cos(), t.sin(), 0.0),
            Vec3::new(-t.sin(), t.cos(), 0.0),
        );
        let w = p - e * major;
        w.dot(tangent).hypot(w.dot(e).hypot(w.z) - minor)
    })
}

/// **A break's distance floor is a lower bound, and tight**: on every
/// chart, in its canonical frame, [`distance_floor`] — the lane's own
/// arithmetic — at a point never exceeds the point's distance from the
/// chart's form's zero set, and meets it to the oracle's rounding, since
/// each divisor is the exact factor. Points near the chart and far from
/// it; tori ring, horn and spindle. The cone's and the torus's distances
/// are searched over the azimuth of the surface's own lines and circles,
/// not read off a closed form.
///
/// [`distance_floor`]: super::super::projected::distance_floor
#[test]
fn the_distance_floor_is_below_the_distance_and_meets_it() {
    use super::super::projected::{Meters, distance_floor};
    use crate::offset::Nappe;
    type Form = Box<dyn Fn(Vec3<Interval>) -> Interval>;
    type Distance = Box<dyn Fn(Vec3<f64>) -> f64>;
    let mut s = fuzz::start("projected_distance_floor");
    let iv = Interval::from_f64;
    for _ in 0..fuzz::scaled(200) {
        for chart in CHARTS {
            let near = s.below(2) == 0;
            let (meters, form, distance, on, size): (
                Meters<Interval>,
                Form,
                Distance,
                Vec3<f64>,
                f64,
            ) = {
                let (a, b) = (s.range(0.0, TAU), s.range(-1.0, 1.0));
                match chart {
                    Chart::Plane => (
                        Meters::Plane,
                        Box::new(|p: Vec3<Interval>| p.z),
                        Box::new(|p: Vec3<f64>| p.z.abs()),
                        Vec3::new(s.range(-2.0, 2.0), s.range(-2.0, 2.0), 0.0),
                        1.0,
                    ),
                    Chart::Cylinder => {
                        let r = s.range(0.3, 2.0);
                        (
                            Meters::Cylinder { radius: iv(r) },
                            Box::new(move |p: Vec3<Interval>| {
                                p.x.powi(2) + p.y.powi(2) - iv(r).powi(2)
                            }),
                            Box::new(move |p: Vec3<f64>| (p.x.hypot(p.y) - r).abs()),
                            Vec3::new(r * a.cos(), r * a.sin(), 2.0 * b),
                            r,
                        )
                    }
                    Chart::Sphere => {
                        let r = s.range(0.3, 2.0);
                        let (c, z) = ((1.0 - b * b).sqrt(), b);
                        (
                            Meters::Sphere { radius: iv(r) },
                            Box::new(move |p: Vec3<Interval>| {
                                p.x.powi(2) + p.y.powi(2) + p.z.powi(2) - iv(r).powi(2)
                            }),
                            Box::new(move |p: Vec3<f64>| (p.norm() - r).abs()),
                            Vec3::new(r * c * a.cos(), r * c * a.sin(), r * z),
                            r,
                        )
                    }
                    Chart::Cone => {
                        let (sin, cos) = s.range(0.2, 1.3).sin_cos();
                        let h = 2.0 * b;
                        let rho = h.abs() * sin / cos;
                        (
                            Meters::Cone {
                                sin: iv(sin),
                                cos: iv(cos),
                                locus: crate::pcurve_cache::projected::Locus::Nappe(Nappe::Opening),
                            },
                            Box::new(move |p: Vec3<Interval>| {
                                iv(cos).powi(2) * (p.x.powi(2) + p.y.powi(2))
                                    - iv(sin).powi(2) * p.z.powi(2)
                            }),
                            // The double cone is the lines through the
                            // apex along `(sin α cos θ, sin α sin θ, cos α)`.
                            Box::new(move |p: Vec3<f64>| {
                                least_over_a_turn(|t| {
                                    let d = Vec3::new(sin * t.cos(), sin * t.sin(), cos);
                                    (p - d * p.dot(d)).norm()
                                })
                            }),
                            Vec3::new(rho * a.cos(), rho * a.sin(), h),
                            1.0,
                        )
                    }
                    Chart::Torus => {
                        let (major, minor) = torus_radii(&mut s);
                        let phi = s.range(0.0, TAU);
                        let rho = major + minor * phi.cos();
                        (
                            Meters::Torus {
                                major: iv(major),
                                minor: iv(minor),
                            },
                            Box::new(move |p| torus_form(major, minor, p)),
                            Box::new(move |p| torus_distance(major, minor, p)),
                            Vec3::new(rho * a.cos(), rho * a.sin(), minor * phi.sin()),
                            major + minor,
                        )
                    }
                }
            };
            let off = if near {
                s.log_uniform(1e-9, 1e-2)
            } else {
                s.range(0.1, 1.0)
            };
            let p = on + unit(&mut s) * off;
            let point = Vec3::new(iv(p.x), iv(p.y), iv(p.z));
            let value = form(point);
            let floor = distance_floor(meters, value, point);
            let truth = distance(p);
            // The oracle's rounding: a few ulps of the point's and the
            // chart's size.
            let rounding = 16.0 * f64::EPSILON * (p.norm() + size);
            // The floor's own: the enclosure's width over the divisor.
            let width = (value.hi() - value.lo()) / meters.divisor(point).abs().lo();
            let what = format!(
                "{chart:?} at {p:?}: floor {floor:e}, distance {truth:e} — {}",
                fuzz::replay()
            );
            assert!(
                floor <= truth + rounding,
                "{what}: the floor is past the distance"
            );
            assert!(
                floor >= truth - rounding - 2.0 * width,
                "{what}: the floor is loose"
            );
        }
    }
}

/// A spindle torus's form vanishes on its inner sheet as well, so the
/// floor at a point nearer that sheet than the tube circle about its own
/// azimuth reads the inner sheet's distance: at `ρ = ½` on `R = 1`,
/// `r = 2` the tube circle is `1.5` away and the inner sheet `0.5`.
#[test]
fn a_spindle_toruss_floor_is_its_inner_sheets_distance() {
    use super::super::projected::{Meters, distance_floor};
    let iv = Interval::from_f64;
    let (major, minor) = (1.0, 2.0);
    let p = Vec3::new(0.5, 0.0, 0.0);
    let point = Vec3::new(iv(p.x), iv(p.y), iv(p.z));
    let floor = distance_floor(
        Meters::Torus {
            major: iv(major),
            minor: iv(minor),
        },
        torus_form(major, minor, point),
        point,
    );
    let truth = torus_distance(major, minor, p);
    assert!(
        (truth - 0.5).abs() < 1e-12,
        "the searched distance is the inner sheet's: {truth:e}"
    );
    assert!(
        floor <= truth && floor >= truth - 1e-12,
        "the floor {floor:e} is the distance {truth:e}"
    );
}

/// A spindle torus's incidence lever `(ρ + R)² − r²` goes negative near
/// its axis, where the bound it divides by would read as no distance at
/// all: [`Meters::over_at`] asks its sign's length `ρ + R − r` positive
/// first, as the cone's lever.
///
/// [`Meters::over_at`]: super::super::projected::Meters::over_at
#[test]
fn a_spindle_toruss_bound_asks_its_lever_positive() {
    use super::super::projected::Meters;
    let ask = |lever: f64| if lever > 0.0 { Ok(lever) } else { Err(lever) };
    let spindle = Meters::Torus {
        major: 1.0,
        minor: 2.0,
    };
    assert_eq!(
        spindle.over_at(1e-3, 0.5, 0.0, ask),
        Err(-0.5),
        "the lever's length ρ + R − r = −½ at ρ = ½ is refused"
    );
    let ring = Meters::Torus {
        major: 2.0,
        minor: 1.0,
    };
    let bound = ring.over_at(1e-3, 0.5, 0.0, ask);
    assert!(
        bound.is_ok_and(|m| m > 0.0),
        "a ring torus's lever is positive and its bound is: {bound:?}"
    );
}

/// `x`, exactly.
fn pt(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// A spindle's conversion in certification arithmetic.
fn spindle(major: f64, minor: f64) -> super::super::projected::Meters<Interval> {
    super::super::projected::Meters::Spindle {
        major: pt(major),
        minor: pt(minor),
    }
}

/// A lever certified positive.
fn clear(lever: Interval) -> bool {
    lever.is_certified() && lever.lo() > 0.0
}

/// An upper bound on `|f|`, `f = (m² − r²)(M² − r²)`, at a point of a
/// sheet's meridian half-plane: each factor `ρ(ρ ∓ 2R) + z² + (R − r)(R + r)`
/// enclosed in `Interval`, so the bound holds beside a horn's cusp, where
/// the `f64` form cancels below the true value.
fn sheet_form(major: f64, minor: f64, rho: f64, z: f64) -> f64 {
    let pt = |x: f64| Interval::from_bounds(x, x);
    let (big, r, rho, z) = (pt(major), pt(minor), pt(rho), pt(z));
    let k = (big - r) * (big + r);
    let near = rho * (rho - big - big) + z.powi(2) + k;
    let far = rho * (rho + big + big) + z.powi(2) + k;
    (near * far).abs().hi()
}

/// The fuzzes' allowance for the `f64` oracle's own rounding: relative
/// to the bound, and absolute at the scale of the point's coordinates and
/// the apexes' height, which beside a horn's cusp is far below `1e-15`.
fn oracle_slack(bound: f64, rho: f64, z: f64, h: f64) -> f64 {
    bound * 1e-9 + 8.0 * f64::EPSILON * (rho.abs() + z.abs() + h)
}

/// The exact distance in the meridian half-plane from `(ρ, z)` to the
/// sheet `{(R + r cos v, r sin v) : |v| ≤ v*}`: the circle's nearest
/// point where that lies at `ρ ≥ 0`, else the nearer apex (the arc's
/// ends, `(0, ±h)`, `h = √(r² − R²)`). The nearest point's `ρ` is
/// `R + r(ρ − R)/m`; squaring `R·m ≥ r(R − ρ)` with
/// `m² = (ρ − R)² + z²` gives the condition without `m`: on an apple or
/// a horn `ρ ≥ R` or `R|z| ≥ h(R − ρ)`, on a lemon `|R||z| ≤ h(ρ − R)`,
/// so a horn's foot is always on it. `m − r` is formed as
/// `(ρ(ρ − 2R) + z² + (R − r)(R + r))/(m + r)`, which keeps its digits
/// beside a horn's cusp.
fn sheet_distance(major: f64, minor: f64, rho: f64, z: f64) -> f64 {
    let h = ((minor - major) * (minor + major)).max(0.0).sqrt();
    let on_arc = if major > 0.0 {
        rho >= major || major * z.abs() >= h * (major - rho)
    } else {
        major.abs() * z.abs() <= h * (rho - major)
    };
    if on_arc {
        let m = ((rho - major).powi(2) + z * z).sqrt();
        ((rho * (rho - 2.0 * major) + z * z + (major - minor) * (major + minor)) / (m + minor))
            .abs()
    } else {
        (rho * rho + (z - h).powi(2))
            .sqrt()
            .min((rho * rho + (z + h).powi(2)).sqrt())
    }
}

/// **A spindle sheet's bound is this sheet's distance**: wherever
/// [`Meters::certified`] reads a box in a sheet's meridian half-plane
/// (the least of [`Meters::over`], the reading at the box's height and
/// the apex reading), the distance of every point of the box from THIS
/// sheet (not the torus's other sheet, and not its circle past the
/// apexes) is at most the bound. Lemons, apples of every proportion and
/// the horn (one draw in eight), the box seeded on the
/// sheet, on the other sheet, at an apex, on the axis or anywhere near,
/// at scales from `1e-9` to `1e-1`, as a point or a small box; `|f|`'s
/// sup is read on a grid of the box and doubled, so a miss is the
/// formula's, not the grid's.
///
/// The side check (`|m − r|·|R| ≤ r·ρ`) is what selects the sheet, and
/// this row is what holds it: without it the lever alone certifies
/// parts near the other sheet and past the apexes, and the bound
/// under-reads them by the thousand
/// (`a_parts_past_a_sheets_apex_is_refused_by_the_side_check` is one,
/// written down, and `closed_form_limb2`'s
/// `past_a_thin_lemons_apex_limb_2_reads_the_sheet_not_its_circle` one at
/// limb 2). The apex reading is the distance from the nearer apex, the
/// box's far corner from it.
///
/// [`Meters::over`]: super::super::projected::Meters::over
/// [`Meters::certified`]: super::super::projected::Meters::certified
#[test]
fn a_spindle_bound_is_this_sheets_distance() {
    let mut s = fuzz::start("a_spindle_bound_is_this_sheets_distance");
    for i in 0..fuzz::scaled(40_000) {
        let minor = s.range(0.2, 2.0);
        let mut u = s.range(-0.98, 0.98);
        if u.abs() < 0.02 {
            u = 0.5;
        }
        // One draw in eight is the horn.
        if s.unit() < 0.125 {
            u = 1.0;
        }
        let major = minor * u;
        let h = (minor * minor - major * major).sqrt();
        let (rho0, z0) = match i % 5 {
            0 | 1 => {
                let vs = (-major / minor).acos();
                let v = s.range(-vs, vs);
                (major + minor * v.cos(), minor * v.sin())
            }
            2 => {
                let vs = (major / minor).acos();
                let v = s.range(-vs, vs);
                (-major + minor * v.cos(), minor * v.sin())
            }
            3 => (0.0, if s.unit() < 0.5 { h } else { -h }),
            _ => (
                s.range(0.0, 2.0 * minor),
                s.range(-2.0 * minor, 2.0 * minor),
            ),
        };
        let scale = s.log_uniform(1e-9, 1e-1);
        let rho_c = (rho0 + scale * s.range(-1.0, 1.0)).max(0.0);
        let z_c = z0 + scale * s.range(-1.0, 1.0);
        let point = s.unit() < 0.3;
        let (dr, dz) = if point {
            (0.0, 0.0)
        } else {
            (scale * s.unit(), scale * s.unit())
        };
        let (rho_lo, rho_hi) = ((rho_c - dr).max(0.0), rho_c + dr);
        let (z_lo, z_hi) = (z_c - dz, z_c + dz);
        let n = if point { 0 } else { 12 };
        let (mut f_sup, mut far) = (0.0_f64, 0.0_f64);
        for a in 0..=n {
            for b in 0..=n {
                let at = |k: u32| {
                    if n == 0 {
                        0.0
                    } else {
                        f64::from(k) / f64::from(n)
                    }
                };
                let rho = rho_lo + (rho_hi - rho_lo) * at(a);
                let z = z_lo + (z_hi - z_lo) * at(b);
                f_sup = f_sup.max(sheet_form(major, minor, rho, z));
                far = far.max(sheet_distance(major, minor, rho, z));
            }
        }
        let f_sup = 2.0 * f_sup + 1e-300;
        let read = spindle(major, minor)
            .certified(pt(f_sup), (pt(rho_lo), pt(rho_hi)), (z_lo, z_hi), clear)
            .map(|read| read.hi());
        if let Some(bound) = read {
            assert!(
                far <= bound + oracle_slack(bound, rho_hi, z_lo.abs().max(z_hi.abs()), h),
                "draw {i}: R {major} r {minor}, box ρ [{rho_lo}, {rho_hi}] z [{z_lo}, {z_hi}]: \
                 a point {far} from the sheet past the bound {bound}; {}",
                fuzz::replay()
            );
        }
    }
}

/// **[`a_spindle_bound_is_this_sheets_distance`] at `Interval`, near the
/// apexes**, as `spans_of` reads it (each lever certified positive when
/// its enclosure's lower end is): boxes seeded on this sheet, on the
/// other, or at an apex, at scales `1e-12` to `1e-3`, on sheets from a
/// fat lemon or apple to within `1e-9` of the horn, and on the horn
/// itself (one draw in eight), beside its cusp. The bound's upper
/// end bounds every sampled point's distance from this sheet.
#[test]
fn a_spindle_bound_is_this_sheets_distance_at_interval() {
    use super::super::projected::Meters;
    let mut s = fuzz::start("a_spindle_bound_is_this_sheets_distance_at_interval");
    for i in 0..fuzz::scaled(60_000) {
        let minor = s.range(0.2, 2.0);
        // One draw in eight is the horn, its apexes one cusp.
        let (gap, sign) = if s.unit() < 0.125 {
            (0.0, 1.0)
        } else {
            (
                s.log_uniform(1e-9, 0.9),
                if s.unit() < 0.5 { -1.0 } else { 1.0 },
            )
        };
        let major = sign * minor * (1.0 - gap);
        let h = geom::sheet_apex(major, minor).height;
        let apex = if s.unit() < 0.5 { h } else { -h };
        let scale = s.log_uniform(1e-12, 1e-3);
        let up = |v: f64| if apex > 0.0 { v } else { -v };
        let (rho0, z0) = match i % 3 {
            0 => {
                let vs = (-major / minor).acos();
                let v = up(vs - s.unit() * (scale / minor).min(vs));
                (major + minor * v.cos(), minor * v.sin())
            }
            1 => {
                let vs = (major / minor).acos();
                let v = up(vs - s.unit() * (scale / minor).min(vs));
                (-major + minor * v.cos(), minor * v.sin())
            }
            _ => (0.0, apex),
        };
        let rho_c = (rho0 + scale * s.range(-1.0, 1.0)).max(0.0);
        let z_c = z0 + scale * s.range(-1.0, 1.0);
        let point = s.unit() < 0.3;
        let (dr, dz) = if point {
            (0.0, 0.0)
        } else {
            (scale * s.unit(), scale * s.unit())
        };
        let (rho_lo, rho_hi) = ((rho_c - dr).max(0.0), rho_c + dr);
        let (z_lo, z_hi) = (z_c - dz, z_c + dz);
        let n = if point { 0 } else { 12 };
        let (mut f_sup, mut far) = (0.0_f64, 0.0_f64);
        for a in 0..=n {
            for b in 0..=n {
                let at = |k: u32| {
                    if n == 0 {
                        0.0
                    } else {
                        f64::from(k) / f64::from(n)
                    }
                };
                let rho = rho_lo + (rho_hi - rho_lo) * at(a);
                let z = z_lo + (z_hi - z_lo) * at(b);
                f_sup = f_sup.max(sheet_form(major, minor, rho, z));
                far = far.max(sheet_distance(major, minor, rho, z));
            }
        }
        let f_sup = 2.0 * f_sup + 1e-300;
        let pt = |x: f64| Interval::from_bounds(x, x);
        let meters = Meters::Spindle {
            major: pt(major),
            minor: pt(minor),
        };
        let read = meters.certified(pt(f_sup), (pt(rho_lo), pt(rho_hi)), (z_lo, z_hi), |l| {
            l.is_certified() && l.lo() > 0.0
        });
        let Some(bound) = read else {
            panic!(
                "draw {i}: a sheet's reading always reads; {}",
                fuzz::replay()
            )
        };
        assert!(
            far <= bound.hi() + oracle_slack(bound.hi(), rho_hi, z_lo.abs().max(z_hi.abs()), h),
            "draw {i}: R {major} r {minor}, box ρ [{rho_lo}, {rho_hi}] z [{z_lo}, {z_hi}]: \
             a point {far} from the sheet past {}; {}",
            bound.hi(),
            fuzz::replay()
        );
    }
}

/// **A part beside a horn's cusp is read at its own height**: the horn
/// `R = r = 1` and the box `ρ ∈ [0, 4.4·10⁻¹⁶]`, `z ∈ [7, 9]·10⁻¹¹`, a
/// stretch of its meridian a net with `f64` rounding encloses (the sheet
/// runs at `ρ ≈ z²/2 ≈ 3·10⁻²¹` there). The lever `(ρ + R)² + z² − r²`
/// is only `z² ≈ 5·10⁻²¹` at the box's least, so `|f|` over it reads
/// about `10⁻¹⁰` where the side check lets it read at all; the sheet's
/// point at each height, `ρ_s(z)`, puts every
/// point of the box within its width, `4.4·10⁻¹⁶`, which is what
/// [`Meters::certified`] reads.
///
/// [`Meters::certified`]: super::super::projected::Meters::certified
#[test]
fn a_part_beside_a_horns_cusp_is_read_at_its_own_height() {
    let (major, minor) = (1.0_f64, 1.0_f64);
    let (rho, z) = ((0.0, 4.4e-16), (7e-11, 9e-11));
    let mut f_sup = 0.0_f64;
    for (a, b) in [(rho.0, z.0), (rho.0, z.1), (rho.1, z.0), (rho.1, z.1)] {
        f_sup = f_sup.max(sheet_form(major, minor, a, b));
    }
    let f_sup = 2.0 * f_sup;
    let positive = |x: Interval, _| if clear(x) { Ok(x) } else { Err(()) };
    let lever = spindle(major, minor).over(pt(f_sup), (pt(rho.0), pt(rho.1)), z, positive);
    assert!(
        !lever.is_ok_and(|d| d.hi() <= 1e-11),
        "the lever's reading is refused or the rounding over z²: {lever:?}"
    );
    let read = spindle(major, minor).certified(pt(f_sup), (pt(rho.0), pt(rho.1)), z, clear);
    let Some(read) = read else {
        panic!("a part beside the cusp reads")
    };
    assert!(
        read.hi() <= 1e-15,
        "the height reading is the box's width: {}",
        read.hi()
    );
    for (a, b) in [(rho.0, z.0), (rho.0, z.1), (rho.1, z.0), (rho.1, z.1)] {
        let d = sheet_distance(major, minor, a, b);
        assert!(
            d <= read.hi(),
            "({a}, {b}) is {d} from the horn, past {}",
            read.hi()
        );
    }
}

/// **A sheet's reading is the least that reads**: on the horn
/// `R = r = 1`, the box `ρ ∈ [0.04, 0.06]`, `z ∈ [0.3, 0.3001]` across
/// the sheet (at `ρ_s(0.3) ≈ 0.046`). The lever and the side check both
/// clear, and `|f|` over the lever reads about `0.017`; the sheet's point
/// at the box's height reads `0.014`, which [`Meters::certified`] takes.
///
/// [`Meters::certified`]: super::super::projected::Meters::certified
#[test]
fn a_sheets_reading_is_the_least_that_reads() {
    let (major, minor) = (1.0_f64, 1.0_f64);
    let (rho, z) = ((0.04, 0.06), (0.3, 0.3001));
    let mut f_sup = 0.0_f64;
    for (a, b) in [(rho.0, z.0), (rho.0, z.1), (rho.1, z.0), (rho.1, z.1)] {
        f_sup = f_sup.max(sheet_form(major, minor, a, b));
    }
    let meters = spindle(major, minor);
    let (f_sup, rho_ends) = (pt(f_sup), (pt(rho.0), pt(rho.1)));
    let positive = |x: Interval, _| if clear(x) { Ok(x) } else { Err(()) };
    let Ok(over) = meters.over(f_sup, rho_ends, z, positive) else {
        panic!("the lever and the side check clear")
    };
    let Some(read) = meters.certified(f_sup, rho_ends, z, clear) else {
        panic!("the part reads")
    };
    let (over, read) = (over.hi(), read.hi());
    assert!(
        read < 0.015 && read < over,
        "{read} is not the least of {over} and the height's"
    );
    for (a, b) in [(rho.0, z.0), (rho.0, z.1), (rho.1, z.0), (rho.1, z.1)] {
        let d = sheet_distance(major, minor, a, b);
        assert!(d <= read, "({a}, {b}) is {d} from the horn, past {read}");
    }
}

/// **A part past a sheet's apex is refused by the side check**: the
/// apple `R = 0.9, r = 1` (apexes at `z = ±√0.19`), a point by the axis
/// between them, at `(ρ, z) = (0.1, 0.2)`. The lever `(ρ + R)² + z² − r²`
/// is positive there (`0.04`), so the lever alone would certify
/// `|m − r| ≈ 0.175`, the distance from the whole meridian circle, which
/// is not this sheet's: the circle's nearest point is across the axis,
/// and the sheet's own nearest point is its upper apex (`≈ 0.256`).
/// `|m − r|·|R| ≤ r·ρ` fails, and [`Meters::over`] refuses. With that
/// check removed, [`a_spindle_bound_is_this_sheets_distance`] goes red
/// at every seed tried.
///
/// [`Meters::over`]: super::super::projected::Meters::over
#[test]
fn a_parts_past_a_sheets_apex_is_refused_by_the_side_check() {
    use super::super::projected::Lever;
    let (major, minor, rho, z) = (0.9_f64, 1.0_f64, 0.1_f64, 0.2_f64);
    let lever = (rho + major).powi(2) + z * z - minor * minor;
    assert!(lever > 0.0, "the lever reads {lever}, which certifies");
    let m = ((rho - major).powi(2) + z * z).sqrt();
    let whole = (m - minor).abs();
    let own = sheet_distance(major, minor, rho, z);
    assert!(
        whole < own,
        "the circle's distance {whole} under-reads the sheet's {own}"
    );
    assert!(whole * major.abs() > minor * rho, "the side check fails");
    let f = sheet_form(major, minor, rho, z);
    let positive = |x: Interval, which| if clear(x) { Ok(x) } else { Err(which) };
    let got = spindle(major, minor).over(pt(f), (pt(rho), pt(rho)), (z, z), positive);
    assert!(
        matches!(got, Err(Lever::Side)),
        "the side check refuses: {got:?}"
    );
}

/// One respect a dominance row moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moved {
    /// The carrier off the chart (`Incidence`).
    Carrier,
    /// The stored net off the carrier's (`Fidelity`).
    Net,
    /// The deck map off a deck transformation (`FidelityU`).
    Deck,
}

impl Moved {
    fn term(self) -> EnvelopeTerm {
        match self {
            Self::Carrier => EnvelopeTerm::Incidence,
            Self::Net => EnvelopeTerm::Fidelity,
            Self::Deck => EnvelopeTerm::FidelityU,
        }
    }
}

/// One dominance row on a curved chart: `(sampled sup, envelope, the
/// moved term's value)`, or `None` where the moved pair refuses before
/// any term (a sector the move broke).
fn dominance_row(chart: Chart, moved: Moved, s: &mut fuzz::Rng) -> Option<Dominance> {
    let b = band();
    let surf = surface(chart, s);
    let carrier = on_chart(&surf, s);
    let (t0, t1) = domain(&carrier);
    let size = 10f64.powf(s.range(-7.0, -4.0));
    let carrier = match moved {
        Moved::Carrier => {
            let Curve3::Nurbs(n) = &carrier else {
                unreachable!()
            };
            let push = unit(s) * size;
            Curve3::Nurbs(Arc::new(n.map_points(|p| p + push)))
        }
        _ => carrier,
    };
    let derive_on = surf.clone();
    let mut image = project(&carrier, None, &derive_on, b).ok()?;
    match moved {
        Moved::Net => {
            let FramedCarrier::Net(net) = &image.carrier else {
                unreachable!()
            };
            let control = net.control().iter().map(|&p| p + unit(s) * size).collect();
            image.carrier = FramedCarrier::Net(Arc::new(
                NurbsCurve3::new(
                    net.knots_f64_interim().clone(),
                    control,
                    net.weights().to_vec(),
                )
                .unwrap(),
            ));
        }
        Moved::Deck => image.u_off += size,
        Moved::Carrier => {}
    }
    let pcurve = Pcurve::Projected(Box::new(image.clone()));
    let boxed = pcurve.chart_box(t0, t1);
    let lane = crate::FittedLane::<f64>::certified();
    let read = |parts| {
        check_4_terms(
            &pcurve,
            (t0, t1),
            &boxed,
            &carrier,
            &surf,
            b,
            Some(lane),
            parts,
        )
    };
    let eight = crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS);
    let lemma_in = |parts| {
        projected_envelope(
            &image,
            t0,
            t1,
            &boxed,
            &carrier,
            &surf,
            b,
            Some(lane),
            parts,
        )
        .map(|(terms, _)| terms)
    };
    let lemma = lemma_in(eight).ok()?;
    Some(Dominance {
        sampled: sampled(&pcurve, &carrier, &surf, t0, t1),
        eight: read(eight).ok().map(|t| t.total()),
        by_turn: read(crate::pcurve_cache::Parts::ByTurn)
            .ok()
            .map(|t| t.total()),
        lemma: lemma.total(),
        lemma_by_turn: lemma_in(crate::pcurve_cache::Parts::ByTurn)
            .ok()
            .map(|t| t.total()),
        term: lemma.0[moved.term().slot()],
    })
}

/// What [`dominance_row`] read: the row's densely sampled displacement;
/// check 4's envelope ([`check_4_terms`]) with each knot span in eight
/// parts and in the parts its turn needs (`None` where it refuses); and
/// the projected lemma's own envelope ([`projected_envelope`], no
/// placement pair) at eight parts, with the moved respect's term in it,
/// and at the parts each span's turn needs.
struct Dominance {
    sampled: f64,
    eight: Option<f64>,
    by_turn: Option<f64>,
    lemma: f64,
    lemma_by_turn: Option<f64>,
    term: f64,
}

const CURVED: [Chart; 4] = [Chart::Cylinder, Chart::Cone, Chart::Sphere, Chart::Torus];
const MOVES: [Moved; 3] = [Moved::Carrier, Moved::Net, Moved::Deck];

/// **The envelope dominates**: every row moved in one respect bounds
/// its densely sampled displacement, the lemma's envelope and check 4's,
/// its knot spans read in eight parts and in the parts their turn needs
/// alike. A counterexample search; most rows read an envelope, and few
/// refuse at the parts their turn needs.
#[test]
fn the_projected_envelope_dominates_the_sampled_displacement() {
    let mut s = fuzz::start("projected_dominance");
    let (mut rows, mut by_turn_refused) = (0usize, 0usize);
    for _ in 0..fuzz::scaled(10) {
        for chart in CURVED {
            for moved in MOVES {
                let Some(row) = dominance_row(chart, moved, &mut s) else {
                    continue;
                };
                rows += 1;
                by_turn_refused += usize::from(row.eight.is_some() && row.by_turn.is_none());
                let sup = row.sampled;
                for (parts, env) in [
                    ("the lemma", Some(row.lemma)),
                    ("the lemma by turn", row.lemma_by_turn),
                    ("eight", row.eight),
                    ("by turn", row.by_turn),
                ] {
                    let Some(env) = env else { continue };
                    assert!(
                        env >= sup * (1.0 - 1e-9) - 1e-15,
                        "{chart:?} moved {moved:?}, {parts}: envelope {env:e} under sampled \
                         {sup:e} — {}",
                        fuzz::replay()
                    );
                }
            }
        }
    }
    let drawn = fuzz::scaled(10) * CURVED.len() * MOVES.len();
    assert!(
        3 * rows >= drawn,
        "{rows} of {drawn} rows read an envelope — {}",
        fuzz::replay()
    );
    assert!(
        4 * by_turn_refused <= rows,
        "{by_turn_refused} of {rows} rows refuse at the parts their turn needs — {}",
        fuzz::replay()
    );
}

/// **Each term is load-bearing**: on every curved chart, for each
/// respect, some row of a pinned sweep needs that term — the envelope
/// less it falls under the sampled displacement. Red if a term is
/// dropped or under-stated. The two conditions that refuse rather than
/// bound are covered with them: a piece grazing its branch's half-plane
/// refuses its sector, and a wrong nappe refuses on the cone's lever.
/// Pinned: a coverage witness, not a search.
#[test]
fn every_projected_term_is_load_bearing_in_a_pinned_sweep() {
    let mut s = fuzz::pinned("projected_load_bearing", 0x5eed_0c4a_2d1f_7e01);
    for chart in CURVED {
        for moved in MOVES {
            let bearing = (0..24).any(|_| {
                dominance_row(chart, moved, &mut s)
                    .is_some_and(|row| row.term > 0.0 && row.lemma - row.term < row.sampled)
            });
            assert!(
                bearing,
                "{chart:?}: the {:?} term is never load-bearing",
                moved.term()
            );
        }
    }
    assert!(
        matches!(
            grazing_piece_refusal(false),
            PcurveCertifyError::SectorRefused {
                channel: SectorChannel::Azimuth,
                ..
            }
        ),
        "the sector condition is load-bearing"
    );
    assert!(
        matches!(
            wrong_nappe_refusal(),
            PcurveCertifyError::SectorRefused {
                channel: SectorChannel::Lever,
                ..
            }
        ),
        "the cone's lever is load-bearing"
    );
}

/// **The sector condition refuses typed**: a piece's branch centre
/// turned a half period off, and an arc through a sphere's pole.
#[test]
fn a_broken_sector_and_an_arc_through_the_pole_refuse() {
    let b = band();
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let tilt = 0.4_f64;
    let n = Vec3::new(tilt.sin(), 0.0, tilt.cos());
    let circle = Curve3::circle(
        Point3::origin(),
        n,
        geom_core::Size::fixture(1.0),
        Vec3::new(tilt.cos(), 0.0, -tilt.sin()),
    );
    let image = project(&circle, Some((0.2, 1.4)), &sphere, b).expect("clear of the poles");
    let mut turned = image.clone();
    turned.azimuth[0].0 += 2;
    let err = PcurveCache::certify(
        Pcurve::Projected(Box::new(turned)),
        0.2,
        1.4,
        &circle,
        &sphere,
        b,
    )
    .expect_err("a turned branch centre");
    assert!(
        matches!(
            err,
            PcurveCertifyError::SectorRefused {
                channel: SectorChannel::Azimuth | SectorChannel::Branch,
                ..
            }
        ),
        "{err:?}"
    );
    // A great circle through the pole: its arc over it has no branch.
    // The piece holding the pole refuses its sector, definitely or, where
    // the refinement leaves its margin within the band (a coarse ε), by
    // escalating that same decision.
    let polar = Curve3::circle(
        Point3::origin(),
        Vec3::new(0.3, 0.9, 0.0).normalize(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_z(),
    );
    let err = project(&polar, Some((-0.5, 0.5)), &sphere, b).expect_err("through the pole");
    assert!(
        matches!(
            err,
            PcurveCertifyError::SectorRefused { .. }
                | PcurveCertifyError::Escalated {
                    check: PcurveCheck::Sector,
                    ..
                }
        ),
        "{err:?}"
    );
    let _ = FRAC_PI_2;
}

/// A cone rim's image with its nappe turned to the other one, and every
/// branch centre turned with it (the nappe flips the radial part, so a
/// half turn puts each piece back in its sector): the image is a valid
/// branch, and only the cone's lever, `ρ·cos α + (σz)·sin α`, is read
/// on the wrong nappe.
fn wrong_nappe_refusal() -> PcurveCertifyError {
    let b = band();
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(0.5),
    };
    let rim = arc(
        Point3::new(0.0, 0.0, 0.5_f64.cos()),
        Vec3::unit_x(),
        Vec3::unit_y(),
        0.5_f64.sin(),
        0.3,
        1.0,
    );
    let (rim, cone) = (lift(&rim), cone.fixture_at(geom_core::lift::Embed));
    let mut image = project(&rim, None, &cone, b).expect("the upper nappe's rim");
    if let super::super::ProjectedChart::Cone { ref mut nappe, .. } = image.chart {
        *nappe = crate::Nappe::Mirror;
    }
    for m in &mut image.azimuth {
        m.0 += 2;
    }
    let lane = crate::FittedLane::<Interval>::certified();
    let (t0, t1) = (Interval::from_f64(0.0), Interval::from_f64(1.0));
    PcurveCache::certify_projected(image, t0, t1, &rim, &cone, b, Some(lane))
        .expect_err("the wrong nappe")
}

/// **The cone's lever refuses typed, and on the lever**: a stored image
/// on the wrong nappe with its branch centres turned to hold their
/// sectors ([`wrong_nappe_refusal`]). At the interval scalar, where no
/// schedule runs ahead of the envelope.
#[test]
fn the_wrong_nappe_refuses_on_the_cone_lever() {
    let err = wrong_nappe_refusal();
    assert!(
        matches!(
            err,
            PcurveCertifyError::SectorRefused {
                channel: SectorChannel::Lever,
                ..
            }
        ),
        "{err:?}"
    );
}

/// **An off-chart spline refuses by incidence**: a spline a millimetre
/// off the torus is read off the chart before any image is built.
#[test]
fn an_off_chart_spline_refuses_by_incidence() {
    let b = band();
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(1.0, 0.3, geom_core::Tol::witness()),
    };
    let off = arc(
        Point3::origin(),
        Vec3::unit_x(),
        Vec3::unit_y(),
        1.3 + 1e-3,
        0.2,
        1.5,
    );
    let err = super::super::chart_pcurve(&off, &torus, b).expect_err("off the torus");
    assert!(
        matches!(
            crate::IncidenceRead::of(&err),
            Some(crate::IncidenceRead::Off(_))
        ),
        "{err:?}"
    );
    let _ = Tol::witness();
}

/// **A line near a cylinder's ruling images on the projected lane, and
/// its envelope dominates** (`projected::line_off_cylinder_sup`): a line
/// whose ruling reading reads in the band or definite (its lean along the
/// wall, drawn in the band or past it, times the span's reach from its
/// origin, drawn at least 1, so the reading is no smaller than the lean:
/// `ruling_miss`), standing up to
/// half the zero band off the wall, over a span on which its lean along
/// the wall moves it by at most `0.3·zero` more, derives the projected
/// image, certifies at `f64` and at `Interval`, and its envelope covers
/// the sampled displacement. The same row with its stored line moved
/// (point and direction, the `Fidelity` term) covers its own displacement
/// wherever it certifies. A counterexample search.
///
/// At ε 1e-12 a draw's `Interval` certificate may escalate
/// `pcurve_envelope` with its margin in `(1.0e-12, 2.0e-12]` (measured
/// 1.070e-12 and 1.514e-12 on two draws, a ceiling across seeds).
/// Cause: polar, a stored frame read as its polar enclosure (decision
/// 1, #7131): mutant A alone certifies the companion row's draws; under
/// mutant F1X alone they still escalate (measured 2026-12-19, PR 9446).
/// Such a draw is counted, not certified; any other refusal is a
/// failure.
/// [`a_line_near_a_ruling_pinned_where_the_frame_cost_refuses`] replays
/// the seed that draws one.
#[test]
fn a_line_near_a_ruling_certifies_and_its_envelope_dominates() {
    line_near_a_ruling_sweep(fuzz::start("projected_cylinder_line"));
}

/// The seed at which [`a_line_near_a_ruling_certifies_and_its_envelope_dominates`]
/// drew a line whose `Interval` certificate escalates at ε 1e-12.
const LINE_FRAME_COST_SEED: u64 = 0x2464_932a_c03c_aa76;

/// **The line-near-a-ruling sweep at the seed that draws the frame
/// cost**: at ε 1e-12 at least one draw's `Interval` certificate
/// escalates `pcurve_envelope` in `(1.0e-12, 2.0e-12]`. Cause: polar, a
/// stored frame read as its polar enclosure (decision 1, #7131): mutant
/// A alone certifies every draw and turns this pin red; under mutant F1X
/// alone the draw still escalates (measured 2026-12-19, PR 9446). At ε
/// 1e-9 and 1e-6 every draw certifies.
#[test]
fn a_line_near_a_ruling_pinned_where_the_frame_cost_refuses() {
    let escalated = line_near_a_ruling_sweep(fuzz::pinned_sweep(
        "projected_cylinder_line",
        LINE_FRAME_COST_SEED,
    ));
    assert!(
        !super::super::frame_cost::at_the_least_band() || escalated > 0,
        "pinned to escalate pcurve_envelope at Interval on some draw at ε 1e-12; none did"
    );
}

/// The line-near-a-ruling sweep's body over the stream `s`: the count of
/// draws whose `Interval` certificate escalated as the frame cost at
/// ε 1e-12.
fn line_near_a_ruling_sweep(mut s: fuzz::Rng) -> usize {
    let (mut escalated, mut reached) = (0, 0);
    let b = band();
    let f = Interval::from_f64;
    let slack = 1e-13;
    for _ in 0..fuzz::scaled(48) {
        let surf = surface(Chart::Cylinder, &mut s);
        let Surface::Cylinder { frame, radius } = surf else {
            unreachable!("a cylinder")
        };
        let (origin, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
        let r = rad(axis, u_ref, s.range(-PI, PI));
        let tang = axis.cross(r);
        let lean = if s.below(2) == 0 {
            b.zero() + (b.escalate() - b.zero()) * s.range(0.05, 0.95)
        } else {
            10f64.powf(s.range(-6.0, -2.0)).max(4.0 * b.escalate())
        };
        let side = if s.below(2) == 0 { 1.0 } else { -1.0 };
        let dir = axis * s.range(0.3, 3.0) + tang * (side * lean);
        let off = b.zero() * s.range(-0.5, 0.5);
        let mid = if s.below(2) == 0 { 1.0 } else { -1.0 } * s.range(1.0, 2.0);
        let h = ((0.6 * b.zero() * radius.get()).sqrt() / lean).min(2.0) * s.range(0.1, 1.0);
        let at_mid = origin + r * (radius.get() + off) + axis * s.range(-1.0, 1.0);
        // The same segment on its unit direction, its span in metres.
        let len = dir.norm();
        let carrier = Curve3::line(at_mid - dir * mid, geom_core::UnitVec3::squared(dir));
        let (t0, t1) = ((mid - h) * len, (mid + h) * len);
        let what = format!("{carrier:?} [{t0}, {t1}] on {surf:?} — {}", fuzz::replay());
        let image = super::super::chart_pcurve_over(&carrier, t0, t1, &surf, b)
            .unwrap_or_else(|e| panic!("{what}: the derivation refused: {e:?}"));
        let Pcurve::Projected(p) = &image else {
            panic!("{what}: a line off its ruling takes the projected lane: {image:?}")
        };
        assert!(
            matches!(p.carrier(), FramedCarrier::Line { .. }),
            "{what}: {p:?}"
        );
        let worst = sampled(&image, &carrier, &surf, t0, t1);
        let env = PcurveCache::certify(image.clone(), t0, t1, &carrier, &surf, b)
            .unwrap_or_else(|e| panic!("{what}: f64 certification refused: {e:?}"))
            .certificate()
            .envelope;
        assert!(
            env >= worst - slack && env < b.zero(),
            "{what}: the f64 envelope {env:e} covers the sampled {worst:e} inside the band"
        );
        let (ci, si) = (lift(&carrier), surf.fixture_at(geom_core::lift::Stated(&f)));
        let image_i = super::super::chart_pcurve_over(&ci, f(t0), f(t1), &si, b)
            .unwrap_or_else(|e| panic!("{what}: interval derivation refused: {e:?}"));
        reached += 1;
        let env_i = match PcurveCache::certify(image_i, f(t0), f(t1), &ci, &si, b) {
            Ok(cache) => cache.certificate().envelope.hi(),
            Err(e)
                if super::super::frame_cost::at_the_least_band()
                    && super::super::frame_cost::envelope_escalates(&e, (1.0e-12, 2.0e-12)) =>
            {
                escalated += 1;
                continue;
            }
            Err(e) => panic!("{what}: interval certification refused: {e:?}"),
        };
        assert!(
            env_i >= worst,
            "{what}: the Interval envelope {env_i:e} covers the sampled {worst:e}"
        );
        // The stored line moved off the carrier, inside the band.
        let mut moved = (**p).clone();
        let (dp, dd) = (
            unit(&mut s) * (0.3 * b.zero()),
            unit(&mut s) * (0.1 * b.zero()),
        );
        let FramedCarrier::Line { point, dir, .. } = &mut moved.carrier else {
            unreachable!("matched above")
        };
        *point = *point + dp;
        *dir = *dir + dd / (t0.abs().max(t1.abs()).max(1.0));
        let moved_image = Pcurve::Projected(Box::new(moved.clone()));
        let worst = sampled(&moved_image, &carrier, &surf, t0, t1);
        if let Ok(cache) = PcurveCache::certify_projected(
            moved.clone(),
            t0,
            t1,
            &carrier,
            &surf,
            b,
            None::<geom_core::NoLane>,
        ) {
            let env = cache.certificate().envelope;
            assert!(
                env >= worst - slack,
                "{what}: moved, the f64 envelope {env:e} covers the sampled {worst:e}"
            );
        }
        let lift3 = |v: Vec3<f64>| Vec3::new(f(v.x), f(v.y), f(v.z));
        let FramedCarrier::Line {
            point,
            dir,
            origin: o,
            span,
        } = moved.carrier
        else {
            unreachable!("matched above")
        };
        let mut moved_i = super::super::projected::project(&ci, Some((f(t0), f(t1))), &si, b)
            .unwrap_or_else(|e| panic!("{what}: interval projection refused: {e:?}"));
        moved_i.carrier = FramedCarrier::Line {
            point: lift3(point),
            dir: lift3(dir),
            origin: f(o),
            span: f(span),
        };
        if let Ok(cache) = PcurveCache::certify_projected(
            moved_i,
            f(t0),
            f(t1),
            &ci,
            &si,
            b,
            None::<geom_core::NoLane>,
        ) {
            let env = cache.certificate().envelope.hi();
            assert!(
                env >= worst,
                "{what}: moved, the Interval envelope {env:e} covers the sampled {worst:e}"
            );
        }
    }
    // The skip is capped: the frame cost is a few far or long-levered
    // draws, so a sweep where most certificates escalate is a regression
    // the count would otherwise hide.
    assert!(
        4 * escalated <= reached,
        "{escalated} of {reached} Interval certificates escalated as the frame cost: \
         more than a quarter"
    );
    escalated
}

/// Rational quadratic arcs of the circle `c + r·(cos θ·e₁ + sin θ·e₂)`,
/// one per entry of `spans` (each `≤ 2π/3`), joined at double knots on
/// the parameter `[0, 1]`: one carrier sweeping their sum.
fn arcs(
    c: Point3<f64>,
    e1: Vec3<f64>,
    e2: Vec3<f64>,
    r: f64,
    a: f64,
    spans: &[f64],
) -> Curve3<f64> {
    let at = |th: f64| c + (e1 * th.cos() + e2 * th.sin()) * r;
    let mut ctl = vec![at(a)];
    let mut w = vec![1.0];
    let mut knots = vec![0.0, 0.0, 0.0];
    let mut from = a;
    for (j, span) in spans.iter().enumerate() {
        let h = 0.5 * span;
        ctl.push(c + (e1 * (from + h).cos() + e2 * (from + h).sin()) * (r / h.cos()));
        w.push(h.cos());
        from += span;
        ctl.push(at(from));
        w.push(1.0);
        if j + 1 < spans.len() {
            #[allow(clippy::cast_precision_loss)]
            let k = (j + 1) as f64 / spans.len() as f64;
            knots.extend([k, k]);
        }
    }
    knots.extend([1.0, 1.0, 1.0]);
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), ctl, w).unwrap(),
    ))
}

fn unit_sphere() -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// A tilted circle on the sphere of radius `r` about the origin, its
/// plane at `d` from the centre along `n` (`tilt` from the axis).
fn tilted_on(r: f64, tilt: f64, d: f64) -> Curve3<f64> {
    let n = Vec3::new(tilt.sin(), 0.0, tilt.cos());
    Curve3::circle(
        Point3::origin() + n * d,
        n,
        geom_core::Size::fixture((r * r - d * d).sqrt()),
        Vec3::new(tilt.cos(), 0.0, -tilt.sin()),
    )
}

/// The envelope of `c` over `[t0, t1]` on `surf`, derived and certified
/// at `f64` and at `Interval`.
fn certify_both(
    c: &Curve3<f64>,
    surf: &Surface<f64>,
    t0: f64,
    t1: f64,
) -> [Result<f64, PcurveCertifyError>; 2] {
    let b = band();
    let lane = crate::FittedLane::<f64>::certified();
    let at_f64 = super::super::chart_pcurve_over(c, t0, t1, surf, b).and_then(|image| {
        let Pcurve::Projected(p) = image else {
            unreachable!("a carrier with no closed form")
        };
        PcurveCache::certify_projected(*p, t0, t1, c, surf, b, Some(lane))
            .map(|cache| cache.certificate().envelope)
    });
    let (ci, si) = (lift(c), surf.fixture_at(geom_core::lift::Embed));
    let (i0, i1) = (Interval::from_f64(t0), Interval::from_f64(t1));
    let lane = crate::FittedLane::<Interval>::certified();
    let at_iv = super::super::chart_pcurve_over(&ci, i0, i1, &si, b).and_then(|image| {
        let Pcurve::Projected(p) = image else {
            unreachable!("a carrier with no closed form")
        };
        PcurveCache::certify_projected(*p, i0, i1, &ci, &si, b, Some(lane))
            .map(|cache| cache.certificate().envelope.hi())
    });
    [at_f64, at_iv]
}

/// **The period gate reads the sweep, not the piece boxes** (check 2).
/// A tilted circle that encircles the sphere's axis certifies over 0.7,
/// 0.8, 0.95 and a whole turn, at `f64` and at `Interval`, and so does a
/// whole turn of one that does not; a sweep past a turn refuses, on a
/// circle and on a net that winds 1.2 times around a cylinder.
#[test]
fn the_period_gate_reads_the_sweep_and_refuses_past_a_turn() {
    let sphere = unit_sphere();
    for (c, t1) in [
        (tilted_on(1.0, 0.3, 0.2), 0.7 * TAU),
        (tilted_on(1.0, 0.3, 0.2), 0.8 * TAU),
        (tilted_on(1.0, 0.3, 0.2), 0.95 * TAU),
        (tilted_on(1.0, 0.3, 0.2), TAU),
        (tilted_on(1.0, 1.2, 0.5), TAU),
    ] {
        for (scalar, got) in ["f64", "Interval"]
            .into_iter()
            .zip(certify_both(&c, &sphere, 0.0, t1))
        {
            let env = got.unwrap_or_else(|e| panic!("{scalar}, {t1}: {e:?}"));
            assert!(env <= band().zero(), "{scalar}, {t1}: envelope {env:e}");
        }
    }
    let past = tilted_on(1.0, 0.3, 0.2);
    let [got, _] = certify_both(&past, &sphere, 0.0, 1.05 * TAU);
    assert!(
        matches!(got, Err(PcurveCertifyError::AzimuthPeriodExceeded)),
        "a circle past a turn: {got:?}"
    );
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let winding = arcs(
        Point3::origin(),
        Vec3::unit_x(),
        Vec3::unit_y(),
        1.0,
        0.1,
        &[1.2 * TAU / 5.0; 5],
    );
    let [got, _] = certify_both(&winding, &cylinder, 0.0, 1.0);
    assert!(
        matches!(got, Err(PcurveCertifyError::AzimuthPeriodExceeded)),
        "a net winding 1.2 turns: {got:?}"
    );
}

/// **An edge reads only its own interval of the net** (C4: a span
/// reaching a pole refuses; the net's geometry past the edge's ends is
/// not the edge's). A great-circle arc whose far part runs over the
/// sphere's pole: an edge on its first fifth derives and certifies, and
/// the whole net refuses on the pole, at the mint, as the projected
/// lane's capability gap ("not yet", `general_lane_refusal`).
#[test]
fn an_edge_reads_only_its_own_interval_of_the_net() {
    let sphere = unit_sphere();
    let c = arc(
        Point3::origin(),
        Vec3::unit_x(),
        Vec3::new(0.0, 0.0, -1.0),
        1.0,
        0.6,
        1.4,
    );
    for (scalar, got) in ["f64", "Interval"]
        .into_iter()
        .zip(certify_both(&c, &sphere, 0.0, 0.2))
    {
        let env = got.unwrap_or_else(|e| panic!("{scalar}: the edge clear of the pole: {e:?}"));
        assert!(env <= band().zero(), "{scalar}: envelope {env:e}");
    }
    let [whole, _] = certify_both(&c, &sphere, 0.0, 1.0);
    assert!(
        matches!(
            whole,
            Err(PcurveCertifyError::NoGeneralLane {
                gap: crate::LaneGap::Pose { .. },
                ..
            } | PcurveCertifyError::Escalated {
                check: PcurveCheck::GeneralLane,
                ..
            })
        ),
        "the whole net over the pole: {whole:?}"
    );
}

/// The unit quarter circle in `z = 0` as 16 rational quadratic
/// sub-arcs joined at double knots `j/16`, every control from the
/// ninth sub-arc on (`t > ½`) scaled radially by `1 + h`: on the unit
/// cylinder over `[0, ½]`, and the circle of radius `1 + h` — exactly
/// `h` off it — over `(½, 1]`.
fn quarter_off_past_half(h: f64) -> Curve3<f64> {
    let n = 16_usize;
    #[allow(clippy::cast_precision_loss)]
    let span = FRAC_PI_2 / n as f64;
    let half = 0.5 * span;
    let mut ctl = vec![Point3::new(1.0, 0.0, 0.0)];
    let mut w = vec![1.0];
    let mut knots = vec![0.0, 0.0, 0.0];
    for j in 0..n {
        #[allow(clippy::cast_precision_loss)]
        let a = span * j as f64;
        let m = a + half;
        ctl.push(Point3::new(m.cos() / half.cos(), m.sin() / half.cos(), 0.0));
        w.push(half.cos());
        ctl.push(Point3::new((a + span).cos(), (a + span).sin(), 0.0));
        w.push(1.0);
        if j + 1 < n {
            #[allow(clippy::cast_precision_loss)]
            let k = (j + 1) as f64 / n as f64;
            knots.extend([k, k]);
        }
    }
    knots.extend([1.0, 1.0, 1.0]);
    // Control 16 is `C(½)`, shared by the eighth and ninth sub-arcs.
    for p in &mut ctl[17..] {
        *p = Point3::new(p.x * (1.0 + h), p.y * (1.0 + h), 0.0);
    }
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), ctl, w).unwrap(),
    ))
}

/// **A spline edge's incidence reads only the knot spans its interval
/// meets** (`net_incidence`'s `met`). A carrier on the cylinder over
/// `[0, ½]` and `h` off it past `½`: the edge over `[0, ½]` certifies
/// inside the band at `f64` and `Interval`, and the edge over `[0, 1]`
/// reads the offset, or refuses.
#[test]
fn a_spline_edges_incidence_reads_only_the_spans_its_interval_meets() {
    let h = 1e-4;
    let c = quarter_off_past_half(h);
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    for (scalar, got) in ["f64", "Interval"]
        .into_iter()
        .zip(certify_both(&c, &cylinder, 0.0, 0.5))
    {
        let env = got.unwrap_or_else(|e| panic!("{scalar}: the edge on the cylinder: {e:?}"));
        assert!(env <= band().zero(), "{scalar}: envelope {env:e}");
    }
    for (scalar, got) in ["f64", "Interval"]
        .into_iter()
        .zip(certify_both(&c, &cylinder, 0.0, 1.0))
    {
        assert!(
            got.as_ref().is_err() || got.as_ref().is_ok_and(|&env| env >= h * (1.0 - 1e-6)),
            "{scalar}: the whole net, {h:e} off past ½: {got:?}"
        );
    }
}

/// A carrier at distance exactly `delta` from `surf`, on each chart:
/// the plane's segment, a cylinder's, sphere's and torus's parallel
/// circles moved off along the normal, a cone rim moved off its
/// generator (its arc near azimuth 45°, where a radial floor read off
/// the box's corners is least tight).
fn parallel(chart: Chart, delta: f64) -> (Surface<f64>, Curve3<f64>) {
    let (z, x, y) = (Vec3::unit_z(), Vec3::unit_x(), Vec3::unit_y());
    match chart {
        Chart::Plane => (
            Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), z, x),
            },
            segment(Point3::new(0.1, 0.2, delta), Point3::new(1.3, -0.4, delta)),
        ),
        Chart::Cylinder => (
            Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), z, x),
                radius: geom::Radius::fixture(1.3, geom_core::Tol::witness()),
            },
            arc(Point3::new(0.0, 0.0, 0.2), x, y, 1.3 + delta, 0.4, 1.5),
        ),
        Chart::Sphere => {
            let (r, phi) = (1.1 + delta, 0.5_f64);
            (
                Surface::Sphere {
                    frame: geom::Frame::new(Point3::origin(), z, x),
                    radius: geom::Radius::fixture(1.1, geom_core::Tol::witness()),
                },
                arc(
                    Point3::new(0.0, 0.0, r * phi.sin()),
                    x,
                    y,
                    r * phi.cos(),
                    0.4,
                    1.5,
                ),
            )
        }
        Chart::Cone => {
            let alpha = 0.6_f64;
            let z0 = 1.0;
            (
                Surface::Cone {
                    frame: geom::Frame::new(Point3::origin(), z, x),
                    half_angle: geom::HalfAngle::fixture(alpha),
                },
                arc(
                    Point3::new(0.0, 0.0, z0),
                    x,
                    y,
                    z0 * alpha.tan() + delta / alpha.cos(),
                    0.7,
                    0.17,
                ),
            )
        }
        Chart::Torus => {
            let (big, small, v) = (1.2, 0.4_f64, 0.7_f64);
            (
                Surface::Torus {
                    frame: geom::Frame::new(Point3::origin(), z, x),
                    ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
                },
                arc(
                    Point3::new(0.0, 0.0, (small + delta) * v.sin()),
                    x,
                    y,
                    big + (small + delta) * v.cos(),
                    0.4,
                    1.5,
                ),
            )
        }
    }
}

/// **Each chart's metre conversion is tight**: a carrier at distance
/// exactly `δ` from the chart has an incidence term in `[δ, 1.5·δ]` —
/// sound, and within a factor well under 2 of the truth, so a halved or
/// a loosened conversion goes red. On every chart, and for a tilted
/// circle `δ` off a sphere through its closed form.
#[test]
fn each_charts_conversion_is_tight_on_a_parallel_carrier() {
    let b = band();
    let lane = crate::FittedLane::<f64>::certified();
    for chart in CHARTS {
        for delta in [1e-6, 1e-4] {
            let (surf, c) = parallel(chart, delta);
            let image = project(&c, None, &surf, b).unwrap_or_else(|e| panic!("{chart:?}: {e:?}"));
            let pcurve = Pcurve::Projected(Box::new(image.clone()));
            let boxed = pcurve.chart_box(0.0, 1.0);
            let terms = projected_envelope(
                &image,
                0.0,
                1.0,
                &boxed,
                &c,
                &surf,
                b,
                Some(lane),
                crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
            )
            .map(|(terms, _)| terms)
            .unwrap_or_else(|e| panic!("{chart:?}: {e:?}"));
            let incidence = terms.0[EnvelopeTerm::Incidence.slot()];
            assert!(
                incidence >= delta * (1.0 - 1e-6) && incidence <= 1.5 * delta,
                "{chart:?} δ {delta:e}: incidence {incidence:e}"
            );
            let sup = sampled(&pcurve, &c, &surf, 0.0, 1.0);
            assert!(terms.total() >= sup * (1.0 - 1e-9), "{chart:?} δ {delta:e}");
        }
    }
    let sphere = unit_sphere();
    for delta in [1e-6, 1e-4] {
        let c = tilted_on(1.0 + delta, 0.7, 0.3);
        let image = project(&c, Some((0.3, 2.1)), &sphere, b).expect("clear of the poles");
        let pcurve = Pcurve::Projected(Box::new(image.clone()));
        let boxed = pcurve.chart_box(0.3, 2.1);
        let terms = projected_envelope(
            &image,
            0.3,
            2.1,
            &boxed,
            &c,
            &sphere,
            b,
            None::<geom_core::NoLane>,
            crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
        )
        .map(|(terms, _)| terms)
        .expect("a circle reads no door");
        let incidence = terms.0[EnvelopeTerm::Incidence.slot()];
        assert!(
            incidence >= delta * (1.0 - 1e-6) && incidence <= 1.5 * delta,
            "a circle δ {delta:e} off the sphere: incidence {incidence:e}"
        );
    }
}

/// **The conversions read the floors they state** (white box): on a
/// hull of one piece and one part, each chart's incidence is exactly its
/// formula on the part's own floors — the cone's lever from the twin's
/// angle on the stored nappe, `(σz)_min` read on that nappe — and the
/// Lipschitz floor is the part's `ρ_min` less the stored net's distance;
/// a lever on the wrong side refuses on the lever, and an uncertified
/// part refuses.
#[test]
fn each_conversion_reads_its_stated_floors() {
    use super::super::projected::{PieceHull, ProjectedHull, SpanHull, net_incidence};
    let b = band();
    let (f, d) = (1e-3, 0.25);
    let hull = |rho_lo: f64, z: (f64, f64)| ProjectedHull {
        pieces: vec![PieceHull {
            x_lo: 1.0,
            tube_lo: 1.0,
        }],
        spans: vec![SpanHull {
            range: (0.0, 1.0),
            f_sup: f,
            rho_lo,
            rho_hi: rho_lo + 0.5,
            z,
            meters: f64::NAN,
            floors: (0.0, 0.0),
            signed: (f64::NAN, f64::NAN),
        }],
    };
    let close = |got: f64, want: f64| (got - want).abs() <= 1e-12 * want.abs();
    let alpha = 0.6_f64;
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(alpha),
    };
    let (inc, floor) = net_incidence(
        &hull(1.0, (0.5, 2.0)),
        (0.0, 1.0),
        crate::pcurve_cache::projected::Locus::Nappe(crate::Nappe::Opening),
        &cone,
        d,
        b,
    )
    .expect("a positive lever");
    let lever = alpha.cos() + 0.5 * alpha.sin();
    assert!(
        close(inc, f / lever) && close(floor, 1.0 - d),
        "cone: {inc:e}, {floor}"
    );
    let mirror = net_incidence(
        &hull(0.1, (0.5, 2.0)),
        (0.0, 1.0),
        crate::pcurve_cache::projected::Locus::Nappe(crate::Nappe::Mirror),
        &cone,
        d,
        b,
    );
    assert!(
        matches!(
            mirror,
            Err(PcurveCertifyError::SectorRefused {
                channel: SectorChannel::Lever,
                ..
            })
        ),
        "{mirror:?}"
    );
    let rho = 0.9;
    for (surf, want) in [
        (
            Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            f / (1.0 + rho.max(1.0 - f)),
        ),
        (
            Surface::Sphere {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            f / (1.0 + rho.max(1.0 - f)),
        ),
        (
            Surface::Torus {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                ring: geom::RingTorus::fixture(1.2, 0.4, geom_core::Tol::witness()),
            },
            {
                let outer = (rho + 1.2_f64).powi(2) - 0.4_f64.powi(2);
                let first = f / (0.4 * outer);
                f / ((0.4 + (0.4 - first).max(0.0)) * outer)
            },
        ),
    ] {
        let (inc, floor) = net_incidence(
            &hull(rho, (0.0, 0.0)),
            (0.0, 1.0),
            crate::pcurve_cache::projected::Locus::Carrier,
            &surf,
            d,
            b,
        )
        .unwrap_or_else(|e| panic!("{surf:?}: {e:?}"));
        assert!(close(inc, want), "{surf:?}: {inc:e} against {want:e}");
        assert!(close(floor, rho - d), "{surf:?}: floor {floor}");
    }
    let mut uncertified = hull(1.0, (0.5, 2.0));
    uncertified.spans[0].f_sup = f64::NAN;
    let got = net_incidence(
        &uncertified,
        (0.0, 1.0),
        crate::pcurve_cache::projected::Locus::Nappe(crate::Nappe::Opening),
        &cone,
        d,
        b,
    );
    assert!(
        matches!(got, Err(PcurveCertifyError::ImageMismatch { .. })),
        "{got:?}"
    );
}

/// **The stored chart scalars, frame and deck are bounded**: a row whose
/// stored cone angle, torus major radius, circle frame or `v` offset is
/// moved off the chart's dominates its sampled displacement, so a term
/// that dropped any of them goes red.
#[test]
fn moved_stored_scalars_are_dominated() {
    use super::super::projected::ProjectedChart;
    let b = band();
    let lane = crate::FittedLane::<f64>::certified();
    // The cone's stored angle moves its foot along the generator at
    // second order on the cone (the slant is stationary in the angle
    // there), so its move is the larger one.
    let (eta, cone_eta) = (1e-6, 1e-3);
    let check = |what: &str,
                 image: super::super::projected::ProjectedImage<f64>,
                 c: &Curve3<f64>,
                 surf: &Surface<f64>,
                 t0: f64,
                 t1: f64| {
        let pcurve = Pcurve::Projected(Box::new(image.clone()));
        let boxed = pcurve.chart_box(t0, t1);
        let env = projected_envelope(
            &image,
            t0,
            t1,
            &boxed,
            c,
            surf,
            b,
            Some(lane),
            crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
        )
        .map(|(terms, _)| terms)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .total();
        let sup = sampled(&pcurve, c, surf, t0, t1);
        assert!(sup > 1e-8, "{what}: the move is real ({sup:e})");
        assert!(
            env >= sup * (1.0 - 1e-9),
            "{what}: envelope {env:e} under {sup:e}"
        );
    };
    let (surf, c) = parallel(Chart::Cone, 0.0);
    let mut image = project(&c, None, &surf, b).unwrap();
    if let ProjectedChart::Cone {
        ref mut sin,
        ref mut cos,
        ..
    } = image.chart
    {
        (*sin, *cos) = (0.6 + cone_eta).sin_cos();
    }
    check("the cone's stored angle", image, &c, &surf, 0.0, 1.0);
    let (surf, c) = parallel(Chart::Torus, 0.0);
    let mut image = project(&c, None, &surf, b).unwrap();
    if let ProjectedChart::Torus { ref mut major } = image.chart {
        *major += eta;
    }
    check(
        "the torus's stored major radius",
        image,
        &c,
        &surf,
        0.0,
        1.0,
    );
    let (surf, c) = parallel(Chart::Cylinder, 0.0);
    let mut image = project(&c, None, &surf, b).unwrap();
    image.v_off += eta;
    check("the cylinder's v offset", image, &c, &surf, 0.0, 1.0);
    let sphere = unit_sphere();
    let c = tilted_on(1.0, 0.7, 0.3);
    let mut image = project(&c, Some((0.3, 2.1)), &sphere, b).unwrap();
    if let FramedCarrier::Conic { ref mut centre, .. } = image.carrier {
        *centre = *centre + Vec3::new(eta, -eta, eta);
    }
    check("the circle's stored centre", image, &c, &sphere, 0.3, 2.1);
}

/// A net's one-piece image (a 120° arc in one knot span) with its
/// branch centre turned a half period: `atan2`'s cut then lies inside
/// the piece, where the image jumps a period, which `S` cannot see. On
/// a torus the arc is a meridian and the turned centre the tube angle's.
fn turned_piece_refusal(torus: bool) -> PcurveCertifyError {
    let b = band();
    let sweep = 120f64.to_radians();
    let (surf, c) = if torus {
        (
            Surface::Torus {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                ring: geom::RingTorus::fixture(1.2, 0.4, geom_core::Tol::witness()),
            },
            arc(
                Point3::new(1.2, 0.0, 0.0),
                Vec3::unit_x(),
                Vec3::unit_z(),
                0.4,
                -0.5 * sweep,
                sweep,
            ),
        )
    } else {
        (
            Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            arc(
                Point3::origin(),
                Vec3::unit_x(),
                Vec3::unit_y(),
                1.0,
                -0.5 * sweep,
                sweep,
            ),
        )
    };
    let mut image = project(&c, None, &surf, b).expect("on the chart");
    assert_eq!(image.pieces(), 1, "a 120° arc holds one sector");
    if torus {
        image.tube[0].0 += 2;
    } else {
        image.azimuth[0].0 += 2;
    }
    let lane = crate::FittedLane::<f64>::certified();
    PcurveCache::certify_projected(image, 0.0, 1.0, &c, &surf, b, Some(lane))
        .expect_err("the cut inside the piece")
}

/// A net's image merged onto one branch centre whose half-plane its
/// arc grazes: a 120° arc in one knot span starting `1e-14` short of the
/// branch's boundary (the azimuth's, or on a torus the tube angle's on a
/// meridian), imaged on several pieces and then stored on one. The
/// image is continuous and its sweep is a third of a turn, so only the
/// sector condition, decided against the band, refuses it.
fn grazing_piece_refusal(torus: bool) -> PcurveCertifyError {
    let b = band();
    let (from, sweep) = (-FRAC_PI_2 + 1e-14, 120f64.to_radians());
    let (surf, c) = if torus {
        (
            Surface::Torus {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                ring: geom::RingTorus::fixture(1.2, 0.4, geom_core::Tol::witness()),
            },
            arc(
                Point3::new(1.2, 0.0, 0.0),
                Vec3::unit_x(),
                Vec3::unit_z(),
                0.4,
                from,
                sweep,
            ),
        )
    } else {
        (
            Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            arc(
                Point3::origin(),
                Vec3::unit_x(),
                Vec3::unit_y(),
                1.0,
                from,
                sweep,
            ),
        )
    };
    let mut image = project(&c, None, &surf, b).expect("on the chart");
    image.breaks = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    image.azimuth = vec![geom::Quarter(0)];
    if torus {
        image.tube = vec![geom::Quarter(0)];
    }
    let lane = crate::FittedLane::<f64>::certified();
    PcurveCache::certify_projected(image, 0.0, 1.0, &c, &surf, b, Some(lane))
        .expect_err("a piece grazing its half-plane")
}

/// **A piece grazing its half-plane refuses its sector**, on the
/// azimuth and on a torus's tube angle: the one row only the sector
/// condition reads (a piece across the cut is also over the period).
#[test]
fn a_piece_grazing_its_half_plane_refuses_its_sector() {
    for (torus, channel) in [(false, SectorChannel::Azimuth), (true, SectorChannel::Tube)] {
        let err = grazing_piece_refusal(torus);
        assert!(
            matches!(err, PcurveCertifyError::SectorRefused { channel: c, .. } if c == channel),
            "{channel:?}: {err:?}"
        );
    }
}

/// **A τ jump inside a piece, and one at a break, refuse.** A piece
/// whose branch centre puts the azimuth's cut inside it, or the tube
/// angle's on a torus, refuses its sector (the image jumps a period
/// there and `S` cannot see it); a last piece turned a whole period
/// refuses the branch at the break, though each piece holds its own
/// sector.
#[test]
fn a_period_jump_inside_a_piece_or_at_a_break_refuses() {
    // The cut inside the piece: a period gate reads the jump first, a
    // sweep of a whole period, and the sector refuses it where no gate
    // runs first ([`a_piece_grazing_its_half_plane_refuses_its_sector`]).
    for torus in [false, true] {
        let err = turned_piece_refusal(torus);
        assert!(
            matches!(
                err,
                PcurveCertifyError::AzimuthPeriodExceeded
                    | PcurveCertifyError::TubePeriodExceeded
                    | PcurveCertifyError::SectorRefused {
                        channel: SectorChannel::Azimuth | SectorChannel::Tube,
                        ..
                    }
            ),
            "torus {torus}: {err:?}"
        );
    }
    let b = band();
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    // A sweep that DEcreases, so the last piece turned a whole period up
    // lands a whole period above the joint it leaves, and the image's
    // sweep reads exactly a period: the gate lets it pass, and only the
    // branch condition reads the jump.
    let c = arcs(
        Point3::origin(),
        Vec3::unit_x(),
        Vec3::new(0.0, -1.0, 0.0),
        1.0,
        0.3,
        &[1.0, 1.0],
    );
    let image = project(&c, None, &cylinder, b).expect("on the cylinder");
    let mut turned = image.clone();
    turned.azimuth.last_mut().unwrap().0 += 4;
    let lane = crate::FittedLane::<f64>::certified();
    let err = PcurveCache::certify_projected(turned, 0.0, 1.0, &c, &cylinder, b, Some(lane))
        .expect_err("a whole-turn jump at a break");
    assert!(
        matches!(
            err,
            PcurveCertifyError::SectorRefused {
                channel: SectorChannel::Branch,
                ..
            }
        ),
        "{err:?}"
    );
}

/// **The plane's envelope dominates**: a cubic whose middle controls
/// leave the plane, against its densely sampled distance from it.
#[test]
fn the_plane_envelope_dominates_a_carrier_off_the_plane() {
    let b = band();
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let h = 1e-3;
    let c = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.3, 0.2, h),
                Point3::new(0.7, -0.1, h),
                Point3::new(1.0, 0.1, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap(),
    ));
    let image = project(&c, None, &plane, b).expect("a plane takes every net");
    let pcurve = Pcurve::Projected(Box::new(image.clone()));
    let boxed = pcurve.chart_box(0.0, 1.0);
    let env = projected_envelope(
        &image,
        0.0,
        1.0,
        &boxed,
        &c,
        &plane,
        b,
        None::<geom_core::NoLane>,
        crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
    )
    .map(|(terms, _)| terms)
    .expect("the plane reads no door")
    .total();
    let dense =
        super::super::harmonic_sup_rows::sampled_residual(&pcurve, (0.0, 1.0), &c, &plane, 2048);
    assert!(
        env >= dense && dense > 0.5 * h,
        "envelope {env:e}, dense {dense:e}"
    );
}

/// **The cone's lever reads the smallest `σz` of a part** (behaviour,
/// not formula). A segment near the apex whose distance from the cone
/// falls from `d` to zero across the first incidence part while the
/// lever `ρ cos α + σz sin α` grows thirteenfold: `|f| = distance ·
/// lever` peaks inside the part, so a lever read at the part's largest
/// `σz` divides the peak by about half the part's growth. The incidence
/// term of the edge over that part alone — the carrier's distance from
/// the chart — dominates the sampled displacement, `d` at its start.
#[test]
fn a_cone_carrier_leaving_the_apex_is_dominated() {
    let b = band();
    let lane = crate::FittedLane::<f64>::certified();
    let alpha = 0.6_f64;
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(alpha),
    };
    let generator = Vec3::new(alpha.sin(), 0.0, alpha.cos());
    let normal = Vec3::new(alpha.cos(), 0.0, -alpha.sin());
    let d = 1e-3;
    // On the cone at `t = 1/8`, the end of the first of the knot span's
    // `INCIDENCE_CUTS` parts.
    let c = segment(
        Point3::origin() + generator * 0.02 + normal * d,
        Point3::origin() + generator * 2.02 - normal * (7.0 * d),
    );
    let (t0, t1) = (0.0, 0.125);
    let image = project(&c, None, &cone, b).unwrap();
    let pcurve = Pcurve::Projected(Box::new(image.clone()));
    let sup = sampled(&pcurve, &c, &cone, t0, t1);
    assert!((sup - d).abs() < 1e-9, "the start is {d:e} off: {sup:e}");
    let boxed = pcurve.chart_box(t0, t1);
    let terms = projected_envelope(
        &image,
        t0,
        t1,
        &boxed,
        &c,
        &cone,
        b,
        Some(lane),
        crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
    )
    .map(|(terms, _)| terms)
    .expect("the lever is positive on the nappe");
    let incidence = terms.0[EnvelopeTerm::Incidence.slot()];
    assert!(
        incidence >= sup * (1.0 - 1e-9),
        "incidence {incidence:e} under the displacement {sup:e}"
    );
}

/// **A part's uncertified bound refuses where the edge reads it, and
/// only there** (behaviour, on the lane's own hull). The hull of a
/// spline on the cylinder; a part's composite bound or floor made NaN
/// inside the edge's interval refuses, and the same past the edge's
/// end is not the edge's.
#[test]
fn an_uncertified_part_refuses_only_inside_the_edges_interval() {
    let b = band();
    let lane = crate::FittedLane::<f64>::certified();
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let c = quarter_off_past_half(0.0);
    let image = project(&c, None, &cylinder, b).unwrap();
    let FramedCarrier::Net(net) = &image.carrier else {
        unreachable!("a spline carrier")
    };
    let twin = super::super::orthonormal_chart(&cylinder);
    let hull = lane
        .projected_hull(
            &image,
            net,
            &twin,
            crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
            &[],
        )
        .unwrap();
    let edge = (0.0, 0.5);
    let read = |hull: &super::super::projected::ProjectedHull| {
        super::super::projected::net_incidence(hull, edge, image.chart.locus(), &twin, 0.0, b)
    };
    let (clean, _) = read(&hull).expect("the clean hull");
    assert!(clean <= b.zero(), "{clean:e}");
    let inside = hull.spans.iter().position(|s| s.range.1 <= 0.5).unwrap();
    let past = hull.spans.iter().position(|s| s.range.0 >= 0.5).unwrap();
    for poison in [
        |s: &mut super::super::projected::SpanHull| s.f_sup = f64::NAN,
        |s: &mut super::super::projected::SpanHull| s.rho_lo = f64::NAN,
    ] {
        let mut h = hull.clone();
        poison(&mut h.spans[past]);
        read(&h).expect("an uncertified part past the edge's end is not the edge's");
        let mut h = hull.clone();
        poison(&mut h.spans[inside]);
        let got = read(&h);
        assert!(
            matches!(got, Err(PcurveCertifyError::ImageMismatch { .. })),
            "an uncertified part the edge reads: {got:?}"
        );
    }
}

/// **A met piece's uncertified sector bound escalates** (behaviour, on
/// the lane's own hull). The hull of a spline on the torus; each
/// piece's azimuth and tube bounds decide; either made NaN — what the
/// hull lane reads for a bracket that does not certify — escalates the
/// sector check rather than passing it.
#[test]
fn an_uncertified_sector_bound_escalates() {
    use super::super::projected::hull_sector;
    let b = band();
    let lane = crate::FittedLane::<f64>::certified();
    let (torus, c) = parallel(Chart::Torus, 0.0);
    let image = project(&c, None, &torus, b).unwrap();
    let FramedCarrier::Net(net) = &image.carrier else {
        unreachable!("a spline carrier")
    };
    let twin = super::super::orthonormal_chart(&torus);
    let hull = lane
        .projected_hull(
            &image,
            net,
            &twin,
            crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
            &[],
        )
        .unwrap();
    for (k, piece) in hull.pieces.iter().enumerate() {
        hull_sector(
            piece,
            k,
            &image.chart,
            super::super::projected::Positivity::Metres,
            b,
        )
        .expect("the clean hull's sectors hold");
    }
    for poison in [
        |p: &mut super::super::projected::PieceHull| p.x_lo = f64::NAN,
        |p: &mut super::super::projected::PieceHull| p.tube_lo = f64::NAN,
    ] {
        let mut piece = hull.pieces[0];
        poison(&mut piece);
        let got = hull_sector(
            &piece,
            0,
            &image.chart,
            super::super::projected::Positivity::Metres,
            b,
        );
        assert!(
            matches!(
                got,
                Err(PcurveCertifyError::Escalated {
                    check: PcurveCheck::Sector,
                    ..
                })
            ),
            "{got:?}"
        );
    }
}

/// **A corrupt net escalates its sector wherever the bad control's
/// support reaches** (behaviour, through the lane, at the `f64` lane's
/// scalar). The torus spline's stored net with one control's coordinate
/// poison, which the lane's crossing into certification arithmetic
/// refuses: the piece it lies on escalates its sector check, whichever
/// channel the poison sits in.
#[test]
fn the_hull_lane_reads_an_uncertified_control_as_escalating() {
    use super::super::projected::hull_sector;
    let b = band();
    let lane = crate::FittedLane::<f64>::certified();
    let (torus, c) = parallel(Chart::Torus, 0.0);
    let mut image = project(&c, None, &torus, b).unwrap();
    let FramedCarrier::Net(net) = &image.carrier else {
        unreachable!("a spline carrier")
    };
    let mut control = net.control().to_vec();
    control[1].x = f64::NAN;
    let corrupt = NurbsCurve3::new(
        net.knots_f64_interim().clone(),
        control,
        net.weights().to_vec(),
    )
    .unwrap();
    image.carrier = FramedCarrier::Net(Arc::new(corrupt.clone()));
    let twin = super::super::orthonormal_chart(&torus);
    let hull = lane
        .projected_hull(
            &image,
            &corrupt,
            &twin,
            crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
            &[],
        )
        .unwrap();
    let got = hull_sector(
        &hull.pieces[0],
        0,
        &image.chart,
        super::super::projected::Positivity::Metres,
        b,
    );
    assert!(
        matches!(
            got,
            Err(PcurveCertifyError::Escalated {
                check: PcurveCheck::Sector,
                ..
            })
        ),
        "{got:?}"
    );
}

/// **A corrupt net escalates the azimuth sector off the torus**
/// (behaviour, through the lane, at the `f64` lane's scalar). The
/// cylinder spline's stored net with one control poison in every
/// coordinate: the piece it lies on reads no tube channel, so its
/// azimuth bound alone must escalate, not clear the sector.
#[test]
fn a_corrupt_net_escalates_the_azimuth_sector_on_a_cylinder() {
    use super::super::projected::hull_sector;
    let b = band();
    let lane = crate::FittedLane::<f64>::certified();
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let c = quarter_off_past_half(0.0);
    let mut image = project(&c, None, &cylinder, b).unwrap();
    let FramedCarrier::Net(net) = &image.carrier else {
        unreachable!("a spline carrier")
    };
    let mut control = net.control().to_vec();
    control[1] = Point3::new(f64::NAN, f64::NAN, f64::NAN);
    let corrupt = NurbsCurve3::new(
        net.knots_f64_interim().clone(),
        control,
        net.weights().to_vec(),
    )
    .unwrap();
    image.carrier = FramedCarrier::Net(Arc::new(corrupt.clone()));
    let twin = super::super::orthonormal_chart(&cylinder);
    let hull = lane
        .projected_hull(
            &image,
            &corrupt,
            &twin,
            crate::pcurve_cache::Parts::Each(crate::pcurve_cache::projected::INCIDENCE_CUTS),
            &[],
        )
        .unwrap();
    assert!(hull.pieces[0].x_lo.is_nan(), "{:?}", hull.pieces[0]);
    let got = hull_sector(
        &hull.pieces[0],
        0,
        &image.chart,
        super::super::projected::Positivity::Metres,
        b,
    );
    assert!(
        matches!(
            got,
            Err(PcurveCertifyError::Escalated {
                check: PcurveCheck::Sector,
                ..
            })
        ),
        "{got:?}"
    );
}

/// **A spline net the projected lane cannot partition ends "not yet"**,
/// as a circle's lane choice does (`general_lane_refusal`, read from both
/// of `chart_image`'s calls of the lane): the net's projected image is its
/// only lane, and a sector that lane cannot find is the lane's capability
/// gap, not the description's defect. Nets near a sphere's pole and a
/// cone's apex, minted through `chart_pcurve`:
///
/// - a meridian arc over the pole, and one passing mid-band beside it;
/// - a ruling segment through the apex, from one nappe to the other, and
///   a rim arc at a mid-band height, where the cone's nappe is read.
///
/// Every outcome, at `f64` and at `Interval`, is an image or a "not yet"
/// ending with no defect and no tolerance in it; and on each chart at
/// least one pose reaches the lane's own refusal, so a spline arm that
/// skips the relabel (its `SectorRefused` ends as a defect) reds the row.
#[test]
fn a_spline_net_the_projected_lane_cannot_partition_ends_not_yet() {
    use crate::recourse::Reading;
    let b = band();
    let mid = 0.5 * (b.zero() + b.escalate());
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let half_angle = 0.5_f64;
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(half_angle),
    };
    // The beside-the-pole arc's plane is turned `mid` off the axis, so its
    // nearest approach to the pole is `mid`.
    let beside = Vec3::new(0.0, mid.sin(), mid.cos());
    let ruling = Vec3::new(half_angle.sin(), 0.0, half_angle.cos());
    type Nets = Vec<(&'static str, Curve3<f64>)>;
    let charts: [(&str, &Surface<f64>, Nets); 2] = [
        (
            "sphere",
            &sphere,
            vec![
                (
                    "a meridian arc over the pole",
                    arc(
                        Point3::origin(),
                        Vec3::unit_x(),
                        Vec3::unit_z(),
                        1.0,
                        FRAC_PI_2 - 0.4,
                        0.8,
                    ),
                ),
                (
                    "an arc mid-band beside the pole",
                    arc(
                        Point3::origin(),
                        Vec3::unit_x(),
                        beside,
                        1.0,
                        FRAC_PI_2 - 0.4,
                        0.8,
                    ),
                ),
            ],
        ),
        (
            "cone",
            &cone,
            vec![
                (
                    "a ruling segment through the apex",
                    segment(
                        Point3::origin() - ruling * 0.5,
                        Point3::origin() + ruling * 0.5,
                    ),
                ),
                (
                    "a rim arc at a mid-band height",
                    arc(
                        Point3::new(0.0, 0.0, mid),
                        Vec3::unit_x(),
                        Vec3::unit_y(),
                        mid * half_angle.tan(),
                        0.3,
                        1.0,
                    ),
                ),
            ],
        ),
    ];
    let mut wrong = Vec::new();
    for (chart, surface, nets) in charts {
        let mut lane_gaps = 0;
        for (what, net) in nets {
            for (lane, got) in [
                ("f64", crate::chart_pcurve(&net, surface, b).map(|_| ())),
                (
                    "Interval",
                    crate::chart_pcurve(
                        &lift(&net),
                        &surface.fixture_at(geom_core::lift::Embed),
                        b,
                    )
                    .map(|_| ()),
                ),
            ] {
                let Err(e) = got else { continue };
                if matches!(
                    e,
                    PcurveCertifyError::Escalated {
                        check: PcurveCheck::GeneralLane,
                        ..
                    } | PcurveCertifyError::NoGeneralLane {
                        gap: crate::LaneGap::Pose { .. },
                        ..
                    }
                ) {
                    lane_gaps += 1;
                }
                for reading in [Reading::Build, Reading::AtRest] {
                    let ending = e.ending(reading);
                    if !ending.starts_with(geom_core::NOT_YET_ENDING)
                        || ending.contains("defect")
                        || ending.contains("tolerance")
                    {
                        wrong.push(format!(
                            "{chart}, {what} at {lane}, {reading:?}: {e:?} ends {ending}"
                        ));
                    }
                }
            }
        }
        if lane_gaps == 0 {
            wrong.push(format!("{chart}: no net reached the lane's own refusal"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A pole-ended image's envelope dominates its displacement.** Random
/// spheres, each cut by a random plane through its north pole: an arc of
/// the circle leaving the pole, one arriving at it, or the whole circle
/// from the pole round to it, its pole end stated. Each certifies at
/// `f64` and at `Interval`, and each certificate's envelope is at least the
/// densely sampled `|S(P(t)) − C(t)|`. A counterexample search.
#[test]
fn a_pole_ended_images_envelope_dominates_its_displacement() {
    let mut s = fuzz::start("projected_pole_end");
    for _ in 0..fuzz::scaled(24) {
        let sphere = surface(Chart::Sphere, &mut s);
        let Surface::Sphere { frame, radius } = sphere else {
            unreachable!()
        };
        let (center, axis) = (frame.origin(), frame.axis());
        let pole = center + axis * radius.get();
        // A plane through the pole at least a little off the axis, so the
        // section is no meridian, and off tangency, so it is a circle.
        let n = loop {
            let n = unit(&mut s);
            let lean = n.cross(axis).norm();
            if lean > 0.05 && n.dot(axis).abs() > 0.05 {
                break n;
            }
        };
        let d = n.dot(pole - center);
        let centre = center + n * d;
        let r = (radius.get() * radius.get() - d * d).sqrt();
        let u_ref = (pole - centre).normalize();
        let circle = Curve3::circle(centre, n, geom_core::Size::fixture(r), u_ref);
        let length = s.range(0.3, TAU);
        let (span, ends) = match s.range(0.0, 3.0) as u32 {
            0 => ((0.0, length), (true, false)),
            1 => ((-length, 0.0), (false, true)),
            _ => ((0.0, TAU), (true, true)),
        };
        let ends = super::super::SingularEnds {
            start: ends.0,
            end: ends.1,
        };
        let b = band();
        let image = super::super::chart_pcurve_over_ends(&circle, span.0, span.1, ends, &sphere, b)
            .unwrap_or_else(|e| {
                panic!(
                    "{span:?} {ends:?}: the arc images, got {e:?} — {}",
                    fuzz::replay()
                )
            });
        let cache = PcurveCache::certify(image.clone(), span.0, span.1, &circle, &sphere, b)
            .unwrap_or_else(|e| {
                panic!(
                    "{span:?} {ends:?}: f64 certifies, got {e:?} — {}",
                    fuzz::replay()
                )
            });
        let sup = sampled(&image, &circle, &sphere, span.0, span.1);
        assert!(
            cache.certificate().envelope >= sup * (1.0 - 1e-9) - 1e-15,
            "{span:?} {ends:?}: f64 envelope {:e} under sampled {sup:e} — {}",
            cache.certificate().envelope,
            fuzz::replay()
        );
        let (ci, si) = (lift(&circle), sphere.fixture_at(geom_core::lift::Embed));
        let (i0, i1) = (Interval::from_f64(span.0), Interval::from_f64(span.1));
        let certified = super::super::chart_pcurve_over_ends(&ci, i0, i1, ends, &si, b)
            .and_then(|image| PcurveCache::certify(image, i0, i1, &ci, &si, b))
            .unwrap_or_else(|e| {
                panic!(
                    "{span:?} {ends:?}: interval certifies, got {e:?} — {}",
                    fuzz::replay()
                )
            });
        let envelope = certified.certificate().envelope.hi();
        assert!(
            envelope >= sup * (1.0 - 1e-9) - 1e-15,
            "{span:?} {ends:?}: interval envelope {envelope:e} under sampled {sup:e} — {}",
            fuzz::replay()
        );
    }
}

/// **The signed divisor is the factor `f = d·D`, per kind**: at points
/// inside and outside each surface, the canonical form `f`, the surface's
/// signed distance `d` (closed form) and `Meters::signed_divisor`'s `D`
/// at the point agree, `D` positive. The torus is read at both equators,
/// the cone on both nappes and near its apex with its foot on the nappe;
/// past the apex (the foot across it) and on the double cone it reads
/// none. A `D` off by any factor breaks the identity at every point.
#[test]
fn the_signed_divisor_is_the_factor_of_the_signed_distance() {
    use super::super::projected::{Locus, Meters};
    use crate::offset::Nappe;
    let iv = Interval::from_f64;
    let (big, small, alpha) = (1.0f64, 0.2f64, 0.5f64);
    let (sin, cos) = alpha.sin_cos();
    let cone = |nappe| Meters::Cone {
        sin: iv(sin),
        cos: iv(cos),
        locus: Locus::Nappe(nappe),
    };
    type Row = (
        &'static str,
        Meters<Interval>,
        Box<dyn Fn(f64, f64) -> (f64, f64)>,
        Vec<(f64, f64)>,
    );
    let off = [-3e-3, -1e-6, 1e-6, 3e-3];
    let rows: Vec<Row> = vec![
        (
            "plane",
            Meters::Plane,
            Box::new(|_, z| (z, z)),
            off.iter().map(|&e| (0.7, e)).collect(),
        ),
        (
            "cylinder",
            Meters::Cylinder { radius: iv(1.0) },
            Box::new(|rho, _| (rho * rho - 1.0, rho - 1.0)),
            off.iter().map(|&e| (1.0 + e, 0.3)).collect(),
        ),
        (
            "sphere",
            Meters::Sphere { radius: iv(1.0) },
            Box::new(|rho, z| {
                let p = rho.hypot(z);
                (p * p - 1.0, p - 1.0)
            }),
            off.iter()
                .map(|&e| ((1.0 + e) * 0.8, (1.0 + e) * 0.6))
                .collect(),
        ),
        (
            "torus, both equators",
            Meters::Torus {
                major: iv(big),
                minor: iv(small),
            },
            Box::new(move |rho, z| {
                let near = (rho - big).powi(2) + z * z - small * small;
                let far = (rho + big).powi(2) + z * z - small * small;
                (near * far, (rho - big).hypot(z) - small)
            }),
            off.iter()
                .flat_map(|&e| [(big + small + e, 0.0), (big - small - e, 0.0)])
                .collect(),
        ),
        (
            "cone, opening nappe and near its apex",
            cone(Nappe::Opening),
            Box::new(move |rho, z| {
                (
                    cos * cos * rho * rho - sin * sin * z * z,
                    rho * cos - z * sin,
                )
            }),
            off.iter()
                .flat_map(|&e| {
                    [
                        (0.5 * alpha.tan() + e, 0.5),
                        (1e-3 * alpha.tan() + 1e-5 * e, 1e-3),
                    ]
                })
                .collect(),
        ),
        (
            "cone, mirror nappe",
            cone(Nappe::Mirror),
            Box::new(move |rho, z| {
                (
                    cos * cos * rho * rho - sin * sin * z * z,
                    rho * cos + z * sin,
                )
            }),
            off.iter().map(|&e| (0.5 * alpha.tan() + e, -0.5)).collect(),
        ),
    ];
    for (what, meters, truth, points) in rows {
        for (rho, z) in points {
            let (f, d) = truth(rho, z);
            let divisor = meters
                .signed_divisor(iv(rho), iv(z))
                .unwrap_or_else(|| panic!("{what} at ({rho}, {z}): a divisor"));
            assert!(divisor.lo() > 0.0, "{what} at ({rho}, {z}): positive");
            // `d` against `f/D` absolutely: `f` cancels near the cone's
            // apex, and a `D` off by any factor misses by a part of `d`.
            let back = f / divisor.hi();
            assert!(
                (d - back).abs() <= 1e-14,
                "{what} at ({rho}, {z}): d = {d:e} against f/D = {back:e}"
            );
        }
    }
    assert!(
        cone(Nappe::Opening)
            .signed_divisor(iv(1e-3), iv(-0.5))
            .is_none(),
        "a point past the opening nappe's apex reads no divisor"
    );
    assert!(
        Meters::Cone {
            sin: iv(sin),
            cos: iv(cos),
            locus: Locus::Carrier,
        }
        .signed_divisor(iv(0.3), iv(0.5))
        .is_none(),
        "the double cone reads no divisor"
    );
}

/// **The touch pairs two operands' parts only where they share them**
/// (`share_parts`): two hulls with one partition share it; a count or a
/// range that differs does not.
#[test]
fn two_hulls_share_parts_only_over_one_partition() {
    use super::super::projected::{ProjectedHull, SpanHull, share_parts};
    let part = |range: (f64, f64)| SpanHull {
        range,
        f_sup: 0.0,
        rho_lo: 1.0,
        rho_hi: 1.0,
        z: (0.0, 0.0),
        meters: 0.0,
        floors: (0.0, 0.0),
        signed: (0.0, 0.0),
    };
    let hull = |ranges: &[(f64, f64)]| ProjectedHull {
        pieces: Vec::new(),
        spans: ranges.iter().map(|&r| part(r)).collect(),
    };
    let one = hull(&[(0.0, 0.5), (0.5, 1.0)]);
    assert!(
        share_parts(&one, &hull(&[(0.0, 0.5), (0.5, 1.0)])),
        "one partition"
    );
    assert!(
        !share_parts(&one, &hull(&[(0.0, 0.25), (0.25, 1.0)])),
        "a range differs"
    );
    assert!(
        !share_parts(&one, &hull(&[(0.0, 0.5), (0.5, 0.75), (0.75, 1.0)])),
        "a count differs"
    );
}
