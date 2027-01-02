//! Curved faces that touch themselves: `layer`, two sectors of arcs and
//! lines stacked along z, touching faces in z = 1; `wall`, a turned body less
//! a window and plus one, pinched on its round wall. Volumes held to the sum
//! over the parts, each of which touches itself nowhere.
use hunt::round::{bod, case, vol};
use hunt::{NAMES, logged, six, tol};
use std::sync::atomic::{AtomicU64, Ordering};
fn main() {
    if std::env::var("WHY").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    let v: Vec<String> = std::env::args().collect();
    let (fam, lo, hi) = (v[1].clone(), v[2].parse::<u64>().unwrap(), v[3].parse::<u64>().unwrap());
    let next = AtomicU64::new(lo);
    std::thread::scope(|s| for _ in 0..4 {
        std::thread::Builder::new().stack_size(64<<20).spawn_scoped(s, || loop {
            let seed = next.fetch_add(1, Ordering::Relaxed);
            if seed >= hi { break; }
            let got = std::panic::catch_unwind(|| {
                hunt::round::NEAR.with(|n| n.set(1e-7));
                let (a, b, parts, what) = case(&fam, seed)?;
                if parts.iter().map(vol).sum::<f64>() - vol(&a) > 1e-9 { return None; }
                let meet = parts.iter().map(|p| bod(topo::intersect(p, &b, tol())).or_else(|| bod(topo::intersect(&b, p, tol()))).map(|r| r.map_or(0., |r| vol(&r)))).sum::<Option<f64>>();
                if std::env::var_os("CLS").is_some() { return Some(hunt::classes(&a, &b).iter().map(|l| format!("\n{l} {fam} {seed}")).collect::<String>()); }
                let out = six(&a, &b, (vol(&a), vol(&b), meet.unwrap_or(f64::NAN)));
                Some(format!("{} | #{what} parts {meet:?}", out.iter().zip(NAMES).map(|(g,n)| format!("{n}={g}")).collect::<Vec<_>>().join(" | ")))
            });
            println!("{fam} {seed} | {}{}", match got { Err(_) => "unbuilt".into(), Ok(None) => "unbuilt".into(), Ok(Some(l)) => l }, logged(&format!("{fam} {seed}")));
        }).unwrap();
    });
}
