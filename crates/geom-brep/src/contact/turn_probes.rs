//! Review probes of PR 12204: a reader's changes held against roots that are
//! prescribed, on both the head's reader and the merge base's.

use super::super::{change, change_base};
use super::*;

/// A polynomial over `[0, 1]` by its Bernstein coefficients.
type Poly = Vec<f64>;

fn choose(n: usize, k: usize) -> f64 {
    (0..k).fold(1.0, |c, i| c * (n - i) as f64 / (i + 1) as f64)
}
fn mul(a: &Poly, b: &Poly) -> Poly {
    let (m, n) = (a.len() - 1, b.len() - 1);
    let mut out = vec![0.0; m + n + 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y * choose(m, i) * choose(n, j) / choose(m + n, i + j);
        }
    }
    out
}
fn elevate(a: &Poly, n: usize) -> Poly {
    let mut a = a.clone();
    while a.len() <= n {
        a = mul(&a, &vec![1.0, 1.0]);
    }
    a
}
fn at(a: &Poly, x: f64) -> f64 {
    let mut a = a.clone();
    while a.len() > 1 {
        a = a.windows(2).map(|w| w[0] * (1.0 - x) + w[1] * x).collect();
    }
    a[0]
}
fn blossom(a: &Poly, xs: &[f64]) -> f64 {
    let mut a = a.clone();
    for x in xs {
        a = a.windows(2).map(|w| w[0] * (1.0 - x) + w[1] * x).collect();
    }
    a[0]
}
fn add(a: &Poly, b: &Poly, k: f64) -> Poly {
    let n = a.len().max(b.len()) - 1;
    let (a, b) = (elevate(a, n), elevate(b, n));
    a.iter().zip(&b).map(|(x, y)| x + k * y).collect()
}

/// A wall over `[0, 1]` that leaves the edge by `(y, z)` on knots `inner`.
fn wall_of(rng: &mut Rng, [y, z]: [&Poly; 2], inner: &[f64], weights: bool) -> W {
    let p = (y.len().max(z.len()) - 1).max(1);
    let (y, z) = (elevate(y, p), elevate(z, p));
    let mut joins = vec![0.0];
    joins.extend(inner);
    joins.push(1.0);
    joins.sort_by(f64::total_cmp);
    joins.dedup();
    let n = W::count(p, joins.len());
    let mut full = vec![0.0; p];
    full.extend(&joins);
    full.extend(vec![1.0; p]);
    let w1: Vec<f64> = (0..n)
        .map(|_| {
            if weights {
                rng.log_uniform(0.3, 3.0)
            } else {
                1.0
            }
        })
        .collect();
    let step = (0..n)
        .map(|i| {
            let xs = &full[i + 1..=i + p];
            [0.0, blossom(&y, xs) / w1[i], blossom(&z, xs) / w1[i]]
        })
        .collect();
    W {
        p,
        joins,
        stray: vec![[0.0; 3]; n],
        step,
        w0: 1.0,
        w1,
        scale: 1.0,
        transposed: rng.below(2) == 0,
        high: rng.below(2) == 0,
    }
}

/// `(place, whether the crease is positive past it)` of each change.
type Read = Result<Vec<(f64, bool)>, String>;

fn read_both<T: Decide>(
    charts: [geom::NurbsSurface<T>; 2],
    pair: &[W; 2],
    reach: f64,
) -> Option<[Read; 2]> {
    let edge: Curve3<T> = Curve3::line(
        Point3::new(c(0.0), c(OFF[0]), c(OFF[1])),
        geom_core::UnitVec3::exact_x(),
    );
    let faces = charts.map(|chart| Surface::Nurbs(std::sync::Arc::new(chart)));
    let (a, b) = (c::<T>(0.0), c::<T>(1.0));
    let held = [0, 1].map(|k| {
        crate::PcurveCache::certify(pair[k].image((0.0, 1.0)), a, b, &edge, &faces[k], band()).ok()
    });
    let [Some(p), Some(q)] = &held else {
        return None;
    };
    let walls = [
        (&faces[0], Some(HeldImage::of(p))),
        (&faces[1], Some(HeldImage::of(q))),
    ];
    let arm = geom_core::test_support::fixture_lever(c(reach));
    let arms = ContactArms {
        crossing: LazyArm::known(arm),
        touching: crate::ReachBounds::exact(arm),
    };
    let clock = std::time::Instant::now();
    let new = change::changes_over(walls, &edge, (a, b), arms, band())?
        .and_then(|each| each.into_iter().collect::<Result<Vec<_>, _>>());
    let took = clock.elapsed().as_secs_f64();
    let clock = std::time::Instant::now();
    let base = change_base::changes_over(walls, &edge, (a, b), arms, band())?
        .and_then(|each| each.into_iter().collect::<Result<Vec<_>, _>>());
    let took = [took, clock.elapsed().as_secs_f64()];
    if took[0] > 5.0 {
        println!(
            "SLOW case {} {took:?} s, {} pieces, box {}",
            CASE.load(core::sync::atomic::Ordering::Relaxed),
            row_pieces(walls, &edge, (a, b), band())
                .unwrap()
                .map_or(0, |p| p.len()),
            core::any::type_name::<T>()
        );
    }
    let new = new.map_err(|e| format!("{:?}", e.predicate)).map(|cs| {
        cs.iter()
            .map(|h| {
                let t = change::place_at(walls, &edge, (a, b), h.place, band());
                let t = t.unwrap().unwrap().middle().unwrap_or(f64::NAN);
                (t, h.past == NonzeroSign::Positive)
            })
            .collect()
    });
    let old = base.map_err(|e| format!("{:?}", e.predicate)).map(|cs| {
        cs.iter()
            .map(|h| {
                let t = change_base::place_at(walls, &edge, (a, b), h.place, band());
                let t = t.unwrap().unwrap().middle().unwrap_or(f64::NAN);
                (t, h.past == NonzeroSign::Positive)
            })
            .collect()
    });
    Some([new, old])
}

