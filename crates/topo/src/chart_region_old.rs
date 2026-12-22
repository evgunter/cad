#![allow(warnings)]

use geom::Surface;
use geom_core::k_stats::{Magnitude, decide_magnitude};
use geom_core::period::{Exact, Extent, NotForward, Period, TurnRows};
use geom_core::{
    Band, Bounds, CertifiedBounds, Decide, Indeterminate, InfSpeed, Margin, Point2, Sign, Vec2,
    is_underflowed_length,
};

use crate::body::Body;
use crate::entity::{FaceKey, HalfEdgeKey, LoopKey};
use crate::ray_walk::{self, ParityRows, RayFault};
use crate::validate::{decide, decide_nonzero, decide_positive};

/// The certified overlap answer (both outcomes are *definite*; every
/// non-definite configuration is a typed error).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartOverlap {
    /// The trim regions' intersection has **definitely-positive
    /// model-space area** — the patch record's blessing direction.
    ///
    /// # Exactly what the margin behind this says, and about what
    ///
    /// Two rows produce this variant and the reading splits between
    /// them. `chart_region_cyl_band_area`
    /// ([`cylinder_pair_overlap`]) scales by the cylinder's EXACT
    /// arms `(r, 1)`, so its metred chart IS the model metric and its
    /// mean width is the model region's, full stop. The paragraphs
    /// below are about the general row.
    ///
    /// The decided margin (`chart_region_area`) is the region's mean
    /// width `2A/P` **in the metred chart** — the chart polygon
    /// scaled by [`certified_arms`]' lever arms. That copy is a
    /// certified metric CONTRACTION of the model image, so what
    /// transfers to model space is the AREA: `|det| ≥ 1` pointwise
    /// gives `A_model ≥ A_scaled > 0`, and area positivity is what
    /// this variant claims.
    ///
    /// **The mean width does NOT transfer as-is, and this variant
    /// does not claim it does.** Under a contraction the perimeter
    /// grows as well as the area, and `2A/P` is not monotone: the
    /// honest general relation is
    /// `mw_model ≥ (ρ/√T)·mw_scaled`, with `ρ` and `T` the assembly's
    /// own skew discount and normalized trace bound
    /// ([`certified_arms`]), a factor that is exactly **1** on a
    /// plane or cylinder chart — whose arms are exact constants, so
    /// the metred chart IS the model metric and the scaled reading is
    /// the model reading — and as small as ~0.026 on a rational
    /// spline wall. A chart whose stretch is concentrated in thin
    /// boundary layers is the shape that separates the two readings
    /// (`a_stretch_concentrating_chart_separates_the_two_widths`).
    ///
    /// So: definite area, always; a mean width that is the model
    /// region's only on the exact-arm charts, and elsewhere a reading
    /// on the contracted copy that bounds the model's only after the
    /// `ρ/√T` factor.
    PositiveArea,
    /// The trim regions are definitely disjoint — a patch record
    /// claiming this pair is stale.
    Empty,
}

/// Typed refusal/escalation of [`chart_region_overlap`] (closed enum,
/// D3 style: every arm names its recourse).
///
/// `Clone` and `PartialEq` because the refusal is CARRIED: the census
/// wraps it in
/// [`ValidationError::CensusUnsupported`](crate::ValidationError::CensusUnsupported)'s
/// cause, and that error is `Clone + PartialEq` so a consumer can
/// hold and compare a whole report. `Eq` is not available — the
/// escalation arm carries `f64` margins — which is the same reason
/// `ValidationError` has none.
#[derive(Clone, Debug, PartialEq)]
// The variant roster the sample-coverage row reads (test builds only).
#[cfg_attr(
    test,
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(ChartRegionErrorKind), vis(pub(crate)), derive(strum::EnumIter))
)]
pub enum ChartRegionError {
    /// The pair has no exact chart identity: C2's caveat — two
    /// descriptions of one locus may differ as charts — makes a
    /// chart-space test unachievable; recourse is one description
    /// (a shared key, or bit-identical data), not a numeric chart
    /// comparison.
    ChartDivergence {
        /// What was missing (same key, bit-identical data, …).
        detail: &'static str,
    },
    /// A loop's chart image is outside the planar trim inventory
    /// (module docs) — a sinusoid `Harmonic` (the tilted-cut class),
    /// a `Fitted` image, or a trig channel that is not an
    /// exact-structural zero.
    NonPlanarTrim {
        /// The face whose loop refused.
        face: FaceKey,
        /// The half-edge carrying the refusing pcurve.
        half_edge: HalfEdgeKey,
        /// The inventory statement violated.
        what: &'static str,
    },
    /// A plane face's trim edge, imaged on demand, refused on its
    /// incidence on the plane: decided off it, read at a pose, or
    /// undecided. It carries that read, which each reader ends at its own
    /// door by the one map (`geom_brep::IncidenceRead::ending`; at rest,
    /// the validator's classifier); its `Display` is the payload alone,
    /// and `render(at)` ends it at the reader's door.
    TrimOffFace {
        /// The face whose loop refused.
        face: FaceKey,
        /// The half-edge whose carrier was read.
        half_edge: HalfEdgeKey,
        /// The image's incidence read.
        read: geom_brep::IncidenceRead,
    },
    /// A minting chart's stored cache is absent — the body's rows must
    /// be completed before region queries (the finish completes them,
    /// `crate::finish::complete_in_place`); only plane charts are
    /// derive-on-demand.
    MissingCache {
        /// The half-edge with no stored cache.
        half_edge: HalfEdgeKey,
    },
    /// The chart has no certified positive LOWER stretch bound in at
    /// least one channel over the pair's own window, so no
    /// positive-extent claim can be metred honestly there: a sphere
    /// window reaching a pole, a cone window straddling the apex, a
    /// degenerate ring torus, a spline chart whose derivative net
    /// crosses zero or whose skew swallows its own bound. The `sup`
    /// bounds exist for every chart and are the wrong side here
    /// ([`certified_arms`]), so they are not a fallback.
    ArmUnbounded {
        /// The chart kind that refused.
        chart: &'static str,
    },
    /// The pair's loops do not fit one period-wide azimuth window on
    /// a periodic chart — no common-branch region representation
    /// exists (module docs).
    SeamBranch,
    /// The whole-period fold that carries one cylinder description's
    /// chart window onto the other's names no branch: the two windows'
    /// midpoints sit ON a half-period mark and the pair's answers on the
    /// two branches astride it disagree. The tie declines, never
    /// certifying a false overlap.
    PeriodFold,
    /// A declared pair's two carrier DESCRIPTIONS are definitely apart
    /// somewhere over the pair's OWN extent. Door 1 bounds the two
    /// planes' gap over the faces' boundaries; read here, each face's
    /// cover off each plane, the descriptions do not agree, so neither can stand as the
    /// pair's representative chart. Emitters, each metering its own quantity:
    /// the planar arm's `chart_region_carrier_tilt` (the carriers'
    /// separation at the trims' own vertices) and the cylinder arm's
    /// `chart_region_cyl_radius` / `chart_region_cyl_tilt` /
    /// `chart_region_cyl_offset` / `chart_region_cyl_transfer` (the
    /// chart transfer's error, bounded from the descriptions and
    /// measured at the trims). Recourse is the geometry, not the
    /// declaration: a contact the size of a table is not certified by
    /// a disagreement a peg would absorb.
    CarrierTilt,
    /// The pair's boundaries touch (collinear overlap, a crossing at
    /// an endpoint, coincident-but-not-bit-identical loops): the
    /// overlap area is not decidable at this ε in either direction.
    TouchingBoundary,
    /// A loop's chart polygon has no definite orientation: the band
    /// decides its signed area `Zero` (degenerate at this ε), so a tighter
    /// band may orient it.
    DegenerateLoop {
        /// The face whose loop degenerated.
        face: FaceKey,
        /// The loop.
        r#loop: LoopKey,
    },
    /// A face's outer loop is a lone vertex: the face has no outline,
    /// so no region to read ([`crate::NoOutline`]).
    NoOutline(crate::NoOutline),
    /// A loop's chart image has fewer than three straight segments, so it
    /// is no polygon the area test reads. Mixed: a loop collapsed in its
    /// structure beside one a periodic chart's wrap closes in one or two
    /// iso-lines, a reading not built.
    ShortLoop {
        /// The face whose loop is short.
        face: FaceKey,
        /// The loop.
        r#loop: LoopKey,
        /// The chart vertices it images to.
        vertices: usize,
    },
    /// A margin landed in the sliver band (in-band overlap, in-band
    /// crossing, in-band area) — the genuine escalation.
    Escalated(Indeterminate),
    /// Every ray of the fixed 2-D schedule grazed the polygon
    /// ([`crate::ray_walk::NoRaySettled`]).
    RayExhausted,
    /// The interior-witness schedule did not run: the pair carries
    /// more boundary segments than [`WITNESS_SEGMENT_CAP`], so the
    /// arrangement was never built and no cell was probed. No
    /// candidate was certified and none was ruled out either.
    ///
    /// Distinct from [`Self::TouchingBoundary`] because it is a
    /// distinct fact. `TouchingBoundary` says the overlap is not
    /// decidable at this ε; this says the search was not made. A fat,
    /// perfectly decidable overlap reaches it, and a caller that read
    /// the two as one refusal would take a bound on the work for a
    /// statement about the geometry.
    WitnessSegmentCapExceeded {
        /// The pair's boundary-segment count, over
        /// [`WITNESS_SEGMENT_CAP`].
        segments: usize,
    },
    /// The interior-witness schedule stopped at its cell cap: it
    /// probed [`WITNESS_CELL_CAP`] cell centres without certifying one,
    /// and the arrangement had more. The pair was within
    /// [`WITNESS_SEGMENT_CAP`], so the arrangement was built; the
    /// cells past the cap were never offered, so nothing was ruled
    /// out.
    ///
    /// Distinct from [`Self::TouchingBoundary`] because a probe that
    /// fails to certify measures nothing against the overlap: this
    /// says the search stopped, on a pair whose overlap may be fat and
    /// decidable in a cell the walk did not reach. Distinct from
    /// [`Self::WitnessSegmentCapExceeded`] because its lever is the
    /// other cap, and the work was partly done.
    WitnessCellCapExceeded {
        /// The pair's boundary-segment count, within
        /// [`WITNESS_SEGMENT_CAP`].
        segments: usize,
        /// Cell centres probed before the walk stopped: the cap.
        cells: usize,
    },
    /// A trim edge's metred chart length is not an ordinary number:
    /// past about 1e154 m its squared components overflow and `|edge|`
    /// is unbounded (`∞` at a point scalar, an enclosure reaching `∞`
    /// at the interval scalar, [`Real::is_bounded`](geom_core::Real::is_bounded)), and under about
    /// 1e-162 m they flush and `|edge|` is `0` for a nonzero edge
    /// ([`geom_core::is_underflowed_length`], a point-scalar question:
    /// at the interval scalar an underflowed length still encloses the
    /// true one, and the rungs escalate on it). Every crossing rung
    /// levers by edge lengths, so either end reads a height wrong.
    /// Recourse is the model's scale, not ε.
    EdgeScale,
    /// A face of the pair has no cover ([`crate::cover::face_cover`]), so
    /// its carrier gates have no region to read: the carrier's own refusal
    /// and each boundary entity that left its boundary unread.
    FaceUncovered(crate::cover::FaceUncovered),
    /// A face of the pair has no surface yet
    /// ([`crate::SurfaceMiss::Pending`]): a body mid-construction, which
    /// tier 3 refuses at rest.
    PendingFace {
        /// The pending face.
        face: FaceKey,
    },
    /// The topology could not be walked, or the crossing walk
    /// contradicted itself (fail-loud kernel-invariant class).
    Corrupt,
}

/// [`ChartRegionError::EdgeScale`]'s reason and recourse, which
/// `validate` reads apart — the census's `ChordScale` wording, with
/// the bounds it leaves out.
pub(crate) const EDGE_SCALE_REASON: &str = "an edge there is too long or too short to measure \
     (longer than about 1e154 m or shorter than about 1e-162 m)";
pub(crate) const EDGE_SCALE_RECOURSE: &str =
    "Recourse: rescale the model so every edge length is an ordinary number";

/// What [`ChartRegionError::Escalated`] leaves undecided.
pub(crate) const OVERLAP_SUBJECT: &str = "how the two faces' regions overlap";

impl ChartRegionError {
    /// **This refusal's standing** ([`geom_core::ladder::Refusal`]), by
    /// the `[failure.taxonomy]` row each variant's doc puts it in.
    /// Exhaustive with no catch-all arm, so an added variant states its
    /// standing here before it compiles.
    ///
    /// - Kept by its margin (row 1(b)): [`Self::Escalated`], and
    ///   [`Self::TrimOffFace`] where its incidence read is undecided.
    /// - In band, with no margin carried (row 1(b): a tighter band may
    ///   decide it): [`Self::RayExhausted`] (every ray grazed),
    ///   [`Self::TouchingBoundary`] (not decidable at this ε),
    ///   [`Self::PeriodFold`] (a gap decided on a half-period mark, the
    ///   branches astride it disagreeing), [`Self::DegenerateLoop`] (an
    ///   orientation the band decides zero) and [`Self::TrimOffFace`]
    ///   where its read is at a pose (a band-decided zero).
    /// - A limit (row 2: a reading not built, or a bound on the work):
    ///   [`Self::ChartDivergence`], [`Self::NonPlanarTrim`],
    ///   [`Self::ArmUnbounded`], [`Self::SeamBranch`], both witness caps
    ///   and [`Self::FaceUncovered`] (no region read for a face).
    /// - A limit (row 1(b): a precision limit the model controls, which no
    ///   tolerance moves; its lever is the model's scale):
    ///   [`Self::EdgeScale`] (an edge length no ordinary number holds).
    /// - An abort: [`Self::MissingCache`] (a body that must re-mint, row
    ///   1(a)); [`Self::CarrierTilt`] (the declaration's carriers
    ///   definitely apart, row 1(a)); [`Self::PendingFace`] (a body
    ///   mid-construction, row 1(a)); [`Self::Corrupt`] (row 4);
    ///   [`Self::TrimOffFace`] where its read is a decided miss (a trim
    ///   its own plane contradicts, row 4 at a build); and
    ///   [`Self::ShortLoop`], which mixes classes (a loop collapsed in its
    ///   structure beside a periodic wrap not built), since a ladder must
    ///   never read past what may be a fault.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a refusal of the whole query.
    pub(crate) const fn refusal(
        &self,
    ) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::{Aborts, Refusal};
        match self {
            Self::Escalated(diag) => Ok(Refusal::Margin(*diag)),
            Self::RayExhausted
            | Self::TouchingBoundary
            | Self::PeriodFold
            | Self::DegenerateLoop { .. } => Ok(Refusal::InBand),
            // A plane trim's incidence read, by its class.
            Self::TrimOffFace { read, .. } => match read {
                geom_brep::IncidenceRead::Undecided(diag) => Ok(Refusal::Margin(*diag)),
                geom_brep::IncidenceRead::AtPose(_) => Ok(Refusal::InBand),
                geom_brep::IncidenceRead::Off(_) => Err(Aborts),
            },
            Self::ChartDivergence { .. }
            | Self::NonPlanarTrim { .. }
            | Self::ArmUnbounded { .. }
            | Self::SeamBranch
            | Self::WitnessSegmentCapExceeded { .. }
            | Self::WitnessCellCapExceeded { .. }
            | Self::EdgeScale
            | Self::FaceUncovered(_) => Ok(Refusal::Limit),
            Self::NoOutline(_) => Ok(crate::live::LONE_LOOP_REFUSAL),
            Self::MissingCache { .. }
            | Self::CarrierTilt
            | Self::PendingFace { .. }
            | Self::Corrupt
            | Self::ShortLoop { .. } => Err(Aborts),
        }
    }

    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::ChartDivergence { detail } => write!(
                f,
                "chart-region: no exact chart identity ({detail}) — the pair \
                 escalates: two descriptions of one locus may differ as charts, so \
                 no chart-space overlap test exists for it. Give the pair one \
                 description — one shared surface key, or two bit-identical \
                 descriptions — since no numeric comparison of two charts stands \
                 in for one"
            ),
            Self::NonPlanarTrim {
                face,
                half_edge,
                what,
            } => write!(
                f,
                "chart-region: face {face} half-edge {half_edge} is outside the \
                 planar trim inventory ({what}) — the area test is exact on straight \
                 chart segments and refuses typed beyond them. Re-mint the pcurve \
                 as a straight chart segment where the geometry admits one, or read \
                 the pair on a chart the trim is straight in; the tilted-cut class \
                 is the named exclusion and has neither, so it waits on the curved \
                 region lane"
            ),
            // The read is the payload; the region query's caller ends it
            // at its own door (`IncidenceRead::ending`).
            Self::TrimOffFace { read, .. } => {
                write!(
                    f,
                    "chart-region: an edge of a plane face {}",
                    if read.is_definite() {
                        "does not lie on the face's plane"
                    } else {
                        "is not shown on the face's plane"
                    }
                )?;
                match at {
                    Some(at) => write!(f, ". {}", read.ending(at)),
                    None => Ok(()),
                }
            }
            Self::MissingCache { half_edge } => write!(
                f,
                "chart-region: half-edge {half_edge} has no stored pcurve cache on \
                 a minting chart — complete the body's rows (finish it) before region \
                 queries"
            ),
            Self::ArmUnbounded { chart } => write!(
                f,
                "chart-region: a {chart} chart has no certified positive lower stretch \
                 bound over this pair's window, so the positive-area claim cannot be \
                 metred honestly — restrict the pair to a window clear of the chart's \
                 degeneracy (a pole, an apex, a fold), or read the pair on a chart that \
                 has one"
            ),
            Self::SeamBranch => write!(
                f,
                "chart-region: the pair's loops do not fit one period-wide azimuth \
                 window — different periodic branches have no common region \
                 representation (branch normalization is a later rung). Re-seat the \
                 trims so both loops fall inside one branch, or split the pair at \
                 the seam and ask about each half"
            ),
            Self::PeriodFold => write!(
                f,
                "chart-region: the cross-description angular fold could not be \
                 pinned to one whole period — the two windows sit a genuine \
                 half-period tie apart and the pair reads differently on the two \
                 branches; \
                 the tie declines, it never certifies. Move one \
                 description's window off the half-period tie, or re-describe the \
                 pair on one cylinder rather than two"
            ),
            Self::CarrierTilt => write!(
                f,
                "chart-region: a declared pair's two carrier descriptions are \
                 definitely apart over the pair's OWN extent — the representative \
                 chart needs the two descriptions to agree everywhere the trims \
                 reach, and Door 1's 1 m lever arm does not price a contact at \
                 its own size. Bring the two carriers into agreement over the \
                 pair's own extent — re-fit or re-seat one of them; the \
                 declaration cannot close a gap the geometry has"
            ),
            Self::TouchingBoundary => write!(
                f,
                "chart-region: the trim boundaries touch at this ε — overlap area is \
                 not decidable in either direction. Move the boundaries definitely \
                 apart or definitely across each other — a touch is the one \
                 configuration this test has no answer for — or read the pair at a \
                 tighter ε"
            ),
            Self::ShortLoop {
                face,
                r#loop,
                vertices,
            } => write!(
                f,
                "chart-region: loop {loop} of face {face} images to {vertices} straight \
                 chart segment(s), too few to bound a polygon the area test reads. Repair \
                 the loop so its chart image is three or more straight segments, or \
                 drop its rows for the finish to derive again"
            ),
            Self::DegenerateLoop { face, r#loop } => write!(
                f,
                "chart-region: loop {loop} of face {face} has no definite chart \
                 orientation (degenerate polygon at this ε). Repair the loop so its \
                 chart image encloses area — collapsed or collinear runs are the \
                 usual cause — or drop its rows for the finish to derive again"
            ),
            // A poisoned margin is reached by no declaration or move.
            Self::Escalated(diag) if diag.margin.is_invalid() => write!(
                f,
                "chart-region: {}",
                geom_brep::recourse::undecided_at(
                    diag,
                    OVERLAP_SUBJECT,
                    // reads-at: build — an invalid margin is the build's construction, ended at a
                    // build at every door
                    geom_brep::recourse::at_build(at)
                        .map(|at| geom_brep::recourse::defect_ending(at).to_owned()),
                )
            ),
            Self::Escalated(diag) => write!(
                f,
                "chart-region: a decision about {OVERLAP_SUBJECT} is too close to call: {diag}"
            ),
            Self::RayExhausted => write!(f, "chart-region: {}", ray_walk::NoRaySettled),
            Self::WitnessSegmentCapExceeded { segments } => write!(
                f,
                "chart-region: the interior-witness schedule did not run on a \
                 {segments}-segment trim pair, over its segment cap of \
                 {WITNESS_SEGMENT_CAP} — no cell was probed, so the overlap is \
                 neither certified nor ruled out; simplify the pair's trims"
            ),
            Self::WitnessCellCapExceeded { segments, cells } => write!(
                f,
                "chart-region: the interior-witness schedule stopped at its cell \
                 cap of {WITNESS_CELL_CAP} on a {segments}-segment trim pair, after \
                 {cells} cell probe(s) certified nothing — the search stopped, so \
                 the overlap is neither certified nor ruled out; simplify the \
                 pair's trims, or read it on a chart whose boundaries meet in fewer \
                 places"
            ),
            Self::EdgeScale => write!(
                f,
                "chart-region: {EDGE_SCALE_REASON}. {EDGE_SCALE_RECOURSE}"
            ),
            Self::FaceUncovered(why) => write!(
                f,
                "chart-region: a face of the pair has no region to read its carriers over: \
                 {why}"
            ),
            Self::PendingFace { face } => write!(
                f,
                "chart-region: face {face}: {}. {}",
                geom_brep::PENDING_SURFACE,
                crate::pcurves::PLACEHOLDER_RECOURSE
            ),
            Self::NoOutline(_) => write!(
                f,
                "chart-region: a face's outline is a single vertex, so the face bounds no \
                 region to read. {}",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING
            ),
            Self::Corrupt => write!(
                f,
                "chart-region: unwalkable topology or a self-contradictory crossing \
                 walk — a kernel invariant, not an input a caller can repair. \
                 Rebuild the body through the Euler operators, and report this: \
                 a walk that contradicts itself is a defect in whatever wrote the \
                 arena"
            ),
        }
    }
}

