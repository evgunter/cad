//! **A projected net's speed bound, part by part**
//! ([`Pcurve::speed_bound`], `speed`'s `net_stretches`): the asked span
//! is cut at the net's knots and the image's piece breaks, each part
//! reads its knot span's own `sup|C′|` over the lever of the net
//! restricted to it, and the bound is the largest of those.
//!
//! Static witnesses, each built to one way the reading can go wrong; the
//! search over drawn nets is `speed_net_search`.

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, TAU};
use std::sync::Arc;

use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

use super::projected::{FramedCarrier, NetEnds, ProjectedChart};
use super::speed_rows::{
    conic_arc, dominates, projected, projected_charts, projected_in_pieces, sampled,
    unit_sphere_and_cylinder, unit_torus_and_meridian,
};
use super::*;

/// The image of `net` on `chart`, one piece.
fn image(chart: ProjectedChart<f64>, net: &Arc<geom::NurbsCurve3<f64>>) -> Pcurve<f64> {
    let (lo, hi) = net.domain();
    projected(chart, FramedCarrier::Net(Arc::clone(net)), lo, hi)
}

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

/// The flat ring: `n` controls once round the circle of radius 1 about
/// `(0.7, 0.1)` at height 0.3, so it winds round the axis and passes 0.29
/// from it. Its whole control box holds the axis.
fn flat_ring(n: usize) -> Arc<geom::NurbsCurve3<f64>> {
    #[allow(clippy::cast_precision_loss)]
    cubic(
        (0..n)
            .map(|i| {
                let (s, c) = (TAU * i as f64 / (n - 1) as f64).sin_cos();
                Point3::new(0.7 + c, 0.1 + s, 0.3)
            })
            .collect(),
    )
}

/// How far above its sampled speed a dense ring's azimuth bound may read:
/// the ring moves across the axis where it is nearest, so the bound is
/// attained but for a part's box being wider than its curve. Measured
/// 1.03 on each chart at 384 controls.
const RING_SLACK: f64 = 1.1;

/// **A net round the axis reads each part's own lever.** A flat ring of
/// 384 controls winds round the chart's axis; over its whole domain the
/// azimuth bound is within [`RING_SLACK`] of the sampled azimuth speed on
/// every chart with an axis, and dominates on both axes.
///
/// *Breaks if* the lever is read off the whole net's control box, which
/// holds the axis (the bound refuses), or one part is read for the whole
/// span.
#[test]
fn a_net_round_the_axis_reads_each_parts_own_lever() {
    for (name, chart, angles) in projected_charts() {
        if !angles.0 {
            continue;
        }
        let net = flat_ring(384);
        let domain = net.domain();
        let image = image(chart, &net);
        let bound = image
            .speed_bound(domain.0, domain.1)
            .unwrap_or_else(|e| panic!("{name}: a ring 0.29 from the axis is bounded, got {e:?}"));
        let moved = sampled(&image, domain, 10_000, angles);
        dominates(&format!("{name} ring"), moved, bound);
        assert!(
            bound.0 <= RING_SLACK * moved.0,
            "{name}: the azimuth bound {} against the sampled {}",
            bound.0,
            moved.0
        );
    }
}

/// A quadratic of five spans whose speeds and distances from the axis
/// differ by an order between spans: slow and far, then fast and near
/// (0.2 from the axis), a kink, then slow and far again and rising. Its
/// weights swing from ⅓ to 3. No span's reading stands for another's.
/// `geom`'s `curves::speed_upper_bound::each_spans_bound_is_its_own`
/// writes the same net: two crates' test trees share no item.
fn uneven_net() -> (Arc<geom::NurbsCurve3<f64>>, [f64; 6]) {
    let breaks = [0.0, 1.0, 1.5, 1.6, 4.0, 5.0];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.5, 1.6, 1.6, 4.0, 5.0, 5.0, 5.0];
    let controls = vec![
        Point3::new(3.0, -0.5, 0.0),
        Point3::new(3.0, 0.0, 0.1),
        Point3::new(2.9, 0.4, 0.2),
        Point3::new(0.2, 0.6, 0.9),
        Point3::new(-0.3, 0.2, -0.8),
        Point3::new(-1.0, 0.25, 0.0),
        Point3::new(-2.5, 1.0, 0.3),
        Point3::new(-2.6, 1.4, 2.5),
    ];
    let weights = vec![1.0, 2.0, 1.0, 3.0, 1.0 / 3.0, 1.0, 0.5, 1.0];
    let kv = KnotVector::clamped(knots, 2).unwrap();
    (
        Arc::new(geom::NurbsCurve3::new(kv, controls, weights).unwrap()),
        breaks,
    )
}

