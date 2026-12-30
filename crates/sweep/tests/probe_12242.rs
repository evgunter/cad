//! Review probes for PR 12242: axial solids drawn by their own formulas here,
//! shelled and offset, each result held to the drawing. One line for a case:
//! `name | verdict | problems`, times to stderr.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::disallowed_methods,
    clippy::disallowed_types
)]
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;
use std::hash::{Hash, Hasher};

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, EdgeKey, EdgeOrigin, FaceKey, VertexOrigin};

#[derive(Clone, Debug)]
struct Slot {
    inner: bool,
    half: f64,
    floor: f64,
    turn: f64,
    span: (f64, f64),
    round: bool,
}
#[derive(Clone, Debug)]
struct D {
    name: String,
    /// The meridian, (r, z), counter-clockwise.
    poly: Vec<(f64, f64)>,
    /// The bulge of each side that is an arc; empty where none is.
    bulge: Vec<f64>,
    /// 0: revolved. n >= 2: a prism of n arcs (the poly must be a cylinder's).
    arcs: usize,
    seam: f64,
    /// A wedge of a prism: from, to, degrees, its arc parted at `seam`.
    pie: Option<(f64, f64)>,
    slots: Vec<Slot>,
}
type L = (u8, usize); // 0 meridian side k; 1 pie; 2+5j slot: side+, side-, floor, end0, end1
/// How far each surface goes in.
type A<'a> = &'a dyn Fn(L) -> f64;

fn cyl(r: f64, h: f64) -> Vec<(f64, f64)> {
    vec![(0.0, -h), (r, -h), (r, h), (0.0, h)]
}
fn tube(a: f64, r: f64, h: f64) -> Vec<(f64, f64)> {
    vec![(a, -h), (r, -h), (r, h), (a, h)]
}
fn key(turn: f64) -> Slot {
    Slot {
        inner: false,
        half: 0.003,
        floor: 0.0065,
        turn,
        span: (-0.012, 0.012),
        round: false,
    }
}
fn slot_l(j: usize, w: usize) -> L {
    (2, 5 * j + w)
}

