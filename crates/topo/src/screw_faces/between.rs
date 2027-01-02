//! **Whether two faces of two parts stand apart, where a thread of one lies
//! in a thread of the other**: a bolt in its tapped hole, or a nut on it. The
//! parts are placed each by itself, so the two screws are two statements and
//! not one, and may be turned or moved against each other.
//!
//! # Two walls
//!
//! **The second wall is seated on the first's axis** ([`seated`]). Turned to
//! that axis and moved onto it, it is a wall of the first's screw again: the
//! turn that is left between the two is a climb along the axis, by as much as
//! the screw climbs for it. From there on the pair is read as two walls of
//! one screw are ([`super`]), and its answer is charged by the most that the
//! seating moves any point of the wall:
//!
//! - by how far the axes stand apart, and by how far they lean over the wall's
//!   own length;
//! - by what the two climbs differ over that length. Two of one pitch and hand
//!   differ by rounding. Two of another pitch differ by so much more than any
//!   gap that nothing but their distances from the axis parts them.
//!
//! # A wall and a flat face square to its axis
//!
//! Let `W` be the wall run on for ever by its screw, and `P` a flat face, its
//! plane square to the axis or nearly. *If `W` keeps farther than `m` from the
//! rims of `P`, and one point of `W` within `m` of the plane stands over no
//! point of `P`, then `W` keeps farther than `m` from `P`.*
//!
//! Take the part `S` of `W` within `m` of the plane. A column of `W` climbs
//! all the way, and faster than a plane that leans by little does
//! ([`flat`] reads how little), so it has one stretch in `S`, and `S` is
//! connected. Say that a point of `W` is within `m` of `P`. Either the nearest
//! point of `P` is on its rim, which is excluded, or it is the point's foot in
//! the plane. Then the point is in `S` and its foot in `P`. Go within `S` to
//! the point whose foot is not: on the way some foot is on the rim, and the
//! point over it is within `m` of it, which is excluded.
//!
//! No point of `P` off its rim is measured, so nothing is lost: the nut's end
//! stands as far from the bolt as the nut's own walls do. Its rims are edges
//! that it shares with those walls, and that is how they are read: a rim on a
//! wall of the other part's thread is as far from `W` as that wall is.

use geom::{Frame, Screw};
use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::scalar_map::Reads as _;
use geom_core::{Band, Interval, Point3, Real, RigidMotion, SpanLocate as _, Vec3};

use super::{Section, asked_for, climbs, point, positive};
use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey};
use crate::screw_turns::{Nearness, sections_meet};

/// A thread's wall as its screw sweeps it, and how far its stored points may be
/// from that.
#[derive(Clone)]
struct Swept {
    screw: Screw<Interval>,
    section: Section,
    /// The height that the stored wall ends at, over the frame's plane. It
    /// starts in that plane.
    rise: Interval,
    strays: f64,
    /// Between which distances from the axis the stored wall lies.
    radii: (f64, f64),
}

/// A face and where its part stands: the map from its body's coordinates
/// into the pair's, none where they are the pair's.
#[derive(Clone, Copy)]
pub(crate) struct Placed<'a, T: Real> {
    pub(crate) body: &'a Body<T>,
    pub(crate) face: FaceKey,
    pub(crate) at: Option<&'a RigidMotion<Interval>>,
}

impl<T: geom_brep::ScalarLanes> Placed<'_, T> {
    /// The thread's wall that the face is part of.
    fn swept(&self) -> Option<Swept> {
        let of_face = self.body.proven_face(self.face);
        Swept::of(of_face.surface().ok()?.approx()?, self.at)
    }

    fn point(&self, p: Point3<Interval>) -> Point3<Interval> {
        self.at.map_or(p, |m| m.transform_point(p))
    }

    fn vec(&self, v: Vec3<Interval>) -> Vec3<Interval> {
        self.at.map_or(v, |m| m.transform_vec(v))
    }
}

