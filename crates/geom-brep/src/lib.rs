//! The B-rep geometry layer: D2's intensional edge descriptions,
//! certified carrier caches, and the dihedral classification predicate
//! (M2 PR 3).
//!
//! This crate sits between the evaluators (`geom`) and the arena
//! store (`topo`): it defines **what an
//! edge's geometry is** ([`EdgeDescription`] — a description, never a bare
//! curve), **how a concrete cache earns its place** ([`EdgeCurve`] —
//! certification against the description, D4 ¶2; an uncertified carrier
//! is unrepresentable), and the two geometric classifiers M2's
//! constructions and tier-3 validation stand on, and the plane mint
//! test fixtures build their bodies with:
//!
//! - [`classify_dihedral`] — the material wedge-angle predicate's first
//!   arrival: transverse / smooth / sliver-escalation, via
//!   implicit-form gradients (never chart normals) and D4 ¶1's
//!   displacement-through-lever-arm margins.
//! - `newell_plane` (behind `test-support`) — certified planes from
//!   loop vertex data, translate-to-origin by default.
//!
//! [`ssi`] is M5 PR 7's addition: rung 3 of the C1 ladder — surface
//! intersection by march-then-certify, with the full three-limb C2
//! certificate and the in-op exhaustiveness subdivision that makes
//! "every branch found" a theorem or a typed refusal.
//!
//! [`offset_surface`] is the analytic offset mint: the analytic kinds
//! close under normal offset by struct-update on public fields, with
//! the door-owned degeneracy refusals (the realized-radius floor, the
//! torus ring convention) decided before any mint — see [`offset`].
//!
//! [`offset_fit`] is the approximating half that [`offset`]'s NURBS
//! arm refuses into: the Book's §9.4 grid interpolation plus a
//! refine-until-certified loop, and the two-limb certificate of
//! `sup ‖S_fit − (S + d·n)‖`. It stands on two meters
//! ([`offset_meters`]) — a certified LOWER bound on `‖S_u × S_v‖`
//! (the tree's first inf-side surface bound; the offset is undefined
//! where the normal degenerates) and the collapse headroom `|d|`
//! against the patch's certified curvature reach — both read off
//! [`patch_bound`]'s per-cell control-hull enclosures, which are also
//! what `mesh`'s tessellation deviation certificate consumes.
//!
//! The geometry-arena key types ([`PointKey`], [`CurveKey`],
//! [`SurfaceKey`]) are defined here (descriptions reference surfaces by
//! arena key) and re-exported by `topo` for its `Body<T>` arenas —
//! see [`keys`] for the layering rationale and Q1's lineage scoping.
//!
//! # Discipline (inherited, uniform)
//!
//! Everything is generic over [`geom_core::Real`] with decisions only
//! through [`geom_core::Decide`]'s trilean door (named predicates, D4
//! ¶3 escalation); evaluation is comparison-free and total (poison in,
//! poison out); sampling is
//! deterministic by fixed schedule (D9). Instantiates at `f64`,
//! `Dual<f64>`, `Interval`, and `Dual<Interval>`.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
/// Review probe switch (PR 12113 review, never merged): bit 1 hands plane ×
/// cylinder the operation's region again, bit 2 lists no twin, bit 4 reads
/// one copy of a touch's arc.
pub static REVIEW_12113_MUTANT: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);
/// The review probe switch as the kernel reads it: the static's bits, and
/// those of the environment's `R12113_KMASK` (bit 8 hands plane × elliptic
/// cylinder alone the operation's region, bit 16 plane × round cylinder alone).
#[must_use]
pub fn review_12113_mask() -> u8 {
    static ENV: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    REVIEW_12113_MUTANT.load(core::sync::atomic::Ordering::Relaxed)
        | *ENV.get_or_init(|| {
            std::env::var("R12113_KMASK")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0)
        })
}
#[cfg(test)]
mod admission_family_rows;
mod aperture;
pub mod boundary_move;
pub mod carrier_eq;
mod carrier_image;
pub use carrier_image::{AMBIGUOUS_BRANCH_ENDING, WallImageStop};
mod carrier_net;
pub mod carrier_pose;
pub mod carrier_resolution;
pub mod certify;
pub(crate) mod chart_cover;
pub mod chart_image;
pub mod chart_singularity;
mod circle_distance;
pub mod coaxial_cones;
pub mod conic_bend;
pub(crate) mod conic_distance;
pub mod contact;
pub mod curvature_arm;
pub mod curve_face;
pub mod curve_pair;
pub mod described_contact;
pub mod description;
pub mod dihedral;
pub mod dihedral_side;
mod distance_form;
mod door_margin;
pub mod edge_crossing;
pub mod edge_nurbs;
pub mod edge_wedge;
pub mod elliptic_wall;
pub mod enters;
#[cfg(test)]
mod exact_dyadic;
#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "`test-support` reads the oracle's residual sign alone"
    )
)]
mod exact_q;
pub mod extent;
pub mod fitted_lane;
pub mod reach;
pub mod stopped_foot;

