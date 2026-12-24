//! Review probes: a trim's window read in the unit's order and its base's.
//! Every row prints; none asserts.
use super::super::{Patch, Piece, Rect};
use super::*;
use crate::spline_trim::probe::{cells_read_by, in_order};
use geom_core::{Decide, Interval};
use std::collections::BTreeMap;

const UNIT: Rect = Rect {
    u: (0.0, 1.0),
    v: (0.0, 1.0),
};

fn kind(s: &Side) -> &'static str {
    match s {
        Side::In => "In",
        Side::Out => "Out",
        Side::Near(ChainSideUnread::InBand(_)) => "InBand",
        Side::Near(ChainSideUnread::Stopped(ChainSideStop::NoWindow)) => "NoWindow",
        Side::Near(_) => "Stopped",
    }
}

fn square<S: Decide<Value = S>>(lo: f64, hi: f64, origin: f64, period: Option<f64>) -> Trim<S> {
    let o = |x: f64| x - origin;
    let p = [[lo, lo], [hi, lo], [hi, hi], [lo, hi]].map(|[u, v]| Piece::<S>::vertex([o(u), o(v)]));
    let chain = (0..4)
        .map(|k| Piece::segment(p[k], p[(k + 1) % 4]))
        .collect();
    Trim::from_pieces(
        chain,
        UNIT,
        [S::from_f64(origin); 2],
        [period.map(S::from_f64), None],
        Caps::READ.pieces,
    )
    .unwrap()
}

/// What the two orders and the mended one read, tallied, and the cells each
/// read; the first few that differ printed.
fn tally<S: Decide<Value = S>>(
    name: &str,
    trim: &Trim<S>,
    cells: &[Patch<S>],
    qs: impl Iterator<Item = Rect>,
) {
    let mut kinds: BTreeMap<[&str; 3], usize> = BTreeMap::new();
    let (mut read, mut worst, mut shown) = ([0u64; 3], (0.0f64, 0, 0, 0.0), 0);
    let mut unsettled = 0;
    for q in qs {
        let one = |o: u8| {
            let bracket = geom_core::k_stats::Bracket::open();
            let (side, n) = cells_read_by(|| in_order(o, || trim.place(cells, q, band())));
            let log = bracket.finish();
            (side, n, (log.verdicts.len(), log.escalations.len()))
        };
        let [new, old, mended] = [0, 1, 2].map(one);
        for (k, r) in [&new, &old, &mended].into_iter().enumerate() {
            read[k] += r.1;
        }
        let ratio = new.1 as f64 / (old.1.max(1)) as f64;
        if ratio > worst.0 {
            worst = (ratio, new.1, old.1, q.centre().1);
        }
        let want = |s: &Side| match kind(s) {
            "In" | "Out" => (1, 0),
            "InBand" => (0, 1),
            _ => (0, 0),
        };
        unsettled += usize::from(want(&new.0) != new.2);
        let k = [&new, &old, &mended].map(|r| kind(&r.0));
        *kinds.entry(k).or_default() += 1;
        if k[0] != k[1] && shown < 3 {
            shown += 1;
            println!("    {name}: q {q:?} new {} old {}", k[0], k[1]);
        }
    }
    println!(
        "{name}: [new, old, mended] {kinds:?}; cells read {read:?}; worst new/old {worst:?}; record off {unsettled}"
    );
}

fn net(n: usize, wave: f64) -> NurbsSurface<f64> {
    let rows: Vec<_> = (0..=n)
        .map(|k| {
            let t = k as f64 / n as f64;
            (t, wave * (7.0 * t).sin())
        })
        .collect();
    ruled(&rows)
}

fn both(name: &str, chart: &NurbsSurface<f64>, origin: f64, period: Option<f64>, qs: &[Rect]) {
    let cells = bezier_cells(chart).unwrap();
    let trim = square::<f64>(0.1, 0.9, origin, period);
    tally(&format!("{name} f64"), &trim, &cells, qs.iter().copied());
    let cells = bezier_cells(&chart.fixture_at(lift)).unwrap();
    let trim = square::<Interval>(0.1, 0.9, origin, period);
    tally(
        &format!("{name} Interval"),
        &trim,
        &cells,
        qs.iter().copied(),
    );
}

