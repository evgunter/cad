//! Round 4: why round 3's two read costs differ. One harness, one line read
//! at many `t` and many lines read once, over three reads: the stored unit,
//! plain `v/|v|`, and the kernel's `Vec3::normalize` (whose prescale first
//! asks whether the length is in range).
use geom_core::Vec3;
use std::hint::black_box;
use std::time::Instant;
type V = Vec3<f64>;
#[inline(never)]
fn unit(o: &V, d: &V, t: f64) -> V {
    *o + *d * t
}
#[inline(never)]
fn plain(o: &V, d: &V, t: f64) -> V {
    *o + *d / d.norm() * t
}
#[inline(never)]
fn scaled(o: &V, d: &V, t: f64) -> V {
    *o + *d * (t / d.norm())
}
#[inline(never)]
fn kernel(o: &V, d: &V, t: f64) -> V {
    *o + d.normalize() * t
}
#[inline(never)]
fn by_hand(o: &V, d: &V, t: f64) -> V {
    let n = f64::sqrt(d.x * d.x + d.y * d.y + d.z * d.z);
    let u = V::new(d.x / n, d.y / n, d.z / n);
    V::new(o.x + u.x * t, o.y + u.y * t, o.z + u.z * t)
}
fn best(n: usize, mut f: impl FnMut(usize) -> f64) -> f64 {
    (0..7)
        .map(|_| {
            let s = Instant::now();
            let mut a = 0.0;
            for i in 0..n {
                a += f(i);
            }
            black_box(a);
            s.elapsed().as_secs_f64() * 1e9 / n as f64
        })
        .fold(f64::INFINITY, f64::min)
}
fn main() {
    let ds: Vec<V> = (0..1024)
        .map(|i| {
            let a = i as f64 * 0.37;
            V::new(a.cos() * 0.6, a.sin() * 0.6, 0.8)
        })
        .collect();
    let o = V::new(1.0, 2.0, 3.0);
    let n = 5_000_000;
    println!("ns a call:                     many lines | one line, chained t");
    for (name, f) in [
        ("stored unit", unit as fn(&V, &V, f64) -> V),
        ("plain v/|v|, 3 divisions", plain),
        ("the same, by hand", by_hand),
        ("plain, t/|v|, 1 division", scaled),
        ("kernel normalize (prescale)", kernel),
    ] {
        let a = best(n, |i| {
            let p = f(&o, black_box(&ds[i & 1023]), i as f64 * 1e-6);
            p.x + p.y + p.z
        });
        let mut t = 0.5;
        let b = best(n, |_| {
            let p = f(&o, black_box(&ds[7]), t);
            t = (p.x + p.y + p.z) * 1e-3;
            t
        });
        println!("{name:30} {a:6.2}     | {b:6.2}");
    }
}
