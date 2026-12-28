//! **The fourth confirming read's rows on PR 9698** (head `04203a1f66`):
//! the far-side fix over domains of the reviewer's own, and the strip
//! form read through the tiling beside a collapsed side.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{ChartSideUnread, Node, Piece, Rect};
use geom::NurbsSurface;
use geom_core::spline::KnotVector;
use geom_core::{Point3, Sign};

fn node(u: f64, v: f64) -> Node<f64> {
    [u, v, 1.0]
}

fn seg(a: [f64; 2], b: [f64; 2]) -> Piece<f64> {
    Piece::segment(node(a[0], a[1]), node(b[0], b[1]))
}

fn quad(a: [f64; 2], m: [f64; 2], b: [f64; 2]) -> Piece<f64> {
    Piece {
        net: vec![node(a[0], a[1]), node(m[0], m[1]), node(b[0], b[1])],
    }
}

fn reversed(chain: Vec<Piece<f64>>) -> Vec<Piece<f64>> {
    chain.into_iter().rev().map(Piece::reversed).collect()
}

fn transposed(chain: &[Piece<f64>]) -> Vec<Piece<f64>> {
    chain
        .iter()
        .map(|p| Piece {
            net: p.net.iter().map(|&[x, y, w]| [y, x, w]).collect(),
        })
        .collect()
}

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

/// The honest top's side, and whether its flipped copy is named.
fn dome_read(u: (f64, f64), v: (f64, f64)) -> (Result<Sign, ChartSideUnread>, bool) {
    use crate::validate::ValidationError;
    let tol = geom_core::Tol::witness();
    let Ok((body, top)) = std::panic::catch_unwind(|| cube_topped_on(u, v)) else {
        // The fixture does not build the cube on this domain.
        return (Err(ChartSideUnread::NotSpline), false);
    };
    let side = super::chart_side(&body, top, geom_core::Band::linear(tol).unwrap());
    let flipped = body.flipped_face_sense_for_tests(top, tol).unwrap();
    let named = crate::validate_geometric(&flipped, tol)
        .err()
        .into_iter()
        .flatten()
        .any(|e| matches!(e, ValidationError::CurvedSenseInverted { face } if face == top));
    (side, named)
}

/// The reviewer's domains: far from zero on one side only, ending at
/// zero, wholly negative, short and far from zero.
const DOMAINS: [(f64, f64); 16] = [
    (0.37, 10_000.13),
    (-0.21, 730_000.7),
    (-100_000.3, 0.73),
    (-9_100.0, 0.07),
    (-3.7, 0.0),
    (0.0, 2.3),
    (-0.63, 0.0),
    (-0.1, 0.0),
    (-5.3, -2.1),
    (-9.99, -9.98),
    (1e6, 1e6 + 1e-3),
    (-1e6 - 1e-3, -1e6),
    (3.3e7, 3.3e7 + 0.01),
    (0.1, 0.7),
    (-2.45, -0.63),
    (-1.83, 1.32),
];

/// **A dome reads its side and its flip is named on every domain of the
/// reviewer's**, each one on `u` with `[0, 1]`, itself, and its reverse
/// order's partner on `v`, either way round.
///
/// The cube fixture does not mint 15 of the 64 (those with a channel
/// short and far from zero): they are skipped here and read through
/// stated chains by `a_held_dome_loop_reads_its_side_on_short_far_domains`.
///
/// *Red under* the third pass's defect put back (the box moved back to
/// the chart's coordinates to meet its tiles), measured at `04203a1f66`.
#[test]
fn a_dome_reads_its_side_over_the_reviewers_domains() {
    let mut bad = Vec::new();
    let mut unbuilt = Vec::new();
    let mut n = 0;
    for (i, &d) in DOMAINS.iter().enumerate() {
        let other = DOMAINS[(i + 7) % DOMAINS.len()];
        for (u, v) in [(d, (0.0, 1.0)), ((0.0, 1.0), d), (d, d), (d, other)] {
            n += 1;
            let read = dome_read(u, v);
            if read == (Err(ChartSideUnread::NotSpline), false) {
                unbuilt.push((u, v));
            } else if read != (Ok(Sign::Positive), true) {
                bad.push((u, v, read));
            }
        }
    }
    println!(
        "{n} domains, {} unbuilt by the fixture: {unbuilt:?}",
        unbuilt.len()
    );
    assert!(bad.is_empty(), "{} of {n} domains: {bad:?}", bad.len());
}

