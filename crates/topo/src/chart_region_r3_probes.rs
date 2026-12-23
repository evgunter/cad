//! Second review's probes of the outline reading (never-merge). Shapes and
//! seeds are this review's own; every row says what it falsifies.

use super::*;
use crate::test_support_fixtures::{FaceGeometry, prism_ops};
use geom_core::k_stats::Bracket;
use geom_core::sym::{ParamSymbol, SymBudget, with_session};
use geom_core::{Interval, Point3, Sym, Tol};
use std::collections::BTreeMap;

type Pts = Vec<(f64, f64)>;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        (self.next() >> 11) % n
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len() as u64) as usize]
    }
}

fn zero() -> f64 {
    Band::linear(Tol::witness()).unwrap().zero()
}

fn turn(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

fn area2(p: &Pts) -> f64 {
    (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            a.0 * b.1 - a.1 * b.0
        })
        .sum()
}

/// Lattice segments meet, ends included.
fn meet(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool {
    let on = |a: (f64, f64), b: (f64, f64), p: (f64, f64)| {
        turn(a, b, p) == 0.0
            && p.0 >= a.0.min(b.0)
            && p.0 <= a.0.max(b.0)
            && p.1 >= a.1.min(b.1)
            && p.1 <= a.1.max(b.1)
    };
    let (s1, s2) = (turn(a, b, c), turn(a, b, d));
    let (s3, s4) = (turn(c, d, a), turn(c, d, b));
    (s1 * s2 < 0.0 && s3 * s4 < 0.0) || on(a, b, c) || on(a, b, d) || on(c, d, a) || on(c, d, b)
}

fn simple(p: &Pts) -> bool {
    let n = p.len();
    for i in 0..n {
        if turn(p[i], p[(i + 1) % n], p[(i + 2) % n]) == 0.0 {
            return false;
        }
        for j in i + 1..n {
            if j == i + 1 || (i == 0 && j == n - 1) {
                continue;
            }
            if meet(p[i], p[(i + 1) % n], p[j], p[(j + 1) % n]) {
                return false;
            }
        }
    }
    true
}

/// A random simple lattice polygon, not convex as a rule, walked CCW.
fn polygon(r: &mut Rng, size: u64, most: u64) -> Pts {
    loop {
        let n = 3 + r.below(most - 2);
        let mut p: Pts = Vec::new();
        for _ in 0..n {
            let q = (r.below(size) as f64, r.below(size) as f64);
            if !p.contains(&q) {
                p.push(q);
            }
        }
        if p.len() >= 3 && simple(&p) {
            if area2(&p) < 0.0 {
                p.reverse();
            }
            return p;
        }
    }
}

/// The outer boundary of a random connected set of cells, which passes twice
/// through a vertex where two cells meet at a corner alone.
fn cells(r: &mut Rng, size: i64, count: usize) -> Pts {
    loop {
        let mut set = vec![(r.below(size as u64) as i64, r.below(size as u64) as i64)];
        while set.len() < count {
            let (x, y) = set[r.below(set.len() as u64) as usize];
            let (dx, dy) = r.pick(&[(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1)]);
            let c = (x + dx, y + dy);
            if c.0 >= 0 && c.1 >= 0 && c.0 < size && c.1 < size && !set.contains(&c) {
                set.push(c);
            }
        }
        // Directed boundary edges, the cell on the left.
        let mut edges: Vec<((i64, i64), (i64, i64))> = Vec::new();
        for &(x, y) in &set {
            for (o, a, b) in [
                ((x, y - 1), (x, y), (x + 1, y)),
                ((x + 1, y), (x + 1, y), (x + 1, y + 1)),
                ((x, y + 1), (x + 1, y + 1), (x, y + 1)),
                ((x - 1, y), (x, y + 1), (x, y)),
            ] {
                if !set.contains(&o) {
                    edges.push((a, b));
                }
            }
        }
        let total = edges.len();
        let first = edges.swap_remove(0);
        let mut path = vec![first];
        while path.last().unwrap().1 != first.0 || edges.iter().any(|e| e.0 == first.0) {
            let (a, b) = *path.last().unwrap();
            let d = (b.0 - a.0, b.1 - a.1);
            // At a pinch turn right, onto the other cell's edge, so that the
            // whole boundary is one loop through the vertex twice.
            let mut next: Vec<usize> = (0..edges.len()).filter(|&i| edges[i].0 == b).collect();
            next.sort_by_key(|&i| {
                let e = (edges[i].1.0 - b.0, edges[i].1.1 - b.1);
                d.0 * e.1 - d.1 * e.0
            });
            let Some(&i) = next.first() else { break };
            path.push(edges.swap_remove(i));
        }
        if path.len() != total {
            continue; // a hole, or a second loop
        }
        let raw: Pts = path.iter().map(|e| (e.0.0 as f64, e.0.1 as f64)).collect();
        let n = raw.len();
        let p: Pts = (0..n)
            .filter(|&i| turn(raw[(i + n - 1) % n], raw[i], raw[(i + 1) % n]) != 0.0)
            .map(|i| raw[i])
            .collect();
        if area2(&p) == 2.0 * count as f64 {
            return p;
        }
    }
}

/// The area two polygons share, by slabs: exact but for rounding.
fn shared(a: &Pts, b: &Pts) -> f64 {
    let mut xs: Vec<f64> = a.iter().chain(b).map(|p| p.0).collect();
    let edges = |p: &Pts| -> Vec<((f64, f64), (f64, f64))> {
        (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).collect()
    };
    let (ea, eb) = (edges(a), edges(b));
    for &(p, q) in &ea {
        for &(r, s) in &eb {
            let den = (q.0 - p.0) * (s.1 - r.1) - (q.1 - p.1) * (s.0 - r.0);
            if den != 0.0 {
                let t = ((r.0 - p.0) * (s.1 - r.1) - (r.1 - p.1) * (s.0 - r.0)) / den;
                if (0.0..=1.0).contains(&t) {
                    xs.push(p.0 + t * (q.0 - p.0));
                }
            }
        }
    }
    xs.sort_by(f64::total_cmp);
    let mut sum = 0.0;
    for w in xs.windows(2) {
        if w[1] - w[0] < 1e-14 {
            continue;
        }
        let x = 0.5 * (w[0] + w[1]);
        let spans = |e: &[((f64, f64), (f64, f64))]| {
            let mut ys: Vec<f64> = e
                .iter()
                .filter(|(p, q)| (p.0 > x) != (q.0 > x))
                .map(|(p, q)| p.1 + (x - p.0) / (q.0 - p.0) * (q.1 - p.1))
                .collect();
            ys.sort_by(f64::total_cmp);
            ys
        };
        let (ya, yb) = (spans(&ea), spans(&eb));
        for i in ya.chunks_exact(2) {
            for j in yb.chunks_exact(2) {
                sum += (i[1].min(j[1]) - i[0].max(j[0])).max(0.0) * (w[1] - w[0]);
            }
        }
    }
    sum
}

fn points<T: geom_core::Real>(p: &Pts) -> Vec<Point2<T>> {
    p.iter()
        .map(|&(x, y)| Point2::new(T::from_f64(x), T::from_f64(y)))
        .collect()
}

fn scaled<T: Decide>(outer: Vec<Point2<T>>, rings: &[Pts]) -> ScaledFace<T> {
    let (outer_2a, outer_p) = loop_measures(&outer);
    ScaledFace {
        outer,
        outer_2a,
        outer_p,
        rings: rings.iter().map(|r| loop_measures(&points(r))).collect(),
    }
}

/// The answer's kind, and how many escalations it left.
type Said = (&'static str, usize);

fn kind(got: &Result<ChartOverlap, ChartRegionError>) -> &'static str {
    match got {
        Ok(ChartOverlap::PositiveArea) => "PositiveArea",
        Ok(ChartOverlap::Empty) => "Empty",
        Err(ChartRegionError::TouchingBoundary) => "TouchingBoundary",
        Err(ChartRegionError::Escalated(_)) => "Escalated",
        Err(ChartRegionError::WitnessSegmentCapExceeded { .. }) => "SegmentCap",
        Err(ChartRegionError::WitnessCellCapExceeded { .. }) => "CellCap",
        Err(_) => "other",
    }
}

fn face<T: crate::props::AtRestPolicy>(p: &[Point2<T>], start: usize) -> (Body<T>, FaceKey) {
    let mut p = p.to_vec();
    let n = p.len();
    p.rotate_left(start % n);
    let mut body = Body::<T>::new();
    let names: Vec<_> = (0..n).map(|i| (i as f64, 0.0)).collect();
    let map = |i: f64, _: f64, z: f64| {
        let at = p[i as usize];
        Point3::new(at.x, at.y, T::from_f64(z))
    };
    let faces = prism_ops(
        &mut body,
        &names,
        (0.0, 1.0),
        map,
        FaceGeometry::Certified,
        Tol::witness(),
    );
    (body, faces.seed.face)
}

// bounds: chart-region — the door under test, at its own bound
fn asked<T: crate::props::AtRestPolicy + geom_brep::ScalarLanes + CertifiedBounds>(
    (a, b): (&[Point2<T>], &[Point2<T>]),
    (i, j): (usize, usize),
    premise: CarrierPremise,
) -> [Said; 2] {
    let band = Band::linear(Tol::witness()).unwrap();
    let ((a, fa), (b, fb)) = (face(a, i), face(b, j));
    let ask = |x: &Body<T>, fx, y: &Body<T>, fy| {
        let bracket = Bracket::open();
        let got = glued_pair_overlap(x, fx, y, fy, premise, band);
        (kind(&got), bracket.finish().escalations.len())
    };
    [ask(&a, fa, &b, fb), ask(&b, fb, &a, fa)]
}

/// **The rule against the area itself** (claims 1 and 2): lattice outlines
/// that touch, cross, nest, pinch and repeat, from every fourth start.
#[test]
fn r3_the_rule_is_the_area_on_lattice_outlines() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut r = Rng(0x9e37_79b9_1234_5677);
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let (mut wrong, mut parted, mut pinched) = (Vec::new(), Vec::new(), 0);
    for k in 0..12_000 {
        let make = |r: &mut Rng| {
            if k % 2 == 0 {
                polygon(r, 5, 9)
            } else {
                let count = 2 + r.below(9) as usize;
                cells(r, 5, count)
            }
        };
        let (mut a, mut b) = (make(&mut r), make(&mut r));
        if k % 4 >= 2 {
            // Off the axes, by a map with no short expansion.
            for p in a.iter_mut().chain(b.iter_mut()) {
                *p = (0.8 * p.0 - 0.6 * p.1 + 0.1 * p.1, 0.6 * p.0 + 0.7 * p.1);
            }
        }
        pinched += usize::from(a.iter().enumerate().any(|(i, p)| a[..i].contains(p)));
        let area = shared(&a, &b);
        let mut said = Vec::new();
        for s in 0..4 {
            let (mut x, mut y) = (a.clone(), b.clone());
            let (i, j) = (
                r.below(x.len() as u64) as usize,
                r.below(y.len() as u64) as usize,
            );
            x.rotate_left(i);
            y.rotate_left(j);
            let (x, y) = (points::<f64>(&x), points::<f64>(&y));
            let (x, y) = if s % 2 == 0 { (x, y) } else { (y, x) };
            let report = match outlines_area(&x, &y, band) {
                Ok(sign) => format!("apart {sign:?}"),
                Err(e) => match e.report {
                    AreaReport::Touching => "touching".to_owned(),
                    AreaReport::Meet { touching } => format!("meet {touching}"),
                    AreaReport::Alike => "alike".to_owned(),
                    AreaReport::Stopped(why) => format!("stopped {why:?}"),
                    AreaReport::Silent => "silent".to_owned(),
                },
            };
            let none = report.starts_with("apart") || report == "touching";
            if none != (area < 1e-9) || report.starts_with("stopped") {
                wrong.push(format!("{a:?} {b:?} {area} {report}"));
            }
            said.push(report);
        }
        said.dedup();
        if said.len() > 1 {
            parted.push(format!("{a:?} {b:?} {said:?}"));
        }
        *seen.entry(said[0].clone()).or_default() += 1;
    }
    println!(
        "R3 rule: {seen:?}, pinched {pinched}, wrong {}, parted {}",
        wrong.len(),
        parted.len()
    );
    for w in wrong.iter().take(5).chain(parted.iter().take(5)) {
        println!("R3   {w}");
    }
    assert!(wrong.is_empty() && parted.is_empty() && pinched > 1000);
}

