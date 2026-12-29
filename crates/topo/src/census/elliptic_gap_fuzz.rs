//! **What [`elliptic_gap`] parts is apart, and what is apart by more than
//! [`CLEAR`] it parts**, over random pairs of an elliptic wall and a round or
//! elliptic one, each leaned any way up to 60° and cut by two parallel planes,
//! the two faces' planes tilted off each other in half the draws, and every
//! pair turned by a rigid motion of its own.
//!
//! The oracle reads the two faces alone. A pair meets where a ruling of one
//! crosses the other's wall between its ends, a quadratic's root, or where at a
//! height that both reach the one's section stands on both sides of the
//! other's wall: a pair that shares a sliver of height crosses between the
//! rulings. A pair that does not meet is as far apart as the nearest two of the rulings drawn on
//! each, an upper bound on the distance that is over it by no more than the
//! rulings' spacing leaves.

#![allow(clippy::unwrap_used)]

test_utils::gated_to![
    "crates/topo/src/census/elliptic_gap.rs",
    "crates/topo/src/census/face_pair.rs",
    "crates/geom/src/cover.rs",
];

use core::f64::consts::TAU;

use geom::cover::{Around, Cover, CoverSpan, ParamWindow};
use geom::{Frame, SectionAxes, Surface};
use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};
use test_utils::fuzz::Rng;

use super::depth_gap::{Proposed, Read, Source};
use super::elliptic_gap::apart_from_a_wall;

/// The least distance between two faces that is always proved, on walls of
/// radius 0.2 to 2.
const CLEAR: f64 = 0.02;

/// The rulings drawn on a wall.
const RULINGS: u32 = 96;

/// A rigid motion, by the images of the origin and the axes.
#[derive(Clone, Copy, Debug)]
struct Pose {
    at: Point3<f64>,
    axes: [Vec3<f64>; 3],
}

impl Pose {
    const STILL: Self = Self {
        at: Point3::new(0.0, 0.0, 0.0),
        axes: [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ],
    };

    fn draw(r: &mut Rng) -> Self {
        let mut dir = || loop {
            let v = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
            if (0.1..1.0).contains(&v.norm()) {
                break v.normalize();
            }
        };
        let (z, x) = (dir(), dir());
        let x = x.cross(z).normalize();
        Self {
            at: Point3::origin() + dir() * 3.0,
            axes: [x, z.cross(x), z],
        }
    }

    fn vector(&self, v: Vec3<f64>) -> Vec3<f64> {
        self.axes[0] * v.x + self.axes[1] * v.y + self.axes[2] * v.z
    }

    fn point(&self, p: Point3<f64>) -> Point3<f64> {
        self.at + self.vector(p - Point3::origin())
    }

    fn back(&self, p: Point3<f64>) -> Point3<f64> {
        let v = p - self.at;
        let [x, y, z] = self.axes.map(|a| v.dot(a));
        Point3::new(x, y, z)
    }

    /// Turned by up to a radian about a drawn axis through the origin, or by
    /// next to nothing.
    fn tilt(r: &mut Rng) -> Self {
        let about = Self::draw(r).axes[2];
        let by = if r.unit() < 0.3 {
            r.log_uniform(1e-16, 1e-3)
        } else {
            r.range(0.0, 1.0)
        };
        let turned = |v: Vec3<f64>| {
            v * by.cos() + about.cross(v) * by.sin() + about * (about.dot(v) * (1.0 - by.cos()))
        };
        Self {
            axes: Self::STILL.axes.map(turned),
            ..Self::STILL
        }
    }

    /// This motion, then `next`.
    fn then(self, next: Self) -> Self {
        Self {
            at: next.point(self.at),
            axes: self.axes.map(|a| next.vector(a)),
        }
    }
}

