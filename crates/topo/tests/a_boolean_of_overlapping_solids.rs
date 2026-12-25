//! probe
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::common;
use geom_core::Tol;
use std::collections::BTreeMap;
use topo::{AtRestBody, BooleanOp, BooleanResult, Built};

type Box3 = [(f64, f64); 3];
fn brick(b: Box3) -> AtRestBody<f64> {
    topo::finish(
        Built::of(common::brick::<f64>(b[0], b[1], b[2], Tol::witness())),
        Tol::witness(),
    )
    .expect("finishes")
}
fn gather(ps: &[Box3]) -> AtRestBody<f64> {
    let mut a = topo::Assembled::<f64>::new();
    for p in ps {
        a.graft_finished(&brick(*p), None, Tol::witness())
            .expect("grafts");
    }
    topo::finish_assembled(a, Tol::witness())
        .expect("finishes")
        .body
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn span(&mut self, min: f64) -> (f64, f64) {
        let (a, b) = (self.unit() * 4.0, self.unit() * 4.0);
        let (a, b) = (a.min(b), a.max(b));
        if b - a < min { (a, a + min) } else { (a, b) }
    }
    fn brick(&mut self) -> Box3 {
        [self.span(0.3), self.span(0.3), self.span(0.3)]
    }
}
/// volumes of the 6-connected components of the cells `keep` holds
fn comps(all: &[Box3], keep: &dyn Fn([f64; 3]) -> bool) -> Vec<f64> {
    let ax: Vec<Vec<f64>> = (0..3)
        .map(|k| {
            let mut v: Vec<f64> = all.iter().flat_map(|b| [b[k].0, b[k].1]).collect();
            v.sort_by(f64::total_cmp);
            v.dedup();
            v
        })
        .collect();
    let n: Vec<usize> = ax.iter().map(|v| v.len() - 1).collect();
    let mut left: BTreeMap<[usize; 3], f64> = BTreeMap::new();
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                let m = |a: usize, t: usize| (ax[a][t] + ax[a][t + 1]) / 2.0;
                let l = |a: usize, t: usize| ax[a][t + 1] - ax[a][t];
                if keep([m(0, i), m(1, j), m(2, k)]) {
                    left.insert([i, j, k], l(0, i) * l(1, j) * l(2, k));
                }
            }
        }
    }
    let mut out = Vec::new();
    while let Some((&s, _)) = left.iter().next() {
        let mut v = left.remove(&s).unwrap();
        let mut st = vec![s];
        while let Some(c) = st.pop() {
            for a in 0..3 {
                for d in [-1i64, 1] {
                    let mut e = c;
                    let t = e[a] as i64 + d;
                    if t < 0 {
                        continue;
                    }
                    e[a] = t as usize;
                    if let Some(w) = left.remove(&e) {
                        v += w;
                        st.push(e);
                    }
                }
            }
        }
        out.push(v);
    }
    out
}
fn inside(b: &Box3, p: [f64; 3]) -> bool {
    (0..3).all(|k| b[k].0 < p[k] && p[k] < b[k].1)
}

#[test]
fn probe() {
    let n: u64 = std::env::var("N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(150);
    let mut tally: BTreeMap<String, (usize, String)> = BTreeMap::new();
    std::thread::scope(|s| {
        let ts: Vec<_> = (0..4u64)
            .map(|t| s.spawn(move || run((0..n).filter(|k| k % 4 == t).collect())))
            .collect();
        for t in ts {
            for (k, (c, w)) in t.join().unwrap() {
                let e = tally.entry(k).or_insert((0, w));
                e.0 += c;
            }
        }
    });
    for (k, (c, s)) in tally {
        println!("TALLY {c:5} {k}  ({s})");
    }
}
fn run(seeds: Vec<u64>) -> BTreeMap<String, (usize, String)> {
    let mut tally: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for seed in seeds {
        for (na, nb) in [(1usize, 2usize), (2, 1), (2, 2), (1, 3)] {
            let mut r =
                Rng(0x9E37_79B9_7F4A_7C15 ^ ((seed + 1) * 0x1_0000_01B3 + (na * 10 + nb) as u64));
            for _ in 0..5 {
                r.next();
            }
            let a: Vec<Box3> = (0..na).map(|_| r.brick()).collect();
            let b: Vec<Box3> = (0..nb).map(|_| r.brick()).collect();
            let all: Vec<Box3> = a.iter().chain(&b).copied().collect();
            let (ba, bb) = (gather(&a), gather(&b));
            for op in [BooleanOp::Subtract, BooleanOp::Intersect] {
                let mut want: Vec<f64> = Vec::new();
                for p in &a {
                    match op {
                        BooleanOp::Subtract => want.extend(comps(&all, &|x| {
                            inside(p, x) && !b.iter().any(|q| inside(q, x))
                        })),
                        _ => {
                            for q in &b {
                                want.extend(comps(&all, &|x| inside(p, x) && inside(q, x)))
                            }
                        }
                    }
                }
                let got = topo::boolean_op_with(
                    op,
                    &ba,
                    &bb,
                    topo::SweepStrategy::Realized,
                    Tol::witness(),
                );
                let want_v: f64 = want.iter().sum();
                let verdict = match got {
                    Ok(BooleanResult::Empty) => {
                        if want.is_empty() {
                            "right".into()
                        } else {
                            "WRONG empty".to_string()
                        }
                    }
                    Ok(BooleanResult::Body(o)) => {
                        let v = common::pinned_volume("m", &o.body, Tol::witness()).volume;
                        let s = o.body.solids().count();
                        if (v - want_v).abs() < 1e-9 && s == want.len() {
                            "right".into()
                        } else if (v - want_v).abs() < 1e-9 {
                            format!("WRONG solids {:?}", o.kind)
                        } else {
                            format!("WRONG volume {:?}", o.kind)
                        }
                    }
                    Err(e) => format!(
                        "refused {}",
                        format!("{e:?}")
                            .chars()
                            .take_while(|c| c.is_alphanumeric())
                            .collect::<String>()
                    ),
                };
                let e = tally
                    .entry(format!("{na}x{nb} {op:?} {verdict}"))
                    .or_insert((0, format!("seed {seed}")));
                e.0 += 1;
            }
        }
    }
    tally
}