/// The seal of the lane traits (`NurbsLaneOf`, `SplineFootOf`,
/// `FittedLaneOf`, `OffsetFitLaneOf`, `SsiLaneOf`): each is implemented
/// by its lane and by [`geom_core::NoLane`], and by nothing else; and
/// of the per-scalar trait ([`ValueLanes`]), implemented by the
/// kernel's scalars and by nothing else.
mod lane_seal {
    pub trait Sealed {}
    impl Sealed for geom_core::NoLane {}
    impl Sealed for f64 {}
    impl Sealed for geom_core::Interval {}
    #[cfg(feature = "probe")]
    impl Sealed for geom_core::Probe {}
    impl<T: geom_core::Real> Sealed for geom_core::Sym<T> {}
    impl<T, D> Sealed for geom_core::Dual<T, D> {}
    impl<T: geom_core::Certifies> Sealed for crate::NurbsLane<T> {}
    impl<T: geom_core::Certifies> Sealed for crate::SplineFoot<T> {}
    impl<T: geom_core::Certifies> Sealed for crate::FittedLane<T> {}
    impl<T: geom_core::Certifies> Sealed for crate::OffsetFitLane<T> {}
    impl<T: geom_core::Certifies> Sealed for crate::SsiLane<T> {}
}
pub mod blend_fit;
pub mod face_sense;
#[cfg(test)]
mod grid_offsets;
pub mod growth;
pub mod half_angle;
pub(crate) mod harmonic;
pub mod implicit;
pub mod intersect;
pub mod keys;
mod krawczyk;
pub mod locus;
pub mod locus_certificate;
pub mod mapped;
pub(crate) mod memo;
#[cfg(any(test, feature = "test-support"))]
pub mod newell;
pub mod nurbs_iso;
pub mod off_by;
pub mod offset;
pub mod offset_fit;
pub mod offset_fit_lane;
pub mod offset_meters;
pub mod one_net;
pub mod order;
pub mod outline_apart;
pub mod pair_section;
pub mod patch_bound;
pub mod patch_carrier;
pub mod pcurve;
pub mod pcurve_cache;
pub(crate) mod piece;
pub mod plane_eq;
pub mod plane_gap;
pub mod polygon_orientation;
pub mod props;
pub mod quartic;
pub mod recorded;
pub mod recourse;
pub mod roots;
pub mod row_contact;
pub mod rows;
pub(crate) mod screw_contact;
pub mod screw_stand;
pub mod section_circle;
pub mod sector_shape;
pub mod session_box;
pub(crate) mod shape_operator;
pub mod shared_curves;
pub mod shared_ruling;
pub mod shared_run;
mod shares;
pub mod span_height;
pub mod ssi;
pub mod stated_curve;
pub mod tangent;
pub mod variety;
pub mod wall_touch;
#[cfg(test)]
mod wide_weight_rows;
pub mod within_band;