/// A wall whose section square to its axis is `semi.0` by `semi.1`, its axis
/// through `at` in `z = 0` and moved by `lean` for each unit it rises, from
/// one height to another.
#[derive(Clone, Copy, Debug)]
struct Face {
    at: (f64, f64),
    lean: (f64, f64),
    semi: (f64, f64),
    run: (f64, f64),
    /// The part of the turn that is the face's, by the section's angle.
    turn: (f64, f64),
    /// Where it all stands.
    pose: Pose,
}

impl Face {
    /// `round` for a round wall.
    fn draw(r: &mut Rng, round: bool) -> Self {
        let at = (r.range(-2.0, 2.0), r.range(-2.0, 2.0));
        let (turn, steep) = (r.range(0.0, TAU), r.range(0.0, 1.7));
        let a = r.log_uniform(0.2, 2.0);
        let b = if round { a } else { a * r.range(0.3, 0.99) };
        let lo = r.range(-1.5, 1.0);
        Self {
            at,
            lean: (steep * turn.cos(), steep * turn.sin()),
            semi: (a, b),
            run: (lo, lo + r.log_uniform(0.2, 3.0)),
            turn: (0.0, TAU),
            pose: Pose::STILL,
        }
    }

    /// The same wall over a part of its turn.
    fn part(self, r: &mut Rng) -> Self {
        let from = r.range(0.0, TAU);
        Self {
            turn: (from, from + r.range(0.3, 5.5)),
            ..self
        }
    }

    fn moved(self, by: Pose) -> Self {
        Self {
            pose: self.pose.then(by),
            ..self
        }
    }

    fn whole(&self) -> bool {
        self.turn.1 - self.turn.0 >= TAU
    }

    /// Whether the face's turn holds the section's angle of a point of its
    /// wall `(cos, sin)`.
    fn holds(&self, (c, s): (f64, f64)) -> bool {
        (s.atan2(c) - self.turn.0).rem_euclid(TAU) <= self.turn.1 - self.turn.0
    }

    /// `n + 1` angles over the turn, both ends among them.
    fn angles(&self, n: u32) -> impl Iterator<Item = f64> + use<> {
        let (a, b) = self.turn;
        (0..=n).map(move |i| a + (b - a) * f64::from(i) / f64::from(n))
    }

    fn axes(&self) -> [Vec3<f64>; 3] {
        let axis = Vec3::new(self.lean.0, self.lean.1, 1.0).normalize();
        let x = Vec3::new(1.0, 0.0, 0.0);
        let u = (x - axis * axis.x).normalize();
        [u, axis.cross(u), axis]
    }

    fn origin(&self) -> Point3<f64> {
        Point3::new(self.at.0, self.at.1, 0.0)
    }

    /// Where the ruling through `foot` meets the height `z`.
    fn up(&self, foot: Vec3<f64>, z: f64) -> Point3<f64> {
        let axis = self.axes()[2];
        self.origin() + foot + axis * ((z - foot.z) / axis.z)
    }

    fn rulings(&self) -> Vec<[Point3<f64>; 2]> {
        let [u, v, _] = self.axes();
        self.angles(RULINGS)
            .map(|t| {
                let foot = u * (self.semi.0 * t.cos()) + v * (self.semi.1 * t.sin());
                [self.run.0, self.run.1].map(|z| self.pose.point(self.up(foot, z)))
            })
            .collect()
    }

    /// Whether the segment crosses this face.
    fn crossed(&self, ends: [Point3<f64>; 2]) -> bool {
        let [p, q] = ends.map(|p| self.pose.back(p));
        let [u, v, _] = self.axes();
        let flat = |w: Vec3<f64>| (w.dot(u) / self.semi.0, w.dot(v) / self.semi.1);
        let ((px, py), (dx, dy)) = (flat(p - self.origin()), flat(q - p));
        let (a, b) = (dx * dx + dy * dy, px * dx + py * dy);
        let root = (b * b - a * (px * px + py * py - 1.0)).sqrt();
        [(-b - root) / a, (-b + root) / a].into_iter().any(|t| {
            let z = p.z + (q.z - p.z) * t;
            let on = (px + dx * t, py + dy * t);
            (0.0..=1.0).contains(&t) && self.run.0 <= z && z <= self.run.1 && self.holds(on)
        })
    }

