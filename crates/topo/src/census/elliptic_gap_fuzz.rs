//! **What [`elliptic_gap`] parts is apart, and what is apart by more than
//! [`CLEAR`] it parts**, over random pairs of an elliptic wall and a round or
//! elliptic one, each leaned any way up to 60° and cut by two level planes.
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

use geom::cover::{Around, Cover, CoverSpan};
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

/// A wall whose section square to its axis is `semi.0` by `semi.1`, its axis
/// through `at` in `z = 0` and moved by `lean` for each unit it rises, from
/// one height to another.
#[derive(Clone, Copy, Debug)]
struct Face {
    at: (f64, f64),
    lean: (f64, f64),
    semi: (f64, f64),
    run: (f64, f64),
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
        }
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
        (0..RULINGS)
            .map(|i| {
                let t = TAU * f64::from(i) / f64::from(RULINGS);
                let foot = u * (self.semi.0 * t.cos()) + v * (self.semi.1 * t.sin());
                [self.run.0, self.run.1].map(|z| self.up(foot, z))
            })
            .collect()
    }

    /// Whether the segment crosses this face.
    fn crossed(&self, [p, q]: [Point3<f64>; 2]) -> bool {
        let [u, v, _] = self.axes();
        let flat = |w: Vec3<f64>| (w.dot(u) / self.semi.0, w.dot(v) / self.semi.1);
        let ((px, py), (dx, dy)) = (flat(p - self.origin()), flat(q - p));
        let (a, b) = (dx * dx + dy * dy, px * dx + py * dy);
        let root = (b * b - a * (px * px + py * py - 1.0)).sqrt();
        [(-b - root) / a, (-b + root) / a].into_iter().any(|t| {
            let z = p.z + (q.z - p.z) * t;
            (0.0..=1.0).contains(&t) && self.run.0 <= z && z <= self.run.1
        })
    }

    /// Whether this face's section at `z` stands on both sides of `other`'s
    /// wall.
    fn astride(&self, other: &Self, z: f64) -> bool {
        let [u, v, _] = self.axes();
        let [p, q, _] = other.axes();
        let sides = (0..8 * RULINGS).map(|i| {
            let t = TAU * f64::from(i) / f64::from(8 * RULINGS);
            let foot = u * (self.semi.0 * t.cos()) + v * (self.semi.1 * t.sin());
            let off = self.up(foot, z) - other.origin();
            (off.dot(p) / other.semi.0).hypot(off.dot(q) / other.semi.1) > 1.0
        });
        let out = sides.filter(|&out| out).count();
        0 < out && out < 8 * RULINGS as usize
    }

    /// The rim at `z` as its centre, and its principal halves by their
    /// directions and lengths.
    fn rim(&self, z: f64) -> (Point3<f64>, Vec3<f64>, (f64, f64)) {
        let [u, v, _] = self.axes();
        let flat = |w: Vec3<f64>| self.up(w, z) - self.up(Vec3::new(0.0, 0.0, 0.0), z);
        let (p, q) = (flat(u * self.semi.0), flat(v * self.semi.1));
        let t = 0.5 * (2.0 * p.dot(q)).atan2(p.dot(p) - q.dot(q));
        let (major, minor) = (p * t.cos() + q * t.sin(), q * t.cos() - p * t.sin());
        let centre = self.up(Vec3::new(0.0, 0.0, 0.0), z);
        (centre, major, (major.norm(), minor.norm()))
    }

    /// The face as the gap reads it: its carrier, and the hull of its rims,
    /// and their axis.
    fn read<T: Decide>(&self) -> (Surface<T>, Read<T>) {
        let point = |p: Point3<f64>| p.map(T::from_f64);
        let vector = |w: Vec3<f64>| w.map(T::from_f64);
        let [u, _, axis] = self.axes();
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
            let (centre, major, (a, b)) = self.rim(z);
            let up = Vec3::new(0.0, 0.0, 1.0);
            let at = Frame::new(point(centre), vector(up), vector(major.normalize()));
            Cover::arc(&at, (T::from_f64(a), T::from_f64(b)), CoverSpan::Whole).unwrap()
        };
        let start = point(self.up(Vec3::new(0.0, 0.0, 0.0), self.run.0));
        let up = Frame::new(
            start,
            vector(Vec3::new(0.0, 0.0, 1.0)),
            vector(Vec3::new(1.0, 0.0, 0.0)),
        );
        let read = Read {
            cover: rim(self.run.0).hull(rim(self.run.1)).convex(),
            segments: Vec::new(),
            depths: vec![Proposed {
                depth: Around::Line(up.axis_line()),
                source: Source::Arc(start, start),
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
    let shared = (x.run.0.max(y.run.0), x.run.1.min(y.run.1));
    let meet = of_x.iter().any(|&l| y.crossed(l))
        || of_y.iter().any(|&l| x.crossed(l))
        || (0..=8).any(|i| x.astride(y, shared.0 + (shared.1 - shared.0) * f64::from(i) / 8.0));
    let gaps = of_x
        .iter()
        .flat_map(|&l| of_y.iter().map(move |&m| between(l, m)));
    (!meet).then(|| gaps.fold(f64::INFINITY, f64::min))
}

fn parted<T: Decide>(x: &Face, y: &Face) -> bool {
    let band = Band::linear(Tol::witness()).unwrap();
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
    assert!(
        left.is_empty(),
        "{} of {clear} clear pairs left, {met} met, the farthest apart: {:#?}; {}",
        left.len(),
        &left[..left.len().min(4)],
        test_utils::fuzz::replay()
    );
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
