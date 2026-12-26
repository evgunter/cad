//! Review probes for PR 11527: random drafts of walls that cross curved
//! faces, against a formula of the solid. They never merge.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::all)]

use std::collections::BTreeMap;

use geom_core::test_support::RawEnds as _;
use geom_core::{Angle, Band, Interval, Point2, Point3, UnitVec3, Vec3};
use sweep::test_support::{ball_poled_y, extruded, revolved_about_y_at, sketch_from_axes};
use test_utils::fuzz::Rng;
use topo::{Body, Draft, DraftError, FaceKey, NeutralPlane, SolidContainment, draft_faces};

use super::draft_plane_walls::{DEG, Done, Lane, keys, mid, rect, slab, tol};

pub(super) type V = [f64; 3];
pub(super) fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub(super) fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(super) fn mul(a: V, k: f64) -> V {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub(super) fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(super) fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub(super) fn len(a: V) -> f64 {
    dot(a, a).sqrt()
}
pub(super) fn unit(a: V) -> V {
    mul(a, 1.0 / len(a))
}
fn off_axis(w: V) -> (V, V) {
    let u = if w[1].abs() < 0.8 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let u = unit(cross(w, u));
    (u, cross(w, u))
}

/// A solid tool of the formula.
#[derive(Clone, Debug)]
pub(super) enum Prim {
    Cyl { from: V, to: V, r: f64 },
    Ball { c: V, r: f64 },
    /// Its apex, the way it opens, its slope and its length.
    Cone { apex: V, along: V, slope: f64, len: f64 },
}

impl Prim {
    /// Negative inside.
    fn off(&self, p: V) -> f64 {
        match self {
            Prim::Cyl { from, to, r } => {
                let w = unit(sub(*to, *from));
                let h = dot(sub(p, *from), w);
                let out = len(sub(sub(p, *from), mul(w, h))) - r;
                out.max(-h).max(h - len(sub(*to, *from)))
            }
            Prim::Ball { c, r } => len(sub(p, *c)) - r,
            Prim::Cone { apex, along, slope, len: l } => {
                let w = unit(*along);
                let h = dot(sub(p, *apex), w);
                let out = len(sub(sub(p, *apex), mul(w, h))) - slope * h;
                (out / (1.0 + slope * slope).sqrt()).max(h - l)
            }
        }
    }
    /// The rim on the plane `n · p = d`, at `k` of its turns, where there.
    fn rim(&self, (n, d): (V, f64), turn: f64) -> Option<V> {
        let (s, c) = (turn * core::f64::consts::TAU).sin_cos();
        match self {
            Prim::Cyl { from, to, r } => {
                let w = unit(sub(*to, *from));
                let (u, v) = off_axis(w);
                let q = add(*from, add(mul(u, r * c), mul(v, r * s)));
                let nw = dot(n, w);
                if nw.abs() < 1e-9 {
                    return None;
                }
                Some(add(q, mul(w, (d - dot(n, q)) / nw)))
            }
            Prim::Ball { c: o, r } => {
                let h = d - dot(n, *o);
                if h.abs() >= *r {
                    return None;
                }
                let (u, v) = off_axis(n);
                let e = (r * r - h * h).sqrt();
                Some(add(add(*o, mul(n, h)), add(mul(u, e * c), mul(v, e * s))))
            }
            Prim::Cone { apex, along, slope, .. } => {
                let w = unit(*along);
                let (u, v) = off_axis(w);
                let q = add(w, add(mul(u, slope * c), mul(v, slope * s)));
                let k = (d - dot(n, *apex)) / dot(n, q);
                (k > 0.0 && k.is_finite()).then(|| add(*apex, mul(q, k)))
            }
        }
    }
    fn body<T: Lane>(&self, s: f64) -> Body<T> {
        let v = |a: V| Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
        let p = |a: V| Point3::new(a[0], a[1], a[2]).map(T::from_f64);
        match self {
            Prim::Cyl { from, to, r } => {
                let w = sub(*to, *from);
                let (a, b) = off_axis(unit(w));
                let circle = vec![
                    (Point2::new(T::from_f64(-r * s), T::zero()), T::one()),
                    (Point2::new(T::from_f64(r * s), T::zero()), T::one()),
                ];
                extruded(
                    sketch_from_axes(p(mul(*from, s)), v(a), v(b), tol()),
                    vec![profile::test_support::bulge_loop(circle)],
                    T::from_f64(len(w) * s),
                    tol(),
                )
            }
            // Its poles along x, or turned off it by the caller's motion.
            Prim::Ball { c, r } => {
                let ball = ball_poled_y(T::from_f64(r * s), Vec3::zero(), tol());
                turned(&ball, unit([1.0, 0.13, 0.07]), mul(*c, s))
            }
            Prim::Cone { apex, along, slope, len } => {
                let at = |x: f64, y: f64| {
                    (Point2::new(T::from_f64(x * s), T::from_f64(y * s)), T::zero())
                };
                let raw = revolved_about_y_at(
                    vec![at(0.0, 0.0), at(len * slope, *len), at(0.0, *len)],
                    sweep::Revolution::Full,
                    tol(),
                );
                turned(&raw, unit(*along), mul(*apex, s))
            }
        }
    }
}

/// `body` with its `y` axis turned onto `w` and moved by `to`.
fn turned<T: Lane>(body: &Body<T>, w: V, to: V) -> Body<T> {
    let axis = cross([0.0, 1.0, 0.0], w);
    let angle = len(axis).atan2(w[1]);
    let axis = if len(axis) < 1e-12 { [1.0, 0.0, 0.0] } else { unit(axis) };
    moved(body, axis, angle, to)
}

fn moved<T: Lane>(body: &Body<T>, axis: V, angle: f64, to: V) -> Body<T> {
    let zero = Point3::new(T::zero(), T::zero(), T::zero());
    let turn = geom_core::Affine3::rotation_about_axis(
        zero,
        Vec3::new(axis[0], axis[1], axis[2]).map(T::from_f64),
        T::from_f64(angle),
    );
    let out = topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    let by = Vec3::new(to[0], to[1], to[2]).map(T::from_f64);
    topo::transform_rigid(&out, &geom_core::RigidMotion::translation(by).unwrap()).unwrap()
}

/// Rodrigues, for the formula.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    pub axis: V,
    pub angle: f64,
    pub to: V,
    pub scale: f64,
}
impl Pose {
    pub(super) const HOME: Pose = Pose { axis: [0.0, 0.0, 1.0], angle: 0.0, to: [0.0; 3], scale: 1.0 };
    fn dir(&self, v: V) -> V {
        let (s, c) = self.angle.sin_cos();
        add(
            add(mul(v, c), mul(cross(self.axis, v), s)),
            mul(self.axis, dot(self.axis, v) * (1.0 - c)),
        )
    }
    fn point(&self, p: V) -> V {
        add(self.dir(mul(p, self.scale)), self.to)
    }
}

#[derive(Clone, Debug)]
pub(super) struct Part {
    pub size: V,
    /// Whether each tool adds, and the tool, in the order applied.
    pub tools: Vec<(bool, Prim)>,
}

