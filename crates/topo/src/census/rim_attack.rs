//! Review probe: main's reading and the head's of random touches, against a
//! sampled truth.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    dead_code
)]
use super::self_touch_curved::graft_in;
use super::*;
use crate::test_support_fixtures::{mapped_cube, seamed_drum, seamless_drum};
use geom_core::{RigidMotion, Tol, UnitVec3, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (a.ln() + (b.ln() - a.ln()) * self.u()).exp()
    }
    fn pm(&mut self) -> f64 {
        if self.u() < 0.5 { -1.0 } else { 1.0 }
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.u() * n as f64) as usize % n
    }
}

type V = Vec3<f64>;
type P = Point3<f64>;

/// A convex solid with its pose, or its complement.
#[derive(Clone, Debug)]
enum Kind {
    Drum { r: f64, h: f64 },
    Cube([V; 3]),
}
#[derive(Clone)]
struct Part {
    kind: Kind,
    void: bool,
    /// local -> world
    rot: Vec<(V, f64)>,
    shift: V,
    base: V,
}
fn rot(axis: V, a: f64, v: V) -> V {
    let k = axis.normalize();
    let (s, c) = (a.sin(), a.cos());
    // 1 - c kept accurate
    let omc = 2.0 * (a / 2.0).sin().powi(2);
    let _ = c;
    v * 1.0 - (v - k * k.dot(v)) * omc + k.cross(v) * s
}
fn unrot(axis: V, a: f64, v: V) -> V {
    rot(axis, -a, v)
}
impl Part {
    fn vec(&self, v: V) -> V {
        self.rot.iter().fold(v, |v, &(k, a)| rot(k, a, v))
    }
    fn at(&self, q: V) -> P {
        Point3::origin() + self.vec(q + self.base) + self.shift
    }
    fn back(&self, q: P) -> V {
        let v = (q - Point3::origin()) - self.shift;
        self.rot.iter().rev().fold(v, |v, &(k, a)| unrot(k, a, v)) - self.base
    }
    fn body(&self, seamed: bool, tol: Tol) -> Body<f64> {
        let b = match &self.kind {
            Kind::Cube(e) => {
                let mut e = *e;
                if e[0].cross(e[1]).dot(e[2]) < 0.0 {
                    e.swap(0, 1);
                }
                let me = self.clone();
                mapped_cube::<f64>(move |u, v, w| me.at(e[0] * u + e[1] * v + e[2] * w), tol)
            }
            Kind::Drum { r, h } => {
                let mut b: Body<f64> = if seamed {
                    seamed_drum(*r, *h, tol)
                } else {
                    seamless_drum(*r, *h, tol)
                };
                let mv = |b: &Body<f64>, m: RigidMotion<f64>| {
                    crate::transform::map_isometry(b, &crate::Isometry::Proper(m)).unwrap()
                };
                b = mv(&b, RigidMotion::translation(self.base).unwrap());
                for &(k, a) in &self.rot {
                    b = mv(&b, RigidMotion::rotation(UnitVec3::along(k), a).unwrap());
                }
                mv(&b, RigidMotion::translation(self.shift).unwrap())
            }
        };
        if self.void { b.reverted() } else { b }
    }
    /// How deep `q` is inside the convex solid (negative outside, a bound).
    fn inside(&self, q: P) -> f64 {
        let v = self.back(q);
        match &self.kind {
            Kind::Drum { r, h } => (r - v.x.hypot(v.y)).min(v.z).min(h - v.z),
            Kind::Cube(e) => {
                let mut d = f64::MAX;
                for k in 0..3 {
                    let (a, b, c) = (e[k], e[(k + 1) % 3], e[(k + 2) % 3]);
                    let n = b.cross(c).normalize();
                    let s = n.dot(a);
                    let x = n.dot(v) * s.signum();
                    d = d.min(x).min(s.abs() - x);
                }
                d
            }
        }
    }
    fn deep(&self, q: P) -> f64 {
        if self.void {
            -self.inside(q)
        } else {
            self.inside(q)
        }
    }
    /// Points of its boundary about the world point `p`, log spaced.
    fn samples(&self, p: P, out: &mut Vec<P>) {
        let far: Vec<f64> = (0..60)
            .map(|k| 10f64.powf(-8.5 + 0.19 * k as f64))
            .collect();
        match &self.kind {
            Kind::Drum { r, h } => {
                let v = self.back(p);
                let th = v.y.atan2(v.x);
                let mut hs = vec![v.z.clamp(0.0, *h), 0.0, *h];
                let mut ts = vec![th];
                for &d in &far {
                    for s in [-1.0, 1.0] {
                        let z = v.z + s * d;
                        if z > 0.0 && z < *h {
                            hs.push(z);
                        }
                        let t = d / r;
                        if t < 3.14 {
                            ts.push(th + s * t);
                        }
                    }
                }
                for &z in &hs {
                    for &t in &ts {
                        out.push(self.at(Vec3::new(r * t.cos(), r * t.sin(), z)));
                    }
                }
                for z in [0.0, *h] {
                    for &d in &far {
                        if d < 2.0 * r {
                            for k in 0..24 {
                                let a = k as f64 * core::f64::consts::TAU / 24.0;
                                let q = Vec3::new(v.x + d * a.cos(), v.y + d * a.sin(), z);
                                if q.x.hypot(q.y) <= *r {
                                    out.push(self.at(q));
                                }
                            }
                        }
                    }
                }
            }
            Kind::Cube(e) => {
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    let long = e[i].norm().max(e[j].norm());
                    for &d in far.iter().filter(|&&d| d < long).chain([&long]) {
                        for k in 0..=24 {
                            let f = k as f64 / 24.0;
                            for lift in [0.0, 1.0] {
                                let other = e[3 - i - j] * lift;
                                let q = e[i] * (d / long * (1.0 - f).min(0.5) * 2.0)
                                    + e[j] * (d / long * f.min(0.5) * 2.0)
                                    + other;
                                out.push(self.at(q));
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The deepest overlap seen of two materials within `ball` of `p`, and where.
fn overlap(a: &Part, b: &Part, p: P, ball: f64) -> (f64, f64) {
    let mut pts = Vec::new();
    a.samples(p, &mut pts);
    b.samples(p, &mut pts);
    let mut best = (f64::MIN, 0.0);
    for q in pts {
        let s = (q - p).norm();
        if s > ball {
            continue;
        }
        let d = a.deep(q).min(b.deep(q));
        // A sample is on one boundary: its depth in the other is the measure.
        let d = if a.deep(q).abs() < 1e-12 * (1.0 + s) {
            b.deep(q)
        } else if b.deep(q).abs() < 1e-12 * (1.0 + s) {
            a.deep(q)
        } else {
            d
        };
        if d > best.0 {
            best = (d, s);
        }
    }
    best
}

/// Where the point is held on a part.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    Vertex,
    Seam,
    Wall,
}

fn tie(
    body: &Body<f64>,
    before: &BTreeSet<EdgeKey>,
    faces: &BTreeSet<FaceKey>,
    hold: Hold,
) -> (Option<EdgeKey>, Option<FaceKey>) {
    let line = |e: EdgeKey| {
        body.edge(e)
            .and_then(crate::live::EdgeView::certified)
            .is_some_and(|c| c.carrier().as_line().is_some())
    };
    match hold {
        Hold::Vertex => (None, None),
        Hold::Seam => (
            body.edges.keys().find(|e| !before.contains(e) && line(*e)),
            None,
        ),
        Hold::Wall => (
            None,
            body.faces()
                .find(|(f, d)| {
                    !faces.contains(f)
                        && matches!(
                            body.get_surface(d.surface),
                            Ok(geom::Surface::Cylinder { .. })
                        )
                })
                .map(|(k, _)| k),
        ),
    }
}

/// One solid of the parts, touching near `p`; the first reading, the head's.
fn verdicts(
    parts: &[(Part, Hold, bool)],
    seed_part: usize,
) -> Option<(TouchVerdict, TouchVerdict, Option<f64>)> {
    whole(parts, seed_part, false).map(|(a, b, c, _)| (a, b, c))
}

fn whole(
    parts: &[(Part, Hold, bool)],
    seed_part: usize,
    all: bool,
) -> Option<(TouchVerdict, TouchVerdict, Option<f64>, String)> {
    let tol = Tol::witness();
    let p = Point3::origin();
    let mut body: Option<Body<f64>> = None;
    let mut ties = Ties::default();
    let mut verts: Vec<Option<VertexKey>> = Vec::new();
    let mut es: Vec<Option<EdgeKey>> = Vec::new();
    let mut fs: Vec<Option<FaceKey>> = Vec::new();
    for (part, hold, seamed) in parts {
        let b = part.body(*seamed, tol);
        let (v0, e0, f0): (BTreeSet<_>, BTreeSet<_>, BTreeSet<_>) =
            body.as_ref().map_or_else(Default::default, |b| {
                (
                    b.vertices.keys().collect(),
                    b.edges.keys().collect(),
                    b.faces().map(|(f, _)| f).collect(),
                )
            });
        match &mut body {
            None => body = Some(b),
            Some(all) => graft_in(all, &b),
        }
        let all = body.as_ref().unwrap();
        let near = all
            .vertices
            .keys()
            .filter(|v| !v0.contains(v))
            .min_by(|&v, &w| {
                let d = |v: VertexKey| (all.points[all.vertices[v].point] - p).norm();
                d(v).total_cmp(&d(w))
            });
        verts.push((*hold == Hold::Vertex).then_some(near.unwrap()));
        let (e, f) = tie(all, &e0, &f0, *hold);
        es.push(e);
        fs.push(f);
    }
    let body = body.unwrap();
    let seed = verts[seed_part]?;
    for k in 0..parts.len() {
        if k == seed_part {
            continue;
        }
        if BOX.with(|b| b.get()) && k == 2 {
            continue;
        }
        if let Some(v) = verts[k] {
            ties.vv.push((seed, v));
            ties.vv.push((v, seed));
        }
        if let Some(e) = es[k] {
            ties.ve.push((seed, e));
        }
        if let Some(f) = fs[k] {
            ties.vf.push((seed, f));
        }
    }
    let geo = snapshot(&body);
    let keys = touch_keys(&geo, &ties, &[seed])?;
    let s = census_entity_solid(&body, EntityId::Vertex(seed))?;
    let holds = gather(&body, &geo, &ties, s, &keys).ok()?;
    let at = geo.vmap[&seed];
    let main = Link::tangent_of(&body, &geo, &holds, at, ConeRead::whole(band()))
        .map_or_else(TouchVerdict::from, |l| {
            rest::one_material_tangent(&l, band())
        });
    let arm = near_arm(&body, &holds, at).map(|a| a.length());
    let head = self_link_verdict(&body, &geo, &holds, at, band());
    let mut said = String::new();
    if all {
        let v = crate::Cell::Vertex(seed);
        let other = |k: usize| {
            verts[k]
                .map(crate::Cell::Vertex)
                .or(es[k].map(crate::Cell::Edge))
                .or(fs[k].map(crate::Cell::Face))
                .unwrap()
        };
        let contacts = crate::test_support::records(
            &body,
            (0..parts.len())
                .filter(|&k| k != seed_part && !(BOX.with(|b| b.get()) && k == 2))
                .map(|k| (v, other(k))),
        );
        let short = |e: &[ValidationError]| {
            e.iter()
                .map(|e| format!("{e:?}").chars().take(200).collect::<String>())
                .collect::<Vec<_>>()
        };
        let census = census_and_certify(&body, &contacts, band(), tol, None);
        let gate = confirm_only::confirm_only(&body, &contacts, band(), None);
        said = format!(
            "\n    census {:#?}\n    gate refused {:#?} no lane {:#?}",
            short(&census),
            short(&gate.refused),
            short(&gate.no_lane)
        );
        let mut told = body.clone();
        let bare: Vec<EdgeKey> = told
            .edges
            .keys()
            .filter(|&k| {
                told.proven_edge(k)
                    .certified()
                    .is_some_and(|c| c.description().is_scaffold())
            })
            .collect();
        let wrote =
            crate::describe::describe_edges(&mut told, bare.iter().copied(), &[], band(), tol)
                .is_ok();
        said += &format!("\n    {} edges described: {wrote}", bare.len());
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            match crate::finish(crate::Built::of(told).recording(contacts), tol) {
                Ok(_) => "PASSES".to_string(),
                Err(e) => format!("{e:?}").chars().take(500).collect(),
            }
        }));
        said += &format!("\n    finish {done:?}");
    }
    Some((main, head, arm, said))
}

fn offset(rng: &mut Rng, z: f64) -> V {
    let v = Vec3::new(rng.u() - 0.5, rng.u() - 0.5, rng.u() - 0.5).normalize();
    match rng.pick(3) {
        0 => Vec3::zero(),
        _ => v * (z * rng.u()),
    }
}

fn name(v: &TouchVerdict) -> &'static str {
    match v {
        TouchVerdict::Rest(_) => "rest",
        TouchVerdict::Crossing => "CROSS",
        TouchVerdict::Unread(TouchUnread::InBand) => "inband",
        TouchVerdict::Unread(_) => "unread",
    }
}

/// A drum whose wall touches the origin with its outward normal `+x`.
fn drum(r: f64, h: f64, hold: Hold, up: f64, void: bool) -> Part {
    let z = match hold {
        Hold::Vertex => 0.0,
        _ => up * h,
    };
    Part {
        kind: Kind::Drum { r, h },
        void,
        rot: vec![],
        shift: Vec3::zero(),
        base: Vec3::new(-r, 0.0, -z),
    }
}

fn pose(rng: &mut Rng, z: f64, kz: f64) -> (Vec<(Part, Hold, bool)>, String) {
    let holds = [Hold::Vertex, Hold::Seam, Hold::Wall];
    let r1 = rng.log(1e-3, 1e3).min(300.0);
    let h1 = rng.log(1e-2, 3e2);
    let hold1 = holds[rng.pick(3)];
    let void = hold1 != Hold::Vertex && rng.u() < 0.35;
    let mut a = drum(r1, h1, hold1, 0.1 + 0.8 * rng.u(), void);
    a.shift = offset(rng, z);
    let lean = |rng: &mut Rng, len: f64| match rng.pick(4) {
        0 => 0.0,
        _ => rng.pm() * rng.log(0.05 * z, 100.0 * kz) / len,
    };
    let mut what = String::new();
    let b = if rng.u() < 0.6 {
        let r2 = if void {
            r1 * rng.log(1e-3, 0.98)
        } else {
            rng.log(1e-3, 3e2)
        };
        let h2 = if void {
            (r1 * rng.log(1e-2, 1.0)).min(300.0)
        } else {
            rng.log(1e-2, 3e2)
        };
        let mut b = drum(r2, h2, Hold::Vertex, 0.0, false);
        // Material on the other side of the tangent plane.
        if !void {
            b.rot.push((Vec3::unit_z(), core::f64::consts::PI));
        }
        // Tip its ruling out of the tangent plane into the free side.
        let beta = match rng.pick(3) {
            0 => 0.0,
            1 => rng.u() * 1.5707,
            _ => core::f64::consts::FRAC_PI_2 - rng.log(1e-6, 1.0),
        };
        let side = if void { -1.0 } else { 1.0 };
        b.rot.push((Vec3::unit_y(), side * beta));
        let psi = match rng.pick(4) {
            0 => rng.log(1e-6, 1.0),
            1 => core::f64::consts::FRAC_PI_2,
            2 => 0.0,
            _ => rng.u() * 6.28,
        };
        b.rot.push((Vec3::unit_x(), psi));
        let (l1, l2) = (r2.max(h2), r2.max(h2));
        let (d1, d2) = (lean(rng, l1), lean(rng, l2));
        b.rot.push((Vec3::unit_y(), d1));
        b.rot.push((Vec3::unit_z(), d2));
        what += &format!(
            "drum r2 {r2:.3e} h2 {h2:.3e} beta {beta:.4e} psi {psi:.4e} lean {d1:.2e} {d2:.2e}"
        );
        b
    } else {
        let s = if void { -1.0 } else { 1.0 };
        let long = if void { r1 * 0.9 } else { 300.0 };
        let mut e = [Vec3::zero(); 3];
        for (k, e) in e.iter_mut().enumerate() {
            let t = rng.u() * 6.28;
            let len = rng.log(1e-3 * long.min(1.0), long);
            let el = if k == 0 || rng.u() < 0.3 {
                let base = match rng.pick(3) {
                    0 => 0.0,
                    1 => core::f64::consts::FRAC_PI_2,
                    _ => t,
                };
                *e = Vec3::new(lean(rng, len), base.cos(), base.sin()) * len;
                continue;
            } else {
                rng.log(1e-3, 1.5)
            };
            *e = Vec3::new(s * el.sin(), el.cos() * t.cos(), el.cos() * t.sin()) * len;
        }
        what += &format!("cube {e:?}");
        Part {
            kind: Kind::Cube(e),
            void: false,
            rot: vec![],
            shift: Vec3::zero(),
            base: Vec3::zero(),
        }
    };
    let mut b = b;
    b.shift = offset(rng, z);
    what = format!(
        "r1 {r1:.3e} h1 {h1:.3e} {hold1:?} void {void} shifts {:?} {:?} | {what}",
        a.shift, b.shift
    );
    let seam1 = hold1 == Hold::Seam || rng.u() < 0.5;
    let mut parts = vec![(a, hold1, seam1), (b, Hold::Vertex, rng.u() < 0.6)];
    if rng.u() < 0.25 && !void {
        // A tiny drum that rests by the point, to shrink the arm.
        let r3 = rng.log(1e-7, 1e-2);
        let mut c = drum(r3, r3 * rng.log(0.3, 1e3), Hold::Vertex, 0.0, false);
        c.rot.push((Vec3::unit_z(), core::f64::consts::PI));
        c.rot.push((Vec3::unit_y(), rng.u() * 1.5));
        c.rot.push((Vec3::unit_x(), rng.u() * 6.28));
        what += &format!(" | tiny {:?} {:?}", c.kind, c.rot);
        parts.push((c, Hold::Vertex, false));
    }
    (parts, what)
}

/// Sampled truth against the two readings.
#[test]
#[ignore]
fn rim_attack_fuzz() {
    let (z, kz) = (band().zero(), band().escalate());
    let n: u64 = std::env::var("RIM_N").map_or(20000, |s| s.parse().unwrap());
    let seed: u64 = std::env::var("RIM_SEED").map_or(1, |s| s.parse().unwrap());
    let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
    let mut shown = 0;
    let mut skipped = 0;
    for i in 0..n {
        let mut rng = Rng(seed
            .wrapping_mul(1_000_003)
            .wrapping_add(i)
            .wrapping_mul(0x2545_F491_4F6C_DD1D));
        let (parts, what) = pose(&mut rng, z, kz);
        let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let last = parts.len() - 1;
            verdicts(&parts, 1.min(last))
        }));
        let Ok(Some((main, head, arm))) = read else {
            skipped += 1;
            continue;
        };
        let changed = main != head;
        let p = Point3::origin();
        let mut truth = String::from("-");
        if changed || matches!(head, TouchVerdict::Rest(_) | TouchVerdict::Crossing) && i % 7 == 0 {
            let mut worst = (f64::MIN, 0.0);
            for a in 0..parts.len() {
                for b in a + 1..parts.len() {
                    let d = overlap(&parts[a].0, &parts[b].0, p, f64::MAX);
                    if d.0 > worst.0 {
                        worst = d;
                    }
                }
            }
            truth = if worst.0 > kz {
                "OVER".into()
            } else if worst.0 > 3.0 * z {
                "band".into()
            } else {
                "clear".into()
            };
            let wrong = (matches!(head, TouchVerdict::Rest(_)) && truth == "OVER")
                || (head == TouchVerdict::Crossing && truth == "clear");
            if (changed || matches!(main, TouchVerdict::Rest(_))) && wrong && shown < 2000 {
                shown += 1;
                println!(
                    "#{i}: {} -> {} depth {:.3e} at {:.3e}, arm {arm:?}: {what}",
                    name(&main),
                    name(&head),
                    worst.0,
                    worst.1
                );
            }
        }
        *tally
            .entry(format!(
                "{} parts {}: {} -> {} truth {truth}",
                if parts[0].0.void { "void " } else { "solid" },
                parts.len(),
                name(&main),
                name(&head)
            ))
            .or_default() += 1;
    }
    println!("eps {:e}, {n} poses, {skipped} skipped", z);
    for (k, v) in tally {
        println!("{v:8} {k}");
    }
}

