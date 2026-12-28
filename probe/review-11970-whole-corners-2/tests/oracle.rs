//! Claim 1: what a corner passes is what its face does. The oracle uses
//! neither `sides_passed` nor the star: points of a small circle about the
//! vertex on each face (closed form), each above or below by coordinates.
#![allow(clippy::all)]
use geom_core::{Point2, Point3, Tol, Vec3};
use probe::*;
use topo::{PlaneSide, classify_neighborhood};

const H: f64 = 2.0;
const R: f64 = 2e-3;
const THR: f64 = 1e-12;

#[derive(Clone, Copy, Debug, PartialEq)]
enum EdgeId { Next, Prev, Strut }

fn side(v: f64) -> Option<PlaneSide> {
    if v > THR { Some(PlaneSide::Above) } else if v < -THR { Some(PlaneSide::Below) } else { None }
}

fn collapse(seq: impl IntoIterator<Item = Option<PlaneSide>>) -> Vec<PlaneSide> {
    let mut out: Vec<PlaneSide> = Vec::new();
    for s in seq.into_iter().flatten() {
        if out.last() != Some(&s) { out.push(s); }
    }
    out
}

struct At<'a> { prof: &'a Profile, i: usize, top: bool }

impl At<'_> {
    fn v(&self) -> V3 { let p = self.prof.pts[self.i].0; [p.0, p.1, if self.top { H } else { 0.0 }] }
    fn z(&self) -> f64 { if self.top { H } else { 0.0 } }
    fn seg_next(&self) -> Seg { self.prof.seg(self.i) }
    fn seg_prev(&self) -> Seg { self.prof.seg(self.i + self.prof.n() - 1) }
    /// The point on edge `e` at arclength `s`.
    fn on_edge(&self, e: EdgeId, s: f64) -> V3 {
        match e {
            EdgeId::Next => { let p = self.seg_next().at(s, true); [p.0, p.1, self.z()] }
            EdgeId::Prev => { let p = self.seg_prev().at(s, false); [p.0, p.1, self.z()] }
            EdgeId::Strut => { let v = self.v(); [v[0], v[1], if self.top { H - s } else { s }] }
        }
    }
    fn tangent(&self, e: EdgeId) -> V3 {
        match e {
            EdgeId::Next => { let t = self.seg_next().leave(true); [t.0, t.1, 0.0] }
            EdgeId::Prev => { let t = self.seg_prev().leave(false); [t.0, t.1, 0.0] }
            EdgeId::Strut => [0.0, 0.0, if self.top { -1.0 } else { 1.0 }],
        }
    }
    /// Points of the circle of radius R on the face between edges `x` and `y`, from `x` to `y`.
    fn face_samples(&self, x: EdgeId, y: EdgeId) -> Vec<V3> {
        use EdgeId::*;
        let m = 2000;
        let mut pts = match (x, y) {
            (Next, Prev) | (Prev, Next) => {
                // the cap: from next ccw (seen from +z) to prev
                let tn = self.seg_next().leave(true);
                let tp = self.seg_prev().leave(false);
                let a0 = tn.1.atan2(tn.0);
                let mut a1 = tp.1.atan2(tp.0);
                // the interior angle: decide by a probe just inside
                while a1 <= a0 + 1e-9 { a1 += std::f64::consts::TAU; }
                // a straight or tangent junction: a1 - a0 may be ~0 or ~2pi; test membership anyway
                let (lo, hi) = (a0 - 0.02, a1 + 0.02);
                let v = self.v();
                let mut out = Vec::new();
                // if the corner is a horn or a whole turn the range above is ambiguous: sample the whole turn
                let whole = (a1 - a0) < 0.05 || (a1 - a0) > std::f64::consts::TAU - 0.05;
                let (lo, hi) = if whole { (a0 + 1e-4, a0 + std::f64::consts::TAU - 1e-4) } else { (lo, hi) };
                for j in 0..=m {
                    let a = lo + (hi - lo) * (j as f64) / (m as f64);
                    let p = (v[0] + R * a.cos(), v[1] + R * a.sin());
                    if self.prof.inside(p) { out.push([p.0, p.1, v[2]]); }
                }
                out
            }
            (Prev, Strut) | (Strut, Prev) => self.wall(self.seg_prev(), false, m),
            (Next, Strut) | (Strut, Next) => self.wall(self.seg_next(), true, m),
            _ => unreachable!(),
        };
        // `pts` run from Next to Prev on the cap, and from the rim edge to the strut on a wall
        let forward = matches!((x, y), (Next, Prev) | (Prev, Strut) | (Next, Strut));
        if !forward { pts.reverse(); }
        pts
    }
    /// The wall on `seg`, from its rim edge to the strut.
    fn wall(&self, seg: Seg, from_a: bool, m: usize) -> Vec<V3> {
        (1..m).map(|j| {
            let phi = std::f64::consts::FRAC_PI_2 * (j as f64) / (m as f64);
            let p = seg.at(R * phi.cos(), from_a);
            let dz = R * phi.sin();
            [p.0, p.1, if self.top { H - dz } else { dz }]
        }).collect()
    }
}

