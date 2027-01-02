//! Reviewer's harness for PR 11961: a wall under one curved cut, on the public
//! trimmed lane. `review_arc seed n [kind]` prints each case for
//! `arc_oracle.py`, and what every round reads. `RV_LAST` is the last round (6),
//! `RV_BUDGET` the budget, `RV_NET=0` leaves the cases out, `RV_LEN` stops at
//! a width.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::print_stdout, clippy::disallowed_methods)]
use geom_brep::props::quad::{PatchNet, RoundWindow, TrimChord, TrimPiece, trimmed_patch_face_rounds};
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds, Interval, Real, Tol};

struct Draw(u64);
impl Draw {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * self.unit() }
    fn pick(&mut self, n: usize) -> usize { ((self.unit() * n as f64) as usize).min(n - 1) }
}
fn clamped(p: usize, mut inner: Vec<f64>) -> Vec<f64> {
    inner.sort_by(f64::total_cmp);
    let mut k = vec![0.0; p + 1];
    k.extend(inner);
    k.extend(vec![1.0; p + 1]);
    k
}
fn insert(p: usize, k: &mut Vec<f64>, c: &mut Vec<(f64, f64)>, t: f64) {
    let s = k.partition_point(|x| *x <= t) - 1;
    let new = (0..=c.len()).map(|i| if i + p <= s { c[i] } else if i > s { c[i - 1] } else { let a = (t - k[i]) / (k[i + p] - k[i]); (c[i - 1].0 + (c[i].0 - c[i - 1].0) * a, c[i - 1].1 + (c[i].1 - c[i - 1].1) * a) }).collect();
    *c = new;
    k.insert(s + 1, t);
}
const KINDS: [&str; 17] = ["one-span", "many-spans", "far-weights", "near-side", "back", "cusp", "multiple-knots", "wall-knots", "along-knot", "high-degree", "dense", "one-weight", "both-ways", "loop", "crease-line", "twin-knots", "edge-out"];
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (from, n): (u64, u64) = (a[0].parse().unwrap(), a[1].parse().unwrap());
    let only: Option<usize> = a.get(2).map(|x| x.parse().unwrap());
    let env = |k: &str| std::env::var(k).ok();
    let last: usize = env("RV_LAST").map_or(6, |x| x.parse().unwrap());
    let budget: usize = env("RV_BUDGET").map_or(64_000_000, |x| x.parse().unwrap());
    let len: Option<f64> = env("RV_LEN").map(|x| x.parse().unwrap());
    let wall_knots: Option<usize> = env("RV_WALL").map(|x| x.parse().unwrap());
    let dense: usize = env("RV_DENSE").map_or(300, |x| x.parse().unwrap());
    let (dp, dq) = (env("RV_P").map(|x| x.parse::<usize>().unwrap()), env("RV_Q").map(|x| x.parse::<usize>().unwrap()));
    let band = Band::linear(Tol::witness()).unwrap();
    for seed in from..from + n {
        let mut d = Draw(seed.wrapping_mul(0x5851_f42d_4c95_7f2d));
        let kind = only.unwrap_or((seed % 17) as usize);
        let what = KINDS[kind];
        let (p, q) = (dp.unwrap_or(1 + d.pick(4)), dq.unwrap_or(1 + d.pick(3)));
        let mut inner = |d: &mut Draw, p: usize| -> Vec<f64> {
            let n = d.pick(3);
            let mut k: Vec<f64> = (0..n).map(|_| d.of(0.1, 0.9)).collect();
            if what == "multiple-knots" { k = vec![]; let t = d.of(0.2, 0.8); for _ in 0..(1 + d.pick(p)) { k.push(t) } if d.pick(2) == 0 { k.push(d.of(0.2, 0.8)) } }
            k
        };
        let (mut iu, mut iv) = (inner(&mut d, p), inner(&mut d, q));
        if what == "wall-knots" || wall_knots.is_some() { let n = wall_knots.unwrap_or(10 + d.pick(60)); iu = (1..=n).map(|i| i as f64 / (n + 1) as f64).collect(); }
        let level = 0.3 + 0.4 * d.unit();
        if what == "along-knot" { iv = vec![level] }
        // Along or across a line of the wall by a hair: a crease of full
        // multiplicity, or two knots a hair apart.
        let hairy = what == "crease-line" || what == "twin-knots";
        if what == "crease-line" { iv = vec![level; q] }
        if what == "twin-knots" { iv = vec![level, level + 10f64.powf(-d.of(3.0, 15.5))] }
        let (ku, kv) = (clamped(p, iu), clamped(q, iv));
        let (nu, nv) = (ku.len() - p - 1, kv.len() - q - 1);
        let spread = match what { "far-weights" => d.of(1.0, 5.0) * env("RV_SPREAD").map_or(1.0, |x| x.parse::<f64>().unwrap()), "crease-line" | "twin-knots" => d.of(0.0, 5.0) * env("RV_SPREAD").map_or(1.0, |x| x.parse::<f64>().unwrap()), "one-weight" => 0.0, _ => d.of(0.0, 0.7) };
        let w: Vec<f64> = (0..nu).map(|_| 10f64.powf(-spread * d.unit())).collect();
        let (turn, wig) = (d.of(-3.0, 3.0), if env("RV_SMOOTH").is_some() { 0.0 } else if hairy { d.of(0.3, 3.0) } else { d.of(0.0, 0.3) });
        let far = [d.of(-2.0, 2.0), d.of(-2.0, 2.0), d.of(-2.0, 2.0)];
        let (mut pts, mut ws) = (vec![], vec![]);
        for i in 0..nu { for j in 0..nv {
            let (x, y) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
            // `RV_SMOOTH`: at the knots' means, as an inserted knot leaves them.
            let mean = |k: &[f64], p: usize, i: usize| k[i + 1..=i + p].iter().sum::<f64>() / p as f64;
            let (x, y) = if env("RV_SMOOTH").is_some() { (mean(&ku, p, i), mean(&kv, q, j)) } else { (x, y) };
            let t = turn * x;
            pts.push([t.cos() * (1.0 - 0.3 * y) + wig * d.of(-0.3, 0.3) + far[0], t.sin() + wig * d.of(-0.3, 0.3) + far[1], y + wig * d.of(-0.3, 0.3) + far[2]]);
            ws.push(if what == "both-ways" { w[i] * (1.0 + 0.2 * y) } else { w[i] });
        } }
        // The cut, from (1, .) back to (0, .).
        let deg = match what { "high-degree" => 9 + d.pick(3), _ => env("RV_DEG").map_or(1 + d.pick(5), |x| x.parse().unwrap()) };
        let spans = match what { "one-span" | "high-degree" => 1, "many-spans" => 2 + d.pick(60), "dense" => 1 + d.pick(6), _ => 1 + d.pick(8) };
        let nc = deg + spans;
        let mut k = clamped(deg, (1..spans).map(|i| (i as f64 + d.of(-0.3, 0.3)) / spans as f64).collect());
        let (a1, a2, f1) = (d.of(0.0, 0.35), d.of(0.0, 0.1), d.of(1.0, 9.0));
        let mut c: Vec<(f64, f64)> = (0..nc).map(|i| {
            let s = i as f64 / (nc - 1) as f64;
            let v = match what { "along-knot" => level + if d.pick(2) == 0 { 0.0 } else { 1e-3 * (f1 * s).sin() }, _ => 0.5 + a1 * (f1 * s + 1.0).sin() + a2 * d.of(-1.0, 1.0) };
            let u = match what {
                "back" => 1.0 - s + 0.4 * (7.0 * s).sin() * s * (1.0 - s),
                "loop" => 0.5 + 0.5 * (1.0 - 2.0 * s) + 0.9 * (6.283 * 1.5 * s).sin() * s * (1.0 - s),
                _ => 1.0 - s,
            };
            (u.clamp(0.0, 1.0), v.clamp(0.0, 1.0))
        }).collect();
        if what == "along-knot" && d.pick(2) == 0 { for x in &mut c { x.1 = level } }
        if hairy {
            let e = 10f64.powf(-d.of(0.7, 16.0));
            let way = d.pick(4);
            for (i, x) in c.iter_mut().enumerate() {
                let s = i as f64 / (nc - 1) as f64;
                x.1 = match way { 0 => level, 1 => level + e * d.of(-1.0, 1.0), 2 => level + e * (s - 0.37), _ => level + if s < 0.4 { 0.0 } else { e * (s - 0.4) } }.clamp(0.0, 1.0);
            }
        }
        // Its polynomial leaves the chart where the spline does not.
        if what == "edge-out" { let e = 10f64.powf(-d.of(0.5, 6.0)); for (i, x) in c.iter_mut().enumerate() { let far = (i as f64 / (nc - 1) as f64 - 0.5).abs(); x.1 = if far < 0.2 { 1.0 } else { 1.0 - e * far } } }
        if what == "near-side" { let e = 10f64.powf(-d.of(1.0, 14.0)); for x in &mut c { x.1 = if d.pick(3) == 0 { 1.0 } else { 1.0 - e * d.unit() } } }
        if what == "cusp" { let at = d.pick(nc.saturating_sub(deg).max(1)); let x = c[at]; for i in 0..=(d.pick(deg + 1)) { let m = (at + i).min(nc - 1); c[m] = x } }
        if what == "dense" { for i in 0..dense { let t = (i as f64 + 0.37) / dense as f64; insert(deg, &mut k, &mut c, t) } }
        let end = |x: (f64, f64)| (Interval::from_f64(x.0), Interval::from_f64(x.1));
        let (s, e) = (c[0], c[c.len() - 1]);
        let iso = |a: (f64, f64), b: (f64, f64)| TrimChord { a: end(a), b: end(b), piece: None, forward: true, env: Interval::from_f64(0.0) };
        let forward = d.pick(2) == 0;
        let (mut ik, mut ic) = (k.clone(), c.clone());
        if !forward { ic.reverse(); ik = k.iter().rev().map(|x| 1.0 - x).collect(); }
        let piece = TrimPiece::new(KnotVector::clamped(ik.clone(), deg).unwrap(), ic.iter().map(|&x| end(x)).collect(), vec![1.0; ic.len()]).unwrap();
        let mut chords = vec![iso((e.0, 0.0), (s.0, 0.0)), iso((s.0, 0.0), s)];
        chords.push(TrimChord { a: end(s), b: end(e), piece: Some(piece), forward, env: Interval::from_f64(0.0) });
        chords.push(iso(e, (e.0, 0.0)));
        chords.retain(|c| c.piece.is_some() || !(c.a.0.ends() == c.b.0.ends() && c.a.1.ends() == c.b.1.ends()));
        // The member that the oracle reads: `RV_MEMBER` 0 low, 1 high, 2 in turn, 3 drawn.
        let ws0 = ws.clone();
        if let Some(half) = env("RV_BOXW").map(|x| x.parse::<f64>().unwrap() * (1.0 - 1e-12)) {
            let which: usize = env("RV_MEMBER").map_or(3, |x| x.parse().unwrap());
            for i in 0..nu {
                let k = match which { 0 => -1.0, 1 => 1.0, 2 => if i % 2 == 0 { -1.0 } else { 1.0 }, _ => d.of(-1.0, 1.0) };
                for j in 0..nv { ws[i * nv + j] = ws0[i * nv + j] * (1.0 + k * half) }
            }
        }
        let f = |v: &[f64]| v.iter().map(|x| format!("{:x}", x.to_bits())).collect::<Vec<_>>().join(",");
        let flat = |v: &[(f64, f64)]| f(&v.iter().flat_map(|x| [x.0, x.1]).collect::<Vec<_>>());
        if env("RV_NET").map_or(true, |x| x != "0") {
            println!("CASE {seed} {what} {p} {q} {} {} {} {} {deg} {} {} {forward}", f(&ku), f(&kv), f(&pts.concat()), f(&ws), f(&ik), flat(&ic));
        }
        let (ku, kv) = (KnotVector::clamped(ku, p).unwrap(), KnotVector::clamped(kv, q).unwrap());
        let held: Vec<[Interval; 3]> = pts.iter().map(|x| x.map(Interval::from_f64)).collect();
        // `RV_BOXW`: weights this wide, which the carrier says stand still along `v`.
        let half: f64 = env("RV_BOXW").map_or(0.0, |x| x.parse().unwrap());
        let weights: Vec<Interval> = ws0.iter().map(|&x| if half > 0.0 { Interval::from_bounds(x * (1.0 - half), x * (1.0 + half)) } else { Interval::from_f64(x) }).collect();
        let net = PatchNet::enclosed(&ku, &kv, &held, &weights).unwrap();
        let net = if half > 0.0 { net.with_constant_weights(geom::ConstantAlong { u: false, v: true }) } else { net };
        let t = std::time::Instant::now();
        let mut rounds = vec![];
        let run = trimmed_patch_face_rounds::<f64>(&net, &[&chords], band, RoundWindow { first: 0, last, budget }, None, &mut |b, _| {
            let (l, h) = b.flux.ends().map_or((f64::NAN, f64::NAN), |x| x.pair());
            rounds.push(format!("{l:e}:{h:e}:{:.2}", t.elapsed().as_secs_f64() * 1e3));
            Ok(len.is_some_and(|w| h - l <= w))
        });
        let ms = t.elapsed().as_secs_f64() * 1e3;
        match run {
            Ok(r) => println!("RUN {seed} {what} {p} {q} d{deg} s{spans} {:?} rounds {} spent {} ms {ms:.2} | {}", r.end, r.rounds, r.spent, rounds.join(" ")),
            Err(e) => println!("RUN {seed} {what} {p} {q} d{deg} s{spans} ERR rounds {} spent 0 ms {ms:.2} | {} | {:.140}", rounds.len(), rounds.join(" "), format!("{e:?}")),
        }
    }
}
