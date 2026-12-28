//! **A pocket in the side of a solid whose wall is one closed spline**,
//! held as two faces of one record (`topo::test_support::barrel_solid`): a
//! brick or a rod reaches into one of the faces, away from both generators
//! that part them. The difference and the union keep both faces, so the
//! generators stand in the result and are described again; the intersection
//! keeps a piece of one.
//!
//! What the tool shares with the solid is integrated here from the wall's
//! section and its scale up `z`, not read from the kernel's bodies.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{PI, TAU};

use geom::NurbsSurface;
use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use sweep::test_support::{arc_polygon, brick, prism_on, sketch_from_axes};
use topo::test_support::{barrel, barrel_solid, finished, straight_barrel, volume_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// The width a volume is asked at, in metres of mean displacement of its
/// boundary, at every ε.
const WIDTH: f64 = 2e-5;

/// A body's volume as the kernel reads it, and its half-width.
fn volume(what: &str, body: &AtRestBody<f64>) -> (f64, f64) {
    let read = volume_at(what, body, tol(), WIDTH);
    (read.volume, read.volume_pad)
}

/// The wall as this file reads it: its section's radius by angle at `z = 0`,
/// and how far it is scaled at a height.
struct Wall {
    net: NurbsSurface<f64>,
    middle: f64,
}

impl Wall {
    /// The radius of the section at `z = 0` at the angle `th`, by bisection
    /// on the wall's `u`, whose angle rises with it.
    fn radius(&self, th: f64) -> f64 {
        let th = th.rem_euclid(TAU);
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..50 {
            let u = 0.5 * (lo + hi);
            let p = self.net.eval(u, 0.0);
            if p.y.atan2(p.x).rem_euclid(TAU) < th {
                lo = u;
            } else {
                hi = u;
            }
        }
        let p = self.net.eval(lo, 0.0);
        p.x.hypot(p.y)
    }

    /// The parabola through 1, its control at `middle`, and 1.
    fn scale(&self, z: f64) -> f64 {
        1.0 + 2.0 * z * (1.0 - z) * (self.middle - 1.0)
    }

    /// How far a line from `(x, y)` along the unit `(dx, dy)` runs inside
    /// the wall at height `z`.
    fn leaves(&self, (x, y): (f64, f64), (dx, dy): (f64, f64), z: f64) -> f64 {
        let s = self.scale(z);
        let inside = |t: f64| {
            let (px, py) = (x + t * dx, y + t * dy);
            px.hypot(py) < s * self.radius(py.atan2(px))
        };
        let (mut lo, mut hi) = (0.0, 2.0);
        for _ in 0..40 {
            let t = 0.5 * (lo + hi);
            if inside(t) {
                lo = t;
            } else {
                hi = t;
            }
        }
        lo
    }
}

/// The tool, made along `x` and turned by `turn` about `z`.
#[derive(Clone, Copy, Debug)]
enum Tool {
    /// `x` from 0.7, `y` 0.02 to 0.3, `z` 0.3 to 0.7.
    Brick { turn: f64 },
    /// Of radius 0.2 about `z = 0.5`, from 0.5 along `x`.
    Rod { turn: f64 },
}

impl Tool {
    fn turn(self) -> f64 {
        match self {
            Self::Brick { turn } | Self::Rod { turn } => turn,
        }
    }

    fn body(self) -> AtRestBody<f64> {
        let along_x = match self {
            Self::Brick { .. } => brick::<f64>((0.7, 3.0), (0.02, 0.3), (0.3, 0.7), tol()),
            Self::Rod { .. } => {
                let foot = Point3::new(0.5, 0.0, 0.5);
                let plane = sketch_from_axes(foot, Vec3::unit_y(), Vec3::unit_z(), tol());
                let disc = arc_polygon(2, 0.2, Point2::new(0.0, 0.0));
                prism_on(plane, disc, 2.5, tol())
            }
        };
        let turned = if self.turn() == 0.0 {
            along_x
        } else {
            let motion = RigidMotion::rotation(UnitVec3::exact_z(), self.turn()).unwrap();
            topo::transform_rigid(&along_x, &motion).unwrap()
        };
        finished("the tool", turned, tol())
    }

    fn volume(self) -> f64 {
        match self {
            Self::Brick { .. } => 2.3 * 0.28 * 0.4,
            Self::Rod { .. } => PI * 0.04 * 2.5,
        }
    }

    /// What it shares with the solid inside `wall`: the lines along it, by
    /// the midpoint rule over its cross-section.
    fn shares(self, wall: &Wall) -> f64 {
        let (s, c) = self.turn().sin_cos();
        let line = |x: f64, y: f64, z: f64| wall.leaves((c * x - s * y, s * x + c * y), (c, s), z);
        let middles = |n: u32| (0..n).map(move |i| (f64::from(i) + 0.5) / f64::from(n));
        let n = 80;
        let cells = f64::from(n * n);
        match self {
            Self::Brick { .. } => {
                let sum: f64 = middles(n)
                    .flat_map(|a| middles(n).map(move |b| (0.02 + 0.28 * a, 0.3 + 0.4 * b)))
                    .map(|(y, z)| line(0.7, y, z))
                    .sum();
                sum * 0.28 * 0.4 / cells
            }
            // Equal areas of the disc: the radius squared runs evenly.
            Self::Rod { .. } => {
                let sum: f64 = middles(n)
                    .flat_map(|a| middles(n).map(move |b| (0.2 * a.sqrt(), TAU * b)))
                    .map(|(r, th)| line(0.5, r * th.cos(), 0.5 + r * th.sin()))
                    .sum();
                sum * PI * 0.04 / cells
            }
        }
    }
}

fn built(what: &str, r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what} builds a body: {other:?}"),
    }
}