/// A plane as its outward normal and offset.
type Flat = (V, f64);

#[derive(Clone, Copy, Debug)]
pub(super) struct Ask {
    pub pull: V,
    pub at: V,
    pub normal: V,
    pub angle: f64,
}

impl Part {
    /// x+, x-, y+, y-, z+, z-.
    pub(super) fn planes(&self) -> [Flat; 6] {
        let [a, b, c] = self.size;
        [
            ([1.0, 0.0, 0.0], a),
            ([-1.0, 0.0, 0.0], 0.0),
            ([0.0, 1.0, 0.0], b),
            ([0.0, -1.0, 0.0], 0.0),
            ([0.0, 0.0, 1.0], c),
            ([0.0, 0.0, -1.0], 0.0),
        ]
    }
    fn off(&self, planes: &[Flat; 6], p: V) -> (f64, f64) {
        let mut near = f64::INFINITY;
        let mut inside = f64::NEG_INFINITY;
        for (n, d) in planes {
            let o = dot(*n, p) - d;
            near = near.min(o.abs());
            inside = inside.max(o);
        }
        for (adds, tool) in &self.tools {
            let o = tool.off(p);
            near = near.min(o.abs());
            inside = if *adds { inside.min(o) } else { inside.max(-o) };
        }
        (inside, near)
    }
    pub(super) fn body<T: Lane>(&self, s: f64) -> Option<Body<T>> {
        let [a, b, c] = self.size;
        let mut base = slab::<T>(&[&rect((0.0, a * s), (0.0, b * s))], (0.0, c * s));
        for (adds, tool) in &self.tools {
            let (x, y) = (T::finish_raw(base)?, T::finish_raw(tool.body::<T>(s))?);
            base = if *adds {
                let out = topo::union(&x, &y, tol()).ok()?;
                let b: &Body<T> = &out.body()?.body;
                b.clone()
            } else {
                let out = topo::subtract(&x, &y, tol()).ok()?;
                let b: &Body<T> = &out.body()?.body;
                b.clone()
            };
        }
        Some(base)
    }
}

/// [`sweep::test_support::finished`], `None` where it panics.
pub(super) trait FinishRaw: Lane {
    fn finish_raw(body: Body<Self>) -> Option<Done<Self>>;
}
impl<T: Lane> FinishRaw for T {
    fn finish_raw(body: Body<Self>) -> Option<Done<Self>> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            sweep::test_support::finished("a review fixture", body, tol())
        }))
        .ok()
    }
}

/// The wall's plane turned, worked out from the definition alone.
pub(super) fn turned_plane((n, d): Flat, ask: &Ask) -> Option<Flat> {
    let t = cross(n, ask.normal);
    if len(t) < 1e-6 {
        return None;
    }
    let t = unit(t);
    // A point on both planes.
    let m = ask.normal;
    let e = dot(m, ask.at);
    let nm = dot(n, m);
    let det = 1.0 - nm * nm;
    let on = add(mul(n, (d - e * nm) / det), mul(m, (e - d * nm) / det));
    // n' = cos β n + sin β (t × n), n' · pull = sin angle: by scan and bisection.
    let b = cross(t, n);
    let f = |beta: f64| {
        dot(add(mul(n, beta.cos()), mul(b, beta.sin())), ask.pull) - ask.angle.sin()
    };
    let mut best: Option<f64> = None;
    let steps = 720;
    for i in 0..steps {
        let at = |i: i32| (f64::from(i) / f64::from(steps) - 0.5) * core::f64::consts::PI;
        let (mut lo, mut hi) = (at(i), at(i + 1));
        if f(lo) * f(hi) > 0.0 {
            continue;
        }
        for _ in 0..60 {
            let m = 0.5 * (lo + hi);
            if f(lo) * f(m) <= 0.0 { hi = m } else { lo = m }
        }
        if best.is_none_or(|b: f64| lo.abs() < b.abs()) {
            best = Some(lo);
        }
    }
    let beta = best?;
    let n2 = add(mul(n, beta.cos()), mul(b, beta.sin()));
    Some((n2, dot(n2, on)))
}

pub(super) fn draft_of<T: Lane>(ask: &Ask, pose: &Pose) -> Draft<T> {
    let v = |a: V| Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
    let q = pose.point(ask.at);
    Draft {
        pull: UnitVec3::checked(v(pose.dir(ask.pull))),
        neutral: NeutralPlane {
            origin: Point3::new(q[0], q[1], q[2]).map(T::from_f64),
            normal: UnitVec3::checked(v(pose.dir(ask.normal))),
        },
        angle: Angle::radians(T::from_f64(ask.angle)),
    }
}

/// The faces on the plane `flat`, facing its way.
pub(super) fn on_plane<T: Lane>(body: &Body<T>, (n, d): Flat, pose: &Pose) -> Vec<FaceKey> {
    let (at, n) = (pose.point(mul(n, d)), pose.dir(n));
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            topo::face_normal::face_plane(body, f).is_some_and(|p| {
                let m = [mid(p.normal.x), mid(p.normal.y), mid(p.normal.z)];
                let q = [mid(p.origin.x), mid(p.origin.y), mid(p.origin.z)];
                dot(m, n) > 1.0 - 1e-9 && dot(sub(q, at), n).abs() < 1e-6 * pose.scale
            })
        })
        .collect()
}

/// The first point of `n` where the body and the formula part.
pub(super) fn wrong_point<T: Lane>(
    body: &Body<T>,
    part: &Part,
    planes: &[Flat; 6],
    drafted: &[usize],
    pose: &Pose,
    rng: &mut Rng,
    n: usize,
) -> Option<String> {
    let band = Band::linear(tol()).unwrap();
    let mut asked = 0;
    let mut unread = 0;
    for i in 0..20 * n {
        if asked == n {
            break;
        }
        let mut p = [0, 1, 2].map(|k| rng.range(-1.2, part.size[k] + 1.2));
        // Two in three stand near a turned wall, and half of those near a rim.
        if i % 3 > 0 {
            let (n, d) = planes[drafted[i % drafted.len()]];
            if i % 3 == 1 && !part.tools.is_empty() {
                let tool = &part.tools[rng.below(part.tools.len())].1;
                match tool.rim((n, d), rng.range(0.0, 1.0)) {
                    Some(q) => p = q,
                    None => continue,
                }
                p = add(p, [0, 1, 2].map(|_| rng.range(-0.02, 0.02)));
            } else {
                p = add(p, mul(n, d - dot(n, p) + rng.range(-0.02, 0.02)));
            }
        }
        let (inside, near) = part.off(planes, p);
        if near < 1e-4 {
            continue;
        }
        asked += 1;
        let q = pose.point(p);
        let q = Point3::new(q[0], q[1], q[2]).map(T::from_f64);
        match topo::point_in_solid(body, q, band, tol()) {
            Ok(SolidContainment::In) if inside < 0.0 => {}
            Ok(SolidContainment::Out) if inside > 0.0 => {}
            Ok(got) => return Some(format!("{p:?} reads {got:?}, the formula {inside}")),
            Err(_) => unread += 1,
        }
    }
    if unread * 10 > asked {
        eprintln!("    ({unread} of {asked} points unread)");
    }
    None
}

