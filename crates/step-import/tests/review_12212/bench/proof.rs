//! Second review of PR 12212: the proof, its poses, its boundary, its cost.
use super::net::{Net, P, Rng, double_point, draw, hairpin, strip, uniform};
use geom::{NurbsSurface, Surface};
use geom_core::scalar_map::Included;
use geom_core::{Interval, Point3};
use std::sync::Arc;
use std::time::Instant;
use crate::SheetUnshown;

pub fn ask(n: &Net) -> (Result<(), SheetUnshown>, f64) {
    ask_at(n, 1e-9)
}
pub fn ask_at(n: &Net, zero: f64) -> (Result<(), SheetUnshown>, f64) {
    let s = Surface::Nurbs(Arc::new(n.surf().unwrap()));
    let t = Instant::now();
    let r = crate::review_one_sheet_at(&s, zero, 10.0 * zero);
    (r, t.elapsed().as_secs_f64())
}
fn var(k: &str, d: usize) -> usize {
    std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d)
}
fn map(n: &Net, f: impl Fn(P) -> P) -> Net {
    let mut n = n.clone();
    n.c.iter_mut().for_each(|p| *p = f(*p));
    n
}
pub fn swapped(n: &Net) -> Net {
    let at = |j: usize, i: usize| i * n.nv + j;
    let pick = |j: usize| (0..n.nu).map(move |i| (j, i));
    Net {
        pu: n.pv, pv: n.pu, ku: n.kv.clone(), kv: n.ku.clone(), nu: n.nv, nv: n.nu,
        c: (0..n.nv).flat_map(pick).map(|(j, i)| n.c[at(j, i)]).collect(),
        w: (0..n.nv).flat_map(pick).map(|(j, i)| n.w[at(j, i)]).collect(),
    }
}
pub fn reversed(n: &Net) -> Net {
    let mut m = n.clone();
    for i in 0..n.nu {
        for j in 0..n.nv {
            m.c[i * n.nv + j] = n.c[(n.nu - 1 - i) * n.nv + j];
            m.w[i * n.nv + j] = n.w[(n.nu - 1 - i) * n.nv + j];
        }
    }
    let k = *n.ku.last().unwrap();
    m.ku = n.ku.iter().rev().map(|x| k - x).collect();
    m
}
/// The knots stretched unevenly along u only where that keeps the surface: an affine map.
pub fn affine_knots(n: &Net, a: f64, b: f64) -> Net {
    let mut m = n.clone();
    m.ku.iter_mut().for_each(|x| *x = a + b * *x);
    m
}
/// The weights times a Moebius reparametrisation: w_ij * r^i for a Bezier in u (one span).
pub fn moebius(n: &Net, r: f64) -> Net {
    let mut m = n.clone();
    for i in 0..n.nu {
        for j in 0..n.nv {
            m.w[i * n.nv + j] *= r.powi(i as i32);
        }
    }
    m
}

/// Whatever is cleared, at the very edge of what is cleared: bisect a line of
/// nets from a cleared one to one that is not, and search the last cleared.
fn p_edge_of_clearing() {
    let (seed, n) = (var("SEED", 1), var("DRAWS", 60));
    let mut bad = 0;
    for kind in 0..5 {
        if std::env::var("KIND").is_ok_and(|k| k != kind.to_string()) { continue; }
        let mut r = Rng((seed * 7000 + kind) as u64);
        let (mut edges, mut near) = (0, f64::INFINITY);
        for k in 0..n {
            let (a, closed) = draw(&mut r, kind);
            // The same shape of net, moved.
            let mut b = a.clone();
            let amp = [0.3, 1.0, 3.0][r.n(3)];
            for p in &mut b.c { for x in p.iter_mut() { *x += amp * r.r(-1.0, 1.0); } }
            if closed[0] { for j in 0..a.nv { b.c[(a.nu - 1) * a.nv + j] = b.c[j]; } }
            if closed[1] { for i in 0..a.nu { b.c[i * a.nv + a.nv - 1] = b.c[i * a.nv]; } }
            let mix = |t: f64| {
                let mut m = a.clone();
                for (p, q) in m.c.iter_mut().zip(&b.c) { for x in 0..3 { p[x] += t * (q[x] - p[x]); } }
                m
            };
            let (ya, yb) = (ask(&a).0.is_ok(), ask(&b).0.is_ok());
            if ya == yb || ask(&a).1.max(ask(&b).1) > 0.15 { continue; }
            let (mut yes, mut no) = if ya { (0.0, 1.0) } else { (1.0, 0.0) };
            for _ in 0..16 {
                let m = 0.5 * (yes + no);
                if ask(&mix(m)).0.is_ok() { yes = m } else { no = m }
            }
            edges += 1;
            let (d, at) = double_point(&mix(yes), closed, 40, 0.01);
            near = near.min(d);
            if d < 1.1e-8 {
                bad += 1;
                eprintln!("BAD kind {kind} draw {k}: d={d:e} at {at:?} net {:?}", mix(yes));
            }
        }
        eprintln!("EDGE kind {kind}: {edges} edges, nearest cleared {near:e}");
    }
    assert_eq!(bad, 0);
}

