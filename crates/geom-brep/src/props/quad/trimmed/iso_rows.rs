//! **What a chord along a rim of the chart costs and holds**: a chord on
//! which `v` stands still, as the trimmed lane's flux reads it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(clippy::cast_precision_loss, clippy::float_cmp)]

use geom_core::interval::Interval;
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Tol};

use super::super::net::{RVec3, lines_collapsed_by};
use super::super::run::LaneEnd;
use super::tests::clamped;
use super::{
    Along, AreaReads, Chart, Chord, HeldFace, InnerRule, LaneRun, OuterRule, RoundWindow,
    TrimChord, chord_polygon_flux, exact_inner, trim_cells, trimmed_patch_face_rounds,
};
use crate::props::bracket::pt;
use crate::props::quad::test_target::patch;
use geom_core::interval::certification::Certification as _;

/// A curved chart over `[0, 1]²` with interior knots `inner`, its weights
/// `weight(i)` along `u` and constant along `v`.
struct Wall {
    degrees: (usize, usize),
    inner: [Vec<f64>; 2],
    /// The control points in rows along `v`, each with its weight.
    points: Vec<(RVec3, f64)>,
}

impl Wall {
    fn of((p, q): (usize, usize), inner: [&[f64]; 2], weight: impl Fn(usize) -> f64) -> Self {
        let (ku, kv) = (clamped(p, inner[0]), clamped(q, inner[1]));
        let (nu, nv) = (ku.len() - p - 1, kv.len() - q - 1);
        let at = |k: usize| {
            let (i, j) = (k / nv, k % nv);
            let (x, y) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
            let z = 0.4 + 0.3 * (4.0 * x + 2.0 * y).sin() * (3.0 * y).cos();
            [
                x + 0.07 * (3.0 * x + y).sin(),
                y + 0.05 * (2.0 * x - 5.0 * y).cos(),
                z,
            ]
            .map(pt)
        };
        Self {
            degrees: (p, q),
            inner: inner.map(<[f64]>::to_vec),
            points: (0..nu * nv).map(|k| (at(k), weight(k / nv))).collect(),
        }
    }

    fn knots(&self) -> [KnotVector; 2] {
        [
            (self.degrees.0, &self.inner[0]),
            (self.degrees.1, &self.inner[1]),
        ]
        .map(|(p, inner)| KnotVector::clamped(clamped(p, inner), p).unwrap())
    }

    /// The flux under the straight `chords`, each of those that the lane
    /// leaves to its rounds in `pieces`; every one of them so where `rounds`.
    fn flux(&self, chords: &[[(f64, f64); 2]], pieces: usize, rounds: bool) -> Read {
        let [ku, kv] = &self.knots();
        let (control, ws): (Vec<RVec3>, Vec<f64>) = self.points.iter().copied().unzip();
        let net = patch(ku, kv, &control, &ws);
        let whole = Interval::from_bounds(0.0, 1.0);
        let chart = Chart::of(&net, (whole, whole), AreaReads::Asked).unwrap();
        let rule = match &chart {
            Chart::Polynomial(c) => OuterRule::Composite(Box::new(c.integrand())),
            Chart::Rational(q) => OuterRule::Rational(Box::new(q.integrand())),
        };
        let nc = exact_inner(kv.degree()).unwrap();
        let inner = InnerRule { nc: &nc, pieces: 1 };
        let trim: Vec<TrimChord> = (chords.iter())
            .map(|[a, b]| TrimChord {
                a: (pt(a.0), pt(a.1)),
                b: (pt(b.0), pt(b.1)),
                piece: None,
                forward: true,
                env: Interval::zero(),
            })
            .collect();
        let cells = trim_cells(&trim, 1).unwrap();
        let mut out = None;
        let lines = lines_collapsed_by(|| {
            let along = if rounds {
                Along::none()
            } else {
                Along::of_trim(&rule, (ku, kv), &trim)
            };
            let read = chord_polygon_flux(
                &rule,
                ku,
                kv,
                &cells,
                &|_| pieces,
                &inner,
                (&along, &super::Arcs::none()),
            );
            out = Some((read, along.left));
        });
        let (read, left) = out.unwrap();
        Read {
            flux: read.flux,
            removable: read.removable,
            lines,
            left,
        }
    }
}

