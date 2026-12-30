//! **Flat-faced bodies as polygons**: an oracle that reads one with
//! nothing of the kernel's but its corners, planes and loops, and the
//! random parts the sweeps over it draw. It asks four questions: whether
//! two sides of one face cross, whether a hole is outside its face,
//! whether a side runs through a face it is not on, and whether any point
//! near them is wound other than none or once.
//!
//! These parts lean, and may have a face opened. No two of their faces stand
//! level but by a feature's own two ends, and only their polygons are judged:
//! level faces, and volumes, are `sweep::test_support::cut_block`'s.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;

use geom_core::{Point3, Tol, Vec3};
use sweep::test_support::{corners, extruded, sketch_at, sketch_from_axes};
use test_utils::fuzz::Rng;
use topo::{Body, FaceKey, VertexKey};

pub(crate) type Done = <f64 as topo::AtRestPolicy>::Finished;
pub(crate) type Outline = Vec<(f64, f64)>;

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

// ---- The oracle. ----

/// A plane face as its polygons: the loops wind counterclockwise about
/// `normal`, holes the other way.
#[derive(Clone)]
pub(crate) struct Flat {
    pub(crate) key: FaceKey,
    pub(crate) normal: Vec3<f64>,
    pub(crate) through: Point3<f64>,
    pub(crate) loops: Vec<Vec<VertexKey>>,
}

/// A flat-faced body as polygons.
#[derive(Clone)]
pub(crate) struct Polyhedron {
    pub(crate) faces: Vec<Flat>,
    pub(crate) at: BTreeMap<VertexKey, Point3<f64>>,
}

/// Two directions square to `normal` and to each other, turning
/// counterclockwise about it.
pub(crate) fn across(normal: Vec3<f64>) -> (Vec3<f64>, Vec3<f64>) {
    let u = if normal.x.abs() < 0.6 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    let a = normal.cross(u);
    let a = a * (1.0 / a.norm());
    (a, normal.cross(a))
}

