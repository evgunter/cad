//! **A refusal the viewer shows fits where it is shown.**
//!
//! The viewer renders a failed node's `NodeError` `Display` verbatim on
//! the feature tree's fault line and the status line, so the sentence a
//! kernel door writes is the sentence the person holding the mouse
//! reads. These rows build the case that sentence must serve and read
//! it back: what failed, the short reason, and the recourse.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::eval;
use crate::fixture::{Recorder, ang, len, revolve_about};

use editor_core::{LoopProgram, Node, ProfileProgram};

/// **A block across a cone's slanted wall unions, through the public
/// document doors.** The frustum (a full revolve about `y`, radius
/// `1 − 0.6·y`) and a block straddling its wall, whose faces along the
/// axis cut the cone in hyperbolas: the union's volume is the two less
/// the overlap, `∬ (√(R² − z²) − ½) dz dy` over the block's section.
#[test]
fn a_block_across_a_cones_wall_unions_through_the_document() {
    let mut r = Recorder::new();
    let cone_p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (0.4, 1.0), (0.0, 1.0)])
                .unwrap()
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let cone = r.insert(revolve_about(
        cone_p,
        (0.0, 0.0),
        crate::fixture::along_y(),
        ang(std::f64::consts::TAU),
    ));
    let block_p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon([(0.5, 0.4), (1.5, 0.4), (1.5, 0.6), (0.5, 0.6)])
                .unwrap()
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let block = r.insert(Node::Extrude {
        profile: block_p.into(),
        distance: len(0.5),
        slide: editor_core::straight(),
    });
    // Both in the world, the block straddling the cone's z = 0 meridian
    // plane: z ∈ [-0.25, 0.25].
    let cone = r.in_world(cone, &geom_core::RigidMotion::identity());
    let block = r.in_world(block, &editor_core::test_support::shift([0.0, 0.0, -0.25]));
    let union = r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![cone.into(), block.into()]),
    });
    let ev = eval::<f64>(&r.doc);
    let Some(editor_core::ValuePayload::Boolean(editor_core::BooleanValue::Body { body, .. })) =
        ev.value(union).map(|v| &v.payload)
    else {
        panic!("the cone × block union builds: {:?}", ev.stand(union));
    };
    let tol = geom_core::Tol::witness();
    let measured = topo::test_support::pinned_volume(
        "the union",
        &topo::test_support::finished("the union", body.body().clone(), tol),
        tol,
    );
    let n = 400;
    let mid = |k: i32, from: f64, by: f64| from + by * (f64::from(k) + 0.5) / f64::from(n);
    let overlap = (0..n)
        .flat_map(|i| (0..n).map(move |j| (i, j)))
        .map(|(i, j)| {
            let (radius, z) = (1.0 - 0.6 * mid(i, 0.4, 0.2), mid(j, -0.25, 0.5));
            (radius * radius - z * z).sqrt() - 0.5
        })
        .sum::<f64>()
        * (0.2 * 0.5)
        / f64::from(n * n);
    let want = 0.52 * std::f64::consts::PI + 0.1 - overlap;
    assert!(
        (measured.volume - want).abs() <= measured.volume_pad + 1e-6,
        "the union: {} ± {:e} against {want}",
        measured.volume,
        measured.volume_pad
    );
}

/// **The worked example**: a cone face met by a plane face along an open
/// conic whose arc cannot be written. The sentence names the faces and
/// the conic in the user's terms and ends on the recourse. The length
/// claim is not pinned here but by
/// [`every_rewritten_boolean_refusal_renders_within_the_budget`], over
/// every arm.
#[test]
fn the_open_conics_refusal_names_the_conic_and_ends_on_its_recourse() {
    let msg = rendered_boolean_refusals()
        .into_iter()
        .find_map(|(name, text)| (name == "GermSectionOpenConic").then_some(text))
        .expect("the arm is rendered");
    assert!(
        msg.contains(
            "the Boolean op refused: a flat face of one part cuts a cone face of the other \
             along a curve that never closes (a hyperbola)"
        ),
        "the refusal names the faces and the conic: {msg}"
    );
    assert!(
        msg.ends_with(
            "Recourse: tilt the parts so the flat face cuts the cone all the way round, or \
             keep it clear of the cone face"
        ),
        "the refusal ends on its recourse: {msg}"
    );
    assert!(
        !msg.contains("coincidence"),
        "a cone × plane section is not a coincidence refusal, and the wrapper must not \
         point the reader at that recourse: {msg}"
    );
    assert!(arena_key_in(&msg).is_none(), "no arena key dump: {msg}");
}