/// **A dome reads its side over seeded two-decimal domains in
/// `[−10, 10]`, each channel its own.** 300 domains, seed 9698.
///
/// *Red under* the third pass's defect put back: 87 of 300, measured at
/// `04203a1f66`.
#[test]
fn a_dome_reads_its_side_over_seeded_two_decimal_domains() {
    let mut state: u64 = 9698;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        // A two-decimal number in [-10, 10].
        let k = i64::try_from((state >> 33) % 2001).unwrap() - 1000;
        k as f64 / 100.0
    };
    let mut domain = || loop {
        let (a, b) = (next(), next());
        if a < b {
            return (a, b);
        }
        if b < a {
            return (b, a);
        }
    };
    let mut bad = Vec::new();
    for _ in 0..300 {
        let (u, v) = (domain(), domain());
        let read = dome_read(u, v);
        if read != (Ok(Sign::Positive), true) {
            bad.push((u, v, read));
        }
    }
    assert!(bad.is_empty(), "{} of 300: {bad:?}", bad.len());
}

/// The decagonal pyramid of height one closed along `u` with period `p`
/// from `u0` (ten linear cells), its `v = 0` side the apex; with `swap`,
/// its channels swapped (closed along `v`, its `u = 0` side the apex).
fn pyramid_on(u0: f64, p: f64, swap: bool) -> NurbsSurface<f64> {
    let corner = |i: usize| {
        let a = core::f64::consts::TAU * (i % 10) as f64 / 10.0;
        [a.cos(), a.sin()]
    };
    let at = |i: usize, j: usize| {
        if j == 0 {
            Point3::new(0.0, 0.0, 1.0)
        } else {
            let [x, y] = corner(i);
            Point3::new(x, y, 0.0)
        }
    };
    let mut ku = vec![u0; 2];
    ku.extend((1..10).map(|i| u0 + p * f64::from(i) / 10.0));
    ku.extend([u0 + p; 2]);
    let round = KnotVector::clamped(ku, 1).unwrap();
    let up = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    if swap {
        let control = (0..2)
            .flat_map(|j| (0..=10).map(move |i| at(i, j)))
            .collect();
        NurbsSurface::new(up, round, control, vec![1.0; 22]).unwrap()
    } else {
        let control = (0..=10)
            .flat_map(|i| (0..2).map(move |j| at(i, j)))
            .collect();
        NurbsSurface::new(round, up, control, vec![1.0; 22]).unwrap()
    }
}

fn pyramid(u0: f64, p: f64) -> NurbsSurface<f64> {
    pyramid_on(u0, p, false)
}

fn pyramid_along_v(v0: f64, p: f64) -> NurbsSurface<f64> {
    pyramid_on(v0, p, true)
}

fn read_strip(
    s: &NurbsSurface<f64>,
    chain: Vec<Piece<f64>>,
    periods: [Option<f64>; 2],
    along: super::Channel,
    band: geom_core::Band,
) -> Result<Sign, ChartSideUnread> {
    let cells = super::bezier_cells(s).unwrap();
    let window = super::Trim::reach_of(&chain).unwrap();
    let anchor = match along {
        super::Channel::U => geom_core::mid_param(window.v.0, window.v.1),
        super::Channel::V => geom_core::mid_param(window.u.0, window.u.1),
    };
    super::chart_winding_by(
        chain,
        super::Tiling::of(&cells, window, periods).unwrap(),
        band,
        super::AreaForm::Strip { along, anchor },
    )
}

