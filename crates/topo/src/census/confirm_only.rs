//! The census's confirmation direction, run alone, and what each of
//! its answers on a recorded pair means to a gate.

use geom_core::Band;

use crate::body::Body;
use crate::boolean::ContactRecords;
use crate::validate::{CensusUnsupportedCause, StaleDeclaration, ValidationError};

/// **What the census answered on the records a gate was handed**
/// ([`confirm_only`]). A record with no finding here is confirmed.
#[derive(Debug, Default)]
pub(crate) struct Confirmation {
    /// The census read the pair and the record is not what it found, or
    /// it read it and could not decide: the gate refuses on these.
    pub(crate) refused: Vec<ValidationError>,
    /// The census has no lane that reads the pair: the record is held
    /// on its citation, and the body's bar is tier 3
    /// ([`crate::Bar::Tier3`]).
    pub(crate) no_lane: Vec<ValidationError>,
}

/// One finding of the confirmation direction, as a gate takes it.
enum Reading {
    /// No lane reads the pair.
    NoLane,
    /// Read, and not confirmed.
    NotConfirmed,
}

/// **The confirmation direction alone**: each of `contacts` read where
/// it lies ([`super::confirm_records`]), every finding one record's that
/// did not confirm, sorted by what the census did ([`Confirmation`]). A
/// deciding door's gate runs this over the records it is handed
/// (`[topology.tiers]`); it searches for no meeting, so it pays nothing
/// for the body's other cells.
///
/// **What it can still hand back as held, unconfirmed**
/// ([`Confirmation::no_lane`]): a record of a kind whose lane says no
/// reading speaks to it ([`crate::contact::ContactReach::NoLane`]) and
/// whose two cells [`decided_apart`] does not decide apart. Such a record may
/// be false, a caller's [`crate::Built::recording`] reaches this gate
/// with one, and nothing here reads what it cites: the end state is a
/// census lane for every kind a door records
/// (`work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`,
/// which names the test that holds one).
pub(crate) fn confirm_only<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    contacts: &ContactRecords,
    band: Band,
    region: Option<T::RegionLane>,
) -> Confirmation {
    let mut errors = Vec::new();
    if !contacts.is_empty() {
        let geo = super::snapshot(body);
        let beside = super::Declared::index(&geo, contacts);
        super::confirm_records(
            body,
            &geo,
            contacts,
            band,
            (
                region,
                super::Reading::Sides,
                super::Among::Records(&beside),
            ),
            &mut errors,
        );
    }
    let mut out = Confirmation::default();
    for finding in errors {
        match reading(&finding) {
            Reading::NoLane => out.no_lane.push(finding),
            Reading::NotConfirmed => out.refused.push(finding),
        }
    }
    // No record is held on its citation before its separation is read:
    // a lane that answers "this pair is not mine" has read no distance,
    // and two cells a definite distance apart do not touch whatever
    // their kind. The order is deliberate: a lane that reads the pair
    // says more than a separating axis does (a verdict, a margin), so
    // its answer stands where it gives one, and separation is read only
    // where a lane declined, and then of every record, so no gate with
    // no declined lane pays for a cover. The row that goes red if a
    // record were held without this read:
    // `sweep review_7124_delta_probes::red_no_record_between_bodies_that_touch_nowhere_is_held`.
    if !out.no_lane.is_empty() {
        out.refused.extend(
            contacts
                .rows()
                .iter()
                .filter_map(|row| decided_apart(body, row.record, band))
                .map(|declaration| ValidationError::StaleContactDeclaration { declaration }),
        );
    }
    out
}

/// **The pairs of cells a body's records state**, of the four kinds
/// tier 3 hands on.
pub(crate) struct RecordedPairs {
    pub(crate) vertex_vertex: Vec<(crate::VertexKey, crate::VertexKey)>,
    pub(crate) vertex_edge: Vec<(crate::VertexKey, crate::EdgeKey)>,
    pub(crate) edge_edge: Vec<(crate::EdgeKey, crate::EdgeKey)>,
    pub(crate) edge_face: Vec<(crate::EdgeKey, crate::FaceKey)>,
}

