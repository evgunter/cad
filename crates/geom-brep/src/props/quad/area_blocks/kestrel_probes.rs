//! Review probes: the area rule's cells and sums against exact arithmetic
//! (`tools/kestrel_exact.py` reads the dump), and adversarial densities.
#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]
use super::*;
use geom_core::test_support::RawEnds as _;

fn region(loops: &[Vec<(f64, f64)>], lune: f64) -> Region {
    let mut chords = Vec::new();
    for l in loops {
        for k in 0..l.len() {
            chords.push((l[k], l[(k + 1) % l.len()]));
        }
    }
    let pieces = chords
        .iter()
        .map(|&(a, b): &Chord| RegionPiece {
            u: (a.0.min(b.0), a.0.max(b.0)),
            v: (a.1.min(b.1), a.1.max(b.1)),
            lune,
            fixed: 0.0,
        })
        .collect();
    Region { chords, pieces }
}

fn hex(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

/// Dumps cells of many polygons for the exact oracle.
#[test]
fn dump_covered() {
    let mut rng = test_utils::fuzz::start("kestrel_covered");
    let mut out = String::new();
    for case in 0..4000 {
        // Coordinates on a coarse dyadic grid make coincidences common.
        let kind = case % 8;
        let grid = |r: &mut _, n: usize| -> f64 { below(r, n + 1) as f64 / n as f64 };
        let star = |r: &mut _, c: (f64, f64), lo: f64, hi: f64, rev: bool| {
            let n = 3 + below(r, 8);
            let mut p: Vec<(f64, f64)> = (0..n)
                .map(|k| {
                    let t = core::f64::consts::TAU * k as f64 / n as f64;
                    let q = range(r, lo, hi);
                    (c.0 + q * t.cos(), c.1 + q * t.sin())
                })
                .collect();
            if rev {
                p.reverse();
            }
            p
        };
        let loops: Vec<Vec<(f64, f64)>> = match kind {
            // A star.
            0 => vec![star(&mut rng, (0.5, 0.5), 0.1, 0.5, case % 16 < 8)],
            // A star with a hole wound against it.
            1 => vec![
                star(&mut rng, (0.5, 0.5), 0.35, 0.5, false),
                star(&mut rng, (0.5, 0.5), 0.05, 0.2, true),
            ],
            // Two triangles that touch at a point, one loop.
            2 => {
                let (a, b) = (grid(&mut rng, 4) * 0.4, 0.6 + 0.4 * grid(&mut rng, 4));
                vec![vec![
                    (0.5, 0.5),
                    (a, 0.2),
                    (a, 0.8),
                    (0.5, 0.5),
                    (b, 0.9),
                    (b, 0.1),
                ]]
            }
            // A slit: out and back along one segment, then round.
            3 => vec![vec![
                (0.25, 0.25),
                (0.75, 0.25),
                (0.75, 0.5),
                (1.0, 0.5),
                (0.75, 0.5),
                (0.75, 0.75),
                (0.25, 0.75),
            ]],
            // Rectangles on the cells' own sides.
            4 => {
                let (a, b) = (grid(&mut rng, 8), grid(&mut rng, 8));
                let (c, d) = (grid(&mut rng, 8), grid(&mut rng, 8));
                vec![vec![(a, c), (b, c), (b, d), (a, d)]]
            }
            // Near-vertical chords.
            5 => {
                let t = |r: &mut _| 0.5 + range(r, -1.0, 1.0) * 10f64.powi(-(below(r, 17) as i32));
                vec![vec![
                    (t(&mut rng), 0.1),
                    (0.9, 0.1),
                    (0.9, 0.9),
                    (t(&mut rng), 0.9),
                    (t(&mut rng), 0.6),
                    (t(&mut rng), 0.3),
                ]]
            }
            // Self-crossing, windings up to 2 (the integral alone is checked).
            6 => {
                let n = 4 + below(&mut rng, 5);
                vec![
                    (0..n)
                        .map(|_| (grid(&mut rng, 16), grid(&mut rng, 16)))
                        .collect(),
                ]
            }
            // A star squeezed to one ulp-scale of width beside 1.
            _ => {
                let w = 10f64.powi(-(below(&mut rng, 16) as i32));
                star(&mut rng, (0.0, 0.5), 0.1, 0.5, false)
                    .into_iter()
                    .map(|(u, v)| (1.0 + u * w, v))
                    .collect::<Vec<_>>()
                    .pipe(|p| vec![p])
            }
        };
        let r = region(&loops, 0.0);
        for _ in 0..12 {
            let mut side = |far: bool| {
                if below(&mut rng, 2) == 0 {
                    let (a, b) = (grid(&mut rng, 8), grid(&mut rng, 8));
                    if a < b {
                        (a, b)
                    } else if b < a {
                        (b, a)
                    } else {
                        (a, a + 0.125)
                    }
                } else {
                    let lo = if far {
                        1.0 + range(&mut rng, -0.5, 0.5) * 10f64.powi(-(below(&mut rng, 14) as i32))
                    } else {
                        range(&mut rng, 0.0, 0.9)
                    };
                    if below(&mut rng, 5) == 0 {
                        // A few floats wide.
                        let mut hi = lo;
                        for _ in 0..1 + below(&mut rng, 9) {
                            hi = hi.next_up();
                        }
                        (lo, hi)
                    } else {
                        (lo, lo + 10f64.powf(range(&mut rng, -12.0, -0.2)))
                    }
                }
            };
            let (u, v) = (side(kind == 7), side(false));
            let part = RegionPart::of(&r.chords, r.pieces.iter(), u, v);
            let (tag, a, w) = match part.covered(u, v) {
                Covered::None => ("N", Interval::zero(), Interval::zero()),
                Covered::Whole { wound } => ("W", Interval::zero(), wound),
                Covered::Part { area, wound, .. } => ("P", area, wound),
            };
            out += &format!(
                "{kind} {tag} {} {} {} {} {} {} {} {}",
                hex(u.0),
                hex(u.1),
                hex(v.0),
                hex(v.1),
                hex(a.lo()),
                hex(a.hi()),
                hex(w.lo()),
                hex(w.hi())
            );
            for l in &loops {
                out += " |";
                for p in l {
                    out += &format!(" {} {}", hex(p.0), hex(p.1));
                }
            }
            out.push('\n');
        }
    }
    std::fs::write(std::env::var("KESTREL_OUT").unwrap() + "/covered.txt", out).unwrap();
    // The mean reach.
    let mut out = String::new();
    for _ in 0..200_000 {
        let lo = range(&mut rng, -1.0, 1.0) * 10f64.powi(-(below(&mut rng, 8) as i32));
        let hi = if below(&mut rng, 2) == 0 {
            let mut h = lo;
            for _ in 0..1 + below(&mut rng, 9) {
                h = h.next_up();
            }
            h
        } else {
            lo + 10f64.powf(range(&mut rng, -15.0, 0.0))
        };
        if hi <= lo {
            continue;
        }
        out += &format!(
            "{} {} {} {} {}\n",
            hex(lo),
            hex(hi),
            hex(cell_locator(lo, hi)),
            hex(cell_mean_reach(lo, hi)),
            hex(cell_reach(lo, hi))
        );
    }
    std::fs::write(std::env::var("KESTREL_OUT").unwrap() + "/reach.txt", out).unwrap();
}

trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl<T> Pipe for T {}
fn below(r: &mut test_utils::fuzz::Rng, n: usize) -> usize {
    r.below(n as _) as usize
}
fn range(r: &mut test_utils::fuzz::Rng, a: f64, b: f64) -> f64 {
    r.range(a, b)
}

/// A disc as its inscribed `n`-gon with each arc's segment as the lune: the
/// face takes the density to either end of its range wherever the polygon and
/// the disc differ, and the sum has to hold every such density's integral.
#[test]
fn the_sum_holds_the_worst_density_off_the_polygon() {
    let mut rng = test_utils::fuzz::start("kestrel_lune");
    let (mut by_wound, mut cases) = (0, 0);
    let mut tightest = f64::INFINITY;
    for case in 0..3000 {
        let n = 3 + below(&mut rng, 14);
        let (r, c) = (0.45, (0.5, 0.5));
        let m = 64;
        let turn = range(&mut rng, 0.0, 1.0);
        let on = |k: f64| {
            let t = core::f64::consts::TAU * (k + turn) / n as f64;
            (c.0 + r * t.cos(), c.1 + r * t.sin())
        };
        let mut coarse: Vec<_> = (0..n).map(|k| on(k as f64)).collect();
        let mut fine: Vec<_> = (0..n * m).map(|k| on(k as f64 / m as f64)).collect();
        if case % 2 == 1 {
            coarse.reverse();
            fine.reverse();
        }
        let area = |p: &[(f64, f64)]| {
            let q = p.iter().cycle().skip(1);
            p.iter()
                .zip(q)
                .map(|(a, b)| 0.5 * (a.0 * b.1 - b.0 * a.1))
                .sum::<f64>()
                .abs()
        };
        let lune = (area(&fine) - area(&coarse)) / n as f64 * (1.0 + 1e-9);
        let mut reg = region(&[coarse.clone()], lune);
        let bulge = r * (1.0 - (core::f64::consts::PI / n as f64).cos());
        for p in &mut reg.pieces {
            p.u = (p.u.0 - bulge, p.u.1 + bulge);
            p.v = (p.v.0 - bulge, p.v.1 + bulge);
        }
        let mut side = || {
            let lo = range(&mut rng, 0.0, 0.7);
            (lo, lo + range(&mut rng, 0.02, 0.3))
        };
        let (u, v) = (side(), side());
        let (lo, hi) = (range(&mut rng, 0.0, 1.0), range(&mut rng, 1.0, 3.0));
        let bounds = Bounds {
            hull: Interval::from_bounds(lo, hi),
            slope: (1e9, 1e9),
        };
        let part = RegionPart::of(&reg.chords, reg.pieces.iter(), u, v);
        if !matches!(part.covered(u, v), Covered::Part { .. }) {
            continue;
        }
        let mut sum = Sum::default();
        let grid = 1 << below(&mut rng, 5);
        for cu in pairs(&cuts(u.0, u.1, grid)) {
            for cv in pairs(&cuts(v.0, v.1, grid)) {
                let on = RegionPart::of(&part.chords, part.pieces.iter().copied(), cu, cv)
                    .covered(cu, cv);
                sum.add(cu, cv, on, pt(range(&mut rng, lo, hi)), &bounds);
            }
        }
        let truth = area(&super::tests::clipped(&fine, u, v));
        let cells = sum.cells.unwrap_or_else(Interval::zero).width();
        // The block's own half, which the meet with the cells' can hide.
        let own =
            widen(sum.wound.unwrap(), certified_hi(pt(part.off().0) * pt(hi))).abs_enclosure();
        assert!(
            own.lo() <= lo * truth + 1e-13 && hi * truth <= own.hi() + 1e-13,
            "{case}: [{}, {}] in {own:?}",
            lo * truth,
            hi * truth
        );
        let (read, _) = sum.read(Some(part.off()), &bounds);
        if read.width() < cells {
            by_wound += 1;
        }
        cases += 1;
        tightest = tightest.min((lo * truth - read.lo()).min(read.hi() - hi * truth));
        assert!(
            read.lo() <= lo * truth + 1e-13 && hi * truth <= read.hi() + 1e-13,
            "{case}: [{}, {}] in {read:?}",
            lo * truth,
            hi * truth
        );
    }
    println!("{cases} blocks, {by_wound} narrowed by the block's sum, least margin {tightest:e}");
}

/// Steps offered on a block whose width has no end.
#[test]
fn a_block_with_no_upper_end_is_open() {
    let b = Block {
        u: (0.0, 1.0),
        v: (0.0, 1.0),
        grid: (8, 8),
        area: Interval::from_bounds(0.0, f64::INFINITY),
        by: [f64::INFINITY, 0.0, 0.0],
        pieces: 8,
        work: 100,
    };
    println!(
        "inf by: {:?}; rank of inf {}",
        b.finer(),
        super::super::run::yield_rank(f64::INFINITY, 5)
    );
    let b = Block {
        area: Interval::from_bounds(0.0, 1e308),
        by: [1e308, 0.0, 0.0],
        ..b
    };
    println!("1e308: {:?}", b.finer());
}

/// A square under steep weights walked to a narrow area: steps, work, time.
#[test]
fn a_corners_walk_is_priced() {
    use super::super::patch::{nurbs_patch_face_area, nurbs_patch_face_cells};
    use geom_core::spline::KnotVector;
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    for (p, spread, spans) in [
        (1usize, 1e3, 1usize),
        (4, 20.0, 1),
        (8, 20.0, 1),
        (11, 20.0, 1),
        (2, 20.0, 12),
    ] {
        // Weights in turn over a flat unit square, every pole a lattice point.
        let knots = {
            let mut k = vec![0.0; p + 1];
            for i in 1..spans {
                k.push(i as f64 / spans as f64);
            }
            k.extend(vec![1.0; p + 1]);
            k
        };
        let ku = KnotVector::clamped(knots.clone(), p).unwrap();
        let kv = KnotVector::bezier(1, (0.0, 1.0)).unwrap();
        let n = p + spans;
        let greville: Vec<f64> = (0..n)
            .map(|i| knots[i + 1..=i + p].iter().sum::<f64>() / p as f64)
            .collect();
        let (mut c, mut w) = (vec![], vec![]);
        for i in 0..n {
            for j in 0..2 {
                c.push([pt(greville[i]), pt(j as f64), pt(1.0)]);
                w.push(if i % 2 == j % 2 { 1.0 / spread } else { spread });
            }
        }
        let net = crate::props::quad::test_target::patch(&ku, &kv, &c, &w);
        let rect = (0.0, 1.0, 0.0, 1.0);
        let t = std::time::Instant::now();
        let read = match nurbs_patch_face_cells::<f64>(
            &net,
            rect,
            4.0,
            0.0,
            band,
            super::super::run::CellRounds::Every(0),
        ) {
            Ok(r) => r,
            Err(e) => {
                println!("({p},1)x{spans}: {e:?}");
                continue;
            }
        };
        let mut area = read.area.unwrap();
        let (read_work, read_time) = (area.spent(), t.elapsed().as_secs_f64());
        let first = area.enclosure();
        let (mut steps, mut spent, mut least) = (0, 0usize, usize::MAX);
        let t = std::time::Instant::now();
        while area.enclosure().width() > 0.01 && steps < 400 && t.elapsed().as_secs_f64() < 60.0 {
            let picks = area.batch(64_000_000 - spent.min(64_000_000));
            if picks.is_empty() {
                break;
            }
            least = least.min(picks.len());
            area = nurbs_patch_face_area(&net, rect, 0.0, &area, &picks).unwrap();
            spent += area.spent();
            steps += 1;
        }
        let walk = t.elapsed().as_secs_f64();
        println!(
            "({p},1)x{spans} spread {spread}: first [{:.3e}, {:.3e}] reading {read_work} work {read_time:.3} s; {steps} steps (least {least} blocks) {spent} work {walk:.3} s = {:.2} us a unit; ends [{:.6}, {:.6}]",
            first.lo(),
            first.hi(),
            walk * 1e6 / spent.max(1) as f64,
            area.enclosure().lo(),
            area.enclosure().hi()
        );
    }
}
