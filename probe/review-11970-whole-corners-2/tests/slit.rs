//! Claim 1, a slit's tip and its root: a dangling edge in a prism's lid.
#![allow(clippy::all)]
use geom_core::{Band, Point3, Tol, Vec3};
use probe::*;
use topo::construction::{Construct as _, MevSite};
use topo::test_support as fx;
use topo::{Body, PlaneSide, classify_neighborhood};

const H: f64 = 2.0;
const THR: f64 = 1e-12;

fn side(v: f64) -> Option<PlaneSide> { if v > THR { Some(PlaneSide::Above) } else if v < -THR { Some(PlaneSide::Below) } else { None } }
fn collapse(seq: impl IntoIterator<Item = Option<PlaneSide>>) -> Vec<PlaneSide> {
    let mut out: Vec<PlaneSide> = Vec::new();
    for s in seq.into_iter().flatten() { if out.last() != Some(&s) { out.push(s); } }
    out
}
fn key(p: V3) -> [i64; 3] { p.map(|c| (c * 1e7).round() as i64) }

/// Directions of the corner from `dx` to `dy` in the orbit's order. In the lid
/// (both flat) that is clockwise seen from +z; `whole` where the two are one edge.
fn corner_dirs(dx: V3, dy: V3, whole: bool) -> Vec<V3> {
    let m = 3000;
    if dx[2].abs() < 1e-12 && dy[2].abs() < 1e-12 {
        let a0 = dx[1].atan2(dx[0]);
        let mut a1 = dy[1].atan2(dy[0]);
        while a1 >= a0 - 1e-12 { a1 -= std::f64::consts::TAU; }
        if whole { a1 = a0 - std::f64::consts::TAU; }
        (1..m).map(|j| { let a = a0 + (a1 - a0) * (j as f64) / (m as f64); [a.cos(), a.sin(), 0.0] }).collect()
    } else {
        // a wall's corner: under half a turn, in the plane of the two
        (1..m).map(|j| { let t = (j as f64) / (m as f64); unit(add(mul(dx, 1.0 - t), mul(dy, t))) }).collect()
    }
}

