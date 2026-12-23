//! **A disc in the plane of a hole's rim, touching it at one vertex**: two
//! faces of one plane, tangent where they meet, that only the cylinder one
//! rim sweeps parts. In one plane an overlap crosses no surface of either
//! face, so the side is read of the rims alone and each body here is a
//! hand-written file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;

use crate::hand_written_solid::{Carrier, Curve, P, Solid, X, Y, Z, at_rest, minus};

/// The rotation by `angle` about the unit of `(1, 2, 3)`.
fn turned(p: P, angle: f64) -> P {
    let n = 14f64.sqrt();
    let k = (1.0 / n, 2.0 / n, 3.0 / n);
    let (sin, cos) = angle.sin_cos();
    let dot = (k.0 * p.0 + k.1 * p.1 + k.2 * p.2) * (1.0 - cos);
    let cross = (
        k.1 * p.2 - k.2 * p.1,
        k.2 * p.0 - k.0 * p.2,
        k.0 * p.1 - k.1 * p.0,
    );
    (
        p.0 * cos + cross.0 * sin + k.0 * dot,
        p.1 * cos + cross.1 * sin + k.1 * dot,
        p.2 * cos + cross.2 * sin + k.2 * dot,
    )
}

/// **A boss of radius `boss` over a pocket of radius 1, the two rims
/// touching at one vertex**: the pocket sunk a metre into a block's top
/// `z = 0` about the `z` axis, a post up its middle, and on the post the
/// boss, its floor in the plane of the block's top and its rim through the
/// pocket's rim at `(side, 0, 0)`, centred on the pocket's side of it. The whole
/// turned by `angle`.
///
/// Each of the two faces holds the vertex on two arcs of its one circle:
/// every ring is cut across at the plane `x = 0`.
fn boss_over_pocket(boss: f64, side: f64, angle: f64) -> Solid<'static> {
    const POST: f64 = 0.3;
    // `side` puts the touch at `(side, 0, 0)` by a half turn about `z`.
    let at = |p: P| turned((side * p.0, side * p.1, p.2), angle);
    let plane = |n: P| Carrier::Plane(at(n));
    // Where the plane `x = 0` cuts the boss's circle, about `(1 − boss, 0)`.
    let b = 1.0 - boss;
    let half = (boss * boss - b * b).sqrt();
    let ring = |names: [&'static str; 3], centre: f64, radius: f64, half: f64, z: f64| {
        let [q, m, p] = names;
        let circle = move || Curve::Ellipse {
            centre: at((centre, 0.0, z)),
            axis: at(Z),
            major: at(X),
            radii: (radius, radius),
        };
        (
            [
                (q, at((0.0, -half, z))),
                (m, at((centre + radius, 0.0, z))),
                (p, at((0.0, half, z))),
            ],
            [(q, m, circle()), (m, p, circle()), (p, q, circle())],
        )
    };
    let rings = [
        ring(["hq", "v", "hp"], 0.0, 1.0, 1.0, 0.0),
        ring(["fq", "fm", "fp"], 0.0, 1.0, 1.0, -1.0),
        ring(["gq", "gm", "gp"], 0.0, POST, POST, -1.0),
        ring(["kq", "km", "kp"], 0.0, POST, POST, 0.0),
        ring(["bq", "v", "bp"], b, boss, half, 0.0),
        ring(["tq", "tm", "tp"], b, boss, half, 1.0),
    ];
    let mut points: Vec<(&str, P)> = vec![
        ("np", at((0.0, 2.0, 0.0))),
        ("nq", at((0.0, -2.0, 0.0))),
        ("a1", at((-2.0, -2.0, 0.0))),
        ("a2", at((2.0, -2.0, 0.0))),
        ("a3", at((2.0, 2.0, 0.0))),
        ("a4", at((-2.0, 2.0, 0.0))),
        ("c1", at((-2.0, -2.0, -2.0))),
        ("c2", at((2.0, -2.0, -2.0))),
        ("c3", at((2.0, 2.0, -2.0))),
        ("c4", at((-2.0, 2.0, -2.0))),
    ];
    let mut curves = Vec::new();
    for (named, arcs) in rings {
        for (name, p) in named {
            if !points.iter().any(|&(n, _)| n == name) {
                points.push((name, p));
            }
        }
        curves.extend(arcs);
    }
    let wall = |centre: f64, radius: f64, outward: bool| Carrier::Cylinder {
        at: at((centre, 0.0, 0.0)),
        axis: at(Z),
        zero: at(X),
        radius,
        outward,
    };
    Solid {
        points,
        curves,
        faces: vec![
            // The block's top about the pocket, and its floor.
            (vec!["nq", "a2", "a3", "np", "hp", "v", "hq"], plane(Z)),
            (vec!["np", "a4", "a1", "nq", "hq", "hp"], plane(Z)),
            (vec!["fq", "fm", "fp", "gp", "gm", "gq"], plane(Z)),
            (vec!["fp", "fq", "gq", "gp"], plane(Z)),
            (
                vec!["fp", "fm", "fq", "hq", "v", "hp"],
                wall(0.0, 1.0, false),
            ),
            (vec!["fq", "fp", "hp", "hq"], wall(0.0, 1.0, false)),
            // The post, the boss's floor, wall and top.
            (
                vec!["gq", "gm", "gp", "kp", "km", "kq"],
                wall(0.0, POST, true),
            ),
            (vec!["gp", "gq", "kq", "kp"], wall(0.0, POST, true)),
            (vec!["bq", "kq", "km", "kp", "bp", "v"], plane(minus(Z))),
            (vec!["bp", "kp", "kq", "bq"], plane(minus(Z))),
            (vec!["bq", "v", "bp", "tp", "tm", "tq"], wall(b, boss, true)),
            (vec!["bp", "bq", "tq", "tp"], wall(b, boss, true)),
            (vec!["tq", "tm", "tp"], plane(Z)),
            // The block's sides and bottom.
            (vec!["c3", "c4", "a4", "np", "a3"], plane(Y)),
            (vec!["c1", "c2", "a2", "nq", "a1"], plane(minus(Y))),
            (vec!["c2", "c3", "a3", "a2"], plane(X)),
            (vec!["c4", "c1", "a1", "a4"], plane(minus(X))),
            (vec!["c1", "c4", "c3", "c2"], plane(minus(Z))),
        ],
    }
}

