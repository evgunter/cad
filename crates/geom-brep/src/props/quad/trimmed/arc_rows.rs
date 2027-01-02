//! **A cut's image read along arcs beside its pieces** ([`super::Arcs`]): what
//! the reading holds, how fast it narrows, and what takes its chord instead.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(clippy::float_cmp)]

use geom_core::Tol;
use geom_core::test_support::RawEnds as _;

use super::tests::{clamped, curved_rational, iso, net_of, reference};
use super::*;
use crate::props::quad::KERNEL_QUESTION_WORK;
use crate::props::quad::run::LaneEnd;
use crate::props::quad::test_target::patch;

/// Clamped knots of degree `p` for `n` coefficients, the inner ones evenly
/// spread.
fn even_knots(p: usize, n: usize) -> Vec<f64> {
    let inner = n - p - 1;
    #[allow(clippy::cast_precision_loss)]
    let knots: Vec<f64> = (1..=inner).map(|i| i as f64 / (inner + 1) as f64).collect();
    clamped(p, &knots)
}

/// The spline of `coefficients` of degree `p` on `knots`, by its place.
fn spline(p: usize, knots: &[f64], coefficients: &[f64]) -> impl Fn(f64) -> f64 + use<> {
    let kv = KnotVector::clamped(knots.to_vec(), p).unwrap();
    let row: Vec<Interval> = coefficients.iter().map(|&c| pt(c)).collect();
    let spans = kv.with_coeffs(&row).unwrap().bernstein_spans(&[]);
    let spans: Vec<Vec<f64>> = (spans.spans().iter())
        .map(|row| row.iter().map(|&x| mid(x)).collect())
        .collect();
    let breaks: Vec<f64> = kv.breakpoints().collect();
    move |t: f64| {
        let (lo, hi) = cell_of(&breaks, t);
        let k = breaks.iter().position(|b| *b == lo).unwrap();
        let s = (t - lo) / (hi - lo);
        let mut c = spans[k].clone();
        while c.len() > 1 {
            c = c.windows(2).map(|w| w[0] + (w[1] - w[0]) * s).collect();
        }
        c[0]
    }
}

/// The same spline on one more knot, `t` (Boehm's rule).
fn with_knot(p: usize, (knots, row): (Vec<f64>, Vec<f64>), t: f64) -> (Vec<f64>, Vec<f64>) {
    let k = knots.partition_point(|x| *x <= t) - 1;
    let finer = (0..=row.len())
        .map(|i| {
            if i + p <= k {
                row[i]
            } else if i > k {
                row[i - 1]
            } else {
                let s = (t - knots[i]) / (knots[i + p] - knots[i]);
                row[i - 1] + (row[i] - row[i - 1]) * s
            }
        })
        .collect();
    let mut knots = knots;
    knots.insert(k + 1, t);
    (knots, finer)
}

/// The top of a face over `0 ≤ u ≤ 1`, walked from `u = 1` to `u = 0`, of
/// height the spline of `coefficients` at `1 − u`.
fn top(p: usize, coefficients: Vec<f64>) -> (TrimChord, impl Fn(f64) -> f64) {
    top_on(p, (even_knots(p, coefficients.len()), coefficients))
}

/// [`top`] on knots of its own.
fn top_on(
    p: usize,
    (knots, coefficients): (Vec<f64>, Vec<f64>),
) -> (TrimChord, impl Fn(f64) -> f64) {
    let (first, last) = (coefficients[0], coefficients[coefficients.len() - 1]);
    let height = spline(p, &knots, &coefficients);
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

/// The Bernstein row `row` raised by one degree.
fn elevated(row: &[f64]) -> Vec<f64> {
    let n = row.len();
    #[allow(clippy::cast_precision_loss)]
    let at = |i: usize| i as f64 / n as f64;
    (0..=n)
        .map(|i| {
            let before = if i > 0 { at(i) * row[i - 1] } else { 0.0 };
            let own = if i < n { (1.0 - at(i)) * row[i] } else { 0.0 };
            before + own
        })
        .collect()
}

/// The chord `c` whose image is stored the other way.
fn backward(mut c: TrimChord) -> TrimChord {
    c.piece = c.piece.map(|img| {
        let mut knots: Vec<f64> = img.knots.knots().iter().map(|k| 1.0 - k).collect();
        knots.reverse();
        let knots = KnotVector::clamped(knots, img.knots.degree()).unwrap();
        let (mut control, mut weights) = (img.control, img.weights);
        control.reverse();
        weights.reverse();
        TrimPiece::new(knots, control, weights).unwrap()
    });
    c.forward = !c.forward;
    c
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
/// [`MOST_POINTS`](super::super::curve), its image stored the way the walk
/// runs and the other. Red where a backward image's arc runs forward, where a panel is read on another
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
            for back in [false, true] {
                let (mut lid, height) = top(p, heights.clone());
                if back {
                    lid = backward(lid);
                }
                let (read, end, _) = read_under(&what, &chart, (lid, height), 4);
                assert_eq!((read.len(), end), (1, LaneEnd::Floor), "{what}: {read:?}");
                assert!(read[0].width() <= 1e-11, "{what}: {read:?}");
            }
        }
    }
}