/// How the rims of `drafted` stand to every other surface: `None` where a
/// rim is lost or comes within `slack`, else a word of the crossings.
fn rims(part: &Part, planes: &[Flat; 6], drafted: &[usize], slack: f64) -> Option<Vec<usize>> {
    const N: usize = 360;
    let mut word = Vec::new();
    for (i, (_, tool)) in part.tools.iter().enumerate() {
        for &w in drafted {
            let hits = (0..N).filter_map(|k| tool.rim(planes[w], k as f64 / N as f64));
            let pts: Vec<V> = hits.collect();
            // A rim that the block holds none of does not count.
            let held = |p: &V| planes.iter().enumerate().all(|(j, (n, d))| j == w || dot(*n, *p) < d + slack);
            if !pts.iter().any(held) {
                word.push(0);
                continue;
            }
            if pts.len() < N {
                return None;
            }
            let mut readings: Vec<Vec<f64>> = Vec::new();
            for (j, (n, d)) in planes.iter().enumerate() {
                if j != w {
                    readings.push(pts.iter().map(|p| dot(*n, *p) - d).collect());
                }
            }
            for (j, (_, other)) in part.tools.iter().enumerate() {
                if j != i {
                    readings.push(pts.iter().map(|p| other.off(*p)).collect());
                }
            }
            // The tool's own flat ends.
            match tool {
                Prim::Cyl { from, to, .. } => {
                    let a = unit(sub(*to, *from));
                    readings.push(pts.iter().map(|p| dot(a, sub(*from, *p))).collect());
                    readings.push(pts.iter().map(|p| dot(a, sub(*p, *to))).collect());
                }
                Prim::Cone { apex, along, len, .. } => {
                    readings.push(pts.iter().map(|p| dot(unit(*along), sub(*p, *apex)) - len).collect());
                }
                Prim::Ball { .. } => {}
            }
            for r in readings {
                let flips: Vec<usize> = (0..N).filter(|&k| (r[k] > 0.0) != (r[(k + 1) % N] > 0.0)).collect();
                if flips.is_empty() && r.iter().any(|x| x.abs() < slack) {
                    return None;
                }
                // Two crossings close by are a graze.
                for (a, &f) in flips.iter().enumerate() {
                    let g = flips[(a + 1) % flips.len()];
                    if (g + N - f) % N < 12 {
                        return None;
                    }
                }
                word.push(flips.len());
            }
        }
    }
    Some(word)
}

/// Whether the part keeps its make-up at every step to the asked angle.
fn sound_by_a_margin(part: &Part, drafted: &[usize], ask: &Ask, slack: f64) -> bool {
    let first = rims(part, &part.planes(), drafted, slack);
    first.is_some()
        && (1..=12).all(|k| {
            let mut planes = part.planes();
            for &w in drafted {
                let step = Ask { angle: ask.angle * f64::from(k) / 12.0, ..*ask };
                match turned_plane(planes[w], &step) {
                    Some(p) => planes[w] = p,
                    None => return false,
                }
            }
            // The block keeps its eight corners' heights apart.
            planes[..4].iter().enumerate().all(|(i, a)| {
                planes[..4].iter().skip(i + 1).all(|b| {
                    dot(a.0, b.0) > -0.5
                        || {
                            // How thick it is between two opposite walls, at both ends.
                            [0.0, part.size[2]].iter().all(|&z| {
                                let c = [part.size[0] / 2.0, part.size[1] / 2.0, z];
                                (a.1 - dot(a.0, c)) + (b.1 - dot(b.0, c)) > 0.3
                            })
                        }
                })
            }) && rims(part, &planes, drafted, slack) == first
        })
}

pub(super) fn arm<T: geom_core::Real>(e: &DraftError<T>) -> String {
    let said = format!("{e:?}");
    let head: String = said.chars().take_while(|c| c.is_alphanumeric()).collect();
    let more = match e {
        DraftError::Undecided { question, source, .. } => format!("/{question:?}/{:?}", source.predicate),
        DraftError::NeighbourUnserved { why, kind, .. } => {
            let w = format!("{why:?}");
            format!("/{kind:?}/{}", w.chars().take(60).collect::<String>())
        }
        DraftError::Restate { error, .. } => {
            let w = format!("{error:?}");
            format!("/{}", w.chars().take(90).collect::<String>())
        }
        DraftError::NotValid { findings } => {
            let w = format!("{findings:?}");
            format!("/{}", w.chars().take(160).collect::<String>())
        }
        DraftError::InterferenceUncertified { refusal, .. } => format!("/{refusal:?}").chars().take(80).collect(),
        _ => String::new(),
    };
    head + &more
}

fn env(name: &str, or: u64) -> u64 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(or)
}