/// **An uneven net's bound dominates on every asked span.** On each
/// chart, over the whole domain, each knot span, each pair of
/// neighbouring spans, and spans ending inside a knot span: the bound is
/// at or above the sampled image on both axes. The asks answered are
/// counted, so a refusal cannot stand in for an answer.
///
/// *Breaks if* a span's speed is another span's (the pieces paired to
/// the wrong span), the last or the first stretch stands for the largest,
/// or a ruled chart's second channel reads one stretch's speed.
#[test]
fn an_uneven_nets_bound_dominates_on_every_asked_span() {
    let (net, k) = uneven_net();
    let mut asks: Vec<(f64, f64)> = vec![(k[0], k[5])];
    asks.extend(k.windows(2).map(|w| (w[0], w[1])));
    asks.extend(k.windows(3).map(|w| (w[0], w[2])));
    asks.extend([
        (0.2, 0.7),
        (0.9, 1.55),
        (1.2, 2.0),
        (1.6, 1.7),
        (3.0, 4.5),
        (4.9, 5.0),
    ]);
    let mut answered = 0;
    for (name, chart, angles) in projected_charts() {
        let image = image(chart, &net);
        for &(t0, t1) in &asks {
            let what = format!("{name} over [{t0}, {t1}]");
            match image.speed_bound(t0, t1) {
                Ok(bound) => {
                    dominates(&what, sampled(&image, (t0, t1), 2_000, angles), bound);
                    answered += 1;
                }
                Err(NoSpeedBound::ThroughSingularSet) => {}
                Err(e) => panic!("{what}: {e:?}"),
            }
        }
    }
    // Six charts by seventeen asks. The plane answers every one; on a
    // torus of major radius 2 the net crosses the core circle's cylinder.
    assert!(
        answered >= 80,
        "the uneven net answers {answered} of 102 asks"
    );
}

/// **A span on or ending at a kink reads both sides of it.** A polyline
/// of two legs at `x = 2`: `y` rises at 1 up to the knot, then at 10. On
/// a cylinder the azimuth moves at `2·y′/5` at the knot's point `(2, 1)`:
/// 0.4 by the first leg, 4 by the second. A span of no width on the knot
/// and a span ending on it both answer for the fast leg, whose derivative
/// is the curve's at the knot; a span short of the knot answers for the
/// slow leg alone.
///
/// *Breaks if* a knot span touched at one point is not met (an open
/// overlap), or a span is charged a knot span it does not reach.
#[test]
fn a_span_on_or_ending_at_a_kink_reads_both_sides() {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 2.0], 1).unwrap();
    let pts = vec![
        Point3::new(2.0, 0.0, 0.3),
        Point3::new(2.0, 1.0, 0.3),
        Point3::new(2.0, 11.0, 0.3),
    ];
    let net = Arc::new(geom::NurbsCurve3::new(kv, pts, vec![1.0; 3]).unwrap());
    let image = image(ProjectedChart::Cylinder, &net);
    let fast = 2.0 * 10.0 / 5.0;
    for span in [(1.0, 1.0), (0.0, 1.0), (0.5, 1.0)] {
        let (u, _) = image.speed_bound(span.0, span.1).expect("a bound");
        assert!(
            u >= fast,
            "over {span:?} the bound answers {u}, under the fast leg's {fast} at the knot"
        );
    }
    // Short of the knot: the slow leg's own, at most 1/2 (at y = 0).
    let (u, _) = image.speed_bound(0.0, 0.9).expect("a bound");
    assert!(
        (0.5..fast).contains(&u),
        "short of the knot the bound answers {u}: the slow leg's 0.5, not the fast leg's {fast}"
    );
}

