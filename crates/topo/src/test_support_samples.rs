//! **Every [`ValidationError`] shape the viewer can draw, on a
//! representative payload**: the samples two rows read.
//!
//! - This crate's `errors_display_without_panicking` indexes them by
//!   the enum's compiler-derived companion, so an arm added without a
//!   sample reds by name, and it asserts `nested_coverage_gaps` is
//!   empty — the same statement one level in, for every enum an arm
//!   renders whole.
//! - `editor-core`'s `refusal_concision_at_rest` renders each one the
//!   way the viewer's at-rest and product badges draw a finding and
//!   holds it to the refusal standard — which is why the list lives
//!   behind the `test_support` door rather than in `crate::fixtures`,
//!   which no other crate can name ([`crate::test_support_impl`] states
//!   the routing rule).
//!
//! **Every variant of every nested enum, not one sample per arm.** An
//! arm that renders a nested refusal (`{cause}`, `{error}`, `{source}`)
//! is as long as its longest nested sentence, so each such arm is
//! sampled once per variant of the enum it carries:
//! [`CensusUnsupportedCause`] and, under it, every [`ChartRegionError`],
//! [`ContactRefusal`] and [`ContainError`]; every `CertifyError`,
//! [`PcurveMintError`], [`MassPropsError`], `OffsetFitError` and
//! [`BandError`]; every margin shape an [`Indeterminate`] renders;
//! every [`CensusContact`], [`StaleDeclaration`], [`RingContact`] and
//! [`RingPairContact`];
//! and every [`Undecided`] reason, which is every `what` the
//! cross-solid backstop can raise. One level further in, the enums
//! `PcurveMintError::Certify`, `MassPropsError::Face` and
//! `CertifyError::PlaneNurbs` carry are sampled whole too, as are
//! `OffsetFitError::PatchBound`'s and `OffsetFitError::Band`'s; the
//! other four `OffsetFitError` wrappers carry one value each.
//!
//! Where a raise site fills a field with prose — a `what` or a `detail`
//! — the sample carries the prose a real run renders, and a
//! field with several real values is sampled at each one this module
//! names. Arena keys are the default (null) keys.
#![allow(clippy::expect_used)] // one fixed band, well-formed by construction

use geom_brep::certify::{CertCheck, CertifyError};
use geom_brep::curve_pair::MeetFault;
use geom_brep::edge_nurbs::PlaneNurbsRefusal;
use geom_brep::offset_fit::{OFFSET_FIT_SAMPLE_CAP, OFFSET_FIT_WORK, OffsetFitError, OffsetLimb};
use geom_brep::pcurve_cache::{FittedEnding, FittedMagnitude, PcurveCertifyError, PcurveCheck};
use geom_brep::props::PropsError;
use geom_brep::recourse::{Classified, Refused};
use geom_core::descent::Capped;
use geom_core::k_stats::Magnitude;
use geom_core::work::Cap;
use geom_core::{Band, BandError, BandField, Indeterminate, MarginDiag, Sign};
use strum::IntoEnumIterator as _;

use crate::census::Undecided;
use crate::chart_region::ChartRegionError;
use crate::contact::{
    ContactFinding, ContactPair, ContactRefusal, ContactVerdict, GlueClass, RestRow, RestRuling,
    TangentRow, TangentRuling,
};
use crate::contain::ContainError;
use crate::entity::{
    EdgeKey, EntityId, FaceKey, GeomRef, HalfEdgeKey, LoopKey, ShellKey, SolidKey, VertexKey,
};
use crate::geometry::{CurveKey, PointKey};
use crate::pcurves::PcurveMintError;
use crate::props::MassPropsError;
use crate::validate::{
    CensusContact, CensusSubject, CensusUnsupportedCause, RingContact, RingPairContact,
    StaleDeclaration, ValidationError, WedgeCheck,
};

/// The faces at `(index in BoxWall::ALL, margin)`, as a box refusal
/// reports them.
fn past_walls(walls: &[(usize, f64)]) -> crate::PastWalls {
    crate::PastWalls::new(
        walls
            .iter()
            .map(|&(i, m)| crate::PastWall {
                wall: crate::BoxWall::ALL[i],
                margin: geom_core::MarginDiag::value(m),
            })
            .collect(),
    )
    .expect("a sample reaches past a face")
}

fn band() -> Band {
    Band::new(1e-9, 1e-8).expect("a well-formed band")
}

/// The three shapes an [`Indeterminate`] renders: a margin value, an
/// enclosure, and the invalid margin a definite-relation site carries.
fn diags() -> [Indeterminate; 3] {
    let with = |margin| Indeterminate {
        margin,
        band: band(),
        predicate: geom_core::test_support::StandIn::Reading.erased(),
        terminal_sliver: false,
    };
    [
        with(MarginDiag::value(5e-9)),
        with(MarginDiag::enclosure(-2e-9, 4e-9)),
        with(MarginDiag::INVALID),
    ]
}

fn diag() -> Indeterminate {
    diags()[0]
}

/// A band-decided zero verdict on `margin`, as `f64` classification
/// reports it.
fn zero_verdict(margin: f64) -> Refused {
    Refused::Zero(Classified {
        margin: MarginDiag::value(margin),
        band: band(),
        predicate: geom_core::test_support::StandIn::Reading.erased(),
    })
}

/// A positive-passing gate's rejection of a reading past the band on
/// the refused side.
fn rejected_negative_as(predicate: geom_core::Predicate) -> Indeterminate {
    geom_core::k_stats::decide_positive(
        geom_core::Handed(predicate),
        geom_core::Margin::of(-1e-3),
        band(),
    )
    .expect_err("a definitely negative reading is the gate's rejection")
}

/// A sign-certain negative verdict on `margin`.
fn negative_verdict(margin: f64) -> Refused {
    Refused::Negative {
        margin: MarginDiag::value(margin),
    }
}

/// Every tangent ruling, at each row: what
/// [`ValidationError::ContactContradicted`] and
/// [`ValidationError::MaterialOnBothSides`] carry.
fn tangent_rulings() -> Vec<TangentRuling> {
    let mut v: Vec<TangentRuling> = [
        TangentRow::SensesAligned,
        TangentRow::Independent,
        TangentRow::Parallel,
        TangentRow::Overlap,
        TangentRow::Gap,
        TangentRow::Off(geom_brep::PairSide::First),
        TangentRow::Off(geom_brep::PairSide::Second),
    ]
    .map(|row| TangentRuling::Row {
        row,
        by: decided(Sign::Positive).into(),
    })
    .into();
    v.push(TangentRuling::SidesMixed {
        at: [decided(Sign::Negative), decided(Sign::Positive)],
    });
    v
}

fn decided(sign: Sign) -> geom_core::Decided {
    geom_core::Decided {
        sign,
        margin: MarginDiag::value(3e-6),
        predicate: geom_core::test_support::StandIn::Reading.erased(),
    }
}

/// Every verdict [`ValidationError::ContactContradicted`] carries, at
/// each row and each fact its sentence states.
fn contact_verdicts() -> Vec<ContactVerdict> {
    let mut v = vec![
        ContactVerdict::Rest(RestRuling {
            row: RestRow::SensesAligned,
            by: None,
        }),
        ContactVerdict::Rest(RestRuling {
            row: RestRow::TwoCarriers,
            by: Some(decided(Sign::Positive)),
        }),
        ContactVerdict::NotTangent {
            apart: true,
            by: decided(Sign::Negative),
        },
        ContactVerdict::NotTangent {
            apart: false,
            by: decided(Sign::Positive),
        },
    ];
    v.extend(tangent_rulings().into_iter().map(ContactVerdict::Tangent));
    v
}

fn band_errors() -> Vec<BandError> {
    vec![
        BandError::InvalidValue {
            field: BandField::Escalate,
            value: 0.0,
        },
        BandError::InvalidLeverArm { value: f64::NAN },
        BandError::Empty {
            zero: 1.0,
            escalate: 0.5,
        },
    ]
}

fn chart_region_errors() -> Vec<ChartRegionError> {
    let face = FaceKey::default();
    let mut v = vec![
        ChartRegionError::NonPlanarTrim {
            face,
            half_edge: HalfEdgeKey::default(),
            what: "no closed-form chart image for this carrier kind",
        },
        ChartRegionError::MissingCache {
            half_edge: HalfEdgeKey::default(),
        },
        ChartRegionError::TrimOffFace {
            face,
            half_edge: HalfEdgeKey::default(),
            read: geom_brep::IncidenceRead::Off(Some(geom_core::MarginDiag::value(0.5))),
        },
        ChartRegionError::ArmUnbounded { chart: "sphere" },
        ChartRegionError::KindUnbuilt {
            kind: geom::SurfaceKind::Spheroid,
        },
        ChartRegionError::SeamBranch {
            seam: crate::SeamChannel::AboutAxis,
        },
        ChartRegionError::SeamBranch {
            seam: crate::SeamChannel::RoundTube,
        },
        ChartRegionError::SeamBranch {
            seam: crate::SeamChannel::Spline,
        },
        ChartRegionError::LoopWinds {
            face,
            r#loop: LoopKey::default(),
        },
        ChartRegionError::RestOfSurface { face },
        ChartRegionError::PeriodFold,
        ChartRegionError::CarrierTilt,
        ChartRegionError::TouchingBoundary,
        ChartRegionError::DegenerateLoop { face },
        ChartRegionError::SenseInverted { face },
        ChartRegionError::ShortLoop {
            face,
            r#loop: LoopKey::default(),
            vertices: 2,
        },
        ChartRegionError::RayExhausted,
        ChartRegionError::WitnessSegmentCapExceeded {
            segments: crate::chart_region::WITNESS_SEGMENT_CAP + 1,
        },
        ChartRegionError::WitnessCellCapExceeded {
            segments: crate::chart_region::WITNESS_SEGMENT_CAP,
            cells: crate::chart_region::WITNESS_CELL_CAP,
        },
        ChartRegionError::EdgeScale,
        ChartRegionError::FaceUncovered(crate::cover::FaceUncovered::of_carrier(
            geom::cover::Uncovered::new(
                geom::cover::Entity::Surface(geom::SurfaceKind::Plane),
                geom::cover::Unknown::Unbounded,
            ),
        )),
        ChartRegionError::PendingFace {
            face: crate::FaceKey::default(),
        },
        ChartRegionError::Corrupt,
        ChartRegionError::NoOutline(crate::NoOutline {
            face: FaceKey::default(),
            r#loop: crate::entity::LoopKey::default(),
            vertex: crate::entity::VertexKey::default(),
            undescribed: None,
        }),
    ];
    v.push(ChartRegionError::ChartDivergence {
        detail: "two descriptions that do not read bit-identical — no one chart holds both",
    });
    v.extend(diags().into_iter().map(ChartRegionError::Escalated));
    v
}

fn contact_refusals() -> Vec<ContactRefusal> {
    let mut v = vec![ContactRefusal::Escalated { diag: diag() }];
    // The longest `what`s the raise sites write.
    v.extend(
        [
            geom_brep::carrier_eq::OUTSIDE_REST_INVENTORY,
            "the (carrier kind, surface-kind pair) triple is outside the jet \
             certificate's span-bound lane (the order-k boundary)",
        ]
        .map(|what| ContactRefusal::NotCertifiable {
            what,
            reach: crate::contact::ContactReach::NoLane,
        }),
    );
    v
}

pub(crate) fn uncrossable() -> crate::Uncrossable {
    crate::Uncrossable {
        r#loop: LoopKey::default(),
        edge: EdgeKey::default(),
        carrier: crate::UncrossableCarrier::Spiric,
    }
}

