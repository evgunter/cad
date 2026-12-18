//! Review probes (PR 9012), not part of the tree.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, unused)]

use std::io::Write;

use geom::{NurbsCurve2, NurbsSurface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point2, Point3, Real};

use crate::spline_trim::{Piece, Rect, Trim, bezier_cells, bezier_pieces, held_about};
use super::{Caps, Reading, carrier_walk};
use crate::pcurves::{PIECE_VISITS, Side};

fn hex(v: &[f64]) -> String {
    v.iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn flat(u: (f64, f64), v: (f64, f64), a: f64) -> NurbsSurface<f64> {
    NurbsSurface::new(
        KnotVector::clamped(vec![u.0, u.0, u.1, u.1], 1).unwrap(),
        KnotVector::clamped(vec![v.0, v.0, v.1, v.1], 1).unwrap(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, a, 0.0),
            Point3::new(a, 0.0, 0.0),
            Point3::new(a, a, 0.0),
        ],
        vec![1.0; 4],
    )
    .unwrap()
}

fn side(s: &Side) -> &'static str {
    match s {
        Side::In => "In",
        Side::Out => "Out",
        Side::Near(_) => "Near",
    }
}

/// D3: a trim curve that moves in the far channel, queries at f64 points
/// beside it, on charts far, wide, straddling and negative.
#[test]
fn review_far_chart_probe() {
    let out = std::env::var("REVIEW_PROBE_OUT").expect("REVIEW_PROBE_OUT");
    let mut f = std::fs::File::create(out).unwrap();
    let a = 1e3;
    let domains: [(f64, f64); 9] = [
        (999.0, 1001.0),
        (999_999.0, 1_000_001.0),
        (0.0, 1e6),
        (-1.0, 1.0),
        (-1001.0, -999.0),
        (1.0, 1e6),
        (0.0, 1.0),
        (1000.0, 1000.25),
        (-1e6, 3.0),
    ];
    let mut id = 0;
    for (case, &(v0, v1)) in domains.iter().enumerate() {
        for far in [1usize, 0] {
            let w = v1 - v0;
            let at = |near: f64, along: f64| {
                if far == 1 {
                    [near, along]
                } else {
                    [along, near]
                }
            };
            let chart = if far == 1 {
                flat((0.0, 1.0), (v0, v1), a)
            } else {
                flat((v0, v1), (0.0, 1.0), a)
            };
            let domain = if far == 1 {
                Rect {
                    u: (0.0, 1.0),
                    v: (v0, v1),
                }
            } else {
                Rect {
                    u: (v0, v1),
                    v: (0.0, 1.0),
                }
            };
            let origin = [domain.u.0, domain.v.0];
            for (shape, fr, weights) in [
                (
                    0,
                    [0.55, 0.97, 0.62, 0.999],
                    vec![0.09375, 32.40625, 0.078125, 68.78125],
                ),
                (1, [0.9, 0.4, 0.999, 0.7], vec![1.0, 1.0, 1.0, 1.0]),
                (2, [0.3, 0.31, 0.29, 0.3], vec![3.0, 0.001, 700.0, 1.0]),
            ] {
                let nears = [0.2, 0.4, 0.6, 0.8];
                let control: Vec<Point2<f64>> = (0..4)
                    .map(|i| {
                        let [x, y] = at(nears[i], v0 + w * fr[i]);
                        Point2::new(x, y)
                    })
                    .collect();
                let image = NurbsCurve2::new(
                    KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
                    control.clone(),
                    weights.clone(),
                )
                .unwrap();
                let Some(mut run) = bezier_pieces(&image, 0.0, 1.0, origin) else {
                    writeln!(f, "NOPIECES {case} {far} {shape}").unwrap();
                    continue;
                };
                let [ou, ov] = held_about(origin);
                let vlow = v0 + w * 0.125;
                let vtx = |near: f64, along: f64| {
                    let [u, v] = at(near, along);
                    Piece::vertex([u - ou, v - ov])
                };
                run.push(Piece::segment(run.last().unwrap().last(), vtx(0.8, vlow)));
                run.push(Piece::segment(vtx(0.8, vlow), vtx(0.2, vlow)));
                run.push(Piece::segment(vtx(0.2, vlow), run[0].first()));
                let Some(trim) = Trim::from_pieces(run, domain, origin, [None, None], PIECE_VISITS)
                else {
                    writeln!(f, "NOTRIM {case} {far} {shape}").unwrap();
                    continue;
                };
                let cells = bezier_cells(&chart).unwrap();
                writeln!(
                    f,
                    "CURVE {case} {far} {shape} v0={} v1={} vlow={} w={} c={}",
                    hex(&[v0]),
                    hex(&[v1]),
                    hex(&[vlow]),
                    hex(&weights),
                    hex(&control.iter().flat_map(|p| [p.x, p.y]).collect::<Vec<_>>()),
                )
                .unwrap();
                for k in 0..24 {
                    let t = 0.04 + 0.92 * (f64::from(k) + 0.37) / 24.0;
                    let p = image.eval(t);
                    for nudge in [0i32, 1, -1, 3, -3, 40, -40] {
                        let step = |x: f64, n: i32| {
                            let mut x = x;
                            for _ in 0..n.abs() {
                                x = if n > 0 { x.next_up() } else { x.next_down() };
                            }
                            x
                        };
                        // nudged along the far channel
                        let (u, v) = if far == 1 {
                            (p.x, step(p.y, nudge))
                        } else {
                            (step(p.x, nudge), p.y)
                        };
                        for eps in [1e-12, 1e-9] {
                            let band = Band::new(eps, 10.0 * eps).unwrap();
                            let s = trim.place(&cells, Rect::point(u, v), band);
                            writeln!(
                                f,
                                "Q {id} {case} {far} {shape} t={} q={} eps={eps:e} {}",
                                hex(&[t]),
                                hex(&[u, v]),
                                side(&s)
                            )
                            .unwrap();
                            id += 1;
                        }
                    }
                }
            }
        }
    }
    eprintln!("far chart probe: {id} readings");
}