impl RecordedPairs {
    /// Whether a record states the two cells of `contact`.
    fn states(&self, contact: &super::CensusContact) -> bool {
        use super::CensusContact as C;
        match *contact {
            C::VertexVertex { a, b } => self
                .vertex_vertex
                .iter()
                .any(|&pair| pair == (a, b) || pair == (b, a)),
            C::VertexOnEdge { vertex, edge } => self.vertex_edge.contains(&(vertex, edge)),
            C::EdgeEdgeCross { a, b, .. } | C::EdgeEdgeOverlap { a, b } => self
                .edge_edge
                .iter()
                .any(|&(x, y)| super::ordered(x, y) == super::ordered(a, b)),
            C::EdgeFaceOverlap { edge, face } => self.edge_face.contains(&(edge, face)),
            C::VertexOnFace { .. }
            | C::EdgeFacePierce { .. }
            | C::FaceFaceTangent { .. }
            | C::ConformalPatch { .. } => unreachable!("tier 3 hands on no {contact:?}"),
        }
    }
}

/// **The meetings tier 3 handed on that no record backs**
/// (`[topology.tiers]` item 3), as the census names a meeting it finds
/// unrecorded:
/// each ([`crate::rest_facts::SelfTouch`]) that no record of its two
/// cells backs: an overlap's an edge–edge one, an edge's along a face an
/// edge–face one.
///
/// Shared bounds back nothing: two edges between the same two point keys
/// are owed their record. A pair a record backs is the confirmation's
/// ([`confirm_only`]), which reads a coincidence's sides.
pub(crate) fn unbacked(
    handed: crate::rest_facts::Coincidences,
    recorded: &RecordedPairs,
) -> Vec<ValidationError> {
    handed
        .into_touches()
        .into_iter()
        .filter(|touch| !recorded.states(&touch.contact))
        .map(|touch| ValidationError::UnrecordedContact {
            contact: touch.contact,
            witness: touch.witness,
            margin: None,
        })
        .collect()
}

/// **A recorded pair whose cells are decided apart**, as the stale
/// record it is: the narrow phase the Boolean's sweep reads behind a
/// box overlap ([`crate::separating::apart`]) over the record's two
/// cells: a face, an edge, and a vertex as the ball of no radius about
/// its point. Their covers separate, past the band, along the axis between
/// their anchors, a world axis, or a planar cell's normal. It reads in
/// the granting direction: a cell with no cover, or one the body does
/// not hold, grants nothing, so its record is not apart by this
/// reading, and the lanes say what is wrong with it.
///
/// It decides apart only what a separating direction among those
/// decides: two cells that touch nowhere and that none of them
/// separates (a sphere's face in the notch of an L-shaped face) are not
/// apart here
/// (`work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`).
pub(crate) fn decided_apart<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    record: crate::Contact,
    band: Band,
) -> Option<StaleDeclaration> {
    use crate::separating::Item;
    let item = |cell| match cell {
        crate::Cell::Vertex(v) => body.get_vertex(v).map(|vertex| Item::Ball {
            center: body.point_of(v, vertex),
            radius: T::zero(),
        }),
        crate::Cell::Edge(e) => body.get_edge(e).map(|_| Item::Edge(e)),
        crate::Cell::Face(f) => body.get_face(f).map(|_| Item::Face(f)),
    };
    let [x, y] = record.cells();
    let (x, y) = (item(x)?, item(y)?);
    let faces = [x, y].into_iter().filter_map(|item| match item {
        Item::Face(f) => Some((body, f)),
        _ => None,
    });
    let mut axes = crate::separating::face_axes(faces, band);
    axes.extend(crate::separating::world_axes());
    crate::separating::apart((body, x), (body, y), &axes, 0.0, band).then(|| record.kind().stale())
}