/// **A cut of many spans narrows with the fourth power of its pieces**, which
/// is a cubic's, and each round holds the reference: a cubic of 40 spans under
/// rounds of 8 to 64 pieces, none of which is one span. Its chords' lunes
/// narrow with the square. The same height on 120 more knots costs no more
/// (`[tolerance.measure]`). Red where the arc is a chord, where what lies
/// between it and the piece is not charged, and where it does not go through
/// the piece's points.
#[test]
fn a_cut_of_many_spans_narrows_at_fourth_order() {
    for (name, chart) in charts() {
        let heights: Vec<f64> = (0..43)
            .map(|i| 0.55 + 0.3 * (f64::from(i) / 6.0).sin())
            .collect();
        let (read, _, few) = read_under(name, &chart, top(3, heights.clone()), 4);
        let finer = (0..120).fold((even_knots(3, 43), heights), |held, i| {
            with_knot(3, held, (f64::from(i) + 0.5) / 120.0)
        });
        let (.., many) = read_under(name, &chart, top_on(3, finer), 4);
        assert!(
            many <= few + few / 20,
            "{name}: 40 spans spend {few}, and 160 {many}"
        );
        let widths: Vec<f64> = read.iter().map(|x| x.width()).collect();
        assert_eq!(widths.len(), 4, "{name}: {widths:?}");
        for w in widths.windows(2) {
            assert!(w[1] <= w[0] / 9.0, "{name}: {widths:?}");
        }
    }
}

/// **A cut along a knot line is read as any other**: level tops on the knot
/// `v = 0.5`, and ones that weave a millionth to either side, each read once
/// for no more than twice what a level top off the knot costs. Red where a
/// panel that meets the line by a hair is halved.
#[test]
fn a_cut_along_a_knot_line_is_read_once() {
    let (name, chart) = charts().into_iter().next().unwrap();
    let read = |heights: Vec<f64>| read_under(name, &chart, top(3, heights), 4);
    let (.., off) = read(vec![0.52; 4]);
    let (up, down) = (0.5 + 1e-6, 0.5 - 1e-6);
    for heights in [
        vec![0.5; 4],
        vec![0.5f64.next_up(); 4],
        vec![up, down, up, down],
    ] {
        let what = format!("{heights:?}");
        let (read, end, spent) = read(heights);
        assert_eq!((read.len(), end), (1, LaneEnd::Floor), "{what}: {read:?}");
        assert!(read[0].width() <= 1e-11, "{what}: {read:?}");
        assert!(spent <= 2 * off, "{what}: {spent} against {off}");
    }
}

/// How the arcs beside `top`'s `m` pieces were read on `chart`, with a chord
/// said to weigh `chord`; and an arc's weight there.
fn arcs_beside(chart: &reference::Chart, top: TrimChord, m: usize, chord: usize) -> (Arcs, usize) {
    let (ku, kv, control) = net_of(chart);
    let net = patch(&ku, &kv, &control, &chart.weights);
    let columns = Columns::of(&net).unwrap();
    let chords = [top];
    let chart = Chart::of(&net, trim_box(&chords), AreaReads::Asked).unwrap();
    let cells = trim_cells(&chords, m).unwrap();
    let by = ByArcs::of(&chords, Some(&columns));
    let arc = columns.w_arc();
    let read = Arcs::of(&columns, &chart, &cells, &by, PieceWeights { arc, chord });
    (read, arc)
}

