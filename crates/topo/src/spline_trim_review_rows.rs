//! **The tiled chart-side reading against quadrature and against its
//! own terms** ([`super::Tiling`], [`super::chart_winding_by`]): a tile's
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
use geom_core::test_support::RawEnds as _;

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
    super::chart_winding_by(
        rect_loop(r),
        tiling(s, r, [None, None]),
        band(z, z * 1.0001),
        super::AreaForm::Green,
    )
}

/// [`read_at`] on a chart closed in `u` with period `1`.
fn read_closed_at(s: &NurbsSurface<f64>, r: Rect, z: f64) -> Result<Sign, ChartSideUnread> {
    super::chart_winding_by(
        rect_loop(r),
        tiling(s, r, [Some(1.0), None]),
        band(z, z * 1.0001),
        super::AreaForm::Green,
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
                    let tile = Tiling::read_tile(cells[0].restricted(r)).unwrap();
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
            super::chart_winding_by(
                rect_loop(UNIT),
                tiling.unwrap(),
                band(z, z * 1.0001),
                super::AreaForm::Green,
            )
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

// ---- The delta read's rows (PR 9698 at e33037882c) ----

/// **A rectangle anywhere on a closed chart's cover reads under its true
/// width**: the spiked tube (legs `20`), rectangles at seeded places
/// over three periods of its cover, each narrower than a period, some
/// over the seam and some a period or two away.
///
/// *Red under* a piece past the seam metered at the speeds of the cells
/// it does not wrap onto, or a part of the cover left untiled.
#[test]
fn a_rectangle_anywhere_on_a_closed_charts_cover_reads_under_its_true_width() {
    let s = spiked_tube(20.0);
    // A fixed linear congruence: the row's own seeded places.
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 11) as f64 / (1_u64 << 53) as f64
    };
    let (mut sided, mut wrapped) = (0, 0);
    for _ in 0..40 {
        let u0 = -1.0 + 2.5 * next();
        let u1 = u0 + 0.05 + 0.9 * next();
        let v0 = 0.6 * next();
        let v1 = v0 + 0.05 + (0.95 - v0) * next();
        let r = Rect {
            u: (u0, u1),
            v: (v0, v1),
        };
        let (truth, area, length) = true_width_wrapped(&s, r);
        wrapped += usize::from(u0 < 0.0 || u1 > 1.0);
        sided += usize::from(read_closed_at(&s, r, 1e-9) == Ok(Sign::Positive));
        assert_ne!(
            read_closed_at(&s, r, truth * 1.01),
            Ok(Sign::Positive),
            "{r:?}: a side past its width {truth} (A_m {area}, P_m {length})"
        );
    }
    assert!(
        wrapped >= 20 && sided >= 30,
        "{wrapped} wrapped, {sided} read a side"
    );
}

/// [`true_width`] with `u` read on the cover of a chart of period `1`.
fn true_width_wrapped(s: &NurbsSurface<f64>, r: Rect) -> (f64, f64, f64) {
    let at = |u: f64, v: f64| {
        let j = s.ders(u - u.floor(), v);
        (norm(cross(j.du, j.dv)), norm(j.du), norm(j.dv))
    };
    let n = 160;
    let (du, dv) = ((r.u.1 - r.u.0) / n as f64, (r.v.1 - r.v.0) / n as f64);
    let (mut area, mut length) = (0.0, 0.0);
    for i in 0..n {
        let u = r.u.0 + (i as f64 + 0.5) * du;
        for j in 0..n {
            let v = r.v.0 + (j as f64 + 0.5) * dv;
            area += at(u, v).0 * du * dv;
        }
        length += (at(u, r.v.0).1 + at(u, r.v.1).1) * du;
        let v = r.v.0 + (i as f64 + 0.5) * dv;
        length += (at(r.u.0, v).2 + at(r.u.1, v).2) * dv;
    }
    (2.0 * area / length, area, length)
}