fn shapes() -> Vec<(String, Net, bool)> {
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let round: [[f64; 2]; 9] = [[1., 0.], [1., 1.], [0., 1.], [-1., 1.], [-1., 0.], [-1., -1.], [0., -1.], [1., -1.], [1., 0.]];
    let ku = vec![0., 0., 0., 1., 1., 2., 2., 3., 3., 4., 4., 4.];
    let tube = |tip: f64, tall: f64| Net {
        pu: 2, pv: 1, ku: ku.clone(), kv: uniform(2, 1), nu: 9, nv: 2,
        c: round.iter().flat_map(|q| [[q[0], q[1], 0.], [tip * q[0], tip * q[1], tall]]).collect(),
        w: (0..18).map(|i| if (i / 2) % 2 == 1 { w } else { 1.0 }).collect(),
    };
    let torus = |r: f64| {
        let mut c = vec![]; let mut ws = vec![];
        for i in 0..9 { for j in 0..9 {
            let rr = 1.0 + r * round[j][0];
            c.push([rr * round[i][0], rr * round[i][1], r * round[j][1]]);
            ws.push([1.0, w][i % 2] * [1.0, w][j % 2]);
        } }
        Net { pu: 2, pv: 2, ku: ku.clone(), kv: ku.clone(), nu: 9, nv: 9, c, w: ws }
    };
    let bump = |n: usize, h: f64| {
        let mut r = Rng(5);
        let c = (0..n * n).map(|k| [(k / n) as f64, (k % n) as f64, r.r(-h, h)]).collect();
        Net { pu: 3, pv: 3, ku: uniform(n, 3), kv: uniform(n, 3), nu: n, nv: n, c, w: vec![1.0; n * n] }
    };
    vec![
        ("tube".into(), tube(1.0, 1.0), true),
        ("tube 100".into(), tube(1.0, 100.0), true),
        ("cone 0.01".into(), tube(0.01, 1.0), true),
        ("flat ring 0.5".into(), tube(0.5, 0.0), true),
        ("flat ring, sheared".into(), map(&tube(0.5, 0.0), |p| [p[0] + 3.0 * p[1], p[1], p[2]]), true),
        ("torus 0.3".into(), torus(0.3), true),
        ("torus 0.9".into(), torus(0.9), true),
        ("torus 0.99".into(), torus(0.99), true),
        ("torus 0.02".into(), torus(0.02), true),
        ("torus 1.0 horn".into(), torus(1.0), false),
        ("torus 1.2 spindle".into(), torus(1.2), false),
        ("hairpin 0.2".into(), hairpin(0.2, 0.06), true),
        ("hairpin 1e-3".into(), hairpin(1e-3, 0.06), true),
        ("hairpin -1e-3".into(), hairpin(-1e-3, 0.06), false),
        ("bumps 8".into(), bump(8, 0.3), true),
        ("bumps 8 steep".into(), bump(8, 3.0), true),
        ("sheared square".into(), map(&bump(8, 0.0), |p| [p[0] + 20.0 * p[1], p[1], p[2]]), true),
        ("thin 1e-4".into(), map(&bump(8, 0.0), |p| [p[0], 1e-4 * p[1], p[2]]), true),
    ]
}

