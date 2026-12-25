//! Faces whose whole boundary is blended, against the largest size each has room for.
use geom_core::{Point2, Point3, Tol, Vec3, test_support::RawEnds as _};
use profile::test_support::bulge_loop;
use sweep::blend::{chamfer_edges, fillet_edges};
use sweep::test_support::{at_rest, extruded, sketch_from_axes};
use topo::{AtRestBody, EdgeKey, validate_geometric};
type P = (f64, f64);
type B = AtRestBody<f64>;
fn tol() -> Tol { Tol::witness() }
fn vol(b: &B) -> f64 { let p = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure; 0.5 * (p.volume.lo() + p.volume.hi()) }
fn prism(loops: &[Vec<P>], z: f64, h: f64) -> B {
    let s = sketch_from_axes(Point3::new(0.0, 0.0, z), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), tol());
    at_rest(&extruded(s, loops.iter().map(|l| bulge_loop(l.iter().map(|p| (Point2::new(p.0, p.1), 0.0)).collect())).collect(), h, tol()), tol())
}
/// Edges at height `z` whose midpoint is that of side `i` of `l`, `i` not in `skip`.
fn rim(b: &B, l: &[P], z: f64, skip: &[usize]) -> Vec<EdgeKey> {
    let mut out = vec![];
    for i in 0..l.len() { if skip.contains(&i) { continue; }
        let (p, q) = (l[i], l[(i + 1) % l.len()]); let m = ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
        for (k, _) in b.edges() { let ed = b.edge(k).unwrap(); let Some(c) = ed.curve().certified() else { continue }; let (t0, t1) = c.params(); let x = c.carrier().mid_point(t0, t1);
            if (x.x - m.0).abs() + (x.y - m.1).abs() + (x.z - z).abs() < 1e-7 { out.push(k); } } }
    assert_eq!(out.len(), l.len() - skip.len(), "rim"); out
}
/// The least size at which a trimmed side has no length left, all sides setting back alike but `skip`.
fn flip(l: &[P], skip: &[usize]) -> f64 {
    let n = l.len(); let s = |i: usize| if skip.contains(&i) { 0.0 } else { 1.0 };
    let dir = |i: usize| { let (p, q) = (l[i], l[(i + 1) % n]); let d = (q.0 - p.0, q.1 - p.1); let k = d.0.hypot(d.1); ((d.0 / k, d.1 / k), k) };
    (0..n).filter_map(|i| { let (p, q) = ((i + n - 1) % n, (i + 1) % n); let ((a, _), (d, k), (b, _)) = (dir(p), dir(i), dir(q));
        // corner of the offsets of sides x then y, along y (at its start) and along x (at its end)
        let at_start = { let c = a.0 * d.1 - a.1 * d.0; let cos = a.0 * d.0 + a.1 * d.1; (s(p) - s(i) * cos) / c };
        let at_end = { let c = d.0 * b.1 - d.1 * b.0; let cos = b.0 * d.0 + b.1 * d.1; (s(q) - s(i) * cos) / c };
        let r = at_start + at_end; (r > 0.0).then(|| k / r) }).fold(f64::INFINITY, f64::min)
}
fn sound(b: &B) -> String { let v = validate_geometric(b, tol()).is_ok(); let m = mesh::tessellate(b, 1e-2, tol()); let w = m.as_ref().is_ok_and(|m| mesh::validate::check_mesh(m).is_ok());
    if v && w { format!("ok {:.9}", vol(b)) } else { format!("*** WRONG validate {v} mesh {}", if w { "ok".into() } else { m.map_or_else(|e| format!("{e:?}").chars().take(60).collect::<String>(), |_| "bad".into()) }) } }
