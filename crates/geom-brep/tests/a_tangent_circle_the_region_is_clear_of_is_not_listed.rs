//! **A tangent circle the region is clear of is not listed, nor is its
//! tangency a verdict of the section** (`geom_brep::pair_section`,
//! `PairSection::decided`): each arm read over a bounded side's ball that
//! lists a tangent circle or loop (the coaxial door's tangent circle of a
//! sphere and of a torus on a cone's axis, plane × torus's cap circle,
//! the coaxial sphere × torus, cylinder × torus and torus × torus
//! tangent parallels, cone × torus's tangent component, cylinder ×
//! sphere's coaxial equator and its figure-eight through the far
//! ruling) lists nothing and records no tangency where the operation's
//! region is decided clear of the locus's ball, keeps both where the
//! region reaches it, where its
//! boundary stands on it, and where no region is asked, and keeps every
//! coincidence it stood on either way. The door pairs each tangent
//! circle with its own reach row, so a torus tangent to a cone along two
//! circles keeps exactly the ones the region is not clear of, and a
//! crossing circle beside a dropped tangent one stays listed.
//!
//! Every pose is read as written and again on an oblique axis with a
//! moved origin (`Placed::oblique`), in both operand orders.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::placed::{Stand, cone, plane, sphere, torus, wall};
use crate::shared::point::{p3, v3};
use crate::shared::tol::band;
use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};
use geom::Surface;
use geom_brep::{ClassCarrier, Coincident, ExtentBall, PairSection, SectionRead};
use geom_core::test_support::Placed;
use geom_core::{NoLane, Point3, Vec3};

/// The section of `a` and `b` over `region`, through the door where the
/// value reads the pose elsewhere (the coaxial cone pairs), as the
/// section table holds it.
fn read(
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: Option<ExtentBall<f64>>,
) -> Result<PairSection<f64>, geom_brep::SectionError> {
    match geom_brep::pair_section(a, b, region, None::<NoLane>, band())? {
        SectionRead::Built(section) => Ok(section),
        SectionRead::Elsewhere(door) => door
            .on_the_value(a, b, region, band())
            .unwrap_or_else(|| panic!("the door {door:?} lists the pose on the value")),
    }
}

fn built(
    what: &str,
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: Option<ExtentBall<f64>>,
) -> PairSection<f64> {
    read(a, b, region).unwrap_or_else(|e| panic!("{what}: expected the section, got {e:?}"))
}

/// **How far a listed circle may stand off a point of the locus it
/// carries**: the closed forms place their circles to rounding, so this
/// is far below any gap between two loci of a pose and far above the
/// rounding at the widest ε the probes run.
const ON_THE_CIRCLE: f64 = 1e-6;

/// The distance from `on` to the circle `circle` traces over `[0, 2π)`:
/// the nearest of 256 samples, refined by golden-section search over the
/// two sample spans beside it (the distance is unimodal there).
fn off_circle(circle: &geom::Curve3<f64>, on: Point3<f64>) -> f64 {
    let tau = core::f64::consts::TAU;
    let step = tau / 256.0;
    let off = |t: f64| (circle.eval(t) - on).norm();
    let start = (0..256)
        .map(|k| f64::from(k) * step)
        .min_by(|s, t| off(*s).total_cmp(&off(*t)))
        .unwrap_or_default();
    let (mut lo, mut hi) = (start - step, start + step);
    let g = (5f64.sqrt() - 1.0) / 2.0;
    for _ in 0..80 {
        let (m1, m2) = (hi - g * (hi - lo), lo + g * (hi - lo));
        if off(m1) < off(m2) {
            hi = m2;
        } else {
            lo = m1;
        }
    }
    off(0.5 * (lo + hi))
}

/// What an arm lists as the tangent locus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Listed {
    /// The circle itself ([`ClassCarrier::Tangent`]).
    Circle,
    /// A loop with no carrier, classification only
    /// (`ClassCarrier::Unminted(NoCarrier::Tangent)`).
    Loop,
}

/// **One pose**: its two surfaces in the base frame, the nearest point
/// of the ball the arm reads its tangent locus in to the clear side and
/// the outward direction there, a point of the locus itself, what the
/// arm lists, and the coincidences it stands on.
struct Pose {
    label: &'static str,
    pair: fn(Placed) -> (Surface<f64>, Surface<f64>),
    edge: Point3<f64>,
    out: Vec3<f64>,
    on: Point3<f64>,
    listed: Listed,
    coincidences: &'static [Coincident],
}