/// The drawing with each surface moved in.
struct In {
    poly: Vec<(f64, f64)>,
    /// Centre, radius, and whether the body is on the centre's side.
    arcs: Vec<Option<Arc>>,
    sides: Vec<((f64, f64), f64)>,
    pie: Option<[(f64, f64); 2]>,
    slots: Vec<(Slot, [f64; 2])>,
}
#[derive(Clone, Copy, Debug)]
struct Arc {
    c: (f64, f64),
    r: f64,
    convex: bool,
}
impl D {
    fn arc(&self, k: usize) -> Option<Arc> {
        let b = *self.bulge.get(k)?;
        if b == 0.0 {
            return None;
        }
        let n = self.poly.len();
        let (p, q) = (self.poly[k], self.poly[(k + 1) % n]);
        let (e, m) = (
            (q.0 - p.0, q.1 - p.1),
            ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0),
        );
        // Counter-clockwise: the centre is left of the chord for a bulge in (0, 1).
        let h = (1.0 - b * b) / (4.0 * b);
        let c = (m.0 - e.1 * h, m.1 + e.0 * h);
        let c = if c.0.abs() < 1e-12 { (0.0, c.1) } else { c };
        Some(Arc {
            c,
            r: (p.0 - c.0).hypot(p.1 - c.1),
            convex: b > 0.0,
        })
    }
    fn inset(&self, a: A) -> In {
        let n = self.poly.len();
        // Outward normal (nr, nz) and constant of side k from vertex k to k+1.
        let sides: Vec<((f64, f64), f64)> = (0..n)
            .map(|k| {
                let (p, q) = (self.poly[k], self.poly[(k + 1) % n]);
                let (dr, dz) = (q.0 - p.0, q.1 - p.1);
                let l = dr.hypot(dz);
                let m = (dz / l, -dr / l);
                let axis = p.0 == 0.0 && q.0 == 0.0;
                (
                    m,
                    m.0 * p.0 + m.1 * p.1 - if axis { 0.0 } else { a((0, k)) },
                )
            })
            .collect();
        let arcs: Vec<Option<Arc>> = (0..n)
            .map(|k| {
                self.arc(k).map(|x| Arc {
                    r: if x.convex {
                        x.r - a((0, k))
                    } else {
                        x.r + a((0, k))
                    },
                    ..x
                })
            })
            .collect();
        let poly = (0..n)
            .map(|k| {
                let j = (k + n - 1) % n;
                let (((a1, b1), c1), ((a2, b2), c2)) = (sides[j], sides[k]);
                let line_arc = |((la, lb), lc): ((f64, f64), f64), x: Arc| {
                    let d = lc - la * x.c.0 - lb * x.c.1;
                    let foot = (x.c.0 + la * d, x.c.1 + lb * d);
                    let h = (x.r * x.r - d * d).max(0.0).sqrt();
                    let at = |s: f64| (foot.0 - lb * h * s, foot.1 + la * h * s);
                    let far = |p: (f64, f64)| (p.0 - self.poly[k].0).hypot(p.1 - self.poly[k].1);
                    if far(at(1.0)) < far(at(-1.0)) {
                        at(1.0)
                    } else {
                        at(-1.0)
                    }
                };
                match (arcs[j], arcs[k]) {
                    (None, None) => {}
                    (Some(x), None) => return line_arc(sides[k], x),
                    (None, Some(x)) => return line_arc(sides[j], x),
                    (Some(x), Some(y)) => {
                        // Their radical line.
                        let e = (y.c.0 - x.c.0, y.c.1 - x.c.1);
                        let l = e.0.hypot(e.1);
                        let along = (l * l + x.r * x.r - y.r * y.r) / (2.0 * l);
                        let m = (e.0 / l, e.1 / l);
                        return line_arc((m, m.0 * x.c.0 + m.1 * x.c.1 + along), x);
                    }
                }
                let det = a1 * b2 - a2 * b1;
                ((c1 * b2 - c2 * b1) / det, (a1 * c2 - a2 * c1) / det)
            })
            .collect();
        let slots = self
            .slots
            .iter()
            .enumerate()
            .map(|(j, s)| {
                let g = |w| a(slot_l(j, w));
                let mut o = s.clone();
                let y = [-s.half - g(1), s.half + g(0)];
                o.half = s.half + g(0);
                o.floor = if s.inner {
                    s.floor + g(2)
                } else {
                    s.floor - g(2)
                };
                if !s.round {
                    o.span = (s.span.0 - g(3), s.span.1 + g(4));
                }
                (o, y)
            })
            .collect();
        let pie = self
            .pie
            .map(|(p, q)| [(p.to_radians(), a((1, 0))), (q.to_radians(), a((1, 1)))]);
        In {
            poly,
            arcs,
            sides,
            pie,
            slots,
        }
    }
    fn body(&self, tol: Tol) -> Result<AtRestBody<f64>, String> {
        let spun = |b: &Body<f64>, ax: Vec3<f64>, by: f64| {
            let m = geom_core::test_support::rigid(
                &Affine3::rotation_about_axis(Point3::origin(), ax, by),
                tol,
            );
            topo::transform_rigid(b, &m).unwrap()
        };
        let (z0, z1) = self
            .poly
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
        let rmax = self.poly.iter().fold(0.0f64, |a, p| a.max(p.0));
        let on =
            |deg: f64| Point2::new(rmax * deg.to_radians().cos(), rmax * deg.to_radians().sin());
        let raw = if let Some((p, q)) = self.pie {
            let b = |d: f64| (d.to_radians() / 4.0).tan();
            prism_at(
                vec![
                    (Point2::new(0.0, 0.0), 0.0),
                    (on(p), b(self.seam - p)),
                    (on(self.seam), b(q - self.seam)),
                    (on(q), 0.0),
                ],
                z0,
                z1 - z0,
                tol,
            )
        } else if self.arcs >= 2 {
            let step = 360.0 / self.arcs as f64;
            prism_at(
                (0..self.arcs)
                    .map(|k| {
                        (
                            on(self.seam + step * k as f64),
                            (step.to_radians() / 4.0).tan(),
                        )
                    })
                    .collect(),
                z0,
                z1 - z0,
                tol,
            )
        } else {
            let v = self
                .poly
                .iter()
                .enumerate()
                .map(|(k, &(r, z))| (Point2::new(r, z), self.bulge.get(k).copied().unwrap_or(0.0)))
                .collect();
            let b = revolved_about_y(v, sweep::Revolution::Full, tol);
            let b = spun(&b, Vec3::unit_x(), PI / 2.0);
            spun(&b, Vec3::unit_z(), self.seam.to_radians())
        };
        let mut body = finished("raw", raw, tol);
        for s in &self.slots {
            let (x0, x1) = if s.inner {
                (0.0, s.floor)
            } else {
                (s.floor, 2.0 * rmax)
            };
            let (h, (a, b)) = (s.half, s.span);
            let outline = if s.round {
                vec![
                    (Point2::new(h, a), 0.0),
                    (Point2::new(h, b), 1.0),
                    (Point2::new(-h, b), 0.0),
                    (Point2::new(-h, a), 1.0),
                ]
            } else {
                vec![
                    (Point2::new(-h, a), 0.0),
                    (Point2::new(h, a), 0.0),
                    (Point2::new(h, b), 0.0),
                    (Point2::new(-h, b), 0.0),
                ]
            };
            let tool = prism_at(outline, x0, x1 - x0, tol);
            let tool = spun(&tool, Vec3::new(1.0, 1.0, 1.0), 2.0 * PI / 3.0);
            let tool = spun(&tool, Vec3::unit_z(), s.turn.to_radians());
            body = match topo::subtract(&body, &finished("tool", tool, tol), tol) {
                Ok(BooleanResult::Body(b)) => b.body,
                e => return Err(format!("no build: {:.200}", format!("{e:?}"))),
            };
        }
        Ok(body)
    }
}
impl Arc {
    /// The radius at the height `z`, on the side of the centre that its ends are on.
    fn at(&self, a: (f64, f64), b: (f64, f64), z: f64) -> f64 {
        let h = (self.r * self.r - (z - self.c.1).powi(2)).max(0.0).sqrt();
        if (a.0 + b.0) / 2.0 >= self.c.0 {
            self.c.0 + h
        } else {
            self.c.0 - h
        }
    }
}
impl In {
    /// Every surface's label and how far `p` is on its inner side.
    fn read(&self, p: Point3<f64>) -> Vec<(L, f64)> {
        let (rho, th) = (p.x.hypot(p.y), p.y.atan2(p.x));
        let mut out: Vec<(L, f64)> = self
            .sides
            .iter()
            .enumerate()
            .filter(|(_, s)| !(s.0.1 == 0.0 && s.1 == 0.0))
            .map(|(k, &((a, b), c))| {
                let v = match self.arcs[k] {
                    None => c - a * rho - b * p.z,
                    Some(x) => {
                        let v = x.r - (rho - x.c.0).hypot(p.z - x.c.1);
                        if x.convex { v } else { -v }
                    }
                };
                ((0, k), v)
            })
            .collect();
        if let Some([(p0, t0), (p1, t1)]) = self.pie {
            out.push(((1, 0), rho * (th - p0).sin() - t0));
            out.push(((1, 1), rho * (p1 - th).sin() - t1));
        }
        for (j, (s, y)) in self.slots.iter().enumerate() {
            let t = s.turn.to_radians();
            let (x, v) = (rho * (th - t).cos(), rho * (th - t).sin());
            let f = if s.inner { x - s.floor } else { s.floor - x };
            let (a, b) = s.span;
            if s.round {
                let dz = (a - p.z).max(p.z - b).max(0.0);
                out.push((slot_l(j, 0), v.hypot(dz) - s.half));
            } else {
                out.push((slot_l(j, 0), v - y[1]));
                out.push((slot_l(j, 1), y[0] - v));
                out.push((slot_l(j, 3), a - p.z));
                out.push((slot_l(j, 4), p.z - b));
            }
            out.push((slot_l(j, 2), f));
        }
        out
    }
    fn inside(&self, p: Point3<f64>) -> f64 {
        let r = self.read(p);
        // The meridian: signed distance to its polygon (crossing count for its side).
        let (rho, z) = (p.x.hypot(p.y), p.z);
        let n = self.poly.len();
        let (mut d, mut odd) = (f64::MAX, false);
        for k in 0..n {
            let (a, b) = (self.poly[k], self.poly[(k + 1) % n]);
            let e = (b.0 - a.0, b.1 - a.1);
            if let Some(x) = self.arcs[k] {
                // An arc that climbs all the way: the ring's part between the heights.
                let ends = (rho - a.0).hypot(z - a.1).min((rho - b.0).hypot(z - b.1));
                d = d.min(ends);
                if z >= a.1.min(b.1) && z <= a.1.max(b.1) {
                    d = d.min(((rho - x.c.0).hypot(z - x.c.1) - x.r).abs());
                }
                if (a.1 > z) != (b.1 > z) && rho < x.at(a, b, z) {
                    odd = !odd;
                }
                continue;
            }
            if !(a.0.abs() < 1e-15 && b.0.abs() < 1e-15) {
                let s = (((rho - a.0) * e.0 + (z - a.1) * e.1) / (e.0 * e.0 + e.1 * e.1))
                    .clamp(0.0, 1.0);
                d = d.min((rho - a.0 - s * e.0).hypot(z - a.1 - s * e.1));
            }
            if (a.1 > z) != (b.1 > z) && rho < a.0 + (z - a.1) / e.1 * e.0 {
                odd = !odd;
            }
        }
        let mut f = if odd { d } else { -d };
        for (l, v) in &r {
            if l.0 == 1 {
                f = f.min(*v);
            }
        }
        for j in 0..self.slots.len() {
            let m = r
                .iter()
                .filter(|(l, _)| l.0 == 2 && l.1 / 5 == j)
                .map(|x| x.1)
                .fold(f64::MIN, f64::max);
            let s = &self.slots[j].0;
            let t = s.turn.to_radians();
            let m = m.max(-(p.x * t.cos() + p.y * t.sin()));
            f = f.min(m);
        }
        f
    }
    /// The volume by quadrature.
    fn volume(&self) -> f64 {
        let mut zs: Vec<f64> = self.poly.iter().map(|p| p.1).collect();
        for (s, _) in &self.slots {
            zs.extend([s.span.0, s.span.1]);
            if s.round {
                zs.extend([s.span.0 - s.half, s.span.1 + s.half]);
            }
        }
        let (lo, hi) = self
            .poly
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
        zs.retain(|z| *z >= lo && *z <= hi);
        zs.sort_by(f64::total_cmp);
        let area = |z: f64| -> f64 {
            let n = self.poly.len();
            let mut cut: Vec<f64> = (0..n)
                .filter_map(|k| {
                    let (a, b) = (self.poly[k], self.poly[(k + 1) % n]);
                    ((a.1 > z) != (b.1 > z)).then(|| match self.arcs[k] {
                        Some(x) => x.at(a, b, z),
                        None => a.0 + (z - a.1) / (b.1 - a.1) * (b.0 - a.0),
                    })
                })
                .collect();
            cut.sort_by(f64::total_cmp);
            let steps = 7200;
            let mut sum = 0.0;
            for i in 0..steps {
                let th = (i as f64 + 0.5) * 2.0 * PI / steps as f64;
                let mut floor = 0.0f64;
                let mut open = true;
                if let Some([(p0, t0), (p1, t1)]) = self.pie {
                    let (a, b) = ((th - p0).sin(), (p1 - th).sin());
                    if a <= 0.0 || b <= 0.0 {
                        open = false
                    } else {
                        floor = (t0 / a).max(t1 / b);
                    }
                }
                if !open {
                    continue;
                }
                let mut gone: Vec<(f64, f64)> = Vec::new();
                for (s, y) in &self.slots {
                    let (c, v) = (
                        (th - s.turn.to_radians()).cos(),
                        (th - s.turn.to_radians()).sin(),
                    );
                    let dz = (s.span.0 - z).max(z - s.span.1).max(0.0);
                    let y = if s.round {
                        if dz >= s.half {
                            continue;
                        }
                        let h = (s.half * s.half - dz * dz).sqrt();
                        [-h, h]
                    } else {
                        if dz > 0.0 {
                            continue;
                        }
                        *y
                    };
                    if c <= 0.0 {
                        continue;
                    }
                    let far = if v > 0.0 {
                        y[1] / v
                    } else if v < 0.0 {
                        y[0] / v
                    } else {
                        f64::MAX
                    };
                    let (a, b) = if s.inner {
                        (0.0, (s.floor / c).min(far))
                    } else {
                        (s.floor / c, far)
                    };
                    if b > a {
                        gone.push((a, b));
                    }
                }
                gone.sort_by(|a, b| a.0.total_cmp(&b.0));
                for w in cut.chunks(2) {
                    let (mut a, b) = (w[0].max(floor), w[1]);
                    for g in &gone {
                        if g.0 > a {
                            sum += (g.0.min(b).powi(2) - a * a).max(0.0)
                        }
                        a = a.max(g.1);
                    }
                    sum += (b * b - a * a).max(0.0);
                }
            }
            sum * 0.5 * 2.0 * PI / steps as f64
        };
        zs.windows(2)
            .filter(|w| w[1] - w[0] > 1e-12)
            .map(|w| {
                // Gauss, 5 points, in 6 parts.
                let x = [
                    0.0,
                    0.538_469_310_105_683,
                    -0.538_469_310_105_683,
                    0.906_179_845_938_664,
                    -0.906_179_845_938_664,
                ];
                let g = [
                    0.568_888_888_888_889,
                    0.478_628_670_499_366,
                    0.478_628_670_499_366,
                    0.236_926_885_056_189,
                    0.236_926_885_056_189,
                ];
                let parts = 6;
                let h = (w[1] - w[0]) / parts as f64;
                (0..parts)
                    .map(|i| {
                        let c = w[0] + h * (i as f64 + 0.5);
                        (0..5).map(|k| g[k] * area(c + x[k] * h / 2.0)).sum::<f64>() * h / 2.0
                    })
                    .sum::<f64>()
            })
            .sum()
    }
    fn on(&self, p: Point3<f64>, tol: f64) -> BTreeSet<L> {
        self.read(p)
            .into_iter()
            .filter(|x| x.1.abs() <= tol)
            .map(|x| x.0)
            .collect()
    }
}