geom_brep::ended_by_write!(ChartRegionError);

impl std::error::Error for ChartRegionError {}

/// **The chart-region door, as a value** — what lets a `Decide`-generic
/// MIXED pass (the census arms) hold a dual body without holding a
/// chart-region predicate. The census runs at every `AtRestPolicy`
/// scalar with a bracket, a [`Dual`](geom_core::Dual) included, and
/// no bound on a whole function can say *"this arm certifies, the rest
/// does not"*; so the passes that run at both kinds of scalar take the
/// door as `Option<T::RegionLane>`, and `None` is the arm's own typed
/// refusal ([`crate::ValidationError::CensusLaneUnsupported`] at the
/// two reporting arms, a `false` at the crossing rung's backing
/// consult) rather than a silent skip.
///
/// Holding a value IS the statement that the scalar can certify: the
/// one constructor is [`RegionLane::certified`], in an `impl` block
/// bounded `Decide + `[`CertifiedBounds`], and its two fields are
/// [`chart_region_overlap`] and [`glued_pair_overlap`] — the doors
/// themselves, at the same bound, so the certified callers reach the
/// same functions on the same inputs (`wiring_rows` pins both
/// pointers). Nothing dispatches on the scalar at run time and there
/// is no blanket impl: the certified name
/// ([`crate::validate_pseudomanifold_certificate`]) supplies `Some` by
/// name and its `_structural` twin supplies `None`.
///
/// **What this value is for, and what it is not.** It is not what
/// keeps a dual out of the predicate: the doors' own bound is
/// `Decide + `[`CertifiedBounds`], which [`geom_core::Dual`] does not
/// satisfy, so the predicate is uninstantiable at one however it is
/// reached — including from outside the crate, where no census is
/// running. That matches the other lane doors (`topo::QuadLane::certified`,
/// `geom_brep::FittedLane::certified`), all of which carry
/// [`geom_core::CertifiedEnclosure`]. See the M9-2 entry in
/// `geom-core/src/real.rs`'s `Bounds` scope rule.
///
/// **The symbolic tier over a certifying scalar** (`geom_core::sym`)
/// holds the BASE scalar's doors, run at `Sym<T>` itself: the tier
/// alters one decision rule inside the scalar and nothing about what a
/// chart region is, so demoting it to the dual's `None` would drop a
/// certified door from the driver's own replay; `Sym<T>:
/// CertifiedBounds` whenever `T` is, so the constructor is there for
/// it.
///
/// A scalar that does not certify has no such type
/// ([`crate::QuadLane`]'s paragraph), and the census holds
/// [`crate::AtRestPolicy::RegionLane`] with no values there:
///
/// ```compile_fail,E0277
/// use geom_core::Dual64;
/// use topo::RegionLane;
/// let _ = RegionLane::<Dual64>::certified();
/// ```
#[derive(Clone, Copy)]
#[allow(clippy::type_complexity)]
pub struct RegionLane<T: geom_core::Certifies> {
    /// [`chart_region_overlap`], and nothing else can be written here
    /// (`wiring_rows` pins the pointer).
    chart_overlap:
        fn(&Body<T>, FaceKey, &Body<T>, FaceKey, Band) -> Result<ChartOverlap, ChartRegionError>,
    /// [`glued_pair_overlap`] — the same door for a pair whose chart
    /// authority may be a VERIFIED DECLARATION, which adds the
    /// world-carrier arm below the structural rung and therefore
    /// demands Door 1's premise band in hand. Pinned the same way.
    declared_overlap: fn(
        &Body<T>,
        FaceKey,
        &Body<T>,
        FaceKey,
        CarrierPremise,
        Band,
    ) -> Result<ChartOverlap, ChartRegionError>,
}

// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
impl<T: geom_core::Certifies + CertifiedBounds + geom_brep::ScalarLanes> RegionLane<T> {
    /// The certified chart-region doors — the whole inventory of this
    /// value, and the only constructor there is.
    #[must_use]
    pub const fn certified() -> Self {
        Self {
            chart_overlap: chart_region_overlap::<T>,
            declared_overlap: glued_pair_overlap::<T>,
        }
    }

    /// Whether both doors are the certified ones ([`Self::certified`]).
    #[cfg(test)]
    pub(crate) fn is_certified(&self) -> bool {
        std::ptr::fn_addr_eq(
            self.chart_overlap,
            chart_region_overlap::<T> as fn(_, _, _, _, _) -> _,
        ) && std::ptr::fn_addr_eq(
            self.declared_overlap,
            glued_pair_overlap::<T> as fn(_, _, _, _, _, _) -> _,
        )
    }
}

/// **A [`RegionLane`] as a pass that runs at every scalar holds it**:
/// the lane at a scalar that certifies, [`geom_core::NoLane`] (no
/// values) at one that does not (`geom-core` README, DL5.3). Sealed: the lane and
/// `NoLane` are its only implementors, so a pass that holds one holds
/// the value of the lane's one constructor or nothing. In the block
/// below every method is written out, so the seal is what refuses it:
///
/// ```compile_fail,E0277
/// use geom_core::Band;
/// use topo::{Body, CarrierPremise, ChartOverlap, ChartRegionError, FaceKey};
/// #[derive(Clone, Copy)]
/// struct Mine;
/// impl topo::RegionLaneOf<f64> for Mine {
///     fn chart_overlap(
///         self,
///         _a: &Body<f64>,
///         _fa: FaceKey,
///         _b: &Body<f64>,
///         _fb: FaceKey,
///         _band: Band,
///     ) -> Result<ChartOverlap, ChartRegionError> {
///         unimplemented!()
///     }
///     fn declared_overlap(
///         self,
///         _a: &Body<f64>,
///         _fa: FaceKey,
///         _b: &Body<f64>,
///         _fb: FaceKey,
///         _premise: CarrierPremise,
///         _band: Band,
///     ) -> Result<ChartOverlap, ChartRegionError> {
///         unimplemented!()
///     }
/// }
/// ```
pub trait RegionLaneOf<T: Decide>: crate::lane_seal::Sealed + Copy + Send + Sync {
    /// The chart-region overlap of two faces (`chart_region_overlap`).
    fn chart_overlap(
        self,
        body_a: &Body<T>,
        face_a: FaceKey,
        body_b: &Body<T>,
        face_b: FaceKey,
        band: Band,
    ) -> Result<ChartOverlap, ChartRegionError>;

    /// The overlap of a pair declared on one carrier (`glued_pair_overlap`).
    fn declared_overlap(
        self,
        body_a: &Body<T>,
        face_a: FaceKey,
        body_b: &Body<T>,
        face_b: FaceKey,
        premise: CarrierPremise,
        band: Band,
    ) -> Result<ChartOverlap, ChartRegionError>;
}


impl<T: Decide> RegionLaneOf<T> for geom_core::NoLane {
    fn chart_overlap(
        self,
        _body_a: &Body<T>,
        _face_a: FaceKey,
        _body_b: &Body<T>,
        _face_b: FaceKey,
        _band: Band,
    ) -> Result<ChartOverlap, ChartRegionError> {
        match self {}
    }

    fn declared_overlap(
        self,
        _body_a: &Body<T>,
        _face_a: FaceKey,
        _body_b: &Body<T>,
        _face_b: FaceKey,
        _premise: CarrierPremise,
        _band: Band,
    ) -> Result<ChartOverlap, ChartRegionError> {
        match self {}
    }
}

/// **The door's WIRING** — the rows that say which free functions
/// [`RegionLane::certified`] holds, rather than what they answered.
///
/// Why a wiring row compares pointers rather than outputs:
/// `certified_enclosure_impl_census`'s module doc.
///
/// `certified_enclosure_impl_census` counts
/// the scalars instantiated here against the `CertifiedEnclosure`
/// impls in the tree, both directions, and counts the tree's door
/// values against its roster of helpers.

/// **The predicate** (module docs): trilean-honest trim-region overlap
/// of two faces on one STRUCTURALLY-identified chart. Pass the same
/// `&Body` twice for the at-rest (one-body) site.
///
/// This is the exact door and it stays exact: a pair with no shared
/// `SurfaceKey` and no bit-identical description gets
/// [`ChartRegionError::ChartDivergence`] here however coincident its
/// geometry looks, since two charts of one locus are not one chart. A pair
/// whose chart authority is a VERIFIED DECLARATION is a different
/// question, asked at [`glued_pair_overlap`] — which asks this one
/// first.
///
/// # Errors
///
/// [`ChartRegionError`] — chart divergence (rung 3), inventory or arm
/// refusals, seam-branch refusal, touch/degenerate configurations,
/// in-band escalations, unwalkable topology.
///
/// # Scalars
///
/// The bound is `Decide + `[`CertifiedBounds`]: this door's `Ok` is a
/// grant, so it is open to exactly the scalars that can certify. A
/// bracket-carrying scalar passes —
///
/// ```
/// use geom_core::Band;
/// use topo::{Body, FaceKey, chart_region_overlap};
/// fn admitted(b: &Body<f64>, f: FaceKey, band: Band) {
///     let _ = chart_region_overlap(b, f, b, f, band);
/// }
/// ```
///
/// — and [`Dual`](geom_core::Dual) does not, whether or not a
/// [`RegionLane`] is in hand:
///
/// ```compile_fail,E0277
/// use geom_core::{Band, Dual64};
/// use topo::{Body, FaceKey, chart_region_overlap};
/// fn evicted(b: &Body<Dual64>, f: FaceKey, band: Band) {
///     let _ = chart_region_overlap(b, f, b, f, band);
/// }
/// ```
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
pub fn chart_region_overlap<T: Decide + CertifiedBounds>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    // 1. Chart identity (fixed gate order, D9: identity → inventory →
    //    arms → seam → machinery).
    let surface = declared_chart(body_a, face_a, body_b, face_b)?;
    overlap_on(
        body_a,
        face_a,
        body_b,
        face_b,
        &surface,
        ChartRead::Minted,
        band,
    )
}

/// **What Door 1 read of a pair's carriers**, the premise
/// [`glued_pair_overlap`] runs on: one carrier on a margin decided Zero,
/// or a coincidence in band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarrierPremise {
    /// Door 1 decided the carriers one: the gates run on the run's own
    /// band.
    Decided,
    /// Door 1 read the carriers in band: the gates run on
    /// [`in_band_premise`]'s tighter band, and no interior witness is
    /// read.
    InBand,
}

impl CarrierPremise {
    /// The band the premise's gates decide against, over the run's
    /// `band`.
    #[must_use]
    pub fn band(self, band: Band) -> Band {
        match self {
            Self::Decided => band,
            Self::InBand => in_band_premise(band),
        }
    }
}

/// **The premise band of a pair whose carriers Door 1 read in band**:
/// `band` with its zero edge halved, its escalate edge kept. A carrier
/// coincidence in band has already spent part of the ε budget at Door
/// 1's own rows, so the gates [`glued_pair_overlap`] runs on its
/// premise decide against this tighter band.
#[must_use]
fn in_band_premise(band: Band) -> Band {
    match Band::new(band.zero() / 2.0, band.escalate()) {
        Ok(tight) => tight,
        // Halving a valid band's zero edge keeps 0 < zero/2 < escalate:
        // the constructor cannot refuse (D2 row 4).
        Err(_) => unreachable!("halving a valid band's zero edge keeps it valid"),
    }
}

/// **The declared pair's overlap door** — what a face–face record whose
/// chart authority may be a VERIFIED DECLARATION (rung 3) certifies
/// through, in the fixed order structural-identity-first.
///
/// Three authorities answer the same question, in fixed order:
///
/// - [`declared_chart`] — the descriptions are ONE chart (a shared
///   key, or bit-identical data), so the trims are read in it
///   directly. Strictly stronger, so it is asked first.
/// - the **shared world carrier**, PLANAR pairs
///   ([`world_carrier`]): a representative frame, legitimate exactly
///   to the extent of that function's frame-invariance lemma, and only
///   once [`carrier_agreement`] has certified that the two
///   descriptions agree over the PAIR'S OWN EXTENT.
/// - the **certified-ε enclosure**, CYLINDER pairs
///   ([`cylinder_pair_overlap`], issue 943's residue closed): one
///   description's trim images carried across the exact affine chart
///   relation onto the other's, gated by that arm's own carrier
///   agreement at the pair's own extent.
///
/// A pair with none of the three keeps [`declared_chart`]'s typed
/// divergence, per kind:
///
/// - **sphere** — residue: the enclosure needs the fold on BOTH chart
///   coordinates plus polar-cap branch handling, and the arm gate
///   already refuses spheres ([`ChartRegionError::ArmUnbounded`]: no
///   exact constant lever arms). Closing shape on record: the
///   certified-ε enclosure with inf-arm bounds.
/// - **cone** — residue: as the sphere (no exact constant arms; the
///   apex compounds it); same recorded closing shape.
/// - **torus** — residue: two periodic coordinates, plus the #968
///   declared-Rest lane owns the torus descent; same recorded closing
///   shape, sequenced with that lane.
///
/// # `premise` — Door 1's reading, as the band it leaves
///
/// The world carrier is a carrier BECAUSE Door 1 read the two faces one
/// carrier, so this door is not independent of Door 1 and the type says
/// so: it cannot be reached without the band Door 1's reading leaves
/// its premise. That is `band` itself where Door 1 decided the carriers
/// one (a margin decided Zero), and [`in_band_premise`] where it read
/// them in band. It is READ in two places: the planar interior-witness
/// rung, which runs only on the run's own band ([`interior_witness`]
/// states why), and the cylinder arm's gates, which decide against it
/// ([`cylinder_pair_overlap`]'s premise section). The cylinder arm
/// still has no witness rung (a flush cylinder seat's collinear-boundary
/// refusal stands, stated below).
///
/// # Errors
///
/// [`ChartRegionError`], as [`chart_region_overlap`], plus
/// [`ChartRegionError::CarrierTilt`].
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
pub fn glued_pair_overlap<T: geom_brep::ScalarLanes + CertifiedBounds>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
    premise: CarrierPremise,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    // INVARIANT: a shared trim boundary is what a FLUSH seat is made of,
    // and it is not by itself an undecidable area. The region walk cannot
    // build intersection pieces across a collinear boundary overlap and
    // refuses honestly, and a boundary in band of the other's (a
    // NEAR-flush seat) escalates there; a point certified strictly
    // interior to BOTH trims proves the intersection contains a disc of
    // definitely-positive radius, which IS the positive claim. The rung
    // runs on whichever chart the pair was read in, and only ever turns a
    // REFUSAL into a proof — it can neither contradict a decided answer
    // nor manufacture an `Empty`: its decline carries the walk's refusal,
    // which no reader takes for an empty overlap.
    let rescued = |read: Result<ChartOverlap, ChartRegionError>,
                   carrier: &Surface<T>,
                   uv_a: &FaceUv<T>,
                   uv_b: &FaceUv<T>| match read {
        Err(refusal @ (ChartRegionError::TouchingBoundary | ChartRegionError::Escalated(_))) => {
            match interior_witness(
                body_a, face_a, body_b, face_b, carrier, uv_a, uv_b, premise, band,
            ) {
                WitnessOutcome::Certified => Ok(ChartOverlap::PositiveArea),
                // The rung's schedule stopped short. That is a fact about
                // the work, not about the geometry, so it does NOT leave
                // the carried refusal standing under a name that says the
                // overlap is undecidably thin.
                WitnessOutcome::SegmentCapExceeded { segments } => {
                    Err(ChartRegionError::WitnessSegmentCapExceeded { segments })
                }
                WitnessOutcome::CellCapExceeded { segments, cells } => {
                    Err(ChartRegionError::WitnessCellCapExceeded { segments, cells })
                }
                WitnessOutcome::Declined => Err(refusal),
            }
        }
        other => other,
    };
    let divergence = match declared_chart(body_a, face_a, body_b, face_b) {
        Ok(surface) => {
            let uv_a = extract_face_uv(body_a, face_a, &surface, ChartRead::Minted, band)?;
            let uv_b = extract_face_uv(body_b, face_b, &surface, ChartRead::Minted, band)?;
            let read = overlap_of_uv(body_a, face_a, body_b, face_b, &surface, &uv_a, &uv_b, band);
            return rescued(read, &surface, &uv_a, &uv_b);
        }
        Err(divergence) => divergence,
    };
    // The kind gate (fixed order: cylinder enclosure, then the planar
    // world carrier, then the per-kind divergence — the doc lists the
    // residue each refused kind keeps).
    if matches!(face_surface(body_a, face_a)?, Surface::Cylinder { .. })
        && matches!(face_surface(body_b, face_b)?, Surface::Cylinder { .. })
    {
        return cylinder_pair_overlap(body_a, face_a, body_b, face_b, premise, band);
    }
    let carrier = world_carrier(body_a, face_a, body_b, face_b, divergence)?;
    // The gate that makes the representative choice honest — and the
    // one that discharges `contfp`'s on-plane precondition below.
    carrier_agreement(body_a, face_a, body_b, face_b, band)?;
    let uv_a = extract_face_uv(body_a, face_a, &carrier, ChartRead::WorldCarrier, band)?;
    let uv_b = extract_face_uv(body_b, face_b, &carrier, ChartRead::WorldCarrier, band)?;
    let read = overlap_of_uv(body_a, face_a, body_b, face_b, &carrier, &uv_a, &uv_b, band);
    rescued(read, &carrier, &uv_a, &uv_b)
}

/// Which description a loop walk's chart polygon is a picture OF.
///
/// INVARIANT: a stored pcurve cache is the image of the face's OWN
/// minting chart, so reading it against a foreign chart would be a
/// picture of the wrong description. A carrier chart the face does not
/// itself describe admits only the image derived from each boundary
/// edge's WORLD curve.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ChartRead {
    /// The face's own chart: stored cache, else the plane
    /// derive-on-demand image.
    Minted,
    /// A shared world carrier: every boundary edge's world curve read
    /// into THIS chart, caches never consulted (plane charts only —
    /// the affine image is exact and branchless).
    WorldCarrier,
}

/// The pipeline below the chart-authority gate (fixed order, D9:
/// identity → inventory → arms → seam → machinery), run on whichever
/// chart the authority produced.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn overlap_on<T: Decide + Bounds>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
    surface: &Surface<T>,
    read: ChartRead,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    // 2. UV loop extraction, variant-gated (face A then face B, outer
    //    then rings, cycle order).
    let uv_a = extract_face_uv(body_a, face_a, surface, read, band)?;
    let uv_b = extract_face_uv(body_b, face_b, surface, read, band)?;
    overlap_of_uv(body_a, face_a, body_b, face_b, surface, &uv_a, &uv_b, band)
}

