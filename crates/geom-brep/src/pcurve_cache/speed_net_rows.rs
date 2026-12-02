//! **A projected net's speed bound, span by span**
//! ([`Pcurve::speed_bound`], `speed`'s `net_stretches`): each knot span
//! the asked span overlaps reads its own `sup|C′|` over the lever of its
//! own controls' box, and the bound is the largest of those.
//!
//! - [`a_net_round_the_axis_reads_each_spans_own_lever`] and
//!   [`a_span_as_wide_as_its_turn_round_the_axis_refuses`] are static
//!   witnesses: a dense ring round the chart's axis is bounded within a
//!   stated factor of its sampled speed, and a coarse one refuses.
//! - [`a_nets_bound_dominates_its_image_on_every_span`] is the search:
//!   for every drawn net and span the bound is at or above the sampled
//!   image.

test_utils::gated_to![
    "crates/geom-brep/src/pcurve_cache/speed.rs",
    "crates/geom-brep/src/pcurve_cache/projected.rs",
    "crates/geom/src/curves/nurbs.rs",
];

use core::f64::consts::{PI, TAU};
use std::sync::Arc;

use geom::Quarter;
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};
use test_utils::fuzz;

use super::projected::{FramedCarrier, ProjectedChart, ProjectedImage};
use super::*;
use crate::offset::Nappe;

/// A uniform clamped cubic over `[0, 1]` on `controls`.
fn cubic(controls: Vec<Point3<f64>>) -> Arc<geom::NurbsCurve3<f64>> {
    let n = controls.len();
    let mut knots = vec![0.0; 4];
    #[allow(clippy::cast_precision_loss)]
    knots.extend((1..n - 3).map(|i| i as f64 / (n - 3) as f64));
    knots.extend([1.0; 4]);
    let kv = KnotVector::clamped(knots, 3).unwrap();
    Arc::new(geom::NurbsCurve3::new(kv, controls, vec![1.0; n]).unwrap())
}

/// `n` controls once round the circle of radius `r` about `centre` in
/// the plane spanned by `e1`, `e2`.
fn ring(n: usize, centre: Vec3<f64>, r: f64, (e1, e2): (Vec3<f64>, Vec3<f64>)) -> Vec<Point3<f64>> {
    #[allow(clippy::cast_precision_loss)]
    (0..n)
        .map(|i| {
            let (s, c) = (TAU * i as f64 / (n - 1) as f64).sin_cos();
            Point3::origin() + centre + e1 * (r * c) + e2 * (r * s)
        })
        .collect()
}

/// The projected image of `net` on `chart`, one piece on the branch at
/// zero: the rows read speeds, which no branch moves.
fn image(chart: ProjectedChart<f64>, net: Arc<geom::NurbsCurve3<f64>>) -> Pcurve<f64> {
    let (lo, hi) = net.domain();
    Pcurve::Projected(Box::new(ProjectedImage {
        chart,
        carrier: FramedCarrier::Net(net),
        breaks: KnotVector::clamped(vec![lo, lo, hi, hi], 1).unwrap(),
        azimuth: vec![Quarter(0)],
        tube: vec![Quarter(0)],
        u_off: 0.0,
        v_off: 0.0,
        v_sign: 1.0,
        pole: None,
    }))
}

