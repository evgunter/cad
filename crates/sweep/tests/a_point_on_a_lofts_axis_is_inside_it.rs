//! **A point inside a loft reads inside it, wherever its rays meet the
//! walls.** From the axis of a loft, a ray in one of its symmetry planes
//! meets two walls on the edge they share, and the reading of a line
//! against a wall's own side leaves that crossing unread there
//! (`geom_brep::curve_face`). `point_in_solid` passes over an unread
//! stretch only where it proves that the face is nowhere near it, so what
//! it is told of where the stretch stands is part of its answer. Read
//! wrong, the point is outside, and a ball inside the loft is added to it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use sweep::test_support::{ball_poled_z, finished, lofted_cylinder, stacked_at};
use topo::{AtRestBody, Body, BooleanResult, SolidContainment};

/// Squares of half-width 1, 1.2 and 1 at `z` 0, 1 and 2, lofted at
/// degree 2.
fn barrel(t: Tol) -> Body<f64> {
    let sections: Vec<_> = [1.0, 1.2, 1.0]
        .iter()
        .map(|w| {
            let corner = |x: f64, y: f64| (Point2::new(w * x, w * y), 0.0);
            vec![profile::test_support::bulge_loop(vec![
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ])]
        })
        .collect();
    sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        t,
    )
    .unwrap()
    .body
    .into_body()
}

/// Whether the closed form holds `p`, `None` within a hundredth of a
/// boundary.
type Holds = fn([f64; 3]) -> Option<bool>;

fn past(depth: f64) -> Option<bool> {
    (depth.abs() > 0.01).then_some(depth > 0.0)
}

fn cylinder_holds([x, y, z]: [f64; 3]) -> Option<bool> {
    past((1.0 - x.hypot(y)).min(z).min(2.0 - z))
}

fn barrel_holds([x, y, z]: [f64; 3]) -> Option<bool> {
    let w = 1.2 - 0.2 * (z - 1.0).powi(2);
    past((w - x.abs()).min(w - y.abs()).min(z).min(2.0 - z))
}

/// Every point of `points`, against the closed form: the lofted cylinder
/// and the square barrel, as built and turned and moved.
fn agree(points: &[[f64; 3]]) {
    let t = Tol::witness();
    let band = Band::linear(t).unwrap();
    let axis = UnitVec3::new(
        Vec3::new(0.3, -0.5, 0.8),
        geom_core::test_support::StandIn::Reading,
        band,
    )
    .unwrap();
    let turn = RigidMotion::rotation(axis, 0.7).unwrap();
    let shift = RigidMotion::translation(Vec3::new(3.1, -2.7, 5.3)).unwrap();
    let lofts: [(&str, Body<f64>, Holds); 2] = [
        ("cylinder", lofted_cylinder(2.0, t), cylinder_holds),
        ("barrel", barrel(t), barrel_holds),
    ];
    for (name, built, holds) in lofts {
        let turned = topo::transform_rigid(&built, &turn).unwrap();
        let moved = topo::transform_rigid(&turned, &shift).unwrap();
        for (pose, body) in [("as built", built), ("moved", moved)] {
            let body = finished(name, body, t);
            let mut asked = 0;
            for &p in points {
                let Some(inside) = holds(p) else { continue };
                let mut q = Point3::new(p[0], p[1], p[2]);
                if pose == "moved" {
                    q = shift.transform_point(turn.transform_point(q));
                }
                let want = if inside {
                    SolidContainment::In
                } else {
                    SolidContainment::Out
                };
                match topo::point_in_solid(&body, q, band, t) {
                    Ok(got) => assert_eq!(got, want, "{name} {pose}: {p:?}"),
                    Err(e) => panic!("{name} {pose}: {p:?}: {e:?}"),
                }
                asked += 1;
            }
            assert!(asked * 2 > points.len(), "{name}: {asked} points asked");
        }
    }
}

/// The lofted cylinder's middle alone, for the fast set.
#[test]
fn the_middle_of_a_lofted_cylinder_reads_inside() {
    let t = Tol::witness();
    let band = Band::linear(t).unwrap();
    let body = lofted_cylinder(2.0, t);
    let got = topo::point_in_solid(&body, Point3::new(0.0, 0.0, 1.0), band, t);
    assert!(matches!(got, Ok(SolidContainment::In)), "{got:?}");
}

