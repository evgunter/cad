//! **The order that is shown is the exact one** ([`super`]), of drawn pairs
//! of carriers of every kind, against exact arithmetic on the numbers they
//! are stored by.

#![allow(clippy::unwrap_used)]

use geom::{Cone, ConeSlope, Frame, Radius, RingTorus, SectionAxes, SpheroidRadii, Surface};
use geom_brep::curve_face::line_quadric::{
    ConeRoots, WallRoots, line_cone_roots, line_elliptic_roots, line_sphere_roots,
    line_spheroid_roots, line_wall_roots,
};
use geom_brep::{FaceSense, ScalarLanes};
use geom_core::exact::Dyadic;
use geom_core::k_stats::decide;
use geom_core::{Band, Interval, Tol, UnitVec3, Vec3};
use std::cmp::Ordering;
use test_utils::fuzz::Rng;

use super::super::SolidPointRead;
use super::super::torus_ray::TorusRay;
use super::*;
use crate::construction::FaceSurface;
use crate::props::AtRestPolicy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Plane,
    Sphere,
    Spheroid,
    Cylinder,
    Elliptic,
    Cone,
    Torus,
    /// A cone one of whose generators the ray runs parallel to, or within a
    /// rounding of it, so that it crosses the double cone once. Not one of
    /// [`KINDS`]: its rows name it.
    Generator,
}

const KINDS: [Kind; 7] = [
    Kind::Plane,
    Kind::Sphere,
    Kind::Spheroid,
    Kind::Cylinder,
    Kind::Elliptic,
    Kind::Cone,
    Kind::Torus,
];

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A carrier whose axis is a world axis, so that its frame is stored as it
/// is.
#[derive(Clone, Copy, Debug)]
struct Carrier {
    kind: Kind,
    /// Which world axis its own is, and where it is held.
    about: usize,
    origin: Point3<f64>,
    /// Its radius (a tube's, for the torus), and the other: the spine's, the
    /// longer semi-axis, the polar radius.
    size: (f64, f64),
    /// The cone's slope.
    slope: f64,
    /// The plane's normal.
    normal: Vec3<f64>,
}

const WORLD: [fn() -> Vec3<f64>; 3] = [Vec3::unit_x, Vec3::unit_y, Vec3::unit_z];

