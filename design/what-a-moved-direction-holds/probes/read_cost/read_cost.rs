//! Round 3 probe: what a normalizing read costs at `f64`, outside the kernel.
//! Build and run: rustc -O read_cost.rs && ./read_cost
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy)]
struct V(f64, f64, f64);
#[derive(Clone, Copy)]
struct Line { o: V, d: V }

#[inline(never)] fn at_stored_unit(l: &Line, t: f64) -> V { V(l.o.0 + t * l.d.0, l.o.1 + t * l.d.1, l.o.2 + t * l.d.2) }
#[inline(never)] fn at_read_unit(l: &Line, t: f64) -> V {
    let n = (l.d.0 * l.d.0 + l.d.1 * l.d.1 + l.d.2 * l.d.2).sqrt();
    let u = V(l.d.0 / n, l.d.1 / n, l.d.2 / n);
    V(l.o.0 + t * u.0, l.o.1 + t * u.1, l.o.2 + t * u.2)
}
#[inline(never)] fn at_scaled_t(l: &Line, t: f64) -> V {
    let s = t / (l.d.0 * l.d.0 + l.d.1 * l.d.1 + l.d.2 * l.d.2).sqrt();
    V(l.o.0 + s * l.d.0, l.o.1 + s * l.d.1, l.o.2 + s * l.d.2)
}
// a distance from a point to the line's foot along it, (p - o).d : the other common read
#[inline(never)] fn along_stored(l: &Line, p: V) -> f64 { (p.0 - l.o.0) * l.d.0 + (p.1 - l.o.1) * l.d.1 + (p.2 - l.o.2) * l.d.2 }
#[inline(never)] fn along_read(l: &Line, p: V) -> f64 {
    ((p.0 - l.o.0) * l.d.0 + (p.1 - l.o.1) * l.d.1 + (p.2 - l.o.2) * l.d.2) / (l.d.0 * l.d.0 + l.d.1 * l.d.1 + l.d.2 * l.d.2).sqrt()
}

fn time(name: &str, n: u64, mut f: impl FnMut(u64) -> f64) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        let mut acc = 0.0;
        for i in 0..n { acc += f(i); }
        black_box(acc);
        best = best.min(t.elapsed().as_secs_f64() * 1e9 / n as f64);
    }
    println!("{name:<44} {best:6.2} ns/call");
    best
}

fn main() {
    let lines: Vec<Line> = (0..1024).map(|i| { let a = i as f64 * 0.37; Line { o: V(a, 1.0 - a, 2.0), d: V(a.cos() * 0.6, a.sin() * 0.6, 0.8) } }).collect();
    let n = 50_000_000;
    println!("independent calls (each call's result is summed; calls can overlap in the pipeline):");
    let a = time("Line::at, stored unit", n, |i| { let p = at_stored_unit(black_box(&lines[(i & 1023) as usize]), i as f64 * 1e-6); p.0 + p.1 + p.2 });
    let b = time("Line::at, unit read per call (sqrt + 3 div)", n, |i| { let p = at_read_unit(black_box(&lines[(i & 1023) as usize]), i as f64 * 1e-6); p.0 + p.1 + p.2 });
    let c = time("Line::at, t scaled (sqrt + 1 div)", n, |i| { let p = at_scaled_t(black_box(&lines[(i & 1023) as usize]), i as f64 * 1e-6); p.0 + p.1 + p.2 });
    let d = time("(p - o).d, stored unit", n, |i| along_stored(black_box(&lines[(i & 1023) as usize]), V(i as f64 * 1e-6, 0.5, 0.25)));
    let e = time("(p - o).d / |d|, read per call", n, |i| along_read(black_box(&lines[(i & 1023) as usize]), V(i as f64 * 1e-6, 0.5, 0.25)));
    println!("ratios: at {:.1}x (3 div), {:.1}x (1 div); along {:.1}x", b / a, c / a, e / d);
    println!("dependent chain (each call's t comes from the last result, as a Newton walk along a line would):");
    let n2 = 20_000_000;
    let l = lines[7];
    for (name, f) in [("stored unit", at_stored_unit as fn(&Line, f64) -> V), ("unit read per call", at_read_unit), ("t scaled", at_scaled_t)] {
        let mut best = f64::MAX;
        for _ in 0..5 {
            let t0 = Instant::now(); let mut t = 0.5;
            for _ in 0..n2 { let p = f(black_box(&l), t); t = (p.0 + p.1 + p.2) * 1e-3; }
            black_box(t); best = best.min(t0.elapsed().as_secs_f64() * 1e9 / n2 as f64);
        }
        println!("  {name:<42} {best:6.2} ns/call");
    }
}
