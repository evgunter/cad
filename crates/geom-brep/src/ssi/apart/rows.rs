//! The reading's rows: two walls over the `x` axis, or about the origin,
//! whose section is known in closed form.

use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, UnitVec3};

use crate::ssi::pair::{PairReading, PairRegion, PairRow, Section};
use crate::ssi::{ChartCorner, ChartEnd, PairCorner, SsiDomain, SsiError};
use crate::{Pcurve, PcurveCache};

fn eps() -> f64 {
    Tol::witness().eps()
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn binom(n: usize, k: usize) -> f64 {
    (0..k).fold(1.0, |acc, i| acc * (n - i) as f64 / (i + 1) as f64)
}

/// The height `Σ c[m][n] uᵐ vⁿ`.
type Height = [[f64; 4]; 3];

/// The wall `x = x₀ + l·u`, `y = y₀ + s·v`, `z = Σ c[m][n] uᵐ vⁿ` over the
/// unit square, exactly: a biquadratic in `u` by cubic in `v`.
fn wall(c: Height, (x0, l): (f64, f64), (y0, s): (f64, f64)) -> NurbsSurface<f64> {
    weighted(c, (x0, l), (y0, s), [1.0; 4])
}

/// [`wall`] with the weight of its `j`th control row across `v` as `w[j]`:
/// the same `v = 0` side, and another surface off it.
fn weighted(c: Height, (x0, l): (f64, f64), (y0, s): (f64, f64), w: [f64; 4]) -> NurbsSurface<f64> {
    let ku = KnotVector::clamped([[0.0; 3], [1.0; 3]].concat(), 2).unwrap();
    let kv = KnotVector::clamped([[0.0; 4], [1.0; 4]].concat(), 3).unwrap();
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for i in 0..3 {
        for (j, &w) in w.iter().enumerate() {
            let mut z = 0.0;
            for (m, row) in c.iter().enumerate().take(i + 1) {
                for (n, c) in row.iter().enumerate().take(j + 1) {
                    z += c * binom(i, m) / binom(2, m) * binom(j, n) / binom(3, n);
                }
            }
            let (u, v) = (i as f64 / 2.0, j as f64 / 3.0);
            control.push(Point3::new(x0 + l * u, y0 + s * v, z));
            weights.push(w);
        }
    }
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

/// The row both walls hold on their `v = 0` sides over `x ∈ span`, stated on
/// `x`: the line `y = y`, `z = 0`, certified on each wall. `None` where a
/// certificate refuses it.
fn row(walls: [(&NurbsSurface<f64>, (f64, f64)); 2], span: (f64, f64), y: f64) -> Option<PairRow> {
    let line = Curve3::Line(geom::Line {
        origin: Point3::new(0.0, y, 0.0),
        dir: UnitVec3::exact_x(),
    });
    let [a, b] = walls.map(|(w, (x0, l))| {
        let image = Pcurve::iso_row(0.0, ((span.0 - x0) / l, (span.1 - x0) / l), span);
        let wall = Surface::Nurbs(Arc::new(w.clone()));
        PcurveCache::certify(image, span.0, span.1, &line, &wall, band()).ok()
    });
    Some(PairRow::new((walls[0].0, &a?), (walls[1].0, &b?)).unwrap())
}

fn section<'a>(
    (a, b): (&'a NurbsSurface<f64>, &'a NurbsSurface<f64>),
    known: (Vec<PairRow>, Vec<PairCorner>),
) -> Result<Section<'a>, SsiError> {
    let domain = SsiDomain {
        center: Point3::new(0.5, 0.0, 0.0),
        half_extent: 8.0,
        extent: 16.0,
        floor_scale: 1.0,
    };
    Section::of_known(a, b, domain, band(), known)
}

fn read(
    pair: (&NurbsSurface<f64>, &NurbsSurface<f64>),
    known: (Vec<PairRow>, Vec<PairCorner>),
) -> Result<PairReading, SsiError> {
    section(pair, known)?.read_all()
}

