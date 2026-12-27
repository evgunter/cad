//! **A solid spheroid against plane faces that no edge of either finds**,
//! through the public boolean: a plane whose section lies whole inside the
//! wall's one face, several of them, one beside a section that edges do
//! cross, a plane that touches the wall at a point, and a brick whose edge
//! alone passes through the wall. Each at ratios from a hundredth to a
//! hundred, against its closed form.
//!
//! The closed forms are a unit ball's, as in
//! [`crate::a_spheroid_is_cut_aslant_by_a_plane_face`].
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_spheroid_is_cut_aslant_by_a_plane_face::{
    Op, Sides, Volumes, block, egg, every_op, moved, radii, tol, volumes,
};
use core::f64::consts::PI;
use geom_core::{Affine3, Interval, Point3, Vec3};
use sweep::test_support::{brick, finished};
use topo::AtRestBody;

/// The directions of a unit ball's planes read here, by azimuth and
/// latitude: across the axis and along it, and leaning. The seam is at the
/// azimuth zero, and no section here meets it but one about a pole.
const TOWARD: [(f64, f64); 8] = [
    (PI, 0.0),
    (1.9, 0.0),
    (4.4, 0.0),
    (0.7, 0.05),
    (PI, 0.4),
    (4.4, -0.7),
    (1.9, 1.2),
    (PI, -1.5),
];

fn unit((azimuth, latitude): (f64, f64)) -> Vec3<f64> {
    let ((su, cu), (sv, cv)) = (azimuth.sin_cos(), latitude.sin_cos());
    Vec3::new(cv * cu, sv, cv * su)
}

/// The brick on the far side of a plane, wide past the spheroid: the plane
/// that the unit ball's at `level` along `toward` goes to, moved `off`
/// along its own normal, in metres. And the brick's volume.
fn past(radii: (f64, f64), toward: Vec3<f64>, level: f64, off: f64) -> (AtRestBody<f64>, f64) {
    let far = 3.0 * radii.0.max(radii.1);
    (over(radii, toward, (level, off), far), 4.0 * far.powi(3))
}

/// The brick `high` from that plane on.
fn over(
    (a, c): (f64, f64),
    toward: Vec3<f64>,
    (level, off): (f64, f64),
    high: f64,
) -> AtRestBody<f64> {
    let far = 3.0 * a.max(c);
    let normal = normal_of((a, c), toward);
    let at = Vec3::new(a * toward.x, c * toward.y, a * toward.z) * level + normal * off;
    // The turn of the third axis onto the normal, about what is square to
    // both; no direction here is along it.
    let up = Vec3::unit_z();
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        up.cross(normal).normalize(),
        up.dot(normal).acos(),
    );
    let rigid = geom_core::test_support::rigid(&(Affine3::translation(at) * turn), tol());
    let half = finished(
        "over",
        brick::<f64>((-far, far), (-far, far), (0.0, high), tol()),
        tol(),
    );
    let half = topo::transform_rigid(&half, &rigid).unwrap();
    finished("over", half, tol())
}

/// The unit normal of the planes that the unit ball's square to `toward` go
/// to.
fn normal_of((a, c): (f64, f64), toward: Vec3<f64>) -> Vec3<f64> {
    Vec3::new(toward.x / a, toward.y / c, toward.z / a).normalize()
}

/// The unit ball's cap past `level`.
fn cap(level: f64) -> f64 {
    PI * (1.0 - level).powi(2) * (2.0 + level) / 3.0
}

fn solid((a, c): (f64, f64)) -> f64 {
    4.0 / 3.0 * PI * a * a * c
}

/// **A plane whose section lies whole inside the wall builds in every
/// direction**, under every op at every ratio: the wall's face is cut along
/// a meridian of its own that the section crosses, and closed again.
///
/// Mutant: the cut's arc run on a circle.
#[test]
fn a_plane_inside_the_wall_builds_in_every_direction() {
    for radii in radii() {
        let e = egg(radii);
        for (toward, level) in TOWARD.into_iter().zip([0.5, 0.97, 0.2].into_iter().cycle()) {
            let (half, other) = past(radii, unit(toward), level, 0.0);
            let v = Volumes {
                egg: solid(radii),
                other,
                shared: cap(level) * radii.0 * radii.0 * radii.1,
            };
            every_op(&format!("{radii:?}, {toward:?} at {level}"), (&e, &half), v);
        }
    }
}