/// **A thin bar whose farthest point is its tip**: pentagons in the planes
/// `z` 0, `l` and `2l`, from `x = −0.5` to a tip at `y = 0` that stands `d`
/// past the end's two corners, the middle one's tip at `x = 1`. The tip is
/// blunt, and the bar so thin, that from anywhere along its middle the tip
/// is the farthest point of the body.
fn thin_bar(l: f64, d: f64, t: Tol) -> Body<f64> {
    let section = |x: f64| {
        let c = |x: f64, y: f64| (Point2::new(x, y), 0.0);
        vec![profile::test_support::bulge_loop(vec![
            c(x, 0.0),
            c(x - d, l),
            c(-0.5, l),
            c(-0.5, -l),
            c(x - d, -l),
        ])]
    };
    sweep::loft_body::<f64>(
        &[section(1.0 - d), section(1.0), section(1.0 - d)],
        &stacked_at(&[0.0, l, 2.0 * l]),
        &sweep::LoftMatch::InOrder,
        1,
        t,
    )
    .unwrap()
    .body
    .into_body()
}

/// **A ray to a loft's farthest point crosses it there.** From inside a
/// [`thin_bar`], the first ray, along `+x`, has its only crossing at the
/// tip, where four walls meet and each leaves it unread. Lost, the ray
/// crosses nothing and the point reads outside.
#[test]
fn a_ray_to_a_lofts_farthest_point_crosses_it_there() {
    let t = Tol::witness();
    let e = t.eps();
    let band = Band::linear(t).unwrap();
    for (l, d) in [(0.01, 1e-4), (0.02, 4e-4), (0.05, 2e-3)] {
        let bar = thin_bar(l, d, t);
        for x in [0.0, 0.1] {
            for off in [0.0, 0.3, 5.0, 30.0] {
                let got = topo::point_in_solid(&bar, Point3::new(x, off * e, l), band, t);
                assert!(
                    matches!(got, Ok(SolidContainment::In)),
                    "l {l}, x {x}, {off} ε aside: {got:?}"
                );
            }
        }
    }
}

/// The volume of [`thin_bar`]: its section at the tip `x` is a rectangle
/// and a triangle, `2l(x − d + ½) + dl`, and `x` averages `1 − d/2` over
/// the height `2l`.
fn thin_bar_volume(l: f64, d: f64) -> f64 {
    2.0 * l * (2.0 * l * (1.5 - 1.5 * d) + d * l)
}

/// **A solid inside a thin bar is inside it by every op**: a ball whose top
/// is on the bar's middle plane, and a box with a corner on it, so the point
/// the ops ask of each is one whose first ray ends at the bar's tip.
#[test]
fn a_solid_inside_a_thin_bar_is_absorbed() {
    let t = Tol::witness();
    for (l, d) in [(0.01, 1e-4), (0.02, 4e-4)] {
        let o = finished("the thin bar", thin_bar(l, d, t), t);
        let whole = thin_bar_volume(l, d);
        let r = 0.3 * l;
        let ball = ball_poled_z(r, Vec3::new(0.0, 0.0, 0.7 * l), t);
        absorbs(
            (&o, whole),
            (&finished("the ball", ball, t), 4.0 / 3.0 * PI * r.powi(3)),
        );
        let base = || {
            let c = |x: f64, y: f64| (Point2::new(x, y), 0.0);
            vec![profile::test_support::bulge_loop(vec![
                c(-0.05, 0.0),
                c(0.0, 0.0),
                c(0.0, r),
                c(-0.05, r),
            ])]
        };
        let cornered = sweep::loft_body::<f64>(
            &[base(), base()],
            &stacked_at(&[l, l + r]),
            &sweep::LoftMatch::InOrder,
            1,
            t,
        )
        .unwrap()
        .body
        .into_body();
        absorbs(
            (&o, whole),
            (&finished("the box", cornered, t), 0.05 * r * r),
        );
    }
}

/// **A point within ε of a wall is on it or refused, never on a side**: on
/// a wall's middle line, off it, and on the joint of two walls, so the
/// unread stretch a ray has at its own start is no crossing lost. Past the
/// band it reads the side it is on, and in the band's gap never the other.
#[test]
fn a_point_beside_a_lofted_wall_is_never_on_the_wrong_side() {
    let t = Tol::witness();
    let e = t.eps();
    let band = Band::linear(t).unwrap();
    let body = finished("the lofted cylinder", lofted_cylinder(2.0, t), t);
    for turn in [0.0, 0.3, FRAC_PI_4, FRAC_PI_2, 2.0, PI, 1.5 * PI] {
        let (s, c) = turn.sin_cos();
        for z in [0.25, 1.0, 1.7] {
            for off in [
                0.0, 0.3, -0.3, 0.9, -0.9, 2.0, -2.0, 6.0, -6.0, 20.0, -20.0, 200.0, -200.0,
            ] {
                let r = 1.0 + off * e;
                let got = topo::point_in_solid(&body, Point3::new(r * c, r * s, z), band, t);
                let side = if off < 0.0 {
                    SolidContainment::In
                } else {
                    SolidContainment::Out
                };
                let said = format!("{off} ε off the wall at {turn} rad, z {z}: {got:?}");
                match got {
                    Ok(SolidContainment::OnBoundary) => assert!(off.abs() < 10.0, "{said}"),
                    Ok(got) => assert!(off.abs() > 1.0 && got == side, "{said}"),
                    Err(_) => assert!(off.abs() < 20.0, "{said}"),
                }
            }
        }
    }
}

