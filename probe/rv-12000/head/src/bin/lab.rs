use ringlab::*; use std::sync::atomic::*; use std::io::Write;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect(); let next = AtomicU64::new(a[0]); std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|sc| for _ in 0..a.get(2).copied().unwrap_or(4) { let next = &next; let end = a[1]; std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(sc, move || loop {
        let seed = next.fetch_add(1, Ordering::Relaxed); if seed >= end { break }
        let (s, lo, hi) = draw(seed); let t = std::time::Instant::now();
        let head = format!("{seed} {:?} {:?} h{:?} {:?}", s.wall, s.op, s.holes.iter().map(|h| h.n).collect::<Vec<_>>(), s.moves);
        let b = boxed(&s, lo, hi); let secs = t.elapsed().as_secs();
        let line = match b { Err(e) => format!("BOXPANIC {e}"), Ok(b) => {
            let open = b.log.escalations.len(); let bs = sides(&b.log);
            let mut r = R(seed ^ 77); let mut out = format!("st{} {} open{open} [{bs}] n{} ", b.stage, if b.what.is_ok() { "BUILT" } else { "REF" }, b.log.verdicts.len());
            let mut bad = vec![]; let ms = [lo, hi, 0.5 * (lo + hi), r.f(lo, hi), r.f(lo, hi)];
            for m in ms { match member(&s, m) { Err(e) => bad.push(e), Ok(g) => {
                let gs = sides(&g.log); let same = g.log.verdicts.len() == b.log.verdicts.len() && g.log.verdicts.iter().zip(&b.log.verdicts).all(|(a, b)| a == b);
                if b.stage != g.stage { bad.push(format!("stage{} {:?}", g.stage, g.what.as_ref().err())) } else if g.what.is_ok() && g.what != b.what && b.what.is_ok() { bad.push("CELLS".into()) } else if !same { let p = g.log.verdicts.iter().zip(&b.log.verdicts).position(|(a, b)| a != b); bad.push(format!("rec@{p:?} n{} ", g.log.verdicts.len())); if let Some(p) = p { bad.push(format!("{:?}|{:?}", g.log.verdicts[p].predicate.to_string(), b.log.verdicts[p].predicate.to_string())); } }
                if gs != bs { bad.push(format!("SIDES[{gs}]")) } } } }
            let certified = open == 0 && b.what.is_ok();
            if certified && !bad.is_empty() { out += "*** "; }
            if open == 0 && b.what.is_err() { out += "REFCLOSED "; }
            bad.dedup(); out += &format!("{bad:?} "); if let Err(e) = &b.what { out += &e[..e.len().min(170)]; } out } };
        writeln!(std::io::stdout().lock(), "{head} {:.1e}..{:.1e} off{:.4} {secs}s {line}", lo, hi, s.off).unwrap();
    }).unwrap(); });
}