/// One corner: where it stands, how many zeros it is off, how it moves.
#[derive(Clone, Copy, Debug)]
struct Moved {
    at: (f64, f64),
    off: (f64, f64),
    by: (f64, f64),
}

fn place<T: geom_core::Real>(p: &[Moved], g: T, e: f64) -> Vec<Point2<T>> {
    p.iter()
        .map(|m| {
            let one = |at: f64, off: f64, by: f64| {
                let still = T::from_f64(at + off * e);
                if by == 0.0 {
                    still
                } else {
                    still + g * T::from_f64(by)
                }
            };
            Point2::new(one(m.at.0, m.off.0, m.by.0), one(m.at.1, m.off.1, m.by.1))
        })
        .collect()
}

/// **No silent answer** (claim 4): outlines on a coarse lattice, corners
/// zeros off it and moving against each other over a box, one face in two;
/// each leaf beside its members at `f64` and the area itself.
fn boxes(seed: u64, rounds: usize, premise: CarrierPremise) {
    let e = zero();
    let mut r = Rng(seed);
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let (mut silent, mut thick, mut wrong, mut parted) = (vec![], vec![], vec![], vec![]);
    for k in 0..rounds {
        let shape = |r: &mut Rng| {
            let p = if r.below(2) == 0 {
                polygon(r, 4, 7)
            } else {
                let count = 1 + r.below(5) as usize;
                cells(r, 4, count)
            };
            let whole = r.below(3) == 0;
            let by = (r.pick(&[0.0, 1.0, -1.0, 0.5]), r.pick(&[0.0, 1.0, -1.0]));
            p.into_iter()
                .map(|at| Moved {
                    at,
                    off: (
                        r.pick(&[0.0, 0.0, 0.0, 0.0, 0.4, -0.4, 14.0, -14.0]),
                        r.pick(&[0.0, 0.0, 0.0, 0.0, 0.4, -0.4, 14.0, -14.0]),
                    ),
                    by: if whole || r.below(3) == 0 {
                        by
                    } else {
                        (0.0, 0.0)
                    },
                })
                .collect::<Vec<_>>()
        };
        let (a, b) = (shape(&mut r), shape(&mut r));
        let w = r.pick(&[1e-3, 200.0 * e, 20.0 * e]);
        let (lo, hi) = r.pick(&[(-1.0, 1.0), (0.0, 1.0), (-1.0, 0.0), (0.2, 1.0)]);
        let (lo, hi) = (lo * w, hi * w);
        let start = (r.below(9) as usize, r.below(9) as usize);
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let leaf = with_session(budget, || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("r3_g"));
            let g = Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi);
            asked::<Sym<Interval>>((&place(&a, g, e), &place(&b, g, e)), start, premise)
        })
        .0;
        for (kind, escalated) in leaf {
            *seen
                .entry(format!("{kind}:{}", escalated.min(1)))
                .or_default() += 1;
        }
        if leaf[0].0 == "TouchingBoundary" && leaf[0].1 > 0 && seen["TouchingBoundary:1"] < 6 {
            println!(
                "R3   touching, escalated: #{k} {a:?} {b:?} [{lo:e}, {hi:e}] {start:?} {leaf:?}"
            );
        }
        let what = || format!("#{k} {a:?} {b:?} [{lo:e}, {hi:e}] {start:?} {leaf:?}");
        for t in [0.0, 0.27, 0.5, 0.81, 1.0] {
            let g = lo + t * (hi - lo);
            let (pa, pb) = (place(&a, g, e), place(&b, g, e));
            let f = |p: &[Point2<f64>]| p.iter().map(|p| (p.x, p.y)).collect::<Pts>();
            let area = shared(&f(&pa), &f(&pb));
            let member = asked::<f64>((&pa, &pb), start, premise);
            for ((kind, escalated), (at_f64, _)) in leaf.into_iter().zip(member) {
                let none = matches!(kind, "TouchingBoundary" | "Empty") && escalated == 0;
                if none && at_f64 == "PositiveArea" {
                    silent.push(format!("{} g={g:e} area={area:e}", what()));
                } else if none && area > 1000.0 * e && premise == CarrierPremise::Decided {
                    thick.push(format!("{} g={g:e} area={area:e} f64={at_f64}", what()));
                }
                if kind == "PositiveArea" && area == 0.0 {
                    wrong.push(what());
                }
                if escalated == 0 && kind != at_f64 {
                    parted.push(format!("{} g={g:e} f64={at_f64}", what()));
                }
            }
        }
    }
    println!(
        "R3 boxes {premise:?} seed {seed:x}: {seen:?} silent {} thick {} wrong {} parted {}",
        silent.len(),
        thick.len(),
        wrong.len(),
        parted.len()
    );
    for (n, l) in [
        ("silent", &silent),
        ("thick", &thick),
        ("wrong", &wrong),
        ("parted", &parted),
    ] {
        for w in l.iter().take(3) {
            println!("R3   {n}: {w}");
        }
    }
    assert!(wrong.is_empty() && silent.is_empty() && thick.is_empty());
}