fn samples(b: &Body<f64>, e: EdgeKey) -> Vec<Point3<f64>> {
    let c = b.edge(e).unwrap();
    let c = c.certified().unwrap();
    let (t0, t1) = c.params();
    (0..=8)
        .map(|i| c.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 8.0))
        .collect()
}
fn labels(b: &Body<f64>, d: &In, e: EdgeKey, tol: f64) -> BTreeSet<L> {
    samples(b, e)
        .into_iter()
        .map(|p| d.on(p, tol))
        .reduce(|a, b| &a & &b)
        .unwrap()
}
fn face_labels(b: &Body<f64>, d: &In, f: FaceKey, tol: f64) -> BTreeSet<L> {
    b.edges()
        .filter(|&(e, _)| topo::edge_faces(b, e).contains(&f))
        .map(|(e, _)| labels(b, d, e, tol))
        .reduce(|a, b| &a & &b)
        .unwrap_or_default()
        .into_iter()
        .filter(|&l| {
            // A disc's rim is on its wall too: the kind of its surface says which it is.
            let want = match l {
                (0, k) => {
                    let (m, _) = d.sides[k];
                    if d.arcs[k].is_some() {
                        3
                    } else if m.0.abs() < 1e-12 {
                        0
                    } else if m.1.abs() < 1e-12 {
                        1
                    } else {
                        2
                    }
                }
                (2, w) if d.slots[w / 5].0.round && w % 5 == 0 => return true,
                _ => 0,
            };
            let is = match b.face_surface(f).unwrap() {
                geom::Surface::Plane { .. } => 0,
                geom::Surface::Cylinder { .. } => 1,
                geom::Surface::Cone { .. } => 2,
                _ => 3,
            };
            want == is
        })
        .collect()
}
/// The straight cuts of round walls.
fn seams(b: &Body<f64>) -> BTreeSet<EdgeKey> {
    let chart = |f| b.get_face(f).map(|f| f.surface);
    b.edges()
        .filter(|&(e, _)| {
            let [x, y] = topo::edge_faces(b, e);
            chart(x) == chart(y)
        })
        .map(|(e, _)| e)
        .collect()
}
fn az(p: Point3<f64>) -> f64 {
    p.y.atan2(p.x).to_degrees().rem_euclid(360.0)
}
fn near(a: f64, b: f64) -> bool {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d) < 0.02
}
/// Which part between the seams `at` the points are in: None where they do not say, Err where in two.
fn sector(at: &[f64], pts: &[Point3<f64>]) -> Result<Option<usize>, String> {
    let mut s = BTreeSet::new();
    for p in pts {
        if p.x.hypot(p.y) < 1e-9 {
            continue;
        }
        let a = az(*p);
        if at.iter().any(|&x| near(a, x)) {
            continue;
        }
        let n = at.iter().filter(|&&x| x < a).count();
        s.insert(if n == at.len() { 0 } else { n });
    }
    if s.len() > 1 {
        return Err(format!("in parts {s:?}"));
    }
    Ok(s.into_iter().next())
}

struct Said {
    faces: Vec<(FaceKey, FaceKey)>,
    edges: Vec<(EdgeKey, EdgeOrigin)>,
    vertices: Vec<(topo::VertexKey, VertexOrigin)>,
}

/// The map held to the drawing.
fn map(b0: &Body<f64>, d0: &In, b1: &Body<f64>, d1: &In, said: &Said, tol: f64) -> Vec<String> {
    let mut bad = Vec::new();
    let (s0, s1) = (seams(b0), seams(b1));
    let mut at: Vec<f64> = Vec::new();
    for &e in &s0 {
        let a = az(samples(b0, e)[4]);
        if !at.iter().any(|&x| near(x, a)) {
            at.push(a)
        }
    }
    at.sort_by(f64::total_cmp);
    let said_f: BTreeMap<_, _> = said.faces.iter().copied().collect();
    for &(n, o) in &said.faces {
        if b1.get_face(n).is_none() {
            continue;
        }
        let (a, c) = (face_labels(b1, d1, n, tol), face_labels(b0, d0, o, tol));
        if a != c {
            bad.push(format!("face {n:?} {a:?} is not {o:?} {c:?}"));
            continue;
        }
        // A wall's part.
        let chart = |b: &Body<f64>, f| b.get_face(f).map(|f| f.surface);
        let parted = s0.iter().any(|&e| {
            let [x, y] = topo::edge_faces(b0, e);
            x != y && chart(b0, x) == chart(b0, o)
        });
        if parted && at.len() > 1 {
            let pts = |b: &Body<f64>, f| {
                b.edges()
                    .filter(|&(e, _)| topo::edge_faces(b, e).contains(&f))
                    .flat_map(|(e, _)| samples(b, e))
                    .collect::<Vec<_>>()
            };
            let (x, y) = (sector(&at, &pts(b0, o)), sector(&at, &pts(b1, n)));
            if x != y {
                bad.push(format!("wall part {n:?} {y:?} is not {o:?} {x:?}"))
            }
        }
    }
    let mut count: BTreeMap<EdgeKey, usize> = BTreeMap::new();
    for (n, o) in &said.edges {
        if b1.get_edge(*n).is_none() {
            continue;
        }
        let a = labels(b1, d1, *n, tol);
        // A run that several made is where any of them was.
        let whole = matches!(o, EdgeOrigin::Whole(_));
        for old in o.edges() {
            let c = labels(b0, d0, old_key(&old), tol);
            if a != c {
                bad.push(format!("edge {n:?} {a:?} is not {old:?} {c:?} ({o:?})"))
            }
            if s0.contains(&old_key(&old)) != s1.contains(n) {
                bad.push(format!("edge {n:?}: seam or not, {old:?}"))
            } else if s1.contains(n) {
                let (p, q) = (samples(b1, *n), samples(b0, old_key(&old)));
                if !near(az(p[4]), az(q[4])) {
                    bad.push(format!("seam {n:?} is not at {old:?}'s angle"))
                }
            } else if at.len() > 1 && a.iter().all(|l| l.0 == 0) {
                let (p, q) = (samples(b1, *n), samples(b0, old_key(&old)));
                let (x, y) = (sector(&at, &p), sector(&at, &q));
                if !whole && x != y && x != Ok(None) && y != Ok(None) {
                    bad.push(format!(
                        "rim {n:?} {x:?} is not {old:?} {y:?}: new {:.2?}, old {:.2?}, {o:?}",
                        p.iter().map(|q| (az(*q), q.z)).collect::<Vec<_>>(),
                        q.iter().map(|q| (az(*q), q.z)).collect::<Vec<_>>()
                    ))
                }
            }
        }
        if whole && s0.is_disjoint(&o.edges().iter().copied().collect()) {
            let mut on: BTreeSet<Option<usize>> = BTreeSet::new();
            for e in o.edges() {
                on.insert(sector(&at, &samples(b0, *e)).unwrap_or(None));
            }
            let y = sector(&at, &samples(b1, *n)).unwrap_or(None);
            if at.len() > 1 && !on.contains(&y) {
                bad.push(format!("{n:?} in {y:?} is not {o:?} in {on:?}"))
            }
        }
        if let EdgeOrigin::Edge(k) = o {
            *count.entry(*k).or_default() += 1;
        }
    }
    for (k, n) in count {
        if n > 1 {
            bad.push(format!("{k:?} is {n} edges"))
        }
    }
    for (n, o) in &said.vertices {
        if b1.get_vertex(*n).is_none() {
            continue;
        }
        let p = topo::readback::vertex_point(b1, *n).unwrap();
        let seam = |p: Point3<f64>, b: &Body<f64>, s: &BTreeSet<EdgeKey>, v: topo::VertexKey| {
            s.iter()
                .any(|&e| {
                    let (x, y) = b.edge_vertices(e).unwrap();
                    x == v || y == v
                })
                .then(|| at.iter().position(|&x| near(az(p), x)))
        };
        match o {
            VertexOrigin::Vertex(v) => {
                let q = topo::readback::vertex_point(b0, *v).unwrap();
                let (a, c) = (d1.on(p, tol), d0.on(q, tol));
                if a != c {
                    bad.push(format!("corner {n:?} {a:?} is not {v:?} {c:?}"))
                }
                let (a, c) = (seam(p, b1, &s1, *n), seam(q, b0, &s0, *v));
                if a != c {
                    bad.push(format!("corner {n:?} on seam {a:?}, {v:?} on {c:?}"))
                }
            }
            VertexOrigin::Crossing { edge, face, starts } => {
                let q = samples(b0, *edge);
                if !near(az(p), az(q[4])) {
                    bad.push(format!("crossing {n:?} is not at {edge:?}'s angle"))
                }
                let l = face_labels(b0, d0, *face, tol);
                if !l.is_subset(&d1.on(p, tol)) {
                    bad.push(format!("crossing {n:?} is not on {face:?} {l:?}"))
                }
                // It starts there where the seam's own piece leaves it the old way.
                let ok = said.edges.iter().any(|(e, o)| {
                    if !o.edges().contains(edge) {
                        return false;
                    }
                    let Some((x, y)) = b1.edge_vertices(*e) else {
                        return false;
                    };
                    let s = samples(b1, *e);
                    let way = (s[8] - s[0]).dot(q[8] - q[0]) > 0.0;
                    (x == *n && way == *starts) || (y == *n && way != *starts)
                });
                if !ok {
                    bad.push(format!("crossing {n:?} starts {starts}: not so"))
                }
            }
        }
    }
    let _ = said_f;
    bad
}
fn old_key(e: &EdgeKey) -> EdgeKey {
    *e
}

