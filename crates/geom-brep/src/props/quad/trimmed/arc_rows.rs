//! **A cut's image read along arcs beside its pieces** ([`super::Arcs`]): what
//! the reading holds, how fast it narrows, and what takes its chord instead.

use geom_core::Tol;
use geom_core::test_support::RawEnds as _;

use super::tests::{clamped, curved_rational, iso, net_of, reference};
use super::*;
use crate::props::quad::KERNEL_QUESTION_WORK;
use crate::props::quad::run::LaneEnd;
use crate::props::quad::test_target::patch;

/// The spline of `coefficients` of degree `p` on evenly spread inner knots, as
/// `(clamped knots, value)`.
fn spline(p: usize, coefficients: Vec<f64>) -> (Vec<f64>, impl Fn(f64) -> f64) {
    let inner = coefficients.len() - p - 1;
    #[allow(clippy::cast_precision_loss)]
    let knots: Vec<f64> = (1..=inner).map(|i| i as f64 / (inner + 1) as f64).collect();
    let knots = clamped(p, &knots);
    let kv = KnotVector::clamped(knots.clone(), p).unwrap();
    let row: Vec<Interval> = coefficients.iter().map(|&c| pt(c)).collect();
    let spans = kv.with_coeffs(&row).unwrap().bernstein_spans(&[]);
    let spans: Vec<Vec<f64>> = (spans.spans().iter())
        .map(|row| row.iter().map(|&x| mid(x)).collect())
        .collect();
    let breaks: Vec<f64> = kv.breakpoints().collect();
    let value = move |t: f64| {
        let (lo, hi) = cell_of(&breaks, t);
        let k = breaks.iter().position(|b| *b == lo).unwrap();
        let s = (t - lo) / (hi - lo);
        let mut c = spans[k].clone();
        while c.len() > 1 {
            c = c.windows(2).map(|w| w[0] + (w[1] - w[0]) * s).collect();
        }
        c[0]
    };
    (knots, value)
}

/// The top of a face over `0 ≤ u ≤ 1`, walked from `u = 1` to `u = 0`, of
/// height the spline of `coefficients` at `1 − u`.
fn top(p: usize, coefficients: Vec<f64>) -> (TrimChord, impl Fn(f64) -> f64) {
    let (first, last) = (coefficients[0], coefficients[coefficients.len() - 1]);
    let (knots, height) = spline(p, coefficients.clone());
    // `u = 1 − t` on the same knots: its coefficients are the knots' means.
    #[allow(clippy::cast_precision_loss)]
    let mean = |i: usize| {
        let sum = knots[i + 1..=i + p]
            .iter()
            .fold(Interval::zero(), |sum, &k| sum + pt(k));
        Interval::one() - sum / pt(p as f64)
    };
    let control: Vec<RPt2> = (coefficients.iter().enumerate())
        .map(|(i, &v)| (mean(i), pt(v)))
        .collect();
    let n = control.len();
    let chord = TrimChord {
        a: (pt(1.0), pt(first)),
        b: (pt(0.0), pt(last)),
        piece: Some(
            TrimPiece::new(
                KnotVector::clamped(knots, p).unwrap(),
                control,
                vec![1.0; n],
            )
            .unwrap(),
        ),
        forward: true,
        env: pt(0.0),
    };
    (chord, move |u: f64| height(1.0 - u))
}

/// The face under `top` on `chart`, read for `rounds` rounds: each round's
/// flux, held to the reference, how the call ended, and what it spent.
fn read_under(
    what: &str,
    chart: &reference::Chart,
    (top, height): (TrimChord, impl Fn(f64) -> f64),
    rounds: usize,
) -> (Vec<Interval>, LaneEnd, usize) {
    let (ku, kv, control) = net_of(chart);
    let net = patch(&ku, &kv, &control, &chart.weights);
    let (right, left) = (mid(top.a.1), mid(top.b.1));
    // The truth is read between the height's own breaks, where it is one
    // polynomial.
    let piece = top.piece.as_ref().unwrap();
    let mut breaks: Vec<f64> = piece.knots.breakpoints().map(|t| 1.0 - t).collect();
    breaks.reverse();
    let chords = [
        iso((0.0, 0.0), (1.0, 0.0)),
        iso((1.0, 0.0), (1.0, right)),
        top,
        iso((0.0, left), (0.0, 0.0)),
    ];
    let mut read = Vec::new();
    let run = trimmed_patch_face_rounds::<f64>(
        &net,
        &[&chords],
        Band::linear(Tol::witness()).unwrap(),
        RoundWindow {
            first: 0,
            last: rounds - 1,
            budget: KERNEL_QUESTION_WORK,
        },
        None,
        &mut |b, _| {
            read.push(b.flux);
            Ok(false)
        },
    )
    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let sub = 16usize.div_ceil(breaks.len());
    let truth = |sub| -> f64 {
        let over = |w: &[f64]| reference::region(chart, (w[0], w[1]), &|_| 0.0, &height, sub).0;
        breaks.windows(2).map(over).sum()
    };
    let (coarse, fine) = (truth(sub), truth(2 * sub));
    let slack = 1e-12 + 4.0 * (fine - coarse).abs();
    assert!(slack < 1e-10, "FIXTURE {what}: {coarse} and {fine}");
    for (r, x) in read.iter().enumerate() {
        assert!(
            x.lo() - slack <= fine && fine <= x.hi() + slack,
            "{what}, round {r}: {fine} outside {x:?}"
        );
    }
    (read, run.end, run.spent)
}