/// D4: at `Interval`, a piece halved many levels: its box against the
/// member curves it stands for (the oracle evaluates the members).
#[test]
fn review_interval_box_probe() {
    let out = std::env::var("REVIEW_PROBE_OUT").expect("REVIEW_PROBE_OUT");
    let mut f = std::fs::File::create(out).unwrap();
    let mut seed = 0x9012_d4d4_u64;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((seed >> 11) as f64) / ((1u64 << 53) as f64)
    };
    for case in 0..40 {
        let p = 2 + case % 3;
        let knots: Vec<f64> = core::iter::repeat_n(0.0, p + 1)
            .chain(core::iter::repeat_n(1.0, p + 1))
            .collect();
        // bracket widths: a point, an ulp-scale bracket, 8e-11, 1e-6, and for weights up to half the weight
        let width = [0.0, 1e-15, 8e-11, 1e-6][case % 4];
        let wwidth = [0.0, 1e-15, 1e-9, 0.45][(case / 4) % 4];
        let scale = [1.0, 2.0, 1000.0][case % 3];
        let lo_c: Vec<[f64; 2]> = (0..=p)
            .map(|_| [scale * (next() * 2.0 - 1.0), scale * (next() * 2.0 - 1.0)])
            .collect();
        let lo_w: Vec<f64> = (0..=p)
            .map(|_| 10f64.powf(next() * 3.0 - 1.5))
            .collect();
        let hi_c: Vec<[f64; 2]> = lo_c
            .iter()
            .map(|c| [c[0] + width * scale, c[1] + width * scale])
            .collect();
        let hi_w: Vec<f64> = lo_w.iter().map(|w| w * (1.0 + wwidth)).collect();
        let wset = lo_w.clone();
        let image = NurbsCurve2::new(
            KnotVector::clamped(knots.clone(), p).unwrap(),
            (0..=p).map(|i| Point2::new(lo_c[i][0], lo_c[i][1])).collect(),
            lo_w.clone(),
        )
        .unwrap()
        .map_scalar(|x| {
            if x == 0.0 || x == 1.0 {
                <Interval as Real>::from_f64(x)
            } else if wset.contains(&x) {
                Interval::from_bounds(x, x * (1.0 + wwidth))
            } else {
                Interval::from_bounds(x, x + width * scale)
            }
        });
        let origin = [0.0, 0.0].map(<Interval as Real>::from_f64);
        let Some(run) = bezier_pieces(&image, 0.0, 1.0, origin) else {
            writeln!(f, "NOPIECES {case}").unwrap();
            continue;
        };
        writeln!(
            f,
            "IMG {case} {p} loc={} hic={} low={} hiw={}",
            hex(&lo_c.iter().flatten().copied().collect::<Vec<_>>()),
            hex(&hi_c.iter().flatten().copied().collect::<Vec<_>>()),
            hex(&lo_w),
            hex(&hi_w)
        )
        .unwrap();
        for path in 0..6u64 {
            let mut piece = run[0].clone();
            let mut bits = String::new();
            for level in 0..52 {
                let right = match path {
                    0 => false,
                    1 => true,
                    2 => level % 2 == 0,
                    3 => level % 3 == 0,
                    _ => next() < 0.5,
                };
                let (l, r) = piece.halves();
                piece = if right { r } else { l };
                bits.push(if right { '1' } else { '0' });
                if [1, 2, 5, 10, 20, 30, 40, 52].contains(&(level + 1)) {
                    match piece.bbox() {
                        Some(b) => writeln!(
                            f,
                            "BOX {case} {bits} {}",
                            hex(&[b.u.0, b.u.1, b.v.0, b.v.1])
                        )
                        .unwrap(),
                        None => writeln!(f, "NOBOX {case} {bits}").unwrap(),
                    }
                }
            }
        }
    }
}

