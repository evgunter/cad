//! Claim 9: a population of loops of lines and circle arcs, each answer and
//! (at `Probe`) each logged decision folded into a digest, to be compared
//! with the base's.
#![allow(clippy::all, clippy::unwrap_used, clippy::panic, dead_code)]
#![cfg(feature = "probe")]

use geom_core::{Arc2, Interval, Point2, Probe, Tol, k_stats};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use std::hash::{DefaultHasher, Hash, Hasher};

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn of<T: Copy>(&mut self, x: &[T]) -> T {
        x[(self.u() * x.len() as f64) as usize % x.len()]
    }
}
type Raw = Vec<((f64, f64), Option<((f64, f64), f64, f64)>)>;

fn ends(at: (f64, f64), g: &mut Rng, size: f64, eps: f64, before: Option<&((f64, f64), Option<((f64, f64), f64, f64)>)>) -> (Option<((f64, f64), f64, f64)>, (f64, f64)) {
    match (g.u() * 4.0) as usize {
        0 | 1 => {
            // a line, now and then back along the last one, a few ε off
            if let (Some((from, None)), true) = (before, g.u() < 0.2) {
                let k = g.r(0.2, 1.5);
                let off = eps * g.of(&[0.0, 0.5, 2.0, 5.0, 50.0]);
                return (None, (at.0 + k * (from.0 - at.0) + off, at.1 + k * (from.1 - at.1) - off));
            }
            (None, (at.0 + size * g.r(-2.0, 2.0), at.1 + size * g.r(-2.0, 2.0)))
        }
        _ => {
            // an arc, now and then back on the last one's circle or near it
            let (c, r, f, w) = match (before, g.u() < 0.4) {
                (Some((_, Some((c, r, w)))), true) => {
                    let d = eps * g.of(&[0.0, 0.5, 5.0, 17.0, 100.0, 1000.0]);
                    let f = (at.1 - c.1).atan2(at.0 - c.0);
                    let k = 1.0 + d / r;
                    let c = (at.0 - r * k * f.cos(), at.1 - r * k * f.sin());
                    (c, r * k, f, w * g.of(&[-0.7, 0.5, -1.0]))
                }
                _ => {
                    let (r, f) = (size * g.r(0.2, 2.0), g.r(0.0, 6.28));
                    ((at.0 - r * f.cos(), at.1 - r * f.sin()), r, f, g.r(0.3, 5.0) * g.of(&[1.0, -1.0]))
                }
            };
            let e = f + w;
            (Some((c, r, w)), (c.0 + r * e.cos(), c.1 + r * e.sin()))
        }
    }
}

fn stated<T: geom::StoresFoot>(l: &Raw) -> ProfileLoop<T> {
    let f = T::from_f64;
    RawLoop::new(l.iter().map(|&(v, a)| {
        (Point2::new(f(v.0), f(v.1)), match a {
            None => Segment::Line,
            Some((c, r, w)) => Segment::Arc(Arc2 { centre: Point2::new(f(c.0), f(c.1)), radius: f(r), sweep: f(w) }),
        })
    }))
}

fn answer<T: geom::StoresFoot>(ls: &[Raw]) -> String {
    let got = Profile::new(SketchPlane::<T>::xy(), ls.iter().map(stated).collect()).validate(Tol::witness());
    match got {
        Ok(vp) => format!("ok {:?}", vp.loops()),
        Err(e) => format!("{e:?} // {e}"),
    }
}

#[test]
fn e2_dump_lines_and_arcs() {
    let mut g = Rng(0x1234_5678_9ABC_DEF1);
    let eps = Tol::witness().eps();
    let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
    let mut all = [DefaultHasher::new(), DefaultHasher::new(), DefaultHasher::new(), DefaultHasher::new()];
    let mut logged = 0usize;
    for _ in 0..20_000 {
        let mut ls: Vec<Raw> = vec![];
        for _ in 0..g.of(&[1usize, 1, 2]) {
            let size = g.of(&[1.0, 0.01, 30.0]);
            let mut at = (g.r(-1.0, 1.0), g.r(-1.0, 1.0));
            let mut l: Raw = vec![];
            for _ in 0..1 + (g.u() * 4.0) as usize {
                let (a, to) = ends(at, &mut g, size, eps, l.last());
                l.push((at, a));
                at = to;
            }
            l.push((at, None));
            ls.push(l);
        }
        for (k, s) in [answer::<f64>(&ls), answer::<Interval>(&ls)].into_iter().enumerate() {
            if k == 0 { *kinds.entry(s.split([' ', '(']).next().unwrap().to_string()).or_default() += 1; }
            s.hash(&mut all[k]);
        }
        k_stats::start_recording();
        answer::<Probe>(&ls).hash(&mut all[2]);
        let log = k_stats::take_samples();
        logged += log.len();
        format!("{log:?}").hash(&mut all[3]);
    }
    println!("{kinds:?}");
    println!("DIGEST f64 {:x} int {:x} probe {:x} log {:x} ({logged} logged)", all[0].finish(), all[1].finish(), all[2].finish(), all[3].finish());
}