fn normals(at: &At<'_>, seed: u64) -> Vec<(String, V3)> {
    let mut out = Vec::new();
    let ts = [EdgeId::Next, EdgeId::Prev, EdgeId::Strut].map(|e| at.tangent(e));
    let names = ["next", "prev", "strut"];
    for (k, t) in ts.iter().enumerate() {
        // planes that hold this edge's tangent
        let a = unit(cross(*t, if t[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] }));
        let b = cross(*t, a);
        for j in 0..24 {
            let ang = std::f64::consts::TAU * (j as f64) / 24.0 + if j % 2 == 1 { 0.013 } else { 0.0 };
            out.push((format!("holds {} at {j}/24", names[k]), add(mul(a, ang.cos()), mul(b, ang.sin()))));
        }
        for j in 0..3 {
            let o = ts[(k + 1 + j % 2) % 3];
            let c = cross(*t, o);
            if norm(c) > 1e-6 {
                out.push((format!("holds {} and another", names[k]), unit(c)));
                out.push((format!("holds {} and another, reversed", names[k]), mul(unit(c), -1.0)));
            }
        }
    }
    // a simple LCG for random normals
    let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let mut rnd = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((s >> 11) as f64) / ((1u64 << 53) as f64) * 2.0 - 1.0 };
    for j in 0..24 {
        let n = [rnd(), rnd(), rnd()];
        if norm(n) > 0.2 { out.push((format!("random {j}"), unit(n))); }
    }
    out
}

fn key(p: V3) -> [i64; 3] { p.map(|c| (c * 1e7).round() as i64) }

#[test]
fn a_corner_passes_what_its_face_does_on_prisms() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let (mut read, mut refused, mut bad) = (0usize, 0usize, Vec::new());
    let mut refusals: std::collections::BTreeMap<String, usize> = Default::default();
    for (name, prof) in profiles() {
        let verts: Vec<(Point2<f64>, f64)> = prof.pts.iter().map(|&((x, y), b)| (Point2::new(x, y), b)).collect();
        let body = sweep::test_support::prism_at(verts, 0.0, H, tol);
        let body = sweep::test_support::finished(name, body, tol);
        let points: Vec<_> = body.vertex_points().collect();
        for i in 0..prof.n() {
            for top in [true, false] {
                let at = At { prof: &prof, i, top };
                let v = at.v();
                let Some(&(vk, _)) = points.iter().find(|(_, p)| key([p.x, p.y, p.z]) == key(v)) else {
                    panic!("{name}: no vertex at {v:?}");
                };
                for (what, n) in normals(&at, (i * 2 + top as usize) as u64) {
                    let label = format!("{name} corner {i} {} plane {what} n={n:?}", if top { "top" } else { "bottom" });
                    let plane = topo::test_support::split_plane(Point3::new(v[0], v[1], v[2]), Vec3::new(n[0], n[1], n[2]), tol);
                    let sides = match topo::vertex_sides(&body, &plane, tol) {
                        Ok((sides, _)) => sides,
                        Err(e) => { *refusals.entry(format!("sides: {:.40}", format!("{e:?}"))).or_default() += 1; refused += 1; continue; }
                    };
                    let hood = match classify_neighborhood(&body, &plane, &sides, vk, band) {
                        Ok(h) => h,
                        Err(e) => { *refusals.entry(format!("{:.60}", format!("{e:?}"))).or_default() += 1; refused += 1; continue; }
                    };
                    read += 1;
                    // name each real entry's edge by its far vertex
                    let id_of = |he| {
                        let h = body.get_half_edge(he).unwrap();
                        let far = body.get_half_edge(h.next).unwrap().start;
                        let p = points.iter().find(|(k, _)| *k == far).unwrap().1;
                        let far = [p.x, p.y, p.z];
                        let nx = prof.pts[(i + 1) % prof.n()].0;
                        let pv = prof.pts[(i + prof.n() - 1) % prof.n()].0;
                        if key(far) == key([nx.0, nx.1, v[2]]) { EdgeId::Next }
                        else if key(far) == key([pv.0, pv.1, v[2]]) { EdgeId::Prev }
                        else if key(far) == key([v[0], v[1], H - v[2]]) { EdgeId::Strut }
                        else { panic!("{label}: an edge to {far:?}") }
                    };
                    let reals: Vec<usize> = (0..hood.len()).filter(|&j| hood[j].real).collect();
                    if reals.len() != 3 { bad.push(format!("{label}: {} edges", reals.len())); continue; }
                    let edge_side = |e: EdgeId| side(dot(n, sub(at.on_edge(e, R), v)));
                    for (q, &j) in reals.iter().enumerate() {
                        let j2 = reals[(q + 1) % 3];
                        let (x, y) = (id_of(hood[j].he), id_of(hood[j2].he));
                        // the kernel's entries strictly between the two edges
                        let mut between = Vec::new();
                        let mut t = (j + 1) % hood.len();
                        while t != j2 { between.push(Some(hood[t].class)); t = (t + 1) % hood.len(); }
                        let (sx, sy) = (edge_side(x), edge_side(y));
                        let got = collapse([sx].into_iter().chain(between.iter().copied()).chain([sy]));
                        let samples = at.face_samples(x, y);
                        let want = collapse([sx].into_iter().chain(samples.iter().map(|&p| side(dot(n, sub(p, v))))).chain([sy]));
                        if got != want {
                            bad.push(format!("{label}: corner {x:?}->{y:?}: kernel {got:?} (between {between:?}), face {want:?}; hood {:?}", hood.iter().map(|b| (b.real, b.class)).collect::<Vec<_>>()));
                        }
                        // an edge off the plane is on its own side
                        if let Some(s) = sx {
                            if hood[j].class != s {
                                bad.push(format!("{label}: edge {x:?} is {s:?} by its points, kernel {:?}", hood[j].class));
                            }
                        }
                    }
                }
            }
        }
    }
    println!("read {read}, refused {refused}");
    for (k, n) in &refusals { println!("  {n:5}  {k}"); }
    for b in &bad { println!("BAD {b}"); }
    assert!(bad.is_empty(), "{} disagreements", bad.len());
}