/// **A net through the axis refuses.** A segment from `(−1, 0)` to
/// `(1, 0)` at height 0.3 crosses the axis; so does its piece about the
/// crossing, however short.
///
/// *Breaks if* a box reaching the axis reads a lever, a part's box is
/// its neighbour's, or a point on the axis meets no part.
#[test]
fn a_net_through_the_axis_refuses() {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let pts = vec![Point3::new(-1.0, 0.0, 0.3), Point3::new(1.0, 0.0, 0.3)];
    let net = Arc::new(geom::NurbsCurve3::new(kv, pts, vec![1.0; 2]).unwrap());
    for (name, chart, angles) in projected_charts() {
        if !angles.0 {
            continue;
        }
        for span in [(0.0, 1.0), (0.49, 0.51), (0.5, 0.5)] {
            assert_eq!(
                image(chart, &net).speed_bound(span.0, span.1),
                Err(NoSpeedBound::ThroughSingularSet),
                "{name} over {span:?}"
            );
        }
        // Clear of the crossing it answers.
        image(chart, &net)
            .speed_bound(0.6, 1.0)
            .unwrap_or_else(|e| panic!("{name}: clear of the axis, got {e:?}"));
    }
}

/// How far above its sampled azimuth speed a rational quarter's bound
/// may read over the whole quarter, however the quarter is turned about
/// the axis. Measured `1.082` at every turn, `1/cos(π/8)`: the quarter
/// is read in eighths of a turn, and an eighth's hull stands `cos(π/8)`
/// of its radius off the axis.
const QUARTER_SLACK: f64 = 1.2;

/// The turns a quarter is minted at: none, the ones whose box reads a
/// lever of `sin τ` with no piece break (a bound `1/τ` times the speed on
/// the box alone), ones inside the band where the mint cuts the quarter,
/// a negative one, the diagonal, and some of no account.
const QUARTER_TURNS: [f64; 15] = [
    0.0, 0.3, 0.1, 1e-2, 1e-3, 1e-4, 1e-6, 1e-9, 1e-12, -1e-3, FRAC_PI_4, 1.2, 2.0, 3.7, 5.5,
];

/// **A rational quarter of a parallel is bounded near its speed at every
/// turn about the axis.** The one-span quarter circle (weights
/// `1, 1/√2, 1`) of a unit sphere's equator, of its parallel at latitude
/// 45° and of a unit cylinder's rim, started at each of
/// [`QUARTER_TURNS`], through the kernel's own door ([`chart_pcurve`]) at
/// the run's ε. Its one knot span's three controls box the axis or come
/// within `sin τ` of it; the curve stands its whole radius off. Over the
/// whole quarter and over its middle fifth the bound answers and
/// dominates the sampled image, and over the quarter the azimuth bound
/// reads within [`QUARTER_SLACK`] of the azimuth's sampled speed.
///
/// *Breaks if* a part is not halved where it is wide, or the lever is the
/// box's alone (each a mutant run against it).
#[test]
fn a_rational_quarter_of_a_parallel_is_bounded_at_every_turn() {
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let (sphere, cylinder) = unit_sphere_and_cylinder();
    for (what, surface, z) in [
        ("the equator", &sphere, 0.0f64),
        ("latitude 45°", &sphere, FRAC_1_SQRT_2),
        ("a cylinder's rim", &cylinder, 0.3),
    ] {
        let r = if matches!(surface, geom::Surface::Sphere { .. }) {
            (1.0 - z * z).sqrt()
        } else {
            1.0
        };
        let circle = (
            Vec3::new(0.0, 0.0, z),
            Vec3::new(r, 0.0, 0.0),
            Vec3::new(0.0, r, 0.0),
        );
        for turn in QUARTER_TURNS {
            let quarter = conic_arc(circle, turn, FRAC_PI_2, 1);
            let image = chart_pcurve(&geom::Curve3::Nurbs(Arc::new(quarter)), surface, band)
                .unwrap_or_else(|e| panic!("{what} turned {turn}: an image, got {e:?}"));
            assert!(matches!(image, Pcurve::Projected(_)), "{what}: {image:?}");
            for span in [(0.0, 1.0), (0.4, 0.6)] {
                let name = format!("{what} turned {turn} over {span:?}");
                let bound = image
                    .speed_bound(span.0, span.1)
                    .unwrap_or_else(|e| panic!("{name}: a bound, got {e:?}"));
                let moved = sampled(&image, span, 4_000, (true, false));
                dominates(&name, moved, bound);
                assert!(
                    bound.0 <= QUARTER_SLACK * moved.0,
                    "{name}: the azimuth bound {} against the sampled {}",
                    bound.0,
                    moved.0
                );
            }
        }
    }
}