/// Holds the three operations of the solid inside `wall`, cut at `cuts`,
/// with `tool` to the volumes worked out here and to their face counts
/// `[intersection, difference, union]`.
fn holds(wall: &Wall, cuts: (f64, f64), tool: Tool, faces: [usize; 3]) {
    let host = finished("the solid", barrel_solid(&wall.net, cuts, tol()), tol());
    let partner = tool.body();
    let (whole, whole_pad) = volume("the solid", &host);
    let shared = tool.shares(wall);
    let ops = [
        (
            "the intersection",
            topo::intersect(&host, &partner, tol()),
            shared,
        ),
        (
            "the difference",
            topo::subtract(&host, &partner, tol()),
            whole - shared,
        ),
        (
            "the union",
            topo::union(&host, &partner, tol()),
            whole + tool.volume() - shared,
        ),
    ];
    for ((what, result, want), count) in ops.into_iter().zip(faces) {
        let body = built(what, result);
        let (got, pad) = volume(what, &body);
        assert!(pad < 2e-4, "{what}: half-width {pad:e}");
        assert!(
            (got - want).abs() < pad + whole_pad + 2e-5,
            "{what} with {tool:?}: {got} within {pad:e}, want {want}"
        );
        assert_eq!(body.faces().count(), count, "{what} with {tool:?}: faces");
    }
}

fn straight() -> Wall {
    Wall {
        net: straight_barrel(),
        middle: 1.0,
    }
}

fn bulging() -> Wall {
    Wall {
        net: barrel(1.0, 0.0),
        middle: 1.3,
    }
}

const CUTS: (f64, f64) = (0.2, 0.7);
const POCKET: [usize; 3] = [6, 9, 9];
const HOLE: [usize; 3] = [4, 7, 7];

#[test]
fn a_bricks_pocket_in_a_straight_wall() {
    holds(&straight(), CUTS, Tool::Brick { turn: 0.0 }, POCKET);
}

#[test]
fn a_turned_bricks_pocket_in_a_straight_wall() {
    holds(&straight(), CUTS, Tool::Brick { turn: PI / 4.0 }, POCKET);
}

/// The solid's generator stands on a knot its wall is smooth across.
#[test]
fn a_turned_bricks_pocket_in_a_wall_parted_on_a_knot() {
    holds(
        &straight(),
        (0.25, 0.7),
        Tool::Brick { turn: PI / 4.0 },
        POCKET,
    );
}

#[test]
fn a_turned_rods_pocket_in_a_straight_wall() {
    holds(&straight(), CUTS, Tool::Rod { turn: PI / 4.0 }, HOLE);
}

#[test]
fn a_bricks_pocket_in_a_bulging_wall() {
    holds(&bulging(), CUTS, Tool::Brick { turn: 0.0 }, POCKET);
}

#[test]
fn a_turned_bricks_pocket_in_a_bulging_wall() {
    holds(&bulging(), CUTS, Tool::Brick { turn: PI / 4.0 }, POCKET);
}

#[test]
fn a_turned_rods_pocket_in_a_bulging_wall() {
    holds(&bulging(), CUTS, Tool::Rod { turn: PI / 4.0 }, HOLE);
}

/// One of the two generators stands on the seam of the wall's chart.
#[test]
fn a_turned_bricks_pocket_in_a_wall_parted_on_its_seam() {
    holds(
        &straight(),
        (0.0, 0.5),
        Tool::Brick { turn: PI / 4.0 },
        POCKET,
    );
}

#[test]
fn a_turned_rods_pocket_in_a_bulging_wall_parted_on_its_seam() {
    holds(&bulging(), (0.0, 0.5), Tool::Rod { turn: PI / 4.0 }, HOLE);
}
