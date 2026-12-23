//! What a moved direction's length does, and where an edge's end lands,
//! under four rules for the image `M·v` of a unit direction:
//! `raw` (stored as computed), `today` (`UnitVec3::through_isometry`, the
//! parameter times its factor), `norm` (over its length, parameter kept),
//! `step` (`v − ½·v·(v·v − 1)`, parameter kept).
//! All lengths in units of roundoff `u = 2⁻⁵³`.
use geom_core::{Band, Mat3, RigidMotion, Tol, UnitVec3, Vec3};

const U: f64 = f64::EPSILON / 2.0;

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 * U
    }
    fn unit(&mut self) -> UnitVec3<f64> {
        loop {
            let v = Vec3::new(
                self.f() * 2.0 - 1.0,
                self.f() * 2.0 - 1.0,
                self.f() * 2.0 - 1.0,
            );
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return UnitVec3::new(v, "probe", Band::linear(Tol::witness()).unwrap()).unwrap();
            }
        }
    }
    fn turn(&mut self) -> Mat3<f64> {
        let a = self.unit();
        let t = self.f() * 6.0 + 0.1;
        RigidMotion::rotation(a, t).unwrap().to_affine().linear
    }
}

/// `v·w − c` with the products and sums carried in double-double.
fn dot_less(v: [f64; 3], w: [f64; 3], c: f64) -> f64 {
    let (mut hi, mut lo) = (-c, 0.0);
    for k in 0..3 {
        let p = v[k] * w[k];
        let e = v[k].mul_add(w[k], -p);
        let s = hi + p;
        let b = s - hi;
        lo += (hi - (s - b)) + (p - b) + e;
        hi = s;
    }
    hi + lo
}
fn arr(v: Vec3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}
/// Length less one, in u.
fn off(v: Vec3<f64>) -> f64 {
    dot_less(arr(v), arr(v), 1.0) / 2.0 / U
}
fn step(v: Vec3<f64>) -> Vec3<f64> {
    v - v * (0.5 * (v.dot(v) - 1.0))
}
fn stepped(m: Mat3<f64>) -> Mat3<f64> {
    let c = [0, 1, 2].map(|k| m * [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()][k]);
    let g = |i: usize, j: usize| dot_less(arr(c[i]), arr(c[j]), f64::from(u8::from(i == j)));
    let col = |j: usize| c[j] - (c[0] * g(0, j) + c[1] * g(1, j) + c[2] * g(2, j)) * 0.5;
    Mat3::from_cols(col(0), col(1), col(2))
}
fn q(mut v: Vec<f64>) -> String {
    v.iter_mut().for_each(|x| *x = x.abs());
    v.sort_by(f64::total_cmp);
    let at = |f: f64| v[((v.len() - 1) as f64 * f) as usize];
    format!(
        "median {:8.2}  p99 {:8.2}  max {:8.2}",
        at(0.5),
        at(0.99),
        at(1.0)
    )
}

