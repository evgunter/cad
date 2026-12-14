use probe::*;
use mesh::read_bounds;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn gp(r: &mut Rng, g: u64) -> P { [r.below(g + 1) as f64, r.below(g + 1) as f64, r.below(g + 1) as f64] }

/// Boundary of a random set of unit cells in an n^3 grid, outward, random diagonals.
fn polycube(r: &mut Rng, n: i64, fill: u64) -> Vec<T> {
    let idx = |x: i64, y: i64, z: i64| -> Option<usize> { if x < 0 || y < 0 || z < 0 || x >= n || y >= n || z >= n { None } else { Some((x + n * (y + n * z)) as usize) } };
    let cells: Vec<bool> = (0..n * n * n).map(|_| r.below(100) < fill).collect();
    let full = |x, y, z| idx(x, y, z).map_or(false, |i| cells[i]);
    let mut out = Vec::new();
    for z in 0..n { for y in 0..n { for x in 0..n {
        if !full(x, y, z) { continue; }
        for (axis, sgn) in [(0, 1i64), (0, -1), (1, 1), (1, -1), (2, 1), (2, -1)] {
            let mut d = [0i64; 3]; d[axis] = sgn;
            if full(x + d[0], y + d[1], z + d[2]) { continue; }
            // face quad: at coordinate c along axis
            let c = [x, y, z][axis] + if sgn > 0 { 1 } else { 0 };
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let base = [x, y, z];
            let q = |du: i64, dv: i64| -> P { let mut p = [0.0; 3]; p[axis] = c as f64; p[u] = (base[u] + du) as f64; p[v] = (base[v] + dv) as f64; p };
            let mut quad = [q(0, 0), q(1, 0), q(1, 1), q(0, 1)]; // CCW about +axis
            if sgn < 0 { quad.reverse(); }
            if r.below(2) == 0 { out.push([quad[0], quad[1], quad[2]]); out.push([quad[0], quad[2], quad[3]]); }
            else { out.push([quad[1], quad[2], quad[3]]); out.push([quad[1], quad[3], quad[0]]); }
        }
    }}}
    out
}

fn tetc(r: &mut Rng, g: u64) -> Vec<T> { loop { if let Some(t) = tet([gp(r, g), gp(r, g), gp(r, g), gp(r, g)]) { return t; } } }

/// balanced refinements that keep the surface: split a triangle at an interior point (1->3),
/// or split at an edge midpoint and close the neighbour's side with a no-area sliver.
fn refine(r: &mut Rng, tris: &mut Vec<T>) {
    if tris.is_empty() { return; }
    let i = r.below(tris.len() as u64) as usize;
    let t = tris[i];
    if r.below(2) == 0 {
        let c: P = core::array::from_fn(|k| (t[0][k] + t[1][k] + 2.0 * t[2][k]) / 4.0);
        tris[i] = [t[0], t[1], c]; tris.push([t[1], t[2], c]); tris.push([t[2], t[0], c]);
    } else {
        let m: P = core::array::from_fn(|k| (t[0][k] + t[1][k]) / 2.0);
        tris[i] = [t[0], m, t[2]]; tris.push([m, t[1], t[2]]);
        tris.push([t[0], t[1], m]); // the sliver: a->b, b->m, m->a
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n: u64 = args[1].parse().unwrap();
    let seed: u64 = args[2].parse().unwrap();
    let mut r = Rng(seed | 1);
    let p2 = |k: i32| 2f64.powi(k);
    let scales = [1.0, 1.0 / 3.0, 0.1, p2(100), p2(125), p2(-100), p2(-126), p2(-145), 7.0, 3.3e37, 1e-30];
    let (mut pass, mut fail, mut false_pass, mut false_refuse, mut panics, mut nondet, mut order) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut by = std::collections::BTreeMap::<String, [u64; 2]>::new();
    for it in 0..n {
        let mode = r.below(6);
        let mut tris: Vec<T> = match mode {
            0 => polycube(&mut r, 2, 50),
            1 => polycube(&mut r, 3, 35),
            2 => polycube(&mut r, 3, 80),
            3 => { let mut t = polycube(&mut r, 3, 40); let mut c = tetc(&mut r, 3); if r.below(3) == 0 { flip(&mut c); } t.extend(c); t }
            4 => { let mut t = polycube(&mut r, 3, 60); let mut c = polycube(&mut r, 2, 40); for x in &mut c { for p in x.iter_mut() { for k in 0..3 { p[k] = p[k] * 0.5 + 0.75; } } } if r.below(2) == 0 { flip(&mut c); } t.extend(c); t }
            _ => { let mut t = tetc(&mut r, 4); t.extend(tetc(&mut r, 4)); t }
        };
        let sc = scales[r.below(scales.len() as u64) as usize];
        let dyadic = sc.to_bits() & ((1u64 << 52) - 1) == 0;
        if dyadic { for _ in 0..r.below(4) { refine(&mut r, &mut tris); } }
        let off = if sc == 7.0 { [r.below(3) as f64 * 1000.5, 0.0, -(r.below(2) as f64) * 123456.7] } else { [0.0; 3] };
        for t in &mut tris { for p in t.iter_mut() { for k in 0..3 { p[k] = ((p[k] * sc + off[k]) as f32) as f64; } } }
        if tris.iter().flatten().flatten().any(|c| !c.is_finite()) { continue; }
        let m = mesh_of(&[(1, tris.clone())]);
        let got = catch_unwind(AssertUnwindSafe(|| read_bounds(&m).map(|_| ())));
        let Ok(got) = got else { panics += 1; println!("PANIC it={it} mode={mode} sc={sc} tris={tris:?}"); continue; };
        let again = read_bounds(&m).map(|_| ());
        if again != got { nondet += 1; println!("NONDET it={it}"); }
        let mut perm = tris.clone();
        for i in (1..perm.len()).rev() { let j = r.below(i as u64 + 1) as usize; perm.swap(i, j); }
        let pm = mesh_of(&[(1, perm)]);
        match catch_unwind(AssertUnwindSafe(|| read_bounds(&pm).map(|_| ()))) {
            Ok(p) => if p.is_ok() != got.is_ok() { order += 1; println!("ORDER-VERDICT it={it} tris={tris:?}"); },
            Err(_) => { panics += 1; println!("PANIC(perm) it={it} tris={tris:?}"); }
        }
        let mut want = oracle(&tris, 40, &mut r);
        if want.is_none() != got.is_ok() { want = oracle(&tris, 5000, &mut r); }
        let e = by.entry(format!("mode{mode}")).or_default();
        match (&got, &want) {
            (Ok(()), None) => { pass += 1; e[0] += 1 }
            (Err(_), Some(_)) => { fail += 1; e[1] += 1 }
            (Ok(()), Some(w)) => { false_pass += 1; println!("FALSE-PASS it={it} mode={mode} sc={sc} oracle={w} tris={tris:?}"); }
            (Err(x), None) => { false_refuse += 1; println!("FALSE-REFUSE? it={it} mode={mode} sc={sc} read={x} tris={tris:?}"); }
        }
    }
    println!("n={n} pass={pass} fail={fail} false_pass={false_pass} false_refuse={false_refuse} panics={panics} nondet={nondet} order_verdict={order} by(pass,fail)={by:?}");
}
