//! Review probes. Shared: operands, the opening, and an audit that shares no code with the
//! kernel's shell (generalized winding numbers of the mesh at random points).
pub use geom_core::{Point2, Point3, Tol, Vec3, WorkAllowance};
pub use sweep::Revolution;
pub use sweep::test_support::{finished, prism, revolved_about_y};
pub use topo::test_support::meeting::{Pose, posed_box};
pub use topo::{AtRestBody, Body, EdgeKey, FaceKey};
use std::panic::{AssertUnwindSafe, catch_unwind};

pub fn tol() -> Tol { Tol::witness() }

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn u(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    pub fn n(&mut self, k: usize) -> usize { (self.next() % k as u64) as usize }
}

pub fn quiet<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|p| {
        let m = p.downcast_ref::<String>().cloned()
            .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap_or_default();
        format!("PANIC {}", m.lines().next().unwrap_or("").chars().take(260).collect::<String>())
    })
}

/// mm outline with bulges, extruded h mm.
pub fn bar(mm: &[(f64, f64, f64)], h: f64) -> AtRestBody<f64> {
    let o = mm.iter().map(|&(x, y, b)| (Point2::new(x * 1e-3, y * 1e-3), b)).collect();
    finished("bar", prism(o, h * 1e-3, tol()), tol())
}
pub fn flatbar(mm: &[(f64, f64)], h: f64) -> AtRestBody<f64> {
    bar(&mm.iter().map(|&(x, y)| (x, y, 0.0)).collect::<Vec<_>>(), h)
}
pub fn rev(mm: &[(f64, f64, f64)], r: Revolution<f64>) -> AtRestBody<f64> {
    let o = mm.iter().map(|&(x, y, b)| (Point2::new(x * 1e-3, y * 1e-3), b)).collect();
    finished("rev", revolved_about_y(o, r, tol()), tol())
}
pub fn redo(b: &Body<f64>) -> AtRestBody<f64> { finished("redo", Body::clone(b), tol()) }

/// The planar faces on the plane through `at` (mm) with normal `n` up to sign.
pub fn on_plane(body: &AtRestBody<f64>, at: [f64; 3], n: [f64; 3]) -> Vec<FaceKey> {
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    let n = n.map(|c| c / l);
    body.faces().map(|(f, _)| f).filter(|&f| match body.face_surface(f) {
        Ok(geom::Surface::Plane { frame }) => {
            let (a, o) = (frame.axis(), frame.origin());
            let off = (o.x - at[0] * 1e-3) * n[0] + (o.y - at[1] * 1e-3) * n[1] + (o.z - at[2] * 1e-3) * n[2];
            (a.x * n[0] + a.y * n[1] + a.z * n[2]).abs() > 1.0 - 1e-10 && off.abs() < 1e-9
        }
        _ => false,
    }).collect()
}

pub fn open(b: &AtRestBody<f64>, f: &[FaceKey], t_mm: f64) -> Result<topo::Shelled<f64>, String> {
    match quiet(|| topo::shell_open(b, t_mm * 1e-3, f, tol(), WorkAllowance::ONE)) {
        Ok(Ok(s)) => Ok(s),
        Ok(Err(e)) => Err(format!("{e}")),
        Err(p) => Err(p),
    }
}
pub fn volume(b: &AtRestBody<f64>) -> f64 {
    topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
        .map(|m| m.enclosure.volume * 1e9).unwrap_or(f64::NAN)
}

