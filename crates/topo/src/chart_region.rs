//! **Chart-region overlap** — the trim-region intersection predicate a
//! face–face record certifies through (CONTACT-DESIGN C3): two faces on
//! ONE chart, their trim loops read in `(u, v)`, the overlap answered
//! as *definitely-positive area* / *empty* / *typed refusal or
//! escalation* — never a guess (M9-2 PR-1; the census consumer is
//! PR-2's).
//!
//! # The certified lane is same-chart BY CONSTRUCTION
//!
//! "Overlap in the shared chart" presumes a shared chart. The lane
//! admits exactly the pairs whose chart identity is exact:
//!
//! - **one key**: the two faces carry the same `SurfaceKey` — one
//!   description, one chart, trivially;
//! - **one description**: the two surfaces read bit-identical through
//!   the bracketed exact comparator ([`surface_bits_equal`]) — the
//!   identical chart, whichever arena holds each. A point scalar can read
//!   this and an enclosure with width never can, so a declared pair of
//!   planes or of cylinders, which has an authority every scalar asks
//!   (below), is not read by it.
//!
//! **Declared pairs have exactly TWO further authorities**
//! ([`glued_pair_overlap`]):
//!
//! - the shared WORLD CARRIER of a PLANAR pair (ratified as U-R2 with
//!   its justification corrected 2026-08-27). That carrier is a CHOICE
//!   OF REPRESENTATIVE FRAME, not a frame-free object — a plane
//!   description carries `u_ref` too, and the arm reads both trims in
//!   face A's frame. What makes the choice honest is the
//!   **frame-invariance lemma** stated at [`world_carrier`], gated by
//!   the `ChartRegionRead::CarrierTilt` row ([`carrier_agreement`]) which
//!   meters the two descriptions' disagreement at the PAIR'S OWN
//!   EXTENT;
//! - the **certified everywhere-within-ε overlap enclosure of a
//!   CYLINDER pair** ([`cylinder_pair_overlap`], issue 943's residue —
//!   the sanctioned closing shape of CENSUS-REST-CLOSURE Q2). Here the
//!   two charts genuinely diverge as charts (`u_ref`, seam, axis
//!   station and direction), so the arm does not pretend they are one:
//!   it CARRIES one description's trim images across the exact affine
//!   relation between the charts — `(u, v) ↦ (δ + σ·u + kτ, c + σ·v)`
//!   — after its own carrier gates certify that the two descriptions
//!   agree within ε everywhere the pair's trims reach (bounded from
//!   the descriptions levered at the trims' reach from the origins, then
//!   MEASURED at the trims), and folds the angular coordinate by ONE
//!   whole number of periods decided per pair as structure
//!   ([`geom_brep::Period::decide`]), however many periods apart. A gap
//!   astride a half-period mark is answered on both branches and kept
//!   where they agree; the [`ChartRegionError::PeriodFold`] decline is
//!   two branches that disagree.
//!
//! For both arms the claim earned is *certified everywhere within ε*,
//! never *exact*: `decide`'s `Ok(Zero)` means `|m| ≤ zero`, not
//! bit-zero.
//!
//! Every other declared pair keeps the typed escalation
//! [`ChartRegionError::ChartDivergence`]. C2's caveat — two
//! descriptions of one locus may differ as charts (`u_ref`, seam) — is
//! REAL for the remaining curved kinds, where a certified transfer
//! between the charts has not been built, so the honest posture stays
//! a typed escalation naming the divergence, not a margined
//! pseudo-exact test in whichever chart we happened to pick. The
//! residue, restated per kind at the refusal site
//! ([`glued_pair_overlap`]'s kind gate), keeps the certified-ε
//! enclosure recorded as each kind's sanctioned closing shape.
//!
//! # The planar trim inventory, defined structurally (C6)
//!
//! The area test is *exact in chart space* on loops whose edges chart to
//! straight segments, or in a plane's chart to arcs of circles and
//! ellipses, and refuses typed outside that inventory —
//! the F5 census's envelope discipline moved to `(u, v)`. Membership is
//! read as STRUCTURE, never as a scalar zero-test on `T` (the
//! [`geom_brep::Pcurve::IsoLine`]-variant rationale is the binding
//! statement):
//!
//! - [`geom_brep::Pcurve::IsoLine`] — a straight segment by variant;
//! - [`geom_brep::Pcurve::IsoArc`] — its UV image is the straight
//!   segment `p0 → p0 + pd` by variant (only its *parameterization*
//!   is transcendental, and this module reads endpoints only);
//! - [`geom_brep::Pcurve::Harmonic`] whose trig channels (`pa`, `pb`)
//!   are **exact-`f64`-structural zeros** (the `props.rs`
//!   rectangle-trim precedent: a point bracket at exactly `0.0`) — a
//!   numerically-almost-zero channel REFUSES typed;
//! - planar faces' derive-on-demand affine images (their line edges
//!   chart to exactly this zero-trig `Harmonic` form);
//! - an edge of a planar face on a circle or an ellipse — an arc, by its
//!   carrier's kind. A plane's chart is an isometry, so the arc's image is
//!   the arc ([`geom_brep::outline::OutlineArc`]), and a face with arcs is
//!   read as one without them: an outline is its corners and the arcs
//!   between them ([`geom_brep::outline::Outline`]). Its area is closed
//!   form ([`geom_brep::outline::Outline::measures`]), where it meets
//!   another is [`geom_brep::curve_pair`]'s to say, and a point is placed
//!   against it by its crossings with a ray.
//!
//! Everything else — sinusoid `Harmonic`s in a curved chart (the **tilted
//! cylinder cut** corpus is the honest exclusion this module names),
//! `Fitted`, a planar face's spline edges — refuses
//! [`ChartRegionError::NonPlanarTrim`]. Two arcs whose meeting a reading
//! does not run to refuse [`ChartRegionError::ArcUnread`].
//! Loop points come from **pcurve endpoints gated on variant**, never
//! from a chord-polygon read that would silently accept a curved loop.
//!
//! # Area, metered honestly
//!
//! The intersection region's chart-space shoelace (IsoArc segments
//! exact) crosses to model space through the chart's lever arms, and
//! the resulting margin is `over_lever(2·A, P)` — the **mean width**
//! of the METRED CHART region.
//! On the exact-arm charts that is the model region's own mean
//! width; on a bounded-arm chart it is a reading on a contracted
//! copy, and the claim is written to the AREA positivity that
//! transfers unconditionally rather than past it — see
//! [`ChartOverlap::PositiveArea`], which carries the transfer factor.
//!
//! Those arms are **inf-side**, and that is the whole of what makes
//! the positive claim sound: scaling a chart polygon by a certified
//! LOWER stretch bound makes it a metric contraction of the model
//! image, so the model region's area is at least the scaled
//! polygon's and every error refuses rather than certifies.
//! `geom_brep::chart_stretch_sup`'s documented over-statement (`sup`
//! stretch bounds) is safe for escape-metering and UNSAFE here — an
//! over-stated arm inflates the margin and would certify a
//! model-space sliver as definitely positive. The arms are
//! [`InfSpeed`]s, so a sup cannot be handed in their place.
//!
//! Plane `(1, 1)` and cylinder `(r, 1)` arms are EXACT constants, not
//! bounds. Every other kind takes a certified inf — sphere and cone
//! over the pair's own `v`-window, torus window-free, spline charts
//! from `geom_brep::chart_stretch_inf`'s derivative-net reading with
//! this module's skew discount — and each is gated definitely
//! positive by the `ChartRegionRead::ArmInf` row before it is used.
//! A chart with no certified positive arm still refuses
//! [`ChartRegionError::ArmUnbounded`]: a sphere window reaching a
//! pole, a cone window straddling the apex, a degenerate ring torus,
//! a zero-crossing (folded) derivative net. See [`certified_arms`]
//! for each derivation.
//!
//! # Apart, touching, or sharing an area
//!
//! Three readings, and each says one thing ([`shared_area`]). The **outlines**
//! ([`geom_brep::outline_apart`]) are read first and alone say whether the two
//! regions are apart ([`ChartOverlap::Empty`]) or touch
//! ([`ChartRegionError::TouchingBoundary`]), a touch being measured across an
//! edge. The **walk** and the **witness** only ever certify an area
//! ([`ChartOverlap::PositiveArea`]): the walk by clipping, which it cannot do
//! along a shared run, and the witness by one point inside both. That neither
//! finds one is no claim that there is none.
//!
//! # Seam branches
//!
//! A periodic chart's loops are minted on a pinned branch, so two faces
//! may be drawn whole periods apart in a channel the chart closes in (an
//! azimuth, a torus's minor angle, a closed spline's knot domain). One face
//! is read against the copies of the other moved by the whole periods that
//! bring their hulls near ([`seam_gate`]): they share an area where one copy
//! does, and none only where every copy is apart. A face whose own loop is
//! over a period refuses [`ChartRegionError::SeamBranch`].
//!
//! A loop that itself runs round the surface (a rim of a wall with no
//! seam) closes on no branch: its image is an open chain, which bounds no
//! region of the chart, and it refuses [`ChartRegionError::LoopWinds`]
//! before any polygon of it is read.
//!
//! On a **closed surface** (a torus, a spline closed both ways, a sphere, a
//! spindle's sheet) a loop that closes in the chart parts the surface into
//! what its polygon bounds and the rest, and a face may be either: its
//! sense says which. A face that lies outside its outer loop's polygon is sound,
//! whether it is all the rest or ends at rings, and the pair refuses
//! [`ChartRegionError::RestOfSurface`].
//!
//! # Determinism and decision honesty (D9, Q1)
//!
//! Every schedule here is fixed: loop walks in cycle order (face A
//! then face B, outer then rings), edge pairs in loop order, the 2-D
//! ray schedule a fixed constant table, crossings ordered by
//! (edge index, advance). Every decision goes through a named
//! `decide` row with a `Margin` door (no `decide_flagged` site
//! exists in this module); each row's metering derivation lives at
//! its call site. Three-outcome honesty everywhere: a definite margin
//! walks on where its row passes that sign, and a band-decided zero
//! takes its stated branch. A row that cannot use a decided sign refuses
//! it through its gate (`decide_positive`, `decide_nonzero`), which names
//! that sign. The in-band residue escalates typed.

use geom::Surface;
use geom_brep::outline::{self, Outline, OutlineArc, OutlineEdge, Placed, Unplaced};
use geom_brep::outline_apart::{self, Interiors, Middle};
use geom_brep::ssi::ChartAxis;
use geom_brep::{ChartWindow, PolygonOrientation};
use geom_core::interval::certified_lo;
use geom_core::k_stats::{AttemptEnd, Ended, Magnitude, decide_magnitude, read_in_turn_after};
use geom_core::period::{Exact, Extent, NotForward, Period, TurnRows};
use geom_core::{
    Band, Bounds, CertifiedBounds, Decide, Indeterminate, InfSpeed, Margin, NonzeroSign, Point2,
    Point3, Real, Sign, SupSpeed, UnitVec3, Vec2, Vec3, is_underflowed_length,
};

use crate::body::Body;
use crate::entity::{FaceKey, HalfEdgeKey, LoopKey};
use crate::ray_walk::{self, ParityRows, RayFault};
use crate::stands::Strict;
use crate::touch_arc::Facing;
use crate::validate::{decide, decide_nonzero, decide_positive};

geom_core::decisions! {
    /// Where a chart point lies against a face's loops.
    pub enum ChartRegionRead {
        /// A point is on a polygon, asked of every edge together.
        OnBoundary,
        /// Whether a point off the polygon's boundary is inside it,
        /// whichever ray read it.
        PointRead,
        /// A chart segment has a length.
        Segment,
        /// The point is on a segment.
        Boundary,
        /// Which side of the ray a vertex is on.
        Side,
        /// A crossing is ahead along the ray.
        Advance,
        /// Two regions share area.
        Area,
        /// A corner of one region is at its partner's.
        Match,
        /// Two regions' shared area has a sign.
        Shared,
        /// A chart's speed has a positive lower bound.
        ArmInf,
        /// Two planes are one over the pair's extent.
        CarrierTilt,
        /// Two bands round one channel overlap across it.
        CylinderBand,
        /// That overlap has an area.
        CylinderBandArea,
        /// Two crossings on one side are in order.
        CrossOrder,
        /// Two cylinders' radii are one.
        CylinderRadius,
        /// Two cylinders' axes are parallel.
        CylinderTilt,
        /// Two cylinders' axes are one line.
        CylinderOffset,
        /// Which way one cylinder's axis runs along the other's.
        CylinderAxisSense,
        /// One chart carried to the other leaves the boundary in place.
        CylinderTransfer,
        /// Which whole turn is between two windows.
        PeriodFold,
        /// A band's span runs forward.
        CylinderWrapForward,
        /// A band's span is a whole turn.
        CylinderWrap,
        /// Two faces' azimuths are over one turn.
        SeamSpan,
        /// Two segments are parallel.
        Parallel,
        /// Two parallel segments are on one line.
        CollinearOffset,
        /// Two segments of one line share length.
        CollinearOverlap,
        /// A crossing is inside a segment.
        CrossSpan,
    }
}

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
    /// them. `ChartRegionRead::CylinderBandArea`
    /// ([`cylinder_pair_overlap`]) scales by the cylinder's EXACT
    /// arms `(r, 1)`, so its metred chart IS the model metric and its
    /// mean width is the model region's, full stop. The paragraphs
    /// below are about the general row.
    ///
    /// The decided margin (`ChartRegionRead::Area`) is the region's mean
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

/// **Which seam a [`ChartRegionError::SeamBranch`] face is over a period
/// of**: the channel of its chart that closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeamChannel {
    /// The angle about the surface's own axis.
    AboutAxis,
    /// The angle round a torus's tube.
    RoundTube,
    /// A spline's parameter, over its knot domain.
    Spline,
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
    /// A face's outer loop is over one period of a channel the chart
    /// closes in, so no one period of the chart draws it, or the copies of
    /// the other face that its hull meets are not counted ([`seam_gate`]).
    SeamBranch {
        /// The channel the face is over a period of.
        seam: SeamChannel,
    },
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
    /// the planar arm's `ChartRegionRead::CarrierTilt` (the carriers'
    /// separation at the trims' own vertices) and the cylinder arm's
    /// `ChartRegionRead::CylinderRadius` / `ChartRegionRead::CylinderTilt` /
    /// `ChartRegionRead::CylinderOffset` / `ChartRegionRead::CylinderTransfer` (the
    /// chart transfer's error, bounded from the descriptions and
    /// measured at the trims). Recourse is the geometry, not the
    /// declaration: a contact the size of a table is not certified by
    /// a disagreement a peg would absorb.
    CarrierTilt,
    /// The pair's boundaries touch and no reading certifies an area the
    /// two share: outlines proved apart that meet at a point or along a
    /// run, or outlines that meet where the walk cannot clip and no
    /// witness is found. On a cylinder, two bands that share a rim.
    TouchingBoundary,
    /// On an open surface, a face's stored sense disagrees with its boundary:
    /// its outer loop's chart polygon runs the other way round from the one the sense
    /// states, by more than a movement of its points by ε can turn over. A
    /// body tier 3's check 6 accepts holds no such face.
    SenseInverted {
        /// The face.
        face: FaceKey,
    },
    /// Which side of its outer loop a face on a closed surface is cannot be
    /// told: both sides are regions, and the loop's area in the chart does
    /// not show which way it runs. The face is a sliver, or all but that
    /// sliver. In band: a tighter ε may show it.
    DegenerateLoop {
        /// The face.
        face: FaceKey,
    },
    /// A face on a closed surface lies outside what its outer loop bounds in
    /// the chart: the loop runs against the face's sense, so its polygon is
    /// what the face leaves out. The face is the rest of the surface, or as
    /// much of it as its rings leave. A limit: no reading of a region without
    /// that polygon is built.
    RestOfSurface {
        /// The face.
        face: FaceKey,
    },
    /// A loop runs round the surface: its lift ends a whole period from
    /// where it starts ([`crate::pcurves::Lift::winding`]), so its chart
    /// image is an open chain and bounds no region of the chart. A rim of a
    /// wall with no seam is one. A limit: no reading of a region between
    /// such loops is built.
    LoopWinds {
        /// The face whose loop winds.
        face: FaceKey,
        /// The loop.
        r#loop: LoopKey,
    },
    /// A face's outer loop is one point, or a loop of it is not drawn
    /// yet: the face has no outline, so no region to read ([`crate::NoOutline`]).
    NoOutline(crate::NoOutline),
    /// A loop's chart image has fewer than three straight segments, so it
    /// is no polygon the area test reads. Mixed: a loop collapsed in its
    /// structure beside a sound one of two meridians that meet at a
    /// sphere's poles, where a side of the chart closes the image and no
    /// edge does, a reading not built. A loop that winds is
    /// [`Self::LoopWinds`], however few segments it has.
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
    /// A reading of an arc of a flat face's trim, against an edge of the
    /// other's or against a point, did not run to an answer, and no margin
    /// says how far it was ([`geom_brep::curve_pair::MeetUnread`]).
    ArcUnread(geom_brep::curve_pair::MeetUnread),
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
    /// at the interval scalar, [`Real::is_bounded`]), and under about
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

/// **By its standing ([`Self::refusal`]), but for the limits an enclosure
/// can reach where no member of the box does**, which a smaller box may
/// read past, so they end unsettled and not unread:
/// [`ChartRegionError::ArmUnbounded`] (the window's far end past a pole, or
/// an arm's floor at zero), [`ChartRegionError::EdgeScale`] (a length whose
/// enclosure is unbounded, or flushed to zero),
/// [`ChartRegionError::FaceUncovered`] (an unbounded carrier or edge reach)
/// and [`ChartRegionError::WitnessCellCapExceeded`] (the cells probed before
/// one certifies, each at the box).
///
/// The others claim every member and hold it. [`ChartRegionError::SeamBranch`],
/// [`ChartRegionError::CarrierTilt`] and a trim decided off its face are
/// signs decided over the box. [`ChartRegionError::ChartDivergence`]
/// and [`ChartRegionError::NonPlanarTrim`] ask kinds and exact points, and no
/// split of a box makes an enclosure with width a point. The rest read the
/// body's structure alone.
impl ray_walk::AttemptRefusal for ChartRegionError {
    fn ending(&self) -> geom_core::k_stats::AttemptEnd {
        match self {
            Self::ArmUnbounded { .. }
            | Self::EdgeScale
            | Self::FaceUncovered(_)
            | Self::WitnessCellCapExceeded { .. } => geom_core::k_stats::AttemptEnd::Unsettled,
            Self::Escalated(_)
            | Self::RayExhausted
            | Self::TouchingBoundary
            | Self::PeriodFold
            | Self::SenseInverted { .. }
            | Self::DegenerateLoop { .. }
            | Self::TrimOffFace { .. }
            | Self::ChartDivergence { .. }
            | Self::NonPlanarTrim { .. }
            | Self::SeamBranch { .. }
            | Self::LoopWinds { .. }
            | Self::RestOfSurface { .. }
            | Self::WitnessSegmentCapExceeded { .. }
            | Self::NoOutline(_)
            | Self::ArcUnread(_)
            | Self::MissingCache { .. }
            | Self::CarrierTilt
            | Self::PendingFace { .. }
            | Self::Corrupt
            | Self::ShortLoop { .. } => ray_walk::ending_of(self.refusal()),
        }
    }
}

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
    ///   [`Self::TouchingBoundary`] (no area certified at this ε),
    ///   [`Self::PeriodFold`] (a gap decided on a half-period mark, the
    ///   branches astride it disagreeing), [`Self::DegenerateLoop`] (a
    ///   turn within what a movement by ε can turn over) and [`Self::TrimOffFace`]
    ///   where its read is at a pose (a band-decided zero).
    /// - A limit (row 2: a reading not built, or a bound on the work):
    ///   [`Self::ChartDivergence`], [`Self::NonPlanarTrim`],
    ///   [`Self::ArmUnbounded`],
    ///   [`Self::SeamBranch`], [`Self::LoopWinds`],
    ///   [`Self::RestOfSurface`] and both witness caps.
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
    ///   structure beside a lune from pole to pole, a reading not built),
    ///   since a ladder must never read past what may be a fault.
    /// - By its cause: [`Self::FaceUncovered`]
    ///   ([`crate::cover::FaceUncovered::refusal`]) and [`Self::ArcUnread`]
    ///   ([`geom_brep::curve_pair::MeetUnread::refusal`]).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a refusal of the whole query.
    pub(crate) fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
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
            | Self::SeamBranch { .. }
            | Self::LoopWinds { .. }
            | Self::RestOfSurface { .. }
            | Self::WitnessSegmentCapExceeded { .. }
            | Self::WitnessCellCapExceeded { .. }
            | Self::EdgeScale => Ok(Refusal::Limit),
            Self::FaceUncovered(why) => why.refusal(),
            Self::ArcUnread(why) => why.refusal(),
            Self::NoOutline(_) => Ok(crate::live::LONE_LOOP_REFUSAL),
            Self::MissingCache { .. }
            | Self::CarrierTilt
            | Self::PendingFace { .. }
            | Self::SenseInverted { .. }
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
                 chart segments and on arcs in a plane's, and refuses typed beyond them. Re-mint the pcurve \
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
            Self::SeamBranch { .. } => write!(
                f,
                "chart-region: a face's loop spans more than one period-wide window \
                 of the chart, so no one period draws it. Re-seat its trims so the \
                 loop falls inside one period, or split the face at the seam and ask \
                 about each half"
            ),
            Self::RestOfSurface { face } => write!(
                f,
                "chart-region: face {face}, on a closed surface, lies outside what its \
                 outer loop bounds, which no reading of a region is built for yet"
            ),
            Self::LoopWinds { face, r#loop } => write!(
                f,
                "chart-region: loop {loop} of face {face} runs round the surface, so it \
                 bounds no region of the unrolled chart. {}",
                geom_core::NOT_YET_ENDING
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
            Self::DegenerateLoop { face } => write!(
                f,
                "chart-region: the outer loop of face {face} has no definite chart \
                 orientation (degenerate polygon at this ε), so which side of it is the \
                 face cannot be told on this closed surface. Repair the loop so its \
                 chart image encloses area — collapsed or collinear runs are the \
                 usual cause — or drop its rows for the finish to derive again"
            ),
            Self::SenseInverted { face } => write!(
                f,
                "chart-region: face {face} is inside-out: its stored orientation disagrees \
                 with its boundary{}",
                geom_brep::recourse::defect_after(
                    // reads-at: at_rest — a stored body is at rest at every run door
                    geom_brep::recourse::at_rest(at)
                )
            ),
            // A poisoned margin is reached by no declaration or move.
            Self::Escalated(diag) if diag.margin.is_invalid() => write!(
                f,
                "chart-region: {}",
                geom_brep::recourse::undecided_at(
                    diag,
                    OVERLAP_SUBJECT,
                    // reads-at: build — an invalid margin is the build's construction, ended at a
                    // build at every run door
                    geom_brep::recourse::at_build(at)
                        .map(|at| geom_brep::recourse::defect_ending(at).to_owned()),
                )
            ),
            Self::Escalated(diag) => write!(
                f,
                "chart-region: a decision about {OVERLAP_SUBJECT} is too close to call: {diag}"
            ),
            Self::RayExhausted => write!(f, "chart-region: {}", ray_walk::NoRaySettled),
            Self::ArcUnread(why) => write!(
                f,
                "chart-region: an arc of a flat face's boundary could not be read against \
                 the other face: {}",
                why.sentence()
            ),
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
                crate::pcurves::PENDING_SURFACE_RECOURSE
            ),
            Self::NoOutline(_) => write!(
                f,
                "chart-region: a face's outline is a single point or not drawn yet, so \
                 the face bounds no region to read{}",
                geom_brep::recourse::defect_after(
                    // reads-at: at_rest — a stored body is at rest at every run door
                    geom_brep::recourse::at_rest(at)
                )
            ),
            // No caller built a file's body, and at no door this is its payload.
            Self::Corrupt if at.is_none_or(|at| at.is_file()) => write!(
                f,
                "chart-region: the pair's topology cannot be walked, or its crossing walk \
                 contradicts itself{}",
                geom_brep::recourse::defect_after(at)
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
    /// [`shares_a_point_along`]: the interior witness from a place the
    /// caller read the two faces to meet at. Pinned the same way.
    shares_along: fn(&Body<T>, FaceKey, &Body<T>, FaceKey, Point3<T>, &[UnitVec3<T>], Band) -> bool,
    /// [`crate::census::spline_faces_apart`]: whether two faces, one or
    /// both on a spline, are shown apart in space. Pinned the same way.
    spline_apart: fn(&Body<T>, FaceKey, &Body<T>, FaceKey, Band) -> bool,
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
            shares_along: shares_a_point_along::<T>,
            spline_apart: crate::census::spline_faces_apart::<T>,
        }
    }

    /// Whether every door is the certified one ([`Self::certified`]).
    #[cfg(test)]
    pub(crate) fn is_certified(&self) -> bool {
        std::ptr::fn_addr_eq(
            self.chart_overlap,
            chart_region_overlap::<T> as fn(_, _, _, _, _) -> _,
        ) && std::ptr::fn_addr_eq(
            self.declared_overlap,
            glued_pair_overlap::<T> as fn(_, _, _, _, _, _) -> _,
        ) && std::ptr::fn_addr_eq(
            self.shares_along,
            shares_a_point_along::<T> as fn(_, _, _, _, _, _, _) -> _,
        ) && std::ptr::fn_addr_eq(
            self.spline_apart,
            crate::census::spline_faces_apart::<T> as fn(_, _, _, _, _) -> _,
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
///     fn shares_along(
///         self,
///         _a: &Body<f64>,
///         _fa: FaceKey,
///         _b: &Body<f64>,
///         _fb: FaceKey,
///         _from: geom_core::Point3<f64>,
///         _along: &[geom_core::UnitVec3<f64>],
///         _band: Band,
///     ) -> bool {
///         unimplemented!()
///     }
///     fn spline_apart(
///         self,
///         _a: &Body<f64>,
///         _fa: FaceKey,
///         _b: &Body<f64>,
///         _fb: FaceKey,
///         _band: Band,
///     ) -> bool {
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

    /// Whether some point along a ray out of `from` is certified inside both
    /// faces of a pair on one decided plane (`shares_a_point_along`).
    #[allow(clippy::too_many_arguments)] // the pair, the rays and the band
    fn shares_along(
        self,
        body_a: &Body<T>,
        face_a: FaceKey,
        body_b: &Body<T>,
        face_b: FaceKey,
        from: Point3<T>,
        along: &[UnitVec3<T>],
        band: Band,
    ) -> bool;

    /// Whether two faces, one or both on a spline, are shown apart in space
    /// (`census::spline_faces_apart`).
    fn spline_apart(
        self,
        body_a: &Body<T>,
        face_a: FaceKey,
        body_b: &Body<T>,
        face_b: FaceKey,
        band: Band,
    ) -> bool;
}

impl<T: geom_core::Certifies> RegionLaneOf<T> for RegionLane<T> {
    fn chart_overlap(
        self,
        body_a: &Body<T>,
        face_a: FaceKey,
        body_b: &Body<T>,
        face_b: FaceKey,
        band: Band,
    ) -> Result<ChartOverlap, ChartRegionError> {
        (self.chart_overlap)(body_a, face_a, body_b, face_b, band)
    }

    fn declared_overlap(
        self,
        body_a: &Body<T>,
        face_a: FaceKey,
        body_b: &Body<T>,
        face_b: FaceKey,
        premise: CarrierPremise,
        band: Band,
    ) -> Result<ChartOverlap, ChartRegionError> {
        (self.declared_overlap)(body_a, face_a, body_b, face_b, premise, band)
    }

    fn shares_along(
        self,
        body_a: &Body<T>,
        face_a: FaceKey,
        body_b: &Body<T>,
        face_b: FaceKey,
        from: Point3<T>,
        along: &[UnitVec3<T>],
        band: Band,
    ) -> bool {
        (self.shares_along)(body_a, face_a, body_b, face_b, from, along, band)
    }

    fn spline_apart(
        self,
        body_a: &Body<T>,
        face_a: FaceKey,
        body_b: &Body<T>,
        face_b: FaceKey,
        band: Band,
    ) -> bool {
        (self.spline_apart)(body_a, face_a, body_b, face_b, band)
    }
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

    fn shares_along(
        self,
        _body_a: &Body<T>,
        _face_a: FaceKey,
        _body_b: &Body<T>,
        _face_b: FaceKey,
        _from: Point3<T>,
        _along: &[UnitVec3<T>],
        _band: Band,
    ) -> bool {
        match self {}
    }

    fn spline_apart(
        self,
        _body_a: &Body<T>,
        _face_a: FaceKey,
        _body_b: &Body<T>,
        _face_b: FaceKey,
        _band: Band,
    ) -> bool {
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
#[cfg(test)]
mod wiring_rows {
    use super::{RegionLane, chart_region_overlap, glued_pair_overlap, shares_a_point_along};

    /// `Ok(())` when every field holds their door; otherwise the name of
    /// the first field that does not, so a red says which pointer moved.
    // bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
    fn holds_the_certified_region_doors<
        T: geom_core::Certifies + geom_core::CertifiedBounds + geom_brep::ScalarLanes,
    >() -> Result<(), &'static str> {
        let lane = RegionLane::<T>::certified();
        if !std::ptr::fn_addr_eq(
            lane.chart_overlap,
            chart_region_overlap::<T> as fn(_, _, _, _, _) -> _,
        ) {
            return Err("chart_overlap is not `chart_region_overlap`");
        }
        if !std::ptr::fn_addr_eq(
            lane.declared_overlap,
            glued_pair_overlap::<T> as fn(_, _, _, _, _, _) -> _,
        ) {
            return Err("declared_overlap is not `glued_pair_overlap`");
        }
        if !std::ptr::fn_addr_eq(
            lane.shares_along,
            shares_a_point_along::<T> as fn(_, _, _, _, _, _, _) -> _,
        ) {
            return Err("shares_along is not `shares_a_point_along`");
        }
        if !std::ptr::fn_addr_eq(
            lane.spline_apart,
            crate::census::spline_faces_apart::<T> as fn(_, _, _, _, _) -> _,
        ) {
            return Err("spline_apart is not `spline_faces_apart`");
        }
        Ok(())
    }

    #[test]
    fn f64_is_wired_to_the_certified_region_doors() {
        assert_eq!(
            holds_the_certified_region_doors::<f64>(),
            Ok(()),
            "`RegionLane::<f64>::certified()` holds something other than its doors"
        );
    }

    /// The symbolic tier holds the base scalar's doors: the same
    /// pointers, instantiated at `Sym<f64>`.
    #[test]
    fn sym_over_f64_is_wired_to_the_certified_region_doors() {
        assert_eq!(
            holds_the_certified_region_doors::<geom_core::Sym<f64>>(),
            Ok(()),
            "`RegionLane::<Sym<f64>>::certified()` holds something other than its doors"
        );
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_is_wired_to_the_certified_region_doors() {
        assert_eq!(
            holds_the_certified_region_doors::<geom_core::Probe>(),
            Ok(()),
            "`RegionLane::<Probe>::certified()` holds something other than its doors"
        );
    }

    #[test]
    fn interval_is_wired_to_the_certified_region_doors() {
        assert_eq!(
            holds_the_certified_region_doors::<geom_core::interval::Interval>(),
            Ok(()),
            "`RegionLane::<Interval>::certified()` holds something other than its doors"
        );
    }
}

/// **The predicate** (module docs): trilean-honest trim-region overlap
/// of two faces on one STRUCTURALLY-identified chart. Pass the same
/// `&Body` twice for the at-rest (one-body) site.
///
/// This is the exact door and it stays exact: a pair with no shared
/// `SurfaceKey` and no bit-identical description gets
/// [`ChartRegionError::ChartDivergence`] here however coincident its
/// geometry looks, since two charts of one locus are not one chart. A pair
/// whose chart authority is a VERIFIED DECLARATION is a different
/// question, asked at [`glued_pair_overlap`].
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
pub fn chart_region_overlap<T: geom_brep::ScalarLanes + CertifiedBounds>(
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
/// or a coincidence in band; and in either how the two faces face each
/// other on it, which Door 1 decides of a pair in band as well
/// ([`geom_brep::CarrierEqError::Undecided`]).
///
/// The facing orders the second face's outline in the first one's plane
/// ([`glued_pair_overlap`]). One stated the wrong way round refuses
/// [`ChartRegionError::SenseInverted`], whose words blame the second face,
/// though that face is sound. It is not read, and so a wrong one is not
/// seen, where the pair shares one surface key or lies on cylinders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarrierPremise {
    /// Door 1 decided the carriers one: the gates run on the run's own
    /// band.
    Decided(Facing),
    /// Door 1 read the carriers in band: the gates run on
    /// [`in_band_premise`]'s tighter band, and no interior witness is
    /// read.
    InBand(Facing),
}

impl CarrierPremise {
    /// The band the premise's gates decide against, over the run's
    /// `band`.
    #[must_use]
    pub fn band(self, band: Band) -> Band {
        match self {
            Self::Decided(_) => band,
            Self::InBand(_) => in_band_premise(band),
        }
    }

    /// How the two faces face each other on the carrier.
    #[must_use]
    pub fn facing(self) -> Facing {
        match self {
            Self::Decided(facing) | Self::InBand(facing) => facing,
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
/// - **one chart** — a shared key ([`one_key`]), so the trims are read in
///   it directly. Strictly stronger, so it is asked first. Two planes or
///   two cylinders under two keys go to the authorities below even where
///   their data are bit for bit one: only a point scalar can read that,
///   and a certificate asks the same questions at every scalar. The other
///   kinds have no further authority, so there bit-identical data is one
///   chart too ([`declared_chart`]).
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
///
/// # Scalars
///
/// [`chart_region_overlap`]'s bound, for its reason, and because the
/// interior-witness rung reads both trims at places it chooses:
///
/// ```
/// use geom_core::Band;
/// use topo::{Body, CarrierPremise, FaceKey, glued_pair_overlap};
/// fn admitted(b: &Body<f64>, f: FaceKey, premise: CarrierPremise, band: Band) {
///     let _ = glued_pair_overlap(b, f, b, f, premise, band);
/// }
/// ```
///
/// ```compile_fail,E0277
/// use geom_core::{Band, Dual64};
/// use topo::{Body, CarrierPremise, FaceKey, glued_pair_overlap};
/// fn evicted(b: &Body<Dual64>, f: FaceKey, premise: CarrierPremise, band: Band) {
///     let _ = glued_pair_overlap(b, f, b, f, premise, band);
/// }
/// ```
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
    // build intersection pieces across a shared run, and the outlines
    // leave a boundary in band of the other's (a NEAR-flush seat)
    // undecided; a point certified strictly interior to BOTH trims proves
    // the intersection contains a disc of definitely-positive radius,
    // which IS the positive claim. The rung reads whichever chart the pair
    // was read in, and is the last that can certify an area
    // ([`shared_area`]).
    let read = |carrier: &Surface<T>, uv_a: &FaceUv<T>, uv_b: &FaceUv<T>| {
        let witness = || {
            interior_witness(
                body_a, face_a, body_b, face_b, carrier, uv_a, uv_b, premise, band,
            )
        };
        overlap_of_uv(
            body_a,
            face_a,
            body_b,
            face_b,
            carrier,
            uv_a,
            uv_b,
            Some(&witness),
            band,
        )
    };
    let (s_a, s_b) = (face_surface(body_a, face_a)?, face_surface(body_b, face_b)?);
    let planes = Surface::are_planes([s_a, s_b]);
    let cylinders = matches!(
        (s_a, s_b),
        (Surface::Cylinder { .. }, Surface::Cylinder { .. })
    );
    // The kind gate. Two planes and two cylinders have an authority every
    // scalar asks, so one chart is one key there; every other pair's one
    // chart is its only authority, and none keeps the per-kind divergence
    // (the doc lists the residue each refused kind keeps).
    let one_chart = if planes || cylinders {
        one_key(body_a, face_a, body_b, face_b)?
    } else {
        declared_chart(body_a, face_a, body_b, face_b)?;
        true
    };
    if one_chart {
        let surface = s_a;
        let uv_a = extract_face_uv(body_a, face_a, surface, ChartRead::Minted, band)?;
        let uv_b = extract_face_uv(body_b, face_b, surface, ChartRead::Minted, band)?;
        return read(surface, &uv_a, &uv_b);
    }
    if cylinders {
        return cylinder_pair_overlap(body_a, face_a, body_b, face_b, premise, band);
    }
    let carrier = world_carrier(s_a);
    // The gate that makes the representative choice honest — and the
    // one that discharges `contfp`'s on-plane precondition below.
    carrier_agreement(body_a, face_a, body_b, face_b, band)?;
    let uv_a = extract_face_uv(body_a, face_a, carrier, ChartRead::WorldCarrier, band)?;
    let mut uv_b = extract_face_uv(body_b, face_b, carrier, ChartRead::WorldCarrier, band)?;
    // B's sense is stated against its own plane. Against A's it is A's own
    // where the two face the same way, and the opposite where they face
    // each other.
    uv_b.sense = match premise.facing() {
        Facing::Same => uv_a.sense,
        Facing::Opposite => uv_a.sense.reversed(),
    };
    read(carrier, &uv_a, &uv_b)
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
fn overlap_on<T: geom_brep::ScalarLanes + Bounds>(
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
    overlap_of_uv(
        body_a, face_a, body_b, face_b, surface, &uv_a, &uv_b, None, band,
    )
}

/// The pipeline below the loop extraction: arms, seam, machinery.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
#[allow(clippy::too_many_arguments)] // the pipeline's whole state, no less
fn overlap_of_uv<T: geom_brep::ScalarLanes + Bounds>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
    surface: &Surface<T>,
    uv_a: &FaceUv<T>,
    uv_b: &FaceUv<T>,
    witness: Option<&dyn Fn() -> WitnessOutcome>,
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
    let Some(window) = pair_window(uv_a, uv_b) else {
        unreachable!(
            "chart-region: both faces' UV loops are empty, but \
             `loop_uv_polygon` refuses `ShortLoop` below three \
             vertices on the outer loop and on every ring, so an \
             empty polygon cannot reach the arm stage"
        )
    };
    let drawn_arms = certified_arms(surface, window.v_min, window.v_max, band)?;

    // 4. Seam gate: the copies of B, moved by whole periods of the
    //    channels the chart closes in, that A is read against.
    let (sides, copies) = seam_gate(surface, uv_a, uv_b, band)?;

    // 5. Chart-space machinery on metred coordinates, for each copy over
    //    its own window with A.
    let same_face = core::ptr::eq(body_a, body_b) && face_a == face_b;
    let periods = wrapping_periods(surface, band);
    let read = |shift: [i32; 2]| {
        let moved;
        let (uv_b, window, arms) = if shift == [0, 0] {
            (uv_b, window, drawn_arms)
        } else {
            moved = uv_b.moved(&periods, shift);
            let Some(window) = pair_window(uv_a, &moved) else {
                unreachable!("chart-region: A's own vertices are in every copy's window")
            };
            let arms = certified_arms(surface, window.v_min, window.v_max, band)?;
            (&moved, window, arms)
        };
        let a = ScaledFace::build(face_a, uv_a, arms, sides, band)?;
        let b = ScaledFace::build(face_b, uv_b, arms, sides, band)?;
        // The witness reads the pair as drawn.
        let witness = witness.filter(|_| shift == [0, 0]);
        if a.ccw && b.ccw {
            let sup = geom_brep::chart_sup_arms_at(surface, &window);
            let walls = [uv_a, uv_b].map(|uv| walls_of(&periods, uv, arms, sup, band));
            if let Some(read) = as_bands(&periods, (uv_a, uv_b), walls, arms, band) {
                return read;
            }
            let slabs = [
                as_slab(&periods, uv_a, walls[0], uv_b),
                as_slab(&periods, uv_b, walls[1], uv_a),
            ];
            if slabs.iter().any(Option::is_some) {
                let wide_a = match &slabs[0] {
                    Some(uv) => Some(ScaledFace::build(face_a, uv, arms, sides, band)?),
                    None => None,
                };
                let wide_b = match &slabs[1] {
                    Some(uv) => Some(ScaledFace::build(face_b, uv, arms, sides, band)?),
                    None => None,
                };
                let wide = (wide_a.as_ref().unwrap_or(&a), wide_b.as_ref().unwrap_or(&b));
                return slab_or_drawn(wide, (&a, &b), same_face, witness, band);
            }
        }
        shared_area(&a, &b, same_face, witness, band)
    };
    across_copies(copies.into_iter().map(read))
}

/// **Where a face is a band round each closed channel** ([`wrap_band`]), its
/// span decided a whole period at `sup`, the copy's greatest arm over the
/// pair's window ([`whole_wall`]), and read forward at `inf`, its least.
///
/// Only a decided whole period is a band: a span the turn rule leaves
/// undecided is no band here, and its escalation is superseded by whatever
/// reads the pair as drawn, since nothing that reading reads rests on it.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: a face read as a band: spliced where it is decided a band or not, superseded where the turn rule leaves it undecided and the pair is read as drawn"
)]
fn walls_of<T: Decide>(
    periods: &[Option<(SeamChannel, Period<T>)>; 2],
    uv: &FaceUv<T>,
    inf: (InfSpeed<T>, InfSpeed<T>),
    sup: (SupSpeed<T>, SupSpeed<T>),
    band: Band,
) -> [Option<Wall<T>>; 2] {
    let arms = [(inf.0, sup.0), (inf.1, sup.1)];
    [0, 1].map(|channel| {
        let (_, period) = periods[channel]?;
        geom_core::k_stats::sealed(|| wrap_band(uv, channel, period, arms[channel], band))
            .splice_where(Result::is_ok)
            .ok()
            .flatten()
    })
}

/// **A pair read with each wall as its slab** ([`as_slab`]), `wide`, and
/// as drawn where that refuses: the first of the two that answers, and the
/// slab's refusal where neither does.
///
/// On one copy the two may answer differently, and each answer taken is
/// still sound for the pair ([`across_copies`]):
///
/// - The slab and the wall are one set over the copy's hull ([`as_slab`]),
///   so the slab's answer is true of the copy.
/// - An area as drawn is an overlap of the two faces' own drawings, so the
///   two share it on the surface.
/// - `Empty` as drawn is true of that copy alone, and the pair answers
///   `Empty` only where every copy does. A whole wall's drawing spans a
///   period, so a face that shares an area with it or touches it has a copy
///   whose hull meets the drawing there; [`copies_near`] lists that copy, and its reading as
///   drawn is not `Empty`.
///
/// The slab is read first, since it is the reading a face on the wall's
/// seam needs. As drawn, a pair may still answer where the slab leaves a
/// reading undecided: on a net at an enclosure, where the slab drawn longer
/// widens what the walk reads, or where the other face's rims lie on the
/// slab's. The reading whose answer is not taken is superseded, since
/// nothing the taken one reads rests on it.
// bounds: chart-region — M9-2 PR-1, carries the bound to the chart-region overlap predicate
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: a pair read as slabs and as drawn: the reading taken is spliced, the other superseded"
)]
fn slab_or_drawn<T: geom_brep::ScalarLanes + Bounds>(
    wide: (&ScaledFace<T>, &ScaledFace<T>),
    drawn: (&ScaledFace<T>, &ScaledFace<T>),
    same_face: bool,
    witness: Option<&dyn Fn() -> WitnessOutcome>,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    let slab = geom_core::k_stats::sealed(|| shared_area(wide.0, wide.1, same_face, witness, band));
    if slab.look().is_ok() {
        return slab.splice();
    }
    let as_drawn =
        geom_core::k_stats::sealed(|| shared_area(drawn.0, drawn.1, same_face, witness, band));
    if as_drawn.look().is_ok() {
        let _refused = slab.superseded();
        as_drawn.splice()
    } else {
        let _refused = as_drawn.superseded();
        slab.splice()
    }
}

/// **Two faces that each wrap a whole period of one channel, read as bands
/// round it** ([`band_overlap`]), as the cylinder arm reads two full-period
/// walls: `None` where no closed channel has both ([`walls_of`]).
///
/// A face whose outer is exactly a period wide in a channel has its two
/// sides along it on the one seam, which on the surface is no boundary at
/// all. Two such faces drawn over one period share those sides in the
/// chart, and the outlines would read a touch there ([`shared_area`]); read
/// as bands, neither has a side along the channel, and the pair is read
/// across it. Each copy of the pair ([`seam_gate`]) is read so, and in a
/// second channel that closes too the copies a period apart across it are
/// the copies' own. The reading is metred by `inf`, the copy's least arms
/// over the pair's window ([`certified_arms`]).
// bounds: chart-region — M9-2 PR-1, carries the bound to the chart-region overlap predicate
fn as_bands<T: Decide + Bounds>(
    periods: &[Option<(SeamChannel, Period<T>)>; 2],
    (a, b): (&FaceUv<T>, &FaceUv<T>),
    [walls_a, walls_b]: [[Option<Wall<T>>; 2]; 2],
    inf: (InfSpeed<T>, InfSpeed<T>),
    band: Band,
) -> Option<Result<ChartOverlap, ChartRegionError>> {
    (0..2).find_map(|channel| {
        let (_, period) = periods[channel]?;
        let (band_a, band_b) = (walls_a[channel]?, walls_b[channel]?);
        Some(band_overlap(
            a,
            b,
            band_a.sides,
            band_b.sides,
            channel,
            period,
            inf,
            band,
        ))
    })
}

/// **A wall read as the slab it is, against one copy of `other`**: where
/// `uv` is a band round a closed channel ([`walls_of`]), its rectangle drawn
/// along that channel from half a period short of `other`'s hull to half a
/// period past it, in each channel where it is one; `None` where it is a
/// band round none. Its sides across, its sense and its order are kept.
///
/// On the surface the wall is the slab between its sides across the
/// channel, less its rings, and its sides along it are no boundary. `other`
/// fits a period ([`seam_gate`]), so where the slab is drawn over its hull
/// the two share in the chart what they share on the surface. The slab's
/// sides along the channel stand half a period clear of `other`, so
/// wherever half a period at the window's least arm is over the band the
/// walk never reads the seam as a side; where it is not (a cone window
/// near its apex), the walk may read one and refuse. Its rings are read by
/// their areas alone ([`ScaledFace`]), wherever they are drawn, so they are
/// deducted as they were. The arms hold where its rectangle is drawn past
/// the pair's window: they are certified over every `u` and the window's
/// span of `v` ([`certified_arms`]), and a wall widened along `v` is a whole
/// period of it, which the window already holds.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn as_slab<T: Decide + Bounds>(
    periods: &[Option<(SeamChannel, Period<T>)>; 2],
    uv: &FaceUv<T>,
    walls: [Option<Wall<T>>; 2],
    other: &FaceUv<T>,
) -> Option<FaceUv<T>> {
    let row = uv.first_row?;
    if walls.iter().all(Option::is_none) {
        return None;
    }
    let hull = window_of(other.outer.corners().iter())?;
    // A band round a closed channel is no plane's, so its rectangle holds no
    // arc.
    let mut outer = uv.outer.corners().to_vec();
    for (channel, wall) in walls.into_iter().enumerate() {
        let (Some(wall), Some((_, period))) = (wall, periods[channel]) else {
            continue;
        };
        let (lo, hi) = match channel {
            0 => (hull.u_min, hull.u_max),
            _ => (hull.v_min, hull.v_max),
        };
        let (start, end) = (lo - period.half(), hi + period.half());
        let (first, last) = if wall.forward {
            (start, end)
        } else {
            (end, start)
        };
        // The corners as `wrap_band` names them: the first and the fourth
        // at the span's first end, the second and the third at its last.
        for k in 0..4 {
            let corner = &mut outer[(row + channel + k) % 4];
            let at = if k == 0 || k == 3 { first } else { last };
            match channel {
                0 => corner.x = at,
                _ => corner.y = at,
            }
        }
    }
    Some(FaceUv {
        outer: Outline::straight(outer),
        first_row: uv.first_row,
        rings: uv.rings.clone(),
        sense: uv.sense,
    })
}

/// **A pair's answer from its copies' answers** ([`seam_gate`]): an area
/// where one copy shares one, and [`ChartOverlap::Empty`] only where every
/// copy is apart. Otherwise a copy's refusal: the first that is not a
/// shared boundary, where there is one, since a copy that only touches A
/// says nothing of another that is undecided.
fn across_copies(
    reads: impl Iterator<Item = Result<ChartOverlap, ChartRegionError>>,
) -> Result<ChartOverlap, ChartRegionError> {
    let mut refusal: Option<ChartRegionError> = None;
    for read in reads {
        match read {
            Ok(ChartOverlap::PositiveArea) => return Ok(ChartOverlap::PositiveArea),
            Ok(ChartOverlap::Empty) => {}
            Err(why) => {
                let boundary =
                    |r: &ChartRegionError| matches!(r, ChartRegionError::TouchingBoundary);
                if refusal
                    .as_ref()
                    .is_none_or(|kept| boundary(kept) && !boundary(&why))
                {
                    refusal = Some(why);
                }
            }
        }
    }
    refusal.map_or(Ok(ChartOverlap::Empty), Err)
}

/// **The shared world carrier of a declared PLANAR pair** — face A's
/// plane description, taken as the pair's REPRESENTATIVE FRAME.
///
/// The function is the choice and nothing more: it is named so that the
/// lemma below, which every reader of the pair rests on, has one home.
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
/// [`Outline::measures`]' `|2A|` and perimeter, [`outline_crossings`]'
/// incidence, [`outline_relation`]'s containment, [`interior_witness`]'s
/// strict interiority, and the final `over_lever(2A, P)` mean width.
/// ORIENTATION is the one thing a reflection does not fix — and it is
/// exactly the field an opposed pair differs in — but it is absorbed
/// STRUCTURALLY rather than numerically: Door 1 decided how the two
/// faces face each other ([`CarrierPremise::facing`]), which with A's
/// sense says which way round B's loop runs in A's frame, and
/// `ScaledFace::build` turns each outer loop CCW by that before any of
/// that machinery runs. The metering is likewise unmoved, because a plane chart's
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
/// [`glued_pair_overlap`]'s kind gate hands it a planar pair alone. Two
/// independently authored curved descriptions of one locus differ in
/// `u_ref` and seam, no world embedding arbitrates that, and there is
/// no isometry lemma to be had: the chart map of a cylinder is not an
/// isometry of the parameter rectangle in the azimuth direction unless
/// the two radii agree exactly, and the seam makes containment itself
/// branch-dependent.
fn world_carrier<T: Decide>(plane_a: &Surface<T>) -> &Surface<T> {
    plane_a
}

/// **A face's surface, as this module refuses it**: [`Body::face`]'s
/// [`crate::live::FaceView::surface`], a stale face key (the caller's
/// argument) [`ChartRegionError::Corrupt`] and a pending surface
/// [`ChartRegionError::PendingFace`].
fn face_surface<T: Decide>(body: &Body<T>, face: FaceKey) -> Result<&Surface<T>, ChartRegionError> {
    let surface = body
        .face(face)
        .ok_or(ChartRegionError::Corrupt)?
        .surface()
        .map_err(|_| ChartRegionError::PendingFace { face })?;
    Ok(surface)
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
/// [`loop_uv_polygon`] images them: [`face_area`]'s cycles. A point ring
/// bounds no area and pairs with nothing.
fn face_boundary_points<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Vec<geom_core::Point3<T>>, ChartRegionError> {
    Ok(face_area(body, face)?
        .cycles()
        .flat_map(|(lp, _)| lp.cycle_loop().edges().into_iter().map(|m| m.point))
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

/// **`ChartRegionRead::CarrierTilt`** — the metered gate that turns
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
/// boundaries (`geom_brep::CarrierEqRead::PlaneReach` via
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
            let (lo, hi) = cover.range_along(o, n);
            worst = worst.max(lo.abs()).max(hi.abs());
        }
    }
    match decide_magnitude(ChartRegionRead::CarrierTilt, Margin::of(worst), band) {
        Ok(Magnitude::Zero) => Ok(()),
        Ok(Magnitude::Positive) => Err(ChartRegionError::CarrierTilt),
        Err(diag) => Err(ChartRegionError::Escalated(diag.erased())),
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
/// `ChartRegionRead::CylinderTransfer` row). The claim earned is *certified
/// everywhere within ε* (a small fixed multiple of the band, as
/// everywhere in this module), never *exact*.
///
/// # The carrier gates (the cylinder `carrier_agreement`)
///
/// Door 1's ladder read the same data as one displacement over a ball
/// enclosing both faces (`geom_brep::CarrierEqRead::CylReach` via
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
/// - `ChartRegionRead::CylinderRadius` — `r_a − r_b`, metres at unit arm (a
///   length is not re-levered; enters `E` at weight one).
/// - `ChartRegionRead::CylinderTilt` — `‖â_a × â_b‖` levered by the farthest
///   either face's cover ([`pair_cover`]) stands from either
///   description's own origin (a union-max over an order-symmetric
///   multiset — the `ChartRegionRead::CarrierTilt` construction). It acts
///   on its Zero, so the lever is read from above: it is at least
///   `‖p − o_b‖` for every trim point, which widens toward decline — the
///   conservative direction; the second-order remainder rides the
///   module's standing small-multiple posture.
/// - `ChartRegionRead::CylinderOffset` — the larger of the two perpendicular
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
/// # The measured discharge (`ChartRegionRead::CylinderTransfer`)
///
/// The parametric bound argues; this row MEASURES (the planar
/// `ChartRegionRead::CarrierTilt` structural read, transferred): for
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
/// ([`geom_brep::Period::decide`], `ChartRegionRead::PeriodFold`): sign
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
/// - a face whose own folded loop is over one period-wide window
///   ([`ChartRegionError::SeamBranch`] via [`seam_gate`]) even when
///   the quotient overlap is decidable; a pair that fits no one window
///   only together is read on the copies a period over;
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
/// - `ChartRegionRead::CylinderWrap` — a rectangle's azimuth span against one
///   turn at the radius, the turn rule ([`Period::turn`]); a whole turn
///   is a full wrap.
/// - `ChartRegionRead::CylinderBand` — the axial overlap of the two bands in
///   metres: `Positive` proceeds to the area claim, `Negative` is the
///   certified [`ChartOverlap::Empty`] (the stale-declaration arm),
///   `Zero` is a rim-sharing touch ([`ChartRegionError::TouchingBoundary`]).
/// - `ChartRegionRead::CylinderBandArea` — the overlap band's mean width
///   `over_lever(2·τ·r·h, 2(τ·r + h))` after the module's standard
///   conservative ring deduction (ring measures are isometry
///   invariants, so the transferred rings' measures are their minted
///   ones). Positive certifies; anything else escalates.
///
/// Detection is structural (C6): an outer loop of four edges whose images
/// lie alternately on rows and columns of the chart, by their kinds
/// ([`FaceUv::first_row`]) — anything else falls through to the general
/// walk, which reads two faces a whole period wide in any channel that
/// closes as bands the same way ([`as_bands`]), and one such face against
/// any other as its slab ([`as_slab`]). The transfer moves rows to rows and columns to columns, so a
/// transferred trim keeps its reading, at every scalar alike.
///
/// # Frame invariance (the lemma, cylinder form)
///
/// The metred transfer `ψ: (r·u, v) ↦ (r·u_A, v_A)` is — within the ε
/// the gates certify — a plane isometry with det +1 (above), and
/// everything computed downstream of the loop walk is a Euclidean
/// invariant of the metred chart: [`Outline::measures`]' area and
/// perimeter, [`outline_crossings`]' incidence, [`outline_relation`]'s
/// containment, the band arm's axial heights, and the final
/// `over_lever(2A, P)` mean width. The metering matches because the
/// azimuth arm is the radius and the radii agree within ε (the radius
/// gate). Orientation needs no absorbing — det +1 — so B's loop is
/// ordered by B's own sense, as in B's chart. Therefore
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
    let signed_gate = |name: ChartRegionRead, margin: Margin<T>| -> Result<(), ChartRegionError> {
        match decide(name, margin, gate_band) {
            Ok(Sign::Zero) => Ok(()),
            Ok(_) => Err(ChartRegionError::CarrierTilt),
            Err(diag) => Err(ChartRegionError::Escalated(diag.erased())),
        }
    };
    // A gate over an UNSIGNED margin (a norm, or a max of norms from
    // zero): a magnitude, with no negative sign.
    let norm_gate = |name: ChartRegionRead, margin: Margin<T>| -> Result<(), ChartRegionError> {
        match decide_magnitude(name, margin, gate_band) {
            Ok(Magnitude::Zero) => Ok(()),
            Ok(Magnitude::Positive) => Err(ChartRegionError::CarrierTilt),
            Err(diag) => Err(ChartRegionError::Escalated(diag.erased())),
        }
    };
    signed_gate(
        ChartRegionRead::CylinderRadius,
        Margin::of(a_radius - b_radius),
    )?;
    norm_gate(
        ChartRegionRead::CylinderTilt,
        Margin::levered(a.axis().cross(b.axis()).norm(), above),
    )?;
    let perp_a = a.axis_line().distance(b.origin());
    let perp_b = b.axis_line().distance(a.origin());
    norm_gate(
        ChartRegionRead::CylinderOffset,
        Margin::of(perp_a.max(perp_b)),
    )?;

    // --- The transfer parameters (doc above). The sense margin is the
    //     axial-direction cosine levered at the faces' reach from below:
    //     metres of travel at the pair's own extent per unit axial step.
    //     With unit axes, (a·b)² + |a×b|² = 1, so the reach is at most
    //     √(ε² + ε_gate²) when this row and the tilt gate both decide
    //     Zero. A boundary point stands at least its radius from an
    //     origin on its axis, so that happens only for a pair smaller
    //     than the band.
    let sigma: T = decide_nonzero(
        ChartRegionRead::CylinderAxisSense,
        Margin::levered(a.axis().dot(b.axis()), below),
        band,
    )
    .map_err(|e| ChartRegionError::Escalated(e.erased()))?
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
    // det +1 (doc above): B's sense holds in A's chart as in its own.
    let uv_b = uv_b_own.mapped(map);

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
    norm_gate(ChartRegionRead::CylinderTransfer, Margin::of(residual))?;

    // --- The full-wrap band fast path (doc above; asked BEFORE the
    //     fold, which cannot serve two misaligned full-period walls).
    let (channel, period, arms) = round_cylinder(a_radius);
    let wall = (arms.0, SupSpeed::new(a_radius));
    if let (Some(band_a), Some(band_b)) = (
        wrap_band(&uv_a, channel, period, wall, band)?,
        wrap_band(&uv_b, channel, period, wall, band)?,
    ) {
        return band_overlap(
            &uv_a,
            &uv_b,
            band_a.sides,
            band_b.sides,
            channel,
            period,
            arms,
            band,
        );
    }

    // --- The fold: one whole period, pinned per pair as structure
    //     (doc above); a gap astride a half-period mark is answered on
    //     both branches and kept only where the two agree.
    let overlap_at = |shift: T| {
        let folded = uv_b.mapped(|p| Point2::new(p.x + shift, p.y));
        // The shared pipeline, in A's chart (arms (r_a, 1)).
        overlap_of_uv(
            body_a, face_a, body_b, face_b, &surface_a, &uv_a, &folded, None, band,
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
    let name = ChartRegionRead::PeriodFold;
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
    let n_uv = uv.corners().count();
    if points.len() != n_uv {
        return Err(ChartRegionError::Corrupt);
    }
    let mut worst = T::zero();
    for (q, p) in uv.corners().zip(points.iter()) {
        worst = worst.max((phi_a(q) - *p).norm());
    }
    Ok(worst)
}

/// The azimuth midpoint of a face's chart window (all loops).
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn window_mid<T: Decide + Bounds>(uv: &FaceUv<T>) -> T {
    let mut lo: Option<T> = None;
    let mut hi: Option<T> = None;
    for p in uv.corners() {
        lo = Some(match lo {
            None => p.x,
            Some(m) => m.min(p.x),
        });
        hi = Some(match hi {
            None => p.x,
            Some(m) => m.max(p.x),
        });
    }
    match (lo, hi) {
        (Some(l), Some(h)) => geom::mid_param(l, h),
        // A `FaceUv` exists only past extraction, which refuses every
        // loop under three vertices — an empty window is a kernel
        // invariant violation (D2 row 4), and a poison return here
        // would misattribute it as a fold tie (`PeriodFold`).
        _ => unreachable!("a FaceUv survives extraction only with vertices"),
    }
}

/// A face read as a **band round one channel** ([`wrap_band`]).
#[derive(Clone, Copy)]
struct Wall<T> {
    /// The values its two sides across the channel lie at, unordered.
    sides: (T, T),
    /// Whether its span along the channel runs forward from its first row's
    /// (or column's) first corner.
    forward: bool,
}

/// Reads one face's outer loop as a **band round `channel`** ([`Wall`])
/// where the loop is a rectangle of the chart ([`FaceUv::first_row`])
/// whose span along the channel is decidedly one `period`; `None`
/// otherwise — the general walk's ground. Along `u` the span is a row's,
/// and its sides are the rows' `v`; along `v` it is a column's, and its
/// sides are the columns' `u`.
///
/// The span is the first such edge's, read the way that edge runs, and the
/// other way where that is backwards: every scalar reads the same corners
/// in the same order. It is forward at `inf` and a whole period at `sup`
/// ([`whole_wall`]), the least and the greatest arm along the channel over
/// the face: an excess under the band at the greatest arm is under it
/// wherever the face is. On a cylinder both are its radius.
///
/// # Errors
///
/// [`ChartRegionError::Escalated`] when the span sits in the sliver
/// band — a nearly-full wrap is neither a band nor a general window
/// and must not be silently classified as either.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a band's span read forward: spliced where it reads a span, superseded where the answer comes from the other way round"
)]
fn wrap_band<T: Decide>(
    uv: &FaceUv<T>,
    channel: usize,
    period: Period<T>,
    (inf, sup): (InfSpeed<T>, SupSpeed<T>),
    band: Band,
) -> Result<Option<Wall<T>>, ChartRegionError> {
    let Some(row) = uv.first_row else {
        return Ok(None);
    };
    let corner = |k: usize| uv.outer.corners()[(row + channel + k) % 4];
    let along = |p: Point2<T>| if channel == 0 { p.x } else { p.y };
    let side = |p: Point2<T>| if channel == 0 { p.y } else { p.x };
    let (from, to, across) = (corner(0), corner(1), corner(2));
    // A span forward neither way (none, or one in the band near zero) is
    // certainly no whole turn, so it is no band, and an in-band reading's
    // escalation is superseded by that answer.
    let fwd = ChartRegionRead::CylinderWrapForward;
    let mut span = None;
    for (forward, (t0, t1)) in [
        (true, (along(from), along(to))),
        (false, (along(to), along(from))),
    ] {
        let (read, recording) =
            geom_core::k_stats::detached(|| Extent::forward(fwd, t0, t1, inf, band));
        match read {
            Ok(read) => {
                geom_core::k_stats::splice(recording);
                span = Some((read, forward));
                break;
            }
            Err(NotForward::Reversed(_)) => geom_core::k_stats::splice(recording),
            Err(NotForward::Zero(_)) => {
                geom_core::k_stats::splice(recording);
                return Ok(None);
            }
            Err(NotForward::Undecided(_)) => {
                geom_core::k_stats::splice_superseded(recording);
                return Ok(None);
            }
        }
    }
    let Some((span, forward)) = span else {
        return Ok(None);
    };
    Ok(whole_wall(period, span, sup, band)?.then_some(Wall {
        sides: (side(from), side(across)),
        forward,
    }))
}

/// The face whose outer loop is the rectangle `corners`, its first edge on
/// a row: a row's rectangle, with no body behind it, read as a band round
/// a cylinder of `radius`.
#[cfg(test)]
pub(crate) fn full_wrap<T: Decide>(
    corners: [Point2<T>; 4],
    radius: T,
    band: Band,
) -> Result<Option<(T, T)>, ChartRegionError> {
    let uv = FaceUv {
        outer: Outline::straight(corners.to_vec()),
        first_row: Some(0),
        rings: Vec::new(),
        sense: geom_brep::FaceSense::ALONG,
    };
    let (channel, period, (inf, _)) = round_cylinder(radius);
    let wall = wrap_band(&uv, channel, period, (inf, SupSpeed::new(radius)), band)?;
    Ok(wall.map(|wall| wall.sides))
}

/// A cylinder of `radius`: the channel it closes in, its period, and its
/// two arms, each exact.
fn round_cylinder<T: Decide>(radius: T) -> (usize, Period<T>, (InfSpeed<T>, InfSpeed<T>)) {
    (
        0,
        Period::angle(),
        (InfSpeed::new(radius), InfSpeed::new(T::one())),
    )
}

/// **Two bands round `channel` overlap where their sides across it do**
/// (doc at [`cylinder_pair_overlap`]): the overlap `h` of the two
/// intervals between their sides, then the mean-width area claim on the
/// band of that height round the channel, with the module's standard
/// conservative ring deduction. Each band is read as the whole of the
/// surface between its sides ([`wrap_band`]), so its own sides along the
/// channel bound nothing. Lengths are metred by the least arms over the
/// pair's window, `(arm_u, arm_v)`, as [`ScaledFace`] meters them.
///
/// **Whether a band's sides along the channel are glued is not asked**,
/// and the answer does not depend on it. A band's sides lie between its
/// sides across, so where the two bands' intervals are apart their sides
/// are apart too; and a face cut along one of them (two edges where the
/// seam would be one) differs from the band by that line alone, which
/// holds no area and leaves both the band's closure and every overlap with
/// another face's interior as they are.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
#[allow(clippy::too_many_arguments)] // the band reading's whole state, no less
fn band_overlap<T: Decide + Bounds>(
    uv_a: &FaceUv<T>,
    uv_b: &FaceUv<T>,
    (a_0, a_1): (T, T),
    (b_0, b_1): (T, T),
    channel: usize,
    period: Period<T>,
    (arm_u, arm_v): (InfSpeed<T>, InfSpeed<T>),
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    let (round, across) = if channel == 0 {
        (arm_u, arm_v)
    } else {
        (arm_v, arm_u)
    };
    let h = a_0.max(a_1).min(b_0.max(b_1)) - a_0.min(a_1).max(b_0.min(b_1));
    match decide(
        ChartRegionRead::CylinderBand,
        Margin::metered(h, across),
        band,
    ) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Negative) => return Ok(ChartOverlap::Empty),
        Ok(Sign::Zero) => return Err(ChartRegionError::TouchingBoundary),
        Err(diag) => return Err(ChartRegionError::Escalated(diag.erased())),
    }
    // The overlap band, metred: a period round, `h` across. Rings deduct
    // conservatively as in `shared_area`.
    let circumference = round.to_meters(period.length());
    let h = across.to_meters(h);
    let two = T::one() + T::one();
    let mut net_2a = two * circumference * h;
    let mut tot_p = two * (circumference + h);
    for rings in [&uv_a.rings, &uv_b.rings] {
        for poly in rings.iter() {
            let (r2a, rp) = metred(poly, (arm_u, arm_v)).measures();
            net_2a = net_2a - r2a.abs();
            tot_p = tot_p + rp;
        }
    }
    let area_margin = Margin::over_lever(net_2a, tot_p);
    decide_positive(ChartRegionRead::CylinderBandArea, area_margin, band)
        .map(|()| ChartOverlap::PositiveArea)
        .map_err(|e| ChartRegionError::Escalated(e.erased()))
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
/// The obvious seeding, clipping the two regions and taking a point per
/// piece, has nothing to clip HERE. The rung is asked where the walk
/// certified no area ([`shared_area`]): it was not asked, past a run walked
/// the same way; it stopped before it could clip; or it clipped, and could
/// not decide the area.
///
/// What stage 2 keeps of the idea is the clip's COMBINATORICS — the
/// vertex and edge-crossing abscissae — taken as an uncertified hint
/// and verified pointwise instead, which needs no crossing to be
/// certifiable and no piece to be built. Per-piece centroids would not
/// have sufficed even where the clip does run: a non-convex piece's
/// centroid need not lie in the piece.
///
/// The bound is its one caller's ([`glued_pair_overlap`]), which no dual
/// meets: stage 2's points are places.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
#[allow(clippy::too_many_arguments)] // the rung's whole state, no less
fn interior_witness<T: geom_brep::ScalarLanes + CertifiedBounds>(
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
    if matches!(premise, CarrierPremise::InBand(_)) {
        return WitnessOutcome::Declined;
    }
    let Some(both) = InsideBoth::of((body_a, face_a), (body_b, face_b), carrier) else {
        return WitnessOutcome::Declined;
    };
    // Stage 1: the trims' own landmarks. A flush seat lands on the
    // first candidate and stage 2 is never built.
    for poly in [&uv_a.outer, &uv_b.outer] {
        for c in candidate_points(poly) {
            if both.holds(c.x, c.y, band) {
                return WitnessOutcome::Certified;
            }
        }
    }
    // Stage 2: the pair's own arrangement.
    decomposition_witness(uv_a, uv_b, |x, y| {
        both.holds(witness_place(x), witness_place(y), band)
    })
}

/// **The one certificate of the interior witness**: whether a point of the
/// carrier, by its chart coordinates, is strictly inside both faces of a
/// planar pair. The precondition [`interior_witness`] states is the maker's
/// to discharge: the two carriers agree over both faces.
struct InsideBoth<'b, T: Real> {
    a: (&'b Body<T>, FaceKey, Vec3<T>),
    b: (&'b Body<T>, FaceKey, Vec3<T>),
    origin: Point3<T>,
    u: Vec3<T>,
    v: Vec3<T>,
}

impl<'b, T: geom_brep::ScalarLanes> InsideBoth<'b, T> {
    /// The certificate of a pair read on `carrier`; `None` where either is
    /// not a plane.
    fn of(
        (body_a, face_a): (&'b Body<T>, FaceKey),
        (body_b, face_b): (&'b Body<T>, FaceKey),
        carrier: &Surface<T>,
    ) -> Option<Self> {
        let Surface::Plane { frame } = *carrier else {
            return None;
        };
        let (normal, u) = (frame.axis(), frame.u_ref());
        let (_, normal_b) = plane_frame(body_b, face_b).ok()?;
        Some(Self {
            a: (body_a, face_a, normal),
            b: (body_b, face_b, normal_b),
            origin: frame.origin(),
            u,
            v: normal.cross(u),
        })
    }

    /// Whether the point at `(x, y)` is certified strictly inside both.
    fn holds(&self, x: T, y: T, band: Band) -> bool {
        let q = self.origin + self.u * x + self.v * y;
        [self.a, self.b].into_iter().all(|(body, face, n)| {
            match crate::contain::contfp(body, face, n, q, band) {
                Ok(at) => at == crate::contain::FaceContainment::In,
                Err(crate::contain::ContainError::StaleFace(face)) => {
                    crate::contain::driver_face_stale(face)
                }
                Err(_) => false,
            }
        })
    }
}

/// **The interior witness from a place the two faces meet at**: whether
/// some point along one of the rays `along`, out of `from`, is certified
/// strictly inside both faces ([`InsideBoth`]), which proves the disc of
/// shared area that [`interior_witness`]'s point does. It reads no trim, so
/// an arc or a count of segments does not stop it.
///
/// **The steps** start at the size of the smaller face about `from` and
/// halve down to the band's zero. Where the faces share a sector about a
/// ray out to a distance `d`, some step falls in the outer half of `d`, so
/// a sector wide enough there to hold a point clear of both boundaries has
/// one tried. Below the band's zero no point is clear of `from`. Which
/// point certifies changes nothing: any one is the same proof, and each is
/// a place the schedule chose ([`witness_place`]).
///
/// `false` proves nothing. The pair's carriers were decided one by Door 1,
/// as [`CarrierPremise::Decided`] says. [`carrier_agreement`] is asked all
/// the same, as the region walk asks it: a point is placed on A's plane, and
/// it is this reading, over all that the two faces' covers reach, that puts
/// it on B's too, which [`InsideBoth`] takes as given.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn shares_a_point_along<T: geom_brep::ScalarLanes + CertifiedBounds>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
    from: Point3<T>,
    along: &[UnitVec3<T>],
    band: Band,
) -> bool {
    let Ok(surface) = face_surface(body_a, face_a) else {
        return false;
    };
    let carrier = world_carrier(surface);
    let Some(both) = InsideBoth::of((body_a, face_a), (body_b, face_b), carrier) else {
        return false;
    };
    if carrier_agreement(body_a, face_a, body_b, face_b, band).is_err() {
        return false;
    }
    let place = |v: Vec3<T>| Some([v.dot(both.u).middle()?, v.dot(both.v).middle()?]);
    // How far the smaller face goes from `from`, which no shared point is
    // past.
    let size = |body, face| {
        let cover = pair_cover(body, face, band).ok()?;
        let across = |d| {
            let (lo, hi) = cover.range_along(from, d);
            Some(lo.middle()?.abs().max(hi.middle()?.abs()))
        };
        Some(libm::hypot(across(both.u)?, across(both.v)?))
    };
    let (Some(at), Some(size_a), Some(size_b)) = (
        place(from - both.origin),
        size(body_a, face_a),
        size(body_b, face_b),
    ) else {
        return false;
    };
    let size = size_a.min(size_b);
    if !size.is_finite() {
        return false;
    }
    let steps =
        core::iter::successors(Some(size), |s| Some(s * 0.5)).take_while(|&s| s > band.zero());
    steps.into_iter().any(|s| {
        along.iter().filter_map(|d| place(d.get())).any(|d| {
            let [x, y] = [at[0] + s * d[0], at[1] + s * d[1]];
            both.holds(witness_place(x), witness_place(y), band)
        })
    })
}

/// **The step to a cell centre's coordinate**, a point of the schedule the
/// code chose, at a scalar that carries no tangent. A witness certified
/// strictly inside both trims proves they share area wherever it stands,
/// so a schedule of other points can miss one and never prove otherwise.
fn witness_place<T: Real<Value = T>>(x: f64) -> T {
    T::from_place(x)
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
// work-bound: cap — refuses with its own name; a rest it leaves unread is read by a point certified inside both faces, and is a finding where there is none
pub const WITNESS_SEGMENT_CAP: usize = 128;

/// The most cell centres [`decomposition_witness`] probes. Within
/// [`WITNESS_SEGMENT_CAP`] an arrangement can still have more cells
/// than the rung should pay for — each probe is a pair of
/// point-in-region reads — so the walk stops once it has probed this
/// many and meets another cell, and refuses
/// [`ChartRegionError::WitnessCellCapExceeded`]. It is reachable inside
/// the segment cap ([`WITNESS_SEGMENT_CAP`]'s doc has the witness).
// work-bound: cap — refuses with its own name, and a rest is then read as past `WITNESS_SEGMENT_CAP`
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
///   [`shared_area`] takes on a thin region.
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
    let search = geom_core::work::Search::open();
    for slab in abscissae.windows(2) {
        let x = geom::mid_param(slab[0], slab[1]);
        // An adjacent-float slab has no interior to sample.
        if !(x > slab[0] && x < slab[1]) {
            continue;
        }
        let mut ys: Vec<f64> = segments.iter().filter_map(|s| s.at_abscissa(x)).collect();
        ys.sort_by(f64::total_cmp);
        for cell in ys.windows(2) {
            search.round();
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
    /// The arc it is, where it is one that runs one way along the chart's
    /// first axis; `None` for the straight segment.
    arc: Option<NominalArc>,
}

/// An arc `c + a·cos x + b·sin x`, `x` in `turns`, whose first coordinate
/// runs one way over it.
struct NominalArc {
    c: [f64; 2],
    a: [f64; 2],
    b: [f64; 2],
    turns: (f64, f64),
}

/// How many places two segments, one of them an arc, are compared at for
/// where they pass each other. An arc that runs one way along an axis bends
/// one way or changes its bend nowhere inside, so few are needed; two
/// passings between neighbouring places are lost, a sliver the hint does
/// not see.
// work-bound: unspendable — every place is read, and which passings the hint sees turns on how many
const NOMINAL_PLACES: u32 = 32;
/// Halvings of a bracketed `f64`: past them its two ends are neighbours.
// work-bound: unspendable — every halving runs, and how near the hint comes turns on how many
const NOMINAL_HALVINGS: u32 = 60;

impl NominalArc {
    fn at(&self, x: f64) -> [f64; 2] {
        let (sin, cos) = geom_core::Real::sin_cos(x);
        [0, 1].map(|k| self.c[k] + self.a[k] * cos + self.b[k] * sin)
    }

    /// The second coordinate where the first is `x`, between its ends'.
    fn over(&self, x: f64) -> f64 {
        let (mut lo, mut hi) = self.turns;
        let rises = self.at(lo)[0] < self.at(hi)[0];
        for _ in 0..NOMINAL_HALVINGS {
            let mid = geom::mid_param(lo, hi);
            if (self.at(mid)[0] < x) == rises {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        self.at(lo)[1]
    }

    /// The arc of an outline cut where it turns back along the first axis;
    /// `None` where a coordinate of it has no finite middle.
    // bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
    fn pieces<T: Decide + Bounds>(arc: &OutlineArc<T>) -> Option<Vec<NominalSeg>> {
        let (c, a, b, turn) = arc.from_start();
        let nominal = |x: T| x.middle().filter(|x| x.is_finite());
        let (c, a, b, turn) = (
            [nominal(c.x)?, nominal(c.y)?],
            [nominal(a.x)?, nominal(a.y)?],
            [nominal(b.x)?, nominal(b.y)?],
            nominal(turn)?,
        );
        // atan2: harmonic — a harmonic's phase, read once
        let back = geom_core::Real::atan2(b[0], a[0]);
        let mut stops = vec![0.0];
        stops.extend((-2..=3).map(|k| back + f64::from(k) * core::f64::consts::PI));
        stops.retain(|&x| x == 0.0 || (x > 0.0 && x < turn));
        stops.push(turn);
        Some(
            stops
                .windows(2)
                .map(|w| {
                    let arc = Self {
                        c,
                        a,
                        b,
                        turns: (w[0], w[1]),
                    };
                    NominalSeg {
                        p: arc.at(w[0]),
                        q: arc.at(w[1]),
                        arc: Some(arc),
                    }
                })
                .collect(),
        )
    }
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
        let y = match &self.arc {
            None => self.p[1] + t * (self.q[1] - self.p[1]),
            Some(arc) => arc.over(x),
        };
        y.is_finite().then_some(y)
    }

    /// The abscissae where this segment meets `other`: the one
    /// [`Self::meeting_abscissa`] solves of two straight ones, and with an
    /// arc in the pair every one that a change of which is above brackets.
    fn meeting_abscissae(&self, other: &Self) -> Vec<f64> {
        if self.arc.is_none() && other.arc.is_none() {
            return self.meeting_abscissa(other).into_iter().collect();
        }
        let ends = |s: &Self| (s.p[0].min(s.q[0]), s.p[0].max(s.q[0]));
        let ((a0, a1), (b0, b1)) = (ends(self), ends(other));
        let (from, to) = (a0.max(b0), a1.min(b1));
        let above = |x: f64| Some(self.at_abscissa(x)? > other.at_abscissa(x)?);
        let place = |k: u32| from + (to - from) * f64::from(k) / f64::from(NOMINAL_PLACES);
        let mut out = Vec::new();
        for k in 0..NOMINAL_PLACES {
            // The ends of the range are ends of a segment, at which neither
            // reads a height.
            let (mut lo, mut hi) = (place(k), place(k + 1));
            if k == 0 {
                lo = lo.next_up();
            }
            if k + 1 == NOMINAL_PLACES {
                hi = hi.next_down();
            }
            let (Some(first), Some(last)) = (above(lo), above(hi)) else {
                continue;
            };
            if first == last {
                continue;
            }
            for _ in 0..NOMINAL_HALVINGS {
                let mid = geom::mid_param(lo, hi);
                if above(mid) == Some(first) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            out.push(lo);
        }
        out
    }

    /// The abscissa where this segment meets `other`, endpoints
    /// included — the remaining vertices of the intersection region.
    /// Parallel pairs (including collinear ones, whose shared span's
    /// ends are already endpoint abscissae) contribute nothing.
    ///
    /// # Two spellings of one determinant, on purpose
    ///
    /// `perp_dot(r, s)` and the two advance fractions below are the same
    /// quantities [`outline_crossings`] computes, and this is deliberately
    /// NOT a call into it. The difference is the whole hint/certificate
    /// split: there, every one of them is a DECIDED row
    /// (`ChartRegionRead::Parallel`, `ChartRegionRead::CrossSpan`) carrying a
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
        for poly in uv.outlines() {
            if poly.corners().len() < 3 && poly.is_straight() {
                continue;
            }
            let nominal = |p: &Point2<T>| {
                let c = [p.x.middle()?, p.y.middle()?];
                (c[0].is_finite() && c[1].is_finite()).then_some(c)
            };
            for edge in poly.edges() {
                match &edge.arc {
                    None => out.push(NominalSeg {
                        p: nominal(&edge.from)?,
                        q: nominal(&edge.to)?,
                        arc: None,
                    }),
                    Some(arc) => out.extend(NominalArc::pieces(arc)?),
                }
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
            xs.extend(segments[i].meeting_abscissae(&segments[j]));
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    xs
}

/// The witness schedule of one trim outline (fixed order, D9): its
/// vertex centroid, then each ear midpoint in cycle order. An arc's middle
/// stands among the vertices as one of them.
fn candidate_points<T: Decide>(outline: &Outline<T>) -> Vec<Point2<T>> {
    let half = T::one() / (T::one() + T::one());
    let mut poly = Vec::new();
    for (i, &corner) in outline.corners().iter().enumerate() {
        poly.push(corner);
        poly.extend(outline.arc(i).map(|arc| arc.at(half)));
    }
    let n = poly.len();
    if n < 3 {
        return Vec::new();
    }
    let mut sum = Point2::new(T::zero(), T::zero());
    for p in &poly {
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
    let s_a = face_surface(body_a, face_a)?;
    if one_key(body_a, face_a, body_b, face_b)? {
        return Ok(s_a.clone());
    }
    let s_b = face_surface(body_b, face_b)?;
    if surface_bits_equal(s_a, s_b) {
        Ok(s_a.clone())
    } else {
        Err(ChartRegionError::ChartDivergence {
            detail: "two descriptions that do not read bit-identical — no one chart holds both",
        })
    }
}

/// Whether two faces carry one surface key: one body's, since a key names
/// a record of its own arena.
fn one_key<T: Decide>(
    body_a: &Body<T>,
    face_a: FaceKey,
    body_b: &Body<T>,
    face_b: FaceKey,
) -> Result<bool, ChartRegionError> {
    let fa = body_a.face(face_a).ok_or(ChartRegionError::Corrupt)?;
    let fb = body_b.face(face_b).ok_or(ChartRegionError::Corrupt)?;
    Ok(Body::one_surface_record(
        (body_a, fa.record().surface),
        (body_b, fb.record().surface),
    ))
}

/// Exact-bit equality of two scalars' own numbers: both
/// points, equal, finite (the C6 comparator, so NaN never equals and a non-point enclosure never
/// verifies; both are the conservative direction, a typed divergence).
/// Read by [`geom_core::SpanLocate::point_value`], the numbers the
/// build computed with: over a box, the ends of a moving value enclose its
/// real, and two reals' equal ends are no one number.
// sole-bounds: selection — two descriptions' bit-identity: an exact-f64 structure read, which
// is locally constant by construction
fn exact_pair<T: Bounds>(a: T, b: T) -> bool {
    a.point_value()
        .is_some_and(|x| x.is_finite() && b.point_value() == Some(x))
}

/// Bit-identity of two surface DESCRIPTIONS, read structurally: the
/// analytic kinds through [`geom::Surface::paired_with`]'s one walk of
/// their data, every scalar through [`exact_pair`]. Spline payloads
/// verify only through pointer identity (one shared description
/// object) — an independent cross-body pair conservatively fails and
/// takes the typed divergence, which costs nothing the arm gate would
/// not refuse anyway. Different kinds are never identical.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn surface_bits_equal<T: Decide + Bounds>(a: &Surface<T>, b: &Surface<T>) -> bool {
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

/// A face's trim loops as chart-space outlines (unscaled chart
/// coordinates, cycle order, entry vertex per half-edge). A plane's hold
/// arcs where their edges are arcs; every other chart's are polygons.
struct FaceUv<T: Decide> {
    outer: Outline<T>,
    /// Where the outer loop is a rectangle of the chart, four edges
    /// alternately on a row and on a column of it, the first edge (0 or 1)
    /// on a row. Read off the edges' image kinds ([`held_axis`]), never
    /// off the corners' values. One kind is told by a value: a harmonic
    /// image that winds is a row only where its linear term is exactly
    /// zero, so an enclosure of zero with width reads `None` there.
    first_row: Option<usize>,
    rings: Vec<Outline<T>>,
    /// The face's sense against the chart that its outlines are in: its own
    /// for its own chart, and carried over for another
    /// ([`glued_pair_overlap`]).
    sense: geom_brep::FaceSense,
}

impl<T: Decide> FaceUv<T> {
    /// The outlines, the outer first, in the face's loop order.
    fn outlines(&self) -> impl Iterator<Item = &Outline<T>> {
        core::iter::once(&self.outer).chain(&self.rings)
    }

    /// Every corner of them.
    fn corners(&self) -> impl Iterator<Item = &Point2<T>> {
        self.outlines().flat_map(Outline::corners)
    }

    /// The face with every vertex mapped by `f`, which keeps each edge on
    /// a row or a column of the chart where it was, and the face's sense.
    fn mapped(&self, f: impl Fn(&Point2<T>) -> Point2<T>) -> Self {
        Self {
            outer: self.outer.with_corners(&f),
            first_row: self.first_row,
            rings: self.rings.iter().map(|r| r.with_corners(&f)).collect(),
            sense: self.sense,
        }
    }

    /// **The copy moved by `shift[c]` whole periods of each channel `c`**
    /// that closes ([`wrapping_periods`]), by the chart's own period
    /// ([`Period::moved`]). At an enclosure scalar the sum is rounded
    /// outward, so the copy holds each member's coordinate moved by each
    /// member of the period, and each vertex widens by about `ulp(kP)`
    /// times the arm: a metre-scale chart at a kilometre's radius and ε
    /// `1e-12` gives a copy whose sliver of shared area escalates where
    /// `f64` answers. At `f64` it is a posed reading, a coordinate
    /// and a few periods of the chart's own scale, taken as exact as every
    /// `f64` coordinate is (DESIGN `[simple.conditioned]`). An end of a
    /// spline's domain moved one period is the other end's own value.
    fn moved(&self, periods: &[Option<(SeamChannel, Period<T>)>; 2], shift: [i32; 2]) -> Self {
        let along = |x: T, channel: usize| match periods[channel] {
            Some((_, period)) if shift[channel] != 0 => period.moved(x, shift[channel]),
            _ => x,
        };
        self.mapped(|p| Point2::new(along(p.x, 0), along(p.y, 1)))
    }
}

/// `poly` with each channel of its chart metred by its arm. An outline that
/// holds an arc is a plane chart's ([`loop_uv_polygon`] admits an arc on no
/// other), whose two arms are one, so it is in metres as it stands.
fn metred<T: Decide>(poly: &Outline<T>, (u, v): (InfSpeed<T>, InfSpeed<T>)) -> Outline<T> {
    if poly.is_straight() {
        poly.with_corners(|p| Point2::new(u.to_meters(p.x), v.to_meters(p.y)))
    } else {
        poly.clone()
    }
}

/// Exact-`f64`-structure read of a `T` scalar being EXACTLY zero: a
/// point bracket at `0.0` (the C6 pattern, `props.rs` precedent).
/// This is structure read as structure, off the number the build
/// computed with ([`exact_pair`]) — a nearly-zero value is
/// simply `false` here, and the caller refuses typed; no scalar
/// zero-test on `T` ever runs.
// sole-bounds: selection — the C6 inventory gate's `is the trig channel exactly 0.0` read
fn exact_zero<T: Bounds>(x: T) -> bool {
    x.point_value() == Some(0.0)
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

/// A loop's chart polygon, and the coordinate each of its edges' images
/// holds ([`held_axis`]).
type LoopUv<T> = (Outline<T>, Vec<Option<ChartAxis>>);

/// Walks one loop into its chart outline: per half-edge, the stored
/// cache (minting charts, and only under [`ChartRead::Minted`]) or the
/// derive-on-demand affine image (plane charts), then the
/// variant-gated entry vertex.
///
/// **An edge of a flat face on a circle or an ellipse is an arc of the
/// outline**, by its carrier's kind and never by its image's coefficients.
/// Its image is still derived first: that is what reads the edge on the
/// face's plane.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn loop_uv_polygon<T: Decide + Bounds>(
    body: &Body<T>,
    face: FaceKey,
    lp: crate::AreaCycle<'_, T>,
    surface: &Surface<T>,
    read: ChartRead,
    band: Band,
) -> Result<LoopUv<T>, ChartRegionError> {
    let lk = lp.key();
    let mut poly = Vec::new();
    let mut arcs = Vec::new();
    let mut axes = Vec::new();
    let cycle = lp.cycle_loop().cycle();
    // The minted rows as the loop's lift places them
    // ([`crate::Body::loop_lift`]); a loop with no lift reads as rowless
    // here, and each half refuses or derives below.
    let lifted = match read {
        ChartRead::Minted => crate::pcurves::lift_of_halves(body, &cycle),
        ChartRead::WorldCarrier => None,
    };
    // A loop that winds is an open chain in the chart. Joined end to start
    // it is a polygon of no region, and every reading below asks a region.
    if lifted
        .as_ref()
        .is_some_and(|(lift, _)| !lift.closes_in_chart())
    {
        return Err(ChartRegionError::LoopWinds { face, r#loop: lk });
    }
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
            // A fit read beside its deck element is a net, which no
            // straight-segment read takes: its form refuses as one.
            let image = lift.rows()[row].image.stored_form();
            axes.push(held_axis(image));
            pcurve_entry(image, cache.params(), forward, Some(lift.joint_point(row)))
                .map_err(refuse)?
        } else if let Surface::Plane { frame } = surface {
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
            let span = geom_brep::curve_pair::Span::new(curve.carrier(), (t0, t1));
            if curve.carrier().conic().is_some() {
                let Ok(Some(arc)) = OutlineArc::charted(*frame, &span, forward) else {
                    unreachable!("a conic charts on a plane as a conic")
                };
                axes.push(None);
                poly.push(arc.at(T::zero()));
                arcs.push(Some(arc));
                continue;
            }
            axes.push(held_axis(&pcurve));
            pcurve_entry(&pcurve, curve.params(), forward, None).map_err(refuse)?
        } else {
            return Err(ChartRegionError::MissingCache { half_edge: he });
        };
        poly.push(entry);
        arcs.push(None);
    }
    // Two arcs bound a region, and so does one that closes on itself.
    if poly.len() < 3 && arcs.iter().all(Option::is_none) {
        return Err(ChartRegionError::ShortLoop {
            face,
            r#loop: lk,
            vertices: poly.len(),
        });
    }
    Ok((Outline::new(poly, arcs), axes))
}

/// The chart coordinate an image holds, by its kind: `V` along a row,
/// `U` along a column. An iso image states it. A harmonic one that
/// [`pcurve_entry`] admits as straight holds its azimuth where it winds
/// none, and its other channel where it winds and that channel's linear
/// term is the structural zero; [`geom_brep::Pcurve::coordinate_line`]
/// asks for a plain constant there, which a wrapper scalar's zero, reached
/// by arithmetic, is not.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate: a linear term's structural zero
fn held_axis<T: Decide + Bounds>(image: &geom_brep::Pcurve<T>) -> Option<ChartAxis> {
    use geom_brep::{Channel, Pcurve};
    match image {
        Pcurve::Harmonic {
            u: Channel::Angle { winding: 0, .. },
            ..
        } => Some(ChartAxis::U),
        Pcurve::Harmonic {
            u: Channel::Angle { .. },
            v: Channel::Free { l, .. },
        } if exact_zero(*l) => Some(ChartAxis::V),
        _ => image.coordinate_line().map(|held| held.line.axis),
    }
}

/// [`FaceUv::first_row`] of a loop whose edges' images hold `axes`.
fn first_row(axes: &[Option<ChartAxis>]) -> Option<usize> {
    let (row, column) = (Some(ChartAxis::V), Some(ChartAxis::U));
    match axes {
        [a, b, c, d] if [a, c] == [&row; 2] && [b, d] == [&column; 2] => Some(0),
        [a, b, c, d] if [a, c] == [&column; 2] && [b, d] == [&row; 2] => Some(1),
        _ => None,
    }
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
    let (outer, axes) = loop_uv_polygon(body, face, area.outer(), surface, read, band)?;
    let mut rings = Vec::new();
    for (_, ring) in area.rings() {
        rings.push(loop_uv_polygon(body, face, ring, surface, read, band)?.0);
    }
    Ok(FaceUv {
        outer,
        first_row: first_row(&axes),
        rings,
        sense: body.get_face(face).ok_or(ChartRegionError::Corrupt)?.sense,
    })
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
/// gated by the `ChartRegionRead::ArmInf` row before it is used, so a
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
/// - **Spheroid** `(a·inf|cos v|, min(a, c))`. The chart is orthogonal
///   and its azimuth arm the sphere's of radius `a`. The meridian's
///   speed `√(a²·sin²v + c²·cos²v)` runs between the two radii, so the
///   lesser bounds it with no window.
/// - **Torus** `(R − r, r)`. `|R + r·cos v| ≥ R − r` everywhere, so
///   this one needs no window at all, and both halves are the ring the
///   torus holds, decided positive past the band where it was minted
///   ([`geom::RingTorus`]), so no gate decides them again. The window
///   would sharpen it and is deliberately not used — a window-free
///   bound cannot be wrong about a branch.
/// - **Cone** `(ρ_inf, 1)` with `ρ_inf` the window's smallest
///   `|r + v·sin α|`, zero exactly when the window straddles the apex.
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
        gate_arm_as(ChartRegionRead::ArmInf, arm, certified_lo(arm), band)
            .map_err(|g| g.of_chart(chart))
    };
    // A chart whose two poles stand at `v = ±π/2`, its azimuth levered by
    // `across` at the equator and its latitude by `along` or more.
    let poled = |across: T, along: T, chart: &'static str| -> Result<(T, T), ChartRegionError> {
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
        if !v_abs
            .ends()
            .is_some_and(|x| x.hi() <= core::f64::consts::FRAC_PI_2)
        {
            return Err(ChartRegionError::ArmUnbounded { chart });
        }
        Ok((gate(across * v_abs.cos(), chart)?, along))
    };
    let (arm_u, arm_v) = match *surface {
        // A plane chart's coordinates ARE metres (unit u_ref frame).
        Surface::Plane { .. } => (T::one(), T::one()),
        // Azimuth radians lever by exactly r everywhere; v is metres.
        Surface::Cylinder { radius, .. } => (radius.get(), T::one()),
        Surface::Sphere { radius, .. } => poled(radius.get(), radius.get(), "sphere")?,
        Surface::Spheroid { radii, .. } => {
            poled(radii.equatorial_radius(), radii.least(), "spheroid")?
        }
        // The eccentric anomaly levers by at least the shorter semi-axis.
        Surface::EllipticCylinder { section, .. } => (section.least(), T::one()),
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
            if !v_abs
                .ends()
                .is_some_and(|x| x.hi() <= core::f64::consts::PI)
            {
                return Err(ChartRegionError::ArmUnbounded { chart: "spindle" });
            }
            (
                gate(major_radius + minor_radius * v_abs.cos(), "spindle")?,
                minor_radius,
            )
        }
        Surface::Cone(cone) => {
            // Branch-free `min |r + v·sin α|` over the window, zero exactly
            // when the window straddles the apex.
            let (lo, hi) = (cone.radius_along(v_lo), cone.radius_along(v_hi));
            let rho_inf = lo.max(T::zero() - hi).max(T::zero());
            (gate(rho_inf, "cone")?, T::one())
        }
        Surface::Nurbs(_) | Surface::Approx(_) => {
            let chart = if matches!(*surface, Surface::Nurbs(_)) {
                "NURBS"
            } else {
                "approximating surface"
            };
            return spline_chart_arms(surface, ChartRegionRead::ArmInf, certified_lo, band)
                .map_err(|g| g.of_chart(chart));
        }
    };
    Ok((InfSpeed::new(arm_u), InfSpeed::new(arm_v)))
}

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
pub(crate) fn gate_arm_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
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
        Err(diag) => Err(ArmGate::Escalated(N::erase(diag))),
    }
}

/// **A spline chart's two inf-side lever arms, gated** ([`gate_arm_as`] on
/// `name`, each arm's floor read by `floor`): the per-axis infs of its
/// stretch reading ([`geom_brep::chart_stretch_inf`]) gated FIRST, since
/// they are the assembly's divisors and only a definitely-positive one
/// makes its divisions well-conditioned, then the skew-discounted arms
/// ([`skew_discounted_arms`]) gated again.
pub(crate) fn spline_chart_arms<N: geom_core::decision::Names, T: Decide>(
    surface: &Surface<T>,
    name: N,
    floor: impl Fn(T) -> f64,
    band: Band,
) -> Result<(InfSpeed<T>, InfSpeed<T>), ArmGate> {
    stretch_arms(&geom_brep::chart_stretch_inf(surface), name, floor, band)
}

/// [`spline_chart_arms`] of a stretch reading already made.
pub(crate) fn stretch_arms<N: geom_core::decision::Names, T: Decide>(
    inf: &geom_brep::ChartStretchInf<T>,
    name: N,
    floor: impl Fn(T) -> f64,
    band: Band,
) -> Result<(InfSpeed<T>, InfSpeed<T>), ArmGate> {
    let gate_as = |arm: T| gate_arm_as(name, arm, floor(arm), band);
    let (inf_u, inf_v) = (gate_as(inf.inf_u)?, gate_as(inf.inf_v)?);
    let (arm_u, arm_v) = skew_discounted_arms(inf, inf_u, inf_v);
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

/// The chart window of a pair's extracted loops: the one the arms of
/// [`certified_arms`] and of [`seam_gate`] are read over. Every vertex of
/// both faces is inside it by construction, so an arm that bounds the
/// stretch across it bounds it everywhere either region lives. `None`
/// where no loop has a vertex.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn pair_window<T: Decide + Bounds>(a: &FaceUv<T>, b: &FaceUv<T>) -> Option<ChartWindow<T>> {
    window_of([a, b].into_iter().flat_map(FaceUv::corners))
}

/// The chart window of `points`, `None` where there are none.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn window_of<'p, T: Decide + Bounds>(
    mut points: impl Iterator<Item = &'p Point2<T>>,
) -> Option<ChartWindow<T>> {
    let at = |p: &Point2<T>| ChartWindow {
        u_min: p.x,
        u_max: p.x,
        v_min: p.y,
        v_max: p.y,
    };
    let first = at(points.next()?);
    Some(points.fold(first, |window, p| window.hull(at(p))))
}

/// **Each channel the chart closes in, with its period**, `[u, v]`, `None`
/// where a channel is open: what [`seam_gate`] asks, matched exhaustively
/// so a new kind says here where it wraps before it compiles.
///
/// A sphere's or a spheroid's latitude and a spindle sheet's minor angle are angles whose
/// domains do not wrap (`crate::chart::Chart::v_domain_wraps`), and
/// [`certified_arms`] refuses a window that leaves them. A spline's
/// channel is closed over its knot domain **unless it is decided open**
/// ([`geom_brep::spline_net_opens`]): to take a closed channel as open is
/// what would read a shared region as apart.
fn wrapping_periods<T: Decide>(
    surface: &Surface<T>,
    band: Band,
) -> [Option<(SeamChannel, Period<T>)>; 2] {
    let about_axis = || Some((SeamChannel::AboutAxis, Period::angle()));
    let net = match *surface {
        Surface::Plane { .. } => return [None, None],
        Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Cone(_)
        | Surface::Sphere { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. } => return [about_axis(), None],
        Surface::Torus { .. } => {
            return [
                about_axis(),
                Some((SeamChannel::RoundTube, Period::angle())),
            ];
        }
        Surface::Nurbs(ref net) => &**net,
        Surface::Approx(ref approx) => approx.fit(),
    };
    [
        (ChartAxis::U, net.knot_values_u().domain()),
        (ChartAxis::V, net.knot_values_v().domain()),
    ]
    .map(|(channel, (lo, hi))| {
        (!geom_brep::spline_net_opens(net, channel, band))
            .then(|| (SeamChannel::Spline, Period::of_domain(lo, hi)))
    })
}

/// **How many sides of a loop are regions a face can be**, for a loop that
/// closes in its chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LoopSides {
    /// What the loop's polygon bounds. Outside it the surface runs on without
    /// end, or to an edge of its own that no face reaches past. A loop that
    /// runs against its face's sense is refused there.
    Inside,
    /// The inside and the rest of the surface, which is closed: its chart
    /// closes in both channels, or in one with a point at each end of the
    /// other. `geom_brep::props::closed_surface` is a narrower question, which
    /// of those a closed form measures whole, and refuses a spline.
    InsideAndRest,
}

/// **The seam gate**: the copies of B that A is read against, each B moved
/// by whole periods `[k_u, k_v]` of the channels the chart closes in
/// ([`wrapping_periods`]), and the [`LoopSides`] of the surface, which
/// [`ScaledFace::build`] asks for.
///
/// Every copy of B is a drawing of B, and the chart maps it onto the
/// surface as it maps B: what A shares with a copy, it shares with B, and
/// a point the two share is in A's drawing and in some copy. So A shares an
/// area with B where it shares one with a copy, and none where it is apart
/// from every copy whose outer's hull meets its own ([`across_copies`]).
/// A ring is read by the area it takes away, wherever it is drawn
/// ([`ScaledFace`]), so only the outers are asked. In each closed channel
/// B is read as every copy near A ([`copies_near`]), whichever branch each
/// is drawn on, and not only one that fits a window with A: a copy that
/// touches A, or overlaps it by less than the band, refuses beside the
/// others, so a touch across the seam refuses as one drawn on one branch
/// does, in either order.
///
/// **A face whose own outer is definitely over a period refuses**
/// [`ChartRegionError::SeamBranch`], naming the seam: no one period of the
/// chart draws it, and its copies are not counted.
///
/// **That excess is metred by the greatest arm over the face's window**
/// ([`geom_brep::chart_sup_arms_at`]), the opposite side from
/// [`certified_arms`]: what lets a face through as the full wall is an
/// excess read as nothing, and an excess under ε at the greatest arm is
/// under ε everywhere in the window, where one under ε at the least arm may
/// be a strip metres wide further out. The arms are a cylinder's radius, an
/// elliptic one's greatest semi-axis; a
/// cone's greatest radius over the window, `|r + v·sin α|`; a sphere's radius; a
/// torus's and a spindle sheet's `R + r`, and `r` round a torus's tube; a
/// spline's greatest stretch over its whole chart. The pair's hull is
/// metred first, so that a pair that fits asks neither face.
///
/// A spline that closes in one channel with a point at each end of the
/// other has no certified arm and refuses before this gate.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn seam_gate<T: Decide + Bounds>(
    surface: &Surface<T>,
    a: &FaceUv<T>,
    b: &FaceUv<T>,
    band: Band,
) -> Result<(LoopSides, Vec<[i32; 2]>), ChartRegionError> {
    let periods = wrapping_periods(surface, band);
    if periods.iter().all(Option::is_none) {
        return Ok((LoopSides::Inside, vec![[0, 0]]));
    }
    // A sphere's, a spheroid's and a spindle sheet's other channel ends at
    // two points.
    let closed = periods.iter().all(Option::is_some)
        || surface.closes_over_poles()
        || matches!(surface, Surface::Spindle { .. });
    let sides = if closed {
        LoopSides::InsideAndRest
    } else {
        LoopSides::Inside
    };
    // Whether the outers of `x` and `y` together are definitely over a
    // period of `channel`.
    let over = |x: &FaceUv<T>, y: &FaceUv<T>, channel: usize, period| {
        let Some(window) = window_of(x.outer.corners().iter().chain(y.outer.corners())) else {
            return Err(ChartRegionError::Corrupt);
        };
        let (arm_u, arm_v) = geom_brep::chart_sup_arms_at(surface, &window);
        let (span, arm) = match channel {
            0 => (Extent::between(window.u_min, window.u_max), arm_u),
            _ => (Extent::between(window.v_min, window.v_max), arm_v),
        };
        seam_span_over(period, span, arm, band)
    };
    let mut shifts = [vec![0], vec![0]];
    // The second channel first: where a face is over in both, a turn about
    // the axis would not be enough, so the refusal names the other seam.
    for channel in [1, 0] {
        let Some((seam, period)) = periods[channel] else {
            continue;
        };
        // Each face fits where the pair does.
        if !matches!(over(a, b, channel, period), Ok(false)) {
            for face in [a, b] {
                if over(face, face, channel, period)? {
                    return Err(ChartRegionError::SeamBranch { seam });
                }
            }
        }
        shifts[channel] =
            copies_near(a, b, channel, period).ok_or(ChartRegionError::SeamBranch { seam })?;
    }
    let [along_u, along_v] = shifts;
    let copies = along_u
        .iter()
        .flat_map(|&k_u| along_v.iter().map(move |&k_v| [k_u, k_v]))
        .collect();
    Ok((sides, copies))
}

/// **The copies of B near A in `channel`**: every whole number of periods
/// `k` that brings the hull of B's outer there within half a period of
/// A's. At least one copy is near, since the span of `k` is at least one.
///
/// The count is read off the hulls' ends at `f64` by [`Period::turn_from`],
/// and an answer rests on the copies read, not on the count: the count
/// only says where the walk over the copies begins and ends. Rounding moves
/// its ends by a few ulps of the period, so a copy it may leave out stands
/// at least half a period less those ulps from A's hull in the channel:
/// apart, wherever half a period at the window's least arm is over the
/// band. *Not yet* checked where it is not (a turn under 2ε, a cone window
/// within about ε of its apex), where a copy left out is unread:
/// `work/charttail/a-copy-left-out-of-the-seam-gates-walk-is-unread-where-a-turn-is-under-the-band.md`.
///
/// `None` where an end is not a number, or past four copies, which two
/// faces that each fit a period do not make.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn copies_near<T: Decide + Bounds>(
    a: &FaceUv<T>,
    b: &FaceUv<T>,
    channel: usize,
    period: Period<T>,
) -> Option<Vec<i32>> {
    let hull = |uv: &FaceUv<T>| {
        let window = window_of(uv.outer.corners().iter())?;
        let (lo, hi) = match channel {
            0 => (window.u_min, window.u_max),
            _ => (window.v_min, window.v_max),
        };
        Some((lo.ends()?.lo(), hi.ends()?.hi()))
    };
    let ((a_lo, a_hi), (b_lo, b_hi)) = (hull(a)?, hull(b)?);
    let turn = Period::new(period.length().ends()?.lo());
    let half = turn.half();
    // The least `k` with `b_hi + kP ≥ a_lo − P/2`, and the greatest with
    // `b_lo + kP ≤ a_hi + P/2`.
    let first = -turn.turn_from(b_hi + half, a_lo)?;
    let last = turn.turn_from(a_hi + half, b_lo)?;
    (first <= last && last - first < 4).then(|| (first..=last).collect())
}

/// Whether a rectangle's span along a channel is one `period` of it, its
/// excess metred by the channel's greatest `arm`
/// (`ChartRegionRead::CylinderWrap`, the turn rule).
pub(crate) fn whole_wall<T: Decide>(
    period: Period<T>,
    span: Extent<T>,
    arm: SupSpeed<T>,
    band: Band,
) -> Result<bool, ChartRegionError> {
    let rows = TurnRows::exact(ChartRegionRead::CylinderWrap);
    period
        .whole_turn(rows, span, Exact::new(arm.get()), band)
        .map_err(|undecided| ChartRegionError::Escalated(undecided.diag.erased()))
}

/// Whether a face pair's hull in a channel is definitely over one
/// `period` of it, its excess metred by the channel's greatest `arm`
/// (`ChartRegionRead::SeamSpan`, the turn rule).
pub(crate) fn seam_span_over<T: Decide>(
    period: Period<T>,
    span: Extent<T>,
    arm: SupSpeed<T>,
    band: Band,
) -> Result<bool, ChartRegionError> {
    let rows = TurnRows::exact(ChartRegionRead::SeamSpan);
    period
        .not_over(rows, span, Exact::new(arm.get()), band)
        .map(|not_over| !not_over)
        .map_err(|undecided| ChartRegionError::Escalated(undecided.diag.erased()))
}

/// A face's region in METRED chart coordinates, its outer loop CCW; rings
/// kept as conservative `(|2A|, P)` deductions (module docs: subtraction can
/// only under-state the intersection area and over-state its perimeter —
/// escalation-safe, never false-certifying).
struct ScaledFace<T: Decide> {
    outer: Outline<T>,
    /// The outer outline's `2A`.
    outer_2a: T,
    /// The outer outline's perimeter.
    outer_p: T,
    /// **Whether the area shows the outer to be CCW**: `2A` is past what a
    /// movement of the loop by less than ε can change it by. Where it is
    /// not, the order is the sense's word alone, and no reading that walks
    /// the outer by its order certifies anything of it ([`shared_area`]).
    ccw: bool,
    /// Per ring: (`|2A|`, `P`).
    rings: Vec<(T, T)>,
}

// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
impl<T: Decide + Bounds> ScaledFace<T> {
    /// `uv` metred by its arms, its outer loop ordered by the face's sense:
    /// as stored where that runs along the chart, and turned round where it
    /// runs against. A face lies to the left of its outer loop about its
    /// outward normal, and a chart is right-handed about `S_u × S_v`, the
    /// normal a sense is stated against on every kind (a cone's on both its
    /// nappes).
    ///
    /// **The area checks the order and never chooses it.** A face whose
    /// sense and boundary agree has its material on the loop's left, however
    /// thin it is, so nothing here asks its width. Where the area shows the
    /// other order, one of the two is wrong and nothing here says which.
    ///
    /// **Not so on a closed surface**, where both sides of a loop are regions:
    /// the face whose loop runs against its sense is the rest
    /// ([`ChartRegionError::RestOfSurface`]), and is sound. A loop whose area
    /// shows no order there may be a sliver's or all but a sliver's, so it
    /// refuses too: read on, the second would be called apart from a face
    /// that lies in it.
    ///
    /// # Errors
    ///
    /// [`ChartRegionError::SenseInverted`], and on a closed surface
    /// [`ChartRegionError::RestOfSurface`], [`ChartRegionError::DegenerateLoop`]
    /// and the turn's own escalation.
    fn build(
        face: FaceKey,
        uv: &FaceUv<T>,
        (arm_u, arm_v): (InfSpeed<T>, InfSpeed<T>),
        sides: LoopSides,
        band: Band,
    ) -> Result<Self, ChartRegionError> {
        let scale = |poly: &Outline<T>| metred(poly, (arm_u, arm_v));
        let mut outer = scale(&uv.outer);
        if PolygonOrientation::of_face(uv.sense) == PolygonOrientation::Clockwise {
            outer = outer.reversed();
        }
        let (outer_2a, outer_p) = outer.measures();
        let turn = geom_core::k_stats::step(
            "no reading certifies anything by an order that the area does not show, \
             and the pair's own readings leave what they did not decide",
            || crate::loop_winding::turn::turn_of_polygon(outer_2a, outer_p, band),
            |turn| sides == LoopSides::Inside && turn.is_err(),
        );
        let ccw = match sides {
            LoopSides::Inside => match turn {
                Ok(Some(NonzeroSign::Positive)) => true,
                Ok(Some(NonzeroSign::Negative)) => {
                    return Err(ChartRegionError::SenseInverted { face });
                }
                Ok(None) | Err(_) => false,
            },
            LoopSides::InsideAndRest => match turn {
                Ok(Some(NonzeroSign::Positive)) => true,
                Ok(Some(NonzeroSign::Negative)) => {
                    return Err(ChartRegionError::RestOfSurface { face });
                }
                Ok(None) => return Err(ChartRegionError::DegenerateLoop { face }),
                Err(diag) => return Err(ChartRegionError::Escalated(diag)),
            },
        };
        let rings = uv
            .rings
            .iter()
            .map(|ring| {
                let (twice_area, perimeter) = scale(ring).measures();
                (twice_area.abs(), perimeter)
            })
            .collect();
        Ok(Self {
            outer,
            outer_2a,
            outer_p,
            ccw,
            rings,
        })
    }

    /// `(2A, P)` of the outer.
    fn outer_measures(&self) -> (T, T) {
        (self.outer_2a, self.outer_p)
    }
}

/// **An area two CCW regions of `n` vertices certainly share**, their
/// vertices matched under the rotation `shift`: the mean of the two mean
/// widths less the greatest distance `g` between matched vertices,
/// definitely positive (`ChartRegionRead::Area`). Never the nominal area.
///
/// # Matched vertices are matched edges
///
/// Two matched edges are both straight, or both arcs; a rotation that
/// matches one of each is left unread. The distance between points at one
/// fraction `s` of two matched segments is convex in `s`, so it is greatest
/// at an end, a vertex. Of two matched arcs it is no more than
/// [`OutlineArc::parted_by`] says, which is read in the vertices' place. So
/// `g` bounds every matched edge along its whole length.
///
/// # The bound
///
/// Slide `∂A` to `∂B` along the straight lines between matched points. A
/// point in exactly one region is swept, since the winding number about a
/// point changes only where the curve passes over it. At time `λ` the
/// curve is no longer than `(1 − λ)·P_A + λ·P_B` and each of its points
/// moves at a speed no more than `g`, so the area swept, and with it
/// `|A △ B|`, is at most `g·(P_A + P_B)/2`. Then
///
/// ```text
/// |A ∩ B| = (|A| + |B| − |A △ B|)/2 ≥ (|A| + |B|)/2 − g·(P_A + P_B)/4
/// ```
///
/// Over the two boundaries' mean length that is their mean width less `g`.
/// It holds whatever `g` is, so no answer rests on the regions being one.
/// The rings are deducted as the walk deducts them.
///
/// # Which rotations are read
///
/// This reading is for near copies, two trims the region walk cannot
/// serve because they share their boundary. A rotation is read where every
/// matched pair of vertices is decided one point (`ChartRegionRead::Match`).
/// A pair decided apart anywhere in the rotation leaves it unread: no
/// point of the box matches the two, whatever another vertex reads, and it
/// says nothing of the area. **With none apart, an undecided distance ends
/// the attempt undecided**, as an undecided width does: at some point of
/// the box the match may be read, so where nothing after it answers
/// either, the pair's refusal is an escalation, in the log and in its
/// type. The ending carries that distance's margin to the door, so its
/// own escalation leaves the attempt's frame, where it would turn a
/// rotation a later vertex reads apart into an undecided one.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a matched vertex's distance: spliced where it is decided, superseded where a later vertex is decided apart, and otherwise the attempt's own ending"
)]
fn matched_area<T: Decide>(
    a: &ScaledFace<T>,
    b: &ScaledFace<T>,
    shift: usize,
    same_face: bool,
    band: Band,
) -> Result<Sign, Ended<AreaReport>> {
    let undecided = |diag| AreaReport::stopped(ChartRegionError::Escalated(diag));
    let (corners_a, corners_b) = (a.outer.corners(), b.outer.corners());
    let n = corners_a.len();
    let half = T::one() / (T::one() + T::one());
    let perimeter = (a.outer_p + b.outer_p) * half;
    let (net_2a, tot_p) = less_rings(
        ((a.outer_2a + b.outer_2a) * half, perimeter),
        (a, b),
        same_face,
    );
    let mut gap = T::zero();
    let mut unsettled = None;
    for (i, &corner) in corners_a.iter().enumerate() {
        let j = (i + shift) % n;
        let apart = (corner - corners_b[j]).norm();
        let apart = match (a.outer.arc(i), b.outer.arc(j)) {
            (None, None) => apart,
            (Some(on_a), Some(on_b)) => on_a.parted_by(on_b, apart),
            _ => return Err(AreaReport::Silent.unread()),
        };
        let read = geom_core::k_stats::sealed(|| {
            decide_magnitude(ChartRegionRead::Match, Margin::of(apart), band)
        })
        .splice_where(Result::is_ok);
        match read {
            Ok(Magnitude::Zero) => gap = gap.max(apart),
            Ok(Magnitude::Positive) => {
                return Err(Ended {
                    ending: AttemptEnd::Unread,
                    report: AreaReport::Silent,
                });
            }
            Err(diag) => unsettled = unsettled.or(Some(diag)),
        }
    }
    if let Some(diag) = unsettled {
        return Err(undecided(diag.erased()));
    }
    let width = Margin::over_lever(net_2a - gap * perimeter, tot_p);
    decide_positive(ChartRegionRead::Area, width, band)
        .map(|()| Sign::Positive)
        .map_err(|e| undecided(e.erased()))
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
/// **The 3-D `LoopRead::PolygonArm` row is derived away here,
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
const ROWS: ParityRows<ChartRegionRead> = crate::rows::CHART_REGION;

/// Ray-parity containment of `q` in the (CCW, metred) outline `of`.
///
/// The walk is [`crate::ray_walk`]'s, shared with the 3-D
/// `polygon_walk`; what this function owns is the 2-D frame, which
/// needs no arm gate (see [`SCHEDULE_2D`]).
///
/// # Rows (margins re-derived for chart space; all metres because the
/// polygon is metred by the exact arms)
///
/// - `ChartRegionRead::Segment`: a closed segment's own length — the
///   degeneracy gate. A *different question* from the row below, and
///   so a different name.
/// - `ChartRegionRead::Boundary`: distance of `q` to a closed segment
///   (perpendicular at an interior foot, endpoint otherwise) — Zero ⇒
///   `OnBoundary`.
/// - `ChartRegionRead::Side`: signed offset of a vertex from the ray line
///   (a metre coordinate along the ray's in-plane perpendicular) —
///   Zero ⇒ grazing ⇒ next ray.
/// - `ChartRegionRead::Advance`: the crossing's advance along the ray,
///   `over_lever(x_i·y_j − x_j·y_i, y_j − y_i)` — a 2×2 determinant
///   (m²) over its straddle height (m); Zero would contradict the
///   boundary pre-pass ⇒ next ray.
///
/// The last two are facts about one ray: an in-band reading on either
/// sets the ray aside ([`ray_walk::walk`]).
///
/// **An arc is read on its carrier.** `q` is on it by its distance to the
/// arc ([`outline::on_arc`]), and a ray crosses it where
/// [`crate::containment::arc_crossings`] says, on that walk's own rows, the
/// chart standing as the plane `z = 0`.
fn point_in_outline<T: geom_brep::ScalarLanes>(
    of: &Outline<T>,
    q: Point2<T>,
    band: Band,
) -> Result<PolyContainment, ChartRegionError> {
    let escalate = ChartRegionError::Escalated;
    let poly = of.corners();
    let n = poly.len();

    // An arc whose reading ran out holds nothing, and is the refusal where
    // no other edge holds the point. A circle's and an ellipse's do not run
    // out (only a spline's walk does), so this keeps the refusal typed.
    let mut unread = None;
    let on = ray_walk::any_segment(ChartRegionRead::OnBoundary, n, |i| match of.arc(i) {
        None => ray_walk::on_segment(poly[i], poly[(i + 1) % n], q, &ROWS.segment_rows(), band),
        Some(arc) => match outline::on_arc(arc, q, band) {
            Ok(on) => Ok(on),
            Err(Unplaced::Margin(diag)) => Err(diag),
            Err(why) => {
                unread = Some(why);
                Ok(false)
            }
        },
    })
    .map_err(escalate)?;
    if on {
        return Ok(PolyContainment::OnBoundary);
    }
    if let Some(why) = unread {
        return Err(unplaced(why));
    }
    let lifted = |x: T, y: T| geom_core::Point3::new(x, y, T::zero());
    let normal = geom_core::Vec3::new(T::zero(), T::zero(), T::one());
    let side = ray_walk::walk(
        ChartRegionRead::PointRead,
        &SCHEDULE_2D,
        |r| {
            // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a constant (a table
            //   held as f64): a fixed ray direction of the schedule
            let d = r.map(T::from_f64).normalize();
            let side_axis = Vec2::new(T::zero() - d.y, d.x); // in-plane ⟂, unit
            let mut crossings = RayFault::of(
                ray_walk::ray_crossings(poly, q, d, side_axis, &ROWS, band, |i| {
                    of.arc(i).is_none()
                }),
                escalate,
            )?;
            for arc in (0..n).filter_map(|i| of.arc(i)) {
                crossings += RayFault::of(
                    crate::containment::arc_crossings(
                        geom_brep::keys::SurfaceKey::default(),
                        arc.on_carrier(),
                        normal,
                        lifted(q.x, q.y),
                        geom_core::Vec3::new(d.x, d.y, T::zero()),
                        band,
                    ),
                    escalate,
                )?;
            }
            Ok(Strict::of_inside(!crossings.is_multiple_of(2)))
        },
        || ChartRegionError::RayExhausted,
    )?;
    Ok(match side {
        Strict::In => PolyContainment::In,
        Strict::Out => PolyContainment::Out,
    })
}

/// Why no reading places a pair of edges, or a point against an arc, as
/// this door's refusal. Two arcs that meet and are not decided to cross
/// touch, at this band.
fn unplaced(why: Unplaced) -> ChartRegionError {
    match why {
        Unplaced::Margin(diag) => ChartRegionError::Escalated(diag),
        Unplaced::InBand => ChartRegionError::TouchingBoundary,
        Unplaced::Unread(why) => ChartRegionError::ArcUnread(why),
    }
}

/// A proper (transverse, segment-interior) boundary crossing between
/// edge `ai` of polygon A and edge `bi` of polygon B.
struct Crossing<T: Decide> {
    ai: usize,
    bi: usize,
    /// Advance fraction along edge `ai` (dimensionless; ordering key), of
    /// an arc its parameter's.
    ta: T,
    /// Advance fraction along edge `bi`.
    tb: T,
    /// A's boundary ENTERS B's interior here (both polygons CCW:
    /// entering ⟺ `perp_dot(s, r) > 0` ⟺ the transversality
    /// determinant `perp_dot(r, s)` is Negative — read off the
    /// already-decided `ChartRegionRead::Parallel` sign, no new decision).
    entering: bool,
    point: Point2<T>,
}

/// Each edge's length, `edge i` running from vertex `i` to `i + 1`:
/// [`ChartRegionError::EdgeScale`] where one is unbounded or flushed
/// to zero, because every crossing rung levers by these and an `∞`
/// lever divides a finite height to an exact Zero. An arc's is one that it
/// is no shorter than.
fn edge_lengths<T: Decide>(of: &Outline<T>) -> Result<Vec<T>, ChartRegionError> {
    (of.edges())
        .map(|edge| {
            let e = edge.to - edge.from;
            let len = edge.length_lo();
            let flushed = edge.arc.is_none() && is_underflowed_length(len, e.norm_witness());
            if !len.is_bounded() || flushed {
                return Err(ChartRegionError::EdgeScale);
            }
            Ok(len)
        })
        .collect()
}

/// All proper crossings between two CCW metred outlines, every
/// decision through named rows (fixed pair order, D9).
///
/// # Rows
///
/// - Before any row: each edge's length is asked ([`edge_lengths`]),
///   refusing [`ChartRegionError::EdgeScale`] — not a decision, so no
///   row and no K sample. At the interval scalar only the overflow
///   half refuses; an underflowed enclosure escalates at the rungs.
/// - `ChartRegionRead::Parallel`: the transversality determinant over the
///   SHORTER edge's length, `over_lever(perp_dot(r, s), min(|r|, |s|))`
///   — the perpendicular height the LONGER edge makes across the
///   other's line (m). Zero ⇒ the parallel lane below. The lever is
///   the shorter length because that is the union-max of the two
///   descriptions' candidate margins and therefore argument-order
///   symmetric; see the invariant comment at the row itself.
/// - `ChartRegionRead::CrossSpan`: each of the four advance clearances
///   `t·|r|`, `(1−t)·|r|`, `u·|s|`, `(1−u)·|s|` — the crossing
///   point's distance from a segment endpoint along its segment
///   (dimensionless fraction levered by the segment length). All four
///   definitely positive ⇒ a proper crossing; any definitely negative
///   ⇒ the lines cross off-segment (no crossing); an exact Zero is a
///   boundary-touch configuration ⇒ typed refusal.
/// - `ChartRegionRead::CollinearOffset` (parallel lane): how far apart the
///   two lines are, as the MAX of the two perpendicular offsets —
///   `q`'s from `r`'s line and `p`'s from `s`'s (m), again the
///   union-max form. Definite ⇒ parallel disjoint lines, no crossing;
///   Zero ⇒ collinear, span check next.
/// - `ChartRegionRead::CollinearOverlap` (collinear lane): the shared
///   span length along the common line (m, an interval-overlap
///   difference of metre projections). Positive ⇒ the boundaries
///   share a segment ⇒ typed touching refusal; Zero/Negative ⇒
///   disjoint spans, no crossing.
///
/// The division by the determinant in `t`/`u` is certified: the
/// parallel row's definite sign excludes zero from the enclosure.
///
/// **A pair with an arc in it** is read by where the two meet
/// ([`arc_pair_crossings`]).
///
/// # Argument-order symmetry (#1063)
///
/// Every row here answers the same for `(a, b)` and `(b, a)`:
///
/// - `ChartRegionRead::Parallel` and `ChartRegionRead::CollinearOffset` are
///   union-max forms, symmetric by construction (see their rows);
/// - `ChartRegionRead::CrossSpan` already was: swapping the arguments
///   maps `(t, |r|)` to `(u, |s|)` and back, so the four clearances
///   are the same MULTISET and the `Negative`/`Zero`/in-band reads
///   over them are unchanged;
/// - `ChartRegionRead::CrossOrder` already was too, and is the pattern
///   the parallel row should have followed from the start: it decides
///   BOTH sides' orders, each levered by its own edge, and requires
///   both — a conjunction over an unordered pair;
/// - `ChartRegionRead::CollinearOverlap` measures the two segments'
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
fn outline_crossings<T: geom::StoresFoot>(
    a: &Outline<T>,
    b: &Outline<T>,
    band: Band,
) -> Result<Vec<Crossing<T>>, ChartRegionError> {
    use geom_core::ladder::{Answering, Rung, climb};
    let escalate = ChartRegionError::Escalated;
    let a_lens = edge_lengths(a)?;
    let b_lens = edge_lengths(b)?;
    let b_edges: Vec<_> = b.edges().collect();
    let mut out = Vec::new();
    for (ai, edge_a) in a.edges().enumerate() {
        let p = edge_a.from;
        let r = edge_a.to - p;
        let r_len = a_lens[ai];
        for (bi, edge_b) in b_edges.iter().enumerate() {
            let q = edge_b.from;
            let s = edge_b.to - q;
            let s_len = b_lens[bi];
            if edge_a.arc.is_some() || edge_b.arc.is_some() {
                let pair = ((ai, &edge_a, r_len), (bi, edge_b, s_len));
                out.extend(arc_pair_crossings(pair, band)?);
                continue;
            }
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
                        ChartRegionRead::Parallel,
                        Margin::over_lever(denom, lever),
                        band,
                    )
                })
                .map_err(|e| escalate(e.erased()))?;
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
                        ChartRegionRead::CollinearOffset,
                        Margin::of(off_a.max(off_b)),
                        band,
                    )
                    .map_err(|e| escalate(e.erased()))?
                    {
                        Sign::Zero => {
                            // Collinear: do the spans share length?
                            let rhat = r.normalize();
                            let s0 = qp.dot(rhat);
                            let s1 = (edge_b.to - p).dot(rhat);
                            let (lo, hi) = (s0.min(s1), s0.max(s1));
                            let overlap = hi.min(r_len) - lo.max(T::zero());
                            match decide(
                                ChartRegionRead::CollinearOverlap,
                                Margin::of(overlap),
                                band,
                            )
                            .map_err(|e| escalate(e.erased()))?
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
            let mut touches = false;
            // any-climb: pin — a_line_met_in_band_off_its_edge_leaves_no_escalation
            let off = climb(Answering::Any, spans, |(frac, len)| {
                let clearance = Margin::metered(frac, InfSpeed::new(len));
                Rung::of_reading(
                    decide(ChartRegionRead::CrossSpan, clearance, band)
                        .map_err(geom_core::decision::Escalation::erased)
                        .map(|sign| {
                            touches |= sign == Sign::Zero;
                            (sign == Sign::Negative).then_some(())
                        }),
                )
            });
            if off.into_reading().map_err(escalate)?.is_some() {
                continue;
            }
            if touches {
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

/// An edge of an outline, with its place in it and its length.
type Numbered<'a, T> = (usize, &'a OutlineEdge<T>, T);

/// The proper crossings of one edge of each outline, one of the two an arc,
/// each given with its index and its length ([`edge_lengths`]).
///
/// Where the two meet is [`outline::meet`]'s to say, and a crossing is a
/// meeting it reads as one, clear of the four corners. Any other (a touch,
/// an end of either on the other, a run they share, or a meeting not decided
/// between a crossing and a touch) is a boundary touch, as it is of two
/// segments.
///
/// Which way A runs over B at a crossing is the sign of the cross product of
/// their directions there, which `ChartRegionRead::Parallel` reads as it
/// reads two segments': the sine of the angle between them, levered by the
/// shorter edge.
fn arc_pair_crossings<T: geom::StoresFoot>(
    ((ai, a, a_len), (bi, b, b_len)): (Numbered<'_, T>, Numbered<'_, T>),
    band: Band,
) -> Result<Vec<Crossing<T>>, ChartRegionError> {
    use geom_brep::curve_pair::MeetingKind;
    let met = outline::meet(a, b, band).map_err(unplaced)?;
    if met.shares_a_run() {
        return Err(ChartRegionError::TouchingBoundary);
    }
    let mut out = Vec::new();
    for m in met.every() {
        let places = outline::places((a, b), (m.on_a, m.on_b));
        let (MeetingKind::Crossing, (Placed::On(ta), Placed::On(tb))) = (m.kind, places) else {
            return Err(ChartRegionError::TouchingBoundary);
        };
        let turn = (a.along(ta).normalize()).perp_dot(b.along(tb).normalize());
        let read = decide(
            ChartRegionRead::Parallel,
            Margin::metered(turn, InfSpeed::new(a_len.min(b_len))),
            band,
        );
        let entering = match read.map_err(|e| ChartRegionError::Escalated(e.erased()))? {
            Sign::Zero => return Err(ChartRegionError::TouchingBoundary),
            sign => sign == Sign::Negative,
        };
        out.push(Crossing {
            ai,
            bi,
            ta,
            tb,
            entering,
            point: a.at(ta),
        });
    }
    Ok(out)
}

/// The intersection pieces of two CCW outlines with proper crossings:
/// the standard clip walk — follow A while inside B, switch at every
/// crossing, follow B while inside A — with every switch point a
/// definite crossing and every inconsistency a fail-loud `Corrupt`.
///
/// Ordering along each boundary is (edge index, advance fraction),
/// D9-fixed — and CERTIFIED, not assumed (union fix U2): edge indices
/// order exactly; within one edge, each adjacent pair of sorted
/// crossings passes the `ChartRegionRead::CrossOrder` row — their
/// advance-fraction difference levered by the edge's own length, the
/// metre separation of the two crossing points along the boundary.
/// A definite Positive certifies the walk order; an in-band or
/// non-positive separation escalates typed (two crossings the sort
/// cannot certifiably order — the `ChartRegionRead::CrossSpan` rows
/// meter clearance from segment ENDPOINTS and say nothing about
/// crossing-to-crossing separation, so this row exists). Behind the
/// certificate, the walk's enter/exit alternation, parity and
/// consumption checks remain the fail-loud backstop: an adjacent
/// mis-sort breaks alternation and lands in `Corrupt`.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn shared_pieces<T: Decide + Bounds>(
    a: &Outline<T>,
    b: &Outline<T>,
    crossings: &[Crossing<T>],
    band: Band,
) -> Result<Vec<Outline<T>>, ChartRegionError> {
    let m = crossings.len();
    if m == 0 || !m.is_multiple_of(2) {
        return Err(ChartRegionError::Corrupt); // parity: closed curves cross evenly
    }
    let sort_key = |edge: usize, frac: T| -> Result<(usize, f64), ChartRegionError> {
        let k = certified_lo(frac);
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
        let outline = if on_a { a } else { b };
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
            let edge_len = outline.edge(ei).length_lo();
            let sep = Margin::metered(fj - fi, InfSpeed::new(edge_len));
            // question-mark: not-a-search — an order needs every neighbouring pair apart.
            decide_positive(ChartRegionRead::CrossOrder, sep, band)
                .map_err(|e| ChartRegionError::Escalated(e.erased()))?;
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

    // Walk helper: push onto a piece the stretches of `outline` between
    // crossing `cur` and its boundary successor `nxt`, each by the corner it
    // starts at and the arc it runs along (cyclic; a wrap or an edge change
    // walks whole edges up to `nxt`'s own).
    type Walked<T> = (Vec<Point2<T>>, Vec<Option<OutlineArc<T>>>);
    let push_between = |piece: &mut Walked<T>,
                        outline: &Outline<T>,
                        cur: (usize, T, Point2<T>),
                        nxt: (usize, T, Point2<T>),
                        same_edge_forward: bool| {
        let mut push = |edge: OutlineEdge<T>| {
            piece.0.push(edge.from);
            piece.1.push(edge.arc);
        };
        let (leaves, stops) = (Some((cur.1, cur.2)), Some((nxt.1, nxt.2)));
        if same_edge_forward {
            push(outline.edge(cur.0).part(leaves, stops));
            return;
        }
        push(outline.edge(cur.0).part(leaves, None));
        let n = outline.corners().len();
        let mut e = cur.0;
        loop {
            e = (e + 1) % n;
            if e == nxt.0 {
                push(outline.edge(e).part(None, stops));
                break;
            }
            push(outline.edge(e));
        }
    };
    let on_a = |c: usize| (crossings[c].ai, crossings[c].ta, crossings[c].point);
    let on_b = |c: usize| (crossings[c].bi, crossings[c].tb, crossings[c].point);

    let mut used = vec![false; m];
    let mut pieces = Vec::new();
    let budget = 4 * (m + a.corners().len() + b.corners().len());
    let mut steps = 0usize;
    for &seed in &a_order {
        if used[seed] || !crossings[seed].entering {
            continue;
        }
        let mut piece: Walked<T> = (Vec::new(), Vec::new());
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
            let nxt = a_order[(pos_a[cur] + 1) % m];
            let wrap = pos_a[cur] + 1 == m;
            push_between(
                &mut piece,
                a,
                on_a(cur),
                on_a(nxt),
                !wrap && crossings[nxt].ai == crossings[cur].ai,
            );
            // The successor must be an EXIT; follow B from it.
            if crossings[nxt].entering || used[nxt] {
                return Err(ChartRegionError::Corrupt);
            }
            used[nxt] = true;
            let nxt2 = b_order[(pos_b[nxt] + 1) % m];
            let wrap_b = pos_b[nxt] + 1 == m;
            push_between(
                &mut piece,
                b,
                on_b(nxt),
                on_b(nxt2),
                !wrap_b && crossings[nxt2].bi == crossings[nxt].bi,
            );
            if nxt2 == seed {
                break; // the piece closed
            }
            cur = nxt2;
        }
        let piece = Outline::new(piece.0, piece.1);
        if piece.corners().len() < 3 && piece.is_straight() {
            return Err(ChartRegionError::Corrupt);
        }
        pieces.push(piece);
    }
    if used.iter().any(|u| !u) || pieces.is_empty() {
        return Err(ChartRegionError::Corrupt); // every crossing belongs to a piece
    }
    Ok(pieces)
}

/// One reading of [`shared_area`]'s question.
#[derive(Clone, Copy)]
enum AreaReading {
    /// The two outers matched under this rotation ([`matched_area`]).
    Match(usize),
    /// Whether the two outers' interiors meet ([`outline_apart`]).
    Outlines,
    /// The region walk ([`walked_area`]).
    Walk,
    /// The interior-witness rung ([`interior_witness`]).
    Witness,
    /// The edge pairs the outlines' reading left unread
    /// ([`outline_apart::every_pair_placed`]).
    Rest,
}

/// What a reading of [`shared_area`]'s question that does not answer it
/// leaves for the ones after it, and for the pair's refusal.
enum AreaReport {
    /// Nothing that a later reading of the pair goes by.
    Silent,
    /// It refused.
    Stopped(Box<ChartRegionError>),
    /// The outlines bound disjoint interiors and touch: no point is inside
    /// both faces.
    Touching,
    /// The outlines walk a run the same way: their interiors meet beside it,
    /// and not every pair of their edges is placed.
    Alike,
}

impl AreaReport {
    /// A reading's ending on `refusal`: undecided on a margin, unread on
    /// anything else.
    fn stopped(refusal: ChartRegionError) -> Ended<Self> {
        let ending = match refusal {
            ChartRegionError::Escalated(diag) => AttemptEnd::Undecided(diag),
            _ => AttemptEnd::Unread,
        };
        Ended {
            ending,
            report: Self::Stopped(Box::new(refusal)),
        }
    }

    /// A reading that ended on no refusal.
    fn unread(self) -> Ended<Self> {
        Ended {
            ending: AttemptEnd::Unread,
            report: self,
        }
    }

    /// Whether the reading refused on something another reading of the pair
    /// would meet too: a trim out of scale or corrupt, and not a boundary, a
    /// margin or a ray.
    fn ends_the_pair(&self) -> bool {
        matches!(self, Self::Stopped(refusal) if !matches!(
            **refusal,
            ChartRegionError::TouchingBoundary
                | ChartRegionError::Escalated(_)
                | ChartRegionError::RayExhausted
                | ChartRegionError::ArcUnread(_)
        ))
    }
}

/// The overlap verdict on two scaled faces (module docs). `same_face`
/// marks the degenerate self-query (one face against itself), whose
/// rings must not be double-subtracted.
///
/// **One question, read in turn** ([`read_in_turn_after`]). Every scalar
/// asks the same readings, and the pair's answer is recorded once, under
/// `ChartRegionRead::Shared`: positive for an area, zero for none. An escalation
/// is recorded only where no reading answers.
///
/// 1. The two outers matched under each rotation of their cycles.
/// 2. **The outlines** ([`outline_apart::interiors`]): whether the two
///    interiors are apart, touch or meet. This is the one reading that says
///    so. Apart is no area. Touching is the pair's refusal,
///    [`ChartRegionError::TouchingBoundary`], and nothing after it is asked:
///    no point is inside both faces, at any member of a box.
/// 3. The region walk, for an area it certifies, wherever the outlines are
///    not apart. It says nothing else. It cannot clip a run the two share, so
///    it is not asked past one walked the same way.
/// 4. The interior witness, where the caller holds one. It only ever turns a
///    refusal into a proof. Its trial points stand off the nominal corners,
///    so what it does not find is no claim about another member of a box.
///    It reads no order, so it is asked of an outer whose order its area
///    does not show ([`ScaledFace::ccw`]) too. Of the readings before it,
///    such a pair keeps the second's answer that the interiors are apart,
///    and is otherwise refused on the thin outer's own width.
/// 5. Where the outlines' reading stopped at a run walked the same way, the
///    pairs of edges after it: one that no reading places may be a lap that
///    some member of a box has, so it leaves the pair undecided.
///
/// Where the witness's schedule stopped short, that is the pair's refusal: a
/// fact about the work, not left standing under a name that says the overlap
/// is undecidably thin. Otherwise the refusal is the first a reading reports,
/// and a shared boundary where none does. A reading in band that an attempt
/// caught and did not report is recorded beside a shared boundary, and is not
/// the refusal: the census's same-side reading of two polygons goes on from a
/// shared boundary to the faces' own reading, and from an undecided one it does not
/// (`work/leafrecord/the-census-reads-whether-two-planar-faces-interiors-meet-beside-the-outline-rule.md`).
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn shared_area<T: geom_brep::ScalarLanes + Bounds>(
    a: &ScaledFace<T>,
    b: &ScaledFace<T>,
    same_face: bool,
    witness: Option<&dyn Fn() -> WitnessOutcome>,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    let rotations = if a.outer.corners().len() == b.outer.corners().len() {
        a.outer.corners().len()
    } else {
        0
    };
    // Of an outer whose order its area does not show, only the answer that no
    // order enters is taken: the outlines' that the interiors are apart.
    let unshown = [a, b].into_iter().find(|face| !face.ccw);
    let readings = (0..if unshown.is_none() { rotations } else { 0 })
        .map(AreaReading::Match)
        .chain([AreaReading::Outlines, AreaReading::Walk])
        .chain(witness.map(|_| AreaReading::Witness))
        .chain([AreaReading::Rest]);
    let read = read_in_turn_after(ChartRegionRead::Shared, readings, |reading, earlier| {
        let said = |yes: fn(&AreaReport) -> bool| earlier.any(|_, report| yes(report));
        let over = said(|r| matches!(r, AreaReport::Touching) || r.ends_the_pair());
        let silent = || Err(AreaReport::Silent.unread());
        Ok::<_, core::convert::Infallible>(match reading {
            AreaReading::Match(shift) => matched_area(a, b, shift, same_face, band),
            AreaReading::Outlines => match (outlines_area(&a.outer, &b.outer, band), unshown) {
                (Err(ended), Some(_)) if !matches!(ended.report, AreaReport::Stopped(_)) => {
                    silent()
                }
                (read, _) => read,
            },
            AreaReading::Walk if over || said(|r| matches!(r, AreaReport::Alike)) => silent(),
            // What the two share is no wider than the thin one, so its own
            // width is the refusal.
            AreaReading::Walk if let Some(thin) = unshown => {
                match shared_width(thin.outer_measures(), (a, b), same_face, band) {
                    Ok(()) => silent(),
                    Err(diag) => Err(AreaReport::stopped(ChartRegionError::Escalated(diag))),
                }
            }
            AreaReading::Walk => match walked_area(a, b, same_face, band) {
                Ok(()) => Ok(Sign::Positive),
                Err(WalkStop::NoCrossing) => silent(),
                Err(WalkStop::Refused(refusal)) => Err(AreaReport::stopped(refusal)),
            },
            AreaReading::Witness => match witness.filter(|_| !over).map(|w| w()) {
                Some(WitnessOutcome::Certified) => Ok(Sign::Positive),
                Some(WitnessOutcome::SegmentCapExceeded { segments }) => Err(AreaReport::stopped(
                    ChartRegionError::WitnessSegmentCapExceeded { segments },
                )),
                Some(WitnessOutcome::CellCapExceeded { segments, cells }) => {
                    Err(AreaReport::stopped(
                        ChartRegionError::WitnessCellCapExceeded { segments, cells },
                    ))
                }
                Some(WitnessOutcome::Declined) | None => silent(),
            },
            AreaReading::Rest if said(|r| matches!(r, AreaReport::Alike)) => {
                match outline_apart::every_pair_placed(&a.outer, &b.outer, band) {
                    Ok(()) => silent(),
                    Err(why) => Err(AreaReport::stopped(unplaced(why))),
                }
            }
            AreaReading::Rest => silent(),
        })
    });
    let unanswered = match read {
        Ok(Ok(Sign::Positive)) => return Ok(ChartOverlap::PositiveArea),
        Ok(Ok(Sign::Zero | Sign::Negative)) => return Ok(ChartOverlap::Empty),
        Ok(Err(unanswered)) => unanswered,
        Err(never) => match never {},
    };
    // reader_door: refusal — every reading of the pair is behind the door; the reports choose the refusal's words
    let mut refusals: Vec<ChartRegionError> = unanswered
        .into_attempts()
        .into_iter()
        .filter_map(|(_, report)| match report {
            AreaReport::Stopped(refusal) => Some(*refusal),
            _ => None,
        })
        .collect();
    if refusals.is_empty() {
        return Err(ChartRegionError::TouchingBoundary);
    }
    let capped = refusals.iter().position(|r| {
        matches!(
            r,
            ChartRegionError::WitnessSegmentCapExceeded { .. }
                | ChartRegionError::WitnessCellCapExceeded { .. }
        )
    });
    Err(refusals.swap_remove(capped.unwrap_or(0)))
}

/// What the two outers say of [`shared_area`]'s question: no area where
/// their interiors are apart and they do not touch, and otherwise how they
/// stand, for the readings after.
fn outlines_area<T: geom_brep::ScalarLanes>(
    a: &Outline<T>,
    b: &Outline<T>,
    band: Band,
) -> Result<Sign, Ended<AreaReport>> {
    let middle = |outline: &Outline<T>, q| {
        point_in_outline(outline, q, band).map(|at| match at {
            PolyContainment::In => Middle::Inside,
            PolyContainment::Out => Middle::Outside,
            PolyContainment::OnBoundary => Middle::OnBoundary,
        })
    };
    let read = edge_lengths(a)
        .and_then(|_| edge_lengths(b))
        .and_then(|_| outline_apart::interiors((a, b), middle, unplaced, band));
    Err(match read {
        Ok(Interiors::Disjoint { touching: false }) => return Ok(Sign::Zero),
        Ok(Interiors::Disjoint { touching: true }) => AreaReport::Touching.unread(),
        Ok(Interiors::Alike) => AreaReport::Alike.unread(),
        // How much they share, if anything, is for the readings after to
        // certify, whether the outlines are proved to meet or are not.
        Ok(Interiors::Meet | Interiors::Unproven) => AreaReport::Silent.unread(),
        Err(refusal) => AreaReport::stopped(refusal),
    })
}

/// [`shared_area`] of two regions with no interior witness to read.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
#[cfg(test)]
fn overlap_of_regions<T: geom_brep::ScalarLanes + Bounds>(
    a: &ScaledFace<T>,
    b: &ScaledFace<T>,
    same_face: bool,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    shared_area(a, b, same_face, None, band)
}

/// Why the region walk ([`walked_area`]) certifies no area.
enum WalkStop {
    /// The boundaries cross nowhere and neither outer holds the other. How
    /// the two stand is the outlines' to say ([`outlines_area`]).
    NoCrossing,
    /// It refused.
    Refused(ChartRegionError),
}

/// **The region walk**: whether it certifies an area the two faces share, and
/// nothing else. The area is the one the two outers' crossings cut out, or that
/// of the one inside the other.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn walked_area<T: geom_brep::ScalarLanes + Bounds>(
    a: &ScaledFace<T>,
    b: &ScaledFace<T>,
    same_face: bool,
    band: Band,
) -> Result<(), WalkStop> {
    let crossings = outline_crossings(&a.outer, &b.outer, band).map_err(WalkStop::Refused)?;
    let pieces = if crossings.is_empty() {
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
        let ab = outline_relation(&a.outer, &b.outer, band).map_err(WalkStop::Refused)?;
        let ba = outline_relation(&b.outer, &a.outer, band).map_err(WalkStop::Refused)?;
        match (ab, ba) {
            // Containment either way. Both arms hold only for
            // coincident regions, where the two measures agree, so
            // the precedence between them is not a choice.
            (Some(PolyContainment::In), _) => a.outer_measures(), // A ⊆ B
            (_, Some(PolyContainment::In)) => b.outer_measures(), // B ⊆ A
            // Definitely disjoint, said by both descriptions.
            (Some(_), Some(_)) => return Err(WalkStop::NoCrossing),
            // Defense-in-depth (union fix U3), stated as the
            // invariant it is: a polygon with no definite vertex
            // against the other, at ZERO proper crossings, cannot
            // occur without a `ChartRegionRead::CrossSpan` Zero having
            // refused first (three adversarial witness
            // constructions all hit TouchingBoundary at the
            // crossing rows). If the arm is ever reached, the pair
            // is a touching configuration — never Empty.
            (None, _) | (_, None) => {
                return Err(WalkStop::Refused(ChartRegionError::TouchingBoundary));
            }
        }
    } else {
        let pieces =
            shared_pieces(&a.outer, &b.outer, &crossings, band).map_err(WalkStop::Refused)?;
        let mut sum_2a = T::zero();
        let mut sum_p = T::zero();
        for piece in &pieces {
            let (p2a, pp) = piece.measures();
            sum_2a = sum_2a + p2a;
            sum_p = sum_p + pp;
        }
        (sum_2a, sum_p)
    };
    shared_width(pieces, (a, b), same_face, band)
        .map_err(|diag| WalkStop::Refused(ChartRegionError::Escalated(diag)))
}

/// `(2A, P)` of a shared region, less the rings of both faces.
fn less_rings<T: Decide>(
    (pieces_2a, pieces_p): (T, T),
    (a, b): (&ScaledFace<T>, &ScaledFace<T>),
    same_face: bool,
) -> (T, T) {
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
    (net_2a, tot_p)
}

/// **The area gate** (`ChartRegionRead::Area`): a shared region of twice the
/// area `pieces_2a` and boundary `pieces_p`, less both faces' rings, has a
/// definitely positive mean width.
fn shared_width<T: Decide>(
    pieces: (T, T),
    faces: (&ScaledFace<T>, &ScaledFace<T>),
    same_face: bool,
    band: Band,
) -> Result<(), Indeterminate> {
    let (net_2a, tot_p) = less_rings(pieces, faces, same_face);
    // The area margin: `over_lever(2A, P)` — the intersection
    // region's MEAN WIDTH in metres. The dimensional argument has one
    // home, `Margin::over_lever`'s door: `2A/P` is the width of the
    // constant-width strip with this area and boundary length.
    // `net_2a` IS the shoelace sum, not half of it, so the divisor is
    // the FULL perimeter.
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
    decide_positive(ChartRegionRead::Area, area_margin, band)
        .map_err(geom_core::decision::Escalation::erased)
}

/// The uniform relation of outline `of`'s region to outline `to`'s,
/// valid only when their boundaries have no proper crossing: the
/// first definite vertex verdict in cycle order (D9), `None` when
/// every vertex sits on `to`'s boundary.
///
/// Every vertex off `to`'s boundary reads the one relation where the
/// boundaries do not cross, so a vertex read in band is kept by its
/// standing ([`ChartRegionError::refusal`]) and a later definite vertex
/// answers. That is a premise about the input, not a theorem of the
/// rule, so the ladder climbs under [`geom_core::ladder::Answering::First`] (a kept vertex
/// ahead stays live on the record).
fn outline_relation<T: geom_brep::ScalarLanes>(
    of: &Outline<T>,
    to: &Outline<T>,
    band: Band,
) -> Result<Option<PolyContainment>, ChartRegionError> {
    use geom_core::ladder::{Answering, Rung, climb};
    climb(Answering::First, of.corners(), |v| {
        match point_in_outline(to, *v, band) {
            Ok(PolyContainment::OnBoundary) => Rung::Passes,
            Ok(verdict) => Rung::Answers(Ok(verdict)),
            Err(e) => Rung::refused(e, ChartRegionError::refusal, Err),
        }
    })
    .into_reading()
    .and_then(|answer| answer.transpose())
}

/// The walk's readings asked of bare polygons, as the rows below state them.
#[cfg(test)]
mod of_polygons {
    use super::*;

    /// An outline, or the corners of a straight one.
    pub(super) trait Traced<T: Decide> {
        fn traced(&self) -> Outline<T>;
    }
    impl<T: Decide> Traced<T> for Outline<T> {
        fn traced(&self) -> Self {
            self.clone()
        }
    }
    impl<T: Decide> Traced<T> for Vec<Point2<T>> {
        fn traced(&self) -> Outline<T> {
            Outline::straight(self.clone())
        }
    }
    impl<T: Decide, const N: usize> Traced<T> for [Point2<T>; N] {
        fn traced(&self) -> Outline<T> {
            Outline::straight(self.to_vec())
        }
    }

    pub(super) fn loop_measures<T: Decide>(of: &impl Traced<T>) -> (T, T) {
        of.traced().measures()
    }

    pub(super) fn point_in_polygon<T: geom_brep::ScalarLanes>(
        of: &impl Traced<T>,
        q: Point2<T>,
        band: Band,
    ) -> Result<PolyContainment, ChartRegionError> {
        point_in_outline(&of.traced(), q, band)
    }

    pub(super) fn proper_crossings<T: geom::StoresFoot>(
        a: &impl Traced<T>,
        b: &impl Traced<T>,
        band: Band,
    ) -> Result<Vec<Crossing<T>>, ChartRegionError> {
        outline_crossings(&a.traced(), &b.traced(), band)
    }

    // bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
    pub(super) fn intersection_pieces<T: Decide + Bounds>(
        a: &impl Traced<T>,
        b: &impl Traced<T>,
        crossings: &[Crossing<T>],
        band: Band,
    ) -> Result<Vec<Outline<T>>, ChartRegionError> {
        shared_pieces(&a.traced(), &b.traced(), crossings, band)
    }
}
#[cfg(test)]
use of_polygons::{intersection_pieces, loop_measures, point_in_polygon, proper_crossings};

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[path = "chart_region_r2_probes.rs"]
mod r2_probes;

#[cfg(test)]
#[path = "chart_region_arc_rows.rs"]
mod arc_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[path = "chart_region_order_rows.rs"]
mod order_rows;

/// [`surface_bits_equal`] on cones: what one is held by is data like any
/// other.
#[cfg(test)]
mod cone_identity_rows {
    use geom::{Cone, ConeSlope, Frame, Radius, Surface};
    use geom_core::{Point3, Tol, Vec3};

    use super::surface_bits_equal;

    /// **Two cones read as one only where they are held alike**: the cone of
    /// slope 1 with its apex at the origin is not the one with radius 1
    /// there, in either order, and neither is the one with radius 2. Red
    /// where the data of an apex and of a circle pair one place apart.
    #[test]
    fn two_cones_held_unalike_do_not_read_bit_identical() {
        let at = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let slope = ConeSlope::fixture(1.0);
        let circle = |r: f64| Cone::at_circle(at, Radius::fixture(r, Tol::witness()), slope);
        let cones = [Cone::at_apex(at, slope), circle(1.0), circle(2.0)].map(Surface::Cone);
        for (i, a) in cones.iter().enumerate() {
            for (j, b) in cones.iter().enumerate() {
                assert_eq!(surface_bits_equal(a, b), i == j, "{a:?} and {b:?}");
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[path = "chart_region_far_fold_rows.rs"]
mod far_fold_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod seam_fuzz;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Tol;
    use geom_core::{Point3, Vec3};

    /// **Only an image on a coordinate line takes its joint as its
    /// entry**: a rim (a harmonic row) enters at the joint it is handed; a
    /// tilted section's sinusoid, handed a joint all the same, is no
    /// straight segment and refuses, as it does with none.
    ///
    /// Red under an entry that takes the joint whatever the image
    /// ("sinusoid").
    #[test]
    fn only_an_image_on_a_coordinate_line_enters_at_its_joint() {
        use geom_brep::{Channel, Pcurve};
        let joint = Some(Point2::new(0.25, 0.75));
        let rim = Pcurve::Harmonic {
            u: Channel::Angle {
                phase: 0.5,
                winding: 1,
            },
            v: Channel::constant(0.75),
        };
        assert_eq!(
            pcurve_entry(&rim, (0.0, 1.0), true, joint).map(|p| (p.x, p.y)),
            Ok((0.25, 0.75)),
            "a rim enters at its joint"
        );
        let section = Pcurve::Harmonic {
            u: Channel::Angle {
                phase: 0.5,
                winding: 1,
            },
            v: Channel::Free {
                c: 0.75,
                a: 0.25,
                b: 0.0,
                l: 0.0,
            },
        };
        assert!(
            pcurve_entry(&section, (0.0, 1.0), true, joint).is_err(),
            "sinusoid: a curve is no segment, joint or none"
        );
    }

    pub(super) fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// One sample of every variant kind, through a `match` with no
    /// wildcard, so an arm added without a sample here is a compile
    /// error rather than a row that never runs.
    pub(super) fn sample(kind: ChartRegionErrorKind) -> ChartRegionError {
        let diag = Indeterminate {
            margin: geom_core::MarginDiag::value(5e-9),
            band: band(),
            predicate: ChartRegionRead::Area.erased(),
            terminal_sliver: false,
        };
        match kind {
            ChartRegionErrorKind::ChartDivergence => {
                ChartRegionError::ChartDivergence { detail: "same-key" }
            }
            ChartRegionErrorKind::NonPlanarTrim => ChartRegionError::NonPlanarTrim {
                face: FaceKey::default(),
                half_edge: HalfEdgeKey::default(),
                what: "a Harmonic image",
            },
            ChartRegionErrorKind::TrimOffFace => ChartRegionError::TrimOffFace {
                face: FaceKey::default(),
                half_edge: HalfEdgeKey::default(),
                read: geom_brep::IncidenceRead::AtPose(geom_core::MarginDiag::value(4e-10)),
            },
            ChartRegionErrorKind::MissingCache => ChartRegionError::MissingCache {
                half_edge: HalfEdgeKey::default(),
            },
            ChartRegionErrorKind::ArmUnbounded => ChartRegionError::ArmUnbounded { chart: "cone" },
            ChartRegionErrorKind::SeamBranch => ChartRegionError::SeamBranch {
                seam: SeamChannel::AboutAxis,
            },
            ChartRegionErrorKind::RestOfSurface => ChartRegionError::RestOfSurface {
                face: FaceKey::default(),
            },
            ChartRegionErrorKind::LoopWinds => ChartRegionError::LoopWinds {
                face: FaceKey::default(),
                r#loop: LoopKey::default(),
            },
            ChartRegionErrorKind::PeriodFold => ChartRegionError::PeriodFold,
            ChartRegionErrorKind::CarrierTilt => ChartRegionError::CarrierTilt,
            ChartRegionErrorKind::TouchingBoundary => ChartRegionError::TouchingBoundary,
            ChartRegionErrorKind::DegenerateLoop => ChartRegionError::DegenerateLoop {
                face: FaceKey::default(),
            },
            ChartRegionErrorKind::SenseInverted => ChartRegionError::SenseInverted {
                face: FaceKey::default(),
            },
            ChartRegionErrorKind::ShortLoop => ChartRegionError::ShortLoop {
                face: FaceKey::default(),
                r#loop: LoopKey::default(),
                vertices: 2,
            },
            ChartRegionErrorKind::NoOutline => ChartRegionError::NoOutline(crate::NoOutline {
                face: FaceKey::default(),
                r#loop: LoopKey::default(),
                vertex: crate::entity::VertexKey::default(),
                undescribed: None,
            }),
            ChartRegionErrorKind::Escalated => ChartRegionError::Escalated(diag),
            ChartRegionErrorKind::RayExhausted => ChartRegionError::RayExhausted,
            ChartRegionErrorKind::ArcUnread => {
                use geom_brep::curve_pair::{MeetFault, MeetUnread};
                let ran_out = MeetFault::Unwalked(geom::PieceWalkRefusal::Exhausted);
                ChartRegionError::ArcUnread(MeetUnread::of(ran_out).unwrap())
            }
            ChartRegionErrorKind::WitnessSegmentCapExceeded => {
                ChartRegionError::WitnessSegmentCapExceeded {
                    segments: WITNESS_SEGMENT_CAP + 1,
                }
            }
            ChartRegionErrorKind::WitnessCellCapExceeded => {
                ChartRegionError::WitnessCellCapExceeded {
                    segments: WITNESS_SEGMENT_CAP,
                    cells: WITNESS_CELL_CAP,
                }
            }
            ChartRegionErrorKind::EdgeScale => ChartRegionError::EdgeScale,
            ChartRegionErrorKind::FaceUncovered => ChartRegionError::FaceUncovered(
                crate::cover::FaceUncovered::of_carrier(geom::cover::Uncovered::new(
                    geom::cover::Entity::Surface(geom::SurfaceKind::Plane),
                    geom::cover::Unknown::Unbounded,
                )),
            ),
            ChartRegionErrorKind::PendingFace => ChartRegionError::PendingFace {
                face: FaceKey::default(),
            },
            ChartRegionErrorKind::Corrupt => ChartRegionError::Corrupt,
        }
    }

    /// [`ChartRegionError::refusal`] by its `[failure.taxonomy]` rows (QML
    /// T4), over every variant ([`sample`]): the expected standing is a
    /// `match` with no wildcard, so changing a standing, or adding a
    /// variant without stating one here, goes red.
    #[test]
    fn a_chart_region_refusal_stands_by_its_row() {
        use geom_core::ladder::{Aborts, Refusal};
        for kind in <ChartRegionErrorKind as strum::IntoEnumIterator>::iter() {
            let e = sample(kind);
            let want = match kind {
                ChartRegionErrorKind::Escalated => match e {
                    ChartRegionError::Escalated(diag) => Ok(Refusal::Margin(diag)),
                    _ => unreachable!("the sample is its kind"),
                },
                ChartRegionErrorKind::RayExhausted
                | ChartRegionErrorKind::TouchingBoundary
                | ChartRegionErrorKind::PeriodFold
                | ChartRegionErrorKind::DegenerateLoop
                | ChartRegionErrorKind::TrimOffFace => Ok(Refusal::InBand),
                ChartRegionErrorKind::ArcUnread => Ok(Refusal::Unsettled),
                ChartRegionErrorKind::ChartDivergence
                | ChartRegionErrorKind::NonPlanarTrim
                | ChartRegionErrorKind::ArmUnbounded
                | ChartRegionErrorKind::SeamBranch
                | ChartRegionErrorKind::LoopWinds
                | ChartRegionErrorKind::RestOfSurface
                | ChartRegionErrorKind::WitnessSegmentCapExceeded
                | ChartRegionErrorKind::WitnessCellCapExceeded
                | ChartRegionErrorKind::EdgeScale
                | ChartRegionErrorKind::FaceUncovered => Ok(Refusal::Limit),
                ChartRegionErrorKind::NoOutline => Ok(crate::live::LONE_LOOP_REFUSAL),
                ChartRegionErrorKind::MissingCache
                | ChartRegionErrorKind::CarrierTilt
                | ChartRegionErrorKind::PendingFace
                | ChartRegionErrorKind::SenseInverted
                | ChartRegionErrorKind::Corrupt
                | ChartRegionErrorKind::ShortLoop => Err(Aborts),
            };
            assert_eq!(e.refusal(), want, "{kind:?}");
        }
    }

    /// **A plane trim's incidence refusal stands by its read**: an
    /// undecided read by its margin, a read at a pose in band, a decided
    /// miss an abort. Red if [`ChartRegionError::TrimOffFace`] stands as
    /// one class whatever its read.
    #[test]
    fn a_trim_off_its_face_stands_by_its_read() {
        use geom_core::ladder::{Aborts, Refusal};
        let diag = Indeterminate {
            margin: geom_core::MarginDiag::value(5e-10),
            band: band(),
            predicate: geom_brep::ChartIncidence::Plane.erased(),
            terminal_sliver: false,
        };
        let trim = |read| ChartRegionError::TrimOffFace {
            face: FaceKey::default(),
            half_edge: HalfEdgeKey::default(),
            read,
        };
        let rows = [
            (
                geom_brep::IncidenceRead::Undecided(diag),
                Ok(Refusal::Margin(diag)),
            ),
            (
                geom_brep::IncidenceRead::AtPose(geom_core::MarginDiag::value(4e-10)),
                Ok(Refusal::InBand),
            ),
            (geom_brep::IncidenceRead::Off(None), Err(Aborts)),
            (
                geom_brep::IncidenceRead::Off(Some(geom_core::MarginDiag::value(0.5))),
                Err(Aborts),
            ),
        ];
        for (read, want) in rows {
            assert_eq!(trim(read).refusal(), want, "{read:?}");
        }
    }

    /// **A trim off its plane ends by the door that reads it**: a
    /// definite miss names the kernel at a build and the kernel or the
    /// file at rest, and its `Display` names neither. Red if the region
    /// query's refusal ends at one door for every reader.
    #[test]
    fn a_trim_off_its_face_ends_by_the_readers_door() {
        use geom_brep::recourse::Reading;
        let off = ChartRegionError::TrimOffFace {
            face: FaceKey::default(),
            half_edge: HalfEdgeKey::default(),
            read: geom_brep::IncidenceRead::Off(None),
        };
        let (build, rest) = (off.render(Reading::Build), off.render(Reading::AtRest));
        assert!(
            build.ends_with(geom_core::KERNEL_DEFECT_ENDING),
            "a build names the kernel: {build}"
        );
        assert!(
            rest.ends_with(geom_core::KERNEL_OR_FILE_DEFECT_ENDING),
            "at rest the kernel or the file: {rest}"
        );
        let payload = off.to_string();
        assert!(
            !payload.contains(geom_core::KERNEL_DEFECT_ENDING)
                && !payload.contains(geom_core::KERNEL_OR_FILE_DEFECT_ENDING),
            "the payload names no culprit: {payload}"
        );
    }

    /// **A poisoned overlap decision ends in the build's defect ending**
    /// (D4 ¶1 (i)): no declaration or move makes an unreadable margin
    /// readable. A margin that was read keeps the coincidence menu.
    #[test]
    fn a_poisoned_overlap_escalation_ends_in_the_defect_ending() {
        let diag = |margin| Indeterminate {
            margin,
            band: band(),
            predicate: ChartRegionRead::CylinderAxisSense.erased(),
            terminal_sliver: false,
        };
        let poisoned = ChartRegionError::Escalated(diag(geom_core::MarginDiag::INVALID));
        let text = poisoned.render(geom_brep::recourse::Reading::AtRest);
        assert!(
            text.ends_with(&format!(". {}", geom_core::KERNEL_DEFECT_ENDING)),
            "{text}"
        );
        assert!(!text.contains("declare"), "{text}");
        let in_band = ChartRegionError::Escalated(diag(geom_core::MarginDiag::value(5e-9)));
        assert!(
            in_band
                .render(geom_brep::recourse::Reading::AtRest)
                .contains(geom_core::COINCIDENCE_RECOURSE),
            "{in_band_at}",
            in_band_at = in_band.render(geom_brep::recourse::Reading::AtRest)
        );
    }

    /// **A ray read in band is set aside, and a later ray answers.**
    /// The square's right side carries a vertex `3e-9` off the `+x` ray
    /// line from its centre — in the band of the first schedule member's
    /// `ChartRegionRead::Side` row — and `+y` reads the centre inside.
    #[test]
    fn a_ray_read_in_band_is_set_aside_and_a_later_ray_answers() {
        let poly = [
            Point2::new(0.0, 0.0),
            Point2::new(2.0, 0.0),
            Point2::new(2.0, 1.0 + 3e-9),
            Point2::new(2.0, 2.0),
            Point2::new(0.0, 2.0),
        ];
        let q = Point2::new(1.0, 1.0);
        let first = ray_walk::ray_verdict(
            &poly,
            q,
            Vec2::new(1.0, 0.0),
            Vec2::new(0.0, 1.0),
            &ROWS,
            band(),
        );
        assert!(first.is_err(), "the first ray reads in band: {first:?}");
        assert_eq!(point_in_polygon(&poly, q, band()), Ok(PolyContainment::In));
        assert_eq!(
            point_in_polygon(&poly, Point2::new(3.0, 1.0), band()),
            Ok(PolyContainment::Out)
        );
    }

    /// **`ChartRegionError`'s header claim, made enforceable.** The
    /// enum's doc says *"every arm names its recourse"*, and NINE of
    /// the thirteen did not — they stated a condition and stopped.
    /// (Nine, not the eight a reading by eye found: `NonPlanarTrim`
    /// ends on the exclusion it names and never says what to do about
    /// it, and this row is what noticed.)
    /// Nothing noticed, because the CENSUS was appending a blanket
    /// recourse of its own to every one of them, which is the
    /// compensation that let the claim go unmet and that named the
    /// wrong repair for the arms it did not describe.
    ///
    /// **This is a floor, not a proof.** A vocabulary check cannot
    /// tell a recourse from a sentence containing a verb, and a new
    /// arm whose recourse uses a word not on this list fails it
    /// honestly — extend the list in the same change. What it does
    /// catch is the case that actually happened: an arm added with no
    /// second clause at all.
    #[test]
    fn every_chart_region_arm_names_a_recourse() {
        const RECOURSE_VERBS: &[&str] = &[
            "give",
            "re-seat",
            "move",
            "bring",
            "repair",
            "restrict",
            "complete",
            "drop",
            "simplify",
            "rebuild",
            "split",
            "read",
            "replay",
            "re-describe",
            "re-fit",
            "report",
            "lower",
            "separate",
            "declare",
            "rescale",
        ];
        let arms: Vec<_> = <ChartRegionErrorKind as strum::IntoEnumIterator>::iter()
            .map(sample)
            .collect();
        for arm in &arms {
            let msg = arm.render(geom_brep::recourse::Reading::AtRest);
            // `Escalated` delegates to `Indeterminate`, whose Display
            // ends in the shared coincidence recourse — it is covered
            // by the carrier and not by a clause of its own.
            if matches!(arm, ChartRegionError::Escalated(_)) {
                assert!(msg.contains(geom_core::COINCIDENCE_RECOURSE), "{msg}");
                continue;
            }
            // A reading not built has no act to name, and says so.
            if matches!(arm, ChartRegionError::LoopWinds { .. }) {
                assert!(msg.ends_with(geom_core::NOT_YET_ENDING), "{msg}");
                continue;
            }
            let lower = msg.to_lowercase();
            assert!(
                RECOURSE_VERBS.iter().any(|v| lower.contains(v)),
                "no recourse in: {msg}"
            );
        }
    }

    /// Each witness-cap face's text names its own cap. The variants
    /// and payloads are the walk's, pinned where the walk reaches them
    /// (`r2p5_segment_cap_exhausts_on_a_fat_decidable_overlap`,
    /// `r2p7_cell_cap_is_reachable_inside_the_segment_cap`); this row
    /// checks only that the two texts do not trade levers.
    #[test]
    fn each_witness_cap_refusal_names_its_own_cap() {
        let segment = ChartRegionError::WitnessSegmentCapExceeded {
            segments: WITNESS_SEGMENT_CAP + 1,
        }
        .render(geom_brep::recourse::Reading::AtRest);
        let cell = ChartRegionError::WitnessCellCapExceeded {
            segments: WITNESS_SEGMENT_CAP,
            cells: WITNESS_CELL_CAP,
        }
        .render(geom_brep::recourse::Reading::AtRest);
        let names = |msg: &str, cap: &str, n: usize| msg.contains(&format!("{cap} cap of {n}"));
        assert!(
            names(&segment, "segment", WITNESS_SEGMENT_CAP)
                && !segment.contains("cell cap")
                && names(&cell, "cell", WITNESS_CELL_CAP)
                && !cell.contains("segment cap"),
            "segment face: {segment}\ncell face: {cell}"
        );
    }

    /// Exact coordinate equality (Point2 carries no PartialEq).
    fn assert_pt(p: Point2<f64>, x: f64, y: f64) {
        assert!(
            p.x == x && p.y == y,
            "expected ({x}, {y}), got ({}, {})",
            p.x,
            p.y
        );
    }

    /// CCW axis-aligned rectangle polygon.
    pub(super) fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Point2<f64>> {
        vec![
            Point2::new(x0, y0),
            Point2::new(x1, y0),
            Point2::new(x1, y1),
            Point2::new(x0, y1),
        ]
    }

    /// A `ScaledFace` from raw polygons (already metred), rings by
    /// their measures.
    pub(super) fn face_of(outer: Vec<Point2<f64>>, rings: &[Vec<Point2<f64>>]) -> ScaledFace<f64> {
        face_in(&outer, rings)
    }

    /// [`face_of`] at the lane `T`, its polygons lifted from `f64`.
    pub(super) fn face_in<T: Decide>(
        outer: &[Point2<f64>],
        rings: &[Vec<Point2<f64>>],
    ) -> ScaledFace<T> {
        assert!(
            loop_measures(&outer.to_vec()).0 > 0.0,
            "test polygons are CCW"
        );
        let lift = |poly: &[Point2<f64>]| -> Vec<Point2<T>> {
            poly.iter()
                .map(|p| Point2::new(T::from_f64(p.x), T::from_f64(p.y)))
                .collect()
        };
        let outer = lift(outer);
        let (outer_2a, outer_p) = loop_measures(&outer);
        ScaledFace {
            outer: Outline::straight(outer),
            outer_2a,
            outer_p,
            ccw: true,
            rings: rings
                .iter()
                .map(|r| {
                    let (a2, p) = loop_measures(&lift(r));
                    (a2.abs(), p)
                })
                .collect(),
        }
    }

    /// The escalation `got` carries, which must be a gate's rejection of
    /// `sign` under `predicate` on a reading of `kind`. The payload must
    /// tell the decided verdict, not an in-band one.
    pub(super) fn gate_rejected(
        what: &str,
        got: Result<ChartOverlap, ChartRegionError>,
        predicate: geom_core::Predicate,
        sign: Sign,
        kind: geom_core::MarginKind,
    ) {
        let Err(ChartRegionError::Escalated(diag)) = got else {
            panic!("{what}: a gate's rejection escalates, got {got:?}")
        };
        assert_eq!(diag.predicate, predicate, "{what}");
        assert_eq!(
            diag.margin.rejected_sign(),
            Some(sign),
            "{what}: the refusal names the decided sign"
        );
        assert_eq!(diag.margin.kind(), kind, "{what}: the lane's own reading");
        let text = diag.payload().to_string();
        let placed = match sign {
            Sign::Zero => text.contains("within the zero band"),
            Sign::Positive | Sign::Negative => {
                text.contains("past the ambiguity band")
                    && text.contains("a decided sign this decision cannot use")
            }
        };
        assert!(
            placed && !text.contains("inside the ambiguity band"),
            "{what}: a decided {sign:?} reads as decided, not in band: {text}"
        );
    }

    // ------------------------------------------------------------------
    // MATE-5: the full-wrap band fast path's pieces (the public-door
    // rows live in `tests/mate5_cyl_eps_rung.rs` and the census's own
    // rows; no euler constructor mints a seam-doubled full-period wall
    // at test level, so the band arm is pinned here at its unit seams).
    // ------------------------------------------------------------------

    /// A full-period chart rectangle: seam at `u0`, span exactly τ.
    fn wrap_rect(u0: f64, v0: f64, v1: f64) -> Vec<Point2<f64>> {
        rect(u0, v0, u0 + core::f64::consts::TAU, v1)
    }

    /// [`wrap_band`] round a cylinder of radius `r`.
    fn cyl_band(
        face: &FaceUv<f64>,
        r: f64,
        band: Band,
    ) -> Result<Option<(f64, f64)>, ChartRegionError> {
        let (channel, period, (inf, _)) = round_cylinder(r);
        let wall = wrap_band(face, channel, period, (inf, SupSpeed::new(r)), band)?;
        Ok(wall.map(|wall| wall.sides))
    }

    /// [`band_overlap`] round a cylinder of radius `r`.
    fn cyl_bands(
        (a, b): (&FaceUv<f64>, &FaceUv<f64>),
        (ba, bb): ((f64, f64), (f64, f64)),
        r: f64,
        band: Band,
    ) -> Result<ChartOverlap, ChartRegionError> {
        let (channel, period, arms) = round_cylinder(r);
        band_overlap(a, b, ba, bb, channel, period, arms, band)
    }

    /// The band is the corners' own values, never their bits re-entered
    /// as constants: built at `Sym<f64>` with the seam and the band's
    /// ends as parameters, the returned `v` ends re-value with the
    /// parameters, and the full-period span discharges as a theorem.
    #[test]
    fn the_wrap_band_keeps_its_corners_in_t() {
        use geom_core::sym::revalue::revalue;
        use geom_core::sym::with_session;
        use geom_core::{ParamSymbol, Real, Sym, SymBudget};
        type S = Sym<f64>;
        let (seam, lo, hi) = (
            ParamSymbol::new(1),
            ParamSymbol::new(2),
            ParamSymbol::new(3),
        );
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let (revalued, counts) = with_session(budget, || {
            let u0 = S::from_f64(0.3) + S::param(seam, 0.0);
            let u1 = u0 + S::tau();
            let v0 = S::param(lo, 0.0);
            let v1 = S::from_f64(1.0) + S::param(hi, 0.0);
            let corners = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)].map(|(u, v)| Point2::new(u, v));
            let (b0, b1) = full_wrap(corners, S::from_f64(2.0), band())
                .unwrap()
                .expect("a full-period rectangle is a band");
            let at = |s: ParamSymbol| Some(if s == hi { 0.125 } else { 0.0625 });
            (revalue(b0.node(), &at), revalue(b1.node(), &at))
        });
        assert_eq!(
            revalued,
            (Some(0.0625), Some(1.125)),
            "the band's ends are the corners' expressions, re-valued at the moved parameters"
        );
        assert_eq!(
            counts.symbolic, 1,
            "the span (u0 + τ) − u0 − τ is the zero polynomial in the seam parameter"
        );
    }

    #[test]
    fn mate5_wrap_band_reads_structure_and_meters_the_span() {
        let r = 2.0;
        // A full-period rectangle reads as a band.
        let got = cyl_band(&uv(wrap_rect(0.3, 0.0, 1.0), vec![]), r, band()).unwrap();
        assert_eq!(got, Some((0.0, 1.0)));
        // An arc rectangle (span < τ) is the general walk's ground.
        assert_eq!(
            cyl_band(&uv(rect(0.0, 0.0, 3.0, 1.0), vec![]), r, band()).unwrap(),
            None
        );
        // A five-vertex full-span polygon is NOT a band (a v-notch
        // breaks azimuth invariance) — structure, not span, decides.
        let tau = core::f64::consts::TAU;
        let notched = vec![
            Point2::new(0.0, 0.0),
            Point2::new(tau, 0.0),
            Point2::new(tau, 1.0),
            Point2::new(tau * 0.5, 0.4),
            Point2::new(0.0, 1.0),
        ];
        assert_eq!(cyl_band(&uv(notched, vec![]), r, band()).unwrap(), None);
        // A near-full span INSIDE the band escalates typed — neither
        // silently a band nor silently a window.
        let sliver = rect(0.0, 0.0, tau - 2e-9, 1.0);
        assert!(matches!(
            cyl_band(&uv(sliver, vec![]), r, band()),
            Err(ChartRegionError::Escalated(_))
        ));
    }

    #[test]
    fn mate5_band_overlap_is_three_outcome_and_seam_blind() {
        let r = 1.5;
        // Misaligned seams, overlapping axial bands: the whole point
        // of the fast path — no fold, no seam gate, a certified
        // positive.
        let a = uv(wrap_rect(0.3, 0.0, 1.0), vec![]);
        let b = uv(wrap_rect(4.4, 0.4, 0.8), vec![]);
        let (ba, bb) = (
            cyl_band(&a, r, band()).unwrap().unwrap(),
            cyl_band(&b, r, band()).unwrap().unwrap(),
        );
        assert_eq!(
            cyl_bands((&a, &b), (ba, bb), r, band()).unwrap(),
            ChartOverlap::PositiveArea
        );
        // Definitely disjoint axial bands: the certified Empty — the
        // Refuted arm's currency.
        let c = uv(wrap_rect(4.4, 2.0, 2.5), vec![]);
        let bc = cyl_band(&c, r, band()).unwrap().unwrap();
        assert_eq!(
            cyl_bands((&a, &c), (ba, bc), r, band()).unwrap(),
            ChartOverlap::Empty
        );
        // Rim-sharing bands: an exact-zero axial overlap is a touch,
        // not an area verdict in either direction.
        let d = uv(wrap_rect(4.4, 1.0, 1.5), vec![]);
        let bd = cyl_band(&d, r, band()).unwrap().unwrap();
        assert!(matches!(
            cyl_bands((&a, &d), (ba, bd), r, band()),
            Err(ChartRegionError::TouchingBoundary)
        ));
        // A ring swallowing the thin overlap: the conservative
        // deduction drives the mean width definitely negative, and the
        // positive gate refuses that sign — never a false positive,
        // never an Empty.
        let thin = uv(wrap_rect(4.4, 0.999, 1.2), vec![]);
        let bt = cyl_band(&thin, r, band()).unwrap().unwrap();
        let ringed = uv(wrap_rect(0.3, 0.0, 1.0), vec![rect(0.1, 0.99, 6.1, 1.0)]);
        gate_rejected(
            "a ring swallowing the band",
            cyl_bands((&ringed, &thin), (ba, bt), r, band()),
            ChartRegionRead::CylinderBandArea.erased(),
            Sign::Negative,
            geom_core::MarginKind::Value,
        );
    }

    // ------------------------------------------------------------------
    // The planar-inventory gate (item 1): structure read as structure.
    // ------------------------------------------------------------------

    #[test]
    fn iso_line_and_iso_arc_entry_points_are_exact() {
        let line = geom_brep::Pcurve::IsoLine {
            line: geom_brep::ChartLine::column(0.25),
            at0: 0.0,
            rate: 1.0,
        };
        assert_pt(
            pcurve_entry(&line, (0.0, 2.0), true, None).unwrap(),
            0.25,
            0.0,
        );
        assert_pt(
            pcurve_entry(&line, (0.0, 2.0), false, None).unwrap(),
            0.25,
            2.0,
        );
        // Read in a loop's lift, an iso image enters at the joint the lift
        // hands in (a corner's meet), whatever its own map reads there.
        assert_pt(
            pcurve_entry(&line, (0.0, 2.0), true, Some(Point2::new(0.25, -0.125))).unwrap(),
            0.25,
            -0.125,
        );

        let arc = geom_brep::Pcurve::IsoArc {
            line: geom_brep::ChartLine::row(1.0),
            g0: 0.0,
            gd: 1.0,
            t0: 0.0,
            angle: core::f64::consts::FRAC_PI_2,
            breaks: geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            ends: Box::default(),
        };
        // The UV image is a straight segment of its row by variant;
        // read outside a lift, an end is the image's own value there.
        let quarter = core::f64::consts::FRAC_PI_2;
        assert_pt(
            pcurve_entry(&arc, (0.0, quarter), true, None).unwrap(),
            0.0,
            1.0,
        );
        let whole = pcurve_entry(&arc, (0.0, quarter), false, None).unwrap();
        assert!(
            (whole.x - 1.0).abs() < 1e-15 && whole.y == 1.0,
            "the whole arc's own map ends at its segment's end: {whole:?}"
        );
        // A span covering part of the arc (a split rim's child) ends
        // where the image is at its parameter: on one sub-arc of a
        // quarter turn, `g(π/4)` is the Bézier midpoint, `½`.
        let half = core::f64::consts::FRAC_PI_4;
        assert_pt(
            pcurve_entry(&arc, (0.0, half), false, None).unwrap(),
            0.5,
            1.0,
        );
        assert_pt(
            pcurve_entry(&arc, (half, quarter), true, None).unwrap(),
            0.5,
            1.0,
        );
        let end = pcurve_entry(&arc, (half, quarter), false, None).unwrap();
        assert!(
            (end.x - 1.0).abs() < 1e-15 && end.y == 1.0,
            "the child ending at the arc's end ends at its corner: {end:?}"
        );
    }

    #[test]
    fn zero_trig_harmonic_passes_and_sinusoid_refuses() {
        let linear = geom_brep::Pcurve::free_harmonic(
            Point2::new(0.0, 0.5),
            Vec2::zero(),
            Vec2::zero(),
            Vec2::new(1.0, 0.0),
        );
        assert_pt(
            pcurve_entry(&linear, (0.0, 3.0), true, None).unwrap(),
            0.0,
            0.5,
        );

        // The tilted-cut class: an alive sin channel refuses typed.
        let sinusoid = geom_brep::Pcurve::free_harmonic(
            Point2::new(0.0, 0.5),
            Vec2::zero(),
            Vec2::new(0.0, 0.3),
            Vec2::new(1.0, 0.0),
        );
        assert!(pcurve_entry(&sinusoid, (0.0, 3.0), true, None).is_err());
    }

    #[test]
    fn a_numerically_almost_zero_trig_channel_refuses_typed() {
        // The C6 statement with teeth: 1e-300 is NOT a structural
        // zero, and no scalar zero-test on T may decide otherwise.
        let nearly = geom_brep::Pcurve::free_harmonic(
            Point2::new(0.0, 0.5),
            Vec2::new(0.0, 1e-300),
            Vec2::zero(),
            Vec2::new(1.0, 0.0),
        );
        assert!(pcurve_entry(&nearly, (0.0, 3.0), true, None).is_err());
    }

    // ------------------------------------------------------------------
    // 2-D containment (item 3): the ported ray-parity trilean.
    // ------------------------------------------------------------------

    #[test]
    fn point_in_polygon_square_verdicts() {
        let sq = rect(0.0, 0.0, 1.0, 1.0);
        assert_eq!(
            point_in_polygon(&sq, Point2::new(0.5, 0.5), band()).unwrap(),
            PolyContainment::In
        );
        assert_eq!(
            point_in_polygon(&sq, Point2::new(1.5, 0.5), band()).unwrap(),
            PolyContainment::Out
        );
        assert_eq!(
            point_in_polygon(&sq, Point2::new(1.0, 0.5), band()).unwrap(),
            PolyContainment::OnBoundary
        );
        assert_eq!(
            point_in_polygon(&sq, Point2::new(1.0, 1.0), band()).unwrap(),
            PolyContainment::OnBoundary
        );
    }

    #[test]
    fn point_in_polygon_nonconvex() {
        // A CCW "U": the notch interior is OUT despite the bounding
        // box saying otherwise.
        let u = vec![
            Point2::new(0.0, 0.0),
            Point2::new(3.0, 0.0),
            Point2::new(3.0, 2.0),
            Point2::new(2.0, 2.0),
            Point2::new(2.0, 0.5),
            Point2::new(1.0, 0.5),
            Point2::new(1.0, 2.0),
            Point2::new(0.0, 2.0),
        ];
        assert_eq!(
            point_in_polygon(&u, Point2::new(1.5, 1.0), band()).unwrap(),
            PolyContainment::Out
        );
        assert_eq!(
            point_in_polygon(&u, Point2::new(0.5, 1.0), band()).unwrap(),
            PolyContainment::In
        );
    }

    // ------------------------------------------------------------------
    // Crossing + clipping (item 3) and the area margin (item 4).
    // ------------------------------------------------------------------

    #[test]
    fn overlapping_squares_cross_and_clip_to_the_exact_intersection() {
        let a = rect(0.0, 0.0, 1.0, 1.0);
        let b = rect(0.5, 0.5, 1.5, 1.5);
        let crossings = proper_crossings(&a, &b, band()).unwrap();
        assert_eq!(crossings.len(), 2);
        let pieces = intersection_pieces(&a, &b, &crossings, band()).unwrap();
        assert_eq!(pieces.len(), 1);
        let (a2, p) = loop_measures(&pieces[0]);
        assert!((a2 - 0.5).abs() < 1e-12, "2A of the 0.5×0.5 overlap");
        assert!((p - 2.0).abs() < 1e-12, "perimeter of the overlap");
    }

    /// What `proper_crossings` answers for the pair `a`, `b` scaled by
    /// `k`, as a class: the crossing count, or the refusal's variant.
    fn crossing_class<T: geom_brep::ScalarLanes>(
        k: f64,
        a: [(f64, f64); 2],
        b: [(f64, f64); 2],
    ) -> String {
        let at = |(x, y): (f64, f64)| Point2::new(T::from_f64(x * k), T::from_f64(y * k));
        let (a, b) = (a.map(at).to_vec(), b.map(at).to_vec());
        match proper_crossings(&a, &b, band()) {
            Ok(c) => format!("Ok({})", c.len()),
            Err(ChartRegionError::Escalated(_)) => "Escalated".into(),
            Err(e) => format!("{e:?}"),
        }
    }

    /// A shared collinear span, by scale and by scalar. Where the band
    /// resolves it, it touches; past either end of the format the
    /// edge-length question refuses before any rung reads it; below the
    /// band (1e-160) the whole pair is one point at ε and shares no
    /// span. Scaled by 1e199 this pair once returned `Ok(0)`, with the
    /// collinear lane's `r̂` collapsed to zero: the edge question now
    /// refuses first, so the site no longer leans on `normalize`'s
    /// prescale at either end. At the interval scalar the underflowed
    /// lengths still enclose the true ones, so the rungs escalate on
    /// them instead.
    #[test]
    fn a_shared_collinear_span_touches_or_refuses_its_scale() {
        let (a, b) = ([(0.0, 0.0), (2.0, 0.0)], [(1.0, 0.0), (3.0, 0.0)]);
        for (k, point, interval) in [
            (1.0, "TouchingBoundary", "TouchingBoundary"),
            (1e150, "TouchingBoundary", "TouchingBoundary"),
            (1e199, "EdgeScale", "EdgeScale"),
            (1e300, "EdgeScale", "EdgeScale"),
            (1e-160, "Ok(0)", "Ok(0)"),
            (1e-170, "EdgeScale", "Escalated"),
            (1e-300, "EdgeScale", "Escalated"),
        ] {
            assert_eq!(crossing_class::<f64>(k, a, b), point, "f64 at {k:e}");
            assert_eq!(
                crossing_class::<geom_core::Interval>(k, a, b),
                interval,
                "Interval at {k:e}"
            );
        }
    }

    /// An edge whose length overflows refuses before any rung levers by
    /// it: an `∞` lever divides a finite height to an exact Zero, which
    /// read a pair 1 m apart, and a pair crossing at a shallow angle, as
    /// collinear and overlapping. At 1e150 the same shapes decide, at
    /// both scalars.
    #[test]
    fn an_overflowed_edge_refuses_rather_than_zeroing_its_heights() {
        let a = [(0.0, 0.0), (2.0, 0.0)];
        for (what, b, decided) in [
            ("1 m apart", [(1.0, 1e-150), (3.0, 1e-150)], "Ok(0)"),
            ("shallow crossing", [(0.5, -1e-150), (2.5, 1e-150)], "Ok(4)"),
        ] {
            assert_eq!(crossing_class::<f64>(1e150, a, b), decided, "{what}, f64");
            assert_eq!(
                crossing_class::<geom_core::Interval>(1e150, a, b),
                decided,
                "{what}, Interval"
            );
            let far = b.map(|(x, y)| (x, y * 1e-49));
            assert_eq!(
                crossing_class::<f64>(1e199, a, far),
                "EdgeScale",
                "{what}, f64"
            );
            assert_eq!(
                crossing_class::<geom_core::Interval>(1e199, a, far),
                "EdgeScale",
                "{what}, Interval"
            );
        }
    }

    #[test]
    fn a_bar_through_a_u_clips_to_two_pieces() {
        // The U from above ∩ a horizontal bar across both prongs.
        let u = vec![
            Point2::new(0.0, 0.0),
            Point2::new(3.0, 0.0),
            Point2::new(3.0, 2.0),
            Point2::new(2.0, 2.0),
            Point2::new(2.0, 0.5),
            Point2::new(1.0, 0.5),
            Point2::new(1.0, 2.0),
            Point2::new(0.0, 2.0),
        ];
        let bar = rect(-0.5, 1.0, 3.5, 1.5);
        let crossings = proper_crossings(&u, &bar, band()).unwrap();
        // Each of the four vertical U edges (x = 0, 1, 2, 3) crosses
        // both bar edges (y = 1 and y = 1.5).
        assert_eq!(crossings.len(), 8);
        let pieces = intersection_pieces(&u, &bar, &crossings, band()).unwrap();
        assert_eq!(pieces.len(), 2, "one piece per prong");
        let total: f64 = pieces.iter().map(|p| loop_measures(p).0).sum();
        assert!((total - 2.0 * 1.0).abs() < 1e-12, "2A = 2 × (1 × 0.5)");
    }

    #[test]
    fn overlap_positive_disjoint_empty() {
        let a = face_of(rect(0.0, 0.0, 2.0, 2.0), &[]);
        let b = face_of(rect(1.0, 1.0, 3.0, 3.0), &[]);
        assert_eq!(
            overlap_of_regions(&a, &b, false, band()).unwrap(),
            ChartOverlap::PositiveArea
        );
        let c = face_of(rect(5.0, 5.0, 6.0, 6.0), &[]);
        assert_eq!(
            overlap_of_regions(&a, &c, false, band()).unwrap(),
            ChartOverlap::Empty
        );
        // Containment without crossings, both directions.
        let inner = face_of(rect(0.5, 0.5, 1.5, 1.5), &[]);
        assert_eq!(
            overlap_of_regions(&a, &inner, false, band()).unwrap(),
            ChartOverlap::PositiveArea
        );
        assert_eq!(
            overlap_of_regions(&inner, &a, false, band()).unwrap(),
            ChartOverlap::PositiveArea
        );
    }

    #[test]
    fn an_in_band_sliver_escalates_never_silent() {
        // Overlap strip width 3e-9: inside the (1e-9, 1e-8) band —
        // the three-outcome honesty acceptance row.
        let a = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
        let b = face_of(rect(1.0 - 3e-9, 0.0 - 0.3, 2.0, 1.3), &[]);
        match overlap_of_regions(&a, &b, false, band()) {
            Err(ChartRegionError::Escalated(_)) => {}
            other => panic!("a sliver must escalate, got {other:?}"),
        }
    }

    #[test]
    fn touching_boundaries_refuse_typed() {
        // Shared full edge (collinear overlap).
        let a = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
        let b = face_of(rect(1.0, 0.0, 2.0, 1.0), &[]);
        match overlap_of_regions(&a, &b, false, band()) {
            Err(ChartRegionError::TouchingBoundary) => {}
            other => panic!("edge-sharing pair must refuse typed, got {other:?}"),
        }
        // Corner touch (a crossing at a segment endpoint).
        let c = face_of(rect(1.0, 1.0, 2.0, 2.0), &[]);
        match overlap_of_regions(&a, &c, false, band()) {
            Err(ChartRegionError::TouchingBoundary) => {}
            other => panic!("corner-touching pair must refuse typed, got {other:?}"),
        }
    }

    #[test]
    fn identical_regions_certify_through_the_structural_fast_path() {
        // Bit-identical cycles under rotation: the rung-2 product.
        let a = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
        let rotated = vec![
            Point2::new(1.0, 0.0),
            Point2::new(1.0, 1.0),
            Point2::new(0.0, 1.0),
            Point2::new(0.0, 0.0),
        ];
        let b = face_of(rotated, &[]);
        assert_eq!(
            overlap_of_regions(&a, &b, false, band()).unwrap(),
            ChartOverlap::PositiveArea
        );
    }

    #[test]
    fn ring_deductions_are_conservative_not_false() {
        // A small hole leaves the positive claim standing…
        let holed = face_of(
            rect(0.0, 0.0, 3.0, 3.0),
            &[vec![
                Point2::new(1.2, 1.2),
                Point2::new(1.2, 1.4),
                Point2::new(1.4, 1.4),
                Point2::new(1.4, 1.2),
            ]],
        );
        let probe = face_of(rect(0.5, 0.5, 2.5, 2.5), &[]);
        assert_eq!(
            overlap_of_regions(&holed, &probe, false, band()).unwrap(),
            ChartOverlap::PositiveArea
        );
        // …and a hole that could swallow the overlap ESCALATES rather
        // than certifying either direction (the conservative
        // subtraction can only refuse, never bless falsely).
        let big_hole = face_of(
            rect(0.0, 0.0, 3.0, 3.0),
            &[vec![
                Point2::new(0.5, 0.5),
                Point2::new(0.5, 2.5),
                Point2::new(2.5, 2.5),
                Point2::new(2.5, 0.5),
            ]],
        );
        let inner = face_of(rect(1.0, 1.0, 2.0, 2.0), &[]);
        match overlap_of_regions(&big_hole, &inner, false, band()) {
            Err(ChartRegionError::Escalated(_)) => {}
            other => panic!("hole-threatened overlap must escalate, got {other:?}"),
        }
    }

    /// **A definite Negative area is refused as the verdict it is**, at
    /// both lanes: a hole that swallows the probe drives the conservative
    /// mean width to a sign the band decides, and the refusal is the
    /// positive gate's, tagged with that sign and carrying the lane's own
    /// reading — never an in-band reading, nor an enclosure's lower end
    /// labelled as a point value.
    #[test]
    fn a_swallowed_overlap_refuses_its_decided_negative_area_at_both_lanes() {
        let outer = rect(0.0, 0.0, 3.0, 3.0);
        let hole = vec![
            Point2::new(0.5, 0.5),
            Point2::new(0.5, 2.5),
            Point2::new(2.5, 2.5),
            Point2::new(2.5, 0.5),
        ];
        let inner = rect(1.0, 1.0, 2.0, 2.0);
        let holes = [hole];
        gate_rejected(
            "f64",
            overlap_of_regions(
                &face_in::<f64>(&outer, &holes),
                &face_in::<f64>(&inner, &[]),
                false,
                band(),
            ),
            ChartRegionRead::Area.erased(),
            Sign::Negative,
            geom_core::MarginKind::Value,
        );
        gate_rejected(
            "Interval",
            overlap_of_regions(
                &face_in::<geom_core::Interval>(&outer, &holes),
                &face_in::<geom_core::Interval>(&inner, &[]),
                false,
                band(),
            ),
            ChartRegionRead::Area.erased(),
            Sign::Negative,
            geom_core::MarginKind::Enclosure,
        );
    }

    /// **A pair smaller than the band decides its axis sense Zero**,
    /// and the nonzero gate refuses that sign. Here a unit patch is
    /// read against a band wider than the patch. Every carrier gate
    /// decides Zero, and so does the axis dot levered by the faces' reach.
    #[test]
    fn a_pair_inside_the_band_refuses_its_zero_axis_sense() {
        let twin = crate::pcurves::pole_slit_tests::cylinder_patch_below(0.0).unwrap();
        let (face, _) = twin.faces().next().unwrap();
        gate_rejected(
            "a patch inside a 10 m band",
            cylinder_pair_overlap(
                &twin,
                face,
                &twin,
                face,
                CarrierPremise::Decided(Facing::Opposite),
                Band::new(10.0, 100.0).unwrap(),
            ),
            ChartRegionRead::CylinderAxisSense.erased(),
            Sign::Zero,
            geom_core::MarginKind::Value,
        );
    }

    // ------------------------------------------------------------------
    // The seam-branch gate (item 5).
    // ------------------------------------------------------------------

    /// The canonical cylinder of `radius` these fixtures are charted
    /// on.
    fn cyl_surface(radius: f64) -> Surface<f64> {
        crate::test_support_fixtures::CylFrame::canonical(radius).surface(geom_core::Tol::witness())
    }

    pub(super) fn uv(outer: Vec<Point2<f64>>, rings: Vec<Vec<Point2<f64>>>) -> FaceUv<f64> {
        // The rows' polygons stand for faces whose edges' images lie on
        // coordinate lines wherever their corners do.
        let axis = |p: Point2<f64>, q: Point2<f64>| match (p.x == q.x, p.y == q.y) {
            (false, true) => Some(ChartAxis::V),
            (true, false) => Some(ChartAxis::U),
            _ => None,
        };
        let n = outer.len();
        let axes: Vec<_> = (0..n).map(|i| axis(outer[i], outer[(i + 1) % n])).collect();
        FaceUv {
            first_row: first_row(&axes),
            outer: Outline::straight(outer),
            rings: rings.into_iter().map(Outline::straight).collect(),
            sense: geom_brep::FaceSense::ALONG,
        }
    }

    fn oval_surface(a: f64, b: f64) -> Surface<f64> {
        Surface::EllipticCylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            section: geom::SectionAxes::fixture(a, b, geom_core::Tol::witness()),
        }
    }

    #[test]
    fn a_pair_a_period_apart_reads_its_copy_and_one_branch_reads_as_drawn() {
        let tau = core::f64::consts::TAU;
        let s = cyl_surface(1.0);
        let drawn = Ok((LoopSides::Inside, vec![[0, 0]]));
        // Loops a full period apart: B is read a period back.
        let a = uv(rect(0.0, 0.0, 1.0, 1.0), vec![]);
        let b = uv(rect(tau + 0.1, 0.0, tau + 1.0, 1.0), vec![]);
        for wall in [&s, &oval_surface(2.0, 0.5)] {
            assert_eq!(
                seam_gate(wall, &a, &b, band()),
                Ok((LoopSides::Inside, vec![[-1, 0]]))
            );
        }
        // Same branch: as drawn.
        let c = uv(rect(2.0, 0.0, 3.0, 1.0), vec![]);
        assert_eq!(seam_gate(&s, &a, &c, band()), drawn);
        // The exact full-wrap wall (span exactly τ) is ONE closed
        // branch, read as drawn on the Zero outcome, and with the copy a
        // turn on, which is near it.
        let full = uv(rect(0.0, 0.0, tau, 1.0), vec![]);
        let inner = uv(rect(1.0, 0.2, 2.0, 0.8), vec![]);
        assert_eq!(
            seam_gate(&s, &full, &inner, band()),
            Ok((LoopSides::Inside, vec![[0, 0], [1, 0]]))
        );
    }

    /// The pair at `T`, both orders, each read by [`overlap_of_uv`].
    // bounds: chart-region — M9-2 PR-1, carries the bound to the chart-region overlap predicate
    fn both_orders<T: geom_brep::ScalarLanes + Bounds>(
        surface: &Surface<T>,
        a: &FaceUv<f64>,
        b: &FaceUv<f64>,
        band: Band,
    ) -> [Result<ChartOverlap, ChartRegionError>; 2] {
        let lift = |f: &FaceUv<f64>| FaceUv {
            outer: Outline::straight(
                f.outer
                    .corners()
                    .iter()
                    .map(|p| Point2::new(T::from_f64(p.x), T::from_f64(p.y)))
                    .collect(),
            ),
            first_row: f.first_row,
            rings: vec![],
            sense: f.sense,
        };
        let (a, b) = (lift(a), lift(b));
        let (body_a, body_b) = (Body::<T>::new(), Body::<T>::new());
        let key = FaceKey::default();
        [(&a, &b), (&b, &a)]
            .map(|(x, y)| overlap_of_uv(&body_a, key, &body_b, key, surface, x, y, None, band))
    }

    /// **A touch across the seam refuses, in either order and on any
    /// branch.** On a cylinder of radius 1, A over `[0, 1]` against B
    /// ending where A starts a turn on (`[2 + τ, 2τ]`), or on the branch
    /// below (`[τ − 1, τ]`), or overlapping A across the seam by a strip a
    /// third of ε wide, on either branch; at `f64` and at `Interval`, at ε
    /// `1e-12` and `1e-6`. Red where only the first copy that fits a window
    /// with A is read: the copy that touches is then never read, and the
    /// pair is `Empty` in one order or both.
    #[test]
    fn a_touch_across_the_seam_refuses_in_either_order() {
        let tau = core::f64::consts::TAU;
        let f64_wall = cyl_surface(1.0);
        let interval_wall: Surface<geom_core::Interval> =
            f64_wall.fixture_at(geom_core::lift::Embed);
        let a = uv(rect(0.0, 0.0, 1.0, 1.0), vec![]);
        for eps in [1e-12, 1e-6] {
            let band = Band::linear_at(Tol::witness(), eps).unwrap();
            let strip = eps / 3.0;
            for (what, lo, hi) in [
                ("a turn on", 2.0 + tau, 2.0 * tau),
                ("as drawn", tau - 1.0, tau),
                ("a strip as drawn", tau - 1.0, tau + strip),
                ("a strip a turn on", 2.0 * tau - 1.0, 2.0 * tau + strip),
            ] {
                let b = uv(rect(lo, 0.0, hi, 1.0), vec![]);
                let touch = Err(ChartRegionError::TouchingBoundary);
                assert_eq!(
                    both_orders(&f64_wall, &a, &b, band),
                    [touch.clone(), touch.clone()],
                    "{what}, ε {eps}, f64"
                );
                assert_eq!(
                    both_orders(&interval_wall, &a, &b, band),
                    [touch.clone(), touch],
                    "{what}, ε {eps}, Interval"
                );
            }
        }
    }

    // ------------------------------------------------------------------
    // The red-then-green mutant (acceptance): a gate that let a
    // sinusoid Harmonic through would read its CHORD polygon and
    // certify a wrong verdict; the shipped gate refuses typed.
    // ------------------------------------------------------------------

    #[test]
    fn the_sinusoid_mutant_is_red_and_the_gate_is_green() {
        // The tilted-cut wall region on a cylinder chart (r = 1):
        // u ∈ [0, π], v from 0 up to 1 + 0.5·sin u. A mutant that
        // ignores the trig channels reads the top edge as the chord
        // v = 1 — i.e. the rectangle [0, π] × [0, 1].
        let mutant_a = face_of(rect(0.0, 0.0, core::f64::consts::PI, 1.0), &[]);
        // A probe region sitting wholly inside the sinusoid bulge,
        // wholly above the chord.
        let probe = face_of(rect(1.4, 1.2, 1.7, 1.4), &[]);
        // RED: the mutant answers definitely-disjoint…
        assert_eq!(
            overlap_of_regions(&mutant_a, &probe, false, band()).unwrap(),
            ChartOverlap::Empty
        );
        // …while an INSCRIBED polygonal subregion of the true region
        // (sin is concave on [0, π], so its chords lie below the
        // curve) already overlaps the probe with definite area — the
        // mutant's verdict is wrong, not merely weak.
        let top = |u: f64| 1.0 + 0.5 * u.sin();
        let inscribed = face_of(
            vec![
                Point2::new(0.0, 0.0),
                Point2::new(core::f64::consts::PI, 0.0),
                Point2::new(core::f64::consts::PI, 1.0),
                Point2::new(2.4, top(2.4)),
                Point2::new(1.8, top(1.8)),
                Point2::new(1.2, top(1.2)),
                Point2::new(0.6, top(0.6)),
                Point2::new(0.0, 1.0),
            ],
            &[],
        );
        assert_eq!(
            overlap_of_regions(&inscribed, &probe, false, band()).unwrap(),
            ChartOverlap::PositiveArea
        );
        // GREEN: the shipped inventory gate never lets the sinusoid
        // reach the machinery — the tilted-cut image refuses typed at
        // the variant gate (`pcurve_entry`), which is exactly the
        // exclusion the module docs name.
        let sinusoid = geom_brep::Pcurve::free_harmonic(
            Point2::new(0.0, 1.0),
            Vec2::zero(),
            Vec2::new(0.0, 0.5),
            Vec2::new(1.0, 0.0),
        );
        assert!(pcurve_entry(&sinusoid, (0.0, core::f64::consts::PI), true, None,).is_err());
    }

    // ------------------------------------------------------------------
    // Body-level rows: the euler-built planar sheets (derive-on-demand
    // affine images) and cylinder walls (stored minted caches).
    // ------------------------------------------------------------------

    use crate::euler::{FaceSurface, MefSite, MevSite};
    use crate::test_support_fixtures::unit_cyl_sheet;
    use geom::Curve3;
    use geom_brep::EdgeCurveSpec;

    /// The shared test plane: chart u = x, v = y (u_ref = x̂, normal =
    /// ẑ ⇒ v_ref = ẑ × x̂ = ŷ).
    pub(super) fn xy_plane() -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        }
    }

    /// Same plane LOCUS as [`xy_plane`], a different chart frame
    /// (`u_ref` rotated 90°).
    pub(super) fn xy_plane_rotated() -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_y()),
        }
    }

    /// Builds an open rectangular sheet (a pillow: the mef face is the
    /// rectangle, the mvfs seed face stays pending) whose mef
    /// face carries `surface`. Returns the rectangle face.
    ///
    /// `pub(super)`, with this module's other polygon and plane
    /// helpers, because the sibling test modules in this file and
    /// `r2_probes` build on the same vocabulary rather than keeping a
    /// copy each.
    ///
    /// **Its callers take a face KEY and a surface from it, not a
    /// polygon.** The chart-region rows hand the pipeline their own
    /// `uv` polygons beside the body, so the rectangle's corners are
    /// not what they measure: moving a corner, in plane or off it,
    /// leaves every one of them green. A row that means to assert on
    /// the sheet's own boundary has to read it back itself.
    pub(super) fn sheet(
        body: &mut Body<f64>,
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        surface: FaceSurface<f64>,
    ) -> FaceKey {
        let c = |x: f64, y: f64| Point3::new(x, y, 0.0);
        // Clockwise, so that the far side, the face returned, runs CCW.
        let (a, b, cc, d) = (c(x0, y0), c(x0, y1), c(x1, y1), c(x1, y0));
        let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
        let e_ab = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                b,
                Tol::witness(),
            )
            .unwrap();
        let e_bc = body
            .mev_line(
                MevSite::Fan {
                    he1: e_ab.he_minus,
                    he2: e_ab.he_minus,
                },
                cc,
                Tol::witness(),
            )
            .unwrap();
        let e_cd = body
            .mev_line(
                MevSite::Fan {
                    he1: e_bc.he_minus,
                    he2: e_bc.he_minus,
                },
                d,
                Tol::witness(),
            )
            .unwrap();
        let he_dc = body
            .find_half_edge(seed.face, e_cd.vertex, e_bc.vertex)
            .unwrap();
        body.mef(
            MefSite::Chords {
                he1: he_dc,
                he2: e_ab.he_plus,
            },
            EdgeCurveSpec::line_between(d, a),
            surface,
            Tol::witness(),
        )
        .unwrap()
        .face
    }

    #[test]
    fn at_rest_planar_sheets_share_a_key_and_certify_or_answer_empty() {
        // One body, two coplanar rectangle faces on ONE SurfaceKey —
        // the at-rest site. The plane chart is derive-on-demand (C4).
        let mut body = Body::<f64>::new();
        let f1 = sheet(
            &mut body,
            0.0,
            0.0,
            2.0,
            2.0,
            FaceSurface::New {
                surface: xy_plane(),
                sense: geom_brep::FaceSense::ALONG,
            },
        );
        let key = body.get_face(f1).unwrap().surface;
        let f2 = sheet(
            &mut body,
            1.0,
            1.0,
            3.0,
            3.0,
            FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
        );
        assert_eq!(
            chart_region_overlap(&body, f1, &body, f2, band()).unwrap(),
            ChartOverlap::PositiveArea
        );
        // Disjoint regions answer EMPTY — stale at the consumer.
        let f3 = sheet(
            &mut body,
            5.0,
            5.0,
            6.0,
            6.0,
            FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
        );
        assert_eq!(
            chart_region_overlap(&body, f1, &body, f3, band()).unwrap(),
            ChartOverlap::Empty
        );
        // The self-query matches itself with no gap.
        assert_eq!(
            chart_region_overlap(&body, f1, &body, f1, band()).unwrap(),
            ChartOverlap::PositiveArea
        );
    }

    #[test]
    fn bit_identical_charts_certify_and_divergent_ones_escalate() {
        let mut body_a = Body::<f64>::new();
        let fa = sheet(
            &mut body_a,
            0.0,
            0.0,
            2.0,
            2.0,
            FaceSurface::New {
                surface: xy_plane(),
                sense: geom_brep::FaceSense::ALONG,
            },
        );
        let mut body_b = Body::<f64>::new();
        let fb = sheet(
            &mut body_b,
            1.0,
            1.0,
            3.0,
            3.0,
            FaceSurface::New {
                surface: xy_plane(),
                sense: geom_brep::FaceSense::ALONG,
            },
        );

        // Two bit-identical descriptions in two arenas are one chart.
        assert_eq!(
            chart_region_overlap(&body_a, fa, &body_b, fb, band()).unwrap(),
            ChartOverlap::PositiveArea
        );

        // The same locus on a rotated chart frame: typed divergence.
        let mut body_c = Body::<f64>::new();
        let fc = sheet(
            &mut body_c,
            1.0,
            1.0,
            3.0,
            3.0,
            FaceSurface::New {
                surface: xy_plane_rotated(),
                sense: geom_brep::FaceSense::ALONG,
            },
        );
        match chart_region_overlap(&body_a, fa, &body_c, fc, band()) {
            Err(ChartRegionError::ChartDivergence { .. }) => {}
            other => panic!("divergent charts must escalate, got {other:?}"),
        }
    }

    // ------------------------------------------------------------------
    // Cylinder walls: stored minted caches, the (r, 1) arm lever, the
    // tilted-cut exclusion at body level.
    // ------------------------------------------------------------------

    #[test]
    fn cylinder_walls_overlap_through_the_radius_lever() {
        let mut body = Body::<f64>::new();
        let (w1, cyl) = unit_cyl_sheet(
            &mut body,
            None,
            (0.2, 1.6),
            (0.0, 1.0),
            geom_brep::FaceSense::ALONG,
            Tol::witness(),
        );
        let (w2, _) = unit_cyl_sheet(
            &mut body,
            Some(cyl),
            (1.0, 2.4),
            (0.3, 0.7),
            geom_brep::FaceSense::ALONG,
            Tol::witness(),
        );
        // Without minted caches a minting chart refuses (props.rs
        // posture) — plane charts are the only derive-on-demand lane.
        match chart_region_overlap(&body, w1, &body, w2, band()) {
            Err(ChartRegionError::MissingCache { .. }) => {}
            other => panic!("unminted cylinder faces must refuse, got {other:?}"),
        }
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
        assert_eq!(
            chart_region_overlap(&body, w1, &body, w2, band()).unwrap(),
            ChartOverlap::PositiveArea
        );
        // Disjoint azimuth ranges answer EMPTY.
        let (w3, _) = unit_cyl_sheet(
            &mut body,
            Some(cyl),
            (3.0, 4.0),
            (0.0, 1.0),
            geom_brep::FaceSense::ALONG,
            Tol::witness(),
        );
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
        assert_eq!(
            chart_region_overlap(&body, w1, &body, w3, band()).unwrap(),
            ChartOverlap::Empty
        );
    }

    #[test]
    fn the_tilted_cut_exclusion_is_typed_at_body_level() {
        // The honest exclusion, pinned: a wall whose stored cache is
        // the tilted-section SINUSOID (the F5 envelope discipline
        // moved to (u, v)) refuses typed — never a chord read.
        let mut body = Body::<f64>::new();
        let (wall, _) = unit_cyl_sheet(
            &mut body,
            None,
            (0.2, 1.6),
            (0.0, 1.0),
            geom_brep::FaceSense::ALONG,
            Tol::witness(),
        );
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();

        // The tilted section z = 0.4·x of the unit cylinder, as its
        // exact ellipse carrier, charted onto the cylinder: the
        // sinusoid Harmonic (pa's v channel = 0.4·cos t).
        let k: f64 = 0.4;
        let major_len = (1.0 + k.powi(2)).sqrt();
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::origin(),
                Vec3::new(-k, 0.0, 1.0).normalize(),
                Vec3::new(1.0, 0.0, k).normalize(),
            ),
            geom_core::Size::fixture(major_len),
            geom_core::Size::fixture(1.0),
        ));
        let surface = cyl_surface(1.0);
        let pcurve = geom_brep::chart_pcurve(&ellipse, &surface, band()).unwrap();
        let Some((_, pa, _, _)) = pcurve.harmonic_form() else {
            panic!("the tilted section charts to a Harmonic");
        };
        assert!(
            pa.y != 0.0,
            "the tilted section's v channel is a live cosine — the class the gate excludes"
        );
        let (t0, t1) = (0.2, 1.6);
        let cache = geom_brep::PcurveCache::certify(pcurve, t0, t1, &ellipse, &surface, band())
            .expect(
                "the sinusoid image itself certifies (C5 row) — the exclusion is the \
                         REGION machinery's, not the cache's",
            );
        // Plant it on the wall's bottom rim: the region query must
        // refuse typed at the inventory gate.
        let bottom_he = {
            let face_data = body.get_face(wall).unwrap();
            let crate::LoopBoundary::Cycle { first } =
                body.get_loop(face_data.outer).unwrap().boundary
            else {
                panic!("wall outer loop is a cycle");
            };
            body.loop_cycle(first).unwrap()[0]
        };
        body.pcurves.insert(bottom_he, cache);
        match chart_region_overlap(&body, wall, &body, wall, band()) {
            Err(ChartRegionError::NonPlanarTrim { .. }) => {}
            other => panic!("the tilted-cut class must refuse typed, got {other:?}"),
        }
    }

    #[test]
    fn the_arm_gate_certifies_an_inf_or_refuses_typed() {
        // Exact constant arms for plane and cylinder charts, which do
        // not move. Every other kind is a certified INF over the
        // pair's window — never a sup-arm pseudo-certificate — and
        // refuses typed exactly where that inf collapses.
        assert_eq!(
            arm_values(certified_arms(&xy_plane(), -1.0, 1.0, band())).unwrap(),
            (1.0, 1.0)
        );
        assert_eq!(
            arm_values(certified_arms(&cyl_surface(0.25), -1.0, 1.0, band())).unwrap(),
            (0.25, 1.0)
        );
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        // An elliptic wall's azimuth moves no slower than its shorter
        // semi-axis, whichever that is.
        for (a, b) in [(2.5, 0.25), (0.25, 2.5)] {
            assert_eq!(
                arm_values(certified_arms(&oval_surface(a, b), -1.0, 1.0, band())).unwrap(),
                (0.25, 1.0)
            );
        }
        // A window clear of the poles certifies `r·cos v_max`.
        let (arm_u, arm_v) = arm_values(certified_arms(&sphere, -0.5, 0.5, band())).unwrap();
        assert!((arm_u - 0.5_f64.cos()).abs() < 1e-15, "got {arm_u}");
        assert_eq!(arm_v, 1.0);
        // A pole-reaching window, and a net that is not finite, still
        // refuse typed.
        for (surface, v_hi, chart) in [
            (sphere, core::f64::consts::FRAC_PI_2, "sphere"),
            (crate::fixtures::poisoned_net(|_| true), 0.5, "NURBS"),
        ] {
            match arm_values(certified_arms(&surface, -0.5, v_hi, band())) {
                Err(ChartRegionError::ArmUnbounded { chart: c }) => assert_eq!(c, chart),
                other => panic!("{chart} must refuse the arm gate, got {other:?}"),
            }
        }
    }

    // ==================================================================
    // R1 blinded-review probes (branch kernel/m9-2a-r1-probes; review
    // evidence only, never for merge into the implementation branch).
    // ==================================================================
    mod r1_probes {
        use super::*;

        // ---- Claim 1: the structural inventory gate cannot be fooled.
        #[test]
        fn r1_near_zero_channels_refuse_at_every_magnitude() {
            for tiny in [1e-300, f64::MIN_POSITIVE, 5e-324, 1e-17, -1e-300] {
                for (pa, pb) in [
                    (Vec2::new(tiny, 0.0), Vec2::zero()),
                    (Vec2::new(0.0, tiny), Vec2::zero()),
                    (Vec2::zero(), Vec2::new(tiny, 0.0)),
                    (Vec2::zero(), Vec2::new(0.0, tiny)),
                ] {
                    let h = geom_brep::Pcurve::free_harmonic(
                        Point2::new(0.0, 0.0),
                        pa,
                        pb,
                        Vec2::new(1.0, 0.0),
                    );
                    assert!(
                        pcurve_entry(&h, (0.0, 1.0), true, None).is_err(),
                        "a {tiny:e} trig channel must refuse typed"
                    );
                }
            }
        }

        #[test]
        fn r1_negative_zero_is_the_zero_function_and_passes() {
            // -0.0 == 0.0 in value: the trig term is the exact zero
            // function, so admitting it is sound (structure, not bits).
            let h = geom_brep::Pcurve::free_harmonic(
                Point2::new(0.25, 0.5),
                Vec2::new(-0.0, 0.0),
                Vec2::new(0.0, -0.0),
                Vec2::new(1.0, 2.0),
            );
            assert_pt(pcurve_entry(&h, (0.5, 1.0), true, None).unwrap(), 0.75, 1.5);
        }

        // ---- Claim 2: the same-chart lane is airtight, its boundary
        // the descriptions' bits.
        #[test]
        fn r1_bit_equal_distinct_keys_on_one_body_share_a_chart() {
            let mut body = Body::<f64>::new();
            let f1 = sheet(
                &mut body,
                0.0,
                0.0,
                2.0,
                2.0,
                FaceSurface::New {
                    surface: xy_plane(),
                    sense: geom_brep::FaceSense::ALONG,
                },
            );
            let f2 = sheet(
                &mut body,
                1.0,
                1.0,
                3.0,
                3.0,
                FaceSurface::New {
                    surface: xy_plane(),
                    sense: geom_brep::FaceSense::ALONG,
                },
            );
            assert_eq!(
                chart_region_overlap(&body, f1, &body, f2, band()).unwrap(),
                ChartOverlap::PositiveArea,
                "bit-equal descriptions under distinct keys are one chart"
            );
        }

        #[test]
        fn r1_the_lane_reads_surface_bits() {
            // Value-DIFFERENT plane descriptions of one locus (u_ref x̂
            // vs ŷ) across two arenas: the lane reads the descriptions'
            // bits through the module's exact-bracket comparator, so
            // the pair refuses typed.
            let mut a = Body::<f64>::new();
            let fa = sheet(
                &mut a,
                0.0,
                0.0,
                2.0,
                2.0,
                FaceSurface::New {
                    surface: xy_plane(),
                    sense: geom_brep::FaceSense::ALONG,
                },
            );
            let mut b = Body::<f64>::new();
            let fb = sheet(
                &mut b,
                1.0,
                1.0,
                3.0,
                3.0,
                FaceSurface::New {
                    surface: xy_plane_rotated(),
                    sense: geom_brep::FaceSense::ALONG,
                },
            );
            match chart_region_overlap(&a, fa, &b, fb, band()) {
                Err(ChartRegionError::ChartDivergence { .. }) => {}
                other => panic!("value-different charts must diverge, got {other:?}"),
            }
        }

        // ---- Claims 3/4: dimensional honesty and the band biting.
        #[test]
        fn r1_mm_vs_metre_twins_verdicts_track_the_band_linearly() {
            // Every chart_region_* margin is metres: scaling geometry
            // AND band by s must preserve every verdict. A hidden m² or
            // dimensionless margin flips one of these at s = 1e±3.
            for s in [1e-3, 1.0, 1e3] {
                let band_s = Band::new(1e-9 * s, 1e-8 * s).unwrap();
                let a = face_of(rect(0.0, 0.0, 2.0 * s, 2.0 * s), &[]);
                let b = face_of(rect(1.0 * s, 1.0 * s, 3.0 * s, 3.0 * s), &[]);
                assert_eq!(
                    overlap_of_regions(&a, &b, false, band_s).unwrap(),
                    ChartOverlap::PositiveArea,
                    "positive at scale {s}"
                );
                let sliver = face_of(rect(2.0 * s - 3e-9 * s, -0.3 * s, 4.0 * s, 2.3 * s), &[]);
                match overlap_of_regions(&a, &sliver, false, band_s) {
                    Err(ChartRegionError::Escalated(_)) => {}
                    other => panic!("sliver at scale {s}: {other:?}"),
                }
                let disjoint = face_of(rect(5.0 * s, 5.0 * s, 6.0 * s, 6.0 * s), &[]);
                assert_eq!(
                    overlap_of_regions(&a, &disjoint, false, band_s).unwrap(),
                    ChartOverlap::Empty,
                    "empty at scale {s}"
                );
            }
        }

        #[test]
        fn r1_the_area_row_itself_is_three_outcome_under_band_mutation() {
            // A ring eating the region down to a 3e-9 mean width: every
            // boundary decision is definite (the outers match with
            // no gap), so the verdict is the AREA row's alone.
            let d = 3e-9;
            let holed = face_of(
                rect(0.0, 0.0, 2.0, 2.0),
                &[vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(0.0, 2.0 - d),
                    Point2::new(2.0 - d, 2.0 - d),
                    Point2::new(2.0 - d, 0.0),
                ]],
            );
            let probe = face_of(rect(0.0, 0.0, 2.0, 2.0), &[]);
            // In-band mean width: escalates.
            match overlap_of_regions(&holed, &probe, false, band()) {
                Err(ChartRegionError::Escalated(_)) => {}
                other => panic!("in-band net area must escalate, got {other:?}"),
            }
            // Tighter band: the same margin is definite — the row bites.
            let tight = Band::new(1e-12, 1e-11).unwrap();
            assert_eq!(
                overlap_of_regions(&holed, &probe, false, tight).unwrap(),
                ChartOverlap::PositiveArea
            );
        }

        #[test]
        fn r1_the_shipped_sliver_certifies_below_the_band_and_escalates_in_it() {
            let a = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
            let b = face_of(rect(1.0 - 3e-9, -0.3, 2.0, 1.3), &[]);
            let tight = Band::new(1e-11, 1e-10).unwrap();
            assert_eq!(
                overlap_of_regions(&a, &b, false, tight).unwrap(),
                ChartOverlap::PositiveArea
            );
            match overlap_of_regions(&a, &b, false, band()) {
                Err(ChartRegionError::Escalated(_)) => {}
                other => panic!("in-band sliver must escalate, got {other:?}"),
            }
        }

        // ---- Claim 5: the seam gate is metred by the azimuth arm.
        #[test]
        fn r1_the_radius_lever_meters_the_seam_row_three_ways() {
            let tau = core::f64::consts::TAU;
            // One face over a turn by 3e-12 rad, three radii: the excess
            // reads as 3e-15 m (the full wall, read on the copies near),
            // 3e-9 m (in band: undecided) and 3e-6 m (definitely over, so
            // no one turn draws it), purely through the r arm.
            let a = uv(rect(0.0, 0.0, 1e-3, 1.0), vec![]);
            let b = uv(rect(0.0, 0.0, tau + 3e-12, 1.0), vec![]);
            let gate = |radius: f64| seam_gate(&cyl_surface(radius), &a, &b, band());
            assert_eq!(gate(1e-3), Ok((LoopSides::Inside, vec![[-1, 0], [0, 0]])));
            assert!(
                matches!(gate(1000.0), Err(ChartRegionError::Escalated(_))),
                "{:?}",
                gate(1000.0)
            );
            assert_eq!(
                gate(1e6),
                Err(ChartRegionError::SeamBranch {
                    seam: SeamChannel::AboutAxis
                })
            );
        }

        // ---- Claim 7: adversarial clip-walk configurations.
        #[test]
        fn r1_shared_height_disjoint_rectangles_answer_empty() {
            // B's corners sit on A's edge LINES (the rectangle-corner
            // configuration): a Zero cross-span with a definite Negative
            // elsewhere must read as no-crossing — Negative-first — and
            // the collinear-disjoint lane must not refuse.
            let a = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
            let b = face_of(rect(2.0, 0.0, 3.0, 1.0), &[]);
            assert_eq!(
                overlap_of_regions(&a, &b, false, band()).unwrap(),
                ChartOverlap::Empty
            );
        }

        #[test]
        fn r1_a_rotated_square_clips_to_the_octagon() {
            let a = rect(-1.0, -1.0, 1.0, 1.0);
            let b = vec![
                Point2::new(1.5, 0.0),
                Point2::new(0.0, 1.5),
                Point2::new(-1.5, 0.0),
                Point2::new(0.0, -1.5),
            ];
            let crossings = proper_crossings(&a, &b, band()).unwrap();
            assert_eq!(crossings.len(), 8);
            let pieces = intersection_pieces(&a, &b, &crossings, band()).unwrap();
            assert_eq!(pieces.len(), 1, "one octagon piece");
            let (a2, _) = loop_measures(&pieces[0]);
            // 2A = 2·(4 − 4·0.125) = 7 exactly (dyadic coordinates).
            assert!((a2 - 7.0).abs() < 1e-12, "octagon 2A, got {a2}");
        }

        #[test]
        fn r1_a_degenerate_spike_overlap_escalates_never_silently() {
            // A 4e-9-wide needle penetrating 0.5 deep: every crossing
            // clearance is definite, the piece's mean width is in-band.
            let (w, x) = (2e-9, 0.5);
            let a = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
            let spike = face_of(
                vec![
                    Point2::new(x - w, -1.0),
                    Point2::new(x + w, -1.0),
                    Point2::new(x + w, 0.5),
                    Point2::new(x - w, 0.5),
                ],
                &[],
            );
            match overlap_of_regions(&a, &spike, false, band()) {
                Err(ChartRegionError::Escalated(_)) => {}
                other => panic!("spike overlap must escalate, got {other:?}"),
            }
        }

        /// Two crossings of one edge closer than the zero band: the
        /// sorted order's separation decides Zero, and the positive
        /// gate refuses it — the order is not certified.
        #[test]
        fn r1_crossings_inside_the_zero_band_refuse_their_order() {
            let (w, x) = (2e-10, 0.5);
            let a = face_of(rect(0.0, 0.0, 1.0, 1.0), &[]);
            let needle = face_of(
                vec![
                    Point2::new(x - w, -1.0),
                    Point2::new(x + w, -1.0),
                    Point2::new(x + w, 0.5),
                    Point2::new(x - w, 0.5),
                ],
                &[],
            );
            gate_rejected(
                "a needle narrower than the zero band",
                overlap_of_regions(&a, &needle, false, band()),
                ChartRegionRead::CrossOrder.erased(),
                Sign::Zero,
                geom_core::MarginKind::Value,
            );
        }

        #[test]
        fn r1_a_vertex_touch_on_an_edge_interior_refuses_typed() {
            let a = face_of(rect(0.0, 0.0, 2.0, 1.0), &[]);
            let t = face_of(
                vec![
                    Point2::new(0.5, -1.0),
                    Point2::new(1.5, -1.0),
                    Point2::new(1.0, 0.0),
                ],
                &[],
            );
            match overlap_of_regions(&a, &t, false, band()) {
                Err(ChartRegionError::TouchingBoundary) => {}
                other => panic!("apex-on-edge touch must refuse typed, got {other:?}"),
            }
        }

        #[test]
        fn r1_partial_collinear_edge_overlap_refuses_typed() {
            // Regions on opposite sides sharing a partial edge run.
            let a = face_of(rect(0.0, 0.0, 2.0, 1.0), &[]);
            let b = face_of(rect(1.0, -1.0, 3.0, 0.0), &[]);
            match overlap_of_regions(&a, &b, false, band()) {
                Err(ChartRegionError::TouchingBoundary) => {}
                other => panic!("partial shared edge must refuse typed, got {other:?}"),
            }
        }

        #[test]
        fn r1_a_repeated_vertex_polygon_never_answers_silently() {
            // A zero-length edge reaches proper_crossings ungated: its
            // parallel row is over_lever(0, 0) = NaN → MarginDiag::
            // Invalid → Escalated. Fail-loud, never a silent verdict.
            let dup = vec![
                Point2::new(0.0, 0.0),
                Point2::new(1.0, 0.0),
                Point2::new(1.0, 0.0),
                Point2::new(1.0, 1.0),
                Point2::new(0.0, 1.0),
            ];
            let a = face_of(dup, &[]);
            let b = face_of(rect(0.5, 0.5, 1.5, 1.5), &[]);
            match overlap_of_regions(&a, &b, false, band()) {
                Err(ChartRegionError::Escalated(_)) => {}
                other => panic!("degenerate edge must escalate, got {other:?}"),
            }
        }

        // ---- Claim 6: replay determinism (same inputs, same verdicts,
        // crossing walk included).
        #[test]
        fn r1_replay_is_bit_deterministic() {
            let a = face_of(rect(-1.0, -1.0, 1.0, 1.0), &[]);
            let b = face_of(
                vec![
                    Point2::new(1.5, 0.0),
                    Point2::new(0.0, 1.5),
                    Point2::new(-1.5, 0.0),
                    Point2::new(0.0, -1.5),
                ],
                &[],
            );
            let first = overlap_of_regions(&a, &b, false, band()).unwrap();
            for _ in 0..8 {
                assert_eq!(overlap_of_regions(&a, &b, false, band()).unwrap(), first);
            }
        }
    }

    /// **A vertex inside answers past a vertex in band**
    /// ([`outline_relation`], `First`, under its boundaries-do-not-cross
    /// premise). The unit square, and a polygon whose first vertex lies
    /// `5e-9` off the square's right edge (in band) and whose next vertex
    /// is inside: the relation is `In`. A first-refusal loop escalated at
    /// the first vertex.
    #[test]
    fn a_vertex_inside_answers_past_a_vertex_in_band() {
        let sq = rect(0.0, 0.0, 1.0, 1.0);
        let of = [
            Point2::new(1.0 + 5e-9, 0.5),
            Point2::new(0.5, 0.5),
            Point2::new(0.5, 0.25),
        ];
        assert!(
            matches!(
                point_in_polygon(&sq, of[0], band()),
                Err(ChartRegionError::Escalated(_))
            ),
            "the first vertex reads in band"
        );
        assert_eq!(
            outline_relation(
                &Outline::straight(of.to_vec()),
                &Outline::straight(sq.to_vec()),
                band()
            )
            .unwrap(),
            Some(PolyContainment::In)
        );
    }
}

/// The certified INF-arm rows: the per-kind lower stretch bounds the
/// positive-area lane meters by, and the direction each needs.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod inf_arms {
    use super::tests::{band, rect, sheet, uv, xy_plane};
    use super::{
        ChartOverlap, ChartRegionError, LoopSides, SeamChannel, arm_values, certified_arms,
        overlap_of_uv, pair_window, seam_gate,
    };
    use crate::body::Body;
    use crate::euler::FaceSurface;
    use geom::{NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Point3, Vec3};
    use std::sync::Arc;

    pub(super) fn sphere(radius: f64) -> Surface<f64> {
        Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        }
    }

    pub(super) fn cone(half_angle: f64) -> Surface<f64> {
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(half_angle),
        ))
    }

    pub(super) fn torus(major: f64, minor: f64) -> Surface<f64> {
        Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
        }
    }

    /// A bilinear chart on `[0, 1]²` mapping to the flat rectangle
    /// `[0, su] × [0, sv]`: `|S_u| = su`, `|S_v| = sv`, `S_u·S_v = 0`.
    /// At any scalar, the corners lifted componentwise from `f64`, so
    /// `inf_arms_interval` reads the same chart at `Interval`.
    pub(super) fn flat_chart<T: geom_core::spline::SpanLocate>(su: f64, sv: f64) -> Surface<T> {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let f = T::from_f64;
        let control = vec![
            Point3::new(f(0.0), f(0.0), f(0.0)),
            Point3::new(f(0.0), f(sv), f(0.0)),
            Point3::new(f(su), f(0.0), f(0.0)),
            Point3::new(f(su), f(sv), f(0.0)),
        ];
        Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                geom_core::spline::Knots::from(kv.clone()).fixture_at(geom_core::Real::from_f64),
                geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                control,
                vec![geom_core::Real::one(); 4],
            )
            .unwrap(),
        ))
    }

    /// A chart whose `u`-derivative net CROSSES ZERO — a wall with a
    /// fold. The middle column doubles back, so `S_u` vanishes
    /// somewhere and the honest `inf |S_u|` is 0.
    fn folded_chart() -> Surface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        // Columns at x = 0, 2, 0: the second u-difference is the
        // negation of the first.
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(2.0, 1.0, 0.0),
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
        ];
        Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                geom_core::spline::Knots::from(ku).fixture_at(geom_core::Real::from_f64),
                geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                control,
                vec![geom_core::Real::one(); 6],
            )
            .unwrap(),
        ))
    }

    /// A triangular ring of triangular section as a degree-1 net on
    /// `[0, 1]²`, closed in both channels.
    pub(super) fn closed_both_ways() -> Surface<f64> {
        let third = 1.0 / 3.0;
        let round = KnotVector::clamped(vec![0.0, 0.0, third, 2.0 * third, 1.0, 1.0], 1).unwrap();
        let ring = [(1.0, 0.0), (-0.5, 0.8), (-0.5, -0.8), (1.0, 0.0)];
        let control: Vec<_> = ring
            .iter()
            .flat_map(|&(x, y)| ring.map(|(c, z)| Point3::new(x * (4.0 + c), y * (4.0 + c), z)))
            .collect();
        let weights = vec![1.0; control.len()];
        let knots =
            || geom_core::spline::Knots::from(round.clone()).fixture_at(geom_core::Real::from_f64);
        Surface::Nurbs(Arc::new(
            NurbsSurface::new(knots(), knots(), control, weights).unwrap(),
        ))
    }

    /// A triangular tube as a degree-1 net on `[0, 1]²`, closed in `u`
    /// where `round_u` and in `v` otherwise, open in the other channel.
    pub(super) fn closed_net(round_u: bool) -> Surface<f64> {
        let third = 1.0 / 3.0;
        let round = KnotVector::clamped(vec![0.0, 0.0, third, 2.0 * third, 1.0, 1.0], 1).unwrap();
        let along = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let ring = [(1.0, 0.0), (-0.5, 0.8), (-0.5, -0.8), (1.0, 0.0)];
        let at = |(x, y): (f64, f64), z: f64| Point3::new(x, y, z);
        let (ku, kv, control) = if round_u {
            let net = ring
                .iter()
                .flat_map(|&c| [at(c, 0.0), at(c, 1.0)])
                .collect();
            (round, along, net)
        } else {
            let net = [0.0, 1.0]
                .iter()
                .flat_map(|&z| ring.map(|c| at(c, z)))
                .collect();
            (along, round, net)
        };
        let lift =
            |k: KnotVector| geom_core::spline::Knots::from(k).fixture_at(geom_core::Real::from_f64);
        Surface::Nurbs(Arc::new(
            NurbsSurface::new(lift(ku), lift(kv), control, vec![1.0; 8]).unwrap(),
        ))
    }

    /// The pipeline below the loop extraction on `a` and `b` drawn in
    /// `surface`'s chart. It needs a body and a face only for the loop keys
    /// its refusals name, so the cheapest well-formed sheet serves each.
    fn read_in(
        surface: &Surface<f64>,
        a: &super::FaceUv<f64>,
        b: &super::FaceUv<f64>,
    ) -> Result<ChartOverlap, ChartRegionError> {
        read_at(surface, a, b, band())
    }

    /// [`read_in`] at `band`.
    fn read_at(
        surface: &Surface<f64>,
        a: &super::FaceUv<f64>,
        b: &super::FaceUv<f64>,
        band: geom_core::Band,
    ) -> Result<ChartOverlap, ChartRegionError> {
        let carrier = || FaceSurface::New {
            surface: xy_plane(),
            sense: geom_brep::FaceSense::ALONG,
        };
        let (mut ba, mut bb) = (Body::<f64>::new(), Body::<f64>::new());
        let fa = sheet(&mut ba, 0.0, 0.0, 1.0, 1.0, carrier());
        let fb = sheet(&mut bb, 0.0, 0.0, 1.0, 1.0, carrier());
        overlap_of_uv(&ba, fa, &bb, fb, surface, a, b, None, band)
    }

    /// **The seam gate asks every channel its chart closes in, and no
    /// other, and reads a pair drawn across it on its copies.** One region
    /// drawn twice, its second copy one period on in the channel, is read on
    /// the copy moved back, and shares its own area; a hull of the period
    /// itself is read as drawn; the same excess in an open channel is a
    /// longer wall, read as drawn. A region nearly a period long against one
    /// across its seam is read on both copies: they share an area where one
    /// of them does, and none where both are apart. Red for a kind whose arm
    /// of [`super::wrapping_periods`] calls the channel open (the pair is
    /// then read as drawn, and apart) or an open one closed.
    #[test]
    fn a_pair_drawn_a_period_apart_is_read_on_its_copies_in_every_channel_that_closes() {
        let tau = core::f64::consts::TAU;
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let spindle = Surface::Spindle {
            frame,
            sheet: geom::SpindleSheet::fixture(0.5, 2.0, geom_core::Tol::witness()),
        };
        let cylinder = Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        // Each kind, the channels it closes in, and whether that makes it a
        // closed surface, where both sides of a loop are regions.
        let kinds = [
            ("plane", xy_plane(), [None, None], false),
            (
                "cylinder",
                cylinder,
                [Some((tau, SeamChannel::AboutAxis)), None],
                false,
            ),
            (
                "cone",
                cone(0.5),
                [Some((tau, SeamChannel::AboutAxis)), None],
                false,
            ),
            // The second channel of these two is an angle that does not
            // wrap: a window past its ends is the arm gate's to refuse.
            (
                "sphere",
                sphere(2.0),
                [Some((tau, SeamChannel::AboutAxis)), None],
                true,
            ),
            (
                "spindle",
                spindle,
                [Some((tau, SeamChannel::AboutAxis)), None],
                true,
            ),
            (
                "torus",
                torus(3.0, 1.0),
                [
                    Some((tau, SeamChannel::AboutAxis)),
                    Some((tau, SeamChannel::RoundTube)),
                ],
                true,
            ),
            (
                "a net closed in u",
                closed_net(true),
                [Some((1.0, SeamChannel::Spline)), None],
                false,
            ),
            (
                "a net closed in v",
                closed_net(false),
                [None, Some((1.0, SeamChannel::Spline))],
                false,
            ),
            (
                "a net closed both ways",
                closed_both_ways(),
                [Some((1.0, SeamChannel::Spline)); 2],
                true,
            ),
            ("an open net", flat_chart(2.0, 3.0), [None, None], false),
        ];
        for (name, surface, periods, closed_surface) in kinds {
            let sides = if closed_surface {
                LoopSides::InsideAndRest
            } else {
                LoopSides::Inside
            };
            for (channel, closed) in periods.into_iter().enumerate() {
                let p = closed.map_or(tau, |(period, _)| period);
                let at = |lo: f64, hi: f64, (across_lo, across_hi): (f64, f64)| {
                    let r = if channel == 0 {
                        rect(lo, across_lo, hi, across_hi)
                    } else {
                        rect(across_lo, lo, across_hi, hi)
                    };
                    uv(r, vec![])
                };
                let over = |lo: f64, hi: f64| at(lo, hi, (0.2, 0.4));
                let moved = |k: i32| {
                    let mut shift = [0, 0];
                    shift[channel] = k;
                    vec![shift]
                };
                let (here, next) = (over(0.1 * p, 0.4 * p), over(1.1 * p, 1.4 * p));
                for (a, b, back) in [(&here, &next, -1), (&next, &here, 1)] {
                    let read = seam_gate(&surface, a, b, band());
                    let want = Ok((sides, closed.map_or(vec![[0, 0]], |_| moved(back))));
                    assert_eq!(read, want, "{name}, channel {channel}, a period apart");
                    if closed.is_some() {
                        assert_eq!(
                            read_in(&surface, a, b),
                            Ok(ChartOverlap::PositiveArea),
                            "{name}, channel {channel}, a period apart, read"
                        );
                    }
                }
                let and_a_turn_on =
                    closed.map_or(vec![[0, 0]], |_| [0, 1].map(|k| moved(k)[0]).to_vec());
                assert_eq!(
                    seam_gate(&surface, &over(0.0, p), &here, band()),
                    Ok((sides, and_a_turn_on)),
                    "{name}, channel {channel}, one period, and the sides of a loop on it"
                );
                if closed.is_none() {
                    continue;
                }
                let long = over(0.05 * p, 0.95 * p);
                for (across, want) in [
                    ((0.25, 0.35), ChartOverlap::PositiveArea),
                    ((0.45, 0.65), ChartOverlap::Empty),
                ] {
                    let astride = at(0.9 * p, 1.1 * p, across);
                    let both = [-1, 0].map(|k| moved(k)[0]).to_vec();
                    assert_eq!(
                        seam_gate(&surface, &long, &astride, band()),
                        Ok((sides, both)),
                        "{name}, channel {channel}, astride the seam"
                    );
                    assert_eq!(
                        read_in(&surface, &long, &astride),
                        Ok(want),
                        "{name}, channel {channel}, astride the seam, read"
                    );
                }
            }
        }
    }

    fn cylinder() -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        }
    }

    /// [`read_in`] at [`geom_core::Interval`], the surface and both faces
    /// lifted from `f64`.
    fn enclosed(
        surface: &Surface<f64>,
        a: &super::FaceUv<f64>,
        b: &super::FaceUv<f64>,
    ) -> Result<ChartOverlap, ChartRegionError> {
        enclosed_at(surface, a, b, band())
    }

    /// [`enclosed`] at `band`.
    fn enclosed_at(
        surface: &Surface<f64>,
        a: &super::FaceUv<f64>,
        b: &super::FaceUv<f64>,
        band: geom_core::Band,
    ) -> Result<ChartOverlap, ChartRegionError> {
        use geom_brep::outline::Outline;
        use geom_core::{Interval, Point2, Real};
        let lift = |uv: &super::FaceUv<f64>| {
            let lift = |poly: &Outline<f64>| {
                Outline::straight(
                    (poly.corners().iter())
                        .map(|p| Point2::new(Interval::from_f64(p.x), Interval::from_f64(p.y)))
                        .collect(),
                )
            };
            super::FaceUv {
                outer: lift(&uv.outer),
                first_row: uv.first_row,
                rings: uv.rings.iter().map(lift).collect(),
                sense: uv.sense,
            }
        };
        let surface: Surface<Interval> = surface.fixture_at(geom_core::lift::Embed);
        let (body_a, body_b) = (Body::<Interval>::new(), Body::<Interval>::new());
        let key = crate::entity::FaceKey::default();
        overlap_of_uv(
            &body_a,
            key,
            &body_b,
            key,
            &surface,
            &lift(a),
            &lift(b),
            None,
            band,
        )
    }

    /// [`two_walls_a_whole_period_wide_are_read_as_bands_round_an_axis`]'s
    /// rows on `surface`, in each channel that closes with its period.
    fn walls_read_as_bands(name: &str, surface: &Surface<f64>, periods: [Option<f64>; 2]) {
        for (channel, period) in periods.into_iter().enumerate() {
            let Some(p) = period else {
                continue;
            };
            // Across the channel, in chart units of a channel whose
            // domain holds `[0.2, 0.6]` on every kind here.
            let wall = |seam: f64, (lo, hi): (f64, f64)| {
                let r = if channel == 0 {
                    rect(seam, lo, seam + p, hi)
                } else {
                    rect(lo, seam, hi, seam + p)
                };
                uv(r, vec![])
            };
            let a = wall(0.0, (0.2, 0.4));
            for seam in [0.0, p / 3.0] {
                for (across, want) in [
                    ((0.3, 0.5), Ok(ChartOverlap::PositiveArea)),
                    ((0.4, 0.6), Err(ChartRegionError::TouchingBoundary)),
                    ((0.5, 0.6), Ok(ChartOverlap::Empty)),
                ] {
                    let b = wall(seam, across);
                    for (x, y) in [(&a, &b), (&b, &a)] {
                        let what = format!("{name}, channel {channel}, seam {seam}, {across:?}");
                        assert_eq!(read_in(surface, x, y), want, "{what}, f64");
                        if seam == 0.0 {
                            assert_eq!(enclosed(surface, x, y), want, "{what}, Interval");
                        }
                    }
                }
            }
            // Short by a few ε at the channel's greatest arm: in the band, so
            // no band, and read against the whole wall's slab.
            let (sup_u, sup_v) = geom_brep::chart_sup_arms_at(
                surface,
                &super::window_of(a.outer.corners().iter()).unwrap(),
            );
            let hair = 4e-9 / if channel == 0 { sup_u } else { sup_v }.get();
            let short = uv(
                if channel == 0 {
                    rect(0.0, 0.3, p - hair, 0.5)
                } else {
                    rect(0.3, 0.0, 0.5, p - hair)
                },
                vec![],
            );
            for (x, y) in [(&a, &short), (&short, &a)] {
                assert_eq!(
                    read_in(surface, x, y),
                    Ok(ChartOverlap::PositiveArea),
                    "{name}, channel {channel}, a hair short of a wall"
                );
            }
        }
    }

    /// [`a_face_on_a_walls_seam_is_read_against_the_wall_as_a_slab`]'s rows
    /// on `surface`, in each channel that closes with its period, at each of
    /// `eps`, at `f64` and at an enclosure.
    fn faces_read_against_a_slab(
        name: &str,
        surface: &Surface<f64>,
        periods: [Option<f64>; 2],
        eps: &[f64],
    ) {
        let tol = geom_core::Tol::witness();
        let bands = eps
            .iter()
            .map(|&eps| geom_core::Band::linear_at(tol, eps).unwrap());
        for (channel, period) in periods.into_iter().enumerate() {
            let Some(p) = period else {
                continue;
            };
            let at = |(lo, hi): (f64, f64), (across_lo, across_hi): (f64, f64)| {
                let r = if channel == 0 {
                    rect(lo, across_lo, hi, across_hi)
                } else {
                    rect(across_lo, lo, across_hi, hi)
                };
                uv(r, vec![])
            };
            let wall = at((0.0, p), (0.2, 0.6));
            // A real gap of 1e-4 m, at the greatest of the channel's arms
            // over the wall.
            let (sup_u, sup_v) = geom_brep::chart_sup_arms_at(
                surface,
                &super::window_of(wall.outer.corners().iter()).unwrap(),
            );
            let gap = 1e-4 / if channel == 0 { sup_u } else { sup_v }.get();
            let alongs = [
                ("from the seam", (0.0, 0.25 * p)),
                ("to the seam", (0.75 * p, p)),
                ("astride the seam", (-0.1 * p, 0.1 * p)),
                ("a period on, from the seam", (p, 1.25 * p)),
                ("a wall short by 1e-4 m", (0.0, p - gap)),
            ];
            let acrosses = [
                ((0.3, 0.5), Ok(ChartOverlap::PositiveArea)),
                ((0.1, 0.2), Err(ChartRegionError::TouchingBoundary)),
                ((0.6, 0.7), Err(ChartRegionError::TouchingBoundary)),
                ((0.65, 0.7), Ok(ChartOverlap::Empty)),
            ];
            let mut rows = vec![];
            for (what, along) in alongs {
                for (across, want) in acrosses.clone() {
                    rows.push((
                        format!("{what}, {across:?}"),
                        at((0.0, p), (0.2, 0.6)),
                        at(along, across),
                        want,
                    ));
                }
            }
            // Two faces that are no bands, one each side of the seam: each
            // side is a boundary there, and they touch.
            rows.push((
                "two pads each side of the seam".to_owned(),
                at((-0.25 * p, 0.0), (0.2, 0.6)),
                at((0.0, 0.25 * p), (0.3, 0.5)),
                Err(ChartRegionError::TouchingBoundary),
            ));
            for (what, a, b, want) in rows {
                for (k, band) in bands.clone().enumerate() {
                    for (x, y) in [(&a, &b), (&b, &a)] {
                        let what = format!("{name}, channel {channel}, {what}, ε {}", band.zero());
                        assert_eq!(read_at(surface, x, y, band), want, "{what}, f64");
                        // At an enclosure a touch may escalate on its width,
                        // and so may any pair on a net at a tight ε
                        // (`work/charttail/a-pair-off-a-nets-first-period-escalates-parallel-at-an-enclosure-at-a-tight-eps.md`):
                        // a refusal, and never a wrong answer.
                        let enclosed = enclosed_at(surface, x, y, band);
                        let net = name.contains("net");
                        let refused = enclosed.is_err() && (want.is_err() || net && k > 0);
                        assert!(
                            enclosed == want || refused,
                            "{what}, Interval: {enclosed:?}"
                        );
                    }
                }
            }
        }
    }

    /// **Two walls a whole period wide are read as bands round that
    /// channel.** Their sides along it are one seam on the surface, and on
    /// every kind that closes, in each channel it closes in, two such walls
    /// drawn from one seam share those sides in the chart. Read as bands they
    /// share an area where they overlap across the channel, touch where they
    /// meet there, and are apart where they are, at `f64` and at an
    /// enclosure; drawn from seams a third of a period apart, the same at
    /// `f64` (`seam_fuzz` reads walls at both scalars). On a torus the whole tube, a period in each
    /// channel, holds a wall a period round its axis, as a ring holds its
    /// groove. A wall short of a period by a span in the band is the general
    /// walk's, which escalates on the gap between the two in the chart, and
    /// not on the band's own turn. Red where the shared seam sides are read as
    /// a touch, as they were before walls were read as bands.
    #[test]
    fn two_walls_a_whole_period_wide_are_read_as_bands_round_an_axis() {
        let tau = core::f64::consts::TAU;
        walls_read_as_bands("cylinder", &cylinder(), [Some(tau), None]);
        walls_read_as_bands("cone", &cone(0.5), [Some(tau), None]);
        walls_read_as_bands("sphere", &sphere(2.0), [Some(tau), None]);
        // A face whose own side lies on a wall's seam is no band, and is read
        // against the wall's slab
        // ([`a_face_on_a_walls_seam_is_read_against_the_wall_as_a_slab`]).
        let on_its_seam = uv(rect(0.0, 0.3, 1.0, 0.5), vec![]);
        let wall = uv(rect(0.0, 0.2, tau, 0.6), vec![]);
        assert_eq!(
            read_in(&cylinder(), &wall, &on_its_seam),
            Ok(ChartOverlap::PositiveArea),
            "a face on a wall's seam"
        );
    }

    /// **A wall a whole period wide is read as the slab it is against a face
    /// that is no band**, so a side of the face on the wall's seam is read
    /// against no side of the wall. On every kind that closes, in each
    /// channel it closes in, a face drawn from the seam, to it, astride it
    /// or a period on, and a wall short of a period by a real gap of 1e-4 m
    /// drawn from the same seam, share an area with the wall where they
    /// overlap it across the channel, touch it at its rims, and are apart
    /// where they are; both orders, at `f64` and at an enclosure. Two faces
    /// that are no bands, each side of the seam, still touch there. Red where
    /// the seam sides are read as a touch, as they were before a wall was
    /// read as a slab. Here round a cylinder's axis and a torus's tube at ε
    /// default; on every kind at 1e-6 and 1e-12 too in the slow set
    /// ([`a_face_on_a_walls_seam_is_read_against_the_wall_as_a_slab_at_every_eps`]).
    #[test]
    fn a_face_on_a_walls_seam_is_read_against_the_wall_as_a_slab() {
        let eps = [geom_core::Tol::witness().eps()];
        for (name, surface, periods) in slab_kinds().into_iter().take(1) {
            faces_read_against_a_slab(name, &surface, periods, &eps);
        }
        let torus_tube = [None, Some(core::f64::consts::TAU)];
        faces_read_against_a_slab("torus", &torus(3.0, 1.0), torus_tube, &eps);
    }

    /// [`a_face_on_a_walls_seam_is_read_against_the_wall_as_a_slab`] on every
    /// kind that closes, at ε default, 1e-6 and 1e-12.
    #[test]
    fn a_face_on_a_walls_seam_is_read_against_the_wall_as_a_slab_at_every_eps() {
        let eps = [geom_core::Tol::witness().eps(), 1e-6, 1e-12];
        for (name, surface, periods) in slab_kinds() {
            faces_read_against_a_slab(name, &surface, periods, &eps);
        }
    }

    /// **A wall is read as its slab however it is drawn**: from each of its
    /// four corners, along its sense and against it (its outer then running
    /// clockwise), round a cylinder's axis and a torus's tube. Against a pad
    /// from the seam and one astride it, the pair shares an area where the
    /// two overlap across the channel, touches at a rim and is apart where
    /// it is; both orders, at `f64` and at an enclosure, where a touch may
    /// escalate instead. Red where the slab's span is drawn one way whatever
    /// way the wall's runs ([`super::Wall::forward`]), or its ends are put
    /// on corners of another row or column.
    #[test]
    fn a_wall_drawn_from_any_corner_either_way_is_read_as_its_slab() {
        let tau = core::f64::consts::TAU;
        for (name, surface, channel) in [("cylinder", cylinder(), 0), ("torus", torus(3.0, 1.0), 1)]
        {
            let at = |(lo, hi): (f64, f64), (across_lo, across_hi): (f64, f64)| {
                if channel == 0 {
                    rect(lo, across_lo, hi, across_hi)
                } else {
                    rect(across_lo, lo, across_hi, hi)
                }
            };
            let rows = [
                (
                    "from the seam",
                    (0.0, 0.25 * tau),
                    (0.3, 0.5),
                    Ok(ChartOverlap::PositiveArea),
                ),
                (
                    "astride the seam",
                    (-0.1 * tau, 0.1 * tau),
                    (0.3, 0.5),
                    Ok(ChartOverlap::PositiveArea),
                ),
                (
                    "from the seam",
                    (0.0, 0.25 * tau),
                    (0.6, 0.7),
                    Err(ChartRegionError::TouchingBoundary),
                ),
                (
                    "from the seam",
                    (0.0, 0.25 * tau),
                    (0.65, 0.7),
                    Ok(ChartOverlap::Empty),
                ),
            ];
            let corners = at((0.0, tau), (0.2, 0.6));
            for start in 0..4 {
                for along in [true, false] {
                    let mut outer = corners.clone();
                    if !along {
                        outer.reverse();
                    }
                    outer.rotate_left(start);
                    let mut wall = uv(outer, vec![]);
                    if !along {
                        wall.sense = geom_brep::FaceSense::AGAINST;
                    }
                    for (what, pad_along, across, want) in rows.clone() {
                        let pad = uv(at(pad_along, across), vec![]);
                        for (x, y) in [(&wall, &pad), (&pad, &wall)] {
                            let what = format!(
                                "{name}, a wall from corner {start}, along its sense {along}, \
                                 a pad {what} {across:?}"
                            );
                            assert_eq!(read_in(&surface, x, y), want, "{what}, f64");
                            let enclosed = enclosed(&surface, x, y);
                            assert!(
                                enclosed == want || enclosed.is_err() && want.is_err(),
                                "{what}, Interval: {enclosed:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// **A pair the slab leaves undecided is read as drawn**
    /// ([`super::slab_or_drawn`]). A face short of a period by 1.5ε at the
    /// channel's greatest arm, its rims those of a whole wall, is no wall:
    /// read against the whole wall's slab its rims lie on the slab's, and the
    /// walk refuses `TouchingBoundary`; read as drawn, the two share an area.
    /// Both orders, at `f64`, on the kinds where the reading as drawn
    /// answers (elsewhere, or at another ε, it may refuse the touch too). A
    /// witness, so read at ε default whatever ε the run is at. Red where only
    /// the slab's reading is taken.
    #[test]
    fn a_pair_the_slab_leaves_undecided_is_read_as_drawn() {
        let eps = geom_core::tolerance::DEFAULT_EPS;
        let band = geom_core::Band::linear_at(geom_core::Tol::witness(), eps).unwrap();
        let tau = core::f64::consts::TAU;
        for (name, surface, channel, p) in [
            ("cone", cone(0.5), 0, tau),
            ("torus", torus(3.0, 1.0), 0, tau),
            ("a net closed both ways", closed_both_ways(), 0, 1.0),
            ("a net closed both ways", closed_both_ways(), 1, 1.0),
        ] {
            let at = |(lo, hi): (f64, f64)| {
                let r = if channel == 0 {
                    rect(lo, 0.2, hi, 0.6)
                } else {
                    rect(0.2, lo, 0.6, hi)
                };
                uv(r, vec![])
            };
            let whole = at((0.0, p));
            let (sup_u, sup_v) = geom_brep::chart_sup_arms_at(
                &surface,
                &super::window_of(whole.outer.corners().iter()).unwrap(),
            );
            let short = at((
                0.0,
                p - 1.5 * eps / if channel == 0 { sup_u } else { sup_v }.get(),
            ));
            for (x, y) in [(&whole, &short), (&short, &whole)] {
                assert_eq!(
                    read_at(&surface, x, y, band),
                    Ok(ChartOverlap::PositiveArea),
                    "{name}, channel {channel}, a face short by 1.5ε against a whole wall"
                );
            }
        }
    }

    /// A kind that closes, named, with the periods of the channels it closes
    /// in.
    type Closing = (&'static str, Surface<f64>, [Option<f64>; 2]);

    /// Every kind that closes.
    fn slab_kinds() -> Vec<Closing> {
        let tau = core::f64::consts::TAU;
        vec![
            ("cylinder", cylinder(), [Some(tau), None]),
            ("cone", cone(0.5), [Some(tau), None]),
            ("sphere", sphere(2.0), [Some(tau), None]),
            ("torus", torus(3.0, 1.0), [Some(tau), Some(tau)]),
            ("a net closed in u", closed_net(true), [Some(1.0), None]),
            ("a net closed in v", closed_net(false), [None, Some(1.0)]),
            ("a net closed both ways", closed_both_ways(), [Some(1.0); 2]),
        ]
    }

    /// [`two_walls_a_whole_period_wide_are_read_as_bands_round_an_axis`] on
    /// a torus, in either channel.
    #[test]
    fn two_walls_a_whole_period_wide_are_read_as_bands_on_a_torus() {
        let tau = core::f64::consts::TAU;
        walls_read_as_bands("torus", &torus(3.0, 1.0), [Some(tau), Some(tau)]);
        let whole = uv(rect(0.0, 0.0, tau, tau), vec![]);
        for groove in [rect(0.0, 1.0, tau, 2.0), rect(1.0, -2.0, 1.0 + tau, -1.0)] {
            let groove = uv(groove, vec![]);
            for (x, y) in [(&whole, &groove), (&groove, &whole)] {
                assert_eq!(
                    read_in(&torus(3.0, 1.0), x, y),
                    Ok(ChartOverlap::PositiveArea),
                    "the whole tube and a wall round its axis"
                );
            }
        }
    }

    /// [`two_walls_a_whole_period_wide_are_read_as_bands_round_an_axis`] on
    /// a spline net closed one way.
    #[test]
    fn two_walls_a_whole_period_wide_are_read_as_bands_on_a_net_closed_one_way() {
        walls_read_as_bands("a net closed in u", &closed_net(true), [Some(1.0), None]);
        walls_read_as_bands("a net closed in v", &closed_net(false), [None, Some(1.0)]);
    }

    /// [`two_walls_a_whole_period_wide_are_read_as_bands_round_an_axis`] on
    /// a spline net closed both ways.
    #[test]
    fn two_walls_a_whole_period_wide_are_read_as_bands_on_a_net_closed_both_ways() {
        walls_read_as_bands(
            "a net closed both ways",
            &closed_both_ways(),
            [Some(1.0); 2],
        );
    }

    /// **The excess is metred where the window is widest.** On a cone a
    /// face over a turn by `1e-9` is over by a strip `5e-12` wide at
    /// `v = 0.01` and `5e-6` at `v = 1e4`: spanning both, it is over a
    /// period, and up to `v = 1` it is the full wall. Red if the gate
    /// meters by the least arm, which reads the excess as nothing.
    #[test]
    fn an_excess_is_metred_at_the_greatest_arm_of_the_pairs_window() {
        let tau = core::f64::consts::TAU;
        let near = uv(rect(0.0, 0.01, 1.0, 1.0), vec![]);
        let tall = uv(rect(0.0, 0.01, tau + 1e-9, 1e4), vec![]);
        assert_eq!(
            seam_gate(&cone(0.5), &near, &tall, band()),
            Err(ChartRegionError::SeamBranch {
                seam: SeamChannel::AboutAxis
            })
        );
        let short = uv(rect(0.0, 0.01, tau + 1e-9, 1.0), vec![]);
        assert_eq!(
            seam_gate(&cone(0.5), &near, &short, band()),
            Ok((LoopSides::Inside, vec![[-1, 0], [0, 0]]))
        );
    }

    /// **A sphere window that used to refuse now certifies.** Over
    /// `|v| ≤ 0.3` the azimuth arm's inf is `r·cos 0.3`, and the
    /// polar arm is exactly `r`.
    #[test]
    fn a_sphere_window_certifies_its_inf_arms() {
        let (arm_u, arm_v) = arm_values(certified_arms(&sphere(2.0), -0.3, 0.3, band())).unwrap();
        let expect_u = 2.0 * 0.3_f64.cos();
        assert!(
            (arm_u - expect_u).abs() < 1e-15,
            "azimuth inf over the window: {arm_u} vs {expect_u}"
        );
        assert_eq!(arm_v, 2.0);
        assert!(arm_u < 2.0, "the inf is strictly under the sup arm r");
    }

    /// **A sphere window past the monotone range of `cos` refuses**
    /// rather than reading the cosine's return to positive (review
    /// item 10). `cos 6.5 ≈ 0.977`, and a naive arm would certify a
    /// window that has swept the pole.
    #[test]
    fn a_sphere_window_beyond_the_monotone_range_refuses() {
        for (lo, hi) in [(0.0, 6.5), (-6.5, 0.0), (0.0, 3.5), (2.0, 2.5)] {
            assert!(
                matches!(
                    arm_values(certified_arms(&sphere(2.0), lo, hi, band())),
                    Err(ChartRegionError::ArmUnbounded { chart: "sphere" })
                ),
                "window [{lo}, {hi}] must refuse"
            );
        }
        // And the monotone range itself still certifies, right up to
        // the edge where the arm collapses.
        assert!(arm_values(certified_arms(&sphere(2.0), -1.5, 1.5, band())).is_ok());
    }

    /// A sphere window reaching a POLE has inf 0 and keeps refusing.
    #[test]
    fn a_pole_reaching_sphere_window_still_refuses() {
        let e = arm_values(certified_arms(
            &sphere(2.0),
            -0.3,
            core::f64::consts::FRAC_PI_2,
            band(),
        ));
        assert!(matches!(
            e,
            Err(ChartRegionError::ArmUnbounded { chart: "sphere" })
        ));
    }

    /// **A cone window clear of the apex certifies**; one straddling
    /// it does not.
    #[test]
    fn a_cone_window_certifies_off_the_apex_and_refuses_across_it() {
        let alpha = 0.4_f64;
        let (arm_u, arm_v) = arm_values(certified_arms(&cone(alpha), 3.0, 5.0, band())).unwrap();
        assert!((arm_u - 3.0 * alpha.sin()).abs() < 1e-15);
        assert_eq!(arm_v, 1.0, "the cone's v is a length along the ruling");
        assert!(matches!(
            arm_values(certified_arms(&cone(alpha), -1.0, 5.0, band())),
            Err(ChartRegionError::ArmUnbounded { chart: "cone" })
        ));
    }

    /// **A cone window's arm is one wherever the cone is held**: over the
    /// same half of the wall, from the apex and from the circle of radius
    /// one at the wall's foot, down to a slender wall.
    #[test]
    fn a_cone_windows_arm_is_one_wherever_the_cone_is_held() {
        for k in [0.4_f64, 1e-3, 1.2e-7] {
            let slope = geom::ConeSlope::fixture(k);
            let frame =
                |h: f64| geom::Frame::new(Point3::new(0.0, 0.0, h), Vec3::unit_z(), Vec3::unit_x());
            let unit = geom::Radius::fixture(1.0, geom_core::Tol::witness());
            let circle = geom::Cone::at_circle(frame(0.0), unit, slope);
            let apex = geom::Cone::at_apex(frame(-1.0 / k), slope);
            for (cone, foot) in [(circle, 0.0), (apex, 1.0 / slope.sin())] {
                let window = certified_arms(&Surface::Cone(cone), foot - 0.5, foot + 0.5, band());
                let (arm_u, _) = arm_values(window).unwrap();
                let want = 1.0 - 0.5 * slope.sin();
                assert!(
                    (arm_u - want).abs() <= 1e-14,
                    "k = {k:e}: {arm_u} for {want}"
                );
            }
            let across = 1.5 / slope.sin();
            assert!(matches!(
                arm_values(certified_arms(&Surface::Cone(circle), -across, 0.5, band())),
                Err(ChartRegionError::ArmUnbounded { chart: "cone" })
            ));
        }
    }

    /// A ring torus certifies `R − r`, the ring it holds
    /// (`geom::RingTorus`), and classifies no margin of that half under
    /// any row (`geom_core::k_stats::margin_watch`, bit for bit: a
    /// re-decision spelled otherwise escapes it); a horn, a sheet's data,
    /// refuses where its window reaches the cusp.
    #[test]
    fn a_ring_torus_certifies_and_a_degenerate_one_refuses() {
        // The fixture's own mint decides it, so it is made before the watch.
        let ring = torus(5.0, 1.0);
        let watch = geom_core::k_stats::margin_watch::watch(&[5.0 - 1.0]);
        let (arm_u, arm_v) = arm_values(certified_arms(&ring, -3.0, 3.0, band())).unwrap();
        assert_eq!(watch.finish(), [], "the ring half decided again");
        assert_eq!(arm_u, 4.0);
        assert_eq!(arm_v, 1.0);
        let horn = Surface::Spindle {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            sheet: geom::SpindleSheet::fixture(1.0, 1.0, geom_core::Tol::witness()),
        };
        assert!(matches!(
            arm_values(certified_arms(&horn, -3.5, 3.5, band())),
            Err(ChartRegionError::ArmUnbounded { chart: "spindle" })
        ));
    }

    /// **A spindle sheet's polar arm is its tube, decided nothing
    /// further**: a lemon's window certifies `(R + r·cos v_max, r)`, the
    /// latitude arm gated once under `ChartRegionRead::ArmInf` and the tube
    /// taken as the sheet holds it (`geom::SpindleSheet`), no margin equal
    /// to it classified under any row (`geom_core::k_stats::margin_watch`,
    /// bit for bit).
    ///
    /// Mutant: the tube's gate restored, under its row or another,
    /// classifies the watched tube and logs a second gate.
    #[test]
    fn a_sheets_tube_arm_is_its_held_tube() {
        let lemon = Surface::Spindle {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            sheet: geom::SpindleSheet::fixture(-0.5, 1.25, geom_core::Tol::witness()),
        };
        let log = geom_core::k_stats::Bracket::open();
        let watch = geom_core::k_stats::margin_watch::watch(&[1.25]);
        let (arm_u, arm_v) = arm_values(certified_arms(&lemon, -0.5, 0.5, band())).unwrap();
        assert_eq!(watch.finish(), [], "the tube decided again");
        let gates = log
            .finish()
            .verdicts
            .iter()
            .filter(|v| v.predicate == crate::chart_region::ChartRegionRead::ArmInf.erased())
            .count();
        assert_eq!(gates, 1, "the latitude arm alone is gated");
        assert!((arm_u - (-0.5 + 1.25 * 0.5_f64.cos())).abs() < 1e-15);
        assert_eq!(arm_v, 1.25);
    }

    /// **A NURBS chart that used to refuse now certifies**, at the
    /// net's own stretch: a `[0,1]² → 4 m × 1 m` flat chart is
    /// orthogonal, so the skew discount is exactly 1 and the arms are
    /// the per-axis infs.
    #[test]
    fn an_orthogonal_nurbs_chart_certifies_its_per_axis_infs() {
        let (arm_u, arm_v) =
            arm_values(certified_arms(&flat_chart(4.0, 1.0), 0.0, 1.0, band())).unwrap();
        assert!((arm_u - 4.0).abs() < 1e-14, "inf |S_u| = 4, got {arm_u}");
        assert!((arm_v - 1.0).abs() < 1e-14, "inf |S_v| = 1, got {arm_v}");
    }

    /// **The zero-crossing net keeps refusing, typed.** Its
    /// `u`-derivative net brackets the origin, so `inf |S_u|` is
    /// honestly 0 and no positive bound is invented for it.
    #[test]
    fn a_folded_nurbs_net_still_refuses_typed() {
        assert!(matches!(
            arm_values(certified_arms(&folded_chart(), 0.0, 1.0, band())),
            Err(ChartRegionError::ArmUnbounded { chart: "NURBS" })
        ));
    }

    /// **The swap row — the confusion this lane exists to prevent.**
    /// The inf and sup readings of one chart are different numbers on
    /// the same side of no claim: on a `[0,1]² → 4 m × 1 m` chart the
    /// sup pair is what the escape lane quotes and the inf pair is
    /// what the positive lane quotes; on a chart whose stretch VARIES
    /// they separate, and reading the sup where the inf belongs
    /// over-states the metred extent — the direction that certifies a
    /// sliver.
    #[test]
    fn the_sup_reading_over_states_where_the_inf_reading_is_owed() {
        // A chart whose u stretch runs from 0.5 (first span) to 8
        // (second span): sup 8, inf 0.5, a factor of 16 apart.
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(0.25, 0.0, 0.0),
            Point3::new(0.25, 1.0, 0.0),
            Point3::new(4.25, 0.0, 0.0),
            Point3::new(4.25, 1.0, 0.0),
        ];
        let s: Surface<f64> = Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                geom_core::spline::Knots::from(ku).fixture_at(geom_core::Real::from_f64),
                geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                control,
                vec![geom_core::Real::one(); 6],
            )
            .unwrap(),
        ));
        let inf_u = geom_brep::chart_stretch_inf(&s).inf_u;
        let sup_u = geom_brep::chart_stretch_sup(&s).unwrap().0.get();
        assert!((inf_u - 0.5).abs() < 1e-14, "inf |S_u| = 0.5, got {inf_u}");
        assert!((sup_u - 8.0).abs() < 1e-14, "sup |S_u| = 8, got {sup_u}");
        assert!(
            sup_u > inf_u * 15.0,
            "the two readings are 16x apart on one chart: quoting the sup \
             where the inf is owed over-states a chart-space extent by that \
             factor, and a 16x-inflated region certifies slivers"
        );
        // **And the assembled arm is pinned to its DERIVED value**,
        // not to a range a swap could satisfy. `arm_u <= inf_u` does
        // NOT bind: `sup·ρ ≈ inf·√D ≤ inf` whenever `D ≤ 1`, so an
        // assembly that read sups throughout lands at 0.5 and an
        // accidental single sup read lands at 0.49903 — both inside
        // that range, and the review measured a full sup-swap of
        // `certified_arms` passing the entire topo+sweep suite green
        // behind it. The digits below are the only thing that reds:
        // `T = (8/0.5)² + (1/1)² = 257`, `D = (0.5/(0.5·1))² = 1`,
        // `ρ = √(2/(257 + √(257²−4))) ≈ 0.062378`, so
        // `arm_u = 0.5·ρ ≈ 0.031189`. A sup-read assembly is 16×
        // larger and misses this by four orders of the tolerance.
        let (arm_u, arm_v) = arm_values(certified_arms(&s, 0.0, 1.0, band())).unwrap();
        let t = (sup_u / inf_u).powi(2) + 1.0;
        let rho = (2.0 / (t + (t * t - 4.0).sqrt())).sqrt();
        assert!(
            (arm_u - inf_u * rho).abs() < 1e-12,
            "arm_u must be the derived {} , got {arm_u}",
            inf_u * rho
        );
        assert!(
            (arm_u - 0.031_189_379_189_942_3).abs() < 1e-12,
            "the fixture's published digit, got {arm_u}"
        );
        assert!((arm_v - rho).abs() < 1e-12, "arm_v = inf_v·ρ = ρ here");
        // The falsification threshold the review measured: an
        // accidental sup read of `inf.inf_u` alone assembles to
        // 0.499034, and a whole-assembly sup swap to exactly 0.5.
        // Both are more than an order above the true arm.
        assert!(
            arm_u < inf_u / 2.0,
            "a sup-read assembly lands at >= 0.499; the true arm is {arm_u}"
        );
    }

    /// **Item-1 exhibit, adopted from the review: a chart whose
    /// stretch concentrates in thin boundary layers separates the
    /// metred-chart mean width from the model region's.**
    ///
    /// The strip is `[0,1]² → 100 m × 1 m` with the `u` stretch
    /// pushed into `1e-4`-wide layers at each end. `σ_min` stays 1
    /// everywhere, so the metred copy is a legitimate contraction and
    /// the AREA claim is sound — but the model region is a long thin
    /// strip whose mean width is far under the square-ish scaled
    /// reading. This row pins the separation as a FACT about the
    /// pair, which is why `ChartOverlap::PositiveArea` claims area
    /// and not width.
    #[test]
    fn a_stretch_concentrating_chart_separates_the_two_widths() {
        // Degree 3 in u over one span, control x at 0, 0, 100, 100:
        // the derivative net is (0, 300, 0)·(3/1) scaled — stretch
        // concentrated in the middle rather than at the ends, which
        // is the same separation in a net this small can express.
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let xs = [0.0, 0.02, 99.98, 100.0];
        let mut control = Vec::new();
        for x in xs {
            control.push(Point3::new(x, 0.0, 0.0));
            control.push(Point3::new(x, 1.0, 0.0));
        }
        let s: Surface<f64> = Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                geom_core::spline::Knots::from(ku).fixture_at(geom_core::Real::from_f64),
                geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                control,
                vec![geom_core::Real::one(); 8],
            )
            .unwrap(),
        ));
        let inf = geom_brep::chart_stretch_inf(&s);
        // The u stretch spans three orders on ONE chart: the middle
        // control gap carries essentially all 100 m.
        assert!(
            inf.sup_u > inf.inf_u * 1000.0,
            "sup {} vs inf {}",
            inf.sup_u,
            inf.inf_u
        );
        let (arm_u, arm_v) = arm_values(certified_arms(&s, 0.0, 1.0, band())).unwrap();
        // The metred unit square reads a mean width of `2A/P` on a
        // near-square `arm_u x arm_v` box; the honest transfer factor
        // to the MODEL region's mean width is `ρ/√T`, and here that
        // factor is small enough that the two readings are nowhere
        // near each other. Pin the factor, since it is the number the
        // enum's doc now quotes.
        let t = (inf.sup_u / inf.inf_u).powi(2) + (inf.sup_v / inf.inf_v).powi(2);
        let rho = arm_u / inf.inf_u;
        let transfer = rho / t.sqrt();
        assert!(
            transfer < 1e-3,
            "the width transfer factor on this chart is {transfer}, which is \
             exactly why the certified claim is AREA and not width"
        );
        assert!(arm_u > 0.0 && arm_v > 0.0, "the area claim still stands");
    }

    /// **The window WIRING, pinned at the pipeline stage that owns
    /// it** (review item 3: mutating `v_window` to read `p.x` used to
    /// pass the whole suite, because no row drove a window-DEPENDENT
    /// chart through the arms).
    ///
    /// A sphere pair whose `v` reach is pole-clear (`|v| ≤ 0.3`,
    /// arm `2·cos 0.3 ≈ 1.9107`) but whose `u` reach spans `π/2`.
    /// Reading the right axis certifies; reading `u` as the window
    /// hands `cos 1.65 < 0` to the gate and refuses `ArmUnbounded`.
    /// The two verdicts are on opposite sides of the gate, so the
    /// axis swap cannot pass this row.
    #[test]
    fn the_v_window_reads_the_second_channel_and_the_arms_follow_it() {
        let s = sphere(2.0);
        // u spans π/2 (1.5708); v stays inside |v| ≤ 0.3.
        let uv_a = uv(rect(1.40, -0.30, 1.60, -0.10), vec![]);
        let uv_b = uv(rect(1.45, -0.25, 1.65, -0.05), vec![]);
        // The honest window is the v reach [-0.30, -0.05].
        let window = pair_window(&uv_a, &uv_b).unwrap();
        let (v_lo, v_hi) = (window.v_min, window.v_max);
        assert_eq!((v_lo, v_hi), (-0.30, -0.05), "the SECOND channel");
        let (arm_u, arm_v) = arm_values(certified_arms(&s, v_lo, v_hi, band())).unwrap();
        assert!((arm_u - 2.0 * 0.30_f64.cos()).abs() < 1e-15);
        assert_eq!(arm_v, 2.0);
        // Driven through the pipeline stage that does the wiring.
        assert_eq!(
            read_in(&s, &uv_a, &uv_b).unwrap(),
            ChartOverlap::PositiveArea
        );
        // The axis the mutation would read is pole-crossing, and the
        // gate says so — this is the verdict the swap produces.
        assert!(matches!(
            arm_values(certified_arms(&s, 1.40, 1.65, band())),
            Err(ChartRegionError::ArmUnbounded { chart: "sphere" })
        ));
    }

    /// A plane and a cylinder keep their EXACT constant arms — no
    /// bound, nothing to certify, and bit-identical to before.
    #[test]
    fn the_exact_constant_arms_do_not_move() {
        assert_eq!(
            arm_values(certified_arms(&xy_plane(), -5.0, 5.0, band())).unwrap(),
            (1.0, 1.0)
        );
        let c: Surface<f64> = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(3.0, geom_core::Tol::witness()),
        };
        assert_eq!(
            arm_values(certified_arms(&c, -5.0, 5.0, band())).unwrap(),
            (3.0, 1.0)
        );
    }
}

/// **The inf-arm rows under the INTERVAL scalar** (review item 4:
/// nothing in the original diff ran `chart_stretch_inf` or
/// `certified_arms` under anything but `f64`, and both reviewers had
/// to write their own probes to find out whether they work at all).
///
/// Promoted from reviewer lane 8r2's interval probe, which printed
/// these values; the rows below assert them.
///
/// **Why this lane is where the bound is rigorous.** Every step of
/// the derivation — the net differences, the summed direction, the
/// `min_dot / |c|` quotient, the cross products, and the assembly's
/// trace/determinant arithmetic — is floating point. At `f64` each
/// step rounds to NEAREST, so the answer is a lower bound *up to a
/// few ulps*, not below-rounded: a bound that is exact in exact
/// arithmetic can come back a fraction of an ulp high. That is
/// immaterial against a band whose narrowest setting is 1e-12
/// relative to arms of order 1, and it is not an argument, which is
/// why the interval lane exists: there every step rounds outward and
/// the returned bracket's `lo()` is a genuine certified floor. These
/// rows check exactly that.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod inf_arms_interval {
    use super::inf_arms::flat_chart;
    use super::tests::band;
    use super::{arm_values, certified_arms};
    use geom::{NurbsSurface, Surface};
    use geom_core::k_stats::decide;
    use geom_core::spline::KnotVector;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Margin, Point3, Real, Sign};
    use std::sync::Arc;

    /// The `(4, 1)` orthogonal chart, under the interval scalar: the
    /// per-axis infs and the assembled arms bracket the `f64` answer,
    /// and the bracket's FLOOR is what a positive claim may lean on.
    #[test]
    fn the_inf_arms_are_certified_brackets_under_the_interval_scalar() {
        let s = flat_chart::<Interval>(4.0, 1.0);
        let i = geom_brep::chart_stretch_inf(&s);
        // Outward rounding widens the bracket by ulps, never more.
        assert!(
            i.inf_u.lo() > 3.999_999_999 && i.inf_u.hi() <= 4.0 + 1e-9,
            "inf_u bracket {:?}..{:?}",
            i.inf_u.lo(),
            i.inf_u.hi()
        );
        assert!(i.inf_v.lo() > 0.999_999_999 && i.inf_v.hi() <= 1.0 + 1e-9);
        assert!(i.area_inf.lo() > 3.999_999_999, "the area floor is 4");
        let (arm_u, arm_v) = arm_values(certified_arms(
            &s,
            Interval::from_f64(0.0),
            Interval::from_f64(1.0),
            band(),
        ))
        .unwrap();
        // An orthogonal chart of constant stretch: ρ = 1, so the arms
        // are the per-axis infs, and both floors are POSITIVE — which
        // is the only property a positive-area claim may use.
        assert!(
            arm_u.lo() > 3.999_999_999 && arm_v.lo() > 0.999_999_999,
            "arms ({:?}, {:?})",
            arm_u.lo(),
            arm_v.lo()
        );
        assert!(arm_u.lo() > 0.0 && arm_v.lo() > 0.0);
    }

    /// The refusals survive the scalar change: a folded net still
    /// reads a zero floor and refuses.
    #[test]
    fn a_folded_net_still_refuses_under_the_interval_scalar() {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let f = Interval::from_f64;
        let p = |x: f64, y: f64| Point3::new(f(x), f(y), f(0.0));
        let control = vec![
            p(0.0, 0.0),
            p(0.0, 1.0),
            p(2.0, 0.0),
            p(2.0, 1.0),
            p(0.0, 0.0),
            p(0.0, 1.0),
        ];
        let s: Surface<Interval> = Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                geom_core::spline::Knots::from(ku).fixture_at(geom_core::Real::from_f64),
                geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                control,
                vec![geom_core::Real::one(); 6],
            )
            .unwrap(),
        ));
        // The interval quotient divides by a bracket straddling zero,
        // so the floor is 0 and the bracket is wide — the honest
        // reading of a net whose derivative vanishes somewhere. The
        // gate reads the FLOOR, so the refusal stays typed rather than
        // degrading to an escalation.
        let i = geom_brep::chart_stretch_inf(&s);
        assert_eq!(i.inf_u.lo(), 0.0, "no positive floor on a folded net");
        assert!(matches!(
            arm_values(certified_arms(&s, f(0.0), f(1.0), band())),
            Err(super::ChartRegionError::ArmUnbounded { chart: "NURBS" })
        ));
    }

    /// The pole-joint gate on a SPLINE chart under the interval
    /// scalar — the path the old constant `1` arm could not reach.
    /// Promoted from the reviewer probe's printed table.
    #[test]
    fn the_spline_pole_joint_gate_answers_all_three_ways() {
        let sup = |span: f64| {
            geom_brep::chart_stretch_sup(&flat_chart::<Interval>(span, span))
                .unwrap()
                .0
                .get()
        };
        assert_eq!(
            decide(
                crate::pcurves::PcurveJointRead::PoleJoint,
                Margin::of(sup(1e-12)),
                band()
            ),
            Ok(Sign::Zero)
        );
        for span in [1e-9, 5e-9] {
            assert!(
                decide(
                    crate::pcurves::PcurveJointRead::PoleJoint,
                    Margin::of(sup(span)),
                    band()
                )
                .is_err(),
                "in-band lever {span:e} escalates"
            );
        }
        assert_eq!(
            decide(
                crate::pcurves::PcurveJointRead::PoleJoint,
                Margin::of(sup(1.0)),
                band()
            ),
            Ok(Sign::Positive)
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod r2_mate8_probes {
    //! Blinded-review probes (lane R2, PR #1472): adversarial edge
    //! cases for `decomposition_witness`'s completeness argument and
    //! its cap guards. Probe-branch only; not part of the unit.
    use super::tests::{rect, uv};
    use super::*;

    /// Strict even-odd containment of `(x, y)` in `poly`, with a
    /// straight-line boundary margin so "strictly inside" is honest.
    fn strictly_in(poly: &[Point2<f64>], x: f64, y: f64, margin: f64) -> bool {
        let mut inside = false;
        for i in 0..poly.len() {
            let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
            // Distance to the segment must exceed the margin.
            let (dx, dy) = (q.x - p.x, q.y - p.y);
            let len2 = dx * dx + dy * dy;
            let t = (((x - p.x) * dx + (y - p.y) * dy) / len2).clamp(0.0, 1.0);
            let (cx, cy) = (p.x + t * dx, p.y + t * dy);
            if ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() <= margin {
                return false;
            }
            if (p.y > y) != (q.y > y) && x < p.x + (y - p.y) * dx / dy {
                inside = !inside;
            }
        }
        inside
    }

    fn in_region(uv: &FaceUv<f64>, x: f64, y: f64) -> bool {
        strictly_in(uv.outer.corners(), x, y, 1e-9)
            && (uv.rings.iter()).all(|r| !strictly_in(r.corners(), x, y, -1.0))
    }

    /// P1 — every boundary edge of the overlap is VERTICAL or
    /// horizontal (the axis-aligned seat): vertical segments produce no
    /// midline crossings, and the argument says they need not.
    #[test]
    fn r2p1_axis_aligned_vertical_edges_find_a_witness() {
        let a = uv(rect(0.0, 0.0, 4.0, 4.0), vec![]);
        let b = uv(rect(1.0, -1.0, 3.0, 2.0), vec![]);
        let mut hit = None;
        let found = decomposition_witness(&a, &b, |x, y| {
            let ok = in_region(&a, x, y) && in_region(&b, x, y);
            if ok {
                hit = Some((x, y));
            }
            ok
        });
        assert_eq!(
            found,
            WitnessOutcome::Certified,
            "axis-aligned overlap must yield a witness"
        );
        let (x, y) = hit.unwrap();
        assert!(x > 1.0 && x < 3.0 && y > 0.0 && y < 2.0, "({x}, {y})");
    }

    /// P2 — a COLLINEAR SHARED SPAN between the two boundaries (the
    /// TouchingBoundary trigger class itself): parallel pairs
    /// contribute no meeting abscissae and must not be needed.
    #[test]
    fn r2p2_collinear_shared_span_finds_a_witness() {
        let a = uv(rect(0.0, 0.0, 4.0, 2.0), vec![]);
        let b = uv(rect(1.0, 0.0, 3.0, 3.0), vec![]);
        assert_eq!(
            decomposition_witness(&a, &b, |x, y| {
                in_region(&a, x, y) && in_region(&b, x, y)
            }),
            WitnessOutcome::Certified
        );
    }

    /// P2b — bit-identical outers (every segment duplicated): the
    /// duplicate midline crossings form zero-height cells, which must
    /// be skipped, and the real cell must still be offered.
    #[test]
    fn r2p2b_identical_outers_find_a_witness() {
        let a = uv(rect(0.0, 0.0, 2.0, 2.0), vec![]);
        let b = uv(rect(0.0, 0.0, 2.0, 2.0), vec![]);
        assert_eq!(
            decomposition_witness(&a, &b, |x, y| {
                in_region(&a, x, y) && in_region(&b, x, y)
            }),
            WitnessOutcome::Certified
        );
    }

    /// P3 — a RING swallowing the naive centre: holes must be in the
    /// decomposition (the doc's own claim), else the two genuine cells
    /// beside the hole are merged and neither centre offered.
    #[test]
    fn r2p3_ring_blocking_the_centre_finds_a_witness() {
        let a = uv(rect(0.0, 0.0, 4.0, 4.0), vec![rect(1.4, 1.4, 2.6, 2.6)]);
        let b = uv(rect(1.0, 1.0, 3.0, 3.0), vec![]);
        let mut hit = None;
        let found = decomposition_witness(&a, &b, |x, y| {
            let ok = in_region(&a, x, y) && in_region(&b, x, y);
            if ok {
                hit = Some((x, y));
            }
            ok
        });
        assert_eq!(
            found,
            WitnessOutcome::Certified,
            "the region minus its hole still has interior"
        );
        let (x, y) = hit.unwrap();
        assert!(
            !(x > 1.4 && x < 2.6 && y > 1.4 && y < 2.6),
            "witness ({x}, {y}) must not be in the hole"
        );
    }

    /// P4 — repeated abscissae (three vertices sharing x = 2.0) and a
    /// non-convex outer: dedup must not merge distinct events away.
    #[test]
    fn r2p4_repeated_abscissae_find_a_witness() {
        let a = uv(
            vec![
                Point2::new(0.0, 0.0),
                Point2::new(2.0, 0.0),
                Point2::new(2.0, 1.0),
                Point2::new(3.0, 2.0),
                Point2::new(2.0, 3.0),
                Point2::new(0.0, 3.0),
            ],
            vec![],
        );
        let b = uv(rect(1.0, 0.2, 1.8, 2.8), vec![]);
        assert_eq!(
            decomposition_witness(&a, &b, |x, y| {
                in_region(&a, x, y) && in_region(&b, x, y)
            }),
            WitnessOutcome::Certified
        );
    }

    /// P5 — the SEGMENT cap: two 70-gon "discs" in fat, decidable
    /// overlap carry 140 > 128 segments, and the schedule stops
    /// WITHOUT PROBING AT ALL. The outcome is the segment cap's
    /// exhaustion, carrying the segment count, not a decline: the overlap here is not thin, and
    /// the caller must not spell this as the `TouchingBoundary` that
    /// says it is.
    #[test]
    fn r2p5_segment_cap_exhausts_on_a_fat_decidable_overlap() {
        let ngon = |cx: f64, n: usize| -> Vec<Point2<f64>> {
            (0..n)
                .map(|i| {
                    let t = core::f64::consts::TAU * (i as f64) / (n as f64);
                    Point2::new(cx + 2.0 * t.cos(), 2.0 * t.sin())
                })
                .collect()
        };
        let a = uv(ngon(0.0, 70), vec![]);
        let b = uv(ngon(1.0, 70), vec![]);
        let mut calls = 0usize;
        let found = decomposition_witness(&a, &b, |x, y| {
            calls += 1;
            in_region(&a, x, y) && in_region(&b, x, y)
        });
        assert_eq!(
            found,
            WitnessOutcome::SegmentCapExceeded { segments: 140 },
            "over the segment cap: the schedule says so, and names that cap"
        );
        assert_eq!(calls, 0, "and it stops before offering anything");
        // The same pair one segment under the cap certifies fine —
        // the exhaustion above is the cap's, not the geometry's.
        let a64 = uv(ngon(0.0, 64), vec![]);
        let b64 = uv(ngon(1.0, 64), vec![]);
        assert_eq!(
            decomposition_witness(&a64, &b64, |x, y| {
                in_region(&a64, x, y) && in_region(&b64, x, y)
            }),
            WitnessOutcome::Certified
        );
    }

    /// P6 — the CELL cap is a hard cap on probe calls (structural
    /// companion to P5): an always-false probe on a busy pair is
    /// called at most [`WITNESS_CELL_CAP`] times.
    #[test]
    fn r2p6_cell_cap_caps_probe_calls() {
        let ngon = |cx: f64, n: usize| -> Vec<Point2<f64>> {
            (0..n)
                .map(|i| {
                    let t = core::f64::consts::TAU * (i as f64) / (n as f64);
                    Point2::new(cx + 2.0 * t.cos(), 2.0 * t.sin())
                })
                .collect()
        };
        let a = uv(ngon(0.0, 60), vec![]);
        let b = uv(ngon(1.0, 60), vec![]);
        let mut calls = 0usize;
        let found = decomposition_witness(&a, &b, |_, _| {
            calls += 1;
            false
        });
        assert_ne!(found, WitnessOutcome::Certified);
        assert!(calls <= WITNESS_CELL_CAP, "{calls} probes");
        assert!(calls > 0, "the pair is busy enough to probe at all");
    }

    /// P7 — **the cell cap is reachable INSIDE the segment cap**, which
    /// is the claim [`WITNESS_SEGMENT_CAP`]'s own doc makes and the reason
    /// it cannot say "large enough never to bind". A comb of 28 teeth
    /// (56 stacked horizontal runs, 114 segments) against one thin
    /// tilted crosser (4 segments) is 118 segments — under the
    /// 128-segment cap — and its arrangement has more than 4096 cells.
    ///
    /// The load-bearing number is the SEGMENT count. The cell figure
    /// is forced: the walk stops once it has probed
    /// [`WITNESS_CELL_CAP`] cells and meets another, so any pair
    /// reaching the cap reports exactly the cap and that
    /// assertion says nothing about this fixture. What is specific to
    /// the fixture is 118 and its tightness — 27 teeth carries 114
    /// segments, spends 3970 cells and walks its arrangement to the
    /// end, so this is the minimum comb of its family and the row goes
    /// red on drift rather than staying quietly green.
    ///
    /// Where the crosser's cost lands, because it is not where a first
    /// reading puts it: the quad has TWO long sides and each meets all
    /// 56 runs, and what that buys is the SLAB count — 82 event
    /// abscissae, only 7 of them segment endpoints, so some 75 are
    /// meetings. Cells per slab is ~50 and is set by the runs alone;
    /// the crosser adds two. `slabs × cells-per-slab` is where the
    /// cap is reached, and a crosser contributing half the meetings
    /// would halve the slabs and leave the pair well under it. That
    /// counterfactual is not constructible here — a closed crosser has
    /// two spanning sides whatever its shape — which is why the factor
    /// is structural rather than a property of this fixture.
    #[test]
    fn r2p7_cell_cap_is_reachable_inside_the_segment_cap() {
        // A comb, walked as a simple polygon: up the spine, out along
        // each tooth's underside, back along its top.
        let teeth = 28usize;
        let mut comb = vec![Point2::new(0.0, 0.0)];
        for i in 0..teeth {
            let y = 2.0 * (i as f64);
            comb.push(Point2::new(1.0, y));
            comb.push(Point2::new(1.0, y + 1.0));
            comb.push(Point2::new(0.1, y + 1.0));
            comb.push(Point2::new(0.1, y + 2.0));
        }
        comb.push(Point2::new(0.0, 2.0 * (teeth as f64)));
        let crosser = vec![
            Point2::new(-0.2, -1.0),
            Point2::new(-0.18, -1.0),
            Point2::new(1.22, 2.0 * (teeth as f64) + 1.0),
            Point2::new(1.2, 2.0 * (teeth as f64) + 1.0),
        ];
        let segments = comb.len() + crosser.len();
        assert!(
            segments <= WITNESS_SEGMENT_CAP,
            "{segments} segments must be under the segment cap for this row to \
             say anything"
        );
        let a = uv(comb, vec![]);
        let b = uv(crosser, vec![]);
        let mut calls = 0usize;
        let found = decomposition_witness(&a, &b, |_, _| {
            calls += 1;
            false
        });
        assert_eq!(
            found,
            WitnessOutcome::CellCapExceeded {
                segments,
                cells: WITNESS_CELL_CAP
            },
            "{segments} segments, {calls} probes"
        );
    }

    /// P8 — the honest decline still exists and is a DIFFERENT answer:
    /// a small pair whose arrangement is walked to its end, certifying
    /// nothing, answers `Declined`. Without this row "everything that
    /// is not `Certified` is an exhaustion" would pass the suite.
    #[test]
    fn r2p8_a_walked_arrangement_that_certifies_nothing_declines() {
        let a = uv(rect(0.0, 0.0, 1.0, 1.0), vec![]);
        let b = uv(rect(2.0, 2.0, 3.0, 3.0), vec![]);
        let mut calls = 0usize;
        let found = decomposition_witness(&a, &b, |_, _| {
            calls += 1;
            false
        });
        assert_eq!(found, WitnessOutcome::Declined);
        assert!(calls > 0, "the arrangement was actually walked");
    }
}

#[cfg(test)]
mod from_computed_rows {
    #![allow(clippy::unwrap_used)]
    use geom_core::{Band, Point3, Real, Tol};

    use super::{ChartOverlap, glued_pair_overlap};
    use crate::Body;
    use crate::revalue_pin::{Revalued, S, revalued};
    use crate::test_support_fixtures::{FaceGeometry, prism_ops};

    /// The interior witness enters as computed values: the thin
    /// overhang seat (`mate8_witness_schedule.rs`) at `Sym<f64>`, every
    /// coordinate scaled by the parameter, its region walk refusing on
    /// the touching boundary and the witness rung certifying a point its
    /// `f64` decomposition chose. The scale is a power of two, so both
    /// builds decompose alike, and no decision re-values to the point
    /// `p0` chose.
    #[test]
    fn the_interior_witness_enters_as_computed() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let cap = [
            (0.20, 0.20),
            (0.40, 0.30),
            (0.60, 0.42),
            (0.70, 0.30),
            (0.80, 0.42),
            (0.85, 0.50),
            (0.15, 0.50),
            (0.25, 0.30),
        ];
        let shelf = [(0.0, 0.0), (0.9, 0.0), (0.9, 0.30), (0.0, 0.30)];
        let found = revalued([1.0, 2.0], |_, s| {
            let at = |x: f64, y: f64, z: f64| Point3::new(x, y, z).map(|c| S::from_f64(c) * s);
            let (mut post, mut over) = (Body::<S>::new(), Body::<S>::new());
            let top = prism_ops(
                &mut post,
                &cap,
                (0.0, 0.5),
                at,
                FaceGeometry::Certified,
                tol,
            )
            .seed
            .face;
            let under = prism_ops(
                &mut over,
                &shelf,
                (0.5, 0.54),
                at,
                FaceGeometry::Certified,
                tol,
            )
            .bottom
            .face;
            let got = glued_pair_overlap(
                &post,
                top,
                &over,
                under,
                super::CarrierPremise::Decided(crate::Facing::Opposite),
                band,
            );
            assert_eq!(
                got,
                Ok(ChartOverlap::PositiveArea),
                "the witness rung certifies the seat"
            );
            Vec::new()
        });
        // The counts follow the cap's chart: `prism_ops` charts each
        // plane along its first edge, and the witness the `f64`
        // decomposition picks in that chart is certified in 20 fewer
        // contact probes (`ContainRead::Edge`, `_vertex`, `_edge_length`
        // each) and 29 fewer opaque `point_in_loop_*` steps than one
        // picked in a chart off the world axes (1189 kept, 186 opaque).
        // The plane mint reads each trim's incidence before it images it,
        // and those reads re-value with the scale too: 12 kept. Each
        // edge's certification asks the session box of the edge first,
        // and those decisions re-value with the scale: 36 kept. It then
        // asks the carrier's stored extent, against a bound that enters as
        // the band's literal (`Band::stored_extent_width`): 36 kept. The two
        // outlines are read whole before the witness, in the trims' own
        // coordinates (302 decisions, and 100 of their rays'), and the walk
        // stops at its first clearance past an edge's end (7, for 10).
        assert_eq!(
            found,
            Revalued {
                kept: 1652,
                opaque: 117,
                laundered: 0,
            },
            "the decisions at the witness are opaque, and the rest re-value with the scale"
        );
    }
}

/// **The cross-description fold is a literal number of periods.** Over
/// a box, windows `k` periods apart as polynomials that are not
/// constants, at `k` either side of zero: the fold's shift less `k`
/// periods is the zero polynomial.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod period_fold_rows {
    use super::*;
    use geom_core::{Real, Sym};

    #[test]
    fn the_fold_is_its_whole_periods_as_a_theorem_over_a_box() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        for k in [-7.0, -1.0, 0.0, 1.0, 2.0, 5.0] {
            let (out, counts) =
                crate::test_support_fixtures::whole_period_gap_over_a_box(k, |a, b| {
                    let Fold::One(shift) = period_fold_as(a - b, Sym::from_f64(2.0), band).unwrap()
                    else {
                        panic!("k = {k}: a gap of whole periods sits on no mark");
                    };
                    crate::validate::decide(
                        geom_core::test_support::StandIn::Reading,
                        Margin::of(shift - Sym::from_f64(k) * Sym::tau()),
                        band,
                    )
                });
            assert!(
                matches!(out, Ok(Sign::Zero)),
                "k = {k}: the fold is {k} periods: {out:?}"
            );
            assert_eq!(
                counts.symbolic, 1,
                "k = {k}: the shift less kτ is the zero polynomial"
            );
        }
    }
}

/// **A declared pair asks the same questions at every scalar.** Two
/// copies of one face, bit-equal at `f64`, log the same decisions there
/// and over a box; and a pair whose trims are flush leaves no escalation
/// where it is answered.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod lane_rows {
    use super::*;
    use crate::test_support_fixtures::{CylFrame, FaceGeometry, cyl_wall_sheet, prism_ops};
    use geom_core::k_stats::Bracket;
    use geom_core::sym::{ParamSymbol, SymBudget, with_session};
    use geom_core::{Interval, Point3, Sym, Tol};

    /// A pair's answer, what it logged, and what it escalated.
    type Asked = (
        Result<ChartOverlap, ChartRegionError>,
        Vec<String>,
        Vec<geom_core::Predicate>,
    );

    // bounds: chart-region — the door under test, at its own bound
    fn asked_on<T: geom_brep::ScalarLanes + CertifiedBounds>(
        (a, fa): &(Body<T>, FaceKey),
        (b, fb): &(Body<T>, FaceKey),
        premise: CarrierPremise,
    ) -> Asked {
        let band = Band::linear(Tol::witness()).unwrap();
        let bracket = Bracket::open();
        let got = glued_pair_overlap(a, *fa, b, *fb, premise, band);
        let log = bracket.finish();
        let said = |v: &geom_core::k_stats::Verdict| format!("{}:{:?}", v.predicate, v.sign);
        (
            got,
            log.verdicts.iter().map(said).collect(),
            log.escalations.iter().map(|e| e.source.predicate).collect(),
        )
    }

    fn symbolically<R>(work: impl FnOnce() -> R) -> R {
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        with_session(budget, work).0
    }

    /// The parameter `name` over `[lo, hi]`.
    fn over(name: &str, lo: f64, hi: f64) -> Sym<Interval> {
        let symbol = ParamSymbol::new(test_utils::symbol_id(name));
        Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi)
    }

    /// The top of a unit-deep prism over `[x0, x1] × [0, 1]`.
    fn top<T: crate::props::AtRestPolicy>(x0: T, x1: T) -> (Body<T>, FaceKey) {
        let mut body = Body::<T>::new();
        let at = |x: f64, y: f64, z: f64| {
            let p = Point3::new(x, y, z).map(T::from_f64);
            Point3::new(if x == 0.0 { x0 } else { x1 }, p.y, p.z)
        };
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let faces = prism_ops(
            &mut body,
            &square,
            (0.0, 1.0),
            at,
            FaceGeometry::Certified,
            Tol::witness(),
        );
        let face = faces.seed.face;
        (body, face)
    }

    /// Red where bit-equal planes share a chart (`f64` logs no
    /// `ChartRegionRead::CarrierTilt`), and where only bit-equal trims are
    /// matched and the interior witness is read outside the door.
    #[test]
    fn two_copies_of_a_planar_face_log_alike_over_a_box() {
        // bounds: chart-region — the door under test, at its own bound
        fn copies<T: crate::props::AtRestPolicy + geom_brep::ScalarLanes + CertifiedBounds>(
            s: T,
        ) -> Asked {
            let copy = || top(s, s + T::one());
            asked_on(&copy(), &copy(), CarrierPremise::Decided(Facing::Same))
        }
        let at_f64 = copies(2.0_f64);
        assert_eq!(at_f64.0, Ok(ChartOverlap::PositiveArea));
        assert!(
            at_f64
                .1
                .contains(&"topo::ChartRegionRead::CarrierTilt:Zero".to_owned()),
            "{:?}",
            at_f64.1
        );
        assert_eq!(
            at_f64,
            copies(Interval::from_bounds(2.0 - 1e-14, 2.0 + 1e-14))
        );
        assert_eq!(
            at_f64,
            symbolically(|| copies(over("lane_rows_slide", 2.0 - 1e-9, 2.0 + 1e-9)))
        );
    }

    /// **A flush pair that is answered leaves no escalation**, so a leaf
    /// certifies on it. Two tops from one edge, the second longer by `g`:
    /// over boxes of `g` that hold zero and at an `f64` `g` in band, each
    /// logs what the pair a millimetre apart does. Red where the witness is
    /// read outside the pair's one question, past an undecided match.
    #[test]
    fn a_flush_pair_that_is_answered_certifies_over_a_box() {
        // bounds: chart-region — the door under test, at its own bound
        fn flush<T: crate::props::AtRestPolicy + geom_brep::ScalarLanes + CertifiedBounds>(
            end: T,
        ) -> Asked {
            asked_on(
                &top(T::zero(), T::one()),
                &top(T::zero(), end),
                CarrierPremise::Decided(Facing::Same),
            )
        }
        let nominal = flush(1.0 + 1e-3);
        assert_eq!(nominal.0, Ok(ChartOverlap::PositiveArea));
        assert_eq!(nominal.2, []);
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        assert_eq!(nominal, flush(1.0 + 3.0 * zero), "f64, in band");
        for (lo, hi) in [(5e-4, 1.5e-3), (0.0, 2e-3), (5e-9, 2e-3)] {
            let leaf = symbolically(|| flush(over("lane_rows_len", 1.0 + lo, 1.0 + hi)));
            assert_eq!(nominal, leaf, "g over [{lo:e}, {hi:e}]");
        }
    }

    /// **A near-flush pair the interior witness answers leaves no
    /// escalation**: a top inside another, one edge three zeros off the
    /// other's, so the walk ends in band there. Red where the witness is
    /// read outside the pair's one question.
    #[test]
    fn a_near_flush_pair_the_witness_answers_leaves_no_escalation() {
        let near = 3.0 * Band::linear(Tol::witness()).unwrap().zero();
        let over = |(x0, x1): (f64, f64), (y0, y1): (f64, f64)| {
            let mut body = Body::<f64>::new();
            let profile = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
            let faces = prism_ops(
                &mut body,
                &profile,
                (0.0, 1.0),
                Point3::new,
                FaceGeometry::Certified,
                Tol::witness(),
            );
            let face = faces.seed.face;
            (body, face)
        };
        let (a, b) = (over((0.0, 1.0), (0.0, 1.0)), over((0.2, 0.8), (near, 0.5)));
        let (got, log, escalated) = asked_on(&a, &b, CarrierPremise::Decided(Facing::Same));
        assert_eq!(got, Ok(ChartOverlap::PositiveArea));
        assert_eq!(escalated, [], "{log:?}");
    }

    /// **A match no reading settles is an escalation, in the log and in the
    /// refusal's type.** Two tops from one edge, the second longer by `g`,
    /// on carriers in band, so no interior witness is read. At `g = 0` the
    /// match answers; over a box of `g` from there, and at an `f64` `g` in
    /// band, the match is undecided and the walk stops at the boundary the
    /// two share. Red where an undecided match is passed over in silence:
    /// the box refuses `TouchingBoundary`, with nothing recorded.
    #[test]
    fn a_match_no_reading_settles_is_refused_as_an_escalation() {
        // bounds: chart-region — the door under test, at its own bound
        fn flush<T: crate::props::AtRestPolicy + geom_brep::ScalarLanes + CertifiedBounds>(
            end: T,
        ) -> Asked {
            asked_on(
                &top(T::zero(), T::one()),
                &top(T::zero(), end),
                CarrierPremise::InBand(Facing::Same),
            )
        }
        assert_eq!(flush(1.0_f64).0, Ok(ChartOverlap::PositiveArea));
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        for (what, (got, log, escalated)) in [
            ("f64, in band", flush(1.0 + 3.0 * zero)),
            (
                "over a box",
                symbolically(|| flush(over("lane_rows_unmatched", 1.0, 1.0 + 2e-3))),
            ),
        ] {
            let refused = got.unwrap_err();
            // `Margin` is the class the census reads as `CensusEscalated`.
            assert!(
                matches!(refused.refusal(), Ok(geom_core::ladder::Refusal::Margin(_))),
                "{what}: {refused:?}"
            );
            assert_eq!(
                escalated,
                [ChartRegionRead::Shared.erased()],
                "{what}: {log:?}"
            );
        }
    }

    /// The wall of a unit cylinder over the azimuths `u`.
    fn wall<T: crate::props::AtRestPolicy>(u: (f64, f64)) -> (Body<T>, FaceKey) {
        wall_over(u, (0.0, 1.0))
    }

    /// The wall of a unit cylinder over the azimuths `u` and heights `v`.
    fn wall_over<T: crate::props::AtRestPolicy>(
        u: (f64, f64),
        v: (f64, f64),
    ) -> (Body<T>, FaceKey) {
        let mut body = Body::<T>::new();
        let face = cyl_wall_sheet(&mut body, CylFrame::canonical(1.0), u, v, Tol::witness());
        let along = geom_brep::FaceSense::ALONG;
        crate::test_support_fixtures::set_sheet_sense(&mut body, face, along, Tol::witness());
        (body, face)
    }

    /// Two whole turns of one wall, the second seamed at `seam` and the
    /// longer, share the area of their heights' overlap and log alike at
    /// every scalar.
    fn whole_turns_overlap(seam: f64) {
        let turn = core::f64::consts::TAU;
        macro_rules! pair {
            ($t:ty) => {
                asked_on(
                    &wall::<$t>((0.0, turn)),
                    &wall_over::<$t>((seam, seam + turn), (0.3, 1.5)),
                    CarrierPremise::Decided(Facing::Same),
                )
            };
        }
        let at_f64 = pair!(f64);
        assert_eq!(at_f64.0, Ok(ChartOverlap::PositiveArea));
        assert_eq!(at_f64, pair!(Interval), "at Interval");
        let symbolic = symbolically(|| pair!(Sym<Interval>));
        assert_eq!(at_f64, symbolic, "at Sym<Interval>");
    }

    /// Red where a whole turn is read off corners that are points, which
    /// refuses the pair as a shared boundary.
    #[test]
    fn a_whole_turn_overlaps_a_longer_one_from_its_seam() {
        whole_turns_overlap(0.0);
    }

    /// Red where a whole turn is read off corners that are points, which
    /// refuses the pair at its seams.
    #[test]
    fn two_whole_turns_seamed_apart_overlap() {
        whole_turns_overlap(1.0);
    }

    /// Two copies of one cylinder wall go to the cylinder enclosure and log
    /// alike at every scalar, an arc's and a whole turn's. Red where
    /// bit-equal cylinders share a chart, and where a whole turn is read
    /// off corners that are points.
    #[test]
    fn two_copies_of_a_cylinder_wall_read_the_enclosure() {
        for (what, u) in [
            ("an arc", (0.2, 1.2)),
            ("a turn", (0.0, core::f64::consts::TAU)),
        ] {
            macro_rules! copies {
                ($t:ty) => {
                    asked_on(
                        &wall::<$t>(u),
                        &wall::<$t>(u),
                        CarrierPremise::Decided(Facing::Same),
                    )
                };
            }
            let at_f64 = copies!(f64);
            assert_eq!(at_f64.0, Ok(ChartOverlap::PositiveArea), "{what}");
            for (asked, sign) in [
                (ChartRegionRead::CylinderTransfer, "Zero"),
                (ChartRegionRead::CylinderWrapForward, "Positive"),
            ] {
                assert!(
                    at_f64.1.contains(&format!("{}:{sign}", asked.key())),
                    "{what}: {:?}",
                    at_f64.1
                );
            }
            assert_eq!(at_f64, copies!(Interval), "{what} at Interval");
            assert_eq!(
                at_f64,
                symbolically(|| copies!(Sym<Interval>)),
                "{what} at Sym<Interval>"
            );
        }
    }

    /// Two walls of one cylinder that meet only across its seam touch, and
    /// are not read apart: each is charted from the seam, a turn away from
    /// the other's end.
    #[test]
    fn two_walls_meeting_across_the_seam_touch() {
        let quarter = core::f64::consts::FRAC_PI_2;
        let (a, b) = (
            wall::<f64>((0.0, quarter)),
            wall((3.0 * quarter, 4.0 * quarter)),
        );
        for (x, y) in [(&a, &b), (&b, &a)] {
            let got = asked_on(x, y, CarrierPremise::Decided(Facing::Same)).0;
            assert_eq!(got, Err(ChartRegionError::TouchingBoundary));
        }
    }

    /// The end of a prism over `profile`, each corner carried by `at`.
    fn end<T: crate::props::AtRestPolicy>(
        profile: &[(f64, f64)],
        at: impl Fn(f64, f64) -> (T, T),
    ) -> (Body<T>, FaceKey) {
        let mut body = Body::<T>::new();
        let map = |x: f64, y: f64, z: f64| {
            let (x, y) = at(x, y);
            Point3::new(x, y, T::from_f64(z))
        };
        let faces = prism_ops(
            &mut body,
            profile,
            (0.0, 1.0),
            map,
            FaceGeometry::Certified,
            Tol::witness(),
        );
        (body, faces.seed.face)
    }

    /// **A pair that touches at every member of a box leaves no
    /// escalation.** Two ends side by side, turned off the axes, the edge
    /// they share moving. Red where the interior witness is asked of a pair
    /// whose outlines are apart: its trial points stand where the nominal
    /// corners round to, and one beside the moving edge reads undecided.
    #[test]
    fn a_turned_pair_touching_at_every_member_leaves_no_escalation() {
        // bounds: chart-region — the door under test, at its own bound
        fn pair<T: crate::props::AtRestPolicy + geom_brep::ScalarLanes + CertifiedBounds>(
            t: T,
            starts: usize,
        ) -> [Asked; 2] {
            let (sin, cos) = 0.7_f64.sin_cos();
            let at = |x: f64, y: f64| {
                let moved = T::from_f64(x) + if x == 1.0 { t } else { T::zero() };
                let (y, sin, cos) = (T::from_f64(y), T::from_f64(sin), T::from_f64(cos));
                (moved * cos - y * sin, moved * sin + y * cos)
            };
            let mut a = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            let mut b = [(1.0, -0.3), (1.8, -0.3), (1.8, 0.6), (1.0, 0.6)];
            a.rotate_left(starts % 4);
            b.rotate_left(starts / 4);
            let (a, b) = (end(&a, at), end(&b, at));
            [
                asked_on(&a, &b, CarrierPremise::Decided(Facing::Same)),
                asked_on(&b, &a, CarrierPremise::Decided(Facing::Same)),
            ]
        }
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        for starts in [0, 3, 6, 9] {
            let nominal = pair(0.0_f64, starts);
            for asked in &nominal {
                assert_eq!(asked.0, Err(ChartRegionError::TouchingBoundary));
                assert_eq!(asked.2, []);
            }
            let w = 100.0 * zero;
            let leaf = symbolically(|| pair(over("lane_rows_beside", -w, w), starts));
            assert_eq!(nominal, leaf, "starts {starts}, over +-{w:e}");
            // Wider, on the carrier whose frame folds the shared edge's
            // sides to zero from every corner: the first face's.
            let w = (1e5 * zero).min(1e-2);
            let [leaf, _] = symbolically(|| pair(over("lane_rows_beside", -w, w), starts));
            assert_eq!(nominal[0], leaf, "starts {starts}, over +-{w:e}");
        }
    }

    /// **A pair some member of a box laps is not read as touching in
    /// silence**, whichever corner a loop starts at and whichever face is
    /// named first: an L and the block in its corner, lapping the L's
    /// upright by `g`. Red where the walk's refusal at the first run two
    /// boundaries share answers for the pairs after it.
    #[test]
    fn a_pair_a_member_laps_past_its_first_shared_run_escalates() {
        // bounds: chart-region — the door under test, at its own bound
        fn pair<T: crate::props::AtRestPolicy + geom_brep::ScalarLanes + CertifiedBounds>(
            g: T,
            start: usize,
        ) -> [Asked; 2] {
            let mut l = [
                (0.0, 0.0),
                (3.0, 0.0),
                (3.0, 1.0),
                (1.0, 1.0),
                (1.0, 2.0),
                (0.0, 2.0),
            ];
            l.rotate_left(start);
            let block = [(1.5, 1.0), (3.0, 1.0), (3.0, 2.0), (1.5, 2.0)];
            let still = |x: f64, y: f64| (T::from_f64(x), T::from_f64(y));
            let lapped = |x: f64, y: f64| {
                let (at, y) = still(x, y);
                (if x == 1.5 { T::one() - g } else { at }, y)
            };
            let (l, block) = (end(&l, still), end(&block, lapped));
            [
                asked_on(&l, &block, CarrierPremise::Decided(Facing::Same)),
                asked_on(&block, &l, CarrierPremise::Decided(Facing::Same)),
            ]
        }
        for start in 0..6 {
            for touching in pair(0.0_f64, start) {
                assert_eq!(touching.0, Err(ChartRegionError::TouchingBoundary));
                assert_eq!(touching.2, []);
            }
            for lapped in pair(1e-3_f64, start) {
                assert_eq!(lapped.0, Ok(ChartOverlap::PositiveArea));
            }
            let leaf = symbolically(|| pair(over("lane_rows_lap", -1e-3, 1e-3), start));
            for (first, (got, log, escalated)) in ["the L", "the block"].iter().zip(leaf) {
                assert!(
                    matches!(got, Err(ChartRegionError::Escalated(_))),
                    "start {start}, {first} first: {got:?}"
                );
                assert_eq!(
                    escalated,
                    [ChartRegionRead::Shared.erased()],
                    "start {start}, {first} first: {log:?}"
                );
            }
        }
    }

    /// **A crossing decided off one edge leaves no escalation from the
    /// other**, so a pair answered past it can be certified on: a corner in
    /// band of the line of an edge a length away. Red where the reading in
    /// band stays in the walk's frame beside its answer.
    #[test]
    fn a_line_met_in_band_off_its_edge_leaves_no_escalation() {
        let near = 3.0 * Band::linear(Tol::witness()).unwrap().zero();
        let id = |x: f64, y: f64| (x, y);
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let past = [(0.5, 0.5), (2.0, 1.0 + near), (0.5, 3.0)];
        // The walk itself, whose stop the interior witness would answer past.
        let outline =
            |o: &[(f64, f64)]| -> Vec<_> { o.iter().map(|&(x, y)| Point2::new(x, y)).collect() };
        let band = Band::linear(Tol::witness()).unwrap();
        for (a, b) in [(&square[..], &past[..]), (&past, &square)] {
            let crossed = proper_crossings(&outline(a), &outline(b), band).map(|c| c.len());
            assert_eq!(crossed, Ok(2));
        }
        let (square, past) = (end(&square, id), end(&past, id));
        for (a, b) in [(&square, &past), (&past, &square)] {
            let (got, log, escalated) = asked_on(a, b, CarrierPremise::Decided(Facing::Same));
            assert_eq!(got, Ok(ChartOverlap::PositiveArea));
            assert_eq!(escalated, [], "{log:?}");
        }
    }

    /// The two outlines `make` gives, each turned to start at another of its
    /// corners, as prism ends asked of the door in both orders: what it says
    /// and how many escalations it leaves, with counts.
    // bounds: chart-region — the door under test, at its own bound
    fn asked_from_every_side<
        T: crate::props::AtRestPolicy + geom_brep::ScalarLanes + CertifiedBounds,
    >(
        (a, b): (Vec<Point2<T>>, Vec<Point2<T>>),
        premise: CarrierPremise,
    ) -> std::collections::BTreeMap<(String, usize), usize> {
        let face = |p: &[Point2<T>], start: usize| {
            let mut p = p.to_vec();
            let n = p.len();
            p.rotate_left(start % n);
            let mut body = Body::<T>::new();
            let names: Vec<_> = (0..n).map(|i| (i as f64, 0.0)).collect();
            let map = |i: f64, _: f64, z: f64| {
                let at = p[i as usize];
                Point3::new(at.x, at.y, T::from_f64(z))
            };
            let faces = prism_ops(
                &mut body,
                &names,
                (0.0, 1.0),
                map,
                FaceGeometry::Certified,
                Tol::witness(),
            );
            (body, faces.seed.face)
        };
        let mut said = std::collections::BTreeMap::new();
        for (i, j) in [(0, 0), (1, 1), (2, 0), (3, 3), (4, 1), (5, 2)] {
            let (a, b) = (face(&a, i), face(&b, j));
            for (x, y) in [(&a, &b), (&b, &a)] {
                let (got, _, escalated) = asked_on(x, y, premise);
                let got = match got {
                    Ok(answer) => format!("{answer:?}"),
                    Err(ChartRegionError::Escalated(_)) => "Escalated".to_owned(),
                    Err(refusal) => format!("{refusal:?}"),
                };
                *said.entry((got, escalated.len())).or_default() += 1;
            }
        }
        said
    }

    fn lift<T: geom_core::Real>(corners: &[(f64, f64)]) -> Vec<Point2<T>> {
        let at = |&(x, y): &(f64, f64)| Point2::new(T::from_f64(x), T::from_f64(y));
        corners.iter().map(at).collect()
    }

    fn all(what: &str, escalated: usize) -> std::collections::BTreeMap<(String, usize), usize> {
        [((what.to_owned(), escalated), 12)].into()
    }

    /// **A needle proves no width, so it hides no lap.** A needle thinner
    /// than the band runs along a block's floor, the same way as the floor in
    /// one body and across its corner in the other; the body's arm laps the
    /// block's side by `g`. Red where a proof that the outlines meet answers
    /// past an edge pair no reading places.
    #[test]
    fn a_needle_hides_no_lap_of_some_member() {
        // bounds: chart-region — the door under test, at its own bound
        fn said<T: crate::props::AtRestPolicy + geom_brep::ScalarLanes + CertifiedBounds>(
            g: T,
        ) -> std::collections::BTreeMap<(String, usize), usize> {
            let e = Band::linear(Tol::witness()).unwrap().zero();
            let mut a = lift::<T>(&[
                (-1.0, -1.0),
                (-0.5, -1.0),
                (-0.3, -0.9 * e),
                (2.0, -0.5 * e),
                (-0.2, -0.1 * e),
                (-0.2, 0.5),
                (0.0, 0.5),
                (0.0, 1.0),
                (-1.0, 1.0),
            ]);
            a[6].x = a[6].x + g;
            a[7].x = a[7].x + g;
            let block = lift(&[(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (0.0, 1.0)]);
            asked_from_every_side((a, block), CarrierPremise::Decided(Facing::Same))
        }
        let member = said(1e-3_f64);
        assert!(
            member.keys().all(|(answer, _)| answer == "PositiveArea"),
            "{member:?}"
        );
        let leaf = symbolically(|| said(over("lane_rows_needle", -1e-3, 1e-3)));
        assert_eq!(leaf, all("Escalated", 1));
    }

    /// **One reading says whether two faces touch, at every scalar.** A wide
    /// corner stands half a zero over a flat, and a far edge turns through
    /// the direction of the flat's side over the box. Red where the region
    /// walk, which measures a touch along the edges and not across them, is
    /// asked first at one scalar and stops at the other.
    #[test]
    fn a_shallow_touch_reads_alike_over_a_box_and_at_its_members() {
        // bounds: chart-region — the door under test, at its own bound
        fn said<T: crate::props::AtRestPolicy + geom_brep::ScalarLanes + CertifiedBounds>(
            g: T,
        ) -> std::collections::BTreeMap<(String, usize), usize> {
            let y = 1.0 + 0.5 * Band::linear(Tol::witness()).unwrap().zero();
            let mut b = lift::<T>(&[(0.5, y), (5.0, 1.0045), (5.0, 2.0), (-4.0, 1.0045)]);
            b[2].x = b[2].x + g;
            let flat = lift(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
            asked_from_every_side((flat, b), CarrierPremise::Decided(Facing::Same))
        }
        for g in [-1e-3_f64, 0.0, 1e-3] {
            assert_eq!(said(g), all("TouchingBoundary", 0), "g = {g:e}");
        }
        let leaf = symbolically(|| said(over("lane_rows_shallow", -1e-3, 1e-3)));
        assert_eq!(leaf, all("TouchingBoundary", 0));
    }

    /// **The refusal does not turn on where a loop starts**: two faces that
    /// cross, share a run and have a side in band of each other, on carriers
    /// in band, so no witness is read. Red where the walk's own stop is the
    /// pair's refusal.
    #[test]
    fn a_refused_pair_reads_alike_from_every_corner() {
        let near = 3.0 * Band::linear(Tol::witness()).unwrap().zero();
        let said = |g: f64| {
            let a = [
                (0.0, 0.0),
                (4.0, 0.0),
                (4.0, 4.0),
                (3.0, 4.0),
                (3.0, 2.0),
                (0.0, 2.0),
            ];
            let b = [
                (1.0, 2.0),
                (3.0 + g, 2.0),
                (3.0 + g, 3.0),
                (5.0, 3.0),
                (5.0, 5.0),
                (1.0, 5.0),
            ];
            asked_from_every_side::<f64>((lift(&a), lift(&b)), CarrierPremise::InBand(Facing::Same))
        };
        assert_eq!(said(near), all("Escalated", 1));
        assert_eq!(said(0.0), all("TouchingBoundary", 0));
    }

    /// **Where the outlines are undecided the walk's "no area" answers
    /// nothing.** A wide corner stands three zeros over a flat: in band
    /// across the flat, and far past the band's reach along it, which is the
    /// way the walk measures. Red where the walk may say so.
    #[test]
    fn a_shallow_corner_in_band_is_undecided_though_the_walk_reads_no_area() {
        let y = 1.0 + 3.0 * Band::linear(Tol::witness()).unwrap().zero();
        let flat = lift::<f64>(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        let corner = lift(&[(0.5, y), (5.0, 1.0045), (5.0, 2.0), (-4.0, 1.0045)]);
        let said = asked_from_every_side((flat, corner), CarrierPremise::Decided(Facing::Same));
        assert_eq!(said, all("Escalated", 1));
    }

    /// A pair refused for its trims' scale is refused so, and no reading
    /// after it is asked.
    #[test]
    fn a_pair_refused_for_its_scale_asks_no_witness() {
        let band = Band::linear(Tol::witness()).unwrap();
        let face = |x: f64| scaled(&[(0.0, 0.0), (x, 0.0), (x, 1.0), (0.0, 1.0)]);
        let witness = || panic!("the witness is asked of a pair out of scale");
        let (near, far) = (face(1.0), face(1e200));
        for (a, b) in [(&near, &far), (&far, &near)] {
            let said = shared_area(a, b, false, Some(&witness), band);
            assert_eq!(said, Err(ChartRegionError::EdgeScale));
        }
    }

    /// **A limit only an enclosure reaches is not every member's.** Over a
    /// wide box of its place a trim's edge has no bounded length, and a
    /// sphere's window reaches past the pole; over a piece of each box, the
    /// length and the arm read. Each refusal ends an attempt unsettled, which
    /// a smaller box may settle. Red where either says every member reads
    /// nothing, on which the question's escalation would claim no subdivision
    /// decides it.
    #[test]
    fn a_limit_an_enclosure_reaches_ends_unsettled() {
        use crate::ray_walk::AttemptRefusal as _;
        use geom_core::k_stats::AttemptEnd;
        use geom_core::{Interval, Real as _};
        let i = Interval::from_f64;
        let lengths = |far: f64| {
            let x = Interval::from_bounds(1.0, far);
            edge_lengths(&Outline::straight(vec![
                Point2::new(i(0.0), i(0.0)),
                Point2::new(x, i(0.0)),
                Point2::new(x, i(1.0)),
            ]))
        };
        let scale = lengths(1e200).expect_err("no bounded length over the box");
        assert_eq!(scale, ChartRegionError::EdgeScale);
        assert_eq!(scale.ending(), AttemptEnd::Unsettled);
        assert!(lengths(2.0).is_ok(), "a piece of the box reads");

        let sphere: Surface<Interval> = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(i(0.0), i(0.0), i(0.0)),
                geom_core::Vec3::new(i(0.0), i(0.0), i(1.0)),
                geom_core::Vec3::new(i(1.0), i(0.0), i(0.0)),
            ),
            radius: geom::Radius::fixture(i(2.0), Tol::witness()),
        };
        let band = Band::linear(Tol::witness()).unwrap();
        let arms =
            |top: f64| certified_arms(&sphere, i(0.0), Interval::from_bounds(1.0, top), band);
        let pole = arms(1.6).expect_err("the box's window reaches past the pole");
        assert_eq!(pole, ChartRegionError::ArmUnbounded { chart: "sphere" });
        assert_eq!(pole.ending(), AttemptEnd::Unsettled);
        assert!(arms(1.2).is_ok(), "a piece of the box reads");
    }

    fn scaled(corners: &[(f64, f64)]) -> ScaledFace<f64> {
        let outer = lift(corners);
        let (outer_2a, outer_p) = loop_measures(&outer);
        ScaledFace {
            outer: Outline::straight(outer),
            outer_2a,
            outer_p,
            ccw: true,
            rings: Vec::new(),
        }
    }

    /// **A touch beside a crossing hides no area.** An outline crosses a
    /// block's top and, beside the crossing, a wide corner stands within the
    /// band of the top: across the edge a touch, and along it, as the walk
    /// measures, clear of it. Asked with no witness, and with one that stops
    /// at its cap, as it does of a face of many corners. Red where the walk
    /// is not asked of outlines that touch as well as meet.
    #[test]
    fn a_touch_beside_a_crossing_hides_no_area() {
        let band = Band::linear(Tol::witness()).unwrap();
        let capped = || WitnessOutcome::SegmentCapExceeded { segments: 200 };
        for depth in [-0.5, 0.5, 0.9, 3.0, 20.0] {
            let mut block = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
            let mut dipped = [
                (1.0, 4.0 - depth * band.zero()),
                (3.0, 4.002),
                (3.2, 3.0),
                (3.6, 3.0),
                (3.6, 6.0),
                (-1.0, 6.0),
                (-1.0, 4.002),
            ];
            for start in 0..28 {
                block.rotate_left(usize::from(start % 7 == 0));
                dipped.rotate_left(1);
                let (a, b) = (scaled(&block), scaled(&dipped));
                for witness in [None, Some(&capped as &dyn Fn() -> WitnessOutcome)] {
                    for (x, y) in [(&a, &b), (&b, &a)] {
                        let said = shared_area(x, y, false, witness, band);
                        assert_eq!(
                            said,
                            Ok(ChartOverlap::PositiveArea),
                            "{depth} zeros deep, start {start}"
                        );
                    }
                }
            }
        }
    }
}

/// The arms a spheroid's chart is metered by.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod spheroid_rows {
    use super::certified_arms;
    use geom::Surface;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// **No step of a spheroid's chart is shorter than its arms make it**,
    /// and each arm is met: over a window of the latitude, the speed along
    /// each of its lines is at least that line's arm, and at one place of the
    /// window the azimuth's is the arm itself. The lesser radius is met by
    /// the meridian's speed over a window that reaches the equator of a flat
    /// spheroid, or the pole of a long one.
    ///
    /// Mutants: the polar radius as the meridian's arm (a long spheroid's
    /// meridian is slower at its pole); the lesser as the azimuth's.
    #[test]
    fn a_spheroids_arms_are_its_charts_least_speeds() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("a band");
        for (a, c) in [(1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0)] {
            let s = Surface::Spheroid {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radii: geom::SpheroidRadii::fixture(a, c, tol),
            };
            for (lo, hi) in [(-0.4, 1.2), (-1.5, 0.3), (0.2, 0.9)] {
                let (across, along) = certified_arms(&s, lo, hi, band).expect("off the poles");
                let (mut least_u, mut least_v) = (f64::INFINITY, f64::INFINITY);
                for i in 0..=1000 {
                    let v = lo + (hi - lo) * f64::from(i) / 1000.0;
                    least_u = least_u.min(s.deriv_u(0.3, v).norm());
                    least_v = least_v.min(s.deriv_v(0.3, v).norm());
                }
                let what = format!("({a}, {c}) over {lo}..{hi}");
                assert!((least_u / across.get() - 1.0).abs() < 1e-12, "{what}");
                assert!(least_v >= along.get() * (1.0 - 1e-12), "{what}");
            }
            let (_, along) = certified_arms(&s, -1.5, 1.5, band).expect("off the poles");
            let least = if a < c {
                core::f64::consts::FRAC_PI_2 - 1e-4
            } else {
                0.0
            };
            assert!((s.deriv_v(0.3, least).norm() / along.get() - 1.0).abs() < 1e-5);
        }
    }
}
