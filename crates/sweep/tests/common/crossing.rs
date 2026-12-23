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
const FAMILIES: &[fn(&str) -> bool] = &[
    of::<geom::SpiricSite>,
    of::<topo::ContainRead>,
    of::<topo::RuledRegionRead>,
    of::<topo::SphereRegionRead>,
    of::<topo::TorusRegionRead>,
    of::<topo::SplineRegionRead>,
    of::<topo::SolidPointRead>,
    of::<topo::RoundWrapRead>,
    of::<topo::SeparatingRead>,
    of::<topo::ArcOrderRead>,
    of::<topo::CarrierTouchRead>,
    of::<topo::FaceReadingRead>,
    of::<topo::FactoredCrossingRead>,
    of::<topo::FanRead>,
    of::<topo::FateRead>,
    of::<topo::InsertRead>,
    of::<topo::GermJoinRead>,
    of::<topo::NodeRead>,
    of::<topo::BooleanOpsRead>,
    of::<topo::InteriorCutRead>,
    of::<topo::OverlapRead>,
    of::<topo::PairTouchRead>,
    of::<topo::ReclassifyRead>,
    of::<topo::SlitRead>,
    of::<topo::StretchReadingRead>,
    of::<topo::VertexGlueRead>,
    of::<topo::ZipRead>,
];

/// The Boolean's decisions in a family it shares with another door.
const SHARED: &[&str] = &[
    topo::FaceNormalRead::OnChart.key(),
    topo::FaceNormalRead::OnCone.key(),
    topo::FaceNormalRead::OnSpline.key(),
    topo::LoopWindingRead::RingRun.key(),
    topo::ApexSectorRead::PartnerTilt.key(),
    topo::ApexSectorRead::PartnerTiltStraddle.key(),
    topo::ApexSectorRead::Within.key(),
    topo::ApexSectorRead::WithinStraddle.key(),
    topo::BoundSideRead::ChordSide.key(),
    topo::BoundSideRead::SectorSideCurved.key(),
    topo::ReduceRead::VertexFaceSide.key(),
    topo::ReduceRead::InPlaneCornerSide.key(),
    topo::ReduceRead::SheetsPart.key(),
    topo::ReduceRead::SheetsPartStraddle.key(),
    topo::ReduceRead::SplineSheetOffCarrier.key(),
    topo::ReduceRead::ConeRootNappe.key(),
    topo::SectorPairRead::DividerSection.key(),
    topo::SectorPairRead::BoundSideOfLocus.key(),
    topo::SectorPairRead::Wall.key(),
    topo::SectorPairRead::GermTiePlane.key(),
    topo::SectorPairRead::RunsIntoBend.key(),
    topo::SectorPairRead::CrescentAcross.key(),
    topo::SectorPairRead::Crescent.key(),
    topo::SectorPairRead::RunAhead.key(),
    topo::SectorPairRead::CutOnRay.key(),
    topo::SectorPairRead::DepartureSense.key(),
    topo::BooleanSiteRead::CornerSideSlackStraddle.key(),
    topo::BooleanSiteRead::TangentLineRun.key(),
];

/// Whether `predicate` is a decision of `D`.
fn of<D: geom_core::decision::Decision>(predicate: &str) -> bool {
    D::of_key(predicate).is_some()
}

/// Whether `predicate` is one the crossing pipeline decides.
pub fn decided_by_crossing(predicate: &str) -> bool {
    FAMILIES.iter().any(|decided| decided(predicate))
        || SHARED.contains(&predicate)
        || geom_brep::curve_face::decided_by_curve_face(predicate)
        // A crossing on a spline, re-read where it is stored: the
        // certificate decides it, on the pipeline's roots alone.
        || predicate == geom_brep::StoredRootRead::SplineFaceOn.key()
        || predicate == geom_brep::StoredRootRead::SplineCompositeBracket.key()
}
