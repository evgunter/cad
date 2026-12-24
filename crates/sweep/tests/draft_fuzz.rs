//! **Random drafts of random flat-faced parts, against an oracle that
//! shares nothing with the door** (`docs/DRAFT-DESIGN.md`).
//!
//! A part is a prism with pockets, slots, posts and loose neighbours. The
//! oracle turns each wall's plane itself, solves each corner from the
//! planes at it, and asks four questions of the polygons that come out:
//! whether two sides of one face cross, whether a hole is outside its
//! face, whether a side runs through a face it is not on, and whether any
//! point near them is wound other than none or once. A body the draft
//! serves has the oracle's corners and none of the four.
//!
//! A refusal is not judged: the oracle samples, so it cannot say that a
//! draft it finds nothing wrong with was one to serve.
//!
//! **It seldom reaches a hole's or a nested shell's own readings**: a
//! draft that compares no two loops of a face, or asks two shells one way
//! only, passes it. The named rows of `draft_plane_walls.rs` hold those.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::{Angle, Band, Point3, Tol, UnitVec3, Vec3};
use sweep::test_support::{corners, extruded, finished, sketch_at, sketch_from_axes};
use test_utils::fuzz::{Rng, effort, replay, scaled, start};
use topo::{Body, Draft, FaceKey, NeutralPlane, VertexKey, draft_faces};

test_utils::gated_to![
    "crates/topo/src/draft.rs",
    "crates/topo/src/shell.rs",
    "crates/topo/src/validate.rs",
    "crates/topo/src/offset_together.rs",
    "crates/topo/src/solid_contain.rs",
];

type Done = <f64 as topo::AtRestPolicy>::Finished;
type Outline = Vec<(f64, f64)>;

fn tol() -> Tol {
    Tol::witness()
}

// ---- The oracle. ----

/// A plane face as its polygons: the loops wind counterclockwise about
/// `normal`, holes the other way.
#[derive(Clone)]
struct Flat {
    key: FaceKey,
    normal: Vec3<f64>,
    through: Point3<f64>,
    loops: Vec<Vec<VertexKey>>,
}

/// A flat-faced body as polygons.
#[derive(Clone)]
struct Polyhedron {
    faces: Vec<Flat>,
    at: BTreeMap<VertexKey, Point3<f64>>,
}

