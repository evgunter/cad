//! Review probes for PR 10930: a random survey of opened shells against an
//! independent membership oracle. Compiles against the merge base as well.
//!
//! The oracle reads only the OPERAND: its analytic surfaces and its mesh.
//! A point is in a wall when it lies at a depth in `[0, t]` under a kept
//! face, its foot is on that face, and no kept neighbour across a convex
//! edge is nearer. The result is read by the winding number of its mesh.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, dead_code)]

use geom::Surface;
use geom_core::{Angle, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;
use sweep::Revolution;
use sweep::blend::{chamfer_edges, fillet_edges};
use sweep::test_support::{prism, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, EdgeKey, FaceKey};

mod targets;
mod uses;

pub type V = [f64; 3];
pub fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn mul(a: V, k: f64) -> V { [a[0] * k, a[1] * k, a[2] * k] }
pub fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: V) -> f64 { dot(a, a).sqrt() }
pub fn unit(a: V) -> V { mul(a, 1.0 / norm(a)) }
pub fn p3(p: Point3<f64>) -> V { [p.x, p.y, p.z] }
pub fn v3(p: Vec3<f64>) -> V { [p.x, p.y, p.z] }

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn f(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    pub fn n(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    pub fn pick<T: Clone>(&mut self, xs: &[T]) -> T { xs[self.n(xs.len())].clone() }
}

/// The nearest point of the triangle to `p`.
fn near_tri(p: V, [a, b, c]: [V; 3]) -> V {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 { return a; }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 { return b; }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 { return add(a, mul(ab, d1 / (d1 - d3))); }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 { return c; }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 { return add(a, mul(ac, d2 / (d2 - d6))); }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return add(b, mul(sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))));
    }
    let k = 1.0 / (va + vb + vc);
    add(a, add(mul(ab, vb * k), mul(ac, vc * k)))
}
fn dist_seg(p: V, a: V, b: V) -> f64 {
    let d = sub(b, a);
    let l = dot(d, d);
    let s = if l > 0.0 { (dot(sub(p, a), d) / l).clamp(0.0, 1.0) } else { 0.0 };
    norm(sub(p, add(a, mul(d, s))))
}
fn dist_line(p: V, l: &[V]) -> f64 {
    l.windows(2).map(|w| dist_seg(p, w[0], w[1])).fold(f64::INFINITY, f64::min)
}

pub struct Skin { pub tris: BTreeMap<FaceKey, Vec<[V; 3]>>, pub edges: BTreeMap<EdgeKey, Vec<V>>, pub lo: V, pub hi: V }
pub fn skin(body: &AtRestBody<f64>, chord: f64) -> Result<Skin, String> {
    let m = mesh::tessellate(body, chord, Tol::witness()).map_err(|e| format!("{e:?}"))?;
    if let Err(e) = mesh::validate::check_mesh(&m) { return Err(format!("check_mesh {e:?}")); }
    let at = |i: u32| p3(m.positions[i as usize]);
    let mut tris = BTreeMap::new();
    for p in &m.patches {
        tris.entry(p.face).or_insert_with(Vec::new).extend(p.triangles.iter().map(|t| [at(t[0]), at(t[1]), at(t[2])]));
    }
    let edges = m.boundaries.iter().map(|b| (b.edge, b.points.iter().map(|&i| at(i)).collect())).collect();
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in &m.positions { let p = p3(*p); for i in 0..3 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); } }
    Ok(Skin { tris, edges, lo, hi })
}
impl Skin {
    pub fn volume(&self) -> f64 {
        self.tris.values().flatten().map(|[a, b, c]| {
            let o = self.lo;
            dot(sub(*a, o), cross(sub(*b, o), sub(*c, o))) / 6.0
        }).sum()
    }
    /// Winding number and distance.
    pub fn read(&self, p: V) -> (f64, f64) {
        let (mut w, mut near) = (0.0, f64::INFINITY);
        for t in self.tris.values().flatten() {
            let [a, b, c] = t.map(|q| sub(q, p));
            let (la, lb, lc) = (norm(a), norm(b), norm(c));
            let num = dot(a, cross(b, c));
            let den = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
            w += 2.0 * num.atan2(den);
            near = near.min(norm(sub(near_tri(p, *t), p)));
        }
        (w / (4.0 * std::f64::consts::PI), near)
    }
}