/// The pipeline below the loop extraction: arms, seam, machinery.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
#[allow(clippy::too_many_arguments)] // the pipeline's whole state, no less
fn overlap_of_uv<T: Decide + Bounds>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
    surface: &Surface<T>,
    uv_a: &FaceUv<T>,
    uv_b: &FaceUv<T>,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    // 3. Certified LOWER arms over the pair's own v-window, or a
    //    typed refusal. Inf-side because the claim below is a
    //    POSITIVE-extent one (`certified_arms`).
    // The window is over BOTH faces' extracted loops, and neither can
    // be empty: `loop_uv_polygon` refuses `ShortLoop` on any loop
    // with fewer than 3 vertices — the outer loop and every ring —
    // before extraction returns, so a `FaceUv` reaching here has at
    // least three vertices per polygon. A `None` therefore means the
    // extraction gate let an empty polygon through, which is a kernel
    // bug and not a shape any input can present; it is announced, not
    // laundered into a typed refusal that would read as a bad body.
    let Some((v_lo, v_hi)) = v_window(uv_a, uv_b) else {
        unreachable!(
            "chart-region: both faces' UV loops are empty, but \
             `loop_uv_polygon` refuses `ShortLoop` below three \
             vertices on the outer loop and on every ring, so an \
             empty polygon cannot reach the arm stage"
        )
    };
    let (arm_u, arm_v) = certified_arms(surface, v_lo, v_hi, band)?;

    // 4. Seam-branch gate (periodic charts).
    seam_gate(surface, uv_a, uv_b, band)?;

    // 5. Chart-space machinery on metred coordinates.
    let a = ScaledFace::build(body_a, face_a, uv_a, arm_u, arm_v, band)?;
    let b = ScaledFace::build(body_b, face_b, uv_b, arm_u, arm_v, band)?;
    let same_face = core::ptr::eq(body_a, body_b) && face_a == face_b;
    overlap_of_regions(&a, &b, same_face, band)
}

/// **The shared world carrier of a declared PLANAR pair** — face A's
/// plane description, taken as the pair's REPRESENTATIVE FRAME.
///
/// # This is a choice of frame, and this is the lemma that licenses it
///
/// [`geom::Surface::Plane`] carries `origin`, `normal` AND `u_ref`,
/// and `u_ref` is documented as carrying the in-plane frame
/// convention — a plane description DOES have chart parameters, so
/// "the world embedding has none" is false about the type. This
/// function returns `s_a`: it picks **A's frame**, and a real seat's
/// two descriptions disagree on all three fields (a `Rest` pair's
/// normals are opposed by construction). What licenses the choice is
/// not an absence of parameters. It is that the ANSWER does not depend
/// on it.
///
/// **Lemma (frame invariance).** Let `φ_A(u, v) = o_a + u·û_a + v·v̂_a`
/// with `v̂ = n̂ × û`, and `φ_B` likewise. Each is an ISOMETRY of the
/// Euclidean plane onto its carrier, because `û` and `v̂` are
/// orthonormal. When [`carrier_agreement`] decides `Zero`, the two
/// carriers coincide to within ε over the pair's own extent, so there
/// `ψ = φ_B⁻¹ ∘ φ_A` is — within ε — a plane isometry: a rotation, a
/// translation, and possibly a reflection.
///
/// Everything this module computes downstream of the loop walk is a
/// Euclidean invariant of the plane, hence fixed by `ψ`:
/// `loop_measures`' shoelace `|2A|` and perimeter, `proper_crossings`'
/// incidence, `polygon_relation`'s containment, [`interior_witness`]'s
/// strict interiority, and the final `over_lever(2A, P)` mean width.
/// ORIENTATION is the one thing a reflection does not fix — and it is
/// exactly the field an opposed pair differs in — but it is absorbed
/// STRUCTURALLY rather than numerically: `ScaledFace::build`
/// normalizes every loop to CCW through the
/// `chart_region_orientation` trilean before any of that machinery
/// runs. The metering is likewise unmoved, because a plane chart's
/// [`certified_arms`] are `(1, 1)` in either frame — a plane chart's
/// coordinates ARE metres. Therefore [`ChartOverlap::PositiveArea`]
/// and [`ChartOverlap::Empty`] are invariant under which description
/// is taken as representative, which is the claim. ∎
///
/// # What the lemma does NOT claim (stated because it matters)
///
/// The CERTIFIED answers are invariant. The REFUSAL boundary is not
/// exactly: [`crate::ray_walk`]'s schedule is a fixed table of
/// directions in CHART coordinates, so which ray fires — and whether a
/// near-grazing configuration escalates or decides — rotates with the
/// frame; and `ψ` is not exactly representable in `f64`, so a margin
/// within a few ulps of a band edge may classify differently in the
/// two frames. That is the module's standing posture, not a hole in
/// it: the claim earned here is *certified everywhere within ε*, and
/// `decide`'s `Ok(Zero)` has never meant bit-zero. Argument-order
/// symmetry is pinned as a row on the fixture corpus
/// (`topo/tests/m9_c1_rest_face_rung.rs`), and
/// [`carrier_agreement`]'s own margin is symmetric BY CONSTRUCTION —
/// see there.
///
/// # Planar only
///
/// A curved pair keeps the divergence it arrived with. Two
/// independently authored curved descriptions of one locus differ in
/// `u_ref` and seam, no world embedding arbitrates that, and there is
/// no isometry lemma to be had: the chart map of a cylinder is not an
/// isometry of the parameter rectangle in the azimuth direction unless
/// the two radii agree exactly, and the seam makes containment itself
/// branch-dependent.
///
/// # Errors
///
/// The `divergence` it was handed, for any pair that is not
/// plane-on-plane; [`ChartRegionError::Corrupt`] for unwalkable
/// topology.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn world_carrier<T: Decide + Bounds>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
    divergence: ChartRegionError,
) -> Result<Surface<T>, ChartRegionError> {
    let s_a = face_surface(body_a, face_a)?;
    let s_b = face_surface(body_b, face_b)?;
    if matches!(s_a, Surface::Plane { .. }) && matches!(s_b, Surface::Plane { .. }) {
        Ok(s_a.clone())
    } else {
        Err(divergence)
    }
}

/// **A face's surface, as this module refuses it**: [`Body::face`]'s
/// [`crate::live::FaceView::surface`], a stale face key (the caller's
/// argument) [`ChartRegionError::Corrupt`] and a pending surface
/// [`ChartRegionError::PendingFace`].
fn face_surface<T: Decide>(body: &Body<T>, face: FaceKey) -> Result<&Surface<T>, ChartRegionError> {
    body.face(face)
        .ok_or(ChartRegionError::Corrupt)?
        .surface()
        .map_err(|_| ChartRegionError::PendingFace { face })
}

/// A face's plane description as `(origin, unit normal)`; the CHART
/// normal, unsigned — a point's distance to a plane is blind to which
/// side the material is on, and the sense question is Door 1's.
fn plane_frame<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<(geom_core::Point3<T>, geom_core::Vec3<T>), ChartRegionError> {
    match face_surface(body, face)? {
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            Ok((origin, normal))
        }
        _ => Err(ChartRegionError::Corrupt),
    }
}

/// **A face of the pair's region** ([`crate::cover::face_cover`]): the
/// extent its carrier gates read. A face with no cover refuses with its
/// reason ([`ChartRegionError::FaceUncovered`]); a face that does not
/// resolve is [`ChartRegionError::Corrupt`].
fn pair_cover<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Result<geom::cover::Cover<T>, ChartRegionError> {
    body.face(face).ok_or(ChartRegionError::Corrupt)?;
    // cover-reader: refuses — each face's cover read along the planes' normals and the cylinders' axes lengthens the margin and transfer lever: the pair declines or escalates more, never accepts
    crate::cover::face_cover(body, face, band).map_err(ChartRegionError::FaceUncovered)
}

/// Every boundary vertex of a face's region, outer loop then ring
/// cycles, cycle order (fixed schedule, D9), one per half-edge as
/// [`loop_uv_polygon`] images them: [`face_area`]'s cycles. A lone ring
/// bounds no area and has no half-edge to pair.
fn face_boundary_points<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Vec<geom_core::Point3<T>>, ChartRegionError> {
    Ok(face_area(body, face)?
        .cycles()
        .flat_map(|(lp, _)| lp.edges().into_iter().map(|m| m.point))
        .collect())
}

/// `face`'s region ([`crate::FaceView::area_loops_unchecked`]): a face
/// with no outline refused [`ChartRegionError::NoOutline`], and a face
/// or loop that does not resolve or walk [`ChartRegionError::Corrupt`].
fn face_area<T: geom_core::Real>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<crate::AreaLoops<'_, T>, ChartRegionError> {
    body.face(face)
        .ok_or(ChartRegionError::Corrupt)?
        .area_loops_unchecked()
        .map_err(|miss| match miss {
            crate::live::AreaMiss::NoOutline(no) => ChartRegionError::NoOutline(no),
            crate::live::AreaMiss::Torn(_) => ChartRegionError::Corrupt,
        })
}

/// **`chart_region_carrier_tilt`** — the metered gate that turns
/// [`world_carrier`]'s choice of representative from convenient into
/// honest: do the pair's two plane descriptions agree, everywhere the
/// pair's own trims reach?
///
/// # The margin, and why its lever is the pair's own extent
///
/// `m = max over BOTH faces' points p of
/// max(|(p − o_a)·n̂_a|, |(p − o_b)·n̂_b|)` — metres, a point-to-plane
/// distance, [`Margin::of`]'s door — each face read at its cover's range
/// along each normal ([`pair_cover`], [`geom::cover::Cover::range_along`]).
///
/// A point of face A lies on A's carrier, so its A-term is zero to the
/// cover and its B-term is the two carriers' SEPARATION at that
/// location; symmetrically for B's. So `m` bounds the largest
/// separation of the two carriers anywhere on the pair's own region.
/// Each term is affine in `p`, so its supremum over a face is its
/// cover's support: exact where the face's edges are segments and conic
/// arcs, not a small-angle bound.
///
/// **The lever is the pair's own extent, per vertex.** Door 1 reads
/// the two planes' gap, one offset less the other, over the two faces'
/// boundaries (`carrier_plane_reach` via
/// `carrier_eq::pair_door_reading_over`); this reads each face's points
/// off each plane. Here the tilt's contribution to each term is `r·sin θ` with `r` that
/// vertex's own distance from the carrier origin, and the offset term
/// rides in the same length. A tilt a peg absorbs and a tilt that opens
/// a millimetre across a table get different answers.
///
/// **The margin is symmetric BY CONSTRUCTION** (the argument-order
/// obligation): both faces' covers are read along both normals, so
/// swapping `(A, B)` for `(B, A)` permutes a `max` over an unchanged
/// multiset of `f64`s.
/// `T::max` is associative-commutative on point brackets, so the
/// margin is bit-identical in both orders — no appeal to the lemma's
/// ε framing is needed for THIS row.
///
/// # Three outcomes
///
/// - `Zero` — the carriers agree within ε over the pair's own extent.
///   The world carrier is an honest chart for this pair, and any point
///   built on it inside the region is on BOTH planes within ε, which
///   is what discharges `contfp`'s precondition in
///   [`interior_witness`].
/// - `Positive` — the carriers are definitely apart somewhere the
///   trims reach: [`ChartRegionError::CarrierTilt`]. Door 1 read the
///   planes' gap over the faces' boundaries; this reads each face's
///   cover off each plane, which reaches past a curved boundary by the
///   cover's slack, so the two readings can part
///   (`work/charttail/chart-region-reads-two-planes-over-two-faces-beside-the-face-pair-doors-reader.md`).
/// - in-band — [`ChartRegionError::Escalated`], the genuine residue.
///
/// The margin is a max of absolute values from zero: a magnitude
/// ([`geom_core::k_stats::decide_magnitude`]), with no negative sign.
///
/// # Errors
///
/// [`ChartRegionError`] — the tilt refusal, an escalation, or
/// unwalkable topology.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn carrier_agreement<T: geom_brep::ScalarLanes + Bounds>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
    band: Band,
) -> Result<(), ChartRegionError> {
    let (o_a, n_a) = plane_frame(body_a, face_a)?;
    let (o_b, n_b) = plane_frame(body_b, face_b)?;
    let mut worst = T::zero();
    for (body, face) in [(body_a, face_a), (body_b, face_b)] {
        let cover = pair_cover(body, face, band)?;
        for (o, n) in [(o_a, n_a), (o_b, n_b)] {
            let (lo, hi) = geom_brep::extent::cover_range_from(&cover, o, n);
            worst = worst.max(lo.abs()).max(hi.abs());
        }
    }
    match decide_magnitude("chart_region_carrier_tilt", Margin::of(worst), band) {
        Ok(Magnitude::Zero) => Ok(()),
        Ok(Magnitude::Positive) => Err(ChartRegionError::CarrierTilt),
        Err(diag) => Err(ChartRegionError::Escalated(diag)),
    }
}

/// One cylinder description's frame and radius.
fn cyl_frame<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<(geom::Frame<T>, T), ChartRegionError> {
    let surface = face_surface(body, face)?;
    match (surface.frame(), surface) {
        (Some(frame), Surface::Cylinder { radius, .. }) => Ok((frame, radius.get())),
        _ => Err(ChartRegionError::Corrupt),
    }
}