/// D9's sibling: a cell with a coordinate of no value.
#[test]
fn review_nan_cell_probe() {
    use crate::spline_trim::Patch;
    let cell = Patch::<f64> {
        rect: Rect {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
        },
        pu: 1,
        pv: 1,
        net: vec![
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 0.0, f64::NAN, 1.0],
            [0.0, 1.0, 0.0, 1.0],
            [1.0, 1.0, 0.0, 1.0],
        ],
        centre: geom_core::Vec3::new(0.0, 0.0, 0.0),
    };
    let floor = cell.floor(Point3::new(0.5, 0.5, 3.0));
    eprintln!("NAN CELL: floor = {floor:?}, extent = {:?}", cell.extent());
}

/// D8: the deleted far-rational-sheet row, re-stated inside the session box.
#[test]
fn review_in_box_far_rational_sheet_probe() {
    for (s, o) in [
        (1.0, [0.0, 0.0, 0.0]),
        (100.0, [-900.0, 850.0, 900.0]),
        (900.0, [-1000.0, 100.0, 950.0]),
        (1000.0, [-1000.0, -1000.0, 700.0]),
        (2000.0, [-1000.0, -1000.0, 500.0]),
    ] {
        let zs = [0.125, -0.25, -0.125, -0.25];
        let mut control = Vec::new();
        for (i, z) in zs.into_iter().enumerate() {
            let x = i as f64 / 3.0 * s + o[0];
            control.push(Point3::new(x, o[1], o[2]));
            control.push(Point3::new(x, o[1] + s, o[2] + z * s));
        }
        let chart = NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            control,
            vec![
                12.625, 0.0625, 0.140625, 0.03125, 2.265625, 0.015625, 0.328125, 0.625,
            ],
        )
        .unwrap();
        let cells = bezier_cells(&chart).unwrap();
        for eps in [2.5e-13, 1e-12, 1e-9] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let mut tally = std::collections::BTreeMap::new();
            for k in 0..64 {
                let fr = (f64::from(k) + 0.5) / 64.0;
                let q = Point3::new(o[0] + fr * s, o[1], o[2]);
                let reading = carrier_walk(&chart, &cells, q, band, Caps::READ, |_| Side::In);
                let kind = format!("{reading:?}");
                let kind = kind.split(['(', ' ']).next().unwrap().to_owned();
                *tally.entry(kind).or_insert(0) += 1;
            }
            eprintln!("INBOX sheet s={s} eps={eps:e}: {tally:?}");
        }
    }
}