/// The first arena key's `Debug` shape (`FaceKey(1v1)`, …) the text
/// spells: a refusal the viewer shows names entities in words, never by
/// key.
fn arena_key_in(text: &str) -> Option<&'static str> {
    [
        "SolidKey(",
        "ShellKey(",
        "FaceKey(",
        "LoopKey(",
        "HalfEdgeKey(",
        "EdgeKey(",
        "VertexKey(",
    ]
    .into_iter()
    .find(|key| text.contains(key))
}

/// **The word budget for a refusal the viewer shows: 75 words**, counted
/// on the RENDERED sentence exactly as the feature tree's fault line and
/// the status line draw it (`NodeError`'s `Display`, the "node N failed:
/// the Boolean op refused:" wrapper included), with a representative
/// payload in every placeholder. 75 is what a person reads in one pass
/// at the status line's wrapped width; the worked example is 57.
///
/// Every `topo::BooleanError` arm whose prose the concision pass wrote,
/// and every `topo::PointInSolidError` arm as it arrives through
/// `BooleanError::Containment`, is constructed directly (the fixtures
/// that reach them are expensive or do not exist), rendered, and held
/// to the budget. The old text of the worked example alone rendered 277.
#[test]
fn every_rewritten_boolean_refusal_renders_within_the_budget() {
    const BUDGET: usize = 75;
    // The zero-band row's margin is half the zero threshold; its offer
    // is withheld where that over K lies at or below `EPS_MIN` (D4 ¶4),
    // as at the 1e-12 row.
    let band = geom_core::Band::linear(geom_core::Tol::witness()).expect("the witness band");
    let zero_band_offers = band.offer_deciding(0.5 * band.zero()).is_some();
    let mut problems = Vec::new();
    for (name, text) in rendered_boolean_refusals() {
        let words = text.split_whitespace().count();
        eprintln!("MEASURE {words} {name}: {text}");
        if words > BUDGET {
            problems.push(format!(
                "{name} renders {words} words, over {BUDGET}: {text}"
            ));
        }
        if let Some(key) = arena_key_in(&text) {
            problems.push(format!("{name} dumps an arena key ({key}): {text}"));
        }
        if text.contains("boolean_reduce:") || text.contains("point_in_solid:") {
            problems.push(format!("{name} carries a kernel stage prefix: {text}"));
        }
        if NO_TOLERANCE_PASSES.contains(&name) && text.contains("tolerance below") {
            problems.push(format!(
                "{name} offers a tolerance no smaller one honours: {text}"
            ));
        }
        if A_TOLERANCE_PASSES.contains(&name)
            && text.contains("tolerance below") != zero_band_offers
        {
            problems.push(format!(
                "{name} offers a tolerance exactly where one above EPS_MIN honours it \
                 ({zero_band_offers}): {text}"
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The rows whose refusal no smaller tolerance passes, so a sentence
/// that offers one spends words on a false offer: two spheres that
/// definitely cross (`SpheresMeet`'s negative verdict) cross at every
/// tolerance, and the Boolean cannot yet join them.
const NO_TOLERANCE_PASSES: &[&str] = &["SpheresMeet"];

/// The rows whose refusal a smaller tolerance passes, so the sentence
/// owes the value where it lies above `EPS_MIN`: a nesting clearance
/// within the zero band is decided nested below it (executed: `sweep`'s
/// `offer_rows`, `nested_in_the_zero_band`).
const A_TOLERANCE_PASSES: &[&str] = &["SpheresMeet (touching, nested within the zero band)"];

/// Every rewritten arm, rendered the way the viewer renders a failed node.
fn rendered_boolean_refusals() -> Vec<(&'static str, String)> {
    use geom::SurfaceKind;
    use geom_brep::WedgeEnd;
    use geom_core::{Band, Indeterminate, MarginDiag, Tol};
    use topo::{
        BooleanError, BooleanOp, ContactPair, EdgeKey, FaceKey, LoopKey, Operand,
        PointInSolidError, SectorRead, SolidKey, VertexKey,
    };

    let band = Band::linear(Tol::witness()).expect("the witness band");
    let diag = Indeterminate {
        margin: MarginDiag::value(3.0e-10),
        band,
        predicate: geom_core::test_support::StandIn::Reading.erased(),
        terminal_sliver: false,
    };
    // An in-band margin with every digit a real one carries: the
    // longest payload an escalation quotes.
    let in_band = Indeterminate {
        margin: MarginDiag::value(5.500000010982831e-9),
        ..diag
    };
    // An in-band enclosure, which quotes two numbers where a point
    // quotes one: the longest payload the interval lane reports.
    let enclosed = Indeterminate {
        margin: MarginDiag::enclosure(2.000000000000001e-9, 5.000000000000001e-9),
        ..diag
    };
    let face = FaceKey::default();
    let edge = EdgeKey::default();
    let declaration = ContactPair {
        a: face,
        b: face,
        class: topo::GlueClass::Rest,
    };
    let boolean: Vec<(&'static str, BooleanError)> = vec![
        (
            "CurvedPairUnsupported",
            BooleanError::CurvedPairUnsupported {
                op: None,
                site: topo::PairRefusalSite::OperandGate,
                operand: Operand::A,
                face,
                kind: SurfaceKind::Approx,
                other_face: face,
                other_kind: SurfaceKind::Cylinder,
            },
        ),
        (
            "CurvedPairUnsupported (interior-loop guard)",
            BooleanError::CurvedPairUnsupported {
                op: Some(BooleanOp::Intersect),
                site: topo::PairRefusalSite::InteriorLoopGuard,
                operand: Operand::A,
                face,
                kind: SurfaceKind::Torus,
                other_face: face,
                other_kind: SurfaceKind::Plane,
            },
        ),
        (
            "CurvedBooleanUnsupported",
            BooleanError::CurvedBooleanUnsupported {
                operand: Operand::B,
                face,
                kind: SurfaceKind::Approx,
            },
        ),
        (
            "CurvedPierceUnsupported",
            BooleanError::CurvedPierceUnsupported {
                operand: Operand::A,
                face,
                edge,
                band,
                trim: None,
            },
        ),
        (
            "JunctionEndUnread (no lane)",
            BooleanError::JunctionEndUnread {
                operand: Operand::A,
                face,
                edge,
                gap: topo::JunctionEndGap::NoLane {
                    curve: geom::CurveKind::Ellipse,
                    surface: SurfaceKind::Torus,
                },
            },
        ),
        (
            "JunctionEndUnread (no window)",
            BooleanError::JunctionEndUnread {
                operand: Operand::A,
                face,
                edge,
                gap: topo::JunctionEndGap::Window,
            },
        ),
        (
            "JunctionEndUnread (a closed edge)",
            BooleanError::JunctionEndUnread {
                operand: Operand::A,
                face,
                edge,
                gap: topo::JunctionEndGap::Closed,
            },
        ),
        (
            "CurvedSectorSideUnsupported",
            BooleanError::CurvedSectorSideUnsupported {
                verdict: geom_brep::recourse::Refused::Negative {
                    margin: MarginDiag::value(-3.0e-4),
                },
            },
        ),
        (
            "EdgeCarrierUnsupported(PlanarCrossing)",
            BooleanError::EdgeCarrierUnsupported {
                operand: Operand::A,
                edge,
                face,
                face_of: Operand::B,
                site: topo::EdgeCarrierSite::PlanarCrossing,
            },
        ),
        (
            "EdgeCarrierUnsupported(CurvedCrossing)",
            BooleanError::EdgeCarrierUnsupported {
                operand: Operand::B,
                edge,
                face,
                face_of: Operand::A,
                site: topo::EdgeCarrierSite::CurvedCrossing,
            },
        ),
        (
            "EdgeCarrierUnsupported(GermFrame)",
            BooleanError::EdgeCarrierUnsupported {
                operand: Operand::A,
                edge,
                face,
                face_of: Operand::A,
                site: topo::EdgeCarrierSite::GermFrame,
            },
        ),
        (
            "EdgeCarrierUnsupported(RingRun)",
            BooleanError::EdgeCarrierUnsupported {
                operand: Operand::B,
                edge,
                face,
                face_of: Operand::B,
                site: topo::EdgeCarrierSite::RingRun,
            },
        ),
        (
            "SplineCrossingUnsettled",
            BooleanError::SplineCrossingUnsettled {
                operand: Operand::A,
                edge,
                face,
                face_of: Operand::B,
                why: geom_brep::roots::Unsettled::Crease,
            },
        ),
        (
            "PointSplitCarrierUnsupported",
            BooleanError::PointSplitCarrierUnsupported {
                operand: Operand::A,
                edge,
            },
        ),
        (
            "GermEdgeCarrierUnsupported",
            BooleanError::GermEdgeCarrierUnsupported {
                operand: Operand::B,
                edge,
                closed: false,
            },
        ),
        (
            "GermEdgeCarrierUnsupported (closed)",
            BooleanError::GermEdgeCarrierUnsupported {
                operand: Operand::B,
                edge,
                closed: true,
            },
        ),
        (
            "ArcLoopContainmentUnsupported",
            BooleanError::ArcLoopContainmentUnsupported {
                operand: Operand::A,
                cause: topo::Uncrossable {
                    r#loop: LoopKey::default(),
                    edge,
                    carrier: topo::UncrossableCarrier::Spiric,
                },
            },
        ),
        (
            "PointInFaceRefused(EmptyLoop)",
            BooleanError::PointInFaceRefused {
                operand: Operand::B,
                face,
                refusal: topo::ContainError::EmptyLoop(LoopKey::default()),
            },
        ),
        (
            "PointInFaceRefused(LoopUnreadable)",
            BooleanError::PointInFaceRefused {
                operand: Operand::B,
                face,
                refusal: topo::ContainError::LoopUnreadable(LoopKey::default()),
            },
        ),
        (
            "PointInFaceRefused(RayExhausted)",
            BooleanError::PointInFaceRefused {
                operand: Operand::B,
                face,
                refusal: topo::ContainError::RayExhausted(LoopKey::default()),
            },
        ),
        (
            "PointInFaceRefused(Curved(CorruptFace))",
            BooleanError::PointInFaceRefused {
                operand: Operand::A,
                face,
                refusal: topo::ContainError::Curved(PointInSolidError::CorruptFace { face }),
            },
        ),
        (
            "PointInFaceRefused(Curved(RegionRayExhausted))",
            BooleanError::PointInFaceRefused {
                operand: Operand::A,
                face,
                refusal: topo::ContainError::Curved(PointInSolidError::RegionRayExhausted { face }),
            },
        ),
        (
            "PointInFaceRefused(Uncrossable)",
            BooleanError::PointInFaceRefused {
                operand: Operand::B,
                face,
                refusal: topo::ContainError::Uncrossable(topo::Uncrossable {
                    r#loop: LoopKey::default(),
                    edge: EdgeKey::default(),
                    carrier: topo::UncrossableCarrier::Spline,
                }),
            },
        ),
        (
            "PointInFaceRefused(ArcEndClearOfCorners)",
            BooleanError::PointInFaceRefused {
                operand: Operand::B,
                face,
                refusal: topo::test_support::arc_end_clear_of_corners(true),
            },
        ),
        (
            "InsideOutOperand",
            BooleanError::InsideOutOperand {
                operand: Operand::B,
                errors: vec![topo::ValidationError::NegativeVolume {
                    solid: topo::SolidKey::default(),
                }],
            },
        ),
        (
            "NonMaximalFaces",
            BooleanError::NonMaximalFaces {
                operand: Operand::B,
                edge,
            },
        ),
        (
            "CoplanarNeighbours",
            BooleanError::CoplanarNeighbours {
                operand: Operand::B,
                faces: [face, face],
                offset: diag,
            },
        ),
        (
            "FallbackExtentUnsupported",
            BooleanError::FallbackExtentUnsupported {
                operand: Operand::A,
                face,
                what: "the sphere's section circle runs near the plane face's boundary — \
                       whole-circle membership cannot be certified from the enclosures, \
                       and no crossing layer saw an event",
            },
        ),
        (
            "GermFrameUnsupported",
            BooleanError::GermFrameUnsupported {
                a_face: face,
                a_kind: SurfaceKind::Cylinder,
                b_face: face,
                b_kind: SurfaceKind::Sphere,
            },
        ),
        (
            "GermSectionOpenConic",
            BooleanError::GermSectionOpenConic {
                a_face: face,
                a_kind: SurfaceKind::Plane,
                b_face: face,
                b_kind: SurfaceKind::Cone,
                conic: geom_brep::OpenConic::Hyperbola,
            },
        ),
        (
            "NodeUnbuilt (a corner)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::Corner(topo::Operand::A),
            },
        ),
        (
            "NodeUnbuilt (a curved neighbour)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::CurvedNeighbour(topo::Operand::B),
            },
        ),
        (
            "NodeUnbuilt (a tangent neighbour)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::TangentNeighbour(topo::Operand::A),
            },
        ),
        (
            "NodeUnbuilt (two edges in one sector)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::EdgesInOneSector(topo::Operand::B),
            },
        ),
        (
            "NodeUnbuilt (tangent rims)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::TangentRims(Some(topo::Operand::B)),
            },
        ),
        (
            "NodeUnbuilt (coplanar caps)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::CoplanarCaps,
            },
        ),
        (
            "NodeUnbuilt (two vertices)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::TwoVertices(topo::Operand::A),
            },
        ),
        (
            "NodeUnbuilt (contacts past the node)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::ContactsPastNode(topo::Operand::B),
            },
        ),
        (
            "NodeUnbuilt (an untagged boundary)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::UntaggedBoundary(topo::Operand::A),
            },
        ),
        (
            "NodeUnbuilt (unplaced)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::Unplaced(topo::Operand::B),
            },
        ),
        (
            "NodeUnbuilt (a germ on the node)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::GermOnNode,
            },
        ),
        (
            "NodeUnbuilt (an edge along a branch)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::EdgeAlongBranch(topo::Operand::A),
            },
        ),
        (
            "NodeUnbuilt (a seam's rays unparted)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::SeamRaysUnparted,
            },
        ),
        (
            "NodeUnbuilt (a seam's arcs unjoined)",
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: topo::NodeWhy::SeamUnjoined(geom_brep::Unjoined::Partner),
            },
        ),
        (
            "NonFiniteSectorChord",
            BooleanError::NonFiniteSectorChord {
                vertex: VertexKey::default(),
                face,
            },
        ),
        (
            "UnderflowedSectorChord",
            BooleanError::UnderflowedSectorChord {
                vertex: VertexKey::default(),
                face,
            },
        ),
        (
            "Escalated",
            topo::BooleanError::escalated_on(
                topo::BooleanDecision::Coincidence(
                    topo::Coincide::VertexOnFace,
                    topo::DeclarationRead::Moot,
                ),
                diag,
            ),
        ),
        // The longest escalations in band, with a point payload and with
        // an enclosure (every decision is held under this budget by
        // `topo`'s `every_escalation_renders_within_the_viewers_word_budget`).
        (
            "Escalated (PierceCurvature, in band)",
            topo::BooleanError::escalated_on(topo::BooleanDecision::PierceCurvature, in_band),
        ),
        (
            "Escalated (PierceCurvature, in-band enclosure)",
            topo::BooleanError::escalated_on(topo::BooleanDecision::PierceCurvature, enclosed),
        ),
        (
            "Escalated (Neighbours(Parallel), in-band enclosure)",
            topo::BooleanError::escalated_on(
                topo::BooleanDecision::Neighbours(geom_brep::PlaneRung::Parallel),
                enclosed,
            ),
        ),
        (
            "Escalated (LeverArm(Seam), in-band enclosure)",
            topo::BooleanError::escalated_on(
                topo::BooleanDecision::LeverArm(topo::LeverArm::Seam),
                enclosed,
            ),
        ),
        (
            "Escalated (TangentSide, declared, in-band enclosure)",
            topo::BooleanError::escalated_on(
                topo::BooleanDecision::Coincidence(
                    topo::Coincide::TangentSide,
                    topo::DeclarationRead::Spent(topo::GlueClass::Tangent),
                ),
                enclosed,
            ),
        ),
        (
            "Escalated (Sphere(Nested), in-band enclosure)",
            topo::BooleanError::escalated_on(
                topo::BooleanDecision::Sphere(topo::SphereQuestion::Nested),
                enclosed,
            ),
        ),
        (
            "SpheresMeet",
            BooleanError::SpheresMeet {
                operand: Operand::A,
                face,
                verdict: geom_brep::recourse::Refused::Negative {
                    margin: MarginDiag::value(-0.5),
                },
            },
        ),
        (
            "SpheresMeet (touching, nested within the zero band)",
            BooleanError::SpheresMeet {
                operand: Operand::A,
                face,
                verdict: geom_brep::recourse::Refused::Zero(geom_brep::recourse::Classified {
                    margin: MarginDiag::value(0.5 * band.zero()),
                    band,
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                }),
            },
        ),
        (
            "Escalated (LeverArm(Seam), in band)",
            topo::BooleanError::escalated_on(
                topo::BooleanDecision::LeverArm(topo::LeverArm::Seam),
                in_band,
            ),
        ),
        (
            "Escalated (EdgeOnPlane, no declaration read, in band)",
            topo::BooleanError::escalated_on(
                topo::BooleanDecision::Coincidence(
                    topo::Coincide::EdgeOnPlane,
                    topo::DeclarationRead::Moot,
                ),
                in_band,
            ),
        ),
        // The longest escalation of every decision in band, and the
        // longest coincidence (rendered over `every_decision` in PR
        // 3513's second fix pass: F7's in-band bend rendered 77).
        (
            "Escalated (Neighbours(Parallel), in band)",
            topo::BooleanError::escalated_on(
                topo::BooleanDecision::Neighbours(geom_brep::PlaneRung::Parallel),
                in_band,
            ),
        ),
        (
            "Escalated (TangentSide, declared, in band)",
            topo::BooleanError::escalated_on(
                topo::BooleanDecision::Coincidence(
                    topo::Coincide::TangentSide,
                    topo::DeclarationRead::Spent(topo::GlueClass::Tangent),
                ),
                in_band,
            ),
        ),
        (
            "ShellWitnessExhausted",
            BooleanError::ShellWitnessExhausted {
                operand: Operand::B,
                shell: topo::ShellKey::default(),
                on_boundary: 26,
                in_band: 0,
                open: topo::ShellOpen::Witnesses(None),
            },
        ),
        (
            "ShellWitnessExhausted (in band)",
            BooleanError::ShellWitnessExhausted {
                operand: Operand::B,
                shell: topo::ShellKey::default(),
                on_boundary: 20,
                in_band: 6,
                open: topo::ShellOpen::Witnesses(Some(topo::PointInSolidError::RayExhausted)),
            },
        ),
        (
            "CoincidentShell (unpaired)",
            BooleanError::CoincidentShell {
                operand: Operand::A,
                shell: topo::ShellKey::default(),
                orientation: topo::ShellOrientation::Unpaired { face },
            },
        ),
        (
            "CoincidentShell (mixed)",
            BooleanError::CoincidentShell {
                operand: Operand::B,
                shell: topo::ShellKey::default(),
                orientation: topo::ShellOrientation::Mixed,
            },
        ),
        (
            "CoincidentShell (not covered back)",
            BooleanError::CoincidentShell {
                operand: Operand::A,
                shell: topo::ShellKey::default(),
                orientation: topo::ShellOrientation::Same,
            },
        ),
        (
            "TouchEndsBesideEdge",
            BooleanError::TouchEndsBesideEdge {
                faces: [topo::FaceKey::default(); 2],
            },
        ),
        (
            "RimCuspArmUnbuilt",
            BooleanError::RimCuspArmUnbuilt {
                pair: declaration,
                wedge: WedgeEnd::Slit,
            },
        ),
        (
            "RimOverlapArmUnbuilt",
            BooleanError::RimOverlapArmUnbuilt {
                faces: [
                    (topo::FaceKey::default(), SurfaceKind::Cylinder),
                    (topo::FaceKey::default(), SurfaceKind::Torus),
                ],
            },
        ),
        (
            "HeldPierceUnbuilt",
            BooleanError::HeldPierceUnbuilt {
                operand: Operand::A,
                face: topo::FaceKey::default(),
                pierced: topo::FaceKey::default(),
                kind: SurfaceKind::Cylinder,
                pierced_kind: SurfaceKind::Plane,
                placed: false,
            },
        ),
        (
            "SharedVertexCrossings",
            BooleanError::SharedVertexCrossings {
                operand: Operand::B,
                vertex: VertexKey::default(),
                partners: [VertexKey::default(); 2],
                why: topo::SharedStarts::NoneClear,
            },
        ),
        (
            "CrossingsAlongAContactLine",
            BooleanError::CrossingsAlongAContactLine {
                a_vertex: VertexKey::default(),
                b_vertex: VertexKey::default(),
            },
        ),
        (
            "LineMaterialUnread (along)",
            BooleanError::LineMaterialUnread {
                a_vertex: VertexKey::default(),
                b_vertex: VertexKey::default(),
                why: topo::LineUnread::Along,
            },
        ),
        (
            "LineMaterialUnread (unplaced)",
            BooleanError::LineMaterialUnread {
                a_vertex: VertexKey::default(),
                b_vertex: VertexKey::default(),
                why: topo::LineUnread::Unplaced,
            },
        ),
        (
            "LineMaterialUnread (edge by line)",
            BooleanError::LineMaterialUnread {
                a_vertex: VertexKey::default(),
                b_vertex: VertexKey::default(),
                why: topo::LineUnread::EdgeByLine,
            },
        ),
        (
            "LineMaterialUnread (contradicted)",
            BooleanError::LineMaterialUnread {
                a_vertex: VertexKey::default(),
                b_vertex: VertexKey::default(),
                why: topo::LineUnread::Contradicted,
            },
        ),
        (
            "LineMaterialUnread (no reference)",
            BooleanError::LineMaterialUnread {
                a_vertex: VertexKey::default(),
                b_vertex: VertexKey::default(),
                why: topo::LineUnread::NoReference,
            },
        ),
        (
            "LineMaterialUnread (run unknown)",
            BooleanError::LineMaterialUnread {
                a_vertex: VertexKey::default(),
                b_vertex: VertexKey::default(),
                why: topo::LineUnread::RunUnknown,
            },
        ),
        (
            "PinchRaysInAFace",
            BooleanError::PinchRaysInAFace {
                operand: Operand::A,
                face: FaceKey::default(),
            },
        ),
        (
            "VertexReadTwice",
            BooleanError::VertexReadTwice {
                operand: Operand::A,
                vertex: VertexKey::default(),
                reads: [
                    SectorRead::Pierce(FaceKey::default()),
                    SectorRead::Pair(VertexKey::default()),
                ],
                in_band: None,
            },
        ),
        (
            "PartnerAlongFace",
            BooleanError::PartnerAlongFace {
                operand: Operand::A,
                vertex: VertexKey::default(),
                face: FaceKey::default(),
                partner: VertexKey::default(),
                along: topo::AlongFace::FacesInOnePlane,
            },
        ),
        (
            "TouchesItself",
            BooleanError::TouchesItself {
                operand: Operand::A,
                record: Some(0),
                faces: [FaceKey::default(); 2],
            },
        ),
        (
            "SolidsOverlap",
            BooleanError::SolidsOverlap {
                operand: Operand::A,
                solids: [topo::SolidKey::default(); 2],
                unread: None,
            },
        ),
        (
            "SolidsOverlap (unread)",
            BooleanError::SolidsOverlap {
                operand: Operand::A,
                solids: [topo::SolidKey::default(); 2],
                unread: Some(Box::new(BooleanError::TangencyUnsupported)),
            },
        ),
        (
            "ToolFuseRefused (unread)",
            BooleanError::ToolFuseRefused {
                why: Box::new(topo::ToolFuseRefusal::Unread {
                    solids: [topo::SolidKey::default(); 2],
                    error: BooleanError::TangencyUnsupported,
                }),
            },
        ),
        (
            "ToolFuseRefused (touch)",
            BooleanError::ToolFuseRefused {
                why: Box::new(topo::ToolFuseRefusal::Touch {
                    cells: [topo::Cell::Edge(topo::EdgeKey::default()); 2],
                }),
            },
        ),
        (
            "TouchesItself (no record)",
            BooleanError::TouchesItself {
                operand: Operand::A,
                record: None,
                faces: [FaceKey::default(); 2],
            },
        ),
        (
            "JoinedRestUnread",
            BooleanError::JoinedRestUnread {
                operand: Operand::A,
                faces: [FaceKey::default(); 2],
                why: topo::RestUnread::Area(Box::new(topo::ChartRegionError::TouchingBoundary)),
            },
        ),
        (
            "JoinedRestUnread (no reading)",
            BooleanError::JoinedRestUnread {
                operand: Operand::A,
                faces: [FaceKey::default(); 2],
                why: topo::RestUnread::Pair(topo::PairUnread::OutsideInventory),
            },
        ),
        (
            "JoinedRestUnread (in band)",
            BooleanError::JoinedRestUnread {
                operand: Operand::A,
                faces: [FaceKey::default(); 2],
                why: topo::RestUnread::Carriers(geom_brep::CarrierEqError::Undecided {
                    coincidence: geom_brep::CoincidenceMeasure::Undecided(in_band),
                    relation: geom_brep::CarrierRelation::SameOpposite,
                }),
            },
        ),
        (
            "JoinedRestUnread (unparted)",
            BooleanError::JoinedRestUnread {
                operand: Operand::A,
                faces: [FaceKey::default(); 2],
                why: topo::RestUnread::Unparted,
            },
        ),
        (
            "JoinedTouchUnsettled",
            BooleanError::JoinedTouchUnsettled {
                operand: Operand::A,
                solids: [topo::SolidKey::default(); 2],
                faces: [FaceKey::default(); 2],
                finding: Box::new(topo::ValidationError::UnrecordedContact {
                    contact: topo::CensusContact::VertexVertex {
                        a: topo::VertexKey::default(),
                        b: topo::VertexKey::default(),
                    },
                    witness: String::new(),
                    margin: None,
                }),
            },
        ),
        (
            "ToolSeatUnread",
            BooleanError::ToolSeatUnread {
                record: 0,
                cells: [topo::Cell::Face(FaceKey::default()); 2],
            },
        ),
        (
            "ToolSeatUnread (lower cells)",
            BooleanError::ToolSeatUnread {
                record: 0,
                cells: [topo::Cell::Edge(topo::EdgeKey::default()); 2],
            },
        ),
        (
            "ToolFuseRefused",
            BooleanError::ToolFuseRefused {
                why: Box::new(topo::ToolFuseRefusal::Step(BooleanError::TouchesItself {
                    operand: Operand::A,
                    record: Some(0),
                    faces: [FaceKey::default(); 2],
                })),
            },
        ),
        (
            "ToolFuseRefused (holding)",
            BooleanError::ToolFuseRefused {
                why: Box::new(topo::ToolFuseRefusal::Holding {
                    face: FaceKey::default(),
                    refusal: topo::HeldRefusal::NotUnder {
                        member_face: (0, FaceKey::default()),
                    },
                }),
            },
        ),
        (
            "RunBetweenVertices",
            BooleanError::RunBetweenVertices {
                operand: Operand::A,
                face,
                vertices: [VertexKey::default(); 2],
            },
        ),
        (
            "SelfTouchUnread",
            BooleanError::SelfTouchUnread {
                operand: Operand::A,
                face,
                vertices: [VertexKey::default(); 2],
                why: topo::TouchUnread::InBand,
                predicate: None,
            },
        ),
        (
            "NonManifoldResult",
            BooleanError::NonManifoldResult {
                a_vertex: VertexKey::default(),
                b_vertices: [VertexKey::default(); 2],
            },
        ),
    ];
    let contained: Vec<(&'static str, PointInSolidError)> = vec![
        (
            "Containment(Escalated)",
            PointInSolidError::Escalated { face, diag },
        ),
        ("Containment(RayExhausted)", PointInSolidError::RayExhausted),
        (
            "Containment(RegionRayExhausted)",
            PointInSolidError::RegionRayExhausted { face },
        ),
        (
            "Containment(Loop(RayExhausted))",
            PointInSolidError::Loop(topo::PointInLoopError::RayExhausted {
                r#loop: LoopKey::default(),
            }),
        ),
        (
            "Containment(Loop(CorruptLoop))",
            PointInSolidError::Loop(topo::PointInLoopError::CorruptLoop {
                r#loop: LoopKey::default(),
            }),
        ),
        (
            "Containment(Loop(LoneLoop))",
            PointInSolidError::Loop(topo::PointInLoopError::LoneLoop {
                r#loop: LoopKey::default(),
            }),
        ),
        (
            "Containment(Loop(Uncrossable))",
            PointInSolidError::Loop(topo::PointInLoopError::Uncrossable(topo::Uncrossable {
                r#loop: Default::default(),
                edge: Default::default(),
                carrier: topo::UncrossableCarrier::Spline,
            })),
        ),
        (
            "Containment(ZeroVolumeBody)",
            PointInSolidError::ZeroVolumeBody,
        ),
        (
            "Containment(CorruptFace)",
            PointInSolidError::CorruptFace { face },
        ),
        (
            "Containment(KindUnsupported)",
            PointInSolidError::KindUnsupported {
                face,
                kind: SurfaceKind::Spindle,
            },
        ),
        (
            "Containment(VolumeUncertified)",
            PointInSolidError::VolumeUncertified,
        ),
        (
            "Containment(PartialSphereFace)",
            PointInSolidError::PartialSphereFace { face },
        ),
        (
            "Containment(PartialConeFace)",
            PointInSolidError::PartialConeFace { face },
        ),
        (
            "Containment(PartialTorusFace)",
            PointInSolidError::PartialTorusFace { face },
        ),
        (
            "Containment(PartialSplineFace)",
            PointInSolidError::PartialSplineFace { face },
        ),
        (
            "Containment(EdgeCarrierUnsupported)",
            PointInSolidError::EdgeCarrierUnsupported {
                face,
                cause: topo::Uncrossable {
                    r#loop: Default::default(),
                    edge: Default::default(),
                    carrier: topo::UncrossableCarrier::Spiric,
                },
            },
        ),
        (
            "Containment(SplineCrossingUnread)",
            PointInSolidError::SplineCrossingUnread {
                face,
                r#loop: Default::default(),
                edge: Default::default(),
            },
        ),
        (
            "Containment(WallOutlineUnsupported)",
            PointInSolidError::WallOutlineUnsupported { face },
        ),
        (
            "Containment(RootCountDisagrees)",
            PointInSolidError::RootCountDisagrees {
                face,
                certified: 2,
                constructed: 4,
            },
        ),
        (
            "Containment(NoSuchSolid)",
            PointInSolidError::NoSuchSolid {
                solid: SolidKey::default(),
            },
        ),
    ];
    boolean
        .into_iter()
        .chain(
            contained
                .into_iter()
                .map(|(name, e)| (name, BooleanError::Containment(e))),
        )
        .map(|(name, e)| (name, as_the_viewer_shows_it(e)))
        .collect()
}

/// A `BooleanError` as the feature tree's fault line draws it: the
/// failed node's `NodeError` `Display`, wrapper included.
fn as_the_viewer_shows_it(e: topo::BooleanError) -> String {
    editor_core::NodeError {
        node: editor_core::RecipeNodeId::new(0, 5),
        kind: editor_core::NodeErrorKind::Boolean {
            error: Box::new(e),
            site: Box::default(),
        },
        escalations: std::sync::Arc::new(Vec::new()),
        verdicts: std::sync::Arc::default(),
        marks: std::sync::Arc::default(),
        sym: std::sync::Arc::default(),
        keys: None,
    }
    .to_string()
}