fn coordinates(v: Vec3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

impl Carrier {
    /// Its axis, and the two world axes after it.
    fn axes(&self) -> [Vec3<f64>; 3] {
        core::array::from_fn(|k| WORLD[(self.about + k) % 3]())
    }

    fn surface<T: ScalarLanes>(&self) -> Surface<T> {
        let tol = Tol::witness();
        let [axis, u, _] = self.axes();
        let frame = Frame::new(self.origin, axis, u);
        let r = |x| Radius::fixture(x, tol);
        let (radius, other) = self.size;
        let stored = match self.kind {
            Kind::Plane => Surface::Plane {
                frame: Frame::new(self.origin, self.normal, self.normal.orthonormal_basis().0),
            },
            Kind::Sphere => Surface::Sphere {
                frame,
                radius: r(radius),
            },
            Kind::Spheroid => Surface::Spheroid {
                frame,
                radii: SpheroidRadii::fixture(radius, other, tol),
            },
            Kind::Cylinder => Surface::Cylinder {
                frame,
                radius: r(radius),
            },
            Kind::Elliptic => Surface::EllipticCylinder {
                frame,
                section: SectionAxes::new(r(radius), r(other)),
            },
            Kind::Cone | Kind::Generator => {
                Surface::Cone(Cone::at_apex(frame, ConeSlope::fixture(self.slope)))
            }
            Kind::Torus => Surface::Torus {
                frame,
                ring: RingTorus::fixture(other, radius, tol),
            },
        };
        stored.fixture_at(geom_core::lift::Stated(T::from_f64))
    }

    /// **The side of it that `q + t·d` is on, exactly**, positive where its
    /// residual is: a polynomial in the stored numbers.
    fn side(&self, (q, d): (Point3<f64>, Vec3<f64>), t: f64) -> Ordering {
        let of = |x: f64| Dyadic::of(x).unwrap();
        let square = |x: &Dyadic| x.times(x);
        let (q, d) = (coordinates(q - Point3::origin()), coordinates(d));
        let o = coordinates(self.origin - Point3::origin());
        let off: [Dyadic; 3] = core::array::from_fn(|k| {
            let k = (self.about + k) % 3;
            of(q[k]).plus(&of(d[k]).times(&of(t))).minus(&of(o[k]))
        });
        let [z, x, y] = off.each_ref().map(square);
        let across = x.plus(&y);
        let [r, other] = [self.size.0, self.size.1].map(|x| square(&of(x)));
        match self.kind {
            Kind::Plane => {
                let n = coordinates(self.normal);
                let n: [_; 3] = core::array::from_fn(|k| of(n[(self.about + k) % 3]));
                let [a, b, c] = core::array::from_fn(|k| off[k].times(&n[k]));
                a.plus(&b).plus(&c)
            }
            Kind::Sphere => across.plus(&z).minus(&r),
            Kind::Spheroid => (across.times(&other))
                .plus(&z.times(&r))
                .minus(&r.times(&other)),
            Kind::Cylinder => across.minus(&r),
            Kind::Elliptic => (x.times(&other)).plus(&y.times(&r)).minus(&r.times(&other)),
            Kind::Cone | Kind::Generator => across.minus(&z.times(&square(&of(self.slope)))),
            Kind::Torus => {
                let sum = across.plus(&z).plus(&other).minus(&r);
                square(&sum).minus(&other.times(&across).times(&Dyadic::int(4)))
            }
        }
        .sign()
    }

    /// The crossings of `line` as the walk's doors offer them; `None` where
    /// the door sets the ray aside.
    fn crossings<T: ScalarLanes>(&self, line: geom::Line<T>) -> Option<Vec<Crossing<T>>> {
        let l = T::from_f64;
        let reach = l(1e4);
        let (r, other) = (l(self.size.0), l(self.size.1));
        let surface = self.surface::<T>();
        let axis = |origin| geom::Line {
            origin,
            dir: UnitVec3::fixture_at(UnitVec3::along(self.axes()[0]), l),
        };
        let origin = self.origin.map(l);
        let two = |found: WallRoots<T>| match found {
            WallRoots::Two(ts) => Some(Crossing::pair(ts).to_vec()),
            _ => None,
        };
        match surface {
            Surface::Plane { .. } => {
                let n = self.normal.map(l);
                let t = (T::zero() - geom::plane_offset(origin, n, line.origin))
                    / line.dir.get().dot(n);
                Some(vec![Crossing {
                    t,
                    climbs: self.climbs(line, t)?,
                    stretch: Stretch::whole(),
                }])
            }
            Surface::Sphere { .. } => two(line_sphere_roots(line, origin, r, band()).ok()?),
            Surface::Spheroid { frame, radii } => {
                two(line_spheroid_roots(line, (frame, radii), band()).ok()?)
            }
            Surface::Cylinder { .. } => {
                two(line_wall_roots(line, axis(origin), r, reach, band()).ok()?)
            }
            Surface::EllipticCylinder { frame, section } => {
                two(line_elliptic_roots(line, (&frame, section), reach, band()).ok()?)
            }
            Surface::Cone(cone) => {
                let cone = (axis(origin), cone.slope());
                let run = (T::zero() - reach, reach);
                let found: Vec<_> = match line_cone_roots(line, cone, run, band()).ok()?.ok()? {
                    ConeRoots::Two(ts) => ts.into_iter().zip(Stretch::halves(ts)).collect(),
                    ConeRoots::One(t, _) => vec![(t, Stretch::over(run))],
                    _ => return None,
                };
                (found.into_iter())
                    .map(|(t, stretch)| {
                        let climbs = self.climbs(line, t)?;
                        Some(Crossing { t, climbs, stretch })
                    })
                    .collect()
            }
            _ => TorusRay {
                line,
                torus: axis(origin),
                major_radius: other,
                minor_radius: r,
            }
            .crossings(band())
            .ok(),
        }
    }

    /// The way the ray climbs off it at `t`, by its gradient there.
    fn climbs<T: ScalarLanes>(&self, line: geom::Line<T>, t: T) -> Option<Sign> {
        let mid = |p: T| p.middle();
        let (q, d) = (line.origin, line.dir.get());
        let q = Point3::new(mid(q.x)?, mid(q.y)?, mid(q.z)?);
        let d = Vec3::new(mid(d.x)?, mid(d.y)?, mid(d.z)?);
        let climb = d.dot(geom_brep::implicit_gradient(
            &self.surface::<f64>(),
            q + d * mid(t)?,
        ));
        Some(if climb > 0.0 {
            Sign::Positive
        } else {
            Sign::Negative
        })
    }
}

/// A ray's line that meets two carriers close together, each at a stated
/// sine.
#[derive(Clone, Copy, Debug)]
struct Pose {
    q: Point3<f64>,
    d: UnitVec3<f64>,
    on: [Carrier; 2],
    /// Where each is met, before any root is read.
    met: [f64; 2],
}

fn side(rng: &mut Rng) -> f64 {
    [-1.0, 1.0][rng.below(2)]
}

/// A direction drawn in the plane square to `about`.
fn across(rng: &mut Rng, about: Vec3<f64>) -> Vec3<f64> {
    let (a, b) = about.orthonormal_basis();
    let turn = rng.range(0.0, core::f64::consts::TAU);
    a * turn.cos() + b * turn.sin()
}

/// A carrier of `kind` through `p`, met by `d` there at `sine`; `None` where
/// it has no such normal. Its size is drawn from `least` to a kilometre.
fn carrier(
    rng: &mut Rng,
    (kind, least): (Kind, f64),
    (p, d): (Point3<f64>, Vec3<f64>),
    sine: f64,
) -> Option<Carrier> {
    let radius = rng.log_uniform(least, 1e3);
    let mut it = Carrier {
        kind,
        about: rng.below(3),
        origin: p,
        size: (radius, radius * rng.log_uniform(1.1, 4.0)),
        slope: rng.log_uniform(0.2, 3.0),
        normal: Vec3::unit_z(),
    };
    let [axis, u, v] = it.axes();
    if kind == Kind::Generator {
        let rise = d.dot(axis);
        it.slope = (1.0 - rise * rise).sqrt() / rise.abs();
    }
    // The unit direction square to the axis whose cosine with the ray is
    // `cosine`.
    let round = |rng: &mut Rng, cosine: f64| {
        let flat = d - axis * d.dot(axis);
        let (length, flat) = (flat.norm(), flat.normalize());
        let c = cosine / length;
        let s = (1.0 - c * c).sqrt() * side(rng);
        (c.abs() < 1.0).then(|| flat * c + axis.cross(flat) * s)
    };
    let any = (across(rng, d) * (1.0 - sine * sine).sqrt() + d * sine).normalize();
    let along = rng.range(-1.0, 1.0) * radius;
    let (a, b) = it.size;
    // Its point from its origin, and the plane's normal.
    let from = match kind {
        Kind::Plane => {
            it.normal = any;
            // Stored where it is met, or near the world's origin.
            let foot = any * any.dot(p - Point3::origin());
            let aside = across(rng, any) * rng.range(0.0, 1.0);
            [Vec3::zero(), p - Point3::origin() - foot + aside][rng.below(2)]
        }
        Kind::Sphere => any * a,
        Kind::Spheroid => {
            let up = any.dot(axis);
            let flat = any - axis * up;
            let most = (a * a * flat.norm_squared() + b * b * up * up).sqrt();
            (flat * (a * a) + axis * (b * b * up)) / most
        }
        Kind::Cylinder => round(rng, sine)? * a + axis * along,
        Kind::Elliptic => {
            let n = round(rng, sine)?;
            let (x, y) = (n.dot(u), n.dot(v));
            (u * (a * a * x) + v * (b * b * y)) / (a * x).hypot(b * y) + axis * along
        }
        Kind::Cone | Kind::Generator => {
            let (cos, nappe) = (1.0 / it.slope.hypot(1.0), side(rng));
            let sin = it.slope * cos;
            let out = round(rng, (sine + nappe * sin * d.dot(axis)) / cos)?;
            (out + axis * (nappe / it.slope)) * a
        }
        Kind::Torus => {
            let out = (any - axis * any.dot(axis)).normalize() * side(rng);
            out * b + any * a
        }
    };
    it.origin = p - from;
    Some(it)
}

/// Two carriers of `kinds` met `gap` apart along the ray, the first `back`
/// from its origin: a third of the meetings steep, the others at down to a
/// millionth of a sine. Half the poses are met far out.
fn pose(rng: &mut Rng, kinds: [Kind; 2]) -> Option<Pose> {
    let far = rng.below(2) == 0;
    let mut place = || rng.range(-1.0, 1.0);
    let q = Point3::new(place(), place(), place());
    let d = UnitVec3::along(Vec3::new(place(), place(), place()));
    let back = rng.log_uniform(if far { 1e2 } else { 1e-2 }, 1e3);
    // No farther than a carrier's own next crossing ([`read`]).
    let most = if far { 1e2 } else { 1e-3 / band().escalate() };
    let gap = band().escalate() * rng.log_uniform(1e-1, most) * side(rng);
    let met = [back, back + gap];
    let mut on = |k: usize| {
        let sine = match rng.below(3) {
            0 => rng.range(0.2, 0.9),
            _ => rng.log_uniform(1e-6, if far { 1e-4 } else { 1e-1 }),
        } * side(rng);
        let p = q + d.get() * met[k];
        carrier(
            rng,
            (kinds[k], if far { 1e2 } else { 1e-1 }),
            (p, d.get()),
            sine,
        )
    };
    let on = [on(0)?, on(1)?];
    Some(Pose { q, d, on, met })
}

/// No root is placed so far off its crossing, and no two of a carrier's are
/// read that stand four times as near.
const NEAR: f64 = 1e-3;

/// **Which of `pose`'s two carriers its ray meets first, exactly**, the
/// ray's origin off by `moved`: a place that is past one and not the other.
/// `None` where no two neighbouring `f64`s part them, or where the ray
/// passes one of them there other than once.
fn first(pose: &Pose, moved: Vec3<f64>) -> Option<usize> {
    let line = (pose.q + moved, pose.d.get());
    let [a, b] = pose.met;
    let (mut lo, mut hi) = (a.min(b) - 2.0 * NEAR, a.max(b) + 2.0 * NEAR);
    let ends = pose.on.map(|on| (on.side(line, lo), on.side(line, hi)));
    if ends.iter().any(|(lo, hi)| lo == hi) {
        return None;
    }
    let mut at = 0.5 * (a + b);
    while lo < at && at < hi {
        let passed: [bool; 2] = core::array::from_fn(|k| pose.on[k].side(line, at) == ends[k].1);
        match passed {
            [true, false] => return Some(0),
            [false, true] => return Some(1),
            [true, true] => hi = at,
            [false, false] => lo = at,
        }
        at = 0.5 * (lo + hi);
    }
    None
}

/// Every crossing of each carrier, as a hit on its face, the one meant
/// first.
type Hits<T> = [Vec<(RayHit<T>, (T, T))>; 2];

/// `pose` as the walk reads it, its ray's origin off by `moved`, `body`'s
/// first two faces put on its carriers. `None` where a door offers no root
/// by the one meant, or another near it.
fn read<T: ScalarLanes<Value = T> + AtRestPolicy>(
    pose: &Pose,
    moved: Vec3<T>,
    body: &mut crate::Body<T>,
) -> Option<(geom::Line<T>, Hits<T>)> {
    let line = geom::Line {
        origin: pose.q.map(T::from_f64) + moved,
        dir: pose.d.fixture_at(T::from_f64),
    };
    let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).take(2).collect();
    let mut hits = [Vec::new(), Vec::new()];
    for (k, &face) in faces.iter().enumerate() {
        let (surface, sense) = (pose.on[k].surface::<T>(), FaceSense::ALONG);
        body.set_face_surface_unvouched_for_tests(face, FaceSurface::New { surface, sense })
            .unwrap();
        let off = |c: &Crossing<T>| (c.t.middle().unwrap_or(f64::NAN) - pose.met[k]).abs();
        let mut found = pose.on[k].crossings(line)?;
        found.sort_by(|a, b| off(a).total_cmp(&off(b)));
        let near = |c: Option<&Crossing<T>>| c.map_or(f64::INFINITY, off);
        if near(found.first()) > NEAR || near(found.get(1)) < 4.0 * NEAR {
            return None;
        }
        hits[k] = (found.into_iter())
            .map(|c| {
                let run = Run::about(face, c.climbs, c.stretch);
                let hit = RayHit::crossing(face, c.t, T::zero(), 1).on([run, None]);
                (hit, (c.t, c.t))
            })
            .collect();
    }
    Some((line, hits))
}

