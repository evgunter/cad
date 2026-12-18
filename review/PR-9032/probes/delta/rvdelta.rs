#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::disallowed_methods)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs, dead_code, unused)]
mod j;
use j::*;
use geom_brep::chart_singularity::{Undecided, Unread};
use geom_brep::props::{LoopEdge, boundary_material_sign};
use geom_core::Vec3;

fn show(name: &str, lp: &[LoopEdge<f64>], words: bool) {
    let p = boundary_material_sign(&unit_sphere(), lp, band());
    let ps = format!("{p:?}");
    println!("{name}\n   props: {}", &ps[..ps.len().min(260)]);
    for l in &located(lp) {
        let s = format!("{:?}", l.lies);
        println!("   {:?}: {}", l.singularity, &s[..s.len().min(200)]);
        if words {
            if let Err(why) = &l.lies {
                if let Some(u) = Undecided::of(why) {
                    println!("      RECOURSE: {}", u.recourse(geom_brep::recourse::Reading::AtRest));
                }
            }
        }
    }
}

fn f<T: geom_core::Real>(x: f64) -> T { T::from_f64(x) }
fn pt<T: geom_core::Real>(v: V) -> geom_core::Point3<T> { geom_core::Point3::new(f(v.x), f(v.y), f(v.z)) }
fn vc<T: geom_core::Real>(v: V) -> Vec3<T> { Vec3::new(f(v.x), f(v.y), f(v.z)) }
fn sphere_t<T: geom_core::Real>() -> geom::Surface<T> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(pt(V::new(0.0, 0.0, 0.0)), vc(V::new(0.0, 0.0, 1.0)), vc(V::new(1.0, 0.0, 0.0))),
        radius: geom::Radius::fixture_at(1.0, geom_core::Tol::witness()),
    }
}
fn small_edge_t<T: geom_core::Real>(n: V, rho: f64, from: V, to: V, tags: (u32, u32)) -> LoopEdge<T> {
    use core::f64::consts::{PI, TAU};
    let centre = n * (1.0 - rho * rho).sqrt();
    let u = { let x = n.cross(V::new(0.3, -0.5, 0.8)); x / x.norm() };
    let ang = |x: V| { let w = x - centre; w.dot(n.cross(u)).atan2(w.dot(u)).rem_euclid(TAU) };
    let (af, at) = (ang(from), ang(to));
    let delta = (at - af).rem_euclid(TAU);
    let (t0, t1, fwd) = if delta < PI { (af, af + delta, true) } else { (at, at + (TAU - delta), false) };
    LoopEdge::hand_built(geom::Curve3::circle(pt(centre), vc(n), geom_core::Size::fixture(f(rho)), vc(u)), f(t0), f(t1), fwd, tags.0, tags.1)
}
fn cls<V: core::fmt::Debug>(r: &Result<V, geom_brep::props::PropsError>) -> String {
    match r {
        Ok(v) => format!("{v:?}"),
        Err(geom_brep::props::PropsError::Escalated { cause, .. }) => format!("esc:{:?}", cause.predicate),
        Err(geom_brep::props::PropsError::SphereLoop { what }) => format!("sl:{what}"),
        Err(e) => format!("{e:?}").chars().take(40).collect(),
    }
}
fn interval() {
    let esc = band().escalate();
    let mut rng = Lcg(0x1A7E);
    let (mut n, mut diff) = (0, 0);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for i in 0..1500 {
        let big = i % 3 == 0;
        let kc = if big { 1e5 * (1.0 + rng.next()) } else { 0.3 + 4.7 * rng.next() };
        let wide = |rng: &mut Lcg| if big { 0.5 + 10f64.powf(-9.0 + 3.0 * rng.next()) * 1e4 } else { 0.51 + 10f64.powf(-1.5 + 3.5 * rng.next()) };
        let (k1, k2) = (kc * wide(&mut rng), kc * wide(&mut rng));
        let same = rng.next() < 0.4;
        let d = V::new(0.6, 0.0, 0.8);
        let t = V::new(0.0, 1.0, 0.0);
        let g = d.cross(t);
        let (c, r1, r2) = (kc * esc, k1 * esc, k2 * esc);
        let (d1, d2) = ((r1 * r1 - c * c / 4.0).sqrt(), (r2 * r2 - c * c / 4.0).sqrt());
        let (n1, n2) = (rot(d, g, d1), rot(d, g, if same { d2 } else { -d2 }));
        let (p, q) = { let (x, y) = (d + g * (c / 2.0), d - g * (c / 2.0)); (x / x.norm(), y / y.norm()) };
        let a = cls(&boundary_material_sign(&sphere_t::<f64>(), &[small_edge_t::<f64>(n1, r1, p, q, (0, 1)), small_edge_t::<f64>(n2, r2, q, p, (1, 0))], band()));
        let b = cls(&boundary_material_sign(&sphere_t::<geom_core::Interval>(), &[small_edge_t::<geom_core::Interval>(n1, r1, p, q, (0, 1)), small_edge_t::<geom_core::Interval>(n2, r2, q, p, (1, 0))], band()));
        n += 1;
        *tally.entry(format!("{a} | {b}")).or_default() += 1;
        if a != b { diff += 1; if diff <= 8 { println!("DIFF c{kc:.3} r{k1:.3} r{k2:.3} same{same}: f64 {a}  Interval {b}"); } }
    }
    println!("{n} lenses, {diff} differ");
    for (k, v) in tally { println!("  {v:5}  {k}"); }
}

