//! Which recorded predicates are the Boolean's **crossing pipeline**: the
//! one question a "this verb runs no intersection machinery" row asks of
//! a `k_stats` bracket, answered in one place.
//!
//! A decision's type is the family of the module that decides it
//! (`[topo.homes]`, `crates/topo/README.md`), so the pipeline's are the
//! Boolean's own families and its containment walk's, the spiric sites
//! `geom` decides for it (`geom::SpiricSite`) and those of the curve ×
//! face doors it reads
//! (`geom_brep::curve_face::decided_by_curve_face`, so a door renamed or
//! moved there needs no edit here). A face's azimuth window, which the
//! Boolean's containment trim reads, is its stored lift's and decides
//! nothing; the chord join's island winding decides its run's lift
//! through the pcurve mint's own names (`pcurve_`), which every verb
//! that mints records and so mark no crossing.
//!
//! Did NOT absorb: `verbs_shell`'s `VALIDATOR_SHARED`, the decisions
//! the validator's containment walk shares with the pipeline, which one
//! suite subtracts and so keeps.

/// The families the Boolean and its containment walk decide whole.
const FAMILIES: &[fn(geom_core::Predicate) -> bool] = &[
    of::<geom::SpiricSite>,
    of::<topo::ContainRead>,
    of::<topo::RuledRegionRead>,
    of::<topo::SphereRegionRead>,
    of::<topo::TorusRegionRead>,
    of::<topo::SplineRegionRead>,
    of::<topo::SolidPointRead>,
    of::<topo::SeparatingRead>,
    of::<topo::ArcOrderRead>,
    of::<topo::CarrierTouchRead>,
    of::<topo::FaceReadingRead>,
    of::<topo::FactoredCrossingRead>,
    of::<topo::CrossingsApartRead>,
    of::<topo::FanRead>,
    of::<topo::FanNappeRead>,
    of::<topo::FanUnraisedRead>,
    of::<topo::FateRead>,
    of::<topo::InsertRead>,
    of::<topo::GermJoinRead>,
    of::<topo::GermJoinUnraisedRead>,
    of::<topo::NodeRead>,
    of::<topo::NodeUnraisedRead>,
    of::<topo::BooleanOpsRead>,
    of::<topo::InteriorCutRead>,
    of::<topo::OverlapRead>,
    of::<topo::PairTouchRead>,
    of::<topo::ReclassifyRead>,
    of::<topo::SlitRead>,
    of::<topo::StretchReadingRead>,
    of::<topo::VertexFaceRead>,
    of::<topo::VertexGlueRead>,
    of::<topo::VertexGlueUnraisedRead>,
    of::<topo::ZipRead>,
];

/// The Boolean's decisions in a family it shares with another door.
const SHARED: &[geom_core::Predicate] = &[
    topo::FaceNormalRead::OnChart.erased(),
    topo::FaceNormalRead::OnCone.erased(),
    topo::FaceNormalRead::OnSpline.erased(),
    topo::LoopWindingRead::RingRun.erased(),
    topo::WithinSectorRead::PartnerTilt.erased(),
    topo::WithinSectorRead::PartnerTiltStraddle.erased(),
    topo::WithinSectorRead::Within.erased(),
    topo::WithinSectorRead::WithinStraddle.erased(),
    topo::BoundSideRead::ChordSide.erased(),
    topo::BoundSideRead::SectorSideCurved.erased(),
    topo::ReduceRead::InPlaneCornerSide.erased(),
    topo::ReduceRead::SheetsPart.erased(),
    topo::ReduceRead::SheetsPartStraddle.erased(),
    topo::ReduceRead::SplineSheetOffCarrier.erased(),
    topo::ReduceRead::ConeRootNappe.erased(),
    topo::SectorUnaskedRead::DividerSection.erased(),
    topo::DeclaredSectorRead::BoundSideOfLocus.erased(),
    topo::SectorPairRead::Wall.erased(),
    topo::SectorPairRead::GermTiePlane.erased(),
    topo::SectorPairRead::RunsIntoBend.erased(),
    topo::SectorPairRead::CrescentAcross.erased(),
    topo::SectorPairRead::Crescent.erased(),
    topo::SectorPairRead::RunAhead.erased(),
    topo::SectorPairRead::CutOnRay.erased(),
    topo::SectorPairRead::DepartureSense.erased(),
    topo::SectorPairRead::FaceDeparture.erased(),
    topo::SectorPairRead::WallDeparture.erased(),
    topo::BooleanSiteRead::CornerSideSlackStraddle.erased(),
    topo::BooleanSiteRead::TangentLineRun.erased(),
];

/// Whether `predicate` is a decision of `D`.
fn of<D: geom_core::decision::Decision>(predicate: geom_core::Predicate) -> bool {
    D::of(predicate).is_some()
}

/// Whether `predicate` is one the crossing pipeline decides.
pub fn decided_by_crossing(predicate: geom_core::Predicate) -> bool {
    FAMILIES.iter().any(|decided| decided(predicate))
        || SHARED.contains(&predicate)
        || geom_brep::curve_face::decided_by_curve_face(predicate)
        // A crossing on a spline, re-read where it is stored: the
        // certificate decides it, on the pipeline's roots alone.
        || predicate == geom_brep::StoredRootRead::SplineFaceOn.erased()
        || predicate == geom_brep::StoredRootRead::SplineCompositeBracket.erased()
}
