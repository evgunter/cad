//! Boxes under a spline cap, sides, floor and cap moved together. The corners'
//! places and the volume are read off the cap's own net: no Boolean.
mod common {
    #[path = "@W@/crates/sweep/tests/common/approx.rs"]
    pub mod approx;
}
use common::approx::{band, box_with_spline_cap, plain};
use geom::{NurbsSurface, Surface};
use geom_core::{Point3, Tol, spline::KnotVector};
use std::panic::{AssertUnwindSafe, catch_unwind};
struct R(u64);
impl R { fn u(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 } fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() } }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let tol = Tol::witness();
    for seed in a[0]..a[1] {
        let mut r = R(seed.wrapping_mul(15485863).wrapping_add(3));
        let deg = 2 + (r.u() * 2.0) as usize;
        let spans = 1 + (r.u() * 3.0) as usize;
        let bump = [0.0, 0.01, 0.05, 0.15][(seed % 4) as usize];
        let knots: Vec<f64> = [vec![0.0; deg + 1], (1..spans).map(|i| i as f64 / spans as f64).collect(), vec![1.0; deg + 1]].concat();
        let n = knots.len() - deg - 1;
        let grev: Vec<f64> = (0..n).map(|i| 2.0 * knots[i + 1..=i + deg].iter().sum::<f64>() / deg as f64).collect();
        let kv = KnotVector::clamped(knots, deg).unwrap();
        let mut net = Vec::new();
        for (i, x) in grev.iter().enumerate() { for (j, y) in grev.iter().enumerate() {
            let inner = i > 0 && j > 0 && i + 1 < n && j + 1 < n;
            net.push(Point3::new(*x, *y, if inner { 1.0 + bump * r.r(-1.0, 1.0) } else { 1.0 }));
        } }
        let cap = Surface::Nurbs(std::sync::Arc::new(NurbsSurface::new(kv.clone(), kv, net, vec![1.0; n * n]).unwrap()));
        let made = catch_unwind(AssertUnwindSafe(|| box_with_spline_cap(plain(cap.clone()))));
        let Ok((body, top)) = made else { println!("C {seed} | NOBODY"); continue };
        for k in 0..8 {
            // 0..3 two neighbouring sides, 3..5 all four, 5.. all four, the floor and the cap
            let t = |r: &mut R| r.r(0.02, 0.45);
            let same = r.r(0.05, 0.2);
            let mut d = [0.0; 6];
            match k { 0..=2 => { d[0] = t(&mut r); d[2] = t(&mut r) } 3 | 4 => for x in &mut d[..4] { *x = t(&mut r) }, 5 => d = [same; 6], 6 => { d = [same; 6]; d[5] = 0.0 } _ => { for x in &mut d[..5] { *x = t(&mut r) } } }
            // out as well as in, on the sides of the second pose
            if k == 1 { d[0] = -d[0] * 0.2 }
            let side = |f: topo::FaceKey| -> usize {
                if f == top { return 5 }
                let Ok(Surface::Plane { frame, .. }) = body.face_surface(f) else { panic!("a plane") };
                let (o, a) = (frame.origin(), frame.axis());
                if a.x.abs() > 0.9 { if o.x < 1.0 { 0 } else { 1 } } else if a.y.abs() > 0.9 { if o.y < 1.0 { 2 } else { 3 } } else { 4 }
            };
            let moves: Vec<_> = body.faces().map(|(f, face)| topo::ChartMove { faces: vec![f], distance: face.sense.signed(-d[side(f)]) }).collect();
            let mut b = body.clone();
            let got = catch_unwind(AssertUnwindSafe(|| topo::offset_surfaces_together(&mut b, &moves, band(), tol, geom_core::WorkAllowance::ONE).map(|_| ())));
            let tag = format!("C {seed}.{k} deg={deg} spans={spans} bump={bump} d={d:.4?}");
            match got {
                Err(_) => println!("{tag} | PANIC"),
                Ok(Err(e)) => println!("{tag} | REFUSED {}", format!("{e:?}").chars().take(500).collect::<String>().replace('\n', " ")),
                Ok(Ok(())) => {
                    let xs = [d[0], 2.0 - d[1]]; let ys = [d[2], 2.0 - d[3]];
                    let far = |x: f64, y: f64, z: f64| b.vertices().map(|(_, v)| (*b.get_point(v.point).unwrap() - Point3::new(x, y, z)).norm()).fold(9e9, f64::min);
                    let mut worst: f64 = 0.0;
                    for x in xs { for y in ys {
                        worst = worst.max(far(x, y, d[4]));
                        if d[5] == 0.0 { worst = worst.max(far(x, y, cap.eval(0.5 * x, 0.5 * y).z)) }
                    } }
                    let fin = catch_unwind(AssertUnwindSafe(|| topo::test_support::finished("moved", b.clone(), tol)));
                    println!("{tag} | {} far {worst:.1e} V{} finish {}", if worst < 1e-8 && b.vertices().count() == 8 { "OK" } else { "WRONG" }, b.vertices().count(), if fin.is_ok() { "ok" } else { "REFUSED" });
                }
            }
        }
    }
}