pub use blend_fit::{
    BlendCertError, BlendDescriptionError, BlendFitError, BlendLimb, SpineStretch, StretchEnd,
};
pub use carrier_eq::CarrierEqRead;
pub use carrier_eq::{
    CarrierDesc, CarrierEqError, CarrierRelation, CarrierVerdict, CoincidenceMeasure,
    ConsumedExtent, CylinderPairData, carrier_eq,
};
pub use carrier_image::WallFoot;
pub use carrier_net::{CarrierEnclosureRefusal, spiric_taylor_over};
pub use carrier_pose::PoseRead;
pub use carrier_pose::{
    CarrierPose, CarrierPoseRefusal, Directions, Nest, PlanePair, PlaneRound, Posed, RoundPair,
    carrier_pose, directions_parallel,
};
pub use certify::{
    ArmCells, ArmReader, BendReader, CERT_SAMPLES, CertCheck, Certificate, CertifyError,
    DraftedIntersection, EdgeCurve, EdgeCurveSpec, ForwardReading, IntersectionDraft, Kept,
    NurbsLane, NurbsLaneOf, RowRefusal, SideCurve, SpanTurn, SplineFoot, SplineFootAt,
    SplineFootOf, StatedImage, StatedSpan, StraightEdge, WindingReading, WindowReader,
    certify_side_row, chart_side_curve, is_side_row, line_through, reading_of, sample_param,
    schedule_param, side_row,
};
pub use certify::{CertifyRead, IntervalSpan, SharedRowRead, StoredRootRead};
pub use chart_cover::repeated::{ChartOver, chart_over};
pub use chart_cover::{
    MEASURED_PARTS, by_lap, copy_beside, eval_at_in_cover, eval_in_cover, lap_of, placed_on_net,
};
pub use chart_singularity::ChartSingularityRead;
pub use coaxial_cones::CoaxialConesRead;
pub use conic_bend::ConicBendRead;
pub use conic_bend::{BendBounds, ConicBend, ConicDeparture, conic_bend_side, curvature_vector};
pub use conic_distance::ConicDistanceRead;
pub use contact::{ContactRead, EdgeOnRow};
pub use curvature_arm::{
    chart_curvature_arm, circle_curvature_arm, curvature_lever_arm, parallel_curvature_arm,
    uniform_curvature_arm, within_carrier_bend,
};
pub use curve_face::{
    CircleTorusRead, CompositeRead, ConicQuadricRead, CrossRead, EdgeFacePose, EllipseTorusRead,
    EndRootRead, EndRunRead, LiftRead, LinePatchRead, LineQuadricRead, SpiricOvalRead,
    SplineFaceRead, StretchRead, WallRead, WindowRead,
};
pub use curve_pair::{
    EdgePairPose, MeetRead, OnSurfaceRead, PairWalkRead, PairWindowRead, PolishRead, SpanRead,
};
pub use described_contact::DescribedContact;
pub use description::RowChannel;
pub use description::{
    BandRow, BlendFoot, ChartCurve, CurveSelector, EdgeAuthority, EdgeDescription,
    EdgeDescriptionSpec, SharedRow, Structural, authority_of,
};
pub use dihedral::WedgeRead;
pub use dihedral::{
    AlignmentReading, AlignmentUnread, Convexity, Corner, DIHEDRAL_ARM, DIHEDRAL_ARM_CLAUSE,
    DIHEDRAL_ARM_NOUN, DIHEDRAL_WEDGE_ROWS, Dihedral, DihedralClass, GradientAlignment,
    MATERIAL_PAIRING, MATERIAL_PAIRING_CLAUSE, MaterialPairing, MixedStations,
    MustCarryDescription, MustCarryEscalation, MustCarryRefusal, MustCarryRung, MustCarryVerdict,
    PairRefusal, RestLocus, SeamEscalation, SeamFace, SecondOrder, SmoothJoin, SpanCap, Station,
    Tangency, WedgeEnd, WedgeEscalation, WedgeRung, classify_dihedral, classify_dihedral_reported,
    classify_seam, folded_lever, folded_lever_arm, gradient_alignment, must_carry_description,
    must_carry_over_edge, must_carry_reads, reask_chart, reask_pair, rest_locus,
    tangent_second_order,
};
pub use dihedral_side::{
    ChartPointRefusal, CreaseReading, EdgeHalf, EdgeWalk, FaceSide, SideEscalation, SideFace,
    SideRole, chart_normal_at, chart_normal_beside, chart_point_normal, chart_point_normal_at,
    dihedral_side, interior_crease_at, one_smooth_line, regular_jet,
};
pub use dihedral_side::{SideRead, WedgeChartRead};
pub use edge_nurbs::NurbsTransversality;
pub use edge_nurbs::{
    AnalyticRung3Refusal, ArcRimRefusal, BoundStop, CARRIER_DOMAIN_RECOURSE, CarrierDomainFault,
    CarrierDomainRefusal, CarrierOff, MeasuredLine, NoFartherThan, PlaneNurbsIncidence,
    PlaneNurbsLimbs, PlaneNurbsRefusal, Rung3Limb, TouchMargin, analytic_edge_limbs,
    analytic_rung3, analytic_tube_radius, arc_rim_candidates, arc_rim_measured, curved_nurbs_limbs,
    first_within, is_analytic, nurbs_pair_limbs, pick_arc_rim, plane_nurbs_incidence,
    plane_nurbs_limbs, probe_pick, section_point_within, sub_arc_angle_at_fraction, sub_arc_at,
    sub_arc_fraction_at_angle, sub_arc_joint, sub_arc_joint_part, sub_arc_tan_quarter, unprojected,
};
pub use edge_wedge::{
    Bend, Change, ChangeKind, EdgeEnd, SideImage, WedgeClass, WedgeRefusal, WedgeVerdict,
    WedgeWalk, edge_wedge_over, edge_wedge_over_as, rim_routing_wedge, touches_throughout,
};
pub use elliptic_wall::{
    PlaneEllipticSection, RoundWall, bend_radius_about, oblique_section, plane_elliptic_section,
    round_section,
};
pub use enters::EntersRead;
pub use enters::{
    ENTERS_MATERIAL_ROWS, EntersMaterial, LeverEscalation, LeverRung, NormalAlignment,
    OutwardNormal, ParallelNormal, ParallelSense, ReferenceNormal, TiedGermsError, WallBend,
    WallBendError, bends_into_material, departure_arm, departure_side_reported, enters_material,
    enters_material_at_reach, enters_material_order2, enters_material_reported, normal_alignment,
    parting, parting_arm, parting_side, rise, tied_germ_turn,
};
#[cfg(any(test, feature = "test-support"))]
pub use extent::with_near_run_start;
pub use extent::{
    AnchorPlace, BoundaryStations, Bounded, EdgeLocus, EdgeReach, ExtentBall, Forgets, LeverBounds,
    LeverSide, NearRun, PlacedReach, Reach, RunEdge, RunFrom, RunPart, SideLength, SpanGap,
    SpanPiece, Spread, anchored_at, centre_line, cover_diameter, decide_at_lever,
    decide_at_lever_off, edge_coordinate_along_below, edge_extent_inf, edge_extent_sup,
    edge_reach_bounds, edges_extent_inf, oval_clearance, points_diameter, points_lever_from,
    settle_at_bounds, settle_at_sides, span_gap_from_below, span_pieced, span_pieces,
    span_reach_bounds, surface_anchored_at,
};
pub use face_sense::FaceSense;
pub use fitted_lane::{FITTED_DOOR_HOLDERS, FittedLane, FittedLaneOf};
pub use geom::surfaces::screw_fit::{
    FlatFit, ScrewFitError, ScrewLane, ScrewNet, ScrewWay, StrayCause, certify_screw,
};
pub use half_angle::HalfAngleRead;
pub use implicit::{
    CircleSphereHarmonic, ConicForm, ConicTorusForm, SurfaceSide, circle_sphere_harmonic,
    cone_elevation, cone_gradient, conic_cone_form, conic_cone_residual, conic_cylinder_form,
    conic_quadric_residual, conic_sphere_form, conic_torus_form, elliptic_stand_off,
    graph_acceleration, implicit_gradient, implicit_graph_acceleration, implicit_hessian,
    implicit_hessian_form, implicit_max_normal_curvature, implicit_outward_normal,
    implicit_residual, implicit_section_acceleration, min_radius_of_curvature,
    min_radius_of_curvature_toward, one_sheet_radius,
};
#[cfg(any(test, feature = "test-support"))]
pub use intersect::apex_ruling_miss;
pub use intersect::{
    ApartAxes, ApexFansMeeting, AxesPose, ConeCylinderSection, ConeSphereSection, ConeTorusSection,
    ConicArcError, ConicBranch, EqualCylinderSection, OpenConic, OpenConicSection, PairRoute,
    ParallelAxes, PlaneConeSection, PlaneCylinderSection, PlanePlaneSection, PlaneSite,
    PlaneSphereSection, PlaneSpheroidSection, PlaneTorusSection, Rung, SectionError, SectionMargin,
    SectionPlane, SectionQuestion, SphereSphereSection, cone_cone_apex_meeting,
    cone_cylinder_section, cone_plane_apex_extrema, cone_sphere_section, cone_torus_section,
    cylinder_axes_parallel, cylinder_cylinder_section, parallel_axes_at, plane_cone_apex_extrema,
    plane_cone_section, plane_cylinder_section, plane_cylinder_section_read, plane_plane_section,
    plane_sphere_section, plane_spheroid_section, plane_torus_axis_normal, plane_torus_section,
    route, route_pose, sphere_sphere_section, tilted_section_major,
};
pub use intersect::{ConicArcRead, SectionPoseRead};
pub use keys::{CurveKey, PENDING_SURFACE, PointKey, SurfaceKey, SurfaceMiss, SurfacePair};
pub use locus::LocusRead;
pub use locus::{
    Crossed, LocusGap, LocusKinds, LocusMargin, TangentLocus, TangentLocusError, tangent_locus,
    tangent_locus_kinds, tangent_locus_of_faces,
};
pub use locus_certificate::{Certified, LocusCertificate};
pub use mapped::{
    ChordRefusal, MappedCurve, MappedSource, SketchLine, SketchSegment, SubRange, placed_ellipse,
};
#[cfg(any(test, feature = "test-support"))]
pub use newell::{NewellError, NewellRead, newell_plane};
pub use nurbs_iso::IsoRow;
pub use nurbs_iso::{
    IsoRowError, boundary_iso_u, boundary_iso_v, interior_iso_u, iso_boundary_row,
};
pub use off_by::{ImageOff, OffBy, SpanBound, image_off};
pub use offset::{
    ConeOffset, Nappe, OffsetDistanceError, OffsetError, no_offset_of, offset_distance,
    offset_surface,
};
pub use offset_fit::{
    BestBound, FitRecord, OffsetCertificate, OffsetFitError, OffsetLimb, certify_minted,
    certify_offset, certify_offset_at, certify_offset_over, certify_offset_over_at,
    classified_at_run, fit_offset, fit_offset_at, fit_offset_spec, recertify_approx,
    recertify_approx_at, run_classification,
};
#[cfg(any(test, feature = "test-support"))]
pub use offset_fit::{CertifiedOffset, approx_offset_surface, approx_offset_surface_at};
pub use offset_fit_lane::{
    HeldOffsetCertificate, OFFSET_FIT_DOOR_HOLDERS, OffsetFitLane, OffsetFitLaneOf, ScalarList,
};
pub use offset_meters::{BesideLine, CellResolution, ChartArmCells, ChartArmRefusal, LineSides};
pub use outline_apart::OutlineRead;
pub use pair_section::{
    ApexContact, ArcPlace, AxisPose, CarriedComponent, CarriedSection, CarryError, CarryMargin,
    CarryRefusal, CcDecision, CcNode, CcStance, ChartReach, ClassCarrier, ClosedDoor,
    ClosedSection, CoaxialRead, CoaxialTangent, Coincident, ComponentEnds, ComponentShape,
    Components, ConeTorusPose, ConeTorusRefusal, CsDecision, CsStance, CtStance,
    CylinderCylinderPose, CylinderSpherePose, CylinderTorusPose, DoorForm, DoorPose, DoorReach,
    EllipticMarchedPose, FaceChart, FaceEnds, FacesDeclined, FacesRead, FittedCarrier, Gap,
    ImplicitFace, KnownPair, KnownRow, KtQuestion, KtStance, LoopTubeRefusal, NoCarrier, NodeEnd,
    NodeEnds, NodeLine, NodeSet, PadBox, PadsStop, PairPose, PairSection, PairSide, PieceUncovered,
    PlaneConePose, PlaneTorusMeridian, PlaneTorusPose, PoseRefusal, PtCut, PtPinch, PtStance,
    RaySense, Reached, RegionPlacement, Ring, RingAngles, SectionComponent, SectionDecision,
    SectionNode, SectionPick, SectionRead, SiteFoot, SiteMargin, SiteQuestion, SiteReading,
    SiteRefusal, SpanEnd, SphereTorusPose, SplineImplicitPose, SplinePairPose, SquareWall, SsiLane,
    SsiLaneOf, StStance, TorusCoincidence, TorusCoincidenceRead, TorusData, TorusDatum,
    TorusDisplacement, TorusGap, TorusPoseRefusal, TorusQuestion, TorusTorusPose, TouchSite,
    TtStance, TubeBox, Turn, Winding, WindsRefusal, ZeroKind, ZeroVerdict, axis_pose,
    coaxial_tangent, coaxial_tangent_kinds, coaxial_touch_sites, line_tilt, pair_section,
    pair_section_over, plane_torus_closed_form, reads_its_own_region, spline_pair_section,
    square_part, tangent_curve, tori_coincide,
};
/// [`CarryError`]'s and [`CarryRefusal`]'s compiler-derived kinds, for a
/// roster that samples every arm.
#[cfg(any(test, feature = "test-support"))]
pub use pair_section::{CarryErrorKind, CarryRefusalKind};
pub use pair_section::{
    CellRead, ConeDecision, ConeTorusRead, CurvedPartnerRead, GapSweepRead, NurbsSectionRead,
    PlaneTorusRead, RulingRead, SectionSiteRead, TorusArmRead, TorusPairRead,
};
#[cfg(any(test, feature = "test-support"))]
pub use pair_section::{shown_off_every_tube_circle, tangent_nowhere};
pub use patch_carrier::patch_distance_sup;
pub use pcurve::{
    PCURVE_FIT_SAMPLES, PcurveError, ellipse_pcurve_on_cylinder, ellipse_pcurve_on_plane,
};
pub use pcurve_cache::{
    ANGLE_WINDOW_START, AxisMap, Azimuth, BranchMiss, CertifyingDoor, Channel, ChartImage,
    ChartLine, ChartMap, ChartMapRefusal, ChartStretchInf, ChartWindow, EnvelopeStatement,
    EnvelopeTerm, FitAllowance, FocalImage, FramedCarrier, HeldLine, HeldRow, ISO_FAMILY_CLAUSE,
    IncidenceRead, IncidenceRefusal, IsoFamily, IsoFamilyRefusal, IsoReading, LaneGap, LiftedImage,
    NoChartSup, NoSecondRate, NoSpeedBound, OffMargin, Pcurve, PcurveCache, PcurveCertificate,
    PcurveCertifyError, PcurveCheck, PcurveKind, Period, PoleEnd, ProjectedChart, ProjectedImage,
    RowAtRest, RowCertificate, RowEnvelope, RowImage, Ruling, SectorChannel, SingularEnds,
    SpiricImage, WalkStop, WallTorus, angle_rate, azimuth_lever_inf, chart_iso_family,
    chart_pcurve, chart_pcurve_over, chart_pcurve_over_ends, chart_stretch_ends, chart_stretch_inf,
    chart_stretch_sup, chart_stretch_sup_v, chart_sup_arms_at, check_channels, conic_off_plane,
    harmonic_form_of, harmonic_range, incidence_ended_unwitnessed, iso_arc_skew, iso_arc_spans,
    minted_refusal, read_edge_incidence, read_edge_incidence_held, read_incidence,
    read_point_incidence, read_point_incidence_held, reads_singular_ends, ruling_miss,
    spline_net_closes, spline_net_opens, stretch_ends,
};
pub use pcurve_cache::{
    ChartClass, ChartClosure, ChartIncidence, ClosedBoundRead, EnvelopeRead, FocalSectionRead,
    IsoImageRead, PcurveInterval, PlacementRead, ProjectedRead, SpiricImageRead, SplineChartRead,
    VillarceauRead,
};
pub use piece::PieceRead;
pub use plane_eq::PlaneEqRead;
pub use plane_eq::{PlaneDesc, PlaneRung, oriented_plane_eq};
pub use polygon_orientation::PolygonOrientation;
pub use props::{
    ChartLoopRead, ConeFaceRead, CylinderFaceRead, FaceRead, MeridianRead, QuadRead,
    RegionClaimRead, RimRead, SphereFaceRead, TorusFaceRead,
};
pub use props::{
    FaceContribution, LoopEdge, PropsError, curved_face, planar_face, require_iso_rectangle,
    require_one_chart_branch,
};
pub use reach::ReachRead;
pub use reach::{
    Acts, EverySign, Levered, Order, ReachBounds, ReachRows, ReadAbove, TangentFree,
    ZeroAsPositive, decide_at_reach, decide_past_a_zero, gate_at_reach,
};
pub use recorded::{DecidedBy, Recorded};
pub use row_contact::{
    RowContact, analytic_row_contact, analytic_row_images, analytic_shared_row, row_on_its_walls,
};
pub use section_circle::SectionCircleRead;
pub use sector_shape::SectorRead;
pub use session_box::SessionBoxRead;
pub use shared_curves::{
    Beside, CoaxialArm, CurveKind, CurveUnread, SharedCurve, SharedCurveTag, curve_kinds,
    shared_curves,
};
pub use shared_ruling::{SharedRulingRead, may_cross_on_a_ruling};
pub use shared_run::SharedRunRead;
pub use shared_run::{
    AlongDomain, ChartBoundary, ChartPiece, ChartStep, FaceRun, RunLocus, RunUnread, SagittaArm,
    SharedRun, chord_slack, loop_ends, shared_run, shared_run_by_side,
};
pub use ssi::{
    BandVerdict, BoundaryChart, BoundaryPoint, BoundarySection, ChartAxis, ChartCorner, ChartEnd,
    ChartLayout, ChartSide, ChartSpeedRefusal, ChartedNurbs, DomainField, ExhaustLane,
    Exhaustiveness, ExhaustivenessRefusal, FloorFault, FloorKind, FloorRefusal, ImplicitSection,
    JetFrame, SSI_FIT_DEGREE, SSI_FLOOR, SSI_MAX_STEPS, Section, SectionAt, SectionReading,
    SectionRoot, SettleStop, SplineRect, SsiBoundaryContact, SsiBranch, SsiCertificate,
    SsiDecision, SsiDomain, SsiError, SsiLimb, SsiOperand, SsiOutcome, SsiTube, StepFault,
    StepperMode, TangentPair, TorusPair, TraceDecision, TubeDegeneracy, Unsettled,
    boundary_section, certify_rung3, cone_torus_ssi, cylinder_sphere_ssi, cylinder_torus_ssi,
    idealized_trace_r3, march_cone_torus, march_cylinder_torus, march_torus_torus, plane_nurbs_ssi,
    sphere_torus_ssi, spline_is_c1_in, spline_jet, torus_torus_ssi, trace_plane_nurbs_uncertified,
};
pub use ssi::{BoundaryRead, MarchRead, PairTangency, PartnerZeroRead, SectionLimbRead};
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub use ssi::{charted_nurbs_mints, implicit_pair_marches};
pub use stated_curve::{Restated, StatedCurve};
pub use tangent::TangentRead;
pub use tangent::{
    SampledSeparation, TangentJet, TangentSpanBounds, curve_touch_kappa, tangent_certificate_lane,
    tangent_jet, tangent_span_bounds,
};
pub use within_band::WithinBandRead;
pub use within_band::{
    BandReading, BandRefusal, Reader, ScalarLanes, ValueLanes, distance_within, edge_operand,
};