fn negative<T: Decide>(margin: Margin<T>) -> bool {
    matches!(
        decide(SolidPointRead::Order, margin, band()),
        Ok(Sign::Negative)
    )
}

fn two_faces<T: Decide + AtRestPolicy>() -> crate::Body<T> {
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    crate::test_support_fixtures::prism::<T>(&square, 1.0, Tol::witness()).body
}

fn kinds(i: usize) -> [Kind; 2] {
    [KINDS[i % 7], KINDS[i / 7 % 7]]
}

/// What a draw of pairs showed.
#[derive(Debug, Default)]
struct Tally {
    read: usize,
    /// Orders shown of the two meant.
    shown: usize,
    /// Pairs meant whose advances stand the wrong way round, past the band.
    misplaced: usize,
    /// Orders shown of any two other crossings of the two carriers.
    others: usize,
}

/// `draws` pairs, every order that is shown held to the exact one.
fn orders<T: ScalarLanes<Value = T> + AtRestPolicy>(seed: u64, draws: usize) -> Tally {
    orders_of::<T>(seed, draws, kinds)
}

/// [`orders`] of the pairs of kinds that `kinds` names.
fn orders_of<T: ScalarLanes<Value = T> + AtRestPolicy>(
    seed: u64,
    draws: usize,
    kinds: fn(usize) -> [Kind; 2],
) -> Tally {
    let mut rng = Rng::from_seed(seed);
    let (mut body, mut tally) = (two_faces::<T>(), Tally::default());
    for i in 0..draws {
        let Some(pose) = pose(&mut rng, kinds(i)) else {
            continue;
        };
        let (Some((line, hits)), Some(first)) = (
            read(&pose, Vec3::zero(), &mut body),
            first(&pose, Vec3::zero()),
        ) else {
            continue;
        };
        tally.read += 1;
        let order = OnSurfaces::new(&body, line);
        let before = |(a, of_a): &(RayHit<T>, (T, T)), (b, of_b): &(RayHit<T>, (T, T))| {
            negative(OnRay::past(&order, (a, *of_a), (b, *of_b)))
        };
        for (j, a) in hits[0].iter().enumerate() {
            for (k, b) in hits[1].iter().enumerate() {
                let meant = (j, k) == (0, 0);
                let gap = (a.0.at - b.0.at).middle().unwrap();
                let a_first = match meant {
                    true => first == 0,
                    false if gap.abs() < 2.0 * NEAR => continue,
                    false => gap < 0.0,
                };
                let (one, two) = if a_first { (a, b) } else { (b, a) };
                assert!(!before(two, one), "the later before the other: {pose:?}");
                let shown = before(one, two);
                if meant {
                    let wrong = Margin::of(two.0.at - one.0.at);
                    tally.shown += usize::from(shown);
                    tally.misplaced += usize::from(negative(wrong));
                } else {
                    tally.others += usize::from(shown);
                }
            }
        }
    }
    tally
}

