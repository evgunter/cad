//! **The tiled chart-side reading against quadrature and against its
//! own terms** ([`super::Tiling`], [`super::chart_winding`]): a tile's
//! element and sups over dense samples of the tile, the reading under a
//! region's metric mean width, and the terms no row of `area_rows` holds
//! (the level a floor is taken at, the tiles the sups are read over, the
//! uncovered area and the bracket ends at `Interval`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::ChartSideUnread;
use super::{Node, Piece, Rect, Tiling};
use geom::NurbsSurface;
use geom_core::spline::KnotVector;
use geom_core::{Bounds, Interval, Point3, Real, Sign};

fn node(u: f64, v: f64) -> Node<f64> {
    [u, v, 1.0]
}

fn polygon(points: &[[f64; 2]]) -> Vec<Piece<f64>> {
    (0..points.len())
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            Piece::segment(node(a[0], a[1]), node(b[0], b[1]))
        })
        .collect()
}

fn rect_loop(r: Rect) -> Vec<Piece<f64>> {
    polygon(&[
        [r.u.0, r.v.0],
        [r.u.1, r.v.0],
        [r.u.1, r.v.1],
        [r.u.0, r.v.1],
    ])
}

/// A clamped uniform knot vector of `cells` cells over `[0, 1]`.
fn knots(cells: usize, p: usize) -> KnotVector {
    let mut k = vec![0.0; p + 1];
    for i in 1..cells {
        // Bézier cells: full multiplicity at each break.
        k.extend(std::iter::repeat_n(i as f64 / cells as f64, p));
    }
    k.extend(std::iter::repeat_n(1.0, p + 1));
    KnotVector::clamped(k, p).unwrap()
}

/// `grid[i][j]` the control point at `u` index `i`, `v` index `j`.
fn surface(
    (cu, pu): (usize, usize),
    (cv, pv): (usize, usize),
    grid: &[Vec<[f64; 3]>],
    weights: Option<Vec<f64>>,
) -> NurbsSurface<f64> {
    let control: Vec<_> = grid
        .iter()
        .flat_map(|row| row.iter().map(|&[x, y, z]| Point3::new(x, y, z)))
        .collect();
    let n = control.len();
    NurbsSurface::new(
        knots(cu, pu),
        knots(cv, pv),
        control,
        weights.unwrap_or_else(|| vec![1.0; n]),
    )
    .unwrap()
}

fn norm(v: geom_core::Vec3<f64>) -> f64 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}

