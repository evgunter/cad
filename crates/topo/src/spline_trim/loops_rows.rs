//! **Loops stated on a chart, and whether they bound one region of it**
//! ([`super::chains_bound_a_region`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol};

use super::super::{Chain, Patch, Piece, Rect, Trim, TrimChart, bezier_cells};
use super::{
    EARLY_WINDOWS, LoopsApart, LoopsUnread, Meter, PIECE_VISITS, chains_bound_a_region, tree,
};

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
    read_on(chart(x), loops)
}

fn read_on(chart: NurbsSurface<f64>, loops: &[Vec<Piece<f64>>]) -> Result<(), LoopsUnread> {
    let band = band();
    let cells = bezier_cells(&chart).unwrap();
    let surface = Surface::Nurbs(Arc::new(chart.clone()));
    let sheet = TrimChart::of(&surface, &chart, band).unwrap();
    let chains: Vec<_> = loops.iter().cloned().map(Chain::stated).collect();
    chains_bound_a_region(&sheet, (&chart, &cells), &chains, &[], band)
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

/// Two loops whose nearest sides are arcs `gap` apart along `v` over their
/// whole length: bowed the same way, so no straight strip holds them apart
/// until they are cut.
fn bowed(gap: f64) -> [Vec<Piece<f64>>; 2] {
    let arc = |d: f64| curve(&[[0.2, 0.3 + d], [0.5, 0.7 + d], [0.8, 0.3 + d]]);
    let outer = vec![
        arc(0.0),
        curve(&[[0.8, 0.3], [0.8, 0.9]]),
        curve(&[[0.8, 0.9], [0.2, 0.9]]),
        curve(&[[0.2, 0.9], [0.2, 0.3]]),
    ];
    // A narrower piece of the same bow.
    let (left, right) = arc(gap).halves();
    let (_, a) = left.halves();
    let (b, _) = right.halves();
    let (from, to) = (a.first(), b.last());
    let ring = vec![
        a,
        b,
        Piece::segment(to, Piece::vertex([0.5, 0.8])),
        Piece::segment(Piece::vertex([0.5, 0.8]), from),
    ];
    [outer, ring.into_iter().rev().map(Piece::reversed).collect()]
}

#[test]
fn arcs_that_run_side_by_side_clear() {
    let gap = 1e-5_f64.max(30.0 * eps());
    assert_eq!(read(METRE, &bowed(gap)), Ok(()));
    assert_eq!(read(METRE, &bowed(0.0)), Err(LoopsUnread::Near([0, 1])));
}

/// **Arcs side by side a few bands apart clear**, though a window reads no
/// more there than the whole even chart does, and the halvings take most of
/// [`PAIR_VISITS`]; and so on an uneven sheet, where arcs 30 ε apart in the chart
/// stand some 280 ε apart on the wall.
///
/// *Breaks if* early windows are charged to the pair's readings with nothing
/// to cap them.
#[test]
fn arcs_at_gaps_of_a_few_bands_clear() {
    let e = eps().max(1e-9);
    for gap in [25.0, 30.0, 100.0] {
        assert_eq!(read(METRE, &bowed(gap * e)), Ok(()), "{gap}");
    }
    let uneven = grid([-6.0, -4.0, 6.0], [-6.0, 3.0, 6.0]);
    assert_eq!(read_on(uneven, &bowed(30.0 * e)), Ok(()), "uneven");
}

/// **Whatever clears without a window read early clears with them**, in as
/// many readings: arcs side by side and a ring by the outline, over sheets
/// even and uneven, each at the fewest readings that clear it without.
///
/// *Breaks if* an early window is charged to the pair's readings at a
/// window's price.
#[test]
fn windows_read_early_cost_the_walk_nothing() {
    let sheets = [
        grid([-6.0, 0.0, 6.0], [-6.0, 0.0, 6.0]),
        grid([-6.0, -4.0, 6.0], [-6.0, 3.0, 6.0]),
        grid([-6.0, -5.8, 6.0], [-6.0, 5.8, 6.0]),
    ];
    let mut cleared = 0;
    for (k, chart) in sheets.iter().enumerate() {
        for gap in [3.0, 30.0, 300.0, 3e3, 3e4, 3e5] {
            let gap = gap * eps();
            let ring = hole(square([0.8 - gap, 0.5], 0.1));
            for loops in [bowed(gap), [outline(), ring]] {
                let (trim, cells, trees) = trimmed_on(chart.clone(), &loops);
                let apart = LoopsApart {
                    trim: &trim,
                    cells: &cells,
                    band: band(),
                    whole: trim.domain_arms(&cells, band()),
                };
                let clears = |visits, early| {
                    let spent = (visits, early);
                    (apart.clear(band().escalate(), &trees[0], &trees[1], spent)).is_some()
                };
                let (mut short, mut enough) = (0, 1 << 12);
                if !clears(enough, 0) {
                    continue;
                }
                while enough - short > 1 {
                    let half = usize::midpoint(short, enough);
                    if clears(half, 0) {
                        enough = half;
                    } else {
                        short = half;
                    }
                }
                cleared += 1;
                let what = "sheet, gap, readings";
                assert!(
                    clears(enough, EARLY_WINDOWS),
                    "{what}: {k}, {gap:e}, {enough}"
                );
            }
        }
    }
    assert!(cleared > 12, "{cleared} compared");
}

/// **An early window is charged to its own allowance and to nothing
/// else**: two sides of loops by each other on an uneven sheet, whole.
///
/// *Breaks if* it costs the pair's readings one, or its allowance none.
#[test]
fn a_window_read_early_is_no_reading_of_the_pairs() {
    let chart = grid([-6.0, -4.0, 6.0], [-6.0, 3.0, 6.0]);
    let (trim, cells, _) = trimmed_on(chart, &[outline()]);
    let apart = LoopsApart {
        trim: &trim,
        cells: &cells,
        band: band(),
        whole: trim.domain_arms(&cells, band()),
    };
    let need = band().escalate();
    let side = |u: f64| {
        tree(&[Piece::<f64>::segment(
            Piece::vertex([u, 0.4]),
            Piece::vertex([u, 0.6]),
        )])
    };
    let (a, b) = (side(0.9).unwrap(), side(0.9 - need).unwrap());
    let (mut visits, mut early) = (100, 2);
    for left in [1, 0, 0] {
        apart.way(need, &a, &b, (&mut visits, &mut early));
        assert_eq!((visits, early), (100, left));
    }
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

/// The flat chart, quadratic both ways, whose control grid is `x` by `y`.
fn grid(x: [f64; 3], y: [f64; 3]) -> NurbsSurface<f64> {
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = (x.iter())
        .flat_map(|&x| y.iter().map(move |&y| Point3::new(x, y, 0.0)))
        .collect();
    NurbsSurface::new(kv(), kv(), control, vec![1.0; 9]).unwrap()
}

/// **A gap past the band is shown past it where the chart is fast, however
/// slow the chart is elsewhere**: a ring 100 ε inside each side of the
/// outline, and one 100 ε from another ring, on a sheet whose speeds vary
/// from 4 to 20 along one axis and 18 to 6 along the other, on one where
/// they vary sixty times, and on an even one. The even sheet's whole chart
/// shows its gaps at once, and takes no more readings than the sides ask.
/// Beside the first sheet's fast side a gap of 20 ε clears too.
///
/// *Breaks if* a pair is read on its own window only once it is halved to its
/// gap's size.
#[test]
fn a_gap_on_an_uneven_sheet_is_read_at_its_own_places_speed() {
    let gap = 100.0 * eps();
    let uneven = (grid([-6.0, -4.0, 6.0], [-6.0, 3.0, 6.0]), 1 << 10);
    let even = (grid([-6.0, 0.0, 6.0], [-6.0, 0.0, 6.0]), 1 << 3);
    let steep = (grid([-6.0, -5.8, 6.0], [-6.0, 5.8, 6.0]), 1 << 12);
    let near = 0.8 - 20.0 * eps() / uneven.0.ders(0.9, 0.5).du.norm();
    let close = [outline(), hole(square([near, 0.5], 0.1))];
    assert_eq!(read_on(uneven.0.clone(), &close), Ok(()), "20 ε");
    for (chart, visits) in [uneven, steep, even] {
        let across = |at: P| {
            let d = chart.ders(at[0], at[1]);
            [gap / d.du.norm(), gap / d.dv.norm()]
        };
        let ring = |c: P| hole(square(c, 0.1));
        let beside = |c: P| vec![outline(), ring(c)];
        let poses = [
            beside([0.8 - across([0.9, 0.5])[0], 0.5]),
            beside([0.2 + across([0.1, 0.5])[0], 0.5]),
            beside([0.5, 0.8 - across([0.5, 0.9])[1]]),
            beside([0.5, 0.2 + across([0.5, 0.1])[1]]),
            vec![
                outline(),
                ring([0.7, 0.5]),
                ring([0.5 - across([0.6, 0.5])[0], 0.5]),
            ],
        ];
        for (k, loops) in poses.iter().enumerate() {
            assert_eq!(read_on(chart.clone(), loops), Ok(()), "pose {k}");
            let (trim, cells, trees) = trimmed_on(chart.clone(), loops);
            let apart = LoopsApart {
                trim: &trim,
                cells: &cells,
                band: band(),
                whole: trim.domain_arms(&cells, band()),
            };
            let [.., a, b] = &trees[..] else {
                panic!("two loops");
            };
            let read = apart.clear(band().escalate(), a, b, (visits, EARLY_WINDOWS));
            assert!(read.is_some(), "pose {k} takes more than {visits} readings");
        }
    }
}

/// **A gap is called in the band only where it is shown in it**: 5 ε off
/// each side of the outline is in the band on the uneven sheet and the even
/// one, and 12 and 20 ε off are not, whether or not they are shown
/// clear. On the uneven one's slow side the lower bound on 20 ε is in the
/// band.
///
/// *Breaks if* a lower bound in the band is read as the gap, or an upper
/// bound past its end as one within it.
#[test]
fn a_gap_is_in_the_band_only_where_both_its_bounds_are() {
    let sheets = [
        grid([-6.0, -4.0, 6.0], [-6.0, 3.0, 6.0]),
        grid([-6.0, 0.0, 6.0], [-6.0, 0.0, 6.0]),
    ];
    let off = |chart: &NurbsSurface<f64>, gap: f64, side: usize| {
        let at = [[0.9, 0.5], [0.1, 0.5], [0.5, 0.9], [0.5, 0.1]][side];
        let d = chart.ders(at[0], at[1]);
        let (u, v) = (gap * eps() / d.du.norm(), gap * eps() / d.dv.norm());
        let c = [
            [0.8 - u, 0.5],
            [0.2 + u, 0.5],
            [0.5, 0.8 - v],
            [0.5, 0.2 + v],
        ][side];
        read_on(chart.clone(), &[outline(), hole(square(c, 0.1))])
    };
    for (k, chart) in sheets.iter().enumerate() {
        for side in 0..4 {
            let read = off(chart, 5.0, side);
            let in_band = matches!(read, Err(LoopsUnread::InBand(..)));
            assert!(in_band, "sheet {k}, side {side}: {read:?}");
            for gap in [12.0, 20.0] {
                let read = off(chart, gap, side);
                let in_band = matches!(read, Err(LoopsUnread::InBand(..)));
                assert!(!in_band, "sheet {k}, side {side}, {gap} ε: {read:?}");
            }
        }
    }
}

/// **The upper bound on a way holds, and is near it**: between points a
/// thousandth of the sheet apart, in eight directions about places over the
/// uneven sheet raised in the middle, it is no less than their distance in
/// space and at most a fifth more.
///
/// *Breaks if* the skew is left out.
#[test]
fn an_upper_bound_on_a_way_is_no_less_than_the_chord() {
    let raised = grid([-6.0, -4.0, 6.0], [-6.0, 3.0, 6.0])
        .map_points_indexed(|k, p| Point3::new(p.x, p.y, if k == 4 { 8.0 } else { 0.0 }));
    let (trim, cells, _) = trimmed_on(raised.clone(), &[outline()]);
    for i in 0..25u32 {
        let at = [i % 5, i / 5].map(|k| 0.1 + 0.2 * f64::from(k));
        for turn in 0..8 {
            let (s, c) = (f64::from(turn) * core::f64::consts::FRAC_PI_4).sin_cos();
            let to = [at[0] + 1e-3 * c, at[1] + 1e-3 * s];
            let about = Rect::point(at[0], at[1]).hull(Rect::point(to[0], to[1]));
            let most = trim.way_at_most(&cells, about).unwrap();
            let chord = raised
                .eval(at[0], at[1])
                .distance(raised.eval(to[0], to[1]));
            assert!(chord <= most, "{at:?} to {to:?}: {chord} past {most}");
            // The box holds both of its diagonals, and the longer is bounded.
            let other = raised
                .eval(at[0], to[1])
                .distance(raised.eval(to[0], at[1]));
            let longer = chord.max(other);
            assert!(
                most <= 1.2 * longer,
                "{at:?} to {to:?}: {most} for {longer}"
            );
        }
    }
}

/// **The upper bound on a way is by the fastest cell that its window
/// holds**: on a tube whose first side is slow and the sides about it ten
/// times as fast, and on it run the other way, for ways beside the knot between two sides and ways that
/// cross the seam, wherever on the cover they lie.
///
/// *Breaks if* the bound is by the slowest cell, by the first one, or by
/// the cells on either side of the seam alone.
#[test]
fn an_upper_bound_on_a_way_reads_every_cell_of_its_window() {
    let slow_first = [(0.0, 0.0), (0.1, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    let mut slow_last = slow_first;
    slow_last.reverse();
    for (corners, last) in [(slow_first, false), (slow_last, true)] {
        let chart = walled(corners, 1.0);
        let (trim, cells, _) = trimmed_on(chart.clone(), &[outline()]);
        for (from, to) in [(0.2494, 0.2499), (0.2501, 0.2506), (-9e-4, 1e-4)] {
            let (from, to) = if last {
                (1.0 - to, 1.0 - from)
            } else {
                (from, to)
            };
            for lap in [-1.0, 0.0, 1.0] {
                let about = Rect::point(from + lap, 0.5).hull(Rect::point(to + lap, 0.5));
                let most = trim.way_at_most(&cells, about).unwrap();
                let at = |u: f64| chart.eval(u.rem_euclid(1.0), 0.5);
                let chord = at(from).distance(at(to));
                // A place a lap on is rounded there.
                let most = most + 1e-15;
                assert!(chord <= most, "{from} to {to}, {lap}: {chord} past {most}");
            }
        }
    }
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
    trimmed_on(chart(x), loops)
}

/// [`trimmed`] on any chart.
fn trimmed_on(
    chart: NurbsSurface<f64>,
    loops: &[Vec<Piece<f64>>],
) -> (Trim<f64>, Vec<Patch<f64>>, Vec<Run<2>>) {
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
    let clear = |visits| apart.clear(band().escalate(), &trees[1], &trees[0], (visits, 0));
    assert!(clear(1 << 12).is_some_and(|way| way > 0.009));
    for visits in [0, 1, 2, 5] {
        assert_eq!(clear(visits), None, "{visits}");
    }
    // Two pieces at one place, at the resolution of their coordinates.
    let least = Run::over(&[segment([0.5, 0.5], 0.0)]).unwrap();
    assert_eq!(
        apart.clear(band().escalate(), &least, &least, (1 << 12, 0)),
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
        apart.clear(band().escalate(), &arc, &line, (1 << 12, 0))
    };
    assert_eq!(clear(0.64), None);
    let way = clear(0.68).unwrap();
    assert!(way > 0.0 && way <= 0.02 + 1e-12, "{way}");
}

/// A square tube a metre high, closed in `u` over `[0, 1]` with a knot each
/// quarter, its first quarter `first` metres long and the others a metre or
/// more, its seam on a corner where its last row stands `gap` short of its
/// first.
fn tube(first: f64, gap: f64) -> NurbsSurface<f64> {
    narrowing(first, gap, 1.0)
}

/// [`tube`], narrowed to `top` of its width at `v = 1`.
fn narrowing(first: f64, gap: f64, top: f64) -> NurbsSurface<f64> {
    let corners = [(0.0, 0.0), (first, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, gap)];
    walled(corners, top)
}

/// The walls over `corners`, a metre high, `top` of their width there.
fn walled(corners: [(f64, f64); 5], top: f64) -> NurbsSurface<f64> {
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        (corners.iter())
            .flat_map(|&(x, y)| [Point3::new(x, y, 0.0), Point3::new(top * x, top * y, 1.0)])
            .collect(),
        vec![1.0; 10],
    )
    .unwrap()
}

/// **Loops slid round a closed chart read alike wherever its seam falls**:
/// a hole well inside its outline, one a corner of which is half a band
/// off it, and one that crosses it, the seam on a side of either loop, a
/// float to either side of one, between them, and through both.
#[test]
fn loops_by_a_closed_charts_seam_read_as_they_do_off_it() {
    let half = 0.5 * band().escalate();
    let wide = square([0.5, 0.5], 0.3);
    for slide in [0.0, 0.2, 0.3, 0.4, 0.45, 0.5, 0.6, 0.8, -0.2, -0.4, -0.5] {
        for off in [0.0, 1e-16, -1e-16, 1e-3, -1e-3] {
            let slid = |points: Vec<P>| -> Vec<P> {
                points.iter().map(|p| [p[0] + slide + off, p[1]]).collect()
            };
            let outline = || polygon(&slid(wide.clone()));
            let against = |ring: Vec<P>| read_on(tube(1.0, 0.0), &[outline(), hole(slid(ring))]);
            let what = format!("slid {slide} and {off:e}");
            assert_eq!(against(square([0.5, 0.5], 0.1)), Ok(()), "{what}");
            let near = against(vec![
                [0.4, 0.2 + half],
                [0.6, 0.2 + half],
                [0.6, 0.6],
                [0.4, 0.6],
            ]);
            assert!(
                matches!(near, Err(LoopsUnread::InBand(..))),
                "{what}: {near:?}"
            );
            let across = against(square([0.75, 0.5], 0.1));
            assert!(
                matches!(across, Err(LoopsUnread::Near(_))),
                "{what}: {across:?}"
            );
        }
    }
}

/// **An outline is read wherever round a closed chart it lies**, its sides
/// along the seam's channel at coordinates a period moves by a rounding.
///
/// *Breaks if* a tile a period from its cell stops short of the window that
/// the loops reach, and so of a side along the window's end.
#[test]
fn an_outline_has_its_way_round_wherever_round_a_closed_chart_it_lies() {
    for k in 0..=100 {
        let u = -0.5 + 0.02 * f64::from(k);
        let outline = polygon(&square([u, 0.5], 0.3));
        assert_eq!(read_on(tube(1.0, 0.0), &[outline]), Ok(()), "about {u}");
    }
}

/// **A gap that runs on past a seam is metered by the chart past it.** The
/// chart ends in a point, so it has no arms over its whole domain and every
/// pair is read on a window. The ring ends at the seam and its outline a
/// fiftieth of a period past it, where the chart crawls: the gap is in the
/// band there, and centimetres at the speed before the seam. A chart that
/// crawls less leaves the gap clear. So with the chart turned the other way
/// round, and wherever on the cover the loops lie.
///
/// *Breaks if* a window over a seam has its arms from one side of it.
#[test]
fn a_gap_past_a_seam_is_read_at_the_speed_past_it() {
    let read = |gap: f64, lap: f64, turned: bool| {
        let chart = narrowing(0.25 * gap / 0.02, 0.0, 0.0);
        let (chart, way) = if turned {
            // The columns of two rows each, last to first.
            let from = |k: usize| chart.control()[8 - (k - k % 2) + k % 2];
            (chart.map_points_indexed(|k, _| from(k)), -1.0)
        } else {
            (chart.clone(), 1.0)
        };
        let rect = |(l, r): (f64, f64), (b, t): (f64, f64)| -> Vec<P> {
            let (l, r) = (way * l + lap, way * r + lap);
            vec![[l, b], [r, b], [r, t], [l, t]]
        };
        read_on(
            chart,
            &[
                polygon(&rect((-0.4, 0.02), (0.1, 0.6))),
                hole(rect((-0.2, 0.0), (0.3, 0.5))),
            ],
        )
    };
    let e = band().escalate();
    for turned in [false, true] {
        for lap in [-3.0, 0.0, 1.0, 2.0] {
            let near = read(0.9 * e, lap, turned);
            assert!(
                matches!(near, Err(LoopsUnread::Near(_) | LoopsUnread::InBand(..))),
                "{lap} laps on, turned {turned}: {near:?}"
            );
            let clear = read(1e4 * e, lap, turned);
            assert_eq!(clear, Ok(()), "{lap} laps on, turned {turned}");
        }
    }
}

/// **A window of a closed channel is a period wide at most**, whatever the
/// width of the box it stands about, and one about a wider box is none.
#[test]
fn a_window_holds_no_point_of_a_closed_chart_twice() {
    let chart = tube(1.0, 0.0);
    let surface = Surface::Nurbs(Arc::new(chart.clone()));
    let sheet = TrimChart::of(&surface, &chart, band()).unwrap();
    let trim = sheet.trim(Chain::stated(outline()), PIECE_VISITS).unwrap();
    for (width, any) in [(0.1, true), (0.95, true), (1.0, true), (1.1, false)] {
        let about = Rect {
            u: (0.4, 0.4 + width),
            v: (0.4, 0.5),
        };
        for window in trim.windows(about, (0.5, 0.1)) {
            assert_eq!(window.is_some(), any, "{width}");
            let wide = window.map_or(0.0, |w| w.u.1 - w.u.0);
            assert!(wide <= 1.0 + 1e-15, "{width}: {wide}");
        }
    }
}

/// **A chart that closes to within the band is closed**, and loops across
/// its seam read as on one that closes to nothing; one that gapes past the
/// band is open, and has no loops past its domain. This pins the closure's
/// reading, and not the windows'.
#[test]
fn loops_across_a_seam_read_as_its_closure_is_decided() {
    let loops = [
        polygon(&square([1.0, 0.5], 0.3)),
        hole(square([1.05, 0.5], 0.05)),
    ];
    let zero = band().zero();
    for gap in [0.0, 0.5 * zero] {
        assert_eq!(read_on(tube(1.0, gap), &loops), Ok(()), "{gap:e}");
    }
    let open = read_on(tube(1.0, 2.0 * band().escalate()), &loops);
    assert!(open.is_err(), "{open:?}");
}