/// Middles, quarters and knots of every cell of nets of many counts.
#[test]
fn probe_cell_places() {
    for wave in [0.0, 0.1] {
        for n in [16, 100, 199] {
            let chart = net(n, wave);
            for origin in [0.0, 0.1] {
                let qs: Vec<_> = (0..n)
                    .flat_map(|k| [0.0, 0.25, 0.5, 0.75].map(|f| (k as f64 + f) / n as f64))
                    .map(|v| Rect::point(0.37, v))
                    .collect();
                both(
                    &format!("n {n} wave {wave} origin {origin}"),
                    &chart,
                    origin,
                    None,
                    &qs,
                );
            }
        }
    }
}

/// Queries whose narrowest window ends some ulps past a knot.
#[test]
fn probe_slivers() {
    let chart = net(10, 0.1);
    for ulps in [1, 2, 4, 16, 256, 4096, 1 << 20] {
        let qs: Vec<_> = (2..9)
            .flat_map(|k| {
                (0..6).flat_map(move |h| {
                    let room = 1.0 / 16.0 / f64::from(1u32 << h);
                    let off = f64::from(ulps) * f64::EPSILON / 2.0;
                    let knot = f64::from(k) / 10.0;
                    [knot - room + off, knot + room - off]
                })
            })
            .map(|v| Rect::point(0.37, v))
            .collect();
        both(&format!("ulps {ulps}"), &chart, 0.0, None, &qs);
    }
}

/// Off the chart, at its sides, and by a closed channel's seam.
#[test]
fn probe_ends() {
    let chart = net(64, 0.0);
    let off = [
        0.0,
        1e-12,
        1e-9,
        1e-6,
        1e-4,
        1.0 / 512.0,
        1.0 / 300.0,
        1.0 / 100.0,
        1.0 / 20.0,
        0.2,
    ];
    let qs: Vec<_> = off
        .iter()
        .flat_map(|d| [-d, *d, 1.0 - d, 1.0 + d])
        .map(|v| Rect::point(0.37, v))
        .collect();
    both("v ends", &chart, 0.0, None, &qs);
    let qs: Vec<_> = off
        .iter()
        .flat_map(|d| [-d, *d, 1.0 - d, 1.0 + d])
        .map(|u| Rect::point(u, 0.503))
        .collect();
    both("u ends open", &chart, 0.0, None, &qs);
    both("u ends closed", &chart, 0.0, Some(1.0), &qs);
    // Within the band of the trim's side, and cells of the walk's sizes.
    let e = band().escalate();
    let qs: Vec<_> = (-8..=8)
        .map(|k| Rect::point(0.37, 0.1 + e * 0.25 * f64::from(k)))
        .collect();
    both("near the trim", &chart, 0.0, None, &qs);
    for at in [0.503, 0.1] {
        let qs: Vec<_> = (6..50)
            .map(|k| 0.5f64.powi(k))
            .filter(|s| *s > e)
            .map(|s| Rect {
                u: (0.37, 0.37 + s),
                v: (at, at + s),
            })
            .collect();
        both(&format!("walk cells at {at}"), &chart, 0.0, None, &qs);
    }
}

/// Random charts, skewed and pinched, and random queries.
#[test]
fn probe_random() {
    let mut s = 0x9e37_79b9_7f4a_7c15u64;
    let mut r = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    for scale in [
        1.0,
        1e-3,
        2000.0 * band().escalate(),
        300.0 * band().escalate(),
    ] {
        for pinch in [1.0, 0.0] {
            let mut all: BTreeMap<String, [usize; 1]> = BTreeMap::new();
            let mut reads = [0u64; 2];
            for _ in 0..60 {
                let n = 3 + (r() * 12.0) as usize;

                let skew = r();
                let chart = NurbsSurface::new(
                    KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                    chart_v(n),
                    (0..2 * (n + 1))
                        .map(|i| {
                            let (side, k) = (i / (n + 1), i % (n + 1));
                            let t = k as f64 / n as f64;
                            let w = if k == n { pinch } else { 1.0 };
                            let x = (side as f64 - 0.5) * w + skew * t;
                            Point3::new(
                                x * scale,
                                (t + 0.3 * r() / n as f64) * scale,
                                0.2 * r() / n as f64 * scale,
                            )
                        })
                        .collect(),
                    vec![1.0; 2 * (n + 1)],
                )
                .unwrap();
                let cells = bezier_cells(&chart).unwrap();
                let trim = square::<f64>(0.1, 0.9, 0.0, None);
                for _ in 0..60 {
                    let q = Rect::point(r() * 1.1 - 0.05, r() * 1.1 - 0.05);
                    let [new, old] = [0, 1]
                        .map(|o| cells_read_by(|| in_order(o, || trim.place(&cells, q, band()))));
                    reads[0] += new.1;
                    reads[1] += old.1;
                    let k = format!("{}<-{}", kind(&new.0), kind(&old.0));
                    all.entry(k).or_default()[0] += 1;
                }
            }
            println!(
                "random scale {scale:e} pinch {pinch}: new<-old {all:?}; cells [new, old] {reads:?}"
            );
        }
    }
}