/// **The certified-ε overlap enclosure of a declared CYLINDER pair**
/// (issue 943's residue; the sanctioned closing shape of
/// CENSUS-REST-CLOSURE Q2 + latitude note 2). Door 2's cylinder arm:
/// trim overlap decided on the ONE carrier Door 1 verified, by
/// carrying face B's chart images across the exact affine relation
/// between the two descriptions' charts and running the module's own
/// region machinery in face A's chart.
///
/// # The transfer, and why it is exact modulo the gates
///
/// Write A's chart map `φ_A(u, v) = o_a + radial_a(u)·r_a + â_a·v`
/// and B's likewise. When the two descriptions describe ONE cylinder
/// — which is precisely what the carrier gates below certify to
/// within ε at the pair's own extent — the correspondence between the
/// charts is
///
/// ```text
/// u_A = δ + σ·u_B + k·τ        v_A = c + σ·v_B
/// δ  = atan2(û_b·ŵ_a, û_b·û_a)   (ŵ_a = â_a × û_a)
/// c  = (o_b − o_a)·â_a           σ = sign(â_a·â_b) ∈ {+1, −1}
/// ```
///
/// derived from the chart convention alone (`radial(u)` winds by the
/// right hand about `axis`, so an opposed axis winds the azimuth the
/// other way AND runs `v` the other way — σ flips both). In METRED
/// coordinates `(r·u, v)` the transfer is a plane isometry with
/// determinant +1 (σ = −1 is a rotation by π, never a reflection:
/// both charts' normals point radially outward, so both orient the
/// surface identically). No approximation enters the FORMULA; what is
/// approximate is the premise that the two descriptions agree, and
/// that premise is not assumed — it is DISCHARGED TWICE below: bounded
/// from the descriptions (the parametric gates, whose tilt lever
/// prices the radius) and then MEASURED at the trims themselves (the
/// `chart_region_cyl_transfer` row). The claim earned is *certified
/// everywhere within ε* (a small fixed multiple of the band, as
/// everywhere in this module), never *exact*.
///
/// # The carrier gates (the cylinder `carrier_agreement`)
///
/// Door 1's ladder read the same data as one displacement over a ball
/// enclosing both faces (`carrier_cyl_reach` via
/// `carrier_eq::pair_door_reading`: the axis offset at a pivot, the tilt
/// levered from it, the radius difference, summed); the enclosure
/// re-decides at the PAIR'S OWN
/// TRIMS (fixed order, D9). The quantity the gates must bound is the
/// TRANSFER ERROR `E(p) = φ_A(T(u, v)) − p` — not merely the
/// carriers' radial separation — and to first order it decomposes as
/// `|E| ≤ |Δr| + g⊥ + sin θ · ‖p − o_b‖`, where the last term is the
/// displacement of `p` under the rigid rotation aligning the two
/// frames. For `p` on B's cylinder, `‖p − o_b‖² = v² + r_b²`, so the
/// rotation term is levered by **both faces' reach from both origins**,
/// which holds the RADIUS (the tilt's first-order axial error is
/// `r·θ·cos u`, which no axial-reach lever prices; the review's
/// bilateral finding):
///
/// - `chart_region_cyl_radius` — `r_a − r_b`, metres at unit arm (a
///   length is not re-levered; enters `E` at weight one).
/// - `chart_region_cyl_tilt` — `‖â_a × â_b‖` levered by the farthest
///   either face's cover ([`pair_cover`]) stands from either
///   description's own origin (a union-max over an order-symmetric
///   multiset — the `chart_region_carrier_tilt` construction). It acts
///   on its Zero, so the lever is read from above: it is at least
///   `‖p − o_b‖` for every trim point, which widens toward decline — the
///   conservative direction; the second-order remainder rides the
///   module's standing small-multiple posture.
/// - `chart_region_cyl_offset` — the larger of the two perpendicular
///   origin-to-other-axis distances (`g⊥`), metres at unit arm
///   (symmetric by the same max-over-multiset construction).
///
/// All three `Zero` bound `E` everywhere on the trims — vertices AND
/// interiors, because each term is a description-level bound, not a
/// sample. A definite nonzero refuses
/// [`ChartRegionError::CarrierTilt`]; the unsigned (norm) margins are
/// magnitudes ([`geom_core::k_stats::decide_magnitude`]), with no
/// negative sign; in-band escalates named.
///
/// # The measured discharge (`chart_region_cyl_transfer`)
///
/// The parametric bound argues; this row MEASURES (the planar
/// `chart_region_carrier_tilt` structural read, transferred): for
/// every boundary vertex of both trims, the world-metre distance
/// between the vertex's transferred chart position mapped through A's
/// chart map and the vertex's own arena point — `‖φ_A(T(u, v)) − p‖`,
/// exactly the quantity the claim is about, at the trims themselves.
/// Face A's term runs the identity transfer, so the row also verifies
/// A's own minted images against A's own points. Exact at vertices;
/// the between-vertex gap is what the parametric gates close (their
/// bound is global). Zero proceeds; definite Positive refuses
/// [`ChartRegionError::CarrierTilt`]; in-band escalates.
///
/// # Door 1's premise, consumed
///
/// The transfer's premise is co-signed by Door 1's reading of the two
/// carriers, and `premise` is the band it leaves: the run's own where
/// the carriers decided one, and [`in_band_premise`] where Door 1 read
/// them in band, part of the ε budget already spent before this arm adds
/// its transfer error on top. The gate rows decide against it. The
/// tightening is a conservative allocation, not a derived identity — it
/// can only move a gate outcome from certify-onward into escalation,
/// never the reverse.
///
/// # The fold
///
/// `δ` is a principal-value angle and each polygon rides its own
/// pinned branch, so the transferred window may sit whole periods
/// away from A's. ONE integer `k` is decided per pair, from the gap
/// `mid_A − mid_B̃` between the two windows' azimuth midpoints, and
/// applied to every transferred vertex. It is decided as structure
/// ([`geom_brep::Period::decide`], `chart_region_period_fold`): sign
/// decisions at the half-period marks, levered by the radius, so the
/// shift is `k·τ` with `k` a literal at every scalar. A gap on or in
/// the band of a mark (the windows a half-period tie apart) is a tie
/// between the two branches astride it, each of which sees the mirror
/// image of the other's overlap: the pair is answered on both and the
/// answer kept where they agree. Two that disagree decline
/// [`ChartRegionError::PeriodFold`] on a mark and escalate in band.
///
/// # Decline posture (issue 1435's disclosure obligation)
///
/// This arm's schedule is: one global fold, no branch splitting, no
/// witness rescue. It therefore DECLINES on decidable geometry in
/// three named places, each typed:
///
/// - a pair whose folded windows cannot co-inhabit one period-wide
///   window ([`ChartRegionError::SeamBranch`] via [`seam_gate`]) even
///   when the quotient overlap is decidable — e.g. two full-period
///   walls whose seams disagree by more than ε (the full-wrap BAND
///   fast path below retires the rectangular sub-class; the rest
///   stands as the stated residue, branch normalization being a later
///   rung);
/// - a cylinder seat sharing trim boundary
///   ([`ChartRegionError::TouchingBoundary`]): the interior-witness
///   rung does not run here at all;
/// - the [`ChartRegionError::PeriodFold`] fold decline above.
///
/// The incompleteness is the schedule's, not the geometry's, and it is
/// disclosed here rather than sampled around.
///
/// The middle bullet is the one issue 1435 has since moved, and it
/// moved only on the planar side: [`interior_witness`]'s schedule is
/// now complete (its own docs carry the argument), so a PLANE pair no
/// longer declines a decidable overlap for want of a candidate. None
/// of that reaches this arm, and the reason is worth naming exactly,
/// because it is no longer the schedule. The schedule's completion is
/// a decomposition of the CHART plus a certificate from
/// [`crate::contain::contfp`], and the decomposition transfers to
/// `(θ·r, z)` unchanged — the blocker is the certificate: `contfp`
/// requires the query point already on the PLANE of the face, and a
/// cylinder pair has no plane to put it on. What this arm needs is
/// therefore a curved-carrier containment discharge, not more
/// candidates; until it has one, a cylinder seat's shared-boundary
/// refusal stands.
///
/// # The full-wrap band fast path
///
/// The ordinary mated shaft-in-bore pair is two FULL-PERIOD wall
/// rectangles whose seams need not agree. A full-period rectangle is
/// azimuth-invariant as a region of the quotient cylinder, so the
/// overlap question collapses to the axial interval intersection —
/// decided exactly, no fold needed, BEFORE the fold can decline it:
///
/// - `chart_region_cyl_wrap` — a rectangle's azimuth span against one
///   turn at the radius, the turn rule ([`Period::turn`]); a whole turn
///   is a full wrap.
/// - `chart_region_cyl_band` — the axial overlap of the two bands in
///   metres: `Positive` proceeds to the area claim, `Negative` is the
///   certified [`ChartOverlap::Empty`] (the stale-declaration arm),
///   `Zero` is a rim-sharing touch ([`ChartRegionError::TouchingBoundary`]).
/// - `chart_region_cyl_band_area` — the overlap band's mean width
///   `over_lever(2·τ·r·h, 2(τ·r + h))` after the module's standard
///   conservative ring deduction (ring measures are isometry
///   invariants, so the transferred rings' measures are their minted
///   ones). Positive certifies; anything else escalates.
///
/// Detection is structural (C6): exactly four exact-point vertices
/// forming an axis-aligned rectangle in chart coordinates — anything
/// else falls through to the general walk.
///
/// **Lane asymmetry, disclosed**: the transferred polygon's
/// coordinates carry `δ` (an `atan2` result) and the transfer's
/// products, which are NOT point brackets at the interval scalar —
/// so the exact-point read rejects `uv_b` there and the band fast
/// path is structurally **f64-only** (pinned by
/// `r1_mate5_interval_probe.rs`). At interval, full-period pairs take
/// the general path and decline honestly at the fold or seam gate;
/// the conservative direction — the asymmetry can suppress a
/// certification, never mint one.
///
/// # Frame invariance (the lemma, cylinder form)
///
/// The metred transfer `ψ: (r·u, v) ↦ (r·u_A, v_A)` is — within the ε
/// the gates certify — a plane isometry with det +1 (above), and
/// everything computed downstream of the loop walk is a Euclidean
/// invariant of the metred chart: `loop_measures`' shoelace and
/// perimeter, `proper_crossings`' incidence, `polygon_relation`'s
/// containment, the band arm's axial heights, and the final
/// `over_lever(2A, P)` mean width. The metering matches because the
/// azimuth arm is the radius and the radii agree within ε (the radius
/// gate). Orientation needs no absorbing — det +1 — though
/// `ScaledFace::build` normalizes to CCW regardless. Therefore
/// [`ChartOverlap::PositiveArea`] and [`ChartOverlap::Empty`] are
/// invariant under which description is carried onto which, which is
/// the claim. ∎  As with the planar lemma, the REFUSAL boundary is
/// not exactly invariant: the fold integer, the window fit and the
/// ray schedule are branch- and frame-dependent near ties, and a
/// margin within a few ulps of a band edge may classify differently —
/// the module's standing posture. The both-ways row on the fixture
/// corpus (`mate5_cyl_eps_rung.rs`) pins verdict-class agreement.
///
/// # Errors
///
/// [`ChartRegionError`] — the carrier-gate refusals and escalations,
/// the fold decline, and everything the shared pipeline
/// ([`overlap_of_uv`]) can refuse.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn cylinder_pair_overlap<T: geom_brep::ScalarLanes + Bounds>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
    premise: CarrierPremise,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    let (a, a_radius) = cyl_frame(body_a, face_a)?;
    let (b, b_radius) = cyl_frame(body_b, face_b)?;

    // --- Door 1's premise, CONSUMED (doc above).
    let gate_band = premise.band(band);

    // --- The carrier gates, at the pair's own extent (doc above). A
    //     rigid rotation by θ between the two descriptions, pinned at
    //     either frame's origin, displaces a trim point by at most
    //     sin θ times its distance from there: the lever is both faces'
    //     reach from both origins. The tilt gate acts on its Zero and
    //     reads it from above (each face's cover); the sense row acts on
    //     its sign and reads it from below (each face's boundary). The
    //     fold is over two pivots: from above, the larger of two upper
    //     bounds bounds the reach from either; from below it is a read of
    //     the axis cosine, which carries no point of its own, so either
    //     origin's reach is one it is consumed over.
    let read = |(body, face, pivot): (&Body<T>, FaceKey, geom_core::Point3<T>)| {
        let up = geom_brep::ExtentBall::of_cover_from(Some(&pair_cover(body, face, band)?), pivot)
            .lever();
        // cover-reader: two-sided — each face's boundary reach from either frame origin, read from below, levers the axis-sense cosine, which acts on either definite sign: on a line or circle edge the bound is the cover's own and exact, elsewhere the samples, so a looser cover could only lengthen an exact kind's arm and read a definite sign sooner
        let down = crate::cover::boundary_reach_below(body, face, pivot)
            .map_err(|_| ChartRegionError::Corrupt)?;
        Ok::<_, ChartRegionError>((up, down))
    };
    let (mut above, mut below) = read((body_a, face_a, a.origin()))?;
    for pair in [
        (body_a, face_a, b.origin()),
        (body_b, face_b, a.origin()),
        (body_b, face_b, b.origin()),
    ] {
        let (up, down) = read(pair)?;
        above = above.max(up);
        below = below.max(down);
    }
    // A gate over a SIGNED margin (the radius difference): either
    // definite sign is a genuine "definitely apart".
    let signed_gate = |name: &'static str, margin: Margin<T>| -> Result<(), ChartRegionError> {
        match decide(name, margin, gate_band) {
            Ok(Sign::Zero) => Ok(()),
            Ok(_) => Err(ChartRegionError::CarrierTilt),
            Err(diag) => Err(ChartRegionError::Escalated(diag)),
        }
    };
    // A gate over an UNSIGNED margin (a norm, or a max of norms from
    // zero): a magnitude, with no negative sign.
    let norm_gate = |name: &'static str, margin: Margin<T>| -> Result<(), ChartRegionError> {
        match decide_magnitude(name, margin, gate_band) {
            Ok(Magnitude::Zero) => Ok(()),
            Ok(Magnitude::Positive) => Err(ChartRegionError::CarrierTilt),
            Err(diag) => Err(ChartRegionError::Escalated(diag)),
        }
    };
    signed_gate("chart_region_cyl_radius", Margin::of(a_radius - b_radius))?;
    norm_gate(
        "chart_region_cyl_tilt",
        Margin::levered(a.axis().cross(b.axis()).norm(), above),
    )?;
    let perp_a = a.axis_line().distance(b.origin());
    let perp_b = b.axis_line().distance(a.origin());
    norm_gate("chart_region_cyl_offset", Margin::of(perp_a.max(perp_b)))?;

    // --- The transfer parameters (doc above). The sense margin is the
    //     axial-direction cosine levered at the faces' reach from below:
    //     metres of travel at the pair's own extent per unit axial step.
    //     With unit axes, (a·b)² + |a×b|² = 1, so the reach is at most
    //     √(ε² + ε_gate²) when this row and the tilt gate both decide
    //     Zero. A boundary point stands at least its radius from an
    //     origin on its axis, so that happens only for a pair smaller
    //     than the band.
    let sigma: T = decide_nonzero(
        "chart_region_cyl_axis_sense",
        Margin::levered(a.axis().dot(b.axis()), below),
        band,
    )
    .map_err(ChartRegionError::Escalated)?
    .unit();
    let w_a = a.v_ref();
    // atan2: turn — the angle between two directions, atan2(cross, dot)
    let delta = b.u_ref().dot(w_a).atan2(b.u_ref().dot(a.u_ref()));
    let c = a.height(b.origin());

    // --- Extraction (each face read in its OWN minted chart). ---
    let surface_a = face_surface(body_a, face_a)?.clone();
    let surface_b = face_surface(body_b, face_b)?.clone();
    let uv_a = extract_face_uv(body_a, face_a, &surface_a, ChartRead::Minted, band)?;
    let uv_b_own = extract_face_uv(body_b, face_b, &surface_b, ChartRead::Minted, band)?;
    let map = |p: &Point2<T>| Point2::new(delta + sigma * p.x, c + sigma * p.y);
    let uv_b = FaceUv {
        outer: uv_b_own.outer.iter().map(map).collect(),
        rings: uv_b_own
            .rings
            .iter()
            .map(|r| r.iter().map(map).collect())
            .collect(),
    };

    // --- The MEASURED discharge (doc above): the transfer's residual
    //     at every boundary vertex of both trims, in world metres —
    //     the quantity the arm claims is small, measured where the
    //     trims actually are, through A's own chart map. Face A's term
    //     is its identity transfer (its minted images against its own
    //     world points); face B's carries the full affine transfer.
    let phi_a = |q: &Point2<T>| -> geom_core::Point3<T> { surface_a.eval(q.x, q.y) };
    let mut residual = T::zero();
    for (body, face, uv) in [(body_a, face_a, &uv_a), (body_b, face_b, &uv_b)] {
        residual = residual.max(transfer_residual(body, face, uv, &phi_a)?);
    }
    norm_gate("chart_region_cyl_transfer", Margin::of(residual))?;

    // --- The full-wrap band fast path (doc above; asked BEFORE the
    //     fold, which cannot serve two misaligned full-period walls).
    if let (Some(band_a), Some(band_b)) = (
        wrap_band(&uv_a.outer, a_radius, band)?,
        wrap_band(&uv_b.outer, a_radius, band)?,
    ) {
        return band_overlap(&uv_a, &uv_b, band_a, band_b, a_radius, band);
    }

    // --- The fold: one whole period, pinned per pair as structure
    //     (doc above); a gap astride a half-period mark is answered on
    //     both branches and kept only where the two agree.
    let overlap_at = |shift: T| {
        let fold = |p: &Point2<T>| Point2::new(p.x + shift, p.y);
        let folded = FaceUv {
            outer: uv_b.outer.iter().map(fold).collect(),
            rings: uv_b
                .rings
                .iter()
                .map(|r| r.iter().map(fold).collect())
                .collect(),
        };
        // The shared pipeline, in A's chart (arms (r_a, 1); the seam
        // gate is the window-fit decline the doc names).
        overlap_of_uv(
            body_a, face_a, body_b, face_b, &surface_a, &uv_a, &folded, band,
        )
    };
    match period_fold_as(window_mid(&uv_a) - window_mid(&uv_b), a_radius, band)? {
        Fold::One(shift) => overlap_at(shift),
        Fold::Astride([lo, hi], decline) => {
            let (below, above) = (overlap_at(lo), overlap_at(hi));
            let agree = match (&below, &above) {
                (Ok(x), Ok(y)) => x == y,
                (Err(x), Err(y)) => core::mem::discriminant(x) == core::mem::discriminant(y),
                _ => false,
            };
            if agree { below } else { Err(decline) }
        }
    }
}

/// The fold [`period_fold_as`] decides.
enum Fold<T> {
    /// The one shift `k·τ`.
    One(T),
    /// The gap sits on or near a half-period mark: the shifts of the two
    /// branches astride it, and the refusal owed where the pair's answer
    /// on them differs.
    Astride([T; 2], ChartRegionError),
}

/// The fold for windows whose azimuth midpoints are `gap` apart, on a
/// cylinder of `radius`: the shift `k·τ`, with `k` decided by the
/// half-period marks ([`geom_brep::Period::decide`]) metered at the
/// radius, so it is a literal at every scalar. Where a mark misses, the
/// two branches astride it (`pcurves::branches_astride_as`), each a literal.
///
/// # Errors
///
/// [`ChartRegionError::PeriodFold`] on a mark whose astride branches
/// are not decided;
/// [`ChartRegionError::Escalated`] in band, likewise.
fn period_fold_as<T: Decide>(gap: T, radius: T, band: Band) -> Result<Fold<T>, ChartRegionError> {
    let name = "chart_region_period_fold";
    let meter = |g| Margin::metered(g, InfSpeed::new(radius));
    let period = geom_brep::Period::angle();
    let shift = |k: i32| period.times(k);
    match period.decide(name, gap, meter, band) {
        Ok(k) => Ok(Fold::One(shift(k))),
        Err(geom_brep::WalkStop { miss, .. }) => {
            let decline = match miss {
                geom_brep::BranchMiss::Undecided(diag) => ChartRegionError::Escalated(diag),
                _ => ChartRegionError::PeriodFold,
            };
            // chart-branch: mover — the fold between two faces' azimuth windows: no joint of a loop
            match crate::pcurves::branches_astride_as(name, gap, period, meter, band) {
                Ok([lo, hi]) => Ok(Fold::Astride([shift(lo), shift(hi)], decline)),
                Err(_) => Err(decline),
            }
        }
    }
}

/// The largest world-metre distance between a face's transferred chart
/// vertices, mapped back through the representative chart `phi_a`, and
/// the face's OWN arena boundary points — walked in the same fixed
/// order both sides use (outer then rings, cycle order, one entry per
/// half-edge), so the pairing is positional and exact.
///
/// INVARIANT (the pairing): [`loop_uv_polygon`] pushes each half-edge's
/// ENTRY vertex image and [`face_boundary_points`] pushes each
/// half-edge's START vertex point, over the same `loop_cycle` walk —
/// index i of the one is the chart image of index i of the other. A
/// length mismatch means the two walks diverged and is a kernel
/// invariant violation, not a geometric answer.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn transfer_residual<T: Decide + Bounds>(
    body: &Body<T>,
    face: FaceKey,
    uv: &FaceUv<T>,
    phi_a: &impl Fn(&Point2<T>) -> geom_core::Point3<T>,
) -> Result<T, ChartRegionError> {
    let points = face_boundary_points(body, face)?;
    let n_uv = uv.outer.len() + uv.rings.iter().map(Vec::len).sum::<usize>();
    if points.len() != n_uv {
        return Err(ChartRegionError::Corrupt);
    }
    let mut worst = T::zero();
    for (q, p) in uv
        .outer
        .iter()
        .chain(uv.rings.iter().flatten())
        .zip(points.iter())
    {
        worst = worst.max((phi_a(q) - *p).norm());
    }
    Ok(worst)
}

/// The azimuth midpoint of a face's chart window (all loops).
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn window_mid<T: Decide + Bounds>(uv: &FaceUv<T>) -> T {
    let mut lo: Option<T> = None;
    let mut hi: Option<T> = None;
    let mut visit = |poly: &Vec<Point2<T>>| {
        for p in poly {
            lo = Some(match lo {
                None => p.x,
                Some(m) => m.min(p.x),
            });
            hi = Some(match hi {
                None => p.x,
                Some(m) => m.max(p.x),
            });
        }
    };
    visit(&uv.outer);
    uv.rings.iter().for_each(&mut visit);
    match (lo, hi) {
        (Some(l), Some(h)) => geom::mid_param(l, h),
        // A `FaceUv` exists only past extraction, which refuses every
        // loop under three vertices — an empty window is a kernel
        // invariant violation (D2 row 4), and a poison return here
        // would misattribute it as a fold tie (`PeriodFold`).
        _ => unreachable!("a FaceUv survives extraction only with vertices"),
    }
}

/// Reads one outer polygon as a FULL-PERIOD axis-aligned rectangle:
/// `Some((v_lo, v_hi))` when the polygon is exactly four exact-point
/// vertices forming an axis-aligned rectangle in chart coordinates
/// (C6: structure read as structure) whose azimuth span is decidedly
/// one period (`chart_region_cyl_wrap`, a whole turn at the radius);
/// `None` otherwise — the general walk's ground.
///
/// # Errors
///
/// [`ChartRegionError::Escalated`] when the span sits in the sliver
/// band — a nearly-full wrap is neither a band nor a general window
/// and must not be silently classified as either.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a cylinder wrap read forward: spliced where it reads a span, superseded where the answer comes from the other way round"
)]
pub(crate) fn wrap_band<T: Decide + Bounds>(
    outer: &[Point2<T>],
    radius: T,
    band: Band,
) -> Result<Option<(T, T)>, ChartRegionError> {
    if outer.len() != 4 {
        return Ok(None);
    }
    // Exact-point reads (the `bit_equal_cyclic` closure's shape).
    let exact = |p: &Point2<T>| -> Option<(f64, f64)> {
        let (xl, xh, yl, yh) = (p.x.lo(), p.x.hi(), p.y.lo(), p.y.hi());
        (xl == xh && yl == yh && xl.is_finite() && yl.is_finite()).then_some((xl, yl))
    };
    let Some(pts) = outer.iter().map(exact).collect::<Option<Vec<_>>>() else {
        return Ok(None);
    };
    // Axis-aligned: every edge changes exactly one coordinate.
    for i in 0..4 {
        let (p, q) = (pts[i], pts[(i + 1) % 4]);
        let du = p.0 != q.0;
        let dv = p.1 != q.1;
        if du == dv {
            return Ok(None);
        }
    }
    // The extremes are chosen by the exact reads and then read from
    // `outer` itself, so the span and the band are the corners' own
    // values (their expressions at `Sym`), never their bits re-entered.
    let extreme = |key: fn(&(f64, f64)) -> f64, pick_hi: bool| -> usize {
        (1..4).fold(0, |best, i| {
            let (k, b) = (key(&pts[i]), key(&pts[best]));
            if (pick_hi && k > b) || (!pick_hi && k < b) {
                i
            } else {
                best
            }
        })
    };
    let (ul, uh) = (extreme(|p| p.0, false), extreme(|p| p.0, true));
    let (vl, vh) = (extreme(|p| p.1, false), extreme(|p| p.1, true));
    // The extremes are ordered by the exact reads, so the span runs
    // forward from the least to the greatest; it is decided so rather
    // than hulled again, which would wrap the corners' expressions in a
    // `min` and a `max`.
    // A span not forward (none, or one in the band near zero) is
    // certainly no whole turn, so it is no band, and an in-band reading's
    // escalation is superseded by that answer.
    let fwd = "chart_region_cyl_wrap_forward";
    let (span, recording) = geom_core::k_stats::detached(|| {
        Extent::forward(fwd, outer[ul].x, outer[uh].x, InfSpeed::new(radius), band)
    });
    let span = match span {
        Ok(span) => {
            geom_core::k_stats::splice(recording);
            span
        }
        Err(NotForward::Undecided(_)) => {
            geom_core::k_stats::splice_superseded(recording);
            return Ok(None);
        }
        Err(NotForward::Zero(_) | NotForward::Reversed(_)) => {
            geom_core::k_stats::splice(recording);
            return Ok(None);
        }
    };
    Ok(cyl_wrap_whole(span, radius, band)?.then(|| (outer[vl].y, outer[vh].y)))
}

/// The band arm's decision (doc at [`cylinder_pair_overlap`]): axial
/// interval overlap of two full-period bands, then the mean-width
/// area claim with the module's standard conservative ring deduction.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn band_overlap<T: Decide + Bounds>(
    uv_a: &FaceUv<T>,
    uv_b: &FaceUv<T>,
    (a_lo, a_hi): (T, T),
    (b_lo, b_hi): (T, T),
    radius: T,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    let h = a_hi.min(b_hi) - a_lo.max(b_lo);
    match decide("chart_region_cyl_band", Margin::of(h), band) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Negative) => return Ok(ChartOverlap::Empty),
        Ok(Sign::Zero) => return Err(ChartRegionError::TouchingBoundary),
        Err(diag) => return Err(ChartRegionError::Escalated(diag)),
    }
    // The overlap band, metred: width τ·r, height h (both faces are
    // full-period bands, so the quotient overlap IS the band — exact;
    // rings deduct conservatively as in `overlap_of_regions`, their
    // measures being isometry invariants of the metred chart).
    let circumference = T::tau() * radius;
    let two = T::one() + T::one();
    let mut net_2a = two * circumference * h;
    let mut tot_p = two * (circumference + h);
    for rings in [&uv_a.rings, &uv_b.rings] {
        for poly in rings.iter() {
            let scaled: Vec<Point2<T>> = poly
                .iter()
                .map(|p| Point2::new(p.x * radius, p.y))
                .collect();
            let (r2a, rp) = loop_measures(&scaled);
            net_2a = net_2a - r2a.abs();
            tot_p = tot_p + rp;
        }
    }
    let area_margin = Margin::over_lever(net_2a, tot_p);
    decide_positive("chart_region_cyl_band_area", area_margin, band)
        .map(|()| ChartOverlap::PositiveArea)
        .map_err(ChartRegionError::Escalated)
}

