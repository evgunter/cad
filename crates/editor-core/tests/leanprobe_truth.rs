//! REVIEW PROBE (never merged): the run of a face, measured here without
//! `lean.rs`: steepest lines marched on the carrier by this file's own
//! formulas, and counted where they are on the face's mesh.
#![allow(clippy::all, clippy::pedantic, dead_code)]

use std::collections::HashMap;

use geom::{Surface, SurfaceKind};
use geom_core::{Point3, Tol, Vec3};

use crate::zoo::carrier_normal;

/// The point of the carrier nearest `x`, by this file's own formulas.
pub fn project(s: &Surface<f64>, x: Point3<f64>) -> Option<Point3<f64>> {
    let frame = s.frame()?;
    let (o, a) = (frame.origin(), frame.axis());
    let d = x - o;
    let h = d.dot(a);
    let out = d - a * h;
    let rho = out.norm();
    Some(match s {
        Surface::Plane { .. } => x - a * h,
        Surface::Cylinder { radius, .. } => {
            if rho < 1e-12 {
                return None;
            }
            o + a * h + out * (radius.get() / rho)
        }
        Surface::Sphere { radius, .. } => {
            let l = d.norm();
            if l < 1e-12 {
                return None;
            }
            o + d * (radius.get() / l)
        }
        Surface::Cone { half_angle, .. } => {
            if rho < 1e-12 {
                return None;
            }
            let (sn, cs) = half_angle.sin_cos();
            let l = rho * sn + h.abs() * cs;
            o + out * (l * sn / rho) + a * (l * cs * h.signum())
        }
        Surface::Torus { ring, .. } => {
            if rho < 1e-12 {
                return None;
            }
            let c = o + out * (ring.major_radius() / rho);
            let t = x - c;
            let l = t.norm();
            if l < 1e-12 {
                return None;
            }
            c + t * (ring.minor_radius() / l)
        }
        _ => return None,
    })
}

pub struct FaceMesh {
    pub face: topo::FaceKey,
    pub kind: SurfaceKind,
    pub surface: Surface<f64>,
    pub same_sense: bool,
    /// The material normal is this times the carrier's.
    pub sign: f64,
    pub tris: Vec<[Point3<f64>; 3]>,
    pub verts: Vec<Point3<f64>>,
    grid: HashMap<[i64; 3], Vec<u32>>,
    cell: f64,
    pub lo: [f64; 3],
    pub hi: [f64; 3],
    pub diam: f64,
    pub chordal: f64,
}

fn arr(p: Point3<f64>) -> [f64; 3] {
    [p.x, p.y, p.z]
}

/// The distance from `p` to the triangle.
fn tri_distance(p: Point3<f64>, [a, b, c]: [Point3<f64>; 3]) -> f64 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return ap.norm();
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return bp.norm();
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return (p - (a + ab * v)).norm();
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return cp.norm();
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return (p - (a + ac * w)).norm();
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (p - (b + (c - b) * w)).norm();
    }
    let denom = 1.0 / (va + vb + vc);
    let (v, w) = (vb * denom, vc * denom);
    (p - (a + ab * v + ac * w)).norm()
}

pub fn face_meshes(body: &topo::AtRestBody<f64>, chordal: f64) -> Vec<FaceMesh> {
    let mesh = mesh::tessellate(body, chordal, Tol::witness()).expect("the body tessellates");
    let mut all = Vec::new();
    for patch in &mesh.patches {
        let (surface, same_sense) = topo::readback::face_stored_surface(body, patch.face).unwrap();
        let mut sign = 0.0;
        let mut tris = Vec::new();
        let mut verts: Vec<Point3<f64>> = Vec::new();
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        let mut seen = std::collections::BTreeSet::new();
        for t in &patch.triangles {
            let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
            let tn = (b - a).cross(c - a);
            let centre = a + ((b - a) + (c - a)) * (1.0 / 3.0);
            if let Some(nc) = carrier_normal(&surface, centre) {
                sign += tn.dot(nc);
            }
            tris.push([a, b, c]);
            for (i, p) in t.iter().zip([a, b, c]) {
                if seen.insert(*i) {
                    verts.push(p);
                }
                for k in 0..3 {
                    lo[k] = lo[k].min(arr(p)[k]);
                    hi[k] = hi[k].max(arr(p)[k]);
                }
            }
        }
        if tris.is_empty() {
            continue;
        }
        let diam = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt();
        let cell = (diam / 48.0).max(1e-12);
        let slack = 4.0 * chordal;
        let mut grid: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
        for (i, t) in tris.iter().enumerate() {
            let (mut tl, mut th) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for p in t {
                for k in 0..3 {
                    tl[k] = tl[k].min(arr(*p)[k]);
                    th[k] = th[k].max(arr(*p)[k]);
                }
            }
            let c = |x: f64| (x / cell).floor() as i64;
            for x in c(tl[0] - slack)..=c(th[0] + slack) {
                for y in c(tl[1] - slack)..=c(th[1] + slack) {
                    for z in c(tl[2] - slack)..=c(th[2] + slack) {
                        grid.entry([x, y, z]).or_default().push(i as u32);
                    }
                }
            }
        }
        all.push(FaceMesh {
            face: patch.face,
            kind: surface.kind(),
            surface,
            same_sense,
            sign: if sign >= 0.0 { 1.0 } else { -1.0 },
            tris,
            verts,
            grid,
            cell,
            lo,
            hi,
            diam,
            chordal,
        });
    }
    all
}