/// The sine at `x`, by the walls' own steps with de Boor in the wall's data.
fn lean(pair: &[W; 2], charts: &[geom::NurbsSurface<f64>; 2], x: f64) -> f64 {
    let n = [0, 1].map(|k| pair[k].normal(&charts[k], x));
    n[0].cross(n[1]).x
}

/// How far the narrower wall goes from the edge at `x`, about.
fn width(pair: &[W; 2], charts: &[geom::NurbsSurface<f64>; 2], x: f64) -> f64 {
    let far = [0, 1].map(|k| {
        let at = |v: f64| {
            let u = x * pair[k].scale;
            if pair[k].transposed {
                charts[k].eval(v, u)
            } else {
                charts[k].eval(u, v)
            }
        };
        // Square to the edge: a wall may slant along it.
        let off = at(1.0) - at(0.0);
        off.y.hypot(off.z)
    });
    far[0].min(far[1])
}

/// The greatest wrong margin, in bands, of `read` over the stretches between
/// `roots` that are longer than `1.01` bands: a dense point's margin on the
/// side that `read` does not say.
fn worst(read: &[(f64, bool)], roots: &[f64], sine: &dyn Fn(f64) -> f64, reach: f64) -> (f64, f64) {
    let e = band().zero();
    let mut ends = vec![0.0];
    ends.extend(roots);
    ends.push(1.0);
    let mut signs = [0.0_f64; 2];
    let mut worst = (0.0, 0.0);
    for w in ends.windows(2) {
        if w[1] - w[0] < 1.01 * e {
            continue;
        }
        for k in 0..41 {
            let x = w[0] + (w[1] - w[0]) * (f64::from(k) + 0.5) / 41.0;
            if x < 1.01 * e || x > 1.0 - 1.01 * e {
                continue;
            }
            let m = sine(x) * reach / e;
            if read.is_empty() {
                signs[usize::from(m > 0.0)] = signs[usize::from(m > 0.0)].max(m.abs());
                continue;
            }
            if read.iter().any(|r| (r.0 - x).abs() < 1.01 * e) {
                continue;
            }
            let past = read.iter().rev().find(|r| r.0 < x);
            let said = past.map_or(!read[0].1, |r| r.1);
            if said != (m > 0.0) && m.abs() > worst.0 {
                worst = (m.abs(), x);
            }
        }
    }
    if read.is_empty() {
        worst.0 = signs[0].min(signs[1]);
    }
    worst
}

/// Two walls with roots prescribed.
fn turned_walls(rng: &mut Rng) -> ([W; 2], Vec<f64>, f64) {
    let e = band().zero();
    let n = [0, 1, 2, 2, 2, 3, 3, 4, 5, 6][rng.below(10)];
    let mut roots: Vec<f64> = Vec::new();
    let site = [
        rng.range(0.05, 0.95),
        rng.log_uniform(0.5 * e, 1e-2),
        1.0 - rng.log_uniform(0.5 * e, 1e-2),
        0.5,
        f64::from(rng.below(16) as u32) / 16.0,
    ][rng.below(5)];
    let way = if site > 0.5 { -1.0 } else { 1.0 };
    let mut x = site;
    let gaps = [0.2 * e, 3.0 * e, 30.0 * e, 1e3 * e, 1e-4, 1e-3, 0.05];
    let tight = rng.below(gaps.len() - 1);
    for _ in 0..n {
        roots.push(x);
        let g = if rng.below(3) == 0 {
            rng.below(gaps.len() - 1)
        } else {
            tight
        };
        x += way * rng.log_uniform(gaps[g].min(gaps[g + 1]), gaps[g].max(gaps[g + 1]));
    }
    roots.retain(|r| (0.0..1.0).contains(r));
    roots.sort_by(f64::total_cmp);
    let mut g: Poly = vec![1.0];
    for r in &roots {
        g = mul(&g, &vec![-r, 1.0 - r]);
    }
    // How long the second wall is about the turns, against how high it leans.
    let spread = if roots.len() > 1 {
        roots[roots.len() - 1] - roots[0]
    } else {
        1.0
    };
    let peak = spread.max(1e-15).powi(roots.len() as i32);
    let apart = peak
        * rng
            .log_uniform(1e-2, 1e6)
            .min(1.0 / peak.min(1.0))
            .max(1e-9);
    let m = site + 0.5 * spread * way;
    let k = [0.0, 1.0, 4.0][rng.below(3)];
    // apart + k (x - m)^2
    let y: Poly = add(
        &vec![apart],
        &mul(&vec![-m, 1.0 - m], &vec![-m, 1.0 - m]),
        k,
    );
    let height = [1.0, rng.log_uniform(1e-3, 1e3)][rng.below(2)];
    let g: Poly = g.iter().map(|c| c * height).collect();
    // A turn both walls share: complex multiplication.
    let q = if rng.below(2) == 0 {
        (vec![1.0], vec![0.0])
    } else {
        (
            vec![1.0, rng.range(0.3, 1.5)],
            vec![rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)],
        )
    };
    let turn = |u: &Poly, v: &Poly| {
        (
            add(&mul(&q.0, u), &mul(&q.1, v), -1.0),
            add(&mul(&q.1, u), &mul(&q.0, v), 1.0),
        )
    };
    let ell: Poly = vec![rng.log_uniform(0.1, 2.0), rng.log_uniform(0.1, 2.0)];
    let plus = turn(&ell, &vec![0.0]);
    let neg: Poly = y.iter().map(|c| -c).collect();
    let minus = turn(&neg, &g);
    let count = [0, 0, 1, 2][rng.below(4)];
    let inner: Vec<f64> = (0..count)
        .map(|_| {
            if rng.below(3) == 0 && !roots.is_empty() {
                roots[rng.below(roots.len())]
            } else {
                rng.range(0.05, 0.95)
            }
        })
        .filter(|x| (1e2 * e..1.0 - 1e2 * e).contains(x))
        .collect();
    let mut one = inner.clone();
    one.dedup_by(|a, b| (*a - *b).abs() < 100.0 * e);
    let two = [vec![], one.clone()][rng.below(2)].clone();
    let weights = rng.below(2) == 0;
    let pair = [
        wall_of(rng, [&plus.0, &plus.1], &one, weights),
        wall_of(rng, [&minus.0, &minus.1], &two, weights),
    ];
    (pair, roots, 1.0)
}

