//! **A projected net's speed bound dominates its image**, searched over
//! degree, knots, weights, charts and asked spans, the truth read off the
//! chart map's own derivative at the framed net's `eval` and `deriv`
//! ([`Pcurve::speed_bound`], `speed`'s `net_stretches`). The static
//! witnesses are `speed_net_rows`.

test_utils::gated_to![
    "crates/geom-brep/src/pcurve_cache/speed.rs",
    "crates/geom-brep/src/pcurve_cache/projected.rs",
    "crates/geom/src/curves/nurbs.rs",
    "crates/geom-core/src/spline/derivative.rs",
];

use core::f64::consts::TAU;
use std::sync::Arc;

use geom_core::Point3;
use geom_core::spline::KnotVector;
use test_utils::fuzz;

use super::projected::{FramedCarrier, ProjectedChart};
use super::speed_rows::projected;
use super::*;
use crate::offset::Nappe;

/// The six charts, a torus of major radius `major`.
fn charts(major: f64) -> [(&'static str, ProjectedChart<f64>); 6] {
    let (sin, cos) = 0.4f64.sin_cos();
    let cone = |nappe| ProjectedChart::Cone { sin, cos, nappe };
    [
        ("plane", ProjectedChart::Plane),
        ("cylinder", ProjectedChart::Cylinder),
        ("cone", cone(Nappe::Opening)),
        ("mirror cone", cone(Nappe::Mirror)),
        ("sphere", ProjectedChart::Sphere),
        ("torus", ProjectedChart::Torus { major }),
    ]
}

/// The image's true `(|u′|, |v′|)` at `t`, the chart map's derivative at
/// the framed net. A cone's `v` is read under both nappe signs and the
/// larger taken: either is bounded by `|C′|`.
fn true_speed(chart: &ProjectedChart<f64>, net: &geom::NurbsCurve3<f64>, t: f64) -> (f64, f64) {
    let (p, d) = (net.eval(t), net.deriv(t));
    let rho_sq = p.x * p.x + p.y * p.y;
    let rho = rho_sq.sqrt();
    let du = (p.x * d.y - p.y * d.x) / rho_sq;
    let drho = (p.x * d.x + p.y * d.y) / rho;
    let dv = match *chart {
        ProjectedChart::Plane => return (d.x.abs(), d.y.abs()),
        ProjectedChart::Cylinder => d.z,
        ProjectedChart::Cone { sin, cos, .. } => (d.z * cos + drho * sin)
            .abs()
            .max((d.z * cos - drho * sin).abs()),
        ProjectedChart::Sphere => (rho * d.z - p.z * drho) / (rho_sq + p.z * p.z),
        ProjectedChart::Torus { major } => {
            let a = rho - major;
            (a * d.z - p.z * drho) / (a * a + p.z * p.z)
        }
    };
    (du.abs(), dv.abs())
}

/// A drawn net and its breakpoints: degree 1 to 5, up to 65 controls,
/// interior knots of multiplicity up to the degree on a drawn domain,
/// half of them rational (weights 0.1 to 10), at scale `10⁻³`, 1 or
/// `10³`. Two in three wind round the axis (0.3 to 2.2 turns, `10⁻³` to
/// 0.6 of the ring's scale from it, jittered); one in three is a random
/// walk.
fn draw_net(g: &mut fuzz::Rng) -> (Arc<geom::NurbsCurve3<f64>>, Vec<f64>) {
    let p = 1 + g.below(5);
    let n = p + 1 + g.below(60);
    let (d0, w) = (g.range(-3.0, 3.0), g.log_uniform(1e-2, 1e2));
    let need = n - p - 1;
    let mut interior: Vec<f64> = Vec::new();
    while interior.len() < need {
        let v = d0 + w * g.range(0.02, 0.98);
        // A value already drawn would stack past the degree.
        if interior.iter().any(|x| (x - v).abs() < 1e-9 * w) {
            continue;
        }
        let m = (1 + g.below(p)).min(need - interior.len());
        interior.extend(core::iter::repeat_n(v, m));
    }
    interior.sort_by(f64::total_cmp);
    let mut knots = vec![d0; p + 1];
    knots.extend(interior.iter().copied());
    knots.extend(vec![d0 + w; p + 1]);
    let mut breaks = vec![d0];
    breaks.extend(interior.iter().copied());
    breaks.push(d0 + w);
    breaks.dedup();
    let scale = [1e-3, 1.0, 1e3][g.below(3)];
    let walks = g.below(3) == 2;
    let (turn, tilt) = (g.range(0.0, TAU), g.range(0.0, 1.3));
    let (r, near) = (g.range(0.3, 1.5), g.log_uniform(1e-3, 0.6));
    let (turns, jitter, zc) = (g.range(0.3, 2.2), g.range(0.0, 0.05), g.range(-0.8, 0.8));
    let e1 = [turn.cos(), turn.sin(), 0.0];
    let e2 = [
        -turn.sin() * tilt.cos(),
        turn.cos() * tilt.cos(),
        tilt.sin(),
    ];
    let mut walk = [g.range(-1.0, 1.0), g.range(-1.0, 1.0), g.range(-1.0, 1.0)];
    #[allow(clippy::cast_precision_loss)]
    let controls: Vec<Point3<f64>> = (0..n)
        .map(|i| {
            let q: [f64; 3] = if walks {
                for c in &mut walk {
                    *c += g.range(-0.3, 0.3);
                }
                walk
            } else {
                let (s, c) = (TAU * turns * i as f64 / (n - 1) as f64).sin_cos();
                let centre = [e1[0] * (r - near), e1[1] * (r - near), zc];
                core::array::from_fn(|k| {
                    centre[k] + r * (e1[k] * c + e2[k] * s) + g.range(-1.0, 1.0) * jitter
                })
            };
            Point3::new(q[0] * scale, q[1] * scale, q[2] * scale)
        })
        .collect();
    let weights: Vec<f64> = if g.below(2) == 0 {
        vec![1.0; n]
    } else {
        (0..n).map(|_| g.log_uniform(0.1, 10.0)).collect()
    };
    let kv = KnotVector::clamped(knots, p).unwrap();
    (
        Arc::new(geom::NurbsCurve3::new(kv, controls, weights).unwrap()),
        breaks,
    )
}

/// The asked spans of one net: the whole domain and its two ends as
/// points, drawn spans, and spans that end on a knot, sit on one with no
/// width, or stand a billionth of the domain beside one.
fn draw_asks(g: &mut fuzz::Rng, (d0, d1): (f64, f64), breaks: &[f64]) -> Vec<(f64, f64)> {
    let mut asks = vec![(d0, d1), (d0, d0), (d1, d1)];
    for _ in 0..3 {
        let (a, b) = (g.range(d0, d1), g.range(d0, d1));
        asks.push((a.min(b), a.max(b)));
    }
    let hair = 1e-9 * (d1 - d0);
    for _ in 0..4 {
        let (i, j) = (g.below(breaks.len()), g.below(breaks.len()));
        let (a, b) = (breaks[i.min(j)], breaks[i.max(j)]);
        let t = g.range(d0, d1);
        asks.extend([
            (a, b),
            (a, a),
            (t, t),
            (a, (a + hair).min(d1)),
            ((b - hair).max(d0), b),
            (a, g.range(a, d1)),
            (g.range(d0, b), b),
        ]);
    }
    asks
}

/// How many of the asks must be answered. On the head 93 in 100 are
/// (22,725 of 24,480 at 120 nets); a lever read off the whole net's
/// control box answers 48 in 100, and a bound that refuses everything
/// answers none and would otherwise pass.
const ANSWERED_FLOOR: (usize, usize) = (3, 4);

/// **A drawn net's bound dominates the chart map's derivative on every
/// asked span.** 120 nets by the effort dial, each on six charts over
/// about thirty asks: where the bound answers it is at or above the
/// image's true speed at 601 points of the span on both axes; it refuses
/// only at a singular set; and at least [`ANSWERED_FLOOR`] of the asks
/// are answered.
///
/// *Breaks if* (each a mutant run against it) one part is read for the
/// whole span, the last stretch stands for the largest, a part's box is
/// its neighbour's, the pieces are paired to the wrong span, a ruled
/// chart's second channel reads the first stretch's speed, or the lever
/// is read off the whole net's box (the floor).
#[test]
fn a_drawn_nets_bound_dominates_the_chart_maps_derivative_on_every_asked_span() {
    let mut g = fuzz::start("projected_net_speed_search");
    let (mut asked, mut answered) = (0usize, 0usize);
    for trial in 0..fuzz::scaled(120) {
        let (net, breaks) = draw_net(&mut g);
        let domain = net.domain();
        let scale = net
            .control()
            .iter()
            .map(|p| p.x.abs().max(p.y.abs()))
            .fold(0.0, f64::max);
        let major = scale * g.range(0.3, 1.2);
        let asks = draw_asks(&mut g, domain, &breaks);
        for (name, chart) in charts(major) {
            let image = projected(
                chart,
                FramedCarrier::Net(Arc::clone(&net)),
                domain.0,
                domain.1,
            );
            for &(t0, t1) in &asks {
                asked += 1;
                let what = || {
                    format!(
                        "net {trial} (degree {}, {} controls, rational {}) on the {name} over \
                         [{t0}, {t1}] of {domain:?}",
                        net.degree(),
                        net.control().len(),
                        net.constant_weight().is_none()
                    )
                };
                match image.speed_bound(t0, t1) {
                    Ok(bound) => {
                        answered += 1;
                        let steps = if t1 > t0 { 600 } else { 0 };
                        for k in 0..=steps {
                            let t = (t0 + (t1 - t0) * f64::from(k) / 600.0).min(t1);
                            let (su, sv) = true_speed(&chart, &net, t);
                            assert!(
                                su <= bound.0 * (1.0 + 1e-9) && sv <= bound.1 * (1.0 + 1e-9),
                                "{}: the image moves at ({su}, {sv}) at {t}, past its bound \
                                 {bound:?}; {}",
                                what(),
                                fuzz::replay()
                            );
                        }
                    }
                    Err(NoSpeedBound::ThroughSingularSet) => {}
                    Err(e) => panic!("{}: refused {e:?}; {}", what(), fuzz::replay()),
                }
            }
        }
    }
    assert!(
        answered * ANSWERED_FLOOR.1 >= asked * ANSWERED_FLOOR.0,
        "{answered} of {asked} asks answered, under {} in {}; {}",
        ANSWERED_FLOOR.0,
        ANSWERED_FLOOR.1,
        fuzz::replay()
    );
}
