//! Is the walk's depth bound sound? Random splines, rational and not: the
//! cover's support against dense sampling, and the halving loop of
//! `stays_off_the_old_plane`, copied, against the sampled greatest depth.
use geom::{Curve3, NurbsCurve3, cover::ParamWindow};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};
struct R(u64);
impl R { fn u(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 } fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() } }
fn main() {
    let (mut worst, mut under, mut n) = (f64::NEG_INFINITY, 0, 0);
    let mut tally = std::collections::BTreeMap::new();
    let mut pieces_most = 0;
    for seed in 0..20000u64 {
        let mut r = R(seed.wrapping_mul(7919));
        let deg = 2 + (r.u() * 4.0) as usize;
        let spans = 1 + (r.u() * 6.0) as usize;
        let mut inner: Vec<f64> = (1..spans).map(|i| (i as f64 + r.r(-0.3, 0.3)) / spans as f64).collect();
        if r.u() < 0.2 && let Some(&k) = inner.first() { for _ in 1..deg { inner.insert(0, k); } }
        let knots = [vec![0.0; deg + 1], inner, vec![1.0; deg + 1]].concat();
        let count = knots.len() - deg - 1;
        let far = if r.u() < 0.3 { 1e3 } else { 0.0 };
        let net: Vec<_> = (0..count).map(|_| Point3::new(far + r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0))).collect();
        let rational = r.u() < 0.5;
        let w: Vec<_> = (0..count).map(|_| if rational { 10f64.powf(r.r(-1.0, 1.0)) } else { 1.0 }).collect();
        let c = Curve3::Nurbs(std::sync::Arc::new(NurbsCurve3::new(KnotVector::clamped(knots, deg).unwrap(), net, w).unwrap()));
        let dir = Vec3::new(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0)).normalize();
        let (a, b) = (r.u(), r.u());
        let (lo, hi) = if seed % 7 == 0 { let h = 10f64.powf(r.r(-9.0, -2.0)); (a * (1.0 - h), a * (1.0 - h) + h) } else { (a.min(b), a.max(b)) };
        let m = 4000;
        let at = |i: usize| lo + (hi - lo) * i as f64 / m as f64;
        // the plane: at the sampled top of the walk, a little under or over
        let top = (0..=m).map(|i| (c.eval(at(i)) - Point3::new(far, 0.0, 0.0)).dot(dir)).fold(f64::NEG_INFINITY, f64::max);
        let shy = [0.0, 1e-10, 3e-9, 1e-7, 1e-4, 1e-2][(r.u() * 6.0) as usize] * if r.u() < 0.5 { 1.0 } else { -1.0 };
        let o = Point3::new(far, 0.0, 0.0) + dir * (top - shy);
        let depth = |t: f64| (c.eval(t) - o).dot(dir);
        // `shy` is the sampled greatest depth past the plane
        let cover = c.cover_over(ParamWindow::new(lo, hi)).expect("a cover");
        n += 1;
        let slack = cover.support_from(o, dir) - shy;
        worst = worst.max(-slack);
        if slack < -1e-12 * (1.0 + far) { under += 1; }
        // the loop
        let class = |d: f64| if d <= 1e-9 { 0 } else if d < 1e-8 { 1 } else { 2 };
        let (mut stack, mut spent, mut band) = (vec![(lo, hi)], 0, false);
        let got = loop {
            let Some(p) = stack.pop() else { break if band { "in band" } else { "stays" } };
            if spent == 4096 { break "unread" }
            spent += 1;
            let most = c.cover_over(ParamWindow::new(p.0, p.1)).expect("a cover").support_from(o, dir).max(0.0);
            let end = class(depth(p.0).max(depth(p.1)).max(0.0));
            if end == 2 { break "returns" }
            match (class(most), end) { (0, _) => {}, (1, 1) => band = true, _ => { let mid = 0.5 * (p.0 + p.1); stack.extend([(p.0, mid), (mid, p.1)]); } }
        };
        pieces_most = pieces_most.max(spent);
        *tally.entry((format!("depth {shy:e}"), got)).or_insert(0) += 1;
    }
    println!("{n} windows; the cover fell short of the samples in {under}, by {worst:e} at most; {pieces_most} pieces at most");
    for (k, v) in tally { println!("{v:6} {k:?}"); }
}
