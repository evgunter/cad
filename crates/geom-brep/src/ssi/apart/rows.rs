//! The reading's rows: two walls over the `x` axis, or about the origin,
//! whose section is known in closed form.

use geom::NurbsSurface;
use geom_core::interval::certification::Certification as _;
use geom_core::spline::KnotVector;
use geom_core::spline::pieces::binomial_rounded as binomial;
use geom_core::{Band, Interval, Point3, Tol};

use crate::Pcurve;
use crate::ssi::pair::{AdmittedPair, PairReading, PairRegion, PairRow, Section, line_row};
use crate::ssi::{
    BoundaryChart, ChartAxis, ChartCorner, ChartEnd, ChartSide, PairCorner, PairStand, SsiDomain,
    SsiError,
};

fn eps() -> f64 {
    Tol::witness().eps()
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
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
                    z += c * binomial(i, m) / binomial(2, m) * binomial(j, n) / binomial(3, n);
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
    row_at(walls, [0.0; 2], span, y)
}

/// [`row`] on each wall's own side: the first wall's at `v = held[0]`, the
/// second's at `v = held[1]`.
fn row_at(
    walls: [(&NurbsSurface<f64>, (f64, f64)); 2],
    held: [f64; 2],
    span: (f64, f64),
    y: f64,
) -> Option<PairRow> {
    let images = [0, 1].map(|i| {
        let (wall, (x0, l)) = walls[i];
        let at = |x: f64| (x - x0) / l;
        (
            wall,
            Pcurve::iso_row(held[i], (at(span.0), at(span.1)), span),
        )
    });
    line_row(images, span, y, band())
}

/// These rows and corners, and no corner on a side.
fn known(rows: Vec<PairRow>, corners: Vec<PairCorner>) -> AdmittedPair {
    AdmittedPair {
        rows,
        corners,
        ..AdmittedPair::default()
    }
}

fn section<'a>(
    (a, b): (&'a NurbsSurface<f64>, &'a NurbsSurface<f64>),
    known: AdmittedPair,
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
    known: AdmittedPair,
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
            let got = read((x, y), known(vec![shared], Vec::new()));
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
            let got = read((p.0, q.0), known(rows, Vec::new()));
            assert!(alone(&got, spans.len()), "{what} {order}: {got:?}");
        }
    }
}

/// **The side at either end of each chart**: a wall held at its high end is
/// left by a falling coordinate. At a crease and at a smooth seam.
#[test]
fn a_side_at_the_high_end_reads_as_one_at_the_low_end() {
    // The walls `z = slope·|y| + bend·y²` on one side of the `x` axis,
    // `toward` it, with the side at `v = held`.
    let half = |toward: f64, held: f64, slope: f64, bend: f64| {
        if held == 0.0 {
            let c = height(&[((0, 1), slope), ((0, 2), bend)]);
            wall(c, FULL, (0.0, toward))
        } else {
            // |y| = 1 − v.
            let c = height(&[
                ((0, 0), slope + bend),
                ((0, 1), -slope - 2.0 * bend),
                ((0, 2), bend),
            ]);
            wall(c, FULL, (toward, -toward))
        }
    };
    for (seam, slope) in [("crease", 0.6), ("smooth", 0.0)] {
        for held in [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]] {
            let a = half(-1.0, held[0], 0.0, 0.1);
            let b = half(1.0, held[1], slope, -0.3);
            let shared = row_at([(&a, FULL), (&b, FULL)], held, FULL, 0.0).unwrap();
            let got = read((&a, &b), known(vec![shared], Vec::new()));
            assert!(alone(&got, 1), "{seam} {held:?}: {got:?}");
        }
    }
}