/// A random part, and which of its walls (indices of `planes`) are drafted.
fn random_part(rng: &mut Rng, make: u64) -> (Part, Vec<usize>, &'static str) {
    let size = [4.0, 3.0, 2.0];
    let mut r = |a: f64, b: f64| rng.range(a, b);
    let near_x = |y: f64, z: f64, sy: f64, sz: f64, x: f64| [x, y + sy * (x - 4.0), z + sz * (x - 4.0)];
    match make % 14 {
        // A bore right through, askew.
        0 => {
            let (y, z, a, b, rad) = (r(0.9, 2.1), r(0.6, 1.4), r(-0.15, 0.15), r(-0.1, 0.1), r(0.1, 0.35));
            let t = Prim::Cyl { from: near_x(y, z, a, b, -2.0), to: near_x(y, z, a, b, 7.0), r: rad };
            (Part { size, tools: vec![(false, t)] }, vec![0], "bore")
        }
        // The same through both ends.
        1 => {
            let (y, z, a, b, rad) = (r(0.9, 2.1), r(0.6, 1.4), r(-0.12, 0.12), r(-0.08, 0.08), r(0.1, 0.35));
            let t = Prim::Cyl { from: near_x(y, z, a, b, -3.0), to: near_x(y, z, a, b, 7.0), r: rad };
            (Part { size, tools: vec![(false, t)] }, vec![0, 1], "bore2")
        }
        // A blind pocket, askew.
        2 => {
            let (y, z, a, b, rad, deep) = (r(0.7, 2.3), r(0.5, 1.5), r(-0.5, 0.5), r(-0.5, 0.5), r(0.1, 0.35), r(2.0, 3.6));
            let t = Prim::Cyl { from: near_x(y, z, a, b, deep), to: near_x(y, z, a, b, 7.0), r: rad };
            (Part { size, tools: vec![(false, t)] }, vec![0], "pocket")
        }
        // A boss, askew.
        3 => {
            let (y, z, a, b, rad, out) = (r(0.7, 2.3), r(0.5, 1.5), r(-0.3, 0.3), r(-0.3, 0.3), r(0.1, 0.35), r(4.4, 6.0));
            let t = Prim::Cyl { from: near_x(y, z, a, b, 2.2), to: near_x(y, z, a, b, out), r: rad };
            (Part { size, tools: vec![(true, t)] }, vec![0], "boss")
        }
        // A ball's dimple or bump.
        4 => {
            let t = Prim::Ball { c: [r(3.75, 4.25), r(0.8, 2.2), r(0.6, 1.4)], r: r(0.3, 0.55) };
            let adds = r(0.0, 1.0) > 0.5;
            (Part { size, tools: vec![(adds, t)] }, vec![0], if adds { "bump" } else { "dimple" })
        }
        // A cone, opening outward or inward.
        5 => {
            let out = r(0.0, 1.0) > 0.5;
            let (a, b) = (r(-0.2, 0.2), r(-0.2, 0.2));
            let (apex, along, slope) = if out {
                ([r(2.6, 3.4), r(1.0, 2.0), r(0.8, 1.2)], [1.0, a, b], r(0.2, 0.5))
            } else {
                ([r(5.0, 6.0), r(1.0, 2.0), r(0.8, 1.2)], [-1.0, a, b], r(0.1, 0.2))
            };
            let t = Prim::Cone { apex, along, slope, len: 3.0 };
            (Part { size, tools: vec![(false, t)] }, vec![0], if out { "cone-out" } else { "cone-in" })
        }
        // A channel in the top, askew.
        6 => {
            let (y, z, a, b, rad) = (r(1.0, 2.0), r(1.7, 2.2), r(-0.2, 0.2), r(-0.06, 0.06), r(0.35, 0.6));
            let t = Prim::Cyl { from: near_x(y, z, a, b, -3.0), to: near_x(y, z, a, b, 7.0), r: rad };
            (Part { size, tools: vec![(false, t)] }, vec![0], "channel")
        }
        // An upright notch in the wall: the old edges are rulings.
        7 => {
            let (a, b) = if r(0.0, 1.0) > 0.4 { (0.0, 0.0) } else { (r(-0.05, 0.05), r(-0.1, 0.1)) };
            let (x, y, rad) = (r(3.8, 4.25), r(1.0, 2.0), r(0.35, 0.6));
            let t = Prim::Cyl { from: [x - a * 2.0, y - b * 2.0, -1.0], to: [x + a * 2.0, y + b * 2.0, 3.0], r: rad };
            (Part { size, tools: vec![(false, t)] }, vec![0], "notch")
        }
        // A hole into an upright edge: two drafted walls at one bore.
        8 => {
            let (z, rad, a, b) = (r(0.6, 1.4), r(0.15, 0.4), r(-0.3, 0.3), r(-0.2, 0.2));
            let at = |d: f64| [4.0 + d * (1.0 + a), 3.0 + d * (1.0 - a), z + b * d];
            let t = Prim::Cyl { from: at(-0.9), to: at(2.0), r: rad };
            (Part { size, tools: vec![(false, t)] }, vec![0, 2], "edge-hole")
        }
        // A ball at an upright edge.
        9 => {
            let t = Prim::Ball { c: [4.0 + r(-0.15, 0.15), 3.0 + r(-0.15, 0.15), r(0.7, 1.3)], r: r(0.3, 0.55) };
            (Part { size, tools: vec![(r(0.0, 1.0) > 0.5, t)] }, vec![0, 2], "edge-ball")
        }
        // An upright round at a corner of the block, not smooth: a boss on both walls.
        10 => {
            let (x, y, rad) = (4.0 - r(0.1, 0.3), 3.0 - r(0.1, 0.3), r(0.5, 0.7));
            let t = Prim::Cyl { from: [x, y, -1.0], to: [x, y, 3.0], r: rad };
            (Part { size, tools: vec![(false, t)] }, vec![0, 2], "edge-notch")
        }
        // A tube standing on the wall: a boss with a bore down it.
        11 => {
            let (y, z, a, b, rad, out) = (r(0.8, 2.2), r(0.6, 1.4), r(-0.2, 0.2), r(-0.2, 0.2), r(0.25, 0.4), r(5.0, 6.0));
            let boss = Prim::Cyl { from: near_x(y, z, a, b, 2.2), to: near_x(y, z, a, b, out), r: rad };
            let bore = Prim::Cyl { from: near_x(y, z, a, b, -3.0), to: near_x(y, z, a, b, 8.0), r: rad * r(0.4, 0.8) };
            (Part { size, tools: vec![(true, boss), (false, bore)] }, vec![0], "tube")
        }
        // A cone's groove in the top.
        12 => {
            let t = Prim::Cone { apex: [r(4.4, 6.0), r(1.2, 1.8), 2.0 + r(-0.05, 0.05)], along: [-1.0, r(-0.1, 0.1), r(-0.05, 0.05)], slope: r(0.15, 0.3), len: 8.0 };
            (Part { size, tools: vec![(false, t)] }, vec![0], "cone-groove")
        }
        // Two holes in one wall.
        _ => {
            let (z, a, b) = (r(0.6, 1.4), r(-0.3, 0.3), r(-0.3, 0.3));
            let (ra, rb) = (r(0.1, 0.3), r(0.1, 0.3));
            let one = Prim::Cyl { from: near_x(0.9, z, a, 0.0, 2.8), to: near_x(0.9, z, a, 0.0, 7.0), r: ra };
            let two = Prim::Cyl { from: near_x(2.0, 1.0, b, a / 2.0, 2.8), to: near_x(2.0, 1.0, b, a / 2.0, 7.0), r: rb };
            (Part { size, tools: vec![(false, one), (false, two)] }, vec![0], "two-holes")
        }
    }
}

fn random_ask(rng: &mut Rng, level: bool) -> Ask {
    let mut r = |a: f64, b: f64| rng.range(a, b);
    let z0 = r(-0.0, 2.0);
    let big = r(0.0, 1.0);
    let angle = if big < 0.25 { r(-0.5, 0.5) } else { r(-9.0, 9.0) } * if big > 0.85 { 3.0 } else { 1.0 };
    let tilt = if level { 0.0 } else { 0.12 };
    Ask {
        pull: unit([r(-tilt, tilt), r(-tilt, tilt), 1.0]),
        at: [r(1.0, 3.0), 1.5, z0],
        normal: unit([r(-tilt, tilt), r(-tilt, tilt), 1.0]),
        angle: angle * DEG,
    }
}

fn random_pose(rng: &mut Rng, home: bool) -> Pose {
    if home {
        return Pose::HOME;
    }
    let mut r = |a: f64, b: f64| rng.range(a, b);
    Pose {
        axis: unit([r(-1.0, 1.0), r(-1.0, 1.0), r(0.05, 1.0)]),
        angle: r(-3.0, 3.0),
        to: [r(-20.0, 20.0), r(-20.0, 20.0), r(-20.0, 20.0)],
        scale: [0.05, 1.0, 1.0, 30.0][(r(0.0, 4.0) as usize).min(3)],
    }
}