fn vol(b: &AtRestBody<f64>, tol: Tol) -> f64 {
    topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume
}

fn sound(
    b: &AtRestBody<f64>,
    want: f64,
    scale: f64,
    ins: &[&In],
    tol: Tol,
    wide: f64,
) -> Vec<String> {
    let mut bad = Vec::new();
    if let Err(e) = topo::validate_geometric(b, tol) {
        bad.push(format!("tier 3: {:.200}", format!("{e:?}")))
    }
    let got = vol(b, tol);
    if (got - want).abs() > 3e-6 * scale + 1e-2 * tol.eps() {
        bad.push(format!("volume {got} not {want}"))
    }
    for (e, _) in b.edges() {
        let s = samples(b, e);
        if !ins
            .iter()
            .any(|d| s.iter().all(|&p| d.inside(p).abs() <= wide))
        {
            bad.push(format!("edge {e:?} is off the drawing, {:?}", s[4]))
        }
    }
    match mesh::tessellate(b, 1e-4, tol) {
        Err(e) => bad.push(format!("mesh {e:?}")),
        Ok(m) => {
            if let Err(e) = mesh::validate::check_mesh(&m) {
                bad.push(format!("mesh open {:.100}", format!("{e:?}")))
            }
            let area = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
                .unwrap()
                .enclosure
                .surface_area;
            if let Err(e) = mesh::validate::check_volume(&m, want, area, 1e-4) {
                bad.push(format!("mesh volume {e:?}"))
            }
            let off = m
                .positions
                .iter()
                .filter(|&&p| ins.iter().all(|d| d.inside(p).abs() > wide.max(2e-6)))
                .count();
            if off > 0 {
                bad.push(format!("{off} mesh points off the drawing"))
            }
        }
    }
    bad
}
fn hash(s: &str) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}
fn door(b: &Body<f64>, tol: Tol) -> &'static str {
    match topo::is_axial(b, Band::linear(tol).unwrap()) {
        Ok(true) => "axial",
        Ok(false) => "general",
        Err(_) => "?",
    }
}

fn report(
    name: &str,
    t: std::time::Instant,
    r: std::thread::Result<Result<(String, Vec<String>), String>>,
) {
    let line = match r {
        Ok(Ok((ok, bad))) if bad.is_empty() => format!("OK {ok}"),
        Ok(Ok((ok, bad))) => format!("BAD {ok} :: {}", bad.join(" ;; ")),
        Ok(Err(e)) => format!("REFUSED {e}"),
        Err(p) => format!(
            "PANIC {}",
            p.downcast_ref::<String>()
                .cloned()
                .or(p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default()
        ),
    };
    println!("{name} | {}", line.replace('\n', " "));
    eprintln!("{name}\t{:.2}", t.elapsed().as_secs_f64());
}
fn wanted(name: &str) -> bool {
    std::env::var("PROBE").map_or(true, |f| f.split(',').any(|f| name.starts_with(f)))
}

/// Shells `d` by `t`, the faces on `open` left open.
fn shell(d: &D, t: f64, open: &[L]) {
    let name = format!("{} t={t} open={open:?}", d.name);
    if !wanted(&name) {
        return;
    }
    let tol = Tol::witness();
    let wide = 1e-7f64.max(5.0 * tol.eps());
    let start = std::time::Instant::now();
    let r = std::panic::catch_unwind(|| {
        let body = d.body(tol)?;
        let zero = d.inset(&|_| 0.0);
        let faces: Vec<FaceKey> = body
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| {
                let l = face_labels(&body, &zero, f, wide);
                open.iter().any(|o| l.contains(o))
            })
            .collect();
        let inset = d.inset(&|l| if open.contains(&l) { 0.0 } else { t });
        if std::env::var("PART").is_ok() {
            let cuts = seams(&body);
            for (e, _) in body.edges() {
                let s = samples(&body, e);
                let l = labels(&body, &zero, e, wide);
                let r = |p: Point3<f64>| (p.x.hypot(p.y) * 1e3, az(p), p.z * 1e3);
                eprintln!(
                    "   PART {e:?} {l:?} seam {} {:.3?} .. {:.3?}",
                    cuts.contains(&e),
                    r(s[0]),
                    r(s[8])
                );
            }
        }
        let clock = std::time::Instant::now();
        let out = match topo::Opening::of_list(faces, topo::OpeningMode::Flat) {
            Some(opening) => {
                topo::shell_open(&body, t, &opening, tol, geom_core::WorkAllowance::ONE)
            }
            None => topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE),
        };
        let took = clock.elapsed().as_secs_f64();
        eprintln!("  shell {name}\t{took:.2}");
        let out =
            out.map_err(|e| format!("[{}] {e} ### {:.300}", door(&body, tol), format!("{e:?}")))?;
        let (v0, v1) = (zero.volume(), inset.volume());
        let mut bad = sound(&out.body, v0 - v1, v0, &[&zero, &inset], tol, wide);
        let n = &out.naming;
        let said = Said {
            faces: n.inner.clone(),
            edges: n.inner_edges.clone(),
            vertices: n.inner_vertices.clone(),
        };
        if open.is_empty() {
            bad.extend(map(&body, &zero, &out.body, &inset, &said, wide));
        }
        if std::env::var("SHOW").is_ok() {
            let show = |b: &Body<f64>, e| {
                let s = samples(b, e);
                format!(
                    "az {:.2}..{:.2} z {:.4}..{:.4}",
                    az(s[0]),
                    az(s[8]),
                    s[0].z,
                    s[8].z
                )
            };
            for (e, o) in &n.inner_edges {
                eprintln!(
                    "   {e:?} {} IS {o:?} {:?}",
                    show(&out.body, *e),
                    o.edges()
                        .iter()
                        .map(|&o| show(&body, o))
                        .collect::<Vec<_>>()
                );
            }
            for (v, o) in &n.inner_vertices {
                let p = topo::readback::vertex_point(&out.body, *v).unwrap();
                eprintln!(
                    "   {v:?} az {:.2} z {:.4} IS {o:?} {:?}",
                    az(p),
                    p.z,
                    o.vertex().map(|v| {
                        let p = topo::readback::vertex_point(&body, v).unwrap();
                        (az(p), p.z)
                    })
                );
            }
        }
        let own = topo::test_support::origins_stand(
            &body,
            &out.body,
            &topo::test_support::SaidOrigins::of_shell(n),
            5.0 * t,
            tol,
        );
        if let Err(e) = own {
            bad.push(format!("origins_stand: {e}"))
        }
        let plain = n
            .inner_edges
            .iter()
            .filter(|(_, o)| matches!(o, EdgeOrigin::Edge(_)))
            .count();
        Ok((
            format!(
                "[{}] {:016x} plain {plain}/{}",
                door(&body, tol),
                hash(&format!("{:?}{:?}", out.body, out.naming)),
                n.inner_edges.len()
            ),
            bad,
        ))
    });
    report(&name, start, r);
}