/// The ring torus off the cone's axis whose tube touches the unit cone's
/// upper nappe at `(2.5, 0, 2.5)`: its axis along `y` through
/// `(4, 0, 1)`, so its core circle lies in the cone's meridian plane `y =
/// 0`, `R = 1.5`, and `r` the core's distance from the generator `x = z`
/// less `R`, `3/√2 − 1.5`.
fn torus_on_the_cone(at: Placed) -> (Surface<f64>, Surface<f64>) {
    (
        cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
        torus(
            at,
            p3(4.0, 0.0, 1.0),
            Vec3::unit_y(),
            1.5,
            3.0 * FRAC_1_SQRT_2 - 1.5,
        ),
    )
}

fn poses() -> Vec<Pose> {
    // The sphere × torus parallel: the sphere about `(0, 0, 1)` touching
    // the tube about the core point `(2, 0, 0)` from outside, `R_s = √5 −
    // r`, along the line from its centre to that core point.
    let to_core = v3(2.0, 0.0, -1.0) / 5f64.sqrt();
    let st_touch = p3(0.0, 0.0, 1.0) + to_core * (5f64.sqrt() - 0.5);
    vec![
        Pose {
            label: "a sphere on the cone's axis, tangent along a circle (the door)",
            pair: |at| {
                (
                    cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
                    sphere(at, p3(0.0, 0.0, 2.0), 2f64.sqrt()),
                )
            },
            edge: p3(1.0, 0.0, 1.0),
            out: Vec3::unit_x(),
            on: p3(0.0, 1.0, 1.0),
            listed: Listed::Circle,
            coincidences: &[],
        },
        Pose {
            label: "a torus on the cone's axis, tangent along a circle (the door)",
            pair: |at| {
                (
                    cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
                    torus(at, p3(0.0, 0.0, 1.0), Vec3::unit_z(), 2.0, FRAC_1_SQRT_2),
                )
            },
            edge: p3(1.5, 0.0, 1.5),
            out: Vec3::unit_x(),
            on: p3(0.0, -1.5, 1.5),
            listed: Listed::Circle,
            coincidences: &[],
        },
        Pose {
            label: "a plane on the torus's cap",
            pair: |at| {
                (
                    plane(at, p3(0.0, 0.0, 0.5), Vec3::unit_z()),
                    torus(at, Point3::origin(), Vec3::unit_z(), 2.0, 0.5),
                )
            },
            edge: p3(0.0, 2.0, 0.5),
            out: Vec3::unit_y(),
            on: p3(-2.0, 0.0, 0.5),
            listed: Listed::Circle,
            coincidences: &[],
        },
        Pose {
            label: "a sphere on the torus's axis, tangent to its tube along a parallel",
            pair: |at| {
                (
                    sphere(at, p3(0.0, 0.0, 1.0), 5f64.sqrt() - 0.5),
                    torus(at, Point3::origin(), Vec3::unit_z(), 2.0, 0.5),
                )
            },
            edge: st_touch,
            out: Vec3::unit_x(),
            on: p3(0.0, st_touch.x, st_touch.z),
            listed: Listed::Circle,
            coincidences: &[Coincident::SphereTorus],
        },
        Pose {
            label: "a wall on the torus's axis, tangent to its outer equator",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 2.5),
                    torus(at, Point3::origin(), Vec3::unit_z(), 2.0, 0.5),
                )
            },
            edge: p3(-2.5, 0.0, 0.0),
            out: -Vec3::unit_x(),
            on: p3(0.0, 2.5, 0.0),
            listed: Listed::Circle,
            coincidences: &[Coincident::CylinderTorus],
        },
        Pose {
            // The cores' meridian points `(2, 0)` and `(2, 1.5)` stand `0.5
            // + 1` apart, so the tubes touch at `(2, 0.5)`.
            label: "a torus on the torus's axis, tangent to its tube along a parallel",
            pair: |at| {
                (
                    torus(at, p3(0.0, 0.0, 1.5), Vec3::unit_z(), 2.0, 1.0),
                    torus(at, Point3::origin(), Vec3::unit_z(), 2.0, 0.5),
                )
            },
            edge: p3(2.0, 0.0, 0.5),
            out: Vec3::unit_x(),
            on: p3(0.0, 2.0, 0.5),
            listed: Listed::Circle,
            coincidences: &[Coincident::TorusTorus],
        },
        Pose {
            label: "a torus off the cone's axis, its tube touching the cone",
            pair: torus_on_the_cone,
            // The torus's ball: about `(4, 0, 1)`, out to `R + r`.
            edge: p3(4.0, 0.0, 1.0) + Vec3::unit_x() * (3.0 * FRAC_1_SQRT_2),
            out: Vec3::unit_x(),
            on: p3(2.5, 0.0, 2.5),
            listed: Listed::Loop,
            coincidences: &[],
        },
        Pose {
            label: "a sphere on the wall's axis, tangent along its equator",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    sphere(at, p3(0.0, 0.0, 0.3), 1.0),
                )
            },
            edge: p3(0.0, -1.0, 0.3),
            out: -Vec3::unit_y(),
            on: p3(1.0, 0.0, 0.3),
            listed: Listed::Circle,
            coincidences: &[Coincident::CylinderSphere],
        },
        Pose {
            label: "a sphere through the wall's far ruling, its figure-eight",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    sphere(at, p3(0.4, 0.0, 0.0), 1.4),
                )
            },
            // The sphere's ball, which holds the loop.
            edge: p3(0.4, 0.0, 1.4),
            out: Vec3::unit_z(),
            on: p3(-1.0, 0.0, 0.0),
            listed: Listed::Loop,
            coincidences: &[],
        },
    ]
}