/// How far above its sampled azimuth speed the bound of an arc by a pole
/// may read. Measured 1.16 to 1.21 at the three turns.
const BY_A_POLE_SLACK: f64 = 1.5;

/// **An arc passing by a pole is halved until each part's lever is its
/// own.** A one-span rational arc of 2 radians of a great circle of the
/// unit sphere that passes 0.03 from the pole axis, the chart frame
/// turned by 2, 3.7 and 5.5 about that axis: the parts near the pole are
/// a small share of the arc, and a part that still holds both the pole's
/// neighbourhood and a far stretch reads the near lever for the far
/// stretch's speed.
///
/// *Breaks if* the halving stops at a depth of 2 (the bound reads 66
/// times the image's speed at the last turn).
#[test]
fn an_arc_by_a_pole_is_halved_until_each_parts_lever_is_its_own() {
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let (sphere, _) = unit_sphere_and_cylinder();
    let normal = Vec3::new(1.0, 0.0, 0.03).normalize();
    let a = Vec3::new(0.0, 1.0, 0.0);
    let b = normal.cross(a);
    for about in [2.0f64, 3.7, 5.5] {
        let (sin, cos) = about.sin_cos();
        let turned = |v: Vec3<f64>| Vec3::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos, v.z);
        let circle = (Vec3::new(0.0, 0.0, 0.0), turned(a), turned(b));
        let arc = conic_arc(circle, 0.6, 2.0, 1);
        let image = chart_pcurve(&geom::Curve3::Nurbs(Arc::new(arc)), &sphere, band)
            .unwrap_or_else(|e| panic!("turned {about}: an image, got {e:?}"));
        let bound = image
            .speed_bound(0.0, 1.0)
            .unwrap_or_else(|e| panic!("turned {about}: a bound, got {e:?}"));
        let moved = sampled(&image, (0.0, 1.0), 4_000, (true, false));
        dominates(&format!("turned {about}"), moved, bound);
        assert!(
            bound.0 <= BY_A_POLE_SLACK * moved.0,
            "turned {about}: the azimuth bound {} against the sampled {}",
            bound.0,
            moved.0
        );
    }
}

/// How far above its sampled tube speed a quarter round a torus's tube
/// may read, wherever the quarter starts. Measured 1.27 to 1.56 over the
/// phases (1.414 where the mint cuts the quarter in two).
const TUBE_QUARTER_SLACK: f64 = 1.7;

/// **A quarter round a torus's tube is bounded near its speed at every
/// phase.** The one-span rational quarter of a meridian circle of a
/// torus of major radius 1 (minor 0.3 and 0.05), started at each tube
/// angle of [`QUARTER_TURNS`], through the kernel's own door
/// ([`chart_pcurve`]) at the run's ε. The box of its meridian half-plane
/// starts `r·sin s` from the core circle where the curve stands `r` off.
/// Over the whole quarter and its middle fifth the bound answers and
/// dominates the sampled image on both channels, and over the quarter
/// the tube bound reads within [`TUBE_QUARTER_SLACK`] of the tube
/// angle's sampled speed.
///
/// *Breaks if* a part on a torus is not halved against the core circle,
/// or is halved on its `ρ` extent alone (each a mutant run against it).
#[test]
fn a_quarter_round_a_torus_tube_is_bounded_at_every_phase() {
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    for minor in [0.3, 0.05] {
        let (torus, meridian) = unit_torus_and_meridian(minor, 0.7);
        for phase in QUARTER_TURNS {
            let quarter = conic_arc(meridian, phase, FRAC_PI_2, 1);
            let image = chart_pcurve(&geom::Curve3::Nurbs(Arc::new(quarter)), &torus, band)
                .unwrap_or_else(|e| panic!("minor {minor} from {phase}: an image, got {e:?}"));
            assert!(matches!(image, Pcurve::Projected(_)), "{image:?}");
            for span in [(0.0, 1.0), (0.4, 0.6)] {
                let name = format!("minor {minor} from {phase} over {span:?}");
                let bound = image
                    .speed_bound(span.0, span.1)
                    .unwrap_or_else(|e| panic!("{name}: a bound, got {e:?}"));
                let moved = sampled(&image, span, 4_000, (true, true));
                dominates(&name, moved, bound);
                assert!(
                    bound.1 <= TUBE_QUARTER_SLACK * moved.1,
                    "{name}: the tube bound {} against the sampled {}",
                    bound.1,
                    moved.1
                );
            }
        }
    }
}

