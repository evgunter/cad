//! Which two solids a census finding is about.

use geom_core::Real;

use crate::body::Body;
use crate::boolean::site::ReadBack;
use crate::entity::{EdgeKey, EntityId, FaceKey, SolidKey, VertexKey};
use crate::validate::{CensusContact, CensusSubject, ValidationError};

/// **The two solids a census finding is about**, smaller key first: the pair
/// an interference verdict decided, the two entities an undecidable or an
/// escalated verdict names, the two cells of an unrecorded touch, the two
/// edges of a coincident-wedges verdict, the edge and face of a
/// face-through-wedge verdict, the one solid (twice) of a solid crossing
/// itself, the two faces of a contradicted declaration or of a pair the
/// census had no lane for, and the pair a cell that did not read was read
/// for.
///
/// `None` for a finding that names no pair of solids: a stale record, a
/// subject that is one entity alone, a touch with a cell of an input or a
/// tool, and every finding about one body's own topology. The match is
/// exhaustive, so a reader that sorts findings by solid (the in-arrival
/// discard, `editor_core`'s `finding_group`) never keeps one it could not
/// place by accident: a finding added to [`ValidationError`] fails to
/// compile here until it is placed.
pub fn census_finding_solids<T: Real>(
    body: &Body<T>,
    error: &ValidationError,
) -> Option<(SolidKey, SolidKey)> {
    use ValidationError as E;
    let edge = |e| crate::census_cell_solid(body, crate::Cell::Edge(e));
    let face = |f| body.solid_of_face(f);
    let (x, y) = match error {
        E::InstanceInterference { outer, inner, .. } => (*outer, *inner),
        E::SameSideInterference { a, b } => (face(*a)?, face(*b)?),
        E::TouchInterference { a, b, .. } => (
            crate::census_cell_solid(body, *a)?,
            crate::census_cell_solid(body, *b)?,
        ),
        E::CensusUndecidable { a, b, .. } | E::CensusEscalated { a, b, .. } => (
            crate::census_entity_solid(body, *a)?,
            crate::census_entity_solid(body, *b)?,
        ),
        // A pierce, or a crossing whose side test read `SameSide`, by
        // its own cells: two solids', or one solid's crossing itself.
        E::UnrecordedContact {
            contact: crate::CensusContact::EdgeFacePierce { edge: e, face: f },
            ..
        } => (edge(*e)?, face(*f)?),
        E::UnrecordedContact {
            contact:
                crate::CensusContact::EdgeEdgeCross {
                    a,
                    b,
                    side: Some(crate::CrossingSideVerdict::SameSide),
                },
            ..
        } => (edge(*a)?, edge(*b)?),
        touch @ E::UnrecordedContact { .. } => {
            let [x, y] = crate::census_contact_row(touch)?
                .cells
                .map(|cell| crate::census_cell_solid(body, cell));
            (x?, y?)
        }
        E::CoincidentWedgesOverlap { edges: [a, b], .. }
        | E::CoincidentWedgesOverlapUndecided { edges: [a, b], .. } => (edge(*a)?, edge(*b)?),
        E::FaceThroughEdgeWedge {
            edge: e, face: f, ..
        }
        | E::FaceThroughEdgeWedgeUndecided {
            edge: e, face: f, ..
        } => (edge(*e)?, face(*f)?),
        // A solid crossing itself is about that one solid, placed as
        // (s, s) as census `Named::of` reads it: inside an arrival a
        // door already censused, it is that door's.
        E::BoundaryCrossesItself { solid, .. }
        | E::BoundaryCrossesItselfUndecided { solid, .. } => (*solid, *solid),
        E::ContactContradicted { record, .. } => (face(record.a)?, face(record.b)?),
        E::CensusUnsupported { subject, .. } | E::CensusLaneUnsupported { subject } => {
            match subject {
                crate::CensusSubject::FacePair(a, b) => (face(*a)?, face(*b)?),
                // The pair, and never the cell alone: a part's own census
                // reads its cell for no pair that crosses to another part,
                // so a finding placed by the cell would be discarded unheard.
                crate::CensusSubject::CellOfPair { a, b, .. } => (
                    crate::census_entity_solid(body, *a)?,
                    crate::census_entity_solid(body, *b)?,
                ),
                crate::CensusSubject::Entity(_) => return None,
            }
        }
        // Census findings that name no two solids: a stale record is
        // about the record a door carried, not a meeting; an arc end off
        // its corner names one face.
        E::StaleContactDeclaration { .. } | E::ArcEndOffCorner { .. } => return None,
        // Every other finding is about one body's own topology or
        // geometry, never a pair of solids. Listed rather than a
        // wildcard, so a finding topo adds is placed here by hand.
        E::OutsideSessionBox { .. }
        | E::PastRoundingReach { .. }
        | E::SessionBoxUnshown { .. }
        | E::SessionBoxUncovered { .. }
        | E::Band { .. }
        | E::DanglingDescription { .. }
        | E::UncertifiableSurface { .. }
        | E::PoisonedSurfaceDescription { .. }
        | E::ApproxCertification { .. }
        | E::ScrewCertification { .. }
        | E::ApproxLaneUnsupported { .. }
        | E::SheetApexReached { .. }
        | E::PoisonedSurfaceDatum { .. }
        | E::PoisonedCurveDatum { .. }
        | E::CreasedSurface { .. }
        | E::CreasedCurve { .. }
        | E::EdgeCertification { .. }
        | E::DescriptionNotAdjacent { .. }
        | E::PlanarFaceResidual { .. }
        | E::PlanarFaceEscalated { .. }
        | E::PlanarBoundaryResidual { .. }
        | E::PlanarBoundaryEscalated { .. }
        | E::SliverDihedral { .. }
        | E::TransverseNotIntrinsic { .. }
        | E::MixedDihedral { .. }
        | E::ScaffoldAtRest { .. }
        | E::JoinableVertexAtRest { .. }
        | E::JoinUndecidedAtRest { .. }
        | E::MergeableFacesAtRest { .. }
        | E::MergeUndecidedAtRest { .. }
        | E::TangentNotIntrinsic { .. }
        | E::LaminaWedge { .. }
        | E::NoDihedralArm { .. }
        | E::LoopRoleInverted { .. }
        | E::LoopTurnUndecided { .. }
        | E::LoopTurnUncertified { .. }
        | E::LoopEnclosesNothing { .. }
        | E::CurvedSenseInverted { .. }
        | E::CurvedSideUnread { .. }
        | E::SeamRegionOvercovered { .. }
        | E::SeamRegionCoverUnresolved { .. }
        | E::TorusFaceOutsideItsLoops { .. }
        | E::ChartSingularityNotAVertex { .. }
        | E::ChartSingularityUndecided { .. }
        | E::WrapTipOffChartSingularity { .. }
        | E::WrapTipUndecided { .. }
        | E::WrapTipWithoutChartSingularity { .. }
        | E::NegativeVolume { .. }
        | E::SliverInsideOut { .. }
        | E::VolumeUncomputable { .. }
        | E::VolumeSignUnresolved { .. }
        | E::OrientationUndecided { .. }
        | E::Pcurve { .. }
        | E::RingMeetsOuter { .. }
        | E::RingContactEscalated { .. }
        | E::RingContactUnread { .. }
        | E::RingOutsideOuter { .. }
        | E::RingNestingUndecided { .. }
        | E::CycleOffFaceSide { .. }
        | E::CycleSideUndecided { .. }
        | E::FaceRegionUnbuilt { .. }
        | E::RingWoundWithFace { .. }
        | E::LoopsNotShownApart { .. }
        | E::LoopPlaceUnread { .. }
        | E::EssentialCyclesUnpaired { .. }
        | E::RingMeetsRing { .. }
        | E::RingPairContactEscalated { .. }
        | E::RingPairContactUnread { .. }
        | E::RingInsideRing { .. }
        | E::RingPairNestingUndecided { .. }
        | E::PinchCornerCrossed { .. }
        | E::PinchCornerEscalated { .. }
        | E::LoopCrossesItself { .. }
        | E::LoopSelfMeetingUndecided { .. }
        | E::TiedVertexUnread { .. }
        | E::ShellWinding { .. }
        | E::SolidOuterShells { .. }
        | E::ShellRoleUndecided { .. }
        | E::CuspEdgesMissing { .. }
        | E::MaterialOnBothSides { .. }
        | E::DanglingTopology { .. }
        | E::DanglingGeometry { .. }
        | E::NextPrevMismatch { .. }
        | E::LoopCycleOverrun { .. }
        | E::ParentLoopMismatch { .. }
        | E::UnreachableHalfEdge { .. }
        | E::EdgeHalvesIdentical { .. }
        | E::EdgeSlotBackpointerMismatch { .. }
        | E::HalfEdgeUnclaimed { .. }
        | E::HalfEdgeMultiplyClaimed { .. }
        | E::EdgeNotAntiparallel { .. }
        | E::EmanatingStartMismatch { .. }
        | E::EmptyLoopVertexWithEmanating { .. }
        | E::LoneVertexWithIncidence { .. }
        | E::VertexOrbitOverrun { .. }
        | E::OrbitForeignMember { .. }
        | E::SplitVertexOrbit { .. }
        | E::OuterListedAsRing { .. }
        | E::BackPointerMismatch { .. }
        | E::OrphanEntity { .. }
        | E::MultiplyOwned { .. }
        | E::OrphanGeometry { .. }
        | E::Unmovable { .. }
        | E::SolidWithoutShells { .. }
        | E::ShellWithoutFaces { .. }
        | E::EdgeAcrossShells { .. }
        | E::MissingProvenance { .. }
        | E::LeakedProvenance { .. }
        | E::ScaffoldingEmptyLoop { .. }
        | E::ScaffoldingStrutVertex { .. }
        | E::ShellDisconnected { .. }
        | E::NoCarrierShared { .. }
        | E::LeakedNullFaceRecord { .. }
        | E::StaleNullFaceLoop { .. }
        | E::StaleNullFaceOwnership { .. }
        | E::NoCarrierAtRest { .. }
        | E::NullFaceAtRest { .. } => return None,
    };
    Some((x.min(y), x.max(y)))
}