/// Points about the axis in the planes of the joints, in the planes of the
/// walls' middle lines and between them, on each plane and to both sides of
/// it, inside the walls and outside; and the axis more finely.
#[test]
fn points_about_a_lofts_axis_read_by_the_closed_form() {
    let e = Tol::witness().eps();
    let mut points = Vec::new();
    for z in [0.1, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.9] {
        for kx in [-30.0, -3.0, -2.0, -1.0, -0.5, 0.0, 0.5, 1.0, 2.0, 3.0, 30.0] {
            for ky in [0.0, 0.5, 1.0, 2.0, 3.0, 30.0] {
                points.push([kx * e, ky * e, z]);
            }
        }
    }
    for k in [-30.0, -3.0, -1.0, 1.0, 3.0, 30.0] {
        points.push([0.0, 0.0, 1.0 + k * e]);
    }
    for turn in 0..16 {
        let (s, c) = (f64::from(turn) * PI / 8.0).sin_cos();
        for r in [0.2, 0.5, 0.9, 0.98, 1.02, 1.15, 1.5, 3.0] {
            for z in [0.25, 1.0, 1.4] {
                for off in [0.0, 1.0, -30.0].map(|k| k * e) {
                    points.push([r * c - off * s, r * s + off * c, z]);
                }
            }
        }
    }
    agree(&points);
}

fn cylinder_and_ball(r: f64, z: f64) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let t = Tol::witness();
    (
        finished("the lofted cylinder", lofted_cylinder(2.0, t), t),
        finished("the ball", ball_poled_z(r, Vec3::new(0.0, 0.0, z), t), t),
    )
}

/// The solids, shells and faces of a result; none of an empty one.
fn counts(r: Result<BooleanResult<f64>, topo::BooleanError>) -> [usize; 3] {
    parts(r).0
}

/// [`counts`], and the volume.
fn parts(r: Result<BooleanResult<f64>, topo::BooleanError>) -> ([usize; 3], f64) {
    match r.unwrap() {
        BooleanResult::Empty => ([0; 3], 0.0),
        BooleanResult::Body(b) => (
            [
                b.body.solids().count(),
                b.body.shells().count(),
                b.body.faces().count(),
            ],
            topo::test_support::pinned_volume("the result", &b.body, Tol::witness()).volume,
        ),
    }
}

/// Every op of `o` and a solid `b` inside it, in both orders, each with its
/// volume: the union is `o`, the meet `b`, `o` less `b` has `b` for a
/// cavity, and nothing is left of `b` less `o`.
fn absorbs((o, whole): (&AtRestBody<f64>, f64), (b, small): (&AtRestBody<f64>, f64)) {
    let t = Tol::witness();
    let (walls, inner) = (o.faces().count(), b.faces().count());
    let reads = |r, faces: [usize; 3], volume: f64, op: &str| {
        let (got, held) = parts(r);
        assert_eq!(got, faces, "{op}");
        assert!(
            (held - volume).abs() < 1e-3 * small,
            "{op}: {held} against {volume}"
        );
    };
    for (x, y) in [(o, b), (b, o)] {
        reads(topo::union(x, y, t), [1, 1, walls], whole, "the union");
        reads(topo::intersect(x, y, t), [1, 1, inner], small, "the meet");
    }
    let cavity = [1, 2, walls + inner];
    reads(topo::subtract(o, b, t), cavity, whole - small, "less it");
    reads(topo::subtract(b, o, t), [0; 3], 0.0, "it less the bar");
}

/// **A ball inside a lofted cylinder, on its axis**, is inside it by every
/// op.
#[test]
fn a_ball_on_a_lofted_cylinders_axis_is_absorbed() {
    let (o, b) = cylinder_and_ball(0.25, 1.0);
    absorbs((&o, 2.0 * PI), (&b, 4.0 / 3.0 * PI * 0.25_f64.powi(3)));
}

/// **A ball about the centre of a lofted cylinder's cap cuts it through
/// every wall**: one solid of one shell, its base, its four walls and the
/// ball's. Its volume is
/// `a_lofted_cylinder_less_a_ball_holds_its_volume`'s.
#[test]
fn a_ball_about_a_lofted_cylinders_cap_cuts_it() {
    let (o, b) = cylinder_and_ball(1.5, 2.0);
    assert_eq!(counts(topo::subtract(&o, &b, Tol::witness())), [1, 1, 6]);
}