/// [`a_plane_inside_the_wall_builds_in_every_direction`], moved.
#[test]
fn a_plane_inside_the_wall_builds_where_it_is_moved() {
    for radii in radii() {
        let e = moved(&egg(radii));
        for toward in [TOWARD[1], TOWARD[5]] {
            let (half, other) = past(radii, unit(toward), 0.5, 0.0);
            let v = Volumes {
                egg: solid(radii),
                other,
                shared: cap(0.5) * radii.0 * radii.0 * radii.1,
            };
            every_op(
                &format!("{radii:?}, {toward:?}, moved"),
                (&e, &moved(&half)),
                v,
            );
        }
    }
}

/// **A brick with several sections on one face builds**: a slot, whose two
/// lie inside the wall; a cube whose six do or go round a pole; and a corner
/// of three faces, where one lies inside beside two that edges cross. A
/// later cut runs on the piece of the wall that holds its section.
#[test]
fn a_brick_with_several_sections_on_one_face_builds() {
    let far = (-3.0, 3.0);
    let whole = 4.0 / 3.0 * PI;
    let bricks: [(&str, Sides, f64); 4] = [
        (
            "slot across",
            [(-0.8, 0.8), far, far],
            whole - 2.0 * cap(0.8),
        ),
        (
            "slot along",
            [far, far, (-0.8, 0.3)],
            whole - cap(0.8) - cap(0.3),
        ),
        ("cube", [(-0.8, 0.8); 3], whole - 6.0 * cap(0.8)),
        (
            "beside a crossing",
            [(-0.95, 3.0), (-3.0, 0.5), far],
            whole - cap(0.95) - cap(0.5),
        ),
    ];
    for radii in radii() {
        let e = egg(radii);
        for (name, sides, shared) in bricks {
            let v = volumes(radii, sides, shared);
            every_op(&format!("{radii:?}, {name}"), (&e, &block(radii, sides)), v);
        }
    }
}

/// **A slab that leans across the wall's side away from the seam builds**.
/// Both sections lie inside the wall, and the ring of it between them holds
/// neither pole and no part of the seam.
///
/// Mutant: the pole beyond a section read the equator's radius up the axis,
/// which on a flat spheroid is past the nearer plane.
#[test]
fn a_leaning_slab_away_from_the_seam_builds() {
    for radii @ (a, c) in radii() {
        let e = egg(radii);
        for lean in [0.4_f64, -0.4] {
            let toward = unit((PI, lean));
            let support =
                normal_of(radii, toward).dot(Vec3::new(a * toward.x, c * toward.y, a * toward.z));
            let (near, away) = (0.5, 0.8);
            let high = (away - near) * support;
            let v = Volumes {
                egg: solid(radii),
                other: 36.0 * a.max(c).powi(2) * high,
                shared: (cap(near) - cap(away)) * a * a * c,
            };
            let slab = over(radii, toward, (near, 0.0), high);
            every_op(&format!("{radii:?}, a slab at {lean}"), (&e, &slab), v);
        }
    }
}

/// **A plane that touches the wall meets it at one point**, off the seam or
/// at a pole, wherever it is within the band of a touch: the two are joined
/// there and share nothing. A plane decidedly short of the wall stands
/// clear, and one decidedly past it takes a cap off.
///
/// Mutants: the touch read on the image, whose gap a wide spheroid shrinks a
/// hundredfold (the clear plane touches); the spheroid's point toward the
/// plane read along the plane's normal from the centre, as a sphere's is.
#[test]
fn a_plane_that_touches_the_wall_meets_it_at_one_point() {
    let eps = tol().eps();
    let poles = [(0.0, PI / 2.0), (0.0, -PI / 2.0)];
    for radii in radii() {
        let e = egg(radii);
        for toward in TOWARD.into_iter().chain(poles) {
            for off in [0.0, 0.5 * eps, -0.5 * eps, 40.0 * eps] {
                let at = format!("{radii:?}, {toward:?} off by {off:e}");
                let toward = match toward {
                    // Exactly along the axis, as a brick's own face is.
                    (_, up) if up.abs() > 1.55 => Vec3::unit_y() * up.signum(),
                    toward => unit(toward),
                };
                let (half, other) = past(radii, toward, 1.0, off);
                let shared =
                    topo::intersect(&e, &half, tol()).unwrap_or_else(|e| panic!("{at}: ∩: {e:?}"));
                assert!(shared.body().is_none(), "{at}: they share something");
                let egg = solid(radii);
                for (name, op, of, want) in [
                    ("∪", topo::union as Op, (&e, &half), egg + other),
                    ("egg ∖", topo::subtract as Op, (&e, &half), egg),
                    ("∖ egg", topo::subtract as Op, (&half, &e), other),
                ] {
                    let _made = crate::a_spheroid_is_cut_aslant_by_a_plane_face::measures(
                        &format!("{at}: {name}"),
                        op,
                        of,
                        (want, egg + other),
                    );
                }
                let union = topo::union(&e, &half, tol()).unwrap();
                let union = union.body().unwrap();
                let records = union.contacts();
                assert_eq!(records.is_empty(), off > eps, "{at}: {records:?}");
                let read = topo::validate_pseudomanifold(&union.body, records, tol());
                assert!(read.is_ok(), "{at}: {read:?}");
            }
        }
    }
}