/// A real body's station and point door, on nets of a power of two cells.
#[test]
fn probe_real_body() {
    for (n, wave) in [(128usize, 0.0), (256, 0.0), (512, 0.0), (199, 0.0)] {
        let chart = net(n, wave);
        let (body, face) = sheet(&chart, &rect((0.1, 0.9), (0.1, 0.9)));
        let bands = ChartBands {
            chart: band(),
            clear: None,
        };
        let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
        for k in 0..n {
            let v = (k as f64 + 0.5) / n as f64;
            let [new, old] = [0, 1].map(|o| {
                in_order(o, || spline_chart_placement(&body, face, (0.5, v), bands))
                    .map_err(|_| "Err")
            });
            let key = format!("{new:?}<-{old:?}");
            if new != old && !kinds.contains_key(&key) {
                println!("    n {n} wave {wave} v {v:?}: new {new:?} old {old:?}");
            }
            *kinds.entry(key).or_default() += 1;
        }
        println!("body n {n} wave {wave}: new<-old {kinds:?}");
        for v in [0.3003, 0.5, 0.1005] {
            let q = chart.eval(0.43, v);
            let [new, old] = [0, 1]
                .map(|o| cells_read_by(|| in_order(o, || read(&body, face, &chart, q, band()))));
            println!(
                "  door v {v}: new {} cells {:.60?}; old {} cells {:.60?}",
                new.1, new.0, old.1, old.0
            );
        }
    }
}

fn chart_v(n: usize) -> KnotVector {
    let mut kv = vec![0.0, 0.0];
    kv.extend((1..n).map(|i| i as f64 / n as f64));
    kv.extend([1.0, 1.0]);
    KnotVector::clamped(kv, 1).unwrap()
}

/// [`net`]'s flat strip on the `v` domain `[a, a + l]`, its knots evenly
/// spaced, or of degree 2 and curved.
fn strip(n: usize, (a, l): (f64, f64), degree: usize) -> NurbsSurface<f64> {
    let mut kv = vec![a; degree + 1];
    kv.extend((1..n).map(|i| a + l * (i as f64 / n as f64)));
    kv.extend(vec![a + l; degree + 1]);
    let m = n + degree;
    let control: Vec<_> = [-1.0, 1.0]
        .into_iter()
        .flat_map(|x| {
            (0..m).map(move |k| {
                let t = k as f64 / (m - 1) as f64;
                let z = if degree > 1 {
                    0.1 * (7.0 * t).sin()
                } else {
                    0.0
                };
                Point3::new(x, l * t, z)
            })
        })
        .collect();
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(kv, degree).unwrap(),
        control,
        vec![1.0; 2 * m],
    )
    .unwrap()
}

fn strip_square<S: Decide<Value = S>>((a, l): (f64, f64)) -> Trim<S> {
    let (lo, hi) = (0.1 * l, 0.9 * l);
    let p = [[0.1, lo], [0.9, lo], [0.9, hi], [0.1, hi]].map(Piece::<S>::vertex);
    let chain = (0..4)
        .map(|k| Piece::segment(p[k], p[(k + 1) % 4]))
        .collect();
    let domain = Rect {
        u: (0.0, 1.0),
        v: (a, a + l),
    };
    let origin = [S::from_f64(0.0), S::from_f64(a)];
    Trim::from_pieces(chain, domain, origin, [None, None], Caps::READ.pieces).unwrap()
}

/// Places a caller would name (a cell's middle or quarter) on nets of a
/// power of two cells, over domains of many lengths.
#[test]
fn probe_aligned_1() {
    aligned(1);
}

/// [`probe_aligned_1`] on a curved net of degree 2.
#[test]
fn probe_aligned_2() {
    aligned(2);
}