/// **A net at the ends of the floats' range refuses.** Quadratics whose
/// controls stand at `±10³⁰⁸` (their differences overflow), and one whose
/// weights run from `10⁻³⁰⁰` to `10³⁰⁰`: no span of any has a finite
/// certified speed, and each refuses [`NoSpeedBound::NetUnbounded`] over
/// its domain and over a span inside it, on every chart.
///
/// *Breaks if* a span's speed that is not finite or not certified is
/// read (a mutant run against it).
#[test]
fn a_net_at_the_ends_of_the_floats_range_refuses() {
    let quadratic = |x: [f64; 3], weights: [f64; 3]| {
        Arc::new(
            geom::NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![
                    Point3::new(x[0], 0.5, 0.0),
                    Point3::new(x[1], 0.6, 0.1),
                    Point3::new(x[2], 0.7, 0.0),
                ],
                weights.to_vec(),
            )
            .unwrap(),
        )
    };
    for (what, net) in [
        (
            "controls at the range's ends",
            quadratic([1e308, -1e308, 1e308], [1.0, 1.0, 1.0]),
        ),
        (
            "those, rational",
            quadratic([1e308, -1e308, 1e308], [1.0, 2.0, 1.0]),
        ),
        (
            "weights 600 orders apart",
            quadratic([1.0, 2.0, 3.0], [1e-300, 1e300, 1e-300]),
        ),
    ] {
        for (name, chart, _) in projected_charts() {
            for span in [(0.0, 1.0), (0.3, 0.6)] {
                assert_eq!(
                    image(chart, &net).speed_bound(span.0, span.1),
                    Err(NoSpeedBound::NetUnbounded),
                    "{what} on the {name} over {span:?}"
                );
            }
        }
    }
}

/// How far apart the azimuth bounds of the arc by a pole may read
/// between its turns. Measured 1.086; at a depth of 6 the two last turns
/// read 827.7 and 1422.1, 1.718 apart.
const BY_A_POLE_SPREAD: f64 = 1.2;

/// **An arc 0.002 from a pole reads alike at every turn of the chart
/// frame.** Four rational spans of 87.5° each of a small circle of the
/// unit sphere that passes 0.0018 from the pole axis (its image's azimuth
/// moves at 567), the chart frame turned about that axis by eight turns:
/// at each the bound answers and dominates the sampled image, and the
/// largest azimuth bound is within [`BY_A_POLE_SPREAD`] of the least. A
/// part beside the closest approach has to be halved until it is short
/// against 0.0018, a thousandth of its span.
///
/// *Breaks if* the halving stops at a depth of 6 (a mutant run against
/// it): a search drew this arc and those two last turns.
#[test]
fn an_arc_two_thousandths_from_a_pole_reads_alike_at_every_turn() {
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let (sphere, _) = unit_sphere_and_cylinder();
    let circle = (
        Vec3::new(
            0.103_060_913_213_019_04,
            0.107_022_090_919_719_94,
            -0.022_894_051_796_249_76,
        ),
        Vec3::new(0.0, 0.206_808_907_716_804_66, 0.966_762_979_382_331_6),
        Vec3::new(
            -0.719_742_904_613_378_2,
            0.662_773_867_459_709_7,
            -0.141_779_880_400_631_16,
        ),
    );
    let (mut least, mut most) = (f64::INFINITY, 0.0f64);
    for about in [
        0.0,
        1e-3,
        0.5,
        0.355_909_370_997_547_3,
        5.536_229_360_706_578,
        3.951_303_773_517_564_5,
        3.930_278_811_183_088_6,
        0.913_241_626_324_813_1,
    ] {
        let (sin, cos) = f64::sin_cos(about);
        let turned = |v: Vec3<f64>| Vec3::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos, v.z);
        let arc = conic_arc(
            (turned(circle.0), turned(circle.1), turned(circle.2)),
            0.320_951_658_121_344_85,
            87.5f64.to_radians(),
            4,
        );
        let image = chart_pcurve(&geom::Curve3::Nurbs(Arc::new(arc)), &sphere, band)
            .unwrap_or_else(|e| panic!("turned {about}: an image, got {e:?}"));
        let bound = image
            .speed_bound(0.0, 4.0)
            .unwrap_or_else(|e| panic!("turned {about}: a bound, got {e:?}"));
        let moved = sampled(&image, (0.0, 4.0), 8_000, (true, false));
        dominates(&format!("turned {about}"), moved, bound);
        least = least.min(bound.0);
        most = most.max(bound.0);
    }
    assert!(
        most <= BY_A_POLE_SPREAD * least,
        "the azimuth bound reads {least} at one turn and {most} at another"
    );
}

