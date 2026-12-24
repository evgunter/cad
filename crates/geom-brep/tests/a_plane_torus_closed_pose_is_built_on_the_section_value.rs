//! **A plane × torus closed pose is built on the section value**
//! (`geom_brep::pair_section`'s plane × torus arm): a plane holding the
//! axis, square to it, or parallel to it short of the inner equator
//! lists the closed form's curves as components, each the whole of its
//! closed curve (`ClassCarrier::Closed`) and winding about the torus
//! alone; the cap's tangent circle is the tangency's locus
//! (`ClassCarrier::Tangent`) under the decided `geom_brep::SectionPoseRead::PlaneTorusCap`; past the cap
//! the section is empty. The carried section takes no lane, and a site on
//! each curve reads its foot on the one component it lies on, seated
//! about that foot.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::Surface;
use geom_brep::{ClassCarrier, ComponentShape, SectionRead, SiteReading};
use geom_core::{NoLane, Point3, Vec3};

/// The ring `R = 2`, `r = 0.5` about `z` through the origin.
fn torus() -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    }
}

/// The plane through `origin` with unit normal `normal`.
fn plane(origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    let normal = normal.normalize();
    Surface::Plane {
        frame: geom::Frame::new(origin, normal, normal.orthonormal_basis().0),
    }
}

/// What a closed pose lists: two whole loops, one tangent loop, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Listed {
    Whole,
    Tangent,
    Empty,
}

/// **Every closed pose lists the closed form's curves, in both orders**:
/// the meridian circles (the plane `y = 0`), the concentric circles
/// (`z = 0.2`), the spiric ovals (`x = 0.7`, short of the inner equator
/// `R − r = 1.5`), the tangent circle (`z = r`) and the miss (`z = 0.9`).
/// Each whole loop, and the tangent circle (a parallel of the tube's top),
/// winds about the torus and not the plane, in the order asked; the
/// tangent circle stands under `geom_brep::SectionPoseRead::PlaneTorusCap`'s tangency and no other pose
/// decides one. A closed pose that reads elsewhere, lists another count
/// or carrier, or claims a winding on the plane or none: red.
#[test]
fn every_closed_pose_lists_the_closed_forms_curves() {
    let b = band();
    let torus = torus();
    let rows = [
        (
            "meridian circles",
            plane(Point3::origin(), Vec3::unit_y()),
            Listed::Whole,
        ),
        (
            "concentric circles",
            plane(Point3::new(0.0, 0.0, 0.2), Vec3::unit_z()),
            Listed::Whole,
        ),
        (
            "spiric ovals",
            plane(Point3::new(0.7, 0.0, 0.0), Vec3::unit_x()),
            Listed::Whole,
        ),
        (
            "tangent circle",
            plane(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z()),
            Listed::Tangent,
        ),
        (
            "past the cap",
            plane(Point3::new(0.0, 0.0, 0.9), Vec3::unit_z()),
            Listed::Empty,
        ),
    ];
    for (what, cut, listed) in rows {
        for plane_first in [true, false] {
            let (a, c) = if plane_first {
                (&cut, &torus)
            } else {
                (&torus, &cut)
            };
            let read = geom_brep::pair_section(a, c, None, None::<NoLane>, b);
            let Ok(SectionRead::Built(section)) = &read else {
                panic!("{what}, plane first {plane_first}: the value builds, got {read:?}");
            };
            let components = section
                .counted()
                .expect("a closed pose counts its components");
            let winds = if plane_first {
                [false, true]
            } else {
                [true, false]
            };
            let carriers: Vec<_> = components.iter().map(|c| &c.carrier).collect();
            match listed {
                Listed::Whole => assert!(
                    components.len() == 2
                        && components.iter().all(|c| {
                            c.shape == ComponentShape::Loop
                                && c.winds == winds
                                && matches!(c.carrier, ClassCarrier::Closed(_))
                        }),
                    "{what}, plane first {plane_first}: two whole loops winding {winds:?}, \
                     got {components:?}"
                ),
                Listed::Tangent => assert!(
                    components.len() == 1
                        && components[0].shape == ComponentShape::Loop
                        && components[0].winds == winds
                        && matches!(components[0].carrier, ClassCarrier::Tangent(_)),
                    "{what}, plane first {plane_first}: the tangent circle, one loop winding \
                     {winds:?}, got {components:?}"
                ),
                Listed::Empty => assert!(
                    components.is_empty(),
                    "{what}, plane first {plane_first}: none, got {carriers:?}"
                ),
            }
            let row = section.tangency().map(|z| z.decision.name());
            assert_eq!(
                row,
                (listed == Listed::Tangent)
                    .then_some(geom_brep::SectionPoseRead::PlaneTorusCap.erased()),
                "{what}, plane first {plane_first}: the decided tangency"
            );
        }
    }
}

