//! **The guard reads a tangent circle the region is clear of as apart**
//! ([`super::of_pair_section`] over `geom_brep::pair_section` and its
//! coaxial door, whose arms read over a bounded side's ball list a
//! tangent circle or loop, and keep its tangency, only where the region
//! is not decided clear of it): the coaxial door's sphere and torus on a
//! cone's axis, plane × torus's cap circle, the coaxial sphere × torus,
//! cylinder × torus and torus × torus tangent parallels, cone × torus's
//! tangent component, and cylinder × sphere's coaxial equator and
//! figure-eight. Each against a region clear of the locus reads no
//! component (W0's apart), and against a region about the locus R-tan by
//! the arm's tangency, as on main. Every pose is read as written and
//! again on an oblique axis with a moved origin (`Placed::oblique`), in
//! both operand orders.
//!
//! Every row names the mutant that turns it red.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::search_kit::{band, classified, cone, p, plane, sphere, torus, wall};
use super::*;
use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};
use geom::Surface;
use geom_core::test_support::Placed;
use geom_core::{Point3, Vec3};

/// **The guard's reading of a pair the section table holds**
/// (`ops::pair_verdict`): the table's read of `f` against `g` over
/// `region`, through the door where the value reads the pose elsewhere
/// (`section_table`'s reader), read by [`of_pair_section`].
fn held(f: &Surface<f64>, g: &Surface<f64>, region: ExtentBall<f64>) -> Section<f64> {
    let read = match geom_brep::pair_section(f, g, Some(region), None::<geom_core::NoLane>, band())
    {
        Ok(geom_brep::SectionRead::Built(section)) => Ok(section),
        Ok(geom_brep::SectionRead::Elsewhere(door)) => door
            .on_the_value(f, g, Some(region), band())
            .unwrap_or_else(|| panic!("the door {door:?} lists the pose on the value")),
        Err(e) => Err(e),
    };
    of_pair_section(&read, band(), |_| Section::Unmarched)
}

/// A route the guard reads a pair by.
type Guard = fn(&Surface<f64>, &Surface<f64>, ExtentBall<f64>) -> Section<f64>;

/// **One pose**: its two surfaces in the base frame, the nearest point
/// of the ball the arm reads its tangent locus in to the clear side, the
/// outward direction there, a point of the locus, whether the
/// certificate's own classifier reads it on the value when the table
/// does not hold it (the coaxial cone pairs and plane × torus are read on
/// classifiers of their own there), and the row that decides its
/// tangency, which names the guard's R-tan.
struct Pose {
    label: &'static str,
    pair: fn(Placed) -> (Surface<f64>, Surface<f64>),
    edge: Point3<f64>,
    out: Vec3<f64>,
    on: Point3<f64>,
    unheld_on_the_value: bool,
    tangency: geom_core::Predicate,
}

