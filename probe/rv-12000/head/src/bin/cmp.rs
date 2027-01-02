// `cmp f|b lo hi threads`: one line a seed, the same from main's build and the head's where nothing moved.
use ringlab::*; use std::sync::atomic::*; use std::io::Write;
fn main() {
    let v: Vec<String> = std::env::args().collect(); let boxes = v[1] == "b"; let a: Vec<u64> = v[2..].iter().map(|s| s.parse().unwrap()).collect(); let next = AtomicU64::new(a[0]); std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|sc| for _ in 0..a[2] { let next = &next; let end = a[1]; std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(sc, move || loop {
        let seed = next.fetch_add(1, Ordering::Relaxed); if seed >= end { break } let (s, lo, hi) = draw(seed);
        let g = if boxes { boxed(&s, lo, hi) } else { member(&s, 0.5 * (lo + hi)) };
        let l = match g { Err(e) => e, Ok(g) => { let e = &g.log.escalations; format!("st{} v{:.12} {:?} | open{} fin{} {:?} | n{} [{}]", g.stage, g.vol, g.what, e.len(), e.iter().filter(|e| e.source.terminal_sliver).count(), e.first().map(|e| (e.source.predicate.to_string(), e.source.terminal_sliver)), g.log.verdicts.len(), sides(&g.log)) } };
        writeln!(std::io::stdout().lock(), "{seed} {:?} {:?} {:?} {l}", s.wall, s.op, s.holes.iter().map(|h| h.n).collect::<Vec<_>>()).unwrap();
    }).unwrap(); });
}