static CASE: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

#[derive(Default, Debug)]
struct Tally {
    read: usize,
    refused: usize,
    /// Wrong by up to 1, 3, 10, 30 bands, and past it.
    wrong: [usize; 5],
    off: usize,
    nan: usize,
}

fn tally(
    t: &mut Tally,
    read: &Read,
    roots: &[f64],
    sine: &dyn Fn(f64) -> f64,
) -> Option<(f64, f64)> {
    if matches!(read, Ok(r) if r.iter().any(|r| r.0.is_nan())) {
        t.nan += 1;
        return None;
    }
    let Ok(read) = read else {
        t.refused += 1;
        return None;
    };
    t.read += 1;
    let e = band().zero();
    let w = worst(read, roots, sine, 1.0);
    if w.0 > 0.0 {
        let k = [1.01, 3.0, 10.0, 30.0]
            .iter()
            .take_while(|b| w.0 > **b)
            .count();
        t.wrong[k] += 1;
    }
    for (at, _) in read {
        let near = roots
            .iter()
            .map(|r| (r - at).abs())
            .fold(f64::MAX, f64::min);
        if near > 1.01 * e && sine(*at).abs() > 1.01 * e {
            t.off += 1;
        }
    }
    Some(w)
}

#[test]
fn probe_prescribed_turns() {
    let mut rng = test_utils::fuzz::start("review_prescribed");
    let mut all: [Tally; 4] = Default::default();
    let mut shown = 0;
    let (mut newly, mut leaned) = ([0; 2], [0; 3]);
    for case in 0..test_utils::fuzz::scaled(300) {
        CASE.store(case, core::sync::atomic::Ordering::Relaxed);
        let (pair, roots, reach) = turned_walls(&mut rng);
        let charts = pair.each_ref().map(W::chart::<f64>);
        let Some([new, old]) = read_both::<f64>(charts.clone(), &pair, reach) else {
            continue;
        };
        // The least width along the turns: below it a lean is a rounding's.
        let least = (0..=400)
            .map(|k| f64::from(k) / 400.0)
            .chain(roots.iter().copied())
            .chain(roots.windows(2).map(|w| 0.5 * (w[0] + w[1])))
            .map(|x| width(&pair, &charts, x))
            .fold(f64::MAX, f64::min);
        if 2e-15 / least > 0.3 * band().zero() {
            continue;
        }
        let sine = |x: f64| lean(&pair, &charts, x) * width(&pair, &charts, x).min(1.0);
        let w = tally(&mut all[0], &new, &roots, &sine);
        let v = tally(&mut all[1], &old, &roots, &sine);
        if new.is_err() && old.is_ok() {
            newly[usize::from(v.is_some_and(|v| v.0 > 1.01))] += 1;
            let leans = |x: f64| lean(&pair, &charts, x);
            let by_lean = worst(old.as_ref().unwrap(), &roots, &leans, 1.0).0;
            let deep = usize::from(by_lean > 1.01) + usize::from(by_lean > 10.1);
            leaned[deep] += 1;
            if deep == 0 && shown < 12 {
                shown += 1;
                println!(
                    "REFUSED, no lean: case {case} {roots:?} least {least:e} p {} {} knots {:?} {:?}",
                    pair[0].p, pair[1].p, pair[0].joins, pair[1].joins
                );
            }
        }
        let boxed = (case % 10 == 0).then(|| ()).and_then(|()| {
            read_both::<Interval>(pair.each_ref().map(W::chart::<Interval>), &pair, reach)
        });
        let b = boxed.map(|[b, o]| {
            tally(&mut all[3], &o, &roots, &sine);
            (tally(&mut all[2], &b, &roots, &sine), b)
        });
        if w.is_some_and(|w| w.0 > 10.1) && shown < 12 {
            println!(
                "steps {:?} {:?} w {:?} {:?} {} {} {} {}",
                pair[0].step,
                pair[1].step,
                pair[0].w1,
                pair[1].w1,
                pair[0].transposed,
                pair[1].transposed,
                pair[0].high,
                pair[1].high
            );
        }
        if (w.is_some_and(|w| w.0 > 10.1) || matches!(&b, Some((Some(w), _)) if w.0 > 10.1))
            && shown < 12
        {
            shown += 1;
            println!(
                "case {case} roots {roots:?} least {least:e}\n  new {new:?} {w:?}\n  old {old:?} {v:?}\n  box {b:?}\n  p {} {} knots {:?} {:?}",
                pair[0].p, pair[1].p, pair[0].joins, pair[1].joins
            );
        }
    }
    println!(
        "new {:?}\nold {:?}\nbox {:?}\nold box {:?}\nnewly refused where main was right/wrong {newly:?}, main's miss by lean within 1, 10, past {leaned:?}",
        all[0], all[1], all[2], all[3]
    );
}