impl Swept {
    /// The wall `approx`, where it is a thread's, moved by `at`.
    fn of<T: geom_core::SpanLocate>(
        approx: &geom::ApproxSurface<T>,
        at: Option<&RigidMotion<Interval>>,
    ) -> Option<Self> {
        let net = approx.screw_net()?;
        let (stated, radii) = (net.stated(), net.radii()?);
        let here = Self {
            screw: stated.screw,
            section: Section {
                curve: stated.curve.clone(),
                span: stated.span,
            },
            rise: stated.rise,
            strays: net.strays().ok()?.hull_sup,
            radii: (radii.near, radii.far),
        };
        Some(match at {
            None => here,
            Some(motion) => here.moved(motion),
        })
    }

    fn moved(self, motion: &RigidMotion<Interval>) -> Self {
        Self {
            screw: Screw {
                frame: self.screw.frame.moved(motion),
                climb: self.screw.climb,
            },
            section: self.section.moved(motion),
            ..self
        }
    }
}

impl Section {
    fn moved(self, motion: &RigidMotion<Interval>) -> Self {
        Self {
            curve: crate::transform::carrier_at(motion, &self.curve),
            span: self.span,
        }
    }
}

/// A wall seated on another screw's axis, and the most that this moves a point
/// of the stored wall.
struct Seated {
    section: Section,
    /// To or from the axis, and along it.
    off: Interval,
    /// Round the axis, for the climbs' difference.
    turned: Interval,
    /// Which way along the other's axis the wall's chart runs, by its sign.
    up: Interval,
}

/// `of` seated on `on`'s axis (module docs): its section, in the half-plane
/// where the seating leaves it, and the most that the seating moves a point of
/// the stored wall. A number that is not finite leaves the charge so, and it
/// clears nothing.
fn seated(of: &Swept, on: &Screw<Interval>) -> Option<Seated> {
    let half = of.rise / Interval::integer(2);
    let own = &of.screw.frame;
    // From the middle of the wall's heights, a lean moves it least.
    let own = own.with_origin(own.origin() + own.axis() * half);
    let axis = on.frame.axis();
    let local = |v: Vec3<Interval>| {
        [
            v.dot(on.frame.u_ref()),
            v.dot(on.frame.v_ref()),
            v.dot(axis),
        ]
    };
    // A screw is its own image under a half turn of its axis.
    let along = if local(own.axis())[2].middle()? < 0.0 {
        axis * Interval::integer(-1)
    } else {
        axis
    };
    let first = local(own.u_ref());
    let first = on.frame.u_ref() * first[0] + on.frame.v_ref() * first[1];
    let (x, y, height) = on.frame.local(own.origin());
    let onto = Frame::new(on.frame.origin() + axis * height, along, first);
    let leans = [
        own.axis() - onto.axis(),
        own.u_ref() - onto.u_ref(),
        own.v_ref() - onto.v_ref(),
    ]
    .into_iter()
    .fold(Interval::zero(), |sum, d| {
        sum + d.x.powi(2) + d.y.powi(2) + d.z.powi(2)
    })
    .sqrt();
    let far = point(of.radii.1) + point(of.strays);
    let reach = (far.powi(2) + half.powi(2)).sqrt();
    // A point of the wall is turned by what it climbs from its section's.
    let climbed = of.rise.abs()
        + point(
            of.section
                .laid(&of.screw.frame, of.section.way(&of.screw.frame))?
                .highest(),
        );
    let turns = climbed * (Interval::one() / of.screw.climb - Interval::one() / on.climb).abs();
    let seat = onto.motion().compose(own.motion().inverse().ok()?).ok()?;
    Some(Seated {
        section: of.section.clone().moved(&seat),
        off: (x.powi(2) + y.powi(2)).sqrt() + leans * reach,
        turned: far * Interval::tau() * turns,
        up: along.dot(axis) * of.rise,
    })
}