/// The signed distance outward of the chart from `p`, and the foot.
fn chart(s: &Surface<f64>, p: V) -> Option<(f64, V)> {
    Some(match s {
        Surface::Plane { frame } => {
            let (o, a) = (p3(frame.origin()), v3(frame.axis()));
            let d = dot(sub(p, o), a);
            (d, sub(p, mul(a, d)))
        }
        Surface::Cylinder { frame, radius } => {
            let (o, a) = (p3(frame.origin()), v3(frame.axis()));
            let q = sub(p, o); let h = dot(q, a); let r = sub(q, mul(a, h)); let l = norm(r);
            (l - radius.get(), add(o, add(mul(a, h), mul(r, radius.get() / l))))
        }
        Surface::Sphere { frame, radius } => {
            let q = sub(p, p3(frame.origin())); let l = norm(q);
            (l - radius.get(), add(p3(frame.origin()), mul(q, radius.get() / l)))
        }
        Surface::Cone { frame, half_angle } => {
            let (o, a) = (p3(frame.origin()), v3(frame.axis()));
            let q = sub(p, o); let h = dot(q, a); let r = sub(q, mul(a, h)); let l = norm(r);
            let (sn, cs) = half_angle.get().sin_cos();
            let up = if h >= 0.0 { 1.0 } else { -1.0 };
            // meridian: ruling (cs, sn), outward normal (-sn, cs)
            let hh = h * up;
            let d = l * cs - hh * sn; let s = hh * cs + l * sn;
            let foot = add(o, add(mul(a, up * s * cs), mul(r, s * sn / l)));
            (d, foot)
        }
        Surface::Torus { frame, .. } => {
            let (big, small) = torus(s)?;
            let (o, a) = (p3(frame.origin()), v3(frame.axis()));
            let q = sub(p, o); let h = dot(q, a); let r = unit(sub(q, mul(a, h)));
            let c = add(o, mul(r, big)); let e = sub(p, c); let l = norm(e);
            (l - small, add(c, mul(e, small / l)))
        }
        _ => return None,
    })
}
fn torus(s: &Surface<f64>) -> Option<(f64, f64)> {
    let t = format!("{s:?}");
    let num = |k: &str| -> Option<f64> {
        let i = t.find(k)? + k.len();
        let rest: String = t[i..].chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit() || ".e-".contains(*c)).collect();
        rest.parse().ok()
    };
    Some((num("major")?, num("minor")?))
}

struct Wall { face: FaceKey, surface: Surface<f64>, out: f64, tris: Vec<[V; 3]> }
struct Joint { a: usize, b: usize, line: Vec<V>, convex: bool, flat: bool }
pub struct Oracle { walls: Vec<Wall>, joints: Vec<Joint>, sides: Vec<(FaceKey, bool, Vec<V>)>, t: f64, fuzz: f64 }
pub enum Say { In, Out, Skip }