/// Slab walls as a loft's struts have: two rows, each passing near the edge.
fn slabs(rng: &mut Rng) -> [W; 2] {
    let e = band().zero();
    let size = rng.log_uniform(1e-2, 1.0);
    let m = [
        rng.range(0.05, 0.95),
        rng.log_uniform(1e-9, 1e-2),
        1.0 - rng.log_uniform(1e-9, 1e-2),
    ][rng.below(3)];
    let shift = [0.0, rng.log_uniform(1e-7, 1e-2)][rng.below(2)];
    let weights = rng.below(2) == 0;
    let mut wall = |m: f64| {
        let along = rng.range(0.0, core::f64::consts::TAU);
        let (s, k) = along.sin_cos();
        let near = [
            0.0,
            rng.log_uniform(0.03 * e, 1e-1),
            rng.log_uniform(1e-5, 1e-2),
        ][rng.below(3)];
        let near = near * if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let to = |x: f64| {
            let run = size * (x - m);
            [0.0, run * k - near * s, run * s + near * k]
        };
        let ends = if rng.below(4) == 0 {
            let (s, k) = rng.range(0.0, core::f64::consts::TAU).sin_cos();
            [[0.0, size * k, size * s]; 2]
        } else {
            [to(0.0), to(1.0)]
        };
        W {
            p: 1,
            joins: vec![0.0, 1.0],
            stray: vec![[0.0; 3]; 2],
            step: ends.to_vec(),
            w0: 1.0,
            w1: (0..2)
                .map(|_| {
                    if weights {
                        rng.log_uniform(0.3, 3.0)
                    } else {
                        1.0
                    }
                })
                .collect(),
            scale: 1.0,
            transposed: rng.below(2) == 0,
            high: rng.below(2) == 0,
        }
    };
    [wall(m), wall((m + shift).min(1.0))]
}

/// The places in `(0, 1)` where two slabs' sine is zero, off their own nets.
fn slab_roots(charts: &[geom::NurbsSurface<f64>; 2], pair: &[W; 2]) -> Vec<f64> {
    let ends = [0, 1].map(|k| {
        [0.0, 1.0].map(|x| {
            let at = |v: f64| {
                let v = if pair[k].high { 1.0 - v } else { v };
                if pair[k].transposed {
                    charts[k].eval(v, x)
                } else {
                    charts[k].eval(x, v)
                }
            };
            let d = at(1.0) - at(0.0);
            let w = pair[k].w1[usize::from(x > 0.5)];
            [d.y * w, d.z * w]
        })
    });
    let cross = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
    let [a, b] = ends;
    let c0 = cross(a[0], b[0]);
    let c1 = 0.5 * (cross(a[0], b[1]) + cross(a[1], b[0]));
    let c2 = cross(a[1], b[1]);
    // c0 (1-x)^2 + 2 c1 x (1-x) + c2 x^2
    let (qa, qb, qc) = (c0 - 2.0 * c1 + c2, c1 - c0, c0);
    let disc = qb * qb - qa * qc;
    if disc < 0.0 {
        return vec![];
    }
    let q = -(qb + disc.sqrt().copysign(qb));
    let mut roots = vec![q / qa, qc / q];
    roots.retain(|r| *r > 0.0 && *r < 1.0);
    roots.sort_by(f64::total_cmp);
    roots
}