/// **A net lying along a torus's core circle refuses within its
/// budget.** A quarter of the circle of radius 2 about the axis in the
/// plane `z = 0`, read on a torus chart of major radius 2 (a hand-built
/// image: no torus holds its own core circle). Every half of it is as
/// wide against its distance from the core as the whole, so halving buys
/// nothing at any depth: it refuses [`NoSpeedBound::ThroughSingularSet`]
/// once its part has spent its restrictions.
///
/// *Breaks if* a part is halved without a budget (a mutant run against
/// it: the row then spends a million restrictions). This row's clock is
/// the budget's one holder, since the restriction count has no reader a
/// test can ask: 2 s, a factor of 400 above the 5 ms measured within the
/// budget and a factor of 9 under the 18.7 s measured without it.
#[test]
fn a_net_along_a_torus_core_circle_refuses_within_its_budget() {
    let core = (
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(0.0, 2.0, 0.0),
    );
    let net = Arc::new(conic_arc(core, 0.3, FRAC_PI_2, 1));
    let began = std::time::Instant::now();
    let got = image(ProjectedChart::Torus { major: 2.0 }, &net).speed_bound(0.0, 1.0);
    assert_eq!(got, Err(NoSpeedBound::ThroughSingularSet));
    // Measured 5 ms within the budget and 18.7 s without it.
    assert!(
        began.elapsed() < std::time::Duration::from_secs(2),
        "the refusal took {:?}",
        began.elapsed()
    );
}

/// **A part that spends its budget still reads a bound where it stands
/// off the singular set.** The same quarter a thousandth above the core
/// circle's plane, on the same chart: it is wide against that thousandth
/// until its parts are as short, about three thousand of them, more than
/// its budget of restrictions, so the rest of it is read as it stands
/// (that it spends the budget was measured once with a counter no test
/// keeps; no row reads a count). The bound answers, dominates the sampled image on both
/// channels, and its azimuth reads within [`QUARTER_SLACK`] of the
/// sampled speed.
///
/// *Breaks if* spending the budget is a refusal of its own. That the
/// open parts are read and not dropped is
/// [`a_net_that_spends_its_budget_is_bounded_where_its_open_parts_are`]'s.
#[test]
fn a_net_beside_a_torus_core_circle_spends_its_budget_and_is_bounded() {
    let beside = (
        Vec3::new(0.0, 0.0, 1e-3),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(0.0, 2.0, 0.0),
    );
    let net = Arc::new(conic_arc(beside, 0.3, FRAC_PI_2, 1));
    let image = image(ProjectedChart::Torus { major: 2.0 }, &net);
    let bound = image
        .speed_bound(0.0, 1.0)
        .unwrap_or_else(|e| panic!("a bound, got {e:?}"));
    let moved = sampled(&image, (0.0, 1.0), 4_000, (true, true));
    dominates("beside the core circle", moved, bound);
    assert!(
        bound.0 <= QUARTER_SLACK * moved.0,
        "the azimuth bound {} against the sampled {}",
        bound.0,
        moved.0
    );
}

/// How far above its sampled azimuth speed a thin ring's equator arc may
/// read. Measured 1.00.
const THIN_RING_SLACK: f64 = 1.1;