/// `section`, which `screw` sweeps, brought into the half-plane along `way`
/// by the screw.
fn brought(
    section: Section,
    screw: &Screw<Interval>,
    way: (Interval, Interval),
) -> Option<Section> {
    let from = section.way(&screw.frame);
    let (mut c, mut s) = (
        from.0 * way.0 + from.1 * way.1,
        from.0 * way.1 - from.1 * way.0,
    );
    // The angle is read off its branch's cut.
    let mut turn = Interval::zero();
    if c.middle()? < 0.0 {
        (c, s) = (Interval::zero() - c, Interval::zero() - s);
        turn = Interval::pi();
    }
    let turn = turn + s.atan2(c);
    let (sin, cos) = turn.sin_cos();
    let f = &screw.frame;
    let to = Frame::new(
        f.origin() + f.axis() * (screw.climb * turn / Interval::tau()),
        f.axis(),
        f.u_ref() * cos + f.v_ref() * sin,
    );
    let carry = to.motion().compose(f.motion().inverse().ok()?).ok()?;
    Some(section.moved(&carry))
}

/// Two walls read against each other, each run on for ever by its screw.
struct Pair {
    /// The section of each in one half-plane of the first's axis.
    sections: [Section; 2],
    near: Nearness<Interval>,
    /// The climbs at which the two are not shown apart. None where they are.
    met: Vec<i64>,
    /// As [`Seated::up`], of the second.
    up: Interval,
}

/// The two walls by their sections, asked for more than `further` and the
/// band. `None` where nothing is told.
fn sections(a: &Swept, b: &Swept, further: f64, band: Band) -> Option<Pair> {
    let screw = &a.screw;
    let seat = seated(b, screw)?;
    let strays = point(a.strays) + point(b.strays) + seat.off + seat.turned + point(further);
    let two = brought(seat.section, screw, a.section.way(&screw.frame))?;
    let (laid, near) = asked_for(screw, [&a.section, &two], strays, band)?;
    let mut met = Vec::new();
    for count in climbs(&laid, screw.climb, &near)? {
        if !sections_apart(&a.section, &two.copy(screw, count)?, &near) {
            met.push(count);
        }
    }
    Some(Pair {
        sections: [a.section.clone(), two],
        near,
        met,
        up: seat.up,
    })
}

fn sections_apart(a: &Section, b: &Section, near: &Nearness<Interval>) -> bool {
    sections_meet([(&a.curve, a.span), (&b.curve, b.span)], |_, _| false, near)
        .is_ok_and(|met| !met)
}

/// Whether `a` and `b`'s distances from `a`'s axis alone part the two by more
/// than `further` and the band, whatever their pitch and hand.
fn radii_apart(a: &Swept, b: &Swept, further: f64, band: Band) -> bool {
    let Some(seat) = seated(b, &a.screw) else {
        return false;
    };
    let room = max_bound(
        certified_lo(point(a.radii.0) - point(b.radii.1)),
        certified_lo(point(b.radii.0) - point(a.radii.1)),
    );
    let asked = seat.off + point(further) + point(band.escalate());
    positive(certified_lo(point(room) - asked))
}

/// **Whether two threads' walls stand apart** by more than `further` and the
/// band, each run on for ever by its screw.
fn walls_apart(a: &Swept, b: &Swept, further: f64, band: Band) -> bool {
    radii_apart(a, b, further, band)
        || sections(a, b, further, band).is_some_and(|pair| pair.met.is_empty())
}

/// How many turns the wall that `face` is part of is swept through. `None`
/// for a face that is on no thread's wall.
pub(crate) fn turns<T: geom_brep::ScalarLanes>(body: &Body<T>, face: FaceKey) -> Option<f64> {
    let wall = Placed {
        body,
        face,
        at: None,
    }
    .swept()?;
    (wall.rise / wall.screw.climb).abs().middle()
}