#[test]
fn probe_slabs() {
    let mut rng = test_utils::fuzz::start("review_slabs");
    let mut all: [Tally; 2] = Default::default();
    let mut shown = [0; 3];
    // Pairs with a change that main found and the head does not; of those that
    // part past a band there; that lose one alone; a thousandth from an end.
    let mut dropped = [0; 4];
    let mut newly = [0; 2];
    let e = band().zero();
    for case in 0..test_utils::fuzz::scaled(300) {
        CASE.store(case, core::sync::atomic::Ordering::Relaxed);
        let pair = slabs(&mut rng);
        let charts = pair.each_ref().map(W::chart::<f64>);
        let roots = slab_roots(&charts, &pair);
        let Some([new, old]) = read_both::<f64>(charts.clone(), &pair, 1.0) else {
            continue;
        };
        let part = |x: f64| lean(&pair, &charts, x) * width(&pair, &charts, x).min(1.0);
        let w = tally(&mut all[0], &new, &roots, &part);
        let v = tally(&mut all[1], &old, &roots, &part);
        let mut tell = |k: usize, name: &str| {
            shown[k] += 1;
            if shown[k] < 7 {
                println!(
                    "{name} case {case}: roots {roots:?} width {:?}\n  new {new:?} {w:?}\n  old {old:?} {v:?}",
                    roots
                        .iter()
                        .map(|x| width(&pair, &charts, *x) / e)
                        .collect::<Vec<_>>()
                );
            }
        };
        if new.is_err() && old.is_ok() {
            let wrong = v.is_some_and(|v| v.0 > 1.01);
            newly[usize::from(wrong)] += 1;
            if !wrong {
                let (w, x) = (0..=4000)
                    .map(|k| f64::from(k) / 4000.0)
                    .map(|x| (width(&pair, &charts, x), x))
                    .fold((f64::MAX, 0.0), |a, b| if b.0 < a.0 { b } else { a });
                let lean: Vec<f64> = [-1e-1, -1e-2, -1e-3, 0.0, 1e-3, 1e-2, 1e-1]
                    .map(|d| lean(&pair, &charts, (x + d).clamp(0.0, 1.0)))
                    .to_vec();
                println!(
                    "  RIGHT? narrowest {w:e} at {x}, leans about it {lean:?}, steps {:?} {:?} w {:?} {:?}",
                    pair[0].step, pair[1].step, pair[0].w1, pair[1].w1
                );
            }
            tell(
                usize::from(wrong),
                if wrong {
                    "NEWLY REFUSED, main wrong"
                } else {
                    "NEWLY REFUSED, main right"
                },
            );
        }
        if let (Ok(new), Ok(old)) = (&new, &old) {
            if new.len() < old.len() && v.is_some_and(|v| v.0 < 1.01) {
                dropped[0] += 1;
                dropped[1] += usize::from(w.is_some_and(|w| w.0 > 1.01));
                dropped[2] += usize::from(new.len() % 2 != old.len() % 2);
                let inside = |r: &&(f64, bool)| r.0 > 1e-3 && r.0 < 1.0 - 1e-3;
                dropped[3] += usize::from(
                    old.iter().filter(inside).count() > new.iter().filter(inside).count()
                        && w.is_some_and(|w| w.0 > 1.01),
                );
            }
            for (at, _) in new {
                let near = roots
                    .iter()
                    .map(|r| (r - at).abs())
                    .fold(f64::MAX, f64::min);
                if near > 1.01 * e && part(*at).abs() > 1.01 * e {
                    println!(
                        "OFF case {case}: {at} by {:.2e} bands, parts {:.2e} bands, width {:.2e} m, roots {roots:?}",
                        near / e,
                        part(*at).abs() / e,
                        width(&pair, &charts, *at)
                    );
                }
            }
        }
        if w.is_some_and(|w| w.0 > 1.01) {
            tell(2, "WRONG");
        }
    }
    println!(
        "new {:?}\nold {:?}\nnewly refused where main was right/wrong {newly:?}, dropped {dropped:?}",
        all[0], all[1]
    );
}

/// `reach_over` against the wall's own points, on nets of more columns and
/// weights that differ along the edge.
#[test]
fn probe_reach_is_a_bound() {
    let mut rng = test_utils::fuzz::start("review_reach");
    let (mut read, mut least) = (0, f64::MAX);
    for _ in 0..test_utils::fuzz::scaled(300) {
        let n = 2 + rng.below(4);
        let knots = |n: usize| {
            geom_core::spline::Knots::new(
                vec![
                    (0.0, NonZeroUsize::new(n).unwrap()),
                    (1.0, NonZeroUsize::new(n).unwrap()),
                ],
                n - 1,
            )
            .unwrap()
        };
        let size = rng.log_uniform(1e-9, 1.0);
        let ws = |rng: &mut Rng| rng.log_uniform(0.1, 10.0);
        let even = rng.below(2) == 0;
        let (mut control, mut weights) = (vec![], vec![]);
        for i in 0..2 {
            for j in 0..n {
                let mut at = Point3::new(f64::from(i), 0.0, 0.0);
                if j > 0 {
                    at = Point3::new(
                        f64::from(i) + size * rng.range(-1.0, 1.0),
                        size * rng.range(-1.0, 1.0),
                        size * rng.range(-1.0, 1.0),
                    );
                }
                control.push(at);
                weights.push(if j == 0 && even { 1.0 } else { ws(&mut rng) });
            }
        }
        let chart = geom::NurbsSurface::new(knots(2), knots(n), control, weights.clone()).unwrap();
        let edge = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                knots(2),
                vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
                vec![weights[0], weights[n]],
            )
            .unwrap(),
        ));
        let face = Surface::Nurbs(std::sync::Arc::new(chart.clone()));
        let image = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        let held = crate::PcurveCache::certify(image, 0.0, 1.0, &edge, &face, band()).unwrap();
        let from = rng.range(0.0, 1.0);
        let to = (from + rng.log_uniform(1e-6, 1.0)).min(1.0);
        let Some(reach) = change::reach_over_probe(
            (&face, Some(HeldImage::of(&held))),
            (0.0, 1.0),
            (from, to),
            band(),
        ) else {
            continue;
        };
        read += 1;
        for a in 0..=10 {
            let u = from + (to - from) * f64::from(a) / 10.0;
            let on = edge.eval(u);
            for b in 0..=10 {
                let far = (chart.eval(u, f64::from(b) / 10.0) - on).norm();
                least = least.min(reach / far.max(1e-300));
                assert!(
                    far <= reach * (1.0 + 1e-6) + 1e-15,
                    "{far} past {reach}, {weights:?}"
                );
            }
        }
    }
    println!("{read} read, least ratio {least}");
}