fn aligned(degree: usize) {
    {
        for (n, f) in [(256usize, 0.5), (128, 0.25), (512, 0.0)] {
            for (a, l) in [(0.0, 0.7), (-1.7, 0.9), (0.2, 5.1), (0.1, 2.3)] {
                let chart = strip(n, (a, l), degree);
                let qs: Vec<_> = (n / 5..n / 5 + 24)
                    .map(|k| Rect::point(0.37, a + l * ((k as f64 + f) / n as f64)))
                    .collect();
                let name = format!("aligned degree {degree} n {n} domain ({a}, {l:.2})");
                let cells = bezier_cells(&chart).unwrap();
                tally(
                    &format!("{name} f64"),
                    &strip_square::<f64>((a, l)),
                    &cells,
                    qs.iter().copied(),
                );
                let cells = bezier_cells(&chart.fixture_at(lift)).unwrap();
                tally(
                    &format!("{name} Interval"),
                    &strip_square::<Interval>((a, l)),
                    &cells,
                    qs.iter().copied(),
                );
            }
        }
    }
}

/// `f64` slivers of one to four ulps, many places, degree 2.
#[test]
fn probe_slivers_f64() {
    let l = 1.0;
    for degree in [1, 2] {
        let chart = strip(37, (0.0, l), degree);
        let cells = bezier_cells(&chart).unwrap();
        for ulps in 1..=4i64 {
            let mut qs = Vec::new();
            for k in 5..32 {
                let knot = l * (f64::from(k) / 37.0);
                for off in [-ulps, ulps] {
                    for side in [-1.0, 1.0] {
                        let q = knot + side / 512.0;
                        qs.push(Rect::point(
                            0.37,
                            f64::from_bits((q.to_bits() as i64 + off) as u64),
                        ));
                    }
                }
            }
            tally(
                &format!("sliver f64 degree {degree} ulps {ulps}"),
                &strip_square::<f64>((0.0, l)),
                &cells,
                qs.into_iter(),
            );
        }
    }
}

/// A body at `Interval`, its station's door asked at a cell's middle.
#[test]
fn probe_interval_body() {
    for (a, l) in [(0.0, 0.7), (0.1, 2.3), (-1.7, 0.9), (0.2, 5.1)] {
        let n = 256;
        let chart = strip(n, (a, l), 1).fixture_at(lift);
        let (lo, hi) = (a + 0.1 * l, a + 0.9 * l);
        let turn = [(0.1, lo), (0.9, lo), (0.9, hi), (0.1, hi), (0.1, lo)];
        let (mut body, seed, lone) = seeded(chart, turn[0]);
        let site = MevSite::Lone { r#loop: lone };
        let (face, _) = round(
            &mut body,
            seed,
            &turn,
            site,
            crate::spline_stops::rows::side,
        );
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
        let bands = ChartBands {
            chart: band(),
            clear: None,
        };
        let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
        for k in n / 4..n / 4 + 30 {
            let v = a + l * ((k as f64 + 0.5) / n as f64);
            let r = [0, 1, 2].map(|o| {
                in_order(o, || spline_chart_placement(&body, face, (0.5, v), bands))
                    .map_err(|_| "Escalated")
            });
            if r[0] != r[1] && kinds.len() < 2 {
                println!(
                    "    v {v:?}: new {:?} old {:?} going on {:?}",
                    r[0], r[1], r[2]
                );
            }
            *kinds.entry(format!("{r:?}")).or_default() += 1;
        }
        println!("Interval body domain ({a}, {l}): [new, old, going on] {kinds:?}");
    }
}

/// On a closed channel's seam, over a net of many cells across it.
#[test]
fn probe_seam_cost() {
    let cells = bezier_cells(&net(199, 0.0)).unwrap();
    let trim = square::<f64>(0.1, 0.9, 0.0, Some(1.0));
    for u in [0.0, 1e-10, 1e-7, 1e-3] {
        for (at, q) in [("u", Rect::point(u, 0.503))] {
            let [new, old] =
                [0, 1].map(|o| cells_read_by(|| in_order(o, || trim.place(&cells, q, band()))));
            println!(
                "seam {at} = {u:e}: new {} reads {} cells, old {} reads {}",
                kind(&new.0),
                new.1,
                kind(&old.0),
                old.1
            );
        }
    }
}

/// A body at `f64` on a flat net of degree 2 whose rows are unevenly
/// spaced, its station's door asked at a cell's middle.
#[test]
fn probe_f64_body() {
    for (a, l) in [(0.0, 0.7), (0.1, 2.3), (-1.7, 0.9), (0.2, 5.1)] {
        let n = 256;
        let chart = strip(n, (a, l), 2);
        let m = n + 2;
        let control = (0..2 * m)
            .map(|i| {
                let kv = chart_knots(n, (a, l));
                let y = 0.5 * (kv[i % m + 1] + kv[i % m + 2]);
                let x = if i < m { -1.0 } else { 1.0 };
                Point3::new(x, y, 0.0)
            })
            .collect();
        let chart = NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            KnotVector::clamped(chart_knots(n, (a, l)), 2).unwrap(),
            control,
            chart.weights().to_vec(),
        )
        .unwrap();
        let (lo, hi) = (a + 0.1 * l, a + 0.9 * l);
        // Its edges along `v` run at the net's own speed: whole rows only.
        let (body, face) =
            match std::panic::catch_unwind(|| sheet(&chart, &rect((0.1, 0.9), (lo, hi)))) {
                Ok(made) => made,
                Err(_) => {
                    println!("f64 body domain ({a}, {l}): its edges do not certify");
                    continue;
                }
            };
        let bands = ChartBands {
            chart: band(),
            clear: None,
        };
        let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
        for k in n / 5..n / 5 + 60 {
            let v = a + l * ((k as f64 + 0.5) / n as f64);
            let r = [0, 1, 2].map(|o| {
                in_order(o, || spline_chart_placement(&body, face, (0.5, v), bands))
                    .map_err(|_| "Escalated")
            });
            if r[0] != r[1] && kinds.len() < 2 {
                println!(
                    "    v {v:?}: new {:?} old {:?} going on {:?}",
                    r[0], r[1], r[2]
                );
            }
            *kinds.entry(format!("{r:?}")).or_default() += 1;
        }
        println!("f64 body domain ({a}, {l}): [new, old, going on] {kinds:?}");
    }
}