/// Twice the signed area of the triangle `a b c`.
pub(crate) fn turn(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// How often the closed polygons wind about the origin.
pub(crate) fn winding(polygons: &[Vec<(f64, f64)>]) -> i32 {
    let mut winds = 0;
    for polygon in polygons {
        for (i, &p) in polygon.iter().enumerate() {
            let q = polygon[(i + 1) % polygon.len()];
            if (p.1 <= 0.0) != (q.1 <= 0.0) {
                let side = turn(p, q, (0.0, 0.0));
                if p.1 <= 0.0 && side > 0.0 {
                    winds += 1;
                } else if p.1 > 0.0 && side < 0.0 {
                    winds -= 1;
                }
            }
        }
    }
    winds
}

impl Flat {
    /// The loops as polygons in the face's plane, seen from `eye`.
    pub(crate) fn seen_from(
        &self,
        at: &BTreeMap<VertexKey, Point3<f64>>,
        eye: Point3<f64>,
    ) -> Vec<Vec<(f64, f64)>> {
        let (a, b) = across(self.normal);
        self.loops
            .iter()
            .map(|lp| {
                lp.iter()
                    .map(|v| ((at[v] - eye).dot(a), (at[v] - eye).dot(b)))
                    .collect()
            })
            .collect()
    }

    /// The sides, each by its two corners.
    pub(crate) fn sides(&self) -> Vec<(VertexKey, VertexKey)> {
        self.loops
            .iter()
            .flat_map(|lp| (0..lp.len()).map(|i| (lp[i], lp[(i + 1) % lp.len()])))
            .collect()
    }
}

impl Polyhedron {
    pub(crate) fn of(body: &Body<f64>) -> Self {
        let faces = body
            .faces()
            .map(|(key, _)| {
                let plane = topo::face_normal::face_plane(body, key).expect("a flat face");
                let loops = topo::test_support::meeting::cycles_of(body, key)
                    .into_iter()
                    .map(|cycle| {
                        cycle
                            .into_iter()
                            .map(|he| body.get_half_edge(he).unwrap().start)
                            .collect()
                    })
                    .collect();
                Flat {
                    key,
                    normal: plane.normal,
                    through: plane.origin,
                    loops,
                }
            })
            .collect();
        Self {
            faces,
            at: body.vertex_points().collect(),
        }
    }

    /// Puts every corner of a face `moved` names where the planes at it
    /// meet, solved from the three that fix it best, and answers one whose
    /// other planes miss that point.
    pub(crate) fn solve_corners(&mut self, moved: &dyn Fn(FaceKey) -> bool) -> Option<VertexKey> {
        let mut missed = None;
        for (v, at) in &mut self.at {
            let around: Vec<&Flat> = self
                .faces
                .iter()
                .filter(|f| f.loops.iter().flatten().any(|w| w == v))
                .collect();
            if !around.iter().any(|f| moved(f.key)) {
                continue;
            }
            // The best-conditioned three of the planes at the corner.
            let mut best = (0.0, *at);
            for (i, a) in around.iter().enumerate() {
                for (j, b) in around.iter().enumerate().skip(i + 1) {
                    for c in &around[j + 1..] {
                        let det = a.normal.dot(b.normal.cross(c.normal));
                        if det.abs() > best.0 {
                            let off = |f: &Flat| f.normal.dot(f.through - *at);
                            let to = b.normal.cross(c.normal) * off(a)
                                + c.normal.cross(a.normal) * off(b)
                                + a.normal.cross(b.normal) * off(c);
                            best = (det.abs(), *at + to * (1.0 / det));
                        }
                    }
                }
            }
            *at = best.1;
            let off = |f: &&Flat| f.normal.dot(f.through - *at).abs() > 1e-8;
            if around.iter().any(off) {
                missed.get_or_insert(*v);
            }
        }
        missed
    }

    /// Two sides of one face that cross, neither at an end.
    pub(crate) fn sides_cross(&self) -> bool {
        self.faces.iter().any(|face| {
            let (a, b) = across(face.normal);
            let flat = |v: VertexKey| {
                let d = self.at[&v] - face.through;
                (d.dot(a), d.dot(b))
            };
            let sides = face.sides();
            sides.iter().enumerate().any(|(i, &(p, q))| {
                sides[i + 1..].iter().any(|&(r, s)| {
                    let (p, q, r, s) = (flat(p), flat(q), flat(r), flat(s));
                    let parted = |x: f64, y: f64| x * y < 0.0 && x.abs().min(y.abs()) > 1e-12;
                    parted(turn(p, q, r), turn(p, q, s)) && parted(turn(r, s, p), turn(r, s, q))
                })
            })
        })
    }

    /// A loop that stands outside its face: about a corner of a hole the
    /// other loops wind once, and about a corner of the outline not at all.
    pub(crate) fn a_hole_is_outside(&self) -> bool {
        self.faces.iter().any(|face| {
            (0..face.loops.len()).any(|i| {
                let mut others = face.seen_from(&self.at, self.at[&face.loops[i][0]]);
                let own = others.remove(i);
                let area: f64 = (0..own.len())
                    .map(|k| turn((0.0, 0.0), own[k], own[(k + 1) % own.len()]))
                    .sum();
                winding(&others) != i32::from(area < 0.0)
            })
        })
    }

    /// A side that runs through the inside of a face it does not touch.
    pub(crate) fn a_side_runs_through(&self) -> bool {
        self.faces.iter().any(|face| {
            let own: Vec<VertexKey> = face.loops.iter().flatten().copied().collect();
            self.faces
                .iter()
                .flat_map(Flat::sides)
                .filter(|(p, q)| !own.contains(p) && !own.contains(q))
                .any(|(p, q)| {
                    let (p, q) = (self.at[&p], self.at[&q]);
                    let off = |x: Point3<f64>| (x - face.through).dot(face.normal);
                    let (from, to) = (off(p), off(q));
                    if from * to >= 0.0 || from.abs().min(to.abs()) < 1e-9 {
                        return false;
                    }
                    let hit = p + (q - p) * (from / (from - to));
                    winding(&face.seen_from(&self.at, hit)) != 0
                })
        })
    }

    /// How often the body's boundary winds about `x`, by a ray along
    /// `ray`.
    pub(crate) fn winds(&self, x: Point3<f64>, ray: Vec3<f64>) -> i32 {
        self.faces
            .iter()
            .map(|face| {
                let facing = ray.dot(face.normal);
                let reach = (face.through - x).dot(face.normal) / facing;
                if reach <= 0.0 {
                    return 0;
                }
                let sense = if facing > 0.0 { 1 } else { -1 };
                sense * winding(&face.seen_from(&self.at, x + ray * reach))
            })
            .sum()
    }

    /// What is wrong with this body, if anything is.
    pub(crate) fn wrong(&self, rng: &mut Rng, points: usize) -> Option<String> {
        if self.sides_cross() {
            return Some("two sides of a face cross".into());
        }
        if self.a_hole_is_outside() {
            return Some("a hole is outside its face".into());
        }
        if self.a_side_runs_through() {
            return Some("a side runs through a face".into());
        }
        let corners: Vec<Point3<f64>> = self.at.values().copied().collect();
        for i in 0..points {
            // About a corner, or between two, at every scale.
            let near = corners[i % corners.len()];
            let toward = corners[rng.below(corners.len())];
            let along = if i % 2 == 0 { 0.0 } else { rng.unit() };
            let spread = rng.log_uniform(1e-4, 1.0);
            let mut to = || rng.range(-1.0, 1.0);
            let x = near + (toward - near) * along + Vec3::new(to(), to(), to()) * spread;
            let rays = [
                Vec3::new(to(), to(), 1.0),
                Vec3::new(to(), 1.0, to()),
                Vec3::new(1.0, to(), to()),
            ];
            let first = self.winds(x, rays[0]);
            // A ray through an edge miscounts, so three have to agree.
            if !matches!(first, 0 | 1) && rays[1..].iter().all(|&r| self.winds(x, r) == first) {
                return Some(format!("the boundary winds {first} times about {x:?}"));
            }
        }
        None
    }
}

// ---- The draws. ----

/// A closed outline of 3 to 7 corners about `centre`.
pub(crate) fn star(rng: &mut Rng, centre: (f64, f64), radius: (f64, f64)) -> Outline {
    let n = 3 + rng.below(5);
    let phase = rng.unit();
    (0..n)
        .map(|i| {
            let share = (i as f64 + phase + rng.range(-0.3, 0.3)) / n as f64;
            let (sin, cos) = (share * core::f64::consts::TAU).sin_cos();
            let r = rng.range(radius.0, radius.1);
            (centre.0 + r * cos, centre.1 + r * sin)
        })
        .collect()
}

pub(crate) fn rect(x: (f64, f64), y: (f64, f64)) -> Outline {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

pub(crate) fn slab(outline: &[(f64, f64)], z: (f64, f64)) -> Body<f64> {
    let ring = profile::test_support::bulge_loop(corners::<f64>(outline));
    extruded(sketch_at(z.0), vec![ring], z.1 - z.0, tol())
}

/// `outline` in the plane of `x` and `z`, four long over `y`.
pub(crate) fn on_its_side(outline: &[(f64, f64)]) -> Body<f64> {
    let ring = profile::test_support::bulge_loop(corners::<f64>(outline));
    let origin = Point3::new(0.0, 2.0, 0.0);
    let sketch = sketch_from_axes(origin, Vec3::unit_x(), Vec3::unit_z(), tol());
    extruded(sketch, vec![ring], 4.0, tol())
}

/// `body` finished, where it is at rest.
pub(crate) fn at_rest(body: Body<f64>) -> Option<Done> {
    topo::finish(topo::Built::of(body), tol()).ok()
}

/// A prism with up to three features, or `None` where the draw makes no
/// part.
pub(crate) fn part(rng: &mut Rng) -> Option<Done> {
    let mut body = match rng.below(4) {
        0 | 1 => slab(&star(rng, (0.0, 0.0), (1.5, 3.0)), (0.0, 2.0)),
        2 => on_its_side(&star(rng, (0.0, 1.0), (1.0, 2.5))),
        _ => slab(&rect((-2.0, 2.0), (-1.5, 1.5)), (0.0, 2.0)),
    };
    for _ in 0..rng.below(4) {
        let centre = (rng.range(-1.2, 1.2), rng.range(-1.2, 1.2));
        let outline = star(rng, centre, (0.1, 0.8));
        let (foot, tall) = (rng.range(0.0, 1.8), rng.range(0.2, 1.0));
        let across = |top: f64| slab(&rect((centre.0, centre.0 + tall), (-9.0, 9.0)), (foot, top));
        let (add, tool) = match rng.below(6) {
            0 => (false, slab(&outline, (foot, 5.0))),
            1 => (false, slab(&outline, (foot, foot + 0.5 * tall))),
            2 => (true, slab(&outline, (1.5, 2.0 + tall))),
            3 => (false, across(9.0)),
            4 => (false, across(foot + 0.4)),
            _ => {
                let beyond = (rng.range(2.5, 4.5), centre.1);
                let apart = star(rng, beyond, (0.1, 0.8));
                (true, slab(&apart, (foot, foot + tall)))
            }
        };
        let (a, b) = (at_rest(body)?, at_rest(tool)?);
        let made = if add {
            topo::union(&a, &b, tol())
        } else {
            topo::subtract(&a, &b, tol())
        };
        let made = made.ok()?;
        let whole: &Body<f64> = &made.body()?.body;
        body = whole.clone();
    }
    at_rest(body)
}
