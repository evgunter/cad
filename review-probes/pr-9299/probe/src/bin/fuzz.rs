use probe::*;
use mesh::read_bounds;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn gp(r: &mut Rng, g: u64) -> P { [r.below(g + 1) as f64, r.below(g + 1) as f64, r.below(g + 1) as f64] }

fn component(r: &mut Rng, g: u64) -> Vec<T> {
    loop {
        let mut c = match r.below(4) {
            0 => {
                let (a, b) = (gp(r, g), gp(r, g));
                let lo: P = core::array::from_fn(|i| a[i].min(b[i]));
                let hi: P = core::array::from_fn(|i| a[i].max(b[i]));
                if (0..3).any(|i| lo[i] == hi[i]) { continue; }
                cube(lo, hi)
            }
            _ => match tet([gp(r, g), gp(r, g), gp(r, g), gp(r, g)]) { Some(t) => t, None => continue },
        };
        if r.below(5) == 0 { flip(&mut c); }
        // sometimes subdivide one triangle at an edge midpoint-ish grid point is not attempted; add degenerate triangles
        if r.below(6) == 0 { let t = c[r.below(c.len() as u64) as usize]; c.push([t[0], t[0], t[1]]); }
        if r.below(6) == 0 {
            let t = c[r.below(c.len() as u64) as usize];
            let m: P = core::array::from_fn(|i| (t[0][i] + t[1][i]) / 2.0);
            c.push([t[0], m, t[1]]); c.push([t[0], t[1], m]);
        }
        return c;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n: u64 = args[1].parse().unwrap();
    let g: u64 = args[2].parse().unwrap();
    let seed: u64 = args.get(3).map_or(0x9E3779B97F4A7C15, |s| s.parse().unwrap());
    let mut r = Rng(seed);
    let (mut pass, mut fail, mut false_pass, mut false_refuse, mut panics, mut nondet, mut order) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut kinds = std::collections::BTreeMap::<String, u64>::new();
    for it in 0..n {
        let ncomp = 1 + r.below(3);
        let mut tris: Vec<T> = Vec::new();
        for _ in 0..ncomp {
            let c = component(&mut r, g);
            if r.below(8) == 0 { let mut d = c.clone(); if r.below(2) == 0 { flip(&mut d); } tris.extend(d); }
            tris.extend(c);
        }
        let m = mesh_of(&[(1, tris.clone())]);
        let got = catch_unwind(AssertUnwindSafe(|| read_bounds(&m).map(|_| ())));
        let Ok(got) = got else { panics += 1; println!("PANIC it={it} tris={tris:?}"); continue; };
        let again = read_bounds(&m).map(|_| ());
        if again != got { nondet += 1; println!("NONDET it={it} tris={tris:?}\n a={got:?}\n b={again:?}"); }
        // permuted order
        let mut perm = tris.clone();
        for i in (1..perm.len()).rev() { let j = r.below(i as u64 + 1) as usize; perm.swap(i, j); }
        for t in &mut perm { let k = r.below(3) as usize; t.rotate_left(k); }
        let pm = mesh_of(&[(1, perm)]);
        if let Ok(p) = catch_unwind(AssertUnwindSafe(|| read_bounds(&pm).map(|_| ()))) {
            if p.is_ok() != got.is_ok() { order += 1; println!("ORDER-VERDICT it={it} tris={tris:?}"); }
        } else { panics += 1; println!("PANIC(perm) it={it} tris={tris:?}"); }
        let mut want = oracle(&tris, 60, &mut r);
        if want.is_none() != got.is_ok() {
            want = oracle(&tris, 20000, &mut r);
        }
        match (&got, &want) {
            (Ok(()), None) => pass += 1,
            (Err(e), Some(_)) => { fail += 1; let k = format!("{:?}", e.failure); *kinds.entry(k.split([' ', '{']).next().unwrap().to_string()).or_default() += 1; }
            (Ok(()), Some(w)) => { false_pass += 1; println!("FALSE-PASS it={it} oracle={w} tris={tris:?}"); }
            (Err(e), None) => { false_refuse += 1; println!("FALSE-REFUSE? it={it} read={e} tris={tris:?}"); }
        }
    }
    println!("n={n} g={g} pass={pass} fail={fail} false_pass={false_pass} false_refuse={false_refuse} panics={panics} nondet={nondet} order_verdict={order} kinds={kinds:?}");
}