/// `chart` with each control height that is off the edge's `by` wider to
/// each side.
fn widened(pair: &W, by: f64) -> geom::NurbsSurface<Interval> {
    let (chart, at) = (pair.chart::<Interval>(), pair.chart::<f64>());
    let control = chart.control().iter().zip(at.control()).map(|(q, at)| {
        let on = (at.y - OFF[0]).abs() < 1e-300 && (at.z - OFF[1]).abs() < 1e-300;
        let by = if on { 0.0 } else { by };
        Point3::new(q.x, q.y, Interval::from_bounds(at.z - by, at.z + by))
    });
    geom::NurbsSurface::new(
        chart.knot_values_u().clone(),
        chart.knot_values_v().clone(),
        control.collect(),
        chart.held_weights().to_vec(),
    )
    .unwrap()
}

/// **A dip whose box holds both none and two changes**: the lean between two
/// unit walls is `(x - 1/2)^2 + lift`, the box `by` wide each way.
#[test]
fn probe_a_wide_box_over_a_dip() {
    let mut rng = Rng::from_seed(1);
    let mut answered = 0;
    for by in [1e-6, 1e-4, 1e-3, 1e-2, 0.1] {
        for lift in [-2.0, -0.5, -0.1, 0.0, 0.1, 0.5, 2.0] {
            let dip = |lift: f64| -> Poly { vec![0.25 + lift, -0.25 + lift, 0.25 + lift] };
            let up = |rng: &mut Rng, lift: f64| {
                [
                    wall_of(rng, [&vec![1.0], &vec![0.0]], &[], false),
                    wall_of(rng, [&vec![-1.0], &dip(lift)], &[], false),
                ]
            };
            let pair = up(&mut rng, lift * by);
            let boxed = [pair[0].chart::<Interval>(), widened(&pair[1], by)];
            let clock = std::time::Instant::now();
            let Some([new, old]) = read_both::<Interval>(boxed, &pair, 1.0) else {
                println!("{by:e} {lift}: no image");
                continue;
            };
            let took = clock.elapsed().as_secs_f64();
            // The box's two extreme members, dipping most and least.
            let members = [-1.0, 1.0].map(|s| {
                let pair = up(&mut rng, (lift + s) * by);
                let [new, _] = read_both::<f64>(pair.each_ref().map(W::chart), &pair, 1.0).unwrap();
                new.map(|r| r.len())
            });
            let split = members[0] != members[1];
            answered += usize::from(split && new.is_ok());
            println!(
                "by {by:e} lift {lift}: box {new:?} (main {old:?}) members {members:?}{} {took:.2} s",
                if split && new.is_ok() {
                    "  <-- ANSWERED"
                } else {
                    ""
                }
            );
        }
    }
    println!("{answered} boxes answered whose members differ");
}

/// The property row's own draws, `drawn`: what the head refuses and main
/// reads, by the band-slid margins at dense points and beside each knot.
#[test]
fn probe_drawn_pairs() {
    let mut rng = test_utils::fuzz::start("contact_two_walls_changes");
    let e = band().zero();
    let (mut read, mut news, mut olds, mut both) = (0, 0, 0, [0; 4]);
    let mut shown = 0;
    for case in 0..test_utils::fuzz::scaled(200) {
        let (pair, len, reach) = drawn(&mut rng);
        let charts = pair.each_ref().map(W::chart::<f64>);
        let Some([new, old]) = read_len(charts.clone(), &pair, len, reach) else {
            continue;
        };
        read += 1;
        news += usize::from(new.is_err());
        olds += usize::from(old.is_err());
        let (Err(_), Ok(old)) = (&new, &old) else {
            continue;
        };
        let mut cuts: Vec<f64> = pair.iter().flat_map(|w| w.joins.clone()).collect();
        cuts.sort_by(f64::total_cmp);
        // The most that a stretch past the band leans to the side main does
        // not say, as the walls lie and with each slid by the band.
        let (mut lies, mut slid) = (0.0_f64, 0.0_f64);
        let side = |x: f64| {
            let past = old.iter().rev().find(|r| r.0 < x);
            past.map(|r| r.1).or(old.first().map(|r| !r.1))
        };
        let mut plain: Vec<(f64, f64)> = Vec::new();
        for part in cuts.windows(2) {
            if part[1] - part[0] < 1e-3 * e {
                continue;
            }
            for k in 0..9 {
                let x = part[0] + (part[1] - part[0]) * (f64::from(k) + 0.5) / 9.0;
                if x < 1.01 * e || x > len - 1.01 * e {
                    continue;
                }
                let m = lean(&pair, &charts, x) * reach / e;
                plain.push((x, m));
                let (lo, hi) = margins(&pair, &charts, x, reach);
                if let Some(side) = side(x) {
                    lies = lies.max(if side { -m } else { m });
                    slid = slid.max(if side { -hi } else { lo } / e);
                }
            }
        }
        if old.is_empty() {
            let most = |way: f64| plain.iter().map(|p| p.1 * way).fold(0.0, f64::max);
            lies = most(1.0).min(most(-1.0));
        }
        let kind = usize::from(lies > 1.01) + usize::from(lies > 10.1);
        both[kind] += 1;
        if shown < 14 {
            shown += 1;
            // Where main's answer is wrong: how long the stretch that leans
            // the other way is.
            let run: Vec<_> = plain
                .windows(2)
                .filter(|w| {
                    (w[0].1 > 0.0) != (w[1].1 > 0.0) && w[0].1.abs().max(w[1].1.abs()) > 1.0
                })
                .map(|w| w[0].0 / e)
                .collect();
            println!(
                "case {case}: main {old:?} of {len:e}, wrong by {lies:.3e} as it lies, turns at {run:?} bands\n   knots {:?}\n         {:?}",
                pair[0].joins.iter().map(|x| x / e).collect::<Vec<_>>(),
                pair[1].joins.iter().map(|x| x / e).collect::<Vec<_>>()
            );
        }
    }
    println!(
        "{read} read, refused {news} by the head, {olds} by main; main's answer, where the head refuses, wrong by within 1, 10, past: {both:?}"
    );
}