/// **Every key of `finding` read back through `back`**, for each finding that
/// [`census_finding_solids`] places, and one entity's own. Any other is about
/// one body's own topology, and stands as it is.
pub(crate) fn read_back(finding: &mut ValidationError, back: &impl ReadBack) {
    use ValidationError as E;
    let edge = |e: &mut EdgeKey| *e = back.back_edge(*e);
    let face = |f: &mut FaceKey| *f = back.back_face(*f);
    let vertex = |v: &mut VertexKey| *v = back.back_vertex(*v);
    let solid = |s: &mut SolidKey| *s = back.back_solid(*s);
    let entity = |x: &mut EntityId| *x = back.back_entity(*x);
    match finding {
        E::InstanceInterference {
            outer,
            inner,
            witness,
        } => {
            solid(outer);
            solid(inner);
            vertex(witness);
        }
        E::SameSideInterference { a, b } => {
            face(a);
            face(b);
        }
        E::TouchInterference { a, b, .. } => {
            *a = back.back_cell(*a);
            *b = back.back_cell(*b);
        }
        E::CensusUndecidable { a, b, .. } | E::CensusEscalated { a, b, .. } => {
            entity(a);
            entity(b);
        }
        E::UnrecordedContact { contact, .. } => match contact {
            CensusContact::VertexVertex { a, b } => {
                vertex(a);
                vertex(b);
            }
            CensusContact::VertexOnFace { vertex: v, face: f } => {
                vertex(v);
                face(f);
            }
            CensusContact::VertexOnEdge { vertex: v, edge: e } => {
                vertex(v);
                edge(e);
            }
            CensusContact::EdgeFacePierce { edge: e, face: f }
            | CensusContact::EdgeFaceOverlap { edge: e, face: f } => {
                edge(e);
                face(f);
            }
            CensusContact::EdgeEdgeCross { a, b, .. } | CensusContact::EdgeEdgeOverlap { a, b } => {
                edge(a);
                edge(b);
            }
            CensusContact::FaceFaceTangent { finding }
            | CensusContact::ConformalPatch { finding } => {
                face(&mut finding.pair.a);
                face(&mut finding.pair.b);
            }
        },
        E::CoincidentWedgesOverlap { edges, .. } => edges.iter_mut().for_each(edge),
        E::CoincidentWedgesOverlapUndecided { edges, unread, .. } => {
            edges.iter_mut().chain(unread).for_each(edge);
        }
        E::FaceThroughEdgeWedge {
            edge: e, face: f, ..
        }
        | E::FaceThroughEdgeWedgeUndecided {
            edge: e, face: f, ..
        } => {
            edge(e);
            face(f);
        }
        E::BoundaryCrossesItself { solid: s, .. }
        | E::BoundaryCrossesItselfUndecided { solid: s, .. } => solid(s),
        E::ContactContradicted { record, .. } => {
            face(&mut record.a);
            face(&mut record.b);
        }
        E::CensusUnsupported { subject, .. } | E::CensusLaneUnsupported { subject } => {
            match subject {
                CensusSubject::Entity(x) => entity(x),
                CensusSubject::CellOfPair { cell, a, b } => {
                    entity(cell);
                    entity(a);
                    entity(b);
                }
                CensusSubject::FacePair(a, b) => {
                    face(a);
                    face(b);
                }
            }
        }
        _ => {}
    }
}