/// A unit cube topped by a gently domed sheet in `cells x cells` Bézier
/// cells (one surface up to its knots, every cell's element near one),
/// and the top.
fn cube_topped_in(cells: usize) -> (crate::Body<f64>, crate::FaceKey) {
    let n = 2 * cells + 1;
    let grid: Vec<Vec<[f64; 3]>> = (0..n)
        .map(|i| {
            let x = i as f64 / (n - 1) as f64;
            (0..n)
                .map(|j| {
                    let y = j as f64 / (n - 1) as f64;
                    [x, y, 1.0 + 0.8 * x * (1.0 - x) * y * (1.0 - y)]
                })
                .collect()
        })
        .collect();
    crate::test_support_fixtures::cube_topped_by(surface((cells, 2), (cells, 2), &grid, None))
}

/// **A flipped face over more cells than one reading may read tiles is
/// refused at the sense gate.** The domed top in `8 x 8`, `9 x 9` and
/// `12 x 12` cells: its chart side reads, and with the top's bit flipped
/// the gate names it. On `main` (553da751c4) all three read `Positive`
/// and each flip is named.
#[test]
fn a_flipped_face_over_more_cells_than_the_tile_cap_is_refused() {
    use crate::validate::ValidationError;
    let tol = geom_core::Tol::witness();
    let read: Vec<_> = [8, 9, 12]
        .into_iter()
        .map(|cells| {
            let (body, top) = cube_topped_in(cells);
            let side = super::chart_side(&body, top, geom_core::Band::linear(tol).unwrap());
            let flipped = body.flipped_face_sense_for_tests(top, tol).unwrap();
            let named = crate::validate_geometric(&flipped, tol)
                .err()
                .into_iter()
                .flatten()
                .any(|e| matches!(e, ValidationError::CurvedSenseInverted { face } if face == top));
            (cells, side, named)
        })
        .collect();
    assert_eq!(
        read,
        [8, 9, 12].map(|cells| (cells, Ok(Sign::Positive), true))
    );
}

/// A planar patch whose two parameter lines are tangent at its corner
/// `(0, 0)`: `S_u × S_v` vanishes at that one point, on no collapsed
/// side, and keeps its direction everywhere else.
fn tangent_corner() -> NurbsSurface<f64> {
    let grid = vec![
        vec![[0.0, 0.0, 0.0], [0.3, 0.0, 0.0], [0.6, 1.0, 0.0]],
        vec![[0.5, 0.0, 0.0], [0.8, 0.5, 0.0], [1.0, 1.0, 0.0]],
        vec![[1.0, 0.0, 0.0], [1.3, 0.5, 0.0], [1.5, 1.0, 0.0]],
    ];
    surface((1, 2), (1, 2), &grid, None)
}

/// **An element that vanishes at one corner is no fold.** The patch's
/// orientation is one over the region; its element is zero at a point of
/// the boundary only.
#[test]
fn an_element_vanishing_at_one_corner_is_not_read_as_a_fold() {
    let s = tangent_corner();
    // The premise: the Jacobian keeps its sign off the corner.
    for i in 0..=20 {
        for j in 0..=20 {
            if i + j == 0 {
                continue;
            }
            let d = s.ders(f64::from(i) / 20.0, f64::from(j) / 20.0);
            assert!(cross(d.du, d.dv).z > 0.0, "the chart turns at {i}, {j}");
        }
    }
    assert_eq!(read_at(&s, UNIT, 1e-9), Ok(Sign::Positive));
}

/// A fan from an apex at `v = 0` whose radius `g(v)` (Bézier
/// coefficients `0, −0.03, 1`) dips through zero again at `v ≈ 0.057`:
/// the chart folds at `v ≈ 0.029` and collapses a second time at
/// `v ≈ 0.057`, both inside the row of tiles on the collapsed side.
fn fold_beside_the_apex() -> NurbsSurface<f64> {
    let g = [0.0, -0.03, 1.0];
    let grid: Vec<Vec<[f64; 3]>> = [-0.5, 0.5]
        .iter()
        .map(|&x| g.iter().map(|&g| [g * x, g, 0.0]).collect())
        .collect();
    surface((1, 1), (1, 2), &grid, None)
}

/// **A fold inside the tiles on a collapsed side reads no side.** The
/// chart's orientation turns twice under `v = 0.057`; the whole chart as
/// the region crosses both.
#[test]
#[ignore = "red at this PR's head: the fold lies inside the tiles on the collapsed side that \
            `TILE_READS` leaves whole, so no pair of tiles reads it, and the chart reads \
            `Positive`; held by BOXFINISH's `a-fold-the-tiles-do-not-resolve-reads-a-side`. \
            Run: cargo test -p topo --lib -- --ignored a_fold_inside_the_tiles_on_a_collapsed_side_reads_no_side"]