/// **The interior-witness rung** — `true` when the candidate schedule
/// exhibits a point strictly inside BOTH faces, run through the
/// census's own `contfp` on the shared carrier.
///
/// The rung exists because the world carrier alone does not close a
/// FLUSH seat: a shared trim edge is a collinear boundary overlap, the
/// region walk cannot build intersection pieces across one, and it
/// refuses [`ChartRegionError::TouchingBoundary`] honestly. A point
/// strictly interior to both trims proves the intersection contains a
/// disc of definitely-positive radius, which is the positive claim.
///
/// # The precondition, discharged rather than assumed
///
/// `contfp` requires `q` **already on the plane of `face`** — its
/// contract, and the defect that made `m9/census-xid` unusable, which
/// built `q` on A's plane and fed it to B without ever discharging it.
/// Here it is discharged twice over. `q` is built by A's own frame
/// identity `o + u·û + v·v̂`, so it is on A's carrier exactly; and
/// [`carrier_agreement`] has already decided that the two carriers
/// agree within ε everywhere the trims reach, so `q` is on B's carrier
/// within ε — which is the same standard every other on-plane caller
/// in the kernel meets.
///
/// # Why Door 1's verdict gates this rung and not the region walk
///
/// The region walk reads both trims INTO the carrier and measures
/// there; the carrier is a space to measure in, and
/// [`carrier_agreement`] is its whole warrant. This rung is different:
/// it converts a refusal into a proof by asserting a point lies ON
/// both planes, which holds only where Door 1 decided the carriers one.
/// A tightened premise says the carriers stand in band of each other,
/// and a point on one is then not on the other. So the rung runs only
/// where `premise` is the run's own band; on a tightened one it declines
/// and the region walk's typed refusal stands. Three-outcome honest, and the three are TYPED
/// ([`WitnessOutcome`]): a proof, a decline that leaves the carried
/// refusal standing, and a schedule that hit one of its two caps —
/// which is a fact about the work and gets a refusal per cap.
///
/// # The schedule, and why it is two stages
///
/// Every `contfp` verdict but `In` — a boundary coincidence, an
/// exterior point, an in-band containment, an exhausted ray schedule —
/// means THIS candidate proves nothing and the walk moves on; a
/// candidate's own verdict is a proof or its absence. A candidate is never
/// counted from one face alone: `contfp` reads each face's own rings,
/// so a point in a hole of either is `Out` of that face.
///
/// Because every candidate is CERTIFIED at the point of use, the
/// schedule that proposes them is a hint and nothing else. No certified
/// claim rests on how a candidate was chosen, which is what lets stage
/// 2 below compute in plain `f64` off the trims' nominal coordinates:
/// a bad hint costs a wasted `contfp` pair, never a wrong answer.
///
/// **Stage 1 — the trims' own landmarks** ([`candidate_points`]): each
/// outer trim's vertex centroid then its ear midpoints, face A's trim
/// then face B's, in cycle order. A FLUSH seat — the configuration this
/// rung exists for — certifies on the very first of these, and stage 2
/// is not built at all in that case.
///
/// **Stage 2 — the pair's own arrangement**
/// ([`decomposition_witness`]): the cell centres of the vertical
/// decomposition of both trims' boundaries. This is the completion: a
/// fixed handful of landmarks is not a search, and legal seats of one
/// class bifurcated on where those landmarks happened to fall (issue
/// 1435 — a ~7.5e-3 m² overlap, seven orders above ε, missed by all
/// fourteen stage-1 candidates on a non-convex trim while a
/// geometrically equivalent seat certified on its first).
///
/// # Why the candidates are not seeded from an exact clip
///
/// The obvious seeding — clip the two regions and take a point per
/// piece — is unavailable HERE, by this rung's own entry condition:
/// the rung runs only on a [`ChartRegionError::TouchingBoundary`] out
/// of [`overlap_of_regions`], and there are exactly THREE places that
/// answer can come from. The clip is unavailable at all three, though
/// not for one reason:
///
/// - [`proper_crossings`]' collinear-overlap refusal (the boundaries
///   share a span) and its Zero-span refusal (they meet AT a vertex):
///   the clip has been asked and has DECLINED. It cannot seed what it
///   just refused to compute.
/// - [`overlap_of_regions`]' `(None, _) | (_, None)` arm — the
///   defense-in-depth arm, reached at ZERO proper crossings when
///   neither polygon has a definite vertex verdict against the other.
///   Here the clip has not declined; it has no INPUT. The walk in
///   [`intersection_pieces`] is driven entirely by crossings and
///   refuses an empty set outright, so with none there is nothing to
///   walk and no piece to take a point from. Equally unavailable, by
///   absence rather than by refusal.
///
/// What stage 2 keeps of the idea is the clip's COMBINATORICS — the
/// vertex and edge-crossing abscissae — taken as an uncertified hint
/// and verified pointwise instead, which needs no crossing to be
/// certifiable and no piece to be built. Per-piece centroids would not
/// have sufficed even where the clip does run: a non-convex piece's
/// centroid need not lie in the piece.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
#[allow(clippy::too_many_arguments)] // the rung's whole state, no less
fn interior_witness<T: geom_brep::ScalarLanes + Bounds>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
    carrier: &Surface<T>,
    uv_a: &FaceUv<T>,
    uv_b: &FaceUv<T>,
    premise: CarrierPremise,
    band: Band,
) -> WitnessOutcome {
    if premise == CarrierPremise::InBand {
        return WitnessOutcome::Declined;
    }
    let Surface::Plane { frame } = *carrier else {
        return WitnessOutcome::Declined;
    };
    let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
    let v_ref = normal.cross(u_ref);
    let Ok((_, normal_b)) = plane_frame(body_b, face_b) else {
        return WitnessOutcome::Declined;
    };
    let inside = |body: &Body<T>, face: FaceKey, n, q| match crate::contain::contfp(
        body, face, n, q, band,
    ) {
        Ok(at) => at == crate::contain::FaceContainment::In,
        Err(crate::contain::ContainError::StaleFace(face)) => {
            crate::contain::driver_face_stale(face)
        }
        Err(_) => false,
    };
    let strictly_inside_both = |x: T, y: T| -> bool {
        let q = origin + u_ref * x + v_ref * y;
        inside(body_a, face_a, normal, q) && inside(body_b, face_b, normal_b, q)
    };
    // Stage 1: the trims' own landmarks. A flush seat lands on the
    // first candidate and stage 2 is never built.
    for poly in [&uv_a.outer, &uv_b.outer] {
        for c in candidate_points(poly) {
            if strictly_inside_both(c.x, c.y) {
                return WitnessOutcome::Certified;
            }
        }
    }
    // Stage 2: the pair's own arrangement.
    decomposition_witness(uv_a, uv_b, |x, y| {
        // from_computed: owed(a-place-read-inside-a-reading-held-at-t-needs-the-reading-on-the-value-channel) — interior_witness:
        //   a place read at T
        strictly_inside_both(T::from_computed(x), T::from_computed(y))
    })
}

/// **What the interior-witness rung answers** — a proof, a decline, or
/// the schedule stopping short.
///
/// INVARIANT: a decline is not an exhaustion. A decline says the
/// schedule ran and found nothing, which the caller spells as the
/// region walk's own [`ChartRegionError::TouchingBoundary`]; an
/// exhaustion says the schedule did not finish, which is a bound on
/// the work and not a statement about the geometry, and gets its own
/// refusal per cap ([`ChartRegionError::WitnessSegmentCapExceeded`],
/// [`ChartRegionError::WitnessCellCapExceeded`]). Collapsing the two
/// into one `bool` makes a fat, decidable overlap that hit a cap
/// indistinguishable from an overlap too thin to certify.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WitnessOutcome {
    /// A point was certified strictly interior to both trims: the
    /// intersection contains a disc of definitely-positive radius.
    Certified,
    /// The schedule ran to its end and certified nothing.
    Declined,
    /// [`WITNESS_SEGMENT_CAP`] refused the pair before the
    /// arrangement was built.
    SegmentCapExceeded {
        /// The pair's boundary-segment count.
        segments: usize,
    },
    /// [`WITNESS_CELL_CAP`] stopped the walk with cells left.
    CellCapExceeded {
        /// The pair's boundary-segment count.
        segments: usize,
        /// Cell centres probed before the walk stopped: the cap.
        cells: usize,
    },
}

/// The most boundary segments [`decomposition_witness`] will
/// decompose. A trim pair with more is refused before the arrangement
/// is built, rather than half-searched, because the decomposition is
/// quadratic in that count.
///
/// This and [`WITNESS_CELL_CAP`] are the honest half of "complete or
/// honest": within them the schedule is complete in the sense argued
/// at [`decomposition_witness`], and past either it stops and says
/// which. Each is public because its refusal is: a caller resolving
/// one reads the cap it ran into, and a fixture asserting it DERIVES
/// its over-cap value from here rather than restating a literal that
/// drifts the day the cap moves.
///
/// # What these limits cost, stated rather than implied
///
/// **Neither is out of reach, and the cell cap is reachable WITHIN
/// the segment cap.** A comb of 56 stacked horizontal runs against
/// one tilted crosser carries 118 boundary segments — comfortably
/// under this cap — and its arrangement has more than 4096 cells, so
/// "large enough never to bind" is not a claim these constants make.
/// What they are is a bound on the work, chosen so that the trim
/// pairs this rung is actually reached with (the seats in the suite
/// carry twelve segments) search exhaustively.
///
/// The row `r2p7_cell_cap_is_reachable_inside_the_segment_cap`
/// builds that pair, and the number it READS is the segment count:
/// the cell figure is structurally forced, because the walk stops
/// once it has probed [`WITNESS_CELL_CAP`] cells and meets another,
/// so every pair that reaches the cap reports exactly the cap. What
/// the row pins is that 118 segments suffice — and it is a TIGHT
/// witness, not a comfortable one: one tooth fewer walks its
/// arrangement to the end.
///
/// **An exhausted cap is its own refusal, one per cap.** This cap
/// answers [`ChartRegionError::WitnessSegmentCapExceeded`] with the
/// segment count and nothing else, because nothing was probed; the
/// cell cap answers [`ChartRegionError::WitnessCellCapExceeded`] with
/// the segment count and the probes made. Neither is the carried
/// [`ChartRegionError::TouchingBoundary`], which says the overlap is
/// undecidably thin and would be a statement about the geometry that
/// nothing measured. A fat, decidable overlap over this cap is the
/// case that separates them: it is refused with zero probes issued.
pub const WITNESS_SEGMENT_CAP: usize = 128;

/// The most cell centres [`decomposition_witness`] probes. Within
/// [`WITNESS_SEGMENT_CAP`] an arrangement can still have more cells
/// than the rung should pay for — each probe is a pair of
/// point-in-region reads — so the walk stops once it has probed this
/// many and meets another cell, and refuses
/// [`ChartRegionError::WitnessCellCapExceeded`]. It is reachable inside
/// the segment cap ([`WITNESS_SEGMENT_CAP`]'s doc has the witness).
pub const WITNESS_CELL_CAP: usize = 4096;

/// **The completion of the witness schedule**: the cell centres of the
/// two trims' vertical decomposition, in fixed order, each offered to
/// `probe` until one is certified.
///
/// # Why this is a complete schedule and not a bigger handful
///
/// Let `P` be the region the rung is asking about — face A's trim minus
/// its holes, intersected with face B's the same way — and let `X` be
/// the abscissae of every vertex of both boundaries together with every
/// boundary edge-pair crossing. Every vertex of `P` is one of those
/// points, so no vertex of `P` has an abscissa strictly inside a slab
/// `(x_i, x_i+1)` of consecutive members of `X`. Hence every boundary
/// edge that meets such a slab crosses it FULLY, and `P ∩ slab` is a
/// union of trapezoids each spanning the slab's whole width. The
/// slab's midline therefore meets each of them in a vertical segment of
/// positive height whose two ends are CONSECUTIVE members of the
/// midline's sorted crossing list — nothing may lie between them,
/// since anything that did would be a boundary crossing the trapezoid's
/// interior. So if `P` has interior at all, some cell centre this
/// function offers lies in it. That is the property a fixed handful of
/// landmarks does not have and cannot be given.
///
/// **The argument is exact-arithmetic; the arrangement is `f64`.** So
/// what is delivered is completeness UP TO `f64` ROUNDING OF THE
/// ARRANGEMENT: a meeting abscissa computed here can land an ulp off
/// the true one, and in the sub-ulp neighbourhood where that matters a
/// vertex of `P` can fall a hair inside a slab instead of on its
/// boundary, which is precisely the hypothesis the trapezoid step
/// needs. The failure is one-directional and that is why the rounding
/// is tolerated rather than removed: a slab whose interior holds a
/// vertex still yields cell centres, they are simply no longer
/// guaranteed to cover every component — so the rung can DECLINE where
/// an exact arrangement would have certified. It cannot certify
/// anything false, because no candidate is believed until `contfp`
/// certifies it on the scalar's own arithmetic.
///
/// # What the argument does NOT claim
///
/// - **Positive area is not positive MARGIN.** The centre is the
///   deepest point of its cell in the two decomposition directions, not
///   of `P`; a real but slivered overlap can put every cell centre
///   within ε of a boundary, where `contfp` answers in-band rather than
///   `In` and the rung declines. That decline is the honest one — the
///   overlap is not certifiable at this ε — and it is the same posture
///   [`overlap_of_regions`] takes on a thin region.
/// - **The hint is nominal.** Candidates are built from each
///   coordinate's bracket midpoint, so at an enclosure scalar the
///   decomposition describes the nominal trims rather than every member
///   of the enclosure. It cannot mislead: the certificate is `contfp`'s
///   and is taken on the scalar's own arithmetic.
/// - **The frame still rotates.** The decomposition is a function of
///   the unordered PAIR of trims — swapping the arguments permutes
///   nothing in `X` — but not of the pair alone: it is taken along the
///   chart's own x-axis, and a declared pair's chart is the FIRST
///   face's plane. Certified answers are frame-invariant
///   ([`world_carrier`]'s lemma); which candidate certifies them is
///   not, and never was.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn decomposition_witness<T: Decide + Bounds>(
    uv_a: &FaceUv<T>,
    uv_b: &FaceUv<T>,
    mut probe: impl FnMut(f64, f64) -> bool,
) -> WitnessOutcome {
    // Decline cause 1: a coordinate the arrangement cannot describe.
    // FAIL-CLOSED rather than edge-dropping — see `boundary_segments`.
    let Some(segments) = boundary_segments(uv_a, uv_b) else {
        return WitnessOutcome::Declined;
    };
    // Decline cause 2: no arrangement to build. One segment bounds no
    // cell, and the rung's own extraction refuses loops under three
    // vertices, so this is the empty-trim guard rather than a cap.
    if segments.len() < 2 {
        return WitnessOutcome::Declined;
    }
    // Cause 3 is the segment cap, and it is an EXHAUSTION rather
    // than a decline: the arrangement is never walked, so nothing was
    // looked at and no probe was issued.
    if segments.len() > WITNESS_SEGMENT_CAP {
        return WitnessOutcome::SegmentCapExceeded {
            segments: segments.len(),
        };
    }
    let mut spent = 0usize;
    let abscissae = event_abscissae(&segments);
    for slab in abscissae.windows(2) {
        let x = geom::mid_param(slab[0], slab[1]);
        // An adjacent-float slab has no interior to sample.
        if !(x > slab[0] && x < slab[1]) {
            continue;
        }
        let mut ys: Vec<f64> = segments.iter().filter_map(|s| s.at_abscissa(x)).collect();
        ys.sort_by(f64::total_cmp);
        for cell in ys.windows(2) {
            let y = geom::mid_param(cell[0], cell[1]);
            if !(y > cell[0] && y < cell[1]) {
                continue;
            }
            if spent == WITNESS_CELL_CAP {
                return WitnessOutcome::CellCapExceeded {
                    segments: segments.len(),
                    cells: spent,
                };
            }
            spent += 1;
            if probe(x, y) {
                return WitnessOutcome::Certified;
            }
        }
    }
    WitnessOutcome::Declined
}

/// One boundary segment of one trim, in nominal chart coordinates.
struct NominalSeg {
    p: [f64; 2],
    q: [f64; 2],
}

impl NominalSeg {
    /// Where this segment crosses the vertical line at `x`, when it
    /// crosses it strictly between the endpoints. A segment parallel to
    /// the line never does; nor does one whose endpoint sits on it,
    /// since every endpoint abscissa is a slab BOUNDARY and `x` is
    /// strictly interior to a slab.
    fn at_abscissa(&self, x: f64) -> Option<f64> {
        let run = self.q[0] - self.p[0];
        if run == 0.0 {
            return None;
        }
        let t = (x - self.p[0]) / run;
        if !(t > 0.0 && t < 1.0) {
            return None;
        }
        let y = self.p[1] + t * (self.q[1] - self.p[1]);
        y.is_finite().then_some(y)
    }

    /// The abscissa where this segment meets `other`, endpoints
    /// included — the remaining vertices of the intersection region.
    /// Parallel pairs (including collinear ones, whose shared span's
    /// ends are already endpoint abscissae) contribute nothing.
    ///
    /// # Two spellings of one determinant, on purpose
    ///
    /// `perp_dot(r, s)` and the two advance fractions below are the same
    /// quantities [`proper_crossings`] computes, and this is deliberately
    /// NOT a call into it. The difference is the whole hint/certificate
    /// split: there, every one of them is a DECIDED row
    /// (`chart_region_parallel`, `chart_region_cross_span`) carrying a
    /// named margin and a typed refusal, and the answer is a certificate;
    /// here they are bare `f64` with `== 0.0` and `0..=1` tests, and the
    /// answer is only a place to LOOK. Routing this through the certified
    /// rows would refuse exactly where the rung is reached (that refusal
    /// is its entry condition) and would put a decided row behind an
    /// answer nothing certifies. If either spelling changes, they are not
    /// required to agree: the certified one is the contract, this one is
    /// allowed to be wrong and is checked by `contfp` before anything
    /// rests on it.
    fn meeting_abscissa(&self, other: &Self) -> Option<f64> {
        let r = [self.q[0] - self.p[0], self.q[1] - self.p[1]];
        let s = [other.q[0] - other.p[0], other.q[1] - other.p[1]];
        let denom = r[0] * s[1] - r[1] * s[0];
        if denom == 0.0 || !denom.is_finite() {
            return None;
        }
        let d = [other.p[0] - self.p[0], other.p[1] - self.p[1]];
        let t = (d[0] * s[1] - d[1] * s[0]) / denom;
        let u = (d[0] * r[1] - d[1] * r[0]) / denom;
        if !(0.0..=1.0).contains(&t) || !(0.0..=1.0).contains(&u) {
            return None;
        }
        let x = self.p[0] + t * r[0];
        x.is_finite().then_some(x)
    }
}

/// Every boundary segment of both trims — outer then rings, face A then
/// face B, cycle order (fixed, D9). Holes are in: they bound the region
/// the rung is asking about exactly as the outers do, and a
/// decomposition that ignored them would propose cell centres inside a
/// hole (harmless, `contfp` reads rings and answers `Out`) and, worse,
/// merge two genuine cells across a hole's edge and propose neither.
///
/// `None` when any vertex's bracket has no finite midpoint. **That is
/// fail-closed on purpose**: skipping the offending edge and carrying on
/// would silently delete a boundary from the arrangement, which merges
/// two cells that the deleted edge separated and can therefore lose the
/// only witness — completeness broken with nothing said. Declining the
/// whole search says it instead, at the cost of a rescue this rung was
/// never going to make. (No committed seat reaches it: a chart
/// coordinate that is not finite means `extract_face_uv` handed back a
/// poisoned trim, and its own gates refuse first. It is guarded rather
/// than asserted unreachable because that argument is about a caller,
/// and this function should not need one.)
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn boundary_segments<T: Decide + Bounds>(
    uv_a: &FaceUv<T>,
    uv_b: &FaceUv<T>,
) -> Option<Vec<NominalSeg>> {
    let mut out = Vec::new();
    for uv in [uv_a, uv_b] {
        for poly in uv.polygons() {
            if poly.len() < 3 {
                continue;
            }
            let nominal = |p: &Point2<T>| {
                let c = [
                    geom::mid_param(p.x.lo(), p.x.hi()),
                    geom::mid_param(p.y.lo(), p.y.hi()),
                ];
                (c[0].is_finite() && c[1].is_finite()).then_some(c)
            };
            for i in 0..poly.len() {
                out.push(NominalSeg {
                    p: nominal(&poly[i])?,
                    q: nominal(&poly[(i + 1) % poly.len()])?,
                });
            }
        }
    }
    Some(out)
}