/// **How a gate takes one finding of the confirmation direction.** The
/// findings and the lane causes are matched whole, with no arm for
/// "any other": a finding or a cause added to one of them is placed
/// here by whoever adds it.
fn reading(finding: &ValidationError) -> Reading {
    use crate::chart_region::ChartRegionError as Region;
    use crate::contact::{ContactReach, ContactRefusal};
    match finding {
        ValidationError::CensusUnsupported { cause, .. } => match cause {
            // Nothing the kernel has speaks to the pair: its kinds are
            // outside every lane's set and nothing was measured, as the
            // site that raised it states ([`ContactReach::NoLane`]: two
            // carriers outside the tangent locus, its coaxial circle and
            // the point lanes, a kind outside the rest inventory, a pair
            // outside the jet certificate's lane, an edge lying on a
            // face's carrier not read outside the face (a curve touch), a
            // face whose trim the containment door has no reading for, an
            // edge and a face the curve × face reading has no arm for).
            // Each lane is owed by
            // `work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`.
            CensusUnsupportedCause::ContactLane(ContactRefusal::NotCertifiable {
                reach: ContactReach::NoLane,
                ..
            }) => Reading::NoLane,
            // A reading ran, or was handed what it could not read, and
            // did not decide ([`ContactReach::Unread`]: a face with no extent
            // or no surface, a span bound the schedule did not reach, a
            // meter that refused, an edge through a cone's apex).
            CensusUnsupportedCause::ContactLane(ContactRefusal::NotCertifiable {
                reach: ContactReach::Unread,
                ..
            }) => Reading::NotConfirmed,
            // In the band: the certifier looked and could not decide.
            CensusUnsupportedCause::ContactLane(ContactRefusal::Escalated { .. }) => {
                Reading::NotConfirmed
            }
            CensusUnsupportedCause::ChartRegion(region) => match region {
                // The boundaries touch, so the overlap is undecidable
                // at this ε either way: looked, and could not decide.
                Region::TouchingBoundary
                // In the band, or every ray grazed: looked, undecided.
                | Region::Escalated(_)
                | Region::RayExhausted
                // The carriers disagree by more than the pair absorbs:
                // read, and not one contact.
                | Region::CarrierTilt
                // The body's own state is wrong: a kernel defect.
                | Region::Corrupt
                // A face inside-out: a kernel defect, which check 6 refuses.
                | Region::SenseInverted { .. }
                // A face with no surface yet: a body mid-construction,
                // which tier 3 has refused before any record is read.
                | Region::PendingFace { .. }
                // The region door's limits on a shape or a size: none is
                // classed as a missing lane, so each refuses. A true
                // record reaches two of them, `LoopWinds` (a pad on a
                // wall with no seam) and `SeamBranch` (a pad on a
                // notched donut), in `sweep`'s
                // `a_loop_round_its_wall_bounds_no_chart_region`.
                | Region::ChartDivergence { .. }
                | Region::NonPlanarTrim { .. }
                | Region::TrimOffFace { .. }
                | Region::MissingCache { .. }
                | Region::ArmUnbounded { .. }
                | Region::KindUnbuilt { .. }
                | Region::SeamBranch { .. }
                | Region::LoopWinds { .. }
                | Region::RestOfSurface { .. }
                | Region::PeriodFold
                | Region::DegenerateLoop { .. }
                // A face with no outline is a skeleton, not a body at
                // rest: nothing a record can stand on.
                | Region::NoOutline(_)
                | Region::ShortLoop { .. }
                | Region::WitnessSegmentCapExceeded { .. }
                | Region::WitnessCellCapExceeded { .. }
                | Region::EdgeScale
                | Region::FaceUncovered(_) => Reading::NotConfirmed,
            },
            // A curved edge, a meeting, a face's bound or a containment
            // the census could not read. As the region door's limits
            // above: unreached by a recorded pair, refused until shown.
            CensusUnsupportedCause::CurvedEdge(_)
            | CensusUnsupportedCause::Meeting(_)
            | CensusUnsupportedCause::FaceUnboundable
            | CensusUnsupportedCause::Containment(_) => Reading::NotConfirmed,
        },
        // What the confirmation says of a record it read: no touch
        // behind it, a different contact than recorded, in the band, or
        // undecided; of an edge–edge overlap it confirmed, two wedges
        // that overlap or do not read; of a line edge it confirmed in a
        // face, an end no record bounds, or an edge's wedge the face's
        // material overlaps or does not read against.
        ValidationError::StaleContactDeclaration { .. }
        | ValidationError::CoincidentWedgesOverlap { .. }
        | ValidationError::CoincidentWedgesOverlapUndecided { .. }
        | ValidationError::UnrecordedContact { .. }
        | ValidationError::FaceThroughEdgeWedge { .. }
        | ValidationError::TouchInterference { .. }
        | ValidationError::FaceThroughEdgeWedgeUndecided { .. }
        | ValidationError::ContactContradicted { .. }
        | ValidationError::CensusEscalated { .. }
        | ValidationError::CensusUndecidable { .. }
        | ValidationError::CensusLaneUnsupported { .. }
        | ValidationError::MaterialOnBothSides { .. }
        | ValidationError::CuspEdgesMissing { .. } => Reading::NotConfirmed,
        // No finding of the confirmation direction today: each is a
        // defect of the body, which tier 3 refuses before a record is
        // read. Named, so that a variant added to the enum is placed
        // here by whoever adds it; none is a lane's "not mine", so
        // each refuses.
        ValidationError::OutsideSessionBox { .. }
        | ValidationError::PastRoundingReach { .. }
        | ValidationError::SessionBoxUnshown { .. }
        | ValidationError::SessionBoxUncovered { .. }
        | ValidationError::Band { .. }
        | ValidationError::DanglingDescription { .. }
        | ValidationError::UncertifiableSurface { .. }
        | ValidationError::PoisonedSurfaceDescription { .. }
        | ValidationError::ApproxCertification { .. }
        | ValidationError::ScrewCertification { .. }
        | ValidationError::ApproxLaneUnsupported { .. }
        | ValidationError::SheetApexReached { .. }
        | ValidationError::PoisonedSurfaceDatum { .. }
        | ValidationError::PoisonedCurveDatum { .. }
        | ValidationError::CreasedSurface { .. }
        | ValidationError::CreasedCurve { .. }
        | ValidationError::EdgeCertification { .. }
        | ValidationError::DescriptionNotAdjacent { .. }
        | ValidationError::PlanarFaceResidual { .. }
        | ValidationError::PlanarFaceEscalated { .. }
        | ValidationError::PlanarBoundaryResidual { .. }
        | ValidationError::PlanarBoundaryEscalated { .. }
        | ValidationError::SliverDihedral { .. }
        | ValidationError::TransverseNotIntrinsic { .. }
        | ValidationError::MixedDihedral { .. }
        | ValidationError::ScaffoldAtRest { .. }
        | ValidationError::JoinableVertexAtRest { .. }
        | ValidationError::JoinUndecidedAtRest { .. }
        | ValidationError::MergeableFacesAtRest { .. }
        | ValidationError::MergeUndecidedAtRest { .. }
        | ValidationError::TangentNotIntrinsic { .. }
        | ValidationError::LaminaWedge { .. }
        | ValidationError::NoDihedralArm { .. }
        | ValidationError::LoopRoleInverted { .. }
        | ValidationError::LoopTurnUndecided { .. }
        | ValidationError::LoopTurnUncertified { .. }
        | ValidationError::LoopEnclosesNothing { .. }
        | ValidationError::CurvedSenseInverted { .. }
        | ValidationError::CurvedSideUnread { .. }
        | ValidationError::SeamRegionOvercovered { .. }
        | ValidationError::SeamRegionCoverUnresolved { .. }
        | ValidationError::TorusFaceOutsideItsLoops { .. }
        | ValidationError::ChartSingularityNotAVertex { .. }
        | ValidationError::ChartSingularityUndecided { .. }
        | ValidationError::WrapTipOffChartSingularity { .. }
        | ValidationError::WrapTipWithoutChartSingularity { .. }
        | ValidationError::WrapTipUndecided { .. }
        | ValidationError::NegativeVolume { .. }
        | ValidationError::SliverInsideOut { .. }
        | ValidationError::VolumeUncomputable { .. }
        | ValidationError::VolumeSignUnresolved { .. }
        | ValidationError::OrientationUndecided { .. }
        | ValidationError::Pcurve { .. }
        | ValidationError::RingMeetsOuter { .. }
        | ValidationError::RingContactEscalated { .. }
        | ValidationError::RingContactUnread { .. }
        | ValidationError::RingOutsideOuter { .. }
        | ValidationError::RingNestingUndecided { .. }
        | ValidationError::CycleOffFaceSide { .. }
        | ValidationError::CycleSideUndecided { .. }
        | ValidationError::FaceRegionUnbuilt { .. }
        | ValidationError::RingWoundWithFace { .. }
        | ValidationError::LoopsNotShownApart { .. }
        | ValidationError::LoopPlaceUnread { .. }
        | ValidationError::EssentialCyclesUnpaired { .. }
        | ValidationError::RingMeetsRing { .. }
        | ValidationError::RingPairContactEscalated { .. }
        | ValidationError::RingPairContactUnread { .. }
        | ValidationError::RingInsideRing { .. }
        | ValidationError::RingPairNestingUndecided { .. }
        | ValidationError::PinchCornerCrossed { .. }
        | ValidationError::PinchCornerEscalated { .. }
        | ValidationError::LoopCrossesItself { .. }
        | ValidationError::LoopSelfMeetingUndecided { .. }
        | ValidationError::TiedVertexUnread { .. }
        | ValidationError::EdgeAlongFaceUnread { .. }
        | ValidationError::ShellWinding { .. }
        | ValidationError::SolidOuterShells { .. }
        | ValidationError::ShellRoleUndecided { .. }
        | ValidationError::BoundaryCrossesItself { .. }
        | ValidationError::BoundaryCrossesItselfUndecided { .. }
        | ValidationError::BoundaryMeetsItself { .. }
        | ValidationError::EmbeddingUncertified { .. }
        | ValidationError::SelfContactUnread { .. }
        | ValidationError::ArcEndOffCorner { .. }
        | ValidationError::InstanceInterference { .. }
        | ValidationError::SameSideInterference { .. }
        | ValidationError::DanglingTopology { .. }
        | ValidationError::DanglingGeometry { .. }
        | ValidationError::NextPrevMismatch { .. }
        | ValidationError::LoopCycleOverrun { .. }
        | ValidationError::ParentLoopMismatch { .. }
        | ValidationError::UnreachableHalfEdge { .. }
        | ValidationError::EdgeHalvesIdentical { .. }
        | ValidationError::EdgeSlotBackpointerMismatch { .. }
        | ValidationError::HalfEdgeUnclaimed { .. }
        | ValidationError::HalfEdgeMultiplyClaimed { .. }
        | ValidationError::EdgeNotAntiparallel { .. }
        | ValidationError::EmanatingStartMismatch { .. }
        | ValidationError::EmptyLoopVertexWithEmanating { .. }
        | ValidationError::LoneVertexWithIncidence { .. }
        | ValidationError::VertexOrbitOverrun { .. }
        | ValidationError::OrbitForeignMember { .. }
        | ValidationError::SplitVertexOrbit { .. }
        | ValidationError::OuterListedAsRing { .. }
        | ValidationError::BackPointerMismatch { .. }
        | ValidationError::OrphanEntity { .. }
        | ValidationError::MultiplyOwned { .. }
        | ValidationError::OrphanGeometry { .. }
        | ValidationError::Unmovable { .. }
        | ValidationError::SolidWithoutShells { .. }
        | ValidationError::ShellWithoutFaces { .. }
        | ValidationError::EdgeAcrossShells { .. }
        | ValidationError::MissingProvenance { .. }
        | ValidationError::LeakedProvenance { .. }
        | ValidationError::ScaffoldingEmptyLoop { .. }
        | ValidationError::ScaffoldingStrutVertex { .. }
        | ValidationError::ShellDisconnected { .. }
        | ValidationError::NoCarrierShared { .. }
        | ValidationError::LeakedNullFaceRecord { .. }
        | ValidationError::StaleNullFaceLoop { .. }
        | ValidationError::StaleNullFaceOwnership { .. }
        | ValidationError::NoCarrierAtRest { .. }
        | ValidationError::NullFaceAtRest { .. } => Reading::NotConfirmed,
    }
}