/// The bore as a hole along z through a block's worth of box: an outer box
/// shell round the void, so that the solid is bounded.
fn outer(r1: f64, h1: f64) -> Part {
    let m = 3.0 * r1 + h1;
    Part {
        kind: Kind::Cube([
            Vec3::new(2.0 * m, 0.0, 0.0),
            Vec3::new(0.0, 2.0 * m, 0.0),
            Vec3::new(0.0, 0.0, 2.0 * m),
        ]),
        void: false,
        rot: vec![],
        shift: Vec3::zero(),
        base: Vec3::new(-r1 - m, -m, -m),
    }
}
#[test]
#[ignore]
fn rim_poses() {
    let (z, kz) = (band().zero(), band().escalate());
    for (r1, h1, r2, h2) in [
        (0.05903, 0.2, 0.0462, 7.564e-4),
        (1.0, 2.0, 0.5, 0.01),
        (1.0, 2.0, 0.5, 0.1),
        (1.0, 2.0, 0.05, 0.01),
        (100.0, 5.0, 0.5, 0.05),
    ] {
        for lean in [0.0, 0.5 * z, 3.0 * z, 1.5 * kz, 10.0 * kz] {
            for rim in [0.0, 0.5 * z, 1.5 * z, 3.0 * z] {
                for (hold, seam2) in [(Hold::Seam, true), (Hold::Wall, true), (Hold::Wall, false)] {
                    let a = drum(r1, h1, hold, 0.5, true);
                    let mut b = drum(r2, h2, Hold::Vertex, 0.0, false);
                    b.rot.push((Vec3::unit_x(), core::f64::consts::FRAC_PI_2));
                    b.rot.push((Vec3::unit_y(), rim / r2));
                    b.rot.push((Vec3::unit_z(), -lean / h2));
                    let mut parts = vec![(a.clone(), hold, true), (b.clone(), Hold::Vertex, seam2)];
                    let all = (r2 == 0.0462 || (r2 == 0.5 && h2 == 0.01)) && lean == 1.5 * kz;
                    let read = whole(&parts, 1, false);
                    let Some((main, head, arm, _)) = read else {
                        println!("skip");
                        continue;
                    };
                    let _ = &mut parts;
                    let end = b.at(Vec3::new(r2, 0.0, h2));
                    let deep = (end.x + r1).hypot(end.y) - r1;
                    println!(
                        "{r1} {h1} {r2} {h2} {hold:?} drum seamed {seam2} lean {:.1} rim {:.1} zeros: {} -> {} ; ruling's end {deep:.3e} into the wall, arm {arm:?}",
                        lean / z,
                        rim / z,
                        name(&main),
                        name(&head)
                    );
                    if all {
                        println!("{}", nested(&a, &b, hold, seam2, r1, h1));
                    }
                }
            }
        }
    }
}
/// The whole body: a box, the bore's void in it, the drum in the void.
fn nested(a: &Part, b: &Part, hold: Hold, seam2: bool, r1: f64, h1: f64) -> String {
    let parts = vec![
        (a.clone(), hold, true),
        (b.clone(), Hold::Vertex, seam2),
        (outer(r1, h1), Hold::Vertex, false),
    ];
    BOX.with(|b| b.set(true));
    let said = whole(&parts, 1, true).map_or("skip".into(), |x| x.3);
    BOX.with(|b| b.set(false));
    said
}
thread_local! { static BOX: core::cell::Cell<bool> = const { core::cell::Cell::new(false) }; }