/// **Each door places a root on its own carrier, within half the band's zero,
/// however shallow the meeting**: the premise that an order is read on
/// ([`super`]). Roots of carriers from a millimetre to a kilometre, met up to
/// 900 m along at down to a millionth of a sine: the exact side half an ε in
/// from the root, along the carrier's own normal there, is not the side half
/// an ε out.
///
/// A torus is left out. Its door places a root off it by more than that at a
/// thin tube, and it joins this row with what mends that
/// (`work/oneround/a-lines-root-on-a-thin-ring-is-placed-tens-of-epsilon-off-its-crossing.md`).
#[test]
fn every_root_but_a_toruss_is_placed_on_its_own_carrier() {
    let mut rng = Rng::from_seed(0xa113);
    let kinds = || KINDS.into_iter().chain([Kind::Generator]);
    let mut held = [0; KINDS.len() + 1];
    for (k, kind) in kinds().enumerate().filter(|(_, k)| *k != Kind::Torus) {
        for _ in 0..600 {
            let mut place = || rng.range(-1.0, 1.0);
            let q = Point3::new(place(), place(), place());
            let d = UnitVec3::along(Vec3::new(place(), place(), place()));
            let p = q + d.get() * rng.log_uniform(1e-2, 9e2);
            let sine = rng.log_uniform(1e-6, 0.9) * side(&mut rng);
            let Some(on) = carrier(&mut rng, (kind, 1e-3), (p, d.get()), sine) else {
                continue;
            };
            let line = geom::Line { origin: q, dir: d };
            for c in on.crossings(line).into_iter().flatten() {
                let at = q + d.get() * c.t;
                let out = geom_brep::implicit_gradient(&on.surface::<f64>(), at).normalize();
                let off = out * (0.5 * band().zero());
                let [inner, outer] = [q - off, q + off].map(|q| on.side((q, d.get()), c.t));
                assert!(
                    inner == Ordering::Less && outer == Ordering::Greater,
                    "{on:?} met by {line:?} at {c:?}: {inner:?} in, {outer:?} out"
                );
                held[k] += 1;
            }
        }
    }
    println!("{held:?} roots of {KINDS:?} and {:?}", Kind::Generator);
    let least = held.iter().zip(kinds()).filter(|(_, k)| *k != Kind::Torus);
    assert!(least.clone().all(|(n, _)| *n > 50), "{held:?}");
}

