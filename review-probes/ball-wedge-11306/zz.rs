//! Reviewer's harness: scenes read from a file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use std::collections::BTreeMap;

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{at_rest, extruded, revolved_about_y, sketch_from_axes};
use topo::{AtRestBody, BooleanOp, BooleanResult, FinishedBody, Isometry};

type Solid = AtRestBody<f64>;
fn tol() -> Tol {
    Tol::witness()
}
fn rev(at: &[(f64, f64, f64)]) -> Solid {
    let outline = at.iter().map(|&(r, y, b)| (Point2::new(r, y), b)).collect();
    at_rest(&revolved_about_y(outline, Revolution::Full, tol()), tol())
}
/// The prism over heights `y` of `outline`, points `(r, azimuth)` about
/// `(x, z)` in degrees.
fn prism(outline: Vec<(f64, f64, f64)>, y: [f64; 2]) -> Solid {
    let sketch = sketch_from_axes(Point3::new(0.0, y[0], 0.0), Vec3::unit_x(), -Vec3::unit_z(), tol());
    let pts = outline.iter().map(|&(x, z, b)| (Point2::new(x, z), b)).collect();
    at_rest(&extruded(sketch, vec![bulge_loop(pts)], y[1] - y[0], tol()), tol())
}
fn pol(r: f64, deg: f64) -> (f64, f64) {
    let (s, c) = deg.to_radians().sin_cos();
    (r * c, r * s)
}
fn moved(s: &Solid, m: RigidMotion<f64>) -> Solid {
    FinishedBody::moved_by(s, &Isometry::Proper(m), tol()).unwrap()
}
fn vol(what: &str, s: &Solid) -> f64 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::test_support::pinned_volume(what, s, tol()).volume)).unwrap_or(f64::NAN)
}
fn run(name: &str, lines: &[String]) {
    let mut at: BTreeMap<String, Option<Solid>> = BTreeMap::new();
    for l in lines {
        let w: Vec<&str> = l.split_whitespace().collect();
        let f = |i: usize| -> f64 { w[i].parse().unwrap() };
        let made = match w[0] {
            "ball" => Some(rev(&[(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)])),
            // a ball drawn as two arcs or more: its face is still one
            "ball2" => { let b = (std::f64::consts::PI / 8.0).tan(); Some(rev(&[(0.0, -1.0, b), (1.0, 0.0, b), (0.0, 1.0, 0.0)])) }
            "ballh" => { let h = f(2); let (x, y) = pol(1.0, h); let b1 = ((h + 90.0).to_radians() / 4.0).tan(); let b2 = ((90.0 - h).to_radians() / 4.0).tan(); Some(rev(&[(0.0, -1.0, b1), (x, y, b2), (0.0, 1.0, 0.0)])) }
            // the outline drawn from the top down: it runs the other way
            "balld" => Some(rev(&[(0.0, 1.0, 0.0), (0.0, -1.0, 1.0)])),
            "lemon" => Some(rev(&[(0.0, -1.0, f(2)), (0.0, 1.0, 0.0)])),
            "dome" => { let b = (std::f64::consts::PI / 8.0).tan(); Some(rev(&[(0.0, 0.0, 0.0), (1.0, 0.0, b), (0.0, 1.0, 0.0)])) }
            "cone" => Some(rev(&[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, f(2), 0.0)])),
            "bicone" => Some(rev(&[(0.0, -1.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)])),
            "shell" => { let r = f(2); Some(rev(&[(0.0, -1.0, 1.0), (0.0, 1.0, 0.0), (0.0, r, -1.0), (0.0, -r, 0.0)])) }
            // sector id a b y0 y1 r0 r1
            "sector" => {
                let p = |r, a| { let (x, z) = pol(r, a); (x, z, 0.0) };
                Some(prism(vec![p(f(6), f(2)), p(f(7), f(2)), p(f(7), f(3)), p(f(6), f(3))], [f(4), f(5)]))
            }
            // wedge id r az from width y0 y1
            "wedge" => {
                let (x, z) = pol(f(2), f(3));
                let (from, width) = (f(4), f(5));
                let n = (width / 50.0).ceil();
                let mut o = vec![(x, z, 0.0)];
                for k in 0..=n as u32 { let (a, b) = pol(3.0, from + width * f64::from(k) / n); o.push((x + a, z + b, 0.0)); }
                Some(prism(o, [f(6), f(7)]))
            }
            // peg id radius az x_offset y r0 r1 : a round peg along azimuth az
            "peg" => {
                let (s, c) = f(3).to_radians().sin_cos();
                let along = Vec3::new(c, 0.0, -s);
                let up = Vec3::new(0.0, 1.0, 0.0);
                let across = up.cross(along);
                let sk = sketch_from_axes(Point3::origin() + along * f(6), across, up, tol());
                let (x, y, r) = (f(4), f(5), f(2));
                Some(at_rest(&extruded(sk, vec![bulge_loop(vec![(Point2::new(x - r, y), 1.0), (Point2::new(x + r, y), 1.0)])], f(7) - f(6), tol()), tol()))
            }
            // rod id radius x z y0 y1 : upright
            "rod" => Some(prism(vec![(f(3) - f(2), f(4), 1.0), (f(3) + f(2), f(4), 1.0)], [f(5), f(6)])),
            // tri id a b y0 y1 r : the triangle of the axis and two points at r, so its far face can cut the ball
            "tri" => { let (p, q) = (pol(f(6), f(2)), pol(f(6), f(3))); Some(prism(vec![(0.0, 0.0, 0.0), (p.0, p.1, 0.0), (q.0, q.1, 0.0)], [f(4), f(5)])) }
            // slab id az el d hu hv thick : a box beyond the plane n.x = d, n at azimuth az and elevation el
            "slab" => {
                let ((s, c), (se, ce)) = (f(2).to_radians().sin_cos(), f(3).to_radians().sin_cos());
                let up = Vec3::new(0.0, 1.0, 0.0);
                let along = Vec3::new(c, 0.0, -s);
                let n = along * ce + up * se;
                let u = up.cross(along);
                let sk = sketch_from_axes(Point3::origin() + n * f(4), u, n.cross(u), tol());
                let (a, b) = (f(5), f(6));
                Some(at_rest(&extruded(sk, vec![bulge_loop(vec![(Point2::new(-a, -b), 0.0), (Point2::new(a, -b), 0.0), (Point2::new(a, b), 0.0), (Point2::new(-a, b), 0.0)])], f(7), tol()), tol()))
            }
            // move id from ax ay az degrees x y z
            "move" => at[w[2]].as_ref().map(|s| {
                let ax = Vec3::new(f(3), f(4), f(5));
                let m = sketch_from_axes(Point3::new(f(7), f(8), f(9)), ax, Vec3::new(f(6).to_radians().cos(), 0.3, f(6).to_radians().sin()), tol());
                moved(s, m.frame())
            }),
            "mirror" => at[w[2]].as_ref().map(|s| FinishedBody::moved_by(s, &Isometry::Improper(topo::Reflection::across_unit(Point3::new(0.0, 0.0, 0.0), UnitVec3::exact_x())), tol()).unwrap()),
            "sub" | "union" | "inter" | "Sub" | "Union" | "Inter" => {
                let op = match w[0].to_lowercase().as_str() { "sub" => BooleanOp::Subtract, "union" => BooleanOp::Union, _ => BooleanOp::Intersect };
                match (at[w[2]].clone(), at[w[3]].clone()) {
                    (Some(a), Some(b)) => {
                        println!("O {name} {}", w[1]);
                        let say = w[0].starts_with(char::is_uppercase);
                        match topo::boolean_op_with(op, &a, &b, topo::SweepStrategy::Realized, tol()) {
                            Ok(BooleanResult::Body(o)) => {
                                if say {
                                    let g = topo::validate_geometric(&o.body, tol()).map_err(|e| format!("{e:?}").chars().take(200).collect::<String>());
                                    let p = topo::validate_pseudomanifold(&o.body, o.contacts(), tol()).map_err(|e| format!("{e:?}").chars().take(200).collect::<String>());
                                    println!("R {name} {} ok vol={:.9} S{} F{} E{} geom={} pseudo={}", w[1], vol(name, &o.body), o.body.solids().count(), o.body.faces().count(), o.body.edges().count(), if g.is_ok() { "ok".into() } else { format!("{g:?}") }, if p.is_ok() { "ok".into() } else { format!("{p:?}") });
                                }
                                Some(o.body)
                            }
                            Ok(BooleanResult::Empty) => { println!("R {name} {} empty", w[1]); None }
                            Err(e) => { println!("R {name} {} REFUSED {}", w[1], e.to_string().replace('\n', " ").chars().take(420).collect::<String>()); None }
                        }
                    }
                    _ => { println!("R {name} {} upstream", w[1]); None }
                }
            }
            "vol" => { println!("R {name} {} own vol={:.9}", w[1], at[w[2]].as_ref().map_or(f64::NAN, |s| vol(name, s))); None }
            other => panic!("op {other}"),
        };
        if w[0] != "vol" { at.insert(w[1].into(), made); }
    }
}
fn main() {
    let text = std::fs::read_to_string(std::env::var("PROBE_FILE").unwrap()).unwrap();
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(n) = l.strip_prefix("scene ") { out.push((n.into(), Vec::new())) } else { out.last_mut().unwrap().1.push(l.into()) }
    }
    let (i, n) = std::env::var("PROBE_SHARD").ok().and_then(|s| s.split_once('/').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or((0usize, 1usize));
    std::panic::set_hook(Box::new(|i| if std::env::var_os("ZBT").is_some() { println!("PANIC {i}\n{}", std::backtrace::Backtrace::force_capture()) }));
    for (_, (name, lines)) in out.into_iter().enumerate().filter(|(k, _)| k % n == i) {
        println!("B {name}");
        let r = std::thread::Builder::new().stack_size(64 << 20).spawn({ let (name, lines) = (name.clone(), lines.clone()); move || run(&name, &lines) }).unwrap().join();
        if let Err(e) = r {
            let m = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default();
            println!("R {name} ? PANIC {}", m.replace('\n', " ").chars().take(300).collect::<String>());
        }
    }
    let _ = (RigidMotion::<f64>::identity(), UnitVec3::<f64>::exact_z());
}
