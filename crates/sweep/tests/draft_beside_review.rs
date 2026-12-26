//! Review probes for PR 11330: a draft of one solid beside others, against
//! oracles that the draft's own reading does not share.
//!
//! The oracle of the random rows is sampled: points drawn inside a
//! neighbour, which it holds by construction, and asked of the drafted part
//! alone and of the part before the draft. A point in the part now and out
//! of it before is added material that the neighbour holds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Angle, Band, Point2, Point3, Tol, UnitVec3, Vec3};
use sweep::test_support::{corners, extruded, sketch_at};
use test_utils::fuzz::{Rng, replay, scaled, start};
use topo::{
    Assembled, Body, Draft, Drafted, FaceKey, FinishedBody, NeutralPlane, SolidContainment,
    SolidKey, draft_faces,
};

#[allow(unused_imports)]
use crate::common::beside::{Said, said};

fn tol() -> Tol {
    Tol::witness()
}

type Done<T = f64> = <T as topo::AtRestPolicy>::Finished;

pub trait Lane: topo::props::CertifiedPolicy + geom_core::CertifiedBounds {}
impl Lane for f64 {}
impl Lane for geom_core::Interval {}
type V = [f64; 3];

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: V) -> V {
    let l = dot(a, a).sqrt();
    a.map(|x| x / l)
}

/// A rotation about `axis` through the origin by `angle`, then a shift.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub axis: V,
    pub angle: f64,
    pub shift: V,
}

impl Motion {
    pub const NONE: Self = Self {
        axis: [0.0, 0.0, 1.0],
        angle: 0.0,
        shift: [0.0; 3],
    };

    pub fn dir(&self, v: V) -> V {
        let k = unit(self.axis);
        let (s, c) = self.angle.sin_cos();
        let kxv = cross(k, v);
        let kv = dot(k, v);
        core::array::from_fn(|i| v[i] * c + kxv[i] * s + k[i] * kv * (1.0 - c))
    }

    pub fn point(&self, p: V) -> V {
        let r = self.dir(p);
        core::array::from_fn(|i| r[i] + self.shift[i])
    }

    pub fn body(&self, body: &Body<f64>) -> Body<f64> {
        let mut out = body.clone();
        if self.angle != 0.0 {
            let k = unit(self.axis);
            let turn = geom_core::test_support::rigid(
                &Affine3::rotation_about_axis(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(k[0], k[1], k[2]),
                    self.angle,
                ),
                tol(),
            );
            out = topo::transform_rigid(&out, &turn).unwrap();
        }
        if self.shift != [0.0; 3] {
            let [x, y, z] = self.shift;
            let shift = geom_core::RigidMotion::translation(Vec3::new(x, y, z)).unwrap();
            out = topo::transform_rigid(&out, &shift).unwrap();
        }
        out
    }
}

pub fn prism<T: Lane>(outline: &[(f64, f64)], z: (f64, f64)) -> Body<T> {
    let ring: Vec<(Point2<T>, T)> = corners(outline);
    extruded(
        sketch_at(T::from_f64(z.0)),
        vec![profile::test_support::bulge_loop(ring)],
        T::from_f64(z.1 - z.0),
        tol(),
    )
}

pub fn boxed<T: Lane>(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<T> {
    prism(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], z)
}

pub fn beside<T: Lane>(parts: &[Body<T>]) -> topo::Censused<T> {
    let mut all = parts[0].clone();
    for part in &parts[1..] {
        topo::graft_disjoint(&mut all, part).unwrap();
    }
    topo::finish_assembled(Assembled::of_solids(all), tol()).unwrap()
}

/// The plane faces of `body` whose outward normal is `n` through `at`.
pub fn facing<T: Lane>(body: &Body<T>, n: V, at: V) -> Vec<FaceKey> {
    use geom_core::test_support::RawEnds as _;
    let mid = |x: T| 0.5 * (x.lo() + x.hi());
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            topo::face_normal::face_plane(body, f).is_some_and(|p| {
                let o = [mid(p.origin.x), mid(p.origin.y), mid(p.origin.z)];
                let nn = [mid(p.normal.x), mid(p.normal.y), mid(p.normal.z)];
                let off = dot([at[0] - o[0], at[1] - o[1], at[2] - o[2]], nn);
                (0..3).all(|k| (nn[k] - n[k]).abs() < 1e-6) && off.abs() < 1e-6
            })
        })
        .collect()
}

