//! **A plane × torus pair rides the carried lane in every pose**: the
//! operation's section table holds the pair's section, closed pose and
//! tilted alike, and no frame is read of it, by its kinds or through the
//! production path a germ inside both faces takes.

#![allow(clippy::unwrap_used, clippy::panic)]

use super::BooleanError;
use super::join::{FrameError, FrameExtent, face_pair_section_loops, pair_section_frame_at};
use super::section_table::SectionTable;
use crate::entity::FaceKey;
use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A planar face on the plane through the origin with unit normal `n`:
/// a lone segment from the origin to `to`, a point of the plane.
fn plane_face(n: Vec3<f64>, to: Point3<f64>) -> (crate::Body<f64>, FaceKey) {
    let mut body = crate::Body::<f64>::new();
    let seed = body
        .mvfs(Point3::origin(), geom_brep::FaceSense::ALONG)
        .unwrap();
    body.set_face_surface(
        seed.face,
        crate::construction::FaceSurface::New {
            surface: geom::Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), n, (to - Point3::origin()).normalize()),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    body.mev_line(
        crate::construction::MevSite::Lone {
            r#loop: seed.r#loop,
        },
        to,
        Tol::witness(),
    )
    .unwrap();
    (body, seed.face)
}

/// **Through the production path the table holds every pose, and no
/// frame is read**: a quarter of the outer tube of the ring `R = 2`,
/// `r = 0.5` about `z` against a plane through the centre tilted off the
/// axis by `k·zero/(2(R + r))`, both member orders. A glue door's table
/// holds the pair's section whether the value reads the pose closed (its
/// meridian circles listed whole) or tilted, so the germs ride its
/// components, and a frame asked of the face pair is a desync, at the
/// door and through an empty table alike. The run holds both poses. A
/// pose the table does not hold, or a frame served: red.
#[test]
fn the_table_holds_every_pose_through_the_production_path() {
    let b = band();
    let (big_r, r, a) = (2.0, 0.5, core::f64::consts::FRAC_PI_4);
    let quarter = core::f64::consts::FRAC_PI_2;
    let (torus, face) = super::section_cert::section_cert_rows::torus_sheet(
        (big_r, r),
        &[(0.0, -a), (quarter, -a), (quarter, a), (0.0, a)],
    );
    let keyed = |body: &crate::Body<f64>, f: FaceKey| {
        let view = body.proven_face(f);
        (view.record().surface, view.surface().unwrap().clone())
    };
    let azimuth = Vec3::new(1.0, -1.0, 0.0).normalize();
    let mut seen = (false, false);
    for k in [0.3, 0.8, 1.5, 6.0, 15.0] {
        let s = k * b.zero() / (2.0 * (big_r + r));
        let n = azimuth * (1.0 - s * s).sqrt() + Vec3::unit_z() * s;
        let (flat, flat_face) = plane_face(n, Point3::new(1.0, 1.0, 0.0));
        let (kp, sp) = keyed(&flat, flat_face);
        let (kt, st) = keyed(&torus, face);
        let closed = match geom_brep::PlaneTorusPose::decide(&sp, &st, b) {
            Some(Ok(pose)) => matches!(pose.stance(), geom_brep::PtStance::Closed),
            other => panic!("k = {k}: the value decides the pose, got {other:?}"),
        };
        if closed {
            seen.0 = true;
        } else {
            seen.1 = true;
        }
        for (label, (body_a, fa, ka, sa), (body_b, fb, kb, sb)) in [
            (
                "plane, torus",
                (&flat, flat_face, kp, &sp),
                (&torus, face, kt, &st),
            ),
            (
                "torus, plane",
                (&torus, face, kt, &st),
                (&flat, flat_face, kp, &sp),
            ),
        ] {
            let mut reader = SectionTable::reader(None, None, b);
            let held = reader.read((ka, sa), (kb, sb));
            let whole = match held {
                Some(Ok(section)) => section.counted().is_some_and(|listed| {
                    !listed.is_empty()
                        && listed.iter().all(|c| {
                            matches!(
                                c.carrier,
                                geom_brep::ClassCarrier::Closed(geom::Curve3::Circle(_))
                            ) == closed
                        })
                }),
                _ => false,
            };
            assert!(
                whole,
                "k = {k}, {label}: the table holds the pose's section, its circles where \
                 closed, got {held:?}"
            );
            let door = reader.finish();
            for (table, at) in [(&door, "at the door"), (&SectionTable::default(), "unread")] {
                let got = face_pair_section_loops(table, (body_a, fa), (body_b, fb), b);
                assert!(
                    matches!(got, Err(BooleanError::JoinDesync { .. })),
                    "k = {k}, {label}, {at}: no frame is read, got {got:?}"
                );
            }
        }
    }
    assert_eq!(
        seen,
        (true, true),
        "the run holds a closed pose and a tilted one"
    );
}

/// **A plane×torus pair is never framed by its kinds**, at any extent,
/// closed pose or tilted: its section is the value's, carried.
#[test]
fn a_plane_torus_pair_is_never_framed_by_its_kinds() {
    let b = band();
    let torus = geom::Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
    };
    for (what, normal) in [
        ("through the axis", Vec3::unit_x()),
        ("square to it", Vec3::unit_y()),
        ("tilted", Vec3::new(0.3, 1.0, 0.0).normalize()),
    ] {
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), normal, normal.orthonormal_basis().0),
        };
        for extent in [
            FrameExtent::Radii,
            FrameExtent::Cone(geom_brep::Reach::fixture(Point3::origin(), 1.0)),
        ] {
            let got = pair_section_frame_at(&plane, &torus, extent, b);
            assert!(
                matches!(got, Err(FrameError::Desync(_))),
                "{what}: plane×torus by its kinds, got {got:?}"
            );
        }
    }
}
