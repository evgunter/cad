//! Certified carriers: the D4 ¶2 attachment gate for edge geometry.
//!
//! An edge's concrete 3-D curve (its *carrier*) is a derived cache of
//! its intensional description ([`crate::EdgeDescription`]). This module
//! is the only way to marry the two: [`EdgeCurve::certify`] takes an
//! uncertified [`EdgeCurveSpec`] plus the edge's endpoint points and
//! either returns a certified [`EdgeCurve`] — whose fields are private,
//! so **an uncertified carrier is unrepresentable** — or fails with a
//! typed [`CertifyError`] (operation-time enforcement, D4 ¶3). The
//! tier-3 validator runs the same checks at rest
//! ([`EdgeCurve::recertify`]), reading check 6's locus certificate where
//! it covers the edge as it stands
//! ([`crate::LocusCertificate::covers`]).
//!
//! # The deterministic sampling schedule (D9)
//!
//! Certification is closed-form residual evaluation at a **fixed
//! schedule**: [`CERT_SAMPLES`] = 9 parameters
//! `t_i = t₀ + (t₁ − t₀)·(i/8)`, i = 0…8 — endpoints included and
//! ASSIGNED (`t₀` and `t₁` themselves, [`schedule_param`]), the
//! fractions exact dyadics, the arithmetic a fixed association order —
//! so two runs over the same body produce byte-identical
//! [`Certificate`]s. Interior samples (i = 1…7) additionally carry the
//! transversality check for an `Intersection` whose selector is a witness,
//! unless its two walls are planes, whose line is known in advance
//! (endpoint vertices may legitimately sit on chart/surface singularities — cone
//! apexes, sphere poles — where angular classification honestly
//! poisons; residual checks, which never need a gradient, still run at
//! the endpoints).
//!
//! # Dimensional honesty
//!
//! Every classified residual is a **length in meters** against the
//! run's linear band: point-to-point distances directly, implicit
//! surface residuals in the linearized forms of [`crate::implicit`],
//! angular transversality as displacement through its lever arm
//! ([`crate::classify_dihedral`]'s margin). No squared bands, no
//! dimensionless margins.
//!
//! # The stored parameter interval — stated by its construction, certified against the vertices
//!
//! `geom`'s curve convention stands: a construction states an edge's
//! bounds from the quantity that defines them (for example a segment's
//! length, an arc's span, an extrusion distance, a knot domain, a split's
//! certified parameter), and the vertices certify them: the vertices are
//! the authority the bounds are certified against, not their source, and
//! where they are the only definition their distance is the definition
//! (the crate README, "Parameterization conventions"). The
//! [`EdgeCurve`] **stores** the parameter interval, certified: the
//! endpoint-pinning check (check 3) pins `carrier(t₀)`/`carrier(t₁)` to
//! the endpoint points within ε, the span check (check 2) enforces the
//! ratified forward direction (t₁ > t₀) and — for circle carriers — the
//! at-most-one-period winding bound, and the Intersection mid-parameter
//! pin ties the interval's interior to the stored witness; all at
//! attachment and again at tier 3. Storing the certified interval is
//! what keeps periodic carriers total (a full-period scaffolding edge's
//! `(0, τ)` is not recoverable from its coincident endpoints) and keeps
//! bound recovery evaluation-free (no atan2 branch selection). It can
//! never disagree with the vertices by more than ε without failing
//! loudly.

use crate::curve_face::CompositeRead;
use crate::pcurve_cache::EnvelopeRead;
use crate::stated_curve::StatedCurve;
use geom::Curve3;
use geom::Surface;
use geom_core::decision::Escalation;
use geom_core::period::{Exact, Extent, NotForward, Turn, TurnRows, TurnUndecided, Within};
use geom_core::spline::SpanLocate;
use geom_core::{
    Band, BandError, Decide, Decided, Indeterminate, Margin, MarginDiag, Point3, Real, Sign,
};

use crate::contact_certificate::ContactCertificate;
use crate::description::{
    ChartCurve, CurveSelector, EdgeAuthority, EdgeDescription, EdgeDescriptionSpec, Structural,
    SurfacePair, authority_of,
};
use crate::dihedral::{
    DihedralClass, FirstOrderEscalation, decide_positive, decide_reported, wedge_decided,
};
use crate::edge_nurbs::{ChartImages, Run, Shows, SplinePair};
use crate::implicit::implicit_residual;
use crate::keys::{SurfaceKey, SurfaceMiss};
use crate::locus_certificate::LocusCertificate;
use crate::pcurve_cache::IncidenceDoor as _;
use crate::pcurve_cache::{Pcurve, PcurveCertifyError, PcurveCheck, StatedDoor, chart_pcurve_over};
use crate::recourse::{
    Classified, Decision, DoorCheck, ReadAt, Refused, RefusedArm, RefusedSide, SizedDecision,
    SizedPass, SpanDecision, Unsized,
};
use crate::ssi::SsiCertificate;

// **The sized decisions' nouns, each spelled once.** A size noun is the
// head its decision's ending names ("if this {size} is intended"); every
// check word and refusal that tells the decision composes it, through
// these literals for `concat!`.
macro_rules! length_noun {
    () => {
        "length"
    };
}
macro_rules! arc_noun {
    () => {
        "arc"
    };
}
macro_rules! angle_noun {
    () => {
        "angle"
    };
}
macro_rules! curvature_noun {
    () => {
        "curvature difference"
    };
}
macro_rules! headroom_noun {
    () => {
        "headroom"
    };
}
macro_rules! full_turn {
    () => {
        "one full turn of its carrier"
    };
}
macro_rules! crossing_angle {
    () => {
        concat!("the crossing ", angle_noun!())
    };
}
macro_rules! curvature_difference {
    () => {
        concat!("the ", curvature_noun!())
    };
}
pub(crate) use {arc_noun, length_noun};

geom_core::decisions! {
    /// The readings an edge certificate stands on, each a distance or an
    /// angle at a station.
    pub enum CertifyRead {
        /// The carrier is its mapped source.
        MappedSource,
        /// The carrier starts at the edge's start vertex.
        EndpointStart,
        /// The carrier ends at the edge's end vertex.
        EndpointEnd,
        /// The carrier lies on the first surface.
        OnSurface1,
        /// The carrier lies on the second surface.
        OnSurface2,
        /// A tangency's two surfaces meet along the carrier.
        TangentGap,
        /// A tangency's gap is zero over its whole hull.
        TangentGapHullSup,
        /// A tangency's two normals agree or oppose.
        TangentGapOrientation,
        /// A tangency's carrier lies on the first surface.
        TangentOnSurface1,
        /// A tangency's carrier lies on the second surface.
        TangentOnSurface2,
        /// A tangency's two normals are parallel.
        TangentNormalParallel,
        /// A spline carrier's span has a length.
        NurbsSpanMeter,
        /// A line's stated image in a plane is the carrier.
        PlaneImage,
        /// The witness lies on the first surface.
        WitnessOnSurface1,
        /// The witness lies on the second surface.
        WitnessOnSurface2,
        /// The witness is the carrier's point at the middle of the
        /// span.
        WitnessAtMid,
    }
}

geom_core::decisions! {
    /// A stored root against the equation that names it.
    pub enum StoredRootRead {
        /// A spline composite's residual changes sign over the
        /// bracket.
        SplineCompositeBracket,
        /// A conic's residual changes sign over the bracket.
        ConicBracket,
        /// A conic's residual is zero at the root.
        ConicOn,
        /// A crossing with a spline face lies on it.
        SplineFaceOn,
        /// A point's foot on a NURBS surface is where its search
        /// stopped.
        NurbsFoot,
    }
}

geom_core::decisions! {
    /// Check 2 of an edge certificate: the edge's parameter interval.
    pub enum IntervalSpan {
        /// The interval runs forward.
        Forward,
        /// A closed carrier's span has a chord to be read by.
        Chord,
        /// The span runs the way its carrier does.
        Sense,
        /// A periodic span stays short of a full turn.
        Winding,
        /// The span's two bounds decide its turn apart.
        WindingStraddle,
    }
}

geom_core::decisions! {
    /// Whether two charts' rows of one edge are the edge both faces
    /// share.
    pub enum SharedRowRead {
        /// The two rows turn alike at a shared end.
        Turn,
        /// The two charts cross along the row.
        Crossing,
        /// The row's end is a cone's apex.
        Apex,
    }
}

/// The fixed certification sample count (module docs): 9 uniform
/// parameters, endpoints included.
// work-bound: unspendable — every sample is read, and what a miss between them can hide turns on how many
pub const CERT_SAMPLES: u32 = 9;

/// The `sample` a [`CertifyError`] carries when the failing check is
/// **not a sampled one** — currently the chart-image mint, which runs
/// once, before the schedule.
///
/// It is a value no schedule index can take ([`CERT_SAMPLES`] counts
/// 0…8), so a reader can tell "this check has no sample" from "this
/// check failed at sample 0". Reporting `0` there states a schedule
/// point that was never visited, which is a fabricated diagnostic
/// however small it looks.
///
/// The interval checks ([`CertCheck::ParamSpan`]) carry it for the
/// same reason the mint does: the span decision runs ONCE, before the
/// schedule exists.
// work-bound: unspendable — no loop: the index that says a check has no sample
pub const NOT_A_SAMPLE: u32 = u32::MAX;

/// Which certification check a [`CertifyError`] names — the residual
/// taxonomy, one variant per documented check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CertCheck {
    /// The stored parameter interval runs forward over a clear length,
    /// metered as arc length (and a spline carrier's own meter is
    /// positive) — named on
    /// escalations of that decision; its definite failure is
    /// [`CertifyError::IntervalNotForward`], which every public door
    /// reports as its input's [`CertifyError::StatedInterval`].
    ParamSpan,
    /// The lower bound on a spline carrier's length from its knot domain,
    /// metered at its certified speed floor, is definitely positive —
    /// the metre scale [`CertCheck::ParamSpan`] converts the stored
    /// interval by; its definite failure is
    /// [`CertifyError::SpanMeterCollapsed`].
    ParamSpanMeter,
    /// A periodic carrier's stored arc is not over one full turn — short
    /// of one or a whole one ([`geom_core::period::Period::turn`]) — named
    /// on escalations of that decision; its definite failure is
    /// [`CertifyError::WindingExceeded`], which every public door reports
    /// as its input's [`CertifyError::StatedInterval`].
    ParamWinding,
    /// The edge's chart image on a spline wall (an arc rim's exact image,
    /// [`crate::pcurve_cache::PcurveCheck::ParamSpan`]) runs forward over
    /// a clear length — [`CertCheck::ParamSpan`]'s decision on the image, named
    /// on its escalations.
    ImageSpan,
    /// `|carrier(t₀) − start point|` (check 1).
    EndpointStart,
    /// `|carrier(t₁) − end point|` (check 2).
    EndpointEnd,
    /// Intersection: implicit residual against `surface`, one of the
    /// pair, at a sample.
    SurfaceResidual {
        /// The surface the residual is measured against.
        surface: SurfaceKey,
    },
    /// Intersection: the witness point's residual against `surface`,
    /// one of the pair.
    WitnessSurfaceResidual {
        /// The surface the residual is measured against.
        surface: SurfaceKey,
    },
    /// Intersection: `|carrier((t₀ + t₁)/2) − witness|` — the witness
    /// **is** the edge's mid-parameter point (the M2 PR 3 fix-pass
    /// sharpening of the witness contract): together with endpoint
    /// pinning and the circle winding bound this pins *which* arc of
    /// the intersection locus the interval traverses, and in which
    /// direction — the component/side selection the 9 surface-residual
    /// samples alone cannot see (every point of the wrong arc also
    /// lies on both surfaces).
    WitnessMidpoint,
    /// A witness `Intersection`: the crossing angle at an interior
    /// sample, levered to the dihedral displacement margin — must be
    /// definitely transverse. A shared row's contact reading (`row_contact`)
    /// escalates under it too.
    Transversality,
    /// Intersection, rung 3: the uniqueness tube's lower bound on the
    /// crossing angle over its box chain, its certified clearance from
    /// zero — `0` wherever an enclosure straddles, so it never shows the
    /// angle's own size or sign.
    TransversalityTube,
    /// Intersection: the folded lever arm the transversality margin is
    /// metered over at an interior sample, which must be definitely
    /// positive before any angle is read there
    /// ([`crate::DIHEDRAL_ARM`]).
    TransversalityArm,
    /// Intersection: the two surfaces' tangent planes the
    /// transversality margin compares at an interior sample, which must
    /// exist: each surface's implicit gradient nonzero and defined over
    /// the sample point's enclosure. Named when the margin is undefined
    /// because one is not (a point on a cylinder's axis, a sphere's
    /// centre, or an enclosure reaching one). A cone's apex never reaches
    /// this check: the arm gate refuses there first (`crate::WedgeRead::Arm`).
    TangentPlanes,
    /// TangentIntersection: the normal-parallelism defect at an
    /// interior sample — `sin θ` metered at the lever arm `1/κ_rel`
    /// (D2's derived angular threshold ε·κ_rel; C7 jet schedule), or,
    /// where the curvature difference refuses and so no such lever
    /// exists, at the folded lever arm, as the cause of that refusal.
    /// The folded-arm reading also names a refused orientation of the
    /// shared normal ([`CertCheck::TangentGap`]) at any sample, ends
    /// included.
    TangentParallel,
    /// TangentIntersection: the two surfaces' separation along their
    /// shared normal at a sample, `s = r₁ − σ·r₂` (σ the sign of the
    /// two implicit gradients' alignment) — the touch itself, a fact
    /// about the pair rather than the carrier (C7).
    TangentGap,
    /// TangentIntersection: the curvature difference at an interior
    /// sample — the relative transverse normal curvature `|κ_rel|`
    /// metered as the displacement it induces at the folded lever arm
    /// (D4 ¶1), which must be definitely positive (the jet system's
    /// IFT denominator).
    TangentSecondOrder,
    /// TangentIntersection: the touch between samples — the
    /// pair's signed separation `r₁ − σ·r₂` over the edge, each `rᵢ` the
    /// carrier's signed distance from its surface, bounded over the whole
    /// of it ([`crate::TouchMargin`], `CertifyRead::TangentGapHullSup`),
    /// within ε: never a sampled max pretending to be a sup.
    TangentHull,
    /// TangentIntersection: the C2.3-style tube statement on the JET
    /// system — the sampled `|κ_rel|` minus its certified
    /// between-samples drift stays definitely positive over every
    /// span, so the second-order separation (and with it local
    /// uniqueness of the locus) holds along the WHOLE edge, not just
    /// at the schedule points.
    TangentTube,
    /// Scaffold: `|carrier(t_i) − description(s_i)|` at a sample —
    /// the fenced scaffolding arm's meter, the one conventional
    /// residual that has no chart to state itself against (D3).
    MappedSource,
    /// The **mint step** of the collapsed conventional description
    /// (D4): deriving the chart image the meter is stated against.
    /// Not a sampled check — like [`CertCheck::ParamSpan`] it runs
    /// once, and the `sample` field of a [`CertifyError`] naming it
    /// carries the module's not-a-sample sentinel rather than an
    /// index that was never visited.
    ChartImage,
    /// **The class reading** of the mint step: which of the chart's own
    /// curves the carrier is, the lane choice between a closed-form
    /// image and the general one (D3). It records nothing and ends as no
    /// defect: where the class is not shown and no general lane is
    /// written for the pair, the refusal is lever-only "not yet"
    /// ([`crate::recourse::not_yet`]).
    ChartClass,
    /// **The incidence reading** at the mint step: whether the carrier
    /// lies on the chart its description names. A definite miss ends by
    /// the door that reads it, and a read in band in its lever at every
    /// door ([`crate::IncidenceRead::ending`]).
    ChartIncidence,
    /// **The general lane's own reading** at the mint step, where the
    /// class reading sent an on-chart carrier there and the lane cannot
    /// image this pose yet ([`crate::PcurveCheck::GeneralLane`]): "not
    /// yet", as [`CertCheck::ChartClass`].
    GeneralLane,
    /// **The unified conventional meter** (D1): `|C(tᵢ) − S(P(tᵢ))|`
    /// at a sample, C4 verbatim — the ONE statement every collapsed
    /// conventional description makes, whatever certification lane its
    /// [`crate::Pcurve`] belongs to.
    ChartResidual,
    /// **A stated chart image's miss from its carrier**,
    /// `|C(t) − S(P(t))|` for an image the description states rather
    /// than the mint derives: bounded over the span by the door its class
    /// names. A miss is a
    /// contradiction between the image the edge states and the carrier it
    /// is read against, so it ends as one
    /// ([`crate::recourse::RefusedSide::StoredContradiction`]), with no
    /// tolerance offered: the image must follow its carrier.
    StatedImage,
    /// Intersection, plane × NURBS (M7-8): limb 1's on-locus residual
    /// over the schedule's samples, on either operand — the closed-form plane
    /// distance or the certified foot distance on the wall.
    PlaneNurbsOnLocus,
    /// Intersection, plane × NURBS (M7-8): limb 2's certified
    /// **sup-norm** bound over the whole span — the number that
    /// certifies (a bound, never a sampled max).
    PlaneNurbsHull,
    /// Intersection, limb 2 against a NURBS operand:
    /// `|S(P(t)) − C(t)|` at a break of limb 2's composite — the
    /// carrier against the surface point its pcurve names, which bounds
    /// the carrier's miss from the surface from above (C2 limb 1). It is
    /// [`CertCheck::PlaneNurbsHull`]'s quantity read at a point, so past
    /// the band it shows that bound cannot clear, and like it it is a
    /// bound on the miss, never the miss.
    PlaneNurbsHullValue,
    /// Intersection, limb 2 against an analytic operand: the carrier's
    /// residual against it at a point of it, where limb 2's bound did not
    /// clear: a break of its composite, or a line's end against a plane.
    /// It is limb 1's own residual, the implicit form linearized to metres,
    /// at the search, and the carrier's certified distance from the surface
    /// at the edge certificate (`crate::analytic_edge_limbs`).
    AnalyticBreakResidual,
    /// Intersection of two analytic surfaces: the carrier's certified
    /// distance bound from an operand over the edge's whole interval
    /// (`crate::analytic_edge_limbs`'s limb 2, for a carrier of any
    /// kind) — a bound on the miss, never a sampled one.
    AnalyticHull,
    /// Intersection, plane × NURBS (M7-8): the lane's reported
    /// transversality, the minimum sine over the interior samples that
    /// each decided transverse — named when that aggregate is poisoned,
    /// which no geometry and no tolerance reaches.
    PlaneNurbsReportedTransversality,
    /// Intersection, plane × NURBS: the spline face's chart speed along
    /// a parameter direction, which must be positive for a length in
    /// metres to cross into its parameters — zero where the face is
    /// constant along that direction.
    PlaneNurbsChartSpeed,
    /// Intersection, plane × NURBS: the bound on the spline face's chart
    /// speed along a parameter direction, which must be finite — not,
    /// where the face's net is too large for its derivative bound.
    PlaneNurbsChartSpeedBound,
}

/// The check's own name — the noun a refusal about it writes (the
/// three check-naming arms of [`CertifyError`]'s `Display`).
///
/// Written here, on the declaring row, rather than at the refusal: the
/// taxonomy's words are the type's to say once, not each consumer's to
/// re-derive from a variant identifier. The match is exhaustive with no
/// wildcard, so a check the taxonomy gains has no word until someone
/// writes one.
///
/// **Each word is the phrase a person would write, not the variant
/// identifier**, and the sentence around it is what decides that. Every
/// other arm of [`CertifyError`]'s `Display` is English prose about the
/// geometry, so a CamelCase identifier standing in the neighbouring
/// sentence is the odd spelling, not the house one. These rows are also
/// not doors anyone calls: a reader told
/// `EndpointStart` has nothing to reach for with that word, which is
/// what makes an identifier the right rendering where the vocabulary
/// names doors (`verbs`' `VerbKind`) and the wrong one
/// here. The typed field is what a programmatic consumer matches on;
/// this is the sentence for the person reading it.
///
/// **The word carries the KIND of quantity the check meters**, because
/// the sentence cannot. Not every check that reaches
/// [`CertifyError::ResidualExceeded`] meters a residual: some meter a
/// sup bound ([`CertCheck::bounds_a_miss`], today
/// [`CertCheck::TangentHull`]) and [`CertCheck::TangentParallel`] a
/// parallelism defect. A noun owned by the sentence is a noun the
/// sentence cannot get right for every check that reaches it.
///
/// **A sized decision is told in one noun.** Its word names the
/// quantity its definite refusals tell their margin of, on the size its
/// ending names ("if this {size} is intended"), and every spelling
/// composes those nouns from one home: the undecided arm renders through
/// the word, so a word in another noun would name one decision two ways.
impl core::fmt::Display for CertCheck {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // The surface rides the typed field, not the words: a refusal
        // names what it is about without an arena key.
        f.write_str(match self {
            Self::SurfaceResidual { .. } => "the residual against one of the edge's surfaces",
            Self::WitnessSurfaceResidual { .. } => {
                "the witness point's residual against one of the edge's surfaces"
            }
            Self::ParamSpan => {
                return write!(f, "{STORED_INTERVAL}'s {}", SpanDecision::Forward.size());
            }
            Self::ParamWinding => STORED_ARC_HEADROOM,
            Self::ImageSpan => {
                return write!(
                    f,
                    "the {} of the edge's image on its wall's chart",
                    SpanDecision::Forward.size()
                );
            }
            Self::ParamSpanMeter => SPAN_METER,
            Self::EndpointStart => "the start-endpoint residual",
            Self::EndpointEnd => "the end-endpoint residual",
            Self::WitnessMidpoint => "the witness-midpoint residual",
            Self::Transversality => CROSSING_ANGLE,
            Self::TransversalityTube => TUBE_CROSSING_BOUND,
            Self::TransversalityArm => crate::DIHEDRAL_ARM_NOUN,
            Self::TangentPlanes => "the surfaces' tangent planes",
            Self::TangentParallel => "the normal-parallelism defect",
            Self::TangentGap => "the surfaces' separation along their shared normal",
            Self::TangentSecondOrder => CURVATURE_DIFFERENCE,
            Self::TangentHull => "the touch's between-samples bound",
            Self::TangentTube => TUBE_CURVATURE_BOUND,
            Self::MappedSource => "the mapped-source residual",
            Self::ChartImage => "the chart-image mint",
            Self::ChartClass => "the chart-image class reading",
            Self::ChartIncidence => "the carrier's incidence on its chart",
            Self::GeneralLane => "the chart image's general lane",
            Self::ChartResidual => "the unified conventional residual",
            Self::StatedImage => "the stated chart image's miss from its carrier",
            Self::PlaneNurbsOnLocus => "the spline Intersection lane's on-locus residual",
            Self::PlaneNurbsHull => "the spline Intersection lane's sup-norm bound",
            Self::PlaneNurbsHullValue => {
                "the carrier against the surface point its pcurve names, at a break: a \
                 bound on the carrier's distance from the surface"
            }
            Self::AnalyticBreakResidual => {
                "the carrier's residual against an analytic surface, measured at a point of it"
            }
            Self::AnalyticHull => "the carrier's certified distance bound from an analytic surface",
            Self::PlaneNurbsReportedTransversality => {
                concat!(
                    "the spline Intersection lane's reported minimum crossing ",
                    angle_noun!()
                )
            }
            Self::PlaneNurbsChartSpeed => "the spline face's chart speed",
            Self::PlaneNurbsChartSpeedBound => "the spline face's chart-speed bound",
        })
    }
}

/// Typed certification failure (D4 ¶3): actionable, closed enum. The
/// body-side attachment gates (`topo`'s operators and setters) wrap
/// this; the tier-3 validator carries it inside its own error.
///
/// A refused decision carries what its classifier saw: the reporting
/// margin ([`geom_core::MarginDiag`], every lane's own view, `Dual`'s by
/// delegation to its value part) rides [`CertifyError::Escalated`]'s
/// [`Indeterminate`] and every band-decided verdict ([`Refused`]), for
/// the words of the refusal only. A residual's sign-certain exceedance
/// names the check and sample and carries no magnitude: the residual
/// decisions are unsized, so no number changes their ending.
///
/// [`CertifyError::decision`] hands a door the verdict as structure,
/// so an ending it composes for its own reading reads the decision
/// rather than a rendered string.
#[derive(Clone, Copy, Debug, PartialEq)]
// The variant roster `topo`'s sample-coverage row reads (this
// crate's `test-support` feature, test builds only).
#[cfg_attr(
    feature = "test-support",
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(CertifyErrorKind), derive(strum::EnumIter), doc(hidden))
)]
pub enum CertifyError {
    /// **The edge reaches definitely past the session box**
    /// (`SessionBoxRead::Point`, D4 ¶4): a point known to lie on it (an end,
    /// or its carrier's own point over its span) has a coordinate larger
    /// in magnitude than `geom_core::tolerance::SESSION_BOX_EXTENT`. Asked
    /// before any other check ([`crate::session_box::edge_in_box`]), so
    /// no residual is decided on an edge where no two spellings of a
    /// point agree within ε.
    OutsideSessionBox {
        /// The box's extent less the points' reach, metres (negative).
        margin: MarginDiag,
    },
    /// **The edge's carrier's stored extent is past the box the run's
    /// rounding reach reads** (`SessionBoxRead::StoredReach`; the geom-core
    /// README, "Stored lengths"): a stored point, out to its radii along
    /// an axis, past the session box scaled by the reach over its
    /// diagonal, on a carrier not held about a point of the edge. A limit
    /// of the kernel (`[failure.taxonomy]` row 2), not a finding that the
    /// edge is wrong. Asked once the box holds the edge
    /// ([`crate::session_box::edge_in_box`]), before any residual: an edge
    /// past the box has the box's refusal.
    PastRoundingReach {
        /// Which stored point, the bound less its extent, the bound, and
        /// the least ε whose bound holds it.
        past: crate::session_box::PastReach,
    },
    /// **The edge's cover reaches definitely past the session box**
    /// (`SessionBoxRead::Reach`) and no point known to lie on it does: a
    /// limit (`[failure.taxonomy]` row 2), not a finding that the edge
    /// leaves the box.
    SessionBoxUnshown {
        /// The box's extent less the cover's reach, metres (negative).
        margin: MarginDiag,
    },
    /// **The edge has no cover**, so the session box cannot bound its
    /// region, and no finite point of it is past the box: refused at
    /// check 0, before any check decides anything on it. Its standing is
    /// its cause's ([`crate::session_box::EdgeUncoveredCause::refusal`]): a
    /// carrier whose locus is unbounded is a limit, a control net that
    /// bounds no region, a datum that is not finite or an end that is
    /// not a finite point a defect.
    SessionBoxUncovered {
        /// Why the edge has no cover.
        why: crate::session_box::EdgeUncoveredCause,
    },
    /// The collapsed conventional description's **chart image could
    /// not be derived** for this (chart, carrier) pair (D4's mint
    /// door, `crate::chart_pcurve`).
    ///
    /// This is a statement about the GEOMETRY, not about a missing
    /// feature: the named carrier is not a locus of any certified
    /// image class of the named chart — an ellipse on a cone, say,
    /// which no cone chart image can be. It is deliberately distinct
    /// from [`CertifyError::Unimplemented`], which means a described
    /// surface or carrier is of a kind this module refuses wholesale;
    /// collapsing the two would answer "not implemented" to a caller
    /// whose description is simply wrong.
    ChartImageUnavailable {
        /// The chart kind the description named.
        chart: geom::SurfaceKind,
        /// The carrier kind offered against it.
        carrier: geom::CurveKind,
    },
    /// **A stated chart image shown to miss its carrier**
    /// ([`CertCheck::StatedImage`]): the door its class names read
    /// `|C(t) − S(P(t))|` past the band, at a sample of its schedule or
    /// at a located point of its bound over the span. A contradiction
    /// between what the edge states and its geometry, which ends as D4
    /// ¶1 (iv) gives: the kernel's defect at a build, the stored culprit
    /// at rest, the damaged file at the import door. A read in band, and a
    /// bound over the span that clears nothing with no miss located, is
    /// [`CertifyError::Escalated`] under the same check, its lever.
    StatedImageMissed {
        /// The schedule sample, or [`NOT_A_SAMPLE`] for a miss read over
        /// the span (a located point, a fidelity term).
        sample: u32,
        /// What the door saw of the miss, where it kept a number.
        margin: Option<MarginDiag>,
    },
    /// **A description stated a fit** ([`crate::Pcurve::Fitted`]): a fit
    /// is a proposal its lane admitted for a stored row, not a statement
    /// of the edge, so no description holds one (DL5.3). The caller's
    /// error: a stated net is a [`crate::Pcurve::General`] image.
    FitStated,
    /// **A curve other than a line stated to be the crossing of two planes.**
    /// Two planes cross in a line, which its images state ([edges]), and a
    /// witness selects among branches that they do not have. The caller's
    /// error: a spline that runs straight is stated as the line it is.
    PlanesCrossInALine {
        /// The carrier kind offered.
        carrier: geom::CurveKind,
    },
    /// The carrier is not shown off the chart and no closed form images
    /// it, and its general image is not available
    /// ([`PcurveCertifyError::NoGeneralLane`]), for the reason `gap` names:
    /// no general lane is written for this (chart, carrier) pair
    /// ([`crate::LaneGap::Unwritten`], [`CertCheck::ChartClass`]), or the
    /// written lane does not image this pose yet ([`crate::LaneGap::Pose`],
    /// [`CertCheck::GeneralLane`]). Either ends lever-only "not yet", never
    /// as the description's defect.
    NoGeneralLane {
        /// The chart kind the description named.
        chart: geom::SurfaceKind,
        /// The carrier kind offered against it.
        carrier: geom::CurveKind,
        /// Why there is no general image ([`crate::LaneGap`]).
        gap: crate::LaneGap,
    },
    /// The carrier's image on a spline chart was still being refined when a
    /// cap of the kernel's was reached ([`crate::WallImageStop::Spent`]):
    /// no reading of the carrier, and no lane that is not written.
    ImageSpent {
        /// The chart kind the description named.
        chart: geom::SurfaceKind,
        /// The carrier kind offered against it.
        carrier: geom::CurveKind,
        /// The cap that ran out.
        out: geom_core::work::RanOut,
    },
    /// The carrier is not shown on the chart its description names
    /// ([`PcurveCertifyError::Incidence`], [`CertCheck::ChartIncidence`]):
    /// decided off it, read within the band at a pose where the chart
    /// holds no curve of its kind, or in band. Read through
    /// [`Self::incidence_read`].
    Incidence(crate::IncidenceRefusal),
    /// A surface key in the description did not resolve in the owning
    /// body (stale, or the surface does not exist yet — attach the
    /// intrinsic description once its surfaces are in the arena).
    UnresolvedSurface {
        /// The unresolved key.
        key: SurfaceKey,
    },
    /// A surface key in the description names a pending slot: the
    /// face it backs has no surface yet ([`SurfaceMiss::Pending`]), so
    /// nothing can be certified against it.
    PendingSurface {
        /// The pending key.
        key: SurfaceKey,
    },
    /// A described surface is the `Nurbs` kind (no implicit form —
    /// its residual story is the SSI foot-point machinery, not this
    /// module's), or a `Nurbs` carrier arrived under a description that
    /// names no surface to bound it against.
    ///
    /// THREE `Intersection` rungs certify, and this variant is what is
    /// left over. The analytic rung: both operands analytic (M5 PR 9,
    /// C12.3 — the class the curved-boolean zip mints). The **residual ×
    /// NURBS** rung: exactly one plane, sphere, cylinder, cone or torus and one
    /// described NURBS wall, declare-and-check, through the
    /// [`NurbsLane`]. The **NURBS × NURBS** rung: two spline charts,
    /// through the same lane.
    Unimplemented,
    /// A two-surface description (`Intersection`, `TangentIntersection`,
    /// `OnPair`) names one surface twice — a locus on one surface is an
    /// image in its chart, never a pair's.
    IntersectionSameSurface {
        /// The doubly-named key.
        key: SurfaceKey,
    },
    /// A wrap flag on a chart image of a non-periodic surface (a
    /// plane): its chart closes in no direction, so nothing wraps.
    WrapOnNonPeriodic,
    /// The stored parameter interval is not forward: t₁ − t₀, metered
    /// as arc length, did not classify positive. The ratified
    /// vertices-derive-bounds convention — increasing parameter runs
    /// start → end of `he_plus` — is violated by a definitely reversed
    /// interval, a sign-certain refusal.
    ///
    /// A **zero** verdict is band-decided, like every sized decision's
    /// (D4 ¶1 (i)), and what it says depends on the span's own margin.
    /// A span `0 < m ≤ ε` is a real edge shorter than the tolerance, a
    /// size a user may intend, and a tolerance below `m/K` decides it
    /// forward. A span `m ≤ 0` — none, or reversed within the tolerance
    /// — has no size to tighten below. Every public door reports one as
    /// its input's ([`CertifyError::StatedInterval`]), so none returns
    /// this verdict on such a span; built by hand it ends as that refusal
    /// does at a build, in the lever
    /// ([`crate::recourse::RefusedSide::Unminted`]), and at rest it is a
    /// defect of the kernel or the file.
    IntervalNotForward {
        /// The span's verdict, with its reporting margin.
        verdict: Refused,
    },
    /// A spline carrier's knot domain, metered at its certified speed
    /// floor, did not classify positive, so the stored interval has no
    /// metre scale to be measured by. The floor is a conservative lower
    /// bound on the carrier's speed: it reaches zero or below where the
    /// spline stalls or turns back on itself, and where the bound itself
    /// falls short. The knot domain is never the cause: a
    /// [`geom_core::spline::KnotVector`] is strictly forward by
    /// construction, so this verdict is always the floor's.
    SpanMeterCollapsed {
        /// The metered length's verdict, with its reporting margin.
        verdict: Refused,
    },
    /// A periodic carrier's stored interval (a circle's, an ellipse's, a
    /// spiric's) spans definitely more than one full period beyond
    /// tolerance. This closes the 9-sample winding alias (M2 PR 3
    /// fix pass, S1): the uniform schedule `s = i/8` is aliased exactly
    /// by intervals wrong by `8kτ` (the per-sample discrepancy
    /// `(Δ − θ)·i/8` vanishes mod τ iff `Δ = θ + 8kτ`), and with
    /// `0 < Δt ≤ τ` enforced no `k ≠ 0` alias is representable — the
    /// pointwise sample matches then pin the winding *within* the
    /// period. Every public door reports one as its input's
    /// ([`CertifyError::StatedInterval`]), so none returns this refusal;
    /// built by hand it ends as that refusal does at a build, in the
    /// lever ([`crate::recourse::RefusedSide::Unminted`]), and at rest it
    /// is a defect of the kernel or the file.
    WindingExceeded,
    /// **The interval a door was handed runs no clear length forward, or
    /// past one full turn**: the span checks' reading is certainly on
    /// their refused side ([`CertCheck::ParamSpan`],
    /// [`CertCheck::ParamWinding`]), and at a public door
    /// ([`EdgeCurve::certify`], [`EdgeCurve::recertify`] and their `_via`
    /// doors) that is its input — a zero, reversed or past-a-turn
    /// `param_start … param_end`, a chord between coincident points, or a stored arc
    /// re-certified at a band finer than the one it was minted at, where
    /// its headroom read as zero. At a build it ends in the check's
    /// lever; at the import door it ends as any reading of the check's
    /// refused side does there. Where the input is data the kernel
    /// holds, the kernel's call site panics on it instead: a kernel bug.
    StatedInterval {
        /// What the span checks refused, with the reading they refused it
        /// on.
        refused: StatedSpan,
    },
    /// A residual definitely exceeded the escalation threshold: the
    /// cache does not represent the description (D4 ¶2's `residual ≤ ε`
    /// kernel invariant violated beyond doubt).
    ResidualExceeded {
        /// The check that failed.
        check: CertCheck,
        /// The schedule sample index (0…[`CERT_SAMPLES`]−1; 0 for the
        /// witness/endpoint checks).
        sample: u32,
        /// What the classifier saw of the miss, for error reporting only
        /// ([`MarginDiag`]): it rides [`CertifyError::decision`]'s
        /// sign-certain arm into [`Unsized::residual_in_file`], the import
        /// door's words on a definite miss.
        margin: MarginDiag,
    },
    /// `Intersection` only: the levered angle between the tangent planes
    /// did not classify positive at a sample — the transversality
    /// precondition fails, so the locus is not an
    /// `Intersection` (a tangential contact is `TangentIntersection`
    /// territory; a seam is `Seam`).
    NotTransverse {
        /// The interior sample index.
        sample: u32,
        /// Which length levered the angle, on the plane × NURBS lane
        /// ([`crate::PlaneNurbsRefusal::NotTransverse`]). `None` on the
        /// analytic lane, whose arm is the dihedral's folded one
        /// ([`crate::folded_lever_arm`]).
        lever: Option<crate::ssi::PointLever>,
        /// The verdict on the levered angle, with its reporting margin.
        verdict: Refused,
    },
    /// `Intersection` only: the folded lever arm the transversality
    /// margin is metered over was decided not positive at a sample — the
    /// faces' extent there, clamped by how tightly they curve (a cone at
    /// its apex), leaves no width to measure an angle between them over —
    /// the definite arm of [`CertCheck::TransversalityArm`], whose
    /// undecided arm is [`CertifyError::Escalated`].
    ArmCollapsed {
        /// The interior sample index.
        sample: u32,
        /// The arm's verdict, with the margin its ending quotes.
        verdict: Refused,
    },
    /// `TangentIntersection` only: the curvature difference (relative
    /// transverse normal curvature, metered at the folded lever arm)
    /// did not classify positive at a sample — the surfaces
    /// under-determine the locus there (a G2 conventional join's
    /// zero-side margin, or an osculating patch), so the intrinsic
    /// tangent description is not certifiable; the honest description is
    /// conventional (`MappedCurve`), exactly D2's G2-join split. The
    /// **definite** half of a two-tolerance pair: one band-width away the
    /// same margin escalates as [`CertifyError::Escalated`] under
    /// [`CertCheck::TangentSecondOrder`] instead (F6 — an osculating pair
    /// is a sliver at this ε).
    NotSecondOrderSeparated {
        /// The sample index.
        sample: u32,
        /// The verdict on the curvature difference, with its reporting
        /// margin and, on the zero arm, the band (the two-tolerance
        /// pair's shared frame).
        verdict: Refused,
    },
    /// `TangentIntersection` only: the uniqueness tube's margin — the
    /// sampled `|κ_rel|` less its certified drift over the spans, as a
    /// sagitta at the folded arm — did not classify positive. The margin
    /// is a conservative LOWER bound on a non-negative quantity, so
    /// neither verdict is a stored contradiction: the certificate could
    /// not prove separation along the edge.
    TubeNotSeparated {
        /// `Zero` where the lower bound is within the zero band;
        /// `Negative` where the drift definitely exceeds the sampled
        /// separation; with its reporting margin.
        verdict: Refused,
    },
    /// `TangentIntersection` only: the (carrier kind, surface kinds)
    /// triple is outside the jet certificate's certified span-bound
    /// lane (`Line` carriers on `Plane`/`Cylinder`/`Sphere` pairs —
    /// the class the C5 tangent arms mint at M5). A routing boundary
    /// (C12.1: per-class retirement with its proof), never a runtime
    /// fallback.
    TangentCertificateUnsupported,
    /// `TangentIntersection` only: the carrier is a circle off the axis
    /// of a torus or cone operand, where the tube's curvature-drift bound
    /// has no soundness argument
    /// (`work/tang/the-off-coaxial-torus-and-cone-drift-bound-has-no-soundness-argument.md`;
    /// [`crate::TangentSpanBounds::argued_drift`]). A boundary of what the
    /// certificate reaches, never a reading of the input.
    TangentDriftUnargued {
        /// The operand the carrier is off the axis of.
        surface: geom::SurfaceKind,
    },
    /// `TangentIntersection` only: the two surfaces' implicit gradients
    /// agree at one sample and oppose at a later one, each decided, so
    /// their normals change from agreeing to opposing along the edge
    /// (through perpendicular, or at a cone's apex plane) and the pair is
    /// not tangent along the whole edge. A finding about the
    /// description, not about the tolerance.
    TangentOrientationFlips {
        /// The later sample, the first whose orientation differs from
        /// the edge's first.
        sample: u32,
        /// The orientation reading there, as the classifier saw it.
        margin: MarginDiag,
    },
    /// `Intersection`, `TangentIntersection` or a shared row: the one
    /// reading of the faces' contact over the whole edge (C7,
    /// [`crate::contact`]) decided it a crossing over one stretch and a
    /// touch, or a crossing the other way, over the next, so the edge is
    /// neither one crease nor one tangency along its whole span. A finding
    /// about the description, not about the tolerance.
    ContactTurns {
        /// How the faces' contact turns, and where on the reader's cover
        /// ([`crate::MixedStations::Turn`]).
        turn: crate::MixedStations,
    },
    /// `Intersection` or `TangentIntersection`: the one reading of the
    /// faces' contact over the whole edge (C7, [`crate::contact`])
    /// decided it the other class than the samples read, a crossing along
    /// all of an edge described tangent, or a touch along all of one
    /// described as crossing. A finding about the description, not about
    /// the tolerance.
    ContactContrary {
        /// Whether the reading decided a crossing (the samples a
        /// tangency), rather than a touch (the samples a crease).
        crossing: bool,
    },
    /// A classification escalated: the margin landed in the sliver band
    /// or was poisoned (D4 ¶3's escalate-never-guess).
    ///
    /// It renders the classifier's payload; the door that reports it
    /// appends the one ending its decision gives every refused arm
    /// ([`CertifyError::ending`], keyed by `check`). Certification takes
    /// no declaration, so no ending offers one.
    Escalated {
        /// The check that escalated.
        check: CertCheck,
        /// The schedule sample index.
        sample: u32,
        /// The classifier's diagnostic (band + margin view).
        cause: Indeterminate,
    },
    /// The linear band could not be built from the run's tolerance
    /// (absurd ε — see `Band::linear`'s error docs).
    Band(BandError),
    /// `Intersection` with a described spline wall on one side (a
    /// plane) or both: the declare-and-check lane refused, carrying its
    /// own measured number. The carrier was adopted as EVIDENCE; a limb
    /// 2 refusal bounds it through the lane's own image of it on a
    /// spline wall ([`crate::edge_nurbs::PlaneNurbsRefusal::Limb`]).
    PlaneNurbs(crate::edge_nurbs::PlaneNurbsRefusal),
    /// `Intersection` of two analytic surfaces: C2's limbs (the
    /// carrier's distance from each operand, for every carrier kind, and
    /// the uniqueness tube, for a spline carrier) refused, carrying
    /// their own verdict ([`crate::analytic_edge_limbs`]).
    AnalyticRung3(crate::edge_nurbs::AnalyticRung3Refusal),
    /// The edge's carrier is a periodic spline with no clamped view over
    /// the stated interval ([`geom::PeriodicNurbs3::clamped_view`]): the
    /// interval leaves the two turns a view is cut from, or the knot
    /// insertion at an end refused.
    PeriodicView(geom::PeriodicViewError),
    /// `Intersection` under a shared row: the row refused on `surface`,
    /// one of the edge's walls ([`RowRefusal`]).
    Row {
        /// The wall the row refused on.
        surface: SurfaceKey,
        /// What refused.
        refusal: RowRefusal,
    },
}

/// Why a shared row refused on one of its walls
/// ([`CertifyError::Row`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowRefusal {
    /// The wall's certificate of its own row image refused definitely, at
    /// its check (`None` where the refusal was no check's): the row is not
    /// the edge on that wall. A carrier that the certificate reads off the
    /// wall itself is [`CertifyError::Incidence`].
    Image(Option<crate::pcurve_cache::PcurveCheck>),
    /// The wall's certificate of its own row image escalated, at its
    /// check.
    ImageEscalated {
        /// The row certificate's check that escalated.
        check: crate::pcurve_cache::PcurveCheck,
        /// The classifier's diagnostic.
        cause: Indeterminate,
    },
    /// The row is not on a side of the wall's spline chart domain. A
    /// spline wall's shared row is read on a domain side only; an
    /// analytic chart's row is read anywhere on it.
    OffSide,
    /// The wall's chart has no speeds to read the walls' crossing along
    /// the row in ([`crate::ssi::ChartSpeedRefusal`]).
    ChartSpeed(crate::ssi::ChartSpeedRefusal),
    /// The row reaches a singular point of the wall's analytic chart (a
    /// cone's apex, or the axis of a torus that is no ring torus), where
    /// its normal is no first harmonic along the row
    /// ([`crate::row_contact`]).
    Singular,
    /// The surface named as a blend's band is none: a band row states its
    /// contact by the band's description ([`crate::BandRow`]).
    NoBand,
    /// The surface is not the support the band's description names, so the
    /// description says nothing of how the faces meet, and they are not
    /// read to cross along the row.
    NotTheSupport,
    /// The surface is the support the band's description names, of a kind
    /// that no band is certified against
    /// ([`crate::DescribedContact::serves`]).
    UnservedSupport(geom::SurfaceKind),
}

impl RowRefusal {
    /// The decision this refusal is a refused arm of, `None` for the
    /// structural [`RowRefusal::OffSide`], [`RowRefusal::Singular`],
    /// [`RowRefusal::NoBand`], [`RowRefusal::NotTheSupport`] and
    /// [`RowRefusal::UnservedSupport`]. The row image's certificate (an
    /// `IsoArc`'s or an `IsoLine`'s on a spline chart, a closed form's on
    /// an analytic one) reads as an arc rim's does ([`arc_rim_check`]):
    /// definite on the incidence limb it names (the hull bound for one
    /// that names none), undecided at the same routing; a chart speed
    /// reads as the spline lanes' does.
    #[must_use]
    pub fn decision(&self) -> Option<(CertCheck, RefusedArm<'_>)> {
        Some(match self {
            Self::Image(check) => (
                check.map_or(CertCheck::PlaneNurbsHull, arc_rim_check),
                RefusedArm::SignCertain(None),
            ),
            Self::ImageEscalated { check, cause } => {
                (arc_rim_check(*check), RefusedArm::Undecided(cause))
            }
            Self::ChartSpeed(r) => (r.check(), RefusedArm::SignCertain(None)),
            Self::OffSide
            | Self::Singular
            | Self::NoBand
            | Self::NotTheSupport
            | Self::UnservedSupport(_) => return None,
        })
    }
}

/// **The step to a cut of a row**: an end of the bracket the row is read
/// over, or a share of the way along it, at a scalar that carries no
/// tangent. The pieces cover the bracket however it is cut.
fn row_cut<T: Real<Value = T>>(t: f64) -> T {
    T::from_place(t)
}

/// **The walls cross along the whole row**, read over a cover of it
/// ([`crate::ssi::row_crossing`]). Where the reading turns, the walls'
/// tangent planes coincide at a state of the row: a zero crossing, decided
/// as the exact zero it is under its own name (`SharedRowRead::Turn`),
/// definite. Otherwise the least margin, levered over the edge's extent as
/// the tube's is, is a lower bound only: it passes clear of the band, and
/// in the band escalates, since a lower bound there tells no tangency from
/// a crossing too shallow to read. A cover with an unread piece is fed to
/// the same gate as the invalid margin it is, which escalates.
fn row_crossing_verdict<T: Decide>(
    crossing: crate::ssi::RowCrossing,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<(), CertifyError> {
    let escalated = |cause| CertifyError::Escalated {
        check: CertCheck::Transversality,
        sample: NOT_A_SAMPLE,
        cause,
    };
    let least = match crossing {
        crate::ssi::RowCrossing::Turns => {
            let zero = Margin::bound_levered(0.0, extent);
            let decided = crate::dihedral::decide_reported(SharedRowRead::Turn, zero, band)
                .map_err(|e| escalated(e.erased()))?;
            return Err(CertifyError::NotTransverse {
                sample: NOT_A_SAMPLE,
                lever: None,
                verdict: Refused::Zero(crate::recourse::Classified {
                    margin: decided.margin,
                    band,
                    predicate: decided.predicate,
                }),
            });
        }
        crate::ssi::RowCrossing::Clear(least) => least,
        crate::ssi::RowCrossing::Unread => f64::NAN,
    };
    let margin = Margin::bound_levered(least, extent);
    crate::dihedral::decide_positive(SharedRowRead::Crossing, margin, band)
        .map_err(|e| escalated(e.erased()))
}

/// **An analytic pair's contact over its whole edge** (C7): the class
/// the certificate's samples read, `tangency` or a crease, checked
/// against the one reading of the faces' contact over the edge
/// ([`crate::dihedral::pair_contact_class`]). A reading that does not
/// decide the class over the whole edge (one the edge's geometry gives no
/// means, or a crease or touch that leaves the band only short of an
/// end) refutes nothing, and the certificate stands on its samples as an
/// unread edge does. The undecided reading's escalation is on the log all
/// the same, so a drive certifies no leaf on such an edge.
///
/// # Errors
///
/// [`CertifyError::ContactTurns`] where the reading finds the contact
/// turning along the edge; [`CertifyError::ContactContrary`] where it
/// decides the other class over the whole edge.
///
/// The reading is `kept`'s where one covers the edge
/// ([`crate::contact_certificate`]). What comes back is the certificate of
/// it for this edge's to hold, where the class is proved.
fn edge_contact<T: Decide>(
    kept: &[&ContactCertificate<T>],
    surfaces: [&Surface<T>; 2],
    carrier: &geom::Curve3<T>,
    span: (T, T),
    tangency: bool,
    reach: crate::ReachBounds<'_, T>,
    band: Band,
) -> Result<Option<ContactCertificate<T>>, CertifyError> {
    use crate::edge_wedge::ContactRefusal;
    let (class, certificate) =
        crate::dihedral::pair_contact_held(kept, surfaces, carrier, span, tangency, reach, band);
    match class {
        Ok(_) | Err(ContactRefusal::Wedge(crate::WedgeRefusal::InBand(_))) => Ok(certificate),
        Err(ContactRefusal::Wedge(crate::WedgeRefusal::Mixed(turn))) => {
            Err(CertifyError::ContactTurns { turn })
        }
        Err(ContactRefusal::Contrary { crossing }) => {
            Err(CertifyError::ContactContrary { crossing })
        }
    }
}

/// The certification check a chart image's `check` restates where an
/// exact image on a spline chart is refused at it: an arc rim's exact
/// image escalated ([`CertifyError::Escalated`]), or a shared row's image
/// on one of its walls refused ([`RowRefusal::decision`]). Its incidence
/// limb's ([`crate::pcurve_cache::PcurveCheck::incidence_limb`]), and
/// the image's span decision for the span check ([`CertCheck::ImageSpan`]),
/// not the edge's, whose interval it does not decide. A check no `IsoArc`
/// or `IsoLine` certificate runs reads as the hull bound it would feed.
#[must_use]
pub fn arc_rim_check(check: crate::pcurve_cache::PcurveCheck) -> CertCheck {
    match check {
        crate::pcurve_cache::PcurveCheck::ParamSpan => CertCheck::ImageSpan,
        other => other
            .incidence_limb()
            .map_or(CertCheck::PlaneNurbsHull, crate::ssi::SsiLimb::check),
    }
}

impl CertifyError {
    /// The refusal of a surface key that handed no surface: unresolved
    /// or pending.
    pub fn missed(key: SurfaceKey, miss: SurfaceMiss) -> Self {
        match miss {
            SurfaceMiss::Stale => Self::UnresolvedSurface { key },
            SurfaceMiss::Pending => Self::PendingSurface { key },
        }
    }
}

impl core::fmt::Display for CertifyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::OutsideSessionBox { margin } => write!(
                f,
                "the edge reaches {} m past the {:e} m session box, which no coordinate of a \
                 model may exceed (D4 ¶4)",
                margin.readable_below_zero(),
                geom_core::tolerance::SESSION_BOX_EXTENT
            ),
            Self::PastRoundingReach { past } => write!(f, "the edge cannot be read: {past}"),
            Self::SessionBoxUnshown { margin } => write!(
                f,
                "the kernel's bound on the edge reaches {} m past the {:e} m session box, and no \
                 point it reads on the edge does: the edge may lie inside the box or past it, and \
                 a tighter bound, or a point read on such an edge, is not built yet",
                margin.readable_below_zero(),
                geom_core::tolerance::SESSION_BOX_EXTENT
            ),
            Self::SessionBoxUncovered { why } => write!(
                f,
                "{why}, so the kernel cannot show the edge inside the {:e} m session box",
                geom_core::tolerance::SESSION_BOX_EXTENT
            ),
            Self::UnresolvedSurface { key } => {
                write!(f, "surface key {key} does not resolve")
            }
            Self::PendingSurface { key } => {
                write!(f, "surface key {key}: {}", crate::PENDING_SURFACE)
            }
            Self::StatedImageMissed { sample, margin } => {
                CertCheck::StatedImage.write_exceeded(f, *sample)?;
                match margin {
                    Some(margin) => write!(f, ": the image misses its carrier by {margin}"),
                    None => Ok(()),
                }
            }
            Self::ChartImageUnavailable { chart, carrier } => write!(
                f,
                "a conventional description on a {} chart has no \
                 certified chart image for a {} carrier — the locus this \
                 description claims is not one this chart can state",
                chart.name(),
                carrier.name()
            ),
            Self::ImageSpent {
                chart,
                carrier,
                out,
            } => write!(
                f,
                "a conventional description's {} carrier on its {} chart: {}",
                carrier.name(),
                chart.name(),
                crate::WallImageStop::Spent(*out),
            ),
            Self::NoGeneralLane {
                chart,
                carrier,
                gap: crate::LaneGap::Unwritten,
            } => write!(
                f,
                "a conventional description's {} carrier is on its {} chart but is none of \
                 the chart's own curves, and its general image on that chart is not written yet",
                carrier.name(),
                chart.name(),
            ),
            Self::NoGeneralLane {
                chart,
                carrier,
                gap: crate::LaneGap::Pose { piece, channel },
            } => write!(
                f,
                "a conventional description's {} carrier is on its {} chart but is none of \
                 the chart's own curves, and its general image on that chart does not yet cover \
                 this pose: piece {piece}: {}. Recourse: {}",
                carrier.name(),
                chart.name(),
                channel.describe(),
                crate::pcurve_cache::POSE_LEVER,
            ),
            Self::NoGeneralLane {
                chart,
                carrier,
                gap: crate::LaneGap::Envelope,
            } => write!(
                f,
                "a conventional description's {} carrier is on its {} chart but is none of \
                 the chart's own curves, and its general image's certificate on that chart does \
                 not yet bound this pose. Recourse: {}",
                carrier.name(),
                chart.name(),
                crate::pcurve_cache::ENVELOPE_LEVER,
            ),
            Self::NoGeneralLane {
                chart,
                carrier,
                gap: crate::LaneGap::Image,
            } => write!(
                f,
                "a conventional description's {} carrier is on its {} chart but is none of \
                 the chart's own curves, and its general image on that chart does not yet \
                 follow it over this edge. Recourse: {}",
                carrier.name(),
                chart.name(),
                crate::pcurve_cache::IMAGE_LEVER,
            ),
            Self::Incidence(refusal) => refusal.write_at::<CertCheck>(f),
            Self::Unimplemented => write!(
                f,
                "a Nurbs described surface, or a Nurbs carrier whose \
                 description names no surface, cannot be certified in this build — a Nurbs \
                 carrier certifies on the chart of an analytic surface, on a pair of analytic \
                 surfaces, or as the Intersection of two analytic surfaces, of \
                 one plane, sphere, cylinder, cone or torus and one described NURBS wall, or of \
                 two spline charts"
            ),
            Self::IntersectionSameSurface { key } => write!(
                f,
                "a two-surface description names surface {key} twice (a locus \
                 on one surface is an image in its chart)"
            ),
            Self::FitStated => write!(
                f,
                "a description states a fitted chart image: a fit is a stored row's, admitted \
                 by its lane, and a stated net is a general image"
            ),
            Self::PlanesCrossInALine { carrier } => write!(
                f,
                "a description states a {} curve as the crossing of two planes, which is a \
                 line: state the carrier as that line",
                carrier.name()
            ),
            Self::WrapOnNonPeriodic => write!(
                f,
                "wrap edge described on a non-periodic surface (a plane's \
                 chart closes in no direction)"
            ),
            Self::IntervalNotForward { verdict } => {
                StatedSpan::Forward(ForwardReading::Decided(*verdict)).tell(STORED_INTERVAL, f)
            }
            Self::SpanMeterCollapsed { verdict } => write!(
                f,
                "{SPAN_METER} is {} zero (margin {} m), so the stored interval has no proven \
                 metre scale",
                verdict.worded("not shown above", "below"),
                verdict.margin().readable()
            ),
            Self::ArmCollapsed { sample, verdict } => write!(
                f,
                "at sample {sample} the edge is {} {} (margin {} m)",
                verdict.worded("not shown", "not"),
                crate::DIHEDRAL_ARM_CLAUSE,
                verdict.margin().readable()
            ),
            Self::WindingExceeded => {
                StatedSpan::Winding(WindingReading::Exceeded).tell(STORED_INTERVAL, f)
            }
            Self::StatedInterval { refused } => write!(f, "{refused}"),
            Self::PeriodicView(refused) => write!(f, "{refused}"),
            // The check says its own noun ([`CertCheck`]'s `Display`);
            // this sentence decides only the grammar around it. Not
            // every check that reaches this arm meters a residual (a sup
            // bound, `CertCheck::bounds_a_miss`; a parallelism defect),
            // so the noun is not the sentence's to write.
            Self::ResidualExceeded { check, sample, .. } => check.write_exceeded(f, *sample),
            // An arc rim's refusal is told in its own words: the plane
            // lane's `OnPair` reads one as well as the `Intersection` lanes.
            Self::PlaneNurbs(refusal @ crate::edge_nurbs::PlaneNurbsRefusal::ArcRim(_)) => {
                write!(f, "{refusal}")
            }
            Self::PlaneNurbs(refusal) => {
                write!(f, "the spline Intersection lane refused — {refusal}")
            }
            Self::AnalyticRung3(refusal) => write!(
                f,
                "the analytic Intersection's rung-3 certificate refused — {refusal}"
            ),
            Self::Row {
                surface,
                refusal: RowRefusal::OffSide,
            } => write!(
                f,
                "the shared row on surface {surface} is not on a side of its spline chart's \
                 domain: a spline wall's shared row is read on a domain side only"
            ),
            Self::Row {
                surface,
                refusal: RowRefusal::Singular,
            } => write!(
                f,
                "the shared row on surface {surface} reaches a singular point of its chart \
                 (a cone's apex, or the axis of a torus that is no ring torus)"
            ),
            Self::Row {
                surface,
                refusal: RowRefusal::NoBand,
            } => write!(
                f,
                "surface {surface} is named as a blend's band and approximates no blend"
            ),
            Self::Row {
                surface,
                refusal: RowRefusal::NotTheSupport,
            } => write!(
                f,
                "surface {surface} is not the support that the band's description names, and \
                 the band is not read to cross it along the edge"
            ),
            Self::Row {
                surface,
                refusal: RowRefusal::UnservedSupport(kind),
            } => write!(
                f,
                "surface {surface}, the support that the band's description names, is a {}, \
                 and an edge along a blend is certified on a plane, a cylinder, a sphere, a cone or \
                 a ring torus",
                kind.name()
            ),
            Self::Row {
                surface,
                refusal: RowRefusal::Image(Some(check)),
            } => write!(
                f,
                "the image stated for the edge on surface {surface} is not the edge: its \
                 certificate refused at its {} check",
                check.words()
            ),
            Self::Row {
                surface,
                refusal: RowRefusal::Image(None),
            } => write!(
                f,
                "the image stated for the edge on surface {surface} is not the edge: its \
                 certificate refused"
            ),
            Self::Row {
                surface,
                refusal: RowRefusal::ImageEscalated { check, cause },
            } => write!(
                f,
                "the image stated for the edge on surface {surface} could not be certified: its \
                 {} check was undecided — {cause}",
                check.words()
            ),
            Self::Row {
                surface,
                refusal: RowRefusal::ChartSpeed(r),
            } => write!(
                f,
                "the walls' crossing along the shared row could not be read on surface \
                 {surface}: {}",
                r.what()
            ),
            Self::NotTransverse {
                sample,
                lever,
                verdict,
            } => {
                write!(
                    f,
                    "at sample {sample} the faces {} cross (margin {} m of {CROSSING_ANGLE}",
                    verdict.worded("are not shown to", "do not"),
                    verdict.margin().readable()
                )?;
                match lever {
                    Some(lever) => write!(f, ", levered by {lever}")?,
                    None => write!(f, ", levered by {FOLDED_ARM}")?,
                }
                write!(f, "), though the edge's description says they do")
            }
            Self::NotSecondOrderSeparated { sample, verdict } => write!(
                f,
                "at sample {sample} the faces {} curve apart at second order (margin {} m of \
                 {CURVATURE_DIFFERENCE}, levered by {FOLDED_ARM}), so they {} fix where the edge \
                 runs, though its description says they do",
                verdict.worded("are not shown to", "do not"),
                verdict.margin().readable(),
                verdict.worded("might not", "cannot")
            ),
            Self::TubeNotSeparated { verdict } => write!(
                f,
                "along the whole edge {TUBE_CURVATURE_BOUND} is {} zero (margin {} m, levered by \
                 {FOLDED_ARM}), so the faces are not proved to fix where it runs, though its \
                 description says they do",
                verdict.worded("not shown above", "below"),
                verdict.margin().readable()
            ),
            Self::TangentCertificateUnsupported => write!(
                f,
                "this (carrier, surface-pair) class is outside the jet \
                 certificate's certified span-bound lane — the certified class is Line \
                 carriers on Plane/Cylinder/Sphere pairs (classes retire one at a time, \
                 each with its proof; no runtime fallback)"
            ),
            Self::TangentOrientationFlips { sample, margin } => write!(
                f,
                "at sample {sample} the tangent edge's surfaces' normals point the other way \
                 round from its first sample's (orientation margin {}): they change from \
                 agreeing to opposing along it, so the surfaces are not tangent along the \
                 whole edge",
                margin.readable()
            ),
            Self::ContactTurns { turn } => write!(
                f,
                "{turn}: the edge is not one crease or one tangency along its whole span"
            ),
            Self::ContactContrary { crossing: true } => write!(
                f,
                "the faces cross along the whole edge, where its samples read them tangent"
            ),
            Self::ContactContrary { crossing: false } => write!(
                f,
                "the faces touch along the whole edge, where its samples read them crossing"
            ),
            Self::TangentDriftUnargued { surface } => write!(
                f,
                "the tangent edge's circle is off the axis of its {} operand, where the \
                 jet certificate's curvature-drift bound has no soundness argument",
                surface.word()
            ),
            Self::Escalated {
                check: CertCheck::TangentPlanes,
                sample,
                ..
            } => write!(
                f,
                "{} at sample {sample} are undefined: {TANGENT_PLANES_UNDEFINED}",
                CertCheck::TangentPlanes
            ),
            Self::Escalated {
                check,
                sample,
                cause,
            } => check.write_escalated(f, *sample, cause),
            Self::Band(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for CertifyError {}

impl CertifyError {
    /// The decision this refusal is a refused arm of, and which arm, or
    /// `None` for a refusal that is no decision's (an unresolved key, an
    /// unimplemented kind, a band the tolerance cannot form).
    ///
    /// This is the verdict as structure: a door that composes its own
    /// ending reads it here, with the arm's reporting margin, rather
    /// than from a rendered string.
    #[must_use]
    pub fn decision(&self) -> Option<(CertCheck, RefusedArm<'_>)> {
        self.decided()?.check()
    }

    /// **Whether this refusal is of how the edge's two surfaces meet**:
    /// their angle, their touch, or the tube that shows one arc of their
    /// intersection along the edge. Any other is of where the carrier lies
    /// or of what the description states, and a reader that measured the
    /// carrier against each surface apart has read nothing of this one.
    #[must_use]
    pub fn of_the_pair(&self) -> bool {
        use crate::ssi::{SsiDecision, SsiLimb};
        match self {
            Self::TangentCertificateUnsupported
            | Self::TangentDriftUnargued { .. }
            | Self::TangentOrientationFlips { .. }
            | Self::PlaneNurbs(crate::edge_nurbs::PlaneNurbsRefusal::Tube(_))
            | Self::AnalyticRung3(crate::edge_nurbs::AnalyticRung3Refusal::Tube(_)) => true,
            _ => match self.decided() {
                Some(Decision::Check(check, _)) => check.reads_the_pair(),
                Some(
                    Decision::OneArc(_)
                    | Decision::SsiUndecided(SsiDecision::Limb(SsiLimb::Tube), _),
                ) => true,
                _ => false,
            },
        }
    }

    /// **How this refusal ends of a description the kernel built**, on an
    /// exact carrier or a `fitted` one, at the operation that built it,
    /// where that is not as [`Self::ending`] gives (`None`). Only a
    /// measured value shows a miss (C3), so only a measured value blames
    /// the geometry or the kernel's construction:
    ///
    /// - A size read at a point ([`Reads::Point`]), the faces' angle at a
    ///   sample among them, ends as its decision does: in its lever.
    /// - A bound that would not clear ([`Reads::Bound`]), and an enclosure
    ///   too wide to decide, say nothing of either: the kernel's limit.
    ///   Limb 3's one-arc proof, read over boxes, is one.
    /// - A residual read at a point is a miss of a carrier the kernel
    ///   built exactly, its defect; of a fitted one, the fit's.
    ///
    /// Every other decision measures no miss of the carrier, exact or
    /// fitted, and ends as it does anywhere: a lane not written yet, a
    /// budget spent, a foot that would not settle, an input the SSI door
    /// refuses. So does a refusal that is no decision's, in the ending it
    /// has of its own or, with none, in the defect ending.
    fn built_end(&self, fitted: bool) -> Option<crate::recourse::End<'_>> {
        use crate::recourse::End;
        use crate::ssi::SsiDecision;
        let (check, arm) = match self.decided()? {
            Decision::Check(check, arm) => (check, arm),
            // A limb's undecided reading is its check's.
            Decision::SsiUndecided(SsiDecision::Limb(limb), cause) => {
                (limb.check(), RefusedArm::Undecided(cause))
            }
            Decision::OneArc(_) => {
                return Some(End::last_resort(geom_core::KERNEL_LIMIT_RECOURSE));
            }
            Decision::SsiUndecided(..)
            | Decision::Ssi(_)
            | Decision::Fitted(_)
            | Decision::Lever(_)
            | Decision::Unsized(_)
            | Decision::NotYet
            | Decision::KernelLimit(_) => return None,
        };
        let limit = End::Unsized(Unsized::Bound, arm);
        let wide = match arm {
            RefusedArm::Undecided(cause) => cause.margin.over_a_box(),
            RefusedArm::Straddle => true,
            RefusedArm::Zero(_) | RefusedArm::SignCertain(_) => false,
        };
        match (check.reads(), check.ending()) {
            (
                Reads::Bound,
                Ending::Sized(_)
                | Ending::Residual(_)
                | Ending::Unsized(_)
                | Ending::Undefined(_)
                | Ending::NotYet
                | Ending::Incidence
                | Ending::Stated(_),
            ) => Some(limit),
            (Reads::Point, Ending::Sized(_)) if wide => Some(limit),
            (Reads::Point, Ending::Sized(sized)) => Some(End::Sized(sized, arm)),
            (Reads::Point, Ending::Residual(_)) => (!fitted).then_some(End::Defect),
            // No miss of the carrier is measured: a quantity with no value
            // there, a lane not written, and the images' own checks, whose
            // reads tell a miss from none themselves.
            (
                Reads::Point,
                Ending::Unsized(_)
                | Ending::Undefined(_)
                | Ending::NotYet
                | Ending::Incidence
                | Ending::Stated(_),
            ) => None,
        }
    }

    /// The ending of this refusal of a description the kernel built, on a
    /// `fitted` carrier or an exact one, read `at`: a size read at
    /// a point ends in its lever, a bound in the kernel's limit, and a
    /// miss of an exact carrier in the kernel's defect.
    #[must_use]
    pub fn built_ending(&self, fitted: bool, at: impl Into<crate::recourse::ReadAt>) -> String {
        let at = at.into();
        match self.built_end(fitted) {
            Some(end) => end.render(at),
            None => self
                .ending(at)
                .unwrap_or_else(|| crate::recourse::defect_ending(at).to_owned()),
        }
    }

    /// The class of [`Self::built_ending`] at a build ([`crate::recourse::Standing`]).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] where it ends in the defect ending.
    pub fn built_standing(&self, fitted: bool) -> crate::recourse::Standing {
        // reads-at: build — the operation that built the description reads its refusal
        let at = crate::recourse::Reading::Build;
        match self.built_end(fitted) {
            Some(end) => end.standing(at),
            None => self.standing(at).unwrap_or(Err(geom_core::ladder::Aborts)),
        }
    }

    /// **The decision this refusal is a refused arm of**, one per arm
    /// (D4 ¶1 (i)), or `None` for a refusal that is no certification
    /// check's: among them the session box's, whose decisions
    /// (`SessionBoxRead::Reach`, `SessionBoxRead::Point`) are the session's, not
    /// a [`CertCheck`], and end by the box's one recourse wherever they
    /// are read ([`Self::own_ending`]), as the gate's box findings do; the
    /// exhaustive match a new arm names its decision in before it
    /// compiles, which [`Self::ending`] and [`Self::decision`] both read.
    pub(crate) fn decided(&self) -> Option<Decision<'_, CertCheck>> {
        let (check, arm) = match self {
            Self::ResidualExceeded { check, margin, .. } => (
                crate::pcurve_cache::general(*check),
                RefusedArm::SignCertain(Some(*margin)),
            ),
            Self::NotTransverse { verdict, .. } => (CertCheck::Transversality, verdict.arm()),
            Self::NotSecondOrderSeparated { verdict, .. } => {
                (CertCheck::TangentSecondOrder, verdict.arm())
            }
            Self::TubeNotSeparated { verdict } => (CertCheck::TangentTube, verdict.arm()),
            Self::IntervalNotForward { verdict } => (CertCheck::ParamSpan, verdict.arm()),
            Self::SpanMeterCollapsed { verdict } => (CertCheck::ParamSpanMeter, verdict.arm()),
            Self::ArmCollapsed { verdict, .. } => (CertCheck::TransversalityArm, verdict.arm()),
            Self::WindingExceeded => (CertCheck::ParamWinding, RefusedArm::SignCertain(None)),
            Self::Escalated { check, cause, .. } => (
                crate::pcurve_cache::general(*check),
                RefusedArm::Undecided(cause),
            ),
            Self::ChartImageUnavailable { .. } => {
                (CertCheck::ChartImage, RefusedArm::SignCertain(None))
            }
            Self::StatedImageMissed { margin, .. } => {
                (CertCheck::StatedImage, RefusedArm::SignCertain(*margin))
            }
            Self::NoGeneralLane {
                gap: crate::LaneGap::Unwritten,
                ..
            } => (CertCheck::ChartClass, RefusedArm::SignCertain(None)),
            Self::NoGeneralLane {
                gap: crate::LaneGap::Pose { .. } | crate::LaneGap::Envelope | crate::LaneGap::Image,
                ..
            } => (CertCheck::GeneralLane, RefusedArm::SignCertain(None)),
            Self::Incidence(refusal) => (CertCheck::ChartIncidence, refusal.arm()),
            // The SSI door's ending of the same stop.
            Self::ImageSpent { out, .. } => {
                return Some(Decision::Ssi(crate::ssi::SsiError::WallImage(
                    crate::WallImageStop::Spent(*out),
                )));
            }
            Self::PlaneNurbs(refusal) => return Some(refusal.decided()),
            Self::AnalyticRung3(refusal) => return Some(refusal.decided()),
            Self::Row { refusal, .. } => refusal.decision()?,
            Self::OutsideSessionBox { .. }
            | Self::PastRoundingReach { .. }
            | Self::SessionBoxUnshown { .. }
            | Self::SessionBoxUncovered { .. }
            | Self::UnresolvedSurface { .. }
            | Self::PendingSurface { .. }
            | Self::Unimplemented
            | Self::IntersectionSameSurface { .. }
            | Self::WrapOnNonPeriodic
            | Self::FitStated
            | Self::PlanesCrossInALine { .. }
            | Self::TangentCertificateUnsupported
            | Self::TangentDriftUnargued { .. }
            | Self::TangentOrientationFlips { .. }
            | Self::ContactTurns { .. }
            | Self::ContactContrary { .. }
            | Self::StatedInterval { .. }
            | Self::PeriodicView(_)
            | Self::Band(_) => return None,
        };
        Some(Decision::Check(check, arm))
    }

    /// The ending this refusal's decision gives it, read at `at`
    /// ([`Self::decided`], through the one decision table's
    /// [`crate::recourse::Decision::ending`]), or `None` for a refusal
    /// that is no decision's refused arm. A door's input interval ends by
    /// its own ([`StatedSpan::ending`]), and an incidence refusal by its
    /// read.
    ///
    /// `Display` renders the payload alone: where a refusal is read
    /// decides its ending (D4 ¶1 (i)), so the door that reports it
    /// appends this, or renders both through [`CertifyError::render`].
    #[must_use]
    pub fn ending(&self, at: impl Into<ReadAt>) -> Option<String> {
        let at = at.into();
        self.own_ending(at)
            .or_else(|| self.decided().map(|decision| decision.ending(at)))
    }

    /// The ending this door reads off the refusal itself rather than off
    /// its decision, or `None`: a door's input interval by its span, the
    /// session box's refusal and its limit by the box's one recourse
    /// wherever they are read (one limit, one ending, at certification as
    /// at the finished-body gate), an edge with no cover by its cause's
    /// standing, and a carrier's incidence by what
    /// was read, through the one map every incidence ending goes through
    /// ([`crate::IncidenceRead::ending`]).
    pub(crate) fn own_ending(&self, at: ReadAt) -> Option<String> {
        self.with_own_end(|end| end.render(at))
    }

    /// **The ending this door reads off the refusal itself, as the
    /// decision that picks it**, handed to `f` ([`Self::own_ending`],
    /// [`Self::standing`]). An edge described as one tangency that is
    /// not one is a definite contradiction of the description stored or
    /// handed in: it aborts beside its lever.
    fn with_own_end<R>(&self, f: impl FnOnce(crate::recourse::End<'_>) -> R) -> Option<R> {
        match self {
            Self::StatedInterval { refused } => Some(f(refused.end())),
            // The box's recourse: past it is definite (the geometry moves),
            // a cover alone past it is a limit, as at the finished-body
            // gate.
            Self::OutsideSessionBox { .. } => Some(f(crate::recourse::End::Text(
                crate::session_box::SESSION_BOX_RECOURSE.into(),
                Err(geom_core::ladder::Aborts),
            ))),
            Self::SessionBoxUnshown { .. } => Some(f(crate::recourse::End::Text(
                crate::session_box::SESSION_BOX_RECOURSE.into(),
                Ok(geom_core::ladder::Refusal::Limit),
            ))),
            // A limit of the kernel: the geometry moves, and a looser
            // tolerance is named only as the last resort.
            Self::PastRoundingReach { past } => Some(f(crate::recourse::End::Text(
                past.recourse().into(),
                Ok(geom_core::ladder::Refusal::Limit),
            ))),
            // A stored-data fault reads the door's defect culprit, a
            // build's the kernel (D4 ¶1 (iv)), even for a non-finite end:
            // a build door cannot tell a point its caller passed from one
            // an operation constructed and handed it, so the two are one
            // case here (`a_non_finite_end_is_the_doors_defect_wherever_it_came_from`).
            Self::SessionBoxUncovered { why } => Some(f(match why.refusal() {
                Ok(geom_core::ladder::Refusal::Limit) => crate::recourse::End::Text(
                    geom_core::NOT_YET_ENDING.into(),
                    Ok(geom_core::ladder::Refusal::Limit),
                ),
                _ => crate::recourse::End::Defect,
            })),
            Self::TangentOrientationFlips { .. } => Some(f(crate::recourse::End::Text(
                TANGENT_ORIENTATION_FLIPS.into(),
                Err(geom_core::ladder::Aborts),
            ))),
            Self::ContactTurns { .. } => Some(f(crate::recourse::End::Text(
                CONTACT_TURNS.into(),
                Err(geom_core::ladder::Aborts),
            ))),
            Self::ContactContrary { .. } => Some(f(crate::recourse::End::Text(
                CONTACT_CONTRARY.into(),
                Err(geom_core::ladder::Aborts),
            ))),
            _ => self.incidence_read().map(|read| f(read.end())),
        }
    }

    /// **This refusal's standing at `at`**, the class of [`Self::ending`]
    /// ([`crate::recourse::Standing`]): its own ending's where the door
    /// reads one, its decision's otherwise, and `None` for a refusal no
    /// decision owns, whose reader ends it.
    #[must_use]
    pub fn standing(&self, at: impl Into<ReadAt>) -> Option<crate::recourse::Standing> {
        let at = at.into();
        self.with_own_end(|end| end.standing(at))
            .or_else(|| self.decided().map(|decision| decision.standing(at)))
    }

    /// **The incidence read this refusal carries**
    /// ([`crate::IncidenceRead`]): a carrier off its chart, read by its
    /// margin, an incidence reading escalated, or the test's residual
    /// exceeded; `None` for a refusal of anything else. It agrees arm for
    /// arm with the pcurve layer's classifier ([`crate::IncidenceRead::of`]),
    /// which every incidence refusal reaches it through, and is the one
    /// reading of it [`Self::ending`] and a door's classification share.
    #[must_use]
    pub fn incidence_read(&self) -> Option<crate::IncidenceRead> {
        match self {
            Self::Incidence(refusal) => Some(refusal.read()),
            _ => None,
        }
    }

    /// **The chart and carrier kinds this refusal names**, as the pcurve
    /// layer's [`PcurveCertifyError::chart_carrier_kinds`] reads them: an incidence
    /// refusal's where it carries them ([`crate::IncidenceRefusal::kinds`]),
    /// a pair with no general image's, and a pair with no chart image's;
    /// `None` for every other refusal.
    #[must_use]
    pub fn chart_carrier_kinds(&self) -> Option<(geom::SurfaceKind, geom::CurveKind)> {
        match self {
            Self::Incidence(refusal) => refusal.kinds(),
            Self::NoGeneralLane { chart, carrier, .. }
            | Self::ChartImageUnavailable { chart, carrier } => Some((*chart, *carrier)),
            _ => None,
        }
    }

    /// The payload and, where its decision gives one, the ending read at
    /// `at` ([`CertifyError::ending`]).
    #[must_use]
    pub fn render(&self, at: impl Into<ReadAt>) -> String {
        self.with_ending(self.ending(at))
    }

    fn with_ending(&self, ending: Option<String>) -> String {
        match ending {
            Some(ending) => format!("{self}. {ending}"),
            None => self.to_string(),
        }
    }
}

impl crate::recourse::Ended for CertifyError {
    fn ended(&self, at: ReadAt) -> String {
        self.render(at)
    }
}

/// Why the transversality margin is undefined when its tangent planes
/// are ([`CertCheck::TangentPlanes`]): the sentence its refusal says in
/// place of the margin's numbers, which read nothing.
const TANGENT_PLANES_UNDEFINED: &str = "a surface's gradient is zero or undefined somewhere over \
     the enclosure of the point there, so no tangent plane, and no angle between the surfaces, \
     is defined over it";

/// The recourse of [`CertCheck::TangentPlanes`]: a gradient vanishes on
/// a cylinder's axis and at a sphere's centre, and an enclosure reaches one
/// when the point and the surface's axis are enclosed apart by more
/// than the radius, as two images of one widened map are.
const TANGENT_PLANES_RECOURSE: &str = "keep the edge clear of each surface's axis or centre; over \
     a parameter box, a narrower box encloses the edge and its surfaces closer to where they are";

/// How one decision's refusals end: the one table `CertCheck`'s
/// [`DoorCheck::recourse`] reads.
#[derive(Debug)]
enum Ending {
    /// A decision on a size the user may intend ([`SizedDecision`]).
    Sized(SizedDecision),
    /// A decision with no size ([`Unsized`]).
    Unsized(Unsized),
    /// A residual: a decision with no size that passes only at zero, so
    /// its refused margin is a miss ([`Unsized::residual_in_file`]).
    Residual(Unsized),
    /// A quantity undefined over the enclosure it was read on: the
    /// recourse says what is undefined and why, whatever the margin's
    /// numbers, which are not a reading of it.
    Undefined(&'static str),
    /// A lane choice with no general lane written yet (D3): lever-only
    /// "not yet" on every arm.
    NotYet,
    /// A carrier's incidence (D3): a definite miss ended by the door, a
    /// read in band by its lever ([`crate::IncidenceRead::ending`]). A
    /// refused arm does not say which read it was (off and at a pose both
    /// refuse sign-certain), so a refusal that carries its read ends by it
    /// ([`CertifyError::ending`]); the check alone reads it back off the
    /// arm ([`crate::IncidenceRead::arm_ending`]).
    Incidence,
    /// A stated chart image's miss from its carrier
    /// ([`CertCheck::StatedImage`]): a definite miss is a contradiction
    /// between what the edge states and its geometry, the door's culprit
    /// (D4 ¶1 (iv): the kernel's defect at a build, the stored culprit at
    /// rest, the damaged file at import, with no ε_in offer); a read in
    /// band shows neither a miss nor none and ends in the lever at every
    /// door, as an incidence read in band does. The image passes only on
    /// its carrier, so no arm offers a tolerance.
    Stated(crate::recourse::LeverOnly),
}

/// What a check's refused margin is a reading of ([`CertCheck::reads`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reads {
    /// The quantity itself, where it was measured.
    Point,
    /// A certified bound on it, which where it does not clear shows
    /// nothing of the quantity (C3).
    Bound,
}

/// **What a span check refused of a door's input**
/// ([`CertifyError::StatedInterval`]): the decision, each carrying the
/// reading it refused on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StatedSpan {
    /// [`CertCheck::ParamSpan`]'s decision refused.
    Forward(ForwardReading),
    /// [`CertCheck::ParamWinding`]'s decision refused.
    Winding(WindingReading),
}

/// The reading [`CertCheck::ParamSpan`] refused a door's input on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ForwardReading {
    /// Decided past the band ([`CertifyError::IntervalNotForward`]).
    Decided(Refused),
    /// In band wholly on the refused side ([`CertifyError::Escalated`]).
    InBand(Indeterminate),
}

/// The reading [`CertCheck::ParamWinding`] refused a door's input on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WindingReading {
    /// Decided past the band ([`CertifyError::WindingExceeded`]), which
    /// keeps no number.
    Exceeded,
    /// Undecided with its margin wholly on the refused side, an overlap
    /// past a turn ([`CertifyError::Escalated`]). A turn left unsettled
    /// with its margin not wholly over — a short edge whose two readings
    /// straddle the band — is no reading of the input's, and stays the
    /// check's own escalation.
    InBand(Indeterminate),
}

impl StatedSpan {
    /// The span check's refusal `error` is ([`CertCheck::span`]), where
    /// its refused side is one no kernel construction produces and its
    /// reading is certainly on that side.
    fn of(error: &CertifyError) -> Option<Self> {
        let refused = match *error {
            CertifyError::IntervalNotForward { verdict } => {
                Self::Forward(ForwardReading::Decided(verdict))
            }
            CertifyError::WindingExceeded => Self::Winding(WindingReading::Exceeded),
            CertifyError::Escalated {
                check: CertCheck::ParamSpan,
                cause,
                ..
            } => Self::Forward(ForwardReading::InBand(cause)),
            CertifyError::Escalated {
                check: CertCheck::ParamWinding,
                cause,
                ..
            } => Self::Winding(WindingReading::InBand(cause)),
            _ => return None,
        };
        let (decision, side @ RefusedSide::Unminted) = refused.check().span()? else {
            return None;
        };
        decision
            .on(side)
            .certainly_refused(refused.arm())
            .then_some(refused)
    }

    /// **A public door's reading of a refusal**: a span check's refusal
    /// certainly on its refused side is the door's input
    /// ([`CertifyError::StatedInterval`]); every other refusal stands.
    fn at_a_door(error: CertifyError) -> CertifyError {
        Self::of(&error).map_or(error, |refused| CertifyError::StatedInterval { refused })
    }

    /// The check that refused.
    #[must_use]
    pub const fn check(self) -> CertCheck {
        match self {
            Self::Forward(_) => CertCheck::ParamSpan,
            Self::Winding(_) => CertCheck::ParamWinding,
        }
    }

    /// The span decision that refused ([`CertCheck::span`] of
    /// [`StatedSpan::check`]).
    #[must_use]
    pub fn decision(self) -> SpanDecision {
        self.check().span_check().0
    }

    /// The refused arm its reading is.
    fn arm(&self) -> RefusedArm<'_> {
        match self {
            Self::Forward(ForwardReading::Decided(verdict)) => verdict.arm(),
            Self::Winding(WindingReading::Exceeded) => RefusedArm::SignCertain(None),
            Self::Forward(ForwardReading::InBand(cause))
            | Self::Winding(WindingReading::InBand(cause)) => RefusedArm::Undecided(cause),
        }
    }

    /// The ending it carries, read at `at` (D4 ¶1 (iv)): the check's
    /// lever at a build; at the import door, within ε_in the door's one
    /// sentence and the lever, and past it as the check's refused side
    /// is there.
    #[must_use]
    pub fn ending(&self, at: impl Into<ReadAt>) -> String {
        self.end().render(at)
    }

    /// [`Self::ending`]'s [`crate::recourse::End`].
    #[must_use]
    pub fn end(&self) -> crate::recourse::End<'_> {
        crate::recourse::End::Sized(self.check().span_ending(), self.arm())
    }
}

/// [`CertifyError::TangentOrientationFlips`]'s ending, at every reading:
/// the tolerance is not what refused, the description is.
const TANGENT_ORIENTATION_FLIPS: &str = "Recourse: the edge is not one tangency along its whole \
     span; split it where the surfaces' normals turn, or describe it by how the surfaces meet \
     there";

/// [`CertifyError::ContactTurns`]'s ending, at every reading: the
/// tolerance is not what refused, the description is.
const CONTACT_TURNS: &str = "Recourse: the edge is not one crease or one tangency along its \
     whole span; split it where the faces turn tangent, or describe each stretch by how the \
     faces meet there";

/// [`CertifyError::ContactContrary`]'s ending, at every reading: the
/// tolerance is not what refused, the description is.
const CONTACT_CONTRARY: &str = "Recourse: describe the edge by how its faces meet along it, a \
     crossing as an intersection and a touch as a tangent intersection";

/// The subject a refusal of the edge's own stored interval tells its span
/// decision of ([`CertifyError::IntervalNotForward`],
/// [`CertifyError::WindingExceeded`]).
const STORED_INTERVAL: &str = "the stored parameter interval";

/// The subject a door's refusal of its input tells its span decision of
/// ([`StatedSpan`]'s `Display`).
const GIVEN_INTERVAL: &str = "this edge's parameter interval";

/// What [`SpanDecision::Winding`]'s arc is short of.
const FULL_TURN: &str = full_turn!();

/// What [`SpanDecision::Winding`]'s margin measures on its arc: the
/// label of that margin in a refusal of it.
const HEADROOM: &str = headroom_noun!();

/// The quantity [`CertCheck::ParamWinding`] decides, on the arc its size
/// names: its word.
const STORED_ARC_HEADROOM: &str = concat!(
    "the stored ",
    arc_noun!(),
    "'s ",
    headroom_noun!(),
    " to ",
    full_turn!()
);

/// The quantity [`CertCheck::ParamSpanMeter`] decides: its word, and the
/// subject of [`CertifyError::SpanMeterCollapsed`].
const SPAN_METER: &str = concat!(
    "the lower bound on the spline carrier's ",
    length_noun!(),
    " from its metered knot domain"
);

/// The quantity [`CertCheck::Transversality`] decides: its word, and the
/// noun of its margin in [`CertifyError::NotTransverse`].
pub(crate) const CROSSING_ANGLE: &str = crossing_angle!();

/// The quantity [`CertCheck::TransversalityTube`] decides: its word, and
/// the subject of each refusal of it (`TubeStraddles` at the plane ×
/// NURBS lane, the analytic rung 3 and the SSI door).
pub(crate) const TUBE_CROSSING_BOUND: &str =
    concat!("the uniqueness tube's lower bound on ", crossing_angle!());

/// The quantity [`CertCheck::TangentSecondOrder`] decides: its word, and
/// the noun of its margin in [`CertifyError::NotSecondOrderSeparated`].
const CURVATURE_DIFFERENCE: &str = curvature_difference!();

/// The quantity [`CertCheck::TangentTube`] decides: its word, and the
/// subject of [`CertifyError::TubeNotSeparated`].
const TUBE_CURVATURE_BOUND: &str = concat!(
    "the second-order tube's lower bound on ",
    curvature_difference!()
);

/// What an analytic-lane margin of the crossing angle or the curvature
/// difference is in metres: the quantity levered by the arm it is read
/// over (the faces' folded arm, [`crate::folded_lever_arm`]).
const FOLDED_ARM: &str = "the arm it is read over";

impl StatedSpan {
    /// **The span decisions' one sentence**, told of `given`: a door's
    /// input ([`GIVEN_INTERVAL`]) or the stored interval
    /// ([`STORED_INTERVAL`]). The words come from the verdict, never its
    /// number: only a decided negative runs backwards by an amount.
    fn tell(self, given: &str, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Forward(ForwardReading::Decided(Refused::Negative { margin })) => write!(
                f,
                "{given} runs backwards by {} m",
                margin.readable_below_zero()
            ),
            Self::Forward(reading) => {
                let length = match reading {
                    ForwardReading::Decided(verdict) => verdict.margin(),
                    ForwardReading::InBand(cause) => cause.margin,
                };
                write!(
                    f,
                    "{given} is not shown to run forward ({} {} m)",
                    SpanDecision::Forward.size(),
                    length.readable()
                )
            }
            Self::Winding(WindingReading::Exceeded) => {
                write!(f, "{given} spans more than {FULL_TURN}")
            }
            Self::Winding(WindingReading::InBand(cause)) => write!(
                f,
                "{given} is not shown to stay within {FULL_TURN} ({HEADROOM} {} m)",
                cause.margin.readable()
            ),
        }
    }
}

impl core::fmt::Display for StatedSpan {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.tell(GIVEN_INTERVAL, f)
    }
}

/// The lever of a tangency the second order or the tube decides: one
/// sentence for both checks.
const TANGENT_CURVATURE_LEVER: &str =
    geom_core::move_lever!("so the faces curve apart more clearly where they touch");

/// The lever of both transversality decisions: the sampled angle and
/// the uniqueness tube's bound are moved by the same change.
const CROSS_LEVER: &str = geom_core::move_lever!("so the surfaces cross at a clearer angle");

impl<'a> Decision<'a, CertCheck> {
    /// The certification check this decision is a refused arm of, where
    /// it is one: a check of this door, or a certificate limb's check for
    /// a limb escalated at the SSI door.
    pub(crate) fn check(&self) -> Option<(CertCheck, RefusedArm<'a>)> {
        match *self {
            Self::Check(check, arm) => Some((check, arm)),
            Self::SsiUndecided(crate::ssi::SsiDecision::Limb(limb), cause) => {
                Some((limb.check(), RefusedArm::Undecided(cause)))
            }
            Self::SsiUndecided(..)
            | Self::Ssi(_)
            | Self::OneArc(_)
            | Self::Fitted(_)
            | Self::Lever(_)
            | Self::Unsized(_)
            | Self::NotYet
            | Self::KernelLimit { .. } => None,
        }
    }
}

impl CertCheck {
    /// Whether this check refuses on a certified upper bound on a miss
    /// rather than on the miss: its refusal says only that the
    /// certificate cannot show the cache is the description.
    #[must_use]
    pub fn bounds_a_miss(self) -> bool {
        matches!(self.ending(), Ending::Residual(Unsized::Bound))
    }

    /// Whether this check decides the quantity its word names, measured,
    /// or a certified bound on it.
    const fn reads(self) -> Reads {
        match self {
            Self::ParamSpanMeter
            | Self::TransversalityTube
            | Self::TangentTube
            | Self::TangentHull
            | Self::PlaneNurbsHull
            | Self::PlaneNurbsHullValue
            | Self::AnalyticHull
            | Self::PlaneNurbsChartSpeedBound => Reads::Bound,
            Self::ParamSpan
            | Self::ParamWinding
            | Self::ImageSpan
            | Self::EndpointStart
            | Self::EndpointEnd
            | Self::SurfaceResidual { .. }
            | Self::WitnessSurfaceResidual { .. }
            | Self::WitnessMidpoint
            | Self::Transversality
            | Self::TransversalityArm
            | Self::TangentPlanes
            | Self::TangentParallel
            | Self::TangentGap
            | Self::TangentSecondOrder
            | Self::MappedSource
            | Self::ChartImage
            | Self::ChartClass
            | Self::ChartIncidence
            | Self::GeneralLane
            | Self::ChartResidual
            | Self::StatedImage
            | Self::PlaneNurbsOnLocus
            | Self::AnalyticBreakResidual
            | Self::PlaneNurbsReportedTransversality
            | Self::PlaneNurbsChartSpeed => Reads::Point,
        }
    }

    /// Whether this check reads how the edge's two surfaces meet, their
    /// angle and their touch, rather than where the carrier lies
    /// ([`CertifyError::of_the_pair`]).
    const fn reads_the_pair(self) -> bool {
        match self {
            Self::Transversality
            | Self::TransversalityTube
            | Self::TransversalityArm
            | Self::TangentPlanes
            | Self::TangentParallel
            | Self::TangentGap
            | Self::TangentSecondOrder
            | Self::TangentHull
            | Self::TangentTube => true,
            Self::ParamSpan
            | Self::ParamSpanMeter
            | Self::ParamWinding
            | Self::ImageSpan
            | Self::EndpointStart
            | Self::EndpointEnd
            | Self::SurfaceResidual { .. }
            | Self::WitnessSurfaceResidual { .. }
            | Self::WitnessMidpoint
            | Self::MappedSource
            | Self::ChartImage
            | Self::ChartClass
            | Self::ChartIncidence
            | Self::GeneralLane
            | Self::ChartResidual
            | Self::StatedImage
            | Self::PlaneNurbsOnLocus
            | Self::PlaneNurbsHull
            | Self::PlaneNurbsHullValue
            | Self::AnalyticBreakResidual
            | Self::AnalyticHull
            // A poisoned aggregate of angles that each decided: a defect.
            | Self::PlaneNurbsReportedTransversality
            | Self::PlaneNurbsChartSpeed
            | Self::PlaneNurbsChartSpeedBound => false,
        }
    }

    /// **The span decision this check reads, and the side it refuses
    /// on** — the one map from a check to a [`SpanDecision`].
    ///
    /// - The edge's interval ([`CertCheck::ParamSpan`],
    ///   [`CertCheck::ParamWinding`]): a side no kernel construction
    ///   produces. Every public door reports a reading certainly on it as
    ///   its input's ([`CertifyError::StatedInterval`]), and where that
    ///   input is data the kernel holds, the kernel's call site panics on
    ///   it as a kernel bug.
    /// - The span of the edge's image on a spline wall
    ///   ([`CertCheck::ImageSpan`]): a stored contradiction. The kernel
    ///   derives the image at the band the operation passes, where a
    ///   span its edge's mint decided forward can read in band at a
    ///   looser one.
    pub(crate) const fn span(self) -> Option<(SpanDecision, RefusedSide)> {
        match self {
            Self::ParamSpan => Some((SpanDecision::Forward, RefusedSide::Unminted)),
            Self::ParamWinding => Some((SpanDecision::Winding, RefusedSide::Unminted)),
            Self::ImageSpan => Some((SpanDecision::Forward, RefusedSide::StoredContradiction)),
            _ => None,
        }
    }

    /// [`CertCheck::span`] of a check the caller holds to be a span
    /// check; any other check here is a kernel bug.
    fn span_check(self) -> (SpanDecision, RefusedSide) {
        let Some(span) = self.span() else {
            unreachable!("{self:?} is a span check")
        };
        span
    }

    /// The decision a span check's refusal ends by: its span decision
    /// on its refused side.
    fn span_ending(self) -> SizedDecision {
        let (decision, side) = self.span_check();
        decision.on(side)
    }

    /// How this decision's refusals end: its own lever, and what it
    /// passes on, where it passes on a nonzero sign; otherwise the way
    /// its definite refusal ends.
    fn ending(self) -> Ending {
        match self {
            Self::ParamSpan | Self::ParamWinding | Self::ImageSpan => {
                Ending::Sized(self.span_ending())
            }
            // The floor is a conservative lower bound, so a definite
            // refusal of it is the certificate's limit, which the lever
            // reaches, never a stored contradiction.
            Self::ParamSpanMeter => Ending::Sized(SizedDecision {
                lever: geom_core::move_lever!(
                    "so this spline edge runs steadily forward, never \
                        stalling or turning back"
                ),
                size: length_noun!(),
                passes: SizedPass::Positive,
                side: RefusedSide::Lever,
                no_size: Some(
                    "if it does neither, the speed floor has reached its limit, which is worth \
                     reporting",
                ),
            }),
            Self::Transversality => Ending::Sized(SizedDecision {
                lever: CROSS_LEVER,
                size: angle_noun!(),
                passes: SizedPass::Positive,
                side: RefusedSide::StoredContradiction,
                no_size: None,
            }),
            // The tube's clearance is a conservative lower bound, so a
            // definite refusal of it is the certificate's limit, which the
            // lever reaches, never a stored contradiction.
            Self::TransversalityTube => Ending::Sized(SizedDecision {
                lever: CROSS_LEVER,
                size: angle_noun!(),
                passes: SizedPass::Positive,
                side: RefusedSide::Lever,
                no_size: None,
            }),
            Self::TransversalityArm => Ending::Sized(crate::DIHEDRAL_ARM),
            Self::TangentPlanes => Ending::Undefined(TANGENT_PLANES_RECOURSE),
            Self::TangentSecondOrder => Ending::Sized(SizedDecision {
                lever: TANGENT_CURVATURE_LEVER,
                size: curvature_noun!(),
                passes: SizedPass::Positive,
                side: RefusedSide::StoredContradiction,
                no_size: None,
            }),
            // The tube's margin is a conservative lower bound, so a
            // definite refusal of it is the certificate's limit, which
            // the lever reaches, never a stored contradiction.
            Self::TangentTube => Ending::Sized(SizedDecision {
                lever: TANGENT_CURVATURE_LEVER,
                size: curvature_noun!(),
                passes: SizedPass::Positive,
                side: RefusedSide::Lever,
                no_size: None,
            }),
            // Exact constructions: the endpoints and witness the kernel
            // placed, the seam and the declared source it restates, the
            // closed-form chart image and its coefficients, the tangent
            // carrier's own normals, and the touch of the two surfaces a
            // tangency places (the gap reads the pair, not the carrier,
            // so no fit is in it).
            Self::EndpointStart
            | Self::EndpointEnd
            | Self::WitnessSurfaceResidual { .. }
            | Self::WitnessMidpoint
            | Self::TangentParallel
            | Self::TangentGap
            | Self::MappedSource
            | Self::ChartResidual => Ending::Residual(Unsized::Defect),
            Self::StatedImage => Ending::Stated(crate::recourse::LeverOnly {
                lever: geom_core::move_lever!(
                    "so the chart image this edge states follows its carrier"
                ),
            }),
            Self::ChartImage => Ending::Unsized(Unsized::Defect),
            // A lane choice (D3): no defect and no tolerance on any arm.
            Self::ChartClass | Self::GeneralLane => Ending::NotYet,
            // A residual, not a class gate (D3), ended by its read.
            Self::ChartIncidence => Ending::Incidence,
            // A fold over samples that each decided transverse: a poison
            // that survives it is the kernel's.
            Self::PlaneNurbsReportedTransversality => Ending::Unsized(Unsized::Defect),
            // A face constant along a parameter direction is the face's
            // own degeneracy, and the stored face is what the lever
            // edits, so it ends in the lever at rest too.
            Self::PlaneNurbsChartSpeed => Ending::Sized(SizedDecision {
                lever: geom_core::move_lever!(
                    "so the spline face varies along both of its \
                        parameter directions"
                ),
                size: "degenerate face",
                passes: SizedPass::Positive,
                side: RefusedSide::Lever,
                no_size: None,
            }),
            // An unbounded derivative is the face's scale: the lever is
            // the model's size.
            Self::PlaneNurbsChartSpeedBound => Ending::Sized(SizedDecision {
                lever: "move the geometry to a scale where the spline face's control points \
                        stay well inside the range of finite numbers",
                size: "scale",
                passes: SizedPass::Positive,
                side: RefusedSide::Lever,
                no_size: None,
            }),
            // Approximations: a fitted intersection carrier on its
            // surfaces, and the plane × NURBS lane's on-locus limb. The
            // surface residuals take the fit's ending for EVERY carrier,
            // the exact analytic ones too, where a miss would be a defect:
            // the routing reads the decision alone and cannot see which
            // kind of carrier it measured.
            Self::SurfaceResidual { .. }
            | Self::PlaneNurbsOnLocus
            | Self::AnalyticBreakResidual => Ending::Residual(Unsized::Fit),
            // Certified bounds on the miss: the tangent lane's sag bound,
            // the two hull limbs, and the NURBS hull's value at a break.
            Self::TangentHull
            | Self::PlaneNurbsHull
            | Self::PlaneNurbsHullValue
            | Self::AnalyticHull => Ending::Residual(Unsized::Bound),
        }
    }
}

impl crate::pcurve_cache::IncidenceDoor for CertCheck {
    const INCIDENCE: Self = Self::ChartIncidence;

    /// The not-a-sample sentinel renders as words, not as 4294967295: a
    /// diagnostic whose whole purpose is to stop claiming a schedule point
    /// it never visited should not then print a number that looks like
    /// one.
    fn write_escalated(
        self,
        f: &mut core::fmt::Formatter<'_>,
        sample: u32,
        cause: &Indeterminate,
    ) -> core::fmt::Result {
        if sample == NOT_A_SAMPLE {
            write!(f, "{self} (not a sampled check) escalated: ")?;
        } else {
            write!(f, "{self} at sample {sample} escalated: ")?;
        }
        write!(f, "{}", cause.payload())
    }

    fn write_exceeded(self, f: &mut core::fmt::Formatter<'_>, sample: u32) -> core::fmt::Result {
        if sample == NOT_A_SAMPLE {
            write!(f, "{self} (not a sampled check)")?;
        } else {
            write!(f, "{self} at sample {sample}")?;
        }
        let claim = if self.bounds_a_miss() {
            "the certificate cannot show the cache represents the description"
        } else {
            "the cache does not represent the description"
        };
        write!(f, " definitely exceeds the tolerance band ({claim}, D4 ¶2)")
    }

    fn write_decided(
        f: &mut core::fmt::Formatter<'_>,
        (chart, carrier): (geom::SurfaceKind, geom::CurveKind),
        why: &'static str,
        margin: Option<crate::OffMargin>,
    ) -> core::fmt::Result {
        match margin {
            // Not shown off the chart: read AT a pose where the chart holds
            // no curve of its kind, which says nothing about whether it lies
            // on it.
            Some(crate::OffMargin::InBand(_)) => write!(
                f,
                "the {} is no curve of the {} chart its description names at this \
                 tolerance: it sits, within the band, at a pose where that chart holds no {} \
                 ({why})",
                carrier.name(),
                chart.name(),
                carrier.name()
            ),
            None | Some(crate::OffMargin::Past(_)) => write!(
                f,
                "the {} does not lie on the {} chart its description names ({why})",
                carrier.name(),
                chart.name()
            ),
        }
    }
}

impl DoorCheck for CertCheck {
    /// The one ending a refusal of this check carries on `arm`, read at `at`
    /// (D4 ¶1 (i)): computed from the decision and its verdict, never from a
    /// predicate name.
    ///
    /// - A decision on a size (it passes on a nonzero sign) ends as
    ///   [`SizedDecision::recourse`] gives: its lever, the conditional
    ///   tolerance on a band-decided arm, and on a reading certainly on its
    ///   refused side what that side is ([`crate::recourse::RefusedSide`],
    ///   D4 ¶1 (iv)).
    /// - A residual or a form selection has no size. Every arm ends in the
    ///   kernel-defect ending where the kernel built the geometry exactly
    ///   (the file's too, at rest), except an undecided arm past a build,
    ///   which is reported as undecided ([`Unsized::recourse`]). Where the kernel
    ///   approximated, an arm read at a build, and an undecided arm read at
    ///   rest, end in the last resort; a definite arm at rest ends in the
    ///   file's defect ending, since no loosening repairs a stored
    ///   contradiction. A certified bound on the miss ends in the last resort
    ///   on every arm: a loose bound contradicts nothing stored.
    /// - At the STEP import door ([`ReadAt::File`]) the file's declared
    ///   coincidence distance picks the words: a sized decision's as
    ///   [`SizedDecision::recourse`] gives; a residual's miss within ε_in but
    ///   beyond ε, or a bound on it wholly within ε_in, names
    ///   re-exporting the file more precisely ([`Unsized::residual_in_file`]); and past ε_in a
    ///   defect ending names the file ([`ReadAt::culprit`]), sized or not.
    fn recourse(self, arm: RefusedArm<'_>, at: impl Into<ReadAt>) -> String {
        let at = at.into();
        match (self.ending(), at) {
            // reads-at: import — the residual's ending at the import door names the file
            (Ending::Residual(residual), ReadAt::File(file)) => {
                residual.residual_in_file(arm, file)
            }
            _ => self.end(arm).render(at),
        }
    }

    fn end(self, arm: RefusedArm<'_>) -> crate::recourse::End<'_> {
        use crate::recourse::End;
        match self.ending() {
            Ending::Sized(sized) => End::Sized(sized, arm),
            Ending::Unsized(no_size) | Ending::Residual(no_size) => End::Unsized(no_size, arm),
            Ending::Undefined(recourse) => End::Text(
                geom_core::lever_recourse(recourse, None).into(),
                Ok(geom_core::ladder::Refusal::InBand),
            ),
            Ending::NotYet => End::NotYet(arm),
            Ending::Incidence => crate::IncidenceRead::arm_end(arm),
            Ending::Stated(lever) => match arm {
                RefusedArm::SignCertain(_) => End::Unsized(Unsized::Defect, arm),
                RefusedArm::Zero(_) | RefusedArm::Undecided(_) | RefusedArm::Straddle => {
                    End::Lever(lever, arm)
                }
            },
        }
    }
}

/// The tangent lane's uniqueness tube: the sampled `|κ_rel|` minimum (the
/// schedule's every sample, its ends included) less its certified drift,
/// as a sagitta at the least folded arm, must classify
/// positive ([`crate::dihedral::tube_separation`]). Both refusing
/// verdicts are reachable: the drift is a bound independent of the
/// sampled minimum, so it can exceed it.
fn tube_separated<T: Decide>(
    kappa_min: T,
    kappa_drift: T,
    arm: crate::ReachBounds<'_, T>,
    band: Band,
) -> Result<(), CertifyError> {
    match crate::dihedral::tube_separation(kappa_min, kappa_drift, arm, band)
        .map(|d| Refused::of(d, band))
    {
        Ok(None) => Ok(()),
        Ok(Some(verdict)) => Err(CertifyError::TubeNotSeparated { verdict }),
        Err(cause) => Err(CertifyError::Escalated {
            check: CertCheck::TangentTube,
            sample: NOT_A_SAMPLE,
            cause,
        }),
    }
}

/// The uncertified input to [`EdgeCurve::certify`]: description,
/// carrier cache, and the carrier-parameter interval, exactly as the
/// construction prepared them. Plain data — the certified product is
/// [`EdgeCurve`].
#[derive(Clone, Debug, geom_core::MapScalar)]
pub struct EdgeCurveSpec<T: Real> {
    /// The intensional description (authoritative), as the
    /// construction states it — [`EdgeDescriptionSpec`].
    pub description: EdgeDescriptionSpec<T>,
    /// The carrier cache to certify against it: a curve of its own, or a
    /// reading of a statement another edge holds ([`StatedCurve`]).
    pub carrier: StatedCurve<T>,
    /// Carrier parameter at `start(he_plus)` — the `he_plus` forward
    /// contract's t₀ (increasing parameter runs start → end).
    ///
    /// The construction states both bounds from the quantity that
    /// defines them (for example a segment's length, an arc's span, an
    /// extrusion distance, a knot domain, a split's certified
    /// parameter), and the vertices certify them: endpoint pinning
    /// (check 3) reads the carrier at the bounds against the
    /// `he_plus`-forward vertices, and the interval-span check (check 2)
    /// holds them forward, nonzero and within one period. The vertices are the authority the
    /// bounds are certified against, not their source; where the
    /// vertices are the only definition, their distance is the
    /// definition (crate README, "Parameterization conventions").
    pub param_start: T,
    /// Carrier parameter at `end(he_plus)` — t₁ (see `param_start`).
    pub param_end: T,
}

impl<T: Real> EdgeCurveSpec<T> {
    /// The straight-chord SCAFFOLDING spec between two points:
    /// carrier the line from `p0` to `p1` (arc-length parameters
    /// `0 … |p1 − p0|`), description the honest pushforward — `p0`'s
    /// trajectory under the translation by `p1 − p0`
    /// ([`crate::MappedSource::ExtrudedPoint`] with the sketch origin
    /// placed at `p0`) — through the scaffolding door (D3).
    ///
    /// By calling this the caller asserts the edge's locus **is** the
    /// straight chord; a construction whose edge follows any other
    /// locus (an arc trajectory, a placed profile segment) builds its
    /// spec explicitly. Coincident endpoints yield a span of no length,
    /// which certification refuses as its caller's
    /// ([`CertifyError::StatedInterval`]).
    ///
    /// **The door is for TRANSIENT edges.** An edge built here that
    /// comes to rest between two faces must be re-stated where it
    /// rests — [`EdgeCurveSpec::at_rest_in_chart`] — or tier 3 refuses
    /// it (U2's transience fence).
    pub fn line_between(p0: Point3<T>, p1: Point3<T>) -> Self {
        use geom_core::{Affine3, Point2};
        let (carrier, len) = geom::Line::chord(p0, p1);
        Self {
            description: EdgeDescriptionSpec::Scaffold(crate::mapped::MappedCurve::whole(
                crate::mapped::MappedSource::ExtrudedPoint {
                    point: Point2::new(T::zero(), T::zero()),
                    place: Affine3::translation(p0 - Point3::origin()),
                    vec: p1 - p0,
                },
            )),
            carrier: StatedCurve::new(Curve3::Line(carrier)),
            param_start: T::zero(),
            param_end: len,
        }
    }

    /// The ARC SCAFFOLDING spec along an existing CIRCLE carrier
    /// between the given parameters: the carrier and interval are kept
    /// verbatim, and the description is the honest pushforward —
    /// the start point's trajectory under the rotation about the
    /// carrier's own axis by the swept angle
    /// ([`crate::MappedSource::RevolvedPoint`], the same
    /// geometry-derived posture as [`Self::line_between`]'s
    /// `ExtrudedPoint`). Like every scaffold it describes a TRANSIENT
    /// edge: one that comes to rest is restated in a chart
    /// ([`Self::at_rest_in_chart`]), and an edge already at rest is
    /// re-homed by [`EdgeCurve::restated_in_chart`], which declares
    /// nothing the edge did not.
    ///
    /// `None` for a non-circle carrier: no other kind has this
    /// rotation pushforward, and the caller owns its own honest
    /// refusal there.
    #[expect(
        clippy::disallowed_methods,
        reason = "the revolved-point description is stated about the circle's centre: owed by the four mints (work/curve/a-construction-whose-centre-runs-off-still-stores-a-centre.md)"
    )]
    pub fn arc_of_circle(carrier: StatedCurve<T>, t0: T, t1: T) -> Option<Self>
    where
        T: SpanLocate,
    {
        use geom_core::{Affine3, Point2, Point3};
        let Curve3::Circle(the_circle) = carrier.curve() else {
            return None;
        };
        let frame = the_circle.frame();
        let center = frame.origin();
        let start = carrier.eval(t0);
        Some(Self {
            description: EdgeDescriptionSpec::Scaffold(crate::mapped::MappedCurve::whole(
                crate::mapped::MappedSource::RevolvedPoint {
                    point: Point2::new(T::zero(), T::zero()),
                    place: Affine3::translation(start - Point3::origin()),
                    axis: geom::Line {
                        origin: center,
                        dir: frame.axis_unit(),
                    },
                    angle: t1 - t0,
                },
            )),
            carrier,
            param_start: t0,
            param_end: t1,
        })
    }

    /// The straight SCAFFOLDING spec along an existing LINE carrier
    /// between the given parameters: carrier and interval kept verbatim,
    /// description the start point's trajectory under the translation to
    /// the end ([`crate::MappedSource::ExtrudedPoint`], as
    /// [`Self::line_between`] states it). `None` for a non-line carrier.
    pub fn segment_of_line(carrier: StatedCurve<T>, t0: T, t1: T) -> Option<Self>
    where
        T: SpanLocate,
    {
        use geom_core::{Affine3, Point2, Point3};
        if carrier.is_curved() {
            return None;
        }
        let start = carrier.eval(t0);
        Some(Self {
            description: EdgeDescriptionSpec::Scaffold(crate::mapped::MappedCurve::whole(
                crate::mapped::MappedSource::ExtrudedPoint {
                    point: Point2::new(T::zero(), T::zero()),
                    place: Affine3::translation(start - Point3::origin()),
                    vec: carrier.eval(t1) - start,
                },
            )),
            carrier,
            param_start: t0,
            param_end: t1,
        })
    }

    /// The same spec with a SCAFFOLDING description re-stated as an
    /// image in `surface`'s chart, the pushforward demoted to the
    /// authority record it always was (U2 Q3). `wrap` says the edge is
    /// a wrap edge of a face on that chart (D1).
    ///
    /// This is the transience fence's one conversion (D3): the
    /// scaffolding constructors above describe a locus for an edge
    /// whose surfaces do not exist yet, and an edge that comes to REST
    /// between two faces has surfaces — so it is described where it
    /// rests, in a chart, and the sketch entity that DECLARED it (if
    /// any) is recorded rather than re-purposed as a description.
    /// Carrier and interval are untouched: only the description moves.
    ///
    /// **This is the scaffolding door's conversion, and NOTHING else.**
    /// On a spec that already names a chart it returns unchanged — and
    /// that means **both arguments are discarded**, `surface`
    /// included. It is idempotent in the only sense a construction
    /// needs (call it on whatever you built without first asking what
    /// that was) and it is emphatically NOT a way to re-home an image
    /// into a different chart: an already-described edge is re-homed
    /// by STATING the chart, `EdgeDescriptionSpec::chart(k)` plus
    /// `declared_by` where a declaration is carried.
    ///
    /// Spelled out because the silence bit this unit's own author: a
    /// test re-homed a strut with `restated_spec().at_rest_in_chart(
    /// other_chart, false)`, got the original chart back, and read the
    /// resulting assertion failure as a defect in the kernel. The
    /// `debug_assert` below turns that silence into a panic wherever
    /// assertions are on — which is every test binary, i.e. exactly
    /// where the mistake gets made.
    #[must_use]
    pub fn at_rest_in_chart(self, surface: SurfaceKey, wrap: bool) -> Self {
        debug_assert!(
            match &self.description {
                EdgeDescriptionSpec::Chart {
                    surface: already,
                    wrap: already_wrap,
                    ..
                } => *already == surface && *already_wrap == wrap,
                EdgeDescriptionSpec::OnPair { .. } => false,
                EdgeDescriptionSpec::Scaffold(_)
                | EdgeDescriptionSpec::Intersection { .. }
                | EdgeDescriptionSpec::TangentIntersection { .. } => true,
            },
            "at_rest_in_chart on a spec that already names a chart or a pair discards both \
             arguments; state the description instead of re-asking the scaffolding door"
        );
        let description = match self.description {
            EdgeDescriptionSpec::Scaffold(mc) => {
                let chart = if wrap {
                    EdgeDescriptionSpec::wrap(surface)
                } else {
                    EdgeDescriptionSpec::chart(surface)
                };
                chart.declared_by(mc)
            }
            other => other,
        };
        Self {
            description,
            ..self
        }
    }

    /// [`EdgeCurveSpec::at_rest_in_chart`]'s twin for an edge at rest
    /// between two DISTINCT surfaces that under-determine its locus: a
    /// SCAFFOLDING description re-stated as
    /// [`EdgeDescriptionSpec::OnPair`] over `pair`, the pushforward kept
    /// as the authority record. Carrier and interval are untouched.
    ///
    /// The same conversion and nothing else: every other spec returns
    /// unchanged, and one naming a chart or another pair is a caller
    /// asking the scaffolding door to re-home a described edge, which
    /// the `debug_assert` turns into a panic.
    #[must_use]
    pub fn at_rest_on_pair(self, pair: SurfacePair) -> Self {
        debug_assert!(
            match &self.description {
                EdgeDescriptionSpec::Scaffold(_)
                | EdgeDescriptionSpec::Intersection { .. }
                | EdgeDescriptionSpec::TangentIntersection { .. } => true,
                EdgeDescriptionSpec::OnPair { pair: already, .. } => *already == pair,
                EdgeDescriptionSpec::Chart { .. } => false,
            },
            "at_rest_on_pair re-states a scaffold; state the description instead of \
             re-asking the scaffolding door"
        );
        let description = match self.description {
            EdgeDescriptionSpec::Scaffold(mc) => EdgeDescriptionSpec::on_pair(pair).declared_by(mc),
            other => other,
        };
        Self {
            description,
            ..self
        }
    }

    /// A scaffold at rest where `rest` says it rests
    /// ([`crate::RestLocus`]): [`EdgeCurveSpec::at_rest_in_chart`] or
    /// [`EdgeCurveSpec::at_rest_on_pair`], as the one home decided.
    #[must_use]
    pub fn at_rest(self, rest: crate::RestLocus) -> Self {
        match rest {
            crate::RestLocus::Chart(surface) => self.at_rest_in_chart(surface, false),
            crate::RestLocus::Pair(pair) => self.at_rest_on_pair(pair),
        }
    }
}

/// The certification record stored with a certified carrier: the
/// schedule that ran, the worst distance residual it observed and the
/// worst bound its limbs left (meters), and an `Intersection`'s locus
/// certificate. Byte-identical across
/// replays of the same construction (D9) — under test via its `Debug`
/// form, which prints the schedule, the residual and a bound that is
/// not zero. The locus is left out: it is the proof of a curve the edge
/// lies on, whichever one covered the edge, and no number of the edge's.
#[derive(Clone)]
pub struct Certificate<T: Real> {
    /// The sample count of the schedule that ran ([`CERT_SAMPLES`]).
    pub samples: u32,
    /// The maximum magnitude over every value the schedule decides as
    /// coincident with zero — the endpoint, surface, mapped-source,
    /// chart and witness residuals, and the tangent lane's parallelism
    /// defect — together with the sampled residual of a pcurve
    /// certificate the edge read (a stated chart image's, a shared row's
    /// two). Transversality margins (clearance margins, not residuals)
    /// and the analytic limbs (an `Intersection`'s, and a tangent
    /// witness's with the touch they bound) are not folded, and what a
    /// limb left is [`Self::limb_sup`], apart. Certified ≤ ε by
    /// construction.
    ///
    /// **This number may MOVE at the conventional arms across the U2
    /// collapse** (D2): the three pre-collapse forms did not measure
    /// the same thing, and a `Pcurve` is a function of the carrier's
    /// own parameter where the iso arm's `v` walked the schedule
    /// fraction. The move is measured per fixture AND PER DRIFT SCALE
    /// and pinned — see `D2_SWEEP` in this module's tests, whose two
    /// arms move in opposite directions with scale — never laundered
    /// by re-associating a meter to make a number match.
    pub max_residual: T,
    /// The largest number C2's limbs 1 and 2 left on a spline chart's
    /// lanes (the residual × NURBS and NURBS × NURBS limbs' on-locus
    /// maximum and sup bound), with the envelopes of the pcurve
    /// certificates the edge read (a stated chart image's, a shared
    /// row's two) and a spline carrier's bound from the analytic surface
    /// its description names (a derived chart image's chart, an `OnPair`'s
    /// two), in meters; zero where none ran. The split from
    /// [`Self::max_residual`] is a limb's numbers, held as `f64`s,
    /// against what the schedule decided at `T`, and not a bound against
    /// a measurement: limb 1's on-locus maximum is a sampled one. At
    /// every scalar an `f64`: a sup bound is decided against and is no
    /// operand of the scalar's arithmetic (`geom-core` README, DL5.2),
    /// and the other two are read at their brackets' upper ends. A reader that needs how far
    /// the carrier can be from its surfaces takes the greater of this
    /// and [`Self::max_residual`]. Certified ≤ ε by construction.
    pub limb_sup: f64,
    /// **The end pins, held** ([`Recorded`](crate::Recorded)): the
    /// carrier's distance from the vertex at its start and at its end,
    /// each with how its zero was decided: the certificate's endpoint
    /// pinning. Certificate interior: a
    /// certificate is built only where the scalar certifies, so no number
    /// here carries a derivative (the `geom-core` README, DL5.3). Not in
    /// the `Debug` form, whose bytes the replay pins read: they are
    /// folded into [`Self::max_residual`].
    ends: [crate::Recorded<T>; 2],
    /// The carrier's distance from each surface of an `Intersection`'s pair,
    /// under that surface's key and not at a place in the pair
    /// ([`Self::carrier_off`]). Not in the `Debug` form, whose bytes the
    /// replay pins read.
    carrier_off: Option<[(SurfaceKey, crate::OffBy); 2]>,
    /// The locus part of the certificate with its support
    /// ([`LocusCertificate`]), where C2's limbs certify the edge (an
    /// `Intersection` with no shared row, or a line in two planes), or an
    /// edge stated as a line of a chart is a piece of a section they
    /// certified: `None` on every other.
    locus: Option<LocusCertificate<T>>,
    /// Whether the images that a line in two planes states are the ones the
    /// door draws of [`Self::locus`]'s carrier on its planes
    /// ([`PlanesLine::Through`]). Not in the `Debug` form: it is no number of
    /// the edge's.
    drawn: bool,
    /// How the edge's two surfaces meet along it, with the support that
    /// was read over ([`crate::contact_certificate`]), where a reading of
    /// two analytic surfaces proved it. Not in the `Debug` form: it is a
    /// reading kept, and no number of the edge's.
    contact: Option<ContactCertificate<T>>,
}

impl<T: Real> core::fmt::Debug for Certificate<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            samples,
            max_residual,
            limb_sup,
            ends: _,
            carrier_off: _,
            locus: _,
            drawn: _,
            contact: _,
        } = self;
        let mut out = f.debug_struct("Certificate");
        out.field("samples", samples)
            .field("max_residual", max_residual);
        if *limb_sup != 0.0 {
            out.field("limb_sup", limb_sup);
        }
        out.finish()
    }
}

/// **The proofs a door holds for an edge it certifies**, each read where
/// its support is the edge's.
struct Proofs<'a, T: Real> {
    loci: Vec<&'a LocusCertificate<T>>,
    /// Those whose line's images in its two planes the door drew.
    drawn: Vec<&'a LocusCertificate<T>>,
    contacts: Vec<&'a ContactCertificate<T>>,
}

impl<'a, T: Real> Proofs<'a, T> {
    const fn none() -> Self {
        Self {
            loci: Vec::new(),
            drawn: Vec::new(),
            contacts: Vec::new(),
        }
    }

    /// Those of one edge's `certificate`.
    fn of(certificate: &'a Certificate<T>) -> Self {
        let mut proofs = Self::none();
        proofs.add(certificate);
        proofs
    }

    fn add(&mut self, certificate: &'a Certificate<T>) {
        self.loci.extend(certificate.locus.iter());
        if certificate.drawn {
            self.drawn.extend(certificate.locus.iter());
        }
        self.contacts.extend(certificate.contact.iter());
    }
}

impl<T: Real> Certificate<T> {
    /// The locus part of the certificate with the support it was
    /// proved over ([`LocusCertificate`]), of an `Intersection` with no
    /// shared row or of a line in two planes: the edge's own curve, and a
    /// span that holds the edge's interval. A door that keeps an edge's curve
    /// and surfaces hands the edge's certificate to [`EdgeCurve::attach`]
    /// ([`Kept::of_edge`]), whose check 6 reads it.
    #[must_use]
    pub fn locus(&self) -> Option<&LocusCertificate<T>> {
        self.locus.as_ref()
    }

    /// **The end pins, held** (`[start, end]`, the carrier's parameter
    /// order): each the carrier's distance from its vertex at
    /// that end, with how its zero was decided.
    #[must_use]
    pub fn ends(&self) -> [crate::Recorded<T>; 2] {
        self.ends
    }

    /// **How far the carrier lies from `surface`**, one of an
    /// `Intersection`'s pair, over the whole edge, as the limb that decided
    /// it read it ([`crate::OffBy`]). `None` for a surface that is not the
    /// pair's, on every other description, and under a shared row that is no
    /// line in two planes, whose images' envelopes are computed at the
    /// body's scalar.
    ///
    /// The keys are of the body that the edge was certified in: a
    /// certificate handed to another body names nothing there until its
    /// edge is certified again.
    #[must_use]
    pub fn carrier_off(&self, surface: SurfaceKey) -> Option<crate::OffBy> {
        let off = self.carrier_off?;
        off.into_iter()
            .find_map(|(key, off)| (key == surface).then_some(off))
    }

    /// **The edge's image on one face, off the other face's surface**, where it
    /// lies within ε of it: one distance, decided once
    /// ([`crate::OffBy::sum_within`]). That is the `image`'s from the carrier
    /// over the whole span, and the carrier's from `on`, that surface
    /// ([`Self::carrier_off`]). A plane's [`crate::ImageOff::Projection`] is as
    /// far from the carrier as the carrier is from the pair's other surface.
    ///
    /// **Why each counts as itself and not as the band.** A pass at a point
    /// scalar says a distance is within ε and no more, so a sum counts it at
    /// ε ([`crate::DecidedBy::Band`]). These two are upper ends of enclosures
    /// over the whole span. The image's is read at `Interval`. The carrier's is
    /// limb 2's, whose twin of the surface's frame is formed at the body's
    /// scalar, so at `f64` it is of a frame a rounding away: under 2e-16 m on a
    /// tilted cylinder up to 9 km off the origin. A distance that has
    /// no such bound is a pass, and no sum holding one is within ε.
    ///
    /// `None` is no finding, since each distance alone is within ε.
    #[must_use]
    pub fn image_within(
        &self,
        on: SurfaceKey,
        image: crate::ImageOff,
        band: Band,
    ) -> Option<crate::SpanBound> {
        let carrier = self.carrier_off(on)?;
        let image = match image {
            crate::ImageOff::Row(off) => off,
            crate::ImageOff::Projection => {
                let off = self.carrier_off?;
                off.into_iter()
                    .find_map(|(key, off)| (key != on).then_some(off))?
            }
        };
        image.sum_within(carrier, band)
    }
}

/// **An edge's turn**: its parameter interval, its extent decided
/// forward from that interval, and where the extent stands against one
/// period ([`Within`]) — never over one, which the mint refuses. A
/// selection, not a bound (the `geom-core` README, DL5.3): check 2
/// decides it at the mint at every deciding scalar, a dual on its value
/// channel. Minted by check 2 alone, so a reader of a conic span reads
/// the interval and its extent from one source.
#[derive(Clone, Copy, Debug)]
pub struct SpanTurn<T> {
    params: (T, T),
    extent: Extent<T>,
    turn: Within,
}

impl<T: Real> SpanTurn<T> {
    /// **The turn on the value channel**, where check 2 decided it: for a
    /// reading that takes its own body's edge there. A body at another
    /// scalar gets no turn by it, or by any map: its own mint decides
    /// ([`crate::RowImage`]).
    #[must_use]
    pub fn without_tangent(self) -> SpanTurn<T::Value> {
        let Self {
            params: (t0, t1),
            extent,
            turn,
        } = self;
        SpanTurn {
            params: (t0.without_tangent(), t1.without_tangent()),
            extent: extent.without_tangent(),
            turn,
        }
    }
}

impl<T: Copy> SpanTurn<T> {
    /// The interval `(param_start, param_end)`.
    pub fn params(&self) -> (T, T) {
        self.params
    }

    /// The edge's extent, `param_end − param_start`, decided forward.
    pub fn extent(&self) -> Extent<T> {
        self.extent
    }

    /// Where the extent stands against one period.
    pub fn turn(&self) -> Within {
        self.turn
    }
}

/// Check 2's winding rows: the headroom to one period, and the straddle
/// of a bounded rate's two readings.
const WINDING_ROWS: TurnRows<IntervalSpan, IntervalSpan> =
    TurnRows::straddling(IntervalSpan::Winding, IntervalSpan::WindingStraddle);

/// An edge carrier: the intensional description, its cached [`Curve3`]
/// carrier with its parameter interval and turn, and what the scalar's
/// door gave it to carry ([`Real::Carries`]): at a certifying scalar the
/// [`Certificate`] of the attachment-time run, and at a tangent-transport
/// scalar nothing. Constructible only by the edge door
/// ([`EdgeCurve::attach`], and [`EdgeCurve::certify`] at a certifying
/// scalar), or from such a value
/// by a map that carries what it carries
/// ([`EdgeCurve::with_remapped_surfaces`],
/// [`EdgeCurve::with_charts_v_mirrored`], [`EdgeCurve::carried`]) — fields are private, so an
/// uncertified value at a certifying scalar is unrepresentable (D4 ¶2
/// made structural).
#[derive(Clone)]
pub struct EdgeCurve<T: Real> {
    /// U2's collapsed description — ONE conventional form, minted and
    /// metered at certification (D1/D4).
    description: EdgeDescription<T>,
    /// U2 Q3's per-edge authority record: who determined the locus.
    authority: EdgeAuthority<T>,
    /// The carrier the edge stores ([`EdgeCurve::stored_carrier`]): on a
    /// periodic spline the whole loop, which [`EdgeCurve::carrier`] does
    /// not return. An edge that is a piece of another's curve holds that
    /// one's statement ([`StatedCurve`]).
    stored: StatedCurve<T>,
    /// A periodic carrier's clamped view over the interval
    /// ([`reading_of`]); `None` on every other kind, which is read as it
    /// is stored.
    reading: Option<Curve3<T>>,
    param_start: T,
    param_end: T,
    /// Check 2's turn: the interval's extent against one period.
    turn: Option<SpanTurn<T>>,
    certificate: T::Carries<Certificate<T>>,
}

/// The edge as it is stored. The reading is a function of the carrier
/// and the interval, so it states nothing and is not printed.
impl<T: Real> core::fmt::Debug for EdgeCurve<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            description,
            authority,
            stored: carrier,
            reading: _,
            param_start,
            param_end,
            turn,
            certificate,
        } = self;
        f.debug_struct("EdgeCurve")
            .field("description", description)
            .field("authority", authority)
            .field("carrier", carrier)
            .field("param_start", param_start)
            .field("param_end", param_end)
            .field("turn", turn)
            .field("certificate", certificate)
            .finish()
    }
}

impl<T: Decide> EdgeCurve<T> {
    /// **The edge door**, at every scalar (the crate README, "The locus
    /// ladder and its certificate"): the mint, then the edge's checks over the
    /// minted edge through the scalar's certify bridge
    /// ([`Real::certified`]). A certifying scalar runs every check of
    /// [`EdgeCurve::certify`] and holds the [`Certificate`]; a scalar
    /// that never certifies (a dual, DUAL-DESIGN DL1) runs nothing past
    /// the mint and holds [`geom_core::Uncertified`] (DL3).
    ///
    /// `stated` is a chart image the caller already holds for the edge
    /// ([`EdgeCurve::certify_stated`]); `kept` is what the door holds of
    /// the curve this edge is a piece of ([`Kept`]), of
    /// which check 6 reads the locus certificate that covers this spec's
    /// carrier, interval, surface pair and band
    /// ([`LocusCertificate::covers`]),
    /// and proves one where none does. At a scalar that never
    /// certifies a kept certificate is [`geom_core::Uncertified`], which
    /// nothing opens because no check runs there, so a door keeps what
    /// an edge holds with one spelling at every scalar.
    ///
    /// # Errors
    ///
    /// The mint's refusal (checks 1 and 2, the chart image's), then, at
    /// a certifying scalar, the first of the other checks that refuses.
    #[allow(clippy::too_many_arguments)] // the door's own inputs
    pub fn attach(
        spec: EdgeCurveSpec<T>,
        start: Point3<T>,
        end: Point3<T>,
        surfaces: impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
        stated: Option<&StatedImage<T>>,
        kept: &[Kept<T>],
    ) -> Result<Self, CertifyError> {
        let minted = MintedEdge::of(spec, (start, end), &surfaces, band)?;
        let certificate = T::certified(EdgeChecks {
            minted: &minted,
            start,
            end,
            reach,
            band,
            stated,
            kept,
        })?;
        Ok(minted.holding(certificate))
    }

    /// **The edge door at rest**: what [`EdgeCurve::attach`] gives an
    /// edge to carry, derived again from the edge as it stands at
    /// `band`. A certifying scalar mints the edge's spec again
    /// ([`EdgeCurve::restated_spec`]) and runs every check over it, as
    /// [`EdgeCurve::recertify_stated`] does, reading the edge's own
    /// locus certificate where it still covers the edge; a scalar that
    /// never certifies runs nothing.
    ///
    /// # Errors
    ///
    /// As [`EdgeCurve::recertify`], where the scalar certifies.
    #[allow(clippy::too_many_arguments)] // the door's own inputs
    pub fn reattach(
        &self,
        start: Point3<T>,
        end: Point3<T>,
        surfaces: impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
        stated: Option<&StatedImage<T>>,
    ) -> Result<T::Carries<Certificate<T>>, CertifyError> {
        let held = T::certified(AtRest {
            curve: self,
            start,
            end,
            surfaces,
            reach,
            band,
            stated,
        })?;
        Ok(held)
    }
}

/// **What a door holds of the curve an edge is a piece of**: a
/// certificate check 6 reads the edge's locus from where it covers the
/// edge ([`LocusCertificate::covers`]), and an edge's its contact likewise
/// ([`crate::contact_certificate`]), in the shape the scalar holds a
/// record in ([`Real::Carries`]).
#[derive(Clone, Debug)]
pub enum Kept<T: Real> {
    /// The certificate of an edge on the same curve: the edge restated,
    /// copied, rebased or split, or the partner operand's.
    Edge(T::Carries<Certificate<T>>),
    /// The certificate of the section component the edge is a chord of.
    Component(T::Carries<LocusCertificate<T>>),
}

impl<T: Real> Kept<T> {
    /// What the edge `curve` holds.
    #[must_use]
    pub fn of_edge(curve: &EdgeCurve<T>) -> Self {
        Self::Edge(curve.certificate().clone())
    }
}

/// **A minted edge**: the spec, and what the mint derived from it once
/// — the spec the checks read, check 2's turn, the description's
/// resolution and the canonical description — which the checks read
/// and the edge holds. It is no [`EdgeCurve`]: only the edge door makes
/// one of it ([`MintedEdge::holding`]).
struct MintedEdge<T: Real> {
    spec: EdgeCurveSpec<T>,
    /// The spec restated on a periodic loop's clamped view, which every
    /// check reads ([`ReadSpec`]); `None` on every other carrier.
    on_view: Option<EdgeCurveSpec<T>>,
    turn: Option<SpanTurn<T>>,
    resolved: Resolved<T>,
    description: EdgeDescription<T>,
}

impl<T: Decide> MintedEdge<T> {
    /// **Mints** `spec` between its two ends: check 0 (the session box,
    /// of the edge's region with its ends), check 1 and the description's
    /// resolution, check 2 and the canonical description, in that order —
    /// construction at any scalar that decides. No sample of the edge
    /// is read and no certificate is made. Deriving an analytic chart's
    /// image still reads the carrier's incidence first (`chart_image`'s
    /// derive doors), at every scalar; that read leaves the derive doors
    /// with the pcurve-door row's item 2
    /// (`work/scalar/the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal.md`).
    ///
    /// # Errors
    ///
    /// Check 0's, check 1's and check 2's refusals, and the chart image's.
    fn of(
        spec: EdgeCurveSpec<T>,
        ends: (Point3<T>, Point3<T>),
        surfaces: &impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
        band: Band,
    ) -> Result<Self, CertifyError> {
        Self::minted(spec, ends, surfaces, band).map_err(StatedSpan::at_a_door)
    }

    fn minted(
        spec: EdgeCurveSpec<T>,
        (start, end): (Point3<T>, Point3<T>),
        surfaces: &impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
        band: Band,
    ) -> Result<Self, CertifyError> {
        // ---- Check 0: the session box, of the edge's region with its ends.
        match in_the_box(&spec, (start, end), band) {
            Ok(()) => {}
            // An edge with no cover may owe it to its caller's own span: a
            // chord between coincident points divides its direction by their
            // zero distance. The span is the door's input, so where it is
            // decided reversed, or is exactly empty (an exact zero is
            // structure, not a tolerance read), that is the refusal the caller
            // is owed (the door's, `StatedInterval`). A span the band only
            // reads as zero has a length, and tightening the tolerance would
            // uncover the carrier's fault; it, a forward span and a reading
            // that meets the same poison are the box's, by its cause.
            Err(uncovered @ CertifyError::SessionBoxUncovered { .. }) => {
                let empty = geom_core::is_exact_zero(spec.param_end - spec.param_start);
                return Err(match decide_turn(&spec, band) {
                    Err(
                        reversed @ CertifyError::IntervalNotForward {
                            verdict: Refused::Negative { .. },
                        },
                    ) => reversed,
                    Err(none @ CertifyError::IntervalNotForward { .. }) if empty => none,
                    _ => uncovered,
                });
            }
            Err(refused) => return Err(refused),
        }
        let view = ReadSpec::of(&spec, band)?;
        let read = view.on_view.as_ref().unwrap_or(&spec);
        let resolved = resolve_spec(read, surfaces)?;
        let turn = view.turn(read, band)?;
        let description = canonical_of(read, &resolved, band)?;
        Ok(Self {
            spec,
            on_view: view.on_view,
            turn,
            resolved,
            description,
        })
    }
}

impl<T: Real> MintedEdge<T> {
    /// The spec every check reads: on a periodic loop's view where the
    /// edge is on one, else the spec as stated.
    fn read(&self) -> &EdgeCurveSpec<T> {
        self.on_view.as_ref().unwrap_or(&self.spec)
    }

    /// The edge, holding what the scalar's bridge gave it to carry.
    fn holding(self, certificate: T::Carries<Certificate<T>>) -> EdgeCurve<T> {
        let Self {
            spec,
            on_view,
            turn,
            resolved: _,
            description,
        } = self;
        EdgeCurve {
            authority: authority_of(&spec.description),
            description,
            reading: on_view.map(|view| view.carrier.curve().clone()),
            stored: spec.carrier,
            param_start: spec.param_start,
            param_end: spec.param_end,
            turn,
            certificate,
        }
    }
}

/// **The edge's checks over a minted edge** — the certify half of the
/// edge door ([`EdgeCurve::attach`]): every check the mint does not
/// run, C2's limbs through [`NurbsLane::certified`].
struct EdgeChecks<'a, 'r, T: Real> {
    minted: &'a MintedEdge<T>,
    start: Point3<T>,
    end: Point3<T>,
    reach: crate::ReachBounds<'r, T>,
    band: Band,
    stated: Option<&'a StatedImage<T>>,
    kept: &'a [Kept<T>],
}

impl<T: Real> geom_core::CertifyHalf<T> for EdgeChecks<'_, '_, T> {
    type Record = Certificate<T>;
    type Finding = CertifyError;

    // bounds: certify-half — 2026-12-03 (PR 8100), the certify half: EdgeChecks' run restates the
    // clause CertifyHalf declares to name NurbsLane::certified; reads no bracket
    fn run(self) -> Result<Certificate<T>, CertifyError>
    where
        T: geom_core::Certifies + geom_core::CertifiedBounds,
    {
        let mut kept = Proofs::none();
        for held in self.kept {
            match held {
                Kept::Edge(held) => kept.add(T::held::<Certificate<T>>(held)),
                Kept::Component(held) => kept.loci.push(T::held::<LocusCertificate<T>>(held)),
            }
        }
        run_checks(
            self.minted,
            self.start,
            self.end,
            self.reach,
            NurbsLane::certified(),
            self.stated,
            self.band,
            &kept,
        )
    }
}

/// **The edge's checks at rest** — the certify half of the edge door at
/// rest ([`EdgeCurve::reattach`]): the edge's spec minted again and
/// every check run over it.
struct AtRest<'a, 'r, T: Real, S> {
    curve: &'a EdgeCurve<T>,
    start: Point3<T>,
    end: Point3<T>,
    surfaces: S,
    reach: crate::ReachBounds<'r, T>,
    band: Band,
    stated: Option<&'a StatedImage<T>>,
}

impl<T: Real, S> geom_core::CertifyHalf<T> for AtRest<'_, '_, T, S>
where
    S: Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
{
    type Record = Certificate<T>;
    type Finding = CertifyError;

    // bounds: certify-half — 2026-12-03 (PR 8100), the certify half: AtRest's run restates the
    // clause CertifyHalf declares to name NurbsLane::certified; reads no bracket
    fn run(self) -> Result<Certificate<T>, CertifyError>
    where
        T: geom_core::Certifies + geom_core::CertifiedBounds,
    {
        self.curve.recertify_stated(
            self.start,
            self.end,
            self.surfaces,
            self.reach,
            self.band,
            NurbsLane::certified(),
            self.stated,
        )
    }
}

// bounds: lane-split — 2026-10-25, the edge door split as a BOUND (Ev's ruling on PR 5689, the
// geom-brep README's C2): the certification doors' impl block
impl<T: geom_core::Certifies + geom_core::CertifiedBounds> EdgeCurve<T> {
    /// Certifies `spec` against the edge's endpoint points and the
    /// owning body's surfaces, returning the certified carrier: the
    /// edge door's mint ([`EdgeCurve::attach`]) and every check below,
    /// C2's limbs through `lane`. Bounded on the certification
    /// trait, so a scalar that may not certify (a dual, DL1) cannot
    /// name this door:
    ///
    /// ```compile_fail,E0599
    /// use geom_brep::EdgeCurve;
    /// use geom_core::Dual64;
    /// let _ = EdgeCurve::<Dual64>::certify;
    /// ```
    ///
    /// nor can a caller generic in a scalar that only decides:
    ///
    /// ```compile_fail,E0599
    /// use geom_brep::EdgeCurve;
    /// fn at<T: geom_core::Decide>() {
    ///     let _ = EdgeCurve::<T>::certify;
    /// }
    /// ```
    ///
    /// The row differs from the one below, which builds, in the bound
    /// alone: a door generic over a deciding scalar, dual included,
    /// cannot certify through a lane it was handed.
    ///
    /// ```
    /// use geom_brep::{EdgeCurve, EdgeCurveSpec, NurbsLane};
    /// use geom_core::{Band, Point3, Real};
    /// fn at<T: geom_core::Certifies + geom_core::CertifiedBounds>(
    ///     spec: EdgeCurveSpec<T>,
    ///     p: Point3<T>,
    ///     band: Band,
    ///     lane: NurbsLane<T>,
    /// ) {
    ///     let _ = EdgeCurve::<T>::certify(spec, p, p, |_| Err(geom_brep::SurfaceMiss::Stale), geom_brep::ReachBounds::exact(geom_brep::ExtentBall::point(p).lever()), band, lane);
    /// }
    /// ```
    ///
    /// `start`/`end` are the points of `start(he_plus)` and
    /// `end(he_plus)` (the `he_plus` forward contract); `surfaces`
    /// resolves the description's arena keys (injected by the owning
    /// body — this layer never touches arenas, see [`crate::keys`]);
    /// `band` is the run's linear band (callers build it once at
    /// operation entry via `Band::linear(tol)`).
    ///
    /// The check sequence (fixed order, D9; every check's margin is
    /// meters against `band`). Checks 1 and 2 and the canonical
    /// description are the mint's, and run first; every other check reads
    /// the minted edge:
    ///
    /// 0. The session box, of the carrier over the stated span with
    ///    `start` and `end` ([`crate::session_box::edge_in_box`]):
    ///    [`CertifyError::OutsideSessionBox`], or a limit
    ///    ([`CertifyError::SessionBoxUnshown`]), or an edge with no
    ///    cover, by its cause ([`CertifyError::SessionBoxUncovered`]),
    ///    save that an edge with no cover whose stated span is decided
    ///    reversed, or is exactly empty, is refused by its span (check 2),
    ///    the caller's input: a chord between coincident points has no
    ///    cover for that reason alone. A span the band only reads as zero
    ///    is not empty, so there the box's refusal stands. Nothing else is decided on an edge the box has not shown
    ///    inside.
    /// 1. Implementedness: described surfaces resolve and are not
    ///    `Nurbs`, except the described NURBS wall of an `Intersection`
    ///    with a plane, sphere, cylinder, cone or torus, the two charts of a
    ///    NURBS × NURBS one (each through the [`NurbsLane`]) and
    ///    the chart of an image the construction states; a `Nurbs`
    ///    carrier certifies only under an
    ///    `Intersection` description (the rung-3 class, M5 PR 9 —
    ///    its span is metered through `speed_lower_bound`, gated
    ///    definitely-positive by `CertifyRead::NurbsSpanMeter`); `Intersection`'s
    ///    two surfaces are distinct; `Seam`'s surface is periodic.
    /// 2. Interval span (M2 PR 3 fix pass): the stored interval is
    ///    **forward** — its arc length `(t₁ − t₀)` (`·r` for circle
    ///    carriers, metering radians into meters) is definitely
    ///    positive ([`CertifyError::IntervalNotForward`] otherwise —
    ///    decreasing *and* degenerate zero-span intervals refuse); for
    ///    periodic carriers additionally the extent is not over one
    ///    turn ([`geom_core::period::Period::turn`]: `(τ − Δt)` at the
    ///    circle's radius, or between an ellipse's or a spiric's speed
    ///    floor and its sup over the turn's defect;
    ///    [`CertifyError::WindingExceeded`] where it is over) — at most
    ///    one full period, which closes the 9-sample `8kτ` winding-alias
    ///    family (see that variant's docs) — and the certificate keeps
    ///    whether it is short of a turn or a whole one
    ///    ([`EdgeCurve::turn`]). In-band/poisoned span margins
    ///    escalate under [`CertCheck::ParamSpan`], an unsettled turn
    ///    under [`CertCheck::ParamWinding`]. The interval
    ///    is this door's input, so a reading certainly on either check's
    ///    refused side refuses as [`CertifyError::StatedInterval`], here
    ///    and at every re-certification ([`EdgeCurve::recertify`]). A spline
    ///    carrier's metre scale is decided first
    ///    ([`CertCheck::ParamSpanMeter`];
    ///    [`CertifyError::SpanMeterCollapsed`] where it is not there).
    /// 3. Endpoint pinning: `|carrier(t₀) − start| ≤ ε`,
    ///    `|carrier(t₁) − end| ≤ ε`.
    /// 4. Per-sample description residuals, samples i = 0…8 in order
    ///    (per-sample check order as listed in [`CertCheck`]). Every
    ///    sample is a carrier point, the two ends included: the
    ///    certificate bounds the carrier (D4 ¶2), and a vertex on the
    ///    surfaces does not put the carrier's end, up to ε from it by
    ///    check 3, on them.
    ///    - `Intersection`: implicit residual vs `s1`, then `s2`; at
    ///      interior samples (i = 1…7) of a witness between any two
    ///      surfaces but two planes, the transversality margin
    ///      (definitely transverse required), levered at `reach`, the
    ///      faces' extent ([`crate::folded_lever_arm`]); a
    ///      `TangentIntersection`'s second-order arm folds the same
    ///      `reach`.
    ///    - `Scaffold` (a mapped source): `|carrier(t_i) − description(i/8)|`.
    ///    - `Chart`: `|C(t_i) − S(P(t_i))|` for a derived image. A stated
    ///      image is bounded over the whole span before the schedule, by
    ///      the door its class names
    ///      ([`crate::PcurveCache::certify_stated_bound`]), a sup: on a
    ///      spline chart its pcurve door; on an analytic chart a closed
    ///      form by its residual's coefficients, an iso line or curve in UV
    ///      by the fitted composite against a patch that agrees with the
    ///      chart along it or encloses it, a projected image by its door.
    ///      Its miss ends as [`CertCheck::StatedImage`], and a carrier off
    ///      its chart by the carrier's incidence read.
    /// 5. `Intersection`: the witness's implicit residuals vs both
    ///    surfaces, then the **mid-parameter pin**
    ///    `|carrier.mid_point(t₀, t₁) − witness| ≤ ε`
    ///    ([`CertCheck::WitnessMidpoint`]): the witness contract is
    ///    that the stored witness IS the edge's mid-parameter point —
    ///    constructors mint it as `carrier(mid)` (the upgrade helpers'
    ///    chord midpoint) — which pins the traversed arc and winding
    ///    direction between the pinned endpoints. Residual freedom
    ///    after checks 2–5: for circle carriers the interval is
    ///    determined up to a joint whole-period translation of both
    ///    ends (geometrically invisible); for lines it is fully
    ///    determined. *Which branch* of the intersection
    ///    locus the witness selects remains unverifiable before
    ///    marching exists (M3) — the mid-pin verifies the carrier
    ///    traverses the witness's arc, not that the witness sits on
    ///    the branch the modeler intended.
    /// 6. `Intersection` of two analytic surfaces, over a carrier of
    ///    any kind, through `lane`: C2's limbs over `[t₀, t₁]`
    ///    ([`crate::analytic_edge_limbs`]).
    ///
    /// # Errors
    ///
    /// The first failing check, as a typed [`CertifyError`] (D4 ¶3).
    pub fn certify(
        spec: EdgeCurveSpec<T>,
        start: Point3<T>,
        end: Point3<T>,
        surfaces: impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
        lane: NurbsLane<T>,
    ) -> Result<Self, CertifyError> {
        Self::certify_stated(spec, start, end, surfaces, reach, band, lane, None)
    }

    /// [`EdgeCurve::certify`] with a chart image the caller already
    /// holds for the edge on one of its surfaces: the pcurve a mint
    /// stored there. An `OnPair` on a plane × NURBS pair whose wall is
    /// that surface certifies its wall side through that image as it
    /// stands, rather than one derived here
    /// ([`crate::plane_nurbs_incidence`]): an image its certificate
    /// refuses definitely refuses the edge
    /// ([`crate::PlaneNurbsRefusal::StatedImage`]), so `Ok` never covers
    /// a stated image that was refused. Any other description ignores
    /// it.
    ///
    /// # Errors
    ///
    /// As [`EdgeCurve::certify`].
    #[allow(clippy::too_many_arguments)] // `certify`'s, plus the stated image
    pub fn certify_stated(
        spec: EdgeCurveSpec<T>,
        start: Point3<T>,
        end: Point3<T>,
        surfaces: impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
        lane: NurbsLane<T>,
        stated: Option<&StatedImage<T>>,
    ) -> Result<Self, CertifyError> {
        let minted = MintedEdge::of(spec, (start, end), &surfaces, band)?;
        let certificate = run_checks(
            &minted,
            start,
            end,
            reach,
            lane,
            stated,
            band,
            &Proofs::none(),
        )?;
        Ok(minted.holding(T::carried(certificate)))
    }

    /// Re-runs the full certification of this carrier at `band`. Same
    /// checks, same schedule, same errors as [`EdgeCurve::certify`]: this
    /// edge and `band` are the door's input, so a span check's reading
    /// certainly on its refused side refuses as
    /// [`CertifyError::StatedInterval`] — an arc minted at a coarser band,
    /// whose headroom to a full turn that band read as zero, reads past
    /// one at a finer band. Check 6 reads the locus of the edge's own
    /// certificate ([`Certificate::locus`]) where it covers the edge as it
    /// stands at `band` ([`LocusCertificate::covers`]: one curve, pair and
    /// band, over a span that holds the edge's interval), and derives it
    /// again otherwise. How its two analytic surfaces meet along it is
    /// taken the same way, off the contact that certificate holds, where
    /// that was read over this edge's numbers at `band` and `reach`
    /// ([`crate::contact_certificate`]). Every other check runs.
    ///
    /// # Errors
    ///
    /// As [`EdgeCurve::certify`].
    pub fn recertify(
        &self,
        start: Point3<T>,
        end: Point3<T>,
        surfaces: impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
        lane: NurbsLane<T>,
    ) -> Result<Certificate<T>, CertifyError> {
        self.recertify_stated(start, end, surfaces, reach, band, lane, None)
    }

    /// [`EdgeCurve::recertify`] with the chart image the body stores
    /// for the edge on one of its surfaces, read as
    /// [`EdgeCurve::certify_stated`] reads it: re-certification
    /// meters the image the op certified, not one derived anew, so an
    /// edge the op admitted through its stored image (a split child of
    /// an arc rim, whose parent's image covers it) is not refused at
    /// rest through a different one.
    ///
    /// # Errors
    ///
    /// As [`EdgeCurve::recertify`].
    #[allow(clippy::too_many_arguments)] // `recertify`'s, plus the stated image
    pub fn recertify_stated(
        &self,
        start: Point3<T>,
        end: Point3<T>,
        surfaces: impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
        lane: NurbsLane<T>,
        stated: Option<&StatedImage<T>>,
    ) -> Result<Certificate<T>, CertifyError> {
        let minted = MintedEdge::of(self.restated_spec(), (start, end), &surfaces, band)?;
        let kept = Proofs::of(T::held::<Certificate<T>>(&self.certificate));
        run_checks(&minted, start, end, reach, lane, stated, band, &kept)
    }
}

/// A chart image a caller holds for an edge on one of its surfaces
/// ([`EdgeCurve::certify_stated`]).
#[derive(Clone, Debug)]
pub struct StatedImage<T: Real> {
    /// The surface the image is in.
    pub surface: SurfaceKey,
    /// The image.
    pub pcurve: crate::pcurve_cache::Pcurve<T>,
}

/// **The certification lane** — C2's limbs, which this module cannot
/// discharge from `T: Decide` alone, as a value.
///
/// Limbs 2 and 3 are C9 certification hull bounds and a spline wall's
/// foot point is a bracket read, so the honest derivations (the spline
/// lanes' and [`crate::analytic_edge_limbs`]) need
/// `T: Decide + Bounds + CertifiedEnclosure`, which a `Dual` does not
/// meet. [`EdgeCurve::certify`] and [`EdgeCurve::recertify`] take it as
/// a plain argument, and are themselves bounded on
/// [`geom_core::CertifiedBounds`]: every door that certifies holds one,
/// and a scalar that may not certify reaches no such door.
///
/// Its one constructor is [`NurbsLane::certified`], bounded on
/// [`geom_core::CertifiedBounds`], so holding a value of this type IS
/// the statement that the scalar it is parameterised by may certify,
/// and the limbs a door records are the ones the lane's functions
/// derived and decided: on a pair with a spline side, the images and the
/// limbs proved on them (`edge_nurbs::spline_door`), those limbs run on
/// images in hand (`spline_limbs`) and the edge's own crossing angle
/// (`spline_crossing`); [`crate::plane_nurbs_incidence`] (an `OnPair`'s
/// incidence alone); and [`crate::analytic_edge_limbs`]'s verdict. Its fields are private and no other constructor exists. A
/// scalar that does not certify has no such type: the lane is declared
/// over [`geom_core::Certifies`], so a function that names it carries
/// the bound, and a pass that runs at every scalar holds a
/// [`NurbsLaneOf`], which at a dual is [`geom_core::NoLane`].
///
/// ```compile_fail,E0277
/// use geom_brep::NurbsLane;
/// use geom_core::Dual64;
/// let _ = NurbsLane::<Dual64>::certified();
/// ```
///
/// ```compile_fail,E0277
/// use geom_brep::NurbsLane;
/// use geom_core::Dual64;
/// fn names_it(_lane: Option<NurbsLane<Dual64>>) {}
/// ```
///
/// and a caller at any scalar cannot hand a door limbs it made up — a
/// closure is not a lane:
///
/// ```compile_fail,E0308
/// use geom_brep::{EdgeCurve, EdgeCurveSpec, NurbsLane, PlaneNurbsLimbs, PlaneNurbsRefusal};
/// use geom::{Curve3, NurbsSurface, Surface};
/// use geom_core::{Band, Point3};
/// fn forge(
///     spec: EdgeCurveSpec<f64>,
///     ends: (Point3<f64>, Point3<f64>),
///     surfaces: impl Fn(geom_brep::keys::SurfaceKey) -> Result<Surface<f64>, geom_brep::SurfaceMiss>,
///     band: Band,
/// ) {
///     // Honest limbs for some other pair, with the two limbs a door
///     // records zeroed.
///     let forged = |c: &Curve3<f64>, t: (f64, f64), p: &Surface<f64>, w: &NurbsSurface<f64>,
///                   e: geom_core::Lever<f64>, b: Band|
///      -> Result<PlaneNurbsLimbs<f64>, PlaneNurbsRefusal> {
///         let mut limbs = geom_brep::plane_nurbs_limbs(c, t, p, w, e, b)?;
///         limbs.on_locus_max = 0.0;
///         limbs.hull_sup = 0.0;
///         Ok(limbs)
///     };
///     let _ = EdgeCurve::certify(spec, ends.0, ends.1, surfaces, 1.0, band, &forged);
/// }
/// ```
///
/// The codes are statements beside the fences, not checks: stable
/// rustdoc verifies only that each block fails to build. The rows below
/// are what say each fails for the reason given: the first differs
/// from the Dual row in the scalar alone, and the second from the
/// forging row in the lane it hands the door alone.
///
/// ```
/// use geom_brep::NurbsLane;
/// let _ = NurbsLane::<f64>::certified();
/// ```
///
/// ```
/// use geom_brep::{EdgeCurve, EdgeCurveSpec, NurbsLane, PlaneNurbsLimbs, PlaneNurbsRefusal};
/// use geom::{Curve3, NurbsSurface, Surface};
/// use geom_core::{Band, Point3};
/// fn forge(
///     spec: EdgeCurveSpec<f64>,
///     ends: (Point3<f64>, Point3<f64>),
///     surfaces: impl Fn(geom_brep::keys::SurfaceKey) -> Result<Surface<f64>, geom_brep::SurfaceMiss>,
///     band: Band,
/// ) {
///     // Honest limbs for some other pair, with the two limbs a door
///     // records zeroed.
///     let forged = |c: &Curve3<f64>, t: (f64, f64), p: &Surface<f64>, w: &NurbsSurface<f64>,
///                   e: geom_core::Lever<f64>, b: Band|
///      -> Result<PlaneNurbsLimbs<f64>, PlaneNurbsRefusal> {
///         let mut limbs = geom_brep::plane_nurbs_limbs(c, t, p, w, e, b)?;
///         limbs.on_locus_max = 0.0;
///         limbs.hull_sup = 0.0;
///         Ok(limbs)
///     };
///     let _ = forged;
///     let lane = NurbsLane::certified();
///     let arm = geom_brep::ExtentBall::point(ends.0).lever_from(ends.1);
///     let _ = EdgeCurve::certify(spec, ends.0, ends.1, surfaces, geom_brep::ReachBounds::exact(arm), band, lane);
/// }
/// ```
#[derive(Clone, Copy)]
#[allow(clippy::type_complexity)]
pub struct NurbsLane<T: geom_core::Certifies> {
    /// `edge_nurbs::spline_door` at `T`: a spline pair's images and the
    /// limbs on them, the edge's own crossing asked between.
    spline_door: SplineDoor<T>,
    /// `edge_nurbs::spline_limbs` at `T`: the limbs on images in hand.
    spline_limbs: fn(
        &Curve3<T>,
        (T, T),
        SplinePair<'_, T>,
        &ChartImages,
        T,
        Band,
    ) -> Result<SsiCertificate, crate::edge_nurbs::PlaneNurbsRefusal>,
    /// `edge_nurbs::spline_crossing` at `T`.
    spline_crossing: fn(
        ((T, T), Run),
        SplinePair<'_, T>,
        &ChartImages,
        geom_core::Lever<T>,
        Band,
    ) -> Result<T, crate::edge_nurbs::PlaneNurbsRefusal>,
    /// [`crate::analytic_edge_limbs`] at `T`.
    analytic_limbs: fn(
        &Curve3<T>,
        (T, T),
        &Surface<T>,
        &Surface<T>,
        Band,
    ) -> Result<crate::CarrierOff, crate::edge_nurbs::AnalyticRung3Refusal>,
    /// [`NurbsLane::tangent_witness`] at `T`.
    tangent_witness: fn(
        &Curve3<T>,
        (T, T),
        &Surface<T>,
        Band,
    ) -> Result<(), crate::edge_nurbs::AnalyticRung3Refusal>,
    /// [`NurbsLane::tangent_touch`] at `T`.
    tangent_touch:
        fn(
            &Curve3<T>,
            (T, T),
            [(&Surface<T>, bool); 2],
            Band,
        )
            -> Result<crate::edge_nurbs::TouchMargin<T>, crate::edge_nurbs::AnalyticRung3Refusal>,
    /// [`crate::plane_nurbs_incidence`] at `T`.
    incidence:
        fn(
            &Curve3<T>,
            (T, T),
            &Surface<T>,
            &Surface<T>,
            Option<&crate::pcurve_cache::Pcurve<T>>,
            Band,
        )
            -> Result<crate::edge_nurbs::PlaneNurbsIncidence, crate::edge_nurbs::PlaneNurbsRefusal>,
    /// [`NurbsLane::spline_face_meetings`] at `T`.
    spline_face: fn(
        &Curve3<T>,
        (T, T),
        &geom::NurbsSurface<T>,
        Band,
        Option<crate::curve_face::spline_face::OffTheFace<'_>>,
    ) -> Result<
        Vec<crate::curve_face::spline_face::ChartMeeting<T>>,
        crate::curve_face::spline_face::SplineFaceRefusal,
    >,
    /// [`NurbsLane::surface_foot`] at `T`.
    surface_foot: fn(
        &geom::NurbsSurface<T>,
        Point3<T>,
        Band,
    ) -> Result<
        crate::stopped_foot::Foot<geom::SurfaceProjection<T>>,
        geom::SurfaceProjectionRun<T>,
    >,
    /// [`NurbsLane::chart_arm`] at `T`.
    chart_arm: fn(&geom::NurbsSurface<T>, Point3<T>, T) -> Result<f64, crate::ChartArmRefusal>,
    /// The chart's cells [`NurbsLane::chart_arm`] reads, built once.
    chart_arm_cells: ArmReader<T>,
    /// [`NurbsLane::window_normal_turn`] at `T`.
    window_normal_turn: WindowReader<T>,
    /// [`NurbsLane::bend_radius_beside`] at `T`.
    bend_radius_beside: BendReader<T>,
}

/// What an edge asks of its images before a spline door's limbs run: its
/// crossing, whose least sine the door does not read.
pub(crate) type Through<'a, T> =
    &'a dyn Fn(&ChartImages) -> Result<T, crate::edge_nurbs::PlaneNurbsRefusal>;

/// What a spline door proved: the images, what the limbs decided on them,
/// and what the limbs left.
pub(crate) type SplineProof = (
    (ChartImages, geom_core::k_stats::Replayable),
    SsiCertificate,
);

/// [`NurbsLane::spline_door`]'s routine.
type SplineDoor<T> = fn(
    &Curve3<T>,
    (T, T),
    SplinePair<'_, T>,
    T,
    Band,
    Through<'_, T>,
) -> Result<SplineProof, crate::edge_nurbs::PlaneNurbsRefusal>;

/// **A chart's curvature-arm reader** ([`NurbsLane::chart_arm`]), as a
/// value a walk holds ([`crate::WedgeWalk::bounded_by`]) to bound a spline
/// face's arm over an edge: the chart's cells at the cut asked, built once,
/// and how a coordinate at `T` is read where the arm is read
/// ([`crate::ChartArmCells::arm`]).
pub type ArmReader<T> = fn(
    &geom::NurbsSurface<T>,
    crate::CellResolution,
) -> Result<ArmCells<T>, crate::ChartArmRefusal>;

/// `x`'s certified bracket's two ends, NaN at both where it has none: for
/// a key, and for a reader that refuses on NaN. A reader that can refuse
/// where it reads takes [`geom_core::Bounds::ends`].
pub(crate) fn certified_ends<T: geom_core::CertifiedEnclosure>(x: T) -> (f64, f64) {
    x.certified_bracket()
        .map_or((f64::NAN, f64::NAN), geom_core::Ends::pair)
}

/// `p`'s coordinates' ends as `ends` reads them, `None` where one has
/// none.
pub(crate) fn point_ends<T: Real>(
    p: Point3<T>,
    ends: fn(T) -> Option<geom_core::Ends>,
) -> Option<[geom_core::Ends; 3]> {
    Some([ends(p.x)?, ends(p.y)?, ends(p.z)?])
}

/// What an [`ArmReader`] reads a chart into: its cells, and the read of a
/// number at `T` as its ends, `None` where it does not certify.
pub type ArmCells<T> = (crate::ChartArmCells, fn(T) -> Option<geom_core::Ends>);

/// **A chart's normal-turn reader over windows of its parameters**
/// ([`NurbsLane::window_normal_turn`]), as a value a walk holds
/// ([`crate::WedgeWalk::bounded_by`]) and reads at the resolution it needs.
pub type WindowReader<T> = fn(
    &geom::NurbsSurface<T>,
    &[crate::pcurve_cache::ChartWindow<T>],
    crate::offset_meters::CellResolution,
) -> Option<f64>;

/// **A reader of the radius that a chart bends at beside one of its lines**
/// ([`NurbsLane::bend_radius_beside`]), as a value a pass at any scalar holds.
pub type BendReader<T> = fn(
    &geom::NurbsSurface<T>,
    &crate::BesideLine<T>,
    crate::offset_meters::CellResolution,
) -> Option<f64>;

// bounds: lane-split — M7-8's 2026-09-02 amendment, the lane split as a BOUND: the lane door value
// NurbsLane::certified, the certification right its value stands for; reads no bracket
impl<T: geom_core::Certifies + geom_core::CertifiedBounds> NurbsLane<T> {
    /// The certification lane, and the only constructor there is: the
    /// limbs' free functions instantiated at `T`.
    #[must_use]
    pub const fn certified() -> Self {
        Self {
            spline_door: crate::edge_nurbs::spline_door::<T>,
            spline_limbs: crate::edge_nurbs::spline_limbs::<T>,
            spline_crossing: crate::edge_nurbs::spline_crossing::<T>,
            analytic_limbs: crate::edge_nurbs::analytic_edge_limbs::<T>,
            tangent_witness: crate::edge_nurbs::tangent_witness_limb::<T>,
            tangent_touch: crate::edge_nurbs::tangent_touch_limb::<T>,
            incidence: crate::edge_nurbs::plane_nurbs_incidence::<T>,
            spline_face: Self::spline_face_meetings,
            surface_foot: Self::certified_surface_foot,
            chart_arm: Self::certified_chart_arm,
            chart_arm_cells: Self::certified_chart_arm_cells,
            window_normal_turn: Self::certified_window_normal_turn,
            bend_radius_beside: Self::certified_bend_radius_beside,
        }
    }

    /// [`geom::NurbsSurface::project`] at `T`, read at `band`
    /// ([`crate::stopped_foot`]).
    fn certified_surface_foot(
        surface: &geom::NurbsSurface<T>,
        point: Point3<T>,
        band: Band,
    ) -> Result<crate::stopped_foot::Foot<geom::SurfaceProjection<T>>, geom::SurfaceProjectionRun<T>>
    {
        crate::stopped_foot::nearest_foot(surface.project(point), band, StoredRootRead::NurbsFoot)
    }

    /// [`Self::certified_chart_arm`]'s chart read once for an edge: its cells
    /// at `cut`, bounded once per chart
    /// ([`crate::ChartArmCells::beside_edge`]), with the read of a number at
    /// `T` as its bracket's ends.
    fn certified_chart_arm_cells(
        chart: &geom::NurbsSurface<T>,
        cut: crate::CellResolution,
    ) -> Result<ArmCells<T>, crate::ChartArmRefusal> {
        Ok((
            crate::ChartArmCells::beside_edge(
                &geom_core::scalar_map::Reads::read_brackets(chart),
                cut,
            )?,
            T::ends,
        ))
    }

    /// [`crate::offset_meters::chart_arm`] at `T`: the chart read on its
    /// numbers' brackets, whose cells enclose every chart the scalar stands
    /// for, and the point and the reach outward
    /// ([`crate::ChartArmCells::arm_outward`]), so the arm bounds from below
    /// the arm of each such chart at every point and reach they stand for.
    /// A number with no certified bracket is poison and no arm is read.
    fn certified_chart_arm(
        chart: &geom::NurbsSurface<T>,
        p: Point3<T>,
        reach: T,
    ) -> Result<f64, crate::ChartArmRefusal> {
        use geom_core::scalar_map::Reads;
        let (Some(p), Some(reach)) = (point_ends(p, T::ends), reach.ends()) else {
            return Err(crate::ChartArmRefusal::Poisoned);
        };
        crate::offset_meters::chart_arm(&chart.read_brackets(), p, reach)
    }

    /// [`crate::offset_meters::window_normal_turn`] at `T`, the chart read
    /// as [`Self::certified_chart_arm`] reads it, so the turn bounds every
    /// chart's the scalar stands for, and each window as the
    /// hull of its bounds' brackets, which holds every window the scalar
    /// stands for. A window with an end that has no certified bracket
    /// reads as poison and covers nothing.
    fn certified_window_normal_turn(
        chart: &geom::NurbsSurface<T>,
        windows: &[crate::pcurve_cache::ChartWindow<T>],
        resolution: crate::offset_meters::CellResolution,
    ) -> Option<f64> {
        let hulls: Vec<_> = windows
            .iter()
            .map(|w| {
                [
                    certified_ends(w.u_min).0,
                    certified_ends(w.u_max).1,
                    certified_ends(w.v_min).0,
                    certified_ends(w.v_max).1,
                ]
            })
            .collect();
        crate::offset_meters::window_normal_turn(
            &geom_core::scalar_map::Reads::read_brackets(chart),
            &hulls,
            resolution,
        )
    }

    /// [`crate::offset_meters::bend_radius_beside`] at `T`, the chart and the
    /// line read as [`Self::certified_window_normal_turn`] reads them. A number
    /// with no certified bracket reads no radius.
    fn certified_bend_radius_beside(
        chart: &geom::NurbsSurface<T>,
        strip: &crate::BesideLine<T>,
        resolution: crate::offset_meters::CellResolution,
    ) -> Option<f64> {
        let crate::BesideLine {
            line,
            run,
            sides,
            within,
        } = *strip;
        crate::offset_meters::bend_radius_beside(
            &geom_core::scalar_map::Reads::read_brackets(chart),
            &crate::BesideLine {
                line: crate::ChartLine {
                    axis: line.axis,
                    value: line.value.ends()?,
                },
                run: (run.0.ends()?, run.1.ends()?),
                sides,
                within,
            },
            resolution,
        )
    }

    /// **The storing door's admitting side**
    /// ([`crate::curve_face::StoresCrossing`], DUAL-DESIGN DL5.2): the
    /// proposal's candidate (its bracket's middle; at an enclosure scalar
    /// one number for the whole family) admitted by the solved-value door
    /// inside the enclosure its search proved, and its check run there.
    /// Against an analytic face the check is the surface's residual at the
    /// carrier's point, decided within the band's zero; against a spline
    /// chart, the point's distance from its foot on the chart. Each
    /// searched door's enclosure is the one it minted ([`crate::curve_face::Held`]):
    /// a ring composite's bracket, a conic's bisection, a line's advance
    /// across a chart. A bracket the search closed about a sign change is
    /// read again at its two ends before the door is entered.
    ///
    /// # Errors
    ///
    /// [`crate::curve_face::StoreRefusal`], as its variants say.
    pub(crate) fn admit_stored(
        found: &crate::curve_face::Proposal<T>,
        carrier: &geom::Curve3<T>,
        surface: &Surface<T>,
        band: Band,
    ) -> Result<(T, crate::curve_face::Candidates), crate::curve_face::StoreRefusal> {
        use crate::curve_face::{Candidates, Door, Held, StoreRefusal};
        use geom_core::solved::{Checked, decide_admit};
        let iterate = found.iterate();
        let candidate = iterate.middle().unwrap_or(f64::NAN);
        let residual = |at: T| crate::implicit_residual(surface, carrier.eval(at));
        // The sign change the search closed on, read again at the
        // bracket's two ends, each at the scalar the search proved its
        // side at: the residual it bisected, at the carrier's point, each
        // end's sign read alone (a product of two small residuals can
        // underflow to zero).
        // How the walk read a bracket's two ends (`composite::Closing`,
        // a conic's always proved).
        use crate::curve_face::composite::Closing;
        let changes_sign = |row: StoredRootRead, how: Closing| {
            use geom_core::Sign;
            let (lo, hi) = found.held().ends();
            // Each end is read as the walk read it.
            let side = |at: T| {
                let margin = geom_core::Margin::of(residual(at));
                match how {
                    Closing::Proved => geom_core::k_stats::prove(row, margin),
                    Closing::Band | Closing::Joined { .. } => {
                        geom_core::k_stats::decide(row, margin, band)
                    }
                }
            };
            let off = |s: Sign| s != Sign::Zero;
            match (how, side(lo), side(hi)) {
                (Closing::Proved, Ok(Sign::Zero), _) | (Closing::Proved, _, Ok(Sign::Zero)) => {
                    Ok(())
                }
                (_, Ok(a), Ok(b)) if a != b && off(a) && off(b) => Ok(()),
                // The span end within the band, the other end past it.
                (Closing::Joined { at_start: true }, Ok(Sign::Zero), Ok(b)) if off(b) => Ok(()),
                (Closing::Joined { at_start: false }, Ok(a), Ok(Sign::Zero)) if off(a) => Ok(()),
                (_, Ok(_), Ok(_)) => Err(StoreRefusal::Unbracketed(None)),
                (_, Err(diag), _) | (_, _, Err(diag)) => {
                    Err(StoreRefusal::Unbracketed(Some(diag.erased())))
                }
            }
        };
        let held = found.held();
        let on_residual = |at: T| Checked {
            residual: geom_core::Margin::of(residual(at)),
            witness: (),
        };
        let within = |admitted: Result<(geom_core::solved::Admitted<T>, ()), _>| {
            admitted
                .map(|(t, ())| {
                    let (t, bound) = t.into_parts();
                    (t, Candidates::Within(bound))
                })
                .map_err(StoreRefusal::Unadmitted)
        };
        match (found.door(), found.held()) {
            // Each door's own row for its root's point: the composite's is
            // its search's; a bisected conic's and a line's on a spline
            // face are the stored check's, named for the door.
            (Door::SplineComposite, Held::Composite(bracket)) => {
                if let crate::curve_face::composite::Bracket::Crossing(_, closing) = bracket {
                    changes_sign(StoredRootRead::SplineCompositeBracket, *closing)?;
                }
                within(decide_admit(
                    CompositeRead::RootOn,
                    candidate,
                    held,
                    band,
                    on_residual,
                ))
            }
            (Door::ConicQuadric | Door::ConicTorus, Held::Bisected(_)) => {
                changes_sign(StoredRootRead::ConicBracket, Closing::Proved)?;
                within(decide_admit(
                    StoredRootRead::ConicOn,
                    candidate,
                    held,
                    band,
                    on_residual,
                ))
            }
            (Door::SplineFace, Held::Advance(_)) => {
                let chart = surface.spline_chart().ok_or(StoreRefusal::Desync)?;
                let lane = Self::certified();
                let row = StoredRootRead::SplineFaceOn;
                let (t, foot) = decide_admit(row, candidate, held, band, |at: T| {
                    let (residual, witness) = match lane.surface_foot(chart, carrier.eval(at), band)
                    {
                        Ok(foot) => (geom_core::Margin::of(foot.iterate().distance), true),
                        Err(_) => (geom_core::Margin::of(T::zero()), false),
                    };
                    Checked { residual, witness }
                })
                .map_err(StoreRefusal::Unadmitted)?;
                let (t, bound) = t.into_parts();
                foot.then_some((t, Candidates::Within(bound)))
                    .ok_or(StoreRefusal::NoFoot)
            }
            (
                Door::SplineComposite
                | Door::ConicQuadric
                | Door::ConicTorus
                | Door::SplineFace
                | Door::PlaneCrossing
                | Door::LineRoots
                | Door::SpiricPlane
                | Door::Spiric
                | Door::Sheet
                | Door::EllipticCylinder
                | Door::Spheroid,
                _,
            ) => Err(StoreRefusal::Desync),
        }
    }

    /// The curve × face table's spline-face arm: the walk
    /// ([`crate::curve_face::spline_face::isolate_on`]), in certification
    /// arithmetic on a NURBS carrier's ruled sheet
    /// ([`crate::curve_face::spline_face::SpanCarrier`]), then its meetings placed at `T`
    /// ([`crate::curve_face::spline_face::settle`]).
    fn spline_face_meetings(
        carrier: &Curve3<T>,
        params: (T, T),
        chart: &geom::NurbsSurface<T>,
        band: Band,
        off: Option<crate::curve_face::spline_face::OffTheFace<'_>>,
    ) -> Result<
        Vec<crate::curve_face::spline_face::ChartMeeting<T>>,
        crate::curve_face::spline_face::SplineFaceRefusal,
    > {
        use crate::curve_face::spline_face::{ClosedIn, SpanCarrier, isolate_on, settle};
        let closed = ClosedIn::of(chart, band);
        let isolated = isolate_on(&SpanCarrier::of(carrier), params, chart, closed, band, off)?;
        settle(carrier, chart, &isolated, band)
    }
}

/// **The spline foot** — the parameter of a point moved along a NURBS
/// carrier, read by a door that moves an endpoint along one (the offset
/// door's re-anchor): the one foot ([`geom::one_foot`]), searched at
/// `f64` and admitted at `T`, which certifies, so its one constructor is
/// bounded there and a scalar outside them holds none.
#[derive(Clone, Copy)]
#[allow(clippy::type_complexity)]
pub struct SplineFoot<T: geom_core::Certifies> {
    foot: fn(
        &geom::NurbsCurve3<T>,
        Point3<T>,
        T,
        (Band, f64),
    ) -> Result<SplineFootAt<T>, geom::one_foot::FootUnsettled>,
}

/// **Where [`SplineFoot`] places a point on a spline**: an admitted
/// parameter with what its check bounded, or an end of the carrier's
/// domain the residual was proved not to point into.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(any(test, feature = "test-support"), derive(PartialEq))]
pub enum SplineFootAt<T> {
    /// The admitted foot ([`geom::one_foot::admit`]).
    Admitted {
        /// The parameter.
        t: T,
        /// How far along the carrier, in metres, another candidate the
        /// check admits could lie from `t`'s point.
        along: Option<geom_core::solved::Reach>,
    },
    /// An end of the domain: the distance falls past it, so the end is
    /// the carrier's nearest point near the seed, not a point the move
    /// reached.
    End(geom::one_foot::HeldEnd),
}

// bounds: lane-split — M7-8's 2026-09-02 amendment, the lane split as a BOUND (the lanes over
// Certifies): SplineFoot's constructor block; its one read is the seed's bracket midpoint, and it
// decides nothing
impl<T: geom_core::Certifies + geom_core::CertifiedBounds + geom::StoresFoot> SplineFoot<T> {
    /// The foot, instantiated at `T`.
    #[must_use]
    pub const fn certified() -> Self {
        Self {
            foot: Self::seeded_foot,
        }
    }

    /// The one foot, as the answer ([`geom::Curve3::settle_foot`]), from
    /// `seed`, held to the carrier's domain.
    fn seeded_foot(
        carrier: &geom::NurbsCurve3<T>,
        point: Point3<T>,
        seed: T,
        (band, rounding_reach): (Band, f64),
    ) -> Result<SplineFootAt<T>, geom::one_foot::FootUnsettled> {
        use geom::one_foot::Settled;
        let domain = carrier.knot_values().domain();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone()));
        let found = carrier.settle_foot(point, seed, Some(domain), band, rounding_reach)?;
        Ok(match found {
            Settled::Admitted { t, along } => SplineFootAt::Admitted { t, along },
            Settled::End(end) => SplineFootAt::End(end),
        })
    }
}

impl<T: geom_core::Certifies> NurbsLane<T> {
    /// The foot of `point` on a NURBS surface ([`geom::NurbsSurface::project`]),
    /// read as a foot at `band` ([`crate::stopped_foot::foot`]): its
    /// along-surface residuals read zero there. It is handed back as the
    /// door's [`crate::stopped_foot::Foot`], not a bare projection, so a
    /// caller holds a foot, not a foot on the point: its distance is the
    /// caller's to decide.
    ///
    /// # Errors
    ///
    /// The run ([`geom::SurfaceProjectionRun`]) where its best iterate
    /// does not read as a foot at `band`.
    pub fn surface_foot(
        self,
        surface: &geom::NurbsSurface<T>,
        point: Point3<T>,
        band: Band,
    ) -> Result<crate::stopped_foot::Foot<geom::SurfaceProjection<T>>, geom::SurfaceProjectionRun<T>>
    {
        (self.surface_foot)(surface, point, band)
    }

    /// **A certified lower bound on `chart`'s length scale at `p`, over
    /// `reach`** (`crate::offset_meters`' `chart_arm`, which names its
    /// slack): the largest radius within `reach` over which a certified
    /// bound on the curvature of the chart's cells stays at most its
    /// reciprocal. The true arm lies between it and `reach`, and
    /// [`crate::classify_seam`] brackets a spline face's arm between the
    /// two, so the slack, which has no bound, costs an escalation and never
    /// a class.
    ///
    /// # Errors
    ///
    /// [`crate::ChartArmRefusal`] where no bound is read: a chart the
    /// patch bound refuses, a C⁰ crease within `reach`, an unbounded
    /// curvature at `p` (a pole), or a point or reach that is no number at
    /// `T` (`Poisoned`). One known to a bracket is read outward. A chart
    /// whose own numbers are wider than a point is a set of charts: they
    /// read as poison, and no arm is read of it.
    pub fn chart_arm(
        self,
        chart: &geom::NurbsSurface<T>,
        p: Point3<T>,
        reach: T,
    ) -> Result<f64, crate::ChartArmRefusal> {
        (self.chart_arm)(chart, p, reach)
    }

    /// **A certified bound on how far `chart`'s unit normal turns over a
    /// chain of `windows`** of its knot domain, each meeting the next
    /// (`crate::offset_meters`' `window_normal_turn`), in radians: the
    /// angle between its normals at any two points of the windows is at
    /// most it, read off the chart's cells (each window's shape-operator
    /// norm times the longest path its box carries, summed). `None` where
    /// a window has no bound.
    #[must_use]
    pub fn window_normal_turn(
        self,
        chart: &geom::NurbsSurface<T>,
        windows: &[crate::pcurve_cache::ChartWindow<T>],
        resolution: crate::offset_meters::CellResolution,
    ) -> Option<f64> {
        (self.window_normal_turn)(chart, windows, resolution)
    }

    /// **A certified lower bound on the radius `chart` bends at beside a line
    /// of it**, everywhere in `strip` (`crate::offset_meters`'
    /// `bend_radius_beside`), `f64::MAX` where it is flat. `None` where the
    /// strip has no bound.
    #[must_use]
    pub fn bend_radius_beside(
        self,
        chart: &geom::NurbsSurface<T>,
        strip: &crate::BesideLine<T>,
        resolution: crate::offset_meters::CellResolution,
    ) -> Option<f64> {
        (self.bend_radius_beside)(chart, strip, resolution)
    }

    /// The images of a carrier of any kind on a pair with a spline side,
    /// and C2's limbs on them over `params`, `through` asked of the images
    /// before the limbs run (`edge_nurbs::spline_door`).
    pub(crate) fn spline_door(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        pair: SplinePair<'_, T>,
        extent: T,
        band: Band,
        through: Through<'_, T>,
    ) -> Result<SplineProof, crate::edge_nurbs::PlaneNurbsRefusal> {
        (self.spline_door)(carrier, params, pair, extent, band, through)
    }

    /// C2's limbs of a carrier on a pair with a spline side, through
    /// images in hand (`edge_nurbs::spline_limbs`).
    pub(crate) fn spline_limbs(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        pair: SplinePair<'_, T>,
        images: &ChartImages,
        extent: T,
        band: Band,
    ) -> Result<SsiCertificate, crate::edge_nurbs::PlaneNurbsRefusal> {
        (self.spline_limbs)(carrier, params, pair, images, extent, band)
    }

    /// An edge's crossing angle over its own extent, at its images' feet
    /// (`edge_nurbs::spline_crossing`).
    pub(crate) fn spline_crossing(
        self,
        run: ((T, T), Run),
        pair: SplinePair<'_, T>,
        images: &ChartImages,
        extent: geom_core::Lever<T>,
        band: Band,
    ) -> Result<T, crate::edge_nurbs::PlaneNurbsRefusal> {
        (self.spline_crossing)(run, pair, images, extent, band)
    }

    /// The lane's incidence alone for a carrier of any kind on a plane ×
    /// NURBS pair ([`crate::plane_nurbs_incidence`]), over `params`.
    fn incidence(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        plane: &Surface<T>,
        wall: &Surface<T>,
        stated: Option<&crate::pcurve_cache::Pcurve<T>>,
        band: Band,
    ) -> Result<crate::edge_nurbs::PlaneNurbsIncidence, crate::edge_nurbs::PlaneNurbsRefusal> {
        (self.incidence)(carrier, params, plane, wall, stated, band)
    }

    /// C2's limbs of a carrier of any kind between two analytic
    /// surfaces ([`crate::analytic_edge_limbs`]).
    pub(crate) fn analytic_limbs(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        s1: &Surface<T>,
        s2: &Surface<T>,
        band: Band,
    ) -> Result<crate::CarrierOff, crate::edge_nurbs::AnalyticRung3Refusal> {
        (self.analytic_limbs)(carrier, params, s1, s2, band)
    }

    /// **A tangent witness's limb 2 against one operand** (C7, C2): the
    /// carrier within ε of `operand` over `params`, decided.
    ///
    /// # Errors
    ///
    /// The limb's own [`crate::AnalyticRung3Refusal`].
    pub fn tangent_witness(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        operand: &Surface<T>,
        band: Band,
    ) -> Result<(), crate::AnalyticRung3Refusal> {
        (self.tangent_witness)(carrier, params, operand, band)
    }

    /// **A tangent carrier's touch between samples** (C7): the pair's
    /// signed separation `s = c₁·d₁ + c₂·d₂`, each `dᵢ` the carrier's
    /// signed distance from its operand and `cᵢ` the side it is read from
    /// (`true` for `+1`), bounded over `params` by a certified enclosure
    /// on one partition the two operands share and, where the scalar holds
    /// enclosures, by the two distances in closed form. The caller decides
    /// it at ε ([`crate::TouchMargin::decide`]).
    ///
    /// # Errors
    ///
    /// [`crate::AnalyticRung3Refusal`] naming the operand whose signed
    /// distance has no certified enclosure.
    pub fn tangent_touch(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        operands: [(&Surface<T>, bool); 2],
        band: Band,
    ) -> Result<crate::TouchMargin<T>, crate::AnalyticRung3Refusal> {
        (self.tangent_touch)(carrier, params, operands, band)
    }

    /// **A span against a spline chart**: the meetings strictly
    /// inside `params`, ascending, each with its chart point, by the
    /// curve × face table's spline-face arm
    /// ([`crate::curve_face::spline_face::isolate`], then
    /// [`crate::curve_face::spline_face::settle`]).
    ///
    /// # Errors
    ///
    /// [`crate::curve_face::spline_face::SplineFaceRefusal`], as its
    /// variants say.
    pub fn chart_meetings(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        chart: &geom::NurbsSurface<T>,
        band: Band,
    ) -> Result<
        Vec<crate::curve_face::spline_face::ChartMeeting<T>>,
        crate::curve_face::spline_face::SplineFaceRefusal,
    > {
        self.chart_meetings_on(carrier, params, chart, band, None)
    }

    /// [`Self::chart_meetings`] for one face on the chart, which `off`
    /// reads: every meeting of the face, where one off it may be listed or
    /// left out ([`crate::curve_face::spline_face::isolate_on`]).
    ///
    /// # Errors
    ///
    /// As [`Self::chart_meetings`].
    pub fn chart_meetings_on(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        chart: &geom::NurbsSurface<T>,
        band: Band,
        off: Option<crate::curve_face::spline_face::OffTheFace<'_>>,
    ) -> Result<
        Vec<crate::curve_face::spline_face::ChartMeeting<T>>,
        crate::curve_face::spline_face::SplineFaceRefusal,
    > {
        (self.spline_face)(carrier, params, chart, band, off)
    }
}

impl<T: geom_core::Certifies> SplineFoot<T> {
    /// The foot of `point` on a NURBS `carrier`, searched from `seed`
    /// and admitted at `band` ([`SplineFootAt`]): the parameter of a
    /// point moved along the carrier, read on the branch it was moved
    /// from. The admission bounds the foot along the carrier; whether
    /// its point is the moved corner is the caller's decision, read at
    /// the admitted value.
    ///
    /// # Errors
    ///
    /// `rounding_reach` is the run's `R` ([`geom_core::Tol::rounding_reach`]),
    /// which the foot is posed against at `f64`.
    ///
    /// [`geom::one_foot::FootUnsettled`]: no enclosure proved, or the
    /// candidate refused.
    pub fn carrier_foot(
        self,
        carrier: &geom::NurbsCurve3<T>,
        point: Point3<T>,
        seed: T,
        band: Band,
        rounding_reach: f64,
    ) -> Result<SplineFootAt<T>, geom::one_foot::FootUnsettled> {
        (self.foot)(carrier, point, seed, (band, rounding_reach))
    }
}

/// The storing door's admitting side at a `Sym`, where an admitted value
/// is an opaque unknown and claims nothing (DL5.2).
// bounds: lane-split — 2026-12-02, the storing door (GERM U4d, `[ev]` PR 8020) admits at a Sym
// through NurbsLane::admit_stored, at the lane's bound
impl<T> crate::curve_face::StoresCrossing for geom_core::Sym<T>
where
    Self: geom_core::Certifies + geom_core::CertifiedBounds,
{
    fn store(
        found: &crate::curve_face::Proposal<Self>,
        carrier: &geom::Curve3<Self>,
        surface: &Surface<Self>,
        band: Band,
    ) -> Result<(Self, crate::curve_face::Candidates), crate::curve_face::StoreRefusal> {
        NurbsLane::<Self>::admit_stored(found, carrier, surface, band)
    }

    fn lifted(
        at: Self,
        _residual: impl Fn(Self) -> Self,
        _slope: impl Fn(Self) -> Self,
    ) -> Result<Self, crate::curve_face::StoreRefusal> {
        Ok(at)
    }
}

/// **A [`NurbsLane`] as a pass that runs at every scalar holds it**: the
/// lane at a scalar that certifies, [`geom_core::NoLane`] (no values)
/// at one that does not (`geom-core` README, DL5.3). Sealed: the lane and
/// `NoLane` are its only implementors, so a pass that holds one holds
/// the value of the lane's one constructor or nothing. In the block
/// below every method is written out, so the seal is what refuses it:
///
/// ```compile_fail,E0277
/// use geom_core::{Dual64, Point3};
/// #[derive(Clone, Copy)]
/// struct Mine;
/// impl geom_brep::NurbsLaneOf<Dual64> for Mine {
///     fn surface_foot(
///         self,
///         _s: &geom::NurbsSurface<Dual64>,
///         _p: Point3<Dual64>,
///         _band: geom_core::Band,
///     ) -> Result<geom_brep::stopped_foot::Foot<geom::SurfaceProjection<Dual64>>, geom::SurfaceProjectionRun<Dual64>> {
///         unimplemented!()
///     }
///     fn chart_arm(
///         self,
///         _c: &geom::NurbsSurface<Dual64>,
///         _p: Point3<Dual64>,
///         _reach: Dual64,
///     ) -> Result<f64, geom_brep::ChartArmRefusal> {
///         unimplemented!()
///     }
///     fn window_reader(self) -> geom_brep::WindowReader<Dual64> {
///         unimplemented!()
///     }
///     fn bend_reader(self) -> geom_brep::BendReader<Dual64> {
///         unimplemented!()
///     }
///     fn arm_reader(self) -> geom_brep::ArmReader<Dual64> {
///         unimplemented!()
///     }
///     fn tangent_witness(
///         self,
///         _c: &geom::Curve3<Dual64>,
///         _t: (Dual64, Dual64),
///         _s: &geom::Surface<Dual64>,
///         _b: geom_core::Band,
///     ) -> Result<(), geom_brep::AnalyticRung3Refusal> {
///         unimplemented!()
///     }
///     fn tangent_touch(
///         self,
///         _c: &geom::Curve3<Dual64>,
///         _t: (Dual64, Dual64),
///         _s: [(&geom::Surface<Dual64>, bool); 2],
///         _b: geom_core::Band,
///     ) -> Result<geom_core::Interval, geom_brep::AnalyticRung3Refusal> {
///         unimplemented!()
///     }
/// }
/// ```
pub trait NurbsLaneOf<T: Real>: crate::lane_seal::Sealed + Copy + Send + Sync {
    /// [`NurbsLane::surface_foot`].
    ///
    /// # Errors
    /// The lane's own.
    fn surface_foot(
        self,
        surface: &geom::NurbsSurface<T>,
        point: Point3<T>,
        band: Band,
    ) -> Result<crate::stopped_foot::Foot<geom::SurfaceProjection<T>>, geom::SurfaceProjectionRun<T>>;

    /// [`NurbsLane::chart_arm`].
    ///
    /// # Errors
    /// The lane's own.
    fn chart_arm(
        self,
        chart: &geom::NurbsSurface<T>,
        p: Point3<T>,
        reach: T,
    ) -> Result<f64, crate::ChartArmRefusal>;

    /// [`NurbsLane::window_normal_turn`], as the reader a walk holds.
    fn window_reader(self) -> WindowReader<T>;

    /// [`NurbsLane::bend_radius_beside`], as the reader a pass holds.
    fn bend_reader(self) -> BendReader<T>;

    /// [`NurbsLane::chart_arm`], as the reader a walk holds.
    fn arm_reader(self) -> ArmReader<T>;

    /// [`NurbsLane::tangent_witness`].
    ///
    /// # Errors
    /// The limb's own.
    fn tangent_witness(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        operand: &Surface<T>,
        band: Band,
    ) -> Result<(), crate::AnalyticRung3Refusal>;

    /// [`NurbsLane::tangent_touch`].
    ///
    /// # Errors
    /// The reading's own.
    fn tangent_touch(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        operands: [(&Surface<T>, bool); 2],
        band: Band,
    ) -> Result<crate::TouchMargin<T>, crate::AnalyticRung3Refusal>;
}

impl<T: geom_core::Certifies> NurbsLaneOf<T> for NurbsLane<T> {
    fn surface_foot(
        self,
        surface: &geom::NurbsSurface<T>,
        point: Point3<T>,
        band: Band,
    ) -> Result<crate::stopped_foot::Foot<geom::SurfaceProjection<T>>, geom::SurfaceProjectionRun<T>>
    {
        (self.surface_foot)(surface, point, band)
    }

    fn chart_arm(
        self,
        chart: &geom::NurbsSurface<T>,
        p: Point3<T>,
        reach: T,
    ) -> Result<f64, crate::ChartArmRefusal> {
        (self.chart_arm)(chart, p, reach)
    }

    fn window_reader(self) -> WindowReader<T> {
        self.window_normal_turn
    }

    fn bend_reader(self) -> BendReader<T> {
        self.bend_radius_beside
    }

    fn arm_reader(self) -> ArmReader<T> {
        self.chart_arm_cells
    }

    fn tangent_witness(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        operand: &Surface<T>,
        band: Band,
    ) -> Result<(), crate::AnalyticRung3Refusal> {
        Self::tangent_witness(self, carrier, params, operand, band)
    }

    fn tangent_touch(
        self,
        carrier: &Curve3<T>,
        params: (T, T),
        operands: [(&Surface<T>, bool); 2],
        band: Band,
    ) -> Result<crate::TouchMargin<T>, crate::AnalyticRung3Refusal> {
        Self::tangent_touch(self, carrier, params, operands, band)
    }
}

impl<T: Real> NurbsLaneOf<T> for geom_core::NoLane {
    fn surface_foot(
        self,
        _surface: &geom::NurbsSurface<T>,
        _point: Point3<T>,
        _band: Band,
    ) -> Result<crate::stopped_foot::Foot<geom::SurfaceProjection<T>>, geom::SurfaceProjectionRun<T>>
    {
        match self {}
    }

    fn chart_arm(
        self,
        _chart: &geom::NurbsSurface<T>,
        _p: Point3<T>,
        _reach: T,
    ) -> Result<f64, crate::ChartArmRefusal> {
        match self {}
    }

    fn window_reader(self) -> crate::WindowReader<T> {
        match self {}
    }

    fn bend_reader(self) -> crate::BendReader<T> {
        match self {}
    }

    fn arm_reader(self) -> crate::ArmReader<T> {
        match self {}
    }

    fn tangent_witness(
        self,
        _carrier: &Curve3<T>,
        _params: (T, T),
        _operand: &Surface<T>,
        _band: Band,
    ) -> Result<(), crate::AnalyticRung3Refusal> {
        match self {}
    }

    fn tangent_touch(
        self,
        _carrier: &Curve3<T>,
        _params: (T, T),
        _operands: [(&Surface<T>, bool); 2],
        _band: Band,
    ) -> Result<crate::TouchMargin<T>, crate::AnalyticRung3Refusal> {
        match self {}
    }
}

/// **A [`SplineFoot`] as a pass that runs at every scalar holds it**
/// ([`NurbsLaneOf`]'s shape and seal).
///
/// ```compile_fail,E0277
/// use geom_core::Point3;
/// #[derive(Clone, Copy)]
/// struct Mine;
/// impl geom_brep::SplineFootOf<f64> for Mine {
///     fn carrier_foot(
///         self,
///         _c: &geom::NurbsCurve3<f64>,
///         _p: Point3<f64>,
///         _seed: f64,
///         _band: geom_core::Band,
///         _rounding_reach: f64,
///     ) -> Result<geom_brep::SplineFootAt<f64>, geom::one_foot::FootUnsettled> {
///         unimplemented!()
///     }
/// }
/// ```
pub trait SplineFootOf<T: Real>: crate::lane_seal::Sealed + Copy + Send + Sync {
    /// [`SplineFoot::carrier_foot`].
    ///
    /// # Errors
    /// The door's own.
    fn carrier_foot(
        self,
        carrier: &geom::NurbsCurve3<T>,
        point: Point3<T>,
        seed: T,
        band: Band,
        rounding_reach: f64,
    ) -> Result<SplineFootAt<T>, geom::one_foot::FootUnsettled>;
}

impl<T: geom_core::Certifies> SplineFootOf<T> for SplineFoot<T> {
    fn carrier_foot(
        self,
        carrier: &geom::NurbsCurve3<T>,
        point: Point3<T>,
        seed: T,
        band: Band,
        rounding_reach: f64,
    ) -> Result<SplineFootAt<T>, geom::one_foot::FootUnsettled> {
        (self.foot)(carrier, point, seed, (band, rounding_reach))
    }
}

impl<T: Real> SplineFootOf<T> for geom_core::NoLane {
    fn carrier_foot(
        self,
        _carrier: &geom::NurbsCurve3<T>,
        _point: Point3<T>,
        _seed: T,
        _band: Band,
        _rounding_reach: f64,
    ) -> Result<SplineFootAt<T>, geom::one_foot::FootUnsettled> {
        match self {}
    }
}

impl<T: Decide> EdgeCurve<T> {
    /// The carrier's derivative where a walk along the edge leaves and
    /// where it arrives, each in the direction of travel: `he_plus`
    /// walks `t₀ → t₁`, the other half `t₁ → t₀` with both negated.
    /// Neither is normalized.
    pub fn walk_tangents(&self, he_plus: bool) -> (geom_core::Vec3<T>, geom_core::Vec3<T>) {
        let (t0, t1) = self.params();
        if he_plus {
            (self.stored.deriv(t0), self.stored.deriv(t1))
        } else {
            (-self.stored.deriv(t1), -self.stored.deriv(t0))
        }
    }

    /// The carrier's second derivative where a walk along the edge
    /// leaves ([`Self::walk_tangents`]' walk). Reversing the walk flips
    /// the first derivative only: position along it is `c(t₁ − τ)`, so
    /// `d²/dτ² = c″(t₁)`.
    pub fn walk_departure_deriv2(&self, he_plus: bool) -> geom_core::Vec3<T> {
        let (t0, t1) = self.params();
        self.stored.deriv2(if he_plus { t0 } else { t1 })
    }
}

impl<T: Real> EdgeCurve<T> {
    /// The intensional description (authoritative, D2/U2): D2's two
    /// intrinsic arms, ONE conventional form, and the fenced
    /// scaffolding door.
    ///
    /// Handed out by reference, never by value: [`EdgeDescription`]
    /// carries a [`crate::Pcurve`] and is therefore not `Copy` — an
    /// edge description is read, not moved around.
    pub fn description(&self) -> &EdgeDescription<T> {
        &self.description
    }

    /// The **authority record** (U2 Q3): whether a modeler DECLARED
    /// this locus, and with what sketch source.
    pub fn authority(&self) -> EdgeAuthority<T> {
        self.authority
    }

    /// The cached carrier curve (a certified derived cache, D4 ¶2), **as
    /// a reader of the edge reads it**: the stored carrier, and on a
    /// periodic spline its clamped view over the edge's interval, a
    /// clamped spline whose interior knots are simple. What the edge
    /// stores is [`Self::stored_carrier`], the one that a door which makes
    /// an edge on this one's curve takes: a copy of what is read here is
    /// another statement of the curve, and on a loop only a stretch of it,
    /// which has no curve past this edge's ends.
    pub fn carrier(&self) -> &Curve3<T> {
        self.reading.as_ref().unwrap_or(&self.stored)
    }

    /// **The carrier the edge stores**: the one a restatement, a split
    /// or a map of the edge carries on, and the one two edges of one
    /// curve share. It differs from [`Self::carrier`] on a periodic
    /// cubic, the whole loop the edge is a span of.
    pub fn stored_carrier(&self) -> &StatedCurve<T> {
        &self.stored
    }

    /// **This edge with every scalar of its carrier restated through
    /// `map`**, its description, interval and certificate kept and
    /// nothing certified again: the fixture of a row that wants a built
    /// body's geometry written in other terms, or written wrong
    /// (`topo::test_support::restate_geometry`).
    #[cfg(feature = "test-support")]
    #[doc(hidden)]
    pub fn restate_carrier(&mut self, map: impl Fn(T) -> T) {
        let map = geom_core::lift::Stated(map);
        self.stored = StatedCurve::new(self.stored.fixture_at(&map));
        self.reading = self.reading.as_ref().map(|view| view.fixture_at(&map));
    }

    /// **This edge on `carrier` over `params`**, its description and
    /// certificate kept and nothing certified again
    /// (`topo::test_support::stretched_along`).
    #[cfg(feature = "test-support")]
    #[doc(hidden)]
    pub fn restate_on(&mut self, carrier: Curve3<T>, params: (T, T)) {
        self.stored = StatedCurve::new(carrier);
        self.reading = None;
        (self.param_start, self.param_end) = params;
    }

    /// The certified carrier-parameter interval `(t₀, t₁)` —
    /// `he_plus`-forward, a certified cache of the vertex-derived
    /// bounds (module docs).
    pub fn params(&self) -> (T, T) {
        (self.param_start, self.param_end)
    }

    /// What the scalar's door gave this edge to carry
    /// ([`Real::Carries`]): the attachment-time certification record at
    /// a certifying scalar, nothing at a tangent-transport one.
    pub fn certificate(&self) -> &T::Carries<Certificate<T>> {
        &self.certificate
    }

    /// Where the edge's extent stands against one period of its
    /// stored carrier, as check 2 decided it at the mint: `None` on a
    /// carrier with no period (a line, a clamped spline). An edge on a
    /// periodic spline carries its loop's, though it reads as a spline.
    pub fn turn(&self) -> Option<&SpanTurn<T>> {
        self.turn.as_ref()
    }

    /// **How much of its carrier the edge covers**: the whole of one that
    /// repeats where check 2 decided the edge a whole turn, and otherwise
    /// the window [`Self::params`]. The whole carrier holds every edge on
    /// it, so a cover over it is sound whatever the turn. Check 2 admits
    /// no edge of zero length and none over a period, and it reads
    /// [`Within::Whole`] only where what the edge leaves out is within the
    /// zero band, so the whole carrier is past the edge by no more than
    /// that.
    ///
    /// For a distance the whole says less than the edge's own window: an
    /// arc's far distance, and a near one on an ellipse held on its arc,
    /// are read off four pieces, which the whole starts at the carrier's
    /// parameter zero and the window at the edge's seam. So from the
    /// edge's own vertex the whole can read farther (by an eighth,
    /// measured), and never short.
    ///
    /// An edge on a periodic spline is read as its clamped view
    /// ([`Self::carrier`]), a spline with no period: its window.
    pub fn cover_span(&self) -> geom::cover::CoverSpan<T> {
        let whole = self.turn.is_some_and(|t| t.turn() == Within::Whole);
        if whole && self.carrier().period().is_some() {
            geom::cover::CoverSpan::Whole
        } else {
            let (t0, t1) = self.params();
            geom::cover::ParamWindow::new(t0, t1).into()
        }
    }

    /// The same certified carrier with its description's **SURFACE
    /// KEYS** rewritten, for a transplant into another body's arenas.
    ///
    /// A surface key is an arena handle, not geometry: the two
    /// intrinsic arms and the chart arm name the surfaces their locus
    /// is stated against, and a graft that re-creates
    /// those surfaces BITWISE under fresh keys has changed the handles
    /// and nothing else. The certificate — a residual over the
    /// description, the carrier, the interval and the surfaces' VALUES
    /// — is therefore still the certificate of exactly this geometry,
    /// and travels verbatim.
    ///
    /// It mints an `EdgeCurve` without a run of the schedule, as
    /// [`EdgeCurve::with_charts_v_mirrored`] and [`EdgeCurve::carried`]
    /// do, and it is narrow on purpose: nothing but the keys may differ,
    /// so it cannot express a geometry change. Its
    /// existence is what lets a transplant carry descriptions whose
    /// surfaces the certification lanes cannot re-certify at all (a
    /// rational NURBS wall certifies nowhere — see
    /// `CertifyError::Unimplemented`), which is not a licence to
    /// invent a certificate: the source body's run is the certificate.
    ///
    /// `None` when `remap` does not answer for a key the description
    /// names — a dangling handle is never written.
    #[must_use]
    pub fn with_remapped_surfaces(
        &self,
        mut remap: impl FnMut(crate::keys::SurfaceKey) -> Option<crate::keys::SurfaceKey>,
    ) -> Option<Self> {
        self.try_with_remapped_surfaces(|k| remap(k).ok_or(())).ok()
    }

    /// [`EdgeCurve::with_remapped_surfaces`] through a total `remap`.
    #[must_use]
    pub fn with_remapped_surfaces_total(
        &self,
        mut remap: impl FnMut(crate::keys::SurfaceKey) -> crate::keys::SurfaceKey,
    ) -> Self {
        let Ok(remapped) =
            self.try_with_remapped_surfaces(|k| Ok::<_, core::convert::Infallible>(remap(k)));
        remapped
    }

    fn try_with_remapped_surfaces<E>(
        &self,
        mut remap: impl FnMut(crate::keys::SurfaceKey) -> Result<crate::keys::SurfaceKey, E>,
    ) -> Result<Self, E> {
        let description = match self.description {
            EdgeDescription::Intersection { pair, ref selector } => {
                let (pair, selector) = selector.try_remapped(pair, &mut remap)?;
                EdgeDescription::Intersection { pair, selector }
            }
            EdgeDescription::TangentIntersection { pair, witness } => {
                EdgeDescription::TangentIntersection {
                    pair: pair.try_map(&mut remap)?,
                    witness,
                }
            }
            EdgeDescription::OnPair { pair } => EdgeDescription::OnPair {
                pair: pair.try_map(&mut remap)?,
            },
            // The chart IMAGE travels verbatim, because it is geometry
            // stated in chart COORDINATES, which a bitwise re-creation
            // of the surface leaves untouched. Only the handle moves.
            EdgeDescription::Chart(ref c) => EdgeDescription::Chart(ChartCurve {
                surface: remap(c.surface)?,
                pcurve: c.pcurve.clone(),
                wrap: c.wrap,
            }),
            // A scaffold names no surface — there is none yet.
            EdgeDescription::Scaffold(m) => EdgeDescription::Scaffold(m),
        };
        Ok(Self {
            description,
            authority: self.authority,
            stored: self.stored.clone(),
            reading: self.reading.clone(),
            param_start: self.param_start,
            param_end: self.param_end,
            turn: self.turn,
            certificate: self.certificate.clone(),
        })
    }

    /// The same certified carrier with every image its description
    /// states in a chart `turned` answers for **mirrored in `v`**
    /// ([`crate::Pcurve::mirror_v`]), for charts whose second frame axis
    /// was negated. The certificate travels verbatim; the carrier,
    /// interval, authority and wrap flag are untouched. An image in any
    /// other chart, and a description that states no image
    /// ([`EdgeDescription::stated_images`]), come back as they are.
    ///
    /// It mints an `EdgeCurve` without a run of the schedule, and is
    /// narrow for the same reason as
    /// [`EdgeCurve::with_remapped_surfaces`]: it cannot express a
    /// geometry change. Why the certificate of the source is the
    /// certificate of the result is stated once, on
    /// [`crate::Pcurve::mirror_v`]: the mirrored image on the mirrored
    /// chart evaluates to the same 3-D points, so `|C(t) − S(P(t))|` at
    /// every sample is the number the run produced, and a bound over the
    /// span bounds the same miss (its rounding is the source's patch's,
    /// not the mirrored one's). Whoever negates a chart's frame owes this
    /// re-statement to every image on it, which is what makes an
    /// orientation reversal a certification-preserving map rather than a
    /// geometry change with a stale certificate beside it.
    ///
    /// # Errors
    ///
    /// `None` where [`crate::Pcurve::mirror_v`] answers `None` for an
    /// image in a turned chart: that door names each, and why none lies on
    /// a plane, the one chart its producer (`topo::revert`) turns.
    #[must_use]
    pub fn with_charts_v_mirrored(
        &self,
        turned: impl Fn(crate::keys::SurfaceKey) -> bool,
    ) -> Option<Self> {
        let description = self
            .description
            .try_map_stated_images(
                |surface, image| {
                    if turned(surface) {
                        image.mirror_v().ok_or(())
                    } else {
                        Ok(image.clone())
                    }
                },
                || (),
            )
            .ok()?;
        Some(Self {
            description,
            authority: self.authority,
            stored: self.stored.clone(),
            reading: self.reading.clone(),
            param_start: self.param_start,
            param_end: self.param_end,
            turn: self.turn,
            certificate: self.certificate.clone(),
        })
    }

    /// **This edge under an isometry, its certificate carried**: the
    /// mapped `carrier`, `description` and `authority` on this edge's
    /// interval, with its turn and certificate verbatim.
    ///
    /// The certificate's number is `max_residual`, a distance between
    /// the description and its carrier at the schedule's parameters, and
    /// the turn is the interval against one period. An isometry keeps
    /// both. The certificate's locus ([`Certificate::locus`]) keeps its
    /// own support, the curve and surfaces it was proved on and the span
    /// first proved: check 6 reads it only where that covers the image by
    /// value ([`LocusCertificate::covers`]), and derives the image's again
    /// wherever the map moved it. Its contact is kept and read alike
    /// ([`crate::contact_certificate`]).
    /// That holds only where the arguments are this edge's data under one
    /// isometry, or under the family of isometries a boxed motion
    /// encloses: then the data encloses the edge's image under each
    /// member, every member keeps the distance and the turn, and the
    /// carried certificate is each image's.
    ///
    /// Or `description` alone may differ, stating each image as the mint
    /// places it on this edge's own carrier and surfaces
    /// ([`crate::Pcurve::placed_again`]). The certificate bounds a
    /// distance in space, from the carrier to the surface point the image
    /// names. The mint derives an image from its carrier and surface
    /// alone, and an isometry moves both, so a placed image names the
    /// points the source's own minted image did, up to rounding and to
    /// whole periods, which move no surface point: the number is still
    /// its bound. An image the mint did not derive is replaced by the
    /// mint's, which a finish's edge certification reads again.
    ///
    /// Keeping either is the caller's: `topo`'s data map (`map_isometry`)
    /// passes the first, and its mirror's placing the second.
    #[must_use]
    pub fn carried(
        &self,
        carrier: StatedCurve<T>,
        description: EdgeDescription<T>,
        authority: EdgeAuthority<T>,
    ) -> Self
    where
        T: SpanLocate,
    {
        let (param_start, param_end) = self.params();
        Self {
            description,
            authority,
            reading: match reading_of(&carrier, (param_start, param_end)) {
                Ok(reading) => reading,
                // A map keeps the carrier's kind, its knots and the
                // interval, so the view this edge was certified on
                // exists on the image.
                Err(e) => unreachable!("a mapped edge's carrier has no view over its span: {e}"),
            },
            stored: carrier,
            param_start,
            param_end,
            turn: self.turn,
            certificate: self.certificate.clone(),
        }
    }

    /// The carrier parameter at schedule sample `i` (i ∈ 0…8): the
    /// module-doc schedule ([`sample_param`]). Exposed so the
    /// tier-3 validator samples the *same* parameters the certification
    /// did (D9).
    pub fn sample_param(&self, i: u32) -> T {
        sample_param(self.param_start, self.param_end, i)
    }
}

impl<T: SpanLocate> EdgeCurve<T> {
    /// The carrier point at the middle of the certified parameter
    /// interval ([`Curve3::mid_point`]) — a point ON the edge, interior
    /// to it, whatever the carrier kind.
    pub fn mid_point(&self) -> Point3<T> {
        self.stored.mid_point(self.param_start, self.param_end)
    }

    /// The two **uncertified child specs** of splitting this certified
    /// carrier at interior parameter `t` (M3 PR 1, for `split_edge`):
    /// the carrier is unchanged and the interval splits at `t`
    /// (`[t₀, t]` / `[t, t₁]` — both forward for interior `t`, so the
    /// forward-span gate is untouched); the description splits
    /// honestly per kind — `MappedCurve` via
    /// [`crate::MappedCurve::restrict`] at the interval fractions,
    /// `Intersection` keeps its surfaces with each child's witness
    /// re-minted as its own mid-parameter carrier point (the witness
    /// contract, bitwise the certification schedule's middle sample),
    /// a chart image keeps its chart, its parent's image and its wrap flag.
    /// A shared row is the parent's too. The caller places both over the
    /// child's own interval ([`EdgeCurveSpec::placed`]).
    ///
    /// A `TangentIntersection` child is the restriction, not yet its
    /// description: the must-carry rule
    /// ([`crate::must_carry_over_edge`]) meters its sagitta over the
    /// child's own extent, so a short child may owe a chart image, or a
    /// refusal, instead. `topo`'s `Body::split_edge` asks the rule of
    /// each child before certifying it.
    ///
    /// The children are *specs*, not certified carriers: the caller
    /// must run each through [`EdgeCurve::certify`] against its own
    /// endpoints (D4 ¶2 — the restriction arithmetic is verified, not
    /// trusted). Interiority of `t` is likewise the caller's trilean
    /// obligation; this function is total arithmetic.
    pub fn split_specs(&self, t: T) -> (EdgeCurveSpec<T>, EdgeCurveSpec<T>) {
        let (t0, t1) = (self.param_start, self.param_end);
        let span = t1 - t0;
        let a = (t - t0) / span;
        let child = |s0: T, s1: T, ta: T, tb: T| -> EdgeCurveSpec<T> {
            let description = match self.description {
                EdgeDescription::Intersection { pair, ref selector } => {
                    EdgeDescriptionSpec::Intersection {
                        pair,
                        selector: selector.repinned(&self.stored, ta, tb),
                    }
                }
                // TangentIntersection splits exactly as Intersection:
                // surfaces kept, witness re-minted at the child's own
                // mid-parameter (the witness contract, one order up).
                EdgeDescription::TangentIntersection { pair, .. } => {
                    EdgeDescriptionSpec::TangentIntersection {
                        pair,
                        witness: self.stored.mid_point(ta, tb),
                    }
                }
                EdgeDescription::Scaffold(mc) => EdgeDescriptionSpec::Scaffold(mc.restrict(s0, s1)),
                // The pair is the whole description: each child lies on
                // both surfaces as its parent did.
                EdgeDescription::OnPair { pair } => EdgeDescriptionSpec::OnPair {
                    pair,
                    declared: self.authority.declared().map(|mc| mc.restrict(s0, s1)),
                },
                // A chart image is a function of the CARRIER's own
                // parameter, and splitting an edge changes the
                // interval, not the carrier — so the child's image is
                // the parent's image, verbatim, up to the turn that a
                // projected one names (`EdgeCurveSpec::placed`).
                // Stating it exactly is what keeps the sub-arc's
                // description the restriction of its parent's rather
                // than a re-derivation that can land a few ulps away.
                EdgeDescription::Chart(ref c) => EdgeDescriptionSpec::Chart {
                    surface: c.surface,
                    image: Some(c.pcurve.clone()),
                    wrap: c.wrap,
                    declared: self.authority.declared().map(|mc| mc.restrict(s0, s1)),
                },
            };
            EdgeCurveSpec {
                description,
                carrier: self.stored.clone(),
                param_start: ta,
                param_end: tb,
            }
        };
        (child(T::zero(), a, t0, t), child(a, T::one(), t, t1))
    }
}

impl<T: Decide> EdgeCurveSpec<T> {
    /// **This spec with the images it states placed over its own interval**
    /// (C4), for a spec restated from a certified edge over another interval
    /// of its carrier.
    ///
    /// A shared row's image on each wall, and a chart image that is projected
    /// ([`crate::Pcurve::is_projected`]), are certified against the placement
    /// over the edge's own span. The image of the edge it was cut from is a
    /// whole turn off that wherever this span's middle lies past the chart's
    /// window, which is a lifted copy, and the certificate refuses it.
    ///
    /// **The stated image is replaced and not turned**: what comes back is
    /// derived from the carrier over this span ([`crate::Pcurve::placed_again`]),
    /// in the turn that [`Placement`](crate::pcurve_cache) decides for every
    /// stored row, and of the stated one only its kind and the singular ends
    /// it is read off are asked. So an image that misses its carrier
    /// certifies after this door, and the miss is not reported. A caller
    /// hands it only what a certified edge states: the split, the join and
    /// the re-anchored neighbours of a replaced face. A spec from elsewhere
    /// goes to the certificate as it is.
    ///
    /// Every other image comes back as it is: an iso row has no turn to
    /// choose, a chart image in closed form is read by its miss in space
    /// alone, and a net's is named again by the certificate
    /// ([`crate::placed_on_net`]). A wall that `surface` does not resolve
    /// leaves its image for the certificate to refuse.
    ///
    /// # Errors
    ///
    /// [`CertifyError::Row`] naming the wall whose chart gives the carrier
    /// no image over the interval, as its certificate would; for a chart
    /// image, the refusal of the derivation, as a derived image's; and
    /// [`CertifyError::PeriodicView`] where a loop has no view of the
    /// interval.
    pub fn placed<'s>(
        mut self,
        surface: impl Fn(SurfaceKey) -> Option<&'s Surface<T>>,
        band: Band,
    ) -> Result<Self, CertifyError>
    where
        T: 's,
    {
        let span = (self.param_start, self.param_end);
        // An image on a loop is drawn on the view its certificate reads.
        let place = |image: &Pcurve<T>, wall| {
            let view = reading_of(&self.carrier, span)?;
            let carrier = view.as_ref().unwrap_or(&self.carrier);
            // A plane's chart has no turn to choose, and how far a line stands
            // off it is its certificate's to read.
            Ok(match crate::pcurve_cache::line_on_plane(carrier, wall) {
                Some(foot) => Ok(foot),
                None => image.placed_again(carrier, span, wall, band),
            })
        };
        match &mut self.description {
            EdgeDescriptionSpec::Intersection { pair, selector } => {
                let refused = |key| CertifyError::Row {
                    surface: key,
                    refusal: RowRefusal::Image(None),
                };
                *selector = selector.try_map_images(
                    *pair,
                    |key, image| match surface(key) {
                        Some(wall) if image.is_placed() => {
                            place(image, wall)?.map_err(|e| Judged::of_image(key, e).refused)
                        }
                        _ => Ok(image.clone()),
                    },
                    |row| row,
                    || refused(pair.keys()[0]),
                )?;
            }
            EdgeDescriptionSpec::Chart {
                surface: key,
                image: Some(image),
                ..
            } if image.is_projected() => {
                if let Some(chart) = surface(*key) {
                    **image =
                        place(image, chart)?.map_err(|e| mint_refusal(e, chart, &self.carrier))?;
                }
            }
            EdgeDescriptionSpec::Chart { .. }
            | EdgeDescriptionSpec::TangentIntersection { .. }
            | EdgeDescriptionSpec::OnPair { .. }
            | EdgeDescriptionSpec::Scaffold(_) => {}
        }
        Ok(self)
    }
}

impl<T: Real> EdgeCurve<T> {
    /// This edge restated as the SPEC a construction would hand in —
    /// description ([`EdgeCurve::restated_description`]), carrier and
    /// interval, all verbatim. The door a consumer goes through to
    /// move an edge's DESCRIPTION without touching its geometry.
    #[must_use]
    pub fn restated_spec(&self) -> EdgeCurveSpec<T> {
        // Every field named: what a certifying door made of the spec (the
        // reading and turn check 2 decided, the certificate with the
        // locus check 6 derived) is left behind, and a field added to the edge
        // does not compile here until a spec carries it or leaves it.
        let Self {
            description,
            authority,
            stored,
            reading: _,
            param_start,
            param_end,
            turn: _,
            certificate: _,
        } = self;
        EdgeCurveSpec {
            description: restated_description(description, *authority),
            carrier: stored.clone(),
            param_start: *param_start,
            param_end: *param_end,
        }
    }

    /// This edge under `description`, its carrier and interval verbatim.
    #[must_use]
    pub fn restated_as(&self, description: EdgeDescriptionSpec<T>) -> EdgeCurveSpec<T> {
        EdgeCurveSpec {
            description,
            ..self.restated_spec()
        }
    }

    /// This edge re-homed in `surface`'s chart: an image the door
    /// derives from the carrier, carrier and interval verbatim, and the
    /// authority record as it was. A declared locus stays declared; a
    /// derived one is not given a declaration. The conventional
    /// restatement for an edge at rest whose description no longer
    /// names a chart it lies in.
    #[must_use]
    pub fn restated_in_chart(&self, surface: SurfaceKey) -> EdgeCurveSpec<T> {
        let chart = EdgeDescriptionSpec::chart(surface);
        self.restated_as(match self.authority.declared() {
            Some(mc) => chart.declared_by(mc),
            None => chart,
        })
    }

    /// This edge re-stated where `rest` says it rests
    /// ([`crate::RestLocus`]): [`EdgeCurve::restated_in_chart`] or
    /// [`EdgeCurve::restated_on_pair`], as the one home decided.
    #[must_use]
    pub fn restated_at(&self, rest: crate::RestLocus) -> EdgeCurveSpec<T> {
        match rest {
            crate::RestLocus::Chart(surface) => self.restated_in_chart(surface),
            crate::RestLocus::Pair(pair) => self.restated_on_pair(pair),
        }
    }

    /// This edge re-stated as the pair `pair` under-determines
    /// (`OnPair`): carrier and interval verbatim, and the authority
    /// record as it was. The conventional restatement for an edge at
    /// rest between two distinct surfaces whose description no longer
    /// names them.
    #[must_use]
    pub fn restated_on_pair(&self, pair: crate::SurfacePair) -> EdgeCurveSpec<T> {
        self.restated_as(EdgeDescriptionSpec::OnPair {
            pair,
            declared: self.authority.declared(),
        })
    }

    /// This edge's certified description stated back the way a
    /// CONSTRUCTION states one — the door every consumer that rebuilds
    /// a spec from a certified edge goes through (a transplant, a
    /// re-anchor, a re-certification at rest).
    ///
    /// Restated in its own chart, a chart image travels EXACTLY, a wrap
    /// edge's included: restating a description must re-meter the image
    /// the edge already carries, never derive a second one and meter
    /// that. A door that MOVES the chart states the image anew instead
    /// (`topo`'s face replacement shifts an image with its chart, and
    /// derives a wrap edge's against the moved one).
    #[must_use]
    pub fn restated_description(&self) -> EdgeDescriptionSpec<T> {
        restated_description(&self.description, self.authority)
    }
}

/// [`EdgeCurve::restated_description`] of a description and its
/// authority record.
fn restated_description<T: Real>(
    description: &EdgeDescription<T>,
    authority: EdgeAuthority<T>,
) -> EdgeDescriptionSpec<T> {
    let declared = authority.declared();
    match *description {
        EdgeDescription::Intersection { pair, ref selector } => EdgeDescriptionSpec::Intersection {
            pair,
            selector: selector.clone(),
        },
        EdgeDescription::TangentIntersection { pair, witness } => {
            EdgeDescriptionSpec::TangentIntersection { pair, witness }
        }
        EdgeDescription::OnPair { pair } => EdgeDescriptionSpec::OnPair { pair, declared },
        EdgeDescription::Chart(ref c) => EdgeDescriptionSpec::Chart {
            surface: c.surface,
            image: Some(c.pcurve.clone()),
            wrap: c.wrap,
            declared,
        },
        EdgeDescription::Scaffold(mc) => EdgeDescriptionSpec::Scaffold(mc),
    }
}

/// **An edge in a record map** ([`geom_core::scalar_map`]): its spec at
/// the target, as a construction states one
/// ([`EdgeCurve::restated_spec`]), which the target's own door mints and
/// certifies. Nothing an edge carries from its certifying door crosses:
/// the certificate, the turn and the reading check 2 made, and the locus
/// check 6 made, each named and left behind there, are earned again at
/// the target.
impl<T: Real> geom_core::scalar_map::MapScalar<T> for EdgeCurve<T> {
    type At<U: Real> = EdgeCurveSpec<U>;
    fn walked<W: geom_core::lift::Walk<T>>(&self, lift: &W) -> EdgeCurveSpec<W::To> {
        geom_core::scalar_map::MapScalar::walked(&self.restated_spec(), lift)
    }
}

#[cfg(any(test, feature = "test-support"))]
impl<T: geom_core::CertifiedEnclosure> EdgeCurve<T> {
    /// **Which of this edge's stored fields differ from `other`'s**,
    /// every field named, the three `Debug` leaves out included (the
    /// reading, and the certificate's locus and contact): each scalar by its `Debug`
    /// ([`geom_core::scalar_map::stored_numbers`]), the turn and the
    /// certificate by theirs, and the locus and the contact by their
    /// supports' stored numbers. Empty where the two store the same numbers.
    #[must_use]
    pub fn stored_differences<U: geom_core::CertifiedEnclosure>(
        &self,
        other: &EdgeCurve<U>,
    ) -> Vec<&'static str> {
        use geom_core::scalar_map::stored_numbers as n;
        let Self {
            description,
            authority,
            stored,
            reading,
            param_start,
            param_end,
            turn,
            certificate,
        } = self;
        let mut out = Vec::new();
        let mut differ = |name, same: bool| {
            if !same {
                out.push(name);
            }
        };
        differ(
            "description",
            description.stored_numbers() == other.description.stored_numbers()
                && format!("{description:?}") == format!("{:?}", other.description),
        );
        differ(
            "authority",
            n(authority) == n(&other.authority)
                && format!("{authority:?}") == format!("{:?}", other.authority),
        );
        differ("carrier", n(stored) == n(&other.stored));
        differ("reading", n(reading) == n(&other.reading));
        differ(
            "params",
            n(&(*param_start, *param_end)) == n(&(other.param_start, other.param_end)),
        );
        differ("turn", format!("{turn:?}") == format!("{:?}", other.turn));
        differ(
            "certificate",
            format!("{certificate:?}") == format!("{:?}", other.certificate),
        );
        differ(
            "locus",
            match (
                T::held(certificate).locus(),
                U::held(&other.certificate).locus(),
            ) {
                (None, None) => true,
                (Some(a), Some(b)) => a.stored_numbers_equal(b),
                _ => false,
            },
        );
        differ(
            "contact",
            match (
                &T::held(certificate).contact,
                &U::held(&other.certificate).contact,
            ) {
                (None, None) => true,
                (Some(a), Some(b)) => a.stored_numbers_equal(b),
                _ => false,
            },
        );
        out
    }
}

/// The certification schedule's parameter at sample `i` — the
/// [`CERT_SAMPLES`]-point [`schedule_param`].
///
/// Public because the contact vocabulary's tangency verification runs
/// the SAME schedule over a locus that is not an edge yet
/// (`topo::contact_verify`): two samplers over one schedule
/// is the twin this export exists to prevent.
pub fn sample_param<T: Real>(t0: T, t1: T, i: u32) -> T {
    schedule_param(t0, t1, i, CERT_SAMPLES)
}

/// Station `i` of a uniform `samples`-point schedule over a carrier's
/// held domain `held`, whose value channel is `domain`: the ends are
/// the held ends themselves (the carrier's own data), and every other
/// station is the `f64` [`schedule_param`] over `domain`, a point the
/// schedule chose, entered as the constant it is. Bit for bit
/// [`schedule_param`] at `f64` when `domain` is `held`'s value, in its
/// order; at an enclosure scalar an interior station stays a point
/// rather than widening by the station's own arithmetic, which a check
/// at a chosen point has no use for.
///
/// A read at a held station is never wider than the same read at the
/// computed one: the point lies in the computed station's enclosure, so
/// by inclusion isotonicity its read's enclosure lies in that read's,
/// and a decision can only move out of the band, never across it.
pub(crate) fn held_station<T: Real>(domain: (f64, f64), held: (T, T), i: u32, samples: u32) -> T {
    station_between([held.0, held.1], i, samples, || {
        chosen_station(domain, i, samples)
    })
}

/// Station `i` of a uniform `samples`-point schedule: the span's own
/// `ends` at the ends, and `between` at every other.
pub(crate) fn station_between<S>(
    [start, end]: [S; 2],
    i: u32,
    samples: u32,
    between: impl FnOnce() -> S,
) -> S {
    match schedule_fraction(i, samples).get() {
        0.0 => start,
        1.0 => end,
        _ => between(),
    }
}

/// [`held_station`]'s interior station: the point the schedule chose.
pub(crate) fn chosen_station<T: Real>(domain: (f64, f64), i: u32, samples: u32) -> T {
    // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a place:
    //   chosen_station: an interior station of a fixed sample schedule, a point the schedule
    //   chose (the ends are the caller's own)
    T::from_f64(schedule_param(domain.0, domain.1, i, samples))
}

/// The share `i` of `samples − 1` of a uniform `samples`-point
/// schedule — an exact dyadic when `samples − 1` is a power of two, as
/// every fixed schedule in this crate's certificates is. The same
/// precondition as [`schedule_param`].
pub(crate) fn schedule_fraction(i: u32, samples: u32) -> geom_core::Share {
    geom_core::Share::of(i, samples - 1)
}

/// **The one uniform sample schedule** over a parameter interval: sample
/// `i` of `samples` (both ends included) over `[t₀, t₁]`.
///
/// The stations the interval itself names are ASSIGNED, not computed:
/// `t₀` at fraction 0, `t₁` at fraction 1, and at fraction ½ the
/// interval's middle, [`geom::mid_param`] — the one middle every
/// reader of an edge shares, so the middle sample is the parameter
/// [`Curve3::mid_point`] evaluates at and a certificate that samples
/// the carrier and checks its midpoint witness evaluates that point
/// once. A schedule read at held stations (a stated image's) is the
/// exception: at an enclosure scalar its middle is `mid_param` of the
/// `f64` ends, entered as a point, not the scalar's own middle. Every
/// other station is `t₀ + (t₁ − t₀)·(i/(samples − 1))` in that
/// association order (D9). `t₀ + (t₁ − t₀)·1` is not `t₁` in
/// `f64` in general, and an image re-expressed on `[t₀, t₁]` exactly
/// has its last knot at `t₁` itself, so a last sample computed rather
/// than assigned sits an ulp outside it.
///
/// Every fixed sample schedule over a carrier's parameter interval
/// reads this: the certification schedule ([`sample_param`], and
/// through it the SSI certificate's limb 1, tier 3, the contact
/// verifier, the importer's plane and arc-rim checks and the blend
/// battery), the schedule the plane × NURBS lanes read a chart image's
/// transversality at, and the ellipse-on-cylinder pcurve fit. A tessellation's chords and a quadrature's pieces partition an
/// interval rather than sample it, and assign their ends themselves.
///
/// # Panics
///
/// When `samples < 2` or `i ≥ samples`: a schedule names both of its
/// ends, and every caller passes a fixed count.
pub fn schedule_param<T: Real>(t0: T, t1: T, i: u32, samples: u32) -> T {
    assert!(
        samples >= 2 && i < samples,
        "schedule_param: sample {i} of a {samples}-point schedule"
    );
    match schedule_fraction(i, samples).get() {
        0.0 => t0,
        0.5 => geom::mid_param(t0, t1),
        1.0 => t1,
        _ => T::station(t0, t1, i, samples - 1),
    }
}

/// An edge about to be described as the transverse `Intersection` of
/// its two faces' surfaces, read once: the `witness` the dihedral
/// classifies at, and the carrier and interval the description is
/// certified against if the class is transverse.
///
/// A curved certified carrier ([`Curve3::is_curved`]) is kept with its
/// interval — only the description changes — and is read at its
/// [`EdgeCurve::mid_point`], and so is a line that something is stated
/// over ([`IntersectionDraft::keeping`]). Anything else (another line, or no
/// certified carrier yet) becomes the chord `p0 → p1`
/// ([`EdgeCurveSpec::line_between`]), whose midpoint is on it. A row of
/// both walls is stated over the edge's own certified interval, straight
/// or curved ([`IntersectionDraft::shared_row`]).
#[derive(Clone, Debug)]
pub struct IntersectionDraft<T: Real> {
    /// The point the dihedral classifies at and the description pins.
    pub witness: Point3<T>,
    carrier: Curve3<T>,
    param_start: T,
    param_end: T,
    kept: bool,
    /// The interval of the edge's certified curve, where it has one.
    own: Option<(T, T)>,
}

/// **A straight edge read through its two vertices** ([`line_through`]).
#[derive(Clone, Copy, Debug)]
pub struct StraightEdge<T: Real> {
    /// The line, from the first vertex.
    pub line: geom::Line<T>,
    /// The vertices' separation along it: the second vertex's parameter.
    pub length: T,
}

/// **A straight edge's line through its two vertices**: their chord, whose
/// direction an enclosure also reads off `dir`, one that the edge is known to
/// run along without them (its two planes', up to sign).
///
/// **It helps where the box runs along the edge**: a vertex that slides on it
/// makes `b − a` wide and leaves `(b − a) × dir` narrow, and every member's
/// chord runs one way. Where a vertex moves across the edge its members'
/// chords do turn, and the reading is as wide as they are. The line is as tight
/// as the tighter of the two. At a point scalar it is the chord, and `dir` is
/// not read.
///
/// **Nothing rests on `dir` being the edge's own direction.** Two unit
/// vectors `c` and `d` no more than a right angle apart have
/// `|c − d| ≤ √2·|c × d|`, so the chord's direction lies within twice
/// `|(b − a) × d|/|b − a|` of `d`, whatever `d` is. A direction that misses
/// the second vertex widens its own reading by the miss, and none is chosen
/// over the other: both are enclosures of the chord's
/// ([`Real::meet_readings`]). `d` is `dir` turned toward the chord, and a
/// box over which that turn is open holds both ways, which narrows nothing.
///
/// The chord is the first reading, so a symbolic scalar keeps its
/// expression. The distance of a point of the chord from it cancels there,
/// and the planes' cross product over its own length does not.
pub fn line_through<T: Real>(
    dir: Option<geom_core::UnitVec3<T>>,
    (a, b): (Point3<T>, Point3<T>),
) -> StraightEdge<T> {
    let (mut line, length) = geom::Line::chord(a, b);
    if let Some(dir) = dir {
        line.dir = held_near(line.dir, dir, (b - a, length));
    }
    StraightEdge { line, length }
}

/// `chord`, the direction of `across` over its `length`, each component read
/// off `dir` as well ([`line_through`]).
fn held_near<T: Real>(
    chord: geom_core::UnitVec3<T>,
    dir: geom_core::UnitVec3<T>,
    (across, length): (geom_core::Vec3<T>, T),
) -> geom_core::UnitVec3<T> {
    let c = chord.get();
    let near = core::cell::OnceCell::new();
    chord.also_read(|of| {
        let (d, off) = *near.get_or_init(|| {
            let d = dir.turned_toward(across).get();
            (d, across.cross(d).norm() / length * T::from_f64(2.0))
        });
        let held = of(d) + (of(c) - of(d)).max(T::zero() - off).min(off);
        // A direction that nothing bounds says nothing of the chord.
        if held.is_bounded() { held } else { of(c) }
    })
}

impl<T: SpanLocate> IntersectionDraft<T> {
    /// The draft on the edge's own carrier and interval, a line's too:
    /// for an edge whose image on a chart is stored over them.
    pub fn keeping(edge: &EdgeCurve<T>) -> Self {
        let (t0, t1) = edge.params();
        Self {
            witness: edge.mid_point(),
            carrier: edge.carrier().clone(),
            param_start: t0,
            param_end: t1,
            kept: true,
            own: Some((t0, t1)),
        }
    }

    /// Reads the edge from its certified curve, if it has one, and the
    /// points of `start(he_plus)` and `end(he_plus)`.
    pub fn of(existing: Option<&EdgeCurve<T>>, p0: Point3<T>, p1: Point3<T>) -> Self {
        let own = existing.map(EdgeCurve::params);
        match existing.filter(|c| c.carrier().is_curved()) {
            Some(c) => Self::keeping(c),
            None => {
                let chord = EdgeCurveSpec::line_between(p0, p1);
                Self {
                    witness: p0.mid(p1),
                    carrier: chord.carrier.curve().clone(),
                    param_start: chord.param_start,
                    param_end: chord.param_end,
                    kept: false,
                    own,
                }
            }
        }
    }
}

impl<T: Real> IntersectionDraft<T> {
    /// The carrier the description would be certified against, and its
    /// interval: the edge whose faces' extent levers the dihedral.
    pub fn span(&self) -> (&Curve3<T>, (T, T)) {
        (&self.carrier, (self.param_start, self.param_end))
    }

    /// The `Intersection` of `pair` at this draft's witness: the
    /// description alone where the draft kept the edge's own carrier and
    /// interval, the whole chord spec where it drew one.
    pub fn into_intersection(self, pair: SurfacePair) -> DraftedIntersection<T> {
        let description = EdgeDescriptionSpec::Intersection {
            pair,
            selector: CurveSelector::Witness(self.witness),
        };
        if self.kept {
            DraftedIntersection::Kept(description)
        } else {
            DraftedIntersection::Chord(EdgeCurveSpec {
                description,
                carrier: StatedCurve::new(self.carrier),
                param_start: self.param_start,
                param_end: self.param_end,
            })
        }
    }
}

impl<T: Decide> IntersectionDraft<T> {
    /// **D2's question of a seam between two walls: is its curve known in
    /// advance?** `Some` where it is a row of each wall's chart: `walls`
    /// are the seam's two surfaces, each with the edge's image on it, both
    /// spline or both analytic, and each image a row of its wall's chart
    /// ([`pair_rows`]): on a spline wall an iso row along a domain side of
    /// its chart, on an analytic wall any row of its chart. `None`
    /// otherwise, and for an edge with no certified curve.
    ///
    /// Asked of the geometry alone, and never of the carrier's shape: the
    /// images are what the walls' charts state for the edge's own certified
    /// carrier over its own interval, whoever built the edge, so the row is
    /// stated over those ([`DraftedIntersection::Kept`]) and not over a
    /// chord the draft drew. The answer is a pick (DL5.3): the shared row's
    /// own certificate, which certifies each wall's image over that carrier
    /// and interval, checks it where the description is written, and its
    /// refusal is that edge's finding.
    ///
    /// A spline wall's row is read on a domain side only, which a rim
    /// between two walls grafted at a shared section needs. D2's
    /// structural selector covers any row or column known in advance; the
    /// domain-side restriction is this reader's scope, not the selector's
    /// definition.
    pub fn shared_row(
        &self,
        pair: SurfacePair,
        walls: [(SurfaceKey, &Surface<T>, crate::ChartImage<T>); 2],
        band: Band,
    ) -> Option<DraftedIntersection<T>> {
        let span = self.own?;
        let [(ka, wa, ia), (kb, wb, ib)] = walls;
        pair_rows([(wa, ia.pcurve()), (wb, ib.pcurve())], span, band)?;
        let row = crate::description::SharedRow::new(
            pair,
            (ka, ia.into_pcurve()),
            (kb, ib.into_pcurve()),
        )?;
        Some(DraftedIntersection::Kept(
            EdgeDescriptionSpec::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::SharedRow(row)),
            },
        ))
    }
}

/// **A shared row's per-wall pick**: `image` is a row of `wall`'s chart
/// (`description::wall_row`, the one admission rule), and on an analytic
/// wall one whose channels read as a row over `span`
/// (`description::harmonic_row`). The kind of row it is, where it is one.
/// A pick: nothing here certifies the image.
fn wall_row_of<T: Decide>(
    wall: &Surface<T>,
    image: &Pcurve<T>,
    span: (T, T),
    band: Band,
) -> Option<crate::description::WallRow> {
    let row = crate::description::wall_row(wall, image).ok()?;
    if row == crate::description::WallRow::Analytic
        && !matches!(
            crate::description::harmonic_row(wall, image, span, band),
            Ok(Some(_))
        )
    {
        return None;
    }
    Some(row)
}

/// **A shared row's pick, both walls**: both are spline walls or both
/// analytic ones, and each image is a row of its wall's chart
/// ([`wall_row_of`]). The rows' kinds, where they are.
pub(crate) fn pair_rows<T: Decide>(
    [(wa, ia), (wb, ib)]: [(&Surface<T>, &Pcurve<T>); 2],
    span: (T, T),
    band: Band,
) -> Option<[crate::description::WallRow; 2]> {
    if wa.spline_chart().is_some() != wb.spline_chart().is_some() {
        return None;
    }
    Some([
        wall_row_of(wa, ia, span, band)?,
        wall_row_of(wb, ib, span, band)?,
    ])
}

/// **Whether `image` is an iso row on a domain side of `wall`'s spline
/// chart**: the shared row's pick on a spline wall. The boolean's
/// interior-loop guard reads a rim two spline faces share by it, and so
/// does the side image's pick; [`certify_side_row`] then checks it.
pub fn is_side_row<T: Real>(wall: &Surface<T>, image: &Pcurve<T>) -> bool {
    crate::description::wall_row(wall, image) == Ok(crate::description::WallRow::Spline)
}

/// **The side of `wall`'s chart that `image` runs along**, where it is a
/// row on one ([`is_side_row`]).
pub fn side_row<T: Real>(wall: &Surface<T>, image: &Pcurve<T>) -> Option<crate::ssi::ChartSide> {
    crate::description::domain_side(wall.spline_chart()?, image)
}

/// A curve over its span with its image on a chart
/// ([`chart_side_curve`]).
pub type SideCurve<T> = (Curve3<T>, (T, T), Pcurve<T>);

/// **The whole of `wall`'s chart side `side`**: the wall's own curve along
/// it, a row of the net, over its domain, with the image of that curve on
/// the chart, which is the side's own line. `None` where `wall` is no
/// spline chart, or the row does not build.
pub fn chart_side_curve<T: SpanLocate>(
    wall: &Surface<T>,
    side: crate::ssi::ChartSide,
) -> Option<SideCurve<T>> {
    use crate::ssi::{ChartAxis, ChartEnd};
    let chart = wall.spline_chart()?;
    let high = side.end == ChartEnd::High;
    let at = |(lo, hi): (T, T)| if high { hi } else { lo };
    let (u, v) = (
        chart.knot_values_u().domain(),
        chart.knot_values_v().domain(),
    );
    let (row, span, image) = match side.fixed {
        ChartAxis::U => (
            crate::nurbs_iso::boundary_iso_u(chart, high),
            v,
            Pcurve::iso_column(at(u), v, v),
        ),
        ChartAxis::V => (
            crate::nurbs_iso::boundary_iso_v(chart, high),
            u,
            Pcurve::iso_row(at(v), u, u),
        ),
    };
    let row = Curve3::Nurbs(std::sync::Arc::new(row.ok()?));
    Some((row, span, image))
}

/// **A picked side row's check**: `image` certified on `wall` as the
/// image of `carrier` over `span` ([`crate::PcurveCache::certify`]).
///
/// A [`ChartImage::Certified`](crate::ChartImage::Certified) image whose
/// certificate is over exactly `span` (the same scalars,
/// [`geom_core::bit_identity::eq_bits`]) is one its derivation already
/// certified on this wall over this carrier at this band, and is not
/// certified again. Over any other interval it is certified here like an
/// uncertified image: a certificate minted for another span does not
/// pass by agreeing with the image alone. The identity only chooses
/// between the two sound paths; a false "no" costs the certify.
///
/// # Errors
///
/// The certificate's refusal: a finding about the picked row (DL5.3).
pub fn certify_side_row<T: Decide>(
    wall: &Surface<T>,
    image: &crate::ChartImage<T>,
    (carrier, (t0, t1)): (&Curve3<T>, (T, T)),
    band: Band,
) -> Result<crate::PcurveCache<T>, crate::PcurveCertifyError> {
    match image {
        crate::ChartImage::Certified(cache) if same_span(cache.params(), (t0, t1)) => {
            Ok(cache.clone())
        }
        other => crate::pcurve_cache::PcurveCache::certify(
            other.pcurve().clone(),
            t0,
            t1,
            carrier,
            wall,
            band,
        ),
    }
}

/// Whether two carrier intervals are the same scalars, end for end
/// ([`geom_core::bit_identity::eq_bits`]): an identity that picks the
/// certificate over a certify, never a geometric verdict.
fn same_span<T: Decide>((a0, a1): (T, T), (b0, b1): (T, T)) -> bool {
    use geom_core::bit_identity::eq_bits;
    eq_bits(&a0, &b0) == Some(true) && eq_bits(&a1, &b1) == Some(true)
}

/// An [`IntersectionDraft`]'s `Intersection`, by whose carrier it is
/// stated over.
#[derive(Clone, Debug)]
pub enum DraftedIntersection<T: Real> {
    /// The edge's own certified carrier and interval, kept: only the
    /// description, which restates them.
    Kept(EdgeDescriptionSpec<T>),
    /// The chord drawn between the edge's ends: a spec of its own.
    Chord(EdgeCurveSpec<T>),
}

/// Folds a residual into the running max and classifies it: must be
/// coincident with zero (|r| ≤ ε). Positive/Negative beyond the band ⇒
/// [`CertifyError::ResidualExceeded`]; in-band or poisoned ⇒
/// [`CertifyError::Escalated`].
/// The declaration's meter at sample `i`: the carrier at `p` against the
/// mapped source at the sample's schedule fraction
/// (`CertifyRead::MappedSource`, [`CertCheck::MappedSource`]), where
/// a declaration is carried.
fn mapped_source<T: Decide>(
    declared: Option<&crate::mapped::MappedCurve<T>>,
    i: u32,
    p: Point3<T>,
    band: Band,
    max_residual: &mut T,
) -> Result<(), CertifyError> {
    let Some(mc) = declared else {
        return Ok(());
    };
    check_residual(
        CertifyRead::MappedSource,
        CertCheck::MappedSource,
        i,
        Margin::of(p.distance(mc.at_station(i, CERT_SAMPLES - 1))),
        band,
        max_residual,
    )
}

/// **The pin of one end**, [`check_residual`]'s read with the residual
/// held ([`Recorded`](crate::Recorded)): the carrier's distance from the
/// vertex at that end, with how its zero was decided.
fn end_residual<N: geom_core::decision::Names, T: geom_core::Certifies>(
    name: N,
    check: CertCheck,
    sample: u32,
    residual: T,
    band: Band,
    max_residual: &mut T,
) -> Result<crate::Recorded<T>, CertifyError> {
    *max_residual = max_residual.max(residual.abs());
    let sought = geom_core::k_stats::decide_keeping_proof(name, Margin::of(residual), band)
        .map_err(|open| residual_open(check, sample, N::erase(open)))?;
    residual_zero(check, sample, sought.decided())?;
    Ok(crate::Recorded::of(residual, sought))
}

fn check_residual<N: geom_core::decision::Names, T: Decide>(
    name: N,
    check: CertCheck,
    sample: u32,
    residual: Margin<T>,
    band: Band,
    max_residual: &mut T,
) -> Result<(), CertifyError> {
    *max_residual = max_residual.max(residual.value().abs());
    decide_residual(name, check, sample, residual, band)
}

/// [`check_residual`]'s decision, the value folded into no record: the
/// touch's enclosure between samples, an analytic limb's reading, which
/// [`Certificate::max_residual`] does not hold.
fn decide_residual<N: geom_core::decision::Names, T: Decide>(
    name: N,
    check: CertCheck,
    sample: u32,
    residual: Margin<T>,
    band: Band,
) -> Result<(), CertifyError> {
    residual_verdict(
        check,
        sample,
        decide_reported(name, residual, band).map_err(N::erase),
    )
}

/// [`decide_residual`]'s verdict on a residual already decided: `Zero`
/// passes, a sign is the residual exceeded, and an undecided one escalates.
fn residual_verdict(
    check: CertCheck,
    sample: u32,
    read: Result<Decided, geom_core::Indeterminate>,
) -> Result<(), CertifyError> {
    let decided = read.map_err(|open| residual_open(check, sample, open))?;
    residual_zero(check, sample, decided)
}

/// [`residual_verdict`] of a decided residual.
fn residual_zero(check: CertCheck, sample: u32, decided: Decided) -> Result<(), CertifyError> {
    match decided {
        Decided {
            sign: Sign::Zero, ..
        } => Ok(()),
        Decided { margin, .. } => Err(CertifyError::ResidualExceeded {
            check: crate::pcurve_cache::general(check),
            sample,
            margin,
        }),
    }
}

/// A residual left undecided on `cause`.
fn residual_open(check: CertCheck, sample: u32, cause: geom_core::Indeterminate) -> CertifyError {
    CertifyError::Escalated {
        check: crate::pcurve_cache::general(check),
        sample,
        cause,
    }
}

/// **σ, the orientation of the shared normal** at a tangent sample: the
/// two implicit gradients' alignment ([`crate::gradient_alignment`]),
/// which must be `Same` or `Reversed`; a perpendicular pair is refused as
/// the nonzero gate refuses a zero. At a tangency the normals are parallel,
/// so the cosine is `±1`, as far from zero as it can be; it is metered
/// over the edge's extent, the ordinary angular door, so a surface
/// curving on a scale near ε (whose folded arm puts every angle in
/// band) still has an orientation to read the gap along.
///
/// No definite sign means no shared normal to read the separation
/// along. A definite parallelism defect at the folded arm is then the
/// cause, named as itself (the second-order arm's renaming, below);
/// otherwise the orientation's own refusal escalates under
/// [`CertCheck::TangentGap`]. Both readings run detached, so the log
/// carries only the escalation the error carries; the naming reading
/// never refuses, it only names.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the carriers' gradients orient the pairing's two sides; the run is spliced where it orients them, and a reading it left undecided stands aside for the one that does"
)]
fn gap_orientation<T: Decide>(
    surf1: &Surface<T>,
    surf2: &Surface<T>,
    p: Point3<T>,
    extent: geom_core::Lever<T>,
    sample: u32,
    band: Band,
) -> Result<(geom_core::NonzeroSign, Decided), CertifyError> {
    // The carriers' own gradients, so the pairing's two sides are σ's:
    // one way `+1`, opposite ways `−1`, and no side refused.
    let (oriented, orientation) = geom_core::k_stats::detached(|| {
        let reading = crate::dihedral::gradient_alignment(
            CertifyRead::TangentGapOrientation,
            surf1,
            surf2,
            p,
            [crate::FaceSense::ALONG; 2],
            extent,
            band,
        )
        .map_err(|why| why.erased(Escalation::erased))?;
        reading
            .pairing()
            .map_err(Escalation::erased)
            .map(|pairing| {
                let sign = match pairing {
                    crate::MaterialPairing::Aligned => geom_core::NonzeroSign::Positive,
                    crate::MaterialPairing::Opposed => geom_core::NonzeroSign::Negative,
                };
                (sign, reading.decided())
            })
    });
    let cause = match oriented {
        Ok(read) => {
            geom_core::k_stats::splice(orientation);
            return Ok(read);
        }
        Err(cause) => cause,
    };
    let (g1, g2) = (
        crate::implicit::implicit_gradient(surf1, p),
        crate::implicit::implicit_gradient(surf2, p),
    );
    let arm = crate::folded_lever(surf1, surf2, p, extent);
    let parallel = crate::tangent::folded_parallelism(crate::tangent::normal_sine(g1, g2), arm);
    if let Some(margin) = named_by_parallelism(parallel, band) {
        geom_core::k_stats::splice_superseded(orientation);
        return Err(CertifyError::ResidualExceeded {
            check: CertCheck::TangentParallel,
            sample,
            margin,
        });
    }
    geom_core::k_stats::splice(orientation);
    Err(CertifyError::Escalated {
        check: CertCheck::TangentGap,
        sample,
        cause,
    })
}

/// **A refusal already made, named by a definite parallelism defect**
/// (`parallel`, under `CertifyRead::TangentNormalParallel`): the margin where
/// the defect is definite, `None` otherwise. The reading never refuses,
/// it only names, so it runs detached and its log is spliced as
/// superseded whatever it reads; the caller supersedes the refusal it
/// names where it names one.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a renaming read off the parallelism only names a margin the check already read; its run is superseded, never the outcome's cause"
)]
fn named_by_parallelism<T: Decide>(parallel: Margin<T>, band: Band) -> Option<MarginDiag> {
    // This verdict is the answer's only record: a splice that dropped
    // it would let two runs answer differently unseen.
    geom_core::k_stats::sealed(|| {
        match decide_reported(CertifyRead::TangentNormalParallel, parallel, band) {
            Ok(Decided {
                sign: Sign::Positive | Sign::Negative,
                margin,
                ..
            }) => Some(margin),
            Ok(_) | Err(_) => None,
        }
    })
    .superseded()
}

/// The plane × NURBS lane's refusal in this module's vocabulary: a
/// per-sample transversality refusal or escalation keeps its sample, and a limb's
/// escalation or the poisoned aggregate, which no schedule point
/// carries, names none ([`NOT_A_SAMPLE`]). The per-sample refusal keeps
/// its sample and the length that levered its angle.
fn from_plane_nurbs(e: crate::edge_nurbs::PlaneNurbsRefusal) -> CertifyError {
    use crate::edge_nurbs::PlaneNurbsRefusal as P;
    match e {
        P::NotTransverse {
            sample,
            lever,
            verdict,
        } => CertifyError::NotTransverse {
            sample,
            lever: Some(lever),
            verdict,
        },
        P::TransversalityEscalated { sample, cause } => CertifyError::Escalated {
            check: CertCheck::Transversality,
            sample,
            cause,
        },
        P::Escalated { limb, cause } => CertifyError::Escalated {
            check: crate::pcurve_cache::general(limb.check()),
            sample: NOT_A_SAMPLE,
            cause,
        },
        P::ReportedTransversalityPoisoned(cause) => CertifyError::Escalated {
            check: CertCheck::PlaneNurbsReportedTransversality,
            sample: NOT_A_SAMPLE,
            cause,
        },
        other => CertifyError::PlaneNurbs(other),
    }
}

/// **A refusal of an edge, with what it shows.** An edge that refuses is
/// judged by every wall of its pair, and ends on the strongest thing any of
/// them shows ([`Shows`]), whichever wall was read first:
///
/// 1. the carrier is off a wall, read ([`CertifyError::Incidence`]) or
///    measured by the lane;
/// 2. another definite refusal, in the lane's own words;
/// 3. the carrier is in the band of a wall, in the read's lever;
/// 4. the lane's own refusal, which proves nothing either way.
///
/// Between two that show as much, the first stands.
struct Judged {
    refused: CertifyError,
    shows: Shows,
}

impl Judged {
    /// A spline lane's refusal.
    fn of_lane(refused: crate::edge_nurbs::PlaneNurbsRefusal) -> Self {
        Self {
            shows: refused.shows(),
            refused: from_plane_nurbs(refused),
        }
    }

    /// An incidence read's refusal.
    fn of_read(read: crate::IncidenceRefusal) -> Self {
        let shows = match read.read() {
            crate::IncidenceRead::Off(_) => Shows::Off,
            _ if read.shown_in_band() => Shows::InBand,
            _ => Shows::Unproved,
        };
        Self {
            refused: CertifyError::Incidence(read),
            shows,
        }
    }

    /// The refusal of the row image a shared row states on `surface`.
    fn of_image(surface: SurfaceKey, refused: PcurveCertifyError) -> Self {
        let (refusal, shows) = match refused {
            PcurveCertifyError::Incidence(read) => return Self::of_read(read),
            PcurveCertifyError::Escalated { check, cause, .. } => {
                (RowRefusal::ImageEscalated { check, cause }, Shows::Unproved)
            }
            refused => {
                let check = refused.refused_check();
                (RowRefusal::Image(check), Shows::of_image(check))
            }
        };
        Self {
            refused: CertifyError::Row { surface, refusal },
            shows,
        }
    }

    /// The stronger of the two, `self` where they show as much.
    fn or(self, other: Self) -> Self {
        if other.shows > self.shows {
            other
        } else {
            self
        }
    }
}

/// **What a spline lane refused `carrier` with over `span`, judged by the
/// carrier's incidence on both of the pair's surfaces** (D3, [`Judged`]):
/// every spline lane's refusal of an edge, a shared row's aside, passes
/// through here.
///
/// A lane reads the carrier against a spline wall through an image of it,
/// by upper bounds, so most of its refusals do not say that the carrier is
/// off the wall where it is, and one surface's refusal says nothing of the
/// other. [`crate::read_edge_incidence`] reads the distance from below and
/// does say it. It is read only here, where a lane has refused: limbs 1 and
/// 2 bound the carrier within the band of both surfaces where they hold, so
/// a refusal of limb 3 reads nothing.
///
/// A lane that measured a miss itself keeps its words over the read of an
/// analytic partner, whose distance is the one it measured and quotes. A
/// spline wall's read comes before them, since the lane measured from a foot
/// it found on the wall and cannot say that no nearer one is there.
///
/// The span is the edge's: a lane proves over the whole of a net the edge
/// is a piece of, and a net off its wall past the edge's ends says nothing
/// of the edge.
///
/// [`crate::pcurve_cache`]'s `incidence_ended` is the chart-image doors'
/// counterpart on one wall. It ends a refused door on any read that refuses,
/// since a door does not know whether its image is the edge's datum or one
/// the kernel derived, so it has no definite refusal to rank before a read
/// in band.
fn spline_lane_refusal<T: Decide>(
    refused: crate::edge_nurbs::PlaneNurbsRefusal,
    pair: [&Surface<T>; 2],
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> CertifyError {
    let of_tube = refused.of_tube();
    let lane = Judged::of_lane(refused);
    if of_tube {
        return lane.refused;
    }
    let judge = |lane: Judged, wall: &Surface<T>| {
        let Err(PcurveCertifyError::Incidence(read)) =
            only_names(|| crate::read_edge_incidence(carrier, t0, t1, wall, band))
        else {
            return lane;
        };
        let read = Judged::of_read(read);
        if wall.spline_chart().is_some() && read.shows == Shows::Off {
            read
        } else {
            lane.or(read)
        }
    };
    pair.into_iter().fold(lane, judge).refused
}

/// **A reading taken only to name a refusal already made**: the edge is
/// refused whatever it reads, so its escalations are not what the node
/// rests on, and the node's record keeps none of them
/// ([`geom_core::k_stats::splice_superseded`]).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a reading that only names a refusal already made; its run is superseded, never the outcome's cause"
)]
fn only_names<R>(work: impl FnOnce() -> R) -> R {
    geom_core::k_stats::sealed(work).superseded()
}

/// **A wall's certificate of the row image a shared row states on it**, or
/// its refusal, judged ([`Judged`]).
///
/// On a spline wall the certificate's door ends an image it refuses by the
/// carrier's incidence read. A read that does not show the carrier off
/// leaves the image's own refusal to be judged beside it.
fn row_certificate<T: Decide>(
    (key, wall, image): &(SurfaceKey, Surface<T>, Pcurve<T>),
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Result<crate::pcurve_cache::PcurveCache<T>, Judged> {
    crate::pcurve_cache::PcurveCache::certify(image.clone(), t0, t1, carrier, wall, band).map_err(
        |e| {
            let ended = Judged::of_image(*key, e);
            if wall.spline_chart().is_none()
                || ended.shows == Shows::Off
                || !matches!(ended.refused, CertifyError::Incidence(_))
            {
                return ended;
            }
            match only_names(|| {
                crate::pcurve_cache::iso_image_refusal(image, (t0, t1), carrier, wall, band)
            }) {
                Some(image) => Judged::of_image(*key, image).or(ended),
                None => ended,
            }
        },
    )
}

/// Whether `carrier` is a line between two planes, whose images in them are
/// closed forms.
pub(crate) fn line_of_planes<T: Real>(carrier: &Curve3<T>, walls: [&Surface<T>; 2]) -> bool {
    matches!(carrier, Curve3::Line(_)) && Surface::are_planes(walls)
}

/// **Check 1 and the description's resolution**: whether the
/// carrier's class certifies under its description at all, and the
/// description's surfaces resolved, in key order. Construction, at any
/// deciding scalar.
fn resolve_spec<T: Decide>(
    spec: &EdgeCurveSpec<T>,
    surfaces: &impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
) -> Result<Resolved<T>, CertifyError> {
    // ---- Check 1: implementedness / description well-formedness. ----
    // A spline carrier certifies under every description that names a
    // surface, since each has a bound of the carrier over the whole
    // span: a pair's limb 2 against each operand, and a chart's image
    // against its carrier ([`ImageBound`]), stated or derived. A
    // description that names none (the scaffolding door's) states no
    // residual a spline could be bounded by, so it refuses.
    if matches!(*spec.carrier, Curve3::Nurbs(_))
        && !matches!(
            spec.description,
            EdgeDescriptionSpec::Intersection { .. }
                | EdgeDescriptionSpec::TangentIntersection { .. }
                | EdgeDescriptionSpec::OnPair { .. }
                | EdgeDescriptionSpec::Chart { .. }
        )
    {
        return Err(CertifyError::Unimplemented);
    }
    // `Approx` refuses here with `Nurbs`, and for the same reason: the
    // descriptions this resolver serves state their residual through
    // the IMPLICIT form, which a spline does not have. Admitting one
    // would meter poison. A plane × spline `Intersection`, fitted or
    // not, never reaches it: `plane_nurbs_pair` takes that pair first.
    let described = |key: SurfaceKey| -> Result<Surface<T>, CertifyError> {
        surfaces(key).map_err(|miss| CertifyError::missed(key, miss))
    };
    let resolve = |key: SurfaceKey| -> Result<Surface<T>, CertifyError> {
        let s = described(key)?;
        if !crate::edge_nurbs::is_analytic(&s) {
            return Err(CertifyError::Unimplemented);
        }
        Ok(s)
    };
    // The iso lane's resolver (M6-3): an `IsoCurve` description names
    // its surface as the CHART of the residual, so a DESCRIBED
    // `Surface::Nurbs` is exactly what it evaluates against — admitted
    // here and nowhere else.
    let resolve_iso = described;
    Ok(match spec.description {
        EdgeDescriptionSpec::Intersection {
            pair,
            selector: CurveSelector::Structural(Structural::SharedRow(ref row)),
        } => {
            let [k1, k2] = pair.keys();
            if k1 == k2 {
                return Err(CertifyError::IntersectionSameSurface { key: k1 });
            }
            // Each wall states its row on its own chart, by the one
            // admission rule (`description::wall_row`). The walls are both
            // spline or both analytic, read first so either key order
            // refuses alike.
            let (s1, s2) = (resolve_iso(k1)?, resolve_iso(k2)?);
            if s1.spline_chart().is_some() != s2.spline_chart().is_some() {
                return Err(CertifyError::Unimplemented);
            }
            let wall = |k: SurfaceKey, s: Surface<T>, image: &Pcurve<T>| {
                match crate::description::wall_row(&s, image) {
                    Ok(_) => Ok((k, s, image.clone())),
                    Err(crate::description::NotARow::OffSide) => Err(CertifyError::Row {
                        surface: k,
                        refusal: RowRefusal::OffSide,
                    }),
                    Err(crate::description::NotARow::Unadmitted) => {
                        Err(CertifyError::Unimplemented)
                    }
                }
            };
            let [ia, ib] = row.images();
            let walls = [wall(k1, s1, ia)?, wall(k2, s2, ib)?];
            if line_of_planes(&spec.carrier, walls.each_ref().map(|(_, s, _)| s)) {
                let [(_, s1, _), (_, s2, _)] = walls;
                Resolved::PlanesLine {
                    surfs: [(k1, s1), (k2, s2)],
                    line: PlanesLine::Stated,
                }
            } else {
                Resolved::SharedRow {
                    walls: Box::new(walls),
                }
            }
        }
        EdgeDescriptionSpec::Intersection {
            pair,
            selector: CurveSelector::Structural(Structural::BandRow(row)),
        } => {
            let [k1, k2] = pair.keys();
            if k1 == k2 {
                return Err(CertifyError::IntersectionSameSurface { key: k1 });
            }
            let band_key = row.band();
            let no_band = CertifyError::Row {
                surface: band_key,
                refusal: RowRefusal::NoBand,
            };
            let Some(across_key) = pair.other(band_key) else {
                return Err(no_band);
            };
            let (band, across) = (resolve_iso(band_key)?, resolve_iso(across_key)?);
            if band.blend().is_none() {
                return Err(no_band);
            }
            Resolved::BandRow {
                row,
                band,
                across_key,
                across,
            }
        }
        EdgeDescriptionSpec::Intersection {
            pair,
            selector: CurveSelector::Witness(witness),
        } => {
            let [k1, k2] = pair.keys();
            if k1 == k2 {
                return Err(CertifyError::IntersectionSameSurface { key: k1 });
            }
            // The spline lanes are tried FIRST, because they are the
            // readings under which a described `Nurbs` or a fitted
            // `Approx` operand certifies at all: `resolve` below refuses
            // one typed. A plane, or a sphere, cylinder, cone or torus, beside
            // one such chart is the residual × NURBS lane; two such
            // charts, the same lane's NURBS × NURBS limbs.
            if let Some((partner_key, partner, _, wall)) = residual_nurbs_pair(pair, surfaces) {
                Resolved::ResidualNurbs {
                    partner_key,
                    partner,
                    wall,
                    witness,
                }
            } else if let Some((a, b)) = nurbs_pair(pair, surfaces) {
                Resolved::PairNurbs { a, b, witness }
            } else {
                let surfs = [(k1, resolve(k1)?), (k2, resolve(k2)?)];
                if line_of_planes(&spec.carrier, surfs.each_ref().map(|(_, s)| s)) {
                    Resolved::PlanesLine {
                        surfs,
                        line: PlanesLine::Through(witness),
                    }
                } else if Surface::are_planes(surfs.each_ref().map(|(_, s)| s))
                    && matches!(*spec.carrier, Curve3::Nurbs(_) | Curve3::Periodic(_))
                {
                    // A conic misses one of two crossing planes, and its own
                    // checks say by how much.
                    return Err(CertifyError::PlanesCrossInALine {
                        carrier: spec.carrier.kind(),
                    });
                } else {
                    Resolved::Intersection { surfs, witness }
                }
            }
        }
        EdgeDescriptionSpec::TangentIntersection { pair, witness } => {
            // A same-surface "tangency" is a seam exactly as a
            // same-surface intersection is (D2's taxonomy).
            let [k1, k2] = pair.keys();
            if k1 == k2 {
                return Err(CertifyError::IntersectionSameSurface { key: k1 });
            }
            Resolved::Tangent {
                surfs: [(k1, resolve(k1)?), (k2, resolve(k2)?)],
                witness,
            }
        }
        EdgeDescriptionSpec::OnPair { pair, declared } => {
            // One surface on both sides is a chart's locus, not a pair's.
            let [k1, k2] = pair.keys();
            if k1 == k2 {
                return Err(CertifyError::IntersectionSameSurface { key: k1 });
            }
            // A plane and a spline chart meter incidence through the
            // plane × NURBS lane, tried first as `Intersection` tries
            // it: `resolve` refuses the spline side, which has no
            // implicit form. Two spline charts have no incidence lane
            // yet and refuse there.
            if let Some((_, plane, wall_key, wall)) = plane_nurbs_pair(pair, surfaces) {
                Resolved::OnPairNurbs {
                    plane,
                    wall_key,
                    wall,
                    declared,
                }
            } else {
                Resolved::OnPair {
                    surfs: [(k1, resolve(k1)?), (k2, resolve(k2)?)],
                    declared,
                }
            }
        }
        EdgeDescriptionSpec::Scaffold(mc) => Resolved::Scaffold(mc),
        // The chart arm resolves through the door its IMAGE needs. An
        // image the construction states is evaluated on the chart
        // itself, so a described spline chart is exactly what it needs
        // and is admitted here and nowhere else; a derived image comes from the analytic chart
        // machinery. A wrap edge names a chart that closes on itself,
        // which the plane never does.
        EdgeDescriptionSpec::Chart {
            surface,
            ref image,
            wrap,
            ref declared,
        } => {
            let s = if image.is_some() {
                resolve_iso(surface)?
            } else {
                resolve(surface)?
            };
            if wrap && matches!(s, Surface::Plane { .. }) {
                return Err(CertifyError::WrapOnNonPeriodic);
            }
            Resolved::Chart {
                surface: s,
                key: surface,
                image: image.clone(),
                wrap,
                declared: *declared,
            }
        }
    })
}

/// **Check 2**: the interval's span, decided forward, and where a
/// periodic carrier's extent stands against one period. Construction:
/// the turn is the minted edge's, read by every scalar's readers.
fn decide_turn<T: Decide>(
    spec: &EdgeCurveSpec<T>,
    band: Band,
) -> Result<Option<SpanTurn<T>>, CertifyError> {
    let (t0, t1) = (spec.param_start, spec.param_end);
    // ---- Check 2: interval span (forward direction; winding bound) —
    // see the check-sequence docs. Spans are metered as arc length so
    // they classify against the linear band like every other margin
    // (dimensional honesty). The forward claim is "definitely apart",
    // the inf side, at the CARRIER'S OWN parameter rate — a circle's
    // radius, an ellipse's smaller semi-axis, a spiric's minor radius,
    // a net's `speed_lower_bound` — the numbers `pcurve_cache::param_rate`
    // mints for the same kinds. The winding bound is the turn rule
    // (`geom_core::period`), whose `Whole` reads the sup side.
    let span = t1 - t0;
    // The span decision runs once, before the schedule: not a sample.
    let span_escalated = |cause: Indeterminate| CertifyError::Escalated {
        check: CertCheck::ParamSpan,
        sample: NOT_A_SAMPLE,
        cause,
    };
    let not_forward = |refused: NotForward<Escalation<IntervalSpan>>| match refused {
        NotForward::Undecided(cause) => span_escalated(cause.erased()),
        NotForward::Zero(zero) => CertifyError::IntervalNotForward {
            verdict: Refused::Zero(Classified {
                margin: zero.margin,
                band,
                predicate: zero.predicate,
            }),
        },
        NotForward::Reversed(margin) => CertifyError::IntervalNotForward {
            verdict: Refused::Negative { margin },
        },
    };
    let forward = |span: Margin<T>| -> Result<(), CertifyError> {
        let decided = decide_reported(IntervalSpan::Forward, span, band)
            .map_err(|e| span_escalated(e.erased()))?;
        match Refused::of(decided, band) {
            None => Ok(()),
            Some(verdict) => Err(CertifyError::IntervalNotForward { verdict }),
        }
    };
    // Zero (exactly a full period, the scaffolding/rim case) and Positive
    // (a partial arc) certify, and the certificate keeps which; Over is
    // the alias family. A turn the rule cannot settle escalates.
    let wound = |turn: Result<Turn, TurnUndecided<Escalation<IntervalSpan>>>| match turn {
        Ok(turn) => turn.within().ok_or(CertifyError::WindingExceeded),
        Err(undecided) => Err(CertifyError::Escalated {
            check: CertCheck::ParamWinding,
            sample: NOT_A_SAMPLE,
            cause: undecided.diag.erased(),
        }),
    };
    // A periodic carrier's span is forward at the carrier's speed floor
    // (`geom::carrier_speed::speed_floor`, the one spelling the conic
    // readers share): a circle's radius; an ellipse's smaller semi-axis
    // (|dP/dθ| ≥ min(a, b), so the span times it is a certified lower
    // bound on the child's arc length, in either stored order; neither
    // is stored negative, `geom::Ellipse::new`); a spiric's MINOR
    // radius (`|dP/dv| ≥ r`). The winding bound is the
    // 8kτ sample-alias argument about the parameter period, which all
    // three share.
    Ok(match (spec.carrier.period(), spec.carrier.curve()) {
        // A carrier with a period (`Curve3::period`).
        (Some(one_turn), periodic) => {
            let Some(floor) = geom::carrier_speed::speed_floor(periodic) else {
                unreachable!("check 2: `speed_floor` answers every periodic carrier")
            };
            // Forward at the floor, or, short of it, by the chord between
            // the span's end points with its sense at the sup speed: a
            // short span at an ellipse's fast vertex reads its arc at up
            // to `sup/inf` less at the floor, and the chord does not
            // (`Extent::forward_by_arc`).
            let sup = geom::carrier_speed::speed_sup(periodic);
            let chord = periodic.eval(t1) - periodic.eval(t0);
            let extent = Extent::forward_by_arc(
                (
                    IntervalSpan::Forward,
                    IntervalSpan::Chord,
                    IntervalSpan::Sense,
                ),
                t0,
                t1,
                (floor, sup),
                chord,
                band,
            )
            .map_err(not_forward)?;
            let turn = if let Curve3::Circle(..) = periodic {
                let rows = TurnRows::exact(WINDING_ROWS.turn());
                one_turn.turn(rows, extent, Exact::new(floor.get()), band)
            } else {
                // The ellipse and the spiric read the turn between the
                // inf and the sup over the turn's defect of this window.
                let rate = geom::carrier_speed::turn_defect_rate(periodic, t0, extent);
                one_turn.turn(WINDING_ROWS, extent, rate, band)
            };
            Some(SpanTurn {
                params: (t0, t1),
                extent,
                turn: wound(turn)?,
            })
        }
        // Rung-3 carriers (M5 PR 9): the span is metered through the
        // certified speed lower bound (`m/parameter`, the split-meter
        // substrate — C12.3). The meter is gated definitely-positive
        // FIRST (the collapsed-arm idiom): a zero/negative meter (a
        // carrier whose speed genuinely collapses) or poison (a
        // malformed net) cannot convert the span to metres, and no
        // forward verdict may be fabricated from it — refuse, never
        // guess. RATIONAL carriers used to land here unconditionally;
        // since M7 they have their own arm of the meter and state a
        // real bound (`speed_lower_bound`'s rational derivation).
        //
        // The gated quantity is a LENGTH, not the bare rate: the rate
        // is metres per parameter unit, so what must be definitely
        // positive is the metre extent it subtends over the carrier's
        // OWN knot domain — a lower bound on the net's arc length.
        // That comparand is reparametrization-invariant (a carrier
        // reparametrized `t → 2t` halves the rate and doubles the
        // domain), which the bare rate is not, and it is the quantity
        // ε classifies under D4. The two failure modes stay distinct:
        // a collapsed meter is `SpanMeterCollapsed` and an undecided one
        // escalates under `ParamSpanMeter`, while a backwards or zero
        // span is `IntervalNotForward` below.
        //
        // The domain needs no orientation check of its own: `KnotVector`
        // mints only `d0 < d1` (non-decreasing knots, end runs of exactly
        // `degree + 1`), and `d1 - d0` of two distinct finite `f64`s in
        // that order is positive, so the sign this gate refuses is the
        // meter's alone.
        (None, Curve3::Nurbs(n)) => {
            let meter = n.speed_lower_bound();
            let (d0, d1) = n.knot_values().domain();
            let net_length = Margin::metered(d1 - d0, meter);
            decide_positive(CertifyRead::NurbsSpanMeter, net_length, band).map_err(|cause| {
                let cause = cause.erased();
                match Refused::rejected(&cause) {
                    Some(verdict) => CertifyError::SpanMeterCollapsed { verdict },
                    None => CertifyError::Escalated {
                        check: CertCheck::ParamSpanMeter,
                        sample: NOT_A_SAMPLE,
                        cause,
                    },
                }
            })?;
            forward(Margin::metered(span, meter))?;
            None
        }
        // A carrier with no period that is no spline: a line. Which kinds
        // have a period is `Curve3::period`'s to say, so this arm restates
        // no kind list.
        //
        // A line's span is forward in parameter, which is metres: its
        // direction is a `UnitVec3`, so no line names one point at every
        // parameter (a zero vector has no direction to mint, and squares
        // to poison).
        (None, _) => {
            forward(Margin::of(span))?;
            None
        }
    })
}

/// **The canonical description** (U2/D4): a chart edge's image minted,
/// every other description restated. Construction, run after the
/// interval checks so no chart image is derived from an interval the
/// kernel has not accepted.
fn canonical_of<T: Decide>(
    spec: &EdgeCurveSpec<T>,
    resolved: &Resolved<T>,
    band: Band,
) -> Result<EdgeDescription<T>, CertifyError> {
    // ---- The chart image (U2/D4): the certified description. ----
    // A derived image is minted HERE, after the interval checks and
    // before the residual schedule, so a degenerate span still refuses
    // in its own order and no chart image is derived from an interval
    // the kernel has not yet accepted.
    Ok(match resolved {
        Resolved::Intersection { witness, .. }
        | Resolved::ResidualNurbs { witness, .. }
        | Resolved::PairNurbs { witness, .. } => {
            let EdgeDescriptionSpec::Intersection { pair, .. } = spec.description else {
                // Unreachable: exactly one spec arm resolves either
                // way. Typed rather than assumed (D4 ¶2).
                return Err(CertifyError::Unimplemented);
            };
            EdgeDescription::Intersection {
                pair,
                selector: CurveSelector::Witness(*witness),
            }
        }
        Resolved::PlanesLine {
            surfs: [(k1, s1), (k2, s2)],
            line: PlanesLine::Through(_),
        } => {
            let pair = SurfacePair::new(*k1, *k2);
            let image =
                |plane: &Surface<T>| crate::pcurve_cache::line_on_plane(&spec.carrier, plane);
            let row = image(s1)
                .zip(image(s2))
                .and_then(|(a, b)| crate::description::SharedRow::new(pair, (*k1, a), (*k2, b)))
                .ok_or(CertifyError::Unimplemented)?;
            EdgeDescription::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::SharedRow(row)),
            }
        }
        Resolved::SharedRow { .. }
        | Resolved::BandRow { .. }
        | Resolved::PlanesLine {
            line: PlanesLine::Stated,
            ..
        } => {
            let EdgeDescriptionSpec::Intersection { pair, ref selector } = spec.description else {
                return Err(CertifyError::Unimplemented);
            };
            EdgeDescription::Intersection {
                pair,
                selector: selector.clone(),
            }
        }
        Resolved::Tangent { witness, .. } => {
            let EdgeDescriptionSpec::TangentIntersection { pair, .. } = spec.description else {
                return Err(CertifyError::Unimplemented);
            };
            EdgeDescription::TangentIntersection {
                pair,
                witness: *witness,
            }
        }
        Resolved::Scaffold(mc) => EdgeDescription::Scaffold(*mc),
        Resolved::OnPair { .. } | Resolved::OnPairNurbs { .. } => {
            let EdgeDescriptionSpec::OnPair { pair, .. } = spec.description else {
                return Err(CertifyError::Unimplemented);
            };
            EdgeDescription::OnPair { pair }
        }
        Resolved::Chart {
            surface,
            key,
            image,
            wrap,
            declared: _,
        } => {
            let pcurve = match image.as_deref() {
                // D4, the stated half: a spline chart's image IS the
                // constructor's own iso data, exactly, and a
                // re-certification restates the image the edge already
                // carries. `v` is affine in the carrier parameter, so
                // the chart image is `P(t) = (u, v0 + slope·(t − t0))`
                // written on the carrier's own parameter — the form
                // every stored cache of this class already carries,
                // which is what makes description and cache the same
                // object.
                // Whether the carrier lies on the chart is read by the
                // door that holds this (`ImageBound`).
                // A fit is the lane's proposal, which no description
                // states (DL5.3): the door refuses it.
                #[cfg(any(test, feature = "test-support"))]
                Some(p @ crate::Pcurve::Fitted(_))
                    if crate::pcurve_cache::dependent_mutants::described_fit_admitted() =>
                {
                    p.clone()
                }
                Some(crate::Pcurve::Fitted(_)) => return Err(CertifyError::FitStated),
                Some(p) => p.clone(),
                // D4, the minted half: an analytic chart's image is
                // derived from the carrier through the one door that
                // derives chart images anywhere in this kernel.
                None => chart_pcurve_over(
                    &spec.carrier,
                    spec.param_start,
                    spec.param_end,
                    surface,
                    band,
                )
                .map_err(|e| mint_refusal(e, surface, &spec.carrier))?,
            };
            EdgeDescription::Chart(ChartCurve {
                surface: *key,
                pcurve: Box::new(pcurve),
                wrap: *wrap,
            })
        }
    })
}

/// **What bounds a chart image over the span**, decided once by
/// structure: an image that the description states, by the door its class
/// names ([`StatedDoor`], [`stated_bound`]); one that the certificate
/// derived from a spline carrier, by the carrier's own distance from the
/// chart ([`analytic_chart_bound`]); any other, by nothing past the
/// schedule's samples (a derived image of a line or a conic) or by no
/// image at all (every other description). On an analytic chart a stated
/// image's carrier is read before the image, after the pins.
enum ImageBound<'a, T: Real> {
    Stated {
        surface: &'a Surface<T>,
        door: StatedDoor<'a, T>,
    },
    /// The image is the carrier's projection on the chart, point by point,
    /// so its distance from the carrier is the carrier's from the chart:
    /// that bound over the span is the image's, and it has no other to
    /// meet. The samples still meter it, as they do every derived image.
    ///
    /// One bound, one read: at the escalate edge a miss can end in band
    /// ([`crate::IncidenceRead::Undecided`]) where a second measurement of
    /// the same distance would round past it. It refuses either way.
    Derived { surface: &'a Surface<T> },
    /// Nothing past the schedule's samples: a derived image of a line or a
    /// conic, or a description that has no image.
    Sampled,
}

impl<'a, T: Real> ImageBound<'a, T> {
    fn of(resolved: &'a Resolved<T>, carrier: &Curve3<T>) -> Self {
        let Resolved::Chart { surface, image, .. } = resolved else {
            return Self::Sampled;
        };
        let Some(image) = image else {
            return match carrier {
                Curve3::Nurbs(_) | Curve3::Periodic(_) => Self::Derived { surface },
                Curve3::Line(_)
                | Curve3::Circle(_)
                | Curve3::Ellipse(_)
                | Curve3::Spiric { .. } => Self::Sampled,
            };
        };
        #[cfg(test)]
        if surface.spline_chart().is_some() && crate::pcurve_cache::mutants::stated_image_sampled()
        {
            return Self::Sampled;
        }
        Self::Stated {
            surface,
            door: StatedDoor::of(surface, image),
        }
    }

    /// The analytic chart whose carrier is read over the span.
    fn analytic(&self) -> Option<&'a Surface<T>> {
        match *self {
            Self::Stated { surface, .. } if surface.spline_chart().is_none() => Some(surface),
            Self::Derived { surface } => Some(surface),
            Self::Stated { .. } | Self::Sampled => None,
        }
    }
}

/// **A stated chart image's bound over the span** (D4 ¶2): the image a
/// construction states is certified through the door its class names
/// ([`StatedDoor`]): on a spline chart its pcurve certificate's door
/// ([`crate::PcurveCache::certify_stated_image`], the mint's); on an
/// analytic chart, a closed form by its residual's coefficients
/// (`pcurve_cache::closed_bound`), an iso line or curve in UV by the
/// fitted door's composite against the chart's patch, a projected image
/// through its own door. The certificate's envelope bounds `|C(t) − S(P(t))|` over
/// the whole span, so an image that leaves its carrier between any
/// samples does not certify. A refusal ends as [`stated_refusal`] gives.
///
/// `fitted` is the certifying scalar's fitted door. [`crate::FittedLane`]
/// has the one constructor, so it is the door the mint takes through the
/// scalar's `AtRestPolicy::fitted_lane` too, and both certify one image
/// alike. `outer` is the span's outer ends, `f64` structure (C6).
// bounds: lane-split — 2026-10-25, the edge door split as a BOUND (PR 5689): run_checks' own
// reading of a stated image; the bracket read is its envelope's stored end, after the verdict
fn stated_bound<T: geom_core::Certifies + geom_core::CertifiedEnclosure>(
    spec: &EdgeCurveSpec<T>,
    (surface, door): (&Surface<T>, StatedDoor<'_, T>),
    outer: (f64, f64),
    band: Band,
    fitted: crate::FittedLane<T>,
) -> Result<crate::PcurveCertificate<T>, CertifyError> {
    let span = crate::pcurve_cache::EdgeSpan {
        params: (spec.param_start, spec.param_end),
        outer,
    };
    crate::PcurveCache::certify_stated_bound(door, span, &spec.carrier, surface, band, fitted)
        .map(|found| found.certificate())
        .map_err(|e| stated_refusal(e, surface, &spec.carrier))
}

/// **A stated image's refusal, as the edge certificate's**: every refusal
/// its route can return, read by one exhaustive match into one of five
/// readings, each with its one ending.
///
/// - **The image misses its carrier**, shown: a sample of the door's
///   schedule past the band (at that sample, or at none where the envelope
///   measured it), a located point of the
///   composite (`HullValueChart`, `ImageMiss`) or of a closed form's
///   residual (`MissLocated`), a projected image's reach or apex floor
///   read not positive at its fidelity term (over the span, so at no
///   sample). [`CertifyError::StatedImageMissed`]: D4 ¶1 (iv)'s culprit by
///   door.
/// - **Neither shown nor ruled out**: any reading of the image the band
///   could not decide, and an envelope that does not clear it with no
///   miss located: a sum of upper bounds, which can exceed where the miss
///   is small. [`CertifyError::Escalated`] under
///   [`CertCheck::StatedImage`], which ends in the lever at every door.
/// - **The carrier is not shown on its chart**: the incidence read, ended
///   by [`mint_refusal`] as the read gives.
/// - **The lane's gap**: a carrier with no one sheet of its wall to be
///   imaged on, and a lane the door does not write for this image.
///   [`CertifyError::NoGeneralLane`], "not yet".
/// - **Not a miss**: the image's structure read wrong (its windings,
///   channel kinds, placement past a period, copied data, sector, a
///   domain short of the edge, a patch window the coordinates leave no
///   width for, a unit sense or whole winding that is neither), the
///   carrier's own domain or enclosure, and refusals the
///   route's structure rules out before the door runs: their own defect
///   ending ([`mint_refusal`]).
fn stated_refusal<T: Real>(
    e: PcurveCertifyError,
    surface: &Surface<T>,
    carrier: &Curve3<T>,
) -> CertifyError {
    use crate::LaneGap;
    use crate::ssi::{SsiDecision, SsiLimb};
    let missed = |sample, margin| CertifyError::StatedImageMissed { sample, margin };
    let in_band = |sample, cause| CertifyError::Escalated {
        check: CertCheck::StatedImage,
        sample,
        cause,
    };
    let gap = |gap| CertifyError::NoGeneralLane {
        chart: surface.kind(),
        carrier: carrier.kind(),
        gap,
    };
    match e {
        PcurveCertifyError::ResidualExceeded { check, sample } => match check {
            PcurveCheck::MapResidual => missed(sample, None),
            PcurveCheck::Envelope | PcurveCheck::EnvelopeTerm(_) => missed(NOT_A_SAMPLE, None),
            PcurveCheck::ChartWinding
            | PcurveCheck::AzimuthPeriod
            | PcurveCheck::TubePeriod
            | PcurveCheck::ImageIdentity
            | PcurveCheck::Sector
            | PcurveCheck::ChartIncidence
            | PcurveCheck::ChartClass
            | PcurveCheck::GeneralLane
            | PcurveCheck::ParamSpan => mint_refusal(e, surface, carrier),
        },
        PcurveCertifyError::Escalated {
            check,
            sample,
            cause,
        } => match check {
            PcurveCheck::MapResidual => in_band(sample, cause),
            PcurveCheck::Envelope | PcurveCheck::EnvelopeTerm(_) => in_band(NOT_A_SAMPLE, cause),
            PcurveCheck::ChartWinding
            | PcurveCheck::AzimuthPeriod
            | PcurveCheck::TubePeriod
            | PcurveCheck::ImageIdentity
            | PcurveCheck::Sector
            | PcurveCheck::ChartIncidence
            | PcurveCheck::ChartClass
            | PcurveCheck::GeneralLane
            | PcurveCheck::ParamSpan => mint_refusal(e, surface, carrier),
        },
        PcurveCertifyError::MissLocated { margin } => missed(NOT_A_SAMPLE, Some(margin)),
        PcurveCertifyError::FittedLimb { limb, margin } => match limb {
            SsiLimb::HullValueChart | SsiLimb::ImageMiss => missed(NOT_A_SAMPLE, Some(margin)),
            _ => gap(LaneGap::Envelope),
        },
        // The carrier reads off the wall, or on several sheets of it: no
        // image, so no envelope to read.
        PcurveCertifyError::WallImage(
            crate::WallImageStop::OffWall { .. } | crate::WallImageStop::AmbiguousBranch { .. },
        ) => gap(LaneGap::Envelope),
        PcurveCertifyError::WallImage(crate::WallImageStop::Spent(_)) => {
            mint_refusal(e, surface, carrier)
        }
        PcurveCertifyError::FittedEscalated {
            decision: SsiDecision::Limb(_) | SsiDecision::Trace(_),
            cause,
        } => in_band(NOT_A_SAMPLE, cause),
        PcurveCertifyError::FittedCertificate { ending, .. } => match ending {
            crate::pcurve_cache::FittedEnding::NotYet
            | crate::pcurve_cache::FittedEnding::FootUnsettled => gap(LaneGap::Envelope),
            crate::pcurve_cache::FittedEnding::Defect => mint_refusal(e, surface, carrier),
        },
        PcurveCertifyError::SectorRefused { piece, channel } => {
            gap(LaneGap::Pose { piece, channel })
        }
        PcurveCertifyError::UnsupportedChart { .. }
        | PcurveCertifyError::IsoUnsupported { .. }
        | PcurveCertifyError::FittedLaneUnsupported { .. }
        | PcurveCertifyError::ChartWindingUnsupported => gap(LaneGap::Unwritten),
        PcurveCertifyError::WindingMismatch { .. }
        | PcurveCertifyError::ChannelKindMismatch { .. }
        | PcurveCertifyError::AzimuthPeriodExceeded
        | PcurveCertifyError::PlacementTurnsExceeded
        | PcurveCertifyError::TubePeriodExceeded
        | PcurveCertifyError::Incidence(_)
        | PcurveCertifyError::NoGeneralLane { .. }
        | PcurveCertifyError::CarrierDomain(_)
        | PcurveCertifyError::CarrierEnclosure(_)
        | PcurveCertifyError::ImageMismatch { .. }
        | PcurveCertifyError::FittedGradeAtClosedFormDoor { .. }
        | PcurveCertifyError::ChartRow { .. }
        | PcurveCertifyError::IntervalNotForward
        | PcurveCertifyError::Band(_) => mint_refusal(e, surface, carrier),
    }
}

/// **A stated chart image's read on an analytic chart** (D3): the
/// carrier's incidence read over the span, before the image is used, so
/// a carrier shown off its face ends as the read ([`mint_refusal`]). How
/// much of the span the read bounds is its class's
/// (`work/pcert/a-closed-conics-and-a-spline-nets-incidence-on-an-analytic-chart-is-sampled.md`).
fn stated_analytic_read<T: geom_core::Certifies>(
    spec: &EdgeCurveSpec<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<(), CertifyError> {
    crate::read_incidence(
        &spec.carrier,
        spec.param_start,
        spec.param_end,
        surface,
        band,
    )
    .map_err(|e| mint_refusal(e, surface, &spec.carrier))
}

/// **A carrier's read against an analytic surface, at the certificate**
/// (D3): [`stated_analytic_read`], save that a spline net is read bounded
/// over the span ([`crate::pcurve_cache::read_net_bound`]), since the
/// schedule's residual meters it at its samples only. Answers that bound,
/// in metres; `None` for a carrier of any other class, whose read has none.
///
/// The surface is the chart of an image, or an operand of an `OnPair`: one
/// question, and one refusal for it ([`CertifyError::Incidence`]).
///
/// `offset` is limb 2's reader at the certifying scalar
/// ([`crate::pcurve_cache::limb2_offset_sup`]), handed in by the engine.
fn analytic_chart_bound<T: geom_core::Certifies>(
    spec: &EdgeCurveSpec<T>,
    surface: &Surface<T>,
    band: Band,
    offset: impl FnOnce(
        &Curve3<T>,
        (T, T),
        &Surface<T>,
        Band,
    ) -> Result<crate::pcurve_cache::projected::OffsetRead, PcurveCertifyError>,
) -> Result<Option<f64>, CertifyError> {
    match *spec.carrier {
        Curve3::Nurbs(_) | Curve3::Periodic(_) => {
            let span = (spec.param_start, spec.param_end);
            // A periodic spline is bounded on its clamped view, a net.
            let view = reading_of(&spec.carrier, span)?;
            let carrier = view.as_ref().unwrap_or(&spec.carrier);
            crate::pcurve_cache::read_net_bound(carrier, span, surface, band, offset)
                .map(Some)
                .map_err(|e| mint_refusal(e, surface, carrier))
        }
        Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
            stated_analytic_read(spec, surface, band).map(|()| None)
        }
    }
}

/// **A chart image's refusal, as the edge certificate's**: an incidence
/// read ended by its read (D3), decided or in band; a class reading or
/// the general lane's own, "not yet"; any other, the pair having no
/// certified image. The mint's derived image and the certificate's read
/// of a stated one refuse through it alike.
fn mint_refusal<T: Real>(
    e: PcurveCertifyError,
    surface: &Surface<T>,
    carrier: &Curve3<T>,
) -> CertifyError {
    use crate::{IncidenceRead, IncidenceRefusal, OffMargin};
    // A carrier not shown on its chart ends by its read (D3), decided or
    // in band: the one classifier, so this map and every reader of the
    // refusal agree.
    if let PcurveCertifyError::Incidence(refusal) = &e {
        let why = refusal
            .why()
            .unwrap_or("the carrier's distance from the chart is past the band");
        let off = |margin| IncidenceRefusal::off_chart(surface.kind(), carrier.kind(), why, margin);
        return CertifyError::Incidence(match refusal.read() {
            IncidenceRead::Off(margin) => off(margin.map(OffMargin::Past)),
            IncidenceRead::AtPose(margin) => off(Some(OffMargin::InBand(margin))),
            // Each reader reads the span once, not at a schedule sample,
            // so the sample carries the not-a-sample sentinel: reporting
            // `0` would name a schedule point that was never visited.
            IncidenceRead::Undecided(cause) => IncidenceRefusal::undecided(NOT_A_SAMPLE, cause),
        });
    }
    match e {
        // The class reading is a lane choice (D3): in band it stays its
        // own check, which ends "not yet", never the mint's defect.
        PcurveCertifyError::Escalated {
            check: PcurveCheck::ChartClass,
            cause,
            ..
        } => CertifyError::Escalated {
            check: CertCheck::ChartClass,
            sample: NOT_A_SAMPLE,
            cause,
        },
        // The general lane's own reading where the lane choice sent the
        // carrier: its capability gap, "not yet" as well.
        PcurveCertifyError::Escalated {
            check: PcurveCheck::GeneralLane,
            cause,
            ..
        } => CertifyError::Escalated {
            check: CertCheck::GeneralLane,
            sample: NOT_A_SAMPLE,
            cause,
        },
        PcurveCertifyError::Escalated { cause, .. } => CertifyError::Escalated {
            check: CertCheck::ChartImage,
            sample: NOT_A_SAMPLE,
            cause,
        },
        PcurveCertifyError::NoGeneralLane {
            chart,
            carrier,
            gap,
        } => CertifyError::NoGeneralLane {
            chart,
            carrier,
            gap,
        },
        // Read above: an incidence refusal never reaches here.
        PcurveCertifyError::Incidence(_) => {
            unreachable!("mint_refusal: an incidence refusal is lifted above")
        }
        PcurveCertifyError::WallImage(crate::WallImageStop::Spent(out)) => {
            CertifyError::ImageSpent {
                chart: surface.kind(),
                carrier: carrier.kind(),
                out,
            }
        }
        // Every other refusal says the same thing: this (chart, carrier)
        // pair has no certified chart image. That is a fact about the
        // DESCRIPTION's geometry, and it is reported as one — not as
        // `Unimplemented`, which means something else and would send the
        // caller looking for a missing feature instead of a wrong locus.
        PcurveCertifyError::UnsupportedChart { .. }
        | PcurveCertifyError::ImageMismatch { .. }
        | PcurveCertifyError::FittedGradeAtClosedFormDoor { .. }
        | PcurveCertifyError::FittedLaneUnsupported { .. }
        | PcurveCertifyError::SectorRefused { .. }
        | PcurveCertifyError::IsoUnsupported { .. }
        | PcurveCertifyError::ChartRow { .. }
        | PcurveCertifyError::FittedLimb { .. }
        | PcurveCertifyError::WallImage(
            crate::WallImageStop::OffWall { .. } | crate::WallImageStop::AmbiguousBranch { .. },
        )
        | PcurveCertifyError::FittedCertificate { .. }
        | PcurveCertifyError::CarrierDomain(_)
        | PcurveCertifyError::CarrierEnclosure(_)
        | PcurveCertifyError::FittedEscalated { .. }
        | PcurveCertifyError::IntervalNotForward
        | PcurveCertifyError::ChartWindingUnsupported
        | PcurveCertifyError::ChannelKindMismatch { .. }
        | PcurveCertifyError::WindingMismatch { .. }
        | PcurveCertifyError::AzimuthPeriodExceeded
        | PcurveCertifyError::PlacementTurnsExceeded
        | PcurveCertifyError::TubePeriodExceeded
        | PcurveCertifyError::ResidualExceeded { .. }
        | PcurveCertifyError::MissLocated { .. }
        | PcurveCertifyError::Band(_) => CertifyError::ChartImageUnavailable {
            chart: surface.kind(),
            carrier: carrier.kind(),
        },
    }
}

/// **A periodic carrier's clamped view over `span`**, as the carrier a
/// reader reads ([`geom::PeriodicNurbs3::clamped_view`]); `None` for
/// every other kind, which is read as it is stored. The one cutter of a
/// carrier: an edge's checks, a search's limbs, a certificate proved again
/// and an edge that a door is about to state are read over a span through
/// it, so they read one net. A reader of the net alone asks
/// [`Curve3::clamped_net`], which this wraps.
///
/// # Errors
///
/// [`CertifyError::PeriodicView`] where the span has no view.
pub fn reading_of<T: SpanLocate>(
    carrier: &Curve3<T>,
    span: (T, T),
) -> Result<Option<Curve3<T>>, CertifyError> {
    match carrier {
        Curve3::Periodic(_) => match carrier.clamped_net(span) {
            Some(Ok(view)) => Ok(Some(Curve3::Nurbs(view))),
            Some(Err(e)) => Err(CertifyError::PeriodicView(e)),
            None => unreachable!("a periodic spline has a clamped net"),
        },
        Curve3::Line(_)
        | Curve3::Circle(_)
        | Curve3::Ellipse(_)
        | Curve3::Spiric { .. }
        | Curve3::Nurbs(_) => Ok(None),
    }
}

/// **The spec a door's checks read.** An edge on a periodic spline is the
/// loop's carrier and an interval, and every check reads the clamped
/// view over that interval: the spec restated on the view, after check 2
/// has read the stated interval against the loop's own period and speed
/// floor (forward, and within one turn), which the view cannot say.
struct ReadSpec<T: Real> {
    on_view: Option<EdgeCurveSpec<T>>,
    /// Check 2's turn, decided on the stored loop: the view has no
    /// period to stand an extent against.
    turn: Option<SpanTurn<T>>,
}

impl<T: Decide> ReadSpec<T> {
    fn of(spec: &EdgeCurveSpec<T>, band: Band) -> Result<Self, CertifyError> {
        let span = (spec.param_start, spec.param_end);
        if !matches!(*spec.carrier, Curve3::Periodic(_)) {
            return Ok(Self {
                on_view: None,
                turn: None,
            });
        }
        let turn = decide_turn(spec, band)?;
        let on_view = reading_of(&spec.carrier, span)?.map(|carrier| EdgeCurveSpec {
            carrier: StatedCurve::new(carrier),
            ..spec.clone()
        });
        Ok(Self { on_view, turn })
    }
}

impl<T: Real> ReadSpec<T> {
    /// Check 2's turn for the spec the checks read: the stored loop's
    /// where the edge is on one, else the spec's own.
    fn turn(&self, spec: &EdgeCurveSpec<T>, band: Band) -> Result<Option<SpanTurn<T>>, CertifyError>
    where
        T: Decide,
    {
        match (&self.on_view, self.turn) {
            (Some(_), turn) => Ok(turn),
            (None, _) => decide_turn(spec, band),
        }
    }
}

/// A distance from a lane's sup bound, the upper end of its composites'
/// enclosures ([`crate::PlaneNurbsLimbs::hull_sup`]).
fn hull_off(sup: f64) -> crate::OffBy {
    crate::OffBy::at_most(sup)
}

/// **Check 0**: the session box of `spec`'s carrier over its stated span
/// with its two ends ([`crate::session_box::edge_in_box`]), then the
/// carrier's stored extent against the scaled box
/// ([`crate::session_box::stored_past_reach`]).
fn in_the_box<T: Decide>(
    spec: &EdgeCurveSpec<T>,
    ends: (Point3<T>, Point3<T>),
    band: Band,
) -> Result<(), CertifyError> {
    use crate::session_box::BoxRefusal;
    crate::session_box::edge_in_box(
        &spec.carrier,
        (spec.param_start, spec.param_end),
        ends,
        band,
    )
    .map_err(|refusal| match refusal {
        BoxRefusal::Point { margin } => CertifyError::OutsideSessionBox { margin },
        BoxRefusal::Unshown { margin } => CertifyError::SessionBoxUnshown { margin },
        BoxRefusal::Uncovered(why) => CertifyError::SessionBoxUncovered { why: why.cause() },
    })?;
    if let Some(past) = crate::session_box::stored_past_reach(spec.carrier.stored_extent(), band) {
        return Err(CertifyError::PastRoundingReach { past });
    }
    Ok(())
}

/// The certification engine (check sequence documented on
/// [`EdgeCurve::certify`]) over a minted edge, which holds checks 1 and
/// 2 and the canonical description: the endpoint pins, a stated image's
/// bound, the sampled checks and C2's limbs through `lane`.
// bounds: lane-split — 2026-10-25, the edge door split as a BOUND (PR 5689): the doors' shared
// engine, which reads limb 2 for a net stated on an analytic chart (PR 6826)
#[allow(clippy::too_many_arguments)] // one parameter per named quantity
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the second order is asked only where the first left a sliver; spliced where nothing refused, superseded where a refusal already stands on the first order"
)]
fn run_checks<T: geom_core::Certifies + geom_core::CertifiedBounds>(
    minted: &MintedEdge<T>,
    start: Point3<T>,
    end: Point3<T>,
    reach: crate::ReachBounds<'_, T>,
    lane: NurbsLane<T>,
    stated: Option<&StatedImage<T>>,
    band: Band,
    kept: &Proofs<'_, T>,
) -> Result<Certificate<T>, CertifyError> {
    let mut contact = None;
    let stored = &minted.spec.carrier;
    let spec = minted.read();
    let (resolved, canonical) = (&minted.resolved, &minted.description);
    let mut max_residual = T::zero();
    // The limbs' own numbers, already decided at `band` where each was
    // read, recorded and not decided again.
    let mut limb_sup = 0.0_f64;
    // The carrier's distance from each surface of an `Intersection`'s pair,
    // under its key ([`Certificate::carrier_off`]).
    let mut carrier_off = None;
    // One bound over both of the pair's operands, off a lane's composites.
    let each_within = |sup: f64| match spec.description {
        EdgeDescriptionSpec::Intersection { pair, .. } => {
            Some(pair.keys().map(|key| (key, hull_off(sup))))
        }
        _ => None,
    };
    let mut record_limb = |x: f64| limb_sup = crate::carrier_net::widest(limb_sup, x);
    let (t0, t1) = (spec.param_start, spec.param_end);

    // ---- Check 3: endpoint pinning. ----
    let ends = [
        end_residual(
            CertifyRead::EndpointStart,
            CertCheck::EndpointStart,
            0,
            spec.carrier.eval(t0).distance(start),
            band,
            &mut max_residual,
        )?,
        end_residual(
            CertifyRead::EndpointEnd,
            CertCheck::EndpointEnd,
            CERT_SAMPLES - 1,
            spec.carrier.eval(t1).distance(end),
            band,
            &mut max_residual,
        )?,
    ];

    // A chart image's bound over the span, the description's sampled
    // checks and C2's limbs.
    let image = ImageBound::of(resolved, &spec.carrier);
    let on_analytic = |surface: &Surface<T>| {
        analytic_chart_bound(spec, surface, band, |c, w, s, b| {
            crate::pcurve_cache::limb2_offset_sup(c, w, s, crate::pcurve_cache::Limb2Locus::Face, b)
        })
    };
    if let Some(surface) = image.analytic() {
        let bound = on_analytic(surface)?;
        // A stated image's door records its own envelope below.
        if let (ImageBound::Derived { .. }, Some(bound)) = (&image, bound) {
            record_limb(bound);
        }
    }
    // An `OnPair`'s samples read a line or a conic on an analytic surface;
    // a spline may leave it between them, so its distance from each
    // operand is bounded over the span.
    if let (Resolved::OnPair { surfs, .. }, Curve3::Nurbs(_) | Curve3::Periodic(_)) =
        (resolved, spec.carrier.curve())
    {
        for (_, operand) in surfs {
            if let Some(bound) = on_analytic(operand)? {
                record_limb(bound);
            }
        }
    }
    if let ImageBound::Stated { surface, door } = image {
        let outer = crate::carrier_net::outer_ends((t0, t1));
        let certificate = stated_bound(
            spec,
            (surface, door),
            outer,
            band,
            crate::FittedLane::certified(),
        )?;
        let (residual, envelope) = certificate.limbs();
        max_residual = max_residual.max(residual);
        record_limb(envelope);
    }

    // ---- Check 4: per-sample description residuals. ----
    // Jet-schedule accumulators (TangentIntersection only): the weakest
    // sampled second-order data for the tube statement.
    let mut tangent_sigma: Option<geom_core::NonzeroSign> = None;
    let mut tangent_kappa_min = T::from_f64(f64::MAX);
    let mut tangent_arm_min: Option<crate::ReachBounds<'_, T>> = None;
    for i in 0..CERT_SAMPLES {
        let t = sample_param(t0, t1, i);
        // Each arm takes the point through the door it needs: the
        // `Tangent` arm's interior samples read the tangent too, from
        // the same jet pass as the point; every other arm, and that
        // arm's end samples, take the point alone, so no pass computes
        // a tangent that is then discarded.
        match &resolved {
            Resolved::Intersection {
                surfs: [(k1, surf1), (k2, surf2)],
                ..
            }
            | Resolved::PlanesLine {
                surfs: [(k1, surf1), (k2, surf2)],
                ..
            } => {
                let p = spec.carrier.eval(t);
                check_residual(
                    CertifyRead::OnSurface1,
                    CertCheck::SurfaceResidual { surface: *k1 },
                    i,
                    Margin::of(implicit_residual(surf1, p)),
                    band,
                    &mut max_residual,
                )?;
                check_residual(
                    CertifyRead::OnSurface2,
                    CertCheck::SurfaceResidual { surface: *k2 },
                    i,
                    Margin::of(implicit_residual(surf2, p)),
                    band,
                    &mut max_residual,
                )?;
                // That a line lies on two planes is all the certificate asks
                // of it, at any angle, zero included (C2): whether two faces
                // are one is no question of the edge between them.
                let asks_how_they_meet = matches!(&resolved, Resolved::Intersection { .. });
                if asks_how_they_meet && i > 0 && i < CERT_SAMPLES - 1 {
                    match wedge_decided(surf1, surf2, p, reach, band) {
                        Ok((DihedralClass::Transverse, _)) => {}
                        Ok((DihedralClass::Smooth, zero)) => {
                            let verdict = Refused::Zero(Classified {
                                margin: zero.margin,
                                band,
                                predicate: zero.predicate,
                            });
                            return Err(CertifyError::NotTransverse {
                                sample: i,
                                lever: None,
                                verdict,
                            });
                        }
                        Err(FirstOrderEscalation::Lever(escalation)) => {
                            if let Some(verdict) = escalation.collapsed_arm() {
                                return Err(CertifyError::ArmCollapsed { sample: i, verdict });
                            }
                            return Err(CertifyError::Escalated {
                                check: match escalation.rung() {
                                    crate::LeverRung::Arm => CertCheck::TransversalityArm,
                                    crate::LeverRung::Reading => CertCheck::Transversality,
                                },
                                sample: i,
                                cause: escalation.diag(),
                            });
                        }
                        Err(FirstOrderEscalation::NoTangentPlane(cause)) => {
                            return Err(CertifyError::Escalated {
                                check: CertCheck::TangentPlanes,
                                sample: i,
                                cause,
                            });
                        }
                    }
                }
            }
            // The C7 jet schedule, per sample: the pair's separation
            // along the shared normal within ε (the touch, read before
            // the witness), both implicit residuals within ε; at
            // interior samples the second-order margin
            // definitely positive FIRST (the IFT denominator — and the
            // parallelism lever arm's own validity gate), then normal
            // parallelism within the derived threshold at lever arm
            // r = 1/κ_rel (D2 verbatim, D4 ¶1). A second-order refusal
            // is named by a definite parallelism defect at the folded
            // arm when there is one, so a definite first-order defect is
            // reported as itself whatever the surfaces' order or the
            // scalar.
            Resolved::Tangent {
                surfs: [(k1, surf1), (k2, surf2)],
                ..
            } => {
                let (p, tau) = if i > 0 && i < CERT_SAMPLES - 1 {
                    let (p, tau) = spec.carrier.ders1(t);
                    (p, Some(tau))
                } else {
                    (spec.carrier.eval(t), None)
                };
                let r1 = implicit_residual(surf1, p);
                let r2 = implicit_residual(surf2, p);
                // One σ along the edge: the shared normal's orientation is
                // the pair's, and the span's touch reads it once.
                // The orientation passes only a definite σ, so the bound
                // from below decides it (`crate::ReachBounds::below`).
                let (sign, oriented) = gap_orientation(surf1, surf2, p, reach.below(), i, band)?;
                match tangent_sigma {
                    None => tangent_sigma = Some(sign),
                    Some(first) if first != sign => {
                        return Err(CertifyError::TangentOrientationFlips {
                            sample: i,
                            margin: oriented.margin,
                        });
                    }
                    Some(_) => {}
                }
                let sigma: T = sign.unit();
                check_residual(
                    CertifyRead::TangentGap,
                    CertCheck::TangentGap,
                    i,
                    Margin::of(r1 - sigma * r2),
                    band,
                    &mut max_residual,
                )?;
                check_residual(
                    CertifyRead::TangentOnSurface1,
                    CertCheck::SurfaceResidual { surface: *k1 },
                    i,
                    Margin::of(r1),
                    band,
                    &mut max_residual,
                )?;
                check_residual(
                    CertifyRead::TangentOnSurface2,
                    CertCheck::SurfaceResidual { surface: *k2 },
                    i,
                    Margin::of(r2),
                    band,
                    &mut max_residual,
                )?;
                if let Some(tau) = tau {
                    // The must-carry rule's one spelling
                    // (`crate::tangent_second_order`): the constructor
                    // that stores a `TangentIntersection` and this
                    // certificate that accepts one must read the same
                    // sagitta under the same predicate name, or the
                    // stored set and the certified set are two sets.
                    //
                    // The frame's escalation log carries exactly the
                    // escalation the returned error carries, so both
                    // readings run detached and two are spliced without
                    // theirs (`k_stats::splice_superseded`):
                    // - the naming reading's: it never refuses, it only
                    //   names a refusal already made;
                    // - a renamed refusal's second-order one: no sub-box
                    //   can certify. The defect is definite at the folded
                    //   arm on every sub-box, and where a sub-box's
                    //   sagitta resolves, its lever `1/|κ_rel|` is at
                    //   least half that arm (`|κ_rel| ≤ κ₁ + κ₂`, each
                    //   `κᵢ ≤ 1/curvature_lever_arm`), so the defect there
                    //   is above `K/2 · ε`, past `ε` at every admitted K
                    //   (`geom_core::tolerance::K_FLOOR`). One premise is
                    //   not an invariant: `κᵢ ≤ 1/curvature_lever_arm`
                    //   fails on a fat torus (R < 2r). Where it fails, a
                    //   sub-box could certify, and the drop is still safe:
                    //   a failed node with an empty log bisects.
                    let (so, second_order) = geom_core::k_stats::detached(|| {
                        crate::tangent_second_order(surf1, surf2, p, tau, reach, band)
                    });
                    let jet = so.jet;
                    let parallel =
                        jet.parallelism(crate::SampledSeparation::of(&so.verdict), so.arm);
                    let refused = match so.verdict {
                        Ok(decided) => Refused::of(decided, band).map(Ok),
                        Err(cause) => Some(Err(cause)),
                    };
                    match refused {
                        None => geom_core::k_stats::splice(second_order),
                        Some(refused) => {
                            // With no definite second order the
                            // parallelism is metered at the folded arm the
                            // sagitta was read over
                            // (`TangentJet::parallelism`); a DEFINITE
                            // defect there is the refusal's cause (why
                            // `κ_rel` alone cannot tell a crossing from an
                            // osculating pair: `crate::TangentJet`). An
                            // in-band or zero reading is no more definite
                            // than the second-order one, which stands.
                            let renamed = named_by_parallelism(parallel, band);
                            if renamed.is_some() {
                                geom_core::k_stats::splice_superseded(second_order);
                            } else {
                                geom_core::k_stats::splice(second_order);
                            }
                            return Err(match (renamed, refused) {
                                (Some(margin), _) => CertifyError::ResidualExceeded {
                                    check: CertCheck::TangentParallel,
                                    sample: i,
                                    margin,
                                },
                                (None, Err(cause)) => CertifyError::Escalated {
                                    check: CertCheck::TangentSecondOrder,
                                    sample: i,
                                    cause,
                                },
                                // A magnitude margin (`≥ 0`): Zero is the
                                // G2/osculating zero side; Negative is
                                // unreachable for a true magnitude.
                                (None, Ok(verdict)) => {
                                    CertifyError::NotSecondOrderSeparated { sample: i, verdict }
                                }
                            });
                        }
                    }
                    let folded = crate::folded_lever_arm(surf1, surf2, p, reach);
                    tangent_kappa_min = tangent_kappa_min.min(jet.kappa_rel.abs());
                    tangent_arm_min =
                        Some(tangent_arm_min.map_or(folded, |least| least.least(folded)));
                    check_residual(
                        CertifyRead::TangentNormalParallel,
                        CertCheck::TangentParallel,
                        i,
                        parallel,
                        band,
                        &mut max_residual,
                    )?;
                } else {
                    // An end sample decides nothing of its own here, but
                    // its `|κ_rel|` and arm enter the tube's minima, as
                    // the second-order walk's do
                    // (`crate::dihedral::second_order_walk`): one sample
                    // set for the tube the walk demands and the tube this
                    // certificate reads.
                    let (_, end_tau) = spec.carrier.ders1(t);
                    let jet = crate::tangent::tangent_jet(surf1, surf2, p, end_tau);
                    let arm = crate::folded_lever_arm(surf1, surf2, p, reach);
                    tangent_kappa_min = tangent_kappa_min.min(jet.kappa_rel.abs());
                    tangent_arm_min = Some(tangent_arm_min.map_or(arm, |least| least.least(arm)));
                }
            }
            // The fenced scaffolding arm (D3): the ONE conventional
            // residual with no chart to state itself against, because
            // a transient scaffolding edge has no surfaces yet. It
            // keeps its own meter for exactly as long as the fence
            // keeps it legal.
            Resolved::Scaffold(mc) => {
                let p = spec.carrier.eval(t);
                check_residual(
                    CertifyRead::MappedSource,
                    CertCheck::MappedSource,
                    i,
                    Margin::of(p.distance(mc.at_station(i, CERT_SAMPLES - 1))),
                    band,
                    &mut max_residual,
                )?;
            }
            // **U2's one conventional arm, D1's one meter.**
            // `|C(t) − S(P(t))| ≤ ε` (C4 verbatim), on the carrier's
            // own parameter — the same statement, the same predicate
            // name and the same dimension as every stored pcurve
            // cache's schedule (`EnvelopeRead::MapResidual`), so an edge
            // cannot certify as a description and refuse as a cache.
            // `S(P(t))` is a point ON the surface, so the meter is never
            // under `dist(C, surface)`, with equality where the image
            // names the foot point: a cone's ruling and rim images
            // project on the generator and read the perpendicular; a
            // sphere's and a small-radius cylinder's read within bits
            // of the implicit form (`tests/r2_probes.rs`).
            Resolved::Chart {
                surface, declared, ..
            } => {
                let Some(chart) = canonical.chart() else {
                    return Err(CertifyError::Unimplemented);
                };
                let p = spec.carrier.eval(t);
                // A stated image is bounded over the span above
                // (`stated_bound`); a derived one is the mint's, metered
                // here.
                if !matches!(image, ImageBound::Stated { .. }) {
                    let q = chart.pcurve.eval(t);
                    check_residual(
                        EnvelopeRead::MapResidual,
                        CertCheck::ChartResidual,
                        i,
                        Margin::of(p.distance(surface.eval(q.x, q.y))),
                        band,
                        &mut max_residual,
                    )?;
                }
                // **The declaration is metered too, or it is not a
                // record of anything** (P-1b, reinstated in review).
                // A declared locus says a sketch entity under a sweep
                // map determined THIS curve; the claim is checkable
                // and pre-collapse it was checked on every certify,
                // because the pushforward was the description. It is
                // the same meter — same name, same `CertCheck`, same
                // quantity — applied where the datum went.
                //
                // Two of this unit's own defects were exactly what it
                // catches: a re-anchor that left the datum ending at
                // the wall's old radius, and an offset lane that
                // dropped it. Both would have been caught here rather
                // than by a row someone thought to write.
                mapped_source(declared.as_ref(), i, p, band, &mut max_residual)?;
            }
            // Incidence on both surfaces, as `Intersection` meters it,
            // and nothing about how they meet: admissibility is tier
            // 3's must-carry predicate.
            Resolved::OnPair {
                surfs: [(k1, surf1), (k2, surf2)],
                declared,
            } => {
                let p = spec.carrier.eval(t);
                check_residual(
                    CertifyRead::OnSurface1,
                    CertCheck::SurfaceResidual { surface: *k1 },
                    i,
                    Margin::of(implicit_residual(surf1, p)),
                    band,
                    &mut max_residual,
                )?;
                check_residual(
                    CertifyRead::OnSurface2,
                    CertCheck::SurfaceResidual { surface: *k2 },
                    i,
                    Margin::of(implicit_residual(surf2, p)),
                    band,
                    &mut max_residual,
                )?;
                mapped_source(declared.as_ref(), i, p, band, &mut max_residual)?;
            }
            // Both surfaces are the lane's, after the loop: its limbs
            // bound the plane's residual over the whole span as well as
            // the wall's. The declaration is metered here.
            Resolved::OnPairNurbs { declared, .. } => {
                let p = spec.carrier.eval(t);
                mapped_source(declared.as_ref(), i, p, band, &mut max_residual)?;
            }
            // The spline lanes own their OWN schedule (denser
            // than this one, and shared with the certificate's foot
            // points), so each runs once after the loop rather than
            // per-sample here — see the block below check 4.
            Resolved::ResidualNurbs { .. } | Resolved::PairNurbs { .. } => {}
            // Each wall's row certificate owns its own schedule, read
            // once after the loop.
            Resolved::SharedRow { .. } | Resolved::BandRow { .. } => {}
        }
    }

    // ---- TangentIntersection only: the span-wide jet statements.
    // Between samples the witness stands within ε of each surface by C2's
    // limb 2 against it, and the touch by one signed reading of the
    // pair's separation `r₁ − σ·r₂` on a partition both operands share,
    // σ the edge's one orientation. The tube on the jet system: the sampled |κ_rel| less its certified
    // drift stays definitely positive over every span, so second-order
    // separation (local uniqueness of the tangency locus, the jet
    // system's IFT margin) holds along the whole edge. Outside the
    // certified span-bound lane, or off the axis of a torus or cone
    // where the drift has no argument: typed refusal, never a
    // fallback. ----
    if let Resolved::Tangent {
        surfs: [(_, surf1), (_, surf2)],
        ..
    } = &resolved
    {
        let Some(bounds) = crate::tangent::tangent_span_bounds(surf1, surf2, &spec.carrier, t0, t1)
        else {
            return Err(CertifyError::TangentCertificateUnsupported);
        };
        // The samples above refute; the touch over the whole edge is the
        // contact reader's (C7), which reaches every carrier this lane
        // takes.
        contact = edge_contact(
            &kept.contacts,
            [surf1, surf2],
            &spec.carrier,
            (t0, t1),
            true,
            reach,
            band,
        )?;
        for surf in [surf1, surf2] {
            crate::edge_nurbs::tangent_witness_limb(&spec.carrier, (t0, t1), surf, band)
                .map_err(CertifyError::AnalyticRung3)?;
        }
        // Every sample read σ or returned its refusal, and there is one.
        let Some(sigma) = tangent_sigma else {
            unreachable!("a tangent edge read no orientation over its {CERT_SAMPLES} samples")
        };
        // `s = r₁ − σ·r₂`: the second operand read from the side σ puts
        // it on.
        let touch = crate::edge_nurbs::tangent_touch_limb(
            &spec.carrier,
            (t0, t1),
            [
                (surf1, true),
                (surf2, sigma == geom_core::NonzeroSign::Negative),
            ],
            band,
        )
        .map_err(CertifyError::AnalyticRung3)?;
        residual_verdict(
            CertCheck::TangentHull,
            NOT_A_SAMPLE,
            touch
                .decide(CertifyRead::TangentGapHullSup, band)
                .map_err(Escalation::erased),
        )?;
        // Every interior sample of a tangent edge folded its arm in the
        // loop above or returned its refusal, and there is one. Each
        // arm is `folded_lever_arm`'s, never past a carrier's own
        // curvature arm, which no kind states above `f64::MAX`.
        const _: () = assert!(CERT_SAMPLES >= 3);
        let Some(arm) = tangent_arm_min else {
            unreachable!(
                "a tangent edge folded no arm over its {} interior samples, each of which \
                 folds one or returns its refusal",
                CERT_SAMPLES - 2
            );
        };
        let drift = bounds
            .argued_drift(band)
            .map_err(|surface| CertifyError::TangentDriftUnargued { surface })?;
        tube_separated(tangent_kappa_min, drift, arm, band)?;
    }

    // The spline lanes lever their transversality at the edge's own
    // extent, beside the analytic arms' faces' `reach`.
    let extent = crate::edge_extent_inf(&spec.carrier, t0, t1);
    // ---- Intersection, a residual × NURBS pair (a plane, sphere,
    // cylinder, cone or torus beside a spline chart), over a carrier of
    // any kind: the whole declare-and-check certificate (C2's three
    // limbs, limbs 1–2 reading the carrier through the
    // carrier-enclosure door) — the partner's closed-form residual,
    // the certified foot residual on the wall, the between-samples
    // sup bound, the per-sample transversality and the uniqueness
    // tube. The lane refuses typed WITH its measured bound; a
    // transversality failure lands in this module's existing
    // vocabulary, exactly as the analytic arm's does.
    //
    // Two spline charts are the same lane's, its tube the two-chart one.
    // The limbs are read where a held certificate covers the edge, and the
    // crossing angle is the edge's own, asked of each
    // (`LocusCertificate::of_spline_edge`). ----
    let spline_pair = match &resolved {
        Resolved::ResidualNurbs { partner, wall, .. } => Some([partner, wall]),
        Resolved::PairNurbs { a, b, .. } => Some([a, b]),
        _ => None,
    };
    let spline_locus = spline_pair
        .map(|[a, b]| {
            let (stated, pair) = ((stored.curve(), spec.carrier.curve()), [a, b]);
            LocusCertificate::of_spline_edge(&kept.loci, stated, (t0, t1), pair, extent, band, lane)
                .map_err(|e| spline_lane_refusal(e, pair, &spec.carrier, (t0, t1), band))
        })
        .transpose()?;
    if let Some(limbs) = spline_locus.as_ref().and_then(LocusCertificate::limbs) {
        record_limb(limbs.on_locus_max);
        record_limb(limbs.hull_sup);
        carrier_off = each_within(limbs.hull_sup);
    }

    // ---- OnPair, plane × NURBS, over a carrier of any kind: the lane's
    // incidence on both operands (limbs 1–2), and nothing about how
    // they meet. The wall side is metered against its spline chart, an
    // `Approx` wall's fit; incidence on that wall's description adds the
    // fit's own recorded distance, which this certificate does not
    // read (`work/tang/an-approx-walls-edge-residual-is-recorded-against-its-fit.md`,
    // the `Intersection` lane's posture too). ----
    if let Resolved::OnPairNurbs {
        plane,
        wall,
        wall_key,
        ..
    } = &resolved
    {
        // The wall's image a caller states (the pcurve the mint stored
        // for this edge on the wall), certified as it stands.
        let stated = stated.filter(|s| s.surface == *wall_key).map(|s| &s.pcurve);
        let incidence = lane
            .incidence(&spec.carrier, (t0, t1), plane, wall, stated, band)
            .map_err(|e| spline_lane_refusal(e, [plane, wall], &spec.carrier, (t0, t1), band))?;
        record_limb(incidence.on_locus_max);
        record_limb(incidence.hull_sup);
    }

    // ---- Intersection under a shared row (D2's structural selector):
    // each wall's certificate of its own row image, limbs 1 and 2 on
    // that chart (C2). No limb 3: the row is the curve. How two analytic
    // walls meet along it is no part of the certificate. Two spline
    // walls' contact is read over the whole row, by the one reader of an
    // edge's contact (`row_contact`), and as a crease only, by the chart
    // speeds' turn bound, where that reader leaves their class undecided.
    // ----
    if let Resolved::SharedRow { walls } = &resolved {
        let walls = &**walls;
        // An analytic row is read clear of its chart's singular points
        // first: past one, its image certificate reads a chart whose
        // normal the contact reading's premise does not hold on.
        if walls[0].1.spline_chart().is_none() {
            for (key, wall, image) in walls {
                crate::row_contact::row_clear_of_singularities(*key, wall, image, (t0, t1), band)?;
            }
        }
        // A row one wall refuses is judged by the other too.
        let [first, second] = walls;
        let certified = |wall| row_certificate(wall, &spec.carrier, (t0, t1), band);
        let held_a = certified(first).map_err(|judged| {
            match only_names(|| certified(second)) {
                Err(other) => judged.or(other),
                Ok(_) => judged,
            }
            .refused
        })?;
        let held_b = certified(second).map_err(|judged| judged.refused)?;
        for cache in [&held_a, &held_b] {
            let (on_locus, hull) = cache.certificate().limbs();
            max_residual = max_residual.max(on_locus.abs());
            record_limb(hull);
        }
        let [(_, a, image_a), (_, b, image_b)] = walls;
        // Check 4 passes an edge beside a spline wall on its stations where
        // no bound carries them, so two spline walls are read here over the
        // whole row (C2).
        let analytic = |s: &Surface<T>| s.spline_chart().is_none();
        if !(analytic(a) && analytic(b)) {
            let read = crate::row_contact::row_contact(
                [(a, &held_a), (b, &held_b)],
                &spec.carrier,
                (t0, t1),
                extent,
                band,
            );
            let stations = |a, b| {
                crate::edge_nurbs::row_transversality(
                    &spec.carrier,
                    (t0, t1),
                    (a, image_a),
                    (b, image_b),
                    extent,
                    band,
                )
                .map_err(|e| from_plane_nurbs(e.lane()))
            };
            match (read, a.spline_chart(), b.spline_chart()) {
                (Some(Ok(_)), ..) => {}
                // A row the reader leaves undecided: two spline walls'
                // samples refute first, as they do on a row it does not reach.
                (Some(Err(undecided @ CertifyError::Escalated { .. })), Some(a), Some(b)) => {
                    stations(a, b)?;
                    return Err(undecided);
                }
                (Some(Err(refused)), ..) => return Err(refused),
                (None, Some(a), Some(b)) => {
                    stations(a, b)?;
                    // An end that does not certify is NaN, over which no piece
                    // reads a sign.
                    let bracket =
                        |x: T| x.ends().map_or((f64::NAN, f64::NAN), geom_core::Ends::pair);
                    let span = (bracket(t0).0, bracket(t1).1);
                    // A row image moves monotonically along one coordinate
                    // (`description::row_of`, the admission guard), so over a
                    // piece it lies in the hull of its two ends' images,
                    // wherever the row is cut into pieces.
                    let read = |lo: f64, hi: f64| {
                        let (lo_t, hi_t) = (row_cut::<T>(lo), row_cut(hi));
                        let ends = |image: &Pcurve<T>, k: usize| {
                            let at = |t: T| {
                                let p = image.eval(t);
                                bracket(if k == 0 { p.x } else { p.y })
                            };
                            [at(lo_t), at(hi_t)]
                        };
                        crate::ssi::row_piece([
                            ends(image_a, 0),
                            ends(image_a, 1),
                            ends(image_b, 0),
                            ends(image_b, 1),
                        ])
                    };
                    // The bound is of the walls as stored, and it proves no
                    // sign and is asked for none: that the two stored walls
                    // cross along the whole row. The stations above read that
                    // the angle about the edge is a crease at each of them, and
                    // which way it turns is the wedge's to read, whose own
                    // bound is held to the sign its stations read
                    // (`WedgeWalk::covers`).
                    let crossing = crate::ssi::row_crossing((a, b), span, read).map_err(
                        |crate::ssi::RowUnreadable(wall, refusal)| CertifyError::Row {
                            surface: walls[wall].0,
                            refusal: RowRefusal::ChartSpeed(refusal),
                        },
                    )?;
                    row_crossing_verdict(crossing, extent, band)?;
                }
                // One wall analytic: no row of the two is read.
                (None, ..) => return Err(CertifyError::Unimplemented),
            }
        }
    }

    // ---- Intersection under a band's row (C7). On the band it is the
    // fit's own boundary row. On the support the description names, that
    // row is the foot, which the fit's certificate holds within ε of the
    // support, and the description says how the faces meet: nothing here is
    // measured but a sampled read that can refute. Beside any other surface
    // the description says neither, and both are read as they are
    // anywhere. ----
    if let Resolved::BandRow {
        row,
        band: fitted,
        across_key,
        across,
    } = &resolved
    {
        let image = row.image::<T>();
        let cache =
            crate::pcurve_cache::PcurveCache::certify(image, t0, t1, &spec.carrier, fitted, band)
                .map_err(|e| Judged::of_image(row.band(), e).refused)?;
        let (on_locus, hull) = cache.certificate().limbs();
        max_residual = max_residual.max(on_locus.abs());
        record_limb(certified_ends(hull).1);
        let faces = [(row.band(), fitted), (*across_key, across)];
        if crate::DescribedContact::read(*row, faces).is_some() {
            if !crate::DescribedContact::serves(across) {
                return Err(CertifyError::Row {
                    surface: *across_key,
                    refusal: RowRefusal::UnservedSupport(across.kind()),
                });
            }
            stated_analytic_read(spec, across, band)?;
        } else {
            // A spline surface that is not the named support has no lane
            // that bounds the row's distance from it.
            if !crate::edge_nurbs::is_analytic(across) {
                return Err(CertifyError::Row {
                    surface: *across_key,
                    refusal: RowRefusal::NotTheSupport,
                });
            }
            let bound = analytic_chart_bound(spec, across, band, |c, w, s, b| {
                crate::pcurve_cache::limb2_offset_sup(
                    c,
                    w,
                    s,
                    crate::pcurve_cache::Limb2Locus::Face,
                    b,
                )
            })?;
            if let Some(bound) = bound {
                record_limb(bound);
            }
            let face = |surface| crate::SideFace {
                surface,
                sense: crate::FaceSense::ALONG,
            };
            let walk =
                crate::WedgeWalk::along_edge(face(fitted), face(across), &spec.carrier, t0, t1)
                    .on_charts(Some(crate::SideImage::of_edge(cache)), None)
                    .bounded_by(Some(lane));
            let side = geom_core::k_stats::Role::Check;
            match crate::edge_wedge_over_as(&walk, reach, band, side) {
                crate::WedgeVerdict::Crease { .. } => {}
                crate::WedgeVerdict::InBand(e) => {
                    return Err(CertifyError::Escalated {
                        check: CertCheck::Transversality,
                        sample: e.station().unwrap_or(NOT_A_SAMPLE),
                        cause: e.diag(),
                    });
                }
                crate::WedgeVerdict::Seam { .. }
                | crate::WedgeVerdict::End { .. }
                | crate::WedgeVerdict::Lamina
                | crate::WedgeVerdict::Mixed(_) => {
                    return Err(CertifyError::Row {
                        surface: *across_key,
                        refusal: RowRefusal::NotTheSupport,
                    });
                }
            }
        }
    }

    // ---- Intersection of two analytic surfaces: C2's limbs, through
    // the lane, which holds certification arithmetic — the carrier's
    // distance from each operand over the edge's interval for every
    // kind, and the uniqueness tube over it for a spline. A spline
    // operand's pair is the NURBS pairs' lane above, whose limbs are
    // its own. ----
    let locus = match &resolved {
        Resolved::Intersection {
            surfs: [named1, named2],
            ..
        }
        | Resolved::PlanesLine {
            surfs: [named1, named2],
            ..
        } => {
            // The limbs read the pair by kind, and as named between two
            // of one kind; a certificate covers its pair in either order.
            // A key goes with its surface, and so with its distance.
            let [(key1, surf1), (key2, surf2)] = if named2.1.kind() < named1.1.kind() {
                [named2, named1]
            } else {
                [named1, named2]
            };
            let (locus, [off1, off2]) = LocusCertificate::of_edge(
                &kept.loci,
                (stored, &spec.carrier),
                (t0, t1),
                [surf1, surf2],
                band,
                lane,
            )
            .map_err(CertifyError::AnalyticRung3)?;
            carrier_off = Some([(*key1, off1), (*key2, off2)]);
            Some(locus)
        }
        // A stated line of a spline chart keeps the proof of the section it
        // is a chord of, for the edge restated as that section's
        // `Intersection` once its two faces are its own.
        Resolved::Chart { surface, .. } => (kept.loci.iter())
            .find(|held| held.holds_on(surface, stored, (t0, t1)))
            .map(|held| (*held).clone()),
        _ => spline_locus,
    };

    // ---- Intersection of two analytic surfaces: the samples and the
    // limbs above refute; the one reading of the faces' contact over the
    // whole edge establishes the crease (C7, `edge_contact`). ----
    if let Resolved::Intersection {
        surfs: [(_, surf1), (_, surf2)],
        ..
    } = &resolved
    {
        contact = edge_contact(
            &kept.contacts,
            [surf1, surf2],
            &spec.carrier,
            (t0, t1),
            false,
            reach,
            band,
        )?;
    }

    // ---- A line in two planes: each image, against its own plane and the
    // carrier. One that the door draws is the carrier's own foot, which
    // stands off it by the height that check 4 reads. Where a held
    // certificate drew it on these planes it is that still, though at a box
    // the two enclosures, compared, read as far apart as they are wide. ----
    let drawn = match (&resolved, canonical.shared_row()) {
        (
            Resolved::PlanesLine {
                surfs,
                line: PlanesLine::Stated,
            },
            Some((_, row)),
        ) => {
            let planes = surfs.each_ref().map(|(_, plane)| plane);
            let images = row.images();
            let drawn = kept.drawn.iter().any(|held| {
                held.covers(&spec.carrier, (t0, t1), planes, band)
                    && planes.into_iter().zip(images).all(|(plane, image)| {
                        crate::pcurve_cache::is_line_on_plane(image, &spec.carrier, plane)
                    })
            });
            for ((key, plane), image) in surfs.iter().zip(images) {
                for t in [t0, t1] {
                    let miss = crate::pcurve_cache::line_image_miss(image, &spec.carrier, plane, t)
                        .ok_or(CertifyError::Unimplemented)?;
                    max_residual = max_residual.max(miss.value());
                    let check = crate::pcurve_cache::PcurveCheck::MapResidual;
                    let read = geom_core::k_stats::sealed(|| {
                        decide_reported(CertifyRead::PlaneImage, miss, band)
                    })
                    .splice_where(|read| read.is_ok() || !drawn);
                    let refusal = match read {
                        Ok(Decided {
                            sign: Sign::Zero, ..
                        }) => continue,
                        Err(_) if drawn => continue,
                        Ok(_) => RowRefusal::Image(Some(check)),
                        Err(e) => RowRefusal::ImageEscalated {
                            check,
                            cause: e.erased(),
                        },
                    };
                    return Err(CertifyError::Row {
                        surface: *key,
                        refusal,
                    });
                }
            }
            drawn
        }
        _ => matches!(resolved, Resolved::PlanesLine { .. }),
    };

    // ---- Check 5: witness residuals + mid-parameter pin
    // (Intersection and TangentIntersection; see the check-sequence
    // docs for the witness contract: the witness IS the edge's
    // mid-parameter point). ----
    if let Resolved::Intersection {
        surfs: [(k1, surf1), (k2, surf2)],
        witness,
    }
    | Resolved::PlanesLine {
        surfs: [(k1, surf1), (k2, surf2)],
        line: PlanesLine::Through(witness),
    }
    | Resolved::Tangent {
        surfs: [(k1, surf1), (k2, surf2)],
        witness,
    } = &resolved
    {
        check_residual(
            CertifyRead::WitnessOnSurface1,
            CertCheck::WitnessSurfaceResidual { surface: *k1 },
            NOT_A_SAMPLE,
            Margin::of(implicit_residual(surf1, *witness)),
            band,
            &mut max_residual,
        )?;
        check_residual(
            CertifyRead::WitnessOnSurface2,
            CertCheck::WitnessSurfaceResidual { surface: *k2 },
            NOT_A_SAMPLE,
            Margin::of(implicit_residual(surf2, *witness)),
            band,
            &mut max_residual,
        )?;
        let mid = spec.carrier.mid_point(t0, t1);
        check_residual(
            CertifyRead::WitnessAtMid,
            CertCheck::WitnessMidpoint,
            (CERT_SAMPLES - 1) / 2,
            Margin::of(mid.distance(*witness)),
            band,
            &mut max_residual,
        )?;
    }

    // The residual × NURBS witness: the partner's side is the same
    // closed-form residual the analytic arm checks; the wall side is
    // discharged by the lane's own schedule, which contains the
    // mid-parameter exactly (`PXN_FIT_SAMPLES` is odd). The
    // mid-parameter pin is unchanged — the witness contract does not
    // move at this rung.
    // Two charts: both sides are discharged by the lane's schedule, and
    // the mid-parameter pin is the same.
    if let Resolved::PairNurbs { witness, .. } = &resolved {
        let mid = spec.carrier.mid_point(t0, t1);
        check_residual(
            CertifyRead::WitnessAtMid,
            CertCheck::WitnessMidpoint,
            (CERT_SAMPLES - 1) / 2,
            Margin::of(mid.distance(*witness)),
            band,
            &mut max_residual,
        )?;
    }

    if let Resolved::ResidualNurbs {
        partner_key,
        partner,
        witness,
        ..
    } = &resolved
    {
        check_residual(
            CertifyRead::WitnessOnSurface1,
            CertCheck::WitnessSurfaceResidual {
                surface: *partner_key,
            },
            NOT_A_SAMPLE,
            Margin::of(implicit_residual(partner, *witness)),
            band,
            &mut max_residual,
        )?;
        let mid = spec.carrier.mid_point(t0, t1);
        check_residual(
            CertifyRead::WitnessAtMid,
            CertCheck::WitnessMidpoint,
            (CERT_SAMPLES - 1) / 2,
            Margin::of(mid.distance(*witness)),
            band,
            &mut max_residual,
        )?;
    }

    Ok(Certificate {
        samples: CERT_SAMPLES,
        max_residual,
        limb_sup,
        ends,
        carrier_off,
        locus,
        drawn,
        contact,
    })
}

/// How a spec says which line of two planes its edge is. A construction
/// holds keys, and not the planes, so it can't always tell that its edge is
/// one: a witness there asks the door for the carrier's own line, as a chart
/// image that is not stated does, and the door stores the row.
enum PlanesLine<T: Real> {
    /// The carrier, whose middle is this point.
    Through(Point3<T>),
    /// The line whose image in each plane the spec states.
    Stated,
}

/// A wall of a shared row: its key, its surface and its row image.
type RowWall<T> = (SurfaceKey, Surface<T>, Pcurve<T>);

// The pair's two surfaces resolved, in key order: the checks run
// in that order and each names its surface by key.
enum Resolved<T: Real> {
    Intersection {
        surfs: [(SurfaceKey, Surface<T>); 2],
        witness: Point3<T>,
    },
    /// A line in two planes: a closed form, so what is stored is its image
    /// in each ([`PlanesLine`]), at whatever angle the two meet.
    PlanesLine {
        surfs: [(SurfaceKey, Surface<T>); 2],
        line: PlanesLine<T>,
    },
    Tangent {
        surfs: [(SurfaceKey, Surface<T>); 2],
        witness: Point3<T>,
    },
    /// D2's conventional pair: incidence on both surfaces, metered
    /// as `Intersection` meters it, and the declaration's meter as
    /// on [`Resolved::Chart`].
    OnPair {
        surfs: [(SurfaceKey, Surface<T>); 2],
        declared: Option<crate::mapped::MappedCurve<T>>,
    },
    /// D2's conventional pair on a PLANE and a spline chart (a
    /// described NURBS wall, or an `Approx` one's fit): the lane's
    /// incidence on both over the whole span, and the declaration's
    /// meter at each sample as on [`Resolved::OnPair`].
    OnPairNurbs {
        plane: Surface<T>,
        wall_key: SurfaceKey,
        wall: Surface<T>,
        declared: Option<crate::mapped::MappedCurve<T>>,
    },
    /// D3's fenced scaffolding door: a pushforward standing in
    /// as a description while the edge is TRANSIENT.
    Scaffold(crate::mapped::MappedCurve<T>),
    /// U2's ONE conventional form: the chart, its arena key, and
    /// the chart-image data the pcurve is minted from (D4 — the
    /// mint runs after the interval checks, so a degenerate span
    /// still refuses in its own order).
    Chart {
        surface: Surface<T>,
        key: SurfaceKey,
        /// `Some` for an image the CONSTRUCTION states (D4:
        /// spline charts take the image from the caller, which
        /// every iso constructor already knows, and a
        /// re-certification restates the image the edge already
        /// carries); `None` for an analytic chart, whose image is
        /// minted here through [`crate::chart_pcurve`].
        image: Option<Box<Pcurve<T>>>,
        /// D1's wrap edge ([`ChartCurve::wrap`]).
        wrap: bool,
        /// U2 Q3's authority payload, carried here for ONE reason: so
        /// the meter that used to run on it still runs. No ending
        /// reads it (D3: provenance only).
        ///
        /// Pre-collapse a declared locus WAS the description and
        /// took the scaffolding arm, whose
        /// `CertifyRead::MappedSource` residual ran on every
        /// certify. The collapse moved the payload out of the
        /// description and left the meter behind on an arm the
        /// payload no longer takes — so a declaration could be
        /// arbitrarily false and nothing said so (measured by R1:
        /// a placement ~1000 units off the body certified clean
        /// and passed tier 3). This is the SAME check, the same
        /// `CertCheck::MappedSource`, the same quantity and the
        /// same predicate name, following the datum to where it
        /// now lives — not a new predicate.
        declared: Option<crate::mapped::MappedCurve<T>>,
    },
    /// `Intersection` of a residual partner (a plane, sphere, cylinder,
    /// cone or torus) and a described NURBS wall or a fitted one: the
    /// declare-and-check lane's shape, with the lane that derives its
    /// limbs. `wall` has a spline chart.
    ResidualNurbs {
        partner_key: SurfaceKey,
        partner: Surface<T>,
        wall: Surface<T>,
        witness: Point3<T>,
    },
    /// `Intersection` under a shared row: each wall, its key and its
    /// row image, in key order.
    SharedRow { walls: Box<[RowWall<T>; 2]> },
    /// `Intersection` under a band's row: the band, and the surface across
    /// from it with its key.
    BandRow {
        row: crate::BandRow,
        band: Surface<T>,
        across_key: SurfaceKey,
        across: Surface<T>,
    },
    /// `Intersection` of two spline charts, each described or
    /// fitted: the same lane's NURBS × NURBS limbs.
    PairNurbs {
        a: Surface<T>,
        b: Surface<T>,
        witness: Point3<T>,
    },
}

/// The NURBS × NURBS pairing: two charts each a described NURBS
/// surface or a fit ([`Surface::spline_chart`]).
fn nurbs_pair<T: Real>(
    pair: SurfacePair,
    surfaces: &impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
) -> Option<(Surface<T>, Surface<T>)> {
    let [k1, k2] = pair.keys();
    let (a, b) = (surfaces(k1).ok()?, surfaces(k2).ok()?);
    let chart = |s: &Surface<T>| s.spline_chart().is_some();
    (chart(&a) && chart(&b)).then_some((a, b))
}

/// The plane × NURBS pairing: exactly one PLANE (returned with its
/// key) and exactly one NURBS wall, or one
/// fitted (`Approx`) wall, which is its fit here
/// ([`Surface::spline_chart`]): the fit's distance from its description
/// is the face's claim, re-derived per face at rest, and the edge's
/// limbs are measured against the fit alone.
///
/// `None` for every other pair, which then takes the analytic path and
/// its existing refusals verbatim.
fn plane_nurbs_pair<T: Real>(
    pair: SurfacePair,
    surfaces: &impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
) -> Option<(SurfaceKey, Surface<T>, SurfaceKey, Surface<T>)> {
    partner_nurbs_pair(pair, surfaces, |s| matches!(s, Surface::Plane { .. }))
}

/// The residual × NURBS pairing of an `Intersection`: [`plane_nurbs_pair`]
/// with the partner any the lane's door reads
/// (`edge_nurbs::is_residual_partner`: a plane, sphere, cylinder,
/// cone or torus).
fn residual_nurbs_pair<T: Real>(
    pair: SurfacePair,
    surfaces: &impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
) -> Option<(SurfaceKey, Surface<T>, SurfaceKey, Surface<T>)> {
    partner_nurbs_pair(pair, surfaces, crate::edge_nurbs::is_residual_partner)
}

/// Exactly one surface of `pair` a `partner` (returned with its key) and
/// the other a wall with a spline chart.
fn partner_nurbs_pair<T: Real>(
    pair: SurfacePair,
    surfaces: &impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
    partner: impl Fn(&Surface<T>) -> bool,
) -> Option<(SurfaceKey, Surface<T>, SurfaceKey, Surface<T>)> {
    pair.keys().into_iter().find_map(|k| {
        let analytic = surfaces(k).ok().filter(|s| partner(s))?;
        let other_key = pair.other(k)?;
        let other = surfaces(other_key)
            .ok()
            .filter(|s| s.spline_chart().is_some())?;
        Some((k, analytic, other_key, other))
    })
}

/// **The lane's WIRING** — the rows that say which free function
/// [`NurbsLane::certified`]'s one field holds, rather than what that
/// function answered.
///
/// Why a wiring row compares pointers rather than outputs:
/// `crates/topo/tests/certified_enclosure_impl_census.rs`'s module doc.
/// The helper is instantiated once per certifying scalar, and that
/// census counts the instantiations against the tree's
/// `CertifiedEnclosure` impls.
/// [`SplineFoot::carrier_foot`]'s seed is what picks the foot: a point
/// moved along a carrier is read on the branch it was moved from, not
/// wherever a fixed start converges.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod foot_rows {
    use geom::NurbsCurve3;
    use geom_core::Point3;
    use geom_core::spline::KnotVector;

    use super::SplineFoot;

    /// A U-shaped cubic, `x = 6t(1 − t)`, `y = 3t² − 2t³`. The distance
    /// from its point at `t = 0.9`, `(0.54, 0.972)`, has a second local
    /// minimum near `t = 0.1` on the lower leg, about 0.94 m away, which
    /// is where Newton seeded at the domain start converges.
    #[test]
    fn the_seed_decides_which_stationary_point_is_the_foot() {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(2.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
        ];
        let carrier = NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap();
        let target = carrier.eval(0.9);
        let foot = SplineFoot::<f64>::certified();
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let at = |seed: f64| match foot.carrier_foot(
            &carrier,
            target,
            seed,
            band,
            geom_core::tolerance::SESSION_BOX_EXTENT,
        ) {
            Ok(super::SplineFootAt::Admitted { t, .. }) => (t, (carrier.eval(t) - target).norm()),
            other => panic!("an admitted foot from {seed}: {other:?}"),
        };
        let (t, gap) = at(0.85);
        assert!(
            (t - 0.9).abs() < 1e-9 && gap < 1e-9,
            "seeded at the old parameter 0.85 the foot is the point itself, got t = {t} at {gap} m"
        );
        let (t, gap) = at(0.0);
        assert!(
            t < 0.3 && gap > 0.5,
            "seeded at the domain start the foot is the lower leg's minimum, got t = {t} at {gap} m"
        );
    }
}

#[cfg(test)]
mod wiring_rows {
    use super::{NurbsLane, SplineFoot};

    /// `Ok(())` when the fields hold the lane's certified functions;
    /// otherwise the first wrong field's name.
    // bounds: lane-split — M7-8's 2026-09-02 amendment, the lane split as a BOUND: the wiring row
    // forming NurbsLane::certified, restating its bound in a cfg(test) module
    fn holds_the_certified_nurbs_lane<T: geom_core::Certifies + geom_core::CertifiedBounds>()
    -> Result<(), &'static str> {
        let lane = NurbsLane::<T>::certified();
        if !std::ptr::fn_addr_eq(
            lane.spline_door,
            crate::edge_nurbs::spline_door::<T> as super::SplineDoor<T>,
        ) {
            return Err("spline_door is not `edge_nurbs::spline_door`");
        }
        if !std::ptr::fn_addr_eq(
            lane.spline_limbs,
            crate::edge_nurbs::spline_limbs::<T> as fn(_, _, _, _, _, _) -> _,
        ) {
            return Err("spline_limbs is not `edge_nurbs::spline_limbs`");
        }
        if !std::ptr::fn_addr_eq(
            lane.spline_crossing,
            crate::edge_nurbs::spline_crossing::<T> as fn(_, _, _, _, _) -> _,
        ) {
            return Err("spline_crossing is not `edge_nurbs::spline_crossing`");
        }
        if !std::ptr::fn_addr_eq(
            lane.spline_face,
            NurbsLane::<T>::spline_face_meetings as fn(_, _, _, _, _) -> _,
        ) {
            return Err("spline_face is not `NurbsLane::spline_face_meetings`");
        }
        if !std::ptr::fn_addr_eq(
            lane.analytic_limbs,
            crate::edge_nurbs::analytic_edge_limbs::<T> as fn(_, _, _, _, _) -> _,
        ) {
            return Err("analytic_limbs is not `edge_nurbs::analytic_edge_limbs`");
        }
        if !std::ptr::fn_addr_eq(
            lane.tangent_witness,
            crate::edge_nurbs::tangent_witness_limb::<T> as fn(_, _, _, _) -> _,
        ) {
            return Err("tangent_witness is not `edge_nurbs::tangent_witness_limb`");
        }
        if !std::ptr::fn_addr_eq(
            lane.tangent_touch,
            crate::edge_nurbs::tangent_touch_limb::<T> as fn(_, _, _, _) -> _,
        ) {
            return Err("tangent_touch is not `edge_nurbs::tangent_touch_limb`");
        }
        if !std::ptr::fn_addr_eq(
            lane.incidence,
            crate::edge_nurbs::plane_nurbs_incidence::<T> as fn(_, _, _, _, _, _) -> _,
        ) {
            return Err("incidence is not `edge_nurbs::plane_nurbs_incidence`");
        }
        if !std::ptr::fn_addr_eq(
            lane.surface_foot,
            NurbsLane::<T>::certified_surface_foot as fn(_, _, _) -> _,
        ) {
            return Err("surface_foot is not `NurbsLane::certified_surface_foot`");
        }
        if !std::ptr::fn_addr_eq(
            lane.chart_arm,
            NurbsLane::<T>::certified_chart_arm as fn(_, _, _) -> _,
        ) {
            return Err("chart_arm is not `NurbsLane::certified_chart_arm`");
        }
        Ok(())
    }

    #[test]
    fn f64_is_wired_to_the_certified_nurbs_lane() {
        assert_eq!(
            holds_the_certified_nurbs_lane::<f64>(),
            Ok(()),
            "`NurbsLane::<f64>::certified()` holds something other than `spline_door`, `spline_limbs`, `spline_crossing`, `plane_nurbs_incidence`, `analytic_edge_limbs`, `tangent_witness_limb`, `tangent_touch_limb`, `project` and `certified_chart_arm`"
        );
    }

    /// The symbolic tier holds the base scalar's lane: the same body,
    /// instantiated at `Sym<f64>`.
    #[test]
    fn sym_over_f64_is_wired_to_the_certified_nurbs_lane() {
        assert_eq!(
            holds_the_certified_nurbs_lane::<geom_core::Sym<f64>>(),
            Ok(()),
            "`NurbsLane::<Sym<f64>>::certified()` holds something other than its routines"
        );
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_is_wired_to_the_certified_nurbs_lane() {
        assert_eq!(
            holds_the_certified_nurbs_lane::<geom_core::Probe>(),
            Ok(()),
            "`NurbsLane::<Probe>::certified()` holds something other than its routines"
        );
    }

    #[test]
    fn interval_is_wired_to_the_certified_nurbs_lane() {
        assert_eq!(
            holds_the_certified_nurbs_lane::<geom_core::interval::Interval>(),
            Ok(()),
            "`NurbsLane::<Interval>::certified()` holds something other than its routines"
        );
    }

    /// `Ok(())` when the foot holds `SplineFoot::seeded_foot`.
    // bounds: lane-split — M7-8's 2026-09-02 amendment, the lane split as a BOUND: the wiring row
    // forming SplineFoot's constructor, restating its bound
    fn holds_the_certified_spline_foot<
        T: geom_core::CertifiedBounds + geom_core::Certifies + geom::StoresFoot,
    >() -> Result<(), &'static str> {
        let foot = SplineFoot::<T>::certified();
        if !std::ptr::fn_addr_eq(
            foot.foot,
            SplineFoot::<T>::seeded_foot as fn(_, _, _, _) -> _,
        ) {
            return Err("foot is not `SplineFoot::seeded_foot`");
        }
        Ok(())
    }

    #[test]
    fn f64_is_wired_to_the_certified_spline_foot() {
        assert_eq!(holds_the_certified_spline_foot::<f64>(), Ok(()));
    }

    #[test]
    fn sym_over_f64_is_wired_to_the_certified_spline_foot() {
        assert_eq!(
            holds_the_certified_spline_foot::<geom_core::Sym<f64>>(),
            Ok(())
        );
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_is_wired_to_the_certified_spline_foot() {
        assert_eq!(
            holds_the_certified_spline_foot::<geom_core::Probe>(),
            Ok(())
        );
    }

    #[test]
    fn interval_is_wired_to_the_certified_spline_foot() {
        assert_eq!(
            holds_the_certified_spline_foot::<geom_core::interval::Interval>(),
            Ok(())
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::Tol;
    use geom_core::spline::KnotVector;
    use geom_core::{
        Affine3, Arc2, DAMAGED_FILE_ENDING, KERNEL_DEFECT_ENDING, KERNEL_LIMIT_RECOURSE,
        KERNEL_OR_FILE_DEFECT_ENDING, Point2, Vec3,
    };
    use geom_core::{FileCoincidence, MarginDiag};

    use crate::recourse::Reading;

    use crate::mapped::{MappedCurve, MappedSource, SketchSegment};

    use super::*;

    /// **What shows more ends an edge, whichever was read first** ([`Judged`]):
    /// off a surface, a definite refusal, in band of a surface, and last a
    /// refusal that shows nothing, an incidence read that stopped at its caps
    /// or straddles the band's edge among them.
    #[test]
    fn the_strongest_thing_shown_ends_an_edge() {
        use crate::edge_nurbs::{ArcRimRefusal, PlaneNurbsRefusal};
        use crate::pcurve_cache::PcurveCheck;
        use crate::{IncidenceRefusal, SsiLimb};
        let band = Band::linear(Tol::witness()).unwrap();
        let middle = 0.5 * (band.zero() + band.escalate());
        let reading = |m| {
            geom_core::k_stats::decide(
                CertifyRead::TangentGapHullSup,
                geom_core::Margin::of(m),
                band,
            )
        };
        let undecided = |m: geom_core::Interval| match reading(m) {
            Err(cause) => cause.erased(),
            Ok(sign) => panic!("undecided: {sign:?}"),
        };
        let within = undecided(geom_core::Interval::from_f64(middle));
        let straddling = undecided(geom_core::Interval::from_bounds(
            middle,
            2.0 * band.escalate(),
        ));
        let miss = MarginDiag::value(0.5);
        let read =
            |read| Judged::of_image(SurfaceKey::default(), PcurveCertifyError::Incidence(read));
        let limb = |limb| PlaneNurbsRefusal::Limb { limb, margin: miss };
        let rim = |limb| {
            PlaneNurbsRefusal::ArcRim(ArcRimRefusal {
                iso: Some(PcurveCheck::MapResidual),
                read: None,
                limb,
                bound: miss,
            })
        };
        let off = || {
            read(IncidenceRefusal::off_chart(
                geom::SurfaceKind::Nurbs,
                geom::CurveKind::Nurbs,
                "off",
                Some(crate::OffMargin::Past(miss)),
            ))
        };
        let unproved = [
            Judged::of_lane(limb(SsiLimb::HullSupChart)),
            Judged::of_lane(limb(SsiLimb::HullValueChart)),
            Judged::of_lane(rim(SsiLimb::HullSupChart)),
            read(IncidenceRefusal::undecided(0, straddling)),
            read(IncidenceRefusal::unsettled(within)),
        ];
        let in_band = || read(IncidenceRefusal::undecided(0, within));
        let refused = || Judged::of_lane(rim(SsiLimb::OnLocus));
        assert_eq!(Judged::of_lane(limb(SsiLimb::OnLocus)).shows, Shows::Off);
        for judged in unproved {
            assert_eq!(judged.shows, Shows::Unproved, "{:?}", judged.refused);
        }
        let bound = || Judged::of_lane(limb(SsiLimb::HullSupChart));
        for (shows, ended) in [
            (
                Shows::InBand,
                [in_band().or(bound()), bound().or(in_band())],
            ),
            (
                Shows::Refused,
                [refused().or(in_band()), in_band().or(refused())],
            ),
            (Shows::Off, [off().or(refused()), refused().or(off())]),
        ] {
            assert_eq!(ended.map(|judged| judged.shows), [shows; 2]);
        }
    }

    /// **A minted edge has one constructor** (`MintedEdge::minted`): the
    /// source builds a `MintedEdge` value in one place, so every edge's
    /// read spec, turn, resolution and canonical description come from
    /// one mint. Red under a second literal, in a `MintedEdge` impl
    /// (`Self { .. }`) or anywhere else (`MintedEdge { .. }`).
    #[test]
    fn a_minted_edge_has_one_constructor() {
        let code = test_utils::source::code_only(include_str!("certify.rs"));
        let mut sites: Vec<usize> = code
            .match_indices("MintedEdge {")
            .map(|(at, _)| at)
            .collect();
        let mut impls = 0;
        for (at, header) in code.match_indices("> MintedEdge<T> {") {
            impls += 1;
            let open = at + header.len() - 1;
            let close = test_utils::source::balanced_end(&code, open).expect("an impl closes");
            // A `Self { .. }` followed by `=` is a pattern (`let`, `if
            // let`, a match arm), not a literal.
            sites.extend(
                code[open..close]
                    .match_indices("Self {")
                    .map(|(k, _)| open + k)
                    .filter(|&k| {
                        let brace = k + "Self ".len();
                        test_utils::source::balanced_end(&code, brace)
                            .is_none_or(|end| !code[end + 1..].trim_start().starts_with('='))
                    }),
            );
        }
        assert!(impls >= 2, "the walk found {impls} `MintedEdge` impls");
        assert_eq!(
            sites.len(),
            1,
            "`MintedEdge` literals at byte offsets {sites:?}"
        );
        let minted = code.find("fn minted(").expect("the mint's constructor");
        assert!(
            sites[0] > minted && !code[minted..sites[0]].contains("\n    fn "),
            "the one literal is `MintedEdge::minted`'s"
        );
    }

    /// **A carrier's image out of its rounds is that cap at both doors**, a
    /// stated edge's and a minted one's: the kernel's limit, with the cap's
    /// token, and never a lane "not yet" written, which a carrier off the
    /// wall is at the stated door.
    #[test]
    fn a_wall_image_out_of_its_rounds_is_that_cap_at_both_doors() {
        use geom_core::ladder::Refusal;
        use geom_core::work::{Allowed, Cap, Counted};
        const CAP: Cap = Cap::new(
            &Counted {
                name: "a_rows_rounds",
                unit: "rounds",
            },
            4,
        );
        let spent = Allowed::fixed(CAP).ran_out(4);
        let wall = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let line = Curve3::Line(geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::along(Vec3::unit_x()),
        });
        let stop = || PcurveCertifyError::WallImage(crate::WallImageStop::Spent(spent));
        for e in [
            stated_refusal(stop(), &wall, &line),
            mint_refusal(stop(), &wall, &line),
        ] {
            assert!(
                matches!(e, CertifyError::ImageSpent { out, .. } if out == spent),
                "{e:?}"
            );
            assert!(matches!(
                e.standing(Reading::Build),
                Some(Ok(Refusal::Unsettled))
            ));
            let text = e.render(Reading::Build);
            assert!(
                text.ends_with(KERNEL_LIMIT_RECOURSE)
                    && text.contains("the kernel's bound of 4 rounds ran out"),
                "{text}"
            );
        }
        let off = PcurveCertifyError::WallImage(crate::WallImageStop::AmbiguousBranch {
            t: 0.0,
            apart: 1.0,
        });
        assert!(matches!(
            stated_refusal(off, &wall, &line),
            CertifyError::NoGeneralLane { .. }
        ));
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn eps() -> f64 {
        Tol::witness().get().eps
    }

    /// The one schedule's ends are the interval's own bits on an
    /// interval where the computed last sample misses `t₁` by an ulp,
    /// and the chart image's 33-point schedule passes through every
    /// certification sample bit for bit — the superset limb 1
    /// re-projects on.
    #[test]
    fn the_schedule_assigns_its_ends_and_the_image_schedule_contains_the_certificates() {
        let (t0, t1) = (0.3_f64, 0.9_f64);
        let computed = t0 + (t1 - t0) * 1.0;
        assert_ne!(computed.to_bits(), t1.to_bits(), "the fixture must miss t1");
        let fit = crate::edge_nurbs::PXN_FIT_SAMPLES;
        let stride = (fit - 1) / (CERT_SAMPLES - 1);
        for k in 0..CERT_SAMPLES {
            let cert = sample_param(t0, t1, k);
            let image = schedule_param(t0, t1, k * stride, fit);
            assert_eq!(
                cert.to_bits(),
                image.to_bits(),
                "sample {k}: {cert} vs {image}"
            );
        }
        assert_eq!(sample_param(t0, t1, 0).to_bits(), t0.to_bits(), "first end");
        assert_eq!(
            sample_param(t0, t1, CERT_SAMPLES - 1).to_bits(),
            t1.to_bits(),
            "last end"
        );
    }

    /// The middle station of every odd schedule is the parameter
    /// [`Curve3::mid_point`] evaluates at, bit for bit, on an interval
    /// where the uniform spelling `t₀ + (t₁ − t₀)·½` lands an ulp away.
    #[test]
    fn the_middle_station_is_the_edges_mid_param() {
        let (t0, t1) = (0.3_f64, 0.9_f64);
        let mid = geom::mid_param(t0, t1);
        let uniform = t0 + (t1 - t0) * 0.5;
        assert_ne!(
            mid.to_bits(),
            uniform.to_bits(),
            "the fixture must split the spellings"
        );
        for samples in [CERT_SAMPLES, crate::edge_nurbs::PXN_FIT_SAMPLES] {
            let station = schedule_param(t0, t1, (samples - 1) / 2, samples);
            assert_eq!(
                station.to_bits(),
                mid.to_bits(),
                "{samples}-point schedule: middle station {station} vs mid_param {mid}"
            );
        }
    }

    /// Every member of the residual taxonomy, for the two censuses
    /// below. Held total against the enum by
    /// [`all_is_the_whole_taxonomy`]'s compile-time visit, not by
    /// review.
    fn all_checks() -> [CertCheck; 33] {
        let surface = SurfaceKey::default();
        [
            CertCheck::ParamSpan,
            CertCheck::ParamSpanMeter,
            CertCheck::ParamWinding,
            CertCheck::ImageSpan,
            CertCheck::EndpointStart,
            CertCheck::EndpointEnd,
            CertCheck::SurfaceResidual { surface },
            CertCheck::WitnessSurfaceResidual { surface },
            CertCheck::WitnessMidpoint,
            CertCheck::Transversality,
            CertCheck::TransversalityTube,
            CertCheck::TransversalityArm,
            CertCheck::TangentPlanes,
            CertCheck::TangentParallel,
            CertCheck::TangentGap,
            CertCheck::TangentSecondOrder,
            CertCheck::TangentHull,
            CertCheck::TangentTube,
            CertCheck::MappedSource,
            CertCheck::ChartImage,
            CertCheck::ChartClass,
            CertCheck::ChartIncidence,
            CertCheck::GeneralLane,
            CertCheck::ChartResidual,
            CertCheck::StatedImage,
            CertCheck::PlaneNurbsOnLocus,
            CertCheck::PlaneNurbsHull,
            CertCheck::PlaneNurbsHullValue,
            CertCheck::AnalyticBreakResidual,
            CertCheck::AnalyticHull,
            CertCheck::PlaneNurbsReportedTransversality,
            CertCheck::PlaneNurbsChartSpeed,
            CertCheck::PlaneNurbsChartSpeedBound,
        ]
    }

    /// **[`all_checks`] is the WHOLE taxonomy**, pinned against a
    /// compile-time visit rather than reviewed.
    ///
    /// The match below is exhaustive with no wildcard, so a check added
    /// to [`CertCheck`] makes this file fail to compile until it is
    /// visited here, and every arm names the same total, so visiting it
    /// means writing the new count — which then reds until
    /// [`all_checks`] has grown too.
    ///
    /// The no-repeats half is what makes the count a census: with every
    /// entry distinct, a `len` equal to the number of rows means the
    /// list holds each of them exactly once.
    #[test]
    fn all_is_the_whole_taxonomy() {
        let rows = match CertCheck::ParamSpan {
            CertCheck::ParamSpan => 33,
            CertCheck::ParamSpanMeter => 33,
            CertCheck::ParamWinding => 33,
            CertCheck::ImageSpan => 33,
            CertCheck::EndpointStart => 33,
            CertCheck::EndpointEnd => 33,
            CertCheck::SurfaceResidual { .. } => 33,
            CertCheck::WitnessSurfaceResidual { .. } => 33,
            CertCheck::WitnessMidpoint => 33,
            CertCheck::Transversality => 33,
            CertCheck::TransversalityTube => 33,
            CertCheck::TransversalityArm => 33,
            CertCheck::TangentPlanes => 33,
            CertCheck::TangentParallel => 33,
            CertCheck::TangentGap => 33,
            CertCheck::TangentSecondOrder => 33,
            CertCheck::TangentHull => 33,
            CertCheck::TangentTube => 33,
            CertCheck::MappedSource => 33,
            CertCheck::ChartImage => 33,
            CertCheck::ChartClass => 33,
            CertCheck::ChartIncidence => 33,
            CertCheck::GeneralLane => 33,
            CertCheck::ChartResidual => 33,
            CertCheck::StatedImage => 33,
            CertCheck::PlaneNurbsOnLocus => 33,
            CertCheck::PlaneNurbsHull => 33,
            CertCheck::PlaneNurbsHullValue => 33,
            CertCheck::AnalyticBreakResidual => 33,
            CertCheck::AnalyticHull => 33,
            CertCheck::PlaneNurbsReportedTransversality => 33,
            CertCheck::PlaneNurbsChartSpeed => 33,
            CertCheck::PlaneNurbsChartSpeedBound => 33,
        };
        for (i, check) in all_checks().iter().enumerate() {
            assert!(
                !all_checks()[..i].contains(check),
                "{check:?} appears twice in all_checks()"
            );
        }
        assert_eq!(
            all_checks().len(),
            rows,
            "all_checks() has drifted from the taxonomy — it holds {} rows, the taxonomy has \
             {rows}",
            all_checks().len()
        );
    }

    /// **Every check says itself by one phrase no other check says, and
    /// no check's phrase is its variant identifier.**
    ///
    /// The `Display` arms are an exhaustive match, so the words cannot
    /// fall BEHIND the taxonomy — a check without a word does not
    /// compile. What hand-written phrases CAN do is collide,
    /// and several of these are one token apart by design (the
    /// carrier's residual against the witness point's), so a literal copied onto a neighbouring row is the
    /// live failure mode, and a refusal naming a phrase two checks
    /// share cannot say which check refused.
    ///
    /// The second half is what tells the word apart from `Debug` at run
    /// time, and it is the row a bug breaks: the phrase is what a
    /// person would write, never the taxonomy's coordinate for the
    /// check, so a `Display` deleted, forwarded to `Debug`, or written
    /// to spell the identifier reds on the first row.
    #[test]
    fn the_taxonomy_says_each_check_by_one_unshared_phrase() {
        let mut said: Vec<(String, CertCheck)> = Vec::new();
        for check in all_checks() {
            let word = check.to_string();
            let shared = said.iter().find(|(w, _)| *w == word).map(|(_, o)| *o);
            assert!(
                shared.is_none(),
                "{check:?} shares its phrase \"{word}\" with {shared:?} — a refusal naming \
                 that phrase cannot say which check refused"
            );
            assert_ne!(
                word,
                format!("{check:?}"),
                "{check:?} says its own identifier; a check is named to the reader in the \
                 words the surrounding sentence is written in, not by the taxonomy's \
                 coordinate for it"
            );
            said.push((word, check));
        }
    }

    /// The three refusal sentences that name a check say it in words.
    ///
    /// The definite arm is pinned whole: it is this module's own
    /// sentence end to end. The two escalated arms are pinned by
    /// PREFIX, up to and including the check's phrase — their tail is
    /// [`Indeterminate`]'s `Display`, whose own docs say message pins
    /// take it with `contains` and never whole.
    #[test]
    fn the_refusal_sentences_name_the_check_in_words() {
        assert_eq!(
            CertifyError::ResidualExceeded {
                check: CertCheck::TangentHull,
                sample: 4,
                margin: MarginDiag::value(3e-8),
            }
            .render(Reading::Build),
            "the touch's between-samples bound at sample 4 definitely exceeds the tolerance \
             band (the certificate cannot show the cache represents the description, D4 ¶2). \
             Recourse: loosen the tolerance, as a last resort; this refusal may indicate a \
             kernel bug worth reporting"
        );

        let cause = Indeterminate {
            margin: MarginDiag::value(0.0),
            band: band(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let not_sampled = CertifyError::Escalated {
            check: CertCheck::ParamSpan,
            sample: NOT_A_SAMPLE,
            cause,
        }
        .to_string();
        assert!(
            not_sampled.starts_with(
                "the stored parameter interval's length (not a sampled check) escalated: "
            ),
            "the not-a-sample escalation reads {not_sampled:?}"
        );
        let sampled = CertifyError::Escalated {
            check: CertCheck::Transversality,
            sample: 3,
            cause,
        }
        .to_string();
        assert!(
            sampled.starts_with("the crossing angle at sample 3 escalated: "),
            "the sampled escalation reads {sampled:?}"
        );
    }

    /// **A sized decision is told in one noun**: its check's word, which
    /// its undecided arm renders, names its size, and each of its definite
    /// payloads names the word's quantity, at every door that refuses it.
    /// Literals pin today's words; the relations pin the rule, so a pair
    /// that drifts together in both still goes red.
    #[test]
    fn each_decision_is_told_in_one_noun() {
        use crate::edge_nurbs::{AnalyticRung3Refusal, PlaneNurbsRefusal};
        use crate::ssi::{PointLever, SsiError};

        let band = Band::new(1e-9, 1e-8).unwrap();
        let zero = Refused::Zero(Classified {
            margin: MarginDiag::value(0.0),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
        });
        let below = Refused::Negative {
            margin: MarginDiag::value(-5e-9),
        };
        let cause = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        // (check, its word, its size, what the word and every payload
        // say, the definite payloads)
        let rows: [(CertCheck, &str, &str, &str, Vec<String>); 8] = [
            (
                CertCheck::ParamSpan,
                "the stored parameter interval's length",
                "length",
                "length",
                vec![CertifyError::IntervalNotForward { verdict: zero }.to_string()],
            ),
            (
                CertCheck::ImageSpan,
                "the length of the edge's image on its wall's chart",
                "length",
                "length",
                vec![
                    CertifyError::PlaneNurbs(crate::edge_nurbs::PlaneNurbsRefusal::ArcRim(
                        crate::edge_nurbs::ArcRimRefusal {
                            iso: Some(crate::pcurve_cache::PcurveCheck::ParamSpan),
                            read: None,
                            limb: crate::ssi::SsiLimb::HullSupChart,
                            bound: MarginDiag::value(5e-6),
                        },
                    ))
                    .to_string(),
                ],
            ),
            (
                CertCheck::ParamWinding,
                "the stored arc's headroom to one full turn of its carrier",
                "arc",
                "one full turn of its carrier",
                vec![
                    CertifyError::WindingExceeded.to_string(),
                    StatedSpan::Winding(WindingReading::InBand(cause)).to_string(),
                ],
            ),
            (
                CertCheck::ParamSpanMeter,
                "the lower bound on the spline carrier's length from its metered knot domain",
                "length",
                "the lower bound on the spline carrier's length from its metered knot domain",
                vec![
                    CertifyError::SpanMeterCollapsed { verdict: zero }.to_string(),
                    CertifyError::SpanMeterCollapsed { verdict: below }.to_string(),
                ],
            ),
            (
                CertCheck::Transversality,
                "the crossing angle",
                "angle",
                "the crossing angle",
                vec![
                    CertifyError::NotTransverse {
                        sample: 4,
                        lever: None,
                        verdict: zero,
                    }
                    .to_string(),
                    PlaneNurbsRefusal::NotTransverse {
                        sample: 4,
                        lever: PointLever::Extent,
                        verdict: below,
                    }
                    .to_string(),
                ],
            ),
            (
                CertCheck::TransversalityTube,
                "the uniqueness tube's lower bound on the crossing angle",
                "angle",
                "the uniqueness tube's lower bound on the crossing angle",
                vec![
                    PlaneNurbsRefusal::TubeStraddles {
                        verdict: zero,
                        boxes: 8,
                        stop: None,
                    }
                    .to_string(),
                    AnalyticRung3Refusal::TubeStraddles {
                        verdict: zero,
                        boxes: 8,
                        stop: None,
                    }
                    .to_string(),
                    SsiError::TubeStraddles {
                        verdict: zero,
                        boxes: 8,
                        stop: None,
                    }
                    .to_string(),
                ],
            ),
            (
                CertCheck::TangentSecondOrder,
                "the curvature difference",
                "curvature difference",
                "the curvature difference",
                vec![
                    CertifyError::NotSecondOrderSeparated {
                        sample: 4,
                        verdict: zero,
                    }
                    .to_string(),
                    CertifyError::NotSecondOrderSeparated {
                        sample: 4,
                        verdict: below,
                    }
                    .to_string(),
                ],
            ),
            (
                CertCheck::TangentTube,
                "the second-order tube's lower bound on the curvature difference",
                "curvature difference",
                "the second-order tube's lower bound on the curvature difference",
                vec![CertifyError::TubeNotSeparated { verdict: zero }.to_string()],
            ),
        ];
        for (check, word, size, noun, payloads) in rows {
            assert_eq!(check.to_string(), word, "{check:?}'s word");
            let Ending::Sized(decision) = check.ending() else {
                panic!("{check:?} is a sized decision")
            };
            assert_eq!(decision.size, size, "{check:?}'s size");
            // The rule itself: the word names the size its ending names,
            // and the noun every payload carries is the word's own.
            assert!(
                word.contains(decision.size),
                "{check:?}'s word {word:?} names its size {:?}",
                decision.size
            );
            assert!(
                word.contains(noun),
                "{check:?}'s word carries its payloads' {noun:?}"
            );
            let escalated = CertifyError::Escalated {
                check,
                sample: 2,
                cause,
            }
            .to_string();
            assert!(
                escalated.starts_with(&format!("{word} at sample 2 escalated: ")),
                "{check:?}'s undecided arm reads {escalated:?}"
            );
            for payload in payloads {
                assert!(
                    payload.contains(noun),
                    "{check:?}'s definite payload names {noun:?}: {payload:?}"
                );
            }
        }
        // A margin of an angle or a curvature difference in metres names
        // what levers it.
        for payload in [
            CertifyError::NotTransverse {
                sample: 4,
                lever: None,
                verdict: zero,
            },
            CertifyError::NotSecondOrderSeparated {
                sample: 4,
                verdict: zero,
            },
            CertifyError::TubeNotSeparated { verdict: below },
        ] {
            let payload = payload.to_string();
            assert!(
                payload.contains(", levered by the arm it is read over)"),
                "the analytic lane's margin in metres names its arm: {payload:?}"
            );
        }
        // The plane × NURBS lane's undecided crossing is certification's
        // sentence, word for word.
        assert_eq!(
            PlaneNurbsRefusal::TransversalityEscalated { sample: 2, cause }.to_string(),
            "the crossing angle at sample 2 escalated: margin 5e-9 lies inside the ambiguity \
             band (1e-9, 1e-8)"
        );
    }

    /// **An undefined tangent plane says what is undefined and why**,
    /// not the margin's numbers: its margin is invalid because the
    /// quantity it reads does not exist over the enclosure, so neither
    /// "margin is invalid" nor "may indicate a kernel bug" is the
    /// sentence. Pinned whole, at every reading.
    #[test]
    fn an_undefined_tangent_plane_names_its_cause() {
        let refusal = CertifyError::Escalated {
            check: CertCheck::TangentPlanes,
            sample: 4,
            cause: Indeterminate {
                margin: MarginDiag::INVALID,
                band: band(),
                predicate: crate::WedgeRead::Wedge.erased(),
                terminal_sliver: false,
            },
        };
        for reading in [Reading::Build, Reading::AtRest] {
            assert_eq!(
                refusal.render(reading),
                "the surfaces' tangent planes at sample 4 are undefined: a surface's gradient \
                 is zero or undefined somewhere over the enclosure of the point there, so no \
                 tangent plane, and no angle between the surfaces, is defined over it. \
                 Recourse: keep the edge clear of each surface's axis or centre; over a \
                 parameter box, a narrower box encloses the edge and its surfaces closer to \
                 where they are",
                "{reading:?}"
            );
        }
    }

    /// A resolver over a tiny fixed table (keys minted through a local
    /// slotmap, mirroring how a Body resolves).
    fn table(
        surfs: Vec<Surface<f64>>,
    ) -> (
        Vec<SurfaceKey>,
        impl Fn(SurfaceKey) -> Result<Surface<f64>, SurfaceMiss>,
    ) {
        let mut map: slotmap::SlotMap<SurfaceKey, Surface<f64>> = slotmap::SlotMap::with_key();
        let keys: Vec<SurfaceKey> = surfs.into_iter().map(|s| map.insert(s)).collect();
        (keys, move |k| map.get(k).cloned().ok_or(SurfaceMiss::Stale))
    }

    fn line_spec(p0: Point3<f64>, p1: Point3<f64>) -> EdgeCurveSpec<f64> {
        EdgeCurveSpec::line_between(p0, p1)
    }

    /// **Coincident points spelled by their zero distance are refused by
    /// their span**: [`EdgeCurveSpec::line_between`] of one point twice
    /// divides its direction by zero, so the edge has no cover, and the
    /// box asks first; but the reason is the caller's own span, which runs
    /// no length, so the door's refusal of its input is what the caller
    /// gets ([`CertifyError::StatedInterval`], the span's lever), not the
    /// box's defect. The same uncovered carrier over a forward span is the
    /// box's, by its cause. *Breaks if* an uncovered edge is left to the
    /// checks (the forward row), or the box's defect hides the caller's
    /// empty span.
    #[test]
    fn coincident_points_spelled_by_their_zero_distance_are_refused_by_their_span() {
        let p = Point3::new(1.0, 2.0, 3.0);
        let certify = |spec: EdgeCurveSpec<f64>| {
            EdgeCurve::certify(
                spec,
                p,
                p,
                |_| Err(crate::SurfaceMiss::Stale),
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified(),
            )
            .unwrap_err()
        };
        let empty = certify(EdgeCurveSpec::line_between(p, p));
        assert!(
            matches!(empty, CertifyError::StatedInterval { .. }),
            "{empty:?}"
        );
        let forward = certify(EdgeCurveSpec {
            param_end: 1.0,
            ..EdgeCurveSpec::line_between(p, p)
        });
        assert!(
            matches!(
                forward,
                CertifyError::SessionBoxUncovered {
                    why: crate::session_box::EdgeUncoveredCause::Carrier {
                        kind: "line",
                        what: geom::cover::Unknown::NonFinite,
                        ..
                    }
                }
            ),
            "{forward:?}"
        );
        assert_eq!(
            forward.render(crate::recourse::Reading::Build),
            format!(
                "the edge's line carrier has no cover over its span: a datum of it is not a \
                 finite number, so the kernel cannot show the edge inside the 1e3 m session box. \
                 {}",
                crate::recourse::defect_ending(crate::recourse::Reading::Build)
            )
        );
    }

    /// **At a point scalar a straight edge's line is its chord**, bit for bit,
    /// whatever direction is stated for it: a millimetre edge 600 m out, whose
    /// chord is 1e-12 off the direction it was laid along by its vertices'
    /// rounding. Red with the stated direction handed on.
    #[test]
    fn a_point_scalars_line_is_the_chord() {
        let held = geom_core::UnitVec3::along(Vec3::new(3.0, 4.0, 1.2));
        let a = Point3::new(301.7, 411.3, 306.1);
        let b = a + held.get() * 1e-3;
        let (chord, length) = geom::Line::chord(a, b);
        assert!(chord.dir.get().cross(held.get()).norm() > 1e-12);
        let read = line_through(Some(held), (a, b));
        assert!(read.line.dir.get().equals_exactly(chord.dir.get()));
        assert!(read.line.origin.equals_exactly(a) && read.length == length);
    }

    /// **Whatever direction is stated, every member's chord is in the
    /// reading**: edges whose far end is a box, up to a kilometre out, read
    /// beside a direction tilted from nothing to a right angle off them and
    /// pointing either way. The chord of each corner of the box lies in the
    /// direction handed out, which is no wider than the chord's own. Red with
    /// the stated direction widened by its miss once and not twice, and with it
    /// not turned toward the edge.
    #[test]
    fn a_stated_direction_never_loses_a_members_chord() {
        use geom_core::{Interval, UnitVec3, test_support::RawEnds as _};
        let mut rng = test_utils::fuzz::start("straight_edge_stated_direction");
        let up = |v: Vec3<f64>| {
            let i = Interval::from_f64;
            Vec3::new(i(v.x), i(v.y), i(v.z))
        };
        let mut lost = Vec::new();
        for _ in 0..test_utils::fuzz::scaled(4000) {
            let mut vec = || {
                Vec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                )
            };
            let (at, along, aside, box_way) = (vec(), vec().normalize(), vec(), vec());
            // An edge along an axis in half the draws, its box along it too: a
            // stated direction near it is then the narrow reading.
            let slides = rng.below(2) == 0;
            let along = if slides { Vec3::unit_y() } else { along };
            let aside = (aside - along * aside.dot(along)).normalize();
            let a = Point3::origin() + at * rng.log_uniform(0.1, 1e3);
            let length = rng.log_uniform(1e-3, 10.0);
            let far = a + along * length;
            let half = length * rng.log_uniform(1e-9, 0.1);
            let way = if slides { along } else { box_way };
            let reach = way * half;
            let tilt = if rng.below(3) == 0 {
                rng.range(1.0, 1.5)
            } else {
                rng.log_uniform(1e-14, 1.5)
            };
            let stated = up(along * tilt.cos() + aside * tilt.sin());
            let stated = if rng.below(2) == 0 { stated } else { -stated };
            let hull = |x: f64, r: f64| Interval::from_bounds(x - r.abs(), x + r.abs());
            let b = Point3::new(
                hull(far.x, reach.x),
                hull(far.y, reach.y),
                hull(far.z, reach.z),
            );
            let ends = (Point3::origin() + up(a - Point3::origin()), b);
            let read = line_through(Some(UnitVec3::along(stated)), ends)
                .line
                .dir
                .get();
            let chord = line_through(None, ends).line.dir.get();
            let pairs = [(read.x, chord.x), (read.y, chord.y), (read.z, chord.z)];
            assert!(
                pairs
                    .iter()
                    .all(|(r, c)| c.lo() <= r.lo() && r.hi() <= c.hi())
            );
            for corner in 0..8 {
                let end =
                    |k: usize, x: Interval| if corner >> k & 1 == 0 { x.lo() } else { x.hi() };
                let to = Point3::new(end(0, b.x), end(1, b.y), end(2, b.z));
                let member =
                    line_through(None, (ends.0, Point3::origin() + up(to - Point3::origin())));
                let m = member.line.dir.get();
                // Two enclosures of one member's chord meet.
                let meets = |r: Interval, m: Interval| r.lo() <= m.hi() && m.lo() <= r.hi();
                if !(meets(read.x, m.x) && meets(read.y, m.y) && meets(read.z, m.z)) {
                    lost.push(format!("tilt {tilt:e}, half {half:e}: {read:?} past {m:?}"));
                }
            }
        }
        assert!(
            lost.is_empty(),
            "{}; {}: {:?}",
            lost.len(),
            test_utils::fuzz::replay(),
            lost[0]
        );
    }

    /// **Which way the stated direction points is nothing to the line, and
    /// where the box leaves that open the chord stands as it is.** An edge
    /// whose far end slides along it by a centimetre reads one direction off
    /// `dir` and off its opposite. An edge whose far end is a box about its
    /// near one, square to `dir` in the middle, reads its chord bit for bit.
    /// Red with the direction not turned toward the edge.
    #[test]
    fn a_stated_directions_sense_is_read_off_the_edge() {
        use geom_core::{Interval, UnitVec3, test_support::RawEnds as _};
        let i = Interval::from_f64;
        let hull = Interval::from_bounds;
        let bits = |v: Vec3<Interval>| [v.x, v.y, v.z].map(|c| (c.lo(), c.hi()));
        let a = Point3::new(i(0.0), i(0.0), i(0.0));
        let line = |dir: Option<UnitVec3<Interval>>, b| line_through(dir, (a, b)).line.dir.get();
        let dir = UnitVec3::exact_x();
        let slid = Point3::new(hull(1.49, 1.51), i(0.0), i(0.0));
        let one = line(Some(dir), slid);
        assert!(one.x.lo() > 1.0 - 1e-14, "{one:?}");
        assert_eq!(bits(one), bits(line(Some(dir.reversed()), slid)));
        let turns = Point3::new(hull(-1e-3, 1e-3), i(1.5), i(0.0));
        assert_eq!(bits(line(Some(dir), turns)), bits(line(None, turns)));
    }

    /// **A stated direction that nothing bounds leaves the chord as it is**:
    /// the cross product of two planes' normals whose boxes both hold one
    /// vector. Red with the reading met regardless, which poisons the line.
    #[test]
    fn an_unbounded_direction_leaves_the_chord() {
        use geom_core::{Interval, test_support::RawEnds as _};
        let i = Interval::from_f64;
        let near = Interval::from_bounds(-1e-3, 1e-3);
        let normal = Vec3::new(near, near, i(1.0));
        let stated = geom_core::UnitVec3::along(normal.cross(normal));
        assert!(!stated.get().x.is_bounded(), "the premise: {stated:?}");
        let ends = (
            Point3::new(i(0.0), i(0.0), i(0.0)),
            Point3::new(i(1.5), near, i(0.0)),
        );
        let bits = |v: Vec3<Interval>| [v.x, v.y, v.z].map(|c| (c.lo(), c.hi()));
        assert_eq!(
            bits(line_through(Some(stated), ends).line.dir.get()),
            bits(line_through(None, ends).line.dir.get())
        );
    }

    /// **The box is asked before the span, whatever the span**: an edge
    /// the box shows past it is refused as past it however its span
    /// stands. A line 2 km out over a reversed span, and the chord of a
    /// point 2 km out with itself (a span of no length, a carrier with no
    /// cover, read from inside by its ends), are each
    /// [`CertifyError::OutsideSessionBox`], never the span's refusal.
    /// *Breaks if* the span is read first.
    #[test]
    fn an_edge_past_the_box_is_refused_as_past_it_whatever_its_span() {
        let q = Point3::new(2e3, 0.0, 0.0);
        let certify = |spec: EdgeCurveSpec<f64>, a, b| {
            EdgeCurve::certify(
                spec,
                a,
                b,
                |_| Err(crate::SurfaceMiss::Stale),
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified(),
            )
            .unwrap_err()
        };
        let reversed = EdgeCurveSpec {
            carrier: StatedCurve::new(Curve3::line(q, geom_core::UnitVec3::exact_x())),
            param_start: 1.0,
            param_end: 0.0,
            ..EdgeCurveSpec::line_between(q, q + Vec3::unit_x())
        };
        let got = certify(reversed, q + Vec3::unit_x(), q);
        assert!(
            matches!(got, CertifyError::OutsideSessionBox { .. }),
            "reversed: {got:?}"
        );
        let got = certify(EdgeCurveSpec::line_between(q, q), q, q);
        assert!(
            matches!(got, CertifyError::OutsideSessionBox { .. }),
            "coincident: {got:?}"
        );
    }

    /// **Only a span decided reversed, or exactly empty, takes the place
    /// of the box's refusal of an edge with no cover**: a line whose
    /// direction is not a finite number over a 5e-10 m span (a length the
    /// band reads as zero, which a smaller tolerance would decide forward
    /// and so only uncover the carrier's fault) is the box's refusal, by
    /// its cause; over the reversed span it is the span's. *Breaks if*
    /// every span the band reads as not forward replaces the box's
    /// refusal, so the caller is told to tighten a tolerance that cannot
    /// help.
    #[test]
    fn a_span_the_band_reads_as_zero_leaves_the_boxs_refusal_standing() {
        let p = Point3::new(1.0, 2.0, 3.0);
        let certify = |(t0, t1): (f64, f64)| {
            EdgeCurve::certify(
                EdgeCurveSpec {
                    param_start: t0,
                    param_end: t1,
                    ..EdgeCurveSpec::line_between(p, p)
                },
                p,
                p,
                |_| Err(crate::SurfaceMiss::Stale),
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified(),
            )
            .unwrap_err()
        };
        let short = certify((0.0, 5e-10));
        assert!(
            matches!(short, CertifyError::SessionBoxUncovered { .. }),
            "{short:?}"
        );
        assert!(
            !short
                .render(crate::recourse::Reading::Build)
                .contains("tighten"),
            "{short:?}"
        );
        let reversed = certify((1.0, 0.0));
        assert!(
            matches!(reversed, CertifyError::StatedInterval { .. }),
            "{reversed:?}"
        );
    }

    /// **A non-finite end is the door's defect wherever it came from**: a
    /// good line over a forward span whose start is stated as NaN has no
    /// cover, by its ends, and ends in the door's defect culprit, the
    /// kernel at a build (D4 ¶1 (iv)), the kernel or the file at rest. A
    /// build door cannot tell a point its caller passed from one an
    /// operation constructed and handed it, so the ending names the
    /// door's culprit, not the caller. *Breaks if* the ending is changed
    /// to blame the caller at one door and not at the gate.
    #[test]
    fn a_non_finite_end_is_the_doors_defect_wherever_it_came_from() {
        let (o, x) = (Point3::origin(), Point3::new(1.0, 0.0, 0.0));
        let nan = Point3::new(f64::NAN, 0.0, 0.0);
        let got = EdgeCurve::certify(
            EdgeCurveSpec::line_between(o, x),
            nan,
            x,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap_err();
        assert_eq!(
            got,
            CertifyError::SessionBoxUncovered {
                why: crate::session_box::EdgeUncoveredCause::Ends
            }
        );
        for at in [Reading::Build, Reading::AtRest] {
            assert_eq!(
                got.ending(at),
                Some(crate::recourse::defect_ending(at).to_owned()),
                "{at:?}"
            );
        }
    }

    // ------------------------------------------------------------------
    // **D2's bit-diff row**: the collapse's effect on
    // `Certificate.max_residual`, MEASURED per fixture rather than
    // asserted.
    //
    // The three pre-collapse conventional forms did not measure the
    // same thing — a seam stated its on-surface residual through the
    // IMPLICIT form, an iso curve through `|C − S(u, v)|` with `v`
    // affine in the SCHEDULE FRACTION, a mapped source against a
    // pushforward with no surface at all — so a single meter cannot
    // reproduce all three bit for bit, and pinning it per lane would
    // re-import the per-class branching the collapse exists to
    // remove. What is owed instead is honesty: each fixture's delta
    // is measured here, in ULPs, and moves only when the arithmetic
    // moves.
    //
    // Each row states the legacy expression VERBATIM — not a
    // re-association chosen to make a number match — and compares it
    // against what certification now records.
    // ------------------------------------------------------------------

    /// The bit-diff row's OWN band, built from the fixture's drift
    /// rather than from the run's ε.
    ///
    /// The band's zero threshold is four times the drift at every
    /// scale, so each row sits at the same fraction of its own band
    /// and the SWEPT variable is the drift alone. Deriving the band
    /// from the run's ε instead would make the row a different
    /// measurement on every ε point in the matrix, which is how the
    /// first version of this row passed locally and failed hosted.
    fn d2_band(drift: f64) -> Band {
        Band::new(4.0 * drift, 40.0 * drift).expect("the bit-diff row's own band")
    }

    /// ULP distance between two finite same-sign `f64`s.
    fn ulps(a: f64, b: f64) -> i64 {
        let (x, y) = (a.to_bits() as i64, b.to_bits() as i64);
        (x - y).abs()
    }

    /// The pre-collapse SEAM meter, verbatim: endpoint pins, then per
    /// sample the implicit-form residual and the two seam predicates.
    fn legacy_seam_max(
        spec: &EdgeCurveSpec<f64>,
        surface: &Surface<f64>,
        start: Point3<f64>,
        end: Point3<f64>,
    ) -> f64 {
        let (t0, t1) = (spec.param_start, spec.param_end);
        let mut m = spec.carrier.eval(t0).distance(start);
        m = m.max(spec.carrier.eval(t1).distance(end));
        for i in 0..CERT_SAMPLES {
            let p = spec.carrier.eval(sample_param(t0, t1, i));
            m = m.max(implicit_residual(surface, p).abs());
            if let Surface::Cylinder { frame, .. } = *surface {
                let (origin, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                let d = p - origin;
                let w = d - axis * d.dot(axis);
                m = m.max(w.dot(axis.cross(u_ref)).abs());
                m = m.max((0.0 - w.dot(u_ref)).max(0.0).abs());
            }
        }
        m
    }

    /// The pre-collapse ISO meter, verbatim — `v0 + (v1 − v0)·frac`
    /// on the schedule FRACTION, which is the arithmetic order the
    /// collapse necessarily changes (a `Pcurve` is a function of the
    /// carrier's own parameter).
    fn legacy_iso_max(
        spec: &EdgeCurveSpec<f64>,
        surface: &Surface<f64>,
        u: f64,
        v0: f64,
        v1: f64,
        start: Point3<f64>,
        end: Point3<f64>,
    ) -> f64 {
        let (t0, t1) = (spec.param_start, spec.param_end);
        let mut m = spec.carrier.eval(t0).distance(start);
        m = m.max(spec.carrier.eval(t1).distance(end));
        for i in 0..CERT_SAMPLES {
            let p = spec.carrier.eval(sample_param(t0, t1, i));
            let frac = schedule_fraction(i, CERT_SAMPLES).get();
            let v = v0 + (v1 - v0) * frac;
            m = m.max(p.distance(surface.eval(u, v)));
        }
        m
    }

    /// **Acceptance 1**: `geom-brep` carries ONE conventional
    /// description form. The two pre-collapse conventional writings —
    /// a periodic seam and a chart iso curve — certify onto the same
    /// arm, and the fenced scaffolding door is the only other
    /// conventional shape that exists.
    #[test]
    fn the_collapse_leaves_one_conventional_form() {
        let r = 2.0;
        let (keys, lookup) = table(vec![Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        }]);
        let (p0, p1) = (Point3::new(r, 0.0, 0.0), Point3::new(r, 0.0, 3.0));
        let seam = EdgeCurve::certify(
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::wrap(keys[0]),
                carrier: StatedCurve::new(Curve3::line(p0, geom_core::UnitVec3::exact_z())),
                param_start: 0.0,
                param_end: 3.0,
            },
            p0,
            p1,
            &lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .expect("the seam certifies");
        let chart = seam.description().chart().expect("a seam IS a chart image");
        assert_eq!(chart.surface, keys[0]);
        assert!(chart.wrap, "a seam carries D1's obligation");

        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.25, -0.5, 1.0), Vec3::unit_z(), Vec3::unit_x()),
        };
        let (pk, plookup) = table(vec![plane]);
        let (u, v0, v1) = (0.3_f64, 0.7_f64, 2.9_f64);
        let s_at = |v: f64| plookup(pk[0]).unwrap().eval(u, v);
        let (q0, q1) = (s_at(v0), s_at(v1));
        let len = q0.distance(q1);
        let iso = EdgeCurve::certify(
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::iso(pk[0], u, v0, v1, 0.0, len),
                carrier: StatedCurve::new(Curve3::line(
                    q0,
                    geom::stated_direction((q1 - q0) / len),
                )),
                param_start: 0.0,
                param_end: len,
            },
            q0,
            q1,
            &plookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .expect("the iso curve certifies");
        let iso_chart = iso
            .description()
            .chart()
            .expect("an iso curve IS a chart image");
        assert!(
            !iso_chart.wrap,
            "an iso boundary owes the meter and nothing else"
        );

        // The fenced scaffolding door is the only other conventional
        // shape, and it is NOT a chart image — it has no surface.
        let (a, b) = (Point3::new(-1.0, 0.25, 0.5), Point3::new(2.0, -3.0, 4.0));
        let (_, empty) = table(vec![]);
        let scaffold = EdgeCurve::certify(
            line_spec(a, b),
            a,
            b,
            &empty,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .expect("the scaffolding line certifies");
        assert!(scaffold.description().chart().is_none());
        assert!(matches!(
            scaffold.description(),
            EdgeDescription::Scaffold(_)
        ));
    }

    /// **The authority record** (U2 Q3): a declared locus answers
    /// `true` and carries its source; a derived one answers `false`.
    #[test]
    fn the_authority_record_says_who_declared_the_locus() {
        let (a, b) = (Point3::new(-1.0, 0.25, 0.5), Point3::new(2.0, -3.0, 4.0));
        let (_, empty) = table(vec![]);
        let declared = EdgeCurve::certify(
            line_spec(a, b),
            a,
            b,
            &empty,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .expect("the scaffolding line certifies");
        assert!(declared.authority().is_declared());
        assert!(matches!(
            declared.authority(),
            EdgeAuthority::Declared(MappedCurve {
                source: MappedSource::ExtrudedPoint { .. },
                ..
            })
        ));

        let r = 2.0;
        let (keys, lookup) = table(vec![Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        }]);
        let (p0, p1) = (Point3::new(r, 0.0, 0.0), Point3::new(r, 0.0, 3.0));
        let derived = EdgeCurve::certify(
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::wrap(keys[0]),
                carrier: StatedCurve::new(Curve3::line(p0, geom_core::UnitVec3::exact_z())),
                param_start: 0.0,
                param_end: 3.0,
            },
            p0,
            p1,
            &lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .expect("the seam certifies");
        assert!(!derived.authority().is_declared());
    }

    /// One row of the DRIFT sweep: the seam class's ULP delta and the
    /// scaffolding control's, at a given in-band drift, in the order
    /// (cylinder-seam, mapped-line).
    ///
    /// The iso class is swept separately, over the variable it
    /// actually moves in — see [`d2_iso_delta`].
    fn d2_row(drift: f64) -> (i64, i64) {
        // ---- Fixture "cylinder-seam": the seam ruling of a radius-2
        // cylinder about +z, seam at +x. Legacy: implicit residual +
        // the two predicates. Now: |C − S(P)| + the same two
        // predicates (D1 keeps them).
        let r = 2.0;
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let (keys, lookup) = table(vec![cyl]);
        // Perturbed INSIDE the band: an exact ruling makes every meter
        // answer a bitwise zero, which measures nothing. `d` is the
        // radial drift a real construction leaves behind, and it is
        // what the two meters disagree about.
        let d = drift;
        let (p0, p1) = (Point3::new(r + d, 0.0, 0.0), Point3::new(r + d, 0.0, 3.0));
        let seam_spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::wrap(keys[0]),
            carrier: StatedCurve::new(Curve3::line(p0, geom_core::UnitVec3::exact_z())),
            param_start: 0.0,
            param_end: 3.0,
        };
        let cert = EdgeCurve::certify(
            seam_spec.clone(),
            p0,
            p1,
            &lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            d2_band(drift),
            NurbsLane::certified(),
        )
        .expect("the seam certifies")
        .certificate;
        let legacy = legacy_seam_max(&seam_spec, &lookup(keys[0]).unwrap(), p0, p1);
        let seam_delta = ulps(cert.max_residual, legacy);

        // ---- Fixture "mapped-line": the fenced scaffolding arm. Its
        // meter is untouched by the collapse, so its delta is the
        // control: it must be exactly zero.
        let (a, b) = (Point3::new(-1.0, 0.25, 0.5), Point3::new(2.0, -3.0, 4.0));
        let mapped = line_spec(a, b);
        let (_, empty) = table(vec![]);
        let mapped_cert = EdgeCurve::certify(
            mapped.clone(),
            a,
            b,
            &empty,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            d2_band(drift),
            NurbsLane::certified(),
        )
        .expect("the mapped line certifies")
        .certificate;
        let mut mapped_legacy = mapped.carrier.eval(mapped.param_start).distance(a);
        mapped_legacy = mapped_legacy.max(mapped.carrier.eval(mapped.param_end).distance(b));
        let EdgeDescriptionSpec::Scaffold(mc) = mapped.description else {
            panic!("line_between describes a MappedCurve");
        };
        for i in 0..CERT_SAMPLES {
            let p = mapped
                .carrier
                .eval(sample_param(mapped.param_start, mapped.param_end, i));
            let s = schedule_fraction(i, CERT_SAMPLES).get();
            mapped_legacy = mapped_legacy.max(p.distance(mc.eval(s)));
        }
        let mapped_delta = ulps(mapped_cert.max_residual, mapped_legacy);

        (seam_delta, mapped_delta)
    }

    /// The ISO class's ULP delta at a given parameter anchor, with
    /// **no drift at all**.
    ///
    /// Zero drift is the point. With a drift the residual is
    /// `√(drift² + dz²)` and the mint's own arithmetic enters only
    /// quadratically, so a re-association of the mint is swamped and
    /// the row goes blind — which is how the first version of this
    /// fixture read 0 ULP while a laundering mutant survived. At zero
    /// drift the residual IS `|dz|`, linear in the mint's error, and
    /// any re-association shows at full strength.
    fn d2_iso_delta(anchor: f64) -> (i64, ChartCurve<f64>) {
        d2_iso_certified(anchor).expect("the nurbs iso certifies")
    }

    /// [`d2_iso_delta`], or the certification's refusal: an anchor past
    /// the band's scaled box stores its line's origin past it, and
    /// check 0 refuses it (the geom-core README, "Stored lengths").
    fn d2_iso_certified(anchor: f64) -> Result<(i64, ChartCurve<f64>), CertifyError> {
        // Fixture "nurbs-iso": an iso curve of a described NURBS
        // wall over an interval that does NOT start at zero.
        //
        // **The chart is a spline one on purpose.** On every ANALYTIC
        // chart the v-channel is unit-speed, so a boundary iso's slope
        // `(v1 − v0)/(t1 − t0)` is exactly ±1 — and at slope 1 the
        // collapsed mint `(v0 − slope·t0) + slope·t` re-associates to
        // the legacy `v0 + (v1 − v0)·frac` bit for bit, which makes
        // the row BLIND to exactly the laundering D2 forbids. A
        // spline chart's v runs over its knot domain while the carrier
        // runs over arc length, so the slope is a real number; here it
        // is 1/3, asserted below in bits so the blindness cannot come
        // back unnoticed.
        let wall = {
            let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("u knots");
            let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("v knots");
            let control = vec![
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 3.0),
                Point3::new(2.0, 0.0, 0.0),
                Point3::new(2.0, 0.0, 3.0),
            ];
            Surface::Nurbs(std::sync::Arc::new(
                geom::NurbsSurface::new(ku, kv, control, vec![1.0; 4]).expect("wall builds"),
            ))
        };
        let (pk, plookup) = table(vec![wall]);
        // `v0` is deliberately NOT zero and the endpoints are
        // deliberately not round: at `v0 = 0` the mint's
        // `(v0 − slope·t0) + slope·t` collapses to `slope·t` and the
        // two expressions agree bitwise again — a second way for this
        // row to go blind, found by measuring rather than by reasoning
        // about it.
        let (u, v0, v1) = (0.0_f64, 0.13_f64, 0.83_f64);
        let s_at = |v: f64| plookup(pk[0]).unwrap().eval(u, v);
        let (q0, q1) = (s_at(v0), s_at(v1));
        let len = q0.distance(q1);
        let t1 = anchor + len;
        let dir = (q1 - q0) / len;
        assert!(
            (v1 - v0) / (t1 - anchor) != 1.0,
            "the iso fixture's slope must not be 1.0 — at slope 1 the two mint \
             expressions coincide bitwise and the row measures nothing"
        );
        // The in-band drift, off the chart along its own normal.
        let off = Vec3::zero();
        let iso_spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::iso(pk[0], u, v0, v1, anchor, t1),
            carrier: StatedCurve::new(Curve3::line(
                q0 + off - dir * anchor,
                geom::stated_direction(dir),
            )),
            param_start: anchor,
            param_end: t1,
        };
        let iso_cert = EdgeCurve::certify(
            iso_spec.clone(),
            q0 + off,
            q1 + off,
            &plookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            d2_band(2.5e-10),
            NurbsLane::certified(),
        )?;
        let iso_chart = iso_cert
            .description()
            .chart()
            .expect("an iso description IS a chart image")
            .clone();
        let iso_cert = iso_cert.certificate;
        let iso_legacy = legacy_iso_max(
            &iso_spec,
            &plookup(pk[0]).unwrap(),
            u,
            v0,
            v1,
            q0 + off,
            q1 + off,
        );
        let iso_delta = ulps(iso_cert.max_residual, iso_legacy);

        Ok((iso_delta, iso_chart))
    }

    /// Whether `anchor` stores the iso fixture's line origin (about
    /// `anchor` along z) past the scaled box of the band it is certified
    /// under (`d2_band`'s, whose zero is 1e-9 at every run ε, so about
    /// 731 km), where its certification refuses at check 0. Pins the
    /// refusal for such an anchor.
    fn d2_past_the_reach(anchor: f64) -> bool {
        let band = d2_band(2.5e-10);
        let past = anchor > geom_core::tolerance::stored_extent_bound(band.zero(), band.k());
        if past {
            let got = d2_iso_certified(anchor).map(|_| ());
            assert!(
                matches!(got, Err(CertifyError::PastRoundingReach { .. })),
                "anchor {anchor:e} past the reach: {got:?}"
            );
        }
        past
    }

    /// The iso fixture's minted chart image at a given anchor — the
    /// mint's own output, for the bit-pin row.
    fn d2_iso_chart(anchor: f64) -> (ChartCurve<f64>, f64) {
        let (delta, chart) = d2_iso_delta(anchor);
        #[allow(clippy::cast_precision_loss)]
        (chart, delta as f64)
    }

    /// **D2's bit-diff row, swept over drift scale.**
    ///
    /// A delta measured at one operating point is true where it was
    /// taken and says nothing about the meter; the sweep is what turns
    /// it into a measurement. Three decades, each pinned:
    ///
    /// | drift (m) | cylinder-seam | mapped-line (control) |
    /// |---|---|---|
    /// | 2.5e-7  | 293 601 280 | 0 |
    /// | 2.5e-10 | 0 | 0 |
    /// | 2.5e-13 | 0 | 0 |
    ///
    /// **The seam column is not scale-invariant**, so it may not be
    /// read as a statement about its meter: "the seam arm does not
    /// move" is true only below the coarse decade. Any claim about the
    /// size of the move is a claim about a scale, and this table is
    /// the only support for one.
    ///
    /// The mechanism is **not derived here** — the arm is
    /// bitwise-identical at both fine decades and moves only at the
    /// coarse one, which is the signature of a cancellation floor in
    /// the legacy `|radial| − r` rather than of the collapse.
    ///
    /// **What this table does NOT measure**, named so it is not
    /// over-read. Not the iso arm: that arm moves in the parameter
    /// ANCHOR, not in the drift, and is swept by
    /// [`d2_iso_move_is_unbounded_in_the_anchor_offset`] at zero
    /// drift. Not the seam meter across CHART KINDS, measured in
    /// `tests/r2_probes.rs`.
    ///
    /// The mapped-line column is the control: the fenced scaffolding
    /// arm's meter is untouched by the collapse, so it must read zero
    /// at every scale, and a nonzero entry there means the sweep
    /// itself is measuring the wrong thing.
    const D2_SWEEP: [(f64, (i64, i64)); 3] = [
        (2.5e-7, (D2_S0_SEAM, 0)),
        (2.5e-10, (D2_S1_SEAM, 0)),
        (2.5e-13, (D2_S2_SEAM, 0)),
    ];

    /// Drift 2.5e-7 m, cylinder-seam: **293 601 280 ULP**. The seam
    /// arm's two expressions do NOT agree at this scale — the legacy
    /// implicit form computes `|radial| − r`, a subtractive
    /// cancellation against the chart radius, where `|C − S(P)|`
    /// forms the same length directly. The move is toward the
    /// directly-formed one.
    const D2_S0_SEAM: i64 = 293_601_280;
    /// Drift 2.5e-10 m, cylinder-seam: **0 ULP**.
    const D2_S1_SEAM: i64 = 0;
    /// Drift 2.5e-13 m, cylinder-seam: **0 ULP**.
    const D2_S2_SEAM: i64 = 0;

    /// **R1's M4, executed**: the iso arm's move is unbounded in the
    /// ANCHOR OFFSET, so no single number is "the size of the move".
    ///
    /// The mint writes the chart image on the carrier's own parameter
    /// as `(v0 − slope·t0) + slope·t`. Both terms grow with `t0` while
    /// their difference does not, so the cancellation — and with it
    /// the departure from the legacy `v0 + (v1 − v0)·frac` — grows
    /// without bound as the edge's parameter anchor moves away from
    /// the origin. At `t0 = 0` the two expressions coincide exactly.
    ///
    /// **The direction is toward truth, and here is the bound.** The
    /// legacy expression evaluates `v` at the schedule FRACTION, which
    /// is not the quantity the description states: the description
    /// says `v` is affine in the CARRIER PARAMETER, and the carrier is
    /// what the residual is taken against. The collapsed expression
    /// evaluates the stated quantity. Both lose accuracy as `t0`
    /// grows, and they lose it in the same place — the carrier's own
    /// `origin + dir·t` suffers the identical cancellation — so the
    /// row bounds the DISAGREEMENT, not the error: it is at most the
    /// cancellation `t0·2⁻⁵³` propagated through the chart's v-scale,
    /// which is what the table below shows growing linearly in `t0`.
    /// An edge anchored 1e6 m from its own parameter origin has a
    /// representation problem the meter cannot fix and should not
    /// hide.
    /// **The mint's own bits**, pinned — the tripwire D2 actually
    /// asks for.
    ///
    /// The residual sweeps below measure the mint's EFFECT, and an
    /// effect can be swamped: a one-ULP change in the chart image
    /// survives a distance-to-surface only if nothing downstream
    /// rounds it away, which is how two earlier versions of this
    /// fixture read 0 ULP while the arithmetic underneath had moved.
    /// This row compares the mint's OUTPUT instead, so any
    /// re-expression of `(v0 − slope·t0) + slope·t` — however
    /// algebraically equal — changes a pinned bit pattern and fails
    /// here, whether or not it survives to the certificate.
    ///
    /// Demonstrated rather than hoped: a mutant that makes the
    /// collapsed meter reproduce the legacy `v0 + (v1 − v0)·frac`
    /// fails the anchor sweep below, and all three known
    /// re-associations of `v0 − slope·t0` fail here.
    ///
    /// **Two of those three were once recorded as "no-ops", wrongly.**
    /// They were checked against the four round anchors this row
    /// started with, agreed at all four, and were written up as
    /// bitwise-identical. They are not: one separates at ~50 % of
    /// anchors and the other at ~1.2 %. The separating anchors are
    /// pinned below for that reason, and the episode is recorded
    /// rather than quietly repaired — a false "we checked, it was a
    /// no-op" in the record is worse than an unexamined mutant,
    /// because it tells the next reader not to look.
    #[test]
    fn d2_the_mint_arithmetic_is_pinned_in_bits() {
        // **One anchor per mutant FAMILY, chosen by separation rather
        // than by roundness.** A re-association can be
        // bitwise-identical at some anchors and different at others,
        // so the anchors are not decoration — each is here because a
        // known mutant survives without it:
        //
        // - `1.7` separates `v1 − slope·t1` (the far-endpoint anchor),
        //   which is identical at every other entry;
        // - `84871.995…` separates `(v0·L − (v1−v0)·t0)/L` (the
        //   algebraic re-expression), which agrees at 0, 1.7, 1e3 and
        //   1e6 and separates at roughly HALF of random anchors;
        // - `4824.781…` separates the reciprocal-slope form
        //   `v0 − (v1−v0)·(1/L)·t0`, which separates at only ~1.2 % of
        //   anchors and so is the easiest of the three to miss.
        //
        // The last two were found by a reviewer executing mutants this
        // row's author had asserted were no-ops. They were not: they
        // coincided at the four anchors originally pinned. A tripwire
        // is only as wide as the cases it was checked against, and
        // "we tried it and nothing moved" is exactly what a too-narrow
        // one reports.
        const PINNED: [(f64, u64, u64); 6] = [
            (0.0, 0x3fc0_a3d7_0a3d_70a4, 0x3fd5_5555_5555_5556),
            (1.7, 0xbfdb_f258_bf25_8bf4, 0x3fd5_5555_5555_5556),
            (1.0e3, 0xc074_d340_da74_0d68, 0x3fd5_5555_5555_5514),
            (1.0e6, 0xc114_5854_d037_9507, 0x3fd5_5555_5556_5965),
            (
                84_871.995_158_921_64,
                0xc0db_a0a2_3e4e_7fe9,
                0x3fd5_5555_5555_1451,
            ),
            (
                4_824.781_053_628_38,
                0xc099_2085_7ac9_91b5,
                0x3fd5_5555_5555_5145,
            ),
        ];
        // An anchor past its band's scaled box refuses at check 0 and
        // mints nothing. The band is the row's own at every run ε: the
        // 1e6 anchor stores its line's origin past the box (about 731 km)
        // and is pinned to that refusal at every ε, and the rest mint.
        let pinned: Vec<(f64, u64, u64)> = PINNED
            .iter()
            .copied()
            .filter(|&(anchor, _, _)| !d2_past_the_reach(anchor))
            .collect();
        let measured: Vec<(f64, u64, u64)> = pinned
            .iter()
            .map(|&(anchor, _, _)| {
                let (chart, _) = d2_iso_chart(anchor);
                let Pcurve::IsoLine { at0, rate, .. } = *chart.pcurve else {
                    panic!("the iso arm mints an IsoLine chart image");
                };
                (anchor, at0.to_bits(), rate.to_bits())
            })
            .collect();
        assert_eq!(
            measured, pinned,
            "the iso mint's arithmetic moved. The mint is \
             `(v0 − slope·t0) + slope·t`, written that way ON PURPOSE — \
             re-expressing it is what D2 forbids, and restating these \
             constants to match a re-expression IS the laundering"
        );
    }

    #[test]
    fn d2_iso_move_is_unbounded_in_the_anchor_offset() {
        let pinned: Vec<(f64, i64)> = D2_ANCHOR_SWEEP
            .iter()
            .copied()
            .filter(|&(t0, _)| !d2_past_the_reach(t0))
            .collect();
        let measured: Vec<(f64, i64)> = pinned
            .iter()
            .map(|&(t0, _)| (t0, d2_iso_delta(t0).0))
            .collect();
        assert_eq!(
            measured, pinned,
            "the anchor-offset sweep moved: measured (t0, iso ULP) = {measured:?}, \
             pinned {pinned:?}. Re-measure and RESTATE — and read the METRE \
             values (run with D2_DEBUG=1), not the ULP counts, for the size"
        );
    }

    /// The anchor-offset sweep's pinned table (see the test's docs),
    /// measured at zero drift so the residual IS the mint arithmetic:
    ///
    /// | `t0` (m) | legacy (m) | collapsed (m) | ULP | relative |
    /// |---|---|---|---|---|
    /// | 0     | 4.4409e-16 | 4.4409e-16 | 0 | 0 |
    /// | 1.7   | 4.4409e-16 | 4.4409e-16 | 0 | 0 |
    /// | 1e3   | 5.9064e-14 | 1.7053e-13 | 6.58e15 | **+189 %** |
    /// | 1e6   | 6.0536e-11 | 5.8208e-11 | 1.80e14 | **−3.85 %** |
    ///
    /// Read the ULP column as a tripwire and the relative column as
    /// the size: a ULP distance between two numbers of different
    /// ORDER is large by construction and says little on its own.
    ///
    /// The last row is the one to look at twice. At `t0 = 1e6` the
    /// residual is 6e-11 m — six per cent of a 1e-9 band — in BOTH
    /// meters, from parameter cancellation alone. Neither expression
    /// is trustworthy there, they disagree by 3.85 %, and the sign of
    /// the disagreement is not even constant across the sweep. That
    /// is the bound the D1 argument needs: the collapse evaluates the
    /// quantity the description STATES, but at a far enough anchor
    /// both evaluations are dominated by the carrier's own
    /// representation error, and no meter can repair that. That row
    /// is now its refusal: its line's origin stands past the scaled box
    /// of the row's band (`d2_past_the_reach`), and the kernel reads
    /// nothing there.
    const D2_ANCHOR_SWEEP: [(f64, i64); 4] =
        [(0.0, D2_A0), (1.7, D2_A1), (1.0e3, D2_A2), (1.0e6, D2_A3)];
    /// Anchor 0: the two expressions are identical (`slope·t0 = 0`).
    const D2_A0: i64 = 0;
    /// Anchor 1.7 m: the two expressions agree.
    const D2_A1: i64 = 0;
    /// Anchor 1e3 m: the collapsed meter reads 2.9× the legacy one.
    const D2_A2: i64 = 6_579_477_580_611_584;
    /// Anchor 1e6 m: they disagree by 3.85 %, the other way.
    const D2_A3: i64 = 180_148_108_263_424;

    #[test]
    fn d2_bit_diff_row_is_measured_across_drift_scales() {
        // The WHOLE table is compared at once, deliberately: a
        // per-scale assertion stops at the first move and hides the
        // shape of the rest, and the shape is the measurement.
        let measured: Vec<(f64, (i64, i64))> =
            D2_SWEEP.iter().map(|&(d, _)| (d, d2_row(d))).collect();
        let pinned: Vec<(f64, (i64, i64))> = D2_SWEEP.to_vec();
        assert_eq!(
            measured, pinned,
            "D2 drift sweep moved — measured (drift, (cylinder-seam, mapped-line)) \
             = {measured:?}, pinned {pinned:?}. Re-measure and RESTATE the row; \
             never re-associate a meter to make a number match (D2)"
        );
    }

    /// **An edge covers the whole of its carrier exactly where check 2
    /// decided it a whole turn**: a circle from a point to itself is the
    /// whole circle, whatever its seam; an arc of it, and one that stops
    /// a degree short, are their windows. Red where a whole turn is
    /// covered by its window.
    #[test]
    fn an_edge_that_is_a_whole_turn_covers_its_whole_carrier() {
        let circle = geom::Circle::new(
            geom::Frame::new(
                Point3::new(0.0, 1.0, 0.0),
                geom_core::Vec3::unit_y(),
                geom_core::Vec3::unit_x(),
            ),
            geom_core::Size::one(),
        );
        let turn = circle.period().length();
        for (from, to, whole) in [
            (0.0, turn, true),
            (1.0, 1.0 + turn, true),
            (0.0, turn - 1f64.to_radians(), false),
            (0.5, 2.0, false),
        ] {
            let carrier = Curve3::Circle(circle);
            let (start, end) = (carrier.eval(from), carrier.eval(to));
            let edge = EdgeCurve::certify(
                EdgeCurveSpec::arc_of_circle(StatedCurve::new(carrier), from, to).unwrap(),
                start,
                end,
                |_| Err(crate::SurfaceMiss::Stale),
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified(),
            )
            .unwrap();
            match edge.cover_span() {
                geom::cover::CoverSpan::Whole => assert!(whole, "[{from}, {to}] is a window"),
                geom::cover::CoverSpan::Window(w) => {
                    assert!(!whole, "[{from}, {to}] is the whole circle");
                    assert_eq!((w.lo, w.hi), (from, to));
                }
            }
            // An edge on a periodic spline is read as its clamped view,
            // which has no period: its window, though it is a whole turn.
            let mut viewed = edge;
            viewed.reading = Some(Curve3::Nurbs(std::sync::Arc::new(
                geom::PeriodicNurbs3::interpolate(
                    &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0].map(|t| viewed.carrier().eval(t)),
                )
                .unwrap()
                .whole_loop()
                .clone(),
            )));
            assert!(matches!(
                viewed.cover_span(),
                geom::cover::CoverSpan::Window(_)
            ));
        }
    }

    #[test]
    fn a_whole_turn_certifies_from_its_start_to_itself_and_a_line_there_does_not() {
        let p = Point3::new(-2.0, 0.5, 7.0);
        // The unit circle about `p + x̂`, normal `ẑ`, starting at `p`.
        let circle = geom::Circle::new(
            geom::Frame::new(
                p + geom_core::Vec3::unit_x(),
                geom_core::Vec3::unit_z(),
                -geom_core::Vec3::unit_x(),
            ),
            geom_core::Size::one(),
        );
        let spec = EdgeCurveSpec::arc_of_circle(
            StatedCurve::new(Curve3::Circle(circle)),
            0.0,
            circle.period().length(),
        )
        .unwrap();
        EdgeCurve::certify(
            spec.clone(),
            p,
            p,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap();
        // A coincident-endpoint LINE spec, by contrast, poisons and is
        // refused (typed, no panic).
        let bad = EdgeCurveSpec::line_between(p, p);
        assert!(
            EdgeCurve::certify(
                bad,
                p,
                p,
                |_| Err(crate::SurfaceMiss::Stale),
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified()
            )
            .is_err()
        );
    }

    #[test]
    fn mapped_line_certifies_and_is_deterministic() {
        let p0 = Point3::new(0.25, -1.0, 2.0);
        let p1 = Point3::new(1.25, 0.5, 3.5);
        let spec = line_spec(p0, p1);
        let a = EdgeCurve::certify(
            spec.clone(),
            p0,
            p1,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap();
        let b = EdgeCurve::certify(
            spec.clone(),
            p0,
            p1,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap();
        // D9: byte-identical certification records across runs.
        assert_eq!(
            format!("{:?}", a.certificate()),
            format!("{:?}", b.certificate())
        );
        assert_eq!(a.certificate().samples, CERT_SAMPLES);
        assert!(a.certificate().max_residual <= eps());
        // Recertification at rest agrees.
        a.recertify(
            p0,
            p1,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap();
    }

    #[test]
    fn wrong_cache_is_rejected() {
        // A carrier offset well beyond the escalation band (100·ε ≥ K·ε
        // at every CI ε row) must be rejected: the cache does not
        // represent the description.
        let p0 = Point3::new(0.0, 0.0, 0.0);
        let p1 = Point3::new(1.0, 0.0, 0.0);
        let mut spec = line_spec(p0, p1);
        let off = 100.0 * eps();
        spec.carrier = StatedCurve::new(Curve3::line(
            Point3::new(0.0, off, 0.0),
            geom_core::UnitVec3::exact_x(),
        ));
        let err = EdgeCurve::certify(
            spec.clone(),
            p0,
            p1,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap_err();
        assert!(
            matches!(
                err,
                CertifyError::ResidualExceeded {
                    check: CertCheck::EndpointStart,
                    sample: 0,
                    ..
                }
            ),
            "{err:?}"
        );
        // An in-band offset (3·ε) escalates instead of passing.
        let mut spec = line_spec(p0, p1);
        spec.carrier = StatedCurve::new(Curve3::line(
            Point3::new(0.0, 3.0 * eps(), 0.0),
            geom_core::UnitVec3::exact_x(),
        ));
        let err = EdgeCurve::certify(
            spec.clone(),
            p0,
            p1,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap_err();
        assert!(matches!(err, CertifyError::Escalated { .. }), "{err:?}");
    }

    /// **`with_remapped_surfaces`** (R1 MINOR-2 for PR #325): the
    /// transplant door. Only the description's surface HANDLES may
    /// differ — carrier, interval and certificate travel verbatim —
    /// and a handle the remap cannot answer for yields `None` rather
    /// than a dangling reference.
    #[test]
    fn remapping_surface_keys_changes_the_handles_and_nothing_else() {
        let planes = || {
            vec![
                Surface::Plane {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                },
                Surface::Plane {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
                },
            ]
        };
        let (src_keys, src_lookup) = table(planes());
        // A SECOND table standing for the destination body's arenas:
        // the same surface VALUES under DIFFERENT keys, which is
        // exactly what a graft produces. Two fresh slotmaps mint the
        // same slots, so the destination is offset by a filler — the
        // handles have to actually differ for this row to mean
        // anything.
        let mut dst_surfaces = vec![Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
        }];
        dst_surfaces.extend(planes());
        let (dst_all, dst_lookup) = table(dst_surfaces);
        let dst_keys = [dst_all[1], dst_all[2]];
        assert!(
            src_keys[0] != dst_keys[0] && src_keys[1] != dst_keys[1],
            "the two tables must mint distinct handles"
        );
        let p0 = Point3::origin();
        let p1 = Point3::new(1.0, 0.0, 0.0);
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(src_keys[0], src_keys[1]),
                selector: crate::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
            },
            carrier: StatedCurve::new(Curve3::line(p0, geom_core::UnitVec3::exact_x())),
            param_start: 0.0,
            param_end: 1.0,
        };
        let certified = EdgeCurve::certify(
            spec,
            p0,
            p1,
            &src_lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap();

        let bridge = |k: SurfaceKey| src_keys.iter().position(|s| *s == k).map(|i| dst_keys[i]);
        let moved = certified
            .with_remapped_surfaces(bridge)
            .expect("every named surface has a destination");

        // The handles moved, each with its own image, and no image did.
        let images = |curve: &EdgeCurve<f64>, keys: [SurfaceKey; 2]| {
            let (pair, row) = curve
                .description()
                .shared_row()
                .expect("a line in two planes");
            assert_eq!(pair, SurfacePair::new(keys[0], keys[1]));
            keys.map(|k| format!("{:?}", row.image_on(pair, k)))
        };
        assert_eq!(
            images(&moved, [dst_keys[0], dst_keys[1]]),
            images(&certified, [src_keys[0], src_keys[1]])
        );
        // Nothing else did.
        assert_eq!(
            format!("{:?}", moved.carrier()),
            format!("{:?}", certified.carrier())
        );
        assert_eq!(moved.params(), certified.params());
        assert_eq!(
            format!("{:?}", moved.certificate()),
            format!("{:?}", certified.certificate()),
            "the certificate travels verbatim — the geometry did not change"
        );
        // And the moved copy is genuinely certified AGAINST the
        // destination's surfaces: re-certification there agrees, which
        // is the claim the graft's `RemapKeys` bridge relies on.
        moved
            .recertify(
                p0,
                p1,
                &dst_lookup,
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified(),
            )
            .unwrap();

        // A remap that cannot answer writes nothing.
        assert!(
            certified.with_remapped_surfaces(|_| None).is_none(),
            "a dangling handle is never written"
        );
        // A description with no surface keys survives any remap.
        let mapped_only = EdgeCurve::certify(
            line_spec(p0, p1),
            p0,
            p1,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap();
        let same = mapped_only
            .with_remapped_surfaces(|_| None)
            .expect("a MappedCurve names no surface");
        assert_eq!(
            format!("{:?}", same.description()),
            format!("{:?}", mapped_only.description())
        );
    }

    #[test]
    fn intersection_certifies_against_both_planes() {
        // The unit-cube edge x ∈ [0,1], y = 0, z = 0 as the intersection
        // of the bottom plane (z = 0) and front plane (y = 0).
        let (keys, lookup) = table(vec![
            Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            },
            Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
            },
        ]);
        let p0 = Point3::origin();
        let p1 = Point3::new(1.0, 0.0, 0.0);
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(keys[0], keys[1]),
                selector: crate::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
            },
            carrier: StatedCurve::new(Curve3::line(p0, geom_core::UnitVec3::exact_x())),
            param_start: 0.0,
            param_end: 1.0,
        };
        EdgeCurve::certify(
            spec.clone(),
            p0,
            p1,
            &lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap();

        // Both-surface teeth: a carrier lying ON keys[0] but definitely
        // off keys[1] fails keys[1]'s residual specifically.
        let mut bad = spec.clone();
        bad.carrier = StatedCurve::new(Curve3::Line(geom::Line {
            origin: Point3::new(0.0, 0.5, 0.0), // on z = 0, off y = 0
            dir: geom_core::UnitVec3::exact_x(),
        }));
        let err = EdgeCurve::certify(
            bad,
            Point3::new(0.0, 0.5, 0.0),
            Point3::new(1.0, 0.5, 0.0),
            &lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap_err();
        assert!(
            matches!(
                err,
                CertifyError::ResidualExceeded {
                    check: CertCheck::SurfaceResidual { surface },
                    sample: 0,
                    ..
                } if surface == keys[1]
            ),
            "{err:?}"
        );

        // A displaced witness fails the witness checks.
        let mut bad = spec.clone();
        bad.description = EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(keys[0], keys[1]),
            selector: crate::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.25)),
        };
        let err = EdgeCurve::certify(
            bad,
            p0,
            p1,
            &lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap_err();
        assert!(
            matches!(
                err,
                CertifyError::ResidualExceeded {
                    check: CertCheck::WitnessSurfaceResidual { surface },
                    sample: NOT_A_SAMPLE,
                    ..
                } if surface == keys[0]
            ),
            "{err:?}"
        );

        // Same surface twice is structurally malformed.
        let mut bad = spec.clone();
        bad.description = EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(keys[0], keys[0]),
            selector: crate::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
        };
        assert_eq!(
            EdgeCurve::certify(
                bad,
                p0,
                p1,
                &lookup,
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified()
            )
            .unwrap_err(),
            CertifyError::IntersectionSameSurface { key: keys[0] }
        );

        // A stale key is a typed error.
        let mut bad = spec.clone();
        bad.description = EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(keys[0], SurfaceKey::default()),
            selector: crate::CurveSelector::Witness(Point3::new(0.5, 0.0, 0.0)),
        };
        assert_eq!(
            EdgeCurve::certify(
                bad,
                p0,
                p1,
                &lookup,
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified()
            )
            .unwrap_err(),
            CertifyError::UnresolvedSurface {
                key: SurfaceKey::default()
            }
        );
    }

    /// **A line in two planes is certified by lying on both, at any angle**
    /// (C2): two copies of one plane, two facets that stay within ε of each
    /// other's plane as far as they reach, an angle in the band, and a clear
    /// one, over a reach read whole and over one read from below alone. The
    /// same line lifted off the first plane, past the band, is refused on it.
    #[test]
    fn a_line_of_two_planes_is_certified_at_any_angle() {
        let reach = geom_core::test_support::fixture_lever(1.0);
        for reach in [
            crate::ReachBounds::exact(reach),
            crate::ReachBounds::below_only(reach),
        ] {
            for angle in [0.0, 0.8 * eps(), 3.0 * eps(), 0.1] {
                let leaning = Vec3::new(0.0, -angle.sin(), angle.cos());
                let (keys, lookup) = table(
                    [Vec3::unit_z(), leaning]
                        .map(|axis| Surface::Plane {
                            frame: geom::Frame::new(Point3::origin(), axis, Vec3::unit_x()),
                        })
                        .to_vec(),
                );
                let line_at = |z: f64| {
                    let at = |x: f64| Point3::new(x, 0.0, z);
                    let spec = EdgeCurveSpec {
                        description: EdgeDescriptionSpec::Intersection {
                            pair: SurfacePair::new(keys[0], keys[1]),
                            selector: crate::CurveSelector::Witness(at(0.5)),
                        },
                        carrier: StatedCurve::new(Curve3::line(
                            at(0.0),
                            geom_core::UnitVec3::exact_x(),
                        )),
                        param_start: 0.0,
                        param_end: 1.0,
                    };
                    let lane = NurbsLane::certified();
                    EdgeCurve::certify(spec, at(0.0), at(1.0), &lookup, reach, band(), lane)
                };
                line_at(0.0).unwrap_or_else(|e| panic!("{angle:e}: {e:?}"));
                let off = line_at(20.0 * eps());
                assert!(
                    matches!(
                        off,
                        Err(CertifyError::ResidualExceeded {
                            check: CertCheck::SurfaceResidual { surface },
                            ..
                        }) if surface == keys[0]
                    ),
                    "{angle:e}: {off:?}"
                );
            }
        }
    }

    #[test]
    fn a_wrap_edge_certifies_wherever_the_construction_cut() {
        // Cylinder about +z through the origin, u_ref at +x. A wrap
        // edge sits where its construction cut the wall (D1), so the
        // ruling at u = 0 and its antipode both certify; a ruling off
        // the surface does not.
        let r = 2.0;
        let (keys, lookup) = table(vec![Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        }]);
        let p0 = Point3::new(r, 0.0, 0.0);
        let p1 = Point3::new(r, 0.0, 3.0);
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::wrap(keys[0]),
            carrier: StatedCurve::new(Curve3::line(p0, geom_core::UnitVec3::exact_z())),
            param_start: 0.0,
            param_end: 3.0,
        };
        EdgeCurve::certify(
            spec.clone(),
            p0,
            p1,
            &lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap();

        let q0 = Point3::new(-r, 0.0, 0.0);
        let q1 = Point3::new(-r, 0.0, 3.0);
        let mut antipode = spec.clone();
        antipode.carrier = StatedCurve::new(Curve3::line(q0, geom_core::UnitVec3::exact_z()));
        let cut = EdgeCurve::certify(
            antipode,
            q0,
            q1,
            &lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap();
        let chart = cut
            .description()
            .chart()
            .expect("a wrap edge is a chart image");
        assert!(chart.wrap, "the antipodal ruling carries the wrap flag");
        assert!(
            (chart.pcurve.eval(0.0).x - core::f64::consts::PI).abs() < 1e-12,
            "its image is the iso line at its own chart u: {:?}",
            chart.pcurve.eval(0.0)
        );
        let (o0, o1) = (
            Point3::new(r + 1.0, 0.0, 0.0),
            Point3::new(r + 1.0, 0.0, 3.0),
        );
        let mut off = spec.clone();
        off.carrier = StatedCurve::new(Curve3::line(o0, geom_core::UnitVec3::exact_z()));
        assert!(
            EdgeCurve::certify(
                off,
                o0,
                o1,
                &lookup,
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified()
            )
            .is_err(),
            "a ruling off the cylinder is no image of it"
        );

        // A seam on a plane is malformed.
        let (pkeys, plookup) = table(vec![Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        }]);
        let mut bad = spec.clone();
        bad.description = EdgeDescriptionSpec::wrap(pkeys[0]);
        assert_eq!(
            EdgeCurve::certify(
                bad,
                p0,
                p1,
                &plookup,
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified()
            )
            .unwrap_err(),
            CertifyError::WrapOnNonPeriodic
        );
    }

    /// **A derived image of either spline kind is bounded over the span,
    /// and a line's is sampled** ([`ImageBound`]): a stored periodic spline
    /// never falls to the samples alone. The certificate reads one through
    /// its clamped view, a spline; handed the stored loop itself, the bound
    /// takes that view, and refuses the loop lifted off the plane.
    #[test]
    fn a_periodic_carriers_derived_image_is_bounded_as_a_splines_is() {
        let (keys, _) = table(vec![Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        }]);
        let surface = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let resolved = Resolved::Chart {
            surface,
            key: keys[0],
            image: None,
            wrap: false,
            declared: None,
        };
        let (p0, p1) = (Point3::origin(), Point3::new(1.0, 0.0, 0.0));
        let quarter = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
        let loop_ = geom::PeriodicNurbs3::new(
            3,
            vec![0.0, 0.25, 0.5, 0.75],
            quarter.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
            1.0,
        )
        .unwrap();
        let derived = |carrier: Curve3<f64>| {
            matches!(
                ImageBound::of(&resolved, &carrier),
                ImageBound::Derived { .. }
            )
        };
        let carrier = Curve3::Periodic(std::sync::Arc::new(loop_));
        assert!(derived(carrier.clone()));
        let spec = EdgeCurveSpec {
            carrier: StatedCurve::new(carrier),
            param_start: 0.0,
            param_end: 0.75,
            ..line_spec(p0, p1)
        };
        let bound = |z: f64| {
            let at = Surface::Plane {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()),
            };
            analytic_chart_bound(&spec, &at, band(), |c, w, s, b| {
                crate::pcurve_cache::limb2_offset_sup(
                    c,
                    w,
                    s,
                    crate::pcurve_cache::Limb2Locus::Face,
                    b,
                )
            })
        };
        assert!(
            matches!(bound(0.0), Ok(Some(b)) if b <= band().zero()),
            "{:?}",
            bound(0.0)
        );
        assert!(
            matches!(bound(1e-3), Err(CertifyError::Incidence(_))),
            "{:?}",
            bound(1e-3)
        );
        assert!(derived(geom::test_support::nurbs_segment(p0, p1)));
        assert!(!derived(line_spec(p0, p1).carrier.curve().clone()));
    }

    /// **A carrier's distance goes with its surface, however the pair is
    /// ordered** ([`Certificate::carrier_off`]). A spline 0.1 of the band off
    /// one plane and 0.7 off another, square to it: an image half the band
    /// off the carrier is on the first and not on the second. The planes are
    /// of one kind, so the limbs read them in the pair's order, which is the
    /// order their keys were minted in: asked in both, from a certificate
    /// proved here and from one held from the other order. Red if a distance
    /// is taken by its place in the pair at the door or in the certificate
    /// held.
    #[test]
    fn a_carriers_distance_goes_with_its_surface_in_either_order() {
        use crate::locus_certificate::{Certified, counts};
        let eps = band().zero();
        // Two unit cylinders along `x`, which cross square to each other there.
        let under = |normal: Vec3<f64>| Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin() - normal, Vec3::unit_x(), normal),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let near = under(Vec3::unit_z());
        let far = under(Vec3::unit_y());
        let at = |x: f64| Point3::new(x, 0.7 * eps, 0.1 * eps);
        let (p0, p1) = (at(0.0), at(1.0));
        let net = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![p0, p1],
            vec![1.0, 1.0],
        )
        .unwrap();
        let carrier = Curve3::Nurbs(std::sync::Arc::new(net));
        let image = crate::OffBy::enclosed(geom_core::Interval::from_bounds(0.0, 0.5 * eps));

        let door = |swap: bool, kept: &[Kept<f64>]| {
            let (keys, lookup) = table(if swap {
                vec![far.clone(), near.clone()]
            } else {
                vec![near.clone(), far.clone()]
            });
            let [near, far] = if swap {
                [keys[1], keys[0]]
            } else {
                [keys[0], keys[1]]
            };
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(near, far),
                    selector: CurveSelector::Witness(at(0.5)),
                },
                carrier: StatedCurve::new(carrier.clone()),
                param_start: 0.0,
                param_end: 1.0,
            };
            let reach = crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0));
            let before = counts::of(Certified::Locus);
            let edge = EdgeCurve::attach(spec, p0, p1, lookup, reach, band(), None, kept).unwrap();
            let after = counts::of(Certified::Locus);
            let on = [near, far].map(|k| {
                let row = crate::ImageOff::Row(image);
                edge.certificate().image_within(k, row, band()).is_some()
            });
            assert_eq!(on, [true, false], "swapped: {swap}, kept: {}", kept.len());
            (edge, (after.0 - before.0, after.1 - before.1))
        };
        for swap in [false, true] {
            let (edge, counted) = door(swap, &[]);
            assert_eq!(counted, (0, 1), "proved here");
            let (_, counted) = door(!swap, &[Kept::of_edge(&edge)]);
            assert_eq!(counted, (1, 0), "read from the other order's");
        }
    }

    /// **`OnPair` meters incidence on both surfaces, and nothing about
    /// how they meet.** A line in the floor `z = 0` along the generator
    /// of a cylinder resting on it certifies as the pair (a tangency the
    /// certificate does not judge); lifted off the cylinder by `1e-3` it
    /// refuses on that surface's residual; one surface named twice is
    /// no pair; and a spline along the generator certifies, its distance
    /// from each surface bounded between the samples
    /// (`tests/analytic_rung3_certificate.rs` has the one that leaves).
    #[test]
    fn on_pair_meters_incidence_on_both_surfaces() {
        let (keys, lookup) = table(vec![
            Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            },
            Surface::Cylinder {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_y(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
        ]);
        let pair = SurfacePair::new(keys[0], keys[1]);
        let (p0, p1) = (Point3::origin(), Point3::new(0.0, 2.0, 0.0));
        let on = |p0, p1| EdgeCurveSpec {
            description: EdgeDescriptionSpec::on_pair(pair),
            ..line_spec(p0, p1)
        };
        let certified = EdgeCurve::certify(
            on(p0, p1),
            p0,
            p1,
            &lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .expect("a generator on both surfaces certifies as their pair");
        assert!(matches!(
            certified.description(),
            EdgeDescription::OnPair { pair: got } if *got == pair
        ));
        let lift = Vec3::new(0.0, 0.0, -1e-3);
        let (q0, q1) = (p0 + lift, p1 + lift);
        assert!(
            matches!(
                EdgeCurve::certify(
                    on(q0, q1),
                    q0,
                    q1,
                    &lookup,
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    band(),
                    NurbsLane::certified()
                )
                .unwrap_err(),
                CertifyError::ResidualExceeded {
                    check: CertCheck::SurfaceResidual { .. },
                    ..
                }
            ),
            "a carrier off a surface of the pair refuses on its residual"
        );
        let mut twice = on(p0, p1);
        twice.description = EdgeDescriptionSpec::on_pair(SurfacePair::new(keys[0], keys[0]));
        assert_eq!(
            EdgeCurve::certify(
                twice,
                p0,
                p1,
                &lookup,
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified()
            )
            .unwrap_err(),
            CertifyError::IntersectionSameSurface { key: keys[0] }
        );
        let mut spline = on(p0, p1);
        spline.carrier = StatedCurve::new(geom::test_support::nurbs_segment(p0, p1));
        spline.param_end = 1.0;
        EdgeCurve::certify(
            spline,
            p0,
            p1,
            &lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .expect("a spline along the generator is bounded on both surfaces");
    }

    #[test]
    fn a_nurbs_carrier_on_a_line_spec_refuses_and_poison_is_the_boxs_to_refuse() {
        let p0 = Point3::origin();
        let p1 = Point3::new(1.0, 0.0, 0.0);
        let certify = |spec: EdgeCurveSpec<f64>, a, b| {
            EdgeCurve::certify(
                spec,
                a,
                b,
                |_| Err(crate::SurfaceMiss::Stale),
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                NurbsLane::certified(),
            )
            .unwrap_err()
        };
        // A spline carrier whose description names no surface has no bound.
        let mut spec = line_spec(p0, p1);
        spec.carrier = StatedCurve::new(geom::test_support::nurbs_segment(p0, p1));
        assert_eq!(certify(spec, p0, p1), CertifyError::Unimplemented);
        // A net that carries poison bounds no region: the session box has
        // no cover of the edge, refused first and by its cause, a defect.
        let mut spec = line_spec(p0, p1);
        spec.carrier = StatedCurve::new(geom::test_support::poisoned_nurbs_segment());
        let err = certify(spec, p0, p1);
        assert!(
            matches!(
                err,
                CertifyError::SessionBoxUncovered {
                    why: crate::session_box::EdgeUncoveredCause::Carrier {
                        what: geom::cover::Unknown::PoisonedNet,
                        ..
                    }
                }
            ),
            "{err:?}"
        );
        assert_eq!(
            err.ending(crate::recourse::Reading::Build),
            Some(crate::recourse::defect_ending(crate::recourse::Reading::Build).to_owned())
        );
        // Poisoned endpoints: typed, no panic (totality). The end that is
        // not a finite point leaves the edge no cover, refused first.
        let nan = Point3::new(f64::NAN, 0.0, 0.0);
        assert_eq!(
            certify(line_spec(p0, p1), nan, p1),
            CertifyError::SessionBoxUncovered {
                why: crate::session_box::EdgeUncoveredCause::Ends
            }
        );
    }

    /// A full-period circle carrier (the scaffolding self-loop case):
    /// coincident endpoints, params (0, τ) — certifiable because the
    /// interval is a stored certified cache (module docs).
    #[test]
    fn full_period_circle_certifies() {
        use core::f64::consts::TAU;
        let center = Point3::new(1.0, 2.0, 3.0);
        let p = Point3::new(2.0, 2.0, 3.0); // center + u_ref·r
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Scaffold(MappedCurve::whole(
                MappedSource::RevolvedPoint {
                    point: Point2::new(2.0, 2.0),
                    place: Affine3::translation(Vec3::new(0.0, 0.0, 3.0)),
                    axis: geom::Line {
                        origin: center,
                        dir: geom_core::UnitVec3::exact_z(),
                    },
                    angle: TAU,
                },
            )),
            carrier: StatedCurve::new(Curve3::circle(
                center,
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )),
            param_start: 0.0,
            param_end: TAU,
        };
        EdgeCurve::certify(
            spec.clone(),
            p,
            p,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap();
    }

    /// A placed-arc mapped curve against a circle carrier: the
    /// counterclockwise quarter of the unit circle, certified against
    /// its Circle3.
    #[test]
    fn placed_arc_certifies_against_circle_carrier() {
        use core::f64::consts::FRAC_PI_2;
        let place = Affine3::translation(Vec3::new(0.0, 0.0, 1.0));
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Scaffold(MappedCurve::whole(
                MappedSource::PlacedSegment {
                    segment: SketchSegment::Arc {
                        a: Point2::new(1.0, 0.0),
                        b: Point2::new(0.0, 1.0),
                        arc: Arc2 {
                            centre: Point2::new(0.0, 0.0),
                            radius: 1.0,
                            sweep: FRAC_PI_2,
                        },
                    },
                    place,
                },
            )),
            carrier: StatedCurve::new(Curve3::circle(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )),
            param_start: 0.0,
            param_end: FRAC_PI_2,
        };
        let p0 = Point3::new(1.0, 0.0, 1.0);
        let p1 = Point3::new(0.0, 1.0, 1.0);
        EdgeCurve::certify(
            spec.clone(),
            p0,
            p1,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap();
    }

    /// D4 ¶1 (i)/(iv), at every reading: the band-decided arms of one
    /// sized decision — its undecided margin and its Zero verdict — end
    /// in one ending, each quoting the tolerance its own margin gives;
    /// its sign-certain arm shares the lever at a build and ends in the
    /// file's defect ending over stored geometry, at rest.
    /// The pairs: `NotTransverse` with the transversality check's
    /// escalation, the lane's `NotTransverse` with its per-sample
    /// escalation, `NotSecondOrderSeparated` with the second-order and
    /// tube checks'.
    #[test]
    fn each_two_tolerance_pair_ends_in_one_recourse() {
        use crate::edge_nurbs::PlaneNurbsRefusal as P;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cause = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let zero = Refused::Zero(Classified {
            margin: MarginDiag::value(5e-10),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
        });
        let cross = "Recourse: move the geometry so the surfaces cross at a clearer angle";
        let curve = "Recourse: move the geometry so the faces curve apart more clearly where \
                     they touch";
        let escalated = |check| CertifyError::Escalated {
            check,
            sample: 1,
            cause,
        };
        for reading in [Reading::Build, Reading::AtRest] {
            let end = |e: CertifyError| e.ending(reading).unwrap();
            let lane = |p: P| p.ending(reading);
            let pairs = [
                (
                    CertCheck::Transversality,
                    end(CertifyError::NotTransverse {
                        lever: None,
                        sample: 1,
                        verdict: zero,
                    }),
                    end(escalated(CertCheck::Transversality)),
                    cross,
                    "angle",
                ),
                (
                    CertCheck::Transversality,
                    lane(P::NotTransverse {
                        sample: 1,
                        lever: crate::ssi::PointLever::Extent,
                        verdict: zero,
                    }),
                    lane(P::TransversalityEscalated { sample: 1, cause }),
                    cross,
                    "angle",
                ),
                (
                    CertCheck::TangentSecondOrder,
                    end(CertifyError::NotSecondOrderSeparated {
                        sample: 1,
                        verdict: zero,
                    }),
                    end(escalated(CertCheck::TangentSecondOrder)),
                    curve,
                    "curvature difference",
                ),
                (
                    CertCheck::TangentTube,
                    end(CertifyError::TubeNotSeparated { verdict: zero }),
                    end(escalated(CertCheck::TangentTube)),
                    curve,
                    "curvature difference",
                ),
                (
                    CertCheck::TransversalityTube,
                    lane(P::TubeStraddles {
                        verdict: zero,
                        boxes: 4,
                        stop: None,
                    }),
                    end(escalated(CertCheck::TransversalityTube)),
                    cross,
                    "angle",
                ),
            ];
            for (check, at_zero, in_band, lever, size) in pairs {
                let offer = |below: &str| {
                    format!(
                        "{lever}, or, if this {size} is intended, tighten the tolerance below \
                         {below} m"
                    )
                };
                assert_eq!(at_zero, offer("5e-11"), "{reading:?}");
                assert_eq!(in_band, offer("5e-10"), "{reading:?}");
                let definite = check.recourse(RefusedArm::SignCertain(None), reading);
                match (reading, check) {
                    // A tube's margin is a lower bound: its definite
                    // refusal is the certificate's limit, not a stored
                    // contradiction.
                    (Reading::Build, _)
                    | (_, CertCheck::TangentTube | CertCheck::TransversalityTube) => {
                        assert_eq!(definite, lever, "{reading:?} {check:?}");
                    }
                    (Reading::AtRest, _) => {
                        assert_eq!(definite, KERNEL_OR_FILE_DEFECT_ENDING, "{reading:?}");
                    }
                }
                for msg in [&at_zero, &in_band, &definite] {
                    assert!(msg.matches("Recourse:").count() <= 1, "{msg}");
                    assert!(!msg.contains("declare"), "{msg}");
                }
            }
        }
    }

    /// The tangent tube's construction site carries the verdict its
    /// margin classified, with the reporting margin: a sagitta inside the
    /// zero band (positive, and exactly zero) is `Zero`, a drift past the
    /// sampled separation is `Negative`, a clear margin passes, at `f64`
    /// and at `Interval` (a point enclosure there).
    #[test]
    fn the_tangent_tube_site_carries_its_verdict() {
        use geom_core::Interval;
        use geom_core::interval::certification::Certification;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let point = Interval::point;
        let zero = |m| {
            Refused::Zero(Classified {
                margin: m,
                band,
                predicate: crate::WedgeRead::TubeMargin.erased(),
            })
        };
        let rows = [
            (
                (1e-9, 0.0),
                Some((
                    zero(MarginDiag::value(5e-10)),
                    zero(MarginDiag::enclosure(5e-10, 5e-10)),
                )),
                "5e-10 m: in the zero band",
            ),
            (
                (1e-9, 1e-9),
                Some((
                    zero(MarginDiag::value(0.0)),
                    zero(MarginDiag::enclosure(0.0, 0.0)),
                )),
                "exactly zero",
            ),
            (
                (0.0, 1.0),
                Some((
                    Refused::Negative {
                        margin: MarginDiag::value(-0.5),
                    },
                    Refused::Negative {
                        margin: MarginDiag::enclosure(-0.5, -0.5),
                    },
                )),
                "the drift swamps κ_min",
            ),
            ((1.0, 0.0), None, "a clear margin passes"),
        ];
        // Sagitta `(κ_min − drift)·1²/2`.
        for ((kappa_min, drift), want, why) in rows {
            let refused = |verdict| Err(CertifyError::TubeNotSeparated { verdict });
            let (at_f64, at_interval) = match want {
                Some((f, i)) => (refused(f), refused(i)),
                None => (Ok(()), Ok(())),
            };
            assert_eq!(
                tube_separated(
                    kappa_min,
                    drift,
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    band
                ),
                at_f64,
                "f64: {why}"
            );
            assert_eq!(
                tube_separated(
                    point(kappa_min),
                    point(drift),
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(point(1.0))),
                    band
                ),
                at_interval,
                "Interval: {why}"
            );
        }
    }

    /// Each arm of a split verdict ends as its own arm, at every
    /// reading. A span a smaller tolerance decides forward quotes it; a
    /// span of no length or reversed, in band or past it, and the winding
    /// bound's refusal, are sides no construction mints: built by hand,
    /// they end in the lever at a build and over stored geometry in the
    /// defect ending (D4 ¶1 (iv)); an enclosure across zero, which shows neither a size nor its
    /// absence, ends in the lever alone. The tangent tube's Zero is
    /// band-decided and its Negative the
    /// certificate's limit, the lever alone everywhere; the plane × NURBS
    /// tube's Zero quotes `m/K` where its clearance is positive, and a
    /// zero or negative transversality there ends as the transversality
    /// decision's refused side does. No Negative arm offers a tolerance.
    #[test]
    fn each_split_verdict_ends_as_its_own_arm() {
        use crate::edge_nurbs::PlaneNurbsRefusal as P;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let span = "Recourse: move the geometry so this edge runs forward over a clear length";
        let cross = "Recourse: move the geometry so the surfaces cross at a clearer angle";
        let curve = "Recourse: move the geometry so the faces curve apart more clearly where \
                     they touch";
        let tube = |verdict| {
            CertifyError::PlaneNurbs(P::TubeStraddles {
                verdict,
                boxes: 4,
                stop: None,
            })
        };
        let separated = |verdict| CertifyError::TubeNotSeparated { verdict };
        let forward = |verdict| CertifyError::IntervalNotForward { verdict };
        let zero = |m| {
            Refused::Zero(Classified {
                margin: MarginDiag::value(m),
                band,
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            })
        };
        let negative = |m| Refused::Negative {
            margin: MarginDiag::value(m),
        };
        for reading in [Reading::Build, Reading::AtRest] {
            let tightened = |lever: &str, size: &str, below: &str| {
                format!(
                    "{lever}, or, if this {size} is intended, tighten the tolerance below {below} m"
                )
            };
            let lever = |lever: &str| Some(lever.to_owned());
            // A side no construction mints, built by hand.
            let unminted = |at_build: &str| match reading {
                Reading::Build => lever(at_build),
                Reading::AtRest => Some(KERNEL_OR_FILE_DEFECT_ENDING.to_owned()),
            };
            let winding = "Recourse: move the geometry so this arc stays clearly short of a full \
                           turn";
            let rows = [
                (
                    forward(zero(5e-10)),
                    Some(tightened(span, "length", "5e-11")),
                ),
                (forward(zero(0.0)), unminted(span)),
                (forward(zero(-5e-10)), unminted(span)),
                // An enclosure across zero shows no size, nor that there
                // is none: the lever alone, its payload printing it.
                (
                    CertifyError::IntervalNotForward {
                        verdict: Refused::Zero(Classified {
                            margin: MarginDiag::enclosure(-2e-10, 3e-10),
                            band,
                            predicate: geom_core::test_support::StandIn::Reading.erased(),
                        }),
                    },
                    lever(span),
                ),
                (forward(negative(-1e-3)), unminted(span)),
                (CertifyError::WindingExceeded, unminted(winding)),
                (
                    separated(zero(5e-10)),
                    Some(tightened(curve, "curvature difference", "5e-11")),
                ),
                (separated(zero(0.0)), lever(curve)),
                (separated(negative(-0.5)), lever(curve)),
                // The tube's clearance is a lower bound: `0` is a straddle,
                // which keeps the lever at every door.
                (tube(zero(5e-10)), Some(tightened(cross, "angle", "5e-11"))),
                (tube(zero(0.0)), lever(cross)),
                (tube(negative(-5e-9)), lever(cross)),
            ];
            for (error, want) in rows {
                let got = error.ending(reading).unwrap();
                assert_eq!(Some(&got), want.as_ref(), "{reading:?}: {error:?}");
                if let Some((_, RefusedArm::SignCertain(_))) = error.decision() {
                    assert!(
                        !got.contains("tighten"),
                        "a Negative arm offers a tolerance: {got}"
                    );
                }
            }
        }
    }

    /// **A tube straddle never ends as a defect.** The lane's tube
    /// clearance is a lower bound that reads `0` wherever an enclosure
    /// straddles, so its refusal ends in the lever at a build, at rest and
    /// at the import door (where a zero lies within every ε_in, so the
    /// door's sentence leads), on every route, and never in a dead end.
    #[test]
    fn a_tube_straddle_keeps_the_lever_at_every_door() {
        use crate::edge_nurbs::PlaneNurbsRefusal as P;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let straddle = Refused::Zero(Classified {
            margin: MarginDiag::value(0.0),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
        });
        let lever = "Recourse: move the geometry so the surfaces cross at a clearer angle";
        for at in [
            ReadAt::Run(Reading::Build),
            ReadAt::Run(Reading::AtRest),
            ReadAt::File(FileCoincidence::new(1e-12)),
        ] {
            let lane = P::TubeStraddles {
                verdict: straddle,
                boxes: 4,
                stop: None,
            };
            let edge = CertifyError::PlaneNurbs(lane);
            let analytic = crate::edge_nurbs::AnalyticRung3Refusal::TubeStraddles {
                verdict: straddle,
                boxes: 4,
                stop: None,
            };
            let ssi = crate::ssi::SsiError::TubeStraddles {
                verdict: straddle,
                boxes: 4,
                stop: None,
            };
            let mut endings = vec![
                Some(lane.ending(at)),
                edge.ending(at),
                Some(analytic.ending(at)),
            ];
            if let ReadAt::Run(reading) = at {
                endings.push(Some(ssi.ending(reading)));
            }
            for got in endings {
                let got = got.unwrap();
                assert!(
                    got.ends_with(lever) && !got.contains("There is no way through"),
                    "{at:?}: {got}"
                );
            }
        }
    }

    /// **A proved-zero span ends by its unminted side**: a zero the
    /// symbolic tier proved, its rounded number outside the zero band,
    /// ends in the defect ending: at rest naming the kernel or the file,
    /// and at the import door past ε_in the file.
    #[test]
    fn a_proved_zero_span_ends_by_its_side_at_rest_and_at_the_import_door() {
        use geom_core::sym::with_session;
        use geom_core::{Margin, ParamSymbol, Sym, SymBudget};

        let band = Band::new(1e-9, 1e-8).unwrap();
        // `x·3/3 − x` at this `x` rounds to 3.7e-9 m; the symbolic tier
        // proves it zero.
        let (proved, _) = with_session(
            SymBudget {
                max_terms: 64,
                max_degree: 8,
            },
            || {
                let x = Sym::param(ParamSymbol::new(0xa8), 23_456_789.1_f64);
                let three = Sym::from_f64(3.0);
                crate::dihedral::decide_positive(
                    geom_core::test_support::StandIn::Reading,
                    Margin::of(x * three / three - x),
                    band,
                )
                .map_err(geom_core::Escalation::erased)
                .unwrap_err()
            },
        );
        let verdict = Refused::rejected(&proved).unwrap();
        assert!(
            matches!(verdict, Refused::Zero(Classified { margin, .. }) if margin.marked_proven()),
            "the fixture is a proved zero: {verdict:?}"
        );
        let span = CertifyError::IntervalNotForward { verdict };
        assert_eq!(
            span.ending(Reading::AtRest).as_deref(),
            Some(KERNEL_OR_FILE_DEFECT_ENDING),
            "at rest"
        );
        assert_eq!(
            span.ending(FileCoincidence::new(1e-12)).as_deref(),
            Some(DAMAGED_FILE_ENDING),
            "at the import door past ε_in"
        );
    }

    /// **A refusal on the span checks' unminted side, built by hand,
    /// renders at every door and ends as the door's own refusal of that
    /// reading does** (`[failure]`): a public render of a value a caller
    /// built is input, so it never panics. Each of the hand-built
    /// refusals, and `recourse` on its check's arm, ends as the
    /// [`CertifyError::StatedInterval`] a public door returns for the
    /// same reading: the check's lever at a build, the kernel's or the
    /// file's defect at rest, and the file's at the import door.
    #[test]
    fn a_hand_built_unminted_refusal_renders_at_every_door() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let in_band = Indeterminate {
            margin: MarginDiag::value(-5e-9),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let reversed = Refused::Negative {
            margin: MarginDiag::value(-1e-3),
        };
        let escalated = |check| CertifyError::Escalated {
            check,
            sample: 0,
            cause: in_band,
        };
        let rows = [
            (
                CertifyError::IntervalNotForward { verdict: reversed },
                StatedSpan::Forward(ForwardReading::Decided(reversed)),
            ),
            (
                escalated(CertCheck::ParamSpan),
                StatedSpan::Forward(ForwardReading::InBand(in_band)),
            ),
            (
                CertifyError::WindingExceeded,
                StatedSpan::Winding(WindingReading::Exceeded),
            ),
            (
                escalated(CertCheck::ParamWinding),
                StatedSpan::Winding(WindingReading::InBand(in_band)),
            ),
        ];
        let doors = [
            (ReadAt::Run(Reading::Build), None),
            (
                ReadAt::Run(Reading::AtRest),
                Some(KERNEL_OR_FILE_DEFECT_ENDING),
            ),
            (
                ReadAt::File(FileCoincidence::new(1e-12)),
                Some(DAMAGED_FILE_ENDING),
            ),
        ];
        for (error, refused) in rows {
            let lever = format!("Recourse: {}", refused.decision().lever());
            let stated = CertifyError::StatedInterval { refused };
            for (at, defect) in doors {
                let want = defect.map_or_else(|| lever.clone(), str::to_owned);
                assert_eq!(error.ending(at), Some(want.clone()), "{error:?} at {at:?}");
                assert_eq!(
                    error.ending(at),
                    stated.ending(at),
                    "{error:?} at {at:?} ends as the door's refusal"
                );
                assert_eq!(
                    error.render(at),
                    format!("{error}. {want}"),
                    "{error:?} at {at:?}"
                );
                assert_eq!(
                    refused.check().recourse(refused.arm(), at),
                    want,
                    "recourse({:?}, {:?}) at {at:?}",
                    refused.check(),
                    refused.arm()
                );
            }
        }
        for (check, decision) in [
            (CertCheck::ParamSpan, SpanDecision::Forward),
            (CertCheck::ParamWinding, SpanDecision::Winding),
        ] {
            assert_eq!(
                check.recourse(RefusedArm::SignCertain(None), Reading::Build),
                format!("Recourse: {}", decision.lever()),
                "{check:?}"
            );
        }
    }

    /// **A stored arc past a full turn at a caller's finer band ends
    /// typed** (`[failure]`): the winding decision passes a headroom its
    /// band reads as zero, so an arc certified at a coarse band can lie
    /// past a turn by up to it, and a public re-certification at a finer
    /// band, the caller's, reads it past one — past the band, or in band
    /// wholly below zero. Each refuses as the door's input, ending in the
    /// winding lever at a build and in the damaged file's ending at the
    /// import door past ε_in, and neither panics; every re-certification
    /// door, the one the tier-3 validator reads through among them,
    /// refuses it alike.
    #[test]
    fn a_stored_arc_past_a_turn_at_a_callers_finer_band_ends_typed() {
        let circle = Curve3::circle(
            Point3::origin(),
            geom_core::Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            geom_core::Vec3::unit_x(),
        );
        let t1 = core::f64::consts::TAU + 5e-7;
        let spec = EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), 0.0, t1).unwrap();
        let (start, end) = (spec.carrier.eval(0.0), spec.carrier.eval(t1));
        let coarse = Band::new(1e-6, 1e-5).unwrap();
        let minted = EdgeCurve::certify(
            spec,
            start,
            end,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            coarse,
            NurbsLane::certified(),
        )
        .expect("a headroom the coarse band reads as zero passes");
        let lever = "Recourse: move the geometry so this arc stays clearly short of a full turn";
        for (finer, in_band) in [
            (Band::new(1e-9, 1e-8).unwrap(), false),
            (Band::new(1e-7, 1e-6).unwrap(), true),
        ] {
            let error = minted
                .recertify(
                    start,
                    end,
                    |_| Err(crate::SurfaceMiss::Stale),
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    finer,
                    NurbsLane::certified(),
                )
                .unwrap_err();
            let CertifyError::StatedInterval {
                refused: StatedSpan::Winding(reading),
            } = error
            else {
                panic!("{finer:?}: {error:?}");
            };
            assert_eq!(
                matches!(reading, WindingReading::InBand(_)),
                in_band,
                "{finer:?}: {error:?}"
            );
            let built = error.render(Reading::Build);
            assert!(built.ends_with(lever), "{finer:?}: {built}");
            assert_eq!(
                error.ending(FileCoincidence::new(1e-12)).as_deref(),
                Some(DAMAGED_FILE_ENDING),
                "{finer:?} at the import door"
            );
            let kernels = minted
                .recertify_stated(
                    start,
                    end,
                    |_| Err(crate::SurfaceMiss::Stale),
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    finer,
                    NurbsLane::certified(),
                    None,
                )
                .unwrap_err();
            assert_eq!(
                kernels, error,
                "{finer:?}: the validator's door refuses it alike, typed"
            );
        }
    }

    /// **The minting door refuses its caller's interval, and only a
    /// reading certainly on the refused side**, through each of its three
    /// spellings: a reversed line, an empty one and an arc past a full
    /// turn refuse as the caller's. At a build each ends in the check's
    /// lever; at rest in the defect ending; at the import door the
    /// empty line, a size within ε_in, in the door's sentence and the
    /// lever, and the reversed line and the arc, past it, in the damaged
    /// file's ending.
    /// A span a smaller tolerance decides forward stays the check's own,
    /// its offer intact. The reversed line's payload names how far it runs
    /// backwards, and renders whole at a build.
    #[test]
    fn the_minting_door_refuses_a_callers_interval() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let line = |t0: f64, t1: f64| EdgeCurveSpec {
            param_start: t0,
            param_end: t1,
            ..EdgeCurveSpec::line_between(Point3::origin(), Point3::new(1.0, 0.0, 0.0))
        };
        fn ends(spec: &EdgeCurveSpec<f64>) -> (Point3<f64>, Point3<f64>) {
            (
                spec.carrier.eval(spec.param_start),
                spec.carrier.eval(spec.param_end),
            )
        }
        type Door = fn(EdgeCurveSpec<f64>, Band) -> Result<(), CertifyError>;
        let doors: [(&str, Door); 3] = [
            ("certify", |spec, band| {
                let (start, end) = ends(&spec);
                EdgeCurve::certify(
                    spec,
                    start,
                    end,
                    |_| Err(crate::SurfaceMiss::Stale),
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    band,
                    NurbsLane::certified(),
                )
                .map(|_| ())
            }),
            ("certify_stated", |spec, band| {
                let (start, end) = ends(&spec);
                let lane = NurbsLane::certified();
                EdgeCurve::certify_stated(
                    spec,
                    start,
                    end,
                    |_| Err(crate::SurfaceMiss::Stale),
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    band,
                    lane,
                    None,
                )
                .map(|_| ())
            }),
            ("mint", |spec, band| {
                let ends = ends(&spec);
                super::MintedEdge::of(spec, ends, &|_| Err(crate::SurfaceMiss::Stale), band)
                    .map(|_| ())
            }),
        ];
        let circle = Curve3::circle(
            Point3::origin(),
            geom_core::Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            geom_core::Vec3::unit_x(),
        );
        let past = EdgeCurveSpec::arc_of_circle(
            StatedCurve::new(circle),
            0.0,
            3.0 * core::f64::consts::PI,
        )
        .unwrap();
        let file = FileCoincidence::new(1e-12);
        let span = "Recourse: move the geometry so this edge runs forward over a clear length";
        let winding = "Recourse: move the geometry so this arc stays clearly short of a full turn";
        let untold = "This length is within the file's declared coincidence distance ε_in = 1e-12 \
                      m, so the file cannot tell it from zero.";
        // (row, spec, refused forward, its ending at the import door)
        let rows = [
            (
                "reversed",
                line(1.0, 0.0),
                true,
                DAMAGED_FILE_ENDING.to_owned(),
            ),
            ("empty", line(0.5, 0.5), true, format!("{untold} {span}")),
            ("past a turn", past, false, DAMAGED_FILE_ENDING.to_owned()),
        ];
        for (door, mint) in doors {
            for (row, spec, forward, at_the_file) in rows.clone() {
                let error = mint(spec, band).unwrap_err();
                let lever = if forward { span } else { winding };
                let CertifyError::StatedInterval { refused } = error else {
                    panic!("{door}, {row}: {error:?}");
                };
                assert_eq!(
                    refused.decision() == SpanDecision::Forward,
                    forward,
                    "{door}, {row}: {refused:?}"
                );
                assert_eq!(
                    refused.decision().lever(),
                    lever.trim_start_matches("Recourse: ")
                );
                for (at, want) in [
                    (ReadAt::Run(Reading::Build), lever.to_owned()),
                    (
                        ReadAt::Run(Reading::AtRest),
                        KERNEL_OR_FILE_DEFECT_ENDING.to_owned(),
                    ),
                    (ReadAt::File(file), at_the_file),
                ] {
                    assert_eq!(error.ending(at), Some(want), "{door}, {row} at {at:?}");
                }
            }
            let short = mint(line(0.5, 0.5 + 5e-9), band).unwrap_err();
            assert!(
                matches!(
                    short,
                    CertifyError::Escalated {
                        check: CertCheck::ParamSpan,
                        ..
                    }
                ),
                "{door}: {short:?}"
            );
            assert!(
                short
                    .render(Reading::Build)
                    .contains("tighten the tolerance below"),
                "{door}: {short:?}"
            );
        }
        let reversed = doors[0].1(line(1.0, 0.0), band).unwrap_err();
        assert!(
            matches!(
                reversed,
                CertifyError::StatedInterval {
                    refused: StatedSpan::Forward(ForwardReading::Decided(Refused::Negative { .. })),
                }
            ),
            "{reversed:?}"
        );
        assert_eq!(
            reversed.render(Reading::Build),
            format!("this edge's parameter interval runs backwards by 1 m. {span}"),
        );
    }

    /// **No public door panics on a span it refuses**: each minting door
    /// handed a reversed line, one reversed by less than the band, a chord
    /// between coincident points, an arc past a full turn, or one past a
    /// turn by less than a coarse band but more than its own finer one,
    /// and each re-certification door
    /// handed that last arc minted at the coarse band and read at a finer
    /// band (past it, or in band), refuses it as its input
    /// ([`CertifyError::StatedInterval`]), and the refusal renders at a
    /// build, at rest and at the import door without panicking.
    #[test]
    fn no_public_door_panics_on_a_span_it_refuses() {
        let fine = Band::new(1e-9, 1e-8).unwrap();
        let coarse = Band::new(1e-6, 1e-5).unwrap();
        let circle = Curve3::circle(
            Point3::origin(),
            geom_core::Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            geom_core::Vec3::unit_x(),
        );
        let arc = |t1: f64| {
            EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle.clone()), 0.0, t1).unwrap()
        };
        let p = Point3::new(1.0, 2.0, 3.0);
        let slightly_past = core::f64::consts::TAU + 5e-7;
        let specs = [
            (
                "reversed",
                EdgeCurveSpec {
                    param_start: 1.0,
                    param_end: 0.0,
                    ..EdgeCurveSpec::line_between(Point3::origin(), Point3::new(1.0, 0.0, 0.0))
                },
            ),
            (
                "reversed within the band",
                EdgeCurveSpec {
                    param_start: 0.5,
                    param_end: 0.5 - 5e-9,
                    ..EdgeCurveSpec::line_between(Point3::origin(), Point3::new(1.0, 0.0, 0.0))
                },
            ),
            ("coincident", EdgeCurveSpec::line_between(p, p)),
            ("past a turn", arc(3.0 * core::f64::consts::PI)),
            ("past a turn within a coarse band", arc(slightly_past)),
        ];
        let certify = |spec: EdgeCurveSpec<f64>, band| {
            let (a, b) = (
                spec.carrier.eval(spec.param_start),
                spec.carrier.eval(spec.param_end),
            );
            EdgeCurve::certify(
                spec,
                a,
                b,
                |_| Err(crate::SurfaceMiss::Stale),
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band,
                NurbsLane::certified(),
            )
        };
        type Mint = fn(EdgeCurveSpec<f64>, Band) -> Result<(), CertifyError>;
        let mints: [(&str, Mint); 3] = [
            ("certify", |spec, band| {
                let (a, b) = (
                    spec.carrier.eval(spec.param_start),
                    spec.carrier.eval(spec.param_end),
                );
                EdgeCurve::certify(
                    spec,
                    a,
                    b,
                    |_| Err(crate::SurfaceMiss::Stale),
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    band,
                    NurbsLane::certified(),
                )
                .map(|_| ())
            }),
            ("certify_stated", |spec, band| {
                let (a, b) = (
                    spec.carrier.eval(spec.param_start),
                    spec.carrier.eval(spec.param_end),
                );
                let lane = NurbsLane::certified();
                EdgeCurve::certify_stated(
                    spec,
                    a,
                    b,
                    |_| Err(crate::SurfaceMiss::Stale),
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    band,
                    lane,
                    None,
                )
                .map(|_| ())
            }),
            ("mint", |spec, band| {
                let ends = (
                    spec.carrier.eval(spec.param_start),
                    spec.carrier.eval(spec.param_end),
                );
                super::MintedEdge::of(spec, ends, &|_| Err(crate::SurfaceMiss::Stale), band)
                    .map(|_| ())
            }),
        ];
        type Recertify = fn(&EdgeCurve<f64>, Band) -> Result<Certificate<f64>, CertifyError>;
        let recertifiers: [(&str, Recertify); 2] = [
            ("recertify", |curve, band| {
                let (a, b) = (
                    curve.stored.eval(curve.param_start),
                    curve.stored.eval(curve.param_end),
                );
                curve.recertify(
                    a,
                    b,
                    |_| Err(crate::SurfaceMiss::Stale),
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    band,
                    NurbsLane::certified(),
                )
            }),
            ("recertify_stated", |curve, band| {
                let (a, b) = (
                    curve.stored.eval(curve.param_start),
                    curve.stored.eval(curve.param_end),
                );
                curve.recertify_stated(
                    a,
                    b,
                    |_| Err(crate::SurfaceMiss::Stale),
                    crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    band,
                    NurbsLane::certified(),
                    None,
                )
            }),
        ];
        let mut refusals = Vec::new();
        for (door, mint) in mints {
            for (row, spec) in specs.clone() {
                refusals.push((format!("{door}, {row}"), mint(spec, fine).map(|_| ())));
            }
        }
        let minted = certify(arc(slightly_past), coarse)
            .expect("a headroom the coarse band reads as zero passes");
        for (door, recertify) in recertifiers {
            for band in [fine, Band::new(1e-7, 1e-6).unwrap()] {
                refusals.push((
                    format!("{door} at {band:?}"),
                    recertify(&minted, band).map(|_| ()),
                ));
            }
        }
        assert_eq!(refusals.len(), 19, "every door and row");
        let mut forward_in_band = 0;
        for (row, refusal) in refusals {
            let error = match refusal {
                Err(error @ CertifyError::StatedInterval { .. }) => error,
                other => panic!("{row}: {other:?}"),
            };
            if let CertifyError::StatedInterval {
                refused: StatedSpan::Forward(ForwardReading::InBand(_)),
            } = error
            {
                forward_in_band += 1;
            }
            for at in [
                ReadAt::Run(Reading::Build),
                ReadAt::Run(Reading::AtRest),
                ReadAt::File(FileCoincidence::new(1e-12)),
            ] {
                assert_eq!(
                    test_utils::panic_capture::caught(|| {
                        let _ = error.render(at);
                    }),
                    None,
                    "{row}: {error:?} at {at:?}"
                );
            }
        }
        assert_eq!(
            forward_in_band, 3,
            "each minting door refuses the reversed line within the band in band"
        );
    }

    /// **A coincident-points edge and a sibling whose length the run's
    /// band holds tell one story at the import door**: the door's
    /// sentence that the file cannot tell the length from zero, and the
    /// span lever, whether the door refused the span as its caller's (no
    /// length) or the check kept it (a length a smaller tolerance
    /// decides). A sibling past the band certifies, and is not this row's.
    #[test]
    fn a_coincident_edge_and_an_in_band_sibling_tell_one_story_in_a_file() {
        let band = Band::new(1e-12, 1e-11).unwrap();
        let file = FileCoincidence::new(1e-9);
        let p = Point3::new(1.0, 2.0, 3.0);
        let refused = |q: Point3<f64>| {
            EdgeCurve::certify(
                EdgeCurveSpec::line_between(p, q),
                p,
                q,
                |_| Err(crate::SurfaceMiss::Stale),
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band,
                NurbsLane::certified(),
            )
            .unwrap_err()
        };
        let coincident = refused(p);
        let sibling = refused(Point3::new(1.0 + 5e-12, 2.0, 3.0));
        assert!(
            matches!(coincident, CertifyError::StatedInterval { .. }),
            "{coincident:?}"
        );
        assert!(
            !matches!(sibling, CertifyError::StatedInterval { .. }),
            "{sibling:?}"
        );
        let untold = "This length is within the file's declared coincidence distance ε_in = 1e-9 \
                      m, so the file cannot tell it from zero. Recourse: move the geometry so \
                      this edge runs forward over a clear length";
        for error in [coincident, sibling] {
            let ending = error.ending(file).unwrap();
            assert!(ending.starts_with(untold), "{error:?}: {ending}");
        }
    }

    /// A span of no length and a reversed one each render whole under
    /// the one lever, which names the forward edge both lack, at the
    /// minting door that refuses them as its caller's, and in the defect
    /// ending over stored geometry.
    #[test]
    fn a_zero_and_a_reversed_span_render_whole() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let in_band = |m| CertifyError::IntervalNotForward {
            verdict: Refused::Zero(Classified {
                margin: MarginDiag::value(m),
                band,
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            }),
        };
        let stated = |verdict| CertifyError::StatedInterval {
            refused: StatedSpan::Forward(ForwardReading::Decided(verdict)),
        };
        let past = |reading| CertifyError::StatedInterval {
            refused: StatedSpan::Winding(reading),
        };
        let rows = [
            (
                stated(Refused::Zero(Classified {
                    margin: MarginDiag::value(0.0),
                    band,
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                })),
                Reading::Build,
                "this edge's parameter interval is not shown to run forward (length 0 m). Recourse: \
                 move the geometry so this edge runs forward over a clear length",
            ),
            (
                in_band(0.0),
                Reading::AtRest,
                "the stored parameter interval is not shown to run forward (length 0 m). There \
                 is no way through: this is a kernel defect or a damaged file; report it",
            ),
            (
                stated(Refused::Negative {
                    margin: MarginDiag::value(-1e-3),
                }),
                Reading::Build,
                "this edge's parameter interval runs backwards by 0.001 m. Recourse: move the \
                 geometry so this edge runs forward over a clear length",
            ),
            (
                in_band(-5e-10),
                Reading::AtRest,
                "the stored parameter interval is not shown to run forward (length -5e-10 m). \
                 There is no way through: this is a kernel defect or a damaged file; report it",
            ),
            (
                CertifyError::StatedInterval {
                    refused: StatedSpan::Forward(ForwardReading::InBand(Indeterminate {
                        margin: MarginDiag::value(-5e-10),
                        band,
                        predicate: IntervalSpan::Forward.erased(),
                        terminal_sliver: false,
                    })),
                },
                Reading::Build,
                "this edge's parameter interval is not shown to run forward (length -5e-10 m). \
                 Recourse: move the geometry so this edge runs forward over a clear length",
            ),
            (
                past(WindingReading::Exceeded),
                Reading::Build,
                "this edge's parameter interval spans more than one full turn of its carrier. \
                 Recourse: move the geometry so this arc stays clearly short of a full turn",
            ),
            (
                past(WindingReading::InBand(Indeterminate {
                    margin: MarginDiag::value(-5e-9),
                    band,
                    predicate: IntervalSpan::Winding.erased(),
                    terminal_sliver: false,
                })),
                Reading::Build,
                "this edge's parameter interval is not shown to stay within one full turn of its \
                 carrier (headroom -5e-9 m). Recourse: move the geometry so this arc stays clearly \
                 short of a full turn",
            ),
        ];
        let wrong: Vec<String> = rows
            .iter()
            .filter_map(|(error, reading, want)| {
                let got = error.render(*reading);
                (got != *want).then(|| format!("{reading:?} {error:?}:\n got  {got}\n want {want}"))
            })
            .collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The residual families pair their definite and undecided arms per
    /// reading: an exact construction's (an unavailable chart image and
    /// the chart pick's escalation) end in the defect ending everywhere;
    /// an approximation's (the lane's limb and the certificate's
    /// escalation) share the last resort at a build, and part at rest,
    /// where a definite stored contradiction is a defect no loosening
    /// repairs.
    #[test]
    fn each_residual_pair_ends_as_its_reading_gives() {
        use crate::edge_nurbs::PlaneNurbsRefusal as P;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cause = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let limb = P::Limb {
            limb: crate::ssi::SsiLimb::OnLocus,
            margin: MarginDiag::value(2e-8),
        };
        let unavailable = CertifyError::ChartImageUnavailable {
            chart: geom::SurfaceKind::Cone,
            carrier: geom::CurveKind::Ellipse,
        };
        let chart = CertifyError::Escalated {
            check: CertCheck::ChartImage,
            sample: 1,
            cause,
        };
        let rows = [
            (
                Reading::Build,
                KERNEL_LIMIT_RECOURSE,
                KERNEL_LIMIT_RECOURSE,
                KERNEL_DEFECT_ENDING,
                KERNEL_DEFECT_ENDING,
            ),
            // The chart image read at rest and not decided is reported as
            // undecided (ONEHOME fork 259): at a point, the last resort.
            (
                Reading::AtRest,
                KERNEL_OR_FILE_DEFECT_ENDING,
                KERNEL_LIMIT_RECOURSE,
                KERNEL_OR_FILE_DEFECT_ENDING,
                KERNEL_LIMIT_RECOURSE,
            ),
        ];
        for (reading, definite, undecided, exact, chart_undecided) in rows {
            assert_eq!(limb.ending(reading), definite, "{reading:?}");
            assert_eq!(
                P::Escalated {
                    limb: crate::ssi::SsiLimb::OnLocus,
                    cause
                }
                .ending(reading),
                undecided,
                "{reading:?}"
            );
            assert_eq!(unavailable.ending(reading).unwrap(), exact, "{reading:?}");
            assert_eq!(
                chart.ending(reading).unwrap(),
                chart_undecided,
                "{reading:?}"
            );
        }
    }

    /// **A certificate escalation ends by its limb's decision.** On the
    /// lane's refusal and through its map into certification alike:
    /// limbs 1 and 2 are residuals (the last resort at a build), limb
    /// 3's margin in band is the transversality's (its lever and the
    /// tolerance below `m/K`), and the poisoned reported transversality
    /// ends in the kernel-defect ending. None of them was decided at a
    /// schedule point, so certification renders none.
    #[test]
    fn a_certificate_escalation_ends_by_its_limbs_decision() {
        use crate::edge_nurbs::PlaneNurbsRefusal as P;
        use crate::ssi::SsiLimb;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cause = |margin| Indeterminate {
            margin,
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let tube = "Recourse: move the geometry so the surfaces cross at a clearer angle, or, if \
                    this angle is intended, tighten the tolerance below 5e-10 m";
        for (refusal, check, want) in [
            (
                P::Escalated {
                    limb: SsiLimb::OnLocus,
                    cause: cause(MarginDiag::value(5e-9)),
                },
                CertCheck::PlaneNurbsOnLocus,
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                P::Escalated {
                    limb: SsiLimb::HullSup,
                    cause: cause(MarginDiag::value(5e-9)),
                },
                CertCheck::PlaneNurbsHull,
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                P::Escalated {
                    limb: SsiLimb::Tube,
                    cause: cause(MarginDiag::value(5e-9)),
                },
                CertCheck::TransversalityTube,
                tube,
            ),
            (
                P::ReportedTransversalityPoisoned(cause(MarginDiag::INVALID)),
                CertCheck::PlaneNurbsReportedTransversality,
                KERNEL_DEFECT_ENDING,
            ),
        ] {
            let (got_check, _) = refusal.decision().unwrap();
            assert_eq!(got_check, check, "{refusal:?}");
            assert_eq!(refusal.ending(Reading::Build), want, "{refusal:?}");
            // Through certification: the same check, and no schedule
            // point the limb never visited.
            let certified = from_plane_nurbs(refusal);
            assert_eq!(
                certified.decision().map(|(c, _)| c),
                Some(check),
                "{certified:?}"
            );
            let shown = certified.to_string();
            assert!(
                shown.contains("(not a sampled check)") && !shown.contains("at sample"),
                "a non-sampled limb renders no schedule point: {shown}"
            );
        }
        let exceeded = CertifyError::ResidualExceeded {
            check: CertCheck::TangentHull,
            sample: NOT_A_SAMPLE,
            margin: MarginDiag::value(3e-8),
        }
        .to_string();
        assert!(
            exceeded.contains("(not a sampled check)") && !exceeded.contains("at sample"),
            "{exceeded}"
        );
    }

    /// Each decision family ends every refused arm the one way its
    /// decision gives, pinned whole:
    /// - a sized decision (the span, the winding headroom) names its own
    ///   lever, and the tolerance below `m/K` only where the margin lies
    ///   on the side the decision accepts; a margin at zero or on the
    ///   refused side shows no size and adds the decision's note where it
    ///   has one, whichever arm routed it; an enclosure touching or
    ///   straddling zero names the lever alone; a margin that could not be read keeps the lever
    ///   and says what it may mean;
    /// - an exact residual (the endpoints, the chart image) ends in the
    ///   kernel-defect ending, the file's too at rest, and its definite
    ///   refusal ends the same;
    /// - an approximation (a fitted carrier on its surface, the
    ///   plane × NURBS residual limbs) ends in the last resort, and the
    ///   plane × NURBS lane's poisoned reported transversality, which
    ///   no geometry reaches, in the kernel-defect ending.
    #[test]
    fn each_decision_family_ends_in_its_routed_sentence() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let undecided_at = |check: CertCheck, margin, reading| {
            let cause = Indeterminate {
                margin,
                band,
                predicate: geom_core::test_support::StandIn::Reading.erased(),
                terminal_sliver: false,
            };
            check.recourse(RefusedArm::Undecided(&cause), reading)
        };
        let undecided = |check, margin| undecided_at(check, margin, Reading::Build);
        // A span reading on a side no construction mints, built by hand,
        // ends in its lever at a build, and is the kernel's or the file's
        // at rest.
        let unminted = [
            (CertCheck::ParamSpan, MarginDiag::value(-5e-9)),
            (CertCheck::ParamSpan, MarginDiag::value(0.0)),
            (CertCheck::ParamSpan, MarginDiag::value(-0.0)),
            (
                CertCheck::ParamWinding,
                MarginDiag::enclosure(-4.0e-9, -2.0e-9),
            ),
        ];
        for (check, margin) in unminted {
            let lever = match check {
                CertCheck::ParamSpan => {
                    "Recourse: move the geometry so this edge runs forward over a clear length"
                }
                _ => "Recourse: move the geometry so this arc stays clearly short of a full turn",
            };
            assert_eq!(
                undecided(check, margin),
                lever,
                "{check:?} {margin} at a build"
            );
            assert_eq!(
                undecided_at(check, margin, Reading::AtRest),
                KERNEL_OR_FILE_DEFECT_ENDING,
                "{check:?} {margin} at rest"
            );
        }
        let straddle = MarginDiag::enclosure(-2.0e-9, 4.0e-9);
        let inside = MarginDiag::enclosure(2.0e-9, 4.0e-9);
        let rows = [
            (
                undecided(CertCheck::ParamSpan, MarginDiag::value(5e-9)),
                "Recourse: move the geometry so this edge runs forward over a clear length, or, if \
                 this length is intended, tighten the tolerance below 5e-10 m",
            ),
            (
                undecided(CertCheck::ParamWinding, inside),
                "Recourse: move the geometry so this arc stays clearly short of a full turn, or, \
                 if this arc is intended, tighten the tolerance below 2e-10 m",
            ),
            (
                undecided(CertCheck::Transversality, straddle),
                "Recourse: move the geometry so the surfaces cross at a clearer angle",
            ),
            (
                undecided(CertCheck::Transversality, MarginDiag::INVALID),
                "Recourse: move the geometry so the surfaces cross at a clearer angle; an \
                 unreadable margin may indicate a kernel bug worth reporting",
            ),
            (
                undecided(CertCheck::EndpointStart, MarginDiag::value(5e-9)),
                KERNEL_DEFECT_ENDING,
            ),
            (
                undecided(CertCheck::ChartImage, straddle),
                KERNEL_DEFECT_ENDING,
            ),
            (
                undecided(
                    CertCheck::SurfaceResidual {
                        surface: SurfaceKey::default(),
                    },
                    MarginDiag::value(5e-9),
                ),
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                undecided(CertCheck::PlaneNurbsHull, MarginDiag::value(5e-9)),
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                undecided(
                    CertCheck::PlaneNurbsReportedTransversality,
                    MarginDiag::INVALID,
                ),
                KERNEL_DEFECT_ENDING,
            ),
            (
                // Touching zero, its sign unresolved: the lever alone.
                undecided(CertCheck::ParamWinding, MarginDiag::enclosure(0.0, 4.0e-9)),
                "Recourse: move the geometry so this arc stays clearly short of a full turn",
            ),
            (
                CertCheck::EndpointStart.recourse(RefusedArm::SignCertain(None), Reading::AtRest),
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            // At rest: a sized decision's sign-certain arm is a stored
            // contradiction (defect); its zero arm is band-decided
            // (lever and conditional); an approximation's definite
            // residual is a stored contradiction no loosening repairs.
            (
                CertCheck::ParamSpan.recourse(RefusedArm::SignCertain(None), Reading::AtRest),
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            // A span of no length has no size to tighten below; no
            // construction mints one, so over stored geometry it is the
            // kernel's or the file's.
            (
                CertifyError::IntervalNotForward {
                    verdict: Refused::Zero(Classified {
                        margin: MarginDiag::value(0.0),
                        band,
                        predicate: geom_core::test_support::StandIn::Reading.erased(),
                    }),
                }
                .ending(Reading::AtRest)
                .unwrap(),
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            (
                CertifyError::ResidualExceeded {
                    check: CertCheck::SurfaceResidual {
                        surface: SurfaceKey::default(),
                    },
                    sample: 0,
                    margin: MarginDiag::value(3e-8),
                }
                .ending(Reading::AtRest)
                .unwrap(),
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
        ];
        for (got, want) in rows {
            assert_eq!(got, want);
        }
        // A residual's definite refusal ends as its in-band arm does.
        let definite = CertifyError::ResidualExceeded {
            check: CertCheck::EndpointStart,
            sample: 0,
            margin: MarginDiag::value(3e-8),
        }
        .render(Reading::Build);
        assert!(definite.ends_with(KERNEL_DEFECT_ENDING), "{definite}");
        let escalated = CertifyError::Escalated {
            check: CertCheck::EndpointStart,
            sample: 0,
            cause: Indeterminate {
                margin: MarginDiag::value(5e-9),
                band,
                predicate: geom_core::test_support::StandIn::Reading.erased(),
                terminal_sliver: false,
            },
        };
        let payload = "the start-endpoint residual at sample 0 escalated: margin 5e-9 lies \
                       inside the ambiguity band (1e-9, 1e-8)";
        // `Display` is the payload; the door's reading supplies the end.
        assert_eq!(escalated.to_string(), payload);
        assert_eq!(
            escalated.render(Reading::Build),
            format!("{payload}. There is no way through: this is a kernel defect; report it")
        );
    }

    /// **The floor's sentence is said once on the undecided route**: an
    /// escalation of the span whose positive size only a tolerance at or
    /// below `EPS_MIN` decides — a gate's rejected Zero, and an in-band
    /// reading at a run near the floor — renders its payload and its
    /// ending with the floor's sentence once, and neither the span's
    /// no-length note nor an offer, at a build and at rest. Red if the
    /// payload word says it again, or the note or an offer returns.
    #[test]
    fn the_floor_sentence_is_said_once_on_the_undecided_route() {
        use geom_core::k_stats::decide_positive;
        use geom_core::tolerance::EPS_MIN;
        use geom_core::{Margin, floor_note};

        let floor = floor_note("length");
        let band = Band::new(1e-9, 1e-8).unwrap();
        let rejected =
            decide_positive(IntervalSpan::Forward, Margin::of(1.5e-12), band).unwrap_err();
        let in_band = Indeterminate {
            margin: MarginDiag::value(3.0 * EPS_MIN),
            band: Band::new(2.0 * EPS_MIN, 20.0 * EPS_MIN).unwrap(),
            predicate: IntervalSpan::Forward.erased(),
            terminal_sliver: false,
        };
        assert_eq!(
            CertifyError::Escalated {
                check: CertCheck::ParamSpan,
                sample: 0,
                cause: rejected.erased(),
            }
            .render(Reading::Build),
            "the stored parameter interval's length at sample 0 escalated: margin 1.5e-12 lies \
             within the zero band (±1e-9). Recourse: move the geometry so this edge runs \
             forward over a clear length; no tolerance a run admits decides this length",
            "the whole sentence, so a second statement of the floor goes red"
        );
        for cause in [rejected.erased(), in_band] {
            let error = CertifyError::Escalated {
                check: CertCheck::ParamSpan,
                sample: 0,
                cause,
            };
            for reading in [Reading::Build, Reading::AtRest] {
                let text = error.render(reading);
                assert_eq!(text.matches(&floor).count(), 1, "{reading:?}: {text}");
                assert!(
                    !text.contains("no kernel construction mints") && !text.contains("tighten"),
                    "{reading:?}: {text}"
                );
            }
        }
    }

    /// **The import door reads certification as at rest, with its ε_in
    /// words** (D4 ¶1), over every check and every arm: the door's ending
    /// is the at-rest one, except that a band-decided arm of a sized
    /// decision whose margin's nearer end lies within ε_in ends in one
    /// sentence, whichever arm the run's band placed it on: the file
    /// cannot tell the size from zero, and keeping it takes declaring the
    /// file's uncertainty below it and tightening, together, or else the
    /// lever alone, with no decision's note, an enclosure across zero's
    /// included — and a residual's miss within ε_in but beyond ε, or a
    /// certified bound on it wholly within ε_in, names re-exporting
    /// the file more precisely. An ε_in below every margin leaves every ending as at
    /// rest but a reading at zero's, except that a defect ending names
    /// the file where rest names the kernel or the file. No ending at the
    /// door blames the kernel, or carries a second recourse.
    #[test]
    fn the_import_door_reads_at_rest_with_its_eps_in_words() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let tol = geom_core::Tol::witness();
        let run = Band::linear(tol).unwrap();
        let wide = FileCoincidence::new(run.escalate().max(1e-6));
        let narrow = FileCoincidence::new((run.escalate() * 0.5).min(1e-10));
        // Each undecided margin, and whether it is a miss within the wide
        // ε_in and beyond the band's zero threshold.
        let causes = [
            (MarginDiag::value(5e-9), true),
            (MarginDiag::value(-5e-9), true),
            (MarginDiag::enclosure(2.0e-9, 4.0e-9), true),
            (MarginDiag::enclosure(-2.0e-9, 4.0e-9), false),
            (MarginDiag::INVALID, false),
        ]
        .map(|(margin, miss)| {
            let cause = Indeterminate {
                margin,
                band,
                predicate: geom_core::test_support::StandIn::Reading.erased(),
                terminal_sliver: false,
            };
            (cause, miss)
        });
        for check in all_checks() {
            // An incidence ends by its read, which no refused arm carries
            // ([`Ending::Incidence`]). At the import door a definite miss,
            // with or without the pose height it may quote, is the damaged
            // file, with no ε_in offer; a read in band is the geometry's
            // lever, as at rest, never a defect.
            if matches!(check.ending(), Ending::Incidence) {
                let cause = &causes[0].0;
                for read in [
                    crate::IncidenceRead::Off(None),
                    crate::IncidenceRead::Off(Some(MarginDiag::value(5e-9))),
                    crate::IncidenceRead::AtPose(MarginDiag::value(5e-9)),
                    crate::IncidenceRead::Undecided(*cause),
                ] {
                    for file in [wide, narrow] {
                        let door = read.ending(file);
                        assert!(!door.contains("ε_in"), "{read:?}: {door}");
                        if matches!(read, crate::IncidenceRead::Off(_)) {
                            assert_eq!(door, DAMAGED_FILE_ENDING, "{read:?}");
                        } else {
                            assert_eq!(door, read.ending(Reading::AtRest), "{read:?}");
                            assert!(!door.contains("defect"), "{read:?}: {door}");
                        }
                    }
                }
                continue;
            }
            let mut arms: Vec<(RefusedArm<'_>, bool)> = causes
                .iter()
                .map(|(cause, miss)| (RefusedArm::Undecided(cause), *miss))
                .collect();
            // A sign-certain arm with no reading compares nothing with
            // ε_in: it ends at rest.
            arms.push((RefusedArm::SignCertain(None), false));
            arms.push((RefusedArm::SignCertain(Some(MarginDiag::value(5e-9))), true));
            // The Interval lane's zero verdicts too: one across zero, as
            // a sub-ε_in span's enclosure reads.
            for margin in [
                MarginDiag::value(5e-10),
                MarginDiag::value(0.0),
                MarginDiag::value(-5e-10),
                MarginDiag::enclosure(-2e-12, 6e-12),
            ] {
                arms.push((
                    RefusedArm::Zero(Classified {
                        margin,
                        band,
                        predicate: geom_core::test_support::StandIn::Reading.erased(),
                    }),
                    false,
                ));
            }
            for (arm, miss) in arms {
                let at_rest = check.recourse(arm, Reading::AtRest);
                // Past ε_in the door reads as rest does, but names the
                // file where rest names the kernel or the file: in the
                // defect ending, and in an unreadable margin's note.
                let past_eps_in = if at_rest == KERNEL_OR_FILE_DEFECT_ENDING {
                    DAMAGED_FILE_ENDING.to_owned()
                } else {
                    at_rest.replace(
                        geom_core::UNREADABLE_STORED_MARGIN_NOTE,
                        geom_core::UNREADABLE_FILE_MARGIN_NOTE,
                    )
                };
                let banded = match arm {
                    RefusedArm::Undecided(cause) => Some(cause.margin),
                    RefusedArm::Zero(Classified { margin, .. }) => Some(margin),
                    RefusedArm::SignCertain(_) | RefusedArm::Straddle => None,
                };
                // A reading at or across zero has its nearer end within
                // every ε_in, so even the narrow one reads it in the door's
                // sentence: "is within" where the whole reading is, "may lie
                // within" where only that end is, then the lever alone. The
                // door cannot tell a zero the file stores from a rounded
                // one, so no decision's note rides there.
                let reaches_zero = match banded.map(MarginDiag::diagnostic_f64_for_error_text) {
                    Some(geom_core::ErrorTextReading::Value(0.0)) => Some(0.0),
                    Some(geom_core::ErrorTextReading::Enclosure { lo, hi })
                        if lo <= 0.0 && hi >= 0.0 =>
                    {
                        Some(lo.abs().max(hi.abs()))
                    }
                    _ => None,
                };
                let narrow_door = check.recourse(arm, narrow);
                match (check.ending(), reaches_zero) {
                    (Ending::Sized(sized), Some(far))
                        if !(sized.passes.passes_zero() && matches!(arm, RefusedArm::Zero(_))) =>
                    {
                        let (lies, tells) = if far <= narrow.eps_in() {
                            ("is within", "cannot tell")
                        } else {
                            ("may lie within", "might not tell")
                        };
                        assert_eq!(
                            narrow_door,
                            format!(
                                "This {} {lies} the file's declared coincidence distance ε_in = \
                                 {:e} m, so the file {tells} it from zero. Recourse: {}",
                                sized.size,
                                narrow.eps_in(),
                                sized.lever
                            ),
                            "{check:?} {arm:?}: a reading at zero lies below every ε_in"
                        );
                    }
                    _ => assert_eq!(
                        narrow_door, past_eps_in,
                        "{check:?} {arm:?}: an ε_in below every margin picks no other words"
                    ),
                }
                let door = check.recourse(arm, wide);
                assert_ne!(door, KERNEL_DEFECT_ENDING, "{check:?} {arm:?}");
                assert_eq!(
                    door.matches("Recourse:").count() + door.matches("There is no way").count(),
                    1,
                    "{check:?} {arm:?}: {door}"
                );
                match (check.ending(), banded) {
                    (Ending::Sized(sized), Some(margin))
                        if margin != MarginDiag::INVALID
                            && !(sized.passes.passes_zero()
                                && matches!(arm, RefusedArm::Zero(_))) =>
                    {
                        // One sentence for every band-decided arm, the
                        // run's placement of it picking no other words.
                        assert!(
                            door.starts_with(&format!("This {} is within the file's", sized.size))
                                && door
                                    .contains("so the file cannot tell it from zero. Recourse: "),
                            "{check:?} {arm:?}: {door}"
                        );
                        if at_rest.contains("tighten") {
                            assert!(
                                door.contains(
                                    " is intended, re-export the file with its uncertainty \
                                     declared below"
                                ) && door.contains(" m and tighten the tolerance below "),
                                "{check:?} {arm:?}: {door}"
                            );
                        } else {
                            assert!(
                                door.ends_with(&format!("Recourse: {}", sized.lever)),
                                "{check:?} {arm:?}: {door}"
                            );
                        }
                    }
                    // A bound wholly within ε_in names itself, on its
                    // undecided and sign-certain arms alike: every
                    // readable margin here lies within the wide ε_in.
                    (Ending::Residual(Unsized::Bound), _) => {
                        let named = match arm {
                            RefusedArm::Undecided(cause) => !cause.margin.is_invalid(),
                            RefusedArm::SignCertain(margin) => margin.is_some(),
                            RefusedArm::Zero(_) | RefusedArm::Straddle => false,
                        };
                        if named {
                            assert!(
                                door.starts_with(
                                    "The certificate's bound on this miss lies within"
                                ) && door.contains("Recourse: re-export the file more precisely"),
                                "{check:?} {arm:?}: {door}"
                            );
                        } else {
                            assert_eq!(door, past_eps_in, "{check:?} {arm:?}");
                        }
                    }
                    // A miss within ε_in names re-exporting the file, or,
                    // where the kernel's own fit may have made it, the
                    // kernel approximation limit's recourse.
                    (Ending::Residual(_), _) if miss => assert!(
                        door.contains("Recourse: re-export the file more precisely")
                            || (door.contains("may be the kernel's own approximation")
                                && door.ends_with(geom_core::KERNEL_LIMIT_RECOURSE)),
                        "{check:?} {arm:?}: {door}"
                    ),
                    _ => assert_eq!(door, past_eps_in, "{check:?} {arm:?}"),
                }
            }
        }
    }

    /// **A definite residual miss is read by its own value at the import
    /// door** (D4 ¶1): within ε_in it names re-exporting the file, past ε_in the
    /// file, and a miss the kernel's fit may have made keeps the
    /// kernel-bug note rather than vouching for the file's data.
    #[test]
    fn a_definite_miss_at_the_import_door_reads_its_own_value() {
        let file = FileCoincidence::new(1e-6);
        let exceeded = |check, m| CertifyError::ResidualExceeded {
            check,
            sample: 0,
            margin: MarginDiag::value(m),
        };
        let re_export = "Recourse: re-export the file more precisely";
        let exact = exceeded(CertCheck::EndpointStart, 5e-7)
            .ending(file)
            .unwrap();
        assert_eq!(
            exact,
            format!(
                "This miss lies beyond the tolerance and within the file's declared \
                 coincidence distance ε_in = 1e-6 m, to which alone the file's data claims to \
                 agree. {re_export}"
            )
        );
        let fit = exceeded(
            CertCheck::SurfaceResidual {
                surface: SurfaceKey::default(),
            },
            5e-7,
        )
        .ending(file)
        .unwrap();
        assert_eq!(
            fit,
            "This miss lies beyond the tolerance and within the file's declared coincidence \
             distance ε_in = 1e-6 m, and may be the kernel's own approximation. Recourse: \
             loosen the tolerance, as a last resort; this refusal may indicate a kernel bug worth \
             reporting",
            "a fit's miss keeps the kernel-bug note and vouches for no file data"
        );
        // An enclosure across ε_in may lie within it, so re-exporting is
        // named with the defect it leaves if the miss persists.
        let across = CertifyError::ResidualExceeded {
            check: CertCheck::EndpointStart,
            sample: 0,
            margin: MarginDiag::enclosure(5e-7, 2e-6),
        }
        .ending(file)
        .unwrap();
        assert!(
            across.contains("and may lie within the file's declared")
                && across.contains(re_export)
                && across.ends_with(
                    "a miss that persists there means the file is damaged, worth reporting to \
                     the program that wrote it"
                ),
            "{across}"
        );
        let surface = SurfaceKey::default();
        for check in [
            CertCheck::EndpointStart,
            CertCheck::EndpointEnd,
            CertCheck::WitnessSurfaceResidual { surface },
            CertCheck::WitnessMidpoint,
            CertCheck::SurfaceResidual { surface },
        ] {
            let past = exceeded(check, 2e-6);
            assert_eq!(
                past.ending(file).as_deref(),
                Some(DAMAGED_FILE_ENDING),
                "{check:?}: past ε_in"
            );
        }
    }

    /// **A definite contradiction's culprit follows the door**
    /// ([`ReadAt::culprit`]): one row per class, read at a build, at
    /// rest, and at the import door with the reading within ε_in and past
    /// it. A build names the kernel, rest the kernel or the file, and the
    /// door past ε_in the file, sized or not, whether adoption derived
    /// the comparand or the file stored it; a fit keeps its last resort
    /// at a build, and a bound everywhere.
    #[test]
    fn a_defects_culprit_follows_the_door() {
        let file = FileCoincidence::new(1e-6);
        let re_export = "Recourse: re-export the file more precisely";
        let file_within = format!(
            "This miss lies beyond the tolerance and within the file's declared coincidence \
             distance ε_in = 1e-6 m, to which alone the file's data claims to agree. {re_export}"
        );
        let fit_within = "This miss lies beyond the tolerance and within the file's declared \
                          coincidence distance ε_in = 1e-6 m, and may be the kernel's own \
                          approximation. Recourse: loosen the tolerance, as a last resort; this \
                          refusal may indicate a kernel bug worth reporting"
            .to_owned();
        let bound_within = format!(
            "The certificate's bound on this miss lies within the file's declared coincidence \
             distance ε_in = 1e-6 m. {re_export}; this refusal may indicate a kernel bug worth \
             reporting"
        );
        let (k, kf, f) = (
            KERNEL_DEFECT_ENDING,
            KERNEL_OR_FILE_DEFECT_ENDING,
            DAMAGED_FILE_ENDING,
        );
        let lever = "Recourse: move the geometry so the faces curve apart more clearly where they \
                     touch";
        let sized_within = format!(
            "This curvature difference is within the file's declared coincidence distance ε_in = \
             1e-6 m, so the file cannot tell it from zero. {lever}"
        );
        let surface = SurfaceKey::default();
        // A sized decision's reading is band-decided on its refused side,
        // which the door compares with ε_in; a residual's miss is carried
        // on its sign-certain arm.
        let refused: fn(f64) -> RefusedArm<'static> = |m| {
            RefusedArm::Zero(Classified {
                margin: MarginDiag::value(-m),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            })
        };
        let missed: fn(f64) -> RefusedArm<'static> =
            |m| RefusedArm::SignCertain(Some(MarginDiag::value(m)));
        // (check, its class, its arm, build, at rest, within ε_in, past
        // ε_in)
        let rows = [
            (
                CertCheck::TangentSecondOrder,
                "a sized decision's stored contradiction",
                refused,
                lever,
                kf,
                sized_within.as_str(),
                f,
            ),
            (
                CertCheck::EndpointStart,
                "a residual over parameters adoption derives",
                missed,
                k,
                kf,
                &file_within,
                f,
            ),
            (
                CertCheck::WitnessMidpoint,
                "a residual over the witness adoption derives",
                missed,
                k,
                kf,
                &file_within,
                f,
            ),
            (
                CertCheck::ChartImage,
                "an unsized check over an image the kernel derives",
                missed,
                k,
                kf,
                f,
                f,
            ),
            (
                CertCheck::SurfaceResidual { surface },
                "a fit",
                missed,
                KERNEL_LIMIT_RECOURSE,
                kf,
                &fit_within,
                f,
            ),
            (
                CertCheck::TangentHull,
                "a bound",
                missed,
                KERNEL_LIMIT_RECOURSE,
                KERNEL_LIMIT_RECOURSE,
                &bound_within,
                KERNEL_LIMIT_RECOURSE,
            ),
        ];
        for (check, class, arm, build, at_rest, within, past) in rows {
            for (door, got, want) in [
                ("a build", check.recourse(arm(2e-6), Reading::Build), build),
                (
                    "at rest",
                    check.recourse(arm(2e-6), Reading::AtRest),
                    at_rest,
                ),
                ("within ε_in", check.recourse(arm(5e-7), file), within),
                ("past ε_in", check.recourse(arm(2e-6), file), past),
            ] {
                assert_eq!(got, want, "{check:?}, {class}, at {door}");
            }
        }
    }

    /// **Every sized decision ends past ε_in at the import door by its
    /// own refused side** (D4 ¶1 (iv)): a reading in band wholly on the
    /// refused side, its size past the file's ε_in, ends in the lever
    /// where the lever reaches that side, and in the damaged file's
    /// ending where it does not. The side is the class table's
    /// ([`class_table`]); each lever is written out here. A door's
    /// refusal of its stated interval ends as its check does. Red if the
    /// door names the kernel, or if a lever-side check is added without
    /// its lever.
    #[test]
    fn each_sized_decision_ends_past_eps_in_by_its_refused_side() {
        let file = FileCoincidence::new(1e-6);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let in_band = Indeterminate {
            margin: MarginDiag::value(-2e-6),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let past = RefusedArm::Undecided(&in_band);
        let f = DAMAGED_FILE_ENDING;
        let levers = [
            (
                CertCheck::ParamSpanMeter,
                "Recourse: move the geometry so this spline edge runs steadily forward, never \
                 stalling or turning back; if it does neither, the speed floor has reached its \
                 limit, which is worth reporting",
            ),
            (
                CertCheck::TransversalityTube,
                "Recourse: move the geometry so the surfaces cross at a clearer angle",
            ),
            (
                CertCheck::TransversalityArm,
                "Recourse: move the geometry so that edge's faces clearly run farther and none \
                 curves tightly there; faces of no extent or a cone's point leave no angle to \
                 measure",
            ),
            (
                CertCheck::TangentTube,
                "Recourse: move the geometry so the faces curve apart more clearly where they \
                 touch",
            ),
            (
                CertCheck::PlaneNurbsChartSpeed,
                "Recourse: move the geometry so the spline face varies along both of its \
                 parameter directions",
            ),
            (
                CertCheck::PlaneNurbsChartSpeedBound,
                "Recourse: move the geometry to a scale where the spline face's control points \
                 stay well inside the range of finite numbers",
            ),
        ];
        let (mut on_lever, mut on_defect) = (0, 0);
        for (check, class) in class_table() {
            let Class::Sized(_, side) = class else {
                continue;
            };
            let want = match side {
                RefusedSide::Lever => {
                    on_lever += 1;
                    levers
                        .iter()
                        .find(|(c, _)| *c == check)
                        .unwrap_or_else(|| panic!("{check:?}: its lever is written out here"))
                        .1
                }
                RefusedSide::StoredContradiction | RefusedSide::Unminted => {
                    on_defect += 1;
                    f
                }
            };
            assert_eq!(check.recourse(past, file), want, "{check:?} past ε_in");
        }
        assert_eq!(
            on_lever,
            levers.len(),
            "every lever written out is a lever side's"
        );
        assert!(on_defect > 0, "the table has a defect side to read");
        for refused in [
            StatedSpan::Forward(ForwardReading::InBand(in_band)),
            StatedSpan::Winding(WindingReading::InBand(in_band)),
        ] {
            let stated = CertifyError::StatedInterval { refused };
            assert_eq!(
                stated.ending(file).as_deref(),
                Some(f),
                "{refused:?}: the stated interval past ε_in"
            );
        }
    }

    /// **A refusal on a certified bound is the certificate's limit**
    /// (D4 ¶1 (i)): a loose bound contradicts nothing stored, so every
    /// arm ends in the last resort at every reading, and at the import
    /// door a bound within ε_in names itself and re-exporting the file. A bound
    /// past ε_in, or only partly within it, ends in the last resort: it
    /// says nothing about where the miss lies.
    #[test]
    fn a_certified_bound_refusal_is_the_certificates_limit() {
        use crate::edge_nurbs::PlaneNurbsRefusal as P;
        use crate::ssi::SsiLimb;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let file = FileCoincidence::new(1e-6);
        let named = "The certificate's bound on this miss lies within the file's declared \
                     coincidence distance ε_in = 1e-6 m. Recourse: \
                     re-export the file more precisely; this refusal may indicate a kernel bug worth reporting";
        let undecided = |margin| Indeterminate {
            margin,
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let within = undecided(MarginDiag::value(5e-9));
        let poisoned = undecided(MarginDiag::INVALID);
        for check in [CertCheck::TangentHull, CertCheck::PlaneNurbsHull] {
            let exceeded = |margin| CertifyError::ResidualExceeded {
                check,
                sample: NOT_A_SAMPLE,
                margin,
            };
            let escalated = |cause| CertifyError::Escalated {
                check,
                sample: NOT_A_SAMPLE,
                cause,
            };
            let inside = exceeded(MarginDiag::value(5e-7));
            for reading in [Reading::Build, Reading::AtRest] {
                assert_eq!(
                    inside.ending(reading).unwrap(),
                    KERNEL_LIMIT_RECOURSE,
                    "{check:?} {reading:?}"
                );
                assert_eq!(
                    escalated(within).ending(reading).unwrap(),
                    KERNEL_LIMIT_RECOURSE,
                    "{check:?} {reading:?}"
                );
            }
            assert_eq!(
                escalated(poisoned).ending(Reading::AtRest).unwrap(),
                KERNEL_OR_FILE_DEFECT_ENDING,
                "{check:?}: an unreadable margin is a defect"
            );
            assert_eq!(inside.ending(file).unwrap(), named, "{check:?}");
            assert_eq!(
                escalated(within).ending(file).unwrap(),
                named,
                "{check:?}: the in-band route names the bound too"
            );
            for past in [
                exceeded(MarginDiag::value(2e-6)),
                exceeded(MarginDiag::enclosure(5e-7, 2e-6)),
            ] {
                assert_eq!(
                    past.ending(file).unwrap(),
                    KERNEL_LIMIT_RECOURSE,
                    "{check:?} {past:?}"
                );
            }
        }
        let limb = CertifyError::PlaneNurbs(P::Limb {
            limb: SsiLimb::HullSup,
            margin: MarginDiag::value(5e-7),
        });
        assert_eq!(limb.ending(Reading::AtRest).unwrap(), KERNEL_LIMIT_RECOURSE);
        assert_eq!(limb.ending(file).unwrap(), named);
        assert_eq!(
            limb.ending(FileCoincidence::new(1e-7)).unwrap(),
            KERNEL_LIMIT_RECOURSE
        );
    }

    /// **The analytic rung-3 lane's one-arc refusal ends at the import
    /// door as the plane x NURBS lane's does** (D4 ¶1): one stored edge's
    /// one-arc proof, whichever lane certified it, with the file's ε_in
    /// words on its band-decided arm. Red where the door finds no
    /// decision for the analytic lane's refusal and renders its payload
    /// with no ending.
    #[test]
    fn the_analytic_rung3_one_arc_refusal_ends_at_the_import_door() {
        use crate::edge_nurbs::{AnalyticRung3Refusal, PlaneNurbsRefusal};
        use crate::ssi::OneArcRefusal;
        let file = FileCoincidence::new(1e-6);
        let undecided = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: crate::SectionLimbRead::TubeOneArc.erased(),
            terminal_sliver: false,
        };
        for cause in [
            OneArcRefusal::Count { solutions: 0 },
            OneArcRefusal::Unlinked,
            OneArcRefusal::Short,
            OneArcRefusal::JoinsArms,
            OneArcRefusal::Undecided(undecided),
            OneArcRefusal::EndUndecided {
                end: 1,
                cause: undecided,
            },
            OneArcRefusal::AlongSide { chart: 0 },
            OneArcRefusal::EndOnSides { sides: 2 },
            OneArcRefusal::NodeUnclaimed {
                end: 1,
                half: 5.06e-5,
                node: crate::ssi::CubeNode::Apex,
            },
            OneArcRefusal::NodeUnclaimed {
                end: 0,
                half: 5.06e-5,
                node: crate::ssi::CubeNode::Crossing,
            },
            OneArcRefusal::NodeUnclaimed {
                end: 0,
                half: 5.06e-5,
                node: crate::ssi::CubeNode::CrossingUnread,
            },
        ] {
            let analytic = CertifyError::AnalyticRung3(AnalyticRung3Refusal::TubeNotOneArc {
                rungs: 3,
                cause,
            });
            let plane =
                CertifyError::PlaneNurbs(PlaneNurbsRefusal::TubeNotOneArc { rungs: 3, cause });
            let door = analytic.ending(file);
            assert!(door.is_some(), "{cause:?}: the door gives no ending");
            assert_eq!(door, plane.ending(file), "{cause:?}");
            assert_eq!(
                analytic.render(file),
                format!("{analytic}. {}", door.unwrap()),
                "{cause:?}"
            );
        }
    }

    /// **The collapsed-arm gates' definite refusals read the import door
    /// like every sized decision's** (D4 ¶1): a collapsed transversality
    /// arm and a collapsed span meter end through
    /// [`DoorCheck::recourse`] at the door, so
    /// a zero within the file's ε_in is a size the file cannot tell from
    /// zero, not the at-rest offer to tighten alone.
    #[test]
    fn the_collapsed_arm_gates_read_the_import_door() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let file = FileCoincidence::new(1e-6);
        let verdict = Refused::Zero(Classified {
            margin: MarginDiag::value(5e-10),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
        });
        for (refusal, check) in [
            (
                CertifyError::ArmCollapsed { sample: 4, verdict },
                CertCheck::TransversalityArm,
            ),
            (
                CertifyError::SpanMeterCollapsed { verdict },
                CertCheck::ParamSpanMeter,
            ),
        ] {
            let door = refusal.ending(file).unwrap();
            assert_eq!(
                door,
                check.recourse(verdict.arm(), file),
                "{check:?}: the door's ending is the decision's"
            );
            assert!(
                door.contains("so the file cannot tell it from zero. Recourse: ")
                    && door.contains(" m and tighten the tolerance below 5e-11 m"),
                "{check:?}: {door}"
            );
            assert_ne!(
                Some(door),
                refusal.ending(Reading::AtRest),
                "{check:?}: the door reads ε_in"
            );
        }
    }

    /// **An intersection edge through a cone's apex refuses on the
    /// transversality's arm, definitely, not on its wedge**: the plane
    /// `x = 0` cuts the cone along a generator, and the edge runs along
    /// it through the apex, where the cone's radius of curvature, and
    /// with it the arm the wedge is metered over, is zero. The middle
    /// sample lands on the apex, so certification refuses there as
    /// [`CertifyError::ArmCollapsed`] (the samples before it are
    /// transverse): the arm is decided zero, which is a verdict of its
    /// own, read as a length that is not there and ending in the arm's
    /// lever, never as "escalated" and never as the wedge's angle.
    #[test]
    fn an_intersection_through_a_cone_apex_refuses_on_the_arm() {
        let half = std::f64::consts::FRAC_PI_6;
        let (keys, lookup) = table(vec![
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom::ConeSlope::fixture_half_angle(half),
            )),
            Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
            },
        ]);
        let along = geom::stated_direction(Vec3::new(0.0, half.sin(), half.cos()));
        let dir = along.get();
        let reach = 1.0 / half.cos();
        let p0 = Point3::origin() - dir * reach;
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(keys[0], keys[1]),
                selector: crate::CurveSelector::Witness(p0 + dir * (reach / 2.0)),
            },
            carrier: StatedCurve::new(Curve3::Line(geom::Line {
                origin: p0,
                dir: along,
            })),
            param_start: 0.0,
            param_end: 2.0 * reach,
        };
        let p1 = spec.carrier.eval(2.0 * reach);
        let err = EdgeCurve::certify(
            spec,
            p0,
            p1,
            &lookup,
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            NurbsLane::certified(),
        )
        .unwrap_err();
        assert!(
            matches!(
                err,
                CertifyError::ArmCollapsed {
                    sample: 4,
                    verdict: Refused::Zero(_),
                }
            ),
            "{err:?}"
        );
        assert_eq!(
            err.decision().map(|(check, _)| check),
            Some(CertCheck::TransversalityArm)
        );
        let text = err.render(Reading::Build);
        assert_eq!(
            text,
            "at sample 4 the edge is not shown between faces wide enough, for how they curve, to \
             measure their angle (margin 0 m). Recourse: move the geometry so that \
             edge's faces clearly run farther and none curves tightly there; faces of no \
             extent or a cone's point leave no angle to measure",
        );
    }

    /// **A zero verdict's payload prints its reading and claims no size**:
    /// whether the reading shows none is the ending's to say, from the
    /// reading's class, so a positive span and an enclosure across zero
    /// render no such claim anywhere, and a reading that does show none
    /// says so once, in the ending. Each zero payload says "not shown" of
    /// its reading, which holds of every class a zero verdict carries — a
    /// symbolic-tier proved zero whose rounded number lies outside the
    /// zero band included — and prints it as `(margin … m)`, or as the
    /// `(length … m)` its door names. A negative payload says what its
    /// verdict decided, with the same number. No payload says a word
    /// twice.
    #[test]
    fn each_zero_arm_payload_prints_its_reading_and_claims_no_size() {
        use geom_core::sym::with_session;
        use geom_core::{Margin, ParamSymbol, Sym, SymBudget};

        let band = Band::new(1e-9, 1e-8).unwrap();
        let zero = |margin| {
            Refused::Zero(Classified {
                margin,
                band,
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            })
        };
        let (sized, across, none) = (
            MarginDiag::value(5e-10),
            MarginDiag::enclosure(-2e-10, 3e-10),
            MarginDiag::value(0.0),
        );
        // `x·3/3 − x` at this `x` rounds to 3.7e-9 m, past the zero
        // band's 1e-9 m; the symbolic tier proves it zero.
        let (proved, _) = with_session(
            SymBudget {
                max_terms: 64,
                max_degree: 8,
            },
            || {
                let x = Sym::param(ParamSymbol::new(0xa8), 23_456_789.1_f64);
                let three = Sym::from_f64(3.0);
                crate::dihedral::decide_positive(
                    geom_core::test_support::StandIn::Reading,
                    Margin::of(x * three / three - x),
                    band,
                )
                .map_err(geom_core::Escalation::erased)
                .unwrap_err()
            },
        );
        let proved = Refused::rejected(&proved).unwrap();
        assert!(
            matches!(proved, Refused::Zero(Classified { margin, .. }) if margin.marked_proven()),
            "the fixture is a proved zero: {proved:?}"
        );
        let forward = |verdict| CertifyError::IntervalNotForward { verdict };
        let meter = |verdict| CertifyError::SpanMeterCollapsed { verdict };
        let arm = |verdict| CertifyError::ArmCollapsed { sample: 4, verdict };
        let crossing = |lever, verdict| CertifyError::NotTransverse {
            sample: 4,
            lever,
            verdict,
        };
        let second = |verdict| CertifyError::NotSecondOrderSeparated { sample: 4, verdict };
        let tube = |verdict| CertifyError::TubeNotSeparated { verdict };
        let below = Refused::Negative {
            margin: MarginDiag::value(-5e-9),
        };
        let extent = Some(crate::ssi::PointLever::Extent);
        let rows = [
            (
                forward(zero(sized)),
                "the stored parameter interval is not shown to run forward (length 5e-10 m)",
            ),
            (
                forward(zero(across)),
                "the stored parameter interval is not shown to run forward (length [-2e-10, \
                 3e-10] m)",
            ),
            (
                forward(proved),
                "the stored parameter interval is not shown to run forward (length \
                 3.725e-9 m)",
            ),
            (
                forward(zero(none)),
                "the stored parameter interval is not shown to run forward (length 0 m)",
            ),
            (
                forward(below),
                "the stored parameter interval runs backwards by 5e-9 m",
            ),
            (
                CertifyError::WindingExceeded,
                "the stored parameter interval spans more than one full turn of its carrier",
            ),
            (
                meter(zero(sized)),
                "the lower bound on the spline carrier's length from its metered knot domain is \
                 not shown above zero (margin 5e-10 m), so the stored interval has no proven \
                 metre scale",
            ),
            (
                meter(below),
                "the lower bound on the spline carrier's length from its metered knot domain is \
                 below zero (margin -5e-9 m), so the stored interval has no proven metre scale",
            ),
            (
                arm(zero(across)),
                "at sample 4 the edge is not shown between faces wide enough, for how they curve, \
                 to measure their angle (margin [-2e-10, 3e-10] m)",
            ),
            (
                arm(zero(none)),
                "at sample 4 the edge is not shown between faces wide enough, for how they curve, \
                 to measure their angle (margin 0 m)",
            ),
            (
                arm(below),
                "at sample 4 the edge is not between faces wide enough, for how they curve, to \
                 measure their angle (margin -5e-9 m)",
            ),
            (
                crossing(None, zero(sized)),
                "at sample 4 the faces are not shown to cross (margin 5e-10 m of the crossing \
                 angle, levered by the arm it is read over), though the edge's description says \
                 they do",
            ),
            (
                crossing(extent, zero(sized)),
                "at sample 4 the faces are not shown to cross (margin 5e-10 m of the crossing \
                 angle, levered by the feature extent), though the edge's description says they \
                 do",
            ),
            (
                crossing(None, below),
                "at sample 4 the faces do not cross (margin -5e-9 m of the crossing angle, levered \
                 by the arm it is read over), though the edge's description says they do",
            ),
            (
                crossing(extent, below),
                "at sample 4 the faces do not cross (margin -5e-9 m of the crossing angle, levered \
                 by the feature extent), though the edge's description says they do",
            ),
            (
                second(zero(sized)),
                "at sample 4 the faces are not shown to curve apart at second order (margin \
                 5e-10 m of the curvature difference, levered by the arm it is read over), so they \
                 might not fix where the edge runs, though its description says they do",
            ),
            (
                second(below),
                "at sample 4 the faces do not curve apart at second order (margin -5e-9 m of the \
                 curvature difference, levered by the arm it is read over), so they cannot fix \
                 where the edge runs, though its description says they do",
            ),
            (
                tube(zero(sized)),
                "along the whole edge the second-order tube's lower bound on the curvature \
                 difference is not shown above zero (margin 5e-10 m, levered by the arm it is read \
                 over), so the faces are not proved to fix where it runs, though its description \
                 says they do",
            ),
            (
                tube(below),
                "along the whole edge the second-order tube's lower bound on the curvature \
                 difference is below zero (margin -5e-9 m, levered by the arm it is read over), so \
                 the faces are not proved to fix where it runs, though its description says they \
                 do",
            ),
        ];
        // No payload claims no size or names a cause its verdict did not
        // decide, and a definite arm hedges nothing. A zero arm's whole
        // render, ending included, claims no size either.
        let claims = [
            "no length",
            "not long enough",
            "not above zero",
            "spans no",
            "is zero",
            "within the tolerance",
        ];
        for (error, payload) in rows {
            let text = error.to_string();
            assert_eq!(text, payload, "{error:?}");
            for claim in claims {
                assert!(
                    !text.contains(claim),
                    "the payload claims {claim:?}: {text}"
                );
            }
            assert_eq!(
                crate::recourse::repeated_words(&text),
                Vec::<String>::new(),
                "a word said twice: {text}"
            );
            let shown = match error.decision().map(|(_, arm)| arm) {
                Some(RefusedArm::SignCertain(_)) => {
                    assert!(
                        !text.contains("not shown"),
                        "a decided verdict hedged: {text}"
                    );
                    continue;
                }
                Some(RefusedArm::Zero(Classified { margin, .. })) => margin,
                arm => panic!("every row is a refused verdict: {arm:?}"),
            };
            // An exact or proved zero shows no size, so its ending says so.
            if shown == none || shown.marked_proven() {
                continue;
            }
            for reading in [Reading::Build, Reading::AtRest] {
                let text = error.render(reading);
                for claim in claims {
                    assert!(
                        !text.contains(claim),
                        "{reading:?} claims {claim:?}: {text}"
                    );
                }
            }
        }
        for (error, note) in [
            (meter(zero(none)), "the speed floor has reached its limit"),
            (arm(zero(none)), "faces of no extent"),
        ] {
            let text = error.render(Reading::Build);
            assert_eq!(
                text.matches(note).count(),
                1,
                "a reading of no size says so once, in its ending: {text}"
            );
            assert!(!error.to_string().contains(note), "{text}");
        }
    }

    /// **The transversality margin's lever arm ends as a width, not an
    /// angle**: an escalation of the arm the wedge is metered over names
    /// that edge's faces' extent and their bend, and offers the tolerance
    /// the arm gives, in band and in the zero band alike; the wedge's own
    /// escalation keeps the angle. (The review of PR 3513's fix pass
    /// rendered the arm under `Transversality`: "if this angle is
    /// intended, tighten the tolerance below 5e-11 m".)
    #[test]
    fn the_transversality_arm_ends_as_a_width_not_an_angle() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for (margin, below) in [(5e-9, "5e-10"), (5e-10, "5e-11")] {
            let cause = Indeterminate {
                margin: MarginDiag::value(margin),
                band,
                predicate: crate::WedgeRead::Arm.erased(),
                terminal_sliver: false,
            };
            let render = |check| {
                CertifyError::Escalated {
                    check,
                    sample: 1,
                    cause,
                }
                .render(Reading::Build)
            };
            let arm = render(CertCheck::TransversalityArm);
            assert!(
                arm.starts_with(
                    "the width the faces' angle is measured across at sample 1 escalated: "
                ) && arm.ends_with(&format!(
                    "Recourse: move the geometry so that edge's faces clearly run farther and \
                         none curves tightly there, or, if this width or the gap its faces \
                         open is intended, tighten the tolerance below {below} m"
                )),
                "{arm}"
            );
            assert!(
                render(CertCheck::Transversality).contains("if this angle is intended"),
                "the wedge keeps its angle"
            );
        }
    }

    /// **A carrier off its chart ends by the door that reads it, and one
    /// read in band at a pose in its lever** (D3, D4 ¶1 (iv)): the edge
    /// certificate's `Incidence` refusal, decided off (with no margin or
    /// past the pose) or read within the band at the pose. A definite miss
    /// is the kernel's defect at a build, the stored culprit at rest and
    /// the damaged file at import; the read in band is the geometry's
    /// lever at every door, never a defect, and only a definite miss says
    /// the curve does not lie on its chart.
    #[test]
    fn a_carrier_off_its_chart_ends_by_the_door_and_at_a_pose_in_its_lever() {
        let refusal = |margin| {
            CertifyError::Incidence(crate::IncidenceRefusal::off_chart(
                geom::SurfaceKind::Cone,
                geom::CurveKind::Line,
                "WHY",
                margin,
            ))
        };
        let m = geom_core::MarginDiag::value(4e-10);
        let file = FileCoincidence::new(1e-6);
        for (margin, off) in [
            (None, true),
            (Some(crate::OffMargin::Past(m)), true),
            (Some(crate::OffMargin::InBand(m)), false),
        ] {
            let e = refusal(margin);
            assert_eq!(e.to_string().contains("does not lie on"), off, "{e}");
            assert_eq!(
                e.decision().map(|(check, _)| check),
                Some(CertCheck::ChartIncidence),
                "{e:?}"
            );
            let at = |at: ReadAt| e.ending(at).unwrap_or_default();
            if off {
                assert_eq!(at(Reading::Build.into()), KERNEL_DEFECT_ENDING, "{e:?}");
                assert_eq!(
                    at(Reading::AtRest.into()),
                    geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
                    "{e:?}"
                );
                assert_eq!(at(file.into()), DAMAGED_FILE_ENDING, "{e:?}");
            } else {
                for door in [Reading::Build.into(), Reading::AtRest.into(), file.into()] {
                    let ending = at(door);
                    assert!(
                        ending.starts_with("Recourse: move the geometry so the edge sits clear")
                            && !ending.contains("defect"),
                        "{e:?} at {door:?}: {ending}"
                    );
                }
            }
        }
    }

    /// A decision's class, as the hand-written table states it
    /// ([`class_table`]).
    #[derive(Debug, PartialEq, Eq)]
    enum Class {
        Sized(SizedPass, RefusedSide),
        NoSize(Unsized),
        Miss(Unsized),
        Undefined,
        /// A lane choice's lever-only "not yet" ([`Ending::NotYet`]).
        NotYet,
        /// Ended by its read ([`Ending::Incidence`]): a definite miss by
        /// the door, a read in band by its lever.
        Incidence,
        /// A stated image's miss ([`Ending::Stated`]): definite by the
        /// door's culprit, in band by its lever.
        Stated,
    }

    /// **Every decision's class, written out by hand** in taxonomy
    /// order: the one place a check's refused side is spelled for the
    /// tests, so they read it here rather than restate it.
    fn class_table() -> Vec<(CertCheck, Class)> {
        use Class::{Miss, NoSize, NotYet, Undefined};
        use RefusedSide::{Lever, StoredContradiction, Unminted};
        use SizedPass::{NonNegative, Positive};
        vec![
            (CertCheck::EndpointStart, Miss(Unsized::Defect)),
            (CertCheck::EndpointEnd, Miss(Unsized::Defect)),
            (CertCheck::ParamSpan, Class::Sized(Positive, Unminted)),
            (CertCheck::ParamSpanMeter, Class::Sized(Positive, Lever)),
            (CertCheck::ParamWinding, Class::Sized(NonNegative, Unminted)),
            (
                CertCheck::ImageSpan,
                Class::Sized(Positive, StoredContradiction),
            ),
            (
                CertCheck::SurfaceResidual {
                    surface: SurfaceKey::default(),
                },
                Miss(Unsized::Fit),
            ),
            (
                CertCheck::WitnessSurfaceResidual {
                    surface: SurfaceKey::default(),
                },
                Miss(Unsized::Defect),
            ),
            (CertCheck::WitnessMidpoint, Miss(Unsized::Defect)),
            (
                CertCheck::Transversality,
                Class::Sized(Positive, StoredContradiction),
            ),
            (CertCheck::TransversalityTube, Class::Sized(Positive, Lever)),
            (CertCheck::TransversalityArm, Class::Sized(Positive, Lever)),
            (CertCheck::TangentPlanes, Undefined),
            (
                CertCheck::TangentSecondOrder,
                Class::Sized(Positive, StoredContradiction),
            ),
            (CertCheck::TangentParallel, Miss(Unsized::Defect)),
            (CertCheck::TangentGap, Miss(Unsized::Defect)),
            (CertCheck::TangentHull, Miss(Unsized::Bound)),
            (CertCheck::TangentTube, Class::Sized(Positive, Lever)),
            (CertCheck::MappedSource, Miss(Unsized::Defect)),
            (CertCheck::ChartResidual, Miss(Unsized::Defect)),
            (CertCheck::StatedImage, Class::Stated),
            (CertCheck::ChartImage, NoSize(Unsized::Defect)),
            (CertCheck::ChartClass, NotYet),
            (CertCheck::GeneralLane, NotYet),
            (CertCheck::ChartIncidence, Class::Incidence),
            (CertCheck::PlaneNurbsOnLocus, Miss(Unsized::Fit)),
            (CertCheck::PlaneNurbsHull, Miss(Unsized::Bound)),
            (CertCheck::PlaneNurbsHullValue, Miss(Unsized::Bound)),
            (CertCheck::AnalyticBreakResidual, Miss(Unsized::Fit)),
            (CertCheck::AnalyticHull, Miss(Unsized::Bound)),
            (
                CertCheck::PlaneNurbsReportedTransversality,
                NoSize(Unsized::Defect),
            ),
            (
                CertCheck::PlaneNurbsChartSpeed,
                Class::Sized(Positive, Lever),
            ),
            (
                CertCheck::PlaneNurbsChartSpeedBound,
                Class::Sized(Positive, Lever),
            ),
        ]
    }

    /// Every decision's class, pinned against [`class_table`] (D4 ¶1
    /// (i)): a decision that passes on a nonzero sign is sized, with its
    /// pass set and its refused side; an exact construction ends as a
    /// defect, an approximation as a fit and a certified bound on the
    /// miss as a bound; a residual, whose refused margin is a miss, is
    /// marked so as any of them. The table is the independent side, so a
    /// decision `ending()` misfiles fails here.
    #[test]
    fn each_decision_is_classified_as_the_table_says() {
        use Class::{Miss, NoSize, NotYet, Undefined};
        let table = class_table();
        assert_eq!(table.len(), all_checks().len());
        for check in all_checks() {
            let (_, want) = table
                .iter()
                .find(|(c, _)| *c == check)
                .unwrap_or_else(|| panic!("{check:?} is missing from the table"));
            let got = match check.ending() {
                Ending::Sized(sized) => Class::Sized(sized.passes, sized.side),
                Ending::Unsized(no_size) => NoSize(no_size),
                Ending::Residual(residual) => Miss(residual),
                Ending::Undefined(_) => Undefined,
                Ending::NotYet => NotYet,
                Ending::Incidence => Class::Incidence,
                Ending::Stated(_) => Class::Stated,
            };
            assert_eq!(&got, want, "{check:?}");
            // A lever is named exactly where the decision is sized. An
            // incidence ends by its read, never from the check.
            let at_build = match check.ending() {
                Ending::Incidence => crate::IncidenceRead::Off(None).ending(Reading::Build),
                _ => check.recourse(RefusedArm::SignCertain(None), Reading::Build),
            };
            let named = at_build.starts_with(geom_core::MOVE_RECOURSE);
            assert_eq!(named, matches!(want, Class::Sized(..)), "{check:?}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod general_arm_rows {
    use super::{CertCheck, check_residual};
    use geom_core::{Band, Margin, Tol};

    /// **The edge certificate's residual builder refuses the incidence
    /// check** (`pcurve_cache::general`): `check_residual`, handed
    /// `ChartIncidence` and a definite residual, panics rather than mint
    /// `ResidualExceeded { check: ChartIncidence, .. }`, which
    /// `CertifyError::incidence_read` would not read as an incidence
    /// refusal.
    #[test]
    #[should_panic(expected = "an incidence refusal minted as a general arm")]
    fn a_general_arm_minted_with_the_incidence_check_panics() {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let mut max = 0.0_f64;
        let _ = check_residual(
            geom_core::test_support::StandIn::Reading,
            CertCheck::ChartIncidence,
            0,
            Margin::of(1.0_f64),
            band,
            &mut max,
        );
    }
}

/// **An edge's locus is compared by its stored numbers** (the review of
/// PR 9108, F1): two copies of one certified edge whose loci are over
/// pairs that differ in a plane's frame `v` alone, which a frame's
/// `Debug` does not print, differ in `locus` (`EdgeCurve::stored_differences`).
/// Red under a comparison of the locus by `Debug`.
#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]
mod a_locus_is_compared_by_its_numbers {
    use super::*;

    /// Two planes of one frame run back two ways (`reversed`,
    /// `reversed_as_difference`), differing in the sign of a zero of `v`
    /// alone: a frame's `Debug` does not print `v`, so the two print alike
    /// and store other numbers (the review of PR 9108's witness).
    fn planes_apart_in_v_alone() -> (geom::Surface<f64>, geom::Surface<f64>) {
        use geom_core::{Point3, RigidMotion, Vec3};
        let candidates = [
            (Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.0, -2.0, 1.0)),
            (Vec3::new(1.0, 2.0, 3.0), Vec3::new(3.0, 0.0, -1.0)),
            (Vec3::new(2.0, 1.0, 2.0), Vec3::new(1.0, 0.0, -1.0)),
        ];
        let plane = |m: RigidMotion<f64>| geom::Surface::Plane {
            frame: geom::Frame::of_motion(&m),
        };
        for (w, u) in candidates {
            let m = RigidMotion::squared(Point3::new(0.0, 0.0, 0.0), w, u);
            let (v, wv) = (m.linear().c1, m.linear().c2);
            if [wv.x, wv.y, wv.z].contains(&0.0) || ![v.x, v.y, v.z].contains(&0.0) {
                continue;
            }
            let (a, b) = (plane(m.reversed()), plane(m.reversed_as_difference()));
            assert_eq!(
                format!("{a:?}"),
                format!("{b:?}"),
                "the witness: the two planes print alike"
            );
            return (a, b);
        }
        panic!("no candidate frame has a zero in v and none in w")
    }

    /// **An image is on a surface by one sum, the carrier's distance from
    /// that surface and no other** ([`Certificate::image_within`]): bounds of
    /// 0.2 and 0.9 of the band from the pair's two surfaces, each under its key,
    /// against an image 0.5 of the band off the carrier, and against a
    /// plane's projection, which is as far off as the carrier is from the
    /// other surface. Red if the two are not summed, if the other surface's
    /// bound is read, or if a limb that is a pass counts as a number.
    #[test]
    fn an_image_is_on_a_surface_by_the_sum_of_its_two_distances() {
        use crate::ImageOff::{Projection, Row};
        let band = Band::linear(geom_core::Tol::witness()).expect("a band");
        let eps = band.zero();
        let (p0, p1) = (Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
        let edge = EdgeCurve::certify(
            EdgeCurveSpec::line_between(p0, p1),
            p0,
            p1,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band,
            NurbsLane::certified(),
        )
        .expect("the chord certifies");
        let by = |x: f64| crate::OffBy::enclosed(geom_core::Interval::from_bounds(0.0, x * eps));
        let mut minted: slotmap::SlotMap<SurfaceKey, ()> = slotmap::SlotMap::with_key();
        let keys = [0, 1, 2].map(|_| minted.insert(()));
        let off = |off: [Option<f64>; 2]| Certificate {
            carrier_off: Some([0, 1].map(|k| (keys[k], off[k].map_or(crate::OffBy::Pass, by)))),
            ..edge.certificate().clone()
        };
        let of = off([Some(0.2), Some(0.9)]);
        for (image, on) in [
            (0.5, [true, false]),
            (0.08, [true, true]),
            (0.9, [false, false]),
        ] {
            let got = [0, 1].map(|k| of.image_within(keys[k], Row(by(image)), band));
            assert_eq!(got.map(|sum| sum.is_some()), on, "{image} of the band");
        }
        // The bound kept is the sum itself, rounded up.
        let sum = of
            .image_within(keys[0], Row(by(0.5)), band)
            .expect("within");
        assert!((sum.metres() / eps - 0.7).abs() < 1e-9, "{sum:?}");
        let projected = |c: &Certificate<f64>| {
            [0, 1].map(|k| c.image_within(keys[k], Projection, band).is_some())
        };
        assert_eq!(projected(&of), [false; 2], "a plane's image");
        assert_eq!(projected(&off([Some(0.2), Some(0.7)])), [true; 2]);
        let unread = off([None, Some(0.2)]);
        let got = [0, 1].map(|k| unread.image_within(keys[k], Row(by(0.1)), band).is_some());
        assert_eq!(got, [false, true], "a limb with no bound");
        assert_eq!(projected(&unread), [false; 2], "nor a plane's image");
        let foreign = of.image_within(keys[2], Row(by(0.0)), band);
        assert_eq!(foreign, None, "a surface that is not the pair's");
    }

    #[test]
    fn a_pair_apart_in_a_frames_v_alone_is_not_the_same_support() {
        let (a, b) = planes_apart_in_v_alone();
        let (p0, p1) = (Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
        let edge = EdgeCurve::certify(
            EdgeCurveSpec::line_between(p0, p1),
            p0,
            p1,
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            Band::linear(geom_core::Tol::witness()).expect("a band"),
            NurbsLane::certified(),
        )
        .expect("the chord certifies");
        let other = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::unit_y(),
                geom_core::Vec3::unit_x(),
            ),
        };
        let band = Band::linear(geom_core::Tol::witness()).expect("a band");
        let over = |plane: &Surface<f64>| {
            LocusCertificate::stand_in(
                edge.carrier().clone(),
                edge.params(),
                [plane, &other],
                band,
                None,
            )
        };
        // The control: the helper the comparison reads.
        assert!(
            over(&a).stored_numbers_equal(&over(&a)) && !over(&a).stored_numbers_equal(&over(&b)),
            "the control: one support compares the same, the two planes' do not"
        );
        let with = |plane: &Surface<f64>| EdgeCurve {
            certificate: Certificate {
                locus: Some(over(plane)),
                ..edge.certificate().clone()
            },
            ..edge.clone()
        };
        assert_eq!(
            with(&a).stored_differences(&with(&a)),
            Vec::<&str>::new(),
            "the control: one locus is no difference"
        );
        assert_eq!(
            with(&a).stored_differences(&with(&b)),
            ["locus"],
            "a locus over a pair apart in a plane's v alone"
        );
    }
}

#[cfg(test)]
mod edge_contact_tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Point3, Vec3};

    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).unwrap()
    }

    fn frame(axis: Vec3<f64>, u: Vec3<f64>) -> geom::Frame<f64> {
        geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, u)
    }

    /// **A contact the one reader decides the other class refuses the
    /// certificate** (C7): two planes square to each other along the y
    /// axis cross along all of it, so a `TangentIntersection` there is
    /// refused; a unit sphere and a unit cylinder touch along all of their
    /// equator, so an `Intersection` there is refused. Neither stands on
    /// its samples as an unread edge does.
    #[test]
    fn a_contrary_contact_refuses_the_certificate() {
        let reach = crate::ReachBounds::exact(fixture_lever(1.0));
        let floor = Surface::Plane {
            frame: frame(Vec3::unit_z(), Vec3::unit_x()),
        };
        let wall = Surface::Plane {
            frame: frame(Vec3::unit_x(), Vec3::unit_y()),
        };
        let axis = geom::Curve3::line(
            Point3::new(0.0, 0.0, 0.0),
            geom::stated_direction(Vec3::unit_y()),
        );
        let crossing = edge_contact(
            &[],
            [&floor, &wall],
            &axis,
            (-1.0, 1.0),
            true,
            reach,
            band(),
        );
        assert!(
            matches!(
                crossing,
                Err(CertifyError::ContactContrary { crossing: true })
            ),
            "{crossing:?}"
        );
        assert!(
            edge_contact(
                &[],
                [&floor, &wall],
                &axis,
                (-1.0, 1.0),
                false,
                reach,
                band()
            )
            .is_ok()
        );
        let ball = Surface::Sphere {
            frame: frame(Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let pipe = Surface::Cylinder {
            frame: frame(Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let equator = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let span = (0.0, 1.0);
        let touch = edge_contact(&[], [&ball, &pipe], &equator, span, false, reach, band());
        assert!(
            matches!(
                touch,
                Err(CertifyError::ContactContrary { crossing: false })
            ),
            "{touch:?}"
        );
        assert!(edge_contact(&[], [&ball, &pipe], &equator, span, true, reach, band()).is_ok());
    }
}
