//! Review rows of PR 11172: the carrier walk and the ball's walk over a box,
//! against their members. `REVIEW_N` sets how many poses a row draws, and
//! `REVIEW_SEED` and `REVIEW_POSE` choose which.
//!
//! **`review_a_ball_stopped_inside_the_box` is red at the PR's head**: it
//! prints each member that refuses a ball its box shows clear. The others are
//! green, and print what they measured.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr
)]

use super::{Caps, Reading, none_within};
use crate::spline_trim::{Patch, Piece, Rect, Trim, bezier_cells};
use geom::NurbsSurface;
use geom_core::spline::KnotVector;
use geom_core::test_support::members::{Draw, Tally, band, trial};
use geom_core::{Decide, Interval, Point3, Real, Tol};

fn knots(degree: usize, inner: &[f64]) -> KnotVector {
    let end = |x: f64| core::iter::repeat_n(x, degree + 1);
    let all = end(0.0).chain(inner.iter().copied()).chain(end(1.0));
    KnotVector::clamped(all.collect(), degree).unwrap()
}

/// A wall of degrees `(ku, 1 or 2)`, whose control point `i` moves by
/// `rate[i] * p` in each axis.
#[derive(Clone, Debug)]
struct Wall {
    ku: (usize, Vec<f64>),
    kv: (usize, Vec<f64>),
    net: Vec<[f64; 3]>,
    rate: Vec<[f64; 3]>,
    weights: Vec<f64>,
}

impl Wall {
    fn at<S: Decide<Value = S>>(&self, p: S) -> NurbsSurface<S> {
        // Each coordinate is its own index past 1000, read back by the lift.
        let tag = |i: usize| Point3::from_array([0, 1, 2].map(|k| (1000 + 3 * i + k) as f64));
        NurbsSurface::new(
            knots(self.ku.0, &self.ku.1),
            knots(self.kv.0, &self.kv.1),
            (0..self.net.len()).map(tag).collect(),
            self.weights.clone(),
        )
        .unwrap()
        .fixture_at(|x: f64| {
            if x < 999.0 {
                return S::from_f64(x);
            }
            let n = x as usize - 1000;
            let (c, r) = (self.net[n / 3][n % 3], self.rate[n / 3][n % 3]);
            if r == 0.0 {
                S::from_f64(c)
            } else {
                S::from_f64(c) + S::from_f64(r) * p
            }
        })
    }
}

fn share(draw: &mut Draw) -> f64 {
    f64::from((draw.word() % 100_003) as u32) / 100_003.0
}

fn span(draw: &mut Draw, lo: f64, hi: f64) -> f64 {
    lo + (hi - lo) * share(draw)
}

fn random_wall(draw: &mut Draw) -> Wall {
    let pu = draw.pick(&[1, 1, 2, 3]);
    let pv = draw.pick(&[1, 1, 2]);
    let iu = draw.pick(&[None, None, Some(0.4), Some(0.5)]);
    let ku: Vec<f64> = iu.into_iter().collect();
    let (nu, nv) = (pu + 1 + ku.len(), pv + 1);
    let bend = draw.pick(&[0.0, 0.1, 0.6, 1.5]);
    let rational = draw.pick(&[false, true]);
    let moves = draw.pick(&[0, 1, 2, 3]);
    let corner = (draw.word() % (nu * nv) as u64) as usize;
    let (mut net, mut rate, mut weights) = (vec![], vec![], vec![]);
    for i in 0..nu {
        for j in 0..nv {
            let (x, y) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
            net.push([x, y, 10.0 + bend * span(draw, -0.5, 0.5)]);
            let one = i * nv + j == corner;
            rate.push(match moves {
                0 => [0.0, 0.0, 1.0],
                1 => [0.0, 0.0, f64::from(u8::from(one))],
                2 => [
                    span(draw, -1.0, 1.0),
                    span(draw, -1.0, 1.0),
                    span(draw, -1.0, 1.0),
                ],
                _ => [x, y, 0.0],
            });
            weights.push(if rational { span(draw, 0.5, 2.0) } else { 1.0 });
        }
    }
    Wall {
        ku: (pu, ku),
        kv: (pv, vec![]),
        net,
        rate,
        weights,
    }
}