#[cfg(test)]
mod tests {
    use super::{Reading, RecordedPairs, reading, unbacked};
    use crate::contact::{ContactReach, ContactRefusal};
    use crate::validate::{CensusSubject, CensusUnsupportedCause, ValidationError};

    fn declined(reach: ContactReach) -> ValidationError {
        ValidationError::CensusUnsupported {
            subject: CensusSubject::Entity(crate::EntityId::Face(crate::FaceKey::default())),
            cause: CensusUnsupportedCause::ContactLane(ContactRefusal::NotCertifiable {
                what: "a cause",
                reach,
            }),
        }
    }

    /// **An edge tier 3 found on a face is owed that edge's record on that
    /// face** ([`unbacked`]): with none it is an unrecorded contact, naming
    /// the two; a record of another edge on the face, or of the edge on
    /// another face, is not its record; its own is. Red where the hand-over
    /// reads such a meeting as recorded, whatever the records are, or never.
    #[test]
    fn an_edge_on_a_face_is_owed_its_own_record() {
        use crate::{CensusContact, EdgeKey, FaceKey};
        let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
        let (edge, face) = (EdgeKey::from(key(1)), FaceKey::from(key(2)));
        let (another_edge, another_face) = (EdgeKey::from(key(3)), FaceKey::from(key(4)));
        let contact = CensusContact::EdgeFaceOverlap { edge, face };
        let owed = |edge_face: Vec<(EdgeKey, FaceKey)>| {
            let mut handed = crate::rest_facts::Coincidences::default();
            handed.hand_on(crate::rest_facts::SelfTouch {
                contact,
                witness: "here".to_owned(),
            });
            unbacked(
                handed,
                &RecordedPairs {
                    vertex_vertex: Vec::new(),
                    vertex_edge: Vec::new(),
                    edge_edge: Vec::new(),
                    edge_face,
                },
            )
        };
        for others in [vec![], vec![(another_edge, face), (edge, another_face)]] {
            let found = owed(others.clone());
            assert!(
                matches!(
                    found.as_slice(),
                    [ValidationError::UnrecordedContact { contact: c, .. }] if *c == contact
                ),
                "recorded {others:?}: {found:?}"
            );
        }
        assert_eq!(owed(vec![(another_edge, face), (edge, face)]), vec![]);
    }