fn cross(a: geom_core::Vec3<f64>, b: geom_core::Vec3<f64>) -> geom_core::Vec3<f64> {
    geom_core::Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

/// `(element, |S_u|, |S_v|)` at `(u, v)`, the chart read periodically
/// in `u` over `[0, 1]`.
fn speeds(s: &NurbsSurface<f64>, u: f64, v: f64) -> (f64, f64, f64) {
    let u = if u > 1.0 { u - 1.0 } else { u };
    let j = s.ders(u, v);
    (norm(cross(j.du, j.dv)), norm(j.du), norm(j.dv))
}

/// The metric mean width `2·A_m/P_m` of the chart rectangle `r`, by the
/// midpoint rule.
fn true_width(s: &NurbsSurface<f64>, r: Rect) -> (f64, f64, f64) {
    let n = 160;
    let (du, dv) = ((r.u.1 - r.u.0) / n as f64, (r.v.1 - r.v.0) / n as f64);
    let (mut area, mut length) = (0.0, 0.0);
    for i in 0..n {
        let u = r.u.0 + (i as f64 + 0.5) * du;
        for j in 0..n {
            let v = r.v.0 + (j as f64 + 0.5) * dv;
            area += speeds(s, u, v).0 * du * dv;
        }
        length += (speeds(s, u, r.v.0).1 + speeds(s, u, r.v.1).1) * du;
        let v = r.v.0 + (i as f64 + 0.5) * dv;
        length += (speeds(s, r.u.0, v).2 + speeds(s, r.u.1, v).2) * dv;
    }
    (2.0 * area / length, area, length)
}

fn tiling(s: &NurbsSurface<f64>, window: Rect, periods: [Option<f64>; 2]) -> Tiling<f64> {
    Tiling::of(&super::bezier_cells(s).unwrap(), window, periods).unwrap()
}

/// The rectangle `r` of `s`'s chart read at a band whose zero is `z`.
fn read_at(s: &NurbsSurface<f64>, r: Rect, z: f64) -> Result<Sign, ChartSideUnread> {
    super::chart_winding(
        rect_loop(r),
        tiling(s, r, [None, None]),
        band(z, z * 1.0001),
    )
}

/// [`read_at`] on a chart closed in `u` with period `1`.
fn read_closed_at(s: &NurbsSurface<f64>, r: Rect, z: f64) -> Result<Sign, ChartSideUnread> {
    super::chart_winding(
        rect_loop(r),
        tiling(s, r, [Some(1.0), None]),
        band(z, z * 1.0001),
    )
}

const UNIT: Rect = Rect {
    u: (0.0, 1.0),
    v: (0.0, 1.0),
};

/// A biquadratic wall whose `v = 0` side is one point.
fn collapsed_side() -> NurbsSurface<f64> {
    let grid: Vec<Vec<[f64; 3]>> = [0.0, 0.5, 1.0]
        .iter()
        .map(|&x| {
            vec![
                [0.5, 0.0, 0.0],
                [0.25 + 0.5 * x, 0.3 * f64::abs(x - 0.5), 0.5],
                [x, 0.4 - 1.6 * (x - 0.5) * (x - 0.5), 1.0],
            ]
        })
        .collect();
    surface((1, 2), (1, 2), &grid, None)
}

/// A lune: both `u` sides one point each.
fn lune() -> NurbsSurface<f64> {
    let grid = vec![
        vec![[0.0, 0.0, 0.0]; 3],
        vec![[0.5, -0.6, 0.0], [0.5, 0.0, 0.7], [0.5, 0.6, 0.0]],
        vec![[1.0, 0.0, 0.0]; 3],
    ];
    surface((1, 2), (1, 2), &grid, None)
}

/// A strongly curved rational patch with weights from `0.05` to `8`.
fn curved() -> NurbsSurface<f64> {
    let grid: Vec<Vec<[f64; 3]>> = (0..4)
        .map(|i| {
            (0..4)
                .map(|j| {
                    let (x, y) = (f64::from(i) / 3.0, f64::from(j) / 3.0);
                    [x, y, 3.0 * ((3.0 * x).sin() * (4.0 * y).cos())]
                })
                .collect()
        })
        .collect();
    let weights = (0..16)
        .map(|k| [1.0, 0.05, 8.0, 0.4][(k * 7) % 4])
        .collect();
    surface((1, 3), (1, 3), &grid, Some(weights))
}

/// **A tile's element is a floor and its sups ceilings over the whole
/// tile**, on tiles of every size down to a 32nd of a cell's side: a
/// wall with a collapsed side, a lune, and a curved rational patch whose
/// weights run from `0.05` to `8`, each tile sampled at `9 x 9` points.
///
/// *Red under* an element read at a point of the tile (a corner, the
/// middle) instead of over it, or a sup read short of the tile.
#[test]
fn a_tiles_element_and_sups_bound_dense_samples_of_it() {
    for (name, s) in [
        ("collapsed side", collapsed_side()),
        ("lune", lune()),
        ("curved rational", curved()),
    ] {
        let cells = super::bezier_cells(&s).unwrap();
        let (mut tiles, mut positive) = (0, 0);
        for depth in 0..6 {
            let n = 1 << depth;
            // Every tile to depth 3, then the ones along the sides.
            for i in 0..n {
                for j in 0..n {
                    if depth > 3 && i != 0 && j != 0 && i != n - 1 && j != n - 1 {
                        continue;
                    }
                    let r = Rect {
                        u: (f64::from(i) / f64::from(n), f64::from(i + 1) / f64::from(n)),
                        v: (f64::from(j) / f64::from(n), f64::from(j + 1) / f64::from(n)),
                    };
                    let (tile, _) = Tiling::read_tile(cells[0].restricted(r)).unwrap();
                    let (mut least, mut most) = (f64::INFINITY, [0.0_f64; 2]);
                    let m = 8;
                    for a in 0..=m {
                        for b in 0..=m {
                            let u = r.u.0 + (r.u.1 - r.u.0) * f64::from(a) / f64::from(m);
                            let v = r.v.0 + (r.v.1 - r.v.0) * f64::from(b) / f64::from(m);
                            let (e, su, sv) = speeds(&s, u, v);
                            least = least.min(e);
                            most = [most[0].max(su), most[1].max(sv)];
                        }
                    }
                    tiles += 1;
                    positive += usize::from(tile.element > 0.0);
                    assert!(
                        tile.element <= least * (1.0 + 1e-9) + 1e-300,
                        "{name} {r:?}: element {} over a sample {least}",
                        tile.element
                    );
                    for (k, (sup, most)) in tile.sup.iter().zip(most).enumerate() {
                        assert!(
                            *sup >= most * (1.0 - 1e-9),
                            "{name} {r:?}: sup {k} {sup} under a sample {most}"
                        );
                    }
                }
            }
        }
        assert!(
            positive > tiles / 2,
            "{name}: {positive} of {tiles} tiles read"
        );
    }
}

/// **The reading is under the region's metric mean width**, `2·A_m/P_m`
/// by the midpoint rule, on rectangles of the same three charts: the
/// whole chart, a corner at the collapsed side, and strips.
///
/// *Red under* the speeds dropped or read short, an element read past
/// its tile, or the held-back area dropped.
#[test]
fn a_reading_is_under_the_true_width_by_quadrature() {
    for (name, s) in [
        ("collapsed side", collapsed_side()),
        ("lune", lune()),
        ("curved rational", curved()),
    ] {
        for r in [
            UNIT,
            Rect {
                u: (0.0, 0.5),
                v: (0.0, 0.25),
            },
            Rect {
                u: (0.25, 1.0),
                v: (0.0, 1.0),
            },
            Rect {
                u: (0.0, 0.125),
                v: (0.0, 1.0),
            },
        ] {
            let (truth, area, length) = true_width(&s, r);
            assert_eq!(
                read_at(&s, r, 1e-9),
                Ok(Sign::Positive),
                "{name} {r:?} reads its side"
            );
            assert_ne!(
                read_at(&s, r, truth * 1.001),
                Ok(Sign::Positive),
                "{name} {r:?}: a side past its width {truth} (A_m {area}, P_m {length})"
            );
        }
    }
}

/// A chart closed in `u` (ten linear cells round a closed polygon), ruled
/// along `d(u)`. Over `u` in `[0.1, 0.3]` its base runs `leg` out and
/// back along `x` and its rulings lie almost along `x` too: fast in `u`,
/// with a small area element. Over `[0.5, 1]` it is isometric.
fn spiked_tube(leg: f64) -> NurbsSurface<f64> {
    let base = [
        [0.0, 0.0],
        [0.0, 0.1],
        [leg, 0.1],
        [0.0, 0.11],
        [-0.1, 0.11],
        [-0.2, 0.11],
        [-0.3, 0.11],
        [-0.3, 0.01],
        [-0.2, 0.01],
        [-0.1, 0.01],
        [0.0, 0.0],
    ];
    let along = |i: usize| (1..=3).contains(&i);
    let grid: Vec<Vec<[f64; 3]>> = base
        .iter()
        .enumerate()
        .map(|(i, &[x, y])| {
            let d = if along(i) {
                [1.0, 0.0, 0.001]
            } else {
                [0.0, 0.0, 1.0]
            };
            vec![[x, y, 0.0], [x + d[0], y + d[1], d[2]]]
        })
        .collect();
    surface((10, 1), (1, 1), &grid, None)
}

/// **A window past a closed chart's cells is read under its true
/// width.** The spiked tube is closed in `u`; the rectangle `u` in
/// `[0.5, 1.3]` crosses its seam, so the window's last `0.3` lies past
/// the cells, on the copy of `[0, 0.3]`, where the chart runs `2·leg`
/// along `u` over an area element of a thousandth of that. The tiles
/// cover `[0.5, 1]`, isometric.
#[test]
fn a_window_past_a_closed_charts_cells_reads_under_its_true_width() {
    for leg in [1.0, 20.0, 200.0] {
        let s = spiked_tube(leg);
        let r = Rect {
            u: (0.5, 1.3),
            v: (0.0, 1.0),
        };
        let (truth, area, length) = true_width(&s, r);
        assert_ne!(
            read_closed_at(&s, r, truth * 1.01),
            Ok(Sign::Positive),
            "leg {leg}: a side past its width {truth} (A_m {area}, P_m {length})"
        );
    }
}

fn band(zero: f64, escalate: f64) -> geom_core::Band {
    geom_core::Band::new(zero, escalate).unwrap()
}

fn dome() -> NurbsSurface<f64> {
    let grid: Vec<Vec<[f64; 3]>> = [0.0, 0.5, 1.0]
        .iter()
        .map(|&x| {
            [0.0, 0.5, 1.0]
                .iter()
                .map(|&y| [x, y, if x == 0.5 && y == 0.5 { 1.4 } else { 1.0 }])
                .collect()
        })
        .collect();
    surface((1, 2), (1, 2), &grid, None)
}

/// **The window no tile covers is held back, at `Interval` as at
/// `f64`, and read so.** The dome on `[0, 1]²` read over
/// `[−0.5, 1] x [0, 1]`: its tiles hold the unit square, and the half of
/// the window left of it, past the domain on a channel the chart is not
/// closed in, is uncovered. Read through a reading, the unit square
/// there holds back the uncovered half.
///
/// *Red under* the uncovered area dropped (at `Interval` alone, or at
/// both), or read as the whole window.
#[test]
fn a_window_past_the_cells_holds_back_what_no_tile_covers_at_interval() {
    let window = Rect {
        u: (-0.5, 1.0),
        v: (0.0, 1.0),
    };
    let check = |scalar: &str, uncovered: f64, held: f64| {
        assert!(
            (held - 1.0).abs() < 1e-12,
            "{scalar}: the tiles hold the chart: {held}"
        );
        assert!(
            (0.5..0.5 + 1e-12).contains(&uncovered),
            "{scalar}: the rest of the window: {uncovered}"
        );
    };
    let held = |t: &[super::Tile]| t.iter().map(|t| t.area.hi()).sum::<f64>();
    let at_f64 = Tiling::of(&super::bezier_cells(&dome()).unwrap(), window, [None, None]).unwrap();
    check("f64", at_f64.uncovered, held(&at_f64.read_tiles()));
    let chart = dome().fixture_at(Interval::from_f64);
    let cells = super::bezier_cells(&chart).unwrap();
    let tiling = Tiling::of(&cells, window, [None, None]).unwrap();
    check("Interval", tiling.uncovered, held(&tiling.read_tiles()));
    // Through a reading: over `[0, 1]²` alone the unit square's margin is
    // a point `m`; over the wider window the uncovered half is held back,
    // `m·(1 ± 0.5)`, so at a band of `0.7·m` it is undecided.
    let over = |w: Rect| {
        move |z: f64| {
            let tiling = Tiling::of(&super::bezier_cells(&dome()).unwrap(), w, [None, None]);
            super::chart_winding(rect_loop(UNIT), tiling.unwrap(), band(z, z * 1.0001))
        }
    };
    // A tenth of the threshold is all the row needs, so a few geometric
    // halvings find it.
    let (mut lo, mut hi) = (1e-6_f64, 2.0_f64);
    for _ in 0..10 {
        let mid = (lo * hi).sqrt();
        if over(UNIT)(mid) == Ok(Sign::Positive) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    assert_eq!(
        over(UNIT)(0.7 * lo),
        Ok(Sign::Positive),
        "over the domain, at {}",
        0.7 * lo
    );
    assert_eq!(
        over(window)(0.7 * lo),
        Err(ChartSideUnread::Undecided),
        "over the wider window, at {}",
        0.7 * lo
    );
}
