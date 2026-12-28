//! Claim 4: thin faces, short arms and tiny tilts beside an edge in the plane.
//! One line per pose so that two kernels can be diffed.
#![allow(clippy::all)]
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use probe::*;
use std::fmt::Write as _;
use topo::SplitPart;

fn arm(e: &impl std::fmt::Debug) -> String {
    let s = format!("{e:?}");
    let s: String = s.chars().take(70).collect();
    s.chars().filter(|c| !c.is_ascii_digit()).collect()
}

#[test]
fn thin_faces_beside_an_edge_in_the_plane() {
    let tol = Tol::witness();
    let eps = Band::linear(tol).unwrap().zero();
    let mut log = String::new();
    let tilts: Vec<f64> = [0.0, 0.3, 0.9, 1.1, 3.0, 9.0, 11.0, 30.0, 300.0, 1e4, 1e6].iter().flat_map(|&t| [t * eps, -t * eps]).collect();
    let mut bodies: Vec<(String, Vec<(f64, f64)>, f64)> = Vec::new();
    for &a in &[1e-3, 0.05, 1.0, 100.0] {
        for &b in &[1e-3, 1.0, 100.0] {
            for &c in &[1e-3, 1.0, 100.0] {
                bodies.push((format!("brick {a}x{b}x{c}"), vec![(0.0, 0.0), (a, 0.0), (a, b), (0.0, b)], c));
            }
        }
    }
    // wedges whose corner at the origin is a few bands wide, and their reflex twins
    for &w in &[3.0 * eps, 30.0 * eps, 1e3 * eps, 1e-3, 0.2] {
        for &len in &[1.0, 100.0] {
            bodies.push((format!("wedge {:.1}eps long {len}", w / eps), vec![(0.0, 0.0), (len, 0.0), (len, len * w)], 1.0));
            bodies.push((format!("notch {:.1}eps long {len}", w / eps), vec![(0.0, 0.0), (len, len * w), (len, len * w + 1.0), (-1.0, len * w + 1.0), (-1.0, -1.0), (len, -1.0), (len, 0.0)], 1.0));
        }
    }
    // L's with a short or long side at the inner corner
    for &s in &[1e-3, 1.0, 100.0] {
        for &d in &[1e-3, 1.0, 100.0] {
            bodies.push((format!("L side {s} depth {d}"), vec![(0.0, 0.0), (2.0 + s, 0.0), (2.0 + s, 3.0), (s, 3.0), (s, 1.0), (0.0, 1.0)], d));
        }
    }
    let (mut ok, mut err) = (0, 0);
    for (name, pts, h) in bodies {
        let prof = Profile { pts: pts.iter().map(|&p| (p, 0.0)).collect() };
        if prof.area() <= 0.0 { writeln!(log, "{name}: SKIP winding").unwrap(); continue; }
        let verts: Vec<(Point2<f64>, f64)> = pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
        let built = std::panic::catch_unwind(|| { let b = sweep::test_support::prism_at(verts, 0.0, h, tol); sweep::test_support::finished("b", b, tol) });
        let Ok(body) = built else { writeln!(log, "{name}: SKIP build").unwrap(); continue; };
        let whole = prof.area() * h;
        let n = pts.len();
        for i in 0..n {
            for top in [true, false] {
                let p = pts[i];
                let v = [p.0, p.1, if top { h } else { 0.0 }];
                let nx = pts[(i + 1) % n]; let pv = pts[(i + n - 1) % n];
                let tn = unit([nx.0 - p.0, nx.1 - p.1, 0.0]);
                let tp = unit([pv.0 - p.0, pv.1 - p.1, 0.0]);
                let ts = [0.0, 0.0, if top { -1.0 } else { 1.0 }];
                // each pair (edge held, face the plane starts in): tilt about the edge out of the face, and about the face's normal
                let frames = [(tn, tp, ts), (tn, ts, tp), (tp, tn, ts), (tp, ts, tn), (ts, tn, tp), (ts, tp, tn)];
                for (fi, (e, f, _)) in frames.iter().enumerate() {
                    let m = unit(cross(*e, *f)); // normal of the face through e and f
                    let g = cross(m, *e); // in the face, square to e
                    for &t in &tilts {
                        for kind in 0..3 {
                            // 0: turn about the edge; 1: turn about g (the edge leaves the plane); 2: both
                            let nrm = match kind { 0 => add(m, mul(g, t)), 1 => add(m, mul(*e, t)), _ => add(m, add(mul(g, t), mul(*e, 0.7 * t))) };
                            if kind > 0 && t == 0.0 { continue; }
                            let label = format!("{name} c{i}{} f{fi} k{kind} t{:+.1}eps", if top { "t" } else { "b" }, t / eps);
                            let plane = topo::test_support::split_plane(Point3::new(v[0], v[1], v[2]), Vec3::new(nrm[0], nrm[1], nrm[2]), tol);
                            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::split(&body, &plane, tol)));
                            match got {
                                Err(_) => writeln!(log, "{label}: PANIC").unwrap(),
                                Ok(Err(e)) => { err += 1; writeln!(log, "{label}: ERR {}", arm(&e)).unwrap() }
                                Ok(Ok(r)) => {
                                    ok += 1;
                                    let vol = |p: &SplitPart<f64>| match p { SplitPart::Empty => 0.0, SplitPart::Body(b) => std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::test_support::pinned_volume("p", b, tol).volume)).unwrap_or(f64::NAN) };
                                    let (a, b) = (vol(&r.above), vol(&r.below));
                                    let flag = if ((a + b) - whole).abs() > 1e-6 * whole.max(1e-9) { " SUMBAD" } else { "" };
                                    writeln!(log, "{label}: OK {:.6e} {:.6e}{flag}", a / whole, b / whole).unwrap();
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let path = std::env::var("PROBE_OUT").unwrap_or_else(|_| "slivers.out".into());
    std::fs::write(&path, &log).unwrap();
    println!("eps {eps:e}: ok {ok}, refused {err}; log at {path}");
}