pub fn draft_of<T: Lane>(pull: V, origin: V, normal: V, angle: f64) -> Draft<T> {
    let v = |a: V| Vec3::new(T::from_f64(a[0]), T::from_f64(a[1]), T::from_f64(a[2]));
    Draft {
        pull: UnitVec3::chord(v(pull)).0,
        neutral: NeutralPlane {
            origin: Point3::new(T::from_f64(origin[0]), T::from_f64(origin[1]), T::from_f64(origin[2])),
            normal: UnitVec3::chord(v(normal)).0,
        },
        angle: Angle::radians(T::from_f64(angle)),
    }
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// How `at` stands to the solid of `body` that holds `within` strictly.
pub fn solid_at(body: &Body<f64>, within: V) -> SolidKey {
    let x = Point3::new(within[0], within[1], within[2]);
    let found: Vec<SolidKey> = body
        .solids()
        .map(|(s, _)| s)
        .filter(|&s| {
            topo::point_in_solid_of(body, s, x, band(), tol()).ok() == Some(SolidContainment::In)
        })
        .collect();
    assert!(!found.is_empty(), "no solid holds {within:?}");
    found[0]
}

pub fn stands(body: &Body<f64>, solid: SolidKey, at: V) -> Option<SolidContainment> {
    let x = Point3::new(at[0], at[1], at[2]);
    topo::point_in_solid_of(body, solid, x, band(), tol()).ok()
}

/// An oriented box: a centre, three unit axes, three half sizes.
#[derive(Clone, Copy, Debug)]
pub struct Brick {
    pub centre: V,
    pub half: V,
    pub motion: Motion,
}

impl Brick {
    pub fn body(&self) -> Body<f64> {
        let [a, b, c] = self.half;
        let plain = boxed((-a, a), (-b, b), (-c, c));
        let turned = Motion {
            shift: [0.0; 3],
            ..self.motion
        }
        .body(&plain);
        Motion {
            angle: 0.0,
            axis: [0.0, 0.0, 1.0],
            shift: self.centre,
        }
        .body(&turned)
    }

    /// Whether it holds `x` strictly, by `margin` of its half sizes.
    pub fn holds(&self, x: V, margin: f64) -> bool {
        let back = Motion {
            angle: -self.motion.angle,
            shift: [0.0; 3],
            ..self.motion
        };
        let local = back.dir(core::array::from_fn(|k| x[k] - self.centre[k]));
        (0..3).all(|k| local[k].abs() < self.half[k] * margin)
    }

    /// A point of it, `s` in `[-1, 1]³` of its half sizes.
    pub fn at(&self, s: V) -> V {
        let local = core::array::from_fn(|k| s[k] * self.half[k]);
        let r = Motion {
            shift: [0.0; 3],
            ..self.motion
        }
        .dir(local);
        core::array::from_fn(|k| r[k] + self.centre[k])
    }
}

/// What one request says of one neighbour.
fn said_of<T: Lane>(out: &Drafted<T>, neighbour: SolidKey) -> (usize, usize) {
    let body: &Body<T> = &out.body;
    let count = |pairs: &[topo::AddedPair]| {
        pairs
            .iter()
            .filter(|p| body.solid_of_face(p.reached) == Some(neighbour))
            .count()
    };
    (count(&out.made.overlaps), count(&out.made.undecided))
}

/// The drafted part of a random scene: an outline, its height, a point
/// strictly inside it, and the walls as `(normal, point)` in its own frame.
struct Part {
    outline: Vec<(f64, f64)>,
    tall: f64,
    inside: V,
}

impl Part {
    fn draw(rng: &mut Rng) -> Self {
        let (w, d, tall) = (rng.range(2.0, 5.0), rng.range(2.0, 4.0), rng.range(1.0, 3.0));
        if rng.below(2) == 0 {
            Self {
                outline: vec![(0.0, 0.0), (w, 0.0), (w, d), (0.0, d)],
                tall,
                inside: [0.3, 0.3, tall / 2.0],
            }
        } else {
            // An L, its notch at the far corner.
            let (nx, ny) = (rng.range(0.3, 0.7) * w, rng.range(0.3, 0.7) * d);
            Self {
                outline: vec![(0.0, 0.0), (w, 0.0), (w, ny), (nx, ny), (nx, d), (0.0, d)],
                tall,
                inside: [0.2, 0.2, tall / 2.0],
            }
        }
    }

    fn walls(&self) -> Vec<(V, V)> {
        let n = self.outline.len();
        (0..n)
            .map(|i| {
                let (a, b) = (self.outline[i], self.outline[(i + 1) % n]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let long = dx.hypot(dy);
                ([dy / long, -dx / long, 0.0], [a.0, a.1, 0.0])
            })
            .collect()
    }
}

/// **A random draft beside flat neighbours, the scene turned and moved
/// whole, the pull and the neutral plane inclined**: it drafts where the
/// part drafts alone, builds the same volume, and says of each neighbour
/// what the sampled oracle sees.
#[test]
fn a_random_inclined_draft_beside_bricks_says_what_sampling_sees() {
    let mut rng = start("draft_beside_review");
    let mut look = start("draft_beside_review/look");
    let only: Option<usize> = std::env::var("REV_DRAW").ok().map(|d| d.parse().unwrap());
    let wanted = scaled(40);
    let (mut served, mut drawn) = (0, 0);
    let (mut overlapping, mut clear, mut refused_alone) = (0, 0, 0);
    let mut unjudged = 0;
    let mut faults: Vec<String> = Vec::new();
    while served < wanted {
        drawn += 1;
        assert!(drawn <= 30 * wanted, "{served} served; {}", replay());
        let part = Part::draw(&mut rng);
        let scene = if rng.below(4) == 0 {
            Motion::NONE
        } else {
            let far = [0.0, 3.0, 900.0][rng.below(3)];
            Motion {
                axis: [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(0.2, 1.0)],
                angle: rng.range(-3.0, 3.0),
                shift: [far, -far * 0.5, far * 0.25],
            }
        };
        let walls = part.walls();
        let picked: Vec<usize> = (0..walls.len()).filter(|_| rng.below(3) == 0).collect();
        if picked.is_empty() {
            continue;
        }
        let tilt = if rng.below(2) == 0 { 0.0 } else { 0.3 };
        let pull = [rng.range(-tilt, tilt), rng.range(-tilt, tilt), 1.0];
        let normal = [rng.range(-tilt, tilt), rng.range(-tilt, tilt), 1.0];
        let z0 = rng.range(0.0, part.tall);
        let angle = rng.range(-0.4, 0.4);
        let draft = || {
            draft_of(
                scene.dir(pull),
                scene.point([1.0, 1.0, z0]),
                scene.dir(normal),
                angle,
            )
        };
        // The neighbours: bricks about a picked wall, some thin.
        let count = 1 + rng.below(3);
        let bricks: Vec<Brick> = (0..count)
            .map(|_| {
                let (n, a) = walls[picked[rng.below(picked.len())]];
                let i = walls.iter().position(|w| w.1 == a).unwrap();
                let b = part.outline[(i + 1) % part.outline.len()];
                let s = rng.unit();
                let on = [a[0] + (b.0 - a[0]) * s, a[1] + (b.1 - a[1]) * s, rng.range(0.0, part.tall)];
                let off = rng.range(-0.1, 0.6);
                let centre: V = core::array::from_fn(|k| on[k] + n[k] * off);
                let mut half = [0; 3].map(|_| rng.log_uniform(0.02, 0.8));
                if rng.below(3) == 0 {
                    half[rng.below(3)] = rng.log_uniform(1e-5, 1e-2);
                }
                let motion = if rng.below(3) == 0 {
                    Motion::NONE
                } else {
                    Motion {
                        axis: [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)],
                        angle: rng.range(-1.5, 1.5),
                        shift: [0.0; 3],
                    }
                };
                // In the scene's frame.
                let turned = Brick { centre, half, motion };
                turned
            })
            .collect();
        let p = scene.body(&prism(&part.outline, (0.0, part.tall)));
        let qs: Vec<Body<f64>> = bricks.iter().map(|b| scene.body(&b.body())).collect();
        let what = || {
            format!(
                "draw {drawn}: {:?} tall {} walls {picked:?} pull {pull:?} normal {normal:?} z0 {z0} \
                 angle {angle} scene {scene:?} bricks {bricks:?}; {}",
                part.outline,
                part.tall,
                replay()
            )
        };
        let pick = |body: &Body<f64>| -> Vec<FaceKey> {
            picked
                .iter()
                .map(|&i| facing(body, scene.dir(walls[i].0), scene.point(walls[i].1))[0])
                .collect()
        };
        if only.is_some_and(|d| d < drawn) {
            break;
        }
        if only.is_some_and(|d| d != drawn) {
            continue;
        }
        let alone = beside(&[p.clone()]).body;
        let pick_alone = pick(&alone);
        let mine = draft_faces(&alone, &pick_alone, draft(), tol());
        let mut parts = vec![p.clone()];
        parts.extend(qs.iter().cloned());
        let together = beside(&parts);
        let walls_together = pick(&together.body);
        let both = draft_faces(&together.body, &walls_together, draft(), tol());
        let (mine, both) = match (mine, both) {
            (Err(_), Err(_)) => {
                refused_alone += 1;
                continue;
            }
            (Ok(_), Err(e)) => {
                faults.push(format!("REFUSES-TOGETHER {e:?}: {}", what()));
                served += 1;
                continue;
            }
            (Err(e), Ok(_)) => {
                faults.push(format!("REFUSES-ALONE-ONLY {e:?}: {}", what()));
                served += 1;
                continue;
            }
            (Ok(mine), Ok(both)) => (mine, both),
        };
        served += 1;
        let (one, was): (&Body<f64>, &Body<f64>) = (&mine.body, &alone);
        let (now_solid, was_solid) = (
            one.solids().next().unwrap().0,
            was.solids().next().unwrap().0,
        );
        let whole: &Body<f64> = &both.body;
        // The same material, solid by solid.
        let mut apart_parts = vec![one.clone()];
        apart_parts.extend(qs.iter().cloned());
        let apart = beside(&apart_parts);
        let vol = |b: &Done| {
            topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
                .unwrap()
                .enclosure
                .volume
        };
        let (va, vb) = (vol(&both.body), vol(&apart.body));
        if (va - vb).abs() > 1e-9 * (1.0 + va.abs()) {
            faults.push(format!("VOLUME {va} against {vb}: {}", what()));
        }
        let (ra, rb) = (
            FinishedBody::records(&both.body).len(),
            FinishedBody::records(&apart.body).len(),
        );
        if ra != rb {
            faults.push(format!("RECORDS {ra} against {rb}: {}", what()));
        }
        if let Ok(at) = std::env::var("REV_AT") {
            let v: Vec<f64> = at.split(',').map(|x| x.parse().unwrap()).collect();
            let at = [v[0], v[1], v[2]];
            println!("at {at:?}: now {:?} was {:?}", stands(one, now_solid, at), stands(was, was_solid, at));
            for (s, _) in whole.solids() {
                println!("   whole {s:?}: {:?}", stands(whole, s, at));
            }
            let tb: &Body<f64> = &together.body;
            for (s, _) in tb.solids() {
                println!("   operand {s:?}: {:?}", stands(tb, s, at));
            }
            let back = Motion { angle: -scene.angle, shift: [0.0; 3], ..scene };
            let local = back.dir(core::array::from_fn(|k| at[k] - scene.shift[k]));
            println!("   in the part's frame {local:?}; bricks hold {:?}", bricks.iter().map(|b| b.holds(local, 1.0)).collect::<Vec<_>>());
        }
        let total = both.made.overlaps.len() + both.made.undecided.len();
        let mut seen = 0;
        for (brick, q) in bricks.iter().zip(&qs) {
            let _ = q;
            let centre = scene.point(brick.at([0.0; 3]));
            // A brick may stand in another: take the solids that hold its
            // centre and are not the part's.
            let x = Point3::new(centre[0], centre[1], centre[2]);
            let part_solid = whole.solid_of_face(walls_together[0]).unwrap();
            let holders: Vec<SolidKey> = whole
                .solids()
                .map(|(s, _)| s)
                .filter(|&s| s != part_solid)
                .filter(|&s| {
                    topo::point_in_solid_of(whole, s, x, band(), tol()).ok()
                        == Some(SolidContainment::In)
                })
                .collect();
            if holders.len() != 1 {
                continue;
            }
            let (over, undecided) = said_of(&both, holders[0]);
            seen += over + undecided;
            if over + undecided > 1 {
                faults.push(format!("TWICE {over} + {undecided}: {}", what()));
            }
            // Sampled: in the brick, in the part now, out of it before; from
            // the brick, and from a band about each picked wall.
            let added = |at: V| {
                stands(one, now_solid, at) == Some(SolidContainment::In)
                    && stands(was, was_solid, at) == Some(SolidContainment::Out)
            };
            let reach = angle.abs().tan() * part.tall * 1.6 + 1e-3;
            let near_wall = |look: &mut Rng| -> V {
                let i = picked[look.below(picked.len())];
                let (nrm, a) = walls[i];
                let b = part.outline[(i + 1) % part.outline.len()];
                let s = look.range(-0.2, 1.2);
                let off = look.range(-reach, reach);
                [
                    a[0] + (b.0 - a[0]) * s + nrm[0] * off,
                    a[1] + (b.1 - a[1]) * s + nrm[1] * off,
                    look.range(-0.3, part.tall + 0.3),
                ]
            };
            // A point of the brick moved along a picked wall's normal to
            // just off that wall's old plane, where the thinnest of what the
            // wall adds lies.
            let by_wall = |look: &mut Rng| -> V {
                let b = brick.at([0; 3].map(|_| look.range(-1.0, 1.0)));
                let (nrm, a) = walls[picked[look.below(picked.len())]];
                let d = dot(core::array::from_fn(|k| b[k] - a[k]), nrm);
                let u = look.unit();
                let off = reach * u * u * u * u * if look.below(2) == 0 { 1.0 } else { -1.0 };
                core::array::from_fn(|k| b[k] - nrm[k] * (d - off))
            };
            // The same just inside a picked wall's plane as the draft left
            // it, read from the part drafted alone, in the scene's frame.
            let turned: Vec<(V, V)> = pick_alone
                .iter()
                .map(|&f| {
                    let p = topo::face_normal::face_plane(one, f).unwrap();
                    ([p.normal.x, p.normal.y, p.normal.z], [p.origin.x, p.origin.y, p.origin.z])
                })
                .collect();
            let by_new_wall = |look: &mut Rng| -> (V, V) {
                let local = brick.at([0; 3].map(|_| look.range(-1.0, 1.0)));
                let b = scene.point(local);
                let (nrm, a) = turned[look.below(turned.len())];
                let d = dot(core::array::from_fn(|k| b[k] - a[k]), nrm);
                let u = look.unit();
                let off = -(1e-7 + reach * u * u * u * u * u * u);
                let at: V = core::array::from_fn(|k| b[k] - nrm[k] * (d - off));
                // Back in the part's frame, for the brick's own reading.
                let back = Motion { angle: -scene.angle, shift: [0.0; 3], ..scene };
                (back.dir(core::array::from_fn(|k| at[k] - scene.shift[k])), at)
            };
            let mut hits = 0;
            let n = 1500;
            for k in 0..n {
                let local = match k % 3 {
                    0 => brick.at([0; 3].map(|_| look.range(-0.98, 0.98))),
                    1 => near_wall(&mut look),
                    _ => by_wall(&mut look),
                };
                if brick.holds(local, 0.98) && added(scene.point(local)) {
                    hits += 1;
                }
            }
            if hits > 0 {
                overlapping += 1;
            } else {
                clear += 1;
            }
            if hits > 0 && over + undecided == 0 {
                faults.push(format!("SILENT {hits} of {n} in {brick:?}: {}", what()));
            }
            if hits >= 15 && over == 0 && undecided > 0 {
                faults.push(format!("UNDECIDED-FLAT {hits} of {n} in {brick:?}: {}", what()));
            }
            if hits == 0 && over > 0 {
                // Look harder before calling it false.
                let mut more = 0;
                for k in 0..60_000 {
                    let (local, at) = match k % 4 {
                        0 => {
                            let local = brick.at([0; 3].map(|_| look.range(-1.0, 1.0)));
                            (local, scene.point(local))
                        }
                        1 => {
                            let local = by_wall(&mut look);
                            (local, scene.point(local))
                        }
                        _ => by_new_wall(&mut look),
                    };
                    if brick.holds(local, 1.0) && added(at) {
                        more += 1;
                    }
                }
                println!("looked harder at draw {drawn}: {more}; said {:?}", both.made);
                if only.is_some() {
                    let mut tally = std::collections::BTreeMap::new();
                    for _ in 0..20_000 {
                        let local = brick.at([0; 3].map(|_| look.range(-1.0, 1.0)));
                        let at = scene.point(local);
                        let key = format!(
                            "now {:?} was {:?} whole {:?}",
                            stands(one, now_solid, at),
                            stands(was, was_solid, at),
                            stands(whole, part_solid, at)
                        );
                        *tally.entry(key).or_insert(0) += 1;
                    }
                    println!("tally in {brick:?}: {tally:#?}");
                    for pair in &both.made.overlaps {
                        for f in [pair.added, pair.reached] {
                            let vs: Vec<_> = whole
                                .face(f)
                                .map(|_| topo::face_normal::face_plane(whole, f).map(|p| (p.origin, p.normal)))
                                .into_iter()
                                .collect();
                            println!("  face {f:?} of {:?}: {vs:?}", whole.solid_of_face(f));
                        }
                    }
                }
                // Sampling does not see a corner that pokes a hair through:
                // the `⊔` of the results does.
                if more == 0 && apart.findings.is_empty() {
                    faults.push(format!("FALSE-OVERLAP in {brick:?}: {}", what()));
                } else if more == 0 {
                    unjudged += 1;
                }
            }
            if hits == 0 && undecided > 0 {
                faults.push(format!("UNDECIDED-CLEAR? in {brick:?}: {}", what()));
            }
        }
        let _ = seen;
        if together.findings.is_empty() && !apart.findings.is_empty() && total + both.made.unread.len() == 0 {
            faults.push(format!("SILENT-BY-THE-⊔ {:?}: {}", apart.findings, what()));
        }
        if apart.findings.is_empty() && total > 0 {
            faults.push(format!("SAID-AND-THE-⊔-CLEAR {:?}: {}", both.made, what()));
        }
    }
    println!(
        "[review] {served} served of {drawn} drawn, {refused_alone} refused alone, \
         {overlapping} bricks overlapping, {clear} clear, {unjudged} said and seen only by the ⊔, {} faults",
        faults.len()
    );
    for fault in &faults {
        println!("FAULT {fault}\n");
    }
    assert!(faults.is_empty(), "{} faults; {}", faults.len(), replay());
}

// ---- Named scenes, each against `draft(p) ⊔ q` built by hand. ----

fn block<T: Lane>() -> Body<T> {
    boxed((0.0, 4.0), (0.0, 3.0), (0.0, 2.0))
}

fn less<T: Lane>(base: Body<T>, tool: Body<T>) -> Body<T> {
    use sweep::test_support::finished;
    let (base, tool) = (finished("base", base, tol()), finished("tool", tool, tol()));
    let out = topo::subtract(&base, &tool, tol()).expect("the fixture's cut succeeds");
    let cut: &Body<T> = &out.body().expect("the cut leaves material").body;
    cut.clone()
}

/// The block's `x = 4` wall leaning out by `out·(z − z0)`.
fn lean<T: Lane>(z0: f64, out: f64) -> Draft<T> {
    draft_of([0.0, 0.0, 1.0], [0.0, 0.0, z0], [0.0, 0.0, 1.0], -out.atan())
}

/// What a scene did.
#[derive(Debug)]
struct Outcome {
    /// For each solid past the first, in order: overlaps and undecided said.
    said: Vec<(usize, usize)>,
    unread: usize,
    records: Vec<String>,
    /// The records of `draft(p) ⊔ q`.
    apart_records: Vec<String>,
    /// The `⊔`'s own findings before and of `draft(p) ⊔ q`.
    findings: (usize, usize),
    backings: Vec<String>,
}

fn pairs<T: Lane>(body: &Done<T>) -> Vec<String> {
    let mut out: Vec<String> = FinishedBody::records(body)
        .cell_pairs()
        .map(|p| format!("{p:?}"))
        .collect();
    out.sort();
    out
}

#[track_caller]
fn scene<T: Lane>(
    what: &str,
    parts: &[Body<T>],
    walls: &dyn Fn(&Body<T>) -> Vec<FaceKey>,
    draft: Draft<T>,
) -> Result<Outcome, String> {
    let alone = beside(&parts[..1]).body;
    let mine = draft_faces(&alone, &walls(&alone), draft, tol());
    let together = beside(parts);
    let picked = walls(&together.body);
    let both = draft_faces(&together.body, &picked, draft, tol());
    let (mine, both): (Drafted<T>, Drafted<T>) = match (mine, both) {
        (Ok(a), Ok(b)) => (a, b),
        (a, b) => {
            let said = format!(
                "{what}: alone {:?}, together {:?}",
                a.as_ref().map(|_| ()).map_err(|e| format!("{e:?}")),
                b.as_ref().map(|_| ()).map_err(|e| format!("{e:?}"))
            );
            println!("{said}");
            return Err(said);
        }
    };
    let one: &Body<T> = &mine.body;
    let mut apart_parts = vec![one.clone()];
    apart_parts.extend(parts[1..].iter().cloned());
    let apart = beside(&apart_parts);
    let whole: &Body<T> = &both.body;
    let solids: Vec<SolidKey> = whole.solids().map(|(s, _)| s).collect();
    let said = solids[1..]
        .iter()
        .map(|&s| said_of(&both, s))
        .collect();
    let out = Outcome {
        said,
        unread: both.made.unread.len(),
        records: pairs::<T>(&both.body),
        apart_records: pairs::<T>(&apart.body),
        findings: (together.findings.len(), apart.findings.len()),
        backings: FinishedBody::records(&both.body)
            .rows()
            .iter()
            .map(|r| format!("{r:?}").chars().take(60).collect())
            .collect(),
    };
    println!(
        "{what}: said {:?} unread {} records {} (apart {}) findings before {} apart {}\n   records {:?}\n   apart   {:?}",
        out.said,
        out.unread,
        out.records.len(),
        out.apart_records.len(),
        out.findings.0,
        out.findings.1,
        out.records,
        out.apart_records
    );
    if !both.made.unread.is_empty() {
        println!("   unread {:?}", both.made.unread);
    }
    Ok(out)
}

fn right<T: Lane>(body: &Body<T>) -> Vec<FaceKey> {
    vec![facing(body, [1.0, 0.0, 0.0], [4.0, 0.0, 0.0])[0]]
}

/// The seat rows: a name, the seated piece, the draft.
fn seat_rows<T: Lane>() -> Vec<(&'static str, Body<T>, Draft<T>)> {
    vec![
        ("on the cap, clear of its edge, wall leans in", boxed((3.0, 3.6), (1.0, 2.0), (2.0, 3.0)), lean(0.0, -0.1)),
        ("on the cap, over its edge, wall leans in", boxed((3.5, 4.5), (1.0, 2.0), (2.0, 3.0)), lean(0.0, -0.1)),
        ("on the cap's rim only, the rim goes", boxed((3.9, 4.5), (1.0, 2.0), (2.0, 3.0)), lean(0.0, -0.1)),
        ("on the cap's rim, the rim comes to its side", boxed((3.8, 4.5), (1.0, 2.0), (2.0, 3.0)), lean(0.0, -0.1)),
        ("past the cap, the cap grows under it", boxed((4.2, 5.0), (1.0, 2.0), (2.0, 3.0)), lean(0.0, 0.25)),
        ("past the cap, the cap grows to its side", boxed((4.5, 5.0), (1.0, 2.0), (2.0, 3.0)), lean(0.0, 0.25)),
        ("on the wall from the pivot up, wall leans in", boxed((4.0, 5.0), (1.0, 2.0), (0.0, 1.0)), lean(0.0, -0.1)),
        ("on the wall from the pivot up, wall leans out", boxed((4.0, 5.0), (1.0, 2.0), (0.0, 1.0)), lean(0.0, 0.1)),
        ("on the wall astride the pivot", boxed((4.0, 5.0), (1.0, 2.0), (0.5, 1.5)), lean(1.0, 0.1)),
        ("an edge on the wall, pivot at its middle", prism(&[(4.0, 1.5), (5.0, 1.0), (5.0, 2.0)], (0.5, 1.5)), lean(1.0, -0.1)),
        ("an edge on the wall, pivot at its foot, away", prism(&[(4.0, 1.5), (5.0, 1.0), (5.0, 2.0)], (0.5, 1.5)), lean(0.5, -0.1)),
        ("an edge on the wall, pivot at its top, into it", prism(&[(4.0, 1.5), (5.0, 1.0), (5.0, 2.0)], (0.5, 1.5)), lean(1.5, -0.1)),
        ("on the wall x = 0, which the draft leaves", boxed((-1.0, 0.0), (1.0, 2.0), (0.5, 1.5)), lean(0.0, -0.1)),
        ("on a side wall the draft re-trims", boxed((0.5, 1.5), (-1.0, 0.0), (0.5, 1.5)), lean(0.0, -0.1)),
        ("on a side wall the draft re-trims, at the moving end", boxed((3.5, 4.5), (-1.0, 0.0), (0.5, 1.5)), lean(0.0, -0.1)),
        ("on a side wall, the end grows under it", boxed((4.05, 4.5), (-1.0, 0.0), (1.0, 1.9)), lean(0.0, 0.25)),
    ]
}

/// What the seat rows say at one scalar, and what is at fault in them.
fn seats_at<T: Lane>(lane: &str, faults: &mut Vec<String>) -> Vec<Option<(Vec<(usize, usize)>, usize, usize)>> {
    let mut all = Vec::new();
    for (what, q, draft) in seat_rows::<T>() {
        let what = format!("{what}, at {lane}");
        match scene(&what, &[block(), q], &right, draft) {
            Err(e) => {
                faults.push(e);
                all.push(None);
            }
            Ok(out) => {
                if out.records != out.apart_records {
                    faults.push(format!("{what}: records {:?} against {:?}", out.records, out.apart_records));
                }
                let new = out.findings.1.saturating_sub(out.findings.0);
                let said = out.said[0].0 + out.said[0].1 + out.unread;
                if (new > 0) != (said > 0) {
                    faults.push(format!("{what}: the results' ⊔ finds {new} more, the draft said {said}: {out:?}"));
                }
                all.push(Some((out.said.clone(), out.unread, out.records.len())));
            }
        }
    }
    all
}

/// **Seats on what the draft changes**, each against the `⊔` of the drafted
/// block and the piece as they end, the same cells recorded, at both scalars.
#[test]
fn seats_follow_the_draft_as_the_assembly_of_the_results_has_them() {
    let mut faults = Vec::new();
    let plain = seats_at::<f64>("f64", &mut faults);
    let enclosed = seats_at::<geom_core::Interval>("Interval", &mut faults);
    if plain != enclosed {
        faults.push(format!("the scalars differ: {plain:?} against {enclosed:?}"));
    }
    for f in &faults {
        println!("FAULT {f}");
    }
    assert!(faults.is_empty(), "{} faults", faults.len());
}

/// **The same request answers alike with an unrelated record in the body.**
#[test]
fn an_unrelated_record_changes_no_answer() {
    let q = || boxed::<f64>((4.0, 5.0), (1.0, 2.0), (0.5, 1.5));
    let far = || boxed::<f64>((10.0, 11.0), (0.0, 1.0), (0.0, 1.0));
    let on_far = || boxed::<f64>((10.0, 11.0), (0.0, 1.0), (1.0, 2.0));
    for out_by in [-0.1, 0.1] {
        let a = scene("seat alone", &[block(), q()], &right, lean(0.0, out_by)).unwrap();
        let b = scene("seat and a far pair", &[block(), q(), far(), on_far()], &right, lean(0.0, out_by)).unwrap();
        assert_eq!(a.said[0], b.said[0]);
        assert_eq!(a.unread, b.unread);
        assert_eq!(a.records.len() + 1, b.records.len(), "the far pair's record is one more");
        assert_eq!(b.records.len(), b.apart_records.len());
        assert_eq!(b.said[1], (0, 0));
        assert_eq!(b.said[2], (0, 0));
    }
}

/// **Nesting**: a piece in the drafted part's cavity, whose wall leans to it.
#[test]
fn a_piece_in_a_cavity_whose_wall_is_drafted() {
    let hollow = less(boxed((0.0, 6.0), (0.0, 6.0), (0.0, 6.0)), boxed((2.0, 4.0), (2.0, 4.0), (2.0, 4.0)));
    let wall = |body: &Body<f64>| vec![facing(body, [-1.0, 0.0, 0.0], [4.0, 0.0, 0.0])[0]];
    let mut faults = Vec::new();
    for (q, name) in [
        (boxed((3.5, 3.9), (2.8, 3.2), (2.5, 3.5)), "near the wall"),
        (boxed((2.2, 2.6), (2.8, 3.2), (2.5, 3.5)), "far from the wall"),
        (boxed((3.5, 4.0), (2.8, 3.2), (2.5, 3.5)), "seated on the wall"),
    ] {
        for angle in [0.2, -0.2] {
            let draft = draft_of([0.0, 0.0, 1.0], [0.0, 0.0, 2.0], [0.0, 0.0, 1.0], angle);
            let what = format!("cavity, {name}, {angle}");
            match scene(&what, &[hollow.clone(), q.clone()], &wall, draft) {
                Err(e) => faults.push(e),
                Ok(out) => {
                    let new = out.findings.1.saturating_sub(out.findings.0);
                    let said = out.said[0].0 + out.said[0].1 + out.unread;
                    if (new > 0) != (said > 0) || out.records.len() != out.apart_records.len() {
                        faults.push(format!("{what}: {out:?}"));
                    }
                }
            }
        }
    }
    for f in &faults {
        println!("FAULT {f}");
    }
    assert!(faults.is_empty(), "{} faults", faults.len());
}

/// **A corner of three drafted walls**, the pull along the block's diagonal:
/// small pieces just past the corner, against sampling.
#[test]
fn a_corner_of_three_drafted_walls() {
    let three = |body: &Body<f64>| {
        vec![
            facing(body, [1.0, 0.0, 0.0], [4.0, 0.0, 0.0])[0],
            facing(body, [0.0, 1.0, 0.0], [0.0, 3.0, 0.0])[0],
            facing(body, [0.0, 0.0, 1.0], [0.0, 0.0, 2.0])[0],
        ]
    };
    let mut look = start("three_walls");
    let mut faults = Vec::new();
    let mut served = 0;
    for angle in [-0.5, -0.4, -0.3, 0.3] {
        for origin in [[2.0, 1.5, 1.0], [0.0, 0.0, 0.0], [3.5, 2.5, 1.5]] {
            let draft = draft_of([1.0, 1.0, 1.0], origin, [1.0, 1.0, 1.0], angle);
            let alone = beside::<f64>(&[block()]).body;
            let Ok(mine) = draft_faces(&alone, &three(&alone), draft, tol()) else {
                println!("three walls by {angle} about {origin:?} refuse alone");
                continue;
            };
            let one: &Body<f64> = &mine.body;
            let now = one.solids().next().unwrap().0;
            let was: &Body<f64> = &alone;
            let was_solid = was.solids().next().unwrap().0;
            for (lo, size) in [(0.02, 0.08), (0.1, 0.05), (0.3, 0.1), (0.05, 1e-3), (-0.05, 0.3), (0.6, 0.2)] {
                let brick = Brick {
                    centre: [4.0 + lo + size / 2.0, 3.0 + lo + size / 2.0, 2.0 + lo + size / 2.0],
                    half: [size / 2.0; 3],
                    motion: Motion::NONE,
                };
                let together = beside(&[block(), brick.body()]);
                let both = match draft_faces(&together.body, &three(&together.body), draft, tol()) {
                    Ok(both) => both,
                    Err(e) => {
                        faults.push(format!("refuses together by {angle} about {origin:?}, {brick:?}: {e:?}"));
                        continue;
                    }
                };
                served += 1;
                let whole: &Body<f64> = &both.body;
                let other = whole.solids().nth(1).unwrap().0;
                let (over, undecided) = said_of(&both, other);
                let hits = (0..4000)
                    .filter(|_| {
                        let at = brick.at([0; 3].map(|_| look.range(-0.99, 0.99)));
                        stands(one, now, at) == Some(SolidContainment::In)
                            && stands(was, was_solid, at) == Some(SolidContainment::Out)
                    })
                    .count();
                println!("three walls by {angle} about {origin:?} at {lo} size {size}: hits {hits}, said ({over}, {undecided})");
                if (hits > 0) != (over > 0) || undecided > 0 {
                    faults.push(format!("by {angle} about {origin:?}, {brick:?}: hits {hits}, said ({over}, {undecided})"));
                }
            }
        }
    }
    for f in &faults {
        println!("FAULT {f}");
    }
    assert!(served > 0);
    assert!(faults.is_empty(), "{} faults", faults.len());
}

/// **Two pieces drafted into each other in one request**: how often the one
/// overlap is said.
#[test]
fn two_pieces_drafted_into_each_other_say_the_overlap_how_often() {
    let other = boxed::<f64>((5.0, 8.0), (1.0, 2.0), (0.0, 2.0));
    let operand = beside::<f64>(&[block(), other]).body;
    let mine = facing(&operand, [1.0, 0.0, 0.0], [4.0, 0.0, 0.0])[0];
    let theirs = facing(&operand, [-1.0, 0.0, 0.0], [5.0, 0.0, 0.0])[0];
    for (walls, out_by) in [(vec![mine, theirs], 0.4), (vec![mine], 0.8), (vec![theirs], 0.8)] {
        let out = draft_faces(&operand, &walls, lean(0.0, out_by), tol()).unwrap();
        println!("{walls:?} by {out_by}: overlaps {:?} undecided {:?}", out.made.overlaps, out.made.undecided);
        let apart = {
            let body: &Body<f64> = &out.body;
            let _ = body;
        };
        let _ = apart;
    }
}

/// **An overlap the operand held that the draft makes larger, or smaller.**
#[test]
fn an_old_overlap_made_larger_or_smaller() {
    // Through the wall: in the block from x = 3, out to x = 5.
    let through = || boxed::<f64>((3.0, 5.0), (1.0, 2.0), (0.5, 1.5));
    // Whole inside the block, near the wall.
    let within = || boxed::<f64>((3.0, 3.9), (1.0, 2.0), (0.5, 1.5));
    for (what, q) in [("through the wall", through()), ("within the block", within())] {
        for out_by in [0.3, -0.3] {
            let out = scene(&format!("{what} by {out_by}"), &[block(), q.clone()], &right, lean(0.0, out_by)).unwrap();
            println!("   -> {out:?}");
        }
    }
}

/// A many-sided prism about the origin.
fn many_sided(n: usize, r: f64, z: (f64, f64)) -> (Vec<(f64, f64)>, Body<f64>) {
    let ring: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let a = (i as f64 + 0.37) / n as f64 * core::f64::consts::TAU;
            (r * a.cos(), r * a.sin())
        })
        .collect();
    let body = prism(&ring, z);
    (ring, body)
}