    /// A lane's refusal is "no lane" only where the site that raised it
    /// says nothing was read. A reading that ran and did not decide
    /// refuses: held, it would be a record the census looked at and
    /// could not confirm.
    #[test]
    fn only_a_cause_that_read_nothing_is_no_lane() {
        assert!(matches!(
            reading(&declined(ContactReach::NoLane)),
            Reading::NoLane
        ));
        assert!(matches!(
            reading(&declined(ContactReach::Unread)),
            Reading::NotConfirmed
        ));
    }

    /// **A record on a pair the drift gate stops refuses at a gate.**
    /// The finding is built by hand, as the census raises it from the
    /// certifier's refusal (its clause and its reach): no door mints a
    /// record on such a pair, since the Boolean refuses to decide one
    /// (`TangencyUnsupported`). The drift gate is raised after the
    /// sample loop and both witnesses were read, so it is a reading
    /// that ran, like the bounds the schedule did not reach; only the
    /// lane's own boundary and a scalar with no lane read nothing. Red
    /// where the drift gate is classed as no lane: a gate would hold
    /// the record on its citation.
    #[test]
    fn a_record_on_a_pair_the_drift_gate_stops_refuses() {
        use crate::contact::Uncertified;
        let raised = |why: Uncertified| ValidationError::CensusUnsupported {
            subject: CensusSubject::Entity(crate::EntityId::Face(crate::FaceKey::default())),
            cause: CensusUnsupportedCause::ContactLane(ContactRefusal::NotCertifiable {
                what: why.what(),
                reach: why.reach(),
            }),
        };
        for why in [
            Uncertified::DriftUnargued(geom::SurfaceKind::Torus),
            Uncertified::DriftUnargued(geom::SurfaceKind::Cone),
            Uncertified::SagUnreached,
            Uncertified::WitnessUnbounded,
        ] {
            assert!(
                matches!(reading(&raised(why)), Reading::NotConfirmed),
                "{why:?} is a reading that ran and did not decide"
            );
        }
        for why in [
            Uncertified::OutsideLane,
            Uncertified::NoSpanBounds,
            Uncertified::NoLane,
        ] {
            assert!(
                matches!(reading(&raised(why)), Reading::NoLane),
                "{why:?} reads nothing"
            );
        }
    }
}
