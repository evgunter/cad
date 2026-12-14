//! Throwaway reviewer oracle: shares no logic with mesh::bounds.
use geom_core::Point3;
use mesh::{FacePatch, Mesh};
use slotmap::KeyData;
use std::collections::HashMap;
use topo::{FaceKey, SolidKey};

pub type P = [f64; 3];
pub type T = [P; 3];

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn below(&mut self, n: u64) -> u64 { self.next() % n }
    pub fn unit(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
}

pub fn solid(n: u64) -> SolidKey { SolidKey::from(KeyData::from_ffi(n)) }

/// parts: (solid id, triangles as coordinates). Each triangle gets its own positions (matching is by coordinate).
pub fn mesh_of(parts: &[(u64, Vec<T>)]) -> Mesh {
    let mut positions = Vec::new();
    let mut patches = Vec::new();
    for (i, (s, tris)) in parts.iter().enumerate() {
        let mut triangles = Vec::new();
        for t in tris {
            let b = positions.len() as u32;
            for p in t { positions.push(Point3::new(p[0], p[1], p[2])); }
            triangles.push([b, b + 1, b + 2]);
        }
        patches.push(FacePatch { face: FaceKey::from(KeyData::from_ffi(i as u64 + 1)), solid: solid(*s), triangles });
    }
    Mesh { positions, patches, boundaries: Vec::new(), chordal: 0.25 }
}

fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P, b: P) -> P { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn norm(a: P) -> f64 { dot(a, a).sqrt() }

pub fn winding(tris: &[T], p: P) -> f64 {
    let mut s = 0.0;
    for t in tris {
        let (a, b, c) = (sub(t[0], p), sub(t[1], p), sub(t[2], p));
        let (la, lb, lc) = (norm(a), norm(b), norm(c));
        let num = dot(a, cross(b, c));
        let den = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
        s += 2.0 * num.atan2(den);
    }
    s / (4.0 * std::f64::consts::PI)
}

pub fn balanced(tris: &[T]) -> bool {
    let key = |p: P| p.map(|c| ((c as f32) + 0.0).to_bits());
    let mut m: HashMap<([u32; 3], [u32; 3]), i64> = HashMap::new();
    for t in tris {
        for e in 0..3 {
            let (a, b) = (key(t[e]), key(t[(e + 1) % 3]));
            if a == b { continue; }
            if a < b { *m.entry((a, b)).or_default() += 1 } else { *m.entry((b, a)).or_default() -= 1 }
        }
    }
    m.values().all(|&v| v == 0)
}

/// Oracle for one solid: None = pass; Some(description) = fail.
/// k samples per triangle, offsets eps along the normal.
pub fn oracle(tris: &[T], k: usize, rng: &mut Rng) -> Option<String> {
    if !balanced(tris) { return Some("edge".into()); }
    let scale = tris.iter().flatten().flatten().fold(0.0f64, |m, c| m.max(c.abs())).max(1e-300);
    for (ti, t) in tris.iter().enumerate() {
        let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
        let ln = norm(n);
        if ln == 0.0 { continue; }
        let n = n.map(|c| c / ln);
        for _ in 0..k {
            let (mut u, mut v) = (rng.unit(), rng.unit());
            if u + v > 1.0 { u = 1.0 - u; v = 1.0 - v; }
            let w = 1.0 - u - v;
            if u < 1e-3 || v < 1e-3 || w < 1e-3 { continue; }
            let q: P = core::array::from_fn(|i| w * t[0][i] + u * t[1][i] + v * t[2][i]);
            let eps = 1e-7 * scale;
            let back = winding(tris, core::array::from_fn(|i| q[i] - eps * n[i]));
            let front = winding(tris, core::array::from_fn(|i| q[i] + eps * n[i]));
            if (back - back.round()).abs() > 1e-3 || (front - front.round()).abs() > 1e-3 { continue; }
            let (b, f) = (back.round() as i64, front.round() as i64);
            let e2 = 1e-9 * scale;
            let b2 = winding(tris, core::array::from_fn(|i| q[i] - e2 * n[i]));
            let f2 = winding(tris, core::array::from_fn(|i| q[i] + e2 * n[i]));
            if (b2 - b as f64).abs() > 1e-3 || (f2 - f as f64).abs() > 1e-3 { continue; }
            if (b, f) != (1, 0) { return Some(format!("tri {ti} at {q:?}: behind {b} front {f}")); }
        }
    }
    None
}

/// Outward-wound tetrahedron (None if flat).
pub fn tet(c: [P; 4]) -> Option<Vec<T>> {
    let vol = dot(sub(c[1], c[0]), cross(sub(c[2], c[0]), sub(c[3], c[0])));
    if vol == 0.0 { return None; }
    let f = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [0, 3, 2]];
    Some(f.iter().map(|&[a, b, d]| if vol > 0.0 { [c[a], c[b], c[d]] } else { [c[a], c[d], c[b]] }).collect())
}

pub const BOX: [[usize; 3]; 12] = [[0, 2, 1], [1, 2, 3], [4, 5, 6], [5, 7, 6], [0, 1, 4], [1, 5, 4], [2, 6, 3], [3, 6, 7], [0, 4, 2], [2, 4, 6], [1, 3, 5], [3, 7, 5]];
pub fn cube(lo: P, hi: P) -> Vec<T> {
    let c: Vec<P> = (0..8).map(|i| [if i & 1 == 0 { lo[0] } else { hi[0] }, if i & 2 == 0 { lo[1] } else { hi[1] }, if i & 4 == 0 { lo[2] } else { hi[2] }]).collect();
    BOX.iter().map(|&[a, b, d]| [c[a], c[b], c[d]]).collect()
}
pub fn flip(t: &mut Vec<T>) { for x in t { x.swap(1, 2); } }
