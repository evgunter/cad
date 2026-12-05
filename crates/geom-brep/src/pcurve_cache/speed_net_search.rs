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

use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};
use test_utils::fuzz;

use super::projected::{FramedCarrier, ProjectedChart};
use super::rate_rows::charts_about;
use super::speed_rows::{
    conic_arc, projected_in_pieces, sampled, unit_sphere_and_cylinder, unit_torus_and_meridian,
};
use super::*;

/// The image's true `(|u′|, |v′|)` at `t`, the chart map's derivative at
/// the framed net. A cone's `v` is read under both nappe signs and the
/// larger taken: either is bounded by `|C′|`.
///
/// A second truth beside the sampled chord slopes the static rows read
/// (`test_utils::rates::sampled`): exact at a point, where a chord
/// slope is an average, so it also holds a span of no width.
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

/// How many of the asks must be answered. On the head 99 in 100 are
/// (24,316 of 24,480 at 120 nets); with no part halved and the box's
/// lever alone 92 in 100 are, a lever read off the whole net's control
/// box answers 48 in 100, and a bound that refuses everything answers
/// none and would otherwise pass.
const ANSWERED_FLOOR: (usize, usize) = (19, 20);

/// **A drawn net's bound dominates the chart map's derivative on every
/// asked span.** 120 nets by the effort dial, each on six charts, its
/// image cut into one to six pieces at drawn parameters that are no knot
/// of the net's, over about thirty asks: where the bound answers it is at or above the
/// image's true speed at 601 points of the span on both axes; it refuses
/// only at a singular set; and at least [`ANSWERED_FLOOR`] of the asks
/// are answered.
///
/// *Breaks if* (each a mutant run against it) one part is read for the
/// whole span, a part reads the first part's restriction or a half its
/// parent's or its sibling's, the last stretch stands for the largest, a part's box is
/// its neighbour's, the pieces are paired to the wrong span, a ruled
/// chart's second channel reads the first stretch's speed, the lever is
/// read off the whole net's box, or no wide part is halved (the floor).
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
        // Up to five piece breaks that are no knot of the net's.
        let mut cuts = vec![domain.0];
        cuts.extend((0..g.below(6)).map(|_| g.range(domain.0, domain.1)));
        cuts.push(domain.1);
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        for (name, chart, _) in charts_about::<f64>(major) {
            let image = projected_in_pieces(chart, FramedCarrier::Net(Arc::clone(&net)), &cuts);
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

/// How far apart the azimuth bounds of one arc may read between two
/// turns of the chart frame about its axis: the factor a part's upper
/// bound on `ρ` may stand above its lever before it is halved
/// (`speed`'s `HALVE_PAST`). A part short of the halving depth has its
/// lever within that factor of its true distance from the axis, and the
/// speed charged to it is its knot span's however the span is cut. A part
/// at the depth is outside that argument, so this is not a proved bound:
/// the ratio to the true speed moves with the cuts, and the survey is
/// the evidence. The allowance is where the rule's own constant sits, not
/// what was measured, which is well under it (1.381 at most over 300
/// seeds); a spread between the two is a drift this row does not red,
/// and the static rows of `speed_net_rows` hold the measured numbers.
const TURN_SPREAD: f64 = 2.0;

/// The turns each arc is minted at: these, and as many again drawn.
const TURNS: [f64; 8] = [0.0, 1e-6, 1e-3, 1e-2, 0.1, -1e-3, 0.5, 1.0];

/// **A drawn arc's bound holds at every turn of the chart frame.** 400
/// conic arcs by the effort dial (small circles of the unit sphere in
/// drawn planes and plane sections of the unit cylinder, one to four
/// rational spans of 11° to 176° each), each turned about the chart axis
/// by [`TURNS`] and by sixteen drawn turns and minted through the
/// kernel's own door ([`chart_pcurve`]). At every turn the bound over the
/// whole arc answers and dominates the sampled image; and the largest
/// azimuth bound over the turns is within [`TURN_SPREAD`] of the least,
/// where the image's own speed does not change with the turn.
///
/// *Breaks if* (a mutant run against it) no wide part is halved.
#[test]
fn a_drawn_arcs_bound_holds_at_every_turn_of_the_chart_frame() {
    let mut g = fuzz::start("projected_arc_turn_spread");
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let (sphere, cylinder) = unit_sphere_and_cylinder();
    for trial in 0..fuzz::scaled(400) {
        #[allow(clippy::cast_possible_truncation)]
        let spans = 1 + g.below(4) as u32;
        let turn = g
            .range(11.0, 176.0)
            .to_radians()
            .min(350f64.to_radians() / f64::from(spans));
        let from = g.range(0.0, TAU);
        let (surface, conic) = if trial % 2 == 0 {
            let normal =
                Vec3::new(g.range(-1.0, 1.0), g.range(-1.0, 1.0), g.range(-1.0, 1.0)).normalize();
            let height = g.range(-0.9, 0.9);
            let radius = (1.0 - height * height).sqrt();
            let off = if normal.x.abs() < 0.8 {
                Vec3::new(1.0, 0.0, 0.0)
            } else {
                Vec3::new(0.0, 1.0, 0.0)
            };
            let a = normal.cross(off).normalize();
            let b = normal.cross(a);
            (&sphere, (normal * height, a * radius, b * radius))
        } else {
            let (sx, sy) = (g.range(-1.5, 1.5), g.range(-1.5, 1.5));
            let centre = Vec3::new(0.0, 0.0, g.range(-1.0, 1.0));
            (
                &cylinder,
                (centre, Vec3::new(1.0, 0.0, sx), Vec3::new(0.0, 1.0, sy)),
            )
        };
        let drawn: Vec<f64> = (0..16).map(|_| g.range(0.0, TAU)).collect();
        let (mut least, mut most) = (f64::INFINITY, 0.0f64);
        for about in TURNS.into_iter().chain(drawn) {
            let (sin, cos) = about.sin_cos();
            let turned =
                |v: Vec3<f64>| Vec3::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos, v.z);
            let arc = conic_arc(
                (turned(conic.0), turned(conic.1), turned(conic.2)),
                from,
                turn,
                spans,
            );
            let what = || {
                format!(
                    "arc {trial} ({spans} spans of {:.1}°) turned {about}; {}",
                    turn.to_degrees(),
                    fuzz::replay()
                )
            };
            let image = chart_pcurve(&geom::Curve3::Nurbs(Arc::new(arc)), surface, band)
                .unwrap_or_else(|e| panic!("{}: an image, got {e:?}", what()));
            if !matches!(image, Pcurve::Projected(_)) {
                continue;
            }
            let whole = (0.0, f64::from(spans));
            let bound = image
                .speed_bound(whole.0, whole.1)
                .unwrap_or_else(|e| panic!("{}: a bound, got {e:?}", what()));
            let moved = sampled(&image, whole, 2_000, (true, false));
            assert!(
                moved.0 <= bound.0 * (1.0 + 1e-9) && moved.1 <= bound.1 * (1.0 + 1e-9),
                "{}: the image moves at {moved:?}, past its bound {bound:?}",
                what()
            );
            least = least.min(bound.0);
            most = most.max(bound.0);
        }
        assert!(
            most <= TURN_SPREAD * least,
            "arc {trial}: its azimuth bound reads {least} at one turn and {most} at another; {}",
            fuzz::replay()
        );
    }
}