/// **An arc starts and ends where the walk does**, and what it moved for that
/// is charged: a top whose walk starts a thousandth over its image, which is
/// one polynomial, so that nothing else lies beside its arcs. Red where the
/// arc is read between its image's own ends.
#[test]
fn an_arc_is_read_between_the_walks_ends() {
    let chart = curved_rational((2, 1), (&[], &[]), &|i, _| [1.0, 1.2, 1.1][i % 3]);
    let beside = |up: f64| {
        let mut top = top(3, vec![0.4, 0.9, 0.3, 0.6]).0;
        top.a.1 = top.a.1 + pt(up);
        arcs_beside(&chart, top, 1, 0).0.beside
    };
    let (own, moved) = (beside(0.0), beside(1e-3));
    assert!(own < 1e-12 && moved > 1e-5, "{own:e} and {moved:e}");
}

/// **What lies beside an arc is paid for where the arc runs**, and not only
/// where its piece does: a top that steps from `v = 0.35` to 0.59,
/// whose arc goes over `v = 0.6`, past which the wall leaves a thousand times
/// as steeply. Red where the arc is left out of the box that `sup|f|` is read
/// over, and where the bound on `|G_f|` is a thousandth of itself.
#[test]
fn an_arc_past_its_pieces_box_pays_for_where_it_runs() {
    let mut wall = curved_rational((2, 1), (&[], &[0.6]), &|i, _| [1.0, 1.2, 1.1][i % 3]);
    for far in wall.control.iter_mut().skip(2).step_by(3) {
        far[1] *= 1e3;
    }
    let (ku, kv, control) = net_of(&wall);
    let net = patch(&ku, &kv, &control, &wall.weights);
    let columns = Columns::of(&net).unwrap();
    let step = [[0.35; 6], [0.59; 6]].concat();
    let chords = [top(3, step).0];
    let chart = Chart::of(&net, trim_box(&chords), AreaReads::Asked).unwrap();
    let cells = trim_cells(&chords, 1).unwrap();
    let by = ByArcs::of(&chords, Some(&columns));
    let placed = Arcs::placed(&cells, &by);
    let sups = Arcs::sups(&chart, &placed).unwrap();
    let (arc, over) = placed[0].as_ref().unwrap();

    let f = |u: f64, v: f64| {
        let at = certified_box(pt(u), pt(v)).unwrap();
        chart.flux(at.0, at.1).mag()
    };
    let at = |row: &[f64], s: f64| {
        let mut c = row.to_vec();
        while c.len() > 1 {
            c = c.windows(2).map(|w| w[0] + (w[1] - w[0]) * s).collect();
        }
        c[0]
    };
    let (u, v) = (0..=64)
        .map(|k| f64::from(k) / 64.0)
        .map(|s| (at(&arc.u, s), at(&arc.v, s)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    let under = (0..1024).map(|k| f(u, v * (f64::from(k) + 0.5) / 1024.0));
    let swept = under.sum::<f64>() * v / 1024.0;
    let (piece_u, piece_v) = block_box(cells[0].piece.as_ref().unwrap());
    let own = certified_box(piece_u, piece_v).unwrap();
    let own = chart.flux(own.0, own.1).mag();
    assert!(v > 0.62 && f(u, v) > 10.0 * own, "FIXTURE: {v}, {own}");

    assert!(over.1.lo() <= v && v <= over.1.hi(), "{v} outside {over:?}");
    assert!(sups.f >= f(u, v), "{sups:?} under {}", f(u, v));
    assert!(sups.reach >= swept, "{sups:?} under {swept}");
    let weights = PieceWeights { arc: 0, chord: 0 };
    let read = Arcs::of(&columns, &chart, &cells, &by, weights);
    assert!(read.read[0].is_some(), "FIXTURE: the arc is read");
    assert!(read.beside >= arc.beside * f(u, v), "{}", read.beside);
}

/// **A trim with no arc at all is charged for its chords**, as one with some
/// is. Red where the work is left out because no arc was read.
#[test]
fn a_trim_with_no_arc_is_charged_for_its_chords() {
    let (_, chart) = charts().into_iter().next().unwrap();
    let (ku, kv, control) = net_of(&chart);
    let net = patch(&ku, &kv, &control, &chart.weights);
    let columns = Columns::of(&net).unwrap();
    let chords = [top(3, vec![0.4, 0.9, 0.3, 0.6]).0];
    let mut cells = trim_cells(&chords, IMAGE_INIT_PIECES).unwrap();
    for piece in cells.iter_mut().filter_map(|c| c.piece.as_mut()) {
        piece.arc = None;
    }
    let chart = Chart::of(&net, trim_box(&chords), AreaReads::Asked).unwrap();
    let by = ByArcs::of(&chords, Some(&columns));
    let weights = PieceWeights { arc: 3, chord: 10 };
    let read = Arcs::of(&columns, &chart, &cells, &by, weights);
    assert!((0..cells.len()).all(|k| read.of_cell(k).is_none()));
    assert_eq!(read.past, IMAGE_INIT_PIECES * (10 - 3));
}

/// **A piece is charged for what reads it**: along an arc the arc's weight and
/// what its panels take past it, along a chord the chord's where its degree has no arc, and both the try and
/// the chord where its arc has no answer. Such an image's shorter pieces settle
/// in a later round. An arc's weight grows with the wall's degrees. Red where
/// any of them costs nothing, and where one is priced as another.
#[test]
fn a_piece_is_charged_for_what_reads_it() {
    let still = |i: usize, _: usize| [1.0, 1.2, 1.1, 1.3, 1.2][i % 5];
    let plain = |degrees| curved_rational(degrees, (&[], &[]), &still);
    let chart = plain((3, 2));
    // The third round's own work: the call reads the rest on entering.
    let third = |top: &dyn Fn() -> TrimChord, height: &dyn Fn(f64) -> f64| {
        let spent = |rounds| read_under("plain", &chart, (top(), height), rounds).2;
        spent(3) - spent(2)
    };
    let pieces = IMAGE_INIT_PIECES << 2;
    let many: Vec<f64> = (0..43)
        .map(|i| 0.55 + 0.3 * (f64::from(i) / 6.0).sin())
        .collect();
    let height = top(3, many.clone()).1;
    let by_arcs = third(&|| top(3, many.clone()).0, &height);
    let (arcs, w_arc) = arcs_beside(&chart, top(3, many).0, pieces, 0);
    assert!(arcs.read.iter().all(Option::is_some), "FIXTURE");
    assert_eq!(by_arcs, pieces * w_arc + arcs.past, "along arcs");
    let mut high = vec![0.3, 1.1, 0.4];
    while high.len() < 11 {
        high = elevated(&high);
    }
    let height = top(10, high.clone()).1;
    let by_chords = third(&|| top(10, high.clone()).0, &height);
    assert_eq!(by_chords, pieces * w_trimmed_rational(3, 2), "along chords");
    let weight = |degrees| arcs_beside(&plain(degrees), top(1, vec![0.4, 0.6]).0, 1, 0).1;
    assert!(weight((4, 4)) > 4 * weight((2, 1)), "the degrees");

    // Forty lines of the chart: a piece of the first round crosses five, which
    // is more than its panels settle, and a later round's crosses fewer.
    #[allow(clippy::cast_precision_loss)]
    let lines: Vec<f64> = (1..=40).map(|i| i as f64 / 41.0).collect();
    let w = |i: usize, _: usize| [1.0, 2.2, 0.8, 1.5][i % 4];
    let ruled = curved_rational((2, 1), (&lines, &[]), &w);
    let lid = || top(3, vec![0.4, 0.9, 0.3, 0.6]);
    let (read, end, _) = read_under("ruled", &ruled, lid(), 6);
    assert_eq!(end, LaneEnd::Floor, "{read:?}");
    let first = |chord| arcs_beside(&ruled, lid().0, IMAGE_INIT_PIECES, chord);
    let (tried, w_arc) = first(0);
    let unread = tried.read.iter().filter(|r| r.is_none()).count();
    assert!(unread > 0, "FIXTURE: every piece settles");
    assert!(tried.past >= unread * 100 * w_arc, "the try");
    assert_eq!(first(1000).0.past - tried.past, 1000 * unread, "the chord");
}

/// **An image that no arc is put beside takes its chords**, and holds the
/// reference still: a parabola stored at degree 10. Red where such a piece
/// refuses, and where its lune is not charged.
#[test]
fn an_image_of_a_high_degree_takes_its_chords() {
    let (name, chart) = charts().into_iter().next().unwrap();
    let mut heights = vec![0.3, 1.1, 0.4];
    while heights.len() < 11 {
        heights = elevated(&heights);
    }
    let (read, ..) = read_under(name, &chart, top(10, heights), 3);
    assert_eq!(read.len(), 3, "{read:?}");
    assert!(read[2].width() < 0.5 * read[0].width(), "{read:?}");
    assert!(read[0].width() > 1e-6, "FIXTURE: {read:?}");
}
