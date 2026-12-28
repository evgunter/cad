use hunt::*;
use std::sync::atomic::{AtomicU64, Ordering};
use hunt::cases::case;
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let v: Vec<String> = std::env::args().collect();
    let (fam, lo, hi) = (v[1].clone(), v[2].parse::<u64>().unwrap(), v[3].parse::<u64>().unwrap());
    let next = AtomicU64::new(lo);
    std::thread::scope(|s| for _ in 0..4 {
        std::thread::Builder::new().stack_size(64<<20).spawn_scoped(s, || loop {
            let seed = next.fetch_add(1, Ordering::Relaxed);
            if seed >= hi { break; }
            let Some((a, b)) = case(&fam, seed) else { continue };
            let build = |s: &Solid| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| s.body())).ok().flatten();
            let (Some(x), Some(y)) = (build(&a), build(&b)) else { println!("{fam} {seed} | unbuilt"); continue };
            if std::env::var_os("CLS").is_some() { for l in classes(&x, &y) { println!("{l} {fam} {seed}"); } continue; }
            let got = six(&x, &y, (a.vol(), b.vol(), a.meet(&b)));
            if let Some(n) = crossings_at_p(&a, &b) { println!("LINK {fam} {seed} {n}"); }
            println!("{fam} {seed} | {}{}", got.iter().zip(NAMES).map(|(g,n)| format!("{n}={g}")).collect::<Vec<_>>().join(" | "), logged(&format!("{fam} {seed}")));
        }).unwrap();
    });
}