/// What [`Wall::flux`] read.
struct Read {
    flux: Interval,
    /// What of its width a later round removes.
    removable: f64,
    /// The grid lines it collapsed.
    lines: usize,
    /// The chords left to the rounds.
    left: usize,
}

/// **A chord on the chart's lowest `v` bounds nothing and costs nothing**,
/// on a polynomial chart and a rational one: the flux with it is the bits of
/// the flux without it, and it collapses no line. One an ulp above is a
/// chord like any other, read for the strip under it. Red where the chord is
/// integrated, and where one near the line is taken for one on it.
#[test]
fn a_chord_on_the_lowest_v_is_not_integrated() {
    for weights in [[1.0; 4], [1.0, 0.7, 1.3, 0.9]] {
        let wall = Wall::of((2, 2), [&[0.5], &[0.4]], |i| weights[i]);
        let roof = [(1.0, 0.8), (0.0, 0.8)];
        for rounds in [false, true] {
            let read = |chords: &[[(f64, f64); 2]]| wall.flux(chords, 8, rounds);
            let bits = |r: &Read| (r.flux.lo().to_bits(), r.flux.hi().to_bits(), r.lines);
            let alone = read(&[roof]);
            assert!(alone.flux.is_certified() && alone.lines > 0);
            let with = read(&[roof, [(0.0, 0.0), (1.0, 0.0)]]);
            assert_eq!(bits(&with), bits(&alone), "weights {weights:?}, {rounds}");
            let above = f64::MIN_POSITIVE;
            let near = read(&[roof, [(0.0, above), (1.0, above)]]);
            assert!(near.lines > alone.lines, "a chord off the line is read");
        }
    }
}

/// **A chord on which `v` stands still is read once, to its rounding**
/// (counterexample search): on drawn walls of degrees 1 to 9 over one to
/// three spans, polynomial and with weights up to twenty to one apart, at
/// control points held exactly and to a width, the chord's reading and the
/// round's own rule at 48 pieces meet, and at exact points it is the
/// narrower by a thousand times wherever the round's is wider than rounding.
/// Every one of them is read. Red where a product of the wall's rows drops
/// one, where a knot in the chord is not cut at, and where a span is read
/// past the chord's end.
#[test]
fn a_chord_with_v_still_reads_as_the_rounds_do_and_narrower() {
    let mut rng = test_utils::fuzz::start("iso-chord-along");
    for round in 0..test_utils::fuzz::scaled(18) {
        let (p, q) = (1 + round % 9, 1 + rng.below(3));
        let inner: [&[f64]; 2] = [
            [&[][..], &[0.5], &[0.3, 0.8]][rng.below(3)],
            [&[][..], &[0.45]][rng.below(2)],
        ];
        let spread = [1.0, 1.5, 20.0][round % 3];
        let drawn: Vec<f64> = (0..30)
            .map(|_| rng.log_uniform(1.0, spread * 1.001))
            .collect();
        let mut wall = Wall::of((p, q), inner, |i| if spread > 1.0 { drawn[i] } else { 1.0 });
        let wide = round % 4 == 3;
        if wide {
            for (point, _) in &mut wall.points {
                *point = point.map(|x| Interval::from_bounds(x.lo() - 1e-7, x.hi() + 1e-7));
            }
        }
        let (a, b, v) = (
            rng.range(0.0, 0.4),
            rng.range(0.6, 1.0),
            rng.range(0.1, 1.0),
        );
        let (a, b) = if rng.below(2) == 0 { (a, b) } else { (b, a) };
        let chord = [[(a, v), (b, v)]];
        let (along, rounds) = (wall.flux(&chord, 1, false), wall.flux(&chord, 48, true));
        let at = format!(
            "({p}, {q}) on {inner:?}, weights {drawn:?}, {a}..{b} at {v}: {:?} and {:?}\n{}",
            along.flux,
            rounds.flux,
            test_utils::fuzz::replay()
        );
        assert!(
            along.flux.is_certified() && rounds.flux.is_certified(),
            "{at}"
        );
        assert!(
            along.flux.lo() <= rounds.flux.hi() && rounds.flux.lo() <= along.flux.hi(),
            "two enclosures of one integral meet: {at}"
        );
        assert_eq!((along.left, along.removable), (0, 0.0), "{at}");
        assert!(
            wide || along.flux.width() <= (1e-3 * rounds.flux.width()).max(1e-13),
            "{at}"
        );
    }
}

