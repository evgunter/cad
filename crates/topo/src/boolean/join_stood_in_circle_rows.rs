//! **A site's gap off a stood-in circle, read in band as the input's, is
//! the join's reading of a section end square to the axis, on the
//! plane's face** ([`carried_site_refusal`]): only where the table stood
//! the circle in ([`geom_brep::PlaneCylinderSection::Rim`],
//! [`geom_brep::PlaneTorusSection::ConcentricCircles`]), only for the
//! gap, and only where the escalation is a statement about the input.
//! Every other site refusal is the Boolean's own sort ([`site_refusal`]).
//!
//! The rows read a site refusal of each kind through the production
//! reader on a held unit cylinder wall against a plane through its
//! middle, square to its axis and clearly tilted off it, in both orders,
//! and the gap on a ring torus against a plane through its centre,
//! square to its axis and through it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::super::section_table::SectionTable;
use super::super::{BooleanDecision, BooleanError, Coincide, DeclarationRead};
use super::{carried_site_refusal, site_refusal};
use crate::chord_join::SectionEndReading;
use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_keyed};
use crate::{Body, FaceKey, JoinError};
use geom_brep::{SiteMargin, SiteQuestion, SiteRefusal};
use geom_core::{Band, Indeterminate, MarginDiag, Point3, Tol, Vec3};

/// A face of a body.
type Face<'b> = (&'b Body<f64>, FaceKey);

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// Half the unit cylinder's wall about `z`, `0 ≤ z ≤ 1`.
fn wall() -> (Body<f64>, FaceKey) {
    let mut body = Body::<f64>::new();
    let (face, _) = cyl_wall_sheet_keyed(
        &mut body,
        CylFrame::canonical(1.0),
        CylKey::Bare,
        (0.0, core::f64::consts::PI),
        (0.0, 1.0),
        Tol::witness(),
    );
    (body, face)
}