/// The decomposition's slab boundaries: every segment endpoint's
/// abscissa and every segment-pair meeting's, ascending and deduplicated
/// (`total_cmp`, so the order is total and fixed whatever the values).
fn event_abscissae(segments: &[NominalSeg]) -> Vec<f64> {
    let mut xs = Vec::with_capacity(2 * segments.len());
    for s in segments {
        xs.push(s.p[0]);
        xs.push(s.q[0]);
    }
    for i in 0..segments.len() {
        for j in (i + 1)..segments.len() {
            if let Some(x) = segments[i].meeting_abscissa(&segments[j]) {
                xs.push(x);
            }
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    xs
}

/// The witness schedule of one trim polygon (fixed order, D9): its
/// vertex centroid, then each ear midpoint in cycle order.
fn candidate_points<T: Decide>(poly: &[Point2<T>]) -> Vec<Point2<T>> {
    let n = poly.len();
    if n < 3 {
        return Vec::new();
    }
    let half = T::one() / (T::one() + T::one());
    let mut sum = Point2::new(T::zero(), T::zero());
    for p in poly {
        sum = Point2::new(sum.x + p.x, sum.y + p.y);
    }
    let count = T::integer(n);
    let mut out = vec![Point2::new(sum.x / count, sum.y / count)];
    for i in 0..n {
        let prev = poly[(i + n - 1) % n];
        let next = poly[(i + 1) % n];
        out.push(Point2::new(
            (prev.x + next.x) * half,
            (prev.y + next.y) * half,
        ));
    }
    out
}

/// **The chart two faces share** (module docs' chart-identity gate):
/// one surface key, or two descriptions that read bit-identical through
/// [`surface_bits_equal`], the bracketed exact comparator — one chart,
/// not two charts that decide one carrier. Anything weaker escalates
/// typed rather than certify overlap in an arbitrarily chosen chart.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn declared_chart<T: Decide + Bounds>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
) -> Result<Surface<T>, ChartRegionError> {
    let fa = body_a.face(face_a).ok_or(ChartRegionError::Corrupt)?;
    let fb = body_b.face(face_b).ok_or(ChartRegionError::Corrupt)?;
    let s_a = fa
        .surface()
        .map_err(|_| ChartRegionError::PendingFace { face: face_a })?;
    if std::ptr::eq(body_a, body_b) && fa.record().surface == fb.record().surface {
        return Ok(s_a.clone());
    }
    let s_b = fb
        .surface()
        .map_err(|_| ChartRegionError::PendingFace { face: face_b })?;
    if surface_bits_equal(s_a, s_b) {
        Ok(s_a.clone())
    } else {
        Err(ChartRegionError::ChartDivergence {
            detail: "two descriptions that do not read bit-identical — no one chart holds both",
        })
    }
}

/// Exact-bit equality of two scalars through their brackets: both
/// point brackets, equal, finite ([`bit_equal_cyclic`]'s read — the
/// C6 comparator, so NaN never equals and a non-point enclosure never
/// verifies; both are the conservative direction, a typed divergence).
// sole-bounds: selection — the bit-identical-region fast path: an exact-f64 structure read, which
// is locally constant by construction
fn exact_pair<T: Bounds>(a: T, b: T) -> bool {
    a.lo() == a.hi() && b.lo() == b.hi() && a.lo() == b.lo() && a.lo().is_finite()
}

/// Bit-identity of two surface DESCRIPTIONS, read structurally: the
/// analytic kinds through [`geom::Surface::paired_with`]'s one walk of
/// their data, every scalar through [`exact_pair`]. Spline payloads
/// verify only through pointer identity (one shared description
/// object) — an independent cross-body pair conservatively fails and
/// takes the typed divergence, which costs nothing the arm gate would
/// not refuse anyway. Different kinds are never identical.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
pub(crate) fn surface_bits_equal<T: Decide + Bounds>(a: &Surface<T>, b: &Surface<T>) -> bool {
    use geom::SurfacePairing as P;
    match a.paired_with(b) {
        P::KindsDiffer => false,
        P::Analytic(data) => data
            .pairs()
            .all(|(_, x, y)| x.scalars().zip(y.scalars()).all(|(p, q)| exact_pair(p, q))),
        P::Nurbs(x, y) => std::sync::Arc::ptr_eq(x, y),
        P::Approx(x, y) => std::sync::Arc::ptr_eq(x, y),
    }
}

/// A face's trim loops as chart-space polygons (unscaled chart
/// coordinates, cycle order, entry vertex per half-edge).
struct FaceUv<T: Decide> {
    outer: Vec<Point2<T>>,
    rings: Vec<Vec<Point2<T>>>,
}

impl<T: Decide> FaceUv<T> {
    /// The polygons, the outer first, in the face's loop order.
    fn polygons(&self) -> impl Iterator<Item = &Vec<Point2<T>>> {
        core::iter::once(&self.outer).chain(&self.rings)
    }
}

/// Exact-`f64`-structure read of a `T` scalar being EXACTLY zero: a
/// point bracket at `0.0` (the C6 pattern, `props.rs` precedent).
/// This is structure read as structure — a nearly-zero value is
/// simply `false` here, and the caller refuses typed; no scalar
/// zero-test on `T` ever runs.
// sole-bounds: selection — the C6 inventory gate's `is the trig channel exactly 0.0` read
fn exact_zero<T: Bounds>(x: T) -> bool {
    x.lo() == x.hi() && x.lo() == 0.0
}

/// The entry vertex of one boundary half-edge's chart image, gated on
/// the pcurve VARIANT (module docs: the planar trim inventory).
/// `Ok(point)` only when the image is a straight chart segment whose
/// endpoint this is; `Err(what)` names the violated inventory clause.
///
/// An image that lies on a coordinate line
/// ([`geom_brep::Pcurve::coordinate_line`]: an iso image, or a harmonic
/// one with a constant channel) is the straight segment between
/// its joints, and its entry is the joint the loop's lift reads there
/// (`joint`, [`crate::pcurves::Lift::joint_point`]: a corner's meet where
/// a row meets a column), or, for an image read outside a lift, its own
/// value where it enters. The joint replaces the image's own end: that
/// end may stand off the joint by more than a rounding, and nothing
/// here or in the lift bounds how far.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn pcurve_entry<T: Decide + Bounds>(
    pcurve: &geom_brep::Pcurve<T>,
    (t0, t1): (T, T),
    forward: bool,
    joint: Option<Point2<T>>,
) -> Result<Point2<T>, &'static str> {
    use geom_brep::Pcurve;
    let on_line = || Ok(joint.unwrap_or_else(|| pcurve.eval(if forward { t0 } else { t1 })));
    match pcurve {
        // Straight by variant: a row or a column of its chart.
        Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. } => on_line(),
        // A harmonic image on a coordinate line, as the lift reads it.
        Pcurve::Harmonic { .. } if pcurve.coordinate_line().is_some() => on_line(),
        // Straight iff each channel is (C6). An angle channel is, by
        // its kind: a phase and a winding's rate, with no trig terms.
        // A free channel is straight iff its trig coefficients are
        // exact-structural zeros: a plane chart's line edges land here;
        // a tilted-section sinusoid (`a`/`b` alive) refuses — including
        // a numerically-almost-zero channel, deliberately.
        Pcurve::Harmonic { u, v } => {
            let t = if forward { t0 } else { t1 };
            let at = |c: geom_brep::Channel<T>| match c {
                geom_brep::Channel::Angle { phase, winding } => {
                    Some(phase + geom_brep::angle_rate::<T>(winding) * t)
                }
                geom_brep::Channel::Free { c, a, b, l } => {
                    (exact_zero(a) && exact_zero(b)).then(|| c + l * t)
                }
                geom_brep::Channel::Along(_) => None,
            };
            match (at(*u), at(*v)) {
                (Some(x), Some(y)) => Ok(Point2::new(x, y)),
                _ => Err("Harmonic trig channels are not exact-structural zeros \
                          (the sinusoid / tilted-cut class)"),
            }
        }
        Pcurve::Fitted(_) => Err("Fitted chart image (rung-3 trace) is not a straight segment"),
        // The general curve-in-UV arm (U2): a NURBS chart image with
        // no straightness fact of any kind — the same refusal as the
        // fitted arm, and separate because the inventory names the
        // class it refuses.
        Pcurve::General(_) => Err("General curve-in-UV image is not a straight segment"),
        // A spiric's chart image is a genuine curve on both of the
        // charts it lives on — `p0 + pm·f(t) + pa·sin t` on the cap,
        // and the `atan2(f, d)` azimuth on the wall — so it is in no
        // clause of the straight-segment inventory. The planar trim
        // limb owes a curved-boundary polygon before a spiric-bounded
        // cap can enter it, which is the props/tessellation frontier,
        // not a missing arm here.
        Pcurve::Spiric { .. } => Err("Spiric image is not a straight segment"),
        // A focal section's image is a genuine chart curve (its azimuth
        // a Kepler anomaly) — the cone's and torus's twin of the
        // cylinder's tilted-cut sinusoid above.
        Pcurve::FocalSection(_) => Err("FocalSection image is not a straight segment"),
        Pcurve::Projected(_) => Err("Projected image is not a straight segment"),
    }
}

/// Walks one loop into its chart polygon: per half-edge, the stored
/// cache (minting charts, and only under [`ChartRead::Minted`]) or the
/// derive-on-demand affine image (plane charts), then the
/// variant-gated entry vertex.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn loop_uv_polygon<T: Decide + Bounds>(
    body: &Body<T>,
    face: FaceKey,
    lp: crate::CycleLoop<'_, T>,
    surface: &Surface<T>,
    read: ChartRead,
    band: Band,
) -> Result<Vec<Point2<T>>, ChartRegionError> {
    let lk = lp.key();
    let mut poly = Vec::new();
    let cycle = lp.cycle();
    // The minted rows as the loop's lift places them
    // ([`crate::Body::loop_lift`]); a loop with no lift reads as rowless
    // here, and each half refuses or derives below.
    let lifted = match read {
        ChartRead::Minted => crate::pcurves::lift_of_halves(body, &cycle),
        ChartRead::WorldCarrier => None,
    };
    for (i, he) in cycle.into_iter().enumerate() {
        let he_data = body.get_half_edge(he).ok_or(ChartRegionError::Corrupt)?;
        let edge = body.linked_edge(he_data.edge, crate::entity::EntityId::HalfEdge(he), "edge");
        let forward = crate::pcurves::is_plus(body, he);
        let refuse = |what| ChartRegionError::NonPlanarTrim {
            face,
            half_edge: he,
            what,
        };
        let row = lifted
            .as_ref()
            .and_then(|(lift, rows)| Some((lift, rows[i]?)));
        let entry = if let Some((cache, (lift, row))) = body.pcurve(he).zip(row) {
            let image = &lift.rows()[row].pcurve;
            pcurve_entry(image, cache.params(), forward, Some(lift.joint_point(row)))
                .map_err(refuse)?
        } else if matches!(surface, Surface::Plane { .. }) {
            // Derive-on-demand affine image (C4's standing plane
            // status). A plane chart has no branches, so the
            // no-loop-context caveat of `pcurve_of` is vacuous here.
            let Some(curve) = edge.certified() else {
                return Err(ChartRegionError::Corrupt);
            };
            let (t0, t1) = curve.params();
            let pcurve = geom_brep::chart_pcurve_over(curve.carrier(), t0, t1, surface, band)
                .map_err(|refusal| {
                    // An incidence refusal ends by its read (D3); any
                    // other is a carrier the affine chart has no image of.
                    match geom_brep::IncidenceRead::of(&refusal) {
                        Some(read) => ChartRegionError::TrimOffFace {
                            face,
                            half_edge: he,
                            read,
                        },
                        None => refuse("no closed-form chart image for this carrier kind"),
                    }
                })?;
            pcurve_entry(&pcurve, curve.params(), forward, None).map_err(refuse)?
        } else {
            return Err(ChartRegionError::MissingCache { half_edge: he });
        };
        poly.push(entry);
    }
    if poly.len() < 3 {
        return Err(ChartRegionError::ShortLoop {
            face,
            r#loop: lk,
            vertices: poly.len(),
        });
    }
    Ok(poly)
}

/// Extracts a face's outer + ring polygons (fixed order, D9).
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn extract_face_uv<T: Decide + Bounds>(
    body: &Body<T>,
    face: FaceKey,
    surface: &Surface<T>,
    read: ChartRead,
    band: Band,
) -> Result<FaceUv<T>, ChartRegionError> {
    let area = face_area(body, face)?;
    let outer = loop_uv_polygon(body, face, area.outer(), surface, read, band)?;
    let mut rings = Vec::new();
    for (_, ring) in area.rings() {
        rings.push(loop_uv_polygon(body, face, ring, surface, read, band)?);
    }
    Ok(FaceUv { outer, rings })
}

/// **Certified LOWER chart lever arms** (metres per chart unit) over
/// the `v`-window `[v_lo, v_hi]` the pair's own loops live in, or the
/// typed refusal.
///
/// # Why the arms must be inf-side here, and what that buys
///
/// The machinery below scales both faces' chart polygons by these
/// arms and reads a metre margin off the result. Scaling by a
/// **lower** bound makes the scaled polygon a certified metric
/// CONTRACTION of the model image: every chart displacement is at
/// least this long in metres, so the model region's area is at least
/// the scaled polygon's. Every error is therefore in the refusing
/// direction — for `PositiveArea` a shrunk region has a smaller mean
/// width and misses the band sooner, and for `Empty` a shrunk
/// separation is harder to call definite. A sup arm would invert
/// exactly that and certify a model-space sliver as definitely
/// positive, which is why the arms are [`InfSpeed`]s.
///
/// # The arms, per chart kind
///
/// `Plane` and `Cylinder` are EXACT constants, not bounds: a plane's
/// coordinates ARE metres, and a cylinder's azimuth levers by exactly
/// `r` at every latitude. Nothing about them is certified here and
/// nothing about them moves.
///
/// The rest are genuine bounds. Each arm that varies over the window is
/// gated by the `chart_region_arm_inf` row before it is used, so a
/// collapsed arm refuses `ArmUnbounded` and an in-band one escalates: the
/// sphere's and a spindle sheet's latitude arm, the cone's azimuth arm and
/// both spline arms. The arms the surface holds are taken as held, with
/// no gate: the sphere's polar arm `r` and a sheet's tube (each decided
/// positive where the surface was minted, [`geom::Radius`],
/// [`geom::SpindleSheet`]), a torus's two (its ring), and the cone's `v`
/// arm, exactly `1`:
///
/// - **Sphere** `(r·inf|cos v|, r)`. The chart is orthogonal, so the
///   per-axis infs ARE the metric bound. `cos` is even and decreasing
///   in `|v|`, so the window's inf is `cos` of its largest `|v|`; a
///   window reaching `π/2` reads a non-positive number and refuses,
///   which is the pole honestly having no azimuth extent. The polar
///   arm is exactly `r` at every latitude.
/// - **Torus** `(R − r, r)`. `|R + r·cos v| ≥ R − r` everywhere, so
///   this one needs no window at all, and both halves are the ring the
///   torus holds, decided positive past the band where it was minted
///   ([`geom::RingTorus`]), so no gate decides them again. The window
///   would sharpen it and is deliberately not used — a window-free
///   bound cannot be wrong about a branch.
/// - **Cone** `(v_inf·sin α, 1)` with `v_inf` the window's smallest
///   `|v|`, which is zero exactly when the window straddles the apex.
///   The cone's `v` is a length along the ruling, so its arm is 1.
/// - **Spline charts** take `geom_brep::chart_stretch_inf`'s
///   derivative-net reading and finish the assembly that door
///   documents and deliberately does not do: gate the two per-axis
///   infs definitely positive FIRST (which is what makes the
///   assembly's divisions well-conditioned), then discount both by
///   the skew factor `ρ` — the smallest singular value of the
///   Jacobian in the chart those infs normalize. `ρ` is exactly 1 on
///   an orthogonal chart of constant stretch, so the arms are the
///   per-axis infs verbatim there, ANISOTROPY INCLUDED; it collapses
///   to zero on a chart whose two derivative directions can align. A
///   zero-crossing net arrives with a zero per-axis inf and refuses
///   at the first gate, and a folded chart with healthy per-axis
///   infs refuses at the discount.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn certified_arms<T: Decide + Bounds>(
    surface: &Surface<T>,
    v_lo: T,
    v_hi: T,
    band: Band,
) -> Result<(InfSpeed<T>, InfSpeed<T>), ChartRegionError> {
    let gate = |arm: T, chart: &'static str| -> Result<T, ChartRegionError> {
        gate_arm_as(ARM_INF, arm, arm.lo(), band).map_err(|g| g.of_chart(chart))
    };
    let (arm_u, arm_v) = match *surface {
        // A plane chart's coordinates ARE metres (unit u_ref frame).
        Surface::Plane { .. } => (T::one(), T::one()),
        // Azimuth radians lever by exactly r everywhere; v is metres.
        Surface::Cylinder { radius, .. } => (radius.get(), T::one()),
        Surface::Sphere { radius, .. } => {
            let v_abs = v_lo.abs().max(v_hi.abs());
            // **`cos` is monotone only on `[0, π/2]`, and the window
            // is not required to live there.** `v` is shifted by whole
            // periods of `τ` by `shift_v_branch`, so a stored
            // branch can carry `|v| > π/2`, and past `π` the cosine
            // comes back POSITIVE — `cos 6.5 ≈ 0.977` — while the
            // window it describes has swept the pole and the true inf
            // is 0. Reading the bracket's top (C6 structure; the
            // enclosure's sup under the interval scalar) and refusing
            // outside the monotone range is the whole guard: within
            // it, `cos v_abs ≤ cos|v|` for every `v` in the window,
            // which is the claim the arm makes.
            if v_abs.hi() > core::f64::consts::FRAC_PI_2 || v_abs.hi().is_nan() {
                return Err(ChartRegionError::ArmUnbounded { chart: "sphere" });
            }
            (gate(radius.get() * v_abs.cos(), "sphere")?, radius.get())
        }
        // The ring's two halves, decided positive past the band where
        // the torus was minted ([`geom::RingTorus`]): no gate asks again.
        Surface::Torus { ring, .. } => (
            ring.major_radius() - ring.minor_radius(),
            ring.minor_radius(),
        ),
        // `R + r·cos v` at the window's largest `|v|`, as the sphere's
        // latitude arm, on the range `[0, π]` where `cos` is monotone;
        // a window reaching an apex reads zero there and the gate
        // refuses it. The polar arm is the tube, decided positive past
        // the band where the sheet was minted ([`geom::SpindleSheet`]).
        Surface::Spindle { sheet, .. } => {
            let (major_radius, minor_radius) = sheet.radii();
            let v_abs = v_lo.abs().max(v_hi.abs());
            if v_abs.hi() > core::f64::consts::PI || v_abs.hi().is_nan() {
                return Err(ChartRegionError::ArmUnbounded { chart: "spindle" });
            }
            (
                gate(major_radius + minor_radius * v_abs.cos(), "spindle")?,
                minor_radius,
            )
        }
        Surface::Cone { half_angle, .. } => {
            // Branch-free `min |v|` over the window, zero exactly when
            // the window straddles the apex.
            let v_inf = v_lo.max(T::zero() - v_hi).max(T::zero());
            (gate(v_inf * half_angle.sin(), "cone")?, T::one())
        }
        Surface::Nurbs(_) | Surface::Approx(_) => {
            let chart = if matches!(*surface, Surface::Nurbs(_)) {
                "NURBS"
            } else {
                "approximating surface"
            };
            return spline_chart_arms(surface, ARM_INF, |a: T| a.lo(), band)
                .map_err(|g| g.of_chart(chart));
        }
    };
    Ok((InfSpeed::new(arm_u), InfSpeed::new(arm_v)))
}

/// The row a chart's inf-side lever arm is gated on.
const ARM_INF: &str = "chart_region_arm_inf";

/// Why [`gate_arm_as`] gates no rate.
#[derive(Clone, Debug)]
pub(crate) enum ArmGate {
    /// The chart has no certified extent in that channel.
    Unbounded,
    /// The arm is in the band.
    Escalated(Indeterminate),
}

impl ArmGate {
    fn of_chart(self, chart: &'static str) -> ChartRegionError {
        match self {
            Self::Unbounded => ChartRegionError::ArmUnbounded { chart },
            Self::Escalated(diag) => ChartRegionError::Escalated(diag),
        }
    }
}

