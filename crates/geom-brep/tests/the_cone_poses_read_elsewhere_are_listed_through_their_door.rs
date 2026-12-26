//! **The cone poses the value reads elsewhere are listed on the value
//! through their door** (`geom_brep::ClosedDoor::on_the_value`): a sphere
//! centred on a cone's axis and a torus sharing it meet the double cone
//! in circles about the axis, each a whole loop on the cone's own frame;
//! two cones of one aperture on parallel axes meet in one plane's conic.
//! Every pose is read with the cone about `z` through the origin and
//! again moved to an oblique axis and a moved apex
//! (`geom_core::test_support::Placed::oblique`), in both member orders.
//! The oracle reads no kernel code past the listing: each listed curve is
//! sampled and held on both surfaces by their own equations, and each
//! count and station against the closed form written out here.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::{
    CarryError, CarryRefusal, ClassCarrier, ClosedDoor, ComponentShape, DoorForm, ExtentBall,
    NoCarrier, PairPose, PairSection, PairSide, SectionError, SectionRead, SiteReading,
};
use geom_core::test_support::Placed;
use geom_core::{NoLane, Point3, Vec3};

/// The cone's half-angle.
const ALPHA: f64 = 0.5;

/// A cone of half-angle [`ALPHA`], its apex at `apex` and its axis along
/// `axis` in the base frame, placed.
fn cone_at(at: Placed, apex: [f64; 3], axis: Vec3<f64>) -> Surface<f64> {
    let axis = at.vec(axis.normalize());
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            at.point(Point3::new(apex[0], apex[1], apex[2])),
            axis,
            axis.orthonormal_basis().0,
        ),
        geom::ConeSlope::fixture_half_angle(ALPHA),
    ))
}

/// The cone `K`: about `z`, its apex at the origin, placed.
fn cone(at: Placed) -> Surface<f64> {
    cone_at(at, [0.0; 3], Vec3::unit_z())
}