/// **A closed pose is carried with no lane, and a site reads its foot on
/// the one curve it lies on**: on each of the two whole poses' curves (the
/// meridian, concentric and spiric rows above), in both member orders, a
/// point of the curve at three parameters across its span reads `OnArc`
/// on that component, its foot the point's own parameter modulo the
/// turn, and the component seated there spans a whole turn from it. A
/// carry that asks for a lane, a site read on the other curve or on
/// none, or a foot off the point: red.
#[test]
fn a_closed_pose_carries_with_no_lane_and_seats_at_a_site() {
    let b = band();
    let torus = torus();
    let rows = [
        ("meridian circles", plane(Point3::origin(), Vec3::unit_y())),
        (
            "concentric circles",
            plane(Point3::new(0.0, 0.0, 0.2), Vec3::unit_z()),
        ),
        (
            "spiric ovals",
            plane(Point3::new(0.7, 0.0, 0.0), Vec3::unit_x()),
        ),
    ];
    for (what, cut) in rows {
        for plane_first in [true, false] {
            let (a, c) = if plane_first {
                (&cut, &torus)
            } else {
                (&torus, &cut)
            };
            let what = format!("{what}, plane first {plane_first}");
            let Ok(SectionRead::Built(section)) =
                geom_brep::pair_section(a, c, None, None::<NoLane>, b)
            else {
                panic!("{what}: the value builds");
            };
            let carried = section
                .carry(None::<NoLane>, b)
                .unwrap_or_else(|e| panic!("{what}: carried with no lane, got {e:?}"));
            assert_eq!(
                carried.components().len(),
                2,
                "{what}: two components carried"
            );
            for (k, component) in carried.components().iter().enumerate() {
                let (lo, hi) = component.span();
                for at in [0.05, 0.3, 0.7] {
                    let t = lo + at * (hi - lo);
                    let p = component.carrier().eval(t);
                    let foot = match carried.site(p, b) {
                        Ok(SiteReading::OnArc(foot)) => foot,
                        other => panic!(
                            "{what}: the site at {at} of component {k} reads on it, got {other:?}"
                        ),
                    };
                    assert_eq!(foot.component, k, "{what}: the site's component at {at}");
                    let turn = hi - lo;
                    let apart = (foot.t - t).rem_euclid(turn);
                    assert!(
                        apart.min(turn - apart) < 1e-9,
                        "{what}, component {k}: the foot {} at the point's parameter {t}, \
                         modulo the turn",
                        foot.t
                    );
                    let seated = section
                        .seat(component, foot.t)
                        .unwrap_or_else(|e| panic!("{what}, component {k}: seated, got {e:?}"));
                    assert!(
                        (seated.span().0 - foot.t).abs() < 1e-12
                            && ((seated.span().1 - seated.span().0) - (hi - lo)).abs() < 1e-12,
                        "{what}, component {k}: seated a whole turn from the foot at {at}, \
                         got {:?}",
                        seated.span()
                    );
                }
            }
        }
    }
}