/// **A part of many walls, all drafted, in a housing whose cavity holds it**
/// and beside a slab that it leans into: what is said, and what it costs.
#[test]
fn a_many_walled_part_in_a_housing() {
    let mut faults = Vec::new();
    for n in [6usize, 12, 24, 48] {
        let (ring, part) = many_sided(n, 1.0, (0.0, 2.0));
        let all_walls = |body: &Body<f64>| -> Vec<FaceKey> {
            (0..n)
                .map(|i| {
                    let (a, b) = (ring[i], ring[(i + 1) % n]);
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let long = dx.hypot(dy);
                    facing(body, [dy / long, -dx / long, 0.0], [a.0, a.1, 0.0])[0]
                })
                .collect()
        };
        let housing = less(
            boxed((-3.0, 3.0), (-3.0, 3.0), (-1.0, 3.0)),
            boxed((-2.0, 2.0), (-2.0, 2.0), (-0.5, 2.5)),
        );
        // A slab the leaning walls run into near the top, on one side.
        let slab = boxed((1.05, 2.0), (-0.5, 0.5), (1.5, 2.5));
        // One just clear of them.
        let clear = boxed((1.45, 2.0), (-0.5, 0.5), (0.2, 1.0));
        for (what, q, want) in [("a housing", housing, (0, 0)), ("a slab it reaches", slab, (1, 0)), ("a slab clear of it", clear, (0, 0))] {
            let alone = beside(&[part.clone()]).body;
            let t = std::time::Instant::now();
            let mine = draft_faces(&alone, &all_walls(&alone), lean::<f64>(0.0, 0.2), tol());
            let t_alone = t.elapsed();
            let together = beside(&[part.clone(), q]).body;
            let walls = all_walls(&together);
            let t = std::time::Instant::now();
            let both = draft_faces(&together, &walls, lean::<f64>(0.0, 0.2), tol());
            let t_both = t.elapsed();
            match (mine, both) {
                (Ok(_), Ok(both)) => {
                    let whole: &Body<f64> = &both.body;
                    let other = whole.solids().nth(1).unwrap().0;
                    let said = said_of(&both, other);
                    println!("{n} walls, {what}: said {said:?}, alone {t_alone:.2?}, together {t_both:.2?}");
                    if said != want {
                        faults.push(format!("{n} walls, {what}: said {said:?}, wanted {want:?}"));
                    }
                }
                (a, b) => faults.push(format!(
                    "{n} walls, {what}: alone {:?} together {:?}",
                    a.map(|_| ()).map_err(|e| format!("{e:?}")),
                    b.map(|_| ()).map_err(|e| format!("{e:?}"))
                )),
            }
        }
    }
    for f in &faults {
        println!("FAULT {f}");
    }
    assert!(faults.is_empty(), "{} faults", faults.len());
}