fn a_fold_inside_the_tiles_on_a_collapsed_side_reads_no_side() {
    let s = fold_beside_the_apex();
    let (a, b) = (s.ders(0.5, 0.04), s.ders(0.5, 0.5));
    assert!(
        cross(a.du, a.dv).z * cross(b.du, b.dv).z < 0.0,
        "the chart turns between v = 0.04 and v = 0.5"
    );
    let read = read_at(&s, UNIT, 1e-9);
    assert!(
        !matches!(read, Ok(Sign::Positive | Sign::Negative)),
        "a side across the fold: {read:?}"
    );
}

/// **A real face across a closed chart's seam reads under its true
/// width, through the gate's own door.** The spiked tube's face
/// `u ∈ [0.5, 1.3]`, `v ∈ [0.2, 0.8]` as a body's
/// (`spline_region`'s `sheet`, its sides past the seam lifted back by the
/// mint's joint elements), read by [`super::chart_side`]: the periods and
/// the origin are the chart's own there, not a row's.
///
/// *Red under* the cover not tiled through the period at the door, or
/// the chains metered about another origin than the tiles'.
#[test]
fn a_bodys_face_across_a_closed_charts_seam_reads_under_its_true_width() {
    let s = spiked_tube(20.0);
    let r = Rect {
        u: (0.5, 1.3),
        v: (0.2, 0.8),
    };
    let (truth, area, length) = true_width_wrapped(&s, r);
    // A corner at every knot: each side stays where the chart is affine.
    let knots: Vec<f64> = (5..=13).map(|i| f64::from(i) / 10.0).collect();
    let mut uv: Vec<(f64, f64)> = knots.iter().map(|&u| (u, 0.2)).collect();
    uv.extend(knots.iter().rev().map(|&u| (u, 0.8)));
    let (body, face) = crate::spline_region::rows::sheet(&s, &uv);
    let low = super::chart_side(&body, face, band(1e-9, 1.1e-9));
    assert!(
        matches!(low, Ok(Sign::Positive | Sign::Negative)),
        "the face reads a side: {low:?}"
    );
    let past = super::chart_side(&body, face, band(truth * 1.01, truth * 1.02));
    assert!(
        !matches!(past, Ok(Sign::Positive | Sign::Negative)),
        "a side past its width {truth} (A_m {area}, P_m {length}): {past:?}"
    );
}

// ---- The second delta read's rows (PR 9698 at d7676ab601) ----

/// The dome on the knot domain `u x v`, topping the unit cube.
fn cube_topped_on(u: (f64, f64), v: (f64, f64)) -> (crate::Body<f64>, crate::FaceKey) {
    let knots = |(a, b): (f64, f64)| KnotVector::clamped(vec![a, a, a, b, b, b], 2).unwrap();
    let control: Vec<_> = [0.0, 0.5, 1.0]
        .iter()
        .flat_map(|&x| {
            [0.0, 0.5, 1.0].map(move |y| {
                let z = if x == 0.5 && y == 0.5 { 1.4 } else { 1.0 };
                Point3::new(x, y, z)
            })
        })
        .collect();
    let top = NurbsSurface::new(knots(u), knots(v), control, vec![1.0; 9]).unwrap();
    crate::test_support_fixtures::cube_topped_by(top)
}