pub struct Tri { pub p: Vec<[f64; 3]>, pub t: Vec<[usize; 3]> }
pub fn meshed(b: &AtRestBody<f64>, chord_mm: f64) -> Result<Tri, String> {
    let m = quiet(|| mesh::tessellate(b, chord_mm * 1e-3, tol()))?.map_err(|e| format!("mesh: {e:?}").chars().take(200).collect::<String>())?;
    mesh::validate::check_mesh(&m).map_err(|e| format!("check_mesh: {e:?}"))?;
    let p = m.positions.iter().map(|q| [q.x * 1e3, q.y * 1e3, q.z * 1e3]).collect();
    let t = m.patches.iter().flat_map(|f| f.triangles.iter().map(|t| [t[0] as usize, t[1] as usize, t[2] as usize])).collect();
    Ok(Tri { p, t })
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
impl Tri {
    /// Generalized winding number: how many times the body covers `q`.
    pub fn winding(&self, q: [f64; 3]) -> f64 {
        let mut s = 0.0;
        for t in &self.t {
            let [a, b, c] = t.map(|i| sub(self.p[i], q));
            let (la, lb, lc) = (dot(a, a).sqrt(), dot(b, b).sqrt(), dot(c, c).sqrt());
            let num = dot(a, cross(b, c));
            let den = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
            s += 2.0 * num.atan2(den);
        }
        s / (4.0 * core::f64::consts::PI)
    }
    /// Least distance to the mesh.
    pub fn dist(&self, q: [f64; 3]) -> f64 {
        self.t.iter().map(|t| {
            let [a, b, c] = t.map(|i| self.p[i]);
            tri_dist(q, a, b, c)
        }).fold(f64::INFINITY, f64::min)
    }
    pub fn volume(&self) -> f64 {
        self.t.iter().map(|t| { let [a, b, c] = t.map(|i| self.p[i]); dot(a, cross(b, c)) / 6.0 }).sum()
    }
    /// Points near the mesh: a random triangle's point moved by up to `r`.
    pub fn near(&self, rng: &mut Rng, r: f64) -> [f64; 3] {
        let t = self.t[rng.n(self.t.len())];
        let (mut u, mut v) = (rng.u(), rng.u());
        if u + v > 1.0 { u = 1.0 - u; v = 1.0 - v; }
        let [a, b, c] = t.map(|i| self.p[i]);
        core::array::from_fn(|i| a[i] + u * (b[i] - a[i]) + v * (c[i] - a[i]) + rng.r(-r, r))
    }
    /// How many of `n` near points are covered other than 0 or 1 times.
    pub fn bad(&self, rng: &mut Rng, n: usize, r: f64) -> (usize, Option<([f64; 3], f64)>) {
        let (mut bad, mut at) = (0, None);
        for _ in 0..n {
            let q = self.near(rng, r);
            let w = self.winding(q);
            if !(w.abs() < 0.02 || (w - 1.0).abs() < 0.02) { bad += 1; at = Some((q, w)); }
        }
        (bad, at)
    }
}
fn tri_dist(p: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let n = cross(ab, ac);
    let nn = dot(n, n);
    if nn > 1e-30 {
        let (v, w) = (dot(cross(ap, ac), n) / nn, dot(cross(ab, ap), n) / nn);
        if v >= 0.0 && w >= 0.0 && v + w <= 1.0 { return dot(ap, n).abs() / nn.sqrt(); }
    }
    let seg = |x: [f64; 3], y: [f64; 3]| {
        let d = sub(y, x); let e = sub(p, x);
        let s = (dot(e, d) / dot(d, d).max(1e-300)).clamp(0.0, 1.0);
        let r = [e[0] - s * d[0], e[1] - s * d[1], e[2] - s * d[2]];
        dot(r, r).sqrt()
    };
    seg(a, b).min(seg(b, c)).min(seg(c, a))
}

/// Opens, meshes and audits. `oracle` says whether a point (mm) is in the
/// body, or None where it does not say.
pub fn audit(what: &str, b: &AtRestBody<f64>, f: &[FaceKey], t: f64, want: Option<f64>,
             oracle: Option<&dyn Fn([f64; 3]) -> Option<bool>>) -> Option<AtRestBody<f64>> {
    let start = std::time::Instant::now();
    let s = match open(b, f, t) {
        Ok(s) => s,
        Err(e) => { println!("REFUSE {what} t={t}: {}", e.chars().take(330).collect::<String>()); return None; }
    };
    let ms = start.elapsed().as_secs_f64() * 1e3;
    let v = volume(&s.body);
    let mut out = format!("vol {v:.6} faces {} shells {} {ms:.0}ms", s.body.faces().count(), s.body.shells().count());
    let mut flag = "OK    ";
    if let Some(w) = want { out += &format!(" want {w:.6} d={:.2e}", v - w); if (v - w).abs() > 1e-6 * w { flag = "BADVOL"; } }
    let mut rng = Rng(7);
    match meshed(&s.body, 0.02) {
        Err(e) => { out += &format!(" {e}"); flag = "NOMESH"; }
        Ok(m) => {
            let (bad, at) = m.bad(&mut rng, 600, 0.5 * t);
            if bad > 3 { flag = "WRONG "; out += &format!(" OVERLAP {bad}/600 e.g. {at:?}"); }
            if let Some(o) = oracle {
                let (mut n, mut miss, mut eg) = (0, 0, None);
                for _ in 0..3000 {
                    let q = m.near(&mut rng, 0.7 * t);
                    let Some(inside) = o(q) else { continue };
                    let w = m.winding(q);
                    if (w > 0.5) != inside && m.dist(q) > 0.045 { miss += 1; eg = Some((q, w, inside)); }
                    n += 1;
                }
                out += &format!(" member {miss}/{n}");
                if miss > 0 { flag = "WRONG "; out += &format!(" e.g. {eg:?}"); }
            }
        }
    }
    println!("{flag} {what} t={t}: {out}");
    let body = s.body;
    Some(body)
}

pub fn posed(b: &AtRestBody<f64>, axis: [f64; 3], angle: f64, mm: [f64; 3]) -> Body<f64> {
    use geom_core::{RigidMotion, UnitVec3};
    let at = Point3::new(mm[0] * 1e-3, mm[1] * 1e-3, mm[2] * 1e-3);
    let turn = RigidMotion::rotation(UnitVec3::squared(Vec3::new(axis[0], axis[1], axis[2])), angle).unwrap();
    let turned = b.moved_by(&topo::Isometry::Proper(turn), tol()).expect("turns");
    let by = RigidMotion::squared_about_stated(at, UnitVec3::squared(Vec3::new(0., 0., 1.)), Vec3::new(1., 0., 0.));
    Body::clone(&turned.moved_by(&topo::Isometry::Proper(by), tol()).expect("moves"))
}

/// Sides +x, -x, +y, -y at `w` mm at z = 0, leaning out by `k` a mm.
pub fn frustum(w: [f64; 4], k: [f64; 4], h: f64) -> Option<AtRestBody<f64>> {
    // sides +x,-x,+y,-y at offset w at z = 0, moving out by k per mm.
    let dirs = [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)];
    let mut b = posed_box("slab", [(-0.2, 0.2), (-0.2, 0.2), (0.0, h * 1e-3)], &Pose::rest(), tol());
    for i in 0..4 {
        let (x, y): (f64, f64) = dirs[i];
        let pose = Pose::turn("wall", [-y, x, 0.0], std::f64::consts::FRAC_PI_2 - k[i].atan(), [x * w[i] * 1e-3, y * w[i] * 1e-3, 0.0]);
        let half = posed_box("half", [(-0.4, 0.4), (-0.4, 0.4), (-0.4, 0.0)], &pose, tol());
        let r = quiet(|| topo::intersect(&b, &half, tol())).ok()?.ok()?;
        b = redo(&r.body()?.body);
    }
    Some(b)
}
pub fn fillet_some(b: &AtRestBody<f64>, r: f64, pick: impl Fn([f64; 3], [f64; 3]) -> bool) -> Option<AtRestBody<f64>> {
    let e: Vec<EdgeKey> = b.edges().map(|(e, _)| e).filter(|&e| {
        let (x, y) = b.edge_vertices(e).unwrap();
        let p = |v| { let q = b.vertex_points().find(|(k, _)| *k == v).unwrap().1; [q.x * 1e3, q.y * 1e3, q.z * 1e3] };
        pick(p(x), p(y))
    }).collect();
    let f = quiet(|| sweep::blend::fillet_edges(b, &e, r * 1e-3, tol())).ok()?.ok()?;
    Some(redo(&f.body))
}