fn fuzz<T: Lane>(name: &str, count: u64) {
    let seed = env("REVIEW_SEED", 1);
    let only = std::env::var("REVIEW_MAKE").ok().and_then(|s| s.parse::<u64>().ok());
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = 0;
    let started = std::time::Instant::now();
    let budget = env("REVIEW_SECS", 1200);
    for case in 0..count {
        if started.elapsed().as_secs() > budget {
            println!("{name}: stopped at case {case}");
            break;
        }
        if std::env::var("REVIEW_ONLY").is_ok_and(|only| only.parse::<u64>().ok() != Some(case)) {
            continue;
        }
        let mut rng = Rng::from_seed(seed * 1_000_003 + case);
        let (part, drafted, kind) = random_part(&mut rng, only.unwrap_or(case));
        let ask = random_ask(&mut rng, case % 3 == 0);
        let pose = random_pose(&mut rng, case % 4 == 0);
        let Some(body) = part.body::<T>(pose.scale) else {
            *tally.entry(format!("{kind}: fixture unbuilt")).or_default() += 1;
            continue;
        };
        let body = if pose.angle == 0.0 { body } else { moved(&body, pose.axis, pose.angle, pose.to) };
        let Some(operand) = T::finish_raw(body) else {
            *tally.entry(format!("{kind}: fixture unposed")).or_default() += 1;
            continue;
        };
        let flats = part.planes();
        let faces: Vec<Vec<FaceKey>> = drafted.iter().map(|&w| on_plane(&operand, flats[w], &pose)).collect();
        if faces.iter().any(Vec::is_empty) {
            *tally.entry(format!("{kind}: wall gone")).or_default() += 1;
            continue;
        }
        let mut planes = flats;
        let mut can = true;
        for &w in &drafted {
            match turned_plane(flats[w], &ask) {
                Some(p) => planes[w] = p,
                None => can = false,
            }
        }
        let sound = can && sound_by_a_margin(&part, &drafted, &ask, 0.03);
        let walls: Vec<FaceKey> = faces.concat();
        let was = keys::<T>(&operand);
        let run = |walls: &[FaceKey], ask: &Ask| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                draft_faces(&operand, walls, draft_of(ask, &pose), tol())
            }))
        };
        let t = std::time::Instant::now();
        let out = run(&walls, &ask);
        let took = t.elapsed().as_secs_f64();
        let told = |what: &str, more: &str| {
            println!("!! {name} case {case} {kind} {what}: {more}\n   {part:?}\n   walls {drafted:?} {ask:?}\n   {pose:?} [{took:.1}s]");
        };
        match out {
            Err(_) => {
                bad += 1;
                told("PANIC", "");
            }
            Ok(Ok(got)) => {
                *tally.entry(format!("{kind}: served{}", if sound { "" } else { " (near)" })).or_default() += 1;
                if keys::<T>(&got.body) != was {
                    bad += 1;
                    told("KEYS", "");
                }
                if !can {
                    bad += 1;
                    told("SERVED WHERE NO PLANE", "");
                } else if let Some(w) = wrong_point::<T>(&got.body, &part, &planes, &drafted, &pose, &mut rng, 90) {
                    bad += 1;
                    told("WRONG BODY", &w);
                }
            }
            Ok(Err(e)) => {
                *tally.entry(format!("{kind}: {} {}", if sound { "REFUSED-SOUND" } else { "refused" }, arm(&e))).or_default() += 1;
                if sound {
                    told("REFUSED THOUGH SOUND", &format!("{e}\n   {}", arm(&e)));
                }
                let site = e.site();
                if faces.len() == 1 && !walls.iter().any(|w| site.contains(&topo::EntityId::Face(*w))) {
                    told("WALL NOT NAMED", &format!("{e}"));
                }
                if faces.len() == 2 {
                    let alone: Vec<bool> = faces.iter().map(|f| matches!(run(f, &ask), Ok(Ok(_)))).collect();
                    if alone[0] != alone[1] {
                        let fault = &faces[usize::from(alone[0])];
                        if !fault.iter().any(|w| site.contains(&topo::EntityId::Face(*w))) {
                            told("OTHER WALL NAMED", &format!("{e}"));
                        }
                    }
                }
                if e.to_string().contains("angle nearer to zero") {
                    let small = Ask { angle: ask.angle * 0.01, ..ask };
                    // At a tilted pull the wall's own angle is not zero.
                    if case % 3 == 0 && !matches!(run(&walls, &small), Ok(Ok(_))) {
                        told("WAY THROUGH FAILS", &format!("{e}"));
                    }
                }
            }
        }
    }
    println!("---- {name}, eps {:e}, seed {seed}, {:.0}s", tol().eps(), started.elapsed().as_secs_f64());
    for (k, v) in &tally {
        println!("{v:6} {k}");
    }
    assert_eq!(bad, 0, "wrong bodies or panics");
}

#[test]
#[ignore = "a review probe"]
fn review_fuzz_f64() {
    fuzz::<f64>("f64", env("REVIEW_CASES", 240));
}

#[test]
#[ignore = "a review probe"]
fn review_fuzz_interval() {
    fuzz::<Interval>("Interval", env("REVIEW_CASES", 60));
}

// ---- The closed-form roots. ----

fn hull(a: f64, b: f64) -> Interval {
    use geom_core::{Real as _, SpanLocate as _};
    Interval::from_f64(a.min(b)).enclosure_hull(Interval::from_f64(a.max(b)))
}

