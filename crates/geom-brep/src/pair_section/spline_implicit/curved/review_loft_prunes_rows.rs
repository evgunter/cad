//! Review of PR 11030: graph walls against level planes and spheres near
//! their critical values, against a dense search; and a dump of the `f64`
//! answers, to compare two trees by.
#![allow(clippy::all, clippy::unwrap_used, clippy::cast_precision_loss)]

use super::rows::{band, certified_empty, pt, read};
use super::sweep::Sweep;
use crate::pair_section::{ComponentShape, Components};
use geom::{NurbsSurface, Surface};
use geom_core::Vec3;
use geom_core::spline::KnotVector;
use test_utils::fuzz;

fn knots(p: usize, n: usize, crease: bool) -> KnotVector {
    let mut k = vec![0.0; p + 1];
    if n > p + 1 {
        if crease {
            k.extend(vec![0.5; n - p - 1]);
        } else {
            k.extend((1..n - p).map(|i| i as f64 / (n - p) as f64));
        }
    }
    k.extend(vec![1.0; p + 1]);
    KnotVector::clamped(k, p).unwrap()
}

/// Greville abscissae, so that `x = u` and `y = v` on a wall of weights one.
fn greville(k: &KnotVector, p: usize, n: usize) -> Vec<f64> {
    let v: Vec<f64> = k.knots().to_vec();
    (0..n)
        .map(|i| v[i + 1..=i + p].iter().sum::<f64>() / p as f64)
        .collect()
}

fn draw(rng: &mut fuzz::Rng) -> Surface<f64> {
    let small = std::env::var("SMALL").is_ok();
    let most = if small { 2 } else { 3 };
    let (p, q) = (1 + rng.below(most), 1 + rng.below(most));
    let (n, m) = if small {
        (p + 1, q + 1)
    } else {
        (p + 1 + rng.below(p + 1), q + 1 + rng.below(q + 1))
    };
    let (ku, kv) = (
        knots(p, n, rng.below(2) == 0),
        knots(q, m, rng.below(2) == 0),
    );
    let (gu, gv) = (greville(&ku, p, n), greville(&kv, q, m));
    let scale = [1.0, 0.1, 1e-3][rng.below(3)];
    let rational = rng.below(4) == 0;
    let mut c = Vec::new();
    let mut w = Vec::new();
    for i in 0..n {
        for j in 0..m {
            let edge = i == 0 || j == 0 || i == n - 1 || j == m - 1;
            let z =
                (rng.below(2001) as f64 / 1000.0 - 1.0) * scale - if edge { scale } else { 0.0 };
            c.push(pt(gu[i], gv[j], z));
            w.push(if rational {
                [0.5, 1.0, 2.0][rng.below(3)]
            } else {
                1.0
            });
        }
    }
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(ku, kv, c, w).unwrap(),
    ))
}

const N: usize = 160;

/// Interior local extrema of the height, `(value, is a top)`, by grid and
/// nested refinement; and the grid.
fn extrema(h: &dyn Fn(f64, f64) -> f64) -> (Vec<((f64, f64), f64, bool)>, Vec<f64>) {
    let at = |i: usize| i as f64 / N as f64;
    let g: Vec<f64> = (0..=N)
        .flat_map(|i| (0..=N).map(move |j| (i, j)))
        .map(|(i, j)| h(at(i), at(j)))
        .collect();
    let v = |i: usize, j: usize| g[i * (N + 1) + j];
    let mut out = Vec::new();
    for i in 2..N - 1 {
        for j in 2..N - 1 {
            for s in [1.0, -1.0] {
                let here = s * v(i, j);
                let top = (0..9)
                    .filter(|k| *k != 4)
                    .all(|k| s * v(i + k / 3 - 1, j + k % 3 - 1) < here);
                if !top {
                    continue;
                }
                let (mut u, mut w, mut r) = (at(i), at(j), 1.0 / N as f64);
                for _ in 0..60 {
                    let mut best = (s * h(u, w), u, w);
                    for a in -4..=4 {
                        for b in -4..=4 {
                            let (x, y) = (u + r * a as f64 / 4.0, w + r * b as f64 / 4.0);
                            let z = s * h(x, y);
                            if z > best.0 {
                                best = (z, x, y);
                            }
                        }
                    }
                    (u, w) = (best.1, best.2);
                    r *= 0.6;
                }
                if (u - at(i)).abs() < 1.5 / N as f64 && (w - at(j)).abs() < 1.5 / N as f64 {
                    out.push(((u, w), h(u, w), s > 0.0));
                }
            }
        }
    }
    (out, g)
}

/// Whether the part of the grid past `c` about `at` reaches the boundary.
fn reaches(g: &[f64], at: (f64, f64), c: f64, above: bool) -> bool {
    let s = if above { 1.0 } else { -1.0 };
    let i0 = (at.0 * N as f64).round() as usize;
    let j0 = (at.1 * N as f64).round() as usize;
    let mut seen = vec![false; g.len()];
    let mut due = Vec::new();
    for i in i0 - 1..=i0 + 1 {
        for j in j0 - 1..=j0 + 1 {
            due.push((i, j));
        }
    }
    while let Some((i, j)) = due.pop() {
        let k = i * (N + 1) + j;
        // A margin a cell's slope could hide is taken as joined.
        if seen[k] || s * (g[k] - c) <= -1e-3 * (g[k] - c).abs() - 0.0 && s * (g[k] - c) < 0.0 {
            continue;
        }
        seen[k] = true;
        if i == 0 || j == 0 || i == N || j == N {
            return true;
        }
        for (a, b) in [(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)] {
            due.push((a, b));
        }
    }
    false
}

