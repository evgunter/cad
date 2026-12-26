//! The coupled size after elimination, and following a path with proof.
use sketch_solver_spike::cons::C;
use sketch_solver_spike::kraw::one_box;
use sketch_solver_spike::own::{self, Opts, Rng, extent, max_abs_diff as off};
use sketch_solver_spike::path::*;
use sketch_solver_spike::sketches::*;
use sketch_solver_spike::{elim, ezp, rough};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let kind = a.get(2).map(|s| s.as_str());
    let t = Instant::now();
    // An optional third argument picks one row: an index into the sizes.
    let row: Option<usize> = a
        .get(3)
        .filter(|_| a[1] != "show")
        .map(|r| r.parse().unwrap());
    match a[1].as_str() {
        "elim" => eliminated(),
        "single" => single(),
        "edits" => edits(kind, row),
        "rough" => roughs(kind, row, false),
        "drawn" => roughs(kind, row, true),
        "show" => show(
            kind.unwrap(),
            a[3].parse().unwrap(),
            a[4].parse().unwrap(),
            a[5].parse().unwrap(),
        ),
        _ => panic!(),
    }
    println!("({:.1} s)", t.elapsed().as_secs_f64());
}
fn eliminated() {
    println!(
        "sketch, unknowns: largest blocks | native linear eliminated: unknowns, blocks | and what becomes linear: unknowns, blocks"
    );
    let mut all: Vec<(String, Sketch)> = KINDS
        .iter()
        .map(|k| (k.0.into(), build(k.0, k.1)))
        .collect();
    all.push(("chain-tan".into(), build("chain-tan", &default("chain"))));
    for (k, s) in all {
        let f = |n| {
            let l = elim::left(&s.cs, &s.x, n);
            let off = l.off.map_or(String::new(), |o| {
                format!(", off the meant solution by {o:.0e}")
            });
            format!(
                "{:3} in {:3} eqs, blocks {:?}{off}",
                l.unknowns,
                l.equations,
                &l.blocks[..l.blocks.len().min(8)]
            )
        };
        println!("{k:9} {} | {} | {}", f(None), f(Some(true)), f(Some(false)));
    }
}
/// Whether the dimensions make the shape the author means at all.
fn valid(k: &str, d: &[f64]) -> bool {
    let s = build(k, d);
    let shape = match k {
        "rrect" => 2.1 * d[2] < d[0].min(d[1]),
        "slot" => true,
        "bracket" => {
            d[2] + d[3] < 0.95 * d[0].min(d[1])
                && d[0] > d[2] + 19.0
                && d[1] > d[2] + 14.0
                && d[2] > 6.5
        }
        "chain" => d[2] < 2.8,
        // within 5% of the ends of what the lengths can reach is left out
        "arm" => {
            d[2].hypot(d[3]) < 0.95 * (d[0] + d[1]) && d[2].hypot(d[3]) > 1.05 * (d[0] - d[1]).abs()
        }
        "ssa" => d[0] < 1.4 && d[2] > 1.02 * d[1] * d[0].sin() && s.x[2] > 0.05 * d[1],
        "quad" => {
            let e = (s.x[6] - d[0]).hypot(s.x[7]);
            d[4] < 2.6 && e < 0.95 * (d[1] + d[2]) && e > 1.05 * (d[1] - d[2]).abs()
        }
        "jog" => d[1].abs() > 2.1 * d[2] && d[0] > 1.2 * d[2],
        "triangle" | "incircle" => s.x[5] > 0.05 * d[0],
        _ => {
            2.1 * d[2] < d[0].min(d[1])
                && 4.0 * d[3] + 25.0 < d[0]
                && 3.2 * d[3] + 20.0 < d[1]
                && 0.8 * d[3] > 9.0
        }
    };
    shape && s.x.iter().all(|v| v.is_finite())
}
/// `signed` dimensions may also change side, in the fourth row.
fn edit(k: &str, d: &[f64], size: usize, g: &mut Rng) -> Vec<f64> {
    let signed: &[usize] = match k {
        "arm" => &[2, 3],
        "jog" => &[1],
        _ => &[],
    };
    if size == 3 {
        let mut e = edit(k, d, 1, g);
        for &i in signed {
            if g.pm() < 0.0 {
                e[i] = -e[i];
            }
        }
        return e;
    }
    d.iter()
        .map(|v| {
            v * match size {
                0 => 1.0 + 0.01 * g.pm(),
                1 => 1.0 + 0.5 * g.pm(),
                _ => 3f64.powf(g.pm()),
            }
        })
        .collect()
}
const SIZES: [&str; 4] = ["±1%", "±50%", "×/÷3", "side"];