/// Moves `d`'s charts by unlike distances, straight through the axial door.
fn moved(d: &D, what: &str, a: A) {
    let name = format!("{} moved {what}", d.name);
    if !wanted(&name) {
        return;
    }
    let tol = Tol::witness();
    let wide = 1e-7f64.max(5.0 * tol.eps());
    let start = std::time::Instant::now();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let body = d.body(tol)?;
        let (zero, inset) = (d.inset(&|_| 0.0), d.inset(a));
        let mut charts: BTreeMap<topo::SurfaceKey, Vec<FaceKey>> = BTreeMap::new();
        for (f, r) in body.faces() {
            charts.entry(r.surface).or_default().push(f)
        }
        let moves: Vec<topo::ChartMove<f64>> = charts
            .into_values()
            .map(|faces| {
                let l = face_labels(&body, &zero, faces[0], wide);
                let by = a(*l.first().unwrap());
                let same = body.get_face(faces[0]).unwrap().sense.same_sense();
                topo::ChartMove {
                    faces,
                    distance: if same { -by } else { by },
                }
            })
            .collect();
        let mut out: Body<f64> = (*body).clone();
        let got =
            topo::offset_charts_together(&mut out, &moves, Band::linear(tol).unwrap(), tol)
                .map_err(|e| format!("[{}] {e} ### {:.300}", door(&body, tol), format!("{e:?}")))?;
        let h = hash(&format!("{:?}{:?}", out, got.moved));
        let said = Said {
            faces: out.faces().map(|(f, _)| (f, got.moved.face(f))).collect(),
            edges: out.edges().map(|(e, _)| (e, got.moved.edge(e))).collect(),
            vertices: out
                .vertices()
                .map(|(v, _)| (v, got.moved.vertex(v)))
                .collect(),
        };
        let mut bad = map(&body, &zero, &out, &inset, &said, wide);
        let id = got.moved.is_identity();
        let done = topo::finish(topo::Built::of(out), tol).map_err(|e| format!("finish {e:?}"))?;
        let v = inset.volume();
        bad.extend(sound(&done, v, v, &[&inset], tol, wide));
        Ok((
            format!(
                "[{}] {h:016x} identity {id} joins {}",
                door(&body, tol),
                got.joins.len()
            ),
            bad,
        ))
    }));
    report(&name, start, r);
}

fn d(name: String, poly: Vec<(f64, f64)>, arcs: usize, seam: f64, slots: Vec<Slot>) -> D {
    D {
        name,
        poly,
        bulge: Vec::new(),
        arcs,
        seam,
        pie: None,
        slots,
    }
}

/// Two shafts in one body, their seams alike in the way: both shelled, and one moved alone.
fn two() {
    let tol = Tol::witness();
    for (a, b) in [(20.0, 20.0), (20.0, 60.0), (60.0, 25.0), (12.0, 25.0)] {
        let name = format!("N two seams={a},{b}");
        if !wanted(&name) {
            continue;
        }
        let made = || -> Result<(AtRestBody<f64>, In, In), String> {
            let (x, y) = (
                d("x".into(), cyl(0.01, 0.03), 2, a, vec![key(0.0)]),
                d("y".into(), cyl(0.01, 0.03), 2, b, vec![key(0.0)]),
            );
            let m = geom_core::test_support::rigid(
                &Affine3::translation(Vec3::new(0.0, 0.0, 0.1)),
                tol,
            );
            let up = y.body(tol)?;
            let up = finished("up", topo::transform_rigid(&*up, &m).unwrap(), tol);
            match topo::union(&x.body(tol)?, &up, tol) {
                Ok(BooleanResult::Body(u)) => Ok((u.body, x.inset(&|_| 0.0), x.inset(&|_| 0.001))),
                e => Err(format!("{e:?}")),
            }
        };
        let start = std::time::Instant::now();
        let r = std::panic::catch_unwind(|| {
            let (body, d0, d1) = made()?;
            let out = topo::shell(&body, 0.001, tol, geom_core::WorkAllowance::ONE)
                .map_err(|e| format!("{e} ### {e:?}"))?;
            let (v0, v1) = (d0.volume(), d1.volume());
            let mut bad = Vec::new();
            if let Err(e) = topo::validate_geometric(&out.body, tol) {
                bad.push(format!("tier 3 {e:?}"))
            }
            let got = vol(&out.body, tol);
            if (got - 2.0 * (v0 - v1)).abs() > 1e-5 * v0 {
                bad.push(format!("volume {got}"))
            }
            let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
            if let Err(e) = topo::test_support::origins_stand(&body, &out.body, &said, 0.005, tol) {
                bad.push(e)
            }
            Ok((
                format!(
                    "{:016x} solids {}",
                    hash(&format!("{:?}{:?}", out.body, out.naming)),
                    body.solids().count()
                ),
                bad,
            ))
        });
        report(&name, start, r);
        for which in 0..2 {
            let start = std::time::Instant::now();
            let r = std::panic::catch_unwind(|| {
                let (body, d0, d1) = made()?;
                let (v0, v1) = (d0.volume(), d1.volume());
                let mut charts: BTreeMap<topo::SurfaceKey, Vec<FaceKey>> = BTreeMap::new();
                for (f, r) in body.faces() {
                    let e = body
                        .edges()
                        .find(|&(e, _)| topo::edge_faces(&body, e).contains(&f))
                        .unwrap()
                        .0;
                    if usize::from(samples(&body, e)[4].z > 0.05) == which {
                        charts.entry(r.surface).or_default().push(f)
                    }
                }
                let moves: Vec<topo::ChartMove<f64>> = charts
                    .into_values()
                    .map(|faces| {
                        let same = body.get_face(faces[0]).unwrap().sense.same_sense();
                        topo::ChartMove {
                            faces,
                            distance: if same { -0.001 } else { 0.001 },
                        }
                    })
                    .collect();
                let mut out: Body<f64> = (*body).clone();
                let got =
                    topo::offset_charts_together(&mut out, &moves, Band::linear(tol).unwrap(), tol)
                        .map_err(|e| format!("{e} ### {e:?}"))?;
                let said = topo::test_support::SaidOrigins::of_move(&out, &got.moved);
                let mut bad = Vec::new();
                if let Err(e) = topo::test_support::origins_stand(&body, &out, &said, 0.005, tol) {
                    bad.push(e)
                }
                let done =
                    topo::finish(topo::Built::of(out), tol).map_err(|e| format!("finish {e:?}"))?;
                let v = vol(&done, tol);
                if (v - v0 - v1).abs() > 1e-5 * v0 {
                    bad.push(format!("volume {v}"))
                }
                Ok((format!("identity {}", got.moved.is_identity()), bad))
            });
            report(&format!("{name} move {which}"), start, r);
        }
    }
}

