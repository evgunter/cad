//! Claim 2 on lofted bodies (spline walls): outcomes printed for a diff, the
//! two volumes held to the whole's.
#![allow(clippy::all)]
use geom_core::{Point3, Tol, Vec3};
use probe::*;
use std::fmt::Write as _;
use topo::SplitPart;

fn lcg(s: &mut u64) -> f64 { *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((*s >> 11) as f64) / ((1u64 << 53) as f64) }
fn arm(e: &impl std::fmt::Debug) -> String { let s = format!("{e:?}"); s.chars().take(80).filter(|c| !c.is_ascii_digit()).collect() }

#[test]
fn lofts_split_through_their_vertices() {
    let tol = Tol::witness();
    let mut log = String::new();
    let bodies: Vec<(&str, topo::Body<f64>)> = vec![
        ("loft_prism", sweep::test_support::loft_prism(tol)),
        ("lofted_cylinder", sweep::test_support::lofted_cylinder(2.0, tol)),
        ("loft_prism_at", sweep::test_support::loft_prism_at(&[0.0, 0.7, 2.0], tol)),
    ];
    let (mut ok, mut err, mut bad) = (0, 0, 0);
    for (name, body) in bodies {
        let body = sweep::test_support::finished(name, body, tol);
        let vol = |b: &topo::AtRestBody<f64>| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::test_support::pinned_volume("p", b, tol).volume)).unwrap_or(f64::NAN);
        let whole = vol(&body);
        writeln!(log, "{name}: whole {whole:.6}").unwrap();
        let mut verts: Vec<(topo::VertexKey, V3)> = body.vertex_points().map(|(k, p)| (k, [p.x, p.y, p.z])).collect();
        verts.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        for (vi, &(vk, v)) in verts.iter().enumerate() {
            let mut nbrs: Vec<V3> = body.half_edges().filter(|(_, h)| h.start == vk).map(|(_, h)| { let far = body.get_half_edge(h.next).unwrap().start; verts.iter().find(|(k, _)| *k == far).unwrap().1 }).filter(|&f| norm(sub(f, v)) > 1e-9).map(|f| unit(sub(f, v))).collect();
            nbrs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            nbrs.dedup_by(|a, b| norm(sub(*a, *b)) < 1e-9);
            let mut normals: Vec<V3> = vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0], unit([1.0, 1.0, 0.0]), unit([1.0, 0.0, 1.0]), unit([0.0, 1.0, -1.0]), unit([1.0, -2.0, 0.5])];
            let mut sd = 31 + vi as u64;
            for _ in 0..10 { let n = [lcg(&mut sd) * 2.0 - 1.0, lcg(&mut sd) * 2.0 - 1.0, lcg(&mut sd) * 2.0 - 1.0]; if norm(n) > 0.2 { normals.push(unit(n)); } }
            for d in &nbrs {
                let a = unit(cross(*d, if d[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] }));
                let b = cross(*d, a);
                for j in 0..8 { let ang = std::f64::consts::PI * (j as f64) / 8.0 + 0.1 * (j % 2) as f64; normals.push(add(mul(a, ang.cos()), mul(b, ang.sin()))); }
            }
            for (ni, n) in normals.iter().enumerate() {
                let label = format!("{name} v{vi} n{ni}");
                let plane = topo::test_support::split_plane(Point3::new(v[0], v[1], v[2]), Vec3::new(n[0], n[1], n[2]), tol);
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::split(&body, &plane, tol))) {
                    Err(_) => { bad += 1; writeln!(log, "{label}: PANIC").unwrap() }
                    Ok(Err(e)) => { err += 1; writeln!(log, "{label}: ERR {}", arm(&e)).unwrap() }
                    Ok(Ok(r)) => {
                        ok += 1;
                        let pv = |p: &SplitPart<f64>| match p { SplitPart::Empty => 0.0, SplitPart::Body(b) => vol(b) };
                        let (a, b) = (pv(&r.above), pv(&r.below));
                        let flag = if !((a + b - whole).abs() < 1e-5 * whole) { bad += 1; " SUMBAD" } else { "" };
                        writeln!(log, "{label}: OK {a:.5} {b:.5}{flag}").unwrap();
                    }
                }
            }
        }
    }
    let path = std::env::var("PROBE_OUT").unwrap_or_else(|_| "lofts.out".into());
    std::fs::write(&path, &log).unwrap();
    println!("ok {ok}, refused {err}, bad {bad}; log at {path}");
}
