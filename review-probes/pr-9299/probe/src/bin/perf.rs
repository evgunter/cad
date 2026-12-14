use probe::*;
use mesh::read_bounds;
use std::time::Instant;

/// UV sphere, n meridians, m parallels (m>=2 bands), outward, radius r.
fn sphere(n: usize, m: usize, r: f64, c: P) -> Vec<T> {
    let pt = |i: usize, j: usize| -> P {
        let th = std::f64::consts::PI * j as f64 / m as f64;
        let ph = 2.0 * std::f64::consts::PI * (i % n) as f64 / n as f64;
        if j == 0 { return [c[0], c[1], c[2] + r]; }
        if j == m { return [c[0], c[1], c[2] - r]; }
        [c[0] + r * th.sin() * ph.cos(), c[1] + r * th.sin() * ph.sin(), c[2] + r * th.cos()]
    };
    let mut t = Vec::new();
    for i in 0..n { for j in 0..m {
        let (a, b, cc, d) = (pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1));
        if j > 0 { t.push([a, d, b]); }
        if j + 1 < m { t.push([b, d, cc]); } else if j == 0 { } 
        if j == 0 && m == 1 { }
    }}
    t
}
fn time(name: &str, tris: Vec<T>) {
    let n = tris.len();
    let m = mesh_of(&[(1, tris)]);
    let t0 = Instant::now();
    let r = read_bounds(&m).map(|_| ());
    let dt = t0.elapsed().as_secs_f64();
    println!("{name}: {n} tris, {:.3} s, {:.2} us/tri, {}", dt, dt * 1e6 / n as f64, match r { Ok(()) => "PASS".to_string(), Err(e) => format!("REFUSE {:?}", e.failure).chars().take(90).collect() });
}
fn main() {
    let which: Vec<String> = std::env::args().skip(1).collect();
    let on = |k: &str| which.is_empty() || which.iter().any(|w| w == k);
    if on("sphere") { for (n, m) in [(16, 8), (64, 32), (200, 100), (700, 350), (1600, 800)] { time(&format!("sphere {n}x{m}"), sphere(n, m, 1.0, [0.0; 3])); } }
    if on("pole") { for n in [500, 2000, 8000] { time(&format!("pole fan n={n} (m=2)"), sphere(n, 2, 1.0, [0.0; 3])); } }
    if on("cubes") { for k in [5usize, 10, 16, 22] { let mut t = Vec::new(); for x in 0..k { for y in 0..k { for z in 0..k { let lo = [2.0 * x as f64, 2.0 * y as f64, 2.0 * z as f64]; t.extend(cube(lo, [lo[0] + 1.0, lo[1] + 1.0, lo[2] + 1.0])); } } } time(&format!("{} disjoint cubes", k * k * k), t); } }
    if on("shell") { for (n, m) in [(64, 32), (200, 100), (400, 200)] { let mut t = sphere(n, m, 1.0, [0.0; 3]); let mut i = sphere(n, m, 1.0 - 1e-6, [0.0; 3]); flip(&mut i); t.extend(i); time(&format!("thin shell (gap 1e-6) {n}x{m}"), t); } }
    if on("shell2") { for (n, m) in [(64, 32), (200, 100)] { let mut t = sphere(n, m, 1.0, [0.0; 3]); let mut i = sphere(n + 1, m, 1.0 - 1e-6, [0.0; 3]); flip(&mut i); t.extend(i); time(&format!("thin shell, mismatched meridians {n}x{m}"), t); } }
    if on("cross") { for (n, m) in [(64, 32), (200, 100)] { let mut t = sphere(n, m, 1.0, [0.0; 3]); t.extend(sphere(n, m, 1.0, [0.5, 0.1, 0.05])); time(&format!("two spheres crossing {n}x{m}"), t); } }
    if on("book") { for n in [200usize, 1000, 4000] { // n wedges (tets) all sharing one edge line: thin pages about the z axis
        let mut t = Vec::new(); for i in 0..n { let a0 = 2.0 * std::f64::consts::PI * i as f64 / n as f64; let a1 = a0 + std::f64::consts::PI / n as f64; t.extend(tet([[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [a0.cos(), a0.sin(), 0.5], [a1.cos(), a1.sin(), 0.5]]).unwrap()); } time(&format!("book of {n} wedges on one edge"), t); } }
}