fn witness() -> geom_core::Band {
    geom_core::Band::linear(geom_core::Tol::witness()).unwrap()
}

/// A band of the pyramid closed along `u` from `u0` with period `p`: its
/// floor dips through a curved piece toward the apex (to `v ≈ 0.02`),
/// and touches it at a kink; its roof at `0.9` starts `0.7·p` in and runs
/// back a period.
fn dipping_band(u0: f64, p: f64) -> Vec<Piece<f64>> {
    let at = |t: f64| u0 + p * t;
    vec![
        quad([at(0.0), 0.15], [at(0.25), -0.11], [at(0.5), 0.15]),
        seg([at(0.5), 0.15], [at(0.7), 0.0]),
        seg([at(0.7), 0.0], [at(1.0), 0.15]),
        seg([at(0.7), 0.9], [at(-0.3), 0.9]),
    ]
}

/// **A wound band whose floor dips toward the apex reads its side
/// through the tiles**, on periods `1`, `2.5` and `0.37` from starts
/// `0`, `3` and `−7.1`, and transposed into a chart closed along `v`.
///
/// The roof starts `0.7·p` in, so the window runs a period past the
/// domain's start and is tiled through the period.
///
/// *Red under* the strip sum skipped (measured at `04203a1f66`).
#[test]
fn a_band_dipping_to_the_apex_reads_its_side_on_any_period() {
    use super::Channel::{U, V};
    let mut out = Vec::new();
    for (u0, p) in [(0.0, 1.0), (3.0, 2.5), (-7.1, 0.37)] {
        let band = dipping_band(u0, p);
        let su = pyramid(u0, p);
        let sv = pyramid_along_v(u0, p);
        for (name, s, chain, periods, along, want) in [
            ("u", &su, band.clone(), [Some(p), None], U, Sign::Positive),
            (
                "u rev",
                &su,
                reversed(band.clone()),
                [Some(p), None],
                U,
                Sign::Negative,
            ),
            (
                "v",
                &sv,
                transposed(&band),
                [None, Some(p)],
                V,
                Sign::Negative,
            ),
            (
                "v rev",
                &sv,
                transposed(&reversed(band.clone())),
                [None, Some(p)],
                V,
                Sign::Positive,
            ),
        ] {
            let read = read_strip(s, chain, periods, along, witness());
            if read != Ok(want) {
                out.push(format!("({u0}, {p}) {name}: {read:?}, want {want:?}"));
            }
        }
    }
    assert!(out.is_empty(), "{out:#?}");
}

