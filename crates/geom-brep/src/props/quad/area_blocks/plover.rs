//! Reviewer probes of the area rule. Print; Python judges the exact ones.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    unused
)]
use super::*;
use geom_core::test_support::RawEnds as _;

pub struct Rng(u64);
impl Rng {
    fn from_seed(s: u64) -> Self {
        Self(s)
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn log_uniform(&mut self, a: f64, b: f64) -> f64 {
        self.range(a.ln(), b.ln()).exp()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

type P = (f64, f64);

fn loop_chords(l: &[P]) -> Vec<Chord> {
    l.iter()
        .copied()
        .zip(l.iter().copied().cycle().skip(1))
        .filter(|(a, b)| a != b)
        .collect()
}
fn exact_region(loops: &[Vec<P>]) -> Region {
    let chords: Vec<Chord> = loops.iter().flat_map(|l| loop_chords(l)).collect();
    let pieces = chords
        .iter()
        .map(|(a, b)| RegionPiece {
            u: (a.0.min(b.0), a.0.max(b.0)),
            v: (a.1.min(b.1), a.1.max(b.1)),
            lune: 0.0,
            fixed: 0.0,
        })
        .collect();
    Region { chords, pieces }
}
fn star(rng: &mut Rng, n: usize, r0: f64, r1: f64) -> Vec<P> {
    (0..n)
        .map(|k| {
            let t = core::f64::consts::TAU * (k as f64 + 0.3) / n as f64;
            let r = rng.range(r0, r1);
            (0.5 + r * t.cos(), 0.5 + r * t.sin())
        })
        .collect()
}

pub fn plover_covered() {
    let mut rng = Rng::from_seed(0xbeef_0011);
    let hex = |x: f64| format!("{:016x}", x.to_bits());
    for case in 0..4000usize {
        let kind = case % 7;
        let n = 3 + rng.below(8);
        let mut loops: Vec<Vec<P>> = match kind {
            // plain, and grid-snapped (vertical, horizontal, collinear)
            0 => vec![star(&mut rng, n, 0.1, 0.45)],
            1 => vec![
                star(&mut rng, n + 3, 0.1, 0.45)
                    .into_iter()
                    .map(|(a, b)| ((a * 8.0).round() / 8.0, (b * 8.0).round() / 8.0))
                    .collect(),
            ],
            // a hole or two
            2 => {
                let mut h = star(&mut rng, n, 0.02, 0.1);
                h.reverse();
                vec![star(&mut rng, 9, 0.25, 0.45), h]
            }
            // a hole that touches the outer loop at a vertex
            3 => {
                let o = star(&mut rng, 9, 0.3, 0.45);
                let mut h = vec![o[0], (0.5, 0.55), (0.55, 0.5)];
                if shoe(&h) > 0.0 {
                    h.reverse();
                }
                vec![o, h]
            }
            // two lobes sharing a vertex, one loop
            4 => {
                let c = (0.5, rng.range(0.3, 0.7));
                let (a, b) = (rng.range(0.05, 0.3), rng.range(0.05, 0.3));
                vec![vec![
                    c,
                    (0.1, c.1 + a),
                    (0.1, c.1 - b),
                    c,
                    (0.9, c.1 - a),
                    (0.9, c.1 + b),
                ]]
            }
            // a slit walked both ways to a hole
            5 => {
                let mut h = star(&mut rng, n, 0.02, 0.1);
                h.reverse();
                let mut o = star(&mut rng, 9, 0.25, 0.45);
                let h0 = h[0];
                o.push(o[0]);
                o.push(h0);
                o.extend(h[1..].iter().copied());
                o.push(h0);
                vec![o]
            }
            // near-vertical chords
            _ => {
                let x = rng.range(0.2, 0.8);
                let d = rng.log_uniform(1e-300, 1e-8);
                vec![vec![
                    (0.0, 0.1),
                    (x, 0.1),
                    (x + d, rng.range(0.3, 0.6)),
                    (x, 0.9),
                    (d, 0.8),
                ]]
            }
        };
        if rng.below(2) == 0 {
            for l in &mut loops {
                l.reverse();
            }
        }
        let far = [0.0, 1e3, -1e6][rng.below(3)];
        if kind != 6 {
            for l in &mut loops {
                for p in l.iter_mut() {
                    p.0 += far;
                    p.1 -= far;
                }
            }
        }
        let region = exact_region(&loops);
        let all: Vec<P> = loops.iter().flatten().copied().collect();
        for _ in 0..6 {
            let mut side = |axis: usize| {
                let of = |p: P| if axis == 0 { p.0 } else { p.1 };
                let at = of(all[rng.below(all.len())]);
                let w = match rng.below(4) {
                    0 => rng.log_uniform(1e-13, 1e-6),
                    _ => rng.log_uniform(1e-3, 0.6),
                };
                match rng.below(4) {
                    0 => (at, at + w),
                    1 => (at - w, at),
                    2 => (at - 0.4 * w, at + 0.6 * w),
                    _ => {
                        let b = of(all[rng.below(all.len())]);
                        if at < b {
                            (at, b)
                        } else if b < at {
                            (b, at)
                        } else {
                            (at, at + w)
                        }
                    }
                }
            };
            let (u, v) = (side(0), side(1));
            if !(u.0 < u.1 && v.0 < v.1) {
                continue;
            }
            let part = RegionPart::of(&region.chords, region.pieces.iter(), u, v);
            let (tag, lo, hi) = match part.covered(u, v) {
                Covered::None => ("N", 0.0, 0.0),
                Covered::Whole { .. } => ("W", 0.0, 0.0),
                Covered::Part { area, .. } => ("P", area.lo(), area.hi()),
            };
            let ls: Vec<String> = loops
                .iter()
                .map(|l| {
                    l.iter()
                        .map(|p| format!("{},{}", hex(p.0), hex(p.1)))
                        .collect::<Vec<_>>()
                        .join(";")
                })
                .collect();
            println!(
                "COV {kind} {tag} {} {} {} {} {} {} {}",
                hex(u.0),
                hex(u.1),
                hex(v.0),
                hex(v.1),
                hex(lo),
                hex(hi),
                ls.join("|")
            );
        }
    }
    // The locator's reaches on cells down to an ulp.
    for _ in 0..20000 {
        let lo = rng.range(-2.0, 2.0) * [1.0, 1e-3, 1e6][rng.below(3)];
        let mut hi = lo;
        for _ in 0..1 + rng.below(6) {
            hi = hi.next_up();
        }
        if rng.below(3) == 0 {
            hi = lo + rng.log_uniform(1e-12, 1.0);
        }
        println!(
            "REACH {} {} {} {} {}",
            hex(lo),
            hex(hi),
            hex(cell_locator(lo, hi)),
            hex(cell_mean_reach(lo, hi)),
            hex(cell_reach(lo, hi))
        );
    }
}

fn shoe(p: &[P]) -> f64 {
    p.iter()
        .zip(p.iter().cycle().skip(1))
        .map(|(a, b)| 0.5 * (a.0 * b.1 - b.0 * a.1))
        .sum()
}
fn half(p: &[P], f: impl Fn(P) -> f64) -> Vec<P> {
    let mut out = vec![];
    for (a, b) in p.iter().zip(p.iter().cycle().skip(1)) {
        let (fa, fb) = (f(*a), f(*b));
        if fa >= 0.0 {
            out.push(*a);
        }
        if fa * fb < 0.0 {
            let t = fa / (fa - fb);
            out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
        }
    }
    out
}
/// ∫ (a u + b v + c) over a polygon.
fn lin(p: &[P], (a, b, c): (f64, f64, f64)) -> f64 {
    let Some(&o) = p.first() else { return 0.0 };
    let f = |q: P| a * q.0 + b * q.1 + c;
    p.windows(2)
        .map(|w| {
            let area = 0.5 * ((w[0].0 - o.0) * (w[1].1 - o.1) - (w[1].0 - o.0) * (w[0].1 - o.1));
            area * (f(o) + f(w[0]) + f(w[1])) / 3.0
        })
        .sum()
}

/// The two sums of a block against `∫|a u + b v + c|` over a boundary that
/// bulges off its polygon.
pub fn plover_sums() {
    let mut rng = Rng::from_seed(0x51_0002);
    let (mut bad, mut n, mut tight, mut cut) = (0, 0, 0.0f64, 0);
    for case in 0..30000 {
        let corners = 3 + rng.below(5);
        let mut coarse = star(&mut rng, corners, 0.1, 0.45);
        if case % 3 == 0 {
            // thinner than its lunes
            let y = 0.5;
            let w = rng.log_uniform(1e-4, 1e-2);
            coarse = vec![(0.1, y), (0.9, y), (0.9, y + w), (0.1, y + w)];
        }
        let bulge = rng.log_uniform(1e-4, 0.05);
        let mut fine: Vec<P> = vec![];
        let mut pieces = vec![];
        for (k, (&a, &b)) in coarse.iter().zip(coarse.iter().cycle().skip(1)).enumerate() {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = (dx * dx + dy * dy).sqrt();
            // thin faces: both long sides bow the same way, so it stays a face
            let s = if case % 3 == 0 {
                [1.0, 0.0, -1.0, 0.0][k] * bulge
            } else {
                rng.range(-1.0, 1.0) * bulge * l
            };
            let mut run = vec![a];
            for i in 1..6 {
                let t = i as f64 / 6.0;
                let h = s * 4.0 * t * (1.0 - t);
                run.push((a.0 + t * dx - dy / l * h, a.1 + t * dy + dx / l * h));
            }
            fine.extend(run.iter().copied());
            run.push(b);
            let lune = shoe(&run).abs() * (1.0 + 1e-12);
            let (mut u, mut v) = ((9.0f64, -9.0f64), (9.0f64, -9.0f64));
            for p in &run {
                u = (u.0.min(p.0), u.1.max(p.0));
                v = (v.0.min(p.1), v.1.max(p.1));
            }
            pieces.push(RegionPiece {
                u,
                v,
                lune,
                fixed: 0.0,
            });
        }
        let mut chords = loop_chords(&coarse);
        if rng.below(2) == 0 {
            for c in &mut chords {
                *c = (c.1, c.0);
            }
        }
        let region = Region { chords, pieces };
        // the density
        let (a, b) = (rng.range(-3.0, 3.0), rng.range(-3.0, 3.0));
        let c = -(a * rng.range(0.1, 0.9) + b * rng.range(0.1, 0.9));
        let g = |p: P| a * p.0 + b * p.1 + c;
        let (u, v) = {
            let mut s = || {
                let lo = rng.range(0.0, 0.8);
                (lo, lo + rng.log_uniform(0.02, 0.9))
            };
            (s(), s())
        };
        let grid = 1usize << rng.below(4);
        let part = RegionPart::of(&region.chords, region.pieces.iter(), u, v);
        let vals = [g((u.0, v.0)), g((u.1, v.0)), g((u.0, v.1)), g((u.1, v.1))];
        let (mn, mx) = vals
            .iter()
            .fold((9e9f64, -9e9f64), |(l, h), x| (l.min(*x), h.max(*x)));
        let hull = if mn <= 0.0 && mx >= 0.0 {
            (0.0, mx.abs().max(mn.abs()))
        } else {
            (mn.abs().min(mx.abs()), mn.abs().max(mx.abs()))
        };
        let bounds = Bounds {
            hull: Interval::from_bounds((hull.0 - 1e-15).max(0.0), hull.1 + 1e-15),
            slope: (a.abs(), b.abs()),
        };
        let (sum, off) = match part.covered(u, v) {
            Covered::None => (None, None),
            Covered::Whole { .. } => (Some(false), None),
            Covered::Part { .. } => (Some(true), Some(part.off())),
        };
        let mut s = Sum::default();
        if let Some(cutp) = sum {
            for cu in pairs(&cuts(u.0, u.1, grid)) {
                for cv in pairs(&cuts(v.0, v.1, grid)) {
                    let cov = if cutp {
                        RegionPart::of(&part.chords, part.pieces.iter().copied(), cu, cv)
                            .covered(cu, cv)
                    } else {
                        Covered::Whole {
                            wound: Interval::zero(),
                        }
                    };
                    if matches!(cov, Covered::None) {
                        continue;
                    }
                    s.add(
                        cu,
                        cv,
                        cov,
                        pt(g((cell_locator(cu.0, cu.1), cell_locator(cv.0, cv.1))).abs()),
                        &bounds,
                    );
                }
            }
        }
        let cells = s.cells.unwrap_or_else(Interval::zero);
        let wound = s.wound.unwrap_or_else(Interval::zero);
        let (read, _) = s.read(off, &bounds);
        let clip = half(
            &half(&half(&half(&fine, |p| p.0 - u.0), |p| u.1 - p.0), |p| {
                p.1 - v.0
            }),
            |p| v.1 - p.1,
        );
        let truth =
            lin(&half(&clip, g), (a, b, c)).abs() + lin(&half(&clip, |p| -g(p)), (a, b, c)).abs();
        n += 1;
        cut += usize::from(off.is_some());
        let e = 1e-13;
        let w = off.map(|(o, _)| {
            let o = o * bounds.hull.hi();
            (wound.lo() - o, wound.hi() + o)
        });
        let wound_ok = w.is_none_or(|(l, h)| {
            (l - e <= truth && truth <= h + e) || (l - e <= -truth && -truth <= h + e)
        });
        let ok = |x: Interval| x.lo() - e <= truth && truth <= x.hi() + e;
        if !(ok(cells) && ok(read) && wound_ok) {
            bad += 1;
            if bad < 10 {
                println!(
                    "BAD case {case}: truth {truth} cells {cells:?} wound {wound:?} read {read:?} off {off:?} u {u:?} v {v:?} grid {grid}"
                );
            }
        }
        if read.width() > 0.0 {
            let mid = 0.5 * (read.lo() + read.hi());
            tight = tight.max((truth - mid).abs() / (0.5 * read.width()));
        }
    }
    println!("SUMS n={n} cut={cut} bad={bad} tightest use of the width {tight:.4}");
    assert_eq!(bad, 0);
}

/// A rational or polynomial chart of random points read over random trims,
/// refined: does a step ever widen, and does every reading meet every other?
pub fn plover_refines() {
    let mut rng = Rng::from_seed(0x7777);
    for case in 0..24 {
        let (p, q) = (1 + rng.below(3), 1 + rng.below(3));
        let rational = case % 2 == 0;
        let kv = |p: usize| {
            let mut k = vec![0.0; p + 1];
            if case % 4 < 2 {
                k.push(0.37);
            }
            k.extend(vec![1.0; p + 1]);
            KnotVector::clamped(k, p).unwrap()
        };
        let (ku, kv) = (kv(p), kv(q));
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let mut pts = vec![];
        let mut ws = vec![];
        for i in 0..nu {
            for j in 0..nv {
                pts.push([
                    pt(i as f64 / (nu - 1) as f64),
                    pt(j as f64 / (nv - 1) as f64),
                    pt(rng.range(-0.3, 0.3)),
                ]);
                ws.push(if rational {
                    rng.log_uniform(0.03, 30.0)
                } else {
                    1.0
                });
            }
        }
        let net = PatchNet::new(&ku, &kv, &pts, &ws).unwrap();
        let (a, w) = (
            PatchGrid::base(&net.homogeneous()),
            PatchGrid::base(&net.weight_net()),
        );
        let s = PatchGrid::base(&net.positions());
        let (au, av, wu, wv) = (a.deriv_u(), a.deriv_v(), w.deriv_u(), w.deriv_v());
        let (su, sv) = (s.deriv_u(), s.deriv_v());
        let (suu, suv, svv) = (
            su.as_ref().and_then(PatchGrid::deriv_u),
            su.as_ref().and_then(PatchGrid::deriv_v),
            sv.as_ref().and_then(PatchGrid::deriv_v),
        );
        let rect = PatchRect::new((0.0, 1.0, 0.0, 1.0)).unwrap();
        let density = || {
            if rational {
                Density::rational(
                    &net,
                    rect,
                    [
                        Some(&a),
                        au.as_ref(),
                        av.as_ref(),
                        Some(&w),
                        wu.as_ref(),
                        wv.as_ref(),
                    ],
                )
            } else {
                Density::polynomial(
                    &net,
                    rect,
                    [
                        su.as_ref(),
                        sv.as_ref(),
                        suu.as_ref(),
                        suv.as_ref(),
                        svv.as_ref(),
                    ],
                )
            }
        };
        // the disc of radius 0.4 about the middle, `m` chords a quarter
        let disc = |m: usize| -> Result<Region, PropsError> {
            let n = 4 * m;
            let at = |k: usize| {
                let t = core::f64::consts::TAU * (k % n) as f64 / n as f64;
                (0.5 + 0.4 * t.cos(), 0.5 + 0.4 * t.sin())
            };
            let th = core::f64::consts::TAU / n as f64;
            let sag = 0.4 * (1.0 - (th / 2.0).cos()) + 1e-15;
            let chords: Vec<Chord> = (0..n).map(|k| (at(k), at(k + 1))).collect();
            let pieces = chords
                .iter()
                .map(|(a, b)| RegionPiece {
                    u: (a.0.min(b.0) - sag, a.0.max(b.0) + sag),
                    v: (a.1.min(b.1) - sag, a.1.max(b.1) + sag),
                    lune: 0.08 * (th - th.sin()) + 1e-16,
                    fixed: 1e-16,
                })
                .collect();
            Ok(Region { chords, pieces })
        };
        let trimmed = case % 3 != 0;
        let src = AreaSource {
            density: density(),
            region: if trimmed { Some(&disc) } else { None },
            pieces: 1,
            rest: 0.0,
        };
        let mut area = src.read().unwrap();
        let first = area.enclosure();
        let (mut lo, mut hi, mut last, mut spent, mut wider, mut steps) =
            (first.lo(), first.hi(), first.width(), area.spent(), 0, 0);
        let mut predicted = vec![];
        for _ in 0..14 {
            let picks = area.batch(8_000_000usize.saturating_sub(spent));
            if picks.is_empty() {
                break;
            }
            let gain: f64 = area
                .open()
                .filter(|(k, _, _)| picks.contains(k))
                .map(|x| x.1)
                .sum();
            let next = src.refine(&area, &picks).unwrap();
            spent += next.spent();
            let e = next.enclosure();
            if e.width() > last {
                wider += 1;
            }
            predicted.push((last - e.width()) / gain);
            lo = lo.max(e.lo());
            hi = hi.min(e.hi());
            assert!(lo <= hi, "case {case}: readings that do not meet");
            last = e.width();
            area = next;
            steps += 1;
        }
        predicted.sort_by(f64::total_cmp);
        println!(
            "REF {case} ({p},{q}) rational={rational} trimmed={trimmed}: {} -> {last:.3e} in {steps} steps, {spent} work, {wider} wider, taken/promised {:.2}..{:.2}",
            first.width(),
            predicted.first().unwrap_or(&0.0),
            predicted.last().unwrap_or(&0.0)
        );
    }
}