/// **A thin ring's equator arc reads on the image's own pieces.** A
/// one-span rational quarter of the inner equator of a ring torus of
/// major radius 2 and minor 0.01 and 0.001, through the kernel's own door
/// ([`chart_pcurve`]): it lies in the core circle's plane, the tube's
/// width from the core, and the mint cuts its image into 154 and 1,419
/// pieces. Read part by part on those pieces the bound answers, dominates
/// the sampled image on both channels, and its azimuth reads within
/// [`THIN_RING_SLACK`] of the sampled speed. Read as one piece the same
/// net spends its part's budget still wide against the core and refuses.
///
/// *Breaks if* the image's piece breaks are not cut at (a mutant run
/// against it: both refuse `ThroughSingularSet`).
#[test]
fn a_thin_rings_equator_arc_reads_on_the_images_own_pieces() {
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let frame = geom::Frame::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    for minor in [1e-2, 1e-3] {
        let ring = geom::RingTorus::fixture(2.0, minor, geom_core::Tol::witness());
        let torus = geom::Surface::Torus { frame, ring };
        let inner = 2.0 - minor;
        let equator = (
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(inner, 0.0, 0.0),
            Vec3::new(0.0, inner, 0.0),
        );
        let arc = conic_arc(equator, 0.3, FRAC_PI_2, 1);
        let image = chart_pcurve(&geom::Curve3::Nurbs(Arc::new(arc)), &torus, band)
            .unwrap_or_else(|e| panic!("minor {minor}: an image, got {e:?}"));
        assert!(matches!(image, Pcurve::Projected(_)), "{image:?}");
        let bound = image
            .speed_bound(0.0, 1.0)
            .unwrap_or_else(|e| panic!("minor {minor}: a bound, got {e:?}"));
        let moved = sampled(&image, (0.0, 1.0), 4_000, (true, true));
        dominates(&format!("minor {minor}"), moved, bound);
        assert!(
            bound.0 <= THIN_RING_SLACK * moved.0,
            "minor {minor}: the azimuth bound {} against the sampled {}",
            bound.0,
            moved.0
        );
    }
}

/// **A net that spends its budget is bounded where its open parts
/// are.** A quarter of the ellipse of radii 2.01 and 1.9999 about the
/// axis, `10⁻⁷` above the core circle's plane of a torus of major radius
/// 2 (a hand-built image): it runs beside the core circle, so it spends
/// its part's restrictions long before its end, and it crosses the
/// core's radius just short of its end, where the tube angle turns at
/// 29,391 (sampled). The parts still open when the budget ends hold that
/// crossing and are read as they stand. The bound answers and is at or
/// above the image's speed sampled at 400,000 points of the span, on
/// both channels.
///
/// *Breaks if* the parts still open when the budget is spent are dropped
/// (a mutant run against it: the tube bound then reads 1,841, a
/// sixteenth of the image's speed).
#[test]
fn a_net_that_spends_its_budget_is_bounded_where_its_open_parts_are() {
    let beside = (
        Vec3::new(0.0, 0.0, 1e-7),
        Vec3::new(2.01, 0.0, 0.0),
        Vec3::new(0.0, 1.9999, 0.0),
    );
    let net = Arc::new(conic_arc(beside, 0.0, FRAC_PI_2, 1));
    let image = image(ProjectedChart::Torus { major: 2.0 }, &net);
    let bound = image
        .speed_bound(0.0, 1.0)
        .unwrap_or_else(|e| panic!("a bound, got {e:?}"));
    let moved = sampled(&image, (0.0, 1.0), 400_000, (true, true));
    assert!(moved.1 > 1e4, "the fast stretch was sampled: {moved:?}");
    dominates("across the core's radius", moved, bound);
}

/// `image` read as leaving its chart's singular set at its start.
fn leaving_the_set(mut image: Pcurve<f64>, net: &geom::NurbsCurve3<f64>) -> Pcurve<f64> {
    let Pcurve::Projected(projected) = &mut image else {
        unreachable!("a projected image")
    };
    let stated = SingularEnds {
        start: true,
        end: false,
    };
    projected.ends = NetEnds::of(net, stated);
    image
}

