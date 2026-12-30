//! **The join's sites refuse a spiric or spline edge typed, naming the
//! edge and the face** ([`BooleanError::EdgeCarrierUnsupported`]): the
//! germ frame along an edge of one solid, and the ring run.
//!
//! The rows drive each site directly on the sweep rows' sheets
//! (`test_support_fixtures`): a planar sheet in `z = 0`
//! bounded by a quadratic Bézier arc and its chord, and one in `x = ½`
//! bounded by a spiric arc and its chord.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::super::{BooleanError, EdgeCarrierSite, HalfGerm, Locus, Operand};
use super::{IslandClosing, RunTurn, Twins, germ_locus, ring_run_turn};
use crate::chord_join::SegmentCurve;
use crate::construction::FaceSurface;
use crate::test_support_fixtures::{bezier_arc_sheet, spiric_cap};
use crate::{Body, EdgeKey, FaceKey, HalfEdgeKey};
use geom::Surface;
use geom_brep::SectionPick;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The face on `edge`'s plus side, and that half.
fn plus_side(body: &Body<f64>, edge: EdgeKey) -> (FaceKey, HalfEdgeKey) {
    let he = body.get_edge(edge).unwrap().he_plus;
    (body.face_of_linked(he), he)
}

fn assert_site(
    got: Result<impl core::fmt::Debug, BooleanError>,
    (operand, edge, face): (Operand, EdgeKey, FaceKey),
    site: EdgeCarrierSite,
    what: &str,
) {
    match got {
        Err(BooleanError::EdgeCarrierUnsupported {
            operand: o,
            edge: e,
            face: f,
            face_of,
            site: s,
        }) => {
            assert_eq!(
                (o, e, f, face_of, s),
                (operand, edge, face, operand, site),
                "{what}"
            );
        }
        other => panic!("{what}: expected the {site:?} refusal, got {other:?}"),
    }
}