#[test]
fn a_slits_tip_and_root_pass_what_the_lid_does() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut bad = Vec::new();
    let (mut read, mut refused) = (0, 0);
    let mut refusals: std::collections::BTreeMap<String, usize> = Default::default();
    let cases: Vec<(&str, Vec<(f64, f64)>, usize, (f64, f64))> = vec![
        ("L reflex", vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (2.0, 3.0), (2.0, 1.0), (0.0, 1.0)], 4, (3.0, 1.7)),
        ("L convex", vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (2.0, 3.0), (2.0, 1.0), (0.0, 1.0)], 0, (1.0, 0.4)),
        ("dart reflex", vec![(0.0, 0.0), (2.0, 1.0), (0.0, 2.0), (0.6, 1.0)], 3, (1.2, 1.1)),
        ("square", vec![(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (0.0, 3.0)], 2, (1.0, 2.0)),
    ];
    for (name, prof, i, q) in cases {
        let mut body = Body::<f64>::new();
        fx::prism_ops(&mut body, &prof, (0.0, H), fx::identity_map, fx::FaceGeometry::Certified, tol);
        let n = prof.len();
        let find = |body: &Body<f64>, p: V3| body.vertex_points().find(|(_, x)| key([x.x, x.y, x.z]) == key(p)).unwrap().0;
        let root = [prof[i].0, prof[i].1, H];
        let nxt = [prof[(i + 1) % n].0, prof[(i + 1) % n].1, H];
        let (vr, vn) = (find(&body, root), find(&body, nxt));
        // the lid's half-edge from the root to the next corner
        let he = body.half_edges().find(|(_, h)| h.start == vr && body.get_half_edge(h.next).unwrap().start == vn).unwrap().0;
        let tip = [q.0, q.1, H];
        let made = body.mev_line(MevSite::Fan { he1: he, he2: he }, Point3::new(tip[0], tip[1], tip[2]), tol);
        if let Err(e) = &made { panic!("{name}: mev {e:?}"); }
        let points: Vec<(topo::VertexKey, V3)> = body.vertex_points().map(|(k, p)| (k, [p.x, p.y, p.z])).collect();
        for (which, v) in [("tip", tip), ("root", root)] {
            let vk = find(&body, v);
            let slit = unit(sub(if which == "tip" { root } else { tip }, v));
            let mut normals: Vec<(String, V3)> = Vec::new();
            let a = [0.0, 0.0, 1.0];
            let b = cross(slit, a);
            for j in 0..24 { let ang = std::f64::consts::TAU * (j as f64) / 24.0 + if j % 2 == 1 { 0.017 } else { 0.0 }; normals.push((format!("holds the slit {j}/24"), add(mul(a, ang.cos()), mul(b, ang.sin())))); }
            let mut s = 5u64;
            let mut rnd = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((s >> 11) as f64) / ((1u64 << 53) as f64) * 2.0 - 1.0 };
            for j in 0..40 { let nn = [rnd(), rnd(), rnd()]; if norm(nn) > 0.2 { normals.push((format!("random {j}"), unit(nn))); } }
            for j in 0..12 { let ang = std::f64::consts::PI * (j as f64) / 12.0 + 0.05; normals.push((format!("upright {j}/12"), [ang.cos(), ang.sin(), 0.0])); }
            for (what, nrm) in normals {
                let label = format!("{name} {which} plane {what}");
                let plane = fx::split_plane(Point3::new(v[0], v[1], v[2]), Vec3::new(nrm[0], nrm[1], nrm[2]), tol);
                let mut sides = slotmap::SecondaryMap::new();
                let mut in_band = false;
                for &(k, p) in &points {
                    let d = dot(nrm, sub(p, v));
                    if d.abs() > 1e-9 && d.abs() < 1e-6 { in_band = true; }
                    sides.insert(k, if d > 1e-9 { PlaneSide::Above } else if d < -1e-9 { PlaneSide::Below } else { PlaneSide::On });
                }
                if in_band { continue; }
                let hood = match classify_neighborhood(&body, &plane, &sides, vk, band) {
                    Ok(h) => h,
                    Err(e) => { *refusals.entry(format!("{which}: {:.50}", format!("{e:?}"))).or_default() += 1; refused += 1; continue; }
                };
                read += 1;
                let reals: Vec<usize> = (0..hood.len()).filter(|&j| hood[j].real).collect();
                let dir_of = |he| {
                    let h = body.get_half_edge(he).unwrap();
                    let far = body.get_half_edge(h.next).unwrap().start;
                    unit(sub(points.iter().find(|(k, _)| *k == far).unwrap().1, v))
                };
                for (qi, &j) in reals.iter().enumerate() {
                    let j2 = reals[(qi + 1) % reals.len()];
                    let (dx, dy) = (dir_of(hood[j].he), dir_of(hood[j2].he));
                    let mut between = Vec::new();
                    let mut t = (j + 1) % hood.len();
                    while t != j2 { between.push(Some(hood[t].class)); t = (t + 1) % hood.len(); if between.len() > 8 { break; } }
                    let (sx, sy) = (side(dot(nrm, dx)), side(dot(nrm, dy)));
                    let got = collapse([sx].into_iter().chain(between.iter().copied()).chain([sy]));
                    let dirs = corner_dirs(dx, dy, reals.len() == 1);
                    let want = collapse([sx].into_iter().chain(dirs.iter().map(|&d| side(dot(nrm, d)))).chain([sy]));
                    if got != want {
                        bad.push(format!("{label}: corner {dx:?}->{dy:?}: kernel {got:?} (between {between:?}), lid {want:?}; hood {:?}", hood.iter().map(|b| (b.real, b.class)).collect::<Vec<_>>()));
                    }
                }
            }
        }
    }
    println!("read {read}, refused {refused}");
    for (k, n) in &refusals { println!("  {n:5}  {k}"); }
    for b in bad.iter().take(40) { println!("BAD {b}"); }
    assert!(bad.is_empty(), "{} disagreements", bad.len());
}