/// **Each arm drops a tangent circle or loop the region is decided clear
/// of, with its tangency, and keeps both where the region reaches it**,
/// in every pose ([`poses`]), both frames and both orders. A region
/// about a point `d = 4` out from the ball the arm reads the locus in
/// (the circle's own, or for a loop with no carrier the bounded side's,
/// which holds it), clear of it by half the distance and by a few times
/// the band, lists nothing and records no tangency; one whose boundary
/// stands on that ball (inside the band), one of radius 2 about a point
/// of the locus, one of radius 20 holding the whole of it, and no region
/// at all keep the tangency and list the locus. The coincidences stand in every region.
///
/// Red against each arm listing its tangent locus whatever the region
/// (`locus_listed` read as true at the door, plane × torus, the three
/// torus parallels, cone × torus, and either cylinder × sphere stance), or
/// keeping its tangency whatever the listing (`where_reached` dropped).
#[test]
fn a_tangent_circle_the_region_is_clear_of_is_not_listed() {
    let d = 4.0;
    for pose in poses() {
        for at in [Placed::identity(), Placed::oblique()] {
            let (a, b) = (pose.pair)(at);
            let centre = at.point(pose.edge + pose.out.normalize() * d);
            let mut regions: Vec<(String, Option<ExtentBall<f64>>, bool)> =
                [Stand::Clear, Stand::JustClear, Stand::OnIt]
                    .into_iter()
                    .map(|stand| {
                        (
                            format!("{stand:?}"),
                            Some(ExtentBall::fixture(centre, stand.radius(d))),
                            matches!(stand, Stand::OnIt),
                        )
                    })
                    .collect();
            regions.push((
                "about the locus".to_owned(),
                Some(ExtentBall::fixture(at.point(pose.on), 2.0)),
                true,
            ));
            regions.push((
                "around the locus".to_owned(),
                Some(ExtentBall::fixture(at.point(pose.edge), 20.0)),
                true,
            ));
            regions.push(("no region".to_owned(), None, true));
            for (order, x, y) in [("a, b", &a, &b), ("b, a", &b, &a)] {
                for (stand, region, kept) in &regions {
                    let what = format!("{}, {at:?}, {stand}, {order}", pose.label);
                    let section = built(&what, x, y, *region);
                    assert_eq!(
                        section.tangency().is_some(),
                        *kept,
                        "{what}: the tangency {}: {:?}",
                        if *kept { "kept" } else { "dropped" },
                        section.decided()
                    );
                    let listed = section.counted().expect("a closed form counts");
                    if *kept {
                        let [c] = listed else {
                            panic!("{what}: the one tangent locus listed: {listed:?}");
                        };
                        match (pose.listed, &c.carrier) {
                            (Listed::Circle, ClassCarrier::Tangent(circle)) => {
                                // The listed circle is the locus: it holds
                                // the named point of it.
                                let near = off_circle(circle, at.point(pose.on));
                                assert!(
                                    near < ON_THE_CIRCLE,
                                    "{what}: the circle holds the locus, {near:.3e} off"
                                );
                            }
                            (
                                Listed::Loop,
                                ClassCarrier::Unminted(geom_brep::NoCarrier::Tangent),
                            ) => {}
                            (want, got) => panic!("{what}: listed {want:?}, got {got:?}"),
                        }
                    } else {
                        assert!(listed.is_empty(), "{what}: nothing listed: {listed:?}");
                    }
                    let records: Vec<_> = section.coincidences().map(|(c, _)| c).collect();
                    assert_eq!(records, pose.coincidences, "{what}: the coincidences");
                }
            }
        }
    }
}

/// **A door pose with more than one circle**: its two surfaces in the
/// base frame, a point of each tangent circle, and how many circles it
/// crosses along.
struct DoorPose {
    label: &'static str,
    pair: fn(Placed) -> (Surface<f64>, Surface<f64>),
    tangent: &'static [[f64; 3]],
    crossing: usize,
}