    /// Whether this face's section at `z` crosses `other`'s, both ends of the
    /// step that it crosses in standing within `other`'s turn and run.
    fn astride(&self, other: &Self, z: f64) -> bool {
        let [u, v, _] = self.axes();
        let [p, q, _] = other.axes();
        let at = |t: f64| {
            let foot = u * (self.semi.0 * t.cos()) + v * (self.semi.1 * t.sin());
            let there = other.pose.back(self.pose.point(self.up(foot, z)));
            let off = there - other.origin();
            let on = (off.dot(p) / other.semi.0, off.dot(q) / other.semi.1);
            (on, there.z)
        };
        let seen: Vec<_> = self.angles(8 * RULINGS).map(at).collect();
        seen.windows(2).any(|w| {
            let out = |((x, y), _): ((f64, f64), f64)| x.hypot(y) > 1.0;
            let within = |z: f64| other.run.0 <= z && z <= other.run.1;
            out(w[0]) != out(w[1]) && w.iter().all(|&(on, z)| other.holds(on) && within(z))
        })
    }

    /// The rim at `z` as its centre, and its principal halves by their
    /// directions and lengths, and the section's angle of the first.
    fn rim(&self, z: f64) -> (Point3<f64>, Vec3<f64>, (f64, f64), f64) {
        let [u, v, _] = self.axes();
        let flat = |w: Vec3<f64>| self.up(w, z) - self.up(Vec3::new(0.0, 0.0, 0.0), z);
        let (p, q) = (flat(u * self.semi.0), flat(v * self.semi.1));
        let t = 0.5 * (2.0 * p.dot(q)).atan2(p.dot(p) - q.dot(q));
        let (major, minor) = (p * t.cos() + q * t.sin(), q * t.cos() - p * t.sin());
        let centre = self.up(Vec3::new(0.0, 0.0, 0.0), z);
        (centre, major, (major.norm(), minor.norm()), t)
    }

    /// The face as the gap reads it: its carrier, and the hull of its rims,
    /// and their axis.
    fn read<T: Decide>(&self) -> (Surface<T>, Read<T>) {
        let point = |p: Point3<f64>| self.pose.point(p).map(T::from_f64);
        let vector = |w: Vec3<f64>| self.pose.vector(w).map(T::from_f64);
        let [u, v, axis] = self.axes();
        let frame = Frame::new(point(self.origin()), vector(axis), vector(u));
        let section = SectionAxes::fixture_at(self.semi.0, self.semi.1, Tol::witness());
        let surface = if self.semi.0 == self.semi.1 {
            Surface::Cylinder {
                frame,
                radius: section.greatest_radius(),
            }
        } else {
            Surface::EllipticCylinder { frame, section }
        };
        let rim = |z| {
            let (centre, major, (a, b), t) = self.rim(z);
            let up = Vec3::new(0.0, 0.0, 1.0);
            let at = Frame::new(point(centre), vector(up), vector(major.normalize()));
            let span = if self.whole() {
                CoverSpan::Whole
            } else {
                let [lo, hi] = [self.turn.0, self.turn.1].map(|x| T::from_f64(x - t));
                CoverSpan::Window(ParamWindow::new(lo, hi))
            };
            Cover::arc(&at, (T::from_f64(a), T::from_f64(b)), span).unwrap()
        };
        let start = point(self.up(Vec3::new(0.0, 0.0, 0.0), self.run.0));
        let up = Frame::new(
            start,
            vector(Vec3::new(0.0, 0.0, 1.0)),
            vector(Vec3::new(1.0, 0.0, 0.0)),
        );
        let end = |t: f64| {
            let foot = u * (self.semi.0 * t.cos()) + v * (self.semi.1 * t.sin());
            point(self.up(foot, self.run.0))
        };
        let ends = if self.whole() {
            (start, start)
        } else {
            (end(self.turn.0), end(self.turn.1))
        };
        let read = Read {
            cover: rim(self.run.0).hull(rim(self.run.1)).convex(),
            segments: Vec::new(),
            depths: vec![Proposed {
                depth: Around::Line(up.axis_line()),
                source: Source::Arc(ends.0, ends.1),
            }],
        };
        (surface, read)
    }
}