/// Charts whose weights stand still along `v`, with knots both ways.
fn charts() -> [(&'static str, reference::Chart); 3] {
    let w = |i: usize, _: usize| [1.0, 2.2, 0.8, 1.5, 1.0, 1.3][i];
    [
        ("(3,2)", curved_rational((3, 2), (&[0.35], &[0.5]), &w)),
        ("(2,1)", curved_rational((2, 1), (&[0.6], &[0.45]), &w)),
        ("(4,3)", curved_rational((4, 3), (&[], &[0.4]), &w)),
    ]
}

/// **A cut of one polynomial is read once**, to about its rounding, over knot
/// lines of the chart both ways, whichever its degree up to
/// [`MOST_POINTS`](super::super::curve). Red where a panel is read on another
/// cell, where the whole spans below are left out, where the crossings'
/// panels are dropped, and where what is rounding beside an arc is said to
/// narrow.
#[test]
fn a_cut_of_one_polynomial_is_read_once() {
    for (name, chart) in charts() {
        for heights in [
            vec![0.55, 0.95],
            vec![0.3, 1.1, 0.4],
            vec![0.9, 0.05, 0.95, 0.2],
            vec![0.6, 0.9, 0.1, 0.8, 0.5, 0.7],
        ] {
            let p = heights.len() - 1;
            let what = format!("{name} under degree {p}");
            let (read, end, _) = read_under(&what, &chart, top(p, heights), 4);
            assert_eq!((read.len(), end), (1, LaneEnd::Floor), "{what}: {read:?}");
            assert!(read[0].width() <= 1e-11, "{what}: {read:?}");
        }
    }
}

/// **A cut of many spans narrows with the fourth power of its pieces**, which
/// is a cubic's, and each round holds the reference: a cubic of 40 spans under
/// rounds of 8 to 64 pieces, none of which is one span. Its chords' lunes
/// narrow with the square. A round of the same height on 160 spans costs the same
/// (`[tolerance.measure]`). Red where the arc is a chord, where what lies
/// between it and the piece is not charged, and where it does not go through
/// the piece's points.
#[test]
fn a_cut_of_many_spans_narrows_at_fourth_order() {
    for (name, chart) in charts() {
        let heights = |spans: u32| -> Vec<f64> {
            (0..spans + 3)
                .map(|i| 0.55 + 0.3 * (7.0 * f64::from(i) / f64::from(spans + 2)).sin())
                .collect()
        };
        let round = |spans| read_under(name, &chart, top(3, heights(spans)), 1).2;
        let (few, many) = (round(40), round(160));
        assert!(
            many.abs_diff(few) * 20 <= few,
            "{name}: a round of 40 spans spends {few}, and of 160 {many}"
        );
        let (read, ..) = read_under(name, &chart, top(3, heights(40)), 4);
        let widths: Vec<f64> = read.iter().map(|x| x.width()).collect();
        assert_eq!(widths.len(), 4, "{name}: {widths:?}");
        for w in widths.windows(2) {
            assert!(w[1] <= w[0] / 9.0, "{name}: {widths:?}");
        }
    }
}

/// **An image that no arc is put beside takes its chords**, and holds the
/// reference still: a parabola stored at degree 10. Red where such a piece
/// refuses, and where its lune is not charged.
#[test]
fn an_image_of_a_high_degree_takes_its_chords() {
    let (name, chart) = charts().into_iter().next().unwrap();
    let mut heights = vec![0.3, 1.1, 0.4];
    while heights.len() < 11 {
        // Elevated by one degree.
        let n = heights.len();
        #[allow(clippy::cast_precision_loss)]
        let at = |i: usize| i as f64 / n as f64;
        heights = (0..=n)
            .map(|i| {
                let before = if i > 0 { at(i) * heights[i - 1] } else { 0.0 };
                let own = if i < n {
                    (1.0 - at(i)) * heights[i]
                } else {
                    0.0
                };
                before + own
            })
            .collect();
    }
    let (read, ..) = read_under(name, &chart, top(10, heights), 3);
    assert_eq!(read.len(), 3, "{read:?}");
    assert!(read[2].width() < 0.5 * read[0].width(), "{read:?}");
    assert!(read[0].width() > 1e-6, "FIXTURE: {read:?}");
}