/// **An order that is shown is the exact one**: of any two carriers met
/// close together at down to a millionth of a sine, up to a kilometre along
/// the ray, and of every two crossings of them.
///
/// *Breaks if* the advances say it, or either of the two readings alone; if a
/// carrier's climb is turned over; if a crossing's stretch is left open.
#[test]
fn an_order_that_is_shown_is_the_exact_one() {
    let all = orders::<f64>(0xa10e, 40_000);
    println!("{all:?}");
    assert!(all.shown > 1_500 && all.others > 5_000, "{all:?}");
    // At a wider band no root stands a band off where it is placed.
    if band().escalate() <= 1e-8 {
        assert!(all.misplaced > 0, "{all:?}");
    }
    let boxed = orders::<Interval>(0xa10f, 6_000);
    println!("boxed: {boxed:?}");
    assert!(boxed.shown > 200, "{boxed:?}");
}

/// **The same of a few pairs of each two kinds**, in the fast set, so that
/// an edit to a root's door or to the walk hears of a broken order.
#[test]
fn a_few_pairs_of_each_two_kinds_are_ordered_exactly() {
    let few = orders::<f64>(0xa112, 49 * 20);
    println!("{few:?}");
    assert!(few.shown > 30, "{few:?}");
}

/// **A cone that the ray crosses once is ordered exactly too**: a ray along
/// a generator's direction, against a carrier of each kind, each way round. Its
/// stretch is the run that the cone was read over. *Breaks if* the one
/// crossing is offered with no run, which shows no order, or its climb turned
/// over.
#[test]
fn a_cone_crossed_once_is_ordered_exactly() {
    let pairs = |i: usize| {
        let mut pair = [Kind::Generator, KINDS[i / 2 % 7]];
        pair.rotate_left(i % 2);
        pair
    };
    let all = orders_of::<f64>(0xa114, 14 * 60, pairs);
    println!("{all:?}");
    // The wider the band, the fewer stand a band off.
    assert!(all.shown > 10, "{all:?}");
}