impl Oracle {
    pub fn new(body: &AtRestBody<f64>, s: &Skin, open: &[FaceKey], t: f64, fuzz: f64) -> Option<Self> {
        let mut walls = Vec::new();
        for (f, _) in body.faces() {
            if open.contains(&f) { continue; }
            let surface = body.face_surface(f).ok()?.clone();
            let tris = s.tris.get(&f)?.clone();
            // Outward side from the biggest triangle.
            let big = tris.iter().max_by(|x, y| area(x).total_cmp(&area(y)))?;
            let n = unit(cross(sub(big[1], big[0]), sub(big[2], big[0])));
            let c = mul(add(big[0], add(big[1], big[2])), 1.0 / 3.0);
            let e = t * 0.01;
            let (d0, d1) = (chart(&surface, sub(c, mul(n, e)))?.0, chart(&surface, add(c, mul(n, e)))?.0);
            walls.push(Wall { face: f, surface, out: (d1 - d0).signum(), tris });
        }
        let (mut joints, mut sides) = (Vec::new(), Vec::new());
        for (e, line) in &s.edges {
            let rec = body.get_edge(*e)?;
            let of = |he| { let l = body.get_half_edge(he).unwrap().parent_loop; body.get_loop(l).unwrap().face };
            let (fa, fb) = (of(rec.he_plus), of(rec.he_minus));
            for (f, g) in [(fa, fb), (fb, fa)] { if f != g { sides.push((f, open.contains(&g), line.clone())); } }
            let (Some(a), Some(b)) = (walls.iter().position(|w| w.face == fa), walls.iter().position(|w| w.face == fb)) else { continue };
            if a == b { continue; }
            let k = line.len() / 2;
            let m = mul(add(line[k - 1], line[k]), 0.5);
            let dir = unit(sub(line[k], line[k - 1]));
            let n = |w: &Wall| -> Option<V> {
                // a step off the surface each way and its foot give the normal
                let h = t * 1e-3;
                let g: Vec<f64> = (0..3).map(|i| { let mut q = m; q[i] += h; let mut r = m; r[i] -= h;
                    (chart(&w.surface, q).unwrap().0 - chart(&w.surface, r).unwrap().0) * w.out }).collect();
                Some(unit([g[0], g[1], g[2]]))
            };
            let (na, nb) = (n(&walls[a])?, n(&walls[b])?);
            // he_plus runs with the line and its face lies to its left.
            let into_a = cross(na, dir);
            let lean = dot(into_a, nb);
            joints.push(Joint { a, b, line: line.clone(), convex: lean < 0.0, flat: norm(cross(na, nb)) < 1e-4 });
        }
        Some(Self { walls, joints, sides, t, fuzz })
    }
    /// Whether the nearest edge of wall `o` to `foot` is one that an opened
    /// face has the other side of.
    fn past_rim(&self, o: usize, foot: V) -> bool {
        let (mut rim, mut other) = (f64::INFINITY, f64::INFINITY);
        for (f, open, line) in &self.sides {
            if *f != self.walls[o].face { continue; }
            let d = dist_line(foot, line);
            if *open { rim = rim.min(d); } else { other = other.min(d); }
        }
        rim <= other
    }
    /// Which walls take `p`: the wall, its depth and the foot.
    pub fn why(&self, p: V) -> String {
        self.walls.iter().enumerate().filter_map(|(i, w)| { let (d, f) = chart(&w.surface, p)?; let d = -d * w.out;
            (d > -self.t && d < 2.0 * self.t).then(|| format!("[{i} {:?} d {:.4} foot {:.3?} on {} joints {:?}]", w.surface.kind(), d * 1e3, mul(f, 1e3),
                w.tris.iter().any(|tr| norm(sub(near_tri(f, *tr), f)) < self.fuzz),
                self.joints.iter().filter(|j| j.a == i || j.b == i).map(|j| (if j.a == i { j.b } else { j.a }, j.convex)).collect::<Vec<_>>())) }).collect::<Vec<_>>().join(" ")
    }
    pub fn say(&self, p: V) -> Say {
        let t = self.t;
        let read: Vec<Option<(f64, V)>> = self.walls.iter().map(|w| chart(&w.surface, p).map(|(d, f)| (-d * w.out, f))).collect();
        let on = |i: usize, foot: V| -> bool {
            self.walls[i].tris.iter().any(|tr| norm(sub(near_tri(foot, *tr), foot)) < self.fuzz)
        };
        let (mut skip, mut unsure) = (false, false);
        for (i, r) in read.iter().enumerate() {
            let Some((d, foot)) = r else { return Say::Skip };
            if *d < 0.0 || *d > t || !on(i, *foot) { continue; }
            // A convex neighbour that is nearer owns the point.
            let mut owned = true;
            for j in self.joints.iter().filter(|j| (j.a == i || j.b == i) && j.convex && !j.flat) {
                let o = if j.a == i { j.b } else { j.a };
                let (dd, of) = read[o].unwrap();
                if dd < *d && dist_line(p, &j.line) < 4.0 * t {
                    owned = false;
                    // A curved neighbour's distance says nothing past its face,
                    // nor does a plane's from outside it.
                    if (dd < 0.0 || !matches!(self.walls[o].surface, Surface::Plane { .. }) || !self.past_rim(o, of)) && !on(o, of) { unsure = true; }
                }
            }
            if owned { return Say::In; }
        }
        for j in self.joints.iter().filter(|j| !j.convex && !j.flat) {
            let ((da, _), (db, _)) = (read[j.a].unwrap(), read[j.b].unwrap());
            if da.max(db) < 0.0 || da.max(db) > t { continue; }
            let far = dist_line(p, &j.line);
            if far > 6.0 * t { continue; }
            // Inside the mitre of a re-entrant edge: in, away from its ends.
            // Its foot on the deeper of the two lies past the edge.
            let (o, u) = if da >= db { (j.a, j.b) } else { (j.b, j.a) };
            let foot = read[o].unwrap().1;
            if -chart(&self.walls[u].surface, foot).unwrap().0 * self.walls[u].out < -1e-9 { continue; }
            let ends = norm(sub(p, j.line[0])).min(norm(sub(p, j.line[j.line.len() - 1])));
            if ends < 1.0001 * far + 1e-12 { skip = true; } else { 
                // past both faces' feet
                return Say::In; }
        }
        if skip || unsure { Say::Skip } else { Say::Out }
    }
}
fn area([a, b, c]: &[V; 3]) -> f64 { norm(cross(sub(*b, *a), sub(*c, *a))) }