fn read_len(
    charts: [geom::NurbsSurface<f64>; 2],
    pair: &[W; 2],
    len: f64,
    reach: f64,
) -> Option<[Read; 2]> {
    let edge: Curve3<f64> = Curve3::line(
        Point3::new(0.0, OFF[0], OFF[1]),
        geom_core::UnitVec3::exact_x(),
    );
    let faces = charts.map(|chart| Surface::Nurbs(std::sync::Arc::new(chart)));
    let held = [0, 1].map(|k| {
        crate::PcurveCache::certify(
            pair[k].image((0.0, len)),
            0.0,
            len,
            &edge,
            &faces[k],
            band(),
        )
        .ok()
    });
    let [Some(p), Some(q)] = &held else {
        return None;
    };
    let walls = [
        (&faces[0], Some(HeldImage::of(p))),
        (&faces[1], Some(HeldImage::of(q))),
    ];
    let arm = geom_core::test_support::fixture_lever(reach);
    let arms = ContactArms {
        crossing: LazyArm::known(arm),
        touching: crate::ReachBounds::exact(arm),
    };
    let span = (0.0, len);
    let new = change::changes_over(walls, &edge, span, arms, band())?
        .and_then(|each| each.into_iter().collect::<Result<Vec<_>, _>>())
        .map_err(|e| format!("{:?}", e.predicate))
        .map(|cs| {
            cs.iter()
                .map(|h| {
                    (
                        change::place_at(walls, &edge, span, h.place, band())
                            .unwrap()
                            .unwrap(),
                        h.past == NonzeroSign::Positive,
                    )
                })
                .collect()
        });
    let old = change_base::changes_over(walls, &edge, span, arms, band())?
        .and_then(|each| each.into_iter().collect::<Result<Vec<_>, _>>())
        .map_err(|e| format!("{:?}", e.predicate))
        .map(|cs| {
            cs.iter()
                .map(|h| {
                    (
                        change_base::place_at(walls, &edge, span, h.place, band())
                            .unwrap()
                            .unwrap(),
                        h.past == NonzeroSign::Positive,
                    )
                })
                .collect()
        });
    Some([new, old])
}

/// Reads `[plus, minus]`, stepping off the polyline or spline `row`.
fn read_row<T: Decide>(
    (p, knots): (usize, &[f64]),
    row: &[[f64; 3]],
    steps: [&[[f64; 3]]; 2],
) -> [Result<usize, String>; 2] {
    let last = knots.len() - 1;
    let on = |ks: &[f64], p: usize| {
        let end = ks.len() - 1;
        let run = |(i, &k): (usize, &f64)| {
            let n = if i == 0 || i == end { p + 1 } else { 1 };
            (c::<T>(k), NonZeroUsize::new(n).unwrap())
        };
        geom_core::spline::Knots::new(ks.iter().enumerate().map(run).collect(), p).unwrap()
    };
    let point = |[x, y, z]: [f64; 3]| Point3::new(c::<T>(x), c(y), c(z));
    let wall = |step: &[[f64; 3]]| {
        let control = row
            .iter()
            .zip(step)
            .flat_map(|(&a, b)| [point(a), point([a[0] + b[0], a[1] + b[1], a[2] + b[2]])]);
        let weights = vec![T::one(); 2 * row.len()];
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(on(knots, p), on(&[0.0, 1.0], 1), control.collect(), weights)
                .unwrap(),
        ))
    };
    let faces = steps.map(wall);
    let edge = Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            on(knots, p),
            row.iter().copied().map(point).collect(),
            vec![T::one(); row.len()],
        )
        .unwrap(),
    ));
    let span = (c::<T>(knots[0]), c::<T>(knots[last]));
    let held = faces.each_ref().map(|wall| {
        let image = crate::Pcurve::iso_row(T::zero(), span, span);
        crate::PcurveCache::certify(image, span.0, span.1, &edge, wall, band()).unwrap()
    });
    let walls = [
        (&faces[0], Some(HeldImage::of(&held[0]))),
        (&faces[1], Some(HeldImage::of(&held[1]))),
    ];
    let arm = geom_core::test_support::fixture_lever(T::one());
    let arms = ContactArms {
        crossing: LazyArm::known(arm),
        touching: crate::ReachBounds::exact(arm),
    };
    let count = |n: Result<usize, Indeterminate>| n.map_err(|e| format!("{:?}", e.predicate));
    [
        count(
            change::changes_over(walls, &edge, span, arms, band())
                .unwrap()
                .and_then(|each| {
                    each.into_iter()
                        .collect::<Result<Vec<_>, _>>()
                        .map(|v| v.len())
                }),
        ),
        count(
            change_base::changes_over(walls, &edge, span, arms, band())
                .unwrap()
                .and_then(|each| {
                    each.into_iter()
                        .collect::<Result<Vec<_>, _>>()
                        .map(|v| v.len())
                }),
        ),
    ]
}