impl FaceMesh {
    /// The material normal at `x`.
    pub fn normal(&self, x: Point3<f64>) -> Option<Vec3<f64>> {
        carrier_normal(&self.surface, x).map(|n| n * self.sign)
    }

    /// Whether `x`, on the carrier, is within `slack` of the mesh.
    pub fn on_face(&self, x: Point3<f64>, slack: f64) -> bool {
        let c = |v: f64| (v / self.cell).floor() as i64;
        self.grid.get(&[c(x.x), c(x.y), c(x.z)]).is_some_and(|ids| {
            ids.iter()
                .any(|i| tri_distance(x, self.tris[*i as usize]) <= slack)
        })
    }

    fn in_box(&self, x: Point3<f64>) -> bool {
        let m = 0.05 * self.diam + 8.0 * self.chordal;
        (0..3).all(|k| arr(x)[k] >= self.lo[k] - m && arr(x)[k] <= self.hi[k] + m)
    }

    /// **What the steepest line through `start` runs leaning along `e`**,
    /// counted where it is within `slack` of the mesh: the whole of its
    /// part with the sine above zero, both ways from `start`.
    pub fn run_through(&self, start: Point3<f64>, e: Vec3<f64>, h: f64, slack: f64) -> f64 {
        let mut total = 0.0;
        for dir in [1.0, -1.0] {
            let Some(mut x) = project(&self.surface, start) else {
                continue;
            };
            // The way the line went last: a step that turns back has
            // passed the crest, where the line ends.
            let mut went: Option<Vec3<f64>> = None;
            for _ in 0..40_000 {
                let Some(n) = self.normal(x) else { break };
                let s = n.dot(e);
                let t = e - n * s;
                let tl = t.norm();
                if s <= 0.0 || tl < 1e-9 {
                    break;
                }
                if went.is_some_and(|w| w.dot(t) <= 0.0) {
                    break;
                }
                went = Some(t);
                let Some(xm) = project(&self.surface, x + t * (dir * 0.5 * h / tl)) else {
                    break;
                };
                let Some(nm) = self.normal(xm) else { break };
                let sm = nm.dot(e);
                let tm = e - nm * sm;
                let tml = tm.norm();
                if sm <= 0.0 || tml < 1e-9 || tm.dot(t) <= 0.0 {
                    break;
                }
                let Some(x1) = project(&self.surface, x + tm * (dir * h / tml)) else {
                    break;
                };
                if !self.in_box(x1) {
                    break;
                }
                if self.on_face(xm, slack) {
                    total += sm * (x1 - x).norm();
                }
                x = x1;
            }
        }
        total
    }

    /// The greatest [`Self::run_through`] over `starts` of the mesh's
    /// vertices, spread evenly, and where it starts.
    pub fn run(&self, e: Vec3<f64>, starts: usize, h: f64, slack: f64) -> (f64, Point3<f64>) {
        let every = (self.verts.len() / starts.max(1)).max(1);
        let mut best = (0.0, self.verts[0]);
        for v in self.verts.iter().step_by(every) {
            if self.normal(*v).is_none_or(|n| n.dot(e) <= 0.0) {
                continue;
            }
            let got = self.run_through(*v, e, h, slack);
            if got > best.0 {
                best = (got, *v);
            }
        }
        best
    }

    /// **A planar face's run along `e`, exactly as its mesh has it**: the
    /// sine times the longest that a line along the steepest direction is
    /// inside the triangles, over the lines just either side of every
    /// vertex. A face square to the pull has no steepest direction, and
    /// then it is the longest over many directions.
    pub fn plane_run(&self, e: Vec3<f64>) -> f64 {
        let n = self.normal(self.verts[0]).unwrap();
        let s = n.dot(e);
        if s <= 0.0 {
            return 0.0;
        }
        let t = e - n * s;
        if t.norm() < 1e-7 {
            let k = if n.x.abs() < 0.6 {
                Vec3::new(1.0, 0.0, 0.0)
            } else {
                Vec3::new(0.0, 1.0, 0.0)
            };
            let a = n.cross(k);
            let a = a * (1.0 / a.norm());
            let b = n.cross(a);
            return (0..90)
                .map(|i| {
                    let (sn, cs) = (f64::from(i) * core::f64::consts::PI / 90.0).sin_cos();
                    s * self.chord(a * cs + b * sn, n)
                })
                .fold(0.0, f64::max);
        }
        s * self.chord(t * (1.0 / t.norm()), n)
    }

    /// The longest that a line along `u` in the plane is inside the mesh.
    fn chord(&self, u: Vec3<f64>, n: Vec3<f64>) -> f64 {
        let v = n.cross(u);
        let o = self.verts[0];
        let uv = |p: Point3<f64>| ((p - o).dot(u), (p - o).dot(v));
        let tris: Vec<[(f64, f64); 3]> = self.tris.iter().map(|t| t.map(uv)).collect();
        let delta = 1e-9 * self.diam.max(1e-9);
        let mut best = 0.0_f64;
        for p in &self.verts {
            let c0 = uv(*p).1;
            for c in [c0 - delta, c0 + delta] {
                let mut total = 0.0;
                for t in &tris {
                    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                    for k in 0..3 {
                        let (a, b) = (t[k], t[(k + 1) % 3]);
                        if (a.1 - c) * (b.1 - c) <= 0.0 && a.1 != b.1 {
                            let w = (c - a.1) / (b.1 - a.1);
                            let x = a.0 + (b.0 - a.0) * w;
                            lo = lo.min(x);
                            hi = hi.max(x);
                        }
                    }
                    if hi > lo {
                        total += hi - lo;
                    }
                }
                best = best.max(total);
            }
        }
        best
    }
}
