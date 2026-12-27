use hunt::*;
// link <family> <seed>: each ray that the two boundaries cross along at P, by the pieces and sides, with a finer count.
fn main() {
    let v: Vec<String> = std::env::args().collect();
    let (a, b) = hunt::cases::case(&v[1], v[2].parse().unwrap()).unwrap();
    let cone = |s: &Solid| -> Vec<Vec<V>> { s.0.iter().map(|p| p.planes().iter().filter(|&&(m, d)| (dot(m, P) - d).abs() < 1e-9).map(|c| c.0).collect()).collect() };
    let (ca, cb) = (cone(&a), cone(&b));
    let inside = |c: &Vec<Vec<V>>, d: V| c.iter().any(|k| k.iter().all(|&m| dot(m, d) < 0.));
    println!("a {ca:.3?}\nb {cb:.3?}\ngrid count {:?}", crossings_at_p(&a, &b));
    let all: Vec<V> = ca.iter().flatten().copied().collect(); let allb: Vec<V> = cb.iter().flatten().copied().collect();
    let mut seen: Vec<V> = Vec::new();
    for &m in &all { for &n in &allb { let c = cross(m, n); if norm(c) < 1e-9 { continue; } for s in [1., -1.] {
        let d = mul(c, s / norm(c)); if seen.iter().any(|&x| norm(sub(x, d)) < 1e-9) { continue; } seen.push(d);
        // The four quadrants about the ray, by the two planes.
        let e = 1e-6; let g = 1. - dot(m, n) * dot(m, n);
        let (p, q) = (mul(sub(m, mul(n, dot(m, n))), 1. / g), mul(sub(n, mul(m, dot(m, n))), 1. / g));
        let quad: Vec<(bool, bool)> = [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)].iter().map(|&(x, y)| { let t = add(d, add(mul(p, x * e), mul(q, y * e))); (inside(&ca, t), inside(&cb, t)) }).collect();
        let fa = quad[0].0 != quad[2].0 && quad[1].0 != quad[3].0; let fb = quad[0].1 != quad[1].1 && quad[2].1 != quad[3].1;
        if fa && fb { println!("crossing {d:.4?}  a's plane {m:.3?}  b's plane {n:.3?}"); }
    } } }
}