/// One answer whatever the pose, the place, the size, the way round and the chart's scale.
fn p_the_answer_is_the_surfaces_own() {
    let mut bad = 0;
    for (name, n, want) in shapes() {
        let base = ask(&n);
        let mut say = |how: &str, m: Net, zero: f64| {
            let (r, t) = ask_at(&m, zero);
            if r.is_ok() != want || t > 1.0 {
                eprintln!("POSE {name}, {how}: {r:?} {t:.2}s, want {want}");
                if !want && r.is_ok() { bad += 1; }
            }
        };
        eprintln!("BASE {name}: {:?} {:.3}s want {want}", base.0, base.1);
        say("turned", n.clone().turned(), 1e-9);
        for d in [1e3, 1e6] {
            say(&format!("moved {d:e}"), map(&n.clone().turned(), |p| [p[0] + d, p[1] - d, p[2] + 0.3 * d]), 1e-9);
        }
        for k in [1e-3, 1e-2, 1e2, 1e3] {
            say(&format!("scaled {k:e}"), map(&n.clone().turned(), |p| p.map(|x| k * x)), 1e-9);
        }
        for z in [1e-6, 1.37e-12] { say(&format!("eps {z:e}"), n.clone().turned(), z); }
        say("swapped", swapped(&n), 1e-9);
        say("reversed", reversed(&n), 1e-9);
        for (a, b) in [(0.0, 1e-3), (0.0, 1e3), (1e3, 1.0), (-7.0, 0.1)] {
            say(&format!("knots {a}+{b}u"), affine_knots(&n, a, b), 1e-9);
        }
    }
    assert_eq!(bad, 0);
}

/// Moebius reparametrisations of a one-span patch: one surface, weights r^i.
fn p_unequal_weights() {
    for (name, want, row) in [
        ("arch", true, [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]),
        ("hairpin", true, [[0.0, 0.0], [0.2, 3.0], [0.3, 3.0], [0.1, 0.0]]),
        ("loop", false, [[0.0, 0.0], [2.0, 1.0], [-1.0, 1.0], [1.0, 0.0]]),
        ("teardrop", true, [[0.0, 0.0], [2.0, 1.0], [-2.0, 1.0], [0.0, 0.0]]),
    ] {
        for r in [1.0, 2.0, 10.0, 100.0, 1e3, 1e4, 1e6] {
            let (y, t) = ask(&moebius(&strip(&row, 3), r).turned());
            eprintln!("WEIGHTS {name} r={r:e}: {y:?} {t:.3}s want {want}");
            assert!(want || y.is_err());
        }
    }
}

/// Bands with a half twist, closed as control rows only when read backward, and doubly closed ones.
fn p_twists_and_seams() {
    let band = |n: usize, half_turns: f64, wide: f64| {
        let mut c = vec![];
        for i in 0..n {
            let a = std::f64::consts::TAU * i as f64 / (n - 1) as f64;
            let t = half_turns * a / 2.0;
            for s in [-wide, 0.0, wide] {
                let r = 1.0 + s * t.cos();
                c.push([r * a.cos(), r * a.sin(), s * t.sin()]);
            }
        }
        // Exact closure, straight or backward.
        for j in 0..3 {
            let k = if (half_turns as i32) % 2 == 0 { j } else { 2 - j };
            c[(n - 1) * 3 + j] = c[k];
        }
        Net { pu: 3, pv: 2, ku: uniform(n, 3), kv: uniform(3, 2), nu: n, nv: 3, c, w: vec![1.0; 3 * n] }
    };
    for h in 0..5 {
        for n in [17, 33] {
            let (r, t) = ask(&band(n, h as f64, 0.2).turned());
            eprintln!("TWIST {h} half turns, {n}: {r:?} {t:.3}s");
            assert!(h % 2 == 0 || r.is_err(), "a Moebius band is one place twice along its seam");
        }
    }
    // A corner of a sheet that comes back to touch / pass the opposite corner, by d.
    for d in [-1e-2, -1e-6, 0.0, 1e-9, 1e-8, 3e-8, 1e-6, 1e-2] {
        let mut n = strip(&[[0., 0.], [1., 0.], [1.5, 1.], [0.7, 2.], [-0.5, 1.2], [-0.4, 0.5], [0.0, d]], 2);
        // Skew the strip so that it meets at one corner alone.
        for i in 0..n.nu { n.c[2 * i][2] += 0.0; n.c[2 * i + 1][2] += 0.05 * (6 - i) as f64 / 6.0 - 0.1; }
        let (r, t) = ask(&n.clone().turned());
        let (dd, at) = double_point(&n, [false; 2], 60, 0.1);
        eprintln!("CORNER {d:e}: {r:?} {t:.3}s; search {dd:e} at {at:?}");
        assert!(r.is_err() || dd > 1e-8);
    }
}