/// **A held image answers what one read afresh does**, to the bit, on every
/// chart, and where its start is read on the singular set: over the whole domain, over spans that end inside a part, on a
/// knot, on a break and at one point, whichever was asked first.
#[test]
fn a_held_image_answers_what_one_read_afresh_does() {
    let net = flat_ring(24);
    let knot = net.knot_values().values()[7];
    let spans = [
        (0.0, 1.0),
        (0.0, 0.5),
        (0.13, 0.131),
        (0.21, 0.83),
        (knot, 0.9),
        (knot, knot),
        (0.3, 0.3),
        (0.0, 1.0),
    ];
    let charts = projected_charts().into_iter();
    let images = charts.map(|(name, chart, _)| (name, image(chart, &net)));
    let leaving = leaving_the_set(image(ProjectedChart::Sphere, &net), &net);
    for (name, image) in images.chain([("leaving the pole", leaving)]) {
        let Pcurve::Projected(projected) = &image else {
            unreachable!("a projected image")
        };
        for (t0, t1) in spans {
            assert_eq!(
                image.speed_bound(t0, t1),
                super::speed::net_speeds_unheld(projected, (t0, t1)),
                "{name}, [{t0}, {t1}]"
            );
        }
    }
}

/// **An image is read once for its numbers, and a span of it once**:
/// another value of the same bits, on this thread or another, answers
/// from what is held; a span not asked before is worked out off the held
/// table; and an image that differs in a control, a weight, a knot, a break,
/// its chart or an end on the singular set has a table of its own. Red where the table is held on the curve or on
/// the thread, or where the key leaves a number out.
#[test]
fn an_image_is_read_once_for_its_numbers() {
    // No other row's net, since the tables are the process's.
    let numbered = |x: f64, weight: f64, knot: f64| {
        let mut knots = vec![0.0; 4];
        knots.extend([knot, 0.4, 0.6, 0.7, 0.9]);
        knots.extend([1.0; 4]);
        let controls = (0..9)
            .map(|i| Point3::new(x, 0.1 * f64::from(i), 0.7 - 0.05 * f64::from(i)))
            .collect();
        let mut weights = vec![1.0; 9];
        weights[4] = weight;
        let kv = KnotVector::clamped(knots, 3).unwrap();
        Arc::new(geom::NurbsCurve3::new(kv, controls, weights).unwrap())
    };
    let net = |x: f64| numbered(x, 0.8, 0.2);
    let on = |x: f64, chart| image(chart, &net(x));
    let formed = |image: &Pcurve<f64>, (t0, t1): (f64, f64)| {
        let before = net_speeds_formed();
        image.speed_bound(t0, t1).expect("clear of the axis");
        let after = net_speeds_formed();
        (after.0 - before.0, after.1 - before.1)
    };
    let (sphere, x) = (ProjectedChart::Sphere, 0.612_5);
    assert_eq!(formed(&on(x, sphere), (0.0, 1.0)), (1, 1), "the first");
    assert_eq!(formed(&on(x, sphere), (0.0, 1.0)), (0, 0), "an equal image");
    assert_eq!(formed(&on(x, sphere), (0.1, 0.4)), (0, 1), "another span");
    let there = std::thread::scope(|s| {
        s.spawn(|| formed(&on(x, sphere), (0.1, 0.4)))
            .join()
            .expect("the thread ends")
    });
    assert_eq!(there, (0, 0), "another thread");
    assert_eq!(formed(&on(0.612_6, sphere), (0.0, 1.0)), (1, 1), "moved");
    for (what, other) in [
        ("another weight", numbered(x, 0.81, 0.2)),
        ("another knot", numbered(x, 0.8, 0.21)),
    ] {
        assert_eq!(formed(&image(sphere, &other), (0.0, 1.0)), (1, 1), "{what}");
    }
    for (what, chart) in [
        ("another chart", ProjectedChart::Torus { major: 2.0 }),
        ("another ring", ProjectedChart::Torus { major: 2.5 }),
        ("a spheroid", ProjectedChart::Spheroid { unstretch: 2.0 }),
        ("another", ProjectedChart::Spheroid { unstretch: 2.5 }),
    ] {
        assert_eq!(formed(&on(x, chart), (0.0, 1.0)), (1, 1), "{what}");
    }
    let leaving = leaving_the_set(on(x, sphere), &net(x));
    assert_eq!(formed(&leaving, (0.0, 1.0)), (1, 1), "an end on the pole");
    let halves = projected_in_pieces(sphere, FramedCarrier::Net(net(x)), &[0.0, 0.45, 1.0]);
    assert_eq!(formed(&halves, (0.0, 1.0)), (1, 1), "another break");
}