/// The charts with a singular set, each with which channels are angles.
fn charts() -> [(&'static str, ProjectedChart<f64>, (bool, bool)); 4] {
    let (sin, cos) = 0.4f64.sin_cos();
    let cone = ProjectedChart::Cone {
        sin,
        cos,
        nappe: Nappe::Opening,
    };
    [
        ("cylinder", ProjectedChart::Cylinder, (true, false)),
        ("cone", cone, (true, false)),
        ("sphere", ProjectedChart::Sphere, (true, false)),
        ("torus", ProjectedChart::Torus { major: 2.0 }, (true, true)),
    ]
}

/// The image's largest difference quotient per axis over `[t0, t1]` on
/// `n` steps, an angle's differences read in `(−π, π]`. Never above the
/// true sup (the mean value theorem).
fn sampled(image: &Pcurve<f64>, (t0, t1): (f64, f64), n: u32, angles: (bool, bool)) -> (f64, f64) {
    let wrap = |d: f64, angle: bool| {
        if angle {
            (d + PI).rem_euclid(TAU) - PI
        } else {
            d
        }
    };
    let h = (t1 - t0) / f64::from(n);
    let mut prev = image.eval(t0);
    let (mut su, mut sv) = (0.0f64, 0.0f64);
    for i in 1..=n {
        let p = image.eval(t0 + (t1 - t0) * f64::from(i) / f64::from(n));
        su = su.max(wrap(p.x - prev.x, angles.0).abs() / h);
        sv = sv.max(wrap(p.y - prev.y, angles.1).abs() / h);
        prev = p;
    }
    (su, sv)
}

/// The flat ring of the static rows: radius 1 about `(0.7, 0.1)` at
/// height 0.3, so it winds round the axis and passes 0.29 from it. Its
/// whole control box holds the axis.
fn flat_ring(n: usize) -> Arc<geom::NurbsCurve3<f64>> {
    let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    cubic(ring(n, Vec3::new(0.7, 0.1, 0.3), 1.0, (x, y)))
}

/// How far above its sampled speed a dense ring's azimuth bound may read:
/// the ring moves across the axis where it is nearest, so the bound is
/// attained but for a span's box being wider than its curve. Measured
/// 1.03 on each of the four charts at 384 controls (1.20 at 96).
const RING_SLACK: f64 = 1.1;

/// **A net round the axis reads each span's own lever.** A flat ring of
/// 384 controls winds round the chart's axis; over its whole domain the
/// azimuth bound is within [`RING_SLACK`] of the sampled azimuth speed on
/// every chart, and dominates on both axes.
///
/// *Breaks if* the lever is read off the whole net's control box, which
/// holds the axis (the bound refuses); or off one span's box for the
/// whole edge (the bound falls under the sampled speed, or reads loose).
#[test]
fn a_net_round_the_axis_reads_each_spans_own_lever() {
    for (name, chart, angles) in charts() {
        let net = flat_ring(384);
        let domain = net.domain();
        let image = image(chart, net);
        let bound = image
            .speed_bound(domain.0, domain.1)
            .unwrap_or_else(|e| panic!("{name}: a ring 0.29 from the axis is bounded, got {e:?}"));
        let moved = sampled(&image, domain, 40_000, angles);
        assert!(
            moved.0 <= bound.0 * (1.0 + 1e-9) && moved.1 <= bound.1 * (1.0 + 1e-9),
            "{name}: the image moves at {moved:?}, past its bound {bound:?}"
        );
        assert!(
            bound.0 <= RING_SLACK * moved.0,
            "{name}: the azimuth bound {} against the sampled {}",
            bound.0,
            moved.0
        );
    }
}

/// **A span as wide as its turn round the axis refuses.** The same ring
/// on 6 controls: each span's four controls box the axis, so no lever is
/// read and the bound refuses rather than answer for a curve it cannot
/// place (`work/tesslane/a-coarse-spline-round-a-chart-axis-has-no-speed-bound.md`).
///
/// *Breaks if* a box reaching the singular set reads a lever.
#[test]
fn a_span_as_wide_as_its_turn_round_the_axis_refuses() {
    for (name, chart, _) in charts() {
        let net = flat_ring(6);
        let domain = net.domain();
        assert_eq!(
            image(chart, net).speed_bound(domain.0, domain.1),
            Err(NoSpeedBound::ThroughSingularSet),
            "{name}"
        );
    }
}

/// **A net's bound dominates its image on every span.** Drawn: a ring of
/// 12 to 96 controls in a drawn plane, its nearest approach to the axis
/// drawn log-uniform from `10⁻³` to `0.5`, each control jittered; a chart;
/// the whole domain and two drawn sub-spans. Where the bound answers it
/// is at or above the sampled image on both axes; where a span's box
/// reaches the singular set it refuses.
///
/// *Breaks if* the bound reads one overlapped span for the whole edge,
/// or a span's speed off another span.
#[test]
fn a_nets_bound_dominates_its_image_on_every_span() {
    let mut g = fuzz::start("projected_net_speed_bound");
    for _ in 0..fuzz::scaled(8) {
        let n = 12 + g.below(85);
        let (tilt, turn) = (g.range(0.0, 1.2), g.range(0.0, TAU));
        let e1 = Vec3::new(turn.cos(), turn.sin(), 0.0);
        let e2 = Vec3::new(
            -turn.sin() * tilt.cos(),
            turn.cos() * tilt.cos(),
            tilt.sin(),
        );
        let r = g.range(0.4, 1.5);
        let near = g.log_uniform(1e-3, 0.5);
        // The ring's centre `r − near` from the axis along `e1`: it
        // passes `near` from the axis, round it.
        let centre = e1 * (r - near) + Vec3::new(0.0, 0.0, g.range(-0.5, 0.5));
        let jitter = g.range(0.0, 0.02);
        let controls: Vec<Point3<f64>> = ring(n, centre, r, (e1, e2))
            .into_iter()
            .map(|p| {
                p + Vec3::new(g.range(-1.0, 1.0), g.range(-1.0, 1.0), g.range(-1.0, 1.0)) * jitter
            })
            .collect();
        let net = cubic(controls);
        let (d0, d1) = net.domain();
        let mut spans = vec![(d0, d1)];
        for _ in 0..2 {
            let (a, b) = (g.range(d0, d1), g.range(d0, d1));
            if a != b {
                spans.push((a.min(b), a.max(b)));
            }
        }
        for (name, chart, angles) in charts() {
            let image = image(chart, Arc::clone(&net));
            for &(t0, t1) in &spans {
                match image.speed_bound(t0, t1) {
                    Ok(bound) => {
                        let moved = sampled(&image, (t0, t1), 1_000, angles);
                        assert!(
                            moved.0 <= bound.0 * (1.0 + 1e-9) && moved.1 <= bound.1 * (1.0 + 1e-9),
                            "{name} over [{t0}, {t1}], {n} controls {near} from the axis: the \
                             image moves at {moved:?}, past its bound {bound:?}; {}",
                            fuzz::replay()
                        );
                    }
                    Err(NoSpeedBound::ThroughSingularSet) => {}
                    Err(e) => panic!("{name} over [{t0}, {t1}]: {e:?}; {}", fuzz::replay()),
                }
            }
        }
    }
}
