//! Claim 2: splits through a body's own vertices, each outcome printed on one
//! line so that two kernels can be diffed; both volumes held to a Monte Carlo
//! reading of the closed-form solid, the parts validated and split again.
#![allow(clippy::all)]
use geom_core::{Point2, Point3, Tol, Vec3};
use probe::*;
use std::fmt::Write as _;
use topo::{AtRestBody, SplitPart};

struct Solid { name: String, body: AtRestBody<f64>, inside: Box<dyn Fn(V3) -> bool>, bbox: (V3, V3) }

fn lcg(s: &mut u64) -> f64 { *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((*s >> 11) as f64) / ((1u64 << 53) as f64) }

fn solids(tol: Tol) -> Vec<Solid> {
    let mut out = Vec::new();
    let only = std::env::var("PROBE_ONLY").ok();
    for (name, prof) in profiles() {
        for h in [2.0, 0.37] {
            let verts: Vec<(Point2<f64>, f64)> = prof.pts.iter().map(|&((x, y), b)| (Point2::new(x, y), b)).collect();
            let body = sweep::test_support::prism_at(verts, 0.0, h, tol);
            let body = sweep::test_support::finished(name, body, tol);
            let p = prof.clone();
            out.push(Solid { name: format!("prism:{name}:{h}"), body, inside: Box::new(move |q| q[2] > 0.0 && q[2] < h && p.inside((q[0], q[1]))), bbox: ([-1.5, -1.5, 0.0], [5.5, 4.0, h]) });
        }
    }
    let turned: Vec<(&str, Vec<(f64, f64)>)> = vec![
        ("cone", vec![(0.0, 0.0), (1.0, 0.0), (0.0, 2.0)]),
        ("spindle", vec![(0.0, 0.0), (1.0, 1.0), (0.0, 2.5)]),
        ("rod", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.0, 2.0)]),
        ("top", vec![(0.0, 0.0), (1.2, 0.8), (0.5, 2.0), (0.0, 2.0)]),
        ("ring", vec![(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.5, 1.5), (1.0, 1.0)]),
        ("pit", vec![(0.0, 0.6), (1.0, 0.0), (2.0, 0.0), (2.0, 1.5), (0.0, 1.5)]),
    ];
    for (name, pts) in turned {
        for part in [None, Some(2.0), Some(4.5)] {
            let prof = Profile { pts: pts.iter().map(|&p| (p, 0.0)).collect() };
            let verts: Vec<(Point2<f64>, f64)> = pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
            let rev = match part { None => sweep::Revolution::Full, Some(t) => sweep::Revolution::Partial(t) };
            let body = match std::panic::catch_unwind(|| sweep::test_support::revolved_about_y(verts, rev, tol)) {
                Ok(b) => b, Err(_) => { println!("SKIP revolve {name} {part:?}"); continue; }
            };
            let body = sweep::test_support::finished(name, body, tol);
            out.push(Solid { name: format!("turned:{name}:{part:?}"), body, inside: Box::new(move |q| {
                let r = (q[0] * q[0] + q[2] * q[2]).sqrt();
                if !prof.inside((r, q[1])) { return false; }
                match part { None => true, Some(t) => { let mut a = (-q[2]).atan2(q[0]); if a < 0.0 { a += std::f64::consts::TAU; } a < t } }
            }), bbox: ([-2.1, -0.1, -2.1], [2.1, 2.6, 2.1]) });
        }
    }
    out.into_iter().filter(|s| only.as_ref().is_none_or(|o| s.name.contains(o.as_str()))).collect()
}

fn arm(e: &impl std::fmt::Debug) -> String {
    let s = format!("{e:?}");
    let s: String = s.chars().take(90).collect();
    // keys differ between runs of different kernels: keep the shape only
    s.chars().filter(|c| !c.is_ascii_digit()).collect()
}

fn vol(b: &AtRestBody<f64>, tol: Tol) -> f64 {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::test_support::pinned_volume("part", b, tol).volume)).unwrap_or(f64::NAN)
}

fn pt(p: Point3<f64>) -> V3 { [p.x, p.y, p.z] }