/// Every refusal the solid door can hand the face door's curved reads,
/// carried as [`ContainError::Curved`]; `Loop` once per loop refusal, and
/// `OffPlane` once per cause.
fn point_in_solid_errors() -> Vec<crate::solid_contain::PointInSolidError> {
    use crate::solid_contain::PointInSolidError as S;
    use crate::{OffPlane, OffPlaneCause, PointInLoopError as L};
    let face = FaceKey::default();
    let r#loop = LoopKey::default();
    vec![
        S::Escalated { face, diag: diag() },
        S::RayExhausted,
        S::RegionRayExhausted { face },
        S::ZeroVolumeBody,
        S::Loop(L::Escalated {
            r#loop,
            decision: crate::LoopDecision::Boundary,
            escalation: crate::Escalation::Margin,
            diag: diag(),
        }),
        S::Loop(L::RayExhausted { r#loop }),
        S::Loop(L::CorruptLoop { r#loop }),
        S::Loop(L::LoneLoop { r#loop }),
        S::Loop(L::Uncrossable(uncrossable())),
        S::Loop(L::OffPlane(OffPlane {
            r#loop,
            cause: OffPlaneCause::Loop {
                edge: crate::entity::EdgeKey::default(),
            },
        })),
        S::Loop(L::OffPlane(OffPlane {
            r#loop,
            cause: OffPlaneCause::Query,
        })),
        S::CorruptFace { face },
        S::PendingFace { face },
        S::BaseUncopied {
            face,
            source: Box::new(crate::copy_out::CopyOutError::OrphanCurve {
                curve: crate::geometry::CurveKey::default(),
            }),
        },
        S::KindUnsupported {
            face,
            kind: geom::SurfaceKind::Nurbs,
        },
        S::VolumeUncertified,
        S::InsideOut,
        S::PartialSphereFace { face },
        S::PartialConeFace { face },
        S::PartialTorusFace { face },
        S::PartialSplineFace { face },
        S::EdgeCarrierUnsupported {
            face,
            cause: uncrossable(),
        },
        S::SplineCrossingUnread {
            face,
            r#loop: Default::default(),
            edge: Default::default(),
        },
        S::WallOutlineUnsupported { face },
        S::RootCountDisagrees {
            face,
            certified: 2,
            constructed: 4,
        },
        S::NoSuchSolid {
            solid: SolidKey::default(),
        },
    ]
}

/// [`ContainError::ArcEndClearOfCorners`] at the sample band: an end
/// decided off both corners (`off_corner`, read only at a band finer
/// than the run's), or every end at a corner (the band's own parting: the
/// point within the zero band of the end's point and past the escalation
/// from a corner within the zero band of it, so `K < 2`, which no run
/// admits).
#[must_use]
pub fn arc_end_clear_of_corners(off_corner: bool) -> ContainError {
    let (zero, off) = (
        (Magnitude::Zero, MarginDiag::value(5e-10)),
        (Magnitude::Positive, MarginDiag::value(2e-8)),
    );
    let gaps = if off_corner {
        [[zero, off], [off, off]]
    } else {
        [[zero, off], [off, zero]]
    };
    ContainError::ArcEndClearOfCorners(Box::new(crate::contain::ArcEndGaps {
        edge: crate::entity::EdgeKey::default(),
        gaps,
        band: band(),
    }))
}

fn contain_errors() -> Vec<ContainError> {
    use crate::contain::ContainDecision;
    use crate::{Escalation, LoopDecision};
    let [value, _, poisoned] = diags();
    let over_wound = Indeterminate {
        margin: MarginDiag::value(-5e-9),
        ..value
    };
    // An enclosure straddling the band's edge: not wholly in band
    // (`geom_core::ladder::in_band`), yet kept in band by a ladder
    // (`geom_core::ladder::Kept::of`), so it stands typed, not a fault.
    let edge = Indeterminate {
        margin: MarginDiag::enclosure(5e-9, 2e-8),
        ..value
    };
    // Each ending form a site can raise: the valued tighten (or the lever
    // alone where the margin gives none), the lever with the
    // unreadable-margin note, and a straddle of two bounds. The span rule
    // escalates only on an over-wound margin or a straddle.
    let arc_span = Some(ContainDecision::Loop(LoopDecision::ArcSpan));
    let escalated = |decision, escalation, diag| ContainError::Escalated {
        decision,
        escalation,
        diag,
    };
    // Every pair a site raises (`boolean::CONTAINMENT_RAISED`), in each form
    // its reading can take there.
    let mut v: Vec<ContainError> = crate::contain::CONTAINMENT_RAISED
        .into_iter()
        .flat_map(|(decision, escalation)| match escalation {
            Escalation::Margin if decision == arc_span => {
                vec![escalated(decision, escalation, over_wound)]
            }
            Escalation::Margin => vec![
                escalated(decision, escalation, value),
                escalated(decision, escalation, poisoned),
                escalated(decision, escalation, edge),
            ],
            Escalation::Straddle => vec![
                escalated(decision, escalation, poisoned),
                escalated(decision, escalation, edge),
            ],
        })
        .collect();
    v.extend([
        arc_end_clear_of_corners(true),
        arc_end_clear_of_corners(false),
        ContainError::RayExhausted(LoopKey::default()),
        ContainError::StaleFace(crate::entity::FaceKey::default()),
        ContainError::EmptyLoop(LoopKey::default()),
        ContainError::LoopUnreadable(LoopKey::default()),
        ContainError::Uncrossable(uncrossable()),
    ]);
    v.extend(
        point_in_solid_errors()
            .into_iter()
            .map(ContainError::Curved),
    );
    v
}

/// The carrier-domain refusal on a width that overflows.
fn carrier_domain_invalid() -> geom_brep::CarrierDomainRefusal {
    geom_brep::CarrierDomainRefusal {
        lo: -f64::MAX,
        hi: f64::MAX,
        fault: geom_brep::CarrierDomainFault::Interval,
    }
}

/// A spiric with no certified net over the span holding its root's
/// zero.
fn carrier_enclosure() -> geom_brep::CarrierEnclosureRefusal {
    geom_brep::CarrierEnclosureRefusal {
        kind: geom::CurveKind::Spiric,
        span: (3.140625, 3.15),
    }
}

/// The carrier-domain refusal on a domain too narrow for its ends.
fn carrier_domain_collapsed() -> geom_brep::CarrierDomainRefusal {
    geom_brep::CarrierDomainRefusal {
        lo: 1.0e6,
        hi: 1.0e6 + 1.0e-9,
        fault: geom_brep::CarrierDomainFault::Merge,
    }
}

/// A wall image's three stops ([`geom_brep::WallImageStop`]).
fn wall_image_stops() -> [geom_brep::WallImageStop; 3] {
    [
        geom_brep::WallImageStop::OffWall {
            t: 0.25,
            distance: 1e-7,
            margin: MarginDiag::value(1e-7),
            every_sheet: true,
        },
        geom_brep::WallImageStop::AmbiguousBranch {
            t: 0.25,
            apart: 1e-8,
        },
        geom_brep::WallImageStop::Spent(
            geom_core::work::Allowed::fixed(geom_core::work::Cap::new(
                &geom_core::work::Counted {
                    name: "image_rounds",
                    unit: "rounds",
                },
                24,
            ))
            .ran_out(24),
        ),
    ]
}

fn plane_nurbs_refusals() -> Vec<PlaneNurbsRefusal> {
    vec![
        PlaneNurbsRefusal::FootPointInconclusive {
            sample: 3,
            last_distance: 1e-7,
        },
        PlaneNurbsRefusal::NotTransverse {
            sample: 3,
            lever: geom_brep::ssi::PointLever::CurvatureRadius,
            verdict: zero_verdict(0.0),
        },
        PlaneNurbsRefusal::PcurveFit,
        PlaneNurbsRefusal::CarrierDomain(carrier_domain_invalid()),
        PlaneNurbsRefusal::CarrierDomain(carrier_domain_collapsed()),
        PlaneNurbsRefusal::CarrierEnclosure(carrier_enclosure()),
        PlaneNurbsRefusal::Limb {
            limb: geom_brep::SsiLimb::Tube,
            margin: MarginDiag::value(1e-7),
        },
        PlaneNurbsRefusal::WallImage(wall_image_stops()[0]),
        PlaneNurbsRefusal::WallImage(wall_image_stops()[1]),
        PlaneNurbsRefusal::WallImage(wall_image_stops()[2]),
        PlaneNurbsRefusal::TubeStraddles {
            verdict: Refused::Zero(Classified {
                margin: MarginDiag::value(5e-10),
                band: band(),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            }),
            boxes: 12,
            stop: None,
        },
        PlaneNurbsRefusal::TubeStraddles {
            verdict: Refused::Negative {
                margin: MarginDiag::value(-1e-7),
            },
            boxes: 12,
            stop: None,
        },
        PlaneNurbsRefusal::TransversalityEscalated {
            sample: 4,
            cause: diag(),
        },
        PlaneNurbsRefusal::Escalated {
            limb: geom_brep::SsiLimb::OnLocus,
            cause: diag(),
        },
        PlaneNurbsRefusal::Escalated {
            limb: geom_brep::SsiLimb::HullSup,
            cause: diag(),
        },
        PlaneNurbsRefusal::Escalated {
            limb: geom_brep::SsiLimb::Tube,
            cause: diag(),
        },
        PlaneNurbsRefusal::ArcRim(geom_brep::ArcRimRefusal {
            iso: Some(geom_brep::PcurveCheck::MapResidual),
            read: None,
            limb: geom_brep::SsiLimb::HullValueChart,
            bound: MarginDiag::value(4.6e-4),
        }),
        PlaneNurbsRefusal::StatedImage {
            iso: Some(geom_brep::PcurveCheck::MapResidual),
            read: Some(MarginDiag::value(4.6e-4)),
        },
        PlaneNurbsRefusal::StatedImage {
            iso: Some(geom_brep::PcurveCheck::ParamSpan),
            read: None,
        },
        PlaneNurbsRefusal::TubeNotOneArc {
            rungs: 3,
            cause: geom_brep::ssi::OneArcRefusal::Short,
        },
        PlaneNurbsRefusal::TubeNotOneArc {
            rungs: 3,
            cause: geom_brep::ssi::OneArcRefusal::Undecided(diag()),
        },
        PlaneNurbsRefusal::TubeNotOneArc {
            rungs: 3,
            cause: geom_brep::ssi::OneArcRefusal::EndUndecided {
                end: 1,
                cause: diag(),
            },
        },
        PlaneNurbsRefusal::TubeNotOneArc {
            rungs: 3,
            cause: geom_brep::ssi::OneArcRefusal::Count { solutions: 0 },
        },
        PlaneNurbsRefusal::TubeNotOneArc {
            rungs: 20,
            cause: geom_brep::ssi::OneArcRefusal::Count { solutions: 4 },
        },
        PlaneNurbsRefusal::TubeNotOneArc {
            rungs: 20,
            cause: geom_brep::ssi::OneArcRefusal::Unlinked,
        },
        PlaneNurbsRefusal::TubeNotOneArc {
            rungs: 16,
            cause: geom_brep::ssi::OneArcRefusal::AlongSide { chart: 0 },
        },
        PlaneNurbsRefusal::TubeNotOneArc {
            rungs: 16,
            cause: geom_brep::ssi::OneArcRefusal::EndOnSides { sides: 2 },
        },
        PlaneNurbsRefusal::ReportedTransversalityPoisoned(diag()),
        PlaneNurbsRefusal::ChartSpeed(geom_brep::ChartSpeedRefusal::Zero {
            axis: geom_brep::ChartAxis::U,
        }),
        PlaneNurbsRefusal::Unsupported {
            what: "a rational NURBS surface",
        },
        PlaneNurbsRefusal::WrongLane {
            expected: "a spline chart as the wall",
        },
        PlaneNurbsRefusal::Tube(geom_brep::edge_nurbs::TubeRefusal::LadderEmpty {
            extent: 2.0,
            floor: 1e-8,
        }),
        PlaneNurbsRefusal::Tube(geom_brep::edge_nurbs::TubeRefusal::ProbeSilent {
            rungs: 20,
            refused: 3,
        }),
        PlaneNurbsRefusal::Tube(geom_brep::edge_nurbs::TubeRefusal::ProbeSilent {
            rungs: 20,
            refused: 0,
        }),
        PlaneNurbsRefusal::Tube(geom_brep::edge_nurbs::TubeRefusal::Degenerate(
            geom_brep::TubeDegeneracy::WallConstantAcrossLocus,
        )),
        PlaneNurbsRefusal::Tube(geom_brep::edge_nurbs::TubeRefusal::Degenerate(
            geom_brep::TubeDegeneracy::PcurveTangentUnusable,
        )),
        PlaneNurbsRefusal::OutsideVocabulary,
    ]
}

fn certify_errors() -> Vec<CertifyError> {
    let key = geom_brep::SurfaceKey::default();
    let mut v = vec![
        CertifyError::ChartImageUnavailable {
            chart: geom::SurfaceKind::Cone,
            carrier: geom::CurveKind::Ellipse,
        },
        CertifyError::StatedImageMissed {
            sample: 3,
            margin: Some(MarginDiag::value(1e-3)),
        },
        CertifyError::StatedImageMissed {
            sample: geom_brep::certify::NOT_A_SAMPLE,
            margin: None,
        },
        CertifyError::NoGeneralLane {
            chart: geom::SurfaceKind::Sphere,
            carrier: geom::CurveKind::Ellipse,
            gap: geom_brep::LaneGap::Unwritten,
        },
        CertifyError::NoGeneralLane {
            chart: geom::SurfaceKind::Cone,
            carrier: geom::CurveKind::Circle,
            gap: geom_brep::LaneGap::Envelope,
        },
        CertifyError::NoGeneralLane {
            chart: geom::SurfaceKind::Sphere,
            carrier: geom::CurveKind::Circle,
            gap: geom_brep::LaneGap::Pose {
                piece: 1,
                channel: geom_brep::SectorChannel::Azimuth,
            },
        },
        CertifyError::ImageSpent {
            chart: geom::SurfaceKind::Nurbs,
            carrier: geom::CurveKind::Circle,
            out: geom_core::work::Allowed::fixed(geom_core::work::Cap::new(
                &geom_core::work::Counted {
                    name: "image_knots",
                    unit: "knots added to the wall's image",
                },
                4096,
            ))
            .ran_out(4090),
        },
        CertifyError::Incidence(geom_brep::IncidenceRefusal::off_chart(
            geom::SurfaceKind::Plane,
            geom::CurveKind::Line,
            "the line's points are not on the chart",
            None,
        )),
        CertifyError::Incidence(geom_brep::IncidenceRefusal::off_chart(
            geom::SurfaceKind::Cone,
            geom::CurveKind::Line,
            "the line is not shown off the plane through the apex",
            Some(geom_brep::OffMargin::InBand(MarginDiag::value(4e-10))),
        )),
        CertifyError::UnresolvedSurface { key },
        CertifyError::PendingSurface { key },
        CertifyError::Unimplemented,
        CertifyError::KindUnbuilt {
            kind: geom::SurfaceKind::Spheroid,
        },
        CertifyError::PlaneNurbs(PlaneNurbsRefusal::ArcRim(geom_brep::ArcRimRefusal {
            iso: None,
            read: None,
            limb: geom_brep::SsiLimb::HullValueChart,
            bound: MarginDiag::value(4.6e-4),
        })),
        CertifyError::IntersectionSameSurface { key },
        CertifyError::Row {
            surface: key,
            refusal: geom_brep::RowRefusal::Image(Some(geom_brep::PcurveCheck::MapResidual)),
        },
        CertifyError::Row {
            surface: key,
            refusal: geom_brep::RowRefusal::Image(None),
        },
        CertifyError::Row {
            surface: key,
            refusal: geom_brep::RowRefusal::ImageEscalated {
                check: geom_brep::PcurveCheck::ParamSpan,
                cause: diag(),
            },
        },
        CertifyError::Row {
            surface: key,
            refusal: geom_brep::RowRefusal::ChartSpeed(geom_brep::ChartSpeedRefusal::Zero {
                axis: geom_brep::ChartAxis::U,
            }),
        },
        CertifyError::Row {
            surface: key,
            refusal: geom_brep::RowRefusal::OffSide,
        },
        CertifyError::Row {
            surface: key,
            refusal: geom_brep::RowRefusal::Singular,
        },
        CertifyError::WrapOnNonPeriodic,
        CertifyError::FitStated,
        CertifyError::OutsideSessionBox {
            margin: geom_core::MarginDiag::value(-2.5e3),
        },
        CertifyError::SessionBoxUnshown {
            margin: geom_core::MarginDiag::value(-75.0),
        },
        CertifyError::PastRoundingReach { past: past_reach() },
        // An edge with no cover, one per cause class: a limit (an
        // unbounded locus), a stored-data fault, and an end that is not
        // a finite point.
        CertifyError::SessionBoxUncovered {
            why: geom_brep::session_box::EdgeUncoveredCause::Carrier {
                kind: "line",
                what: geom::cover::Unknown::Unbounded,
                unbounded_only: true,
            },
        },
        CertifyError::SessionBoxUncovered {
            why: geom_brep::session_box::EdgeUncoveredCause::Carrier {
                kind: "nurbs",
                what: geom::cover::Unknown::PoisonedNet,
                unbounded_only: false,
            },
        },
        CertifyError::SessionBoxUncovered {
            why: geom_brep::session_box::EdgeUncoveredCause::Ends,
        },
        // Both zero-span stories: a length a smaller tolerance decides,
        // and a span of no length, which none does.
        CertifyError::IntervalNotForward {
            verdict: zero_verdict(5e-10),
        },
        CertifyError::IntervalNotForward {
            verdict: zero_verdict(0.0),
        },
        CertifyError::IntervalNotForward {
            verdict: negative_verdict(-1e-3),
        },
        CertifyError::WindingExceeded,
        CertifyError::PeriodicView(geom::PeriodicViewError::Span {
            asked: (0.5, 2.75),
            window: (0.0, 2.0),
        }),
        // A door's input interval, of no length and past a full turn.
        CertifyError::StatedInterval {
            refused: geom_brep::StatedSpan::Forward(geom_brep::ForwardReading::Decided(
                zero_verdict(0.0),
            )),
        },
        CertifyError::StatedInterval {
            refused: geom_brep::StatedSpan::Winding(geom_brep::WindingReading::Exceeded),
        },
        CertifyError::ResidualExceeded {
            check: CertCheck::SurfaceResidual { surface: key },
            sample: 4,
            margin: MarginDiag::value(3e-8),
        },
        CertifyError::NotTransverse {
            lever: None,
            sample: 4,
            verdict: zero_verdict(5e-10),
        },
        // A lever arm or a spline's metered length that is not there:
        // one a smaller tolerance decides, and one of no length at all.
        CertifyError::ArmCollapsed {
            sample: 4,
            verdict: zero_verdict(0.0),
        },
        CertifyError::ArmCollapsed {
            sample: 4,
            verdict: zero_verdict(5e-10),
        },
        CertifyError::SpanMeterCollapsed {
            verdict: zero_verdict(0.0),
        },
        CertifyError::SpanMeterCollapsed {
            verdict: negative_verdict(-1e-3),
        },
        CertifyError::NotSecondOrderSeparated {
            sample: 4,
            verdict: zero_verdict(0.0),
        },
        CertifyError::TubeNotSeparated {
            verdict: zero_verdict(5e-10),
        },
        CertifyError::TubeNotSeparated {
            verdict: negative_verdict(-1e-7),
        },
        CertifyError::TangentCertificateUnsupported,
        CertifyError::TangentDriftUnargued {
            surface: geom::SurfaceKind::Torus,
        },
        CertifyError::TangentOrientationFlips {
            sample: 3,
            margin: MarginDiag::value(-0.5),
        },
        CertifyError::ContactTurns {
            turn: geom_brep::MixedStations::Turn {
                from: geom_brep::contact::CoverPoint {
                    piece: 2,
                    num: 3,
                    depth: 2,
                },
                to: geom_brep::contact::CoverPoint {
                    piece: 3,
                    num: 0,
                    depth: 0,
                },
                sign: false,
            },
        },
        CertifyError::ContactContrary { crossing: true },
        CertifyError::ContactContrary { crossing: false },
        CertifyError::Escalated {
            check: CertCheck::Transversality,
            sample: 4,
            cause: diag(),
        },
        CertifyError::Escalated {
            check: CertCheck::TransversalityArm,
            sample: 4,
            cause: diag(),
        },
        CertifyError::Escalated {
            check: CertCheck::ParamSpanMeter,
            sample: geom_brep::certify::NOT_A_SAMPLE,
            cause: diag(),
        },
        // A carrier's incidence in band at the edge certificate.
        CertifyError::Incidence(geom_brep::IncidenceRefusal::undecided(
            geom_brep::certify::NOT_A_SAMPLE,
            diag(),
        )),
        // A gate's rejected negative, routed as undecided: a stored
        // contradiction's definite reading, and one the lever reaches.
        CertifyError::Escalated {
            check: CertCheck::TransversalityArm,
            sample: 4,
            cause: rejected_negative_as(geom_brep::WedgeRead::Arm.erased()),
        },
        CertifyError::Escalated {
            check: CertCheck::ParamSpanMeter,
            sample: geom_brep::certify::NOT_A_SAMPLE,
            cause: rejected_negative_as(geom_core::test_support::StandIn::Reading.erased()),
        },
    ];
    v.extend(band_errors().into_iter().map(CertifyError::Band));
    v.extend(
        plane_nurbs_refusals()
            .into_iter()
            .map(CertifyError::PlaneNurbs),
    );
    v.extend(
        analytic_rung3_refusals()
            .into_iter()
            .map(CertifyError::AnalyticRung3),
    );
    v
}

fn analytic_rung3_refusals() -> Vec<geom_brep::AnalyticRung3Refusal> {
    use geom_brep::AnalyticRung3Refusal as A;
    vec![
        A::PastReach {
            operand: geom::SurfaceKind::Cylinder,
            reach: 1e3,
        },
        // One per stop limb 2's rounds end on: the story names it.
        A::KernelLimit {
            operand: geom::SurfaceKind::Plane,
            bound: 7.5e-5,
            margin: MarginDiag::value(7.5e-5),
            stop: geom_brep::BoundStop::Stall,
            width: 1e-6,
            extent: 2.0,
        },
        A::KernelLimit {
            operand: geom::SurfaceKind::Torus,
            bound: 7.5e-5,
            margin: MarginDiag::value(7.5e-5),
            stop: geom_brep::BoundStop::Work,
            width: 1e-15,
            extent: 2.0,
        },
        A::KernelLimit {
            operand: geom::SurfaceKind::Plane,
            bound: 7.5e-5,
            margin: MarginDiag::value(7.5e-5),
            stop: geom_brep::BoundStop::End,
            width: 7.5e-5,
            extent: 2.0,
        },
        A::KernelLimit {
            operand: geom::SurfaceKind::Sphere,
            bound: 1e-6,
            margin: MarginDiag::value(1e-6),
            stop: geom_brep::BoundStop::Cleared,
            width: 1e-6,
            extent: 2.0,
        },
        A::Limb {
            operand: geom::SurfaceKind::Plane,
            margin: MarginDiag::value(7.5e-5),
        },
        A::Escalated {
            operand: Some(geom::SurfaceKind::Cylinder),
            limb: geom_brep::Rung3Limb::HullSup,
            cause: diag(),
        },
        A::Escalated {
            operand: None,
            limb: geom_brep::Rung3Limb::Tube,
            cause: diag(),
        },
        A::Stalled {
            operand: geom::SurfaceKind::Cylinder,
            cause: diag(),
        },
        A::NoOffsetBound {
            operand: geom::SurfaceKind::Cone,
            why: geom_brep::SectorChannel::Lever.describe(),
        },
        A::CarrierEnclosure(carrier_enclosure()),
        A::NoTubeEnclosure {
            operand: geom::SurfaceKind::Torus,
        },
        A::TubeStraddles {
            verdict: Refused::Zero(Classified {
                margin: MarginDiag::value(0.0),
                band: band(),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            }),
            boxes: 12,
            stop: None,
        },
        A::TubeNotOneArc {
            rungs: 3,
            cause: geom_brep::ssi::OneArcRefusal::Short,
        },
        A::TubeNotOneArc {
            rungs: 20,
            cause: geom_brep::ssi::OneArcRefusal::NodeUnclaimed {
                end: 1,
                half: 5.06e-5,
                node: geom_brep::ssi::CubeNode::Apex,
            },
        },
        A::Unsupported {
            what: "the analytic rung-3 certificate reads two analytic operands",
        },
        A::Tube(geom_brep::edge_nurbs::TubeRefusal::ProbeSilent {
            rungs: 20,
            refused: 3,
        }),
        A::OutsideVocabulary,
    ]
}

fn pcurve_certify_errors() -> Vec<PcurveCertifyError> {
    let mut v = vec![
        PcurveCertifyError::UnsupportedChart {
            chart: geom::SurfaceKind::Torus,
        },
        PcurveCertifyError::NoGeneralLane {
            chart: geom::SurfaceKind::Sphere,
            carrier: geom::CurveKind::Ellipse,
            gap: geom_brep::LaneGap::Unwritten,
        },
        PcurveCertifyError::NoGeneralLane {
            chart: geom::SurfaceKind::Cone,
            carrier: geom::CurveKind::Circle,
            gap: geom_brep::LaneGap::Envelope,
        },
        PcurveCertifyError::NoGeneralLane {
            chart: geom::SurfaceKind::Sphere,
            carrier: geom::CurveKind::Circle,
            gap: geom_brep::LaneGap::Pose {
                piece: 1,
                channel: geom_brep::SectorChannel::Azimuth,
            },
        },
        PcurveCertifyError::Incidence(geom_brep::IncidenceRefusal::off_chart(
            geom::SurfaceKind::Sphere,
            geom::CurveKind::Line,
            "the line's points are not on the chart (its distance from the chart is past the band somewhere in its span)",
            None,
        )),
        PcurveCertifyError::Incidence(geom_brep::IncidenceRefusal::off_chart(
            geom::SurfaceKind::Cone,
            geom::CurveKind::Circle,
            "the rim's height is not shown away from the apex's, where the apex plane \
             meets the cone only at the apex",
            Some(geom_brep::OffMargin::InBand(geom_core::MarginDiag::value(
                4e-10,
            ))),
        )),
        PcurveCertifyError::Incidence(geom_brep::IncidenceRefusal::off_chart(
            geom::SurfaceKind::Torus,
            geom::CurveKind::Circle,
            "the circle is no section of the torus",
            Some(geom_brep::OffMargin::Past(geom_core::MarginDiag::value(
                3e-7,
            ))),
        )),
        PcurveCertifyError::Incidence(geom_brep::IncidenceRefusal::undecided(0, diag())),
        PcurveCertifyError::ImageMismatch {
            image: geom_brep::PcurveKind::General,
            why: "a fitted-grade image at the closed-form door",
        },
        PcurveCertifyError::FittedLaneUnsupported { scalar: "dual" },
        PcurveCertifyError::FittedGradeAtClosedFormDoor {
            image: geom_brep::PcurveKind::General,
        },
        PcurveCertifyError::SectorRefused {
            piece: 0,
            channel: geom_brep::SectorChannel::Azimuth,
        },
        PcurveCertifyError::IsoUnsupported {
            what: "a rational NURBS surface",
        },
        PcurveCertifyError::ChartRow {
            source: geom_core::spline::Built::new(geom_core::spline::SplineError::DomainInvalid {
                lo: 1.0,
                hi: 0.0,
            }),
        },
        PcurveCertifyError::FittedCertificate {
            limb: Some(geom_brep::SsiLimb::OnLocus),
            what: "a foot point of the chart-image schedule would not converge",
            magnitude: Some(FittedMagnitude::LastFootDistance {
                t: 0.5,
                last_distance: 1e-7,
            }),
            ending: FittedEnding::FootUnsettled,
        },
        PcurveCertifyError::FittedCertificate {
            limb: None,
            what: "the composite cannot enclose this chart",
            magnitude: None,
            ending: FittedEnding::NotYet,
        },
        PcurveCertifyError::FittedCertificate {
            limb: Some(geom_brep::SsiLimb::HullSupChart),
            what: "the image's domain stops short of the edge's interval",
            magnitude: None,
            ending: FittedEnding::Defect,
        },
        PcurveCertifyError::FittedLimb {
            limb: geom_brep::SsiLimb::OnLocus,
            margin: MarginDiag::value(1e-7),
        },
        PcurveCertifyError::FittedLimb {
            limb: geom_brep::SsiLimb::HullSupChart,
            margin: MarginDiag::value(1e-7),
        },
        PcurveCertifyError::WallImage(wall_image_stops()[0]),
        PcurveCertifyError::WallImage(wall_image_stops()[1]),
        PcurveCertifyError::WallImage(wall_image_stops()[2]),
        PcurveCertifyError::CarrierDomain(carrier_domain_collapsed()),
        PcurveCertifyError::CarrierEnclosure(carrier_enclosure()),
        PcurveCertifyError::FittedEscalated {
            decision: geom_brep::SsiDecision::Limb(geom_brep::SsiLimb::HullSupChart),
            cause: diag(),
        },
        PcurveCertifyError::IntervalNotForward,
        PcurveCertifyError::ChartWindingUnsupported,
        PcurveCertifyError::ChannelKindMismatch {
            chart: geom::SurfaceKind::Cylinder,
        },
        PcurveCertifyError::WindingMismatch {
            stored: [Some(1), None],
            derived: [Some(-1), None],
        },
        PcurveCertifyError::AzimuthPeriodExceeded,
        PcurveCertifyError::PlacementTurnsExceeded,
        PcurveCertifyError::TubePeriodExceeded,
        PcurveCertifyError::ResidualExceeded {
            check: PcurveCheck::MapResidual,
            sample: 4,
        },
        PcurveCertifyError::MissLocated {
            margin: MarginDiag::value(1e-7),
        },
        PcurveCertifyError::Escalated {
            check: PcurveCheck::Envelope,
            sample: 4,
            cause: diag(),
        },
    ];
    v.extend(band_errors().into_iter().map(PcurveCertifyError::Band));
    v
}

fn pcurve_mint_errors() -> Vec<PcurveMintError> {
    let face = FaceKey::default();
    let half_edge = HalfEdgeKey::default();
    let r#loop = LoopKey::default();
    let mut v = vec![
        PcurveMintError::Stale {
            role: "half_edge",
            key: EntityId::HalfEdge(half_edge),
        },
        PcurveMintError::NoCarrier { half_edge },
        PcurveMintError::LoopDiscontinuity { half_edge },
        PcurveMintError::FitGap { half_edge },
        PcurveMintError::LoopNotClosed { face },
        PcurveMintError::JointWithoutRoom {
            face,
            r#loop,
            half_edge,
        },
        PcurveMintError::MissingCache { half_edge },
        PcurveMintError::Unminted { face },
        PcurveMintError::RowInterval { half_edge },
        PcurveMintError::PendingChart { face },
        PcurveMintError::Escalated {
            half_edge,
            cause: diag(),
            asks: crate::UndecidedPcurve::Gap,
        },
        PcurveMintError::Escalated {
            half_edge,
            cause: diag(),
            asks: crate::UndecidedPcurve::Side,
        },
        PcurveMintError::Escalated {
            half_edge,
            cause: diag(),
            asks: crate::UndecidedPcurve::Interval,
        },
        PcurveMintError::NetStretchUndecided {
            half_edge,
            cause: diag(),
        },
    ];
    v.extend(
        [
            crate::pcurves::SingularMiss::EdgesCoincide,
            crate::pcurves::SingularMiss::TwoNappes,
            crate::pcurves::SingularMiss::CuspCrossed,
            crate::pcurves::SingularMiss::CuspUnsided,
            crate::pcurves::SingularMiss::NoLever,
        ]
        .into_iter()
        .map(|miss| PcurveMintError::SingularTurn { half_edge, miss }),
    );
    v.extend(band_errors().into_iter().map(PcurveMintError::Band));
    v.extend(
        pcurve_certify_errors()
            .into_iter()
            .map(|error| PcurveMintError::Certify { half_edge, error }),
    );
    v
}

fn props_errors() -> Vec<PropsError> {
    vec![
        PropsError::Unimplemented,
        PropsError::KindUnbuilt {
            kind: geom::SurfaceKind::Spheroid,
        },
        PropsError::NotIsoRectangle {
            what: "a trim edge that is not an iso-parameter line",
        },
        PropsError::NappeSpanning,
        PropsError::SphereLoop {
            what: geom_brep::SphereFaceRead::LoopClosed.key(),
        },
        PropsError::ConeLoop {
            what: geom_brep::ConeFaceRead::ApexLoopSweep.key(),
        },
        PropsError::HolesExceedFace,
        PropsError::SenseContradicted,
        PropsError::SenseInverted,
        PropsError::SeamRegionOvercovered { times: 2 },
        PropsError::SeamRegionCoverUnresolved,
        PropsError::SeamRegionSensesDisagree,
        PropsError::RingWoundWithFace,
        PropsError::ChartLoopOpen,
        PropsError::LoopsWindChart,
        PropsError::NotOneChartBranch {
            edge: 2,
            what: "the edge crosses the seam",
        },
        PropsError::DegenerateFace,
        PropsError::OffSurface {
            what: "a rim circle that is not on the cylinder",
        },
        PropsError::SpanUncertified {
            what: geom_brep::RimRead::SpanWinding.key(),
        },
        PropsError::Defect {
            what: geom_brep::RimRead::Level.key(),
        },
        PropsError::Escalated {
            cause: diag(),
            check: geom_brep::props::PropsCheck::Inventory,
        },
        PropsError::QuadratureUnsupported {
            what: "a NURBS face",
        },
        PropsError::WallCostly(geom_brep::patch_bound::TooCostly {
            degrees: (29, 29),
            spans: (2, 1),
        }),
    ]
}

/// Every arm of [`crate::copy_out::CopyOutError`], each nested refusal
/// once per sample of its own roster.
#[cfg(test)]
pub(crate) fn copy_out_errors() -> Vec<crate::copy_out::CopyOutError> {
    use crate::copy_out::CopyOutError as C;
    let he = HalfEdgeKey::default();
    let surface = crate::geometry::SurfaceKey::default();
    let mut v = Vec::new();
    v.extend(certify_errors().into_iter().map(|error| C::Edge {
        edge: EdgeKey::default(),
        error,
    }));
    v.extend(pcurve_certify_errors().into_iter().map(|error| C::Row {
        half_edge: he,
        error,
    }));
    v.extend(
        offset_fit_errors()
            .into_iter()
            .map(|error| C::Approx { surface, error }),
    );
    v.extend(
        [geom::DescribedKind::Offset, geom::DescribedKind::Screw]
            .map(|of| C::ApproxUnfitted { surface, of }),
    );
    v.extend(band_errors().into_iter().map(C::Band));
    v.push(C::OrphanCurve {
        curve: crate::geometry::CurveKey::default(),
    });
    v.extend(pcurve_mint_errors().into_iter().map(|error| C::RowCarrier {
        half_edge: he,
        error,
    }));
    v.push(C::RowOnPendingFace {
        half_edge: he,
        face: FaceKey::default(),
    });
    v
}

fn mass_props_errors() -> Vec<MassPropsError> {
    let face = FaceKey::default();
    let mut v: Vec<MassPropsError> = band_errors()
        .into_iter()
        .map(|error| MassPropsError::Band { error })
        .collect();
    v.extend([
        MassPropsError::RingOnCurvedFace { face },
        MassPropsError::Corrupt {
            what: "a face's loop does not close",
        },
        MassPropsError::BaseUncopied {
            source: Box::new(crate::copy_out::CopyOutError::OrphanCurve {
                curve: crate::geometry::CurveKey::default(),
            }),
        },
        MassPropsError::BaseUncopied {
            source: Box::new(crate::copy_out::CopyOutError::RowOnPendingFace {
                half_edge: crate::entity::HalfEdgeKey::default(),
                face: FaceKey::default(),
            }),
        },
        MassPropsError::BaseUncopied {
            source: Box::new(crate::copy_out::CopyOutError::ApproxUnfitted {
                surface: crate::geometry::SurfaceKey::default(),
                of: geom::DescribedKind::Offset,
            }),
        },
        MassPropsError::NoCarrierEdge {
            edge: EdgeKey::default(),
        },
        MassPropsError::PendingFace {
            face: FaceKey::default(),
        },
        MassPropsError::NoOutline(crate::NoOutline {
            face,
            r#loop: crate::entity::LoopKey::default(),
            vertex: crate::entity::VertexKey::default(),
            undescribed: None,
        }),
        MassPropsError::ResolutionFinerThanEps {
            resolution: 1e-10,
            eps: 1e-9,
        },
        MassPropsError::Budget { readings: 0.5 },
        MassPropsError::EmptyContains,
        MassPropsError::NegativeTolerance {
            tolerance: geom_core::MarginDiag::value(-1e-7),
        },
        MassPropsError::Undetermined {
            volume: (1.0, 1.0),
            change: 6e-9,
            holds_at: crate::HoldsAt::Tolerance(6e-9),
            eps: None,
        },
        MassPropsError::Undetermined {
            volume: (1.0, 1.0),
            change: 6e-9,
            holds_at: crate::HoldsAt::Range {
                lo: 1.0 - 6e-9,
                hi: 1.0 + 6e-9,
            },
            eps: Some(1e-10),
        },
        MassPropsError::Poisoned { cause: diag() },
        MassPropsError::Undecided {
            volume: (-1e-9, 1e-9),
            stop: crate::Stop::Wall,
        },
    ]);
    v.extend(
        props_errors()
            .into_iter()
            .map(|source| MassPropsError::Face { face, source }),
    );
    v
}

/// `cap` reached at a factor of 1, all but a thousand of it spent.
fn cap_met(cap: Cap) -> Capped {
    geom_core::test_support::sample_capped_for_a_refusals_text(cap, 1, cap.size() - 1000)
}

fn offset_fit_errors() -> Vec<OffsetFitError> {
    use geom_brep::offset_meters::{Meter, MeterError};
    use geom_brep::patch_bound::PatchBoundError;
    let zero = zero_verdict;
    let mut v = vec![
        // Both zero-floor stories: a thinness a smaller tolerance
        // decides, and a floor of exactly zero, which none does.
        OffsetFitError::Meter(MeterError::NormalFloor {
            floor: 1e-9,
            speed_lever: 2.0,
            verdict: zero(5e-10),
        }),
        OffsetFitError::Meter(MeterError::NormalFloor {
            floor: 0.0,
            speed_lever: 2.0,
            verdict: zero(0.0),
        }),
        // Both verdicts: a sign-certain fold, and one inside the zero
        // band, whose ending differs.
        OffsetFitError::Meter(MeterError::CurvatureHeadroom {
            reach: 0.5,
            kappa: (2.0, 0.5),
            verdict: Refused::Negative {
                margin: MarginDiag::value(-0.1),
            },
        }),
        OffsetFitError::Meter(MeterError::CurvatureHeadroom {
            reach: 0.5,
            kappa: (2.0, 0.5),
            verdict: zero(5e-10),
        }),
        OffsetFitError::Meter(MeterError::Escalated {
            meter: Meter::NormalFloor,
            source: geom_core::Indeterminate {
                predicate: Meter::NormalFloor.erased(),
                ..diag()
            },
        }),
        OffsetFitError::Fit(geom::curves::fit::FitError::TooFewPoints { have: 2, need: 4 }),
        OffsetFitError::Structure(geom_core::spline::Built::new(
            geom_core::spline::SplineError::DomainInvalid { lo: 1.0, hi: 0.0 },
        )),
        OffsetFitError::InvalidRequest {
            d: 0.0,
            tolerance: 0.0,
        },
        OffsetFitError::NotAnOffset,
        OffsetFitError::NonFiniteSample { uv: (0.5, 0.25) },
        OffsetFitError::IdleAtWall {
            out: cap_met(OFFSET_FIT_SAMPLE_CAP).ran_out(),
            rounds: 6,
            grid: (48, 48),
            achieved: 3e-6,
            tolerance: 1e-6,
            best: geom_brep::BestBound {
                bound: 2e-6,
                grid: (36, 48),
            },
        },
        OffsetFitError::SeedOverCap {
            capped: geom_core::test_support::sample_capped_for_a_refusals_text(
                OFFSET_FIT_SAMPLE_CAP,
                1,
                0,
            ),
            grid: (49, 48),
        },
        OffsetFitError::WallReached {
            capped: cap_met(OFFSET_FIT_SAMPLE_CAP),
            rounds: 6,
            grid: (48, 48),
            achieved: 3e-6,
            tolerance: 1e-6,
            best: geom_brep::BestBound {
                bound: 2e-6,
                grid: (36, 48),
            },
        },
        OffsetFitError::WallReached {
            capped: cap_met(OFFSET_FIT_WORK),
            rounds: 9,
            grid: (40, 32),
            achieved: 3e-6,
            tolerance: 1e-6,
            best: geom_brep::BestBound {
                bound: 2e-6,
                grid: (36, 32),
            },
        },
        OffsetFitError::OpenAtWall {
            capped: cap_met(OFFSET_FIT_SAMPLE_CAP),
            open: (728, 1196),
            rounds: 5,
            grid: (49, 29),
            d: 1e-8,
            tolerance: 1e-6,
        },
        OffsetFitError::BoundNotFinite {
            out: Some(cap_met(OFFSET_FIT_SAMPLE_CAP).ran_out()),
            open: (12, 2000),
            rounds: 6,
            grid: (48, 48),
            d: 0.1,
            tolerance: 1e-6,
            best: Some(geom_brep::BestBound {
                bound: 3e-6,
                grid: (36, 48),
            }),
        },
        OffsetFitError::BoundNotFinite {
            out: Some(cap_met(OFFSET_FIT_SAMPLE_CAP).ran_out()),
            open: (1196, 1196),
            rounds: 6,
            grid: (48, 48),
            d: 1e-9,
            tolerance: 1e-6,
            best: None,
        },
        OffsetFitError::RefinementStalled {
            rounds: 6,
            grid: (48, 48),
            achieved: 3e-6,
            tolerance: 1e-6,
            best: geom_brep::BestBound {
                bound: 2e-6,
                grid: (36, 48),
            },
        },
        OffsetFitError::WindowUnsupported {
            window: geom::ApproxWindow {
                u: (0.0, 1.0),
                v: (0.0, 1.0),
            },
        },
        OffsetFitError::Limb {
            limb: OffsetLimb::HullSup,
            bound: 3e-6,
            tolerance: 1e-6,
        },
        OffsetFitError::Limb {
            limb: OffsetLimb::OnLocus,
            bound: 3e-6,
            tolerance: 1e-6,
        },
        // The mint's: the loop's NaN residual, and its certification
        // sampling the accepted fit above the tolerance.
        OffsetFitError::MintLimb {
            limb: OffsetLimb::OnLocus,
            bound: f64::NAN,
            tolerance: 1e-6,
        },
        OffsetFitError::MintLimb {
            limb: OffsetLimb::OnLocus,
            bound: 3e-6,
            tolerance: 1e-6,
        },
    ];
    // Every patch-bound note is its own sentence, and the enum is
    // fieldless, so its compiler-derived roster is the sample list.
    v.extend(PatchBoundError::iter().map(OffsetFitError::PatchBound));
    v.extend(band_errors().into_iter().map(OffsetFitError::Band));
    v
}

fn census_contacts() -> Vec<CensusContact> {
    let (vertex, edge, face) = (VertexKey::default(), EdgeKey::default(), FaceKey::default());
    vec![
        CensusContact::VertexVertex {
            a: vertex,
            b: vertex,
        },
        CensusContact::VertexOnFace { vertex, face },
        CensusContact::VertexOnEdge { vertex, edge },
        CensusContact::EdgeFacePierce { edge, face },
        CensusContact::EdgeEdgeCross {
            a: edge,
            b: edge,
            side: None,
        },
        CensusContact::EdgeEdgeOverlap { a: edge, b: edge },
        CensusContact::EdgeFaceOverlap { edge, face },
        CensusContact::FaceFaceTangent {
            finding: ContactFinding {
                pair: ContactPair {
                    a: face,
                    b: face,
                    class: GlueClass::Tangent,
                },
            },
        },
        CensusContact::ConformalPatch {
            finding: ContactFinding {
                pair: ContactPair {
                    a: face,
                    b: face,
                    class: GlueClass::Rest,
                },
            },
        },
    ]
}

fn stale_declarations() -> Vec<StaleDeclaration> {
    let (vertex, face) = (VertexKey::default(), FaceKey::default());
    vec![
        StaleDeclaration::VertexVertex {
            a: vertex,
            b: vertex,
        },
        StaleDeclaration::VertexOnFace { vertex, face },
        StaleDeclaration::VertexOnEdge {
            vertex,
            edge: EdgeKey::default(),
        },
        StaleDeclaration::EdgeEdge {
            a: EdgeKey::default(),
            b: EdgeKey::default(),
        },
        StaleDeclaration::EdgeFace {
            edge: EdgeKey::default(),
            face,
        },
        StaleDeclaration::Patch {
            face_a: face,
            face_b: face,
        },
    ]
}

fn ring_contacts() -> Vec<RingContact> {
    let (vertex, edge) = (VertexKey::default(), EdgeKey::default());
    vec![
        RingContact::Vertex {
            ring_vertex: vertex,
            outer_vertex: vertex,
        },
        RingContact::VertexOnEdge {
            ring_vertex: vertex,
            outer_edge: edge,
        },
        RingContact::Edge {
            ring_edge: edge,
            outer_edge: edge,
        },
        RingContact::OuterVertexOnEdge {
            outer_vertex: vertex,
            ring_edge: edge,
        },
        RingContact::EdgesMeet {
            ring_edge: edge,
            outer_edge: edge,
        },
    ]
}

fn ring_pair_contacts() -> Vec<RingPairContact> {
    let (vertex, edge) = (VertexKey::default(), EdgeKey::default());
    vec![
        RingPairContact::Vertex {
            ring_vertex: vertex,
            other_vertex: vertex,
        },
        RingPairContact::VertexOnEdge {
            ring_vertex: vertex,
            other_edge: edge,
        },
        RingPairContact::Edge {
            ring_edge: edge,
            other_edge: edge,
        },
        RingPairContact::OtherVertexOnEdge {
            other_vertex: vertex,
            ring_edge: edge,
        },
        RingPairContact::EdgesMeet {
            ring_edge: edge,
            other_edge: edge,
        },
    ]
}

/// `arm/Variant`, the variant read off the nested value's `Debug`.
fn label<T: core::fmt::Debug>(arm: &str, nested: &T) -> String {
    let debug = format!("{nested:?}");
    let head: String = debug
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    format!("{arm}/{head}")
}

/// `arm/Curved/Loop/Variant`: [`label`] read down the arms that carry a
/// solid or loop refusal whole, and down to an off-plane loop's cause,
/// so each carried refusal gets its own label.
fn path_label<T: core::fmt::Debug>(arm: &str, nested: &T) -> String {
    let debug = format!("{nested:?}");
    let mut path = arm.to_owned();
    let mut rest = debug.as_str();
    loop {
        let head: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        path = format!("{path}/{head}");
        match rest[head.len()..].strip_prefix('(') {
            Some(inner) if matches!(head.as_str(), "Curved" | "Loop") => rest = inner,
            // An escalation's ending differs by its decision, how its
            // reading stood, and its margin's kind.
            _ if head == "Escalated" && rest.contains("escalation: ") => {
                let field = |name: &str| {
                    rest.split_once(name)
                        .map_or("", |(_, tail)| tail.split([',', ' ']).next().unwrap_or(""))
                };
                let decision = rest
                    .split_once("decision: ")
                    .and_then(|(_, tail)| tail.split_once(", escalation"))
                    .map_or("", |(d, _)| d);
                let kind = rest.split_once("margin: ").map_or("", |(_, tail)| {
                    tail.split(|c: char| !c.is_alphanumeric())
                        .next()
                        .unwrap_or("")
                });
                return format!("{path}/{decision}/{}/{kind}", field("escalation: "));
            }
            // An off-plane loop's refusals differ by cause alone.
            _ if head == "OffPlane" => match rest.split_once("cause: ") {
                Some((_, cause)) => rest = cause,
                None => return path,
            },
            _ => return path,
        }
    }
}

/// Every [`ValidationError`] shape the viewer can draw, each with a
/// short label naming the arm and the nested variant it carries (the
/// module docs).
#[must_use]
pub fn validation_error_samples() -> Vec<(String, ValidationError)> {
    let face = FaceKey::default();
    let edge = EdgeKey::default();
    let vertex = VertexKey::default();
    let he = HalfEdgeKey::default();
    let loop_ = LoopKey::default();
    // A second loop, for the findings that name two.
    let other_loop = LoopKey::from(slotmap::KeyData::from_ffi(1));
    let shell = ShellKey::default();
    let solid = SolidKey::default();
    let point = PointKey::default();
    let pair = CensusSubject::FacePair(face, face);
    let mut s: Vec<(String, ValidationError)> = Vec::new();

    // Tiers 1 and 2: the body's own structure.
    for e in [
        ValidationError::DanglingTopology {
            from: EntityId::Solid(solid),
            to: EntityId::Shell(shell),
        },
        ValidationError::DanglingGeometry {
            from: EntityId::Vertex(vertex),
            to: GeomRef::Point(point),
        },
        ValidationError::DanglingDescription {
            from: GeomRef::Point(point),
            to: GeomRef::Point(point),
        },
        ValidationError::NextPrevMismatch { half_edge: he },
        ValidationError::LoopCycleOverrun { loop_ },
        ValidationError::ParentLoopMismatch {
            half_edge: he,
            owner: loop_,
        },
        ValidationError::UnreachableHalfEdge { half_edge: he },
        ValidationError::EdgeHalvesIdentical { edge },
        ValidationError::EdgeSlotBackpointerMismatch {
            edge,
            half_edge: he,
        },
        ValidationError::HalfEdgeUnclaimed { half_edge: he },
        ValidationError::HalfEdgeMultiplyClaimed {
            half_edge: he,
            claims: 2,
        },
        ValidationError::EdgeNotAntiparallel { edge },
        ValidationError::EmanatingStartMismatch {
            vertex,
            emanating: he,
        },
        ValidationError::EmptyLoopVertexWithEmanating {
            vertex,
            empty_loops: 1,
        },
        ValidationError::LoneVertexWithIncidence {
            vertex,
            incident: 2,
        },
        ValidationError::VertexOrbitOverrun { vertex },
        ValidationError::OrbitForeignMember {
            vertex,
            half_edge: he,
        },
        ValidationError::SplitVertexOrbit {
            vertex,
            orbit: 2,
            incident: 4,
        },
        ValidationError::OuterListedAsRing { face },
        ValidationError::BackPointerMismatch {
            child: EntityId::Loop(loop_),
            stored: EntityId::Face(face),
            owner: EntityId::Face(face),
        },
        ValidationError::OrphanEntity {
            entity: EntityId::Vertex(vertex),
        },
        ValidationError::MultiplyOwned {
            child: EntityId::Shell(shell),
            owners: 2,
        },
        ValidationError::OrphanGeometry {
            geometry: GeomRef::Point(point),
        },
        ValidationError::SolidWithoutShells { solid },
        ValidationError::ShellWithoutFaces { shell },
        ValidationError::EdgeAcrossShells {
            edge,
            shell_plus: shell,
            shell_minus: shell,
        },
        ValidationError::MissingProvenance {
            entity: EntityId::Face(face),
        },
        ValidationError::LeakedProvenance {
            entity: EntityId::Face(face),
        },
        ValidationError::ScaffoldingEmptyLoop { loop_ },
        ValidationError::ScaffoldingStrutVertex { vertex },
        ValidationError::ShellDisconnected {
            shell,
            components: 2,
        },
        ValidationError::NoCarrierShared {
            curve: CurveKey::default(),
            edges: 2,
        },
        ValidationError::LeakedNullFaceRecord { face },
        ValidationError::StaleNullFaceLoop {
            face,
            named_loop: loop_,
        },
        ValidationError::StaleNullFaceOwnership {
            face,
            named_loop: loop_,
        },
        ValidationError::NoCarrierAtRest { edge },
        ValidationError::NullFaceAtRest { face },
        // Tier 3 arms that carry nothing nested.
        ValidationError::UncertifiableSurface { face },
        ValidationError::PoisonedSurfaceDescription { face },
        ValidationError::ScrewCertification {
            face,
            error: geom_brep::ScrewFitError::Strays {
                bound: 2.0e-9,
                tolerance: 1.0e-9,
                cause: geom::surfaces::screw_fit::StrayCause::Fit,
            },
        },
        ValidationError::ApproxLaneUnsupported {
            face,
            of: geom::DescribedKind::Offset,
            scalar: "interval",
        },
        ValidationError::ApproxLaneUnsupported {
            face,
            of: geom::DescribedKind::Screw,
            scalar: "dual",
        },
        ValidationError::SheetApexReached {
            face,
            point: geom_brep::chart_singularity::Singularity::SheetApexUp,
        },
        ValidationError::DescriptionNotAdjacent { edge },
        ValidationError::PlanarFaceResidual { face, vertex },
        ValidationError::PlanarBoundaryResidual { face, edge },
        ValidationError::TransverseNotIntrinsic { edge },
        ValidationError::MixedDihedral {
            edge,
            stations: geom_brep::MixedStations::Class {
                transverse: 3,
                smooth: 4,
            },
        },
        ValidationError::ScaffoldAtRest { edge },
        ValidationError::JoinableVertexAtRest { vertex },
        ValidationError::JoinUndecidedAtRest {
            undecided: crate::boolean::JoinUndecided {
                vertex,
                reading: crate::boolean::JoinReading::Regularity(diag()),
            },
        },
        ValidationError::JoinUndecidedAtRest {
            undecided: crate::boolean::JoinUndecided {
                vertex,
                reading: crate::boolean::JoinReading::ChartClass(
                    geom_brep::IsoFamilyRefusal::Undecided(diag()),
                ),
            },
        },
        ValidationError::MergeableFacesAtRest {
            edge,
            faces: [face, face],
        },
        ValidationError::MergeUndecidedAtRest {
            edge,
            refusal: Box::new(crate::merge_faces::MergeCoplanarError::Escalated {
                decision: crate::merge_faces::MergeDecision::NeighbourCoincidence,
                diag: diag(),
            }),
        },
        ValidationError::MergeUndecidedAtRest {
            edge,
            refusal: Box::new(crate::merge_faces::MergeCoplanarError::PairExtentUnread { face }),
        },
        ValidationError::TangentNotIntrinsic { edge },
        ValidationError::LaminaWedge { edge },
        ValidationError::NoDihedralArm {
            edge,
            verdict: zero_verdict(0.0),
        },
        ValidationError::LoopRoleInverted {
            face,
            r#loop: loop_,
        },
        ValidationError::LoopTurnUncertified {
            face,
            r#loop: loop_,
        },
        ValidationError::LoopEnclosesNothing {
            face,
            r#loop: loop_,
        },
        ValidationError::CurvedSenseInverted { face },
        ValidationError::SeamRegionOvercovered { face, times: 2 },
        ValidationError::SeamRegionCoverUnresolved { face },
        ValidationError::TorusFaceOutsideItsLoops { face },
        ValidationError::ChartSingularityNotAVertex {
            face,
            point: geom_brep::chart_singularity::Singularity::North,
            lies: crate::SingularityLies::Interior,
        },
        ValidationError::ChartSingularityNotAVertex {
            face,
            point: geom_brep::chart_singularity::Singularity::Apex,
            lies: crate::SingularityLies::InsideEdge { edge },
        },
        ValidationError::ChartSingularityUndecided {
            face,
            point: geom_brep::chart_singularity::Singularity::South,
            reading: geom_brep::chart_singularity::Undecided::Boundary(diag()),
        },
        ValidationError::ChartSingularityUndecided {
            face,
            point: geom_brep::chart_singularity::Singularity::North,
            reading: geom_brep::chart_singularity::Undecided::Side(
                geom_brep::chart_singularity::SideUnread::Banded(diag()),
            ),
        },
        ValidationError::WrapTipOffChartSingularity {
            face,
            edge,
            tip: vertex,
        },
        ValidationError::WrapTipUndecided {
            face,
            edge,
            tip: vertex,
            cause: diag(),
        },
        ValidationError::WrapTipWithoutChartSingularity {
            face,
            edge,
            tip: vertex,
        },
        ValidationError::NegativeVolume { solid },
        ValidationError::SliverInsideOut { solid },
        ValidationError::RingOutsideOuter {
            face,
            ring: loop_,
            ring_vertex: vertex,
        },
        ValidationError::RingInsideRing {
            face,
            ring: loop_,
            other: other_loop,
            ring_vertex: vertex,
        },
        ValidationError::CycleOffFaceSide {
            face,
            at: vertex,
            other: edge,
        },
        ValidationError::CycleSideUndecided {
            face,
            at: vertex,
            other: edge,
            source: diag(),
        },
        ValidationError::FaceRegionUnbuilt {
            face,
            kind: geom::SurfaceKind::Spheroid,
        },
        ValidationError::RingWoundWithFace { face, ring: loop_ },
        ValidationError::LoopsNotShownApart {
            face,
            loops: [loop_, other_loop],
        },
        ValidationError::LoopPlaceUnread {
            face,
            boundary: loop_,
        },
        ValidationError::EssentialCyclesUnpaired { face, essential: 1 },
        ValidationError::PinchCornerCrossed { face, vertex, edge },
        ValidationError::LoopCrossesItself {
            face,
            r#loop: loop_,
            parts: [crate::Cell::Vertex(vertex), crate::Cell::Edge(edge)],
        },
        ValidationError::CensusLaneUnsupported { subject: pair },
        ValidationError::InstanceInterference {
            outer: solid,
            inner: solid,
            witness: vertex,
        },
        ValidationError::SameSideInterference { a: face, b: face },
        ValidationError::TouchInterference {
            a: crate::Cell::Vertex(vertex),
            b: crate::Cell::Face(face),
            witness: "(0.0, 2.0, 0.5)".to_owned(),
        },
        ValidationError::CuspEdgesMissing {
            a: face,
            b: face,
            witness: "(0.0, 2.0, 0.5)".to_owned(),
        },
    ] {
        s.push((label("", &e).trim_start_matches('/').to_owned(), e));
    }
    // A part's material on both sides of a face: each ruling that says
    // so, the senses' row and mixed sides.
    for ruling in tangent_rulings().into_iter().filter(|r| {
        matches!(
            r,
            TangentRuling::Row {
                row: TangentRow::SensesAligned,
                ..
            } | TangentRuling::SidesMixed { .. }
        )
    }) {
        s.push((
            label("MaterialOnBothSides", &ruling),
            ValidationError::MaterialOnBothSides {
                a: face,
                b: face,
                witness: "(0.0, 2.0, 0.5)".to_owned(),
                ruling,
            },
        ));
    }

    // A surface datum, poisoned: every datum.
    for datum in geom::SurfaceDatum::iter() {
        let kind = geom::SurfaceKind::Torus;
        s.push((
            label("PoisonedSurfaceDatum", &datum),
            ValidationError::PoisonedSurfaceDatum { face, kind, datum },
        ));
    }

    // A carrier datum, poisoned: every datum.
    for datum in geom::CurveDatum::iter() {
        let kind = geom::CurveKind::Ellipse;
        s.push((
            label("PoisonedCurveDatum", &datum),
            ValidationError::PoisonedCurveDatum { edge, kind, datum },
        ));
    }

    // A crease in a spline's knots: each chart axis, and a carrier.
    for axis in [geom_brep::ChartAxis::U, geom_brep::ChartAxis::V] {
        s.push((
            label("CreasedSurface", &axis),
            ValidationError::CreasedSurface {
                face,
                axis,
                knot: 0.5,
                multiplicity: 2,
                degree: 2,
            },
        ));
    }
    s.push((
        "CreasedCurve".into(),
        ValidationError::CreasedCurve {
            edge,
            knot: 0.5,
            multiplicity: 1,
            degree: 1,
        },
    ));

    // Tier 3 arms that render something nested: one sample per variant.
    for error in band_errors() {
        s.push((label("Band", &error), ValidationError::Band { error }));
    }
    for (name, why) in [
        ("NoOneRegion", crate::CurvedSideWhy::NoOneRegion),
        (
            "RanOut",
            crate::CurvedSideWhy::RanOut(cap_met(crate::spline_trim::side::PIECES).ran_out()),
        ),
        ("Unlifted", crate::CurvedSideWhy::Unlifted),
        ("BothPoles", crate::CurvedSideWhy::BothPoles),
        (
            "Chain",
            crate::CurvedSideWhy::Chain(crate::pcurves::SplineTrimGap::NoClosedLift),
        ),
    ] {
        s.push((
            format!("CurvedSideUnread/{name}"),
            ValidationError::CurvedSideUnread {
                face: crate::entity::FaceKey::default(),
                why,
            },
        ));
    }
    s.push((
        "OutsideSessionBox".into(),
        ValidationError::OutsideSessionBox {
            walls: past_walls(&[(0, -2.5e3)]),
        },
    ));
    s.push((
        "PastRoundingReach".into(),
        ValidationError::PastRoundingReach {
            face: crate::entity::FaceKey::default(),
            edge: None,
            past: past_reach(),
        },
    ));
    s.push((
        "SessionBoxUnshown".into(),
        ValidationError::SessionBoxUnshown {
            walls: past_walls(&[(1, -75.0), (4, -3.0)]),
        },
    ));
    for (label, why, cause) in session_box_uncovered_causes() {
        s.push((
            format!("SessionBoxUncovered({label})"),
            ValidationError::SessionBoxUncovered {
                face: crate::entity::FaceKey::default(),
                why,
                cause,
            },
        ));
    }
    s.push((
        "Unmovable".into(),
        ValidationError::Unmovable {
            found: "a null scaffold",
        },
    ));
    for error in offset_fit_errors() {
        s.push((
            label("ApproxCertification", &error),
            ValidationError::ApproxCertification { face, error },
        ));
    }
    for error in certify_errors() {
        let l = match &error {
            CertifyError::PlaneNurbs(r) => label("EdgeCertification/PlaneNurbs", r),
            CertifyError::AnalyticRung3(r) => label("EdgeCertification/AnalyticRung3", r),
            other => label("EdgeCertification", other),
        };
        s.push((l, ValidationError::EdgeCertification { edge, error }));
    }
    for cause in diags() {
        let m = label("", &cause.margin);
        for (arm, e) in [
            (
                "PlanarFaceEscalated",
                ValidationError::PlanarFaceEscalated {
                    face,
                    vertex,
                    cause,
                },
            ),
            (
                "PlanarBoundaryEscalated",
                ValidationError::PlanarBoundaryEscalated { face, edge, cause },
            ),
            (
                "RingContactEscalated",
                ValidationError::RingContactEscalated {
                    face,
                    ring: loop_,
                    source: cause,
                },
            ),
            (
                "RingPairContactEscalated",
                ValidationError::RingPairContactEscalated {
                    face,
                    ring: loop_,
                    other: loop_,
                    source: cause,
                },
            ),
            (
                "PinchCornerEscalated",
                ValidationError::PinchCornerEscalated {
                    face,
                    vertex,
                    source: cause,
                },
            ),
            (
                "LoopSelfMeetingUndecided",
                ValidationError::LoopSelfMeetingUndecided {
                    face,
                    r#loop: loop_,
                    parts: [crate::Cell::Edge(edge); 2],
                    why: crate::SelfMeetingUnread::Escalated(cause),
                },
            ),
            (
                "LoopTurnUndecided/Together",
                ValidationError::LoopTurnUndecided {
                    face,
                    r#loop: loop_,
                    unread: crate::LoopTurnUnread {
                        why: crate::LoopTurnWhy::Together([crate::LoopTurnEdge::Edge(edge); 2]),
                        gap: cause,
                    },
                },
            ),
            (
                "LoopTurnUndecided/Thin",
                ValidationError::LoopTurnUndecided {
                    face,
                    r#loop: loop_,
                    unread: crate::LoopTurnUnread {
                        why: crate::LoopTurnWhy::Thin,
                        gap: cause,
                    },
                },
            ),
            (
                "LoopTurnUndecided/Crosses",
                ValidationError::LoopTurnUndecided {
                    face,
                    r#loop: loop_,
                    unread: crate::LoopTurnUnread {
                        why: crate::LoopTurnWhy::Crosses,
                        gap: cause,
                    },
                },
            ),
            (
                "CurvedSideUnread/NotFound",
                ValidationError::CurvedSideUnread {
                    face,
                    why: crate::CurvedSideWhy::NotFound(cause),
                },
            ),
            (
                "TiedVertexUnread",
                ValidationError::TiedVertexUnread {
                    vertex,
                    edges: [edge, edge],
                    cause: crate::TieRefused::InBand(cause),
                },
            ),
            (
                "EdgeAlongFaceUnread",
                ValidationError::EdgeAlongFaceUnread {
                    vertex,
                    edge,
                    face,
                    cause: crate::AlongRefused::InBand(cause),
                },
            ),
            (
                "CensusEscalated",
                ValidationError::CensusEscalated {
                    a: EntityId::Face(face),
                    b: EntityId::Edge(edge),
                    cause,
                },
            ),
        ] {
            s.push((format!("{arm}{m}"), e));
        }
        for check in [
            WedgeCheck::Normal,
            WedgeCheck::Image,
            WedgeCheck::Span,
            WedgeCheck::Kind(geom::SurfaceKind::Spheroid),
            WedgeCheck::Arm,
            WedgeCheck::Dihedral,
            WedgeCheck::Sign,
            WedgeCheck::SecondOrder,
            WedgeCheck::MaterialPairing,
            WedgeCheck::MaterialSide,
        ] {
            s.push((
                format!("SliverDihedral/{check:?}{m}"),
                ValidationError::SliverDihedral { edge, check, cause },
            ));
        }
    }
    for source in mass_props_errors() {
        let l = match &source {
            MassPropsError::Face { source, .. } => label("VolumeUncomputable/Face", source),
            MassPropsError::BaseUncopied { source } => {
                label("VolumeUncomputable/BaseUncopied", &**source)
            }
            other => label("VolumeUncomputable", other),
        };
        s.push((l, ValidationError::VolumeUncomputable { solid, source }));
    }
    for finding in pcurve_mint_errors() {
        let l = match &finding {
            PcurveMintError::Certify { error, .. } => label("Pcurve/Certify", error),
            other => label("Pcurve", other),
        };
        s.push((l, ValidationError::Pcurve { finding }));
    }
    for contact in ring_contacts() {
        s.push((
            label("RingMeetsOuter", &contact),
            ValidationError::RingMeetsOuter {
                face,
                ring: loop_,
                contact,
            },
        ));
    }
    for contact in ring_pair_contacts() {
        s.push((
            label("RingMeetsRing", &contact),
            ValidationError::RingMeetsRing {
                face,
                ring: loop_,
                other: loop_,
                contact,
            },
        ));
    }
    for source in contain_errors() {
        s.push((
            path_label("RingNestingUndecided", &source),
            ValidationError::RingNestingUndecided {
                face,
                ring: loop_,
                source: source.clone(),
            },
        ));
        s.push((
            path_label("RingPairNestingUndecided", &source),
            ValidationError::RingPairNestingUndecided {
                face,
                ring: loop_,
                other: other_loop,
                source,
            },
        ));
    }
    // Check 10: both rendered magnitudes, the doubled count and the
    // negative one.
    for (winding, bounded) in [(1, 2), (0, -1)] {
        s.push((
            format!("ShellWinding/{bounded}"),
            ValidationError::ShellWinding {
                solid,
                shell: ShellKey::default(),
                winding,
                bounded,
            },
        ));
    }
    s.push((
        "SolidOuterShells".to_owned(),
        ValidationError::SolidOuterShells { solid, outer: 2 },
    ));
    s.push((
        "VolumeSignUnresolved".to_owned(),
        ValidationError::VolumeSignUnresolved {
            solid,
            limit: crate::props::SignLimit::Quadrature,
            volume: Some((-1e-9, 1e-9)),
        },
    ));
    s.push((
        "ShellRoleUndecided".to_owned(),
        ValidationError::ShellRoleUndecided {
            solid,
            error: crate::ShellClassifyError::Escalated {
                shell: ShellKey::default(),
                source: Indeterminate {
                    margin: geom_core::MarginDiag::enclosure(-1e-12, 1e-12),
                    ..diag()
                },
            },
        },
    ));
    s.push((
        "OrientationUndecided".to_owned(),
        ValidationError::OrientationUndecided {
            solid,
            reading: crate::OrientationUnread::Volume {
                margin: None,
                aimed: 0,
                set_aside: Vec::new(),
            },
        },
    ));

    // The payload arms of the findings above whose standing reads them,
    // one sample each, so the agreement row (`finish::standing_tests`)
    // reads every arm.
    let shell = ShellKey::default();
    let aimed_pair = || {
        Box::new(crate::side_reader::AimedPair {
            shell,
            aimed: face,
            aim: "(0.5, 0.5, 0.5)".to_owned(),
            near: face,
            far: face,
            gap: diag(),
        })
    };
    for error in [
        crate::ShellClassifyError::Escalated {
            shell,
            source: diag(),
        },
        crate::ShellClassifyError::RayInBand {
            shell,
            pair: aimed_pair(),
        },
        crate::ShellClassifyError::ZeroVolume {
            shell,
            verdict: Classified {
                margin: MarginDiag::value(0.0),
                band: band(),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
        },
        crate::ShellClassifyError::SignUnresolved {
            shell,
            limit: crate::props::SignLimit::Quadrature,
        },
        crate::ShellClassifyError::Props {
            shell,
            source: MassPropsError::RingOnCurvedFace { face },
        },
        crate::ShellClassifyError::Band {
            error: band_errors()[0],
        },
    ] {
        s.push((
            label("ShellRoleUndecided", &error),
            ValidationError::ShellRoleUndecided { solid, error },
        ));
    }
    // `OrientationUnread::Ray` and `ShellClassifyError::Ray` are sampled
    // by no row here: `scripts/gates/engine-leaves.sh` reads a `::Ray`
    // path as the splitting engine's `LoopDecision::Ray`. Each delegates
    // to `PointInSolidError::refusal`.
    // A tie's causes, each named by it, so a row can name one cause.
    for (name, cause) in [
        ("Unread", crate::TieRefused::Unread),
        ("CurveAlike", crate::TieRefused::CurveAlike),
        (
            "Narrow(Zero)",
            crate::TieRefused::Narrow(crate::TieGap::Zero),
        ),
        (
            "Narrow(InBand)",
            crate::TieRefused::Narrow(crate::TieGap::InBand(diag())),
        ),
    ] {
        s.push((
            format!("TiedVertexUnread/{name}"),
            ValidationError::TiedVertexUnread {
                vertex,
                edges: [edge, edge],
                cause,
            },
        ));
        s.push((
            format!("LoopSelfMeetingUndecided/Tied/{name}"),
            ValidationError::LoopSelfMeetingUndecided {
                face,
                r#loop: crate::LoopKey::default(),
                parts: [crate::Cell::Vertex(vertex), crate::Cell::Edge(edge)],
                why: crate::SelfMeetingUnread::Tied(cause),
            },
        ));
    }
    for (name, cause) in [
        ("Unread", crate::AlongRefused::Unread),
        ("Flat", crate::AlongRefused::Flat),
        ("NeverClear", crate::AlongRefused::NeverClear),
    ] {
        s.push((
            format!("EdgeAlongFaceUnread/{name}"),
            ValidationError::EdgeAlongFaceUnread {
                vertex,
                edge,
                face,
                cause,
            },
        ));
    }
    s.push((
        "LoopSelfMeetingUndecided/Unsided".to_string(),
        ValidationError::LoopSelfMeetingUndecided {
            face,
            r#loop: crate::LoopKey::default(),
            parts: [crate::Cell::Vertex(vertex), crate::Cell::Edge(edge)],
            why: crate::SelfMeetingUnread::Unsided,
        },
    ));
    for why in [
        geom_brep::curve_pair::PartsUnread::NoNet,
        geom_brep::curve_pair::PartsUnread::Loose,
        geom_brep::curve_pair::PartsUnread::TurnsBack,
        geom_brep::curve_pair::PartsUnread::ShortPart,
    ] {
        s.push((
            format!("LoopSelfMeetingUndecided/NoParts/{why:?}"),
            ValidationError::LoopSelfMeetingUndecided {
                face,
                r#loop: crate::LoopKey::default(),
                parts: [crate::Cell::Edge(edge); 2],
                why: crate::SelfMeetingUnread::NoParts(why),
            },
        ));
    }
    let reading = crate::OrientationUnread::Pair(aimed_pair());
    s.push((
        label("OrientationUndecided", &reading),
        ValidationError::OrientationUndecided { solid, reading },
    ));
    s.push((
        "NoDihedralArm/Negative".to_owned(),
        ValidationError::NoDihedralArm {
            edge,
            verdict: negative_verdict(-1e-6),
        },
    ));
    for stations in [
        geom_brep::MixedStations::Sign {
            convex: 2,
            concave: 1,
        },
        geom_brep::MixedStations::Pairing {
            aligned: 2,
            opposed: 1,
        },
        geom_brep::MixedStations::End { cusp: 1, slit: 2 },
        geom_brep::MixedStations::Contrary { crossing: false },
    ] {
        s.push((
            label("MixedDihedral", &stations),
            ValidationError::MixedDihedral { edge, stations },
        ));
    }
    for reading in [
        geom_brep::chart_singularity::Undecided::Side(
            geom_brep::chart_singularity::SideUnread::Straddle,
        ),
        geom_brep::chart_singularity::Undecided::SplineSide,
    ] {
        s.push((
            label("ChartSingularityUndecided", &reading),
            ValidationError::ChartSingularityUndecided {
                face,
                point: geom_brep::chart_singularity::Singularity::North,
                reading,
            },
        ));
    }
    for refusal in [
        crate::merge_faces::MergeCoplanarError::InputNotClosed { errors: Vec::new() },
        crate::merge_faces::MergeCoplanarError::ResultNotClosed { errors: Vec::new() },
        crate::merge_faces::MergeCoplanarError::GroupNotClosed { errors: Vec::new() },
        crate::merge_faces::MergeCoplanarError::PoisonedSurfaceDescription { face },
        crate::merge_faces::MergeCoplanarError::UnsupportedConfiguration { edge },
        crate::merge_faces::MergeCoplanarError::PeriodClosure { edge },
        crate::merge_faces::MergeCoplanarError::CapWithNoVertex { edge },
        crate::merge_faces::MergeCoplanarError::WithheldRunNotWhole { face },
        crate::merge_faces::MergeCoplanarError::NeighbourNetsUndecided {
            faces: [face, face],
            why: geom_brep::one_net::NetsUndecided::NoBasis,
        },
        crate::merge_faces::MergeCoplanarError::Band {
            error: band_errors()[0],
        },
        crate::merge_faces::MergeCoplanarError::Pcurve {
            source: PcurveMintError::Unminted { face },
        },
        crate::merge_faces::MergeCoplanarError::KeptBoundaryMixed {
            face,
            edge,
            stations: None,
        },
        crate::merge_faces::MergeCoplanarError::KeptBoundaryOffFace {
            face,
            edge,
            diag: diag(),
        },
    ] {
        s.push((
            label("MergeUndecidedAtRest", &refusal),
            ValidationError::MergeUndecidedAtRest {
                edge,
                refusal: Box::new(refusal),
            },
        ));
    }

    // Tier 3′: the census.
    for contact in census_contacts() {
        let witness = match contact {
            CensusContact::ConformalPatch { .. } => {
                crate::census::CONFORMAL_REGION_WITNESS.to_owned()
            }
            _ => "(0.4375, 0.5, 0.25)".to_owned(),
        };
        s.push((
            label("UnrecordedContact", &contact),
            ValidationError::UnrecordedContact {
                contact,
                witness,
                margin: Some(geom_core::MarginDiag::value(0.0)),
            },
        ));
    }
    for declaration in stale_declarations() {
        s.push((
            label("StaleContactDeclaration", &declaration),
            ValidationError::StaleContactDeclaration { declaration },
        ));
    }
    // Every verdict a face–face record is contradicted by, each fact its
    // sentence states.
    for (i, verdict) in contact_verdicts().into_iter().enumerate() {
        let class = match verdict {
            ContactVerdict::Rest(_) => GlueClass::Rest,
            ContactVerdict::NotTangent { .. } | ContactVerdict::Tangent(_) => GlueClass::Tangent,
        };
        s.push((
            format!("{}/{i}", label("ContactContradicted", &verdict)),
            ValidationError::ContactContradicted {
                record: ContactPair {
                    a: face,
                    b: face,
                    class,
                },
                verdict,
            },
        ));
    }
    let mut causes: Vec<(String, CensusUnsupportedCause)> = Vec::new();
    for e in chart_region_errors() {
        causes.push((
            label("CensusUnsupported/ChartRegion", &e),
            CensusUnsupportedCause::ChartRegion(e),
        ));
    }
    for e in contact_refusals() {
        causes.push((
            label("CensusUnsupported/ContactLane", &e),
            CensusUnsupportedCause::ContactLane(e),
        ));
    }
    for e in contain_errors() {
        causes.push((
            path_label("CensusUnsupported/Containment", &e),
            CensusUnsupportedCause::Containment(e),
        ));
    }
    causes.push((
        "CensusUnsupported/FaceUnboundable".to_owned(),
        CensusUnsupportedCause::FaceUnboundable,
    ));
    for why in edge_tangent_reasons() {
        causes.push((
            format!("CensusUnsupported/CurvedEdge/{why:?}"),
            CensusUnsupportedCause::CurvedEdge(why),
        ));
    }
    for why in [
        MeetFault::Unsettled(geom_brep::roots::Unsettled::Exhausted),
        MeetFault::Unsettled(geom_brep::roots::Unsettled::AtApex),
        MeetFault::Unsettled(geom_brep::roots::Unsettled::Crease),
        MeetFault::Unwalked(geom::PieceWalkRefusal::Exhausted),
        MeetFault::Unwalked(geom::PieceWalkRefusal::Unbounded),
        MeetFault::Unsupported {
            pose: "one curve whose two runs read square to each other",
        },
    ]
    .into_iter()
    .filter_map(geom_brep::curve_pair::MeetUnread::of)
    {
        causes.push((
            format!("CensusUnsupported/Meeting/{why:?}"),
            CensusUnsupportedCause::Meeting(why),
        ));
        s.push((
            format!("LoopSelfMeetingUndecided/{why:?}"),
            ValidationError::LoopSelfMeetingUndecided {
                face,
                r#loop: crate::LoopKey::default(),
                parts: [crate::Cell::Edge(edge); 2],
                why: crate::SelfMeetingUnread::Unread(why),
            },
        ));
        s.push((
            format!("RingContactUnread/{why:?}"),
            ValidationError::RingContactUnread {
                face,
                ring: crate::LoopKey::default(),
                why,
            },
        ));
        s.push((
            format!("RingPairContactUnread/{why:?}"),
            ValidationError::RingPairContactUnread {
                face,
                ring: crate::LoopKey::default(),
                other: crate::LoopKey::default(),
                why,
            },
        ));
    }
    for (l, cause) in causes {
        // The subject each cause is raised on: a face pair for the
        // chart-region and contact lanes, one face alone for the box, and
        // the cell that did not read, of the pair it was read for, for the
        // rest.
        let (e, f) = (
            EntityId::Edge(crate::entity::EdgeKey::default()),
            EntityId::Face(face),
        );
        let subject = match cause {
            CensusUnsupportedCause::ChartRegion(_) | CensusUnsupportedCause::ContactLane(_) => pair,
            CensusUnsupportedCause::FaceUnboundable => CensusSubject::Entity(f),
            CensusUnsupportedCause::Containment(_) => CensusSubject::CellOfPair {
                cell: f,
                a: e,
                b: f,
            },
            CensusUnsupportedCause::CurvedEdge(_) | CensusUnsupportedCause::Meeting(_) => {
                CensusSubject::CellOfPair {
                    cell: e,
                    a: e,
                    b: f,
                }
            }
        };
        if let CensusUnsupportedCause::CurvedEdge(_) = cause {
            // The cell may be neither of the pair's: an edge on the
            // boundary of the face the vertex is read against.
            let subject = CensusSubject::CellOfPair {
                cell: e,
                a: EntityId::Vertex(crate::entity::VertexKey::default()),
                b: f,
            };
            let cause = cause.clone();
            s.push((
                format!("{l}/on a face's boundary"),
                ValidationError::CensusUnsupported { subject, cause },
            ));
        }
        s.push((l, ValidationError::CensusUnsupported { subject, cause }));
    }
    // Every `what` the backstop raises, on the pair kind its arm raises
    // it on (`Undecided` is their one source).
    let carried =
        crate::LoopDecision::ALL.map(|decision| Undecided::WitnessTooClose(Some(decision)));
    // Every touch reason the backstop waits on, each edge-tangent reason
    // its own (`Undecided::iter` yields one touch, the default).
    let touches = touch_reasons()
        .filter(|why| !matches!(why, crate::link::TouchUnread::Corrupt))
        .chain(
            edge_tangent_reasons()
                .into_iter()
                .map(crate::link::TouchUnread::EdgeTangent),
        )
        .map(Undecided::Touch);
    for why in Undecided::iter()
        .filter(|why| !matches!(why, Undecided::Touch(_)))
        .chain(carried)
        .chain(touches)
    {
        let (a, b) = if why.on_faces() {
            (EntityId::Face(face), EntityId::Face(face))
        } else {
            (EntityId::Solid(solid), EntityId::Solid(solid))
        };
        s.push((
            format!("CensusUndecidable/{why:?}"),
            ValidationError::CensusUndecidable {
                a,
                b,
                what: why.what(),
                fault: why.fault(),
                reason: crate::validate::Undecidable::MayOverlap,
            },
        ));
    }
    for reason in [
        crate::validate::Undecidable::ThinInBand,
        crate::validate::Undecidable::MayOverlap,
    ] {
        s.push((
            format!("CensusUndecidable/unread/{reason:?}"),
            crate::census::unread_sample(face, face, reason),
        ));
    }
    for (name, finding) in crate::census::depth_unread_samples(face, face) {
        s.push((format!("CensusUndecidable/depth/{name}"), finding));
    }
    for (name, finding) in crate::census::area_unread_samples(face, face) {
        s.push((format!("CensusUndecidable/area/{name}"), finding));
    }
    s.push((
        "FaceThroughEdgeWedge".to_owned(),
        ValidationError::FaceThroughEdgeWedge {
            edge: EdgeKey::default(),
            face,
            witness: "(0.0, 0.0, 0.0)".to_owned(),
        },
    ));
    for why in touch_reasons() {
        s.push((
            format!("FaceThroughEdgeWedgeUndecided/{why:?}"),
            ValidationError::FaceThroughEdgeWedgeUndecided {
                edge: EdgeKey::default(),
                face,
                witness: "(0.0, 0.0, 0.0)".to_owned(),
                why,
            },
        ));
    }
    s.push((
        "CoincidentWedgesOverlap".to_owned(),
        ValidationError::CoincidentWedgesOverlap {
            edges: [EdgeKey::default(); 2],
            witness: "(0.0, 0.0, 0.0)".to_owned(),
        },
    ));
    // The reasons tier 3′'s line reading names: a sign in band, or an
    // edge's wedge with no reading.
    let line_unread = core::iter::once((crate::link::TouchUnread::InBand, None))
        .chain(crate::census::WEDGE_UNREAD.map(|why| (why, Some(EdgeKey::default()))));
    for (why, unread) in line_unread {
        s.push((
            format!("CoincidentWedgesOverlapUndecided/{why:?}"),
            ValidationError::CoincidentWedgesOverlapUndecided {
                edges: [EdgeKey::default(); 2],
                unread,
                witness: "(0.0, 0.0, 0.0)".to_owned(),
                why,
            },
        ));
    }
    s.push((
        "BoundaryCrossesItself".to_owned(),
        ValidationError::BoundaryCrossesItself {
            solid,
            witness: "(0.0, 0.0, 0.0)".to_owned(),
        },
    ));
    for why in touch_reasons() {
        s.push((
            format!("BoundaryCrossesItselfUndecided/{why:?}"),
            ValidationError::BoundaryCrossesItselfUndecided {
                solid,
                witness: "(0.0, 0.0, 0.0)".to_owned(),
                why,
            },
        ));
    }
    s.push((
        "BoundaryMeetsItself".to_owned(),
        ValidationError::BoundaryMeetsItself {
            faces: [face; 2],
            stations: [(0.0, 0.0), (0.5, 0.0)],
            witness: "(0, 0) and (0.5, 0) of their charts, at most 0 m apart".to_owned(),
        },
    ));
    for (name, refusal) in embedding_refusals(face) {
        s.push((
            format!("EmbeddingUncertified/{name}"),
            ValidationError::EmbeddingUncertified {
                refusal,
                width: crate::clearance::BlockingWidth::Cell,
            },
        ));
    }
    s.push((
        "EmbeddingUncertified/Family".to_owned(),
        ValidationError::EmbeddingUncertified {
            refusal: crate::clearance::EngineRefusal::Budget {
                stop: crate::clearance::CellBudget::Pairs {
                    max_cell_pairs: crate::clearance::GATE_MAX_CELL_PAIRS,
                },
                a: face,
                b: face,
            },
            width: crate::clearance::BlockingWidth::Family,
        },
    ));
    s.push((
        "SelfContactUnread".to_owned(),
        ValidationError::SelfContactUnread {
            solid: crate::entity::SolidKey::default(),
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            cells: [crate::Cell::Face(face); 2],
            kind: crate::UnreadTie::FaceFace,
        },
    ));
    let ContainError::ArcEndClearOfCorners(gaps) = arc_end_clear_of_corners(true) else {
        unreachable!("the sample builds the arc-end finding")
    };
    s.push((
        "ArcEndOffCorner".to_owned(),
        ValidationError::ArcEndOffCorner { face, gaps },
    ));
    s
}

/// The variants of `E` no sample in `seen` carries, as `name::Kind`.
/// The roster is `E`'s compiler-derived discriminant enum, so a variant
/// added upstream is a gap here until a sample carries it — no list in
/// this file names the variants.
#[cfg(test)]
fn gaps<E, K>(name: &str, seen: &[E]) -> Vec<String>
where
    K: strum::IntoEnumIterator + PartialEq + core::fmt::Debug + for<'a> From<&'a E>,
{
    K::iter()
        .filter(|kind| !seen.iter().any(|e| K::from(e) == *kind))
        .map(|kind| format!("{name}::{kind:?}"))
        .collect()
}

/// The nested variants no sample carries — empty when every variant of
/// every enum [`validation_error_samples`] renders is sampled.
#[cfg(test)]
pub(crate) fn nested_coverage_gaps() -> Vec<String> {
    use crate::chart_region::ChartRegionErrorKind;
    use crate::contact::{
        ContactRefusalKind, ContactVerdictKind, TangentRowKind, TangentRulingKind,
    };
    use crate::contain::ContainErrorKind;
    use crate::pcurves::PcurveMintErrorKind;
    use crate::props::MassPropsErrorKind;
    use crate::validate::{
        CensusContactKind, CensusUnsupportedCauseKind, RingContactKind, RingPairContactKind,
        StaleDeclarationKind,
    };
    use geom_brep::certify::CertifyErrorKind;
    use geom_brep::edge_nurbs::PlaneNurbsRefusalKind;
    use geom_brep::offset_fit::OffsetFitErrorKind;
    use geom_brep::pcurve_cache::PcurveCertifyErrorKind;
    use geom_brep::props::PropsErrorKind;
    use geom_core::MarginKind;
    use geom_core::predicate::BandErrorKind;
    let causes: Vec<CensusUnsupportedCause> = validation_error_samples()
        .into_iter()
        .filter_map(|(_, e)| match e {
            ValidationError::CensusUnsupported { cause, .. } => Some(cause),
            _ => None,
        })
        .collect();
    let margins: Vec<MarginDiag> = diags().iter().map(|d| d.margin).collect();
    let mut out = Vec::new();
    out.extend(gaps::<_, CensusUnsupportedCauseKind>(
        "CensusUnsupportedCause",
        &causes,
    ));
    out.extend(gaps::<_, ChartRegionErrorKind>(
        "ChartRegionError",
        &chart_region_errors(),
    ));
    out.extend(gaps::<_, ContactRefusalKind>(
        "ContactRefusal",
        &contact_refusals(),
    ));
    out.extend(gaps::<_, ContactVerdictKind>(
        "ContactVerdict",
        &contact_verdicts(),
    ));
    let rows: Vec<TangentRow> = tangent_rulings()
        .into_iter()
        .filter_map(|r| match r {
            TangentRuling::Row { row, .. } => Some(row),
            TangentRuling::SidesMixed { .. } => None,
        })
        .collect();
    out.extend(gaps::<_, TangentRowKind>("TangentRow", &rows));
    out.extend(gaps::<_, TangentRulingKind>(
        "TangentRuling",
        &tangent_rulings(),
    ));
    out.extend(gaps::<_, ContainErrorKind>(
        "ContainError",
        &contain_errors(),
    ));
    let carried: Vec<crate::solid_contain::PointInSolidError> = contain_errors()
        .into_iter()
        .filter_map(|e| match e {
            ContainError::Curved(e) => Some(e),
            _ => None,
        })
        .collect();
    out.extend(gaps::<_, crate::solid_contain::PointInSolidErrorKind>(
        "PointInSolidError",
        &carried,
    ));
    let loops: Vec<crate::PointInLoopError> = carried
        .into_iter()
        .filter_map(|e| match e {
            crate::solid_contain::PointInSolidError::Loop(e) => Some(e),
            _ => None,
        })
        .collect();
    out.extend(gaps::<_, crate::containment::PointInLoopErrorKind>(
        "PointInLoopError",
        &loops,
    ));
    out.extend(gaps::<_, CertifyErrorKind>(
        "CertifyError",
        &certify_errors(),
    ));
    out.extend(gaps::<_, PlaneNurbsRefusalKind>(
        "PlaneNurbsRefusal",
        &plane_nurbs_refusals(),
    ));
    out.extend(gaps::<_, geom_brep::edge_nurbs::AnalyticRung3RefusalKind>(
        "AnalyticRung3Refusal",
        &analytic_rung3_refusals(),
    ));
    out.extend(gaps::<_, PcurveMintErrorKind>(
        "PcurveMintError",
        &pcurve_mint_errors(),
    ));
    out.extend(gaps::<_, PcurveCertifyErrorKind>(
        "PcurveCertifyError",
        &pcurve_certify_errors(),
    ));
    out.extend(gaps::<_, MassPropsErrorKind>(
        "MassPropsError",
        &mass_props_errors(),
    ));
    out.extend(gaps::<_, PropsErrorKind>("PropsError", &props_errors()));
    out.extend(gaps::<_, OffsetFitErrorKind>(
        "OffsetFitError",
        &offset_fit_errors(),
    ));
    out.extend(gaps::<_, BandErrorKind>("BandError", &band_errors()));
    out.extend(gaps::<_, MarginKind>("MarginDiag", &margins));
    out.extend(gaps::<_, CensusContactKind>(
        "CensusContact",
        &census_contacts(),
    ));
    out.extend(gaps::<_, StaleDeclarationKind>(
        "StaleDeclaration",
        &stale_declarations(),
    ));
    out.extend(gaps::<_, RingContactKind>("RingContact", &ring_contacts()));
    out.extend(gaps::<_, RingPairContactKind>(
        "RingPairContact",
        &ring_pair_contacts(),
    ));
    out
}

/// Every reason the census refuses a curved edge for, each walk refusal
/// its own: the samples' list, kept whole by [`listed`].
fn edge_tangent_reasons() -> [crate::validate::EdgeTangentUnread; 5] {
    use crate::validate::EdgeTangentUnread as E;
    let reasons = [
        E::NoCurve,
        E::NoReach,
        E::NoLength,
        E::Unwalked(geom::PieceWalkRefusal::Exhausted),
        E::Unwalked(geom::PieceWalkRefusal::Unbounded),
    ];
    for why in reasons {
        listed(why);
    }
    reasons
}

/// [`edge_tangent_reasons`]'s guard: a match over every reason, so a new
/// one does not compile until it is matched here, beside the list it
/// must join.
const fn listed(why: crate::validate::EdgeTangentUnread) {
    use crate::validate::EdgeTangentUnread as E;
    match why {
        E::NoCurve
        | E::NoReach
        | E::NoLength
        | E::Unwalked(geom::PieceWalkRefusal::Exhausted | geom::PieceWalkRefusal::Unbounded) => {}
    }
}

/// One injectivity refusal per arm of [`crate::clearance::EngineRefusal`],
/// each named by its arm.
fn embedding_refusals(face: FaceKey) -> Vec<(&'static str, crate::clearance::EngineRefusal)> {
    use crate::clearance::{
        CellBudget, CellFloor, CertificateArm, EngineRefusal as R, SharedCell, Which,
    };
    let budget = |stop| R::Budget {
        stop,
        a: face,
        b: face,
    };
    vec![
        (
            "Sliver",
            R::Sliver {
                predicate: geom_core::Predicate::UNNAMED,
                a: face,
                b: face,
                near: None,
            },
        ),
        ("Depth", budget(CellBudget::Depth { max_cell_depth: 40 })),
        (
            "Pairs",
            budget(CellBudget::Pairs {
                max_cell_pairs: crate::clearance::GATE_MAX_CELL_PAIRS,
            }),
        ),
        (
            "Decisions",
            budget(CellBudget::Decisions {
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            }),
        ),
        (
            "Floor",
            R::Floor {
                at: CellFloor::Cell,
                a: face,
                b: face,
            },
        ),
        (
            "Unsupported",
            R::Unsupported {
                carrier: "a spindle sheet's face",
                face,
                side: Which::First,
            },
        ),
        (
            "WitnessUnverified",
            R::WitnessUnverified {
                what: "a".to_owned(),
                a: face,
                b: face,
            },
        ),
        ("PoisonEnclosure", R::PoisonEnclosure { a: face, b: face }),
        ("EmptyScope", R::EmptyScope { side: Which::First }),
        (
            "Uncertified",
            R::Uncertified {
                a: face,
                b: face,
                shared: SharedCell::Face(face),
                arm: CertificateArm::Departure,
                spent: None,
            },
        ),
        (
            "CollapsedChart",
            R::CollapsedChart {
                face,
                side: Which::First,
                vertex: VertexKey::default(),
            },
        ),
        (
            "TurnContradicted",
            R::TurnContradicted {
                a: face,
                b: face,
                edge: crate::entity::EdgeKey::default(),
            },
        ),
        (
            "BoxDependent",
            R::BoxDependent {
                a: face,
                b: face,
                separation: (0.0, 1.0),
            },
        ),
        (
            "TangentContact",
            R::TangentContact {
                a: face,
                b: face,
                shared: SharedCell::Vertex(VertexKey::default()),
                radius: 1.0,
                failed: crate::clearance::TangentReading::Deep,
            },
        ),
        (
            "TangencyUnread",
            R::TangencyUnread {
                a: face,
                b: face,
                vertex: VertexKey::default(),
                edge: crate::entity::EdgeKey::default(),
                of: Which::Second,
            },
        ),
        (
            "MaterialUnread",
            R::MaterialUnread {
                side: Which::First,
                face: Some(face),
                what: "a".to_owned(),
            },
        ),
    ]
}

/// Every touch reason, each normal abort's row and each curved cause
/// among them (`TouchUnread::iter` takes a payload's default only, so it
/// passes the rest over).
fn touch_reasons() -> impl Iterator<Item = crate::link::TouchUnread> {
    crate::link::TouchUnread::iter()
        .chain(core::iter::once(crate::link::TouchUnread::NormalFault(
            crate::face_normal::NormalAbort::KernelFault,
        )))
        .chain(
            crate::link::CurvedUnread::iter()
                .filter(|&c| c != crate::link::CurvedUnread::default())
                .map(crate::link::TouchUnread::Curved),
        )
}

/// One face-cover refusal per cause the session box names
/// ([`ValidationError::SessionBoxUncovered`], [`crate::UncoveredCause`]),
/// each with the cover refusal it is read from.
fn session_box_uncovered_causes() -> Vec<(
    &'static str,
    crate::cover::FaceUncovered,
    crate::UncoveredCause,
)> {
    use crate::UncoveredCause as C;
    use crate::cover::{BoundaryUnknown, EdgeUncovered, FaceUncovered};
    use geom::SurfaceKind as K;
    use geom::cover::{Entity, Uncovered, Unknown};
    let surface = |kind, what| Uncovered::new(Entity::Surface(kind), what);
    let plane = || surface(K::Plane, Unknown::Unbounded);
    let edge = crate::entity::EdgeKey::default();
    let on_plane = |why: EdgeUncovered| {
        FaceUncovered::with_boundary(plane(), vec![BoundaryUnknown::Edge(edge, why)])
    };
    let line = EdgeUncovered::Carrier(Uncovered::new(
        Entity::Curve(geom::CurveKind::Line),
        Unknown::Unbounded,
    ));
    let net = || FaceUncovered::of_carrier(surface(K::Nurbs, Unknown::PoisonedNet));
    vec![
        ("not described", FaceUncovered::pending(), C::NotDescribed),
        ("poisoned net", net(), C::PoisonedNet),
        ("infinite net", net(), C::InfiniteNet),
        (
            "datum",
            FaceUncovered::of_carrier(surface(K::Torus, Unknown::NonFinite)),
            C::Datum(K::Torus, geom::SurfaceDatum::MinorRadius),
        ),
        (
            "direction datum",
            FaceUncovered::of_carrier(surface(K::Cylinder, Unknown::NonFinite)),
            C::Datum(K::Cylinder, geom::SurfaceDatum::Axis),
        ),
        (
            "unnamed",
            FaceUncovered::of_carrier(surface(K::Sphere, Unknown::NonFinite)),
            C::Unnamed(K::Sphere),
        ),
        (
            "edge not built",
            on_plane(EdgeUncovered::Scaffold),
            C::Edge(EdgeUncovered::Scaffold),
        ),
        ("edge carrier", on_plane(line.clone()), C::Edge(line)),
        (
            "edge ends",
            on_plane(EdgeUncovered::Ends),
            C::Edge(EdgeUncovered::Ends),
        ),
        (
            "lone vertex",
            FaceUncovered::with_boundary(
                plane(),
                vec![BoundaryUnknown::Vertex(crate::entity::VertexKey::default())],
            ),
            C::LoneVertex,
        ),
        (
            "no loop",
            FaceUncovered::of_carrier(plane()),
            C::NoLoop(K::Plane),
        ),
    ]
}

/// A stored extent past the scaled box: a sphere's centre 1e7 m out
/// against the default run's bound.
fn past_reach() -> geom_brep::session_box::PastReach {
    let (eps, k) = (
        geom_core::tolerance::DEFAULT_EPS,
        geom_core::tolerance::DEFAULT_K,
    );
    let bound = geom_core::tolerance::stored_extent_bound(eps, k);
    geom_brep::session_box::PastReach {
        what: geom::StoredPoint::Centre,
        margin: geom_core::MarginDiag::value(bound - 1e7),
        bound,
        admitted_from: geom_core::tolerance::eps_admitting_extent(1e7, k),
    }
}

/// The refusals the at-rest gate can hold, read at each door.
#[cfg(test)]
pub(crate) mod doors {
    use super::*;
    use geom_brep::recourse::{Ended, ReadAt, Reading};

    /// One refusal's words at each door it can be read at, and at none.
    pub(crate) struct DoorTexts {
        /// Which refusal, by its family and `Debug`.
        pub(crate) label: String,
        /// Its `Display`: the payload, at no door.
        pub(crate) plain: String,
        /// Read over a body at rest.
        pub(crate) rest: String,
        /// Read at the import door.
        pub(crate) file: String,
    }

    impl DoorTexts {
        /// What is wrong with these texts: the kernel blamed at the import
        /// door or at none, a culprit named at none, a joint doubled, or a
        /// defect at rest that says nothing of the file on import.
        pub(crate) fn problems(&self) -> Vec<String> {
            let Self {
                label,
                plain,
                rest,
                file,
            } = self;
            let mut problems = Vec::new();
            if let Some(word) = blames(file) {
                problems.push(format!("{label}: says {word:?}: {file}"));
            }
            if let Some(word) = blames(plain) {
                problems.push(format!("{label}: at no door says {word:?}: {plain}"));
            }
            for text in [plain, rest, file] {
                if text.contains(". .") || text.contains("..") {
                    problems.push(format!("{label}: a joint is doubled: {text}"));
                }
            }
            if plain.contains(geom_core::DAMAGED_FILE_ENDING) {
                problems.push(format!("{label}: at no door names the file: {plain}"));
            }
            let defect_at_rest = rest.ends_with(geom_core::KERNEL_OR_FILE_DEFECT_ENDING)
                || rest.ends_with(geom_core::KERNEL_DEFECT_ENDING);
            if defect_at_rest
                && !self.names_the_file()
                && !file.contains("the file's declared coincidence distance ε_in")
            {
                problems.push(format!("{label}: a defect at rest names no file: {file}"));
            }
            problems
        }

        /// Whether the import door ends it as the file's defect.
        pub(crate) fn names_the_file(&self) -> bool {
            self.file.ends_with(geom_core::DAMAGED_FILE_ENDING)
        }
    }

    /// The words of `text` that blame the kernel, or ask for a report to
    /// anyone but the file's writer. The last resort's note says what the
    /// refusal may be, and blames no one.
    fn blames(text: &str) -> Option<&'static str> {
        let told = [
            "; this may indicate a kernel bug worth reporting",
            "; this refusal may indicate a kernel bug worth reporting",
            geom_core::DAMAGED_FILE_ENDING,
            geom_core::to_the_files_writer!(),
        ]
        .iter()
        .fold(text.to_owned(), |told, own| told.replace(own, ""));
        [
            "kernel defect",
            "kernel bug",
            "kernel fault",
            "internal:",
            "report it",
            "report this",
            "kernel invariant",
            "report the op",
        ]
        .into_iter()
        .find(|word| told.contains(word))
    }

    /// Reads each of `all` at every door, labelled by its `family`.
    pub(crate) fn read<R: Ended + core::fmt::Debug + core::fmt::Display>(
        family: &str,
        all: impl IntoIterator<Item = R>,
        out: &mut Vec<DoorTexts>,
    ) {
        out.extend(all.into_iter().map(|e| DoorTexts {
            label: format!("{family}/{e:?}"),
            plain: e.to_string(),
            rest: e.ended(ReadAt::Run(Reading::AtRest)),
            file: e.ended(ReadAt::File(geom_core::FileCoincidence::new(1e-6))),
        }));
    }

    /// **Every refusal the at-rest gate can hold, at each door**: the
    /// findings, the refusals they print whole, each held by the finding that
    /// prints it, and each family by itself, so that a refusal nested deeper
    /// than a finding's sample holds is still read. The Boolean's own arms are
    /// read beside the Boolean, in its `standing_rows`.
    pub(crate) fn door_texts() -> Vec<DoorTexts> {
        use crate::euler::EulerOpError as E;
        use crate::merge_faces::MergeCoplanarError as M;

        let edge = EdgeKey::default();
        let face = FaceKey::default();
        let mut euler = vec![E::SplitSmoothRefuted { edge, mixed: None }];
        for diag in diags() {
            euler.push(E::RestJoinUndecided { edge, diag });
            euler.push(E::SplitSmoothEscalated { edge, diag });
            euler.push(E::SplitSmoothBendEscalated { edge, diag });
            for spent in [None, Some(geom_brep::SpanCap::Halvings.ran_out())] {
                euler.push(E::SplitSmoothUnspanned { edge, diag, spent });
            }
            euler.push(E::SplitParamEscalated { edge, diag });
        }
        euler.extend(
            certify_errors()
                .into_iter()
                .map(|error| E::RebasedCarrier { edge, error }),
        );
        euler.extend(
            pcurve_certify_errors()
                .into_iter()
                .map(|error| E::PcurveSplit {
                    edge,
                    half_edge: HalfEdgeKey::default(),
                    error,
                }),
        );
        let mut merge = vec![
            M::InputNotClosed { errors: vec![] },
            M::ResultNotClosed { errors: vec![] },
            M::GroupNotClosed { errors: vec![] },
            M::PoisonedSurfaceDescription { face },
            M::PairExtentUnread { face },
            M::UnsupportedConfiguration { edge },
            M::PeriodClosure { edge },
            M::CapWithNoVertex { edge },
            M::WithheldRunNotWhole { face },
            M::KeptBoundaryMixed {
                face,
                edge,
                stations: None,
            },
        ];
        merge.extend(diags().map(|diag| M::KeptBoundaryOffFace { face, edge, diag }));
        merge.extend(band_errors().into_iter().map(|error| M::Band { error }));
        merge.extend(
            pcurve_mint_errors()
                .into_iter()
                .map(|source| M::Pcurve { source }),
        );
        for error in &euler {
            merge.push(M::Op {
                error: error.clone(),
            });
            merge.push(M::OneRecordUncertified {
                error: error.clone(),
            });
        }
        for error in certify_errors() {
            for fitted in [false, true] {
                merge.push(M::KeptBoundaryUndescribed {
                    face,
                    edge,
                    fitted,
                    failure: crate::merge_faces::EdgeDescribeFailure::Intersection,
                    cause: Some(Box::new(E::RebasedCarrier { edge, error })),
                });
            }
        }

        let mut out = Vec::new();
        let held = validation_error_samples()
            .into_iter()
            .map(|(_, e)| e)
            .chain(mass_props_errors().into_iter().map(|source| {
                ValidationError::ShellRoleUndecided {
                    solid: SolidKey::default(),
                    error: crate::props::ShellClassifyError::Props {
                        shell: ShellKey::default(),
                        source,
                    },
                }
            }))
            .chain(
                merge
                    .iter()
                    .map(|refusal| ValidationError::MergeUndecidedAtRest {
                        edge,
                        refusal: Box::new(refusal.clone()),
                    }),
            );
        read("finding", held, &mut out);
        read("mint", pcurve_mint_errors(), &mut out);
        read("mass", mass_props_errors(), &mut out);
        read("props", props_errors(), &mut out);
        read("certify", certify_errors(), &mut out);
        read("pcurve", pcurve_certify_errors(), &mut out);
        read("offset", offset_fit_errors(), &mut out);
        read("chart", chart_region_errors(), &mut out);
        read("contain", contain_errors(), &mut out);
        read("solid", point_in_solid_errors(), &mut out);
        read("euler", euler, &mut out);
        read("merge", merge, &mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use geom_brep::recourse::DoorCheck as _;
    use geom_brep::recourse::Reading;
    use geom_core::FileCoincidence;

    /// **No sample renders a run of spaces or a line break**: the marks
    /// of a string literal continued onto its next line without its `\`,
    /// which keeps the line break and the next line's indentation, one
    /// space or many, in the text. Read over every tier-3 finding and
    /// every measurement refusal, so over every `PropsError`
    /// (`MassPropsError::Face`'s own words), whose words tier 3 does not
    /// render.
    #[test]
    fn no_sample_renders_a_run_of_spaces() {
        let rendered = super::validation_error_samples()
            .into_iter()
            .map(|(label, e)| (label, e.render(geom_brep::recourse::Reading::AtRest)))
            .chain(super::mass_props_errors().into_iter().map(|e| {
                (
                    format!("{e:?}"),
                    e.render(geom_brep::recourse::Reading::AtRest),
                )
            }));
        let problems: Vec<_> = rendered
            .filter(|(_, text)| text.contains("  ") || text.contains('\n'))
            .map(|(label, text)| format!("{label}: {text:?}"))
            .collect();
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// **Every certification refusal ends alike at rest and at the import
    /// door but for the file's ε_in and its culprit** (D4 ¶1: one
    /// recourse per decision, wherever it is read; (iv)): the door's
    /// ending departs from the at-rest one only through its ε_in
    /// sentences, which name ε_in, and where a defect ending at rest names
    /// the kernel or the file, which at the door names the file
    /// ([`geom_core::DAMAGED_FILE_ENDING`]). The roster is
    /// [`super::certify_errors`], which `nested_coverage_gaps` holds to
    /// every `CertifyError`, `PlaneNurbsRefusal` and `AnalyticRung3Refusal`
    /// variant. Red where the door's ending departs from the at-rest one
    /// any other way, the door naming the kernel included, or where no
    /// refusal reaches the file's ending.
    #[test]
    fn every_certify_refusal_ends_alike_at_rest_and_at_the_import_door() {
        use geom_core::{DAMAGED_FILE_ENDING, KERNEL_OR_FILE_DEFECT_ENDING};

        let file = FileCoincidence::new(1e-6);
        // Each refusal's ending at rest, and at the door where it is
        // read past ε_in (`None` where the door reads it within).
        let errors = super::certify_errors();
        let endings: Vec<_> = errors
            .iter()
            .filter_map(|e| {
                let door = e.ending(file);
                let within = door.as_deref().is_some_and(|d| d.contains("ε_in"));
                (!within).then(|| (e, e.ending(Reading::AtRest), door))
            })
            .collect();
        let split: Vec<String> = endings
            .iter()
            .filter(|(_, rest, door)| {
                let want = match rest.as_deref() {
                    Some(KERNEL_OR_FILE_DEFECT_ENDING) => Some(DAMAGED_FILE_ENDING.to_owned()),
                    _ => rest.clone(),
                };
                *door != want
            })
            .map(|(e, ..)| format!("{e:?}"))
            .collect();
        assert!(
            split.is_empty(),
            "the doors end apart, beyond the file's ε_in and its culprit: {split:#?}"
        );
        assert!(
            endings
                .iter()
                .any(|(_, rest, _)| rest.as_deref() == Some(KERNEL_OR_FILE_DEFECT_ENDING)),
            "no refusal in the roster reads a defect at rest"
        );
    }

    /// **A shell-classify defect read at the import door names the file**
    /// ([`crate::ShellClassifyError::recourse`]): the door it is given is
    /// the door its defect ending reads, at rest the kernel or the file
    /// and at the import door the file. Red if the classifier reads the
    /// import door as at rest.
    #[test]
    fn a_shell_classify_defect_names_the_file_at_the_import_door() {
        use geom_core::{DAMAGED_FILE_ENDING, KERNEL_OR_FILE_DEFECT_ENDING, MarginDiag};

        let refusal = crate::ShellClassifyError::ZeroVolume {
            shell: crate::ShellKey::default(),
            verdict: super::Classified {
                margin: MarginDiag::value(0.0),
                band: geom_core::Band::enclosure_sign(),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
        };
        assert_eq!(
            refusal.recourse(Reading::AtRest).as_deref(),
            Some(KERNEL_OR_FILE_DEFECT_ENDING),
            "at rest"
        );
        assert_eq!(
            refusal.recourse(FileCoincidence::new(1e-6)).as_deref(),
            Some(DAMAGED_FILE_ENDING),
            "at the import door"
        );
    }

    /// **Every `PcurveCertifyError` ends in the recourse its decision
    /// earns, at every door, through its one ending**
    /// (`PcurveCertifyError::ending`). Over the roster, which
    /// `nested_coverage_gaps` holds to every variant: the at-rest
    /// classifier's text, a nested mint refusal's at a build, at rest and
    /// at the import door, each ends in that ending; and each arm's class,
    /// named below by an exhaustive match, holds at a build and at rest.
    /// Red where a door ends an arm by a table of its own, or an arm ends
    /// outside its class.
    #[test]
    fn every_pcurve_certify_refusal_ends_by_its_decision_at_every_door() {
        use geom_brep::IncidenceRead;
        use geom_brep::PcurveCheck;
        use geom_brep::pcurve_cache::{
            FittedEnding, PcurveCertifyError as C, PcurveCertifyErrorKind as K,
        };
        use geom_brep::recourse::{BAND_TOLERANCE_RECOURSE, ReadAt, RefusedArm, defect_ending};

        let file = FileCoincidence::new(1e-6);
        let mut wrong = Vec::new();
        for e in super::pcurve_certify_errors() {
            let finding = crate::PcurveMintError::Certify {
                half_edge: crate::HalfEdgeKey::default(),
                error: e.clone(),
            };
            let at_rest = crate::ValidationError::Pcurve {
                finding: finding.clone(),
            }
            .render(Reading::AtRest);
            if !at_rest.ends_with(&e.ending(Reading::AtRest)) {
                wrong.push(format!(
                    "{e:?}: the at-rest classifier ends apart: {at_rest}"
                ));
            }
            for at in [
                ReadAt::from(Reading::Build),
                Reading::AtRest.into(),
                file.into(),
            ] {
                let text = finding.render(at);
                if !text.ends_with(&e.ending(at)) {
                    wrong.push(format!(
                        "{e:?} at {at:?}: the mint's text ends apart: {text}"
                    ));
                }
            }
            // The payload states what was refused; its recourse is the
            // ending, stated once at every door. A pose the general lane
            // does not cover, or whose envelope it does not bound, names
            // its lever beside "not yet"
            // (`plane-nurbs-refusal-ending-groups-the-producers-refusals-into-none`).
            let pose = matches!(
                e,
                C::NoGeneralLane {
                    gap: geom_brep::LaneGap::Pose { .. }
                        | geom_brep::LaneGap::Envelope
                        | geom_brep::LaneGap::Image,
                    ..
                }
            );
            let payload = e.to_string();
            if test_utils::refusal::recourse_markers(&payload) != usize::from(pose) {
                wrong.push(format!("{e:?}: the payload spells a recourse: {payload}"));
            }
            for at in [Reading::Build, Reading::AtRest] {
                let definite = RefusedArm::SignCertain(None);
                let check = |check: PcurveCheck, arm| check.recourse(arm, at);
                let not_yet = || geom_brep::recourse::not_yet(definite, at);
                let defect = || defect_ending(at).to_owned();
                // The ending each arm's decision gives it, spelled from that
                // decision's own table, never from `ending`.
                let want = match K::from(&e) {
                    // By its read (E1d's door rule), whatever arm carries it.
                    _ if let Some(read) = IncidenceRead::of(&e) => read.ending(at),
                    // A lane choice or a lane's gap (D3): never a defect.
                    K::UnsupportedChart
                    | K::IsoUnsupported
                    | K::ChartWindingUnsupported
                    | K::CarrierEnclosure => not_yet(),
                    K::NoGeneralLane => match &e {
                        C::NoGeneralLane {
                            gap: geom_brep::LaneGap::Unwritten,
                            ..
                        } => check(PcurveCheck::ChartClass, definite),
                        _ => check(PcurveCheck::GeneralLane, definite),
                    },
                    // A stored image's structure, or a validated chart's
                    // rows: the door's culprit.
                    K::ImageMismatch
                    | K::ChannelKindMismatch
                    | K::WindingMismatch
                    | K::SectorRefused
                    | K::ChartRow => defect(),
                    K::Incidence => unreachable!("an incidence read, ended above"),
                    // The ending the SSI door gives what it flattened.
                    K::FittedCertificate => match &e {
                        C::FittedCertificate {
                            ending: FittedEnding::NotYet,
                            ..
                        } => {
                            geom_brep::SsiError::UnsupportedCertificate { what: "probe" }.ending(at)
                        }
                        C::FittedCertificate {
                            ending: FittedEnding::Defect,
                            ..
                        } => defect(),
                        _ => geom_brep::SsiError::FootPointInconclusive {
                            t: 0.5,
                            last_distance: 1e-7,
                        }
                        .ending(at),
                    },
                    // A limb this door decides, by its check; any other as
                    // the SSI door ends it.
                    K::FittedLimb => match &e {
                        C::FittedLimb {
                            limb: geom_brep::SsiLimb::HullSupChart,
                            margin,
                        } => check(
                            PcurveCheck::Envelope,
                            RefusedArm::SignCertain(Some(*margin)),
                        ),
                        C::FittedLimb {
                            limb: geom_brep::SsiLimb::HullValueChart,
                            margin,
                        } => check(
                            PcurveCheck::MapResidual,
                            RefusedArm::SignCertain(Some(*margin)),
                        ),
                        C::FittedLimb { limb, margin } => geom_brep::SsiError::CertificateLimb {
                            limb: *limb,
                            margin: *margin,
                        }
                        .ending(at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    // A carrier off its wall as limb 1's refusal of a
                    // fitted image is ended; the other stops as the SSI
                    // door ends them.
                    K::WallImage => match &e {
                        C::WallImage(geom_brep::WallImageStop::OffWall { margin, .. }) => {
                            geom_brep::SsiError::CertificateLimb {
                                limb: geom_brep::SsiLimb::OnLocus,
                                margin: *margin,
                            }
                            .ending(at)
                        }
                        C::WallImage(stop) => geom_brep::SsiError::WallImage(*stop).ending(at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    K::FittedEscalated => match &e {
                        C::FittedEscalated { decision, cause } => decision.ending(cause, at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    // A lever on the input, by identity.
                    K::FittedLaneUnsupported => geom_brep::pcurve_cache::fitted_door_recourse(at),
                    K::FittedGradeAtClosedFormDoor => {
                        geom_brep::pcurve_cache::FITTED_GRADE_DOOR_RECOURSE.to_owned()
                    }
                    K::CarrierDomain => geom_brep::CARRIER_DOMAIN_RECOURSE.to_owned(),
                    K::Band => match &e {
                        C::Band(
                            geom_core::BandError::InvalidValue { .. }
                            | geom_core::BandError::Empty { .. },
                        ) => BAND_TOLERANCE_RECOURSE.to_owned(),
                        C::Band(band) => band.recourse().to_owned(),
                        _ => unreachable!("the kind is the arm"),
                    },
                    // A check's refused arm, by its routing.
                    K::Escalated => match &e {
                        C::Escalated {
                            check: c, cause, ..
                        } => check(*c, RefusedArm::Undecided(cause)),
                        _ => unreachable!("the kind is the arm"),
                    },
                    K::ResidualExceeded => match &e {
                        C::ResidualExceeded { check: c, .. } => check(*c, definite),
                        _ => unreachable!("the kind is the arm"),
                    },
                    K::MissLocated => match &e {
                        C::MissLocated { margin } => check(
                            PcurveCheck::MapResidual,
                            RefusedArm::SignCertain(Some(*margin)),
                        ),
                        _ => unreachable!("the kind is the arm"),
                    },
                    K::IntervalNotForward => check(PcurveCheck::ParamSpan, definite),
                    K::AzimuthPeriodExceeded => check(PcurveCheck::AzimuthPeriod, definite),
                    K::PlacementTurnsExceeded => check(PcurveCheck::ChartWinding, definite),
                    K::TubePeriodExceeded => check(PcurveCheck::TubePeriod, definite),
                };
                let ending = e.ending(at);
                let text = finding.render(at);
                if test_utils::refusal::recourse_markers(&text) != 1 + usize::from(pose) {
                    wrong.push(format!(
                        "{e:?} at {at:?} states other than one recourse: {text}"
                    ));
                }
                if ending != want {
                    wrong.push(format!(
                        "{e:?} at {at:?} ends outside its decision: {ending}, not {want}"
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
    /// **Every plane × NURBS and analytic rung-3 refusal ends as the
    /// other door that reads the same fact ends it, at every door**
    /// (`PlaneNurbsRefusal::ending`, `AnalyticRung3Refusal::ending`). Over
    /// the two rosters, which `nested_coverage_gaps` holds to every
    /// variant, each arm's expected ending is read off the OTHER door's
    /// home where one reads the same refusal — the SSI door's
    /// (`SsiError::ending`) for what the lane lifts from it, the pcurve
    /// door's (`PcurveCertifyError::ending`) for the image producer's own
    /// — and off this door's check routing (`CertCheck::recourse`)
    /// otherwise; never off `ending` itself. An unsettled foot is pinned
    /// besides by identity as "not yet" at both other doors, so a home
    /// that reads it as a defect reds all three. The lane's own door and
    /// the edge door are each held to that ending and to one recourse at
    /// a build, at rest and at the import door; the at-rest classifier,
    /// once; each payload to none. `CertifyError::NoGeneralLane` is held
    /// the same way against the pcurve door's, its pose gap's
    /// pre-existing pair of recourses allowed
    /// (`plane-nurbs-refusal-ending-groups-the-producers-refusals-into-none`).
    #[test]
    fn every_lane_refusal_ends_as_the_other_door_ends_it() {
        use geom_brep::certify::CertifyError;
        use geom_brep::edge_nurbs::{
            AnalyticRung3Refusal as A, AnalyticRung3RefusalKind as AK, PlaneNurbsRefusal as P,
            PlaneNurbsRefusalKind as PK, TubeRefusal,
        };
        use geom_brep::pcurve_cache::{FittedEnding, PcurveCertifyError as C};
        use geom_brep::recourse::{ReadAt, RefusedArm, not_yet};
        use geom_brep::ssi::{OneArcDoor, SsiError};
        use geom_brep::{CertCheck, Rung3Limb};

        let doors = [
            ReadAt::from(Reading::Build),
            Reading::AtRest.into(),
            FileCoincidence::new(1e-6).into(),
        ];
        let definite = RefusedArm::SignCertain(None);
        let fitted = |ending| C::FittedCertificate {
            limb: None,
            what: "probe",
            magnitude: None,
            ending,
        };
        let tube = |t: TubeRefusal| match t {
            TubeRefusal::LadderEmpty { extent, floor } => {
                SsiError::TubeLadderEmpty { extent, floor }
            }
            TubeRefusal::ProbeSilent { rungs, refused } => {
                SsiError::TubeProbeSilent { rungs, refused }
            }
            TubeRefusal::Degenerate(d) => SsiError::TubeDegenerate(d),
        };
        let mut wrong = Vec::new();
        // One refusal at every door: `ending(at)` against `want(at)`, the
        // lane's own render and the edge door's against that ending and
        // one recourse (two where `markers` says), the payload against
        // none, and the at-rest classifier's text, read once, against the
        // ending and one recourse.
        let mut hold = |what: String,
                        lane: Option<(String, &dyn Fn(ReadAt) -> String)>,
                        nested: &CertifyError,
                        ending: &dyn Fn(ReadAt) -> String,
                        want: &dyn Fn(ReadAt) -> String,
                        markers: usize| {
            for at in doors {
                let (got, want) = (ending(at), want(at));
                if got != want {
                    wrong.push(format!("{what} at {at:?} ends {got}, not {want}"));
                }
                let mut texts = vec![("the edge door", nested.render(at))];
                if let Some((_, render)) = &lane {
                    texts.push(("the lane's own door", render(at)));
                }
                for (door, text) in texts {
                    if !text.ends_with(&got) {
                        wrong.push(format!("{what} at {at:?}: {door} ends apart: {text}"));
                    }
                    if test_utils::refusal::recourse_markers(&text) != markers {
                        wrong.push(format!(
                            "{what} at {at:?}: {door} states other than {markers} recourse: {text}"
                        ));
                    }
                }
            }
            let payload = lane.map_or_else(|| nested.to_string(), |(payload, _)| payload);
            if test_utils::refusal::recourse_markers(&payload) != markers - 1 {
                wrong.push(format!("{what}: the payload spells a recourse: {payload}"));
            }
            let at_rest = crate::ValidationError::EdgeCertification {
                edge: crate::EdgeKey::default(),
                error: *nested,
            }
            .render(Reading::AtRest);
            if !at_rest.ends_with(&ending(Reading::AtRest.into())) {
                wrong.push(format!(
                    "{what}: the at-rest classifier ends apart: {at_rest}"
                ));
            }
            // The classifier writes its own reason, never the payload, so
            // it states the ending alone.
            if test_utils::refusal::recourse_markers(&at_rest) != 1 {
                wrong.push(format!(
                    "{what}: the at-rest classifier states other than one recourse: {at_rest}"
                ));
            }
        };
        for refusal in super::plane_nurbs_refusals() {
            let want = |at: ReadAt| {
                let check = |check: CertCheck, arm| check.recourse(arm, at);
                match PK::from(&refusal) {
                    // The SSI door's refusals the lane lifts: that door's
                    // ending, read off the refusal itself.
                    PK::FootPointInconclusive => {
                        let ssi = SsiError::FootPointInconclusive {
                            t: 0.5,
                            last_distance: 1e-7,
                        }
                        .ending(at);
                        let pcurve = fitted(FittedEnding::FootUnsettled).ending(at);
                        let undecided = not_yet(definite, at);
                        if ssi == undecided && pcurve == undecided {
                            ssi
                        } else {
                            format!("{ssi} (SSI door), {pcurve} (pcurve door), not {undecided}")
                        }
                    }
                    PK::CarrierEnclosure => match &refusal {
                        P::CarrierEnclosure(r) => SsiError::CarrierEnclosure(*r).ending(at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    PK::Unsupported => match &refusal {
                        P::Unsupported { what } => {
                            SsiError::UnsupportedCertificate { what }.ending(at)
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    PK::WrongLane => match &refusal {
                        P::WrongLane { expected } => SsiError::WrongLane { expected }.ending(at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    PK::Tube => match &refusal {
                        P::Tube(t) => tube(*t).ending(at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    PK::ChartSpeed => match &refusal {
                        P::ChartSpeed(r) => SsiError::ChartSpeed(*r).ending(at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    PK::Escalated => match &refusal {
                        P::Escalated { limb, cause } => SsiError::CertificateEscalated {
                            limb: *limb,
                            cause: *cause,
                        }
                        .ending(at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    // The image producer's own refusals: the pcurve door's.
                    PK::PcurveFit => fitted(FittedEnding::Defect).ending(at),
                    PK::OutsideVocabulary => fitted(FittedEnding::Defect).ending(at),
                    PK::CarrierDomain => match &refusal {
                        P::CarrierDomain(r) => C::CarrierDomain(*r).ending(at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    // A carrier off its wall is limb 1's check; the other
                    // stops end as the SSI door ends them.
                    PK::WallImage => match &refusal {
                        P::WallImage(geom_brep::WallImageStop::OffWall { margin, .. }) => check(
                            geom_brep::SsiLimb::OnLocus.check(),
                            RefusedArm::SignCertain(Some(*margin)),
                        ),
                        P::WallImage(stop) => SsiError::WallImage(*stop).ending(at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    // This door's own checks, by their routing.
                    PK::Limb => match &refusal {
                        P::Limb { limb, margin } => {
                            check(limb.check(), RefusedArm::SignCertain(Some(*margin)))
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    PK::NotTransverse => match &refusal {
                        P::NotTransverse { verdict, .. } => {
                            check(CertCheck::Transversality, verdict.arm())
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    PK::TransversalityEscalated => match &refusal {
                        P::TransversalityEscalated { cause, .. } => {
                            check(CertCheck::Transversality, RefusedArm::Undecided(cause))
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    PK::TubeStraddles => match &refusal {
                        P::TubeStraddles { verdict, .. } => {
                            check(CertCheck::TransversalityTube, verdict.arm())
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    PK::ReportedTransversalityPoisoned => match &refusal {
                        P::ReportedTransversalityPoisoned(cause) => check(
                            CertCheck::PlaneNurbsReportedTransversality,
                            RefusedArm::Undecided(cause),
                        ),
                        _ => unreachable!("the kind is the arm"),
                    },
                    PK::ArcRim => match &refusal {
                        P::ArcRim(r) => {
                            let (c, arm) = r.decision();
                            check(c, arm)
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    PK::StatedImage => match &refusal {
                        P::StatedImage { iso, read } => {
                            match iso.and_then(geom_brep::PcurveCheck::incidence_limb) {
                                Some(limb) => check(limb.check(), RefusedArm::SignCertain(*read)),
                                None => check(geom_brep::SsiLimb::HullValueChart.check(), definite),
                            }
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    // The one-arc proof, read as a stored edge's.
                    PK::TubeNotOneArc => match &refusal {
                        P::TubeNotOneArc { cause, .. } => cause.ending(OneArcDoor::AtRest, at),
                        _ => unreachable!("the kind is the arm"),
                    },
                }
            };
            let nested = CertifyError::PlaneNurbs(refusal);
            hold(
                format!("{refusal:?}"),
                Some((refusal.to_string(), &|at| refusal.render(at))),
                &nested,
                &|at| refusal.ending(at),
                &want,
                1,
            );
        }
        for refusal in super::analytic_rung3_refusals() {
            let want = |at: ReadAt| {
                let check = |check: CertCheck, arm| check.recourse(arm, at);
                match AK::from(&refusal) {
                    AK::CarrierEnclosure => match &refusal {
                        A::CarrierEnclosure(r) => SsiError::CarrierEnclosure(*r).ending(at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    AK::Unsupported => match &refusal {
                        A::Unsupported { what } => {
                            SsiError::UnsupportedCertificate { what }.ending(at)
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    AK::Tube => match &refusal {
                        A::Tube(t) => tube(*t).ending(at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    AK::OutsideVocabulary => fitted(FittedEnding::Defect).ending(at),
                    AK::Limb => match &refusal {
                        A::Limb { margin, .. } => check(
                            Rung3Limb::HullValue.check(),
                            RefusedArm::SignCertain(Some(*margin)),
                        ),
                        _ => unreachable!("the kind is the arm"),
                    },
                    AK::Escalated => match &refusal {
                        A::Escalated { limb, cause, .. } => {
                            check(limb.check(), RefusedArm::Undecided(cause))
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    AK::Stalled => match &refusal {
                        A::Stalled { cause, .. } => {
                            check(Rung3Limb::HullSup.check(), RefusedArm::Undecided(cause))
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    AK::TubeStraddles => match &refusal {
                        A::TubeStraddles { verdict, .. } => {
                            check(CertCheck::TransversalityTube, verdict.arm())
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    AK::TubeNotOneArc => match &refusal {
                        A::TubeNotOneArc { cause, .. } => cause.ending(OneArcDoor::AtRest, at),
                        _ => unreachable!("the kind is the arm"),
                    },
                    // Limb 2's kernel limit names the stop that ended its
                    // rounds, door-blind, and the last resort.
                    AK::KernelLimit => match &refusal {
                        A::KernelLimit { stop, .. } => {
                            let stopped = match stop {
                                geom_brep::BoundStop::Stall => {
                                    "Halving the curve's spans stopped lowering the bound."
                                }
                                geom_brep::BoundStop::Work => {
                                    "The rounds that halve the curve's spans ran out of work \
                                     before they stalled."
                                }
                                geom_brep::BoundStop::End => {
                                    "The line is read at its two ends, and rounding leaves one \
                                     of them this wide."
                                }
                                geom_brep::BoundStop::Cleared => {
                                    "The bound cleared on the curve's spans but not as read \
                                     over the edge."
                                }
                            };
                            format!("{stopped} {}", geom_core::KERNEL_LIMIT_RECOURSE)
                        }
                        _ => unreachable!("the kind is the arm"),
                    },
                    // Capability gaps with no other door's twin (D3).
                    AK::NoOffsetBound | AK::NoTubeEnclosure => not_yet(definite, at),
                    AK::PastReach => geom_brep::recourse::PAST_REACH_RECOURSE.to_owned(),
                }
            };
            let nested = CertifyError::AnalyticRung3(refusal);
            hold(
                format!("{refusal:?}"),
                Some((refusal.to_string(), &|at| refusal.render(at))),
                &nested,
                &|at| refusal.ending(at),
                &want,
                1,
            );
        }
        // The lane choice's gap at the edge door, against the pcurve
        // door's own: "not yet" by identity for every gap, the pose's and
        // the envelope's lever riding in its payload beside it.
        for gap in [
            geom_brep::LaneGap::Unwritten,
            geom_brep::LaneGap::Pose {
                piece: 1,
                channel: geom_brep::SectorChannel::Azimuth,
            },
            geom_brep::LaneGap::Envelope,
            geom_brep::LaneGap::Image,
        ] {
            let (chart, carrier) = (geom::SurfaceKind::Sphere, geom::CurveKind::Circle);
            let edge = CertifyError::NoGeneralLane {
                chart,
                carrier,
                gap,
            };
            let pcurve = C::NoGeneralLane {
                chart,
                carrier,
                gap,
            };
            let levered = !matches!(gap, geom_brep::LaneGap::Unwritten);
            hold(
                format!("{edge:?}"),
                None,
                &edge,
                &|at| edge.ending(at).unwrap_or_default(),
                &|at| {
                    let other = pcurve.ending(at);
                    let not_yet = not_yet(definite, at);
                    if other == not_yet {
                        other
                    } else {
                        format!("{other} (pcurve door), not {not_yet}")
                    }
                },
                1 + usize::from(levered),
            );
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Every certification door ends through the one decision table**
    /// (`geom_brep::recourse::Decision`), at a build, at rest and at the
    /// import door. Over the edge door's, the pcurve door's and the two
    /// lanes' rosters, which `nested_coverage_gaps` holds to every
    /// variant, each refusal's `ending` is the table's ending of the
    /// decision it names (`recourse::census`), save where the door reads
    /// the refusal itself first (an incidence refusal by its read, a
    /// stated interval by its span), through the reading `ending` takes.
    /// Every refusal has an ending, save the edge door's arms that name
    /// no decision, listed by name (`no_decision`); and every kind of
    /// decision the table writes is reached by some refusal, so a kind no
    /// door reads any more, or one added with no refusal of any door,
    /// reds by name.
    #[test]
    fn every_refusal_ends_through_the_one_decision_table() {
        use geom_brep::certify::CertifyError;
        use geom_brep::recourse::{DecisionKind, Door, ReadAt, census};
        use std::collections::BTreeSet;
        use strum::IntoEnumIterator as _;

        /// The edge door's arms that name no decision and so end in
        /// none, as filed on
        /// `a-certify-errors-no-decision-arms-end-apart-from-the-one-table`.
        /// An arm demoted to no decision reds until it is added here.
        fn no_decision(e: &CertifyError) -> bool {
            matches!(
                e,
                CertifyError::UnresolvedSurface { .. }
                    | CertifyError::PendingSurface { .. }
                    | CertifyError::Unimplemented
                    | CertifyError::KindUnbuilt { .. }
                    | CertifyError::IntersectionSameSurface { .. }
                    | CertifyError::WrapOnNonPeriodic
                    | CertifyError::FitStated
                    | CertifyError::TangentCertificateUnsupported
                    | CertifyError::TangentDriftUnargued { .. }
                    | CertifyError::PeriodicView(_)
                    | CertifyError::Band(_)
                    | CertifyError::Row {
                        refusal: geom_brep::RowRefusal::OffSide | geom_brep::RowRefusal::Singular,
                        ..
                    }
            )
        }
        let doors = [
            ReadAt::from(Reading::Build),
            Reading::AtRest.into(),
            FileCoincidence::new(1e-6).into(),
        ];
        let certify = super::certify_errors();
        let pcurve = super::pcurve_certify_errors();
        let plane = super::plane_nurbs_refusals();
        let rung3 = super::analytic_rung3_refusals();
        // Per refusal: what it is, the door, its door's ending at a
        // reading, and whether it may end in none.
        type Ending<'a> = Box<dyn Fn(ReadAt) -> Option<String> + 'a>;
        let mut reads: Vec<(String, Door<'_>, Ending<'_>, bool)> = Vec::new();
        for e in &certify {
            let none = no_decision(e);
            reads.push((
                format!("{e:?}"),
                e.into(),
                Box::new(|at| e.ending(at)),
                none,
            ));
        }
        for e in &pcurve {
            reads.push((
                format!("{e:?}"),
                e.into(),
                Box::new(|at| Some(e.ending(at))),
                false,
            ));
        }
        for e in &plane {
            reads.push((
                format!("{e:?}"),
                e.into(),
                Box::new(|at| Some(e.ending(at))),
                false,
            ));
        }
        for e in &rung3 {
            reads.push((
                format!("{e:?}"),
                e.into(),
                Box::new(|at| Some(e.ending(at))),
                false,
            ));
        }
        let mut wrong = Vec::new();
        for (what, door, ending, none) in &reads {
            for at in doors {
                let read = census(*door, at);
                let want = read.own.or(read.table);
                let got = ending(at);
                if got != want {
                    wrong.push(format!(
                        "{what} at {at:?} ends outside the table: {got:?}, not {want:?}"
                    ));
                }
                if got.is_none() != *none {
                    wrong.push(format!(
                        "{what} at {at:?} ends in {got:?}, against the no-decision list"
                    ));
                }
            }
        }
        // The kind a refusal's decision is does not depend on the reading.
        let reached: BTreeSet<DecisionKind> = reads
            .iter()
            .filter_map(|(_, door, ..)| census(*door, Reading::Build).kind)
            .collect();
        for kind in DecisionKind::iter().filter(|kind| !reached.contains(kind)) {
            wrong.push(format!("no refusal ends by the table's {kind:?}"));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