#[test]
fn r3_no_box_of_moving_corners_is_silent_decided() {
    boxes(0x51_7cc1_b727_2202, 900, CarrierPremise::Decided);
}

#[test]
fn r3_no_box_of_moving_corners_is_silent_in_band() {
    boxes(0x2545_f491_4f6c_dd1d, 500, CarrierPremise::InBand);
}

/// A block, and an outline that crosses its top and beside the crossing dips
/// a wide corner `depth` zeros under it, with `extra` corners far away.
fn dipped(depth: f64, extra: usize) -> (Pts, Pts) {
    let a = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
    let mut b = vec![
        (1.0, 4.0 - depth * zero()),
        (3.0, 4.002),
        (3.2, 3.0),
        (3.6, 3.0),
        (3.6, 6.0),
    ];
    for i in 0..extra {
        let x = 3.5 - 4.0 * (i as f64 + 1.0) / (extra as f64 + 2.0);
        b.push((x, if i % 2 == 0 { 5.5 } else { 6.0 }));
    }
    b.extend([(-1.0, 6.0), (-1.0, 4.002)]);
    (a, b)
}

/// **An area main certifies, by how deep a far corner dips** (claim 5). Red
/// at the reviewed head from half a zero either way: the outlines call the
/// dip a touch, measured across the edge, and the walk, which would clip it,
/// is not asked. A corner on the line is no case of this: main refuses it.
#[test]
fn r3_a_dip_beside_a_crossing() {
    let mut lost = 0;
    for extra in [0, 130] {
        for depth in [-0.5, 0.5, 0.9, 3.0, 20.0] {
            let (a, b) = dipped(depth, extra);
            let area = shared(&a, &b);
            let (a, b) = (points::<f64>(&a), points::<f64>(&b));
            let band = Band::linear(Tol::witness()).unwrap();
            let none = kind(&shared_area(
                &scaled(a.clone(), &[]),
                &scaled(b.clone(), &[]),
                false,
                None,
                band,
            ));
            let in_band = asked((&a, &b), (0, 0), CarrierPremise::InBand);
            let decided = asked((&a, &b), (0, 0), CarrierPremise::Decided);
            println!(
                "R3 dip {depth} zeros, {} corners: area {area:.3}; no witness {none}; \
                 in-band premise {in_band:?}; decided {decided:?}",
                b.len()
            );
            lost += usize::from(none != "PositiveArea" || in_band != [("PositiveArea", 0); 2]);
        }
    }
    assert_eq!(lost, 0, "areas lost");
}