/// What a brick whose edge alone passes through the unit ball shares with
/// it: past `x` across the edge and past `y`, over the edge's whole length.
/// Its slices square to `y` are segments of discs, and the substitution
/// makes the last one's edge smooth.
fn nicked(x: f64, y: f64) -> f64 {
    let top = (1.0 - x * x).sqrt();
    let n = 2000_u32;
    let end = (top - y).sqrt();
    let slice = |s: f64| {
        let v = top - s * s;
        let r2 = 1.0 - v * v;
        let up = (r2 - x * x).max(0.0).sqrt();
        2.0 * s * (r2 * up.atan2(x) - x * up)
    };
    let step = end / f64::from(n);
    let sum: f64 = (0..=n)
        .map(|i| {
            let weight = match i {
                0 => 1.0,
                i if i == n => 1.0,
                i if i % 2 == 1 => 4.0,
                _ => 2.0,
            };
            weight * slice(step * f64::from(i))
        })
        .sum();
    sum * step / 3.0
}

/// **A brick whose edge nicks the wall builds**: the edge passes through the
/// wall twice, and no vertex of either is inside the other. The edge runs
/// square to the axis or along it, deep and shallow.
///
/// Mutants: an edge's departure from a spheroid not read, which leaves its
/// direction charged the bend across a needle where it runs along one; the
/// bend charged at a radius that holds for a ray at any slope.
#[test]
fn a_brick_whose_edge_nicks_the_wall_builds() {
    let far = (-3.0, 3.0);
    for radii in radii() {
        let e = egg(radii);
        for (x, y) in [(0.1, 0.2), (0.6, 0.7), (0.6, 0.79)] {
            let shared = nicked(x, y);
            for (name, sides) in [
                ("square to the axis", [(x, 3.0), (y, 3.0), far]),
                ("on the far side", [(-3.0, -x), far, (y, 3.0)]),
                ("along the axis", [(x, 3.0), far, (y, 3.0)]),
            ] {
                let v = volumes(radii, sides, shared);
                every_op(
                    &format!("{radii:?}, {name} at {x}, {y}"),
                    (&e, &block(radii, sides)),
                    v,
                );
            }
        }
    }
}

/// **A nick a thousand ε deep in a wide wall builds**: a wall a hundred times
/// as wide as it is high, whose radius of curvature is thousands of metres
/// where the edge runs a few hundred-thousandths of a radian off it, and a
/// centimetre at its rim. It is refused only where the edge's departure is not
/// read and the bend is charged at a radius for any slope, both.
#[test]
fn a_shallow_nick_in_a_wide_wall_builds() {
    let radii = (100.0, 1.0);
    let (x, y) = (0.6, 0.8 - 1000.0 * tol().eps());
    let sides = [(x, 3.0), (y, 3.0), (-3.0, 3.0)];
    let v = volumes(radii, sides, nicked(x, y));
    every_op("a shallow nick", (&egg(radii), &block(radii, sides)), v);
}

/// **The same meetings build over a box**, each finished at rest there: a
/// section inside the wall, a slot, and a touch at a pole and off it. At the
/// finest tolerance a box is as wide as it beside a flat wall a hundred times
/// as wide as it is high, and beside a larger one.
#[test]
fn a_plane_inside_the_wall_builds_at_interval() {
    let far = (-3.0, 3.0);
    let asked = if tol().eps() > 1e-10 { 6 } else { 3 };
    for radii in radii().take(asked) {
        let whole = egg::<Interval>(radii);
        for (name, sides) in [
            ("inside", [(-3.0, -0.5), far, far]),
            ("slot", [far, far, (-0.8, 0.3)]),
            ("touch", [(-3.0, -1.0), far, far]),
            ("touch at a pole", [far, (1.0, 3.0), far]),
        ] {
            let other = block::<Interval>(radii, sides);
            let at = format!("{radii:?}, {name}");
            for made in [
                topo::union(&whole, &other, tol()),
                topo::subtract(&whole, &other, tol()),
                topo::subtract(&other, &whole, tol()),
            ] {
                let made = made.unwrap_or_else(|e| panic!("{at}: {e:?}"));
                let made = made.body().unwrap_or_else(|| panic!("{at}: empty"));
                let _at_rest = finished(&at, made.body.clone(), tol());
            }
        }
    }
}