/// The sphere about `(0, 0, c)` of radius `r`, placed.
fn sphere(at: Placed, c: f64, r: f64) -> Surface<f64> {
    let axis = at.vec(Vec3::unit_z());
    Surface::Sphere {
        frame: geom::Frame::new(
            at.point(Point3::new(0.0, 0.0, c)),
            axis,
            axis.orthonormal_basis().0,
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// The ring torus about `z` centred at `(0, 0, c)`, radii `(big, small)`,
/// placed.
fn torus(at: Placed, c: f64, (big, small): (f64, f64)) -> Surface<f64> {
    let axis = at.vec(Vec3::unit_z());
    Surface::Torus {
        frame: geom::Frame::new(
            at.point(Point3::new(0.0, 0.0, c)),
            axis,
            axis.orthonormal_basis().0,
        ),
        ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
    }
}

/// **How far `p` stands off the double cone** of half-angle [`ALPHA`]
/// with apex `apex` and unit axis `axis`, written from the cone's own
/// definition: the angle its ray from the apex makes with the axis, off
/// the half-angle, times its distance.
fn off_cone((apex, axis): (Point3<f64>, Vec3<f64>), p: Point3<f64>) -> f64 {
    let d = p - apex;
    let r = d.norm();
    if r == 0.0 {
        return 0.0;
    }
    let along = axis.dot(d).abs() / r;
    r * (along.clamp(-1.0, 1.0).acos() - ALPHA).abs()
}

/// How far `p` stands off the sphere about `centre` of radius `r`.
fn off_sphere((centre, r): (Point3<f64>, f64), p: Point3<f64>) -> f64 {
    ((p - centre).norm() - r).abs()
}

/// How far `p` stands off the ring torus about `centre`, unit axis
/// `axis`, radii `(big, small)`.
fn off_torus(
    (centre, axis, (big, small)): (Point3<f64>, Vec3<f64>, (f64, f64)),
    p: Point3<f64>,
) -> f64 {
    let d = p - centre;
    let h = d.dot(axis);
    let rho = (d - axis * h).norm();
    (((rho - big).powi(2) + h * h).sqrt() - small).abs()
}

/// Sixteen points round a closed curve.
fn round(c: &Curve3<f64>) -> Vec<Point3<f64>> {
    (0..16)
        .map(|k| c.eval(f64::from(k) * core::f64::consts::TAU / 16.0))
        .collect()
}

/// The pair's door, as the value names it.
fn door(a: &Surface<f64>, b: &Surface<f64>, region: ExtentBall<f64>, what: &str) -> ClosedDoor {
    match geom_brep::pair_section(a, b, Some(region), None::<NoLane>, band()) {
        Ok(SectionRead::Elsewhere(door)) => door,
        other => panic!("{what}: the value reads the pose elsewhere, got {other:?}"),
    }
}

/// The pair's section listed through its door.
fn listed(
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: ExtentBall<f64>,
    what: &str,
) -> Result<PairSection<f64>, SectionError> {
    door(a, b, region, what)
        .on_the_value(a, b, Some(region), band())
        .unwrap_or_else(|| panic!("{what}: the door lists the pose on the value"))
}

/// What a coaxial pose lists: its crossing circles' stations along the
/// axis from the apex, a tangent circle's, and whether the apex is a
/// touch.
#[derive(Debug)]
struct Circles {
    crossing: Vec<f64>,
    tangent: Vec<f64>,
    apex: bool,
}

/// **A sphere about `(0, 0, c)` of radius `r` against `K`**, written
/// out: `(h − c)² + h²·tan²α = r²` at station `h`, so
/// `h = c·cos²α ± cos α·√(r² − c²·sin²α)`; a root at zero is the apex.
fn sphere_stations(c: f64, r: f64) -> Circles {
    let (s, k) = ALPHA.sin_cos();
    let disc = r * r - c * c * s * s;
    if disc.abs() < 1e-12 {
        return Circles {
            crossing: vec![],
            tangent: vec![c * k * k],
            apex: false,
        };
    }
    if disc < 0.0 {
        return Circles {
            crossing: vec![],
            tangent: vec![],
            apex: false,
        };
    }
    let mut crossing = Vec::new();
    let mut apex = false;
    for h in [c * k * k + k * disc.sqrt(), c * k * k - k * disc.sqrt()] {
        if h.abs() < 1e-12 {
            apex = true;
        } else {
            crossing.push(h);
        }
    }
    Circles {
        crossing,
        tangent: vec![],
        apex,
    }
}

/// **A torus about `z` centred at `(0, 0, c)` against `K`**, written out
/// in the meridian half-plane: each nappe's generator from the apex along
/// `(sin α, ±cos α)` meets the tube circle about `(big, c)` of radius
/// `small` where `|λ g − (big, c)| = small`.
fn torus_stations(c: f64, (big, small): (f64, f64)) -> Circles {
    let (s, k) = ALPHA.sin_cos();
    let mut out = Circles {
        crossing: vec![],
        tangent: vec![],
        apex: false,
    };
    for sense in [1.0, -1.0] {
        // `λ² − 2λ·f + big² + c² − small² = 0`, `f` the foot.
        let f = big * s + sense * c * k;
        let disc = f * f - (big * big + c * c - small * small);
        let station = |lambda: f64| sense * lambda * k;
        if disc.abs() < 1e-12 {
            if f > 0.0 {
                out.tangent.push(station(f));
            }
        } else if disc > 0.0 {
            for lambda in [f + disc.sqrt(), f - disc.sqrt()] {
                if lambda > 0.0 {
                    out.crossing.push(station(lambda));
                }
            }
        }
    }
    out
}

/// The station along `K`'s axis from its apex of a circle about it.
fn station(at: Placed, c: &Curve3<f64>) -> f64 {
    let Curve3::Circle(circle) = c else {
        panic!("a circle about the axis, got {c:?}")
    };
    (circle.frame().origin() - at.point(Point3::origin())).dot(at.vec(Vec3::unit_z()))
}

/// The stations of the components carried by `want`, in the order listed.
fn stations_of(
    section: &PairSection<f64>,
    at: Placed,
    want: fn(&ClassCarrier<f64>) -> Option<&Curve3<f64>>,
) -> Vec<f64> {
    let mut got: Vec<f64> = section
        .counted()
        .expect("a closed form counts its components")
        .iter()
        .filter_map(|c| want(&c.carrier))
        .map(|c| station(at, c))
        .collect();
    got.sort_by(f64::total_cmp);
    got
}

/// Sorted.
fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v
}

/// A coaxial pose: a label, the partner placed, what it lists, and
/// whether the partner is a torus.
type CoaxialPose = (
    &'static str,
    Box<dyn Fn(Placed) -> Surface<f64>>,
    Circles,
    bool,
);

/// **Every coaxial pose lists its circles, its tangent circle and its
/// apex touch, in both orders and at both placements**: each crossing
/// circle a whole loop (`ClassCarrier::Closed`) at the station the
/// closed form above puts it, every sampled point on both surfaces,
/// winding about the cone and, for a torus, about the torus; a tangent
/// circle classification data (`ClassCarrier::Tangent`) under its reach
/// row; a partner through the apex a point with no carrier
/// (`NoCarrier::ApexTouch`) under the apex coincidence, named by the row
/// it was decided on (`kos_apex_station`, `kot_apex_station`). A loop
/// carries, and a point on it reads its foot on that component; a tangency or an
/// apex touch refuses the carry by name. Red against a door that lists
/// nothing, that drops the apex touch (the touch's row then fails), that
/// reverses the winding's order, or that lists a tangent circle as a
/// crossing.
#[test]
fn every_coaxial_pose_lists_its_circles() {
    let poses: Vec<CoaxialPose> = vec![
        (
            "a ball on the cone's nappe, two circles",
            Box::new(|at| sphere(at, 2.0, 1.5)),
            sphere_stations(2.0, 1.5),
            false,
        ),
        (
            "a ball about the apex, a circle on each nappe",
            Box::new(|at| sphere(at, 0.3, 1.0)),
            sphere_stations(0.3, 1.0),
            false,
        ),
        (
            "a ball tangent along a circle",
            Box::new(|at| sphere(at, 2.0, 2.0 * ALPHA.sin())),
            sphere_stations(2.0, 2.0 * ALPHA.sin()),
            false,
        ),
        (
            "a ball through the apex",
            Box::new(|at| sphere(at, 0.4, 0.4)),
            sphere_stations(0.4, 0.4),
            false,
        ),
        (
            "a ball clear of the cone",
            Box::new(|at| sphere(at, 2.0, 0.5)),
            sphere_stations(2.0, 0.5),
            false,
        ),
        (
            "a torus crossing one nappe twice",
            Box::new(|at| torus(at, 1.5, (1.0, 0.4))),
            torus_stations(1.5, (1.0, 0.4)),
            true,
        ),
        (
            "a torus about the apex, crossing both nappes",
            Box::new(|at| torus(at, 0.0, (0.6, 0.55))),
            torus_stations(0.0, (0.6, 0.55)),
            true,
        ),
        (
            "a torus tangent along a circle",
            Box::new(|at| {
                let (s, k) = ALPHA.sin_cos();
                torus(at, (k - 0.4) / s, (1.0, 0.4))
            }),
            {
                let (s, k) = ALPHA.sin_cos();
                torus_stations((k - 0.4) / s, (1.0, 0.4))
            },
            true,
        ),
    ];
    let region = |at: Placed| ExtentBall::fixture(at.point(Point3::new(0.0, 0.0, 1.0)), 4.0);
    for at in [Placed::identity(), Placed::oblique()] {
        let k = cone(at);
        let (apex, axis) = (at.point(Point3::origin()), at.vec(Vec3::unit_z()));
        for (what, partner, want, is_torus) in &poses {
            let p = partner(at);
            for cone_first in [true, false] {
                let what = format!("{what}, moved {}, cone first {cone_first}", at.angle != 0.0);
                let (a, b) = if cone_first { (&k, &p) } else { (&p, &k) };
                let side = if cone_first {
                    PairSide::First
                } else {
                    PairSide::Second
                };
                let named = door(a, b, region(at), &what);
                assert!(
                    match named {
                        ClosedDoor::ConeSphereCoaxial { cone } => !is_torus && cone == side,
                        ClosedDoor::ConeTorusCoaxial { cone } => *is_torus && cone == side,
                        _ => false,
                    },
                    "{what}: the coaxial door, the cone's side named, got {named:?}"
                );
                let section = listed(a, b, region(at), &what).unwrap_or_else(|e| {
                    panic!("{what}: the door lists the circles, refused {e:?}")
                });
                let PairPose::Door(pose) = section.pose() else {
                    panic!("{what}: the door's pose, got {:?}", section.pose());
                };
                assert!(
                    matches!(pose.form(), DoorForm::Circles),
                    "{what}: listed from the circles"
                );
                let on_partner = |q: Point3<f64>| match &p {
                    Surface::Sphere { frame, radius } => {
                        off_sphere((frame.origin(), radius.get()), q)
                    }
                    Surface::Torus { frame, ring } => off_torus(
                        (
                            frame.origin(),
                            frame.axis().normalize(),
                            (ring.major_radius(), ring.minor_radius()),
                        ),
                        q,
                    ),
                    _ => unreachable!(),
                };
                let components = section.counted().expect("counted");
                let winds = if cone_first {
                    [true, *is_torus]
                } else {
                    [*is_torus, true]
                };
                for c in components {
                    match (&c.carrier, c.shape) {
                        (
                            ClassCarrier::Closed(curve) | ClassCarrier::Tangent(curve),
                            ComponentShape::Loop,
                        ) => {
                            assert_eq!(c.winds, winds, "{what}: the winding, in the order asked");
                            for q in round(curve) {
                                assert!(
                                    off_cone((apex, axis), q) < 1e-9 && on_partner(q) < 1e-9,
                                    "{what}: a circle's point on both surfaces, got {q:?}"
                                );
                            }
                        }
                        (ClassCarrier::Unminted(NoCarrier::ApexTouch), ComponentShape::Point) => {
                            assert!(
                                (c.witness.expect("the apex") - apex).norm() < 1e-12,
                                "{what}: the touch at the apex"
                            );
                        }
                        other => panic!("{what}: a circle or the apex touch, got {other:?}"),
                    }
                }
                let crossing = stations_of(&section, at, |c| match c {
                    ClassCarrier::Closed(curve) => Some(curve),
                    _ => None,
                });
                let tangent = stations_of(&section, at, |c| match c {
                    ClassCarrier::Tangent(curve) => Some(curve),
                    _ => None,
                });
                let close = |got: &[f64], want: &[f64]| {
                    got.len() == want.len()
                        && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-9)
                };
                assert!(
                    close(&crossing, &sorted(want.crossing.clone()))
                        && close(&tangent, &sorted(want.tangent.clone())),
                    "{what}: the stations {crossing:?} and tangent {tangent:?}, want {want:?}"
                );
                let touch = components
                    .iter()
                    .any(|c| c.carrier.unminted() == Some(NoCarrier::ApexTouch));
                assert_eq!(touch, want.apex, "{what}: the apex touch listed");
                let rows: Vec<geom_core::Predicate> = section
                    .decided()
                    .iter()
                    .map(|z| z.decision.name())
                    .collect();
                let mut expected: Vec<geom_core::Predicate> = want
                    .tangent
                    .iter()
                    .map(|_| {
                        if *is_torus {
                            geom_brep::SectionPoseRead::ConeTorusReach.erased()
                        } else {
                            geom_brep::SectionPoseRead::ConeSphereReach.erased()
                        }
                    })
                    .collect();
                if want.apex {
                    // Named by the row it was decided on, the root station
                    // at the apex.
                    expected.push(if *is_torus {
                        geom_brep::SectionPoseRead::ConeTorusStation.erased()
                    } else {
                        geom_brep::SectionPoseRead::ConeSphereStation.erased()
                    });
                }
                assert_eq!(rows, expected, "{what}: the rows its section stands on");
                assert_eq!(
                    section.lever().length(),
                    geom_brep::uniform_curvature_arm(&p).length(),
                    "{what}: levered at the partner's curvature arm"
                );
                let carried = section.carry(None::<NoLane>, band());
                match (want.tangent.is_empty(), want.apex) {
                    (true, false) => {
                        let carried = carried
                            .unwrap_or_else(|e| panic!("{what}: the circles carry, got {e:?}"));
                        for (n, c) in components.iter().enumerate() {
                            let ClassCarrier::Closed(curve) = &c.carrier else {
                                continue;
                            };
                            let q = curve.eval(1.0);
                            match carried.site(q, band()) {
                                Ok(SiteReading::OnArc(foot)) => {
                                    assert_eq!(foot.component, n, "{what}: its own circle");
                                }
                                other => panic!("{what}: a site on circle {n}, got {other:?}"),
                            }
                        }
                    }
                    (false, _) => assert!(
                        matches!(
                            carried,
                            Err(CarryError::Refused(CarryRefusal::Unminted(
                                NoCarrier::Tangent
                            )))
                        ),
                        "{what}: a tangency refuses the carry by name, got {carried:?}"
                    ),
                    (true, true) => assert!(
                        matches!(
                            carried,
                            Err(CarryError::Refused(CarryRefusal::Unminted(
                                NoCarrier::ApexTouch
                            )))
                        ),
                        "{what}: an apex touch refuses the carry by name, got {carried:?}"
                    ),
                }
            }
        }
    }
}

/// A parallel-axes pose: the second cone's apex and axis in the base
/// frame, and what it lists.
type Parallel = (&'static str, [f64; 3], Vec3<f64>, Want);

/// What a parallel-axes pose lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Want {
    /// One whole loop, a circle (`true`) or an ellipse.
    Loop { circle: bool },
    /// The hyperbola's two branches, no carrier.
    Hyperbola,
    /// The two cones share the ruling through both apexes: refused.
    SharedRuling,
}

/// **Two cones of one aperture on parallel axes list their common
/// plane's conic, in both orders and at both placements**: the second
/// cone's apex inside `K`'s double cone (an ellipse, on `K`'s upper nappe
/// and the second's lower), on `K`'s axis (the axis-normal circle), and
/// outside it (a hyperbola), the second cone opening along `K`'s axis and
/// against it. A loop is the whole conic winding about both cones, every
/// sampled point on both, written from each cone's own definition; a
/// hyperbola lists two branches with no carrier, each vertex on both
/// cones, and its carry refuses naming it; the second apex on `K`'s
/// surface (the cones share the ruling through both apexes) refuses
/// typed. Red against a door that reads the plane through one apex alone
/// (the conic then leaves the second cone), that drops the shared-ruling
/// refusal (the plane through both apexes then lists the line pair), or
/// that lists an ellipse clear of the region.
#[test]
fn two_cones_of_one_aperture_on_parallel_axes_list_their_plane_conic() {
    let (s, c) = ALPHA.sin_cos();
    let poses: [Parallel; 6] = [
        (
            "facing, the apex inside K: an ellipse",
            [0.3, 0.0, 2.0],
            -Vec3::unit_z(),
            Want::Loop { circle: false },
        ),
        (
            "opening alike, the apex inside K: an ellipse",
            [0.2, 0.0, 1.0],
            Vec3::unit_z(),
            Want::Loop { circle: false },
        ),
        (
            "facing on K's axis: the axis-normal circle",
            [0.0, 0.0, 2.0],
            -Vec3::unit_z(),
            Want::Loop { circle: true },
        ),
        (
            "two countersinks of one tool, side by side: a hyperbola",
            [1.0, 0.0, 0.0],
            Vec3::unit_z(),
            Want::Hyperbola,
        ),
        (
            "two countersinks of one tool, one deeper: a hyperbola",
            [1.0, 0.3, -0.4],
            Vec3::unit_z(),
            Want::Hyperbola,
        ),
        (
            "the apex on K's ruling: a shared ruling",
            [0.8 * s, 0.0, 0.8 * c],
            Vec3::unit_z(),
            Want::SharedRuling,
        ),
    ];
    for at in [Placed::identity(), Placed::oblique()] {
        let k = cone(at);
        let region = ExtentBall::fixture(at.point(Point3::new(0.0, 0.0, 1.0)), 3.0);
        for (what, apex2, axis2, want) in poses {
            let other = cone_at(at, apex2, axis2);
            let ends = [
                (at.point(Point3::origin()), at.vec(Vec3::unit_z())),
                (
                    at.point(Point3::new(apex2[0], apex2[1], apex2[2])),
                    at.vec(axis2.normalize()),
                ),
            ];
            for k_first in [true, false] {
                let what = format!("{what}, moved {}, K first {k_first}", at.angle != 0.0);
                let (a, b) = if k_first { (&k, &other) } else { (&other, &k) };
                assert!(
                    matches!(door(a, b, region, &what), ClosedDoor::ConeConeParallel),
                    "{what}: the parallel door"
                );
                let read = listed(a, b, region, &what);
                if want == Want::SharedRuling {
                    assert!(
                        matches!(
                            read,
                            Err(SectionError::Pinched { predicate })
                                if predicate == geom_brep::ConeDecision::ParallelApexGap.erased()
                        ),
                        "{what}: refused typed, got {read:?}"
                    );
                    continue;
                }
                let section = read.unwrap_or_else(|e| panic!("{what}: listed, refused {e:?}"));
                let on_both = |q: Point3<f64>| ends.iter().all(|&end| off_cone(end, q) < 1e-9);
                let components = section.counted().expect("counted");
                let lever = region
                    .lever_from(ends[0].0)
                    .max(region.lever_from(ends[1].0));
                assert_eq!(
                    section.lever().length(),
                    lever.length(),
                    "{what}: levered from the farther apex across the region"
                );
                assert!(section.decided().is_empty(), "{what}: no row listed");
                match want {
                    Want::Loop { circle } => {
                        let [loop_] = components else {
                            panic!("{what}: one loop, got {components:?}");
                        };
                        assert_eq!(loop_.shape, ComponentShape::Loop, "{what}: a loop");
                        assert_eq!(loop_.winds, [true, true], "{what}: about both cones");
                        let curve = match (&loop_.carrier, circle) {
                            (ClassCarrier::Closed(curve @ Curve3::Circle(_)), true)
                            | (ClassCarrier::Closed(curve @ Curve3::Ellipse(_)), false) => curve,
                            other => panic!("{what}: the whole conic, got {other:?}"),
                        };
                        for q in round(curve) {
                            assert!(on_both(q), "{what}: on both cones, got {q:?}");
                        }
                        let carried = section
                            .carry(None::<NoLane>, band())
                            .unwrap_or_else(|e| panic!("{what}: the loop carries, got {e:?}"));
                        assert!(
                            matches!(
                                carried.site(curve.eval(2.0), band()),
                                Ok(SiteReading::OnArc(foot)) if foot.component == 0
                            ),
                            "{what}: a site on the loop reads its foot"
                        );
                    }
                    Want::Hyperbola => {
                        assert_eq!(components.len(), 2, "{what}: two branches");
                        for c in components {
                            assert_eq!(
                                c.carrier.unminted(),
                                Some(NoCarrier::Hyperbola),
                                "{what}: no carrier"
                            );
                            let w = c.witness.expect("a branch's vertex");
                            assert!(on_both(w), "{what}: the vertex on both cones, got {w:?}");
                        }
                        assert!(
                            matches!(
                                section.carry(None::<NoLane>, band()),
                                Err(CarryError::Refused(CarryRefusal::Unminted(
                                    NoCarrier::Hyperbola
                                )))
                            ),
                            "{what}: the carry refuses naming the conic"
                        );
                    }
                    Want::SharedRuling => unreachable!(),
                }
            }
        }
    }
}

/// **An ellipse the region does not reach is not listed**: the facing
/// cones of [`two_cones_of_one_aperture_on_parallel_axes_list_their_plane_conic`]
/// read over a ball about `(0, 0, 6)` of radius `1.5`, clear of their
/// ellipse about `z = 1`, list nothing, in both orders and at both
/// placements. Red against a door that lists the loop whatever the
/// region.
#[test]
fn an_ellipse_clear_of_the_region_is_not_listed() {
    for at in [Placed::identity(), Placed::oblique()] {
        let k = cone(at);
        let other = cone_at(at, [0.3, 0.0, 2.0], -Vec3::unit_z());
        let near = ExtentBall::fixture(at.point(Point3::new(0.0, 0.0, 1.0)), 3.0);
        let clear = ExtentBall::fixture(at.point(Point3::new(0.0, 0.0, 6.0)), 1.5);
        for (a, b) in [(&k, &other), (&other, &k)] {
            let count = |region| {
                listed(a, b, region, "the facing cones")
                    .expect("listed")
                    .counted()
                    .expect("counted")
                    .len()
            };
            assert_eq!(count(near), 1, "the region about the ellipse lists it");
            assert_eq!(
                count(clear),
                0,
                "a region clear of the ellipse lists nothing"
            );
        }
    }
}

/// `K` and the cone of its aperture opening along its axis with its apex
/// at `(b, 0, a)`, and the region.
fn parallel_pair(
    b: f64,
    a: f64,
    region: ExtentBall<f64>,
) -> Result<PairSection<f64>, SectionError> {
    let at = Placed::identity();
    listed(
        &cone(at),
        &cone_at(at, [b, 0.0, a], Vec3::unit_z()),
        region,
        "a parallel pair",
    )
}

/// The common plane's normal for `K` and the cone at `(b, 0, a)`,
/// `cos²α·Δ − â(â·Δ)` with `Δ` the first apex less the second, written out.
fn parallel_normal(b: f64, a: f64) -> Vec3<f64> {
    let delta = Vec3::new(-b, 0.0, -a);
    delta * ALPHA.cos().powi(2) - Vec3::unit_z() * delta.z
}

/// `x` where `f(x) = target` on `[lo, hi]`, `f` increasing, by bisection.
fn solve(f: impl Fn(f64) -> f64, target: f64, (mut lo, mut hi): (f64, f64)) -> f64 {
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(mid) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// **The common plane's rounding is charged at the apex's gap**: the
/// second apex placed so that `K`'s apex stands off the computed plane by
/// the zero band less half the least charge the plane's rounding takes
/// (twice a short chain's at the apexes' scale, `geom_core::rounding_charge`)
/// is not a shared ruling, decided `Zero`: across the charge its far
/// reading passes the zero band, and the row escalates
/// (`kc_parallel_apex_gap`). The gap is written out, `Q(Δ)/(2|n|)`. Red
/// against a door that reads the gap with no charge (it then refuses the
/// shared ruling, `Pinched`).
#[test]
fn the_planes_rounding_is_charged_at_the_apexs_gap() {
    let (s, c) = ALPHA.sin_cos();
    let a = 1.0;
    let gap = |b: f64| {
        let q = c * c * b * b - s * s * a * a;
        q / (2.0 * parallel_normal(b, a).norm())
    };
    let b0 = a * s / c;
    let charge = 2.0 * geom_core::rounding_charge(Vec3::new(b0, 0.0, a).norm());
    let target = band().zero() - 0.5 * charge;
    let b = solve(gap, target, (b0, b0 * 1.01));
    assert!(
        (gap(b) - target).abs() < 0.05 * charge,
        "the gap is placed within the charge: {} against {target}",
        gap(b)
    );
    let region = ExtentBall::fixture(Point3::new(0.0, 0.0, 1.0), 3.0);
    let got = parallel_pair(b, a, region);
    assert!(
        matches!(&got, Err(SectionError::Escalated(diag)) if diag.predicate == Some(geom_brep::ConeDecision::ParallelApexGap.erased())),
        "the gap escalates across the charge, got {got:?}"
    );
}

/// **A gap four ulps inside the zero band escalates, whatever the
/// charge's formula**: the bound here is set by hand, not read off the
/// code's charge. `K`'s apex stands off the plane by `Q(Δ)/(2|n|)`,
/// computed from coordinates of about `1` through the normal's
/// components, its length, the apexes' midpoint and a dot product, a
/// chain of several roundings, each up to half an ulp of a value of about
/// `1`. So a reading of the gap carries at least a few ulps of error, and
/// one placed four ulps (`4·f64::EPSILON`, `8.9e-16`) inside the zero band
/// is not decided `Zero` (the shared ruling, `Pinched`): it escalates
/// (`kc_parallel_apex_gap`). Red against a door that reads the gap with
/// no charge, and against any charge under four ulps.
#[test]
fn a_gap_four_ulps_inside_the_zero_band_escalates_whatever_the_charges_formula() {
    let (s, c) = ALPHA.sin_cos();
    let a = 1.0;
    let gap = |b: f64| {
        let q = c * c * b * b - s * s * a * a;
        q / (2.0 * parallel_normal(b, a).norm())
    };
    let b0 = a * s / c;
    let target = band().zero() - 4.0 * f64::EPSILON;
    let b = solve(gap, target, (b0, b0 * 1.01));
    let inside = band().zero() - gap(b);
    assert!(
        inside > 0.0 && inside < 8.0 * f64::EPSILON,
        "the gap is placed a few ulps inside the zero band: {inside:e}"
    );
    let region = ExtentBall::fixture(Point3::new(0.0, 0.0, 1.0), 3.0);
    let got = parallel_pair(b, a, region);
    assert!(
        matches!(&got, Err(SectionError::Escalated(diag)) if diag.predicate == Some(geom_brep::ConeDecision::ParallelApexGap.erased())),
        "the gap escalates across its rounding, got {got:?}"
    );
}

/// **The common plane's rounding is charged at its conic type**: a second
/// apex `100` up `K`'s axis, placed off it so that the conic-type
/// discriminant levered across a region of radius `½` about `K`'s apex
/// stands inside the zero band by half the least charge the plane's tilt
/// takes there (the rounding of the normal over its length, levered), its
/// apex gap definite: across the charge the row escalates
/// (`kc_parallel_conic_type`) where an uncharged reading would decide a
/// parabola. The discriminant is written out, `sin α·‖â×n̂‖ − cos α·|â·n̂|`.
/// Red against a door that reads the type with no charge (it then lists
/// the parabola).
#[test]
fn the_planes_rounding_is_charged_at_its_conic_type() {
    let (s, c) = ALPHA.sin_cos();
    let a = 100.0;
    let region = ExtentBall::fixture(Point3::origin(), 0.5);
    let lever = region.lever_from(Point3::origin()).length();
    let levered = |b: f64| {
        let n = parallel_normal(b, a).normalize();
        (s * Vec3::unit_z().cross(n).norm() - c * n.z.abs()) * lever
    };
    let b0 = a * s / c;
    let normal = parallel_normal(b0, a).norm();
    let charge =
        2.0 * 2.0 * geom_core::rounding_charge(Vec3::new(b0, 0.0, a).norm()) / normal * lever;
    let target = band().zero() - 0.5 * charge;
    let b = solve(levered, target, (b0, b0 * 1.01));
    assert!(
        (levered(b) - target).abs() < 0.05 * charge,
        "the discriminant is placed within the charge: {} against {target}",
        levered(b)
    );
    let got = parallel_pair(b, a, region);
    assert!(
        matches!(&got, Err(SectionError::Escalated(diag)) if diag.predicate == Some(geom_brep::ConeDecision::ParallelConicType.erased())),
        "the conic type escalates across the charge, got {got:?}"
    );
}

/// **The doors that list nothing stay read elsewhere**: two cones
/// through one apex and two planes.
#[test]
fn the_doors_that_list_nothing_stay_elsewhere() {
    let at = Placed::oblique();
    let region = ExtentBall::fixture(at.point(Point3::origin()), 3.0);
    let k = cone(at);
    let through = cone_at(at, [0.0; 3], Vec3::new(1.0, 0.2, 0.3));
    let plane = |n: Vec3<f64>| {
        let n = at.vec(n.normalize());
        Surface::Plane {
            frame: geom::Frame::new(at.point(Point3::origin()), n, n.orthonormal_basis().0),
        }
    };
    for (what, a, b) in [
        ("two cones through one apex", k.clone(), through),
        (
            "two planes",
            plane(Vec3::unit_z()),
            plane(Vec3::new(1.0, 0.0, 0.2)),
        ),
    ] {
        let named = door(&a, &b, region, what);
        assert!(
            named.on_the_value(&a, &b, Some(region), band()).is_none(),
            "{what}: the door {named:?} lists nothing"
        );
    }
}