/// **Holes** (claim 6): a plate with a hole, and a plug that is loose in it,
/// fills it, laps it, or stands on the plate.
#[test]
fn r3_a_plug_in_a_plates_hole() {
    let band = Band::linear(Tol::witness()).unwrap();
    let sq = |x0: f64, x1: f64| vec![(x0, x0), (x1, x0), (x1, x1), (x0, x1)];
    let plate = scaled(points::<f64>(&sq(0.0, 10.0)), &[sq(4.0, 6.0)]);
    for (what, plug) in [
        ("loose", sq(4.5, 5.5)),
        ("fills", sq(4.0, 6.0)),
        ("laps", sq(3.9, 6.1)),
        ("covers", sq(2.0, 8.0)),
        ("on the plate", sq(1.0, 3.0)),
        ("on the plate, larger than the hole", sq(1.0, 3.9)),
    ] {
        let plug = scaled(points::<f64>(&plug), &[]);
        let bracket = Bracket::open();
        let said = [
            kind(&shared_area(&plate, &plug, false, None, band)),
            kind(&shared_area(&plug, &plate, false, None, band)),
        ];
        println!(
            "R3 plug {what}: {said:?} {}",
            bracket.finish().escalations.len()
        );
    }
}

/// **What the rule itself says from each start** where a run is walked alike
/// and another pair is in band.
#[test]
fn r3_an_alike_run_beside_a_side_in_band() {
    let band = Band::linear(Tol::witness()).unwrap();
    let near = 3.0 * zero();
    let square = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
    let lap = vec![(near, 0.0), (6.0, 0.0), (6.0, 1.0), (near, 1.0)];
    let mut said: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..4 {
        for j in 0..4 {
            let (mut a, mut b) = (square.clone(), lap.clone());
            a.rotate_left(i);
            b.rotate_left(j);
            let (a, b) = (points::<f64>(&a), points::<f64>(&b));
            let middle = |_: &[Point2<f64>], _| Ok::<_, Indeterminate>(Middle::Outside);
            let got = match outline_apart::interiors((&a, &b), middle, |d| d, band) {
                Ok(i) => format!("{i:?}"),
                Err(_) => "undecided".to_owned(),
            };
            *said.entry(got).or_default() += 1;
        }
    }
    println!("R3 alike beside in band: {said:?}");
}