type V3 = [f64; 3];
fn lin(a: V3, s: f64, b: V3) -> V3 { [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]] }
/// Whether `p` is in the walls of the rounded frustum opened at z = h, by
/// the definition: some kept face has `p` within `t` in from its own part.
pub fn in_cup(p: V3, w: [f64; 4], k: [f64; 4], h: f64, r: f64, t: f64) -> Option<bool> {
    let dirs = [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]];
    let n: Vec<V3> = (0..4).map(|i| { let l = k[i].hypot(1.0); [dirs[i][0] / l, dirs[i][1] / l, -k[i] / l] }).collect();
    let d: Vec<f64> = (0..4).map(|i| dot(n[i], sub([dirs[i][0] * w[i], dirs[i][1] * w[i], 0.], p))).collect();
    // (depth, normal) of the side nearest `p`.
    let mut near = (0..4).map(|i| (d[i], n[i])).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    if r > 0.0 {
        for (a, b) in [(0, 2), (0, 3), (1, 2), (1, 3)] {
            // the axis is where both depths are r; from it, p lies by
            // (r - d_a, r - d_b) in the two normals' dual frame
            let c = dot(n[a], n[b]);
            let (x, y) = (r - d[a], r - d[b]);
            let (al, be) = ((x - c * y) / (1. - c * c), (y - c * x) / (1. - c * c));
            if al > 0.0 && be > 0.0 {
                let v = lin(n[a].map(|q| q * al), be, n[b]);
                let rho = dot(v, v).sqrt();
                near = (r - rho, v.map(|q| q / rho));
            }
        }
    }
    let (deep, m) = near;
    if deep < 0.0 || p[2] < 0.0 { return Some(false); }
    let foot = p[2] + deep * m[2];
    Some((deep <= t && foot <= h && foot >= 0.0 && deep <= p[2]) || (p[2] <= t && p[2] <= deep) || (p[2] <= t && deep <= t && foot <= h))
}
mod attack;
mod cost;
mod cups;
mod patch;
mod script;
mod survey;
fn main() {
    match std::env::args().nth(1).unwrap_or_default().as_str() {
        "attack" => attack::main(),
        "cost" => cost::main(),
        "cups" => cups::main(),
        "script" => script::main(),
        "survey" => survey::main(),
        other => println!("no such probe: {other}"),
    }
}