/// **Round pins about a leaning wall**, upright, at a run of distances: the
/// wedge is `4 < x < 4 + z/2`, so a pin of radius `r` about `x = c` over
/// `z0..z1` is `4 + min(z1, 2)/2 − (c − r)` deep in it.
#[test]
fn round_pins_about_a_leaning_wall() {
    let mut faults = Vec::new();
    let mut tally = std::collections::BTreeMap::new();
    for r in [0.05, 0.2, 0.6] {
        for (z0, h) in [(0.0, 2.0), (0.5, 1.0), (-1.0, 4.0), (1.9, 1.0)] {
            for deep in [-0.3, -0.05, -0.005, 0.005, 0.05, 0.15, 0.3, 0.6] {
                let top = f64::min(z0 + h, 2.0);
                let c = 4.0 + top / 2.0 - deep + r;
                if c - r <= 4.0 + 1e-3 && z0 < 2.0 {
                    // It would stand in the block as well.
                    continue;
                }
                let pin = sweep::test_support::cylinder_of_arcs_at(3, r, Point2::new(c, 1.5), z0, h, tol());
                let operand = beside(&[block(), pin]).body;
                let wall = right(&operand);
                let out = match draft_faces(&operand, &wall, lean::<f64>(0.0, 0.5), tol()) {
                    Ok(out) => out,
                    Err(e) => {
                        faults.push(format!("r {r} z {z0}+{h} deep {deep}: refuses {e:?}"));
                        continue;
                    }
                };
                let says = said(&out.made);
                *tally.entry((deep > 0.0, format!("{says:?}"))).or_insert(0) += 1;
                println!("r {r} z {z0}+{h} deep {deep}: {says:?}");
                if deep > 0.0 && says == Said::Clear {
                    faults.push(format!("SILENT r {r} z {z0}+{h} deep {deep}"));
                }
                if deep < 0.0 && says == Said::Overlap {
                    faults.push(format!("FALSE r {r} z {z0}+{h} deep {deep}"));
                }
            }
        }
    }
    println!("pins: {tally:?}");
    for f in &faults {
        println!("FAULT {f}");
    }
    assert!(faults.is_empty(), "{} faults", faults.len());
}