#[derive(Default)]
struct Count {
    n: usize,
    meant: usize,
    other: usize,
    wall: usize,
    gave_up: usize,
    sign: usize,
    pieces: Vec<usize>,
    us: Vec<f64>,
    // against the proved end: plain Newton, damped own, ezpz: elsewhere, none
    against: [[usize; 2]; 3],
    // at walls: how many each brought to the meant solution, or to another
    at_wall: [[usize; 2]; 3],
    first_walls: Vec<u64>,
    boxed: usize,
    never: usize,
}
type Job = (u64, Homotopy, Vec<f64>, Sketch);
/// Three threads over the cases, joined in the cases' order.
fn run(c: &mut Count, jobs: &[Job]) {
    let parts: Vec<Count> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..3)
            .map(|k| {
                sc.spawn(move || {
                    let mut c = Count::default();
                    jobs.iter()
                        .skip(k)
                        .step_by(3)
                        .for_each(|j| one(&mut c, j.0, &j.1, &j.2, &j.3));
                    c
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for p in parts {
        c.n += p.n;
        c.meant += p.meant;
        c.other += p.other;
        c.wall += p.wall;
        c.gave_up += p.gave_up;
        c.sign += p.sign;
        c.never += p.never;
        c.pieces.extend(p.pieces);
        c.us.extend(p.us);
        c.first_walls.extend(p.first_walls);
        for k in 0..3 {
            for q in 0..2 {
                c.against[k][q] += p.against[k][q];
                c.at_wall[k][q] += p.at_wall[k][q];
            }
        }
    }
    c.first_walls.sort();
}
fn one(c: &mut Count, seed: u64, h: &Homotopy, x0: &[f64], s: &Sketch) {
    let ext = extent(&s.x);
    let near = |a: &[f64], b: &[f64]| off(a, b) < 1e-5 * ext;
    c.n += 1;
    let t = Instant::now();
    let w = follow(h, x0);
    let us = t.elapsed().as_secs_f64() * 1e6;
    let e = ezp::solve(&s.cs, x0, ezp::default())
        .ok()
        .filter(|e| e.res < 1e-6);
    let o = own::solve(&s.cs, x0, Opts::default());
    let ends = [
        plain_newton(&s.cs, x0).map(|r| r.0),
        (o.res < 1e-9).then_some(o.x),
        e.map(|e| e.x),
    ];
    if ends.iter().flatten().all(|x| !near(x, &s.x)) {
        c.never += 1;
    }
    let wall = w.t < 1.0;
    if wall {
        c.wall += 1;
        // Stopped with J still well away from singular: the stepper gave up.
        c.gave_up += (det_sign(&h.cs_at(w.t), &w.x).1 > 1e-5 || w.pieces >= MOST) as usize;
        c.first_walls.push(seed);
        // An odd number of folds must lie between two solutions of opposite sign.
        c.sign += (det_sign(&s.cs, x0).0 != det_sign(&s.cs, &s.x).0) as usize;
        for (k, x) in ends.iter().enumerate() {
            if let Some(x) = x {
                c.at_wall[k][!near(x, &s.x) as usize] += 1;
            }
        }
    } else {
        if near(&w.x, &s.x) {
            c.meant += 1
        } else {
            c.other += 1
        }
        c.pieces.push(w.pieces);
        c.us.push(us);
        for (k, x) in ends.iter().enumerate() {
            match x {
                Some(x) => c.against[k][0] += !near(x, &w.x) as usize,
                None => c.against[k][1] += 1,
            }
        }
    }
}
fn say(k: &str, size: &str, c: &mut Count) {
    c.pieces.sort();
    c.us.sort_by(f64::total_cmp);
    let q = |f: f64| ((c.pieces.len() as f64 - 1.0) * f) as usize;
    let p = if c.pieces.is_empty() {
        "-".into()
    } else {
        format!(
            "{}/{}/{} pieces {:.0}/{:.0}/{:.0} µs",
            c.pieces[q(0.5)],
            c.pieces[q(0.9)],
            c.pieces[q(1.0)],
            c.us[q(0.5)],
            c.us[q(0.9)],
            c.us[q(1.0)]
        )
    };
    println!(
        "{k:9} {size:5} n {} | path: meant {} other {} WALL {} (gave up {}, det sign differs {}) | {p} | one box {} | vs proved end, elsewhere/none: newton {}/{} own {}/{} ezpz {}/{} | at walls meant/other: newton {}/{} own {}/{} ezpz {}/{} | no solver found meant {} | walls at {:?}",
        c.n,
        c.meant,
        c.other,
        c.wall,
        c.gave_up,
        c.sign,
        c.boxed,
        c.against[0][0],
        c.against[0][1],
        c.against[1][0],
        c.against[1][1],
        c.against[2][0],
        c.against[2][1],
        c.at_wall[0][0],
        c.at_wall[0][1],
        c.at_wall[1][0],
        c.at_wall[1][1],
        c.at_wall[2][0],
        c.at_wall[2][1],
        c.never,
        &c.first_walls[..c.first_walls.len().min(6)]
    );
}
fn wanted(kind: Option<&str>) -> Vec<(&'static str, &'static [f64], usize)> {
    let runs = std::env::args().nth(4).map_or(300, |r| r.parse().unwrap());
    KINDS
        .iter()
        .map(|k| (k.0, k.1, runs))
        .chain(HARD.iter().map(|k| (k.0, k.1, runs)))
        .filter(|k| kind.is_none_or(|w| w == k.0))
        .collect()
}
/// One dimension edited, timed alone on one thread, the best of three.
fn single() {
    println!(
        "load {}",
        std::fs::read_to_string("/proc/loadavg")
            .unwrap_or_default()
            .trim()
    );
    for (k, d, i) in KINDS {
        let w = build(k, d);
        for f in [1.01, 1.5, 3.0, 1.0 / 3.0] {
            let mut d2 = d.to_vec();
            d2[i] *= f;
            if k == "plate" {
                // The grid only fits a larger plate.
                d2.copy_from_slice(d);
                d2[0] *= f;
                d2[1] *= f;
            }
            if !valid(k, &d2) {
                println!("{k:9} ×{f:.2}: outside the shape");
                continue;
            }
            let s = build(k, &d2);
            let h = Homotopy::edit(&w.cs, &s.cs);
            let (mut best, mut newton) = (f64::INFINITY, f64::INFINITY);
            let mut r = None;
            for _ in 0..3 {
                let t = Instant::now();
                r = Some(follow(&h, &w.x));
                best = best.min(t.elapsed().as_secs_f64() * 1e6);
                let t = Instant::now();
                std::hint::black_box(plain_newton(&s.cs, &w.x));
                newton = newton.min(t.elapsed().as_secs_f64() * 1e6);
            }
            let r = r.unwrap();
            println!(
                "{k:9} ×{f:.2}: {} pieces ({} tries) {best:.0} µs, reached {} off {:.0e}; one box {}; plain Newton {newton:.0} µs",
                r.pieces,
                r.tries,
                r.t,
                off(&r.x, &s.x),
                one_box(&s.cs, &s.x, &w.x, extent(&s.x))
            );
        }
    }
}
/// Every dimension moved at once by a random factor, from the exact solution.
fn edits(kind: Option<&str>, row: Option<usize>) {
    println!("pieces and time are median/90%/max");
    for (k, d, runs) in wanted(kind) {
        let w = build(k, d);
        for size in (0..if matches!(k, "arm" | "jog") { 4 } else { 3 })
            .filter(|r| row.is_none_or(|w| w == *r))
        {
            let mut c = Count::default();
            let mut g = Rng(size as u64 + 40);
            let mut jobs: Vec<Job> = Vec::new();
            while jobs.len() < runs {
                let d2 = edit(k, d, size, &mut g);
                if valid(k, &d2) {
                    let s = build(k, &d2);
                    jobs.push((
                        jobs.len() as u64,
                        Homotopy::edit(&w.cs, &s.cs),
                        w.x.clone(),
                        s,
                    ));
                }
            }
            // One axis-aligned box at the new dimensions holding both solutions.
            c.boxed = jobs
                .iter()
                .filter(|j| one_box(&j.3.cs, &j.3.x, &w.x, extent(&j.3.x)))
                .count();
            run(&mut c, &jobs);
            say(k, SIZES[size], &mut c);
        }
    }
}
/// A rough draw as an arc tool leaves it: the ends are off, and each arc's centre is
/// equidistant from them, on the side and at the distance from the chord that it is meant to be.
fn drawn(s: &Sketch, frac: f64, seed: u64) -> Vec<f64> {
    let mut x = rough(&s.x, frac, seed);
    for c in &s.cs {
        let (C::Arc(c, a, b) | C::ArcR(c, a, b, _)) = *c else {
            continue;
        };
        let chord = |x: &[f64]| {
            let (u, v) = (x[b] - x[a], x[b + 1] - x[a + 1]);
            let l = u.hypot(v);
            (
                0.5 * (x[a] + x[b]),
                0.5 * (x[a + 1] + x[b + 1]),
                -v / l,
                u / l,
            )
        };
        let (mx, my, nx, ny) = chord(&s.x);
        let h = (s.x[c] - mx) * nx + (s.x[c + 1] - my) * ny;
        let (mx, my, nx, ny) = chord(&x);
        (x[c], x[c + 1]) = (mx + h * nx, my + h * ny);
    }
    x
}
/// The misfit of a rough draw taken linearly to zero.
fn roughs(kind: Option<&str>, row: Option<usize>, tool: bool) {
    for (k, d, runs) in wanted(kind) {
        let s = build(k, d);
        for (_, frac) in [0.02, 0.05, 0.1, 0.2]
            .into_iter()
            .enumerate()
            .filter(|r| row.is_none_or(|w| w == r.0))
        {
            let mut c = Count::default();
            let jobs: Vec<Job> = (0..runs as u64)
                .map(|seed| {
                    let x0 = if tool {
                        drawn(&s, frac, seed)
                    } else {
                        rough(&s.x, frac, seed)
                    };
                    (seed, Homotopy::misfit(&s.cs, &x0), x0, s.clone())
                })
                .collect();
            run(&mut c, &jobs);
            say(k, &format!("{:.0}%", frac * 100.0), &mut c);
        }
    }
}
/// One failure: the start, where the path stops, and the meant solution, as numbers to draw.
fn show(k: &str, edits: bool, size: f64, seed: u64) {
    let d = default(k);
    let (h, x0, s);
    if edits {
        let w = build(k, &d);
        let mut g = Rng(size as u64 + 40);
        let mut left = seed + 1;
        let mut d2 = d.clone();
        while left > 0 {
            d2 = edit(k, &d, size as usize, &mut g);
            left -= valid(k, &d2) as u64;
        }
        println!("dims {d:?} -> {d2:?}");
        s = build(k, &d2);
        h = Homotopy::edit(&w.cs, &s.cs);
        x0 = w.x;
    } else {
        s = build(k, &d);
        x0 = rough(&s.x, size, seed);
        h = Homotopy::misfit(&s.cs, &x0);
    }
    let w = follow(&h, &x0);
    let e = own::solve(&s.cs, &x0, Opts::default());
    println!(
        "stops at t = {} after {} pieces; own res {:.0e} off {:.1e}",
        w.t,
        w.pieces,
        e.res,
        off(&e.x, &s.x)
    );
    println!(
        "det sign, last/first pivot: start {:?} stop {:?} meant {:?}",
        det_sign(&s.cs, &x0),
        det_sign(&h.cs_at(w.t), &w.x),
        det_sign(&s.cs, &s.x)
    );
    for (n, x) in [
        ("start", &x0),
        ("stop", &w.x),
        ("meant", &s.x),
        ("own", &e.x),
    ] {
        println!(
            "PTS {n} {}",
            x.iter()
                .map(|v| format!("{v:.4}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
}
