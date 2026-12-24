//! **Loops stated on a chart, and whether they bound one region of it**
//! ([`super::chains_bound_a_region`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol};

use super::super::{Chain, Patch, Piece, Rect, Trim, TrimChart, bezier_cells};
use super::{LoopsApart, LoopsUnread, Meter, PIECE_VISITS, chains_bound_a_region, tree};

use geom_brep::curve_pair::apart::nets::{Net, Run};

type P = [f64; 2];

/// The quadratic chart `(x(u), v, 0)` on the unit square, `x`'s Bézier
/// heights stated.
fn chart(x: [f64; 3]) -> NurbsSurface<f64> {
    let control = x
        .iter()
        .flat_map(|&x| [Point3::new(x, 0.0, 0.0), Point3::new(x, 1.0, 0.0)])
        .collect();
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 6],
    )
    .unwrap()
}

/// The unit square, a metre a side.
const METRE: [f64; 3] = [0.0, 0.5, 1.0];

fn eps() -> f64 {
    Tol::witness().get().eps
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn read(x: [f64; 3], loops: &[Vec<Piece<f64>>]) -> Result<(), LoopsUnread> {
    let band = band();
    let chart = chart(x);
    let cells = bezier_cells(&chart).unwrap();
    let surface = Surface::Nurbs(Arc::new(chart.clone()));
    let sheet = TrimChart::of(&surface, &chart, band).unwrap();
    let chains: Vec<_> = loops.iter().cloned().map(Chain::stated).collect();
    chains_bound_a_region(&sheet, &cells, &chains, band)
}

/// The curve through `net`, unweighted.
fn curve(net: &[P]) -> Piece<f64> {
    Piece {
        net: net.iter().map(|&p| Piece::vertex(p)).collect(),
    }
}

fn polygon(points: &[P]) -> Vec<Piece<f64>> {
    (0..points.len())
        .map(|i| curve(&[points[i], points[(i + 1) % points.len()]]))
        .collect()
}

/// The square of half-side `r` about `c`, counterclockwise.
fn square([u, v]: P, r: f64) -> Vec<P> {
    vec![
        [u - r, v - r],
        [u + r, v - r],
        [u + r, v + r],
        [u - r, v + r],
    ]
}

/// A ring: the points the other way round.
fn hole(mut points: Vec<P>) -> Vec<Piece<f64>> {
    points.reverse();
    polygon(&points)
}

fn outline() -> Vec<Piece<f64>> {
    polygon(&square([0.5, 0.5], 0.4))
}

/// Honest holes, in either sense of the whole face.
#[test]
fn a_face_with_holes_bounds_one_region() {
    let two = [
        outline(),
        hole(square([0.3, 0.3], 0.1)),
        hole(square([0.6, 0.6], 0.15)),
    ];
    assert_eq!(read(METRE, &two[..2]), Ok(()));
    assert_eq!(read(METRE, &two), Ok(()));
    let turned = [
        hole(square([0.5, 0.5], 0.4)),
        polygon(&square([0.3, 0.3], 0.1)),
    ];
    assert_eq!(read(METRE, &turned), Ok(()));
}

/// An outline whose sides stand where the cut that reaches them from the
/// chart's own side rounds short of them, round a hole.
#[test]
fn an_outline_whose_cuts_round_short_of_it_is_read() {
    let ([l, r], [b, t]) = (
        [0.083_333_333_333_333_31, 0.916_666_666_666_666_6],
        [0.083_333_333_333_333_33, 0.549_999_999_999_999_9],
    );
    let outline = polygon(&[[l, b], [r, b], [r, t], [l, t]]);
    let ring = hole(square([0.5, 0.3], 0.1));
    assert_eq!(read(METRE, &[outline, ring]), Ok(()));
}

/// **A cell cut to a rectangle holds all of it**, whatever the cuts round
/// to, and reaches no further past it than they do.
#[test]
fn a_cell_cut_to_a_rectangle_holds_it() {
    let cell = &bezier_cells(&chart(METRE)).unwrap()[0];
    let at = |k: u32| f64::from(k + 1).sin().abs();
    for k in 0..2000 {
        let side = |k| {
            let (a, b) = (at(k), at(k + 7));
            (a.min(b), a.max(b))
        };
        let want = Rect {
            u: side(k),
            v: side(k + 3),
        };
        let got = cell.restricted(want).rect;
        for ((w0, w1), (g0, g1)) in [(want.u, got.u), (want.v, got.v)] {
            assert!(g0 <= w0 && w1 <= g1, "{want:?} is cut to {got:?}");
            assert!(w0 - g0 < 1e-15 && g1 - w1 < 1e-15, "{want:?}, {got:?}");
        }
    }
}

#[test]
fn a_ring_wound_as_its_outer_loop_refuses() {
    let ring = polygon(&square([0.3, 0.3], 0.1));
    assert_eq!(
        read(METRE, &[outline(), ring.clone()]),
        Err(LoopsUnread::WoundAlike(1))
    );
    let two = [outline(), hole(square([0.6, 0.6], 0.1)), ring];
    assert_eq!(read(METRE, &two), Err(LoopsUnread::WoundAlike(2)));
}

/// One ring round the other, whichever is listed first: their boxes meet
/// and no edge of theirs does.
#[test]
fn a_ring_inside_a_ring_refuses() {
    let (big, small) = (square([0.5, 0.5], 0.2), square([0.52, 0.5], 0.05));
    let (big, small) = (hole(big), hole(small));
    assert_eq!(
        read(METRE, &[outline(), big.clone(), small.clone()]),
        Err(LoopsUnread::Nested(2, 1))
    );
    assert_eq!(
        read(METRE, &[outline(), small, big]),
        Err(LoopsUnread::Nested(1, 2))
    );
    // Beside it, in the corner its box holds and it does not.
    let corner = hole(vec![[0.2, 0.2], [0.8, 0.2], [0.2, 0.8]]);
    let beside = hole(square([0.7, 0.7], 0.05));
    assert_eq!(read(METRE, &[outline(), corner, beside]), Ok(()));
}

/// A ring out through its outer loop by a corner, and by the bow of an arc
/// whose ends are inside; a ring across another ring; and one that runs
/// along a stretch of its outer loop.
#[test]
fn loops_that_meet_refuse() {
    let near = |loops: &[Vec<Piece<f64>>], pair, what: &str| {
        assert_eq!(read(METRE, loops), Err(LoopsUnread::Near(pair)), "{what}");
    };
    near(
        &[outline(), hole(square([0.8, 0.5], 0.15))],
        [0, 1],
        "a corner out",
    );
    let bow = vec![
        curve(&[[0.7, 0.6], [1.12, 0.5], [0.7, 0.4]]),
        curve(&[[0.7, 0.4], [0.7, 0.6]]),
    ];
    near(&[outline(), bow], [0, 1], "a bow out");
    near(
        &[
            outline(),
            hole(square([0.4, 0.4], 0.12)),
            hole(square([0.6, 0.6], 0.12)),
        ],
        [1, 2],
        "a ring across a ring",
    );
    near(
        &[outline(), hole(square([0.7, 0.5], 0.2))],
        [0, 1],
        "along the outer loop",
    );
    let far = [[0.6, 0.4], [0.95, 0.4], [0.95, 0.6], [0.6, 0.6]];
    near(
        &[polygon(&square([0.5, 0.5], 0.3)), hole(far.to_vec())],
        [0, 1],
        "a side out, two corners in",
    );
}

/// **The gap is read in metres.** A slanted side runs beside a slanted
/// side, `gap` ε apart: past the band it clears, whatever the pieces'
/// length, inside it refuses. Then the same on a chart that crosses a
/// hundredth of a metre, whose chart gap is a hundred times the way on the
/// wall.
#[test]
fn a_side_by_side_gap_is_read_in_metres() {
    let slant = |gap: f64, width: f64| {
        // The two slants are `(0.2, 0.2)–(0.8, 0.8)` and that line moved
        // off it, in metres across.
        let off = gap * eps() * core::f64::consts::SQRT_2 / width;
        let outer = polygon(&[[0.2, 0.2], [0.8, 0.8], [0.1, 0.8]]);
        let ring = hole(vec![[0.4 - off, 0.4], [0.6 - off, 0.6], [0.35 - off, 0.55]]);
        read([0.0, 0.5 * width, width], &[outer, ring])
    };
    assert_eq!(slant(30.0, 1.0), Ok(()), "clear by 30 ε");
    let near = Err(LoopsUnread::Near([0, 1]));
    let in_band = |read| matches!(read, Err(LoopsUnread::InBand(..)));
    assert!(in_band(slant(5.0, 1.0)), "5 ε: {:?}", slant(5.0, 1.0));
    for gap in [0.5, 0.0, -5.0] {
        assert_eq!(slant(gap, 1.0), near, "{gap} ε");
    }
    // Across a narrow chart the way is the short leg's: `off` metres over
    // `√2`, by a side a hundred times as steep.
    assert_eq!(slant(30.0, 0.01), Ok(()), "narrow, clear by 30 ε");
    assert!(in_band(slant(5.0, 0.01)), "narrow, 5 ε");
    assert_eq!(slant(0.5, 0.01), near, "narrow, half an ε");
}

/// Two arcs a hundred-thousandth apart, or 30 ε, over their whole length: bowed the
/// same way, so no straight strip holds them apart until they are cut.
#[test]
fn arcs_that_run_side_by_side_clear() {
    let gap = 1e-5_f64.max(30.0 * eps());
    let arc = |d: f64| curve(&[[0.2, 0.3 + d], [0.5, 0.7 + d], [0.8, 0.3 + d]]);
    let outer = vec![
        arc(0.0),
        curve(&[[0.8, 0.3], [0.8, 0.9]]),
        curve(&[[0.8, 0.9], [0.2, 0.9]]),
        curve(&[[0.2, 0.9], [0.2, 0.3]]),
    ];
    let inner = |d: f64| {
        // A narrower piece of the same bow.
        let (left, right) = arc(d).halves();
        let (_, a) = left.halves();
        let (b, _) = right.halves();
        let (from, to) = (a.first(), b.last());
        let ring = vec![
            a,
            b,
            Piece::segment(to, Piece::vertex([0.5, 0.8])),
            Piece::segment(Piece::vertex([0.5, 0.8]), from),
        ];
        ring.into_iter().rev().map(Piece::reversed).collect()
    };
    assert_eq!(read(METRE, &[outer.clone(), inner(gap)]), Ok(()));
    assert_eq!(
        read(METRE, &[outer, inner(0.0)]),
        Err(LoopsUnread::Near([0, 1]))
    );
}

/// **A chart that stands still along one side** has no arms over its
/// whole; the loops are read on windows of their own.
#[test]
fn a_chart_with_a_stalled_side_is_read_on_windows() {
    let x = [0.0, 0.0, 1.0];
    let loops = |ring| [outline(), hole(square([0.6, 0.5], ring))];
    assert_eq!(read(x, &loops(0.2)), Ok(()));
    assert_eq!(read(x, &loops(0.31)), Err(LoopsUnread::Near([0, 1])));
}

/// **A pair of loops that touch at a corner is halved to the end of its
/// coordinates**, a thousand deep at the chart's origin, on any stack.
///
/// Red against: a walk that takes a frame for each halving, and one that
/// calls a pair it can halve no more clear.
#[test]
fn loops_touching_at_a_corner_refuse_on_a_small_stack() {
    let run = || {
        let square = polygon(&[[0.0, 0.0], [0.8, 0.0], [0.8, 0.8], [0.0, 0.8]]);
        let near = |rings: &[[P; 3]], pair| {
            let mut loops = vec![square.clone()];
            loops.extend(rings.iter().map(|r| hole(r.to_vec())));
            assert_eq!(
                read(METRE, &loops),
                Err(LoopsUnread::Near(pair)),
                "{rings:?}"
            );
        };
        near(&[[[0.3, 0.2], [0.2, 0.3], [0.0, 0.0]]], [0, 1]);
        near(
            &[
                [[0.25, 0.4], [0.1, 0.5], [0.1, 0.3]],
                [[0.25, 0.4], [0.4, 0.3], [0.4, 0.5]],
            ],
            [1, 2],
        );
    };
    std::thread::Builder::new()
        .stack_size(1 << 19)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}

/// A ring's corner diagonally off a corner that turns into the face: the
/// way between is the root of the squares, 9 ε, and not the 12.7 ε of its
/// two legs; at 11 ε it clears.
#[test]
fn a_diagonal_gap_is_read_as_the_crow_flies() {
    let read = |gap: f64| {
        let c = 0.4 + gap * eps() * core::f64::consts::FRAC_1_SQRT_2;
        let outer = polygon(&[
            [0.4, 0.1],
            [0.9, 0.1],
            [0.9, 0.9],
            [0.1, 0.9],
            [0.1, 0.4],
            [0.4, 0.4],
        ]);
        read(
            METRE,
            &[outer, hole(vec![[c, c], [0.7, c], [0.7, 0.7], [c, 0.7]])],
        )
    };
    assert!(matches!(read(9.0), Err(LoopsUnread::InBand(..))), "9 ε");
    assert_eq!(read(11.0), Ok(()), "11 ε");
    let box_at = |u: f64, v: f64| Rect {
        u: (u, u + 1.0),
        v: (v, v + 1.0),
    };
    let metre = Meter {
        arms: [1.0; 2],
        exit: f64::INFINITY,
    };
    let way = metre.between(box_at(0.0, 0.0), box_at(4.0, 5.0));
    assert!((4.999..=5.0).contains(&way), "3 by 4: {way}");
}

/// The chart's trim of `loops`' first, its cells and each loop's tree.
fn trimmed(x: [f64; 3], loops: &[Vec<Piece<f64>>]) -> (Trim<f64>, Vec<Patch<f64>>, Vec<Run<2>>) {
    let chart = chart(x);
    let cells = bezier_cells(&chart).unwrap();
    let surface = Surface::Nurbs(Arc::new(chart.clone()));
    let sheet = TrimChart::of(&surface, &chart, band()).unwrap();
    let trees = loops.iter().map(|l| tree(l).unwrap()).collect();
    let trim = sheet
        .trim(Chain::stated(loops[0].clone()), PIECE_VISITS)
        .unwrap();
    (trim, cells, trees)
}

/// **A window's meter reads no way longer than the one out of it**, past
/// which its arms say nothing.
#[test]
fn a_windows_meter_stops_at_its_edge() {
    let (trim, cells, _) = trimmed(METRE, &[outline()]);
    let at = Rect {
        u: (0.5, 0.5),
        v: (0.5, 0.5),
    };
    let meter = trim.meter_about(&cells, at, band()).unwrap();
    assert!(
        meter.exit > 0.0 && meter.exit < 0.5,
        "the window is inside the chart: {}",
        meter.exit
    );
    let far = Rect {
        u: (0.0, 0.0),
        v: (0.0, 0.0),
    };
    assert!(meter.between(at, far) <= meter.exit);
    let (at, far) = (segment([0.5, 0.5], 1e-3), segment([0.0, 0.0], 1e-3));
    assert!(meter.strip(&at, &far) <= meter.exit);
}

/// A segment `len` long from `[u, v]`, as a tree holds it.
fn segment([u, v]: P, len: f64) -> Net<2> {
    let run = tree(&[curve(&[[u, v], [u + len, v]])]).unwrap();
    run.piece().unwrap().clone()
}

/// **Loops not read to the end are not clear**: the visits run out, or a
/// pair is at its coordinates' resolution.
///
/// Red against: a walk that takes its least way so far when it runs out, and
/// one that skips a pair it can halve no more.
#[test]
fn a_walk_that_runs_out_answers_nothing() {
    let loops = [outline(), hole(square([0.5, 0.5], 0.39))];
    let (trim, cells, trees) = trimmed(METRE, &loops);
    let apart = LoopsApart {
        trim: &trim,
        cells: &cells,
        band: band(),
        whole: trim.domain_arms(&cells, band()),
    };
    let clear = |visits| apart.clear(band().escalate(), &trees[1], &trees[0], visits);
    assert!(clear(1 << 12).is_some_and(|way| way > 0.009));
    for visits in [0, 1, 2, 5] {
        assert_eq!(clear(visits), None, "{visits}");
    }
    // Two pieces at one place, at the resolution of their coordinates.
    let least = Run::over(&[segment([0.5, 0.5], 0.0)]).unwrap();
    assert_eq!(
        apart.clear(band().escalate(), &least, &least, 1 << 12),
        None
    );
}

/// **A weighted piece is read where its weights put it**: the arc with a
/// middle weight of nine rises to `v = 0.66`, and without its weights to
/// `0.5`. A line at `0.64` crosses it, and one at `0.68` is `0.02` clear.
///
/// Red against: the weights dropped as the pieces become nets.
#[test]
fn a_weighted_piece_is_read_where_its_weights_put_it() {
    let (trim, cells, _) = trimmed(METRE, &[outline()]);
    let apart = LoopsApart {
        trim: &trim,
        cells: &cells,
        band: band(),
        whole: trim.domain_arms(&cells, band()),
    };
    let node = |[u, v]: P, w: f64| [w * u, w * v, w];
    let arc = Piece {
        net: vec![
            node([0.3, 0.3], 1.0),
            node([0.5, 0.7], 9.0),
            node([0.7, 0.3], 1.0),
        ],
    };
    let arc = tree(&[arc]).unwrap();
    let clear = |v: f64| {
        let line = tree(&[curve(&[[0.4, v], [0.6, v]])]).unwrap();
        apart.clear(band().escalate(), &arc, &line, 1 << 12)
    };
    assert_eq!(clear(0.64), None);
    let way = clear(0.68).unwrap();
    assert!(way > 0.0 && way <= 0.02 + 1e-12, "{way}");
}