/// **A chord that rises by a rounding is read along itself and charged for
/// it; one that rises by more is left to the rounds**, as is every chord
/// where the weights move along `v`. On a chart whose chord lies on a `v`
/// knot and rises by an ulp either way, and on the rim, the reading meets
/// the level chord's, is wider than it, and by no more than rounding. Red
/// where the sliver is not charged.
#[test]
fn a_chord_that_rises_by_an_ulp_is_charged_for_its_sliver() {
    let weights = |i: usize| [1.0, 0.7, 1.3][i];
    let wall = Wall::of((2, 2), [&[], &[0.5]], weights);
    let read = |a: f64, b: f64| wall.flux(&[[(0.1, a), (0.9, b)]], 8, false);
    for v in [0.5f64, 1.0, 0.31] {
        let level = read(v, v);
        for (a, b) in [
            (v, v.next_down()),
            (v.next_down(), v),
            (v.next_down(), v.next_down().next_down()),
        ] {
            let tilted = read(a, b);
            assert_eq!((level.left, tilted.left), (0, 0), "{a} to {b}");
            assert!(
                tilted.flux.width() > level.flux.width(),
                "{a} to {b} is charged"
            );
            assert!(
                tilted.flux.width() <= level.flux.width() + 1e-14,
                "{a} to {b}"
            );
            assert!(
                tilted.flux.lo() <= level.flux.hi() && level.flux.lo() <= tilted.flux.hi(),
                "{a} to {b}: {:?} and {:?}",
                tilted.flux,
                level.flux
            );
        }
        assert_eq!(
            read(v, v - 1e-12).left,
            1,
            "a rise past rounding is the rounds'"
        );
    }
    // Every span of the chord is charged: the whole chord by what its spans
    // are, one by one.
    let many = Wall::of((2, 2), [&[0.3, 0.5, 0.8], &[]], |i| [1.0, 0.7, 1.3][i % 3]);
    let (v, rise) = (0.75f64, 1.0 / (1u64 << 49) as f64);
    let charged = |(a, b): (f64, f64)| {
        let read = |end: f64| many.flux(&[[(a, v), (b, end)]], 8, false).flux.width();
        read(v + rise) - read(v)
    };
    let ends = [0.1, 0.3, 0.5, 0.8, 0.9];
    let apart: Vec<f64> = ends.windows(2).map(|w| charged((w[0], w[1]))).collect();
    let whole = charged((0.1, 0.9));
    assert!(apart.iter().all(|&x| x > 0.0), "{apart:?}");
    assert!(
        (whole - apart.iter().sum::<f64>()).abs() < 0.2 * apart.iter().copied().fold(1.0, f64::min),
        "{whole:e} against {apart:?}"
    );
    // A rim with a corner a rounding off the chart is read between the corners
    // that the polygon holds to it.
    for (v, off) in [(1.0f64, 1.0f64.next_up()), (0.0, -1e-17)] {
        assert_eq!(read(v, off).left, 0, "{off}");
    }
    // A side on which `u` stands still, tilted by an ulp: nothing, to within
    // its `du` times the column's integral, on weights of any kind.
    for (u, w) in [(0.4f64, 0.7), (1.0, 0.8)] {
        let mut wall = Wall::of((2, 2), [&[], &[0.5]], weights);
        wall.points[4].1 = w;
        let side = wall.flux(&[[(u, 0.9), (u.next_down(), 0.0)]], 8, false);
        let rounds = wall.flux(&[[(u, 0.9), (u.next_down(), 0.0)]], 8, true);
        assert_eq!(side.left, 0, "{u}");
        // The column's integral there, by the chord a little beside it.
        let beside = wall.flux(&[[(u - 1e-4, 0.9), (u, 0.9)]], 64, true).flux;
        let column = beside.mag() * 1e4;
        let du = u - u.next_down();
        assert!(side.flux.width() >= 1.99 * du * column, "{u}: {column}");
        assert!(side.flux.lo() < 0.0 && side.flux.hi() > 0.0 && side.flux.width() < 1e-14);
        assert!(
            side.flux.lo() <= rounds.flux.hi() && rounds.flux.lo() <= side.flux.hi(),
            "{u}: {:?} and {:?}",
            side.flux,
            rounds.flux
        );
    }
    let mut both = Wall::of((2, 2), [&[], &[]], weights);
    both.points[1].1 = 0.8;
    let [ku, kv] = &both.knots();
    let (control, ws): (Vec<RVec3>, Vec<f64>) = both.points.iter().copied().unzip();
    let net = patch(ku, kv, &control, &ws);
    let whole = Interval::from_bounds(0.0, 1.0);
    let Chart::Rational(q) = Chart::of(&net, (whole, whole), AreaReads::Asked).unwrap() else {
        panic!("weights that move are a rational chart");
    };
    let rule = OuterRule::Rational(Box::new(q.integrand()));
    let chord = Chord::between((0.1, 0.6), (0.9, 0.6)).unwrap();
    assert!(rule.along((ku, kv), &chord).0.is_none());
}