/// **A bored block**: its cap, which the draft changes, has a round hole.
/// Pieces in the bore and through it are clear of what the wall adds.
#[test]
fn a_bored_block_beside_pieces_in_and_through_its_bore() {
    let bore = sweep::test_support::cylinder_of_arcs_at(3, 0.3, Point2::new(1.0, 1.5), -1.0, 4.0, tol());
    let bored = less(block(), bore);
    let mut faults = Vec::new();
    let pin = |r: f64, z0: f64, h: f64| sweep::test_support::cylinder_of_arcs_at(3, r, Point2::new(1.0, 1.5), z0, h, tol());
    let rows: Vec<(&str, Body<f64>, Said)> = vec![
        ("a box in the bore", boxed((0.9, 1.1), (1.4, 1.6), (0.5, 1.5)), Said::Clear),
        ("a box through the bore", boxed((0.9, 1.1), (1.4, 1.6), (-1.0, 3.0)), Said::Clear),
        ("a round pin in the bore", pin(0.1, 0.5, 1.0), Said::Clear),
        ("a round pin through the bore", pin(0.1, -1.0, 4.0), Said::Clear),
        ("a box the wall reaches", boxed((4.2, 5.0), (1.0, 2.0), (1.0, 2.0)), Said::Overlap),
        ("a box clear of the wall", boxed((4.2, 5.0), (1.0, 2.0), (0.0, 0.3)), Said::Clear),
    ];
    for (what, q, want) in rows {
        let operand = beside(&[bored.clone(), q]);
        let wall = right(&operand.body);
        match draft_faces(&operand.body, &wall, lean::<f64>(0.0, 0.5), tol()) {
            Ok(out) => {
                let says = said(&out.made);
                println!("{what}: {says:?}, unread {}, the ⊔'s findings {}", out.made.unread.len(), operand.findings.len());
                for u in &out.made.unread {
                    println!("   unread: {u:?}");
                    println!("   reads: {u}");
                }
                if says != want {
                    faults.push(format!("{what}: {says:?}, wanted {want:?}: {:?}", out.made));
                }
            }
            Err(e) => faults.push(format!("{what}: refuses {e:?}")),
        }
    }
    for f in &faults {
        println!("FAULT {f}");
    }
    assert!(faults.is_empty(), "{} faults", faults.len());
}