/// Faults put into a true record, and which the PR's oracle sees (MUT=oracle-old: main's check).
fn faults() {
    if !wanted("ORACLE") {
        return;
    }
    let tol = Tol::witness();
    for (n, slots, seam, arcs) in [
        ("cut12", vec![key(0.0)], 12.0, 2),
        ("cut5", vec![key(0.0)], 5.0, 2),
        ("moved", vec![key(0.0)], 20.0, 2),
        ("still", vec![key(0.0)], 90.0, 2),
        ("four", vec![key(0.0)], 20.0, 4),
        (
            "out",
            vec![Slot {
                span: (0.0, 0.06),
                ..key(0.0)
            }],
            25.0,
            2,
        ),
    ] {
        let x = d(n.into(), cyl(0.01, 0.03), arcs, seam, slots);
        let body = x.body(tol).unwrap();
        let out = topo::shell(&body, 0.001, tol, geom_core::WorkAllowance::ONE).unwrap();
        let truth = || topo::test_support::SaidOrigins::of_shell(&out.naming);
        let ask = |s: &topo::test_support::SaidOrigins| {
            topo::test_support::origins_stand(&body, &out.body, s, 0.005, tol)
        };
        println!("ORACLE {n} | the record itself: {:?}", ask(&truth()).err());
        let chart = |f| body.get_face(f).map(|f| f.surface);
        let said: Vec<_> = truth().faces.into_iter().collect();
        let (mut seen, mut missed) = (0, Vec::new());
        for i in 0..said.len() {
            for j in 0..i {
                let mut s = truth();
                s.faces.insert(said[i].0, said[j].1);
                s.faces.insert(said[j].0, said[i].1);
                if ask(&s).is_err() {
                    seen += 1
                } else {
                    missed.push(format!(
                        "{:?}<->{:?} one wall: {}",
                        said[i].1,
                        said[j].1,
                        chart(said[i].1) == chart(said[j].1)
                    ))
                }
            }
        }
        println!("ORACLE {n} | two faces' names swapped: seen {seen}, missed {missed:?}");
        let (mut seen, mut missed) = (0, Vec::new());
        for i in 0..said.len() {
            for j in 0..said.len() {
                if i != j {
                    let mut s = truth();
                    s.faces.insert(said[i].0, said[j].1);
                    if ask(&s).is_err() {
                        seen += 1
                    } else {
                        missed.push(format!(
                            "{:?} as {:?} one wall: {}",
                            said[i].1,
                            said[j].1,
                            chart(said[i].1) == chart(said[j].1)
                        ))
                    }
                }
            }
        }
        println!("ORACLE {n} | one face said to be another: seen {seen}, missed {missed:?}");
        let e = truth().edges.len();
        let (mut seen, mut missed) = (0, Vec::new());
        for i in 0..e {
            for j in 0..i {
                let mut s = truth();
                let o = s.edges[i].1.clone();
                s.edges[i].1 = s.edges[j].1.clone();
                s.edges[j].1 = o;
                if s.edges[i].1 == s.edges[j].1 {
                    continue;
                }
                if ask(&s).is_err() {
                    seen += 1
                } else {
                    missed.push(format!("{:?}<->{:?}", s.edges[i], s.edges[j]))
                }
            }
        }
        println!("ORACLE {n} | two edges' names swapped: seen {seen}, missed {missed:?}");
    }
}
/// Every seam, by degrees, of a stepped, a tapered and a chamfered shaft.
fn sweep_seams() {
    let h = 0.03;
    let step = vec![
        (0.0, -h),
        (0.010, -h),
        (0.010, 0.0),
        (0.0085, 0.0),
        (0.0085, h),
        (0.0, h),
    ];
    let cone = vec![(0.0, -h), (0.012, -h), (0.009, h), (0.0, h)];
    let cham = vec![
        (0.0, -h),
        (0.008, -h),
        (0.010, -h + 0.002),
        (0.010, h - 0.002),
        (0.008, h),
        (0.0, h),
    ];
    let small = Slot {
        floor: 0.0055,
        half: 0.0025,
        ..key(0.0)
    };
    let out = |s: &Slot| Slot {
        span: (0.0, 0.06),
        ..s.clone()
    };
    let across = Slot {
        span: (-0.012, 0.06),
        ..small.clone()
    };
    for (n, p, s) in [
        ("cylinder in", cyl(0.01, h), key(0.0)),
        ("cylinder out", cyl(0.01, h), out(&key(0.0))),
        ("step through", step.clone(), small.clone()),
        ("step out", step.clone(), across),
        ("cone in", cone.clone(), key(0.0)),
        ("cone out", cone.clone(), out(&key(0.0))),
        (
            "cone long",
            cone.clone(),
            Slot {
                span: (-0.012, 0.06),
                ..key(0.0)
            },
        ),
        (
            "chamfer long",
            cham.clone(),
            Slot {
                span: (-0.012, 0.06),
                ..key(0.0)
            },
        ),
        (
            "cone low",
            cone.clone(),
            Slot {
                span: (-0.06, 0.012),
                ..key(0.0)
            },
        ),
        (
            "step low",
            step.clone(),
            Slot {
                span: (-0.06, 0.012),
                ..small.clone()
            },
        ),
        ("chamfer in", cham.clone(), key(0.0)),
        ("chamfer out", cham, out(&key(0.0))),
    ] {
        for k in 0..45 {
            shell(
                &d(
                    format!("S {n} seam={}", 1.0 + f64::from(k)),
                    p.clone(),
                    0,
                    1.0 + f64::from(k),
                    vec![s.clone()],
                ),
                0.001,
                &[],
            );
        }
    }
}

/// A shaft of `m` steps, a keyway in each and its seam in the way of every
/// one; with `end`, the last keyway's grown side comes exactly to the seam, so
/// that the shell refuses once every other line is off.
fn steps(m: usize, end: bool) {
    let h = 0.012;
    let r = |k: usize| if k % 2 == 0 { 0.010 } else { 0.0092 };
    let mut poly = vec![(0.0, 0.0)];
    for k in 0..m {
        poly.push((r(k), h * k as f64));
        poly.push((r(k), h * (k + 1) as f64));
    }
    poly.push((0.0, h * m as f64));
    let slots = (0..m)
        .map(|k| {
            let grown = (r(k) - 0.0008) * 20.0_f64.to_radians().sin() - 0.0008;
            Slot {
                half: if end && k + 1 == m {
                    grown
                } else {
                    grown + 0.0003
                },
                floor: 0.0065,
                span: (h * k as f64 + 0.003, h * k as f64 + 0.009),
                ..key(0.0)
            }
        })
        .collect();
    shell(
        &d(format!("Y steps={m} end={end}"), poly, 0, 20.0, slots),
        0.0008,
        &[],
    );
}