/// **The reach holds every solution whose Jacobian is in the box's
/// enclosure**, where the row's direction turns over the box, so that the
/// direction that parts the walls is not square to it, and where the inward
/// columns lean along the row, so that a step across it is a step along it.
/// Each solution is solved for: `d₁c₁ + d₂c₂ + τT = g·e`, `e` a unit
/// vector, for `T` at either end of its turn.
#[test]
fn the_reach_holds_the_solutions_of_a_row_that_turns() {
    let mut nearest = 0.0_f64;
    for turn in [0.0, 0.1, 0.3] {
        for opening in [0.2, 0.8, 1.4] {
            for leans in [[0.0, 0.0], [0.5, 0.5], [0.5, -0.5], [-0.5, -0.5]] {
                let what = format!("turn {turn}, opening {opening}, leans {leans:?}");
                let farthest = farthest_in_reach(turn, opening, leans);
                // The walls all but fold there, and the lean takes the rest.
                let parted = turn < 0.3 || opening < 1.4 || leans == [0.0, 0.0];
                assert_eq!(farthest.is_some(), parted, "{what}");
                let Some(farthest) = farthest else { continue };
                assert!(farthest <= 1.0 + 1e-12, "{what}: {farthest} of the reach");
                nearest = nearest.max(farthest);
            }
        }
    }
    assert!(nearest > 0.9, "the bound is met to {nearest}");
}

/// How far the farthest solution stands as a share of the reach
/// ([`the_reach_holds_the_solutions_of_a_row_that_turns`]): the row's
/// direction within `turn` of the `x` axis, the inward columns `opening`
/// off the `z` axis to either side, each with `lean` along `x`. `None`
/// where there is no reach.
fn farthest_in_reach(turn: f64, opening: f64, leans: [f64; 2]) -> Option<f64> {
    use super::{cross, dot};
    let gap = 1e-9;
    let (s, c) = opening.sin_cos();
    let [c1, c2] = [(leans[0], s), (leans[1], -s)].map(|(lean, s)| {
        let rest = (1.0 - lean * lean).sqrt();
        [lean, s * rest, c * rest]
    });
    let ends = [-turn, turn].map(|t: f64| [t.cos(), 0.0, t.sin()]);
    let j: [[Interval; 4]; 3] = core::array::from_fn(|r| {
        let [p, q] = [ends[0][r], ends[1][r]];
        // `cos` peaks between the two ends.
        let top = if r == 0 { 1.0 } else { p.max(q) };
        [
            Interval::point(if r == 0 { 1.0 } else { 0.0 }),
            Interval::point(c1[r]),
            Interval::from_bounds(p.min(q), top),
            Interval::point(c2[r]),
        ]
    });
    let reach = super::row_reach(j, [(1, true), (3, true)], 2, gap)?;
    let mut farthest = 0.0_f64;
    for t in ends {
        let det = dot(c1, cross(c2, t));
        for (i, k) in (0..=24).flat_map(|i| (0..48).map(move |k| (i, k))) {
            let (sa, ca) = (f64::from(i) * std::f64::consts::PI / 24.0).sin_cos();
            let (sb, cb) = (f64::from(k) * std::f64::consts::PI / 24.0).sin_cos();
            let e = [gap * sa * cb, gap * sa * sb, gap * ca];
            let d1 = dot(e, cross(c2, t)) / det;
            let d2 = dot(c1, cross(e, t)) / det;
            if d1 >= 0.0 && d2 >= 0.0 {
                farthest = farthest.max((d1 + d2) / reach);
            }
        }
    }
    Some(farthest)
}

/// **The cover of a side reaches the row's end**, where the row's span is
/// one whose length, added to its start, rounds short of its end.
#[test]
fn a_sides_cover_reaches_the_rows_end() {
    let a = wall(height(&[((0, 2), 0.1)]), FULL, (0.0, -1.0));
    let b = wall(height(&[((0, 2), -0.3)]), FULL, (0.0, 1.0));
    let end = 0.798_854_676_142_682_6;
    let starts: Vec<f64> = (1..400)
        .map(|i| f64::from(i) / 1000.0)
        .filter(|t0| t0 + (end - t0) < end)
        .take(3)
        .collect();
    assert_eq!(starts.len(), 3, "spans that round short");
    for t0 in starts {
        let shared = row([(&a, FULL), (&b, FULL)], (t0, end), 0.0).unwrap();
        let section = section((&a, &b), known(vec![shared], Vec::new())).unwrap();
        let cells = section.row_cells().unwrap();
        let reach = cells.iter().flatten().map(|c| c.0[0].1);
        assert!(reach.fold(0.0, f64::max) >= end, "from {t0}");
    }
}