/// **The arm gate**: a lever arm is a metre RATE, gated as a length on
/// `name` (the collapsed-arm idiom). Definite-positive walks on; a zero
/// or negative arm is the chart having no certified extent in that
/// channel; an in-band arm escalates rather than guessing.
///
/// **Structure first (C6): an arm with no positive `floor` is not a
/// bound at all.** At `f64` the bracket is the value and this is
/// exactly the `Zero`/`Negative` arm. Under the interval scalar it is
/// the case that arm carries — a folded net's `min_dot/|c|` quotient
/// divides by a bracket straddling zero and comes back as the whole
/// admissible range, whose floor is 0 — and reading the floor keeps
/// that answer TYPED ([`ArmGate::Unbounded`], the chart honestly has
/// no bound) instead of laundering it into an escalation that reads as
/// "undecided measurement". Only the floor is ever leaned on
/// downstream, so this is the same question the row asks, asked first.
pub(crate) fn gate_arm_as<T: Decide>(
    name: &'static str,
    arm: T,
    floor: f64,
    band: Band,
) -> Result<T, ArmGate> {
    if floor <= 0.0 {
        return Err(ArmGate::Unbounded);
    }
    match decide(name, Margin::of(arm), band) {
        Ok(Sign::Positive) => Ok(arm),
        Ok(Sign::Zero | Sign::Negative) => Err(ArmGate::Unbounded),
        Err(diag) => Err(ArmGate::Escalated(diag)),
    }
}

/// **A spline chart's two inf-side lever arms, gated** ([`gate_arm_as`] on
/// `name`, each arm's floor read by `floor`): the per-axis infs of its
/// stretch reading ([`geom_brep::chart_stretch_inf`]) gated FIRST, since
/// they are the assembly's divisors and only a definitely-positive one
/// makes its divisions well-conditioned, then the skew-discounted arms
/// ([`skew_discounted_arms`]) gated again.
pub(crate) fn spline_chart_arms<T: Decide>(
    surface: &Surface<T>,
    name: &'static str,
    floor: impl Fn(T) -> f64,
    band: Band,
) -> Result<(InfSpeed<T>, InfSpeed<T>), ArmGate> {
    let inf = geom_brep::chart_stretch_inf(surface);
    let gate_as = |arm: T| gate_arm_as(name, arm, floor(arm), band);
    let (inf_u, inf_v) = (gate_as(inf.inf_u)?, gate_as(inf.inf_v)?);
    let (arm_u, arm_v) = skew_discounted_arms(&inf, inf_u, inf_v);
    Ok((
        InfSpeed::new(gate_as(arm_u)?),
        InfSpeed::new(gate_as(arm_v)?),
    ))
}

/// **A spline chart's two inf-side lever arms** from its stretch reading
/// ([`geom_brep::chart_stretch_inf`]) and its per-axis infs `inf_u`,
/// `inf_v`, gated definitely positive ([`spline_chart_arms`]): `(inf_u·ρ, inf_v·ρ)`,
/// for a displacement `(du, dv)` of the chart maps to at least
/// `√((inf_u·ρ·du)² + (inf_v·ρ·dv)²)` metres.
fn skew_discounted_arms<T: geom_core::Real>(
    inf: &geom_brep::ChartStretchInf<T>,
    inf_u: T,
    inf_v: T,
) -> (T, T) {
    // The skew discount `ρ` of `chart_stretch_inf`'s
    // assembly: the smallest singular value of the Jacobian
    // in the chart normalized by those infs, from a sup trace
    // and an inf determinant (the conservative corner, since
    // `λ_min` falls with the trace and rises with the
    // determinant). `ρ` is 1 on an orthogonal chart of
    // constant stretch, so the arms are then the per-axis
    // infs verbatim; it is 0 on a chart whose derivative
    // directions can align, which is the skew case the
    // per-axis pair alone cannot see.
    let trace_sup = (inf.sup_u / inf_u).powi(2) + (inf.sup_v / inf_v).powi(2);
    let det_inf = (inf.area_inf / (inf_u * inf_v)).powi(2);
    let root = (trace_sup.powi(2) - det_inf * T::from_f64(4.0))
        .max(T::zero())
        .sqrt();
    // `2D/(T + √(T²−4D))` — the cancellation-free spelling of
    // `(T − √(T²−4D))/2`.
    // The `min(1)` is a SAFETY cap, not a tightening: `T` and
    // `D` come from different points of the chart, so their
    // corner can nominally exceed the true `λ_min ≤ 1` and an
    // arm above its own per-axis inf would be unsound. It is
    // also what makes `arm ≤ inf_u` near-tautological, so no
    // test may use that inequality as evidence of anything —
    // `the_sup_reading_over_states_where_the_inf_reading_is_owed`
    // pins the arm's DERIVED VALUE for exactly this reason.
    let rho = (det_inf * T::from_f64(2.0) / (trace_sup + root))
        .sqrt()
        .min(T::one());
    (inf_u * rho, inf_v * rho)
}

/// [`certified_arms`]' two rates read back as numbers, for a test's
/// comparison.
#[cfg(test)]
fn arm_values<T: geom_core::Real, E>(
    arms: Result<(InfSpeed<T>, InfSpeed<T>), E>,
) -> Result<(T, T), E> {
    arms.map(|(u, v)| (u.get(), v.get()))
}

/// The `v` reach of a pair's extracted loops — the window the
/// window-dependent arms of [`certified_arms`] are read over. Every
/// vertex of both faces is inside it by construction, so an arm that
/// lower-bounds the stretch across it lower-bounds it everywhere
/// either region lives.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn v_window<T: Decide + Bounds>(a: &FaceUv<T>, b: &FaceUv<T>) -> Option<(T, T)> {
    let mut reach: Option<(T, T)> = None;
    for face in [a, b] {
        for poly in face.polygons() {
            for p in poly {
                reach = Some(match reach {
                    None => (p.y, p.y),
                    Some((lo, hi)) => (lo.min(p.y), hi.max(p.y)),
                });
            }
        }
    }
    reach
}

/// The seam-branch gate: on a periodic chart, EVERY extracted vertex
/// of both faces must fit one closed period-wide azimuth window
/// (span ≤ τ admits the exact full-wrap wall; a definite excess means
/// the loops sit on different pinned branches): the span's hull against
/// one turn at the azimuth arm, the turn rule ([`Period::turn`]).
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn seam_gate<T: Decide + Bounds>(
    surface: &Surface<T>,
    a: &FaceUv<T>,
    b: &FaceUv<T>,
    band: Band,
) -> Result<(), ChartRegionError> {
    let Surface::Cylinder { radius, .. } = *surface else {
        return Ok(()); // plane charts do not wrap; other kinds refused at the arm gate
    };
    let loops = [a, b].into_iter().flat_map(FaceUv::polygons);
    let Some(span) = Extent::hull(loops.flatten().map(|p| p.x)) else {
        return Err(ChartRegionError::Corrupt);
    };
    // Over a turn: no common branch. A whole turn (the exact full-wrap
    // wall pair) and a short one proceed.
    if seam_span_over(span, radius.get(), band)? {
        return Err(ChartRegionError::SeamBranch);
    }
    Ok(())
}

/// Whether a rectangle's azimuth span is a whole turn at `radius`
/// (`chart_region_cyl_wrap`, the turn rule).
pub(crate) fn cyl_wrap_whole<T: Decide>(
    span: Extent<T>,
    radius: T,
    band: Band,
) -> Result<bool, ChartRegionError> {
    let rows = TurnRows::exact("chart_region_cyl_wrap");
    Period::angle()
        .whole_turn(rows, span, Exact::new(radius), band)
        .map_err(|undecided| ChartRegionError::Escalated(undecided.diag))
}

/// Whether a face pair's azimuth hull is definitely over one turn at
/// `radius` (`chart_region_seam_span`, the turn rule).
pub(crate) fn seam_span_over<T: Decide>(
    span: Extent<T>,
    radius: T,
    band: Band,
) -> Result<bool, ChartRegionError> {
    let rows = TurnRows::exact("chart_region_seam_span");
    Period::angle()
        .not_over(rows, span, Exact::new(radius), band)
        .map(|not_over| !not_over)
        .map_err(|undecided| ChartRegionError::Escalated(undecided.diag))
}

/// Shoelace + perimeter of a chart polygon (evaluation lane): `2A`
/// signed about the first vertex (the `split_section_area`
/// conditioning trick), `P` the segment-length sum.
fn loop_measures<T: Decide>(poly: &[Point2<T>]) -> (T, T) {
    let o = poly[0];
    let mut twice_area = T::zero();
    let mut perimeter = T::zero();
    for i in 0..poly.len() {
        let p = poly[i] - o;
        let q = poly[(i + 1) % poly.len()] - o;
        twice_area = twice_area + p.perp_dot(q);
        perimeter = perimeter + (q - p).norm();
    }
    (twice_area, perimeter)
}

/// A face's region in METRED chart coordinates, outer loop normalized
/// CCW; rings kept as conservative `(|2A|, P)` deductions (module
/// docs: subtraction can only under-state the intersection area and
/// over-state its perimeter — escalation-safe, never
/// false-certifying).
struct ScaledFace<T: Decide> {
    outer: Vec<Point2<T>>,
    /// The outer polygon's `2A` (positive: CCW after normalization).
    outer_2a: T,
    /// The outer polygon's perimeter.
    outer_p: T,
    /// Per ring: (`|2A|`, `P`).
    rings: Vec<(T, T)>,
}

// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
impl<T: Decide + Bounds> ScaledFace<T> {
    fn build(
        body: &Body<T>,
        face: FaceKey,
        uv: &FaceUv<T>,
        arm_u: InfSpeed<T>,
        arm_v: InfSpeed<T>,
        band: Band,
    ) -> Result<Self, ChartRegionError> {
        let face_data = body.get_face(face).ok_or(ChartRegionError::Corrupt)?;
        let scale = |poly: &[Point2<T>]| -> Vec<Point2<T>> {
            poly.iter()
                .map(|p| Point2::new(arm_u.to_meters(p.x), arm_v.to_meters(p.y)))
                .collect()
        };
        // Orientation trilean per loop. Margin: `over_lever(2A, P)` is
        // the loop's signed mean width in metres (m²/m) — the sign IS
        // the winding; a Zero loop bounds no decidable region.
        let orient = |mut poly: Vec<Point2<T>>,
                      lk: LoopKey|
         -> Result<(Vec<Point2<T>>, T, T), ChartRegionError> {
            let (twice_area, perimeter) = loop_measures(&poly);
            match decide(
                "chart_region_orientation",
                Margin::over_lever(twice_area, perimeter),
                band,
            ) {
                Ok(Sign::Positive) => Ok((poly, twice_area, perimeter)),
                Ok(Sign::Negative) => {
                    poly.reverse();
                    Ok((poly, T::zero() - twice_area, perimeter))
                }
                Ok(Sign::Zero) => Err(ChartRegionError::DegenerateLoop { face, r#loop: lk }),
                Err(diag) => Err(ChartRegionError::Escalated(diag)),
            }
        };
        let (outer, outer_2a, outer_p) = orient(scale(&uv.outer), face_data.outer)?;
        let mut rings = Vec::with_capacity(uv.rings.len());
        for (poly, &rk) in uv.rings.iter().zip(&face_data.rings) {
            let (_, ring_2a, ring_p) = orient(scale(poly), rk)?;
            rings.push((ring_2a, ring_p));
        }
        Ok(Self {
            outer,
            outer_2a,
            outer_p,
            rings,
        })
    }
}

/// Exact-bit cyclic equality of two CCW chart polygons (C6: structure
/// read as structure). `true` only when every coordinate is a point
/// bracket and the vertex cycles match under some rotation — the
/// identical-region fast path (bit-identical trims are the common
/// product of rung-2 pairs; anything weaker falls through to the
/// numeric machinery and may honestly escalate as a touching
/// boundary).
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn bit_equal_cyclic<T: Decide + Bounds>(a: &[Point2<T>], b: &[Point2<T>]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let exact = |p: &Point2<T>| -> Option<(f64, f64)> {
        let (xl, xh, yl, yh) = (p.x.lo(), p.x.hi(), p.y.lo(), p.y.hi());
        (xl == xh && yl == yh && xl.is_finite() && yl.is_finite()).then_some((xl, yl))
    };
    let Some(ea) = a.iter().map(exact).collect::<Option<Vec<_>>>() else {
        return false;
    };
    let Some(eb) = b.iter().map(exact).collect::<Option<Vec<_>>>() else {
        return false;
    };
    let n = ea.len();
    (0..n).any(|shift| (0..n).all(|i| ea[i] == eb[(i + shift) % n]))
}

/// The trilean 2-D point-in-polygon verdict — [`crate::ray_walk`]'s
/// walk in chart space, with its own direction schedule and its own
/// K rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PolyContainment {
    In,
    Out,
    OnBoundary,
}

/// The fixed 2-D ray schedule. Sixteen constant directions — axes
/// plus oblique spread members.
///
/// The obliques are there because an axis-aligned ray grazes an
/// axis-aligned polygon, and an extruded cap is exactly that. Distinct
/// from the 3-D consumer's table by dimension, not by drift: there is no 2-D projection of
/// the space schedule that both stays exact and keeps the spread.
/// **The 3-D `point_in_loop_arm` row is derived away here,
/// deliberately**: that gate existed
/// because a 3-D schedule member projected into the loop's plane can
/// degenerate to a near-zero in-plane direction; a 2-D schedule
/// member IS in-plane by construction and its length is fixed nonzero
/// `f64` structure, so there is no quantity for an arm predicate to
/// decide — the re-derivation's honest conclusion is three rows, not
/// four.
const SCHEDULE_2D: [Vec2<f64>; 16] = [
    Vec2::new(1.0, 0.0),
    Vec2::new(0.0, 1.0),
    Vec2::new(0.5, 1.0),
    Vec2::new(1.0, 0.5),
    Vec2::new(-0.5, 1.0),
    Vec2::new(1.0, -0.5),
    Vec2::new(0.25, 1.0),
    Vec2::new(1.0, 0.25),
    Vec2::new(0.75, -1.0),
    Vec2::new(1.0, 0.75),
    Vec2::new(-1.0, 0.375),
    Vec2::new(0.375, 1.0),
    Vec2::new(0.9375, 0.3125),
    Vec2::new(0.3125, -0.9375),
    Vec2::new(-0.75, 1.0),
    Vec2::new(1.0, -0.75),
];

/// This consumer's K rows for the shared walk ([`crate::ray_walk`]),
/// and the greppable roster entry for all four (see
/// [`crate::ray_walk::ParityRows`]).
/// Chart-space margins are metered separately from the 3-D loop's —
/// the polygon is metred by the exact arms, but it is a different
/// population — so the names stay distinct even though the walk is one.
const ROWS: ParityRows = crate::rows::CHART_REGION;

/// Ray-parity containment of `q` in the (CCW, metred) `poly`.
///
/// The walk is [`crate::ray_walk`]'s, shared with the 3-D
/// `point_in_vertex_polygon`; what this function owns is the 2-D frame, which
/// needs no arm gate (see [`SCHEDULE_2D`]).
///
/// # Rows (margins re-derived for chart space; all metres because the
/// polygon is metred by the exact arms)
///
/// - `chart_region_segment`: a closed segment's own length — the
///   degeneracy gate. A *different question* from the row below, and
///   so a different name.
/// - `chart_region_boundary`: distance of `q` to a closed segment
///   (perpendicular at an interior foot, endpoint otherwise) — Zero ⇒
///   `OnBoundary`.
/// - `chart_region_side`: signed offset of a vertex from the ray line
///   (a metre coordinate along the ray's in-plane perpendicular) —
///   Zero ⇒ grazing ⇒ next ray.
/// - `chart_region_advance`: the crossing's advance along the ray,
///   `over_lever(x_i·y_j − x_j·y_i, y_j − y_i)` — a 2×2 determinant
///   (m²) over its straddle height (m); Zero would contradict the
///   boundary pre-pass ⇒ next ray.
///
/// The last two are facts about one ray: an in-band reading on either
/// sets the ray aside ([`ray_walk::walk`]).
fn point_in_polygon<T: Decide>(
    poly: &[Point2<T>],
    q: Point2<T>,
    band: Band,
) -> Result<PolyContainment, ChartRegionError> {
    let escalate = ChartRegionError::Escalated;

    if ray_walk::on_boundary(poly, q, &ROWS, band).map_err(escalate)? {
        return Ok(PolyContainment::OnBoundary);
    }
    let inside = ray_walk::walk(
        &SCHEDULE_2D,
        |r| {
            // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a constant (a table
            //   held as f64): a fixed ray direction of the schedule
            let d = r.map(T::from_f64).normalize();
            let side_axis = Vec2::new(T::zero() - d.y, d.x); // in-plane ⟂, unit
            RayFault::of(
                ray_walk::ray_verdict(poly, q, d, side_axis, &ROWS, band),
                escalate,
            )
        },
        || ChartRegionError::RayExhausted,
    )?;
    Ok(if inside {
        PolyContainment::In
    } else {
        PolyContainment::Out
    })
}

/// A proper (transverse, segment-interior) boundary crossing between
/// edge `ai` of polygon A and edge `bi` of polygon B.
struct Crossing<T: Decide> {
    ai: usize,
    bi: usize,
    /// Advance fraction along edge `ai` (dimensionless; ordering key).
    ta: T,
    /// Advance fraction along edge `bi`.
    tb: T,
    /// A's boundary ENTERS B's interior here (both polygons CCW:
    /// entering ⟺ `perp_dot(s, r) > 0` ⟺ the transversality
    /// determinant `perp_dot(r, s)` is Negative — read off the
    /// already-decided `chart_region_parallel` sign, no new decision).
    entering: bool,
    point: Point2<T>,
}

/// Each edge's length, `edge i` running from vertex `i` to `i + 1`:
/// [`ChartRegionError::EdgeScale`] where one is unbounded or flushed
/// to zero, because every crossing rung levers by these and an `∞`
/// lever divides a finite height to an exact Zero.
fn edge_lengths<T: Decide>(poly: &[Point2<T>]) -> Result<Vec<T>, ChartRegionError> {
    (0..poly.len())
        .map(|i| {
            let e = poly[(i + 1) % poly.len()] - poly[i];
            let len = e.norm();
            if !len.is_bounded() || is_underflowed_length(len, e.norm_witness()) {
                return Err(ChartRegionError::EdgeScale);
            }
            Ok(len)
        })
        .collect()
}

/// All proper crossings between two CCW metred polygons, every
/// decision through named rows (fixed pair order, D9).
///
/// # Rows
///
/// - Before any row: each edge's length is asked ([`edge_lengths`]),
///   refusing [`ChartRegionError::EdgeScale`] — not a decision, so no
///   row and no K sample. At the interval scalar only the overflow
///   half refuses; an underflowed enclosure escalates at the rungs.
/// - `chart_region_parallel`: the transversality determinant over the
///   SHORTER edge's length, `over_lever(perp_dot(r, s), min(|r|, |s|))`
///   — the perpendicular height the LONGER edge makes across the
///   other's line (m). Zero ⇒ the parallel lane below. The lever is
///   the shorter length because that is the union-max of the two
///   descriptions' candidate margins and therefore argument-order
///   symmetric; see the invariant comment at the row itself.
/// - `chart_region_cross_span`: each of the four advance clearances
///   `t·|r|`, `(1−t)·|r|`, `u·|s|`, `(1−u)·|s|` — the crossing
///   point's distance from a segment endpoint along its segment
///   (dimensionless fraction levered by the segment length). All four
///   definitely positive ⇒ a proper crossing; any definitely negative
///   ⇒ the lines cross off-segment (no crossing); an exact Zero is a
///   boundary-touch configuration ⇒ typed refusal.
/// - `chart_region_collinear_offset` (parallel lane): how far apart the
///   two lines are, as the MAX of the two perpendicular offsets —
///   `q`'s from `r`'s line and `p`'s from `s`'s (m), again the
///   union-max form. Definite ⇒ parallel disjoint lines, no crossing;
///   Zero ⇒ collinear, span check next.
/// - `chart_region_collinear_overlap` (collinear lane): the shared
///   span length along the common line (m, an interval-overlap
///   difference of metre projections). Positive ⇒ the boundaries
///   share a segment ⇒ typed touching refusal; Zero/Negative ⇒
///   disjoint spans, no crossing.
///
/// The division by the determinant in `t`/`u` is certified: the
/// parallel row's definite sign excludes zero from the enclosure.
///
/// # Argument-order symmetry (#1063)
///
/// Every row here answers the same for `(a, b)` and `(b, a)`:
///
/// - `chart_region_parallel` and `chart_region_collinear_offset` are
///   union-max forms, symmetric by construction (see their rows);
/// - `chart_region_cross_span` already was: swapping the arguments
///   maps `(t, |r|)` to `(u, |s|)` and back, so the four clearances
///   are the same MULTISET and the `Negative`/`Zero`/in-band reads
///   over them are unchanged;
/// - `chart_region_cross_order` already was too, and is the pattern
///   the parallel row should have followed from the start: it decides
///   BOTH sides' orders, each levered by its own edge, and requires
///   both — a conjunction over an unordered pair;
/// - `chart_region_collinear_overlap` measures the two segments'
///   shared span, which is the same interval intersection either way.
///   The two frames project it onto `r̂` and onto `ŝ`, so the lengths
///   differ by a factor `cos θ` in the residual angle — and that angle
///   is already bounded by the parallel row at `max(|r|, |s|)·sin θ ≤
///   ε`, so the discrepancy is at most `overlap·θ²/2 ≤ ε²/(2·max(|r|,
///   |s|))`. At the tightest ε the matrix runs that is below `1e-24 /
///   |r|`, which no configuration can carry across a band edge. Left
///   in that form deliberately: an exactly-symmetric projection would
///   be new machinery bought for a residue twelve orders under the
///   one it would protect.
///
/// What is NOT claimed, and is the module's standing posture: the ray
/// schedule in [`crate::ray_walk`] is fixed in CHART coordinates, so
/// which configurations refuse rather than decide still rotates with
/// the frame.
fn proper_crossings<T: Decide>(
    a: &[Point2<T>],
    b: &[Point2<T>],
    band: Band,
) -> Result<Vec<Crossing<T>>, ChartRegionError> {
    let escalate = ChartRegionError::Escalated;
    let a_lens = edge_lengths(a)?;
    let b_lens = edge_lengths(b)?;
    let mut out = Vec::new();
    for ai in 0..a.len() {
        let p = a[ai];
        let r = a[(ai + 1) % a.len()] - p;
        let r_len = a_lens[ai];
        for bi in 0..b.len() {
            let q = b[bi];
            let s = b[(bi + 1) % b.len()] - q;
            let s_len = b_lens[bi];
            let qp = q - p;
            let (line_a, line_b) = (
                geom_core::Line2 { origin: p, dir: r },
                geom_core::Line2 { origin: q, dir: s },
            );
            // ARGUMENT-ORDER INVARIANT (#1063 fix pass): both levers
            // here are UNION-MAX forms, so the margin is a `max` over a
            // multiset that swapping `(A, B)` for `(B, A)` only
            // permutes. `min(|r|, |s|)` under an `over_lever` IS that
            // max — `|denom|/min(|r|, |s|) = max(|denom|/|r|,
            // |denom|/|s|)` — and `min`/`max` are commutative, so the
            // margin is bit-identical in both orders. A one-sided
            // `|r|` lever is what made the SAME pair certify one way
            // and escalate the other.
            let lever = r_len.min(s_len);
            let meet = line_a
                .meet(&line_b, |denom| {
                    decide(
                        "chart_region_parallel",
                        Margin::over_lever(denom, lever),
                        band,
                    )
                })
                .map_err(escalate)?;
            let (t, u, d_sign) = match meet {
                geom_core::LineMeet::Cross { t, s: u, turn, .. } => (t, u, turn),
                geom_core::LineMeet::Parallel { .. } => {
                    // Parallel lane. Same discipline: the two candidate
                    // offsets are `q`'s distance from `r`'s line and `p`'s
                    // from `s`'s, and the row takes their max. Only the
                    // MAGNITUDE is read below (Zero versus anything
                    // definite), so a max of magnitudes says exactly what
                    // the row asks — "are these two lines definitely
                    // apart" — with neither description privileged.
                    //
                    // Dimensional argument, the `over_lever` door's own:
                    // `perp_dot(r, q − p) / |r|` is a determinant (m2) over
                    // the length that levers it, i.e. `q`'s perpendicular
                    // distance from `r`'s line, in metres. Both candidates
                    // are that same length, so their max is a length and
                    // `Margin::of` is its door (the `carrier_agreement`
                    // precedent).
                    let off_a = line_a.distance(q);
                    let off_b = line_b.distance(p);
                    match decide(
                        "chart_region_collinear_offset",
                        Margin::of(off_a.max(off_b)),
                        band,
                    )
                    .map_err(escalate)?
                    {
                        Sign::Zero => {
                            // Collinear: do the spans share length?
                            let rhat = r.normalize();
                            let s0 = qp.dot(rhat);
                            let s1 = (b[(bi + 1) % b.len()] - p).dot(rhat);
                            let (lo, hi) = (s0.min(s1), s0.max(s1));
                            let overlap = hi.min(r_len) - lo.max(T::zero());
                            match decide(
                                "chart_region_collinear_overlap",
                                Margin::of(overlap),
                                band,
                            )
                            .map_err(escalate)?
                            {
                                Sign::Positive => return Err(ChartRegionError::TouchingBoundary),
                                _ => continue,
                            }
                        }
                        _ => continue, // parallel, definitely offset lines
                    }
                }
            };
            // Transverse lane: the intersection fractions `t`, `u`.
            let one = T::one();
            let spans = [(t, r_len), (one - t, r_len), (u, s_len), (one - u, s_len)];
            // All four clearances are decided BEFORE any verdict: a
            // definite Negative anywhere means the line intersection
            // lies definitely off a segment — no crossing and no
            // touch, whatever the other spans read (a Zero there is
            // the OTHER segment's endpoint sitting on this one's
            // LINE, far away — the shared-height rectangle corner
            // configuration). Only with no Negative do the weaker
            // outcomes speak: an in-band span escalates (a genuine
            // near-endpoint crossing), an exact Zero is a true
            // boundary touch.
            let mut outcomes = [Sign::Positive; 4];
            let mut indeterminate = None;
            for (slot, (frac, len)) in outcomes.iter_mut().zip(spans) {
                match decide(
                    "chart_region_cross_span",
                    Margin::metered(frac, InfSpeed::new(len)),
                    band,
                ) {
                    Ok(sign) => *slot = sign,
                    Err(diag) => indeterminate = indeterminate.or(Some(diag)),
                }
            }
            if outcomes.contains(&Sign::Negative) {
                continue;
            }
            if let Some(diag) = indeterminate {
                return Err(ChartRegionError::Escalated(diag));
            }
            if outcomes.contains(&Sign::Zero) {
                return Err(ChartRegionError::TouchingBoundary);
            }
            {
                out.push(Crossing {
                    ai,
                    bi,
                    ta: t,
                    tb: u,
                    entering: d_sign == Sign::Negative,
                    point: p + r * t,
                });
            }
        }
    }
    Ok(out)
}

/// The intersection pieces of two CCW polygons with proper crossings:
/// the standard clip walk — follow A while inside B, switch at every
/// crossing, follow B while inside A — with every switch point a
/// definite crossing and every inconsistency a fail-loud `Corrupt`.
///
/// Ordering along each boundary is (edge index, advance fraction),
/// D9-fixed — and CERTIFIED, not assumed (union fix U2): edge indices
/// order exactly; within one edge, each adjacent pair of sorted
/// crossings passes the `chart_region_cross_order` row — their
/// advance-fraction difference levered by the edge's own length, the
/// metre separation of the two crossing points along the boundary.
/// A definite Positive certifies the walk order; an in-band or
/// non-positive separation escalates typed (two crossings the sort
/// cannot certifiably order — the `chart_region_cross_span` rows
/// meter clearance from segment ENDPOINTS and say nothing about
/// crossing-to-crossing separation, so this row exists). Behind the
/// certificate, the walk's enter/exit alternation, parity and
/// consumption checks remain the fail-loud backstop: an adjacent
/// mis-sort breaks alternation and lands in `Corrupt`.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn intersection_pieces<T: Decide + Bounds>(
    a: &[Point2<T>],
    b: &[Point2<T>],
    crossings: &[Crossing<T>],
    band: Band,
) -> Result<Vec<Vec<Point2<T>>>, ChartRegionError> {
    let m = crossings.len();
    if m == 0 || !m.is_multiple_of(2) {
        return Err(ChartRegionError::Corrupt); // parity: closed curves cross evenly
    }
    let sort_key = |edge: usize, frac: T| -> Result<(usize, f64), ChartRegionError> {
        let k = frac.lo();
        if k.is_finite() {
            Ok((edge, k))
        } else {
            Err(ChartRegionError::Corrupt)
        }
    };
    let order_on = |on_a: bool| -> Result<Vec<usize>, ChartRegionError> {
        let mut idx: Vec<usize> = (0..m).collect();
        let mut keys = Vec::with_capacity(m);
        for c in crossings {
            keys.push(if on_a {
                sort_key(c.ai, c.ta)?
            } else {
                sort_key(c.bi, c.tb)?
            });
        }
        idx.sort_by(|&i, &j| {
            keys[i]
                .partial_cmp(&keys[j])
                .unwrap_or(core::cmp::Ordering::Equal)
        });
        // Certify the sorted order (doc comment): same-edge neighbours
        // must be definitely separated along the boundary. The margin
        // is the advance-fraction difference (dimensionless) levered
        // by the edge's own length — the crossing points' metre
        // separation along that edge. An exact tie decides Zero and a
        // bracket-overlapping pair lands in-band: both escalate typed
        // (no silent assumption, no Corrupt masquerade — the geometry
        // is degenerate/unresolvable at this ε, not corrupt).
        let poly: &[Point2<T>] = if on_a { a } else { b };
        for w in idx.windows(2) {
            let (ei, fi) = if on_a {
                (crossings[w[0]].ai, crossings[w[0]].ta)
            } else {
                (crossings[w[0]].bi, crossings[w[0]].tb)
            };
            let (ej, fj) = if on_a {
                (crossings[w[1]].ai, crossings[w[1]].ta)
            } else {
                (crossings[w[1]].bi, crossings[w[1]].tb)
            };
            if ei != ej {
                continue; // distinct edges order exactly by index
            }
            let edge_len = (poly[(ei + 1) % poly.len()] - poly[ei]).norm();
            let sep = Margin::metered(fj - fi, InfSpeed::new(edge_len));
            decide_positive("chart_region_cross_order", sep, band)
                .map_err(ChartRegionError::Escalated)?;
        }
        Ok(idx)
    };
    let a_order = order_on(true)?;
    let b_order = order_on(false)?;
    // Position of each crossing within each order.
    let mut pos_a = vec![0usize; m];
    let mut pos_b = vec![0usize; m];
    for (p, &c) in a_order.iter().enumerate() {
        pos_a[c] = p;
    }
    for (p, &c) in b_order.iter().enumerate() {
        pos_b[c] = p;
    }

    // Walk helper: push the polygon vertices strictly between crossing
    // `cur` and its boundary successor `nxt` (cyclic; a wrap or an
    // edge change walks vertex starts up to and including `nxt`'s
    // edge's start vertex).
    let push_between = |piece: &mut Vec<Point2<T>>,
                        poly: &[Point2<T>],
                        cur_edge: usize,
                        nxt_edge: usize,
                        same_edge_forward: bool| {
        if same_edge_forward {
            return;
        }
        let n = poly.len();
        let mut e = cur_edge;
        loop {
            e = (e + 1) % n;
            piece.push(poly[e]);
            if e == nxt_edge {
                break;
            }
        }
    };

    let mut used = vec![false; m];
    let mut pieces = Vec::new();
    let budget = 4 * (m + a.len() + b.len());
    let mut steps = 0usize;
    for &seed in &a_order {
        if used[seed] || !crossings[seed].entering {
            continue;
        }
        let mut piece: Vec<Point2<T>> = Vec::new();
        let mut cur = seed;
        loop {
            steps += 1;
            if steps > budget {
                return Err(ChartRegionError::Corrupt);
            }
            // At an ENTERING crossing: follow A to the next crossing.
            if !crossings[cur].entering || used[cur] {
                return Err(ChartRegionError::Corrupt);
            }
            used[cur] = true;
            piece.push(crossings[cur].point);
            let nxt = a_order[(pos_a[cur] + 1) % m];
            let wrap = pos_a[cur] + 1 == m;
            push_between(
                &mut piece,
                a,
                crossings[cur].ai,
                crossings[nxt].ai,
                !wrap && crossings[nxt].ai == crossings[cur].ai,
            );
            // The successor must be an EXIT; follow B from it.
            if crossings[nxt].entering || used[nxt] {
                return Err(ChartRegionError::Corrupt);
            }
            used[nxt] = true;
            piece.push(crossings[nxt].point);
            let nxt2 = b_order[(pos_b[nxt] + 1) % m];
            let wrap_b = pos_b[nxt] + 1 == m;
            push_between(
                &mut piece,
                b,
                crossings[nxt].bi,
                crossings[nxt2].bi,
                !wrap_b && crossings[nxt2].bi == crossings[nxt].bi,
            );
            if nxt2 == seed {
                break; // the piece closed
            }
            cur = nxt2;
        }
        if piece.len() < 3 {
            return Err(ChartRegionError::Corrupt);
        }
        pieces.push(piece);
    }
    if used.iter().any(|u| !u) || pieces.is_empty() {
        return Err(ChartRegionError::Corrupt); // every crossing belongs to a piece
    }
    Ok(pieces)
}

/// The overlap verdict on two scaled faces (module docs). `same_face`
/// marks the degenerate self-query (one face against itself), whose
/// rings must not be double-subtracted.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn overlap_of_regions<T: Decide + Bounds>(
    a: &ScaledFace<T>,
    b: &ScaledFace<T>,
    same_face: bool,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    // Identical-region fast path (C6 structure): bit-identical outer
    // cycles — the common product of the structural rungs — need no
    // numeric boundary comparison (which would honestly escalate as a
    // touching boundary).
    let (pieces_2a, pieces_p) = if bit_equal_cyclic(&a.outer, &b.outer) {
        (a.outer_2a, a.outer_p)
    } else {
        let crossings = proper_crossings(&a.outer, &b.outer, band)?;
        if crossings.is_empty() {
            // No boundary crossings: the relation is uniform — decide
            // it by vertex probes (cycle order, skipping on-boundary
            // vertices; a polygon with NO definite vertex has a
            // boundary coincident with the other's ⇒ touching).
            // ARGUMENT-ORDER INVARIANT (#1063 fix pass): BOTH relations
            // are read before any verdict. Asking one and refusing on
            // its `None` before the other was ever consulted made the
            // refusal depend on which face the caller named first — the
            // same one-sided shape as the crossing rows' lever, in the
            // arm that decides `Empty`.
            let ab = polygon_relation(&a.outer, &b.outer, band)?;
            let ba = polygon_relation(&b.outer, &a.outer, band)?;
            match (ab, ba) {
                // Containment either way. Both arms hold only for
                // coincident regions, where the two measures agree, so
                // the precedence between them is not a choice.
                (Some(PolyContainment::In), _) => (a.outer_2a, a.outer_p), // A ⊆ B
                (_, Some(PolyContainment::In)) => (b.outer_2a, b.outer_p), // B ⊆ A
                // Definitely disjoint, said by both descriptions.
                (Some(_), Some(_)) => return Ok(ChartOverlap::Empty),
                // Defense-in-depth (union fix U3), stated as the
                // invariant it is: a polygon with no definite vertex
                // against the other, at ZERO proper crossings, cannot
                // occur without a `chart_region_cross_span` Zero having
                // refused first (three adversarial witness
                // constructions all hit TouchingBoundary at the
                // crossing rows). If the arm is ever reached, the pair
                // is a touching configuration — never Empty.
                (None, _) | (_, None) => return Err(ChartRegionError::TouchingBoundary),
            }
        } else {
            let pieces = intersection_pieces(&a.outer, &b.outer, &crossings, band)?;
            let mut sum_2a = T::zero();
            let mut sum_p = T::zero();
            for piece in &pieces {
                let (p2a, pp) = loop_measures(piece);
                sum_2a = sum_2a + p2a;
                sum_p = sum_p + pp;
            }
            (sum_2a, sum_p)
        }
    };

    // Ring deductions, conservative (module docs): true area ≥
    // pieces − Σ ring areas, true perimeter ≤ pieces + Σ ring
    // perimeters, so the margin below under-states the true mean
    // width — the safe direction for a positive claim; a hole big
    // enough to threaten the overlap drives the margin out of the
    // definite-positive range and the query escalates rather than
    // certifies.
    //
    // Stated as the deviation it is (PR deviation 5): on a
    // ring-bearing face this GLOBAL deduction narrows the letter of
    // C3's "exact in chart space" — the holes are never clipped
    // against the intersection, so the certified quantity is a LOWER
    // bound on the true mean width, exact only for ring-free faces.
    // The narrowing is one-directional by construction: 2A_true ≥
    // 2A_pieces − Σ 2A_ring and P_true ≤ P_pieces + Σ P_ring, so the
    // margin under-states — it can refuse a true overlap (escalate),
    // it can never certify a false one or answer a false Empty (Empty
    // is decided from outers alone, and holes only shrink).
    let mut net_2a = pieces_2a;
    let mut tot_p = pieces_p;
    let ring_sets: &[&Vec<(T, T)>] = if same_face {
        &[&a.rings]
    } else {
        &[&a.rings, &b.rings]
    };
    for rings in ring_sets {
        for &(r2a, rp) in rings.iter() {
            net_2a = net_2a - r2a;
            tot_p = tot_p + rp;
        }
    }

    // The area margin: `over_lever(2A, P)` — the intersection
    // region's MEAN WIDTH in metres. The dimensional argument has one
    // home, `Margin::over_lever`'s door: `2A/P` is the width of the
    // constant-width strip with this area and boundary length.
    // `net_2a` IS the shoelace sum, not half of it, so the divisor is
    // the FULL perimeter.
    //
    // `split_section_area` asks the same question in 3-D through the
    // same door, and that is where the sharing ends. The accumulator
    // could be shared ONE way — embedding these `Point2`s as
    // `(x, y, 0)` with `n̂ = ẑ` makes `a×b·n̂` reduce to `perp_dot`
    // bit for bit — but not the other, which would need the in-plane
    // basis the 3-D form exists to avoid. Past the accumulator
    // nothing lines up: conic excess there against the conservative
    // ring deduction here, `|2A|` there against a signed `net_2a`
    // here (a ring deduction may legitimately drive this one
    // negative), and one K row each.
    //
    // Positive certifies; a band-decided Zero or a definite Negative after
    // the conservative ring deduction cannot certify EITHER direction
    // (the region exists; only its hole-adjusted area is unresolved),
    // so the positive gate rejects it with the sign it decided.
    // The mean width of the METRED CHART region. On an exact-arm
    // chart (plane, cylinder) that is the model region's mean width;
    // on a bounded-arm chart it is a reading on the contraction, and
    // only the AREA positivity transfers unconditionally. See
    // [`ChartOverlap::PositiveArea`] — the claim is written to what
    // this margin establishes, not past it.
    let area_margin = Margin::over_lever(net_2a, tot_p);
    decide_positive("chart_region_area", area_margin, band)
        .map(|()| ChartOverlap::PositiveArea)
        .map_err(ChartRegionError::Escalated)
}

/// The uniform relation of polygon `of`'s region to polygon `to`'s,
/// valid only when their boundaries have no proper crossing: the
/// first definite vertex verdict in cycle order (D9), `None` when
/// every vertex sits on `to`'s boundary.
///
/// Every vertex off `to`'s boundary reads the one relation where the
/// boundaries do not cross, so a vertex read in band is kept by its
/// standing ([`ChartRegionError::refusal`]) and a later definite vertex
/// answers. That is a premise about the input, not a theorem of the
/// rule, so the ladder climbs under [`geom_core::ladder::Answering::First`] (a kept vertex
/// ahead stays live on the record), pending 6592's `Alike`
/// (`work/onecopy/side-at-infinity-aimed-rays-disagree.md`).
fn polygon_relation<T: Decide>(
    of: &[Point2<T>],
    to: &[Point2<T>],
    band: Band,
) -> Result<Option<PolyContainment>, ChartRegionError> {
    use geom_core::ladder::{Answering, Rung, climb};
    climb(Answering::First, of, |v| {
        match point_in_polygon(to, *v, band) {
            Ok(PolyContainment::OnBoundary) => Rung::Passes,
            Ok(verdict) => Rung::Answers(Ok(verdict)),
            Err(e) => Rung::refused(e, ChartRegionError::refusal, Err),
        }
    })
    .into_reading()
    .and_then(|answer| answer.transpose())
}

