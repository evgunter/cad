//! Reviewer's containment battery: `topo::point_in_solid` on bodies built
//! through public doors, turned so the first schedule ray (+x) is generic
//! to the caps and shallow to a wall by construction, at the origin and
//! near the box's corner. Truth: the CSG signed distance in the local frame.
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use std::f64::consts::TAU;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn range(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.next() }
    fn unit(&mut self) -> Vec3<f64> { loop { let v = Vec3::new(self.range(-1.0, 1.0), self.range(-1.0, 1.0), self.range(-1.0, 1.0)); let n = v.norm(); if n > 0.2 && n < 1.0 { return v * (1.0 / n); } } }
}
#[derive(Clone, Copy)]
enum Prim { Cyl { r: f64, h: f64 }, Ball { r: f64, c: Vec3<f64> }, Brick { lo: Vec3<f64>, hi: Vec3<f64> } }
fn sd(p: Prim, x: Vec3<f64>) -> f64 {
    match p {
        Prim::Cyl { r, h } => { let a = (x.x * x.x + x.y * x.y).sqrt() - r; let b = (x.z - h / 2.0).abs() - h / 2.0; if a > 0.0 && b > 0.0 { (a * a + b * b).sqrt() } else { a.max(b) } }
        Prim::Ball { r, c } => (x - c).norm() - r,
        Prim::Brick { lo, hi } => { let d = [lo.x - x.x, x.x - hi.x, lo.y - x.y, x.y - hi.y, lo.z - x.z, x.z - hi.z]; d.iter().cloned().fold(f64::MIN, f64::max) }
    }
}
#[derive(Clone, Copy)]
enum Csg { One(Prim), Union(Prim, Prim), Minus(Prim, Prim) }
fn csg(c: Csg, x: Vec3<f64>) -> f64 {
    match c { Csg::One(a) => sd(a, x), Csg::Union(a, b) => sd(a, x).min(sd(b, x)), Csg::Minus(a, b) => sd(a, x).max(-sd(b, x)) }
}
fn prim_body(p: Prim, tol: Tol) -> topo::Body<f64> {
    match p {
        Prim::Cyl { r, h } => sweep::test_support::extruded(
            profile::SketchPlane::<f64>::xy(),
            vec![profile::RawLoop::new([(Point2::new(r, 0.0), profile::Segment::Arc(geom_core::Arc2 { centre: Point2::new(0.0, 0.0), radius: r, sweep: TAU }))])],
            h, tol),
        Prim::Ball { r, c } => sweep::test_support::ball_poled_z(r, c, tol),
        Prim::Brick { lo, hi } => sweep::test_support::brick((lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z), tol),
    }
}
fn first_word(s: &str) -> String { s.split(|c: char| !(c.is_alphanumeric() || c == '_')).find(|w| !w.is_empty()).unwrap_or("").to_owned() }
fn main() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let band = Band::linear(tol).unwrap();
    let reps: usize = std::env::var("RV_REPS").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
    let only = std::env::var("RV_ONLY").unwrap_or_default();
    let cyl = Prim::Cyl { r: 1.0, h: 2.0 };
    let v = Vec3::new;
    let bodies: Vec<(&str, Csg)> = vec![
        ("cyl", Csg::One(cyl)),
        ("cylS", Csg::One(Prim::Cyl { r: 0.01, h: 0.02 })),
        ("cylL", Csg::One(Prim::Cyl { r: 30.0, h: 2.0 })),
        ("ball", Csg::One(Prim::Ball { r: 1.0, c: v(0.0, 0.0, 0.0) })),
        ("drilled", Csg::Minus(Prim::Brick { lo: v(-2.0, -2.0, 0.5), hi: v(2.0, 2.0, 1.5) }, cyl)),
        ("thinwall", Csg::Minus(Prim::Brick { lo: v(-1.0001, -2.0, 0.5), hi: v(2.0, 2.0, 1.5) }, cyl)),
        ("cup", Csg::Union(cyl, Prim::Ball { r: 0.6, c: v(1.0, 0.0, 1.0) })),
        ("bite", Csg::Minus(cyl, Prim::Ball { r: 0.6, c: v(1.0, 0.0, 1.0) })),
        ("cup2", Csg::Union(cyl, Prim::Ball { r: 0.5, c: v(0.9, 0.1, 1.1) })),
        ("bite2", Csg::Minus(cyl, Prim::Ball { r: 0.5, c: v(0.9, 0.1, 1.1) })),
        ("post", Csg::Union(cyl, Prim::Brick { lo: v(0.5, -0.3, 0.7), hi: v(1.5, 0.3, 1.3) })),
        ("slot", Csg::Minus(cyl, Prim::Brick { lo: v(0.5, -0.3, 0.7), hi: v(1.5, 0.3, 1.3) })),
        ("thinpost", Csg::Union(cyl, Prim::Brick { lo: v(0.99999, -0.3, 0.7), hi: v(1.5, 0.3, 1.3) })),
    ];
    let turns = [("turned", Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), v(0.3, 0.5, 0.8), 0.7)), ("square", Affine3::identity())];
    let places = [("origin", v(0.0, 0.0, 0.0)), ("mid", v(600.0, -550.0, 500.0)), ("corner", v(950.0, -940.0, 930.0))];
    for (bname, shape) in &bodies {
        if !only.is_empty() && !only.split(',').any(|o| o == *bname) { continue; }
        for (tname, turn) in turns {
            for (place, at) in places {
                let build = std::panic::catch_unwind(|| {
                    let moved = |p: Prim| -> Result<topo::Body<f64>, String> {
                        let b = prim_body(p, tol);
                        let b = topo::transform_rigid(&b, &geom_core::test_support::rigid(&turn, tol)).map_err(|e| format!("{e:?}"))?;
                        topo::transform_rigid(&b, &geom_core::test_support::rigid(&Affine3::translation(at), tol)).map_err(|e| format!("{e:?}"))
                    };
                    match *shape {
                        Csg::One(p) => moved(p),
                        Csg::Union(a, b) | Csg::Minus(a, b) => {
                            let (x, y) = (sweep::test_support::at_rest(&moved(a)?, tol), sweep::test_support::at_rest(&moved(b)?, tol));
                            let out = if matches!(shape, Csg::Union(..)) { topo::union(&x, &y, tol) } else { topo::subtract(&x, &y, tol) };
                            match out {
                                Ok(topo::BooleanResult::Body(b)) => { let body: &topo::Body<f64> = &b.body; Ok(body.clone()) }
                                Ok(_) => Err("empty".into()),
                                Err(e) => Err(first_word(&format!("{e:?}"))),
                            }
                        }
                    }
                });
                let body = match build {
                    Ok(Ok(b)) => { println!("build\t{bname}\t{eps:e}\t{tname}\t{place}\tok"); b }
                    Ok(Err(e)) => { println!("build\t{bname}\t{eps:e}\t{tname}\t{place}\trefused:{}", e.chars().take(80).collect::<String>()); continue; }
                    Err(_) => { println!("build\t{bname}\t{eps:e}\t{tname}\t{place}\tpanicked"); continue; }
                };
                let inv = turn.inverse();
                let u = inv.transform_vec(v(1.0, 0.0, 0.0)); // the +x ray in the local frame
                let mut emit = |fam: &str, params: String, x: Vec3<f64>| {
                    let truth = csg(*shape, x);
                    let w = turn.transform_point(Point3::new(x.x, x.y, x.z)) + at;
                    let got = match topo::point_in_solid(&body, w, band, tol) { Ok(s) => format!("{s:?}"), Err(e) => format!("refused:{}", first_word(&format!("{e:?}"))) };
                    println!("pt\t{bname}\t{eps:e}\t{tname}\t{place}\t{fam}\t{params}\t{truth:e}\t{got}");
                };
                let mut rng = Rng(0x1357_9bdf_2468_ace1 ^ (bname.len() as u64) << 8 ^ tname.len() as u64);
                let (pa, pb) = match *shape { Csg::One(a) => (a, None), Csg::Union(a, b) | Csg::Minus(a, b) => (a, Some(b)) };
                // the curved primitives of the shape
                let curved: Vec<Prim> = [Some(pa), pb].into_iter().flatten().filter(|p| !matches!(p, Prim::Brick { .. })).collect();
                // a point of `p`'s curved surface and its outward normal (the primitive's own)
                let surf = |p: Prim, rng: &mut Rng| -> (Vec3<f64>, Vec3<f64>) {
                    match p {
                        Prim::Cyl { r, h } => { let th = rng.range(0.0, TAU); let n = v(th.cos(), th.sin(), 0.0); (n * r + v(0.0, 0.0, rng.range(0.1 * h, 0.9 * h)), n) }
                        Prim::Ball { r, c } => { let n = rng.unit(); (c + n * r, n) }
                        Prim::Brick { .. } => unreachable!(),
                    }
                };
                // a silhouette point of `p` for the direction `u`: the normal square to `u`
                let sil = |p: Prim, rng: &mut Rng| -> (Vec3<f64>, Vec3<f64>) {
                    match p {
                        Prim::Cyl { r, h } => { let th = (-u.x).atan2(u.y) + if rng.next() < 0.5 { 0.0 } else { std::f64::consts::PI }; let n = v(th.cos(), th.sin(), 0.0); (n * r + v(0.0, 0.0, rng.range(0.2 * h, 0.8 * h)), n) }
                        Prim::Ball { r, c } => { let n = rng.unit().cross(u).normalize(); (c + n * r, n) }
                        Prim::Brick { .. } => unreachable!(),
                    }
                };
                for _ in 0..reps {
                    for &p in &curved {
                        // F1: off a wall point
                        for _ in 0..3 {
                            let (x, n) = surf(p, &mut rng);
                            if csg(*shape, x).abs() > 1e-9 { continue; }
                            for k in [-1e5, -1e3, -100.0, -30.0, -12.0, 12.0, 30.0, 100.0, 1e3, 1e5] { emit("wall", format!("{k}"), x + n * (k * eps)); }
                        }
                        // F2: the +x ray grazes the wall g inside it (g<0: passes outside), L before the graze
                        for _ in 0..3 {
                            let (x, n) = sil(p, &mut rng);
                            for g in [-1e4, -100.0, -12.0, 12.0, 30.0, 100.0, 1e3, 1e4, 1e6, 1e8] {
                                for l in [1e-3, 0.1, 0.6] { emit("shallow", format!("{g}:{l}"), x - n * (g * eps) - u * l); }
                            }
                        }
                        // F3 (cylinders): the graze's entry root lands dz below / above the top rim
                        if let Prim::Cyl { r, h } = p {
                            let th = (-u.x).atan2(u.y); let n = v(th.cos(), th.sin(), 0.0);
                            let up = (u.x * u.x + u.y * u.y).sqrt();
                            for g in [30.0, 1e3, 1e5, 1e7] {
                                let gg = g * eps; let half = (r * r - (r - gg) * (r - gg)).sqrt() / up;
                                for j in [-1e5, -1e3, -30.0, 30.0, 1e3, 1e5] {
                                    for which in [-1.0, 1.0] {
                                        // the root at vertex + which*half sits j*eps under the top (or over the bottom)
                                        for (cap, zc) in [("top", h), ("bot", 0.0)] {
                                            let zroot = zc - j * eps * if cap == "top" { 1.0 } else { -1.0 };
                                            let zv = zroot - which * half * u.z;
                                            let pv = n * (r - gg) + v(0.0, 0.0, zv);
                                            for l in [1e-3, 0.3] { emit("rim", format!("{g}:{j}:{which}:{cap}:{l}"), pv - u * (half + l)); }
                                        }
                                    }
                                }
                            }
                            // F4: the ray passes the rim edge k eps off it
                            for _ in 0..3 {
                                let th = rng.range(0.0, TAU); let e = v(th.cos() * r, th.sin() * r, if rng.next() < 0.5 { 0.0 } else { h });
                                let side = u.cross(v(-th.sin(), th.cos(), 0.0)).normalize();
                                for k in [-1e3, -30.0, -3.0, 0.0, 3.0, 30.0, 1e3] { for l in [1e-3, 0.3] { emit("edge", format!("{k}:{l}"), e + side * (k * eps) - u * l); } }
                            }
                        }
                    }
                    // F5: through the Boolean's own intersection edge (a ball against the cylinder wall)
                    if let (Prim::Cyl { r, .. }, Some(Prim::Ball { r: rb, c })) = (pa, pb) {
                        for _ in 0..4 {
                            let az = rng.range(0.0, TAU);
                            // bisect the polar angle for a ball point on the wall
                            let pt = |po: f64| c + v(po.sin() * az.cos(), po.sin() * az.sin(), po.cos()) * rb;
                            let f = |po: f64| { let x = pt(po); (x.x * x.x + x.y * x.y).sqrt() - r };
                            let (mut a, mut b) = (0.0, std::f64::consts::PI);
                            // find a bracket
                            let mut found = None; let n = 64; let mut prev = f(a);
                            for i in 1..=n { let t = std::f64::consts::PI * i as f64 / n as f64; let ft = f(t); if prev * ft < 0.0 { found = Some((t - std::f64::consts::PI / n as f64, t)); break; } prev = ft; }
                            let Some((x0, x1)) = found else { continue }; a = x0; b = x1;
                            for _ in 0..80 { let m = 0.5 * (a + b); if f(a) * f(m) <= 0.0 { b = m } else { a = m } }
                            let e = pt(0.5 * (a + b));
                            let nb = (e - c).normalize(); let nc = v(e.x, e.y, 0.0).normalize(); let tan = nb.cross(nc).normalize();
                            for dir in [u.cross(tan).normalize(), nb, nc] {
                                for k in [-1e4, -100.0, -12.0, -1.0, 1.0, 12.0, 100.0, 1e4] { for l in [1e-3, 0.3] { emit("seam", format!("{k}:{l}"), e + dir * (k * eps) - u * l); } }
                            }
                        }
                    }
                }
            }
        }
    }
}
