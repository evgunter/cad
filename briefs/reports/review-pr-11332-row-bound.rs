
/// **The sides' bound holds at any degree**, on knots that repeat inside,
/// under weights a thousand times apart, and at an enclosure: there each
/// length encloses the one read in `f64`, so its upper end is a bound too.
///
/// *Breaks if* the pairs are cut to the nearer places of a span, or a scalar's
/// `max` or `abs` loses an upper end.
#[test]
fn the_sides_bound_holds_at_any_degree_and_at_an_enclosure() {
    use crate::pcurve_cache::sides_apart;
    use geom_core::test_support::RawEnds;
    let mut rng = test_utils::fuzz::pinned("the sides bound", 0x5ea1_b01d);
    for case in 0..150 {
        let degree = 1 + case % 9;
        let mut knots = vec![0.0; degree + 1];
        let mut at = 0.0;
        for _ in 0..case % 4 {
            at += rng.range(0.05, 1.0);
            let times = 1 + rng.below(degree);
            knots.extend(vec![at; times]);
        }
        knots.extend(vec![at + 1.0; degree + 1]);
        let across = KnotVector::clamped(knots, degree).unwrap();
        let points: Vec<_> = (0..across.control_count())
            .map(|_| {
                Point3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                )
            })
            .collect();
        let weights = (0..2 * points.len())
            .map(|_| Real::exp(rng.range(-3.5, 3.5)))
            .collect();
        let net = NurbsSurface::new(
            KnotVector::unit_segment(core::num::NonZeroUsize::MIN),
            across,
            [points.clone(), points].concat(),
            weights,
        )
        .unwrap();
        let most = sides_apart(&net, crate::ChartAxis::U)
            .unwrap()
            .into_iter()
            .fold(0.0, f64::max);
        let apart = (0..=300)
            .map(|k| f64::from(k) / 300.0 * (at + 1.0))
            .map(|v| net.eval(0.0, v).distance(net.eval(1.0, v)))
            .fold(0.0, f64::max);
        assert!(
            apart <= most * (1.0 + 1e-11),
            "degree {degree}: {apart} past {most}"
        );
        let enclosed = sides_apart(
            &net.fixture_at(geom_core::Interval::from_f64),
            crate::ChartAxis::U,
        )
        .unwrap()
        .into_iter()
        .map(|x| x.hi())
        .fold(0.0, f64::max);
        assert!(most <= enclosed, "degree {degree}: {enclosed} under {most}");
    }
}