/// The wall's face over the rectangle `u × v`, `top` its upper right corner's
/// `v`, read in `window` with what an earlier call held.
fn face(
    wall: &Wall,
    [(u0, u1), (v0, v1)]: [(f64, f64); 2],
    top: f64,
    (window, held): (RoundWindow, Option<HeldFace>),
    asked: f64,
) -> LaneRun {
    let [ku, kv] = &wall.knots();
    let (control, ws): (Vec<RVec3>, Vec<f64>) = wall.points.iter().copied().unzip();
    let corners = [(u0, v0), (u1, v0), (u1, top), (u0, v1)];
    let chords: Vec<TrimChord> = (0..4)
        .map(|i| TrimChord {
            a: (pt(corners[i].0), pt(corners[i].1)),
            b: (pt(corners[(i + 1) % 4].0), pt(corners[(i + 1) % 4].1)),
            piece: None,
            forward: true,
            env: Interval::zero(),
        })
        .collect();
    trimmed_patch_face_rounds::<f64>(
        &patch(ku, kv, &control, &ws),
        &[&chords],
        Band::linear(Tol::witness()).unwrap(),
        window,
        held,
        &mut |b, _| Ok(b.flux.width() <= asked),
    )
    .unwrap()
}

/// **A face whose sides are straight is as narrow at its first round as its
/// finest rounds would be**: on a wall of degree 4 in `u` a hundred metres
/// wide, asked to a few parts in 10¹² of the integrand's size, the call is
/// met at round 0. Red where a rim's polynomial is held by its values at
/// equal steps, whose rounding is a hundred times that, and no round removes.
#[test]
fn a_fine_ask_is_met_where_the_sides_are_straight() {
    for degree in [4, 5, 9] {
        let mut wall = Wall::of((degree, 2), [&[], &[]], |_| 1.0);
        for (point, _) in &mut wall.points {
            *point = point.map(|x| x * pt(100.0));
        }
        let run = face(
            &wall,
            [(0.1, 0.9), (0.2, 0.8)],
            0.8,
            (RoundWindow::at(0), None),
            2e-6,
        );
        assert!(matches!(run.end, LaneEnd::Accepted(_)), "{degree}: {run:?}");
    }
}

/// **A call spends what the call before it said**, a window a round at a
/// time, the reading of the rims with it: held with the face's area where
/// every side was read, and charged again where one was left to the rounds.
/// Red where the rims are read again and not said, and where their charge is
/// dropped.
#[test]
fn a_window_spends_what_the_one_before_said() {
    let knots: Vec<f64> = (1..8).map(|k| f64::from(k) / 8.0).collect();
    let wall = Wall::of((2, 2), [&knots, &[]], |i| [1.0, 0.7, 1.3][i % 3]);
    for (top, whole) in [(0.8, true), (0.75, false)] {
        let sides = [(0.1, 0.9), (0.2, 0.8)];
        let call = |k, held| face(&wall, sides, top, (RoundWindow::at(k), held), 0.0);
        let mut last = call(0, None);
        assert_eq!(last.held.unwrap().rims.is_some(), whole, "{top}");
        let first = last.spent;
        for round in 1..4 {
            assert!(last.held.unwrap().settled, "fixture: the area is settled");
            let next = call(round, last.held);
            assert_eq!(next.spent, last.next_cost, "{top}, round {round}");
            if whole {
                assert_eq!(next.bounds.flux.width(), last.bounds.flux.width());
                assert!(next.spent < first, "{top}: nothing is read again");
            }
            last = next;
        }
    }
}