/// Whether the section read is what was handed in and nothing else.
fn alone(read: &Result<PairReading, SsiError>, regions: usize) -> bool {
    matches!(read, Ok(r) if r.outcome.branches.is_empty() && r.regions.len() == regions)
}

/// The height with these terms.
fn height(terms: &[((usize, usize), f64)]) -> Height {
    let mut c = [[0.0; 4]; 3];
    for &((m, n), v) in terms {
        c[m][n] = v;
    }
    c
}

const FULL: (f64, f64) = (0.0, 1.0);

/// **Two walls that share a side and nothing else read as that side**,
/// whatever angle they meet at: a crease, a smooth seam, and a seam smooth
/// at one end alone. The walls leave the `x` axis toward `y < 0` and
/// `y > 0`, so they are apart off it.
#[test]
fn a_side_two_walls_share_is_all_they_share() {
    let bent = height(&[((0, 2), 0.1), ((2, 2), 0.2)]);
    for (seam, b) in [
        ("crease", height(&[((0, 1), 0.6), ((0, 2), 0.1)])),
        ("smooth", height(&[((0, 2), -0.3), ((1, 3), 0.2)])),
        ("smooth at u = 0", height(&[((1, 1), 0.7), ((0, 2), 0.1)])),
        (
            "smooth at u = 1/2",
            height(&[((0, 1), -0.35), ((1, 1), 0.7)]),
        ),
    ] {
        let (a, b) = (wall(bent, FULL, (0.0, -1.0)), wall(b, FULL, (0.0, 1.0)));
        for (order, x, y) in [("ab", &a, &b), ("ba", &b, &a)] {
            let shared = row([(x, FULL), (y, FULL)], FULL, 0.0).unwrap();
            let got = read((x, y), (vec![shared], Vec::new()));
            assert!(alone(&got, 1), "{seam} {order}: {got:?}");
        }
    }
}

/// **The side run backwards, in two parts, along part of the partner's, and
/// on a rational wall**, each at a smooth seam.
#[test]
fn a_smooth_side_reads_however_it_is_stated() {
    let ca = height(&[((0, 2), 0.1), ((2, 2), 0.2)]);
    let cb = height(&[((0, 2), -0.3), ((1, 3), 0.2)]);
    let a = wall(ca, FULL, (0.0, -1.0));
    let back = (1.0, -1.0);
    let part = (0.3, 0.45);
    let one = wall(cb, FULL, (0.0, 1.0));
    let turned = wall(cb, back, (0.0, 1.0));
    let short = wall(cb, part, (0.0, 1.0));
    let rational = weighted(cb, FULL, (0.0, 1.0), [1.0, 0.6, 1.7, 1.2]);
    let halves: &[(f64, f64)] = &[(0.0, 0.6), (0.6, 1.0)];
    for (what, b, x, spans) in [
        ("backwards", &turned, back, &[FULL][..]),
        ("in two parts", &one, FULL, halves),
        ("backwards in two parts", &turned, back, halves),
        ("part of the side", &short, part, &[(0.3, 0.75)][..]),
        ("rational", &rational, FULL, &[FULL][..]),
    ] {
        for (order, p, q) in [("ab", (&a, FULL), (b, x)), ("ba", (b, x), (&a, FULL))] {
            let rows = spans
                .iter()
                .map(|&s| row([p, q], s, 0.0).unwrap())
                .collect::<Vec<_>>();
            let got = read((p.0, q.0), (rows, Vec::new()));
            assert!(alone(&got, spans.len()), "{what} {order}: {got:?}");
        }
    }
}

/// **A side handed in for part of what the walls share leaves the rest
/// unread**, and the pair refuses.
#[test]
fn a_side_handed_in_short_refuses() {
    let a = wall(height(&[((0, 2), 0.1)]), FULL, (0.0, -1.0));
    let b = wall(height(&[((0, 2), -0.3)]), FULL, (0.0, 1.0));
    let shared = row([(&a, FULL), (&b, FULL)], (0.0, 0.6), 0.0).unwrap();
    let got = read((&a, &b), (vec![shared], Vec::new()));
    assert!(got.is_err(), "{got:?}");
}

