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
use crate::chart::Chart;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, SolidKey, VertexKey};
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{Prism, prism_z};

/// `count` of `pose`'s boxes against their members.
fn run<P: core::fmt::Debug>(
    (site, seed, count): (&str, u64, usize),
    mut pose: impl FnMut(&mut Draw) -> P,
    over: impl Fn(Interval, &P) -> Option<bool>,
    point: impl Fn(f64, &P) -> Option<bool>,
) -> Tally {
    let tol = Tol::witness();
    let mut draw = Draw(seed);
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..count {
        let pose = pose(&mut draw);
        let half = draw.half(tol);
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

/// Where the axis stands by a block's upright edge, whether the block's bottom
/// is a cycle beside its top, and whether that edge is inside the group.
type Group = ([Off; 2], bool, bool);

fn wraps<T: AtRestPolicy>(prism: &Prism<T>, p: T, (at, both, inside): &Group) -> Option<bool> {
    let body = &prism.body;
    let [x, y] = at.map(|o| off(p, o));
    let about = Surface::Cylinder {
        frame: Frame::new(Point3::new(x, y, T::zero()), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(T::one(), Tol::witness()),
    };
    let chart = Chart::of(&about).unwrap();
    let rim = |face| cycle_of(body, body.proven_face(face).outer().0);
    let mut cycles: Vec<Vec<HalfEdgeKey>> = vec![rim(prism.top_face)];
    if *both {
        cycles.push(rim(prism.bottom_face));
    }
    let upright = || {
        let at = |v: VertexKey| body.linked_vertex_point(v, EntityId::Vertex(v), "end");
        let corner = |v| (at(v) - Point3::new(T::zero(), T::zero(), at(v).z)).norm();
        let half = T::from_f64(0.5);
        let by = |v| {
            matches!(
                super::decide(
                    super::ShellRead::MeetsAxis,
                    geom_core::Margin::of(half - corner(v)),
                    members::band(Tol::witness())
                ),
                Ok(geom_core::Sign::Positive)
            )
        };
        body.edges()
            .map(|(edge, _)| edge)
            .find(|&edge| {
                let (s, t) = crate::query::edge_ends(body, edge);
                by(s) && by(t)
            })
            .unwrap()
    };
    let interior: Vec<EdgeKey> = inside.then(upright).into_iter().collect();
    let band = members::band(Tol::witness());
    cycles_wrap(body, (&about, &chart), &interior, &cycles, band).ok()
}

#[test]
fn a_groups_wrap_records_what_every_member_records() {
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let tol = Tol::witness();
    let over = prism_z::<Interval>(&square, 0.0, 1.0, tol);
    let point = prism_z::<f64>(&square, 0.0, 1.0, tol);
    let tally = run(
        ("group wraps", 0x1127_0001, 3_000),
        |draw| -> Group {
            let at = [beside(draw, 0.0), beside(draw, 0.0)];
            (at, draw.pick(&[true, false]), draw.pick(&[true, false]))
        },
        |p, pose| wraps(&over, p, pose),
        |p, pose| wraps(&point, p, pose),
    );
    tally.holds_beside("cycles_wrap", 200);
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