fn rect_run<S: Decide<Value = S>>(u: (f64, f64), v: (f64, f64)) -> Vec<Piece<S>> {
    let at = [(u.0, v.0), (u.1, v.0), (u.1, v.1), (u.0, v.1)]
        .map(|(u, v)| [S::from_f64(u), S::from_f64(v), S::from_f64(1.0)]);
    (0..4)
        .map(|i| Piece::segment(at[i], at[(i + 1) % 4]))
        .collect()
}

#[derive(Clone, Debug)]
struct Cut {
    outer: [(f64, f64); 2],
    hole: Option<[(f64, f64); 2]>,
}

fn trim<S: Decide<Value = S>>(cut: &Cut) -> Trim<S> {
    let mut run = rect_run::<S>(cut.outer[0], cut.outer[1]);
    if let Some(h) = cut.hole {
        run.extend(rect_run::<S>(h[0], h[1]));
    }
    let unit = Rect {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
    };
    let zero = S::from_f64(0.0);
    Trim::from_pieces(run, unit, [zero; 2], [None, None], Caps::READ.pieces).unwrap()
}

fn cuts() -> Vec<Cut> {
    vec![
        Cut {
            outer: [(0.2, 0.8), (0.3, 0.7)],
            hole: None,
        },
        Cut {
            outer: [(0.0, 1.0), (0.0, 1.0)],
            hole: None,
        },
        Cut {
            outer: [(0.0, 0.7), (0.0, 1.0)],
            hole: Some([(0.25, 0.45), (0.3, 0.6)]),
        },
        Cut {
            outer: [(0.1, 0.9), (0.1, 0.9)],
            hole: Some([(0.3, 0.7), (0.3, 0.7)]),
        },
    ]
}

fn placed<S: Decide<Value = S>>(
    wall: &Wall,
    cut: &Cut,
    p: S,
    q: [f64; 3],
    qr: [f64; 3],
) -> Option<&'static str> {
    let band = band(Tol::witness());
    let (chart, trim) = (wall.at(p), trim::<S>(cut));
    let cells = bezier_cells(&chart).unwrap();
    let place = |r| trim.place(&cells, r, band);
    let q = Point3::from_array([0, 1, 2].map(|k| {
        if qr[k] == 0.0 {
            S::from_f64(q[k])
        } else {
            S::from_f64(q[k]) + S::from_f64(qr[k]) * p
        }
    }));
    match super::carrier_walk(&chart, &cells, q, band, Caps::READ, place) {
        Reading::In(_) => Some("in"),
        Reading::Out => Some("out"),
        Reading::OffCarrier => Some("off"),
        Reading::Unsettled(_) => None,
    }
}

fn clear<S: Decide<Value = S>>(wall: &Wall, cut: &Cut, p: S, q: [f64; 3], r: S) -> Option<()> {
    let cells: Vec<Patch<S>> = bezier_cells(&wall.at(p)).unwrap();
    let q = Point3::from_array(q.map(S::from_f64));
    none_within(&cells, &trim(cut), (q, r), band(Tol::witness())).then_some(())
}

fn reach<O: PartialEq>(
    half: f64,
    bis: bool,
    draw: &mut Draw,
    tol: Tol,
    member: impl Fn(f64) -> Option<O>,
) -> f64 {
    if !bis {
        return half;
    }
    let first = member(0.0);
    // The first turn on either side.
    let far = [half, -half].into_iter().find(|p| member(*p) != first);
    let Some(far) = far else { return half };
    let (mut held, mut past) = (0.0, far);
    while (past - held).abs() > 1e-6 * tol.eps() {
        let mid = 0.5 * (held + past);
        if member(mid) == first {
            held = mid
        } else {
            past = mid
        }
    }
    draw.pick(&[held, past]).abs()
}

