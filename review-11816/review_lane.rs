//! Reviewer's harness for PR 11816: the rectangle lane on random nets whose
//! weights stand still along `v`, printed with the net, for `lane_oracle.py`.
//! `review_lane seed n [kind]`; `RV_NET=0` leaves the nets out;
//! `RV_ROUNDS=budget` drives the rounds to a budget too.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::print_stdout, clippy::disallowed_methods)]
use geom_brep::props::quad::{CellRounds, PatchNet, RoundWindow, nurbs_patch_face_cells, nurbs_patch_face_rounds};
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Real, Tol};
use geom_core::Bounds;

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
fn knots(d: &mut Draw, p: usize, spans: usize, odd: usize) -> KnotVector {
    let mut inner: Vec<f64> = (1..spans).map(|_| d.of(0.02, 0.98)).collect();
    inner.sort_by(f64::total_cmp);
    if odd == 1 && !inner.is_empty() { let x = inner[0]; inner.push(x + [1e-12, 1e-9, 1e-15, 1e-6][d.pick(4)]); }
    if odd == 2 && !inner.is_empty() { let x = inner[0]; for _ in 1..p { inner.push(x) } }
    inner.sort_by(f64::total_cmp);
    let mut k = vec![0.0; p + 1];
    k.extend(inner);
    k.extend(vec![1.0; p + 1]);
    KnotVector::clamped(k, p).unwrap()
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (from, n): (u64, u64) = (a[0].parse().unwrap(), a[1].parse().unwrap());
    let kind0: Option<usize> = a.get(2).map(|x| x.parse().unwrap());
    let print = std::env::var("RV_NET").map_or(true, |x| x != "0");
    let budget: Option<usize> = std::env::var("RV_ROUNDS").ok().map(|x| x.parse().unwrap());
    let band = Band::linear(Tol::witness()).unwrap();
    for seed in from..from + n {
        let mut d = Draw(seed.wrapping_mul(0x5851_f42d_4c95_7f2d));
        // 0 plain, 1 high degree, 2 many knots, 3 weights far apart, 4 far and
        // sized, 5 thin, 6 boxed points, 7 weights an ulp off along v,
        // 8 odd knots, 9 weights along v alone, 10 boxed weights
        let kind = kind0.unwrap_or((seed % 11) as usize);
        let (mut p, mut q) = (1 + d.pick(5), 1 + d.pick(3));
        let (mut su, mut sv) = (1 + d.pick(4), 1 + d.pick(3));
        if kind == 1 { p = 6 + d.pick(30); q = 1 + d.pick(9); su = 1 + d.pick(2); sv = 1 }
        if kind == 2 { su = 20 + d.pick(60); sv = 1 + d.pick(8) }
        let odd = if kind == 8 { 1 + d.pick(2) } else { 0 };
        if odd > 0 { su = su.max(2) }
        let odd_v = if kind == 8 { d.pick(3) } else { 0 };
        let ku = knots(&mut d, p, su, odd);
        let kv = knots(&mut d, q, sv, odd_v);
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let size = if kind == 4 { 10f64.powf(d.of(-6.0, 6.0)) } else { 1.0 };
        let far = if kind == 4 { [d.of(-1.0, 1.0), d.of(-1.0, 1.0), d.of(-1.0, 1.0)].map(|x| x * size * 10f64.powf(d.of(0.0, 6.0))) } else { [d.of(-2.0, 2.0), d.of(-2.0, 2.0), d.of(-2.0, 2.0)] };
        let flat = if kind == 5 { 10f64.powf(d.of(-9.0, -2.0)) } else { 1.0 };
        let spread = match kind { 3 => d.of(1.0, 8.0), 1 => 0.3, _ => d.of(0.0, 1.5) };
        let base = d.of(0.3, 3.0);
        let mut w: Vec<f64> = (0..nu).map(|_| base * 10f64.powf(-spread * d.unit())).collect();
        if d.pick(8) == 0 { w = vec![base; nu]; w[nu - 1] *= 1.0 + 1e-9 }
        let wide = if kind == 6 || kind == 10 { 10f64.powf(d.of(-12.0, -2.0)) } else { 0.0 };
        let (wig, turn) = (d.of(0.0, 0.4), d.of(-3.0, 3.0));
        let (mut pts, mut ws) = (vec![], vec![]);
        for i in 0..nu {
            for j in 0..nv {
                let (x, y) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
                let t = turn * x;
                let c = [t.cos() * (1.0 - 0.3 * y) + wig * d.of(-0.3, 0.3), t.sin() + wig * d.of(-0.3, 0.3), flat * y + flat * wig * d.of(-0.3, 0.3)];
                pts.push([0, 1, 2].map(|k| { let v = size * c[k] + far[k]; if kind == 6 { Interval::from_bounds(v - wide * size, v + wide * size) } else { Interval::from_f64(v) } }));
                let mut x = if kind == 9 { w[j % nu] } else { w[i] };
                if kind == 7 && i == nu / 2 && j == 0 { x = x.next_up() }
                ws.push(if kind == 10 { Interval::from_bounds(x * (1.0 - wide), x * (1.0 + wide)) } else { Interval::from_f64(x) });
            }
        }
        let rect = if d.pick(2) == 0 { (0.0, 1.0, 0.0, 1.0) } else { (d.of(0.0, 0.4), d.of(0.6, 1.0), d.of(0.0, 0.4), d.of(0.6, 1.0)) };
        let net = PatchNet::enclosed(&ku, &kv, &pts, &ws).unwrap();
        let e = |x: Interval| x.ends().map_or("nan nan".into(), |x| { let (l, h) = x.pair(); format!("{l:e} {h:e}") });
        if print {
            let f = |v: &[f64]| v.iter().map(|x| format!("{:x}", x.to_bits())).collect::<Vec<_>>().join(",");
            let mids: Vec<f64> = pts.iter().flat_map(|c| c.map(|x| { let (l, h) = x.ends().unwrap().pair(); l / 2.0 + h / 2.0 })).collect();
            let wm: Vec<f64> = ws.iter().map(|x| { let (l, h) = x.ends().unwrap().pair(); l / 2.0 + h / 2.0 }).collect();
            println!("NET {seed} {kind} {p} {q} {nu} {nv} {} {} {} {} {}", f(ku.knots()), f(kv.knots()), f(&mids), f(&wm), f(&[rect.0, rect.1, rect.2, rect.3]));
        }
        let t = std::time::Instant::now();
        match nurbs_patch_face_cells::<f64>(&net, rect, 8.0, 0.0, band, CellRounds::Every(0)) {
            Ok(r) => {
                let ms = t.elapsed().as_secs_f64() * 1e3;
                let flux = r.cells.iter().flatten().fold(r.rest, |f, c| f + c.flux);
                let floor = r.cells.iter().flatten().filter(|c| c.at_floor()).count();
                let spent: usize = r.cells.iter().flatten().map(|c| c.spent).sum();
                println!("READ {seed} {kind} {} {} {} {floor} {} {spent} {ms:.2}", e(flux), e(r.area.unwrap()), if wide > 0.0 { format!("{wide:e}") } else { "0".into() }, r.cells.len());
            }
            Err(x) => println!("READ {seed} {kind} ERR {:.120}", format!("{x:?}")),
        }
        if let Some(b) = budget {
            let t = std::time::Instant::now();
            match nurbs_patch_face_rounds::<f64>(&net, rect, 8.0, 0.0, band, RoundWindow::schedule(b), &mut |_, _| Ok(false)) {
                Ok(r) => println!("RUN {seed} {kind} {} {} {:?} {} {} {:.2}", e(r.bounds.flux), e(r.bounds.area), r.end, r.rounds, r.spent, t.elapsed().as_secs_f64() * 1e3),
                Err(x) => println!("RUN {seed} {kind} ERR {:.120}", format!("{x:?}")),
            }
        }
    }
}