/// **A reading that is tried is charged, answered or not**: weights a
/// million to one within a span take more panels than there are. Red where
/// only an answer is charged.
#[test]
fn a_try_that_fails_is_charged() {
    let [read, tried] = [1.3, 1e6].map(|heavy| {
        let wall = Wall::of((6, 1), [&[], &[]], |i| if i % 2 == 0 { 1.0 } else { heavy });
        let [ku, kv] = &wall.knots();
        let (control, ws): (Vec<RVec3>, Vec<f64>) = wall.points.iter().copied().unzip();
        let net = patch(ku, kv, &control, &ws);
        let whole = Interval::from_bounds(0.0, 1.0);
        let Chart::Rational(q) = Chart::of(&net, (whole, whole), AreaReads::Asked).unwrap() else {
            panic!("weights that move are a rational chart");
        };
        let rule = OuterRule::Rational(Box::new(q.integrand()));
        let chord = TrimChord {
            a: (pt(0.0), pt(0.6)),
            b: (pt(1.0), pt(0.6)),
            piece: None,
            forward: true,
            env: Interval::zero(),
        };
        Along::of_trim(&rule, (ku, kv), &[chord])
    });
    assert_eq!((read.left, tried.left), (0, 1));
    assert!(tried.work >= read.work && read.work > 0);
}

/// **A short chord's reading is no wider than round 0 of the rule that it
/// replaces**, times ten: its rounding is as small as it is short. Red where
/// the wall's rows are cut to the chord and then differenced, whose rounding
/// is a whole span's however short the chord.
#[test]
fn a_short_chords_reading_is_as_narrow_as_the_rounds() {
    for (p, q) in [(2, 3), (4, 2)] {
        let wall = Wall::of((p, q), [&[], &[]], |i| [1.0, 0.7, 1.3][i % 3]);
        let chord = [[(0.4, 0.8), (0.40001, 0.8)]];
        let (along, rounds) = (wall.flux(&chord, 1, false), wall.flux(&chord, 8, true));
        assert!(
            along.flux.width() <= 10.0 * rounds.flux.width(),
            "({p}, {q}): {:e} against {:e}",
            along.flux.width(),
            rounds.flux.width()
        );
    }
}

/// **A chord that starts or ends one float from a knot is read**, each part
/// on the span it lies in. Red where a part is given its span by its middle:
/// that of the last float below a knot is the knot.
#[test]
fn a_chord_that_ends_a_float_from_a_knot_is_read() {
    let wall = Wall::of((2, 2), [&[0.5], &[]], |i| [1.0, 0.7, 1.3][i % 3]);
    let [ku, kv] = &wall.knots();
    let (control, ws): (Vec<RVec3>, Vec<f64>) = wall.points.iter().copied().unzip();
    let net = patch(ku, kv, &control, &ws);
    let whole = Interval::from_bounds(0.0, 1.0);
    let Chart::Rational(q) = Chart::of(&net, (whole, whole), AreaReads::Asked).unwrap() else {
        panic!("weights that move are a rational chart");
    };
    let rule = OuterRule::Rational(Box::new(q.integrand()));
    let read = |a: f64, b: f64| {
        let chord = TrimChord {
            a: (pt(a), pt(0.6)),
            b: (pt(b), pt(0.6)),
            piece: None,
            forward: true,
            env: Interval::zero(),
        };
        let along = Along::of_trim(&rule, (ku, kv), &[chord]);
        assert_eq!(along.left, 0, "[{a}, {b}]");
        along.whole.unwrap()
    };
    let knot = 0.5_f64;
    let (below, above) = (knot.next_down(), knot.next_up());
    for (on, off) in [
        (read(knot, 0.9), read(below, 0.9)),
        (read(knot, 0.9), read(above, 0.9)),
        (read(0.1, knot), read(0.1, below)),
        (read(0.1, knot), read(0.1, above)),
    ] {
        // One float of the chord is worth less than the reading's rounding.
        assert!((on - off).mag() <= 1e-12, "{on:?} and {off:?}");
    }
}