/// Circles and ellipses in every pose against a plane, and round surfaces
/// against a line: the root the `way` names, held to a bisection.
#[test]
#[ignore = "a review probe"]
fn review_closed_roots() {
    use geom::{Circle, Curve3, Ellipse, Frame, Line, Surface};
    use geom_core::{Real, Sign, Size};
    use topo::review_hooks as h;
    let mut rng = Rng::from_seed(env("REVIEW_SEED", 1));
    let n = Interval::from_f64;
    let iv = |v: V| Vec3::new(v[0], v[1], v[2]).map(n);
    let ip = |v: V| Point3::new(v[0], v[1], v[2]).map(n);
    let (mut worst, mut wrong, mut asked, mut full) = (0.0_f64, 0, 0, 0);
    for case in 0..6000_i32 {
        let mut r = |a: f64, b: f64| rng.range(a, b);
        let axis = unit([r(-1.0, 1.0), r(-1.0, 1.0), r(-1.0, 1.0)]);
        let (u, v) = off_axis(axis);
        let c = [r(-3.0, 3.0), r(-3.0, 3.0), r(-3.0, 3.0)];
        let ra = 10f64.powf(r(-1.5, 1.5));
        let rb = if case % 2 == 0 { ra } else { ra * r(0.05, 1.0) };
        let at = |t: f64| add(c, add(mul(u, ra * t.cos()), mul(v, rb * t.sin())));
        // The plane's normal: at a set phase of the conic, exact quarters included.
        let phase = f64::from(case % 24) * core::f64::consts::PI / 12.0;
        let lean = r(-1.2, 1.2);
        let m = unit(add(
            mul(add(mul(u, phase.cos()), mul(v, phase.sin())), lean.cos()),
            mul(axis, lean.sin()),
        ));
        let (a, b) = (dot(m, mul(u, ra)), dot(m, mul(v, rb)));
        let amp = a.hypot(b);
        // Near a touch in one of four.
        let k = amp * match case % 4 { 0 => 1.0 - 10f64.powf(r(-7.0, -2.0)), 1 => -1.0 + 10f64.powf(r(-7.0, -2.0)), _ => r(-0.98, 0.98) };
        let q = add(c, mul(m, k));
        let f = |t: f64| dot(m, sub(at(t), q));
        let phi = b.atan2(a);
        let half = (k / amp).acos();
        let (mu, mv) = off_axis(m);
        let _ = mv;
        let plane = Surface::Plane { frame: Frame::new(ip(q), iv(m), iv(mu)) };
        let frame = Frame::new(ip(c), iv(axis), iv(u));
        let conic = if case % 2 == 0 {
            Curve3::Circle(Circle::new(frame, Size::fixture(n(ra))))
        } else {
            Curve3::Ellipse(Ellipse::new(frame, Size::fixture(n(ra)), Size::fixture(n(rb))))
        };
        for (sign, root) in [(Sign::Positive, phi - half), (Sign::Negative, phi + half)] {
            let turns = [-2.0, -1.0, 0.0, 1.0, 3.0][case as usize % 5] * core::f64::consts::TAU;
            let want = root + turns;
            assert!(f(want).abs() < 1e-9 * (1.0 + amp));
            let rises = f(want + 1e-7) > f(want - 1e-7);
            assert_eq!(rises, sign == Sign::Positive, "{case}");
            let slack = 0.4 * half.min(core::f64::consts::PI - half).min(1e-3);
            asked += 1;
            let got = h::conic(&plane, &conic, hull(want - slack, want + slack), sign).unwrap();
            let tight = 1e-11 / half.sin();
            if got.lo() > want + tight || got.hi() < want - tight {
                wrong += 1;
                println!("conic {case} {sign:?}: {got:?} is not {want}");
            }
            worst = worst.max((got.hi() - got.lo()) * half.sin());
            // The whole reading, from a seed a little off.
            let band = Band::linear(tol()).unwrap();
            let seed = n(want + 0.3 * slack);
            match h::root(&plane, &conic, seed, (seed - n(0.5), seed + n(0.5)), band) {
                Ok(Ok(got)) if got.lo() <= want + tight && got.hi() >= want - tight => full += 1,
                Ok(Ok(got)) => { wrong += 1; println!("root {case} {sign:?}: {got:?} is not {want}") }
                _ => {}
            }
        }
        // A line through a cylinder or a sphere, near-tangent in some.
        let e = unit([r(-1.0, 1.0), r(-1.0, 1.0), r(-1.0, 1.0)]);
        let sphere = case % 2 == 1;
        let flat = |w: V| if sphere { w } else { sub(w, mul(axis, dot(w, axis))) };
        let run = len(flat(e));
        if run < 0.05 { continue; }
        let side = unit(cross(flat(e), if sphere { u } else { axis }));
        let miss = ra * if case % 4 < 2 { 1.0 - 10f64.powf(r(-7.0, -2.0)) } else { r(-0.98, 0.98) };
        let from = add(add(c, mul(side, miss)), mul(e, r(-3.0, 3.0)));
        let line = Curve3::Line(Line { origin: ip(from), dir: UnitVec3::checked(iv(e)) });
        let g = |t: f64| len(flat(sub(add(from, mul(e, t)), c))) - ra;
        let middle = -dot(flat(sub(from, c)), flat(e)) / (run * run);
        let chord = (ra * ra - miss * miss).sqrt() / run;
        let round = if sphere {
            Surface::Sphere { frame: Frame::new(ip(c), iv(axis), iv(u)), radius: geom::Radius::fixture_at(ra, tol()) }
        } else {
            Surface::Cylinder { frame: Frame::new(ip(c), iv(axis), iv(u)), radius: geom::Radius::fixture_at(ra, tol()) }
        };
        for (sign, want) in [(Sign::Positive, middle + chord), (Sign::Negative, middle - chord)] {
            asked += 1;
            assert!(g(want).abs() < 1e-7);
            assert_eq!(g(want + 1e-3 * chord) > g(want - 1e-3 * chord), sign == Sign::Positive);
            let got = h::round(&round, &line, sign).unwrap();
            let tight = 1e-10 * ra * ra / chord;
            if got.lo() > want + tight || got.hi() < want - tight {
                wrong += 1;
                println!("round {case} {sign:?}: {got:?} is not {want}");
            }
            let band = Band::linear(tol()).unwrap();
            let seed = n(want + 0.1 * chord);
            match h::root(&round, &line, seed, (seed - n(1.0), seed + n(1.0)), band) {
                Ok(Ok(got)) if got.lo() <= want + tight && got.hi() >= want - tight => full += 1,
                Ok(Ok(got)) => { wrong += 1; println!("root round {case} {sign:?}: {got:?} is not {want}") }
                _ => {}
            }
        }
    }
    println!("closed roots at {:e}: {asked} asked, {wrong} wrong, {full} read whole, widest conic {worst:e}", tol().eps());
    assert_eq!(wrong, 0);
}

// ---- Named cases. ----

fn say<T: Lane>(label: &str, part: &Part, drafted: &[usize], ask: Ask) -> bool {
    let body = part.body::<T>(1.0).expect("the fixture builds");
    let operand = T::finish_raw(body).expect("the fixture finishes");
    let flats = part.planes();
    let faces: Vec<Vec<FaceKey>> = drafted.iter().map(|&w| on_plane(&operand, flats[w], &Pose::HOME)).collect();
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        draft_faces(&operand, &faces.concat(), draft_of(&ask, &Pose::HOME), tol())
    }));
    let deg = ask.angle / DEG;
    match out {
        Err(_) => { println!("{label} at {deg}: PANIC"); false }
        Ok(Ok(got)) => {
            let mut planes = flats;
            for &w in drafted {
                planes[w] = turned_plane(flats[w], &ask).unwrap();
            }
            let mut rng = Rng::from_seed(5);
            let wrong = wrong_point::<T>(&got.body, part, &planes, drafted, &Pose::HOME, &mut rng, 400);
            println!("{label} at {deg}: served, {}", wrong.as_deref().unwrap_or("right"));
            wrong.is_none()
        }
        Ok(Err(e)) => {
            let which: Vec<String> = faces.iter().zip(drafted).filter(|(f, _)| f.iter().any(|w| e.site().contains(&topo::EntityId::Face(*w)))).map(|(_, w)| format!("wall {w}")).collect();
            println!("{label} at {deg}: names {which:?}, {} :: {e}", arm(&e));
            true
        }
    }
}

fn level(z0: f64, degrees: f64) -> Ask {
    Ask { pull: [0.0, 0.0, 1.0], at: [0.0, 0.0, z0], normal: [0.0, 0.0, 1.0], angle: degrees * DEG }
}

