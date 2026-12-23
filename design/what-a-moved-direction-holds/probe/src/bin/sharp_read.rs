//! Round 4: `v/|v|` read at `Interval` corner by corner. Each component
//! `x/√(x² + q)`, `q = y² + z²`, rises with `x` and moves one way with `q`, so
//! its range over a box is at two corners and nothing is counted twice.
//! Widths over the same direction held unit, as in `unnormalized.rs`.
use geom_core::{Bounds, Interval, Real, Vec3};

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

fn sharp(v: Vec3<I>) -> Vec3<I> {
    let pt = |x: f64| I::from_bounds(x, x);
    let one = |x: I, y: I, z: I| {
        let q = y.powi(2) + z.powi(2);
        let f = |a: f64, b: f64| pt(a) / (pt(a).powi(2) + pt(b.max(0.0))).sqrt();
        let lo = f(x.lo(), if x.lo() >= 0.0 { q.hi() } else { q.lo() });
        let hi = f(x.hi(), if x.hi() >= 0.0 { q.lo() } else { q.hi() });
        I::from_bounds(lo.lo(), hi.hi())
    };
    Vec3::new(one(v.x, v.y, v.z), one(v.y, v.z, v.x), one(v.z, v.x, v.y))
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
            let (held, given) = (turn(sharp(v)), sharp(turn(v)));
            moved.push(widest(given) / widest(held));
            // generations: d(k+1) = cos·d(k) + sin·e, e square to it
            let (mut a, mut e) = (c0 + p, c1);
            let (mut b, mut f) = (a, e);
            for g in 0..6 {
                let (s, c) = I::from_f64(r.f() * 1.5).sin_cos();
                let (a1, e1) = (a * c + e * s, e * c - a * s);
                (a, e) = (a1, e1);
                let (b1, f1) = (b * c + f * s, f * c - b * s);
                (b, f) = (sharp(b1), sharp(f1));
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

fn main() {
    widths(&mut Rng(11));
}