/// **A turn just before an edge's corner, taken back at the corner.** The
/// edge is a line that bends in the plane of its walls' normals, so its sine
/// jumps there: from 1 it falls through zero `short` of the edge before the
/// bend, to `-deep`, and past the bend it is on its first side again.
#[test]
fn probe_a_turn_taken_back_at_a_bend() {
    let mut passed = 0;
    for (deep, bend) in [
        (1e-2, 0.5),
        (4e-4, 0.5),
        (4e-4, 1e-2),
        (1e-5, 0.5),
        (1e-6, 0.5),
    ] {
        let (sin, cos) = f64::sin_cos(bend);
        let row = [[0.0; 3], [0.5, 0.0, 0.0], [0.5 + 0.5 * cos, 0.5 * sin, 0.0]];
        let up = [[0.0, 0.0, 1.0]; 3];
        let side = [[1.0, -1.0, 0.0], [1.0, deep, 0.0], [1.0, -1.0, 0.0]];
        let short = 0.5 * deep / (1.0 + deep);
        let at = read_row::<f64>((1, &[0.0, 0.5, 1.0]), &row, [&up, &side]);
        let boxed = read_row::<Interval>((1, &[0.0, 0.5, 1.0]), &row, [&up, &side]);
        println!(
            "{deep:e} deep over {short:e}, bend {bend}: head {:?} base {:?}, box {:?}",
            at[0], at[1], boxed[0]
        );
        passed += usize::from(matches!(at[0], Ok(0)));
    }
    println!("{passed} passed over in silence");
}

/// Boxes of walls of any degree against members drawn from them: a member
/// that changes its side more often than the box says.
#[test]
fn probe_random_boxes() {
    let mut rng = test_utils::fuzz::start("review_boxes");
    let e = band().zero();
    let (mut told, mut refused, mut wrong, mut differ, mut old_wrong) = ([0; 4], 0, 0, 0, 0);
    let mut most = 0.0_f64;
    let mut needless = 0;
    for case in 0..test_utils::fuzz::scaled(200) {
        CASE.store(case, core::sync::atomic::Ordering::Relaxed);
        let n = 1 + rng.below(4);
        let site = [rng.range(0.1, 0.9), 0.5, rng.range(0.0, 0.02)][rng.below(3)];
        let gap = rng.log_uniform(1e-4, 0.3);
        let mut g: Poly = vec![rng.range(0.5, 1.5)];
        for k in 0..n {
            let r = site + gap * k as f64;
            g = mul(&g, &vec![-r, 1.0 - r]);
        }
        let ell: Poly = vec![rng.range(0.3, 2.0), rng.range(0.3, 2.0)];
        let y: Poly = vec![
            -rng.range(0.3, 2.0),
            -rng.range(0.3, 2.0),
            -rng.range(0.3, 2.0),
        ];
        let knots = [vec![], vec![rng.range(0.2, 0.8)]][rng.below(2)].clone();
        let pair = [
            wall_of(&mut rng, [&ell, &vec![0.0]], &knots, false),
            wall_of(&mut rng, [&y, &g], &[], false),
        ];
        let peak = gap.powi(n as i32);
        let by = [peak, 1.0][rng.below(2)] * rng.log_uniform(1e-4, 1.0) * 0.3;
        let boxed = [pair[0].chart::<Interval>(), widened(&pair[1], by)];
        let clock = std::time::Instant::now();
        let Some([new, old]) = read_both::<Interval>(boxed, &pair, 1.0) else {
            continue;
        };
        most = most.max(clock.elapsed().as_secs_f64());
        // How often members change their side past ten bands, as they do.
        let mut counts = Vec::new();
        for _ in 0..24 {
            let mut member = pair[1].clone();
            for s in &mut member.step {
                s[2] += by * [-1.0, 1.0, rng.range(-1.0, 1.0)][rng.below(3)];
            }
            let one = [pair[0].clone(), member];
            let charts = one.each_ref().map(W::chart::<f64>);
            let (mut last, mut count) = (None, 0);
            let mut from: Vec<f64> = (0..=300).map(|k| f64::from(k) / 300.0).collect();
            from.extend(
                (0..=200).map(|k| site + gap * (f64::from(k) / 200.0 * (n as f64 + 1.0) - 1.0)),
            );
            from.retain(|x| (0.0..=1.0).contains(x));
            from.sort_by(f64::total_cmp);
            for x in from {
                let m = lean(&one, &charts, x) / e;
                if m.abs() > 10.1 {
                    count += usize::from(last.is_some_and(|l| l != (m > 0.0)));
                    last = Some(m > 0.0);
                }
            }
            counts.push(count);
        }
        let (lo, hi) = (*counts.iter().min().unwrap(), *counts.iter().max().unwrap());
        differ += usize::from(lo != hi);
        old_wrong += usize::from(old.as_ref().is_ok_and(|o| lo != hi || o.len() != hi));
        match &new {
            Ok(read) => {
                told[read.len().min(3)] += 1;
                if lo != hi || read.len() != hi {
                    wrong += 1;
                    if wrong < 8 {
                        println!(
                            "case {case}: box {read:?}, members {lo}..{hi}; roots {n} from {site} by {gap}, box {by:e}"
                        );
                    }
                }
            }
            Err(_) => {
                refused += 1;
                needless += usize::from(lo == hi);
            }
        }
    }
    println!(
        "told {told:?}, refused {refused} ({needless} whose members all agree), members differ in {differ}; told wrongly {wrong}, by the base {old_wrong}; longest {most:.2} s"
    );
}