/// **A loop between two overlapping edges is on the edge up to ε, and is
/// never cleared past it.** The second wall's side stands `e` inside the
/// first wall, and the two cross in the ellipse of half-width `e/3` about
/// `y = e/2`, inside both. Stated on the line between the two sides, each
/// image is `e/2` off, so the row certifies to `e = 2ε`; the reading holds
/// a solution to `e` of the side, and clears to `e = ε`.
#[test]
fn a_loop_in_the_gap_of_the_two_sides_clears_to_eps_alone() {
    for (bands, clears) in [
        (0.5, true),
        (0.99, true),
        (1.01, false),
        (1.9, false),
        (9.9, false),
        (10.1, false),
        (1e3, false),
    ] {
        let e = bands * eps();
        // z = ¼(e²(X² − 1) + 9(y − e/2)²), X = (2x − 1)/0.6, y = e − v.
        let (k, a2) = (0.25, 0.36);
        let c = height(&[
            ((0, 0), k * e * e * (1.0 / a2 - 1.0 + 2.25)),
            ((1, 0), -4.0 * k * e * e / a2),
            ((2, 0), 4.0 * k * e * e / a2),
            ((0, 1), -9.0 * k * e),
            ((0, 2), 9.0 * k),
        ]);
        let (a, b) = (
            wall([[0.0; 4]; 3], FULL, (0.0, 1.0)),
            wall(c, FULL, (e, -1.0)),
        );
        let Some(shared) = row([(&a, FULL), (&b, FULL)], FULL, 0.5 * e) else {
            assert!(bands > 2.0, "{bands}: the row does not certify");
            continue;
        };
        assert!(bands < 2.0, "{bands}: the row certifies");
        let got = read((&a, &b), (vec![shared], Vec::new()));
        assert_eq!(alone(&got, 1), clears, "{bands}: {got:?}");
    }
}

/// Half of [`with_a_loop`]'s loop along the shared side.
const LOOP_HALF: f64 = 0.02;

/// A flat wall, and one that shares its `y = 0` side and crosses it again
/// in the ellipse `((x − ½)/w)² + ((y − d)/r)² = 1`, `w` [`LOOP_HALF`],
/// `d = ⅔·depth`, `r = ⅓·depth`; both stand on one side of the shared one. The second
/// wall's `y` runs to `8·depth`.
fn with_a_loop(depth: f64) -> [NurbsSurface<f64>; 2] {
    let (d, r, s) = (depth * 2.0 / 3.0, depth / 3.0, 8.0 * depth);
    // z = k·y·(((x − ½)/w)² + ((y − d)/r)² − 1), y = s·v.
    let (k, a2) = (0.25 / (s / r).powi(2), LOOP_HALF * LOOP_HALF);
    let c = height(&[
        ((2, 1), k * s / a2),
        ((1, 1), -k * s / a2),
        ((0, 1), k * s * (0.25 / a2 + (d / r).powi(2) - 1.0)),
        ((0, 2), -2.0 * k * s * s * d / (r * r)),
        ((0, 3), k * s * (s / r).powi(2)),
    ]);
    [
        wall([[0.0; 4]; 3], FULL, (0.0, 1.0)),
        wall(c, FULL, (0.0, s)),
    ]
}

/// **A loop beside a shared side is never cleared**, from half the band's
/// zero edge deep to well past its other edge.
#[test]
fn a_loop_beside_the_side_is_never_cleared() {
    for bands in [0.5, 0.99, 1.01, 9.9, 10.1, 1e2] {
        let [a, b] = with_a_loop(bands * eps());
        let shared = row([(&a, FULL), (&b, FULL)], FULL, 0.0).unwrap();
        let got = read((&a, &b), (vec![shared], Vec::new()));
        assert!(!alone(&got, 1), "{bands}: {got:?}");
    }
}