/// How far apart the tube bounds of one meridian arc may read between
/// two places round the tube: [`TURN_SPREAD`]'s factor on the same
/// terms, a part halved while its meridian box's far corner stands more
/// than that factor above its tube lever (1.497 at most over 300 seeds).
const TUBE_SPREAD: f64 = 2.0;

/// **A drawn meridian arc's bound holds wherever it sits round the
/// tube.** 600 arcs by the effort dial of meridian circles of a torus of
/// major radius 1 (minor 0.05 to 0.6; one to four rational spans of 11°
/// to 176° each), each placed at [`TURNS`] and eighteen drawn phases
/// round the tube, at a drawn azimuth each time, and minted through the
/// kernel's own door ([`chart_pcurve`]). At every placing the bound over
/// the whole arc answers and is at or above the sampled image on both
/// channels: the tube lever's soundness has this row for its holder. And
/// the largest tube bound over the placings is within [`TUBE_SPREAD`] of
/// the least, where the image's own speed is the same at each.
///
/// *Breaks if* (each a mutant run against it) a part on a torus is not
/// halved against the core circle, or is halved on its `ρ` extent alone.
#[test]
fn a_drawn_meridian_arcs_bound_holds_wherever_it_sits_round_the_tube() {
    let mut g = fuzz::start("projected_meridian_arc_spread");
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    for trial in 0..fuzz::scaled(600) {
        let minor = g.range(0.05, 0.6);
        #[allow(clippy::cast_possible_truncation)]
        let spans = 1 + g.below(4) as u32;
        let turn = g
            .range(11.0, 176.0)
            .to_radians()
            .min(350f64.to_radians() / f64::from(spans));
        let from = g.range(0.0, TAU);
        let drawn: Vec<f64> = (0..18).map(|_| g.range(0.0, TAU)).collect();
        let (mut least, mut most) = (f64::INFINITY, 0.0f64);
        for phase in TURNS.into_iter().chain(drawn) {
            let (torus, meridian) = unit_torus_and_meridian(minor, g.range(0.0, TAU));
            let arc = conic_arc(meridian, from + phase, turn, spans);
            let what = || {
                format!(
                    "meridian arc {trial} (minor {minor}, {spans} spans of {:.1}°) from {}; {}",
                    turn.to_degrees(),
                    from + phase,
                    fuzz::replay()
                )
            };
            let image = chart_pcurve(&geom::Curve3::Nurbs(Arc::new(arc)), &torus, band)
                .unwrap_or_else(|e| panic!("{}: an image, got {e:?}", what()));
            assert!(matches!(image, Pcurve::Projected(_)), "{}", what());
            let whole = (0.0, f64::from(spans));
            let bound = image
                .speed_bound(whole.0, whole.1)
                .unwrap_or_else(|e| panic!("{}: a bound, got {e:?}", what()));
            let moved = sampled(&image, whole, 2_000, (true, true));
            assert!(
                moved.0 <= bound.0 * (1.0 + 1e-9) && moved.1 <= bound.1 * (1.0 + 1e-9),
                "{}: the image moves at {moved:?}, past its bound {bound:?}",
                what()
            );
            least = least.min(bound.1);
            most = most.max(bound.1);
        }
        assert!(
            most <= TUBE_SPREAD * least,
            "meridian arc {trial}: its tube bound reads {least} at one place and {most} at \
             another; {}",
            fuzz::replay()
        );
    }
}