fn main() {
    let mut r = Rng(7);
    println!("== 1. one image, length off one (2,000,000 draws)");
    let (mut raw, mut nor, mut stp, mut fix, mut one, mut odd) =
        (vec![], vec![], vec![], 0u32, 0u32, 0u32);
    let n = 2_000_000;
    let mut m = r.turn();
    for i in 0..n {
        if i % 50 == 0 {
            m = r.turn();
        }
        let v = r.unit().get();
        let w = m * v;
        let a = w.normalize();
        raw.push(off(w));
        nor.push(off(a));
        stp.push(off(step(w)));
        let b = a.normalize();
        fix += u32::from(arr(a) == arr(b));
        one += u32::from(arr(b) == arr(b.normalize()));
        odd += u32::from(arr((m * -v).normalize()) != arr(-a));
    }
    println!("raw  {}\nnorm {}\nstep {}", q(raw), q(nor), q(stp));
    println!(
        "normalized again: same bits {:.2}%; a third time {:.2}%; image of -v not -image: {odd}",
        100.0 * f64::from(fix) / f64::from(n),
        100.0 * f64::from(one) / f64::from(n)
    );

    println!("== worked case: (0.6, 0.8, 0) turned 7 degrees about (1, 2, 3), again and again");
    {
        let band = Band::linear(Tol::witness()).unwrap();
        let axis = UnitVec3::new(Vec3::new(1.0, 2.0, 3.0), "probe", band).unwrap();
        let m = RigidMotion::rotation(axis, 7f64.to_radians())
            .unwrap()
            .to_affine()
            .linear;
        let mut d = UnitVec3::new(Vec3::new(0.6, 0.8, 0.0), "probe", band).unwrap();
        for k in 1..=2000 {
            let before = off(d.get());
            let (next, f) = d.through_isometry(m);
            if f != 1.0 {
                println!(
                    "first squared at move {k}: length off {before:.2} u before it, factor 1 {:+.2} u",
                    (f - 1.0) / U
                );
                break;
            }
            d = next;
        }
    }
    println!(
        "== 2. chains, 400 lines of 1000 m through a point 500 m back, and circles of radius 500 m"
    );
    println!("   along = the stored end's miss of its moved vertex along the line, u*1000 m;");
    println!(
        "   circ = a moved point's distance from its moved centre less the kept radius, u*1000 m"
    );
    for (same, polar) in [(false, false), (false, true), (true, false), (true, true)] {
        for steps in [1usize, 10, 100, 1000] {
            let names = ["raw ", "today", "norm", "step", "read"];
            let mut len: [Vec<f64>; 5] = Default::default();
            let mut miss: [Vec<f64>; 5] = Default::default();
            let mut circ = vec![];
            let (mut squared, mut tot) = (0u32, 0u32);
            for _ in 0..400 {
                let d0 = r.unit();
                let (mut o, mut p) = (d0.get() * -500.0, d0.get() * 500.0);
                let mut c = Vec3::new(0.0, 0.0, 0.0) + r.unit().get() * 100.0;
                let mut e = c + r.unit().get() * 500.0;
                let r0 = (e - c).norm();
                let (mut v, mut td, mut t) = ([d0.get(); 5], d0, 1000.0);
                let mut m = r.turn();
                if polar {
                    m = stepped(m);
                }
                for k in 0..steps {
                    if k > 0 && !same {
                        m = r.turn();
                        if polar {
                            m = stepped(m);
                        }
                    }
                    (o, p, c, e) = (m * o, m * p, m * c, m * e);
                    v[0] = m * v[0];
                    let (x, f) = td.through_isometry(m);
                    (td, t) = (x, t * f);
                    squared += u32::from(f != 1.0);
                    tot += 1;
                    v[1] = td.get();
                    v[2] = (m * v[2]).normalize();
                    v[3] = step(m * v[3]);
                }
                // round 3: never made unit in storage, divided at the read
                v[4] = v[0].normalize();
                for k in 0..5 {
                    len[k].push(off(v[k]));
                    let end = if k == 1 { t } else { 1000.0 };
                    miss[k].push((o + v[k] * end - p).dot(v[k]) / (U * 1000.0));
                }
                circ.push(((e - c).norm() - r0) / (U * 1000.0));
            }
            println!(
                "-- {} turn, {} matrix, {steps} moves; today squares {:.3}% of images",
                if same { "one repeated" } else { "a fresh" },
                if polar {
                    "polar-stepped"
                } else {
                    "stored (keep)"
                },
                100.0 * f64::from(squared) / f64::from(tot)
            );
            for k in 0..5 {
                println!(
                    "   {}  length {}   along {}",
                    names[k],
                    q(len[k].clone()),
                    q(miss[k].clone())
                );
            }
            println!(
                "   circ                                                      {}",
                q(circ)
            );
        }
    }
}