/// **The strip form reads no side past the band's true mean width.** A
/// straight band `v ∈ [a, b]` of the pyramid, period `p`: its metric area
/// is `(b² − a²)/2 · Σ|e_i × (c_i − apex)|` and its rims `(a + b)` times
/// the decagon's perimeter. At a band 1% past `2·A_m/P_m` the reading
/// names no side; at a hundredth of it, it reads `Positive`.
///
/// *Red under* the strip sum skipped (measured at `04203a1f66`: the low
/// band reads no side).
#[test]
fn a_wound_band_reads_no_side_past_its_true_width() {
    use super::Channel::U;
    let corner = |i: usize| {
        let a = core::f64::consts::TAU * (i % 10) as f64 / 10.0;
        [a.cos(), a.sin(), 0.0]
    };
    let apex = [0.0, 0.0, 1.0];
    let (mut twice_tri, mut perim) = (0.0, 0.0);
    for i in 0..10 {
        let (c, d) = (corner(i), corner(i + 1));
        let e = [d[0] - c[0], d[1] - c[1], d[2] - c[2]];
        let r = [c[0] - apex[0], c[1] - apex[1], c[2] - apex[2]];
        let x = [
            e[1] * r[2] - e[2] * r[1],
            e[2] * r[0] - e[0] * r[2],
            e[0] * r[1] - e[1] * r[0],
        ];
        twice_tri += (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
        perim += (e[0] * e[0] + e[1] * e[1]).sqrt();
    }
    let mut out = Vec::new();
    for (u0, p) in [(0.0, 1.0), (3.0, 2.5), (-7.1, 0.37)] {
        let s = pyramid(u0, p);
        for (a, b) in [(0.0, 1.0), (0.05, 0.6), (0.4, 0.45)] {
            let area = 0.5 * (b * b - a * a) * twice_tri;
            let length = (a + b) * perim;
            let truth = 2.0 * area / length;
            let chain = || vec![seg([u0, a], [u0 + p, a]), seg([u0 + p, b], [u0, b])];
            let past = read_strip(
                &s,
                chain(),
                [Some(p), None],
                U,
                geom_core::Band::new(truth * 1.01, truth * 1.02).unwrap(),
            );
            if matches!(past, Ok(Sign::Positive | Sign::Negative)) {
                out.push(format!("({u0}, {p}) [{a}, {b}] past {truth}: {past:?}"));
            }
            let low = read_strip(
                &s,
                chain(),
                [Some(p), None],
                U,
                geom_core::Band::new(truth * 0.01, truth * 0.011).unwrap(),
            );
            if low != Ok(Sign::Positive) {
                out.push(format!("({u0}, {p}) [{a}, {b}] low {truth}: {low:?}"));
            }
        }
    }
    assert!(out.is_empty(), "{out:#?}");
}

/// **Measure: how many weighted far sides read no side** (the filed
/// `a-rational-far-side-piece-reads-past-an-open-channels-domain`):
/// seeded two-decimal domains in `[−10, 10]` (one both ways) and middle
/// weights in `[0.3, 3]`, the far side `u = to` a rational quadratic, the
/// loop round the whole dome held about the domain's start. Prints its
/// counts; asserts only that every honest read that names a side names
/// `Positive`.
#[test]
#[ignore = "a measurement (about a minute unoptimised); it asserts only that no read names a \
            wrong side, which the far-side rows hold. Run: cargo nextest run -p topo \
            --run-ignored only -E 'test(=spline_trim::csl4_rows::measure_rational_far_sides)' \
            --no-capture"]
fn measure_rational_far_sides() {
    let mut state: u64 = 4242;
    let mut next = |m: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % m
    };
    let (mut none_w, mut none_1, mut wrong) = (0, 0, 0);
    let mut kinds = std::collections::BTreeMap::new();
    for _ in 0..400 {
        let (a, b) = loop {
            let a = (i64::try_from(next(2001)).unwrap() - 1000) as f64 / 100.0;
            let b = (i64::try_from(next(2001)).unwrap() - 1000) as f64 / 100.0;
            if a < b {
                break (a, b);
            }
        };
        let w = 0.3 + 2.7 * (next(1000) as f64 / 999.0);
        for (weight, count) in [(w, &mut none_w), (1.0, &mut none_1)] {
            let knots = KnotVector::clamped(vec![a, a, a, b, b, b], 2).unwrap();
            let control: Vec<_> = [0.0, 0.5, 1.0]
                .iter()
                .flat_map(|&x| {
                    [0.0, 0.5, 1.0]
                        .map(move |y| Point3::new(x, y, 1.0 + 6.4 * x * (1.0 - x) * y * (1.0 - y)))
                })
                .collect();
            let s = NurbsSurface::new(knots.clone(), knots, control, vec![1.0; 9]).unwrap();
            let cells = super::bezier_cells(&s).unwrap();
            let span = b - a;
            let mut chain = vec![
                seg([0.0, 0.0], [span, 0.0]),
                seg([span, 0.0], [span, span]),
                seg([span, span], [0.0, span]),
                seg([0.0, span], [0.0, 0.0]),
            ];
            chain[1] = Piece {
                net: vec![
                    [span, 0.0, 1.0],
                    [span * weight, span / 2.0 * weight, weight],
                    [span, span, 1.0],
                ],
            };
            let tiling = super::Tiling::of(
                &cells,
                Rect {
                    u: (a, b),
                    v: (a, b),
                },
                [None, None],
            )
            .unwrap()
            .held_about([(a, a), (a, a)]);
            let read = super::chart_winding_by(chain, tiling, witness(), super::AreaForm::Green);
            match read {
                Ok(Sign::Positive) => {}
                Ok(_) => wrong += 1,
                Err(e) => {
                    *count += 1;
                    *kinds.entry(format!("{e:?}")).or_insert(0) += 1;
                }
            }
        }
    }
    println!(
        "rational far sides: no side {none_w}/400 weighted, {none_1}/400 at weight 1; {kinds:?}"
    );
    assert_eq!(wrong, 0);
}