fn run(args: &[&str], envs: &[(&str, &str)]) -> String {
    let mut c = std::process::Command::new(std::env::current_exe().unwrap());
    for k in ["NEXTEST", "NEXTEST_EXECUTION_MODE"] {
        c.env_remove(k);
    }
    c.args(args).envs(envs.iter().copied());
    let o = c.output().unwrap();
    String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr)
}
fn driven(name: &str, eps: &str, seed: &str) {
    let of = format!("census::rim_attack::{name}");
    let out = run(
        &[of.as_str(), "--exact", "--ignored", "--nocapture"],
        &[
            ("CAD_TOLERANCE_EPS", eps),
            ("RIM_SEED", seed),
            ("RIM_N", "20000"),
        ],
    );
    println!("=== {name} {eps} {seed}");
    for l in out.lines().filter(|l| !l.contains("panicked")) {
        println!("{l}");
    }
    panic!("shown");
}
#[test]
fn rim_driver_all_trace() {
    driven("rim_trace", "1e-9", "1");
}
#[test]
fn rim_driver_all_table0() {
    driven("rim_poses", "1e-9", "1");
}
#[test]
fn rim_driver_all_fuzz01() {
    driven("rim_attack_fuzz", "1e-9", "1");
}
#[test]
fn rim_driver_all_fuzz02() {
    driven("rim_attack_fuzz", "1e-9", "2");
}
#[test]
fn rim_driver_all_fuzz03() {
    driven("rim_attack_fuzz", "1e-9", "3");
}
#[test]
fn rim_driver_all_table1() {
    driven("rim_poses", "1e-6", "1");
}
#[test]
fn rim_driver_all_fuzz11() {
    driven("rim_attack_fuzz", "1e-6", "1");
}
#[test]
fn rim_driver_all_fuzz12() {
    driven("rim_attack_fuzz", "1e-6", "2");
}
#[test]
fn rim_driver_all_fuzz13() {
    driven("rim_attack_fuzz", "1e-6", "3");
}
#[test]
fn rim_driver_all_table2() {
    driven("rim_poses", "1.37e-12", "1");
}
#[test]
fn rim_driver_all_fuzz21() {
    driven("rim_attack_fuzz", "1.37e-12", "1");
}
#[test]
fn rim_driver_all_fuzz22() {
    driven("rim_attack_fuzz", "1.37e-12", "2");
}
#[test]
fn rim_driver_all_fuzz23() {
    driven("rim_attack_fuzz", "1.37e-12", "3");
}
#[test]
#[ignore]
fn rim_trace() {
    let (z, kz) = (band().zero(), band().escalate());
    let mut rng = Rng(2u64
        .wrapping_mul(1_000_003)
        .wrapping_add(3113)
        .wrapping_mul(0x2545_F491_4F6C_DD1D));
    let (parts, what) = pose(&mut rng, z, kz);
    println!("{what}");
    println!("{:?}", verdicts(&parts, 1));
}
