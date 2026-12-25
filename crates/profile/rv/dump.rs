#![allow(clippy::all)]
mod common; use common::*; use profile::{Step, Target};
use std::io::Write;
#[test] fn dump() {
    let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("DUMP").unwrap()).unwrap());
    let mut r = Rng::from_seed(0x51d3_77aa); let (mut n, mut ok) = ([0usize;3], [0usize;3]);
    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..60_000 {
        let (h, close) = head(&mut r); let Some(t) = aim(&mut r, &h, close) else { continue };
        let tl = tail(&mut r, close);
        let steps = [&h[..], &[Step::ContinueTo(t)], &tl].concat();
        for (lane, out) in [lowered(&steps), lowered(&boxed(&steps, 0.0)), lowered(&boxed(&steps, 1e-13))].into_iter().enumerate() {
            n[lane]+=1; if out.0.is_none() { ok[lane]+=1 }
            let near = out.0 == Some(h.len());
            if lane==0 && near { *kinds.entry(format!("{} {}", matches!(t, Target::Point(_)), out.1.split(' ').next().unwrap())).or_default() += 1; }
            writeln!(f, "{lane} {:?} {}", out.0, out.1).unwrap();
        }
    }
    eprintln!("n {n:?} built {ok:?} refusals at the leg {kinds:#?}");
}