/// **A disc inside its hole's rim, touching it at one vertex, is
/// certified**: the boss narrower than the pocket, at rest, with the touch
/// on the other side, and turned. Red without the cylinder a rim sweeps.
#[test]
fn a_disc_that_touches_its_holes_rim_from_inside_builds() {
    for (what, side, angle) in [("at rest", 1.0, 0.0), ("turned", -1.0, 0.7)] {
        let errors = at_rest(&boss_over_pocket(0.8, side, angle), Tol::witness());
        assert!(errors.is_empty(), "{what}: {errors:?}");
    }
}

/// **A disc wider than its hole is not certified**, nor one the band does
/// not tell from it: a boss a quarter wider than the pocket, whose floor
/// lies on the block's top over a crescent; one a thousandth wider; and
/// radii apart by half the band, either way. The faces of the first two
/// overlap in one plane and cross nothing there, so nothing but the sides of
/// the rims tells them from the disc inside. Red if any certifies.
#[test]
fn a_disc_wider_than_its_hole_is_not_certified() {
    let tol = Tol::witness();
    for (what, boss) in [
        ("a quarter wider", 1.25),
        ("a thousandth wider", 1.001),
        ("half an ε wider", 1.0 + 0.5 * tol.eps()),
        ("half an ε narrower", 1.0 - 0.5 * tol.eps()),
    ] {
        let errors = at_rest(&boss_over_pocket(boss, 1.0, 0.0), tol);
        assert!(!errors.is_empty(), "{what}");
    }
}
