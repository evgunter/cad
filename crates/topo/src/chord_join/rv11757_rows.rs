//! Review probe for PR 11757 (never merged): one wall's section against each of
//! its faces, over random walls, planes and choices of the vertex it is read
//! from.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{CutWall, JoinError, SectionCase, wall_section};
use crate::{FaceKey, VertexKey};
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
use std::collections::BTreeMap;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        10f64.powf(self.r(a, b))
    }
    fn sign(&mut self) -> f64 {
        if self.u() < 0.5 { -1.0 } else { 1.0 }
    }
}

fn kind(c: &Result<SectionCase<f64>, JoinError>) -> &'static str {
    match c {
        Ok(SectionCase::Conic(c)) if c.square => "circle",
        Ok(SectionCase::Conic(_)) => "ellipse",
        Ok(SectionCase::Straight(_)) => "rulings",
        Ok(SectionCase::Tangent(_)) => "tangent",
        Ok(SectionCase::Open(_)) => "open-conic",
        Ok(SectionCase::Loops { .. }) => "loops",
        Err(JoinError::Escalated { .. }) => "undecided",
        Err(JoinError::SectionInvariant { .. }) => "invariant",
        Err(JoinError::Section { .. }) => "section-error",
        Err(_) => "other",
    }
}

/// `2..=4` struts along rulings of `surface`, each over its own window
/// `(from, to)` of the ruling `at(azimuth, s)`.
fn walls(
    surface: &geom::Surface<f64>,
    at: impl Fn(f64, f64) -> Point3<f64>,
    windows: &[(f64, f64, f64)],
) -> (crate::Body<f64>, Vec<(FaceKey, [VertexKey; 2])>) {
    let tol = Tol::witness();
    let mut body = crate::Body::<f64>::new();
    let faces = windows
        .iter()
        .map(|&(az, a, b)| {
            let seed = body.mvfs(at(az, a), geom_brep::FaceSense::ALONG).unwrap();
            let wall = crate::construction::FaceSurface::New {
                surface: surface.clone(),
                sense: geom_brep::FaceSense::ALONG,
            };
            body.set_face_surface(seed.face, wall).unwrap();
            let site = crate::construction::MevSite::Lone { r#loop: seed.r#loop };
            let far = body.mev_line(site, at(az, b), tol).unwrap();
            (seed.face, [seed.vertex, far.vertex])
        })
        .collect();
    (body, faces)
}

fn hunt(cone: bool) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let n: usize = std::env::var("N").map_or(20_000, |s| s.parse().unwrap());
    let seed: u64 = std::env::var("SEED").map_or(1, |s| s.parse().unwrap());
    let mut g = Rng(0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0xD134_2543_DE82_EF95));
    let mut table = BTreeMap::<(String, String), usize>::new();
    let mut by_vertex = BTreeMap::<(String, String), (usize, String)>::new();
    let mut worst = (0.0_f64, String::new());
    for _ in 0..n {
        let k = if cone { g.log(-1.5, 0.5) } else { 0.0 };
        let r0 = if cone { 0.0 } else { 1.0 };
        let axis = UnitVec3::along(Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), 1.0)).get();
        let u0 = axis.cross(Vec3::new(0.3, 1.0, 0.1)).normalize();
        let v0 = axis.cross(u0);
        let o = Point3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0));
        let frame = geom::Frame::new(o, axis, u0);
        let surface = if cone {
            geom::Surface::Cone { frame, slope: geom::ConeSlope::fixture_half_angle(k.atan()) }
        } else {
            geom::Surface::Cylinder { frame, radius: geom::Radius::fixture_at(1.0, tol) }
        };
        let out = |az: f64| u0 * az.cos() + v0 * az.sin();
        let at = |az: f64, s: f64| o + axis * s + out(az) * (r0 + k * s);
        let m = 2 + (g.u() * 3.0) as usize;
        let span = g.log(0.0, 2.0);
        let windows: Vec<_> = (0..m)
            .map(|_| {
                let a = if cone { span * g.log(-3.0, 0.0) } else { span * g.r(-1.0, 1.0) };
                (g.r(0.0, 6.28), a, a + span * g.log(-2.0, -0.3))
            })
            .collect();
        let (body, faces) = walls(&surface, at, &windows);
        let az = g.r(0.0, 6.28);
        let (radial, side) = (out(az), out(az + core::f64::consts::FRAC_PI_2));
        let tangent = (radial - axis * k).normalize();
        let lean = if g.u() < 0.2 { 0.0 } else { g.sign() * g.log(-12.5, -5.0) };
        let small = if g.u() < 0.3 { 0.0 } else { g.sign() * g.log(-12.0, -7.0) };
        let (p, normal) = if cone {
            // Through or by the apex, across it or near tangent.
            let q = if g.u() < 0.6 {
                let t = g.r(0.0, 1.5);
                radial * t.cos() + axis * t.sin()
            } else {
                tangent + axis * lean
            };
            (o + q.normalize() * small, q)
        } else {
            let gap = if g.u() < 0.5 { g.r(-0.95, 0.95) } else { 1.0 + small };
            (o + radial * gap + axis * (span * g.r(-1.0, 1.0)), radial + axis * lean + side * 0.0)
        };
        let normal = UnitVec3::along(normal);
        let keys: Vec<FaceKey> = faces.iter().map(|f| f.0).collect();
        let vertices: Vec<VertexKey> = faces.iter().flat_map(|f| f.1).collect();
        let least = *vertices.iter().min().unwrap();
        let read = |at: VertexKey| {
            CutWall::of(&body, &surface, (&keys, at), band)
                .section((p, normal), keys[0], band)
                .map(|w| w.case.clone())
        };
        let wall = read(least);
        let pose = || format!("k={k:.4} windows={windows:?} lean={lean:e} small={small:e} span={span}");
        for (&(face, ends), &(_, a, b)) in faces.iter().zip(&windows) {
            let own = wall_section(&body, band, p, normal, face, ends[0]).map(|w| w.unwrap().case);
            *table.entry((kind(&wall).into(), kind(&own).into())).or_default() += 1;
            // Rulings: over this face's own window, how far they stand off the
            // plane.
            let lines: Vec<geom::Curve3<f64>> = match &wall {
                Ok(SectionCase::Straight(l)) => l.to_vec(),
                Ok(SectionCase::Tangent(l)) => vec![l.curve().clone()],
                _ => continue,
            };
            for l in lines {
                let geom::Curve3::Line(l) = l else { panic!() };
                for s in [a, b] {
                    // The line's point level with `s` along the axis.
                    let d = l.dir.get();
                    let t = (s - (l.origin - o).dot(axis)) / d.dot(axis);
                    let q = l.origin + d * t;
                    let off = (q - p).dot(normal.get()).abs() / band.zero();
                    if off > worst.0 {
                        worst = (off, pose());
                    }
                }
            }
        }
        for &v in &vertices {
            let other = read(v);
            if kind(&other) != kind(&wall) {
                let e = by_vertex.entry((kind(&wall).into(), kind(&other).into())).or_insert((0, pose()));
                e.0 += 1;
                break;
            }
        }
    }
    println!("cone={cone}: (wall, face's own) {table:#?}");
    println!("cone={cone}: worst ruling off the plane over a face, in zeros: {} at {}", worst.0, worst.1);
    println!("cone={cone}: another vertex reads another kind (least, other): {by_vertex:#?}");
}

#[test]
fn rv_cylinder() {
    hunt(false);
}

#[test]
fn rv_cone() {
    hunt(true);
}