/// **A box seated on the cap of a bored block**, the cap re-trimmed by the
/// draft of a wall: the seat's record against the `⊔` of the results, which
/// says the seat undecided where it is on the cap.
#[test]
fn a_seat_on_the_cap_of_a_bored_block() {
    let bore = sweep::test_support::cylinder_of_arcs_at(3, 0.3, Point2::new(1.0, 1.5), -1.0, 4.0, tol());
    let bored = less(block(), bore);
    let mut faults = Vec::new();
    for (what, q) in [
        ("far from the bore", boxed::<f64>((2.0, 3.0), (1.0, 2.0), (2.0, 3.0))),
        ("over the bore", boxed::<f64>((0.5, 1.5), (1.0, 2.0), (2.0, 3.0))),
        ("on the wall x = 0, which the draft leaves", boxed::<f64>((-1.0, 0.0), (1.0, 2.0), (0.5, 1.5))),
        ("on the side wall", boxed::<f64>((0.5, 1.5), (-1.0, 0.0), (0.5, 1.5))),
    ] {
        for out_by in [-0.1, 0.1] {
            let what = format!("a bored block, a seat {what}, by {out_by}");
            match scene(&what, &[bored.clone(), q.clone()], &right, lean(0.0, out_by)) {
                Err(e) => faults.push(e),
                Ok(out) => {
                    // The `⊔` itself says a seat on this cap undecided, the
                    // cap having a round edge: the draft says no less.
                    if out.records != out.apart_records || (out.unread > 0) != (out.findings.1 > 0) {
                        faults.push(format!("{what}: unread {} records {:?} against {:?}", out.unread, out.records, out.apart_records));
                    }
                }
            }
        }
    }
    for f in &faults {
        println!("FAULT {f}");
    }
    assert!(faults.is_empty(), "{} faults", faults.len());
}