fn poses() -> Vec<Pose> {
    let to_core = Vec3::new(2.0, 0.0, -1.0) / 5f64.sqrt();
    let st_touch = p(0.0, 0.0, 1.0) + to_core * (5f64.sqrt() - 0.5);
    vec![
        Pose {
            label: "a sphere on the cone's axis, tangent along a circle (the door)",
            pair: |at| {
                (
                    cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
                    sphere(at, p(0.0, 0.0, 2.0), 2f64.sqrt()),
                )
            },
            edge: p(1.0, 0.0, 1.0),
            out: Vec3::unit_x(),
            on: p(0.0, 1.0, 1.0),
            unheld_on_the_value: false,
            tangency: geom_brep::SectionPoseRead::ConeSphereReach.erased(),
        },
        Pose {
            label: "a torus on the cone's axis, tangent along a circle (the door)",
            pair: |at| {
                (
                    cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
                    torus(at, p(0.0, 0.0, 1.0), Vec3::unit_z(), 2.0, FRAC_1_SQRT_2),
                )
            },
            edge: p(1.5, 0.0, 1.5),
            out: Vec3::unit_x(),
            on: p(0.0, -1.5, 1.5),
            unheld_on_the_value: false,
            tangency: geom_brep::SectionPoseRead::ConeTorusReach.erased(),
        },
        Pose {
            label: "a plane on the torus's cap",
            pair: |at| {
                (
                    plane(at, p(0.0, 0.0, 0.5), Vec3::unit_z()),
                    torus(at, Point3::origin(), Vec3::unit_z(), 2.0, 0.5),
                )
            },
            edge: p(0.0, 2.0, 0.5),
            out: Vec3::unit_y(),
            on: p(-2.0, 0.0, 0.5),
            unheld_on_the_value: false,
            tangency: geom_brep::SectionPoseRead::PlaneTorusCap.erased(),
        },
        Pose {
            label: "a sphere on the torus's axis, tangent to its tube along a parallel",
            pair: |at| {
                (
                    sphere(at, p(0.0, 0.0, 1.0), 5f64.sqrt() - 0.5),
                    torus(at, Point3::origin(), Vec3::unit_z(), 2.0, 0.5),
                )
            },
            edge: st_touch,
            out: Vec3::unit_x(),
            on: p(0.0, st_touch.x, st_touch.z),
            unheld_on_the_value: true,
            tangency: geom_brep::TorusPairRead::SphereTube.erased(),
        },
        Pose {
            label: "a wall on the torus's axis, tangent to its outer equator",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 2.5),
                    torus(at, Point3::origin(), Vec3::unit_z(), 2.0, 0.5),
                )
            },
            edge: p(-2.5, 0.0, 0.0),
            out: -Vec3::unit_x(),
            on: p(0.0, 2.5, 0.0),
            unheld_on_the_value: true,
            tangency: geom_brep::TorusPairRead::CoaxialWall.erased(),
        },
        Pose {
            label: "a torus on the torus's axis, tangent to its tube along a parallel",
            pair: |at| {
                (
                    torus(at, p(0.0, 0.0, 1.5), Vec3::unit_z(), 2.0, 1.0),
                    torus(at, Point3::origin(), Vec3::unit_z(), 2.0, 0.5),
                )
            },
            edge: p(2.0, 0.0, 0.5),
            out: Vec3::unit_x(),
            on: p(0.0, 2.0, 0.5),
            unheld_on_the_value: true,
            tangency: geom_brep::TorusPairRead::TubeReach.erased(),
        },
        Pose {
            label: "a torus off the cone's axis, its tube touching the cone",
            pair: |at| {
                (
                    cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
                    torus(
                        at,
                        p(4.0, 0.0, 1.0),
                        Vec3::unit_y(),
                        1.5,
                        3.0 * FRAC_1_SQRT_2 - 1.5,
                    ),
                )
            },
            edge: p(4.0, 0.0, 1.0) + Vec3::unit_x() * (3.0 * FRAC_1_SQRT_2),
            out: Vec3::unit_x(),
            on: p(2.5, 0.0, 2.5),
            unheld_on_the_value: true,
            tangency: geom_brep::ConeTorusRead::Gap.erased(),
        },
        Pose {
            label: "a sphere on the wall's axis, tangent along its equator",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    sphere(at, p(0.0, 0.0, 0.3), 1.0),
                )
            },
            edge: p(0.0, -1.0, 0.3),
            out: -Vec3::unit_y(),
            on: p(1.0, 0.0, 0.3),
            unheld_on_the_value: true,
            tangency: geom_brep::CsDecision::WallReach.erased(),
        },
        Pose {
            label: "a sphere through the wall's far ruling, its figure-eight",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    sphere(at, p(0.4, 0.0, 0.0), 1.4),
                )
            },
            edge: p(0.4, 0.0, 1.4),
            out: Vec3::unit_z(),
            on: p(-1.0, 0.0, 0.0),
            unheld_on_the_value: true,
            tangency: geom_brep::CsDecision::FarReach.erased(),
        },
    ]
}

/// **A tangent circle the region is clear of reads apart, and one it
/// reaches reads R-tan as on main**, in every pose ([`poses`]), both
/// frames and both orders, held (`ops::pair_verdict` on the section
/// table's read, through the door for the coaxial cone pairs) and, where
/// the certificate's classifier reads the pair on the value, unheld: a
/// region about a point 4 out from the ball the arm reads the locus in,
/// clear of it by half that and by a few times the band
/// (`8·escalate`), reads no component (W0's apart); a region of radius 2
/// about a point of the locus reads R-tan by the arm's decided tangency.
///
/// Red against `geom_brep`'s arms listing the tangent locus whatever the
/// region (`locus_listed` read as true at any arm): the clear region then
/// reads R-tan.
#[test]
fn a_tangent_circle_the_region_is_clear_of_reads_apart() {
    let d = 4.0;
    for pose in poses() {
        for at in [Placed::identity(), Placed::oblique()] {
            let (a, b) = (pose.pair)(at);
            let centre = at.point(pose.edge + pose.out.normalize() * d);
            let clear = [d / 2.0, d - 8.0 * band().escalate()]
                .map(|radius| ExtentBall::fixture(centre, radius));
            let near = ExtentBall::fixture(at.point(pose.on), 2.0);
            for (order, f, g) in [("a, b", &a, &b), ("b, a", &b, &a)] {
                let routes: &[(&str, Guard)] = if pose.unheld_on_the_value {
                    &[("held", held), ("unheld", classified)]
                } else {
                    &[("held", held)]
                };
                for &(route, guard) in routes {
                    let what = format!("{}, {at:?}, {order}, {route}", pose.label);
                    for region in clear {
                        match guard(f, g, region) {
                            Section::Components { parts, .. } => {
                                assert!(parts.is_empty(), "{what}: clear, no component: {parts:?}");
                            }
                            other => panic!("{what}: clear, apart, got {other:?}"),
                        }
                    }
                    match guard(f, g, near) {
                        Section::Tangent(name) => {
                            assert_eq!(
                                name, pose.tangency,
                                "{what}: reached, R-tan named by the arm's tangency"
                            );
                        }
                        other => panic!("{what}: reached, R-tan, got {other:?}"),
                    }
                }
            }
        }
    }
}
