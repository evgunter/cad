//! Reviewer's probes. They print, and most assert nothing.
#![allow(clippy::all, clippy::pedantic, clippy::print_stdout)]
use super::*;
use crate::{Profile, ProfileLoop, RawLoop as _, SketchPlane};
use std::collections::BTreeMap;
use test_utils::fuzz::Rng;

thread_local!(pub(crate) static SWITCH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
fn switched<R>(f: impl FnOnce() -> R) -> R {
    SWITCH.set(true);
    let r = f();
    SWITCH.set(false);
    r
}
const EPS: [f64; 3] = [1e-6, 1e-9, 1.37e-12];

fn seg<T: geom::StoresFoot>(a: [T; 2], b: [T; 2], band: Band) -> Option<Seg<T>> {
    built(Point2::new(a[0], a[1]), Point2::new(b[0], b[1]), Segment::Line, band)
}

/// Every pair of a loop of lines, by `seg` and by the reader: whether each clears all, and
/// the pairs that only one does.
fn pairs<T: geom::StoresFoot>(p: &[[T; 2]], band: Band) -> Option<(bool, bool, Vec<String>)> {
    let n = p.len();
    let loops = [(0..n).map(|i| seg(p[i], p[(i + 1) % n], band)).collect::<Option<Vec<_>>>()?];
    let low = Lowered::of(&loops);
    let (mut s, mut r, mut d) = (true, true, vec![]);
    for i in 0..n {
        for j in i + 1..n {
            let sh = shared(i, j, n);
            let pair = [(0, i), (0, j)];
            let a = meeting(&low, pair, &sh, band);
            let b = low.spans(pair).and_then(|two| read(two, &sh, band));
            let (x, y) = (matches!(a, Ok(Meeting::Clear)), matches!(b, Ok(Meeting::Clear)));
            s &= x;
            r &= y;
            if x != y {
                let name = |m: &Result<Meeting, PairRefusal>| match m { Ok(m) => format!("{m:?}"), Err(_) => "refused".into() };
                d.push(format!("{i}-{j} seg {} reader {}", name(&a), name(&b)));
            }
        }
    }
    Some((s, r, d))
}

/// A fold in a loop a person could draw: a short side back along a long one.
#[test]
fn k4_folds_by_both_readers() {
    for z in EPS {
        let band = Band::new(z, 10.0 * z).unwrap();
        for (long, off) in [(12.0, 11.0), (20.0, 15.0), (20.0, 60.0), (100.0, 50.0), (100.0, 400.0)] {
            // (1, h) -> (0, 0) -> (long, off) -> up -> back.
            let p = [[1.0, 0.0], [0.0, 0.0], [long, off * z], [long, 5.0], [1.0, 5.0]];
            println!("eps {z:e} long {long}, {off} zeros off: {:?}", pairs(&p, band));
        }
        for h in [3.0, 5.5, 6.0, 8.0, 9.5, 11.0] {
            let p = [[0.0, 0.0], [1.0, 0.0], [0.5, h * z]];
            println!("eps {z:e} a triangle {h} zeros high: {:?}", pairs(&p, band));
        }
    }
}

fn to_seg(p: V2, a: V2, b: V2) -> f64 {
    let (d, w) = ((b.0 - a.0, b.1 - a.1), (p.0 - a.0, p.1 - a.1));
    let t = (dot(w, d) / dot(d, d)).clamp(0.0, 1.0);
    (w.0 - t * d.0).hypot(w.1 - t * d.1)
}
/// The least number of `[topology.census]` over a loop's pairs.
fn number(p: &[V2]) -> f64 {
    let n = p.len();
    let mut least = f64::INFINITY;
    for i in 0..n {
        for j in i + 1..n {
            let (a, b, c, d) = (p[i], p[(i + 1) % n], p[j], p[(j + 1) % n]);
            let l = |p: V2, q: V2| (p.0 - q.0).hypot(p.1 - q.1);
            let corner = |far: V2, v: V2, other: V2| if l(far, v) <= l(other, v) { to_seg(far, v, other) } else { to_seg(other, v, far) };
            let side = |p: V2, q: V2, r: V2| cross((q.0 - p.0, q.1 - p.1), (r.0 - p.0, r.1 - p.1));
            let d = if j == i + 1 { corner(a, b, d) } else if (j + 1) % n == i { corner(b, a, c) }
                else if side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0 { 0.0 }
                else { to_seg(a, c, d).min(to_seg(b, c, d)).min(to_seg(c, a, b)).min(to_seg(d, a, b)) };
            least = least.min(d);
        }
    }
    least
}

/// Loops of lines, folded and not: what validates with `seg`, and with every pair put to
/// the plane's reader in its place.
#[test]
fn k4_loops_with_the_switch() {
    let band = band();
    let (z, tol) = (band.zero(), Tol::witness());
    let n: usize = std::env::var("K4_N").ok().map_or(20_000, |n| n.parse().unwrap());
    let mut r = Rng::from_seed(0x4b37);
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    let mut eg: BTreeMap<String, String> = BTreeMap::new();
    for k in 0..n {
        let size = [1e-3, 1.0, 1e3][r.below(3)];
        let m = 3 + r.below(4);
        let mut p: Vec<V2> = (0..m).map(|_| (r.range(-1.0, 1.0) * size, r.range(-1.0, 1.0) * size)).collect();
        if k % 2 == 0 {
            // One side back along the one before: its far end near that side.
            let (a, b) = (p[0], p[1]);
            let s = r.log_uniform(0.01, 3.0);
            let o = r.log_uniform(0.1, 1e3) * z * s;
            let l = (a.0 - b.0).hypot(a.1 - b.1);
            let u = ((a.0 - b.0) / l, (a.1 - b.1) / l);
            p[2] = (b.0 + s * (a.0 - b.0) - o * u.1, b.1 + s * (a.1 - b.1) + o * u.0);
        }
        let at: Vec<[f64; 2]> = p.iter().map(|p| [p.0, p.1]).collect();
        let Some((s, rd, _)) = pairs(&at, band) else { continue };
        let loops = || Profile::new(SketchPlane::xy(), vec![ProfileLoop::polygon(p.iter().map(|p| Point2::new(p.0, p.1)))]);
        let (v, w) = (loops().validate(tol).is_ok(), switched(|| loops().validate(tol).is_ok()));
        let num = number(&p) / z;
        let c = if num > 9.999_999 { "definite" } else if num > 1.0 { "in the band" } else { "zero" };
        let key = format!("number {c}: pairs clear by seg {s}, reader {rd}; validates {v}, switched {w}");
        eg.entry(key.clone()).or_insert_with(|| format!("{p:?} {num}"));
        *t.entry(key).or_default() += 1;
    }
    for (k, v) in &t { println!("{k}  {v}   {}", eg[k]); }
}

/// L's of my own draw, turned any way, by both.
#[test]
fn k4_turned_ls() {
    let band = band();
    let mut r = Rng::from_seed(0x4b38);
    let n: usize = std::env::var("K4_L").ok().map_or(200, |n| n.parse().unwrap());
    for (name, ls, rs, wide) in [("L", (1.0, 2.0), (0.25, 0.8), 0.1), ("L", (0.2, 0.4), (0.05, 0.16), 0.024), ("rectangle", (0.2, 0.4), (0.05, 0.16), 0.024)] {
        let mut c = [0; 4];
        for _ in 0..n {
            let (l, w, turn) = (r.range(ls.0, ls.1), r.range(rs.0, rs.1), r.range(0.0, PI));
            let (s, d) = in_session(|| {
                let path = placed(name, [l, w], wide, turn);
                let p: Vec<[Lane; 2]> = path.iter().map(|(q, _)| [q.x, q.y]).collect();
                let (s, _, _) = pairs(&p, band).unwrap();
                (s, uncleared(&path, band).is_empty())
            });
            c[0] += 1;
            c[1] += usize::from(s);
            c[2] += usize::from(d);
            c[3] += usize::from(s && !d);
        }
        println!("{name} to {wide}: drawn {}, seg {}, reader {}, lost {}", c[0], c[1], c[2], c[3]);
    }
}

/// The cost of a star of nine, every pair, by `seg` and by the reader, the least of 20.
#[test]
fn k4_cost() {
    let band = band();
    fn star<T: geom::StoresFoot>(name: &str, par: &dyn Fn(usize, f64) -> T, band: Band) {
        let p: Vec<[T; 2]> = (0..9).map(|i| {
            let t = i as f64 * TAU / 9.0 + 0.2;
            let r = if i % 2 == 0 { 1.0 } else { 0.5 };
            [par(2 * i, r * t.cos()), par(2 * i + 1, r * t.sin())]
        }).collect();
        let loops = [(0..9).map(|i| seg(p[i], p[(i + 1) % 9], band).unwrap()).collect::<Vec<_>>()];
        let low = Lowered::of(&loops);
        let held: Vec<_> = (0..9).map(|i| low.spans([(0, i), (0, i)]).unwrap()[0].clone()).collect();
        let mut best = [f64::INFINITY; 2];
        for _ in 0..20 {
            for way in [0, 1] {
                let t = std::time::Instant::now();
                for i in 0..9 { for j in i + 1..9 {
                    let sh = shared(i, j, 9);
                    let _ = if way == 0 { meeting(&low, [(0, i), (0, j)], &sh, band) } else { read([held[i].clone(), held[j].clone()], &sh, band) };
                }}
                best[way] = best[way].min(t.elapsed().as_secs_f64() * 1e6);
            }
        }
        println!("{name}: seg {:.0} us, reader {:.0} us, {:.1} times", best[0], best[1], best[1] / best[0]);
    }
    const N: [&str; 18] = ["a","b","c","d","e","f","g","h","i","j","k","l","m","n","o","p","q","r"];
    star::<f64>("f64", &|_, c| c, band);
    star::<Interval>("Interval", &|_, c| Interval::from_f64(c), band);
    in_session(|| star::<Lane>("Sym at a point", &|_, c| Lane::from_f64(c), band));
    in_session(|| star::<Lane>("Sym over 1e-3", &|n, c| param(N[n], c, 1e-3), band));
}