/// Creases: a knot of multiplicity the degree, folded back by an angle.
fn p_creases() {
    for angle in [0.5f64, 0.1, 1e-2, 1e-3, 1e-5, 1e-7, 1e-9, 0.0] {
        // Out along x and back at `angle`: two lines, degree 1, and the same at degree 2 with a full knot.
        let far = [angle.cos(), angle.sin()];
        let one = strip(&[[0., 0.], [1., 0.], [1. - far[0], far[1]]], 1);
        let mut two = strip(&[[0., 0.], [0.5, 0.], [1., 0.], [1. - 0.5 * far[0], 0.5 * far[1]], [1. - far[0], far[1]]], 2);
        two.ku = vec![0., 0., 0., 0.5, 0.5, 1., 1., 1.];
        for (how, n) in [("degree 1", one), ("degree 2", two)] {
            let (r, t) = ask(&n.turned());
            eprintln!("CREASE {how}, folded to {angle:e}: {r:?} {t:.3}s");
            assert!(angle > 0.0 || r.is_err());
        }
    }
}

/// What a real wall costs.
fn p_cost() {
    let say = |name: String, n: Net| {
        let (r, t) = ask(&n.turned());
        eprintln!("COST {name}: {r:?} {t:.3}s");
    };
    for (name, n, _) in shapes() { say(name, n); }
    let grid = |nu: usize, nv: usize, pu: usize, pv: usize, f: &dyn Fn(f64, f64) -> P, wild: f64| {
        let mut r = Rng(11);
        let mut c = vec![];
        for i in 0..nu { for j in 0..nv { c.push(f(i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64)); } }
        Net { pu, pv, ku: uniform(nu, pu), kv: uniform(nv, pv), nu, nv, c,
              w: (0..nu * nv).map(|_| (wild * r.r(-1.0, 1.0)).exp()).collect() }
    };
    let snake = |amp: f64, waves: f64| move |u: f64, v: f64| [10.0 * u, amp * (waves * 6.283 * u).sin(), v];
    for spans in [10, 40, 100, 200] {
        for wild in [0.0, 0.5] {
            say(format!("snake, {spans} by 4, weights e^{wild}"), grid(spans, 4, 3, 3, &snake(1.0, 5.0), wild));
        }
    }
    for p in [3, 5, 7, 9] {
        say(format!("degree {p} by {p}"), grid(20, 12, p, p, &snake(0.5, 2.0), 0.0));
        say(format!("degree {p} by {p}, rational"), grid(20, 12, p, p, &snake(0.5, 2.0), 0.3));
    }
    for turns in [1.0, 3.0, 6.0, 12.0] {
        let coil = move |u: f64, v: f64| {
            let (a, b) = (6.28318530718 * turns * u, 6.28318530718 * v);
            let r = 1.0 + 0.1 * b.cos();
            [r * a.cos(), r * a.sin(), 0.4 * turns * u + 0.1 * b.sin()]
        };
        let mut n = grid(12 * turns as usize + 1, 9, 3, 3, &coil, 0.0);
        for i in 0..n.nu { n.c[i * 9 + 8] = n.c[i * 9]; }
        say(format!("coil of a round bar, {turns} turns"), n.clone());
        let quarter = grid(12 * turns as usize + 1, 5, 3, 2, &move |u, v| coil(u, 0.25 * v), 0.0);
        say(format!("coil, a quarter, {turns} turns"), quarter);
    }
    for turns in [2.0, 6.0, 12.0, 16.0, 24.0] {
        let roll = move |u: f64, v: f64| {
            let a = 6.28318530718 * turns * u;
            let r = 0.3 + 0.02 * a;
            [r * a.cos(), r * a.sin(), v]
        };
        say(format!("roll, {turns} turns"), grid(12 * turns as usize + 1, 2, 3, 1, &roll, 0.0));
    }
}

pub fn all(a: &str) {
    if "p_edge_of_clearing".contains(a) { eprintln!("== p_edge_of_clearing"); p_edge_of_clearing(); }
    if "p_the_answer_is_the_surfaces_own".contains(a) { eprintln!("== p_the_answer_is_the_surfaces_own"); p_the_answer_is_the_surfaces_own(); }
    if "p_unequal_weights".contains(a) { eprintln!("== p_unequal_weights"); p_unequal_weights(); }
    if "p_twists_and_seams".contains(a) { eprintln!("== p_twists_and_seams"); p_twists_and_seams(); }
    if "p_creases".contains(a) { eprintln!("== p_creases"); p_creases(); }
    if "p_cost".contains(a) { eprintln!("== p_cost"); p_cost(); }
}
