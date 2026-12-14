// REVIEW PROBES, delta round (PR 8634 at 1a793f283f): included into
// `contact_depth_rows`.

/// The bowl `(u, v) ↦ (u, v, A(u) + A(v))`, `A` the quadratic whose
/// Bernstein coefficients on `[0, 1]` are `a`.
fn review_bowl(a: [f64; 3]) -> Surface<Interval> {
    use geom_core::spline::{KnotVector, Knots};
    let knots = |at: Vec<f64>| {
        Knots::from(KnotVector::clamped(at, 2).unwrap()).lift(Interval::from_f64)
    };
    let xs = [0.0, 0.5, 1.0];
    let mut points = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            points.push(p3(xs[i], xs[j], a[i] + a[j]));
        }
    }
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(
            knots(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            knots(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            points,
            vec![iv0(1.0); 9],
        )
        .unwrap(),
    ))
}

/// PROBE (claims 2a, 3a): a spline corner exactly tangent to `z = 0`,
/// curvature 1 both ways (`z = (Δu² + Δv²)/2`), a valid contact of zero
/// rate. With the corner in the chart's interior, at the chart's own
/// corner `(0, 0)`, and at `(1, 1)`. None may refuse.
#[test]
fn review_a_spline_corner_at_the_charts_own_corner() {
    let cases: [(&str, [f64; 3], f64, (Side, Side)); 3] = [
        ("interior (½, ½)", [0.125, -0.125, 0.125], 0.5, (Side::XLo, Side::YLo)),
        ("the chart's corner (0, 0)", [0.0, 0.0, 0.5], 0.0, (Side::XLo, Side::YLo)),
        ("the chart's corner (1, 1)", [0.5, 0.0, 0.0], 1.0, (Side::XHi, Side::YHi)),
    ];
    let mut refused = Vec::new();
    for (what, a, c, (sx, sy)) in cases {
        let s = review_bowl(a);
        for h in [0.2, 2e-2, 2e-3, 2e-4] {
            let range = if sx == Side::XLo { (c, c + h) } else { (c - h, c) };
            let p = || Presented {
                surface: &s,
                map: Map::Chart,
                x: range,
                y: range,
                zero: Zero::Point(sx, sy, key(2)),
                corner: false,
                cache: Cache::default(),
            };
            let cell = cornered(&ground(), &p(), (sx, sy), band());
            let point = Presented {
                x: (c, c),
                y: (c, c),
                ..p()
            };
            let here = cornered(&ground(), &point, (sx, sy), band());
            let jet = point.jet();
            let got = end_parted(
                &ground(),
                &Presentation::Of(Box::new(p())),
                (key(1), &[key(2)], &[]),
                band(),
            );
            eprintln!(
                "REVIEW corner {what} h={h:e}: cell κ={:?} point κ={:?} point jet.x={:?} -> {got:?}",
                cell.map(|k| (k.lo(), k.hi())),
                here.map(|k| (k.lo(), k.hi())),
                (jet.0.x.lo(), jet.0.x.hi()),
            );
            if matches!(got, Depth::Refuse(_)) {
                refused.push((what, h, got));
            }
        }
    }
    assert!(refused.is_empty(), "a valid tangent corner refused at its point: {refused:?}");
}

/// PROBE (claim 2a): `hair`'s box holds the point and has extent, at 0,
/// at a range's ends, at large and tiny magnitudes; and says where it
/// leaves `within`.
#[test]
fn review_hair_holds_the_point() {
    for a in [0.0, 1.0, -1.0, 0.5, 1e-300, -1e-300, 1e300, 3.0e-16, 123456.789] {
        for within in [(a, a), (a, a + 1.0), (a - 1.0, a), (a - 1.0, a + 1.0), (a, a + 1e-18 * (1.0 + a.abs()))] {
            let (lo, hi) = hair((a, a), within);
            assert!(lo <= a && a <= hi && lo < hi, "a={a:e} within={within:?}: {lo:e}..{hi:e}");
            let inside = within.0 <= lo && hi <= within.1;
            if !inside {
                eprintln!("REVIEW hair a={a:e} within={within:?}: leaves it, {lo:e}..{hi:e}");
            }
        }
    }
}