fn door_poses() -> Vec<DoorPose> {
    vec![
        // `r = R·cos α` about the apex: the tube's meridian circle about
        // `(2, 0)` touches both generators `ρ = ±z` at `(1, ±1)`.
        DoorPose {
            label: "a torus about the cone's apex, tangent to both nappes",
            pair: |at| {
                (
                    cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
                    torus(at, Point3::origin(), Vec3::unit_z(), 2.0, 2f64.sqrt()),
                )
            },
            tangent: &[[0.0, 1.0, 1.0], [1.0, 0.0, -1.0]],
            crossing: 0,
        },
        // The tube's meridian circle about `(2, −½)`, radius `5/(2√2)`:
        // tangent to `ρ = z` at `(¾, ¾)`, and crossing `ρ = −z` at
        // `(¼, −¼)` and `(9/4, −9/4)`.
        DoorPose {
            label: "a torus tangent to the cone's upper nappe and crossing its lower",
            pair: |at| {
                (
                    cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
                    torus(
                        at,
                        p3(0.0, 0.0, -0.5),
                        Vec3::unit_z(),
                        2.0,
                        2.5 * FRAC_1_SQRT_2,
                    ),
                )
            },
            tangent: &[[0.0, 0.75, 0.75]],
            crossing: 2,
        },
    ]
}

/// **The door pairs each tangent circle with its own reach row**
/// (`door_value::coaxial`): a torus on a cone's axis tangent along two
/// circles lists, and keeps the tangency of, exactly the circles whose
/// balls the region is not decided clear of: a small ball about a point
/// of one circle keeps that one alone, each in turn, a ball far from
/// both keeps neither, and one around both, or no region, keeps both. A
/// torus tangent along one circle and crossing along two keeps its
/// crossings in every region. Both frames, both orders.
///
/// Red against the door keeping every tangent circle where the region
/// reaches any of them (the reviewer's mutant of PR 10843), and against
/// its dropping a crossing circle with the tangent ones.
#[test]
fn the_door_pairs_each_tangent_circle_with_its_own_row() {
    for pose in door_poses() {
        for at in [Placed::identity(), Placed::oblique()] {
            let (a, b) = (pose.pair)(at);
            let on: Vec<Point3<f64>> = pose
                .tangent
                .iter()
                .map(|&[x, y, z]| at.point(p3(x, y, z)))
                .collect();
            let all: Vec<usize> = (0..on.len()).collect();
            let mut regions: Vec<(String, Option<ExtentBall<f64>>, Vec<usize>)> = on
                .iter()
                .enumerate()
                .map(|(k, &q)| {
                    (
                        format!("about tangent circle {k}"),
                        Some(ExtentBall::fixture(q, 0.3)),
                        vec![k],
                    )
                })
                .collect();
            regions.push((
                "clear of every tangent circle".to_owned(),
                Some(ExtentBall::fixture(at.point(p3(0.0, 0.0, -8.0)), 1.0)),
                Vec::new(),
            ));
            regions.push((
                "around the whole section".to_owned(),
                Some(ExtentBall::fixture(at.point(Point3::origin()), 20.0)),
                all.clone(),
            ));
            regions.push(("no region".to_owned(), None, all));
            for (order, x, y) in [("a, b", &a, &b), ("b, a", &b, &a)] {
                for (stand, region, kept) in &regions {
                    let what = format!("{}, {at:?}, {stand}, {order}", pose.label);
                    let section = built(&what, x, y, *region);
                    let listed = section.counted().expect("a closed form counts");
                    let circles: Vec<&geom::Curve3<f64>> = listed
                        .iter()
                        .filter_map(|c| match &c.carrier {
                            ClassCarrier::Tangent(circle) => Some(circle),
                            _ => None,
                        })
                        .collect();
                    let crossing = listed
                        .iter()
                        .filter(|c| matches!(c.carrier, ClassCarrier::Closed(_)))
                        .count();
                    assert_eq!(crossing, pose.crossing, "{what}: the crossing circles");
                    assert_eq!(
                        circles.len(),
                        kept.len(),
                        "{what}: the tangent circles listed: {listed:?}"
                    );
                    for &k in kept {
                        assert!(
                            circles.iter().any(|c| off_circle(c, on[k]) < ON_THE_CIRCLE),
                            "{what}: tangent circle {k} listed"
                        );
                    }
                    let tangencies = section
                        .decided()
                        .iter()
                        .filter(|z| matches!(z.decision, geom_brep::SectionDecision::Tangency(_)))
                        .count();
                    assert_eq!(
                        tangencies,
                        kept.len(),
                        "{what}: one tangency per listed circle: {:?}",
                        section.decided()
                    );
                }
            }
        }
    }
}