pub fn rest(b: Body<f64>) -> Result<AtRestBody<f64>, String> {
    topo::finish(topo::Built::of(b), Tol::witness()).map_err(|e| format!("operand: {e:?}"))
}
pub fn open(b: &AtRestBody<f64>, t: f64, f: &[FaceKey]) -> Result<topo::Shelled<f64>, topo::ShellError<f64>> {
    topo::shell_open(b, t, f, Tol::witness(), geom_core::WorkAllowance::ONE)
}
pub fn vol(b: &AtRestBody<f64>) -> Result<(f64, f64), String> {
    let tol = Tol::witness();
    topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).map(|m| (m.enclosure.volume, m.enclosure.volume_pad)).map_err(|e| format!("{e:?}"))
}

/// Faces grouped by the surface record they wear.
pub fn charts(b: &AtRestBody<f64>) -> Vec<Vec<FaceKey>> {
    let mut by: Vec<(_, Vec<FaceKey>)> = Vec::new();
    for (k, f) in b.faces() {
        match by.iter_mut().find(|(s, _)| *s == f.surface) { Some((_, v)) => v.push(k), None => by.push((f.surface, vec![k])) }
    }
    by.into_iter().map(|(_, v)| v).collect()
}

fn mm(ps: &[(f64, f64, f64)], sc: f64) -> Vec<(Point2<f64>, f64)> {
    ps.iter().map(|&(x, y, b)| (Point2::new(x * 1e-3 * sc, y * 1e-3 * sc), b)).collect()
}
/// A frustum about `z` at `(x, y)` from `z0` up by `h`, of radii `a` and `b`.
pub fn frustum(a: f64, b: f64, h: f64, at: V, sc: f64) -> Result<AtRestBody<f64>, String> {
    let tol = Tol::witness();
    let c = rest(revolved_about_y(mm(&[(0., 0., 0.), (a, 0., 0.), (b, h, 0.), (0., h, 0.)], sc), Revolution::Full, tol))?;
    // The body's y goes up.
    let m = RigidMotion::squared(Point3::new(at[0] * 1e-3 * sc, at[1] * 1e-3 * sc, at[2] * 1e-3 * sc), Vec3::new(0.0, -1.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let c = c.moved_by(&topo::Isometry::Proper(m), tol).map_err(|e| format!("{e:?}"))?;
    let s = skin(&c, 1e-4 * sc)?;
    if (s.lo[2] - at[2] * 1e-3 * sc).abs() > 1e-9 * sc { return Err(format!("frustum upside down {:?} {:?}", s.lo, s.hi)); }
    Ok(c)
}
/// The edges that climb.
pub fn climbing(b: &Body<f64>, u: f64) -> Vec<EdgeKey> {
    let at: BTreeMap<_, _> = b.vertex_points().collect();
    b.edges().map(|(k, _)| k).filter(|&e| { let (p, q) = b.edge_vertices(e).unwrap(); (at[&p].z - at[&q].z).abs() > 5.0 * u }).collect()
}
pub fn verticals(b: &Body<f64>) -> Vec<EdgeKey> {
    let at: BTreeMap<_, _> = b.vertex_points().collect();
    b.edges().map(|(k, _)| k).filter(|&e| { let (p, q) = b.edge_vertices(e).unwrap(); let (p, q) = (at[&p], at[&q]);
        (p.x - q.x).hypot(p.y - q.y) < 1e-9 && (p.z - q.z).abs() > 1e-9 }).collect()
}
pub fn drafted(b: &AtRestBody<f64>, walls: &[FaceKey], deg: f64, z: f64) -> Result<AtRestBody<f64>, String> {
    let d = topo::Draft { pull: UnitVec3::exact_z(), neutral: topo::NeutralPlane { origin: Point3::new(0.0, 0.0, z), normal: UnitVec3::exact_z() }, angle: Angle::radians(deg.to_radians()) };
    topo::draft_faces(b, walls, d, Tol::witness()).map(|d| d.body).map_err(|e| format!("draft: {e}"))
}
/// The side faces: not a plane square to z.
pub fn sides(b: &AtRestBody<f64>) -> Vec<FaceKey> {
    b.faces().map(|(k, _)| k).filter(|&k| !matches!(b.face_surface(k), Ok(Surface::Plane { frame }) if frame.axis().z.abs() > 0.9999)).collect()
}
pub fn below(b: &AtRestBody<f64>, at: V, n: V) -> Result<AtRestBody<f64>, String> {
    let n = unit(n);
    let plane = topo::SplitPlane { origin: Point3::new(at[0], at[1], at[2]), normal: UnitVec3::squared(Vec3::new(n[0], n[1], n[2])) };
    match topo::split(b, &plane, Tol::witness()).map_err(|e| format!("split: {e}"))?.below {
        topo::SplitPart::Body(b) => Ok(b), topo::SplitPart::Empty => Err("split: empty".into()),
    }
}

const POLYS: &[(&str, &[(f64, f64)])] = &[
    ("rect", &[(0., 0.), (60., 0.), (60., 40.), (0., 40.)]),
    ("penta", &[(0., 0.), (50., -8.), (66., 24.), (30., 48.), (-9., 30.)]),
    ("tri", &[(0., 0.), (60., 0.), (22., 45.)]),
    ("ell", &[(0., 0.), (60., 0.), (60., 24.), (28., 24.), (28., 50.), (0., 50.)]),
    ("notch", &[(0., 0.), (60., 0.), (60., 40.), (42., 40.), (35., 18.), (20., 18.), (16., 40.), (0., 40.)]),
    ("dee", &[(0., 0.), (40., 0.), (40., 40.), (0., 40.)]),
];

pub fn make(fam: &str, r: &mut Rng, sc: f64) -> Result<(String, AtRestBody<f64>), String> {
    let tol = Tol::witness();
    let u = 1e-3 * sc;
    match fam {
        // A prism, some of its upright edges rounded, some walls drafted.
        "P" => {
            let (name, poly) = r.pick(POLYS);
            let mut ps: Vec<_> = poly.iter().map(|&(x, y)| (x, y, 0.0)).collect();
            if name == "dee" { ps[1].2 = r.pick(&[1.0, 0.4, -0.3]); }
            let h = r.pick(&[12.0, 30.0]);
            let mut b = rest(prism(mm(&ps, sc), h * u, tol))?;
            let mut what = format!("{name} h{h}");
            for _ in 0..r.n(3) {
                let mut w = sides(&b);
                if r.n(2) == 0 { w.retain(|_| r.n(2) == 0); }
                if w.is_empty() { continue; }
                let a = r.pick(&[1.0, 3.0, 5.0, 12.0, -1.0, -3.0, -5.0, -12.0]);
                b = drafted(&b, &w, a, 0.0)?;
                what += &format!(" d{a}x{}", w.len());
            }
            if r.n(2) == 0 {
                let mut es = climbing(&b, u);
                if r.n(2) == 0 { es.retain(|_| r.n(2) == 0); }
                if !es.is_empty() {
                    let rad = r.pick(&[3.0, 5.0]);
                    b = fillet_edges(&b, &es, rad * u, tol).map_err(|e| format!("fillet: {e}"))?.body;
                    what += &format!(" r{rad}x{}", es.len());
                }
            }
            Ok((what, b))
        }
        // A block with a random set of edges rounded or chamfered.
        "R" => {
            let mut b = rest(prism(mm(&[(0., 0., 0.), (60., 0., 0.), (60., 40., 0.), (0., 40., 0.)], sc), 30.0 * u, tol))?;
            let all: Vec<EdgeKey> = b.edges().map(|(k, _)| k).collect();
            let at: BTreeMap<_, _> = b.vertex_points().collect();
            let mode = r.n(7);
            let mid = |e: EdgeKey| { let (p, q) = b.edge_vertices(e).unwrap(); (at[&p].z + at[&q].z) / 2.0 / u };
            let es: Vec<EdgeKey> = match mode {
                0 => all.clone(),
                1 => all.iter().copied().filter(|&e| mid(e) > 29.0).collect(),
                2 => all.iter().copied().filter(|&e| (mid(e) - 15.0).abs() < 1.0).collect(),
                3 => all.iter().copied().filter(|&e| mid(e) > 14.0).collect(),
                _ => all.iter().copied().filter(|_| r.n(3) == 0).collect(),
            };
            if es.is_empty() { return Err("no edges".into()); }
            let rad = r.pick(&[1.5, 4.0, 8.0]);
            let ch = r.n(3) == 0;
            b = if ch { chamfer_edges(&b, &es, rad * u, tol).map_err(|e| format!("chamfer: {e}"))?.body }
                else { fillet_edges(&b, &es, rad * u, tol).map_err(|e| format!("fillet: {e}"))?.body };
            Ok((format!("block mode{mode} {} {rad}x{}", if ch { "ch" } else { "r" }, es.len()), b))
        }
        // A profile turned about y.
        "V" => {
            let n = 1 + r.n(3);
            let mut ps = vec![(0.0, 0.0, 0.0)];
            let mut y = 0.0;
            let bore = r.n(3) == 0;
            let x0 = r.r(12.0, 25.0);
            ps.push((x0, 0.0, if r.n(2) == 0 { r.r(-0.3, 0.6) } else { 0.0 }));
            for _ in 0..n {
                y += r.r(8.0, 20.0);
                let b = if r.n(3) == 0 { r.r(-0.3, 0.6) } else { 0.0 };
                let x = if r.n(3) == 0 { ps.last().unwrap().0 } else { r.r(8.0, 30.0) };
                ps.push((x, y, b));
            }
            ps.last_mut().unwrap().2 = 0.0;
            if bore { let k = r.r(2.0, 7.0); ps[0].0 = k; ps.push((k, y, 0.0)); } else { ps.push((0.0, y, 0.0)); }
            let rev = match r.n(3) { 0 => Revolution::Partial(r.r(0.8, 5.5)), 1 => Revolution::Partial(std::f64::consts::PI), _ => Revolution::Full };
            let what = format!("turned {ps:.2?} {rev:?}");
            let b = catch_unwind(AssertUnwindSafe(|| revolved_about_y(mm(&ps, sc), rev, tol))).map_err(|_| "revolve".to_string())?;
            Ok((what, rest(b)?))
        }
        // A plate or block with holes, pockets and bosses.
        "H" => {
            let h = r.pick(&[10.0, 25.0]);
            let mut b = rest(prism(mm(&[(0., 0., 0.), (60., 0., 0.), (60., 40., 0.), (0., 40., 0.)], sc), h * u, tol))?;
            let mut what = format!("block h{h}");
            for k in 0..1 + r.n(2) {
                let (cx, cy) = (15.0 + 28.0 * k as f64 + r.r(-3., 3.), r.r(13., 27.));
                let kind = r.n(4);
                let round = r.n(2) == 0;
                let s = r.r(3.0, 8.0);
                let ps = if round { vec![(cx - s, cy, 1.0), (cx + s, cy, 1.0)] } else { vec![(cx - s, cy - s, 0.), (cx + s, cy - s, 0.), (cx + s, cy + s, 0.), (cx - s, cy + s, 0.)] };
                let (z0, dz) = match kind { 0 => (-5.0, h + 10.0), 1 => (h * 0.5, h), 2 => (h * 0.5, h * 0.5 + 9.0), _ => (h * 0.4, h) };
                let mut tool = rest(prism_at(mm(&ps, sc), z0 * u, dz * u, tol))?;
                let a = r.pick(&[0.0, 0.0, 6.0, -6.0]);
                if a != 0.0 && round { tool = frustum(s, s + dz * f64::tan(f64::to_radians(a)), dz, [cx, cy, z0], sc)?; }
                else if a != 0.0 { let w = sides(&tool); tool = drafted(&tool, &w, a, h * u)?; }
                what += &format!(" {}{}{a}@{cx:.1},{cy:.1} s{s:.1}", ["hole", "pocket", "boss", "pocket"][kind], if round { "O" } else { "Q" });
                let made = if kind == 2 { topo::union(&b, &tool, tol) } else { topo::subtract(&b, &tool, tol) };
                b = made.map_err(|e| format!("bool: {e}"))?.body().ok_or("empty")?.body.clone();
            }
            Ok((what, b))
        }
        // A bar cut on a slant.
        "S" => {
            let kind = r.n(4);
            let deg = r.pick(&[1.0, 10.0, 25.0, 40.0]);
            let az = r.r(0.0, 6.28);
            let k = f64::tan(f64::to_radians(deg));
            let n = [k * az.cos(), k * az.sin(), 1.0];
            let (what, b) = match kind {
                0 => ("cyl", rest(prism(mm(&[(-15., 0., 1.0), (15., 0., 1.0)], sc), 80.0 * u, tol))?),
                1 => { let b = rest(prism(mm(&[(-20., -15., 0.), (20., -15., 0.), (20., 15., 0.), (-20., 15., 0.)], sc), 80.0 * u, tol))?; let e = verticals(&b);
                    ("rbox", fillet_edges(&b, &e, 5.0 * u, tol).map_err(|e| format!("fillet: {e}"))?.body) }
                2 => { let a = r.pick(&[7.0, -7.0]); ("cone", frustum(16.0, 16.0 + a, 80.0, [0.; 3], sc)?) }
                _ => ("half", rest(prism(mm(&[(-15., 0., 1.0), (15., 0., 0.0)], sc), 80.0 * u, tol))?),
            };
            Ok((format!("{what} cut {deg} az{az:.2}"), below(&b, [0., 0., 35.0 * u], n)?))
        }
        // A block with random planes cut off it.
        "C" => {
            let mut b = rest(prism(mm(&[(-25., -20., 0.), (25., -20., 0.), (25., 20., 0.), (-25., 20., 0.)], sc), 35.0 * u, tol))?;
            let n = 1 + r.n(5);
            for _ in 0..n {
                let v = unit([r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.)]);
                let d = r.r(12.0, 24.0);
                b = below(&b, [v[0] * d * u, v[1] * d * u, (17.5 + v[2] * d) * u], v)?;
            }
            Ok((format!("poly {n} cuts"), b))
        }
        _ => Err("family".into()),
    }
}

pub struct Checked { pub twice: usize, pub vol: (f64, f64), pub tried: usize, pub skipped: usize, pub wrong: Vec<(V, bool)>, pub mesh: String, pub meshvol: f64 }
/// The result against the oracle.
pub fn check(b: &AtRestBody<f64>, res: &AtRestBody<f64>, open: &[FaceKey], t: f64, sc: f64, n: usize, r: &mut Rng) -> Checked {
    let v = vol(res).unwrap_or((f64::NAN, 0.0));
    let mut out = Checked { twice: 0, vol: v, tried: 0, skipped: 0, wrong: Vec::new(), mesh: "ok".into(), meshvol: f64::NAN };
    let chord = 1e-5 * sc;
    let (sb, sr) = match (skin(b, chord), skin(res, chord)) { (Ok(a), Ok(b)) => (a, b), (Err(e), _) => { out.mesh = format!("OPERAND {e}"); return out; } (_, Err(e)) => { out.mesh = e; return out; } };
    out.meshvol = sr.volume();
    let Some(o) = Oracle::new(b, &sb, open, t, 1.6 * chord) else { out.mesh = "no oracle".into(); return out; };
    // Points beside the opening's edges, and anywhere.
    let mut rim: Vec<Vec<V>> = Vec::new();
    for (e, line) in &sb.edges {
        let rec = b.get_edge(*e).unwrap();
        let of = |he| { let l = b.get_half_edge(he).unwrap().parent_loop; b.get_loop(l).unwrap().face };
        if open.contains(&of(rec.he_plus)) != open.contains(&of(rec.he_minus)) { rim.push(line.clone()); }
    }
    for k in 0..n {
        let p = if k % 4 == 0 || rim.is_empty() {
            let m = 0.05; [0, 1, 2].map(|i| { let w = sb.hi[i] - sb.lo[i]; r.r(sb.lo[i] - m * w, sb.hi[i] + m * w) })
        } else {
            let l = &rim[r.n(rim.len())];
            let q = if k % 4 == 1 { if r.n(2) == 0 { l[0] } else { l[l.len() - 1] } } else { let i = r.n(l.len() - 1); add(l[i], mul(sub(l[i + 1], l[i]), r.f())) };
            add(q, [r.r(-1.6 * t, 1.6 * t), r.r(-1.6 * t, 1.6 * t), r.r(-1.6 * t, 1.6 * t)])
        };
        let (w, near) = sr.read(p);
        if near < 6.0 * chord { continue; }
        let inside = w > 0.5;
        if !(-0.2..1.2).contains(&w) { out.twice += 1; }
        match o.say(p) { Say::Skip => out.skipped += 1, Say::In => { out.tried += 1; if !inside { out.wrong.push((p, true)); } } Say::Out => { out.tried += 1; if inside { out.wrong.push((p, false)); } } }
    }
    if std::env::var("WHY").is_ok() {
        for (p, w) in out.wrong.iter().take(6) { println!("WHY {:?} {w} {}", mul(*p, 1e3), o.why(*p)); }
        for f in open { println!("WHY opened {f:?} {:?}", b.face_surface(*f)); }
    }
    out
}

fn env<T: std::str::FromStr>(k: &str, d: T) -> T { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }

#[test]
fn survey() {
    std::panic::set_hook(Box::new(|_| {}));
    let fams = env("FAM", "P,R,V,H,S,C".to_string());
    let (seed, count, step): (u64, u64, u64) = (env("SEED", 0), env("COUNT", 5), env("STEP", 1));
    let (sc, pts, far): (f64, usize, usize) = (env("SCALE", 1.0), env("PTS", 400), env("FAR", 0));
    for fam in fams.split(',') {
        for s in (0..count).map(|i| seed + i * step) {
            let mut r = Rng(s.wrapping_mul(1_000_003) ^ u64::from(fam.as_bytes()[0]) << 40);
            let made = catch_unwind(AssertUnwindSafe(|| make(fam, &mut r, sc))).unwrap_or(Err("PANIC in make".into()));
            let (what, mut b) = match made { Ok(x) => x, Err(e) => { println!("ROW\t{fam}{s}\t-\t-\tNOBODY\t{}", e.replace(['\n', '\t'], " ")); continue; } };
            if far == 1 {
                let m = RigidMotion::squared(Point3::new(7.3, -5.1, 4.4), Vec3::new(r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.)), Vec3::new(1.0, 0.2, 0.1));
                b = match b.moved_by(&topo::Isometry::Proper(m), Tol::witness()) { Ok(b) => b, Err(e) => { println!("ROW\t{fam}{s}\t-\t-\tNOMOVE\t{e:?}"); continue; } };
            }
            let ch = charts(&b);
            let mut asks: Vec<Vec<usize>> = (0..ch.len()).map(|i| vec![i]).collect();
            while asks.len() > 9 { let k = r.n(asks.len()); asks.remove(k); }
            if ch.len() > 2 { for _ in 0..4 { let k = 2 + r.n(2); let mut a: Vec<usize> = (0..k).map(|_| r.n(ch.len())).collect(); a.sort(); a.dedup(); if a.len() > 1 && !asks.contains(&a) { asks.push(a); } } }
            for a in asks {
                let t = r.pick(&[0.5, 1.0, 2.0, 3.0]) * 1e-3 * sc;
                let faces: Vec<FaceKey> = a.iter().flat_map(|&i| ch[i].clone()).collect();
                let kinds: Vec<_> = a.iter().map(|&i| format!("{:?}", b.face_surface(ch[i][0]).unwrap().kind())).collect();
                let id = format!("{fam}{s}\t{a:?}{}\tt{}", kinds.join("+"), t * 1e3 / sc);
                let mut rr = Rng(r.next());
                let clock = Instant::now();
                let got = catch_unwind(AssertUnwindSafe(|| open(&b, t, &faces)));
                let secs = clock.elapsed().as_secs_f64();
                match got {
                    Err(p) => { let m = p.downcast_ref::<String>().cloned().or(p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(); println!("ROW\t{id}\tPANIC\t{}\t{what}", m.replace(['\n', '\t'], " ")) }
                    Ok(Err(e)) => { let d = format!("{e:?}"); let name: String = d.chars().take_while(|c| c.is_alphanumeric()).collect(); println!("ROW\t{id}\tREFUSED\t{name}: {}\t{what}\t{secs:.3}", e.to_string().replace(['\n', '\t'], " ")) }
                    Ok(Ok(s)) => {
                        let c = catch_unwind(AssertUnwindSafe(|| check(&b, &s.body, &faces, t, sc, pts, &mut rr)));
                        match c { Err(_) => println!("ROW\t{id}\tCHECKPANIC\t\t{what}"), Ok(c) => {
                            let bad = c.wrong.len();
                            let k = (1e3 / sc).powi(3);
                            println!("ROW\t{id}\t{}\tvol {:.6} mesh {:.4} twice {} pts {}/{} skip {} mesh:{}\t{what}\t{secs:.3}\t{:?}", if bad > 0 || c.twice > 0 { "WRONG" } else if c.mesh != "ok" { "NOMESH" } else { "OK" }, c.vol.0 * k, c.meshvol * k, c.twice, bad, c.tried, c.skipped, c.mesh.chars().take(160).collect::<String>(), c.wrong.iter().take(3).map(|(p, w)| (mul(*p, 1e3 / sc), *w)).collect::<Vec<_>>());
                        } }
                    }
                }
            }
        }
    }
}