/// **An order shown over a box is the exact one at each of its members**:
/// pairs as above, each over a box of its ray's origin and at members drawn
/// from it. *Breaks if* a gap between two enclosures is read as more than
/// they hold.
#[test]
fn an_order_shown_over_a_box_is_every_members_exact_one() {
    let mut rng = Rng::from_seed(0xa111);
    let mut body = two_faces::<Interval>();
    let (mut shown, mut judged) = (0, 0);
    for i in 0..6_000 {
        let Some(pose) = pose(&mut rng, kinds(i)) else {
            continue;
        };
        let half = band().escalate() * rng.log_uniform(1e-5, 1e2);
        let wide = Interval::from_bounds(-half, half);
        let Some((line, hits)) = read(&pose, Vec3::new(wide, wide, wide), &mut body) else {
            continue;
        };
        let order = OnSurfaces::new(&body, line);
        let [(a, of_a), (b, of_b)] = [&hits[0][0], &hits[1][0]];
        let said = [
            negative(OnRay::past(&order, (a, *of_a), (b, *of_b))),
            negative(OnRay::past(&order, (b, *of_b), (a, *of_a))),
        ];
        if said == [false; 2] {
            continue;
        }
        shown += 1;
        for _ in 0..8 {
            let mut off = || half * [-1.0, 1.0, rng.range(-1.0, 1.0)][rng.below(3)];
            let moved = Vec3::new(off(), off(), off());
            // A rounding of the sum may leave the box by an ulp of `q`.
            let q = pose.q + moved;
            let held = |q: f64, from: f64| (q - from).abs() <= half;
            if !(held(q.x, pose.q.x) && held(q.y, pose.q.y) && held(q.z, pose.q.z)) {
                continue;
            }
            let Some(first) = first(&pose, moved) else {
                continue;
            };
            judged += 1;
            assert_eq!(
                said,
                [first == 0, first == 1],
                "{pose:?} by {moved:?} in {half}"
            );
        }
    }
    println!("{shown} shown over a box, {judged} members");
    assert!(shown > 100 && judged > 500, "{shown} and {judged}");
}