/// Grooves and pockets whose cone comes to its point past the old wall.
#[test]
#[ignore = "a review probe"]
fn review_past_an_apex() {
    let size = [4.0, 3.0, 2.0];
    let groove = Part { size, tools: vec![(false, Prim::Cone { apex: [5.0, 1.5, 2.0], along: [-1.0, 0.0, 0.0], slope: 0.2, len: 7.0 })] };
    let hole = Part { size, tools: vec![(false, Prim::Cone { apex: [4.8, 1.5, 1.3], along: [-1.0, 0.0, 0.0], slope: 0.12, len: 7.0 })] };
    let inside = Part { size, tools: vec![(false, Prim::Cone { apex: [3.5, 1.5, 1.4], along: [1.0, 0.0, 0.0], slope: 0.3, len: 3.0 })] };
    let mut good = true;
    for d in [-10.0, -20.0, -25.0, -26.5, -26.565051177, -26.6, -28.0, -30.0, -40.0, -50.0] {
        good &= say::<f64>("groove", &groove, &[0], level(0.0, d));
        good &= say::<f64>("cone hole", &hole, &[0], level(0.0, d));
    }
    for d in [10.0, 15.0, 19.0, 19.6, 20.0, 25.0, 40.0, 60.0] {
        good &= say::<f64>("cone pocket", &inside, &[0], level(0.0, d));
    }
    assert!(good);
}

/// Which wall a refusal of the finishing gate names, where one of two is at fault.
#[test]
#[ignore = "a review probe"]
fn review_which_wall_the_gate_names() {
    let size = [4.0, 3.0, 2.0];
    // A bore through both ends, and a slot across it by one of them.
    for (x, fault) in [(3.75, 0), (0.25, 1)] {
        let bore = Prim::Cyl { from: [-1.0, 1.5, 1.0], to: [5.0, 1.5, 1.0], r: 0.4 };
        // A small round cross-hole, which opens at the side walls.
        let slot = Prim::Cyl { from: [x, -1.0, 1.0], to: [x, 4.0, 1.0], r: 0.05 };
        let part = Part { size, tools: vec![(false, bore), (false, slot)] };
        for d in [2.0, 14.0, 25.0, 35.0] {
            say::<f64>(&format!("cross-hole by wall {fault}, both drafted"), &part, &[0, 1], level(0.0, d));
            say::<f64>(&format!("cross-hole by wall {fault}, drafted other way round"), &part, &[1, 0], level(0.0, d));
            say::<f64>(&format!("cross-hole by wall {fault}, wall 0"), &part, &[0], level(0.0, d));
            say::<f64>(&format!("cross-hole by wall {fault}, wall 1"), &part, &[1], level(0.0, d));
        }
    }
    // A ball on an upright edge with its poles along y: one is on the wall
    // x = 4, and drafting that wall alone uncovers it.
    for tilt in [false, true] {
        let ball = sweep::test_support::ball_poled_z(0.4, Vec3::new(4.0, 2.8, 1.0), tol());
        let base = slab::<f64>(&[&rect((0.0, 4.0), (0.0, 3.0))], (0.0, 2.0));
        let (x, y) = (<f64 as FinishRaw>::finish_raw(base).unwrap(), <f64 as FinishRaw>::finish_raw(ball).unwrap());
        let cut = topo::subtract(&x, &y, tol()).unwrap();
        let body: &Body<f64> = &cut.body().unwrap().body;
        let operand = <f64 as FinishRaw>::finish_raw(body.clone()).unwrap();
        let flats = Part { size, tools: vec![] }.planes();
        let [a, b] = [0, 2].map(|w| on_plane(&operand, flats[w], &Pose::HOME)[0]);
        for (label, walls) in [("x", vec![a]), ("y", vec![b]), ("x y", vec![a, b]), ("y x", vec![b, a])] {
            let ask = level(if tilt { 1.0 } else { 0.0 }, 3.0);
            match draft_faces(&operand, &walls, draft_of(&ask, &Pose::HOME), tol()) {
                Ok(_) => println!("ball, z0 {}: {label} served", ask.at[2]),
                Err(e) => println!("ball, z0 {}: {label} refused, names x {} y {}: {e}", ask.at[2],
                    e.site().contains(&topo::EntityId::Face(a)), e.site().contains(&topo::EntityId::Face(b))),
            }
        }
    }
}

