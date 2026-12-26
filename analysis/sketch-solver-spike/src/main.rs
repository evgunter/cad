use sketch_solver_spike::cons::*;
use sketch_solver_spike::kraw::*;
use sketch_solver_spike::own::{self, Opts, Rng, Status, diagnose, extent};
use sketch_solver_spike::sketches::*;
use sketch_solver_spike::{ezp, rough};
use std::time::Instant;

fn main() {
    let which = std::env::args().nth(1).unwrap_or("all".into());
    let all: [(&str, fn()); 11] = [
        ("check", check),
        ("rough", rough_starts),
        ("redim", redim),
        ("sweep", sweep),
        ("variants", variants_table),
        ("redundant", redundant),
        ("bits", bits),
        ("time", time),
        ("kraw", kraw),
        ("hull", hull),
        ("scale", scale),
    ];
    for (n, f) in all {
        if which == n || which == "all" {
            println!("\n== {n}");
            let t = Instant::now();
            f();
            println!("({n}: {:.1} s)", t.elapsed().as_secs_f64());
        }
    }
}
fn kinds() -> Vec<(&'static str, Vec<f64>, usize)> {
    KINDS.iter().map(|k| (k.0, k.1.to_vec(), k.2)).collect()
}
fn off(a: &[f64], b: &[f64]) -> f64 {
    max_abs(&a.iter().zip(b).map(|(a, b)| a - b).collect::<Vec<_>>())
}
fn med<T: PartialOrd + Copy>(v: &mut [T]) -> T {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// Both translations hold at the closed-form solution, and each sketch is regular there.
fn check() {
    for (k, d) in HARD {
        let s = build(k, d);
        let g = diagnose(&s.cs, &s.x);
        let e = ezp::solve(&s.cs, &s.x, ezp::default()).unwrap();
        println!(
            "hard {k}: {} vars, rank {}, residual {:.1e}, ezpz unsat {:?}",
            s.x.len(),
            g.rank,
            max_abs(&residual(&s.cs, &s.x)),
            e.unsat
        );
    }
    println!(
        "sketch     vars eqs rank generic matching | residual at closed form: ours, ezpz-iters, ezpz-unsat"
    );
    for (k, d, _) in kinds() {
        let s = build(k, &d);
        let g = diagnose(&s.cs, &s.x);
        let e = ezp::solve(&s.cs, &s.x, ezp::default()).unwrap();
        println!(
            "{k:10} {:4} {:3} {:4} {:7} {:8} | {:.1e} {} {:?}",
            s.x.len(),
            g.rows,
            g.rank,
            g.generic,
            g.matching,
            max_abs(&residual(&s.cs, &s.x)),
            e.iters,
            e.unsat
        );
    }
}

#[derive(Default)]
struct Tally {
    meant: usize,
    other: usize,
    fail: usize,
    iters: Vec<usize>,
    res: Vec<f64>,
}
impl Tally {
    fn put(&mut self, s: &Sketch, x: &[f64], res: f64, iters: usize, tol: f64) {
        if !(res <= tol) {
            self.fail += 1;
            return;
        }
        if off(x, &s.x) <= 1e-5 * extent(&s.x) {
            self.meant += 1
        } else {
            self.other += 1
        }
        self.iters.push(iters);
        self.res.push(res);
    }
    fn show(&mut self) -> String {
        if self.res.is_empty() {
            return format!("{:4}/{:3}/{:3}  -", self.meant, self.other, self.fail);
        }
        let mx = *self.iters.iter().max().unwrap();
        format!(
            "{:4}/{:3}/{:3} it {:2}..{:3} res {:.0e}..{:.0e}",
            self.meant,
            self.other,
            self.fail,
            med(&mut self.iters),
            mx,
            med(&mut self.res),
            max_abs(&self.res)
        )
    }
}
/// meant root / another root / no solution, then iterations median..max and residual median..max.
/// ezpz counts as solved at 1e-7, since its own target is 1e-8 in its own residuals.
fn rough_starts() {
    println!("(meant/other/none, iterations median..max, residual median..max)");
    for (k, d, _) in kinds() {
        let s = build(k, &d);
        let runs = if k == "plate" { 40 } else { 200 };
        for frac in [0.05, 0.1, 0.2] {
            let (mut e, mut et, mut o, mut o9, mut ol) = (
                Tally::default(),
                Tally::default(),
                Tally::default(),
                Tally::default(),
                Tally::default(),
            );
            let (mut pol, mut poli) = (0.0f64, 0);
            for seed in 0..runs {
                let x0 = rough(&s.x, frac, seed);
                match ezp::solve(&s.cs, &x0, ezp::default()) {
                    Ok(r) => {
                        e.put(&s, &r.x, r.res, r.iters, 1e-7);
                        if r.res <= 1e-7 {
                            let p = own::solve(&s.cs, &r.x, Opts::default());
                            pol = pol.max(p.res);
                            poli = poli.max(p.iters);
                        }
                    }
                    Err(_) => e.fail += 1,
                }
                if let Ok(r) = ezp::solve(&s.cs, &x0, ezp::tight()) {
                    et.put(&s, &r.x, r.res, r.iters, 1e-7);
                }
                let r = own::solve(&s.cs, &x0, Opts::default());
                o.put(&s, &r.x, r.res, r.iters, 1e-9);
                let r = own::solve(
                    &s.cs,
                    &x0,
                    Opts {
                        stop: 1e-9,
                        ..Opts::default()
                    },
                );
                o9.put(&s, &r.x, r.res, r.iters, 1e-9);
                let r = own::solve(
                    &s.cs,
                    &x0,
                    Opts {
                        cap: f64::INFINITY,
                        ..Opts::default()
                    },
                );
                ol.put(&s, &r.x, r.res, r.iters, 1e-9);
            }
            println!(
                "{k:9} {frac:4} ezpz default  {}   polished: {pol:.0e} in {poli}",
                e.show()
            );
            println!("               ezpz tight    {}", et.show());
            println!("               own to 1e-9   {}", o9.show());
            println!("               own to floor  {}", o.show());
            println!("               own, no cap   {}", ol.show());
        }
    }
}

/// From the exact solution, one dimension changed.
fn redim() {
    println!(
        "sketch, new dimension | verdict (off the meant solution), iterations, residual: ezpz default; own to floor (iterations to 1e-9)"
    );
    for (k, d, i) in kinds() {
        let w = build(k, &d);
        for f in [1.01, 1.1, 1.3, 0.7] {
            let mut d2 = d.clone();
            d2[i] *= f;
            let s = build(k, &d2);
            let e = ezp::solve(&s.cs, &w.x, ezp::default()).unwrap();
            let o = own::solve(&s.cs, &w.x, Opts::default());
            let v = |x: &[f64], r: f64| {
                if r > 1e-7 {
                    "NONE"
                } else if off(x, &s.x) < 1e-5 * extent(&s.x) {
                    "meant"
                } else {
                    "OTHER"
                }
            };
            println!(
                "{k:9} ×{f:4} | {} {} {:.0e} | {} {} ({:?}) {:.0e}",
                v(&e.x, e.res),
                e.iters,
                e.res,
                v(&o.x, o.res),
                o.iters,
                o.at9,
                o.res
            );
        }
    }
}

/// A dimension moves in steps, each solve started from the last answer (walk) or
/// from the first solution (fixed). Runs of equal verdicts are printed.
fn sweep() {
    let cases: [(&str, usize, f64, f64, usize); 8] = [
        ("triangle", 0, 50.0, 85.0, 70),
        ("triangle", 0, 50.0, 1.0, 98),
        ("slot", 0, 60.0, 1.0, 118),
        ("rrect", 2, 10.0, 35.0, 100),
        ("rrect", 0, 100.0, 10.0, 90),
        ("bracket", 3, 8.0, 50.0, 84),
        ("chain", 2, 1.0, 3.1, 105),
        ("incircle", 0, 50.0, 80.0, 60),
    ];
    for (k, i, from, to, steps) in cases {
        let mut d = default(k);
        d[i] = from;
        let w = build(k, &d);
        println!("{k} dimension {i}: {from} → {to} in {steps} steps");
        for (label, ez, walk) in [
            ("ezpz walk ", true, true),
            ("ezpz fixed", true, false),
            ("own walk  ", false, true),
            ("own fixed ", false, false),
        ] {
            let mut x = w.x.clone();
            let mut runs: Vec<(String, f64, f64)> = Vec::new();
            for t in 1..=steps {
                let v = from + (to - from) * t as f64 / steps as f64;
                d[i] = v;
                let s = build(k, &d);
                let st = if walk { &x } else { &w.x };
                let (y, res) = if ez {
                    match ezp::solve(&s.cs, st, ezp::default()) {
                        Ok(e) => (e.x, e.res),
                        Err(_) => (x.clone(), f64::INFINITY),
                    }
                } else {
                    let o = own::solve(&s.cs, st, Opts::default());
                    (o.x, o.res)
                };
                let tol = if ez { 1e-7 } else { 1e-9 };
                let r = if res > tol {
                    "none"
                } else if off(&y, &s.x) < 1e-3 {
                    "meant"
                } else {
                    "OTHER"
                };
                x = y;
                match runs.last_mut() {
                    Some(l) if l.0 == r => l.2 = v,
                    _ => runs.push((r.into(), v, v)),
                }
            }
            let txt: Vec<String> = runs
                .iter()
                .take(7)
                .map(|(r, a, b)| format!("{r} {a:.4}..{b:.4}"))
                .collect();
            println!(
                "  {label} {}{}",
                txt.join(", "),
                if runs.len() > 7 {
                    format!(", … {} runs", runs.len())
                } else {
                    String::new()
                }
            );
        }
    }
}

fn variants_table() {
    for (k, v, s) in variants() {
        println!("\n{k} / {v}: {} vars, {} eqs", s.x.len(), rows(&s.cs));
        for (label, x0) in [("exact", s.x.clone()), ("rough", rough(&s.x, 0.05, 3))] {
            match ezp::solve(&s.cs, &x0, ezp::default()) {
                Ok(e) => println!(
                    "  {label} ezpz: res {:.1e} off {:.1e} it {} converged {} unsat {:?} warned {:?} free {:?}",
                    e.res,
                    off(&e.x, &s.x),
                    e.iters,
                    e.converged,
                    e.unsat.iter().map(|&i| s.cs[i]).collect::<Vec<_>>(),
                    e.warned,
                    ezp::free(&s.cs, &x0)
                ),
                Err(e) => println!("  {label} ezpz: ERROR {e}"),
            }
            let o = own::solve(&s.cs, &x0, Opts::default());
            let g = diagnose(&s.cs, &o.x);
            println!(
                "  {label} own : res {:.1e} off {:.1e} it {} (1e-9 at {:?}) {:?} rank {} generic {} matching {} free {:?}",
                o.res,
                off(&o.x, &s.x),
                o.iters,
                o.at9,
                o.status,
                g.rank,
                g.generic,
                g.matching,
                g.free
            );
            for (c, with, miss) in &g.dependent {
                println!(
                    "        dependent {:?} on {:?}, misses by {miss:.1e}",
                    s.cs[*c],
                    with.iter().map(|&i| s.cs[i]).collect::<Vec<_>>()
                );
            }
        }
    }
    // The extra dimension asked about at the solution it was added to.
    println!();
    for (k, v, s) in variants() {
        if v == "contra" {
            for (c, with, miss) in diagnose(&s.cs, &s.x).dependent {
                let w = with.iter().map(|&i| s.cs[i]).collect::<Vec<_>>();
                println!(
                    "{k}, contra, asked at the old solution: {:?} on {w:?}, misses by {miss:.1e}",
                    s.cs[c]
                );
            }
        }
    }
    // a draw with all three corners on one line, for a triangle that is not flat
    let s = build("triangle", &default("triangle"));
    let x0 = [0.0, 0.0, 50.0, 0.0, 20.0, 0.0];
    let e = ezp::solve(&s.cs, &x0, ezp::default()).unwrap();
    let o = own::solve(&s.cs, &x0, Opts::default());
    println!(
        "\ntriangle drawn flat: ezpz {:?} res {:.1e} converged {} unsat {:?}",
        e.x, e.res, e.converged, e.unsat
    );
    println!(
        "                     own  {:?} res {:.1e} {:?} rank {}",
        o.x,
        o.res,
        o.status,
        diagnose(&s.cs, &o.x).rank
    );
}

/// Every constraint said k times over, and the consistent extra dimensions.
fn redundant() {
    println!(
        "sketch, copies | solution moved (max coordinate), iterations, residual, over 20 starts at 5%"
    );
    for (k, d, _) in kinds() {
        let s = build(k, &d);
        for copies in [2, 4] {
            let cs: Vec<C> = (0..copies).flat_map(|_| s.cs.clone()).collect();
            let (mut me, mut mo, mut ie, mut io, mut re, mut ro) =
                (0.0f64, 0.0f64, (0, 0), (0, 0), 0.0f64, 0.0f64);
            for seed in 0..20 {
                let x0 = rough(&s.x, 0.05, seed);
                let (a, b) = (
                    ezp::solve(&s.cs, &x0, ezp::default()).unwrap(),
                    ezp::solve(&cs, &x0, ezp::default()).unwrap(),
                );
                me = me.max(off(&a.x, &b.x));
                ie = (ie.0.max(a.iters), ie.1.max(b.iters));
                re = re.max(b.res);
                let (a, b) = (
                    own::solve(&s.cs, &x0, Opts::default()),
                    own::solve(&cs, &x0, Opts::default()),
                );
                mo = mo.max(off(&a.x, &b.x));
                io = (io.0.max(a.at9.unwrap_or(99)), io.1.max(b.at9.unwrap_or(99)));
                ro = ro.max(b.res);
            }
            println!(
                "{k:9} ×{copies} | ezpz {me:.0e} it {}→{} {re:.0e} | own {mo:.0e} it(1e-9) {}→{} {ro:.0e}",
                ie.0, ie.1, io.0, io.1
            );
        }
    }
}

fn bits() {
    let same = |a: &[f64], b: &[f64]| a.iter().zip(b).all(|(a, b)| a.to_bits() == b.to_bits());
    println!(
        "sketch | bit-identical of 50: rerun, constraints shuffled, variables renumbered; largest difference"
    );
    for (k, d, _) in kinds() {
        let s = build(k, &d);
        let n = s.x.len();
        for (name, ez) in [("ezpz", true), ("own", false)] {
            let f = |cs: &[C], x: &[f64]| {
                if ez {
                    ezp::solve(cs, x, ezp::default()).unwrap().x
                } else {
                    own::solve(cs, x, Opts::default()).x
                }
            };
            let (mut a, mut b, mut c, mut worst, mut worst2) = (0, 0, 0, 0.0f64, 0.0f64);
            for seed in 0..50 {
                let x0 = rough(&s.x, 0.05, 11);
                let y = f(&s.cs, &x0);
                a += same(&y, &f(&s.cs, &x0)) as usize;
                let mut g = Rng(1000 + seed);
                let mut cs = s.cs.clone();
                g.shuffle(&mut cs);
                let z = f(&cs, &x0);
                b += same(&y, &z) as usize;
                worst = worst.max(off(&y, &z));
                // Renumber: reverse the order of the variable pairs and single variables.
                let to = renumber(&s, &mut g);
                let cs2: Vec<C> = s.cs.iter().map(|q| moved(q, &to)).collect();
                let mut x2 = vec![0.0; n];
                (0..n).for_each(|i| x2[to[i]] = x0[i]);
                let w = f(&cs2, &x2);
                let back: Vec<f64> = (0..n).map(|i| w[to[i]]).collect();
                c += same(&y, &back) as usize;
                worst2 = worst2.max(off(&y, &back));
            }
            println!("{k:9} {name:4} | {a} {b} {c}; {worst:.0e} {worst2:.0e}");
        }
    }
    for w in 0..2 {
        let h: Vec<String> = (0..7)
            .map(|k| format!("{:016x}", sketch_solver_spike::solve_hash(w, k)))
            .collect();
        println!("hash {} {}", ["ezpz", "own "][w as usize], h.join(" "));
    }
}
/// A shuffled numbering that keeps each point's y beside its x.
fn renumber(s: &Sketch, g: &mut Rng) -> Vec<usize> {
    let scalars: Vec<usize> =
        s.cs.iter()
            .flat_map(|c| match *c {
                C::EqS(a, b) => vec![a, b],
                C::TanL(_, _, _, r) | C::DistV(_, _, r) => vec![r],
                _ => vec![],
            })
            .collect();
    let mut units = Vec::new();
    let mut i = 0;
    while i < s.x.len() {
        let w = if scalars.contains(&i) { 1 } else { 2 };
        units.push((i, w));
        i += w;
    }
    g.shuffle(&mut units);
    let (mut to, mut at) = (vec![0; s.x.len()], 0);
    for (i, w) in units {
        (0..w).for_each(|k| to[i + k] = at + k);
        at += w;
    }
    to
}
fn moved(c: &C, t: &[usize]) -> C {
    use C::*;
    match *c {
        Fix(a, v) => Fix(t[a], v),
        EqS(a, b) => EqS(t[a], t[b]),
        Hor(a, b) => Hor(t[a], t[b]),
        Ver(a, b) => Ver(t[a], t[b]),
        HDist(a, b, v) => HDist(t[a], t[b], v),
        VDist(a, b, v) => VDist(t[a], t[b], v),
        Dist(a, b, v) => Dist(t[a], t[b], v),
        Arc(a, b, c) => Arc(t[a], t[b], t[c]),
        ArcR(a, b, c, r) => ArcR(t[a], t[b], t[c], r),
        EqLen(a, b, c, d) => EqLen(t[a], t[b], t[c], t[d]),
        Par(a, b, c, d) => Par(t[a], t[b], t[c], t[d]),
        Perp(a, b, c, d) => Perp(t[a], t[b], t[c], t[d]),
        Ang(a, b, c, d, v) => Ang(t[a], t[b], t[c], t[d], v),
        PLD(a, b, c, v) => PLD(t[a], t[b], t[c], v),
        TanL(a, b, c, r) => TanL(t[a], t[b], t[c], t[r]),
        DistV(a, b, r) => DistV(t[a], t[b], t[r]),
    }
}

/// Microseconds per solve: 10th, 50th and 90th percentile over repeats of ten starts.
fn time() {
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    println!("load {}", load.trim());
    for (k, d, i) in kinds() {
        let s = build(k, &d);
        let reps = if k == "plate" { 3 } else { 40 };
        let mut d2 = d.clone();
        d2[i] *= 1.1;
        let s2 = build(k, &d2);
        let starts: Vec<Vec<f64>> = (0..10).map(|q| rough(&s.x, 0.1, q)).collect();
        let go = |f: &dyn Fn(&[C], &[f64]) -> usize, cs: &[C], xs: &[Vec<f64>]| {
            let mut v = Vec::new();
            for _ in 0..reps {
                for x in xs {
                    let t = Instant::now();
                    std::hint::black_box(f(cs, x));
                    v.push(t.elapsed().as_secs_f64() * 1e6);
                }
            }
            v.sort_by(f64::total_cmp);
            format!(
                "{:6.0} {:6.0} {:6.0}",
                v[v.len() / 10],
                v[v.len() / 2],
                v[v.len() * 9 / 10]
            )
        };
        let e = |cs: &[C], x: &[f64]| ezp::solve(cs, x, ezp::default()).unwrap().iters;
        let ea = |cs: &[C], x: &[f64]| ezp::free(cs, x).map_or(0, |v| v.len());
        let o9 = |cs: &[C], x: &[f64]| {
            own::solve(
                cs,
                x,
                Opts {
                    stop: 1e-9,
                    ..Opts::default()
                },
            )
            .iters
        };
        let of = |cs: &[C], x: &[f64]| own::solve(cs, x, Opts::default()).iters;
        let dg = |cs: &[C], x: &[f64]| diagnose(cs, x).rank;
        let one = vec![s.x.clone(); 10];
        println!(
            "{k:9} rough 10%: ezpz {} | ezpz+analysis {} | own 1e-9 {} | own floor {}",
            go(&e, &s.cs, &starts),
            go(&ea, &s.cs, &starts),
            go(&o9, &s.cs, &starts),
            go(&of, &s.cs, &starts)
        );
        println!(
            "          redim ×1.1: ezpz {} | own 1e-9 {} | own floor {} | own diagnosis {}",
            go(&e, &s2.cs, &one),
            go(&o9, &s2.cs, &one),
            go(&of, &s2.cs, &one),
            go(&dg, &s2.cs, &one)
        );
    }
}

fn show(r: Option<(f64, f64)>) -> String {
    r.map_or("never".into(), |(a, b)| format!("{a:.0e} .. {b:.1e}"))
}
fn kraw() {
    println!(
        "cube half-widths at which K(X) ⊂ int X, about the solution polished by own; extent beside"
    );
    for (k, d, _) in kinds() {
        let s = build(k, &d);
        let x = own::solve(&s.cs, &rough(&s.x, 0.02, 1), Opts::default()).x;
        let e = ezp::solve(&s.cs, &rough(&s.x, 0.02, 1), ezp::default()).unwrap();
        let f = frame(&s.cs, &x);
        let ext = extent(&x);
        let t = Instant::now();
        let _ = krawczyk(&s.cs, &x, &vec![1e-6; x.len()], &f);
        let one = t.elapsed().as_secs_f64() * 1e6;
        println!(
            "{k:9} extent {ext:.0}: {}   about ezpz's unpolished answer (res {:.0e}): {}   one test {one:.0} µs",
            show(range(&s.cs, &x, &f, ext)),
            e.res,
            show(range(&s.cs, &e.x, &frame(&s.cs, &e.x), ext))
        );
    }
    println!(
        "\nvariants: rows left out / variables held, then the leftover equations' enclosure over K(X)"
    );
    for (k, v, s) in variants() {
        if v == "contra" {
            continue;
        }
        let o = own::solve(&s.cs, &rough(&s.x, 0.02, 1), Opts::default());
        let f = frame(&s.cs, &o.x);
        let r = range(&s.cs, &o.x, &f, extent(&o.x));
        print!(
            "{k:9} {v:24} res {:.0e} {} left out {:?} held {:?}",
            o.res,
            show(r),
            f.left_out,
            f.held
        );
        if let Some((lo, _)) = r {
            let kx = krawczyk(&s.cs, &o.x, &vec![lo; o.x.len()], &f).unwrap();
            let mut bx: Vec<_> =
                o.x.iter()
                    .map(|&v| sketch_solver_spike::num::Iv::new(v, v))
                    .collect();
            f.cols.iter().zip(&kx).for_each(|(&c, k)| bx[c] = *k);
            let rx = residual(&s.cs, &bx);
            f.left_out
                .iter()
                .for_each(|&l| print!("  eq {l} in [{:.0e}, {:.0e}]", rx[l].lo, rx[l].hi));
        }
        println!();
    }
    println!(
        "\ntriangle with sides 40, 35 and base 75 − δ: apex height, range, own iterations, σ proxy (last pivot / first)"
    );
    for p in [1.0, 1e-1, 1e-2, 1e-3, 1e-4, 1e-6, 1e-8, 1e-10, 1e-12] {
        let s = build("triangle", &[75.0 - p, 40.0, 35.0]);
        let o = own::solve(&s.cs, &rough(&s.x, 0.02, 1), Opts::default());
        let q = own::qrcp(jacobian(&s.cs, &s.x).1, 6, 0.0);
        let square = Frame {
            rows: (0..6).collect(),
            cols: (0..6).collect(),
            ..Default::default()
        };
        println!(
            "δ {p:.0e}: h {:.1e}, {} (about the closed form), solved res {:.0e} off {:.0e} it {}, pivot {:.0e}; ezpz off {:.0e}",
            s.x[5],
            show(range(&s.cs, &s.x, &square, 75.0)),
            o.res,
            off(&o.x, &s.x),
            o.iters,
            q.a[5][5].abs() / q.a[0][0].abs(),
            ezp::solve(&s.cs, &rough(&s.x, 0.02, 1), ezp::default())
                .map_or(f64::NAN, |e| off(&e.x, &s.x))
        );
    }
}

/// W2 asks for one box that holds both the witness and the candidate. The largest
/// change of one dimension at which one is found, centred on the candidate.
fn hull() {
    println!("sketch | largest change up and down at which one box holds both");
    for (k, d, _) in kinds() {
        let w = build(k, &d);
        for i in 0..d.len() {
            let mut line = format!("{k:9} dim {i} = {:5}:", d[i]);
            for sign in [1.0, -1.0] {
                let mut best = 0.0;
                for p in 0..(if k == "plate" { 40 } else { 60 }) {
                    let f = 1e-4 * 1.2f64.powi(p);
                    let mut d2 = d.clone();
                    d2[i] *= 1.0 + sign * f;
                    if f > 0.99 {
                        break;
                    }
                    let s = build(k, &d2);
                    if s.x.iter().any(|v| v.is_nan()) || !one_box(&s.cs, &s.x, &w.x, extent(&s.x)) {
                        break;
                    }
                    best = f;
                }
                line += &format!(
                    "  {}{:.2}%",
                    if sign > 0.0 { "+" } else { "-" },
                    100.0 * best
                );
            }
            println!("{line}");
        }
    }
}

/// The same sketch at other sizes, from a rough start at 5%.
fn scale() {
    println!(
        "sketch, scale | relative error of the solution over 20 starts, solved to the meant root; what ezpz said"
    );
    for k in ["triangle", "slot", "rrect", "chain"] {
        for sc in [1e-6, 1e-5, 1e-4, 1e-3, 1.0, 1e3, 1e6] {
            let mut d = default(k);
            d.iter_mut().enumerate().for_each(|(i, v)| {
                if !(k == "chain" && i == 2) {
                    *v *= sc
                }
            });
            let s = build(k, &d);
            let ext = extent(&s.x);
            let (mut ge, mut go, mut we, mut wo, mut said) = (0, 0, 0.0f64, 0.0f64, 0);
            for seed in 0..20 {
                let x0 = rough(&s.x, 0.05, seed);
                let (mut a, mut sat) = (f64::INFINITY, false);
                if let Ok(e) = ezp::solve(&s.cs, &x0, ezp::default()) {
                    (a, sat) = (off(&e.x, &s.x) / ext, e.unsat.is_empty());
                }
                ge += (a < 1e-5) as usize;
                we = we.max(a);
                said += (sat && a >= 1e-5) as usize;
                let o = own::solve(&s.cs, &x0, Opts::default());
                let b = off(&o.x, &s.x) / ext;
                go += (b < 1e-5 && o.status == Status::Solved) as usize;
                wo = wo.max(b);
            }
            println!(
                "{k:9} {sc:.0e} | ezpz {ge}/20 worst {we:.0e}, reported satisfied but off: {said} | own {go}/20 worst {wo:.0e}"
            );
        }
    }
}
