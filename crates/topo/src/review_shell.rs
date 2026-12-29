//! Review only: walls that are joined along an edge and meet again past it, and
//! groups of another draw.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::super::{BoundaryEdge, EdgeArc, MovedWall, walls_cross};
use super::{Cycle, Group, Teeth, crossing, wraps};
use crate::entity::{EdgeKey, FaceKey, SolidKey, VertexKey};
use crate::review_trial::{WIDTHS, both, by};
use geom_core::test_support::members::{self, Off, off};
use geom_core::{Decide, Point3, Tol, Vec3};

/// The far end of the shared edge, and each wall's second tooth.
type Joined = (Off, [[Off; 2]; 2]);

fn joined<T: Decide>(p: T, (end, teeth): &Joined) -> Option<bool> {
    let end = off(p, *end);
    let wall = |k: u64, normal: Vec3<T>, [s, t]: [Off; 2], lift: fn(T, T) -> Point3<T>| {
        let c = T::from_f64;
        let (s, t) = (off(p, s), off(p, t));
        let ring = [
            (c(0.0), c(0.0)),
            (end, c(0.0)),
            (end, c(0.5)),
            (s, c(0.5)),
            (s, c(0.0)),
            (t, c(0.0)),
            (t, c(1.0)),
            (c(0.0), c(1.0)),
        ];
        let key = |n: u64| slotmap::KeyData::from_ffi((1_u64 << 32) | n);
        // The first edge and its two vertices are both walls'.
        let id = |n: usize, shared: usize| key(if n < shared { 1 + n as u64 } else { k + n as u64 });
        let at = |n: usize| {
            let n = n % ring.len();
            (VertexKey::from(id(n, 2)), lift(ring[n].0, ring[n].1))
        };
        let edges = (0..ring.len()).map(|n| BoundaryEdge {
            edge: EdgeKey::from(id(n, 1)),
            start: at(n),
            end: at(n + 1),
            curve: EdgeArc::Line,
        });
        let points: Vec<Point3<T>> = (0..ring.len()).map(|n| at(n).1).collect();
        let fold = |f: fn(T, T) -> T| {
            points.iter().skip(1).fold(points[0], |a, b| Point3::new(f(a.x, b.x), f(a.y, b.y), f(a.z, b.z)))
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
    let a = wall(10, Vec3::unit_z(), teeth[0], |x, y| Point3::new(x, y, T::zero()));
    let b = wall(30, Vec3::unit_y(), teeth[1], |x, z| Point3::new(x, T::zero(), z));
    Some(walls_cross(&a, &b, members::band(Tol::witness())).ok()?.is_some())
}

fn holds(sides: &[crate::review_trial::Side; 2]) {
    let new = &sides[0];
    assert_eq!((new.wrong, new.refused, new.parted, new.silent), (0, 0, 0, 0), "{:?}", new.shown);
}

#[test]
fn review_wall_boxes() {
    holds(&both(
        "walls joined",
        (41, 8_000),
        &WIDTHS,
        |draw, _| -> Joined {
            let first = [by(draw, 2.0), by(draw, 3.0)];
            let second = draw.pick(&[[2.0, 3.0], [3.0, 4.0], [1.5, 2.0], [2.2, 2.7], [1.0, 1.4]]);
            (by(draw, 1.0), [first, [by(draw, second[0]), by(draw, second[1])]])
        },
        joined,
        joined,
    ));
    holds(&both(
        "walls apart",
        (42, 6_000),
        &WIDTHS,
        |draw, _| -> Teeth {
            let one = draw.pick(&[[-1.0, 0.0], [1.0, 2.0], [0.0, 1.0], [0.2, 0.7]]);
            let two = draw.pick(&[[3.0, 4.0], [2.3, 2.5], [2.2, 3.0]]);
            [one.map(|x| by(draw, x)), two.map(|x| by(draw, x))]
        },
        crossing,
        crossing,
    ));
}

#[test]
fn review_wrap_boxes() {
    use Cycle::{Bottom, Rim, Top};
    let groups = [vec![Top], vec![Bottom, Top], vec![Rim, Top], vec![Bottom, Rim], vec![Rim, Rim]];
    holds(&both(
        "wraps",
        (43, 500),
        &[0.005, 0.02, 0.04],
        |draw, _| -> Group {
            // The axis by a corner, or by the middle of a side of the block.
            let y = draw.pick(&[0.0, 0.0, -0.5]);
            let at = [by(draw, 0.0), by(draw, y)];
            (at, groups[draw.pick(&[0usize, 1, 2, 3, 4])].clone(), draw.pick(&[true, false]))
        },
        wraps,
        wraps,
    ));
}