/// **A face reads its side whatever its chart's knot domain.** The domed
/// top on four domains off zero on both channels, each with a far end
/// `d1` that the move about the chart's start does not give back:
/// `(d1 − d0) + d0`, rounded down, is past `d1`. On `main` (553da751c4)
/// each reads `Positive` and its flipped top is named, as do all 150
/// seeded domains these four were found among.
#[test]
fn a_face_reads_its_side_whatever_its_charts_knot_domain() {
    use crate::validate::ValidationError;
    let tol = geom_core::Tol::witness();
    let domains = [
        ((-0.32, 7.28), (-1.83, 0.999_999_999_999_999_8)),
        ((-0.75, 1.91), (-7.41, -2.090_000_000_000_000_7)),
        (
            (-1.95, 0.080_000_000_000_000_07),
            (-2.1, 1.929_999_999_999_999_3),
        ),
        ((8.33, 9.25), (-0.95, 1.530_000_000_000_000_2)),
    ];
    let read: Vec<_> = domains
        .into_iter()
        .map(|(u, v)| {
            let (body, top) = cube_topped_on(u, v);
            let side = super::chart_side(&body, top, geom_core::Band::linear(tol).unwrap());
            let flipped = body.flipped_face_sense_for_tests(top, tol).unwrap();
            let named = crate::validate_geometric(&flipped, tol)
                .err()
                .into_iter()
                .flatten()
                .any(|e| matches!(e, ValidationError::CurvedSenseInverted { face } if face == top));
            (side, named)
        })
        .collect();
    assert_eq!(read, [(Ok(Sign::Positive), true); 4]);
}

/// A tent: two flat wings from the apex `(0, 0, 1)` (the collapsed side
/// `v = 0`) meeting along the ridge to `(1, 0, 0)`, their far corners at
/// `(0.5, ∓h, 0)`. One chart of two linear cells, creased at `u = 0.5`.
fn tent(h: f64) -> NurbsSurface<f64> {
    let apex = [0.0, 0.0, 1.0];
    let grid = vec![
        vec![apex, [0.5, -h, 0.0]],
        vec![apex, [1.0, 0.0, 0.0]],
        vec![apex, [0.5, h, 0.0]],
    ];
    surface((2, 1), (1, 1), &grid, None)
}

/// **A sharp crease that runs into a collapsed side is no fold.** The
/// tent's wings are flat and keep one side of the sheet across the
/// ridge; at `h = 0.2` their normals stand `121°` apart. The two tiles
/// either side of the ridge at the apex read no element (the collapsed
/// side) with normals against each other, at every depth. A blunt tent
/// (`h = 0.6`, `61°`) reads its side.
#[test]
#[ignore = "red at this PR's head: the pair of tiles across the ridge at the apex reads as a \
            fold at every depth and the wall ends `Spent`; held by BOXFINISH's \
            `the-fold-evidence-is-a-point-sampled-normal-pair`. \
            Run: cargo test -p topo --lib -- --ignored a_sharp_crease_into_a_collapsed_side_is_not_read_as_a_fold"]
fn a_sharp_crease_into_a_collapsed_side_is_not_read_as_a_fold() {
    assert_eq!(read_at(&tent(0.6), UNIT, 1e-9), Ok(Sign::Positive));
    let sharp = tent(0.2);
    let (a, b) = (sharp.ders(0.25, 0.5), sharp.ders(0.75, 0.5));
    let (m, n) = (cross(a.du, a.dv), cross(b.du, b.dv));
    assert!(
        m.x * n.x + m.y * n.y + m.z * n.z < 0.0,
        "the wings' normals are more than a right angle apart"
    );
    assert_eq!(read_at(&sharp, UNIT, 1e-9), Ok(Sign::Positive));
}

/// A planar chart of two cells along `u`: `x = u` over the first, and
/// over the second a parabola that turns back at `u = 0.95`
/// (`x` from `0.5` up to `0.905` and back to `0.9`); `y = v`. The chart
/// folds along `u = 0.95`, inside the second cell and three quarterings
/// from its far side.
fn fold_near_the_far_side() -> NurbsSurface<f64> {
    let grid: Vec<Vec<[f64; 3]>> = [0.0, 0.25, 0.5, 0.95, 0.9]
        .iter()
        .map(|&x| vec![[x, 0.0, 0.0], [x, 1.0, 0.0]])
        .collect();
    surface((2, 2), (1, 1), &grid, None)
}

/// **No side is read past a tile that reads no element and may yet be
/// quartered.** The whole chart of [`fold_near_the_far_side`] crosses the
/// fold. Uncut, its first cell reads an element and its second none,
/// with one normal at both middles: no pair of tiles shows the fold, and
/// the first cell's floor alone would decide a side. Quartered three
/// times the second cell's far column lies past the fold, and the
/// reading is no side.
///
/// *Red under* a side read at a coarse rung while a zero-element tile
/// can still be quartered (`Tiling::unresolved` always false).
#[test]
fn no_side_is_read_past_a_tile_that_may_yet_be_quartered() {
    let s = fold_near_the_far_side();
    let (a, b) = (s.ders(0.6, 0.5), s.ders(0.98, 0.5));
    assert!(
        cross(a.du, a.dv).z * cross(b.du, b.dv).z < 0.0,
        "the chart turns between u = 0.6 and u = 0.98"
    );
    let read = read_at(&s, UNIT, 1e-9);
    assert!(
        !matches!(read, Ok(Sign::Positive | Sign::Negative)),
        "a side across the fold: {read:?}"
    );
}