/// **Two planes' order that is shown is the exact one, however far along the
/// ray they are met**: planes through one line, stored by the ray's start and
/// met up to 900 m along it, at sines about 1e-4 to 1e-3. *Breaks if* the
/// order goes by the two advances, each off by its way along the ray's
/// rounding over its sine (at the least ε).
#[test]
fn two_planes_met_far_along_a_ray_are_ordered_as_they_stand() {
    let mut rng = Rng::from_seed(0x9a7);
    let mut body = two_faces::<f64>();
    let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).take(2).collect();
    let d = UnitVec3::along(Vec3::new(0.5, 0.25, 1.0));
    let (mut shown, mut misplaced) = (0, 0);
    for _ in 0..6_000 {
        let mut near = || rng.range(-0.1, 0.1);
        let (q, slide) = (Point3::new(near(), near(), near()), near());
        let t = rng.log_uniform(300.0, 900.0);
        let e = (d.get() + across(&mut rng, d.get()) * rng.log_uniform(5e-5, 5e-3)).normalize();
        let (x, y) = e.orthonormal_basis();
        let turn = rng.range(0.0, core::f64::consts::TAU);
        let w = rng.log_uniform(1e-6, 1e-1);
        let normal = |turn: f64| (x * turn.cos() + y * turn.sin()).normalize();
        let off = normal(turn) * (band().escalate() * rng.log_uniform(1.1, 30.0));
        // The line passes the ray `off` aside, `t` along it.
        let origin = q + d.get() * t + off - e * (t + slide);
        let normals = [normal(turn - w), normal(turn + w)];
        if normals.iter().any(|n| d.get().dot(*n).abs() < 1e-6) {
            continue;
        }
        // Where each is met, exactly: a quotient of positive divisor.
        let of = |x: f64| Dyadic::of(x).unwrap();
        let exact = normals.map(|n| {
            let (n, d) = (coordinates(n), coordinates(d.get()));
            let [o, q] = [origin, q].map(|p| coordinates(p - Point3::origin()));
            let sum = |of_k: &dyn Fn(usize) -> Dyadic| of_k(0).plus(&of_k(1)).plus(&of_k(2));
            let way = sum(&|k| of(o[k]).minus(&of(q[k])).times(&of(n[k])));
            let rate = sum(&|k| of(d[k]).times(&of(n[k])));
            let turned = |x: Dyadic| of(-1.0).times(&x);
            match rate.sign() {
                Ordering::Less => (turned(way), turned(rate)),
                _ => (way, rate),
            }
        });
        let truth = exact[0].0.times(&exact[1].1);
        let truth = truth.minus(&exact[1].0.times(&exact[0].1)).sign();
        let hits: [_; 2] = core::array::from_fn(|k| {
            let (n, sense) = (normals[k], FaceSense::ALONG);
            let surface = Surface::Plane {
                frame: Frame::new(origin, n, n.orthonormal_basis().0),
            };
            body.set_face_surface_unvouched_for_tests(
                faces[k],
                FaceSurface::New { surface, sense },
            )
            .unwrap();
            let rate = d.get().dot(n);
            let at = -geom::plane_offset(origin, n, q) / rate;
            let climbs = [Sign::Negative, Sign::Positive][usize::from(rate > 0.0)];
            let run = Run::about(faces[k], climbs, Stretch::whole());
            let hit = RayHit::crossing(faces[k], at, 0.0, 1).on([run, None]);
            (hit, (at, at))
        });
        let order = OnSurfaces::new(&body, geom::Line { origin: q, dir: d });
        for (a, b, first) in [(0, 1, Ordering::Less), (1, 0, Ordering::Greater)] {
            let past = OnRay::past(&order, (&hits[a].0, hits[a].1), (&hits[b].0, hits[b].1));
            let by_advances = Margin::of(hits[a].0.at - hits[b].0.at);
            misplaced += usize::from(negative(by_advances) && truth != first);
            if negative(past) {
                shown += 1;
                assert_eq!(truth, first, "{q:?} {origin:?} {normals:?}");
            }
        }
    }
    println!("{shown} shown, {misplaced} misplaced by their advances");
    assert!(shown > 200, "{shown}");
}

