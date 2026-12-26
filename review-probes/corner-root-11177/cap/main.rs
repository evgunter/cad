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
    if a.len() > 2 { return lofts(a[0], a[1], tol) }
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

/// An uncut loft end: the end cap at z = 1 and a flat side x = c move in, the
/// spline wall between them held and ending at both the wall's own z end and
/// the cap. The oracle is the direct cut.
fn lofts(lo: u64, hi: u64, tol: Tol) {
    use geom_core::Point2;
    use profile::{ProfileLoop, RawLoop, SketchPlane};
    use topo::test_support::finished;
    type B = topo::AtRestBody<f64>;
    let short = |e: String| e.chars().take(420).collect::<String>().replace('\n', " ");
    for seed in lo..hi {
        let mut r = R(seed.wrapping_mul(32452843).wrapping_add(7));
        let zs = [-1.0, -0.5, 0.0, 0.5, 1.0];
        let ws: Vec<f64> = zs.iter().map(|_| r.r(0.85, 1.3)).collect();
        let deg = 2 + (seed % 2) as usize;
        let loops: Vec<_> = ws.iter().map(|&w| vec![ProfileLoop::polygon([(-1.0, -1.0), (1.0, -1.0), (1.0, w), (-1.0, w)].map(|(x, y)| Point2::new(x, y)))]).collect();
        let places: Vec<_> = zs.iter().map(|&z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z))).collect();
        let whole = catch_unwind(AssertUnwindSafe(|| finished("loft", sweep::test_support::loft_body_construction::<f64>(&loops, &places, &sweep::LoftMatch::InOrder, deg, tol).unwrap().body, tol)));
        let Ok(whole) = whole else { println!("L {seed} | NOLOFT"); continue };
        let cut = |c: f64, z1: f64| -> Result<B, String> {
            catch_unwind(AssertUnwindSafe(|| {
                let ps = [(-3.0, -3.0), (c, -3.0), (c, 3.0), (-3.0, 3.0)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
                let tool = finished("tool", sweep::test_support::prism_on(SketchPlane::xy_at(Point3::new(0.0, 0.0, -2.0)), ps, 2.0 + z1, tol), tol);
                let g = topo::intersect(&whole, &tool, tol).map_err(|e| short(format!("{e:?}")))?;
                Ok(finished("cut", (*g.body().ok_or("empty".to_string())?.body).clone(), tol))
            })).unwrap_or_else(|_| Err("PANIC".into()))
        };
        let c = r.r(-0.2, 0.7);
        let body = match cut(c, 2.0) { Ok(b) => b, Err(e) => { println!("L {seed} | NOBODY {e}"); continue } };
        for k in 0..4 {
            let (d, e) = (r.r(0.02, 0.5), r.r(0.02, 0.6));
            let tag = format!("L {seed}.{k} deg={deg} w={ws:.3?} c={c:.4} d={d:.4} e={e:.4}");
            let moves: Vec<_> = body.faces().map(|(f, face)| {
                let by = match body.face_surface(f) { Ok(Surface::Plane { frame, .. }) => { let (o, n) = (frame.origin(), frame.axis()); if n.x.abs() > 0.99 && (o.x - c).abs() < 1e-9 { d } else if n.z.abs() > 0.99 && (o.z - 1.0).abs() < 1e-9 { e } else { 0.0 } } _ => 0.0 };
                topo::ChartMove { faces: vec![f], distance: face.sense.signed(-by) }
            }).collect();
            let hit = moves.iter().filter(|m| m.distance != 0.0).count();
            let mut b = (*body).clone();
            let got = catch_unwind(AssertUnwindSafe(|| topo::offset_surfaces_together(&mut b, &moves, band(), tol, geom_core::WorkAllowance::ONE).map(|_| ()).map_err(|e| short(format!("{e:?}")))));
            match got {
                Err(_) => println!("{tag} | PANIC"),
                Ok(Err(e)) => println!("{tag} | REFUSED {e}"),
                Ok(Ok(())) => {
                    let Ok(b) = catch_unwind(AssertUnwindSafe(|| finished("moved", b.clone(), tol))) else { println!("{tag} | INVALID"); continue };
                    let want = match cut(c - d, 1.0 - e) { Ok(w) => w, Err(e) => { println!("{tag} | NODIRECT {e}"); continue } };
                    let vol = |b: &B| topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure.volume;
                    let far = want.vertex_points().map(|(_, p)| b.vertex_points().map(|(_, q)| (p - q).norm()).fold(9e9, f64::min)).fold(0.0, f64::max);
                    let same = b.vertices().count() == want.vertices().count() && b.faces().count() == want.faces().count();
                    let dv = (vol(&b) - vol(&want)).abs();
                    println!("{tag} | {} moved {hit} far {far:.1e} dv {dv:.1e} finish ok", if same && far < 1e-7 && dv < 1e-7 { "OK" } else { "WRONG" });
                }
            }
        }
    }
}
