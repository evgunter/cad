//! Width an enclosure caller pays if `UnitVec3::checked` normalizes: the
//! widest component of a computed direction kept as computed, over its
//! length (`squared`), and through `Real::enclose_unit`. In units of
//! roundoff `u` for point operands, as a ratio to `kept` for wide ones.
use geom_core::{Bounds, Interval, Real, UnitVec3, Vec3};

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
    fn vec(&mut self) -> [f64; 3] {
        loop {
            let v = [(); 3].map(|()| self.f() * 2.0 - 1.0);
            let n = v.iter().map(|x| x * x).sum::<f64>();
            if n > 0.01 && n < 1.0 {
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

fn main() {
    let mut r = Rng(7);
    println!(
        "direction, operand half-width: kept | over length | enclose_unit (median/worst of widest component, u); median ratio"
    );
    for pad in [0.0, 1e-12, 1e-6, 1e-3] {
        for kind in ["ruling a·c + (u·c' + v·s')·s", "cross a × u", "axis a/|a|"] {
            let (mut k, mut s, mut e, mut q) = (vec![], vec![], vec![], vec![]);
            for _ in 0..50_000 {
                let (a0, w0) = (r.vec(), r.vec());
                let lift = |v: [f64; 3]| {
                    Vec3::new(I::from_f64(v[0]), I::from_f64(v[1]), I::from_f64(v[2]))
                };
                let a = lift(a0).normalize();
                let w = lift(w0);
                let mut u = (w - a * w.dot(a)).normalize();
                let mut a = a;
                if pad > 0.0 {
                    let p = I::from_bounds(-pad, pad);
                    let p = Vec3::new(p, p, p);
                    a = a + p;
                    u = u + p;
                }
                let ang = |x: f64| I::from_f64(x).sin_cos();
                let ((sa, ca), (sp, cp)) = (ang(r.f() * 1.5), ang(r.f() * 6.2));
                let d = match kind.as_bytes()[0] {
                    b'r' => a * ca + (u * cp + a.cross(u) * sp) * sa,
                    b'c' => a.cross(u),
                    _ => a,
                };
                let sq = UnitVec3::squared(d).get();
                let en = I::enclose_unit([d.x, d.y, d.z]).unwrap();
                let (x, y) = (widest(d), widest(sq));
                k.push(x / U);
                s.push(y / U);
                e.push(widest(Vec3::new(en[0], en[1], en[2])) / U);
                q.push(y / x);
            }
            let (k, s, e, q) = (med(k), med(s), med(e), med(q));
            println!(
                "{kind:30} {pad:7.0e}: {:.3e}/{:.3e} | {:.3e}/{:.3e} | {:.3e}/{:.3e} | x{:.2} (worst x{:.2})",
                k.0, k.1, s.0, s.1, e.0, e.1, q.0, q.1
            );
        }
    }
}