/// D1: a restriction to a window a few representable steps wide, on a far
/// cell: does the split fraction stay inside (0, 1)?
#[test]
fn review_restriction_fraction_probe() {
    for (v0, v1) in [(999.0, 1001.0), (999_999.0, 1_000_001.0), (0.0, 1.0)] {
        let chart = flat((0.0, 1.0), (v0, v1), 1e3);
        let cells = bezier_cells(&chart).unwrap();
        let cell = &cells[0];
        let (mut bad, mut nan, mut n) = (0, 0, 0);
        let mut example = None;
        for k in 0..4000 {
            let f = v0 + (v1 - v0) * (f64::from(k) + 0.31) / 4000.0;
            for steps in [1, 2, 3] {
                let mut g = f;
                for _ in 0..steps {
                    g = g.next_up();
                }
                let part = Rect {
                    u: (0.25, 0.75),
                    v: (f, g),
                };
                let cut = cell.restricted(part);
                n += 1;
                if !(cut.rect.v.0 < cut.rect.v.1) {
                    bad += 1;
                    example.get_or_insert((f, g, cut.rect.v));
                }
                if cut.net.iter().any(|h| h.iter().any(|c| c.is_nan())) {
                    nan += 1;
                }
            }
        }
        eprintln!(
            "RESTRICT domain ({v0}, {v1}): {n} windows, {bad} with an empty or inverted rect, {nan} with NaN; first {example:?}"
        );
    }
}

/// D6: the carrier walk at offsets round the band's edges, for the oracle.
#[test]
fn review_region_offsets_probe() {
    let out = std::env::var("REVIEW_PROBE_OUT").expect("REVIEW_PROBE_OUT");
    let mut f = std::fs::File::create(out).unwrap();
    let mut id = 0;
    for (patch, (s, o)) in [
        (1.0, [0.0, 0.0, 0.0]),
        (100.0, [-900.0, 850.0, 900.0]),
        (900.0, [-1000.0, 100.0, 950.0]),
        (30.0, [400.0, -470.0, 440.0]),
    ]
    .into_iter()
    .enumerate()
    {
        let zs = [0.125, -0.25, -0.125, -0.25];
        let mut control = Vec::new();
        for (i, z) in zs.into_iter().enumerate() {
            let x = i as f64 / 3.0 * s + o[0];
            control.push(Point3::new(x, o[1], o[2]));
            control.push(Point3::new(x, o[1] + s, o[2] + z * s));
        }
        let ku = vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0];
        let kv = vec![0.0, 0.0, 1.0, 1.0];
        let weights = vec![
            12.625, 0.0625, 0.140625, 0.03125, 2.265625, 0.015625, 0.328125, 0.625,
        ];
        let chart = NurbsSurface::new(
            KnotVector::clamped(ku.clone(), 2).unwrap(),
            KnotVector::clamped(kv.clone(), 1).unwrap(),
            control.clone(),
            weights.clone(),
        )
        .unwrap();
        writeln!(
            f,
            "PATCH {patch} 2 1 4 2 ku={} kv={} w={} c={}",
            hex(&ku),
            hex(&kv),
            hex(&weights),
            hex(&control
                .iter()
                .flat_map(|p| [p.x, p.y, p.z])
                .collect::<Vec<_>>()),
        )
        .unwrap();
        let cells = bezier_cells(&chart).unwrap();
        for k in 0..30 {
            let u = 0.03 + 0.94 * (f64::from(k) + 0.41) / 30.0;
            let v = 0.05 + 0.9 * ((f64::from(k) * 0.618_034) % 1.0);
            let jet = chart.ders(u, v);
            let n = jet.du.cross(jet.dv);
            let len = n.norm();
            let n = [n.x / len, n.y / len, n.z / len];
            let p = jet.point;
            for eps in [2.5e-13, 1e-12, 1e-9] {
                let band = Band::new(eps, 10.0 * eps).unwrap();
                for m in [
                    0.0, 0.5, 0.9, 0.99, 1.01, 1.1, 2.0, 5.0, 9.0, 9.9, 10.1, 11.0, 20.0,
                ] {
                    for sign in [1.0, -1.0] {
                        if m == 0.0 && sign < 0.0 {
                            continue;
                        }
                        let d = sign * m * eps;
                        let q = Point3::new(p.x + d * n[0], p.y + d * n[1], p.z + d * n[2]);
                        let reading = carrier_walk(&chart, &cells, q, band, Caps::READ, |_| Side::In);
                        let kind = format!("{reading:?}");
                        let kind = kind.split(['(', ' ']).next().unwrap().to_owned();
                        writeln!(
                            f,
                            "CASE {id} {patch} u={} v={} eps={eps:e} m={} q={} {kind} | -",
                            hex(&[u]),
                            hex(&[v]),
                            sign * m,
                            hex(&[q.x, q.y, q.z]),
                        )
                        .unwrap();
                        id += 1;
                    }
                }
            }
        }
    }
    eprintln!("region probe: {id} readings");
}
