//! **An operation's searches read the pairs of faces its operands' boxes
//! offer** (`topo::boolean`'s glue door, section door and section
//! certificate; DESIGN `[operations.local]`), off the trees the operands
//! hold.
//!
//! - Over the certification corpus, at `f64` and at `Interval`, each search
//!   reads the pairs, in the order, that boxing every face of both bodies
//!   and trying each against each reads, through the search's own filter
//!   of kinds, and the operation's region is the
//!   same ball to the bit. So is the reach that check 7 sizes its rays by.
//! - No search reads the cover of a face far from the change.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/face_boxes.rs",
    "crates/topo/src/boolean/glue.rs",
    "crates/topo/src/boolean/ops.rs",
    "crates/topo/src/boolean/mod.rs",
    "crates/topo/src/solid_contain.rs",
    "crates/topo/src/boxes.rs",
    "crates/topo/src/cover.rs",
    "crates/geom/src/cover.rs",
    "crates/bvh/src/",
    "crates/sweep/tests/common/",
];

use geom::SurfaceKind;
use geom_core::{Band, Interval, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use sweep::test_support::{at_rest, ball_poled_z_at, bowl_at, extruded, sketch_at};
use test_utils::fuzz;
use topo::boolean::levers::doors_pairs;
use topo::test_support::{face_covers_during, reach_both_ways, searched_both_ways, section_report};
use topo::{AtRestPolicy, Body, BooleanOp};

use crate::common::cert_corpus;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The corpus, and what it does not hold: a ball, a bowl and a plate of
/// many holes.
fn bodies<T: AtRestPolicy>() -> Vec<(String, Body<T>)> {
    let mut out = cert_corpus::corpus::<T>();
    let zero = Vec3::new(T::zero(), T::zero(), T::zero());
    out.push(("ball".into(), ball_poled_z_at(T::one(), zero, tol())));
    out.push(("bowl".into(), bowl_at(tol())));
    out.push(("plate".into(), plate(4, 3)));
    out
}

/// A plate of `ny` rows of `nx` holes of radius 0.2, a unit apart, 0.3
/// thick, with no hole at the origin.
fn plate<T: AtRestPolicy>(nx: u32, ny: u32) -> Body<T> {
    let v = |x: f64, y: f64| (Point2::new(x, y).map(T::from_f64), T::zero());
    let (w, h) = (f64::from(nx) - 0.5, f64::from(ny) - 0.5);
    let mut loops = vec![bulge_loop(vec![
        v(-0.5, -0.5),
        v(w, -0.5),
        v(w, h),
        v(-0.5, h),
    ])];
    for (i, j) in (0..nx).flat_map(|i| (0..ny).map(move |j| (i, j))) {
        if (i, j) != (0, 0) {
            loops.push(disc(f64::from(i), f64::from(j)));
        }
    }
    extruded(sketch_at(T::zero()), loops, T::from_f64(0.3), tol())
}

/// The circle of radius 0.2 about `(x, y)`, two half arcs.
fn disc<T: AtRestPolicy>(x: f64, y: f64) -> ProfileLoop<T> {
    let v = |x: f64| (Point2::new(x, y).map(T::from_f64), T::one());
    bulge_loop(vec![v(x - 0.2), v(x + 0.2)])
}

/// The pairs of kinds each of a boolean's searches reads, in
/// [`doors_pairs`]' order: the glue door's (and the section
/// certificate's), the section door's, the point touches' and the nodes'.
const SEARCHES: [fn(SurfaceKind, SurfaceKind) -> bool; 4] = [
    |_, _| true,
    geom_brep::pair_section::builds,
    |a, b| {
        let touches = |k| matches!(k, SurfaceKind::Sphere | SurfaceKind::Plane);
        touches(a) && touches(b)
    },
    |a, b| {
        use SurfaceKind::{Cone, Cylinder, Sphere};
        let nodes = |k| matches!(k, Cylinder | Cone | Sphere);
        nodes(a) && nodes(b)
    },
];

/// What the searches read, over every pair of bodies asked.
#[derive(Default, Debug)]
struct Tally {
    asked: usize,
    /// Pairs of faces there were, and those each search read.
    of: usize,
    read: [usize; 4],
    /// Bodies whose boxes do not meet.
    apart: usize,
}

impl Tally {
    /// Holds the two reads of `a` and `b` to each other.
    fn ask<T: AtRestPolicy + geom_core::Bounds>(&mut self, name: &str, a: &Body<T>, b: &Body<T>) {
        self.asked += 1;
        self.of += a.faces().count() * b.faces().count();
        let doors = doors_pairs(a, b, band());
        for (k, keep) in SEARCHES.into_iter().enumerate() {
            let (every, held) = searched_both_ways(a, b, keep, band());
            assert_eq!(held, every, "{name}, search {k}\n{}", fuzz::replay());
            assert_eq!(doors[k], every.0, "{name}, door {k}\n{}", fuzz::replay());
            self.read[k] += held.0.len();
            self.apart += usize::from(k == 0 && held.1.is_none());
        }
    }

    /// Every search read some pairs and left more, and bodies met and
    /// stood apart.
    fn covers(&self) {
        let [all, sections, touches, nodes] = self.read;
        assert!(
            touches > 10
                && nodes > 10
                && touches.max(nodes) < sections
                && sections < all
                && all * 3 < self.of * 2
                && self.apart * 20 > self.asked
                && self.apart * 4 < self.asked * 3,
            "{self:?}\n{}",
            fuzz::replay()
        );
    }
}

/// Every body against another of the corpus, turned and moved by up to
/// `reach` along each axis, `width` wide.
fn swept<T: AtRestPolicy + geom_core::Bounds>(
    name: &'static str,
    n: usize,
    wide: impl Fn(f64, f64) -> T,
) {
    let mut rng = fuzz::start(name);
    let mut tally = Tally::default();
    let bodies = bodies::<T>();
    for (at, (what, a)) in bodies.iter().enumerate() {
        for k in 0..fuzz::scaled(n) {
            let (other, b) = &bodies[(at + 1 + rng.below(bodies.len() - 1)) % bodies.len()];
            let axis = [
                UnitVec3::exact_x(),
                UnitVec3::exact_y(),
                UnitVec3::exact_z(),
            ];
            let turn = RigidMotion::rotation(axis[rng.below(3)], T::from_f64(rng.range(-3.0, 3.0)));
            let half = [0.0, 1e-6, 1e-2][k % 3];
            let mut by = || wide(rng.range(-2.0, 2.0), half);
            let motion = turn
                .unwrap()
                .translated(Vec3::new(by(), by(), by()))
                .unwrap();
            let b = topo::transform_rigid(b, &motion).unwrap();
            tally.ask(&format!("{what} against {other}"), a, &b);
        }
    }
    tally.covers();
}

/// The searches read what a scan of every pair reads, at `f64`.
#[test]
fn the_searches_read_the_pairs_a_full_scan_reads() {
    swept::<f64>("searched_pairs_f64", 6, |x, _| x);
}

/// The searches read what a scan of every pair reads, at `Interval`, of
/// bodies placed at a point and over a box of places.
#[test]
fn the_searches_read_the_pairs_a_full_scan_reads_over_a_box() {
    swept::<Interval>("searched_pairs_interval", 3, |x, w| {
        Interval::from_bounds(x - w, x + w)
    });
}

/// Check 7's reach about points in and past each body.
fn reaches<T: AtRestPolicy + geom_core::Bounds>(name: &'static str) {
    let mut rng = fuzz::start(name);
    let mut read = 0;
    for (what, body) in bodies::<T>() {
        for _ in 0..fuzz::scaled(4) {
            let mut at = || T::from_f64(rng.range(-4.0, 4.0));
            let q = Point3::new(at(), at(), at());
            for (every, boxed) in reach_both_ways(&body, q, band()) {
                assert_eq!(boxed, every, "{what}\n{}", fuzz::replay());
                read += usize::from(every.starts_with("Ok"));
            }
        }
    }
    assert!(read > 40, "{read} reaches read\n{}", fuzz::replay());
}

/// The boxes a finish makes give check 7 the reach that every face's cover
/// gives it, to the bit.
#[test]
fn a_finishs_boxes_give_the_reach_every_face_gives() {
    reaches::<f64>("finish_reach_f64");
    reaches::<Interval>("finish_reach_interval");
}

/// **A cut's searches read the covers of the faces about the new hole**,
/// however many holes stand far from it: the glue door, the reduction and
/// the section certificate read as many in a plate of one row of ten as in
/// one of four.
#[test]
fn a_cuts_searches_read_no_far_faces_cover() {
    let drill = at_rest(
        &extruded::<f64>(sketch_at(-0.1), vec![disc(0.0, 0.0)], 0.5, tol()),
        tol(),
    );
    let cut = |ny: u32| {
        let plate = at_rest(&plate::<f64>(10, ny), tol());
        let (read, pairs) = face_covers_during(|| {
            section_report(BooleanOp::Subtract, &plate, &drill, tol()).unwrap()
        });
        (read, pairs.len())
    };
    let (few, many) = (cut(1), cut(4));
    assert_eq!(
        few, many,
        "covers and certified pairs, at one row and at four"
    );
}
