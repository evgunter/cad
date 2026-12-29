//! **The shell's questions over several readings, a box against its members**:
//! whether a group of faces wraps its chart's period ([`super::cycles_wrap`]),
//! about an axis by a corner of it, and whether two moved walls cross away from
//! where they are joined ([`super::walls_cross`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom::{Frame, Surface};
use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Decide, Interval, Point3, Tol, Vec3};

use super::{BoundaryEdge, EdgeArc, MovedWall, cycle_of, cycles_wrap, walls_cross};
use crate::body::Body;
use crate::chart::Chart;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, SolidKey, VertexKey};
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{FaceGeometry, prism_ops, seamless_drum};

/// `count` of `pose`'s boxes against their members, of the harness's own widths
/// or of these, in ε.
fn run<P: core::fmt::Debug>(
    (site, seed, count): (&str, u64, usize),
    halves: Option<[f64; 2]>,
    mut pose: impl FnMut(&mut Draw) -> P,
    over: impl Fn(Interval, &P) -> Option<bool>,
    point: impl Fn(f64, &P) -> Option<bool>,
) -> Tally {
    let tol = Tol::witness();
    let mut draw = Draw(seed);
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..count {
        let pose = pose(&mut draw);
        let half = match halves {
            Some(halves) => draw.pick(&halves) * tol.eps(),
            None => draw.half(tol),
        };
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = over(p, &pose);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| point(p, &pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("{site}: {said:?} {tally:?}");
    tally
}

/// A place about the band's edges of `at`, still or moving.
fn beside(draw: &mut Draw, at: f64) -> Off {
    let by = [0.0, 0.0, 0.3, 0.97, 1.03, 5.0, 9.95, 10.05, 30.0].map(|n| n * Tol::witness().eps());
    let near = draw.pick(&by);
    let by = draw.pick(&[near, near, near, 0.2]);
    let sign = draw.pick(&[-1.0, 1.0]);
    (at, sign * by, draw.pick(&[0.0, 1.0, -1.0]))
}

/// Where a block's upright edge stands by the axis, and the group's cycles in the
/// order read: the block's top or bottom, or the rim of a drum about the axis;
/// and whether that edge is inside the group.
type Group = ([Off; 2], Vec<Cycle>, bool);

#[derive(Clone, Copy, Debug)]
enum Cycle {
    Top,
    Bottom,
    Rim,
}

fn wraps<T: AtRestPolicy>(p: T, (at, cycles, inside): &Group) -> Option<bool> {
    let tol = Tol::witness();
    let [x, y] = at.map(|o| off(p, o));
    let mut body = seamless_drum::<T>(1.0, 1.0, tol);
    let rim = |body: &Body<T>, face| cycle_of(body, body.proven_face(face).outer().0);
    let cap = body.faces().next().unwrap().0;
    let block = prism_ops(
        &mut body,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        (2.0, 3.0),
        |u, v, z| Point3::new(x + T::from_f64(u), y + T::from_f64(v), T::from_f64(z)),
        FaceGeometry::Certified,
        tol,
    );
    let about = Surface::Cylinder {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(T::one(), tol),
    };
    let chart = Chart::of(&about).unwrap();
    let cycles: Vec<Vec<HalfEdgeKey>> = (cycles.iter())
        .map(|cycle| {
            let face = match cycle {
                Cycle::Top => block.seed.face,
                Cycle::Bottom => block.bottom.face,
                Cycle::Rim => cap,
            };
            rim(&body, face)
        })
        .collect();
    let interior: Vec<EdgeKey> = inside.then(|| block.struts[0].edge).into_iter().collect();
    cycles_wrap(
        &body,
        (&about, &chart),
        &interior,
        &cycles,
        members::band(tol),
    )
    .ok()
}

/// Whether a group wraps: a block with an upright edge about the axis has one
/// cycle or two through it, and a drum's rim beside them winds once, past
/// whatever the block's left open.
#[test]
fn a_groups_wrap_records_what_every_member_records() {
    use Cycle::{Bottom, Rim, Top};
    let groups = [
        vec![Top],
        vec![Top, Bottom],
        vec![Rim],
        vec![Top, Rim],
        vec![Rim, Bottom],
        vec![Top, Bottom, Rim],
    ];
    let tally = run(
        ("group wraps", 0x1127_0001, 600),
        // A body's edges certify over a box no wider.
        Some([0.01, 0.03]),
        |draw| -> Group {
            let near = |draw: &mut Draw| {
                let by = [0.0, 0.0, 0.3, 0.98, 1.02, 5.0, 9.98, 10.02, 30.0];
                let by = draw.pick(&by.map(|n| n * Tol::witness().eps()));
                (0.0, by, draw.pick(&[0.0, 1.0, -1.0]))
            };
            let still = (0.0, 0.0, 0.0);
            let (x, y) = (near(draw), near(draw));
            let at = [x, draw.pick(&[still, y])];
            let cycles = groups[draw.pick(&[0usize, 1, 2, 3, 4, 5])].clone();
            (at, cycles, draw.pick(&[true, false]))
        },
        |p, pose| wraps(p, pose),
        |p, pose| wraps(p, pose),
    );
    tally.holds_beside("cycles_wrap", 100);
}

/// A block's rim with a corner in band of the axis is read first and kept, and a
/// drum's rim about the axis winds.
#[test]
fn a_rim_that_winds_answers_past_a_cycle_in_band() {
    let at = |by: f64| [(0.0, by * Tol::witness().eps(), 0.0), (0.0, 0.0, 0.0)];
    let read = |cycles: &[Cycle]| wraps(0.0_f64, &(at(5.0), cycles.to_vec(), false));
    assert_eq!(read(&[Cycle::Top]), None, "in band alone");
    assert_eq!(read(&[Cycle::Top, Cycle::Rim]), Some(true));
}

/// The two ends of a tooth of the second wall on the line that the planes
/// share, one for each tooth of the first.
type Teeth = [[Off; 2]; 2];

/// Two walls whose planes share the `x` axis, the first across it over `[0, 1]`
/// and `[2, 3]`, the second over `teeth`.
fn crossing<T: Decide>(p: T, teeth: &Teeth) -> Option<bool> {
    let comb = |[[a, b], [c, d]]: [[T; 2]; 2]| {
        let (low, notch, high) = (T::from_f64(-1.0), T::one(), T::from_f64(2.0));
        vec![
            (a, low),
            (b, low),
            (b, notch),
            (c, notch),
            (c, low),
            (d, low),
            (d, high),
            (a, high),
        ]
    };
    let wall = |k: u64, normal: Vec3<T>, ring: Vec<(T, T)>, lift: fn(T, T) -> Point3<T>| {
        let id = |n: usize| slotmap::KeyData::from_ffi((1_u64 << 32) | (k + n as u64));
        let at = |n: usize| {
            let n = n % ring.len();
            (VertexKey::from(id(n)), lift(ring[n].0, ring[n].1))
        };
        let edges = (0..ring.len()).map(|n| BoundaryEdge {
            edge: EdgeKey::from(id(n)),
            start: at(n),
            end: at(n + 1),
            curve: EdgeArc::Line,
        });
        let points: Vec<Point3<T>> = (0..ring.len()).map(|n| at(n).1).collect();
        let fold = |f: fn(T, T) -> T| {
            (points.iter().skip(1)).fold(points[0], |a, b| {
                Point3::new(f(a.x, b.x), f(a.y, b.y), f(a.z, b.z))
            })
        };
        MovedWall {
            face: FaceKey::default(),
            solid: SolidKey::default(),
            origin: Point3::origin(),
            normal,
            edges: edges.collect(),
            vertices: (0..ring.len()).map(|n| at(n).0).collect(),
            lo: fold(T::min),
            hi: fold(T::max),
        }
    };
    let still = [[0.0, 1.0], [2.0, 3.0]].map(|tooth| tooth.map(T::from_f64));
    let a = wall(1, Vec3::unit_z(), comb(still), |x, y| {
        Point3::new(x, y, T::zero())
    });
    let moved = comb(teeth.map(|tooth| tooth.map(|o| off(p, o))));
    let b = wall(21, Vec3::unit_y(), moved, |x, z| {
        Point3::new(x, T::zero(), z)
    });
    let band = members::band(Tol::witness());
    let overlap = walls_cross(&a, &b, band).ok()?;
    Some(overlap.is_some())
}

#[test]
fn two_moved_walls_crossing_records_what_every_member_records() {
    let tally = run(
        ("walls cross", 0x1127_0002, 3_000),
        None,
        |draw| -> Teeth {
            // Each tooth stands in a gap of the first wall, an end of it by one
            // of that wall's.
            let first = [(-1.0, 0.0, 0.0), beside(draw, 0.0)];
            let after = [beside(draw, 1.0), (1.4, 0.0, 0.0)];
            let first = draw.pick(&[first, after]);
            let last = [beside(draw, 3.0), (4.0, 0.0, 0.0)];
            let before = [(1.6, 0.0, 0.0), beside(draw, 2.0)];
            let last = draw.pick(&[last, before]);
            [first, last]
        },
        |p, teeth| crossing(p, teeth),
        |p, teeth| crossing(p, teeth),
    );
    tally.holds_beside("walls_cross", 300);
}
