//! Claim 3: at a cone's apex, the entries against the fan of rulings itself.
#![allow(clippy::all)]
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use probe::*;
use topo::{PlaneSide, classify_neighborhood};

const THR: f64 = 1e-12;
fn side(v: f64) -> Option<PlaneSide> { if v > THR { Some(PlaneSide::Above) } else if v < -THR { Some(PlaneSide::Below) } else { None } }
fn collapse(seq: impl IntoIterator<Item = Option<PlaneSide>>) -> Vec<PlaneSide> {
    let mut out: Vec<PlaneSide> = Vec::new();
    for s in seq.into_iter().flatten() { if out.last() != Some(&s) { out.push(s); } }
    out
}

#[test]
fn an_apex_passes_what_its_rulings_do() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut bad = Vec::new();
    let (mut read, mut refused) = (0, 0);
    let mut refusals: std::collections::BTreeMap<String, usize> = Default::default();
    // (radius at the base, height of the apex over it, apex up or down)
    for (rb, hh) in [(1.0, 2.0), (2.0, 0.5), (0.3, 3.0)] {
        for part in [None, Some(1.0), Some(2.0), Some(3.5), Some(4.5), Some(5.9)] {
            let verts = vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(rb, 0.0), 0.0), (Point2::new(0.0, hh), 0.0)];
            let rev = match part { None => sweep::Revolution::Full, Some(t) => sweep::Revolution::Partial(t) };
            let name = format!("cone r{rb} h{hh} {part:?}");
            let body = match std::panic::catch_unwind(|| sweep::test_support::revolved_about_y(verts, rev, tol)) { Ok(b) => b, Err(_) => { println!("SKIP {name}"); continue; } };
            let body = sweep::test_support::finished("cone", body, tol);
            let points: Vec<(topo::VertexKey, V3)> = body.vertex_points().map(|(k, p)| (k, [p.x, p.y, p.z])).collect();
            let apex = [0.0, hh, 0.0];
            let Some(&(vk, _)) = points.iter().find(|(_, p)| norm(sub(*p, apex)) < 1e-9) else { println!("SKIP {name}: no apex vertex"); continue; };
            let ruling = |phi: f64| unit([rb * phi.cos(), -hh, -rb * phi.sin()]);
            let phi_of = |d: V3| { let mut a = (-d[2]).atan2(d[0]); if a < -1e-9 { a += std::f64::consts::TAU; } a };
            let is_axis = |d: V3| d[0].abs() < 1e-9 && d[2].abs() < 1e-9;
            let mut normals: Vec<(String, V3)> = Vec::new();
            let mut s = 11u64;
            let mut rnd = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((s >> 11) as f64) / ((1u64 << 53) as f64) * 2.0 - 1.0 };
            for j in 0..60 { let n = [rnd(), rnd(), rnd()]; if norm(n) > 0.2 { normals.push((format!("random {j}"), unit(n))); } }
            for j in 0..16 {
                let phi = 0.37 * (j as f64) + 0.0;
                let d = ruling(phi);
                // the cone's normal along that ruling: the plane grazes it there
                let tang = [-phi.sin(), 0.0, -phi.cos()];
                let nrm = unit(cross(tang, d));
                normals.push((format!("grazes the ruling at {phi:.2}"), nrm));
                normals.push((format!("grazes the ruling at {phi:.2}, reversed"), mul(nrm, -1.0)));
                for t in 1..6 { let ang = (t as f64) * 0.5; normals.push((format!("holds the ruling at {phi:.2} turned {ang}"), add(mul(nrm, ang.cos()), mul(tang, ang.sin())))); }
            }
            for j in 0..8 { let ang = 0.4 * (j as f64); normals.push((format!("holds the axis {j}"), [ang.cos(), 0.0, ang.sin()])); }
            normals.push(("across the axis".into(), [0.0, 1.0, 0.0]));
            normals.push(("across the axis, reversed".into(), [0.0, -1.0, 0.0]));
            // planes that hold an edge's ruling exactly
            for ph in [0.0, part.unwrap_or(0.0)] {
                let d = ruling(ph); let tang = [-ph.sin(), 0.0, -ph.cos()]; let nrm = unit(cross(tang, d));
                for t in 0..12 { let ang = (t as f64) * std::f64::consts::TAU / 12.0; normals.push((format!("holds the edge ruling at {ph:.2} turned {t}/12"), add(mul(nrm, ang.cos()), mul(tang, ang.sin())))); }
            }
            for (what, nrm) in normals {
                let label = format!("{name} plane {what} n={nrm:?}");
                let plane = topo::test_support::split_plane(Point3::new(apex[0], apex[1], apex[2]), Vec3::new(nrm[0], nrm[1], nrm[2]), tol);
                let sides = match topo::vertex_sides(&body, &plane, tol) { Ok((s, _)) => s, Err(e) => { *refusals.entry(format!("sides {:.50}", format!("{e:?}"))).or_default() += 1; refused += 1; continue; } };
                let hood = match classify_neighborhood(&body, &plane, &sides, vk, band) { Ok(h) => h, Err(e) => { *refusals.entry(format!("{:.60}", format!("{e:?}"))).or_default() += 1; refused += 1; continue; } };
                read += 1;
                let reals: Vec<usize> = (0..hood.len()).filter(|&j| hood[j].real).collect();
                let dir_of = |he| {
                    let h = body.get_half_edge(he).unwrap();
                    let far = body.get_half_edge(h.next).unwrap().start;
                    unit(sub(points.iter().find(|(k, _)| *k == far).unwrap().1, apex))
                };
                for (qi, &j) in reals.iter().enumerate() {
                    let j2 = reals[(qi + 1) % reals.len()];
                    let (dx, dy) = (dir_of(hood[j].he), dir_of(hood[j2].he));
                    let mut between = Vec::new();
                    let mut t = (j + 1) % hood.len();
                    while t != j2 { between.push(Some(hood[t].class)); t = (t + 1) % hood.len(); if between.len() > 8 { break; } }
                    let (sx, sy) = (side(dot(nrm, dx)), side(dot(nrm, dy)));
                    let got = collapse([sx].into_iter().chain(between.iter().copied()).chain([sy]));
                    let m = 4000;
                    let dirs: Vec<V3> = if is_axis(dx) || is_axis(dy) {
                        (1..m).map(|j| { let t = (j as f64) / (m as f64); unit(add(mul(dx, 1.0 - t), mul(dy, t))) }).collect()
                    } else {
                        let (a, b) = (phi_of(dx), phi_of(dy));
                        let (a, b) = if reals.len() == 1 { (a, a + std::f64::consts::TAU) } else { (a, b) };
                        (1..m).map(|j| ruling(a + (b - a) * (j as f64) / (m as f64))).collect()
                    };
                    let want = collapse([sx].into_iter().chain(dirs.iter().map(|&d| side(dot(nrm, d)))).chain([sy]));
                    let mut rev = want.clone(); rev.reverse();
                    let same = got == want || (reals.len() == 1 && got == rev);
                    if !same {
                        bad.push(format!("{label}: corner {dx:?}->{dy:?}: kernel {got:?} (between {between:?}), fan {want:?}; hood {:?}", hood.iter().map(|b| (b.real, b.class)).collect::<Vec<_>>()));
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