/// **The housing again with more walls**: whether the reading's cap is met.
#[test]
fn a_part_of_very_many_walls_in_a_housing() {
    for n in [64usize, 96] {
        let (ring, part) = many_sided(n, 1.0, (0.0, 2.0));
        let housing = less(
            boxed((-3.0, 3.0), (-3.0, 3.0), (-1.0, 3.0)),
            boxed((-2.0, 2.0), (-2.0, 2.0), (-0.5, 2.5)),
        );
        let together = beside(&[part.clone(), housing]).body;
        let walls: Vec<FaceKey> = (0..n)
            .map(|i| {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let long = dx.hypot(dy);
                facing(&together, [dy / long, -dx / long, 0.0], [a.0, a.1, 0.0])[0]
            })
            .collect();
        let t = std::time::Instant::now();
        let both = draft_faces(&together, &walls, lean::<f64>(0.0, 0.2), tol()).unwrap();
        println!("{n} walls in a housing: {:?} in {:.2?}; overlaps {:?} undecided {:?}", said(&both.made), t.elapsed(), both.made.overlaps, both.made.undecided);
    }
}

/// **The wall a finding names is the one that put the material there**: two
/// walls of the block drafted, far apart, and a piece by each.
#[test]
fn a_finding_names_the_wall_that_reached_the_piece() {
    let mut faults = Vec::new();
    for (what, q, by_left) in [
        ("by the left wall", boxed::<f64>((-0.4, -0.2), (1.0, 2.0), (1.5, 1.9)), true),
        ("by the right wall", boxed::<f64>((4.2, 4.4), (1.0, 2.0), (1.5, 1.9)), false),
        ("past the left wall's end, by the front wall's growth", boxed::<f64>((-0.4, -0.2), (-0.3, 0.2), (1.5, 1.9)), true),
    ] {
        let operand = beside(&[block(), q]).body;
        let left = facing(&operand, [-1.0, 0.0, 0.0], [0.0, 0.0, 0.0])[0];
        let rightw = facing(&operand, [1.0, 0.0, 0.0], [4.0, 0.0, 0.0])[0];
        for walls in [vec![left, rightw], vec![rightw, left]] {
            let out = draft_faces(&operand, &walls, lean::<f64>(0.0, 0.5), tol()).unwrap();
            let want = if by_left { left } else { rightw };
            println!("{what}: {:?} (left {left:?}, right {rightw:?})", out.made.overlaps);
            match out.made.overlaps[..] {
                [pair] if pair.added == want => {}
                _ => faults.push(format!("{what}: {:?}, wanted {want:?}", out.made.overlaps)),
            }
        }
    }
    for f in &faults {
        println!("FAULT {f}");
    }
    assert!(faults.is_empty(), "{} faults", faults.len());
}

