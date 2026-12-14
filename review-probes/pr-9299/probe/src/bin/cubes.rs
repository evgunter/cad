use probe::*;
use mesh::read_bounds;
use std::time::Instant;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let k: usize = a[1].parse().unwrap(); let pitch: f64 = a[2].parse().unwrap(); let jit: f64 = a.get(3).map_or(0.0, |s| s.parse().unwrap());
    let mut r = Rng(42);
    let mut t = Vec::new();
    for x in 0..k { for y in 0..k { for z in 0..k {
        let lo = [pitch * x as f64 + jit * r.unit(), pitch * y as f64 + jit * r.unit(), pitch * z as f64 + jit * r.unit()];
        t.extend(cube(lo, [lo[0] + 1.0, lo[1] + 1.0, lo[2] + 1.0])); } } }
    let n = t.len(); let m = mesh_of(&[(1, t)]);
    let t0 = Instant::now(); let res = read_bounds(&m).is_ok(); let dt = t0.elapsed().as_secs_f64();
    println!("{} cubes pitch {pitch} jitter {jit}: {n} tris {dt:.3} s pass={res}", k * k * k);
}
