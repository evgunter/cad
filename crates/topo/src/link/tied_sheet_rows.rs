#![allow(clippy::all, clippy::expect_used, clippy::panic)]
use super::{Cone, Dir, Fan, Material};
use geom_core::{Band, Point3, Tol};
type P = [f64; 3];
fn band() -> Band { Band::linear(Tol::witness()).expect("band") }
fn pt([x, y, z]: P) -> Point3<f64> { Point3::new(x, y, z) }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P, b: P) -> P { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: P) -> P { let l = dot(a, a).sqrt(); a.map(|x| x / l) }
fn cone(cs: &[[P; 3]], turn: usize) -> Cone<f64, Dir<f64>> {
    let o = Point3::origin();
    let mut fans = vec![];
    for r in cs { for j in 0..3 {
        let (a, b) = (pt(r[j]), pt(r[(j + 1) % 3]));
        fans.push(Fan { outward: (b - o).cross(a - o).normalize(), apex: o, rays: vec![super::point_ray(o, b), super::point_ray(o, a)] });
    } }
    let n = fans.len(); fans.rotate_left(turn % n);
    Cone::gathered(o, fans, Vec::new()).expect("cone")
}
fn tri(rays: &[P; 3], q: P) -> (bool, f64) {
    let q = unit(q); let turn = dot(rays[0], cross(rays[1], rays[2])).signum();
    let mut m = f64::MAX; let mut inside = true;
    for j in 0..3 { let s = turn * dot(q, unit(cross(rays[j], rays[(j + 1) % 3]))); inside &= s > 0.0; m = m.min(s.abs()); }
    (inside, m)
}
#[test]
fn zz_reach() {
    let e = band().zero();
    let mut seed = 0x1234_5678_9abcu64;
    let mut s = move || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed >> 20) as f64 / (1u64 << 43) as f64 - 1.0 };
    for size in [1.0, 0.1, 30.0] { for depth in [-0.95, 0.0, 0.1, 0.3, 0.95, 3.0] { for reach in [0.1, 1.0, 10.0, 30.0, 100.0, 1000.0] {
        // The overlap is `depth` at the reach the corners share, 1.
        let past = depth * e;
        let cs = [
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [[past, 1.0, 0.25], [-1.0, 0.0, 0.0], [past, 0.25, 1.0]].map(|r: P| r.map(|x| x * size)),
        ];
        let (mut n, mut wrong, mut unread) = (0, 0, 0);
        while n < 600 {
            let q = [s(), s(), s()];
            let reads = cs.map(|k| tri(&k, q));
            if reads.iter().any(|x| x.1 < 0.03) { continue; }
            n += 1;
            let truth = if reads.iter().any(|x| x.0) { Material::In } else { Material::Out };
            let at = super::point_ray(Point3::origin(), pt(unit(q).map(|x| x * reach)));
            match cone(&cs, n).reads_tied(at, &[], band()) { Ok(g) if g == truth => {} Ok(_) => wrong += 1, Err(_) => unread += 1 }
        }
        println!("second x{size} depth {depth} probe {reach}: of {n} wrong {wrong} unread {unread}");
    } } }
}