#[test]
fn probe_the_sweep_loses_no_loop() {
    let eps = band().zero();
    let mut rng = fuzz::start("review sweep");
    let mut dump = std::env::var("DUMP")
        .ok()
        .map(|p| std::fs::File::create(p).unwrap());
    let cases: usize = std::env::var("CASES").map_or(60, |c| c.parse().unwrap());
    let (mut read_n, mut ok, mut loops, mut free, mut empties, mut refused) = (0, 0, 0, 0, 0, 0);
    let mut bad: Vec<String> = Vec::new();
    let until = std::time::Instant::now()
        + std::time::Duration::from_secs(std::env::var("SECS").map_or(120, |s| s.parse().unwrap()));
    for _ in 0..cases {
        if std::time::Instant::now() > until {
            break;
        }
        let s = draw(&mut rng);
        let Surface::Nurbs(net) = &s else {
            unreachable!()
        };
        let h = |u: f64, v: f64| net.eval(u, v).z;
        let generic = std::env::var("GENERIC").is_ok();
        let (ext, g) = if generic {
            (Vec::new(), vec![h(0.37, 0.61), h(0.12, 0.2), h(0.5, 0.5)])
        } else {
            extrema(&h)
        };
        let mut levels = Vec::new();
        for (_, z, top) in ext.iter().take(3) {
            let s = if *top { 1.0 } else { -1.0 };
            for d in [-20.0 * eps, 0.5 * eps, 11.0 * eps, 30.0 * eps, 1e-4] {
                levels.push(z - s * d);
            }
        }
        levels.push(g[rng.below(g.len())]);
        for c in levels {
            let plane = Surface::Plane {
                frame: geom::Frame::new(pt(0.0, 0.0, c), Vec3::unit_z(), Vec3::unit_x()),
            };
            let got = read(&s, &plane);
            let flip = read(&plane, &s);
            read_n += 2;
            let sphere = Surface::Sphere {
                frame: geom::Frame::new(pt(0.5, 0.5, c + 2.0), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
            };
            if let Some(f) = &mut dump {
                use std::io::Write;
                writeln!(
                    f,
                    "{got:?}|{flip:?}|{:?}",
                    generic.then(|| read(&s, &sphere))
                )
                .unwrap();
                f.flush().unwrap();
                continue;
            }
            let shape = |r: &Result<Components<f64>, _>| match r {
                Ok(Components::Counted(c)) => format!(
                    "counted {:?}",
                    c.iter()
                        .map(|c| format!("{:?}", c.shape))
                        .collect::<Vec<_>>()
                ),
                Ok(Components::Marched) => "marched".into(),
                Ok(Components::Reaching(r)) => format!("reaching {r:?}"),
                Err(_) => "refused".into(),
            };
            let what = || format!("{s:?} at {c:e}: {} / {}", shape(&got), shape(&flip));
            if got.is_ok() != flip.is_ok() {
                bad.push(format!("orders part: {}", what()));
            }
            if got.is_err() {
                refused += 1;
                continue;
            }
            ok += 1;
            // The closed loops there are for certain: about an extremum past
            // the band, whose part of the grid stays inside.
            let sure: Vec<_> = ext
                .iter()
                .filter(|(at, z, top)| {
                    let s = if *top { 1.0 } else { -1.0 };
                    s * (z - c) > 10.5 * eps && !reaches(&g, *at, c, *top)
                })
                .collect();
            let changes =
                g.iter().any(|z| *z > c + 2.0 * eps) && g.iter().any(|z| *z < c - 2.0 * eps);
            if certified_empty(&got) {
                empties += 1;
                if changes || !sure.is_empty() || g.iter().any(|z| (z - c).abs() < eps) {
                    bad.push(format!("empty: {}", what()));
                }
            }
            if !sure.is_empty() {
                loops += 1;
                let listed = match &got {
                    Ok(Components::Counted(c)) => c
                        .iter()
                        .filter(|c| matches!(c.shape, ComponentShape::Loop))
                        .count(),
                    _ => 0,
                };
                if listed == 0 {
                    bad.push(format!("a loop lost ({sure:?}): {}", what()));
                }
                if matches!(super::swept(&s, &plane, band()), Sweep::LoopFree(ref d) if d.is_empty())
                {
                    bad.push(format!("loop free: {}", what()));
                }
            } else if matches!(got, Ok(Components::Reaching(_))) {
                free += 1;
            }
        }
    }
    println!(
        "{read_n} reads, {ok} poses answered, {refused} refused, {loops} with a sure loop, {free} reaching, {empties} empty, {} bad",
        bad.len()
    );
    for b in bad.iter().take(6) {
        println!("  {}", b.chars().take(1500).collect::<String>());
    }
}