#[test]
fn splits_through_own_vertices() {
    let tol = Tol::witness();
    let mut log = String::new();
    let (mut n_ok, mut n_err, mut n_bad) = (0, 0, 0);
    for solid in solids(tol) {
        // Monte Carlo points inside the solid
        let mut s = 12345u64;
        let (lo, hi) = solid.bbox;
        let boxv = (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2]);
        let total = 400_000;
        let pts: Vec<V3> = (0..total).map(|_| [lo[0] + (hi[0] - lo[0]) * lcg(&mut s), lo[1] + (hi[1] - lo[1]) * lcg(&mut s), lo[2] + (hi[2] - lo[2]) * lcg(&mut s)]).filter(|&q| (solid.inside)(q)).collect();
        let whole = vol(&solid.body, tol);
        let mc_whole = boxv * pts.len() as f64 / total as f64;
        writeln!(log, "{}: whole {whole:.6} mc {mc_whole:.3}", solid.name).unwrap();
        if (whole - mc_whole).abs() > 0.02 * whole { writeln!(log, "ORACLEBAD {}", solid.name).unwrap(); n_bad += 1; }
        let frac = |planes: &[(V3, V3, f64)]| -> f64 {
            let c = pts.iter().filter(|&&q| planes.iter().all(|&(o, n, sg)| sg * dot(n, sub(q, o)) > 0.0)).count();
            boxv * c as f64 / total as f64
        };
        let mut verts: Vec<(topo::VertexKey, V3)> = solid.body.vertex_points().map(|(k, p)| (k, pt(p))).collect();
        verts.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        for (vi, &(vk, v)) in verts.iter().enumerate() {
            // directions to the neighbours
            let mut nbrs: Vec<V3> = solid.body.half_edges().filter(|(_, h)| h.start == vk).map(|(_, h)| {
                let far = solid.body.get_half_edge(h.next).unwrap().start;
                verts.iter().find(|(k, _)| *k == far).unwrap().1
            }).filter(|&f| norm(sub(f, v)) > 1e-9).map(|f| unit(sub(f, v))).collect();
            nbrs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            nbrs.dedup_by(|a, b| norm(sub(*a, *b)) < 1e-9);
            let mut normals: Vec<V3> = vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0], unit([1.0, 1.0, 0.0]), unit([1.0, 0.0, 1.0]), unit([0.0, 1.0, -1.0]), unit([1.0, -2.0, 0.5])];
            let mut sd = 777 + vi as u64;
            for _ in 0..6 { let n = [lcg(&mut sd) * 2.0 - 1.0, lcg(&mut sd) * 2.0 - 1.0, lcg(&mut sd) * 2.0 - 1.0]; if norm(n) > 0.2 { normals.push(unit(n)); } }
            for d in &nbrs {
                let a = unit(cross(*d, if d[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] }));
                let b = cross(*d, a);
                for j in 0..6 { let ang = std::f64::consts::PI * (j as f64) / 6.0 + 0.1 * (j % 2) as f64; normals.push(add(mul(a, ang.cos()), mul(b, ang.sin()))); }
            }
            for (i, d) in nbrs.iter().enumerate() { for e in &nbrs[i + 1..] { let c = cross(*d, *e); if norm(c) > 1e-6 { normals.push(unit(c)); normals.push(mul(unit(c), -1.0)); } } }
            for (ni, n) in normals.iter().enumerate() {
                let label = format!("{} v{vi} n{ni}", solid.name);
                let plane = topo::test_support::split_plane(Point3::new(v[0], v[1], v[2]), Vec3::new(n[0], n[1], n[2]), tol);
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::split(&solid.body, &plane, tol)));
                let got = match got { Ok(g) => g, Err(_) => { writeln!(log, "{label}: PANIC").unwrap(); n_bad += 1; continue; } };
                match got {
                    Err(e) => { n_err += 1; writeln!(log, "{label}: ERR {}", arm(&e)).unwrap(); }
                    Ok(res) => {
                        n_ok += 1;
                        let mut line = format!("{label}: OK");
                        for (part, sg) in [(&res.above, 1.0), (&res.below, -1.0)] {
                            let want = frac(&[(v, *n, sg)]);
                            match part {
                                SplitPart::Empty => {
                                    write!(line, " empty").unwrap();
                                    if want > 0.02 * whole { write!(line, " VOLBAD(want {want:.3})").unwrap(); n_bad += 1; }
                                }
                                SplitPart::Body(b) => {
                                    let got = vol(b, tol);
                                    write!(line, " {got:.5}").unwrap();
                                    if !((got - want).abs() <= 0.02 * whole) { write!(line, " VOLBAD(want {want:.3})").unwrap(); n_bad += 1; }
                                    if let Err(e) = topo::validate_pseudomanifold(b, b.records(), tol) { write!(line, " INVALID({})", arm(&e)).unwrap(); n_bad += 1; }
                                    // split the part again, through the same point, square to the first cut
                                    if ni % 3 == 0 {
                                        let n2 = unit(cross(*n, if n[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
                                        let n2 = unit(add(n2, mul(*n, 0.3)));
                                        let plane2 = topo::test_support::split_plane(Point3::new(v[0], v[1], v[2]), Vec3::new(n2[0], n2[1], n2[2]), tol);
                                        let again = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::split(b, &plane2, tol)));
                                        match again {
                                            Err(_) => { write!(line, " [PANIC]").unwrap(); n_bad += 1; }
                                            Ok(Err(e)) => write!(line, " [ERR {}]", arm(&e)).unwrap(),
                                            Ok(Ok(r2)) => {
                                                write!(line, " [").unwrap();
                                                for (p2, sg2) in [(&r2.above, 1.0), (&r2.below, -1.0)] {
                                                    let want = frac(&[(v, *n, sg), (v, n2, sg2)]);
                                                    let got = match p2 { SplitPart::Empty => 0.0, SplitPart::Body(b) => vol(b, tol) };
                                                    write!(line, " {got:.5}").unwrap();
                                                    if !((got - want).abs() <= 0.02 * whole) { write!(line, " VOLBAD(want {want:.3})").unwrap(); n_bad += 1; }
                                                }
                                                write!(line, " ]").unwrap();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        writeln!(log, "{line}").unwrap();
                    }
                }
            }
        }
    }
    let path = std::env::var("PROBE_OUT").unwrap_or_else(|_| "splits.out".into());
    std::fs::write(&path, &log).unwrap();
    println!("ok {n_ok}, refused {n_err}, bad {n_bad}; log at {path}");
}