/// The dip of [`dipped`] beside two prongs that no landmark of either trim
/// falls in, so the witness needs its second stage, which is capped. Red at
/// the reviewed head, which refuses `WitnessSegmentCapExceeded`.
#[test]
fn r3_a_dip_beside_two_prongs_of_a_many_cornered_face() {
    let mut lost = 0;
    for extra in [0, 130] {
        for depth in [-0.5, 0.5, 3.0] {
            let (a, mut b) = dipped(depth, extra);
            b.splice(2..4, [(3.2, 3.0), (3.3, 4.5), (3.5, 3.0)]);
            let area = shared(&a, &b);
            let (a, b) = (points::<f64>(&a), points::<f64>(&b));
            let decided = asked((&a, &b), (0, 0), CarrierPremise::Decided);
            println!(
                "R3 prongs {depth} zeros, {} corners: area {area:.3}; decided {decided:?}",
                b.len()
            );
            lost += usize::from(decided != [("PositiveArea", 0); 2]);
        }
    }
    assert_eq!(lost, 0, "areas lost");
}

/// Two outlines that tile a patch of cells, so that they abut along every
/// run they share, and up to two edges of either moved across themselves by
/// `g`, whole or at one end: a lap or a gap past the first shared run.
fn abutting(r: &mut Rng) -> [Vec<Moved>; 2] {
    let (a, b) = loop {
        let (n, m) = (2 + r.below(5) as usize, 2 + r.below(5) as usize);
        let (a, b) = (cells(r, 4, n), cells(r, 4, m));
        let runs = a.iter().filter(|p| b.contains(p)).count();
        if shared(&a, &b) == 0.0 && runs >= 2 {
            break (a, b);
        }
    };
    let mut out = [a, b].map(|p| {
        let still = |at| Moved {
            at,
            off: (0.0, 0.0),
            by: (0.0, 0.0),
        };
        p.into_iter().map(still).collect::<Vec<_>>()
    });
    for _ in 0..1 + r.below(2) {
        let p = &mut out[r.below(2) as usize];
        let n = p.len();
        let i = r.below(n as u64) as usize;
        let j = (i + 1) % n;
        let sign = r.pick(&[1.0, -1.0]);
        let by = if p[i].at.0 == p[j].at.0 {
            (sign, 0.0)
        } else {
            (0.0, sign)
        };
        p[i].by = by;
        if r.below(4) != 0 {
            p[j].by = by;
        }
    }
    out
}