fn runs(n: usize) -> usize {
    std::env::var("REVIEW_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(n)
}

/// The carrier walk, drawn widely: dyadic chart points as well as others.
#[test]
fn review_the_carrier_walk_over_boxes() {
    let tol = Tol::witness();
    let mut draw = Draw(0x11172);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    let mut total = (std::time::Duration::ZERO, std::time::Duration::ZERO);
    let seed = std::env::var("REVIEW_SEED")
        .ok()
        .map_or(0, |s| s.parse::<u64>().unwrap());
    draw.0 = draw.0.wrapping_add(seed.wrapping_mul(0x1234_5677));
    let mut slowest = (std::time::Duration::ZERO, String::new());
    for n in 0..runs(60) {
        let wall = random_wall(&mut draw);
        let cut = cuts()[(draw.word() % 4) as usize].clone();
        let grid = [0.0, 0.25, 0.5, 0.75, 1.0, 0.125, 0.375];
        let edge = [0.2, 0.8, 0.3, 0.7, 0.45, 0.6, 0.1, 0.9];
        let one = |d: &mut Draw| match d.pick(&[0, 1, 2]) {
            0 => d.pick(&grid),
            1 => (d.pick(&edge) + d.near(tol)).clamp(0.0, 1.0),
            _ => share(d),
        };
        let (u, v) = (one(&mut draw), one(&mut draw));
        let s = wall.at(0.0_f64).eval(u, v);
        let q = [s.x, s.y, s.z + draw.near(tol)];
        let qr = if draw.pick(&[true, false, false]) {
            [0.0, 0.0, 1.0]
        } else {
            [0.0; 3]
        };
        let member = |p: f64| placed(&wall, &cut, p, q, qr);
        let half = draw.pick(&[0.1, 0.6, 3.0, 12.0, 40.0, 1e3]) * tol.eps();
        let half = reach(half, n % 2 == 0, &mut draw, tol, member);
        let before = (tally.answered, tally.open);
        let mut got = None;
        let clock = std::time::Instant::now();
        let mut took = clock.elapsed();
        let what = || {
            format!(
                "#{n} {wall:?} {cut:?} uv {:?} q {q:?} qr {qr:?} ±{half:e}",
                (u, v)
            )
        };
        trial(
            &mut tally,
            (half, tol),
            |p| {
                got = placed(&wall, &cut, p, q, qr);
                took = clock.elapsed();
                got
            },
            member,
            what,
        );
        let how = if tally.answered > before.0 {
            "closed"
        } else if tally.open > before.1 {
            "open"
        } else {
            "none"
        };
        *said.entry((how, got)).or_insert(0) += 1;
        if took.as_millis() > 1500 {
            eprintln!("SLOW box {took:?} {got:?} {}", what());
        }
        let clock = std::time::Instant::now();
        let one = member(0.0);
        let point = clock.elapsed();
        if point.as_millis() > 1500 {
            eprintln!("SLOW f64 {point:?} {one:?} {}", what());
        }
        total.0 += took;
        total.1 += point;
        if took > slowest.0 {
            slowest = (took, what());
        }
    }
    eprintln!(
        "total {total:?} {said:?}\nslowest {slowest:?}\nanswered {} open {} parted {} beside {} wrong {} refused {} certified past {}",
        tally.answered,
        tally.open,
        tally.parted,
        tally.beside,
        tally.wrong,
        tally.refused,
        tally.certified_past_a_refusal
    );
    for s in &tally.shown {
        eprintln!("SHOWN {s}\n");
    }
    assert_eq!((tally.wrong, tally.refused), (0, 0));
}

/// A ball whose stop falls inside the box: a member stops at a cell that the
/// box, whose cells are the wider, quarters on.
#[test]
fn review_a_ball_stopped_inside_the_box() {
    let tol = Tol::witness();
    let esc = band(tol).escalate();
    let mut draw = Draw(0x11173);
    let mut tally = Tally::default();
    let mut hits = 0;
    let seed = std::env::var("REVIEW_SEED")
        .ok()
        .map_or(0, |s| s.parse::<u64>().unwrap());
    draw.0 = draw.0.wrapping_add(seed.wrapping_mul(0x1234_5677));
    for n in 0..runs(700) {
        let wall = random_wall(&mut draw);
        let cut = cuts()[(draw.word() % 4) as usize].clone();
        // A cell some levels down, and a place about its box's corner.
        let mut cells = bezier_cells(&wall.at(0.0_f64)).unwrap();
        let mut cell = cells.swap_remove((draw.word() % cells.len() as u64) as usize);
        for _ in 0..draw.pick(&[1, 2, 3, 4, 5]) {
            let ((a, b), (c, d)) = cell.quartered();
            cell = [a, b, c, d]
                .into_iter()
                .nth((draw.word() % 4) as usize)
                .unwrap();
        }
        let e = cell.size().extent;
        let grows = draw.pick(&[0.0, 0.0, 1.0]);
        let half = draw.pick(&[0.6, 10.0, 1e3, 1e4]) * tol.eps();
        let r = 2.0 * e - esc + draw.pick(&[-1.0, 0.0, 1.0]) * share(&mut draw) * half;
        if r < 0.0 {
            continue;
        }
        let (u, v) = cell.rect.centre();
        let s = wall.at(0.0_f64).eval(u, v);
        // A way off it, at about the ball's edge.
        let d = [
            span(&mut draw, -1.0, 1.0),
            span(&mut draw, -1.0, 1.0),
            span(&mut draw, -1.0, 1.0),
        ];
        let l = d.iter().map(|x| x * x).sum::<f64>().sqrt();
        let far = r * span(&mut draw, 1.0, 1.5);
        let q = [
            s.x + d[0] / l * far,
            s.y + d[1] / l * far,
            s.z + d[2] / l * far,
        ];
        let member = |p: f64| clear(&wall, &cut, p, q, r + grows * p);
        let what = || format!("#{n} {wall:?} {cut:?} q {q:?} r {r:e} grows {grows} ±{half:e}");
        trial(
            &mut tally,
            (half, tol),
            |p| {
                clear(
                    &wall,
                    &cut,
                    p,
                    q,
                    if grows == 0.0 {
                        Interval::from_f64(r)
                    } else {
                        Interval::from_f64(r) + p
                    },
                )
            },
            member,
            what,
        );
        hits += 1;
        // A member that refuses what the box shows, written out.
        let ball = |p: Interval| Interval::from_f64(r) + Interval::from_f64(grows) * p;
        let asked = |work: &dyn Fn() -> Option<()>| {
            let bracket = geom_core::k_stats::Bracket::open();
            let got = work();
            (got, bracket.finish())
        };
        let (wide, record) = asked(&|| {
            let p = Interval::from_bounds(-half, half);
            clear(&wall, &cut, p, q, ball(p))
        });
        if wide.is_none() || !record.escalations.is_empty() {
            continue;
        }
        let refuse: Vec<f64> = (-4..=4)
            .map(|k| half * f64::from(k) / 4.0)
            .filter(|p| member(*p).is_none())
            .collect();
        if refuse.is_empty() {
            continue;
        }
        let (mid, own) = asked(&|| member(0.0));
        eprintln!(
            "REFUSED by {refuse:?}; the middle {mid:?}, its record the box's: {}; the box's verdicts {}, the cell's extent {e:e}, {}\n",
            own.verdicts == record.verdicts && own.escalations.is_empty(),
            record.verdicts.len(),
            what()
        );
    }
    eprintln!(
        "{hits} answered {} open {} parted {} beside {} wrong {} refused {} certified past {}",
        tally.answered,
        tally.open,
        tally.parted,
        tally.beside,
        tally.wrong,
        tally.refused,
        tally.certified_past_a_refusal
    );
    for s in &tally.shown {
        eprintln!("SHOWN {s}\n");
    }
    assert_eq!((tally.wrong, tally.refused), (0, 0));
}

/// Answers and records at `f64` and over boxes, printed to be compared
/// between builds and between switches.
#[test]
fn review_what_the_walks_say() {
    let tol = Tol::witness();
    let mut draw = Draw(0x11174);
    let half = 3.0 * tol.eps();
    let (mut fine, mut boxed) = (std::time::Duration::ZERO, std::time::Duration::ZERO);
    for n in 0..runs(150) {
        let wall = random_wall(&mut draw);
        let cut = cuts()[(draw.word() % 4) as usize].clone();
        let (u, v) = (share(&mut draw), share(&mut draw));
        let s = wall.at(0.0_f64).eval(u, v);
        let q = [s.x, s.y, s.z + draw.near(tol)];
        let r = draw.pick(&[0.0, 1e-3, 0.05]);
        let bracket = geom_core::k_stats::Bracket::open();
        let clock = std::time::Instant::now();
        let got = (
            placed(&wall, &cut, 0.0_f64, q, [0.0; 3]),
            clear(&wall, &cut, 0.0_f64, q, r),
        );
        fine += clock.elapsed();
        let log = bracket.finish();
        println!("F64 {n} {got:?} {:?} {:?}", log.verdicts, log.escalations);
        if n % 3 == 0 {
            let p = Interval::from_bounds(-half, half);
            let clock = std::time::Instant::now();
            let got = (
                placed(&wall, &cut, p, q, [0.0; 3]),
                clear(&wall, &cut, p, q, Interval::from_f64(r)),
            );
            boxed += clock.elapsed();
            println!("BOX {n} {got:?}");
        }
    }
    eprintln!("f64 {fine:?} box {boxed:?}");
}

/// The size at scalars and nets a wall seldom has.
#[test]
fn review_odd_sizes() {
    use geom_core::{Dual, Sym};
    let wall = |z: f64| Wall {
        ku: (1, vec![]),
        kv: (1, vec![]),
        net: vec![
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, z],
        ],
        rate: vec![[0.0; 3], [0.0; 3], [0.0; 3], [0.0, 0.0, 1.0]],
        weights: vec![1.0, 1.0, 1.0, 1.0],
    };
    let one = |w: &Wall, p: Interval| {
        let c = bezier_cells(&w.at(p)).unwrap().swap_remove(0);
        let s = c.size();
        eprintln!(
            "{p:?}: {s:?} spent(0) {} spent(1e-9) {} floor {:?}",
            s.spent(0.0),
            s.spent(1e-9),
            c.floor(Point3::from_array([0.5, 0.5, 3.0].map(Interval::from_f64)))
        );
    };
    one(&wall(1.5), Interval::from_f64(0.0));
    one(&wall(1.5), Interval::from_bounds(-1e-9, 1e-9));
    one(&wall(1.5), Interval::from_bounds(-1e300, 1e300));
    one(
        &wall(1.5),
        Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY),
    );
    one(&wall(1.5), Interval::from_f64(f64::NAN));
    let flat = Wall {
        net: vec![[1.0; 3]; 4],
        ..wall(1.5)
    };
    let c = bezier_cells(&flat.at(0.0_f64)).unwrap().swap_remove(0);
    eprintln!(
        "coincident f64 {:?} spent(0) {}",
        c.size(),
        c.size().spent(0.0)
    );
    let flat = Wall {
        net: vec![[1.0; 3]; 4],
        rate: vec![[0.0; 3]; 4],
        ..wall(1.5)
    };
    one(&flat, Interval::from_f64(0.0));
    one(
        &Wall {
            weights: vec![0.7, 1.3, 0.9, 1.1],
            ..wall(1.5)
        },
        Interval::from_f64(0.0),
    );
    // Quartering narrows an enclosure too, where one corner alone moves.
    let mut cell = bezier_cells(&wall(1.5).at(Interval::from_bounds(-0.5, 0.5)))
        .unwrap()
        .swap_remove(0);
    for level in 0..5 {
        let size = cell.size();
        eprintln!(
            "corner moves, level {level}: {size:?} spent {}",
            size.spent(1e-9)
        );
        cell = cell.quartered().0.0;
    }
    let sym = wall(1.5).at(0.0_f64).fixture_at(Sym::<Interval>::from_f64);
    let s = bezier_cells(&sym).unwrap()[0].size();
    eprintln!("sym {s:?}");
    let dual = wall(1.5).at(0.0_f64).fixture_at(Dual::<Interval>::from_f64);
    let dual = dual.value_view();
    eprintln!("dual {:?}", bezier_cells(&dual).unwrap()[0].size());
}

