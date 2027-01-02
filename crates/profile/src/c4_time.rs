//! Review probe (rev-c4): the pair pass, each segment lowered for each pair and held.
#![allow(clippy::all, clippy::pedantic, clippy::restriction)]

use std::hint::black_box;
use std::sync::atomic::Ordering;
use std::time::Instant;

use geom::StoresFoot;
use geom_core::{Band, Interval, ParamSymbol, Sym, Tol};

use crate::c4_dump::{Loop, S, oval, stated};
use crate::meeting::{C4_ALL, Regions, read, spans};
use crate::plane_differential::in_session;
use crate::seg::{Closed, Consistency, build_seg};
use crate::validate::{meeting, shared_ends};

fn best(n: usize, mut f: impl FnMut()) -> f64 {
    (0..n)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1e6
        })
        .fold(f64::INFINITY, f64::min)
}

fn ring(n: usize, leg: impl Fn(usize, (f64, f64), (f64, f64)) -> S) -> Loop {
    let at = |i: usize| {
        let a = std::f64::consts::TAU * (i % n) as f64 / n as f64 + 0.1;
        (1.3 * a.cos(), 0.7 * a.sin())
    };
    (0..n).map(|i| (at(i), leg(i, at(i), at(i + 1)))).collect()
}

fn time<T: StoresFoot>(name: &str, l: &Loop, size: T, turn: Option<T>, by: T, reps: usize) {
    let band = Band::linear(Tol::witness()).unwrap();
    let l = stated(std::slice::from_ref(l), size, turn, by).remove(0);
    let (v, s) = (l.vertices(), l.segments());
    let n = v.len();
    let segs: Vec<_> = (0..n)
        .map(|i| {
            build_seg(v[i], v[(i + 1) % n], s[i], Consistency::ByConstruction, band)
                .ok()
                .unwrap()
        })
        .collect();
    let loops = [segs];
    let segs = &loops[0];
    let pairs: Vec<_> = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).collect();
    let closed = segs.iter().all(|s| Closed::of(s).is_some());
    let seg = best(reps, || {
        for &(i, j) in pairs.iter().filter(|_| closed) {
            let none = || unreachable!();
            black_box(meeting((&segs[i], &segs[j]), none, shared_ends(n, i, j), band).is_ok());
        }
    });
    let mut left = 0;
    let mut pass = |held: bool| {
        best(reps, || {
            let regions = Regions::of(&loops);
            left = 0;
            for &(i, j) in &pairs {
                if regions.part((0, i), (0, j), band) {
                    continue;
                }
                left += 1;
                let two = if held {
                    regions.spans([(0, i), (0, j)])
                } else {
                    spans(&segs[i], &segs[j])
                };
                black_box(two.and_then(|two| read(two, shared_ends(n, i, j), band)).is_ok());
            }
        })
    };
    let (fresh, held) = (pass(false), pass(true));
    let lowered = best(reps, || drop(black_box(Regions::of(&loops))));
    println!("{name:34} pairs {:5} read {left:4} | seg {seg:9.0} | for each pair {fresh:9.0} | held {held:9.0} | regions alone {lowered:7.0}", pairs.len());
}

#[test]
#[ignore = "a timing"]
fn c4_time() {
    C4_ALL.store(true, Ordering::Relaxed);
    let shapes: Vec<(&str, Loop)> = vec![
        ("sixty lines", ring(60, |_, _, _| S::Line)),
        ("nine lines", ring(9, |_, _, _| S::Line)),
        ("24, every third an arc", ring(24, |i, a, b| if i % 3 == 0 { oval(a, b, 1.0, 0.0, 0.5) } else { S::Line })),
        ("24, every third an ellipse arc", ring(24, |i, a, b| if i % 3 == 0 { oval(a, b, 0.5, 0.0, 0.5) } else { S::Line })),
    ];
    let l = Sym::<Interval>::from_f64;
    use geom_core::Real;
    let param = |name: &str, lo, hi| Sym::param_over(ParamSymbol::new(test_utils::symbol_id(name)), Interval::from_bounds(lo, hi), lo, hi);
    for (name, s) in &shapes {
        time::<f64>(&format!("{name}, f64"), s, 1.0, None, 0.0, 50);
        time::<Interval>(&format!("{name}, Interval"), s, Interval::from_f64(1.0), None, Interval::from_f64(0.0), 20);
        in_session(|| time(&format!("{name}, Sym point"), s, l(1.0), None, l(0.0), 5));
        in_session(|| time(&format!("{name}, Sym box"), s, param("size", 0.999, 1.001), None, l(0.0), 5));
        in_session(|| time(&format!("{name}, Sym box, turned"), s, param("size", 0.999, 1.001), Some(l(0.4)), l(0.0), 5));
    }
}