/// **What a shared side answers for holds no point of a loop beside it**,
/// however deep the loop is, so the rest of the reading meets it.
#[test]
fn a_shared_side_answers_for_no_loop_beside_it() {
    let mut covered = 0;
    for depth in [1e3 * eps(), 1e-3, 0.03, 0.12] {
        let [a, b] = with_a_loop(depth);
        let shared = row([(&a, FULL), (&b, FULL)], FULL, 0.0).unwrap();
        let read = section((&a, &b), (vec![shared], Vec::new())).unwrap();
        // A cover that refuses answers for nothing.
        let Ok(cells) = read.row_cells() else {
            continue;
        };
        covered += 1;
        for k in 0..64 {
            let (sin, cos) = (f64::from(k) * std::f64::consts::TAU / 64.0).sin_cos();
            let (x, y) = (0.5 + LOOP_HALF * cos, depth * (2.0 + sin) / 3.0);
            let at = [x, y, x, y / (8.0 * depth)];
            let held = cells
                .iter()
                .flatten()
                .any(|c| (0..4).all(|i| c.0[i].0 <= at[i] && at[i] <= c.0[i].1));
            assert!(!held, "depth {depth:e}: the cover holds {at:?}");
        }
    }
    assert!(covered > 0, "some depth is covered");
}

/// **Walls folded back on one another are not apart**: both leave the side
/// toward `y > 0` in one tangent plane.
#[test]
fn walls_folded_back_along_the_side_refuse() {
    let a = wall(height(&[((0, 2), 0.1)]), FULL, (0.0, 1.0));
    let b = wall(height(&[((0, 2), 0.4)]), FULL, (0.0, 1.0));
    let shared = row([(&a, FULL), (&b, FULL)], FULL, 0.0).unwrap();
    let got = read((&a, &b), (vec![shared], Vec::new()));
    assert!(got.is_err(), "{got:?}");
}

/// The corner at each chart's `u = 0`, `v = 0`.
const ORIGIN: PairCorner = PairCorner(
    [ChartCorner {
        u: ChartEnd::Low,
        v: ChartEnd::Low,
    }; 2],
);

/// **Two walls that share a corner and nothing else read as that corner**,
/// where the walls run on smoothly through it along `x` and are creased
/// across it, as a wall of one round loft stands to the next wall of the
/// loft stacked on it.
#[test]
fn a_corner_two_walls_share_is_all_they_share() {
    for (seam, slope) in [("creased", 0.5), ("smooth", 0.0)] {
        let a = wall(
            height(&[((2, 0), 0.2), ((0, 2), 0.1)]),
            (0.0, -1.0),
            (0.0, -1.0),
        );
        let b = wall(height(&[((2, 0), 0.2), ((0, 1), slope)]), FULL, (0.0, 1.0));
        let got = read((&a, &b), (Vec::new(), vec![ORIGIN]));
        assert!(alone(&got, 1), "{seam}: {got:?}");
        assert!(
            matches!(&got, Ok(r) if matches!(r.regions[0], PairRegion::Corner { .. })),
            "{seam}: {got:?}"
        );
    }
}

/// **A corner's reading holds to the corners' gap**: the second wall's
/// corner stands `e` inside the first wall along `x` and `y`, so the two
/// faces overlap in a square of side `e`, over which the walls cross. It is
/// the corner to ε and is not cleared past it.
#[test]
fn walls_that_overlap_at_a_corner_clear_to_eps_alone() {
    for (bands, clears) in [(0.3, true), (1.01, false), (9.9, false), (10.1, false)] {
        let e = bands * eps();
        let a = wall([[0.0; 4]; 3], FULL, FULL);
        // z = 0.1·(x² − e²/4), x = e − u: a line across the square.
        let c = height(&[((0, 0), 0.075 * e * e), ((1, 0), -0.2 * e), ((2, 0), 0.1)]);
        let b = wall(c, (e, -1.0), (e, -1.0));
        let got = read((&a, &b), (Vec::new(), vec![ORIGIN]));
        assert_eq!(alone(&got, 1), clears, "{bands}: {got:?}");
    }
}
