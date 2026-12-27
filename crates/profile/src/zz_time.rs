#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, unused)]
use crate::meeting::read;
use crate::seg::{Consistency, Seg, SharedEnds, build_seg};
use crate::validate::meeting;
use crate::Segment;
use crate::plane_differential::{Lane, in_session};
use geom_core::{Arc2, Band, Interval, Point2, Sym, Tol};
use std::time::Instant;
use std::hint::black_box;

fn band() -> Band { Band::linear(Tol::witness()).unwrap() }
type P = (f64, f64);
/// a vertex list, and the bulge (tan quarter sweep) of the leg leaving each
fn build<T: Lane>(vs: &[(P, f64)]) -> Vec<Seg<T>> {
    let pt = |(x, y): P| Point2::new(T::from_f64(x), T::from_f64(y));
    (0..vs.len()).map(|i| {
        let (a, bulge) = vs[i];
        let b = vs[(i + 1) % vs.len()].0;
        let s = if bulge == 0.0 { Segment::Line } else {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let k = (1.0 / bulge - bulge) / 4.0;
            let c = ((a.0 + b.0) / 2.0 - dy * k, (a.1 + b.1) / 2.0 + dx * k);
            Segment::Arc(Arc2 { centre: pt(c), radius: T::from_f64((a.0 - c.0).hypot(a.1 - c.1)), sweep: T::from_f64(4.0 * bulge.atan()) })
        };
        match build_seg(pt(a), pt(b), s, Consistency::Decide, band()) { Ok(s) => s, Err(e) => panic!("leg {i}: {e:?}") }
    }).collect()
}
fn ring(n: usize, r: impl Fn(usize) -> f64, bulge: impl Fn(usize) -> f64) -> Vec<(P, f64)> {
    (0..n).map(|i| { let a = std::f64::consts::TAU * i as f64 / n as f64 + 0.1; ((r(i) * a.cos(), r(i) * a.sin()), bulge(i)) }).collect()
}
fn best(reps: usize, mut f: impl FnMut()) -> f64 {
    (0..reps).map(|_| { let t = Instant::now(); f(); t.elapsed().as_secs_f64() * 1e6 }).fold(f64::INFINITY, f64::min)
}
fn shared(n: usize, i: usize, j: usize) -> &'static [SharedEnds] { crate::seg::shared_ends(n, i, j) }

fn time<T: Lane>(name: &str, vs: &[(P, f64)], reps: usize) {
    let segs = build::<T>(vs);
    let n = segs.len();
    let b = band();
    let pairs: Vec<(usize, usize)> = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).collect();
    let (near, far): (Vec<_>, Vec<_>) = pairs.iter().copied().partition(|&(i, j)| !shared(n, i, j).is_empty());
    let regions: Vec<_> = segs.iter().map(|s| crate::meeting::zz_region(s)).collect();
    let (gone, left): (Vec<_>, Vec<_>) = far.iter().copied().partition(|&(i, j)| regions[i].parts_from(&regions[j], b));
    let seg = |set: &[(usize, usize)]| best(reps, || for &(i, j) in set { black_box(meeting((&segs[i], &segs[j]), shared(n, i, j), b).is_ok()); });
    let rd = |set: &[(usize, usize)]| best(reps, || for &(i, j) in set { black_box(read(&segs[i], &segs[j], shared(n, i, j), b).is_ok()); });
    let build_regions = best(reps, || for s in &segs { black_box(crate::meeting::zz_region(s)); });
    let screen = best(reps, || for &(i, j) in &pairs { black_box(regions[i].parts_from(&regions[j], b)); });
    let bad = pairs.iter().filter(|&&(i, j)| format!("{:?}", meeting((&segs[i], &segs[j]), shared(n, i, j), b).ok()) != format!("{:?}", read(&segs[i], &segs[j], shared(n, i, j), b).ok())).count();
    let (s_all, r_all) = (seg(&pairs), rd(&pairs));
    let (sn, rn, sl, rl, sg, rg) = (seg(&near), rd(&near), seg(&left), rd(&left), seg(&gone), rd(&gone));
    let switched = build_regions + screen + rn + rl;
    println!("{name:14} {:16} pairs {} (joint {}, parted {}, left {}) | seg {s_all:.0} bare {r_all:.0} x{:.1} | switched {switched:.0} x{:.2} = regions {build_regions:.1} screen {screen:.1} joints {rn:.0} (seg {sn:.0}) left {rl:.0} (seg {sl:.0}) | gone seg {sg:.0} rd {rg:.0} | differ {bad}",
        T::NAME, pairs.len(), near.len(), gone.len(), left.len(), r_all / s_all, switched / s_all);
}
#[test]
fn zz_time() {
    let zig = |i: usize| if i % 2 == 0 { 1.0 } else { 0.55 };
    let shapes = [
        ("nine lines", ring(9, |_| 1.0, |_| 0.0), 1),
        ("nine mixed", ring(9, |_| 1.0, |i| if i % 3 == 0 { 0.3 } else { 0.0 }), 1),
        ("sixty lines", ring(60, |_| 1.0, |_| 0.0), 4),
        ("sixty star", ring(60, zig, |_| 0.0), 4),
        ("sixty mixed", ring(60, |_| 1.0, |i| if i % 2 == 0 { 0.3 } else { 0.0 }), 4),
    ];
    for (name, vs, k) in &shapes {
        time::<f64>(name, vs, 200 / k);
        time::<Interval>(name, vs, 40 / k);
        in_session(|| time::<Sym<Interval>>(name, vs, 5));
    }
}