/// **The walk counts by the order the surfaces show**: from inside a
/// block, a ray leaves by its top and only then meets a large ball it
/// leans barely past a touch into, so it reads `In` or nothing. *Breaks if* the count
/// goes by the advances, which put the ball first on some of these
/// rays, past the band, and read `Out`.
#[test]
fn a_ray_counts_a_steep_exit_before_a_shallow_entry_past_it() {
    let tol = Tol::witness();
    let side = 1e3;
    let square = [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)];
    let block = crate::test_support_fixtures::prism::<f64>(&square, side, tol);
    let top = block.top_face;
    let round = block
        .body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| f != top && !crate::side_reader::meet(&block.body, f, top))
        .unwrap();
    let lid = geom_brep::PlaneDesc {
        origin: Point3::new(0.0, 0.0, side),
        normal: Vec3::unit_z(),
    };
    let mut rng = Rng::from_seed(0xa110);
    let (mut read, mut misplaced) = (0, 0);
    for _ in 0..6_000 {
        let q = Point3::new(
            rng.range(0.3, 0.7),
            rng.range(0.3, 0.7),
            rng.range(0.1, 0.9),
        );
        let q = Point3::origin() + (q - Point3::origin()) * side;
        let d = UnitVec3::along(Vec3::new(rng.range(-0.1, 0.1), rng.range(-0.1, 0.1), 1.0));
        let leaves = (side - q.z) / d.get().z;
        let radius = rng.log_uniform(3e2, 1e3);
        let gap = band().escalate() * rng.log_uniform(1e-1, 1e2);
        let (a, b) = d.get().orthonormal_basis();
        let turn = rng.range(0.0, core::f64::consts::TAU);
        let lean = (2.0 * band().escalate() / radius).sqrt() * rng.log_uniform(1.01, 5.0);
        let normal = a * turn.cos() + b * turn.sin() - d.get() * lean;
        let centre = q + d.get() * (leaves + gap) - normal.normalize() * radius;
        let line = geom::Line { origin: q, dir: d };
        let Ok(WallRoots::Two(ts)) = line_sphere_roots(line, centre, radius, band()) else {
            continue;
        };
        // Whether the ray is still outside the ball at the top, exactly.
        let of = |x: f64| Dyadic::of(x).unwrap();
        let (num, den) = (of(side).minus(&of(q.z)), of(d.get().z));
        let square = |x: Dyadic| x.times(&x);
        let far = [
            (q.x, d.get().x, centre.x),
            (q.y, d.get().y, centre.y),
            (q.z, d.get().z, centre.z),
        ]
        .map(|(q, d, c)| square(of(q).minus(&of(c)).times(&den).plus(&of(d).times(&num))));
        let far = far[0].plus(&far[1]).plus(&far[2]);
        if far.minus(&square(of(radius).times(&den))).sign() != Ordering::Greater {
            continue;
        }
        let mut body = block.body.clone();
        let frame = Frame::new(centre, Vec3::unit_z(), Vec3::unit_x());
        let surface = Surface::Sphere {
            frame,
            radius: Radius::fixture(radius, tol),
        };
        let sense = FaceSense::ALONG;
        body.set_face_surface_unvouched_for_tests(round, FaceSurface::New { surface, sense })
            .unwrap();
        let ball = super::super::FaceGeo::Sphere {
            globe: super::super::Globe::Sphere {
                center: centre,
                radius,
            },
            representative: round,
        };
        let geos = [(top, super::super::FaceGeo::Plane(lid)), (round, ball)];
        let faces = super::super::RayFaces::every(&geos);
        let reach = super::super::selection_ball(&body, &[top], q, band()).unwrap();
        let got = super::super::cast_ray(&body, &faces, reach, d, band());
        assert!(
            !matches!(got, Ok(Some(crate::stands::Strict::Out) | None)),
            "{q:?} {d:?} {centre:?} {radius}: {got:?}"
        );
        read += usize::from(got.is_ok());
        misplaced += usize::from(ts[0] - leaves < -band().escalate());
    }
    println!("{read} read, {misplaced} with the ball placed first");
    assert!(read > 100, "{read}");
    // At a wider band no root stands a band off where it is placed.
    if band().escalate() <= 1e-8 {
        assert!(misplaced > 0);
    }
}