/// **A row that ends short of its side to ε covers to the side's end, and is
/// charged what it is short**, at either end and at both: the sides overlap by
/// `gap`, and the row ends `short` before both do. The two together clear to ε, and a row short past
/// ε leaves the rest unread.
#[test]
fn a_row_that_ends_short_is_charged_what_it_is_short() {
    for (gap, short, clears) in [
        (0.0, 0.9, true),
        (0.5, 0.4, true),
        (0.7, 0.0, true),
        (0.7, 0.7, false),
        (0.0, 1.01, false),
    ] {
        let (e, d) = (gap * eps(), short * eps());
        let a = wall(height(&[((0, 2), 0.1)]), FULL, (0.0, -1.0));
        let b = wall(height(&[((0, 2), -0.3)]), FULL, (-e, 1.0));
        // Short at the end, at the start and at both, and as two rows that
        // meet at one point, each short at its far end.
        let whole = [(0.0, 1.0 - d), (d, 1.0), (d, 1.0 - d)].map(|s| vec![s]);
        let two = vec![(d, 0.6), (0.6, 1.0 - d)];
        for spans in whole.into_iter().chain([two]) {
            for (order, x, y) in [("ab", &a, &b), ("ba", &b, &a)] {
                let rows: Vec<_> = spans
                    .iter()
                    .map(|&s| row([(x, FULL), (y, FULL)], s, -0.5 * e).unwrap())
                    .collect();
                let got = read((x, y), known(rows, Vec::new()));
                let all = alone(&got, spans.len());
                assert_eq!(all, clears, "{gap} {short} {spans:?} {order}: {got:?}");
            }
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
    let got = read((&a, &b), known(vec![shared], Vec::new()));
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
        let got = read((&a, &b), known(vec![shared], Vec::new()));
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
        let got = read((&a, &b), known(vec![shared], Vec::new()));
        assert!(!alone(&got, 1), "{bands}: {got:?}");
    }
}

/// **What a shared side answers for holds no point of a loop beside it**,
/// however deep the loop is, so the rest of the reading meets it.
#[test]
fn a_shared_side_answers_for_no_loop_beside_it() {
    for depth in [1e3 * eps(), 1e-3, 0.03, 0.12] {
        let [a, b] = with_a_loop(depth);
        let shared = row([(&a, FULL), (&b, FULL)], FULL, 0.0).unwrap();
        let read = section((&a, &b), known(vec![shared], Vec::new())).unwrap();
        let cells = read.row_cells().expect("each depth is covered");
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
}

/// **A loop that the cover holds a part of is never cleared**: the second
/// wall meets the first, a plane, in a loop whose near side runs a few ε
/// from the shared side, in the cover, and whose far side is a tenth of
/// the wall away.
#[test]
fn a_loop_partly_beside_the_side_is_never_cleared() {
    // z = k(y² − D(x)·y + δ), D(x) = 0.1·(1 − ((2x − 1)/0.8)²): the near
    // side stands at y ≈ δ/D(x), the far one at y ≈ D(x), and they close
    // where D(x)² = 4δ.
    let (k, far, a2, off) = (0.5, 0.1, 0.64, eps());
    let c = height(&[
        ((0, 0), k * off),
        ((0, 1), -k * far * (1.0 - 1.0 / a2)),
        ((1, 1), -4.0 * k * far / a2),
        ((2, 1), 4.0 * k * far / a2),
        ((0, 2), k),
    ]);
    let (a, b) = (wall([[0.0; 4]; 3], FULL, FULL), wall(c, FULL, FULL));
    let part = (0.35, 0.65);
    let shared = |span| row([(&a, FULL), (&b, FULL)], span, 0.0).unwrap();
    let cells = section((&a, &b), known(vec![shared(part)], Vec::new()))
        .unwrap()
        .row_cells()
        .expect("the walls cross along this part");
    let root = (far * far - 4.0 * off).sqrt();
    let held = |y: f64| {
        let at = [0.5, y, 0.5, y];
        cells
            .iter()
            .flatten()
            .any(|c| (0..4).all(|i| c.0[i].0 <= at[i] && at[i] <= c.0[i].1))
    };
    assert!(
        held(2.0 * off / (far + root)),
        "the near side is in the cover"
    );
    assert!(!held(0.5 * (far + root)), "the far side is not");
    for span in [part, FULL] {
        let got = read((&a, &b), known(vec![shared(span)], Vec::new()));
        assert!(!alone(&got, 1), "{span:?}: {got:?}");
    }
}

/// **Walls that swing through one another about the side refuse as
/// tangent there**: both leave it toward `y > 0`, and the angle between
/// them changes sign at the middle.
#[test]
fn walls_that_swing_through_one_another_are_tangent_at_the_side() {
    let a = wall([[0.0; 4]; 3], FULL, FULL);
    let b = wall(height(&[((0, 1), -0.35), ((1, 1), 0.7)]), FULL, FULL);
    let shared = row([(&a, FULL), (&b, FULL)], FULL, 0.0).unwrap();
    let got = read((&a, &b), known(vec![shared], Vec::new()));
    assert!(matches!(got, Err(SsiError::PairRowTangent)), "{got:?}");
}

/// **Walls folded back on one another are not apart**: both leave the side
/// toward `y > 0` in one tangent plane.
#[test]
fn walls_folded_back_along_the_side_refuse() {
    let a = wall(height(&[((0, 2), 0.1)]), FULL, (0.0, 1.0));
    let b = wall(height(&[((0, 2), 0.4)]), FULL, (0.0, 1.0));
    let shared = row([(&a, FULL), (&b, FULL)], FULL, 0.0).unwrap();
    let got = read((&a, &b), known(vec![shared], Vec::new()));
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
        let got = read((&a, &b), known(Vec::new(), vec![ORIGIN]));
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
        let got = read((&a, &b), known(Vec::new(), vec![ORIGIN]));
        assert_eq!(alone(&got, 1), clears, "{bands}: {got:?}");
    }
}

/// These corners, as a cut left them: no vertex stands there.
fn cut(corners: Vec<PairCorner>) -> AdmittedPair {
    AdmittedPair {
        cut_corners: corners,
        ..AdmittedPair::default()
    }
}

/// **A cut corner reads as a shared one does, and one that does not read is
/// as one not handed in**: walls that part at the corner have it alone in
/// common, and walls folded back on one another there refuse as they do with
/// nothing handed in.
#[test]
fn a_cut_corner_is_read_or_left_to_the_walk() {
    let a = wall(
        height(&[((2, 0), 0.2), ((0, 2), 0.1)]),
        (0.0, -1.0),
        (0.0, -1.0),
    );
    let b = wall(height(&[((2, 0), 0.2), ((0, 1), 0.5)]), FULL, (0.0, 1.0));
    let got = read((&a, &b), cut(vec![ORIGIN]));
    assert!(alone(&got, 1), "{got:?}");
    let flat = wall([[0.0; 4]; 3], FULL, FULL);
    let folded = wall(height(&[((2, 0), 0.1), ((0, 2), 0.1)]), FULL, FULL);
    let handed = read((&flat, &folded), cut(vec![ORIGIN]));
    let bare = read((&flat, &folded), AdmittedPair::default());
    assert!(bare.is_err(), "{bare:?}");
    assert_eq!(format!("{handed:?}"), format!("{bare:?}"));
}

/// **Walls that share a corner and meet again in a loop are not cleared by
/// the corner**, however near it the loop stands. The second wall rises off
/// the first from the corner, by `y((y − c)² + (x − c)²/2 − 0.14c²) + 0.028c²x`:
/// it is over it along all four sides, and under it about `(c, c)`.
#[test]
fn a_cut_corner_answers_for_no_loop_beside_it() {
    let flat = wall([[0.0; 4]; 3], FULL, FULL);
    for c in [0.6, 0.1, 0.01] {
        let cc = c * c;
        let dips = wall(
            height(&[
                ((0, 3), 1.0),
                ((0, 2), -2.0 * c),
                ((0, 1), 1.36 * cc),
                ((1, 1), -c),
                ((2, 1), 0.5),
                ((1, 0), 0.028 * cc),
            ]),
            FULL,
            FULL,
        );
        for pair in [(&flat, &dips), (&dips, &flat)] {
            let got = read(pair, cut(vec![ORIGIN]));
            assert!(!alone(&got, 1), "{c}: {got:?}");
        }
    }
}

/// The wall that runs along the curve `profile` over `u` and, `along` from it
/// at `v = 1`, along that curve scaled by `r`.
fn ruled(profile: [(f64, f64); 4], r: f64, along: f64) -> NurbsSurface<f64> {
    let cubic = KnotVector::clamped([[0.0; 4], [1.0; 4]].concat(), 3).unwrap();
    let line = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let at = |(x, y): (f64, f64)| [Point3::new(x, y, 0.0), Point3::new(r * x, r * y, along)];
    let control = profile.into_iter().flat_map(at).collect();
    NurbsSurface::new(cubic, line, control, vec![1.0; 8]).unwrap()
}

/// **Two corners of a chart at one point are two cells, and each answers
/// for its own**: on a closed wall whose seam ends at the point both read. A
/// wall whose whole side is collapsed on the point has no direction along
/// that side, so neither reads, and the pair refuses as with nothing handed
/// in.
#[test]
fn two_corners_at_one_point_are_read_apart() {
    let a = {
        let corner = |x, z| Point3::new(x, 0.0, z);
        let line = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = vec![
            corner(0.0, 0.0),
            corner(0.0, -1.0),
            corner(-1.0, 0.0),
            corner(-1.0, -1.0),
        ];
        NurbsSurface::new(line.clone(), line, control, vec![1.0; 4]).unwrap()
    };
    let end = |u| {
        PairCorner([
            ORIGIN.0[0],
            ChartCorner {
                u,
                v: ChartEnd::Low,
            },
        ])
    };
    let both = vec![end(ChartEnd::Low), end(ChartEnd::High)];
    let closed = ruled([(0.0, 0.0), (1.0, 0.8), (1.0, -0.8), (0.0, 0.0)], 1.0, 1.0);
    let got = read((&a, &closed), cut(both.clone()));
    assert!(alone(&got, 2), "{got:?}");
    let collapsed = {
        let cone = ruled([(0.5, 0.5), (0.8, 0.2), (0.8, -0.2), (0.5, -0.5)], 0.0, 1.0);
        let (nu, nv) = cone.control_counts();
        let turned = |i: usize, j: usize| {
            let p = cone.control()[i * nv + (nv - 1 - j)];
            Point3::new(p.x, p.y, 1.0 - p.z)
        };
        let control = (0..nu).flat_map(|i| (0..nv).map(move |j| (i, j)));
        let control = control.map(|(i, j)| turned(i, j)).collect();
        let (ku, kv) = (cone.knot_values_u().clone(), cone.knot_values_v().clone());
        NurbsSurface::new(ku, kv, control, cone.weights().to_vec()).unwrap()
    };
    let handed = read((&a, &collapsed), cut(both));
    let bare = read((&a, &collapsed), AdmittedPair::default());
    assert!(bare.is_err(), "{bare:?}");
    assert_eq!(format!("{handed:?}"), format!("{bare:?}"));
}

/// `b`'s corner at `u = 0`, `v = 0` standing on `a`'s `v = 0` side at `at`,
/// in the order `(a, b)` and, `turned`, `(b, a)`.
fn stand(at: f64, turned: bool) -> AdmittedPair {
    let of = if turned {
        BoundaryChart::First
    } else {
        BoundaryChart::Second
    };
    AdmittedPair {
        stands: vec![PairStand {
            of,
            corner: ORIGIN.0[0],
            side: ChartSide {
                fixed: ChartAxis::V,
                end: ChartEnd::Low,
            },
            at,
        }],
        ..AdmittedPair::default()
    }
}

/// `a` toward `y < 0` with its side on the `x` axis, and `b` toward `y > 0`
/// with its corner at `(0.4, y₀, 0)`, rising off the axis as `z(u)`.
fn standing(z: &[((usize, usize), f64)], y0: f64) -> [NurbsSurface<f64>; 2] {
    [
        wall(height(&[((0, 2), 0.1)]), FULL, (0.0, -1.0)),
        wall(height(z), (0.4, 0.3), (y0, 1.0)),
    ]
}

/// **A corner that stands inside a side of the other wall is all the two
/// share**, in either order, and is listed as itself.
#[test]
fn a_corner_that_stands_on_a_side_is_all_they_share() {
    let [a, b] = standing(&[((1, 0), 0.5), ((0, 1), 0.3)], 0.0);
    for (turned, x, y) in [(false, &a, &b), (true, &b, &a)] {
        let got = read((x, y), stand(0.4, turned));
        assert!(alone(&got, 1), "{turned}: {got:?}");
        assert!(
            matches!(&got, Ok(r) if matches!(r.regions[0], PairRegion::Stand(_))),
            "{turned}: {got:?}"
        );
    }
}

/// **A side that is a column of its chart reads as one that is a row**: the
/// corner that stands on it is all the two walls share, and one said to stand
/// elsewhere along it, where the walls are apart, is not set aside.
#[test]
fn a_corner_that_stands_on_a_column_is_all_they_share() {
    let [a, b] = standing(&[((1, 0), 0.5), ((0, 1), 0.3)], 0.0);
    let a = transposed(&a);
    for (turned, x, y) in [(false, &a, &b), (true, &b, &a)] {
        let on = |at: f64| {
            let mut known = stand(at, turned);
            known.stands[0].side.fixed = ChartAxis::U;
            read((x, y), known)
        };
        let got = on(0.4);
        assert!(alone(&got, 1), "{turned}: {got:?}");
        let got = on(0.6);
        assert!(!alone(&got, 1), "{turned}: {got:?}");
    }
}

/// `net` with its two axes exchanged.
fn transposed(net: &NurbsSurface<f64>) -> NurbsSurface<f64> {
    let (nu, nv) = net.control_counts();
    let order: Vec<usize> = (0..nv)
        .flat_map(|iv| (0..nu).map(move |iu| iu * nv + iv))
        .collect();
    NurbsSurface::new(
        net.knot_values_v().clone(),
        net.knot_values_u().clone(),
        order.iter().map(|&i| net.control()[i]).collect(),
        order.iter().map(|&i| net.weights()[i]).collect(),
    )
    .unwrap()
}

/// **A corner at the side's own end is no corner inside it**: one of its two
/// cells has no width, so neither is set aside.
#[test]
fn a_corner_at_the_sides_end_is_no_stand() {
    let a = wall(height(&[((0, 2), 0.1)]), FULL, (0.0, -1.0));
    let b = wall(
        height(&[((1, 0), 0.5), ((0, 1), 0.3)]),
        (0.0, 0.3),
        (0.0, 1.0),
    );
    for (turned, x, y) in [(false, &a, &b), (true, &b, &a)] {
        let got = read((x, y), stand(0.0, turned));
        assert!(!alone(&got, 1), "{turned}: {got:?}");
        let shared = read((x, y), known(Vec::new(), vec![ORIGIN]));
        assert!(alone(&shared, 1), "{turned}: {shared:?}");
    }
}

/// **A corner on a side ends the section on the corner's two sides of its own
/// wall and on the one side of the other**, in the order the pair is asked of.
#[test]
fn a_corner_on_a_side_reaches_each_walls_own_sides() {
    use crate::pair_section::{ChartReach, ComponentShape, Components};
    let walls = standing(&[((1, 0), 0.5), ((0, 1), 0.3)], 0.0)
        .map(|w| geom::Surface::Nurbs(std::sync::Arc::new(w)));
    let [a, b] = &walls;
    for (turned, x, y) in [(false, a, b), (true, b, a)] {
        let stands = stand(0.4, turned).stands;
        let (corner, side) = (
            ChartReach::corner(stands[0].corner),
            ChartReach::side(stands[0].side),
        );
        let given = crate::KnownPair {
            stands,
            ..crate::KnownPair::default()
        };
        let section =
            crate::spline_pair_section(x, y, given, Some(crate::SsiLane::marched()), band())
                .expect("the pair reads");
        let Components::Counted(parts) = section.components() else {
            panic!("{turned}: {section:?}");
        };
        let rims: Vec<_> = parts
            .iter()
            .map(|c| match c.shape {
                ComponentShape::Open { ends } => ends.rims,
                ComponentShape::Loop | ComponentShape::Point => panic!("{turned}: {c:?}"),
            })
            .collect();
        let want = if turned {
            [corner, side]
        } else {
            [side, corner]
        };
        assert_eq!(rims, [want], "{turned}");
    }
}

/// **Walls that meet again along the side are not cleared by the corner that
/// stands on it**: `b`'s own side returns to the `x` axis at `u = 1/2`.
#[test]
fn walls_that_meet_again_past_a_standing_corner_are_not_cleared() {
    let [a, b] = standing(&[((1, 0), 0.5), ((2, 0), -1.0), ((0, 1), 0.3)], 0.0);
    for (turned, x, y) in [(false, &a, &b), (true, &b, &a)] {
        let got = read((x, y), stand(0.4, turned));
        assert!(!alone(&got, 1), "{turned}: {got:?}");
    }
}

/// **What the corner stands off the side is charged**: `b` starts `e` inside
/// `a` across the side, or the place it is read at is `e` along from it. The
/// corner is the section to ε, and is not cleared past it.
#[test]
fn a_corner_off_the_side_clears_to_eps_alone() {
    let z = [((1, 0), 0.5), ((0, 1), 0.3)];
    for (bands, clears) in [(0.3, true), (1.01, false), (9.9, false)] {
        let e = bands * eps();
        for (what, y0, at) in [("across", -e, 0.4), ("along", 0.0, 0.4 + e)] {
            let [a, b] = standing(&z, y0);
            for (turned, x, y) in [(false, &a, &b), (true, &b, &a)] {
                let got = read((x, y), stand(at, turned));
                assert_eq!(alone(&got, 1), clears, "{what} {bands} {turned}: {got:?}");
            }
        }
    }
}

/// **A sliver of overlap at a corner that stands on a side is that corner**: the
/// walls cross over a segment shorter than ε there, from one of the corner's
/// sides to the other wall's, and no branch is listed for it.
#[test]
fn a_sliver_at_a_standing_corner_is_the_corner() {
    for bands in [0.1, 0.3] {
        let e = bands * eps();
        let [a, b] = standing(&[((0, 0), -0.15 * e), ((1, 0), 0.5), ((0, 1), 0.3)], -e);
        for (turned, x, y) in [(false, &a, &b), (true, &b, &a)] {
            let got = read((x, y), stand(0.4, turned));
            assert!(alone(&got, 1), "{bands} {turned}: {got:?}");
        }
    }
}

mod meets;