// ---- The third delta read's rows (PR 9698 at 04203a1f66) ----

/// The unit dome (`x`, `y` along its sides, a bump of `0.4` at its
/// middle) in `cells x cells` quadratic cells, its knots over `u` and
/// `v`, each end knot the stated number.
fn dome_over(cells: usize, u: (f64, f64), v: (f64, f64)) -> NurbsSurface<f64> {
    let unit: Vec<f64> = [0.0; 3]
        .into_iter()
        .chain((1..cells).map(|i| i as f64 / cells as f64))
        .chain([1.0; 3])
        .collect();
    let at: Vec<f64> = (0..cells + 2)
        .map(|i| 0.5 * (unit[i + 1] + unit[i + 2]))
        .collect();
    let control: Vec<_> = at
        .iter()
        .flat_map(|&x| {
            at.iter()
                .map(move |&y| Point3::new(x, y, 1.0 + 6.4 * x * (1.0 - x) * y * (1.0 - y)))
        })
        .collect();
    let knots = |(from, to): (f64, f64)| {
        let k = unit
            .iter()
            .map(|&t| match t {
                0.0 => from,
                1.0 => to,
                t => from + (to - from) * t,
            })
            .collect();
        KnotVector::clamped(k, 2).unwrap()
    };
    let n = control.len();
    NurbsSurface::new(knots(u), knots(v), control, vec![1.0; n]).unwrap()
}

/// Seeded two-decimal domains in `[−10, 10]`, at least `0.01` long
/// (splitmix64 from `seed`).
fn two_decimal_domains(seed: u64, count: usize) -> Vec<(f64, f64)> {
    let mut state = seed;
    let mut next = move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let mut hundredths = move || i32::try_from(next() % 2001).unwrap() - 1000;
    let mut out = Vec::new();
    while out.len() < count {
        let (a, b) = (hundredths(), hundredths());
        if a != b {
            out.push((f64::from(a.min(b)) / 100.0, f64::from(a.max(b)) / 100.0));
        }
    }
    out
}

/// **A face reads its side on any two-decimal knot domain, each channel
/// its own.** The domed cube's top on 150 seeded pairs of domains in
/// `[−10, 10]`, in one cell and in two: each reads `Positive` and its
/// flipped top is named.
///
/// *Red under* a far-side box moved back into chart coordinates to meet
/// the tiles (`Tiling::speeds_over` matching `moved_out(held, origin)`
/// against the tiles' own rects): 125 of 400 such pairs read no side.
#[test]
fn a_face_reads_its_side_on_seeded_two_decimal_domains_each_channel_its_own() {
    use crate::validate::ValidationError;
    let tol = geom_core::Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let domains = two_decimal_domains(0x9698_0003, 300);
    let misses: Vec<_> = domains
        .chunks(2)
        .enumerate()
        .filter_map(|(i, pair)| {
            let (u, v, cells) = (pair[0], pair[1], 1 + i % 2);
            let (body, top) = crate::test_support_fixtures::cube_topped_by(dome_over(cells, u, v));
            let side = super::chart_side(&body, top, band);
            let flipped = body.flipped_face_sense_for_tests(top, tol).unwrap();
            let named = crate::validate_geometric(&flipped, tol)
                .err()
                .into_iter()
                .flatten()
                .any(|e| matches!(e, ValidationError::CurvedSenseInverted { face } if face == top));
            (side != Ok(Sign::Positive) || !named).then_some((cells, u, v, side, named))
        })
        .collect();
    assert_eq!(misses, []);
}