/// **A torus's oval in the other solid's plane is its germ's locus, on
/// either solid**, and a spiric on any other pair of kinds refuses. Red
/// where the pair is not asked, or either kind of it.
#[test]
fn a_germ_along_an_oval_in_a_plane_runs_on_it() {
    let half_pi = core::f64::consts::FRAC_PI_2;
    let cap = || spiric_cap(2.0, 1.0, 0.5, (-half_pi, half_pi), Tol::witness());
    // The cap with its face restated on the torus: only the kind is read.
    let on = |torus: bool| {
        let (mut body, edge) = cap();
        let (face, _) = plus_side(&body, edge);
        if torus {
            let surface = Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                ring: geom::RingTorus::fixture(2.0, 1.0, Tol::witness()),
            };
            body.set_face_surface(
                face,
                FaceSurface::New {
                    surface,
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        }
        (body, edge, face)
    };
    for (own, partner) in [(true, false), (true, true), (false, false), (false, true)] {
        let ((body, edge, face), (other, _, across)) = (on(own), on(partner));
        for operand in [Operand::A, Operand::B] {
            let (edge_on, in_face) = (Locus::OnEdge(edge), Locus::InFace(across));
            let (faces, loci, bodies) = match operand {
                Operand::A => ((face, across), (edge_on, in_face), (&body, &other)),
                Operand::B => ((across, face), (in_face, edge_on), (&other, &body)),
            };
            let germ = HalfGerm {
                he: HalfEdgeKey::default(),
                a_face: faces.0,
                b_face: faces.1,
                a_locus: loci.0,
                b_locus: loci.1,
                dir: Vec3::new(0.0, 1.0, 0.0),
                branch: SectionPick::Only,
            };
            let got = germ_locus(
                &super::super::section_table::SectionTable::default(),
                bodies,
                &germ,
                band(),
            );
            let what = format!("own torus {own}, partner torus {partner}, on {operand:?}");
            if own && !partner {
                assert!(
                    matches!(got, Ok(super::GermLocus::Edge(None))),
                    "{what}: {got:?}"
                );
            } else {
                assert_site(
                    got,
                    (operand, edge, face),
                    EdgeCarrierSite::GermFrame,
                    &what,
                );
            }
        }
    }
}

/// **A germ along a spline or spiric edge of one solid alone has no
/// frame; along one of both it runs from end to end**
/// ([`super::GermLocus::Edge`]). Read for the face pair instead, a
/// coplanar pair's straight-chord test would take a curved edge for its
/// chord. Each
/// sheet stands as the edge's solid on each side, the other sheet as
/// its partner.
#[test]
fn a_germ_along_a_curved_edge_refuses_at_the_germ_frame() {
    for (name, (body, edge)) in [
        ("spline", bezier_arc_sheet(1.0, 1.0, Tol::witness())),
        (
            "spiric",
            spiric_cap(
                2.0,
                1.0,
                0.5,
                (-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2),
                Tol::witness(),
            ),
        ),
    ] {
        let (other, _) = bezier_arc_sheet(1.0, 0.5, Tol::witness());
        let (face, _) = plus_side(&body, edge);
        let germ = |on: Operand| HalfGerm {
            he: HalfEdgeKey::default(),
            a_face: if on == Operand::A {
                face
            } else {
                FaceKey::default()
            },
            b_face: if on == Operand::B {
                face
            } else {
                FaceKey::default()
            },
            a_locus: if on == Operand::A {
                Locus::OnEdge(edge)
            } else {
                Locus::InFace(FaceKey::default())
            },
            b_locus: if on == Operand::B {
                Locus::OnEdge(edge)
            } else {
                Locus::InFace(FaceKey::default())
            },
            dir: Vec3::new(1.0, 0.0, 0.0),
            branch: SectionPick::Only,
        };
        assert_site(
            germ_locus(
                &super::super::section_table::SectionTable::default(),
                (&body, &other),
                &germ(Operand::A),
                band(),
            ),
            (Operand::A, edge, face),
            EdgeCarrierSite::GermFrame,
            &format!("a {name} edge of A"),
        );
        assert_site(
            germ_locus(
                &super::super::section_table::SectionTable::default(),
                (&other, &body),
                &germ(Operand::B),
                band(),
            ),
            (Operand::B, edge, face),
            EdgeCarrierSite::GermFrame,
            &format!("a {name} edge of B"),
        );
        let both = germ_locus(
            &super::super::section_table::SectionTable::default(),
            (&body, &body),
            &HalfGerm {
                a_locus: Locus::OnEdge(edge),
                b_locus: Locus::OnEdge(edge),
                ..germ(Operand::A)
            },
            band(),
        );
        assert!(
            matches!(both, Ok(super::GermLocus::Edge(None))),
            "a {name} edge of both: {both:?}"
        );
    }
}

/// **A ring run holding a spline edge refuses before a wall's or a
/// quadric's closing winds it, and winds on a plane**: the wall closing,
/// whose chart has no closed-form image of one, and the quadric closing,
/// which reads no spline it holds no evidence of lying on the face for.
/// The run is the arc alone, closed by its chord. The refusal precedes
/// any reading of the face, so the sheet's plane face stands for the
/// wall and the quadric too: reverted, each closing answers
/// `RingIslandUnread` instead. The planar closing winds the run by the
/// arc's own area (`crate::loop_winding`): the arc stands above its
/// chord and runs `+x`, so the region is to its right, clockwise about
/// the outward `+z`.
/// The carried closing (`IslandClosing::Carried`) reads a spline run on
/// a cylinder, sphere or torus face from its edges' certificates
/// (`ring_path::CertifiedArc`): `cylinder_sphere_frame`'s turned-chart pose
/// reaches it on the drum's wall and its two-loop poses on the ball,
/// `germ_sphere_torus_placements` on the donut, and
/// `ring_path::spline_fuzz` searches its readings.
#[test]
fn a_ring_run_along_a_spline_edge_refuses_at_the_ring_run() {
    let (body, edge) = bezier_arc_sheet(1.0, 1.0, Tol::witness());
    let (face, he) = plus_side(&body, edge);
    let red = super::over(&body);
    let chord = SegmentCurve::of((he, he), None);
    let closings = [
        ("quadric", IslandClosing::Quadric(&chord)),
        (
            "wall",
            IslandClosing::Wall((
                Point3::new(0.0, 0.0, 0.0),
                UnitVec3::new(
                    Vec3::new(0.0, 1.0, 0.0),
                    geom_core::test_support::StandIn::Reading,
                    band(),
                )
                .unwrap(),
            )),
        ),
    ];
    for operand in Operand::BOTH {
        for (name, closing) in closings {
            assert_site(
                ring_run_turn(
                    (&red, operand),
                    face,
                    ((he, he), &Twins::new()),
                    closing,
                    band(),
                ),
                (operand, edge, face),
                EdgeCarrierSite::RingRun,
                &format!("{name} closing, operand {operand:?}"),
            );
        }
        let planar = IslandClosing::Planar(Vec3::new(0.0, 0.0, 1.0), &chord);
        let wound = ring_run_turn(
            (&red, operand),
            face,
            ((he, he), &Twins::new()),
            planar,
            band(),
        );
        assert!(
            matches!(wound, Ok(RunTurn::Encloses { ccw: false })),
            "planar closing, operand {operand:?}: {wound:?}"
        );
    }
}

/// **A germ along conic edges of both solids carries the edge's conic, and
/// one whose mint named a carried section's component is a desync**
/// ([`germ_locus`]): such a germ was minted against another reading of
/// its face pair's section, so its foot must not be read on the edge's
/// conic (where the carried lane's cached foot could then be read by
/// the edge lane's reader). The sheets are two sphere caps, each bounded
/// by its rim circle in two half-circle edges. Red where the guard is
/// dropped (the germ reads the edge's conic).
#[test]
fn a_germ_along_conic_edges_naming_a_carried_component_is_a_desync() {
    let (a, _) = crate::test_support_fixtures::sphere_cap(0.0, Tol::witness());
    let (b, _) = crate::test_support_fixtures::sphere_cap(0.5, Tol::witness());
    let circle = |body: &Body<f64>| {
        body.edges()
            .map(|(k, _)| k)
            .find(|&e| {
                body.edge(e)
                    .and_then(crate::live::EdgeView::certified)
                    .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Circle(_)))
            })
            .expect("a cap's rim is a circle")
    };
    let (ea, eb) = (circle(&a), circle(&b));
    let (fa, _) = plus_side(&a, ea);
    let (fb, _) = plus_side(&b, eb);
    let germ = |branch| HalfGerm {
        he: HalfEdgeKey::default(),
        a_face: fa,
        b_face: fb,
        a_locus: Locus::OnEdge(ea),
        b_locus: Locus::OnEdge(eb),
        dir: Vec3::new(0.0, 1.0, 0.0),
        branch,
    };
    let table = super::super::section_table::SectionTable::default();
    let read = |branch| germ_locus(&table, (&a, &b), &germ(branch), band());
    assert!(
        matches!(read(SectionPick::Only), Ok(super::GermLocus::Edge(Some(_)))),
        "a germ along the rims rides A's rim's conic: {:?}",
        read(SectionPick::Only)
    );
    assert!(
        matches!(
            read(SectionPick::Component(0)),
            Err(BooleanError::JoinDesync { .. })
        ),
        "a germ naming a carried component: {:?}",
        read(SectionPick::Component(0))
    );
}
