#![allow(warnings, clippy::all)]
use crate::clearance::{Budgets, Embedding, EngineRefusal};
use crate::construction::FaceSurface;
use crate::polyhedron_by_euler_ops::{P, Faces, topology};
use crate::test_support_fixtures::line;
use crate::{FaceKey, FinishedBody as _};
use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Tol, Vec3};
use std::collections::BTreeMap;
type T = f64;
const FACES: &Faces = &[
    ("A", &["A0", "A1", "A2", "P", "T", "A3"]),
    ("bottom", &["B0", "B3", "B2", "B1"]),
    ("front", &["B0", "B1", "A1", "A0"]),
    ("right", &["B1", "B2", "K3", "K2", "A2", "A1"]),
    ("back", &["B2", "B3", "A3", "T", "X2", "K3"]),
    ("left", &["B3", "B0", "A0", "A3"]),
    ("F", &["P", "A2", "K2", "X1", "Q"]),
    ("top", &["X1", "K2", "K3", "X2"]),
    ("W2", &["Q", "X1", "X2", "T"]),
    ("W1", &["P", "Q", "T"]),
];
fn pt(p: P) -> Point3<T> { Point3::new(p[0], p[1], p[2]) }
fn v3(p: P) -> Vec3<T> { Vec3::new(p[0], p[1], p[2]) }
/// r radius, w0/w1 half widths (m), a tooth offset (m), d depth, u0 the chart angle of the notch's line.
fn tooth(r: f64, w0: f64, w1: f64, a: f64, d: f64, u0: f64) -> Result<crate::polyhedron_by_euler_ops::Built<T>, String> {
    let tl = Tol::witness();
    let top = 1.0;
    let c: Vec<(&'static str, P)> = vec![
        ("A0", [-w0, 0.0, 0.0]), ("A1", [w1, 0.0, 0.0]), ("A2", [w1, 0.5, 0.0]), ("P", [0.0, 0.5, 0.0]),
        ("T", [0.0, 1.0, 0.0]), ("A3", [-w0, 1.0, 0.0]),
        ("B0", [-w0, 0.0, -1.0]), ("B1", [w1, 0.0, -1.0]), ("B2", [w1, 1.0, -1.0]), ("B3", [-w0, 1.0, -1.0]),
        ("K2", [w1, 0.5, top]), ("K3", [w1, 1.0, top]), ("X1", [-a, 0.5, top]), ("X2", [0.0, 1.0, top]), ("Q", [-a, 0.5, -d]),
    ];
    let to3 = |[s, v, h]: P| { let t = s / r; let q = (0.5 * t).sin(); [-2.0 * r * q * q + h * t.cos(), (r + h) * t.sin(), v] };
    let loc: BTreeMap<&str, P> = c.iter().copied().collect();
    let corners: Vec<(&'static str, P)> = c.iter().map(|&(n, p)| (n, to3(p))).collect();
    let is_arc = |p: P, q: P| p[2] == 0.0 && q[2] == 0.0 && p[1] == q[1] && p[0] != q[0];
    let spec = |a_: &str, b_: &str| -> geom_brep::EdgeCurveSpec<T> {
        let (p, q) = (loc[a_], loc[b_]);
        if is_arc(p, q) {
            let (n, t0, t1) = if p[0] < q[0] { (1.0, p[0] / r, q[0] / r) } else { (-1.0, -p[0] / r, -q[0] / r) };
            let c = Curve3::circle(pt([-r, 0.0, p[1]]), v3([0.0, 0.0, n]), geom_core::Size::fixture(r), v3([1.0, 0.0, 0.0]));
            geom_brep::EdgeCurveSpec::arc_of_circle(c, t0, t1).expect("a circle")
        } else { line(pt(to3(p)), pt(to3(q))) }
    };
    let mid_of = |a_: &str, b_: &str| { let (p, q) = (loc[a_], loc[b_]);
        if is_arc(p, q) { pt(to3([0.5 * (p[0] + q[0]), p[1], 0.0])) } else { let (x, y) = (to3(p), to3(q)); pt(core::array::from_fn(|i| 0.5 * (x[i] + y[i]))) } };
    let (mut built, edges) = topology(&corners, FACES, &spec);
    let at: BTreeMap<&str, P> = corners.iter().copied().collect();
    for (name, vs) in FACES {
        let surface = if *name == "A" {
            Surface::Cylinder { frame: geom::Frame::new(pt([-r, 0.0, 0.0]), v3([0.0, 0.0, 1.0]), v3([u0.cos(), -u0.sin(), 0.0])), radius: geom::Radius::fixture(r, tl) }
        } else {
            // Newell normal
            let ps: Vec<P> = vs.iter().map(|v| at[v]).collect();
            let (o, mut n) = (ps[0], [0.0; 3]);
            for i in 1..ps.len() - 1 { let e = |k: usize| -> P { core::array::from_fn(|j| ps[k][j] - o[j]) }; let (x, y) = (e(i), e(i + 1));
                n[0] += x[1] * y[2] - x[2] * y[1]; n[1] += x[2] * y[0] - x[0] * y[2]; n[2] += x[0] * y[1] - x[1] * y[0]; }
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt(); let n = n.map(|x| x / l);
            let e: P = core::array::from_fn(|j| ps[ps.len() - 1][j] - o[j]); let k = e[0] * n[0] + e[1] * n[1] + e[2] * n[2];
            let u: P = core::array::from_fn(|j| e[j] - k * n[j]); let lu = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
            Surface::Plane { frame: geom::Frame::new(pt(o), v3(n), v3(u.map(|x| x / lu))) }
        };
        let f = built.faces[name];
        built.body.lifting_rechart_refusals_for_tests(|b| b.set_face_surface(f, FaceSurface::New { surface, sense: geom_brep::FaceSense::of_same_sense(true) })).map_err(|e| format!("surface {name}: {e:?}"))?;
    }
    for (e, a_, b_) in edges {
        let (s1, s2) = crate::readback::edge_sides(&built.body, e).unwrap().surfaces();
        let mut sp = spec(a_, b_);
        sp.description = geom_brep::EdgeDescriptionSpec::Intersection { pair: geom_brep::SurfacePair::new(s1, s2), selector: geom_brep::CurveSelector::Witness(mid_of(a_, b_)) };
        built.body.lifting_rechart_refusals_for_tests(|b| b.set_edge_curve(e, sp, tl)).map_err(|x| format!("edge {a_}-{b_}: {x:?}"))?;
    }
    crate::pcurves::mint_pcurves(&mut built.body, tl).map_err(|e| format!("pcurves: {e:?}"))?;
    Ok(built)
}
#[test]
fn pj_tooth() {
    let g = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (r, u0, a, d) = (g("R", 2e6), g("U0", 6.28), g("A", 0.8e-8), g("D", 1e-6));
    let short = |s: String| s.chars().take(g("CH", 260.0) as usize).collect::<String>();
    let eps = Band::linear(Tol::witness()).unwrap();
    for k in 0..(g("N", 14.0) as i32) {
        let s = f64::from(k) * g("ST", 2e-9);
        let built = match tooth(r, 1.0 + 2.0 * s, 1.0, a, d, u0) { Ok(b) => b, Err(e) => { eprintln!("PJ s {s:.1e} build {}", short(e)); continue; } };
        let budgets = || Budgets { max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: g("MP", 3000.0) as usize };
        let scope = |of: &[&str]| -> Vec<FaceKey> { of.iter().map(|n| built.faces[n]).collect() };
        let geo = crate::geometric(&built.body, Tol::witness());
        let (g3, t3) = match &geo { Ok(_) => (None, "ok".to_owned()), Err(e) => (Some(crate::Geometric::fixture(&built.body)), format!("REFUSED {} first {:?}", e.len(), e.first())) };
        let of = match (&geo, &g3) { (Ok(x), _) => x, (_, Some(x)) => x, _ => unreachable!() };
        eprintln!("PJ s {s:.1e} tier3 {}", short(t3));
        for pair in [["A", "F"], ["A", "W2"], ["A", "W1"]] {
            eprintln!("     {pair:?}: {}", short(format!("{:?}", crate::clearance::embedded(of, scope(&pair), eps, budgets()).verdict)));
        }
        if geo.is_ok() && g("ALL", 1.0) > 0.0 { let all: Vec<FaceKey> = built.body.faces().map(|(k, _)| k).collect();
            eprintln!("     ALL: {}", short(format!("{:?}", crate::clearance::embedded(of, all, eps, budgets()).verdict))); }
    }
}