/// What is told of two faces of two parts.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Told<T: Real> {
    /// They stand apart.
    Apart,
    /// They rest on each other along their threads, within the tolerance all
    /// along, here among other places.
    Rest(Point3<T>),
    /// They come together beside an edge alone that one of them shares with a
    /// face that rests on the other's part there: that pair's rest says it.
    Beside,
    Untold,
}

/// **How the faces `x` and `y` of two parts stand**, read off a thread's
/// section (module docs).
pub(crate) fn told<T: geom_brep::ScalarLanes>(
    x: Placed<'_, T>,
    y: Placed<'_, T>,
    band: Band,
) -> Told<T> {
    match (x.swept(), y.swept()) {
        (Some(a), Some(b)) => {
            if walls_apart(&a, &b, 0.0, band) {
                Told::Apart
            } else if let Some(rest) = rest((x, &a), (y, &b), band) {
                Told::Rest(rest.at)
            } else if beside((x, &a), (y, &b), band) {
                Told::Beside
            } else {
                Told::Untold
            }
        }
        (Some(a), None) => flat((x, &a), y, 0.0, band),
        (None, Some(b)) => flat((y, &b), x, 0.0, band),
        (None, None) => Told::Untold,
    }
}

/// Whether the faces `x` and `y` of two parts stand farther apart than `least`
/// and the band, read off a thread's section (module docs).
pub(crate) fn faces_stand_apart<T: geom_brep::ScalarLanes>(
    x: Placed<'_, T>,
    y: Placed<'_, T>,
    least: f64,
    band: Band,
) -> bool {
    match (x.swept(), y.swept()) {
        (Some(a), Some(b)) => walls_apart(&a, &b, least, band),
        (Some(a), None) => matches!(flat((x, &a), y, least, band), Told::Apart),
        (None, Some(b)) => matches!(flat((y, &b), x, least, band), Told::Apart),
        (None, None) => false,
    }
}

/// Two flanks at rest on each other.
struct Rest<T: Real> {
    at: Point3<T>,
    /// Where the first's section runs past the other's, at either end: the middle
    /// of that stretch, as a share of the section.
    past: [Option<f64>; 2],
}

/// How many times what the two sections are asked for the run must be long that
/// they share, and the stretch beside a corner that a touch of it may take.
const RUN: i64 = 16;