/// Bodies whose move uses up a face of theirs, with a seam near it or on it.
fn used_up() {
    let (h, t) = (0.03, 0.001);
    let seams = [5.0, 14.0, 17.0, 19.0, 20.0, 22.0, 25.0, 30.0, 60.0, 90.0];
    let collar = |w: f64| {
        vec![
            (0.0, -h),
            (0.009, -h),
            (0.009, 0.0),
            (0.011, 0.0),
            (0.011, w),
            (0.009, w),
            (0.009, h),
            (0.0, h),
        ]
    };
    let groove = |w: f64| {
        vec![
            (0.0, -h),
            (0.011, -h),
            (0.011, 0.0),
            (0.009, 0.0),
            (0.009, w),
            (0.011, w),
            (0.011, h),
            (0.0, h),
        ]
    };
    let cham = |c: f64| {
        vec![
            (0.0, -h),
            (0.010, -h),
            (0.010, h - c),
            (0.010 - c, h),
            (0.0, h),
        ]
    };
    let step = |s: f64| {
        vec![
            (0.0, -h),
            (0.010, -h),
            (0.010, 0.0),
            (0.010 - s, 0.0),
            (0.010 - s, h),
            (0.0, h),
        ]
    };
    let bore = |a: f64| tube(a, 0.012, h);
    let taper = |w: f64| {
        vec![
            (0.0, -h),
            (0.012, -h),
            (0.009, h - 0.01),
            (0.0105, h - 0.01),
            (0.0105, h - 0.01 + w),
            (0.009, h - 0.01 + w),
            (0.009, h),
            (0.0, h),
        ]
    };
    let across = Slot {
        span: (-0.02, 0.06),
        ..key(0.0)
    };
    let low = Slot {
        span: (-0.02, -0.008),
        ..key(0.0)
    };
    let near_end = |e: f64| Slot {
        span: (-0.012, h - e),
        ..key(0.0)
    };
    let two = |turn: f64| {
        vec![
            across.clone(),
            Slot {
                turn,
                ..across.clone()
            },
        ]
    };
    for seam in seams {
        let mut all: Vec<D> = Vec::new();
        let mut add = |n: String, p: Vec<(f64, f64)>, s: Vec<Slot>| {
            all.push(d(format!("U {n} seam={seam}"), p, 0, seam, s));
        };
        for w in [0.0012, 0.0019, 0.0021, 0.003] {
            add(
                format!("collar {w} across"),
                collar(w),
                vec![across.clone()],
            );
            add(format!("collar {w} low"), collar(w), vec![low.clone()]);
            add(
                format!("groove {w} across"),
                groove(w),
                vec![across.clone()],
            );
            add(format!("taper collar {w}"), taper(w), vec![key(0.0)]);
            add(format!("near end {w}"), cyl(0.01, h), vec![near_end(w)]);
        }
        for c in [0.0003, 0.0008, 0.0012, 0.0013] {
            add(format!("chamfer {c}"), cham(c), vec![across.clone()]);
        }
        for s in [0.0002, 0.0008, 0.0015] {
            add(format!("step {s}"), step(s), vec![across.clone()]);
        }
        for a in [0.0040, 0.0044, 0.0046, 0.0048] {
            add(format!("web {a}"), bore(a), vec![across.clone()]);
        }
        for turn in [38.0, 45.0, 50.0, 56.0, 60.0, 65.0] {
            add(format!("rib {turn}"), cyl(0.01, h), two(turn));
        }
        for x in &all {
            shell(x, t, &[]);
            moved(x, "in", &|_| t);
            moved(x, "out", &|_| -t);
        }
    }
}
/// The same through the chart-by-chart door: rounded pockets in a round wall.
fn used_up_general() {
    let (h, t) = (0.03, 0.001);
    let pocket = |turn: f64, z: f64| Slot {
        round: true,
        half: 0.0025,
        span: (z, z + 0.003),
        ..key(turn)
    };
    for seam in [0.0, 5.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 25.0, 60.0] {
        let mut all: Vec<D> = Vec::new();
        for g in [0.0012, 0.0019, 0.0021, 0.003] {
            let top = h - g - 0.0025 - 0.003;
            all.push(d(
                format!("V near end {g} seam={seam}"),
                cyl(0.01, h),
                2,
                seam,
                vec![pocket(0.0, top)],
            ));
            all.push(d(
                format!("V strip {g} seam={seam}"),
                cyl(0.01, h),
                2,
                seam,
                vec![pocket(0.0, 0.0), pocket(0.0, 0.008 + g)],
            ));
        }
        for turn in [34.0, 40.0, 45.0, 50.0] {
            all.push(d(
                format!("V rib {turn} seam={seam}"),
                cyl(0.01, h),
                2,
                seam,
                vec![pocket(0.0, 0.0), pocket(turn, 0.0)],
            ));
        }
        for x in &all {
            shell(x, t, &[]);
        }
    }
}
/// Keyed shafts with a corner between two arcs of their meridian.
fn arcs() {
    let h = 0.03;
    // A fillet and a dome that meet at (6, 26); the dome's centre is on the axis.
    let dome = (
        vec![
            (0.0, -h),
            (0.010, -h),
            (0.010, 0.020),
            (0.006, 0.026),
            (0.0, 0.028),
        ],
        vec![0.0, 0.0, 0.5, ((6.0f64).atan2(8.0) / 4.0).tan(), 0.0],
    );
    // Two hollows round the shaft that meet in a ridge.
    let ridge = (
        vec![
            (0.0, -h),
            (0.010, -h),
            (0.010, 0.0),
            (0.0095, 0.006),
            (0.010, 0.012),
            (0.010, h),
            (0.0, h),
        ],
        vec![0.0, 0.0, -0.2, -0.2, 0.0, 0.0, 0.0],
    );
    // Two beads that meet in a valley.
    let beads = (
        vec![
            (0.0, -h),
            (0.010, -h),
            (0.010, 0.0),
            (0.010, 0.006),
            (0.010, 0.012),
            (0.010, h),
            (0.0, h),
        ],
        vec![0.0, 0.0, 0.6, 0.6, 0.0, 0.0, 0.0],
    );
    let taper = (
        vec![
            (0.0, -h),
            (0.012, -h),
            (0.010, 0.0),
            (0.0095, 0.006),
            (0.010, 0.012),
            (0.009, h),
            (0.0, h),
        ],
        vec![0.0, 0.0, -0.2, -0.2, 0.0, 0.0, 0.0],
    );
    let span = |a: f64, b: f64| Slot {
        span: (a, b),
        ..key(0.0)
    };
    for (n, (poly, bulge)) in [
        ("dome", dome),
        ("ridge", ridge),
        ("beads", beads),
        ("taper", taper),
    ] {
        for (k, s) in [
            ("low", span(-0.022, -0.006)),
            ("out", span(-0.06, -0.006)),
            ("high", span(0.016, 0.026)),
            ("across", span(-0.012, 0.018)),
            ("top", span(-0.012, 0.06)),
        ] {
            for seam in [10.0, 16.0, 18.0, 20.0, 22.0, 24.0, 26.0, 28.0, 60.0] {
                let mut x = d(
                    format!("Q {n} {k} seam={seam}"),
                    poly.clone(),
                    0,
                    seam,
                    vec![s.clone()],
                );
                x.bulge = bulge.clone();
                shell(&x, 0.001, &[]);
                moved(&x, "in", &|_| 0.001);
                moved(&x, "out", &|_| -0.001);
            }
        }
    }
}
fn main() {
    if std::env::var("COST").is_ok() {
        for m in [2, 4, 8, 16] {
            steps(m, false);
            steps(m, true);
        }
        return;
    }
    faults();
    if std::env::var("DELTA").is_ok() {
        std::panic::set_hook(Box::new(|_| ()));
        used_up();
        used_up_general();
        return arcs();
    }
    if std::env::var("SWEEP").is_ok() {
        return sweep_seams();
    }
    std::panic::set_hook(Box::new(|_| ()));
    let (r, h, t) = (0.01, 0.03, 0.001);
    let out_of = |turn: f64| Slot {
        span: (0.0, 0.06),
        ..key(turn)
    };
    let side = (3.0f64 / 10.0).asin().to_degrees();
    let inner_side = (4.0f64 / 9.0).asin().to_degrees();
    // A: seams of one arc, two, three, four, five, about one keyway.
    for arcs in [0, 3, 4, 5] {
        for seam in [15.0, 20.0, -25.0, 26.0, 40.0] {
            shell(
                &d(
                    format!("A arcs={arcs} seam={seam}"),
                    cyl(r, h),
                    arcs,
                    seam,
                    vec![key(0.0)],
                ),
                t,
                &[],
            );
        }
    }
    // B: the seam on the keyway's side, before and after, and a hair off.
    for (what, at) in [("before", side), ("after", inner_side)] {
        for off in [
            0.0, 1e-9, 1e-7, -1e-7, 1e-5, -1e-5, 1e-3, -1e-3, 0.02, -0.02, 0.2, -0.2,
        ] {
            for (n, k) in [("in", key(0.0)), ("out", out_of(0.0))] {
                shell(
                    &d(
                        format!("B {what} {off:e} {n}"),
                        cyl(r, h),
                        2,
                        at + off,
                        vec![k],
                    ),
                    t,
                    &[],
                );
            }
        }
    }
    // C: tapered shafts.
    for (n, poly) in [
        ("up", vec![(0.0, -h), (0.012, -h), (0.009, h), (0.0, h)]),
        ("down", vec![(0.0, -h), (0.009, -h), (0.012, h), (0.0, h)]),
        ("steep", vec![(0.0, -h), (0.016, -h), (0.008, h), (0.0, h)]),
    ] {
        for (k, s) in [
            ("in", key(0.0)),
            ("out", out_of(0.0)),
            (
                "low",
                Slot {
                    span: (-0.06, 0.0),
                    ..key(0.0)
                },
            ),
        ] {
            for seam in [
                5.0, 12.0, 15.0, 17.0, 19.0, 21.0, 24.0, 28.0, 33.0, 60.0, -19.0, -24.0,
            ] {
                shell(
                    &d(
                        format!("C {n} {k} seam={seam}"),
                        poly.clone(),
                        0,
                        seam,
                        vec![s.clone()],
                    ),
                    t,
                    &[],
                );
            }
        }
    }
    // D: a stepped shaft, the keyway through the step.
    let step = vec![
        (0.0, -h),
        (0.010, -h),
        (0.010, 0.0),
        (0.0085, 0.0),
        (0.0085, h),
        (0.0, h),
    ];
    let narrow = Slot {
        floor: 0.0055,
        half: 0.0025,
        ..key(0.0)
    };
    for seam in [13.0, 16.0, 18.0, 20.0, 22.0, 24.0, 27.0, 29.0, 90.0, -20.0] {
        for (k, span) in [
            ("through", (-0.012, 0.012)),
            ("out", (-0.012, 0.06)),
            ("one", (-0.02, -0.005)),
            ("other", (0.006, 0.02)),
        ] {
            shell(
                &d(
                    format!("D {k} seam={seam}"),
                    step.clone(),
                    0,
                    seam,
                    vec![Slot {
                        span,
                        ..narrow.clone()
                    }],
                ),
                t,
                &[],
            );
        }
    }
    // E: chamfered shaft (cone, cylinder, cone), keyway out of an end, and a flat.
    let cham = vec![
        (0.0, -h),
        (0.008, -h),
        (0.010, -h + 0.002),
        (0.010, h - 0.002),
        (0.008, h),
        (0.0, h),
    ];
    for seam in [14.0, 19.0, 21.0, 23.0, 25.0, 28.0, 31.0, 90.0] {
        shell(
            &d(
                format!("E key seam={seam}"),
                cham.clone(),
                0,
                seam,
                vec![out_of(0.0)],
            ),
            t,
            &[],
        );
    }
    let flat = |floor: f64, span: (f64, f64)| Slot {
        half: 0.02,
        floor,
        span,
        ..key(0.0)
    };
    for seam in [20.0, 27.0, 29.0, 31.0, 33.0, 35.0, 37.0, 40.0, 60.0] {
        shell(
            &d(
                format!("E flat seam={seam}"),
                cham.clone(),
                0,
                seam,
                vec![flat(0.0085, (-0.06, 0.06))],
            ),
            0.0008,
            &[],
        );
        shell(
            &d(
                format!("E halfflat seam={seam}"),
                cham.clone(),
                0,
                seam,
                vec![flat(0.0085, (0.0, 0.06))],
            ),
            0.0008,
            &[],
        );
    }
    // F: a tube with a keyway in its bore, where the inset goes the other way.
    let bore = |half: f64, floor: f64, span| Slot {
        inner: true,
        half,
        floor,
        turn: 0.0,
        span,
        round: false,
    };
    let br = |s: f64| s.asin().to_degrees();
    for (k, span) in [
        ("in", (-0.012, 0.012)),
        ("out", (0.0, 0.06)),
        ("all", (-0.06, 0.06)),
    ] {
        // Bore 10 mm, half 3: 17.5 deg; grown to 11 and 4: 21.3 deg.
        for seam in [
            10.0,
            16.0,
            br(0.3) + 0.5,
            19.0,
            20.5,
            br(4.0 / 11.0) + 0.5,
            60.0,
            -19.0,
        ] {
            shell(
                &d(
                    format!("F {k} seam={seam:.3}"),
                    tube(0.010, 0.020, h),
                    0,
                    seam,
                    vec![bore(0.003, 0.014, span)],
                ),
                t,
                &[],
            );
        }
    }
    // G: open shells, the seam in the way.
    let k = |turn| key(turn);
    for seam in [12.0, 20.0, 60.0] {
        for (n, open) in [
            ("wall", vec![(0, 1)]),
            ("ends", vec![(0, 0), (0, 2)]),
            ("end", vec![(0, 0)]),
            ("floor", vec![slot_l(0, 2)]),
            ("side", vec![slot_l(0, 0)]),
            ("keyend", vec![slot_l(0, 3)]),
            ("slot", vec![slot_l(0, 0), slot_l(0, 1), slot_l(0, 2)]),
        ] {
            shell(
                &d(
                    format!("G {n} seam={seam}"),
                    cyl(r, h),
                    2,
                    seam,
                    vec![k(0.0)],
                ),
                t,
                &open,
            );
            shell(
                &d(
                    format!("G out {n} seam={seam}"),
                    cyl(r, h),
                    2,
                    seam,
                    vec![out_of(0.0)],
                ),
                t,
                &open,
            );
        }
    }
    // H: outward and unlike moves through the door itself.
    let cone = vec![(0.0, -h), (0.012, -h), (0.009, h), (0.0, h)];
    // Two nappes in one solid: an hourglass is not drawn; a cone opening up and one down.
    let spool = vec![(0.0, -h), (0.013, -h), (0.009, 0.0), (0.013, h), (0.0, h)];
    let spool_key = Slot {
        span: (-0.02, 0.02),
        ..key(0.0)
    };
    for seam in [
        9.0, 11.0, 12.0, 14.0, 16.0, 17.0, 19.0, 20.0, 22.0, 25.0, 40.0,
    ] {
        let list = [
            d(
                format!("H cyl seam={seam}"),
                cyl(r, h),
                2,
                seam,
                vec![key(0.0)],
            ),
            d(
                format!("H cone seam={seam}"),
                cone.clone(),
                0,
                seam,
                vec![key(0.0)],
            ),
            d(
                format!("H spool seam={seam}"),
                spool.clone(),
                0,
                seam,
                vec![spool_key.clone()],
            ),
            d(
                format!("H bore seam={seam}"),
                tube(0.010, 0.020, h),
                0,
                seam,
                vec![bore(0.003, 0.014, (-0.012, 0.012))],
            ),
        ];
        for x in &list {
            moved(x, "out", &|_| -t);
            moved(x, "in", &|_| t);
            moved(x, "sides only", &|l| {
                if l == slot_l(0, 0) { t } else { 0.0 }
            });
            moved(x, "wall only", &|l| if l.0 == 0 { t } else { 0.0 });
            moved(x, "wall out", &|l| if l.0 == 0 { -t } else { 0.0 });
            moved(x, "unlike", &|l| match l {
                (0, 1) => 0.0007,
                (0, 2) => 0.0013,
                (0, _) => 0.0004,
                (_, 0) => 0.0015,
                (_, 1) => -0.0005,
                (_, 2) => 0.0002,
                _ => 0.0009,
            });
        }
    }
    // I: rounded keyways (another axis: the general door), and spool shells.
    for seam in [12.0, 20.0, 25.0, 60.0] {
        shell(
            &d(
                format!("I round seam={seam}"),
                cyl(r, h),
                2,
                seam,
                vec![Slot {
                    round: true,
                    span: (-0.009, 0.009),
                    ..key(0.0)
                }],
            ),
            t,
            &[],
        );
    }
    for seam in [13.0, 16.0, 18.0, 20.0, 23.0, 26.0] {
        shell(
            &d(
                format!("I spool seam={seam}"),
                spool.clone(),
                0,
                seam,
                vec![spool_key.clone()],
            ),
            t,
            &[],
        );
        shell(
            &d(
                format!("I spool out seam={seam}"),
                spool.clone(),
                0,
                seam,
                vec![Slot {
                    span: (0.005, 0.06),
                    ..key(0.0)
                }],
            ),
            t,
            &[],
        );
    }
    // J: wedges with a cut on their wall.
    for seam in [14.0, 20.0, 25.0, 40.0, -20.0] {
        let mut w = d(
            format!("J wedge seam={seam}"),
            cyl(r, h),
            2,
            seam,
            vec![key(0.0)],
        );
        w.pie = Some((-70.0, 65.0));
        w.slots[0].floor = 0.0072;
        shell(&w, 0.0008, &[]);
        w.name = format!("J wedge out seam={seam}");
        w.slots[0].span = (0.0, 0.06);
        shell(&w, 0.0008, &[]);
    }
    // M: a seam on the edge of a flat or a keyway of round numbers.
    for (n, slot, seam) in [
        ("half flat, 60", flat(0.005, (0.0, 0.06)), 60.0),
        ("flat between, 60", flat(0.005, (-0.012, 0.012)), 60.0),
        ("whole flat, 60", flat(0.005, (-0.06, 0.06)), 60.0),
        (
            "keyway half 5, 30",
            Slot {
                half: 0.005,
                floor: 0.0065,
                ..key(0.0)
            },
            30.0,
        ),
        (
            "keyway half 5 out, 30",
            Slot {
                half: 0.005,
                floor: 0.0065,
                ..out_of(0.0)
            },
            30.0,
        ),
        ("keyway at 73, 90", key(90.0 - side), 90.0),
    ] {
        shell(
            &d(format!("M {n}"), cyl(r, h), 2, seam, vec![slot.clone()]),
            t,
            &[],
        );
        shell(
            &d(
                format!("M {n} turned 1 deg"),
                cyl(r, h),
                2,
                seam + 1.0,
                vec![slot.clone()],
            ),
            t,
            &[],
        );
        shell(
            &d(format!("M {n} one arc"), cyl(r, h), 0, seam, vec![slot]),
            t,
            &[],
        );
    }
    two();
    // K: two seams in one keyway, and three keyways at once; keyways at two heights.
    let small = |turn: f64| Slot {
        half: 0.0015,
        floor: 0.0075,
        ..key(turn)
    };
    for (arcs, seam) in [(8, 11.0), (12, 10.0), (12, 14.0), (6, 11.5)] {
        shell(
            &d(
                format!("K three arcs={arcs} seam={seam}"),
                cyl(r, h),
                arcs,
                seam,
                vec![small(0.0), small(90.0), small(180.0)],
            ),
            t,
            &[],
        );
        shell(
            &d(
                format!("K heights arcs={arcs} seam={seam}"),
                cyl(r, h),
                arcs,
                seam,
                vec![
                    Slot {
                        span: (-0.02, -0.004),
                        ..small(0.0)
                    },
                    Slot {
                        span: (0.004, 0.02),
                        ..small(8.0)
                    },
                ],
            ),
            t,
            &[],
        );
    }
    // L: thickness swept through the pose.
    for t in [
        0.0001, 0.0003, 0.0005, 0.0008, 0.0012, 0.0015, 0.002, 0.0025, 0.003,
    ] {
        for seam in [18.0, 20.0, 25.0] {
            shell(
                &d(format!("L seam={seam}"), cyl(r, h), 2, seam, vec![key(0.0)]),
                t,
                &[],
            );
        }
    }
    // Z: a large body that refuses in the end.
    let n = 12;
    let many: Vec<Slot> = (0..n)
        .map(|k| Slot {
            half: 0.0012,
            floor: 0.0085,
            span: (
                -0.028 + 0.0045 * f64::from(k),
                -0.0255 + 0.0045 * f64::from(k),
            ),
            ..key(0.0)
        })
        .collect();
    shell(
        &d(
            "Z twelve keyways, all shell".into(),
            cyl(r, h),
            4,
            9.0,
            many.clone(),
        ),
        0.0009,
        &[],
    );
    let mut last = many.clone();
    last.push(Slot {
        half: 0.0012,
        floor: 0.0012,
        turn: 180.0,
        span: (-0.0292, 0.0),
        ..key(0.0)
    });
    shell(
        &d(
            "Z twelve keyways, refuses in the end".into(),
            cyl(r, h),
            4,
            9.0,
            last,
        ),
        0.0009,
        &[],
    );
}
