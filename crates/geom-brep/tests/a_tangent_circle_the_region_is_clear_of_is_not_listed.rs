//! **A tangent circle the region is clear of is not listed, nor is its
//! tangency a verdict of the section** (`geom_brep::pair_section`,
//! `PairSection::decided`): each arm read over a bounded side's ball that
//! lists a tangent circle or loop (the coaxial door's tangent circle of a
//! sphere and of a torus on a cone's axis, plane × torus's cap circle,
//! the coaxial sphere × torus and cylinder × torus tangent parallels,
//! cone × torus's tangent component, cylinder × sphere's coaxial equator
//! and its figure-eight through the far ruling) lists nothing and records
//! no tangency where the operation's region is decided clear of the
//! locus's ball, keeps both where the region reaches it, where its
//! boundary stands on it, and where no region is asked, and keeps every
//! coincidence it stood on either way.
//!
//! Every pose is read as written and again on an oblique axis with a
//! moved origin (`Placed::oblique`), in both operand orders.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};
use geom::Surface;
use geom_brep::{ClassCarrier, Coincident, ExtentBall, PairSection, SectionRead};
use geom_core::test_support::Placed;
use geom_core::{NoLane, Point3, Vec3};

fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

fn frame(at: Placed, origin: Point3<f64>, axis: Vec3<f64>) -> geom::Frame<f64> {
    let axis = at.vec(axis.normalize());
    geom::Frame::new(at.point(origin), axis, axis.orthonormal_basis().0)
}

fn plane(at: Placed, origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: frame(at, origin, normal),
    }
}

fn wall(at: Placed, origin: Point3<f64>, axis: Vec3<f64>, r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(at, origin, axis),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

fn cone(at: Placed, apex: Point3<f64>, axis: Vec3<f64>, alpha: f64) -> Surface<f64> {
    Surface::Cone {
        frame: frame(at, apex, axis),
        half_angle: geom::HalfAngle::fixture(alpha),
    }
}

fn sphere(at: Placed, centre: Point3<f64>, r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: frame(at, centre, Vec3::unit_z()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

fn torus(at: Placed, centre: Point3<f64>, axis: Vec3<f64>, big_r: f64, r: f64) -> Surface<f64> {
    Surface::Torus {
        frame: frame(at, centre, axis),
        ring: geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
    }
}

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

/// **Where a region stands to the locus's ball**, `d` the distance from
/// its centre to the ball's nearest point.
#[derive(Clone, Copy, Debug)]
enum Stand {
    /// Radius `d / 2`: clear by half the distance.
    Clear,
    /// Radius `d − 8·escalate`: clear by a few times the band.
    JustClear,
    /// Radius `d`: its boundary on the ball, inside the band.
    OnIt,
}

impl Stand {
    fn radius(self, d: f64) -> f64 {
        match self {
            Self::Clear => d / 2.0,
            Self::JustClear => d - 8.0 * band().escalate(),
            Self::OnIt => d,
        }
    }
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
            p(4.0, 0.0, 1.0),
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
    let to_core = v(2.0, 0.0, -1.0) / 5f64.sqrt();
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
            listed: Listed::Circle,
            coincidences: &[],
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
            listed: Listed::Circle,
            coincidences: &[],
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
            listed: Listed::Circle,
            coincidences: &[],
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
            edge: p(-2.5, 0.0, 0.0),
            out: -Vec3::unit_x(),
            on: p(0.0, 2.5, 0.0),
            listed: Listed::Circle,
            coincidences: &[Coincident::CylinderTorus],
        },
        Pose {
            label: "a torus off the cone's axis, its tube touching the cone",
            pair: torus_on_the_cone,
            // The torus's ball: about `(4, 0, 1)`, out to `R + r`.
            edge: p(4.0, 0.0, 1.0) + Vec3::unit_x() * (3.0 * FRAC_1_SQRT_2),
            out: Vec3::unit_x(),
            on: p(2.5, 0.0, 2.5),
            listed: Listed::Loop,
            coincidences: &[],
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
            listed: Listed::Circle,
            coincidences: &[Coincident::CylinderSphere],
        },
        Pose {
            label: "a sphere through the wall's far ruling, its figure-eight",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    sphere(at, p(0.4, 0.0, 0.0), 1.4),
                )
            },
            // The sphere's ball, which holds the loop.
            edge: p(0.4, 0.0, 1.4),
            out: Vec3::unit_z(),
            on: p(-1.0, 0.0, 0.0),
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
/// (`locus_listed` read as true at the door, plane × torus, the torus
/// parallels, cone × torus, and either cylinder × sphere stance), or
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
                                let on = at.point(pose.on);
                                let near = (0..64)
                                    .map(|k| {
                                        let t = f64::from(k) * core::f64::consts::TAU / 64.0;
                                        (circle.eval(t) - on).norm()
                                    })
                                    .fold(f64::INFINITY, f64::min);
                                assert!(near < 0.2, "{what}: the circle holds the locus");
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