/// **Plates down to the band's width, whole inside what the wall adds**:
/// free in it, on the old wall's plane, and under the new wall. None is
/// passed over.
#[test]
fn plates_as_thin_as_the_band_inside_the_wedge() {
    let mut faults = Vec::new();
    let eps = tol().eps();
    println!("eps {eps:e}");
    for t in [1e-3, 1e-5, 1e-6, 1e-7, 1e-8, 100.0 * eps, 20.0 * eps, 6.0 * eps, 3.0 * eps] {
        for (what, x0) in [("free in the wedge", 4.1), ("on the old wall's plane", 4.0)] {
            let made = std::panic::catch_unwind(|| boxed::<f64>((x0, x0 + t), (1.0, 2.0), (1.0, 1.8)));
            let Ok(q) = made else {
                println!("{what}, {t:e} thick: the plate does not build");
                continue;
            };
            let assembled = std::panic::catch_unwind(|| beside(&[block(), q]));
            let Ok(operand) = assembled else {
                println!("{what}, {t:e} thick: the ⊔ does not finish");
                continue;
            };
            let wall = right(&operand.body);
            match draft_faces(&operand.body, &wall, lean::<f64>(0.0, 0.5), tol()) {
                Ok(out) => {
                    let says = said(&out.made);
                    println!("{what}, {t:e} thick: {says:?}, unread {}, records {}, the ⊔'s findings {}", out.made.unread.len(), FinishedBody::records(&out.body).len(), operand.findings.len());
                    if says == Said::Clear {
                        faults.push(format!("SILENT {what}, {t:e} thick"));
                    }
                }
                Err(e) => faults.push(format!("{what}, {t:e} thick: refuses {e:?}")),
            }
        }
    }
    for f in &faults {
        println!("FAULT {f}");
    }
    assert!(faults.is_empty(), "{} faults", faults.len());
}