fn go(name: &str, b: &B, e: &[EdgeKey], limit: f64, sizes: &[f64]) {
    println!("== {name}: {} edges, limit {limit:.6}", e.len());
    let long = std::env::var("LONG").is_ok(); 
    for verb in ["fillet", "chamfer"] { for &k in sizes { let r = k * limit;
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let x = if verb == "fillet" { fillet_edges(b, e, r, tol()) } else { chamfer_edges(b, e, r, tol()) };
            match x { Ok(x) => sound(&at_rest(&x.body, tol())), Err(x) => if long { format!("{x:?}") } else { format!("no: {x}").chars().take(330).collect() } } })).unwrap_or_else(|_| "PANIC".into());
        println!("  {verb} {k} ({r:.5}): {out}"); } }
}
fn turned(l: &[P], a: f64) -> Vec<P> { l.iter().map(|p| (p.0 * a.cos() - p.1 * a.sin(), p.0 * a.sin() + p.1 * a.cos())).collect() }
fn main() {
    if std::env::var("LOUD").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let only = std::env::args().nth(1).unwrap_or_default();
    println!("eps {}", tol().eps());
    let k = [0.5, 0.9, 0.99, 1.01, 1.2, 1.6];
    let polys: Vec<(&str, Vec<P>, Vec<usize>)> = vec![
        ("right triangle", vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)], vec![]),
        ("equilateral", vec![(0.0, 0.0), (1.0, 0.0), (0.5, 0.75f64.sqrt())], vec![]),
        ("needle triangle", vec![(0.0, 0.0), (4.0, 0.0), (0.0, 0.3)], vec![]),
        ("triangle less a leg", vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)], vec![0]),
        ("triangle less its hypotenuse", vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)], vec![1]),
        ("triangle one leg", vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)], vec![1, 2]),
        ("square", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], vec![]),
        ("trapezoid short top", vec![(0.0, 0.0), (3.0, 0.0), (1.7, 1.5), (1.3, 1.5)], vec![]),
        ("trapezoid steep short base", vec![(0.0, 0.0), (1.2, 0.0), (1.0, 1.4), (0.2, 1.4)], vec![]),
        ("parallelogram bar", vec![(0.0, 0.0), (8.0, 0.0), (8.5, 0.5), (0.5, 0.5)], vec![]),
        ("skew bar", vec![(0.0, 0.0), (16.0, 0.0), (15.0, 0.5), (1.0, 0.45)], vec![]),
        ("house bar", vec![(0.0, 0.0), (16.0, 0.0), (15.0, 0.5), (9.0, 0.6), (1.0, 0.5)], vec![]),
        ("hexagon", (0..6).map(|i| { let a = f64::from(i) * std::f64::consts::PI / 3.0; (a.cos(), a.sin()) }).collect(), vec![]),
        ("L", vec![(0.0, 0.0), (2.0, 0.0), (2.0, 0.6), (0.6, 0.6), (0.6, 2.0), (0.0, 2.0)], vec![]),
        ("skew L, thin arm", vec![(0.0, 0.0), (8.0, 0.0), (8.0, 0.5), (0.9, 0.5), (0.9, 3.0), (0.0, 3.0)], vec![]),
        ("arrow", vec![(0.0, 0.0), (2.0, -1.0), (1.2, 0.0), (2.0, 1.0)], vec![]),
        ("spike notch", vec![(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.1, 2.0), (2.0, 0.7), (1.9, 2.0), (0.0, 2.0)], vec![]),
        ("wide notch", vec![(0.0, 0.0), (8.0, 0.0), (8.0, 2.0), (4.4, 0.4), (0.0, 2.0)], vec![]),
        ("pentagon", (0..5).map(|i| { let a = f64::from(i) * std::f64::consts::TAU / 5.0; (a.cos(), a.sin()) }).collect(), vec![]),
        ("trapezoid less its long base", vec![(0.0, 0.0), (3.0, 0.0), (1.7, 1.5), (1.3, 1.5)], vec![0]),
        ("trapezoid less a side", vec![(0.0, 0.0), (3.0, 0.0), (1.7, 1.5), (1.3, 1.5)], vec![1]),
    ];
    for (n, l, skip) in &polys { if !only.is_empty() && !n.contains(&only) { continue; }
        for turn in [0.0, 0.7] { let l = turned(l, turn); let b = prism(&[l.clone()], 0.0, 6.0); let e = rim(&b, &l, 6.0, skip); go(&format!("{n} turned {turn}"), &b, &e, flip(&l, skip), &k); if turn == 0.0 && std::env::var("BOTH").is_err() { break; } }
        // the floor of a pocket of this plan
        if skip.is_empty() && std::env::var("POCKET").is_ok() { let big = prism(&[vec![(-20.0, -20.0), (20.0, -20.0), (20.0, 20.0), (-20.0, 20.0)]], 0.0, 8.0); let cut = prism(&[l.clone()], 2.0, 9.0);
            let p = at_rest(&topo::boolean::subtract(&big, &cut, tol()).unwrap().body().unwrap().body, tol()); let e = rim(&p, l, 2.0, &[]); go(&format!("{n} pocket floor"), &p, &e, flip(l, &[]), &k); }
    }
    if only.is_empty() || only == "hole" { let t = vec![(0.0, 0.0), (6.0, 0.0), (0.0, 6.0)];
        for (n, h) in [("in the middle", (1.7, 1.7)), ("near a side", (3.3, 0.5)), ("near a corner", (0.55, 0.6))] { let q = 0.1; let ring: Vec<P> = vec![(h.0 - q, h.1 - q), (h.0 + q, h.1 - q), (h.0 + q, h.1 + q), (h.0 - q, h.1 + q)];
            let b = prism(&[t.clone(), ring], 0.0, 6.0); let e = rim(&b, &t, 6.0, &[]); let lim = (h.1 - q).min(h.0 - q).min((6.0 - h.0 - h.1 - 2.0 * q) / 2f64.sqrt()); go(&format!("triangle, square hole {n}"), &b, &e, lim, &k); } }
}