/// A wall into a round that misses smoothness by a hair.
#[test]
#[ignore = "a review probe"]
fn review_near_a_fillet() {
    let quarter = (core::f64::consts::PI / 8.0).tan();
    for miss in [0.2, 0.05, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10, 0.0] {
        for (word, bulge) in [("sharp", quarter * (1.0 - miss)), ("over", quarter * (1.0 + miss))] {
            let at = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
            let outline = vec![at(0.0, 0.0, 0.0), at(4.0, 0.0, 0.0), at(4.0, 2.5, bulge), at(3.5, 3.0, 0.0), at(0.0, 3.0, 0.0)];
            let made = std::panic::catch_unwind(|| {
                extruded(sweep::test_support::sketch_at(0.0), vec![profile::test_support::bulge_loop(outline)], 2.0, tol())
            });
            let Some(operand) = made.ok().and_then(<f64 as FinishRaw>::finish_raw) else {
                println!("{word} {miss:e}: unbuilt");
                continue;
            };
            let wall = on_plane(&operand, ([1.0, 0.0, 0.0], 4.0), &Pose::HOME);
            for d in [2.0, -2.0, 0.01] {
                match draft_faces(&operand, &wall, draft_of(&level(0.0, d), &Pose::HOME), tol()) {
                    Ok(got) => {
                        let v = topo::mass_properties(&got.body, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure.volume_bracket();
                        println!("{word} {miss:e} at {d}: served, volume [{}, {}]", v.lo(), v.hi());
                    }
                    Err(e) => println!("{word} {miss:e} at {d}: {} :: {e}", arm(&e)),
                }
            }
        }
    }
}

/// A level bore right through, one wall leaning in: sound until the wall
/// reaches the other end.
fn steep<T: Lane>() {
    let size = [4.0, 3.0, 2.0];
    for r in [0.1, 0.4] {
        let bore = Part { size, tools: vec![(false, Prim::Cyl { from: [-3.0, 1.5, 1.0], to: [7.0, 1.5, 1.0], r })] };
        for d in [10.0, 20.0, 25.0, 28.0, 30.0, 32.0, 35.0, 40.0, 45.0, -20.0, -28.0, -35.0, -45.0] {
            say::<T>(&format!("level bore {r}"), &bore, &[0], level(1.0, d));
        }
        for slope in [0.2, 0.5, 1.0] {
            let t = Prim::Cyl { from: [2.6, 1.5 - 1.4 * slope, 1.0], to: [7.0, 1.5 + 3.0 * slope, 1.0], r };
            let part = Part { size, tools: vec![(false, t)] };
            for d in [2.0, 5.0, 10.0, 15.0, 20.0, -2.0, -5.0, -10.0, -15.0] {
                say::<T>(&format!("pocket {r} aside {slope}"), &part, &[0], level(1.0, d));
            }
        }
    }
}

/// Holes and bosses that lean by `lean` in the wall, at small to ordinary
/// angles: each is sound.
fn small<T: Lane>() {
    for lean in [0.0, 0.05, 0.145, 0.3, 0.6] {
        for r in [0.15, 0.26, 0.5] {
            for (name, sub) in [("hole", true), ("boss", false)] {
                let (y, z) = (1.5, 1.0);
                let prim = if sub {
                    Prim::Cyl { from: [-2.0, y - 6.0 * lean, z], to: [7.0, y + 3.0 * lean, z], r }
                } else {
                    Prim::Cyl { from: [3.0, y - lean, z], to: [5.0, y + lean, z], r }
                };
                if sub && lean > 0.05 {
                    // A blind one, so that the far end stays in the block.
                    let prim = Prim::Cyl { from: [2.6, y - 1.4 * lean, z], to: [7.0, y + 3.0 * lean, z], r };
                    let part = Part { size: [4.0, 3.0, 2.0], tools: vec![(false, prim)] };
                    for d in [0.01, 0.1, 0.5, 1.0, 2.0, 3.0, 5.0, 8.0, -0.1, -1.0, -3.0] {
                        say::<T>(&format!("small {name} lean {lean} r {r}"), &part, &[0], level(0.7, d));
                    }
                    continue;
                }
                let part = Part { size: [4.0, 3.0, 2.0], tools: vec![(!sub, prim)] };
                for d in [0.01, 0.1, 0.5, 1.0, 2.0, 3.0, 5.0, 8.0, -0.1, -1.0, -3.0] {
                    say::<T>(&format!("small {name} lean {lean} r {r}"), &part, &[0], level(0.7, d));
                }
            }
        }
    }
}

/// A level bore of radius `r` square to the wall, the pivot `off` above its
/// axis: the angles refused.
fn plain_hole<T: Lane>() {
    for r in [0.25, 0.5] {
        for off in [0.0, 0.3, 1.0] {
            let bore = Part { size: [4.0, 3.0, 2.0], tools: vec![(false, Prim::Cyl { from: [-3.0, 1.5, 1.0], to: [7.0, 1.5, 1.0], r })] };
            for d in [0.25, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0] {
                say::<T>(&format!("plain r {r} off {off}"), &bore, &[0], level(1.0 + off, d));
            }
        }
    }
}

/// Two blind pockets whose axes cross `ahead` of the old wall: a wall that
/// moves out past the crossing has rims that stand apart again, over two
/// walls that cross.
fn crossing<T: Lane>() {
    for ahead in [0.25, 0.4] {
        for r in [0.06, 0.1] {
            let tool = |side: f64| {
                let at = |x: f64| [x, 1.5 + side * 1.2 * (4.0 + ahead - x), 1.0];
                Prim::Cyl { from: at(3.3), to: at(6.5), r }
            };
            let part = Part { size: [4.0, 3.0, 2.0], tools: vec![(false, tool(1.0)), (false, tool(-1.0))] };
            for d in [-3.0, -6.0, -10.0, -14.0, -20.0, -25.0, -30.0, -36.0, -42.0] {
                if std::env::var("REVIEW_ONLY").is_ok_and(|only| only.parse::<f64>().ok() != Some(d)) {
                    continue;
                }
                say::<T>(&format!("crossing {ahead} r {r}"), &part, &[0], level(0.0, d));
            }
        }
    }
}

/// One blind pocket leaning `lean` aside: how each angle is answered.
fn lone_lean<T: Lane>() {
    for lean in [0.0, 0.3, 0.6, 0.9, 1.2, -1.2] {
        for r in [0.06, 0.1, 0.3] {
            let at = |x: f64| [x, 1.5 + lean * (x - 4.0), 1.0];
            let part = Part { size: [4.0, 3.0, 2.0], tools: vec![(false, Prim::Cyl { from: at(3.3), to: at(6.5), r })] };
            for d in [-3.0, -6.0, -8.0, -10.0, -14.0, 3.0, 6.0, 8.0, 10.0] {
                say::<T>(&format!("lone lean {lean} r {r}"), &part, &[0], level(0.0, d));
            }
        }
    }
}

#[test]
#[ignore = "a review probe"]
fn review_lone_f64() {
    lone_lean::<f64>();
}

#[test]
#[ignore = "a review probe"]
fn review_lone_interval() {
    lone_lean::<Interval>();
}

#[test]
#[ignore = "a review probe"]
fn review_crossing_f64() {
    crossing::<f64>();
}

#[test]
#[ignore = "a review probe"]
fn review_plain_f64() {
    plain_hole::<f64>();
}

#[test]
#[ignore = "a review probe"]
fn review_plain_interval() {
    plain_hole::<Interval>();
}

#[test]
#[ignore = "a review probe"]
fn review_small_f64() {
    small::<f64>();
}

#[test]
#[ignore = "a review probe"]
fn review_steep_f64() {
    steep::<f64>();
}

/// Where a hole's rim meets the top edge, a pocket's floor and another
/// rim, either side of the angle worked out by hand.
fn thresholds<T: Lane>() {
    let size = [4.0, 3.0, 2.0];
    let mut good = true;
    // A level bore of radius r at height h, outward lean, wall pivoting at
    // z0: the rim is the bore's own section, and stays at its height. So
    // take a climbing one: its top ruling reaches z = 2 at x*.
    let (r, slope) = (0.3, 0.5_f64);
    let climb = Part { size, tools: vec![(false, Prim::Cyl { from: [3.0, 1.5, 0.9], to: [8.0, 1.5, 0.9 + 5.0 * slope], r })] };
    // Top ruling: z = 0.9 + slope (x − 3) + r √(1 + slope²).
    let x = 3.0 + (2.0 - 0.9 - r * (1.0 + slope * slope).sqrt()) / slope;
    let top = -((x - 4.0) / 2.0).atan() / DEG;
    // A pocket's floor at x = 3.8, the wall reaching its top at z = 1.8.
    let pocket = Part { size, tools: vec![(false, Prim::Cyl { from: [3.8, 1.5, 1.5], to: [8.0, 1.5, 1.5], r })] };
    let floor = (0.2 / 1.8_f64).atan() / DEG;
    // Two level holes side by side, one turning toward the other: rims
    // meet where the axes are r1 + r2 / cos apart, in y.
    let (a, k) = (0.2, 0.6_f64);
    let pair = Part { size, tools: vec![
        (false, Prim::Cyl { from: [3.2, 1.0, 1.0], to: [8.0, 1.0, 1.0], r: a }),
        (false, Prim::Cyl { from: [3.4, 1.9 + 0.6 * k, 1.0], to: [4.6, 1.9 - 0.6 * k, 1.0], r: a }),
    ] };
    let xm = 4.0 + (1.9 - 1.0 - a - a * (1.0 + k * k).sqrt()) / k;
    let meet = -((xm - 4.0) / 1.0).atan() / DEG;
    println!("thresholds: top {top}, floor {floor}, meet {meet}");
    for (label, part, at) in [("climb", &climb, top), ("floor", &pocket, floor), ("pair", &pair, meet)] {
        for off in [-3.0, -0.3, -1e-2, -1e-4, -1e-6, -1e-8, -1e-10, 0.0, 1e-10, 1e-8, 1e-6, 1e-4, 1e-2, 0.3, 3.0, 9.0] {
            // Past the threshold where `off` is positive.
            good &= say::<T>(&format!("{label} {off:+e}"), part, &[0], level(0.0, at + at.signum() * off));
        }
    }
    assert!(good);
}

#[test]
#[ignore = "a review probe"]
fn review_thresholds_f64() {
    thresholds::<f64>();
}

#[test]
#[ignore = "a review probe"]
fn review_thresholds_interval() {
    thresholds::<Interval>();
}
