use geom_core::{Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, SymRetry, SymRules, Tol, Vec3, test_support::fixture};
use topo::test_support::{finished, mapped_cube, split_plane};
type S = Sym<Interval>;
struct R(u64);
impl R { fn u(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 }
 fn d(&mut self, a: f64, b: f64, q: f64) -> f64 { ((a + (b - a) * self.u()) * q).round() / q } }
fn split<T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>> + Decide + geom_core::Bounds>(o: Vec3<f64>, e: [Vec3<f64>; 3], p: Vec3<f64>, n: Vec3<f64>, t: T, mode: u8) -> Result<(), String> {
    let tol = Tol::witness();
    geom_brep::lab::MODE.with(|m| m.set(mode));
    let f = fixture::<T>;
    let up = |p: Vec3<f64>| Point3::new(f(p.x), f(p.y), f(p.z));
    let b = finished("b", mapped_cube::<T>(|a, b, c| up(o + e[0] * a + e[1] * b + e[2] * c), tol), tol);
    let nn = Vec3::new(f(n.x), f(n.y), f(n.z));
    let r = topo::split(&b, &split_plane(up(p) + Vec3::new(f(0.0), f(0.0), t), nn, tol), tol);
    let _ = geom_brep::lab::take();
    r.map(drop).map_err(|e| e.to_string())
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect();
    let which: u64 = a[2].parse().unwrap();
    let start = std::time::Instant::now();
    let v = Vec3::new;
    let mut ok = 0; let (mut n0, mut lost, mut won) = (0, 0, 0);
    let mut seed = which;
    while start.elapsed().as_secs() < 50 {
        seed += 4;
        let mut r = R(seed * 977);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if a[1] != "box" {
            // a brick of decimal edges, leaned both ways, cut at a shallow slope through its top
            let e = [v(r.d(0.5, 10.0, 10.0), r.d(-1.0, 1.0, 10.0), r.d(-1.0, 1.0, 10.0)), v(r.d(-1.0, 1.0, 10.0), r.d(0.5, 3.0, 10.0), r.d(-0.5, 0.5, 10.0)), v(0.0, 0.0, r.d(0.5, 9.0, 10.0))];
            let o = v(r.d(-40.0, 40.0, 10.0), r.d(-40.0, 40.0, 10.0), 0.0);
            let up = e[0].cross(e[1]).normalize();
            let slope = [0.3, 0.1, 3e-2, 1e-2, 3e-3, 1e-3, 3e-4, 1e-4, 3e-5, 1e-5][(r.u() * 10.0) as usize];
            let n = up + e[0].normalize() * slope;
            let p = o + e[2] + e[0] * 0.3 + e[1] * 0.3;
            if a[1] == "sympoint" || a[1] == "symbox" {
                let half = if a[1] == "symbox" { [1e-4, 1e-6][(r.u() * 2.0) as usize] } else { 0.0 };
                let go = |mode| geom_core::sym::with_session_retry(SymBudget { max_terms: 4096, max_degree: 128 }, SymRules::shipped(), SymRetry::kept_atom(), || split::<S>(o, e, p, n, if half > 0.0 { Sym::param_over(ParamSymbol::new(9), Interval::from_bounds(-half, half), -half, half) } else { fixture(0.0) }, mode)).0;
                let (h, c) = (go(0), go(1));
                n0 += 1; ok += i32::from(c.is_ok());
                if h.is_err() && c.is_ok() { lost += 1; if lost < 3 { println!("{} lost slope {slope:e} half {half:e} o {o:?} e {e:?}: {}", a[1], h.unwrap_err().chars().take(260).collect::<String>()); } } else if h.is_ok() && c.is_err() { won += 1; }
                return;
            }
            let (w, h, c) = (split::<f64>(o, e, p, n, 0.0, 0), split::<Interval>(o, e, p, n, fixture(0.0), 0), split::<Interval>(o, e, p, n, fixture(0.0), 1));
            if w.is_ok() { println!("S {slope:e} {}", u8::from(h.is_err() && c.is_ok())); n0 += 1; if h.is_err() && c.is_ok() { lost += 1; if lost < 3 { println!("point lost slope {slope:e} o {o:?} e {e:?}: {}", h.unwrap_err().chars().take(260).collect::<String>()); } } else if h.is_ok() && c.is_err() { won += 1; } }
        } else {
            let e = [v(r.d(0.1, 2.0, 100.0), r.d(-0.5, 0.5, 100.0), 0.0), v(r.d(-0.5, 0.5, 100.0), r.d(0.1, 2.0, 100.0), r.d(-0.3, 0.3, 100.0)), v(r.d(-0.3, 0.3, 100.0), 0.0, 1.0)];
            let n = v(r.d(-0.4, 0.4, 100.0), r.d(-0.4, 0.4, 100.0), 1.0);
            let p = (e[0] + e[1] + e[2]) * 0.5;
            let half = 1e-4;
            let go = |mode| geom_core::sym::with_session_retry(SymBudget { max_terms: 4096, max_degree: 128 }, SymRules::shipped(), SymRetry::kept_atom(), || split::<S>(v(0.0, 0.0, 0.0), e, p, n, Sym::param_over(ParamSymbol::new(9), Interval::from_bounds(-half, half), -half, half), mode)).0;
            let (h, c) = (go(0), go(1));
            n0 += 1;
            if h.is_err() && c.is_ok() { lost += 1; if lost < 3 { println!("box lost e {e:?} n {n:?}: {}", h.unwrap_err().chars().take(300).collect::<String>()); } } else if h.is_ok() && c.is_err() { won += 1; }
        } }));
    }
    println!("{} ran {n0} chords-ok {ok} lost {lost} won {won}", a[1]);
}