/// A pyramid of height one over a regular `sides`-gon, closed along `u`
/// on the knot domain `(u0, u1)`, its `v = 0` side the apex.
fn pyramid_over(sides: usize, (u0, u1): (f64, f64)) -> NurbsSurface<f64> {
    let corner = |i: usize| {
        let a = core::f64::consts::TAU * (i % sides) as f64 / sides as f64;
        [a.cos(), a.sin()]
    };
    let control: Vec<_> = (0..=sides)
        .flat_map(|i| {
            let [x, y] = corner(i);
            [Point3::new(0.0, 0.0, 1.0), Point3::new(x, y, 0.0)]
        })
        .collect();
    let mut ku = vec![u0; 2];
    ku.extend((1..sides).map(|i| u0 + (u1 - u0) * i as f64 / sides as f64));
    ku.extend([u1; 2]);
    NurbsSurface::new(
        KnotVector::clamped(ku, 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 2 * (sides + 1)],
    )
    .unwrap()
}

/// **A wound band beside a collapsed side reads its side through the
/// tiles wherever it lies on the period.** Pyramids closed along `u` on
/// `[0, 1]`, `[0, 2.5]`, `[−1.3, 0.7]` and `[10⁶, 10⁶ + 1]`, each band
/// floor in `+u` and roof in `−u`, by the strip form along `u`: the
/// whole chart; a period from `0.3` round, past the seam; the roof a
/// period on from the floor; a floor that dips to the apex at one point;
/// a curved floor whose control net reaches the apex; and a band `0.05`
/// wide along the apex. Each reads `Positive`, run the other way
/// `Negative`.
///
/// *Red under* the strip sum skipped (a wound band read as no area), or
/// the window not tiled through the period.
#[test]
fn a_wound_band_beside_a_collapsed_side_reads_its_side_anywhere_on_the_period() {
    let seg = |a: [f64; 2], b: [f64; 2]| Piece::segment(node(a[0], a[1]), node(b[0], b[1]));
    let mut read = Vec::new();
    for (sides, dom) in [
        (10, (0.0, 1.0)),
        (10, (0.0, 2.5)),
        (7, (-1.3, 0.7)),
        (10, (1.0e6, 1.0e6 + 1.0)),
    ] {
        let cells = super::bezier_cells(&pyramid_over(sides, dom)).unwrap();
        let (a, p) = (dom.0, dom.1 - dom.0);
        let at = |t: f64| a + p * t;
        let bands = [
            vec![
                seg([at(0.0), 0.0], [at(1.0), 0.0]),
                seg([at(1.0), 1.0], [at(0.0), 1.0]),
            ],
            vec![
                seg([at(0.3), 0.0], [at(1.3), 0.0]),
                seg([at(1.3), 1.0], [at(0.3), 1.0]),
            ],
            vec![
                seg([at(0.3), 0.0], [at(1.3), 0.0]),
                seg([at(2.0), 0.6], [at(1.0), 0.6]),
            ],
            vec![
                seg([at(0.0), 0.5], [at(0.5), 0.0]),
                seg([at(0.5), 0.0], [at(1.0), 0.5]),
                seg([at(1.0), 0.9], [at(0.0), 0.9]),
            ],
            vec![
                Piece {
                    net: vec![
                        [at(0.2), 0.5, 1.0],
                        [at(0.7), 0.0, 1.0],
                        [at(1.2), 0.5, 1.0],
                    ],
                },
                seg([at(1.2), 0.9], [at(0.2), 0.9]),
            ],
            vec![
                seg([at(0.0), 0.0], [at(1.0), 0.0]),
                seg([at(1.0), 0.05], [at(0.0), 0.05]),
            ],
        ];
        for (k, chain) in bands.into_iter().enumerate() {
            let back: Vec<Piece<f64>> = chain.iter().rev().cloned().map(Piece::reversed).collect();
            for (chain, want) in [(chain, Sign::Positive), (back, Sign::Negative)] {
                let window = super::Trim::reach_of(&chain).unwrap();
                let got = super::chart_winding_by(
                    chain,
                    Tiling::of(&cells, window, [Some(p), None]).unwrap(),
                    geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
                    super::AreaForm::Strip {
                        along: super::Channel::U,
                        anchor: geom_core::mid_param(window.v.0, window.v.1),
                    },
                );
                if got != Ok(want) {
                    read.push((sides, dom, k, want, got));
                }
            }
        }
    }
    assert_eq!(read, []);
}