fn chart_knots(n: usize, (a, l): (f64, f64)) -> Vec<f64> {
    let mut kv = vec![a; 3];
    kv.extend((1..n).map(|i| a + l * (i as f64 / n as f64)));
    kv.extend(vec![a + l; 3]);
    kv
}

fn say(r: &Reading) -> &'static str {
    match r {
        Reading::OffCarrier => "OffCarrier",
        Reading::In(_) => "In",
        Reading::Out => "Out",
        Reading::Unsettled(None) => "Unsettled",
        Reading::Unsettled(Some(_)) => "UnsettledInBand",
    }
}

/// A point in space near a side of the chart that is a point, on a face that
/// holds that side and on one that stops short of it.
#[test]
fn probe_pole_body() {
    for high in [true, false] {
        let (o, a, b) = (
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(-1.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
        );
        // The pole at the high end of `v`, or the low.
        let control = if high {
            vec![a, o, b, o]
        } else {
            vec![o, b, o, a]
        };
        let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let chart = NurbsSurface::new(kv(), kv(), control, vec![1.0; 4]).unwrap();
        let round = if high {
            [(0.0, 1.0), (0.0, 0.1), (0.9, 0.1), (0.9, 1.0)]
        } else {
            [(0.9, 0.0), (0.9, 0.9), (0.0, 0.9), (0.0, 0.0)]
        };
        let holds = sheet_round_a_point(&chart, &round);
        let short = sheet(&chart, &rect((0.1, 0.9), (0.1, 0.9)));
        for (what, (body, face)) in [("holding the pole", &holds), ("short of it", &short)] {
            for d in [1e-1, 1e-2, 2e-3, 9e-4, 3e-4, 1e-4, 1e-5, 1e-6, 1e-7] {
                let q = chart.eval(0.37, if high { 1.0 - d } else { d });
                let r = [0, 1, 2, 3]
                    .map(|o| say(&in_order(o, || read(body, *face, &chart, q, band()))));
                let door = [0, 1].map(|o| {
                    in_order(o, || {
                        format!("{:.40?}", curved_face_placement(body, *face, q, band()))
                    })
                });
                println!(
                    "pole high {high}, face {what}, {d:e} m off: [unit, base, past fixed, thin] {r:?}; door differs {}",
                    door[0].get(..24) != door[1].get(..24)
                );
            }
        }
    }
}

fn dice(seed: u64) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Strips whose cells are of very unequal widths, their domain wherever,
/// asked at places whose windows end about a knot, and at random.
fn unequal(degree: usize) {
    let mut r = dice(0x1234_5678_9abc_def1 + degree as u64);
    for least in [1e-3, 1e-6, 1e-9, 1e-11] {
        let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
        let mut reads = [0u64; 2];
        for _ in 0..4 {
            let n = 6 + (r() * 20.0) as usize;
            let (a, l) = (r() - 0.5, 0.2 + 3.0 * r());
            let w: Vec<f64> = (0..n).map(|_| f64::powf(least, r())).collect();
            let sum: f64 = w.iter().sum();
            let mut at = 0.0;
            let mut inner = Vec::new();
            for x in &w[..n - 1] {
                at += x / sum;
                inner.push(a + l * at);
            }
            let mut kv = vec![a; degree + 1];
            kv.extend(&inner);
            kv.extend(vec![a + l; degree + 1]);
            let m = n + degree;
            let control: Vec<_> = [-1.0, 1.0]
                .into_iter()
                .flat_map(|x| {
                    let kv = &kv;
                    (0..m).map(move |i| {
                        let y = kv[i + 1..=i + degree].iter().sum::<f64>() / degree as f64;
                        Point3::new(x, y, 0.1 * (3.0 * y).sin())
                    })
                })
                .collect();
            let Ok(knots) = KnotVector::clamped(kv, degree) else {
                continue;
            };
            let chart = NurbsSurface::new(
                KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                knots,
                control,
                vec![1.0; 2 * m],
            )
            .unwrap();
            let mut vs = Vec::new();
            for k in &inner {
                for side in [-1.0, 1.0] {
                    let v: f64 = k + side * l / 512.0;
                    vs.extend([v.next_down(), v, v.next_up()]);
                }
            }
            vs.extend((0..30).map(|_| a + l * r()));
            vs.retain(|v| *v > a && *v < a + l);
            let cells = bezier_cells(&chart).unwrap();
            let wide = bezier_cells(&chart.fixture_at(lift)).unwrap();
            let (plain, held) = (
                strip_square::<f64>((a, l)),
                strip_square::<Interval>((a, l)),
            );
            for v in vs {
                let q = Rect::point(0.37, v);
                let f = [0, 1]
                    .map(|o| cells_read_by(|| in_order(o, || plain.place(&cells, q, band()))));
                let i = [0, 1].map(|o| in_order(o, || held.place(&wide, q, band())));
                reads[0] += f[0].1;
                reads[1] += f[1].1;
                let same = |x: &Side, y: &Side| kind(x) == kind(y);
                if same(&f[0].0, &f[1].0) && same(&i[0], &i[1]) {
                    *kinds.entry("same".into()).or_default() += 1;
                } else {
                    let k = format!(
                        "f64 {}<-{} Interval {}<-{}",
                        kind(&f[0].0),
                        kind(&f[1].0),
                        kind(&i[0]),
                        kind(&i[1])
                    );
                    *kinds.entry(k).or_default() += 1;
                }
            }
        }
        println!("unequal degree {degree} least {least:e}: unit<-base {kinds:?}; cells {reads:?}");
    }
}

#[test]
fn probe_unequal_1() {
    unequal(1);
}
#[test]
fn probe_unequal_2() {
    unequal(2);
}
#[test]
fn probe_unequal_3() {
    unequal(3);
}

/// Pinched, skewed charts, open and closed in `u`: how the undecided answers
/// of the unit, its base and the unit going on past a fixed way differ.
fn margins(closed: bool, high: bool) {
    let mut r = dice(0x9e37_79b9_7f4a_7c15);
    for scale in [1e-3, 300.0 * band().escalate()] {
        let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
        let mut reads = [0u64; 3];
        for _ in 0..40 {
            let n = 3 + (r() * 12.0) as usize;
            let skew = r();
            let control = (0..2 * (n + 1))
                .map(|i| {
                    let (side, k) = (i / (n + 1), i % (n + 1));
                    let t = k as f64 / n as f64;
                    let w = if k == if high { n } else { 0 } {
                        0.0
                    } else {
                        1.0
                    };
                    let x = (side as f64 - 0.5) * w + skew * t;
                    Point3::new(
                        x * scale,
                        (t + 0.3 * r() / n as f64) * scale,
                        0.2 * r() / n as f64 * scale,
                    )
                })
                .collect();
            let chart = NurbsSurface::new(
                KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                chart_v(n),
                control,
                vec![1.0; 2 * (n + 1)],
            )
            .unwrap();
            let cells = bezier_cells(&chart).unwrap();
            let trim = square::<f64>(0.1, 0.9, 0.0, closed.then_some(1.0));
            for j in 0..60 {
                let u = if j % 3 == 0 {
                    r() * 40.0 * band().escalate() / scale
                } else {
                    r()
                };
                // A point, and a cell of the walk's.
                let s = if j % 2 == 0 {
                    0.0
                } else {
                    0.5f64.powf(4.0 + 16.0 * r())
                };
                let v = r();
                let q = Rect {
                    u: (u, u + s),
                    v: (v, v + s),
                };
                let got = [0, 1, 2]
                    .map(|o| cells_read_by(|| in_order(o, || trim.place(&cells, q, band()))));
                for k in 0..3 {
                    reads[k] += got[k].1;
                }
                let k = got.each_ref().map(|g| kind(&g.0));
                if k[0] != k[1] || k[0] != k[2] {
                    *kinds.entry(format!("{k:?}")).or_default() += 1;
                }
            }
        }
        println!(
            "margins closed {closed} pole high {high} scale {scale:e}: of 2400, [unit, base, past fixed] {kinds:?}; cells {reads:?}"
        );
    }
}

#[test]
fn probe_margins_open() {
    margins(false, true);
    margins(false, false);
}
#[test]
fn probe_margins_closed() {
    margins(true, true);
    margins(true, false);
}

/// [`probe_aligned_1`] at degree 3.
#[test]
fn probe_aligned_3() {
    aligned(3);
}

/// The triangle of [`probe_pole_body`], its pole at `v = 1` or `v = 0`.
fn triangle(high: bool) -> NurbsSurface<f64> {
    let (o, a, b) = (
        Point3::new(0.0, 1.0, 0.0),
        Point3::new(-1.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
    );
    let control = if high {
        vec![a, o, b, o]
    } else {
        vec![o, b, o, a]
    };
    let kv = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    NurbsSurface::new(kv(), kv(), control, vec![1.0; 4]).unwrap()
}

/// The carrier walk's own cells beside a pole, placed one by one.
#[test]
fn probe_pole_cells() {
    for high in [true, false] {
        let cells = bezier_cells(&triangle(high)).unwrap();
        let trim = square::<f64>(0.1, 0.9, 0.0, None);
        for k in [8, 9, 10, 11, 12, 14, 17, 20] {
            let s = 0.5f64.powi(k);
            // The second cell from the pole, `s` off it.
            let v = if high {
                (1.0 - 2.0 * s, 1.0 - s)
            } else {
                (s, 2.0 * s)
            };
            let q = Rect {
                u: (0.375, 0.375 + s),
                v,
            };
            let r = [0, 1, 3].map(|o| kind(&in_order(o, || trim.place(&cells, q, band()))));
            println!("pole high {high}, a cell of 2^-{k} as far off: [unit, base, thin] {r:?}");
        }
    }
}

/// One point in space beside a pole, one order: `PROBE_POLE=high,depth,order`.
#[test]
fn probe_pole_one() {
    let Ok(ask) = std::env::var("PROBE_POLE") else {
        return;
    };
    let ask: Vec<f64> = ask.split(',').map(|x| x.parse().unwrap()).collect();
    let high = ask[0] == 1.0;
    let chart = triangle(high);
    let (body, face) = sheet(&chart, &rect((0.1, 0.9), (0.1, 0.9)));
    let q = chart.eval(0.37, if high { 1.0 - ask[1] } else { ask[1] });
    let from = std::time::Instant::now();
    let r = in_order(ask[2] as u8, || read(&body, face, &chart, q, band()));
    println!(
        "pole {ask:?} short face: {} in {:?}",
        say(&r),
        from.elapsed()
    );
    let round = if high {
        [(0.0, 1.0), (0.0, 0.1), (0.9, 0.1), (0.9, 1.0)]
    } else {
        [(0.9, 0.0), (0.9, 0.9), (0.0, 0.9), (0.0, 0.0)]
    };
    let (body, face) = sheet_round_a_point(&chart, &round);
    let from = std::time::Instant::now();
    let r = in_order(ask[2] as u8, || read(&body, face, &chart, q, band()));
    println!(
        "pole {ask:?} face to the pole: {} in {:?}",
        say(&r),
        from.elapsed()
    );
}