/// **Whether two flanks rest on each other**: their sections are straight, lie
/// along one another for a run, and stand within what is asked of them all
/// along it, which is a few times the tolerance. The materials are on the
/// two sides, and both faces hold a height in common.
fn rest<T: geom_brep::ScalarLanes>(
    (x, a): (Placed<'_, T>, &Swept),
    (y, b): (Placed<'_, T>, &Swept),
    band: Band,
) -> Option<Rest<T>> {
    let pair = sections(a, b, 0.0, band)?;
    let [one, two] = &pair.sections;
    if one.curve.as_line().is_none() || two.curve.as_line().is_none() {
        return None;
    }
    let most = point(pair.near.most());
    // Two flanks of one pitch rest at one climb alone.
    let [count] = pair.met[..] else {
        return None;
    };
    let two = two.copy(&a.screw, count)?;
    let ends = |s: &Section| [0.0, 1.0].map(|u| s.curve.eval(s.at(u)));
    let ([p, q], [r, t]) = (ends(one), ends(&two));
    let along = q - p;
    let long = along.norm();
    let way = along / long;
    let runs = [r, t].map(|e| (e - p).dot(way));
    let back = runs[1].middle()? < runs[0].middle()?;
    let (low, high) = if back {
        (runs[1], runs[0])
    } else {
        (runs[0], runs[1])
    };
    let (from, to) = (low.max(Interval::zero()), high.min(long));
    if !positive(certified_lo(to - from - most * Interval::integer(RUN))) {
        return None;
    }
    // Two straight runs are farthest apart at an end.
    let share = |s: Interval| (s - runs[0]) / (runs[1] - runs[0]);
    let near = [from, to].into_iter().all(|s| {
        let gap = (p + way * s) - (r + (t - r) * share(s));
        positive(certified_lo(most - gap.norm()))
    });
    if !near {
        return None;
    }
    // Each face's outward side: across its section and the way it climbs.
    let axis = a.screw.frame.axis();
    let mid = p + way * ((from + to) / Interval::integer(2));
    let (.., height) = a.screw.frame.local(mid);
    let arm = mid - (a.screw.frame.origin() + axis * height);
    let climbs = axis + axis.cross(arm) * a.screw.rate();
    let side = |of: Placed<'_, T>, run: Vec3<Interval>, up: Interval| {
        let n = run.cross(climbs) * up;
        if of.body.proven_face(of.face).record().sense.same_sense() {
            n
        } else {
            n * Interval::integer(-1)
        }
    };
    let facing = side(x, along, a.rise).dot(side(y, t - r, pair.up));
    if !positive(-certified_hi(facing)) {
        return None;
    }
    // A height that both faces hold, the whole way round and across.
    let (m, n) = (heights(x, a, a, band)?, heights(y, b, a, band)?);
    let (low, high) = (m.0.max(n.0), m.1.min(n.1));
    if !positive(certified_lo(high - low - most * Interval::integer(RUN))) {
        return None;
    }
    let to_height = (low + high) / Interval::integer(2);
    let at = a.screw.carry(mid, to_height - height);
    let held = |x: Interval| Some(T::from_f64(x.middle()?));
    let past = |stretch: Interval, middle: Interval| {
        positive(certified_lo(stretch - most * Interval::integer(RUN)))
            .then(|| (middle / long).middle())
            .flatten()
    };
    let half = Interval::integer(2);
    Some(Rest {
        at: Point3::new(held(at.x)?, held(at.y)?, held(at.z)?),
        past: [past(from, from / half), past(long - to, (long + to) / half)],
    })
}

/// The heights over `on`'s plane that a wall's face runs between, where it is
/// the whole of its wall between two planes square to the axis: each edge is on
/// such a plane, or is a strut that a neighbour's section ends at. `None` for
/// any other, as one that a cut left with a step or a hole.
fn heights<T: geom_brep::ScalarLanes>(
    of: Placed<'_, T>,
    wall: &Swept,
    on: &Swept,
    band: Band,
) -> Option<(Interval, Interval)> {
    let frame = &on.screw.frame;
    let mut found: Vec<Interval> = Vec::new();
    for face in of.beside() {
        let surface = of.body.proven_face(face).surface().ok()?;
        if let geom::Surface::Plane { frame: plane } = surface {
            let plane = plane.structure_brackets()?;
            let normal = of.vec(plane.axis());
            let up = normal.dot(frame.axis());
            let level = (of.point(plane.origin()) - frame.origin()).dot(normal) / up;
            // What it leans by over the wall's reach.
            let leans = (normal - frame.axis() * up).norm() / up.abs() * point(wall.radii.1);
            if !positive(certified_lo(
                wall.rise.abs() / Interval::integer(RUN) - leans,
            )) {
                return None;
            }
            let level = level + Interval::from_bounds(-certified_hi(leans), certified_hi(leans));
            if !found.iter().any(|h| h.middle() == level.middle()) {
                found.push(level);
            }
        } else {
            let next = of.on(face).swept()?;
            joint(wall, &next, band)?;
        }
    }
    let [one, two] = found[..] else {
        return None;
    };
    Some((one.min(two), one.max(two)))
}

impl<T: geom_brep::ScalarLanes> Placed<'_, T> {
    /// The faces that share an edge with this one, one for each edge.
    fn beside(&self) -> Vec<FaceKey> {
        self.edges()
            .into_iter()
            .flat_map(|edge| crate::wedge_reach::edge_faces(self.body, edge))
            .filter(|&face| face != self.face)
            .collect()
    }

    /// Another face of the same part.
    fn on(self, face: FaceKey) -> Self {
        Self { face, ..self }
    }

    fn edges(&self) -> Vec<EdgeKey> {
        let half_edges = self.body.proven_face(self.face).half_edges();
        self.body.run_edges(&half_edges)
    }
}