/// The hull holds every member's cell, sampled, down many quarterings, and
/// the member's size is no more than the box's.
#[test]
fn review_the_hull_holds_every_member() {
    let tol = Tol::witness();
    let mut draw = Draw(0x11175);
    let (mut asked, mut short) = (0, 0);
    for _ in 0..runs(150) {
        let wall = random_wall(&mut draw);
        let half = draw.pick(&[0.0, 1e-9, 1e-6, 1e-3, 0.1]);
        let mut wide = bezier_cells(&wall.at(Interval::from_bounds(-half, half)))
            .unwrap()
            .swap_remove(0);
        let ps = [-half, -0.37 * half, 0.0, half];
        let mut ones = ps.map(|p| bezier_cells(&wall.at(p)).unwrap().swap_remove(0));
        for _ in 0..12 {
            let quarter = (draw.word() % 4) as usize;
            let size = wide.size();
            for (one, p) in ones.iter().zip(ps) {
                asked += 1;
                let own = one.size().extent;
                if own > size.extent {
                    short += 1;
                    assert!(
                        own <= size.extent * (1.0 + 4.0 * f64::EPSILON),
                        "{own} {size:?} {p}"
                    );
                }
                // The chart itself, about the net's centre.
                let (u, v) = (
                    span(&mut draw, one.rect.u.0, one.rect.u.1),
                    span(&mut draw, one.rect.v.0, one.rect.v.1),
                );
                let at = wall.at(p).eval(u, v);
                let gap = wide.floor(Point3::from_array(
                    [at.x, at.y, at.z].map(Interval::from_f64),
                ));
                let lo = geom_core::spline::SpanLocate::structure_ends(gap.value())
                    .unwrap()
                    .lo();
                assert!(lo <= 1e-13, "{lo} at {p} {wall:?}");
            }
            let take = |c: &Patch<f64>| {
                let ((a, b), (d, e)) = c.quartered();
                [a, b, d, e].into_iter().nth(quarter).unwrap()
            };
            ones = [0, 1, 2, 3].map(|i| take(&ones[i]));
            let ((a, b), (d, e)) = wide.quartered();
            wide = [a, b, d, e].into_iter().nth(quarter).unwrap();
        }
    }
    let _ = tol;
    eprintln!("asked {asked}, a member's size over the box's by a rounding {short}");
}