/// **Every pair of a sketch, read off the held spans and off spans lowered for it**, both
/// ways round: one answer and one record. No pass stops at the first refusal here.
fn pairs_agree<T: StoresFoot>(loops: &[Loop], size: T, by: T, tally: &mut [usize; 4]) {
    use geom_core::k_stats::Bracket;
    let band = Band::linear(Tol::witness()).unwrap();
    let stated = stated(loops, size, None, by);
    let mut segs = Vec::new();
    for l in &stated {
        let (v, s) = (l.vertices(), l.segments());
        let n = v.len();
        if n == 1 {
            continue;
        }
        let built: Option<Vec<_>> = (0..n)
            .map(|i| build_seg(v[i], v[(i + 1) % n], s[i], Consistency::ByConstruction, band).ok())
            .collect();
        let Some(built) = built else { return };
        segs.push(built);
    }
    let regions = Regions::of(&segs);
    let all: Vec<(usize, usize)> = (0..segs.len())
        .flat_map(|l| (0..segs[l].len()).map(move |s| (l, s)))
        .collect();
    for (k, &a) in all.iter().enumerate() {
        for &b in &all[k + 1..] {
            for (a, b) in [(a, b), (b, a)] {
                let (p, q) = (&segs[a.0][a.1], &segs[b.0][b.1]);
                if Closed::of(p).is_some() && Closed::of(q).is_some() {
                    continue;
                }
                let ends = if a.0 == b.0 { shared_ends(segs[a.0].len(), a.1, b.1) } else { &[] };
                let said = |two| {
                    let bracket = Bracket::open();
                    let got = crate::meeting::read(two, ends, band);
                    (format!("{got:?}"), format!("{:?}", bracket.finish()), got.is_ok())
                };
                let held = said(regions.spans([a, b]).unwrap());
                let fresh = said(spans(p, q).unwrap());
                assert_eq!(held, fresh, "{a:?} {b:?} of {loops:?}");
                tally[usize::from(!held.2)] += 1;
                tally[2] += usize::from(a.0 != b.0);
                tally[3] += usize::from(!regions.part(a, b, band));
            }
        }
    }
}

#[test]
fn c4_pairs() {
    use geom_core::Real;
    let run = |seed, n| {
        let mut rng = test_utils::fuzz::Rng::from_seed(seed);
        crate::c4_dump::scenes(&mut rng, n)
    };
    let mut t = [0; 4];
    run(7, 300).iter().for_each(|s| pairs_agree::<f64>(s, 1.0, 0.0, &mut t));
    println!("f64: answered, refused, across loops, not parted {t:?}");
    let mut t = [0; 4];
    let i = Interval::from_bounds;
    run(8, 30).iter().for_each(|s| pairs_agree(s, i(1.0, 1.0), i(0.0, 0.0), &mut t));
    run(8, 30).iter().for_each(|s| pairs_agree(s, i(0.9999, 1.0001), i(0.0, 1e-5), &mut t));
    println!("Interval: {t:?}");
}

#[test]
#[ignore = "minutes"]
fn c4_pairs_sym() {
    use geom_core::Real;
    let mut rng = test_utils::fuzz::Rng::from_seed(9);
    let l = Sym::<Interval>::from_f64;
    let mut t = [0; 4];
    for s in crate::c4_dump::scenes(&mut rng, 8) {
        in_session(|| pairs_agree(&s, l(1.0), l(0.0), &mut t));
        println!("point {t:?}");
        in_session(|| {
            let size = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("size")), Interval::from_bounds(0.999, 1.001), 0.999, 1.001);
            pairs_agree(&s, size, l(0.0), &mut t);
        });
        println!("box {t:?}");
    }
}
