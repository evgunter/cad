//! **Review row (PR 9225): `NurbsCurve2::knots_scaled(k)` over the knot
//! vectors its own row leaves out.** The lane's row
//! (`geom-brep` `stretched_rows::a_stated_net_is_restated_and_a_fit_is_not`)
//! reads one quadratic with one simple interior knot on `[0.25, 3]`.
//! Here: an interior knot of full multiplicity (a C0 joint), a cubic, a
//! domain that straddles zero and one that is wholly negative, a
//! non-rational and a rational net, and `k` a few `ε` either side of one
//! (what a squared direction produces) and far from it. For each:
//! every knot is the old one times `k` bit for bit, the net and weights
//! are kept, the result reads at `k·t` what the source reads at `t` to
//! rounding, and a sub-span of the domain stays inside the scaled domain
//! once both are scaled (the product is monotone, so a row that spans
//! part of its net's domain still does).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::NurbsCurve2;
use geom_core::Point2;
use geom_core::spline::KnotVector;

fn nets() -> Vec<(&'static str, NurbsCurve2<f64>)> {
    let p = |x: f64, y: f64| Point2::new(x, y);
    let ctrl = |n: usize| -> Vec<Point2<f64>> {
        (0..n)
            .map(|i| {
                let x = i as f64;
                p(10.0 * x - 7.0, 3.0 * (x * 1.3).sin() + 0.1 * x * x)
            })
            .collect()
    };
    let w = |n: usize, rational: bool| -> Vec<f64> {
        (0..n)
            .map(|i| {
                if rational {
                    1.0 + 0.3 * ((i % 3) as f64 - 1.0)
                } else {
                    1.0
                }
            })
            .collect()
    };
    let make = |knots: Vec<f64>, degree: usize, rational: bool| {
        let n = knots.len() - degree - 1;
        NurbsCurve2::new(
            KnotVector::clamped(knots, degree).unwrap(),
            ctrl(n),
            w(n, rational),
        )
        .unwrap()
    };
    vec![
        (
            "quadratic, a C0 interior joint, straddling zero, rational",
            make(vec![-1.5, -1.5, -1.5, 0.1, 0.1, 2.25, 2.25, 2.25], 2, true),
        ),
        (
            "cubic, a double and a simple interior knot, negative domain",
            make(
                vec![
                    -9.0, -9.0, -9.0, -9.0, -7.3, -7.3, -4.1, -2.0, -2.0, -2.0, -2.0,
                ],
                3,
                false,
            ),
        ),
        (
            "cubic, a triple interior knot, from zero, rational",
            make(
                vec![0.0, 0.0, 0.0, 0.0, 0.7, 0.7, 0.7, 1e3, 1e3, 1e3, 1e3],
                3,
                true,
            ),
        ),
        (
            "degree 1, three spans, far from zero",
            make(
                vec![1e6, 1e6, 1e6 + 1.0, 1e6 + 2.5, 1e6 + 4.0, 1e6 + 4.0],
                1,
                false,
            ),
        ),
    ]
}

#[test]
fn review_knots_scaled_keeps_the_curve_over_every_knot_shape() {
    let ks = [
        1.0 + 2.0 * f64::EPSILON,
        1.0 - 3.0 * f64::EPSILON,
        1.0 + 20.0 * f64::EPSILON,
        1.0 - 14.0 * f64::EPSILON,
        0.37,
        2.9,
    ];
    for (name, net) in nets() {
        for k in ks {
            let moved = net
                .knots_scaled(k)
                .unwrap_or_else(|e| panic!("{name}, k = {k}: {e:?}"));
            let (old, new) = (net.knot_values().values(), moved.knot_values().values());
            assert_eq!(old.len(), new.len(), "{name}, k = {k}: multiplicities kept");
            for (a, b) in old.iter().zip(new) {
                assert_eq!((a * k).to_bits(), b.to_bits(), "{name}, k = {k}: knot {a}");
            }
            for (a, b) in net.control().iter().zip(moved.control()) {
                assert_eq!(
                    (a.x.to_bits(), a.y.to_bits()),
                    (b.x.to_bits(), b.y.to_bits())
                );
            }
            let (lo, hi) = net.knot_values().domain();
            let (nlo, nhi) = moved.knot_values().domain();
            // A sub-span stays inside the scaled domain.
            let (s0, s1) = (lo + 0.25 * (hi - lo), lo + 0.75 * (hi - lo));
            assert!(
                nlo <= s0 * k && s1 * k <= nhi,
                "{name}, k = {k}: a sub-span"
            );
            let scale = net
                .control()
                .iter()
                .fold(1.0f64, |m, c| m.max(c.x.abs()).max(c.y.abs()));
            // The parameter's own rounding, carried to the image: a
            // rounding of `t·k` relative to the shortest span, times the
            // net's size.
            let shortest = old
                .windows(2)
                .map(|w| w[1] - w[0])
                .filter(|d| *d > 0.0)
                .fold(f64::INFINITY, f64::min);
            let reach = lo.abs().max(hi.abs());
            let bound = 64.0 * f64::EPSILON * scale * (1.0 + reach / shortest);
            for i in 0..=64 {
                let t = lo + (hi - lo) * f64::from(i) / 64.0;
                let (a, b) = (net.eval(t), moved.eval((t * k).clamp(nlo, nhi)));
                let off = (a.x - b.x).abs().max((a.y - b.y).abs());
                assert!(
                    off <= bound,
                    "{name}, k = {k}, t = {t}: off {off:e} > {bound:e}"
                );
            }
        }
    }
}

/// A scale that is not positive is refused typed, and so is one whose
/// rounding puts two breakpoints on one value: `2 − 2ε` and `2 − ε` are
/// neighbours, and both times `1 + ε` round to `2`. Never a panic, and
/// never a silently merged knot.
#[test]
fn review_knots_scaled_refuses_a_collapsing_scale() {
    let (_, net) = nets().remove(0);
    for k in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(net.knots_scaled(k).is_err(), "k = {k}");
    }
    let e = f64::EPSILON;
    let (a, b) = (2.0 - 2.0 * e, 2.0 - e);
    let k = 1.0 + e;
    assert!(
        a < b && a * k == b * k,
        "the two neighbours collapse under k"
    );
    let close = NurbsCurve2::new(
        KnotVector::clamped(vec![0.0, 0.0, a, b, 3.0, 3.0], 1).unwrap(),
        vec![
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(1.0, 1.0),
            Point2::new(2.0, 1.0),
        ],
        vec![1.0; 4],
    )
    .unwrap();
    assert!(
        matches!(
            close.knots_scaled(k),
            Err(geom_core::spline::SplineError::KnotRunsNotIncreasing { .. })
        ),
        "a collapse is refused as runs that no longer ascend: {:?}",
        close.knots_scaled(k).map(|_| ())
    );
}
