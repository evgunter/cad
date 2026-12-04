The random-net probe, as an ordinary row. File: crates/geom-brep/src/pcurve_cache/speed_net_random_rows.rs, mounted in pcurve_cache.rs beside `mod speed_net_rows;` with the same `#[cfg(test)] #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]` pair.

What I checked on head ffec9dcd47, release, locally and nothing pushed:
- Compiled and PASSED in 18.5 s at fuzz::scaled(48). That is slow-set size; the old probe took 118 s at 200 draws.
- The window-one-off mutant (`i + 1 - p..=i`) goes red on seeds 0x1, 0x2, 0x3 and 0x4.
- The reversed-chunks mutant (`pieces.chunks(per).rev()`) goes red on the same four seeds.
- Changes from the probe: it is renamed, trimmed and documented, and adds one new assertion. A floor `answered >= 4 * refused` makes a bound that refuses everything fail. At 200 draws the probe measured 44,006 answered against 4,084 refused.
- Not done: clippy and fmt have not been run on it.

```rust
//! **A projected net's speed bound dominates its image on random nets**
//! ([`Pcurve::speed_bound`], `speed`'s `net_stretches`): degree 1 to 5,
//! interior knots of multiplicity up to the degree, rational weights,
//! scales `10⁻³` to `10³`, spans ending on knots, on all six charts.

test_utils::gated_to![
    "crates/geom-brep/src/pcurve_cache/speed.rs",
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

/// The projected image of `net` on `chart`, one piece on the branch at
/// zero: the row reads speeds, which no branch moves.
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

/// The image's largest difference quotient per axis over `[t0, t1]` on
/// `n` steps, an angle's differences read in `(−π, π]`. Never above the
/// true sup (the mean value theorem).
fn sampled(image: &Pcurve<f64>, (t0, t1): (f64, f64), n: u32, angles: (bool, bool)) -> (f64, f64) {
    let wrap = |d: f64, angle: bool| if angle { (d + PI).rem_euclid(TAU) - PI } else { d };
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

/// Every chart a projected image is read on, each with which channels
/// are angles; the torus's major radius is drawn with the net's scale.
fn charts(major: f64) -> [(&'static str, ProjectedChart<f64>, (bool, bool)); 6] {
    let (sin, cos) = 0.4f64.sin_cos();
    let cone = |nappe| ProjectedChart::Cone { sin, cos, nappe };
    [
        ("plane", ProjectedChart::Plane, (false, false)),
        ("cylinder", ProjectedChart::Cylinder, (true, false)),
        ("cone, opening nappe", cone(Nappe::Opening), (true, false)),
        ("cone, mirror nappe", cone(Nappe::Mirror), (true, false)),
        ("sphere", ProjectedChart::Sphere, (true, false)),
        ("torus", ProjectedChart::Torus { major }, (true, true)),
    ]
}

/// **A net's bound dominates its image on every span, whatever its
/// degree, knots and weights.** Drawn: a degree `p` in 1 to 5; up to 40
/// more controls than `p + 1`; interior knots in clusters of multiplicity
/// 1 to `p`; a domain of drawn origin and length; weights all one or each
/// log-uniform in `[0.1, 10]`; controls on a drawn arc (a fifth of a turn
/// to a whole one) of a tilted ring passing `10⁻³` to `0.8` from the
/// axis, jittered, at a scale `10⁻³` to `10³`. Spans: the whole domain,
/// three drawn, and every knot-to-knot span with its two halves (so spans
/// end on knots, at domain ends, and across repeated knots). Where the
/// bound answers it is at or above the sampled image on both axes; where a
/// span's box reaches the singular set it refuses, and most asks answer.
///
/// *Breaks if* a span's controls are read one off (`i + 1 − p ..= i`),
/// a span's speed is read off another span (the pieces paired in reverse),
/// the bound reads one overlapped span for the whole ask, or the largest
/// over the stretches is replaced by the first's.
#[test]
fn a_random_nets_bound_dominates_its_image_on_every_span() {
    let mut g = fuzz::start("projected_random_net_speed_bound");
    let (mut answered, mut refused) = (0usize, 0usize);
    for _ in 0..fuzz::scaled(48) {
        let p = 1 + g.below(5);
        let n = p + 1 + g.below(40);
        let interior = n - p - 1;
        let mut ks: Vec<f64> = Vec::new();
        while ks.len() < interior {
            let v = g.range(0.05, 0.95);
            let m = (1 + g.below(p)).min(interior - ks.len());
            ks.extend(std::iter::repeat_n(v, m));
        }
        ks.sort_by(f64::total_cmp);
        let scale = g.log_uniform(1e-3, 1e3);
        let d0 = g.range(-2.0, 2.0);
        let d1 = d0 + g.log_uniform(1e-2, 1e2);
        let mut knots = vec![d0; p + 1];
        knots.extend(ks.iter().map(|k| d0 + (d1 - d0) * k));
        knots.extend(vec![d1; p + 1]);
        // Two drawn interior values can round to one knot past `p`: skip it.
        let Ok(kv) = KnotVector::clamped(knots.clone(), p) else {
            continue;
        };
        let r = g.range(0.4, 1.5);
        let near = g.log_uniform(1e-3, 0.8);
        let (tilt, turn) = (g.range(0.0, 1.5), g.range(0.0, TAU));
        let e1 = Vec3::new(turn.cos(), turn.sin(), 0.0);
        let e2 = Vec3::new(-turn.sin() * tilt.cos(), turn.cos() * tilt.cos(), tilt.sin());
        let centre = e1 * (r - near) + Vec3::new(0.0, 0.0, g.range(-0.5, 0.5));
        let jitter = g.range(0.0, 0.1);
        let arc = g.range(0.2, 1.0);
        let controls: Vec<Point3<f64>> = (0..n)
            .map(|i| {
                #[allow(clippy::cast_precision_loss)]
                let (s, c) = (TAU * arc * i as f64 / (n - 1) as f64).sin_cos();
                let off = Vec3::new(g.range(-1.0, 1.0), g.range(-1.0, 1.0), g.range(-1.0, 1.0));
                Point3::origin() + (centre + e1 * (r * c) + e2 * (r * s) + off * jitter) * scale
            })
            .collect();
        let rational = g.below(2) == 0;
        let weights: Vec<f64> = (0..n)
            .map(|_| if rational { g.log_uniform(0.1, 10.0) } else { 1.0 })
            .collect();
        let net = Arc::new(geom::NurbsCurve3::new(kv, controls, weights).unwrap());
        let (d0, d1) = net.domain();
        let mut spans = vec![(d0, d1)];
        for _ in 0..3 {
            let (a, b) = (g.range(d0, d1), g.range(d0, d1));
            if a != b {
                spans.push((a.min(b), a.max(b)));
            }
        }
        let mut distinct = knots.clone();
        distinct.dedup();
        for w in distinct.windows(2) {
            let mid = (w[0] + w[1]) / 2.0;
            spans.extend([(w[0], w[1]), (mid, w[1]), (w[0], mid)]);
        }
        let major = scale * g.range(0.3, 2.0);
        for (name, chart, angles) in charts(major) {
            let image = image(chart, Arc::clone(&net));
            for &(t0, t1) in &spans {
                match image.speed_bound(t0, t1) {
                    Ok(bound) => {
                        answered += 1;
                        let moved = sampled(&image, (t0, t1), 4_000, angles);
                        assert!(
                            moved.0 <= bound.0 * (1.0 + 1e-9) && moved.1 <= bound.1 * (1.0 + 1e-9),
                            "{name}, degree {p}, {n} controls, rational {rational}, over \
                             [{t0}, {t1}] on knots {knots:?}: the image moves at {moved:?}, \
                             past its bound {bound:?}; {}",
                            fuzz::replay()
                        );
                    }
                    Err(NoSpeedBound::ThroughSingularSet) => refused += 1,
                    Err(e) => panic!("{name}, degree {p}, over [{t0}, {t1}]: {e:?}; {}", fuzz::replay()),
                }
            }
        }
    }
    // Measured at 200 draws: 44,006 answered, 4,084 refused. A bound that
    // refused everything would pass the relation above vacuously.
    assert!(
        answered >= 4 * refused && answered > 0,
        "{answered} asks answered and {refused} refused; {}",
        fuzz::replay()
    );
}
```