/// At which end of `wall`'s section its neighbour's begins or stops, a whole
/// number of climbs along the axis: 0 for its start and 1 for its end. `None`
/// where neither does, or the two are not of one screw.
fn joint(wall: &Swept, next: &Swept, band: Band) -> Option<f64> {
    let screw = &wall.screw;
    let seat = seated(next, screw)?;
    let two = brought(seat.section, screw, wall.section.way(&screw.frame))?;
    let climb = screw.climb.abs();
    [0.0, 1.0].into_iter().find(|&u| {
        let p = wall.section.curve.eval(wall.section.at(u));
        [0.0, 1.0].into_iter().any(|v| {
            let q = two.curve.eval(two.at(v));
            let up = (p - q).dot(screw.frame.axis());
            let Some(count) = (up / climb).middle() else {
                return false;
            };
            let gap = (p - q) - screw.frame.axis() * (climb * point(count.round()));
            let strays = seat.off + seat.turned + point(wall.strays) + point(next.strays);
            positive(certified_lo(strays + point(band.escalate()) - gap.norm()))
        })
    })
}

/// **Whether two walls come together beside an edge alone** whose other face
/// rests on the other wall, or on that one's neighbour: with a short stretch
/// beside the corner left out of a section, the two stand apart.
fn beside<T: geom_brep::ScalarLanes>(
    (x, a): (Placed<'_, T>, &Swept),
    (y, b): (Placed<'_, T>, &Swept),
    band: Band,
) -> bool {
    let read = || {
        let pair = sections(a, b, 0.0, band)?;
        let neighbours = |of: Placed<'_, T>, wall: &Swept| -> Vec<(f64, FaceKey, Swept)> {
            (of.beside().into_iter())
                .filter_map(|face| {
                    let next = of.on(face).swept()?;
                    Some((joint(wall, &next, band)?, face, next))
                })
                .collect()
        };
        let (mine, its) = (neighbours(x, a), neighbours(y, b));
        let whole = |s: &Section| (s.curve.eval(s.at(1.0)) - s.curve.eval(s.at(0.0))).norm();
        let cut = |s: &Section, u: f64| {
            let by = certified_hi(
                point(pair.near.most()) * Interval::integer(RUN) / point(certified_lo(whole(s))),
            );
            let (from, to) = if u == 0.0 { (by, 1.0) } else { (0.0, 1.0 - by) };
            (by < 0.5).then(|| Section {
                curve: s.curve.clone(),
                span: s.over((from, to)),
            })
        };
        let [one, two] = &pair.sections;
        for &count in &pair.met {
            let copy = two.copy(&a.screw, count)?;
            let shown = mine.iter().any(|(u, face, next)| {
                cut(one, *u).is_some_and(|short| sections_apart(&short, &copy, &pair.near))
                    && (rest((x.on(*face), next), (y, b), band).is_some()
                        || its.iter().any(|(_, other, wall)| {
                            rest((x.on(*face), next), (y.on(*other), wall), band).is_some()
                        }))
            }) || its.iter().any(|(u, face, next)| {
                cut(&copy, *u).is_some_and(|short| sections_apart(one, &short, &pair.near))
                    && rest((x, a), (y.on(*face), next), band).is_some()
            });
            if !shown {
                return None;
            }
        }
        Some(())
    };
    read().is_some()
}

/// The places along the section that are asked whether they stand over a flat
/// face: the first that is not at its rim answers.
const OVER: [f64; 3] = [0.5, 0.25, 0.75];

/// How many times the height of a plane is read again where a turn of the wall
/// meets it: a plane that leans by rounding is met at the first.
const MEETS: usize = 3;

/// A wall against a flat face square to its axis (module docs). Where the wall
/// rests on one that the face ends at, it comes near the face beside that rim
/// alone.
fn flat<T: geom_brep::ScalarLanes>(
    (x, wall): (Placed<'_, T>, &Swept),
    of: Placed<'_, T>,
    least: f64,
    band: Band,
) -> Told<T> {
    flat_read((x, wall), of, least, band).unwrap_or(Told::Untold)
}

fn flat_read<T: geom_brep::ScalarLanes>(
    (x, wall): (Placed<'_, T>, &Swept),
    of: Placed<'_, T>,
    least: f64,
    band: Band,
) -> Option<Told<T>> {
    let surface = of.body.proven_face(of.face).surface().ok()?;
    let geom::Surface::Plane { frame } = surface else {
        return None;
    };
    let plane = frame.structure_brackets()?;
    let frame = &wall.screw.frame;
    let normal = of.vec(plane.axis());
    let (n, up) = (
        (normal.dot(frame.u_ref()), normal.dot(frame.v_ref())),
        normal.dot(frame.axis()),
    );
    let slope = ((n.0.powi(2) + n.1.powi(2)).sqrt() / up).abs();
    let swift = slope * point(wall.radii.1) * wall.screw.rate().abs();
    if !positive(certified_lo(Interval::one() - swift)) {
        return None;
    }
    // A stored rim is off its wall, and the face off its plane, by no more
    // than the tolerance.
    let apart =
        certified_hi(point(least) + point(wall.strays) + Interval::integer(3) * point(band.zero()));
    let on = of.point(plane.origin());
    // Whether the wall's point at the share `u`, in the plane, stands over the face.
    let over = |u: f64| -> Option<bool> {
        let (x, y, z) = frame.local(wall.section.curve.eval(wall.section.at(u)));
        let mut h = z;
        let mut p = frame.at_local((x, y, z));
        for _ in 0..MEETS {
            let off = (p - on).dot(normal) / up;
            h = point((h - off).middle()?);
            p = frame.at_local({
                let (s, c) = (wall.screw.rate() * (h - z)).sin_cos();
                (c * x - s * y, s * x + c * y, h)
            });
        }
        let off = certified_hi((p - on).dot(normal).abs());
        if !positive(band.escalate() - off) {
            return None;
        }
        // In the face's own body, where its rims are.
        let p = match of.at {
            None => p,
            Some(motion) => motion.inverse().ok()?.transform_point(p),
        };
        let held = |x: Interval| Some(T::from_f64(x.middle()?));
        let p = Point3::new(held(p.x)?, held(p.y)?, held(p.z)?);
        let geom::Surface::Plane { frame } = surface else {
            return None;
        };
        crate::solid_contain::point_in_face(of.body, of.face, frame.axis(), p, band)
            .ok()
            .flatten()
    };
    let foot = OVER.into_iter().find_map(over);
    let rims = of.edges();
    let clear = |edge: &EdgeKey| rim_apart(wall, of, *edge, apart, band);
    if foot == Some(false) && rims.iter().all(clear) {
        return Some(Told::Apart);
    }
    if least > 0.0 || foot == Some(true) {
        return None;
    }
    // The rim that it rests on answers for what it comes near. It parts what the
    // wall runs past it at one end from what it does at the other, so a foot is
    // asked of each; a wall that lies along the rim whole leaves none to ask.
    let mut rested = foot == Some(false);
    for edge in rims.iter().filter(|edge| !clear(edge)) {
        let face = crate::wedge_reach::edge_faces(of.body, *edge)
            .into_iter()
            .find(|&face| face != of.face)?;
        let on = of.on(face);
        let own = on.swept()?;
        match rest((x, wall), (on, &own), band) {
            Some(rest) => {
                let free = |u: f64| over(u) == Some(false);
                if !rest.past.into_iter().flatten().all(free) {
                    return None;
                }
                rested = true;
            }
            None if beside((x, wall), (on, &own), band) => {}
            None => return None,
        }
    }
    rested.then_some(Told::Beside)
}

/// Whether a rim of a flat face keeps farther than `apart` and the band from
/// `wall`: by the thread's wall that it lies on, or by how far it is from the
/// axis.
fn rim_apart<T: geom_brep::ScalarLanes>(
    wall: &Swept,
    of: Placed<'_, T>,
    edge: EdgeKey,
    apart: f64,
    band: Band,
) -> bool {
    let beside = crate::wedge_reach::edge_faces(of.body, edge)
        .into_iter()
        .filter(|&face| face != of.face)
        .find_map(|face| of.on(face).swept());
    if let Some(beside) = beside
        && walls_apart(wall, &beside, apart, band)
    {
        return true;
    }
    from_axis(of, edge, &wall.screw.frame).is_some_and(|(near, far)| {
        let room = max_bound(
            certified_lo(point(near) - point(wall.radii.1)),
            certified_lo(point(wall.radii.0) - point(far)),
        );
        positive(certified_lo(
            point(room) - point(apart) - point(band.escalate()),
        ))
    })
}

/// Between which distances from `frame`'s axis an edge's curve lies. `None`
/// for a curve that is neither a line nor a circle square to the axis.
fn from_axis<T: geom_brep::ScalarLanes>(
    of: Placed<'_, T>,
    edge: EdgeKey,
    frame: &Frame<Interval>,
) -> Option<(f64, f64)> {
    let curve = of.body.proven_edge(edge).certified()?;
    let carrier = curve.carrier().structure_brackets()?;
    let off = |p: Point3<Interval>| {
        let (x, y, _) = frame.local(of.point(p));
        (x, y)
    };
    let size = |p: (Interval, Interval)| (p.0.powi(2) + p.1.powi(2)).sqrt();
    match carrier {
        geom::Curve3::Line(_) => {
            let (a, b) = curve.params();
            let held = |x: T| x.structure_ends().map(Interval::from);
            let [p, q] = [held(a)?, held(b)?].map(|t| off(carrier.eval(t)));
            let along = (q.0 - p.0, q.1 - p.1);
            // The nearest place of the line, or the nearer end: any place at all
            // bounds nothing, so the least is taken over the span's enclosure.
            let long = along.0.powi(2) + along.1.powi(2);
            let t = Interval::zero() - (p.0 * along.0 + p.1 * along.1) / long;
            let ends = (size(p), size(q));
            let far = max_bound(certified_hi(ends.0), certified_hi(ends.1));
            let near = min_bound(certified_lo(ends.0), certified_lo(ends.1));
            let inside = certified_lo(t) < 1.0 && certified_hi(t) > 0.0;
            let outside = certified_lo(t) >= 1.0 || certified_hi(t) <= 0.0;
            match (inside, outside) {
                (_, true) => Some((near, far)),
                (true, _) => {
                    let across = ((p.0 * along.1 - p.1 * along.0) / long.sqrt()).abs();
                    Some((min_bound(near, certified_lo(across)), far))
                }
                _ => None,
            }
        }
        geom::Curve3::Circle(circle) => {
            let own = circle.frame();
            let middle = size(off(own.origin()));
            // A circle that leans is no farther out than its radius, and no
            // nearer in than it is drawn short.
            let lean = of.vec(own.axis()).dot(frame.axis()).abs();
            let radius = circle.radius();
            Some((
                max_bound(
                    certified_lo(radius * lean - middle),
                    certified_lo(middle - radius),
                ),
                certified_hi(radius + middle),
            ))
        }
        _ => None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows;
