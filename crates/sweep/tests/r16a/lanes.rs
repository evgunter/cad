//! Review probe: the same outline and revolve shelled at `f64` and at
//! `Interval`, and a hole that one wall's own offset passes whole.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::test_support::fixture;
use geom_core::{Decide, Interval, Real as _, Point2, Tol, WorkAllowance};
use sweep::test_support::{extruded, sketch_at, try_revolved_about_y_at};
use test_utils::fuzz::Rng;
use topo::Body;

type Ring = Vec<((f64, f64), f64)>;
fn tol() -> Tol {
    Tol::witness()
}
fn lift<T: Decide>(r: &Ring) -> Vec<(Point2<T>, T)> {
    r.iter()
        .map(|&((x, y), b)| (Point2::new(fixture::<T>(x), fixture::<T>(y)), fixture::<T>(b)))
        .collect()
}
macro_rules! shelled { ($name:ident, $T:ty) => { fn $name(rings: &[Ring], revolve: bool, t: f64) -> String {
    type T = $T;
    let built = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| -> Option<Body<T>> {
        if revolve {
            try_revolved_about_y_at(lift::<T>(&rings[0]), sweep::Revolution::Full, tol()).ok()
        } else {
            let loops = rings.iter().map(|r| profile::test_support::bulge_loop(lift::<T>(r))).collect();
            Some(extruded(sketch_at(T::zero()), loops, fixture::<T>(2.0), tol()))
        }
    }));
    let Ok(Some(body)) = built else { return "no part".into() };
    let Ok(body) = topo::finish(topo::Built::of(body), tol()) else { return "no rest".into() };
    match topo::shell(&body, fixture::<T>(t), tol(), WorkAllowance::ONE) {
        Ok(_) => "SERVED".into(),
        Err(e) => {
            let s = format!("{e:?}");
            let w = |s: &str| s.chars().take_while(|c| c.is_alphanumeric()).collect::<String>();
            let inner = s.find("error: ").map(|i| w(&s[i + 7..])).unwrap_or_default();
            format!("{}/{inner}", w(&s))
        }
    }
} } }
shelled!(shelled_f64, f64);
shelled!(shelled_interval, Interval);
#[test]
fn r16a_lanes() {
    let env = |n: &str, d: u64| std::env::var(n).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (from, count) = (env("R16_FROM", 0), env("R16_COUNT", 5));
    std::panic::set_hook(Box::new(|_| {}));
    for seed in from..from + count {
        let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9).wrapping_add(29));
        let revolve = rng.below(2) == 0;
        let n = 3 + rng.below(4);
        let mut rings: Vec<Ring> = vec![];
        if revolve {
            let lo = rng.range(0.3, 1.2);
            let mut y = 0.0;
            let mut r = vec![((lo, 0.0), 0.0)];
            for i in 0..n {
                r.push(((lo + rng.range(0.4, 2.0), y), if i + 1 < n && rng.below(2) == 0 { rng.range(-0.5, 0.5) } else { 0.0 }));
                if i + 1 < n {
                    y += rng.range(0.3, 1.0);
                }
            }
            r.push(((lo, y), 0.0));
            rings.push(r);
        } else {
            for (c, lo, hi) in [((0.0, 0.0), 1.5, 3.0), ((0.2, 0.1), 0.2, 0.7)] {
                let phase = rng.unit();
                rings.push((0..n).map(|i| {
                    let a = (i as f64 + phase + rng.range(-0.3, 0.3)) / n as f64 * core::f64::consts::TAU;
                    let q = rng.range(lo, hi);
                    ((c.0 + q * a.cos(), c.1 + q * a.sin()), if rng.below(2) == 0 { rng.range(-0.4, 0.4) } else { 0.0 })
                }).collect());
            }
        }
        for _ in 0..2 {
            let t = rng.log_uniform(0.03, 0.5);
            println!("L {seed} {} t={t:.4} | {} | {}", if revolve { "revolved" } else { "prism" },
                shelled_f64(&rings, revolve, t), shelled_interval(&rings, revolve, t));
        }
    }
}
#[test]
fn r16a_hole_passed_whole() {
    let rect = |x0: f64, x1: f64, y0: f64, y1: f64| -> Ring { vec![((x0, y0), 0.0), ((x1, y0), 0.0), ((x1, y1), 0.0), ((x0, y1), 0.0)] };
    let loops = [rect(0.0, 3.0, 0.0, 2.0), rect(2.0, 2.5, 0.8, 1.2)].iter()
        .map(|r| profile::test_support::bulge_loop(lift::<f64>(r))).collect();
    let part = topo::finish(topo::Built::of(extruded(sketch_at(0.0), loops, 1.0, tol())), tol()).unwrap();
    let wall = part.faces().map(|(f, _)| f).find(|&f| matches!(part.face_surface(f),
        Ok(geom::Surface::Plane { frame, .. }) if frame.axis().x.abs() > 0.9 && (frame.origin().x - 3.0).abs() < 1e-9)).unwrap();
    for d in [0.2, 0.7, 1.5] {
        let mut b: Body<f64> = (*part).clone();
        let sense = b.get_face(wall).unwrap().sense;
        let r = topo::replace_face_offset(&mut b, wall, sense.signed(-d), tol(), WorkAllowance::ONE).map(|_| ());
        let rest = topo::finish(topo::Built::of(b), tol()).map(|_| ());
        println!("H wall in by {d}: {:.120} | at rest {:.200}", format!("{r:?}"), format!("{rest:?}"));
    }
}