/// The least distance between two segments.
fn between([p, q]: [Point3<f64>; 2], [r, s]: [Point3<f64>; 2]) -> f64 {
    let (d, e, w) = (q - p, s - r, p - r);
    let (a, b, c) = (d.dot(d), d.dot(e), e.dot(e));
    let (f, g) = (d.dot(w), e.dot(w));
    let square = a * c - b * b;
    let mut x = if square > 1e-14 * a * c {
        ((b * g - c * f) / square).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let y = ((b * x + g) / c).clamp(0.0, 1.0);
    x = ((b * y - f) / a).clamp(0.0, 1.0);
    let far = |x: f64, y: f64| (p + d * x - (r + e * y)).norm();
    let ends = [(0.0, g / c), (1.0, (b + g) / c)].map(|(x, y)| far(x, y.clamp(0.0, 1.0)));
    ends.into_iter().fold(far(x, y), f64::min)
}

/// What the oracle says of a pair: `None` where they meet, and otherwise how
/// far apart.
fn oracle(x: &Face, y: &Face) -> Option<f64> {
    let (of_x, of_y) = (x.rulings(), y.rulings());
    let astride = |a: &Face, b: &Face| {
        let (lo, hi) = a.run;
        (0..=8).any(|i| a.astride(b, lo + (hi - lo) * f64::from(i) / 8.0))
    };
    let meet = of_x.iter().any(|&l| y.crossed(l))
        || of_y.iter().any(|&l| x.crossed(l))
        || astride(x, y)
        || astride(y, x);
    let gaps = of_x
        .iter()
        .flat_map(|&l| of_y.iter().map(move |&m| between(l, m)));
    (!meet).then(|| gaps.fold(f64::INFINITY, f64::min))
}

fn parted<T: Decide>(x: &Face, y: &Face) -> bool {
    parted_at::<T>(x, y, Band::linear(Tol::witness()).unwrap())
}

/// [`parted`] at a band of the row's own.
fn parted_at<T: Decide>(x: &Face, y: &Face, band: Band) -> bool {
    let ((sx, cx), (sy, cy)) = (x.read::<T>(), y.read::<T>());
    let is = |a, b| apart_from_a_wall(a, b, band);
    let read = is((&sx, &cx), (&sy, &cy));
    assert_eq!(
        read,
        is((&sy, &cy), (&sx, &cx)),
        "{x:?} {y:?}: turned round"
    );
    read
}

/// How many of `n` drawn pairs whose elliptic face is part of a turn, and the
/// partner too where `both`, are clear by the oracle, and the clear ones left.
fn parts<T: Decide>(label: &str, n: usize, both: bool) -> (usize, Vec<(f64, Face, Face)>) {
    let mut r = test_utils::fuzz::start(label);
    let (mut met, mut clear, mut left) = (0, 0, Vec::new());
    for i in 0..n {
        let x = Face::draw(&mut r, false).part(&mut r);
        let mut y = Face::draw(&mut r, i % 3 != 0);
        if both {
            y = y.part(&mut r);
        }
        if x.run.0 >= y.run.1 || y.run.0 >= x.run.1 {
            continue;
        }
        let (x, y) = turned(&mut r, i, x, y);
        let apart = parted::<T>(&x, &y);
        match oracle(&x, &y) {
            None => {
                met += 1;
                assert!(!apart, "{x:?} {y:?} meet; {}", test_utils::fuzz::replay());
            }
            Some(gap) if gap > CLEAR => {
                clear += 1;
                if !apart {
                    left.push((gap, x, y));
                }
            }
            Some(_) => {}
        }
    }
    left.sort_by(|a, b| b.0.total_cmp(&a.0));
    assert!(met * 20 > n && clear * 5 > n, "{met} met, {clear} clear");
    (clear, left)
}

/// **A wall that is part of a turn is parted from a whole one as it stands**,
/// at both scalars, and from another part of a turn but for the few that hook
/// into each other, each through the other's gap.
///
/// Mutants, each red: the partner read whole and not past the chord; the
/// chord's other side taken; the wall's own arc read as its whole section.
#[test]
fn a_part_of_a_turn_is_parted_as_it_stands() {
    let n = test_utils::fuzz::scaled(600);
    few(parts::<f64>("part of a turn", n, false));
    few(parts::<Interval>("part of a turn, boxed", n / 5, false));
    let (clear, left) = parts::<f64>("parts of two turns", 2 * n, true);
    assert!(left.len() * 50 < clear, "{} of {clear} left", left.len());
}

/// The pair moved by one motion, and in every other draw the second tilted off
/// the first before it, so that their rims are not parallel and each proposes
/// slabs of its own.
fn turned(r: &mut Rng, i: usize, x: Face, y: Face) -> (Face, Face) {
    let y = if i.is_multiple_of(2) {
        y
    } else {
        y.moved(Pose::tilt(r))
    };
    let by = Pose::draw(r);
    (x.moved(by), y.moved(by))
}

/// **Every clear pair whose rims are parallel is parted, and nearly every one
/// whose rims are tilted off each other**: those are cut along one's rims at a
/// time, and a pair that stands clear only past both rims' ends is left.
fn few((clear, left): (usize, Vec<(f64, Face, Face)>)) {
    let tilted = |x: &Face, y: &Face| (x.pose.axes[2] - y.pose.axes[2]).norm() > 0.0;
    let level: Vec<_> = left.iter().filter(|(_, x, y)| !tilted(x, y)).collect();
    let (first, replay) = (level.first(), test_utils::fuzz::replay());
    assert!(
        level.is_empty(),
        "{} of {clear} left: {first:#?}; {replay}",
        level.len()
    );
    assert!(
        left.len() * 20 < clear + 40,
        "{} tilted of {clear} left; {replay}",
        left.len()
    );
}

/// Draws `n` pairs and holds each to the oracle at `T`.
fn hold<T: Decide>(label: &str, n: usize) {
    let mut r = test_utils::fuzz::start(label);
    let (mut met, mut clear, mut left) = (0, 0, Vec::new());
    for i in 0..n {
        let x = Face::draw(&mut r, false);
        // A level plane parts a pair that shares no height, and the caps'
        // normals prove it before this reader is asked.
        let y = loop {
            let y = Face::draw(&mut r, i % 3 != 0);
            if x.run.0 < y.run.1 && y.run.0 < x.run.1 {
                break y;
            }
        };
        let (x, y) = turned(&mut r, i, x, y);
        let apart = parted::<T>(&x, &y);
        match oracle(&x, &y) {
            None => {
                met += 1;
                assert!(!apart, "{x:?} {y:?} meet; {}", test_utils::fuzz::replay());
            }
            Some(gap) if gap > CLEAR => {
                clear += 1;
                if !apart {
                    left.push((gap, x, y));
                }
            }
            Some(_) => {}
        }
    }
    left.sort_by(|a, b| b.0.total_cmp(&a.0));
    few((clear, left));
    assert!(met * 10 > n && clear * 10 > n, "{met} met, {clear} clear");
}

#[test]
fn a_pair_about_an_elliptic_wall_is_parted_as_it_stands() {
    hold::<f64>("elliptic gap", test_utils::fuzz::scaled(300));
}

#[test]
fn a_pair_about_an_elliptic_wall_is_parted_as_it_stands_at_the_enclosure_scalar() {
    hold::<Interval>("elliptic gap, boxed", test_utils::fuzz::scaled(60));
}

/// A wall of semi-axes 1 and 0.8 leaned by `(0.7, −0.4)`, and what stands in
/// it or off it by `gap`: a sleeve on its own axis, and a round pin along that
/// axis that is nearest it at the end of one semi-axis.
fn beside(gap: f64) -> (Face, [(&'static str, Face); 3]) {
    let wall = Face {
        at: (0.0, 0.0),
        lean: (0.7, -0.4),
        semi: (1.0, 0.8),
        run: (0.0, 2.0),
        turn: (0.0, TAU),
        pose: Pose::STILL,
    };
    let moved = |far: f64, r: f64| {
        // Along the wall's `u`, down its axis to `z = 0`.
        let foot = wall.up(wall.axes()[0] * far, 0.0);
        Face {
            at: (foot.x, foot.y),
            semi: (r, r),
            ..wall
        }
    };
    let sleeve = Face {
        semi: (1.0 - gap, 0.8 - gap),
        ..wall
    };
    let cases = [
        ("a sleeve", sleeve),
        ("a pin inside", moved(1.0 - 0.3 - gap, 0.3)),
        ("a pin beside", moved(1.0 + 0.3 + gap, 0.3)),
    ];
    (wall, cases)
}

/// **A touch is never parted, and a small gap is**: all round a sleeve down
/// to 1e-4 of the wall's radius past the pads, beside a pin that stands off it
/// down to 1e-5, and beside one inside it down to a few hundred bands.
///
/// Mutants, each red: the pads left out of a gap; the turn's cap at 64.
#[test]
fn a_touch_is_left_and_a_small_gap_is_parted() {
    let zero = Tol::witness().eps();
    // The third is past the band's escalation, and inside the two pads.
    for gap in [0.0, zero, 15.0 * zero, -zero, -1e-3] {
        let (wall, cases) = beside(gap);
        // A sleeve wider than the wall by more than the band goes round it.
        let on = usize::from(gap < -zero);
        for (what, other) in cases.into_iter().skip(on) {
            assert!(!parted::<f64>(&wall, &other), "{what} at {gap:e}");
            assert!(
                !parted::<Interval>(&wall, &other),
                "{what} at {gap:e}, boxed"
            );
        }
    }
    for gap in [1e-4, 1e-3, 0.1] {
        let (wall, cases) = beside(gap + 30.0 * zero);
        for (what, other) in cases {
            assert!(parted::<f64>(&wall, &other), "{what} at {gap:e}");
            assert!(
                parted::<Interval>(&wall, &other),
                "{what} at {gap:e}, boxed"
            );
        }
    }
    for (gap, at) in [(300.0 * zero, 1), (1e-5, 2)] {
        let (wall, cases) = beside(gap.max(300.0 * zero));
        let (what, other) = cases[at];
        assert!(parted::<f64>(&wall, &other), "{what} at {gap:e}");
    }
}

/// **A pin that pokes out of the wall on one side only is never inside it**,
/// whichever side that is: by a thousandth of the wall's radius, at sixteen
/// places round it.
///
/// Mutant, red: any one piece of the turn left unread.
#[test]
fn a_pin_that_pokes_out_on_one_side_is_not_inside() {
    let (wall, _) = beside(0.0);
    let [u, v, _] = wall.axes();
    for i in 0..16 {
        let t = TAU * (f64::from(i) + 0.5) / 16.0;
        let (c, s) = (t.cos(), t.sin());
        let out = Vec3::new(c / wall.semi.0, s / wall.semi.1, 0.0).normalize();
        let r = 0.2;
        for (gap, inside) in [(-1e-3, false), (1e-3, true)] {
            let (x, y) = (
                wall.semi.0 * c - out.x * (r + gap),
                wall.semi.1 * s - out.y * (r + gap),
            );
            let foot = wall.up(u * x + v * y, 0.0);
            let pin = Face {
                at: (foot.x, foot.y),
                semi: (r, r),
                ..wall
            };
            assert_eq!(parted::<f64>(&wall, &pin), inside, "{t} by {gap}");
        }
    }
}

/// **A level rod beside a leaned wall, square to its normal**, `gap` off it
/// where the wall's angle is `t`: in the wall where that is under zero. The
/// rod's axis runs in the wall's rim planes, so no plane square to a rim cuts
/// the rod in a section.
fn rod(r: &mut Rng, wall: &Face, t: f64, gap: f64) -> Face {
    let [u, v, _] = wall.axes();
    let radius = r.range(0.2, 0.8);
    let n = (u * (t.cos() / wall.semi.0) + v * (t.sin() / wall.semi.1)).normalize();
    let foot = u * (wall.semi.0 * t.cos()) + v * (wall.semi.1 * t.sin());
    let (lo, hi) = wall.run;
    let touch = wall.up(foot, lo + (hi - lo) * r.range(0.4, 0.6));
    let along = Vec3::new(0.0, 0.0, 1.0).cross(n).normalize();
    Face {
        at: (0.0, 0.0),
        lean: (0.0, 0.0),
        semi: (radius, radius),
        run: (-r.range(1.0, 2.0), r.range(1.0, 2.0)),
        turn: (0.0, TAU),
        pose: Pose {
            at: touch + n * (radius + gap),
            axes: [n, along.cross(n), along],
        },
    }
}

/// **A rod that is let into a wall or touches it is never parted from it, and
/// one that stands off it is**, however the pair is turned.
///
/// On the world's own axes the cosine that a section is divided by is zero
/// here, and turned it is a rounding of it, which made a section of 1e16 whose
/// rounding was taken for a bound.
///
/// Mutant, red: a section made without asking whether it is shorter than its
/// face.
#[test]
fn a_level_rod_is_parted_only_where_it_stands_off() {
    let mut r = test_utils::fuzz::start("a level rod");
    let zero = Tol::witness().eps();
    for i in 0..test_utils::fuzz::scaled(500) {
        let mut wall = Face::draw(&mut r, false);
        wall.run.1 = wall.run.0 + r.range(1.5, 3.0);
        let t = if i % 2 == 0 {
            // The normal at an odd eighth or sixteenth of a turn.
            let at = TAU * (2.0 * f64::from(u32::try_from(r.below(8)).unwrap()) + 1.0) / 16.0;
            (at.sin() * wall.semi.1).atan2(at.cos() * wall.semi.0)
        } else {
            r.range(0.0, TAU)
        };
        let gap = [-r.range(0.005, 0.08), 0.0, -zero, zero, CLEAR][i % 5];
        let by = if i % 10 < 2 {
            Pose::STILL
        } else {
            Pose::draw(&mut r)
        };
        let rod = rod(&mut r, &wall, t, gap).moved(by);
        let wall = wall.moved(by);
        let what = || {
            format!(
                "{gap:e} at {t}: {wall:?} {rod:?}; {}",
                test_utils::fuzz::replay()
            )
        };
        assert_eq!(parted::<f64>(&wall, &rod), gap == CLEAR, "{}", what());
        if i % 10 == 3 {
            assert_eq!(
                parted::<Interval>(&wall, &rod),
                gap == CLEAR,
                "boxed, {}",
                what()
            );
        }
    }
}

/// **A rod that touches a wall is not parted from it however little it is
/// turned out of level**: about the normal at its touch, by 2e-10 to 1e-6 of a
/// radian, so the touch stays and the cosine that a section is
/// divided by is as small and no rounding.
///
/// It is read at a tight band whatever the run's, for the pads there are
/// least over the rounding of a long section.
///
/// Mutant: a section made up to `4e9` of its face's lengths parts one in some
/// hundreds, which the row's own effort mostly meets. The bound itself is
/// pinned beside the section, `a_section_is_made_up_to_four_of_its_face_long`.
#[test]
fn a_rod_a_little_out_of_level_is_not_parted_from_the_wall_it_touches() {
    let mut r = test_utils::fuzz::start("a rod a little out of level");
    let band = Band::new(1.37e-12, 1.37e-11).unwrap();
    for i in 0..test_utils::fuzz::scaled(600) {
        let mut wall = Face::draw(&mut r, false);
        wall.run.1 = wall.run.0 + r.range(1.5, 3.0);
        let t = r.range(0.0, TAU);
        let mut rod = rod(&mut r, &wall, t, 0.0);
        let [n, across, along] = rod.pose.axes;
        let by = r.log_uniform(2e-10, 1e-6) * if i % 2 == 0 { 1.0 } else { -1.0 };
        rod.pose.axes = [
            n,
            across * by.cos() - along * by.sin(),
            along * by.cos() + across * by.sin(),
        ];
        let pose = Pose::draw(&mut r);
        let (wall, rod) = (wall.moved(pose), rod.moved(pose));
        assert!(
            !parted_at::<f64>(&wall, &rod, band),
            "{by:e} out of level at {t}: {wall:?} {rod:?}; {}",
            test_utils::fuzz::replay()
        );
    }
}

/// **A partner that ends within the pads short of an arc's end is not parted
/// from it.** The partner is an arc of a round wall that ends there and comes to
/// it square to the chord, so that it is narrow at the chord.
///
/// Mutant, red: the chord's plane held at the face and not a pad off it.
#[test]
fn a_partner_at_an_arcs_end_is_parted_only_past_the_pads() {
    let mut r = test_utils::fuzz::start("at an arc's end");
    let zero = Tol::witness().eps();
    for i in 0..test_utils::fuzz::scaled(400) {
        let mut arc = Face::draw(&mut r, false);
        let from = r.range(0.0, TAU);
        arc.turn = (from, from + TAU * r.range(0.2, 0.7));
        let [u, v, axis] = arc.axes();
        let at = |t: f64| u * (arc.semi.0 * t.cos()) + v * (arc.semi.1 * t.sin());
        let (p, q) = (at(arc.turn.0), at(arc.turn.1));
        // Off the chord, on the side that the arc is on.
        let m = axis.cross(q - p).normalize();
        let m = if (at(0.5 * (arc.turn.0 + arc.turn.1)) - p).dot(m) > 0.0 {
            m
        } else {
            -m
        };
        let gap = [0.0, 3.0 * zero, 15.0 * zero, 20.0 * zero, CLEAR][i % 5];
        // A round wall about a point to the side of the end, which leaves the
        // end along `−m`.
        let (radius, side) = (r.range(0.3, 1.0), (q - p).normalize());
        let side = if i % 2 == 0 { side } else { -side };
        let foot = arc.up(p - m * gap + side * radius, 0.0);
        let to = |d: Vec3<f64>| d.dot(v).atan2(d.dot(u));
        // From the end, turning toward `−m`.
        let start = to(-side);
        let way = (to(-m) - start + 0.5 * TAU).rem_euclid(TAU) - 0.5 * TAU;
        let far = start + 0.4 * way.signum();
        let pin = Face {
            at: (foot.x, foot.y),
            semi: (radius, radius),
            turn: (start.min(far), start.max(far)),
            ..arc
        };
        let by = Pose::draw(&mut r);
        let (arc, pin) = (arc.moved(by), pin.moved(by));
        let replay = test_utils::fuzz::replay();
        assert_eq!(
            parted::<f64>(&arc, &pin),
            gap == CLEAR,
            "{gap:e}: {arc:?} {pin:?}; {replay}"
        );
    }
}