/// A face on the plane through `(0, 0, ½)` turned `tilt` about `y` off
/// square to the wall's axis.
fn plane(tilt: f64) -> (Body<f64>, FaceKey) {
    let (s, c) = tilt.sin_cos();
    let origin = Point3::new(0.0, 0.0, 0.5);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(origin, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        crate::construction::FaceSurface::New {
            surface: crate::fixtures::plane_surface(
                origin,
                Vec3::new(s, 0.0, c),
                Vec3::new(c, 0.0, -s),
            ),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    body.mev_line(
        crate::construction::MevSite::Lone {
            r#loop: seed.r#loop,
        },
        origin + Vec3::new(c, 0.0, -s),
        Tol::witness(),
    )
    .unwrap();
    (body, seed.face)
}

/// A face on the ring torus `R = 2`, `r = ½` about `z`, centred on
/// `(0, 0, ½)`, so [`plane`] passes through its centre; fresh-keyed, so
/// its face's key is not the plane's.
fn torus() -> (Body<f64>, FaceKey) {
    let at = Point3::new(2.5, 0.0, 0.5);
    let mut body = crate::test_support_fixtures::fresh_keyed_body::<f64>();
    let seed = body.mvfs(at, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        crate::construction::FaceSurface::New {
            surface: geom::Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.5),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    (body, seed.face)
}

/// A glue door's table holding the one pair, over a region holding both
/// faces.
fn held(a: Face<'_>, b: Face<'_>) -> SectionTable<f64> {
    let keyed = |(body, f): Face<'_>| {
        let view = body.proven_face(f);
        (view.record().surface, view.surface().unwrap().clone())
    };
    let ((ka, sa), (kb, sb)) = (keyed(a), keyed(b));
    let mut reader = SectionTable::reader(
        <f64 as crate::props::AtRestPolicy>::ssi_lane(),
        Some(geom_brep::ExtentBall::fixture(
            Point3::new(0.0, 0.0, 0.5),
            4.0,
        )),
        band(),
    );
    assert!(
        matches!(
            reader.read(
                (ka, &sa),
                (kb, &sb),
                crate::boolean::section_table::PairRegion::Operation
            ),
            Some(Ok(_))
        ),
        "the table holds the pair's section"
    );
    reader.finish()
}

fn escalated(
    predicate: geom_core::Predicate,
    margin: MarginDiag,
    terminal_sliver: bool,
) -> SiteRefusal {
    let about = if predicate == geom::CarrierRead::Gap.erased() {
        SiteQuestion::CarrierGap
    } else {
        SiteQuestion::Place
    };
    let reading = Indeterminate {
        margin,
        terminal_sliver,
        band: band(),
        predicate,
    };
    SiteRefusal::Escalated(SiteMargin::fixture(reading, about))
}

/// What `refusal` reads as on the pair `a`, `b`: the face a
/// square-to-axis section end names, or `None` for the Boolean's own
/// section coincidence.
fn read((a, b): (Face<'_>, Face<'_>), refusal: SiteRefusal) -> Option<FaceKey> {
    let table = held(a, b);
    let section = match table.carried(a, b) {
        Some(Ok(section)) => section,
        other => panic!("the pair's section carries, got {other:?}"),
    };
    match carried_site_refusal((&table, section), a, b, band())(refusal) {
        BooleanError::Join(j) => match *j.error() {
            JoinError::SectionEndEscalated {
                face,
                reading: SectionEndReading::SquareToAxis,
                ..
            } => Some(face),
            ref other => panic!("an end square to the axis or the section's own, got {other:?}"),
        },
        BooleanError::Escalated(asked)
            if matches!(
                asked.decision(),
                BooleanDecision::Coincidence(Coincide::Section, DeclarationRead::Moot)
            ) =>
        {
            None
        }
        other => panic!("an end square to the axis or the section's own, got {other:?}"),
    }
}

/// **On a plane read square, the gap read in band as the input's names
/// the plane's face, in either order**; on a plane clearly tilted, whose
/// section is its own ellipse, it is the section's coincidence.
#[test]
fn a_gap_in_band_of_a_stood_in_circle_names_the_plane() {
    let (cyl, wall) = wall();
    let gap = || {
        escalated(
            geom::CarrierRead::Gap.erased(),
            MarginDiag::value(1.0000000272e-9),
            false,
        )
    };
    for (tilt, stood_in) in [(0.0, true), (0.3, false)] {
        let (flat, face) = plane(tilt);
        assert_ne!(face, wall, "the two faces' keys tell them apart");
        for (order, pair, plane_face) in [
            ("plane, wall", ((&flat, face), (&cyl, wall)), face),
            ("wall, plane", ((&cyl, wall), (&flat, face)), face),
        ] {
            assert_eq!(
                read(pair, gap()),
                stood_in.then_some(plane_face),
                "tilt {tilt}, {order}"
            );
        }
    }
}

/// **On a plane read square to a torus's axis, the gap read in band as
/// the input's names the plane's face, in either order**: the section is
/// the concentric circles the door stood in. On a plane through the axis,
/// whose section is its meridian circles, it is the section's
/// coincidence.
#[test]
fn a_gap_in_band_of_a_torus_concentric_circle_names_the_plane() {
    let (ring, torus) = torus();
    let gap = || {
        escalated(
            geom::CarrierRead::Gap.erased(),
            MarginDiag::value(1.0728716e-9),
            false,
        )
    };
    for (tilt, stood_in) in [(0.0, true), (core::f64::consts::FRAC_PI_2, false)] {
        let (flat, face) = plane(tilt);
        assert_ne!(face, torus, "the two faces' keys tell them apart");
        for (order, pair) in [
            ("plane, torus", ((&flat, face), (&ring, torus))),
            ("torus, plane", ((&ring, torus), (&flat, face))),
        ] {
            assert_eq!(
                read(pair, gap()),
                stood_in.then_some(face),
                "tilt {tilt}, {order}"
            );
        }
    }
}

/// **Only the gap, and only as a statement about the input, is typed**:
/// on the stood-in circle, an enclosure straddling the band, a poisoned
/// gap, the straddle of the gap's two bounds, the foot's bend and the
/// site's distance from a node keep the section's coincidence, and a
/// terminal sliver is the input's. A desync and an unwalked spline keep
/// their own sort.
#[test]
fn only_the_gap_read_as_the_inputs_is_typed() {
    let (cyl, wall) = wall();
    let (flat, face) = plane(0.0);
    let pair = ((&flat, face), (&cyl, wall));
    let straddle = MarginDiag::enclosure(5e-10, 2e-8);
    let sliver = MarginDiag::enclosure(1.1e-9, 1.2e-9);
    for (what, refusal, typed) in [
        (
            "an enclosure straddling the band",
            escalated(geom::CarrierRead::Gap.erased(), straddle, false),
            false,
        ),
        (
            "a poisoned gap",
            escalated(geom::CarrierRead::Gap.erased(), MarginDiag::INVALID, false),
            false,
        ),
        (
            "the gap's bounds straddling",
            escalated(
                geom::CarrierRead::Straddle.erased(),
                MarginDiag::value(2e-9),
                false,
            ),
            false,
        ),
        (
            "the foot's bend",
            escalated(
                geom_brep::SectionSiteRead::SiteFootBend.erased(),
                MarginDiag::value(2e-9),
                false,
            ),
            false,
        ),
        (
            "the foot along",
            escalated(
                geom_brep::SectionSiteRead::SiteFootAlong.erased(),
                MarginDiag::value(2e-9),
                false,
            ),
            false,
        ),
        (
            "the distance from a node",
            escalated(
                geom_brep::SectionSiteRead::SiteAtNode.erased(),
                MarginDiag::value(2e-9),
                false,
            ),
            false,
        ),
        (
            "a terminal sliver",
            escalated(geom::CarrierRead::Gap.erased(), sliver, true),
            true,
        ),
    ] {
        assert_eq!(read(pair, refusal), typed.then_some(face), "{what}");
    }
    let table = held(pair.0, pair.1);
    let Some(Ok(section)) = table.carried(pair.0, pair.1) else {
        panic!("the pair's section carries");
    };
    let refused = carried_site_refusal((&table, section), pair.0, pair.1, band());
    let desync = SiteRefusal::Desync("a site lies on no component of its section");
    assert_eq!(
        format!("{:?}", refused(desync.clone())),
        format!("{:?}", site_refusal(desync)),
        "a desync keeps its sort"
    );
}