/// **A dome's whole loop, held about its domain's start, reads its side
/// on domains the cube fixture does not mint**: short and far from zero
/// (`[1e6, 1e6 + 1e-3]`, its negative, `[3.3e7, 3.3e7 + 0.01]`), far on
/// one side only, ending at zero, each channel its own. The loop's far
/// sides lie at the held span `to − from` as `f64` rounds it, as a lift
/// holds them; run the other way it reads `Negative`.
///
/// *Red under* the third pass's defect put back (the box moved back to
/// the chart's coordinates to meet its tiles): 8 of 66, measured at
/// `04203a1f66`.
#[test]
fn a_held_dome_loop_reads_its_side_on_short_far_domains() {
    let domains = [
        (1e6, 1e6 + 1e-3),
        (-1e6 - 1e-3, -1e6),
        (3.3e7, 3.3e7 + 0.01),
        (0.37, 10_000.13),
        (-100_000.3, 0.73),
        (-9_100.0, 0.07),
        (-3.7, 0.0),
        (-0.1, 0.0),
        (-9.99, -9.98),
        (-2.45, -0.63),
        (0.1, 0.7),
    ];
    let mut out = Vec::new();
    for (i, &u) in domains.iter().enumerate() {
        for v in [u, domains[(i + 3) % domains.len()], (0.0, 1.0)] {
            let knots =
                |(a, b): (f64, f64)| KnotVector::clamped(vec![a, a, a, b, b, b], 2).unwrap();
            let control: Vec<_> = [0.0, 0.5, 1.0]
                .iter()
                .flat_map(|&x| {
                    [0.0, 0.5, 1.0]
                        .map(move |y| Point3::new(x, y, 1.0 + 6.4 * x * (1.0 - x) * y * (1.0 - y)))
                })
                .collect();
            let s = NurbsSurface::new(knots(u), knots(v), control, vec![1.0; 9]).unwrap();
            let cells = super::bezier_cells(&s).unwrap();
            let (su, sv) = (u.1 - u.0, v.1 - v.0);
            let square = || {
                vec![
                    seg([0.0, 0.0], [su, 0.0]),
                    seg([su, 0.0], [su, sv]),
                    seg([su, sv], [0.0, sv]),
                    seg([0.0, sv], [0.0, 0.0]),
                ]
            };
            for (chain, want) in [
                (square(), Sign::Positive),
                (reversed(square()), Sign::Negative),
            ] {
                let tiling = super::Tiling::of(&cells, Rect { u, v }, [None, None])
                    .unwrap()
                    .held_about([(u.0, u.0), (v.0, v.0)]);
                let read =
                    super::chart_winding_by(chain, tiling, witness(), super::AreaForm::Green);
                if read != Ok(want) {
                    out.push(format!("{u:?} x {v:?}: {read:?}, want {want:?}"));
                }
            }
        }
    }
    assert!(
        out.is_empty(),
        "{} of {}: {out:#?}",
        out.len(),
        domains.len() * 6
    );
}