fn abutting_boxes(seed: u64) {
    let e = zero();
    let mut r = Rng(seed);
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let (mut silent, mut parted, mut lapped) = (vec![], vec![], 0);
    for k in 0..260 {
        let [a, b] = abutting(&mut r);
        let w = r.pick(&[1e-3, 200.0 * e]);
        let (lo, hi) = r.pick(&[(-w, w), (0.0, w), (-w, 0.0)]);
        let start = (r.below(12) as usize, r.below(12) as usize);
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let leaf = with_session(budget, || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("r3_g"));
            let g = Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi);
            asked::<Sym<Interval>>(
                (&place(&a, g, e), &place(&b, g, e)),
                start,
                CarrierPremise::Decided,
            )
        })
        .0;
        for (kind, escalated) in leaf {
            *seen
                .entry(format!("{kind}:{}", escalated.min(1)))
                .or_default() += 1;
        }
        let mut laps = false;
        for g in [lo, 0.5 * (lo + hi), hi] {
            let pair = (place(&a, g, e), place(&b, g, e));
            let member = asked::<f64>((&pair.0, &pair.1), start, CarrierPremise::Decided);
            for ((kind, escalated), (at_f64, _)) in leaf.into_iter().zip(member) {
                laps |= at_f64 == "PositiveArea";
                let none = matches!(kind, "TouchingBoundary" | "Empty") && escalated == 0;
                let line = || format!("#{k} {a:?} {b:?} {start:?} g={g:e} {leaf:?} {at_f64}");
                if none && at_f64 == "PositiveArea" {
                    silent.push(line());
                } else if escalated == 0 && kind != at_f64 {
                    parted.push(line());
                }
            }
        }
        lapped += usize::from(laps);
    }
    println!(
        "R3 abutting {seed:x}: {seen:?} lapped {lapped} silent {} parted {}",
        silent.len(),
        parted.len()
    );
    for w in silent.iter().take(2).chain(parted.iter().take(2)) {
        println!("R3   {w}");
    }
    assert!(silent.is_empty() && parted.is_empty());
}

/// Red on main, which answers off the first shared run.
#[test]
fn r3_no_abutting_box_is_silent_1() {
    abutting_boxes(0x1b87_3593_cc9e_2d51);
}

#[test]
fn r3_no_abutting_box_is_silent_2() {
    abutting_boxes(0x7f4a_7c15_85eb_ca6b);
}

#[test]
fn r3_no_abutting_box_is_silent_3() {
    abutting_boxes(0x6c62_272e_07bb_0142);
}
