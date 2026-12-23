//! Round 3: a direction stored as any nonzero vector, its one read `v/|v|`,
//! against one stored unit. (1) what a read costs at `f64`; (2) box growth at
//! `Interval`, for a moved direction and through generations of derived ones;
//! (3) what is exact.
use geom_core::{Bounds, Interval, Real, UnitVec3, Vec3};
use std::hint::black_box;
use std::time::Instant;

const U: f64 = f64::EPSILON / 2.0;
type I = Interval;

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 * U
    }
    fn vec(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(
                self.f() * 2.0 - 1.0,
                self.f() * 2.0 - 1.0,
                self.f() * 2.0 - 1.0,
            );
            if (0.01..1.0).contains(&v.norm_squared()) {
                return v;
            }
        }
    }
}
fn widest(v: Vec3<I>) -> f64 {
    [v.x, v.y, v.z]
        .iter()
        .map(|c| c.hi() - c.lo())
        .fold(0.0, f64::max)
}
fn med(mut v: Vec<f64>) -> (f64, f64) {
    v.sort_by(f64::total_cmp);
    (v[v.len() / 2], v[v.len() - 1])
}
fn lift(v: Vec3<f64>) -> Vec3<I> {
    v.map(I::from_f64)
}

fn best(mut f: impl FnMut() -> f64, n: usize) -> f64 {
    (0..15)
        .map(|_| {
            let t = Instant::now();
            black_box(f());
            t.elapsed().as_secs_f64() * 1e9 / n as f64
        })
        .fold(f64::INFINITY, f64::min)
}

fn cost(r: &mut Rng) {
    let n = 4096;
    let ds: Vec<_> = (0..n).map(|_| r.vec().normalize()).collect();
    let ps: Vec<_> = (0..n).map(|_| r.vec() * 10.0).collect();
    let reps = 200;
    let at = |read: fn(Vec3<f64>) -> Vec3<f64>| {
        best(
            || {
                let mut s = 0.0;
                for k in 0..reps {
                    let t = black_box(k as f64);
                    for (d, p) in ds.iter().zip(&ps) {
                        let q = *p + read(*d) * t;
                        s += q.x + q.y + q.z;
                    }
                }
                s
            },
            n * reps,
        )
    };
    let side = |read: fn(Vec3<f64>) -> Vec3<f64>| {
        best(
            || {
                let mut s = 0.0;
                for _ in 0..reps {
                    for (d, p) in ds.iter().zip(&ps) {
                        s += black_box(*p).dot(read(*d));
                    }
                }
                s
            },
            n * reps,
        )
    };
    println!(
        "1. f64 cost per call, ns (best of 15): held unit | v/|v| with the prescale | plain v/|v|"
    );
    println!(
        "   point at t, a new line each time : {:.2} | {:.2} | {:.2}",
        at(|v| v),
        at(|v| v.normalize()),
        at(|v| v / v.norm())
    );
    println!(
        "   signed distance to a new plane   : {:.2} | {:.2} | {:.2}",
        side(|v| v),
        side(|v| v.normalize()),
        side(|v| v / v.norm())
    );
    let one = |hoist: bool| {
        best(
            || {
                let mut s = 0.0;
                for d in ds.iter().take(64) {
                    let h = d.normalize();
                    for k in 0..n {
                        let q = if hoist { h } else { black_box(*d).normalize() } * k as f64;
                        s += q.x + q.y + q.z;
                    }
                }
                s
            },
            n * 64,
        )
    };
    println!(
        "   one line at many t: read once {:.2} | read each time {:.2}",
        one(true),
        one(false)
    );
}

fn widths(r: &mut Rng) {
    println!(
        "2. Interval: width of a direction over that of the same one held unit (median, worst; 20,000 draws)"
    );
    for pad in [0.0, 1e-6] {
        let p = I::from_bounds(-pad, pad);
        let p = Vec3::new(p, p, p);
        let mut moved = vec![];
        let mut gens = vec![vec![]; 6];
        let mut fin = vec![vec![]; 6];
        for _ in 0..20_000 {
            // a rotation's columns, as boxes
            let c0 = lift(r.vec()).normalize();
            let w = lift(r.vec());
            let c1 = (w - c0 * w.dot(c0)).normalize();
            let c2 = c0.cross(c1);
            let v = lift(r.vec()) + p;
            let turn = |d: Vec3<I>| c0 * d.x + c1 * d.y + c2 * d.z;
            // held unit: normalize once, keep the image. As given: read after.
            let (held, given) = (turn(v.normalize()), turn(v).normalize());
            moved.push(widest(given) / widest(held));
            // generations: d(k+1) = cos·d(k) + sin·e, e square to it
            let (mut a, mut e) = (c0 + p, c1);
            let (mut b, mut f) = (a, e);
            for g in 0..6 {
                let (s, c) = I::from_f64(r.f() * 1.5).sin_cos();
                let (a1, e1) = (a * c + e * s, e * c - a * s);
                (a, e) = (a1, e1);
                let (b1, f1) = (b * c + f * s, f * c - b * s);
                (b, f) = (b1.normalize(), f1.normalize());
                gens[g].push(widest(b) / widest(a));
                fin[g].push(widest(b) / U);
            }
        }
        let m = med(moved);
        println!(
            "   operand half-width {pad:.0e}: moved line x{:.2} (x{:.2})",
            m.0, m.1
        );
        for g in 0..6 {
            let m = med(gens[g].clone());
            println!(
                "     derived, generation {}: x{:.2} (x{:.2}), {:.1e} u wide",
                g + 1,
                m.0,
                m.1,
                med(fin[g].clone()).0
            );
        }
    }
}

fn exact(r: &mut Rng) {
    // integer directions, exactly square: is that certified at Interval?
    let (mut zero, mut near, mut f0) = (0, 0, 0);
    let n = 20_000;
    let mut ends = vec![];
    let mut held_ends = vec![];
    for _ in 0..n {
        let mut i = || (r.f() * 41.0).floor() - 20.0;
        let (a, b) = (Vec3::new(i(), i(), i()), Vec3::new(i(), i(), i()));
        let c = a.cross(b);
        if c.norm_squared() == 0.0 {
            continue;
        }
        let g = lift(a).dot(lift(c));
        zero += usize::from(g.lo() == 0.0 && g.hi() == 0.0);
        let (ua, uc) = (a.normalize(), c.normalize());
        f0 += usize::from(ua.dot(uc) == 0.0);
        let h = UnitVec3::squared(lift(ua))
            .get()
            .dot(UnitVec3::squared(lift(uc)).get());
        near += usize::from(h.lo() <= 0.0 && 0.0 <= h.hi());
        // an edge's end against its vertex: q - (p + (q-p)/|q-p| * |q-p|)
        let (p, q) = (r.vec() * 500.0, r.vec() * 500.0);
        let v = q - p;
        let t = v.norm();
        ends.push((p + v * (t / v.norm()) - q).norm() / (U * t));
        held_ends.push((p + v.normalize() * t - q).norm() / (U * t));
    }
    println!(
        "3. of {n} integer pairs exactly square: v·w is the point box [0,0] for {zero}; of the unit-held pairs, f64 dot is 0 for {f0}, and the box holds zero for {near}"
    );
    let (e, h) = (med(ends), med(held_ends));
    println!(
        "   an unmoved chord's end from its vertex, u·length: as given {:.2} (worst {:.2}), held unit {:.2} (worst {:.2})",
        e.0, e.1, h.0, h.1
    );
}

fn main() {
    let mut r = Rng(11);
    cost(&mut r);
    widths(&mut r);
    exact(&mut r);
}