/// Two directions square to `normal` and to each other, turning
/// counterclockwise about it.
fn across(normal: Vec3<f64>) -> (Vec3<f64>, Vec3<f64>) {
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
fn turn(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// How often the closed polygons wind about the origin.
fn winding(polygons: &[Vec<(f64, f64)>]) -> i32 {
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
    fn seen_from(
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
    fn sides(&self) -> Vec<(VertexKey, VertexKey)> {
        self.loops
            .iter()
            .flat_map(|lp| (0..lp.len()).map(|i| (lp[i], lp[(i + 1) % lp.len()])))
            .collect()
    }
}

impl Polyhedron {
    fn of(body: &Body<f64>) -> Self {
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

    /// This body with `walls` drafted, solved from the planes alone.
    fn drafted(&self, walls: &[FaceKey], draft: &Draft<f64>) -> Self {
        let (pull, up) = (draft.pull.get(), draft.neutral.normal.get());
        let mut out = self.clone();
        for face in out.faces.iter_mut().filter(|f| walls.contains(&f.key)) {
            let n = face.normal;
            let line = n.cross(up);
            let line = line * (1.0 / line.norm());
            let climb = up - n * n.dot(up);
            let pivot = face.through
                + climb * ((draft.neutral.origin - face.through).dot(up) / climb.dot(up));
            // Turned by φ the normal is n·cos φ + g·sin φ, and its part
            // along the pull is r·cos(φ − base).
            let g = line.cross(n);
            let (c, s) = (n.dot(pull), g.dot(pull));
            let base = s.atan2(c);
            let off = (draft.angle.get().sin() / c.hypot(s)).acos();
            let wrap = |x: f64| x.sin().atan2(x.cos());
            let (one, two) = (wrap(base + off), wrap(base - off));
            let phi = if one.abs() < two.abs() { one } else { two };
            face.normal = n * phi.cos() + g * phi.sin();
            face.through = pivot;
        }
        for (v, at) in &mut out.at {
            let around: Vec<&Flat> = out
                .faces
                .iter()
                .filter(|f| f.loops.iter().flatten().any(|w| w == v))
                .collect();
            if !around.iter().any(|f| walls.contains(&f.key)) {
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
        }
        out
    }

    /// Two sides of one face that cross, neither at an end.
    fn sides_cross(&self) -> bool {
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
    fn a_hole_is_outside(&self) -> bool {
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
    fn a_side_runs_through(&self) -> bool {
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
    fn winds(&self, x: Point3<f64>, ray: Vec3<f64>) -> i32 {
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
    fn wrong(&self, rng: &mut Rng, points: usize) -> Option<String> {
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
fn star(rng: &mut Rng, centre: (f64, f64), radius: (f64, f64)) -> Outline {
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

fn rect(x: (f64, f64), y: (f64, f64)) -> Outline {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

fn slab(outline: &[(f64, f64)], z: (f64, f64)) -> Body<f64> {
    let ring = profile::test_support::bulge_loop(corners::<f64>(outline));
    extruded(sketch_at(z.0), vec![ring], z.1 - z.0, tol())
}

/// `outline` in the plane of `x` and `z`, four long over `y`.
fn on_its_side(outline: &[(f64, f64)]) -> Body<f64> {
    let ring = profile::test_support::bulge_loop(corners::<f64>(outline));
    let origin = Point3::new(0.0, 2.0, 0.0);
    let sketch = sketch_from_axes(origin, Vec3::unit_x(), Vec3::unit_z(), tol());
    extruded(sketch, vec![ring], 4.0, tol())
}

/// `body` finished, where it is at rest.
fn at_rest(body: Body<f64>) -> Option<Done> {
    topo::finish(topo::Built::of(body), tol()).ok()
}

/// A prism with up to three features, or `None` where the draw makes no
/// part.
fn part(rng: &mut Rng) -> Option<Done> {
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

/// A draft, and some of the walls its neutral plane crosses.
fn asked(rng: &mut Rng, part: &Polyhedron) -> (Vec<FaceKey>, Draft<f64>) {
    let unit = |v: Vec3<f64>| {
        UnitVec3::new(
            v,
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol()).unwrap(),
        )
        .unwrap()
    };
    let mut tilted = || {
        if rng.below(2) == 0 {
            UnitVec3::exact_z()
        } else {
            unit(Vec3::new(rng.range(-0.4, 0.4), rng.range(-0.4, 0.4), 1.0))
        }
    };
    let (pull, normal) = (tilted(), tilted());
    let neutral = NeutralPlane {
        origin: Point3::new(0.0, 0.0, rng.range(0.0, 2.0)),
        normal,
    };
    let steepest = [3.0, 15.0, 45.0, 85.0][rng.below(4)];
    let angle = rng.range(-steepest, steepest).to_radians();
    let crossed = |face: &&Flat| {
        let heights = || {
            let of = |v: &VertexKey| (part.at[v] - neutral.origin).dot(normal.get());
            face.loops.iter().flatten().map(of)
        };
        face.normal.z.abs() < 0.95 && heights().any(|h| h > 1e-3) && heights().any(|h| h < -1e-3)
    };
    let mut walls: Vec<FaceKey> = part.faces.iter().filter(crossed).map(|f| f.key).collect();
    match rng.below(3) {
        0 => {}
        1 if !walls.is_empty() => walls = vec![walls[rng.below(walls.len())]],
        _ => walls.retain(|_| rng.below(2) == 0),
    }
    let draft = Draft {
        pull,
        neutral,
        angle: Angle::radians(angle),
    };
    (walls, draft)
}

/// **No draft that is served is wrong.** Draws until the sweep's count of
/// drafts has been served, so a run that served none fails.
#[test]
fn a_served_draft_is_the_oracles() {
    let mut rng = start("draft_fuzz");
    let wanted = scaled(12);
    let (mut served, mut parts) = (0, 0);
    while served < wanted {
        parts += 1;
        assert!(
            parts <= 40 * wanted,
            "{served} drafts served of {parts} parts; {}",
            replay()
        );
        let Some(operand) = part(&mut rng) else {
            continue;
        };
        let before = Polyhedron::of(&operand);
        if let Some(fault) = before.wrong(&mut rng, 200) {
            panic!("part {parts} before any draft: {fault}; {}", replay());
        }
        for turn in 0..4 {
            let (walls, draft) = asked(&mut rng, &before);
            if walls.is_empty() {
                continue;
            }
            let Ok(out) = draft_faces(&operand, &walls, draft, tol()) else {
                continue;
            };
            served += 1;
            let what = || format!("part {parts}, draft {turn} of {walls:?} by {draft:?}");
            let after = Polyhedron::of(&out.body);
            let want = before.drafted(&walls, &draft);
            for (v, at) in &after.at {
                let off = (*at - want.at[v]).norm();
                assert!(
                    off < 1e-6,
                    "{}: {v} is {off} from the oracle's; {}",
                    what(),
                    replay()
                );
            }
            if let Some(fault) = after.wrong(&mut rng, 1500) {
                panic!("{}: {fault}; {}", what(), replay());
            }
        }
    }
    println!(
        "[fuzz] draft_fuzz: {served} served of {parts} parts at effort {}",
        effort()
    );
}

/// The oracle finds each of the faults it looks for, in bodies drafted by
/// it past what the door serves.
#[test]
fn the_oracle_finds_a_wrong_body() {
    let mut rng = Rng::from_seed(1);
    let level = |angle: f64| Draft {
        pull: UnitVec3::exact_z(),
        neutral: NeutralPlane {
            origin: Point3::origin(),
            normal: UnitVec3::exact_z(),
        },
        angle: Angle::radians(angle),
    };
    let block = || slab(&rect((0.0, 4.0), (0.0, 3.0)), (0.0, 2.0));
    let join = |a: Body<f64>, b: Body<f64>| {
        let (a, b) = (
            finished("the block", a, tol()),
            finished("the post", b, tol()),
        );
        let out = topo::union(&a, &b, tol()).unwrap();
        let body: &Body<f64> = &out.body().unwrap().body;
        body.clone()
    };
    let right = |body: &Polyhedron| {
        let wall = body
            .faces
            .iter()
            .find(|f| f.normal.x > 0.99 && (f.through.x - 4.0).abs() < 1e-9);
        vec![wall.unwrap().key]
    };
    // A post whose corner edge stands 0.05 out of the wall.
    let post = [(4.05, 1.5), (3.5, 2.05), (2.95, 1.5), (3.5, 0.95)];
    let post = Polyhedron::of(&join(block(), slab(&post, (1.0, 3.0))));
    let crossed = post.drafted(&right(&post), &level(-0.035));
    assert!(crossed.sides_cross());
    assert_eq!(
        post.drafted(&right(&post), &level(-0.017))
            .wrong(&mut rng, 1500),
        None
    );
    // A pocket [3.8, 3.9] at the top, which the wall passes whole.
    let cut = topo::subtract(
        &finished("the block", block(), tol()),
        &finished(
            "the pocket",
            slab(&rect((3.8, 3.9), (1.0, 2.0)), (1.9, 3.0)),
            tol(),
        ),
        tol(),
    )
    .unwrap();
    let cut: &Body<f64> = &cut.body().unwrap().body;
    let cut = Polyhedron::of(cut);
    let passed = cut.drafted(&right(&cut), &level(0.2));
    assert!(passed.a_hole_is_outside() && !passed.sides_cross());
    // A block 0.1 off the wall, and one that the wall takes in whole.
    let near = Polyhedron::of(&join(
        block(),
        slab(&rect((4.1, 5.0), (1.0, 2.0)), (0.0, 2.0)),
    ));
    assert!(
        near.drafted(&right(&near), &level(-0.1))
            .a_side_runs_through()
    );
    let small = Polyhedron::of(&join(
        block(),
        slab(&rect((4.1, 4.2), (1.0, 2.0)), (1.4, 1.8)),
    ));
    let taken_in = small.drafted(&right(&small), &level(-(0.5_f64.atan())));
    assert!(!taken_in.sides_cross() && !taken_in.a_side_runs_through());
    let fault = taken_in.wrong(&mut rng, 1500).expect("a block in a block");
    assert!(fault.contains("winds 2 times"), "{fault}");
}