fn horn(k: f64, b2: f64, twist: f64) -> Vec<LoopEdge<f64>> {
    let esc = band().escalate();
    let mut rng = Lcg(0x9193);
    let v = V::new(0.6, 0.0, 0.8);
    let t = V::new(0.0, 1.0, 0.0);
    let side = t.cross(v);
    let b1 = 0.5_f64;
    let n1 = side * b1.cos() + v * b1.sin();
    let n2 = rot(side * b2.cos() + v * b2.sin(), v, twist);
    let ends = |th: f64| {
        (rot(v, n1, th / (1.0 - v.dot(n1).powi(2)).sqrt()), rot(v, n2, th / (1.0 - v.dot(n2).powi(2)).sqrt()))
    };
    let (mut lo, mut hi) = (0.0_f64, 0.5_f64);
    for _ in 0..200 {
        let m = 0.5 * (lo + hi);
        let (a, b) = ends(m);
        if (a - b).norm() < k * esc { lo = m; } else { hi = m; }
    }
    let (a, b) = ends(0.5 * (lo + hi));
    vec![
        edge(n1, v, a, false, (0, 1), &mut rng),
        edge(normal(a, b, 0.1), a, b, false, (1, 2), &mut rng),
        edge(-n2, b, v, false, (2, 0), &mut rng),
    ]
}

fn main() {
    let which = std::env::args().nth(1).unwrap_or_default();
    let esc = band().escalate();
    if which == "interval" { interval(); }
    if which == "zhorn" {
        for k in [0.01, 0.03, 0.05, 0.09, 0.11, 0.3, 0.9, 1.5, 3.0] {
            show(&format!("horn closing edge {k} esc"), &horn(k, 0.7, 0.0), false);
        }
    }
    if which == "beside" {
        for over in [0.5, 0.3, 0.05] {
            let mut rng = Lcg(0x4242);
            let v = V::new(0.6, 0.0, 0.8);
            let t = V::new(0.0, 1.0, 0.0);
            let up = t.cross(v);
            let along = |ang: f64| rot(v, up, -ang);
            let x = along(0.2);
            let w = along(0.2 - over * esc);
            let y = { let p = along(0.2 - 0.5 * over * esc) + up * 0.15; p / p.norm() };
            let g = normal(v, x, 0.0);
            let lp = vec![
                edge(-g, x, v, false, (3, 0), &mut rng),
                edge(g, v, w, false, (0, 1), &mut rng),
                edge(normal(w, y, 0.0), w, y, false, (1, 2), &mut rng),
                edge(normal(y, x, 0.0), y, x, false, (2, 3), &mut rng),
            ];
            show(&format!("BESIDE: one circle run back, stopping {over} esc short"), &lp, true);
        }
    }
    if which == "words" {
        // exact tangent: the lane's ball with two touching flats
        let mut rng = Lcg(0x9194);
        let u = V::new(1.0, 0.0, 0.0);
        let w = V::new(0.0, -1.0, 0.0);
        let n1 = u * 0.3_f64.cos() + w * 0.3_f64.sin();
        let n2 = u * 0.9_f64.cos() - w * 0.9_f64.sin();
        show("EXACT TANGENT (two touching flats)", &[edge(-n1, u, u, true, (0, 0), &mut rng), edge(-n2, u, u, true, (0, 0), &mut rng)], true);
        // near tangent, turn lever in the zero band: big horn (3 arcs), twist small
        for tw in [0.03, 0.5, 3.0] {
            // arcs 0.3 and 0.03 rad; twist chosen so turn*0.03 = tw*esc
            let mut rng = Lcg(0x9192);
            let v = V::new(0.6, 0.0, 0.8);
            let t = V::new(0.0, 1.0, 0.0);
            let side = t.cross(v);
            let (b1, b2) = (0.5_f64, 0.9_f64);
            let n1 = side * b1.cos() + v * b1.sin();
            let n2 = rot(side * b2.cos() + v * b2.sin(), v, tw * esc / 0.03);
            let a = rot(v, n1, 0.3 / (1.0 - v.dot(n1).powi(2)).sqrt());
            let b = rot(v, n2, 0.03 / (1.0 - v.dot(n2).powi(2)).sqrt());
            let lp = vec![edge(n1, v, a, false, (0, 1), &mut rng), edge(normal(a, b, 0.0), a, b, false, (1, 2), &mut rng), edge(-n2, b, v, false, (2, 0), &mut rng)];
            show(&format!("NEAR TANGENT horn, turn lever {tw} esc"), &lp, true);
        }
        // slivers: great-circle lens of width k esc
        for k in [0.0, 0.05, 0.5] {
            let mut rng = Lcg(0x77);
            let p = V::new(0.6, 0.0, 0.8);
            let q = V::new(0.6, 0.3, 0.74161984871);
            let q = q / q.norm();
            let half = (p.dot(q)).acos() / 2.0;
            let psi = if k == 0.0 { 0.0 } else { 0.5 * k * esc / (1.0 - half.cos()) };
            let lp = vec![edge(normal(p, q, psi), p, q, false, (0, 1), &mut rng), edge(normal(q, p, psi), q, p, false, (1, 0), &mut rng)];
            show(&format!("SLIVER lens width {k} esc"), &lp, true);
        }
    }
}