/// The walk's cost where many cells are kept: a pole, a thin wall, a fold.
#[test]
fn review_the_walks_cost() {
    let eps = Tol::witness().eps();
    let flat = |x: [[f64; 3]; 4]| Wall {
        ku: (1, vec![]),
        kv: (1, vec![]),
        net: x.to_vec(),
        rate: vec![[0.0, 0.0, 1.0]; 4],
        weights: vec![1.0; 4],
    };
    let poses = [
        (
            "pole",
            flat([
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
            ]),
            [0.0, 0.0, 0.0],
        ),
        (
            "thin",
            flat([
                [0.0, 0.0, 0.0],
                [0.0, 1e-8, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1e-8, 0.0],
            ]),
            [0.5, 0.0, 0.0],
        ),
        (
            "thin off",
            flat([
                [0.0, 0.0, 0.0],
                [0.0, 1e-8, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1e-8, 0.0],
            ]),
            [0.5, 0.0, 5e-9],
        ),
        (
            "long",
            flat([
                [0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [1e4, 0.0, 0.0],
                [1e4, 1.0, 0.0],
            ]),
            [3e3 + 0.1, 0.4, 5e-9],
        ),
        (
            "off",
            flat([
                [0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.3],
            ]),
            [0.31, 0.47, 0.31 * 0.47 * 0.3 + 5e-9],
        ),
        (
            "on",
            flat([
                [0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.3],
            ]),
            [0.31, 0.47, 0.31 * 0.47 * 0.3],
        ),
    ];
    let cut = &cuts()[1];
    let only = std::env::var("REVIEW_POSE").unwrap_or_default();
    for (name, wall, q) in poses.iter().filter(|(n, ..)| only.is_empty() || *n == only) {
        for half in [-1.0, 0.0, 0.1, 0.6, 1.0, 3.0, 5.0, 9.0, 12.0, 100.0] {
            let clock = std::time::Instant::now();
            let got = if half < 0.0 {
                placed(wall, cut, 0.0_f64, *q, [0.0; 3])
            } else {
                placed(
                    wall,
                    cut,
                    Interval::from_bounds(-half * eps, half * eps),
                    *q,
                    [0.0; 3],
                )
            };
            let took = clock.elapsed();
            let clock = std::time::Instant::now();
            let ball = if half < 0.0 {
                clear(wall, cut, 0.0_f64, *q, 0.0)
            } else {
                clear(
                    wall,
                    cut,
                    Interval::from_bounds(-half * eps, half * eps),
                    *q,
                    Interval::from_f64(0.0),
                )
            };
            eprintln!(
                "{name} {half}: {got:?} {took:?}; ball {ball:?} {:?}",
                clock.elapsed()
            );
        }
    }
}

/// A trim whose corners move with the box too, and points at the centres the
/// quartering visits: what is said in, out or clear holds at every member,
/// and of the member's own face, sampled.
#[test]
fn review_a_moving_trim_and_quarter_centres() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut draw = Draw(0x11176);
    let mut tallies = [Tally::default(), Tally::default()];
    let mut said = std::collections::BTreeMap::new();
    for n in 0..runs(200) {
        let wall = random_wall(&mut draw);
        let base = cuts()[(draw.word() % 2) as usize].outer;
        let rates: Vec<f64> = (0..8).map(|_| draw.pick(&[0.0, 1.0, -1.0, 0.3])).collect();
        let still = draw.pick(&[true, false]) || base[0].0 == 0.0;
        fn cut<S: Decide<Value = S>>(
            base: [(f64, f64); 2],
            rates: &[f64],
            still: bool,
            p: S,
        ) -> Trim<S> {
            let [u, v] = base;
            let at = [(u.0, v.0), (u.1, v.0), (u.1, v.1), (u.0, v.1)];
            let at: Vec<_> = at
                .iter()
                .enumerate()
                .map(|(i, &(u, v))| {
                    let go = |x: f64, r: f64| {
                        if still || r == 0.0 {
                            S::from_f64(x)
                        } else {
                            S::from_f64(x) + S::from_f64(r) * p
                        }
                    };
                    [
                        go(u, rates[2 * i]),
                        go(v, rates[2 * i + 1]),
                        S::from_f64(1.0),
                    ]
                })
                .collect();
            let run = (0..4)
                .map(|i| Piece::segment(at[i], at[(i + 1) % 4]))
                .collect();
            let unit = Rect {
                u: (0.0, 1.0),
                v: (0.0, 1.0),
            };
            let zero = S::from_f64(0.0);
            Trim::from_pieces(run, unit, [zero; 2], [None, None], Caps::READ.pieces).unwrap()
        }
        fn walk<S: Decide<Value = S>>(
            chart: &NurbsSurface<S>,
            trim: &Trim<S>,
            q: [f64; 3],
        ) -> Option<&'static str> {
            let band = band(Tol::witness());
            let cells = bezier_cells(chart).unwrap();
            let q = Point3::from_array(q.map(S::from_f64));
            match super::carrier_walk(chart, &cells, q, band, Caps::READ, |r| {
                trim.place(&cells, r, band)
            }) {
                Reading::In(_) => Some("in"),
                Reading::Out => Some("out"),
                Reading::OffCarrier => Some("off"),
                Reading::Unsettled(_) => None,
            }
        }
        // A centre of a quarter some levels down.
        let level = f64::from(1_u32 << draw.pick(&[1_u32, 2, 3, 4]));
        let odd = |d: &mut Draw| ((d.word() % (level as u64 / 2).max(1)) * 2 + 1) as f64 / level;
        let (u, v) = (odd(&mut draw), odd(&mut draw));
        let s = wall.at(0.0_f64).eval(u, v);
        let half = draw.pick(&[0.0, 0.01, 0.1, 0.4]) * eps;
        let q = [s.x, s.y, s.z];
        let got = std::cell::Cell::new(None);
        let before = tallies[0].answered;
        trial(
            &mut tallies[0],
            (half, tol),
            |p| {
                got.set(walk(&wall.at(p), &cut(base, &rates, still, p), q));
                got.get()
            },
            |p| walk(&wall.at(p), &cut(base, &rates, still, p), q),
            || {
                format!(
                    "#{n} {base:?} still {still} {rates:?} uv {:?} {wall:?} ±{half:e}",
                    (u, v)
                )
            },
        );
        *said
            .entry((tallies[0].answered > before, got.get()))
            .or_insert(0) += 1;
        // A ball about the trim's right edge.
        let v = span(&mut draw, 0.35, 0.65);
        let half = draw.pick(&[1e-9, 1e-6, 1e-4, 1e-3]);
        let r = draw.pick(&[1e-3, 0.01, 0.05]);
        let mut u = base[0].1 + r * span(&mut draw, 0.5, 2.0);
        if u > 1.0 {
            u = 1.0;
        }
        let s = wall.at(0.0_f64).eval(u, v);
        let q = [s.x, s.y, s.z + draw.near(tol)];
        let ball = |p: f64| {
            let cells = bezier_cells(&wall.at(p)).unwrap();
            none_within(
                &cells,
                &cut(base, &rates, still, p),
                (Point3::from_array(q), r),
                band(tol),
            )
            .then_some(())
        };
        let before = tallies[1].answered;
        trial(
            &mut tallies[1],
            (half, tol),
            |p| {
                let cells = bezier_cells(&wall.at(p)).unwrap();
                none_within(
                    &cells,
                    &cut(base, &rates, still, p),
                    (
                        Point3::from_array(q.map(Interval::from_f64)),
                        Interval::from_f64(r),
                    ),
                    band(tol),
                )
                .then_some(())
            },
            ball,
            || {
                format!(
                    "BALL #{n} {base:?} still {still} {rates:?} q {q:?} r {r} {wall:?} ±{half:e}"
                )
            },
        );
        if tallies[1].answered > before {
            for p in [-half, 0.0, half] {
                let chart = wall.at(p);
                let c = |i: usize, x: f64| if still { x } else { x + rates[i] * p };
                let [bu, bv] = base;
                let corners = [
                    [c(0, bu.0), c(1, bv.0)],
                    [c(2, bu.1), c(3, bv.0)],
                    [c(4, bu.1), c(5, bv.1)],
                    [c(6, bu.0), c(7, bv.1)],
                ];
                for i in 0..=30 {
                    for j in 0..=30 {
                        let (a, b) = (f64::from(i) / 30.0, f64::from(j) / 30.0);
                        let mix = |k: usize| {
                            (1.0 - b) * ((1.0 - a) * corners[0][k] + a * corners[1][k])
                                + b * ((1.0 - a) * corners[3][k] + a * corners[2][k])
                        };
                        let (x, y) = (mix(0).clamp(0.0, 1.0), mix(1).clamp(0.0, 1.0));
                        let d = (chart.eval(x, y) - Point3::from_array(q)).norm();
                        assert!(d > r, "a point of the face in a clear ball: {d} {r} at {p}");
                    }
                }
            }
        }
    }
    eprintln!("walk said {said:?}");
    for t in &tallies {
        eprintln!(
            "answered {} open {} parted {} beside {} wrong {} refused {} certified past {}",
            t.answered, t.open, t.parted, t.beside, t.wrong, t.refused, t.certified_past_a_refusal
        );
        for s in &t.shown {
            eprintln!("SHOWN {s}\n");
        }
    }
}
